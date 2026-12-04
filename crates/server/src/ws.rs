//! The `/ws` WebSocket endpoint: one task per connected client. Each
//! connection joins a plaza, passes the guest's moves, doors, seats and
//! gestures to the room after the rate limit, checks and stores chat
//! messages before the room broadcasts them (ADR 025), and forwards what
//! the room sends back.

use std::sync::Arc;
use std::time::{Duration, Instant};

use axum::extract::ws::{CloseFrame, Message, WebSocket, WebSocketUpgrade, close_code};
use axum::extract::{Query, State};
use axum::http::HeaderMap;
use axum::response::Response;
use lambdaria_shared::chat::ChatText;
use lambdaria_shared::crate_version;
use lambdaria_shared::protocol::{
    ChatAccess, ChatRefusal, ClientMsg, DecodeError, ErrorCode, Lang, Look, MAX_FRAME_BYTES,
    PROTOCOL_VERSION, ServerMsg, decode, encode,
};
use serde::Deserialize;
use sqlx::PgPool;

use crate::auth::{self, AuthError};
use crate::limit::{ChatBuckets, Flood, RateLimit, Verdict};
use crate::room::Command;
use crate::rooms::{Membership, Rooms};
use crate::{AppState, chat, filter};

/// Close code sent when the client speaks another protocol version. Codes
/// 4000-4999 are reserved for applications by RFC 6455.
pub const CLOSE_PROTOCOL_MISMATCH: u16 = 4001;

/// The query string of `/ws`, such as `?lang=en`.
#[derive(Debug, Deserialize)]
pub struct WsQuery {
    /// The guest's language tag. Read as plain text, not as a `Lang`, so an
    /// unknown tag falls back to Portuguese instead of failing the upgrade.
    lang: Option<String>,
}

impl WsQuery {
    /// The language of the plaza to join: the one asked for, or Portuguese
    /// when it is missing or unknown (an M1.5 client sends none).
    fn lang(&self) -> Lang {
        // Book ch. 6 (Option): `and_then` goes on only with a tag, and
        // `unwrap_or_default` takes `Lang::default()`, Portuguese, for any
        // `None` on the way.
        self.lang
            .as_deref()
            .and_then(Lang::from_tag)
            .unwrap_or_default()
    }
}

/// Who joins the plaza: a signed-in account with a finished profile plays
/// with its own name, look and language, and may chat; anyone else is a
/// guest.
#[derive(Debug)]
enum Player {
    Guest {
        lang: Lang,
    },
    Account {
        name: String,
        look: Look,
        lang: Lang,
        writer: Writer,
    },
}

/// What the connection of an account needs to chat.
#[derive(Debug)]
struct Writer {
    account: i64,
    pool: PgPool,
    /// The rest of a new account's wait; `None` once it is over.
    wait: Option<Wait>,
}

/// A new account's wait (spec 9): when it ends, as the client is told
/// (unix seconds) and on the server's clock.
#[derive(Debug, Clone, Copy)]
struct Wait {
    opens_at: u64,
    // Tokio's clock, so a test can pause it and move it forward.
    until: tokio::time::Instant,
}

/// `GET /ws`: switches the HTTP connection to the WebSocket protocol. The
/// `Origin` check has already run (`auth::routes::check_origin`).
// Book ch. 16 (Arc): axum hands every request a clone of the state, so all
// connections share the one plaza directory.
pub async fn upgrade(
    State(state): State<AppState>,
    Query(query): Query<WsQuery>,
    headers: HeaderMap,
    ws: WebSocketUpgrade,
) -> Response {
    // The session cookie, read before the upgrade: once the connection is
    // a WebSocket there are no more HTTP headers.
    let player = match auth::signed_in(state.pool.as_ref(), &headers).await {
        Ok(account) => match (account.player(), state.pool.clone()) {
            (Some((name, look, lang)), Some(pool)) => {
                let wait = state.settings.new_account_chat_wait;
                match chat::wait_left(&pool, account.id, wait).await {
                    Ok(wait) => Player::Account {
                        name,
                        look,
                        lang,
                        writer: Writer {
                            account: account.id,
                            pool,
                            wait: wait.map(|(opens_at, left)| Wait {
                                opens_at,
                                until: tokio::time::Instant::now() + left,
                            }),
                        },
                    },
                    Err(error) => {
                        tracing::error!("chat wait lookup failed, joining as a guest: {error}");
                        Player::Guest { lang }
                    }
                }
            }
            // Signed in, but the first-login profile is not done yet (a
            // signed-in account always comes with a database).
            _ => Player::Guest { lang: query.lang() },
        },
        Err(AuthError::NotSignedIn) => Player::Guest { lang: query.lang() },
        // A database error must not lock anyone out: join as a guest.
        Err(error) => {
            tracing::error!("session lookup failed, joining as a guest: {error}");
            Player::Guest { lang: query.lang() }
        }
    };
    let rooms = state.rooms;
    let buckets = state.chat_buckets;
    // Frames or messages over the limit are rejected by the WebSocket layer
    // before they are buffered, so a client cannot make us hold a huge frame.
    ws.max_message_size(MAX_FRAME_BYTES)
        .max_frame_size(MAX_FRAME_BYTES)
        // Book ch. 13 (closures): `on_upgrade` takes a closure that runs once
        // the handshake is done; it receives the socket and returns a future.
        // `move` hands it `rooms` and `player`, as it runs after we return.
        // Book ch. 16 (concurrency): axum runs each connection as its own
        // Tokio task, so clients are served at the same time and one slow
        // client never blocks the others. `async move` gives the task
        // ownership of `socket`, which is what lets it outlive this function.
        .on_upgrade(move |socket| async move {
            tracing::info!("client connected");
            handle(socket, rooms, buckets, player).await;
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
    chat: Chat,
}

/// The chat side of one connection.
struct Chat {
    /// `None` for a guest, who reads but cannot write.
    writer: Option<Writer>,
    /// The per-account limit, shared by every connection.
    buckets: Arc<ChatBuckets>,
    /// Closes a connection whose messages keep being refused.
    flood: Flood,
    counts: ChatCounts,
}

/// What this connection did in the chat, logged when it ends: counts only,
/// never text, names or ids (ADR 010).
#[derive(Debug, Default)]
struct ChatCounts {
    sent: u64,
    guest: u64,
    waiting: u64,
    slow_down: u64,
    invalid: u64,
}

impl ChatCounts {
    fn refused(&mut self, reason: ChatRefusal) {
        // Book ch. 6 (match): one counter per refusal; a new kind of
        // refusal will not compile until it is counted.
        let counter = match reason {
            ChatRefusal::Guest => &mut self.guest,
            ChatRefusal::NewAccount { .. } => &mut self.waiting,
            ChatRefusal::SlowDown { .. } => &mut self.slow_down,
            ChatRefusal::Invalid => &mut self.invalid,
        };
        *counter += 1;
    }

    fn log(&self) {
        let ChatCounts {
            sent,
            guest,
            waiting,
            slow_down,
            invalid,
        } = *self;
        if sent + guest + waiting + slow_down + invalid > 0 {
            tracing::info!(sent, guest, waiting, slow_down, invalid, "chat counts");
        }
    }
}

impl Chat {
    /// Whether this connection may write now.
    fn access(&self, now: tokio::time::Instant) -> ChatAccess {
        match &self.writer {
            None => ChatAccess::Guest,
            Some(Writer {
                wait: Some(wait), ..
            }) if now < wait.until => ChatAccess::NewAccount {
                opens_at: wait.opens_at,
            },
            Some(_) => ChatAccess::Open,
        }
    }

    /// When a new account's wait ends, while it has not yet.
    fn wait_until(&self) -> Option<tokio::time::Instant> {
        self.writer.as_ref()?.wait.map(|wait| wait.until)
    }

    /// Checks one message in the plan's order: access, then the limit,
    /// then the text. A message that passes takes a token from the
    /// account's bucket; one with a bad text takes none.
    fn judge(
        &self,
        raw: &str,
        now: tokio::time::Instant,
    ) -> Result<(&Writer, ChatText), ChatRefusal> {
        if let Some(refusal) = self.access(now).refusal() {
            return Err(refusal);
        }
        // `access` is `Open` only with a writer.
        let Some(writer) = &self.writer else {
            return Err(ChatRefusal::Guest);
        };
        self.buckets.check(writer.account, now).map_err(slow_down)?;
        let text = ChatText::parse(raw).map_err(|_| ChatRefusal::Invalid)?;
        // The word filter runs on the cleaned text, so a zero-width
        // character can no longer split a word to slip it through. Book
        // ch. 5 (newtype): the masked text is a new `String`, and `parse`
        // is the only way back to a `ChatText`. Masking keeps the length
        // and the spaces, so it passes again.
        let text =
            ChatText::parse(&filter::mask(text.as_str())).map_err(|_| ChatRefusal::Invalid)?;
        // Another connection of the account may have taken the last token
        // since `check`; `take` decides.
        self.buckets.take(writer.account, now).map_err(slow_down)?;
        Ok((writer, text))
    }
}

/// `SlowDown` with the wait rounded up to whole seconds.
fn slow_down(wait: Duration) -> ChatRefusal {
    let secs = wait.as_secs() + u64::from(wait.subsec_nanos() > 0);
    ChatRefusal::SlowDown {
        retry_after_secs: u32::try_from(secs).unwrap_or(u32::MAX),
    }
}

/// Completes when `until` comes, or never for `None`.
async fn wait_ends(until: Option<tokio::time::Instant>) {
    match until {
        Some(until) => tokio::time::sleep_until(until).await,
        None => std::future::pending().await,
    }
}

/// What a client message asks the room for, once it passes its limit.
// Book ch. 6 (enums): a door is not a plain command, since the connection
// waits for the answer and may change rooms, so it gets its own variant.
enum Request {
    Room(Command),
    Door,
}

/// Runs one client session until it disconnects or must be closed.
async fn handle(
    mut socket: WebSocket,
    rooms: Arc<Rooms>,
    buckets: Arc<ChatBuckets>,
    player: Player,
) {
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

    let settings = rooms.settings().clone();
    let (member, writer) = match player {
        Player::Guest { lang } => (rooms.join(lang), None),
        Player::Account {
            name,
            look,
            lang,
            writer,
        } => (rooms.join_as(lang, name, look), Some(writer)),
    };
    let mut session = Session {
        socket,
        member,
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
        chat: Chat {
            writer,
            buckets,
            flood: Flood::new(settings.over_limit_close_after),
            counts: ChatCounts::default(),
        },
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
            // A new account's wait ends while connected: say so at once.
            () = wait_ends(session.chat.wait_until()) => session.wait_over().await,
            () = &mut idle => {
                tracing::info!("closing an idle connection");
                session.close(close_code::AWAY, "idle").await;
                Next::Close
            }
            out = session.member.outbox.recv() => match out {
                Some(msg) => session.forward(&msg).await,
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
    session.chat.counts.log();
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
            Ok(ClientMsg::Say { text }) => return self.on_say(&text).await,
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

    /// Handles one chat message (ADR 025). Everything that can wait happens
    /// here, in the connection: the checks and the database write. The room
    /// gets the stored message and only broadcasts it, so it never awaits
    /// (ADR 010). Filtered words are masked before the text is stored or
    /// sent (see `judge` and [`filter`]). The text is never logged.
    async fn on_say(&mut self, raw: &str) -> Next {
        let now = tokio::time::Instant::now();
        let (account, pool, text) = match self.chat.judge(raw, now) {
            Ok((writer, text)) => (writer.account, writer.pool.clone(), text),
            Err(reason) => {
                self.chat.counts.refused(reason);
                if self.chat.flood.refused(now.into_std()) {
                    tracing::info!("closing a client flooding the chat");
                    self.close(close_code::POLICY, "rate limit").await;
                    return Next::Close;
                }
                return self.send(&ServerMsg::ChatRefused { reason }).await;
            }
        };
        let room = chat::room_key(self.member.room());
        match chat::store(&pool, &room, account, &text).await {
            Ok(stored) => {
                self.chat.counts.sent += 1;
                self.member.send(Command::Say {
                    id: self.member.id,
                    msg: stored.id,
                    // Book ch. 4 (ownership): the text moves into the
                    // command, with no copy.
                    text: text.into_string(),
                    at: stored.at,
                });
            }
            // Nobody hears an unstored message: a report must be able to
            // point at every message (Task 12). The error names the
            // failure only.
            Err(error) => tracing::error!("storing a message failed: {error}"),
        }
        Next::Continue
    }

    /// Sends a message from the room; after each `Welcome` (joining, or
    /// going through a door) the chat access follows it.
    async fn forward(&mut self, msg: &ServerMsg) -> Next {
        if let Next::Close = self.send(msg).await {
            return Next::Close;
        }
        if let ServerMsg::Welcome { .. } = msg {
            let access = self.chat.access(tokio::time::Instant::now());
            return self.send(&ServerMsg::ChatAccess { access }).await;
        }
        Next::Continue
    }

    /// A new account's wait is over: forget it and tell the client.
    async fn wait_over(&mut self) -> Next {
        if let Some(writer) = &mut self.chat.writer {
            writer.wait = None;
        }
        self.send(&ServerMsg::ChatAccess {
            access: ChatAccess::Open,
        })
        .await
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
