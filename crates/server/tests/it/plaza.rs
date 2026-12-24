//! Integration tests for the plaza room: real WebSocket clients talking to
//! the real server, as browsers would (M1 Task 4).
//!
//! Positions refer to `crates/shared/maps/plaza.map` (the 40 × 40 open
//! plaza, ADR 019). Spawn is (21, 22) on the cobbled square; the notice
//! board is the object on (17, 14), a bench stands on (22, 23), and water
//! fills rows 33 to 39 except the dock.

use std::net::SocketAddr;
use std::time::{Duration, Instant};

use futures_util::{SinkExt, StreamExt};
use lambdaria_server::Settings;
use lambdaria_shared::lang::Lang;
use lambdaria_shared::map::plaza;
use lambdaria_shared::protocol::{
    ClientMsg, DecodeError, MAX_PATH, PROTOCOL_VERSION, PlayerId, RoomKind, ServerMsg, TilePos,
    decode, encode,
};
use lambdaria_shared::walk::walk_path;
use tokio::net::{TcpListener, TcpStream};
use tokio_tungstenite::tungstenite::Message;
use tokio_tungstenite::tungstenite::protocol::frame::coding::CloseCode;
use tokio_tungstenite::{MaybeTlsStream, WebSocketStream, connect_async};

use crate::support::chat::{FRAME_WAIT, hold_the_clock, real_pause, within_virtual};

type Client = WebSocketStream<MaybeTlsStream<TcpStream>>;

fn pos(x: u16, y: u16) -> TilePos {
    TilePos { x, y }
}

/// Starts a server with `settings` on a free port.
async fn spawn_server(settings: Settings) -> SocketAddr {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move {
        axum::serve(listener, lambdaria_server::app_with(settings, None))
            .await
            .unwrap();
    });
    addr
}

/// One connected guest: the socket, and who and where the server says it is.
struct Guest {
    client: Client,
    id: PlayerId,
    pos: TilePos,
    room_n: u32,
    /// The language of the plaza the guest landed in.
    lang: Lang,
    /// Everyone in the room when this guest joined, itself included.
    players: Vec<PlayerId>,
}

/// Connects and reads the greeting, up to and including `Welcome` and the
/// chat access that follows it (ADR 025).
async fn join(addr: SocketAddr) -> Guest {
    join_at(addr, "/ws").await
}

/// Like [`join`], asking for a plaza in `lang` (`/ws?lang=..`).
async fn join_in(addr: SocketAddr, lang: Lang) -> Guest {
    join_at(addr, &format!("/ws?lang={}", lang.tag())).await
}

async fn join_at(addr: SocketAddr, path: &str) -> Guest {
    let (mut client, _) = connect_async(format!("ws://{addr}{path}")).await.unwrap();
    assert!(matches!(
        next_msg(&mut client).await,
        ServerMsg::Hello { .. }
    ));
    match next_msg(&mut client).await {
        ServerMsg::Welcome { you, room, players } => {
            assert_eq!(room.key, RoomKind::Plaza);
            let me = players
                .iter()
                .find(|p| p.id == you)
                .expect("you are listed");
            assert_eq!(
                next_msg(&mut client).await,
                ServerMsg::ChatAccess {
                    access: lambdaria_shared::protocol::ChatAccess::Guest
                }
            );
            assert_eq!(
                next_msg(&mut client).await,
                ServerMsg::Hidden { ids: Vec::new() }
            );
            Guest {
                id: you,
                pos: me.pos,
                room_n: room.n,
                lang: room.lang,
                players: players.iter().map(|p| p.id).collect(),
                client,
            }
        }
        other => panic!("expected Welcome, got {other:?}"),
    }
}

/// The next message for a current client, skipping frames written for
/// older clients (the reload notice for M0 tabs). Fails after `FRAME_WAIT`.
async fn next_msg(client: &mut Client) -> ServerMsg {
    loop {
        let frame = tokio::time::timeout(FRAME_WAIT, client.next())
            .await
            .expect("a message within the wait");
        match frame {
            Some(Ok(Message::Text(text))) => match decode::<ServerMsg>(&text) {
                Ok(msg) => return msg,
                Err(DecodeError::Version { got }) if got < PROTOCOL_VERSION => continue,
                Err(e) => panic!("bad frame {text}: {e}"),
            },
            other => panic!("expected a text frame, got {other:?}"),
        }
    }
}

async fn send(client: &mut Client, msg: ClientMsg) {
    client.send(Message::text(encode(&msg))).await.unwrap();
}

/// Water, where no walk can end.
const WATER: TilePos = TilePos { x: 5, y: 35 };

/// Checks that the room has nothing waiting for this client. A refused
/// `MoveTo` goes through the same room and outbox as every other room
/// message, so its `Corrected` must be the next thing to arrive. (A ping
/// would not do: the connection answers it directly, so a `Pong` can
/// overtake messages still on their way from the room.)
async fn assert_nothing_pending(client: &mut Client) {
    send(client, ClientMsg::MoveTo { to: WATER }).await;
    let next = next_msg(client).await;
    assert!(
        matches!(next, ServerMsg::Corrected { .. }),
        "pending: {next:?}"
    );
}

#[tokio::test]
async fn two_guests_see_each_other() {
    let addr = spawn_server(Settings::default()).await;
    let mut a = join(addr).await;
    assert_eq!(a.players, vec![a.id]);
    assert_eq!(a.pos, pos(21, 22), "the first guest appears at spawn");

    let b = join(addr).await;
    assert_eq!(b.players.len(), 2);
    assert!(b.players.contains(&a.id) && b.players.contains(&b.id));
    assert_ne!(b.pos, a.pos, "the second guest gets the nearest free tile");

    match next_msg(&mut a.client).await {
        ServerMsg::Joined { player, .. } => {
            assert_eq!(player.id, b.id);
            assert_eq!(player.pos, b.pos);
        }
        other => panic!("expected Joined, got {other:?}"),
    }
}

#[tokio::test]
async fn move_to_broadcasts_walk() {
    let addr = spawn_server(Settings::default()).await;
    let mut a = join(addr).await;
    let mut b = join(addr).await;
    next_msg(&mut a.client).await; // Joined (b)

    let to = pos(27, 21);
    send(&mut a.client, ClientMsg::MoveTo { to }).await;
    for client in [&mut a.client, &mut b.client] {
        match next_msg(client).await {
            ServerMsg::Walk { id, path } => {
                assert_eq!(id, a.id);
                assert_eq!(path.last(), Some(&to));
                // One diagonal and five straight steps (octile A*).
                assert_eq!(path.len(), 6, "the cheapest walk from (21,22)");
            }
            other => panic!("expected Walk, got {other:?}"),
        }
    }

    // A walk to the tile you already stand on is a no-op.
    send(&mut a.client, ClientMsg::MoveTo { to }).await;
    assert_nothing_pending(&mut a.client).await;
    assert_nothing_pending(&mut b.client).await;
}

#[tokio::test]
async fn others_never_get_a_walk_longer_than_max_path() {
    let settings = Settings {
        // Room for every move below without the rate limit dropping one.
        moves_per_second: 1_000,
        ..Settings::default()
    };
    let addr = spawn_server(settings).await;
    let mut a = join(addr).await;
    let mut b = join(addr).await;
    next_msg(&mut a.client).await; // Joined (b)

    // Far corners of the plaza, among the longest walks there are. (They
    // stay under the cap; the room's unit test
    // `no_walk_longer_than_max_path_is_ever_broadcast` uses a wider map to
    // cross it.) Every `Walk` `b` gets for `a` is at most `MAX_PATH`
    // tiles, and the very path `a` got.
    for to in [pos(2, 32), pos(37, 2), pos(0, 2), pos(38, 29)] {
        let path = walk_to(&mut a, to).await;
        match next_msg(&mut b.client).await {
            ServerMsg::Walk { id, path: seen } => {
                assert_eq!(id, a.id);
                assert!(seen.len() <= MAX_PATH, "{} tiles to {to:?}", seen.len());
                assert_eq!(seen, path);
            }
            other => panic!("expected Walk, got {other:?}"),
        }
    }

    // Destinations more than `MAX_PATH` steps away: refused to `a`, and `b`
    // never hears of them.
    let from = pos(38, 29);
    let far = u16::try_from(MAX_PATH + 1).unwrap();
    for to in [pos(from.x + far, from.y), pos(from.x, from.y + far)] {
        send(&mut a.client, ClientMsg::MoveTo { to }).await;
        assert_eq!(
            next_msg(&mut a.client).await,
            ServerMsg::Corrected { pos: from, seq: 0 },
            "{to:?}"
        );
    }
    assert_nothing_pending(&mut b.client).await;
}

#[tokio::test]
async fn blocked_destination_is_corrected() {
    let addr = spawn_server(Settings::default()).await;
    let mut a = join(addr).await;
    let mut b = join(addr).await;
    next_msg(&mut a.client).await; // Joined (b)

    // The notice board (17, 14) is an object: its footprint blocks.
    for to in [WATER, pos(17, 14), pos(500, 500), pos(u16::MAX, 0)] {
        send(&mut a.client, ClientMsg::MoveTo { to }).await;
        assert_eq!(
            next_msg(&mut a.client).await,
            ServerMsg::Corrected { pos: a.pos, seq: 0 },
            "{to:?}"
        );
    }
    // The others never see a refused move.
    assert_nothing_pending(&mut b.client).await;
}

#[tokio::test]
async fn step_through_wall_is_corrected() {
    let addr = spawn_server(Settings::default()).await;
    let mut a = join(addr).await;
    let mut b = join(addr).await;
    next_msg(&mut a.client).await; // Joined (b)

    // The notice board stands on (17, 14).
    let below_board = pos(17, 15);
    send(&mut a.client, ClientMsg::MoveTo { to: below_board }).await;
    assert!(matches!(
        next_msg(&mut a.client).await,
        ServerMsg::Walk { .. }
    ));
    assert!(matches!(
        next_msg(&mut b.client).await,
        ServerMsg::Walk { .. }
    ));

    let board = pos(17, 14);
    send(&mut a.client, ClientMsg::Step { to: board, seq: 1 }).await;
    assert_eq!(
        next_msg(&mut a.client).await,
        ServerMsg::Corrected {
            pos: below_board,
            seq: 1
        }
    );
    assert_nothing_pending(&mut b.client).await;
}

#[tokio::test]
async fn teleport_step_is_corrected() {
    let addr = spawn_server(Settings::default()).await;
    let mut a = join(addr).await;
    let (x, y) = (a.pos.x, a.pos.y);

    // Two tiles at once, then a knight's move: both refused, each with its
    // seq. (A one-tile diagonal is a legal step since Task 10.)
    send(
        &mut a.client,
        ClientMsg::Step {
            to: pos(x + 2, y),
            seq: 1,
        },
    )
    .await;
    assert_eq!(
        next_msg(&mut a.client).await,
        ServerMsg::Corrected { pos: a.pos, seq: 1 }
    );
    send(
        &mut a.client,
        ClientMsg::Step {
            to: pos(x + 2, y + 1),
            seq: 2,
        },
    )
    .await;
    assert_eq!(
        next_msg(&mut a.client).await,
        ServerMsg::Corrected { pos: a.pos, seq: 2 }
    );

    // One tile is fine.
    send(
        &mut a.client,
        ClientMsg::Step {
            to: pos(x + 1, y),
            seq: 3,
        },
    )
    .await;
    assert_eq!(
        next_msg(&mut a.client).await,
        ServerMsg::Walk {
            id: a.id,
            path: vec![pos(x + 1, y)]
        }
    );
    // A later refused MoveTo reports the last step handled.
    send(&mut a.client, ClientMsg::MoveTo { to: WATER }).await;
    assert_eq!(
        next_msg(&mut a.client).await,
        ServerMsg::Corrected {
            pos: pos(x + 1, y),
            seq: 3
        }
    );
}

#[tokio::test]
async fn rate_limit_drops_then_closes() {
    let settings = Settings {
        over_limit_close_after: Duration::from_millis(500),
        ..Settings::default()
    };
    let addr = spawn_server(settings).await;
    let mut a = join(addr).await;

    // 100 refused steps in one burst: each one the server handles gets a
    // `Corrected`, so counting them counts what got through.
    let teleport = pos(a.pos.x + 2, a.pos.y);
    for seq in 1..=100 {
        send(&mut a.client, ClientMsg::Step { to: teleport, seq }).await;
    }
    // After a calm 1.1 s the bucket has tokens again, and a valid step is
    // answered with a `Walk` after every `Corrected` of the burst.
    tokio::time::sleep(Duration::from_millis(1_100)).await;
    let left = pos(a.pos.x - 1, a.pos.y);
    send(&mut a.client, ClientMsg::Step { to: left, seq: 101 }).await;
    let mut answered = 0;
    loop {
        match next_msg(&mut a.client).await {
            ServerMsg::Corrected { .. } => answered += 1,
            ServerMsg::Walk { .. } => break,
            other => panic!("unexpected {other:?}"),
        }
    }
    assert!(
        (10..=15).contains(&answered),
        "the bucket lets 10 through, plus what refills while the burst is sent; got {answered}"
    );

    // Keep flooding: the server closes the connection with 1008.
    let started = Instant::now();
    loop {
        assert!(started.elapsed() < Duration::from_secs(5), "never closed");
        let _ = a
            .client
            .send(Message::text(encode(&ClientMsg::Step {
                to: teleport,
                seq: 0,
            })))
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
}

#[tokio::test(start_paused = true)]
async fn leave_is_broadcast() {
    let clock = hold_the_clock();
    let addr = spawn_server(Settings::default()).await;
    let mut a = join(addr).await;
    let mut b = join(addr).await;
    next_msg(&mut a.client).await; // Joined (b)

    b.client.close(None).await.unwrap();
    // 2 s is the limit the plan sets, counted on Tokio's clock.
    let left = within_virtual(Duration::from_secs(2), next_msg(&mut a.client)).await;
    assert_eq!(left, ServerMsg::Left { id: b.id });
    drop(clock);
}

#[tokio::test]
async fn fifty_first_goes_to_plaza_2() {
    // The real cap is 50; a cap of 2 shows the same rule with 3 guests.
    let settings = Settings {
        plaza_cap: 2,
        ..Settings::default()
    };
    let addr = spawn_server(settings).await;
    let a = join(addr).await;
    let b = join(addr).await;
    let c = join(addr).await;
    assert_eq!((a.room_n, b.room_n, c.room_n), (1, 1, 2));
    assert_eq!(c.players, vec![c.id], "plaza 2 starts empty");
    assert_eq!(c.pos, pos(21, 22), "spawn is free in plaza 2");
}

#[tokio::test]
async fn plazas_are_isolated() {
    let settings = Settings {
        plaza_cap: 1,
        ..Settings::default()
    };
    let addr = spawn_server(settings).await;
    let mut a = join(addr).await;
    let mut b = join(addr).await;
    assert_eq!((a.room_n, b.room_n), (1, 2));

    send(&mut b.client, ClientMsg::MoveTo { to: pos(27, 21) }).await;
    assert!(matches!(
        next_msg(&mut b.client).await,
        ServerMsg::Walk { .. }
    ));
    b.client.close(None).await.unwrap();

    // `a` never heard of `b`: no Joined, no Walk, no Left.
    assert_nothing_pending(&mut a.client).await;
}

/// Each plaza speaks one language (ADR 021): a Portuguese guest and an
/// English one never share a room, even with space to spare.
#[tokio::test]
async fn pt_and_en_guests_land_in_different_plazas() {
    let addr = spawn_server(Settings::default()).await;
    let mut pt = join_in(addr, Lang::Pt).await;
    let mut en = join_in(addr, Lang::En).await;
    assert_eq!((pt.lang, pt.room_n), (Lang::Pt, 1));
    assert_eq!((en.lang, en.room_n), (Lang::En, 1), "the English Plaza 1");
    assert_eq!(en.players, vec![en.id], "nobody from the pt plaza");

    // Two guests of the same language do meet.
    let pt2 = join_in(addr, Lang::Pt).await;
    assert_eq!((pt2.lang, pt2.room_n), (Lang::Pt, 1));
    assert!(pt2.players.contains(&pt.id));
    match next_msg(&mut pt.client).await {
        ServerMsg::Joined { player, .. } => assert_eq!(player.id, pt2.id),
        other => panic!("expected Joined, got {other:?}"),
    }
    // `en` heard of neither.
    assert_nothing_pending(&mut en.client).await;
    // And `pt` heard nothing of `en`.
    assert_nothing_pending(&mut pt.client).await;
}

/// The cap (ADR 010) is per plaza, and each language numbers its own: a
/// full Portuguese Plaza 1 sends the next Portuguese guest to Plaza 2, but
/// an English guest still opens the English Plaza 1.
#[tokio::test]
async fn cap_counts_per_language() {
    let settings = Settings {
        plaza_cap: 2,
        ..Settings::default()
    };
    let addr = spawn_server(settings).await;
    let a = join_in(addr, Lang::Pt).await;
    let b = join_in(addr, Lang::Pt).await;
    let c = join_in(addr, Lang::En).await;
    let d = join_in(addr, Lang::Pt).await;
    let e = join_in(addr, Lang::En).await;
    let f = join_in(addr, Lang::En).await;
    let seen: Vec<(Lang, u32)> = [&a, &b, &c, &d, &e, &f]
        .iter()
        .map(|g| (g.lang, g.room_n))
        .collect();
    assert_eq!(
        seen,
        vec![
            (Lang::Pt, 1),
            (Lang::Pt, 1),
            (Lang::En, 1),
            (Lang::Pt, 2),
            (Lang::En, 1),
            (Lang::En, 2),
        ]
    );
    assert_eq!(d.players, vec![d.id], "the pt Plaza 2 starts empty");
    assert_eq!(f.players, vec![f.id], "the en Plaza 2 starts empty");
}

/// Most walks `slow_client_is_dropped_not_blocking` sends before it gives
/// up on `slow` being dropped. Each walk is about 1 KB, so this is far more
/// than the socket buffers and the 8-message outbox can hold (the drop
/// usually comes after one or two thousand walks).
const MAX_WALKS: usize = 20_000;

// Book ch. 17 (async and Tokio): with the clock paused and held, no timer
// can fire while the test runs, not even the 120 s write timeout. So the
// only thing that can drop `slow` is its full outbox, and every walk `a`
// gets back was answered without the room waiting on any timer: the clock
// still reads the instant the walk was sent. This proves the room does not
// block, without measuring real time (which a busy CI machine stretches).
#[tokio::test(start_paused = true)]
async fn slow_client_is_dropped_not_blocking() {
    let clock = hold_the_clock();
    let settings = Settings {
        outbox: 8,
        moves_per_second: 1_000_000,
        // Long enough that only a full outbox can drop `slow` here.
        write_timeout: Duration::from_secs(120),
        ..Settings::default()
    };
    let addr = spawn_server(settings).await;
    let mut a = join(addr).await;
    // `slow` joins, then never reads again, so the server can't deliver to
    // it once the network buffers are full.
    let slow = join(addr).await;
    next_msg(&mut a.client).await; // Joined (slow)

    // `a` walks back and forth across the plaza. Every walk is about 1 KB
    // and goes to both guests. Each of `a`'s moves must be answered by its
    // own walk, in order, until the room drops `slow`.
    let ends = [pos(0, 2), pos(38, 29)];
    let mut walks = 0;
    loop {
        assert!(
            walks < MAX_WALKS,
            "slow client never dropped after {walks} walks"
        );
        let to = ends[walks % 2];
        let sent = tokio::time::Instant::now();
        send(&mut a.client, ClientMsg::MoveTo { to }).await;
        match next_msg(&mut a.client).await {
            ServerMsg::Walk { id, .. } if id == a.id => {
                assert_eq!(
                    sent.elapsed(),
                    Duration::ZERO,
                    "walk {walks} came only after a timer fired: the room blocked"
                );
                walks += 1;
                // A sign of life for `hold_the_clock`: a busy machine can
                // need minutes for all the walks, but not for one. The
                // result is ignored: if the hold had given up, the assert
                // above would report it.
                let _ = clock.send(());
            }
            ServerMsg::Left { id } if id == slow.id => break,
            other => panic!("unexpected {other:?}"),
        }
    }
    eprintln!("slow client dropped after {walks} walks");
    drop(slow);
    drop(clock);
}

// The clock is paused and held, so it moves only by the `advance` below:
// the 2 s for `b` to leave is time the server's timers see, not the time a
// busy machine needs.
#[tokio::test(start_paused = true)]
async fn idle_connection_is_closed() {
    let clock = hold_the_clock();
    let settings = Settings {
        idle_timeout: Duration::from_millis(200),
        // `a` walks faster than the real limit; a dropped move would leave
        // the room quiet and let `b` idle out for the wrong reason.
        moves_per_second: 1_000_000,
        ..Settings::default()
    };
    let addr = spawn_server(settings).await;
    let mut a = join(addr).await;
    let mut b = join(addr).await;
    next_msg(&mut a.client).await; // Joined (b)

    // `b` reads but says nothing. `a` keeps walking, so `b` keeps getting
    // room messages: those must not count as `b` being active.
    let ends = [pos(27, 21), pos(13, 21)];
    let started = tokio::time::Instant::now();
    let mut walks = 0;
    loop {
        assert!(started.elapsed() < Duration::from_secs(2), "b never left");
        send(
            &mut a.client,
            ClientMsg::MoveTo {
                to: ends[walks % 2],
            },
        )
        .await;
        match next_msg(&mut a.client).await {
            ServerMsg::Walk { .. } => {
                walks += 1;
                // Once `b` is due, give its `Left` real time to arrive
                // before the clock moves on.
                if started.elapsed() >= Duration::from_millis(200) {
                    real_pause(Duration::from_secs(1)).await;
                }
                tokio::time::advance(Duration::from_millis(50)).await;
            }
            ServerMsg::Left { id } => {
                assert_eq!(id, b.id);
                break;
            }
            other => panic!("unexpected {other:?}"),
        }
    }
    // `b` saw `a`'s walks, then the server closed it with 1001 (going away).
    loop {
        match tokio::time::timeout(FRAME_WAIT, b.client.next()).await {
            Ok(Some(Ok(Message::Text(_)))) => continue,
            Ok(Some(Ok(Message::Close(Some(frame))))) => {
                assert_eq!(frame.code, CloseCode::Away);
                break;
            }
            other => panic!("expected b's close frame, got {other:?}"),
        }
    }
    drop(clock);
}

/// Whether two tiles are side by side (or the same tile).
fn next_to(a: TilePos, b: TilePos) -> bool {
    a.x.abs_diff(b.x) + a.y.abs_diff(b.y) <= 1
}

/// Sends a `MoveTo` and returns the `Walk` the mover gets back.
async fn walk_to(guest: &mut Guest, to: TilePos) -> Vec<TilePos> {
    send(&mut guest.client, ClientMsg::MoveTo { to }).await;
    match next_msg(&mut guest.client).await {
        ServerMsg::Walk { id, path } if id == guest.id => path,
        other => panic!("expected Walk, got {other:?}"),
    }
}

#[tokio::test]
async fn reroute_mid_walk_starts_from_current_tile() {
    let addr = spawn_server(Settings::default()).await;
    let mut a = join(addr).await;
    assert_eq!(a.pos, pos(21, 22));

    // North along column 21 to the arena's porch: 12 tiles, over 3 s at 4
    // tiles a second.
    let sent = Instant::now();
    let first = walk_to(&mut a, pos(21, 10)).await;
    assert_eq!(first.len(), 12);
    tokio::time::sleep(Duration::from_millis(600)).await;
    let second = walk_to(&mut a, pos(19, 26)).await;
    let elapsed = sent.elapsed().as_secs_f64();

    // The tile reached by time, as the server counts it: 2 steps after
    // 600 ms. The server's clock started a little after `sent`, and the
    // request took a little time to arrive, so allow one tile either way.
    let steps = (elapsed * 4.0).floor() as usize;
    let reached = |n: usize| if n == 0 { a.pos } else { first[n - 1] };
    let near = (steps.saturating_sub(1)..=steps + 1).any(|n| next_to(second[0], reached(n)));
    assert!(
        near,
        "after {elapsed:.3} s the new walk starts at {:?}, not next to {:?}",
        second[0],
        reached(steps)
    );
    assert!(
        !next_to(second[0], pos(21, 10)),
        "not from the old destination"
    );
    assert_eq!(second.last(), Some(&pos(19, 26)));
}

// Book ch. 17 (async and Tokio): `start_paused` starts the test with
// Tokio's clock stopped, and `hold_the_clock` keeps it stopped, so it moves
// only by `tokio::time::advance`. The room reads the same clock
// (`tokio::time::Instant`), so it sees exactly the time the test chose,
// and the tile a walker has reached is known exactly: no tolerance.
#[tokio::test(start_paused = true)]
async fn invalid_reroute_is_corrected_without_panic() {
    let clock = hold_the_clock();
    let addr = spawn_server(Settings::default()).await;
    let mut a = join(addr).await;
    let mut b = join(addr).await;
    next_msg(&mut a.client).await; // Joined (b)

    assert_eq!(a.pos, pos(21, 22));
    let dest = pos(21, 10);
    let sent = tokio::time::Instant::now();
    let first = walk_to(&mut a, dest).await;
    assert_eq!(first.len(), 12);
    next_msg(&mut b.client).await; // a's Walk
    tokio::time::advance(Duration::from_millis(300)).await;

    // Mid-walk: a bench, water, off the map. Each is refused; the walk goes
    // on, so the position given is still where it ends.
    for to in [pos(22, 23), WATER, pos(500, 500), pos(u16::MAX, u16::MAX)] {
        send(&mut a.client, ClientMsg::MoveTo { to }).await;
        assert_eq!(
            next_msg(&mut a.client).await,
            ServerMsg::Corrected { pos: dest, seq: 0 },
            "{to:?}"
        );
    }
    // The old walk was not replaced: the others got no new `Walk` for `a`,
    // so they still draw the same path to the same destination.
    assert_nothing_pending(&mut b.client).await;

    // And it is still going: 1.3 s after it began, at 4 tiles a second,
    // the walker has taken 5 whole steps (5.2), so it is on `first[4]`,
    // well past `first[0]`, where the refusals came. The next move is
    // planned from exactly there.
    tokio::time::advance(Duration::from_millis(1_000)).await;
    let path = walk_to(&mut a, pos(19, 26)).await;
    assert_eq!(
        sent.elapsed(),
        Duration::from_millis(1_300),
        "the clock moved on its own"
    );
    let reached = first[4];
    assert_eq!(
        Some(path.clone()),
        walk_path(plaza(), reached, pos(19, 26), MAX_PATH),
        "the next walk starts from {reached:?}"
    );

    // The server is still up, and the next move works for everyone.
    match next_msg(&mut b.client).await {
        ServerMsg::Walk { id, path: seen } => {
            assert_eq!(id, a.id);
            assert_eq!(seen, path);
        }
        other => panic!("expected Walk, got {other:?}"),
    }
    drop(clock);
}

#[tokio::test]
async fn reroute_after_walk_finished_starts_at_destination() {
    let addr = spawn_server(Settings::default()).await;
    let mut a = join(addr).await;

    // Two tiles: done after 500 ms; wait well past that.
    let dest = pos(21, 20);
    assert_eq!(walk_to(&mut a, dest).await.len(), 2);
    tokio::time::sleep(Duration::from_millis(900)).await;
    let path = walk_to(&mut a, pos(21, 16)).await;
    assert_eq!(path[0], pos(21, 19), "from the end of the walk");
    assert_eq!(path.len(), 4);
}
