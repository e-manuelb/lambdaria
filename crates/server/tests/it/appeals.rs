//! Appeals and the reporter's answer (M9 Task 13): what a player may send and
//! read back, what an owner decides, and what a reporter is told.
//!
//! They need a PostgreSQL through `DATABASE_URL`, as in `tests/it/chat.rs`;
//! each gets a fresh database with the migrations applied. Where two
//! requests race, the test holds a lock both need, so their order does not
//! depend on the machine.

use std::net::SocketAddr;
use std::time::Duration;

use axum::Router;
use axum::body::Body;
use axum::http::{Request, StatusCode, header};
use lambdaria_server::moderation::sanctions::{SanctionError, apply};
use lambdaria_server::retention::Rule;
use lambdaria_server::{Settings, app_with};
use lambdaria_shared::moderation::{AppealEntry, OwnReport, SanctionKind, SanctionLength};
use lambdaria_shared::protocol::{ChatAccess, Lang, ServerMsg};
use serde_json::{Value, json};
use sqlx::PgPool;
use sqlx::postgres::PgTransaction;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::task::JoinHandle;
use tower::ServiceExt;

use crate::support::capture::capture_errors;
use crate::support::chat::{CLIENT_ORIGIN, account, join, next_msg, settings, spawn_server};
use crate::support::locks::{connection, lock_table, lock_waits, pool_of, waits_with};
use crate::support::moderation::{
    DETAILS, TOLD, active_mute, appoint, ban, github_id, lift_now, mark_of, marks, mute,
    new_sanction, purge, report,
};

/// Far above any wait in these tests, and below the 30 seconds after which
/// a connection reads its sanctions without being told.
const LIMIT: Duration = Duration::from_secs(20);

/// What Ana writes.
const TEXT: &str = "It was a quote from the lesson.";

struct Who {
    id: i64,
    cookie: String,
}

/// The people of a test: two owners, a moderator and two players.
struct Cast {
    owner: Who,
    second: Who,
    moderator: Who,
    ana: Who,
    bia: Who,
    settings: Settings,
    app: Router,
}

async fn cast(pool: &PgPool) -> Cast {
    // Ids like no other number here, so that an answer can be searched for
    // them.
    for sql in [
        "ALTER TABLE accounts ALTER COLUMN id RESTART WITH 7300001",
        "ALTER TABLE sanctions ALTER COLUMN id RESTART WITH 9500001",
    ] {
        sqlx::query(sql).execute(pool).await.unwrap();
    }
    let who = async |name: &str| {
        let (id, cookie) = account(pool, name, Lang::Pt, 0).await;
        sqlx::query("UPDATE auth_identities SET login = 'login-' || login WHERE account_id = $1")
            .bind(id)
            .execute(pool)
            .await
            .unwrap();
        Who { id, cookie }
    };
    let owner = who("Olga").await;
    let second = who("Otto").await;
    let moderator = who("Mauro").await;
    appoint(pool, moderator.id).await;
    let settings = Settings {
        owners: [
            github_id(pool, owner.id).await,
            github_id(pool, second.id).await,
        ]
        .into_iter()
        .collect(),
        // No connection reads again by itself here: only a notice can tell.
        sanctions_check: Duration::from_secs(3_600),
        ..settings()
    };
    Cast {
        ana: who("Ana").await,
        bia: who("Bia").await,
        app: app_with(settings.clone(), Some(pool.clone())),
        owner,
        second,
        moderator,
        settings,
    }
}

/// One more player, for a test that needs a fresh one each time.
async fn player(pool: &PgPool, name: &str) -> Who {
    let (id, cookie) = account(pool, name, Lang::Pt, 0).await;
    Who { id, cookie }
}

type Answer = (StatusCode, Value);

/// One request; the status, the `Cache-Control` and the body as text.
async fn raw(
    app: &Router,
    origin: &str,
    method: &str,
    uri: &str,
    cookie: Option<&str>,
    body: &str,
) -> (StatusCode, Option<String>, String) {
    let mut request = Request::builder()
        .method(method)
        .uri(uri)
        .header(header::ORIGIN, origin);
    if let Some(cookie) = cookie {
        request = request.header(header::COOKIE, cookie);
    }
    let request = request.body(Body::from(body.to_string())).unwrap();
    let response = app.clone().oneshot(request).await.unwrap();
    let status = response.status();
    let cache = response
        .headers()
        .get(header::CACHE_CONTROL)
        .map(|value| value.to_str().unwrap().to_string());
    let bytes = axum::body::to_bytes(response.into_body(), 1 << 20)
        .await
        .unwrap();
    (status, cache, String::from_utf8(bytes.to_vec()).unwrap())
}

async fn call(app: &Router, method: &str, uri: &str, who: &Who, body: &str) -> Answer {
    let (status, _, text) = raw(app, CLIENT_ORIGIN, method, uri, Some(&who.cookie), body).await;
    (status, serde_json::from_str(&text).unwrap_or_default())
}

/// The body of a `GET` that works.
async fn read(app: &Router, uri: &str, who: &Who) -> Value {
    let (status, body) = call(app, "GET", uri, who, "").await;
    assert_eq!(status, StatusCode::OK, "{uri}: {body}");
    body
}

fn refused(status: u16, reason: &str) -> Answer {
    let status = StatusCode::from_u16(status).unwrap();
    (status, json!({"reason": reason}))
}

const DONE: Answer = (StatusCode::NO_CONTENT, Value::Null);
const FAILED: Answer = (StatusCode::INTERNAL_SERVER_ERROR, Value::Null);
const SIGNED_OUT: Answer = (StatusCode::UNAUTHORIZED, Value::Null);

async fn appeal(app: &Router, who: &Who, sanction: i64, text: &str) -> Answer {
    let body = json!({"sanction": sanction, "text": text}).to_string();
    call(app, "POST", "/me/appeal", who, &body).await
}

async fn decide(app: &Router, who: &Who, sanction: i64, outcome: &str) -> Answer {
    let uri = format!("/mod/appeals/{sanction}/decide");
    let body = json!({"outcome": outcome}).to_string();
    call(app, "POST", &uri, who, &body).await
}

async fn seen(app: &Router, who: &Who, ids: &[i64]) -> Answer {
    let body = json!({"ids": ids}).to_string();
    call(app, "POST", "/me/reports/seen", who, &body).await
}

async fn news(app: &Router, who: &Who) -> u64 {
    read(app, "/me", who).await["reports_news"]
        .as_u64()
        .unwrap()
}

/// The ids on the owner's list.
async fn waiting(app: &Router, who: &Who, uri: &str) -> Vec<i64> {
    let page: Vec<AppealEntry> = serde_json::from_value(read(app, uri, who).await).unwrap();
    page.into_iter().map(|entry| entry.id).collect()
}

/// A request that runs on its own.
fn start(app: &Router, who: &Who, uri: &str, body: Value) -> JoinHandle<Answer> {
    let (app, uri) = (app.clone(), uri.to_string());
    let who = Who {
        id: who.id,
        cookie: who.cookie.clone(),
    };
    tokio::spawn(async move { call(&app, "POST", &uri, &who, &body.to_string()).await })
}

fn start_appeal(app: &Router, who: &Who, sanction: i64) -> JoinHandle<Answer> {
    let body = json!({"sanction": sanction, "text": TEXT});
    start(app, who, "/me/appeal", body)
}

fn start_decide(app: &Router, who: &Who, sanction: i64, outcome: &str) -> JoinHandle<Answer> {
    let uri = format!("/mod/appeals/{sanction}/decide");
    start(app, who, &uri, json!({"outcome": outcome}))
}

fn start_lift(app: &Router, who: &Who, sanction: i64) -> JoinHandle<Answer> {
    let uri = format!("/mod/sanctions/{sanction}/lift");
    start(app, who, &uri, Value::Null)
}

fn start_delete(app: &Router, who: &Who) -> JoinHandle<Answer> {
    start(app, who, "/me/delete", json!({"confirm": true}))
}

async fn finish(running: JoinHandle<Answer>) -> Answer {
    tokio::time::timeout(LIMIT, running)
        .await
        .expect("an answer")
        .unwrap()
}

/// Waits until `n` queries of this test's database wait for a lock.
async fn until_waiting(pool: &PgPool, n: i64) {
    let waiting = async {
        while lock_waits(pool).await < n {
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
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

/// A transaction of the test's own that locks one row.
async fn hold(pool: &PgPool, sql: &'static str, id: i64) -> PgTransaction<'static> {
    let mut held = pool.begin().await.unwrap();
    sqlx::query(sql).bind(id).execute(&mut *held).await.unwrap();
    held
}

const ACCOUNT_ROW: &str = "SELECT 1 FROM accounts WHERE id = $1 FOR UPDATE";
const SANCTION_ROW: &str = "SELECT 1 FROM sanctions WHERE id = $1 FOR UPDATE";
const REPORT_ROW: &str = "SELECT 1 FROM reports WHERE id = $1 FOR UPDATE";
const DELETE_ACCOUNT: &str = "DELETE FROM accounts WHERE id = $1";
const END: &str = "UPDATE sanctions SET starts_at = now() - interval '2 days',
                          ends_at = now() - interval '1 second' WHERE id = $1";
const DISMISS: &str = "UPDATE reports SET status = 'dismissed', decided_at = now() WHERE id = $1";
const ACT: &str = "UPDATE reports SET status = 'acted', decided_at = now() WHERE id = $1";

/// Past the period of an open report, and of one that led to a sanction.
const OLD_REPORT: &str = "UPDATE reports SET created_at = now() - interval '91 days' WHERE id = $1";
const LONG_ENDED: &str = "UPDATE sanctions SET starts_at = now() - interval '92 days',
                                 ends_at = now() - interval '91 days' WHERE id = $1";

/// Ends a sanction at the moment it runs. For a request that already waits
/// for a lock, that is after its transaction began.
const END_NOW: &str = "UPDATE sanctions SET ends_at = clock_timestamp() WHERE id = $1";

/// A mute of `target` from a report by `reporter`, and its appeal. Returns
/// the report and the sanction.
async fn appealed_report(pool: &PgPool, app: &Router, reporter: &Who, target: &Who) -> (i64, i64) {
    let about = report(pool, reporter.id, target.id).await;
    let id = mute(pool, target.id, SanctionLength::Hour1).await;
    sqlx::query("UPDATE sanctions SET report_id = $2 WHERE id = $1")
        .bind(id)
        .bind(about)
        .execute(pool)
        .await
        .unwrap();
    assert_eq!(appeal(app, target, id, TEXT).await, DONE);
    (about, id)
}

/// The appeal as stored: the text, whether it was sent, the outcome, and
/// whether that has a date.
type Stored = (Option<String>, bool, Option<String>, bool);

async fn stored(pool: &PgPool, sanction: i64) -> Stored {
    sqlx::query_as(
        "SELECT appeal_text, appealed_at IS NOT NULL, appeal_outcome,
                appeal_decided_at IS NOT NULL
         FROM sanctions WHERE id = $1",
    )
    .bind(sanction)
    .fetch_one(pool)
    .await
    .unwrap()
}

fn appeal_row(text: Option<&str>, outcome: Option<&str>) -> Stored {
    (
        text.map(String::from),
        true,
        outcome.map(String::from),
        outcome.is_some(),
    )
}

const NO_APPEAL: Stored = (None, false, None, false);

/// The history since the test began, without the `sanctioned` rows: kind,
/// actor, target, report and sanction.
type HistoryRow = (String, Option<i64>, Option<i64>, Option<i64>, Option<i64>);

async fn history(pool: &PgPool) -> Vec<HistoryRow> {
    sqlx::query_as(
        "SELECT kind, actor_id, target_id, report_id, sanction_id FROM mod_actions
         WHERE kind <> 'sanctioned' ORDER BY id",
    )
    .fetch_all(pool)
    .await
    .unwrap()
}

// ---------------------------------------------------------------------------
// The player appeals
// ---------------------------------------------------------------------------

#[sqlx::test]
async fn one_appeal_per_sanction(pool: PgPool) {
    let c = cast(&pool).await;
    // A mute and a ban at once: one each.
    let muted = mute(&pool, c.ana.id, SanctionLength::Hour1).await;
    let banned = ban(&pool, c.ana.id, SanctionLength::Day1).await;
    assert_eq!(read(&c.app, "/me", &c.ana).await["appeals"], json!([]));
    for (id, text) in [(muted, TEXT), (banned, "And the ban too.")] {
        assert_eq!(appeal(&c.app, &c.ana, id, text).await, DONE);
        let again = appeal(&c.app, &c.ana, id, "Another one.").await;
        assert_eq!(again, refused(409, "already_appealed"));
        assert_eq!(stored(&pool, id).await, appeal_row(Some(text), None));
    }
    // What the player reads back: the newest first, and not the text.
    let me = read(&c.app, "/me", &c.ana).await;
    let sent = me["appeals"].as_array().unwrap();
    let sent_at: i64 = scalar(
        &pool,
        "SELECT floor(extract(epoch FROM max(appealed_at)))::bigint FROM sanctions",
    )
    .await;
    assert_eq!(
        sent[0],
        json!({"sanction": banned, "kind": "ban", "sent_at": sent_at})
    );
    assert_eq!(sent[1]["sanction"], muted);
    assert_eq!(sent[1]["kind"], "chat_mute");
    assert!(!me.to_string().contains(TEXT));

    // Kept: decided, and still only one.
    assert_eq!(decide(&c.app, &c.owner, banned, "kept").await, DONE);
    let again = appeal(&c.app, &c.ana, banned, TEXT).await;
    assert_eq!(again, refused(409, "already_appealed"));
}

#[sqlx::test]
async fn two_appeals_at_once_store_one(pool: PgPool) {
    let c = cast(&pool).await;
    let id = mute(&pool, c.ana.id, SanctionLength::Hour1).await;
    let held = hold(&pool, ACCOUNT_ROW, c.ana.id).await;
    let running = [
        start_appeal(&c.app, &c.ana, id),
        start_appeal(&c.app, &c.ana, id),
    ];
    until_waiting(&pool, 2).await;
    held.rollback().await.unwrap();
    let mut answers = Vec::new();
    for request in running {
        answers.push(finish(request).await);
    }
    answers.sort_by_key(|(status, _)| *status);
    assert_eq!(answers, [DONE, refused(409, "already_appealed")]);
}

#[sqlx::test]
async fn appeal_text_limits(pool: PgPool) {
    let c = cast(&pool).await;
    let id = mute(&pool, c.ana.id, SanctionLength::Hour1).await;
    // Counted in characters, not bytes: accents and an emoji.
    let longest = "çã🦀é".repeat(125);
    assert_eq!(longest.chars().count(), 500);
    for text in [
        format!("{longest}á"),
        String::new(),
        "   ".to_string(),
        "\u{200b}\u{200d}\u{2060}\u{feff}".to_string(),
        "\0".to_string(),
    ] {
        let answer = appeal(&c.app, &c.ana, id, &text).await;
        assert_eq!(answer, refused(400, "bad_request"), "{text:?}");
    }
    for body in [
        String::new(),
        "{}".to_string(),
        "[]".to_string(),
        "not json".to_string(),
        json!({"sanction": id}).to_string(),
        json!({"text": TEXT}).to_string(),
        json!({"sanction": "x", "text": TEXT}).to_string(),
        json!({"sanction": id, "text": TEXT, "kind": "ban"}).to_string(),
        // The values in order, without their names.
        json!([id, TEXT]).to_string(),
        format!(" \n{}", json!([id, TEXT])),
    ] {
        let answer = call(&c.app, "POST", "/me/appeal", &c.ana, &body).await;
        assert_eq!(answer, refused(400, "bad_request"), "{body}");
    }
    assert_eq!(stored(&pool, id).await, NO_APPEAL);
    assert_eq!(appeal(&c.app, &c.ana, id, &longest).await, DONE);
    assert_eq!(stored(&pool, id).await, appeal_row(Some(&longest), None));

    // PostgreSQL stores no NUL: inside a text it is cleaned away. A bad word
    // is not masked, since the owner must read what was written.
    let id = ban(&pool, c.ana.id, SanctionLength::Day1).await;
    let answer = appeal(&c.app, &c.ana, id, "  I said\0 porra\n once ").await;
    assert_eq!(answer, DONE);
    let (text, ..) = stored(&pool, id).await;
    let text = text.unwrap();
    assert!(text.contains("porra") && !text.contains('\0'), "{text:?}");
}

#[sqlx::test]
async fn banned_can_appeal(pool: PgPool) {
    let c = cast(&pool).await;
    ban(&pool, c.ana.id, SanctionLength::Days7).await;
    // As the client does: the id comes from `/me`.
    let me = read(&c.app, "/me", &c.ana).await;
    let id = me["ban"]["id"].as_i64().unwrap();
    assert_eq!(appeal(&c.app, &c.ana, id, TEXT).await, DONE);
    assert_eq!(stored(&pool, id).await, appeal_row(Some(TEXT), None));

    // The rest of this file's routes stay closed to them.
    let banned = refused(403, "banned");
    let list = call(&c.app, "GET", "/me/reports", &c.ana, "").await;
    assert_eq!(list, banned);
    assert_eq!(seen(&c.app, &c.ana, &[]).await, banned);
    // A guest has nothing to appeal.
    let guest = Who {
        id: 0,
        cookie: "x=y".to_string(),
    };
    assert_eq!(appeal(&c.app, &guest, id, TEXT).await, SIGNED_OUT);
}

#[sqlx::test]
async fn cannot_appeal_someone_elses(pool: PgPool) {
    let c = cast(&pool).await;
    let id = mute(&pool, c.ana.id, SanctionLength::Hour1).await;
    let foreign = appeal(&c.app, &c.bia, id, TEXT).await;
    let unknown = appeal(&c.app, &c.bia, 1, TEXT).await;
    assert_eq!(foreign, refused(404, "not_found"));
    assert_eq!(foreign, unknown);
    assert_eq!(stored(&pool, id).await, NO_APPEAL);

    // The same once there is something to give away.
    assert_eq!(appeal(&c.app, &c.ana, id, TEXT).await, DONE);
    assert_eq!(appeal(&c.app, &c.bia, id, TEXT).await, unknown);
    lift_now(&pool, id).await;
    assert_eq!(appeal(&c.app, &c.bia, id, TEXT).await, unknown);
}

#[sqlx::test]
async fn only_an_active_sanction_can_be_appealed(pool: PgPool) {
    let c = cast(&pool).await;
    let not_active = refused(409, "not_active");
    let ended = mute(&pool, c.ana.id, SanctionLength::Hour1).await;
    run(&pool, END, ended).await;
    let lifted = mute(&pool, c.ana.id, SanctionLength::Hour1).await;
    lift_now(&pool, lifted).await;
    let replaced = mute(&pool, c.ana.id, SanctionLength::Hour1).await;
    // Appealed before it was replaced: that it is over comes first.
    assert_eq!(appeal(&c.app, &c.ana, replaced, TEXT).await, DONE);
    let replacement = mute(&pool, c.ana.id, SanctionLength::Hours24).await;
    for id in [ended, lifted, replaced] {
        assert_eq!(appeal(&c.app, &c.ana, id, TEXT).await, not_active);
    }
    for id in [ended, lifted] {
        assert_eq!(stored(&pool, id).await, NO_APPEAL);
    }
    // The replaced one has no outcome, and is neither on the player's list
    // nor on the owner's.
    assert_eq!(stored(&pool, replaced).await, appeal_row(Some(TEXT), None));
    assert_eq!(read(&c.app, "/me", &c.ana).await["appeals"], json!([]));

    assert_eq!(appeal(&c.app, &c.ana, replacement, TEXT).await, DONE);
    assert_eq!(
        waiting(&c.app, &c.owner, "/mod/appeals").await,
        [replacement]
    );
}

/// The sanction is lifted while the appeal waits for the account.
#[sqlx::test]
async fn appeal_racing_a_lift(pool: PgPool) {
    let c = cast(&pool).await;
    let id = mute(&pool, c.ana.id, SanctionLength::Hour1).await;
    let mut lifting = hold(&pool, ACCOUNT_ROW, c.ana.id).await;
    let running = start_appeal(&c.app, &c.ana, id);
    until_waiting(&pool, 1).await;
    sqlx::query("UPDATE sanctions SET lifted_at = clock_timestamp() WHERE id = $1")
        .bind(id)
        .execute(&mut *lifting)
        .await
        .unwrap();
    lifting.commit().await.unwrap();
    assert_eq!(finish(running).await, refused(409, "not_active"));
    assert_eq!(stored(&pool, id).await, NO_APPEAL);
}

/// The sanction ends while the appeal waits: over, although it was active
/// when the request came in.
#[sqlx::test]
async fn appeal_of_a_sanction_that_ends_meanwhile(pool: PgPool) {
    let c = cast(&pool).await;
    let id = mute(&pool, c.ana.id, SanctionLength::Hour1).await;
    let held = hold(&pool, ACCOUNT_ROW, c.ana.id).await;
    let running = start_appeal(&c.app, &c.ana, id);
    until_waiting(&pool, 1).await;
    run(&pool, END_NOW, id).await;
    held.rollback().await.unwrap();
    assert_eq!(finish(running).await, refused(409, "not_active"));
    assert_eq!(stored(&pool, id).await, NO_APPEAL);
}

/// How long the player still reads the outcome.
#[sqlx::test]
async fn own_appeals_leave_after_30_days(pool: PgPool) {
    let c = cast(&pool).await;
    let mut ids = Vec::new();
    // Each replaces the one before, so only the last is still active.
    for _ in 0..4 {
        let id = mute(&pool, c.ana.id, SanctionLength::Hour1).await;
        assert_eq!(appeal(&c.app, &c.ana, id, TEXT).await, DONE);
        ids.push(id);
    }
    let decided = async |id: i64, ago: &str| {
        sqlx::query(
            "UPDATE sanctions SET appeal_outcome = 'kept', appeal_decided_at = now() - $2::interval
             WHERE id = $1",
        )
        .bind(id)
        .bind(ago)
        .execute(&pool)
        .await
        .unwrap();
    };
    decided(ids[0], "30 days").await;
    decided(ids[1], "29 days 23 hours 50 minutes").await;
    // Still active: it stays, however old the decision.
    decided(ids[3], "40 days").await;
    let me = read(&c.app, "/me", &c.ana).await;
    let shown: Vec<_> = me["appeals"]
        .as_array()
        .unwrap()
        .iter()
        .map(|appeal| (appeal["sanction"].as_i64().unwrap(), &appeal["outcome"]))
        .collect();
    let kept = json!("kept");
    assert_eq!(shown, [(ids[3], &kept), (ids[1], &kept)]);
}

// ---------------------------------------------------------------------------
// The owner decides
// ---------------------------------------------------------------------------

#[sqlx::test]
async fn only_the_owner_decides(pool: PgPool) {
    let c = cast(&pool).await;
    let id = mute(&pool, c.ana.id, SanctionLength::Hour1).await;
    assert_eq!(appeal(&c.app, &c.ana, id, TEXT).await, DONE);
    let uri = format!("/mod/appeals/{id}/decide");
    // Refused before the body and the path are read: a good one, a bad one
    // and an unknown id make no difference.
    let kept = r#"{"outcome": "kept"}"#;
    for (method, uri, body) in [
        ("POST", uri.as_str(), kept),
        ("POST", uri.as_str(), "not json"),
        ("POST", "/mod/appeals/x/decide", kept),
        ("GET", "/mod/appeals", ""),
        ("GET", "/mod/appeals?odd=1", ""),
    ] {
        let as_who = async |cookie: Option<&str>| {
            let (status, cache, text) = raw(&c.app, CLIENT_ORIGIN, method, uri, cookie, body).await;
            assert_eq!(cache.as_deref(), Some("no-store"));
            (status, serde_json::from_str(&text).unwrap_or_default())
        };
        assert_eq!(as_who(None).await, SIGNED_OUT, "{uri} {body}");
        assert_eq!(
            as_who(Some(&c.bia.cookie)).await,
            refused(403, "no_role"),
            "{uri} {body}"
        );
        assert_eq!(
            as_who(Some(&c.moderator.cookie)).await,
            refused(403, "owner_only"),
            "{uri} {body}"
        );
    }
    assert_eq!(stored(&pool, id).await, appeal_row(Some(TEXT), None));

    assert_eq!(decide(&c.app, &c.owner, id, "kept").await, DONE);
    assert_eq!(
        stored(&pool, id).await,
        appeal_row(Some(TEXT), Some("kept"))
    );
    // The sanction goes on, and only the decision is in the history.
    assert_eq!(active_mute(&pool, c.ana.id).await.id, id);
    let row = (
        "appeal_decided".to_string(),
        Some(c.owner.id),
        Some(c.ana.id),
        None,
        Some(id),
    );
    assert_eq!(history(&pool).await, [row]);
    assert_eq!(
        read(&c.app, "/me", &c.ana).await["appeals"][0]["outcome"],
        "kept"
    );
    // Once: not again, nor by another owner, nor with the other outcome.
    let decided = refused(409, "already_decided");
    assert_eq!(decide(&c.app, &c.owner, id, "kept").await, decided);
    assert_eq!(decide(&c.app, &c.second, id, "lifted").await, decided);
    // Decided and over: that it was decided comes first.
    lift_now(&pool, id).await;
    assert_eq!(decide(&c.app, &c.owner, id, "lifted").await, decided);
}

#[sqlx::test]
async fn decide_refusals(pool: PgPool) {
    let c = cast(&pool).await;
    let bad = refused(400, "bad_request");
    let missing = refused(404, "not_found");
    let id = mute(&pool, c.ana.id, SanctionLength::Hour1).await;
    // No such sanction, and one without an appeal.
    assert_eq!(decide(&c.app, &c.owner, 1, "kept").await, missing);
    assert_eq!(decide(&c.app, &c.owner, id, "kept").await, missing);

    assert_eq!(appeal(&c.app, &c.ana, id, TEXT).await, DONE);
    let uri = format!("/mod/appeals/{id}/decide");
    for (uri, body) in [
        (uri.as_str(), ""),
        (uri.as_str(), "{}"),
        (uri.as_str(), r#"{"outcome": "reduced"}"#),
        (uri.as_str(), r#"{"outcome": "kept", "note": "x"}"#),
        (uri.as_str(), r#"["kept"]"#),
        ("/mod/appeals/x/decide", r#"{"outcome": "kept"}"#),
    ] {
        assert_eq!(call(&c.app, "POST", uri, &c.owner, body).await, bad);
    }
    // Over before anyone decided: nothing is decided any more.
    run(&pool, END, id).await;
    let not_active = refused(409, "not_active");
    assert_eq!(decide(&c.app, &c.owner, id, "kept").await, not_active);
    assert_eq!(decide(&c.app, &c.owner, id, "lifted").await, not_active);
    assert_eq!(stored(&pool, id).await, appeal_row(Some(TEXT), None));
    assert_eq!(history(&pool).await, []);
}

/// An owner under a mute from before they were one appeals like anyone, and
/// another owner decides.
#[sqlx::test]
async fn owner_does_not_decide_their_own(pool: PgPool) {
    let c = cast(&pool).await;
    let id = mute(&pool, c.owner.id, SanctionLength::Hour1).await;
    assert_eq!(appeal(&c.app, &c.owner, id, TEXT).await, DONE);
    let own = refused(403, "own_account");
    assert_eq!(decide(&c.app, &c.owner, id, "lifted").await, own);
    let list = "/mod/appeals";
    assert_eq!(waiting(&c.app, &c.owner, list).await, Vec::<i64>::new());
    assert_eq!(waiting(&c.app, &c.second, list).await, [id]);
    assert_eq!(decide(&c.app, &c.second, id, "lifted").await, DONE);
    // Also once it is decided.
    assert_eq!(decide(&c.app, &c.owner, id, "lifted").await, own);
}

#[sqlx::test]
async fn owners_list(pool: PgPool) {
    let c = cast(&pool).await;
    let list = "/mod/appeals";
    assert_eq!(read(&c.app, list, &c.owner).await, json!([]));

    // One from a report, whole: so a field added later is decided here.
    let about = report(&pool, c.bia.id, c.ana.id).await;
    let decision = json!({
        "type": "sanction", "kind": "chat_mute", "length": "hour1", "rule": "spam",
        "message": TOLD,
    });
    let uri = format!("/mod/reports/{about}/decide");
    let answer = call(&c.app, "POST", &uri, &c.moderator, &decision.to_string()).await;
    assert_eq!(answer, DONE);
    let id: i64 = scalar(&pool, "SELECT max(id) FROM sanctions").await;
    // Not before it is appealed.
    assert_eq!(read(&c.app, list, &c.owner).await, json!([]));
    assert_eq!(appeal(&c.app, &c.ana, id, TEXT).await, DONE);
    let (sent_at, starts_at, ends_at): (i64, i64, i64) = sqlx::query_as(
        "SELECT floor(extract(epoch FROM appealed_at))::bigint,
                floor(extract(epoch FROM starts_at))::bigint,
                ceil(extract(epoch FROM ends_at))::bigint
         FROM sanctions WHERE id = $1",
    )
    .bind(id)
    .fetch_one(&pool)
    .await
    .unwrap();
    let mut entry = json!({
        "id": id,
        "name": "Ana",
        "sent_at": sent_at,
        "text": TEXT,
        "sanction": {
            "id": id, "kind": "chat_mute", "rule": "spam",
            "starts_at": starts_at, "ends_at": ends_at,
        },
        "message": TOLD,
        "report_id": about,
    });
    assert_eq!(read(&c.app, list, &c.owner).await, json!([entry]));
    // The report goes, with the reporter's account: the appeal stays.
    run(&pool, DELETE_ACCOUNT, c.bia.id).await;
    entry.as_object_mut().unwrap().remove("report_id");
    assert_eq!(read(&c.app, list, &c.owner).await, json!([entry]));

    // It leaves the list as soon as the sanction is over or decided.
    run(&pool, END, id).await;
    assert_eq!(read(&c.app, list, &c.owner).await, json!([]));
    let lifted = mute(&pool, c.ana.id, SanctionLength::Hour1).await;
    assert_eq!(appeal(&c.app, &c.ana, lifted, TEXT).await, DONE);
    assert_eq!(waiting(&c.app, &c.owner, list).await, [lifted]);
    lift_now(&pool, lifted).await;
    assert_eq!(read(&c.app, list, &c.owner).await, json!([]));
    let kept = mute(&pool, c.ana.id, SanctionLength::Hour1).await;
    assert_eq!(appeal(&c.app, &c.ana, kept, TEXT).await, DONE);
    assert_eq!(decide(&c.app, &c.owner, kept, "kept").await, DONE);
    assert_eq!(read(&c.app, list, &c.owner).await, json!([]));

    for query in ["?odd=1", "?after=x", "?before=1"] {
        let answer = call(&c.app, "GET", &format!("{list}{query}"), &c.owner, "").await;
        assert_eq!(answer, refused(400, "bad_request"), "{query}");
    }
}

#[sqlx::test]
async fn owners_list_pages(pool: PgPool) {
    let c = cast(&pool).await;
    // Sent in the opposite order, and one of the owner's own in the middle,
    // which must not leave the page short.
    sqlx::query(
        "INSERT INTO sanctions (account_id, kind, rule, message, starts_at, ends_at,
                                appeal_text, appealed_at)
         SELECT CASE WHEN n = 10 THEN $1 ELSE $2 END, 'chat_mute', 'spam', 'x', now(),
                now() + interval '1 day', 'y', now() - make_interval(mins => n)
         FROM generate_series(1, 36) AS n ORDER BY n",
    )
    .bind(c.owner.id)
    .bind(c.ana.id)
    .execute(&pool)
    .await
    .unwrap();
    let all: Vec<i64> =
        sqlx::query_scalar("SELECT id FROM sanctions WHERE account_id = $1 ORDER BY id")
            .bind(c.ana.id)
            .fetch_all(&pool)
            .await
            .unwrap();
    let first = waiting(&c.app, &c.owner, "/mod/appeals").await;
    assert_eq!(first, all[..30]);
    let next = format!("/mod/appeals?after={}", first[29]);
    assert_eq!(waiting(&c.app, &c.owner, &next).await, all[30..]);
    let end = format!("/mod/appeals?after={}", all[34]);
    assert_eq!(waiting(&c.app, &c.owner, &end).await, Vec::<i64>::new());
}

/// `POST` over the network to a running server, whose rooms have the
/// connection to tell; returns the status.
async fn post(addr: SocketAddr, uri: &str, who: &Who, body: &Value) -> u16 {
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

#[sqlx::test]
async fn lifting_by_appeal_opens_at_once(pool: PgPool) {
    let c = cast(&pool).await;
    let addr = spawn_server(c.settings.clone(), Some(pool.clone())).await;
    let lifted = json!({"outcome": "lifted"});

    // A mute, on a connection that is open all along.
    let muted = mute(&pool, c.ana.id, SanctionLength::Hour1).await;
    let mut ana = join(addr, Some(&c.ana.cookie), Lang::Pt).await;
    assert!(matches!(ana.access, ChatAccess::Muted { .. }));
    let body = json!({"sanction": muted, "text": TEXT});
    assert_eq!(post(addr, "/me/appeal", &c.ana, &body).await, 204);
    let uri = format!("/mod/appeals/{muted}/decide");
    assert_eq!(post(addr, &uri, &c.owner, &lifted).await, 204);
    let told = async {
        loop {
            if let ServerMsg::ChatAccess { access } = next_msg(&mut ana.client).await {
                return access;
            }
        }
    };
    let access = tokio::time::timeout(LIMIT, told).await.expect("told");
    assert_eq!(access, ChatAccess::Open);
    drop(ana);

    // A ban: in at the next request, and as the account.
    let banned = ban(&pool, c.bia.id, SanctionLength::Day1).await;
    assert_eq!(appeal(&c.app, &c.bia, banned, TEXT).await, DONE);
    let blocks = async || call(&c.app, "GET", "/me/blocks", &c.bia, "").await;
    assert_eq!(blocks().await, refused(403, "banned"));
    let uri = format!("/mod/appeals/{banned}/decide");
    assert_eq!(post(addr, &uri, &c.owner, &lifted).await, 204);
    assert_eq!(blocks().await, (StatusCode::OK, json!([])));
    let bia = join(addr, Some(&c.bia.cookie), Lang::Pt).await;
    assert_eq!(bia.access, ChatAccess::Open);

    // The sanction is no longer shown; the appeal says why.
    let me = read(&c.app, "/me", &c.bia).await;
    assert_eq!(me["ban"], Value::Null);
    assert_eq!(me["appeals"][0]["sanction"], banned);
    assert_eq!(me["appeals"][0]["outcome"], "lifted");

    // Both rows of each decision, in order.
    let row = |kind: &str, target: &Who, sanction| {
        let owner = Some(c.owner.id);
        (
            kind.to_string(),
            owner,
            Some(target.id),
            None,
            Some(sanction),
        )
    };
    assert_eq!(
        history(&pool).await,
        [
            row("appeal_decided", &c.ana, muted),
            row("lifted", &c.ana, muted),
            row("appeal_decided", &c.bia, banned),
            row("lifted", &c.bia, banned),
        ]
    );
    // Lifted, so no longer active either: that it was decided comes first.
    let again = decide(&c.app, &c.owner, banned, "lifted").await;
    assert_eq!(again, refused(409, "already_decided"));
}

/// Both rows of a lift by appeal name the report behind the sanction.
#[sqlx::test]
async fn history_names_the_report(pool: PgPool) {
    let c = cast(&pool).await;
    let (about, id) = appealed_report(&pool, &c.app, &c.bia, &c.ana).await;
    assert_eq!(decide(&c.app, &c.owner, id, "lifted").await, DONE);
    let reports: Vec<_> = history(&pool).await.into_iter().map(|row| row.3).collect();
    assert_eq!(reports, [Some(about), Some(about)]);
}

// ---------------------------------------------------------------------------
// Two at once
// ---------------------------------------------------------------------------

#[sqlx::test]
async fn two_owners_deciding_at_once(pool: PgPool) {
    let c = cast(&pool).await;
    // Whoever is first, by the order in which they queue for the lock.
    for (first, second) in [("kept", "lifted"), ("lifted", "kept")] {
        let id = mute(&pool, c.ana.id, SanctionLength::Hour1).await;
        assert_eq!(appeal(&c.app, &c.ana, id, TEXT).await, DONE);
        let held = hold(&pool, ACCOUNT_ROW, c.ana.id).await;
        let one = start_decide(&c.app, &c.owner, id, first);
        until_waiting(&pool, 1).await;
        let two = start_decide(&c.app, &c.second, id, second);
        until_waiting(&pool, 2).await;
        held.rollback().await.unwrap();
        assert_eq!(finish(one).await, DONE);
        assert_eq!(finish(two).await, refused(409, "already_decided"));
        assert_eq!(stored(&pool, id).await, appeal_row(Some(TEXT), Some(first)));
    }
    let kinds: Vec<_> = history(&pool).await.into_iter().map(|row| row.0).collect();
    assert_eq!(kinds, ["appeal_decided", "appeal_decided", "lifted"]);
}

#[sqlx::test]
async fn decision_racing_a_direct_lift(pool: PgPool) {
    let c = cast(&pool).await;
    for lift_first in [true, false] {
        let id = mute(&pool, c.ana.id, SanctionLength::Hour1).await;
        assert_eq!(appeal(&c.app, &c.ana, id, TEXT).await, DONE);
        let held = hold(&pool, ACCOUNT_ROW, c.ana.id).await;
        let lift = || start_lift(&c.app, &c.second, id);
        let decision = || start_decide(&c.app, &c.owner, id, "lifted");
        let one = if lift_first { lift() } else { decision() };
        until_waiting(&pool, 1).await;
        let two = if lift_first { decision() } else { lift() };
        until_waiting(&pool, 2).await;
        held.rollback().await.unwrap();
        assert_eq!(finish(one).await, DONE);
        // Either way the second one finds it over.
        assert_eq!(finish(two).await, refused(409, "not_active"));
        let outcome = if lift_first { None } else { Some("lifted") };
        assert_eq!(stored(&pool, id).await, appeal_row(Some(TEXT), outcome));
    }
    // Lifted once each time.
    let kinds: Vec<_> = history(&pool).await.into_iter().map(|row| row.0).collect();
    assert_eq!(kinds, ["lifted", "appeal_decided", "lifted"]);
}

/// The same for a decision, with either outcome.
#[sqlx::test]
async fn decision_on_a_sanction_that_ends_meanwhile(pool: PgPool) {
    let c = cast(&pool).await;
    for outcome in ["kept", "lifted"] {
        let id = mute(&pool, c.ana.id, SanctionLength::Hour1).await;
        assert_eq!(appeal(&c.app, &c.ana, id, TEXT).await, DONE);
        let held = hold(&pool, ACCOUNT_ROW, c.ana.id).await;
        let running = start_decide(&c.app, &c.owner, id, outcome);
        until_waiting(&pool, 1).await;
        run(&pool, END_NOW, id).await;
        held.rollback().await.unwrap();
        assert_eq!(finish(running).await, refused(409, "not_active"));
        assert_eq!(stored(&pool, id).await, appeal_row(Some(TEXT), None));
    }
    assert_eq!(history(&pool).await, []);
}

/// A decision takes the report before the sanction. The test does what the
/// purge of the report does, in its order: with the other one in the
/// decision, the two would wait for each other.
#[sqlx::test]
async fn decision_locks_the_report_first(pool: PgPool) {
    let c = cast(&pool).await;
    let (about, id) = appealed_report(&pool, &c.app, &c.bia, &c.ana).await;
    let mut purging = hold(&pool, REPORT_ROW, about).await;
    let running = start_decide(&c.app, &c.owner, id, "kept");
    until_waiting(&pool, 1).await;
    // Its foreign key changes the sanction too.
    sqlx::query("DELETE FROM reports WHERE id = $1")
        .bind(about)
        .execute(&mut *purging)
        .await
        .expect("the decision holds no sanction yet");
    purging.commit().await.unwrap();
    assert_eq!(finish(running).await, DONE);
    assert_eq!(
        stored(&pool, id).await,
        appeal_row(Some(TEXT), Some("kept"))
    );
    // The report is gone, so the history names none.
    let reports: Vec<_> = history(&pool).await.into_iter().map(|row| row.3).collect();
    assert_eq!(reports, [None]);
}

/// The deletion has the account first: whoever waits for it finds nobody.
#[sqlx::test]
async fn deletion_before_an_appeal_and_a_decision(pool: PgPool) {
    let c = cast(&pool).await;
    let id = mute(&pool, c.ana.id, SanctionLength::Hour1).await;
    let other = mute(&pool, c.bia.id, SanctionLength::Hour1).await;
    assert_eq!(appeal(&c.app, &c.bia, other, TEXT).await, DONE);
    let held = hold(&pool, ACCOUNT_ROW, c.ana.id).await;
    let deletion = start_delete(&c.app, &c.ana);
    until_waiting(&pool, 1).await;
    let late = start_appeal(&c.app, &c.ana, id);
    until_waiting(&pool, 2).await;
    held.rollback().await.unwrap();
    assert_eq!(finish(deletion).await, DONE);
    assert_eq!(finish(late).await, SIGNED_OUT);

    let held = hold(&pool, ACCOUNT_ROW, c.bia.id).await;
    let deletion = start_delete(&c.app, &c.bia);
    until_waiting(&pool, 1).await;
    let late = start_decide(&c.app, &c.owner, other, "kept");
    until_waiting(&pool, 2).await;
    held.rollback().await.unwrap();
    assert_eq!(finish(deletion).await, DONE);
    assert_eq!(finish(late).await, refused(404, "not_found"));

    assert_eq!(stored(&pool, id).await, NO_APPEAL);
    assert_eq!(stored(&pool, other).await, appeal_row(None, None));
    assert_eq!(history(&pool).await, []);
}

/// The other order: the appeal or the decision has the account and waits for
/// the sanction, which the test holds, when the deletion comes. The text
/// just written goes with the account all the same.
#[sqlx::test]
async fn deletion_after_an_appeal_and_a_decision(pool: PgPool) {
    let c = cast(&pool).await;
    let id = mute(&pool, c.ana.id, SanctionLength::Hour1).await;
    let held = hold(&pool, SANCTION_ROW, id).await;
    let sent = start_appeal(&c.app, &c.ana, id);
    until_waiting(&pool, 1).await;
    let deletion = start_delete(&c.app, &c.ana);
    until_waiting(&pool, 2).await;
    held.rollback().await.unwrap();
    assert_eq!(finish(sent).await, DONE);
    assert_eq!(finish(deletion).await, DONE);
    assert_eq!(stored(&pool, id).await, appeal_row(None, None));

    let id = mute(&pool, c.bia.id, SanctionLength::Hour1).await;
    assert_eq!(appeal(&c.app, &c.bia, id, TEXT).await, DONE);
    let held = hold(&pool, SANCTION_ROW, id).await;
    let decision = start_decide(&c.app, &c.owner, id, "lifted");
    until_waiting(&pool, 1).await;
    let deletion = start_delete(&c.app, &c.bia);
    until_waiting(&pool, 2).await;
    held.rollback().await.unwrap();
    assert_eq!(finish(decision).await, DONE);
    assert_eq!(finish(deletion).await, DONE);
    assert_eq!(stored(&pool, id).await, appeal_row(None, Some("lifted")));
    let kinds: Vec<_> = history(&pool).await.into_iter().map(|row| row.0).collect();
    assert_eq!(kinds, ["appeal_decided", "lifted"]);
}

/// The deletion takes the account's lock before the sanctions. The test does
/// what an appeal does, in its order: with the other one in the deletion,
/// the two would wait for each other.
#[sqlx::test]
async fn deletion_locks_the_account_first(pool: PgPool) {
    let c = cast(&pool).await;
    let id = mute(&pool, c.ana.id, SanctionLength::Hour1).await;
    assert_eq!(appeal(&c.app, &c.ana, id, TEXT).await, DONE);
    let mut held = hold(&pool, ACCOUNT_ROW, c.ana.id).await;
    let deletion = start_delete(&c.app, &c.ana);
    until_waiting(&pool, 1).await;
    sqlx::query("UPDATE sanctions SET appeal_text = 'later' WHERE id = $1")
        .bind(id)
        .execute(&mut *held)
        .await
        .expect("the deletion holds no sanction yet");
    held.commit().await.unwrap();
    assert_eq!(finish(deletion).await, DONE);
    assert_eq!(stored(&pool, id).await, appeal_row(None, None));
}

/// A ban given while the account is being deleted (M9 Task 17). The one that
/// comes first wins: the ban leaves its mark, or finds nobody to ban.
#[sqlx::test]
async fn deletion_racing_a_ban(pool: PgPool) {
    let c = cast(&pool).await;
    let days = SanctionLength::Days7;
    let mut giving = pool.begin().await.unwrap();
    let new = new_sanction(c.ana.id, SanctionKind::Ban, days);
    let id = apply(&mut giving, &new).await.unwrap();
    let github = github_id(&pool, c.ana.id).await;
    let deletion = start_delete(&c.app, &c.ana);
    until_waiting(&pool, 1).await;
    giving.commit().await.unwrap();
    assert_eq!(finish(deletion).await, DONE);
    let expected = [(id, mark_of(&pool, "ban_marks", github).await)];
    assert_eq!(marks(&pool).await, expected);

    let held = hold(&pool, ACCOUNT_ROW, c.bia.id).await;
    let deletion = start_delete(&c.app, &c.bia);
    until_waiting(&pool, 1).await;
    let new = new_sanction(c.bia.id, SanctionKind::Ban, days);
    let late = tokio::spawn({
        let pool = pool.clone();
        async move {
            let mut tx = pool.begin().await.unwrap();
            apply(&mut tx, &new).await
        }
    });
    until_waiting(&pool, 2).await;
    held.rollback().await.unwrap();
    assert_eq!(finish(deletion).await, DONE);
    let late = tokio::time::timeout(LIMIT, late).await.expect("an answer");
    let late = late.unwrap();
    assert!(matches!(late, Err(SanctionError::AccountGone)), "{late:?}");
    assert_eq!(marks(&pool).await, expected);
}

/// The owner lifts the ban while the account is being deleted: whoever is
/// first, no mark is left.
#[sqlx::test]
async fn deletion_racing_a_lift(pool: PgPool) {
    let c = cast(&pool).await;
    // The lift gives up after 2 seconds of waiting, so on a slow machine it
    // may be over before the two meet. Then they do it again, with a new
    // player. Nothing else is a reason to: the log of the try must say it.
    for lift_first in [true, false] {
        let mut tries = 0;
        loop {
            tries += 1;
            assert!(tries <= 10, "the two never meet");
            let (_listening, log) = capture_errors();
            let who = player(&pool, &format!("Lia{lift_first}{tries}")).await;
            let id = ban(&pool, who.id, SanctionLength::Days7).await;
            let held = hold(&pool, ACCOUNT_ROW, who.id).await;
            let lift = || start_lift(&c.app, &c.owner, id);
            let deletion = || start_delete(&c.app, &who);
            let one = if lift_first { lift() } else { deletion() };
            let mut met = waits_with(&pool, 1, &[&one]).await;
            let two = if lift_first { deletion() } else { lift() };
            met = met && waits_with(&pool, 2, &[&one, &two]).await;
            held.rollback().await.unwrap();
            let (one, two) = (finish(one).await, finish(two).await);
            let (lifted, deleted) = if lift_first { (one, two) } else { (two, one) };
            // The deletion has 10 seconds.
            assert_eq!(deleted, DONE, "lift first: {lift_first}");
            if lifted == FAILED {
                assert_eq!(log.out_of_time(), 1, "{}", log.text());
                continue;
            }
            assert_eq!(lifted, DONE, "lift first: {lift_first}");
            assert!(met, "lift first: {lift_first}");
            // A try before may have left one, of its own ban.
            let marked = marks(&pool).await.iter().any(|(ban, _)| *ban == id);
            assert!(!marked, "lift first: {lift_first}");
            break;
        }
    }
}

/// Two servers need the marks' key for the first time at the same moment:
/// both use the same one.
#[sqlx::test]
async fn two_first_marks_share_one_key(pool: PgPool) {
    let c = cast(&pool).await;
    let other = app_with(c.settings.clone(), Some(pool.clone()));
    let mut expected = Vec::new();
    for who in [&c.ana, &c.bia] {
        let id = ban(&pool, who.id, SanctionLength::Days7).await;
        expected.push((id, github_id(&pool, who.id).await));
    }
    let mut held = pool.begin().await.unwrap();
    sqlx::query("LOCK TABLE server_keys IN ACCESS EXCLUSIVE MODE")
        .execute(&mut *held)
        .await
        .unwrap();
    let one = start_delete(&c.app, &c.ana);
    let two = start_delete(&other, &c.bia);
    until_waiting(&pool, 2).await;
    held.rollback().await.unwrap();
    assert_eq!(finish(one).await, DONE);
    assert_eq!(finish(two).await, DONE);
    let marks = marks(&pool).await;
    assert_eq!(marks.len(), 2);
    for ((id, mark), (ban, github)) in marks.into_iter().zip(expected) {
        assert_eq!((id, mark), (ban, mark_of(&pool, "ban_marks", github).await));
    }
    let keys: i64 = scalar(&pool, "SELECT count(*) FROM server_keys").await;
    assert_eq!(keys, 1);
}

/// One way for two requests to meet: the row the test holds until both
/// wait, `true` for the report and `false` for the sanction, and whether
/// Ana's deletion is the first to wait.
// Whoever waits for the first row and already has the second one would wait
// for the other request, and the other for it.
const MEETINGS: [(bool, bool); 4] = [(true, true), (true, false), (false, true), (false, false)];

/// The report behind a sanction is purged while the account goes. The purge
/// waits for the sanction, but never for a report that somebody has.
#[sqlx::test]
async fn deletion_racing_the_purge_of_the_report(pool: PgPool) {
    let c = cast(&pool).await;
    for (n, (hold_report, deletion_first)) in MEETINGS.into_iter().enumerate() {
        let ana = player(&pool, &format!("Ana{n}")).await;
        let (about, id) = appealed_report(&pool, &c.app, &c.bia, &ana).await;
        run(&pool, OLD_REPORT, about).await;
        run(&pool, LONG_ENDED, id).await;
        let held = if hold_report {
            hold(&pool, REPORT_ROW, about).await
        } else {
            hold(&pool, SANCTION_ROW, id).await
        };
        let purged = || {
            let pool = pool.clone();
            tokio::spawn(async move { purge(&pool, Rule::Reports).await })
        };
        let ends = async |purged: JoinHandle<u64>| {
            tokio::time::timeout(LIMIT, purged).await.unwrap().unwrap()
        };
        let round = format!("hold report: {hold_report}, deletion first: {deletion_first}");
        if hold_report || deletion_first {
            // Somebody has the report: the purge ends without it, while the
            // deletion still waits.
            let deletion = if deletion_first {
                let deletion = start_delete(&c.app, &ana);
                until_waiting(&pool, 1).await;
                assert_eq!(ends(purged()).await, 0, "{round}");
                deletion
            } else {
                assert_eq!(ends(purged()).await, 0, "{round}");
                start_delete(&c.app, &ana)
            };
            until_waiting(&pool, 1).await;
            held.rollback().await.unwrap();
            assert_eq!(finish(deletion).await, DONE, "{round}");
            assert_eq!(ends(purged()).await, 1, "{round}");
        } else {
            // The purge has the report and waits for the sanction.
            let running = purged();
            until_waiting(&pool, 1).await;
            let deletion = start_delete(&c.app, &ana);
            until_waiting(&pool, 2).await;
            held.rollback().await.unwrap();
            assert_eq!(ends(running).await, 1, "{round}");
            assert_eq!(finish(deletion).await, DONE, "{round}");
        }
        assert_eq!(stored(&pool, id).await, appeal_row(None, None), "{round}");
    }
    assert_eq!(
        scalar::<i64>(&pool, "SELECT count(*) FROM reports").await,
        0
    );
}

/// The deletion waits for one of two reports. The purge takes the other one
/// and ends, so the two never wait for each other.
#[sqlx::test]
async fn deletion_racing_the_purge_of_two_reports(pool: PgPool) {
    let c = cast(&pool).await;
    let first = report(&pool, c.bia.id, c.ana.id).await;
    let second = report(&pool, c.bia.id, c.ana.id).await;
    for id in [first, second] {
        run(&pool, OLD_REPORT, id).await;
    }
    let held = hold(&pool, REPORT_ROW, first).await;
    let deletion = start_delete(&c.app, &c.ana);
    until_waiting(&pool, 1).await;
    assert_eq!(purge(&pool, Rule::Reports).await, 1);
    held.rollback().await.unwrap();
    assert_eq!(finish(deletion).await, DONE);
    let left = scalar::<i64>(&pool, "SELECT id FROM reports").await;
    assert_eq!(left, first);
    assert_eq!(purge(&pool, Rule::Reports).await, 1);
}

/// Two players who reported each other, both sanctioned and with an appeal,
/// delete their accounts at once.
#[sqlx::test]
async fn deletion_racing_the_reporters_deletion(pool: PgPool) {
    let c = cast(&pool).await;
    let mut failed = Vec::new();
    for (n, (hold_report, ana_first)) in MEETINGS.into_iter().enumerate() {
        let ana = player(&pool, &format!("Ana{n}")).await;
        let bia = player(&pool, &format!("Bia{n}")).await;
        let (about_ana, of_ana) = appealed_report(&pool, &c.app, &bia, &ana).await;
        let (_, of_bia) = appealed_report(&pool, &c.app, &ana, &bia).await;
        let held = if hold_report {
            hold(&pool, REPORT_ROW, about_ana).await
        } else {
            hold(&pool, SANCTION_ROW, of_ana).await
        };
        let (first, second) = if ana_first {
            (&ana, &bia)
        } else {
            (&bia, &ana)
        };
        let one = start_delete(&c.app, first);
        until_waiting(&pool, 1).await;
        let two = start_delete(&c.app, second);
        until_waiting(&pool, 2).await;
        held.rollback().await.unwrap();
        let answers = [finish(one).await, finish(two).await];
        if answers != [DONE, DONE] {
            failed.push((hold_report, ana_first, answers));
            continue;
        }
        for id in [of_ana, of_bia] {
            assert_eq!(stored(&pool, id).await, appeal_row(None, None));
        }
    }
    assert!(failed.is_empty(), "{failed:?}");
}

// ---------------------------------------------------------------------------
// The account's data
// ---------------------------------------------------------------------------

#[sqlx::test]
async fn deleting_the_account_erases_the_appeal_text(pool: PgPool) {
    let c = cast(&pool).await;
    let decided = mute(&pool, c.ana.id, SanctionLength::Hour1).await;
    let waits = ban(&pool, c.ana.id, SanctionLength::Day1).await;
    let kept = mute(&pool, c.bia.id, SanctionLength::Hour1).await;
    for (who, id) in [(&c.ana, decided), (&c.ana, waits), (&c.bia, kept)] {
        assert_eq!(appeal(&c.app, who, id, TEXT).await, DONE);
    }
    assert_eq!(decide(&c.app, &c.owner, decided, "kept").await, DONE);
    let list = "/mod/appeals";
    assert_eq!(waiting(&c.app, &c.owner, list).await, [waits, kept]);

    assert_eq!(finish(start_delete(&c.app, &c.ana)).await, DONE);
    assert_eq!(stored(&pool, decided).await, appeal_row(None, Some("kept")));
    assert_eq!(stored(&pool, waits).await, appeal_row(None, None));
    assert_eq!(waiting(&c.app, &c.owner, list).await, [kept]);
    let gone = decide(&c.app, &c.owner, waits, "kept").await;
    assert_eq!(gone, refused(404, "not_found"));
    // Bia's is hers.
    assert_eq!(stored(&pool, kept).await, appeal_row(Some(TEXT), None));
}

#[sqlx::test]
async fn appeal_in_export(pool: PgPool) {
    let c = cast(&pool).await;
    let id = mute(&pool, c.ana.id, SanctionLength::Hour1).await;
    assert_eq!(appeal(&c.app, &c.ana, id, TEXT).await, DONE);
    let export = read(&c.app, "/me/export", &c.ana).await;
    let row = &export["sanctions"][0];
    assert_eq!(row["appeal_text"], TEXT);
    assert!(row["appealed_at"].as_str().unwrap().ends_with('Z'));
    assert_eq!(row["appeal_outcome"], Value::Null);
    assert_eq!(row["appeal_decided_at"], Value::Null);

    assert_eq!(decide(&c.app, &c.owner, id, "lifted").await, DONE);
    // And a report it made, decided and seen.
    let made = report(&pool, c.ana.id, c.bia.id).await;
    run(&pool, DISMISS, made).await;
    assert_eq!(seen(&c.app, &c.ana, &[made]).await, DONE);
    let export = read(&c.app, "/me/export", &c.ana).await;
    let row = &export["sanctions"][0];
    assert_eq!(row["appeal_outcome"], "lifted");
    assert!(row["appeal_decided_at"].as_str().unwrap().ends_with('Z'));
    let filed = &export["reports_filed"][0];
    for field in ["decided_at", "outcome_seen_at"] {
        assert!(filed[field].as_str().unwrap().ends_with('Z'), "{field}");
    }
    // Never who decided.
    let text = export.to_string();
    for secret in ["Olga".to_string(), c.owner.id.to_string()] {
        assert!(!text.contains(&secret), "{secret}: {text}");
    }
    // Bia's export says nothing of Ana's appeal or report.
    let text = read(&c.app, "/me/export", &c.bia).await.to_string();
    assert!(!text.contains(TEXT) && !text.contains(DETAILS), "{text}");
}

// ---------------------------------------------------------------------------
// The reporter's answer
// ---------------------------------------------------------------------------

async fn own_reports(app: &Router, who: &Who) -> Vec<OwnReport> {
    serde_json::from_value(read(app, "/me/reports", who).await).unwrap()
}

#[sqlx::test]
async fn reporter_sees_outcome_only(pool: PgPool) {
    let c = cast(&pool).await;
    let open = report(&pool, c.bia.id, c.ana.id).await;
    let acted = report(&pool, c.bia.id, c.ana.id).await;
    let dismissed = report(&pool, c.bia.id, c.ana.id).await;
    // Someone else's.
    report(&pool, c.ana.id, c.bia.id).await;
    let ban = json!({
        "type": "sanction", "kind": "ban", "length": "day1", "rule": "spam", "message": TOLD,
    });
    for (id, decision) in [(acted, ban), (dismissed, json!({"type": "dismiss"}))] {
        let uri = format!("/mod/reports/{id}/decide");
        let answer = call(&c.app, "POST", &uri, &c.moderator, &decision.to_string()).await;
        assert_eq!(answer, DONE);
    }
    // The category is what Bia chose. One report is from before there were
    // any. The answer to the dismissed one she has already seen.
    for id in [open, acted] {
        let sql = "UPDATE reports SET category = 'hate' WHERE id = $1";
        run(&pool, sql, id).await;
    }
    assert_eq!(seen(&c.app, &c.bia, &[dismissed]).await, DONE);
    let list = read(&c.app, "/me/reports", &c.bia).await;
    let at = list[0]["reported_at"].as_u64().unwrap();
    assert!(at > 1_700_000_000, "{at}");
    // The whole of it, newest first: no name, no sanction (its rule is not
    // the category of the report), no moderator and no time of the decision.
    let expected = [
        (dismissed, "not_acted", None, false),
        (acted, "acted", Some("hate"), true),
        (open, "open", Some("hate"), false),
    ];
    let rows = list.as_array().unwrap();
    assert_eq!(rows.len(), expected.len());
    for (row, (id, outcome, category, new)) in rows.iter().zip(expected) {
        let mut whole = json!({
            "id": id,
            "reported_at": row["reported_at"],
            "place": {
                "type": "room",
                "name": {"key": "room-plaza", "lang": "pt", "n": 1},
            },
            "details": DETAILS,
            "outcome": outcome,
            "new": new,
        });
        if let Some(category) = category {
            whole["category"] = json!(category);
        }
        assert_eq!(row, &whole);
    }
}

/// The rows marked as new are the ones `/me` counts, at every step.
#[sqlx::test]
async fn new_rows_are_the_news(pool: PgPool) {
    let c = cast(&pool).await;
    let agree = async |expected: &[i64]| {
        let list = own_reports(&c.app, &c.bia).await;
        // Book ch. 13 (iterators): keep the new ones, then only their ids.
        let new: Vec<i64> = list
            .iter()
            .filter(|row| row.new)
            .map(|row| row.id)
            .collect();
        assert_eq!(new, expected);
        assert_eq!(news(&c.app, &c.bia).await, expected.len() as u64);
    };
    agree(&[]).await;
    let open = report(&pool, c.bia.id, c.ana.id).await;
    let acted = report(&pool, c.bia.id, c.ana.id).await;
    let dismissed = report(&pool, c.bia.id, c.ana.id).await;
    let old = report(&pool, c.bia.id, c.ana.id).await;
    // Someone else's report counts for neither.
    let foreign = report(&pool, c.ana.id, c.bia.id).await;
    agree(&[]).await;
    for (id, sql) in [
        (acted, ACT),
        (dismissed, DISMISS),
        (old, DISMISS),
        (foreign, DISMISS),
    ] {
        run(&pool, sql, id).await;
    }
    agree(&[old, dismissed, acted]).await;
    // Past the days the list goes back.
    let sql = "UPDATE reports SET created_at = now() - interval '31 days' WHERE id = $1";
    run(&pool, sql, old).await;
    agree(&[dismissed, acted]).await;
    assert_eq!(seen(&c.app, &c.bia, &[acted, open]).await, DONE);
    agree(&[dismissed]).await;
    // An account that goes answers the open report about it.
    assert_eq!(finish(start_delete(&c.app, &c.ana)).await, DONE);
    agree(&[dismissed, open]).await;
    assert_eq!(seen(&c.app, &c.bia, &[dismissed, open]).await, DONE);
    agree(&[]).await;
}

/// Once the reported account is gone every report about it reads exactly as
/// a dismissed one, in the list and in the mark.
#[sqlx::test]
async fn gone_account_reads_as_not_acted(pool: PgPool) {
    let c = cast(&pool).await;
    // One about somebody who stays, dismissed: what the others must equal.
    let mut ids = vec![report(&pool, c.bia.id, c.moderator.id).await];
    run(&pool, DISMISS, ids[0]).await;
    for decision in [None, Some(DISMISS), Some(ACT)] {
        let id = report(&pool, c.bia.id, c.ana.id).await;
        if let Some(sql) = decision {
            run(&pool, sql, id).await;
        }
        ids.push(id);
    }
    // One time for all, so that only the id is left to differ.
    sqlx::query("UPDATE reports SET created_at = now()")
        .execute(&pool)
        .await
        .unwrap();
    // The open one is not news yet.
    assert_eq!(news(&c.app, &c.bia).await, 3);
    assert_eq!(finish(start_delete(&c.app, &c.ana)).await, DONE);
    assert_eq!(news(&c.app, &c.bia).await, 4);

    let (status, _, text) = raw(
        &c.app,
        CLIENT_ORIGIN,
        "GET",
        "/me/reports",
        Some(&c.bia.cookie),
        "",
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    // The bytes, not the parsed JSON: the order of the fields counts too.
    let rows: Vec<String> = text
        .trim_matches(['[', ']'])
        .replace("},{\"id\"", "}\n{\"id\"")
        .lines()
        .map(String::from)
        .collect();
    assert_eq!(rows.len(), 4, "{text}");
    for (row, id) in rows.iter().zip(ids.iter().rev()) {
        let like_the_dismissed =
            rows[3].replace(&format!("\"id\":{},", ids[0]), &format!("\"id\":{id},"));
        assert_eq!(row, &like_the_dismissed);
        assert!(row.contains("\"outcome\":\"not_acted\""), "{row}");
    }
    // All of them can be marked as seen, the undecided one too.
    assert_eq!(seen(&c.app, &c.bia, &ids).await, DONE);
    assert_eq!(news(&c.app, &c.bia).await, 0);
}

#[sqlx::test]
async fn own_reports_window_and_cap(pool: PgPool) {
    let c = cast(&pool).await;
    // Empty lists first.
    assert_eq!(read(&c.app, "/me/reports", &c.bia).await, json!([]));
    assert_eq!(news(&c.app, &c.bia).await, 0);
    assert_eq!(seen(&c.app, &c.bia, &[]).await, DONE);

    let old = report(&pool, c.bia.id, c.ana.id).await;
    let recent = report(&pool, c.bia.id, c.ana.id).await;
    for (id, ago) in [(old, "30 days"), (recent, "29 days 23 hours 50 minutes")] {
        sqlx::query(
            "UPDATE reports SET created_at = now() - $2::interval, status = 'dismissed',
                                decided_at = now() WHERE id = $1",
        )
        .bind(id)
        .bind(ago)
        .execute(&pool)
        .await
        .unwrap();
    }
    let ids = async || -> Vec<i64> {
        let list = own_reports(&c.app, &c.bia).await;
        list.into_iter().map(|report| report.id).collect()
    };
    assert_eq!(ids().await, [recent]);
    // The mark counts the same list.
    assert_eq!(news(&c.app, &c.bia).await, 1);

    // A hundred newer ones, without details, push it out.
    sqlx::query(
        "INSERT INTO reports (reporter_id, reported_id, room, created_at, status, decided_at)
         SELECT $1, $2, 'plaza:pt:1', now() - make_interval(mins => n), 'acted', now()
         FROM generate_series(1, 100) AS n",
    )
    .bind(c.bia.id)
    .bind(c.ana.id)
    .execute(&pool)
    .await
    .unwrap();
    let list = own_reports(&c.app, &c.bia).await;
    assert_eq!(list.len(), 100);
    assert!(list.iter().all(|report| report.id != recent));
    assert!(list.iter().all(|report| report.details.is_none()));
    assert!(list.is_sorted_by(|a, b| a.reported_at >= b.reported_at));
    assert_eq!(news(&c.app, &c.bia).await, 100);

    // As many ids as the list has are taken; one more is not.
    let mut ids = ids().await;
    ids.push(recent);
    assert_eq!(
        seen(&c.app, &c.bia, &ids).await,
        refused(400, "bad_request")
    );
    assert_eq!(news(&c.app, &c.bia).await, 100);
    assert_eq!(seen(&c.app, &c.bia, &ids[..100]).await, DONE);
    assert_eq!(news(&c.app, &c.bia).await, 0);
}

#[sqlx::test]
async fn news_are_counted_and_cleared(pool: PgPool) {
    let c = cast(&pool).await;
    let first = report(&pool, c.bia.id, c.ana.id).await;
    let late = report(&pool, c.bia.id, c.ana.id).await;
    assert_eq!(news(&c.app, &c.bia).await, 0);
    run(&pool, ACT, first).await;
    assert_eq!(news(&c.app, &c.bia).await, 1);
    // Reading the list clears nothing by itself.
    own_reports(&c.app, &c.bia).await;
    assert_eq!(news(&c.app, &c.bia).await, 1);

    // The second is decided after the list was read and before the screen
    // says what it showed: nobody saw that answer.
    run(&pool, DISMISS, late).await;
    assert_eq!(seen(&c.app, &c.bia, &[first]).await, DONE);
    assert_eq!(news(&c.app, &c.bia).await, 1);
    assert_eq!(seen(&c.app, &c.bia, &[first, late]).await, DONE);
    assert_eq!(news(&c.app, &c.bia).await, 0);

    // An open one is not marked, so its answer is still news when it comes.
    let open = report(&pool, c.bia.id, c.ana.id).await;
    assert_eq!(seen(&c.app, &c.bia, &[open]).await, DONE);
    run(&pool, ACT, open).await;
    assert_eq!(news(&c.app, &c.bia).await, 1);

    // Banned: they cannot open the list, so nothing calls them to it.
    let id = ban(&pool, c.bia.id, SanctionLength::Day1).await;
    assert_eq!(news(&c.app, &c.bia).await, 0);
    lift_now(&pool, id).await;
    assert_eq!(news(&c.app, &c.bia).await, 1);
}

/// `/me` counts the news of the reports. With that table locked it answers an
/// error instead of leaving the page on "Loading", and gives its connection
/// back as it was.
#[sqlx::test]
async fn me_does_not_wait_for_locked_reports(pool: PgPool) {
    let c = cast(&pool).await;
    let small = pool_of(&pool, 1);
    let app = app_with(c.settings.clone(), Some(small.clone()));
    let before = connection(&small).await;
    let held = lock_table(&pool, "reports").await;
    let asked = call(&app, "GET", "/me", &c.bia, "");
    let answer = tokio::time::timeout(LIMIT, asked).await;
    assert_eq!(answer.expect("an answer"), FAILED);
    // The same connection, and nothing of the limit left on it.
    assert_eq!(connection(&small).await, before);
    held.rollback().await.unwrap();
    assert_eq!(news(&app, &c.bia).await, 0);
    small.close().await;
}

/// The list of a player's own reports, and the mark on it, with the table of
/// the reports locked: an error in time, and nothing is marked.
#[sqlx::test]
async fn own_reports_do_not_wait_for_a_lock(pool: PgPool) {
    let c = cast(&pool).await;
    let id = report(&pool, c.bia.id, c.ana.id).await;
    run(&pool, DISMISS, id).await;
    let small = pool_of(&pool, 1);
    let app = app_with(c.settings.clone(), Some(small.clone()));
    let before = connection(&small).await;
    let ids = json!({"ids": [id]}).to_string();
    for (method, uri, body) in [
        ("GET", "/me/reports", ""),
        ("POST", "/me/reports/seen", ids.as_str()),
    ] {
        let held = lock_table(&pool, "reports").await;
        let asked = call(&app, method, uri, &c.bia, body);
        let answer = tokio::time::timeout(LIMIT, asked).await;
        assert_eq!(answer, Ok(FAILED), "{method} {uri}");
        assert_eq!(connection(&small).await, before, "{method} {uri}");
        held.rollback().await.unwrap();
        assert_eq!(news(&app, &c.bia).await, 1, "not marked: {method} {uri}");
    }

    // The same requests work once the lock is gone.
    assert_eq!(own_reports(&app, &c.bia).await.len(), 1);
    assert_eq!(seen(&app, &c.bia, &[id]).await, DONE);
    assert_eq!(news(&app, &c.bia).await, 0);
    small.close().await;
}

#[sqlx::test]
async fn seen_marks_only_ones_own(pool: PgPool) {
    let c = cast(&pool).await;
    let own = report(&pool, c.bia.id, c.ana.id).await;
    let foreign = report(&pool, c.ana.id, c.bia.id).await;
    run(&pool, DISMISS, own).await;
    run(&pool, DISMISS, foreign).await;
    // Unknown, foreign and repeated ids: the same silent answer.
    let ids = [foreign, 999_999, -1, own, own];
    assert_eq!(seen(&c.app, &c.bia, &ids).await, DONE);
    assert_eq!(news(&c.app, &c.bia).await, 0);
    assert_eq!(news(&c.app, &c.ana).await, 1);

    // The first time stays.
    const AT: &str = "SELECT max(outcome_seen_at)::text FROM reports";
    let at: String = scalar(&pool, AT).await;
    assert_eq!(seen(&c.app, &c.bia, &[own]).await, DONE);
    assert_eq!(scalar::<String>(&pool, AT).await, at);

    for body in [
        "",
        "{}",
        "[]",
        "not json",
        r#"{"ids": 1}"#,
        r#"{"ids": ["x"]}"#,
        r#"{"ids": [1.5]}"#,
        r#"{"ids": [], "all": true}"#,
        "[[1]]",
    ] {
        let answer = call(&c.app, "POST", "/me/reports/seen", &c.bia, body).await;
        assert_eq!(answer, refused(400, "bad_request"), "{body}");
    }
}

/// A report somebody is deciding is skipped, and not waited for: this
/// request locks its reports as it finds them, and others lock them by id.
#[sqlx::test]
async fn seen_does_not_wait_for_a_busy_report(pool: PgPool) {
    let c = cast(&pool).await;
    let busy = report(&pool, c.bia.id, c.ana.id).await;
    let free = report(&pool, c.bia.id, c.ana.id).await;
    run(&pool, DISMISS, busy).await;
    run(&pool, DISMISS, free).await;
    let held = hold(
        &pool,
        "SELECT 1 FROM reports WHERE id = $1 FOR UPDATE",
        busy,
    )
    .await;
    let marked = tokio::time::timeout(LIMIT, seen(&c.app, &c.bia, &[busy, free])).await;
    assert_eq!(marked.expect("no wait"), DONE);
    held.rollback().await.unwrap();
    assert_eq!(news(&c.app, &c.bia).await, 1);
}

#[sqlx::test]
async fn other_sites_and_guests_are_refused(pool: PgPool) {
    let c = cast(&pool).await;
    let id = mute(&pool, c.ana.id, SanctionLength::Hour1).await;
    let made = report(&pool, c.ana.id, c.bia.id).await;
    run(&pool, DISMISS, made).await;
    let text = json!({"sanction": id, "text": TEXT}).to_string();
    let ids = json!({"ids": [made]}).to_string();
    for (method, uri, body) in [
        ("GET", "/me/reports", ""),
        ("POST", "/me/reports/seen", ids.as_str()),
        ("POST", "/me/appeal", text.as_str()),
    ] {
        let ana = Some(c.ana.cookie.as_str());
        let (status, _, body_text) =
            raw(&c.app, "https://evil.example", method, uri, ana, body).await;
        assert_eq!((status, body_text.as_str()), (StatusCode::FORBIDDEN, ""));
        let (status, _, _) = raw(&c.app, CLIENT_ORIGIN, method, uri, None, body).await;
        assert_eq!(status, StatusCode::UNAUTHORIZED, "{uri}");
    }
    assert_eq!(stored(&pool, id).await, NO_APPEAL);
    assert_eq!(news(&c.app, &c.ana).await, 1);

    // Personal data: no cache keeps the list.
    let ana = Some(c.ana.cookie.as_str());
    let (status, cache, _) = raw(&c.app, CLIENT_ORIGIN, "GET", "/me/reports", ana, "").await;
    assert_eq!(
        (status, cache.as_deref()),
        (StatusCode::OK, Some("no-store"))
    );
}
