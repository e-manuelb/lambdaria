//! The chat mute (M9 Task 5): a muted account cannot write, whatever its
//! connection knows; it is told when a mute starts, ends and is lifted; and
//! it can still walk, report and block.
//!
//! The tests store the sanctions themselves and send the notice the panel's
//! routes send (`tests/moderation.rs` tests those). They need a PostgreSQL
//! through `DATABASE_URL`, as in `tests/chat.rs`; each gets a fresh database
//! with the migrations applied.

use std::time::Duration;

use futures_util::StreamExt;
use lambdaria_server::Settings;
use lambdaria_shared::chat::{ChatAccess, ChatRefusal};
use lambdaria_shared::moderation::SanctionLength;
use lambdaria_shared::protocol::{ClientMsg, Gesture, Lang, ServerMsg, decode};
use sqlx::PgPool;
use tokio_tungstenite::tungstenite::Message;

mod support;

use support::chat::{
    Client, Player, account, assert_no_chat_pending, assert_nothing_from, join, next_hidden,
    next_msg, say, send, settings, spawn_server, spawn_server_and_notifier, stored,
};
use support::moderation::{active_mute, lift_now, mute};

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
/// the connection up to date. (A ban ends it instead: `tests/ban.rs`.)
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
