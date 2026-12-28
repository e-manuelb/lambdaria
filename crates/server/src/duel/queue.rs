//! The Arena queue (M6 Task 7): one for the whole server, across languages
//! and plazas.
//!
//! [`pairs`] decides who meets whom. It is pure: it takes the waiting list
//! and the time, so it is tested alone. [`Queue`] holds the list, the offers
//! waiting to be accepted and the pairs that must stay apart for a while.
//! A connection holds a [`Place`], and dropping it gives the place up.
//!
//! Nothing here awaits while the lock is held; only [`Starting::run`] reads
//! the database.

use std::collections::HashSet;
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Duration;

use lambdaria_shared::content::Track;
use lambdaria_shared::duel::MIN_TOPICS;
use lambdaria_shared::progress::Progress;
use lambdaria_shared::protocol::{DuelId, ServerMsg};
use sqlx::PgPool;
use tokio::sync::mpsc;
use tokio::time::Instant;

use super::questions::{Duelist, topics};
use crate::content::store::Catalog;
use crate::rooms::Rooms;
use crate::safety::{self, SafetyError, Who};
use crate::{db, duel};

/// How long both players have to accept.
pub(crate) const ACCEPT: Duration = Duration::from_secs(15);
/// How often the rating difference a player takes grows.
pub(crate) const WIDEN: Duration = Duration::from_secs(10);
/// How long two players are not offered to each other again.
pub(crate) const REMATCH: Duration = Duration::from_secs(60);
/// How often the queue looks at its clocks.
pub(crate) const TICK: Duration = Duration::from_secs(1);

/// The rating difference allowed at first, and added by each [`WIDEN`].
const GAP_STEP: u32 = 100;
/// After this many steps (a minute) any difference will do.
const STEPS_TO_ANYONE: u128 = 6;
/// Messages waiting for one connection.
const OUTBOX: usize = 8;

/// What the pairing knows of a waiting player.
#[derive(Debug, Clone)]
struct Candidate {
    account: i64,
    rating: u32,
    since: Instant,
    /// The accounts this one does not hear (ADR 027).
    hidden: HashSet<i64>,
}

/// Two accounts not to be offered to each other until `until`.
#[derive(Debug)]
struct Apart {
    accounts: [i64; 2],
    until: Instant,
}

impl Apart {
    fn keeps(&self, a: i64, b: i64, now: Instant) -> bool {
        now < self.until && self.accounts.contains(&a) && self.accounts.contains(&b)
    }
}

/// Whether the two may be offered to each other now, topics aside.
fn may_meet(a: &Candidate, b: &Candidate, apart: &[Apart], now: Instant, widen: Duration) -> bool {
    if a.account == b.account || a.hidden.contains(&b.account) || b.hidden.contains(&a.account) {
        return false;
    }
    // Book ch. 13 (closures): `any` stops at the first pair that matches.
    if apart
        .iter()
        .any(|kept| kept.keeps(a.account, b.account, now))
    {
        return false;
    }
    // Whoever waited longer has the wider window, and it is enough.
    let waited = now.saturating_duration_since(a.since.min(b.since));
    let steps = waited.as_nanos() / widen.as_nanos().max(1);
    steps >= STEPS_TO_ANYONE
        || u128::from(a.rating.abs_diff(b.rating)) <= (steps + 1) * u128::from(GAP_STEP)
}

/// Who meets whom: pairs of indexes into `waiting`, which is in queue order.
/// The closest ratings go first, and among equals whoever is nearer the
/// front. `share_topics` is asked only about pairs that could still be made.
// Book ch. 13 (closures): `impl Fn` lets the tests decide the topics with a
// one-line closure, while the server reads them from the content.
fn pairs(
    waiting: &[&Candidate],
    apart: &[Apart],
    now: Instant,
    widen: Duration,
    share_topics: impl Fn(usize, usize) -> bool,
) -> Vec<[usize; 2]> {
    // Book ch. 13 (iterators): every pair once, filtered, then keyed by the
    // rating difference so that sorting puts the closest first.
    let mut options: Vec<(u32, usize, usize)> = (0..waiting.len())
        .flat_map(|i| (i + 1..waiting.len()).map(move |j| (i, j)))
        .filter(|&(i, j)| may_meet(waiting[i], waiting[j], apart, now, widen))
        .map(|(i, j)| (waiting[i].rating.abs_diff(waiting[j].rating), i, j))
        .collect();
    options.sort_unstable();
    let mut taken = vec![false; waiting.len()];
    let mut chosen = Vec::new();
    for (_, i, j) in options {
        if !taken[i] && !taken[j] && share_topics(i, j) {
            taken[i] = true;
            taken[j] = true;
            chosen.push([i, j]);
        }
    }
    chosen
}

/// What a connection brings to the queue.
pub(crate) struct Joiner {
    pub(crate) account: i64,
    pub(crate) rating: u32,
    pub(crate) progress: Progress,
    pub(crate) track: Option<Track>,
    pub(crate) hidden: HashSet<i64>,
}

#[derive(Debug)]
struct Waiter {
    candidate: Candidate,
    progress: Progress,
    track: Option<Track>,
    /// Which [`Place`] this is; a newer connection of the account takes over.
    ticket: u64,
    outbox: mpsc::Sender<ServerMsg>,
}

impl Waiter {
    fn duelist(&self) -> Duelist<'_> {
        Duelist {
            progress: &self.progress,
            track: self.track,
        }
    }

    /// Never waits. It fails only for a connection that is gone or stuck,
    /// and its end gives the place up anyway.
    fn tell(&self, msg: ServerMsg) {
        let _ = self.outbox.try_send(msg);
    }
}

/// Two players who were found for each other.
#[derive(Debug)]
struct Offer {
    duel: DuelId,
    players: [Waiter; 2],
    accepted: [bool; 2],
    until: Instant,
    rematch: Duration,
    /// Both accepted: the duel is being started, and no clock ends this.
    /// A player who leaves or declines still does.
    starting: bool,
}

impl Offer {
    fn side_of(&self, ticket: u64) -> Option<usize> {
        self.players
            .iter()
            .position(|player| player.ticket == ticket)
    }
}

#[derive(Debug, Default)]
struct State {
    /// In queue order: the front is first.
    waiting: Vec<Waiter>,
    offers: Vec<Offer>,
    apart: Vec<Apart>,
    last_ticket: u64,
    /// Whether the task that watches the clocks is running.
    ticking: bool,
    offered: u64,
    matched: u64,
}

impl State {
    /// Ends an offer that gave no duel. Each player in `leaves` is out; the
    /// others go back to the front.
    fn fail(&mut self, offer: Offer, leaves: [bool; 2]) {
        let Offer {
            players, rematch, ..
        } = offer;
        self.apart.push(Apart {
            accounts: [players[0].candidate.account, players[1].candidate.account],
            until: Instant::now() + rematch,
        });
        let [a, b] = players;
        // The second first, so that the first ends up in front of it.
        for (player, out) in [(b, leaves[1]), (a, leaves[0])] {
            player.tell(ServerMsg::DuelQueue { waiting: !out });
            if !out {
                self.waiting.insert(0, player);
            }
        }
    }

    /// Takes the player of `ticket` out, wherever it is. An offer it is in
    /// is over, even one whose duel is being started.
    fn remove(&mut self, ticket: u64) {
        self.waiting.retain(|waiter| waiter.ticket != ticket);
        let found = self
            .offers
            .iter()
            .enumerate()
            .find_map(|(at, offer)| Some((at, offer.side_of(ticket)?)));
        // Book ch. 6 (`let ... else`): no offer, nothing more to do.
        let Some((at, side)) = found else {
            return;
        };
        let offer = self.offers.remove(at);
        self.fail(offer, [side == 0, side == 1]);
    }

    /// The ticket of the account's place, if it has one.
    fn ticket_of(&self, account: i64) -> Option<u64> {
        self.waiting
            .iter()
            .chain(self.offers.iter().flat_map(|offer| &offer.players))
            .find(|waiter| waiter.candidate.account == account)
            .map(|waiter| waiter.ticket)
    }

    fn waiter_mut(&mut self, ticket: u64) -> Option<&mut Waiter> {
        self.waiting
            .iter_mut()
            .chain(self.offers.iter_mut().flat_map(|offer| &mut offer.players))
            .find(|waiter| waiter.ticket == ticket)
    }

    /// Looks at the clocks, then offers every pair that can be made.
    fn advance(&mut self, rooms: &Rooms, catalog: &Catalog) {
        let now = Instant::now();
        let settings = rooms.settings();
        // Book ch. 13 (closures): `position` finds the first expired offer;
        // taking one at a time leaves the list free for `fail` to change.
        while let Some(at) = self
            .offers
            .iter()
            .position(|offer| !offer.starting && now >= offer.until)
        {
            let offer = self.offers.remove(at);
            let leaves = offer.accepted.map(|accepted| !accepted);
            self.fail(offer, leaves);
        }
        self.apart.retain(|kept| now < kept.until);
        // A duel that started some other way takes the place.
        self.waiting.retain(|waiter| {
            let playing = rooms.duels().contains(waiter.candidate.account);
            if playing {
                waiter.tell(ServerMsg::DuelQueue { waiting: false });
            }
            !playing
        });

        let (Some(outline), Some(bank)) = (catalog.rules_outline(), catalog.duel_bank()) else {
            return;
        };
        let chosen = {
            let candidates: Vec<&Candidate> = self.waiting.iter().map(|w| &w.candidate).collect();
            pairs(
                &candidates,
                &self.apart,
                now,
                settings.duel_widen,
                |i, j| {
                    let (a, b) = (&self.waiting[i], &self.waiting[j]);
                    topics(outline, bank, a.duelist(), b.duelist()).len() >= MIN_TOPICS
                },
            )
        };
        if chosen.is_empty() {
            return;
        }
        // Book ch. 6 (`Option`): `take` moves a player out of its slot and
        // leaves `None`; `flatten` then keeps those still waiting, in order.
        let mut slots: Vec<Option<Waiter>> = self.waiting.drain(..).map(Some).collect();
        let seconds = u8::try_from(settings.duel_accept.as_millis().div_ceil(1000));
        let seconds = seconds.unwrap_or(u8::MAX);
        for [i, j] in chosen {
            // The pairs share no index, so both are still there.
            let (Some(a), Some(b)) = (slots[i].take(), slots[j].take()) else {
                continue;
            };
            let duel = rooms.duels().reserve();
            for player in [&a, &b] {
                player.tell(ServerMsg::DuelFound { duel, seconds });
            }
            self.offers.push(Offer {
                duel,
                players: [a, b],
                accepted: [false; 2],
                until: now + settings.duel_accept,
                rematch: settings.duel_rematch,
                starting: false,
            });
            self.offered += 1;
        }
        self.waiting = slots.into_iter().flatten().collect();
    }
}

/// The queue of one server.
// Book ch. 16 (`Arc<Mutex<T>>`): every connection and the clock task share
// one state. A plain `std` mutex: nothing awaits while it is locked.
#[derive(Debug, Clone, Default)]
pub(crate) struct Queue {
    state: Arc<Mutex<State>>,
}

impl Queue {
    fn lock(&self) -> MutexGuard<'_, State> {
        // Poisoned only by a panic while locked; the lists are still usable.
        self.state.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Gives the account its one place. A second join keeps the position and
    /// the time waited, and the newer connection gets the messages. Call
    /// [`advance`] afterwards to pair.
    pub(crate) fn join(&self, joiner: Joiner) -> Place {
        let Joiner {
            account,
            rating,
            progress,
            track,
            hidden,
        } = joiner;
        let (outbox, inbox) = mpsc::channel(OUTBOX);
        let mut state = self.lock();
        state.last_ticket += 1;
        let ticket = state.last_ticket;
        let old = state.ticket_of(account);
        let existing = match old {
            Some(old) => state.waiter_mut(old),
            None => None,
        };
        match existing {
            Some(waiter) => {
                waiter.candidate.rating = rating;
                waiter.candidate.hidden = hidden;
                waiter.progress = progress;
                waiter.track = track;
                waiter.ticket = ticket;
                waiter.outbox = outbox;
            }
            None => state.waiting.push(Waiter {
                candidate: Candidate {
                    account,
                    rating,
                    since: Instant::now(),
                    hidden,
                },
                progress,
                track,
                ticket,
                outbox,
            }),
        }
        Place {
            queue: self.clone(),
            ticket,
            inbox,
        }
    }

    /// Takes the places of accounts whose duel just started. They are sent
    /// nothing: `DuelStarted` says it, and a second message would race it.
    pub(crate) fn remove_accounts(&self, accounts: [i64; 2]) {
        let playing = |waiter: &Waiter| accounts.contains(&waiter.candidate.account);
        let mut state = self.lock();
        state.waiting.retain(|waiter| !playing(waiter));
        // Their offers end here, one being started too, and a third player
        // in one waits again. The offer of this very duel is gone already:
        // [`Starting::claim`] took it.
        while let Some(at) = state
            .offers
            .iter()
            .position(|offer| offer.players.iter().any(playing))
        {
            for player in state.offers.remove(at).players {
                if !playing(&player) {
                    player.tell(ServerMsg::DuelQueue { waiting: true });
                    state.waiting.insert(0, player);
                }
            }
        }
    }

    /// How many accounts have a place, offered ones included.
    pub(crate) fn len(&self) -> usize {
        let state = self.lock();
        state.waiting.len() + 2 * state.offers.len()
    }
}

/// Pairs whoever can be paired now, and keeps a task looking at the clocks
/// while anyone has a place.
pub(crate) fn advance(rooms: &Arc<Rooms>, catalog: &Arc<Catalog>) {
    let queue = rooms.duels().queue();
    let mut state = queue.lock();
    state.advance(rooms, catalog);
    if state.ticking || (state.waiting.is_empty() && state.offers.is_empty()) {
        return;
    }
    state.ticking = true;
    let (queue, rooms, catalog) = (queue.clone(), Arc::clone(rooms), Arc::clone(catalog));
    // Book ch. 17 (tasks): one task for the whole queue, gone when it is
    // empty. The next join starts another.
    tokio::spawn(async move {
        loop {
            tokio::time::sleep(rooms.settings().duel_queue_tick).await;
            let mut state = queue.lock();
            state.advance(&rooms, &catalog);
            if state.waiting.is_empty() && state.offers.is_empty() {
                // Under the same lock as the check, so no join is missed.
                state.ticking = false;
                break;
            }
        }
    });
}

/// One connection's place in the queue.
#[derive(Debug)]
pub(crate) struct Place {
    queue: Queue,
    ticket: u64,
    inbox: mpsc::Receiver<ServerMsg>,
}

/// What an accept led to.
pub(crate) enum Accept {
    /// There is no such offer for this player.
    Refused,
    /// The other has not answered yet.
    Waiting,
    /// Both accepted: start the duel.
    // Book ch. 15 (`Box<T>`): the big value lives on the heap, so the other
    // variants do not pay for its size.
    Ready(Box<Starting>),
}

impl Place {
    pub(crate) fn accept(&self, duel: DuelId) -> Accept {
        let mut state = self.queue.lock();
        let found = state
            .offers
            .iter_mut()
            .filter(|offer| offer.duel == duel && !offer.starting)
            .find_map(|offer| {
                let side = offer.side_of(self.ticket)?;
                Some((offer, side))
            });
        let Some((offer, side)) = found else {
            return Accept::Refused;
        };
        offer.accepted[side] = true;
        if offer.accepted != [true; 2] {
            return Accept::Waiting;
        }
        offer.starting = true;
        Accept::Ready(Box::new(Starting {
            queue: self.queue.clone(),
            duel,
            accounts: [0, 1].map(|i| offer.players[i].candidate.account),
            claimed: None,
        }))
    }

    /// Turns the offer down and leaves the queue, which cancels a duel
    /// still being started. `false` if there is no such offer for this
    /// player.
    pub(crate) fn decline(&self, duel: DuelId) -> bool {
        let mut state = self.queue.lock();
        let offered = state
            .offers
            .iter()
            .any(|offer| offer.duel == duel && offer.side_of(self.ticket).is_some());
        if offered {
            state.remove(self.ticket);
        }
        offered
    }

    /// The account's mutes and blocks changed while it waits.
    pub(crate) fn set_hidden(&self, hidden: HashSet<i64>) {
        if let Some(waiter) = self.queue.lock().waiter_mut(self.ticket) {
            waiter.candidate.hidden = hidden;
        }
    }
}

// Book ch. 15 (`Drop`): however the connection lets go (leaving, a lesson, a
// lost network), the place goes with it.
impl Drop for Place {
    fn drop(&mut self) {
        // Closed before the lock is taken: [`Starting::settle`] then sees a
        // player who is leaving an offer it has claimed.
        self.inbox.close();
        self.queue.lock().remove(self.ticket);
    }
}

/// The next message of the queue; never completes without a place. `None`
/// means the queue gave the place up.
pub(crate) async fn next(place: &mut Option<Place>) -> Option<ServerMsg> {
    match place {
        Some(place) => place.inbox.recv().await,
        None => std::future::pending().await,
    }
}

/// An offer both accepted. It stays in the queue while the duel is read from
/// the database, so a player can still leave it; [`Starting::claim`] is the
/// point of no return. Dropping it unsettled puts the players back.
pub(crate) struct Starting {
    queue: Queue,
    duel: DuelId,
    accounts: [i64; 2],
    /// The offer, once [`Starting::claim`] took it out of the queue.
    claimed: Option<Offer>,
}

impl Starting {
    /// Starts the rated duel. A mute or block given since the offer stops
    /// it, and the players only read that they are waiting again (ADR 027).
    /// It owns what it uses, to run as a task of its own.
    pub(crate) async fn run(mut self, rooms: Arc<Rooms>, pool: PgPool, catalog: Arc<Catalog>) {
        let started = match hidden_between(&pool, self.accounts).await {
            Ok(false) => duel::start_as(
                &rooms,
                &pool,
                &catalog,
                self.accounts,
                true,
                Some(self.duel),
                || self.claim(),
            )
            .await
            .is_ok(),
            Ok(true) => false,
            Err(error) => {
                tracing::error!("{error}");
                false
            }
        };
        self.settle(started);
        if !started {
            // The players who are back need the clock, which may have
            // stopped if the queue was empty without them.
            advance(&rooms, &catalog);
        }
    }

    /// Takes the offer out of the queue, right before its duel is
    /// registered. `false` if somebody left while it was being read.
    // Book ch. 16 (`Mutex<T>`): looking and taking happen under one lock, so
    // a player leaves either before this, and there is no duel, or after it.
    fn claim(&mut self) -> bool {
        let mut state = self.queue.lock();
        let at = state.offers.iter().position(|o| o.duel == self.duel);
        // Book ch. 6 (`Option::map`): taken only if it is still there.
        self.claimed = at.map(|at| state.offers.remove(at));
        self.claimed.is_some()
    }

    fn settle(&mut self, started: bool) {
        let mut state = self.queue.lock();
        let duel = self.duel;
        let offer = self.claimed.take().or_else(|| {
            let at = state.offers.iter().position(|o| o.duel == duel)?;
            Some(state.offers.remove(at))
        });
        // None left: settled before, or somebody left while it was starting.
        let Some(offer) = offer else {
            return;
        };
        if !started {
            // Nobody to put back for a player who left after the claim.
            let gone = [0, 1].map(|i| offer.players[i].outbox.is_closed());
            state.fail(offer, gone);
            return;
        }
        state.matched += 1;
        let waited_secs = offer
            .players
            .iter()
            .map(|player| player.candidate.since.elapsed().as_secs())
            .max();
        // Counts only, never a name, an id or a rating (ADR 057).
        tracing::info!(
            offered = state.offered,
            matched = state.matched,
            waited_secs,
            "duel queue counts"
        );
    }
}

impl Drop for Starting {
    fn drop(&mut self) {
        self.settle(false);
    }
}

/// Whether either of the two does not hear the other, as stored now.
pub(crate) async fn hidden_between(pool: &PgPool, [a, b]: [i64; 2]) -> Result<bool, SafetyError> {
    for (one, other) in [(a, b), (b, a)] {
        let hidden = db::limited(pool, async |tx| safety::hidden_for(&mut **tx, one).await).await?;
        if hidden.contains(&Who::Account(other)) {
            return Ok(true);
        }
    }
    Ok(false)
}

#[cfg(test)]
mod tests {
    use super::*;

    const EVERY: fn(usize, usize) -> bool = |_, _| true;

    fn player(account: i64, rating: u32, since: Instant) -> Candidate {
        Candidate {
            account,
            rating,
            since,
            hidden: HashSet::new(),
        }
    }

    fn paired(
        players: &[Candidate],
        apart: &[Apart],
        now: Instant,
        topics: impl Fn(usize, usize) -> bool,
    ) -> Vec<[usize; 2]> {
        let players: Vec<&Candidate> = players.iter().collect();
        pairs(&players, apart, now, WIDEN, topics)
    }

    /// Accounts 1 and 2 in one offer that both accepted.
    fn starting() -> (Queue, [Place; 2], Starting) {
        let queue = Queue::default();
        let places = [1, 2].map(|account| {
            queue.join(Joiner {
                account,
                rating: 1_200,
                progress: Progress::default(),
                track: None,
                hidden: HashSet::new(),
            })
        });
        let duel = DuelId(1);
        {
            let mut state = queue.lock();
            let mut waiting = state.waiting.drain(..);
            let (Some(a), Some(b)) = (waiting.next(), waiting.next()) else {
                panic!("two players wait");
            };
            drop(waiting);
            state.offers.push(Offer {
                duel,
                players: [a, b],
                accepted: [false; 2],
                until: Instant::now() + ACCEPT,
                rematch: REMATCH,
                starting: false,
            });
        }
        assert!(matches!(places[0].accept(duel), Accept::Waiting));
        let Accept::Ready(starting) = places[1].accept(duel) else {
            panic!("both accepted");
        };
        (queue, places, *starting)
    }

    const BACK: ServerMsg = ServerMsg::DuelQueue { waiting: true };

    #[test]
    fn a_player_who_leaves_or_declines_cancels_a_duel_being_started() {
        for decline in [false, true] {
            for leaver in [0, 1] {
                let (queue, places, mut starting) = starting();
                let [a, b] = places;
                let (leaving, mut staying) = if leaver == 0 { (a, b) } else { (b, a) };
                if decline {
                    assert!(leaving.decline(starting.duel));
                }
                drop(leaving);
                assert!(!starting.claim(), "no duel after that");
                assert_eq!(staying.inbox.try_recv(), Ok(BACK));
                assert_eq!(queue.len(), 1);
            }
        }
    }

    #[test]
    fn a_duel_that_starts_another_way_cancels_the_one_being_started() {
        let (queue, [_a, mut b], mut starting) = starting();
        queue.remove_accounts([1, 3]);
        assert!(!starting.claim());
        assert_eq!(b.inbox.try_recv(), Ok(BACK));
        assert_eq!(queue.len(), 1);
    }

    #[test]
    fn a_claimed_offer_cannot_be_left_and_comes_back_if_no_duel_follows() {
        let (queue, [mut a, mut b], mut starting) = starting();
        assert!(starting.claim());
        assert!(!a.decline(starting.duel), "too late");
        assert!(b.inbox.try_recv().is_err());
        // Nothing registered the duel: both wait again.
        drop(starting);
        assert_eq!(a.inbox.try_recv(), Ok(BACK));
        assert_eq!(b.inbox.try_recv(), Ok(BACK));
        assert_eq!(queue.len(), 2);
    }

    #[test]
    fn a_player_gone_after_the_claim_does_not_come_back() {
        let (queue, [a, mut b], mut starting) = starting();
        assert!(starting.claim());
        drop(a);
        drop(starting);
        assert_eq!(b.inbox.try_recv(), Ok(BACK));
        assert_eq!(queue.len(), 1);
    }

    #[test]
    fn the_difference_allowed_grows_with_the_wait() {
        let start = Instant::now();
        let at = |secs| start + Duration::from_secs(secs);
        for (gap, first_second) in [
            (100, 0),
            (101, 10),
            (200, 10),
            (201, 20),
            (600, 50),
            (5_000, 60),
        ] {
            let two = [player(1, 1_000, start), player(2, 1_000 + gap, start)];
            assert_eq!(
                paired(&two, &[], at(first_second), EVERY),
                [[0, 1]],
                "{gap}"
            );
            if first_second > 0 {
                assert!(
                    paired(&two, &[], at(first_second - 1), EVERY).is_empty(),
                    "{gap}"
                );
            }
        }
        // The longer wait of the two is the one that counts.
        let two = [player(1, 1_000, start), player(2, 1_300, at(20))];
        assert_eq!(paired(&two, &[], at(20), EVERY), [[0, 1]]);
    }

    #[test]
    fn the_closest_go_first_and_the_front_wins_a_tie() {
        let now = Instant::now();
        let players = [
            player(1, 1_200, now),
            player(2, 1_290, now),
            player(3, 1_280, now),
        ];
        assert_eq!(paired(&players, &[], now, EVERY), [[1, 2]]);
        let equal = [1, 2, 3].map(|account| player(account, 1_200, now));
        assert_eq!(paired(&equal, &[], now, EVERY), [[0, 1]]);
    }

    #[test]
    fn a_mute_a_block_and_a_fresh_offer_keep_two_apart() {
        let now = Instant::now();
        let mut two = [player(1, 1_200, now), player(2, 1_200, now)];
        for hider in [0, 1] {
            let other = two[1 - hider].account;
            two[hider].hidden.insert(other);
            assert!(paired(&two, &[], now, EVERY).is_empty());
            two[hider].hidden.clear();
        }
        let apart = [Apart {
            accounts: [2, 1],
            until: now + REMATCH,
        }];
        assert!(paired(&two, &apart, now, EVERY).is_empty());
        assert_eq!(paired(&two, &apart, now + REMATCH, EVERY), [[0, 1]]);
    }

    #[test]
    fn six_players_are_paired_by_rating_topics_and_blocks() {
        let now = Instant::now();
        let mut players = [
            player(1, 1_000, now),
            player(2, 1_010, now),
            player(3, 1_050, now),
            player(4, 1_500, now),
            player(5, 1_590, now),
            player(6, 3_000, now),
        ];
        players[0].hidden.insert(2);
        // The second and the third have too few topics in common.
        let topics = |i, j| (i, j) != (1, 2);
        assert_eq!(paired(&players, &[], now, topics), [[0, 2], [3, 4]]);
        // After a minute the two left over may meet, however far apart.
        let later = now + 6 * WIDEN;
        let left = [players[1].clone(), players[5].clone()];
        assert_eq!(paired(&left, &[], later, EVERY), [[0, 1]]);
    }
}
