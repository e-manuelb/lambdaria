//! Mute and block (M2 Task 11, ADR 027): applied by the room when it
//! delivers chat and gestures, stored per account, kept for the
//! connection only for guests, and carried through doors.
//!
//! The tests need a PostgreSQL through `DATABASE_URL`, as in
//! `tests/it/chat.rs`; each gets a fresh database with the migrations applied.

use std::time::Duration;

use futures_util::{SinkExt, StreamExt};
use lambdaria_shared::protocol::{
    ChatRefusal, ClientMsg, DIAGONAL_STEP_MS, ErrorCode, Gesture, Lang, PlayerId, RoomKind,
    ServerMsg, TilePos, encode,
};
use sqlx::PgPool;

use crate::support::chat::{
    FRAME_WAIT, Player, account, assert_nothing_from, connect, hold_the_clock, join, next_hidden,
    next_msg, pause_clock, progress_and_hidden, say, say_and_read, send, settings, spawn_server,
};
use tokio_tungstenite::tungstenite::Message;
use tokio_tungstenite::tungstenite::protocol::frame::coding::CloseCode;

/// The next `Said` or `Gesture` from `from`, skipping everything else.
async fn next_from(player: &mut Player, from: PlayerId) -> ServerMsg {
    loop {
        let msg = next_msg(&mut player.client).await;
        if let ServerMsg::Said { id, .. } | ServerMsg::Gesture { id, .. } = msg
            && id == from
        {
            return msg;
        }
    }
}

/// `player` says `text` and reads it back.
async fn speak(player: &mut Player, text: &str) {
    let said = say_and_read(player, text).await;
    assert!(
        matches!(&said, ServerMsg::Said { id, .. } if *id == player.id),
        "{said:?}"
    );
}

/// `player` waves and reads its own gesture back.
async fn wave(player: &mut Player) {
    send(
        player,
        ClientMsg::Gesture {
            gesture: Gesture::Wave,
        },
    )
    .await;
    let id = player.id;
    next_from(player, id).await;
}

/// `(muter, muted)` rows of `mutes`, sorted.
async fn mutes(pool: &PgPool) -> Vec<(i64, i64)> {
    sqlx::query_as("SELECT muter_id, muted_id FROM mutes ORDER BY 1, 2")
        .fetch_all(pool)
        .await
        .unwrap()
}

/// `(blocker, blocked)` rows of `blocks`, sorted.
async fn blocks(pool: &PgPool) -> Vec<(i64, i64)> {
    sqlx::query_as("SELECT blocker_id, blocked_id FROM blocks ORDER BY 1, 2")
        .fetch_all(pool)
        .await
        .unwrap()
}

#[sqlx::test]
async fn muted_player_said_not_delivered_to_muter(pool: PgPool) {
    let (ana_id, ana) = account(&pool, "Ana", Lang::Pt, 0).await;
    let (bia_id, bia) = account(&pool, "Bia", Lang::Pt, 0).await;
    let addr = spawn_server(settings(), Some(pool.clone())).await;
    let mut a = join(addr, Some(&ana), Lang::Pt).await;
    let mut b = join(addr, Some(&bia), Lang::Pt).await;
    assert!(a.hidden.is_empty());

    send(&mut a, ClientMsg::Mute { id: b.id }).await;
    assert_eq!(next_hidden(&mut a.client).await, vec![b.id]);
    assert_eq!(mutes(&pool).await, vec![(ana_id, bia_id)]);

    // Neither B's chat nor B's gestures reach A; B still gets its own.
    speak(&mut b, "você me ouve?").await;
    wave(&mut b).await;
    assert_nothing_from(&mut a, b.id).await;

    // A mute is one way: B still hears A.
    speak(&mut a, "oi").await;
    assert!(matches!(
        next_from(&mut b, a.id).await,
        ServerMsg::Said { .. }
    ));
}

#[sqlx::test]
async fn mute_persists_across_reconnect(pool: PgPool) {
    let (_, ana) = account(&pool, "Ana", Lang::Pt, 0).await;
    let (_, bia) = account(&pool, "Bia", Lang::Pt, 0).await;
    let addr = spawn_server(settings(), Some(pool.clone())).await;
    let mut a = join(addr, Some(&ana), Lang::Pt).await;
    let mut b = join(addr, Some(&bia), Lang::Pt).await;
    send(&mut a, ClientMsg::Mute { id: b.id }).await;
    assert_eq!(next_hidden(&mut a.client).await, vec![b.id]);

    // A reloads: the mute is stored, so the new connection starts with it.
    drop(a);
    let mut a = join(addr, Some(&ana), Lang::Pt).await;
    assert_eq!(a.hidden, vec![b.id]);
    speak(&mut b, "ainda aí?").await;
    assert_nothing_from(&mut a, b.id).await;
}

#[sqlx::test]
async fn unmute_restores_delivery(pool: PgPool) {
    let (_, ana) = account(&pool, "Ana", Lang::Pt, 0).await;
    let (_, bia) = account(&pool, "Bia", Lang::Pt, 0).await;
    let addr = spawn_server(settings(), Some(pool.clone())).await;
    let mut a = join(addr, Some(&ana), Lang::Pt).await;
    let mut b = join(addr, Some(&bia), Lang::Pt).await;
    send(&mut a, ClientMsg::Mute { id: b.id }).await;
    assert_eq!(next_hidden(&mut a.client).await, vec![b.id]);

    send(&mut a, ClientMsg::Unmute { id: b.id }).await;
    assert_eq!(next_hidden(&mut a.client).await, Vec::<PlayerId>::new());
    assert!(mutes(&pool).await.is_empty());
    speak(&mut b, "de volta").await;
    assert!(matches!(
        next_from(&mut a, b.id).await,
        ServerMsg::Said { .. }
    ));
}

#[sqlx::test]
async fn guest_mute_lasts_for_connection_only(pool: PgPool) {
    let (_, bia) = account(&pool, "Bia", Lang::Pt, 0).await;
    let (_, caio) = account(&pool, "Caio", Lang::Pt, 0).await;
    let addr = spawn_server(settings(), Some(pool.clone())).await;
    let mut b = join(addr, Some(&bia), Lang::Pt).await;
    let mut c = join(addr, Some(&caio), Lang::Pt).await;
    let mut guest = join(addr, None, Lang::Pt).await;

    // A guest mutes an account: it works, for this connection.
    send(&mut guest, ClientMsg::Mute { id: b.id }).await;
    assert_eq!(next_hidden(&mut guest.client).await, vec![b.id]);
    speak(&mut b, "olá").await;
    assert_nothing_from(&mut guest, b.id).await;
    assert!(mutes(&pool).await.is_empty(), "nothing stored for a guest");

    // An account mutes the guest: also for this connection only, since a
    // guest has no account to store it against.
    send(&mut c, ClientMsg::Mute { id: guest.id }).await;
    assert_eq!(next_hidden(&mut c.client).await, vec![guest.id]);
    wave(&mut guest).await;
    assert_nothing_from(&mut c, guest.id).await;
    assert!(mutes(&pool).await.is_empty());

    // The guest reloads: a new guest, who hears B again.
    drop(guest);
    let mut guest = join(addr, None, Lang::Pt).await;
    assert!(guest.hidden.is_empty());
    speak(&mut b, "olá de novo").await;
    assert!(matches!(
        next_from(&mut guest, b.id).await,
        ServerMsg::Said { .. }
    ));
}

#[sqlx::test]
async fn block_hides_both_ways(pool: PgPool) {
    let (ana_id, ana) = account(&pool, "Ana", Lang::Pt, 0).await;
    let (bia_id, bia) = account(&pool, "Bia", Lang::Pt, 0).await;
    let addr = spawn_server(settings(), Some(pool.clone())).await;
    let mut a = join(addr, Some(&ana), Lang::Pt).await;
    let mut b = join(addr, Some(&bia), Lang::Pt).await;

    send(&mut a, ClientMsg::Block { id: b.id }).await;
    assert_eq!(next_hidden(&mut a.client).await, vec![b.id]);
    assert_eq!(next_hidden(&mut b.client).await, vec![a.id]);
    assert_eq!(blocks(&pool).await, vec![(ana_id, bia_id)]);

    speak(&mut b, "oi?").await;
    wave(&mut b).await;
    assert_nothing_from(&mut a, b.id).await;
    speak(&mut a, "tchau").await;
    wave(&mut a).await;
    assert_nothing_from(&mut b, a.id).await;

    // Stored: a reload of the blocked side starts hidden too.
    drop(b);
    let mut b = join(addr, Some(&bia), Lang::Pt).await;
    assert_eq!(next_hidden(&mut a.client).await, vec![b.id]);
    assert_eq!(b.hidden, vec![a.id]);

    // Unblock: both hear each other again.
    send(&mut a, ClientMsg::Unblock { id: b.id }).await;
    assert_eq!(next_hidden(&mut a.client).await, Vec::<PlayerId>::new());
    assert_eq!(next_hidden(&mut b.client).await, Vec::<PlayerId>::new());
    assert!(blocks(&pool).await.is_empty());
    speak(&mut a, "voltei").await;
    assert!(matches!(
        next_from(&mut b, a.id).await,
        ServerMsg::Said { .. }
    ));
    speak(&mut b, "eu também").await;
    assert!(matches!(
        next_from(&mut a, b.id).await,
        ServerMsg::Said { .. }
    ));
}

#[sqlx::test]
async fn block_of_guest_is_refused(pool: PgPool) {
    let (_, ana) = account(&pool, "Ana", Lang::Pt, 0).await;
    let addr = spawn_server(settings(), Some(pool.clone())).await;
    let mut a = join(addr, Some(&ana), Lang::Pt).await;
    let mut guest = join(addr, None, Lang::Pt).await;

    // An account cannot block a guest, and a guest cannot block anyone:
    // both are ignored, with no `Hidden` and nothing stored.
    send(&mut a, ClientMsg::Block { id: guest.id }).await;
    send(&mut guest, ClientMsg::Block { id: a.id }).await;
    wave(&mut guest).await;
    assert!(matches!(
        next_from(&mut a, guest.id).await,
        ServerMsg::Gesture { .. }
    ));
    speak(&mut a, "oi").await;
    assert!(matches!(
        next_from(&mut guest, a.id).await,
        ServerMsg::Said { .. }
    ));
    assert_nothing_from(&mut a, guest.id).await;
    assert_nothing_from(&mut guest, a.id).await;
    assert!(blocks(&pool).await.is_empty());
}

/// The study room's door on the plaza (as in `tests/it/chat.rs`).
const STUDY_DOOR: TilePos = TilePos { x: 10, y: 12 };

/// Walks to the study room's door, goes in, and returns the hidden list
/// that follows the room's Welcome and chat access.
async fn enter_study(player: &mut Player) -> Vec<PlayerId> {
    send(player, ClientMsg::MoveTo { to: STUDY_DOOR }).await;
    loop {
        if let ServerMsg::Walk { id, path } = next_msg(&mut player.client).await
            && id == player.id
        {
            // A diagonal step takes longer than a straight one (ADR 032), so
            // wait as if every step were diagonal: the walk is surely over.
            tokio::time::advance(Duration::from_millis(DIAGONAL_STEP_MS) * path.len() as u32).await;
            break;
        }
    }
    send(player, ClientMsg::UseDoor).await;
    loop {
        if let ServerMsg::Welcome { room, .. } = next_msg(&mut player.client).await {
            assert_eq!(room.key, RoomKind::StudyRoom);
            player.room = room;
            break;
        }
    }
    assert!(matches!(
        next_msg(&mut player.client).await,
        ServerMsg::ChatAccess { .. }
    ));
    progress_and_hidden(&mut player.client).await.1
}

#[sqlx::test]
async fn mutes_follow_through_door(pool: PgPool) {
    let (_, ana) = account(&pool, "Ana", Lang::Pt, 0).await;
    let (_, bia) = account(&pool, "Bia", Lang::Pt, 0).await;
    let _clock = pause_clock();
    let clock = hold_the_clock();
    let addr = spawn_server(settings(), Some(pool.clone())).await;
    let mut a = join(addr, Some(&ana), Lang::Pt).await;
    let mut b = join(addr, Some(&bia), Lang::Pt).await;
    let mut guest = join(addr, None, Lang::Pt).await;
    send(&mut a, ClientMsg::Mute { id: b.id }).await;
    assert_eq!(next_hidden(&mut a.client).await, vec![b.id]);
    // The guest's mute lives in its connection, and travels as well.
    send(&mut guest, ClientMsg::Mute { id: b.id }).await;
    assert_eq!(next_hidden(&mut guest.client).await, vec![b.id]);

    // A and the guest go in first: B is not inside yet.
    assert!(enter_study(&mut a).await.is_empty());
    assert!(enter_study(&mut guest).await.is_empty());
    // B comes in after them: both get a fresh list with B on it.
    assert!(enter_study(&mut b).await.is_empty());
    assert_eq!(next_hidden(&mut a.client).await, vec![b.id]);
    assert_eq!(next_hidden(&mut guest.client).await, vec![b.id]);

    speak(&mut b, "estudando?").await;
    wave(&mut b).await;
    assert_nothing_from(&mut a, b.id).await;
    assert_nothing_from(&mut guest, b.id).await;
    drop(clock);
}

#[sqlx::test]
async fn hidden_list_sent_after_welcome(pool: PgPool) {
    let (_, ana) = account(&pool, "Ana", Lang::Pt, 0).await;
    let (_, bia) = account(&pool, "Bia", Lang::Pt, 0).await;
    let (_, caio) = account(&pool, "Caio", Lang::Pt, 0).await;
    let addr = spawn_server(settings(), Some(pool.clone())).await;
    // Every join gets a list, empty when nobody is hidden; `join` checks
    // it comes right after the chat access.
    let mut a = join(addr, Some(&ana), Lang::Pt).await;
    assert!(a.hidden.is_empty());
    let mut b = join(addr, Some(&bia), Lang::Pt).await;
    let mut c = join(addr, Some(&caio), Lang::Pt).await;
    send(&mut a, ClientMsg::Mute { id: c.id }).await;
    assert_eq!(next_hidden(&mut a.client).await, vec![c.id]);
    send(&mut a, ClientMsg::Mute { id: b.id }).await;
    // Sorted by id.
    assert_eq!(next_hidden(&mut a.client).await, vec![b.id, c.id]);

    // A reconnects: the Welcome's list names both, sorted.
    drop(a);
    let a = join(addr, Some(&ana), Lang::Pt).await;
    assert_eq!(a.hidden, vec![b.id, c.id]);
    // The others hide nobody.
    assert_nothing_from(&mut b, a.id).await;
    assert_nothing_from(&mut c, a.id).await;
}

#[sqlx::test]
async fn unknown_player_id_is_ignored(pool: PgPool) {
    let (_, ana) = account(&pool, "Ana", Lang::Pt, 0).await;
    let (_, bia) = account(&pool, "Bia", Lang::Pt, 0).await;
    let addr = spawn_server(settings(), Some(pool.clone())).await;
    let mut a = join(addr, Some(&ana), Lang::Pt).await;
    let mut b = join(addr, Some(&bia), Lang::Pt).await;

    // An id nobody has, and A's own id: nothing changes.
    let nobody = PlayerId(9_999);
    let me = a.id;
    for msg in [
        ClientMsg::Mute { id: nobody },
        ClientMsg::Block { id: nobody },
        ClientMsg::Unmute { id: nobody },
        ClientMsg::Unblock { id: nobody },
        ClientMsg::Mute { id: me },
        ClientMsg::Block { id: me },
    ] {
        send(&mut a, msg).await;
    }
    speak(&mut b, "oi").await;
    assert!(matches!(
        next_from(&mut a, b.id).await,
        ServerMsg::Said { .. }
    ));
    assert_nothing_from(&mut a, b.id).await;
    assert!(mutes(&pool).await.is_empty());
    assert!(blocks(&pool).await.is_empty());
}

#[sqlx::test]
async fn a_block_updates_both_accounts(pool: PgPool) {
    let (_, ana) = account(&pool, "Ana", Lang::Pt, 0).await;
    let (_, bia) = account(&pool, "Bia", Lang::Pt, 0).await;
    let addr = spawn_server(settings(), Some(pool.clone())).await;
    // One account plays on one connection at a time (ADR 039), so each
    // has one here.
    let mut a = join(addr, Some(&ana), Lang::Pt).await;
    let mut b = join(addr, Some(&bia), Lang::Pt).await;

    // A blocks B: the connections of both accounts update.
    send(&mut a, ClientMsg::Block { id: b.id }).await;
    assert_eq!(next_hidden(&mut a.client).await, vec![b.id]);
    assert_eq!(next_hidden(&mut b.client).await, vec![a.id]);

    say(&mut b, "alguém?").await;
    let b_id = b.id;
    next_from(&mut b, b_id).await;
    assert_nothing_from(&mut a, b.id).await;
    speak(&mut a, "não").await;
    assert_nothing_from(&mut b, a.id).await;
}

#[sqlx::test]
async fn deleting_an_account_deletes_its_mutes_and_blocks(pool: PgPool) {
    let (ana, _) = account(&pool, "Ana", Lang::Pt, 0).await;
    let (bia, _) = account(&pool, "Bia", Lang::Pt, 0).await;
    let (caio, _) = account(&pool, "Caio", Lang::Pt, 0).await;
    let rows = [
        ("mutes", ana, bia),
        ("mutes", bia, ana),
        ("mutes", bia, caio),
        ("blocks", ana, caio),
        ("blocks", caio, ana),
        ("blocks", caio, bia),
    ];
    for (table, from, to) in rows {
        // Book ch. 6 (match): one fixed query per table, so no SQL is
        // built from strings.
        let sql = match table {
            "mutes" => "INSERT INTO mutes (muter_id, muted_id) VALUES ($1, $2)",
            _ => "INSERT INTO blocks (blocker_id, blocked_id) VALUES ($1, $2)",
        };
        sqlx::query(sql)
            .bind(from)
            .bind(to)
            .execute(&pool)
            .await
            .unwrap();
    }

    sqlx::query("DELETE FROM accounts WHERE id = $1")
        .bind(ana)
        .execute(&pool)
        .await
        .unwrap();

    // Every row with Ana on either side is gone; the rest stay.
    assert_eq!(mutes(&pool).await, vec![(bia, caio)]);
    assert_eq!(blocks(&pool).await, vec![(caio, bia)]);
}

#[sqlx::test]
async fn forged_ids_from_another_room_are_refused(pool: PgPool) {
    let (_, ana) = account(&pool, "Ana", Lang::Pt, 0).await;
    let (_, bia) = account(&pool, "Bia", Lang::Pt, 0).await;
    let (_, caio) = account(&pool, "Caio", Lang::En, 0).await;
    let addr = spawn_server(settings(), Some(pool.clone())).await;
    let mut a = join(addr, Some(&ana), Lang::Pt).await;
    let mut b = join(addr, Some(&bia), Lang::Pt).await;
    // A real player id, but in the English plaza, not in A's room.
    let c = join(addr, Some(&caio), Lang::En).await;
    assert_ne!(c.room, a.room);

    for msg in [ClientMsg::Mute { id: c.id }, ClientMsg::Block { id: c.id }] {
        send(&mut a, msg).await;
    }
    send(
        &mut a,
        ClientMsg::Report {
            id: c.id,
            msg: None,
            category: None,
            details: None,
            also_mute: true,
        },
    )
    .await;
    // The report is refused; the mute and block are ignored, with no
    // `Hidden` (which `assert_nothing_from` would fail on).
    loop {
        match next_msg(&mut a.client).await {
            ServerMsg::ChatRefused { reason } => {
                assert_eq!(reason, ChatRefusal::Invalid);
                break;
            }
            msg @ (ServerMsg::Hidden { .. } | ServerMsg::Reported) => panic!("{msg:?}"),
            _ => {}
        }
    }
    assert_nothing_from(&mut a, b.id).await;
    assert_nothing_from(&mut b, a.id).await;
    assert!(mutes(&pool).await.is_empty());
    assert!(blocks(&pool).await.is_empty());
    let (reports,): (i64,) = sqlx::query_as("SELECT count(*) FROM reports")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(reports, 0);
}

#[sqlx::test]
async fn mute_hides_gestures_on_the_next_connection(pool: PgPool) {
    let (_, ana) = account(&pool, "Ana", Lang::Pt, 0).await;
    let (_, bia) = account(&pool, "Bia", Lang::Pt, 0).await;
    let addr = spawn_server(settings(), Some(pool.clone())).await;
    let mut phone = join(addr, Some(&ana), Lang::Pt).await;
    let mut b = join(addr, Some(&bia), Lang::Pt).await;

    // A mutes B from the phone.
    send(&mut phone, ClientMsg::Mute { id: b.id }).await;
    assert_eq!(next_hidden(&mut phone.client).await, vec![b.id]);

    // The laptop takes the phone's place (ADR 039) and starts with the
    // stored mute.
    let mut laptop = join(addr, Some(&ana), Lang::Pt).await;
    assert_eq!(laptop.hidden, vec![b.id]);

    // B waves: the laptop does not get the gesture.
    wave(&mut b).await;
    assert_nothing_from(&mut laptop, b.id).await;
}

#[sqlx::test]
async fn join_fails_closed_when_mutes_cannot_be_read(pool: PgPool) {
    let (_, ana) = account(&pool, "Ana", Lang::Pt, 0).await;
    let (_, bia) = account(&pool, "Bia", Lang::Pt, 0).await;
    let addr = spawn_server(settings(), Some(pool.clone())).await;
    let mut b = join(addr, Some(&bia), Lang::Pt).await;
    // This test's own database: without the table, reading the mutes
    // fails, and no other test sees it.
    sqlx::query("ALTER TABLE mutes RENAME TO mutes_gone")
        .execute(&pool)
        .await
        .unwrap();

    // A's connection gets its Hello, a `ServerError`, then a close with
    // 1011 (an unexpected server error; the client reconnects), and never
    // joins (board row 431).
    let mut a = connect(addr, Some(&ana), Lang::Pt).await;
    assert!(matches!(next_msg(&mut a).await, ServerMsg::Hello { .. }));
    assert_eq!(
        next_msg(&mut a).await,
        ServerMsg::Error {
            code: ErrorCode::ServerError
        }
    );
    let frame = tokio::time::timeout(FRAME_WAIT, a.next())
        .await
        .expect("a frame within FRAME_WAIT");
    match frame {
        Some(Ok(Message::Close(Some(close)))) => assert_eq!(close.code, CloseCode::Error),
        other => panic!("expected a close with 1011, got {other:?}"),
    }
    // Nobody in the plaza saw A come in: B's refused move (water) comes
    // back through the room with no `Joined` before it.
    send(
        &mut b,
        ClientMsg::MoveTo {
            to: TilePos { x: 500, y: 500 },
        },
    )
    .await;
    loop {
        match next_msg(&mut b.client).await {
            ServerMsg::Joined { player, .. } => panic!("{player:?} joined"),
            ServerMsg::Corrected { .. } => break,
            _ => {}
        }
    }

    // A guest, who reads no mutes, still joins.
    let guest = join(addr, None, Lang::Pt).await;
    assert!(guest.hidden.is_empty());

    // Once the database is back, A's next login joins as usual: the
    // failed one left no seat behind.
    sqlx::query("ALTER TABLE mutes_gone RENAME TO mutes")
        .execute(&pool)
        .await
        .unwrap();
    let mut a = join(addr, Some(&ana), Lang::Pt).await;
    let ping = encode(&ClientMsg::Ping { nonce: 5 });
    a.client.send(Message::text(ping)).await.unwrap();
    assert_eq!(next_msg(&mut a.client).await, ServerMsg::Pong { nonce: 5 });
}

/// A block is stored, but the lists cannot be read after it: nobody plays on
/// with the old list. Both connections end, and read the new one when they
/// come back.
#[sqlx::test]
async fn a_change_that_cannot_be_read_ends_the_connection(pool: PgPool) {
    let (ana_id, ana) = account(&pool, "Ana", Lang::Pt, 0).await;
    let (bia_id, bia) = account(&pool, "Bia", Lang::Pt, 0).await;
    let addr = spawn_server(settings(), Some(pool.clone())).await;
    let mut a = join(addr, Some(&ana), Lang::Pt).await;
    let mut b = join(addr, Some(&bia), Lang::Pt).await;

    // A block writes `blocks` only; the list is read from both tables.
    let mut held = pool.begin().await.unwrap();
    sqlx::query("LOCK TABLE mutes IN ACCESS EXCLUSIVE MODE")
        .execute(&mut *held)
        .await
        .unwrap();
    send(&mut b, ClientMsg::Block { id: a.id }).await;
    for player in [&mut a, &mut b] {
        // What the room had sent before is still on its way.
        let told = async {
            while next_msg(&mut player.client).await
                != (ServerMsg::Error {
                    code: ErrorCode::ServerError,
                })
            {}
            player.client.next().await
        };
        let last = tokio::time::timeout(Duration::from_secs(10), told)
            .await
            .expect("the connection ends while the lock is held");
        match last {
            Some(Ok(Message::Close(Some(close)))) => assert_eq!(close.code, CloseCode::Error),
            other => panic!("expected a close with 1011, got {other:?}"),
        }
    }
    held.rollback().await.unwrap();
    assert_eq!(blocks(&pool).await, vec![(bia_id, ana_id)]);

    drop((a, b));
    let b = join(addr, Some(&bia), Lang::Pt).await;
    let a = join(addr, Some(&ana), Lang::Pt).await;
    assert_eq!(a.hidden, vec![b.id]);
}
