//! Helpers for the build route tests (M4.5 Task 7): a server with the
//! project fixture and a `FakeGitHub` behind its reader, accounts as the
//! login makes them, scripted repositories and CI, and plain HTTP calls.

use std::sync::Arc;
use std::time::Duration;

use axum::Router;
use axum::body::{Body, to_bytes};
use axum::http::{Request, StatusCode, header};
use lambdaria_content::bundle;
use lambdaria_content::cross::QuizOnly;
use lambdaria_content::lesson;
use lambdaria_server::auth::session::{self, COOKIE_NAME};
use lambdaria_server::clock::Clock;
use lambdaria_server::content::import;
use lambdaria_server::content::store::{Catalog, ContentStore};
use lambdaria_server::{Settings, app_with_content};
use lambdaria_shared::account::TERMS_VERSION;
use serde_json::{Value, json};
use sqlx::PgPool;
use tower::ServiceExt;

use super::chat::CLIENT_ORIGIN;
use super::github::FakeGitHub;

/// The wall clock every build test starts at (Unix seconds).
pub const NOW: u64 = 1_800_000_000;
/// When GitHub's hour ends in the tests: half an hour after [`NOW`].
pub const RESET: u64 = NOW + 1_800;
/// The Rust track's template, as the fixture's `project.toml` names it.
pub const RUST_TEMPLATE: &str = "lambdaria/lambdaria-project-rust";
/// The workflow file every stage check run must come from.
pub const LAMBDARIA_WORKFLOW: &str = ".github/workflows/lambdaria.yml";

/// The project fixture (core, Rust with a `project.toml`, and Java,
/// Kotlin, Python and JS/TS without one) with the quiz fixture, whose
/// boss `lag-wraith` guards the island stage 0 follows, and the incidents
/// of the `content` fixture: `slow-database` (stage 0) and `retry-storm`
/// (stage 3).
pub async fn catalog(pool: &PgPool) -> Arc<Catalog> {
    let fixtures = super::content::fixtures();
    let quiz = fixtures.join("quiz");
    let mut bundle = bundle::build(
        &fixtures.join("rust-project"),
        Some(&quiz),
        None,
        QuizOnly::Skip,
    )
    .expect("the project fixture builds");
    bundle.incidents = lesson::load_tree(&fixtures.join("content"))
        .expect("the content fixture loads")
        .incidents;
    import::import(pool, &bundle)
        .await
        .expect("the project fixture imports");
    ContentStore::load_active(pool)
        .await
        .expect("the catalog loads")
}

/// A server router over `pool` with the project catalog, and the fake
/// GitHub its reader talks to (a full hour of 60 calls, ending at
/// [`RESET`]). The tests call the router with `oneshot`; clones share
/// the state, the rate guard included.
pub async fn server(pool: &PgPool) -> (Router, FakeGitHub) {
    server_with(pool, pool.clone()).await
}

/// [`server`], with `server_pool` as the router's pool: a test that also
/// serves the router on a socket passes `support::server_pool(&pool)`.
pub async fn server_with(pool: &PgPool, server_pool: PgPool) -> (Router, FakeGitHub) {
    server_over(server_pool, catalog(pool).await).await
}

/// [`server_with`], over a catalog already loaded.
pub async fn server_over(server_pool: PgPool, catalog: Arc<Catalog>) -> (Router, FakeGitHub) {
    let fake = FakeGitHub::new(60, RESET);
    let api = fake.serve().await;
    let settings = Settings {
        client_origin: Some(CLIENT_ORIGIN.to_string()),
        github_api_url: format!("http://{api}"),
        clock: Clock::manual(NOW),
        new_account_chat_wait: Duration::ZERO,
        new_account_needs_lesson: false,
        ..Settings::default()
    };
    let app = app_with_content(settings, Some(server_pool), Some(catalog));
    (app, fake)
}

/// An account with a finished profile whose GitHub identity has the
/// numeric id `github_id`, and the cookie of a new session.
///
/// A dev-login account (`/auth/dev`, ADR 023) is the same with a negative
/// id (`FakeProvider::id_of`): GitHub ids are positive, so it never
/// matches a real owner; a test's `FakeGitHub` may still serve a
/// repository with that owner id.
pub async fn account(pool: &PgPool, login: &str, github_id: i64) -> (i64, String) {
    account_with_id(pool, None, login, github_id).await
}

/// [`account`], with the account id chosen (`Some`) so a log test can
/// look for it.
pub async fn account_with_id(
    pool: &PgPool,
    id: Option<i64>,
    login: &str,
    github_id: i64,
) -> (i64, String) {
    let look =
        r#"{"hair":0,"hair_color":0,"skin":0,"shirt":0,"cap":false,"glasses":false,"beard":false}"#;
    let (id,): (i64,) = sqlx::query_as(
        "WITH account AS (
             INSERT INTO accounts (id, display_name, lang, track, look,
                                   age_confirmed_at, terms_version, terms_accepted_at,
                                   profile_done_at)
             OVERRIDING SYSTEM VALUE
             VALUES (COALESCE($4, nextval(pg_get_serial_sequence('accounts', 'id'))),
                     $2, 'en', 'rust', $3::jsonb, now(), $5, now(), now())
             RETURNING id
         )
         INSERT INTO auth_identities (account_id, provider, provider_user_id, login)
         SELECT id, 'github', $1::text, $2 FROM account
         RETURNING account_id",
    )
    .bind(github_id)
    .bind(login)
    .bind(look)
    .bind(id)
    .bind(TERMS_VERSION)
    .fetch_one(pool)
    .await
    .unwrap();
    let token = session::create(pool, id, Duration::from_secs(3_600))
        .await
        .unwrap();
    (id, format!("{COOKIE_NAME}={}", token.to_hex()))
}

/// `/repos/{owner}/{name}`.
pub fn repo_path(owner: &str, name: &str) -> String {
    format!("/repos/{owner}/{name}")
}

/// Serves repository `owner/name` (id 4242, default branch `main`) with
/// this owner id, visibility and template.
pub fn serve_repo(
    fake: &FakeGitHub,
    owner: &str,
    name: &str,
    owner_id: i64,
    private: bool,
    template: Option<&str>,
) {
    let body = json!({
        "id": 4242,
        "name": name,
        "full_name": format!("{owner}/{name}"),
        "private": private,
        "default_branch": "main",
        "owner": {"id": owner_id, "login": owner},
        "template_repository": template.map(|full_name| json!({"full_name": full_name})),
    });
    fake.page(&repo_path(owner, name), &body.to_string(), "\"repo-v1\"");
}

/// One check run: its name, its conclusion and its check suite.
pub struct Run<'a> {
    pub name: &'a str,
    pub conclusion: &'a str,
    pub suite: u64,
}

/// When every check run of [`serve_ci`] started.
pub const RUNS_STARTED_AT: &str = "2027-01-15T07:00:00Z";

/// Serves the CI of `main`'s head, commit `sha`: these check runs, and
/// the workflow runs that tell which file each suite comes from.
pub fn serve_ci(
    fake: &FakeGitHub,
    owner: &str,
    name: &str,
    sha: &str,
    runs: &[Run<'_>],
    workflows: &[(u64, &str)],
) {
    let check_runs: Vec<Value> = runs
        .iter()
        .enumerate()
        .map(|(i, run)| {
            json!({
                "id": i,
                "name": run.name,
                "conclusion": run.conclusion,
                "head_sha": sha,
                "started_at": RUNS_STARTED_AT,
                "check_suite": {"id": run.suite},
            })
        })
        .collect();
    let workflow_runs: Vec<Value> = workflows
        .iter()
        .map(|(suite, path)| json!({"id": suite, "check_suite_id": suite, "path": path}))
        .collect();
    let base = repo_path(owner, name);
    fake.page(
        &format!("{base}/commits/main/check-runs?per_page=100"),
        &json!({"total_count": runs.len(), "check_runs": check_runs}).to_string(),
        &format!("\"runs-{sha}\""),
    );
    fake.page(
        &format!("{base}/actions/runs?head_sha={sha}&per_page=100"),
        &json!({"total_count": workflows.len(), "workflow_runs": workflow_runs}).to_string(),
        &format!("\"wf-{sha}\""),
    );
}

/// `GET uri` with the cookie, if any; the status and the JSON body
/// (`null` when empty).
pub async fn get(app: &Router, cookie: Option<&str>, uri: &str) -> (StatusCode, Value) {
    let mut request = Request::get(uri).header(header::ORIGIN, CLIENT_ORIGIN);
    if let Some(cookie) = cookie {
        request = request.header(header::COOKIE, cookie);
    }
    send(app, request.body(Body::empty()).unwrap()).await
}

/// `POST uri` with a JSON body, from the client's origin.
pub async fn post(
    app: &Router,
    cookie: Option<&str>,
    uri: &str,
    body: Value,
) -> (StatusCode, Value) {
    post_from(app, Some(CLIENT_ORIGIN), cookie, uri, body).await
}

/// `POST uri` with a JSON body, from `origin` (none: not a browser).
pub async fn post_from(
    app: &Router,
    origin: Option<&str>,
    cookie: Option<&str>,
    uri: &str,
    body: Value,
) -> (StatusCode, Value) {
    let mut request = Request::post(uri).header(header::CONTENT_TYPE, "application/json");
    if let Some(origin) = origin {
        request = request.header(header::ORIGIN, origin);
    }
    if let Some(cookie) = cookie {
        request = request.header(header::COOKIE, cookie);
    }
    send(app, request.body(Body::from(body.to_string())).unwrap()).await
}

async fn send(app: &Router, request: Request<Body>) -> (StatusCode, Value) {
    let response = app.clone().oneshot(request).await.unwrap();
    let status = response.status();
    let bytes = to_bytes(response.into_body(), 1 << 20).await.unwrap();
    let body = if bytes.is_empty() {
        Value::Null
    } else {
        serde_json::from_slice(&bytes).unwrap_or_else(|_| {
            panic!(
                "not JSON (HTTP {status}): {}",
                String::from_utf8_lossy(&bytes)
            )
        })
    };
    (status, body)
}

/// Links `owner/name` for the Rust track; panics unless it is linked.
pub async fn link_rust(app: &Router, cookie: &str, owner: &str, name: &str) -> Value {
    let (status, body) = post(
        app,
        Some(cookie),
        "/me/build/link",
        json!({"track": "rust", "url": format!("https://github.com/{owner}/{name}")}),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    body
}

/// The state of stage `n` in a `ProjectView` (JSON).
pub fn stage(project: &Value, n: u64) -> &Value {
    project["stages"]
        .as_array()
        .unwrap()
        .iter()
        .find(|stage| stage["n"] == n)
        .unwrap_or_else(|| panic!("no stage {n} in {project}"))
}
