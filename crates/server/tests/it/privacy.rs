//! Data export and account deletion (M2 Task 13, ADR 028): `GET
//! /me/export` hands an account everything stored about it, and `POST
//! /me/delete {"confirm": true}` deletes it in one transaction, closes its
//! open connections and clears the cookie. Reports about a deleted account
//! stay, with the link to it set to NULL.
//!
//! The tests need a PostgreSQL through `DATABASE_URL`, as in
//! `tests/it/chat.rs`; each gets a fresh database with the migrations applied.

use std::net::SocketAddr;
use std::time::{Duration, Instant};

use axum::Router;
use axum::body::Body;
use axum::http::{Request, StatusCode, header};
use axum::response::Response;
use futures_util::StreamExt;
use lambdaria_server::auth::session::{self, COOKIE_NAME};
use lambdaria_server::config::Allowlist;
use lambdaria_server::friends::{self, RequestLimit};
use lambdaria_server::retention::Rule;
use lambdaria_server::{Settings, app_with};
use lambdaria_shared::account::TERMS_VERSION;
use lambdaria_shared::moderation::SanctionLength;
use lambdaria_shared::protocol::Lang;
use sha2::{Digest, Sha256};
use sqlx::PgPool;
use tokio::net::TcpListener;
use tokio::task::JoinHandle;
use tokio_tungstenite::tungstenite::Message;
use tower::ServiceExt;

use crate::support;
use crate::support::chat::{CLIENT_ORIGIN, Client, FRAME_WAIT, account, join, settings};
use crate::support::locks::{connection, lock_table, pool_of, until_blocked, until_wanted};
use crate::support::moderation::purge;

const OTHER_ORIGIN: &str = "https://evil.example";
const ROOM: &str = "plaza:pt:1";

/// Sends one request to the router, without a socket.
async fn send(app: &Router, request: Request<Body>) -> Response {
    app.clone().oneshot(request).await.unwrap()
}

/// `GET /me/export` with the cookie and, if any, an `Origin`.
fn export_req(cookie: Option<&str>, origin: Option<&str>) -> Request<Body> {
    let mut request = Request::get("/me/export");
    if let Some(cookie) = cookie {
        request = request.header(header::COOKIE, cookie);
    }
    if let Some(origin) = origin {
        request = request.header(header::ORIGIN, origin);
    }
    request.body(Body::empty()).unwrap()
}

/// `POST /me/delete` from the client's page, with the cookie and `body`.
fn delete_req(cookie: Option<&str>, body: Option<&str>) -> Request<Body> {
    delete_from(cookie, body, CLIENT_ORIGIN)
}

fn delete_from(cookie: Option<&str>, body: Option<&str>, origin: &str) -> Request<Body> {
    let mut request = Request::post("/me/delete")
        .header(header::ORIGIN, origin)
        .header(header::CONTENT_TYPE, "application/json");
    if let Some(cookie) = cookie {
        request = request.header(header::COOKIE, cookie);
    }
    let body = body.map_or_else(Body::empty, |body| Body::from(body.to_string()));
    request.body(body).unwrap()
}

const CONFIRM: Option<&str> = Some(r#"{"confirm": true}"#);

async fn body_text(response: Response) -> String {
    let bytes = axum::body::to_bytes(response.into_body(), 1 << 20)
        .await
        .unwrap();
    String::from_utf8(bytes.to_vec()).unwrap()
}

fn header_of(response: &Response, name: header::HeaderName) -> String {
    response.headers()[name].to_str().unwrap().to_string()
}

/// Ana, Bia and Caio, with something in every table that names an
/// account, both ways where a table has two sides.
struct World {
    ana: i64,
    ana_cookie: String,
    bia: i64,
    bia_cookie: String,
    caio: i64,
    caio_cookie: String,
    /// The report Bia filed about Ana.
    about_ana: i64,
}

/// Gives the account's identity (made with the account) known values.
async fn identity(pool: &PgPool, account: i64, provider_user_id: &str, login: &str) {
    sqlx::query(
        "UPDATE auth_identities SET provider_user_id = $2, login = $3
         WHERE account_id = $1",
    )
    .bind(account)
    .bind(provider_user_id)
    .bind(login)
    .execute(pool)
    .await
    .unwrap();
}

async fn message(pool: &PgPool, account: i64, text: &str) -> i64 {
    let (id,): (i64,) = sqlx::query_as(
        "INSERT INTO messages (room, account_id, text) VALUES ($1, $2, $3) RETURNING id",
    )
    .bind(ROOM)
    .bind(account)
    .bind(text)
    .fetch_one(pool)
    .await
    .unwrap();
    id
}

/// A report from `reporter` about `reported`, with `lines` as its context
/// copy: `(message id, author, text)`.
async fn report(
    pool: &PgPool,
    reporter: i64,
    reported: i64,
    details: &str,
    lines: &[(i64, i64, &str)],
) -> i64 {
    let (id,): (i64,) = sqlx::query_as(
        "INSERT INTO reports (reporter_id, reported_id, room, message_id, category, details)
         VALUES ($1, $2, $3, $4, 'spam', $5) RETURNING id",
    )
    .bind(reporter)
    .bind(reported)
    .bind(ROOM)
    .bind(lines.last().map(|line| line.0))
    .bind(details)
    .fetch_one(pool)
    .await
    .unwrap();
    for (message_id, author, text) in lines {
        sqlx::query(
            "INSERT INTO report_messages (report_id, message_id, account_id, text, sent_at)
             VALUES ($1, $2, $3, $4, now())",
        )
        .bind(id)
        .bind(message_id)
        .bind(author)
        .bind(text)
        .execute(pool)
        .await
        .unwrap();
    }
    id
}

async fn world(pool: &PgPool) -> World {
    let (ana, ana_cookie) = account(pool, "Ana", Lang::Pt, 0).await;
    let (bia, bia_cookie) = account(pool, "Bia", Lang::Pt, 0).await;
    let (caio, caio_cookie) = account(pool, "Caio", Lang::Pt, 0).await;
    identity(pool, ana, "9001", "ana-gh").await;
    identity(pool, bia, "9002", "bia-gh").await;
    // Mutes and blocks, from Ana and about Ana.
    const MUTE: &str = "INSERT INTO mutes (muter_id, muted_id) VALUES ($1, $2)";
    const BLOCK: &str = "INSERT INTO blocks (blocker_id, blocked_id) VALUES ($1, $2)";
    for (sql, by, of) in [
        (MUTE, ana, bia),
        (MUTE, bia, ana),
        (BLOCK, ana, caio),
        (BLOCK, caio, ana),
    ] {
        sqlx::query(sql)
            .bind(by)
            .bind(of)
            .execute(pool)
            .await
            .unwrap();
    }
    // A friendship of Ana and Bia, and requests between Ana and Caio
    // (migration 0022).
    sqlx::query("INSERT INTO friendships (low_id, high_id) VALUES ($1, $2)")
        .bind(ana)
        .bind(bia)
        .execute(pool)
        .await
        .unwrap();
    for (from, to) in [(ana, caio), (caio, ana)] {
        sqlx::query("INSERT INTO friend_requests (sender_id, recipient_id) VALUES ($1, $2)")
            .bind(from)
            .bind(to)
            .execute(pool)
            .await
            .unwrap();
    }
    // A direct message each way between Ana and Bia (migration 0024).
    for (from, to, text) in [(ana, bia, "direct-sent"), (bia, ana, "direct-received")] {
        sqlx::query(
            "INSERT INTO direct_messages (sender_id, recipient_id, text) VALUES ($1, $2, $3)",
        )
        .bind(from)
        .bind(to)
        .bind(text)
        .execute(pool)
        .await
        .unwrap();
    }
    // Ana's progress in the lessons (ADR 031).
    sqlx::query(
        "INSERT INTO progress_chapters (account_id, master_id, required_done) VALUES ($1, 'dns', 2)",
    )
    .bind(ana)
    .execute(pool)
    .await
    .unwrap();
    sqlx::query("INSERT INTO boss_victories (account_id, boss_id) VALUES ($1, 'networking-boss')")
        .bind(ana)
        .execute(pool)
        .await
        .unwrap();
    sqlx::query("INSERT INTO reviews (account_id, master_id, due_at) VALUES ($1, 'dns', now())")
        .bind(ana)
        .execute(pool)
        .await
        .unwrap();
    // Ana reported a question, still open, and another, since closed
    // (migration 0023).
    for (question, closed) in [("c1-q1", false), ("c1-q2", true)] {
        sqlx::query(
            "INSERT INTO question_reports
                 (account_id, place, source, question, variant, lang, quiz_digest, category,
                  details, closed_at)
             VALUES ($1, 'chapter', 'dns', $2, 'rust', 'pt', 'abc', 'typo', 'ana saw a typo',
                     CASE WHEN $3 THEN now() END)",
        )
        .bind(ana)
        .bind(question)
        .bind(closed)
        .execute(pool)
        .await
        .unwrap();
    }
    // The duel ratings of Ana and Bia (migration 0026).
    for (account, rating) in [(ana, 1216), (bia, 1184)] {
        sqlx::query(
            "INSERT INTO duel_ratings (account_id, rating, won, drawn, lost)
             VALUES ($1, $2, 3, 2, 1)",
        )
        .bind(account)
        .bind(rating)
        .execute(pool)
        .await
        .unwrap();
    }
    // Ana's build project (migration 0016).
    build_rows(pool, ana).await;
    // Moderation (migration 0017): Ana is a moderator, was once muted by
    // Bia, and once dismissed a report by Caio.
    moderation_rows(pool, ana, bia, None).await;
    run(pool, "INSERT INTO moderators (account_id) VALUES ($1)", ana).await;
    action(pool, "dismissed", ana, caio, None, None).await;
    let ana_line = message(pool, ana, "ana says hi").await;
    let bia_line = message(pool, bia, "bia private words").await;
    // Ana reports Bia; the copy holds both lines.
    report(
        pool,
        ana,
        bia,
        "she was rude",
        &[
            (ana_line, ana, "ana says hi"),
            (bia_line, bia, "bia private words"),
        ],
    )
    .await;
    // Two held reports (migration 0020), one by Ana and one about her. What
    // is sealed does not matter here: `moderation/holding.rs` has the rest.
    for (n, reporter, reported) in [(9001_i64, ana, bia), (9002, bia, ana)] {
        sqlx::query(
            "INSERT INTO held_reports (report_id, reporter_id, reported_id, status, created_at,
                                       held_at, key_id, nonce, sealed)
             VALUES ($1, $2, $3, 'open', now(), now(), 'k', decode(repeat('00', 12), 'hex'), '')",
        )
        .bind(n)
        .bind(reporter)
        .bind(reported)
        .execute(pool)
        .await
        .unwrap();
    }
    // Bia reports Ana; the copy holds both lines too.
    let about_ana = report(
        pool,
        bia,
        ana,
        "ana spammed",
        &[
            (bia_line, bia, "bia private words"),
            (ana_line, ana, "ana says hi"),
        ],
    )
    .await;
    World {
        ana,
        ana_cookie,
        bia,
        bia_cookie,
        caio,
        caio_cookie,
        about_ana,
    }
}

async fn count(pool: &PgPool, sql: &'static str, id: i64) -> i64 {
    let (n,): (i64,) = sqlx::query_as(sql).bind(id).fetch_one(pool).await.unwrap();
    n
}

/// Rows that still name `id`, table by table. Not `account_deletions`, which
/// is there to name it (`it/restore.rs`).
async fn rows_naming(pool: &PgPool, id: i64) -> Vec<(&'static str, i64)> {
    let mut found = Vec::new();
    for (table, sql) in [
        ("accounts", "SELECT count(*) FROM accounts WHERE id = $1"),
        (
            "auth_identities",
            "SELECT count(*) FROM auth_identities WHERE account_id = $1",
        ),
        (
            "sessions",
            "SELECT count(*) FROM sessions WHERE account_id = $1",
        ),
        (
            "messages",
            "SELECT count(*) FROM messages WHERE account_id = $1",
        ),
        (
            "mutes",
            "SELECT count(*) FROM mutes WHERE muter_id = $1 OR muted_id = $1",
        ),
        (
            "blocks",
            "SELECT count(*) FROM blocks WHERE blocker_id = $1 OR blocked_id = $1",
        ),
        (
            "reports",
            "SELECT count(*) FROM reports WHERE reporter_id = $1 OR reported_id = $1",
        ),
        (
            "report_messages",
            "SELECT count(*) FROM report_messages WHERE account_id = $1",
        ),
        (
            "held_reports",
            "SELECT count(*) FROM held_reports WHERE reporter_id = $1 OR reported_id = $1",
        ),
        (
            "question_reports",
            "SELECT count(*) FROM question_reports WHERE account_id = $1",
        ),
        (
            "progress_chapters",
            "SELECT count(*) FROM progress_chapters WHERE account_id = $1",
        ),
        (
            "boss_victories",
            "SELECT count(*) FROM boss_victories WHERE account_id = $1",
        ),
        (
            "reviews",
            "SELECT count(*) FROM reviews WHERE account_id = $1",
        ),
        (
            "build_projects",
            "SELECT count(*) FROM build_projects WHERE account_id = $1",
        ),
        (
            "moderators",
            "SELECT count(*) FROM moderators WHERE account_id = $1",
        ),
        (
            "sanctions",
            "SELECT count(*) FROM sanctions WHERE account_id = $1",
        ),
        (
            "mod_actions",
            "SELECT count(*) FROM mod_actions WHERE actor_id = $1 OR target_id = $1",
        ),
        (
            "friendships",
            "SELECT count(*) FROM friendships WHERE low_id = $1 OR high_id = $1",
        ),
        (
            "friend_requests",
            "SELECT count(*) FROM friend_requests WHERE sender_id = $1 OR recipient_id = $1",
        ),
        (
            "direct_messages",
            "SELECT count(*) FROM direct_messages WHERE sender_id = $1 OR recipient_id = $1",
        ),
        (
            "duel_ratings",
            "SELECT count(*) FROM duel_ratings WHERE account_id = $1",
        ),
    ] {
        found.push((table, count(pool, sql, id).await));
    }
    found
}

fn none_left(rows: &[(&'static str, i64)]) -> bool {
    rows.iter().all(|(_, n)| *n == 0)
}

#[sqlx::test]
async fn export_contains_every_table(pool: PgPool) {
    let w = world(&pool).await;
    let app = app_with(settings(), Some(pool.clone()));

    let response = send(&app, export_req(Some(&w.ana_cookie), Some(CLIENT_ORIGIN))).await;
    assert_eq!(response.status(), StatusCode::OK);
    assert!(header_of(&response, header::CONTENT_TYPE).starts_with("application/json"));
    assert_eq!(
        header_of(&response, header::CONTENT_DISPOSITION),
        format!("attachment; filename=\"lambdaria-export-{}.json\"", w.ana)
    );
    let export: serde_json::Value = serde_json::from_str(&body_text(response).await).unwrap();

    // The account row, with its profile and consents.
    let account = &export["account"];
    assert_eq!(account["id"], w.ana);
    assert_eq!(account["display_name"], "Ana");
    assert_eq!(account["lang"], "pt");
    assert_eq!(account["track"], "rust");
    assert!(account["look"].is_object(), "{account}");
    assert!(account["age_confirmed_at"].is_string());
    assert_eq!(account["terms_version"], TERMS_VERSION);
    assert!(account["terms_accepted_at"].is_string());
    // Nobody reset the name.
    assert!(account["name_reset_at"].is_null());
    assert!(account["name_reset_message"].is_null());
    assert!(account["created_at"].as_str().unwrap().ends_with('Z'));

    // Its login identities.
    let identities = export["identities"].as_array().unwrap();
    assert_eq!(identities.len(), 1);
    assert_eq!(identities[0]["provider"], "github");
    assert_eq!(identities[0]["provider_user_id"], "9001");
    assert_eq!(identities[0]["login"], "ana-gh");
    assert!(identities[0]["created_at"].is_string());

    // Sessions: start and end times only.
    let sessions = export["sessions"].as_array().unwrap();
    assert_eq!(sessions.len(), 1);
    assert!(sessions[0]["created_at"].is_string());
    assert!(sessions[0]["expires_at"].is_string());
    assert_eq!(sessions[0].as_object().unwrap().len(), 2);

    // The mutes and blocks it made.
    assert_eq!(export["mutes"].as_array().unwrap().len(), 1);
    assert_eq!(export["mutes"][0]["muted_id"], w.bia);
    assert_eq!(export["blocks"].as_array().unwrap().len(), 1);
    assert_eq!(export["blocks"][0]["blocked_id"], w.caio);
    // With their handles (migration 0008), as `GET /me/blocks` lists them.
    assert!(export["mutes"][0]["handle"].is_string());
    assert!(export["blocks"][0]["handle"].is_string());

    // Its messages still kept.
    let messages = export["messages"].as_array().unwrap();
    assert_eq!(messages.len(), 1);
    assert_eq!(messages[0]["text"], "ana says hi");
    assert_eq!(messages[0]["room"], ROOM);

    // The report it filed, with its category and details.
    let reports = export["reports_filed"].as_array().unwrap();
    assert_eq!(reports.len(), 1);
    assert_eq!(reports[0]["reported_id"], w.bia);
    assert_eq!(reports[0]["category"], "spam");
    assert_eq!(reports[0]["details"], "she was rude");
    assert_eq!(reports[0]["status"], "open");
    assert_eq!(reports[0]["decided_at"], serde_json::Value::Null);
    assert_eq!(reports[0]["outcome_seen_at"], serde_json::Value::Null);

    // Its own line copied into the context of the report it filed; the
    // same line in Bia's report about it stays out.
    let copies = export["report_context_lines"].as_array().unwrap();
    assert_eq!(copies.len(), 1);
    assert_eq!(copies[0]["report_id"], reports[0]["id"]);
    assert_eq!(copies[0]["text"], "ana says hi");

    // Its lessons: progress, boss victories and reviews (ADR 031).
    assert_eq!(export["progress"].as_array().unwrap().len(), 1);
    assert_eq!(export["boss_victories"].as_array().unwrap().len(), 1);
    assert_eq!(export["reviews"].as_array().unwrap().len(), 1);
    assert_eq!(export["reviews"][0]["master_id"], "dns");

    // Its own duel rating, with the counts and nothing else (ADR 058).
    let duel = &export["duel_rating"];
    assert_eq!(
        *duel,
        serde_json::json!({"rating": 1216, "won": 3, "drawn": 2, "lost": 1})
    );

    // The direct messages it sent, never those it received (ADR 059).
    let sent = export["direct_messages_sent"].as_array().unwrap();
    assert_eq!(sent.len(), 1);
    assert_eq!(sent[0]["display_name"], "Bia");
    assert_eq!(sent[0]["text"], "direct-sent");
    assert_eq!(sent[0].as_object().unwrap().len(), 3);
    assert!(!export.to_string().contains("direct-received"));
    // Its friendships and requests (ADR 055).
    assert_eq!(export["friendships"][0]["display_name"], "Bia");
    assert_eq!(export["friend_requests_sent"][0]["display_name"], "Caio");
    assert_eq!(
        export["friend_requests_received"][0]["display_name"],
        "Caio"
    );
}

/// Task 23: every column of a question report but the account's own id is in
/// the copy, and the deletion takes open and closed reports alike.
#[sqlx::test]
async fn export_and_deletion_cover_it(pool: PgPool) {
    let w = world(&pool).await;
    let app = app_with(settings(), Some(pool.clone()));
    let (_, export) = export_of(&app, &w.ana_cookie).await;
    let sent = export["question_reports"].as_array().unwrap();
    let questions: Vec<_> = sent.iter().map(|one| &one["question"]).collect();
    assert_eq!(questions, ["c1-q1", "c1-q2"]);
    for (column, expected) in [
        ("place", "chapter"),
        ("source", "dns"),
        ("variant", "rust"),
        ("lang", "pt"),
        ("quiz_digest", "abc"),
        ("category", "typo"),
        ("details", "ana saw a typo"),
    ] {
        assert_eq!(sent[0][column], expected, "{column}");
    }
    assert!(sent[0]["created_at"].as_str().unwrap().ends_with('Z'));
    assert!(sent[0]["closed_at"].is_null());
    assert!(sent[1]["closed_at"].as_str().unwrap().ends_with('Z'));
    // A column added later has to be put in the copy too.
    let columns: Vec<String> = sqlx::query_scalar(
        "SELECT column_name::text FROM information_schema.columns
         WHERE table_schema = current_schema() AND table_name = 'question_reports'
           AND column_name <> 'account_id'
         ORDER BY 1",
    )
    .fetch_all(&pool)
    .await
    .unwrap();
    let mut given: Vec<&String> = sent[0].as_object().unwrap().keys().collect();
    given.sort();
    assert_eq!(given, columns.iter().collect::<Vec<_>>());
    // Somebody else's copy has none of them.
    let (text, export) = export_of(&app, &w.bia_cookie).await;
    assert_eq!(export["question_reports"], serde_json::json!([]));
    assert!(!text.contains("ana saw a typo"));

    sqlx::query("DELETE FROM accounts WHERE id = $1")
        .bind(w.ana)
        .execute(&pool)
        .await
        .unwrap();
    let left: i64 = sqlx::query_scalar("SELECT count(*) FROM question_reports")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(left, 0);
}

/// The `(report_id, message_id)` of every line in `export`'s
/// `report_context_lines`, in order.
fn context_keys(export: &serde_json::Value) -> Vec<(i64, i64)> {
    export["report_context_lines"]
        .as_array()
        .unwrap()
        .iter()
        .map(|line| {
            (
                line["report_id"].as_i64().unwrap(),
                line["message_id"].as_i64().unwrap(),
            )
        })
        .collect()
}

async fn export_of(app: &Router, cookie: &str) -> (String, serde_json::Value) {
    let response = send(app, export_req(Some(cookie), None)).await;
    assert_eq!(response.status(), StatusCode::OK);
    let text = body_text(response).await;
    let json = serde_json::from_str(&text).unwrap();
    (text, json)
}

/// A moderator hid two of Ana's messages (ADR 066). She still gets them, and
/// nothing that says so: she would know that somebody reported her, and in a
/// conversation of two also who.
#[sqlx::test]
async fn the_export_has_the_text_and_no_mark(pool: PgPool) {
    let w = world(&pool).await;
    let in_room = message(&pool, w.ana, "hidden-walrus-1").await;
    let direct: i64 = sqlx::query_scalar(
        "INSERT INTO direct_messages (sender_id, recipient_id, text)
         VALUES ($1, $2, 'hidden-walrus-2') RETURNING id",
    )
    .bind(w.ana)
    .bind(w.bia)
    .fetch_one(&pool)
    .await
    .unwrap();
    let app = app_with(settings(), Some(pool.clone()));
    let (_, before) = export_of(&app, &w.ana_cookie).await;
    for (sql, id) in [
        (
            "UPDATE messages SET hidden_at = now() WHERE id = $1",
            in_room,
        ),
        (
            "UPDATE direct_messages SET hidden_at = now() WHERE id = $1",
            direct,
        ),
    ] {
        let done = sqlx::query(sql).bind(id).execute(&pool).await.unwrap();
        assert_eq!(done.rows_affected(), 1);
    }
    let (text, after) = export_of(&app, &w.ana_cookie).await;
    for (list, line) in [
        ("messages", "hidden-walrus-1"),
        ("direct_messages_sent", "hidden-walrus-2"),
    ] {
        assert_eq!(after[list], before[list]);
        assert!(after[list].to_string().contains(line), "{list}");
    }
    assert!(!text.contains("hidden_at"));
}

/// A locked table fails the export instead of holding it, and its connection,
/// for as long as the lock lasts.
#[sqlx::test]
async fn export_does_not_wait_for_a_lock_without_end(pool: PgPool) {
    let w = world(&pool).await;
    let small = pool_of(&pool, 1);
    let app = app_with(settings(), Some(small.clone()));
    let before = connection(&small).await;
    let held = lock_table(&pool, "reports").await;
    let asked = send(&app, export_req(Some(&w.ana_cookie), None));
    // Above the export's own limits, which are longer than those of the
    // other routes.
    let answer = tokio::time::timeout(Duration::from_secs(40), asked)
        .await
        .expect("the export is given up");
    assert_eq!(answer.status(), StatusCode::INTERNAL_SERVER_ERROR);
    assert_eq!(body_text(answer).await, "");
    // The same connection, and nothing of the limit left on it.
    assert_eq!(connection(&small).await, before);
    held.rollback().await.unwrap();
    export_of(&app, &w.ana_cookie).await;
    small.close().await;
}

/// Waits until `count` exports wait for a lock on the last table they read,
/// and returns their connections, the newest wait last.
async fn until_held(pool: &PgPool, count: usize) -> Vec<i32> {
    let held = async {
        loop {
            let pids: Vec<i32> = sqlx::query_scalar(
                "SELECT pid FROM pg_stat_activity
                 WHERE datname = current_database() AND wait_event_type = 'Lock'
                   AND starts_with(query, 'SELECT kind, to_char(created_at')
                 ORDER BY query_start",
            )
            .fetch_all(pool)
            .await
            .unwrap();
            if pids.len() == count {
                return pids;
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    };
    tokio::time::timeout(Duration::from_secs(20), held)
        .await
        .unwrap_or_else(|_| panic!("{count} exports are not held"))
}

/// An export running on its own.
fn start_export(app: &Router, cookie: &str) -> JoinHandle<Response> {
    let (app, request) = (app.clone(), export_req(Some(cookie), None));
    tokio::spawn(async move { send(&app, request).await })
}

/// The export of this account finds no place, and is told so at once.
async fn assert_busy(app: &Router, cookie: &str) {
    let asked = send(app, export_req(Some(cookie), None));
    // Below the 10 seconds after which a held export is given up, and
    // enough for a slow machine.
    let answer = tokio::time::timeout(Duration::from_secs(5), asked)
        .await
        .expect("refused at once, not queued");
    assert_eq!(answer.status(), StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(header_of(&answer, header::RETRY_AFTER), "25");
    assert_eq!(body_text(answer).await, "");
}

/// Asks until this account's export works: one whose client left ends with
/// nobody there to see it.
async fn until_exported(app: &Router, cookie: &str) {
    let free = async {
        while start_export(app, cookie).await.unwrap().status() != StatusCode::OK {
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    };
    tokio::time::timeout(Duration::from_secs(20), free)
        .await
        .expect("a place comes back");
}

/// Both accounts export at the same time, so both places are free.
async fn assert_both_export(pool: &PgPool, app: &Router, cookies: [&str; 2]) {
    let held = lock_table(pool, "mod_actions").await;
    let both = cookies.map(|cookie| start_export(app, cookie));
    until_held(pool, 2).await;
    held.rollback().await.unwrap();
    for running in both {
        assert_eq!(running.await.unwrap().status(), StatusCode::OK);
    }
}

/// Two exports run at once, and one more is refused at once. The place comes
/// back when the export ends, with the file or with an error, and not when its
/// client leaves: PostgreSQL still works on it then.
#[sqlx::test]
async fn a_third_export_at_once_is_refused(pool: PgPool) {
    let w = world(&pool).await;
    let app = app_with(settings(), Some(support::server_pool(&pool)));

    let held = lock_table(&pool, "mod_actions").await;
    let fails = start_export(&app, &w.ana_cookie);
    let [victim] = until_held(&pool, 1).await[..] else {
        panic!("one export is held");
    };
    let works = start_export(&app, &w.bia_cookie);
    until_held(&pool, 2).await;
    assert_busy(&app, &w.caio_cookie).await;
    // Without a session the answer is about that, busy or not.
    let guest = send(&app, export_req(None, None)).await;
    assert_eq!(guest.status(), StatusCode::UNAUTHORIZED);

    // The database ends the first one: an error.
    sqlx::query("SELECT pg_terminate_backend($1)")
        .bind(victim)
        .execute(&pool)
        .await
        .unwrap();
    let failed = fails.await.unwrap().status();
    assert_eq!(failed, StatusCode::INTERNAL_SERVER_ERROR);
    let other = start_export(&app, &w.ana_cookie);
    until_held(&pool, 2).await;
    assert_busy(&app, &w.caio_cookie).await;

    // The clients leave: both requests are dropped.
    for leaves in [works, other] {
        leaves.abort();
        assert!(leaves.await.unwrap_err().is_cancelled());
    }
    assert_busy(&app, &w.caio_cookie).await;
    until_held(&pool, 2).await;

    held.rollback().await.unwrap();
    // Caio too: being refused left nothing behind that counts as his export.
    for cookie in [&w.caio_cookie, &w.ana_cookie, &w.bia_cookie] {
        until_exported(&app, cookie).await;
    }
    // Both places are free, and again after two exports that worked.
    for _ in 0..2 {
        assert_both_export(&pool, &app, [&w.ana_cookie, &w.bia_cookie]).await;
    }
}

/// An account has one export at a time, also after its client left, so it
/// cannot take both places: the second one is there for somebody else.
#[sqlx::test]
async fn a_second_export_of_one_account_is_refused(pool: PgPool) {
    let w = world(&pool).await;
    let app = app_with(settings(), Some(support::server_pool(&pool)));
    let held = lock_table(&pool, "mod_actions").await;
    let first = start_export(&app, &w.ana_cookie);
    until_held(&pool, 1).await;
    assert_busy(&app, &w.ana_cookie).await;
    first.abort();
    assert!(first.await.unwrap_err().is_cancelled());
    assert_busy(&app, &w.ana_cookie).await;

    let second = start_export(&app, &w.bia_cookie);
    until_held(&pool, 2).await;
    assert_busy(&app, &w.caio_cookie).await;
    held.rollback().await.unwrap();
    assert_eq!(second.await.unwrap().status(), StatusCode::OK);
    until_exported(&app, &w.ana_cookie).await;
}

/// Two exports that run out of time give back both places, and both accounts
/// may export again.
#[sqlx::test]
async fn exports_out_of_time_give_their_places_back(pool: PgPool) {
    let w = world(&pool).await;
    let app = app_with(settings(), Some(support::server_pool(&pool)));
    let cookies = [w.ana_cookie.as_str(), w.bia_cookie.as_str()];
    let held = lock_table(&pool, "mod_actions").await;
    let both = cookies.map(|cookie| start_export(&app, cookie));
    until_held(&pool, 2).await;
    for running in both {
        let answer = tokio::time::timeout(Duration::from_secs(40), running)
            .await
            .expect("the export is given up")
            .unwrap();
        assert_eq!(answer.status(), StatusCode::INTERNAL_SERVER_ERROR);
    }
    held.rollback().await.unwrap();
    assert_both_export(&pool, &app, cookies).await;
}

/// How long [`outlast`] keeps a request at each of the first two tables:
/// below the 10 seconds of one statement, and with both, less than 10 away
/// from the 20 of the whole transaction.
const HELD_FOR: Duration = Duration::from_secs(7);

/// Runs `request` against three locked tables, given in the order it needs
/// them, and lets it past the first two only: no statement of it runs out of
/// time, but all of it together does. On a server with one connection,
/// `small`, that shows which limit it was: only the one of the whole
/// transaction gives the connection up.
async fn outlast(pool: &PgPool, small: &PgPool, request: Request<Body>, tables: [&str; 3]) {
    let app = app_with(settings(), Some(small.clone()));
    let (before, _) = connection(small).await;
    let [first, second, third] = tables;
    let locks = [
        (first, lock_table(pool, first).await),
        (second, lock_table(pool, second).await),
    ];
    let last = lock_table(pool, third).await;
    let began = Instant::now();
    let asked = tokio::spawn(async move { send(&app, request).await });
    for (table, lock) in locks {
        until_wanted(pool, table).await;
        tokio::time::sleep(HELD_FOR).await;
        lock.rollback().await.unwrap();
    }
    until_wanted(pool, third).await;
    let answer = tokio::time::timeout(Duration::from_secs(40), asked)
        .await
        .expect("the request is given up")
        .unwrap();
    assert!(began.elapsed() >= Duration::from_secs(20));
    assert_eq!(answer.status(), StatusCode::INTERNAL_SERVER_ERROR);
    assert_eq!(body_text(answer).await, "");
    let (after, _) = connection(small).await;
    assert_ne!(
        after, before,
        "one statement ran out of time, not all of it"
    );
    last.rollback().await.unwrap();
}

/// Many statements that each stay under their limit still end the export.
#[sqlx::test]
async fn export_has_a_limit_for_all_of_it(pool: PgPool) {
    let w = world(&pool).await;
    let small = pool_of(&pool, 1);
    let request = export_req(Some(&w.ana_cookie), None);
    // None of them is read by the session check, which has limits of its own.
    let tables = ["messages", "progress_chapters", "mod_actions"];
    outlast(&pool, &small, request, tables).await;
    let app = app_with(settings(), Some(small.clone()));
    export_of(&app, &w.ana_cookie).await;
    small.close().await;
}

/// The same for the deletion, which then has deleted nothing.
#[sqlx::test]
async fn deletion_has_a_limit_for_all_of_it(pool: PgPool) {
    let w = world(&pool).await;
    let before = rows_naming(&pool, w.ana).await;
    let small = pool_of(&pool, 1);
    let request = delete_req(Some(&w.ana_cookie), CONFIRM);
    // The last one is written after the account's own row is deleted.
    let tables = ["reports", "mod_actions", "account_deletions"];
    outlast(&pool, &small, request, tables).await;
    assert_eq!(rows_naming(&pool, w.ana).await, before);
    let app = app_with(settings(), Some(small.clone()));
    let again = send(&app, delete_req(Some(&w.ana_cookie), CONFIRM)).await;
    assert_eq!(again.status(), StatusCode::NO_CONTENT);
    assert_eq!(
        count(&pool, "SELECT count(*) FROM accounts WHERE id = $1", w.ana).await,
        0
    );
    small.close().await;
}

/// The export may take longer than the 2 seconds of the other routes, and is
/// still one picture of the database, that of its first read: what is stored
/// while it runs is not in it.
#[sqlx::test]
async fn a_slow_export_is_one_snapshot(pool: PgPool) {
    let w = world(&pool).await;
    let app = app_with(settings(), Some(support::server_pool(&pool)));
    let actions = async || export_of(&app, &w.ana_cookie).await.1["moderation_actions"].clone();
    let before = actions().await;
    // The last table it reads.
    let mut held = lock_table(&pool, "mod_actions").await;
    let running = tokio::spawn({
        let (app, cookie) = (app.clone(), w.ana_cookie.clone());
        async move { export_of(&app, &cookie).await.1 }
    });
    until_blocked(&pool, "SELECT kind, to_char(created_at").await;
    tokio::time::sleep(Duration::from_secs(3)).await;
    sqlx::query("INSERT INTO mod_actions (actor_id, kind) VALUES ($1, 'dismissed')")
        .bind(w.ana)
        .execute(&mut *held)
        .await
        .unwrap();
    held.commit().await.unwrap();
    let slow = running.await.unwrap();
    assert_eq!(slow["moderation_actions"], before);
    assert_ne!(actions().await, before, "the next export has it");
}

#[sqlx::test]
async fn export_does_not_reveal_reports_about_account(pool: PgPool) {
    let (ana, ana_cookie) = account(&pool, "Ana", Lang::Pt, 0).await;
    let (bia, _) = account(&pool, "Bia", Lang::Pt, 0).await;
    let ana_line = message(&pool, ana, "ana line one").await;
    let bia_line = message(&pool, bia, "bia line").await;
    // Bia reports Ana; the copy holds Ana's own line.
    report(
        &pool,
        bia,
        ana,
        "reported ana",
        &[(bia_line, bia, "bia line"), (ana_line, ana, "ana line one")],
    )
    .await;
    let app = app_with(settings(), Some(pool.clone()));

    let (text, export) = export_of(&app, &ana_cookie).await;
    // No report row, no context line, no report id.
    assert_eq!(export["reports_filed"].as_array().unwrap().len(), 0);
    assert_eq!(export["report_context_lines"].as_array().unwrap().len(), 0);
    assert!(!text.contains("reported ana"), "{text}");
    assert!(!text.contains("report_id"), "{text}");
    assert!(
        !text.contains("category") && !text.contains("spam"),
        "{text}"
    );
    // Her messages from the chat stay, once.
    let messages = export["messages"].as_array().unwrap();
    assert_eq!(messages.len(), 1);
    assert_eq!(messages[0]["id"], ana_line);
    assert_eq!(text.matches("ana line one").count(), 1, "{text}");
}

#[sqlx::test]
async fn export_report_context_grouped_by_report(pool: PgPool) {
    let (ana, ana_cookie) = account(&pool, "Ana", Lang::Pt, 0).await;
    let (bia, _) = account(&pool, "Bia", Lang::Pt, 0).await;
    let (caio, _) = account(&pool, "Caio", Lang::Pt, 0).await;
    let one = message(&pool, ana, "ana one").await;
    let two = message(&pool, ana, "ana two").await;
    let bia_line = message(&pool, bia, "bia words").await;
    let three = message(&pool, ana, "ana three").await;
    let caio_line = message(&pool, caio, "caio words").await;
    // Ana files two reports; line `two` is in both copies.
    let first = report(
        &pool,
        ana,
        bia,
        "first",
        &[
            (one, ana, "ana one"),
            (two, ana, "ana two"),
            (bia_line, bia, "bia words"),
        ],
    )
    .await;
    let second = report(
        &pool,
        ana,
        caio,
        "second",
        &[
            (two, ana, "ana two"),
            (three, ana, "ana three"),
            (caio_line, caio, "caio words"),
        ],
    )
    .await;
    // And Bia reports Ana with line `one`: not Ana's to see.
    report(&pool, bia, ana, "about ana", &[(one, ana, "ana one")]).await;
    let app = app_with(settings(), Some(pool.clone()));

    let (text, export) = export_of(&app, &ana_cookie).await;
    // Each line under the report it was copied into, in order, once.
    assert_eq!(
        context_keys(&export),
        vec![(first, one), (first, two), (second, two), (second, three)]
    );
    let lines = export["report_context_lines"].as_array().unwrap();
    let texts: Vec<&str> = lines.iter().map(|l| l["text"].as_str().unwrap()).collect();
    assert_eq!(texts, ["ana one", "ana two", "ana two", "ana three"]);
    let reports: Vec<i64> = export["reports_filed"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| r["id"].as_i64().unwrap())
        .collect();
    assert_eq!(reports, [first, second]);
    // Other players' lines stay out.
    assert!(!text.contains("bia words"), "{text}");
    assert!(!text.contains("caio words"), "{text}");
    assert!(!text.contains("about ana"), "{text}");
}

#[sqlx::test]
async fn export_has_no_token_or_other_players_text(pool: PgPool) {
    let w = world(&pool).await;
    let app = app_with(settings(), Some(pool.clone()));

    let response = send(&app, export_req(Some(&w.ana_cookie), None)).await;
    assert_eq!(response.status(), StatusCode::OK);
    let text = body_text(response).await;
    let token = w.ana_cookie.split_once('=').unwrap().1;
    let hash: String = Sha256::digest(session::Token::from_hex(token).unwrap().as_bytes())
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect();
    assert!(!text.contains(token), "the session token leaked");
    assert!(!text.contains(&hash), "the token's hash leaked");
    assert!(!text.contains("token"), "{text}");
    // Bia's line is in Ana's report's copy, but it is Bia's text.
    assert!(!text.contains("bia private words"), "{text}");
    // Bia's report about Ana, and its details, are Bia's.
    assert!(!text.contains("ana spammed"), "{text}");

    // Without a session: 401. From another site's page: 403, so a page
    // elsewhere cannot read it through the browser.
    let response = send(&app, export_req(None, None)).await;
    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
    let response = send(&app, export_req(Some(&w.ana_cookie), Some(OTHER_ORIGIN))).await;
    assert_eq!(response.status(), StatusCode::FORBIDDEN);
}

#[sqlx::test]
async fn delete_requires_confirm(pool: PgPool) {
    let w = world(&pool).await;
    let app = app_with(settings(), Some(pool.clone()));

    for body in [
        None,
        Some("{}"),
        Some(r#"{"confirm": false}"#),
        Some(r#"{"confirm": "true"}"#),
        Some("confirm"),
        // serde alone would read a struct from an array.
        Some("[true]"),
        Some(" \n[true]"),
    ] {
        let response = send(&app, delete_req(Some(&w.ana_cookie), body)).await;
        assert_eq!(response.status(), StatusCode::BAD_REQUEST, "{body:?}");
        assert!(
            response.headers().get(header::SET_COOKIE).is_none(),
            "{body:?}"
        );
    }
    // Without a session, or from another site's page.
    let response = send(&app, delete_req(None, CONFIRM)).await;
    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
    let response = send(
        &app,
        delete_from(Some(&w.ana_cookie), CONFIRM, OTHER_ORIGIN),
    )
    .await;
    assert_eq!(response.status(), StatusCode::FORBIDDEN);

    // Nothing was deleted.
    let rows = rows_naming(&pool, w.ana).await;
    assert!(rows.iter().all(|(_, n)| *n > 0), "{rows:?}");
}

#[sqlx::test]
async fn delete_removes_rows_in_every_table(pool: PgPool) {
    let w = world(&pool).await;
    let app = app_with(settings(), Some(pool.clone()));
    let bia_before = rows_naming(&pool, w.bia).await;

    let response = send(&app, delete_req(Some(&w.ana_cookie), CONFIRM)).await;
    assert_eq!(response.status(), StatusCode::NO_CONTENT);
    // The cookie is cleared with the same attributes it was set with.
    assert_eq!(
        header_of(&response, header::SET_COOKIE),
        session::clear_cookie()
    );
    assert!(session::clear_cookie().contains("Max-Age=0"));

    let rows = rows_naming(&pool, w.ana).await;
    assert!(none_left(&rows), "{rows:?}");
    // The held reports stay, without the link to her (ADR 054).
    let held: i64 = sqlx::query_scalar("SELECT count(*) FROM held_reports")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(held, 2);
    // The old session no longer signs anyone in.
    let response = send(&app, export_req(Some(&w.ana_cookie), None)).await;
    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);

    // Bia keeps her account, identity, session and message; she loses
    // the rows she shared with Ana (her mute of Ana) and keeps her own
    // report, now unlinked.
    let bia_after = rows_naming(&pool, w.bia).await;
    for ((table, before), (_, after)) in bia_before.iter().zip(&bia_after) {
        let expected = match *table {
            // Her mute of Ana, and Ana's mute of her.
            "mutes" => 0,
            // Her report about Ana stays; Ana's about her went with Ana.
            "reports" => 1,
            // Her line in Ana's report went with that report.
            "report_messages" => 1,
            // Her friendship with Ana went with Ana. The requests seeded
            // are between Ana and Caio, so Bia had none.
            "friendships" => 0,
            // Both lines were between Ana and Bia.
            "direct_messages" => 0,
            _ => *before,
        };
        assert_eq!(*after, expected, "{table}: {bia_after:?}");
    }
    let response = send(&app, export_req(Some(&w.bia_cookie), None)).await;
    assert_eq!(response.status(), StatusCode::OK);
}

#[sqlx::test]
async fn delete_keeps_reports_about_account_unlinked(pool: PgPool) {
    let w = world(&pool).await;
    let app = app_with(settings(), Some(pool.clone()));

    let response = send(&app, delete_req(Some(&w.ana_cookie), CONFIRM)).await;
    assert_eq!(response.status(), StatusCode::NO_CONTENT);

    // Bia's report about Ana is still there, with no link to Ana.
    let reports: Vec<(i64, i64, Option<i64>, Option<String>)> =
        sqlx::query_as("SELECT id, reporter_id, reported_id, details FROM reports")
            .fetch_all(&pool)
            .await
            .unwrap();
    assert_eq!(
        reports,
        vec![(w.about_ana, w.bia, None, Some("ana spammed".to_string()))]
    );
    // Its context copy is whole: Ana's line stays, its author nulled.
    let lines: Vec<(Option<i64>, String)> = sqlx::query_as(
        "SELECT account_id, text FROM report_messages
         WHERE report_id = $1 ORDER BY message_id",
    )
    .bind(w.about_ana)
    .fetch_all(&pool)
    .await
    .unwrap();
    assert_eq!(
        lines,
        vec![
            (None, "ana says hi".to_string()),
            (Some(w.bia), "bia private words".to_string()),
        ]
    );
    // Only that report remains; Ana's own report about Bia, and its copy,
    // went with her.
    let (copies,): (i64,) = sqlx::query_as("SELECT count(*) FROM report_messages")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(copies, 2);

    // The retention job still deletes an unlinked report, with its copy.
    sqlx::query("UPDATE reports SET created_at = now() - interval '91 days'")
        .execute(&pool)
        .await
        .unwrap();
    assert_eq!(purge(&pool, Rule::Reports).await, 1);
    let (left,): (i64,) = sqlx::query_as("SELECT count(*) FROM report_messages")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(left, 0);
}

/// Starts `app` on a random port; requests sent to clones of `app` share
/// its state, so they reach the same rooms as the sockets.
async fn serve(app: &Router) -> SocketAddr {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let app = app.clone();
    tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
    addr
}

/// Reads frames until the server closes the socket; returns the close
/// code. Fails if the socket stays open for `FRAME_WAIT`.
async fn closed_with(client: &mut Client) -> u16 {
    loop {
        let frame = tokio::time::timeout(FRAME_WAIT, client.next())
            .await
            .expect("the server closes the connection within FRAME_WAIT");
        match frame {
            Some(Ok(Message::Close(Some(frame)))) => return frame.code.into(),
            Some(Ok(Message::Close(None))) | None | Some(Err(_)) => return 1005,
            Some(Ok(_)) => {}
        }
    }
}

#[sqlx::test]
async fn delete_closes_open_connections(pool: PgPool) {
    let w = world(&pool).await;
    let app = app_with(settings(), Some(support::server_pool(&pool)));
    let addr = serve(&app).await;
    // Ana's phone, then her laptop, which takes the phone's place
    // (ADR 039: 4001), and Bia.
    let mut phone = join(addr, Some(&w.ana_cookie), Lang::Pt).await;
    let mut laptop = join(addr, Some(&w.ana_cookie), Lang::Pt).await;
    assert_eq!(closed_with(&mut phone.client).await, 4001);
    let mut bia = join(addr, Some(&w.bia_cookie), Lang::Pt).await;

    let response = send(&app, delete_req(Some(&w.ana_cookie), CONFIRM)).await;
    assert_eq!(response.status(), StatusCode::NO_CONTENT);

    assert_eq!(closed_with(&mut laptop.client).await, 1000);
    // Bia stays connected: she sees Ana leave, and still chats.
    support::chat::say(&mut bia, "still here").await;
    match support::chat::next_chat(&mut bia.client).await {
        lambdaria_shared::protocol::ServerMsg::Said { text, .. } => assert_eq!(text, "still here"),
        other => panic!("expected Bia's Said, got {other:?}"),
    }

    // A connection that opens with the deleted account's old cookie joins
    // as a guest.
    let again = join(addr, Some(&w.ana_cookie), Lang::Pt).await;
    assert_eq!(
        again.access,
        lambdaria_shared::protocol::ChatAccess::Guest,
        "the old session is gone"
    );
}

/// The GitHub login against the mock, as `tests/it/auth.rs` drives it.
mod login {
    use super::*;
    use crate::support::{github, spawn_mock_github};

    const OAUTH_COOKIE: &str = "__Host-lambdaria_oauth";

    pub async fn app(pool: PgPool) -> Router {
        let settings = Settings {
            login_allowlist: Allowlist::Ids([101].into()),
            github: Some(github(spawn_mock_github().await)),
            ..settings()
        };
        app_with(settings, Some(pool))
    }

    /// The `name=value` part of the `Set-Cookie` named `name`.
    fn cookie_pair(response: &Response, name: &str) -> Option<String> {
        response
            .headers()
            .get_all(header::SET_COOKIE)
            .iter()
            .map(|value| value.to_str().unwrap())
            .find(|cookie| cookie.starts_with(&format!("{name}=")))
            .map(|cookie| cookie.split(';').next().unwrap().to_string())
    }

    /// A full login with `code`; returns the session cookie.
    pub async fn sign_in(app: &Router, code: &str) -> String {
        let start = Request::get("/auth/github/start?age=1&lang=en")
            .body(Body::empty())
            .unwrap();
        let response = send(app, start).await;
        let location = header_of(&response, header::LOCATION);
        let state = location
            .split(['?', '&'])
            .find_map(|part| part.strip_prefix("state="))
            .unwrap()
            .to_string();
        let oauth = cookie_pair(&response, OAUTH_COOKIE).unwrap();
        let callback = Request::get(format!("/auth/github/callback?code={code}&state={state}"))
            .header(header::COOKIE, oauth)
            .body(Body::empty())
            .unwrap();
        let response = send(app, callback).await;
        cookie_pair(&response, COOKIE_NAME).expect("signed in")
    }

    pub async fn me(app: &Router, cookie: &str) -> (StatusCode, serde_json::Value) {
        let request = Request::get("/me")
            .header(header::COOKIE, cookie)
            .body(Body::empty())
            .unwrap();
        let response = send(app, request).await;
        let status = response.status();
        (
            status,
            serde_json::from_str(&body_text(response).await).unwrap(),
        )
    }
}

#[sqlx::test]
async fn login_after_delete_starts_fresh(pool: PgPool) {
    let app = login::app(pool.clone()).await;
    let cookie = login::sign_in(&app, "code-alice").await;
    let (_, me) = login::me(&app, &cookie).await;
    let old_id = me["id"].as_i64().unwrap();
    // The first-login profile, done.
    sqlx::query(
        "UPDATE accounts SET display_name = 'Alice', track = 'rust', look = '{}'::jsonb,
                             terms_version = $2, terms_accepted_at = now(),
                             profile_done_at = now()
         WHERE id = $1",
    )
    .bind(old_id)
    .bind(TERMS_VERSION)
    .execute(&pool)
    .await
    .unwrap();
    assert_eq!(login::me(&app, &cookie).await.1["needs_profile"], false);

    let response = send(&app, delete_req(Some(&cookie), CONFIRM)).await;
    assert_eq!(response.status(), StatusCode::NO_CONTENT);
    assert_eq!(login::me(&app, &cookie).await.0, StatusCode::UNAUTHORIZED);

    // The same GitHub user signs in again: a new account, back to the
    // first-login screen.
    let cookie = login::sign_in(&app, "code-alice").await;
    let (status, me) = login::me(&app, &cookie).await;
    assert_eq!(status, StatusCode::OK);
    let new_id = me["id"].as_i64().unwrap();
    assert_ne!(new_id, old_id);
    assert_eq!(me["needs_profile"], true);
    assert_eq!(me["name"], serde_json::Value::Null);
    assert!(none_left(&rows_naming(&pool, old_id).await));
    let (accounts,): (i64,) = sqlx::query_as("SELECT count(*) FROM accounts")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(accounts, 1);
    assert_eq!(
        count(
            &pool,
            "SELECT count(*) FROM auth_identities WHERE account_id = $1",
            new_id
        )
        .await,
        1
    );
}

// ---------------------------------------------------------------------------
// Build mode (M4.5 Task 5): the export lists the linked projects and their
// results; deleting the account removes them through the foreign keys.
// ---------------------------------------------------------------------------

/// Links a Rust project for `account` with stage 0 passed and incident
/// `db-pool` open; returns the project's id.
async fn build_rows(pool: &PgPool, account: i64) -> i64 {
    let (project,): (i64,) = sqlx::query_as(
        "INSERT INTO build_projects (account_id, track, repo_id, full_name, default_branch)
         VALUES ($1, 'rust', 4242, 'ana-gh/ticket-service', 'main')
         RETURNING id",
    )
    .bind(account)
    .fetch_one(pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO build_results (project_id, kind, item, status, commit_sha, issue_number, offered_at)
         VALUES ($1, 'stage', '0', 'passed', 'abc123', NULL, NULL),
                ($1, 'incident', 'db-pool', 'open', NULL, 7, now())",
    )
    .bind(project)
    .execute(pool)
    .await
    .unwrap();
    project
}

#[sqlx::test]
async fn export_lists_build_rows(pool: PgPool) {
    let (ana, ana_cookie) = account(&pool, "Ana", Lang::Pt, 0).await;
    let (bia, _) = account(&pool, "Bia", Lang::Pt, 0).await;
    build_rows(&pool, ana).await;
    // Bia's project stays out of Ana's export.
    build_rows(&pool, bia).await;
    let app = app_with(settings(), Some(pool.clone()));

    let (_, export) = export_of(&app, &ana_cookie).await;

    let projects = export["build_projects"].as_array().unwrap();
    assert_eq!(projects.len(), 1, "{export}");
    let project = &projects[0];
    assert_eq!(project["track"], "rust");
    assert_eq!(project["repo_id"], 4242);
    assert_eq!(project["full_name"], "ana-gh/ticket-service");
    assert_eq!(project["default_branch"], "main");
    assert_eq!(project["show_on_profile"], false);
    assert!(project["linked_at"].as_str().unwrap().ends_with('Z'));

    let results = export["build_results"].as_array().unwrap();
    assert_eq!(results.len(), 2, "{export}");
    // Ordered by kind, then item: the incident first.
    assert_eq!(results[0]["kind"], "incident");
    assert_eq!(results[0]["item"], "db-pool");
    assert_eq!(results[0]["status"], "open");
    assert_eq!(results[0]["issue_number"], 7);
    assert!(results[0]["offered_at"].as_str().unwrap().ends_with('Z'));
    assert_eq!(results[1]["kind"], "stage");
    assert_eq!(results[1]["item"], "0");
    assert_eq!(results[1]["status"], "passed");
    assert_eq!(results[1]["commit_sha"], "abc123");
    assert_eq!(results[1]["offered_at"], serde_json::Value::Null);
    assert!(results[1]["checked_at"].as_str().unwrap().ends_with('Z'));
    // Each result names its project's track and repository, not an id.
    assert_eq!(results[1]["track"], "rust");
}

#[sqlx::test]
async fn delete_account_removes_build_rows(pool: PgPool) {
    let (ana, ana_cookie) = account(&pool, "Ana", Lang::Pt, 0).await;
    let (bia, _) = account(&pool, "Bia", Lang::Pt, 0).await;
    let ana_project = build_rows(&pool, ana).await;
    let bia_project = build_rows(&pool, bia).await;
    let app = app_with(settings(), Some(pool.clone()));

    let response = send(&app, delete_req(Some(&ana_cookie), CONFIRM)).await;
    assert_eq!(response.status(), StatusCode::NO_CONTENT);

    const PROJECTS: &str = "SELECT count(*) FROM build_projects WHERE account_id = $1";
    const RESULTS: &str = "SELECT count(*) FROM build_results WHERE project_id = $1";
    assert_eq!(count(&pool, PROJECTS, ana).await, 0);
    assert_eq!(count(&pool, RESULTS, ana_project).await, 0);
    // Bia's project and results stay.
    assert_eq!(count(&pool, PROJECTS, bia).await, 1);
    assert_eq!(count(&pool, RESULTS, bia_project).await, 2);
}

// ---------------------------------------------------------------------------
// Moderation (M9 Task 4): the export lists the account's sanctions and, for
// a moderator, their own actions; neither says anything about anyone else.
// ---------------------------------------------------------------------------

async fn run(pool: &PgPool, sql: &'static str, id: i64) {
    sqlx::query(sql).bind(id).execute(pool).await.unwrap();
}

/// One line of the moderation history.
async fn action(
    pool: &PgPool,
    kind: &str,
    actor: i64,
    target: i64,
    report: Option<i64>,
    sanction: Option<i64>,
) {
    sqlx::query(
        "INSERT INTO mod_actions (kind, actor_id, target_id, report_id, sanction_id)
         VALUES ($1, $2, $3, $4, $5)",
    )
    .bind(kind)
    .bind(actor)
    .bind(target)
    .bind(report)
    .bind(sanction)
    .execute(pool)
    .await
    .unwrap();
}

/// A lifted mute of `target` by `moderator`, with its history row.
async fn moderation_rows(pool: &PgPool, target: i64, moderator: i64, report: Option<i64>) {
    let (sanction,): (i64,) = sqlx::query_as(
        "INSERT INTO sanctions (account_id, report_id, kind, rule, message,
                                starts_at, ends_at, lifted_at)
         VALUES ($1, $2, 'chat_mute', 'spam', 'Please slow down.',
                 '2026-01-01T10:00:00Z', '2026-01-02T10:00:00Z', '2026-01-01T12:00:00Z')
         RETURNING id",
    )
    .bind(target)
    .bind(report)
    .fetch_one(pool)
    .await
    .unwrap();
    action(
        pool,
        "sanctioned",
        moderator,
        target,
        report,
        Some(sanction),
    )
    .await;
}

#[sqlx::test]
async fn export_shows_sanctions_without_moderator_or_reporter(pool: PgPool) {
    let (ana, ana_cookie) = account(&pool, "Ana", Lang::Pt, 0).await;
    let (bia, _) = account(&pool, "Bia", Lang::Pt, 0).await;
    let (moderator, moderator_cookie) = account(&pool, "Moderator", Lang::Pt, 0).await;
    run(
        &pool,
        "INSERT INTO moderators (account_id) VALUES ($1)",
        moderator,
    )
    .await;
    // Bia reports Ana; the moderator opens the report and mutes Ana.
    let about_ana = report(&pool, bia, ana, "ana spammed", &[]).await;
    action(&pool, "viewed", moderator, ana, Some(about_ana), None).await;
    moderation_rows(&pool, ana, moderator, Some(about_ana)).await;
    let app = app_with(settings(), Some(pool.clone()));

    // The whole object, so a field added later has to be decided here.
    let (text, export) = export_of(&app, &ana_cookie).await;
    assert_eq!(
        export["sanctions"],
        serde_json::json!([{
            "kind": "chat_mute",
            "rule": "spam",
            "message": "Please slow down.",
            "starts_at": "2026-01-01T10:00:00Z",
            "ends_at": "2026-01-02T10:00:00Z",
            "lifted_at": "2026-01-01T12:00:00Z",
            "appeal_text": null,
            "appealed_at": null,
            "appeal_outcome": null,
            "appeal_decided_at": null,
        }])
    );
    assert_eq!(export["is_moderator"], false);
    // What was done to her is not listed as an action, nor is the report.
    assert_eq!(export["moderation_actions"], serde_json::json!([]));
    for secret in ["Moderator", "Bia", "ana spammed", "report_id", "viewed"] {
        assert!(!text.contains(secret), "{secret}: {text}");
    }

    // The moderator's own export: what and when, not about whom.
    let (text, export) = export_of(&app, &moderator_cookie).await;
    assert_eq!(export["is_moderator"], true);
    assert_eq!(export["sanctions"], serde_json::json!([]));
    let actions = export["moderation_actions"].as_array().unwrap();
    let kinds: Vec<&str> = actions
        .iter()
        .map(|action| action["kind"].as_str().unwrap())
        .collect();
    assert_eq!(kinds, ["viewed", "sanctioned"]);
    for action in actions {
        assert!(action["created_at"].as_str().unwrap().ends_with('Z'));
        assert_eq!(action.as_object().unwrap().len(), 2, "{action}");
    }
    for secret in ["Ana", "Bia", "ana spammed", "Please slow down."] {
        assert!(!text.contains(secret), "{secret}: {text}");
    }
}

/// What the player was told about their name is theirs to export. Saving a
/// name, or deleting the account, is what removes it.
#[sqlx::test]
async fn export_shows_a_name_reset(pool: PgPool) {
    let (ana, cookie) = account(&pool, "Panda 42", Lang::Pt, 0).await;
    run(
        &pool,
        "UPDATE accounts SET name_reset_at = '2026-01-01T10:00:00Z',
                             name_reset_message = 'Pick another.' WHERE id = $1",
        ana,
    )
    .await;
    let app = app_with(settings(), Some(pool.clone()));
    let (_, export) = export_of(&app, &cookie).await;
    assert_eq!(export["account"]["name_reset_at"], "2026-01-01T10:00:00Z");
    assert_eq!(export["account"]["name_reset_message"], "Pick another.");
}

/// A mark is only on a ban whose account is gone, but even one stored early
/// would not leave with the export (M9 Task 17).
#[sqlx::test]
async fn export_never_shows_a_ban_mark(pool: PgPool) {
    let (ana, ana_cookie) = account(&pool, "Ana", Lang::Pt, 0).await;
    support::moderation::ban(&pool, ana, SanctionLength::Day1).await;
    let app = app_with(settings(), Some(pool.clone()));
    let (_, before) = export_of(&app, &ana_cookie).await;
    run(
        &pool,
        "UPDATE sanctions SET ban_mark = 'a-stored-mark' WHERE account_id = $1",
        ana,
    )
    .await;
    let (text, after) = export_of(&app, &ana_cookie).await;
    assert_eq!(after["sanctions"], before["sanctions"]);
    assert!(!text.contains("mark"), "{text}");
}

/// The export of each of the two accounts of a friendship and of a request
/// (ADR 055): names and times, and for the sender nothing that tells a
/// declined request from a waiting one.
#[sqlx::test]
async fn export_has_friends_and_requests_of_each_side(pool: PgPool) {
    let (ana, ana_cookie) = account(&pool, "Ana", Lang::Pt, 0).await;
    let (bia, bia_cookie) = account(&pool, "Bia", Lang::Pt, 0).await;
    let (caio, caio_cookie) = account(&pool, "Caio", Lang::Pt, 0).await;
    let limit = RequestLimit::default();
    for (from, to) in [(ana, bia), (bia, ana), (ana, caio)] {
        friends::ask(&pool, &limit, from, to).await.unwrap();
    }
    let app = app_with(settings(), Some(pool.clone()));
    let waiting = export_of(&app, &ana_cookie).await.1;

    let handle = friends::list(&pool, caio).await.unwrap().received[0]
        .handle
        .clone();
    assert!(friends::decline(&pool, caio, &handle).await.unwrap());

    let (text, export) = export_of(&app, &ana_cookie).await;
    for part in ["friendships", "friend_requests_sent"] {
        assert_eq!(export[part], waiting[part], "{part}");
    }
    assert!(!text.contains("declined"), "{text}");
    for (export, friend) in [
        (export.clone(), "Bia"),
        (export_of(&app, &bia_cookie).await.1, "Ana"),
    ] {
        let friendships = export["friendships"].as_array().unwrap();
        assert_eq!(friendships.len(), 1);
        assert_eq!(friendships[0]["display_name"], friend);
        assert!(friendships[0]["since"].as_str().unwrap().ends_with('Z'));
        // A name and a time: no id and no handle.
        assert_eq!(friendships[0].as_object().unwrap().len(), 2);
    }
    let sent = export["friend_requests_sent"].as_array().unwrap();
    assert_eq!(sent.len(), 1);
    assert_eq!(sent[0]["display_name"], "Caio");
    assert!(sent[0]["sent_at"].is_string());
    assert_eq!(sent[0].as_object().unwrap().len(), 2);

    let theirs = export_of(&app, &caio_cookie).await.1;
    let received = theirs["friend_requests_received"].as_array().unwrap();
    assert_eq!(received.len(), 1);
    assert_eq!(received[0]["display_name"], "Ana");
    assert!(received[0]["declined_at"].is_string());
    assert_eq!(received[0].as_object().unwrap().len(), 3);
    assert_eq!(theirs["friend_requests_sent"].as_array().unwrap().len(), 0);
}

/// Deleting either account of a friendship, or of a request, takes it from
/// the other too.
#[sqlx::test]
async fn deleting_either_account_removes_its_friendships_and_requests(pool: PgPool) {
    let app = app_with(settings(), Some(pool.clone()));
    for (names, first_goes) in [
        (["Ana", "Bia", "Caio"], true),
        (["Davi", "Eva", "Fred"], false),
    ] {
        let mut people = Vec::new();
        for name in names {
            people.push(account(&pool, name, Lang::Pt, 0).await);
        }
        let [(one, _), (two, _), (third, _)] = people[..] else {
            panic!("three accounts");
        };
        let limit = RequestLimit::default();
        // Friends, and a request from the third person to each of the two.
        for (from, to) in [(one, two), (two, one), (third, one), (third, two)] {
            friends::ask(&pool, &limit, from, to).await.unwrap();
        }
        let (gone, stays) = if first_goes { (0, 1) } else { (1, 0) };
        let response = send(
            &app,
            delete_req(Some(&people[gone].1), Some(r#"{"confirm":true}"#)),
        )
        .await;
        assert_eq!(response.status(), StatusCode::NO_CONTENT);
        assert!(none_left(&rows_naming(&pool, people[gone].0).await));
        let left = friends::list(&pool, people[stays].0).await.unwrap();
        assert!(left.friends.is_empty());
        assert_eq!(left.received.len(), 1);
        assert_eq!(friends::list(&pool, third).await.unwrap().sent.len(), 1);
    }
}
