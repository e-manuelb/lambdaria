//! Progress in the lessons (M3 Task 9, ADR 031): stored per account, sent
//! as a `Progress` snapshot after each `Welcome`, exported with the other
//! personal data and deleted with the account (ADR 028).
//!
//! The tests need a PostgreSQL through `DATABASE_URL`, as in
//! `tests/chat.rs`; each gets a fresh database with the migrations applied.

use axum::Router;
use axum::body::Body;
use axum::http::{Request, StatusCode, header};
use lambdaria_server::clock::Clock;
use lambdaria_server::{app_with, progress};
use lambdaria_shared::content::{BossId, MasterId};
use lambdaria_shared::progress::{ChapterProgress, Progress, ProgressView};
use lambdaria_shared::protocol::{Lang, ServerMsg};
use sqlx::PgPool;
use std::time::Duration;
use tower::ServiceExt;

mod support;

use support::chat::{CLIENT_ORIGIN, account, connect, next_msg, settings, spawn_server};

/// The first review of a master finished now, by the system clock.
fn first_review() -> Option<progress::FirstReview> {
    Some(progress::FirstReview {
        now: Clock::System.now_secs(),
        day: Duration::from_secs(86_400),
    })
}

fn m(id: &str) -> MasterId {
    MasterId::new(id).unwrap()
}

fn b(id: &str) -> BossId {
    BossId::new(id).unwrap()
}

fn chapters(required_done: u8, extra_done: bool) -> ChapterProgress {
    ChapterProgress {
        required_done,
        extra_done,
    }
}

/// Stores two masters (one done) and one boss victory for `account`.
async fn seed(pool: &PgPool, account: i64) {
    progress::save_chapters(
        pool,
        account,
        &m("round-trip-time"),
        chapters(3, true),
        first_review(),
    )
    .await
    .unwrap();
    progress::save_chapters(pool, account, &m("dns"), chapters(1, false), None)
        .await
        .unwrap();
    progress::save_victory(pool, account, &b("networking-boss"))
        .await
        .unwrap();
}

/// The progress [`seed`] stores.
fn seeded() -> Progress {
    Progress {
        chapters: [
            (m("dns"), chapters(1, false)),
            (m("round-trip-time"), chapters(3, true)),
        ]
        .into(),
        bosses: [b("networking-boss")].into(),
    }
}

#[sqlx::test]
async fn progress_snapshot_after_welcome(pool: PgPool) {
    let (ana, cookie) = account(&pool, "Ana", Lang::Pt, 0).await;
    seed(&pool, ana).await;
    let addr = spawn_server(settings(), Some(pool.clone())).await;

    let mut client = connect(addr, Some(&cookie), Lang::Pt).await;
    assert!(matches!(
        next_msg(&mut client).await,
        ServerMsg::Hello { .. }
    ));
    assert!(matches!(
        next_msg(&mut client).await,
        ServerMsg::Welcome { .. }
    ));
    assert!(matches!(
        next_msg(&mut client).await,
        ServerMsg::ChatAccess { .. }
    ));
    assert_eq!(
        next_msg(&mut client).await,
        ServerMsg::Progress {
            progress: ProgressView {
                progress: seeded(),
                reviews_due: Vec::new(),
                reviews_late: Default::default(),
            }
        }
    );
    assert!(matches!(
        next_msg(&mut client).await,
        ServerMsg::Hidden { .. }
    ));

    // A new account gets an empty snapshot.
    let (_, bia_cookie) = account(&pool, "Bia", Lang::Pt, 0).await;
    let mut client = connect(addr, Some(&bia_cookie), Lang::Pt).await;
    for _ in 0..3 {
        next_msg(&mut client).await;
    }
    assert_eq!(
        next_msg(&mut client).await,
        ServerMsg::Progress {
            progress: ProgressView::default()
        }
    );

    // A guest has no stored progress, and gets no snapshot after
    // `Welcome`: it gets one only in answer to its receipts
    // (`GuestProgress`, tests/receipts.rs).
    let mut guest = connect(addr, None, Lang::Pt).await;
    for _ in 0..3 {
        next_msg(&mut guest).await;
    }
    assert!(matches!(
        next_msg(&mut guest).await,
        ServerMsg::Hidden { .. }
    ));
}

#[sqlx::test]
async fn progress_only_grows(pool: PgPool) {
    let (ana, _) = account(&pool, "Ana", Lang::Pt, 0).await;
    seed(&pool, ana).await;
    // Lower counts, no extra, not done, the same boss again: nothing
    // goes back.
    progress::save_chapters(&pool, ana, &m("round-trip-time"), chapters(1, false), None)
        .await
        .unwrap();
    progress::save_victory(&pool, ana, &b("networking-boss"))
        .await
        .unwrap();
    assert_eq!(progress::load(&pool, ana).await.unwrap(), seeded());
    let (done_at,): (Option<String>,) = sqlx::query_as(
        "SELECT master_done_at::text FROM progress_chapters
         WHERE account_id = $1 AND master_id = 'round-trip-time'",
    )
    .bind(ana)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert!(done_at.is_some());

    // A higher count does go up.
    progress::save_chapters(&pool, ana, &m("dns"), chapters(2, false), None)
        .await
        .unwrap();
    let loaded = progress::load(&pool, ana).await.unwrap();
    assert_eq!(loaded.chapters[&m("dns")], chapters(2, false));
}

async fn export_json(app: &Router, cookie: &str) -> serde_json::Value {
    let request = Request::get("/me/export")
        .header(header::COOKIE, cookie)
        .body(Body::empty())
        .unwrap();
    let response = app.clone().oneshot(request).await.unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    let bytes = axum::body::to_bytes(response.into_body(), 1 << 20)
        .await
        .unwrap();
    serde_json::from_slice(&bytes).unwrap()
}

#[sqlx::test]
async fn export_includes_progress(pool: PgPool) {
    let (ana, cookie) = account(&pool, "Ana", Lang::Pt, 0).await;
    let (bia, _) = account(&pool, "Bia", Lang::Pt, 0).await;
    seed(&pool, ana).await;
    // Bia's progress is hers: it stays out of Ana's export.
    progress::save_victory(&pool, bia, &b("jvm-boss"))
        .await
        .unwrap();
    let app = app_with(settings(), Some(pool.clone()));

    let export = export_json(&app, &cookie).await;

    let rows = export["progress"].as_array().unwrap();
    assert_eq!(rows.len(), 2, "{rows:?}");
    // Sorted by master id.
    assert_eq!(rows[0]["master_id"], "dns");
    assert_eq!(rows[0]["required_done"], 1);
    assert!(rows[0]["extra_done_at"].is_null());
    assert!(rows[0]["master_done_at"].is_null());
    assert!(rows[0]["updated_at"].as_str().unwrap().ends_with('Z'));
    assert_eq!(rows[1]["master_id"], "round-trip-time");
    assert_eq!(rows[1]["required_done"], 3);
    assert!(rows[1]["extra_done_at"].as_str().unwrap().ends_with('Z'));
    assert!(rows[1]["master_done_at"].as_str().unwrap().ends_with('Z'));

    let victories = export["boss_victories"].as_array().unwrap();
    assert_eq!(victories.len(), 1, "{victories:?}");
    assert_eq!(victories[0]["boss_id"], "networking-boss");
    assert!(
        victories[0]["first_won_at"]
            .as_str()
            .unwrap()
            .ends_with('Z')
    );
}

async fn count(pool: &PgPool, sql: &'static str, id: i64) -> i64 {
    let (n,): (i64,) = sqlx::query_as(sql).bind(id).fetch_one(pool).await.unwrap();
    n
}

#[sqlx::test]
async fn delete_removes_progress(pool: PgPool) {
    let (ana, cookie) = account(&pool, "Ana", Lang::Pt, 0).await;
    let (bia, _) = account(&pool, "Bia", Lang::Pt, 0).await;
    seed(&pool, ana).await;
    seed(&pool, bia).await;
    let app = app_with(settings(), Some(pool.clone()));

    let request = Request::post("/me/delete")
        .header(header::ORIGIN, CLIENT_ORIGIN)
        .header(header::CONTENT_TYPE, "application/json")
        .header(header::COOKIE, &cookie)
        .body(Body::from(r#"{"confirm": true}"#))
        .unwrap();
    let response = app.clone().oneshot(request).await.unwrap();
    assert_eq!(response.status(), StatusCode::NO_CONTENT);

    let chapters_sql = "SELECT count(*) FROM progress_chapters WHERE account_id = $1";
    let victories_sql = "SELECT count(*) FROM boss_victories WHERE account_id = $1";
    assert_eq!(count(&pool, chapters_sql, ana).await, 0);
    assert_eq!(count(&pool, victories_sql, ana).await, 0);
    // Bia keeps hers.
    assert_eq!(count(&pool, chapters_sql, bia).await, 2);
    assert_eq!(count(&pool, victories_sql, bia).await, 1);
}
