//! The `/ws` WebSocket endpoint: one task per connected client.

use axum::extract::ws::{CloseFrame, Message, WebSocket, WebSocketUpgrade};
use axum::response::Response;
use lambdaria_shared::crate_version;
use lambdaria_shared::protocol::{
    ClientMsg, DecodeError, ErrorCode, MAX_FRAME_BYTES, PROTOCOL_VERSION, ServerMsg, decode, encode,
};

/// Close code sent when the client speaks another protocol version. Codes
/// 4000-4999 are reserved for applications by RFC 6455.
pub const CLOSE_PROTOCOL_MISMATCH: u16 = 4001;

/// Sent right after the Hello, for browser tabs still running the M0 client
/// (protocol 1). That client ignores the v2 Hello and never sends a frame,
/// so it would wait forever; this protocol-1 error tells it to reload.
/// Current clients ignore frames for older versions. Written by hand because
/// `encode` always uses the current version. Remove in M2 (ADR 011).
const M0_RELOAD_NOTICE: &str = r#"{"v":1,"msg":{"type":"error","code":"protocol_mismatch"}}"#;

/// `GET /ws`: switches the HTTP connection to the WebSocket protocol.
pub async fn upgrade(ws: WebSocketUpgrade) -> Response {
    // Frames or messages over the limit are rejected by the WebSocket layer
    // before they are buffered, so a client cannot make us hold a huge frame.
    ws.max_message_size(MAX_FRAME_BYTES)
        .max_frame_size(MAX_FRAME_BYTES)
        // Book ch. 13 (closures): `on_upgrade` takes a closure that runs once
        // the handshake is done; it receives the socket and returns a future.
        // Book ch. 16 (concurrency): axum runs each connection as its own
        // Tokio task, so clients are served at the same time and one slow
        // client never blocks the others. `async move` gives the task
        // ownership of `socket`, which is what lets it outlive this function.
        .on_upgrade(|socket| async move {
            tracing::info!("client connected");
            handle(socket).await;
            tracing::info!("client disconnected");
        })
}

/// What to do with the connection after handling one client frame.
enum Next {
    Continue,
    Close,
}

/// Runs one client session until it disconnects or must be closed.
async fn handle(mut socket: WebSocket) {
    let hello = ServerMsg::Hello {
        protocol: PROTOCOL_VERSION,
        server_version: crate_version().to_string(),
    };
    if send(&mut socket, &hello).await.is_err() {
        return;
    }
    if socket.send(Message::text(M0_RELOAD_NOTICE)).await.is_err() {
        return;
    }

    // Book ch. 17 (async): `recv().await` suspends this task until a frame
    // arrives, so thousands of idle clients cost no threads.
    // `while let` stops when the stream ends (`None`) or a frame fails to
    // read, which includes a frame over `MAX_FRAME_BYTES`.
    while let Some(Ok(frame)) = socket.recv().await {
        let next = match frame {
            Message::Text(text) => on_text(&mut socket, text.as_str()).await,
            // Keep reading after the client's Close: the WebSocket layer queues
            // the Close reply (RFC 6455 section 5.5.1) and sends it on the next
            // read, which then returns `None` and ends the loop. Breaking here
            // would drop the socket before the reply goes out.
            Message::Close(_) => Next::Continue,
            // Binary frames are not part of the protocol; ping/pong frames
            // are answered by the WebSocket layer itself.
            Message::Binary(_) => reply_error(&mut socket, ErrorCode::BadMessage).await,
            Message::Ping(_) | Message::Pong(_) => Next::Continue,
        };
        if let Next::Close = next {
            break;
        }
    }
}

/// Handles one text frame. Message contents are never logged.
async fn on_text(socket: &mut WebSocket, text: &str) -> Next {
    // Book ch. 6 (match): the compiler checks that every outcome of `decode`
    // and every client message kind is handled.
    match decode::<ClientMsg>(text) {
        Ok(ClientMsg::Ping { nonce }) => match send(socket, &ServerMsg::Pong { nonce }).await {
            Ok(()) => Next::Continue,
            Err(_) => Next::Close,
        },
        // The plaza room that answers movement comes in M1 Task 4. Until
        // then these valid messages are ignored, not reported as errors.
        Ok(ClientMsg::MoveTo { .. } | ClientMsg::Step { .. }) => Next::Continue,
        Err(DecodeError::Malformed) => reply_error(socket, ErrorCode::BadMessage).await,
        Err(DecodeError::Version { got }) => {
            tracing::info!(got, "closing client with another protocol version");
            let _ = send(
                socket,
                &ServerMsg::Error {
                    code: ErrorCode::ProtocolMismatch,
                },
            )
            .await;
            let close = CloseFrame {
                code: CLOSE_PROTOCOL_MISMATCH,
                reason: "protocol mismatch".into(),
            };
            let _ = socket.send(Message::Close(Some(close))).await;
            Next::Close
        }
    }
}

/// Sends `Error { code }` and keeps the connection open if that worked.
async fn reply_error(socket: &mut WebSocket, code: ErrorCode) -> Next {
    match send(socket, &ServerMsg::Error { code }).await {
        Ok(()) => Next::Continue,
        Err(_) => Next::Close,
    }
}

/// Encodes and sends one server message.
async fn send(socket: &mut WebSocket, msg: &ServerMsg) -> Result<(), axum::Error> {
    socket.send(Message::text(encode(msg))).await
}
