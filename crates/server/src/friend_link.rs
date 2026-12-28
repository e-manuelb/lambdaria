//! The friendship side of one account's connection (M5, ADR 055). The
//! connection loop never waits for these queries:
//!
//! - what the player asks for runs, one at a time, in a task of its own;
//! - the lists are read in another task when something says they may have
//!   changed, at most once per second, and sent only if they differ from what
//!   the client has. Where each friend is (F7) and which lesson they are in
//!   (M7) go in the same list, so a friend who moves, or opens or leaves a
//!   lesson, brings a new read.
//!
//! None of it goes through the room's outbox, so a busy friends list never
//! fills it (and a full outbox is what disconnects a player).

use std::collections::HashSet;
use std::sync::Arc;
use std::time::Duration;

use lambdaria_shared::friends::{FriendLists, FriendRefusal};
use lambdaria_shared::protocol::ServerMsg;
use sqlx::PgPool;
use tokio::sync::{Semaphore, mpsc};
use tokio::task::JoinHandle;
use tokio::time::Instant;

use crate::db;
use crate::friends::{self, Accepted, Asked, FriendError, RequestLimit};
use crate::presence::{Presence, Watch};
use crate::safety::{self, Change, Watchers, Who};

/// The least time between two lists, and between two `FriendsHere`.
const PAUSE: Duration = Duration::from_secs(1);
/// The pause before reading again after the database failed.
const RETRY: Duration = Duration::from_secs(5);
/// How many actions may wait for the database. More are answered "slow down".
const MAX_WAITING: usize = 8;

/// What the player asked for. The player named by `Ask` is already resolved
/// to the account, by the room.
#[derive(Debug)]
pub(crate) enum Action {
    Ask(i64),
    Accept(String),
    Decline(String),
    Remove(String),
    Mute(String),
    Block(String),
}

/// What the worker task needs.
struct Worker {
    pool: PgPool,
    account: i64,
    watchers: Arc<Watchers>,
    limit: Arc<RequestLimit>,
    turns: Arc<Semaphore>,
}

impl Worker {
    /// Does one action and tells whoever's lists it may have changed.
    /// `Some` is the refusal to send back.
    async fn run(&self, action: Action) -> Option<FriendRefusal> {
        // Book ch. 16 (shared state): the permit is given back when `_turn`
        // is dropped. The semaphore is never closed, so this cannot fail.
        let _turn = self.turns.acquire().await;
        match self.act(action).await {
            Ok(refusal) => refusal,
            Err(error) => {
                // A fixed text, with no account data (ADR 010).
                tracing::error!("{error}");
                // It may be stored all the same (a time limit at the commit),
                // so the lists are read again.
                self.tell(&[self.account]);
                Some(FriendRefusal::NotAvailable)
            }
        }
    }

    async fn act(&self, action: Action) -> Result<Option<FriendRefusal>, FriendError> {
        let (pool, me) = (&self.pool, self.account);
        let gone = Some(FriendRefusal::NotAvailable);
        // Book ch. 6 (match): every action ends in one refusal or none.
        Ok(match action {
            Action::Ask(other) => match friends::ask(pool, &self.limit, me, other).await? {
                // A request that already waits, or was declined, changes no
                // list, so nothing is sent for it (F3).
                Asked::Pending | Asked::Friends => {
                    self.tell(&[me, other]);
                    None
                }
                Asked::Refused(refusal) => Some(refusal.into()),
            },
            Action::Accept(handle) => match friends::accept(pool, me, &handle).await? {
                Accepted::Friends { other } => {
                    self.tell(&[me, other]);
                    None
                }
                Accepted::Refused(refusal) => Some(refusal.into()),
            },
            Action::Decline(handle) => {
                if !friends::decline(pool, me, &handle).await? {
                    return Ok(gone);
                }
                // Only the one who declined: the sender must see nothing.
                self.tell(&[me]);
                None
            }
            Action::Remove(handle) => {
                let Some(other) = friends::remove(pool, me, &handle).await? else {
                    return Ok(gone);
                };
                self.tell(&[me, other]);
                None
            }
            Action::Mute(handle) => self.hide(Change::Mute, &handle).await?,
            Action::Block(handle) => self.hide(Change::Block, &handle).await?,
        })
    }

    /// A mute or block of the friend under `handle`, through the one rule of
    /// `safety.rs`, which also tells the connections concerned.
    async fn hide(
        &self,
        change: Change,
        handle: &str,
    ) -> Result<Option<FriendRefusal>, FriendError> {
        let gone = Some(FriendRefusal::NotAvailable);
        let Some(other) = friends::friend_of(&self.pool, self.account, handle).await? else {
            return Ok(gone);
        };
        let stored =
            safety::apply_and_tell(&self.pool, &self.watchers, change, self.account, other).await;
        Ok(if stored { None } else { gone })
    }

    fn tell(&self, accounts: &[i64]) {
        for &account in accounts {
            self.watchers.friends_changed(account);
        }
    }
}

/// The lists as read, and who the friends are.
type Read = Result<(FriendLists, HashSet<Who>), FriendError>;

/// What the connection has to do next.
#[derive(Debug)]
pub(crate) enum Event {
    Refused(FriendRefusal),
    Read(Read),
    /// Ask the room which of [`FriendLink::friends`] are in it.
    Here,
}

pub(crate) struct FriendLink {
    turns: Arc<Semaphore>,
    pool: PgPool,
    account: i64,
    /// To the worker task, which does the actions in order.
    actions: mpsc::Sender<Action>,
    refusals: mpsc::Receiver<FriendRefusal>,
    /// Gets a `()` when the lists may have changed.
    news: mpsc::Receiver<()>,
    reading: Option<JoinHandle<Read>>,
    presence: Arc<Presence>,
    /// This connection's registration in `presence`.
    watch: Watch,
    /// Gets a `()` when a friend went somewhere.
    moves: mpsc::Receiver<()>,
    /// The friendships changed while a read was under way, so what it read
    /// may name someone who is no friend any more.
    stale: bool,
    /// The friends, once the first read is in.
    friends: Option<HashSet<Who>>,
    /// A `Welcome` went by and its `Hidden`, the last frame of a join, has
    /// not.
    welcomed: bool,
    list_due: bool,
    here_due: bool,
    next_list: Instant,
    next_here: Instant,
    /// What the client has, to send only what differs; `None` sends anyway.
    told: Option<FriendLists>,
    told_here: Option<Vec<lambdaria_shared::protocol::PlayerId>>,
}

impl FriendLink {
    pub(crate) fn new(
        pool: PgPool,
        account: i64,
        watchers: Arc<Watchers>,
        limit: Arc<RequestLimit>,
        turns: Arc<Semaphore>,
        presence: Arc<Presence>,
    ) -> FriendLink {
        let news = watchers.watch_friends(account);
        let (watch, moves) = presence.watch();
        let (actions, mut waiting) = mpsc::channel(MAX_WAITING);
        let (answer, refusals) = mpsc::channel(MAX_WAITING);
        let worker = Worker {
            pool: pool.clone(),
            account,
            watchers,
            limit,
            turns: turns.clone(),
        };
        // Book ch. 16 (message passing): the task ends once the connection
        // drops `actions` and the queue is empty, so what was asked just
        // before the tab closed is still done.
        tokio::spawn(async move {
            while let Some(action) = waiting.recv().await {
                if let Some(refusal) = worker.run(action).await {
                    // Nobody may be listening any more, and that is fine.
                    let _ = answer.try_send(refusal);
                }
            }
        });
        let now = Instant::now();
        FriendLink {
            turns,
            pool,
            account,
            actions,
            refusals,
            news,
            reading: None,
            presence,
            watch,
            moves,
            stale: false,
            friends: None,
            welcomed: false,
            list_due: false,
            here_due: false,
            next_list: now,
            next_here: now,
            told: None,
            told_here: None,
        }
    }

    /// Queues an action; `Some` when too many wait already.
    pub(crate) fn act(&self, action: Action) -> Option<FriendRefusal> {
        self.actions
            .try_send(action)
            .err()
            .map(|_| FriendRefusal::SlowDown {
                retry_after_secs: 1,
            })
    }

    /// Watches the room's frames on their way to the client. After a join
    /// (`Welcome`, then `Hidden`) both lists are sent again, and an arrival
    /// may be a friend's.
    pub(crate) fn saw(&mut self, msg: &ServerMsg) {
        match msg {
            ServerMsg::Welcome { .. } => self.welcomed = true,
            ServerMsg::Hidden { .. } if self.welcomed => {
                self.welcomed = false;
                (self.told, self.told_here) = (None, None);
                (self.list_due, self.here_due) = (true, true);
            }
            ServerMsg::Joined { .. } => self.here_due = true,
            _ => {}
        }
    }

    /// Completes with the next thing to do.
    // Book ch. 17 (`select!`): the caller may drop this future and call it
    // again. Whatever is under way stays in `self`, so nothing is lost.
    pub(crate) async fn next(&mut self) -> Event {
        loop {
            tokio::select! {
                Some(()) = self.news.recv() => {
                    self.list_due = true;
                    self.stale |= self.reading.is_some();
                }
                // A move leaves a read under way good: its friends are
                // still friends, and the next read has the new place.
                Some(()) = self.moves.recv() => self.list_due = true,
                Some(refusal) = self.refusals.recv() => return Event::Refused(refusal),
                read = finished(&mut self.reading) => {
                    self.reading = None;
                    return Event::Read(read);
                }
                () = tokio::time::sleep_until(self.next_list),
                    if self.list_due && self.reading.is_none() =>
                {
                    self.list_due = false;
                    self.stale = false;
                    let (pool, turns) = (self.pool.clone(), self.turns.clone());
                    let (presence, watcher) = (Arc::clone(&self.presence), self.watch.id);
                    let task = read(pool, self.account, turns, presence, watcher);
                    self.reading = Some(tokio::spawn(task));
                }
                () = tokio::time::sleep_until(self.next_here),
                    if self.here_due && self.friends.is_some() =>
                {
                    self.here_due = false;
                    return Event::Here;
                }
            }
        }
    }

    /// The friends as last read.
    pub(crate) fn friends(&self) -> HashSet<Who> {
        self.friends.clone().unwrap_or_default()
    }

    /// Takes in a read, and gives the frame to send, if any.
    pub(crate) fn learn(&mut self, read: Read) -> Option<ServerMsg> {
        let (lists, friends) = match read {
            Ok(read) => read,
            Err(error) => {
                tracing::error!("{error}");
                self.list_due = true;
                self.next_list = Instant::now() + RETRY;
                return None;
            }
        };
        // Removing and blocking cut presence at once: a list read before
        // the news of one is never sent, but read again.
        // Book ch. 16 (channels): `is_empty` sees news that waits in the
        // channel and that the `select!` above has not taken yet.
        if std::mem::take(&mut self.stale) || !self.news.is_empty() {
            self.list_due = true;
            self.next_list = Instant::now() + PAUSE;
            return None;
        }
        if self.friends.as_ref() != Some(&friends) {
            self.friends = Some(friends);
            self.here_due = true;
        }
        // Also after a read that found nothing new: the pause limits the
        // reads, not only the frames.
        self.next_list = Instant::now() + PAUSE;
        if self.told.as_ref() == Some(&lists) {
            return None;
        }
        self.told = Some(lists.clone());
        Some(ServerMsg::Friends(lists))
    }

    /// Takes in which friends the room has, and gives the frame to send, if
    /// any.
    pub(crate) fn learn_here(
        &mut self,
        ids: Vec<lambdaria_shared::protocol::PlayerId>,
    ) -> Option<ServerMsg> {
        self.next_here = Instant::now() + PAUSE;
        if self.told_here.as_ref() == Some(&ids) {
            return None;
        }
        self.told_here = Some(ids.clone());
        Some(ServerMsg::FriendsHere { ids })
    }
}

/// The answer of the read under way; never while there is none.
async fn finished(reading: &mut Option<JoinHandle<Read>>) -> Read {
    match reading {
        // The outer error is a task that panicked; it is read again.
        Some(task) => task
            .await
            .unwrap_or_else(|_| Err(FriendError::from(sqlx::Error::WorkerCrashed))),
        None => std::future::pending().await,
    }
}

async fn read(
    pool: PgPool,
    account: i64,
    turns: Arc<Semaphore>,
    presence: Arc<Presence>,
    watcher: u64,
) -> Read {
    let _turn = turns.acquire().await;
    // The ids first: if a friendship ends in between, the lists, read later,
    // are the newer of the two, and the news of it brings another read.
    let friends = friends::friend_ids(&pool, account).await?;
    // The places before the lists too: a friend removed in between is not in
    // the lists, and one removed after them was a friend when the place was
    // taken. So nobody gets a place from after a friendship ended.
    let places = presence.look(watcher, &friends);
    // Anything that says where someone studies passes the hide check of
    // ADR 027 (ADR 065). If it cannot be read, no list is built at all.
    let hidden = db::limited(&pool, async |tx| {
        safety::hidden_for(&mut **tx, account).await
    })
    .await?;
    let (mut lists, of) = friends::list_with_ids(&pool, account).await?;
    // Book ch. 13 (`zip`): the entries and their ids, side by side. Only the
    // friends get a place and a lesson, never the requests. A mute hides the
    // lesson one way only, and leaves the place.
    for (entry, id) in lists.friends.iter_mut().zip(of) {
        if let Some(shown) = places.get(&id) {
            entry.online = Some(shown.room.clone());
            // Book ch. 6 (Option): `filter` turns `Some` into `None` when
            // the check fails.
            let heard = !hidden.contains(&Who::Account(id));
            entry.studying = shown.studying.clone().filter(|_| heard);
        }
    }
    Ok((lists, friends.into_iter().map(Who::Account).collect()))
}

#[cfg(test)]
mod tests {
    use lambdaria_shared::protocol::{Lang, PlayerId, RoomKind, RoomName};
    use sqlx::postgres::PgPoolOptions;

    use super::*;

    /// A room change keeps the connection, and the client starts over with
    /// each `Welcome`: what it was told before must be sent again.
    #[tokio::test]
    async fn every_welcome_gets_both_lists_again() {
        // Never connected: nothing here reads the database.
        let pool = PgPoolOptions::new()
            .connect_lazy("postgres://lambdaria@127.0.0.1:1/lambdaria")
            .unwrap();
        let mut link = FriendLink::new(
            pool,
            1,
            Arc::default(),
            Arc::default(),
            Arc::new(Semaphore::new(1)),
            Arc::default(),
        );
        let read = || Ok((FriendLists::default(), HashSet::new()));
        let ids = vec![PlayerId(7)];
        let welcome = ServerMsg::Welcome {
            you: PlayerId(1),
            room: RoomName {
                key: RoomKind::Plaza,
                n: 1,
                lang: Lang::Pt,
                place: None,
            },
            players: Vec::new(),
        };
        assert!(link.learn(read()).is_some());
        assert!(link.learn_here(ids.clone()).is_some());
        // Unchanged: nothing to send.
        assert!(link.learn(read()).is_none());
        assert!(link.learn_here(ids.clone()).is_none());
        link.saw(&welcome);
        link.saw(&ServerMsg::Hidden { ids: Vec::new() });
        assert!(link.list_due && link.here_due);
        assert!(link.learn(read()).is_some());
        assert!(link.learn_here(ids).is_some());
    }

    /// A list read before the news of a removal or a block is not sent.
    #[tokio::test]
    async fn a_read_overtaken_by_news_is_dropped() {
        // Never connected: nothing here reads the database.
        let pool = PgPoolOptions::new()
            .connect_lazy("postgres://lambdaria@127.0.0.1:1/lambdaria")
            .unwrap();
        let watchers = Arc::new(Watchers::default());
        let mut link = FriendLink::new(
            pool,
            1,
            Arc::clone(&watchers),
            Arc::default(),
            Arc::new(Semaphore::new(1)),
            Arc::default(),
        );
        let read = || Ok((FriendLists::default(), HashSet::new()));

        // News still waiting in the channel.
        watchers.friends_changed(1);
        assert!(link.learn(read()).is_none());
        assert!(link.list_due);

        // News the loop takes while a read is under way.
        assert!(link.news.try_recv().is_ok());
        link.reading = Some(tokio::spawn(std::future::pending()));
        watchers.friends_changed(1);
        // One poll: the loop takes the news, then waits.
        let waiting = tokio::time::timeout(Duration::ZERO, link.next()).await;
        assert!(waiting.is_err());
        assert!(link.news.is_empty() && link.stale);
        assert!(link.learn(read()).is_none());

        // The read after it is sent.
        assert!(link.learn(read()).is_some());
    }
}
