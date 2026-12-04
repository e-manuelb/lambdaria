//! Integration tests: each test starts the real server on a random port and
//! talks to it over TCP, like a browser would.
//!
//! Book ch. 11 (integration tests): files in `tests/` are compiled as separate
//! crates, so they can only use the public API of `lambdaria_server`.

use std::net::SocketAddr;
use std::time::Duration;

use futures_util::{SinkExt, StreamExt};
use lambdaria_shared::map::{maps, plaza};
use lambdaria_shared::path::find_path;
use lambdaria_shared::protocol::{
    ClientMsg, DecodeError, Envelope, ErrorCode, Facing, Gesture, MAX_FRAME_BYTES, MAX_PATH,
    PROTOCOL_VERSION, PlayerId, PlayerView, RoomKind, RoomName, Seat, ServerMsg, TilePos, decode,
    encode,
};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio_tungstenite::tungstenite::Message;
use tokio_tungstenite::tungstenite::protocol::CloseFrame;
use tokio_tungstenite::tungstenite::protocol::frame::coding::CloseCode;
use tokio_tungstenite::{MaybeTlsStream, WebSocketStream, connect_async};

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

/// The next frame, or a failure after 2 s instead of a hang.
async fn next_frame(
    client: &mut Client,
) -> Option<Result<Message, tokio_tungstenite::tungstenite::Error>> {
    tokio::time::timeout(Duration::from_secs(2), client.next())
        .await
        .expect("a frame within 2 s")
}

/// Reads the next text frame and decodes it as a server message. Fails
/// after 2 s instead of hanging.
async fn next_server_msg(client: &mut Client) -> ServerMsg {
    let frame = tokio::time::timeout(Duration::from_secs(2), client.next())
        .await
        .expect("a frame within 2 s");
    match frame {
        Some(Ok(Message::Text(text))) => decode(&text).unwrap(),
        other => panic!("expected a text frame, got {other:?}"),
    }
}

/// Reads the frames every connection starts with: the Hello, the reload
/// notice for M0 tabs and the plaza's Welcome.
async fn greeting(client: &mut Client) {
    let hello = next_server_msg(client).await;
    assert!(matches!(hello, ServerMsg::Hello { .. }), "{hello:?}");
    let frame = tokio::time::timeout(Duration::from_secs(2), client.next())
        .await
        .expect("the M0 notice within 2 s");
    match frame {
        Some(Ok(Message::Text(text))) => {
            assert_eq!(
                decode::<ServerMsg>(&text),
                Err(DecodeError::Version { got: 1 })
            );
        }
        other => panic!("expected the M0 reload notice, got {other:?}"),
    }
    let welcome = next_server_msg(client).await;
    assert!(matches!(welcome, ServerMsg::Welcome { .. }), "{welcome:?}");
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
    next_frame(&mut client).await; // The reload notice for M0 tabs.
    let welcome = next_server_msg(&mut client).await;
    assert!(matches!(welcome, ServerMsg::Welcome { .. }), "{welcome:?}");

    send(&mut client, encode(&ClientMsg::Ping { nonce: 42 })).await;
    assert_eq!(
        next_server_msg(&mut client).await,
        ServerMsg::Pong { nonce: 42 }
    );
}

/// A tab still running the M0 client (protocol 1) after the deploy. That
/// client never sends a frame before it decodes a Hello of its own version,
/// so the server can't wait to see a v1 frame. This replays exactly what
/// the M0 client does: it reads frames, ignores those whose `v` is not 1,
/// and decodes the rest. The second frame must be the v1 reload notice.
#[tokio::test]
async fn m0_tab_is_told_to_reload() {
    let addr = spawn_server().await;
    let mut client = connect(addr).await;

    let mut frames = Vec::new();
    for _ in 0..2 {
        match next_frame(&mut client).await {
            Some(Ok(Message::Text(text))) => frames.push(text.to_string()),
            other => panic!("expected a text frame, got {other:?}"),
        }
    }
    // What the M0 decoder sees: the envelope's version, then the message.
    let as_m0: Vec<Envelope<ServerMsg>> = frames
        .iter()
        .map(|f| serde_json::from_str(f).unwrap())
        .collect();
    assert_eq!(as_m0[0].v, 2, "the Hello is for current clients");
    assert_eq!(as_m0[1].v, 1, "{}", frames[1]);
    assert_eq!(
        as_m0[1].msg,
        ServerMsg::Error {
            code: ErrorCode::ProtocolMismatch
        }
    );
    assert_eq!(
        frames[1],
        r#"{"v":1,"msg":{"type":"error","code":"protocol_mismatch"}}"#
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
// front of it, and leads to (1, 6) in the room; the room's door is on
// (0, 6) and leads back to (10, 13).
// ---------------------------------------------------------------------

/// The study room's door on the plaza.
const STUDY_DOOR: TilePos = TilePos { x: 10, y: 12 };
/// The plaza tile in front of it.
const STUDY_FRONT: TilePos = TilePos { x: 10, y: 13 };
/// Where the plaza door leads, inside the room.
const ROOM_ENTRY: TilePos = TilePos { x: 1, y: 6 };
/// The room's own door, back to the plaza.
const ROOM_DOOR: TilePos = TilePos { x: 0, y: 6 };
/// The plaza's spawn.
const SPAWN: TilePos = TilePos { x: 21, y: 22 };
/// Water on the plaza, where no walk can end.
const WATER: TilePos = TilePos { x: 5, y: 35 };

fn pos(x: u16, y: u16) -> TilePos {
    TilePos { x, y }
}

/// One walking step at 4 tiles a second.
const STEP: Duration = Duration::from_millis(250);

/// Keeps Tokio's paused clock from moving on its own, so only
/// `tokio::time::advance` moves it (the same helper as in `plaza.rs`,
/// where it is explained). It gives up after 10 real seconds.
fn hold_the_clock() -> std::sync::mpsc::Sender<()> {
    let (release, held) = std::sync::mpsc::channel::<()>();
    tokio::task::spawn_blocking(move || {
        let _ = held.recv_timeout(Duration::from_secs(10));
    });
    release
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
/// clients (the M0 reload notice). Fails after 2 s.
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
/// it says.
async fn read_welcome(guest: &mut Guest) {
    loop {
        if let ServerMsg::Welcome { you, room, players } = next_msg(&mut guest.client).await {
            assert_eq!(you, guest.id);
            guest.pos = players.iter().find(|p| p.id == you).expect("listed").pos;
            guest.room = room;
            guest.players = players;
            return;
        }
    }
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
            Guest {
                client,
                id: you,
                pos,
                room,
                players,
            }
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
            ServerMsg::Joined { player } => player.id,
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
                tokio::time::advance(STEP * path.len() as u32).await;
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
    let walk = find_path(plaza(), SPAWN, STUDY_DOOR, MAX_PATH).expect("reachable");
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
    tokio::time::advance(STEP * (path.len() as u32 - 1)).await;
    send_msg(&mut a, ClientMsg::UseDoor).await;
    assert_eq!(
        next_msg(&mut a.client).await,
        ServerMsg::Corrected {
            pos: STUDY_DOOR,
            seq: 0
        }
    );

    // In front of the door is not the door either.
    tokio::time::advance(STEP).await;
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
    enter_study(&mut a).await;

    // `b` saw `a` walk to the door, then leave; `next_msg` fails after
    // 2 s, the limit of the Review Focus.
    assert!(matches!(
        next_about(&mut b.client, a.id).await,
        ServerMsg::Walk { .. }
    ));
    assert_eq!(
        next_about(&mut b.client, a.id).await,
        ServerMsg::Left { id: a.id }
    );
    match next_about(&mut c.client, a.id).await {
        ServerMsg::Joined { player } => {
            assert_eq!(player.pos, a.pos);
            assert_eq!(player.seat, None);
        }
        other => panic!("expected Joined, got {other:?}"),
    }
    let ids: Vec<PlayerId> = a.players.iter().map(|p| p.id).collect();
    assert!(ids.contains(&c.id) && ids.contains(&a.id) && ids.len() == 2);

    // From now on the plaza and the room only see their own members.
    walk_to(&mut a, pos(2, 6)).await;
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
        ServerMsg::Joined { player } => assert_eq!(player.pos, STUDY_FRONT),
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

    // The chair on (3, 6) faces north-east; `a` stands on (1, 6), two
    // tiles away: too far.
    let chair = pos(3, 6);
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
    walk_to(&mut a, pos(2, 6)).await;
    send_msg(&mut a, ClientMsg::Sit { at: chair }).await;
    let sat = ServerMsg::Sat { id: a.id, seat };
    assert_eq!(next_about(&mut a.client, a.id).await, sat);
    assert!(matches!(
        next_about(&mut b.client, a.id).await,
        ServerMsg::Walk { .. }
    ));
    assert_eq!(next_about(&mut b.client, a.id).await, sat);

    // The seat is taken: `b`, next to it too, is refused.
    walk_to(&mut b, pos(2, 7)).await;
    send_msg(&mut b, ClientMsg::Sit { at: chair }).await;
    assert_eq!(
        next_msg(&mut b.client).await,
        ServerMsg::Corrected {
            pos: pos(2, 7),
            seq: 0
        }
    );

    // A newcomer's snapshot shows `a` seated.
    let mut c = join(addr).await;
    enter_study(&mut c).await;
    let seen = c.players.iter().find(|p| p.id == a.id).expect("a is there");
    assert_eq!(seen.seat, Some(seat));
    assert_eq!(seen.pos, pos(2, 6), "a stands up where it sat down from");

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
