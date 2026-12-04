//! The GitHub login never logs a secret (M2 Task 7, Review Focus 5).
//!
//! A test binary of its own: `tracing` decides once per log call site
//! whether anyone listens, for the whole process. Next to tests running in
//! parallel without a subscriber, this test's capture would miss lines at
//! random; alone in its binary, it sees every one.

use std::io::Write;
use std::sync::{Arc, Mutex};

use axum::Router;
use axum::body::Body;
use axum::http::{Request, header};
use axum::response::Response;
use lambdaria_server::config::Allowlist;
use lambdaria_server::{Settings, app_with};
use sqlx::PgPool;
use tower::ServiceExt;

mod support;

use support::{FAKE_SECRET, spawn_mock_github};

const CLIENT_ORIGIN: &str = "https://staging.lambdaria.dev";

/// A `Write` that appends to a shared buffer, to read the logs back.
#[derive(Clone, Default)]
struct Captured(Arc<Mutex<Vec<u8>>>);

impl Write for Captured {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(bytes);
        Ok(bytes.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

async fn get(app: &Router, uri: &str, cookie: Option<&str>) -> Response {
    let mut request = Request::get(uri);
    if let Some(cookie) = cookie {
        request = request.header(header::COOKIE, cookie);
    }
    app.clone()
        .oneshot(request.body(Body::empty()).unwrap())
        .await
        .unwrap()
}

/// The `name=value` parts of a response's `Set-Cookie` headers.
fn cookies(response: &Response) -> Vec<String> {
    response
        .headers()
        .get_all(header::SET_COOKIE)
        .iter()
        .map(|value| {
            value
                .to_str()
                .unwrap()
                .split(';')
                .next()
                .unwrap()
                .to_string()
        })
        .collect()
}

/// Runs start and callback with `code`; returns the state used and the
/// callback's response.
async fn login(app: &Router, code: &str) -> (String, Response) {
    let start = get(app, "/auth/github/start?age=1&lang=pt", None).await;
    let location = start.headers()[header::LOCATION].to_str().unwrap();
    let state = location.split("state=").nth(1).unwrap().to_string();
    let cookie = cookies(&start).remove(0);
    let uri = format!("/auth/github/callback?code={code}&state={state}");
    (state, get(app, &uri, Some(&cookie)).await)
}

/// Every log line of a login flow, at the most verbose level (the server,
/// sqlx, hyper and the TLS client alike), carries no client secret, code,
/// access token, state, session token or login.
#[sqlx::test]
async fn login_logs_carry_no_secrets(pool: PgPool) {
    let captured = Captured::default();
    let writer = captured.clone();
    let subscriber = tracing_subscriber::fmt()
        .with_max_level(tracing::Level::TRACE)
        .with_ansi(false)
        .with_writer(move || writer.clone())
        .finish();
    // `#[sqlx::test]` runs on a single-thread runtime, so this thread's
    // subscriber sees the server, the HTTP client and the mock.
    let _guard = tracing::subscriber::set_default(subscriber);

    let settings = Settings {
        client_origin: Some(CLIENT_ORIGIN.to_string()),
        login_allowlist: Allowlist::Ids([101].into()),
        github: Some(support::github(spawn_mock_github().await)),
        ..Settings::default()
    };
    let app = app_with(settings, Some(pool));
    let (alice_state, signed_in) = login(&app, "code-alice").await;
    let session = cookies(&signed_in)
        .into_iter()
        .find(|cookie| cookie.starts_with("__Host-lambdaria_session="))
        .expect("Alice signs in");
    let (bob_state, refused) = login(&app, "code-bob").await;
    assert!(
        refused.headers()[header::LOCATION]
            .to_str()
            .unwrap()
            .ends_with("login=not_allowed")
    );
    let (_, failed) = login(&app, "boom").await;
    assert!(
        failed.headers()[header::LOCATION]
            .to_str()
            .unwrap()
            .ends_with("login=failed")
    );

    let logs = String::from_utf8(captured.0.lock().unwrap().clone()).unwrap();
    // The capture works: the outcomes are there.
    for line in ["login started", "signed in", "login refused"] {
        assert!(logs.contains(line), "{line:?} missing:\n{logs}");
    }
    let session_token = session.split_once('=').unwrap().1;
    for secret in [
        FAKE_SECRET,
        "code-alice",
        "code-bob",
        "tok-alice",
        "tok-bob",
        alice_state.as_str(),
        bob_state.as_str(),
        session_token,
        "alice",
        "bob",
    ] {
        assert!(!logs.contains(secret), "{secret:?} in the logs:\n{logs}");
    }
}
