//! The retention job (M9 Task 18, ADR 048): each period at its last day kept
//! and its first day gone, what is never old, and what happens when the job
//! meets somebody else or a table it cannot read.
//!
//! The ages are written out here, not taken from the constants: a test that
//! read them would agree with any value. What a hold does to the job is in
//! `it/moderation/holding.rs`, and two requests at once in `it/appeals.rs`.

use std::time::Duration;

use lambdaria_server::auth::session::SESSION_TTL;
use lambdaria_server::retention::{self, LIMIT, Outcome, Rule};
use lambdaria_shared::protocol::Lang;
use sqlx::PgPool;
use sqlx::postgres::PgTransaction;

use crate::support::chat::account;
use crate::support::moderation::{marks, purge, report};

/// The last day kept and the first day gone, a minute from the period.
const DAY_30: [&str; 2] = ["29 days 23 hours 59 minutes", "30 days 1 minute"];
const DAY_90: [&str; 2] = ["89 days 23 hours 59 minutes", "90 days 1 minute"];
const YEAR: [&str; 2] = ["364 days 23 hours 59 minutes", "365 days 1 minute"];

/// Runs `sql` with an id and an age, `$1` and `$2`.
async fn run(pool: &PgPool, sql: &'static str, id: i64, age: &str) {
    let done = sqlx::query(sql).bind(id).bind(age).execute(pool).await;
    assert_eq!(done.unwrap().rows_affected(), 1);
}

/// The ids of a table that has them, in order.
async fn ids(pool: &PgPool, sql: &'static str) -> Vec<i64> {
    sqlx::query_scalar(sql).fetch_all(pool).await.unwrap()
}

const REPORTS: &str = "SELECT id FROM reports ORDER BY id";
const SANCTIONS: &str = "SELECT id FROM sanctions ORDER BY id";
const HISTORY: &str = "SELECT id FROM mod_actions ORDER BY id";

/// A reporter and a reported player.
async fn two(pool: &PgPool) -> (i64, i64) {
    let (bia, _) = account(pool, "Bia", Lang::Pt, 0).await;
    let (ana, _) = account(pool, "Ana", Lang::Pt, 0).await;
    (bia, ana)
}

/// A report made 300 days ago and closed as `status`, `age` ago.
async fn closed(pool: &PgPool, (bia, ana): (i64, i64), status: &str, age: &str) -> i64 {
    let id = report(pool, bia, ana).await;
    sqlx::query(
        "UPDATE reports SET created_at = now() - interval '300 days', status = $2,
                            decided_at = now() - $3::interval WHERE id = $1",
    )
    .bind(id)
    .bind(status)
    .bind(age)
    .execute(pool)
    .await
    .unwrap();
    id
}

/// A ban of `target` from `report`, that began 500 days ago and ends in 100.
async fn ban(pool: &PgPool, target: i64, report: Option<i64>) -> i64 {
    sqlx::query_scalar(
        "INSERT INTO sanctions (account_id, report_id, kind, rule, message, starts_at, ends_at)
         VALUES ($1, $2, 'ban', 'spam', 'Please stop.',
                 now() - interval '500 days', now() + interval '100 days') RETURNING id",
    )
    .bind(target)
    .bind(report)
    .fetch_one(pool)
    .await
    .unwrap()
}

const ENDED: &str = "UPDATE sanctions SET ends_at = now() - $2::interval WHERE id = $1";
const LIFTED: &str = "UPDATE sanctions SET lifted_at = now() - $2::interval WHERE id = $1";
const NO_END: &str =
    "UPDATE sanctions SET ends_at = 'infinity', rule = COALESCE($2, rule) WHERE id = $1";

/// An entry of the history, written `age` ago.
async fn entry(pool: &PgPool, kind: &str, sanction: Option<i64>, age: &str) -> i64 {
    sqlx::query_scalar(
        "INSERT INTO mod_actions (kind, sanction_id, created_at)
         VALUES ($1, $2, now() - $3::interval) RETURNING id",
    )
    .bind(kind)
    .bind(sanction)
    .bind(age)
    .fetch_one(pool)
    .await
    .unwrap()
}

// ---------------------------------------------------------------------------
// The table of ADR 048, row by row (the chat messages are in `it/chat.rs`)
// ---------------------------------------------------------------------------

#[sqlx::test]
async fn open_report_goes_after_90_days(pool: PgPool) {
    let (bia, ana) = two(&pool).await;
    let [kept, gone] = [report(&pool, bia, ana).await, report(&pool, bia, ana).await];
    for (id, age) in [kept, gone].into_iter().zip(DAY_90) {
        let made = "UPDATE reports SET created_at = now() - $2::interval WHERE id = $1";
        run(&pool, made, id, age).await;
    }
    assert_eq!(purge(&pool, Rule::Reports).await, 1);
    assert_eq!(ids(&pool, REPORTS).await, [kept]);
}

#[sqlx::test]
async fn dismissed_report_goes_30_days_after_the_decision(pool: PgPool) {
    let people = two(&pool).await;
    let kept = closed(&pool, people, "dismissed", DAY_30[0]).await;
    closed(&pool, people, "dismissed", DAY_30[1]).await;
    assert_eq!(purge(&pool, Rule::Reports).await, 1);
    assert_eq!(ids(&pool, REPORTS).await, [kept]);
}

#[sqlx::test]
async fn name_reset_report_goes_90_days_after_the_decision(pool: PgPool) {
    let people = two(&pool).await;
    let kept = closed(&pool, people, "acted", DAY_90[0]).await;
    closed(&pool, people, "acted", DAY_90[1]).await;
    assert_eq!(purge(&pool, Rule::Reports).await, 1);
    assert_eq!(ids(&pool, REPORTS).await, [kept]);
}

/// The dates of the report itself no longer count: it was decided 200 days
/// ago in every case.
#[sqlx::test]
async fn report_goes_90_days_after_its_sanction_ends(pool: PgPool) {
    let people = two(&pool).await;
    let mut kept = Vec::new();
    for (sql, age, stays) in [
        (ENDED, DAY_90[0], true),
        (ENDED, DAY_90[1], false),
        // Lifted: that day, not the one it would have ended.
        (LIFTED, DAY_90[0], true),
        (LIFTED, DAY_90[1], false),
        (NO_END, "spam", true),
        // Still active.
        (ENDED, "-1 days", true),
    ] {
        let id = closed(&pool, people, "acted", "200 days").await;
        let sanction = ban(&pool, people.1, Some(id)).await;
        run(&pool, sql, sanction, age).await;
        if stays {
            kept.push(id);
        }
    }
    assert_eq!(purge(&pool, Rule::Reports).await, 2);
    assert_eq!(ids(&pool, REPORTS).await, kept);
    // The sanctions are all there: their year is not over.
    assert_eq!(ids(&pool, SANCTIONS).await.len(), 6);
}

/// With several, the last to end counts, and one whose account is gone counts
/// as any other.
#[sqlx::test]
async fn every_sanction_of_a_report_counts(pool: PgPool) {
    let people = two(&pool).await;
    let id = closed(&pool, people, "acted", "200 days").await;
    let first = ban(&pool, people.1, Some(id)).await;
    let second = ban(&pool, people.1, Some(id)).await;
    run(&pool, ENDED, first, DAY_90[1]).await;
    run(&pool, ENDED, second, DAY_90[0]).await;
    sqlx::query("DELETE FROM accounts WHERE id = $1")
        .bind(people.1)
        .execute(&pool)
        .await
        .unwrap();
    assert_eq!(purge(&pool, Rule::Reports).await, 0);
    run(&pool, ENDED, second, DAY_90[1]).await;
    assert_eq!(purge(&pool, Rule::Reports).await, 1);
    assert_eq!(ids(&pool, SANCTIONS).await, [first, second]);
}

#[sqlx::test]
async fn sanction_goes_a_year_after_it_ended(pool: PgPool) {
    let (_, ana) = two(&pool).await;
    let mut kept = Vec::new();
    for (sql, age, stays) in [
        (ENDED, YEAR[0], true),
        (ENDED, YEAR[1], false),
        (LIFTED, YEAR[0], true),
        (LIFTED, YEAR[1], false),
        (NO_END, "spam", true),
        (ENDED, "-1 days", true),
    ] {
        let id = ban(&pool, ana, None).await;
        run(&pool, sql, id, age).await;
        // As the server writes them: the lift is a moment after the end.
        entry(&pool, "sanctioned", Some(id), "500 days").await;
        if sql == LIFTED {
            entry(&pool, "lifted", Some(id), age).await;
        }
        if stays {
            kept.push(id);
        }
    }
    assert_eq!(purge(&pool, Rule::Sanctions).await, 2);
    assert_eq!(ids(&pool, SANCTIONS).await, kept);
    // An entry about a sanction stays as long as the sanction does.
    let named = "SELECT sanction_id FROM mod_actions WHERE kind = 'sanctioned' ORDER BY id";
    assert_eq!(ids(&pool, named).await, kept);
}

/// Lifted a year and a minute ago, but the entry of the lift is still in its
/// last day: deleting the sanction now would take its number from the entry.
#[sqlx::test]
async fn old_sanction_waits_for_the_last_entry_that_names_it(pool: PgPool) {
    let (_, ana) = two(&pool).await;
    let id = ban(&pool, ana, None).await;
    run(&pool, LIFTED, id, YEAR[1]).await;
    entry(&pool, "sanctioned", Some(id), "500 days").await;
    let last = entry(&pool, "lifted", Some(id), YEAR[0]).await;
    assert_eq!(purge(&pool, Rule::Sanctions).await, 0);
    assert_eq!(ids(&pool, SANCTIONS).await, [id]);
    let named = "SELECT sanction_id FROM mod_actions";
    assert_eq!(ids(&pool, named).await, [id]);

    let older = "UPDATE mod_actions SET created_at = now() - $2::interval WHERE id = $1";
    run(&pool, older, last, YEAR[1]).await;
    assert_eq!(purge(&pool, Rule::Sanctions).await, 1);
    assert_eq!(ids(&pool, SANCTIONS).await, [0; 0]);
}

#[sqlx::test]
async fn history_goes_after_a_year(pool: PgPool) {
    let kept = entry(&pool, "viewed", None, YEAR[0]).await;
    entry(&pool, "viewed", None, YEAR[1]).await;
    assert_eq!(purge(&pool, Rule::History).await, 1);
    assert_eq!(ids(&pool, HISTORY).await, [kept]);
}

// ---------------------------------------------------------------------------
// What has no row in that table
// ---------------------------------------------------------------------------

/// Also the mark of a ban lifted by a server from before ADR 048's marks,
/// which did not erase it. The rest of each row stays.
#[sqlx::test]
async fn ban_marks_go_when_the_ban_ends(pool: PgPool) {
    let (_, ana) = two(&pool).await;
    let mut all = Vec::new();
    for (sql, age) in [
        (ENDED, "1 second"),
        (LIFTED, "1 second"),
        (ENDED, "-1 hour"),
        (NO_END, "spam"),
    ] {
        let id = ban(&pool, ana, None).await;
        run(&pool, sql, id, age).await;
        all.push(id);
    }
    let rows = async || -> Vec<serde_json::Value> {
        sqlx::query_scalar("SELECT to_jsonb(s) - 'ban_mark' FROM sanctions s ORDER BY id")
            .fetch_all(&pool)
            .await
            .unwrap()
    };
    sqlx::query("UPDATE sanctions SET ban_mark = '\\x01'")
        .execute(&pool)
        .await
        .unwrap();
    let before = rows().await;
    assert_eq!(purge(&pool, Rule::BanMarks).await, 2);
    let marked = "SELECT id FROM sanctions WHERE ban_mark IS NOT NULL ORDER BY id";
    assert_eq!(ids(&pool, marked).await, all[2..]);
    assert_eq!(rows().await, before);
}

#[sqlx::test]
async fn expired_sessions_are_purged(pool: PgPool) {
    let (ana, _) = account(&pool, "Ana", Lang::Pt, 0).await;
    for (code, left) in [("a", "-1 seconds"), ("b", "1 minute")] {
        sqlx::query(
            "INSERT INTO sessions (token_hash, account_id, expires_at)
             VALUES (sha256($1::text::bytea), $2, now() + $3::interval)",
        )
        .bind(code)
        .bind(ana)
        .bind(left)
        .execute(&pool)
        .await
        .unwrap();
    }
    assert_eq!(purge(&pool, Rule::Sessions).await, 1);
    // The one `account` made, and the one with a minute left.
    let valid = "SELECT count(*) FROM sessions WHERE expires_at > now()";
    assert_eq!(ids(&pool, valid).await, [2]);
}

#[sqlx::test]
async fn deletion_list_goes_after_30_days(pool: PgPool) {
    for (id, age) in [(1, DAY_30[0]), (2, DAY_30[1])] {
        let listed = "INSERT INTO account_deletions VALUES ($1, now() - $2::interval)";
        run(&pool, listed, id, age).await;
    }
    assert_eq!(purge(&pool, Rule::DeletionList).await, 1);
    let left = "SELECT account_id FROM account_deletions";
    assert_eq!(ids(&pool, left).await, [1]);
}

/// An open question report counts from the day it was sent, a closed one from
/// the day it was closed and from nothing else.
#[sqlx::test]
async fn question_report_goes_by_its_closing_or_after_a_year(pool: PgPool) {
    let (bia, _) = two(&pool).await;
    let mut kept = Vec::new();
    let [year_kept, year_gone] = YEAR;
    let [closed_kept, closed_gone] = DAY_90;
    for (n, (sent, closed, stays)) in [
        (year_kept, None, true),
        (year_gone, None, false),
        ("500 days", Some(closed_kept), true),
        ("91 days", Some(closed_gone), false),
    ]
    .into_iter()
    .enumerate()
    {
        let id: i64 = sqlx::query_scalar(
            "INSERT INTO question_reports
                 (account_id, place, source, question, variant, lang, quiz_digest, category,
                  created_at, closed_at)
             VALUES ($1, 'chapter', 'dns', $2, '', 'pt', 'd', 'typo',
                     now() - $3::interval, now() - $4::interval) RETURNING id",
        )
        .bind(bia)
        .bind(format!("c1-q{n}"))
        .bind(sent)
        .bind(closed)
        .fetch_one(&pool)
        .await
        .unwrap();
        if stays {
            kept.push(id);
        }
    }
    assert_eq!(purge(&pool, Rule::QuestionReports).await, 2);
    let left = "SELECT id FROM question_reports ORDER BY id";
    assert_eq!(ids(&pool, left).await, kept);
}

// ---------------------------------------------------------------------------
// The job itself
// ---------------------------------------------------------------------------

/// More old rows than one batch takes, as on the first run after an update,
/// and two jobs at once: together they delete each row once.
#[sqlx::test]
async fn first_run_and_two_at_once(pool: PgPool) {
    let (ana, _) = account(&pool, "Ana", Lang::Pt, 0).await;
    sqlx::query(
        "INSERT INTO messages (room, account_id, text, created_at)
         SELECT 'plaza:pt:1', $1, 'old', now() - interval '60 days'
         FROM generate_series(1, 2500)",
    )
    .bind(ana)
    .execute(&pool)
    .await
    .unwrap();
    let (one, other) = tokio::join!(
        purge(&pool, Rule::ChatMessages),
        purge(&pool, Rule::ChatMessages)
    );
    assert_eq!(one + other, 2500);
    assert_eq!(ids(&pool, "SELECT id FROM messages").await, [0; 0]);
}

/// Locks the row `id` with `sql`, as somebody else's work would, until the
/// transaction it returns is rolled back.
async fn lock_row(pool: &PgPool, sql: &'static str, id: i64) -> PgTransaction<'static> {
    let mut other = pool.begin().await.unwrap();
    let locked = sqlx::query(sql).bind(id).execute(&mut *other).await;
    assert_eq!(locked.unwrap().rows_affected(), 1);
    other
}

/// One old row that somebody else has locked: the others go without waiting
/// for it, and it goes on a later run. A job that waited would reach the
/// limit of its rule, and `purge` fails then.
#[sqlx::test]
async fn locked_row_is_left_for_the_next_run(pool: PgPool) {
    let (ana, _) = account(&pool, "Ana", Lang::Pt, 0).await;
    let made: Vec<i64> = sqlx::query_scalar(
        "INSERT INTO messages (room, account_id, text, created_at)
         SELECT 'plaza:pt:1', $1, 'old', now() - interval '60 days'
         FROM generate_series(1, 3) RETURNING id",
    )
    .bind(ana)
    .fetch_all(&pool)
    .await
    .unwrap();
    let messages = "SELECT id FROM messages ORDER BY id";
    // The first in the job's order, so every other row comes after it.
    let lock = "SELECT id FROM messages WHERE id = $1 FOR UPDATE";
    let other = lock_row(&pool, lock, made[0]).await;
    assert_eq!(purge(&pool, Rule::ChatMessages).await, 2);
    assert_eq!(ids(&pool, messages).await, [made[0]]);
    other.rollback().await.unwrap();
    assert_eq!(purge(&pool, Rule::ChatMessages).await, 1);
    assert_eq!(ids(&pool, messages).await, [0; 0]);
}

/// The same for the reports, whose rule has a query of its own.
#[sqlx::test]
async fn locked_report_is_left_for_the_next_run(pool: PgPool) {
    let people = two(&pool).await;
    let first = closed(&pool, people, "dismissed", DAY_30[1]).await;
    for _ in 0..2 {
        closed(&pool, people, "dismissed", DAY_30[1]).await;
    }
    let lock = "SELECT id FROM reports WHERE id = $1 FOR UPDATE";
    let other = lock_row(&pool, lock, first).await;
    assert_eq!(purge(&pool, Rule::Reports).await, 2);
    assert_eq!(ids(&pool, REPORTS).await, [first]);
    other.rollback().await.unwrap();
    assert_eq!(purge(&pool, Rule::Reports).await, 1);
    assert_eq!(ids(&pool, REPORTS).await, [0; 0]);
}

/// And for the ban marks, which are erased while their sanctions stay.
#[sqlx::test]
async fn locked_ban_mark_is_left_for_the_next_run(pool: PgPool) {
    let (_, ana) = two(&pool).await;
    let mut all = Vec::new();
    for _ in 0..3 {
        let id = ban(&pool, ana, None).await;
        run(&pool, ENDED, id, "1 second").await;
        all.push(id);
    }
    let mark = [1_u8];
    sqlx::query("UPDATE sanctions SET ban_mark = $1")
        .bind(&mark[..])
        .execute(&pool)
        .await
        .unwrap();
    let lock = "SELECT id FROM sanctions WHERE id = $1 FOR UPDATE";
    let other = lock_row(&pool, lock, all[0]).await;
    assert_eq!(purge(&pool, Rule::BanMarks).await, 2);
    assert_eq!(marks(&pool).await, [(all[0], mark.to_vec())]);
    other.rollback().await.unwrap();
    assert_eq!(purge(&pool, Rule::BanMarks).await, 1);
    assert_eq!(marks(&pool).await, []);
    assert_eq!(ids(&pool, SANCTIONS).await, all);
}

/// The outcomes of the rules that did not finish.
fn failed(outcomes: &[Outcome]) -> Vec<Rule> {
    let failed = outcomes.iter().filter(|one| one.failed);
    failed.map(|one| one.rule).collect()
}

/// A table that somebody else has whole: its rule gives up in time, the ones
/// after it run, and nothing is left waiting in the database.
#[sqlx::test]
async fn blocked_rule_does_not_stop_the_others(pool: PgPool) {
    account(&pool, "Ana", Lang::Pt, 0).await;
    sqlx::query("UPDATE sessions SET expires_at = now()")
        .execute(&pool)
        .await
        .unwrap();
    let mut other = pool.begin().await.unwrap();
    sqlx::query("LOCK TABLE messages IN ACCESS EXCLUSIVE MODE")
        .execute(&mut *other)
        .await
        .unwrap();
    let running = retention::run(&pool, Duration::from_millis(300));
    let outcomes = tokio::time::timeout(LIMIT, running).await.expect("in time");
    assert_eq!(failed(&outcomes), [Rule::ChatMessages]);
    let sessions = outcomes.iter().find(|one| one.rule == Rule::Sessions);
    assert_eq!(sessions.unwrap().rows, 1);
    // PostgreSQL stops the statement itself, a moment after this side did.
    let waiting = "SELECT count(*) FROM pg_stat_activity
                   WHERE datname = current_database() AND wait_event_type = 'Lock'";
    let deadline = tokio::time::Instant::now() + LIMIT;
    while ids(&pool, waiting).await != [0] {
        assert!(tokio::time::Instant::now() < deadline, "still waiting");
    }
    other.rollback().await.unwrap();
}

#[sqlx::test]
async fn failing_rule_does_not_stop_the_others(pool: PgPool) {
    account(&pool, "Ana", Lang::Pt, 0).await;
    for sql in [
        "UPDATE sessions SET expires_at = now()",
        "ALTER TABLE messages RENAME TO elsewhere",
    ] {
        sqlx::query(sql).execute(&pool).await.unwrap();
    }
    let outcomes = retention::run(&pool, LIMIT).await;
    assert_eq!(failed(&outcomes), [Rule::ChatMessages]);
    assert_eq!(ids(&pool, "SELECT count(*) FROM sessions").await, [0]);
}

// ---------------------------------------------------------------------------
// The privacy policy
// ---------------------------------------------------------------------------

/// Every period in the line of `policy` that starts with `label`, in days
/// and in the order it is written.
fn periods(policy: &str, label: &str) -> Vec<u64> {
    let start = format!("- **{label}:**");
    let line = policy.lines().find(|line| line.starts_with(&start));
    let line = line.unwrap_or_else(|| panic!("no line {start}"));
    let words: Vec<&str> = line
        .split(|c: char| !c.is_alphanumeric())
        .filter(|word| !word.is_empty())
        .collect();
    // Book ch. 4 (slices): `windows(2)` gives every pair of neighbours as a
    // slice of the same vector; nothing is copied.
    let period = |pair: &[&str]| {
        let days = match pair[1] {
            "days" | "dias" => 1,
            "year" | "ano" => 365,
            _ => return None,
        };
        pair[0].parse::<u64>().ok().map(|n| n * days)
    };
    words.windows(2).filter_map(period).collect()
}

/// Each line of both texts, against the constants the job uses. A period
/// changed in the code, or in one language only, fails here.
#[test]
fn policy_periods_match_the_constants() {
    const EN: &str = include_str!("../../../../docs/legal/privacy.en.md");
    const PT: &str = include_str!("../../../../docs/legal/privacy.pt.md");
    let days = |period: Duration| period.as_secs() / (24 * 60 * 60);
    let reports = [
        retention::OPEN_REPORT,
        retention::DISMISSED_REPORT,
        retention::SANCTIONED_REPORT,
        retention::NAME_RESET_REPORT,
    ];
    for (en, pt, expected) in [
        (
            "Chat messages",
            "Mensagens de chat",
            &[retention::CHAT_MESSAGE][..],
        ),
        (
            "Direct messages",
            "Mensagens diretas",
            &[retention::DIRECT_MESSAGE],
        ),
        ("Reports", "Denúncias", &reports),
        (
            "Mutes and bans you receive",
            "Silenciamentos e banimentos que você recebe",
            &[retention::HISTORY],
        ),
        (
            "Moderation history",
            "Histórico da moderação",
            &[retention::HISTORY, retention::HISTORY],
        ),
        ("Sign-in session", "Sessão de login", &[SESSION_TTL]),
        (
            "Question reports",
            "Avisos sobre perguntas",
            &[
                retention::CLOSED_QUESTION_REPORT,
                retention::OPEN_QUESTION_REPORT,
            ],
        ),
        // The list of deletions lasts as long as a backup.
        ("Backups", "Backups", &[retention::DELETION_LIST]),
        (
            "Deleted accounts",
            "Contas excluídas",
            &[retention::DELETION_LIST],
        ),
    ] {
        let expected: Vec<u64> = expected.iter().map(|one| days(*one)).collect();
        assert_eq!(periods(EN, en), expected, "{en}");
        assert_eq!(periods(PT, pt), expected, "{pt}");
    }
    let script = include_str!("../../../../deploy/staging/backup.sh");
    let kept = format!("\nkeep_days={}\n", days(retention::DELETION_LIST));
    assert!(script.contains(&kept), "a backup is kept as long");
}
