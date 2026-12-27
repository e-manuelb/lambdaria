//! Holding a report (M9 Task 7B, ADR 054): who may, what stays readable and
//! where, what an account's deletion and the purge do to a held one, and how
//! the owner decides it.
//!
//! In a race the test holds a row both requests need until both wait for it:
//! PostgreSQL then gives it to them in the order they asked.

use super::*;

use lambdaria_server::config::HoldKeys;
use lambdaria_server::retention::Rule;
use lambdaria_shared::moderation::HeldSummary;

use crate::support::capture::capture_errors;
use crate::support::locks::waits_with;

const HELD: &str = "/mod/reports/held";
const REPORT_ROW: &str = "SELECT 1 FROM reports WHERE id = $1 FOR NO KEY UPDATE";
const SANCTION_ROW: &str = "SELECT 1 FROM sanctions WHERE id = $1 FOR UPDATE";
const HELD_ROW: &str = "SELECT 1 FROM held_reports WHERE report_id = $1 FOR UPDATE";
const ACCOUNT_ROW: &str = "SELECT 1 FROM accounts WHERE id = $1 FOR NO KEY UPDATE";
const DELETE: &str = "/me/delete";
const CONFIRM: &str = r#"{"confirm": true}"#;
const CATEGORY: &str = "child_safety";
const ROOM: &str = "plaza:pt:1";

/// Another fixed key, for tests only.
const OTHER_KEY: &str = "91c4d7e0a35b68f2917c4e0d5a83b6f1204d7c9e8b1a6f35027e4c9d8b3a61f5";

fn uri(report: i64, what: &str) -> String {
    format!("/mod/reports/{report}{what}")
}

async fn hold(app: &Router, who: &Who, report: i64) -> (StatusCode, Value) {
    call(app, "POST", &uri(report, "/hold"), Some(&who.cookie), "").await
}

async fn release(app: &Router, who: &Who, report: i64) -> (StatusCode, Value) {
    call(app, "POST", &uri(report, "/release"), Some(&who.cookie), "").await
}

/// Any request without a body, running on its own.
fn start(app: &Router, method: &'static str, uri: String, who: &Who) -> Running {
    let (app, cookie) = (app.clone(), who.cookie.clone());
    let body = if uri == DELETE { CONFIRM } else { "" };
    tokio::spawn(async move { ask(&app, method, &uri, &cookie, body).await })
}

/// As [`call`], for the routes outside `/mod`, which caches may keep.
async fn ask(
    app: &Router,
    method: &str,
    uri: &str,
    cookie: &str,
    body: &str,
) -> (StatusCode, Value) {
    let request = Request::builder()
        .method(method)
        .uri(uri)
        .header(header::ORIGIN, CLIENT_ORIGIN)
        .header(header::COOKIE, cookie)
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(body.to_string()))
        .unwrap();
    let response = app.clone().oneshot(request).await.unwrap();
    let status = response.status();
    let bytes = axum::body::to_bytes(response.into_body(), 1 << 20)
        .await
        .unwrap();
    (status, serde_json::from_slice(&bytes).unwrap_or_default())
}

async fn delete(app: &Router, who: &Who) {
    let deleted = ask(app, "POST", DELETE, &who.cookie, CONFIRM).await;
    assert_eq!(deleted, DONE);
}

/// Bia's report about Ana, with a category, as the owner would hold one.
async fn serious(pool: &PgPool, c: &Cast) -> i64 {
    let id = report(pool, c.bia.id, c.ana.id).await;
    sqlx::query("UPDATE reports SET category = $2 WHERE id = $1")
        .bind(id)
        .bind(CATEGORY)
        .execute(pool)
        .await
        .unwrap();
    id
}

/// The same report, held.
async fn held(pool: &PgPool, c: &Cast) -> i64 {
    let id = serious(pool, c).await;
    assert_eq!(hold(&c.app, &c.owner, id).await, DONE);
    id
}

async fn open(c: &Cast, id: i64) -> ReportDetail {
    read(&c.app, &uri(id, ""), &c.owner).await
}

async fn held_ids(c: &Cast) -> Vec<i64> {
    let page: Vec<HeldSummary> = read(&c.app, HELD, &c.owner).await;
    page.into_iter().map(|one| one.id).collect()
}

/// An app that differs only in its keys.
fn with_keys(pool: &PgPool, c: &Cast, keys: &str) -> Router {
    let settings = Settings {
        hold_keys: HoldKeys::parse(keys).unwrap(),
        ..c.settings.clone()
    };
    app_with(settings, Some(pool.clone()))
}

/// Report `id` and its lines, every column, as stored.
async fn stored(pool: &PgPool, id: i64) -> (Option<Value>, Option<Value>, Option<Value>) {
    sqlx::query_as(
        "SELECT (SELECT to_jsonb(r) FROM reports r WHERE id = $1),
                (SELECT jsonb_agg(to_jsonb(m) ORDER BY message_id)
                 FROM report_messages m WHERE report_id = $1),
                (SELECT to_jsonb(h) FROM held_reports h WHERE report_id = $1)",
    )
    .bind(id)
    .fetch_one(pool)
    .await
    .unwrap()
}

/// Past every period of a report, decided or not.
async fn make_old(pool: &PgPool, id: i64) {
    for sql in [
        "UPDATE reports SET created_at = now() - interval '91 days',
             decided_at = decided_at - interval '91 days' WHERE id = $1",
        "UPDATE held_reports SET created_at = now() - interval '91 days' WHERE report_id = $1",
    ] {
        run(pool, sql, id).await;
    }
}

async fn purge(pool: &PgPool) -> u64 {
    crate::support::moderation::purge(pool, Rule::Reports).await
}

/// Every table that has `word` in any column. A `bytea` prints as hex, so
/// the word is also looked for that way.
async fn tables_with(pool: &PgPool, word: &str) -> Vec<String> {
    let tables: Vec<String> = sqlx::query_scalar(
        "SELECT table_name::text FROM information_schema.tables
         WHERE table_schema = 'public' ORDER BY 1",
    )
    .fetch_all(pool)
    .await
    .unwrap();
    assert!(tables.contains(&"held_reports".to_string()));
    let hex: String = word.bytes().map(|byte| format!("{byte:02x}")).collect();
    let mut found = Vec::new();
    for table in tables {
        // Not `$1` for the table: a name cannot be bound.
        let sql = format!(
            "SELECT EXISTS (SELECT 1 FROM \"{table}\" AS t
                            WHERE strpos(t::text, $1) > 0 OR strpos(t::text, $2) > 0)"
        );
        let has: bool = sqlx::query_scalar(sqlx::AssertSqlSafe(sql))
            .bind(word)
            .bind(&hex)
            .fetch_one(pool)
            .await
            .unwrap();
        if has {
            found.push(table);
        }
    }
    found
}

/// The line of report `id` in the owner's list.
async fn listed(c: &Cast, id: i64) -> HeldSummary {
    let page: Vec<HeldSummary> = read(&c.app, HELD, &c.owner).await;
    page.into_iter().find(|one| one.id == id).unwrap()
}

/// How the history names each decision: its kind, report and sanction.
async fn decisions(pool: &PgPool) -> Vec<(String, Option<i64>, bool)> {
    sqlx::query_as(
        "SELECT kind, report_id, sanction_id IS NOT NULL FROM mod_actions
         WHERE kind IN ('dismissed', 'sanctioned', 'moderator_removed') ORDER BY id",
    )
    .fetch_all(pool)
    .await
    .unwrap()
}

/// Bia's report of Ana, both of whom are other people in each round.
async fn new_round(pool: &PgPool) -> (Cast, i64) {
    sqlx::query("TRUNCATE accounts RESTART IDENTITY CASCADE")
        .execute(pool)
        .await
        .unwrap();
    let c = cast(pool).await;
    let id = held(pool, &c).await;
    (c, id)
}

/// The app of [`cast`] with the moderator Nadia as a second owner.
async fn with_two_owners(pool: &PgPool, c: &Cast) -> Router {
    let owners = [
        github_id(pool, c.owner.id).await,
        github_id(pool, c.other.id).await,
    ];
    let settings = Settings {
        owners: owners.into_iter().collect(),
        ..c.settings.clone()
    };
    app_with(settings, Some(pool.clone()))
}

/// Holds a row until the caller lets it go.
async fn take(pool: &PgPool, sql: &'static str, id: i64) -> PgTransaction<'static> {
    let mut tx = pool.begin().await.unwrap();
    sqlx::query(sql).bind(id).execute(&mut *tx).await.unwrap();
    tx
}

// ---------------------------------------------------------------------------
// Who may, and what the others see
// ---------------------------------------------------------------------------

/// The role is refused whatever the number, so a moderator cannot find out
/// which reports are held.
#[sqlx::test]
async fn only_the_owner_holds_and_releases(pool: PgPool) {
    let c = cast(&pool).await;
    let (free, held) = (serious(&pool, &c).await, held(&pool, &c).await);
    let before = (stored(&pool, free).await, stored(&pool, held).await);
    let mut requests = vec![("GET", HELD.to_string()), ("GET", format!("{HELD}?odd=1"))];
    for id in [free, held, 999] {
        requests.push(("POST", uri(id, "/hold")));
        requests.push(("POST", uri(id, "/release")));
    }
    requests.push(("POST", "/mod/reports/odd/hold".to_string()));
    for (method, uri) in &requests {
        for (cookie, answer) in [
            (None, SIGNED_OUT),
            (Some(&c.ana.cookie), refused(403, "no_role")),
            (Some(&c.bia.cookie), refused(403, "no_role")),
            (Some(&c.moderator.cookie), refused(403, "owner_only")),
        ] {
            let got = call(&c.app, method, uri, cookie.map(String::as_str), "").await;
            assert_eq!(got, answer, "{method} {uri}");
        }
    }
    let after = (stored(&pool, free).await, stored(&pool, held).await);
    assert_eq!(after, before);
    assert_eq!(kinds(&pool).await, ["held"]);

    assert_eq!(hold(&c.app, &c.owner, free).await, DONE);
    assert_eq!(release(&c.app, &c.owner, held).await, DONE);
    assert_eq!(kinds(&pool).await, ["held", "held", "released"]);
    let history: Vec<HistoryEntry> = read(&c.app, "/mod/history", &c.owner).await;
    assert_eq!(history[0].action, ModAction::Released);
    assert_eq!(history[0].actor.as_deref(), Some("Olga"));
    assert_eq!(history[0].target.as_deref(), Some("Ana"));
}

#[sqlx::test]
async fn held_report_does_not_exist_for_a_moderator(pool: PgPool) {
    let c = cast(&pool).await;
    let id = held(&pool, &c).await;
    let not_found = refused(404, "not_found");
    for who in [&c.owner, &c.moderator] {
        for state in ["open", "acted", "dismissed"] {
            let uri = format!("/mod/reports?state={state}");
            assert_eq!(
                get(&c.app, &uri, who).await,
                (StatusCode::OK, json!([])),
                "{uri}"
            );
        }
    }
    assert_eq!(get(&c.app, &uri(id, ""), &c.moderator).await, not_found);
    let decided = decide(&c.app, &c.moderator, id, &dismiss()).await;
    assert_eq!(decided, not_found);
    assert_eq!(status_of(&pool, id).await, ("open".to_string(), false));
    assert_eq!(kinds(&pool).await, ["held"]);

    // It is where the owner looks for it.
    let page: Vec<HeldSummary> = read(&c.app, HELD, &c.owner).await;
    let [one] = page.as_slice() else {
        panic!("one held report: {page:?}");
    };
    assert_eq!((one.id, one.status), (id, ReportStatus::Open));
    assert!(!one.release_deletes);
    assert!(one.held_at >= one.reported_at && one.reported_at > 0);

    assert_eq!(release(&c.app, &c.owner, id).await, DONE);
    let queue: Vec<ReportSummary> = read(&c.app, "/mod/reports", &c.moderator).await;
    assert_eq!(queue.len(), 1);
    assert_eq!(decide(&c.app, &c.moderator, id, &dismiss()).await, DONE);
}

#[sqlx::test]
async fn held_list_has_pages(pool: PgPool) {
    let c = cast(&pool).await;
    let mut ids = Vec::new();
    for _ in 0..32 {
        ids.push(held(&pool, &c).await);
    }
    assert_eq!(held_ids(&c).await, ids[..30]);
    let next = format!("{HELD}?after={}", ids[29]);
    let page: Vec<HeldSummary> = read(&c.app, &next, &c.owner).await;
    assert_eq!(page.iter().map(|one| one.id).collect::<Vec<_>>(), ids[30..]);
    for query in ["after=x", "odd=1"] {
        let answer = get(&c.app, &format!("{HELD}?{query}"), &c.owner).await;
        assert_eq!(answer, refused(400, "bad_request"), "{query}");
    }
}

#[sqlx::test]
async fn hold_and_release_say_why_not(pool: PgPool) {
    let c = cast(&pool).await;
    let not_found = refused(404, "not_found");
    let odd = refused(400, "bad_request");
    for (id, refusal) in [("999", &not_found), ("-1", &not_found), ("odd", &odd)] {
        for what in ["hold", "release"] {
            let uri = format!("/mod/reports/{id}/{what}");
            let answer = call(&c.app, "POST", &uri, Some(&c.owner.cookie), "").await;
            assert_eq!(&answer, refusal, "{uri}");
        }
    }
    let id = serious(&pool, &c).await;
    let not_held = refused(409, "not_held");
    assert_eq!(release(&c.app, &c.owner, id).await, not_held);
    assert_eq!(hold(&c.app, &c.owner, id).await, DONE);
    let before = stored(&pool, id).await;
    let again = hold(&c.app, &c.owner, id).await;
    assert_eq!(again, refused(409, "already_held"));
    // Above all the seal was not made again, from the emptied row.
    assert_eq!(stored(&pool, id).await, before);
    assert_eq!(release(&c.app, &c.owner, id).await, DONE);
    assert_eq!(release(&c.app, &c.owner, id).await, not_held);
    assert_eq!(kinds(&pool).await, ["held", "released"]);
}

// ---------------------------------------------------------------------------
// What is stored
// ---------------------------------------------------------------------------

/// Nothing of the content is left in any table, in any column, and a release
/// brings back every one of them.
#[sqlx::test]
async fn hold_leaves_no_plain_text_and_release_restores_it(pool: PgPool) {
    let c = cast(&pool).await;
    let id = serious(&pool, &c).await;
    let before = stored(&pool, id).await;
    let opened = open(&c, id).await;
    assert!(!opened.held);
    // The search does find them while they are there.
    for word in [DETAILS, SAID, CATEGORY, ROOM] {
        assert!(!tables_with(&pool, word).await.is_empty(), "{word}");
    }

    assert_eq!(hold(&c.app, &c.owner, id).await, DONE);
    for word in [DETAILS, SAID, CATEGORY, ROOM, "\"oi\""] {
        assert_eq!(tables_with(&pool, word).await, [""; 0], "{word}");
    }
    // The names are only where the accounts keep them.
    assert_eq!(
        tables_with(&pool, "Bia").await,
        ["accounts", "auth_identities"]
    );
    // Nor is the key, in either form.
    for word in [HOLD_KEY, &HOLD_KEY.to_uppercase()] {
        assert_eq!(tables_with(&pool, word).await, [""; 0]);
    }

    let sealed = open(&c, id).await;
    assert_eq!(
        sealed,
        ReportDetail {
            held: true,
            held_name: Some("Ana".to_string()),
            ..opened
        }
    );

    assert_eq!(release(&c.app, &c.owner, id).await, DONE);
    assert_eq!(stored(&pool, id).await, before);
    assert_eq!(held_ids(&c).await, [0; 0]);
}

/// A report with only what it must have: no message, no category, no words.
#[sqlx::test]
async fn bare_report_is_held_and_released(pool: PgPool) {
    let c = cast(&pool).await;
    let id: i64 = scalar(
        &pool,
        "INSERT INTO reports (reporter_id, reported_id, room)
         SELECT max(id), min(id), 'house' FROM accounts RETURNING id",
    )
    .await;
    let before = stored(&pool, id).await;
    assert_eq!(hold(&c.app, &c.owner, id).await, DONE);
    let opened = open(&c, id).await;
    assert_eq!((opened.details, opened.category), (None, None));
    assert!(opened.context.is_empty());
    assert_eq!(release(&c.app, &c.owner, id).await, DONE);
    assert_eq!(stored(&pool, id).await, before);
}

/// Each opening is in the history, unlike those of other reports.
#[sqlx::test]
async fn every_opening_is_recorded(pool: PgPool) {
    let c = cast(&pool).await;
    let id = held(&pool, &c).await;
    open(&c, id).await;
    open(&c, id).await;
    assert_eq!(kinds(&pool).await, ["held", "viewed", "viewed"]);
    let named: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM mod_actions WHERE report_id = $1 AND actor_id = $2 AND target_id = $3",
    )
    .bind(id)
    .bind(c.owner.id)
    .bind(c.ana.id)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(named, 3);
}

/// If the opening cannot be recorded, it shows nothing.
#[sqlx::test]
async fn unrecorded_opening_shows_nothing(pool: PgPool) {
    let c = cast(&pool).await;
    let id = held(&pool, &c).await;
    sqlx::query("ALTER TABLE mod_actions ADD CHECK (kind <> 'viewed') NOT VALID")
        .execute(&pool)
        .await
        .unwrap();
    let answer = get(&c.app, &uri(id, ""), &c.owner).await;
    assert_eq!(answer, (StatusCode::INTERNAL_SERVER_ERROR, Value::Null));
}

/// A hold that fails half way leaves the report as it was.
#[sqlx::test]
async fn failed_hold_changes_nothing(pool: PgPool) {
    let c = cast(&pool).await;
    let id = serious(&pool, &c).await;
    let before = stored(&pool, id).await;
    // The last write of a hold is its line in the history.
    sqlx::query("ALTER TABLE mod_actions ADD CHECK (kind <> 'held') NOT VALID")
        .execute(&pool)
        .await
        .unwrap();
    let answer = hold(&c.app, &c.owner, id).await;
    assert_eq!(answer, (StatusCode::INTERNAL_SERVER_ERROR, Value::Null));
    assert_eq!(stored(&pool, id).await, before);
}

// ---------------------------------------------------------------------------
// The keys
// ---------------------------------------------------------------------------

#[sqlx::test]
async fn without_a_key_nothing_is_held(pool: PgPool) {
    let c = cast(&pool).await;
    let id = serious(&pool, &c).await;
    let before = stored(&pool, id).await;
    let no_key = with_keys(&pool, &c, "");
    let refusal = refused(503, "no_hold_key");
    assert_eq!(hold(&no_key, &c.owner, id).await, refusal);
    assert_eq!(stored(&pool, id).await, before);
    assert!(kinds(&pool).await.is_empty());
    // The rest of the panel works.
    assert_eq!(get(&no_key, &uri(id, ""), &c.owner).await.0, StatusCode::OK);
    assert_eq!(decide(&no_key, &c.owner, id, &dismiss()).await, DONE);

    // Held with a key this server does not have, or has not any more.
    let id = held(&pool, &c).await;
    let before = (stored(&pool, id).await, kinds(&pool).await);
    for app in [no_key, with_keys(&pool, &c, OTHER_KEY)] {
        assert_eq!(get(&app, &uri(id, ""), &c.owner).await, refusal);
        assert_eq!(release(&app, &c.owner, id).await, refusal);
        assert_eq!(get(&app, HELD, &c.owner).await.0, StatusCode::OK);
    }
    assert_eq!((stored(&pool, id).await, kinds(&pool).await), before);
    // The new key in front, the old one kept.
    let both = with_keys(&pool, &c, &format!("{OTHER_KEY},{HOLD_KEY}"));
    let newer = serious(&pool, &c).await;
    assert_eq!(hold(&both, &c.owner, newer).await, DONE);
    for id in [id, newer] {
        assert_eq!(get(&both, &uri(id, ""), &c.owner).await.0, StatusCode::OK);
    }
    assert_eq!(get(&c.app, &uri(newer, ""), &c.owner).await, refusal);
}

/// Damaged content, or that of another report, is refused, and nothing is
/// lost by trying.
#[sqlx::test]
async fn damaged_or_moved_content_is_refused(pool: PgPool) {
    let c = cast(&pool).await;
    let (first, second) = (held(&pool, &c).await, held(&pool, &c).await);
    let refusal = refused(500, "cannot_open");
    let refuses = async |ids: &[i64]| {
        for &id in ids {
            let before = stored(&pool, id).await;
            assert_eq!(get(&c.app, &uri(id, ""), &c.owner).await, refusal);
            assert_eq!(release(&c.app, &c.owner, id).await, refusal);
            assert_eq!(stored(&pool, id).await, before);
        }
        assert_eq!(kinds(&pool).await, ["held", "held"]);
    };

    // One changed bit, and then back.
    const FLIP: &str =
        "UPDATE held_reports SET sealed = set_byte(sealed, 5, get_byte(sealed, 5) # 1)
         WHERE report_id = $1";
    run(&pool, FLIP, first).await;
    refuses(&[first]).await;
    run(&pool, FLIP, first).await;

    // The two contents change places, each with its own nonce and key id.
    const SWAP: &str = "UPDATE held_reports h SET (key_id, nonce, sealed) =
             (SELECT key_id, nonce, sealed FROM held_reports o WHERE o.report_id <> h.report_id)
         WHERE h.report_id > $1";
    run(&pool, SWAP, 0).await;
    refuses(&[first, second]).await;
    run(&pool, SWAP, 0).await;
    for id in [first, second] {
        assert_eq!(open(&c, id).await.details.as_deref(), Some(DETAILS));
    }
}

// ---------------------------------------------------------------------------
// The purge and the usual period
// ---------------------------------------------------------------------------

#[sqlx::test]
async fn held_report_survives(pool: PgPool) {
    let c = cast(&pool).await;
    let (kept, other) = (held(&pool, &c).await, serious(&pool, &c).await);
    make_old(&pool, kept).await;
    make_old(&pool, other).await;
    assert_eq!(purge(&pool).await, 1);
    assert_eq!(stored(&pool, other).await, (None, None, None));
    let opened = open(&c, kept).await;
    assert_eq!(opened.details.as_deref(), Some(DETAILS));
    assert_eq!(opened.context.len(), 2);
}

/// Released, it has the period it always had, from the same dates: an open
/// one from the day it was made, whatever the day it was released.
#[sqlx::test]
async fn release_goes_back_to_the_normal_period(pool: PgPool) {
    let c = cast(&pool).await;
    let (new, old) = (held(&pool, &c).await, held(&pool, &c).await);
    make_old(&pool, old).await;
    for id in [new, old] {
        assert_eq!(release(&c.app, &c.owner, id).await, DONE);
    }
    assert_eq!(purge(&pool).await, 1);
    assert_eq!(stored(&pool, old).await, (None, None, None));
    assert_eq!(open(&c, new).await.details.as_deref(), Some(DETAILS));
    make_old(&pool, new).await;
    assert_eq!(purge(&pool).await, 1);
}

/// One past its period can be held as long as the purge has not come, and a
/// decided one keeps its decision.
#[sqlx::test]
async fn old_and_decided_reports_can_be_held(pool: PgPool) {
    let c = cast(&pool).await;
    let id = serious(&pool, &c).await;
    assert_eq!(decide(&c.app, &c.moderator, id, &dismiss()).await, DONE);
    make_old(&pool, id).await;
    let before = stored(&pool, id).await;
    assert_eq!(hold(&c.app, &c.owner, id).await, DONE);
    let decided = decide(&c.app, &c.owner, id, &dismiss()).await;
    assert_eq!(decided, refused(409, "already_decided"));
    assert_eq!(open(&c, id).await.status, ReportStatus::Dismissed);
    assert_eq!(purge(&pool).await, 0);
    assert_eq!(release(&c.app, &c.owner, id).await, DONE);
    assert_eq!(stored(&pool, id).await, before);
}

/// The queries of a server from before migration 0020: its purge, and its
/// moderators' decision, only reach the emptied row.
#[sqlx::test]
async fn older_server_cannot_lose_the_content(pool: PgPool) {
    let c = cast(&pool).await;
    let (purged, decided) = (held(&pool, &c).await, held(&pool, &c).await);
    run(&pool, "DELETE FROM reports WHERE id = $1", purged).await;
    run(
        &pool,
        "UPDATE reports SET status = 'dismissed', decided_at = now() WHERE id = $1",
        decided,
    )
    .await;
    assert_eq!(held_ids(&c).await, [purged, decided]);
    assert_eq!(open(&c, purged).await.details.as_deref(), Some(DETAILS));
    assert_eq!(open(&c, decided).await.status, ReportStatus::Dismissed);
    let again = hold(&c.app, &c.owner, purged).await;
    assert_eq!(again, refused(409, "already_held"));
    // The older server's decision counts, also where only its row has it.
    let late = decide(&c.app, &c.owner, decided, &dismiss()).await;
    assert_eq!(late, refused(409, "already_decided"));
    assert_eq!(decide(&c.app, &c.owner, purged, &dismiss()).await, DONE);
    // With its row gone there is nothing to put back, so no key is needed.
    let no_key = with_keys(&pool, &c, "");
    assert_eq!(release(&no_key, &c.owner, purged).await, DONE);
    assert_eq!(held_ids(&c).await, [decided]);
}

// ---------------------------------------------------------------------------
// Deciding a held report
// ---------------------------------------------------------------------------

/// The reason to decide it held: an open one this old, once released, would
/// go with the next purge before anybody could decide it.
#[sqlx::test]
async fn late_decision_saves_the_report_from_the_purge(pool: PgPool) {
    let c = cast(&pool).await;
    for decision in [dismiss(), sanction("chat_mute", "hours24")] {
        let id = held(&pool, &c).await;
        make_old(&pool, id).await;
        assert_eq!(decide(&c.app, &c.owner, id, &decision).await, DONE);
        assert_eq!(release(&c.app, &c.owner, id).await, DONE);
        assert_eq!(purge(&pool).await, 0, "{decision}");
        let detail = open(&c, id).await;
        assert_eq!(detail.details.as_deref(), Some(DETAILS));
        assert_eq!(detail.context.len(), 2);
        assert_ne!(detail.status, ReportStatus::Open);

        // From the decision, or from the sanction's end, the usual period.
        for sql in [
            "UPDATE reports SET decided_at = decided_at - interval '92 days' WHERE id = $1",
            "UPDATE sanctions SET starts_at = starts_at - interval '92 days',
                                  ends_at = ends_at - interval '92 days' WHERE report_id = $1",
        ] {
            run(&pool, sql, id).await;
        }
        assert_eq!(purge(&pool).await, 1, "{decision}");
        assert_eq!(stored(&pool, id).await, (None, None, None));
    }
}

#[sqlx::test]
async fn decided_report_stays_held_and_sealed(pool: PgPool) {
    let c = cast(&pool).await;
    for (decision, status, kind) in [
        (dismiss(), ReportStatus::Dismissed, "dismissed"),
        (
            sanction("chat_mute", "hours24"),
            ReportStatus::Acted,
            "sanctioned",
        ),
    ] {
        let id = held(&pool, &c).await;
        let (row, lines, sealed) = stored(&pool, id).await;
        let not_found = refused(404, "not_found");
        let as_moderator = async || {
            let decided = decide(&c.app, &c.moderator, id, &dismiss()).await;
            assert_eq!(decided, not_found);
            assert_eq!(get(&c.app, &uri(id, ""), &c.moderator).await, not_found);
        };
        as_moderator().await;
        assert_eq!(decide(&c.app, &c.owner, id, &decision).await, DONE);

        // Two columns of its row are new, and one of the sealed copy.
        let after = stored(&pool, id).await;
        let (mut row, mut sealed) = (row.unwrap(), sealed.unwrap());
        let decided_at = after.0.as_ref().unwrap()["decided_at"].clone();
        assert!(decided_at.is_string());
        row["status"] = json!(status.id());
        row["decided_at"] = decided_at;
        sealed["status"] = json!(status.id());
        assert_eq!(after, (Some(row), lines, Some(sealed)));

        // The second decision is refused, whatever it is, and to a moderator
        // the report still does not exist.
        for again in [dismiss(), sanction("ban", "days7")] {
            let second = decide(&c.app, &c.owner, id, &again).await;
            assert_eq!(second, refused(409, "already_decided"));
        }
        as_moderator().await;
        assert_eq!(stored(&pool, id).await, after);
        for who in [&c.owner, &c.moderator] {
            for state in ["open", "acted", "dismissed"] {
                let queue = get(&c.app, &format!("/mod/reports?state={state}"), who).await;
                assert_eq!(queue, (StatusCode::OK, json!([])), "{state}");
            }
        }

        assert_eq!(listed(&c, id).await.status, status);
        let last = decisions(&pool).await.pop().unwrap();
        assert_eq!(
            last,
            (kind.to_string(), Some(id), status == ReportStatus::Acted)
        );
        let opened = open(&c, id).await;
        assert_eq!((opened.held, opened.status), (true, status));
        assert_eq!(opened.details.as_deref(), Some(DETAILS));
    }
}

#[sqlx::test]
async fn held_report_is_decided_with_its_reporter_gone(pool: PgPool) {
    let c = cast(&pool).await;
    let ids = [held(&pool, &c).await, held(&pool, &c).await];
    let before_her_deletion = held(&pool, &c).await;
    let decided = decide(&c.app, &c.owner, before_her_deletion, &dismiss()).await;
    assert_eq!(decided, DONE);
    appoint(&pool, c.ana.id).await;
    delete(&c.app, &c.bia).await;

    // The decision made before outlives its row.
    let status = listed(&c, before_her_deletion).await.status;
    assert_eq!(status, ReportStatus::Dismissed);

    for (id, decision) in ids.into_iter().zip([dismiss(), sanction("ban", "days7")]) {
        assert_eq!(decide(&c.app, &c.owner, id, &decision).await, DONE);
    }
    assert_eq!(listed(&c, ids[0]).await.status, ReportStatus::Dismissed);
    assert_eq!(listed(&c, ids[1]).await.status, ReportStatus::Acted);
    for id in ids.into_iter().chain([before_her_deletion]) {
        let second = decide(&c.app, &c.owner, id, &dismiss()).await;
        assert_eq!(second, refused(409, "already_decided"));
    }

    // The sanction holds, with no report to point at: nor has the history.
    let given: (Option<i64>, Option<i64>, String) =
        sqlx::query_as("SELECT account_id, report_id, kind FROM sanctions")
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(given, (Some(c.ana.id), None, "ban".to_string()));
    let banned = get(&c.app, "/mod/reports", &c.ana).await;
    assert_eq!(banned, refused(403, "banned"));
    let row = |kind: &str, sanction| (kind.to_string(), None, sanction);
    assert_eq!(
        decisions(&pool).await,
        [
            row("dismissed", false),
            row("dismissed", false),
            row("sanctioned", true),
            row("moderator_removed", true),
        ]
    );
    // Released, her deletion counts again, decided or not.
    for id in ids {
        assert_eq!(open(&c, id).await.details.as_deref(), Some(DETAILS));
        assert_eq!(release(&c.app, &c.owner, id).await, DONE);
        assert_eq!(stored(&pool, id).await, (None, None, None));
    }
}

/// Whoever is gone, a refused decision stores nothing.
#[sqlx::test]
async fn held_report_about_a_deleted_account_is_only_dismissed(pool: PgPool) {
    let c = cast(&pool).await;
    let id = held(&pool, &c).await;
    let without_row = held(&pool, &c).await;
    delete(&c.app, &c.ana).await;
    run(&pool, "DELETE FROM reports WHERE id = $1", without_row).await;
    for id in [id, without_row] {
        let before = stored(&pool, id).await;
        let refusal = decide(&c.app, &c.owner, id, &sanction("ban", "days7")).await;
        assert_eq!(refusal, refused(409, "account_gone"));
        assert_eq!(stored(&pool, id).await, before);
        assert_eq!(decide(&c.app, &c.owner, id, &dismiss()).await, DONE);
        assert_eq!(listed(&c, id).await.status, ReportStatus::Dismissed);
    }
    assert_eq!(
        kinds(&pool).await,
        ["held", "held", "dismissed", "dismissed"]
    );
}

#[sqlx::test]
async fn held_report_about_an_owner_is_only_dismissed(pool: PgPool) {
    let c = cast(&pool).await;
    let app = with_two_owners(&pool, &c).await;
    for (about, reason) in [(&c.owner, "own_account"), (&c.other, "target_is_owner")] {
        let id = report(&pool, c.bia.id, about.id).await;
        assert_eq!(hold(&app, &c.owner, id).await, DONE);
        let before = stored(&pool, id).await;
        let refusal = decide(&app, &c.owner, id, &sanction("ban", "days7")).await;
        assert_eq!(refusal, refused(403, reason));
        assert_eq!(stored(&pool, id).await, before);
        assert_eq!(decide(&app, &c.owner, id, &dismiss()).await, DONE);
    }
}

/// A decision opens nothing, so it needs no key and leaves no `viewed`.
#[sqlx::test]
async fn deciding_needs_no_key(pool: PgPool) {
    let c = cast(&pool).await;
    for keys in ["", OTHER_KEY] {
        let app = with_keys(&pool, &c, keys);
        for decision in [dismiss(), sanction("chat_mute", "hours24")] {
            let id = held(&pool, &c).await;
            assert_eq!(decide(&app, &c.owner, id, &decision).await, DONE);
            assert_ne!(listed(&c, id).await.status, ReportStatus::Open);
        }
    }
    let round = ["held", "dismissed", "held", "sanctioned"];
    assert_eq!(kinds(&pool).await, [round, round].concat());
}

/// `release_deletes` says what a release and the next purge really do.
#[sqlx::test]
async fn list_says_what_a_release_deletes(pool: PgPool) {
    const DECIDED_30: &str =
        "UPDATE reports SET decided_at = now() - interval '30 days' WHERE id = $1";
    const DECIDED_29: &str =
        "UPDATE reports SET decided_at = now() - interval '29 days' WHERE id = $1";
    const DECIDED_300: &str = "UPDATE reports SET created_at = now() - interval '301 days',
             decided_at = now() - interval '300 days' WHERE id = $1";
    const ENDED_91: &str = "UPDATE sanctions SET starts_at = now() - interval '92 days',
             ends_at = now() - interval '91 days' WHERE report_id = $1";
    let c = cast(&pool).await;
    let mute = || Some(sanction("chat_mute", "days7"));
    /// Whether it was open for 91 days, the decision after that, what is
    /// changed then, and whether a release deletes it.
    type Case = (
        &'static str,
        bool,
        Option<Value>,
        &'static [&'static str],
        bool,
    );
    let cases: [Case; 8] = [
        ("new", false, None, &[], false),
        ("old and open", true, None, &[], true),
        ("old, just dismissed", true, Some(dismiss()), &[], false),
        ("old, just muted", true, mute(), &[], false),
        (
            "dismissed 29 days",
            false,
            Some(dismiss()),
            &[DECIDED_29],
            false,
        ),
        (
            "dismissed 30 days",
            false,
            Some(dismiss()),
            &[DECIDED_30],
            true,
        ),
        ("mute not over", false, mute(), &[DECIDED_300], false),
        (
            "mute long over",
            false,
            mute(),
            &[DECIDED_300, ENDED_91],
            true,
        ),
    ];
    for (case, old, decision, changes, deletes) in cases {
        let id = held(&pool, &c).await;
        if old {
            make_old(&pool, id).await;
        }
        if let Some(decision) = decision {
            assert_eq!(decide(&c.app, &c.owner, id, &decision).await, DONE);
        }
        for change in changes {
            run(&pool, change, id).await;
        }
        assert_eq!(listed(&c, id).await.release_deletes, deletes, "{case}");
        assert_eq!(release(&c.app, &c.owner, id).await, DONE);
        purge(&pool).await;
        let gone = stored(&pool, id).await.0.is_none();
        assert_eq!(gone, deletes, "{case}");
    }

    // Without its row, however new it is.
    let id = held(&pool, &c).await;
    delete(&c.app, &c.bia).await;
    assert!(listed(&c, id).await.release_deletes);
    assert_eq!(release(&c.app, &c.owner, id).await, DONE);
    assert_eq!(stored(&pool, id).await, (None, None, None));
}

// ---------------------------------------------------------------------------
// What a player sees
// ---------------------------------------------------------------------------

/// The whole answer of a player's route, without the time of an export.
async fn seen_by(c: &Cast, who: &Who, uri: &str) -> Value {
    let (status, mut body) = ask(&c.app, "GET", uri, &who.cookie, "").await;
    assert_eq!(status, StatusCode::OK, "{uri}");
    if uri == "/me/export" {
        body["exported_at"] = Value::Null;
    }
    body
}

/// An open report that had left the reporter's copy does not come back with
/// the decision: that would tell of the hold.
#[sqlx::test]
async fn late_decision_does_not_show_the_hold(pool: PgPool) {
    let c = cast(&pool).await;
    let all = async |who: &Who| {
        let mut answers = Vec::new();
        for uri in ["/me", "/me/reports", "/me/export"] {
            answers.push(seen_by(&c, who, uri).await);
        }
        answers
    };
    let nothing_filed = all(&c.bia).await;
    let nothing_about = all(&c.ana).await;
    let id = held(&pool, &c).await;
    make_old(&pool, id).await;
    assert_eq!(all(&c.bia).await, nothing_filed);
    assert_eq!(decide(&c.app, &c.owner, id, &dismiss()).await, DONE);
    assert_eq!(all(&c.bia).await, nothing_filed);
    assert_eq!(all(&c.ana).await, nothing_about);

    // A sanction is Ana's to see, as always, and nothing of its report is.
    let sanctioned = held(&pool, &c).await;
    make_old(&pool, sanctioned).await;
    let mute = sanction("chat_mute", "hours24");
    assert_eq!(decide(&c.app, &c.owner, sanctioned, &mute).await, DONE);
    assert_eq!(all(&c.bia).await, nothing_filed);
    let mut export = seen_by(&c, &c.ana, "/me/export").await;
    assert_eq!(export["sanctions"].as_array().unwrap().len(), 1);
    export["sanctions"] = json!([]);
    assert_eq!(export, nothing_about[2]);

    // Released, it is a report like any other that is kept. Held again it
    // stays there: the decision is older than this hold.
    let filed = async || seen_by(&c, &c.bia, "/me/export").await["reports_filed"].clone();
    assert_eq!(release(&c.app, &c.owner, id).await, DONE);
    let released = filed().await;
    assert_eq!(released.as_array().unwrap().len(), 1);
    assert_eq!(released[0]["id"], id);
    assert_eq!(hold(&c.app, &c.owner, id).await, DONE);
    let again = filed().await;
    assert_eq!(again.as_array().unwrap().len(), 1);
    assert_eq!(again[0]["decided_at"], released[0]["decided_at"]);
}

/// Decided within the period of an open report, the reporter sees what she
/// would without the hold: the same answer, on the same day.
#[sqlx::test]
async fn decision_in_time_reaches_the_reporter(pool: PgPool) {
    let c = cast(&pool).await;
    let (id, free) = (held(&pool, &c).await, serious(&pool, &c).await);
    for id in [id, free] {
        assert_eq!(decide(&c.app, &c.owner, id, &dismiss()).await, DONE);
    }
    assert_eq!(seen_by(&c, &c.bia, "/me").await["reports_news"], 2);
    let mine = seen_by(&c, &c.bia, "/me/reports").await;
    assert_eq!(mine[0]["outcome"], "not_acted");
    assert_eq!(mine[1]["outcome"], "not_acted");
    assert!(!mine.to_string().contains("held"), "{mine}");

    let filed = async || -> Vec<i64> {
        let export = seen_by(&c, &c.bia, "/me/export").await;
        assert!(!export.to_string().contains("held"), "{export}");
        let filed = export["reports_filed"].as_array().unwrap();
        filed
            .iter()
            .map(|one| one["id"].as_i64().unwrap())
            .collect()
    };
    assert_eq!(filed().await, [id, free]);
    // 91 days old now, and decided on the 80th; then a month later.
    for (sql, left) in [
        (
            "UPDATE reports SET created_at = now() - interval '91 days',
                 decided_at = now() - interval '11 days',
                 held_at = held_at - interval '80 days' WHERE id = $1",
            vec![id, free],
        ),
        (
            "UPDATE reports SET decided_at = now() - interval '31 days' WHERE id = $1",
            vec![],
        ),
    ] {
        for id in [id, free] {
            run(&pool, sql, id).await;
        }
        purge(&pool).await;
        assert_eq!(filed().await, left);
    }
}

#[sqlx::test]
async fn player_is_not_told_of_a_hold(pool: PgPool) {
    let c = cast(&pool).await;
    let id = serious(&pool, &c).await;
    assert_eq!(decide(&c.app, &c.moderator, id, &dismiss()).await, DONE);
    let mine = || ask(&c.app, "GET", "/me/reports", &c.bia.cookie, "");
    let export = async |who: &Who| {
        let (status, body) = ask(&c.app, "GET", "/me/export", &who.cookie, "").await;
        assert_eq!(status, StatusCode::OK);
        body
    };
    let (status, before) = mine().await;
    assert_eq!(status, StatusCode::OK);
    let about = export(&c.ana).await;

    assert_eq!(hold(&c.app, &c.owner, id).await, DONE);
    // Her list has it as one made without a category or details, from no
    // known place. Its answer and its date are the same.
    let (status, after) = mine().await;
    assert_eq!(status, StatusCode::OK);
    let mut expected = before.clone();
    let row = expected[0].as_object_mut().unwrap();
    assert_eq!(row.remove("details"), Some(json!(DETAILS)));
    assert_eq!(row.remove("category"), Some(json!(CATEGORY)));
    row.insert("place".to_string(), json!({"type": "other"}));
    assert_eq!(after, expected);
    // The one it is about has never seen anything of it.
    let same = |mut body: Value| {
        body["exported_at"] = Value::Null;
        body
    };
    assert_eq!(same(export(&c.ana).await), same(about));
    let body = export(&c.bia).await;
    let filed = body["reports_filed"].as_array().unwrap();
    assert_eq!(filed.len(), 1);
    assert_eq!(filed[0]["room"], "other");
    assert_eq!(filed[0]["details"], Value::Null);
    assert_eq!(body["report_context_lines"], json!([]));
    let text = body.to_string();
    assert!(!text.contains("held") && !text.contains(DETAILS), "{text}");

    // It still counts for who reads her other reports.
    let other = report(&pool, c.bia.id, c.ana.id).await;
    let detail: ReportDetail = read(&c.app, &uri(other, ""), &c.moderator).await;
    assert_eq!(detail.reporter_dismissed, 1);

    // And it leaves her copy on the day it would have been deleted.
    make_old(&pool, id).await;
    let filed = export(&c.bia).await["reports_filed"].clone();
    assert_eq!(filed.as_array().unwrap().len(), 1);
    assert_eq!(filed[0]["id"], other);
    assert_eq!(mine().await.1.as_array().unwrap().len(), 1);
}

// ---------------------------------------------------------------------------
// Deleting an account
// ---------------------------------------------------------------------------

/// No column of any table still has this account's id. An id is a whole
/// number here, so a longer one that contains it does not matter: `cast`
/// starts them at 7300001. Only the list of deletions has it, on purpose.
async fn assert_no_id(pool: &PgPool, id: i64) {
    assert_eq!(
        tables_with(pool, &id.to_string()).await,
        ["account_deletions"]
    );
}

#[sqlx::test]
async fn held_report_survives_its_reporters_deletion(pool: PgPool) {
    let c = cast(&pool).await;
    let (id, free) = (held(&pool, &c).await, serious(&pool, &c).await);
    mute(&pool, c.ana.id, SanctionLength::Day1).await;
    delete(&c.app, &c.bia).await;
    // Her other report goes, as always, and nothing leads to her.
    assert_eq!(stored(&pool, free).await, (None, None, None));
    assert_no_id(&pool, c.bia.id).await;

    assert_eq!(held_ids(&c).await, [id]);
    let opened = open(&c, id).await;
    assert!(opened.held);
    assert_eq!(opened.reporter_name, "Bia");
    assert_eq!(opened.reporter_dismissed, 0);
    assert_eq!(opened.details.as_deref(), Some(DETAILS));
    assert_eq!(opened.place, ReportPlace::from_key(ROOM));
    assert_eq!(opened.category, Some(ReportCategory::ChildSafety));
    let said: Vec<(&str, &str, bool)> = opened
        .context
        .iter()
        .map(|line| (line.sender.as_str(), line.text.as_str(), line.reported))
        .collect();
    assert_eq!(said, [("Bia", "oi", false), ("Ana", SAID, true)]);
    assert_eq!(opened.reported.unwrap().sanctions.len(), 1);
    make_old(&pool, id).await;
    assert_eq!(purge(&pool).await, 0);
    assert_eq!(held_ids(&c).await, [id]);

    // Released, her deletion counts again: the report goes.
    assert_eq!(release(&c.app, &c.owner, id).await, DONE);
    assert_eq!(stored(&pool, id).await, (None, None, None));
    assert_eq!(
        kinds(&pool).await,
        ["held", "sanctioned", "viewed", "released"]
    );
    let gone = get(&c.app, &uri(id, ""), &c.owner).await;
    assert_eq!(gone, refused(404, "not_found"));
}

#[sqlx::test]
async fn held_report_survives_the_reported_players_deletion(pool: PgPool) {
    let c = cast(&pool).await;
    let id = held(&pool, &c).await;
    delete(&c.app, &c.ana).await;
    assert_no_id(&pool, c.ana.id).await;
    let opened = open(&c, id).await;
    assert_eq!(opened.reported, None);
    assert_eq!(opened.held_name.as_deref(), Some("Ana"));
    assert_eq!(opened.context[1].sender, "Ana");

    // Released, it is as any other report about a deleted account.
    assert_eq!(release(&c.app, &c.owner, id).await, DONE);
    let detail: ReportDetail = read(&c.app, &uri(id, ""), &c.moderator).await;
    assert_eq!((detail.reported, detail.held_name), (None, None));
    assert_eq!(detail.context[1].sender, "");
    assert_eq!(detail.context[1].text, SAID);
    assert_eq!(detail.details.as_deref(), Some(DETAILS));
    assert_eq!(tables_with(&pool, "Ana").await, [""; 0]);
}

#[sqlx::test]
async fn held_report_survives_both_deletions(pool: PgPool) {
    let c = cast(&pool).await;
    let id = held(&pool, &c).await;
    delete(&c.app, &c.ana).await;
    delete(&c.app, &c.bia).await;
    for who in [&c.ana, &c.bia] {
        assert_no_id(&pool, who.id).await;
    }
    // The names are only under the seal.
    for word in ["Ana", "Bia", DETAILS, SAID] {
        assert_eq!(tables_with(&pool, word).await, [""; 0], "{word}");
    }
    let opened = open(&c, id).await;
    assert_eq!(opened.held_name.as_deref(), Some("Ana"));
    assert_eq!(opened.reporter_name, "Bia");
    assert_eq!(release(&c.app, &c.owner, id).await, DONE);
    assert_eq!(held_ids(&c).await, [0; 0]);
}

// ---------------------------------------------------------------------------
// Two things at once
// ---------------------------------------------------------------------------

/// A hold and a deletion, of the reporter and of the reported player, each
/// first in turn.
#[sqlx::test]
async fn hold_racing_a_deletion(pool: PgPool) {
    for (reporter_goes, hold_first) in [(true, true), (true, false), (false, true), (false, false)]
    {
        // Each round has its own people.
        sqlx::query("TRUNCATE accounts RESTART IDENTITY CASCADE")
            .execute(&pool)
            .await
            .unwrap();
        let c = cast(&pool).await;
        let id = serious(&pool, &c).await;
        let goes = if reporter_goes { &c.bia } else { &c.ana };
        let taken = take(&pool, ACCOUNT_ROW, goes.id).await;
        let holds = || start(&c.app, "POST", uri(id, "/hold"), &c.owner);
        let deletes = || start(&c.app, "POST", DELETE.to_string(), goes);
        let (hold, deletion) = if hold_first {
            let hold = holds();
            until_waiting(&pool, 1).await;
            (hold, deletes())
        } else {
            let deletion = deletes();
            until_waiting(&pool, 1).await;
            (holds(), deletion)
        };
        until_waiting(&pool, 2).await;
        taken.rollback().await.unwrap();
        let round = format!("reporter goes: {reporter_goes}, hold first: {hold_first}");
        let (hold, deleted) = (finish(hold).await, finish(deletion).await);
        assert_eq!(deleted, DONE, "{round}");
        assert_no_id(&pool, goes.id).await;
        if reporter_goes && !hold_first {
            // She was faster: the report went with her, and nothing is held.
            assert_eq!(hold, refused(404, "not_found"), "{round}");
            assert_eq!(stored(&pool, id).await, (None, None, None), "{round}");
            continue;
        }
        assert_eq!(hold, DONE, "{round}");
        let opened = open(&c, id).await;
        assert_eq!(opened.details.as_deref(), Some(DETAILS), "{round}");
        // If the account had already gone, so had its name.
        let named = opened.held_name.is_some();
        assert_eq!(named, reporter_goes || hold_first, "{round}");
    }
}

/// A hold that comes first: the purge leaves the report it has locked, and
/// does not wait for it.
#[sqlx::test]
async fn hold_before_the_purge(pool: PgPool) {
    let c = cast(&pool).await;
    let id = serious(&pool, &c).await;
    make_old(&pool, id).await;
    let taken = take(&pool, REPORT_ROW, id).await;
    let hold = start(&c.app, "POST", uri(id, "/hold"), &c.owner);
    until_waiting(&pool, 1).await;
    assert_eq!(purge(&pool).await, 0);
    taken.rollback().await.unwrap();
    assert_eq!(finish(hold).await, DONE);
    assert_eq!(purge(&pool).await, 0);
    assert_eq!(open(&c, id).await.details.as_deref(), Some(DETAILS));
}

/// The purge first, stopped at the sanction the report led to: the hold waits
/// for it and finds nothing.
#[sqlx::test]
async fn hold_after_the_purge(pool: PgPool) {
    let c = cast(&pool).await;
    let id = serious(&pool, &c).await;
    let sanction = mute(&pool, c.ana.id, SanctionLength::Day1).await;
    sqlx::query(
        "UPDATE sanctions SET report_id = $2, starts_at = now() - interval '92 days',
                              ends_at = now() - interval '91 days' WHERE id = $1",
    )
    .bind(sanction)
    .bind(id)
    .execute(&pool)
    .await
    .unwrap();
    make_old(&pool, id).await;
    let taken = take(&pool, SANCTION_ROW, sanction).await;
    let purged = {
        let pool = pool.clone();
        tokio::spawn(async move { purge(&pool).await })
    };
    until_waiting(&pool, 1).await;
    let hold = start(&c.app, "POST", uri(id, "/hold"), &c.owner);
    until_waiting(&pool, 2).await;
    taken.rollback().await.unwrap();
    assert_eq!(finish(hold).await, refused(404, "not_found"));
    let purged = tokio::time::timeout(LIMIT, purged).await.unwrap().unwrap();
    assert_eq!(purged, 1);
    assert_eq!(stored(&pool, id).await, (None, None, None));
}

/// Two holds: the second must not seal the emptied row over the content.
#[sqlx::test]
async fn two_holds_or_two_releases_at_once(pool: PgPool) {
    let c = cast(&pool).await;
    let id = serious(&pool, &c).await;
    let before = stored(&pool, id).await;
    for (what, reason) in [("/hold", "already_held"), ("/release", "not_held")] {
        let taken = take(&pool, REPORT_ROW, id).await;
        let first = start(&c.app, "POST", uri(id, what), &c.owner);
        until_waiting(&pool, 1).await;
        let second = start(&c.app, "POST", uri(id, what), &c.owner);
        until_waiting(&pool, 2).await;
        taken.rollback().await.unwrap();
        assert_eq!(finish(first).await, DONE, "{what}");
        assert_eq!(finish(second).await, refused(409, reason), "{what}");
    }
    assert_eq!(stored(&pool, id).await, before);
}

/// A moderator's decision or reading that waited for a hold finds no report,
/// and the owner's decision is stored, held or not. The owner's own reading
/// opens it, sealed.
#[sqlx::test]
async fn hold_racing_the_panel(pool: PgPool) {
    let c = cast(&pool).await;
    for (who, reads, expected) in [
        (&c.moderator, false, Some(refused(404, "not_found"))),
        (&c.moderator, true, Some(refused(404, "not_found"))),
        (&c.owner, false, Some(DONE)),
        (&c.owner, true, None),
    ] {
        let mut tries = 0;
        // Each request gives up after 2 seconds of waiting, so on a slow
        // machine one may be over before the two meet. Then they do it again,
        // with a new report. Nothing else is a reason to: the log of the try
        // must say it.
        let (id, answer) = loop {
            tries += 1;
            assert!(tries <= 10, "the two never meet");
            let (_listening, log) = capture_errors();
            let id = serious(&pool, &c).await;
            let taken = take(&pool, REPORT_ROW, id).await;
            let hold = start(&c.app, "POST", uri(id, "/hold"), &c.owner);
            let mut met = waits_with(&pool, 1, &[&hold]).await;
            let other = if reads {
                start(&c.app, "GET", uri(id, ""), who)
            } else {
                start_decide(&c.app, who, id, dismiss())
            };
            met = met && waits_with(&pool, 2, &[&hold, &other]).await;
            taken.rollback().await.unwrap();
            let (hold, other) = (finish(hold).await, finish(other).await);
            let failed = [&hold, &other].into_iter().filter(|a| **a == FAILED);
            let failed = failed.count();
            assert_eq!(log.out_of_time(), failed, "{}", log.text());
            if hold != FAILED {
                assert_eq!(hold, DONE);
            }
            if failed == 0 {
                assert!(met, "{other:?}");
                break (id, other);
            }
        };
        if let Some(expected) = expected {
            assert_eq!(answer, expected);
            let decided = answer == DONE;
            let status = if decided { "dismissed" } else { "open" };
            assert_eq!(status_of(&pool, id).await, (status.to_string(), decided));
        } else {
            let (status, body) = answer;
            assert_eq!((status, &body["held"]), (StatusCode::OK, &json!(true)));
            assert_eq!(body["details"], DETAILS);
        }
    }
}

/// The owner's decision and a deletion, of the reporter and of the reported
/// player, each first in turn. While the decision waits for the account that
/// goes, it has taken neither row of the report.
#[sqlx::test]
async fn decision_racing_a_deletion(pool: PgPool) {
    for (reporter_goes, decision_first) in
        [(true, true), (true, false), (false, true), (false, false)]
    {
        let round = format!("reporter goes: {reporter_goes}, decision first: {decision_first}");
        let (c, id) = new_round(&pool).await;
        let goes = if reporter_goes { &c.bia } else { &c.ana };
        let taken = take(&pool, ACCOUNT_ROW, goes.id).await;
        let mute = sanction("chat_mute", "hours24");
        let decides = || start_decide(&c.app, &c.owner, id, mute);
        let deletes = || start(&c.app, "POST", DELETE.to_string(), goes);
        let (decision, deletion) = if decision_first {
            let decision = decides();
            until_waiting(&pool, 1).await;
            for row in [REPORT_ROW, HELD_ROW] {
                let free = take(&pool, row, id).await;
                free.rollback().await.unwrap();
            }
            (decision, deletes())
        } else {
            let deletion = deletes();
            until_waiting(&pool, 1).await;
            (decides(), deletion)
        };
        until_waiting(&pool, 2).await;
        taken.rollback().await.unwrap();
        assert_eq!(finish(deletion).await, DONE, "{round}");
        let decided = finish(decision).await;
        assert_no_id(&pool, goes.id).await;
        let status = listed(&c, id).await.status;
        let given: i64 = scalar(&pool, "SELECT count(*) FROM sanctions").await;
        if reporter_goes || decision_first {
            assert_eq!(decided, DONE, "{round}");
            assert_eq!((status, given), (ReportStatus::Acted, 1), "{round}");
        } else {
            // The reported account was faster: only a dismissal is left.
            assert_eq!(decided, refused(409, "account_gone"), "{round}");
            assert_eq!((status, given), (ReportStatus::Open, 0), "{round}");
        }
    }
}

/// Whichever comes first, the decision is stored once and the release puts
/// the content back.
#[sqlx::test]
async fn decision_racing_a_release(pool: PgPool) {
    let c = cast(&pool).await;
    let app = with_two_owners(&pool, &c).await;
    for decision_first in [true, false] {
        let id = held(&pool, &c).await;
        let taken = take(&pool, REPORT_ROW, id).await;
        let decides = || start_decide(&app, &c.other, id, dismiss());
        let releases = || start(&app, "POST", uri(id, "/release"), &c.owner);
        let (first, second) = if decision_first {
            let first = decides();
            until_waiting(&pool, 1).await;
            (first, releases())
        } else {
            let first = releases();
            until_waiting(&pool, 1).await;
            (first, decides())
        };
        until_waiting(&pool, 2).await;
        taken.rollback().await.unwrap();
        assert_eq!(finish(first).await, DONE, "{decision_first}");
        assert_eq!(finish(second).await, DONE, "{decision_first}");
        assert_eq!(
            status_of(&pool, id).await,
            ("dismissed".to_string(), true),
            "{decision_first}"
        );
        assert_eq!(held_ids(&c).await, [0; 0]);
        assert_eq!(open(&c, id).await.details.as_deref(), Some(DETAILS));
    }
}

/// Two owners decide a held report, with its row in `reports` and without.
#[sqlx::test]
async fn two_decisions_of_a_held_report_at_once(pool: PgPool) {
    for reporter_gone in [false, true] {
        let (c, id) = new_round(&pool).await;
        let app = with_two_owners(&pool, &c).await;
        if reporter_gone {
            delete(&c.app, &c.bia).await;
        }
        let taken = take(&pool, HELD_ROW, id).await;
        let mute = sanction("chat_mute", "hours24");
        let first = start_decide(&app, &c.owner, id, mute);
        until_waiting(&pool, 1).await;
        let second = start_decide(&app, &c.other, id, dismiss());
        until_waiting(&pool, 2).await;
        taken.rollback().await.unwrap();
        assert_eq!(finish(first).await, DONE, "{reporter_gone}");
        let late = finish(second).await;
        assert_eq!(late, refused(409, "already_decided"), "{reporter_gone}");
        assert_eq!(listed(&c, id).await.status, ReportStatus::Acted);
        assert_eq!(kinds(&pool).await, ["held", "sanctioned"]);
    }
}
