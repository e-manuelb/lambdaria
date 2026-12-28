//! The quiz duel on the server (M6 Tasks 5 to 7, ADR 056 and 057).
//!
//! Each duel is a Tokio task ([`task`]) that owns the rules' state and its
//! clock. This module is the way to it: a registry that finds a duel by
//! account, and the [`Link`] a connection plays through. Other code never
//! touches a duel's state, it only sends the task messages.

pub(crate) mod questions;
pub(crate) mod queue;
pub(crate) mod record;
mod task;

use std::collections::HashMap;
use std::fmt;
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Duration;

use lambdaria_shared::content::{Lang, Track};
use lambdaria_shared::duel::{Draft, MIN_TOPICS, Opening, opening};
use lambdaria_shared::progress::Progress;
use lambdaria_shared::protocol::{DuelId, DuelPlayer, Gesture, Pick, ServerMsg};
use sqlx::PgPool;
use tokio::sync::mpsc;

use crate::auth::{Account, AuthError};
use crate::content::store::{Catalog, lang_of};
use crate::rooms::{Notice, Rooms};
use crate::study::Rng;
use crate::{db, progress, ws};

use self::questions::{Duelist, Topic, draw, topics};
use self::queue::Queue;
use self::record::Records;
use self::task::{Player, Setup, Task, Times};

/// Messages waiting for one player. A full queue counts as a lost
/// connection: the task never waits for a player.
const PLAYER_QUEUE: usize = 32;
/// Messages waiting for a duel's task, from both connections.
const TASK_QUEUE: usize = 32;
/// The longest a shutdown waits for the duels to say they are over.
const SHUTDOWN_WAIT: Duration = Duration::from_secs(2);
/// Then it gives the connections this long to write that to their sockets.
const SHUTDOWN_FLUSH: Duration = Duration::from_millis(500);

/// What a duel's task is told.
// Book ch. 16 (message passing): the task owns its state; these are the
// only things that can happen to it from outside.
#[derive(Debug)]
pub(crate) enum Command {
    /// A connection of `account` wants the duel's messages.
    Attach {
        account: i64,
        /// The connection's seat number: a higher one is newer.
        number: u64,
        /// Whether the connection was there when the duel began.
        fresh: bool,
        outbox: mpsc::Sender<ServerMsg>,
    },
    /// Something a player did.
    Play {
        account: i64,
        number: u64,
        play: Play,
    },
    /// The server calls the duel off.
    Cancel,
}

/// A player's duel message, once decoded.
#[derive(Debug)]
pub(crate) enum Play {
    Draft { step: u8, topic: u8 },
    Answer { round: u8, pick: Pick },
    Gesture(Gesture),
    Leave,
}

/// Why a duel did not start.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StartError {
    /// No content with questions is loaded.
    NoContent,
    /// Not two accounts with a finished profile.
    NotAvailable,
    /// One of the two is in a duel already.
    InDuel,
    /// Fewer than three topics in common.
    TooFewTopics,
    /// The questions of the topics could not be dealt.
    NoQuestions,
    /// The accounts or their progress could not be read.
    Database,
    /// The server is shutting down.
    ShuttingDown,
    /// The invite being accepted, or the queue's offer being started,
    /// stopped being open.
    Withdrawn,
}

impl fmt::Display for StartError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            StartError::NoContent => "no content to duel with",
            StartError::NotAvailable => "the player cannot be had",
            StartError::InDuel => "already in a duel",
            StartError::TooFewTopics => "too few topics in common",
            StartError::NoQuestions => "the questions could not be dealt",
            StartError::Database => "the players could not be read",
            StartError::ShuttingDown => "the server is shutting down",
            StartError::Withdrawn => "the invite or offer is no longer open",
        })
    }
}

// Book ch. 9 (errors): a type with `Debug` and `Display` can be an `Error`.
impl std::error::Error for StartError {}

/// The duels going on, found by account.
#[derive(Debug, Default)]
pub(crate) struct Duels {
    // Book ch. 16 (`Arc<Mutex<T>>`): the registry and every task's `Entry`
    // share the map. It is a plain `std` mutex: nothing awaits while it is
    // locked.
    registry: Arc<Mutex<Registry>>,
    /// Who waits for an opponent.
    queue: Queue,
    /// Saves the ratings of the queue duels that end.
    records: Records,
}

#[derive(Debug, Default)]
struct Registry {
    by_account: HashMap<i64, Running>,
    last_id: u32,
    started: u64,
    finished: u64,
    cancelled: u64,
    /// Set by a shutdown: no more duels start.
    closing: bool,
}

#[derive(Debug)]
struct Running {
    duel: DuelId,
    inbox: mpsc::Sender<Command>,
}

fn lock(registry: &Mutex<Registry>) -> MutexGuard<'_, Registry> {
    // A poisoned lock means a thread panicked while holding it; the map is
    // still consistent, as every change to it is a single call.
    registry.lock().unwrap_or_else(|e| e.into_inner())
}

impl Registry {
    /// Counts only, never a name, an id or a question (ADR 057).
    fn log(&self) {
        tracing::info!(
            started = self.started,
            finished = self.finished,
            cancelled = self.cancelled,
            "duel counts"
        );
    }
}

/// A duel's place in the registry, held by its task. Dropping it forgets the
/// duel.
#[derive(Debug)]
pub(crate) struct Entry {
    registry: Arc<Mutex<Registry>>,
    duel: DuelId,
    accounts: [i64; 2],
    open: bool,
}

impl Entry {
    /// Forgets the duel. Only the first call counts.
    fn close(&mut self, cancelled: bool) {
        if !self.open {
            return;
        }
        self.open = false;
        let mut registry = lock(&self.registry);
        for account in self.accounts {
            registry.by_account.remove(&account);
        }
        if cancelled {
            registry.cancelled += 1;
        } else {
            registry.finished += 1;
        }
        registry.log();
    }
}

// Book ch. 15 (`Drop`): runs however the task ends, a panic or an abort
// included, so no path can leave an account stuck in a duel.
impl Drop for Entry {
    fn drop(&mut self) {
        self.close(true);
    }
}

impl Duels {
    /// Registers a new duel of the two accounts, unless one is in a duel.
    /// Both are checked and inserted under one lock.
    #[cfg(test)]
    pub(crate) fn open(
        &self,
        accounts: [i64; 2],
    ) -> Result<(Entry, mpsc::Receiver<Command>), StartError> {
        self.open_as(None, accounts)
    }

    /// An id for a duel that may start: the queue names it in `DuelFound`.
    pub(crate) fn reserve(&self) -> DuelId {
        let mut registry = lock(&self.registry);
        registry.last_id = registry.last_id.wrapping_add(1);
        DuelId(registry.last_id)
    }

    pub(crate) fn queue(&self) -> &Queue {
        &self.queue
    }

    /// Registers the duel under the id already [`reserve`](Duels::reserve)d,
    /// if there is one.
    fn open_as(
        &self,
        reserved: Option<DuelId>,
        accounts: [i64; 2],
    ) -> Result<(Entry, mpsc::Receiver<Command>), StartError> {
        let (inbox, receiver) = mpsc::channel(TASK_QUEUE);
        let mut registry = lock(&self.registry);
        if registry.closing {
            return Err(StartError::ShuttingDown);
        }
        if accounts
            .iter()
            .any(|account| registry.by_account.contains_key(account))
        {
            return Err(StartError::InDuel);
        }
        let duel = reserved.unwrap_or_else(|| {
            registry.last_id = registry.last_id.wrapping_add(1);
            DuelId(registry.last_id)
        });
        for account in accounts {
            let inbox = inbox.clone();
            registry.by_account.insert(account, Running { duel, inbox });
        }
        registry.started += 1;
        registry.log();
        let entry = Entry {
            registry: Arc::clone(&self.registry),
            duel,
            accounts,
            open: true,
        };
        Ok((entry, receiver))
    }

    /// Whether `account` is in a duel.
    pub(crate) fn contains(&self, account: i64) -> bool {
        lock(&self.registry).by_account.contains_key(&account)
    }

    #[cfg(test)]
    fn sender(&self, account: i64) -> mpsc::Sender<Command> {
        lock(&self.registry).by_account[&account].inbox.clone()
    }

    /// How many accounts are in a duel.
    pub(crate) fn players(&self) -> usize {
        lock(&self.registry).by_account.len()
    }

    /// The link of a connection to the duel of `account`, if it is in one
    /// and the connection is not linked to it yet (`linked`). `number` is
    /// the connection's seat number.
    pub(crate) async fn attach(
        &self,
        account: i64,
        number: u64,
        fresh: bool,
        linked: Option<DuelId>,
    ) -> Option<Link> {
        // The block ends the lock's guard before the `.await` below.
        let (duel, inbox) = {
            let registry = lock(&self.registry);
            let running = registry.by_account.get(&account)?;
            (running.duel, running.inbox.clone())
        };
        if linked == Some(duel) {
            return None;
        }
        let (outbox, receiver) = mpsc::channel(PLAYER_QUEUE);
        let attach = Command::Attach {
            account,
            number,
            fresh,
            outbox,
        };
        // Fails only if the duel just ended: nothing to link to.
        inbox.send(attach).await.ok()?;
        Some(Link {
            duel,
            account,
            number,
            greeted: false,
            inbox,
            outbox: receiver,
        })
    }

    /// Cancels every duel, for a server going down, and waits a moment for
    /// the players to be told. No duel starts afterwards.
    pub(crate) async fn shut_down(&self) {
        let inboxes: Vec<mpsc::Sender<Command>> = {
            let mut registry = lock(&self.registry);
            registry.closing = true;
            registry
                .by_account
                .values()
                .map(|running| running.inbox.clone())
                .collect()
        };
        if !inboxes.is_empty() {
            self.cancel(inboxes).await;
        }
        // A duel that finished just before has its result still on its way.
        self.records.flush().await;
    }

    async fn cancel(&self, inboxes: Vec<mpsc::Sender<Command>>) {
        let ended = async {
            // Each duel is here twice; a second `Cancel` is never read.
            for inbox in &inboxes {
                let _ = inbox.send(Command::Cancel).await;
                inbox.closed().await;
            }
        };
        if tokio::time::timeout(SHUTDOWN_WAIT, ended).await.is_err() {
            tracing::warn!("a duel did not end in time for the shutdown");
        }
        tokio::time::sleep(SHUTDOWN_FLUSH).await;
    }
}

/// One connection's way to its duel.
#[derive(Debug)]
pub(crate) struct Link {
    duel: DuelId,
    account: i64,
    number: u64,
    /// Whether the task has sent this connection anything.
    greeted: bool,
    inbox: mpsc::Sender<Command>,
    outbox: mpsc::Receiver<ServerMsg>,
}

impl Link {
    pub(crate) fn duel(&self) -> DuelId {
        self.duel
    }

    pub(crate) fn greeted(&self) -> bool {
        self.greeted
    }

    /// Passes on something the player did.
    pub(crate) async fn play(&self, play: Play) {
        let command = Command::Play {
            account: self.account,
            number: self.number,
            play,
        };
        // Fails only if the duel just ended, so there is nothing to play.
        let _ = self.inbox.send(command).await;
    }
}

/// The next message of the duel; never completes without a link. `None`
/// means the task dropped this connection, or ended.
// Book ch. 17 (`select!`): the connection waits on this beside its socket,
// and `recv` loses nothing when another branch wins.
pub(crate) async fn next(link: &mut Option<Link>) -> Option<ServerMsg> {
    match link {
        Some(link) => {
            let msg = link.outbox.recv().await;
            link.greeted |= msg.is_some();
            msg
        }
        None => std::future::pending().await,
    }
}

/// One player as read from the database.
struct Contender {
    card: DuelPlayer,
    lang: Lang,
    track: Option<Track>,
    progress: Progress,
}

impl Contender {
    // Book ch. 10 (lifetimes): the view borrows the progress from `self`.
    fn duelist(&self) -> Duelist<'_> {
        Duelist {
            progress: &self.progress,
            track: self.track,
        }
    }
}

async fn read(pool: &PgPool, account: i64) -> Result<Contender, StartError> {
    let row = db::limited(pool, async |tx| Account::load(&mut **tx, account).await)
        .await
        .map_err(|_: AuthError| StartError::Database)?
        .filter(|row| !row.banned)
        .ok_or(StartError::NotAvailable)?;
    let (name, look, lang) = row.player().ok_or(StartError::NotAvailable)?;
    let progress = progress::load(pool, account)
        .await
        .map_err(|_| StartError::Database)?;
    Ok(Contender {
        card: DuelPlayer { name, look },
        lang: lang_of(lang.tag()).unwrap_or(Lang::Pt),
        track: row.track.as_deref().and_then(Track::from_id),
        progress,
    })
}

/// Whether the two accounts could duel, as far as the database says: both
/// have a finished profile and there are topics enough in common. Returns how
/// the first one looks to an opponent.
pub(crate) async fn may_duel(
    pool: &PgPool,
    catalog: &Catalog,
    [first, second]: [i64; 2],
) -> Result<DuelPlayer, StartError> {
    let (Some(outline), Some(bank)) = (catalog.rules_outline(), catalog.duel_bank()) else {
        return Err(StartError::NoContent);
    };
    let a = read(pool, first).await?;
    let b = read(pool, second).await?;
    if topics(outline, bank, a.duelist(), b.duelist()).len() < MIN_TOPICS {
        return Err(StartError::TooFewTopics);
    }
    Ok(a.card)
}

/// Starts a duel between two accounts and tells their connections. `rated`
/// is whether it will count for the rating.
pub(crate) async fn start(
    rooms: &Rooms,
    pool: &PgPool,
    catalog: &Catalog,
    accounts: [i64; 2],
    rated: bool,
) -> Result<DuelId, StartError> {
    start_as(rooms, pool, catalog, accounts, rated, None, || true).await
}

/// [`start`] for an accepted invite, which is never rated. `claim` takes the
/// invite; `false` means it is no longer open, and no duel starts.
pub(crate) async fn start_invited(
    rooms: &Rooms,
    pool: &PgPool,
    catalog: &Catalog,
    accounts: [i64; 2],
    claim: impl FnOnce() -> bool,
) -> Result<DuelId, StartError> {
    start_as(rooms, pool, catalog, accounts, false, None, claim).await
}

/// [`start`], under the id the queue offered it with. `claim` is asked after
/// the database was read and right before the duel is registered.
async fn start_as(
    rooms: &Rooms,
    pool: &PgPool,
    catalog: &Catalog,
    accounts: [i64; 2],
    rated: bool,
    reserved: Option<DuelId>,
    // Book ch. 13 (closures): `FnOnce` may use up what it captured, so it
    // can be called only once.
    claim: impl FnOnce() -> bool,
) -> Result<DuelId, StartError> {
    let [first, second] = accounts;
    if first == second {
        return Err(StartError::NotAvailable);
    }
    let (Some(outline), Some(bank)) = (catalog.rules_outline(), catalog.duel_bank()) else {
        return Err(StartError::NoContent);
    };
    let mut rng = Rng::new(ws::shuffle_seed());
    // Which account is side A is the server's random choice.
    let accounts = if rng.next_u64() & 1 == 0 {
        [first, second]
    } else {
        [second, first]
    };
    let a = read(pool, accounts[0]).await?;
    let b = read(pool, accounts[1]).await?;
    let shared = topics(outline, bank, a.duelist(), b.duelist());
    let langs = [a.lang, b.lang];
    let setup = match opening(shared.len()) {
        Opening::TooFew => return Err(StartError::TooFewTopics),
        Opening::UseAll(_) => {
            Setup::Rounds(draw(&shared, langs, &mut rng).map_err(|_| StartError::NoQuestions)?)
        }
        Opening::Draft { shown } => {
            let drawn: Vec<Topic> = rng
                .order(shared.len())
                .into_iter()
                .take(shown)
                .map(|i| shared[usize::from(i)].clone())
                .collect();
            let draft = Draft::new(drawn.len()).map_err(|_| StartError::NoQuestions)?;
            Setup::Draft(draft, drawn, langs)
        }
    };

    // No `.await` from here on: the invite is still open when the duel is
    // registered. If `open_as` refuses after a race, the invite stays used.
    if !claim() {
        return Err(StartError::Withdrawn);
    }
    let (entry, inbox) = rooms.duels().open_as(reserved, accounts)?;
    let duel = entry.duel;
    // Nobody waits for an opponent while in a duel.
    rooms.duels().queue().remove_accounts(accounts);
    // Nor can the invites they sent be accepted any more.
    rooms.invites().withdraw_duels(&accounts);
    // Told after registering: a connection that joins from here on finds the
    // duel by itself, and an earlier one has its notice.
    let [here_a, here_b] = accounts.map(|account| rooms.notify(account, Notice::Duel));
    let players = [
        Player::new(accounts[0], a.card, here_a),
        Player::new(accounts[1], b.card, here_b),
    ];
    let settings = rooms.settings();
    let times = Times {
        round: settings.duel_round,
        pause: settings.duel_pause,
        step: settings.duel_step,
    };
    // Only a rated duel gets the way to the writer.
    let results = rated.then(|| rooms.duels().records.results(pool));
    let task = Task::new(entry, inbox, players, results, times, setup, rng);
    tokio::spawn(task.run());
    Ok(duel)
}

/// Starts duels and looks at them from outside a connection. The game starts
/// them from the queue and from an invite; this is how the tests do.
#[derive(Debug, Clone)]
pub struct DuelHandle {
    pub(crate) rooms: Arc<Rooms>,
    pub(crate) pool: Option<PgPool>,
    pub(crate) catalog: Option<Arc<Catalog>>,
}

impl DuelHandle {
    /// Starts a duel between two accounts.
    pub async fn start(&self, accounts: [i64; 2], rated: bool) -> Result<DuelId, StartError> {
        let (Some(pool), Some(catalog)) = (&self.pool, &self.catalog) else {
            return Err(StartError::NoContent);
        };
        start(&self.rooms, pool, catalog, accounts, rated).await
    }

    /// Whether `account` is in a duel.
    pub fn in_duel(&self, account: i64) -> bool {
        self.rooms.duels().contains(account)
    }

    /// How many accounts are in a duel.
    pub fn players(&self) -> usize {
        self.rooms.duels().players()
    }

    /// How many accounts have a place in the queue.
    pub fn queued(&self) -> usize {
        self.rooms.duels().queue().len()
    }

    /// Ends every duel before the server stops (ADR 057).
    pub async fn shut_down(&self) {
        self.rooms.duels().shut_down().await;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A task that holds a duel's place and then ends as `end` says.
    async fn run_and_end(panic: bool) -> usize {
        let duels = Duels::default();
        let (entry, _inbox) = duels.open([1, 2]).unwrap();
        assert_eq!(duels.players(), 2);
        let task = tokio::spawn(async move {
            let _entry = entry;
            if panic {
                panic!("the duel task failed");
            }
            std::future::pending::<()>().await;
        });
        if !panic {
            task.abort();
        }
        assert!(task.await.is_err());
        duels.players()
    }

    #[tokio::test]
    async fn a_task_that_panics_leaves_no_entry() {
        assert_eq!(run_and_end(true).await, 0);
    }

    #[tokio::test]
    async fn a_task_that_is_aborted_leaves_no_entry() {
        assert_eq!(run_and_end(false).await, 0);
    }

    #[tokio::test]
    async fn an_account_has_one_duel_at_a_time_and_none_after_a_shutdown() {
        let duels = Duels::default();
        let (entry, _inbox) = duels.open([1, 2]).unwrap();
        assert_eq!(duels.open([2, 3]).err(), Some(StartError::InDuel));
        assert!(!duels.contains(3));
        drop(entry);
        let (entry, _inbox) = duels.open([2, 3]).unwrap();
        drop(entry);
        duels.shut_down().await;
        assert_eq!(duels.open([1, 2]).err(), Some(StartError::ShuttingDown));
    }
}
