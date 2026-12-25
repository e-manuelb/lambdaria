//! Friend requests and friendships (M5, ADR 055): ask, accept, decline,
//! remove and list, each in one transaction. The server decides everything;
//! a caller names another person by an account id it got from the server's
//! own room, or by the random handle of a row.
//!
//! Asking, accepting, declining, removing and blocking (`safety::apply`)
//! first lock both account rows ([`lock_pair`]). So two of these that share
//! a person run one after the other, and each one reads what the other has
//! already stored.

use std::fmt;
use std::time::Duration;

pub use lambdaria_shared::friends::FriendEntry as Entry;
use lambdaria_shared::friends::FriendRefusal;
use sqlx::PgPool;
use sqlx::postgres::PgTransaction;

/// What an account sees: the same shape that goes to its client.
pub use lambdaria_shared::friends::FriendLists as Lists;

use crate::db;
use crate::limit::ChatBuckets;
use crate::retention::FRIEND_REQUEST;
use crate::safety::{self, Handle};

/// The most friends an account may have (ADR 055, F6).
pub const MAX_FRIENDS: i64 = 100;
/// The most requests an account may have sent and not expired, declined ones
/// included (F6).
pub const MAX_SENT: i64 = 20;
/// How many times an account may ask in [`REQUEST_WINDOW`] (F6).
pub const REQUESTS_PER_WINDOW: u32 = 5;
/// The window of [`REQUESTS_PER_WINDOW`].
pub const REQUEST_WINDOW: Duration = Duration::from_secs(60);

/// The limit on how often one account asks, kept in memory and shared by all
/// of its connections, like the chat limit. The server makes one.
// Book ch. 5 (tuple structs, the newtype pattern): the wrapper fixes the numbers, so no
// caller can ask through a bucket with other ones.
#[derive(Debug)]
pub struct RequestLimit(ChatBuckets);

impl Default for RequestLimit {
    fn default() -> Self {
        RequestLimit(ChatBuckets::new(REQUESTS_PER_WINDOW, REQUEST_WINDOW))
    }
}

impl RequestLimit {
    /// Counts one request of `account` at `now`, or says how many seconds to
    /// wait.
    fn take(&self, account: i64, now: tokio::time::Instant) -> Result<(), u32> {
        self.0
            .take(account, now)
            // Rounded up, so a retry at that time goes through.
            .map_err(|wait| wait.as_secs_f64().ceil() as u32)
    }
}

/// Why something was not done. It is an answer for the player, not a
/// failure: the failures are [`FriendError`].
// Book ch. 6 (enums): each refusal is one variant, and only the variant that
// has something to say carries data.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Refusal {
    /// A block by either side, an account that is gone or has no finished
    /// profile, oneself, or a handle that names nothing of the caller's. One
    /// answer for all, so it tells nothing.
    NotAvailable,
    /// One of the two already has [`MAX_FRIENDS`].
    ListFull,
    /// Already [`MAX_SENT`] requests waiting.
    TooManyWaiting,
    /// Over [`REQUESTS_PER_WINDOW`].
    SlowDown { retry_after_secs: u32 },
}

// Book ch. 10 (traits): with `From`, `refusal.into()` gives the name the
// client is told.
impl From<Refusal> for FriendRefusal {
    fn from(refusal: Refusal) -> Self {
        match refusal {
            Refusal::NotAvailable => FriendRefusal::NotAvailable,
            Refusal::ListFull => FriendRefusal::ListFull,
            Refusal::TooManyWaiting => FriendRefusal::TooManyWaiting,
            Refusal::SlowDown { retry_after_secs } => FriendRefusal::SlowDown { retry_after_secs },
        }
    }
}

/// What became of [`ask`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Asked {
    /// A request waits for an answer. It is the same for a new one, for one
    /// sent before and for one that was declined: the sender must not tell
    /// them apart (F3).
    Pending,
    /// The two are friends: they were already, or the other had asked too.
    Friends,
    Refused(Refusal),
}

/// What became of [`accept`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Accepted {
    /// The two are friends; `other` is who sent the request, to be told.
    Friends {
        other: i64,
    },
    Refused(Refusal),
}

/// A database error. Callers log it without ids.
#[derive(Debug)]
pub struct FriendError(sqlx::Error);

// Book ch. 9 (`?` and `From`): `?` turns a `sqlx::Error` into a
// `FriendError` on its way out of the functions below.
impl From<sqlx::Error> for FriendError {
    fn from(error: sqlx::Error) -> Self {
        FriendError(error)
    }
}

// The database's own text stays out, as it can quote a row (ADR 010).
impl fmt::Display for FriendError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "a friendship query failed")
    }
}

impl std::error::Error for FriendError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        Some(&self.0)
    }
}

/// Locks the two account rows until the transaction ends, the smaller id
/// first, and says whether both are accounts with a finished profile (F2).
/// One account given twice is not a pair: `false`.
///
/// Always in id order, so two transactions that want the same two rows cannot
/// each hold one and wait for the other (a deadlock). `NO KEY`, so that rows
/// which only point at an account, such as a chat message, do not wait.
pub(crate) async fn lock_pair(
    tx: &mut PgTransaction<'_>,
    a: i64,
    b: i64,
) -> Result<bool, sqlx::Error> {
    let done: Vec<bool> = sqlx::query_scalar(
        "SELECT profile_done_at IS NOT NULL FROM accounts
         WHERE id IN ($1, $2) ORDER BY id FOR NO KEY UPDATE",
    )
    .bind(a)
    .bind(b)
    .fetch_all(&mut **tx)
    .await?;
    // Book ch. 13 (iterators): `all` is true when every row says so.
    Ok(done.len() == 2 && done.into_iter().all(|done| done))
}

/// Deletes the friendship and the requests both ways between `a` and `b`, as
/// a block does (F5). The caller holds [`lock_pair`].
pub(crate) async fn sever(tx: &mut PgTransaction<'_>, a: i64, b: i64) -> Result<(), sqlx::Error> {
    sqlx::query(
        "DELETE FROM friendships WHERE low_id = LEAST($1, $2) AND high_id = GREATEST($1, $2)",
    )
    .bind(a)
    .bind(b)
    .execute(&mut **tx)
    .await?;
    delete_requests(tx, a, b).await
}

async fn delete_requests(tx: &mut PgTransaction<'_>, a: i64, b: i64) -> Result<(), sqlx::Error> {
    sqlx::query(
        "DELETE FROM friend_requests
         WHERE (sender_id = $1 AND recipient_id = $2) OR (sender_id = $2 AND recipient_id = $1)",
    )
    .bind(a)
    .bind(b)
    .execute(&mut **tx)
    .await?;
    Ok(())
}

/// A request's age limit in seconds, as `make_interval` takes it.
fn lifetime_secs() -> f64 {
    FRIEND_REQUEST.as_secs_f64()
}

async fn friend_count(tx: &mut PgTransaction<'_>, account: i64) -> Result<i64, sqlx::Error> {
    sqlx::query_scalar("SELECT count(*) FROM friendships WHERE low_id = $1 OR high_id = $1")
        .bind(account)
        .fetch_one(&mut **tx)
        .await
}

/// Stores the friendship of `a` and `b` and deletes their requests, or
/// returns `false` when either list is full. The caller holds [`lock_pair`],
/// so the counts cannot change before the commit.
async fn befriend(tx: &mut PgTransaction<'_>, a: i64, b: i64) -> Result<bool, sqlx::Error> {
    // Book ch. 4 (borrowing): each call borrows `tx` mutably again, only
    // until its `.await` ends.
    if friend_count(tx, a).await? >= MAX_FRIENDS || friend_count(tx, b).await? >= MAX_FRIENDS {
        return Ok(false);
    }
    sqlx::query(
        "INSERT INTO friendships (low_id, high_id) VALUES (LEAST($1, $2), GREATEST($1, $2))
         ON CONFLICT DO NOTHING",
    )
    .bind(a)
    .bind(b)
    .execute(&mut **tx)
    .await?;
    delete_requests(tx, a, b).await?;
    Ok(true)
}

/// Account `from` asks account `to` to be friends.
///
/// Every call counts against `limit`, whatever becomes of it.
// Book ch. 17 (async): `async fn` returns a future; nothing runs until the
// caller awaits it.
pub async fn ask(
    pool: &PgPool,
    limit: &RequestLimit,
    from: i64,
    to: i64,
) -> Result<Asked, FriendError> {
    if let Err(retry_after_secs) = limit.take(from, tokio::time::Instant::now()) {
        return Ok(Asked::Refused(Refusal::SlowDown { retry_after_secs }));
    }
    db::limited(pool, async |tx| {
        if !lock_pair(tx, from, to).await? || safety::blocked_between(&mut **tx, from, to).await? {
            return Ok(Asked::Refused(Refusal::NotAvailable));
        }
        let (friends,): (bool,) = sqlx::query_as(
            "SELECT EXISTS (SELECT 1 FROM friendships
                            WHERE low_id = LEAST($1, $2) AND high_id = GREATEST($1, $2))",
        )
        .bind(from)
        .bind(to)
        .fetch_one(&mut **tx)
        .await?;
        if friends {
            return Ok(Asked::Friends);
        }
        // What has expired between these two counts for nothing, and the
        // purge may not have taken it yet.
        sqlx::query(
            "DELETE FROM friend_requests
             WHERE ((sender_id = $1 AND recipient_id = $2)
                 OR (sender_id = $2 AND recipient_id = $1))
               AND sent_at <= now() - make_interval(secs => $3)",
        )
        .bind(from)
        .bind(to)
        .bind(lifetime_secs())
        .execute(&mut **tx)
        .await?;
        let senders: Vec<i64> = sqlx::query_scalar(
            "SELECT sender_id FROM friend_requests
             WHERE (sender_id = $1 AND recipient_id = $2)
                OR (sender_id = $2 AND recipient_id = $1)",
        )
        .bind(from)
        .bind(to)
        .fetch_all(&mut **tx)
        .await?;
        // The other asked first, declined or not: both have now said yes (F4).
        if senders.contains(&to) {
            return Ok(if befriend(tx, from, to).await? {
                Asked::Friends
            } else {
                Asked::Refused(Refusal::ListFull)
            });
        }
        // Asked before: nothing changes, not even the date (F3).
        if senders.contains(&from) {
            return Ok(Asked::Pending);
        }
        // Declined requests count too: a free place would tell the sender.
        let sent: i64 = sqlx::query_scalar(
            "SELECT count(*) FROM friend_requests
             WHERE sender_id = $1 AND sent_at > now() - make_interval(secs => $2)",
        )
        .bind(from)
        .bind(lifetime_secs())
        .fetch_one(&mut **tx)
        .await?;
        if sent >= MAX_SENT {
            return Ok(Asked::Refused(Refusal::TooManyWaiting));
        }
        sqlx::query("INSERT INTO friend_requests (sender_id, recipient_id) VALUES ($1, $2)")
            .bind(from)
            .bind(to)
            .execute(&mut **tx)
            .await?;
        Ok(Asked::Pending)
    })
    .await
}

/// The sender of the request `handle` that `account` received and can still
/// answer: not expired and not declined.
async fn received(
    tx: &mut PgTransaction<'_>,
    account: i64,
    handle: &Handle,
) -> Result<Option<i64>, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT sender_id FROM friend_requests
         WHERE handle = $1::uuid AND recipient_id = $2 AND declined_at IS NULL
           AND sent_at > now() - make_interval(secs => $3)",
    )
    .bind(handle.as_str())
    .bind(account)
    .bind(lifetime_secs())
    .fetch_optional(&mut **tx)
    .await
}

/// `account` accepts the request named by `handle`.
pub async fn accept(pool: &PgPool, account: i64, handle: &str) -> Result<Accepted, FriendError> {
    let gone = Accepted::Refused(Refusal::NotAvailable);
    let Some(handle) = Handle::parse(handle) else {
        return Ok(gone);
    };
    db::limited(pool, async |tx| {
        // Read once to learn whom to lock, and again under the lock: a block
        // or another tab may have come in between.
        let Some(other) = received(tx, account, &handle).await? else {
            return Ok(gone);
        };
        if !lock_pair(tx, account, other).await?
            || received(tx, account, &handle).await?.is_none()
            || safety::blocked_between(&mut **tx, account, other).await?
        {
            return Ok(gone);
        }
        Ok(if befriend(tx, account, other).await? {
            Accepted::Friends { other }
        } else {
            Accepted::Refused(Refusal::ListFull)
        })
    })
    .await
}

/// `account` declines the request named by `handle`, silently: its row stays
/// for its sender until it expires (F3). `false` when there is no such
/// request to answer.
pub async fn decline(pool: &PgPool, account: i64, handle: &str) -> Result<bool, FriendError> {
    let Some(handle) = Handle::parse(handle) else {
        return Ok(false);
    };
    db::limited(pool, async |tx| {
        let Some(other) = received(tx, account, &handle).await? else {
            return Ok(false);
        };
        lock_pair(tx, account, other).await?;
        // The conditions again: an accept from another tab deletes the row.
        let declined = sqlx::query(
            "UPDATE friend_requests SET declined_at = now()
             WHERE handle = $1::uuid AND recipient_id = $2 AND declined_at IS NULL",
        )
        .bind(handle.as_str())
        .bind(account)
        .execute(&mut **tx)
        .await?;
        Ok(declined.rows_affected() == 1)
    })
    .await
}

/// The friend of `account` in the friendship named by `handle`, if it is one
/// of its own.
pub(crate) async fn friend_of(
    pool: &PgPool,
    account: i64,
    handle: &str,
) -> Result<Option<i64>, FriendError> {
    let Some(handle) = Handle::parse(handle) else {
        return Ok(None);
    };
    db::limited(pool, async |tx| Ok(friend_in(tx, account, &handle).await?)).await
}

async fn friend_in(
    tx: &mut PgTransaction<'_>,
    account: i64,
    handle: &Handle,
) -> Result<Option<i64>, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT CASE WHEN low_id = $2 THEN high_id ELSE low_id END FROM friendships
         WHERE handle = $1::uuid AND (low_id = $2 OR high_id = $2)",
    )
    .bind(handle.as_str())
    .bind(account)
    .fetch_optional(&mut **tx)
    .await
}

/// The friend of `account` in the friendship named by `handle`, with the
/// handle as it is stored, unless either has blocked the other (M5 invites).
pub(crate) async fn invitee(
    pool: &PgPool,
    account: i64,
    handle: &str,
) -> Result<Option<(i64, String)>, FriendError> {
    let Some(handle) = Handle::parse(handle) else {
        return Ok(None);
    };
    db::limited(pool, async |tx| {
        let row: Option<(i64, String)> = sqlx::query_as(
            "SELECT other, handle FROM (
                 SELECT CASE WHEN low_id = $2 THEN high_id ELSE low_id END AS other,
                        handle::text AS handle
                 FROM friendships
                 WHERE handle = $1::uuid AND (low_id = $2 OR high_id = $2)
             ) AS f
             WHERE NOT EXISTS (SELECT 1 FROM blocks
                               WHERE (blocker_id = $2 AND blocked_id = f.other)
                                  OR (blocker_id = f.other AND blocked_id = $2))",
        )
        .bind(handle.as_str())
        .bind(account)
        .fetch_optional(&mut **tx)
        .await?;
        Ok(row)
    })
    .await
}

/// Whether `a` and `b` are friends now and neither has blocked the other.
pub(crate) async fn still_friends(pool: &PgPool, a: i64, b: i64) -> Result<bool, FriendError> {
    db::limited(pool, async |tx| {
        let friends: bool = sqlx::query_scalar(
            "SELECT EXISTS (SELECT 1 FROM friendships
                            WHERE low_id = LEAST($1, $2) AND high_id = GREATEST($1, $2))
                AND NOT EXISTS (SELECT 1 FROM blocks
                                WHERE (blocker_id = $1 AND blocked_id = $2)
                                   OR (blocker_id = $2 AND blocked_id = $1))",
        )
        .bind(a)
        .bind(b)
        .fetch_one(&mut **tx)
        .await?;
        Ok(friends)
    })
    .await
}

/// The accounts that are friends of `account`.
pub(crate) async fn friend_ids(pool: &PgPool, account: i64) -> Result<Vec<i64>, FriendError> {
    db::limited(pool, async |tx| {
        let ids = sqlx::query_scalar(
            "SELECT CASE WHEN low_id = $1 THEN high_id ELSE low_id END FROM friendships
             WHERE low_id = $1 OR high_id = $1",
        )
        .bind(account)
        .fetch_all(&mut **tx)
        .await?;
        Ok(ids)
    })
    .await
}

/// `account` ends the friendship named by `handle`, and gets back who the
/// friend was. `None` when it has no such friendship.
pub async fn remove(pool: &PgPool, account: i64, handle: &str) -> Result<Option<i64>, FriendError> {
    let Some(handle) = Handle::parse(handle) else {
        return Ok(None);
    };
    db::limited(pool, async |tx| {
        let found = friend_in(tx, account, &handle).await?;
        let Some(other) = found else {
            return Ok(None);
        };
        lock_pair(tx, account, other).await?;
        let removed = sqlx::query("DELETE FROM friendships WHERE handle = $1::uuid")
            .bind(handle.as_str())
            .execute(&mut **tx)
            .await?;
        Ok((removed.rows_affected() == 1).then_some(other))
    })
    .await
}

/// The lists of `account`, with nobody shown online.
pub async fn list(pool: &PgPool, account: i64) -> Result<Lists, FriendError> {
    let (lists, _) = list_with_ids(pool, account).await?;
    Ok(lists)
}

/// [`list`], and who each entry of `friends` is, in the same order. The ids
/// stay on the server.
pub(crate) async fn list_with_ids(
    pool: &PgPool,
    account: i64,
) -> Result<(Lists, Vec<i64>), FriendError> {
    // One statement sees one moment of the database, so a request accepted
    // meanwhile is never in two lists, or in none.
    let rows: Vec<(i16, Option<String>, String, i64)> = db::limited(pool, async |tx| {
        sqlx::query_as(
            "SELECT list, name, handle, other FROM (
                 SELECT 0::int2 AS list, a.display_name AS name, f.handle::text AS handle,
                        f.since AS at, a.id AS other
                 FROM friendships f
                 JOIN accounts a
                   ON a.id = CASE WHEN f.low_id = $1 THEN f.high_id ELSE f.low_id END
                 WHERE f.low_id = $1 OR f.high_id = $1
                 UNION ALL
                 SELECT 1::int2, a.display_name, r.handle::text, r.sent_at, a.id
                 FROM friend_requests r JOIN accounts a ON a.id = r.sender_id
                 WHERE r.recipient_id = $1 AND r.declined_at IS NULL
                   AND r.sent_at > now() - make_interval(secs => $2)
                 UNION ALL
                 SELECT 2::int2, a.display_name, r.handle::text, r.sent_at, a.id
                 FROM friend_requests r JOIN accounts a ON a.id = r.recipient_id
                 WHERE r.sender_id = $1
                   AND r.sent_at > now() - make_interval(secs => $2)
             ) AS own
             ORDER BY list, at DESC, handle",
        )
        .bind(account)
        .bind(lifetime_secs())
        .fetch_all(&mut **tx)
        .await
    })
    .await?;
    let mut lists = Lists::default();
    // Book ch. 8 (vectors): each row is pushed onto one of the three, so
    // the order of the query is kept.
    let mut friends = Vec::new();
    for (list, name, handle, other) in rows {
        let entry = Entry {
            name,
            handle,
            online: None,
        };
        match list {
            0 => {
                lists.friends.push(entry);
                friends.push(other);
            }
            1 => lists.received.push(entry),
            _ => lists.sent.push(entry),
        }
    }
    Ok((lists, friends))
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;

    use super::*;
    use crate::safety::Change;

    async fn person(pool: &PgPool) -> i64 {
        sqlx::query_scalar(
            "INSERT INTO accounts (display_name, profile_done_at) VALUES ('p', now())
             RETURNING id",
        )
        .fetch_one(pool)
        .await
        .unwrap()
    }

    async fn ask_once(pool: &PgPool, from: i64, to: i64) -> Asked {
        ask(pool, &RequestLimit::default(), from, to).await.unwrap()
    }

    async fn block(pool: &PgPool, by: i64, of: i64) {
        safety::apply(pool, Change::Block, by, of).await.unwrap();
    }

    async fn count(pool: &PgPool, sql: &'static str) -> i64 {
        sqlx::query_scalar(sql).fetch_one(pool).await.unwrap()
    }

    const FRIENDSHIPS: &str = "SELECT count(*) FROM friendships";
    const REQUESTS: &str = "SELECT count(*) FROM friend_requests";

    #[test]
    fn five_at_once_then_one_every_twelve_seconds() {
        let limit = RequestLimit::default();
        let t0 = tokio::time::Instant::now();
        for _ in 0..5 {
            assert_eq!(limit.take(1, t0), Ok(()));
        }
        assert_eq!(limit.take(1, t0), Err(12));
        assert_eq!(limit.take(1, t0 + Duration::from_millis(11_500)), Err(1));
        assert_eq!(limit.take(1, t0 + Duration::from_secs(12)), Ok(()));
        assert_eq!(limit.take(1, t0 + Duration::from_secs(12)), Err(12));
    }

    #[sqlx::test]
    async fn a_block_by_either_side_ends_everything_and_unblocking_restores_nothing(pool: PgPool) {
        for blocker_is_first in [true, false] {
            let (ana, bia, caio) = (
                person(&pool).await,
                person(&pool).await,
                person(&pool).await,
            );
            let (by, of) = if blocker_is_first {
                (ana, bia)
            } else {
                (bia, ana)
            };
            // A friendship of theirs, and one of each with a third person.
            for other in [bia, caio] {
                ask_once(&pool, ana, other).await;
                ask_once(&pool, other, ana).await;
            }
            block(&pool, by, of).await;
            assert_eq!(list(&pool, ana).await.unwrap().friends.len(), 1);
            assert_eq!(list(&pool, bia).await.unwrap(), Lists::default());
            let refused = Asked::Refused(Refusal::NotAvailable);
            assert_eq!(ask_once(&pool, ana, bia).await, refused);
            assert_eq!(ask_once(&pool, bia, ana).await, refused);

            safety::apply(&pool, Change::Unblock, by, of).await.unwrap();
            assert_eq!(list(&pool, bia).await.unwrap(), Lists::default());
            assert_eq!(ask_once(&pool, ana, bia).await, Asked::Pending);
            sqlx::query("DELETE FROM accounts")
                .execute(&pool)
                .await
                .unwrap();
        }
    }

    #[sqlx::test]
    async fn a_block_deletes_requests_whoever_sent_them(pool: PgPool) {
        let (ana, bia) = (person(&pool).await, person(&pool).await);
        for (by, of) in [(ana, bia), (bia, ana)] {
            // Also a declined one.
            for declined in [false, true] {
                ask_once(&pool, ana, bia).await;
                if declined {
                    let handle = list(&pool, bia).await.unwrap().received[0].handle.clone();
                    assert!(decline(&pool, bia, &handle).await.unwrap());
                }
                block(&pool, by, of).await;
                assert_eq!(count(&pool, REQUESTS).await, 0);
                safety::apply(&pool, Change::Unblock, by, of).await.unwrap();
            }
        }
    }

    #[sqlx::test]
    async fn a_mute_ends_nothing(pool: PgPool) {
        let (ana, bia) = (person(&pool).await, person(&pool).await);
        ask_once(&pool, ana, bia).await;
        ask_once(&pool, bia, ana).await;
        safety::apply(&pool, Change::Mute, ana, bia).await.unwrap();
        assert_eq!(count(&pool, FRIENDSHIPS).await, 1);
    }

    #[sqlx::test]
    async fn an_unblock_ends_nothing(pool: PgPool) {
        let (ana, bia) = (person(&pool).await, person(&pool).await);
        ask_once(&pool, ana, bia).await;
        ask_once(&pool, bia, ana).await;
        // Nobody was blocked: there is nothing to undo, and nothing to lose.
        safety::apply(&pool, Change::Unblock, ana, bia)
            .await
            .unwrap();
        assert_eq!(count(&pool, FRIENDSHIPS).await, 1);
    }

    /// The block and what it deletes are one transaction.
    #[sqlx::test]
    async fn a_block_that_cannot_end_the_friendship_is_not_stored(pool: PgPool) {
        let (ana, bia) = (person(&pool).await, person(&pool).await);
        let mut held = pool.begin().await.unwrap();
        sqlx::query("LOCK TABLE friendships IN SHARE MODE")
            .execute(&mut *held)
            .await
            .unwrap();
        let blocked = safety::apply(&pool, Change::Block, ana, bia).await;
        held.rollback().await.unwrap();
        assert!(blocked.is_err());
        assert_eq!(count(&pool, "SELECT count(*) FROM blocks").await, 0);
    }

    /// A block and an accept of the same pair at once: whichever is first,
    /// no friendship is left beside the block.
    #[sqlx::test]
    async fn a_block_and_an_accept_at_once_leave_no_friendship(pool: PgPool) {
        for _ in 0..10 {
            let (ana, bia) = (person(&pool).await, person(&pool).await);
            ask_once(&pool, ana, bia).await;
            let handle = list(&pool, bia).await.unwrap().received[0].handle.clone();
            // Both wait behind this lock on the two accounts.
            let mut held = pool.begin().await.unwrap();
            sqlx::query("SELECT 1 FROM accounts WHERE id IN ($1, $2) FOR UPDATE")
                .bind(ana)
                .bind(bia)
                .execute(&mut *held)
                .await
                .unwrap();
            // Book ch. 15 (interior mutability): set by the two calls while
            // the third future reads it; `join!` runs all in one task.
            let ended = Cell::new(false);
            let accepting = async {
                let answer = accept(&pool, bia, &handle).await;
                ended.set(true);
                answer
            };
            let blocking = async {
                let answer = safety::apply(&pool, Change::Block, ana, bia).await;
                ended.set(true);
                answer
            };
            let release = async {
                let waiting = "SELECT count(*) FROM pg_stat_activity
                     WHERE datname = current_database() AND wait_event_type = 'Lock'";
                while !ended.get() && count(&pool, waiting).await < 2 {
                    tokio::time::sleep(Duration::from_millis(10)).await;
                }
                assert!(!ended.get(), "one ended before both waited");
                held.rollback().await.unwrap();
            };
            let (accepted, blocked, ()) = tokio::join!(accepting, blocking, release);
            accepted.unwrap();
            blocked.unwrap();
            assert_eq!(count(&pool, FRIENDSHIPS).await, 0);
            assert_eq!(count(&pool, REQUESTS).await, 0);
        }
    }
}
