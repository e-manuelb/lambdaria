//! A stand-in for GitHub's OAuth endpoints, shared by the integration tests
//! of the GitHub login (M2 Task 7). It listens on 127.0.0.1, so no test
//! reaches the network.

// Each test binary uses a different part of this module.
#![allow(dead_code, reason = "not every test file uses every helper")]

pub mod build;
pub mod capture;
pub mod chat;
pub mod content;
pub mod duel;
pub mod github;
pub mod group;
pub mod locks;
pub mod moderation;
pub mod study;
pub mod temp;
pub mod world;

use std::collections::HashMap;
use std::net::SocketAddr;

use axum::http::{HeaderMap, StatusCode, header};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Form, Json, Router};
use lambdaria_server::auth::github::{AUTHORIZE_URL, GitHubSettings};
use sqlx::PgPool;
use sqlx::postgres::PgPoolOptions;
use tokio::net::TcpListener;

/// An obviously fake secret: the tests check it never reaches a log.
pub const FAKE_SECRET: &str = "fake-secret-for-tests-7f3a9c";
pub const CLIENT_ID: &str = "test-client-id";

/// Most connections the pool of a test's server opens at once.
const SERVER_POOL_SIZE: u32 = 5;

/// A pool for the server a test spawns, apart from the test's own pool.
///
/// `#[sqlx::test]` gives each test a pool that borrows its connection
/// slots from one pool shared by every test of the binary (20 slots), and
/// gives them back only when that pool is dropped. A spawned server holds
/// a clone until the test's runtime shuts down, which is after sqlx has
/// dropped the test database, and dropping it needs one more slot. With
/// enough tests finishing at once, every slot belonged to a finished test
/// waiting for one more: nothing moved until the 30 s acquire timeout,
/// and a test still running got `PoolTimedOut` (board row 379).
///
/// This pool opens its own connections to the same test database, outside
/// the shared slots, and closes each one when it is returned, so at the
/// end of a test the server keeps no idle connection that would stop sqlx
/// from dropping the database. The test's own pool is then dropped as
/// soon as the test returns, and its slots go back right away.
///
/// Call it before `tokio::spawn`, outside the server's task:
///
/// ```ignore
/// let pool = pool.as_ref().map(support::server_pool);
/// tokio::spawn(async move { axum::serve(listener, app_with(settings, pool)).await });
/// ```
// Book ch. 13 (closures): an `async move` block takes ownership of every
// variable it uses. Building the server's pool before the spawn and
// moving only that one in lets the caller's clone of the test pool be
// dropped when the spawning function returns, instead of living as long
// as the server (board row 379). The spawn helpers in `auth.rs`,
// `profile.rs`, `support/chat.rs` and `support/study.rs` point here.
pub fn server_pool(pool: &PgPool) -> PgPool {
    // Book ch. 16 (shared state): a `PgPool` is a handle around an `Arc`;
    // every clone shares the same connections, and the pool lives until
    // the last clone is dropped. That is why the server's clone kept the
    // test's pool alive.
    let options = pool.connect_options().as_ref().clone();
    PgPoolOptions::new()
        .max_connections(SERVER_POOL_SIZE)
        // `false`: close the connection instead of keeping it idle.
        .after_release(|_conn, _meta| Box::pin(async { Ok(false) }))
        .connect_lazy_with(options)
}

/// The GitHub id of the mock's Carol.
pub const CAROL_ID: i64 = 610_000_000_007;

/// The mock's users: code, access token, GitHub id, login. Alice's
/// second code returns her account under a renamed login. Carol's id is one
/// that no count or duration in a log line can be taken for.
pub const USERS: [(&str, &str, i64, &str); 4] = [
    ("code-alice", "tok-alice-5e1d", 101, "alice"),
    (
        "code-alice-renamed",
        "tok-alice-renamed",
        101,
        "alice-renamed",
    ),
    ("code-bob", "tok-bob-77c2", 102, "bob"),
    ("code-carol", "tok-carol-9b40", CAROL_ID, "carol"),
];

/// A stand-in for GitHub's token and user endpoints.
pub async fn spawn_mock_github() -> SocketAddr {
    async fn token(Form(form): Form<HashMap<String, String>>) -> Response {
        let field = |name: &str| form.get(name).map(String::as_str);
        if field("client_id") != Some(CLIENT_ID) || field("client_secret") != Some(FAKE_SECRET) {
            return Json(serde_json::json!({"error": "incorrect_client_credentials"}))
                .into_response();
        }
        if field("code") == Some("boom") {
            return StatusCode::INTERNAL_SERVER_ERROR.into_response();
        }
        match USERS.iter().find(|user| Some(user.0) == field("code")) {
            Some((_, token, _, _)) => Json(serde_json::json!({
                "access_token": token, "token_type": "bearer", "scope": ""
            }))
            .into_response(),
            // GitHub answers a bad code with 200 and an `error` field.
            None => Json(serde_json::json!({"error": "bad_verification_code"})).into_response(),
        }
    }
    async fn user(headers: HeaderMap) -> Response {
        let bearer = headers
            .get(header::AUTHORIZATION)
            .and_then(|value| value.to_str().ok())
            .and_then(|value| value.strip_prefix("Bearer "));
        match USERS.iter().find(|user| Some(user.1) == bearer) {
            Some((_, _, id, login)) => {
                Json(serde_json::json!({"id": id, "login": login, "email": null})).into_response()
            }
            None => StatusCode::UNAUTHORIZED.into_response(),
        }
    }
    let mock = Router::new()
        .route("/login/oauth/access_token", post(token))
        .route("/user", get(user));
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(listener, mock).await.unwrap() });
    addr
}

/// GitHub settings with the mock's URLs and the fake credentials.
pub fn github(mock: SocketAddr) -> GitHubSettings {
    GitHubSettings {
        client_id: CLIENT_ID.to_string(),
        client_secret: FAKE_SECRET.to_string(),
        authorize_url: AUTHORIZE_URL.to_string(),
        token_url: format!("http://{mock}/login/oauth/access_token"),
        user_url: format!("http://{mock}/user"),
    }
}
