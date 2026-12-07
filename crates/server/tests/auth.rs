//! Sessions, the session cookie, the `Origin` check and joining the plaza
//! as an account (M2 Task 6, ADR 023).
//!
//! The `#[sqlx::test]` tests need a PostgreSQL through `DATABASE_URL`, as
//! in `tests/db.rs`; each gets a fresh database with the migrations applied.

use std::net::SocketAddr;
use std::time::Duration;

use axum::body::Body;
use axum::http::{Request, StatusCode, header};
use futures_util::StreamExt;
use lambdaria_server::auth::session::{self, COOKIE_NAME, Token};
use lambdaria_server::{Settings, app_with};
use lambdaria_shared::protocol::{Lang, Look, ServerMsg, decode};
use sha2::{Digest, Sha256};
use sqlx::PgPool;
use tokio::net::{TcpListener, TcpStream};
use tokio_tungstenite::tungstenite::Message;
use tokio_tungstenite::tungstenite::client::IntoClientRequest;
use tokio_tungstenite::{MaybeTlsStream, WebSocketStream, connect_async};
use tower::ServiceExt;

// Book ch. 11 (integration tests): `tests/support/mod.rs` is a module
// shared by several test files, not a test binary of its own.
mod support;

/// The client origin the tests configure, as staging does.
const CLIENT_ORIGIN: &str = "https://staging.lambdaria.dev";
const OTHER_ORIGIN: &str = "https://evil.example";

type Client = WebSocketStream<MaybeTlsStream<TcpStream>>;

/// Settings with the staging client origin.
fn settings() -> Settings {
    Settings {
        client_origin: Some(CLIENT_ORIGIN.to_string()),
        ..Settings::default()
    }
}

/// Inserts an account with its GitHub identity, as the login does, and
/// returns its id. `profile` fills the first-login profile (name,
/// language, look) as Task 8 does.
async fn insert_account(pool: &PgPool, user_id: i64, profile: Option<(&str, Lang)>) -> i64 {
    let look = Look {
        hair: 1,
        hair_color: 2,
        skin: 0,
        shirt: 3,
        cap: true,
        glasses: false,
        beard: false,
    };
    let (name, lang) = match profile {
        Some((name, lang)) => (Some(name), Some(lang.tag())),
        None => (None, None),
    };
    let done = profile.is_some();
    let (id,): (i64,) = sqlx::query_as(
        "WITH account AS (
             INSERT INTO accounts (display_name, lang, look, age_confirmed_at, profile_done_at)
             VALUES ($2, $3, $4::jsonb, now(), CASE WHEN $5 THEN now() END)
             RETURNING id
         )
         INSERT INTO auth_identities (account_id, provider, provider_user_id, login)
         SELECT id, 'github', $1::bigint::text, 'octo' FROM account
         RETURNING account_id",
    )
    .bind(user_id)
    .bind(name)
    .bind(lang)
    .bind(serde_json::to_string(&look).unwrap())
    .bind(done)
    .fetch_one(pool)
    .await
    .unwrap();
    id
}

async fn session_count(pool: &PgPool) -> i64 {
    let (n,): (i64,) = sqlx::query_as("SELECT count(*) FROM sessions")
        .fetch_one(pool)
        .await
        .unwrap();
    n
}

fn cookie(token: &Token) -> String {
    format!("{COOKIE_NAME}={}", token.to_hex())
}

/// Sends one request through the router, without a socket.
async fn call(
    settings: Settings,
    pool: Option<PgPool>,
    request: Request<Body>,
) -> axum::response::Response {
    app_with(settings, pool).oneshot(request).await.unwrap()
}

#[sqlx::test]
async fn session_token_is_stored_hashed(pool: PgPool) {
    let account = insert_account(&pool, 1, None).await;
    let token = session::create(&pool, account, Duration::from_secs(60))
        .await
        .unwrap();

    let rows: Vec<(Vec<u8>, i64)> = sqlx::query_as("SELECT token_hash, account_id FROM sessions")
        .fetch_all(&pool)
        .await
        .unwrap();
    assert_eq!(rows.len(), 1);
    let (stored, owner) = &rows[0];
    assert_eq!(*owner, account);
    // The database holds the SHA-256 of the token, never the token itself.
    let expected: [u8; 32] = Sha256::digest(token.as_bytes()).into();
    assert_eq!(stored.as_slice(), expected.as_slice());
    assert_ne!(stored.as_slice(), token.as_bytes().as_slice());
    // And the token is 32 bytes, so 64 hex characters in the cookie.
    assert_eq!(token.to_hex().len(), 64);
}

#[sqlx::test]
async fn expired_session_is_refused(pool: PgPool) {
    let account = insert_account(&pool, 1, Some(("Alice", Lang::En))).await;
    let token = session::create(&pool, account, Duration::from_secs(60))
        .await
        .unwrap();
    sqlx::query("UPDATE sessions SET expires_at = now() - interval '1 second'")
        .execute(&pool)
        .await
        .unwrap();

    let response = call(
        settings(),
        Some(pool.clone()),
        Request::get("/me")
            .header(header::COOKIE, cookie(&token))
            .body(Body::empty())
            .unwrap(),
    )
    .await;
    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
    // Refused and removed.
    assert_eq!(session_count(&pool).await, 0);
}

#[sqlx::test]
async fn logout_deletes_session_and_clears_cookie(pool: PgPool) {
    let account = insert_account(&pool, 1, Some(("Alice", Lang::En))).await;
    let token = session::create(&pool, account, Duration::from_secs(60))
        .await
        .unwrap();

    // Signed in: `/me` answers.
    let me = call(
        settings(),
        Some(pool.clone()),
        Request::get("/me")
            .header(header::COOKIE, cookie(&token))
            .body(Body::empty())
            .unwrap(),
    )
    .await;
    assert_eq!(me.status(), StatusCode::OK);

    let response = call(
        settings(),
        Some(pool.clone()),
        Request::post("/auth/logout")
            .header(header::ORIGIN, CLIENT_ORIGIN)
            .header(header::COOKIE, cookie(&token))
            .body(Body::empty())
            .unwrap(),
    )
    .await;
    assert_eq!(response.status(), StatusCode::NO_CONTENT);
    let set_cookie = response.headers()[header::SET_COOKIE].to_str().unwrap();
    assert!(
        set_cookie.starts_with(&format!("{COOKIE_NAME}=;")),
        "{set_cookie}"
    );
    assert!(set_cookie.contains("Max-Age=0"), "{set_cookie}");
    assert_eq!(session_count(&pool).await, 0);

    // The old token no longer works.
    let me = call(
        settings(),
        Some(pool.clone()),
        Request::get("/me")
            .header(header::COOKIE, cookie(&token))
            .body(Body::empty())
            .unwrap(),
    )
    .await;
    assert_eq!(me.status(), StatusCode::UNAUTHORIZED);
}

#[sqlx::test]
async fn me_is_401_without_cookie(pool: PgPool) {
    let response = call(
        settings(),
        Some(pool),
        Request::get("/me").body(Body::empty()).unwrap(),
    )
    .await;
    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);

    // Without a database there is no account at all: 401 too.
    let response = call(
        settings(),
        None,
        Request::get("/me").body(Body::empty()).unwrap(),
    )
    .await;
    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
}

#[test]
fn cookie_has_host_prefix_and_flags() {
    let token = Token::generate().unwrap();
    let header = session::set_cookie(&token, Duration::from_secs(30 * 24 * 60 * 60));
    let parts: Vec<&str> = header.split("; ").collect();
    assert_eq!(
        parts[0],
        format!("__Host-lambdaria_session={}", token.to_hex())
    );
    for flag in [
        "HttpOnly",
        "Secure",
        "SameSite=Lax",
        "Path=/",
        "Max-Age=2592000",
    ] {
        assert!(parts.contains(&flag), "{flag} missing in {header}");
    }
    // Host-only: a `__Host-` cookie must not carry a Domain.
    assert!(!header.to_ascii_lowercase().contains("domain"), "{header}");
    // Two tokens never repeat.
    assert_ne!(Token::generate().unwrap().to_hex(), token.to_hex());
}

#[tokio::test]
async fn post_from_other_origin_is_403() {
    let post = |origin: &str| {
        Request::post("/auth/logout")
            .header(header::ORIGIN, origin)
            .body(Body::empty())
            .unwrap()
    };
    let response = call(settings(), None, post(OTHER_ORIGIN)).await;
    assert_eq!(response.status(), StatusCode::FORBIDDEN);
    // The client's own origin is let through.
    let response = call(settings(), None, post(CLIENT_ORIGIN)).await;
    assert_eq!(response.status(), StatusCode::NO_CONTENT);
    // CORS: the client's origin may read the answer, with credentials.
    assert_eq!(
        response.headers()[header::ACCESS_CONTROL_ALLOW_ORIGIN],
        CLIENT_ORIGIN
    );
    assert_eq!(
        response.headers()[header::ACCESS_CONTROL_ALLOW_CREDENTIALS],
        "true"
    );
    // With no client origin configured, every browser origin is refused.
    let response = call(Settings::default(), None, post(CLIENT_ORIGIN)).await;
    assert_eq!(response.status(), StatusCode::FORBIDDEN);
}

/// Starts the real server with a database on a random port.
async fn spawn_server(pool: Option<PgPool>) -> SocketAddr {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    // Book ch. 13 (closures): an `async move` block takes ownership of
    // every variable it uses. Build the server's pool here and move only
    // that one in, so the caller's clone of the test pool is dropped when
    // this function returns instead of living as long as the server
    // (board row 379).
    let pool = pool.as_ref().map(support::server_pool);
    tokio::spawn(async move {
        axum::serve(listener, app_with(settings(), pool))
            .await
            .unwrap();
    });
    addr
}

/// Opens `/ws` with the given `Origin` and `Cookie` headers.
async fn connect(
    addr: SocketAddr,
    origin: &str,
    cookie: Option<String>,
) -> Result<Client, tokio_tungstenite::tungstenite::Error> {
    let mut request = format!("ws://{addr}/ws?lang=pt")
        .into_client_request()
        .unwrap();
    request
        .headers_mut()
        .insert(header::ORIGIN, origin.parse().unwrap());
    if let Some(cookie) = cookie {
        request
            .headers_mut()
            .insert(header::COOKIE, cookie.parse().unwrap());
    }
    connect_async(request).await.map(|(client, _)| client)
}

/// Reads the Hello and the Welcome, and returns the Welcome.
async fn welcome(client: &mut Client) -> ServerMsg {
    let mut msgs = Vec::new();
    for _ in 0..2 {
        let frame = tokio::time::timeout(Duration::from_secs(2), client.next())
            .await
            .expect("a frame within 2 s");
        match frame {
            Some(Ok(Message::Text(text))) => msgs.push(decode::<ServerMsg>(&text).unwrap()),
            other => panic!("expected a text frame, got {other:?}"),
        }
    }
    msgs.pop().unwrap()
}

/// The name of the player `you` in a Welcome, and the room's language.
fn me_in(welcome: &ServerMsg) -> (String, Look, Lang) {
    let ServerMsg::Welcome { you, room, players } = welcome else {
        panic!("expected a Welcome, got {welcome:?}");
    };
    let me = players.iter().find(|p| p.id == *you).unwrap();
    (me.name.clone(), me.look, room.lang)
}

#[tokio::test]
async fn ws_upgrade_from_other_origin_is_403() {
    let addr = spawn_server(None).await;
    match connect(addr, OTHER_ORIGIN, None).await {
        Err(tokio_tungstenite::tungstenite::Error::Http(response)) => {
            assert_eq!(response.status(), StatusCode::FORBIDDEN);
        }
        other => panic!("expected a 403, got {:?}", other.map(|_| "a connection")),
    }
}

#[sqlx::test]
async fn ws_with_session_joins_as_account(pool: PgPool) {
    let account = insert_account(&pool, 1, Some(("Alice", Lang::En))).await;
    let token = session::create(&pool, account, Duration::from_secs(60))
        .await
        .unwrap();
    let addr = spawn_server(Some(pool)).await;

    // The query asks for Portuguese; the account's language wins.
    let mut client = connect(addr, CLIENT_ORIGIN, Some(cookie(&token)))
        .await
        .unwrap();
    let (name, look, lang) = me_in(&welcome(&mut client).await);
    assert_eq!(name, "Alice");
    assert_eq!(lang, Lang::En);
    assert!(look.cap && look.hair == 1 && look.shirt == 3, "{look:?}");
}

#[sqlx::test]
async fn ws_without_session_joins_as_guest(pool: PgPool) {
    // An account without a finished profile joins as a guest too.
    let account = insert_account(&pool, 1, None).await;
    let token = session::create(&pool, account, Duration::from_secs(60))
        .await
        .unwrap();
    let addr = spawn_server(Some(pool)).await;

    for cookie in [
        None,
        Some(cookie(&token)),
        Some(format!("{COOKIE_NAME}=junk")),
    ] {
        let mut client = connect(addr, CLIENT_ORIGIN, cookie).await.unwrap();
        let (name, _, lang) = me_in(&welcome(&mut client).await);
        // A guest name: an animal and a number (ADR 012).
        let (_, number) = name.rsplit_once(' ').expect("a guest name");
        assert!(number.parse::<u32>().is_ok(), "{name}");
        assert_ne!(name, "Alice");
        assert_eq!(lang, Lang::Pt);
    }
}

/// The release build has no dev login: built without the `dev-login`
/// feature, `/auth/dev` does not exist. CI runs the tests without the
/// feature, as the Docker image is built.
#[cfg(not(feature = "dev-login"))]
#[tokio::test]
async fn dev_route_absent_without_feature() {
    let response = call(
        Settings {
            login_allowlist: lambdaria_server::config::Allowlist::Everyone,
            ..settings()
        },
        None,
        Request::get("/auth/dev?login=alice")
            .body(Body::empty())
            .unwrap(),
    )
    .await;
    assert_eq!(response.status(), StatusCode::NOT_FOUND);
}

/// With the `dev-login` feature (local QA builds only), `/auth/dev` signs a
/// fake user in, if the allowlist lets them.
#[cfg(feature = "dev-login")]
#[sqlx::test]
async fn dev_login_signs_in_allowed_users_only(pool: PgPool) {
    use lambdaria_server::config::Allowlist;

    let dev = |login: &str| {
        Request::get(format!("/auth/dev?login={login}"))
            .body(Body::empty())
            .unwrap()
    };
    // Unset allowlist: nobody signs in.
    let response = call(settings(), Some(pool.clone()), dev("alice")).await;
    assert_eq!(response.status(), StatusCode::FORBIDDEN);
    assert_eq!(session_count(&pool).await, 0);

    let everyone = Settings {
        login_allowlist: Allowlist::Everyone,
        ..settings()
    };
    let response = call(everyone.clone(), Some(pool.clone()), dev("alice")).await;
    assert_eq!(response.status(), StatusCode::SEE_OTHER);
    let set_cookie = response.headers()[header::SET_COOKIE].to_str().unwrap();
    assert!(set_cookie.starts_with(COOKIE_NAME), "{set_cookie}");
    let cookie = set_cookie.split(';').next().unwrap().to_string();

    let me = call(
        everyone,
        Some(pool.clone()),
        Request::get("/me")
            .header(header::COOKIE, cookie)
            .body(Body::empty())
            .unwrap(),
    )
    .await;
    assert_eq!(me.status(), StatusCode::OK);
    let body = axum::body::to_bytes(me.into_body(), 4096).await.unwrap();
    let json: serde_json::Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(json["login"], "alice");
    assert_eq!(json["needs_profile"], true);

    // The fake user gets a GitHub identity under its synthetic negative id
    // (Task 8b, ADR 026), like a real GitHub user.
    let (provider, provider_user_id): (String, String) =
        sqlx::query_as("SELECT provider, provider_user_id FROM auth_identities")
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(provider, "github");
    assert!(provider_user_id.starts_with('-'), "{provider_user_id}");
}

// ---------------------------------------------------------------------------
// The GitHub login (M2 Task 7). GitHub's two endpoints are a mock server on
// 127.0.0.1, so these tests never reach the network.
// ---------------------------------------------------------------------------

mod github_login {
    use std::collections::HashMap;

    use axum::Router;
    use axum::response::Response;
    use lambdaria_server::auth::github::AUTHORIZE_URL;
    use lambdaria_server::config::Allowlist;

    use super::support::{self, CLIENT_ID, FAKE_SECRET, spawn_mock_github};
    use super::*;

    const OAUTH_COOKIE: &str = "__Host-lambdaria_oauth";

    /// Settings with the OAuth app pointed at the mock and only Alice
    /// (101) on the allowlist.
    fn github_settings(mock: SocketAddr) -> Settings {
        Settings {
            login_allowlist: Allowlist::Ids([101].into()),
            github: Some(support::github(mock)),
            ..settings()
        }
    }

    /// One router per test: `start` and `callback` must share its pending
    /// states, so each request goes to a clone of the same router.
    async fn send(app: &Router, request: Request<Body>) -> Response {
        app.clone().oneshot(request).await.unwrap()
    }

    fn get_req(uri: &str, cookie: Option<&str>) -> Request<Body> {
        let mut request = Request::get(uri);
        if let Some(cookie) = cookie {
            request = request.header(header::COOKIE, cookie);
        }
        request.body(Body::empty()).unwrap()
    }

    fn location(response: &Response) -> String {
        response.headers()[header::LOCATION]
            .to_str()
            .unwrap()
            .to_string()
    }

    /// Every `Set-Cookie` of a response.
    fn set_cookies(response: &Response) -> Vec<String> {
        response
            .headers()
            .get_all(header::SET_COOKIE)
            .iter()
            .map(|value| value.to_str().unwrap().to_string())
            .collect()
    }

    /// The `name=value` part of the `Set-Cookie` named `name`, if any.
    fn cookie_pair(response: &Response, name: &str) -> Option<String> {
        set_cookies(response)
            .into_iter()
            .find(|cookie| cookie.starts_with(&format!("{name}=")))
            .map(|cookie| cookie.split(';').next().unwrap().to_string())
    }

    /// Starts a login; returns the state from GitHub's URL and the state
    /// cookie as the browser would send it back.
    async fn start(app: &Router) -> (String, String) {
        let response = send(app, get_req("/auth/github/start?age=1&lang=en", None)).await;
        assert_eq!(response.status(), StatusCode::SEE_OTHER);
        let location = location(&response);
        let state = location
            .split(['?', '&'])
            .find_map(|part| part.strip_prefix("state="))
            .unwrap()
            .to_string();
        (state, cookie_pair(&response, OAUTH_COOKIE).unwrap())
    }

    async fn callback(app: &Router, code: &str, state: &str, cookie: Option<&str>) -> Response {
        let uri = format!("/auth/github/callback?code={code}&state={state}");
        send(app, get_req(&uri, cookie)).await
    }

    /// A full login with `code`; returns the callback's response.
    async fn login(app: &Router, code: &str) -> Response {
        let (state, cookie) = start(app).await;
        callback(app, code, &state, Some(&cookie)).await
    }

    fn refused_with(response: &Response, reason: &str) {
        assert_eq!(response.status(), StatusCode::SEE_OTHER);
        assert_eq!(
            location(response),
            format!("{CLIENT_ORIGIN}/?login={reason}")
        );
        assert!(cookie_pair(response, COOKIE_NAME).is_none());
        // The state cookie is deleted whatever happened.
        assert!(
            set_cookies(response)
                .iter()
                .any(|c| c.starts_with(&format!("{OAUTH_COOKIE}=;")) && c.contains("Max-Age=0")),
            "{:?}",
            set_cookies(response)
        );
    }

    /// `(provider user id, login)` of every account, read through its
    /// identity (ADR 026), by account id.
    async fn accounts(pool: &PgPool) -> Vec<(i64, String)> {
        sqlx::query_as(
            "SELECT i.provider_user_id::bigint, i.login
             FROM accounts a JOIN auth_identities i ON i.account_id = a.id
             ORDER BY a.id",
        )
        .fetch_all(pool)
        .await
        .unwrap()
    }

    /// The deprecated `github_id` and `github_login` of every account, by
    /// id. NULL since Task 4 for the accounts the server creates.
    async fn github_columns(pool: &PgPool) -> Vec<(Option<i64>, Option<String>)> {
        sqlx::query_as("SELECT github_id, github_login FROM accounts ORDER BY id")
            .fetch_all(pool)
            .await
            .unwrap()
    }

    async fn json(response: Response) -> serde_json::Value {
        let body = axum::body::to_bytes(response.into_body(), 4096)
            .await
            .unwrap();
        serde_json::from_slice(&body).unwrap()
    }

    #[sqlx::test]
    async fn start_without_age_is_refused(pool: PgPool) {
        let app = app_with(github_settings(spawn_mock_github().await), Some(pool));
        for uri in [
            "/auth/github/start",
            "/auth/github/start?lang=pt",
            "/auth/github/start?age=0&lang=pt",
            "/auth/github/start?age=yes",
        ] {
            let response = send(&app, get_req(uri, None)).await;
            assert_eq!(response.status(), StatusCode::BAD_REQUEST, "{uri}");
            assert!(set_cookies(&response).is_empty(), "{uri}");
        }
    }

    #[sqlx::test]
    async fn start_without_config_is_503(pool: PgPool) {
        // No OAuth app (client id or secret missing).
        let app = app_with(settings(), Some(pool.clone()));
        let response = send(&app, get_req("/auth/github/start?age=1", None)).await;
        assert_eq!(response.status(), StatusCode::SERVICE_UNAVAILABLE);
        let me = send(&app, get_req("/me", None)).await;
        assert_eq!(me.status(), StatusCode::UNAUTHORIZED);
        assert_eq!(json(me).await["login_available"], false);

        // An OAuth app but no database: no accounts, so no login either.
        let app = app_with(github_settings(spawn_mock_github().await), None);
        let response = send(&app, get_req("/auth/github/start?age=1", None)).await;
        assert_eq!(response.status(), StatusCode::SERVICE_UNAVAILABLE);
        assert_eq!(
            json(send(&app, get_req("/me", None)).await).await["login_available"],
            false
        );
    }

    #[sqlx::test]
    async fn start_sets_state_cookie_and_redirects_without_scopes(pool: PgPool) {
        let app = app_with(github_settings(spawn_mock_github().await), Some(pool));
        let response = send(&app, get_req("/auth/github/start?age=1&lang=en", None)).await;
        assert_eq!(response.status(), StatusCode::SEE_OTHER);

        let location = location(&response);
        let (base, query) = location.split_once('?').unwrap();
        assert_eq!(base, AUTHORIZE_URL);
        let params: HashMap<&str, &str> = query
            .split('&')
            .map(|pair| pair.split_once('=').unwrap())
            .collect();
        assert_eq!(params["client_id"], CLIENT_ID);
        let state = params["state"];
        assert_eq!(state.len(), 64);
        // No scopes: public profile only, no e-mail.
        assert!(!location.contains("scope"), "{location}");
        assert!(!location.contains(FAKE_SECRET));

        let cookies = set_cookies(&response);
        assert_eq!(cookies.len(), 1);
        let parts: Vec<&str> = cookies[0].split("; ").collect();
        assert_eq!(parts[0], format!("{OAUTH_COOKIE}={state}.1.en"));
        for flag in [
            "HttpOnly",
            "Secure",
            "SameSite=Lax",
            "Path=/",
            "Max-Age=600",
        ] {
            assert!(parts.contains(&flag), "{flag} missing in {}", cookies[0]);
        }
        assert!(!cookies[0].to_ascii_lowercase().contains("domain"));

        // Two starts never share a state.
        let (other, _) = start(&app).await;
        assert_ne!(other, state);
        // And the client is told login is on.
        let me = send(&app, get_req("/me", None)).await;
        assert_eq!(json(me).await["login_available"], true);
    }

    #[sqlx::test]
    async fn callback_with_wrong_state_is_refused(pool: PgPool) {
        let app = app_with(
            github_settings(spawn_mock_github().await),
            Some(pool.clone()),
        );
        let (state, cookie) = start(&app).await;
        let wrong = "0".repeat(64);

        // Another state than the cookie's.
        refused_with(
            &callback(&app, "code-alice", &wrong, Some(&cookie)).await,
            "failed",
        );
        // No state at all.
        let response = send(
            &app,
            get_req("/auth/github/callback?code=code-alice", Some(&cookie)),
        )
        .await;
        refused_with(&response, "failed");
        // The right state, but not from this browser (no cookie): a forged
        // login link.
        refused_with(&callback(&app, "code-alice", &state, None).await, "failed");
        // A cookie with a state the server never handed out.
        let forged = format!("{OAUTH_COOKIE}={wrong}.1.en");
        refused_with(
            &callback(&app, "code-alice", &wrong, Some(&forged)).await,
            "failed",
        );

        assert!(accounts(&pool).await.is_empty());
        assert_eq!(session_count(&pool).await, 0);
    }

    #[sqlx::test]
    async fn callback_state_is_single_use(pool: PgPool) {
        let app = app_with(
            github_settings(spawn_mock_github().await),
            Some(pool.clone()),
        );
        let (state, cookie) = start(&app).await;
        let first = callback(&app, "code-alice", &state, Some(&cookie)).await;
        assert_eq!(location(&first), format!("{CLIENT_ORIGIN}/"));

        // Replaying the same callback, cookie included, is refused.
        let replay = callback(&app, "code-alice", &state, Some(&cookie)).await;
        refused_with(&replay, "failed");
        assert_eq!(session_count(&pool).await, 1);

        // A failed callback uses the state up too.
        let (state, cookie) = start(&app).await;
        refused_with(
            &callback(&app, "bad", &state, Some(&cookie)).await,
            "failed",
        );
        refused_with(
            &callback(&app, "code-alice", &state, Some(&cookie)).await,
            "failed",
        );
        assert_eq!(session_count(&pool).await, 1);
    }

    #[sqlx::test]
    async fn callback_creates_account_and_session(pool: PgPool) {
        let app = app_with(
            github_settings(spawn_mock_github().await),
            Some(pool.clone()),
        );
        let response = login(&app, "code-alice").await;
        assert_eq!(response.status(), StatusCode::SEE_OTHER);
        assert_eq!(location(&response), format!("{CLIENT_ORIGIN}/"));
        let session = cookie_pair(&response, COOKIE_NAME).expect("a session cookie");

        assert_eq!(accounts(&pool).await, vec![(101, "alice".to_string())]);
        let (age_confirmed, lang): (bool, Option<String>) = sqlx::query_as(
            "SELECT a.age_confirmed_at IS NOT NULL, a.lang
             FROM accounts a JOIN auth_identities i ON i.account_id = a.id
             WHERE i.provider = 'github' AND i.provider_user_id = '101'",
        )
        .fetch_one(&pool)
        .await
        .unwrap();
        assert!(age_confirmed);
        assert_eq!(lang.as_deref(), Some("en"));
        assert_eq!(session_count(&pool).await, 1);

        let me = send(&app, get_req("/me", Some(&session))).await;
        assert_eq!(me.status(), StatusCode::OK);
        let me = json(me).await;
        assert_eq!(me["login"], "alice");
        assert_eq!(me["needs_profile"], true);
        assert_eq!(me["login_available"], true);
    }

    #[sqlx::test]
    async fn second_login_reuses_account_and_updates_login(pool: PgPool) {
        let app = app_with(
            github_settings(spawn_mock_github().await),
            Some(pool.clone()),
        );
        assert!(cookie_pair(&login(&app, "code-alice").await, COOKIE_NAME).is_some());
        // Same GitHub id, renamed login.
        assert!(cookie_pair(&login(&app, "code-alice-renamed").await, COOKIE_NAME).is_some());

        assert_eq!(
            accounts(&pool).await,
            vec![(101, "alice-renamed".to_string())]
        );
        assert_eq!(session_count(&pool).await, 2);
    }

    /// `(account id, provider, provider_user_id, login)` of every identity.
    async fn identities(pool: &PgPool) -> Vec<(i64, String, String, String)> {
        sqlx::query_as(
            "SELECT account_id, provider, provider_user_id, login
             FROM auth_identities ORDER BY id",
        )
        .fetch_all(pool)
        .await
        .unwrap()
    }

    async fn account_ids(pool: &PgPool) -> Vec<i64> {
        let rows: Vec<(i64,)> = sqlx::query_as("SELECT id FROM accounts ORDER BY id")
            .fetch_all(pool)
            .await
            .unwrap();
        rows.into_iter().map(|(id,)| id).collect()
    }

    // M2 Task 8b (ADR 026): the login goes through `auth_identities`.
    #[sqlx::test]
    async fn first_login_creates_account_and_github_identity(pool: PgPool) {
        let app = app_with(
            github_settings(spawn_mock_github().await),
            Some(pool.clone()),
        );
        assert!(cookie_pair(&login(&app, "code-alice").await, COOKIE_NAME).is_some());

        let ids = account_ids(&pool).await;
        assert_eq!(ids.len(), 1);
        assert_eq!(
            identities(&pool).await,
            vec![(ids[0], "github".into(), "101".into(), "alice".into())]
        );
    }

    #[sqlx::test]
    async fn renamed_login_updates_identity_and_keeps_account(pool: PgPool) {
        let app = app_with(
            github_settings(spawn_mock_github().await),
            Some(pool.clone()),
        );
        login(&app, "code-alice").await;
        let before = account_ids(&pool).await;
        let session = cookie_pair(&login(&app, "code-alice-renamed").await, COOKIE_NAME).unwrap();

        assert_eq!(account_ids(&pool).await, before);
        assert_eq!(
            identities(&pool).await,
            vec![(
                before[0],
                "github".into(),
                "101".into(),
                "alice-renamed".into()
            )]
        );
        assert_eq!(
            accounts(&pool).await,
            vec![(101, "alice-renamed".to_string())]
        );
        // `/me` reads the login from the identity.
        let me = json(send(&app, get_req("/me", Some(&session))).await).await;
        assert_eq!(me["login"], "alice-renamed");
        assert_eq!(me["id"], before[0]);
    }

    #[sqlx::test]
    async fn me_reads_the_login_from_the_identity(pool: PgPool) {
        let app = app_with(
            github_settings(spawn_mock_github().await),
            Some(pool.clone()),
        );
        let session = cookie_pair(&login(&app, "code-alice").await, COOKIE_NAME).unwrap();
        // Only the identity changes: `/me` follows it, not the old column.
        sqlx::query("UPDATE auth_identities SET login = 'from-identity'")
            .execute(&pool)
            .await
            .unwrap();
        let me = json(send(&app, get_req("/me", Some(&session))).await).await;
        assert_eq!(me["login"], "from-identity");
    }

    // -----------------------------------------------------------------
    // M3 Task 4 (ADR 026): the server stops using `accounts.github_id`
    // and `accounts.github_login`; migration 0009 lets them be NULL.
    // Book ch. 11 (tests that pin a migration's behavior): these tests
    // fix what 0009 and the new login code promise, so a later change
    // (Task 22 drops the columns) cannot break a rolling deploy silently.
    // -----------------------------------------------------------------

    /// Inserts an identity for `account`.
    async fn insert_identity(pool: &PgPool, account: i64, provider_user_id: &str, login: &str) {
        sqlx::query(
            "INSERT INTO auth_identities (account_id, provider, provider_user_id, login)
             VALUES ($1, 'github', $2, $3)",
        )
        .bind(account)
        .bind(provider_user_id)
        .bind(login)
        .execute(pool)
        .await
        .unwrap();
    }

    #[sqlx::test]
    async fn new_account_has_no_github_columns(pool: PgPool) {
        let app = app_with(
            github_settings(spawn_mock_github().await),
            Some(pool.clone()),
        );
        let session = cookie_pair(&login(&app, "code-alice").await, COOKIE_NAME).unwrap();

        assert_eq!(github_columns(&pool).await, vec![(None, None)]);
        let ids = account_ids(&pool).await;
        assert_eq!(
            identities(&pool).await,
            vec![(ids[0], "github".into(), "101".into(), "alice".into())]
        );
        // A second login (renamed) still leaves them NULL.
        login(&app, "code-alice-renamed").await;
        assert_eq!(github_columns(&pool).await, vec![(None, None)]);
        let me = json(send(&app, get_req("/me", Some(&session))).await).await;
        assert_eq!(me["login"], "alice-renamed");
    }

    #[sqlx::test]
    async fn login_uses_identity_only(pool: PgPool) {
        // Alice's account, whose deprecated columns hold another user's
        // values: only her identity says who she is.
        let (alice,): (i64,) = sqlx::query_as(
            "INSERT INTO accounts (github_id, github_login) VALUES (999, 'someone-else')
             RETURNING id",
        )
        .fetch_one(&pool)
        .await
        .unwrap();
        insert_identity(&pool, alice, "101", "alice").await;
        let app = app_with(
            github_settings(spawn_mock_github().await),
            Some(pool.clone()),
        );

        let session = cookie_pair(&login(&app, "code-alice").await, COOKIE_NAME).unwrap();
        assert_eq!(account_ids(&pool).await, vec![alice]);
        let me = json(send(&app, get_req("/me", Some(&session))).await).await;
        assert_eq!(me["id"], alice);
        assert_eq!(me["login"], "alice");
        // The server neither read nor wrote the columns.
        assert_eq!(
            github_columns(&pool).await,
            vec![(Some(999), Some("someone-else".into()))]
        );

        // The same with both columns NULL.
        sqlx::query("UPDATE accounts SET github_id = NULL, github_login = NULL")
            .execute(&pool)
            .await
            .unwrap();
        let session = cookie_pair(&login(&app, "code-alice").await, COOKIE_NAME).unwrap();
        assert_eq!(account_ids(&pool).await, vec![alice]);
        let me = json(send(&app, get_req("/me", Some(&session))).await).await;
        assert_eq!(me["id"], alice);
        assert_eq!(me["login"], "alice");
        assert_eq!(github_columns(&pool).await, vec![(None, None)]);
    }

    #[sqlx::test]
    async fn old_binary_still_logs_in_after_0009(pool: PgPool) {
        // The previous server's insert, as it ran on first login: the
        // columns filled, ON CONFLICT on `github_id` (whose unique index
        // 0009 keeps), then the identity.
        let old_insert = |github_id: i64, login: &'static str| {
            sqlx::query_as::<_, (i64,)>(
                "INSERT INTO accounts (github_id, github_login, lang, age_confirmed_at)
                 VALUES ($1, $2, 'en', now())
                 ON CONFLICT (github_id) DO UPDATE SET
                     github_login = EXCLUDED.github_login,
                     age_confirmed_at = COALESCE(accounts.age_confirmed_at, EXCLUDED.age_confirmed_at)
                 RETURNING id",
            )
            .bind(github_id)
            .bind(login)
        };
        let (alice,) = old_insert(101, "alice").fetch_one(&pool).await.unwrap();
        insert_identity(&pool, alice, "101", "alice").await;

        // The new server signs her in to that same account.
        let app = app_with(
            github_settings(spawn_mock_github().await),
            Some(pool.clone()),
        );
        let session = cookie_pair(&login(&app, "code-alice").await, COOKIE_NAME).unwrap();
        assert_eq!(account_ids(&pool).await, vec![alice]);
        let me = json(send(&app, get_req("/me", Some(&session))).await).await;
        assert_eq!(me["id"], alice);
        assert_eq!(me["login"], "alice");

        // An account the new server made (NULL columns) does not stop the
        // old insert: NULLs never collide in a unique index.
        let everyone = Settings {
            login_allowlist: Allowlist::Everyone,
            ..github_settings(spawn_mock_github().await)
        };
        let bob_app = app_with(everyone, Some(pool.clone()));
        assert!(cookie_pair(&login(&bob_app, "code-bob").await, COOKIE_NAME).is_some());
        assert_eq!(
            github_columns(&pool).await,
            vec![(Some(101), Some("alice".into())), (None, None)]
        );
        // The old insert still works after 0009: a new user...
        let (carol,) = old_insert(103, "carol").fetch_one(&pool).await.unwrap();
        assert!(account_ids(&pool).await.contains(&carol));
        // ...and its ON CONFLICT on a user it already knows.
        let (again,) = old_insert(101, "alice-renamed")
            .fetch_one(&pool)
            .await
            .unwrap();
        assert_eq!(again, alice);
    }

    #[sqlx::test]
    async fn failed_identity_insert_leaves_no_account(pool: PgPool) {
        // Make every identity insert fail, as a broken database would.
        sqlx::query(
            "CREATE FUNCTION refuse() RETURNS trigger LANGUAGE plpgsql AS
             $$ BEGIN RAISE EXCEPTION 'refused for the test'; END $$",
        )
        .execute(&pool)
        .await
        .unwrap();
        sqlx::query(
            "CREATE TRIGGER refuse BEFORE INSERT ON auth_identities
             FOR EACH ROW EXECUTE FUNCTION refuse()",
        )
        .execute(&pool)
        .await
        .unwrap();
        let app = app_with(
            github_settings(spawn_mock_github().await),
            Some(pool.clone()),
        );

        refused_with(&login(&app, "code-alice").await, "failed");
        // The account insert was rolled back with the transaction.
        assert!(accounts(&pool).await.is_empty());
        assert!(identities(&pool).await.is_empty());
        assert_eq!(session_count(&pool).await, 0);
    }

    #[sqlx::test]
    async fn not_on_allowlist_gets_no_account(pool: PgPool) {
        let app = app_with(
            github_settings(spawn_mock_github().await),
            Some(pool.clone()),
        );
        // Bob (102) is not on the allowlist (101 only).
        refused_with(&login(&app, "code-bob").await, "not_allowed");
        assert!(accounts(&pool).await.is_empty());
        assert_eq!(session_count(&pool).await, 0);
    }

    #[sqlx::test]
    async fn unset_allowlist_refuses_everyone(pool: PgPool) {
        let unset = Settings {
            login_allowlist: Allowlist::Nobody,
            ..github_settings(spawn_mock_github().await)
        };
        let app = app_with(unset, Some(pool.clone()));
        refused_with(&login(&app, "code-alice").await, "not_allowed");
        refused_with(&login(&app, "code-bob").await, "not_allowed");
        assert!(accounts(&pool).await.is_empty());
        assert_eq!(session_count(&pool).await, 0);
    }

    #[sqlx::test]
    async fn github_error_redirects_with_failed(pool: PgPool) {
        let mock = spawn_mock_github().await;
        let app = app_with(github_settings(mock), Some(pool.clone()));
        // A code GitHub refuses (200 with `error`) and a GitHub error (500).
        refused_with(&login(&app, "bad").await, "failed");
        refused_with(&login(&app, "boom").await, "failed");

        // Wrong client secret: GitHub refuses the exchange.
        let mut wrong_secret = github_settings(mock);
        wrong_secret.github.as_mut().unwrap().client_secret = "another-fake".to_string();
        let app = app_with(wrong_secret, Some(pool.clone()));
        refused_with(&login(&app, "code-alice").await, "failed");

        // GitHub unreachable (nothing listens on the port).
        let closed = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let closed_addr = closed.local_addr().unwrap();
        drop(closed);
        let app = app_with(github_settings(closed_addr), Some(pool.clone()));
        refused_with(&login(&app, "code-alice").await, "failed");

        assert!(accounts(&pool).await.is_empty());
        assert_eq!(session_count(&pool).await, 0);
    }

    #[sqlx::test]
    async fn cancelled_on_github_redirects_with_cancelled(pool: PgPool) {
        let app = app_with(
            github_settings(spawn_mock_github().await),
            Some(pool.clone()),
        );
        let (state, cookie) = start(&app).await;
        let uri = format!("/auth/github/callback?error=access_denied&state={state}");
        refused_with(&send(&app, get_req(&uri, Some(&cookie))).await, "cancelled");
        assert!(accounts(&pool).await.is_empty());
    }
}
