//! Invites: "come to where I am" between friends (M5 Task 8, F8 of the M5
//! plan), and "duel me" to a friend or a player of the same room (M6 Task 8).
//!
//! An invite lives in memory alone: [`INVITE_LIFE`] long, one per pair and
//! direction, and gone with a restart. This module keeps them and sends them.
//! Accepting one moves a player or starts a duel, which is the connection's
//! work (`ws`), with the plaza directory ([`Rooms::reserve`]) or the duels
//! ([`crate::duel`]).
//!
//! What a sender of a duel invite can see never tells a dismissal, a mute, a
//! block or a duel apart (ADR 027): the refusal is one and the same, and a
//! dismissed invite says nothing.

use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard};
use std::time::Duration;

use lambdaria_shared::friends::{InviteId, InviteKind, InviteRefusal};
use lambdaria_shared::protocol::DuelPlayer;
use sqlx::PgPool;
use tokio::time::Instant;

use crate::content::store::Catalog;
use crate::duel::{self, StartError, queue};
use crate::friends;
use crate::limit::ChatBuckets;
use crate::rooms::{NoWay, Notice, Rooms};

/// How long an invite can be accepted.
pub(crate) const INVITE_LIFE: Duration = Duration::from_secs(120);
/// How many invites an account may send in [`WINDOW`].
const PER_WINDOW: u32 = 10;
const WINDOW: Duration = Duration::from_secs(60);
/// How long after a dismissal the same account cannot invite that player to a
/// duel again.
const COOLDOWN: Duration = Duration::from_secs(600);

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
    /// By `(from, to, kind)`, so there is one per pair, direction and kind.
    // Book ch. 8 (maps): a tuple as the key; `insert` replaces the value.
    by_pair: HashMap<(i64, i64, InviteKind), Invite>,
    /// By `(from, to)`: until when a dismissed duel invite holds.
    declined: HashMap<(i64, i64), Instant>,
}

/// One open invite.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Invite {
    id: InviteId,
    /// The account that invites.
    pub(crate) from: i64,
    // Book ch. 10 (one shape, two kinds): both kinds are stored, expire and
    // are dismissed the same way; only this field tells what accepting does.
    pub(crate) kind: InviteKind,
    /// Sent to a friend, not to a player of the same room.
    pub(crate) by_friendship: bool,
    /// Cannot be accepted any more. It is still kept until it expires, so a
    /// dismissal of it counts and its sender sees no difference.
    withdrawn: bool,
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

    /// Stores an invite from `from` to `to`, in place of an earlier one of
    /// the same kind. An account has one duel invite out at a time: a new one
    /// withdraws the others. A duel invite sent again keeps its id, so
    /// dismissing the notice already on screen still counts.
    fn open(
        &self,
        from: i64,
        to: i64,
        kind: InviteKind,
        by_friendship: bool,
        now: Instant,
    ) -> InviteId {
        let mut open = self.lock();
        // What ran out goes now, so the map holds only what was sent in the
        // last [`INVITE_LIFE`], which the limit above bounds.
        open.by_pair.retain(|_, invite| invite.expires > now);
        let key = (from, to, kind);
        let sent_before = match kind {
            InviteKind::Come => None,
            InviteKind::Duel => open.by_pair.get(&key).map(|invite| invite.id),
        };
        let id = sent_before.unwrap_or_else(|| {
            open.last = open.last.wrapping_add(1);
            InviteId(open.last)
        });
        if kind == InviteKind::Duel {
            withdraw(&mut open, &[from]);
        }
        let invite = Invite {
            id,
            from,
            kind,
            by_friendship,
            withdrawn: false,
            expires: now + INVITE_LIFE,
        };
        open.by_pair.insert(key, invite);
        id
    }

    /// The invite `id` sent to `to`, while it can be accepted. Another
    /// account's id finds nothing.
    pub(crate) fn find(&self, id: InviteId, to: i64, now: Instant) -> Option<Invite> {
        // Book ch. 13 (iterators): `find` stops at the first match.
        self.lock()
            .by_pair
            .iter()
            .find(|((_, t, _), invite)| *t == to && invite.is(id, now) && !invite.withdrawn)
            .map(|(_, invite)| *invite)
    }

    /// Removes the invite `id` sent to `to` if it can still be accepted, and
    /// says whether it did. Of two that try, one succeeds.
    fn claim(&self, id: InviteId, to: i64, now: Instant) -> bool {
        let mut open = self.lock();
        let before = open.by_pair.len();
        open.by_pair
            .retain(|(_, t, _), invite| !(*t == to && invite.is(id, now) && !invite.withdrawn));
        open.by_pair.len() < before
    }

    /// `to` puts the invite `id` away. A duel invite's sender then waits
    /// [`COOLDOWN`] before inviting `to` to a duel again, and is not told.
    pub(crate) fn dismiss(&self, id: InviteId, to: i64, now: Instant) {
        let mut open = self.lock();
        let found = open
            .by_pair
            .iter()
            .find(|((_, t, _), invite)| *t == to && invite.is(id, now))
            .map(|(key, _)| *key);
        let Some(key @ (from, _, kind)) = found else {
            return;
        };
        open.by_pair.remove(&key);
        // Book ch. 6 (`match`): each kind says what its dismissal means.
        match kind {
            InviteKind::Come => {}
            InviteKind::Duel => {
                open.declined.retain(|_, until| *until > now);
                open.declined.insert((from, to), now + COOLDOWN);
            }
        }
    }

    /// Whether `to` dismissed a duel invite of `from` not long ago.
    fn declined_recently(&self, from: i64, to: i64, now: Instant) -> bool {
        self.lock()
            .declined
            .get(&(from, to))
            .is_some_and(|until| *until > now)
    }

    /// The duel invites these accounts sent can no longer be accepted: they
    /// are in a duel, or busy with a lesson, a boss fight or a boss group.
    pub(crate) fn withdraw_duels(&self, accounts: &[i64]) {
        withdraw(&mut self.lock(), accounts);
    }

    /// Forgets the invite `id` sent to `to`: it was used or dismissed.
    pub(crate) fn close(&self, id: InviteId, to: i64) {
        self.lock()
            .by_pair
            .retain(|(_, t, _), invite| !(*t == to && invite.id == id));
    }
}

impl Invite {
    /// Whether this is the invite `id` and it has not run out.
    fn is(&self, id: InviteId, now: Instant) -> bool {
        self.id == id && self.expires > now
    }
}

fn withdraw(open: &mut Open, accounts: &[i64]) {
    for invite in open.by_pair.values_mut() {
        if invite.kind == InviteKind::Duel && accounts.contains(&invite.from) {
            invite.withdrawn = true;
        }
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

/// Counts one invite of `me` against the limit per minute.
fn count(invites: &Invites, me: i64) -> Result<(), InviteRefusal> {
    invites
        .take_turn(me, Instant::now())
        .map_err(|retry_after_secs| InviteRefusal::SlowDown { retry_after_secs })
}

/// What a duel invite from `from` to `to` is checked for, when it is sent and
/// again when it is accepted: two accounts, neither hiding the other, neither
/// in a duel, `to` not in a boss group (ADR 062), and topics enough in common.
/// Returns how `from` looks to `to`.
pub(crate) async fn judge(
    rooms: &Rooms,
    pool: &PgPool,
    catalog: Option<&Catalog>,
    from: i64,
    to: i64,
) -> Result<DuelPlayer, InviteRefusal> {
    let Some(catalog) = catalog else {
        return Err(InviteRefusal::NotAvailable);
    };
    let turns = rooms.friend_turns();
    let (hidden, player) = {
        // One of the friendship turns at the database, as in [`send`].
        let _turn = turns.acquire().await;
        let hidden = queue::hidden_between(pool, [from, to]).await;
        let player = duel::may_duel(pool, catalog, [from, to]).await;
        (hidden, player)
    };
    // What cannot be read counts as hidden.
    let hidden = hidden.unwrap_or_else(|error| {
        tracing::error!("{error}");
        true
    });
    // Looked at after the reads, so a duel that began meanwhile counts. These
    // come before the topics: "too few topics" must not tell that there is no
    // mute or block (ADR 027). A sender in a boss group is stopped elsewhere:
    // their connection sends no invite then, and [`claim_duel`] takes none.
    let duels = rooms.duels();
    let taken = duels.contains(from) || duels.contains(to) || rooms.groups().has_account(to);
    if hidden || taken {
        return Err(InviteRefusal::NotAvailable);
    }
    // Book ch. 6 (`match`): one error keeps its own text, the rest are one.
    player.map_err(|error| match error {
        StartError::TooFewTopics => InviteRefusal::TooFewTopics,
        _ => InviteRefusal::NotAvailable,
    })
}

/// Claims the duel invite `id` that `from` sent to `to`, unless `from` is in a
/// boss group or entering one. Their account counts in the group before their
/// invites are withdrawn, so this last look closes the gap between the two.
pub(crate) fn claim_duel(rooms: &Rooms, id: InviteId, [from, to]: [i64; 2], now: Instant) -> bool {
    !rooms.groups().has_account(from) && rooms.invites().claim(id, to, now)
}

/// [`judge`] for an invite about to be sent, with the wait after a dismissal.
async fn judge_new(
    rooms: &Rooms,
    pool: &PgPool,
    catalog: Option<&Catalog>,
    me: i64,
    other: i64,
) -> Result<DuelPlayer, InviteRefusal> {
    let judged = judge(rooms, pool, catalog, me, other).await;
    if rooms.invites().declined_recently(me, other, Instant::now()) {
        return Err(InviteRefusal::NotAvailable);
    }
    judged
}

/// Account `me` invites the friend under `handle`: a friend who is online and
/// not blocked either way; for a duel, [`judge`] has a say too. The friend's
/// connection is told. Returns the friendship's handle.
///
/// Every call counts against the limit, whatever becomes of it.
pub(crate) async fn send(
    rooms: &Rooms,
    pool: &PgPool,
    catalog: Option<&Catalog>,
    me: i64,
    handle: &str,
    kind: InviteKind,
) -> Result<String, InviteRefusal> {
    let invites = rooms.invites();
    count(invites, me)?;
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
    match kind {
        InviteKind::Come => {}
        InviteKind::Duel => {
            judge_new(rooms, pool, catalog, me, friend).await?;
        }
    }
    let invite = invites.open(me, friend, kind, true, Instant::now());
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

/// Account `me` invites `target`, the account behind a player of its room, to
/// a duel. `None` is a player who is a guest or is not in the room.
///
/// Every call counts against the same limit as [`send`].
pub(crate) async fn challenge(
    rooms: &Rooms,
    pool: &PgPool,
    catalog: Option<&Catalog>,
    me: i64,
    target: Option<i64>,
) -> Result<(), InviteRefusal> {
    let invites = rooms.invites();
    count(invites, me)?;
    let other = target
        .filter(|other| *other != me)
        .ok_or(InviteRefusal::NotAvailable)?;
    let from = judge_new(rooms, pool, catalog, me, other).await?;
    let invite = invites.open(me, other, InviteKind::Duel, false, Instant::now());
    if !rooms.notify(other, Notice::Challenged { invite, from }) {
        invites.close(invite, other);
        return Err(InviteRefusal::NotAvailable);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use lambdaria_shared::content::Lang;
    use lambdaria_shared::progress::Progress;
    use lambdaria_shared::protocol::{BossId, PlayerId};
    use tokio::sync::mpsc;

    use super::*;
    use crate::Settings;
    use crate::group::fight::FightSetup;
    use crate::group::{GroupLink, Newcomer};
    use crate::safety::Who;

    const ANA: i64 = 1;
    const BIA: i64 = 2;
    const CAIO: i64 = 3;

    #[test]
    fn an_invite_lasts_two_minutes() {
        let invites = Invites::default();
        let now = Instant::now();
        let id = invites.open(ANA, BIA, InviteKind::Come, true, now);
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
        let first = invites.open(ANA, BIA, InviteKind::Come, true, now);
        let back = invites.open(BIA, ANA, InviteKind::Come, true, now);
        let other = invites.open(CAIO, BIA, InviteKind::Come, true, now);
        let second = invites.open(ANA, BIA, InviteKind::Come, true, now);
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
        let id = invites.open(ANA, BIA, InviteKind::Come, true, now);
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
        invites.open(ANA, BIA, InviteKind::Come, true, now);
        invites.open(ANA, CAIO, InviteKind::Come, true, now + INVITE_LIFE);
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

    /// A dismissal holds duel invites of that pair and direction for ten
    /// minutes; "come" invites are not held.
    #[test]
    fn a_dismissed_duel_invite_holds_for_ten_minutes() {
        let invites = Invites::default();
        let now = Instant::now();
        let come = invites.open(ANA, CAIO, InviteKind::Come, true, now);
        invites.dismiss(come, CAIO, now);
        assert!(!invites.declined_recently(ANA, CAIO, now));
        let id = invites.open(ANA, BIA, InviteKind::Duel, true, now);
        invites.dismiss(id, CAIO, now);
        assert!(!invites.declined_recently(ANA, BIA, now));
        invites.dismiss(id, BIA, now);
        assert!(invites.find(id, BIA, now).is_none());
        assert!(!invites.declined_recently(BIA, ANA, now));
        let just_before = now + COOLDOWN - Duration::from_millis(1);
        assert!(invites.declined_recently(ANA, BIA, just_before));
        assert!(!invites.declined_recently(ANA, BIA, now + COOLDOWN));
    }

    /// One duel invite out at a time; the one withdrawn can still be
    /// dismissed, and the dismissal counts.
    #[test]
    fn a_new_duel_invite_withdraws_the_one_before() {
        let invites = Invites::default();
        let now = Instant::now();
        let first = invites.open(ANA, BIA, InviteKind::Duel, false, now);
        let second = invites.open(ANA, CAIO, InviteKind::Duel, false, now);
        assert!(invites.find(first, BIA, now).is_none());
        assert!(!invites.claim(first, BIA, now));
        assert!(invites.find(second, CAIO, now).is_some());
        invites.dismiss(first, BIA, now);
        assert!(invites.declined_recently(ANA, BIA, now));
    }

    /// Neither a new "come" invite nor the same duel invite sent again makes
    /// a dismissal of the notice already shown get lost.
    #[test]
    fn a_dismissal_counts_after_a_later_invite_of_the_same_pair() {
        let invites = Invites::default();
        let now = Instant::now();
        let id = invites.open(ANA, BIA, InviteKind::Duel, true, now);
        invites.open(ANA, BIA, InviteKind::Come, true, now);
        assert_eq!(invites.open(ANA, BIA, InviteKind::Duel, true, now), id);
        invites.dismiss(id, BIA, now);
        assert!(invites.declined_recently(ANA, BIA, now));
    }

    #[test]
    fn a_duel_invite_is_claimed_once_and_not_after_it_is_withdrawn() {
        let invites = Invites::default();
        let now = Instant::now();
        let id = invites.open(ANA, BIA, InviteKind::Duel, true, now);
        assert!(!invites.claim(id, CAIO, now));
        assert!(!invites.claim(id, BIA, now + INVITE_LIFE));
        assert!(invites.claim(id, BIA, now));
        assert!(!invites.claim(id, BIA, now));
        let come = invites.open(ANA, CAIO, InviteKind::Come, true, now);
        let again = invites.open(ANA, BIA, InviteKind::Duel, true, now);
        invites.withdraw_duels(&[ANA]);
        assert!(!invites.claim(again, BIA, now));
        assert!(invites.find(come, CAIO, now).is_some());
    }

    /// The sender enters a boss group, and their invites are not withdrawn
    /// yet: the invite is not taken, and it is not used up either.
    #[tokio::test]
    async fn a_duel_invite_is_not_claimed_while_its_sender_is_in_a_group() {
        let rooms = Rooms::new(Settings::default());
        let now = Instant::now();
        let id = rooms.invites().open(ANA, BIA, InviteKind::Duel, true, now);
        let (arena, _room) = mpsc::unbounded_channel();
        let ana = Newcomer {
            id: PlayerId(1),
            name: crate::guest::name(),
            look: crate::guest::look(),
            who: Who::Account(ANA),
            hides: HashSet::new(),
            progress: Progress::default(),
            track: None,
        };
        // No fight starts here.
        let setup = FightSetup {
            catalog: None,
            lang: Lang::Pt,
            turn: INVITE_LIFE,
            result: INVITE_LIFE,
        };
        let mut link = GroupLink::new(rooms.groups());
        link.open(BossId::new("jvm-golem").unwrap(), &arena, ana, setup)
            .unwrap();
        assert!(!claim_duel(&rooms, id, [ANA, BIA], now));
        link.leave();
        assert!(claim_duel(&rooms, id, [ANA, BIA], now));
    }
}
