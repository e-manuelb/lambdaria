//! The chat mute (M9 Task 5): a muted account cannot write, whatever its
//! connection knows; it is told when a mute starts, ends and is lifted; and
//! it can still walk, report and block.
//!
//! The tests store the sanctions themselves and send the notice the panel's
//! routes send (`tests/it/moderation.rs` tests those). They need a PostgreSQL
//! through `DATABASE_URL`, as in `tests/it/chat.rs`; each gets a fresh database
//! with the migrations applied.

use std::time::Duration;

use futures_util::StreamExt;
use lambdaria_server::Settings;
use lambdaria_shared::chat::{ChatAccess, ChatRefusal};
use lambdaria_shared::moderation::SanctionLength;
use lambdaria_shared::protocol::{ClientMsg, Gesture, Lang, ServerMsg, decode};
use sqlx::PgPool;
use tokio_tungstenite::tungstenite::Message;

use crate::support::chat::{
    Client, Player, account, assert_no_chat_pending, assert_nothing_from, join, next_hidden,
    next_msg, say, send, settings, spawn_server, spawn_server_and_notifier, stored,
};
use crate::support::moderation::{active_mute, lift_now, mute};

/// When the account may write again, as the database says.
async fn held_until(pool: &PgPool, account: i64) -> u64 {
    active_mute(pool, account).await.ends_at
}

/// The next chat frame, skipping presence and movement. It waits for the
/// frame itself, with a limit far above any wait in these tests.
async fn next_told(client: &mut Client) -> ServerMsg {
    let told = async {
        loop {
            let Some(Ok(Message::Text(text))) = client.next().await else {
                panic!("the connection ended");
            };
            let msg = decode(&text).unwrap();
            if matches!(
                msg,
                ServerMsg::Said { .. }
                    | ServerMsg::ChatAccess { .. }
                    | ServerMsg::ChatRefused { .. }
            ) {
                return msg;
            }
        }
    };
    tokio::time::timeout(Duration::from_secs(20), told)
        .await
        .expect("a chat frame")
}

fn access(access: ChatAccess) -> ServerMsg {
    ServerMsg::ChatAccess { access }
}

fn refused(until: u64) -> ServerMsg {
    ServerMsg::ChatRefused {
        reason: ChatRefusal::Muted { until },
    }
}

/// `player` says `text` and it goes through.
async fn assert_may_say(player: &mut Player, text: &str) {
    say(player, text).await;
    let told = next_told(&mut player.client).await;
    assert!(matches!(told, ServerMsg::Said { .. }), "{told:?}");
}

#[sqlx::test]
async fn mute_during_an_open_connection(pool: PgPool) {
    let (ana_id, ana) = account(&pool, "Ana", Lang::Pt, 0).await;
    let (_, bia) = account(&pool, "Bia", Lang::Pt, 0).await;
    let (addr, notifier) = spawn_server_and_notifier(settings(), Some(pool.clone())).await;
    let mut a = join(addr, Some(&ana), Lang::Pt).await;
    let mut b = join(addr, Some(&bia), Lang::Pt).await;
    assert_eq!(a.access, ChatAccess::Open);

    mute(&pool, ana_id, SanctionLength::Hour1).await;
    assert!(notifier.sanctions_changed(ana_id));
    let until = held_until(&pool, ana_id).await;
    assert_eq!(
        next_told(&mut a.client).await,
        access(ChatAccess::Muted { until })
    );
    say(&mut a, "oi").await;
    assert_eq!(next_told(&mut a.client).await, refused(until));
    assert_nothing_from(&mut b, a.id).await;
    assert_eq!(stored(&pool).await, 0);

    // Replaced by a longer one: the new end at once.
    mute(&pool, ana_id, SanctionLength::Hours24).await;
    assert!(notifier.sanctions_changed(ana_id));
    let longer = held_until(&pool, ana_id).await;
    assert!(longer > until);
    assert_eq!(
        next_told(&mut a.client).await,
        access(ChatAccess::Muted { until: longer })
    );

    // A new connection is told right after its `Welcome`.
    let again = join(addr, Some(&ana), Lang::Pt).await;
    assert_eq!(again.access, ChatAccess::Muted { until: longer });
    // Bia was never held.
    assert_may_say(&mut b, "oi").await;
}

/// The notice never comes: the insert still refuses, and the refusal brings
/// the connection up to date. (A ban ends it instead: `tests/it/ban.rs`.)
#[sqlx::test]
async fn mute_holds_when_the_notice_is_lost(pool: PgPool) {
    let addr = spawn_server(settings(), Some(pool.clone())).await;
    let (ana_id, ana) = account(&pool, "Ana", Lang::Pt, 0).await;
    let (_, bia) = account(&pool, "Bia", Lang::Pt, 0).await;
    let mut a = join(addr, Some(&ana), Lang::Pt).await;
    let mut b = join(addr, Some(&bia), Lang::Pt).await;
    assert_eq!(a.access, ChatAccess::Open);
    mute(&pool, ana_id, SanctionLength::Hour1).await;
    let until = held_until(&pool, ana_id).await;

    say(&mut a, "oi").await;
    assert_eq!(next_told(&mut a.client).await, refused(until));
    assert_eq!(
        next_told(&mut a.client).await,
        access(ChatAccess::Muted { until })
    );
    // From here on the connection itself refuses.
    say(&mut a, "oi").await;
    assert_eq!(next_told(&mut a.client).await, refused(until));
    assert_nothing_from(&mut b, a.id).await;
    // Not in the table a report copies its context from, either.
    assert_eq!(stored(&pool).await, 0);
}

/// The chat opens at the mute's real end: not before it, by the database's
/// clock, and with no notice.
#[sqlx::test]
async fn mute_ends_by_itself(pool: PgPool) {
    let (ana_id, ana) = account(&pool, "Ana", Lang::Pt, 0).await;
    let (addr, notifier) = spawn_server_and_notifier(settings(), Some(pool.clone())).await;
    let mut a = join(addr, Some(&ana), Lang::Pt).await;
    // Cut short in the database, which has no length this small; Tokio's
    // clock cannot be moved instead, as the database would not follow it.
    // Long enough for a slow machine to tell the mute before it ends, and
    // well within the limit of `next_told`.
    let id = mute(&pool, ana_id, SanctionLength::Hour1).await;
    let (until,): (i64,) = sqlx::query_as(
        "UPDATE sanctions SET ends_at = clock_timestamp() + interval '10 seconds' WHERE id = $1
         RETURNING ceil(extract(epoch FROM ends_at))::bigint",
    )
    .bind(id)
    .fetch_one(&pool)
    .await
    .unwrap();
    let until = until.unsigned_abs();
    assert!(notifier.sanctions_changed(ana_id));
    assert_eq!(
        next_told(&mut a.client).await,
        access(ChatAccess::Muted { until })
    );

    assert_eq!(next_told(&mut a.client).await, access(ChatAccess::Open));
    let (ended,): (bool,) =
        sqlx::query_as("SELECT ends_at <= clock_timestamp() FROM sanctions WHERE id = $1")
            .bind(id)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert!(ended, "opened before the end");
    // Told it is open, so the very next message goes through.
    assert_may_say(&mut a, "oi").await;
}

#[sqlx::test]
async fn lift_opens_the_chat_at_once(pool: PgPool) {
    let (ana_id, ana) = account(&pool, "Ana", Lang::Pt, 0).await;
    let (addr, notifier) = spawn_server_and_notifier(settings(), Some(pool.clone())).await;
    let id = mute(&pool, ana_id, SanctionLength::Days7).await;
    let mut a = join(addr, Some(&ana), Lang::Pt).await;
    assert!(matches!(a.access, ChatAccess::Muted { .. }));

    lift_now(&pool, id).await;
    assert!(notifier.sanctions_changed(ana_id));
    assert_eq!(next_told(&mut a.client).await, access(ChatAccess::Open));
    assert_may_say(&mut a, "oi").await;
}

/// Lifting a mute gives back what it covered: a new account still waits,
/// and still needs its first chapter.
#[sqlx::test]
async fn lift_gives_back_the_wait_and_the_lesson(pool: PgPool) {
    const WAIT: u64 = 24 * 3_600;
    let (addr, notifier) = spawn_server_and_notifier(
        Settings {
            new_account_chat_wait: Duration::from_secs(WAIT),
            new_account_needs_lesson: true,
            ..settings()
        },
        Some(pool.clone()),
    )
    .await;
    for (name, done_secs_ago) in [("Ana", 0), ("Bia", 2 * WAIT)] {
        let (id, cookie) = account(&pool, name, Lang::Pt, done_secs_ago).await;
        let given = mute(&pool, id, SanctionLength::Hour1).await;
        let mut player = join(addr, Some(&cookie), Lang::Pt).await;
        assert!(matches!(player.access, ChatAccess::Muted { .. }));

        lift_now(&pool, given).await;
        assert!(notifier.sanctions_changed(id));
        let told = next_told(&mut player.client).await;
        if done_secs_ago == 0 {
            assert!(
                matches!(
                    told,
                    ServerMsg::ChatAccess {
                        access: ChatAccess::NewAccount {
                            needs_lesson: true,
                            ..
                        }
                    }
                ),
                "{told:?}"
            );
        } else {
            assert_eq!(told, access(ChatAccess::NeedsLesson));
        }
    }
}

#[sqlx::test]
async fn muted_typing_is_silent(pool: PgPool) {
    let (ana_id, ana) = account(&pool, "Ana", Lang::Pt, 0).await;
    let (_, bia) = account(&pool, "Bia", Lang::Pt, 0).await;
    let addr = spawn_server(settings(), Some(pool.clone())).await;
    mute(&pool, ana_id, SanctionLength::Hour1).await;
    let mut a = join(addr, Some(&ana), Lang::Pt).await;
    let mut b = join(addr, Some(&bia), Lang::Pt).await;

    send(&mut a, ClientMsg::ChatTyping).await;
    // Ana's own answer comes back first, so the server is done with the
    // frame before Bia's check.
    assert_no_chat_pending(&mut a).await;
    assert_nothing_from(&mut b, a.id).await;
}

/// A mute closes the chat and nothing else.
#[sqlx::test]
async fn muted_player_can_still_report(pool: PgPool) {
    let (ana_id, ana) = account(&pool, "Ana", Lang::Pt, 0).await;
    let (_, bia) = account(&pool, "Bia", Lang::Pt, 0).await;
    let addr = spawn_server(settings(), Some(pool.clone())).await;
    mute(&pool, ana_id, SanctionLength::Hour1).await;
    let mut a = join(addr, Some(&ana), Lang::Pt).await;
    let mut b = join(addr, Some(&bia), Lang::Pt).await;

    // Still reads the chat...
    assert_may_say(&mut b, "oi").await;
    let told = next_told(&mut a.client).await;
    let ServerMsg::Said { id, msg, .. } = told else {
        panic!("expected Bia's message, got {told:?}");
    };
    assert_eq!(id, b.id);
    // ...reports...
    send(
        &mut a,
        ClientMsg::Report {
            id: b.id,
            msg: Some(msg),
            category: None,
            details: None,
            also_mute: false,
        },
    )
    .await;
    loop {
        match next_msg(&mut a.client).await {
            ServerMsg::Reported => break,
            msg @ ServerMsg::ChatRefused { .. } => panic!("{msg:?}"),
            _ => {}
        }
    }
    // ...makes gestures...
    send(
        &mut a,
        ClientMsg::Gesture {
            gesture: Gesture::Wave,
        },
    )
    .await;
    loop {
        if let ServerMsg::Gesture { id, .. } = next_msg(&mut b.client).await {
            assert_eq!(id, a.id);
            break;
        }
    }
    // ...and blocks.
    send(&mut a, ClientMsg::Block { id: b.id }).await;
    assert_eq!(next_hidden(&mut a.client).await, vec![b.id]);
}

/// Settings whose connections read their sanctions again very often.
fn checking_often() -> Settings {
    Settings {
        sanctions_check: Duration::from_millis(200),
        ..settings()
    }
}

/// Settings whose connections never do, within a test: what they are told
/// comes from the timer of the mute alone.
fn never_checking() -> Settings {
    Settings {
        sanctions_check: Duration::from_secs(3_600),
        ..settings()
    }
}

/// Moves the end of a sanction to `secs` from now, shorter than any real
/// length, and returns the end the client is told.
async fn cut_to(pool: &PgPool, sanction: i64, secs: i32) -> u64 {
    let (until,): (i64,) = sqlx::query_as(
        "UPDATE sanctions SET ends_at = clock_timestamp() + make_interval(secs => $2)
         WHERE id = $1 RETURNING ceil(extract(epoch FROM ends_at))::bigint",
    )
    .bind(sanction)
    .bind(f64::from(secs))
    .fetch_one(pool)
    .await
    .unwrap();
    until.unsigned_abs()
}

/// No notice and no message: the connection finds the mute by itself, and
/// from then on "typing" is not passed on either.
#[sqlx::test]
async fn lost_notice_of_a_mute_still_silences_typing(pool: PgPool) {
    let addr = spawn_server(checking_often(), Some(pool.clone())).await;
    let (ana_id, ana) = account(&pool, "Ana", Lang::Pt, 0).await;
    let (_, bia) = account(&pool, "Bia", Lang::Pt, 0).await;
    let mut a = join(addr, Some(&ana), Lang::Pt).await;
    let mut b = join(addr, Some(&bia), Lang::Pt).await;
    assert_eq!(a.access, ChatAccess::Open);

    mute(&pool, ana_id, SanctionLength::Hour1).await;
    let until = held_until(&pool, ana_id).await;
    assert_eq!(
        next_told(&mut a.client).await,
        access(ChatAccess::Muted { until })
    );
    send(&mut a, ClientMsg::ChatTyping).await;
    assert_no_chat_pending(&mut a).await;
    assert_nothing_from(&mut b, a.id).await;
}

/// The lift's notice is lost: the chat opens with no reconnect.
#[sqlx::test]
async fn lost_notice_of_a_lift_still_opens_the_chat(pool: PgPool) {
    let addr = spawn_server(checking_often(), Some(pool.clone())).await;
    let (ana_id, ana) = account(&pool, "Ana", Lang::Pt, 0).await;
    let id = mute(&pool, ana_id, SanctionLength::Days7).await;
    let mut a = join(addr, Some(&ana), Lang::Pt).await;
    assert!(matches!(a.access, ChatAccess::Muted { .. }));

    lift_now(&pool, id).await;
    assert_eq!(next_told(&mut a.client).await, access(ChatAccess::Open));
    assert_may_say(&mut a, "oi").await;
}

/// The check says nothing while nothing changes, and a busy connection does
/// not put it off: the next chat frame is the mute, although Ana never stops
/// sending.
#[sqlx::test]
async fn a_busy_connection_still_checks_and_repeats_nothing(pool: PgPool) {
    let addr = spawn_server(checking_often(), Some(pool.clone())).await;
    let (ana_id, ana) = account(&pool, "Ana", Lang::Pt, 0).await;
    let mut a = join(addr, Some(&ana), Lang::Pt).await;

    let mut until = None;
    // One message every 20 ms, ten times within one period.
    let mut beat = tokio::time::interval(Duration::from_millis(20));
    let told = async {
        for turn in 0.. {
            beat.tick().await;
            if turn == 50 {
                // Several checks later, with nothing to tell.
                mute(&pool, ana_id, SanctionLength::Hour1).await;
                until = Some(held_until(&pool, ana_id).await);
            }
            send(&mut a, ClientMsg::Ping { nonce: turn }).await;
            loop {
                match next_msg(&mut a.client).await {
                    ServerMsg::Pong { .. } => break,
                    ServerMsg::ChatAccess { access } => return access,
                    _ => {}
                }
            }
        }
        unreachable!("the loop has no end")
    };
    let told = tokio::time::timeout(Duration::from_secs(20), told)
        .await
        .expect("told of the mute");
    let until = until.expect("told before the mute");
    assert_eq!(told, ChatAccess::Muted { until });
}

/// The database fails for a while: the player keeps playing, hears nothing
/// of it, and the check goes on afterwards.
#[sqlx::test]
async fn a_failed_check_keeps_the_player_and_tries_again(pool: PgPool) {
    let addr = spawn_server(checking_often(), Some(pool.clone())).await;
    let (ana_id, ana) = account(&pool, "Ana", Lang::Pt, 0).await;
    mute(&pool, ana_id, SanctionLength::Hour1).await;
    let mut a = join(addr, Some(&ana), Lang::Pt).await;
    let until = held_until(&pool, ana_id).await;
    assert_eq!(a.access, ChatAccess::Muted { until });

    let rename = async |from: &str, to: &str| {
        sqlx::raw_sql(sqlx::AssertSqlSafe(format!(
            "ALTER TABLE {from} RENAME TO {to}"
        )))
        .execute(&pool)
        .await
        .unwrap();
    };
    rename("sanctions", "sanctions_gone").await;
    // About ten periods of failed reads. The wait is only for them to
    // happen: a slow machine makes fewer, and the test still passes.
    for _ in 0..40 {
        tokio::time::sleep(Duration::from_millis(50)).await;
        send(&mut a, ClientMsg::Ping { nonce: 0 }).await;
        loop {
            match next_msg(&mut a.client).await {
                ServerMsg::Pong { .. } => break,
                msg @ (ServerMsg::ChatAccess { .. } | ServerMsg::Error { .. }) => {
                    panic!("told of a failed check: {msg:?}")
                }
                _ => {}
            }
        }
    }
    rename("sanctions_gone", "sanctions").await;

    mute(&pool, ana_id, SanctionLength::Hours24).await;
    let longer = held_until(&pool, ana_id).await;
    assert_eq!(
        next_told(&mut a.client).await,
        access(ChatAccess::Muted { until: longer })
    );
}

/// A short mute was replaced by a longer one and the notice was lost: when
/// the short one ends, the client is told the new end, and never `Open`.
#[sqlx::test]
async fn a_mute_that_goes_on_never_shows_as_open(pool: PgPool) {
    let addr = spawn_server(never_checking(), Some(pool.clone())).await;
    let (ana_id, ana) = account(&pool, "Ana", Lang::Pt, 0).await;
    let id = mute(&pool, ana_id, SanctionLength::Hour1).await;
    let until = cut_to(&pool, id, 10).await;
    let mut a = join(addr, Some(&ana), Lang::Pt).await;
    assert_eq!(a.access, ChatAccess::Muted { until });

    mute(&pool, ana_id, SanctionLength::Hours24).await;
    let longer = held_until(&pool, ana_id).await;
    assert_eq!(
        next_told(&mut a.client).await,
        access(ChatAccess::Muted { until: longer })
    );
}
