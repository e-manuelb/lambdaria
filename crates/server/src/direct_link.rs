//! The direct message side of one account's connection (M5, ADR 059), made
//! as `friend_link` is: the connection loop never waits for these queries.
//!
//! - what the player asks for runs, one at a time and in order, in a task of
//!   its own, which answers over a bounded channel;
//! - the unread conversations are read in another task when something says
//!   they may have changed, at most once per second.
//!
//! None of it goes through the room's outbox.

use std::sync::Arc;
use std::time::Duration;

use lambdaria_shared::chat::{ChatRefusal, ChatText, MessageId};
use lambdaria_shared::direct::{DirectMessage, DirectRefusal, DirectUnread};
use lambdaria_shared::moderation::ReportCategory;
use lambdaria_shared::protocol::ServerMsg;
use lambdaria_shared::report::ReportDetails;
use sqlx::PgPool;
use tokio::sync::{Semaphore, mpsc};
use tokio::task::JoinHandle;
use tokio::time::Instant;

use crate::direct::{self, DirectError, Sent};
use crate::safety::{self, Change, ReportError, Watchers};

/// The least time between two lists of unread conversations.
const PAUSE: Duration = Duration::from_secs(1);
/// The pause before reading again after the database failed.
const RETRY: Duration = Duration::from_secs(5);
/// The least that may wait for the database, whatever the chat burst.
const MIN_WAITING: usize = 8;

/// What the player asked for. The text and the details are already checked.
pub(crate) enum Action {
    Send {
        handle: String,
        text: ChatText,
    },
    History {
        handle: String,
        before: Option<MessageId>,
    },
    Read {
        handle: String,
        upto: MessageId,
    },
    Report {
        handle: String,
        msg: MessageId,
        category: Option<ReportCategory>,
        details: Option<ReportDetails>,
        also_mute: bool,
    },
}

/// What the worker task answers with.
pub(crate) enum Answer {
    /// Send it as it is.
    Frame(ServerMsg),
    /// A message was stored: send the frame and count it.
    Stored(ServerMsg),
    /// A message the database did not take.
    Failed(String),
    /// A sanction the connection had not heard of kept a message out.
    Sanctioned(String),
}

/// What the connection has to do next.
pub(crate) enum Event {
    /// Book ch. 15 (`Box`): an enum is as big as its largest variant, and a
    /// `ServerMsg` is far bigger than the other one. Boxed, it is a pointer.
    Answer(Box<Answer>),
    Unread(Result<Vec<DirectUnread>, DirectError>),
}

/// What the worker task needs.
struct Worker {
    pool: PgPool,
    account: i64,
    watchers: Arc<Watchers>,
    turns: Arc<Semaphore>,
    answers: mpsc::Sender<Answer>,
}

impl Worker {
    /// Does one action and gives the connection what it answers.
    async fn run(&self, action: Action) {
        // Nobody will read a page of history once the connection is gone.
        // What writes is done all the same.
        if matches!(action, Action::History { .. }) && self.answers.is_closed() {
            return;
        }
        // Book ch. 4 (scope): the permit of `act` is given back when `act`
        // returns, so waiting for a slow connection below holds no turn.
        if let Some(answer) = self.act(action).await {
            // Book ch. 16 (channels): `send` waits while the channel is full,
            // so the queue of answers is bounded and none is lost.
            let _ = self.answers.send(answer).await;
        }
    }

    async fn act(&self, action: Action) -> Option<Answer> {
        // Book ch. 16 (shared state): the permit is given back when `_turn`
        // is dropped. The semaphore is never closed, so this cannot fail.
        let _turn = self.turns.acquire().await;
        // Book ch. 6 (match): one arm per thing the player can ask.
        match action {
            Action::Send { handle, text } => Some(self.send(handle, text).await),
            Action::History { handle, before } => Some(self.history(handle, before).await),
            Action::Read { handle, upto } => self.read(handle, upto).await,
            Action::Report {
                handle,
                msg,
                category,
                details,
                also_mute,
            } => {
                let new = safety::NewDirectReport {
                    reporter: self.account,
                    handle: &handle,
                    msg,
                    category,
                    details: details.as_ref(),
                };
                self.report(&new, also_mute).await
            }
        }
    }

    async fn send(&self, handle: String, text: ChatText) -> Answer {
        match direct::send(&self.pool, self.account, &handle, &text).await {
            Ok(Sent::Stored { to, id, at }) => {
                self.watchers.direct_changed(to);
                let message = DirectMessage {
                    id,
                    mine: true,
                    text: text.into_string(),
                    at,
                };
                Answer::Stored(ServerMsg::DirectSent { handle, message })
            }
            Ok(Sent::NotFriend) => refusal(handle, DirectRefusal::NotAvailable),
            Ok(Sent::Sanctioned) => Answer::Sanctioned(handle),
            Ok(Sent::Unsure { to, error }) => {
                tracing::error!("{error}");
                // It may be stored, so the friend's unread are read again.
                self.watchers.direct_changed(to);
                Answer::Failed(handle)
            }
            Err(error) => {
                // A fixed text, with no account data (ADR 010).
                tracing::error!("{error}");
                Answer::Failed(handle)
            }
        }
    }

    async fn history(&self, handle: String, before: Option<MessageId>) -> Answer {
        match direct::page(&self.pool, self.account, &handle, before).await {
            Ok(Some(page)) => Answer::Frame(ServerMsg::DirectPage {
                handle,
                before,
                messages: page.messages,
                more: page.more,
            }),
            Ok(None) => refusal(handle, DirectRefusal::NotAvailable),
            Err(error) => failed(handle, error),
        }
    }

    async fn read(&self, handle: String, upto: MessageId) -> Option<Answer> {
        match direct::mark_read(&self.pool, self.account, &handle, upto).await {
            // The list of unread conversations is the answer.
            Ok(true) => {
                self.watchers.direct_changed(self.account);
                None
            }
            Ok(false) => Some(refusal(handle, DirectRefusal::NotAvailable)),
            Err(error) => Some(failed(handle, error)),
        }
    }

    /// Answers as a report in a room does (`Session::on_report`).
    async fn report(&self, new: &safety::NewDirectReport<'_>, also_mute: bool) -> Option<Answer> {
        let frame = match safety::report_direct(&self.pool, new).await {
            Ok(reported) => {
                if also_mute {
                    let watchers = &self.watchers;
                    safety::apply_and_tell(
                        &self.pool,
                        watchers,
                        Change::Mute,
                        self.account,
                        reported,
                    )
                    .await;
                }
                ServerMsg::Reported
            }
            Err(ReportError::OverLimit { retry_after_secs }) => ServerMsg::ChatRefused {
                reason: ChatRefusal::SlowDown { retry_after_secs },
            },
            Err(ReportError::ForeignMessage) => ServerMsg::ChatRefused {
                reason: ChatRefusal::Invalid,
            },
            // No answer, as in a room: the client's report window says by
            // itself that it could not send.
            Err(error @ ReportError::Db(_)) => {
                tracing::error!("{error}");
                return None;
            }
        };
        Some(Answer::Frame(frame))
    }
}

fn refusal(handle: String, reason: DirectRefusal) -> Answer {
    Answer::Frame(ServerMsg::DirectRefused { handle, reason })
}

/// A history or a read mark the database did not take.
fn failed(handle: String, error: DirectError) -> Answer {
    tracing::error!("{error}");
    let why = ChatRefusal::NotSent;
    refusal(handle, DirectRefusal::Chat { why })
}

pub(crate) struct DirectLink {
    pool: PgPool,
    account: i64,
    turns: Arc<Semaphore>,
    /// To the worker task.
    actions: mpsc::Sender<Action>,
    answers: mpsc::Receiver<Answer>,
    /// Each gets a `()` when the unread conversations may have changed: a
    /// message or a read mark, a friendship, a mute or a block.
    messages: mpsc::Receiver<()>,
    friends: mpsc::Receiver<()>,
    hides: mpsc::Receiver<()>,
    reading: Option<JoinHandle<Result<Vec<DirectUnread>, DirectError>>>,
    /// A `Welcome` went by and its `Hidden`, the last frame of a join, has
    /// not.
    welcomed: bool,
    due: bool,
    next_read: Instant,
    /// What the client has. It starts over, empty, with each `Welcome`, so
    /// an account with no unread message is sent nothing.
    told: Vec<DirectUnread>,
}

impl DirectLink {
    /// `burst` is how many messages the chat limit lets through at once, and
    /// so many may wait.
    pub(crate) fn new(
        pool: PgPool,
        account: i64,
        watchers: Arc<Watchers>,
        turns: Arc<Semaphore>,
        burst: u32,
    ) -> DirectLink {
        let most = usize::try_from(burst)
            .unwrap_or(usize::MAX)
            .clamp(MIN_WAITING, 64);
        let (actions, mut waiting) = mpsc::channel(most);
        let (answer, answers) = mpsc::channel(most);
        let messages = watchers.watch_direct(account);
        let friends = watchers.watch_friends(account);
        let hides = watchers.watch(account);
        let worker = Worker {
            pool: pool.clone(),
            account,
            watchers,
            turns: turns.clone(),
            answers: answer,
        };
        // Book ch. 16 (message passing): the task ends once the connection
        // drops `actions` and the queue is empty, so what was sent just
        // before the tab closed is still stored.
        tokio::spawn(async move {
            while let Some(action) = waiting.recv().await {
                worker.run(action).await;
            }
        });
        DirectLink {
            pool,
            account,
            turns,
            actions,
            answers,
            messages,
            friends,
            hides,
            reading: None,
            welcomed: false,
            due: false,
            next_read: Instant::now(),
            told: Vec::new(),
        }
    }

    /// Queues an action; `false` when too many wait already.
    pub(crate) fn act(&self, action: Action) -> bool {
        self.actions.try_send(action).is_ok()
    }

    /// Watches the room's frames on their way to the client, for joins.
    pub(crate) fn saw(&mut self, msg: &ServerMsg) {
        match msg {
            ServerMsg::Welcome { .. } => self.welcomed = true,
            ServerMsg::Hidden { .. } if self.welcomed => {
                self.welcomed = false;
                self.told = Vec::new();
                self.due = true;
            }
            _ => {}
        }
    }

    /// Completes with the next thing to do.
    // Book ch. 17 (`select!`): the caller may drop this future and call it
    // again. Whatever is under way stays in `self`, so nothing is lost.
    pub(crate) async fn next(&mut self) -> Event {
        loop {
            tokio::select! {
                Some(answer) = self.answers.recv() => return Event::Answer(Box::new(answer)),
                Some(()) = self.messages.recv() => self.due = true,
                Some(()) = self.friends.recv() => self.due = true,
                Some(()) = self.hides.recv() => self.due = true,
                read = finished(&mut self.reading) => {
                    self.reading = None;
                    return Event::Unread(read);
                }
                () = tokio::time::sleep_until(self.next_read),
                    if self.due && self.reading.is_none() =>
                {
                    self.due = false;
                    let (pool, turns) = (self.pool.clone(), self.turns.clone());
                    let account = self.account;
                    self.reading = Some(tokio::spawn(async move {
                        let _turn = turns.acquire().await;
                        direct::unread(&pool, account).await
                    }));
                }
            }
        }
    }

    /// Takes in a read, and gives the frame to send, if any.
    pub(crate) fn learn(
        &mut self,
        read: Result<Vec<DirectUnread>, DirectError>,
    ) -> Option<ServerMsg> {
        let conversations = match read {
            Ok(conversations) => conversations,
            Err(error) => {
                tracing::error!("{error}");
                self.due = true;
                self.next_read = Instant::now() + RETRY;
                return None;
            }
        };
        self.next_read = Instant::now() + PAUSE;
        if self.told == conversations {
            return None;
        }
        self.told = conversations.clone();
        Some(ServerMsg::DirectUnread { conversations })
    }
}

/// The answer of the read under way; never while there is none.
async fn finished(
    reading: &mut Option<JoinHandle<Result<Vec<DirectUnread>, DirectError>>>,
) -> Result<Vec<DirectUnread>, DirectError> {
    match reading {
        // The outer error is a task that panicked; it is read again.
        Some(task) => task
            .await
            .unwrap_or_else(|_| Err(DirectError::from(sqlx::Error::WorkerCrashed))),
        None => std::future::pending().await,
    }
}

#[cfg(test)]
mod tests {
    use sqlx::postgres::PgPoolOptions;

    use super::*;

    /// A history request for no friendship: answered without the database.
    fn nothing() -> Action {
        Action::History {
            handle: "no handle".to_string(),
            before: None,
        }
    }

    /// A connection that reads nothing fills its own queue of answers, and
    /// takes no turn from the others while its task waits there.
    #[tokio::test]
    async fn a_connection_that_does_not_read_holds_no_turn() {
        // Never connected: nothing here reads the database.
        let pool = PgPoolOptions::new()
            .connect_lazy("postgres://lambdaria@127.0.0.1:1/lambdaria")
            .unwrap();
        let turns = Arc::new(Semaphore::new(1));
        let link =
            |account| DirectLink::new(pool.clone(), account, Arc::default(), turns.clone(), 1);
        let (slow, mut other) = (link(1), link(2));
        // One answer more than its queue holds.
        for _ in 0..MIN_WAITING {
            assert!(slow.act(nothing()));
        }
        while slow.answers.len() < MIN_WAITING {
            tokio::task::yield_now().await;
        }
        assert!(slow.act(nothing()));
        // Time for its task to reach the full queue.
        tokio::time::sleep(Duration::from_millis(50)).await;
        assert!(other.act(nothing()));
        let answered = tokio::time::timeout(Duration::from_secs(5), other.next()).await;
        assert!(matches!(answered, Ok(Event::Answer(_))));
    }
}
