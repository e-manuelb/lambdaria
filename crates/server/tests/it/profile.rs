//! The first-login profile: `POST /me/profile` and what the WebSocket does
//! before and after it (M2 Task 8). At the end, `POST /me/name`: a new name
//! after a moderator reset it (M9 Task 15). The terms after a change are in
//! `terms`.
//!
//! These tests need a PostgreSQL through `DATABASE_URL`, as in
//! `tests/it/db.rs`; each gets a fresh database with the migrations applied.

mod terms;

use crate::support;
use crate::support::chat::{FRAME_WAIT, try_connect};
use crate::support::locks::{connection, pool_locking, pool_of};
use std::net::SocketAddr;
use std::sync::atomic::Ordering;
use std::time::Duration;

use axum::body::Body;
use axum::http::{Request, StatusCode, header};
use futures_util::StreamExt;
use lambdaria_server::auth::session::{self, COOKIE_NAME};
use lambdaria_server::{Settings, app_with};
use lambdaria_shared::account::TERMS_VERSION;
use lambdaria_shared::protocol::{Lang, Look, ServerMsg, decode};
use serde_json::{Value, json};
use sqlx::PgPool;
use tokio::net::TcpListener;
use tokio_tungstenite::tungstenite::{self, Message};
use tower::ServiceExt;

const CLIENT_ORIGIN: &str = "https://staging.lambdaria.dev";
const OTHER_ORIGIN: &str = "https://evil.example";

fn settings() -> Settings {
    Settings {
        client_origin: Some(CLIENT_ORIGIN.to_string()),
        ..Settings::default()
    }
}

/// Creates an account as the login does (no profile yet), with or without
/// the 16+ confirmation, and returns the session cookie of a new session.
async fn signed_in_account(pool: &PgPool, age_confirmed: bool) -> String {
    let (id,): (i64,) = sqlx::query_as(
        "WITH account AS (
             INSERT INTO accounts (lang, age_confirmed_at)
             VALUES ('pt', CASE WHEN $1 THEN now() END)
             RETURNING id
         )
         INSERT INTO auth_identities (account_id, provider, provider_user_id, login)
         SELECT id, 'github', '1', 'octo' FROM account
         RETURNING account_id",
    )
    .bind(age_confirmed)
    .fetch_one(pool)
    .await
    .unwrap();
    let token = session::create(pool, id, Duration::from_secs(60))
        .await
        .unwrap();
    format!("{COOKIE_NAME}={}", token.to_hex())
}

/// A valid profile body; tests change one field at a time.
fn profile() -> Value {
    json!({
        "name": "Ana Clara",
        "lang": "en",
        "track": "rust",
        "accept_terms": TERMS_VERSION,
    })
}

/// Sends `POST /me/profile` from the client's origin and returns the
/// status and the JSON body (`Null` when empty).
async fn post_profile(pool: &PgPool, cookie: &str, body: &Value) -> (StatusCode, Value) {
    post_profile_from(pool, cookie, body, CLIENT_ORIGIN).await
}

async fn post_profile_from(
    pool: &PgPool,
    cookie: &str,
    body: &Value,
    origin: &str,
) -> (StatusCode, Value) {
    post_from(pool, "/me/profile", cookie, body, origin).await
}

async fn post_from(
    pool: &PgPool,
    uri: &str,
    cookie: &str,
    body: &Value,
    origin: &str,
) -> (StatusCode, Value) {
    let request = Request::post(uri)
        .header(header::ORIGIN, origin)
        .header(header::COOKIE, cookie)
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(body.to_string()))
        .unwrap();
    let response = app_with(settings(), Some(pool.clone()))
        .oneshot(request)
        .await
        .unwrap();
    let status = response.status();
    let bytes = axum::body::to_bytes(response.into_body(), 64 * 1024)
        .await
        .unwrap();
    let body = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
    (status, body)
}

/// `GET /me` with the cookie.
async fn me(pool: &PgPool, cookie: &str) -> Value {
    let request = Request::get("/me")
        .header(header::COOKIE, cookie)
        .body(Body::empty())
        .unwrap();
    let response = app_with(settings(), Some(pool.clone()))
        .oneshot(request)
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    let bytes = axum::body::to_bytes(response.into_body(), 64 * 1024)
        .await
        .unwrap();
    serde_json::from_slice(&bytes).unwrap()
}

/// The stored look, as JSON text.
async fn stored_look(pool: &PgPool) -> Option<String> {
    let (look,): (Option<String>,) = sqlx::query_as("SELECT look::text FROM accounts")
        .fetch_one(pool)
        .await
        .unwrap();
    look
}

#[sqlx::test]
async fn profile_requires_current_terms_version(pool: PgPool) {
    let cookie = signed_in_account(&pool, true).await;
    assert_eq!(me(&pool, &cookie).await["needs_profile"], true);

    for old in ["2000-01-01", "", "latest"] {
        let mut body = profile();
        body["accept_terms"] = json!(old);
        let (status, reply) = post_profile(&pool, &cookie, &body).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{old:?}");
        assert_eq!(reply["reason"], "terms");
    }
    assert_eq!(me(&pool, &cookie).await["needs_profile"], true);

    let (status, reply) = post_profile(&pool, &cookie, &profile()).await;
    assert_eq!(status, StatusCode::OK, "{reply}");
    let me = me(&pool, &cookie).await;
    assert_eq!(me["needs_profile"], false);
    assert_eq!(me["name"], "Ana Clara");
    assert_eq!(me["lang"], "en");
    assert_eq!(me["track"], "rust");
    // The answer is the same view as `/me`.
    assert_eq!(reply, me);

    let (version, accepted, done): (Option<String>, bool, bool) = sqlx::query_as(
        "SELECT terms_version, terms_accepted_at IS NOT NULL, profile_done_at IS NOT NULL
         FROM accounts",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(version.as_deref(), Some(TERMS_VERSION));
    assert!(accepted && done);
}

#[sqlx::test]
async fn profile_requires_age_confirmation(pool: PgPool) {
    let cookie = signed_in_account(&pool, false).await;
    let (status, reply) = post_profile(&pool, &cookie, &profile()).await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    assert_eq!(reply["reason"], "age");
    assert_eq!(me(&pool, &cookie).await["needs_profile"], true);
    assert_eq!(stored_look(&pool).await, None);
}

#[sqlx::test]
async fn profile_sets_look_once(pool: PgPool) {
    let cookie = signed_in_account(&pool, true).await;
    assert_eq!(stored_look(&pool).await, None);

    let (status, _) = post_profile(&pool, &cookie, &profile()).await;
    assert_eq!(status, StatusCode::OK);
    let first = stored_look(&pool).await.expect("a look after the profile");
    let look: Look = serde_json::from_str(&first).unwrap();
    assert!(look.hair < Look::HAIR_STYLES && look.shirt < Look::SHIRT_COLORS);

    // Sending the profile again does not roll a new look.
    for _ in 0..5 {
        let (status, _) = post_profile(&pool, &cookie, &profile()).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(stored_look(&pool).await.as_deref(), Some(first.as_str()));
    }
}

#[sqlx::test]
async fn profile_refuses_bad_fields(pool: PgPool) {
    let cookie = signed_in_account(&pool, true).await;
    let cases = [
        ("name", json!("A"), "name_too_short"),
        ("name", json!("abcdefghijklmnopq"), "name_too_long"),
        ("name", json!("Ana  Clara"), "name_double_space"),
        ("name", json!("a\tb"), "name_control_char"),
        ("name", json!("<b>hi</b>"), "name_invalid_char"),
        ("lang", json!("es"), "lang"),
        ("track", json!("cobol"), "track"),
        ("track", json!("Rust"), "track"),
    ];
    for (field, value, reason) in cases {
        let mut body = profile();
        body[field] = value;
        let (status, reply) = post_profile(&pool, &cookie, &body).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{field}");
        assert_eq!(reply["reason"], reason, "{field}");
    }
    assert_eq!(me(&pool, &cookie).await["needs_profile"], true);
}

/// The status for `body` as it is, from the client's page.
async fn status_of(pool: &PgPool, cookie: &str, kind: Option<&str>, body: &str) -> StatusCode {
    let mut request = Request::post("/me/profile")
        .header(header::ORIGIN, CLIENT_ORIGIN)
        .header(header::COOKIE, cookie);
    if let Some(kind) = kind {
        request = request.header(header::CONTENT_TYPE, kind);
    }
    let request = request.body(Body::from(body.to_string())).unwrap();
    let app = app_with(settings(), Some(pool.clone()));
    app.oneshot(request).await.unwrap().status()
}

/// serde also reads a struct from an array of its values in order. The route
/// refuses that like any other body of the wrong shape, and stores nothing.
#[sqlx::test]
async fn profile_reads_only_an_object(pool: PgPool) {
    let cookie = signed_in_account(&pool, true).await;
    let json = Some("application/json");
    let array = json!(["Ana Clara", "en", "rust", TERMS_VERSION]).to_string();
    let (bad, shape) = (StatusCode::BAD_REQUEST, StatusCode::UNPROCESSABLE_ENTITY);
    for (body, status) in [
        (array.as_str(), shape),
        ("[]", shape),
        ("3", shape),
        ("{}", shape),
        (r#"{"name": 3}"#, shape),
        (r#"{"name": "Ana", "name": "Bia"}"#, shape),
        (r#"{"name": "#, bad),
        ("", bad),
    ] {
        assert_eq!(
            status_of(&pool, &cookie, json, body).await,
            status,
            "{body}"
        );
        // The body is read before the session.
        assert_eq!(status_of(&pool, "a=b", json, body).await, status, "{body}");
    }
    let good = profile().to_string();
    let kind = status_of(&pool, &cookie, None, &good).await;
    assert_eq!(kind, StatusCode::UNSUPPORTED_MEDIA_TYPE);
    assert_eq!(me(&pool, &cookie).await["needs_profile"], true);

    // A field nobody knows is ignored.
    let mut body = profile();
    body["later"] = json!(1);
    let (status, _) = post_profile(&pool, &cookie, &body).await;
    assert_eq!(status, StatusCode::OK);
}

#[sqlx::test]
async fn filtered_name_is_refused(pool: PgPool) {
    let cookie = signed_in_account(&pool, true).await;
    // A filtered word in either language, accented, leet or inside a name
    // with other words: 400 with its own reason.
    // Also with a soft hyphen hidden inside, or with the accent as a
    // separate combining mark (NFD form).
    for name in [
        "idiota",
        "Ana Babaca",
        "dev_m0r0n",
        "Otááário",
        "idi\u{00AD}ota",
        "Ota\u{0301}rio",
        "idi\u{2064}ota",
        "idio\u{0336}ta",
    ] {
        let mut body = profile();
        body["name"] = json!(name);
        let (status, reply) = post_profile(&pool, &cookie, &body).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{name}");
        assert_eq!(reply["reason"], "name_filtered", "{name}");
    }
    assert_eq!(me(&pool, &cookie).await["needs_profile"], true);

    // A longer word that merely contains one is fine, and invisible
    // characters are dropped from the name before it is stored.
    let mut body = profile();
    body["name"] = json!("\u{202E}Scunthorpe\u{200B}");
    let (status, reply) = post_profile(&pool, &cookie, &body).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(reply["name"], "Scunthorpe");
}

#[sqlx::test]
async fn profile_needs_session_and_client_origin(pool: PgPool) {
    let cookie = signed_in_account(&pool, true).await;
    // No session: 401.
    let (status, _) = post_profile(&pool, "", &profile()).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    // A page on another site, riding the cookie: 403 (the `Origin` check).
    let (status, _) = post_profile_from(&pool, &cookie, &profile(), OTHER_ORIGIN).await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    assert_eq!(me(&pool, &cookie).await["needs_profile"], true);
}

/// `(track, profile_done_at as epoch seconds)` of the only account.
async fn track_and_done_at(pool: &PgPool) -> (Option<String>, Option<f64>) {
    sqlx::query_as("SELECT track, extract(epoch FROM profile_done_at)::float8 FROM accounts")
        .fetch_one(pool)
        .await
        .unwrap()
}

// C9 Task 0 (ADR 040): Swift left and migration 0015 cleared its accounts'
// track, so a former Swift player is asked the first-login choice again.
#[sqlx::test]
async fn former_swift_account_is_asked_again(pool: PgPool) {
    let cookie = signed_in_account(&pool, true).await;
    assert_eq!(
        post_profile(&pool, &cookie, &profile()).await.0,
        StatusCode::OK
    );
    // The account as it was before Swift left the launch.
    sqlx::query("UPDATE accounts SET track = 'swift'")
        .execute(&pool)
        .await
        .unwrap();
    let (_, done_at) = track_and_done_at(&pool).await;
    assert!(done_at.is_some());
    // An unknown id needs the choice too, not only a cleared one.
    assert_eq!(me(&pool, &cookie).await["needs_profile"], true);

    sqlx::raw_sql(include_str!(
        "../../migrations/0015_swift_track_cleared.sql"
    ))
    .execute(&pool)
    .await
    .unwrap();
    assert_eq!(track_and_done_at(&pool).await, (None, done_at));
    assert_eq!(me(&pool, &cookie).await["needs_profile"], true);

    // Choosing Ruby ends it, and the first profile's date stays (the
    // new-account chat wait is not reset).
    let mut body = profile();
    body["track"] = json!("ruby");
    assert_eq!(post_profile(&pool, &cookie, &body).await.0, StatusCode::OK);
    assert_eq!(me(&pool, &cookie).await["needs_profile"], false);
    assert_eq!(
        track_and_done_at(&pool).await,
        (Some("ruby".to_string()), done_at)
    );
}

/// Starts the real server on a random port.
async fn spawn_server(pool: PgPool) -> SocketAddr {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    // Book ch. 13: see tests/support/mod.rs for why the pool is built before spawn.
    let pool = support::server_pool(&pool);
    tokio::spawn(async move {
        axum::serve(listener, app_with(settings(), Some(pool)))
            .await
            .unwrap();
    });
    addr
}

/// Opens `/ws?lang=pt` with the cookie and returns the Welcome's player
/// name, look and room language.
async fn join(addr: SocketAddr, cookie: &str) -> (String, Look, Lang) {
    let mut client = try_connect(addr, Some(cookie), Lang::Pt).await.unwrap();
    // The Hello, then the Welcome.
    let mut last = None;
    for _ in 0..2 {
        let frame = tokio::time::timeout(FRAME_WAIT, client.next())
            .await
            .expect("a frame within FRAME_WAIT");
        match frame {
            Some(Ok(Message::Text(text))) => last = Some(decode::<ServerMsg>(&text).unwrap()),
            other => panic!("expected a text frame, got {other:?}"),
        }
    }
    let Some(ServerMsg::Welcome { you, room, players }) = last else {
        panic!("expected a Welcome, got {last:?}");
    };
    let me = players.iter().find(|p| p.id == you).unwrap();
    (me.name.clone(), me.look, room.lang)
}

#[sqlx::test]
async fn ws_before_profile_joins_as_guest(pool: PgPool) {
    let cookie = signed_in_account(&pool, true).await;
    let addr = spawn_server(pool).await;
    let (name, _, lang) = join(addr, &cookie).await;
    // A guest name: an animal and a number (ADR 012), in the asked plaza.
    let (_, number) = name.rsplit_once(' ').expect("a guest name");
    assert!(number.parse::<u32>().is_ok(), "{name}");
    assert_eq!(lang, Lang::Pt);
}

/// The whole account row, as text.
async fn stored_account(pool: &PgPool) -> String {
    sqlx::query_scalar("SELECT to_jsonb(accounts)::text FROM accounts")
        .fetch_one(pool)
        .await
        .unwrap()
}

const FAILED: (StatusCode, Value) = (StatusCode::INTERNAL_SERVER_ERROR, Value::Null);

/// Far above any wait in these tests.
const LIMIT: Duration = Duration::from_secs(20);

/// The account's row is locked by someone else, a deletion for example. That
/// stops the `UPDATE` only: the session check just reads the row.
#[sqlx::test]
async fn profile_does_not_wait_for_a_locked_row(pool: PgPool) {
    let cookie = signed_in_account(&pool, true).await;
    let small = pool_of(&pool, 1);
    let first = connection(&small).await;
    let before = stored_account(&pool).await;
    let mut held = pool.begin().await.unwrap();
    sqlx::query("SELECT 1 FROM accounts FOR UPDATE")
        .execute(&mut *held)
        .await
        .unwrap();

    let body = profile();
    let answer = tokio::time::timeout(LIMIT, post_profile(&small, &cookie, &body)).await;
    assert_eq!(answer, Ok(FAILED));
    // The same connection, and nothing of the limit left on it.
    assert_eq!(connection(&small).await, first);
    held.rollback().await.unwrap();
    assert_eq!(stored_account(&pool).await, before);

    let (status, _) = post_profile(&small, &cookie, &body).await;
    assert_eq!(status, StatusCode::OK);
    small.close().await;
}

/// The account is read again after the `UPDATE`. A lock on the logins that
/// is there from the start stops the session check, so here it comes when the
/// request takes its connection for the second time: to save. The `UPDATE`
/// goes through and the read does not, so the profile must not be stored.
#[sqlx::test]
async fn profile_is_not_stored_when_it_cannot_be_read_back(pool: PgPool) {
    let cookie = signed_in_account(&pool, true).await;
    let (small, late) = pool_locking(&pool, "auth_identities");
    let first = connection(&small).await;
    let before = stored_account(&pool).await;
    late.taken.store(0, Ordering::SeqCst);
    late.at.store(2, Ordering::SeqCst);

    let body = profile();
    let answer = tokio::time::timeout(LIMIT, post_profile(&small, &cookie, &body)).await;
    assert_eq!(answer, Ok(FAILED));
    assert_eq!(late.taken.load(Ordering::SeqCst), 2);
    assert_eq!(connection(&small).await, first);
    late.release().await;
    assert_eq!(stored_account(&pool).await, before);

    let (status, _) = post_profile(&small, &cookie, &body).await;
    assert_eq!(status, StatusCode::OK);
    small.close().await;
}

/// The reads before the socket opens, each with its table locked: the
/// connection is refused in time, so the client tries again. It never becomes
/// a guest's, whose own mutes and blocks would not hold. Someone with no
/// session is a guest as ever, since nothing is read for them.
#[sqlx::test]
async fn ws_under_a_lock_is_refused(pool: PgPool) {
    let cookie = signed_in_account(&pool, true).await;
    let (status, _) = post_profile(&pool, &cookie, &profile()).await;
    assert_eq!(status, StatusCode::OK);
    let addr = spawn_server(pool.clone()).await;
    for lock in [
        "LOCK TABLE sessions IN ACCESS EXCLUSIVE MODE",
        // Read last, for the lesson a new account still owes.
        "LOCK TABLE messages IN ACCESS EXCLUSIVE MODE",
    ] {
        let mut held = pool.begin().await.unwrap();
        sqlx::query(lock).execute(&mut *held).await.unwrap();
        let asked = tokio::time::timeout(
            Duration::from_secs(20),
            try_connect(addr, Some(&cookie), Lang::Pt),
        )
        .await;
        // Book ch. 19 (nested patterns): the refusal is an HTTP answer inside
        // the error of a socket that never opened.
        match asked.expect("the join is not held up") {
            Err(tungstenite::Error::Http(answer)) => {
                assert_eq!(answer.status(), StatusCode::SERVICE_UNAVAILABLE, "{lock}");
            }
            Err(error) => panic!("{lock}: {error}"),
            Ok(_) => panic!("{lock}: joined"),
        }
        assert!(
            try_connect(addr, None, Lang::Pt).await.is_ok(),
            "a guest, {lock}"
        );
        held.rollback().await.unwrap();
    }
    assert_eq!(join(addr, &cookie).await.0, "Ana Clara");
}

#[sqlx::test]
async fn ws_after_profile_joins_with_name_and_lang_plaza(pool: PgPool) {
    let cookie = signed_in_account(&pool, true).await;
    let (status, _) = post_profile(&pool, &cookie, &profile()).await;
    assert_eq!(status, StatusCode::OK);
    let look: Look = serde_json::from_str(&stored_look(&pool).await.unwrap()).unwrap();
    let addr = spawn_server(pool).await;

    // The query asks for Portuguese; the account's language wins.
    let (name, joined_look, lang) = join(addr, &cookie).await;
    assert_eq!(name, "Ana Clara");
    assert_eq!(lang, Lang::En);
    assert_eq!(joined_look, look);
}

// ---------------------------------------------------------------------------
// A new name after a reset
// ---------------------------------------------------------------------------

/// An account whose name a moderator reset, as `moderation/reports.rs` does;
/// returns its cookie.
async fn reset_account(pool: &PgPool) -> String {
    let cookie = signed_in_account(pool, true).await;
    let (status, _) = post_profile(pool, &cookie, &profile()).await;
    assert_eq!(status, StatusCode::OK);
    reset(pool).await;
    cookie
}

async fn reset(pool: &PgPool) {
    sqlx::query(
        "UPDATE accounts SET display_name = 'Panda 42', name_reset_at = now(),
                             name_reset_message = 'Pick another.'",
    )
    .execute(pool)
    .await
    .unwrap();
}

async fn post_name(pool: &PgPool, cookie: &str, name: &str) -> (StatusCode, Value) {
    let body = json!({ "name": name });
    post_from(pool, "/me/name", cookie, &body, CLIENT_ORIGIN).await
}

/// The name, and whether each of the two columns of a reset is set.
async fn stored_name(pool: &PgPool) -> (String, bool, bool) {
    sqlx::query_as(
        "SELECT display_name, name_reset_at IS NOT NULL, name_reset_message IS NOT NULL
         FROM accounts",
    )
    .fetch_one(pool)
    .await
    .unwrap()
}

/// Saving a name is what ends a reset, from this form or from the profile's.
/// The first one stores the name and nothing else.
#[sqlx::test]
async fn saving_clears_the_reset(pool: PgPool) {
    let cookie = reset_account(&pool).await;
    let seen = me(&pool, &cookie).await;
    assert_eq!(seen["name"], "Panda 42");
    assert_eq!(seen["name_reset"], "Pick another.");
    // The player may go on under the neutral name.
    assert_eq!(seen["needs_profile"], false);

    let others = "SELECT to_jsonb(a) - 'display_name' - 'name_reset_at' - 'name_reset_message'
                  FROM accounts a";
    let before: Value = sqlx::query_scalar(others).fetch_one(&pool).await.unwrap();
    let (status, saved) = post_name(&pool, &cookie, " Anita ").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(saved["name"], "Anita");
    assert_eq!(saved["name_reset"], Value::Null);
    assert_eq!(saved, me(&pool, &cookie).await);
    assert_eq!(
        stored_name(&pool).await,
        ("Anita".to_string(), false, false)
    );
    let after: Value = sqlx::query_scalar(others).fetch_one(&pool).await.unwrap();
    assert_eq!(after, before);

    // Sent again, because the first answer was lost: the same.
    assert_eq!(
        post_name(&pool, &cookie, "Anita").await,
        (StatusCode::OK, saved)
    );

    reset(&pool).await;
    let (status, saved) = post_profile(&pool, &cookie, &profile()).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(saved["name_reset"], Value::Null);
    assert_eq!(
        stored_name(&pool).await,
        ("Ana Clara".to_string(), false, false)
    );
}

/// The rules are the profile's, each with its own reason, and a refused name
/// leaves the reset as it was.
#[sqlx::test]
async fn refused_name_keeps_the_reset(pool: PgPool) {
    let cookie = reset_account(&pool).await;
    let long = "a".repeat(100);
    let reset = ("Panda 42".to_string(), true, true);
    for name in [
        "",
        "a",
        long.as_str(),
        "Ana <b>",
        "idiota",
        "Ota\u{0301}rio",
    ] {
        // The profile's own answer is the one expected here.
        let mut body = profile();
        body["name"] = json!(name);
        let expected = post_profile(&pool, &cookie, &body).await;
        assert_eq!(expected.0, StatusCode::BAD_REQUEST, "{name}");
        assert!(expected.1["reason"].is_string(), "{name}");
        assert_eq!(post_name(&pool, &cookie, name).await, expected, "{name}");
        assert_eq!(stored_name(&pool).await, reset, "{name}");
    }
    let (_, reply) = post_name(&pool, &cookie, "idiota").await;
    assert_eq!(reply["reason"], "name_filtered");
    assert_eq!(me(&pool, &cookie).await["name_reset"], "Pick another.");
}

#[sqlx::test]
async fn name_needs_session_origin_age_and_an_object(pool: PgPool) {
    let cookie = reset_account(&pool).await;
    let reset = ("Panda 42".to_string(), true, true);
    let (status, _) = post_name(&pool, "", "Anita").await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    let body = json!({ "name": "Anita" });
    let (status, _) = post_from(&pool, "/me/name", &cookie, &body, OTHER_ORIGIN).await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    // The value in order, without its name.
    let array = json!(["Anita"]);
    let (status, _) = post_from(&pool, "/me/name", &cookie, &array, CLIENT_ORIGIN).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(stored_name(&pool).await, reset);

    sqlx::query("UPDATE accounts SET age_confirmed_at = NULL")
        .execute(&pool)
        .await
        .unwrap();
    let (status, reply) = post_name(&pool, &cookie, "Anita").await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    assert_eq!(reply["reason"], "age");
    assert_eq!(stored_name(&pool).await, reset);
}

/// As `profile_does_not_wait_for_a_locked_row`.
#[sqlx::test]
async fn name_does_not_wait_for_a_locked_row(pool: PgPool) {
    let cookie = reset_account(&pool).await;
    let small = pool_of(&pool, 1);
    let first = connection(&small).await;
    let before = stored_account(&pool).await;
    let mut held = pool.begin().await.unwrap();
    sqlx::query("SELECT 1 FROM accounts FOR UPDATE")
        .execute(&mut *held)
        .await
        .unwrap();
    let answer = tokio::time::timeout(LIMIT, post_name(&small, &cookie, "Anita")).await;
    assert_eq!(answer, Ok(FAILED));
    assert_eq!(connection(&small).await, first);
    held.rollback().await.unwrap();
    assert_eq!(stored_account(&pool).await, before);
    small.close().await;
}
