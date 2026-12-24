//! The friendship side of one account's connection (M5, ADR 055). The
//! connection loop never waits for these queries:
//!
//! - what the player asks for runs, one at a time, in a task of its own;
//! - the lists are read in another task when something says they may have
//!   changed, at most once per second, and sent only if they differ from what
//!   the client has.
//!
//! None of it goes through the room's outbox, so a busy friends list never
//! fills it (and a full outbox is what disconnects a player).

use std::collections::HashSet;
use std::sync::Arc;
use std::time::Duration;

use lambdaria_shared::friends::{FriendLists, FriendRefusal};
use lambdaria_shared::protocol::ServerMsg;
use sqlx::PgPool;
use tokio::sync::mpsc;
use tokio::task::JoinHandle;
use tokio::time::Instant;

use crate::friends::{self, Accepted, Asked, FriendError, RequestLimit};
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
}

impl Worker {
    /// Does one action and tells whoever's lists it may have changed.
    /// `Some` is the refusal to send back.
    async fn run(&self, action: Action) -> Option<FriendRefusal> {
        match self.act(action).await {
            Ok(refusal) => refusal,
            Err(error) => {
                // A fixed text, with no account data (ADR 010).
                tracing::error!("{error}");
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
    pool: PgPool,
    account: i64,
    /// To the worker task, which does the actions in order.
    actions: mpsc::Sender<Action>,
    refusals: mpsc::Receiver<FriendRefusal>,
    /// Gets a `()` when the lists may have changed.
    news: mpsc::Receiver<()>,
    reading: Option<JoinHandle<Read>>,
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
    ) -> FriendLink {
        let news = watchers.watch_friends(account);
        let (actions, mut waiting) = mpsc::channel(MAX_WAITING);
        let (answer, refusals) = mpsc::channel(MAX_WAITING);
        let worker = Worker {
            pool: pool.clone(),
            account,
            watchers,
            limit,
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
            pool,
            account,
            actions,
            refusals,
            news,
            reading: None,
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
                Some(()) = self.news.recv() => self.list_due = true,
                Some(refusal) = self.refusals.recv() => return Event::Refused(refusal),
                read = finished(&mut self.reading) => {
                    self.reading = None;
                    return Event::Read(read);
                }
                () = tokio::time::sleep_until(self.next_list),
                    if self.list_due && self.reading.is_none() =>
                {
                    self.list_due = false;
                    self.reading = Some(tokio::spawn(read(self.pool.clone(), self.account)));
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
        if self.friends.as_ref() != Some(&friends) {
            self.friends = Some(friends);
            self.here_due = true;
        }
        if self.told.as_ref() == Some(&lists) {
            return None;
        }
        self.told = Some(lists.clone());
        self.next_list = Instant::now() + PAUSE;
        Some(ServerMsg::Friends(lists))
    }

    /// Takes in which friends the room has, and gives the frame to send, if
    /// any.
    pub(crate) fn learn_here(
        &mut self,
        ids: Vec<lambdaria_shared::protocol::PlayerId>,
    ) -> Option<ServerMsg> {
        if self.told_here.as_ref() == Some(&ids) {
            return None;
        }
        self.told_here = Some(ids.clone());
        self.next_here = Instant::now() + PAUSE;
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

async fn read(pool: PgPool, account: i64) -> Read {
    // The ids first: if a friendship ends in between, the lists, read later,
    // are the newer of the two, and the news of it brings another read.
    let friends = friends::friend_ids(&pool, account).await?;
    let lists = friends::list(&pool, account).await?;
    Ok((lists, friends.into_iter().map(Who::Account).collect()))
}
