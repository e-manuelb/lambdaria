//! Appeals, and what a reporter hears about their reports (M9 Task 13).
//!
//! An appeal is part of its sanction (migration 0018): one per sanction, and
//! named by the sanction's id. The player sends it while the sanction is
//! active, and an owner decides it. Nothing here decides one by itself: an
//! appeal whose sanction ended, or was lifted or replaced meanwhile, only
//! leaves the owner's list, without an outcome.
//!
//! **Lock order**: that of `reports.rs`. An appeal, a decision and the
//! deletion of the account all take the account's lock first, so they go one
//! at a time.
//!
//! The routes of the player's side are in `auth::moderation`, those of the
//! owner's side in [`super::routes`].

use lambdaria_shared::moderation::{
    AppealEntry, AppealOutcome, AppealRequest, MAX_OWN_REPORTS, ModAction, OwnAppeal, OwnReport,
    ReportOutcome, ReportPlace, SanctionKind,
};
use sqlx::postgres::{PgExecutor, PgTransaction};
use sqlx::{AssertSqlSafe, PgPool};

use super::history::{self, Action, sanction_view, secs};
use super::reports;
use super::routes::{Actor, ModError, lift_locked, report_of};
use super::sanctions::ACTIVE_SQL;
use crate::auth::AuthError;
use crate::config::Owners;
use crate::db;
use crate::retention::DISMISSED_REPORT;

/// How many appeals one page of the owner's list has.
const PAGE: i64 = 30;

/// How long a player still sees how an appeal was decided.
const DECIDED_DAYS: i32 = 30;

/// Stores the appeal of `account` in `tx`.
// Book ch. 9 (errors as values): each way to be refused is a variant of
// `ModError`, returned as soon as it is known; what is left at the end is
// the one case that writes.
pub(crate) async fn appeal(
    tx: &mut PgTransaction<'_>,
    account: i64,
    request: &AppealRequest,
) -> Result<(), ModError> {
    let locked: Option<(i64,)> =
        sqlx::query_as("SELECT id FROM accounts WHERE id = $1 FOR NO KEY UPDATE")
            .bind(account)
            .fetch_optional(&mut **tx)
            .await?;
    // Deleted since the session was read: signed out.
    if locked.is_none() {
        return Err(ModError::Auth(AuthError::NotSignedIn));
    }
    // Someone else's sanction is not found, exactly as an unknown one. The
    // clock and not `now()`, which may be before the wait for the lock.
    let row: Option<(bool, bool)> = sqlx::query_as(
        "SELECT lifted_at IS NULL AND ends_at > clock_timestamp(), appealed_at IS NOT NULL
         FROM sanctions WHERE id = $1 AND account_id = $2 FOR NO KEY UPDATE",
    )
    .bind(request.sanction)
    .bind(account)
    .fetch_optional(&mut **tx)
    .await?;
    let (active, appealed) = row.ok_or(ModError::NotFound)?;
    if !active {
        return Err(ModError::NotActive);
    }
    // Of two requests at once, the second waited above and sees the first.
    if appealed {
        return Err(ModError::AlreadyAppealed);
    }
    sqlx::query(
        "UPDATE sanctions SET appeal_text = $2, appealed_at = clock_timestamp() WHERE id = $1",
    )
    .bind(request.sanction)
    .bind(request.text.as_str())
    .execute(&mut **tx)
    .await?;
    Ok(())
}

/// The appeals of `account` it may still want to know about, newest first:
/// those of an active sanction, and those decided in the last
/// [`DECIDED_DAYS`] days. The second kind is how a player reads "lifted",
/// when the sanction itself is no longer shown.
pub(crate) async fn own(
    db: impl PgExecutor<'_>,
    account: i64,
) -> Result<Vec<OwnAppeal>, sqlx::Error> {
    // Only constants are put into the text; the values are bound.
    let sql = format!(
        "SELECT id, kind, floor(extract(epoch FROM appealed_at))::bigint, appeal_outcome
         FROM sanctions
         WHERE account_id = $1 AND appealed_at IS NOT NULL
           AND (({ACTIVE_SQL}) OR appeal_decided_at > now() - make_interval(days => $2))
         ORDER BY appealed_at DESC, id DESC"
    );
    let rows: Vec<(i64, String, i64, Option<String>)> = sqlx::query_as(AssertSqlSafe(sql))
        .bind(account)
        .bind(DECIDED_DAYS)
        .fetch_all(db)
        .await?;
    Ok(rows
        .into_iter()
        .filter_map(|(sanction, kind, sent_at, outcome)| {
            Some(OwnAppeal {
                sanction,
                // A kind from a newer server is left out, as in
                // `sanctions::active`.
                kind: SanctionKind::from_id(&kind)?,
                sent_at: secs(sent_at),
                outcome: outcome.as_deref().and_then(AppealOutcome::from_id),
            })
        })
        .collect())
}

/// A row of [`waiting`].
// Book ch. 5 (structs): with this many columns, names keep the two texts and
// the three times apart, which a tuple would not. No `Debug`: it would print
// the appeal.
#[derive(sqlx::FromRow)]
struct WaitingRow {
    id: i64,
    name: String,
    sent_at: i64,
    text: String,
    kind: String,
    rule: String,
    starts_at: i64,
    ends_at: i64,
    message: String,
    report_id: Option<i64>,
}

impl WaitingRow {
    fn entry(self) -> Option<AppealEntry> {
        Some(AppealEntry {
            id: self.id,
            // An active sanction is never a lifted one.
            sanction: sanction_view(
                self.id,
                &self.kind,
                &self.rule,
                self.starts_at,
                self.ends_at,
                None,
            )?,
            name: self.name,
            sent_at: secs(self.sent_at),
            text: self.text,
            message: self.message,
            report_id: self.report_id,
        })
    }
}

/// The appeals that wait for a decision, by sanction, after the sanction
/// `after` if given. Without the actor's own: another owner decides that
/// one. An appeal of a deleted account is not here either, since the join
/// finds no account.
pub(super) async fn waiting(
    db: impl PgExecutor<'_>,
    actor: Actor,
    after: Option<i64>,
) -> Result<Vec<AppealEntry>, sqlx::Error> {
    // A newer server's kinds are left out here, so that they do not shorten
    // a page.
    let known: Vec<&str> = SanctionKind::ALL.iter().map(|kind| kind.id()).collect();
    let sql = format!(
        "SELECT s.id, COALESCE(a.display_name, '') AS name,
                floor(extract(epoch FROM s.appealed_at))::bigint AS sent_at,
                COALESCE(s.appeal_text, '') AS text, s.kind, s.rule,
                floor(extract(epoch FROM s.starts_at))::bigint AS starts_at,
                ceil(extract(epoch FROM s.ends_at))::bigint AS ends_at,
                s.message, s.report_id
         FROM sanctions s JOIN accounts a ON a.id = s.account_id
         WHERE s.appealed_at IS NOT NULL AND s.appeal_outcome IS NULL AND {ACTIVE_SQL}
           AND s.account_id <> $1
           AND ($2::bigint IS NULL OR s.id > $2)
           AND s.kind = ANY($3)
         ORDER BY s.id LIMIT $4"
    );
    let rows: Vec<WaitingRow> = sqlx::query_as(AssertSqlSafe(sql))
        .bind(actor.account)
        .bind(after)
        .bind(known)
        .bind(PAGE)
        .fetch_all(db)
        .await?;
    Ok(rows.into_iter().filter_map(WaitingRow::entry).collect())
}

/// Decides the appeal of sanction `id`, all in `tx`, and returns the account
/// whose sanctions changed, if any.
pub(super) async fn decide(
    tx: &mut PgTransaction<'_>,
    owners: &Owners,
    actor: Actor,
    id: i64,
    outcome: AppealOutcome,
) -> Result<Option<i64>, ModError> {
    // Whose it is says which account to lock, so it is read once without a
    // lock. No sanction, no appeal and a deleted account all look the same.
    let row: Option<(Option<i64>,)> = sqlx::query_as(
        "SELECT account_id FROM sanctions WHERE id = $1 AND appealed_at IS NOT NULL",
    )
    .bind(id)
    .fetch_optional(&mut **tx)
    .await?;
    // Book ch. 9 (`?` on an `Option`): `and_then` leaves one `Option` out of
    // two, and `ok_or` turns its `None` into the refusal.
    let account = row
        .and_then(|(account,)| account)
        .ok_or(ModError::NotFound)?;
    if account == actor.account {
        return Err(ModError::OwnAccount);
    }
    reports::lock_accounts(tx, owners, actor, [Some(account)]).await?;

    // Read again under the lock. A deletion, another decision or a direct
    // lift may have come first, and none can come from here on.
    let (gone, decided, active): (bool, bool, bool) = sqlx::query_as(
        "SELECT account_id IS NULL, appeal_outcome IS NOT NULL,
                lifted_at IS NULL AND ends_at > clock_timestamp()
         FROM sanctions WHERE id = $1",
    )
    .bind(id)
    .fetch_one(&mut **tx)
    .await?;
    if gone {
        return Err(ModError::NotFound);
    }
    // Before the next one: an appeal that lifted its sanction is both, and
    // that it was decided says more.
    if decided {
        return Err(ModError::AlreadyDecided);
    }
    if !active {
        return Err(ModError::NotActive);
    }

    // The report before the sanction, as everywhere.
    let report = report_of(tx, id).await?;
    sqlx::query(
        "UPDATE sanctions SET appeal_outcome = $2, appeal_decided_at = clock_timestamp()
         WHERE id = $1",
    )
    .bind(id)
    .bind(outcome.id())
    .execute(&mut **tx)
    .await?;
    let decided = Action {
        kind: ModAction::AppealDecided,
        actor: actor.account,
        target: Some(account),
        report,
        sanction: Some(id),
    };
    history::record(tx, decided).await?;
    match outcome {
        AppealOutcome::Kept => Ok(None),
        AppealOutcome::Lifted => lift_locked(tx, actor, id).await,
    }
}

// ---------------------------------------------------------------------------
// The reporter's side
// ---------------------------------------------------------------------------

/// What the reporter hears about a row of `reports`, as a [`ReportOutcome`]
/// id. Once the reported account is gone it is the answer of a dismissed
/// report, whatever was stored, so a report already shown as `acted` changes
/// to `not_acted`. The reporter's own export still has the stored status.
const OUTCOME_SQL: &str = "CASE WHEN reported_id IS NULL THEN 'not_acted'
                                WHEN status = 'open' THEN 'open'
                                WHEN status = 'dismissed' THEN 'not_acted'
                                ELSE 'acted' END";

/// The query for the list of a player's own reports. It binds `$1` the
/// account, `$2` the seconds of [`DISMISSED_REPORT`], as far
/// back as the list goes (ADR 048), and `$3` [`MAX_OWN_REPORTS`].
///
/// The list and the count of news both read from it, so the mark never
/// counts a report the list does not show, and `is_new` is the same rows.
fn own_reports_sql() -> String {
    format!(
        "SELECT id, category, floor(extract(epoch FROM created_at))::bigint AS at, room, details,
                {OUTCOME_SQL} AS outcome,
                {OUTCOME_SQL} <> 'open' AND outcome_seen_at IS NULL AS is_new
         FROM reports
         WHERE reporter_id = $1 AND created_at > now() - make_interval(secs => $2)
         ORDER BY created_at DESC, id DESC LIMIT $3"
    )
}

/// A row of that query.
#[derive(sqlx::FromRow)]
struct OwnRow {
    id: i64,
    category: Option<String>,
    at: i64,
    room: String,
    details: Option<String>,
    outcome: String,
    is_new: bool,
}

/// The reports `account` made, newest first. It has the time limit of
/// [`db::limited`].
pub(crate) async fn own_reports(
    pool: &PgPool,
    account: i64,
) -> Result<Vec<OwnReport>, sqlx::Error> {
    let query = sqlx::query_as(AssertSqlSafe(own_reports_sql()))
        .bind(account)
        .bind(DISMISSED_REPORT.as_secs_f64())
        .bind(MAX_OWN_REPORTS as i64);
    let rows: Vec<OwnRow> = db::limited(pool, async |tx| query.fetch_all(&mut **tx).await).await?;
    Ok(rows
        .into_iter()
        .filter_map(|row| {
            Some(OwnReport {
                id: row.id,
                category: reports::category(row.category),
                reported_at: secs(row.at),
                place: ReportPlace::from_key(&row.room),
                details: row.details,
                outcome: ReportOutcome::from_id(&row.outcome)?,
                new: row.is_new,
            })
        })
        .collect())
}

/// How many reports of that list have an answer the reporter has not seen.
/// Those of a deleted account count too, as a dismissed one does.
pub(crate) async fn reports_news(
    db: impl PgExecutor<'_>,
    account: i64,
) -> Result<u32, sqlx::Error> {
    let sql = format!(
        "SELECT count(*) FROM ({}) AS own WHERE is_new",
        own_reports_sql()
    );
    let (news,): (i64,) = sqlx::query_as(AssertSqlSafe(sql))
        .bind(account)
        .bind(DISMISSED_REPORT.as_secs_f64())
        .bind(MAX_OWN_REPORTS as i64)
        .fetch_one(db)
        .await?;
    // Never more than the list has.
    Ok(u32::try_from(news).unwrap_or(0))
}

/// Marks the answers to the reports `ids` as seen by `account`. An id that is
/// unknown, someone else's, still open or already seen is skipped.
///
/// It takes ids, and not a bare "clear all": that would also clear an answer
/// that arrived after the list was read, and that nobody saw. It has the time
/// limit of [`db::limited`].
pub(crate) async fn seen(pool: &PgPool, account: i64, ids: &[i64]) -> Result<(), sqlx::Error> {
    // `SKIP LOCKED`: this locks the rows as it finds them, while the deletion
    // of an account and the purge lock theirs by id. Waiting for one of those
    // with some rows locked here could make a circle. A row that is busy just
    // stays news until the list is opened again. It does not skip a lock on
    // the whole table: the time limit is for that.
    let sql = format!(
        "UPDATE reports SET outcome_seen_at = clock_timestamp()
         WHERE id IN (SELECT id FROM reports
                      WHERE reporter_id = $1 AND id = ANY($2)
                        AND outcome_seen_at IS NULL AND {OUTCOME_SQL} <> 'open'
                      FOR NO KEY UPDATE SKIP LOCKED)"
    );
    db::limited(pool, async |tx| {
        sqlx::query(AssertSqlSafe(sql))
            .bind(account)
            .bind(ids)
            .execute(&mut **tx)
            .await?;
        Ok(())
    })
    .await
}
