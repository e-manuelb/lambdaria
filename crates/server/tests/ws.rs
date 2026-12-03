//! Integration tests: each test starts the real server on a random port and
//! talks to it over TCP, like a browser would.
//!
//! Book ch. 11 (integration tests): files in `tests/` are compiled as separate
//! crates, so they can only use the public API of `lambdaria_server`.

use std::net::SocketAddr;
use std::time::Duration;

use futures_util::{SinkExt, StreamExt};
use lambdaria_shared::protocol::{
    ClientMsg, DecodeError, Envelope, ErrorCode, MAX_FRAME_BYTES, ServerMsg, decode, encode,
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
