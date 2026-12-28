//! Integration tests: each test starts the real server on a random port and
//! talks to it over TCP, like a browser would.
//!
//! Book ch. 11 (integration tests): what lives in `tests/` is compiled as
//! crates of its own, so they can only use the public API of `lambdaria_server`.

use std::net::SocketAddr;
use std::time::Duration;

use futures_util::{SinkExt, StreamExt};
use lambdaria_shared::lang::Lang;
use lambdaria_shared::map::{maps, plaza};
use lambdaria_shared::protocol::{
    BossId, BossPick, ClientMsg, DecodeError, ErrorCode, Facing, Gesture, GroupId, GroupRefusal,
    MAX_FRAME_BYTES, MAX_PATH, PROTOCOL_VERSION, Pick, PlayerId, PlayerView, RoomKind, RoomName,
    Seat, ServerMsg, TilePos, decode, encode,
};
use lambdaria_shared::walk::walk_path;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio_tungstenite::tungstenite::Message;
use tokio_tungstenite::tungstenite::protocol::CloseFrame;
use tokio_tungstenite::tungstenite::protocol::frame::coding::CloseCode;
use tokio_tungstenite::{MaybeTlsStream, WebSocketStream, connect_async};

use crate::support::chat::{FRAME_WAIT, hold_the_clock, within_virtual};

type Client = WebSocketStream<MaybeTlsStream<TcpStream>>;

/// Starts the server on `127.0.0.1:0` (the OS picks a free port) and returns
/// the address it listens on.
async fn spawn_server() -> SocketAddr {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    // Book ch. 17 (async): `tokio::spawn` runs the server as a background task
    // while the test keeps going on the same runtime.
    tokio::spawn(async move {
        axum::serve(listener, lambdaria_server::app())
            .await
            .unwrap();
    });
    addr
}

async fn connect(addr: SocketAddr) -> Client {
    let (client, _response) = connect_async(format!("ws://{addr}/ws")).await.unwrap();
    client
}

/// The next frame, or a failure after `FRAME_WAIT` instead of a hang.
async fn next_frame(
    client: &mut Client,
) -> Option<Result<Message, tokio_tungstenite::tungstenite::Error>> {
    tokio::time::timeout(FRAME_WAIT, client.next())
        .await
        .expect("a frame within FRAME_WAIT")
}

/// Reads the next text frame and decodes it as a server message. Fails
/// after `FRAME_WAIT` instead of hanging.
async fn next_server_msg(client: &mut Client) -> ServerMsg {
    let frame = tokio::time::timeout(FRAME_WAIT, client.next())
        .await
        .expect("a frame within FRAME_WAIT");
    match frame {
        Some(Ok(Message::Text(text))) => decode(&text).unwrap(),
        other => panic!("expected a text frame, got {other:?}"),
    }
}

/// How long `greeting()` may take, all frames together.
const GREETING_TIMEOUT: Duration = Duration::from_secs(5);

/// Reads the frames every connection starts with: the Hello, the plaza's
/// Welcome, the chat access (a guest's, ADR 025) and the empty hidden list
/// (ADR 027). Fails after `GREETING_TIMEOUT` instead of hanging when the
/// server stops sending.
async fn greeting(client: &mut Client) {
    // Book ch. 17 (async): `timeout` races the whole `async` block against a
    // timer; whichever finishes first wins, so one deadline covers every
    // `.await` inside instead of a separate one per frame.
    let frames = tokio::time::timeout(GREETING_TIMEOUT, async {
        let hello = client.next().await;
        let welcome = client.next().await;
        let access = client.next().await;
        let hidden = client.next().await;
        (hello, welcome, access, hidden)
    })
    .await
    .expect("the Hello, the Welcome, the chat access and the hidden list in time");
    let frames = [frames.0, frames.1, frames.2, frames.3];
    let [hello, welcome, access, hidden] = frames.map(|frame| match frame {
        Some(Ok(Message::Text(text))) => decode::<ServerMsg>(&text).unwrap(),
        other => panic!("expected a text frame, got {other:?}"),
    });
    assert!(matches!(hello, ServerMsg::Hello { .. }), "{hello:?}");
    assert!(matches!(welcome, ServerMsg::Welcome { .. }), "{welcome:?}");
    assert_eq!(
        access,
        ServerMsg::ChatAccess {
            access: lambdaria_shared::protocol::ChatAccess::Guest
        }
    );
    assert_eq!(hidden, ServerMsg::Hidden { ids: Vec::new() });
}

async fn send(client: &mut Client, text: String) {
    client.send(Message::text(text)).await.unwrap();
}

#[tokio::test]
async fn health_reports_version_and_protocol() {
    let addr = spawn_server().await;
    // A plain HTTP/1.1 request by hand keeps the test free of an HTTP client
    // dependency.
    let mut stream = TcpStream::connect(addr).await.unwrap();
    let request = "GET /health HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n";
    stream.write_all(request.as_bytes()).await.unwrap();
    let mut response = String::new();
    stream.read_to_string(&mut response).await.unwrap();

    assert!(response.starts_with("HTTP/1.1 200"), "{response}");
    assert!(response.contains(r#""status":"ok""#), "{response}");
    assert!(response.contains(r#""protocol":2"#), "{response}");
    let version = format!(r#""version":"{}""#, lambdaria_shared::crate_version());
    assert!(response.contains(&version), "{response}");
}

#[tokio::test]
async fn hello_then_pong() {
    let addr = spawn_server().await;
    let mut client = connect(addr).await;

    let hello = next_server_msg(&mut client).await;
    assert!(
        matches!(hello, ServerMsg::Hello { protocol: 2, .. }),
        "{hello:?}"
    );
    let welcome = next_server_msg(&mut client).await;
    assert!(matches!(welcome, ServerMsg::Welcome { .. }), "{welcome:?}");
    let access = next_server_msg(&mut client).await;
    assert!(matches!(access, ServerMsg::ChatAccess { .. }), "{access:?}");
    let hidden = next_server_msg(&mut client).await;
    assert!(matches!(hidden, ServerMsg::Hidden { .. }), "{hidden:?}");

    send(&mut client, encode(&ClientMsg::Ping { nonce: 42 })).await;
    assert_eq!(
        next_server_msg(&mut client).await,
        ServerMsg::Pong { nonce: 42 }
    );
}

/// A WebSocket server that sends only the Hello and then stays silent.
async fn spawn_silent_server() -> SocketAddr {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move {
        let (stream, _) = listener.accept().await.unwrap();
        let mut socket = tokio_tungstenite::accept_async(stream).await.unwrap();
        let hello = ServerMsg::Hello {
            protocol: PROTOCOL_VERSION,
            server_version: "test".to_string(),
        };
        socket.send(Message::text(encode(&hello))).await.unwrap();
        // Keep the socket open without sending anything else.
        std::future::pending::<()>().await;
    });
    addr
}

/// A server that never sends the Welcome makes `greeting()` fail within its
/// timeout instead of hanging the test.
// Book ch. 11 (tests): `#[tokio::test]` builds a runtime for the async test;
// with the paused clock, Tokio jumps straight to the next timer once every
// task is idle, so the 5 s deadline passes without waiting 5 s.
#[tokio::test(start_paused = true)]
async fn greeting_times_out_without_welcome() {
    let addr = spawn_silent_server().await;
    let mut client = connect(addr).await;

    // Book ch. 17 (async): `tokio::spawn` returns a `JoinHandle`; awaiting it
    // gives `Err` when the task panicked, which is what the timeout does.
    let outcome = tokio::spawn(async move { greeting(&mut client).await }).await;
    let panic = outcome.expect_err("greeting must fail without a Welcome");
    assert!(panic.is_panic(), "{panic:?}");
}

/// After the v2 Hello the next frame is the Welcome: the reload notice for
/// M0 tabs (a protocol-1 error frame) is gone since M2 (ADR 011).
// Book ch. 11 (tests): reading raw frames, not `greeting()`, so the test sees
// any frame the server might slip in between.
#[tokio::test]
async fn no_v1_notice_after_hello() {
    let addr = spawn_server().await;
    let mut client = connect(addr).await;

    let mut frames = Vec::new();
    for _ in 0..2 {
        match next_frame(&mut client).await {
            Some(Ok(Message::Text(text))) => frames.push(text.to_string()),
            other => panic!("expected a text frame, got {other:?}"),
        }
    }
    let hello = decode::<ServerMsg>(&frames[0]);
    assert!(
        matches!(hello, Ok(ServerMsg::Hello { protocol: 2, .. })),
        "{hello:?}"
    );
    let second = decode::<ServerMsg>(&frames[1]);
    assert!(
        matches!(second, Ok(ServerMsg::Welcome { .. })),
        "expected the Welcome right after the Hello, got {}",
        frames[1]
    );
}

#[tokio::test]
async fn garbage_keeps_connection() {
    let addr = spawn_server().await;
    let mut client = connect(addr).await;
    greeting(&mut client).await;

    send(&mut client, "{{{".to_string()).await;
    assert_eq!(
        next_server_msg(&mut client).await,
        ServerMsg::Error {
            code: ErrorCode::BadMessage
        }
    );

    send(&mut client, encode(&ClientMsg::Ping { nonce: 1 })).await;
    assert_eq!(
        next_server_msg(&mut client).await,
        ServerMsg::Pong { nonce: 1 }
    );
}

/// Outside an arena and outside a group, each group message is refused with
/// its reason (M8 Task 6), and the connection stays.
#[tokio::test]
async fn group_messages_out_of_place_keep_the_connection() {
    let addr = spawn_server().await;
    let mut client = connect(addr).await;
    greeting(&mut client).await;

    let msgs = [
        (
            ClientMsg::OpenGroup {
                boss: BossId::new("jvm-golem").unwrap(),
            },
            GroupRefusal::NotInArena,
        ),
        (
            ClientMsg::JoinGroup { group: GroupId(1) },
            GroupRefusal::NotInArena,
        ),
        (
            ClientMsg::RemoveFromGroup {
                player: PlayerId(1),
            },
            GroupRefusal::NoGroup,
        ),
        (ClientMsg::StartGroup, GroupRefusal::NoGroup),
        (
            ClientMsg::GroupAnswer {
                turn: 1,
                pick: BossPick::Answer(Pick::Option(0)),
            },
            GroupRefusal::NoGroup,
        ),
        (ClientMsg::GroupHelp { turn: 1 }, GroupRefusal::NoGroup),
        (ClientMsg::GroupCoffee, GroupRefusal::NoGroup),
        (ClientMsg::GroupReady { turn: 1 }, GroupRefusal::NoGroup),
        (ClientMsg::LeaveGroup, GroupRefusal::NoGroup),
    ];
    for (msg, reason) in msgs {
        send(&mut client, encode(&msg)).await;
        assert_eq!(
            next_server_msg(&mut client).await,
            ServerMsg::GroupRefused { reason, line: None },
            "{msg:?}"
        );
    }

    send(&mut client, encode(&ClientMsg::Ping { nonce: 1 })).await;
    assert_eq!(
        next_server_msg(&mut client).await,
        ServerMsg::Pong { nonce: 1 }
    );
}

#[tokio::test]
async fn old_protocol_is_closed() {
    let addr = spawn_server().await;
    let mut client = connect(addr).await;
    greeting(&mut client).await;

    // What a tab still running the M0 client (protocol 1) sends.
    send(
        &mut client,
        r#"{"v":1,"msg":{"type":"ping","nonce":1}}"#.to_string(),
    )
    .await;
    assert_eq!(
        next_server_msg(&mut client).await,
        ServerMsg::Error {
            code: ErrorCode::ProtocolMismatch
        }
    );

    match next_frame(&mut client).await {
        Some(Ok(Message::Close(Some(frame)))) => {
            assert_eq!(frame.code, CloseCode::from(4001));
        }
        other => panic!("expected a close frame with code 4001, got {other:?}"),
    }
}

#[tokio::test]
async fn oversized_frame_closes() {
    let addr = spawn_server().await;
    let mut client = connect(addr).await;
    greeting(&mut client).await;

    // The send itself may fail if the server drops the connection first.
    let _ = client
        .send(Message::text("x".repeat(MAX_FRAME_BYTES + 1)))
        .await;

    // The next thing the client sees must be the end of the connection: a
    // close frame, an error or the stream ending. Any other frame means the
    // server accepted the oversized message.
    match next_frame(&mut client).await {
        None | Some(Err(_)) | Some(Ok(Message::Close(_))) => {}
        Some(Ok(other)) => panic!("expected the connection to close, got {other:?}"),
    }

    // The server survived: a new connection still gets Hello.
    let mut again = connect(addr).await;
    let hello = next_server_msg(&mut again).await;
    assert!(matches!(hello, ServerMsg::Hello { .. }), "{hello:?}");
}

#[tokio::test]
async fn client_close_is_echoed() {
    let addr = spawn_server().await;
    let mut client = connect(addr).await;
    greeting(&mut client).await;

    let bye = CloseFrame {
        code: CloseCode::Normal,
        reason: "bye".into(),
    };
    client.send(Message::Close(Some(bye))).await.unwrap();

    // RFC 6455 section 5.5.1: the server answers a Close with a Close, so the
    // browser sees a clean 1000 instead of an abnormal 1006.
    match next_frame(&mut client).await {
        Some(Ok(Message::Close(Some(frame)))) => assert_eq!(frame.code, CloseCode::Normal),
        other => panic!("expected the close frame echoed, got {other:?}"),
    }
}

// ---------------------------------------------------------------------
// Interiors, doors, seats and gestures (M1.5 Task 5, ADR 020).
//
// Positions refer to `crates/shared/maps/plaza.map` and `study_room.map`:
// the study room's door is on (10, 12) on the plaza, with (10, 13) in
// front of it, and leads to (2, 6) in the room; the room's door is on
// (2, 7), on its bottom wall, and leads back to (10, 13).
// ---------------------------------------------------------------------

/// The study room's door on the plaza.
const STUDY_DOOR: TilePos = TilePos { x: 10, y: 12 };
/// The plaza tile in front of it.
const STUDY_FRONT: TilePos = TilePos { x: 10, y: 13 };
/// Where the plaza door leads, inside the room.
const ROOM_ENTRY: TilePos = TilePos { x: 2, y: 6 };
/// The room's own door, back to the plaza.
const ROOM_DOOR: TilePos = TilePos { x: 2, y: 7 };
/// The plaza's spawn.
const SPAWN: TilePos = TilePos { x: 21, y: 22 };
/// Water on the plaza, where no walk can end.
const WATER: TilePos = TilePos { x: 5, y: 35 };

fn pos(x: u16, y: u16) -> TilePos {
    TilePos { x, y }
}

/// One straight walking step at 4 tiles a second.
const STEP: Duration = Duration::from_millis(250);

/// How long a walk from `from` along `path` takes: a diagonal step lasts
/// √2 times a straight one (`path::walk_ms`, ADR 032).
fn walk_time(from: TilePos, path: &[TilePos]) -> Duration {
    Duration::from_millis(lambdaria_shared::path::walk_ms(from, path))
}

/// One connected guest, as the last `Welcome` it got describes it.
struct Guest {
    client: Client,
    id: PlayerId,
    pos: TilePos,
    room: RoomName,
    players: Vec<PlayerView>,
}

/// The next message for a current client, skipping frames for older
/// clients. Fails after `FRAME_WAIT`.
async fn next_msg(client: &mut Client) -> ServerMsg {
    loop {
        match next_frame(client).await {
            Some(Ok(Message::Text(text))) => match decode::<ServerMsg>(&text) {
                Ok(msg) => return msg,
                Err(DecodeError::Version { got }) if got < PROTOCOL_VERSION => continue,
                Err(e) => panic!("bad frame {text}: {e}"),
            },
            other => panic!("expected a text frame, got {other:?}"),
        }
    }
}

/// Reads messages until `Welcome`, skipping the rest, and takes in what
/// it says. The chat access that follows every `Welcome` is read too.
async fn read_welcome(guest: &mut Guest) {
    loop {
        if let ServerMsg::Welcome { you, room, players } = next_msg(&mut guest.client).await {
            assert_eq!(you, guest.id);
            guest.pos = players.iter().find(|p| p.id == you).expect("listed").pos;
            guest.room = room;
            guest.players = players;
            read_chat_access(guest).await;
            return;
        }
    }
}

/// Reads the chat access (ADR 025) and the hidden list (ADR 027) that
/// follow every `Welcome`.
async fn read_chat_access(guest: &mut Guest) {
    assert_eq!(
        next_msg(&mut guest.client).await,
        ServerMsg::ChatAccess {
            access: lambdaria_shared::protocol::ChatAccess::Guest
        }
    );
    assert_eq!(
        next_msg(&mut guest.client).await,
        ServerMsg::Hidden { ids: Vec::new() }
    );
}

/// Connects and reads up to the plaza's `Welcome`.
async fn join(addr: SocketAddr) -> Guest {
    let mut client = connect(addr).await;
    assert!(matches!(
        next_msg(&mut client).await,
        ServerMsg::Hello { .. }
    ));
    match next_msg(&mut client).await {
        ServerMsg::Welcome { you, room, players } => {
            let pos = players.iter().find(|p| p.id == you).expect("listed").pos;
            let mut guest = Guest {
                client,
                id: you,
                pos,
                room,
                players,
            };
            read_chat_access(&mut guest).await;
            guest
        }
        other => panic!("expected Welcome, got {other:?}"),
    }
}

async fn send_msg(guest: &mut Guest, msg: ClientMsg) {
    send(&mut guest.client, encode(&msg)).await;
}

/// The next message about `id` (a `Walk`, `Sat`, `Stood`, `Gesture`,
/// `Joined` or `Left`), skipping messages about others.
async fn next_about(client: &mut Client, id: PlayerId) -> ServerMsg {
    loop {
        let msg = next_msg(client).await;
        let about = match &msg {
            ServerMsg::Walk { id: who, .. }
            | ServerMsg::Sat { id: who, .. }
            | ServerMsg::Stood { id: who }
            | ServerMsg::Gesture { id: who, .. }
            | ServerMsg::Left { id: who } => *who,
            ServerMsg::Joined { player, .. } => player.id,
            _ => id,
        };
        if about == id {
            return msg;
        }
    }
}

/// Walks to `to` and lets the paused clock run until the walk is over.
async fn walk_to(guest: &mut Guest, to: TilePos) -> Vec<TilePos> {
    send_msg(guest, ClientMsg::MoveTo { to }).await;
    let id = guest.id;
    loop {
        match next_about(&mut guest.client, id).await {
            // Earlier news about this guest (a seat, a gesture), and the
            // `Stood` of a seated guest, come before the walk.
            ServerMsg::Sat { .. } | ServerMsg::Stood { .. } | ServerMsg::Gesture { .. } => {
                continue;
            }
            ServerMsg::Walk { path, .. } => {
                assert_eq!(path.last(), Some(&to));
                tokio::time::advance(walk_time(guest.pos, &path)).await;
                guest.pos = to;
                return path;
            }
            other => panic!("expected Walk, got {other:?}"),
        }
    }
}

/// From the plaza, walks onto the study room's door and goes in.
async fn enter_study(guest: &mut Guest) {
    walk_to(guest, STUDY_DOOR).await;
    send_msg(guest, ClientMsg::UseDoor).await;
    read_welcome(guest).await;
    assert_eq!(guest.room.key, RoomKind::StudyRoom);
}

/// Checks that the room has nothing waiting for this guest: a refused
/// move goes through the same room and outbox, so its `Corrected` must
/// come next. `far` is a tile no walk can reach in the guest's room.
async fn assert_nothing_pending(guest: &mut Guest, far: TilePos) {
    send_msg(guest, ClientMsg::MoveTo { to: far }).await;
    let next = next_msg(&mut guest.client).await;
    assert!(
        matches!(next, ServerMsg::Corrected { .. }),
        "pending: {next:?}"
    );
}

/// Off every map: a refused move in any room.
const OFF_MAP: TilePos = TilePos { x: 500, y: 500 };

#[test]
fn the_door_tiles_match_the_maps() {
    let door = plaza().door_at(STUDY_DOOR).expect("the plaza door");
    assert_eq!(door.front, STUDY_FRONT);
    assert_eq!(door.link.as_ref().map(|l| l.at), Some(ROOM_ENTRY));
    let room = maps().get("study_room").expect("the study room");
    let back = room.door_at(ROOM_DOOR).expect("the room door");
    assert_eq!(back.link.as_ref().map(|l| l.at), Some(STUDY_FRONT));
    let walk = walk_path(plaza(), SPAWN, STUDY_DOOR, MAX_PATH).expect("reachable");
    assert!(walk.len() <= MAX_PATH);
}

#[tokio::test(start_paused = true)]
async fn door_from_door_tile_moves_room() {
    let clock = hold_the_clock();
    let addr = spawn_server().await;
    let mut a = join(addr).await;
    assert_eq!(a.room.key, RoomKind::Plaza);

    enter_study(&mut a).await;
    assert_eq!(a.room.n, 1, "the study room of plaza 1");
    assert_eq!(a.pos, ROOM_ENTRY, "on the tile the door leads to");
    assert_eq!(a.players.len(), 1, "a fresh snapshot of the room");
    assert_eq!(a.players[0].id, a.id);

    // Moves now go to the room: walk to the room's own door.
    walk_to(&mut a, ROOM_DOOR).await;
    drop(clock);
}

#[tokio::test(start_paused = true)]
async fn door_from_other_tile_rejected() {
    let clock = hold_the_clock();
    let addr = spawn_server().await;
    let mut a = join(addr).await;
    let mut b = join(addr).await;
    next_msg(&mut a.client).await; // Joined (b)

    // From spawn, far from any door.
    send_msg(&mut a, ClientMsg::UseDoor).await;
    assert_eq!(
        next_msg(&mut a.client).await,
        ServerMsg::Corrected { pos: SPAWN, seq: 0 }
    );

    // Mid-walk to the door, before getting there: refused, with the walk's
    // end as the position, and the walk goes on.
    send_msg(&mut a, ClientMsg::MoveTo { to: STUDY_DOOR }).await;
    let ServerMsg::Walk { path, .. } = next_msg(&mut a.client).await else {
        panic!("expected Walk");
    };
    let (last, before) = path.split_last().expect("a walk");
    tokio::time::advance(walk_time(SPAWN, before)).await;
    send_msg(&mut a, ClientMsg::UseDoor).await;
    assert_eq!(
        next_msg(&mut a.client).await,
        ServerMsg::Corrected {
            pos: STUDY_DOOR,
            seq: 0
        }
    );

    // In front of the door is not the door either.
    let from = before.last().copied().unwrap_or(SPAWN);
    tokio::time::advance(walk_time(from, &[*last])).await;
    walk_to(&mut a, STUDY_FRONT).await;
    send_msg(&mut a, ClientMsg::UseDoor).await;
    assert_eq!(
        next_msg(&mut a.client).await,
        ServerMsg::Corrected {
            pos: STUDY_FRONT,
            seq: 0
        }
    );

    // A closed door (the café's, no link) is refused too.
    walk_to(&mut a, pos(29, 13)).await;
    send_msg(&mut a, ClientMsg::UseDoor).await;
    assert_eq!(
        next_msg(&mut a.client).await,
        ServerMsg::Corrected {
            pos: pos(29, 13),
            seq: 0
        }
    );

    // `a` is still in the plaza: `b` saw its walks, never a `Left`.
    loop {
        match next_msg(&mut b.client).await {
            ServerMsg::Walk { id, path } if id == a.id && path.last() == Some(&pos(29, 13)) => {
                break;
            }
            ServerMsg::Walk { id, .. } if id == a.id => {}
            other => panic!("unexpected {other:?}"),
        }
    }
    assert_nothing_pending(&mut b, WATER).await;
    assert_nothing_pending(&mut a, WATER).await;
    drop(clock);
}

#[tokio::test(start_paused = true)]
async fn others_see_left_and_joined_on_door() {
    let clock = hold_the_clock();
    let addr = spawn_server().await;
    let mut c = join(addr).await;
    enter_study(&mut c).await;

    let mut a = join(addr).await;
    let mut b = join(addr).await;
    next_msg(&mut a.client).await; // Joined (b)
    walk_to(&mut a, STUDY_DOOR).await;

    // `b` saw `a` walk to the door, then leave, and `c` saw `a` arrive:
    // all within 2 s on Tokio's clock, the limit of the Review Focus.
    // Book ch. 17 (futures): an `async` block is one future, run only when
    // it is awaited, here by `within_virtual`.
    within_virtual(Duration::from_secs(2), async {
        send_msg(&mut a, ClientMsg::UseDoor).await;
        read_welcome(&mut a).await;
        assert_eq!(a.room.key, RoomKind::StudyRoom);
        assert!(matches!(
            next_about(&mut b.client, a.id).await,
            ServerMsg::Walk { .. }
        ));
        assert_eq!(
            next_about(&mut b.client, a.id).await,
            ServerMsg::Left { id: a.id }
        );
        match next_about(&mut c.client, a.id).await {
            ServerMsg::Joined { player, .. } => {
                assert_eq!(player.pos, a.pos);
                assert_eq!(player.seat, None);
            }
            other => panic!("expected Joined, got {other:?}"),
        }
    })
    .await;
    let ids: Vec<PlayerId> = a.players.iter().map(|p| p.id).collect();
    assert!(ids.contains(&c.id) && ids.contains(&a.id) && ids.len() == 2);

    // From now on the plaza and the room only see their own members.
    walk_to(&mut a, pos(1, 6)).await;
    assert!(matches!(
        next_about(&mut c.client, a.id).await,
        ServerMsg::Walk { .. }
    ));
    assert_nothing_pending(&mut b, WATER).await;
    drop(clock);
}

#[tokio::test(start_paused = true)]
async fn leaving_interior_lands_in_front_of_door() {
    let clock = hold_the_clock();
    let addr = spawn_server().await;
    let mut a = join(addr).await;
    let mut b = join(addr).await;
    next_msg(&mut a.client).await; // Joined (b)
    enter_study(&mut a).await;
    assert!(matches!(
        next_about(&mut b.client, a.id).await,
        ServerMsg::Walk { .. }
    ));
    assert_eq!(
        next_about(&mut b.client, a.id).await,
        ServerMsg::Left { id: a.id }
    );

    walk_to(&mut a, ROOM_DOOR).await;
    send_msg(&mut a, ClientMsg::UseDoor).await;
    read_welcome(&mut a).await;
    assert_eq!(a.room.key, RoomKind::Plaza);
    assert_eq!(a.room.n, 1, "back in the same plaza");
    assert_eq!(a.pos, STUDY_FRONT, "on the tile in front of the door");

    match next_about(&mut b.client, a.id).await {
        ServerMsg::Joined { player, .. } => assert_eq!(player.pos, STUDY_FRONT),
        other => panic!("expected Joined, got {other:?}"),
    }
    drop(clock);
}

#[tokio::test(start_paused = true)]
async fn sit_only_on_free_seat() {
    let clock = hold_the_clock();
    let addr = spawn_server().await;
    let mut a = join(addr).await;
    let mut b = join(addr).await;
    next_msg(&mut a.client).await; // Joined (b)
    enter_study(&mut a).await;
    enter_study(&mut b).await;
    next_about(&mut a.client, b.id).await; // Joined (b)

    // The chair on (4, 6) faces north-east; `a` stands on (2, 6), two
    // tiles away: too far.
    let chair = pos(4, 6);
    let seat = Seat {
        at: chair,
        facing: Facing::Ne,
    };
    for at in [chair, pos(3, 1), pos(2, 6), pos(1, 6), OFF_MAP] {
        send_msg(&mut a, ClientMsg::Sit { at }).await;
        assert_eq!(
            next_msg(&mut a.client).await,
            ServerMsg::Corrected { pos: a.pos, seq: 0 },
            "{at:?}"
        );
    }

    // Next to it, `a` sits, and both see it.
    walk_to(&mut a, pos(5, 6)).await;
    send_msg(&mut a, ClientMsg::Sit { at: chair }).await;
    let sat = ServerMsg::Sat { id: a.id, seat };
    assert_eq!(next_about(&mut a.client, a.id).await, sat);
    assert!(matches!(
        next_about(&mut b.client, a.id).await,
        ServerMsg::Walk { .. }
    ));
    assert_eq!(next_about(&mut b.client, a.id).await, sat);

    // The seat is taken: `b`, next to it too, is refused.
    walk_to(&mut b, pos(4, 7)).await;
    send_msg(&mut b, ClientMsg::Sit { at: chair }).await;
    assert_eq!(
        next_msg(&mut b.client).await,
        ServerMsg::Corrected {
            pos: pos(4, 7),
            seq: 0
        }
    );

    // A newcomer's snapshot shows `a` seated.
    let mut c = join(addr).await;
    enter_study(&mut c).await;
    let seen = c.players.iter().find(|p| p.id == a.id).expect("a is there");
    assert_eq!(seen.seat, Some(seat));
    assert_eq!(seen.pos, pos(5, 6), "a stands up where it sat down from");

    // Once `a` stands up, the seat is free for `b`.
    walk_to(&mut a, pos(1, 7)).await;
    send_msg(&mut b, ClientMsg::Sit { at: chair }).await;
    assert_eq!(
        next_about(&mut b.client, b.id).await,
        ServerMsg::Sat { id: b.id, seat }
    );
    drop(clock);
}

#[tokio::test(start_paused = true)]
async fn move_stands_up() {
    let clock = hold_the_clock();
    let addr = spawn_server().await;
    let mut a = join(addr).await;
    let mut b = join(addr).await;
    next_msg(&mut a.client).await; // Joined (b)

    // A bench on the plaza: (22, 23), next to spawn.
    let bench = pos(22, 23);
    let seat = plaza().seat_at(bench).expect("the bench is a seat");
    send_msg(&mut a, ClientMsg::Sit { at: bench }).await;
    assert_eq!(
        next_about(&mut b.client, a.id).await,
        ServerMsg::Sat { id: a.id, seat }
    );

    // A click stands `a` up, then walks: `Stood` comes before the `Walk`.
    walk_to(&mut a, pos(21, 20)).await;
    assert_eq!(
        next_about(&mut b.client, a.id).await,
        ServerMsg::Stood { id: a.id }
    );
    assert!(matches!(
        next_about(&mut b.client, a.id).await,
        ServerMsg::Walk { .. }
    ));

    // A key step stands up too.
    walk_to(&mut a, SPAWN).await;
    next_about(&mut b.client, a.id).await; // Walk
    send_msg(&mut a, ClientMsg::Sit { at: bench }).await;
    next_about(&mut b.client, a.id).await; // Sat
    send_msg(
        &mut a,
        ClientMsg::Step {
            to: pos(20, 22),
            seq: 1,
        },
    )
    .await;
    assert_eq!(
        next_about(&mut b.client, a.id).await,
        ServerMsg::Stood { id: a.id }
    );
    let walk = ServerMsg::Walk {
        id: a.id,
        path: vec![pos(20, 22)],
    };
    assert_eq!(next_about(&mut b.client, a.id).await, walk);
    // `a` gets the same, after its own `Sat` and `Stood`.
    while next_about(&mut a.client, a.id).await != walk {}
    tokio::time::advance(STEP).await;

    // A click on the tile `a` stands on, while seated, stands up without a
    // walk.
    walk_to(&mut a, SPAWN).await;
    next_about(&mut b.client, a.id).await; // Walk
    send_msg(&mut a, ClientMsg::Sit { at: bench }).await;
    next_about(&mut b.client, a.id).await; // Sat
    send_msg(&mut a, ClientMsg::MoveTo { to: SPAWN }).await;
    assert_eq!(
        next_about(&mut b.client, a.id).await,
        ServerMsg::Stood { id: a.id }
    );
    assert_nothing_pending(&mut b, WATER).await;

    // A refused move leaves `a` seated: no `Stood`.
    send_msg(&mut a, ClientMsg::Sit { at: bench }).await;
    next_about(&mut b.client, a.id).await; // Sat
    send_msg(&mut a, ClientMsg::MoveTo { to: WATER }).await;
    loop {
        match next_msg(&mut a.client).await {
            ServerMsg::Corrected { pos, .. } => {
                assert_eq!(pos, SPAWN);
                break;
            }
            ServerMsg::Sat { .. } | ServerMsg::Stood { .. } => {}
            other => panic!("unexpected {other:?}"),
        }
    }
    assert_nothing_pending(&mut b, WATER).await;
    drop(clock);
}

#[tokio::test]
async fn gesture_rate_limited() {
    let addr = spawn_server().await;
    let mut a = join(addr).await;
    let mut b = join(addr).await;
    next_msg(&mut a.client).await; // Joined (b)

    // One wave reaches everyone in the room, the sender too.
    let wave = ClientMsg::Gesture {
        gesture: Gesture::Wave,
    };
    send_msg(&mut a, wave.clone()).await;
    let waved = ServerMsg::Gesture {
        id: a.id,
        gesture: Gesture::Wave,
    };
    assert_eq!(next_msg(&mut a.client).await, waved);
    assert_eq!(next_msg(&mut b.client).await, waved);

    // A burst of 20 dances: only what the gesture limit allows gets
    // through.
    const BURST: usize = 20;
    for _ in 0..BURST {
        send_msg(
            &mut a,
            ClientMsg::Gesture {
                gesture: Gesture::Dance,
            },
        )
        .await;
    }
    // Then a key step marks the end of the burst for `b`: the room handles
    // `a`'s messages in order, so every dance it let through reaches `b`
    // before this step's `Walk`. The burst has been judged by now; waiting
    // 1.1 s refills every bucket, so the step passes even if the gesture
    // limit is broken in a way that spends the move limit too. A broken
    // limit then shows up in the count below, not as a missing `Walk`.
    tokio::time::sleep(Duration::from_millis(1_100)).await;
    let to = pos(SPAWN.x - 1, SPAWN.y);
    send_msg(&mut a, ClientMsg::Step { to, seq: 1 }).await;
    let mut dances = 0;
    loop {
        match next_msg(&mut b.client).await {
            ServerMsg::Gesture { id, .. } if id == a.id => dances += 1,
            ServerMsg::Walk { id, .. } if id == a.id => break,
            other => panic!("unexpected {other:?}"),
        }
    }
    // Book ch. 11 (tests): the message says what went wrong, so a failure
    // reads as a bug report instead of a bare number.
    // The bucket holds 2 a second and the first wave took one, so 1 dance
    // passes; allow one more for what refills while the burst is sent.
    assert!(
        (1..=2).contains(&dances),
        "the gesture limit let {dances} of {BURST} dances through; expected 1 (2 at most)"
    );
}

#[tokio::test(start_paused = true)]
async fn reconnect_lands_in_plaza() {
    let clock = hold_the_clock();
    let addr = spawn_server().await;
    let mut c = join(addr).await;
    enter_study(&mut c).await;
    let mut a = join(addr).await;
    enter_study(&mut a).await;
    next_about(&mut c.client, a.id).await; // Joined (a)

    // `a`'s connection drops while inside, and the browser reconnects.
    a.client.close(None).await.unwrap();
    assert_eq!(
        next_about(&mut c.client, a.id).await,
        ServerMsg::Left { id: a.id }
    );
    let again = join(addr).await;
    assert_eq!(again.room.key, RoomKind::Plaza);
    assert_eq!(again.pos, SPAWN, "a fresh snapshot, at spawn");
    assert!(again.players.iter().all(|p| p.id != a.id));

    // No ghost in the room: a newcomer sees only `c` there.
    let mut d = join(addr).await;
    enter_study(&mut d).await;
    let ids: Vec<PlayerId> = d.players.iter().map(|p| p.id).collect();
    assert_eq!(ids.len(), 2, "{ids:?}");
    assert!(ids.contains(&c.id) && ids.contains(&d.id));
    drop(clock);
}

/// A guest's plaza language comes from `/ws?lang=..`; a client that sends
/// none (an M1.5 tab) or an unknown one lands in a Portuguese plaza.
#[tokio::test]
async fn missing_lang_param_defaults_to_pt() {
    let addr = spawn_server().await;
    for (path, lang) in [
        ("/ws", Lang::Pt),
        ("/ws?lang=xx", Lang::Pt),
        ("/ws?lang=", Lang::Pt),
        ("/ws?other=1", Lang::Pt),
        ("/ws?lang=en", Lang::En),
        ("/ws?lang=pt", Lang::Pt),
    ] {
        let (mut client, _) = connect_async(format!("ws://{addr}{path}")).await.unwrap();
        assert!(matches!(
            next_msg(&mut client).await,
            ServerMsg::Hello { .. }
        ));
        match next_msg(&mut client).await {
            ServerMsg::Welcome { room, .. } => assert_eq!(room.lang, lang, "{path}"),
            other => panic!("expected Welcome, got {other:?}"),
        }
    }
}

/// Forged door, seat and gesture messages, from bad tiles or plain
/// garbage, are refused or ignored, and never take the server down.
#[tokio::test(start_paused = true)]
async fn forged_door_seat_and_gesture_never_panic() {
    let clock = hold_the_clock();
    let addr = spawn_server().await;
    let mut a = join(addr).await;

    let forged = [
        r#"{"v":2,"msg":{"type":"use_door","at":{"x":10,"y":12}}}"#,
        r#"{"v":2,"msg":{"type":"sit","at":{"x":65535,"y":65535}}}"#,
        r#"{"v":2,"msg":{"type":"sit","at":{"x":17,"y":14}}}"#,
        r#"{"v":2,"msg":{"type":"sit","at":{"x":21,"y":22}}}"#,
    ];
    for text in forged {
        send(&mut a.client, text.to_string()).await;
        match next_msg(&mut a.client).await {
            ServerMsg::Corrected { pos, .. } => assert_eq!(pos, SPAWN, "{text}"),
            ServerMsg::Error {
                code: ErrorCode::BadMessage,
            } => {}
            other => panic!("{text}: unexpected {other:?}"),
        }
    }
    let garbage = [
        r#"{"v":2,"msg":{"type":"sit"}}"#,
        r#"{"v":2,"msg":{"type":"sit","at":{"x":-1,"y":3}}}"#,
        r#"{"v":2,"msg":{"type":"gesture","gesture":"fly"}}"#,
        r#"{"v":2,"msg":{"type":"gesture"}}"#,
        r#"{"v":2,"msg":{"type":"use_door","door":"study_room"}}"#,
    ];
    for text in garbage.iter().take(4) {
        send(&mut a.client, text.to_string()).await;
        assert_eq!(
            next_msg(&mut a.client).await,
            ServerMsg::Error {
                code: ErrorCode::BadMessage
            },
            "{text}"
        );
    }
    // Extra fields are ignored, like everywhere in the protocol: it is
    // still just "use the door I stand on", refused at spawn.
    send(&mut a.client, garbage[4].to_string()).await;
    assert_eq!(
        next_msg(&mut a.client).await,
        ServerMsg::Corrected { pos: SPAWN, seq: 0 }
    );

    // Inside the room, the same forgeries, and a door message mid-walk.
    enter_study(&mut a).await;
    send_msg(&mut a, ClientMsg::Sit { at: pos(0, 0) }).await;
    assert!(matches!(
        next_msg(&mut a.client).await,
        ServerMsg::Corrected { .. }
    ));
    send_msg(&mut a, ClientMsg::UseDoor).await;
    assert!(matches!(
        next_msg(&mut a.client).await,
        ServerMsg::Corrected { .. }
    ));

    // The server is still up for this guest and for a new one.
    send_msg(&mut a, ClientMsg::Ping { nonce: 5 }).await;
    assert_eq!(next_msg(&mut a.client).await, ServerMsg::Pong { nonce: 5 });
    let b = join(addr).await;
    assert_eq!(b.room.key, RoomKind::Plaza);
    drop(clock);
}

/// QA, PR #92: Bob leaves the study room and stays on the tile in front of
/// the plaza door; Alice leaves right after. The tile her door leads to is
/// taken, so the server looks for the nearest free one, and that must never
/// be a door tile: there, the real client sees "a walk that ends on a door"
/// and asks for the door again on its own, ~0.4 s after the `Welcome`, and
/// the server rightly took her back in. Now she lands beside the door, and
/// that second request is refused against her *current* room and tile.
#[tokio::test(start_paused = true)]
async fn second_door_request_after_leaving_keeps_you_out() {
    let clock = hold_the_clock();
    let addr = spawn_server().await;
    let mut bob = join(addr).await;
    let mut alice = join(addr).await;
    enter_study(&mut bob).await;
    enter_study(&mut alice).await;

    // Bob goes out first and stays where he lands.
    walk_to(&mut bob, ROOM_DOOR).await;
    send_msg(&mut bob, ClientMsg::UseDoor).await;
    read_welcome(&mut bob).await;
    assert_eq!(bob.pos, STUDY_FRONT);

    // Alice goes out right after: never onto a door tile.
    walk_to(&mut alice, ROOM_DOOR).await;
    send_msg(&mut alice, ClientMsg::UseDoor).await;
    read_welcome(&mut alice).await;
    assert_eq!(alice.room.key, RoomKind::Plaza);
    assert_ne!(alice.pos, STUDY_FRONT, "Bob stands there");
    assert!(
        plaza().door_at(alice.pos).is_none(),
        "landed on a door tile: {:?}",
        alice.pos
    );

    // The client's stray second request: refused, and she stays outside.
    send_msg(&mut alice, ClientMsg::UseDoor).await;
    // Book ch. 6 (enums and `match`): the answer is one variant of
    // `ServerMsg`; only `Corrected` (a refusal) passes, a `Welcome` fails.
    loop {
        match next_msg(&mut alice.client).await {
            ServerMsg::Corrected { pos, .. } => {
                assert_eq!(pos, alice.pos);
                break;
            }
            ServerMsg::Welcome { room, .. } => panic!("taken back to {:?}", room.key),
            _ => {}
        }
    }
    assert_nothing_pending(&mut alice, WATER).await;
    drop(clock);
}
