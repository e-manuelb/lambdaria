//! The routes' time limit in the database: with a table locked, a request
//! ends in an error, stores nothing and gives its connection back.
//!
//! The panel's own are in `moderation/deadlines.rs`, the export's in
//! `privacy.rs`. The tests need a PostgreSQL through `DATABASE_URL`, as in
//! `tests/it/chat.rs`; each gets a fresh database with the migrations applied.

use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::time::{Duration, Instant};

use axum::Router;
use axum::body::{Body, to_bytes};
use axum::http::{Request, StatusCode, header};
use axum::response::Response;
use lambdaria_server::config::Allowlist;
use lambdaria_server::content::store::Catalog;
use lambdaria_server::receipt::{self, ReceiptKey};
use lambdaria_server::restore::{Replayed, replay_deletions};
use lambdaria_server::{Settings, app_with, progress};
use lambdaria_shared::content::{BossId, MasterId};
use lambdaria_shared::moderation::SanctionLength;
use lambdaria_shared::protocol::Lang;
use lambdaria_shared::study::ReceiptKind;
use serde_json::{Value, json};
use sqlx::PgPool;
use tokio::net::TcpListener;
use tower::ServiceExt;

use crate::support::build::{
    LAMBDARIA_WORKFLOW, RUST_TEMPLATE, Run, account, catalog, get, serve_ci, serve_repo,
    server_over,
};
use crate::support::chat::{CLIENT_ORIGIN, join, settings};
use crate::support::github::FakeGitHub;
use crate::support::locks::{connection, lock_table, pool_locking, pool_of, until_blocked};
use crate::support::moderation::mute;
use crate::support::{github, spawn_mock_github};

/// Far above the 2 seconds a statement may wait, and above the 10 of the
/// deletion.
const LIMIT: Duration = Duration::from_secs(20);

/// Ana's GitHub id, which owns the repository.
const ANA: i64 = 5_001;

/// Every row the routes here can write.
async fn everything(pool: &PgPool) -> Value {
    sqlx::query_scalar(
        "SELECT jsonb_build_array(
             (SELECT jsonb_agg(to_jsonb(t) ORDER BY id) FROM accounts t),
             (SELECT jsonb_agg(to_jsonb(t) ORDER BY account_id) FROM auth_identities t),
             (SELECT jsonb_agg(to_jsonb(t) ORDER BY token_hash) FROM sessions t),
             (SELECT jsonb_agg(to_jsonb(t) ORDER BY handle) FROM mutes t),
             (SELECT jsonb_agg(to_jsonb(t) ORDER BY handle) FROM blocks t),
             (SELECT jsonb_agg(to_jsonb(t) ORDER BY id) FROM sanctions t),
             (SELECT jsonb_agg(to_jsonb(t) ORDER BY account_id) FROM account_deletions t),
             (SELECT jsonb_agg(to_jsonb(t) ORDER BY master_id) FROM progress_chapters t),
             (SELECT jsonb_agg(to_jsonb(t) ORDER BY id) FROM build_projects t),
             (SELECT jsonb_agg(to_jsonb(t) ORDER BY project_id, kind, item) FROM build_results t))",
    )
    .fetch_one(pool)
    .await
    .unwrap()
}

async fn run(pool: &PgPool, sql: &'static str, id: i64) {
    sqlx::query(sql).bind(id).execute(pool).await.unwrap();
}

/// A request that must be stopped by a lock.
struct Case<'a> {
    method: &'a str,
    uri: &'a str,
    body: Value,
    /// The table that is locked.
    table: &'static str,
    /// The lock comes when the request takes the pool's connection for this
    /// time. The session check is the first, so it gets through.
    turn: usize,
    /// The answer without the lock.
    done: StatusCode,
}

impl Case<'_> {
    async fn send(&self, app: &Router, cookie: &str) -> Response {
        let request = Request::builder()
            .method(self.method)
            .uri(self.uri)
            .header(header::ORIGIN, CLIENT_ORIGIN)
            .header(header::COOKIE, cookie)
            .body(Body::from(self.body.to_string()))
            .unwrap();
        app.clone().oneshot(request).await.unwrap()
    }
}

/// Sends the case with its lock, and again without it. Says what is wrong
/// when it waits for longer than [`LIMIT`], so that a test can name every
/// route that does.
async fn stopped(
    pool: &PgPool,
    catalog: &Arc<Catalog>,
    cookie: &str,
    case: Case<'_>,
) -> Option<String> {
    let name = format!("{} {} with {} locked", case.method, case.uri, case.table);
    let (small, late) = pool_locking(pool, case.table);
    let app = server_on(&small, catalog).await;
    let first = connection(&small).await;
    let before = everything(pool).await;

    late.taken.store(0, Ordering::SeqCst);
    late.at.store(case.turn, Ordering::SeqCst);
    let Ok(answer) = tokio::time::timeout(LIMIT, case.send(&app, cookie)).await else {
        late.release().await;
        small.close().await;
        return Some(format!("still waiting: {name}"));
    };
    assert_eq!(answer.status(), StatusCode::INTERNAL_SERVER_ERROR, "{name}");
    assert!(!answer.headers().contains_key(header::SET_COOKIE), "{name}");
    let body = to_bytes(answer.into_body(), 1 << 20).await.unwrap();
    assert!(body.is_empty(), "{name}");
    let taken = late.taken.load(Ordering::SeqCst);
    assert_eq!(taken, case.turn, "stopped somewhere else: {name}");
    // The same connection, and nothing of the limit left on it.
    assert_eq!(connection(&small).await, first, "{name}");
    late.release().await;
    assert_eq!(everything(pool).await, before, "{name}");

    // A new server: the old one lets an account check its CI only every so
    // often, whatever came of it.
    let app = server_on(&small, catalog).await;
    assert_eq!(case.send(&app, cookie).await.status(), case.done, "{name}");
    small.close().await;
    None
}

/// A server on `small`, and a GitHub with Ana's repository and its CI.
async fn server_on(small: &PgPool, catalog: &Arc<Catalog>) -> Router {
    let (app, fake) = server_over(small.clone(), catalog.clone()).await;
    serve_github(&fake);
    app
}

fn serve_github(fake: &FakeGitHub) {
    serve_repo(fake, "octo", "tickets", ANA, false, Some(RUST_TEMPLATE));
    let passed = Run {
        name: "lambdaria / stage-0",
        conclusion: "success",
        suite: 7,
    };
    let sha = "c0ffee0000000000000000000000000000000001";
    serve_ci(
        fake,
        "octo",
        "tickets",
        sha,
        &[passed],
        &[(7, LAMBDARIA_WORKFLOW)],
    );
}

/// The routes about the account itself.
#[sqlx::test]
async fn account_routes_do_not_wait_for_a_lock_without_end(pool: PgPool) {
    let catalog = catalog(&pool).await;
    let (ana, cookie) = account(&pool, "ana", ANA).await;
    let (bia, _) = account(&pool, "bia", 5_002).await;
    let sanction = mute(&pool, ana, SanctionLength::Hour1).await;
    let handle: String = sqlx::query_scalar(
        "INSERT INTO blocks (blocker_id, blocked_id) VALUES ($1, $2) RETURNING handle::text",
    )
    .bind(ana)
    .bind(bia)
    .fetch_one(&pool)
    .await
    .unwrap();
    let remove = format!("/me/blocks/{handle}/remove");
    let key = ReceiptKey::load_or_create(&pool).await.unwrap();
    let chapter = ReceiptKind::Chapter {
        master: MasterId::new("round-trip-time").unwrap(),
        chapter: 1,
        extra: false,
    };
    let receipt = receipt::issue(&key, chapter, receipt::now_secs());

    let mut wrong = Vec::new();
    for case in [
        Case {
            method: "POST",
            uri: "/me/appeal",
            body: json!({"sanction": sanction, "text": "It was a quote."}),
            table: "sanctions",
            turn: 2,
            done: StatusCode::NO_CONTENT,
        },
        Case {
            method: "GET",
            uri: "/me/blocks",
            body: Value::Null,
            table: "blocks",
            turn: 2,
            done: StatusCode::OK,
        },
        // The second of its two deletes.
        Case {
            method: "POST",
            uri: &remove,
            body: Value::Null,
            table: "blocks",
            turn: 2,
            done: StatusCode::NO_CONTENT,
        },
        // The receipts' key comes between the session and the progress.
        Case {
            method: "POST",
            uri: "/me/progress/claim",
            body: json!({"receipts": [receipt]}),
            table: "progress_chapters",
            turn: 3,
            done: StatusCode::OK,
        },
        // It looks at no account. Last, as it ends the session.
        Case {
            method: "POST",
            uri: "/auth/logout",
            body: Value::Null,
            table: "sessions",
            turn: 1,
            done: StatusCode::NO_CONTENT,
        },
    ] {
        wrong.extend(stopped(&pool, &catalog, &cookie, case).await);
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// Ana's project, for the routes that need one.
const PROJECT: &str = "INSERT INTO build_projects
                           (account_id, track, repo_id, full_name, default_branch)
                       VALUES ($1, 'rust', 4242, 'octo/tickets', 'main')";
/// Its stage 0 passed, so its incident may be offered.
const STAGE_0: &str = "INSERT INTO build_results (project_id, kind, item, status, commit_sha)
                       SELECT id, 'stage', '0', 'passed', 'aaa'
                       FROM build_projects WHERE account_id = $1";

async fn beat_the_boss(pool: &PgPool, account: i64) {
    let boss = BossId::new("lag-wraith").unwrap();
    progress::save_victory(pool, account, &boss).await.unwrap();
}

/// `POST /me/build/link` at each of its own queries. The third one is after
/// the call to GitHub.
#[sqlx::test]
async fn linking_does_not_wait_for_a_lock_without_end(pool: PgPool) {
    let catalog = catalog(&pool).await;
    let (ana, cookie) = account(&pool, "ana", ANA).await;
    let mut wrong = Vec::new();
    for (table, turn) in [
        ("build_projects", 2),
        ("auth_identities", 3),
        ("build_projects", 4),
    ] {
        let case = Case {
            method: "POST",
            uri: "/me/build/link",
            body: json!({"track": "rust", "url": "https://github.com/octo/tickets"}),
            table,
            turn,
            done: StatusCode::OK,
        };
        wrong.extend(stopped(&pool, &catalog, &cookie, case).await);
        // For the next one there is no project again.
        run(
            &pool,
            "DELETE FROM build_projects WHERE account_id = $1",
            ana,
        )
        .await;
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// The project screen and what changes a project.
#[sqlx::test]
async fn build_routes_do_not_wait_for_a_lock_without_end(pool: PgPool) {
    let catalog = catalog(&pool).await;
    let (ana, cookie) = account(&pool, "ana", ANA).await;
    beat_the_boss(&pool, ana).await;
    run(&pool, PROJECT, ana).await;
    run(&pool, STAGE_0, ana).await;
    let track = json!({"track": "rust"});

    let mut wrong = Vec::new();
    for (method, uri, body, table, turn, done) in [
        ("GET", "/me/build", Value::Null, "boss_victories", 2, 200),
        ("GET", "/me/build", Value::Null, "build_projects", 3, 200),
        ("GET", "/me/build", Value::Null, "build_results", 4, 200),
        // Where it saves what GitHub said.
        (
            "POST",
            "/me/build/check",
            track.clone(),
            "build_results",
            4,
            200,
        ),
        // Where it stores the offer.
        (
            "POST",
            "/me/build/incident/offer",
            json!({"track": "rust", "id": "slow-database"}),
            "build_results",
            5,
            200,
        ),
        (
            "POST",
            "/me/build/visibility",
            json!({"track": "rust", "show": true}),
            "build_projects",
            2,
            204,
        ),
        // Last, as it removes the project.
        ("POST", "/me/build/unlink", track, "build_projects", 2, 204),
    ] {
        let case = Case {
            method,
            uri,
            body,
            table,
            turn,
            done: StatusCode::from_u16(done).unwrap(),
        };
        wrong.extend(stopped(&pool, &catalog, &cookie, case).await);
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// The public profile has no session check, and its player must be online,
/// so the lock is there from the start.
#[sqlx::test]
async fn build_profile_does_not_wait_for_a_lock_without_end(pool: PgPool) {
    let catalog = catalog(&pool).await;
    let (ana, cookie) = account(&pool, "ana", ANA).await;
    run(&pool, PROJECT, ana).await;
    let small = pool_of(&pool, 1);
    let app = server_on(&small, &catalog).await;
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let served = app.clone();
    let server = tokio::spawn(async move { axum::serve(listener, served).await.unwrap() });
    let player = join(addr, Some(&cookie), Lang::En).await;
    let uri = format!("/build/profile/{}", player.id.0);
    let first = connection(&small).await;

    let mut wrong = Vec::new();
    for table in ["build_projects", "build_results"] {
        let held = lock_table(&pool, table).await;
        match tokio::time::timeout(LIMIT, get(&app, None, &uri)).await {
            Ok(answer) => {
                let failed = (StatusCode::INTERNAL_SERVER_ERROR, Value::Null);
                assert_eq!(answer, failed, "{table}");
                assert_eq!(connection(&small).await, first, "{table}");
            }
            Err(_) => wrong.push(table),
        }
        held.rollback().await.unwrap();
        assert_eq!(get(&app, None, &uri).await.0, StatusCode::OK, "{table}");
    }
    assert!(wrong.is_empty(), "still waiting: {wrong:?}");
    drop(player);
    server.abort();
    small.close().await;
}

/// The whole GitHub login with `code`; returns the callback's answer.
async fn log_in(app: &Router, code: &str) -> Response {
    let visit = async |uri: &str, cookie: &str| {
        let request = Request::get(uri)
            .header(header::COOKIE, cookie)
            .body(Body::empty())
            .unwrap();
        app.clone().oneshot(request).await.unwrap()
    };
    let start = visit("/auth/github/start?age=1&lang=pt", "").await;
    let text = |name: header::HeaderName| start.headers()[name].to_str().unwrap();
    let state = text(header::LOCATION).split("state=").nth(1).unwrap();
    let cookie = text(header::SET_COOKIE).split(';').next().unwrap();
    visit(
        &format!("/auth/github/callback?code={code}&state={state}"),
        cookie,
    )
    .await
}

fn where_to(answer: &Response) -> &str {
    answer.headers()[header::LOCATION].to_str().unwrap()
}

/// A login that fails leaves nothing: no account, no identity, no session,
/// and no new name on a known account. One of a banned user, which writes
/// nothing either, is in `ban.rs`.
#[sqlx::test]
async fn login_does_not_wait_for_a_lock_without_end(pool: PgPool) {
    let small = pool_of(&pool, 1);
    let settings = Settings {
        // The mock's Alice.
        login_allowlist: Allowlist::Ids([101].into()),
        github: Some(github(spawn_mock_github().await)),
        ..settings()
    };
    let app = app_with(settings, Some(small.clone()));
    let first = connection(&small).await;

    let mut wrong = Vec::new();
    // A new account first. The second code is Alice too, under a new name.
    for (code, tables) in [
        ("code-alice", ["accounts", "sanctions", "sessions"]),
        (
            "code-alice-renamed",
            ["auth_identities", "accounts", "sessions"],
        ),
    ] {
        for table in tables {
            let before = everything(&pool).await;
            let held = lock_table(&pool, table).await;
            match tokio::time::timeout(LIMIT, log_in(&app, code)).await {
                Ok(answer) => {
                    let failed = format!("{CLIENT_ORIGIN}/?login=failed");
                    assert_eq!(where_to(&answer), failed, "{code}, {table}");
                    // The same connection: the statement's own limit ended
                    // it, not the one that closes the connection.
                    if connection(&small).await != first {
                        wrong.push(format!("{code} lost its connection to {table}"));
                    }
                }
                Err(_) => wrong.push(format!("{code} still waits for {table}")),
            }
            held.rollback().await.unwrap();
            if everything(&pool).await != before {
                wrong.push(format!("{code} left something with {table} locked"));
            }
        }
        let answer = log_in(&app, code).await;
        assert_eq!(where_to(&answer), format!("{CLIENT_ORIGIN}/"), "{code}");
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
    small.close().await;
}

/// The deletion has more time than the other routes, and an end. The replay
/// after a restored backup, which no player waits for, has none.
#[sqlx::test]
async fn deletion_ends_and_its_replay_waits(pool: PgPool) {
    let (ana, cookie) = account(&pool, "ana", ANA).await;
    let (bia, _) = account(&pool, "bia", 5_002).await;
    let muted = mute(&pool, ana, SanctionLength::Hour1).await;
    run(
        &pool,
        "UPDATE sanctions SET appealed_at = now(), appeal_text = 'Sorry.' WHERE id = $1",
        muted,
    )
    .await;
    let now: String = sqlx::query_scalar("SELECT now()::text")
        .fetch_one(&pool)
        .await
        .unwrap();
    let ana_rows = async || -> Value {
        sqlx::query_scalar(
            "SELECT jsonb_build_array(
                 (SELECT to_jsonb(t) FROM accounts t WHERE id = $1),
                 (SELECT jsonb_agg(to_jsonb(t)) FROM auth_identities t WHERE account_id = $1),
                 (SELECT jsonb_agg(to_jsonb(t)) FROM sessions t WHERE account_id = $1),
                 (SELECT jsonb_agg(to_jsonb(t)) FROM sanctions t WHERE account_id = $1),
                 (SELECT to_jsonb(t) FROM account_deletions t WHERE account_id = $1))",
        )
        .bind(ana)
        .fetch_one(&pool)
        .await
        .unwrap()
    };
    let before = ana_rows().await;
    let small = pool_of(&pool, 1);
    let app = app_with(settings(), Some(small.clone()));
    let first = connection(&small).await;

    // The last table both read. By then the text of the appeal is gone, if
    // the deletion were to stay half done.
    let held = lock_table(&pool, "mod_actions").await;
    let replay = tokio::spawn({
        let pool = pool.clone();
        async move { replay_deletions(&pool, &format!("{bia},{now}")).await }
    });
    until_blocked(&pool, "SELECT id FROM mod_actions").await;
    let case = Case {
        method: "POST",
        uri: "/me/delete",
        body: json!({"confirm": true}),
        table: "mod_actions",
        turn: 2,
        done: StatusCode::NO_CONTENT,
    };
    let asked = Instant::now();
    let answer = tokio::time::timeout(LIMIT, case.send(&app, &cookie))
        .await
        .expect("the deletion is given up");
    assert_eq!(answer.status(), StatusCode::INTERNAL_SERVER_ERROR);
    assert!(!answer.headers().contains_key(header::SET_COOKIE));
    assert!(asked.elapsed() > Duration::from_secs(5), "more than others");
    assert_eq!(connection(&small).await, first);
    // It has waited for longer than the deletion could.
    assert!(!replay.is_finished(), "the replay was given up");
    held.rollback().await.unwrap();
    assert_eq!(ana_rows().await, before);
    let replayed = replay.await.unwrap().unwrap();
    let both = Replayed {
        listed: 1,
        deleted: 1,
    };
    assert_eq!(replayed, both);

    assert_eq!(case.send(&app, &cookie).await.status(), case.done);
    small.close().await;
}
