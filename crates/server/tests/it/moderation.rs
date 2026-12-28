//! The moderation panel's routes (M9 Task 7A): who gets in, what they see,
//! and what a decision and a lift store. Appointing and removing moderators
//! (Task 8) is in [`moderators`].
//!
//! They need a PostgreSQL through `DATABASE_URL`, as in `tests/it/chat.rs`;
//! each gets a fresh database with the migrations applied. Where two
//! requests race, the test holds a lock both need, so their order does not
//! depend on the machine.

use std::time::Duration;

use axum::Router;
use axum::body::Body;
use axum::http::{Method, Request, StatusCode, header};
use lambdaria_server::config::HoldKeys;
use lambdaria_server::moderation::sanctions::{NewSanction, apply};
use lambdaria_server::{Settings, app, app_with};
use lambdaria_shared::account::TERMS_VERSION;
use lambdaria_shared::moderation::{
    ContextLineView, HistoryEntry, ModAction, ModMessage, ReportCategory, ReportDetail,
    ReportPlace, ReportStatus, ReportSummary, Role, SanctionKind, SanctionLength,
};
use lambdaria_shared::protocol::{ChatAccess, Lang, RoomKind, ServerMsg};
use serde::de::DeserializeOwned;
use serde_json::{Value, json};
use sqlx::PgPool;
use sqlx::postgres::PgTransaction;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::task::JoinHandle;
use tower::ServiceExt;

use crate::support::chat::{
    CLIENT_ORIGIN, Player, account, join, next_msg, settings, spawn_server,
};
use crate::support::moderation::{
    DETAILS, HOLD_KEY, SAID, active_mute, appoint, ban, github_id, lift_now, mute, report,
};

mod deadlines;
mod hiding;
mod holding;
mod moderators;
mod name_reset;
mod questions;

/// Far above any wait in these tests, and below the 30 seconds after which
/// a connection reads its sanctions without being told.
const LIMIT: Duration = Duration::from_secs(20);

/// Someone who calls the panel.
struct Who {
    id: i64,
    cookie: String,
}

/// The people of a test: an owner, two moderators and two players.
struct Cast {
    owner: Who,
    moderator: Who,
    other: Who,
    ana: Who,
    bia: Who,
    settings: Settings,
    app: Router,
}

async fn cast(pool: &PgPool) -> Cast {
    // Account ids like no other number here, so that a search for one in an
    // answer finds only the id itself.
    sqlx::query("ALTER TABLE accounts ALTER COLUMN id RESTART WITH 7300001")
        .execute(pool)
        .await
        .unwrap();
    let who = async |name: &str| {
        let (id, cookie) = account(pool, name, Lang::Pt, 0).await;
        // The login is not the name, so that the answers can be searched
        // for it.
        sqlx::query("UPDATE auth_identities SET login = 'login-' || login WHERE account_id = $1")
            .bind(id)
            .execute(pool)
            .await
            .unwrap();
        Who { id, cookie }
    };
    let owner = who("Olga").await;
    let moderator = who("Mauro").await;
    let other = who("Nadia").await;
    appoint(pool, moderator.id).await;
    appoint(pool, other.id).await;
    let settings = Settings {
        owners: [github_id(pool, owner.id).await].into_iter().collect(),
        // No connection reads again by itself here: only a notice can tell.
        sanctions_check: Duration::from_secs(3_600),
        hold_keys: HoldKeys::parse(HOLD_KEY).unwrap(),
        ..settings()
    };
    Cast {
        ana: who("Ana").await,
        bia: who("Bia").await,
        app: app_with(settings.clone(), Some(pool.clone())),
        owner,
        moderator,
        other,
        settings,
    }
}

/// One request from the client's page; every answer under `/mod` must
/// forbid caches to keep it.
async fn call(
    app: &Router,
    method: &str,
    uri: &str,
    cookie: Option<&str>,
    body: &str,
) -> (StatusCode, Value) {
    call_from(app, CLIENT_ORIGIN, method, uri, cookie, body).await
}

async fn call_from(
    app: &Router,
    origin: &str,
    method: &str,
    uri: &str,
    cookie: Option<&str>,
    body: &str,
) -> (StatusCode, Value) {
    let mut request = Request::builder()
        .method(Method::from_bytes(method.as_bytes()).unwrap())
        .uri(uri)
        .header(header::ORIGIN, origin);
    if let Some(cookie) = cookie {
        request = request.header(header::COOKIE, cookie);
    }
    let request = request.body(Body::from(body.to_string())).unwrap();
    let response = app.clone().oneshot(request).await.unwrap();
    assert_eq!(
        response.headers().get(header::CACHE_CONTROL),
        Some(&"no-store".parse().unwrap()),
        "{method} {uri}"
    );
    let status = response.status();
    let bytes = axum::body::to_bytes(response.into_body(), 1 << 20)
        .await
        .unwrap();
    (status, serde_json::from_slice(&bytes).unwrap_or_default())
}

async fn get(app: &Router, uri: &str, who: &Who) -> (StatusCode, Value) {
    call(app, "GET", uri, Some(&who.cookie), "").await
}

/// The answer to a `GET` that works.
async fn read<T: DeserializeOwned>(app: &Router, uri: &str, who: &Who) -> T {
    let (status, body) = get(app, uri, who).await;
    assert_eq!(status, StatusCode::OK, "{uri}: {body}");
    serde_json::from_value(body).unwrap()
}

async fn decide(app: &Router, who: &Who, report: i64, decision: &Value) -> (StatusCode, Value) {
    let uri = format!("/mod/reports/{report}/decide");
    call(app, "POST", &uri, Some(&who.cookie), &decision.to_string()).await
}

async fn lift(app: &Router, who: &Who, sanction: i64) -> (StatusCode, Value) {
    let uri = format!("/mod/sanctions/{sanction}/lift");
    call(app, "POST", &uri, Some(&who.cookie), "").await
}

/// [`decide`], running on its own.
fn start_decide(app: &Router, who: &Who, report: i64, decision: Value) -> Running {
    let (app, cookie) = (app.clone(), who.cookie.clone());
    let uri = format!("/mod/reports/{report}/decide");
    tokio::spawn(
        async move { call(&app, "POST", &uri, Some(&cookie), &decision.to_string()).await },
    )
}

/// [`lift`], running on its own.
fn start_lift(app: &Router, who: &Who, sanction: i64) -> Running {
    let (app, cookie) = (app.clone(), who.cookie.clone());
    let uri = format!("/mod/sanctions/{sanction}/lift");
    tokio::spawn(async move { call(&app, "POST", &uri, Some(&cookie), "").await })
}

type Running = JoinHandle<(StatusCode, Value)>;

async fn finish(running: Running) -> (StatusCode, Value) {
    tokio::time::timeout(LIMIT, running)
        .await
        .expect("an answer")
        .unwrap()
}

/// Waits until `n` queries of this test's database wait for a lock.
async fn until_waiting(pool: &PgPool, n: i64) {
    let waiting = async {
        while scalar::<i64>(
            pool,
            "SELECT count(*) FROM pg_stat_activity
             WHERE datname = current_database() AND wait_event_type = 'Lock'",
        )
        .await
            < n
        {}
    };
    tokio::time::timeout(LIMIT, waiting)
        .await
        .expect("the requests reach the lock");
}

async fn scalar<T>(pool: &PgPool, sql: &'static str) -> T
where
    T: Send + Unpin + for<'r> sqlx::Decode<'r, sqlx::Postgres> + sqlx::Type<sqlx::Postgres>,
{
    sqlx::query_scalar(sql).fetch_one(pool).await.unwrap()
}

async fn run(pool: &PgPool, sql: &'static str, id: i64) {
    sqlx::query(sql).bind(id).execute(pool).await.unwrap();
}

const DELETE_ACCOUNT: &str = "DELETE FROM accounts WHERE id = $1";

fn dismiss() -> Value {
    json!({"type": "dismiss"})
}

fn sanction(kind: &str, length: &str) -> Value {
    json!({
        "type": "sanction", "kind": kind, "length": length, "rule": "spam",
        "message": "Please stop.",
    })
}

fn reset() -> Value {
    json!({"type": "reset_name", "message": "Pick another."})
}

fn refused(status: u16, reason: &str) -> (StatusCode, Value) {
    let status = StatusCode::from_u16(status).unwrap();
    (status, json!({"reason": reason}))
}

const DONE: (StatusCode, Value) = (StatusCode::NO_CONTENT, Value::Null);
const FAILED: (StatusCode, Value) = (StatusCode::INTERNAL_SERVER_ERROR, Value::Null);
const SIGNED_OUT: (StatusCode, Value) = (StatusCode::UNAUTHORIZED, Value::Null);

async fn status_of(pool: &PgPool, report: i64) -> (String, bool) {
    sqlx::query_as("SELECT status, decided_at IS NOT NULL FROM reports WHERE id = $1")
        .bind(report)
        .fetch_one(pool)
        .await
        .unwrap()
}

/// The report still waits, and no sanction and no decision were stored.
async fn assert_untouched(pool: &PgPool, report: i64) {
    assert_eq!(status_of(pool, report).await, ("open".to_string(), false));
    let sanctions: i64 = scalar(pool, "SELECT count(*) FROM sanctions").await;
    let actions: i64 = scalar(
        pool,
        "SELECT count(*) FROM mod_actions WHERE kind <> 'viewed'",
    )
    .await;
    assert_eq!((sanctions, actions), (0, 0));
}

/// The stored name, and the message of a reset the player has not answered.
async fn name_and_message(pool: &PgPool, account: i64) -> (String, Option<String>) {
    sqlx::query_as("SELECT display_name, name_reset_message FROM accounts WHERE id = $1")
        .bind(account)
        .fetch_one(pool)
        .await
        .unwrap()
}

fn not_reset(name: &str) -> (String, Option<String>) {
    (name.to_string(), None)
}

/// The kinds in the history, oldest first.
async fn kinds(pool: &PgPool) -> Vec<String> {
    sqlx::query_scalar("SELECT kind FROM mod_actions ORDER BY id")
        .fetch_all(pool)
        .await
        .unwrap()
}

/// The sanction the last decision gave.
async fn last_sanction(pool: &PgPool) -> i64 {
    scalar(pool, "SELECT max(id) FROM sanctions").await
}

// ---------------------------------------------------------------------------
// Who gets in
// ---------------------------------------------------------------------------

/// Every route, as everyone. The ids name nothing, so whoever gets past the
/// guard is told so.
#[sqlx::test]
async fn player_and_guest_get_403_and_401(pool: PgPool) {
    let c = cast(&pool).await;
    ban(&pool, c.other.id, SanctionLength::Day1).await;
    let ok = StatusCode::OK;
    let body = dismiss().to_string();
    // The route, and the status for a moderator and for the owner.
    let routes = [
        ("GET", "/mod/reports", ok, ok),
        ("GET", "/mod/reports?state=open", ok, ok),
        (
            "GET",
            "/mod/reports/999",
            StatusCode::NOT_FOUND,
            StatusCode::NOT_FOUND,
        ),
        (
            "POST",
            "/mod/reports/999/decide",
            StatusCode::NOT_FOUND,
            StatusCode::NOT_FOUND,
        ),
        (
            "POST",
            "/mod/reports/999/hide-message",
            StatusCode::NOT_FOUND,
            StatusCode::NOT_FOUND,
        ),
        (
            "POST",
            "/mod/sanctions/999/lift",
            StatusCode::FORBIDDEN,
            StatusCode::NOT_FOUND,
        ),
        ("GET", "/mod/reports/held", StatusCode::FORBIDDEN, ok),
        (
            "POST",
            "/mod/reports/999/hold",
            StatusCode::FORBIDDEN,
            StatusCode::NOT_FOUND,
        ),
        (
            "POST",
            "/mod/reports/999/release",
            StatusCode::FORBIDDEN,
            StatusCode::NOT_FOUND,
        ),
        ("GET", "/mod/history", ok, ok),
        ("GET", "/mod/appeals", StatusCode::FORBIDDEN, ok),
        (
            "POST",
            "/mod/appeals/999/decide",
            StatusCode::FORBIDDEN,
            StatusCode::BAD_REQUEST,
        ),
        ("GET", "/mod/questions", ok, ok),
        (
            "POST",
            "/mod/questions/999/close",
            StatusCode::NOT_FOUND,
            StatusCode::NOT_FOUND,
        ),
        ("GET", "/mod/moderators", StatusCode::FORBIDDEN, ok),
        (
            "POST",
            "/mod/moderators",
            StatusCode::FORBIDDEN,
            StatusCode::BAD_REQUEST,
        ),
        (
            "POST",
            "/mod/moderators/999/remove",
            StatusCode::FORBIDDEN,
            StatusCode::NOT_FOUND,
        ),
    ];
    let without_database = app();
    for (method, uri, moderator, owner) in routes {
        let as_who = async |cookie| call(&c.app, method, uri, cookie, &body).await;
        assert_eq!(as_who(None).await, SIGNED_OUT, "{uri}");
        assert_eq!(as_who(Some("x=y")).await, SIGNED_OUT, "{uri}");
        let player = as_who(Some(&c.ana.cookie)).await;
        assert_eq!(player, refused(403, "no_role"), "{uri}");
        let banned = as_who(Some(&c.other.cookie)).await;
        assert_eq!(banned, refused(403, "banned"), "{uri}");
        assert_eq!(
            as_who(Some(&c.moderator.cookie)).await.0,
            moderator,
            "{uri}"
        );
        assert_eq!(as_who(Some(&c.owner.cookie)).await.0, owner, "{uri}");
        // No database, no accounts: everyone is a guest. This server has no
        // client origin either, so it is asked as a page-less client.
        if method == "GET" {
            let cookie = Some(c.owner.cookie.as_str());
            assert_eq!(
                call(&without_database, method, uri, cookie, "").await,
                SIGNED_OUT
            );
        }
    }
    // No route, or not with this method: still marked for the caches.
    for (method, uri, status) in [
        ("GET", "/mod/nothing", StatusCode::NOT_FOUND),
        (
            "GET",
            "/mod/reports/1/decide",
            StatusCode::METHOD_NOT_ALLOWED,
        ),
        ("POST", "/mod/reports", StatusCode::METHOD_NOT_ALLOWED),
    ] {
        let answer = call(&c.app, method, uri, Some(&c.owner.cookie), "").await;
        assert_eq!(answer.0, status, "{method} {uri}");
    }
}

#[sqlx::test]
async fn role_that_cannot_be_read_is_500(pool: PgPool) {
    let c = cast(&pool).await;
    sqlx::query("ALTER TABLE moderators RENAME TO moderators_gone")
        .execute(&pool)
        .await
        .unwrap();
    for who in [&c.owner, &c.moderator, &c.ana] {
        let answer = get(&c.app, "/mod/reports", who).await;
        assert_eq!(answer, (StatusCode::INTERNAL_SERVER_ERROR, Value::Null));
    }
}

#[sqlx::test]
async fn removed_moderator_is_refused_at_once(pool: PgPool) {
    let c = cast(&pool).await;
    let id = report(&pool, c.bia.id, c.ana.id).await;
    let uri = format!("/mod/reports/{id}");
    assert_eq!(get(&c.app, &uri, &c.moderator).await.0, StatusCode::OK);
    run(
        &pool,
        "DELETE FROM moderators WHERE account_id = $1",
        c.moderator.id,
    )
    .await;
    let no_role = refused(403, "no_role");
    assert_eq!(get(&c.app, &uri, &c.moderator).await, no_role);
    assert_eq!(decide(&c.app, &c.moderator, id, &dismiss()).await, no_role);
    assert_untouched(&pool, id).await;
}

#[sqlx::test]
async fn other_origin_refused(pool: PgPool) {
    let c = cast(&pool).await;
    let id = report(&pool, c.bia.id, c.ana.id).await;
    let evil = "https://evil.example";
    let cookie = Some(c.owner.cookie.as_str());
    let body = dismiss().to_string();
    for uri in [
        format!("/mod/reports/{id}/decide"),
        format!("/mod/reports/{id}/hold"),
        format!("/mod/reports/{id}/release"),
        format!("/mod/reports/{id}/hide-message"),
        "/mod/sanctions/1/lift".to_string(),
        "/mod/appeals/1/decide".to_string(),
        "/mod/moderators".to_string(),
        "/mod/moderators/1/remove".to_string(),
        "/mod/questions/1/close".to_string(),
    ] {
        let answer = call_from(&c.app, evil, "POST", &uri, cookie, &body).await;
        assert_eq!(answer, (StatusCode::FORBIDDEN, Value::Null), "{uri}");
    }
    assert_untouched(&pool, id).await;

    // The client's page may read the answers; another one may not.
    for (origin, allowed) in [(CLIENT_ORIGIN, true), (evil, false)] {
        for method in [Method::OPTIONS, Method::GET] {
            let request = Request::builder()
                .method(method)
                .uri("/mod/reports")
                .header(header::ORIGIN, origin)
                .body(Body::empty())
                .unwrap();
            let response = c.app.clone().oneshot(request).await.unwrap();
            let got = response.headers().get(header::ACCESS_CONTROL_ALLOW_ORIGIN);
            assert_eq!(got.is_some(), allowed, "{origin}");
        }
    }
}

// ---------------------------------------------------------------------------
// The queue and one report
// ---------------------------------------------------------------------------

#[sqlx::test]
async fn queue_order_and_pages(pool: PgPool) {
    let c = cast(&pool).await;
    // Between the others, reports the moderator may not see: they must not
    // leave the page short.
    let (mut all, mut seen) = (Vec::new(), Vec::new());
    for i in 0..35 {
        let id = report(&pool, c.bia.id, c.ana.id).await;
        all.push(id);
        seen.push(id);
        if i % 5 == 0 {
            all.push(report(&pool, c.bia.id, c.moderator.id).await);
            all.push(report(&pool, c.bia.id, c.owner.id).await);
        }
    }
    let ids = async |uri: String, who: &Who| -> Vec<i64> {
        let page: Vec<ReportSummary> = read(&c.app, &uri, who).await;
        page.into_iter().map(|report| report.id).collect()
    };
    for (who, expected) in [(&c.owner, &all), (&c.moderator, &seen)] {
        let first = ids("/mod/reports".to_string(), who).await;
        assert_eq!(first, expected[..30]);
        let next = ids(format!("/mod/reports?state=open&after={}", first[29]), who).await;
        assert_eq!(next, expected[30..]);
        let last = *expected.last().unwrap();
        assert!(
            ids(format!("/mod/reports?after={last}"), who)
                .await
                .is_empty()
        );
    }

    // Another moderator sees the one about the first.
    let other = ids("/mod/reports".to_string(), &c.other).await;
    assert_eq!(other.len(), 30);
    assert!(other.contains(&all[1]));

    // A decided report moves to its own list.
    assert_eq!(
        decide(&c.app, &c.moderator, seen[0], &dismiss()).await,
        DONE
    );
    assert_eq!(
        ids("/mod/reports".to_string(), &c.moderator).await[0],
        seen[1]
    );
    let dismissed = ids("/mod/reports?state=dismissed".to_string(), &c.moderator).await;
    assert_eq!(dismissed, [seen[0]]);
    assert!(
        ids("/mod/reports?state=acted".to_string(), &c.moderator)
            .await
            .is_empty()
    );

    // Where and when, and nothing that was written or anyone's name.
    let (_, page) = get(&c.app, "/mod/reports", &c.moderator).await;
    let mut keys: Vec<&String> = page[0].as_object().unwrap().keys().collect();
    keys.sort();
    assert_eq!(keys, ["id", "place", "reported_at"]);

    for query in [
        "state=closed",
        "state=",
        "after=x",
        "before=9",
        "after=1&after=2",
        // It says which group the last report is in, but not the report.
        "after_child=true",
        "after_child=false",
        "after=1&after_child=x",
        "after=1&child=true",
    ] {
        let answer = get(&c.app, &format!("/mod/reports?{query}"), &c.moderator).await;
        assert_eq!(answer, refused(400, "bad_request"), "{query}");
    }
    let answer = get(&c.app, "/mod/reports/x", &c.moderator).await;
    assert_eq!(answer, refused(400, "bad_request"));
}

/// Gives report `id` the category stored as `category`, known or not.
async fn categorize(pool: &PgPool, id: i64, category: &str) {
    sqlx::query("UPDATE reports SET category = $2 WHERE id = $1")
        .bind(id)
        .bind(category)
        .execute(pool)
        .await
        .unwrap();
}

/// More than a page of child-safety reports and more than a page of others,
/// made in turns, read as the panel reads them: page by page, each with the
/// cursor of the last report on the page before.
#[sqlx::test]
async fn child_safety_comes_first(pool: PgPool) {
    let c = cast(&pool).await;
    for (state, deleting) in [("open", true), ("acted", false), ("dismissed", false)] {
        let (mut children, mut rest) = (Vec::new(), Vec::new());
        for i in 0..35 {
            // The other one is the older of the two each time.
            let other = report(&pool, c.bia.id, c.ana.id).await;
            match i % 3 {
                0 => {} // from before the categories
                1 => categorize(&pool, other, "spam").await,
                _ => categorize(&pool, other, "later").await,
            }
            rest.push(other);
            let child = report(&pool, c.bia.id, c.ana.id).await;
            categorize(&pool, child, "child_safety").await;
            children.push(child);
        }
        sqlx::query("UPDATE reports SET status = $1 WHERE id = ANY($2)")
            .bind(state)
            .bind([&children[..], &rest[..]].concat())
            .execute(&pool)
            .await
            .unwrap();

        let (mut read_ids, mut sizes) = (Vec::new(), Vec::new());
        let mut uri = format!("/mod/reports?state={state}");
        loop {
            let page: Vec<ReportSummary> = read(&c.app, &uri, &c.moderator).await;
            sizes.push(page.len());
            read_ids.extend(page.iter().map(|report| report.id));
            // Book ch. 19 (let ... else): an empty page is the end.
            let Some(last) = page.last() else {
                break;
            };
            let child = last.category == Some(ReportCategory::ChildSafety);
            assert_eq!(child, children.contains(&last.id));
            uri = format!("/mod/reports?state={state}&after={}", last.id);
            if child {
                uri += "&after_child=true";
            }
            // The report the cursor names may be gone by the next page: the
            // purge, or its reporter's account deleted.
            if deleting {
                run(&pool, "DELETE FROM reports WHERE id = $1", last.id).await;
            }
        }
        assert_eq!(read_ids, [children, rest].concat(), "{state}");
        assert_eq!(sizes, [30, 30, 10, 0], "{state}");
    }
}

/// What the queue and the report itself show of each stored category.
#[sqlx::test]
async fn stored_category_is_shown(pool: PgPool) {
    let c = cast(&pool).await;
    let id = report(&pool, c.bia.id, c.ana.id).await;
    let mut cases: Vec<(&str, Option<ReportCategory>)> = ReportCategory::ALL
        .into_iter()
        .map(|category| (category.id(), Some(category)))
        .collect();
    // Of a newer server, after a rollback: the page still opens.
    cases.push(("later", None));
    for (stored, shown) in cases {
        categorize(&pool, id, stored).await;
        let queue: Vec<ReportSummary> = read(&c.app, "/mod/reports", &c.moderator).await;
        assert_eq!((queue[0].id, queue[0].category), (id, shown), "{stored}");
        let uri = format!("/mod/reports/{id}");
        let detail: ReportDetail = read(&c.app, &uri, &c.moderator).await;
        assert_eq!(detail.category, shown, "{stored}");
    }
}

#[sqlx::test]
async fn detail_shows_what_a_decision_needs(pool: PgPool) {
    let c = cast(&pool).await;
    let id = report(&pool, c.bia.id, c.ana.id).await;
    // Bia's other reports: one dismissed lately counts, the rest do not.
    for (status, days) in [("dismissed", 29), ("dismissed", 31), ("acted", 1)] {
        let past = report(&pool, c.bia.id, c.ana.id).await;
        sqlx::query(
            "UPDATE reports SET status = $2, decided_at = now() - make_interval(days => $3)
             WHERE id = $1",
        )
        .bind(past)
        .bind(status)
        .bind(days)
        .execute(&pool)
        .await
        .unwrap();
    }
    run(
        &pool,
        "UPDATE accounts SET created_at = now() - interval '9 days 23 hours' WHERE id = $1",
        c.ana.id,
    )
    .await;
    let lifted = mute(&pool, c.ana.id, SanctionLength::Hour1).await;
    lift_now(&pool, lifted).await;
    let held = ban(&pool, c.ana.id, SanctionLength::Day1).await;
    // A rule and a status of a newer server, after a rollback.
    run(
        &pool,
        "UPDATE sanctions SET rule = 'later' WHERE id = $1",
        held,
    )
    .await;

    let uri = format!("/mod/reports/{id}");
    let detail: ReportDetail = read(&c.app, &uri, &c.moderator).await;
    assert_eq!((detail.id, detail.category, detail.held), (id, None, false));
    assert_eq!(detail.status, ReportStatus::Open);
    assert_eq!(detail.details.as_deref(), Some(DETAILS));
    let ReportPlace::Room { name } = &detail.place else {
        panic!("{:?}", detail.place);
    };
    assert_eq!(
        (name.key, name.n, name.lang),
        (RoomKind::Plaza, 1, Lang::Pt)
    );
    let line = |line: &ContextLineView| (line.sender.clone(), line.text.clone(), line.reported);
    assert_eq!(
        detail.context.iter().map(line).collect::<Vec<_>>(),
        [
            ("Bia".to_string(), "oi".to_string(), false),
            ("Ana".to_string(), SAID.to_string(), true)
        ]
    );
    assert_eq!(detail.reporter_name, "Bia");
    assert_eq!(detail.reporter_dismissed, 1);
    let reported = detail.reported.unwrap();
    assert_eq!((reported.name.as_str(), reported.account_days), ("Ana", 9));
    let [last, first] = &reported.sanctions[..] else {
        panic!("{:?}", reported.sanctions);
    };
    assert_eq!((first.id, first.kind), (lifted, SanctionKind::ChatMute));
    assert_eq!(first.rule, ReportCategory::Spam);
    assert!(first.lifted_at.is_some());
    assert_eq!((last.id, last.kind), (held, SanctionKind::Ban));
    assert_eq!(last.rule, ReportCategory::Other);
    assert_eq!(last.lifted_at, None);
    // A day, give or take the rounding.
    assert!((86_400..=86_401).contains(&(last.ends_at - last.starts_at)));

    run(
        &pool,
        "UPDATE reports SET status = 'later' WHERE id = $1",
        id,
    )
    .await;
    let detail: ReportDetail = read(&c.app, &uri, &c.moderator).await;
    assert_eq!((detail.status, detail.held), (ReportStatus::Acted, false));

    // The reported player deletes the account: the copied line stays,
    // without a name.
    run(&pool, DELETE_ACCOUNT, c.ana.id).await;
    let detail: ReportDetail = read(&c.app, &uri, &c.moderator).await;
    assert_eq!(detail.reported, None);
    assert_eq!(detail.context[1].sender, "");
    assert_eq!(detail.context[1].text, SAID);
    // The reporter does: the report goes too.
    run(&pool, DELETE_ACCOUNT, c.bia.id).await;
    let answer = get(&c.app, &uri, &c.moderator).await;
    assert_eq!(answer, refused(404, "not_found"));
}

/// Every answer of the panel, searched for what must not be in it.
#[sqlx::test]
async fn detail_has_no_login_or_account_id(pool: PgPool) {
    let c = cast(&pool).await;
    let id = report(&pool, c.bia.id, c.ana.id).await;
    let mut answers = Vec::new();
    for uri in ["/mod/reports".to_string(), format!("/mod/reports/{id}")] {
        answers.push(get(&c.app, &uri, &c.moderator).await.1);
    }
    let first = decide(&c.app, &c.moderator, id, &sanction("ban", "day1")).await;
    assert_eq!(first, DONE);
    answers.push(decide(&c.app, &c.moderator, id, &dismiss()).await.1);
    let given = last_sanction(&pool).await;
    answers.push(lift(&c.app, &c.other, given).await.1);
    assert_eq!(lift(&c.app, &c.moderator, given).await, DONE);
    answers.push(lift(&c.app, &c.moderator, given).await.1);
    answers.push(get(&c.app, &format!("/mod/reports/{id}"), &c.owner).await.1);
    answers.push(get(&c.app, "/mod/history", &c.owner).await.1);

    let text = Value::from(answers).to_string();
    assert!(text.contains("Ana") && text.contains(SAID), "{text}");
    assert!(!text.contains("login"), "{text}");
    for who in [&c.owner, &c.moderator, &c.other, &c.ana, &c.bia] {
        for secret in [who.id, github_id(&pool, who.id).await] {
            assert!(!text.contains(&secret.to_string()), "{secret}: {text}");
        }
    }
}

#[sqlx::test]
async fn viewing_is_recorded_once(pool: PgPool) {
    let c = cast(&pool).await;
    let id = report(&pool, c.bia.id, c.ana.id).await;
    let uri = format!("/mod/reports/{id}");

    // Two requests of one moderator at once, both stopped before either
    // could have written.
    let mut held = pool.begin().await.unwrap();
    sqlx::query("SELECT 1 FROM reports WHERE id = $1 FOR UPDATE")
        .bind(id)
        .execute(&mut *held)
        .await
        .unwrap();
    let running = [(); 2].map(|()| {
        let (app, uri, cookie) = (c.app.clone(), uri.clone(), c.moderator.cookie.clone());
        tokio::spawn(async move { call(&app, "GET", &uri, Some(&cookie), "").await })
    });
    until_waiting(&pool, 2).await;
    held.rollback().await.unwrap();
    for request in running {
        assert_eq!(finish(request).await.0, StatusCode::OK);
    }
    assert_eq!(kinds(&pool).await, ["viewed"]);

    // Again, and then someone else: one row each.
    assert_eq!(get(&c.app, &uri, &c.moderator).await.0, StatusCode::OK);
    assert_eq!(get(&c.app, &uri, &c.owner).await.0, StatusCode::OK);
    assert_eq!(kinds(&pool).await, ["viewed", "viewed"]);
    let rows: Vec<(i64, i64, i64)> =
        sqlx::query_as("SELECT actor_id, target_id, report_id FROM mod_actions ORDER BY id")
            .fetch_all(&pool)
            .await
            .unwrap();
    assert_eq!(
        rows,
        [(c.moderator.id, c.ana.id, id), (c.owner.id, c.ana.id, id)]
    );

    // When it cannot be recorded, the report is not shown.
    sqlx::query("ALTER TABLE mod_actions ADD CHECK (kind <> 'viewed') NOT VALID")
        .execute(&pool)
        .await
        .unwrap();
    let failed = (StatusCode::INTERNAL_SERVER_ERROR, Value::Null);
    assert_eq!(get(&c.app, &uri, &c.other).await, failed);
}

/// Looked for by id or decided, it answers as an id that never existed.
#[sqlx::test]
async fn reported_moderator_cannot_see_it(pool: PgPool) {
    let c = cast(&pool).await;
    for about in [c.moderator.id, c.owner.id] {
        let id = report(&pool, c.bia.id, about).await;
        for id in [id, 999] {
            let missing = refused(404, "not_found");
            let uri = format!("/mod/reports/{id}");
            assert_eq!(get(&c.app, &uri, &c.moderator).await, missing);
            for decision in [dismiss(), sanction("ban", "day1"), reset()] {
                let answer = decide(&c.app, &c.moderator, id, &decision).await;
                assert_eq!(answer, missing);
            }
        }
        assert_untouched(&pool, id).await;
        assert!(kinds(&pool).await.is_empty(), "not even a view");
        let detail: ReportDetail = read(&c.app, &format!("/mod/reports/{id}"), &c.owner).await;
        assert_eq!(detail.id, id);
        sqlx::query("DELETE FROM mod_actions")
            .execute(&pool)
            .await
            .unwrap();
    }
}

// ---------------------------------------------------------------------------
// The decision
// ---------------------------------------------------------------------------

#[sqlx::test]
async fn decision_is_stored_whole(pool: PgPool) {
    let c = cast(&pool).await;
    let dismissed = report(&pool, c.bia.id, c.ana.id).await;
    assert_eq!(
        decide(&c.app, &c.moderator, dismissed, &dismiss()).await,
        DONE
    );
    let stored = status_of(&pool, dismissed).await;
    assert_eq!(stored, ("dismissed".to_string(), true));

    // One the moderator filed: they may decide it.
    let acted = report(&pool, c.moderator.id, c.ana.id).await;
    let answer = decide(
        &c.app,
        &c.moderator,
        acted,
        &sanction("chat_mute", "hours24"),
    )
    .await;
    assert_eq!(answer, DONE);
    assert_eq!(status_of(&pool, acted).await, ("acted".to_string(), true));
    let mute = active_mute(&pool, c.ana.id).await;
    assert_eq!(
        (mute.message.as_str(), mute.rule),
        ("Please stop.", ReportCategory::Spam)
    );

    assert_eq!(kinds(&pool).await, ["dismissed", "sanctioned"]);
    let links: Vec<(i64, i64, i64, Option<i64>)> = sqlx::query_as(
        "SELECT actor_id, target_id, report_id, sanction_id FROM mod_actions ORDER BY id",
    )
    .fetch_all(&pool)
    .await
    .unwrap();
    let given = last_sanction(&pool).await;
    assert_eq!(
        links,
        [
            (c.moderator.id, c.ana.id, dismissed, None),
            (c.moderator.id, c.ana.id, acted, Some(given))
        ]
    );
}

#[sqlx::test]
async fn bad_decision_stores_nothing(pool: PgPool) {
    let c = cast(&pool).await;
    let id = report(&pool, c.bia.id, c.ana.id).await;
    let message = |text: String| {
        let mut decision = sanction("ban", "day1");
        decision["message"] = text.into();
        decision.to_string()
    };
    let uri = format!("/mod/reports/{id}/decide");
    for body in [
        String::new(),
        "{".to_string(),
        json!({"type": "forgive"}).to_string(),
        json!({"type": "sanction", "kind": "ban"}).to_string(),
        sanction("ban", "forever").to_string(),
        message(String::new()),
        message("a".repeat(301)),
        // The values in order, without their names.
        json!(["dismiss"]).to_string(),
        // A reset without its message, or with one that breaks the rules.
        json!({"type": "reset_name"}).to_string(),
        json!({"type": "reset_name", "message": " "}).to_string(),
        json!({"type": "reset_name", "message": "a".repeat(301)}).to_string(),
        json!(["sanction", "ban", "day1", "spam", "Stop."]).to_string(),
        // Above axum's own limit for a body.
        message("a".repeat(3 << 20)),
    ] {
        let answer = call(&c.app, "POST", &uri, Some(&c.moderator.cookie), &body).await;
        assert_eq!(answer, refused(400, "bad_request"));
    }
    assert_untouched(&pool, id).await;
    assert_eq!(name_and_message(&pool, c.ana.id).await, not_reset("Ana"));
}

#[sqlx::test]
async fn moderator_cannot_exceed_their_lengths(pool: PgPool) {
    let c = cast(&pool).await;
    let id = report(&pool, c.bia.id, c.ana.id).await;
    let too_long = refused(403, "length_not_allowed");
    // The last two mix the lengths of a ban and of a mute.
    for (who, kind, length) in [
        (&c.moderator, "ban", "year1"),
        (&c.moderator, "ban", "hour1"),
        (&c.owner, "chat_mute", "days30"),
    ] {
        let answer = decide(&c.app, who, id, &sanction(kind, length)).await;
        assert_eq!(answer, too_long, "{kind} {length}");
    }
    assert_untouched(&pool, id).await;
    assert_eq!(
        decide(&c.app, &c.owner, id, &sanction("ban", "year1")).await,
        DONE
    );
}

/// Both reach the report while it is open; only one decision is stored.
#[sqlx::test]
async fn two_moderators_one_decision(pool: PgPool) {
    let c = cast(&pool).await;
    let id = report(&pool, c.bia.id, c.ana.id).await;
    let mut held = pool.begin().await.unwrap();
    sqlx::query("SELECT 1 FROM accounts WHERE id = $1 FOR UPDATE")
        .bind(c.ana.id)
        .execute(&mut *held)
        .await
        .unwrap();
    let running = [
        start_decide(&c.app, &c.moderator, id, sanction("ban", "day1")),
        start_decide(&c.app, &c.other, id, sanction("ban", "days7")),
    ];
    until_waiting(&pool, 2).await;
    held.rollback().await.unwrap();
    let mut answers = Vec::new();
    for request in running {
        answers.push(finish(request).await);
    }
    answers.sort_by_key(|(status, _)| *status);
    assert_eq!(answers, [DONE, refused(409, "already_decided")]);
    assert_eq!(kinds(&pool).await, ["sanctioned"]);
    assert_eq!(
        scalar::<i64>(&pool, "SELECT count(*) FROM sanctions").await,
        1
    );

    // Later on it is the same, also for the owner.
    let answer = decide(&c.app, &c.owner, id, &dismiss()).await;
    assert_eq!(answer, refused(409, "already_decided"));
    assert_eq!(status_of(&pool, id).await.0, "acted");
}

#[sqlx::test]
async fn cannot_act_on_self_owner_or_moderator(pool: PgPool) {
    let c = cast(&pool).await;
    // A moderator on another moderator: not even a dismissal.
    let about_moderator = report(&pool, c.bia.id, c.other.id).await;
    for decision in [dismiss(), sanction("chat_mute", "hour1"), reset()] {
        let answer = decide(&c.app, &c.moderator, about_moderator, &decision).await;
        assert_eq!(answer, refused(403, "target_is_moderator"));
    }
    assert_untouched(&pool, about_moderator).await;

    // The owner on themself, and on another owner.
    let about_owner = report(&pool, c.bia.id, c.owner.id).await;
    for decision in [sanction("ban", "day1"), reset()] {
        let answer = decide(&c.app, &c.owner, about_owner, &decision).await;
        assert_eq!(answer, refused(403, "own_account"));
    }
    let settings = Settings {
        owners: [
            github_id(&pool, c.owner.id).await,
            github_id(&pool, c.ana.id).await,
        ]
        .into_iter()
        .collect(),
        ..c.settings.clone()
    };
    let two_owners = app_with(settings, Some(pool.clone()));
    let about_second = report(&pool, c.bia.id, c.ana.id).await;
    for decision in [sanction("ban", "day1"), reset()] {
        let answer = decide(&two_owners, &c.owner, about_second, &decision).await;
        assert_eq!(answer, refused(403, "target_is_owner"));
    }
    for (account, name) in [(&c.other, "Nadia"), (&c.owner, "Olga"), (&c.ana, "Ana")] {
        let stored = name_and_message(&pool, account.id).await;
        assert_eq!(stored, not_reset(name));
    }
    assert_untouched(&pool, about_owner).await;
    assert_untouched(&pool, about_second).await;

    // The owner may act on a moderator.
    assert_eq!(
        decide(&c.app, &c.owner, about_moderator, &dismiss()).await,
        DONE
    );
}

/// The target became a moderator after the report was opened, but before the
/// decision got the account's lock: the role as of then counts.
#[sqlx::test]
async fn target_role_is_read_under_the_lock(pool: PgPool) {
    let c = cast(&pool).await;
    let id = report(&pool, c.bia.id, c.ana.id).await;
    let mut held = pool.begin().await.unwrap();
    for sql in [
        "SELECT 1 FROM accounts WHERE id = $1 FOR UPDATE",
        "INSERT INTO moderators (account_id) VALUES ($1)",
    ] {
        sqlx::query(sql)
            .bind(c.ana.id)
            .execute(&mut *held)
            .await
            .unwrap();
    }
    let running = start_decide(&c.app, &c.moderator, id, sanction("ban", "day1"));
    until_waiting(&pool, 1).await;
    held.commit().await.unwrap();
    assert_eq!(finish(running).await, refused(403, "target_is_moderator"));
    assert_untouched(&pool, id).await;
}

#[sqlx::test]
async fn report_about_the_owner_only_dismissed_by_the_owner(pool: PgPool) {
    let c = cast(&pool).await;
    let id = report(&pool, c.bia.id, c.owner.id).await;
    let answer = decide(&c.app, &c.moderator, id, &dismiss()).await;
    assert_eq!(answer, refused(404, "not_found"));
    let answer = decide(&c.app, &c.owner, id, &sanction("chat_mute", "hour1")).await;
    assert_eq!(answer, refused(403, "own_account"));
    assert_untouched(&pool, id).await;
    assert_eq!(decide(&c.app, &c.owner, id, &dismiss()).await, DONE);
    assert_eq!(status_of(&pool, id).await.0, "dismissed");
}

/// A ban takes the role away in the same transaction, a mute does not.
#[sqlx::test]
async fn banning_a_moderator_removes_the_role(pool: PgPool) {
    let c = cast(&pool).await;
    let is_moderator = async || -> bool {
        sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM moderators WHERE account_id = $1)")
            .bind(c.other.id)
            .fetch_one(&pool)
            .await
            .unwrap()
    };
    let id = report(&pool, c.bia.id, c.other.id).await;
    let answer = decide(&c.app, &c.owner, id, &sanction("chat_mute", "hour1")).await;
    assert_eq!(answer, DONE);
    assert!(is_moderator().await, "a mute keeps the role");

    let id = report(&pool, c.bia.id, c.other.id).await;
    assert_eq!(
        decide(&c.app, &c.owner, id, &sanction("ban", "day1")).await,
        DONE
    );
    assert!(!is_moderator().await);
    assert_eq!(
        kinds(&pool).await,
        ["sanctioned", "sanctioned", "moderator_removed"]
    );
    let banned = last_sanction(&pool).await;

    // The end of the ban does not give it back.
    assert_eq!(lift(&c.app, &c.owner, banned).await, DONE);
    let answer = get(&c.app, "/mod/reports", &c.other).await;
    assert_eq!(answer, refused(403, "no_role"));

    // Whoever had no role loses none.
    let id = report(&pool, c.bia.id, c.ana.id).await;
    assert_eq!(
        decide(&c.app, &c.owner, id, &sanction("ban", "day1")).await,
        DONE
    );
    assert_eq!(kinds(&pool).await.last().unwrap(), "sanctioned");
}

#[sqlx::test]
async fn longer_sanction_leaves_the_report_open(pool: PgPool) {
    let c = cast(&pool).await;
    let first = report(&pool, c.bia.id, c.ana.id).await;
    let second = report(&pool, c.bia.id, c.ana.id).await;
    let long = sanction("ban", "days30");
    assert_eq!(decide(&c.app, &c.other, first, &long).await, DONE);
    let short = sanction("ban", "day1");
    let answer = decide(&c.app, &c.moderator, second, &short).await;
    assert_eq!(answer, refused(409, "longer_active"));
    assert_eq!(status_of(&pool, second).await, ("open".to_string(), false));
    assert_eq!(kinds(&pool).await, ["sanctioned"]);
    assert_eq!(decide(&c.app, &c.owner, second, &short).await, DONE);
}

#[sqlx::test]
async fn deleted_target_only_dismiss(pool: PgPool) {
    let c = cast(&pool).await;
    let id = report(&pool, c.bia.id, c.ana.id).await;
    run(&pool, DELETE_ACCOUNT, c.ana.id).await;
    for who in [&c.moderator, &c.owner] {
        for decision in [sanction("ban", "day1"), reset()] {
            let answer = decide(&c.app, who, id, &decision).await;
            assert_eq!(answer, refused(409, "account_gone"));
        }
    }
    assert_untouched(&pool, id).await;
    assert_eq!(decide(&c.app, &c.moderator, id, &dismiss()).await, DONE);
}

/// An account is deleted while a decision about it waits. The deletion has
/// the account and still needs the report: a decision that held the report
/// already would leave the two waiting for each other.
#[sqlx::test]
async fn decision_racing_a_deletion(pool: PgPool) {
    race_a_deletion(&pool, sanction("ban", "day1")).await;
}

#[sqlx::test]
async fn name_reset_racing_a_deletion(pool: PgPool) {
    race_a_deletion(&pool, reset()).await;
}

async fn race_a_deletion(pool: &PgPool, decision: Value) {
    let c = cast(pool).await;
    // Who is deleted, and what the decision then answers.
    for (deleted, answer) in [
        (c.ana.id, refused(409, "account_gone")),
        (c.bia.id, refused(404, "not_found")),
        (c.moderator.id, SIGNED_OUT),
    ] {
        // The last one filed the report too, so it goes with the account.
        let (reporter, target) = match deleted {
            id if id == c.ana.id => (c.bia.id, c.ana.id),
            id => (id, c.other.id),
        };
        let id = report(pool, reporter, target).await;
        if target == c.other.id {
            // Not a moderator any more, or the decision would stop there.
            run(pool, "DELETE FROM moderators WHERE account_id = $1", target).await;
        }
        let mut deletion = pool.begin().await.unwrap();
        // Bia's account is not one the decision locks: there it is the
        // report that is held.
        let first = if deleted == c.bia.id {
            DELETE_ACCOUNT
        } else {
            "SELECT 1 FROM accounts WHERE id = $1 FOR UPDATE"
        };
        sqlx::query(first)
            .bind(deleted)
            .execute(&mut *deletion)
            .await
            .unwrap();
        let running = start_decide(&c.app, &c.moderator, id, decision.clone());
        until_waiting(pool, 1).await;
        sqlx::query(DELETE_ACCOUNT)
            .bind(deleted)
            .execute(&mut *deletion)
            .await
            .unwrap();
        deletion.commit().await.unwrap();
        assert_eq!(finish(running).await, answer);
        assert_eq!(
            scalar::<i64>(pool, "SELECT count(*) FROM sanctions").await,
            0
        );
        assert!(kinds(pool).await.is_empty());
    }
}

/// Takes the role of `account` away in `tx`, by a ban or by a removal, with
/// the account's lock, as whatever does it must take it.
async fn lose_role(tx: &mut PgTransaction<'_>, account: i64, by_a_ban: bool) {
    sqlx::query("SELECT 1 FROM accounts WHERE id = $1 FOR NO KEY UPDATE")
        .bind(account)
        .execute(&mut **tx)
        .await
        .unwrap();
    if by_a_ban {
        let ban = NewSanction {
            target: account,
            report: None,
            kind: SanctionKind::Ban,
            rule: ReportCategory::Spam,
            message: ModMessage::parse("Please stop.").unwrap(),
            length: SanctionLength::Day1,
            actor: account,
            actor_role: Role::Owner,
        };
        apply(tx, &ban).await.unwrap();
    }
    sqlx::query("DELETE FROM moderators WHERE account_id = $1")
        .bind(account)
        .execute(&mut **tx)
        .await
        .unwrap();
}

/// The guard let the moderator in, and their ban or removal commits while
/// the decision waits: they get the guard's own answer, and nothing is
/// stored.
#[sqlx::test]
async fn role_lost_while_deciding(pool: PgPool) {
    let c = cast(&pool).await;
    for (who, by_a_ban, reason) in [(&c.moderator, false, "no_role"), (&c.other, true, "banned")] {
        for decision in [dismiss(), sanction("ban", "day1"), reset()] {
            // The role back, for the second decision.
            for sql in [
                "UPDATE sanctions SET lifted_at = now() WHERE account_id = $1",
                "INSERT INTO moderators (account_id) VALUES ($1) ON CONFLICT DO NOTHING",
            ] {
                run(&pool, sql, who.id).await;
            }

            let id = report(&pool, c.bia.id, c.ana.id).await;
            let mut losing = pool.begin().await.unwrap();
            lose_role(&mut losing, who.id, by_a_ban).await;
            let running = start_decide(&c.app, who, id, decision);
            until_waiting(&pool, 1).await;
            losing.commit().await.unwrap();
            assert_eq!(finish(running).await, refused(403, reason));
            assert_eq!(status_of(&pool, id).await, ("open".to_string(), false));
            let decided: i64 = scalar(
                &pool,
                "SELECT count(*) FROM mod_actions WHERE report_id IS NOT NULL",
            )
            .await;
            assert_eq!(decided, 0);
        }
    }
}

/// Two moderators decide about each other at the same moment. Whichever
/// asks first, neither has one account's lock while it waits for the
/// other's: PostgreSQL would end one of them, and that is a 500.
#[sqlx::test]
async fn crossed_decisions_do_not_deadlock(pool: PgPool) {
    let c = cast(&pool).await;
    let about_other = report(&pool, c.bia.id, c.other.id).await;
    let about_moderator = report(&pool, c.bia.id, c.moderator.id).await;
    let mut crossed = [(&c.moderator, about_other), (&c.other, about_moderator)];
    for _ in 0..2 {
        for account in [c.moderator.id, c.other.id] {
            let mut held = pool.begin().await.unwrap();
            sqlx::query("SELECT 1 FROM accounts WHERE id = $1 FOR UPDATE")
                .bind(account)
                .execute(&mut *held)
                .await
                .unwrap();
            // PostgreSQL gives the lock to them in the order they asked.
            let mut running = Vec::new();
            for (n, (who, id)) in (1..).zip(crossed) {
                running.push(start_decide(&c.app, who, id, sanction("ban", "day1")));
                until_waiting(&pool, n).await;
            }
            held.rollback().await.unwrap();
            for request in running {
                assert_eq!(finish(request).await, refused(403, "target_is_moderator"));
            }
        }
        crossed.reverse();
    }
    assert_untouched(&pool, about_other).await;
    assert_untouched(&pool, about_moderator).await;
}

// ---------------------------------------------------------------------------
// Lifting
// ---------------------------------------------------------------------------

/// A sanction of Ana that `who` gave.
async fn given_by(pool: &PgPool, c: &Cast, who: &Who) -> i64 {
    let id = report(pool, c.bia.id, c.ana.id).await;
    assert_eq!(
        decide(&c.app, who, id, &sanction("ban", "day1")).await,
        DONE
    );
    last_sanction(pool).await
}

#[sqlx::test]
async fn lift_only_own_or_owner(pool: PgPool) {
    let c = cast(&pool).await;
    let own = given_by(&pool, &c, &c.moderator).await;
    // About the moderator, and one that does not exist: the same answer, so
    // neither says which it is.
    let about = report(&pool, c.bia.id, c.other.id).await;
    let answer = decide(&c.app, &c.owner, about, &sanction("chat_mute", "hour1")).await;
    assert_eq!(answer, DONE);
    let about_other = last_sanction(&pool).await;
    for id in [own, about_other, 999] {
        assert_eq!(lift(&c.app, &c.other, id).await, refused(403, "not_yours"));
    }
    assert_eq!(lift(&c.app, &c.owner, 999).await, refused(404, "not_found"));

    assert_eq!(lift(&c.app, &c.moderator, own).await, DONE);
    let not_active = refused(409, "not_active");
    assert_eq!(lift(&c.app, &c.moderator, own).await, not_active);
    assert_eq!(lift(&c.app, &c.owner, own).await, not_active);
    // Not active either, and still not theirs.
    assert_eq!(lift(&c.app, &c.other, own).await, refused(403, "not_yours"));
    let row: (i64, i64, bool, i64) = sqlx::query_as(
        "SELECT actor_id, target_id, report_id IS NOT NULL, sanction_id
         FROM mod_actions WHERE kind = 'lifted'",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(row, (c.moderator.id, c.ana.id, true, own));

    // The owner lifts anyone's, also once the giver's account, the report
    // and the player's account are gone.
    let id = given_by(&pool, &c, &c.moderator).await;
    assert_eq!(lift(&c.app, &c.owner, id).await, DONE);
    let id = given_by(&pool, &c, &c.moderator).await;
    for gone in [c.moderator.id, c.bia.id, c.ana.id] {
        run(&pool, DELETE_ACCOUNT, gone).await;
    }
    assert_eq!(lift(&c.app, &c.owner, id).await, DONE);
    let last: Vec<HistoryEntry> = read(&c.app, "/mod/history", &c.owner).await;
    assert_eq!(last[0].action, ModAction::Lifted);
    assert_eq!((&last[0].target, last[0].report_id), (&None, None));
    let bad = call(
        &c.app,
        "POST",
        "/mod/sanctions/x/lift",
        Some(&c.owner.cookie),
        "",
    )
    .await;
    assert_eq!(bad, refused(400, "bad_request"));
}

/// The account is deleted while the lift waits for it: the sanction stays,
/// without its account, and the lift ends it.
#[sqlx::test]
async fn lift_racing_a_deletion(pool: PgPool) {
    let c = cast(&pool).await;
    let id = given_by(&pool, &c, &c.moderator).await;
    let mut deletion = pool.begin().await.unwrap();
    sqlx::query("SELECT 1 FROM accounts WHERE id = $1 FOR UPDATE")
        .bind(c.ana.id)
        .execute(&mut *deletion)
        .await
        .unwrap();
    let running = start_lift(&c.app, &c.moderator, id);
    until_waiting(&pool, 1).await;
    sqlx::query(DELETE_ACCOUNT)
        .bind(c.ana.id)
        .execute(&mut *deletion)
        .await
        .unwrap();
    deletion.commit().await.unwrap();
    assert_eq!(finish(running).await, DONE);
    assert_eq!(kinds(&pool).await, ["sanctioned", "lifted"]);
}

/// As `role_lost_while_deciding`, for a lift of the moderator's own sanction.
#[sqlx::test]
async fn role_lost_while_lifting(pool: PgPool) {
    let c = cast(&pool).await;
    for (who, by_a_ban, reason) in [(&c.moderator, false, "no_role"), (&c.other, true, "banned")] {
        let id = given_by(&pool, &c, who).await;
        let mut losing = pool.begin().await.unwrap();
        lose_role(&mut losing, who.id, by_a_ban).await;
        let running = start_lift(&c.app, who, id);
        until_waiting(&pool, 1).await;
        losing.commit().await.unwrap();
        assert_eq!(finish(running).await, refused(403, reason));
        assert_not_lifted(&pool, id).await;
    }
}

/// A mute from before the account became an owner: another owner may lift
/// it, its own may not.
#[sqlx::test]
async fn owner_cannot_lift_their_own_sanction(pool: PgPool) {
    let c = cast(&pool).await;
    let report = report(&pool, c.bia.id, c.ana.id).await;
    let mute = sanction("chat_mute", "days7");
    assert_eq!(decide(&c.app, &c.moderator, report, &mute).await, DONE);
    let id = last_sanction(&pool).await;
    let settings = Settings {
        owners: [
            github_id(&pool, c.owner.id).await,
            github_id(&pool, c.ana.id).await,
        ]
        .into_iter()
        .collect(),
        ..c.settings.clone()
    };
    let two_owners = app_with(settings, Some(pool.clone()));
    let own_account = refused(403, "own_account");
    assert_eq!(lift(&two_owners, &c.ana, id).await, own_account);
    assert_not_lifted(&pool, id).await;
    assert_eq!(lift(&two_owners, &c.owner, id).await, DONE);
}

/// The sanction still holds, and the history has no lift.
async fn assert_not_lifted(pool: &PgPool, sanction: i64) {
    let holds: bool = sqlx::query_scalar("SELECT lifted_at IS NULL FROM sanctions WHERE id = $1")
        .bind(sanction)
        .fetch_one(pool)
        .await
        .unwrap();
    assert!(holds);
    assert!(!kinds(pool).await.contains(&"lifted".to_string()));
}

// ---------------------------------------------------------------------------
// The history
// ---------------------------------------------------------------------------

#[sqlx::test]
async fn history_pages_and_whose(pool: PgPool) {
    let c = cast(&pool).await;
    for _ in 0..32 {
        let id = report(&pool, c.bia.id, c.ana.id).await;
        assert_eq!(decide(&c.app, &c.moderator, id, &dismiss()).await, DONE);
    }
    let id = report(&pool, c.bia.id, c.ana.id).await;
    assert_eq!(
        decide(&c.app, &c.other, id, &sanction("ban", "day1")).await,
        DONE
    );
    // Kinds this server does not know, among the newest.
    sqlx::query("ALTER TABLE mod_actions DROP CONSTRAINT mod_actions_kind_check")
        .execute(&pool)
        .await
        .unwrap();
    for _ in 0..3 {
        run(
            &pool,
            "INSERT INTO mod_actions (actor_id, kind) VALUES ($1, 'later')",
            c.moderator.id,
        )
        .await;
    }

    let page =
        async |uri: String, who: &Who| -> Vec<HistoryEntry> { read(&c.app, &uri, who).await };
    let first = page("/mod/history".to_string(), &c.owner).await;
    assert_eq!(first.len(), 30, "a full page");
    assert!(first.is_sorted_by(|a, b| a.id > b.id), "newest first");
    let sanctioned = &first[0];
    assert_eq!(sanctioned.action, ModAction::Sanctioned);
    assert_eq!(sanctioned.actor.as_deref(), Some("Nadia"));
    assert_eq!(sanctioned.target.as_deref(), Some("Ana"));
    assert_eq!(sanctioned.report_id, Some(id));
    let given = sanctioned.sanction.as_ref().unwrap();
    assert_eq!(
        (given.kind, given.rule),
        (SanctionKind::Ban, ReportCategory::Spam)
    );
    assert!(given.starts_at < given.ends_at && given.lifted_at.is_none());
    let rest = page(format!("/mod/history?before={}", first[29].id), &c.owner).await;
    assert_eq!(rest.len(), 3);
    assert!(rest[0].id < first[29].id);

    // A moderator reads their own only.
    let own = page("/mod/history".to_string(), &c.other).await;
    assert_eq!(own.len(), 1);
    assert_eq!(own[0].id, sanctioned.id);
    let own = page("/mod/history".to_string(), &c.moderator).await;
    assert!(own.iter().all(|e| e.actor.as_deref() == Some("Mauro")));

    for query in ["before=x", "before=", "after=3"] {
        let answer = get(&c.app, &format!("/mod/history?{query}"), &c.owner).await;
        assert_eq!(answer, refused(400, "bad_request"), "{query}");
    }

    // Deleted accounts leave the entry, without the name.
    run(&pool, DELETE_ACCOUNT, c.other.id).await;
    run(&pool, DELETE_ACCOUNT, c.ana.id).await;
    let first = page("/mod/history".to_string(), &c.owner).await;
    assert_eq!(
        (first[0].id, &first[0].actor, &first[0].target),
        (sanctioned.id, &None, &None)
    );
}

/// What was reported, decided and lifted about a moderator is in the owner's
/// history and nowhere in theirs.
#[sqlx::test]
async fn history_says_nothing_about_the_reader(pool: PgPool) {
    let c = cast(&pool).await;
    let id = report(&pool, c.bia.id, c.moderator.id).await;
    assert_eq!(
        get(&c.app, &format!("/mod/reports/{id}"), &c.other).await.0,
        StatusCode::OK
    );
    let answer = decide(&c.app, &c.owner, id, &sanction("chat_mute", "hour1")).await;
    assert_eq!(answer, DONE);
    assert_eq!(
        lift(&c.app, &c.owner, last_sanction(&pool).await).await,
        DONE
    );

    let own: Vec<HistoryEntry> = read(&c.app, "/mod/history", &c.moderator).await;
    assert_eq!(own, []);
    let all: Vec<HistoryEntry> = read(&c.app, "/mod/history", &c.owner).await;
    assert_eq!(all.len(), 3);
}

// ---------------------------------------------------------------------------
// The open connection
// ---------------------------------------------------------------------------

/// `POST` over the network to a running server, whose rooms have the
/// connection to tell; returns the status.
async fn post(addr: std::net::SocketAddr, uri: &str, who: &Who, body: &Value) -> u16 {
    let body = body.to_string();
    let request = format!(
        "POST {uri} HTTP/1.1\r\nHost: test\r\nOrigin: {CLIENT_ORIGIN}\r\nCookie: {}\r\n\
         Content-Length: {}\r\nConnection: close\r\n\r\n{body}",
        who.cookie,
        body.len()
    );
    let mut stream = tokio::net::TcpStream::connect(addr).await.unwrap();
    stream.write_all(request.as_bytes()).await.unwrap();
    let mut answer = String::new();
    stream.read_to_string(&mut answer).await.unwrap();
    answer.split(' ').nth(1).unwrap().parse().unwrap()
}

async fn next_access(player: &mut Player) -> ChatAccess {
    let told = async {
        loop {
            if let ServerMsg::ChatAccess { access } = next_msg(&mut player.client).await {
                return access;
            }
        }
    };
    tokio::time::timeout(LIMIT, told).await.expect("told")
}

#[sqlx::test]
async fn connection_is_told_after_decide_and_lift(pool: PgPool) {
    let c = cast(&pool).await;
    let addr = spawn_server(c.settings.clone(), Some(pool.clone())).await;
    let mut ana = join(addr, Some(&c.ana.cookie), Lang::Pt).await;
    let decide = |id: i64| format!("/mod/reports/{id}/decide");

    let id = report(&pool, c.bia.id, c.ana.id).await;
    let mute = sanction("chat_mute", "hour1");
    assert_eq!(post(addr, &decide(id), &c.moderator, &mute).await, 204);
    let until = active_mute(&pool, c.ana.id).await.ends_at;
    assert_eq!(next_access(&mut ana).await, ChatAccess::Muted { until });
    let uri = format!("/mod/sanctions/{}/lift", last_sanction(&pool).await);
    assert_eq!(post(addr, &uri, &c.moderator, &Value::Null).await, 204);
    assert_eq!(next_access(&mut ana).await, ChatAccess::Open);

    // The commit fails, and from here that looks like a lost answer. The
    // connection reads again: it finds a mute nobody had told it about.
    for sql in [
        "CREATE FUNCTION fail() RETURNS trigger LANGUAGE plpgsql AS
             $$ BEGIN RAISE EXCEPTION 'no commit'; END $$",
        "CREATE CONSTRAINT TRIGGER fail AFTER INSERT ON mod_actions
             DEFERRABLE INITIALLY DEFERRED FOR EACH ROW
             WHEN (NEW.kind = 'sanctioned' AND NEW.report_id IS NOT NULL)
             EXECUTE FUNCTION fail()",
    ] {
        sqlx::query(sql).execute(&pool).await.unwrap();
    }
    crate::support::moderation::mute(&pool, c.ana.id, SanctionLength::Hour1).await;
    let id = report(&pool, c.bia.id, c.ana.id).await;
    let ban = sanction("ban", "day1");
    assert_eq!(post(addr, &decide(id), &c.moderator, &ban).await, 500);
    assert_eq!(status_of(&pool, id).await.0, "open");
    let until = active_mute(&pool, c.ana.id).await.ends_at;
    assert_eq!(next_access(&mut ana).await, ChatAccess::Muted { until });
}

/// `/me` as the client reads it: the panel's entry shows only with a role.
async fn me(app: &Router, method: &str, uri: &str, who: &Who, body: &str) -> Value {
    let request = Request::builder()
        .method(method)
        .uri(uri)
        .header(header::ORIGIN, CLIENT_ORIGIN)
        .header(header::COOKIE, &who.cookie)
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(body.to_string()))
        .unwrap();
    let response = app.clone().oneshot(request).await.unwrap();
    assert_eq!(response.status(), StatusCode::OK, "{method} {uri}");
    let bytes = axum::body::to_bytes(response.into_body(), 1 << 20)
        .await
        .unwrap();
    serde_json::from_slice(&bytes).unwrap()
}

/// Under old terms a moderator plays as a guest, and so does the owner:
/// neither has a panel until they accept the new ones (M9 Task 19).
#[sqlx::test]
async fn old_terms_close_the_panel(pool: PgPool) {
    let c = cast(&pool).await;
    sqlx::query("UPDATE accounts SET terms_version = 'old'")
        .execute(&pool)
        .await
        .unwrap();
    let accept = json!({ "version": TERMS_VERSION }).to_string();
    for (who, role) in [(&c.owner, "owner"), (&c.moderator, "moderator")] {
        let view = me(&c.app, "GET", "/me", who, "").await;
        assert_eq!(view.get("role"), Some(&Value::Null), "{role}");
        assert_eq!(view["needs_terms"], true, "{role}");
        let answer = get(&c.app, "/mod/history", who).await;
        assert_eq!(answer, refused(403, "terms"), "{role}");

        let view = me(&c.app, "POST", "/me/terms", who, &accept).await;
        assert_eq!(view["role"], role);
        let (status, _) = get(&c.app, "/mod/history", who).await;
        assert_eq!(status, StatusCode::OK, "{role}");
    }
    // Who has no role learns nothing about the panel's own rule.
    let answer = get(&c.app, "/mod/history", &c.ana).await;
    assert_eq!(answer, refused(403, "no_role"));
}

#[sqlx::test]
async fn me_tells_the_role(pool: PgPool) {
    let c = cast(&pool).await;
    // A ban made by hand can leave the row in `moderators`: the ban alone
    // must hide the role.
    ban(&pool, c.other.id, SanctionLength::Day1).await;
    sqlx::query("INSERT INTO moderators (account_id) VALUES ($1) ON CONFLICT DO NOTHING")
        .bind(c.other.id)
        .execute(&pool)
        .await
        .unwrap();
    for (who, role) in [
        (&c.owner, json!("owner")),
        (&c.moderator, json!("moderator")),
        (&c.ana, Value::Null),
        (&c.other, Value::Null),
    ] {
        let view = me(&c.app, "GET", "/me", who, "").await;
        // `get`, not `[]`: a missing field would read as `null` too.
        assert_eq!(view.get("role"), Some(&role), "account {}", who.id);
        assert_eq!(view["ban"].is_null(), who.id != c.other.id);
    }
    // The answer to a saved profile starts the game too.
    let profile = json!({
        "name": "Mauro", "lang": "pt", "track": "rust", "accept_terms": TERMS_VERSION,
    });
    let view = me(
        &c.app,
        "POST",
        "/me/profile",
        &c.moderator,
        &profile.to_string(),
    )
    .await;
    assert_eq!(view.get("role"), Some(&json!("moderator")));
}
