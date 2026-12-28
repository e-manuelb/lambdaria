//! Holding a report past its usual deletion, encrypted (M9 Task 7B,
//! ADR 054). Only an owner holds, lists, opens, decides and releases.
//!
//! A held report is in two places. Its row in `reports` stays, emptied, for
//! whatever counts reports or points at them. Its content is in
//! `held_reports`, sealed ([`super::seal`]), and survives the first one: the
//! reporter's deletion, and an older server's purge, only reach `reports`.
//!
//! **Lock order**: that of `reports.rs`, with the reporter's account among
//! the accounts, and the row of `held_reports` after the report.

use lambdaria_shared::moderation::{
    ContextLineView, HeldSummary, ModAction, ReportCategory, ReportDetail, ReportPlace,
    ReportStatus,
};
use serde::{Deserialize, Serialize};
use sqlx::AssertSqlSafe;
use sqlx::postgres::{PgExecutor, PgTransaction};

use super::hiding::{self, ReportedMessage};
use super::history::{self, Action, secs};
use super::reports::{ToDecide, dismissed_reports, lock_accounts, player};
use super::routes::{Actor, ModError};
use super::seal::{self, HoldKeys, SealError, Sealed};
use crate::config::Owners;
use crate::retention::report_past_sql;

/// How many reports one page of the owner's list has.
const PAGE: i64 = 30;

/// The room an emptied report has. It is no room's key, so it reads as
/// [`ReportPlace::Other`], and it does not say why.
const NO_ROOM: &str = "other";

/// The content of a held report: what is sealed. No account id goes in here,
/// since nothing could take it out when the account is deleted (ADR 054).
// No `Debug`: it would print the content.
#[derive(Serialize, Deserialize)]
pub(super) struct Content {
    room: String,
    category: Option<String>,
    details: Option<String>,
    reporter_name: String,
    /// `None` if that account was already gone at the hold.
    reported_name: Option<String>,
    lines: Vec<Line>,
}

impl Content {
    /// The reported message, if the report was about one.
    pub(super) fn message(&self) -> Option<ReportedMessage> {
        // Book ch. 13 (iterators): `find` stops at the first line the closure
        // accepts; only one is the reported message.
        let line = self.lines.iter().find(|line| line.reported);
        ReportedMessage::new(&self.room, line.map(|line| line.message_id))
    }
}

/// One copied chat message.
#[derive(Serialize, Deserialize, sqlx::FromRow)]
struct Line {
    /// Its number, for a release to put the text back.
    message_id: i64,
    sender: String,
    text: String,
    at: i64,
    /// Whether this is the reported message itself.
    reported: bool,
}

/// Whether report `id` is held.
pub(super) async fn is_held(db: impl PgExecutor<'_>, id: i64) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM held_reports WHERE report_id = $1)")
        .bind(id)
        .fetch_one(db)
        .await
}

/// Who made report `id`, and whom it is about (`None`: deleted).
async fn parties(
    tx: &mut PgTransaction<'_>,
    id: i64,
) -> Result<Option<(i64, Option<i64>)>, sqlx::Error> {
    sqlx::query_as("SELECT reporter_id, reported_id FROM reports WHERE id = $1")
        .bind(id)
        .fetch_optional(&mut **tx)
        .await
}

/// Seals the content of report `id` and empties the plain copy, all in `tx`.
/// Nothing is stored until the caller commits.
pub(super) async fn hold(
    tx: &mut PgTransaction<'_>,
    owners: &Owners,
    keys: &HoldKeys,
    actor: Actor,
    id: i64,
) -> Result<(), ModError> {
    let Some((reporter, reported)) = parties(tx, id).await? else {
        // Its row may be gone and its sealed copy not.
        return Err(match is_held(&mut **tx, id).await? {
            true => ModError::AlreadyHeld,
            false => ModError::NotFound,
        });
    };
    // The reporter's too: the new row names both, so storing it needs their
    // accounts, and taking one after the report could wait in a circle with
    // its deletion.
    lock_accounts(tx, owners, actor, [Some(reporter), reported]).await?;
    // From here on neither the purge nor a deletion can take the report. One
    // that came first left nothing to hold.
    let locked: Option<(bool,)> =
        sqlx::query_as("SELECT held_at IS NOT NULL FROM reports WHERE id = $1 FOR NO KEY UPDATE")
            .bind(id)
            .fetch_optional(&mut **tx)
            .await?;
    // Book ch. 19 (patterns): the pattern reaches into the tuple in the
    // `Option`, and each arm is one answer.
    match locked {
        None => return Err(ModError::NotFound),
        Some((true,)) => return Err(ModError::AlreadyHeld),
        Some((false,)) => {}
    }

    let content = content_of(tx, id).await?;
    let bytes = serde_json::to_vec(&content).map_err(|_| SealError::Failed)?;
    let stored = seal::seal(keys, id, bytes)?;
    sqlx::query(
        "INSERT INTO held_reports (report_id, reporter_id, reported_id, status, created_at,
                                   held_at, key_id, nonce, sealed)
         SELECT id, reporter_id, reported_id, status, created_at, clock_timestamp(), $2, $3, $4
         FROM reports WHERE id = $1",
    )
    .bind(id)
    .bind(&stored.key_id)
    .bind(&stored.nonce)
    .bind(&stored.sealed)
    .execute(&mut **tx)
    .await?;
    // The plain copy goes in the same transaction, so there is no moment
    // with both, and none with neither.
    sqlx::query(
        "UPDATE reports SET held_at = clock_timestamp(), room = $2, category = NULL,
                details = NULL
         WHERE id = $1",
    )
    .bind(id)
    .bind(NO_ROOM)
    .execute(&mut **tx)
    .await?;
    sqlx::query("UPDATE report_messages SET text = '' WHERE report_id = $1")
        .bind(id)
        .execute(&mut **tx)
        .await?;
    let target = parties(tx, id).await?.and_then(|(_, reported)| reported);
    record(tx, ModAction::Held, actor, target, Some(id)).await?;
    Ok(())
}

/// The content of report `id`, which the caller has locked.
async fn content_of(tx: &mut PgTransaction<'_>, id: i64) -> Result<Content, sqlx::Error> {
    let lines: Vec<Line> = sqlx::query_as(
        "SELECT m.message_id, COALESCE(a.display_name, '') AS sender, m.text,
                floor(extract(epoch FROM m.sent_at))::bigint AS at,
                m.message_id IS NOT DISTINCT FROM r.message_id AS reported
         FROM report_messages m
         JOIN reports r ON r.id = m.report_id
         LEFT JOIN accounts a ON a.id = m.account_id
         WHERE m.report_id = $1
         ORDER BY m.message_id",
    )
    .bind(id)
    .fetch_all(&mut **tx)
    .await?;
    // The names are copied here and nowhere else: after a deletion they are
    // all that says who it was (ADR 054).
    let (room, category, details, reporter_name, reported_name) = sqlx::query_as(
        "SELECT r.room, r.category, r.details, COALESCE(a.display_name, ''),
                CASE WHEN b.id IS NOT NULL THEN COALESCE(b.display_name, '') END
         FROM reports r
         JOIN accounts a ON a.id = r.reporter_id
         LEFT JOIN accounts b ON b.id = r.reported_id
         WHERE r.id = $1",
    )
    .bind(id)
    .fetch_one(&mut **tx)
    .await?;
    Ok(Content {
        room,
        category,
        details,
        reporter_name,
        reported_name,
        lines,
    })
}

/// A held report, as [`lock_held`] finds it.
#[derive(sqlx::FromRow)]
struct Held {
    reporter_id: Option<i64>,
    reported_id: Option<i64>,
    status: String,
    at: i64,
    /// Whether its row in `reports` is still there.
    in_reports: bool,
    #[sqlx(flatten)]
    stored: Sealed,
}

impl Held {
    /// The content of report `id`, decrypted.
    fn open(self, keys: &HoldKeys, id: i64) -> Result<Content, SealError> {
        decrypt(keys, id, self.stored)
    }

    /// The report, for the history to name it.
    fn in_history(&self, id: i64) -> Option<i64> {
        self.in_reports.then_some(id)
    }
}

/// What `stored` says about report `id`.
fn decrypt(keys: &HoldKeys, id: i64, stored: Sealed) -> Result<Content, SealError> {
    let bytes = seal::open(keys, id, stored)?;
    serde_json::from_slice(&bytes).map_err(|_| SealError::CannotOpen)
}

/// The content of report `id` if it is held, for a caller that has locked it
/// ([`lock_to_decide`]) and shows none of it.
pub(super) async fn content(
    tx: &mut PgTransaction<'_>,
    keys: &HoldKeys,
    id: i64,
) -> Result<Option<Content>, ModError> {
    let stored: Option<Sealed> =
        sqlx::query_as("SELECT key_id, nonce, sealed FROM held_reports WHERE report_id = $1")
            .bind(id)
            .fetch_optional(&mut **tx)
            .await?;
    match stored {
        Some(stored) => Ok(Some(decrypt(keys, id, stored)?)),
        None => Ok(None),
    }
}

/// Locks the accounts of held report `id`, its row in `reports` and the
/// sealed one, until the transaction ends.
async fn lock_held(
    tx: &mut PgTransaction<'_>,
    owners: &Owners,
    actor: Actor,
    id: i64,
) -> Result<Held, ModError> {
    let accounts: Option<(Option<i64>, Option<i64>)> =
        sqlx::query_as("SELECT reporter_id, reported_id FROM held_reports WHERE report_id = $1")
            .bind(id)
            .fetch_optional(&mut **tx)
            .await?;
    let Some((reporter, reported)) = accounts else {
        return Err(not_held(tx, id).await?);
    };
    lock_accounts(tx, owners, actor, [reporter, reported]).await?;
    sqlx::query("SELECT 1 FROM reports WHERE id = $1 FOR NO KEY UPDATE")
        .bind(id)
        .execute(&mut **tx)
        .await?;
    // A rollback may have left the two statuses different: an older server
    // can decide the emptied row (ADR 054).
    let held: Option<Held> = sqlx::query_as(
        "SELECT h.reporter_id, h.reported_id, COALESCE(r.status, h.status) AS status,
                floor(extract(epoch FROM h.created_at))::bigint AS at,
                r.id IS NOT NULL AS in_reports, h.key_id, h.nonce, h.sealed
         FROM held_reports h LEFT JOIN reports r ON r.id = h.report_id
         WHERE h.report_id = $1
         FOR UPDATE OF h",
    )
    .bind(id)
    .fetch_optional(&mut **tx)
    .await?;
    match held {
        Some(held) => Ok(held),
        // Released while this waited.
        None => Err(not_held(tx, id).await?),
    }
}

/// Locks report `id` for an owner to act on it, held or not, until the
/// transaction ends: the accounts, its row in `reports` and the sealed one.
///
/// A hold, a release and a deletion of either account take the same locks, so
/// what this finds stays as it is, and one path serves both kinds of report.
/// It reads nothing sealed, so it needs no key.
pub(super) async fn lock_to_decide(
    tx: &mut PgTransaction<'_>,
    owners: &Owners,
    actor: Actor,
    id: i64,
) -> Result<ToDecide, ModError> {
    let accounts = match parties(tx, id).await? {
        Some((reporter, reported)) => [Some(reporter), reported],
        // Its reporter was deleted, or an older server purged it.
        None => {
            sqlx::query_as("SELECT reporter_id, reported_id FROM held_reports WHERE report_id = $1")
                .bind(id)
                .fetch_optional(&mut **tx)
                .await?
                .map(|(reporter, reported)| [reporter, reported])
                .ok_or(ModError::NotFound)?
        }
    };
    lock_accounts(tx, owners, actor, accounts).await?;
    let row: Option<(Option<i64>,)> =
        sqlx::query_as("SELECT reported_id FROM reports WHERE id = $1 FOR NO KEY UPDATE")
            .bind(id)
            .fetch_optional(&mut **tx)
            .await?;
    let sealed: Option<(Option<i64>,)> =
        sqlx::query_as("SELECT reported_id FROM held_reports WHERE report_id = $1 FOR UPDATE")
            .bind(id)
            .fetch_optional(&mut **tx)
            .await?;
    // Book ch. 19 (patterns): the arms are tried in order, so the second is
    // for a held report without its row.
    match (row, sealed) {
        (Some((target,)), _) => Ok(ToDecide {
            target,
            report: Some(id),
        }),
        (None, Some((target,))) => Ok(ToDecide {
            target,
            report: None,
        }),
        (None, None) => Err(ModError::NotFound),
    }
}

/// The refusal for a report that is not held: whether it exists at all.
async fn not_held(tx: &mut PgTransaction<'_>, id: i64) -> Result<ModError, sqlx::Error> {
    Ok(match parties(tx, id).await? {
        Some(_) => ModError::NotHeld,
        None => ModError::NotFound,
    })
}

/// Opens held report `id` for an owner. Every opening goes to the history,
/// and the content is only returned once that is stored: the caller commits
/// `tx` first.
pub(super) async fn open(
    tx: &mut PgTransaction<'_>,
    owners: &Owners,
    keys: &HoldKeys,
    actor: Actor,
    id: i64,
) -> Result<ReportDetail, ModError> {
    let held = lock_held(tx, owners, actor, id).await?;
    let reported = match held.reported_id {
        Some(account) => Some(player(tx, account).await?),
        None => None,
    };
    let reporter_dismissed = match held.reporter_id {
        Some(account) => dismissed_reports(tx, account).await?,
        None => 0,
    };
    let (target, report) = (held.reported_id, held.in_history(id));
    let reported_at = secs(held.at);
    // A status from a newer server is some decision: only `open` waits.
    let status = ReportStatus::from_id(&held.status).unwrap_or(ReportStatus::Acted);
    // Book ch. 4 (ownership): `open` takes `held` itself, so the sealed
    // bytes are decrypted where they are and not copied.
    let content = held.open(keys, id)?;
    let message = hiding::state(tx, content.message(), target).await?;
    record(tx, ModAction::Viewed, actor, target, report).await?;

    Ok(ReportDetail {
        id,
        category: content
            .category
            .and_then(|stored| ReportCategory::from_id(&stored)),
        reported_at,
        place: ReportPlace::from_key(&content.room),
        details: content.details,
        status,
        held: true,
        message,
        context: content
            .lines
            .into_iter()
            .map(|line| ContextLineView {
                sender: line.sender,
                text: line.text,
                at: secs(line.at),
                reported: line.reported,
            })
            .collect(),
        reported,
        held_name: content.reported_name,
        reporter_name: content.reporter_name,
        reporter_dismissed,
    })
}

/// Ends the hold of report `id`, all in `tx`: its content goes back to its
/// row and the usual periods apply again (`retention.rs`). The hold changed
/// none of their dates, so an old report goes with the next purge, unless it
/// was decided while held and that decision is recent. If the
/// row is gone, so is the report: its reporter was deleted, or an older
/// server purged it. That reads nothing, so it needs no key.
pub(super) async fn release(
    tx: &mut PgTransaction<'_>,
    owners: &Owners,
    keys: &HoldKeys,
    actor: Actor,
    id: i64,
) -> Result<(), ModError> {
    let held = lock_held(tx, owners, actor, id).await?;
    let (target, report) = (held.reported_id, held.in_history(id));
    if held.in_reports {
        restore(tx, id, held.open(keys, id)?).await?;
    }
    sqlx::query("DELETE FROM held_reports WHERE report_id = $1")
        .bind(id)
        .execute(&mut **tx)
        .await?;
    record(tx, ModAction::Released, actor, target, report).await?;
    Ok(())
}

/// Puts `content` back in the row of report `id` and in its lines.
async fn restore(tx: &mut PgTransaction<'_>, id: i64, content: Content) -> Result<(), sqlx::Error> {
    sqlx::query(
        "UPDATE reports SET held_at = NULL, room = $2, category = $3, details = $4 WHERE id = $1",
    )
    .bind(id)
    .bind(&content.room)
    .bind(&content.category)
    .bind(&content.details)
    .execute(&mut **tx)
    .await?;
    for line in &content.lines {
        sqlx::query(
            "UPDATE report_messages SET text = $3 WHERE report_id = $1 AND message_id = $2",
        )
        .bind(id)
        .bind(line.message_id)
        .bind(&line.text)
        .execute(&mut **tx)
        .await?;
    }
    Ok(())
}

async fn record(
    tx: &mut PgTransaction<'_>,
    kind: ModAction,
    actor: Actor,
    target: Option<i64>,
    report: Option<i64>,
) -> Result<(), sqlx::Error> {
    let action = Action {
        kind,
        actor: actor.account,
        target,
        report,
        sanction: None,
    };
    history::record(tx, action).await
}

/// A page of the held reports, the oldest first, after report `after` if
/// given. Nothing is opened: it has no content and no name.
///
/// `release_deletes` asks what the purge asks, of the row it would find after
/// a release: none, or one past its period, and the report is lost.
pub(super) async fn list(
    db: impl PgExecutor<'_>,
    after: Option<i64>,
) -> Result<Vec<HeldSummary>, sqlx::Error> {
    // Only constants are put into the text; the values are bound.
    let sql = format!(
        "SELECT h.report_id, floor(extract(epoch FROM h.created_at))::bigint,
                floor(extract(epoch FROM h.held_at))::bigint, COALESCE(r.status, h.status),
                NOT EXISTS (SELECT 1 FROM reports
                            WHERE reports.id = h.report_id AND NOT {})
         FROM held_reports h LEFT JOIN reports r ON r.id = h.report_id
         WHERE $1::bigint IS NULL OR h.report_id > $1
         ORDER BY h.report_id LIMIT $2",
        report_past_sql()
    );
    let rows: Vec<(i64, i64, i64, String, bool)> = sqlx::query_as(AssertSqlSafe(sql))
        .bind(after)
        .bind(PAGE)
        .fetch_all(db)
        .await?;
    Ok(rows
        .into_iter()
        .map(
            |(id, reported_at, held_at, status, release_deletes)| HeldSummary {
                id,
                reported_at: secs(reported_at),
                held_at: secs(held_at),
                status: ReportStatus::from_id(&status).unwrap_or(ReportStatus::Acted),
                release_deletes,
            },
        )
        .collect())
}
