//! The connection to the game server: reconnect timing, how server
//! messages change the connection status, and handing the room messages to
//! the world (`world.rs`).
//!
//! The decisions live in [`Session`], plain Rust with no browser APIs, so
//! they are unit-tested on the host. The `browser` module wires them to a
//! real `WebSocket`, and its [`Link`] sends your moves.

use lambdaria_shared::protocol::{
    CLOSE_NO_RECONNECT, CLOSE_REASON_BANNED, CLOSE_REASON_REPLACED, ClientMsg, DecodeError,
    ErrorCode, Lang, PROTOCOL_VERSION, ServerMsg, decode, encode,
};

use crate::safety::FIRST_REPORT_PING;

/// Longest wait between reconnect attempts, in milliseconds.
const MAX_BACKOFF_MS: u32 = 30_000;

/// Wait before reconnect attempt number `attempt` (0-based): 1 s, 2 s, 4 s,
/// 8 s, ..., capped at 30 s.
pub fn backoff_ms(attempt: u32) -> u32 {
    // Book ch. 3 (integer overflow): `checked_shl` gives `None` instead of
    // overflowing when `attempt` is 32 or more, and `saturating_mul` stops
    // at `u32::MAX` instead of wrapping around to a small number.
    let factor = 1u32.checked_shl(attempt).unwrap_or(u32::MAX);
    1_000u32.saturating_mul(factor).min(MAX_BACKOFF_MS)
}

/// What the player sees about the connection.
// Book ch. 6 (enums): a variant can carry data; only `Connected` has a
// protocol number, and `match` makes the UI handle each state.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ConnStatus {
    Connecting,
    Connected {
        protocol: u16,
    },
    Disconnected,
    /// The server runs another protocol version; only a page reload helps.
    MustReload,
    /// The account opened a newer connection, in another tab or on another
    /// device, which took this one's place (ADR 039). No reconnect by
    /// itself, or two tabs would knock each other out forever; the player
    /// may choose to play here again ([`Session::play_here`]).
    Replaced,
    /// The account was banned (M9). `app.rs` shows the ban on a fresh page;
    /// this one stays offline for good.
    Banned,
}

/// What the browser side must do after an event.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    None,
    /// The server said Hello: start the keep-alive pings.
    StartPinging,
    /// The connection closed: open a new one after this many milliseconds.
    Reconnect {
        after_ms: u32,
    },
    /// Never reconnect by itself (protocol mismatch, replaced or banned).
    Stop,
}

/// Connection state across reconnects.
#[derive(Debug)]
pub struct Session {
    status: ConnStatus,
    /// Failed attempts since the last successful Hello.
    attempt: u32,
    /// Room messages decoded but not yet handed to the world.
    room: Vec<ServerMsg>,
}

impl Session {
    pub fn new() -> Self {
        Session {
            status: ConnStatus::Connecting,
            attempt: 0,
            room: Vec::new(),
        }
    }

    /// The room messages (`Welcome`, `Joined`, `Left`, `Walk`, `Corrected`,
    /// the seats and gestures `Sat`, `Stood` and `Gesture`, and the chat's
    /// `Said`, `ChatAccess`, `ChatRefused`, `Hidden` and `Typing`, a
    /// report's `Reported` and the `Pong` of the ping behind it, the answers
    /// about a question's report (`QuestionReported` and
    /// `QuestionReportRefused`), the lessons' `Progress` and `ChapterDone`,
    /// and the study session's frames: `ChapterStarted`, `SlotOpened`,
    /// `SlotResult`, `QuestionAsked`, `QuestionResult` and `StudyRefused`,
    /// and every message about a group, `GroupSigns` to `GroupRefused`)
    /// received since the last call, oldest first, for the world, the chat panel, the
    /// report dialog, the lesson catalog, the IDE and the groups.
    pub fn take_room_msgs(&mut self) -> Vec<ServerMsg> {
        // `mem::take` moves the list out and leaves an empty one behind.
        std::mem::take(&mut self.room)
    }

    pub fn status(&self) -> &ConnStatus {
        &self.status
    }

    /// The frame to send for `msg` (a move), or `None` while not connected:
    /// a move the server never gets must not be walked locally either.
    pub fn frame(&self, msg: &ClientMsg) -> Option<String> {
        matches!(self.status, ConnStatus::Connected { .. }).then(|| encode(msg))
    }

    /// Handles one text frame from the server.
    pub fn on_text(&mut self, text: &str) -> Action {
        match decode::<ServerMsg>(text) {
            Ok(ServerMsg::Hello { protocol, .. }) => {
                self.status = ConnStatus::Connected { protocol };
                self.attempt = 0;
                Action::StartPinging
            }
            // The server says we are out of date, or it writes a newer
            // protocol version: the server was updated and only a reload
            // brings the matching client. The server only checks versions
            // on frames we send, so the client must not wait for it to
            // close the socket.
            Ok(ServerMsg::Error {
                code: ErrorCode::ProtocolMismatch,
            }) => self.must_reload(),
            Err(DecodeError::Version { got }) if got > PROTOCOL_VERSION => self.must_reload(),
            // Book ch. 19 (patterns): `msg @ (A | B ...)` matches any of
            // these variants and binds the whole message to `msg`.
            Ok(
                msg @ (ServerMsg::Welcome { .. }
                | ServerMsg::Joined { .. }
                | ServerMsg::Left { .. }
                | ServerMsg::Walk { .. }
                | ServerMsg::Corrected { .. }
                | ServerMsg::Sat { .. }
                | ServerMsg::Stood { .. }
                | ServerMsg::Gesture { .. }
                | ServerMsg::Said { .. }
                | ServerMsg::ChatAccess { .. }
                | ServerMsg::ChatRefused { .. }
                | ServerMsg::Hidden { .. }
                | ServerMsg::Typing { .. }
                | ServerMsg::Reported
                | ServerMsg::QuestionReported
                | ServerMsg::QuestionReportRefused { .. }
                | ServerMsg::Progress { .. }
                | ServerMsg::ChapterDone { .. }
                | ServerMsg::ChapterStarted { .. }
                | ServerMsg::SlotOpened { .. }
                | ServerMsg::SlotResult { .. }
                | ServerMsg::QuestionAsked { .. }
                | ServerMsg::QuestionResult { .. }
                | ServerMsg::StudyRefused { .. }
                | ServerMsg::ReviewStarted { .. }
                | ServerMsg::ReviewDone { .. }
                | ServerMsg::BossStarted { .. }
                | ServerMsg::BossTurn { .. }
                | ServerMsg::BossResult { .. }
                | ServerMsg::BossCoffee { .. }
                | ServerMsg::BossOver { .. }
                | ServerMsg::BossRefused { .. }
                | ServerMsg::IslandOpened { .. }
                | ServerMsg::SailRefused { .. }
                | ServerMsg::DoorRefused { .. }
                | ServerMsg::GroupSigns { .. }
                | ServerMsg::GroupSign { .. }
                | ServerMsg::GroupSignGone { .. }
                | ServerMsg::GroupState { .. }
                | ServerMsg::GroupTurn { .. }
                | ServerMsg::GroupHelped { .. }
                | ServerMsg::GroupResult { .. }
                | ServerMsg::GroupPassed { .. }
                | ServerMsg::GroupCoffeeDrunk { .. }
                | ServerMsg::GroupWaiting { .. }
                | ServerMsg::GroupOver { .. }
                | ServerMsg::GroupRefused { .. }
                | ServerMsg::LookChanged { .. }),
            ) => {
                self.room.push(msg);
                Action::None
            }
            // The pong behind a report says that its answer came or never
            // will (`safety.rs`).
            Ok(msg @ ServerMsg::Pong { nonce }) if nonce >= FIRST_REPORT_PING => {
                self.room.push(msg);
                Action::None
            }
            // Other pongs and errors, and frames we cannot read, change
            // nothing.
            // That includes frames for older clients: the server sends one
            // to tabs still running the M0 client (ADR 011).
            Ok(_) | Err(_) => Action::None,
        }
    }

    fn must_reload(&mut self) -> Action {
        self.status = ConnStatus::MustReload;
        Action::None
    }

    /// Handles the connection closing, or failing to open, with the
    /// close frame's `code` and `reason`.
    pub fn on_close(&mut self, code: u16, reason: &str) -> Action {
        // Book ch. 6 (match guards): the code alone says "do not
        // reconnect"; the reason tells a takeover and a ban from the rest,
        // a version mismatch, which asks for a reload.
        match code {
            CLOSE_NO_RECONNECT if reason == CLOSE_REASON_REPLACED => {
                self.status = ConnStatus::Replaced;
                Action::Stop
            }
            // Once replaced, a tab stays offline until the player picks
            // "Play here" (which leaves this status). Any later close, such
            // as a 1006 from a socket that dropped without its close frame,
            // must not bring it back, or it would knock the new tab out
            // (board row 430).
            _ if self.status == ConnStatus::Replaced => Action::Stop,
            // A ban is for good as well: its page is on the way out.
            _ if self.status == ConnStatus::Banned => Action::Stop,
            CLOSE_NO_RECONNECT if reason == CLOSE_REASON_BANNED => {
                self.status = ConnStatus::Banned;
                Action::Stop
            }
            _ if code == CLOSE_NO_RECONNECT || self.status == ConnStatus::MustReload => {
                self.status = ConnStatus::MustReload;
                Action::Stop
            }
            _ => {
                self.status = ConnStatus::Disconnected;
                let after_ms = backoff_ms(self.attempt);
                self.attempt = self.attempt.saturating_add(1);
                Action::Reconnect { after_ms }
            }
        }
    }

    /// "Play here" after a takeover: connect again at once, which takes
    /// the account's place back from the other tab. Anything but
    /// [`ConnStatus::Replaced`] ignores it, so a second click while
    /// connecting does not open a second socket.
    pub fn play_here(&mut self) -> Action {
        if self.status != ConnStatus::Replaced {
            return Action::None;
        }
        self.status = ConnStatus::Connecting;
        self.attempt = 0;
        Action::Reconnect { after_ms: 0 }
    }
}

impl Default for Session {
    fn default() -> Self {
        Self::new()
    }
}

/// Server address, fixed at build time: `LAMBDARIA_WS_URL=wss://...
/// trunk build`. Without it, the local development server. The account
/// API's address comes from it too (`api::api_base`).
pub const SERVER_URL: &str = match option_env!("LAMBDARIA_WS_URL") {
    Some(url) => url,
    None => "ws://127.0.0.1:8080/ws",
};

/// The WebSocket address for a player who speaks `lang`: the server puts
/// them in a plaza of that language (ADR 021).
pub fn ws_url(base: &str, lang: Lang) -> String {
    // A base that already has a query string gets one more parameter.
    let sep = if base.contains('?') { '&' } else { '?' };
    format!("{base}{sep}lang={}", lang.tag())
}

pub use browser::{Link, connect};

/// The real WebSocket, driven by [`Session`].
mod browser {
    use std::cell::RefCell;
    use std::rc::Rc;
    use std::time::Duration;

    use lambdaria_shared::protocol::{ClientMsg, ServerMsg, encode};
    use leptos::prelude::*;
    use wasm_bindgen::JsCast;
    use wasm_bindgen::closure::Closure;
    use web_sys::{CloseEvent, MessageEvent, WebSocket};

    use super::{Action, ConnStatus, Lang, SERVER_URL, Session, ws_url};

    /// Keep-alive interval, so idle proxies don't drop the connection.
    const PING_EVERY: Duration = Duration::from_secs(20);

    /// Close code browsers report when a connection drops without a Close
    /// frame; also used when the socket cannot even be created.
    const CLOSE_ABNORMAL: u16 = 1006;

    /// Everything the socket callbacks share.
    struct Conn {
        /// The server address with the player's language, for every
        /// (re)connect.
        url: String,
        session: Session,
        /// Where every status change goes (the UI).
        set_status: WriteSignal<ConnStatus>,
        /// Where room messages go (the scene's world).
        on_room: Rc<dyn Fn(ServerMsg)>,
        socket: Option<Socket>,
        ping: Option<IntervalHandle>,
        nonce: u32,
    }

    /// An open socket and its message callback, which must live as long as
    /// the socket or the browser would call freed memory.
    struct Socket {
        ws: WebSocket,
        _on_message: Closure<dyn FnMut(MessageEvent)>,
    }

    // Book ch. 15 (Rc and RefCell): the socket callbacks, the ping timer and
    // the reconnect timer all need the same `Conn`. `Rc` gives them shared
    // ownership, and `RefCell` lets each one change it, with the borrow rules
    // checked at run time instead of compile time.
    type Shared = Rc<RefCell<Conn>>;

    /// A handle to send moves on the current connection, across reconnects.
    #[derive(Clone)]
    pub struct Link(Shared);

    impl Link {
        /// Sends a move. Returns whether it went out: `false` while
        /// disconnected, so the caller does not predict a move the server
        /// never sees.
        pub fn send(&self, msg: &ClientMsg) -> bool {
            // `try_borrow` instead of `borrow`: if this ever ran inside a
            // socket callback, it would skip the move instead of panicking.
            let Ok(conn) = self.0.try_borrow() else {
                return false;
            };
            match (conn.session.frame(msg), &conn.socket) {
                (Some(frame), Some(socket)) => socket.ws.send_with_str(&frame).is_ok(),
                _ => false,
            }
        }

        /// "Play here" after a takeover (ADR 039): connects again, once.
        pub fn play_here(&self) {
            // The borrow ends with the block, before the UI or the socket
            // runs any code.
            let (action, status, set_status) = {
                let Ok(mut conn) = self.0.try_borrow_mut() else {
                    return;
                };
                let action = conn.session.play_here();
                (action, conn.session.status().clone(), conn.set_status)
            };
            if let Action::Reconnect { .. } = action {
                set_status.set(status);
                open(Rc::clone(&self.0));
            }
        }
    }

    /// Opens the connection and keeps it alive, reporting every status
    /// change through `set_status` and every room message to `on_room`.
    /// The server puts the player in a plaza of `lang`. The returned
    /// [`Link`] sends moves.
    pub fn connect(
        lang: Lang,
        set_status: WriteSignal<ConnStatus>,
        on_room: impl Fn(ServerMsg) + 'static,
    ) -> Link {
        let conn = Rc::new(RefCell::new(Conn {
            url: ws_url(SERVER_URL, lang),
            session: Session::new(),
            set_status,
            on_room: Rc::new(on_room),
            socket: None,
            ping: None,
            nonce: 0,
        }));
        open(Rc::clone(&conn));
        Link(conn)
    }

    fn open(conn: Shared) {
        // The borrow ends with the statement, before any callback can run.
        let (ws, set_status) = {
            let conn = conn.borrow();
            (WebSocket::new(&conn.url), conn.set_status)
        };
        let Ok(ws) = ws else {
            closed(&conn, CLOSE_ABNORMAL, "");
            return;
        };

        // Book ch. 13 (closures): `move` gives each closure its own clone of
        // the `Rc`, so the closure can outlive this function.
        let on_message = {
            let conn = Rc::clone(&conn);
            Closure::<dyn FnMut(MessageEvent)>::new(move |event: MessageEvent| {
                let Some(text) = event.data().as_string() else {
                    return;
                };
                // The borrow ends with this block, before the signal update
                // runs any UI code.
                let (action, status, room, on_room) = {
                    let mut conn = conn.borrow_mut();
                    let action = conn.session.on_text(&text);
                    let room = conn.session.take_room_msgs();
                    let on_room = Rc::clone(&conn.on_room);
                    (action, conn.session.status().clone(), room, on_room)
                };
                set_status.set(status);
                for msg in room {
                    on_room(msg);
                }
                if action == Action::StartPinging {
                    start_pinging(&conn);
                }
            })
        };
        ws.set_onmessage(Some(on_message.as_ref().unchecked_ref()));

        // A socket closes once, so this callback is `FnOnce`, and
        // `once_into_js` frees it after that single call.
        let on_close = {
            let conn = Rc::clone(&conn);
            Closure::once_into_js(move |event: CloseEvent| {
                closed(&conn, event.code(), &event.reason());
            })
        };
        ws.set_onclose(Some(on_close.unchecked_ref()));

        conn.borrow_mut().socket = Some(Socket {
            ws,
            _on_message: on_message,
        });
    }

    fn closed(conn: &Shared, code: u16, reason: &str) {
        let (action, status, set_status) = {
            let mut conn = conn.borrow_mut();
            if let Some(ping) = conn.ping.take() {
                ping.clear();
            }
            conn.socket = None;
            let action = conn.session.on_close(code, reason);
            (action, conn.session.status().clone(), conn.set_status)
        };
        set_status.set(status);
        if let Action::Reconnect { after_ms } = action {
            let conn = Rc::clone(conn);
            set_timeout(move || open(conn), Duration::from_millis(after_ms.into()));
        }
    }

    fn start_pinging(conn: &Shared) {
        let pinger = Rc::clone(conn);
        let handle = set_interval_with_handle(
            move || {
                let mut conn = pinger.borrow_mut();
                conn.nonce = conn.nonce.wrapping_add(1);
                let ping = encode(&ClientMsg::Ping { nonce: conn.nonce });
                if let Some(socket) = &conn.socket {
                    // A failed send means the socket is closing; `onclose`
                    // handles that.
                    let _ = socket.ws.send_with_str(&ping);
                }
            },
            PING_EVERY,
        )
        .ok();
        let mut conn = conn.borrow_mut();
        if let Some(old) = conn.ping.take() {
            old.clear();
        }
        conn.ping = handle;
    }
}

#[cfg(test)]
mod tests {
    use lambdaria_shared::protocol::{ErrorCode, ServerMsg, encode};

    use super::*;

    #[test]
    fn ws_url_carries_the_language() {
        assert_eq!(
            ws_url("ws://127.0.0.1:8080/ws", Lang::En),
            "ws://127.0.0.1:8080/ws?lang=en"
        );
        assert_eq!(
            ws_url("wss://example.test/ws?x=1", Lang::Pt),
            "wss://example.test/ws?x=1&lang=pt"
        );
    }

    #[test]
    fn backoff_ms() {
        assert_eq!(super::backoff_ms(0), 1_000);
        assert_eq!(super::backoff_ms(1), 2_000);
        assert_eq!(super::backoff_ms(2), 4_000);
        assert_eq!(super::backoff_ms(3), 8_000);
        assert_eq!(super::backoff_ms(5), 30_000);
        assert_eq!(super::backoff_ms(20), 30_000);
        // Very large attempts must not overflow or panic.
        assert_eq!(super::backoff_ms(u32::MAX), 30_000);
    }

    fn hello() -> String {
        encode(&ServerMsg::Hello {
            protocol: 1,
            server_version: "0.1.0".to_string(),
        })
    }

    #[test]
    fn starts_connecting() {
        assert_eq!(Session::new().status(), &ConnStatus::Connecting);
    }

    #[test]
    fn hello_connects_and_starts_pinging() {
        let mut session = Session::new();
        assert_eq!(session.on_text(&hello()), Action::StartPinging);
        assert_eq!(session.status(), &ConnStatus::Connected { protocol: 1 });
    }

    #[test]
    fn close_retries_with_growing_backoff() {
        let mut session = Session::new();
        assert_eq!(
            session.on_close(1006, ""),
            Action::Reconnect { after_ms: 1_000 }
        );
        assert_eq!(session.status(), &ConnStatus::Disconnected);
        assert_eq!(
            session.on_close(1006, ""),
            Action::Reconnect { after_ms: 2_000 }
        );
        assert_eq!(
            session.on_close(1006, ""),
            Action::Reconnect { after_ms: 4_000 }
        );
    }

    /// The server refuses the upgrade with a 503 when it cannot tell whose
    /// session it is (ADR 023). A browser hides that status and reports a
    /// socket that never opened: 1006, no reason, no `Hello` before it.
    #[test]
    fn a_refused_upgrade_is_retried_slower_and_never_given_up() {
        let mut session = Session::new();
        let mut waits = Vec::new();
        for _ in 0..50 {
            let Action::Reconnect { after_ms } = session.on_close(1006, "") else {
                panic!("it gave up after {waits:?}");
            };
            waits.push(after_ms);
        }
        assert_eq!(waits[..6], [1_000, 2_000, 4_000, 8_000, 16_000, 30_000]);
        // Book ch. 13 (iterators): `all` checks the rest in one line.
        assert!(waits[6..].iter().all(|wait| *wait == 30_000));
    }

    #[test]
    fn hello_resets_backoff() {
        let mut session = Session::new();
        session.on_close(1006, "");
        session.on_close(1006, "");
        session.on_text(&hello());
        assert_eq!(
            session.on_close(1006, ""),
            Action::Reconnect { after_ms: 1_000 }
        );
    }

    #[test]
    fn protocol_mismatch_stops_reconnecting() {
        let mut session = Session::new();
        let mismatch = encode(&ServerMsg::Error {
            code: ErrorCode::ProtocolMismatch,
        });
        assert_eq!(session.on_text(&mismatch), Action::None);
        assert_eq!(session.status(), &ConnStatus::MustReload);
        assert_eq!(session.on_close(4001, "protocol mismatch"), Action::Stop);
        assert_eq!(session.status(), &ConnStatus::MustReload);
    }

    /// A server on a newer protocol: its very first frame, the Hello, has
    /// another version. The client must ask for a reload, not wait.
    #[test]
    fn frame_from_another_version_means_reload() {
        let mut session = Session::new();
        let newer = r#"{"v":99,"msg":{"type":"hello","protocol":99,"server_version":"9.0.0"}}"#;
        assert_eq!(session.on_text(newer), Action::None);
        assert_eq!(session.status(), &ConnStatus::MustReload);
        assert_eq!(session.on_close(1000, ""), Action::Stop);
    }

    /// The server could not get the account ready (board row 431): the
    /// error changes nothing, and its 1011 close reconnects as usual.
    #[test]
    fn server_error_then_1011_reconnects() {
        let mut session = Session::new();
        session.on_text(&hello());
        let error = encode(&ServerMsg::Error {
            code: ErrorCode::ServerError,
        });
        assert_eq!(session.on_text(&error), Action::None);
        assert_eq!(session.status(), &ConnStatus::Connected { protocol: 1 });
        assert_eq!(
            session.on_close(1011, "try again"),
            Action::Reconnect { after_ms: 1_000 }
        );
    }

    /// A moderator reset the name (M9 Task 15): the page comes back by itself
    /// under the new one.
    #[test]
    fn a_name_reset_reconnects() {
        let mut session = Session::new();
        session.on_text(&hello());
        assert_eq!(
            session.on_close(1013, "name reset"),
            Action::Reconnect { after_ms: 1_000 }
        );
    }

    /// The frame the server sends to old M0 tabs (protocol 1) must not
    /// disturb a current client.
    #[test]
    fn frame_for_an_older_client_is_ignored() {
        let mut session = Session::new();
        session.on_text(&hello());
        let old = r#"{"v":1,"msg":{"type":"error","code":"protocol_mismatch"}}"#;
        assert_eq!(session.on_text(old), Action::None);
        assert_eq!(session.status(), &ConnStatus::Connected { protocol: 1 });
    }

    /// An M4.5 client meets messages it has no variant for, such as the
    /// friendship ones (M5): it skips them and stays connected. The name here
    /// is made up, to be unknown to this client as those are to that one.
    #[test]
    fn a_message_of_a_newer_server_is_ignored() {
        let mut session = Session::new();
        session.on_text(&hello());
        let newer =
            format!(r#"{{"v":{PROTOCOL_VERSION},"msg":{{"type":"added_later","ids":[1]}}}}"#);
        assert_eq!(session.on_text(&newer), Action::None);
        assert_eq!(session.status(), &ConnStatus::Connected { protocol: 1 });
    }

    #[test]
    fn close_code_4001_alone_means_reload() {
        let mut session = Session::new();
        assert_eq!(session.on_close(4001, "protocol mismatch"), Action::Stop);
        assert_eq!(session.status(), &ConnStatus::MustReload);
    }

    /// Another tab of the account took over (ADR 039): the notice, and no
    /// reconnect by itself, however long the tab stays open.
    #[test]
    fn replaced_stops_and_shows_the_notice() {
        let mut session = Session::new();
        session.on_text(&hello());
        assert_eq!(
            session.on_close(CLOSE_NO_RECONNECT, CLOSE_REASON_REPLACED),
            Action::Stop
        );
        assert_eq!(session.status(), &ConnStatus::Replaced);
        assert_eq!(session.frame(&ClientMsg::UseDoor), None, "offline");
    }

    /// A ban closes for good (M9): no loop of reconnects, and not the
    /// "game was updated" text either, whatever close comes after it.
    #[test]
    fn ban_close_stops_reconnecting() {
        let mut session = Session::new();
        session.on_text(&hello());
        assert_eq!(
            session.on_close(CLOSE_NO_RECONNECT, CLOSE_REASON_BANNED),
            Action::Stop
        );
        assert_eq!(session.status(), &ConnStatus::Banned);
        for (code, reason) in [(1006, ""), (1011, "try again"), (CLOSE_NO_RECONNECT, "")] {
            assert_eq!(session.on_close(code, reason), Action::Stop, "{code}");
            assert_eq!(session.status(), &ConnStatus::Banned, "{code}");
        }
        assert_eq!(session.play_here(), Action::None, "nor by the button");
    }

    /// A close that comes after the takeover, whatever its code (here an
    /// abrupt 1006, with no close frame), keeps the tab offline: only
    /// "Play here" connects it again (board row 430).
    #[test]
    fn a_close_after_replaced_never_reconnects() {
        let mut session = Session::new();
        session.on_text(&hello());
        session.on_close(CLOSE_NO_RECONNECT, CLOSE_REASON_REPLACED);
        for (code, reason) in [(1006, ""), (1011, "try again"), (1000, "")] {
            assert_eq!(session.on_close(code, reason), Action::Stop, "{code}");
            assert_eq!(session.status(), &ConnStatus::Replaced, "{code}");
        }
        assert_eq!(session.play_here(), Action::Reconnect { after_ms: 0 });
    }

    /// After "Play here" the tab is an ordinary one again: a broken
    /// connection reconnects as usual.
    #[test]
    fn play_here_then_a_drop_reconnects() {
        let mut session = Session::new();
        session.on_close(CLOSE_NO_RECONNECT, CLOSE_REASON_REPLACED);
        session.play_here();
        assert_eq!(
            session.on_close(1006, ""),
            Action::Reconnect { after_ms: 1_000 }
        );
        assert_eq!(session.status(), &ConnStatus::Disconnected);
    }

    /// "Play here" connects again once, at once; a second click before the
    /// socket answers does nothing.
    #[test]
    fn play_here_reconnects_once() {
        let mut session = Session::new();
        session.on_text(&hello());
        session.on_close(CLOSE_NO_RECONNECT, CLOSE_REASON_REPLACED);
        assert_eq!(session.play_here(), Action::Reconnect { after_ms: 0 });
        assert_eq!(session.status(), &ConnStatus::Connecting);
        assert_eq!(session.play_here(), Action::None);
        // The new connection plays on as usual.
        assert_eq!(session.on_text(&hello()), Action::StartPinging);
        assert_eq!(session.status(), &ConnStatus::Connected { protocol: 1 });
    }

    /// "Play here" means nothing unless the tab was replaced.
    #[test]
    fn play_here_only_after_a_takeover() {
        let mut session = Session::new();
        session.on_text(&hello());
        assert_eq!(session.play_here(), Action::None);
        session.on_close(1006, "");
        assert_eq!(session.play_here(), Action::None);
        assert_eq!(session.status(), &ConnStatus::Disconnected);
    }

    /// Room messages wait in the session for the world, in order; other
    /// messages never reach it.
    #[test]
    fn room_messages_are_handed_to_the_world() {
        use lambdaria_shared::protocol::{PlayerId, TilePos};

        let mut session = Session::new();
        session.on_text(&hello());
        let left = ServerMsg::Left { id: PlayerId(3) };
        let walk = ServerMsg::Walk {
            id: PlayerId(4),
            path: vec![TilePos { x: 1, y: 2 }],
        };
        assert_eq!(session.on_text(&encode(&left)), Action::None);
        session.on_text(&encode(&ServerMsg::Pong { nonce: 1 }));
        assert_eq!(session.on_text(&encode(&walk)), Action::None);
        assert_eq!(session.take_room_msgs(), vec![left, walk]);
        assert!(session.take_room_msgs().is_empty(), "taken once");
        assert_eq!(session.status(), &ConnStatus::Connected { protocol: 1 });
    }

    /// The pong behind a report is handed on in its place among the others,
    /// as it tells which answers came before it.
    #[test]
    fn the_pong_behind_a_report_is_handed_on_in_order() {
        let mut session = Session::new();
        session.on_text(&hello());
        let pong = ServerMsg::Pong {
            nonce: FIRST_REPORT_PING,
        };
        let sent = [ServerMsg::Reported, pong, ServerMsg::Reported];
        for msg in &sent {
            assert_eq!(session.on_text(&encode(msg)), Action::None);
        }
        assert_eq!(session.take_room_msgs(), sent);
    }

    /// Seats and gestures (ADR 020) reach the world too, in order, so
    /// everyone in the room sees each other sit, stand and gesture.
    #[test]
    fn seat_and_gesture_messages_are_handed_to_the_world() {
        use lambdaria_shared::protocol::{Facing, Gesture, PlayerId, Seat, TilePos};

        let mut session = Session::new();
        session.on_text(&hello());
        let id = PlayerId(3);
        let seat = Seat {
            at: TilePos { x: 3, y: 1 },
            facing: Facing::Nw,
        };
        let gesture = Gesture::Wave;
        let msgs = vec![
            ServerMsg::Sat { id, seat },
            ServerMsg::Gesture { id, gesture },
            ServerMsg::Stood { id },
        ];
        for msg in &msgs {
            assert_eq!(session.on_text(&encode(msg)), Action::None);
        }
        assert_eq!(session.take_room_msgs(), msgs);
        assert_eq!(session.status(), &ConnStatus::Connected { protocol: 1 });
    }

    /// A player with another look (M5 Task 2): the character, an open card
    /// and the editor all hear of it.
    #[test]
    fn a_changed_look_is_handed_over() {
        use lambdaria_shared::protocol::{Look, PlayerId};

        let mut session = Session::new();
        session.on_text(&hello());
        let look = Look {
            hair: 2,
            hair_color: 4,
            skin: 1,
            shirt: 4,
            cap: false,
            glasses: true,
            beard: false,
        };
        let msg = ServerMsg::LookChanged {
            id: PlayerId(3),
            look,
        };
        assert_eq!(session.on_text(&encode(&msg)), Action::None);
        assert_eq!(session.take_room_msgs(), vec![msg]);
    }

    /// Chat messages (ADR 025), the hidden list and a report's answer
    /// (ADR 027) reach the chat panel and the report dialog, in order with
    /// the room messages.
    #[test]
    fn chat_messages_are_handed_over() {
        use lambdaria_shared::protocol::{
            ChatAccess, ChatRefusal, Gesture, MessageId, PlayerId, QuestionReportRefusal,
        };

        let mut session = Session::new();
        session.on_text(&hello());
        let id = PlayerId(3);
        let msgs = vec![
            ServerMsg::ChatAccess {
                access: ChatAccess::Open,
            },
            ServerMsg::Hidden { ids: vec![id] },
            ServerMsg::Said {
                id,
                msg: MessageId(1),
                text: "oi".to_string(),
                at: 9,
            },
            ServerMsg::Gesture {
                id,
                gesture: Gesture::Wave,
            },
            ServerMsg::ChatRefused {
                reason: ChatRefusal::Invalid,
            },
            ServerMsg::Typing { player: id },
            // The answer to a report (M2 Task 17).
            ServerMsg::Reported,
            // And to the report of a question (M9 Task 24).
            ServerMsg::QuestionReported,
            ServerMsg::QuestionReportRefused {
                reason: QuestionReportRefusal::NotAnswered,
            },
            // The lessons' progress and a chapter done (M3 Task 15).
            ServerMsg::Progress {
                progress: Default::default(),
            },
            ServerMsg::ChapterDone {
                master: lambdaria_shared::protocol::MasterId::new("rtt").unwrap(),
                chapter: 1,
                master_done: false,
                techniques: Vec::new(),
                receipt: None,
            },
        ];
        for msg in &msgs {
            assert_eq!(session.on_text(&encode(msg)), Action::None);
        }
        assert_eq!(session.take_room_msgs(), msgs);
    }

    /// The study session's frames reach the IDE, in order (M3 Task 17).
    #[test]
    fn study_messages_are_handed_over() {
        use lambdaria_shared::protocol::{QuestionId, SlotId};
        use lambdaria_shared::study::{QuestionView, StudyRefusal};

        let mut session = Session::new();
        session.on_text(&hello());
        let rtt = lambdaria_shared::protocol::MasterId::new("rtt").unwrap();
        let slot = SlotId::new("c1-trap-1").unwrap();
        let id = QuestionId::new("c1-q1").unwrap();
        let msgs = vec![
            ServerMsg::ChapterStarted {
                master: rtt,
                chapter: 1,
                slots: vec![slot.clone()],
                questions: 1,
            },
            ServerMsg::SlotResult {
                slot,
                right: false,
                text: None,
                line: None,
            },
            ServerMsg::QuestionAsked {
                id: id.clone(),
                n: 1,
                of: 1,
                view: QuestionView::Choice {
                    q: None,
                    options: vec!["a".to_string()],
                    snippet: None,
                    lang: None,
                },
            },
            ServerMsg::QuestionResult {
                id,
                right: true,
                why: "w".to_string(),
                filled: None,
                chapter: None,
            },
            ServerMsg::StudyRefused {
                reason: StudyRefusal::SlowDown,
            },
        ];
        for msg in &msgs {
            assert_eq!(session.on_text(&encode(msg)), Action::None);
        }
        assert_eq!(session.take_room_msgs(), msgs);
    }

    #[test]
    fn boss_frames_reach_the_battle() {
        use lambdaria_shared::battle::BattleState;
        use lambdaria_shared::protocol::{BossId, TechniqueId};
        use lambdaria_shared::study::{AttackFormat, BossPick, BossRefusal, BossView};

        let mut session = Session::new();
        let state = BattleState {
            hp: 75,
            coffees: 2,
            boss_life: 3,
            total: 3,
            phase: 1,
        };
        let tech = TechniqueId::new("t").unwrap();
        let msgs = vec![
            ServerMsg::BossStarted {
                boss: BossId::new("b").unwrap(),
                state,
                lines: None,
            },
            ServerMsg::BossTurn {
                view: BossView::Attack {
                    id: "a".to_string(),
                    format: AttackFormat::Log,
                    name: "n".to_string(),
                    title: "t".to_string(),
                    text: "x".to_string(),
                    options: vec![tech.clone()],
                    ticket: None,
                },
                n: 1,
                of: 1,
                phase: 1,
            },
            ServerMsg::BossResult {
                right: false,
                reveal: BossPick::Technique(tech),
                why: "w".to_string(),
                state,
            },
            ServerMsg::BossCoffee { healed: 25, state },
            ServerMsg::BossRefused {
                reason: BossRefusal::SlowDown,
                line: None,
            },
        ];
        for msg in &msgs {
            assert_eq!(session.on_text(&encode(msg)), Action::None);
        }
        assert_eq!(session.take_room_msgs(), msgs);
    }

    #[test]
    fn sail_frames_reach_the_dock() {
        use lambdaria_shared::content::{IslandRef, Track};
        use lambdaria_shared::protocol::SailRefusal;

        let mut session = Session::new();
        let msgs = vec![
            ServerMsg::SailRefused {
                reason: SailRefusal::NotAtDock,
            },
            ServerMsg::IslandOpened {
                island: IslandRef::new(Track::Java, "spring").unwrap(),
            },
        ];
        for msg in &msgs {
            assert_eq!(session.on_text(&encode(msg)), Action::None);
        }
        assert_eq!(session.take_room_msgs(), msgs);
    }

    /// Board row 1232: a message about a group that is not on the list of
    /// `on_text` would be dropped there without a word.
    #[test]
    fn every_group_message_reaches_the_groups() {
        use lambdaria_shared::battle::BattleState;
        use lambdaria_shared::content::BossId;
        use lambdaria_shared::protocol::{GroupId, GroupSign, PlayerId};
        use lambdaria_shared::study::{BossPick, GroupRefusal, Pick};

        let boss = BossId::new("jvm-golem").unwrap();
        let rafa = PlayerId(7);
        let state = BattleState {
            hp: 75,
            coffees: 2,
            boss_life: 14,
            total: 15,
            phase: 1,
        };
        let pick = BossPick::Answer(Pick::Option(1));
        let sign = GroupSign {
            group: GroupId(5),
            leader: rafa,
            boss: boss.clone(),
            players: 2,
            open: true,
        };
        let msgs = vec![
            ServerMsg::GroupSigns {
                signs: vec![sign.clone()],
            },
            ServerMsg::GroupSign { sign },
            ServerMsg::GroupSignGone { group: GroupId(5) },
            ServerMsg::GroupState {
                group: GroupId(5),
                boss,
                leader: rafa,
                you: rafa,
                members: Vec::new(),
                state: None,
            },
            ServerMsg::GroupHelped {
                turn: 3,
                by: rafa,
                removed: pick.clone(),
                can_help: false,
            },
            ServerMsg::GroupResult {
                turn: 3,
                by: rafa,
                pick: pick.clone(),
                right: true,
                reveal: pick,
                why: "Because.".to_string(),
                state,
            },
            ServerMsg::GroupPassed { turn: 3, by: rafa },
            ServerMsg::GroupCoffeeDrunk { by: rafa, state },
            ServerMsg::GroupWaiting {
                turn: 3,
                ready: vec![rafa],
            },
            ServerMsg::GroupOver {
                won: true,
                counted: true,
                state,
                receipt: None,
            },
            ServerMsg::GroupRefused {
                reason: GroupRefusal::NoGroup,
                line: None,
            },
        ];
        let mut session = Session::new();
        for msg in &msgs {
            assert_eq!(session.on_text(&encode(msg)), Action::None);
        }
        assert_eq!(session.take_room_msgs(), msgs);
        // The turn as the server writes it, not as a value built here: a
        // field it gains later changes nothing in this test.
        let turn = r#"{"v":2,"msg":{"type":"group_turn","turn":3,"target":7,"seconds":120,"view":{"kind":"question","id":"p2-1","view":{"kind":"choice","q":null,"options":["1","2"]}},"n":2,"of":8,"phase":1,"can_help":true}}"#;
        assert_eq!(session.on_text(turn), Action::None);
        let got = session.take_room_msgs();
        assert!(
            matches!(got.as_slice(), [ServerMsg::GroupTurn { turn: 3, .. }]),
            "{got:?}"
        );
    }

    #[test]
    fn door_refusals_reach_the_notice() {
        use lambdaria_shared::progress::Missing;
        use lambdaria_shared::world::Barred;

        let mut session = Session::new();
        let msg = ServerMsg::DoorRefused {
            reason: Barred::Locked(Missing::Masters(Vec::new())),
        };
        assert_eq!(session.on_text(&encode(&msg)), Action::None);
        assert_eq!(session.take_room_msgs(), vec![msg]);
    }

    #[test]
    fn moves_are_framed_only_when_connected() {
        use lambdaria_shared::protocol::{ClientMsg, TilePos, decode};

        let mut session = Session::new();
        let step = ClientMsg::Step {
            to: TilePos { x: 3, y: 4 },
            seq: 7,
        };
        assert_eq!(session.frame(&step), None, "still connecting");
        session.on_text(&hello());
        let frame = session.frame(&step).expect("connected");
        assert_eq!(decode::<ClientMsg>(&frame), Ok(step.clone()));
        let move_to = ClientMsg::MoveTo {
            to: TilePos { x: 9, y: 9 },
        };
        assert!(session.frame(&move_to).is_some());
        session.on_close(1006, "");
        assert_eq!(session.frame(&step), None, "offline");
    }

    #[test]
    fn other_messages_change_nothing() {
        let mut session = Session::new();
        session.on_text(&hello());
        assert_eq!(
            session.on_text(&encode(&ServerMsg::Pong { nonce: 3 })),
            Action::None
        );
        assert_eq!(session.on_text("garbage"), Action::None);
        assert_eq!(session.status(), &ConnStatus::Connected { protocol: 1 });
    }
}
