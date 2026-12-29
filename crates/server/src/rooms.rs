//! The plaza directory: which plaza instances exist and how full they are.
//! A new guest goes to the first plaza of their language with room, or
//! opens the next one (spec 6.2: at most 50 per plaza). Each language
//! numbers its own plazas, so there is a Portuguese and an English
//! "Plaza 2" (ADR 021).
//!
//! Each plaza has its own interiors (ADR 020): Plaza 2's study room is
//! "Study room 2", a room task of its own, opened when the first guest goes
//! in. The cap counts a plaza together with its interiors, so a guest who
//! comes back out always fits. Islands and their arenas are rooms of a
//! plaza in the same way (ADR 040): Plaza 2's JVM island is its own room,
//! opened by the first boat from Plaza 2, and dropped with Plaza 2.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::sync::atomic::{AtomicU32, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use lambdaria_shared::content::IslandRef;
use lambdaria_shared::friends::{InviteId, InviteKind};
use lambdaria_shared::map::{DUEL_ARENA, Map, PLAZA, STUDY_ROOM, TilePos};
use lambdaria_shared::protocol::{
    DuelPlayer, Lang, Look, MasterId, MessageId, PlayerId, RoomKind, RoomName, ServerMsg,
};
use lambdaria_shared::world::{Barred, Place, map_of};
use tokio::sync::{Semaphore, mpsc, oneshot};

use crate::circle::Circles;
use crate::duel::Duels;
use crate::group::Groups;
use crate::invites::Invites;
use crate::presence::Presence;
use crate::room::{self, Command, Destination, DoorRefused, Exit};
use crate::safety::Who;
use crate::{Settings, guest};

/// Every plaza instance, shared by all connections.
#[derive(Debug)]
pub struct Rooms {
    settings: Settings,
    /// The next guest id. Book ch. 16 (shared state): an atomic number can
    /// be updated from many threads at once without a lock.
    next_id: AtomicU32,
    /// Book ch. 16 (Mutex): one connection at a time changes the list. It
    /// is a plain `std` mutex because nothing awaits while holding it.
    plazas: Mutex<HashMap<PlazaKey, Plaza>>,
    /// The one live connection of each account (ADR 039), to close it
    /// when another takes its place or the account is deleted (ADR 028).
    seats: Mutex<Seats>,
    /// The next seat number, so a connection only ever frees its own seat.
    next_seat: AtomicU64,
    /// Whose turn it is to read an account's sanctions again
    /// ([`CHECKS_AT_ONCE`]). Shared by every connection of the server.
    check_turns: Arc<Semaphore>,
    /// The duels going on, found by account (ADR 057).
    duels: Duels,
    /// Whose turn it is to work on friendships ([`FRIEND_TURNS`]). Shared by
    /// every connection of the server.
    friend_turns: Arc<Semaphore>,
    /// The lesson circles (M7), apart from the rooms: they cross plazas.
    circles: Arc<Circles>,
    /// Which room each account is in, for its friends (ADR 055 F7).
    presence: Arc<Presence>,
    /// The open invites (M5), in memory only.
    invites: Invites,
    /// The boss groups of every arena, in memory only (ADR 062).
    groups: Arc<Groups>,
}

/// How many checks of sanctions read the database at the same time, over the
/// whole server: the periodic ones (`Settings::sanctions_check`) and those at
/// the end of a mute or of a new account's wait. Far fewer than the pool has
/// connections (`db.rs`), so however slow the checks are, the rest stays free
/// for messages and joins.
pub(crate) const CHECKS_AT_ONCE: usize = 2;

/// How many reads and actions of friendship use the database at the same time,
/// over the whole server, for the same reason: after a deploy every account
/// connects at once, and each asks for its lists.
pub(crate) const FRIEND_TURNS: usize = 2;

/// How long after an account's last connection ended a new one counts as
/// a reconnect rather than an arrival: the chat does not announce it
/// (board rows 427, 428).
pub const QUIET_RECONNECT: Duration = Duration::from_secs(30);

/// Whether the chat announces a new connection of an account: only a real
/// arrival, with no live connection to take over (`live`) and none that
/// ended within [`QUIET_RECONNECT`] of `now` (`last_leave`). A takeover or
/// a quick reconnect is the same player coming back.
// Book ch. 17 (async and time): `tokio::time::Instant` instead of the
// standard one, so a test can pause Tokio's clock and move it forward.
pub fn announces_arrival(
    live: bool,
    last_leave: Option<tokio::time::Instant>,
    now: tokio::time::Instant,
) -> bool {
    // Book ch. 6 (Option): `is_none_or` is true for `None` (never left, or
    // long enough ago to be forgotten) and otherwise asks the closure.
    !live && last_leave.is_none_or(|left| now.saturating_duration_since(left) > QUIET_RECONNECT)
}

/// Why the server ends a connection of an account by itself.
// Book ch. 6 (enums): the connection matches on it to pick its close code
// and reason.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ended {
    /// The account was deleted (ADR 028).
    Deleted,
    /// A newer connection of the account took this one's place (ADR 039).
    Replaced,
    /// The account is under a ban (M9 Task 6). The connection finds it in
    /// the database, at its join or after a [`Notice::Sanctions`]. The seats
    /// keep no mark of it, unlike a deletion: once the ban is over, the
    /// account just plays again.
    Banned,
    /// A moderator reset the account's name (M9 Task 15). The client comes
    /// back at once, and joins under the new name.
    Renamed,
}

/// News for the connection holding an account's seat, from outside it
/// (an HTTP request), sent with [`Rooms::notify`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Notice {
    /// `POST /me/progress/claim` merged a guest's receipts (ADR 031): the
    /// connection reads its progress again and sends it, then one
    /// `IslandOpened` per island in `opened`.
    Claimed { opened: BTreeSet<IslandRef> },
    /// A moderator gave the account a sanction, or lifted one (M9 Task 5):
    /// the connection reads its sanctions again, and a ban ends it. The
    /// notice carries none of them, so what counts is always what the
    /// database says.
    Sanctions,
    /// A friend sent this account an invite (M5): the connection shows it.
    Invited {
        invite: InviteId,
        handle: String,
        kind: InviteKind,
    },
    /// A player of the same room invited this account to a duel (M6).
    Challenged { invite: InviteId, from: DuelPlayer },
    /// A duel of the account started: the connection links to it.
    Duel,
    /// A moderator reset the account's name (M9 Task 15). A room knows each
    /// player by the name they joined with, so the connection ends, and the
    /// next one reads the name again.
    Renamed,
    /// `POST /me/look` stored a new look (ADR 060): the connection reads it
    /// and shows it to its room. No look travels in the notice, for the same
    /// reason as above.
    Look,
    /// A moderator hid this direct message, which a friend sent to the account
    /// (ADR 066): the client takes the line away.
    DirectHidden(MessageId),
}

/// Every account's seat: who plays it now, and the accounts deleted.
#[derive(Debug, Default)]
struct Seats {
    /// The live connection of each account. One per account: taking a
    /// seat tells the connection that had it to end.
    // Book ch. 8 (collections): a `HashMap` from the account id to its one
    // live connection.
    by_account: HashMap<i64, Holder>,
    /// Accounts deleted since the server started. A connection that read
    /// its session just before the deletion may take a seat just after
    /// it; it is told at once. Account ids are never reused, so the set
    /// stays right, and deletions are rare, so it stays small.
    deleted: HashSet<i64>,
    /// When each account's last connection ended, while it is younger
    /// than [`QUIET_RECONNECT`] (see [`announces_arrival`]).
    left: HashMap<i64, tokio::time::Instant>,
}

/// The connection holding an account's seat.
#[derive(Debug)]
struct Holder {
    /// Which seat: a connection frees only the seat with its own number,
    /// so an old connection ending late never frees a newer one's.
    number: u64,
    /// Tells the connection why it must end; it holds the receiver
    /// ([`Seat::ended`]).
    end: oneshot::Sender<Ended>,
    /// Sends the connection its [`Notice`]s; it holds the receiver
    /// ([`Seat::take_notices`]).
    notices: mpsc::UnboundedSender<Notice>,
}

/// An account's place in the world, held by one connection (ADR 039).
/// Dropping it frees the place, unless a newer connection took it.
#[derive(Debug)]
pub struct Seat {
    pub account: i64,
    /// Whether the chat announces this connection's arrival
    /// ([`announces_arrival`]).
    pub announce: bool,
    number: u64,
    /// Gets the reason when the server ends this connection.
    ended: Option<oneshot::Receiver<Ended>>,
    /// Gets the [`Notice`]s for this account, until the connection takes
    /// the receiver to wait on it.
    notices: Option<mpsc::UnboundedReceiver<Notice>>,
    rooms: Arc<Rooms>,
}

/// Which plaza: its language and its number in that language.
// Book ch. 8 (collections): a `HashMap` keyed by a tuple finds a plaza by
// both parts at once. A tuple is `Hash + Eq` when its parts are, which is
// why `Lang` derives them.
type PlazaKey = (Lang, u32);

#[derive(Debug)]
struct Plaza {
    inbox: mpsc::UnboundedSender<Command>,
    /// Guests in this plaza or in one of its interiors.
    members: usize,
    /// When the last member left, for dropping empty plazas above #1.
    empty_since: Option<Instant>,
    /// The interiors opened so far, each its own room task. They are
    /// dropped with the plaza.
    interiors: Vec<Interior>,
    /// The islands and arenas opened so far (ADR 040), each its own room
    /// task, dropped with the plaza like the interiors.
    // Book ch. 8 (collections): a `BTreeMap` keyed by an enum. `Place`
    // derives `Ord`, so the map keeps its rooms sorted (the island before
    // its arena) and finds one by its place in a few comparisons.
    places: BTreeMap<Place, Interior>,
}

#[derive(Debug)]
struct Interior {
    kind: RoomKind,
    inbox: mpsc::UnboundedSender<Command>,
}

/// A guest's place in a plaza, or in one of its interiors. Dropping it
/// leaves the room the guest is in.
#[derive(Debug)]
pub struct Membership {
    pub id: PlayerId,
    /// The account behind this player, or the guest (ADR 027).
    pub who: Who,
    /// The name and look the room shows, which a lesson circle shows too.
    pub name: String,
    pub look: Look,
    /// Messages from the room to this guest. It ends (`None`) when the room
    /// drops the guest for being too slow. Going through a door keeps it:
    /// the next room sends into the same queue.
    pub outbox: mpsc::Receiver<ServerMsg>,
    /// The plaza the guest counts in.
    key: PlazaKey,
    /// The plaza's inbox, which tells the directory whose cap the guest
    /// counts in, wherever they are.
    plaza: mpsc::UnboundedSender<Command>,
    /// The inbox of the room the guest is in now: the plaza, or one of its
    /// interiors.
    inbox: mpsc::UnboundedSender<Command>,
    /// The name of that room, which the chat stores with each message.
    room: RoomName,
    /// The account's seat, which tells the connection when to close
    /// (ADR 028, ADR 039). `None` for a guest.
    pub seat: Option<Seat>,
    rooms: Arc<Rooms>,
}

impl Rooms {
    pub fn new(settings: Settings) -> Rooms {
        Rooms {
            settings,
            next_id: AtomicU32::new(1),
            plazas: Mutex::new(HashMap::new()),
            seats: Mutex::default(),
            next_seat: AtomicU64::new(1),
            check_turns: Arc::new(Semaphore::new(CHECKS_AT_ONCE)),
            duels: Duels::default(),
            friend_turns: Arc::new(Semaphore::new(FRIEND_TURNS)),
            circles: Arc::default(),
            presence: Arc::default(),
            invites: Invites::default(),
            groups: Arc::default(),
        }
    }

    /// The turns of the sanctions checks: one permit each.
    pub(crate) fn check_turns(&self) -> Arc<Semaphore> {
        Arc::clone(&self.check_turns)
    }

    pub(crate) fn duels(&self) -> &Duels {
        &self.duels
    }

    /// The turns of the friendship queries: one permit each.
    pub(crate) fn friend_turns(&self) -> Arc<Semaphore> {
        Arc::clone(&self.friend_turns)
    }

    pub(crate) fn circles(&self) -> Arc<Circles> {
        Arc::clone(&self.circles)
    }

    /// Who is online and where.
    pub(crate) fn presence(&self) -> Arc<Presence> {
        Arc::clone(&self.presence)
    }

    /// The open invites (M5).
    pub(crate) fn invites(&self) -> &Invites {
        &self.invites
    }

    /// The boss groups (M8).
    pub(crate) fn groups(&self) -> Arc<Groups> {
        Arc::clone(&self.groups)
    }

    /// The room of an account that has a live connection now. `None` for one
    /// that is offline, though its friends see it online for a few seconds
    /// more (`presence`).
    // Book ch. 16 (Mutex): `seats` then `presence`, the order of
    // [`Rooms::show`].
    pub(crate) fn whereabouts(&self, account: i64) -> Option<RoomName> {
        let seats = self.seats.lock().unwrap_or_else(|e| e.into_inner());
        let number = seats.by_account.get(&account)?.number;
        self.presence.room_of(account, number)
    }

    /// The first half of an invite's move: finds where `host` is now, judges
    /// it with `may_enter`, and takes a place in that plaza if `member`
    /// does not count there yet. All under the directory's lock, so of two
    /// players after the last place only one gets it, and the answer is
    /// about one moment. `None` when `member` is in that room already.
    // Book ch. 13 (closures): `impl FnOnce` takes the caller's rule, which
    // reads the caller's own progress. It runs under the lock, so it must
    // not wait for anything.
    pub(crate) fn reserve(
        self: &Arc<Self>,
        member: &Membership,
        host: i64,
        may_enter: impl FnOnce(&Place) -> Result<(), Barred>,
    ) -> Result<Option<Reservation>, NoWay> {
        let mut plazas = self.plazas.lock().unwrap_or_else(|e| e.into_inner());
        let host_room = self.whereabouts(host).ok_or(NoWay::Offline)?;
        // Book ch. 6 (match): every kind of room says where a guest of an
        // invite arrives. The arena has its own gate, so they land on the
        // island in front of it.
        let kind = match host_room.key {
            RoomKind::Arena => RoomKind::Island,
            // An older client cannot read a `Welcome` to the Duel Arena and
            // would freeze on it, so a guest lands in the host's plaza.
            RoomKind::DuelArena => RoomKind::Plaza,
            kind @ (RoomKind::Plaza | RoomKind::StudyRoom | RoomKind::Island) => kind,
        };
        let name = RoomName {
            key: kind,
            ..host_room
        };
        if name == member.room {
            return Ok(None);
        }
        let to = Destination {
            kind,
            island: name.place.clone(),
            at: None,
        };
        // The study room is no `Place` and has no gate.
        if let Some(place) = to.place() {
            may_enter(&place).map_err(NoWay::Barred)?;
        }
        let key = (name.lang, name.n);
        let plaza = plazas
            .get_mut(&key)
            .filter(|p| !p.inbox.is_closed())
            .ok_or(NoWay::Offline)?;
        let counted = !plaza.inbox.same_channel(&member.plaza);
        if counted {
            if plaza.members >= self.settings.plaza_cap {
                return Err(NoWay::Full);
            }
            plaza.members += 1;
            plaza.empty_since = None;
        }
        Ok(Some(Reservation {
            rooms: Arc::clone(self),
            key,
            plaza: plaza.inbox.clone(),
            counted,
            to,
        }))
    }

    /// The second half: puts `member`, who left their room, into the one
    /// reserved, and only then counts them out of their old plaza.
    /// `false` if that plaza is gone, and then the connection closes.
    fn arrive(self: &Arc<Self>, member: &mut Membership, mut way: Reservation, exit: Exit) -> bool {
        if !self.enter(member, &way.plaza, exit) {
            return false;
        }
        if way.counted {
            // The place is the member's now: the guard must not give it back.
            way.counted = false;
            let old_key = std::mem::replace(&mut member.key, way.key);
            let old_plaza = std::mem::replace(&mut member.plaza, way.plaza.clone());
            self.leave(old_key, &old_plaza);
        }
        true
    }

    pub fn settings(&self) -> &Settings {
        &self.settings
    }

    /// Puts a new guest in the first plaza of `lang` with room, opening one
    /// if all are full. The room sends `Welcome` through the returned
    /// outbox.
    // Book ch. 16 (Arc): `self: &Arc<Self>` lets the membership keep its
    // own handle on the directory, to leave when it is dropped.
    pub fn join(self: &Arc<Self>, lang: Lang) -> Membership {
        self.join_as(lang, guest::name(), guest::look(), None, HashSet::new())
    }

    /// Like [`Rooms::join`], with a chosen name and look: a signed-in
    /// account's (ADR 023) instead of a random guest's. `seat` is the
    /// account's ([`Rooms::take_seat`]), `None` for a guest; `hides` is
    /// who the player does not hear (ADR 027).
    pub fn join_as(
        self: &Arc<Self>,
        lang: Lang,
        name: String,
        look: Look,
        seat: Option<Seat>,
        hides: HashSet<Who>,
    ) -> Membership {
        let id = PlayerId(self.next_id.fetch_add(1, Ordering::Relaxed));
        // Book ch. 6 (Option): `map_or` gives the guest variant when there
        // is no seat.
        let who = seat
            .as_ref()
            .map_or(Who::Guest(id), |seat| Who::Account(seat.account));
        // A guest is new on every connection, so always announced.
        let announce = seat.as_ref().is_none_or(|seat| seat.announce);
        // Book ch. 16 (channels): a bounded channel per guest, from the room
        // to the connection. The room holds the sender, the connection the
        // receiver.
        let (outbox_tx, outbox) = mpsc::channel(self.settings.outbox);

        // Book ch. 9 (errors): `lock` fails only if another thread panicked
        // while holding the lock ("poisoned"). The list is still consistent,
        // so take it back with `into_inner` instead of panicking too.
        let mut plazas = self.plazas.lock().unwrap_or_else(|e| e.into_inner());
        // A room task that ended (it can only panic) can't take guests;
        // forget it so the next guest opens a working plaza.
        plazas.retain(|_, p| !p.inbox.is_closed());
        // The lowest-numbered plaza of this language with room, so guests
        // fill Plaza 1 first. A map has no order of its own, hence `min`.
        let open = plazas
            .iter()
            .filter(|((l, _), p)| *l == lang && p.members < self.settings.plaza_cap)
            .map(|(&(_, n), _)| n)
            .min()
            .map(|n| (lang, n));
        // Book ch. 6 (Option): `unwrap_or_else` runs the closure only when
        // there is no open plaza. The lowest number not in use in this
        // language: after Plaza 2 is dropped, the next one opened is Plaza 2
        // again.
        let key = open.unwrap_or_else(|| {
            let n = (1..).find(|n| !plazas.contains_key(&(lang, *n))).unwrap();
            (lang, n)
        });
        // Book ch. 8 (entry API): `entry` looks the key up once, and
        // `or_insert_with` makes the plaza only if it is not there yet.
        let room_name = RoomName {
            key: RoomKind::Plaza,
            n: key.1,
            lang,
            place: None,
        };
        let plaza_room = plazas.entry(key).or_insert_with(|| {
            tracing::info!(lang = lang.tag(), plaza = key.1, "opened a plaza");
            Plaza {
                inbox: room::spawn(room_name.clone(), self.map(PLAZA)),
                members: 0,
                empty_since: None,
                interiors: Vec::new(),
                places: BTreeMap::new(),
            }
        });
        plaza_room.members += 1;
        plaza_room.empty_since = None;
        // The room task lives as long as its inbox has senders, and the
        // directory holds one, so this send can't fail.
        let _ = plaza_room.inbox.send(Command::Join {
            id,
            name: name.clone(),
            look,
            at: None,
            outbox: outbox_tx,
            who,
            hides,
            announce,
            studying: None,
        });
        tracing::info!(
            lang = lang.tag(),
            plaza = key.1,
            members = plaza_room.members,
            "guest joined"
        );
        let member = Membership {
            id,
            who,
            name,
            look,
            outbox,
            key,
            plaza: plaza_room.inbox.clone(),
            inbox: plaza_room.inbox.clone(),
            room: room_name,
            seat,
            rooms: Arc::clone(self),
        };
        drop(plazas);
        if let Some(seat) = &member.seat {
            self.show(seat, member.room.clone());
        }
        member
    }

    /// Shows the account of `seat` online in `room`, if the seat is still
    /// its own: not when a newer connection took it, or the account was
    /// deleted, while this one was joining.
    // Book ch. 16 (Mutex): `seats` stays locked while `presence` is, so a
    // deletion cannot come in between. The locks are always taken in this
    // order: nothing takes `seats` while holding `presence`.
    fn show(&self, seat: &Seat, room: RoomName) {
        let seats = self.seats.lock().unwrap_or_else(|e| e.into_inner());
        if seats
            .by_account
            .get(&seat.account)
            .is_some_and(|holder| holder.number == seat.number)
        {
            self.presence.enter(seat.account, seat.number, room);
        }
    }

    /// Takes the seat of `account` for a new connection: the connection
    /// that had it, if any, is told to end with [`Ended::Replaced`], so
    /// the newest connection wins (ADR 039). A deleted account's seat
    /// says [`Ended::Deleted`] at once.
    ///
    /// Taken before the connection reads anything for its `Welcome`, so
    /// the old connection stops playing as early as possible.
    // Book ch. 16 (Mutex): the swap happens under one lock, so two
    // connections taking the seat at the same moment are put in an order:
    // the second one ends the first, and exactly one stays.
    pub fn take_seat(self: &Arc<Self>, account: i64) -> Seat {
        let (end, ended) = oneshot::channel();
        // Book ch. 16 (message passing): an unbounded channel, as for the
        // rooms' inboxes. Notices come from the account's own requests and
        // from moderators' decisions, which each wait on the database
        // first, and the connection handles them as they come, so the
        // queue stays short.
        let (notices, notice_rx) = mpsc::unbounded_channel();
        let number = self.next_seat.fetch_add(1, Ordering::Relaxed);
        let now = tokio::time::Instant::now();
        let mut seats = self.seats.lock().unwrap_or_else(|e| e.into_inner());
        // Forget leaves too old to matter, so the map stays small.
        seats
            .left
            .retain(|_, left| now.saturating_duration_since(*left) <= QUIET_RECONNECT);
        let live = seats.by_account.contains_key(&account);
        let announce = announces_arrival(live, seats.left.get(&account).copied(), now);
        if seats.deleted.contains(&account) {
            // The receiver is right here, so this send cannot fail.
            let _ = end.send(Ended::Deleted);
        } else if let Some(old) = seats.by_account.insert(
            account,
            Holder {
                number,
                end,
                notices,
            },
        ) {
            // Fails only if that connection already ended: nobody to tell.
            let _ = old.end.send(Ended::Replaced);
        }
        Seat {
            account,
            announce,
            number,
            ended: Some(ended),
            notices: Some(notice_rx),
            rooms: Arc::clone(self),
        }
    }

    /// Sends `notice` to the connection holding the seat of `account`, if
    /// one does. Returns whether one did: with none, the news is simply
    /// not needed, as the next connection reads everything at its join.
    ///
    /// That holds for a connection still joining too: it takes the seat
    /// first and reads after, so a change is either in what it reads or in
    /// a notice waiting for it.
    pub fn notify(&self, account: i64, notice: Notice) -> bool {
        let seats = self.seats.lock().unwrap_or_else(|e| e.into_inner());
        // Book ch. 16 (message passing): the request only puts the notice
        // in the connection's channel; the connection's own task reads it
        // and writes to its socket. `send` fails only if that connection
        // has already dropped its receiver.
        seats
            .by_account
            .get(&account)
            .is_some_and(|holder| holder.notices.send(notice).is_ok())
    }

    /// Frees the seat of `account` if seat `number` still holds it.
    fn free_seat(&self, account: i64, number: u64) {
        let mut seats = self.seats.lock().unwrap_or_else(|e| e.into_inner());
        if seats
            .by_account
            .get(&account)
            .is_some_and(|holder| holder.number == number)
        {
            seats.by_account.remove(&account);
            seats.left.insert(account, tokio::time::Instant::now());
        }
    }

    /// Whether a connection holds the seat of `account`.
    #[cfg(test)]
    pub(crate) fn holds_seat(&self, account: i64) -> bool {
        let seats = self.seats.lock().unwrap();
        seats.by_account.contains_key(&account)
    }

    /// Closes the open connection of a deleted account (ADR 028), and any
    /// it opens later with a session read before the deletion. Returns
    /// how many were open: 0 or 1.
    pub fn close_account(&self, account: i64) -> usize {
        let mut seats = self.seats.lock().unwrap_or_else(|e| e.into_inner());
        seats.deleted.insert(account);
        // Offline at once: no quiet period for an account that is gone.
        self.presence.remove(account);
        // Book ch. 8 (HashMap::remove): takes the holder out of the map,
        // owned, so its sender can be consumed by `send`, which fails
        // only if that connection already ended.
        let told = seats
            .by_account
            .remove(&account)
            .is_some_and(|holder| holder.end.send(Ended::Deleted).is_ok());
        usize::from(told)
    }

    /// Who the player `id` is, in whichever room they are now: the player
    /// card's handle (ADR 027), read by the public build profile
    /// (`GET /build/profile/{handle}`). `None` when nobody online has it.
    ///
    /// Player ids come from one counter for the whole server, so at most
    /// one room knows `id`. Each room is asked in turn; a room answers at
    /// once, since it never waits on anyone.
    pub(crate) async fn identify_anywhere(&self, id: PlayerId) -> Option<Who> {
        for inbox in self.inboxes() {
            let (reply, answer) = oneshot::channel();
            // A room whose task ended cannot know anyone.
            if inbox.send(Command::Identify { id, reply }).is_err() {
                continue;
            }
            if let Ok(Some(who)) = answer.await {
                return Some(who);
            }
        }
        None
    }

    /// Tells every open room that a moderator hid the chat message `msg`
    /// (ADR 066). Not only the room it was said in: a lesson's chat crosses
    /// plazas, and everyone in its circle is also in a room. A room where
    /// nobody has the line loses nothing. Whoever is between two rooms at
    /// that moment misses it; a second request tells them.
    pub(crate) fn hide_message(&self, msg: MessageId, author: Who) {
        // Book ch. 16 (message passing): one message for each room, and each
        // room tells its own members. Nothing here waits for them.
        for inbox in self.inboxes() {
            // Fails only for a room whose task ended: nobody is in it.
            let _ = inbox.send(Command::HideMessage { msg, author });
        }
    }

    /// The inbox of every open room. They are copied out, so the lock is
    /// released before the caller sends or awaits anything.
    fn inboxes(&self) -> Vec<mpsc::UnboundedSender<Command>> {
        let plazas = self.plazas.lock().unwrap_or_else(|e| e.into_inner());
        // Book ch. 13 (iterators): every plaza, then its interiors and its
        // islands and arenas, flattened into one list.
        plazas
            .values()
            .flat_map(|plaza| {
                std::iter::once(&plaza.inbox)
                    .chain(plaza.interiors.iter().map(|room| &room.inbox))
                    .chain(plaza.places.values().map(|room| &room.inbox))
            })
            .cloned()
            .collect()
    }

    /// The map `id` of the set the rooms are built on
    /// ([`Settings::maps`]). The built-in set and the tests' set both have
    /// the plaza, checked at load, and the room asks only for maps a link
    /// or `world::map_of` names, so it is a bug if one is missing.
    fn map(&self, id: &str) -> &'static Map {
        self.settings
            .maps
            .get(id)
            .unwrap_or_else(|| panic!("map {id:?} is not in the map set"))
    }

    /// Puts a guest who went through a door, or sailed, into the room they
    /// go to, in the same plaza: the plaza itself, its interior of that
    /// kind, or its island or arena, opened now if it is the first time.
    /// The guest already left the old room, and still counts in the same
    /// plaza, so there is always room.
    ///
    /// Should the target be gone (a room task that panicked and was
    /// forgotten), the exit is dropped with its outbox, so the connection
    /// closes as for a slow guest and the browser reconnects to a plaza.
    fn go_through(&self, member: &mut Membership, exit: Exit) {
        let plaza = member.plaza.clone();
        self.enter(member, &plaza, exit);
    }

    /// [`Rooms::go_through`] into the plaza whose inbox is `plaza`, which an
    /// invite may make another one than the member's. Whether it was there.
    fn enter(
        &self,
        member: &mut Membership,
        plaza: &mpsc::UnboundedSender<Command>,
        exit: Exit,
    ) -> bool {
        let Exit {
            name,
            look,
            outbox,
            who,
            hides,
            studying,
            to,
        } = exit;
        // Which map the room is on: an interior's, or the place's. The
        // room only lets a guest go where one of these has a map, so neither
        // lookup fails.
        let place = to.place();
        let map_id = match &place {
            Some(place) => map_of(place),
            // Book ch. 6 (exhaustive match): every kind is named, so a new
            // interior does not compile until it says which map it is.
            None => match to.kind {
                RoomKind::StudyRoom => Some(STUDY_ROOM),
                RoomKind::DuelArena => Some(DUEL_ARENA),
                RoomKind::Plaza | RoomKind::Island | RoomKind::Arena => None,
            },
        };
        let Some(map) = map_id.and_then(|id| self.settings.maps.get(id)) else {
            return false;
        };
        let mut plazas = self.plazas.lock().unwrap_or_else(|e| e.into_inner());
        let Some((&(lang, n), plaza_room)) =
            plazas.iter_mut().find(|(_, p)| p.inbox.same_channel(plaza))
        else {
            return false;
        };
        let room_name = RoomName {
            key: to.kind,
            n,
            lang,
            place: to.island.clone(),
        };
        let inbox = match place {
            Some(Place::Plaza) => plaza_room.inbox.clone(),
            // An island or an arena (ADR 040).
            Some(place) => {
                // A place whose task ended (it can only panic) is opened
                // again, like a plaza.
                plaza_room.places.retain(|_, room| !room.inbox.is_closed());
                let opened = plaza_room.places.len();
                // Book ch. 8 (entry API): find the place's room, or open
                // it on this first entry, with one lookup.
                let room = plaza_room.places.entry(place).or_insert_with(|| {
                    // The place speaks its plaza's language.
                    tracing::info!(
                        lang = lang.tag(),
                        plaza = n,
                        places = opened + 1,
                        "opened a place"
                    );
                    Interior {
                        kind: to.kind,
                        inbox: room::spawn(room_name.clone(), map),
                    }
                });
                room.inbox.clone()
            }
            None => {
                // An interior whose task ended is opened again, as above.
                plaza_room.interiors.retain(|i| !i.inbox.is_closed());
                match plaza_room.interiors.iter().find(|i| i.kind == to.kind) {
                    Some(interior) => interior.inbox.clone(),
                    None => {
                        // The interior speaks its plaza's language.
                        let inbox = room::spawn(room_name.clone(), map);
                        plaza_room.interiors.push(Interior {
                            kind: to.kind,
                            inbox: inbox.clone(),
                        });
                        tracing::info!(lang = lang.tag(), plaza = n, "opened an interior");
                        inbox
                    }
                }
            }
        };
        // A door names its tile. A boat lands on the plaza's dock, or on
        // the island's spawn (`None`: the room's own spawn).
        let at = to.at.or_else(|| match to.kind {
            RoomKind::Plaza => dock_front(map),
            _ => None,
        });
        // The room task lives while the directory holds its inbox.
        let _ = inbox.send(Command::Join {
            id: member.id,
            name,
            look,
            at,
            outbox,
            who,
            hides,
            // Through a door or off a boat, the room announces the
            // arrival, as before.
            announce: true,
            // A circle is for one language (ADR 064): a mark does not
            // cross into a plaza of the other one.
            studying: studying.filter(|_| member.room.lang == lang),
        });
        if let Some(seat) = &member.seat {
            self.presence
                .moved(seat.account, seat.number, room_name.clone());
        }
        member.inbox = inbox;
        member.room = room_name;
        tracing::info!(lang = lang.tag(), plaza = n, "guest changed rooms");
        true
    }

    /// Counts a guest out, and schedules an empty plaza above #1 to close.
    /// The plaza is found by its inbox, not its number: a number can be
    /// reused by a newer plaza after an old one is forgotten.
    fn leave(self: &Arc<Self>, key: PlazaKey, inbox: &mpsc::UnboundedSender<Command>) {
        let mut plazas = self.plazas.lock().unwrap_or_else(|e| e.into_inner());
        let Some(plaza_room) = plazas.values_mut().find(|p| p.inbox.same_channel(inbox)) else {
            return;
        };
        plaza_room.members = plaza_room.members.saturating_sub(1);
        let (lang, n) = key;
        tracing::info!(
            lang = lang.tag(),
            plaza = n,
            members = plaza_room.members,
            "guest left"
        );
        if plaza_room.members == 0 && n > 1 {
            plaza_room.empty_since = Some(Instant::now());
            let rooms = Arc::clone(self);
            let ttl = self.settings.empty_plaza_ttl;
            tokio::spawn(async move {
                tokio::time::sleep(ttl).await;
                rooms.drop_if_still_empty(key);
            });
        }
    }

    /// Drops the plaza `key` if it has been empty for the whole TTL.
    /// Dropping its inbox sender ends the room task.
    fn drop_if_still_empty(&self, key: PlazaKey) {
        let ttl = self.settings.empty_plaza_ttl;
        let mut plazas = self.plazas.lock().unwrap_or_else(|e| e.into_inner());
        let expired = plazas
            .get(&key)
            .and_then(|p| p.empty_since)
            .is_some_and(|since| since.elapsed() >= ttl);
        // Book ch. 8 (HashMap::remove): the plaza comes out owned, and
        // dropping it drops the inboxes of its interiors and places too,
        // which ends their room tasks (ADR 020, ADR 040).
        if expired && let Some(closed) = plazas.remove(&key) {
            tracing::info!(
                lang = key.0.tag(),
                plazas = plazas.len(),
                places = closed.places.len(),
                "closed an empty plaza"
            );
        }
    }

    /// The numbers of the plazas open in `lang`, in order.
    #[cfg(test)]
    fn plaza_numbers(&self, lang: Lang) -> Vec<u32> {
        let plazas = self.plazas.lock().unwrap();
        let mut numbers: Vec<u32> = plazas
            .keys()
            .filter(|(l, _)| *l == lang)
            .map(|&(_, n)| n)
            .collect();
        numbers.sort_unstable();
        numbers
    }
}

/// Why an invite's move cannot be made.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum NoWay {
    /// The friend has no live connection.
    Offline,
    /// The friend's plaza is at its cap.
    Full,
    /// `world::may_enter` refused the place.
    Barred(Barred),
}

/// A place taken in a plaza for a player on the way there. Dropping it
/// without arriving gives the place back.
#[derive(Debug)]
pub(crate) struct Reservation {
    rooms: Arc<Rooms>,
    key: PlazaKey,
    plaza: mpsc::UnboundedSender<Command>,
    /// Whether `plaza` counts one more for this: not for a move inside the
    /// player's own plaza.
    counted: bool,
    to: Destination,
}

impl Reservation {
    /// The place the player is going to; `None` for a study room.
    pub(crate) fn place(&self) -> Option<Place> {
        self.to.place()
    }
}

// Book ch. 15 (Drop): every way out that did not arrive, an early return or
// a dropped future, passes here.
impl Drop for Reservation {
    fn drop(&mut self) {
        if self.counted {
            self.rooms.leave(self.key, &self.plaza);
        }
    }
}

/// The front tile of the first sailing point of `map`: where a boat back
/// to the plaza lands. `None` on a map without one (the real plaza until
/// M4 Task 10), which lands on the spawn.
fn dock_front(map: &Map) -> Option<TilePos> {
    map.objects().iter().find_map(|o| o.sailing_front)
}

impl Membership {
    /// The room this guest is in now.
    pub fn room(&self) -> &RoomName {
        &self.room
    }

    /// The inbox of that room, which a boss group sends its sign to.
    pub(crate) fn inbox(&self) -> &mpsc::UnboundedSender<Command> {
        &self.inbox
    }

    /// Passes a command for this guest to the room they are in.
    pub fn send(&self, command: Command) {
        // Fails only if the room task is gone, and then there is nobody to
        // tell.
        let _ = self.inbox.send(command);
    }

    /// Shows this player as studying `master`, or, with `None`, no longer:
    /// to the room they are in, and to their friends (M7). The language is
    /// not looked at here: a friend who plays in the other one is told too.
    pub(crate) fn mark(&self, master: Option<MasterId>) {
        // A guest has no seat, and no friends.
        if let Some(seat) = &self.seat {
            self.rooms
                .presence
                .studying(seat.account, seat.number, master.clone());
        }
        self.send(Command::Studying {
            id: self.id,
            master,
        });
    }

    /// Asks the room who the player `id` is (ADR 027): `None` when they
    /// are not in this guest's room.
    pub async fn identify(&self, id: PlayerId) -> Option<Who> {
        let (reply, answer) = oneshot::channel();
        self.send(Command::Identify { id, reply });
        // `Err`: the room task ended; nobody to identify.
        answer.await.ok().flatten()
    }

    /// Which players of this room are among `accounts`.
    pub(crate) async fn among(&self, accounts: HashSet<Who>) -> Vec<PlayerId> {
        let (reply, answer) = oneshot::channel();
        self.send(Command::Among { accounts, reply });
        // A room that is gone has nobody in it.
        answer.await.unwrap_or_default()
    }

    /// Moves this player to the room `way` reserved: the current room lets
    /// them go, and the directory puts them in the other. Whether it did.
    /// Between the two there is no `.await`, so the player is never in two
    /// rooms. If this future is dropped while it waits, `way` is dropped
    /// with it and the place is given back.
    pub(crate) async fn travel(&mut self, way: Reservation) -> bool {
        let (reply, answer) = oneshot::channel();
        self.send(Command::Depart {
            id: self.id,
            to: way.to.clone(),
            reply,
        });
        match answer.await {
            Ok(Some(exit)) => {
                let rooms = Arc::clone(&self.rooms);
                rooms.arrive(self, way, exit)
            }
            // The room dropped this player as too slow, or its task ended.
            Ok(None) | Err(_) => false,
        }
    }

    /// Asks the room to let this guest through the door they stand on, and
    /// if it does, moves them into the room the door leads to. `arena` is
    /// whether this connection may open the arena door of the island it
    /// is on (ADR 040). A refused door changes nothing here: the room has
    /// sent `Corrected`. Returns the room's reason, for the counts.
    // Book ch. 17 (async): the connection waits for the room's answer
    // with `.await`, which frees its thread for other tasks meanwhile. The
    // room answers at once, since it never waits on anyone.
    pub async fn use_door(&mut self, arena: Result<(), Barred>) -> Option<DoorRefused> {
        let (reply, answer) = oneshot::channel();
        self.send(Command::UseDoor {
            id: self.id,
            arena,
            reply,
        });
        // Book ch. 16 (oneshot): the one answer comes back through
        // `answer`. Its own `Err` means the room dropped the question (it
        // no longer knows this guest, or its task ended): nothing to do.
        match answer.await {
            Ok(Ok(exit)) => {
                let rooms = Arc::clone(&self.rooms);
                rooms.go_through(self, exit);
                None
            }
            Ok(Err(refused)) => Some(refused),
            Err(_) => None,
        }
    }

    /// Asks the room to let this guest sail to `to` from the sailing point
    /// they stand on (ADR 040), and if it does, moves them into that
    /// place's room. The connection has judged `to` already. Returns
    /// whether the guest sailed; a refused sail changes nothing here: the
    /// room has sent `SailRefused` and `Corrected`.
    pub async fn sail(&mut self, to: Place) -> bool {
        let (reply, answer) = oneshot::channel();
        self.send(Command::Sail {
            id: self.id,
            to,
            reply,
        });
        match answer.await {
            Ok(Some(exit)) => {
                let rooms = Arc::clone(&self.rooms);
                rooms.go_through(self, exit);
                true
            }
            Ok(None) | Err(_) => false,
        }
    }
}

impl Seat {
    /// The order of this connection among all seats: a higher number is a
    /// newer connection.
    pub(crate) fn number(&self) -> u64 {
        self.number
    }

    /// The receiver of this account's [`Notice`]s, once: the connection
    /// keeps it next to the seat, so it can wait on both at once.
    pub fn take_notices(&mut self) -> Option<mpsc::UnboundedReceiver<Notice>> {
        self.notices.take()
    }

    /// Completes with the reason the server ends this connection, or
    /// never while it keeps its seat.
    pub async fn ended(&mut self) -> Ended {
        if let Some(rx) = &mut self.ended {
            // `Err` would mean the sender was dropped without a word,
            // which only happens once the seat was freed; forget the
            // receiver then, as a finished one must not be awaited again.
            if let Ok(reason) = rx.await {
                self.ended = None;
                return reason;
            }
            self.ended = None;
        }
        std::future::pending().await
    }

    /// The reason, if the server has already ended this connection,
    /// without waiting. The connection checks it before judging each
    /// frame, so a frame read after a takeover is never played.
    pub fn ended_now(&mut self) -> Option<Ended> {
        let reason = self.ended.as_mut()?.try_recv().ok()?;
        self.ended = None;
        Some(reason)
    }
}

// Book ch. 15 (Drop): the seat is freed however the connection ends, but
// only if it is still this connection's (see `free_seat`).
impl Drop for Seat {
    fn drop(&mut self) {
        self.rooms.free_seat(self.account, self.number);
        // Also for a seat a newer connection took: it may never join, and
        // then this one's place must still end.
        self.rooms.presence.leave(self.account, self.number);
    }
}

// Book ch. 15 (Drop): this runs however the connection ends (a close, an
// error, a panic), so a guest can never stay in a room after leaving.
impl Drop for Membership {
    fn drop(&mut self) {
        let _ = self.inbox.send(Command::Leave { id: self.id });
        self.rooms.leave(self.key, &self.plaza);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn secs(n: u64) -> Duration {
        Duration::from_secs(n)
    }

    #[test]
    fn only_a_real_arrival_is_announced() {
        let now = tokio::time::Instant::now() + secs(3_600);
        // First arrival: no live connection, no recent leave.
        assert!(announces_arrival(false, None, now));
        // Takeover: another connection is live.
        assert!(!announces_arrival(true, None, now));
        assert!(!announces_arrival(true, Some(now - secs(60)), now));
        // A reconnect 10 s after the last leave is quiet, at 30 s too...
        assert!(!announces_arrival(false, Some(now - secs(10)), now));
        assert!(!announces_arrival(false, Some(now - QUIET_RECONNECT), now));
        // ...and after 31 s it is an arrival again.
        assert!(announces_arrival(false, Some(now - secs(31)), now));
    }

    /// The same cases through the seats, on Tokio's paused clock.
    #[tokio::test(start_paused = true)]
    async fn seats_announce_only_real_arrivals() {
        let rooms = rooms(50, 60_000);
        let first = rooms.take_seat(1);
        assert!(first.announce, "first arrival");
        let takeover = rooms.take_seat(1);
        assert!(!takeover.announce, "takeover");
        drop(first);
        drop(takeover);

        tokio::time::advance(secs(10)).await;
        let quick = rooms.take_seat(1);
        assert!(!quick.announce, "reconnect at 10 s");
        assert!(rooms.take_seat(2).announce, "another account is its own");
        drop(quick);

        tokio::time::advance(secs(31)).await;
        assert!(rooms.take_seat(1).announce, "reconnect after 31 s");
    }

    fn rooms(cap: usize, ttl_ms: u64) -> Arc<Rooms> {
        Arc::new(Rooms::new(Settings {
            plaza_cap: cap,
            empty_plaza_ttl: Duration::from_millis(ttl_ms),
            ..Settings::default()
        }))
    }

    #[tokio::test]
    async fn guests_fill_plazas_in_order() {
        let rooms = rooms(2, 60_000);
        let members: Vec<Membership> = (0..5).map(|_| rooms.join(Lang::Pt)).collect();
        let numbers: Vec<u32> = members.iter().map(|m| m.key.1).collect();
        assert_eq!(numbers, vec![1, 1, 2, 2, 3]);
        assert_eq!(rooms.plaza_numbers(Lang::Pt), vec![1, 2, 3]);
    }

    #[tokio::test]
    async fn an_empty_plaza_above_1_closes_after_the_ttl() {
        let rooms = rooms(1, 50);
        let first = rooms.join(Lang::Pt);
        let second = rooms.join(Lang::Pt);
        assert_eq!(rooms.plaza_numbers(Lang::Pt), vec![1, 2]);

        drop(second);
        tokio::time::sleep(Duration::from_millis(20)).await;
        assert_eq!(
            rooms.plaza_numbers(Lang::Pt),
            vec![1, 2],
            "not before the TTL"
        );
        tokio::time::sleep(Duration::from_millis(100)).await;
        assert_eq!(rooms.plaza_numbers(Lang::Pt), vec![1]);

        // Plaza 1 stays even when empty.
        drop(first);
        tokio::time::sleep(Duration::from_millis(100)).await;
        assert_eq!(rooms.plaza_numbers(Lang::Pt), vec![1]);
    }

    #[tokio::test]
    async fn a_guest_back_in_time_keeps_the_plaza() {
        let rooms = rooms(1, 50);
        let _first = rooms.join(Lang::Pt);
        let second = rooms.join(Lang::Pt);
        drop(second);
        // Someone joins Plaza 2 again before the TTL ends.
        let _third = rooms.join(Lang::Pt);
        tokio::time::sleep(Duration::from_millis(100)).await;
        assert_eq!(rooms.plaza_numbers(Lang::Pt), vec![1, 2]);
    }

    fn seated(rooms: &Arc<Rooms>, account: i64) -> Membership {
        rooms.join_as(
            Lang::Pt,
            "x".into(),
            guest::look(),
            Some(rooms.take_seat(account)),
            HashSet::new(),
        )
    }

    /// A reserved place counts against the cap, and dropping it unused, as
    /// an abandoned move does, gives it back.
    #[tokio::test]
    async fn a_dropped_reservation_gives_the_place_back() {
        let rooms = rooms(2, 60_000);
        let _host = seated(&rooms, 1);
        let mover = rooms.join(Lang::En);
        let late = rooms.join(Lang::En);
        let way = rooms.reserve(&mover, 1, |_| Ok(()));
        assert!(matches!(way, Ok(Some(_))));
        let second = rooms.reserve(&late, 1, |_| Ok(()));
        assert!(matches!(second, Err(NoWay::Full)));
        drop(way);
        assert_eq!(rooms.join(Lang::Pt).key.1, 1);
    }

    fn ended_now(member: &mut Membership) -> Option<Ended> {
        member.seat.as_mut().unwrap().ended_now()
    }

    #[tokio::test]
    async fn the_newest_connection_takes_the_seat() {
        let rooms = rooms(50, 60_000);
        let mut phone = seated(&rooms, 1);
        let mut other = seated(&rooms, 2);
        assert_eq!(ended_now(&mut phone), None);

        let mut laptop = seated(&rooms, 1);
        assert_eq!(ended_now(&mut phone), Some(Ended::Replaced));
        assert_eq!(ended_now(&mut laptop), None);
        assert_eq!(
            ended_now(&mut other),
            None,
            "another account keeps its seat"
        );

        // The replaced connection ends late: the laptop keeps the seat,
        // and is still the one a deletion reaches.
        drop(phone);
        assert_eq!(rooms.close_account(1), 1);
        assert_eq!(ended_now(&mut laptop), Some(Ended::Deleted));
    }

    /// A notice reaches the account's seat holder only: the newest
    /// connection after a takeover, and nobody once it ended.
    #[tokio::test]
    async fn notify_reaches_the_seat_holder_only() {
        let rooms = rooms(50, 60_000);
        let notice = || Notice::Claimed {
            opened: BTreeSet::new(),
        };
        assert!(!rooms.notify(1, notice()), "no connection yet");

        let mut phone = rooms.take_seat(1);
        let mut phone_notices = phone.take_notices().unwrap();
        let mut other = rooms.take_seat(2);
        let mut other_notices = other.take_notices().unwrap();
        assert!(rooms.notify(1, notice()));
        assert_eq!(phone_notices.try_recv(), Ok(notice()));
        assert!(other_notices.try_recv().is_err(), "another account's");

        let mut laptop = rooms.take_seat(1);
        let mut laptop_notices = laptop.take_notices().unwrap();
        assert!(rooms.notify(1, notice()));
        assert_eq!(laptop_notices.try_recv(), Ok(notice()));
        assert!(phone_notices.try_recv().is_err(), "the replaced one");

        drop(laptop);
        assert!(!rooms.notify(1, notice()), "the connection ended");
    }

    #[tokio::test]
    async fn close_account_reaches_its_connection_only() {
        let rooms = rooms(50, 60_000);
        let mut laptop = seated(&rooms, 1);
        let mut other = seated(&rooms, 2);
        let guest = rooms.join(Lang::Pt);
        assert!(guest.seat.is_none());

        assert_eq!(rooms.close_account(1), 1);
        assert_eq!(ended_now(&mut laptop), Some(Ended::Deleted));
        assert_eq!(ended_now(&mut other), None);
        // A late join of the deleted account is told at once.
        let mut late = seated(&rooms, 1);
        assert_eq!(ended_now(&mut late), Some(Ended::Deleted));
        // A connection that ended frees its seat: nothing left to close.
        drop(laptop);
        drop(late);
        assert_eq!(rooms.close_account(1), 0);
    }

    /// The fixture plaza with a dock and the JVM island and arena, as in
    /// `tests/it/world.rs`.
    fn dock_maps() -> &'static lambdaria_shared::map::MapSet {
        use lambdaria_shared::map::{ARENA_JVM, ISLAND_JVM, MapSet};
        static MAPS: std::sync::OnceLock<MapSet> = std::sync::OnceLock::new();
        MAPS.get_or_init(|| {
            MapSet::load([
                (PLAZA, include_str!("../tests/fixtures/plaza-dock.map")),
                (ISLAND_JVM, include_str!("../../shared/maps/island_jvm.map")),
                (ARENA_JVM, include_str!("../../shared/maps/arena_jvm.map")),
            ])
            .expect("the fixtures load")
        })
    }

    /// An island opened by Plaza 2 lives in Plaza 2, and its room task
    /// ends when the empty Plaza 2 is dropped (ADR 020, ADR 040).
    #[tokio::test]
    async fn places_are_dropped_with_their_plaza() {
        let rooms = Arc::new(Rooms::new(Settings {
            plaza_cap: 1,
            empty_plaza_ttl: Duration::from_millis(10),
            maps: dock_maps(),
            ..Settings::default()
        }));
        let _first = rooms.join(Lang::Pt);
        let mut second = rooms.join(Lang::Pt);
        assert_eq!(second.key, (Lang::Pt, 2));

        // Off a boat, as `Membership::sail` does once the room lets go.
        let jvm = Place::Island(IslandRef::try_from("java/jvm".to_string()).unwrap());
        let (outbox, _rx) = mpsc::channel(8);
        let exit = Exit {
            name: "x".into(),
            look: guest::look(),
            outbox,
            who: second.who,
            hides: HashSet::new(),
            studying: None,
            to: room::Destination::by_boat(&jvm).unwrap(),
        };
        Arc::clone(&rooms).go_through(&mut second, exit);
        assert_eq!(second.room().key, RoomKind::Island);
        assert_eq!(second.room().n, 2);
        // Book ch. 16 (channels): a weak sender does not keep the room
        // task alive; `upgrade` fails once every strong one is gone.
        let island = {
            let plazas = rooms.plazas.lock().unwrap();
            let plaza = &plazas[&(Lang::Pt, 2)];
            assert_eq!(plaza.places.len(), 1);
            plaza.places[&jvm].inbox.downgrade()
        };

        drop(second);
        tokio::time::sleep(Duration::from_millis(100)).await;
        assert_eq!(rooms.plaza_numbers(Lang::Pt), vec![1]);
        assert!(island.upgrade().is_none(), "the island went with Plaza 2");
    }

    #[tokio::test]
    async fn a_dropped_plaza_number_is_reused() {
        let rooms = rooms(1, 10);
        let _first = rooms.join(Lang::Pt);
        drop(rooms.join(Lang::Pt));
        tokio::time::sleep(Duration::from_millis(60)).await;
        assert_eq!(rooms.join(Lang::Pt).key, (Lang::Pt, 2));
    }

    /// M6: the Duel Arena is one room per plaza, as the study room is, and
    /// whoever is in it still counts in the plaza's cap.
    #[tokio::test]
    async fn the_duel_arena_is_a_room_of_its_plaza() {
        let rooms = rooms(2, 60_000);
        let mut first = rooms.join(Lang::Pt);
        let mut second = rooms.join(Lang::Pt);
        go(&rooms, &mut first, RoomKind::DuelArena, None);
        go(&rooms, &mut second, RoomKind::DuelArena, None);
        assert_eq!(
            *first.room(),
            room_name(RoomKind::DuelArena, Lang::Pt, None)
        );
        assert!(first.inbox.same_channel(&second.inbox));
        assert_eq!(
            rooms.plazas.lock().unwrap()[&(Lang::Pt, 1)].interiors.len(),
            1
        );
        let third = rooms.join(Lang::Pt);
        assert_eq!(third.key, (Lang::Pt, 2), "Plaza 1 is full");
    }

    /// M6: with the study room open, the Duel Arena is still a room of its
    /// own, played on its own map.
    #[tokio::test]
    async fn the_duel_arena_is_not_the_study_room() {
        let rooms = rooms(2, 60_000);
        let mut reader = rooms.join(Lang::Pt);
        let mut duelist = rooms.join(Lang::Pt);
        go(&rooms, &mut reader, RoomKind::StudyRoom, None);

        // The arena's bottom right corner: the smaller study room has no
        // such tile, so only the arena's map can put a player there.
        let corner = TilePos { x: 10, y: 8 };
        let (outbox, mut rx) = mpsc::channel(8);
        let exit = Exit {
            name: "x".into(),
            look: guest::look(),
            outbox,
            who: duelist.who,
            hides: HashSet::new(),
            studying: None,
            to: room::Destination {
                kind: RoomKind::DuelArena,
                island: None,
                at: Some(corner),
            },
        };
        rooms.go_through(&mut duelist, exit);

        assert!(!reader.inbox.same_channel(&duelist.inbox));
        assert_eq!(
            rooms.plazas.lock().unwrap()[&(Lang::Pt, 1)].interiors.len(),
            2
        );
        // Book ch. 6 (let...else): any other message ends the test here.
        let Some(ServerMsg::Welcome { you, room, players }) = rx.recv().await else {
            panic!("expected a Welcome");
        };
        assert_eq!(room, room_name(RoomKind::DuelArena, Lang::Pt, None));
        let me = players.iter().find(|p| p.id == you).expect("in the room");
        assert_eq!(me.pos, corner);
    }

    /// M6: an invite from the Duel Arena leads to its plaza, never inside,
    /// since a tab from before M6 could not read where it was.
    #[tokio::test]
    async fn an_invite_from_the_duel_arena_lands_in_the_plaza() {
        let rooms = rooms(50, 60_000);
        let mut host = seated(&rooms, 1);
        go(&rooms, &mut host, RoomKind::DuelArena, None);
        // The guest is in that plaza already, so there is nowhere to go.
        let guest = rooms.join(Lang::Pt);
        assert!(matches!(rooms.reserve(&guest, 1, |_| Ok(())), Ok(None)));
    }

    /// Moves `member` as a door or a boat does, once the room lets go.
    fn go(rooms: &Arc<Rooms>, member: &mut Membership, kind: RoomKind, island: Option<IslandRef>) {
        let (outbox, _rx) = mpsc::channel(8);
        let exit = Exit {
            name: "x".into(),
            look: guest::look(),
            outbox,
            who: member.who,
            hides: HashSet::new(),
            studying: None,
            to: room::Destination {
                kind,
                island,
                at: None,
            },
        };
        rooms.go_through(member, exit);
    }

    fn room_name(key: RoomKind, lang: Lang, island: Option<IslandRef>) -> RoomName {
        RoomName {
            key,
            n: 1,
            lang,
            place: island,
        }
    }

    fn island(key: &str) -> IslandRef {
        IslandRef::try_from(key.to_string()).unwrap()
    }

    /// The plaza, the study room, and the island and arena of Java and two
    /// other tracks: each is what a friend is shown, and each is news.
    #[tokio::test]
    async fn presence_follows_the_account_from_room_to_room() {
        let rooms = rooms(50, 60_000);
        let (watch, mut moves) = rooms.presence.watch();
        let shown = || {
            rooms
                .presence
                .look(watch.id, &[1])
                .remove(&1)
                .map(|s| s.room)
        };
        assert_eq!(shown(), None);

        let mut member = seated(&rooms, 1);
        assert!(moves.try_recv().is_ok());
        assert_eq!(shown(), Some(room_name(RoomKind::Plaza, Lang::Pt, None)));

        let mut places = vec![(RoomKind::StudyRoom, None), (RoomKind::DuelArena, None)];
        for key in ["java/jvm", "rust/ownership", "python/basics"] {
            places.push((RoomKind::Island, Some(island(key))));
            places.push((RoomKind::Arena, Some(island(key))));
        }
        places.push((RoomKind::Plaza, None));
        for (kind, island) in places {
            go(&rooms, &mut member, kind, island.clone());
            assert!(moves.try_recv().is_ok(), "{kind:?} {island:?}");
            assert_eq!(shown(), Some(room_name(kind, Lang::Pt, island)));
        }
    }

    /// M7: the lesson is news to friends, only the connection shown may set
    /// it, and it ends with that connection, before the room does.
    #[tokio::test(start_paused = true)]
    async fn the_lesson_shown_is_the_seat_holders_and_ends_with_it() {
        let rooms = rooms(50, 60_000);
        let (watch, mut moves) = rooms.presence.watch();
        let look = || rooms.presence.look(watch.id, &[1]).remove(&1);
        let lesson = || look().and_then(|shown| shown.studying);
        let master = MasterId::new("paper-boats").ok();
        look();

        let old = seated(&rooms, 1);
        assert!(moves.try_recv().is_ok());
        old.mark(master.clone());
        assert!(moves.try_recv().is_ok());
        assert_eq!(lesson(), master);
        old.mark(master.clone());
        assert!(moves.try_recv().is_err(), "the same lesson is no news");

        // A newer connection starts in no lesson, and the old one can set
        // none.
        let newer = seated(&rooms, 1);
        assert!(moves.try_recv().is_ok());
        old.mark(master.clone());
        assert_eq!(lesson(), None);
        newer.mark(master.clone());
        assert!(moves.try_recv().is_ok());
        drop(old);
        assert_eq!(lesson(), master);

        drop(newer);
        assert!(moves.try_recv().is_ok());
        assert_eq!(lesson(), None);
        assert!(look().is_some(), "the room stays for the quiet period");
    }

    /// Lets the tasks that are due run.
    async fn run_due_tasks() {
        for _ in 0..5 {
            tokio::task::yield_now().await;
        }
    }

    // Book ch. 17 (time): on Tokio's paused clock the 30 s pass at once.
    #[tokio::test(start_paused = true)]
    async fn a_reload_does_not_blink_and_leaving_shows_after_the_quiet_period() {
        let rooms = rooms(50, 60_000);
        let (watch, mut moves) = rooms.presence.watch();
        let shown = || {
            rooms
                .presence
                .look(watch.id, &[1])
                .remove(&1)
                .map(|s| s.room)
        };
        shown();

        let first = seated(&rooms, 1);
        assert!(moves.try_recv().is_ok());
        drop(first);
        tokio::time::advance(secs(29)).await;
        run_due_tasks().await;
        assert!(shown().is_some());

        let again = seated(&rooms, 1);
        tokio::time::advance(secs(60)).await;
        run_due_tasks().await;
        assert!(shown().is_some(), "the old timer changes nothing");
        assert!(moves.try_recv().is_err(), "no news of a reload");

        drop(again);
        tokio::time::advance(secs(31)).await;
        assert_eq!(moves.recv().await, Some(()));
        assert_eq!(shown(), None);
    }

    /// ADR 039: the newest connection is the one shown, and the replaced one
    /// can neither move the account nor take it offline.
    #[tokio::test(start_paused = true)]
    async fn a_second_tab_takes_the_presence() {
        let rooms = rooms(50, 60_000);
        let (watch, _moves) = rooms.presence.watch();
        let shown = || {
            rooms
                .presence
                .look(watch.id, &[1])
                .remove(&1)
                .map(|s| s.room)
        };
        let english = Some(room_name(RoomKind::Plaza, Lang::En, None));

        let mut phone = seated(&rooms, 1);
        let laptop = rooms.join_as(
            Lang::En,
            "x".into(),
            guest::look(),
            Some(rooms.take_seat(1)),
            HashSet::new(),
        );
        assert_eq!(shown(), english);
        go(&rooms, &mut phone, RoomKind::StudyRoom, None);
        assert_eq!(shown(), english);
        drop(phone);
        tokio::time::advance(secs(31)).await;
        run_due_tasks().await;
        assert_eq!(shown(), english);

        // A newer connection that never joins: the laptop still goes.
        let refused = rooms.take_seat(1);
        drop(laptop);
        drop(refused);
        tokio::time::advance(secs(31)).await;
        run_due_tasks().await;
        assert_eq!(shown(), None);
    }

    #[tokio::test]
    async fn only_the_seat_holder_is_shown_and_a_deleted_account_goes_at_once() {
        let rooms = rooms(50, 60_000);
        let (watch, mut moves) = rooms.presence.watch();
        let shown = || {
            rooms
                .presence
                .look(watch.id, &[1])
                .remove(&1)
                .map(|s| s.room)
        };
        shown();

        // Replaced while it was joining.
        let old = rooms.take_seat(1);
        let newer = rooms.take_seat(1);
        let _late = rooms.join_as(
            Lang::Pt,
            "x".into(),
            guest::look(),
            Some(old),
            HashSet::new(),
        );
        assert_eq!(shown(), None);
        drop(newer);

        let _member = seated(&rooms, 1);
        assert!(moves.try_recv().is_ok());
        rooms.close_account(1);
        assert!(moves.try_recv().is_ok());
        assert_eq!(shown(), None);
        // A join with a session read before the deletion.
        let _after = seated(&rooms, 1);
        assert_eq!(shown(), None);
    }

    /// A connection hears only of the accounts it last asked about, and no
    /// `{:?}` shows where anyone is.
    #[tokio::test]
    async fn a_watcher_hears_only_of_those_it_looks_at() {
        let rooms = rooms(50, 60_000);
        let (watch, mut moves) = rooms.presence.watch();
        rooms.presence.look(watch.id, &[1]);
        rooms.presence.look(watch.id, &[2]);
        let _one = seated(&rooms, 1);
        assert!(moves.try_recv().is_err());
        let _two = seated(&rooms, 2);
        assert!(moves.try_recv().is_ok());
        assert_eq!(format!("{:?}", rooms.presence), "Presence { .. }");

        let id = watch.id;
        drop(watch);
        rooms.presence.look(id, &[2]);
        let _again = rooms.join_as(
            Lang::En,
            "x".into(),
            guest::look(),
            Some(rooms.take_seat(2)),
            HashSet::new(),
        );
        // The sender went with the watcher.
        assert_eq!(
            moves.try_recv(),
            Err(mpsc::error::TryRecvError::Disconnected)
        );
    }

    /// The player's own mark in the `Welcome` after `go`, which moves them
    /// while a lesson is open.
    async fn own_mark(
        go: impl FnOnce(&mut Membership, room::Exit),
        member: &mut Membership,
    ) -> Option<lambdaria_shared::protocol::MasterId> {
        let (outbox, mut rx) = mpsc::channel(8);
        let exit = Exit {
            name: "x".into(),
            look: guest::look(),
            outbox,
            who: member.who,
            hides: HashSet::new(),
            studying: lambdaria_shared::protocol::MasterId::new("paper-boats").ok(),
            to: room::Destination::by_boat(&Place::Plaza).unwrap(),
        };
        go(member, exit);
        match rx.recv().await {
            Some(ServerMsg::Welcome { you, players, .. }) => {
                players.into_iter().find(|p| p.id == you)?.studying
            }
            other => panic!("expected a Welcome, got {other:?}"),
        }
    }

    #[tokio::test]
    async fn a_mark_does_not_cross_into_the_other_language() {
        let rooms = rooms(10, 60_000);
        let mut pt = rooms.join(Lang::Pt);
        let en = rooms.join(Lang::En);
        let same = |member: &mut Membership, exit| rooms.go_through(member, exit);
        assert!(own_mark(same, &mut pt).await.is_some());
        let other = |member: &mut Membership, exit| {
            assert!(rooms.enter(member, &en.inbox, exit));
        };
        assert_eq!(own_mark(other, &mut pt).await, None);
    }
}
