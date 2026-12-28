//! Mute, block and report (ADR 027): who a player does not hear, stored
//! per account, the watchers that tell every live connection of an
//! account when that changes, and reports stored with a copy of their
//! context.
//!
//! The room filters on delivery (`room::Member::hides`); this module only
//! knows who is hidden. Like the chat store, it is called by connections,
//! never by a room (ADR 010).

use std::collections::{HashMap, HashSet};
use std::fmt;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use lambdaria_shared::moderation::{ReportCategory, ReportPlace};
use lambdaria_shared::protocol::{MessageId, PlayerId};
use lambdaria_shared::report::ReportDetails;
use sqlx::{PgExecutor, PgPool, PgTransaction};
use tokio::sync::{Semaphore, mpsc};

use crate::retention::DIRECT_MESSAGE;
use crate::{db, friends};

/// Who a room member is, for muting and blocking: an account, the same on
/// every device, or a guest, known only by this connection's player id.
// Book ch. 6 (enums): a guest has no account id, so the two cases are two
// variants rather than an `Option<i64>` next to a `PlayerId`. Deriving
// `Hash` and `Eq` lets it go in a `HashSet` (ch. 8).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum Who {
    Account(i64),
    Guest(PlayerId),
}

impl Who {
    /// The account id, for an account.
    pub(crate) fn account(self) -> Option<i64> {
        match self {
            Who::Account(id) => Some(id),
            Who::Guest(_) => None,
        }
    }
}

/// A database error while reading or changing mutes and blocks. Callers
/// log it (without ids) and leave the hidden list as it was.
#[derive(Debug)]
pub(crate) struct SafetyError(sqlx::Error);

// Book ch. 9 (`?` and `From`): with this, `?` turns a `sqlx::Error` into a
// `SafetyError` on its way out of the functions below.
impl From<sqlx::Error> for SafetyError {
    fn from(error: sqlx::Error) -> Self {
        SafetyError(error)
    }
}

// The message leaves the database's own text out: a constraint error
// can quote a row's values, and logs never carry account ids (ADR 010).
// The cause is still there, through `source`.
impl fmt::Display for SafetyError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "a mute or block query failed")
    }
}

impl std::error::Error for SafetyError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        Some(&self.0)
    }
}

/// The accounts `account` does not hear: those it muted, those it
/// blocked, and those that blocked it.
pub(crate) async fn hidden_for(
    db: impl PgExecutor<'_>,
    account: i64,
) -> Result<HashSet<Who>, SafetyError> {
    let rows: Vec<(i64,)> = sqlx::query_as(
        "SELECT muted_id FROM mutes WHERE muter_id = $1
         UNION SELECT blocked_id FROM blocks WHERE blocker_id = $1
         UNION SELECT blocker_id FROM blocks WHERE blocked_id = $1",
    )
    .bind(account)
    .fetch_all(db)
    .await?;
    // Book ch. 13 (iterators): `map` then `collect` builds the set straight
    // from the rows.
    Ok(rows.into_iter().map(|(id,)| Who::Account(id)).collect())
}

// The friend lists read who is hidden too (ADR 065), so `?` there turns this
// error into theirs (Book ch. 9).
impl From<SafetyError> for friends::FriendError {
    fn from(error: SafetyError) -> Self {
        error.0.into()
    }
}

/// What one account does to another.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Change {
    Mute,
    Unmute,
    Block,
    Unblock,
}

/// Stores `change` from account `by` about account `of`. Doing it twice
/// is the same as once. It has the time limit of [`db::limited`], as the
/// connection's loop waits for it.
pub(crate) async fn apply(
    pool: &PgPool,
    change: Change,
    by: i64,
    of: i64,
) -> Result<(), SafetyError> {
    // Book ch. 6 (match): one fixed query per change; the compiler makes
    // sure a new kind of change gets one.
    let sql = match change {
        Change::Mute => {
            "INSERT INTO mutes (muter_id, muted_id) VALUES ($1, $2) ON CONFLICT DO NOTHING"
        }
        Change::Unmute => "DELETE FROM mutes WHERE muter_id = $1 AND muted_id = $2",
        Change::Block => {
            "INSERT INTO blocks (blocker_id, blocked_id) VALUES ($1, $2) ON CONFLICT DO NOTHING"
        }
        Change::Unblock => "DELETE FROM blocks WHERE blocker_id = $1 AND blocked_id = $2",
    };
    db::limited(pool, async |tx| {
        // A block also ends the friendship and deletes the requests (ADR
        // 055), in this same transaction. The lock first, so a request or an
        // accept running now is over before, or sees the block.
        if change == Change::Block {
            friends::lock_pair(tx, by, of).await?;
        }
        sqlx::query(sql)
            .bind(by)
            .bind(of)
            .execute(&mut **tx)
            .await?;
        if change == Change::Block {
            friends::sever(tx, by, of).await?;
        }
        Ok(())
    })
    .await
}

/// Whether either of the two accounts blocked the other.
pub(crate) async fn blocked_between(
    db: impl PgExecutor<'_>,
    a: i64,
    b: i64,
) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM blocks
                        WHERE (blocker_id = $1 AND blocked_id = $2)
                           OR (blocker_id = $2 AND blocked_id = $1))",
    )
    .bind(a)
    .bind(b)
    .fetch_one(db)
    .await
}

/// [`apply`], then tells every live connection it concerns to read its list
/// again: those of `by`, and for a block, which hides both ways, those of
/// `of`. `true` when the change was stored.
///
/// After an error only `by` is told, to be shown what the list says. `of` is
/// not: most likely nothing changed for them, and a list that cannot be read
/// ends the connection. When the change may be stored all the same, a task
/// looks for it some time longer ([`look_later`]), and nobody waits for
/// that.
pub(crate) async fn apply_and_tell(
    pool: &PgPool,
    watchers: &Arc<Watchers>,
    change: Change,
    by: i64,
    of: i64,
) -> bool {
    let Err(error) = apply(pool, change, by, of).await else {
        watchers.tell(change, by, of);
        return true;
    };
    tracing::error!("{error}");
    watchers.changed(by);
    watchers.friends_changed(by);
    if db::maybe_stored(&error.0) {
        look_later(pool, watchers, change, by, of);
    }
    false
}

/// How many changes may be looked for at once ([`look_later`]), on the whole
/// server.
const MOST_LOOKING: usize = 32;
/// The pause before the first look. Each one after it is twice as long.
const FIRST_PAUSE: Duration = Duration::from_secs(3);
/// After so many looks that found nothing, over a minute and a half, the
/// change is taken as not stored.
const FRUITLESS_LOOKS: u32 = 5;
/// The most looks, with those the database did not answer: about 13 minutes.
const LOOKS: u32 = 8;

/// Looks beside the connection for a change that ended in an error, and tells
/// everyone once it is stored. A change stored even later than that shows at
/// the next change or the next visit.
fn look_later(pool: &PgPool, watchers: &Arc<Watchers>, change: Change, by: i64, of: i64) {
    let Ok(turn) = Arc::clone(&watchers.looking).try_acquire_owned() else {
        return gave_up();
    };
    // Book ch. 16 (Arc): the task may outlive this connection, so it gets a
    // handle of its own on the shared watchers.
    let (pool, watchers) = (pool.clone(), Arc::clone(watchers));
    tokio::spawn(async move {
        // Book ch. 15 (Drop): given back when the task ends.
        let _turn = turn;
        if turns_up(|| holds(&pool, change, by, of)).await {
            watchers.tell(change, by, of);
        } else {
            gave_up();
        }
    });
}

fn gave_up() {
    tracing::warn!("gave up on a mute or block that may be stored, not everyone was told");
}

/// Whether one of the looks finds the change. A look that fails says nothing
/// either way, so it does not count as one that found nothing.
// Book ch. 13 (closures): `look` starts a new read each time it is called, and
// gives its future back. An `async` closure would be shorter, but the compiler
// cannot see yet that `tokio::spawn` may move such a one between threads.
async fn turns_up<F>(look: impl Fn() -> F) -> bool
where
    F: Future<Output = Result<bool, SafetyError>>,
{
    let mut fruitless = 0;
    let mut pause = FIRST_PAUSE;
    for _ in 0..LOOKS {
        tokio::time::sleep(pause).await;
        pause *= 2;
        match look().await {
            Ok(true) => return true,
            Ok(false) => fruitless += 1,
            Err(_) => {}
        }
        if fruitless == FRUITLESS_LOOKS {
            break;
        }
    }
    false
}

/// Whether the database says what `change` asked for.
async fn holds(pool: &PgPool, change: Change, by: i64, of: i64) -> Result<bool, SafetyError> {
    // Book ch. 19 (or-patterns): each table with the row it should have, or
    // should not have any more.
    let (sql, wanted) = match change {
        Change::Mute | Change::Unmute => (
            "SELECT EXISTS (SELECT 1 FROM mutes WHERE muter_id = $1 AND muted_id = $2)",
            change == Change::Mute,
        ),
        Change::Block | Change::Unblock => (
            "SELECT EXISTS (SELECT 1 FROM blocks WHERE blocker_id = $1 AND blocked_id = $2)",
            change == Change::Block,
        ),
    };
    let there: bool = db::limited(pool, async |tx| {
        sqlx::query_scalar(sql)
            .bind(by)
            .bind(of)
            .fetch_one(&mut **tx)
            .await
    })
    .await?;
    Ok(there == wanted)
}

/// Whether a row of the account's own list is a mute or a block.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "lowercase")]
pub(crate) enum Kind {
    Mute,
    Block,
}

/// One person the account muted or blocked, as `GET /me/blocks` shows it:
/// a name and a handle, never an account or player id.
#[derive(Debug, serde::Serialize)]
pub(crate) struct OwnEntry {
    /// `None` only for an account that never finished its profile.
    pub name: Option<String>,
    pub kind: Kind,
    /// The row's random handle (migration 0008), the only way to name it.
    pub handle: String,
}

/// A row handle as the client sends it back: a UUID in its usual text
/// form, `8-4-4-4-12` hex digits.
///
/// Checked here, so a malformed handle is "not found" like any other,
/// instead of a PostgreSQL cast error. The handle is a UUID column made by
/// the database (`gen_random_uuid()`, migration 0008), so the server only
/// ever handles it as text and needs no UUID crate.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Handle(String);

impl Handle {
    /// The handle in `text`, or `None` if it is not a UUID.
    pub(crate) fn parse(text: &str) -> Option<Handle> {
        // Book ch. 13 (iterators): `zip` walks the expected group lengths
        // next to the groups found; `all` stops at the first mismatch.
        let groups: Vec<&str> = text.split('-').collect();
        let shaped = groups.len() == 5
            && groups
                .iter()
                .zip([8, 4, 4, 4, 12])
                .all(|(group, len)| group.len() == len)
            && groups
                .iter()
                .all(|group| group.bytes().all(|b| b.is_ascii_hexdigit()));
        // Book ch. 6 (Option): `then` builds the `Some` only when the
        // check passed.
        shaped.then(|| Handle(text.to_ascii_lowercase()))
    }

    /// The handle as text, for a query.
    pub(crate) fn as_str(&self) -> &str {
        &self.0
    }
}

/// The people `account` muted or blocked, newest first. Only rows the
/// account owns: who muted or blocked *it* stays out, as in the export.
pub(crate) async fn own_list(pool: &PgPool, account: i64) -> Result<Vec<OwnEntry>, SafetyError> {
    let rows: Vec<(Option<String>, bool, String)> = db::limited(pool, async |tx| {
        sqlx::query_as(
            "SELECT name, block, handle FROM (
             SELECT a.display_name AS name, false AS block, m.handle::text AS handle,
                    m.created_at
             FROM mutes m JOIN accounts a ON a.id = m.muted_id
             WHERE m.muter_id = $1
             UNION ALL
             SELECT a.display_name, true, b.handle::text, b.created_at
             FROM blocks b JOIN accounts a ON a.id = b.blocked_id
             WHERE b.blocker_id = $1
         ) AS own
         ORDER BY created_at DESC, block, handle",
        )
        .bind(account)
        .fetch_all(&mut **tx)
        .await
    })
    .await?;
    // Book ch. 8 (vectors): `into_iter` consumes the rows and `collect`
    // builds a new `Vec<OwnEntry>` in the same order.
    Ok(rows
        .into_iter()
        .map(|(name, block, handle)| OwnEntry {
            name,
            kind: if block { Kind::Block } else { Kind::Mute },
            handle,
        })
        .collect())
}

/// What [`remove`] deleted: the kind of row and the other account, whose
/// connections must hear about a lifted block.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Removed {
    pub kind: Kind,
    pub other: i64,
}

/// Deletes `account`'s own mute or block named by `handle`. `None` when no
/// such row belongs to `account`: a handle of another account's row is
/// treated exactly like one that does not exist.
pub(crate) async fn remove(
    pool: &PgPool,
    account: i64,
    handle: &Handle,
) -> Result<Option<Removed>, SafetyError> {
    db::limited(pool, async |tx| {
        // Handles are unique per table, and a random UUID in one table is not
        // in the other, so at most one of these two deletes finds a row.
        let muted: Option<(i64,)> = sqlx::query_as(
            "DELETE FROM mutes WHERE handle = $1::uuid AND muter_id = $2 RETURNING muted_id",
        )
        .bind(&handle.0)
        .bind(account)
        .fetch_optional(&mut **tx)
        .await?;
        if let Some((other,)) = muted {
            return Ok(Some(Removed {
                kind: Kind::Mute,
                other,
            }));
        }
        let blocked: Option<(i64,)> = sqlx::query_as(
            "DELETE FROM blocks WHERE handle = $1::uuid AND blocker_id = $2 RETURNING blocked_id",
        )
        .bind(&handle.0)
        .bind(account)
        .fetch_optional(&mut **tx)
        .await?;
        Ok(blocked.map(|(other,)| Removed {
            kind: Kind::Block,
            other,
        }))
    })
    .await
}

/// How many reports an account may make in an hour (spec 9).
pub(crate) const REPORTS_PER_HOUR: i64 = 10;
/// How many messages before the reported one the context copy keeps.
const CONTEXT_BEFORE: i64 = 20;
/// How far back, in minutes, the context copy reaches.
const CONTEXT_MINUTES: i32 = 30;

/// A report as the connection hands it over, already checked: both are
/// accounts, the reported one is in the reporter's room, and the details
/// are clean.
// Book ch. 5 (structs): named fields keep the two account ids apart,
// which two `i64` arguments in a row would not.
#[derive(Debug)]
pub(crate) struct NewReport<'a> {
    pub reporter: i64,
    pub reported: i64,
    /// The reporter's room, as `chat::room_key` writes it.
    pub room: &'a str,
    pub msg: Option<MessageId>,
    /// `None` from a tab older than the categories.
    pub category: Option<ReportCategory>,
    pub details: Option<&'a ReportDetails>,
}

/// Why a report was not stored.
#[derive(Debug)]
pub(crate) enum ReportError {
    /// The message is not the reported player's, or not from this room.
    ForeignMessage,
    /// Already [`REPORTS_PER_HOUR`] reports in the last hour; the oldest
    /// of them leaves the hour in `retry_after_secs`.
    OverLimit { retry_after_secs: u32 },
    /// The database failed.
    Db(sqlx::Error),
}

// Book ch. 9 (`?` and `From`): `?` turns a `sqlx::Error` into a
// `ReportError::Db` on its way out of `report`.
impl From<sqlx::Error> for ReportError {
    fn from(error: sqlx::Error) -> Self {
        ReportError::Db(error)
    }
}

// Fixed texts only: a database error can quote a row's values, here the
// details, and logs never carry text or ids (ADR 027).
impl fmt::Display for ReportError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ReportError::ForeignMessage => write!(f, "the reported message is not theirs"),
            ReportError::OverLimit { .. } => write!(f, "too many reports in an hour"),
            ReportError::Db(_) => write!(f, "a report query failed"),
        }
    }
}

impl std::error::Error for ReportError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            ReportError::Db(error) => Some(error),
            _ => None,
        }
    }
}

/// Which of `rooms` holds the newest line `reported` wrote in the time a
/// context copy reaches back, or `None` if there is no such line.
pub(crate) async fn latest_place(
    pool: &PgPool,
    reported: i64,
    rooms: &[String],
) -> Result<Option<String>, ReportError> {
    db::limited(pool, async |tx| {
        let found: Option<(String,)> = sqlx::query_as(
            "SELECT room FROM messages
             WHERE account_id = $1 AND room = ANY($2)
               AND created_at >= now() - make_interval(mins => $3)
             ORDER BY id DESC
             LIMIT 1",
        )
        .bind(reported)
        .bind(rooms)
        .bind(CONTEXT_MINUTES)
        .fetch_optional(&mut **tx)
        .await?;
        Ok(found.map(|(room,)| room))
    })
    .await
}

/// Stores a report with a copy of its context, in one transaction: the
/// reported message and up to 20 messages before it from the same room,
/// sent in the 30 minutes before it. Without a message, the room's 20
/// latest messages of the last 30 minutes. It has the time limit of
/// [`db::limited`].
pub(crate) async fn report(pool: &PgPool, new: &NewReport<'_>) -> Result<(), ReportError> {
    // Book ch. 17 (async): every query below awaits the database; the
    // connection task waits here, never the room (ADR 010).
    // `Err` leaves through `limited`, which rolls back: a refused report
    // stores nothing either.
    db::limited(pool, async |tx| {
        // Locks the reporter's account row until the commit, so two tabs of
        // one account count and insert one after the other and cannot both
        // pass the limit. `NO KEY`: storing a report also takes a key-share lock
        // on the reported account, for its foreign key. A plain `FOR UPDATE`
        // would hold that up, and two players who report each other at once
        // would each wait for the other (a deadlock).
        sqlx::query("SELECT 1 FROM accounts WHERE id = $1 FOR NO KEY UPDATE")
            .bind(new.reporter)
            .execute(&mut **tx)
            .await?;
        within_the_hourly_limit(tx, new.reporter).await?;
        if let Some(msg) = new.msg {
            let found: Option<(i64,)> = sqlx::query_as(
                "SELECT id FROM messages WHERE id = $1 AND account_id = $2 AND room = $3",
            )
            .bind(msg.0)
            .bind(new.reported)
            .bind(new.room)
            .fetch_optional(&mut **tx)
            .await?;
            if found.is_none() {
                return Err(ReportError::ForeignMessage);
            }
        }
        let (id,): (i64,) = sqlx::query_as(
            "INSERT INTO reports (reporter_id, reported_id, room, message_id, category, details)
             VALUES ($1, $2, $3, $4, $5, $6)
             RETURNING id",
        )
        .bind(new.reporter)
        .bind(new.reported)
        .bind(new.room)
        // Book ch. 6 (Option): `map` reaches inside the `Option`; sqlx binds
        // `None` as NULL.
        .bind(new.msg.map(|msg| msg.0))
        .bind(new.category.map(ReportCategory::id))
        .bind(new.details.map(ReportDetails::as_str))
        .fetch_one(&mut **tx)
        .await?;
        // The copy, made by the database from `messages` straight into
        // `report_messages`: no text passes through the server.
        let copied = match new.msg {
            Some(msg) => sqlx::query(
                "INSERT INTO report_messages (report_id, message_id, account_id, text, sent_at)
                 SELECT $1, id, account_id, text, created_at FROM messages
                 WHERE room = $2 AND id <= $3
                   AND created_at >= (SELECT created_at FROM messages WHERE id = $3)
                                     - make_interval(mins => $4)
                 ORDER BY id DESC
                 LIMIT $5",
            )
            .bind(id)
            .bind(new.room)
            .bind(msg.0)
            .bind(CONTEXT_MINUTES)
            // The reported message and the ones before it.
            .bind(CONTEXT_BEFORE + 1),
            None => sqlx::query(
                "INSERT INTO report_messages (report_id, message_id, account_id, text, sent_at)
                 SELECT $1, id, account_id, text, created_at FROM messages
                 WHERE room = $2 AND created_at >= now() - make_interval(mins => $3)
                 ORDER BY id DESC
                 LIMIT $4",
            )
            .bind(id)
            .bind(new.room)
            .bind(CONTEXT_MINUTES)
            .bind(CONTEXT_BEFORE),
        };
        copied.execute(&mut **tx).await?;
        Ok(())
    })
    .await
}

/// A report of a direct message a friend sent the reporter (ADR 059).
pub(crate) struct NewDirectReport<'a> {
    pub(crate) reporter: i64,
    /// The friend, by the handle of the friendship.
    pub(crate) handle: &'a str,
    pub(crate) msg: MessageId,
    pub(crate) category: Option<ReportCategory>,
    pub(crate) details: Option<&'a ReportDetails>,
}

/// Stores a report of a direct message with its line and up to 20 earlier
/// ones of the same conversation, in one transaction, under the same hourly
/// limit as [`report`]. Gives back who was reported.
/// [`ReportError::ForeignMessage`] covers every way of pointing at something
/// that is not a friend's message to the reporter, so none of them answers
/// differently.
pub(crate) async fn report_direct(
    pool: &PgPool,
    new: &NewDirectReport<'_>,
) -> Result<i64, ReportError> {
    let Some(handle) = Handle::parse(new.handle) else {
        return Err(ReportError::ForeignMessage);
    };
    db::limited(pool, async |tx| {
        let Some(other) = friends::friend_in(tx, new.reporter, &handle).await? else {
            return Err(ReportError::ForeignMessage);
        };
        // Locks both accounts in id order, the reporter's among them, so the
        // count below holds and the friendship cannot end meanwhile.
        if !friends::lock_pair(tx, new.reporter, other).await?
            || friends::friend_in(tx, new.reporter, &handle).await? != Some(other)
        {
            return Err(ReportError::ForeignMessage);
        }
        within_the_hourly_limit(tx, new.reporter).await?;
        let found: Option<(i64,)> = sqlx::query_as(
            "SELECT d.id FROM direct_messages d
             JOIN friendships f ON f.low_id = LEAST($2, $3) AND f.high_id = GREATEST($2, $3)
             WHERE d.id = $1 AND d.sender_id = $2 AND d.recipient_id = $3
               AND d.created_at >= f.since
               AND d.created_at > now() - make_interval(secs => $4)",
        )
        .bind(new.msg.0)
        .bind(other)
        .bind(new.reporter)
        .bind(DIRECT_MESSAGE.as_secs_f64())
        .fetch_optional(&mut **tx)
        .await?;
        if found.is_none() {
            return Err(ReportError::ForeignMessage);
        }
        let (id,): (i64,) = sqlx::query_as(
            "INSERT INTO reports (reporter_id, reported_id, room, message_id, category, details)
             VALUES ($1, $2, $3, $4, $5, $6)
             RETURNING id",
        )
        .bind(new.reporter)
        .bind(other)
        .bind(ReportPlace::DIRECT_KEY)
        .bind(new.msg.0)
        .bind(new.category.map(ReportCategory::id))
        .bind(new.details.map(ReportDetails::as_str))
        .fetch_one(&mut **tx)
        .await?;
        // Copied by the database, as for a room: no text passes through.
        sqlx::query(
            "INSERT INTO report_messages (report_id, message_id, account_id, text, sent_at)
             SELECT $1, d.id, d.sender_id, d.text, d.created_at FROM direct_messages d
             JOIN friendships f ON f.low_id = LEAST($2, $3) AND f.high_id = GREATEST($2, $3)
             WHERE LEAST(d.sender_id, d.recipient_id) = f.low_id
               AND GREATEST(d.sender_id, d.recipient_id) = f.high_id
               AND d.created_at >= f.since
               AND d.created_at > now() - make_interval(secs => $5)
               AND d.id <= $4
             ORDER BY d.id DESC
             LIMIT $6",
        )
        .bind(id)
        .bind(new.reporter)
        .bind(other)
        .bind(new.msg.0)
        .bind(DIRECT_MESSAGE.as_secs_f64())
        // The reported message and the ones before it.
        .bind(CONTEXT_BEFORE + 1)
        .execute(&mut **tx)
        .await?;
        Ok(other)
    })
    .await
}

/// [`ReportError::OverLimit`] when `reporter` has no report left this hour.
/// The caller holds the lock of the reporter's account row.
async fn within_the_hourly_limit(
    tx: &mut PgTransaction<'_>,
    reporter: i64,
) -> Result<(), ReportError> {
    let (count, oldest_leaves_in): (i64, Option<f64>) = sqlx::query_as(
        "SELECT count(*),
                extract(epoch FROM min(created_at) + interval '1 hour' - now())::float8
         FROM reports
         WHERE reporter_id = $1 AND created_at > now() - interval '1 hour'",
    )
    .bind(reporter)
    .fetch_one(&mut **tx)
    .await?;
    if count >= REPORTS_PER_HOUR {
        // Rounded up, so a retry at that time goes through.
        let secs = oldest_leaves_in.unwrap_or(0.0).max(0.0).ceil();
        return Err(ReportError::OverLimit {
            retry_after_secs: secs as u32,
        });
    }
    Ok(())
}

/// The live connections of each account, so a change made on one device
/// (or a block by someone else) reaches every tab of the accounts
/// involved.
#[derive(Debug)]
pub(crate) struct Watchers {
    /// Told when the account's mutes or blocks change (ADR 027).
    hides: Registry,
    /// Told when the account's friends or requests may have changed (ADR 055).
    friends: Registry,
    /// Told when the account's unread direct messages may have changed
    /// (ADR 059).
    direct: Registry,
    /// The turns of [`look_later`], one permit each.
    looking: Arc<Semaphore>,
}

impl Default for Watchers {
    fn default() -> Self {
        Watchers {
            hides: Registry::default(),
            friends: Registry::default(),
            direct: Registry::default(),
            looking: Arc::new(Semaphore::new(MOST_LOOKING)),
        }
    }
}

impl Watchers {
    /// Registers a connection of `account`. The receiver gets a `()` when
    /// that account's mutes or blocks change; the connection then reads
    /// them again.
    pub(crate) fn watch(&self, account: i64) -> mpsc::Receiver<()> {
        self.hides.watch(account)
    }

    /// Tells every live connection of `account` to read its list again.
    pub(crate) fn changed(&self, account: i64) {
        self.hides.changed(account);
    }

    /// [`Self::watch`], for the friend lists.
    pub(crate) fn watch_friends(&self, account: i64) -> mpsc::Receiver<()> {
        self.friends.watch(account)
    }

    /// [`Self::changed`], for the friend lists. Telling an account whose
    /// lists did not change is harmless: the connection sends nothing then.
    pub(crate) fn friends_changed(&self, account: i64) {
        self.friends.changed(account);
    }

    /// [`Self::watch`], for direct messages.
    pub(crate) fn watch_direct(&self, account: i64) -> mpsc::Receiver<()> {
        self.direct.watch(account)
    }

    /// [`Self::changed`], for direct messages.
    pub(crate) fn direct_changed(&self, account: i64) {
        self.direct.changed(account);
    }

    /// `change` holds now: tells the connections of `by`, and those of `of`
    /// when it hides both ways. The friend lists of `by` are read again for
    /// every change, as a muted friend's lesson leaves them (ADR 065); those
    /// of `of` for a block, which also ends a friendship.
    fn tell(&self, change: Change, by: i64, of: i64) {
        self.changed(by);
        self.friends_changed(by);
        if matches!(change, Change::Block | Change::Unblock) {
            self.changed(of);
        }
        if change == Change::Block {
            self.friends_changed(of);
        }
    }
}

/// One kind of "read again" signal, by account.
#[derive(Debug, Default)]
struct Registry {
    /// Book ch. 16 (Mutex): connections come and go on many threads; the
    /// lock is never held across an `.await`, so a plain `std` mutex is
    /// enough.
    by_account: Mutex<HashMap<i64, Vec<mpsc::Sender<()>>>>,
}

impl Registry {
    fn watch(&self, account: i64) -> mpsc::Receiver<()> {
        // Book ch. 16 (message passing): capacity 1 is enough. A full
        // channel already has a reload waiting, and one reload reads every
        // change made so far. So the channel cannot grow, however much news
        // there is.
        let (tx, rx) = mpsc::channel(1);
        let mut map = self.by_account.lock().unwrap_or_else(|e| e.into_inner());
        let senders = map.entry(account).or_default();
        // Forget connections that have ended.
        senders.retain(|s| !s.is_closed());
        senders.push(tx);
        rx
    }

    fn changed(&self, account: i64) {
        let mut map = self.by_account.lock().unwrap_or_else(|e| e.into_inner());
        let Some(senders) = map.get_mut(&account) else {
            return;
        };
        senders.retain(|s| !s.is_closed());
        for sender in senders.iter() {
            // `Full` means a reload is already pending: nothing is lost.
            let _ = sender.try_send(());
        }
        if senders.is_empty() {
            map.remove(&account);
        }
    }
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;

    use super::*;

    #[tokio::test]
    async fn every_connection_of_the_account_is_told_once() {
        let watchers = Watchers::default();
        let mut phone = watchers.watch(1);
        let mut laptop = watchers.watch(1);
        let mut other = watchers.watch(2);
        watchers.changed(1);
        watchers.changed(1);
        assert_eq!(phone.try_recv(), Ok(()));
        assert!(phone.try_recv().is_err(), "two changes, one reload");
        assert_eq!(laptop.try_recv(), Ok(()));
        assert!(other.try_recv().is_err());
    }

    #[test]
    fn handles_must_be_uuids() {
        let good = "3f2b8c1e-9a4d-4e7b-8c2a-1d0e5f6a7b8c";
        assert_eq!(Handle::parse(good), Some(Handle(good.to_string())));
        // Upper case is the same UUID.
        assert_eq!(
            Handle::parse(&good.to_ascii_uppercase()),
            Some(Handle(good.to_string()))
        );
        for bad in [
            "",
            "1",
            "not-a-handle",
            "3f2b8c1e9a4d4e7b8c2a1d0e5f6a7b8c",
            "3f2b8c1e-9a4d-4e7b-8c2a-1d0e5f6a7b8",
            "3f2b8c1e-9a4d-4e7b-8c2a-1d0e5f6a7b8cd",
            "3f2b8c1g-9a4d-4e7b-8c2a-1d0e5f6a7b8c",
            "3f2b8c1e-9a4d-4e7b-8c2a-1d0e5f6a7b8c-",
            "{3f2b8c1e-9a4d-4e7b-8c2a-1d0e5f6a7b8c}",
        ] {
            assert_eq!(Handle::parse(bad), None, "{bad}");
        }
    }

    #[test]
    fn kinds_are_written_in_lower_case() {
        assert_eq!(serde_json::to_string(&Kind::Mute).unwrap(), "\"mute\"");
        assert_eq!(serde_json::to_string(&Kind::Block).unwrap(), "\"block\"");
    }

    #[tokio::test]
    async fn ended_connections_are_forgotten() {
        let watchers = Watchers::default();
        drop(watchers.watch(1));
        watchers.changed(1);
        assert!(watchers.hides.by_account.lock().unwrap().is_empty());
    }

    /// The looks for a late change: what each finds, and after how many
    /// seconds the last one came.
    async fn looks(found: impl Fn(u32) -> Result<bool, SafetyError>) -> (bool, u32, u64) {
        let start = tokio::time::Instant::now();
        let count = Cell::new(0);
        let there = turns_up(|| {
            count.set(count.get() + 1);
            std::future::ready(found(count.get()))
        })
        .await;
        (there, count.get(), start.elapsed().as_secs())
    }

    /// Looks that the database does not answer do not use up the ones that
    /// may find nothing. Both end.
    #[tokio::test(start_paused = true)]
    async fn a_late_change_is_looked_for_through_an_outage() {
        let down = || Err(SafetyError(sqlx::Error::PoolTimedOut));
        assert_eq!(looks(|_| Ok(true)).await, (true, 1, 3));
        assert_eq!(looks(|n| Ok(n == 5)).await, (true, 5, 93));
        assert_eq!(looks(|_| Ok(false)).await, (false, 5, 93));
        let back_at_last = |n| if n < 8 { down() } else { Ok(true) };
        assert_eq!(looks(back_at_last).await, (true, 8, 765));
        assert_eq!(looks(|_| down()).await, (false, 8, 765));
    }

    /// A change that is certainly not stored is not looked for: the database
    /// refused it, or there was no connection to ask on.
    #[sqlx::test]
    async fn a_change_that_was_refused_is_not_looked_for(pool: PgPool) {
        let watchers = Arc::new(Watchers::default());
        // No such accounts.
        apply_and_tell(&pool, &watchers, Change::Block, 1, 2).await;
        let small = sqlx::postgres::PgPoolOptions::new()
            .max_connections(1)
            .acquire_timeout(Duration::from_millis(50))
            .connect_lazy_with(pool.connect_options().as_ref().clone());
        // The test's own time to connect is not what is limited here.
        let held = loop {
            if let Ok(held) = small.acquire().await {
                break held;
            }
        };
        apply_and_tell(&small, &watchers, Change::Block, 1, 2).await;
        assert_eq!(watchers.looking.available_permits(), MOST_LOOKING);
        drop(held);
        small.close().await;
    }

    /// Only so many tasks look at once.
    #[sqlx::test]
    async fn late_changes_are_looked_for_a_few_at_a_time(pool: PgPool) {
        let watchers = Arc::new(Watchers::default());
        let tasks = || {
            tokio::runtime::Handle::current()
                .metrics()
                .num_alive_tasks()
        };
        let before = tasks();
        for of in 0..100 {
            look_later(&pool, &watchers, Change::Block, 1, of);
            // The task gets to run, up to the pause before its first look.
            tokio::task::yield_now().await;
        }
        assert_eq!(tasks() - before, MOST_LOOKING);
        assert_eq!(watchers.looking.available_permits(), 0);
    }

    async fn new_account(pool: &PgPool) -> i64 {
        sqlx::query_scalar("INSERT INTO accounts DEFAULT VALUES RETURNING id")
            .fetch_one(pool)
            .await
            .unwrap()
    }

    /// `reporter` reports `reported`, with no message and no details.
    async fn plain_report(pool: &PgPool, reporter: i64, reported: i64) -> Result<(), ReportError> {
        let new = NewReport {
            reporter,
            reported,
            room: "r",
            msg: None,
            category: None,
            details: None,
        };
        report(pool, &new).await
    }

    async fn reports_stored(pool: &PgPool) -> i64 {
        sqlx::query_scalar("SELECT count(*) FROM reports")
            .fetch_one(pool)
            .await
            .unwrap()
    }

    /// Whether a report ran out of time.
    fn late(answer: &Result<(), ReportError>) -> bool {
        match answer {
            Err(ReportError::Db(error)) => db::out_of_time(error),
            _ => false,
        }
    }

    /// Runs two reports, each given as (reporter, reported), that certainly
    /// overlap. Each gives up after 2 seconds of waiting, so on a slow machine
    /// one may be over before the other comes. Then the pair says nothing, and
    /// is taken again.
    async fn report_at_once(
        pool: &PgPool,
        first: (i64, i64),
        second: (i64, i64),
    ) -> [Result<(), ReportError>; 2] {
        let last: i64 = sqlx::query_scalar("SELECT COALESCE(max(id), 0) FROM reports")
            .fetch_one(pool)
            .await
            .unwrap();
        let met = async {
            loop {
                let both = try_at_once(pool, first, second).await;
                if !both.iter().any(late) {
                    return both;
                }
                // Without what the pair stored. The lock first waits for
                // whatever PostgreSQL still does for it.
                let mut undo = pool.begin().await.unwrap();
                sqlx::query("LOCK TABLE reports IN EXCLUSIVE MODE")
                    .execute(&mut *undo)
                    .await
                    .unwrap();
                sqlx::query("DELETE FROM reports WHERE id > $1")
                    .bind(last)
                    .execute(&mut *undo)
                    .await
                    .unwrap();
                undo.commit().await.unwrap();
            }
        };
        tokio::time::timeout(Duration::from_secs(60), met)
            .await
            .expect("two reports that overlap and end in time")
    }

    /// One try of [`report_at_once`]. `reports` can be read but not written
    /// until both wait for a lock: for that table, with the count of the hour
    /// already read, or for the other report to end. It is also over when a
    /// report gave up before.
    async fn try_at_once(
        pool: &PgPool,
        first: (i64, i64),
        second: (i64, i64),
    ) -> [Result<(), ReportError>; 2] {
        let mut held = pool.begin().await.unwrap();
        sqlx::query("LOCK TABLE reports IN SHARE MODE")
            .execute(&mut *held)
            .await
            .unwrap();
        // Book ch. 15 (interior mutability): the reports set it while the
        // loop below reads it. A `Cell` is enough, as `join!` runs them all in
        // one task.
        let ended = Cell::new(false);
        let run = async |(reporter, reported)| {
            let answer = plain_report(pool, reporter, reported).await;
            ended.set(true);
            answer
        };
        let release = async {
            while !ended.get() {
                let waiting: i64 = sqlx::query_scalar(
                    "SELECT count(*) FROM pg_stat_activity
                     WHERE datname = current_database() AND wait_event_type = 'Lock'",
                )
                .fetch_one(pool)
                .await
                .unwrap();
                if waiting == 2 {
                    break;
                }
                tokio::time::sleep(Duration::from_millis(10)).await;
            }
            let gave_up = ended.get();
            held.rollback().await.unwrap();
            gave_up
        };
        // Book ch. 17 (join!): the three run together, and the results come
        // back once all of them are over.
        let (first, second, gave_up) = tokio::join!(run(first), run(second), release);
        let both = [first, second];
        // Nothing but its time limit ends a report while the table is held.
        assert!(!gave_up || both.iter().any(late), "{both:?}");
        both
    }

    #[sqlx::test]
    async fn two_players_who_report_each_other_at_once_are_both_heard(pool: PgPool) {
        let (ana, bia) = (new_account(&pool).await, new_account(&pool).await);
        let both = report_at_once(&pool, (ana, bia), (bia, ana)).await;
        assert!(matches!(both, [Ok(()), Ok(())]), "{both:?}");
        assert_eq!(reports_stored(&pool).await, 2);
    }

    #[sqlx::test]
    async fn two_tabs_at_once_do_not_pass_the_hourly_limit(pool: PgPool) {
        let (ana, bia) = (new_account(&pool).await, new_account(&pool).await);
        // One report is left in the hour, and both tabs want it.
        for _ in 1..REPORTS_PER_HOUR {
            plain_report(&pool, ana, bia).await.unwrap();
        }
        let both = report_at_once(&pool, (ana, bia), (ana, bia)).await;
        assert!(
            matches!(
                both,
                [Ok(()), Err(ReportError::OverLimit { .. })]
                    | [Err(ReportError::OverLimit { .. }), Ok(())]
            ),
            "{both:?}"
        );
        assert_eq!(reports_stored(&pool).await, REPORTS_PER_HOUR);
    }
}
