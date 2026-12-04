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

/// Inserts an account and returns its id. `profile` fills the first-login
/// profile (name, language, look) as Task 8 will.
async fn insert_account(pool: &PgPool, github_id: i64, profile: Option<(&str, Lang)>) -> i64 {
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
        "INSERT INTO accounts (github_id, github_login, display_name, lang, look,
                               age_confirmed_at, profile_done_at)
         VALUES ($1, 'octo', $2, $3, $4::jsonb, now(),
                 CASE WHEN $5 THEN now() END)
         RETURNING id",
    )
    .bind(github_id)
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
}
