//! The Lambdaria game server: HTTP routes and the WebSocket endpoint.
//!
//! The server is the judge: it decides every result and never trusts what
//! the client claims.

pub mod config;
pub mod db;
mod guest;
mod limit;
mod room;
mod rooms;
mod ws;

use std::sync::Arc;
use std::time::Duration;

use axum::Router;
use axum::routing::get;
use axum::{Json, response::IntoResponse};
use lambdaria_shared::crate_version;
use lambdaria_shared::protocol::PROTOCOL_VERSION;
use sqlx::PgPool;

use crate::rooms::Rooms;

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
    /// Door and seat requests count as movement too (ADR 020).
    pub moves_per_second: u32,
    /// Gestures a connection may send per second, on average, apart from
    /// moves: a wave or a dance lasts longer than a step, and goes to the
    /// whole room.
    pub gestures_per_second: u32,
    /// How long a connection may keep going over that limit before the
    /// server closes it.
    pub over_limit_close_after: Duration,
    /// A connection that sends nothing for this long is closed. The client
    /// pings every 20 s; browsers run the timers of a long-hidden tab only
    /// once a minute, so the limit leaves room for that.
    pub idle_timeout: Duration,
    /// How long one write to a client may take before the connection is
    /// given up.
    pub write_timeout: Duration,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            plaza_cap: 50,
            empty_plaza_ttl: Duration::from_secs(60),
            outbox: 64,
            moves_per_second: 10,
            gestures_per_second: 2,
            over_limit_close_after: Duration::from_secs(5),
            idle_timeout: Duration::from_secs(120),
            write_timeout: Duration::from_secs(10),
        }
    }
}

/// Builds the router with every route the server exposes, with the
/// production [`Settings`] and no database (guests only).
pub fn app() -> Router {
    app_with(Settings::default(), None)
}

/// Builds the router with the given settings and, if there is one, the
/// database pool. Without a pool the server runs guests only, as in M1.5.
pub fn app_with(settings: Settings, pool: Option<PgPool>) -> Router {
    if pool.is_none() {
        tracing::info!("no DATABASE_URL: accounts are off, guests only");
    }
    // Book ch. 16 (Arc): every connection needs the same plaza directory.
    // `Arc` lets them share it, and is safe to send between threads,
    // unlike `Rc`.
    let rooms = Arc::new(Rooms::new(settings));
    Router::new()
        // Book ch. 13 (closures): `move` gives the closure its own `pool`;
        // it clones it for each request (a `PgPool` clone is a cheap
        // handle to the same pool, not a new set of connections).
        .route("/health", get(move || health(pool.clone())))
        .route("/ws", get(ws::upgrade))
        .with_state(rooms)
}

/// `GET /health`: liveness check for the deploy, with the versions running
/// and whether the database answers (`"ok"`, `"off"` or `"error"`).
// Book ch. 17 (async): handlers are `async fn`s; axum awaits them for each
// request, and this one awaits the database in turn.
async fn health(pool: Option<PgPool>) -> impl IntoResponse {
    let db = db::status(pool.as_ref()).await;
    // Book ch. 10 (traits): `impl IntoResponse` means "some type that can
    // become an HTTP response", here a JSON body with status 200.
    Json(serde_json::json!({
        "status": "ok",
        "version": crate_version(),
        "protocol": PROTOCOL_VERSION,
        "db": db.as_str(),
    }))
}
