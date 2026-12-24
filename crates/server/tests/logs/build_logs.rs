//! Build logs carry the outcome of each check and the budget left, never
//! an account id, a login or a repository name (M4.5 Task 7, ADR 042).

use axum::http::StatusCode;
use serde_json::json;
use sqlx::PgPool;

use crate::support::build::{
    LAMBDARIA_WORKFLOW, RUST_TEMPLATE, Run, account_with_id, link_rust, post, serve_ci, serve_repo,
    server,
};
use crate::support::capture::capture;

/// Distinctive values, so a match in the logs can only be a leak: with
/// twelve digits, no id is part of a time that sqlx logs.
const ACCOUNT_ID: i64 = 987_654_321_001;
const GITHUB_ID: i64 = 555_012_340_001;
const LOGIN: &str = "zebulon-quixote";
const OWNER: &str = "zebulon-quixote";
const REPO: &str = "marmalade-tickets";

#[sqlx::test]
async fn logs_hold_no_names(pool: PgPool) {
    let (_guard, captured) = capture();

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
