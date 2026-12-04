//! The typing indicator (M2 Task 16b): `ChatTyping` is relayed to the
//! typist's room as `Typing`, to everyone who hears them but the typist,
//! ignored from guests, counted in the per-connection rate limit, and
//! never stored.
//!
//! The tests with an account need a PostgreSQL through `DATABASE_URL`, as
//! in `tests/chat.rs`; each gets a fresh database with the migrations
//! applied.

use std::time::Duration;

use futures_util::StreamExt;
use lambdaria_server::Settings;
use lambdaria_shared::protocol::{ClientMsg, Lang, PlayerId, ServerMsg, TilePos, encode};
use sqlx::PgPool;
use tokio_tungstenite::tungstenite::Message;
use tokio_tungstenite::tungstenite::protocol::frame::coding::CloseCode;

mod support;

use support::chat::{
    Player, account, assert_no_chat_pending, assert_nothing_from, join, next_hidden, next_msg,
    send, settings, spawn_server, stored,
};

/// Water on the plaza, where no walk can end: the server answers
/// `Corrected`, after everything queued before it.
const NOWHERE: TilePos = TilePos { x: 500, y: 500 };

/// The next `Typing` this player gets, skipping presence and movement.
async fn next_typing(player: &mut Player) -> PlayerId {
    loop {
        if let ServerMsg::Typing { player: id } = next_msg(&mut player.client).await {
            return id;
        }
    }
}

async fn typing(player: &mut Player) {
    send(player, ClientMsg::ChatTyping).await;
}

#[sqlx::test]
async fn typing_relayed_to_room_only(pool: PgPool) {
    // Two players per plaza: the third one opens Plaza 2.
    let small = Settings {
        plaza_cap: 2,
        ..settings()
    };
    let (_, ana) = account(&pool, "Ana", Lang::Pt, 0).await;
    let (_, bia) = account(&pool, "Bia", Lang::Pt, 0).await;
    let (_, caio) = account(&pool, "Caio", Lang::Pt, 0).await;
    let (_, duda) = account(&pool, "Duda", Lang::En, 0).await;
    let addr = spawn_server(small, Some(pool.clone())).await;
    let mut a = join(addr, Some(&ana), Lang::Pt).await;
    let mut b = join(addr, Some(&bia), Lang::Pt).await;
    let mut c = join(addr, Some(&caio), Lang::Pt).await;
    let mut d = join(addr, Some(&duda), Lang::En).await;
    assert_eq!((a.room.n, b.room.n, c.room.n), (1, 1, 2));

    typing(&mut a).await;
    assert_eq!(next_typing(&mut b).await, a.id);
    // Not back to the typist, not to Plaza 2, not across languages.
    assert_no_chat_pending(&mut a).await;
    assert_no_chat_pending(&mut c).await;
    assert_no_chat_pending(&mut d).await;
    // Never stored: there is no text to store.
    assert_eq!(stored(&pool).await, 0);
}

#[sqlx::test]
async fn typing_from_guest_ignored(pool: PgPool) {
    let (_, ana) = account(&pool, "Ana", Lang::Pt, 0).await;
    let addr = spawn_server(settings(), Some(pool)).await;
    let mut a = join(addr, Some(&ana), Lang::Pt).await;
    let mut guest = join(addr, None, Lang::Pt).await;

    // No answer to the guest, and nothing for the room.
    typing(&mut guest).await;
    assert_no_chat_pending(&mut guest).await;
    assert_nothing_from(&mut a, guest.id).await;

    // The guest still sees an account typing.
    typing(&mut a).await;
    assert_eq!(next_typing(&mut guest).await, a.id);
}

#[sqlx::test]
async fn typing_hidden_from_muter_and_blocked(pool: PgPool) {
    let (_, ana) = account(&pool, "Ana", Lang::Pt, 0).await;
    let (_, bia) = account(&pool, "Bia", Lang::Pt, 0).await;
    let (_, caio) = account(&pool, "Caio", Lang::Pt, 0).await;
    let addr = spawn_server(settings(), Some(pool)).await;
    let mut a = join(addr, Some(&ana), Lang::Pt).await;
    let mut b = join(addr, Some(&bia), Lang::Pt).await;
    let mut c = join(addr, Some(&caio), Lang::Pt).await;

    // Bia mutes Ana: Bia gets no dots from her, Caio still does.
    send(&mut b, ClientMsg::Mute { id: a.id }).await;
    assert_eq!(next_hidden(&mut b.client).await, vec![a.id]);
    typing(&mut a).await;
    assert_eq!(next_typing(&mut c).await, a.id);
    assert_nothing_from(&mut b, a.id).await;

    // Caio blocks Ana: neither sees the other type.
    send(&mut c, ClientMsg::Block { id: a.id }).await;
    assert_eq!(next_hidden(&mut c.client).await, vec![a.id]);
    assert_eq!(next_hidden(&mut a.client).await, vec![c.id]);
    typing(&mut a).await;
    typing(&mut c).await;
    assert_nothing_from(&mut c, a.id).await;
    assert_nothing_from(&mut a, c.id).await;
    // Bia, who only muted Ana, still sees Caio type.
    assert_eq!(next_typing(&mut b).await, c.id);
}

#[sqlx::test]
async fn typing_counts_in_rate_limit(pool: PgPool) {
    // The limit runs on the real clock, so the flood is judged after
    // 500 ms instead of 5 s to keep the test short.
    let quick = Settings {
        over_limit_close_after: Duration::from_millis(500),
        ..settings()
    };
    let (_, ana) = account(&pool, "Ana", Lang::Pt, 0).await;
    let (_, bia) = account(&pool, "Bia", Lang::Pt, 0).await;
    let addr = spawn_server(quick, Some(pool.clone())).await;
    let mut a = join(addr, Some(&ana), Lang::Pt).await;
    let mut b = join(addr, Some(&bia), Lang::Pt).await;

    // A burst of 100: the moves bucket (10 a second) lets about ten
    // through and drops the rest, silently.
    for _ in 0..100 {
        typing(&mut a).await;
    }
    // After a calm 1.1 s the bucket has tokens again; Bia's own move is
    // answered after every `Typing` that got through.
    tokio::time::sleep(Duration::from_millis(1_100)).await;
    let mut relayed = 0;
    send(&mut b, ClientMsg::MoveTo { to: NOWHERE }).await;
    loop {
        match next_msg(&mut b.client).await {
            ServerMsg::Typing { player } if player == a.id => relayed += 1,
            ServerMsg::Corrected { .. } => break,
            _ => {}
        }
    }
    assert!(
        (10..=15).contains(&relayed),
        "the bucket lets 10 through, plus what refills while the burst is sent; got {relayed}"
    );

    // Keep flooding: the server closes the connection with 1008 (policy
    // violation), as for a flood of moves or chat.
    let started = std::time::Instant::now();
    loop {
        assert!(started.elapsed() < Duration::from_secs(5), "never closed");
        let _ = futures_util::SinkExt::send(
            &mut a.client,
            Message::text(encode(&ClientMsg::ChatTyping)),
        )
        .await;
        match tokio::time::timeout(Duration::from_millis(20), a.client.next()).await {
            Ok(Some(Ok(Message::Close(Some(frame))))) => {
                assert_eq!(frame.code, CloseCode::Policy);
                break;
            }
            Ok(Some(Ok(_))) | Err(_) => {}
            Ok(other) => panic!("expected a close frame, got {other:?}"),
        }
    }
    // Never stored.
    assert_eq!(stored(&pool).await, 0);
}
