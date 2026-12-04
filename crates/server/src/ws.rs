//! The `/ws` WebSocket endpoint: one task per connected client. Each
//! connection joins a plaza, passes the guest's moves, doors, seats and
//! gestures to the room after the rate limit, and forwards what the room
//! sends back.

use std::sync::Arc;
use std::time::Instant;

use axum::extract::State;
use axum::extract::ws::{CloseFrame, Message, WebSocket, WebSocketUpgrade, close_code};
use axum::response::Response;
use lambdaria_shared::crate_version;
use lambdaria_shared::protocol::{
    ClientMsg, DecodeError, ErrorCode, MAX_FRAME_BYTES, PROTOCOL_VERSION, ServerMsg, decode, encode,
};

use crate::limit::{RateLimit, Verdict};
use crate::room::Command;
use crate::rooms::{Membership, Rooms};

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
// Book ch. 16 (Arc): axum hands every request a clone of the `Arc`, so all
// connections share the one plaza directory.
pub async fn upgrade(State(rooms): State<Arc<Rooms>>, ws: WebSocketUpgrade) -> Response {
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
            handle(socket, rooms).await;
            tracing::info!("client disconnected");
        })
}

/// What to do with the connection after handling one event.
enum Next {
    Continue,
    Close,
}

/// One client session: its socket, its place in a plaza and its rate
/// limits.
struct Session {
    socket: WebSocket,
    rooms: Arc<Rooms>,
    member: Membership,
    /// Moves, doors and seats.
    limit: RateLimit,
    gesture_limit: RateLimit,
}

/// What a client message asks the room for, once it passes its limit.
// Book ch. 6 (enums): a door is not a plain command, since the connection
// waits for the answer and may change rooms, so it gets its own variant.
enum Request {
    Room(Command),
    Door,
}

/// Runs one client session until it disconnects or must be closed.
async fn handle(mut socket: WebSocket, rooms: Arc<Rooms>) {
    let hello = ServerMsg::Hello {
        protocol: PROTOCOL_VERSION,
        server_version: crate_version().to_string(),
    };
    let write_timeout = rooms.settings().write_timeout;
    if send_text(&mut socket, encode(&hello), write_timeout)
        .await
        .is_err()
    {
        return;
    }
    if send_text(&mut socket, M0_RELOAD_NOTICE.to_string(), write_timeout)
        .await
        .is_err()
    {
        return;
    }

    let settings = rooms.settings().clone();
    let mut session = Session {
        socket,
        member: rooms.join(),
        limit: RateLimit::new(
            settings.moves_per_second,
            settings.over_limit_close_after,
            Instant::now(),
        ),
        gesture_limit: RateLimit::new(
            settings.gestures_per_second,
            settings.over_limit_close_after,
            Instant::now(),
        ),
        rooms,
    };

    // The connection is closed when the client has sent nothing until this
    // deadline. Only client frames push it back: messages from the room
    // don't, so a silent client is closed even in a busy plaza.
    // Book ch. 17 (pinning): `select!` polls the same timer on every turn of
    // the loop, so it must stay in one place in memory; `pin!` fixes it there.
    let idle = tokio::time::sleep(settings.idle_timeout);
    tokio::pin!(idle);

    loop {
        // Book ch. 17 (select!): wait for whichever comes first, a frame
        // from the client, a message from the room or the idle deadline, and
        // handle that one.
        let next = tokio::select! {
            frame = session.socket.recv() => match frame {
                Some(Ok(frame)) => {
                    idle.as_mut()
                        .reset(tokio::time::Instant::now() + settings.idle_timeout);
                    session.on_frame(frame).await
                }
                // `recv` ends (`None`) when the stream closes, and fails on a
                // broken connection or a frame over the size limit.
                None | Some(Err(_)) => Next::Close,
            },
            () = &mut idle => {
                tracing::info!("closing an idle connection");
                session.close(close_code::AWAY, "idle").await;
                Next::Close
            }
            out = session.member.outbox.recv() => match out {
                Some(msg) => session.send(&msg).await,
                // The room dropped this guest for being too slow.
                None => {
                    session.close(close_code::AGAIN, "too slow").await;
                    Next::Close
                }
            },
        };
        if let Next::Close = next {
            break;
        }
    }
    // Dropping the session drops the membership, which tells the room this
    // guest left.
}

impl Session {
    async fn on_frame(&mut self, frame: Message) -> Next {
        match frame {
            Message::Text(text) => self.on_text(text.as_str()).await,
            // Keep reading after the client's Close: the WebSocket layer
            // queues the Close reply (RFC 6455 section 5.5.1) and sends it on
            // the next read, which then returns `None` and ends the loop.
            // Breaking here would drop the socket before the reply goes out.
            Message::Close(_) => Next::Continue,
            // Binary frames are not part of the protocol; ping/pong frames
            // are answered by the WebSocket layer itself.
            Message::Binary(_) => self.reply_error(ErrorCode::BadMessage).await,
            Message::Ping(_) | Message::Pong(_) => Next::Continue,
        }
    }

    /// Handles one text frame. Message contents are never logged.
    async fn on_text(&mut self, text: &str) -> Next {
        // Book ch. 6 (match): the compiler checks that every outcome of
        // `decode` and every client message kind is handled.
        let id = self.member.id;
        let (request, is_gesture) = match decode::<ClientMsg>(text) {
            Ok(ClientMsg::Ping { nonce }) => return self.send(&ServerMsg::Pong { nonce }).await,
            Ok(ClientMsg::MoveTo { to }) => (Request::Room(Command::MoveTo { id, to }), false),
            Ok(ClientMsg::Step { to, seq }) => {
                (Request::Room(Command::Step { id, to, seq }), false)
            }
            Ok(ClientMsg::Sit { at }) => (Request::Room(Command::Sit { id, at }), false),
            Ok(ClientMsg::UseDoor) => (Request::Door, false),
            Ok(ClientMsg::Gesture { gesture }) => {
                (Request::Room(Command::Gesture { id, gesture }), true)
            }
            Err(DecodeError::Malformed) => return self.reply_error(ErrorCode::BadMessage).await,
            Err(DecodeError::Version { got }) => {
                tracing::info!(got, "closing client with another protocol version");
                let mismatch = ServerMsg::Error {
                    code: ErrorCode::ProtocolMismatch,
                };
                let _ = self.send(&mismatch).await;
                self.close(CLOSE_PROTOCOL_MISMATCH, "protocol mismatch")
                    .await;
                return Next::Close;
            }
        };
        let limit = if is_gesture {
            &mut self.gesture_limit
        } else {
            &mut self.limit
        };
        match limit.check(Instant::now()) {
            Verdict::Allow => {}
            Verdict::Drop => return Next::Continue,
            Verdict::Close => {
                tracing::info!(
                    dropped = limit.dropped(),
                    "closing a client over the rate limit"
                );
                self.close(close_code::POLICY, "rate limit").await;
                return Next::Close;
            }
        }
        match request {
            Request::Room(command) => self.member.send(command),
            Request::Door => self.member.use_door().await,
        }
        Next::Continue
    }

    /// Sends `Error { code }` and keeps the connection open if that worked.
    async fn reply_error(&mut self, code: ErrorCode) -> Next {
        self.send(&ServerMsg::Error { code }).await
    }

    /// Encodes and sends one server message.
    async fn send(&mut self, msg: &ServerMsg) -> Next {
        let timeout = self.rooms.settings().write_timeout;
        match send_text(&mut self.socket, encode(msg), timeout).await {
            Ok(()) => Next::Continue,
            Err(()) => Next::Close,
        }
    }

    async fn close(&mut self, code: u16, reason: &'static str) {
        let frame = CloseFrame {
            code,
            reason: reason.into(),
        };
        let timeout = self.rooms.settings().write_timeout;
        let _ = tokio::time::timeout(timeout, self.socket.send(Message::Close(Some(frame)))).await;
    }
}

/// Sends one text frame, giving up after `timeout`: a client that can't take
/// a frame for that long is gone or stuck.
async fn send_text(
    socket: &mut WebSocket,
    text: String,
    timeout: std::time::Duration,
) -> Result<(), ()> {
    match tokio::time::timeout(timeout, socket.send(Message::text(text))).await {
        Ok(Ok(())) => Ok(()),
        Ok(Err(_)) | Err(_) => Err(()),
    }
}
