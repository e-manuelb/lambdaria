//! Invites between friends (M5 Task 8, F8 of the M5 plan): "come to where I am".
//!
//! An invite lives in memory alone: [`INVITE_LIFE`] long, one per pair and
//! direction, and gone with a restart. This module keeps them and sends them.
//! Accepting one moves a player, which is the connection's work (`ws`) and
//! the plaza directory's ([`Rooms::reserve`]).

use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard};
use std::time::Duration;

use lambdaria_shared::friends::{InviteId, InviteKind, InviteRefusal};
use sqlx::PgPool;
use tokio::time::Instant;

use crate::friends;
use crate::limit::ChatBuckets;
use crate::rooms::{NoWay, Notice, Rooms};

/// How long an invite can be accepted.
pub(crate) const INVITE_LIFE: Duration = Duration::from_secs(120);
/// How many invites an account may send in [`WINDOW`].
const PER_WINDOW: u32 = 10;
const WINDOW: Duration = Duration::from_secs(60);

/// The open invites of the whole server.
#[derive(Debug)]
pub(crate) struct Invites {
    /// Counts the invites each account sends, over all of its connections.
    limit: ChatBuckets,
    /// Book ch. 16 (Mutex): many connections share the map. A plain `std`
    /// mutex, locked only inside the short methods below, never across an
    /// `.await`.
    open: Mutex<Open>,
}

impl Default for Invites {
    fn default() -> Self {
        Invites {
            limit: ChatBuckets::new(PER_WINDOW, WINDOW),
            open: Mutex::default(),
        }
    }
}

#[derive(Debug, Default)]
struct Open {
    /// The id of the newest invite.
    last: u32,
    /// By `(from, to)`, so there is one per pair and direction.
    // Book ch. 8 (maps): a tuple as the key; `insert` replaces the value.
    by_pair: HashMap<(i64, i64), Invite>,
}

/// One open invite.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Invite {
    id: InviteId,
    /// The account that invites.
    pub(crate) from: i64,
    pub(crate) kind: InviteKind,
    expires: Instant,
}

impl Invites {
    fn lock(&self) -> MutexGuard<'_, Open> {
        self.open.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Counts one invite of `account`, or says how many seconds to wait.
    fn take_turn(&self, account: i64, now: Instant) -> Result<(), u32> {
        self.limit
            .take(account, now)
            // Rounded up, so a retry at that time goes through.
            .map_err(|wait| wait.as_secs_f64().ceil() as u32)
    }

    /// Stores an invite from `from` to `to`, in place of an earlier one.
    fn open(&self, from: i64, to: i64, kind: InviteKind, now: Instant) -> InviteId {
        let mut open = self.lock();
        // What ran out goes now, so the map holds only what was sent in the
        // last [`INVITE_LIFE`], which the limit above bounds.
        open.by_pair.retain(|_, invite| invite.expires > now);
        open.last = open.last.wrapping_add(1);
        let id = InviteId(open.last);
        let invite = Invite {
            id,
            from,
            kind,
            expires: now + INVITE_LIFE,
        };
        open.by_pair.insert((from, to), invite);
        id
    }

    /// The invite `id` sent to `to`, while it lasts. Another account's id
    /// finds nothing.
    pub(crate) fn find(&self, id: InviteId, to: i64, now: Instant) -> Option<Invite> {
        // Book ch. 13 (iterators): `find` stops at the first match.
        self.lock()
            .by_pair
            .iter()
            .find(|((_, t), invite)| *t == to && invite.id == id && invite.expires > now)
            .map(|(_, invite)| *invite)
    }

    /// Forgets the invite `id` sent to `to`: it was used or dismissed.
    pub(crate) fn close(&self, id: InviteId, to: i64) {
        self.lock()
            .by_pair
            .retain(|(_, t), invite| !(*t == to && invite.id == id));
    }
}

// Book ch. 10 (traits): `From` turns the directory's answer into the
// player's, so `?` does it.
impl From<NoWay> for InviteRefusal {
    fn from(no: NoWay) -> Self {
        match no {
            NoWay::Offline => InviteRefusal::FriendOffline,
            NoWay::Full => InviteRefusal::PlaceFull,
            NoWay::Barred(barred) => InviteRefusal::Locked { barred },
        }
    }
}

/// Account `me` invites the friend under `handle`: a friend who is online and
/// not blocked either way. The friend's connection is told. Returns the
/// friendship's handle.
///
/// Every call counts against the limit, whatever becomes of it.
pub(crate) async fn send(
    rooms: &Rooms,
    pool: &PgPool,
    me: i64,
    handle: &str,
    kind: InviteKind,
) -> Result<String, InviteRefusal> {
    let invites = rooms.invites();
    invites
        .take_turn(me, Instant::now())
        .map_err(|retry_after_secs| InviteRefusal::SlowDown { retry_after_secs })?;
    let turns = rooms.friend_turns();
    let found = {
        // Book ch. 16 (Semaphore): the invites take the same few turns at
        // the database as the friendships; the permit is given back at the
        // end of this block. `acquire` fails only on a closed semaphore,
        // and this one is never closed.
        let _turn = turns.acquire().await;
        friends::invitee(pool, me, handle).await
    };
    let (friend, handle) = match found {
        Ok(Some(found)) => found,
        Ok(None) => return Err(InviteRefusal::NotAvailable),
        // The error names the failure only, never who.
        Err(error) => {
            tracing::error!("{error}");
            return Err(InviteRefusal::NotAvailable);
        }
    };
    if rooms.whereabouts(friend).is_none() {
        return Err(InviteRefusal::FriendOffline);
    }
    let invite = invites.open(me, friend, kind, Instant::now());
    // Book ch. 16 (message passing): the notice goes to the friend's own
    // connection, not through the room's bounded outbox, so it never makes a
    // slow player look slower.
    let told = rooms.notify(
        friend,
        Notice::Invited {
            invite,
            handle: handle.clone(),
            kind,
        },
    );
    if !told {
        invites.close(invite, friend);
        return Err(InviteRefusal::FriendOffline);
    }
    Ok(handle)
}

#[cfg(test)]
mod tests {
    use super::*;

    const ANA: i64 = 1;
    const BIA: i64 = 2;
    const CAIO: i64 = 3;

    #[test]
    fn an_invite_lasts_two_minutes() {
        let invites = Invites::default();
        let now = Instant::now();
        let id = invites.open(ANA, BIA, InviteKind::Come, now);
        let just_before = now + INVITE_LIFE - Duration::from_millis(1);
        assert_eq!(
            invites.find(id, BIA, just_before).map(|i| i.from),
            Some(ANA)
        );
        assert!(invites.find(id, BIA, now + INVITE_LIFE).is_none());
    }

    /// One per pair and direction: a new one replaces the old, the other
    /// direction and another sender stay.
    #[test]
    fn one_invite_per_pair_and_direction() {
        let invites = Invites::default();
        let now = Instant::now();
        let first = invites.open(ANA, BIA, InviteKind::Come, now);
        let back = invites.open(BIA, ANA, InviteKind::Come, now);
        let other = invites.open(CAIO, BIA, InviteKind::Come, now);
        let second = invites.open(ANA, BIA, InviteKind::Come, now);
        assert!(invites.find(first, BIA, now).is_none());
        for (id, to) in [(second, BIA), (back, ANA), (other, BIA)] {
            assert!(invites.find(id, to, now).is_some());
        }
        assert_eq!(invites.lock().by_pair.len(), 3);
    }

    /// Only the one invited can use or dismiss an invite.
    #[test]
    fn an_invite_answers_only_to_its_recipient() {
        let invites = Invites::default();
        let now = Instant::now();
        let id = invites.open(ANA, BIA, InviteKind::Come, now);
        assert!(invites.find(id, CAIO, now).is_none());
        invites.close(id, CAIO);
        assert!(invites.find(id, BIA, now).is_some());
        invites.close(id, BIA);
        assert!(invites.find(id, BIA, now).is_none());
    }

    #[test]
    fn expired_invites_are_not_kept() {
        let invites = Invites::default();
        let now = Instant::now();
        invites.open(ANA, BIA, InviteKind::Come, now);
        invites.open(ANA, CAIO, InviteKind::Come, now + INVITE_LIFE);
        assert_eq!(invites.lock().by_pair.len(), 1);
    }

    #[test]
    fn ten_a_minute_per_account() {
        let invites = Invites::default();
        let now = Instant::now();
        for _ in 0..PER_WINDOW {
            assert_eq!(invites.take_turn(ANA, now), Ok(()));
        }
        assert_eq!(invites.take_turn(ANA, now), Err(6));
        assert_eq!(invites.take_turn(BIA, now), Ok(()));
        assert_eq!(invites.take_turn(ANA, now + Duration::from_secs(6)), Ok(()));
    }
}
