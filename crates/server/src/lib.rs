//! The Lambdaria game server: HTTP routes and the WebSocket endpoint.
//!
//! The server is the judge: it decides every result and never trusts what
//! the client claims.

pub mod auth;
mod boss;
pub mod build;
pub mod chat;
mod circle;
pub mod clock;
pub mod config;
pub mod content;
pub mod db;
mod direct;
mod direct_link;
mod duel;
mod export_places;
mod filter;
mod friend_link;
pub mod friends;
mod group;
mod guest;
mod help;
mod http_client;
mod invites;
mod limit;
pub mod moderation;
mod object;
mod presence;
mod privacy;
pub mod progress;
pub mod receipt;
pub mod restore;
pub mod retention;
mod room;
mod rooms;
mod safety;
mod study;
mod ws;

use std::sync::Arc;
use std::time::Duration;

use axum::Router;
use axum::extract::State;
use axum::middleware;
use axum::routing::get;
use axum::{Json, response::IntoResponse};
use lambdaria_shared::crate_version;
use lambdaria_shared::duel::{PAUSE_SECS, ROUND_SECS, STEP_SECS};
use lambdaria_shared::group::{RESULT_SECS, TURN_SECS};
use lambdaria_shared::map::MapSet;
use lambdaria_shared::protocol::PROTOCOL_VERSION;
use sqlx::PgPool;

use crate::auth::github::{GitHubProvider, GitHubSettings};
use crate::auth::oauth_state::PendingLogins;
use crate::build::BuildGitHub;
use crate::build::github::HttpGitHubReader;
use crate::clock::Clock;
use crate::config::{Allowlist, HoldKeys, Owners};
use lambdaria_shared::circle::{HELP_EVERY_SECS, HELP_LINE_EVERY_SECS};

use crate::content::ContentState;
use crate::content::store::Catalog;
pub use crate::duel::{DuelHandle, StartError};
use crate::export_places::ExportPlaces;
pub use crate::group::GroupsHandle;
use crate::limit::ChatBuckets;
use crate::receipt::KeyStore;
use crate::rooms::{Notice, Rooms};
use crate::safety::Watchers;

/// Limits and timings of the game server. [`Settings::default`] holds the
/// production values; tests shrink some of them so that a rule shows up
/// with a few guests and in a few milliseconds.
#[derive(Debug, Clone)]
pub struct Settings {
    /// Most guests in one plaza; the next one opens "Plaza 2" (spec 6.2).
    pub plaza_cap: usize,
    /// How long an empty plaza above number 1 is kept before it is dropped.
    pub empty_plaza_ttl: Duration,
    /// Messages waiting for one guest. A guest whose queue is full is too
    /// slow to keep up, and the room drops them instead of waiting.
    pub outbox: usize,
    /// Movement messages a connection may send per second, on average.
    /// Door and seat requests count as movement too (ADR 020), and so do
    /// sails (ADR 040).
    pub moves_per_second: u32,
    /// Gestures a connection may send per second, on average, apart from
    /// moves: a wave or a dance lasts longer than a step, and goes to the
    /// whole room.
    pub gestures_per_second: u32,
    /// Study messages (chapters, slots, questions) a connection may send
    /// per second, on average (ADR 030).
    pub study_per_second: u32,
    /// How many study messages a connection may send at once, above that
    /// average.
    pub study_burst: u32,
    /// The shortest time between two requests for help of one person in a
    /// lesson circle. Kept in memory; only the tests change it.
    pub help_every: Duration,
    /// The shortest time between two requests for help shown to one person
    /// (M7). Kept in memory; only the tests change it.
    pub help_line_every: Duration,
    /// The shortest time between two `StudyCounts` to one connection on the
    /// same island (M7). Only the tests change it.
    pub study_counts_every: Duration,
    /// How long a connection may keep going over any of these limits
    /// before the server closes it.
    pub over_limit_close_after: Duration,
    /// A connection that sends nothing for this long is closed. The client
    /// pings every 20 s; browsers run the timers of a long-hidden tab only
    /// once a minute, so the limit leaves room for that.
    pub idle_timeout: Duration,
    /// How long one write to a client may take before the connection is
    /// given up.
    pub write_timeout: Duration,
    /// The browser client's origin (`LAMBDARIA_CLIENT_ORIGIN`). Browser
    /// requests from any other origin are refused on `POST` routes and the
    /// WebSocket upgrade; `None` refuses every browser origin (ADR 023).
    pub client_origin: Option<String>,
    /// Who may sign in (`LAMBDARIA_LOGIN_ALLOWLIST`); nobody by default.
    pub login_allowlist: Allowlist,
    /// The owners in moderation (`LAMBDARIA_OWNERS`); nobody by default.
    /// The panel's routes read it (`moderation::role_of`).
    pub owners: Owners,
    /// The keys of held reports (`LAMBDARIA_HOLD_KEYS`); none by default, and
    /// then no report can be held (ADR 054).
    pub hold_keys: HoldKeys,
    /// How often the open connection of an account reads its sanctions
    /// again, in case the notice of a change was lost (ADR 047). Later on a
    /// slow database, where the checks take turns. Only the tests change it.
    pub sanctions_check: Duration,
    /// How long a session lasts.
    pub session_ttl: Duration,
    /// The GitHub OAuth app (`LAMBDARIA_GITHUB_CLIENT_ID` and
    /// `LAMBDARIA_GITHUB_CLIENT_SECRET`). `None`: login is unavailable.
    pub github: Option<GitHubSettings>,
    /// How long after its first-login profile a new account waits before
    /// it may chat (`LAMBDARIA_NEW_ACCOUNT_CHAT_WAIT_SECS`; spec 9: 24 h).
    pub new_account_chat_wait: Duration,
    /// Whether a new account must also finish a chapter before it may
    /// chat (`LAMBDARIA_NEW_ACCOUNT_NEEDS_LESSON`; spec 9: "1 completed
    /// lesson"). An account with a stored message counts as done.
    pub new_account_needs_lesson: bool,
    /// Chat messages one account may send in `chat_window`, from all its
    /// connections together.
    pub chat_messages: u32,
    /// The window of that limit: the bucket refills `chat_messages` tokens
    /// over it.
    pub chat_window: Duration,
    /// How long the messages of a player who left may still take to be stored
    /// and heard. By default as long as one waits for a lock (`db::limited`).
    /// Only the tests change it.
    pub last_lines: Duration,
    /// The length of one "day" of the spaced-review ladder
    /// (`LAMBDARIA_REVIEW_DAY_SECS`; 24 h). QA shortens it locally to see
    /// a master become due in minutes (ADR 031).
    pub review_day: Duration,
    /// How long a duel's round stays open for answers.
    pub duel_round: Duration,
    /// The pause between two rounds of a duel.
    pub duel_pause: Duration,
    /// The time for one ban or pick.
    pub duel_step: Duration,
    /// How long both players have to accept what the queue found.
    pub duel_accept: Duration,
    /// How often the rating difference the queue allows grows.
    pub duel_widen: Duration,
    /// How long two players are not offered to each other again.
    pub duel_rematch: Duration,
    /// How often the queue looks at its clocks.
    pub duel_queue_tick: Duration,
    /// How long a turn of a group fight stays open. Only the tests change it.
    pub group_turn: Duration,
    /// How long a group reads a result, at most. Only the tests change it.
    pub group_result: Duration,
    /// Where reviews read the time of day: the system clock, or a manual
    /// one in tests.
    pub clock: Clock,
    /// The maps the rooms are built on: the built-in set
    /// (`lambdaria_shared::map::maps`). Only the world tests change it, to
    /// a plaza with a dock (`tests/fixtures/plaza-dock.map`), until the
    /// real plaza gets its boat (M4 Task 10). Nothing outside the tests
    /// sets it.
    pub maps: &'static MapSet,
    /// GitHub's REST API, read by build mode without a token
    /// (`LAMBDARIA_GITHUB_API_URL`; `https://api.github.com`). The tests
    /// point it at a fake on 127.0.0.1.
    pub github_api_url: String,
    /// The shortest time between two look changes of one account
    /// (`POST /me/look`, ADR 060). Kept in memory, so a restart forgets it.
    pub look_change_wait: Duration,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            plaza_cap: 50,
            empty_plaza_ttl: Duration::from_secs(60),
            outbox: 64,
            moves_per_second: 10,
            gestures_per_second: 2,
            study_per_second: 5,
            study_burst: 10,
            help_every: Duration::from_secs(HELP_EVERY_SECS),
            help_line_every: Duration::from_secs(HELP_LINE_EVERY_SECS),
            study_counts_every: Duration::from_secs(10),
            over_limit_close_after: Duration::from_secs(5),
            idle_timeout: Duration::from_secs(120),
            write_timeout: Duration::from_secs(10),
            client_origin: None,
            login_allowlist: Allowlist::Nobody,
            owners: Owners::default(),
            hold_keys: HoldKeys::default(),
            sanctions_check: Duration::from_secs(30),
            session_ttl: auth::session::SESSION_TTL,
            github: None,
            new_account_chat_wait: config::DEFAULT_NEW_ACCOUNT_CHAT_WAIT,
            new_account_needs_lesson: true,
            chat_messages: 5,
            chat_window: Duration::from_secs(10),
            last_lines: Duration::from_secs(2),
            review_day: config::DEFAULT_REVIEW_DAY,
            duel_round: Duration::from_secs(ROUND_SECS),
            duel_pause: Duration::from_secs(PAUSE_SECS),
            duel_step: Duration::from_secs(STEP_SECS),
            duel_accept: duel::queue::ACCEPT,
            duel_widen: duel::queue::WIDEN,
            duel_rematch: duel::queue::REMATCH,
            duel_queue_tick: duel::queue::TICK,
            group_turn: Duration::from_secs(TURN_SECS.into()),
            group_result: Duration::from_secs(RESULT_SECS.into()),
            clock: Clock::System,
            maps: lambdaria_shared::map::maps(),
            github_api_url: config::DEFAULT_GITHUB_API_URL.to_string(),
            look_change_wait: Duration::from_secs(5),
        }
    }
}

/// Builds the router with every route the server exposes, with the
/// production [`Settings`] and no database (guests only).
pub fn app() -> Router {
    app_with(Settings::default(), None)
}

/// What every handler can reach: the plaza directory, the database pool
/// (if there is one), the settings and the login in progress.
// Book ch. 16 (Arc): cloning the state for each request only copies
// pointers; the directory and the settings are shared, not copied.
#[derive(Debug, Clone)]
pub(crate) struct AppState {
    pub rooms: Arc<Rooms>,
    pub pool: Option<PgPool>,
    pub settings: Arc<Settings>,
    /// The GitHub provider, built once so its connection pool is shared.
    pub github: Option<GitHubProvider>,
    /// OAuth states handed out and not used yet.
    pub pending_logins: Arc<PendingLogins>,
    /// The chat limit's buckets, one per account, shared by all of its
    /// connections.
    pub chat_buckets: Arc<ChatBuckets>,
    /// The look change limit, one token per account, shared by all of its
    /// sessions.
    pub look_buckets: Arc<ChatBuckets>,
    /// The live connections of each account, told when its mutes or
    /// blocks change (ADR 027).
    pub watchers: Arc<Watchers>,
    /// How often each account may ask to be friends (ADR 055), one for the
    /// whole server.
    pub friend_requests: Arc<friends::RequestLimit>,
    /// The active content version, if one was loaded at startup.
    pub catalog: Option<Arc<Catalog>>,
    /// The guests' receipts key, loaded on first use (ADR 031).
    pub keys: Arc<KeyStore>,
    /// Build mode's reader of GitHub's public API, behind the one rate
    /// guard every request shares (ADR 042).
    pub build_github: BuildGitHub,
    /// The places for the exports that run now (ADR 028).
    pub exports: ExportPlaces,
}

impl AppState {
    pub(crate) fn new(
        settings: Settings,
        pool: Option<PgPool>,
        catalog: Option<Arc<Catalog>>,
    ) -> AppState {
        AppState {
            rooms: Arc::new(Rooms::new(settings.clone())),
            chat_buckets: Arc::new(ChatBuckets::new(
                settings.chat_messages,
                settings.chat_window,
            )),
            look_buckets: Arc::new(ChatBuckets::new(1, settings.look_change_wait)),
            keys: Arc::new(KeyStore::new(pool.clone())),
            build_github: BuildGitHub::new(
                HttpGitHubReader::new(&settings.github_api_url),
                settings.clock.clone(),
            ),
            pool,
            github: settings.github.clone().map(GitHubProvider::new),
            settings: Arc::new(settings),
            pending_logins: Arc::default(),
            watchers: Arc::default(),
            friend_requests: Arc::default(),
            catalog,
            exports: ExportPlaces::new(),
        }
    }

    /// Whether players can sign in with GitHub here: it takes the OAuth
    /// app, a database for the accounts and a client origin to send the
    /// browser back to.
    pub(crate) fn login_available(&self) -> bool {
        self.github.is_some() && self.pool.is_some() && self.settings.client_origin.is_some()
    }
}

/// Builds the router with the given settings and, if there is one, the
/// database pool. Without a pool the server runs guests only, as in M1.5.
pub fn app_with(settings: Settings, pool: Option<PgPool>) -> Router {
    app_with_content(settings, pool, None)
}

/// [`app_with`], plus the content catalog loaded at startup
/// (`ContentStore::load_active`). Without one, lessons are off.
pub fn app_with_content(
    settings: Settings,
    pool: Option<PgPool>,
    catalog: Option<Arc<Catalog>>,
) -> Router {
    app_and_notifier(settings, pool, catalog).0
}

/// Tells a player's connection that its sanctions changed, when something
/// other than the server's own routes changed them: the panel's routes tell
/// it themselves, through the rooms in their state. The tests use it for
/// sanctions they store directly.
// Book ch. 5 (the newtype pattern): the rooms stay private to this crate;
// the wrapper shows the one thing a caller may do with them.
#[derive(Debug, Clone)]
pub struct Notifier(Arc<Rooms>);

impl Notifier {
    /// Call it once the change is committed. Returns whether the account had
    /// a connection to tell.
    pub fn sanctions_changed(&self, account: i64) -> bool {
        self.0.notify(account, Notice::Sanctions)
    }
}

/// [`app_with_content`], plus the [`Notifier`] of its connections.
pub fn app_and_notifier(
    settings: Settings,
    pool: Option<PgPool>,
    catalog: Option<Arc<Catalog>>,
) -> (Router, Notifier) {
    let state = state(settings, pool, catalog);
    let notifier = Notifier(Arc::clone(&state.rooms));
    (router(state), notifier)
}

/// [`app_with_content`], plus the [`DuelHandle`] of its duels: the server
/// ends them when it shuts down, and the tests start them.
pub fn app_and_duels(
    settings: Settings,
    pool: Option<PgPool>,
    catalog: Option<Arc<Catalog>>,
) -> (Router, DuelHandle) {
    let state = state(settings, pool, catalog);
    let duels = DuelHandle {
        rooms: Arc::clone(&state.rooms),
        pool: state.pool.clone(),
        catalog: state.catalog.clone(),
    };
    (router(state), duels)
}

/// [`app_and_duels`], plus the [`GroupsHandle`] of its boss groups, for the
/// tests to see that none is left behind and what a duel does to one.
pub fn app_and_groups(
    settings: Settings,
    pool: Option<PgPool>,
    catalog: Option<Arc<Catalog>>,
) -> (Router, DuelHandle, GroupsHandle) {
    let (router, duels) = app_and_duels(settings, pool, catalog);
    let groups = GroupsHandle {
        rooms: Arc::clone(&duels.rooms),
    };
    (router, duels, groups)
}

/// The shared state of one server, saying in the log what is turned off.
fn state(settings: Settings, pool: Option<PgPool>, catalog: Option<Arc<Catalog>>) -> AppState {
    if pool.is_none() {
        tracing::info!("no DATABASE_URL: accounts are off, guests only");
    }
    if settings.github.is_none() {
        tracing::info!("no GitHub OAuth app configured: login is unavailable");
    }
    if settings.client_origin.is_none() {
        tracing::info!(
            "no LAMBDARIA_CLIENT_ORIGIN: browser requests from any origin are refused on POST and /ws"
        );
    }
    // Book ch. 16 (Arc): every connection needs the same plaza directory.
    // `Arc` lets them share it, and is safe to send between threads,
    // unlike `Rc`.
    AppState::new(settings, pool, catalog)
}

/// Every route, over `state`.
fn router(state: AppState) -> Router {
    // CORS on the account and content routes; the WebSocket and `/health`
    // don't need it.
    let account_routes = auth::routes::router().layer(middleware::from_fn_with_state(
        state.clone(),
        auth::routes::cors,
    ));
    // The build routes are account routes too: the same cookie, Origin
    // check and CORS. The public profile reads only what the player chose
    // to show, so the same CORS does for it.
    let build_routes = build::routes::router().layer(middleware::from_fn_with_state(
        state.clone(),
        auth::routes::cors,
    ));
    // The panel's routes too: the same cookie, Origin check and CORS.
    let mod_routes = moderation::routes::router().layer(middleware::from_fn_with_state(
        state.clone(),
        auth::routes::cors,
    ));
    // The content routes get their own CORS: public, `GET` only and
    // without credentials, so the account routes' cookie rule stays theirs.
    let content_routes = content::routes::router().layer(middleware::from_fn_with_state(
        state.clone(),
        content::routes::cors,
    ));
    Router::new()
        .route("/health", get(health))
        .route("/ws", get(ws::upgrade))
        .merge(account_routes)
        .merge(build_routes)
        .merge(mod_routes)
        .merge(content_routes)
        // Runs before every route: refuses POSTs and WebSocket upgrades
        // from another site's page.
        .layer(middleware::from_fn_with_state(
            state.clone(),
            auth::routes::check_origin,
        ))
        // Outside the check above, so that its refusals under `/mod` are
        // marked too.
        .layer(middleware::from_fn(moderation::routes::no_store))
        .with_state(state)
}

/// `GET /health`: liveness check for the deploy, with the versions running,
/// whether the database answers (`"ok"`, `"off"` or `"error"`) and the
/// content loaded (`"ok"`, `"lessons-only"` or `"off"`, with its version).
// Book ch. 17 (async): handlers are `async fn`s; axum awaits them for each
// request, and this one awaits the database in turn.
async fn health(State(state): State<AppState>) -> impl IntoResponse {
    let db = db::status(state.pool.as_ref()).await;
    let content = state
        .catalog
        .as_ref()
        .map_or(ContentState::Off, |catalog| catalog.state());
    let content_version = state.catalog.as_ref().map(|catalog| catalog.version());
    // Book ch. 10 (traits): `impl IntoResponse` means "some type that can
    // become an HTTP response", here a JSON body with status 200.
    Json(serde_json::json!({
        "status": "ok",
        "version": crate_version(),
        "protocol": PROTOCOL_VERSION,
        "db": db.as_str(),
        "content": content.as_str(),
        "content_version": content_version,
    }))
}
