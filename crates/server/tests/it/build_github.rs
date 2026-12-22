//! The GitHub reader and its rate guard (M4.5 Task 6, build mode spec §5,
//! ADR 042).
//!
//! Every test but two runs against `FakeGitHub`; `real_reader_against_mock_server`
//! and `login_still_works_after_client_move` talk HTTP to a mock on
//! 127.0.0.1. No test reaches the network.

use std::time::Duration;

use axum::http::{HeaderMap, StatusCode, header};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use axum::{Json, Router};
use lambdaria_server::auth::IdentityProvider;
use lambdaria_server::auth::github::GitHubProvider;
use lambdaria_server::build::github::{
    CALLS_PER_CHECK, EtagCache, GitHubClient, GitHubError, GitHubReader, HOURLY_LIMIT,
    HttpGitHubReader, MAX_CACHED_URLS, RESERVE,
};
use lambdaria_server::clock::Clock;
use tokio::net::TcpListener;

use crate::support;
use crate::support::github::{Call, FakeGitHub};

/// The wall clock the tests start at (Unix seconds).
const NOW: u64 = 1_800_000_000;

const REPO_PATH: &str = "/repos/ana-gh/ticket-service";
const REPO_BODY: &str = r#"{
    "id": 4242, "name": "ticket-service", "private": false,
    "default_branch": "main",
    "owner": {"id": 777, "login": "ana-gh"},
    "template_repository": {"full_name": "lambdaria/lambdaria-project-rust"}
}"#;
const CHECK_RUNS_PATH: &str = "/repos/ana-gh/ticket-service/commits/main/check-runs?per_page=100";
const CHECK_RUNS_BODY: &str = r#"{"total_count": 1, "check_runs": [{
    "id": 1, "name": "lambdaria / stage-1", "conclusion": "success",
    "head_sha": "abc123", "started_at": "2026-12-20T10:00:00Z",
    "check_suite": {"id": 99}
}]}"#;
const WORKFLOW_RUNS_PATH: &str =
    "/repos/ana-gh/ticket-service/actions/runs?head_sha=abc123&per_page=100";
const WORKFLOW_RUNS_BODY: &str = r#"{"total_count": 1, "workflow_runs": [{
    "id": 5, "check_suite_id": 99, "path": ".github/workflows/lambdaria.yml"
}]}"#;

/// A fake GitHub serving one project's three pages, and a client over it.
fn setup(remaining: u32, reset_at: u64) -> (FakeGitHub, GitHubClient<FakeGitHub>, Clock) {
    let fake = FakeGitHub::new(remaining, reset_at);
    fake.page(REPO_PATH, REPO_BODY, "\"repo-v1\"");
    fake.page(CHECK_RUNS_PATH, CHECK_RUNS_BODY, "\"runs-v1\"");
    fake.page(WORKFLOW_RUNS_PATH, WORKFLOW_RUNS_BODY, "\"wf-v1\"");
    let clock = Clock::manual(NOW);
    let github = GitHubClient::new(fake.clone(), clock.clone());
    (fake, github, clock)
}

/// One call outside a check.
async fn single_call(github: &GitHubClient<FakeGitHub>) {
    let mut permit = github.reserve(1).unwrap();
    github
        .repo(&mut permit, "ana-gh", "ticket-service")
        .await
        .unwrap();
}

/// The three calls of one check, all through the same permit.
async fn run_check(
    github: &GitHubClient<FakeGitHub>,
    permit: &mut lambdaria_server::build::github::Permit,
) {
    let repo = github
        .repo(permit, "ana-gh", "ticket-service")
        .await
        .unwrap();
    github
        .check_runs(permit, "ana-gh", "ticket-service", &repo.default_branch)
        .await
        .unwrap();
    github
        .workflow_runs(permit, "ana-gh", "ticket-service", "abc123")
        .await
        .unwrap();
}

#[tokio::test(start_paused = true)]
async fn reserve_of_ten_is_never_spent() {
    let (fake, github, _clock) = setup(HOURLY_LIMIT, NOW + 3_600);
    // A burst of checks from many accounts: each takes three calls, and
    // the guard lets in only those it can finish above the reserve.
    let mut checks = 0;
    for account in 1..=100 {
        if let Ok(mut permit) = github.begin_check(account, CALLS_PER_CHECK) {
            run_check(&github, &mut permit).await;
            checks += 1;
        }
    }
    // 60, 57, …, 15 each cover a check (15 - 10 >= 3); 12 does not.
    assert_eq!(checks, 16);
    assert_eq!(fake.call_count(), 48);
    // Single calls take the budget down to the reserve, and no further.
    while let Ok(mut permit) = github.reserve(1) {
        github
            .repo(&mut permit, "ana-gh", "ticket-service")
            .await
            .unwrap();
    }
    assert_eq!(fake.call_count(), 50);
    assert_eq!(fake.remaining(), RESERVE);
    assert_eq!(github.budget(), RESERVE);
    assert!(matches!(
        github.reserve(1),
        Err(GitHubError::GitHubBusy { .. })
    ));
    assert_eq!(fake.call_count(), 50, "a refused call never reaches GitHub");
}

#[tokio::test(start_paused = true)]
async fn busy_names_reset_time() {
    let reset_at = NOW + 1_800;
    let (fake, github, _clock) = setup(RESERVE + 1, reset_at);
    let mut permit = github.reserve(1).unwrap();
    github
        .repo(&mut permit, "ana-gh", "ticket-service")
        .await
        .unwrap();
    drop(permit);
    assert_eq!(github.budget(), RESERVE);
    // The answer named the end of GitHub's hour: the refusals repeat it.
    assert_eq!(
        github.reserve(1).err(),
        Some(GitHubError::GitHubBusy { retry_at: reset_at })
    );
    assert_eq!(
        github.begin_check(1, CALLS_PER_CHECK).err(),
        Some(GitHubError::GitHubBusy { retry_at: reset_at })
    );
    assert_eq!(fake.call_count(), 1);
}

#[tokio::test(start_paused = true)]
async fn check_refused_when_budget_cannot_cover_it() {
    let reset_at = NOW + 3_600;
    let (fake, github, _clock) = setup(RESERVE + CALLS_PER_CHECK + 1, reset_at);
    // The guard starts at 60 and learns GitHub's real count from the
    // first answer.
    single_call(&github).await;
    assert_eq!(github.budget(), RESERVE + CALLS_PER_CHECK);

    // 13 left: one check fits exactly, and holds its three calls.
    let mut permit = github.begin_check(1, CALLS_PER_CHECK).unwrap();
    assert_eq!(permit.left(), CALLS_PER_CHECK);
    // Meanwhile nothing else may take them: not a single call, not a
    // second check.
    assert!(matches!(
        github.reserve(1),
        Err(GitHubError::GitHubBusy { .. })
    ));
    assert!(matches!(
        github.begin_check(2, CALLS_PER_CHECK),
        Err(GitHubError::GitHubBusy { .. })
    ));
    // So the check never stops halfway.
    run_check(&github, &mut permit).await;
    assert_eq!(permit.left(), 0);
    assert_eq!(
        github
            .repo(&mut permit, "ana-gh", "ticket-service")
            .await
            .err(),
        Some(GitHubError::NoCallsLeft)
    );
    drop(permit);
    assert_eq!(fake.call_count(), 4);
    assert_eq!(github.budget(), RESERVE);

    // 12 left: one call above the reserve is allowed, a check is not.
    let (fake, github, _clock) = setup(RESERVE + CALLS_PER_CHECK, reset_at);
    single_call(&github).await;
    assert_eq!(github.budget(), RESERVE + 2);
    assert_eq!(
        github.begin_check(1, CALLS_PER_CHECK).err(),
        Some(GitHubError::GitHubBusy { retry_at: reset_at })
    );
    assert_eq!(fake.call_count(), 1);
    // An unused permit gives its calls back when dropped.
    let permit = github.reserve(2).unwrap();
    assert_eq!(github.budget(), RESERVE);
    drop(permit);
    assert_eq!(github.budget(), RESERVE + 2);
}

#[tokio::test(start_paused = true)]
async fn one_check_per_account_per_two_minutes() {
    let (_fake, github, clock) = setup(HOURLY_LIMIT, NOW + 3_600);
    drop(github.begin_check(1, CALLS_PER_CHECK).unwrap());
    // Account 1 waits until two minutes after its check; account 2 does not.
    assert_eq!(
        github.begin_check(1, CALLS_PER_CHECK).err(),
        Some(GitHubError::TooSoon {
            retry_at: NOW + 120
        })
    );
    drop(github.begin_check(2, CALLS_PER_CHECK).unwrap());

    // Book ch. 11 (a paused clock): `start_paused` stops Tokio's clock, so
    // `advance` moves it by exactly the time asked, with no real waiting.
    // The wall clock (for the shown time) is moved by hand alongside.
    tokio::time::advance(Duration::from_secs(119)).await;
    clock.advance(119);
    assert_eq!(
        github.begin_check(1, CALLS_PER_CHECK).err(),
        Some(GitHubError::TooSoon {
            retry_at: NOW + 120
        })
    );
    tokio::time::advance(Duration::from_secs(1)).await;
    clock.advance(1);
    assert!(github.begin_check(1, CALLS_PER_CHECK).is_ok());
}

#[tokio::test(start_paused = true)]
async fn etag_sent_and_304_reuses_cache() {
    let (fake, github, _clock) = setup(HOURLY_LIMIT, NOW + 3_600);
    let mut permit = github.reserve(2).unwrap();
    let first = github
        .repo(&mut permit, "ana-gh", "ticket-service")
        .await
        .unwrap();
    let second = github
        .repo(&mut permit, "ana-gh", "ticket-service")
        .await
        .unwrap();
    assert_eq!(
        fake.calls(),
        vec![
            Call {
                path: REPO_PATH.to_string(),
                etag: None
            },
            Call {
                path: REPO_PATH.to_string(),
                etag: Some("\"repo-v1\"".to_string())
            },
        ]
    );
    // The fake answered the second call with an empty `304`; the parsed
    // repository came from the cache.
    assert_eq!(first, second);
    assert_eq!(second.owner_id, 777);
    assert_eq!(
        second.template.as_deref(),
        Some("lambdaria/lambdaria-project-rust")
    );
    // A `304` still costs a call (measured, ADR 042): the guard took the
    // count from the answer, not from a guess.
    assert_eq!(fake.remaining(), HOURLY_LIMIT - 2);
    assert_eq!(github.budget(), HOURLY_LIMIT - 2);
}

/// Within the same hour, a `304` whose `X-RateLimit-Remaining` is below
/// the guard's own count wins (ADR 042): something else on the server's IP
/// spent calls the guard never saw, and the empty `304` body must not hide
/// that.
#[tokio::test(start_paused = true)]
async fn not_modified_with_lower_remaining_lowers_the_budget() {
    let (fake, github, _clock) = setup(50, NOW + 3_600);
    single_call(&github).await;
    // GitHub's 49 after the first call, minus nothing held.
    assert_eq!(github.budget(), 49);

    // Another program on the same IP spends 29 calls; same hour, same
    // reset time.
    fake.set_budget(20, NOW + 3_600);
    single_call(&github).await;
    let last = fake.calls().pop().unwrap();
    assert_eq!(last.etag.as_deref(), Some("\"repo-v1\""), "a 304 was asked");
    // The guard counted 48 by itself; the `304` said 19, and 19 wins.
    assert_eq!(fake.remaining(), 19);
    assert_eq!(github.budget(), 19);
}

#[test]
fn cache_is_bounded() {
    let mut cache = EtagCache::new(MAX_CACHED_URLS);
    for i in 0..=MAX_CACHED_URLS {
        cache.insert(format!("/repos/o/r{i}"), format!("\"e{i}\""), vec![b'x']);
    }
    assert_eq!(cache.len(), MAX_CACHED_URLS);
    // The oldest URL went first; the rest are kept.
    assert_eq!(cache.etag("/repos/o/r0"), None);
    assert_eq!(cache.etag("/repos/o/r1"), Some("\"e1\""));
    assert_eq!(
        cache.etag(&format!("/repos/o/r{MAX_CACHED_URLS}")),
        Some(format!("\"e{MAX_CACHED_URLS}\"").as_str())
    );
    // Storing a URL again makes it the newest, so it is not the next to go.
    cache.insert("/repos/o/r1".to_string(), "\"e1b\"".to_string(), vec![]);
    cache.insert("/repos/o/new".to_string(), "\"n\"".to_string(), vec![]);
    assert_eq!(cache.etag("/repos/o/r1"), Some("\"e1b\""));
    assert_eq!(cache.etag("/repos/o/r2"), None);
    assert_eq!(cache.len(), MAX_CACHED_URLS);
}

#[tokio::test(start_paused = true)]
async fn budget_resets_after_reset_time() {
    let (fake, github, clock) = setup(RESERVE + 1, NOW + 600);
    let mut permit = github.reserve(1).unwrap();
    github
        .repo(&mut permit, "ana-gh", "ticket-service")
        .await
        .unwrap();
    drop(permit);
    assert!(github.reserve(1).is_err());

    tokio::time::advance(Duration::from_secs(599)).await;
    clock.advance(599);
    assert!(github.reserve(1).is_err());
    tokio::time::advance(Duration::from_secs(1)).await;
    clock.advance(1);
    // GitHub's hour is over: the budget is 60 again, with no call made.
    assert_eq!(github.budget(), HOURLY_LIMIT);
    assert_eq!(fake.call_count(), 1);

    fake.set_budget(HOURLY_LIMIT, NOW + 600 + 3_600);
    let mut permit = github.begin_check(1, CALLS_PER_CHECK).unwrap();
    run_check(&github, &mut permit).await;
    drop(permit);
    assert_eq!(github.budget(), HOURLY_LIMIT - 3);
    assert_eq!(fake.remaining(), HOURLY_LIMIT - 3);
}

/// A mock of GitHub's `GET /repos/{owner}/{repo}` on 127.0.0.1. It answers
/// `304` when the `If-None-Match` matches, and `400` unless the request
/// carries GitHub's JSON media type and a `User-Agent`.
async fn spawn_mock_api() -> String {
    async fn repo(headers: HeaderMap) -> Response {
        let accept = headers.get(header::ACCEPT).and_then(|v| v.to_str().ok());
        if accept != Some("application/vnd.github+json")
            || !headers.contains_key(header::USER_AGENT)
        {
            return StatusCode::BAD_REQUEST.into_response();
        }
        let limits = [
            (header::ETAG.as_str(), "\"mock-v1\""),
            ("x-ratelimit-remaining", "42"),
            ("x-ratelimit-reset", "1800003600"),
        ];
        let sent = headers
            .get(header::IF_NONE_MATCH)
            .and_then(|v| v.to_str().ok());
        if sent == Some("\"mock-v1\"") {
            return (StatusCode::NOT_MODIFIED, limits).into_response();
        }
        let body: serde_json::Value = serde_json::from_str(REPO_BODY).unwrap();
        (limits, Json(body)).into_response()
    }
    let mock = Router::new().route("/repos/ana-gh/ticket-service", get(repo));
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(listener, mock).await.unwrap() });
    format!("http://{addr}")
}

#[tokio::test]
async fn real_reader_against_mock_server() {
    let base_url = spawn_mock_api().await;
    let reader = HttpGitHubReader::new(&base_url);

    let answer = reader.get(REPO_PATH, None).await.unwrap();
    assert_eq!(answer.status, 200);
    assert_eq!(answer.etag.as_deref(), Some("\"mock-v1\""));
    assert_eq!(answer.remaining, Some(42));
    assert_eq!(answer.reset_at, Some(1_800_003_600));
    assert!(!answer.body.is_empty());

    // The mock answers `304` only when the ETag came back in
    // `If-None-Match`.
    let answer = reader.get(REPO_PATH, Some("\"mock-v1\"")).await.unwrap();
    assert_eq!(answer.status, 304);
    assert!(answer.body.is_empty());
    assert_eq!(answer.remaining, Some(42));

    // The typed call on top parses the answer, then reuses it on a `304`.
    let github = GitHubClient::new(reader, Clock::manual(NOW));
    let mut permit = github.reserve(2).unwrap();
    let first = github
        .repo(&mut permit, "ana-gh", "ticket-service")
        .await
        .unwrap();
    let second = github
        .repo(&mut permit, "ana-gh", "ticket-service")
        .await
        .unwrap();
    assert_eq!(first, second);
    assert_eq!(first.id, 4242);
    assert_eq!(first.default_branch, "main");
    assert!(!first.private);
    // The first answer said 42 while the permit still held one unstarted
    // call, so 41 are free; the mock's count never moves, ours does.
    assert_eq!(github.budget(), 41);

    // A path GitHub does not know is `NotFound`, not a crash.
    let missing = github
        .repo(&mut github.reserve(1).unwrap(), "ana-gh", "gone")
        .await;
    assert_eq!(missing.err(), Some(GitHubError::NotFound));
}

#[tokio::test]
async fn login_still_works_after_client_move() {
    // The OAuth exchange now goes through the shared `http_client`; the
    // same mock as `tests/it/auth.rs` still signs Alice in.
    let mock = support::spawn_mock_github().await;
    let provider = GitHubProvider::new(support::github(mock));
    let user = provider.exchange("code-alice").await.unwrap();
    assert_eq!((user.id, user.login.as_str()), (101, "alice"));
    assert!(provider.exchange("made-up-code").await.is_err());
    assert!(provider.exchange("boom").await.is_err());
}
