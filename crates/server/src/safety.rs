//! Mute and block (ADR 027): who a player does not hear, stored per
//! account, and the watchers that tell every live connection of an
//! account when that changes.
//!
//! The room filters on delivery (`room::Member::hides`); this module only
//! knows who is hidden. Like the chat store, it is called by connections,
//! never by a room (ADR 010).

use std::collections::{HashMap, HashSet};
use std::fmt;
use std::sync::Mutex;

use lambdaria_shared::protocol::PlayerId;
use sqlx::PgPool;
use tokio::sync::mpsc;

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
pub(crate) async fn hidden_for(pool: &PgPool, account: i64) -> Result<HashSet<Who>, SafetyError> {
    let rows: Vec<(i64,)> = sqlx::query_as(
        "SELECT muted_id FROM mutes WHERE muter_id = $1
         UNION SELECT blocked_id FROM blocks WHERE blocker_id = $1
         UNION SELECT blocker_id FROM blocks WHERE blocked_id = $1",
    )
    .bind(account)
    .fetch_all(pool)
    .await?;
    // Book ch. 13 (iterators): `map` then `collect` builds the set straight
    // from the rows.
    Ok(rows.into_iter().map(|(id,)| Who::Account(id)).collect())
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
/// is the same as once.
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
    sqlx::query(sql).bind(by).bind(of).execute(pool).await?;
    Ok(())
}

/// The live connections of each account, so a change made on one device
/// (or a block by someone else) reaches every tab of the accounts
/// involved.
#[derive(Debug, Default)]
pub(crate) struct Watchers {
    /// Book ch. 16 (Mutex): connections come and go on many threads; the
    /// lock is never held across an `.await`, so a plain `std` mutex is
    /// enough.
    by_account: Mutex<HashMap<i64, Vec<mpsc::Sender<()>>>>,
}

impl Watchers {
    /// Registers a connection of `account`. The receiver gets a `()` when
    /// that account's mutes or blocks change; the connection then reads
    /// them again.
    pub(crate) fn watch(&self, account: i64) -> mpsc::Receiver<()> {
        // Book ch. 16 (message passing): capacity 1 is enough. A full
        // channel already has a reload waiting, and one reload reads every
        // change made so far.
        let (tx, rx) = mpsc::channel(1);
        let mut map = self.by_account.lock().unwrap_or_else(|e| e.into_inner());
        let senders = map.entry(account).or_default();
        // Forget connections that have ended.
        senders.retain(|s| !s.is_closed());
        senders.push(tx);
        rx
    }

    /// Tells every live connection of `account` to read its list again.
    pub(crate) fn changed(&self, account: i64) {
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

    #[tokio::test]
    async fn ended_connections_are_forgotten() {
        let watchers = Watchers::default();
        drop(watchers.watch(1));
        watchers.changed(1);
        assert!(watchers.by_account.lock().unwrap().is_empty());
    }
}
