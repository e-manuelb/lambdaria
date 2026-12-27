//! The retention job (M9 Task 18, ADR 048): once an hour, everything past
//! its period is deleted. One [`Rule`] per kind of data, and one constant
//! per period; the privacy policy states the same periods, and a test
//! compares the two (`policy_periods_match_the_constants`).
//!
//! The database's clock decides what is old. A rule works in small batches,
//! each in a transaction of its own with a time limit, and skips a row that
//! somebody else has locked: the next hour takes it. So the job never waits
//! for a row while it holds another, two of them can run at once, and a rule
//! that fails does not stop the next one.
//!
//! The exception is what points at a report (a sanction, the history): the
//! report's deletion changes it, so those rows are waited for, in the lock
//! order of `moderation::reports`.

use std::time::Duration;

use lambdaria_shared::moderation::DISMISSED_REPORT_DAYS;
use sqlx::postgres::PgTransaction;
use sqlx::{AssertSqlSafe, PgPool};

use crate::moderation::sanctions::ACTIVE_SQL;

/// `n` days, for the constants below.
// Book ch. 3 (constants): a `const` has its value at compile time, so what
// makes it must run there too; that is what a `const fn` may do.
const fn days(n: u64) -> Duration {
    Duration::from_secs(n * 24 * 60 * 60)
}

/// A chat message, after it was sent.
pub const CHAT_MESSAGE: Duration = days(30);

/// A report nobody decided, after it was made.
pub const OPEN_REPORT: Duration = days(90);

/// A dismissed report, after the decision. The dismissed reports a moderator
/// sees counted, and a player's list of their own reports, go back as far.
pub const DISMISSED_REPORT: Duration = days(DISMISSED_REPORT_DAYS as u64);

/// A report that led to a sanction, after the sanction ended.
pub const SANCTIONED_REPORT: Duration = days(90);

/// A report closed by a name reset, or in any other way without a sanction,
/// after the decision.
pub const NAME_RESET_REPORT: Duration = days(90);

/// A sanction, after it ended, and an entry of the moderation history.
pub const HISTORY: Duration = days(365);

/// A question report nobody closed, after it was sent.
pub const OPEN_QUESTION_REPORT: Duration = days(365);

/// A question report, after it was closed. Only the closing counts, however
/// long ago it was sent.
pub const CLOSED_QUESTION_REPORT: Duration = days(90);

/// A line of the list of deleted accounts: as long as a backup is kept
/// (`keep_days` in `deploy/staging/backup.sh`).
pub const DELETION_LIST: Duration = days(30);

/// A friend request, after it was sent, declined or not (ADR 055). From then
/// on it counts for nothing, whether the job has deleted it yet or not.
pub const FRIEND_REQUEST: Duration = days(30);

/// A direct message, after it was sent (ADR 059). From then on no
/// conversation shows it, whether the job has deleted it yet or not.
pub const DIRECT_MESSAGE: Duration = days(30);

/// How often the job runs.
pub const EVERY: Duration = Duration::from_secs(60 * 60);

/// How long one batch of a rule may take, waiting included.
pub const LIMIT: Duration = Duration::from_secs(10);

/// How many rows one batch takes at most. The first run on an old database
/// may find many: in batches, a rule that is cut off keeps what it has done.
const BATCH: u64 = 1000;

/// The SQL condition for "`date` is more than `period` ago".
// Only constants of this program are ever put into the text.
fn past(date: &str, period: Duration) -> String {
    format!(
        "{date} < now() - make_interval(secs => {})",
        period.as_secs()
    )
}

/// The SQL date a row of `sanctions` ended: when it was lifted, if it was.
/// `LEAST` skips a null. An end at `infinity` is never past.
const ENDED_SQL: &str = "LEAST(sanctions.ends_at, sanctions.lifted_at)";

/// The SQL condition for "this row of `reports` is past its period", held or
/// not. A hold and its release change none of these dates, so a released
/// report has the period it always had. A decision made meanwhile counts as
/// any other: the period starts at it.
///
/// The link from a sanction is the sanction's own, so it still counts when
/// the sanctioned account is gone. With several, the last to end counts.
pub(crate) fn report_past_sql() -> String {
    format!(
        "(CASE status WHEN 'open' THEN {open} WHEN 'dismissed' THEN {dismissed} ELSE {closed} END
          AND NOT EXISTS (SELECT 1 FROM sanctions
                          WHERE sanctions.report_id = reports.id AND NOT ({sanctioned})))",
        open = past("reports.created_at", OPEN_REPORT),
        dismissed = past(DECIDED_SQL, DISMISSED_REPORT),
        closed = past(DECIDED_SQL, NAME_RESET_REPORT),
        sanctioned = past(ENDED_SQL, SANCTIONED_REPORT),
    )
}

/// The SQL condition for "the reporter's data copy leaves this row of
/// `reports` out": it is held, and without the hold it would be deleted by
/// now (ADR 054).
///
/// That is a row past its period, and also one that was decided when held and
/// already past the period of an open report. Its new date gives it a period
/// again, but the copy had lost it, and must not show it come back.
///
/// A decision older than the hold is not such a case: the row never left.
// Book ch. 3 (constants): the period is the constant the purge uses, so the
// two cannot differ.
pub(crate) fn hidden_by_hold_sql() -> String {
    // `IS TRUE`: with no decision the comparison is neither true nor false.
    format!(
        "(reports.held_at IS NOT NULL AND ({past} OR
          (reports.decided_at > GREATEST(reports.held_at, reports.created_at
               + make_interval(secs => {open}))) IS TRUE))",
        past = report_past_sql(),
        open = OPEN_REPORT.as_secs(),
    )
}

/// The SQL date a report was decided. One without it, which no server
/// writes, counts from the day it was made instead of staying for ever.
const DECIDED_SQL: &str = "COALESCE(reports.decided_at, reports.created_at)";

/// One kind of data the job deletes.
// Book ch. 6 (enums): `ALL` and the `match` in `batch` are the whole job, and
// the compiler refuses a new rule that the `match` forgot.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Rule {
    ChatMessages,
    Reports,
    BanMarks,
    History,
    Sanctions,
    Sessions,
    DeletionList,
    FriendRequests,
    DirectMessages,
    QuestionReports,
}

impl Rule {
    /// In the order they run: the history before the sanctions it names.
    pub const ALL: [Rule; 10] = [
        Rule::ChatMessages,
        Rule::Reports,
        Rule::BanMarks,
        Rule::History,
        Rule::Sanctions,
        Rule::Sessions,
        Rule::DeletionList,
        Rule::FriendRequests,
        Rule::DirectMessages,
        Rule::QuestionReports,
    ];

    /// Its name in the logs.
    fn name(self) -> &'static str {
        match self {
            Rule::ChatMessages => "chat messages",
            Rule::Reports => "reports",
            Rule::BanMarks => "ban marks",
            Rule::History => "moderation history",
            Rule::Sanctions => "sanctions",
            Rule::Sessions => "sessions",
            Rule::DeletionList => "deletion list",
            Rule::FriendRequests => "friend requests",
            Rule::DirectMessages => "direct messages",
            Rule::QuestionReports => "question reports",
        }
    }

    /// Deletes up to [`BATCH`] rows and returns how many.
    async fn batch(self, tx: &mut PgTransaction<'_>) -> Result<u64, sqlx::Error> {
        match self {
            Rule::ChatMessages => {
                let old = past("created_at", CHAT_MESSAGE);
                delete(tx, "messages", "id", &old).await
            }
            Rule::Reports => reports(tx).await,
            Rule::BanMarks => ban_marks(tx).await,
            // What names a sanction stays as long as it does: a ban can last
            // longer than the year.
            Rule::History => {
                let old = format!(
                    "{} AND NOT EXISTS (SELECT 1 FROM sanctions
                         WHERE sanctions.id = mod_actions.sanction_id AND NOT ({}))",
                    past("created_at", HISTORY),
                    past(ENDED_SQL, HISTORY),
                );
                delete(tx, "mod_actions", "id", &old).await
            }
            // After the last entry that names it (a lift is written a moment
            // after the sanction's end), so this changes no other table.
            Rule::Sanctions => {
                let old = format!(
                    "{} AND NOT EXISTS (SELECT 1 FROM mod_actions
                         WHERE mod_actions.sanction_id = sanctions.id)",
                    past(ENDED_SQL, HISTORY),
                );
                delete(tx, "sanctions", "id", &old).await
            }
            Rule::Sessions => delete(tx, "sessions", "token_hash", "expires_at <= now()").await,
            Rule::DeletionList => {
                let old = past("deleted_at", DELETION_LIST);
                delete(tx, "account_deletions", "account_id", &old).await
            }
            Rule::FriendRequests => {
                let old = past("sent_at", FRIEND_REQUEST);
                delete(tx, "friend_requests", "handle", &old).await
            }
            Rule::DirectMessages => {
                let old = past("created_at", DIRECT_MESSAGE);
                delete(tx, "direct_messages", "id", &old).await
            }
            Rule::QuestionReports => {
                let old = format!(
                    "CASE WHEN closed_at IS NULL THEN {} ELSE {} END",
                    past("created_at", OPEN_QUESTION_REPORT),
                    past("closed_at", CLOSED_QUESTION_REPORT),
                );
                delete(tx, "question_reports", "id", &old).await
            }
        }
    }
}

/// Deletes the rows of `table` that meet the condition `old`, up to
/// [`BATCH`]. `key` is a unique column of the table.
///
/// PostgreSQL checks the condition again on a row that changed since the
/// statement began, so what a request has just saved is not deleted.
async fn delete(
    tx: &mut PgTransaction<'_>,
    table: &str,
    key: &str,
    old: &str,
) -> Result<u64, sqlx::Error> {
    let sql = format!(
        "WITH old AS MATERIALIZED (
             SELECT {key} FROM {table} WHERE {old}
             ORDER BY {key} LIMIT {BATCH} FOR UPDATE SKIP LOCKED)
         DELETE FROM {table} WHERE {key} IN (SELECT {key} FROM old)"
    );
    let deleted = sqlx::query(AssertSqlSafe(sql)).execute(&mut **tx).await?;
    Ok(deleted.rows_affected())
}

/// Deletes the old reports, each with its copied messages. A held one is
/// skipped until the owner releases it, and `held_reports` is never touched:
/// only a release empties it (ADR 054).
async fn reports(tx: &mut PgTransaction<'_>) -> Result<u64, sqlx::Error> {
    let sql = format!(
        "SELECT id FROM reports WHERE held_at IS NULL AND {}
         ORDER BY id LIMIT {BATCH} FOR UPDATE SKIP LOCKED",
        report_past_sql()
    );
    let old: Vec<i64> = sqlx::query_scalar(AssertSqlSafe(sql))
        .fetch_all(&mut **tx)
        .await?;
    // The `DELETE` sets the link to the report to null in these rows. It
    // would lock them as it finds them; `privacy::delete` locks its own by
    // id, and two orders could make a circle.
    for links in [
        "SELECT id FROM sanctions WHERE report_id = ANY($1) ORDER BY id FOR NO KEY UPDATE",
        "SELECT id FROM mod_actions WHERE report_id = ANY($1) ORDER BY id FOR NO KEY UPDATE",
    ] {
        sqlx::query(links).bind(&old).execute(&mut **tx).await?;
    }
    let deleted = sqlx::query("DELETE FROM reports WHERE id = ANY($1)")
        .bind(&old)
        .execute(&mut **tx)
        .await?;
    Ok(deleted.rows_affected())
}

/// Erases the marks of the bans that are over, also of one lifted by an
/// older server, which left its mark. The rest of the sanction stays.
async fn ban_marks(tx: &mut PgTransaction<'_>) -> Result<u64, sqlx::Error> {
    let sql = format!(
        "WITH ended AS MATERIALIZED (
             SELECT id FROM sanctions WHERE ban_mark IS NOT NULL AND NOT ({ACTIVE_SQL})
             ORDER BY id LIMIT {BATCH} FOR UPDATE SKIP LOCKED)
         UPDATE sanctions SET ban_mark = NULL WHERE id IN (SELECT id FROM ended)"
    );
    let erased = sqlx::query(AssertSqlSafe(sql)).execute(&mut **tx).await?;
    Ok(erased.rows_affected())
}

/// What one rule did in one run.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Outcome {
    pub rule: Rule,
    /// The rows it deleted (for the ban marks, erased).
    pub rows: u64,
    /// Whether it stopped before the end, by an error or by the time limit.
    pub failed: bool,
}

/// Runs every rule once, whatever happens to the others. Each batch has
/// `limit` to finish; the server uses [`LIMIT`].
pub async fn run(pool: &PgPool, limit: Duration) -> Vec<Outcome> {
    let mut outcomes = Vec::new();
    for rule in Rule::ALL {
        let mut outcome = Outcome {
            rule,
            rows: 0,
            failed: false,
        };
        loop {
            // Book ch. 17 (futures): `timeout` polls the batch until the time
            // is up and then drops it, which rolls its transaction back.
            match tokio::time::timeout(limit, one_batch(pool, rule, limit)).await {
                Ok(Ok(rows)) => {
                    outcome.rows += rows;
                    if rows < BATCH {
                        break;
                    }
                }
                // Not the error's text, which can quote a row.
                Ok(Err(_)) | Err(_) => {
                    outcome.failed = true;
                    tracing::warn!(rule = rule.name(), "a retention rule did not finish");
                    break;
                }
            }
        }
        // Counts only: no text, account or number of a row.
        tracing::info!(rule = rule.name(), rows = outcome.rows, "retention");
        outcomes.push(outcome);
    }
    outcomes
}

async fn one_batch(pool: &PgPool, rule: Rule, limit: Duration) -> Result<u64, sqlx::Error> {
    let mut tx = pool.begin().await?;
    limit_statements(&mut tx, limit).await?;
    let rows = rule.batch(&mut tx).await?;
    tx.commit().await?;
    Ok(rows)
}

/// Makes PostgreSQL itself give up a statement of this transaction after
/// `limit`. A timeout on this side alone would leave the statement running
/// there, and its connection busy.
async fn limit_statements(
    conn: &mut sqlx::PgConnection,
    limit: Duration,
) -> Result<(), sqlx::Error> {
    sqlx::query("SELECT set_config('statement_timeout', $1, true)")
        .bind(limit.as_millis().to_string())
        .execute(conn)
        .await?;
    Ok(())
}

/// Starts the job: once at once, then every hour ([`EVERY`]). `main` starts it after
/// the migrations, and only with a database.
pub fn spawn(pool: PgPool) -> tokio::task::JoinHandle<()> {
    // Book ch. 17 (async tasks): the job runs as a task of its own, next to
    // the connections and rooms, for as long as the server runs.
    tokio::spawn(async move {
        let mut every = tokio::time::interval(EVERY);
        // After a long pause (a suspended VM), run once, not once per
        // missed hour.
        every.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
        loop {
            // Book ch. 17 (.await): the task sleeps here until the next
            // tick, using no thread meanwhile. The first tick is immediate.
            every.tick().await;
            run(&pool, LIMIT).await;
        }
    })
}
