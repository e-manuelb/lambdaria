//! Who is online and where, for friends only (M5, ADR 055 F7), and which
//! lesson they are in, if others may see it (M7). It lives in
//! memory alone: nothing here is stored, logged or exported, and the server
//! forgets it when it stops.
//!
//! An account is shown in the room its newest connection is in. When that
//! connection ends, the account stays there for [`QUIET_RECONNECT`], so a
//! reload does not blink. A connection that loses its network without closing
//! is only seen to have ended after `Settings::idle_timeout`, so a phone may
//! look online for up to 120 s after it went away, plus the quiet period.
//!
//! This registry does not know who is friends with whom. It tells a
//! connection the places of the accounts that connection asks about, and the
//! only caller, `friend_link.rs`, asks about the friends it just read from
//! the database.

use std::collections::{HashMap, HashSet};
use std::fmt;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};

use lambdaria_shared::protocol::{MasterId, RoomName};
use tokio::sync::mpsc;
use tokio::time::Instant;

use crate::rooms::QUIET_RECONNECT;

/// Every account online, and who wants to hear when one of them moves.
// Book ch. 16 (shared state): one plain `std` mutex for all of it, so a
// change and the news of it cannot be separated. Nothing awaits while
// holding it.
#[derive(Default)]
pub(crate) struct Presence {
    inner: Mutex<Inner>,
    next_watcher: AtomicU64,
}

// By hand, so that no `{:?}` anywhere can write who is where to a log.
impl fmt::Debug for Presence {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Presence").finish_non_exhaustive()
    }
}

// Book ch. 8 (maps): three of them, each found by the key its caller has.
#[derive(Default)]
struct Inner {
    online: HashMap<i64, Online>,
    /// Each watching connection, by its number.
    watchers: HashMap<u64, Watcher>,
    /// The other way round: who watches each account.
    watched_by: HashMap<i64, HashSet<u64>>,
}

struct Online {
    /// The seat (`rooms::Seat`) of the connection shown: only that one may
    /// move the account or take it away.
    seat: u64,
    shown: Shown,
}

/// What a friend is shown about an account online.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Shown {
    pub(crate) room: RoomName,
    /// The master of the lesson circle the connection is in: `None` out of
    /// a lesson, and for who studies on their own.
    pub(crate) studying: Option<MasterId>,
}

struct Watcher {
    news: mpsc::Sender<()>,
    accounts: Vec<i64>,
}

/// One connection's registration. Dropping it ends the watching.
pub(crate) struct Watch {
    pub(crate) id: u64,
    presence: Arc<Presence>,
}

// Book ch. 15 (Drop): however the connection ends, it is forgotten.
impl Drop for Watch {
    fn drop(&mut self) {
        let mut inner = self.presence.lock();
        inner.unwatch(self.id);
        inner.watchers.remove(&self.id);
    }
}

impl Inner {
    /// Takes watcher `id` off the accounts it watches.
    fn unwatch(&mut self, id: u64) {
        let Some(watcher) = self.watchers.get_mut(&id) else {
            return;
        };
        // Book ch. 8 (vectors): `take` moves the list out and leaves an
        // empty one, so `watched_by` can be changed while walking it.
        for account in std::mem::take(&mut watcher.accounts) {
            if let Some(ids) = self.watched_by.get_mut(&account) {
                ids.remove(&id);
                if ids.is_empty() {
                    self.watched_by.remove(&account);
                }
            }
        }
    }

    /// Tells whoever watches `account` to look again.
    fn tell(&self, account: i64) {
        for id in self.watched_by.get(&account).into_iter().flatten() {
            if let Some(watcher) = self.watchers.get(id) {
                // Book ch. 16 (message passing): the channel holds one
                // message. A full one already says "look again", so many
                // moves become one look and this never waits.
                let _ = watcher.news.try_send(());
            }
        }
    }
}

impl Presence {
    fn lock(&self) -> MutexGuard<'_, Inner> {
        // Book ch. 9 (errors): a poisoned lock still holds consistent maps.
        self.inner.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// The connection with seat `seat` joined the world in `room`. The
    /// caller makes sure it still holds the account's seat.
    pub(crate) fn enter(&self, account: i64, seat: u64, room: RoomName) {
        let mut inner = self.lock();
        // A connection that just joined is in no lesson yet.
        let shown = Shown {
            room,
            studying: None,
        };
        let before = inner.online.insert(
            account,
            Online {
                seat,
                shown: shown.clone(),
            },
        );
        // Back in the same room, as after a reload: nothing changed.
        if before.is_none_or(|online| online.shown != shown) {
            inner.tell(account);
        }
    }

    /// The connection with seat `seat` went to `room`. An older connection
    /// of the account moves nothing.
    pub(crate) fn moved(&self, account: i64, seat: u64, room: RoomName) {
        let mut inner = self.lock();
        let Some(online) = inner.online.get_mut(&account) else {
            return;
        };
        if online.seat == seat && online.shown.room != room {
            online.shown.room = room;
            inner.tell(account);
        }
    }

    /// The connection with seat `seat` is now seen studying `master`, or,
    /// with `None`, nothing. As with [`Presence::moved`], an older
    /// connection of the account changes nothing.
    pub(crate) fn studying(&self, account: i64, seat: u64, master: Option<MasterId>) {
        let mut inner = self.lock();
        let Some(online) = inner.online.get_mut(&account) else {
            return;
        };
        if online.seat == seat && online.shown.studying != master {
            online.shown.studying = master;
            inner.tell(account);
        }
    }

    /// The room of the account whose connection has seat `seat`, or `None`
    /// if that connection is not the one shown.
    pub(crate) fn room_of(&self, account: i64, seat: u64) -> Option<RoomName> {
        let inner = self.lock();
        let online = inner.online.get(&account)?;
        (online.seat == seat).then(|| online.shown.room.clone())
    }

    /// The connection with seat `seat` ended. The account goes offline after
    /// [`QUIET_RECONNECT`], unless a newer connection joined meanwhile.
    pub(crate) fn leave(self: &Arc<Self>, account: i64, seat: u64) {
        // The lesson ends with the connection, with no quiet period: only
        // the room waits for a reload.
        self.studying(account, seat, None);
        let shown = self
            .lock()
            .online
            .get(&account)
            .is_some_and(|online| online.seat == seat);
        if !shown {
            return;
        }
        // Taken now, not when the task first runs.
        let until = Instant::now() + QUIET_RECONNECT;
        // Book ch. 16 (Arc): the task outlives the connection, so it gets a
        // handle of its own. Book ch. 17 (time): it only sleeps.
        let presence = Arc::clone(self);
        tokio::spawn(async move {
            tokio::time::sleep_until(until).await;
            presence.expire(account, seat);
        });
    }

    /// The end of the quiet period of seat `seat`.
    fn expire(&self, account: i64, seat: u64) {
        let mut inner = self.lock();
        // A newer connection has another seat number, so a late timer of an
        // older one changes nothing.
        if inner.online.get(&account).is_some_and(|o| o.seat == seat) {
            inner.online.remove(&account);
            inner.tell(account);
        }
    }

    /// The account is gone at once, as when it is deleted.
    pub(crate) fn remove(&self, account: i64) {
        let mut inner = self.lock();
        if inner.online.remove(&account).is_some() {
            inner.tell(account);
        }
    }

    /// Registers a connection that watches. The receiver gets a `()` when
    /// one of the accounts it last looked at moves.
    pub(crate) fn watch(self: &Arc<Self>) -> (Watch, mpsc::Receiver<()>) {
        let (news, moves) = mpsc::channel(1);
        let id = self.next_watcher.fetch_add(1, Ordering::Relaxed);
        let accounts = Vec::new();
        self.lock().watchers.insert(id, Watcher { news, accounts });
        let presence = Arc::clone(self);
        (Watch { id, presence }, moves)
    }

    /// Where those of `accounts` that are online are, and from now on
    /// watcher `id` hears of their moves, and of nobody else's. One lock for
    /// both, so no move falls between them.
    pub(crate) fn look(&self, id: u64, accounts: &[i64]) -> HashMap<i64, Shown> {
        let mut inner = self.lock();
        inner.unwatch(id);
        // A read still running after its connection ended registers nothing.
        if let Some(watcher) = inner.watchers.get_mut(&id) {
            watcher.accounts = accounts.to_vec();
            for &account in accounts {
                inner.watched_by.entry(account).or_default().insert(id);
            }
        }
        // Book ch. 13 (iterators): `filter_map` keeps those online.
        accounts
            .iter()
            .filter_map(|id| Some((*id, inner.online.get(id)?.shown.clone())))
            .collect()
    }
}
