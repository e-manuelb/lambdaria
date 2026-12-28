//! Reports as the panel reads and decides them: the queue, one report with
//! its context, and the decision.
//!
//! **Who sees what** is part of every query here ([`VISIBLE_SQL`]): to a
//! moderator, a report about themself or about an owner does not exist, and
//! neither does a held one (`holding.rs`).
//!
//! **Lock order**, everywhere in the panel: accounts first, the smaller id
//! before the larger ([`lock_accounts`]), then the report, then the sanction.
//! Deleting an account does the same (`privacy::delete`), so a request that
//! took the report first could wait for the deletion while the deletion
//! waits for it. A reported message (`hiding.rs`) comes after its report. The
//! entries of the history come last, by id. The purge of old reports
//! (`retention.rs`) takes no account, but follows the rest.

use lambdaria_shared::moderation::{
    ContextLineView, Decision, ModAction, ModMessage, REPORTS_PAGE, ReportCategory, ReportDetail,
    ReportPlace, ReportStatus, ReportSummary, ReportedPlayer, Role, SanctionKind, SanctionView,
    may_sanction,
};
use sqlx::postgres::{PgExecutor, PgTransaction};
use sqlx::{AssertSqlSafe, Connection};

use super::history::{self, Action, sanction_view, secs};
use super::routes::{Actor, ModError};
use super::sanctions::{self, NewSanction, Standing};
use super::seal::HoldKeys;
use super::{hiding, holding, role_of};
use crate::auth::AuthError;
use crate::config::Owners;
use crate::guest;
use crate::retention::DISMISSED_REPORT;

/// The SQL condition for "the actor may see this row of `reports`". Its
/// query binds `$1` whether the actor is an owner, `$2` the actor's id and
/// `$3` the owners' GitHub ids.
///
/// It is in the SQL, and not a filter over the rows, so that a hidden report
/// does not leave a page one short, which would give it away.
const VISIBLE_SQL: &str = "($1 OR (reports.held_at IS NULL AND (reports.reported_id IS NULL
         OR (reports.reported_id <> $2
             AND NOT EXISTS (SELECT 1 FROM auth_identities
                             WHERE account_id = reports.reported_id
                               AND provider = 'github'
                               AND provider_user_id = ANY($3))))))";

/// The place in the queue a page starts after: the last report the reader
/// has. The queue has two groups, so an id alone would not say which of them
/// it is in. The reader does say, and nothing is looked up: the report may
/// be gone by now, and the place still holds.
// Book ch. 5 (structs): the two values only mean something together, so they
// travel as one.
#[derive(Debug, Clone, Copy)]
pub(super) struct Cursor {
    pub id: i64,
    /// Whether that report is a child-safety one.
    pub child_safety: bool,
}

/// The category stored as `id`. A report without one, and one of a newer
/// server that this one does not know, both have none to show.
pub(super) fn category(id: Option<String>) -> Option<ReportCategory> {
    // Book ch. 6 (Option): `and_then` runs only on `Some`, and what it
    // returns, itself an `Option`, is the result.
    id.and_then(|id| ReportCategory::from_id(&id))
}

/// A page of the reports with this status, the ones after `after` if given:
/// child safety first, then the rest, each group oldest first. No text and
/// no name. Held reports have a list of their own ([`holding::list`]).
pub(super) async fn queue(
    db: impl PgExecutor<'_>,
    owners: &Owners,
    actor: Actor,
    status: ReportStatus,
    after: Option<Cursor>,
) -> Result<Vec<ReportSummary>, sqlx::Error> {
    // `category IS DISTINCT FROM $7` is false for child safety and true for
    // anything else, no category included, and false sorts before true. The
    // cursor compares the same pair the rows are ordered by.
    // Only constants are put into the text; the values are bound.
    let sql = format!(
        "SELECT id, category, room, floor(extract(epoch FROM created_at))::bigint
         FROM reports
         WHERE status = $4 AND held_at IS NULL
           AND ($5::bigint IS NULL OR (category IS DISTINCT FROM $7, id) > (NOT $6, $5))
           AND {VISIBLE_SQL}
         ORDER BY category IS DISTINCT FROM $7, id LIMIT $8"
    );
    let rows: Vec<(i64, Option<String>, String, i64)> = sqlx::query_as(AssertSqlSafe(sql))
        .bind(actor.role == Role::Owner)
        .bind(actor.account)
        .bind(owners.provider_user_ids())
        .bind(status.id())
        .bind(after.map(|after| after.id))
        .bind(after.is_some_and(|after| after.child_safety))
        .bind(ReportCategory::ChildSafety.id())
        .bind(REPORTS_PAGE as i64)
        .fetch_all(db)
        .await?;
    // Book ch. 13 (iterators): each row becomes a summary, lazily, and
    // `collect` gathers them into the vector.
    Ok(rows
        .into_iter()
        .map(|(id, stored, room, at)| ReportSummary {
            id,
            category: category(stored),
            reported_at: secs(at),
            place: ReportPlace::from_key(&room),
        })
        .collect())
}

/// Whom report `id` is about, if the actor may see it. The outer `None`: no
/// such report, as far as the actor can tell. The inner one: the reported
/// account was deleted.
async fn reported(
    db: impl PgExecutor<'_>,
    owners: &Owners,
    actor: Actor,
    id: i64,
    lock: &'static str,
) -> Result<Option<Option<i64>>, sqlx::Error> {
    let sql = format!("SELECT reported_id FROM reports WHERE id = $4 AND {VISIBLE_SQL} {lock}");
    let row: Option<(Option<i64>,)> = sqlx::query_as(AssertSqlSafe(sql))
        .bind(actor.role == Role::Owner)
        .bind(actor.account)
        .bind(owners.provider_user_ids())
        .bind(id)
        .fetch_optional(db)
        .await?;
    Ok(row.map(|(reported,)| reported))
}

/// Locks the accounts of the actor and of the reported player
/// ([`lock_accounts`], with its refusals), and then report `id`, until the
/// transaction ends, and returns the reported account (`None`: deleted).
/// [`ModError::NotFound`] if the actor may not see the report.
///
/// From here on the history can name all three: none can be deleted.
async fn lock(
    tx: &mut PgTransaction<'_>,
    owners: &Owners,
    actor: Actor,
    id: i64,
) -> Result<Option<i64>, ModError> {
    // Which account to lock is in the report, so it is read once without a
    // lock, and again with one.
    let first = reported(&mut **tx, owners, actor, id, "")
        .await?
        .ok_or(ModError::NotFound)?;
    lock_accounts(tx, owners, actor, [first]).await?;
    // Book ch. 17 (async): any of these may wait for another transaction.
    // Under READ COMMITTED each statement sees what was committed before it
    // began, so this one sees what that transaction did.
    reported(&mut **tx, owners, actor, id, "FOR NO KEY UPDATE")
        .await?
        .ok_or(ModError::NotFound)
}

/// Locks the accounts of the actor and of `others`, those that still exist,
/// until the transaction ends, and then checks the actor again: the guard
/// looked before the locks, and a ban or a removal may have come since. The
/// refusals are the guard's own.
///
/// Whatever gives or takes a role takes this lock first: a ban, an
/// appointment and a removal (`moderators.rs`). From here on they wait for
/// this transaction.
pub(super) async fn lock_accounts(
    tx: &mut PgTransaction<'_>,
    owners: &Owners,
    actor: Actor,
    others: impl IntoIterator<Item = Option<i64>>,
) -> Result<(), ModError> {
    // The lock of `sanctions::apply`. PostgreSQL locks the rows in the order
    // of the `ORDER BY`, and with one order for everyone, two moderators
    // whose requests name each other cannot wait in a circle.
    // Book ch. 13 (iterators): `flatten` drops the `None`s, the accounts
    // that were deleted, and keeps what is in each `Some`.
    let mut ids: Vec<i64> = others.into_iter().flatten().collect();
    ids.push(actor.account);
    let locked: Vec<i64> = sqlx::query_scalar(
        "SELECT id FROM accounts WHERE id = ANY($1) ORDER BY id FOR NO KEY UPDATE",
    )
    .bind(&ids)
    .fetch_all(&mut **tx)
    .await?;
    // An actor who has just deleted their account is signed out.
    if !locked.contains(&actor.account) {
        return Err(ModError::Auth(AuthError::NotSignedIn));
    }
    // The ban first, as in the guard: a banned moderator has no role either.
    if sanctions::standing(&mut **tx, actor.account).await? == Standing::Banned {
        return Err(ModError::Auth(AuthError::Banned));
    }
    // What follows relies on the role the request came in with.
    if role_of(&mut **tx, owners, actor.account).await? != Some(actor.role) {
        return Err(ModError::NoRole);
    }
    Ok(())
}

/// The report's own columns, and its reporter.
#[derive(sqlx::FromRow)]
struct ReportRow {
    category: Option<String>,
    room: String,
    message_id: Option<i64>,
    details: Option<String>,
    status: String,
    held: bool,
    at: i64,
    reporter_id: i64,
    reporter_name: String,
}

/// Report `id` with its context, for a moderator to decide it. The first
/// time an actor opens it, that goes to the history, and the report is only
/// returned once that is stored: the caller commits `outer` first. A held one
/// opens for an owner, with `keys`.
pub(super) async fn detail(
    outer: &mut PgTransaction<'_>,
    owners: &Owners,
    keys: &HoldKeys,
    actor: Actor,
    id: i64,
) -> Result<ReportDetail, ModError> {
    // Not a word to a moderator: to them it is not found, below.
    if actor.role == Role::Owner && holding::is_held(&mut **outer, id).await? {
        return holding::open(outer, owners, keys, actor, id).await;
    }
    // A transaction in a transaction is a savepoint: rolling it back, below,
    // also lets its locks go.
    let mut tx = outer.begin().await?;
    // The locks also make the reads below agree: the player, the sanctions
    // and the report cannot change between them.
    let target = lock(&mut tx, owners, actor, id).await?;

    let report: ReportRow = sqlx::query_as(
        "SELECT r.category, r.room, r.message_id, r.details, r.status,
                r.held_at IS NOT NULL AS held,
                floor(extract(epoch FROM r.created_at))::bigint AS at,
                r.reporter_id, COALESCE(a.display_name, '') AS reporter_name
         FROM reports r JOIN accounts a ON a.id = r.reporter_id
         WHERE r.id = $1",
    )
    .bind(id)
    .fetch_one(&mut *tx)
    .await?;
    if report.held {
        // Held since it was looked at above. Its locks are other ones, so
        // this transaction ends first.
        tx.rollback().await?;
        return holding::open(outer, owners, keys, actor, id).await;
    }
    let reporter_dismissed = dismissed_reports(&mut tx, report.reporter_id).await?;
    let context = context(&mut tx, id).await?;
    let message = hiding::ReportedMessage::new(&report.room, report.message_id);
    let message = hiding::state(&mut tx, message, target).await?;
    let reported = match target {
        Some(target) => Some(player(&mut tx, target).await?),
        None => None,
    };

    // Two requests of one actor cannot both find it missing: the second is
    // still waiting for the report's lock.
    let (seen,): (bool,) = sqlx::query_as(
        "SELECT EXISTS (SELECT 1 FROM mod_actions
                        WHERE actor_id = $1 AND report_id = $2 AND kind = $3)",
    )
    .bind(actor.account)
    .bind(id)
    .bind(ModAction::Viewed.id())
    .fetch_one(&mut *tx)
    .await?;
    if !seen {
        let viewed = Action {
            kind: ModAction::Viewed,
            actor: actor.account,
            target,
            report: Some(id),
            sanction: None,
        };
        history::record(&mut tx, viewed).await?;
    }
    tx.commit().await?;

    Ok(ReportDetail {
        id,
        category: category(report.category),
        reported_at: secs(report.at),
        place: ReportPlace::from_key(&report.room),
        details: report.details,
        // A status from a newer server is some decision: only `open` waits.
        status: ReportStatus::from_id(&report.status).unwrap_or(ReportStatus::Acted),
        held: false,
        message,
        context,
        reported,
        held_name: None,
        reporter_name: report.reporter_name,
        reporter_dismissed,
    })
}

/// How many of the reports `reporter` made were dismissed lately: in the
/// time a dismissed report is kept.
pub(super) async fn dismissed_reports(
    tx: &mut PgTransaction<'_>,
    reporter: i64,
) -> Result<u32, sqlx::Error> {
    let dismissed: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM reports
         WHERE reporter_id = $1 AND status = 'dismissed'
           AND decided_at > now() - make_interval(secs => $2)",
    )
    .bind(reporter)
    .bind(DISMISSED_REPORT.as_secs_f64())
    .fetch_one(&mut **tx)
    .await?;
    Ok(u32::try_from(dismissed).unwrap_or(u32::MAX))
}

/// The copied chat messages of report `id`, oldest first. A sender whose
/// account is gone, or has no name, is an empty one.
async fn context(tx: &mut PgTransaction<'_>, id: i64) -> Result<Vec<ContextLineView>, sqlx::Error> {
    // One query for the lines and the names: a sender deleted meanwhile is
    // in both or in neither.
    let rows: Vec<(String, String, i64, bool)> = sqlx::query_as(
        "SELECT COALESCE(a.display_name, ''), m.text,
                floor(extract(epoch FROM m.sent_at))::bigint,
                m.message_id IS NOT DISTINCT FROM r.message_id
         FROM report_messages m
         JOIN reports r ON r.id = m.report_id
         LEFT JOIN accounts a ON a.id = m.account_id
         WHERE m.report_id = $1
         ORDER BY m.message_id",
    )
    .bind(id)
    .fetch_all(&mut **tx)
    .await?;
    Ok(rows
        .into_iter()
        .map(|(sender, text, at, reported)| ContextLineView {
            sender,
            text,
            at: secs(at),
            reported,
        })
        .collect())
}

/// The reported player: name, account age, and every sanction, newest first.
pub(super) async fn player(
    tx: &mut PgTransaction<'_>,
    account: i64,
) -> Result<ReportedPlayer, sqlx::Error> {
    let (name, days): (String, i32) = sqlx::query_as(
        "SELECT COALESCE(display_name, ''),
                floor(extract(epoch FROM now() - created_at) / 86400)::int
         FROM accounts WHERE id = $1",
    )
    .bind(account)
    .fetch_one(&mut **tx)
    .await?;
    let rows: Vec<(i64, String, String, i64, i64, Option<i64>)> = sqlx::query_as(
        "SELECT id, kind, rule, floor(extract(epoch FROM starts_at))::bigint,
                ceil(extract(epoch FROM ends_at))::bigint,
                floor(extract(epoch FROM lifted_at))::bigint
         FROM sanctions WHERE account_id = $1
         ORDER BY id DESC",
    )
    .bind(account)
    .fetch_all(&mut **tx)
    .await?;
    let sanctions: Vec<SanctionView> = rows
        .into_iter()
        .filter_map(|(id, kind, rule, starts_at, ends_at, lifted_at)| {
            sanction_view(id, &kind, &rule, starts_at, ends_at, lifted_at)
        })
        .collect();
    Ok(ReportedPlayer {
        name,
        account_days: u32::try_from(days).unwrap_or(0),
        sanctions,
    })
}

/// A report locked for its decision, or to hide its message.
// Book ch. 5 (structs): two ids of the same type, so each gets a name.
pub(super) struct ToDecide {
    /// The reported account (`None`: deleted).
    pub target: Option<i64>,
    /// The report, for the sanction and the history to name it. `None` for a
    /// held one whose row in `reports` is gone: they could not point at it.
    pub report: Option<i64>,
}

/// Locks report `id` for whatever `actor` is about to do with it, with the
/// accounts it names, until the transaction ends. An owner's may be held.
/// [`ModError::NotFound`] if the actor may not see the report.
pub(super) async fn lock_to_act(
    tx: &mut PgTransaction<'_>,
    owners: &Owners,
    actor: Actor,
    id: i64,
) -> Result<ToDecide, ModError> {
    match actor.role {
        Role::Owner => holding::lock_to_decide(tx, owners, actor, id).await,
        Role::Moderator => Ok(ToDecide {
            target: lock(tx, owners, actor, id).await?,
            report: Some(id),
        }),
    }
}

/// Closes report `id` with `status`, if it is still open, and returns whether
/// it was. The caller has locked it.
async fn close(
    tx: &mut PgTransaction<'_>,
    id: i64,
    in_reports: bool,
    status: ReportStatus,
) -> Result<bool, sqlx::Error> {
    if in_reports {
        // The condition is what makes the second decision fail: it waited
        // for the first one to commit, and finds the report no longer open.
        let closed = sqlx::query(
            "UPDATE reports SET status = $2, decided_at = clock_timestamp()
             WHERE id = $1 AND status = 'open'",
        )
        .bind(id)
        .bind(status.id())
        .execute(&mut **tx)
        .await?;
        if closed.rows_affected() == 0 {
            return Ok(false);
        }
    }
    // The copy of a held report's status, which outlives the row above
    // (ADR 054). With that row gone it is the only one, and says itself
    // whether the report was open. For any other report it changes nothing.
    let copied = sqlx::query(
        "UPDATE held_reports SET status = $2
         WHERE report_id = $1 AND ($3 OR status = 'open')",
    )
    .bind(id)
    .bind(status.id())
    .bind(in_reports)
    .execute(&mut **tx)
    .await?;
    Ok(in_reports || copied.rows_affected() == 1)
}

/// Decides report `id`, all in `tx`, and returns the account whose sanctions
/// or name changed, if any. An owner decides a held one too: it stays held, and
/// nothing is opened. Nothing is stored until the caller commits: dropping
/// `tx` after an error leaves the report open.
pub(super) async fn decide(
    tx: &mut PgTransaction<'_>,
    owners: &Owners,
    actor: Actor,
    id: i64,
    decision: Decision,
) -> Result<Option<i64>, ModError> {
    // Book ch. 6 (match): a new kind of decision does not compile until it
    // has a status here.
    let status = match &decision {
        Decision::Dismiss => ReportStatus::Dismissed,
        Decision::ResetName { .. } => ReportStatus::Acted,
        Decision::Sanction { kind, length, .. } => {
            if !may_sanction(actor.role, *kind, *length) {
                return Err(ModError::LengthNotAllowed);
            }
            ReportStatus::Acted
        }
    };

    let ToDecide { target, report } = lock_to_act(tx, owners, actor, id).await?;
    if !close(tx, id, report.is_some(), status).await? {
        return Err(ModError::AlreadyDecided);
    }

    // Read after the lock, so it is the target's role as of this decision.
    let target_role = match target {
        Some(target) => role_of(&mut **tx, owners, target).await?,
        None => None,
    };
    // Not even a dismissal: the report waits for the owner (ADR 046).
    if actor.role == Role::Moderator && target_role == Some(Role::Moderator) {
        return Err(ModError::TargetIsModerator);
    }

    match decision {
        Decision::Dismiss => {
            let dismissed = Action {
                kind: ModAction::Dismissed,
                actor: actor.account,
                target,
                report,
                sanction: None,
            };
            history::record(tx, dismissed).await?;
            Ok(None)
        }
        Decision::Sanction {
            kind,
            length,
            rule,
            message,
        } => {
            let target = may_act_on(actor, target, target_role)?;
            let new = NewSanction {
                target,
                report,
                kind,
                rule,
                message,
                length,
                actor: actor.account,
                actor_role: actor.role,
            };
            let sanction = sanctions::apply(tx, &new).await?;
            if kind == SanctionKind::Ban {
                remove_moderator(tx, &new, sanction).await?;
            }
            Ok(Some(target))
        }
        Decision::ResetName { message } => {
            let target = may_act_on(actor, target, target_role)?;
            reset_name(tx, target, &message).await?;
            let reset = Action {
                kind: ModAction::NameReset,
                actor: actor.account,
                target: Some(target),
                report,
                sanction: None,
            };
            history::record(tx, reset).await?;
            Ok(Some(target))
        }
    }
}

/// The reported account, when `actor` may sanction it, reset its name or hide
/// its message: it still exists, and is neither their own nor an owner's. That
/// a moderator does not act on another one is checked by each caller.
pub(super) fn may_act_on(
    actor: Actor,
    target: Option<i64>,
    target_role: Option<Role>,
) -> Result<i64, ModError> {
    // Book ch. 9 (`?` on Result): `ok_or` turns the missing account into the
    // refusal, and `?` returns it.
    let target = target.ok_or(ModError::AccountGone)?;
    if target == actor.account {
        return Err(ModError::OwnAccount);
    }
    if target_role == Some(Role::Owner) {
        return Err(ModError::TargetIsOwner);
    }
    Ok(target)
}

/// Replaces the name of `target` by a neutral one, with the message the player
/// reads until they save another (`auth::name`). The caller holds the lock of
/// the account.
///
/// The old name is overwritten, and not even the history has it. Only a
/// report held before keeps it, sealed (ADR 054). Names may repeat, as those
/// of guests do. If they had to be unique, this would need another try for a
/// taken one: `guest::name` has 1,260 of them.
///
/// `profile_done_at` stays, so the wait of a new account does not start again.
async fn reset_name(
    tx: &mut PgTransaction<'_>,
    target: i64,
    message: &ModMessage,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "UPDATE accounts SET
             display_name = $2, name_reset_at = clock_timestamp(), name_reset_message = $3
         WHERE id = $1",
    )
    .bind(target)
    .bind(guest::name())
    .bind(message.as_str())
    .execute(&mut **tx)
    .await?;
    Ok(())
}

/// A banned moderator is no longer one (ADR 046), and does not become one
/// again when the ban ends. That gets its own row in the history: the
/// `sanctioned` one does not say that a role was lost, and only the owner
/// can give it back.
async fn remove_moderator(
    tx: &mut PgTransaction<'_>,
    ban: &NewSanction,
    sanction: i64,
) -> Result<(), sqlx::Error> {
    let removed = sqlx::query("DELETE FROM moderators WHERE account_id = $1")
        .bind(ban.target)
        .execute(&mut **tx)
        .await?;
    if removed.rows_affected() == 1 {
        let action = Action {
            kind: ModAction::ModeratorRemoved,
            actor: ban.actor,
            target: Some(ban.target),
            report: ban.report,
            sanction: Some(sanction),
        };
        history::record(tx, action).await?;
    }
    Ok(())
}
