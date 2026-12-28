//! Direct messages between friends (M5, ADR 059): the rules, each enforced
//! by the statement or transaction that reads or writes, so no friendship
//! can end between the check and the action.
//!
//! What a conversation shows is what was written since the friendship began
//! and in the last 30 days, without the lines of someone the reader muted, and
//! without those a moderator hid, which only their sender still reads (ADR 066).
//! A friendship that ended (removal or block) shows nothing, and one made
//! again starts empty; the rows leave with the purge, so a report made
//! before still has its copy.

use std::fmt;

use lambdaria_shared::chat::{ChatText, MessageId};
use lambdaria_shared::direct::{DirectMessage, DirectUnread};
use sqlx::{AssertSqlSafe, PgPool};

use crate::db;
use crate::friends;
use crate::moderation::sanctions::MAY_WRITE_SQL;
use crate::retention::DIRECT_MESSAGE;
use crate::safety::Handle;

/// How many messages a page of history has.
const PAGE: usize = 50;

/// The database could not be read or written.
// Book ch. 9 (your own error type): the only thing that can go wrong is the
// database, and the type says which part of the server it came from.
#[derive(Debug)]
pub(crate) struct DirectError(sqlx::Error);

impl fmt::Display for DirectError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("a direct message query failed")
    }
}

impl std::error::Error for DirectError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        Some(&self.0)
    }
}

// Book ch. 9 (`From` and `?`): `?` turns a sqlx error into this one.
impl From<sqlx::Error> for DirectError {
    fn from(error: sqlx::Error) -> DirectError {
        DirectError(error)
    }
}

/// What became of a message.
#[derive(Debug)]
pub(crate) enum Sent {
    Stored {
        /// The friend it went to.
        to: i64,
        id: MessageId,
        /// Unix seconds.
        at: u64,
    },
    /// The handle names no friend of the sender.
    NotFriend,
    /// The sender is under a chat mute or a ban.
    Sanctioned,
    /// The database did not say whether the message to `to` was stored
    /// (`db::maybe_stored`).
    Unsure { to: i64, error: DirectError },
}

/// Stores `text` from `account` to the friend under `handle`.
pub(crate) async fn send(
    pool: &PgPool,
    account: i64,
    handle: &str,
    text: &ChatText,
) -> Result<Sent, DirectError> {
    let Some(handle) = Handle::parse(handle) else {
        return Ok(Sent::NotFriend);
    };
    // Kept outside the transaction, to know who to tell if its end is lost.
    let mut recipient = None;
    let sent: Result<Sent, DirectError> = db::limited(pool, async |tx| {
        let Some(other) = friends::friend_in(tx, account, &handle).await? else {
            return Ok(Sent::NotFriend);
        };
        // The lock that removing and blocking take too. After it, the
        // friendship is read again: it may have ended while this waited.
        if !friends::lock_pair(tx, account, other).await?
            || friends::friend_in(tx, account, &handle).await? != Some(other)
        {
            return Ok(Sent::NotFriend);
        }
        // Book ch. 8 (format!): the SQL is built from fixed text only, the
        // same condition the room chat uses, so a sanction stops both.
        let sql = format!(
            "INSERT INTO direct_messages (sender_id, recipient_id, text)
             SELECT $1, $2, $3 WHERE {MAY_WRITE_SQL}
             RETURNING id, floor(extract(epoch FROM created_at))::bigint"
        );
        let row: Option<(i64, i64)> = sqlx::query_as(AssertSqlSafe(sql))
            .bind(account)
            .bind(other)
            .bind(text.as_str())
            .fetch_optional(&mut **tx)
            .await?;
        recipient = Some(other);
        Ok(match row {
            Some((id, at)) => Sent::Stored {
                to: other,
                id: MessageId(id),
                at: u64::try_from(at).unwrap_or(0),
            },
            None => Sent::Sanctioned,
        })
    })
    .await;
    // Book ch. 6 (match guards): only an error that may have left the row,
    // after the insert answered.
    match (sent, recipient) {
        (Err(error), Some(to)) if db::maybe_stored(&error.0) => Ok(Sent::Unsure { to, error }),
        (sent, _) => sent,
    }
}

/// A page of a conversation, newest first.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Page {
    pub(crate) messages: Vec<DirectMessage>,
    /// Older messages are left.
    pub(crate) more: bool,
}

/// The 50 messages of the conversation before `before` (the latest without
/// one); `None` when the handle names no friend of `account`.
pub(crate) async fn page(
    pool: &PgPool,
    account: i64,
    handle: &str,
    before: Option<MessageId>,
) -> Result<Option<Page>, DirectError> {
    let Some(handle) = Handle::parse(handle) else {
        return Ok(None);
    };
    // Book ch. 6 (Option): a friendship with no message gives one row of
    // `None`s (the `LEFT JOIN`), and no friendship gives no row at all.
    type Row = (Option<i64>, Option<bool>, Option<String>, Option<i64>);
    let rows: Vec<Row> = db::limited(pool, async |tx| {
        sqlx::query_as(
            "SELECT m.id, m.sender_id = $2, m.text,
                    floor(extract(epoch FROM m.created_at))::bigint
             FROM friendships f
             LEFT JOIN LATERAL (
                 SELECT id, sender_id, text, created_at FROM direct_messages d
                 WHERE LEAST(d.sender_id, d.recipient_id) = f.low_id
                   AND GREATEST(d.sender_id, d.recipient_id) = f.high_id
                   AND d.created_at >= f.since
                   AND d.created_at > now() - make_interval(secs => $4)
                   AND ($3::bigint IS NULL OR d.id < $3)
                   AND (d.hidden_at IS NULL OR d.sender_id = $2)
                   AND NOT EXISTS (SELECT 1 FROM mutes
                                   WHERE muter_id = $2 AND muted_id = d.sender_id)
                 ORDER BY d.id DESC
                 LIMIT $5
             ) m ON true
             WHERE f.handle = $1::uuid AND (f.low_id = $2 OR f.high_id = $2)
             ORDER BY m.id DESC",
        )
        .bind(handle.as_str())
        .bind(account)
        .bind(before.map(|id| id.0))
        .bind(DIRECT_MESSAGE.as_secs_f64())
        // One more than a page, to know whether older ones are left.
        .bind(PAGE as i64 + 1)
        .fetch_all(&mut **tx)
        .await
        .map_err(DirectError::from)
    })
    .await?;
    if rows.is_empty() {
        return Ok(None);
    }
    // Book ch. 13 (iterators): `filter_map` drops the row of `None`s, and
    // `?` inside the closure works on each `Option`.
    let mut messages: Vec<DirectMessage> = rows
        .into_iter()
        .filter_map(|(id, mine, text, at)| {
            Some(DirectMessage {
                id: MessageId(id?),
                mine: mine?,
                text: text?,
                at: u64::try_from(at?).unwrap_or(0),
            })
        })
        .collect();
    let more = messages.len() > PAGE;
    messages.truncate(PAGE);
    Ok(Some(Page { messages, more }))
}

/// Marks the friend's messages up to `upto` as read; `false` when the handle
/// names no friend of `account`.
pub(crate) async fn mark_read(
    pool: &PgPool,
    account: i64,
    handle: &str,
    upto: MessageId,
) -> Result<bool, DirectError> {
    let Some(handle) = Handle::parse(handle) else {
        return Ok(false);
    };
    db::limited(pool, async |tx| {
        // One statement: the update reaches only the conversation of the
        // friendship read by the same statement.
        let (friend,): (bool,) = sqlx::query_as(
            "WITH f AS (
                 SELECT CASE WHEN low_id = $2 THEN high_id ELSE low_id END AS other, since
                 FROM friendships
                 WHERE handle = $1::uuid AND (low_id = $2 OR high_id = $2)
             ), marked AS (
                 UPDATE direct_messages AS d SET read_at = now() FROM f
                 WHERE d.recipient_id = $2 AND d.sender_id = f.other AND d.id <= $3
                   AND d.read_at IS NULL AND d.created_at >= f.since
                   -- Hidden lines, and a muted friend's, were not seen.
                   AND d.hidden_at IS NULL
                   AND NOT EXISTS (SELECT 1 FROM mutes
                                   WHERE muter_id = $2 AND muted_id = d.sender_id)
             )
             SELECT EXISTS (SELECT 1 FROM f)",
        )
        .bind(handle.as_str())
        .bind(account)
        .bind(upto.0)
        .fetch_one(&mut **tx)
        .await?;
        Ok(friend)
    })
    .await
}

/// The conversations of `account` with unread messages, newest first.
pub(crate) async fn unread(pool: &PgPool, account: i64) -> Result<Vec<DirectUnread>, DirectError> {
    let rows: Vec<(String, i64, i64)> = db::limited(pool, async |tx| {
        sqlx::query_as(
            "SELECT f.handle::text, count(*), max(d.id)
             FROM direct_messages d
             JOIN friendships f
               ON f.low_id = LEAST(d.sender_id, d.recipient_id)
              AND f.high_id = GREATEST(d.sender_id, d.recipient_id)
             WHERE d.recipient_id = $1 AND d.read_at IS NULL AND d.hidden_at IS NULL
               AND d.created_at >= f.since
               AND d.created_at > now() - make_interval(secs => $2)
               AND NOT EXISTS (SELECT 1 FROM mutes
                               WHERE muter_id = $1 AND muted_id = d.sender_id)
             GROUP BY f.handle
             ORDER BY max(d.id) DESC",
        )
        .bind(account)
        .bind(DIRECT_MESSAGE.as_secs_f64())
        .fetch_all(&mut **tx)
        .await
        .map_err(DirectError::from)
    })
    .await?;
    Ok(rows
        .into_iter()
        .map(|(handle, count, last)| DirectUnread {
            handle,
            unread: u32::try_from(count).unwrap_or(u32::MAX),
            last: MessageId(last),
        })
        .collect())
}
