//! Build logs carry the outcome of each check and the budget left, never
//! an account id, a login or a repository name (M4.5 Task 7, ADR 042).
//!
//! A test binary of its own, like `tests/study_logs.rs` (see
//! `tests/login_logs.rs` for why): alone in its binary, the captured
//! subscriber sees every log line.

use std::io::Write;
use std::sync::{Arc, Mutex};

use axum::http::StatusCode;
use serde_json::json;
use sqlx::PgPool;

mod support;

use support::build::{
    LAMBDARIA_WORKFLOW, RUST_TEMPLATE, Run, account_with_id, link_rust, post, serve_ci, serve_repo,
    server,
};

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

impl Captured {
    fn text(&self) -> String {
        String::from_utf8(self.0.lock().unwrap().clone()).unwrap()
    }
}

/// Distinctive values, so a match in the logs can only be a leak.
const ACCOUNT_ID: i64 = 987_654_321;
const GITHUB_ID: i64 = 55_501_234;
const LOGIN: &str = "zebulon-quixote";
const OWNER: &str = "zebulon-quixote";
const REPO: &str = "marmalade-tickets";

#[sqlx::test]
async fn logs_hold_no_names(pool: PgPool) {
    let captured = Captured::default();
    let writer = captured.clone();
    let subscriber = tracing_subscriber::fmt()
        .with_max_level(tracing::Level::TRACE)
        .with_ansi(false)
        .with_writer(move || writer.clone())
        .finish();
    // `#[sqlx::test]` runs on a single-thread runtime, so this thread's
    // subscriber sees the server, the fake GitHub and sqlx.
    let _guard = tracing::subscriber::set_default(subscriber);

    let (app, fake) = server(&pool).await;
    let (_, cookie) = account_with_id(&pool, Some(ACCOUNT_ID), LOGIN, GITHUB_ID).await;
    serve_repo(&fake, OWNER, REPO, GITHUB_ID, false, Some(RUST_TEMPLATE));
    link_rust(&app, &cookie, OWNER, REPO).await;
    serve_ci(
        &fake,
        OWNER,
        REPO,
        "0123456789abcdef0123456789abcdef01234567",
        &[Run {
            name: "lambdaria / stage-0",
            conclusion: "success",
            suite: 7,
        }],
        &[(7, LAMBDARIA_WORKFLOW)],
    );
    // An incident waits, and the fake has no issues page: the check logs
    // that failure too.
    sqlx::query(
        "INSERT INTO build_results (project_id, kind, item, status, offered_at)
         SELECT id, 'incident', 'slow-database', 'offered', now() FROM build_projects",
    )
    .execute(&pool)
    .await
    .unwrap();
    let check = || {
        post(
            &app,
            Some(&cookie),
            "/me/build/check",
            json!({"track": "rust"}),
        )
    };
    let (status, _) = check().await;
    assert_eq!(status, StatusCode::OK);
    // A refused check logs its line too.
    let (status, _) = check().await;
    assert_eq!(status, StatusCode::TOO_MANY_REQUESTS);
    let (status, _) = post(
        &app,
        Some(&cookie),
        "/me/build/incident/offer",
        json!({"track": "rust", "id": "slow-database"}),
    )
    .await;
    assert_eq!(status, StatusCode::OK);

    let logs = captured.text();
    let check_lines: Vec<&str> = logs
        .lines()
        .filter(|line| line.contains("build check") && line.contains("outcome="))
        .collect();
    assert_eq!(check_lines.len(), 2, "one line per check:\n{logs}");
    assert!(check_lines[0].contains("outcome=\"checked\""), "{logs}");
    assert!(check_lines[1].contains("outcome=\"too_soon\""), "{logs}");
    assert!(
        check_lines.iter().all(|line| line.contains("budget=")),
        "{logs}"
    );
    assert!(
        logs.contains("issues not read: GitHub answered 404"),
        "{logs}"
    );
    let offers = logs
        .lines()
        .filter(|line| line.contains("build incident offer"));
    assert_eq!(offers.count(), 1, "one line per offer:\n{logs}");
    for secret in [
        ACCOUNT_ID.to_string(),
        GITHUB_ID.to_string(),
        LOGIN.to_string(),
        REPO.to_string(),
    ] {
        assert!(!logs.contains(&secret), "the logs name {secret}:\n{logs}");
    }
}
