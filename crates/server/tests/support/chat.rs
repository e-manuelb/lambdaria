//! Helpers for the chat tests (M2 Task 9): accounts with a finished
//! profile, a server on a random port, and WebSocket players.

use std::net::SocketAddr;
use std::time::Duration;

use axum::http::header;
use futures_util::{SinkExt, StreamExt};
use lambdaria_server::auth::session::{self, COOKIE_NAME};
use lambdaria_server::{Notifier, Settings, app_and_notifier};
use lambdaria_shared::account::TERMS_VERSION;
use lambdaria_shared::protocol::{
    ChatAccess, ClientMsg, Lang, Look, PlayerId, ProgressView, RoomName, ServerMsg, TilePos,
    decode, encode,
};
use sqlx::PgPool;
use tokio::net::{TcpListener, TcpStream};
use tokio_tungstenite::tungstenite::client::IntoClientRequest;
use tokio_tungstenite::tungstenite::{self, Message};
use tokio_tungstenite::{MaybeTlsStream, WebSocketStream, connect_async};

pub const CLIENT_ORIGIN: &str = "https://staging.lambdaria.dev";

pub type Client = WebSocketStream<MaybeTlsStream<TcpStream>>;

/// Settings for a chat test: the client origin, and no waiting period
/// (neither the time nor the lesson half) unless a test sets one.
pub fn settings() -> Settings {
    Settings {
        client_origin: Some(CLIENT_ORIGIN.to_string()),
        new_account_chat_wait: Duration::ZERO,
        new_account_needs_lesson: false,
        ..Settings::default()
    }
}

/// An account with a finished profile (`name`, `lang`), done
/// `done_secs_ago` seconds ago, and the cookie of a new session.
/// Returns the account id and the cookie.
pub async fn account(pool: &PgPool, name: &str, lang: Lang, done_secs_ago: u64) -> (i64, String) {
    let look = Look {
        hair: 0,
        hair_color: 0,
        skin: 0,
        shirt: 0,
        cap: false,
        glasses: false,
        beard: false,
    };
    // A GitHub id per name, so each call is its own account. The account
    // and its identity are made as the login makes them. Twelve digits: the
    // log tests look for this id, and a shorter one can be part of a time
    // such as `elapsed_secs=0.000387004`.
    let user_id: i64 =
        620_000_000_000 + name.bytes().map(i64::from).sum::<i64>() * 1_000 + name.len() as i64;
    let (id,): (i64,) = sqlx::query_as(
        "WITH account AS (
             INSERT INTO accounts (display_name, lang, track, look,
                                   age_confirmed_at, terms_version, terms_accepted_at,
                                   profile_done_at)
             VALUES ($2, $3, 'rust', $4::jsonb, now(), $6, now(),
                     now() - make_interval(secs => $5))
             RETURNING id
         )
         INSERT INTO auth_identities (account_id, provider, provider_user_id, login)
         SELECT id, 'github', $1::bigint::text, $2 FROM account
         RETURNING account_id",
    )
    .bind(user_id)
    .bind(name)
    .bind(lang.tag())
    .bind(serde_json::to_string(&look).unwrap())
    .bind(done_secs_ago as f64)
    .bind(TERMS_VERSION)
    .fetch_one(pool)
    .await
    .unwrap();
    let token = session::create(pool, id, Duration::from_secs(3_600))
        .await
        .unwrap();
    (id, format!("{COOKIE_NAME}={}", token.to_hex()))
}

/// Starts the real server on a random port.
pub async fn spawn_server(settings: Settings, pool: Option<PgPool>) -> SocketAddr {
    spawn_server_and_notifier(settings, pool).await.0
}

/// [`spawn_server`], plus the way to tell a connection that its
/// sanctions changed, as a route would.
pub async fn spawn_server_and_notifier(
    settings: Settings,
    pool: Option<PgPool>,
) -> (SocketAddr, Notifier) {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    // Book ch. 13: see tests/support/mod.rs for why the pool is built before spawn.
    let pool = pool.as_ref().map(super::server_pool);
    let (app, notifier) = app_and_notifier(settings, pool, None);
    tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
    (addr, notifier)
}

/// Pauses Tokio's clock until the returned guard is dropped, at the end
/// of the test.
///
/// A `#[sqlx::test]` must not end with the clock paused: after the test,
/// sqlx drops its database through a pool that waits for a connection
/// with a timeout. With the clock paused, Tokio jumps straight to that
/// timeout while the connection is still opening, the drop gives up
/// ("pool timed out"), and the `_sqlx_test_*` database stays behind,
/// even though the test passed.
#[must_use = "the clock resumes when the guard is dropped"]
pub fn pause_clock() -> PausedClock {
    tokio::time::pause();
    PausedClock
}

/// See [`pause_clock`].
pub struct PausedClock;

// Book ch. 15 (Drop): runs when the test's locals go out of scope, before
// sqlx's cleanup. Not while panicking: a failed test keeps its database
// on purpose, and a second panic in `drop` would abort the run.
impl Drop for PausedClock {
    fn drop(&mut self) {
        if !std::thread::panicking() {
            tokio::time::resume();
        }
    }
}

/// The longest real time [`hold_the_clock`] waits without a sign of life.
/// It is only a hang guard, not a speed requirement: a starved test process
/// can stall for minutes, and a test that is really stuck still fails.
const HOLD_LIMIT: Duration = Duration::from_secs(300);

/// Keeps Tokio's paused clock from moving on its own while the test waits
/// for the network or the database, so only `tokio::time::advance` moves
/// it (as in `tests/it/plaza.rs`).
///
/// It gives up after [`HOLD_LIMIT`] of real time, so a stuck test fails
/// instead of hanging. The limit must be far above what a slow machine
/// needs: once it passes, Tokio jumps to the next timeout while the
/// database is still answering, and the server, told "pool timed out",
/// refuses the account's connection. A test whose own work can take longer
/// than that sends `()` on the returned sender after each step it
/// completes: the limit then counts from the last step, not from the start.
pub fn hold_the_clock() -> std::sync::mpsc::Sender<()> {
    let (release, held) = std::sync::mpsc::channel::<()>();
    tokio::task::spawn_blocking(move || {
        // Book ch. 16 (message passing): `recv_timeout` is `Ok` for a sign
        // of life, which starts the wait again. It is `Err` when the limit
        // passes with none, or when the sender is dropped.
        while held.recv_timeout(HOLD_LIMIT).is_ok() {}
    });
    release
}

/// One connected player, after the Hello, the Welcome, the chat access,
/// an account's progress and the hidden list.
pub struct Player {
    pub client: Client,
    pub id: PlayerId,
    pub pos: TilePos,
    pub room: RoomName,
    pub access: ChatAccess,
    /// The players in the room this one does not hear (ADR 027).
    pub hidden: Vec<PlayerId>,
    /// The progress snapshot; `None` for a guest (ADR 031).
    pub progress: Option<ProgressView>,
}

/// Opens the WebSocket with the cookie (a guest without one), asking for
/// `lang`, and reads nothing yet.
pub async fn connect(addr: SocketAddr, cookie: Option<&str>, lang: Lang) -> Client {
    try_connect(addr, cookie, lang).await.unwrap()
}

/// [`connect`], for a server that may refuse the upgrade.
pub async fn try_connect(
    addr: SocketAddr,
    cookie: Option<&str>,
    lang: Lang,
) -> Result<Client, tungstenite::Error> {
    let mut request = format!("ws://{addr}/ws?lang={}", lang.tag())
        .into_client_request()
        .unwrap();
    let headers = request.headers_mut();
    headers.insert(header::ORIGIN, CLIENT_ORIGIN.parse().unwrap());
    if let Some(cookie) = cookie {
        headers.insert(header::COOKIE, cookie.parse().unwrap());
    }
    let (client, _) = connect_async(request).await?;
    Ok(client)
}

/// Connects with the cookie (a guest without one), asking for `lang`.
pub async fn join(addr: SocketAddr, cookie: Option<&str>, lang: Lang) -> Player {
    let mut client = connect(addr, cookie, lang).await;
    let hello = next_msg(&mut client).await;
    assert!(matches!(hello, ServerMsg::Hello { .. }), "{hello:?}");
    let ServerMsg::Welcome { you, room, players } = next_msg(&mut client).await else {
        panic!("expected a Welcome");
    };
    let pos = players.iter().find(|p| p.id == you).unwrap().pos;
    let ServerMsg::ChatAccess { access } = next_msg(&mut client).await else {
        panic!("expected ChatAccess right after the Welcome");
    };
    let (progress, hidden) = progress_and_hidden(&mut client).await;
    Player {
        client,
        id: you,
        pos,
        room,
        access,
        hidden,
        progress,
    }
}

/// What follows the chat access after a `Welcome`: an account's progress
/// (none for a guest), then the hidden list.
pub async fn progress_and_hidden(client: &mut Client) -> (Option<ProgressView>, Vec<PlayerId>) {
    let mut progress = None;
    let mut msg = next_msg(client).await;
    if let ServerMsg::Progress { progress: view } = msg {
        progress = Some(view);
        msg = next_msg(client).await;
    }
    let ServerMsg::Hidden { ids } = msg else {
        panic!("expected Hidden after the chat access and the progress, got {msg:?}");
    };
    (progress, ids)
}

/// How long a test waits for a frame the server owes it, before it fails
/// instead of hanging. It is a safety net, not a speed requirement: a
/// passing test gets its frame as soon as it is sent, so the limit only
/// has to be well above what a loaded machine needs (board rows 829,
/// 831). No test may wait this long to show that a frame does *not*
/// come: send something that is answered and read up to the answer, as
/// [`assert_no_chat_pending`] does.
// Book ch. 3 (constants): a `const` names a value fixed at compile time,
// so every helper that waits for a frame shares one limit.
pub const FRAME_WAIT: Duration = Duration::from_secs(20);

/// The next message, leaving out the friend lists: an account gets them at a
/// time of their own (ADR 055), and only the friendship tests look at them.
/// Fails after [`FRAME_WAIT`] instead of hanging.
pub async fn next_msg(client: &mut Client) -> ServerMsg {
    loop {
        match next_frame(client).await {
            ServerMsg::Friends(_) | ServerMsg::FriendsHere { .. } => {}
            msg => return msg,
        }
    }
}

/// The next message of any kind.
pub async fn next_frame(client: &mut Client) -> ServerMsg {
    let frame = tokio::time::timeout(FRAME_WAIT, client.next())
        .await
        .expect("a frame within FRAME_WAIT");
    match frame {
        Some(Ok(Message::Text(text))) => decode(&text).unwrap(),
        other => panic!("expected a text frame, got {other:?}"),
    }
}

/// The next chat message (`Said`, `ChatAccess` or `ChatRefused`),
/// skipping presence and movement.
pub async fn next_chat(client: &mut Client) -> ServerMsg {
    loop {
        let msg = next_msg(client).await;
        if matches!(
            msg,
            ServerMsg::Said { .. } | ServerMsg::ChatAccess { .. } | ServerMsg::ChatRefused { .. }
        ) {
            return msg;
        }
    }
}

pub async fn send(player: &mut Player, msg: ClientMsg) {
    player
        .client
        .send(Message::text(encode(&msg)))
        .await
        .unwrap();
}

pub async fn say(player: &mut Player, text: &str) {
    send(
        player,
        ClientMsg::Say {
            text: text.to_string(),
        },
    )
    .await;
}

/// Says `text` and returns the `Said` (or refusal) the sender gets back.
pub async fn say_and_read(player: &mut Player, text: &str) -> ServerMsg {
    say(player, text).await;
    next_chat(&mut player.client).await
}

/// Water on the plaza, where no walk can end; off the study room's map.
const NOWHERE: TilePos = TilePos { x: 500, y: 500 };

/// Checks that the room has nothing waiting for this player: a refused
/// move goes through the same room and outbox as a `Said`, so its
/// `Corrected` must come first. Movement news about others is skipped;
/// a `Said` or a `Typing` fails the check.
pub async fn assert_no_chat_pending(player: &mut Player) {
    send(player, ClientMsg::MoveTo { to: NOWHERE }).await;
    loop {
        match next_msg(&mut player.client).await {
            ServerMsg::Corrected { .. } => return,
            msg @ (ServerMsg::Said { .. }
            | ServerMsg::ChatRefused { .. }
            | ServerMsg::Typing { .. }) => {
                panic!("unexpected chat: {msg:?}")
            }
            _ => {}
        }
    }
}

/// The next `Hidden` list, skipping everything else.
pub async fn next_hidden(client: &mut Client) -> Vec<PlayerId> {
    loop {
        if let ServerMsg::Hidden { ids } = next_msg(client).await {
            return ids;
        }
    }
}

/// Checks, as [`assert_no_chat_pending`] does, that nothing waits for
/// this player from `from`: no `Said`, no `Gesture`, no `Typing`. A
/// `Hidden` fails the check too, so a test reads every one it expects
/// first.
pub async fn assert_nothing_from(player: &mut Player, from: PlayerId) {
    send(player, ClientMsg::MoveTo { to: NOWHERE }).await;
    loop {
        match next_msg(&mut player.client).await {
            ServerMsg::Corrected { .. } => return,
            msg @ (ServerMsg::Said { id, .. }
            | ServerMsg::Gesture { id, .. }
            | ServerMsg::Typing { player: id })
                if id == from =>
            {
                panic!("unexpected frame from {from:?}: {msg:?}")
            }
            msg @ ServerMsg::Hidden { .. } => panic!("unexpected {msg:?}"),
            _ => {}
        }
    }
}

/// How many messages are stored.
pub async fn stored(pool: &PgPool) -> i64 {
    let (n,): (i64,) = sqlx::query_as("SELECT count(*) FROM messages")
        .fetch_one(pool)
        .await
        .unwrap();
    n
}

/// Sleeps for `time` of real time, which Tokio's paused clock does not
/// count.
// Book ch. 17 (async and Tokio): a blocking sleep runs on its own thread,
// so the runtime goes on serving the sockets meanwhile.
pub async fn real_pause(time: Duration) {
    tokio::task::spawn_blocking(move || std::thread::sleep(time))
        .await
        .unwrap();
}

/// Runs `work` and fails if it needs more than `limit` of Tokio's clock,
/// which must be paused and held (see [`hold_the_clock`]).
///
/// The clock is advanced by hand, 10 ms for every 200 ms of real time. A
/// timer in the server that delays the answer past `limit` fails the test,
/// while a busy machine has 20 times `limit` of real time to answer.
pub async fn within_virtual<T>(limit: Duration, work: impl Future<Output = T>) -> T {
    let start = tokio::time::Instant::now();
    // Book ch. 17 (pinning): `select!` polls the same future on every turn
    // of the loop, so it must stay in one place in memory.
    tokio::pin!(work);
    loop {
        tokio::select! {
            out = &mut work => return out,
            () = real_pause(Duration::from_millis(200)) => {
                assert!(start.elapsed() < limit, "no answer within {limit:?}");
                tokio::time::advance(Duration::from_millis(10)).await;
            }
        }
    }
}
