//! The chat mute (M9 Task 5): a muted account cannot write, whatever its
//! connection knows; it is told when a mute starts, ends and is lifted; and
//! it can still walk, report and block.
//!
//! No route gives a sanction yet (M9 Task 7), so the tests store one and
//! send the notice the route will send. They need a PostgreSQL through
//! `DATABASE_URL`, as in `tests/chat.rs`; each gets a fresh database with
//! the migrations applied.

use std::time::Duration;

use futures_util::StreamExt;
use lambdaria_server::Settings;
use lambdaria_server::moderation::sanctions::{NewSanction, apply, chat_state, lift};
use lambdaria_shared::chat::{ChatAccess, ChatRefusal};
use lambdaria_shared::moderation::{
    ModMessage, ReportCategory, Role, SanctionKind, SanctionLength,
};
use lambdaria_shared::protocol::{ClientMsg, ErrorCode, Gesture, Lang, ServerMsg, decode};
use sqlx::PgPool;
use tokio_tungstenite::tungstenite::Message;
use tokio_tungstenite::tungstenite::protocol::frame::coding::CloseCode;

mod support;

use support::chat::{
    Client, Player, account, assert_no_chat_pending, assert_nothing_from, connect, join,
    next_hidden, next_msg, say, send, settings, spawn_server, spawn_server_and_notifier, stored,
};

/// Gives `target` a sanction, as the panel will, and returns its id.
async fn sanction(pool: &PgPool, target: i64, kind: SanctionKind, length: SanctionLength) -> i64 {
    let new = NewSanction {
        target,
        report: None,
        kind,
        rule: ReportCategory::Spam,
        message: ModMessage::parse("Please stop.").unwrap(),
        length,
        // Who gives it does not matter here.
        actor: target,
        actor_role: Role::Owner,
    };
    let mut tx = pool.begin().await.unwrap();
    let id = apply(&mut tx, &new).await.unwrap();
    tx.commit().await.unwrap();
    id
}

async fn mute(pool: &PgPool, target: i64, length: SanctionLength) -> i64 {
    sanction(pool, target, SanctionKind::ChatMute, length).await
}

async fn lift_now(pool: &PgPool, id: i64) {
    let mut tx = pool.begin().await.unwrap();
    assert!(lift(&mut tx, id).await.unwrap(), "it was active");
    tx.commit().await.unwrap();
}

/// When the account may write again, as the database says.
async fn held_until(pool: &PgPool, account: i64) -> u64 {
    chat_state(pool, account).await.unwrap().unwrap().until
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
/// the connection up to date. The same for a ban, whose own end is shown.
#[sqlx::test]
async fn mute_holds_when_the_notice_is_lost(pool: PgPool) {
    let addr = spawn_server(settings(), Some(pool.clone())).await;
    let (_, bia) = account(&pool, "Bia", Lang::Pt, 0).await;
    let mut b = join(addr, Some(&bia), Lang::Pt).await;
    for (name, kind, length) in [
        ("Ana", SanctionKind::ChatMute, SanctionLength::Hour1),
        ("Caio", SanctionKind::Ban, SanctionLength::Days7),
    ] {
        let (id, cookie) = account(&pool, name, Lang::Pt, 0).await;
        let mut player = join(addr, Some(&cookie), Lang::Pt).await;
        assert_eq!(player.access, ChatAccess::Open);
        sanction(&pool, id, kind, length).await;
        let until = held_until(&pool, id).await;

        say(&mut player, "oi").await;
        assert_eq!(next_told(&mut player.client).await, refused(until));
        assert_eq!(
            next_told(&mut player.client).await,
            access(ChatAccess::Muted { until })
        );
        // From here on the connection itself refuses.
        say(&mut player, "oi").await;
        assert_eq!(next_told(&mut player.client).await, refused(until));
        assert_nothing_from(&mut b, player.id).await;
    }
    // Not in the table a report copies its context from, either.
    assert_eq!(stored(&pool).await, 0);
}

/// Under a mute and a longer ban, the end shown is when the account may
/// really write again.
#[sqlx::test]
async fn the_later_end_is_shown(pool: PgPool) {
    let (ana_id, ana) = account(&pool, "Ana", Lang::Pt, 0).await;
    let addr = spawn_server(settings(), Some(pool.clone())).await;
    mute(&pool, ana_id, SanctionLength::Hour1).await;
    let mute_end = held_until(&pool, ana_id).await;
    sanction(&pool, ana_id, SanctionKind::Ban, SanctionLength::Days7).await;
    let ban_end = held_until(&pool, ana_id).await;
    assert!(ban_end > mute_end);
    let a = join(addr, Some(&ana), Lang::Pt).await;
    assert_eq!(a.access, ChatAccess::Muted { until: ban_end });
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

/// When the sanctions cannot be read at the join, the connection is closed
/// with 1011 and the client reconnects: not knowing never opens the chat.
#[sqlx::test]
async fn failed_sanctions_read_closes_the_join(pool: PgPool) {
    let (_, ana) = account(&pool, "Ana", Lang::Pt, 0).await;
    let addr = spawn_server(settings(), Some(pool.clone())).await;
    // Only the sanctions fail; the session and the other reads still work.
    sqlx::query("ALTER TABLE sanctions RENAME TO sanctions_gone")
        .execute(&pool)
        .await
        .unwrap();
    let mut a = connect(addr, Some(&ana), Lang::Pt).await;
    assert!(matches!(next_msg(&mut a).await, ServerMsg::Hello { .. }));
    assert_eq!(
        next_msg(&mut a).await,
        ServerMsg::Error {
            code: ErrorCode::ServerError
        }
    );
    match a.next().await {
        Some(Ok(Message::Close(Some(close)))) => assert_eq!(close.code, CloseCode::Error),
        other => panic!("expected a close with 1011, got {other:?}"),
    }
}
