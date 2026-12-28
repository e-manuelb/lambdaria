//! The `/ws` WebSocket endpoint: one task per connected client. Each
//! connection joins a plaza, passes the guest's moves, doors, seats and
//! gestures to the room after the rate limit, checks and stores chat
//! messages before the room broadcasts them (ADR 025), applies mutes and
//! blocks and stores reports (ADR 027), also those of a question (ADR
//! 050), sends an account its progress after each `Welcome` (ADR 031),
//! runs the player's study session (ADR 030) and an account's spaced
//! reviews, signs a guest's finished chapters and reads its receipts back
//! (ADR 031), runs the player's solo boss fight (ADR 033), judges where the
//! player may sail and whether an island's arena door opens (ADR 040), and
//! forwards what the room sends back.

use std::collections::{BTreeMap, BTreeSet, HashSet, VecDeque};
use std::sync::Arc;
use std::time::{Duration, Instant};

use axum::extract::ws::{CloseFrame, Message, WebSocket, WebSocketUpgrade, close_code};
use axum::extract::{Query, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use lambdaria_shared::battle::Outcome;
use lambdaria_shared::chat::ChatText;
use lambdaria_shared::content::{IslandRef, Lang as ContentLang, Track};
use lambdaria_shared::crate_version;
use lambdaria_shared::direct::DirectRefusal;
use lambdaria_shared::duel::rating;
use lambdaria_shared::friends::{FriendRefusal, InviteId, InviteKind, InviteRefusal};
use lambdaria_shared::moderation::{QuestionCategory, QuestionPlace, ReportCategory};
use lambdaria_shared::progress::{Missing, Progress, master_done, newly_opened};
use lambdaria_shared::protocol::{
    BossId, BossPick, BossRefusal, CLOSE_NO_RECONNECT, CLOSE_REASON_BANNED, CLOSE_REASON_REPLACED,
    ChatAccess, ChatRefusal, CircleMember, CircleRefusal, ClientMsg, DecodeError, DuelId,
    DuelRefusal, ErrorCode, GroupId, GroupRefusal, Lang, Look, MAX_FRAME_BYTES, MasterId,
    MessageId, MessagePlace, PROTOCOL_VERSION, Pick, PlayerId, ProgressView, QuestionId,
    QuestionReportRefusal, Receipt, ReceiptKind, RoomKind, RoomName, SailRefusal, ServerMsg,
    SlotId, StudyRefusal, decode, encode,
};
use lambdaria_shared::report::ReportDetails;
use lambdaria_shared::world::{self, Barred, Place, Visitor};
use serde::Deserialize;
use sqlx::PgPool;
use tokio::sync::{Semaphore, mpsc, oneshot};
use tokio::task::JoinHandle;

use crate::auth::{self, AuthError, look};
use crate::chat::Stored;
use crate::circle::{CircleLink, CircleName};
use crate::content::store::{Catalog, lang_of};
use crate::direct_link::{self, DirectLink};
use crate::duel::queue::{self, Accept, Joiner};
use crate::duel::record;
use crate::duel::{self, Play, StartError};
use crate::friend_link::{self, FriendLink};
use crate::friends::{self, RequestLimit};
use crate::group::fight::{Act, FightOver, FightSetup};
use crate::group::{self, GroupLink, Newcomer};
use crate::help::HelpLines;
use crate::limit::{ChatBuckets, Flood, RateLimit, Verdict};
use crate::moderation::questions::{self, Judged, JudgedQuestion, QuestionReportError};
use crate::moderation::sanctions::{self, ChatHold, Standing};
use crate::receipt::{self, KeyStore};
use crate::room::{Command, DoorRefused};
use crate::rooms::{Ended, Membership, Notice, Rooms, Seat};
use crate::safety::{self, Change, SafetyError, Watchers, Who};
use crate::{AppState, boss, chat, db, filter, invites, progress, study};

/// Close code sent when the client speaks another protocol version. Codes
/// 4000-4999 are reserved for applications by RFC 6455.
pub const CLOSE_PROTOCOL_MISMATCH: u16 = CLOSE_NO_RECONNECT;

/// How long the server waits, after sending its Close frame, for the
/// client's Close to come back (RFC 6455 section 5.5.1). See
/// [`finish_close`].
const CLOSE_HANDSHAKE: Duration = Duration::from_secs(2);

/// The query string of `/ws`, such as `?lang=en`.
#[derive(Debug, Deserialize)]
pub struct WsQuery {
    /// The guest's language tag. Read as plain text, not as a `Lang`, so an
    /// unknown tag falls back to Portuguese instead of failing the upgrade.
    lang: Option<String>,
}

impl WsQuery {
    /// The language of the plaza to join: the one asked for, or Portuguese
    /// when it is missing or unknown (an M1.5 client sends none).
    fn lang(&self) -> Lang {
        // Book ch. 6 (Option): `and_then` goes on only with a tag, and
        // `unwrap_or_default` takes `Lang::default()`, Portuguese, for any
        // `None` on the way.
        self.lang
            .as_deref()
            .and_then(Lang::from_tag)
            .unwrap_or_default()
    }
}

/// Who joins the plaza: a signed-in account with a finished profile that
/// accepted the current terms plays with its own name, look and language, and
/// may chat; anyone else is a guest.
#[derive(Debug)]
enum Player {
    Guest {
        lang: Lang,
    },
    Account {
        name: String,
        look: Look,
        lang: Lang,
        /// The track chosen at first login (M2): it picks the question,
        /// trap and incident variants the account is asked (ADR 035).
        track: Option<Track>,
        writer: Writer,
        /// The server's limit on friend requests (ADR 055).
        requests: Arc<RequestLimit>,
    },
}

/// What the connection of an account needs to chat.
#[derive(Debug)]
struct Writer {
    account: i64,
    pool: PgPool,
    /// A moderator's mute (M9 Task 5); `None` without one, or once a read of
    /// the sanctions says that it is over. Read by `handle` once the
    /// connection holds the account's seat. Only what the player is told:
    /// `chat::store` asks the database again for every message.
    mute: Option<Wait>,
    /// The rest of a new account's wait; `None` once it is over and a read
    /// of the sanctions found nothing in its place.
    wait: Option<Wait>,
    /// The account has not finished a chapter yet, and must before it may
    /// chat (M3 Task 13). Read when the connection opens and cleared when a
    /// chapter is finished on it.
    needs_lesson: bool,
}

/// A time before which the account may not write, a new account's wait
/// (spec 9) or a mute: when it ends, as the client is told (unix seconds)
/// and on the server's clock.
#[derive(Debug, Clone, Copy)]
struct Wait {
    opens_at: u64,
    // Tokio's clock, so a test can pause it and move it forward.
    until: tokio::time::Instant,
}

// Book ch. 10 (traits): with `From`, `hold.map(Wait::from)` turns what the
// database said into what the connection keeps.
impl From<ChatHold> for Wait {
    fn from(hold: ChatHold) -> Self {
        Wait::read_at(tokio::time::Instant::now(), hold)
    }
}

impl Wait {
    /// `hold`, as the database gave it at `at`: its time left counts from
    /// then, however long the answer took to be used.
    fn read_at(at: tokio::time::Instant, hold: ChatHold) -> Wait {
        Wait {
            opens_at: hold.until,
            until: at + hold.left.max(SHORTEST_HOLD),
        }
    }
}

/// The least a hold read from the database lasts here. The timer may fire a
/// hair before the end by the database's clock; the hold then comes back
/// with almost nothing left, and this keeps the two from asking each other
/// in a tight loop.
const SHORTEST_HOLD: Duration = Duration::from_millis(50);

/// What one check of an account's sanctions needs: nothing of the session, so
/// a check never keeps a player in the room.
#[derive(Debug, Clone)]
struct Checker {
    pool: PgPool,
    account: i64,
    /// One permit per check that may read now ([`Rooms::check_turns`]).
    turns: Arc<Semaphore>,
}

/// What a check found, and when.
#[derive(Debug, Clone, Copy)]
struct Found {
    standing: Standing,
    at: tokio::time::Instant,
}

/// Reads the sanctions of an account beside the loop of its connection: once
/// per `period`, as the notice of a change can be lost (ADR 047), and when a
/// mute or a new account's wait ends, before the client hears that it may
/// write.
///
/// `handle` polls this only while nothing else in its loop is going on, so
/// neither a turn to read nor a connection to the database may be in its
/// hands: it would keep it, or its place in the queue, for as long as a
/// handler is busy, and that handler may be waiting for a connection too. So
/// a task of its own does the read ([`take_turn`]), and this only waits for
/// the answer. The loop, in turn, never waits for a check.
struct Check {
    /// `None` for a guest, who has no sanctions.
    checker: Option<Checker>,
    period: Duration,
    /// When to ask next, if no wait ends before.
    due: tokio::time::Instant,
    /// When it last asked. That question already covers every wait that was
    /// over by then.
    asked_at: Option<tokio::time::Instant>,
    /// The question on its way: one at most for a player, never a row of
    /// late ones.
    asking: Option<Asking>,
}

/// A question on its way to the database.
struct Asking {
    answer: oneshot::Receiver<Result<Found, sqlx::Error>>,
    /// The connection read the sanctions by itself meanwhile, so this answer
    /// may be older than what it knows.
    outdated: bool,
}

impl Check {
    fn new(checker: Option<Checker>, period: Duration) -> Check {
        Check {
            checker,
            period,
            due: tokio::time::Instant::now() + period,
            asked_at: None,
            asking: None,
        }
    }

    /// The connection just read the sanctions itself, after a notice or a
    /// refused message: the answer still on its way may not undo that.
    fn outdate(&mut self) {
        if let Some(asking) = &mut self.asking {
            asking.outdated = true;
        }
    }

    /// When to ask next, if the chat's own timer runs out at `wait_end`. A
    /// wait already asked about does not count: if that read failed, it is
    /// tried again when the next check is due, not in a tight loop.
    fn next_ask(&self, wait_end: Option<tokio::time::Instant>) -> tokio::time::Instant {
        match wait_end {
            Some(end) if self.asked_at.is_none_or(|asked| asked < end) => self.due.min(end),
            _ => self.due,
        }
    }

    /// Completes with the next answer. A read that fails changes nothing for
    /// the player and is tried again a period later: closing would drop every
    /// player at once on a short database fault, and going on gives nobody
    /// more than they had. For a guest it never completes.
    // Book ch. 17 (async): `select!` drops this future whenever another
    // branch wins, and the next turn of the loop calls it again. Nothing is
    // lost, as all it must remember is in `self`: the times are moments, not
    // waits that would start over, and the question stays on its way.
    async fn next(&mut self, wait_end: Option<tokio::time::Instant>) -> Found {
        let Some(checker) = &self.checker else {
            return std::future::pending().await;
        };
        loop {
            if self.asking.is_none() {
                tokio::time::sleep_until(self.next_ask(wait_end)).await;
                self.asked_at = Some(tokio::time::Instant::now());
                // Book ch. 17 (tasks): a spawned task runs whether or not
                // anyone waits for it. It learns that nobody does from its
                // half of the channel, `sender`: that one closes when
                // `answer` is dropped, with the connection.
                let (sender, answer) = oneshot::channel();
                tokio::spawn(take_turn(checker.clone(), sender));
                self.asking = Some(Asking {
                    answer,
                    outdated: false,
                });
            }
            let Some(asking) = &mut self.asking else {
                continue;
            };
            let answer = (&mut asking.answer).await;
            let outdated = asking.outdated;
            self.asking = None;
            self.due = tokio::time::Instant::now() + self.period;
            match answer {
                Ok(Ok(found)) if !outdated => return found,
                // Which of the two is newer is not known: ask again now.
                Ok(Ok(_)) => self.due = tokio::time::Instant::now(),
                // The outer error is a task that ended without an answer: it
                // panicked or was cancelled. A fixed text, with no detail of
                // the account.
                Ok(Err(_)) | Err(_) => {
                    tracing::warn!("checking a player's sanctions failed, trying again later")
                }
            }
        }
    }
}

/// Where a chat line was said: a room, or a lesson circle (M7 Task 6). Both
/// are checked, stored and counted by the same code.
// Book ch. 6 (enums) and ch. 10 (one code for several types of thing): the
// two places differ only in their key and in who relays the line.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Spot {
    Room(RoomName),
    Circle(CircleName),
}

impl Spot {
    /// What `messages.room` holds.
    fn key(&self) -> String {
        match self {
            Spot::Room(room) => chat::room_key(room),
            Spot::Circle(circle) => circle.key(),
        }
    }
}

/// A chat message that passed `Chat::judge`, and where it was said.
struct Line {
    spot: Spot,
    text: ChatText,
}

/// The messages of one connection that nobody has heard yet: one on its way
/// to the database and the others in a row behind it, so they are stored, and
/// heard, in the order they were sent.
///
/// As with a [`Check`], a task of its own does the database's part and the
/// loop only waits for the answer, among everything else: the player walks on
/// while a message is being stored.
struct Lines {
    storing: Option<Storing>,
    waiting: VecDeque<Line>,
    /// The most that may wait.
    most: usize,
}

/// A message on its way to the database.
struct Storing {
    /// Where it was said.
    spot: Spot,
    /// Gives the text back with what the database made of it; `None` for a
    /// message a sanction keeps out (`chat::store`).
    task: JoinHandle<Result<Option<(Stored, ChatText)>, sqlx::Error>>,
}

/// What became of the message that was being stored.
struct Answer {
    spot: Spot,
    stored: Result<Option<(Stored, ChatText)>, sqlx::Error>,
}

impl Lines {
    /// `burst` is how many messages the chat limit lets through at once
    /// (`Settings::chat_messages`), and so many may wait: a whole burst always
    /// fits. The limit then lets one more through every 2 seconds, the
    /// longest a message waits for a lock (`db::limited`), so the row only
    /// fills up when the database is worse than locked.
    fn new(burst: u32) -> Lines {
        Lines {
            storing: None,
            waiting: VecDeque::new(),
            // Book ch. 3 (integers): `usize` may be smaller than `u32` on
            // some machine, so the conversion has to say what happens then.
            most: usize::try_from(burst).unwrap_or(usize::MAX),
        }
    }

    /// How many messages nobody has heard yet.
    fn len(&self) -> usize {
        self.waiting.len() + usize::from(self.storing.is_some())
    }

    /// Starts to store `line`.
    fn store(&mut self, writer: &Writer, line: Line) {
        let Line { spot, text } = line;
        let (pool, account) = (writer.pool.clone(), writer.account);
        let key = spot.key();
        // Book ch. 17 (tasks): the task may outlive this connection, so it
        // must own all it uses, which is what `move` does. It ends by itself:
        // `chat::store` has a time limit.
        let task = tokio::spawn(async move {
            let stored = chat::store(&pool, &key, account, &text).await?;
            Ok(stored.map(|stored| (stored, text)))
        });
        self.storing = Some(Storing { spot, task });
    }

    /// Whether a line for a lesson circle is still on its way.
    fn has_circle_line(&self) -> bool {
        // Book ch. 13 (iterators): the one being stored, then the waiting.
        let storing = self.storing.iter().map(|storing| &storing.spot);
        storing
            .chain(self.waiting.iter().map(|line| &line.spot))
            .any(|spot| matches!(spot, Spot::Circle(_)))
    }

    /// Completes once the message being stored has its answer; never while
    /// there is none.
    // Book ch. 17 (async): `select!` may drop this future and call it again,
    // as with `Check::next`. The task stays in `self` until it has answered,
    // so no answer is lost.
    async fn next(&mut self) -> Answer {
        let Some(Storing { spot, task }) = &mut self.storing else {
            return std::future::pending().await;
        };
        // The outer error is a task that panicked: nobody knows whether the
        // message is stored, as after any other error.
        let stored = task.await.unwrap_or(Err(sqlx::Error::WorkerCrashed));
        let spot = spot.clone();
        self.storing = None;
        Answer { spot, stored }
    }
}

/// Waits for one of the server's turns to check, then reads the sanctions
/// and sends them to `answer`. A check whose player left before its turn came
/// ends there, without a read.
///
/// The turn comes before the connection, so the checks that wait hold none,
/// and it is kept until the read is over. Nothing cuts this task short once it
/// reads: a query dropped halfway goes on in PostgreSQL, and its turn would
/// already be someone else's.
async fn take_turn(checker: Checker, mut answer: oneshot::Sender<Result<Found, sqlx::Error>>) {
    let turn = tokio::select! {
        // In this order: with both ready, the player is gone.
        biased;
        () = answer.closed() => return,
        turn = checker.turns.acquire_owned() => turn,
    };
    let found = check_standing(&checker.pool, checker.account)
        .await
        .map(|standing| Found {
            standing,
            at: tokio::time::Instant::now(),
        });
    // Book ch. 15 (Drop): dropping the permit gives the turn back, also when
    // the read panics and this line is never reached.
    drop(turn);
    // Nobody may be listening any more, and that is fine.
    let _ = answer.send(found);
}

/// [`sanctions::standing`] with the time limit of [`db::limited`]: for a join,
/// for a check beside the loop, and for `Session::read_sanctions` inside it.
///
/// What keeps the checks ([`take_turn`]) out of everyone's way is not that
/// limit but their number: at most
/// [`CHECKS_AT_ONCE`](crate::rooms::CHECKS_AT_ONCE) of the pool's connections
/// are ever in their hands, however long they hang. The others stay free for
/// messages and joins, which can still fail for reasons of their own, such as
/// the same lock. A read in a connection's own loop takes no turn: it is rare,
/// only after a notice or a refused message, and its player waits for it.
async fn check_standing(pool: &PgPool, account: i64) -> Result<Standing, sqlx::Error> {
    db::limited(pool, async |tx| {
        sanctions::standing(&mut **tx, account).await
    })
    .await
}

/// [`safety::hidden_for`] with the time limit of [`db::limited`], for a join
/// and for a change during it.
async fn read_hides(pool: &PgPool, account: i64) -> Result<HashSet<Who>, SafetyError> {
    db::limited(pool, async |tx| {
        safety::hidden_for(&mut **tx, account).await
    })
    .await
}

/// The account's name as it is now, or `None` for an account without one, or
/// that is gone. With the time limit of [`db::limited`], for a join.
async fn read_name(pool: &PgPool, account: i64) -> Result<Option<String>, sqlx::Error> {
    db::limited(pool, async |tx| {
        let name: Option<Option<String>> =
            sqlx::query_scalar("SELECT display_name FROM accounts WHERE id = $1")
                .bind(account)
                .fetch_optional(&mut **tx)
                .await?;
        // Book ch. 6 (Option): the outer one is the row, the inner one the
        // column, and `flatten` makes them one.
        Ok(name.flatten())
    })
    .await
}

/// `GET /ws`: switches the HTTP connection to the WebSocket protocol. The
/// `Origin` check has already run (`auth::routes::check_origin`).
// Book ch. 16 (Arc): axum hands every request a clone of the state, so all
// connections share the one plaza directory.
pub async fn upgrade(
    State(state): State<AppState>,
    Query(query): Query<WsQuery>,
    headers: HeaderMap,
    ws: WebSocketUpgrade,
) -> Response {
    // The session cookie, read before the upgrade: once the connection is
    // a WebSocket there are no more HTTP headers.
    let player = match auth::signed_in(state.pool.as_ref(), &headers).await {
        Ok(account) => match (account.player(), state.pool.clone()) {
            (Some((name, look, lang)), Some(pool)) => {
                // Book ch. 6 (`Option`): `and_then` parses the stored id
                // only when there is one; an unknown id is `None`, and the
                // account then gets the originals, as a guest does.
                let track = account.track.as_deref().and_then(Track::from_id);
                let settings = &state.settings;
                // Both halves of a new account's wait: the time, then the
                // lesson (when it applies). Not its mute or ban: a change
                // to those is told to the account's seat, so `handle` reads
                // them once it holds it. Book ch. 9 (`?`): an async closure
                // gives `?` a `Result` to return into, so either lookup's
                // error lands in the one `Err` arm below.
                let wait = settings.new_account_chat_wait;
                let lookup = db::limited(&pool, async |tx| {
                    let wait = chat::wait_left(&mut **tx, account.id, wait).await?;
                    let needs_lesson = settings.new_account_needs_lesson
                        && chat::needs_lesson(&mut **tx, account.id).await?;
                    Ok::<_, sqlx::Error>((wait, needs_lesson))
                });
                match lookup.await {
                    Ok((wait, needs_lesson)) => Player::Account {
                        name,
                        look,
                        lang,
                        track,
                        requests: state.friend_requests.clone(),
                        writer: Writer {
                            account: account.id,
                            pool,
                            mute: None,
                            wait: wait.map(|(opens_at, left)| Wait {
                                opens_at,
                                until: tokio::time::Instant::now() + left,
                            }),
                            needs_lesson,
                        },
                    },
                    Err(error) => {
                        tracing::error!("chat access lookup failed, refusing the join: {error}");
                        return StatusCode::SERVICE_UNAVAILABLE.into_response();
                    }
                }
            }
            // Signed in, but the first-login profile is not done yet, or the
            // terms changed and are not accepted (ADR 049). Asked once, here:
            // a connection that is open when they change goes on. (A
            // signed-in account always comes with a database.)
            _ => Player::Guest { lang: query.lang() },
        },
        // A banned account plays as a guest until the ban ends: the answer
        // to a rule, not a failure, so nothing is logged.
        Err(AuthError::NotSignedIn | AuthError::Banned) => Player::Guest { lang: query.lang() },
        // Who this is cannot be known now. As a guest they would hear the
        // people they muted or blocked, and be heard by them, without being
        // told. So the upgrade is refused, before a socket or a seat is
        // used: for the browser that is a connection that failed, which the
        // client tries again, each time later (`net::on_close`). A close
        // after `Hello` would start its waits from one second every time.
        // Someone without a session is not here: nothing is read for them.
        Err(error) => {
            tracing::error!("session lookup failed, refusing the join: {error}");
            return StatusCode::SERVICE_UNAVAILABLE.into_response();
        }
    };
    let rooms = state.rooms;
    let buckets = state.chat_buckets;
    let watchers = state.watchers;
    let catalog = state.catalog;
    let keys = state.keys;
    // Frames or messages over the limit are rejected by the WebSocket layer
    // before they are buffered, so a client cannot make us hold a huge frame.
    ws.max_message_size(MAX_FRAME_BYTES)
        .max_frame_size(MAX_FRAME_BYTES)
        // Book ch. 13 (closures): `on_upgrade` takes a closure that runs once
        // the handshake is done; it receives the socket and returns a future.
        // `move` hands it `rooms` and `player`, as it runs after we return.
        // Book ch. 16 (concurrency): axum runs each connection as its own
        // Tokio task, so clients are served at the same time and one slow
        // client never blocks the others. `async move` gives the task
        // ownership of `socket`, which is what lets it outlive this function.
        .on_upgrade(move |socket| async move {
            tracing::info!("client connected");
            handle(socket, rooms, buckets, watchers, catalog, keys, player).await;
            tracing::info!("client disconnected");
        })
}

/// What to do with the connection after handling one event.
enum Next {
    Continue,
    Close,
}

/// One client session: its socket, its place in a plaza and its rate
/// limits.
struct Session {
    socket: WebSocket,
    rooms: Arc<Rooms>,
    member: Membership,
    /// Reads the account's sanctions again, beside the loop.
    check: Check,
    /// Moves, doors and seats.
    limit: RateLimit,
    gesture_limit: RateLimit,
    chat: Chat,
    /// The messages on their way, stored beside the loop.
    lines: Lines,
    hides: Hides,
    /// `None` for a guest (ADR 055, F2).
    friends: Option<FriendLink>,
    /// Direct messages; `None` for a guest (ADR 059).
    direct: Option<DirectLink>,
    /// The account's progress, sent after each `Welcome`; `None` for a
    /// guest, who has no stored progress (ADR 031; a guest's progress on
    /// this connection is `Study::guest_progress`). Kept fresh: every save
    /// (a finished chapter) puts the stored progress back here, so a door
    /// never sends an old one.
    progress: Option<ProgressView>,
    /// News for the account from outside this connection, such as a claim
    /// of a guest's receipts (see [`Notice`]); `None` for a guest.
    notices: Option<mpsc::UnboundedReceiver<Notice>>,
    /// The way to the account's duel, while there is one (ADR 057).
    duel: Option<duel::Link>,
    /// The account's place in the duel queue, while it has one.
    queue: Option<queue::Place>,
    study: Study,
    /// The lesson circle this connection is in (M7).
    circle: CircleLink,
    /// The requests for help this player was shown (M7).
    help: HelpLines,
    /// The lesson mark the room was last told about (M7).
    marked: Option<MasterId>,
    island_counts: IslandCounts,
    /// The boss group this connection is in (M8).
    group: GroupLink,
    /// What this connection did in the world, logged when it ends.
    world: WorldCounts,
    /// The server sent its Close frame, so the closing handshake must be
    /// finished before the socket is dropped ([`finish_close`]).
    closing: bool,
}

/// The study side of one connection (ADR 030).
// Book ch. 17 (async and select!): the session is plain data owned by
// this connection's task, not shared with any other task. It is read and
// changed only inside the frame branch of the `select!` loop in `handle`,
// one message at a time, so it needs no lock and no channel: rooms are
// not involved (ADR 010 is unchanged).
struct Study {
    /// The active content version; `None` when lessons are off.
    catalog: Option<Arc<Catalog>>,
    /// The player's language: the account's, or the guest's `?lang`.
    lang: Lang,
    /// The account's track; `None` for a guest, who gets the originals.
    track: Option<Track>,
    /// The chapter going on, if any.
    current: Option<study::Session>,
    /// The boss fight going on, if any (ADR 033). Starting a chapter or a
    /// review ends it, and starting a fight ends the chapter.
    fight: Option<boss::Fight>,
    /// The questions answered here that the player may report (ADR 050).
    judged: Judged,
    /// A guest's progress on this connection: what its valid receipts
    /// (`GuestProgress`) and the chapters it finished here say. Empty and
    /// unused for an account, whose progress is `Session::progress`.
    guest_progress: Progress,
    /// The receipts key, to sign a guest's chapters and check receipts.
    keys: Arc<KeyStore>,
    limit: RateLimit,
    counts: StudyCounts,
}

impl Study {
    /// Keeps the question the server just judged an answer to, so that the
    /// player may report it. It is written down now, not when the report
    /// comes: by then the chapter may be over, or their track another one.
    fn remember(&mut self, served: Option<study::Served>) {
        let catalog = self.catalog.as_ref();
        let quiz_digest = catalog.and_then(|catalog| catalog.quiz_digest());
        // Book ch. 6 (`if let`): a version of the content with questions
        // always has a digest, so nothing is lost here.
        if let (Some(served), Some(quiz_digest)) = (served, quiz_digest) {
            self.judged.record(JudgedQuestion {
                served,
                quiz_digest: quiz_digest.to_string(),
            });
        }
    }
}

/// A study message, once decoded.
// Book ch. 6 (enums): the study half of `ClientMsg`, so `on_study` matches
// exactly these nine and nothing else.
enum StudyRequest {
    Start { master: MasterId, chapter: u8 },
    OpenSlot(SlotId),
    AnswerSlot(SlotId, Pick),
    NextQuestion,
    AnswerQuestion(QuestionId, Pick),
    Finish,
    Leave,
    GuestProgress(Vec<Receipt>),
    StartReview(MasterId),
}

/// Refuses unless the two are still friends.
// A free function, not a method: a future that held `&self` across an
// `.await` could not move between threads, as the socket is not `Sync`.
async fn check_friends(
    rooms: &Rooms,
    pool: &PgPool,
    me: i64,
    other: i64,
) -> Result<(), InviteRefusal> {
    let turns = rooms.friend_turns();
    let friends = {
        // As in `invites::send`: one of the friendship turns.
        let _turn = turns.acquire().await;
        friends::still_friends(pool, me, other).await
    };
    match friends {
        Ok(true) => Ok(()),
        Ok(false) => Err(InviteRefusal::NotAvailable),
        Err(error) => {
            tracing::error!("{error}");
            Err(InviteRefusal::NotAvailable)
        }
    }
}

/// A message about the duel queue, once decoded.
enum QueueRequest {
    Join,
    Leave,
    Accept(DuelId),
    Decline(DuelId),
}

/// An invite message, once decoded (M5).
enum InviteRequest {
    Send {
        handle: String,
        kind: InviteKind,
    },
    Accept(InviteId),
    Dismiss(InviteId),
    /// A duel invite to a player of the room (M6).
    Challenge(PlayerId),
}

/// A boss message, once decoded (ADR 033).
enum BossRequest {
    Start(BossId),
    Answer(BossPick),
    Coffee,
    Leave,
}

/// A victory that was just recorded.
struct Victory {
    /// The player's progress before it, to tell which islands it opened.
    before: Progress,
    /// A guest's signed proof of it.
    receipt: Option<Receipt>,
}

/// A group message, once decoded (ADR 062).
enum GroupRequest {
    Open(BossId),
    Join(GroupId),
    Remove(PlayerId),
    Start,
    /// What a member does in the fight.
    Act(Act),
    Leave,
}

/// What this connection did in the lessons, logged when it ends: counts
/// only, never ids or text (ADR 030).
#[derive(Debug, Default)]
struct StudyCounts {
    started: u64,
    done: u64,
    locked: u64,
    out_of_order: u64,
    sign_in_to_play: u64,
    assessment_unavailable: u64,
    not_asked: u64,
    no_session: u64,
    slow_down: u64,
    server_error: u64,
    /// Receipts signed for a guest.
    receipts_issued: u64,
    reviews_started: u64,
    reviews_done: u64,
    bosses_started: u64,
    bosses_won: u64,
    bosses_lost: u64,
    /// Boss messages refused, whatever the reason.
    boss_refused: u64,
}

impl StudyCounts {
    fn refused(&mut self, reason: StudyRefusal) {
        // Book ch. 6 (match): one counter per reason; a new reason will
        // not compile until it is counted.
        let counter = match reason {
            StudyRefusal::Locked => &mut self.locked,
            StudyRefusal::OutOfOrder => &mut self.out_of_order,
            StudyRefusal::SignInToPlay => &mut self.sign_in_to_play,
            StudyRefusal::AssessmentUnavailable => &mut self.assessment_unavailable,
            StudyRefusal::NotAsked => &mut self.not_asked,
            StudyRefusal::NoSession => &mut self.no_session,
            StudyRefusal::SlowDown => &mut self.slow_down,
            StudyRefusal::ServerError => &mut self.server_error,
        };
        *counter += 1;
    }

    fn log(&self) {
        let StudyCounts {
            started,
            done,
            locked,
            out_of_order,
            sign_in_to_play,
            assessment_unavailable,
            not_asked,
            no_session,
            slow_down,
            server_error,
            receipts_issued,
            reviews_started,
            reviews_done,
            bosses_started,
            bosses_won,
            bosses_lost,
            boss_refused,
        } = *self;
        let refused = locked
            + out_of_order
            + sign_in_to_play
            + assessment_unavailable
            + not_asked
            + no_session
            + slow_down
            + server_error;
        let bosses = bosses_started + bosses_won + bosses_lost + boss_refused;
        if started + done + refused + receipts_issued + reviews_started + reviews_done + bosses > 0
        {
            tracing::info!(
                started,
                done,
                receipts_issued,
                reviews_started,
                reviews_done,
                bosses_started,
                bosses_won,
                bosses_lost,
                boss_refused,
                locked,
                out_of_order,
                sign_in_to_play,
                assessment_unavailable,
                not_asked,
                no_session,
                slow_down,
                server_error,
                "study counts"
            );
        }
    }
}

/// What this connection did in the world (ADR 040), logged when it ends:
/// counts only, never ids, names or places.
#[derive(Debug, Default)]
struct WorldCounts {
    sails: u64,
    sail_locked: u64,
    sail_sign_in_to_play: u64,
    sail_no_map: u64,
    sail_unknown_island: u64,
    sail_not_at_dock: u64,
    sail_slow_down: u64,
    /// Arena doors that stayed shut, by reason.
    door_locked: u64,
    door_sign_in_to_play: u64,
    door_no_map: u64,
    door_unknown_island: u64,
}

impl WorldCounts {
    fn sail_refused(&mut self, reason: &SailRefusal) {
        // Book ch. 6 (match): one counter per reason; a new reason will
        // not compile until it is counted.
        let counter = match reason {
            SailRefusal::Locked(_) => &mut self.sail_locked,
            SailRefusal::SignInToPlay => &mut self.sail_sign_in_to_play,
            SailRefusal::NoMap => &mut self.sail_no_map,
            SailRefusal::UnknownIsland => &mut self.sail_unknown_island,
            SailRefusal::NotAtDock => &mut self.sail_not_at_dock,
            SailRefusal::SlowDown => &mut self.sail_slow_down,
        };
        *counter += 1;
    }

    fn door_refused(&mut self, reason: &Barred) {
        let counter = match reason {
            Barred::Locked(_) => &mut self.door_locked,
            Barred::SignInToPlay => &mut self.door_sign_in_to_play,
            Barred::NoMap => &mut self.door_no_map,
            Barred::UnknownIsland => &mut self.door_unknown_island,
        };
        *counter += 1;
    }

    fn log(&self) {
        let WorldCounts {
            sails,
            sail_locked,
            sail_sign_in_to_play,
            sail_no_map,
            sail_unknown_island,
            sail_not_at_dock,
            sail_slow_down,
            door_locked,
            door_sign_in_to_play,
            door_no_map,
            door_unknown_island,
        } = *self;
        let refused = sail_locked
            + sail_sign_in_to_play
            + sail_no_map
            + sail_unknown_island
            + sail_not_at_dock
            + sail_slow_down
            + door_locked
            + door_sign_in_to_play
            + door_no_map
            + door_unknown_island;
        if sails + refused > 0 {
            tracing::info!(
                sails,
                sail_locked,
                sail_sign_in_to_play,
                sail_no_map,
                sail_unknown_island,
                sail_not_at_dock,
                sail_slow_down,
                door_locked,
                door_sign_in_to_play,
                door_no_map,
                door_unknown_island,
                "world counts"
            );
        }
    }
}

/// Why a group was not opened or joined, and the boss's line that says it,
/// if it has one.
type GroupNo = (GroupRefusal, Option<String>);

fn no_line(reason: GroupRefusal) -> GroupNo {
    (reason, None)
}

/// What a solo fight would refuse, as a group says it.
// Book ch. 6 (match): no `_` arm, so a new reason will not compile until it
// says what a group answers.
fn group_refusal(reason: BossRefusal) -> GroupRefusal {
    match reason {
        BossRefusal::Locked { missing } => GroupRefusal::Locked { missing },
        BossRefusal::SignInToPlay => GroupRefusal::SignInToPlay,
        BossRefusal::AssessmentUnavailable => GroupRefusal::AssessmentUnavailable,
        BossRefusal::NoBattle => GroupRefusal::NoGroup,
        BossRefusal::NoCoffee => GroupRefusal::NoCoffee,
        BossRefusal::SlowDown => GroupRefusal::SlowDown,
        BossRefusal::ServerError => GroupRefusal::ServerError,
        BossRefusal::InvalidPick => GroupRefusal::InvalidPick,
    }
}

/// A seed for a session's shuffles, from the operating system; the clock
/// if that fails, since the order needs to be unguessable, not secret.
pub(crate) fn shuffle_seed() -> u64 {
    let mut bytes = [0u8; 8];
    if getrandom::fill(&mut bytes).is_ok() {
        return u64::from_le_bytes(bytes);
    }
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |since| since.as_nanos() as u64)
}

/// The `StudyCounts` of the island this connection's player is on (M7).
#[derive(Debug, Default)]
struct IslandCounts {
    /// The plaza's language and the island; `None` anywhere else.
    here: Option<(Lang, IslandRef)>,
    /// A `Welcome` to an island just went out, and the counts follow the
    /// room's `Hidden`.
    arrived: bool,
    /// What the client was last told. It forgets it at each `Welcome`.
    told: BTreeMap<MasterId, u32>,
    /// When to count again.
    due: Option<tokio::time::Instant>,
}

impl IslandCounts {
    /// Starts over in `room`.
    fn entered(&mut self, room: &RoomName) {
        let here = match (room.key, &room.place) {
            (RoomKind::Island, Some(island)) => Some((room.lang, island.clone())),
            _ => None,
        };
        *self = IslandCounts {
            arrived: here.is_some(),
            here,
            ..IslandCounts::default()
        };
    }

    /// `counts` as they are at `now`: what to send, if they changed, and in
    /// any case the next look is `every` later.
    fn check(
        &mut self,
        counts: BTreeMap<MasterId, u32>,
        now: tokio::time::Instant,
        every: Duration,
    ) -> Option<ServerMsg> {
        self.due = Some(now + every);
        if counts == self.told {
            return None;
        }
        self.told.clone_from(&counts);
        Some(ServerMsg::StudyCounts { counts })
    }
}

/// Completes at `due`, or never when there is nothing to count.
async fn next_count(due: Option<tokio::time::Instant>) {
    match due {
        Some(due) => tokio::time::sleep_until(due).await,
        None => std::future::pending().await,
    }
}

/// Who this connection does not hear (ADR 027).
struct Hides {
    /// Every live connection, by account, to tell about stored changes.
    watchers: Arc<Watchers>,
    /// Gets a `()` when this account's stored mutes or blocks change, from
    /// this connection or another. `None` for a guest.
    changes: Option<mpsc::Receiver<()>>,
    /// The account's stored mutes and blocks, as last read.
    stored: HashSet<Who>,
    /// Mutes kept for this connection only: every mute of a guest muter,
    /// and any mute of a guest player.
    local: HashSet<Who>,
}

impl Hides {
    /// Everyone this connection does not hear: the stored list and the
    /// connection's own mutes together.
    fn all(&self) -> HashSet<Who> {
        // Book ch. 8 (HashSet): `union` walks both sets without
        // repeating a player found in both; `copied` turns the `&Who`s it
        // yields into `Who`s.
        self.stored.union(&self.local).copied().collect()
    }
}

/// Completes with each change of the account's stored list, or never for
/// a guest.
async fn next_change(changes: &mut Option<mpsc::Receiver<()>>) {
    // Book ch. 6 (`if let ... else`): a guest has no receiver; neither has
    // a connection whose senders are all gone, which cannot happen while
    // `Watchers` holds them.
    if let Some(rx) = changes
        && rx.recv().await.is_some()
    {
        return;
    }
    std::future::pending().await
}

/// Completes with the reason the server ends this connection (the account
/// was deleted, ADR 028, or opened a newer connection, ADR 039), or never
/// for a guest.
async fn seat_ended(seat: &mut Option<Seat>) -> Ended {
    match seat {
        Some(seat) => seat.ended().await,
        None => std::future::pending().await,
    }
}

/// Completes with the next [`Notice`] for the account, or never for a
/// guest, nor once the seat went to a newer connection (its sender is
/// then gone).
async fn next_notice(notices: &mut Option<mpsc::UnboundedReceiver<Notice>>) -> Notice {
    if let Some(rx) = notices
        && let Some(notice) = rx.recv().await
    {
        return notice;
    }
    // Forget a receiver whose sender is gone, so it is not polled again.
    *notices = None;
    std::future::pending().await
}

/// Completes with the next friendship [`friend_link::Event`], or never for a
/// guest.
async fn next_friends(friends: &mut Option<FriendLink>) -> friend_link::Event {
    match friends {
        Some(friends) => friends.next().await,
        None => std::future::pending().await,
    }
}

/// Completes with the next direct message [`direct_link::Event`], or never
/// for a guest.
async fn next_direct(direct: &mut Option<DirectLink>) -> direct_link::Event {
    match direct {
        Some(direct) => direct.next().await,
        None => std::future::pending().await,
    }
}

/// The chat side of one connection.
struct Chat {
    /// `None` for a guest, who reads but cannot write.
    writer: Option<Writer>,
    /// The per-account limit, shared by every connection.
    buckets: Arc<ChatBuckets>,
    /// Closes a connection whose messages keep being refused.
    flood: Flood,
    counts: ChatCounts,
    /// The access the client was last told, so that a check that finds
    /// nothing new says nothing.
    told: Option<ChatAccess>,
}

/// What this connection did in the chat, logged when it ends: counts only,
/// never text, names or ids (ADR 010).
#[derive(Debug, Default)]
struct ChatCounts {
    sent: u64,
    guest: u64,
    waiting: u64,
    needs_lesson: u64,
    muted: u64,
    slow_down: u64,
    invalid: u64,
    not_sent: u64,
}

impl ChatCounts {
    fn refused(&mut self, reason: ChatRefusal) {
        // Book ch. 6 (match): one counter per refusal; a new kind of
        // refusal will not compile until it is counted.
        let counter = match reason {
            ChatRefusal::Guest => &mut self.guest,
            ChatRefusal::NewAccount { .. } => &mut self.waiting,
            ChatRefusal::NeedsLesson => &mut self.needs_lesson,
            ChatRefusal::Muted { .. } => &mut self.muted,
            ChatRefusal::SlowDown { .. } => &mut self.slow_down,
            ChatRefusal::Invalid => &mut self.invalid,
            ChatRefusal::NotSent => &mut self.not_sent,
        };
        *counter += 1;
    }

    fn log(&self) {
        let ChatCounts {
            sent,
            guest,
            waiting,
            needs_lesson,
            muted,
            slow_down,
            invalid,
            not_sent,
        } = *self;
        let refused = guest + waiting + needs_lesson + muted + slow_down + invalid + not_sent;
        if sent + refused > 0 {
            tracing::info!(
                sent,
                guest,
                waiting,
                needs_lesson,
                muted,
                slow_down,
                invalid,
                not_sent,
                "chat counts"
            );
        }
    }
}

impl Chat {
    /// Whether this connection may write now. No clock opens the chat: a mute
    /// or a wait holds until a read of the sanctions ends it (see
    /// [`Self::learn`]), as something longer may have replaced it.
    fn access(&self) -> ChatAccess {
        // Book ch. 6 (match): the arms are tried in order, so a mute covers
        // the wait, and the wait, which carries the lesson flag along,
        // comes before the lesson alone. Nothing is lost underneath: once
        // the mute is over, the later arms answer again.
        match &self.writer {
            None => ChatAccess::Guest,
            Some(Writer {
                mute: Some(mute), ..
            }) => ChatAccess::Muted {
                until: mute.opens_at,
            },
            Some(Writer {
                wait: Some(wait),
                needs_lesson,
                ..
            }) => ChatAccess::NewAccount {
                opens_at: wait.opens_at,
                needs_lesson: *needs_lesson,
            },
            Some(Writer {
                needs_lesson: true, ..
            }) => ChatAccess::NeedsLesson,
            Some(_) => ChatAccess::Open,
        }
    }

    /// A chapter was finished and saved on this connection: the lesson
    /// half of the wait is done. Returns whether that changed the access,
    /// so the client is told only then.
    fn lesson_done(&mut self) -> bool {
        match &mut self.writer {
            Some(writer) if writer.needs_lesson => {
                writer.needs_lesson = false;
                true
            }
            _ => false,
        }
    }

    /// When the access may next change by itself, which the database is then
    /// asked about: at the end of the mute, or with none, at the end of a new
    /// account's wait. A wait that ends under a mute changes nothing the
    /// client is told.
    fn wait_until(&self) -> Option<tokio::time::Instant> {
        let writer = self.writer.as_ref()?;
        // Book ch. 6 (Option): `or` takes the second only when the first is
        // `None`.
        writer.mute.or(writer.wait).map(|wait| wait.until)
    }

    /// Takes in what a read of the sanctions said at `at`: `mute` is the one
    /// that holds, if any, and a new account's wait over by then is forgotten.
    fn learn(&mut self, mute: Option<Wait>, at: tokio::time::Instant) {
        if let Some(writer) = &mut self.writer {
            writer.mute = mute;
            // Book ch. 6 (Option): `take_if` empties the option when the
            // closure says so.
            writer.wait.take_if(|wait| wait.until <= at);
        }
    }

    /// Checks one message in the plan's order: access, then the limit,
    /// then the text. A message that passes takes a token from the
    /// account's bucket; one with a bad text takes none.
    fn judge(&self, raw: &str, now: tokio::time::Instant) -> Result<ChatText, ChatRefusal> {
        if let Some(refusal) = self.access().refusal() {
            return Err(refusal);
        }
        // `access` is `Open` only with a writer.
        let Some(writer) = &self.writer else {
            return Err(ChatRefusal::Guest);
        };
        self.buckets.check(writer.account, now).map_err(slow_down)?;
        let text = ChatText::parse(raw).map_err(|_| ChatRefusal::Invalid)?;
        // The word filter runs on the cleaned text, so a zero-width
        // character can no longer split a word to slip it through. Book
        // ch. 5 (newtype): the masked text is a new `String`, and `parse`
        // is the only way back to a `ChatText`. Masking keeps the length
        // and the spaces, so it passes again.
        let text =
            ChatText::parse(&filter::mask(text.as_str())).map_err(|_| ChatRefusal::Invalid)?;
        // Another connection of the account may have taken the last token
        // since `check`; `take` decides.
        self.buckets.take(writer.account, now).map_err(slow_down)?;
        Ok(text)
    }
}

/// Report details cleaned and checked as chat is: `Some(None)` for no
/// details (missing or blank), `None` when they are refused (too long).
/// Filtered words are masked, as in chat, before they are stored.
fn clean_details(raw: Option<&str>) -> Option<Option<ReportDetails>> {
    let Some(raw) = raw else {
        return Some(None);
    };
    // Book ch. 9 (Result to Option): `ok()` drops the error, which says
    // only "too long", and `?` returns `None` with it.
    let details = ReportDetails::parse(raw).ok()?;
    match details {
        None => Some(None),
        // Masking keeps the length and the spaces, so it parses again.
        Some(details) => ReportDetails::parse(&filter::mask(details.as_str())).ok(),
    }
}

/// `SlowDown` with the wait rounded up to whole seconds.
fn slow_down(wait: Duration) -> ChatRefusal {
    let secs = wait.as_secs() + u64::from(wait.subsec_nanos() > 0);
    ChatRefusal::SlowDown {
        retry_after_secs: u32::try_from(secs).unwrap_or(u32::MAX),
    }
}

/// The direct message requests that count as moves for the rate limit.
enum DirectRequest {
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
        details: Option<String>,
        also_mute: bool,
    },
}

/// What a client message asks the room for, once it passes its limit.
// Book ch. 6 (enums): a door is not a plain command, since the connection
// waits for the answer and may change rooms, so it gets its own variant.
enum Request {
    Room(Command),
    Door,
    /// A mute or block, which may need the database (ADR 027).
    Hide(Change, PlayerId),
    /// Ask the player in the room to be friends (ADR 055).
    AskFriend(PlayerId),
    Invite(InviteRequest),
    /// The other friendship messages, which name a person by a handle.
    Friend(friend_link::Action),
    /// The typing indicator: relayed, never stored.
    Typing,
    /// A direct message request other than sending, which goes the way of
    /// `Say` (ADR 059).
    Direct(DirectRequest),
    /// A report, stored with its context (ADR 027).
    Report {
        id: PlayerId,
        msg: Option<MessageId>,
        category: Option<ReportCategory>,
        details: Option<String>,
        also_mute: bool,
    },
    /// A report of a question (ADR 050).
    ReportQuestion {
        place: QuestionPlace,
        source: String,
        question: QuestionId,
        category: QuestionCategory,
        text: Option<String>,
    },
}

/// Runs one client session until it disconnects or must be closed.
async fn handle(
    mut socket: WebSocket,
    rooms: Arc<Rooms>,
    buckets: Arc<ChatBuckets>,
    watchers: Arc<Watchers>,
    catalog: Option<Arc<Catalog>>,
    keys: Arc<KeyStore>,
    player: Player,
) {
    let hello = ServerMsg::Hello {
        protocol: PROTOCOL_VERSION,
        server_version: crate_version().to_string(),
    };
    let write_timeout = rooms.settings().write_timeout;
    if send_text(&mut socket, encode(&hello), write_timeout)
        .await
        .is_err()
    {
        return;
    }

    let settings = rooms.settings().clone();
    let mut hides = Hides {
        watchers,
        changes: None,
        stored: HashSet::new(),
        local: HashSet::new(),
    };
    let player_lang = match &player {
        Player::Guest { lang } | Player::Account { lang, .. } => *lang,
    };
    let player_track = match &player {
        Player::Guest { .. } => None,
        Player::Account { track, .. } => *track,
    };
    let (member, writer, progress, notices, (friends, direct)) = match player {
        Player::Guest { lang } => (rooms.join(lang), None, None, None, (None, None)),
        Player::Account {
            mut name,
            mut look,
            lang,
            mut writer,
            requests,
            ..
        } => {
            // The seat first, before any read: an older connection of the
            // account is told to end now, so it stops playing while this
            // one gets ready (ADR 039). If this one fails below,
            // `refuse_join` frees the seat.
            let mut seat = rooms.take_seat(writer.account);
            let notices = seat.take_notices();
            // Watch before reading, so a change made in between still
            // brings a reload.
            hides.changes = Some(hides.watchers.watch(writer.account));
            match read_hides(&writer.pool, writer.account).await {
                Ok(stored) => hides.stored = stored,
                // Fail closed (ADR 027): never join hearing someone the
                // account muted or blocked. 1011 says the server failed;
                // the client reconnects. The error is a fixed text, with
                // no account data.
                Err(error) => {
                    tracing::error!("reading mutes and blocks at join failed, closing: {error}");
                    refuse_join(socket, seat, write_timeout).await;
                    return;
                }
            }
            // After the seat too: a sanction given or lifted from here on
            // sends a notice to this connection, which then reads again,
            // and an earlier one is already in this answer. Closed on
            // failure, as above: not knowing never lets a ban in, nor opens
            // the chat.
            // Book ch. 16 (shared state): `upgrade` saw no ban, but one may
            // have been stored since. Whatever the order of the two tasks,
            // either this read sees it or the notice comes to this seat.
            match check_standing(&writer.pool, writer.account).await {
                Ok(Standing::Allowed { mute }) => writer.mute = mute.map(Wait::from),
                Ok(Standing::Banned) => {
                    refuse_banned(socket, seat, write_timeout).await;
                    return;
                }
                Err(error) => {
                    tracing::error!("reading sanctions at join failed, closing: {error}");
                    refuse_join(socket, seat, write_timeout).await;
                    return;
                }
            }
            // The same for the name: a moderator may have reset it since
            // `upgrade` read it, and the notice of that found no seat. Closed
            // on failure too, or the room could see the old name.
            match read_name(&writer.pool, writer.account).await {
                Ok(Some(now)) => name = now,
                // Nothing newer. The seat of a deleted account ends by itself.
                Ok(None) => {}
                Err(error) => {
                    tracing::error!("reading the name at join failed, closing: {error}");
                    refuse_join(socket, seat, write_timeout).await;
                    return;
                }
            }
            // Read again after the seat too: `upgrade`'s look is older than
            // a change whose notice found no seat of this connection.
            match look::stored(&writer.pool, writer.account).await {
                Ok(stored) => look = stored.unwrap_or(look),
                Err(error) => {
                    tracing::error!("reading the look at join failed, closing: {error}");
                    refuse_join(socket, seat, write_timeout).await;
                    return;
                }
            }
            // Read before joining, so the snapshot is ready for the
            // `Welcome`. Closed on failure, as above: an empty snapshot
            // would tell the player their progress is gone.
            let now = settings.clock.now_secs();
            let day = settings.review_day;
            let progress = match progress::load_view(&writer.pool, writer.account, now, day).await {
                Ok(view) => view,
                Err(error) => {
                    tracing::error!("reading progress at join failed, closing: {error}");
                    refuse_join(socket, seat, write_timeout).await;
                    return;
                }
            };
            let member = rooms.join_as(lang, name, look, Some(seat), hides.all());
            let direct = DirectLink::new(
                writer.pool.clone(),
                writer.account,
                hides.watchers.clone(),
                rooms.friend_turns(),
                settings.chat_messages,
            );
            let friends = FriendLink::new(
                writer.pool.clone(),
                writer.account,
                hides.watchers.clone(),
                requests,
                rooms.friend_turns(),
                rooms.presence(),
            );
            (
                member,
                Some(writer),
                Some(progress),
                notices,
                (Some(friends), Some(direct)),
            )
        }
    };
    let checker = writer.as_ref().map(|writer| Checker {
        pool: writer.pool.clone(),
        account: writer.account,
        turns: rooms.check_turns(),
    });
    let circle = CircleLink::new(rooms.circles(), &settings);
    let group = GroupLink::new(rooms.groups());
    let mut session = Session {
        socket,
        member,
        circle,
        help: HelpLines::default(),
        marked: None,
        island_counts: IslandCounts::default(),
        group,
        check: Check::new(checker, settings.sanctions_check),
        limit: RateLimit::new(
            settings.moves_per_second,
            settings.over_limit_close_after,
            Instant::now(),
        ),
        gesture_limit: RateLimit::new(
            settings.gestures_per_second,
            settings.over_limit_close_after,
            Instant::now(),
        ),
        chat: Chat {
            writer,
            buckets,
            flood: Flood::new(settings.over_limit_close_after),
            counts: ChatCounts::default(),
            told: None,
        },
        lines: Lines::new(settings.chat_messages),
        hides,
        friends,
        direct,
        progress,
        notices,
        duel: None,
        queue: None,
        study: Study {
            catalog,
            lang: player_lang,
            track: player_track,
            current: None,
            fight: None,
            judged: Judged::default(),
            guest_progress: Progress::default(),
            keys,
            limit: RateLimit::with_burst(
                settings.study_per_second,
                settings.study_burst,
                settings.over_limit_close_after,
                Instant::now(),
            ),
            counts: StudyCounts::default(),
        },
        world: WorldCounts::default(),
        rooms,
        closing: false,
    };

    // The connection is closed when the client has sent nothing until this
    // deadline. Only client frames push it back: messages from the room
    // don't, so a silent client is closed even in a busy plaza.
    // Book ch. 17 (pinning): `select!` polls the same timer on every turn of
    // the loop, so it must stay in one place in memory; `pin!` fixes it there.
    let idle = tokio::time::sleep(settings.idle_timeout);
    tokio::pin!(idle);

    loop {
        // Book ch. 17 (select!): wait for whichever comes first, a frame
        // from the client, a message from the room or the idle deadline, and
        // handle that one.
        let next = tokio::select! {
            frame = session.socket.recv() => match frame {
                Some(Ok(frame)) => {
                    idle.as_mut()
                        .reset(tokio::time::Instant::now() + settings.idle_timeout);
                    session.on_client_frame(frame).await
                }
                // `recv` ends (`None`) when the stream closes, and fails on a
                // broken connection or a frame over the size limit.
                None | Some(Err(_)) => Next::Close,
            },
            // What the account's sanctions are now: after each period, and at
            // once when a mute or a new account's wait ends. The time of that
            // end is asked for on every turn, so a mute replaced meanwhile
            // sets a new timer. A busy room does not put the check off.
            found = session.check.next(session.chat.wait_until()) => {
                session.on_check(found).await
            }
            // The database answered about the message being stored.
            answer = session.lines.next() => session.on_stored(answer).await,
            msg = session.circle.next() => session.send(&msg).await,
            // A request for help shown here is over.
            msg = session.help.next() => session.send(&msg).await,
            // Who studies what on this island, when it is time to look.
            () = next_count(session.island_counts.due) => session.tell_counts().await,
            // Friendships: a refusal, a list that was read, or the room to
            // ask about.
            event = next_friends(&mut session.friends) => session.on_friends(event).await,
            // Direct messages: an answer, or the unread conversations.
            event = next_direct(&mut session.direct) => session.on_direct(event).await,
            // This account's mutes or blocks changed, maybe on another tab.
            () = next_change(&mut session.hides.changes) => {
                session.reload_hides().await
            }
            // The account was deleted (`POST /me/delete`), or opened a newer
            // connection, maybe on another device: this one ends.
            reason = seat_ended(&mut session.member.seat) => session.end(reason).await,
            // News for the account from an HTTP request, such as a claim.
            notice = next_notice(&mut session.notices) => session.on_notice(notice).await,
            // The duel, while there is one.
            msg = duel::next(&mut session.duel) => session.on_duel_message(msg).await,
            // The queue, while the account has a place in it.
            msg = queue::next(&mut session.queue) => session.on_queue_message(msg).await,
            () = &mut idle => {
                tracing::info!("closing an idle connection");
                session.close(close_code::AWAY, "idle").await;
                Next::Close
            }
            out = session.member.outbox.recv() => match out {
                Some(msg) => session.forward(&msg).await,
                // The room dropped this guest for being too slow.
                None => {
                    session.close(close_code::AGAIN, "too slow").await;
                    Next::Close
                }
            },
            // The boss group, while there is one.
            event = session.group.next() => session.on_group_event(event).await,
        };
        // Whatever the turn did (a frame, a duel that started), a request
        // for help ends if its player moved on.
        session.follow_help();
        // The room hears of every way into and out of a circle here.
        session.follow_mark();
        if let Next::Close = next {
            break;
        }
    }
    // Out of the lesson circle, the boss group and the duel queue before
    // anything else waits: a player who is gone must not be offered a duel.
    // The circle is left later if a line for it is still on its way, so it
    // gets it first.
    if !session.lines.has_circle_line() {
        session.circle.leave();
    }
    session.group.leave();
    session.queue = None;
    // Whoever the server closes is done talking. A player who left is not: a
    // "bye" just before the tab is closed is still heard.
    if !session.closing {
        session.finish_lines().await;
    }
    session.circle.leave();
    // What is left nobody hears. The task of the one being stored goes on
    // alone, within its time limit.
    session.chat.counts.not_sent += session.lines.len() as u64;
    session.chat.counts.log();
    session.study.counts.log();
    session.world.log();
    // Book ch. 19 (patterns): destructuring moves the fields we still need
    // out of the session; `..` drops the rest here.
    let Session {
        mut socket,
        member,
        check,
        duel,
        closing,
        ..
    } = session;
    // The duel goes on without this connection, and its task hears of it
    // now.
    drop(duel);
    // A check that still waits for its turn ends now, not after the wait for
    // the client below.
    drop(check);
    // Dropping the membership tells the room this guest left, and frees
    // the account's seat, before any wait for the client below.
    drop(member);
    if closing {
        finish_close(&mut socket).await;
    }
}

impl Session {
    /// Closes the connection the server ended (see [`Ended`]). Whatever
    /// was going on in the lessons or a fight ends with it, unsaved: it is
    /// plain data of this task (see [`Study`]), and nothing is saved before
    /// `ChapterDone`, `ReviewDone` or a victory.
    async fn end(&mut self, reason: Ended) -> Next {
        // Book ch. 6 (match): one close code and reason per cause.
        match reason {
            Ended::Deleted => {
                tracing::info!("closing a connection of a deleted account");
                self.close(close_code::NORMAL, "account deleted").await;
            }
            Ended::Replaced => {
                // 4001, so a client too old to know the reason still stops
                // instead of reconnecting and taking the seat back.
                tracing::info!("closing a connection replaced by a newer one");
                self.close(CLOSE_NO_RECONNECT, CLOSE_REASON_REPLACED).await;
            }
            Ended::Banned => {
                tracing::info!("closing a connection of a banned account");
                self.close(CLOSE_NO_RECONNECT, CLOSE_REASON_BANNED).await;
            }
            Ended::Renamed => {
                // Not 4001: the client reconnects by itself.
                tracing::info!("closing a connection whose name was reset");
                self.close(close_code::AGAIN, "name reset").await;
            }
        }
        Next::Close
    }

    /// One frame read from the client. `select!` picks among ready
    /// branches at random, so a frame may win over the seat's news.
    /// Checked first, a frame read after a takeover is never played: the
    /// old tab cannot finish anything the new one also could.
    async fn on_client_frame(&mut self, frame: Message) -> Next {
        match self.member.seat.as_mut().and_then(Seat::ended_now) {
            Some(reason) => self.end(reason).await,
            None => self.on_frame(frame).await,
        }
    }

    async fn on_frame(&mut self, frame: Message) -> Next {
        match frame {
            Message::Text(text) => self.on_text(text.as_str()).await,
            // Keep reading after the client's Close: the WebSocket layer
            // queues the Close reply (RFC 6455 section 5.5.1) and sends it on
            // the next read, which then returns `None` and ends the loop.
            // Breaking here would drop the socket before the reply goes out.
            Message::Close(_) => Next::Continue,
            // Binary frames are not part of the protocol; ping/pong frames
            // are answered by the WebSocket layer itself.
            Message::Binary(_) => self.reply_error(ErrorCode::BadMessage).await,
            Message::Ping(_) | Message::Pong(_) => Next::Continue,
        }
    }

    /// Handles one text frame. Message contents are never logged.
    async fn on_text(&mut self, text: &str) -> Next {
        // Book ch. 6 (match): the compiler checks that every outcome of
        // `decode` and every client message kind is handled.
        let id = self.member.id;
        let (request, is_gesture) = match decode::<ClientMsg>(text) {
            Ok(ClientMsg::Ping { nonce }) => return self.send(&ServerMsg::Pong { nonce }).await,
            Ok(ClientMsg::MoveTo { to }) => (Request::Room(Command::MoveTo { id, to }), false),
            Ok(ClientMsg::Step { to, seq }) => {
                (Request::Room(Command::Step { id, to, seq }), false)
            }
            Ok(ClientMsg::Sit { at }) => (Request::Room(Command::Sit { id, at }), false),
            Ok(ClientMsg::UseDoor) => (Request::Door, false),
            Ok(ClientMsg::Gesture { gesture }) => {
                (Request::Room(Command::Gesture { id, gesture }), true)
            }
            Ok(ClientMsg::Say { text }) => {
                let spot = Spot::Room(self.member.room().clone());
                return self.on_say(Some(spot), &text).await;
            }
            // Typing counts as a move for the rate limit, so a client that
            // floods it is dropped and then closed with 1008 like any
            // other flood.
            Ok(ClientMsg::ChatTyping) => (Request::Typing, false),
            // Mutes and blocks count as moves for the rate limit.
            Ok(ClientMsg::Mute { id }) => (Request::Hide(Change::Mute, id), false),
            Ok(ClientMsg::Unmute { id }) => (Request::Hide(Change::Unmute, id), false),
            Ok(ClientMsg::Block { id }) => (Request::Hide(Change::Block, id), false),
            Ok(ClientMsg::Unblock { id }) => (Request::Hide(Change::Unblock, id), false),
            // Friendship messages count as moves too.
            Ok(ClientMsg::AskFriend { id }) => (Request::AskFriend(id), false),
            Ok(ClientMsg::AcceptFriend { handle }) => {
                (Request::Friend(friend_link::Action::Accept(handle)), false)
            }
            Ok(ClientMsg::DeclineFriend { handle }) => {
                (Request::Friend(friend_link::Action::Decline(handle)), false)
            }
            Ok(ClientMsg::RemoveFriend { handle }) => {
                (Request::Friend(friend_link::Action::Remove(handle)), false)
            }
            Ok(ClientMsg::MuteFriend { handle }) => {
                (Request::Friend(friend_link::Action::Mute(handle)), false)
            }
            Ok(ClientMsg::BlockFriend { handle }) => {
                (Request::Friend(friend_link::Action::Block(handle)), false)
            }
            // A direct message is chat: same checks and limit as `Say`.
            Ok(ClientMsg::SendDirect { handle, text }) => {
                return self.on_send_direct(handle, &text).await;
            }
            Ok(ClientMsg::DirectHistory { handle, before }) => (
                Request::Direct(DirectRequest::History { handle, before }),
                false,
            ),
            Ok(ClientMsg::DirectRead { handle, upto }) => {
                (Request::Direct(DirectRequest::Read { handle, upto }), false)
            }
            Ok(ClientMsg::ReportDirect {
                handle,
                msg,
                category,
                details,
                also_mute,
            }) => (
                Request::Direct(DirectRequest::Report {
                    handle,
                    msg,
                    category,
                    details,
                    also_mute,
                }),
                false,
            ),
            // Invites count as moves too.
            Ok(ClientMsg::InviteFriend { handle, kind }) => {
                (Request::Invite(InviteRequest::Send { handle, kind }), false)
            }
            Ok(ClientMsg::AcceptInvite { invite }) => {
                (Request::Invite(InviteRequest::Accept(invite)), false)
            }
            Ok(ClientMsg::DismissInvite { invite }) => {
                (Request::Invite(InviteRequest::Dismiss(invite)), false)
            }
            Ok(ClientMsg::InvitePlayer { id }) => {
                (Request::Invite(InviteRequest::Challenge(id)), false)
            }
            // Reports count as moves too.
            Ok(ClientMsg::Report {
                id,
                msg,
                category,
                details,
                also_mute,
            }) => (
                Request::Report {
                    id,
                    msg,
                    category,
                    details,
                    also_mute,
                },
                false,
            ),
            Ok(ClientMsg::ReportQuestion {
                place,
                source,
                question,
                category,
                text,
            }) => (
                Request::ReportQuestion {
                    place,
                    source,
                    question,
                    category,
                    text,
                },
                false,
            ),
            // Study messages have their own limit and answers.
            Ok(ClientMsg::StartChapter { master, chapter }) => {
                return self.on_study(StudyRequest::Start { master, chapter }).await;
            }
            Ok(ClientMsg::OpenSlot { slot }) => {
                return self.on_study(StudyRequest::OpenSlot(slot)).await;
            }
            Ok(ClientMsg::AnswerSlot { slot, pick }) => {
                return self.on_study(StudyRequest::AnswerSlot(slot, pick)).await;
            }
            Ok(ClientMsg::NextQuestion) => return self.on_study(StudyRequest::NextQuestion).await,
            Ok(ClientMsg::AnswerQuestion { question, pick }) => {
                return self
                    .on_study(StudyRequest::AnswerQuestion(question, pick))
                    .await;
            }
            Ok(ClientMsg::FinishChapter) => return self.on_study(StudyRequest::Finish).await,
            Ok(ClientMsg::LeaveStudy) => return self.on_study(StudyRequest::Leave).await,
            Ok(ClientMsg::GuestProgress { receipts }) => {
                return self.on_study(StudyRequest::GuestProgress(receipts)).await;
            }
            Ok(ClientMsg::StartReview { master }) => {
                return self.on_study(StudyRequest::StartReview(master)).await;
            }
            // Boss messages share the study limit (ADR 033).
            Ok(ClientMsg::StartBoss { boss }) => {
                return self.on_boss(BossRequest::Start(boss)).await;
            }
            Ok(ClientMsg::BossAnswer { pick }) => {
                return self.on_boss(BossRequest::Answer(pick)).await;
            }
            Ok(ClientMsg::DrinkCoffee) => return self.on_boss(BossRequest::Coffee).await,
            Ok(ClientMsg::LeaveBoss) => return self.on_boss(BossRequest::Leave).await,
            // Sailing has its own answers; it counts as a move for the
            // rate limit (ADR 040).
            Ok(ClientMsg::Sail { to }) => return self.on_sail(to).await,
            // The duel has its own answers and limit.
            Ok(ClientMsg::DuelDraft { step, topic }) => {
                return self.on_duel(Play::Draft { step, topic }).await;
            }
            Ok(ClientMsg::DuelAnswer { round, pick }) => {
                return self.on_duel(Play::Answer { round, pick }).await;
            }
            Ok(ClientMsg::DuelGesture { gesture }) => {
                return self.on_duel(Play::Gesture(gesture)).await;
            }
            Ok(ClientMsg::LeaveDuel) => return self.on_duel(Play::Leave).await,
            Ok(ClientMsg::JoinDuelQueue) => return self.on_queue(QueueRequest::Join).await,
            Ok(ClientMsg::LeaveDuelQueue) => return self.on_queue(QueueRequest::Leave).await,
            Ok(ClientMsg::AcceptDuel { duel }) => {
                return self.on_queue(QueueRequest::Accept(duel)).await;
            }
            Ok(ClientMsg::DeclineDuel { duel }) => {
                return self.on_queue(QueueRequest::Decline(duel)).await;
            }
            Ok(ClientMsg::JoinCircle { master, chapter }) => {
                return self.on_join_circle(master, chapter).await;
            }
            Ok(ClientMsg::LeaveCircle) => return self.on_leave_circle().await,
            Ok(ClientMsg::AskForHelp) => return self.on_ask_for_help().await,
            Ok(ClientMsg::HelpDone) => return self.on_help_done().await,
            Ok(ClientMsg::SayInCircle { text }) => {
                let spot = self.circle.name().map(Spot::Circle);
                return self.on_say(spot, &text).await;
            }
            // Group messages share the study limit too (ADR 062).
            Ok(ClientMsg::OpenGroup { boss }) => {
                return self.on_group(GroupRequest::Open(boss)).await;
            }
            Ok(ClientMsg::JoinGroup { group }) => {
                return self.on_group(GroupRequest::Join(group)).await;
            }
            Ok(ClientMsg::RemoveFromGroup { player }) => {
                return self.on_group(GroupRequest::Remove(player)).await;
            }
            Ok(ClientMsg::StartGroup) => return self.on_group(GroupRequest::Start).await,
            Ok(ClientMsg::GroupAnswer { turn, pick }) => {
                let act = Act::Answer { turn, pick };
                return self.on_group(GroupRequest::Act(act)).await;
            }
            Ok(ClientMsg::GroupHelp { turn }) => {
                return self.on_group(GroupRequest::Act(Act::Help { turn })).await;
            }
            Ok(ClientMsg::GroupCoffee) => {
                return self.on_group(GroupRequest::Act(Act::Coffee)).await;
            }
            Ok(ClientMsg::GroupReady { turn }) => {
                return self.on_group(GroupRequest::Act(Act::Ready { turn })).await;
            }
            Ok(ClientMsg::LeaveGroup) => return self.on_group(GroupRequest::Leave).await,
            Err(DecodeError::Malformed) => return self.reply_error(ErrorCode::BadMessage).await,
            Err(DecodeError::Version { got }) => {
                tracing::info!(got, "closing client with another protocol version");
                let mismatch = ServerMsg::Error {
                    code: ErrorCode::ProtocolMismatch,
                };
                let _ = self.send(&mismatch).await;
                self.close(CLOSE_PROTOCOL_MISMATCH, "protocol mismatch")
                    .await;
                return Next::Close;
            }
        };
        let limit = if is_gesture {
            &mut self.gesture_limit
        } else {
            &mut self.limit
        };
        match limit.check(Instant::now()) {
            Verdict::Allow => {}
            // A report of a question always has an answer: the player waits
            // for it. The bucket has a token again within a second.
            Verdict::Drop if matches!(request, Request::ReportQuestion { .. }) => {
                let reason = QuestionReportRefusal::SlowDown {
                    retry_after_secs: 1,
                };
                return self
                    .send(&ServerMsg::QuestionReportRefused { reason })
                    .await;
            }
            Verdict::Drop => return Next::Continue,
            Verdict::Close => {
                tracing::info!(
                    dropped = limit.dropped(),
                    "closing a client over the rate limit"
                );
                self.close(close_code::POLICY, "rate limit").await;
                return Next::Close;
            }
        }
        match request {
            Request::Room(command) => self.member.send(command),
            Request::Door => self.on_door().await,
            Request::Hide(change, target) => self.on_hide(change, target).await,
            Request::AskFriend(target) => return self.on_ask_friend(target).await,
            Request::Invite(request) => return self.on_invite(request).await,
            Request::Friend(action) => return self.on_friend_action(action).await,
            Request::Direct(request) => return self.on_direct_request(request).await,
            Request::Typing => self.on_typing(),
            Request::Report {
                id,
                msg,
                category,
                details,
                also_mute,
            } => {
                return self
                    .on_report(id, msg, category, details.as_deref(), also_mute)
                    .await;
            }
            Request::ReportQuestion {
                place,
                source,
                question,
                category,
                text,
            } => {
                return self
                    .on_question_report(place, &source, &question, category, text.as_deref())
                    .await;
            }
        }
        Next::Continue
    }

    /// The limit of the duel's messages: a gesture shares that of
    /// gestures, the rest that of moves. `Some` says the message goes no
    /// further.
    async fn over_duel_limit(&mut self, gesture: bool) -> Option<Next> {
        let limit = if gesture {
            &mut self.gesture_limit
        } else {
            &mut self.limit
        };
        match limit.check(Instant::now()) {
            Verdict::Allow => None,
            // Book ch. 6 (match guards): a lost wave needs no answer.
            Verdict::Drop if gesture => Some(Next::Continue),
            Verdict::Drop => Some(self.refuse_duel(DuelRefusal::SlowDown).await),
            Verdict::Close => {
                tracing::info!(
                    dropped = limit.dropped(),
                    "closing a client over the rate limit"
                );
                self.close(close_code::POLICY, "rate limit").await;
                Some(Next::Close)
            }
        }
    }

    /// A message of a duel going on.
    async fn on_duel(&mut self, play: Play) -> Next {
        let gesture = matches!(play, Play::Gesture(_));
        if let Some(next) = self.over_duel_limit(gesture).await {
            return next;
        }
        let Some(link) = &self.duel else {
            return self.refuse_duel(DuelRefusal::NotAvailable).await;
        };
        link.play(play).await;
        Next::Continue
    }

    /// A message about the queue.
    async fn on_queue(&mut self, request: QueueRequest) -> Next {
        if let Some(next) = self.over_duel_limit(false).await {
            return next;
        }
        if let QueueRequest::Leave = request {
            self.queue = None;
            return self.send(&ServerMsg::DuelQueue { waiting: false }).await;
        }
        let Some(account) = self.member.seat.as_ref().map(|seat| seat.account) else {
            return self.refuse_duel(DuelRefusal::SignInToPlay).await;
        };
        if let QueueRequest::Decline(duel) = request {
            let declined = self.queue.as_ref().is_some_and(|place| place.decline(duel));
            if !declined {
                return self.refuse_duel(DuelRefusal::NotAvailable).await;
            }
            self.queue = None;
            return self.send(&ServerMsg::DuelQueue { waiting: false }).await;
        }
        if self.in_duel() {
            return self.refuse_duel(DuelRefusal::InDuel).await;
        }
        // Whoever waits for a boss fight with others is as busy as in one, so
        // nobody is offered a duel while they count in a group.
        if self.busy_for_duel() {
            return self.refuse_duel(DuelRefusal::Busy).await;
        }
        match request {
            QueueRequest::Join => self.join_queue(account).await,
            QueueRequest::Accept(duel) => self.accept_duel(duel).await,
            // Both answered above.
            QueueRequest::Leave | QueueRequest::Decline(_) => Next::Continue,
        }
    }

    async fn join_queue(&mut self, account: i64) -> Next {
        // Another tab may have finished a master.
        self.reload_progress().await;
        let catalog =
            self.study.catalog.clone().filter(|catalog| {
                catalog.rules_outline().is_some() && catalog.duel_bank().is_some()
            });
        let Some(catalog) = catalog else {
            return self.refuse_duel(DuelRefusal::NotAvailable).await;
        };
        let Some(progress) = self.progress.as_ref().map(|view| view.progress.clone()) else {
            return self.refuse_duel(DuelRefusal::NotAvailable).await;
        };
        let rating = self.stored_rating(account).await;
        let joiner = Joiner {
            account,
            rating,
            progress,
            track: self.study.track,
            hidden: self.hidden_accounts(),
        };
        self.queue = Some(self.rooms.duels().queue().join(joiner));
        // Sent before the queue's own messages are read, so it comes first.
        let next = self.send(&ServerMsg::DuelQueue { waiting: true }).await;
        queue::advance(&self.rooms, &catalog);
        next
    }

    /// The rating the queue pairs by. A read that fails leaves the first
    /// rating, which only changes who is offered.
    async fn stored_rating(&mut self, account: i64) -> u32 {
        let Some(writer) = &self.chat.writer else {
            return rating::START;
        };
        // Book ch. 9 (errors): the failure is logged, and there is a value
        // to go on with.
        record::rating_of(&writer.pool, account)
            .await
            .unwrap_or_else(|error| {
                tracing::error!("reading a duel rating failed: {error}");
                rating::START
            })
    }

    async fn accept_duel(&mut self, duel: DuelId) -> Next {
        let accept = self.queue.as_ref().map(|place| place.accept(duel));
        match accept {
            None | Some(Accept::Refused) => self.refuse_duel(DuelRefusal::NotAvailable).await,
            Some(Accept::Waiting) => Next::Continue,
            Some(Accept::Ready(starting)) => {
                let pool = self.chat.writer.as_ref().map(|writer| writer.pool.clone());
                // Without them `starting` is dropped, which puts both back.
                if let (Some(pool), Some(catalog)) = (pool, self.study.catalog.clone()) {
                    // Book ch. 16 (`move`): the task owns all it uses. It
                    // runs beside this loop, which goes on reading, so this
                    // player too can leave while the duel is starting.
                    let rooms = Arc::clone(&self.rooms);
                    tokio::spawn(starting.run(rooms, pool, catalog));
                }
                Next::Continue
            }
        }
    }

    /// The accounts this connection does not hear.
    fn hidden_accounts(&self) -> HashSet<i64> {
        self.hides
            .all()
            .into_iter()
            .filter_map(Who::account)
            .collect()
    }

    /// A lesson, a review or a boss fight that started gives the place up,
    /// and so does a boss group opened or joined. The duel invites sent can no
    /// longer be accepted.
    async fn leave_queue(&mut self) -> Next {
        if let Some(seat) = &self.member.seat {
            self.rooms.invites().withdraw_duels(&[seat.account]);
        }
        if self.queue.take().is_none() {
            return Next::Continue;
        }
        self.send(&ServerMsg::DuelQueue { waiting: false }).await
    }

    /// A message of the queue, or the end of the place in it.
    async fn on_queue_message(&mut self, msg: Option<ServerMsg>) -> Next {
        match msg {
            Some(msg) => self.send(&msg).await,
            None => {
                self.queue = None;
                Next::Continue
            }
        }
    }

    /// Whether this connection's account is in a duel.
    fn in_duel(&self) -> bool {
        self.member
            .seat
            .as_ref()
            .is_some_and(|seat| self.rooms.duels().contains(seat.account))
    }

    async fn refuse_duel(&mut self, reason: DuelRefusal) -> Next {
        self.send(&ServerMsg::DuelRefused { reason }).await
    }

    /// Links this connection to its account's duel, if it is in one and not
    /// linked yet, and takes it out of its lesson circle. `fresh` is for a
    /// connection that was there when the duel started.
    async fn join_duel(&mut self, fresh: bool) -> Next {
        let Some(seat) = &self.member.seat else {
            return Next::Continue;
        };
        let (account, number) = (seat.account, seat.number());
        let linked = self.duel.as_ref().map(duel::Link::duel);
        let duels = self.rooms.duels();
        let Some(link) = duels.attach(account, number, fresh, linked).await else {
            return Next::Continue;
        };
        // A chapter, a review or a boss fight cannot go on beside a duel:
        // nothing of it was saved yet. A boss group goes on without them.
        self.study.current = None;
        self.study.fight = None;
        self.group.leave();
        self.queue = None;
        self.duel = Some(link);
        // Every start of a duel comes through here, so no duellist stays in
        // a lesson circle.
        match self.circle.leave_and_tell() {
            Some(left) => self.send(&left).await,
            None => Next::Continue,
        }
    }

    /// A message of the duel, or the end of the link to it.
    async fn on_duel_message(&mut self, msg: Option<ServerMsg>) -> Next {
        let Some(msg) = msg else {
            let greeted = self.duel.take().is_some_and(|link| link.greeted());
            // A newer connection takes the duel over. This one must end for
            // that reason, not as a slow one.
            if let Some(reason) = self.member.seat.as_mut().and_then(Seat::ended_now) {
                return self.end(reason).await;
            }
            // A link to a duel that ended before it answered.
            if !greeted {
                return Next::Continue;
            }
            // The task dropped this connection for being too slow: closed,
            // so the client reconnects and reads the duel as it is.
            self.close(close_code::AGAIN, "too slow").await;
            return Next::Close;
        };
        if let ServerMsg::DuelOver { .. } = msg {
            self.duel = None;
        }
        self.send(&msg).await
    }

    /// A door. On an island, the connection first judges whether this
    /// player may open the island's arena door (ADR 040); the room reads
    /// that only if the door is the arena's.
    async fn on_door(&mut self) {
        let island = match self.member.room() {
            RoomName {
                key: RoomKind::Island,
                place: Some(island),
                ..
            } => Some(island.clone()),
            _ => None,
        };
        let arena = match island {
            Some(island) => self.may_enter(&Place::Arena(island)).await,
            // Only an island has an arena door; elsewhere it is never read.
            None => Err(Barred::UnknownIsland),
        };
        let refused = self.member.use_door(arena.clone()).await;
        if refused.is_none() {
            // Through the door, or no longer in any room: out of the group.
            self.group.leave();
        }
        // Book ch. 6 (`if let` chains): count only an arena door the
        // room kept shut for the reason judged here.
        if let Some(DoorRefused::Barred) = refused
            && let Err(reason) = &arena
        {
            self.world.door_refused(reason);
        }
    }

    /// `Sail { to }` (ADR 040): the movement rate limit, then the rule
    /// (`world::may_enter` with this player's progress), then the room,
    /// which checks the dock and moves the player. Every refusal is a
    /// `SailRefused` with its reason, and changes nothing.
    async fn on_sail(&mut self, to: Place) -> Next {
        match self.limit.check(Instant::now()) {
            Verdict::Allow => {}
            Verdict::Drop => return self.refuse_sail(SailRefusal::SlowDown).await,
            Verdict::Close => {
                tracing::info!(
                    dropped = self.limit.dropped(),
                    "closing a client over the rate limit"
                );
                self.close(close_code::POLICY, "rate limit").await;
                return Next::Close;
            }
        }
        // An arena is behind its island's door, never at the end of a
        // boat trip; no client asks for one.
        if let Place::Arena(_) = to {
            return self.reply_error(ErrorCode::BadMessage).await;
        }
        // Book ch. 9 (Result): the reason travels to the client as it is,
        // turned into a `SailRefusal` by `From`.
        if let Err(barred) = self.may_enter(&to).await {
            return self.refuse_sail(barred.into()).await;
        }
        // Read before the room takes `to`: the track this sail would make
        // the account's (a language track's island), if any.
        let new_track = world::track_set_by(&to);
        if self.member.sail(to).await {
            self.group.leave();
            self.world.sails += 1;
            if let Some(track) = new_track {
                self.switch_track(track).await;
            }
        } else {
            // The room sent `SailRefused { NotAtDock }` and `Corrected`.
            self.world.sail_refused(&SailRefusal::NotAtDock);
        }
        Next::Continue
    }

    /// After an accepted sail to an island of a language track (M4 Task 8,
    /// the plan's open question 13): an account's track becomes `track`,
    /// on this connection for the next chapter (ADR 035) and stored for
    /// `/me` and later connections. A guest keeps the originals, and
    /// nothing is stored. The track comes from the place the server
    /// accepted, never from the client.
    ///
    /// If the write fails, the sail stands and the error is logged: the
    /// player is already on the island, and this connection follows the
    /// new track anyway. The stored track stays the old one until the next
    /// sail to a track's island writes it again.
    // Book ch. 17 (async/await): the write is awaited after the room has
    // moved the player, so the `Welcome` never waits on the database; this
    // connection reads its next message only once the write is done.
    async fn switch_track(&mut self, track: Track) {
        // Book ch. 6 (`let ... else`): only an account has a writer.
        let Some(writer) = &self.chat.writer else {
            return;
        };
        self.study.track = Some(track);
        if let Err(error) = auth::set_track(&writer.pool, writer.account, track).await {
            tracing::error!("storing the track after a sail failed, keeping the sail: {error}");
        }
    }

    /// Sends a `SailRefused` and counts it.
    async fn refuse_sail(&mut self, reason: SailRefusal) -> Next {
        self.world.sail_refused(&reason);
        self.send(&ServerMsg::SailRefused { reason }).await
    }

    /// Whether this player may enter `place` now (`world::may_enter`):
    /// an account with its stored progress, read again since another tab
    /// may have finished a master, a guest with what its receipts and
    /// this connection's chapters say. Without content no island is known.
    async fn may_enter(&mut self, place: &Place) -> Result<(), Barred> {
        if *place != Place::Plaza {
            self.reload_progress().await;
        }
        self.judge(place)
    }

    /// [`Session::may_enter`] with the progress as it is in memory: nothing
    /// to wait for.
    fn judge(&self, place: &Place) -> Result<(), Barred> {
        if *place == Place::Plaza {
            return Ok(());
        }
        // Book ch. 13 (closures): `and_then` runs the method only when there
        // is a catalog.
        let outline = self
            .study
            .catalog
            .as_deref()
            .and_then(Catalog::rules_outline)
            .ok_or(Barred::UnknownIsland)?;
        let (progress, visitor) = match &self.progress {
            Some(view) => (&view.progress, Visitor::Account),
            None => (&self.study.guest_progress, Visitor::Guest),
        };
        world::may_enter(outline, progress, visitor, place)
    }

    /// Who the player `id` is: in this room, or else in the lesson circle.
    // `&mut self` for the same reason as `store_question_report`.
    async fn identify(&mut self, id: PlayerId) -> Option<Who> {
        match self.member.identify(id).await {
            Some(who) => Some(who),
            None => self.circle.identify(id).await,
        }
    }

    /// A mute, unmute, block or unblock of the player `target` in this
    /// room or lesson circle (ADR 027). Between two accounts it is stored, and every live
    /// connection of the accounts involved reads its list again (this one
    /// too, through `next_change`). A mute with a guest on either side is
    /// kept in this connection only. After an error this account reads it too,
    /// and the player is shown only what the list says; the other account
    /// hears of the change only once it is known to be stored
    /// (`safety::apply_and_tell`). Anything else is ignored with no answer: a
    /// block with a guest on either side, an id in neither place, or the
    /// player's own account.
    async fn on_hide(&mut self, change: Change, target: PlayerId) {
        let Some(them) = self.identify(target).await else {
            return;
        };
        let me = self.member.who;
        if them == me {
            return;
        }
        let pool = self.chat.writer.as_ref().map(|writer| writer.pool.clone());
        // Book ch. 6 (match on a tuple): the arms are tried in order, so
        // the stored cases between two accounts come before the local ones.
        match (change, me.account(), them.account(), pool) {
            (_, Some(by), Some(of), Some(pool)) => {
                safety::apply_and_tell(&pool, &self.hides.watchers, change, by, of).await;
            }
            (Change::Mute, ..) => {
                self.hides.local.insert(them);
                self.send_hides();
            }
            (Change::Unmute, ..) => {
                self.hides.local.remove(&them);
                self.send_hides();
            }
            // Guests cannot write, so there is nothing to block (ADR 027).
            (Change::Block | Change::Unblock, ..) => {}
        }
    }

    /// `AskFriend`: the room says who the player is; an id from another room,
    /// or of a guest, is "not available".
    async fn on_ask_friend(&mut self, target: PlayerId) -> Next {
        if self.friends.is_none() {
            return self.refuse_friend(FriendRefusal::Guest).await;
        }
        match self.member.identify(target).await.and_then(Who::account) {
            Some(other) => self.on_friend_action(friend_link::Action::Ask(other)).await,
            None => self.refuse_friend(FriendRefusal::NotAvailable).await,
        }
    }

    async fn on_friend_action(&mut self, action: friend_link::Action) -> Next {
        let refusal = match &self.friends {
            Some(friends) => friends.act(action),
            None => Some(FriendRefusal::Guest),
        };
        match refusal {
            Some(reason) => self.refuse_friend(reason).await,
            None => Next::Continue,
        }
    }

    async fn refuse_friend(&mut self, reason: FriendRefusal) -> Next {
        self.send(&ServerMsg::FriendRefused { reason }).await
    }

    async fn on_friends(&mut self, event: friend_link::Event) -> Next {
        let Some(friends) = &mut self.friends else {
            return Next::Continue;
        };
        let msg = match event {
            friend_link::Event::Refused(reason) => Some(ServerMsg::FriendRefused { reason }),
            friend_link::Event::Read(read) => friends.learn(read),
            // The room never waits for the database, so this answers at once.
            friend_link::Event::Here => {
                let ids = self.member.among(friends.friends()).await;
                friends.learn_here(ids)
            }
        };
        match msg {
            Some(msg) => self.send(&msg).await,
            None => Next::Continue,
        }
    }

    /// `SendDirect`: checked as room chat is (access, the shared limit,
    /// the text and the word filter), then stored by the connection's direct
    /// message task, which checks the friendship.
    async fn on_send_direct(&mut self, handle: String, raw: &str) -> Next {
        let text = match self.chat.judge(raw, tokio::time::Instant::now()) {
            Ok(text) => text,
            Err(why) => return self.refuse_direct(handle, why).await,
        };
        // `judge` lets only an account through, and every account has this.
        let Some(direct) = &self.direct else {
            return self.refuse_direct(handle, ChatRefusal::Guest).await;
        };
        let action = direct_link::Action::Send {
            handle: handle.clone(),
            text,
        };
        if direct.act(action) {
            Next::Continue
        } else {
            // The database does not keep up: the player kept to the limit.
            self.fail_direct(handle).await
        }
    }

    async fn on_direct_request(&mut self, request: DirectRequest) -> Next {
        // Book ch. 6 (match): each request gives the action for the task and
        // whom to name if there is nobody to do it.
        let (handle, action) = match request {
            DirectRequest::History { handle, before } => (
                Some(handle.clone()),
                direct_link::Action::History { handle, before },
            ),
            DirectRequest::Read { handle, upto } => (
                Some(handle.clone()),
                direct_link::Action::Read { handle, upto },
            ),
            DirectRequest::Report {
                handle,
                msg,
                category,
                details,
                also_mute,
            } => {
                if self.direct.is_none() {
                    return self.refuse_report(ChatRefusal::Guest).await;
                }
                let Some(details) = clean_details(details.as_deref()) else {
                    return self.refuse_report(ChatRefusal::Invalid).await;
                };
                let action = direct_link::Action::Report {
                    handle,
                    msg,
                    category,
                    details,
                    also_mute,
                };
                (None, action)
            }
        };
        let refusal = match &self.direct {
            Some(direct) if direct.act(action) => return Next::Continue,
            Some(_) => ChatRefusal::SlowDown {
                retry_after_secs: 1,
            },
            None => ChatRefusal::Guest,
        };
        match handle {
            Some(handle) => {
                let reason = DirectRefusal::Chat { why: refusal };
                self.send(&ServerMsg::DirectRefused { handle, reason })
                    .await
            }
            // A report is answered as in a room.
            None => self.refuse_report(refusal).await,
        }
    }

    /// What the direct message task has for the client.
    async fn on_direct(&mut self, event: direct_link::Event) -> Next {
        let answer = match event {
            direct_link::Event::Answer(answer) => *answer,
            direct_link::Event::Unread(read) => {
                let msg = self.direct.as_mut().and_then(|direct| direct.learn(read));
                return match msg {
                    Some(msg) => self.send(&msg).await,
                    None => Next::Continue,
                };
            }
        };
        match answer {
            direct_link::Answer::Frame(msg) => self.send(&msg).await,
            direct_link::Answer::Stored(msg) => {
                self.chat.counts.sent += 1;
                self.send(&msg).await
            }
            direct_link::Answer::Failed(handle) => self.fail_direct(handle).await,
            direct_link::Answer::Sanctioned(handle) => self.direct_sanctioned(handle).await,
        }
    }

    /// A message the database did not take: as [`Self::refuse_line`], not
    /// flooding.
    async fn fail_direct(&mut self, handle: String) -> Next {
        let why = ChatRefusal::NotSent;
        self.chat.counts.refused(why);
        let reason = DirectRefusal::Chat { why };
        self.send(&ServerMsg::DirectRefused { handle, reason })
            .await
    }

    /// [`Self::refuse_sanctioned`], for a direct message.
    async fn direct_sanctioned(&mut self, handle: String) -> Next {
        if let Next::Close = self.reload_sanctions().await {
            return Next::Close;
        }
        let access = self.chat.access();
        // Without one, the sanction ended meanwhile: try again in a second.
        let why = access.refusal().unwrap_or(ChatRefusal::SlowDown {
            retry_after_secs: 1,
        });
        if let Next::Close = self.refuse_direct(handle, why).await {
            return Next::Close;
        }
        self.tell_access(access).await
    }

    /// The invites of M5 (F8 of the M5 plan) and of the duel (M6). Accounts
    /// only.
    async fn on_invite(&mut self, request: InviteRequest) -> Next {
        // Book ch. 6 (`let ... else`): only an account has a writer.
        let Some(writer) = &self.chat.writer else {
            return match request {
                InviteRequest::Send { .. } | InviteRequest::Challenge(_) => {
                    self.refuse_invite(None, InviteRefusal::Guest).await
                }
                InviteRequest::Accept(invite) => {
                    self.refuse_invite(Some(invite), InviteRefusal::Guest).await
                }
                InviteRequest::Dismiss(_) => Next::Continue,
            };
        };
        let (me, pool) = (writer.account, writer.pool.clone());
        match request {
            InviteRequest::Send { handle, kind } => {
                // Whoever sends a duel invite must be free to start the duel.
                if kind == InviteKind::Duel && self.busy_for_duel() {
                    return self.refuse_invite(None, InviteRefusal::Busy).await;
                }
                let catalog = self.study.catalog.clone();
                let catalog = catalog.as_deref();
                match invites::send(&self.rooms, &pool, catalog, me, &handle, kind).await {
                    Ok(handle) => self.send(&ServerMsg::InviteSent { handle, kind }).await,
                    Err(reason) => self.refuse_invite(None, reason).await,
                }
            }
            InviteRequest::Challenge(id) => {
                if self.busy_for_duel() {
                    return self.refuse_invite(None, InviteRefusal::Busy).await;
                }
                // Only a player of this room is found.
                let target = self.member.identify(id).await.and_then(Who::account);
                let catalog = self.study.catalog.clone();
                let catalog = catalog.as_deref();
                match invites::challenge(&self.rooms, &pool, catalog, me, target).await {
                    Ok(()) => self.send(&ServerMsg::ChallengeSent { id }).await,
                    Err(reason) => self.refuse_invite(None, reason).await,
                }
            }
            InviteRequest::Accept(invite) => match self.accept_invite(&pool, me, invite).await {
                Ok(()) => Next::Continue,
                Err(reason) => self.refuse_invite(Some(invite), reason).await,
            },
            // Silently: its sender is told nothing.
            InviteRequest::Dismiss(invite) => {
                let now = tokio::time::Instant::now();
                self.rooms.invites().dismiss(invite, me, now);
                Next::Continue
            }
        }
    }

    /// Accepts an invite, as its kind says. A refusal changes nothing and
    /// leaves the invite open.
    async fn accept_invite(
        &mut self,
        pool: &PgPool,
        me: i64,
        id: InviteId,
    ) -> Result<(), InviteRefusal> {
        // Book ch. 6 (Option): `ok_or` turns "no such invite" into the
        // refusal, and `?` returns it.
        let invite = self
            .rooms
            .invites()
            .find(id, me, tokio::time::Instant::now())
            .ok_or(InviteRefusal::Expired)?;
        // Moving would not end these and a duel would drop them: the player
        // is busy with them. The sender is told nothing. A boss group only
        // stands in the way of a duel: moving leaves it, as a door does.
        let busy = match invite.kind {
            InviteKind::Come => self.studying(),
            InviteKind::Duel => self.busy_for_duel(),
        };
        if busy {
            return Err(InviteRefusal::Busy);
        }
        // Book ch. 6 (match): a new kind of invite will not compile until it
        // says what accepting it does.
        match invite.kind {
            InviteKind::Come => self.accept_come(pool, me, id, invite.from).await,
            InviteKind::Duel => self.accept_challenge(pool, me, id, invite).await,
        }
    }

    /// Whether a lesson, a review or a boss fight is going on.
    fn studying(&self) -> bool {
        self.study.current.is_some() || self.study.fight.is_some()
    }

    /// Whether something here keeps this player from a duel: what they study,
    /// or their boss group (ADR 062).
    fn busy_for_duel(&self) -> bool {
        self.studying() || self.group.in_group()
    }

    /// Starts the duel `invite` asked for. Everything is judged again at this
    /// moment. The duel's messages arrive by themselves ([`Notice::Duel`]),
    /// so success sends nothing here.
    async fn accept_challenge(
        &mut self,
        pool: &PgPool,
        me: i64,
        id: InviteId,
        invite: invites::Invite,
    ) -> Result<(), InviteRefusal> {
        let from = invite.from;
        if invite.by_friendship {
            check_friends(&self.rooms, pool, me, from).await?;
        }
        let Some(catalog) = self.study.catalog.clone() else {
            return Err(InviteRefusal::NotAvailable);
        };
        invites::judge(&self.rooms, pool, Some(&catalog), from, me).await?;
        if self.rooms.whereabouts(from).is_none() {
            return Err(if invite.by_friendship {
                InviteRefusal::FriendOffline
            } else {
                InviteRefusal::NotAvailable
            });
        }
        let claim =
            || invites::claim_duel(&self.rooms, id, [from, me], tokio::time::Instant::now());
        match duel::start_invited(&self.rooms, pool, &catalog, [from, me], claim).await {
            Ok(_) => Ok(()),
            // Run out, withdrawn, taken by another accept, or its sender is
            // entering a boss group.
            Err(StartError::Withdrawn) => Err(InviteRefusal::Expired),
            Err(StartError::TooFewTopics) => Err(InviteRefusal::TooFewTopics),
            Err(_) => Err(InviteRefusal::NotAvailable),
        }
    }

    /// Goes to where the friend `from` is now. Everything is checked again at
    /// this moment: what the player is doing, the friendship and blocks,
    /// then, in one step of the directory, the friend's place, its gate and
    /// its plaza's cap.
    async fn accept_come(
        &mut self,
        pool: &PgPool,
        me: i64,
        id: InviteId,
        from: i64,
    ) -> Result<(), InviteRefusal> {
        // Progress first: the gate is judged inside the directory, which
        // cannot wait for the database.
        self.reload_progress().await;
        check_friends(&self.rooms, pool, me, from).await?;
        // A player in a duel stays where they are.
        if self.in_duel() {
            return Err(InviteRefusal::Busy);
        }
        let way = self
            .rooms
            .reserve(&self.member, from, |place| self.judge(place))?;
        // Book ch. 6 (match): `None` is already being in the friend's room.
        match way {
            Some(way) => {
                let place = way.place();
                if !self.member.travel(way).await {
                    return Err(InviteRefusal::NotAvailable);
                }
                self.group.leave();
                // A circle is for one language (ADR 064), and a friend's
                // plaza may be in the other one.
                let lang = self.member.room().lang;
                if let Some(left) = self.circle.leave_other_language(lang) {
                    // A dead socket closes at the next send; the move is done.
                    let _ = self.send(&left).await;
                }
                // The boat crossing to a track's island sets the track, as
                // a sail does.
                if let Some(track) = place.as_ref().and_then(world::track_set_by) {
                    self.switch_track(track).await;
                }
            }
            // Nobody moves, but the accept is still answered: the room says
            // again where the player is.
            None => {
                let id = self.member.id;
                self.member.send(Command::Resync { id });
            }
        }
        self.rooms.invites().close(id, me);
        Ok(())
    }

    async fn refuse_invite(&mut self, invite: Option<InviteId>, reason: InviteRefusal) -> Next {
        self.send(&ServerMsg::InviteRefused { invite, reason })
            .await
    }

    /// The player is typing: the room tells the others who hear them.
    /// Only from a connection that may write now, so never from a guest
    /// (nor from a new account still waiting, nor from a muted one);
    /// anything else is ignored with no answer. Nothing is stored or
    /// logged: there is no text.
    fn on_typing(&self) {
        if self.chat.access() == ChatAccess::Open {
            self.member.send(Command::Typing { id: self.member.id });
        }
    }

    /// A report of the player `target` in this room, maybe of one of their
    /// messages (ADR 027). Answers `Reported` once stored, before the mute
    /// that may come with it, or `ChatRefused`: `Guest` from a guest,
    /// `SlowDown` over the hourly limit, and `Invalid` for anything else (a
    /// target that is a guest, not in the room or the lesson circle, or
    /// the reporter's own account; a message that is not theirs in either;
    /// details too long). The details, the
    /// category and the messages are never logged.
    async fn on_report(
        &mut self,
        target: PlayerId,
        msg: Option<MessageId>,
        category: Option<ReportCategory>,
        details: Option<&str>,
        also_mute: bool,
    ) -> Next {
        let Some(writer) = &self.chat.writer else {
            return self.refuse_report(ChatRefusal::Guest).await;
        };
        let (reporter, pool) = (writer.account, writer.pool.clone());
        let Some(details) = clean_details(details) else {
            return self.refuse_report(ChatRefusal::Invalid).await;
        };
        let in_room = self.member.identify(target).await;
        let in_circle = self.circle.identify(target).await;
        // Book ch. 6 (`let ... else`): only an account in this room or
        // lesson circle, other than the reporter's own, can be reported.
        let Some(Who::Account(reported)) = in_room.or(in_circle) else {
            return self.refuse_report(ChatRefusal::Invalid).await;
        };
        if reported == reporter {
            return self.refuse_report(ChatRefusal::Invalid).await;
        }
        // Where the reported player can have written to this one. A player
        // may be in both; the message says which. With no message, it is the
        // one with their newest recent line, or else the room.
        let room = in_room.map(|_| Spot::Room(self.member.room().clone()));
        let circle = in_circle.and(self.circle.name()).map(Spot::Circle);
        let mut spots: Vec<Spot> = room.into_iter().chain(circle).collect();
        if msg.is_none() && spots.len() > 1 {
            let keys: Vec<String> = spots.iter().map(Spot::key).collect();
            match safety::latest_place(&pool, reported, &keys).await {
                // Book ch. 8 (vectors): the sort is stable and `false` comes
                // before `true`, so with no recent line the room stays first.
                Ok(latest) => spots.sort_by_key(|spot| Some(spot.key()) != latest),
                Err(error) => {
                    tracing::error!("{error}");
                    return Next::Continue;
                }
            }
        }
        let mut outcome = Err(safety::ReportError::ForeignMessage);
        for spot in spots {
            let key = spot.key();
            let new = safety::NewReport {
                reporter,
                reported,
                room: &key,
                msg,
                category,
                details: details.as_ref(),
            };
            outcome = safety::report(&pool, &new).await;
            // Not said there: look in the other place.
            if !matches!(outcome, Err(safety::ReportError::ForeignMessage)) {
                break;
            }
        }
        match outcome {
            Ok(()) => {}
            Err(safety::ReportError::OverLimit { retry_after_secs }) => {
                return self
                    .refuse_report(ChatRefusal::SlowDown { retry_after_secs })
                    .await;
            }
            Err(safety::ReportError::ForeignMessage) => {
                return self.refuse_report(ChatRefusal::Invalid).await;
            }
            // No answer: the client's report window waits for `Reported` and
            // says by itself, after some seconds, that it could not send.
            // The error names the failure only.
            Err(error @ safety::ReportError::Db(_)) => {
                tracing::error!("{error}");
                return Next::Continue;
            }
        }
        // The report is stored, so the answer goes now: the mute may wait for
        // the database as long again, and the client's report window would
        // give up meanwhile (`REPORT_ANSWER_SECS`).
        let next = self.send(&ServerMsg::Reported).await;
        // `also_mute` is a Task 11 mute, stored the same way, also when the
        // answer could not be sent: the player asked for both.
        if also_mute {
            // After `Reported`, so the client gets the toast before the new
            // hidden list; every tab of the reporter reads its list again,
            // also after an error (see `on_hide`).
            let watchers = &self.hides.watchers;
            safety::apply_and_tell(&pool, watchers, Change::Mute, reporter, reported).await;
        }
        next
    }

    async fn refuse_report(&mut self, reason: ChatRefusal) -> Next {
        self.send(&ServerMsg::ChatRefused { reason }).await
    }

    /// A report of a question the player answered on this connection (ADR
    /// 050). Always answers: `QuestionReported` once stored, or
    /// `QuestionReportRefused` with the reason. One over the rate limit is
    /// answered `slow_down` before it gets here. The text, the category and
    /// the question are never logged.
    async fn on_question_report(
        &mut self,
        place: QuestionPlace,
        source: &str,
        question: &QuestionId,
        category: QuestionCategory,
        text: Option<&str>,
    ) -> Next {
        let stored = self
            .store_question_report(place, source, question, category, text)
            .await;
        // Book ch. 9 (`Result`): the refusals all leave through one `Err`,
        // so none of them can be left without an answer.
        self.send(&match stored {
            Ok(()) => ServerMsg::QuestionReported,
            Err(reason) => ServerMsg::QuestionReportRefused { reason },
        })
        .await
    }

    // `&mut self` changes nothing here. The future of a `&self` could only
    // move between threads if a socket could be shared by them, and it
    // cannot (Book ch. 16, `Send` and `Sync`); a `&mut self` is never shared.
    async fn store_question_report(
        &mut self,
        place: QuestionPlace,
        source: &str,
        question: &QuestionId,
        category: QuestionCategory,
        text: Option<&str>,
    ) -> Result<(), QuestionReportRefusal> {
        let writer = self.chat.writer.as_ref();
        let writer = writer.ok_or(QuestionReportRefusal::Guest)?;
        let details = clean_details(text).ok_or(QuestionReportRefusal::TooLong)?;
        // What the client says only finds the entry; the entry is stored.
        let judged = self.study.judged.find(place, source, question);
        let judged = judged.ok_or(QuestionReportRefusal::NotAnswered)?;
        let (pool, account) = (&writer.pool, writer.account);
        questions::report(pool, account, judged, category, details.as_ref())
            .await
            .map_err(|error| match error {
                QuestionReportError::AlreadyOpen => QuestionReportRefusal::AlreadyOpen,
                QuestionReportError::OverLimit { retry_after_secs } => {
                    QuestionReportRefusal::SlowDown { retry_after_secs }
                }
                // The error names the failure only.
                QuestionReportError::Db(_) => {
                    tracing::error!("{error}");
                    QuestionReportRefusal::Failed
                }
            })
    }

    /// Reads the account's stored mutes and blocks again, after a change. If
    /// the read fails or takes too long, the player would go on hearing
    /// someone just muted or blocked, so the connection ends
    /// ([`Self::end_to_retry`]).
    async fn reload_hides(&mut self) -> Next {
        let Some(writer) = &self.chat.writer else {
            return Next::Continue;
        };
        match read_hides(&writer.pool, writer.account).await {
            Ok(stored) => self.hides.stored = stored,
            Err(error) => {
                tracing::error!("{error}, closing");
                return self.end_to_retry().await;
            }
        }
        self.send_hides();
        if let Some(place) = &self.queue {
            place.set_hidden(self.hidden_accounts());
        }
        Next::Continue
    }

    /// Ends a connection that cannot know what now holds for its account:
    /// `ServerError` and a close with 1011, as after a failed join. The
    /// client reconnects, and the join reads everything again or refuses.
    async fn end_to_retry(&mut self) -> Next {
        if let Next::Continue = self.reply_error(ErrorCode::ServerError).await {
            self.close(close_code::ERROR, "try again").await;
        }
        Next::Close
    }

    /// Gives the room this connection's list; it answers with `Hidden`.
    fn send_hides(&mut self) {
        self.member.send(Command::SetHides {
            id: self.member.id,
            hides: self.hides.all(),
        });
        // The lesson circle and the boss group filter by the same list.
        self.circle.set_hides(self.hides.all());
        self.group.set_hides(self.hides.all());
        // A line already shown goes too.
        self.help.hide(&self.hides.all());
    }

    /// Handles one chat message (ADR 025): checks it and puts it in the row of
    /// [`Lines`], which are stored one at a time beside the loop. The room gets
    /// a message once it is stored and only broadcasts it, so it never awaits
    /// (ADR 010). Filtered words are masked before the text is stored or sent
    /// (see `judge` and [`filter`]). The text is never logged.
    ///
    /// While the connection lasts, every message gets one answer: it is heard
    /// ([`Self::on_stored`]) or refused. The refusals given here do not wait for the row, so they may
    /// come before the answers to earlier messages.
    async fn on_say(&mut self, spot: Option<Spot>, raw: &str) -> Next {
        let now = tokio::time::Instant::now();
        let text = match self.chat.judge(raw, now) {
            Ok(text) => text,
            Err(reason) => return self.refuse_say(reason).await,
        };
        // A line for a lesson circle from a player who is in none.
        let Some(spot) = spot else {
            return self.refuse_line(ChatRefusal::NotSent).await;
        };
        if self.lines.waiting.len() >= self.lines.most {
            // The player kept to the limit; it is the database that does not
            // keep up. So it is the same refusal as when it fails.
            return self.refuse_line(ChatRefusal::NotSent).await;
        }
        self.lines.waiting.push_back(Line { spot, text });
        self.store_next().await
    }

    /// Starts to store the message whose turn it is, if none is being stored.
    /// What changed while the messages waited is seen here: after a mute, or
    /// in another room or circle, they are refused, each one, and not stored.
    async fn store_next(&mut self) -> Next {
        // Book ch. 19 (`while let`): it goes on until a message is being
        // stored or none is left.
        while self.lines.storing.is_none()
            && let Some(line) = self.lines.waiting.pop_front()
        {
            let reason = match (self.chat.access().refusal(), &self.chat.writer) {
                (Some(reason), _) => reason,
                (None, Some(writer)) if self.is_at(&line.spot) => {
                    self.lines.store(writer, line);
                    break;
                }
                (None, _) => ChatRefusal::NotSent,
            };
            if let Next::Close = self.refuse_line(reason).await {
                return Next::Close;
            }
        }
        Next::Continue
    }

    /// Whether the player is still where a line was said.
    fn is_at(&self, spot: &Spot) -> bool {
        match spot {
            Spot::Room(room) => room == self.member.room(),
            Spot::Circle(circle) => self.circle.name().as_ref() == Some(circle),
        }
    }

    /// The database answered about a message: the room or the circle hears
    /// it, or the sender is told why not. Then the next one goes.
    async fn on_stored(&mut self, answer: Answer) -> Next {
        let next = match answer.stored {
            Ok(Some((stored, text))) if self.is_at(&answer.spot) => {
                self.chat.counts.sent += 1;
                // Book ch. 4 (ownership): the text moves into the command,
                // with no copy.
                let text = text.into_string();
                match answer.spot {
                    Spot::Room(_) => self.member.send(Command::Say {
                        id: self.member.id,
                        msg: stored.id,
                        text,
                        at: stored.at,
                    }),
                    Spot::Circle(_) => self.circle.say(stored.id, text, stored.at),
                }
                Next::Continue
            }
            // The player went through a door, sailed or left the circle
            // meanwhile, and is not back. The room where it was said no longer knows them, and to
            // the new one they said nothing. It is stored although nobody heard it, as may
            // happen after an error too.
            Ok(Some(_)) => self.refuse_line(ChatRefusal::NotSent).await,
            // A mute or a ban this connection had not heard of.
            Ok(None) => self.refuse_sanctioned().await,
            // Nobody hears an unstored message: a report must be able to
            // point at every message (Task 12). The sender is told, and may
            // send it again. When the time ran out during the commit, the
            // message may be stored after all (`db::limited`). Nobody hears it
            // even then; only the context copy of a later report could show
            // it. The error names the failure only.
            Err(error) => {
                tracing::error!("storing a message failed: {error}");
                self.refuse_line(ChatRefusal::NotSent).await
            }
        };
        match next {
            Next::Continue => self.store_next().await,
            Next::Close => Next::Close,
        }
    }

    /// Refuses a message that had passed the checks: counts it and tells the
    /// sender. Unlike [`Self::refuse_say`] it is not flooding: when the player
    /// sent it, nothing said that it would fail.
    async fn refuse_line(&mut self, reason: ChatRefusal) -> Next {
        self.chat.counts.refused(reason);
        self.send(&ServerMsg::ChatRefused { reason }).await
    }

    /// The player left with messages on their way: gives them
    /// `Settings::last_lines` to be heard, all together, in the room the
    /// player is still in. A newer connection of the account does not wait for
    /// that.
    ///
    /// Nobody reads the refusals any more, so one that cannot be sent ends
    /// nothing here: the next message still goes.
    async fn finish_lines(&mut self) {
        let limit = self.rooms.settings().last_lines;
        let heard = async {
            while self.lines.len() > 0 {
                if self.lines.storing.is_none() {
                    // It takes at least one message out of the row.
                    let _ = self.store_next().await;
                    continue;
                }
                let answer = tokio::select! {
                    _ = seat_ended(&mut self.member.seat) => return,
                    // Read and thrown away: a full outbox would make the room
                    // drop this player as too slow, and then nobody hears
                    // them. `None`: it has done so.
                    msg = self.member.outbox.recv() => match msg {
                        Some(_) => continue,
                        None => return,
                    },
                    // As the outbox: the circle drops whoever does not read.
                    _ = self.circle.next() => continue,
                    answer = self.lines.next() => answer,
                };
                // A sanction keeps out the ones behind it too, and there is
                // nobody to tell which. So it is not read: the time limit
                // below must never cut a transaction short (`db::limited`).
                if let Ok(None) = answer.stored {
                    self.chat.counts.refused(ChatRefusal::NotSent);
                    return;
                }
                let _ = self.on_stored(answer).await;
            }
        };
        // Out of time: `handle` counts what is left.
        let _ = tokio::time::timeout(limit, heard).await;
    }

    /// Refuses a chat message: counts it, tells the sender why, and closes a
    /// connection that keeps sending them.
    async fn refuse_say(&mut self, reason: ChatRefusal) -> Next {
        self.refuse_chat(reason, &ServerMsg::ChatRefused { reason })
            .await
    }

    /// [`Self::refuse_say`], for a direct message.
    async fn refuse_direct(&mut self, handle: String, why: ChatRefusal) -> Next {
        let reason = DirectRefusal::Chat { why };
        let msg = ServerMsg::DirectRefused { handle, reason };
        self.refuse_chat(why, &msg).await
    }

    /// Counts a refused message and sends `msg`, which says why, unless the
    /// connection has been refused too often: both chats count together.
    async fn refuse_chat(&mut self, reason: ChatRefusal, msg: &ServerMsg) -> Next {
        self.chat.counts.refused(reason);
        // Tokio's clock, so a test can pause it and move it forward.
        let now = tokio::time::Instant::now();
        if self.chat.flood.refused(now.into_std()) {
            tracing::info!("closing a client flooding the chat");
            self.close(close_code::POLICY, "rate limit").await;
            return Next::Close;
        }
        self.send(msg).await
    }

    /// The database refused a message this connection had let through: the
    /// account is under a sanction whose notice never came. Reads it: a ban
    /// ends the connection, and under a mute the sender is told why and that
    /// the chat is closed.
    async fn refuse_sanctioned(&mut self) -> Next {
        if let Next::Close = self.reload_sanctions().await {
            return Next::Close;
        }
        let access = self.chat.access();
        let Some(reason) = access.refusal() else {
            // The sanction ended in the meantime, but the message was not
            // stored: the sender may try again in a second, and the database
            // decides again.
            return self
                .refuse_say(ChatRefusal::SlowDown {
                    retry_after_secs: 1,
                })
                .await;
        };
        if let Next::Close = self.refuse_say(reason).await {
            return Next::Close;
        }
        self.tell_access(access).await
    }

    /// Reads the account's sanctions again, here in the loop, and applies
    /// them. Nothing else of this connection runs meanwhile, so the read has
    /// the time limits of [`check_standing`], but it does not queue for a turn
    /// behind the checks. A failed read changes nothing, and the caller
    /// decides what it means.
    async fn read_sanctions(&mut self) -> Result<Next, sqlx::Error> {
        let Some(writer) = &self.chat.writer else {
            return Ok(Next::Continue);
        };
        let standing = check_standing(&writer.pool, writer.account).await?;
        self.check.outdate();
        let at = tokio::time::Instant::now();
        Ok(self.apply(Found { standing, at }).await)
    }

    /// Keeps the mute that was found, if any, or ends the connection under a
    /// ban.
    async fn apply(&mut self, found: Found) -> Next {
        match found.standing {
            Standing::Allowed { mute } => {
                let mute = mute.map(|hold| Wait::read_at(found.at, hold));
                self.chat.learn(mute, found.at);
                Next::Continue
            }
            Standing::Banned => self.end(Ended::Banned).await,
        }
    }

    /// [`Self::read_sanctions`], when something says that they changed. If
    /// the read fails or takes too long, the account may be banned, so the
    /// connection ends ([`Self::end_to_retry`]).
    async fn reload_sanctions(&mut self) -> Next {
        match self.read_sanctions().await {
            Ok(next) => next,
            // A fixed text, with no detail of the account or its sanction.
            Err(_) => {
                tracing::error!("reading a player's sanctions again failed, closing");
                self.end_to_retry().await
            }
        }
    }

    /// What a check found (see [`Check`]), which never gives an answer older
    /// than what a notice brought. The client is told only what changed: a
    /// mute that began, or that it may write, or something the mute covered
    /// and that still applies, the rest of the wait or the first chapter.
    async fn on_check(&mut self, found: Found) -> Next {
        match self.apply(found).await {
            Next::Continue => self.tell_new_access().await,
            Next::Close => Next::Close,
        }
    }

    /// `JoinCircle`, the only way into a lesson circle: the client says
    /// when it has a lesson on screen.
    async fn on_join_circle(&mut self, master: MasterId, chapter: Option<u8>) -> Next {
        // Another lesson is on screen, whatever becomes of this request.
        self.circle.leave_other(&master);
        match self.circle.check_limit() {
            Verdict::Allow => {}
            Verdict::Drop => return self.refuse_circle(CircleRefusal::SlowDown).await,
            Verdict::Close => return self.close_over_circle_limit().await,
        }
        // No lesson circle beside a duel.
        if self.in_duel() || !self.may_join_circle(&master, chapter).await {
            self.circle.leave();
            return self.refuse_circle(CircleRefusal::NotAllowed).await;
        }
        let view = CircleMember {
            id: self.member.id,
            name: self.member.name.clone(),
            look: self.member.look,
            chapter,
            help: None,
        };
        // The language is the plaza's: a door or a voyage keeps it, and an
        // invite that changes it leaves the circle (`accept_invite`).
        let lang = self.member.room().lang;
        let hides = self.hides.all();
        self.circle.join(lang, master, view, self.member.who, hides);
        Next::Continue
    }

    /// Whether this player may study `master`, and the lesson has `chapter`.
    async fn may_join_circle(&mut self, master: &MasterId, chapter: Option<u8>) -> bool {
        let Some(catalog) = self.study.catalog.clone() else {
            return false;
        };
        let Some(outline) = catalog.rules_outline() else {
            return false;
        };
        let lang = lang_of(self.study.lang.tag()).unwrap_or(ContentLang::Pt);
        let Some(lesson) = catalog.lesson_view(master, lang) else {
            return false;
        };
        if chapter.is_some_and(|n| lesson.chapters.iter().all(|view| view.index != n)) {
            return false;
        }
        self.reload_progress().await;
        study::may_study(outline, master, self.player()).is_ok()
    }

    /// Who is studying on this connection, with their progress.
    fn player(&self) -> study::Player<'_> {
        match &self.progress {
            Some(view) => study::Player::Account {
                progress: &view.progress,
                track: self.study.track,
            },
            None => study::Player::Guest(&self.study.guest_progress),
        }
    }

    async fn on_leave_circle(&mut self) -> Next {
        // Leaving is never refused; the limit only stops a flood.
        self.circle.leave();
        match self.circle.check_limit() {
            Verdict::Allow | Verdict::Drop => Next::Continue,
            Verdict::Close => self.close_over_circle_limit().await,
        }
    }

    /// `AskForHelp` carries nothing: the step comes from the chapter going
    /// on in this connection (M7).
    async fn on_ask_for_help(&mut self) -> Next {
        match self.circle.check_limit() {
            Verdict::Allow => {}
            Verdict::Drop => return self.refuse_circle(CircleRefusal::SlowDown).await,
            Verdict::Close => return self.close_over_circle_limit().await,
        }
        let place = self.study.current.as_ref().and_then(study::Session::place);
        let every = self.rooms.settings().help_every;
        match self.circle.ask_for_help(place, every) {
            Ok((master, chapter)) => {
                self.member.send(Command::HelpWanted {
                    id: self.member.id,
                    master,
                    chapter,
                });
                Next::Continue
            }
            Err(reason) => self.refuse_circle(reason).await,
        }
    }

    /// The room passed on the request for help of `asker`: shows its line if
    /// this player is one to read it.
    async fn on_help_wanted(&mut self, asker: PlayerId) -> Next {
        let circles = self.rooms.circles();
        // Gone already: the request ended before this connection read of it.
        let Some(call) = circles.board().find(asker) else {
            return Next::Continue;
        };
        // The end of an older line goes first.
        for msg in self.help.ended() {
            if let Next::Close = self.send(&msg).await {
                return Next::Close;
            }
        }
        if !self.reads_help(call.master()) {
            return Next::Continue;
        }
        let who = self.member.who;
        let every = self.rooms.settings().help_line_every;
        // The wait is counted last, so only a line really shown uses it.
        let admit = || circles.board().may_line(who, every, Instant::now());
        // The room filtered by these already; a mute may have come since.
        match self.help.show(call, &self.hides.all(), admit) {
            Some(line) => self.send(&line).await,
            None => Next::Continue,
        }
    }

    /// Whether this player can help with `master` now: an account that
    /// finished it, neither studying nor fighting. All of it is the
    /// server's own data.
    fn reads_help(&self, master: &MasterId) -> bool {
        // A guest has no stored progress.
        let Some(view) = &self.progress else {
            return false;
        };
        let catalog = self.study.catalog.as_ref();
        let Some(outline) = catalog.and_then(|catalog| catalog.rules_outline()) else {
            return false;
        };
        master_done(outline, &view.progress, master)
            // A lesson, a review or a solo boss fight.
            && !self.studying()
            // A circle, also one joined only to help.
            && self.circle.master().is_none()
            && !self.group.in_group()
            && !self.in_duel()
    }

    async fn on_help_done(&mut self) -> Next {
        // Like leaving, never refused; the limit only stops a flood.
        self.circle.end_help();
        match self.circle.check_limit() {
            Verdict::Allow | Verdict::Drop => Next::Continue,
            Verdict::Close => self.close_over_circle_limit().await,
        }
    }

    /// A request for help ends when its player moves on: called after each
    /// turn of the connection's loop, whatever it changed in the lessons.
    fn follow_help(&mut self) {
        let now = self.study.current.as_ref().and_then(study::Session::place);
        self.circle.follow(now.as_ref());
    }

    /// Tells the room when the connection's circle changed: joined, left for
    /// any reason, or another master's.
    fn follow_mark(&mut self) {
        let master = self.circle.master();
        if self.marked.as_ref() == master {
            return;
        }
        self.marked = master.cloned();
        self.member.send(Command::Studying {
            id: self.member.id,
            master: self.marked.clone(),
        });
    }

    /// Counts who studies at each master of this island, without the people
    /// this player does not hear, and tells the client if that changed.
    async fn tell_counts(&mut self) -> Next {
        let Some((lang, island)) = &self.island_counts.here else {
            return Next::Continue;
        };
        let outline = self
            .study
            .catalog
            .as_ref()
            .and_then(|catalog| catalog.rules_outline());
        // Book ch. 13 (iterators): from all the tracks to the one island,
        // and from it to the ids of its masters.
        let masters = outline
            .into_iter()
            .flat_map(|outline| &outline.tracks)
            .flat_map(|track| &track.islands)
            .filter(|outline| outline.island == *island)
            .flat_map(|outline| &outline.masters)
            .map(|master| master.id.clone());
        let counts = self
            .rooms
            .circles()
            .count(*lang, masters, &self.hides.all());
        let every = self.rooms.settings().study_counts_every;
        match self
            .island_counts
            .check(counts, tokio::time::Instant::now(), every)
        {
            Some(msg) => self.send(&msg).await,
            None => Next::Continue,
        }
    }

    async fn refuse_circle(&mut self, reason: CircleRefusal) -> Next {
        self.send(&ServerMsg::CircleRefused { reason }).await
    }

    async fn close_over_circle_limit(&mut self) -> Next {
        tracing::info!(
            dropped = self.circle.dropped(),
            "closing a client over the circle rate limit"
        );
        self.close(close_code::POLICY, "rate limit").await;
        Next::Close
    }

    /// Handles one study message (ADR 030), after the study rate limit:
    /// over it, the message is dropped with `SlowDown`, and a connection
    /// that keeps going is closed with 1008, as for moves. Everything is
    /// judged by the session in `study.rs`; only starting and finishing
    /// a chapter touch the database here. Nothing is logged but counts.
    async fn on_study(&mut self, request: StudyRequest) -> Next {
        // Closing the lesson leaves its circle, even over the rate limit.
        if matches!(request, StudyRequest::Leave) {
            self.circle.leave();
        }
        match self.study.limit.check(Instant::now()) {
            Verdict::Allow => {}
            Verdict::Drop => return self.refuse_study(StudyRefusal::SlowDown).await,
            Verdict::Close => {
                tracing::info!(
                    dropped = self.study.limit.dropped(),
                    "closing a client over the study rate limit"
                );
                self.close(close_code::POLICY, "rate limit").await;
                return Next::Close;
            }
        }
        // Nothing new starts beside a duel.
        let starts = matches!(
            request,
            StudyRequest::Start { .. } | StudyRequest::StartReview(_)
        );
        if starts && self.in_duel() {
            return self.refuse_duel(DuelRefusal::InDuel).await;
        }
        // A review takes the lesson's place on screen.
        if matches!(request, StudyRequest::StartReview(_)) {
            self.circle.leave();
        }
        let answer = match request {
            StudyRequest::Start { master, chapter } => self
                .start_chapter(&master, chapter)
                .await
                .map(|started| vec![started]),
            StudyRequest::Finish => return self.finish_chapter().await,
            StudyRequest::GuestProgress(receipts) => return self.guest_progress(&receipts).await,
            StudyRequest::StartReview(master) => self
                .start_review(&master)
                .await
                .map(|started| vec![started]),
            StudyRequest::Leave => {
                // Nothing is saved before `ChapterDone`, so there is
                // nothing to undo: the session is simply dropped.
                self.study.current = None;
                Ok(Vec::new())
            }
            StudyRequest::OpenSlot(slot) => self
                .with_session(|session| session.open_slot(&slot))
                .map(|msg| vec![msg]),
            StudyRequest::AnswerSlot(slot, pick) => self
                .with_session(|session| session.answer_slot(&slot, pick))
                .map(|msg| vec![msg]),
            StudyRequest::NextQuestion => self
                .with_session(|session| session.next_question())
                .map(|msg| vec![msg]),
            StudyRequest::AnswerQuestion(question, pick) => {
                let judged = self.with_session(|session| session.answer_question(&question, pick));
                // Before the answers go: a review may be over with them.
                if judged.is_ok() {
                    let current = self.study.current.as_ref();
                    let served = current.and_then(study::Session::served);
                    self.study.remember(served);
                }
                judged
            }
        };
        if starts && answer.is_ok() && matches!(self.leave_queue().await, Next::Close) {
            return Next::Close;
        }
        match answer {
            Ok(msgs) => {
                for msg in &msgs {
                    if let Next::Close = self.send(msg).await {
                        return Next::Close;
                    }
                }
                // A review ends by itself with the right answer to its
                // last question.
                match self
                    .study
                    .current
                    .as_ref()
                    .and_then(study::Session::reviewed)
                {
                    Some(reviewed) => self.finish_review(reviewed).await,
                    None => Next::Continue,
                }
            }
            Err(reason) => self.refuse_study(reason).await,
        }
    }

    /// Starts the spaced review of `master`, ending the chapter or review
    /// going on (if any), refused or not. Accounts only (the plan's open
    /// question 3), and only when the review is due by the server's clock.
    /// A boss group is left only once the review starts.
    async fn start_review(&mut self, master: &MasterId) -> Result<ServerMsg, StudyRefusal> {
        self.study.current = None;
        self.study.fight = None;
        let Some(writer) = &self.chat.writer else {
            return Err(StudyRefusal::SignInToPlay);
        };
        let catalog = self
            .study
            .catalog
            .clone()
            .ok_or(StudyRefusal::AssessmentUnavailable)?;
        let assessment = catalog
            .assessment()
            .ok_or(StudyRefusal::AssessmentUnavailable)?;
        let outline = catalog
            .rules_outline()
            .ok_or(StudyRefusal::AssessmentUnavailable)?;
        // A master that left the content has nothing to review.
        study::find_master(outline, master).ok_or(StudyRefusal::Locked)?;
        let lang = lang_of(self.study.lang.tag()).unwrap_or(ContentLang::Pt);
        let lesson = catalog
            .lesson_view(master, lang)
            .ok_or(StudyRefusal::Locked)?;
        let now = self.rooms.settings().clock.now_secs();
        let step = match progress::due_step(&writer.pool, writer.account, master, now).await {
            Ok(Some(step)) => step,
            // Not due yet, or never finished.
            Ok(None) => return Err(StudyRefusal::OutOfOrder),
            // Nothing was changed, and the player may try again. The
            // error names the failure only.
            // Book ch. 9 (recoverable errors): the database error stays in
            // the log; the client gets its own reason, not "not due".
            Err(error) => {
                tracing::error!("reading a review failed: {error}");
                return Err(StudyRefusal::ServerError);
            }
        };
        let master_assessment = assessment.masters.iter().find(|m| &m.master == master);
        let session = study::start_review(
            &lesson,
            master_assessment,
            lang,
            self.study.track,
            step,
            study::Rng::new(shuffle_seed()),
        )?;
        let started = session.started();
        self.study.current = Some(session);
        self.group.leave();
        self.study.counts.reviews_started += 1;
        Ok(started)
    }

    /// Records a review whose last question was answered right, then
    /// sends `ReviewDone` and the account's new progress. Otherwise the
    /// tab is always told why: `OutOfOrder` when another tab finished the
    /// review first, `ServerError` on a database error (the review stays
    /// due, and the error is logged).
    async fn finish_review(&mut self, reviewed: study::Reviewed) -> Next {
        self.study.current = None;
        // A review only starts for an account.
        let Some(writer) = &self.chat.writer else {
            return Next::Continue;
        };
        let settings = self.rooms.settings();
        let update = progress::ReviewUpdate {
            step: reviewed.step,
            due_in_days: reviewed.due_in_days,
            needs_review: reviewed.needs_review,
        };
        let saved = progress::save_review(
            &writer.pool,
            writer.account,
            &reviewed.master,
            update,
            settings.clock.now_secs(),
            settings.review_day,
        )
        .await;
        // Book ch. 6 (match): every outcome of the save answers the tab,
        // so the player never waits on a frame that will not come.
        match saved {
            Ok(true) => {}
            // Another tab finished this review first: it counted there,
            // and this one changes nothing. The review is no longer due.
            Ok(false) => return self.refuse_study(StudyRefusal::OutOfOrder).await,
            Err(error) => {
                tracing::error!("saving a review failed: {error}");
                return self.refuse_study(StudyRefusal::ServerError).await;
            }
        }
        self.study.counts.reviews_done += 1;
        self.reload_progress().await;
        if let Next::Close = self.send(&reviewed.done()).await {
            return Next::Close;
        }
        self.send_progress().await
    }

    /// Sends an account's progress as it is now; nothing to a guest.
    async fn send_progress(&mut self) -> Next {
        match &self.progress {
            Some(view) => {
                let msg = ServerMsg::Progress {
                    progress: view.clone(),
                };
                self.send(&msg).await
            }
            None => Next::Continue,
        }
    }

    /// Runs `step` on the chapter going on, or refuses with `NoSession`.
    fn with_session<T>(
        &mut self,
        step: impl FnOnce(&mut study::Session) -> Result<T, StudyRefusal>,
    ) -> Result<T, StudyRefusal> {
        // Book ch. 6 (Option): `ok_or` turns "no session" into the refusal,
        // and `?` returns it.
        let session = self.study.current.as_mut().ok_or(StudyRefusal::NoSession)?;
        step(session)
    }

    /// Starts a chapter, ending the one going on (if any), refused or not.
    /// A boss group is left only once the chapter starts.
    async fn start_chapter(
        &mut self,
        master: &MasterId,
        chapter: u8,
    ) -> Result<ServerMsg, StudyRefusal> {
        self.study.current = None;
        self.study.fight = None;
        // The `Arc` is cloned so the catalog stays borrowed while the
        // session (part of `self`) changes below.
        let catalog = self
            .study
            .catalog
            .clone()
            .ok_or(StudyRefusal::AssessmentUnavailable)?;
        let assessment = catalog
            .assessment()
            .ok_or(StudyRefusal::AssessmentUnavailable)?;
        let outline = catalog
            .rules_outline()
            .ok_or(StudyRefusal::AssessmentUnavailable)?;
        // The content's own `Lang` (the same two languages, from the
        // content crate's side), found by tag.
        let lang = lang_of(self.study.lang.tag()).unwrap_or(ContentLang::Pt);
        let lesson = catalog
            .lesson_view(master, lang)
            .ok_or(StudyRefusal::Locked)?;
        let master_assessment = assessment.masters.iter().find(|m| &m.master == master);
        // An account's progress is read again: another tab may have
        // finished a chapter since this connection opened.
        self.reload_progress().await;
        let session = study::start(
            outline,
            &lesson,
            master_assessment,
            self.player(),
            lang,
            chapter,
            study::Rng::new(shuffle_seed()),
        )?;
        let started = session.started();
        self.study.current = Some(session);
        self.group.leave();
        self.study.counts.started += 1;
        Ok(started)
    }

    /// Finishes the chapter going on: records it and sends `ChapterDone`,
    /// then, to an account, its new progress. A guest's `ChapterDone`
    /// carries the chapter's signed receipt instead (ADR 031). On a
    /// database error the tab gets `ServerError`; the chapter stays going
    /// on, so `FinishChapter` may be sent again.
    async fn finish_chapter(&mut self) -> Next {
        let finished = match self.with_session(|session| session.finish()) {
            Ok(finished) => finished,
            Err(reason) => return self.refuse_study(reason).await,
        };
        // A session only starts with a catalog that has an outline.
        let Some(outline) = self
            .study
            .catalog
            .as_ref()
            .and_then(|catalog| catalog.rules_outline())
        else {
            return self.refuse_study(StudyRefusal::AssessmentUnavailable).await;
        };
        let before = match &self.progress {
            Some(view) => &view.progress,
            None => &self.study.guest_progress,
        };
        let recorded = study::record(outline, before, &finished);
        let mut done = recorded.done;
        // Whether this chapter was the account's first: its chat access
        // changes (M3 Task 13).
        let mut lesson_done = false;
        match &self.chat.writer {
            Some(writer) => {
                // Finishing the master schedules its first review in the
                // same write; a master already reviewed keeps its place on
                // the ladder.
                let settings = self.rooms.settings();
                let first_review = recorded.master_done.then(|| progress::FirstReview {
                    now: settings.clock.now_secs(),
                    day: settings.review_day,
                });
                let saved = progress::save_chapters(
                    &writer.pool,
                    writer.account,
                    &finished.master,
                    recorded.chapters,
                    first_review,
                )
                .await;
                if let Err(error) = saved {
                    // The session stays, so `FinishChapter` can be sent
                    // again. The error names the failure only.
                    // Book ch. 9 (recoverable errors): the database error
                    // stays in the log; the tab gets `ServerError`, so it
                    // never waits on a `ChapterDone` that will not come.
                    tracing::error!("saving a finished chapter failed: {error}");
                    return self.refuse_study(StudyRefusal::ServerError).await;
                }
                self.reload_progress().await;
                lesson_done = self.chat.lesson_done();
            }
            None => {
                // A guest's chapter is kept on this connection and in a
                // signed receipt the browser keeps (spec 8.1). Without a
                // key (no database, or it failed and was logged) the
                // chapter still counts here, with no receipt.
                self.study.guest_progress = recorded.progress;
                if let Some(key) = self.study.keys.get().await {
                    let kind = ReceiptKind::Chapter {
                        master: finished.master.clone(),
                        chapter: finished.chapter,
                        extra: finished.extra,
                    };
                    if let ServerMsg::ChapterDone { receipt, .. } = &mut done {
                        *receipt = Some(receipt::issue(key, kind, receipt::now_secs()));
                        self.study.counts.receipts_issued += 1;
                    }
                }
            }
        }
        self.study.current = None;
        self.study.counts.done += 1;
        if let Next::Close = self.send(&done).await {
            return Next::Close;
        }
        if let Next::Close = self.send_progress().await {
            return Next::Close;
        }
        if lesson_done {
            // The client must not stay locked until it reconnects.
            let access = self.chat.access();
            return self.tell_access(access).await;
        }
        Next::Continue
    }

    /// A guest's receipts (`GuestProgress`): the valid ones become this
    /// connection's progress, which goes back as `Progress`. Bad ones are
    /// ignored and counted, never refused (ADR 031). An account claims
    /// receipts with `POST /me/progress/claim` instead: here its receipts
    /// are ignored, and it gets its stored progress again.
    async fn guest_progress(&mut self, receipts: &[Receipt]) -> Next {
        if let Some(view) = &self.progress {
            let msg = ServerMsg::Progress {
                progress: view.clone(),
            };
            return self.send(&msg).await;
        }
        let outline = self
            .study
            .catalog
            .as_ref()
            .and_then(|catalog| catalog.rules_outline());
        // Without lessons or a key nothing can be checked: the receipts
        // stay in the browser for a later connection, and the answer is
        // the progress as it is.
        if let (Some(outline), Some(key)) = (outline, self.study.keys.get().await) {
            let (progress, merged) = receipt::merge(
                key,
                outline,
                &self.study.guest_progress,
                receipts,
                receipt::now_secs(),
            );
            merged.log("guest progress");
            self.study.guest_progress = progress;
        }
        let msg = ServerMsg::Progress {
            progress: ProgressView {
                progress: self.study.guest_progress.clone(),
                // Spaced review is for accounts only (the plan's open
                // question 3).
                reviews_due: Vec::new(),
                reviews_late: Default::default(),
            },
        };
        self.send(&msg).await
    }

    /// Reads an account's stored progress and its due reviews into
    /// `self.progress` (board row 356: the cached copy follows every
    /// save). On a database error the copy is kept until the next reload.
    /// Its progress is never ahead of the truth, since progress only grows,
    /// but its due reviews can be: one just finished may still be listed.
    /// Nothing to do for a guest.
    async fn reload_progress(&mut self) {
        let (Some(writer), Some(view)) = (&self.chat.writer, &mut self.progress) else {
            return;
        };
        let settings = self.rooms.settings();
        let (now, day) = (settings.clock.now_secs(), settings.review_day);
        match progress::load_view(&writer.pool, writer.account, now, day).await {
            Ok(fresh) => *view = fresh,
            Err(error) => tracing::error!("reading progress failed: {error}"),
        }
    }

    /// Handles one boss message (ADR 033), after the study rate limit,
    /// which boss messages share. Every answer is judged by the fight in
    /// `boss.rs`; only a victory touches the database here. Nothing is
    /// logged but counts.
    async fn on_boss(&mut self, request: BossRequest) -> Next {
        match self.study.limit.check(Instant::now()) {
            Verdict::Allow => {}
            Verdict::Drop => return self.refuse_boss(BossRefusal::SlowDown).await,
            Verdict::Close => {
                tracing::info!(
                    dropped = self.study.limit.dropped(),
                    "closing a client over the study rate limit"
                );
                self.close(close_code::POLICY, "rate limit").await;
                return Next::Close;
            }
        }
        if let BossRequest::Start(_) = request
            && self.in_duel()
        {
            return self.refuse_duel(DuelRefusal::InDuel).await;
        }
        // So does a boss fight.
        if matches!(request, BossRequest::Start(_)) {
            self.circle.leave();
        }
        match request {
            BossRequest::Start(boss) => match self.start_boss(&boss).await {
                Ok(msgs) => {
                    if let Next::Close = self.leave_queue().await {
                        return Next::Close;
                    }
                    for msg in &msgs {
                        if let Next::Close = self.send(msg).await {
                            return Next::Close;
                        }
                    }
                    Next::Continue
                }
                Err(reason) => {
                    let line = self.locked_line(&boss, &reason);
                    self.refuse_boss_saying(reason, line).await
                }
            },
            BossRequest::Answer(pick) => self.boss_answer(&pick).await,
            BossRequest::Coffee => {
                let coffee = match self.study.fight.as_mut() {
                    Some(fight) => fight.coffee(),
                    None => Err(BossRefusal::NoBattle),
                };
                match coffee {
                    Ok(msg) => self.send(&msg).await,
                    Err(reason) => self.refuse_boss(reason).await,
                }
            }
            BossRequest::Leave => {
                // Nothing is saved before a victory: the fight is dropped.
                self.study.fight = None;
                Next::Continue
            }
        }
    }

    /// Starts a fight against `boss`. Answers `BossStarted` and the first
    /// `BossTurn`, or the refusal.
    ///
    /// Whatever the answer, the chapter, review or fight going on (if any)
    /// ends first: a refused `StartBoss` also ends a running fight. This
    /// is intentional (ADR 033): `StartBoss` means "leave what I am doing
    /// for this boss", so the connection never keeps a half-finished
    /// fight the client has already left behind. A boss group has other
    /// players in it, so only a fight that starts leaves it (ADR 062).
    async fn start_boss(&mut self, boss: &BossId) -> Result<Vec<ServerMsg>, BossRefusal> {
        self.study.current = None;
        self.study.fight = None;
        // No content id is this long: refuse it before reading the
        // catalog or the database, so a huge id costs no work.
        if boss.as_str().len() > boss::MAX_BOSS_ID_LEN {
            return Err(BossRefusal::Locked {
                missing: Missing::UnknownBoss,
            });
        }
        let catalog = self
            .study
            .catalog
            .clone()
            .ok_or(BossRefusal::AssessmentUnavailable)?;
        let outline = catalog
            .rules_outline()
            .ok_or(BossRefusal::AssessmentUnavailable)?;
        let lang = lang_of(self.study.lang.tag()).unwrap_or(ContentLang::Pt);
        // Another tab may have finished a master or beaten a boss.
        self.reload_progress().await;
        let player = match &self.progress {
            Some(view) => study::Player::Account {
                progress: &view.progress,
                track: self.study.track,
            },
            None => study::Player::Guest(&self.study.guest_progress),
        };
        let mut fight = boss::start(
            outline,
            catalog.assessment(),
            boss,
            player,
            lang,
            study::Rng::new(shuffle_seed()),
        )?;
        let started = fight.started();
        // Book ch. 6 (Option): a fight that just started always has a
        // turn; `chain` adds it when it is `Some`.
        let msgs = std::iter::once(started).chain(fight.turn()).collect();
        self.study.fight = Some(fight);
        self.group.leave();
        self.study.counts.bosses_started += 1;
        Ok(msgs)
    }

    /// Judges an answer in the fight going on: sends the `BossResult`,
    /// then the next `BossTurn`, or the `BossOver` when the fight ended.
    async fn boss_answer(&mut self, pick: &BossPick) -> Next {
        let answered = match self.study.fight.as_mut() {
            Some(fight) => fight.answer(pick),
            None => Err(BossRefusal::NoBattle),
        };
        let answered = match answered {
            Ok(answered) => answered,
            Err(reason) => return self.refuse_boss(reason).await,
        };
        self.study.remember(answered.question);
        if let Next::Close = self.send(&answered.result).await {
            return Next::Close;
        }
        // Book ch. 6 (match): the fight goes on, or ends one of two ways.
        match answered.outcome {
            Outcome::Hit | Outcome::Hurt => {
                match self.study.fight.as_mut().and_then(boss::Fight::turn) {
                    Some(turn) => self.send(&turn).await,
                    None => Next::Continue,
                }
            }
            Outcome::Lost => match self.study.fight.take() {
                Some(fight) => {
                    self.study.counts.bosses_lost += 1;
                    self.send(&fight.over(false)).await
                }
                None => Next::Continue,
            },
            Outcome::Won => match self.study.fight.take() {
                Some(fight) => self.boss_won(&fight).await,
                None => Next::Continue,
            },
        }
    }

    /// Records a victory in a solo fight and sends `BossOver`, then what
    /// the victory changed.
    async fn boss_won(&mut self, fight: &boss::Fight) -> Next {
        let victory = match self.record_victory(fight.boss()).await {
            Ok(victory) => victory,
            Err(reason) => return self.refuse_boss(reason).await,
        };
        self.study.counts.bosses_won += 1;
        let mut over = fight.over(true);
        if let ServerMsg::BossOver { receipt, .. } = &mut over {
            *receipt = victory.receipt;
        }
        if let Next::Close = self.send(&over).await {
            return Next::Close;
        }
        self.tell_victory(&victory.before).await
    }

    /// Records a victory over `boss`, alone or in a group: an account's is
    /// stored in `boss_victories` (once: a boss beaten again changes
    /// nothing); a guest's is kept on this connection and in a signed
    /// receipt (ADR 031). [`Session::tell_victory`] says what it changed.
    async fn record_victory(&mut self, boss: &BossId) -> Result<Victory, BossRefusal> {
        let mut receipt = None;
        // The progress before the victory, to tell which islands it opened.
        let before = match &self.progress {
            Some(view) => view.progress.clone(),
            None => self.study.guest_progress.clone(),
        };
        match &self.chat.writer {
            Some(writer) => {
                let saved = progress::save_victory(&writer.pool, writer.account, boss).await;
                if let Err(error) = saved {
                    // The error names the failure only.
                    tracing::error!("saving a boss victory failed: {error}");
                    return Err(BossRefusal::ServerError);
                }
                self.reload_progress().await;
            }
            None => {
                self.study.guest_progress.bosses.insert(boss.clone());
                if let Some(key) = self.study.keys.get().await {
                    let kind = ReceiptKind::Boss { boss: boss.clone() };
                    receipt = Some(receipt::issue(key, kind, receipt::now_secs()));
                    self.study.counts.receipts_issued += 1;
                }
            }
        }
        Ok(Victory { before, receipt })
    }

    /// Sends what a victory changed since the progress `before` it: an
    /// account's new progress, then one `IslandOpened` per island opened
    /// (M4). Beating an island's last boss opens the next island.
    async fn tell_victory(&mut self, before: &Progress) -> Next {
        if let Next::Close = self.send_progress().await {
            return Next::Close;
        }
        let after = match &self.progress {
            Some(view) => &view.progress,
            None => &self.study.guest_progress,
        };
        // A fight only starts with a catalog that has an outline.
        let opened = match self
            .study
            .catalog
            .as_ref()
            .and_then(|catalog| catalog.rules_outline())
        {
            Some(outline) => newly_opened(outline, before, after),
            None => BTreeSet::new(),
        };
        self.send_opened(opened).await
    }

    /// Handles news for the account sent by [`Rooms::notify`].
    async fn on_notice(&mut self, notice: Notice) -> Next {
        // Book ch. 6 (match): one arm per kind of news; a new kind will
        // not compile until it is handled here.
        match notice {
            Notice::Claimed { opened } => {
                // The claim saved before telling: the stored progress has
                // it, and the client gets it without a reload.
                self.reload_progress().await;
                if let Next::Close = self.send_progress().await {
                    return Next::Close;
                }
                self.send_opened(opened).await
            }
            Notice::Invited {
                invite,
                handle,
                kind,
            } => {
                let seconds = u16::try_from(invites::INVITE_LIFE.as_secs()).unwrap_or(u16::MAX);
                self.send(&ServerMsg::Invited {
                    invite,
                    handle,
                    kind,
                    seconds,
                })
                .await
            }
            Notice::Challenged { invite, from } => {
                let seconds = u16::try_from(invites::INVITE_LIFE.as_secs()).unwrap_or(u16::MAX);
                self.send(&ServerMsg::Challenged {
                    invite,
                    from,
                    seconds,
                })
                .await
            }
            Notice::Sanctions => {
                if let Next::Close = self.reload_sanctions().await {
                    return Next::Close;
                }
                let access = self.chat.access();
                self.tell_access(access).await
            }
            Notice::Duel => self.join_duel(true).await,
            Notice::Renamed => self.end(Ended::Renamed).await,
            Notice::Look => {
                self.reload_look().await;
                Next::Continue
            }
            Notice::DirectHidden(msg) => {
                self.send(&ServerMsg::MessageHidden {
                    place: MessagePlace::Direct,
                    msg,
                })
                .await
            }
        }
    }

    /// Reads the account's stored look and hands it to the room and to the
    /// boss group and the lesson circle. Door and sail are awaited by this
    /// same loop, so the command reaches the room the player is in, and later
    /// rooms get the look from there. The next group or circle gets it from
    /// the membership.
    async fn reload_look(&mut self) {
        let Some(writer) = &self.chat.writer else {
            return;
        };
        match look::stored(&writer.pool, writer.account).await {
            Ok(Some(look)) => {
                self.member.look = look;
                let id = self.member.id;
                self.member.send(Command::SetLook { id, look });
                self.group.set_look(look);
                self.circle.set_look(look);
            }
            // A deleted account: its connections are being closed.
            Ok(None) => {}
            // The room keeps the old look until the next connection.
            Err(error) => tracing::error!("reading a changed look failed: {error}"),
        }
    }

    /// Sends one `IslandOpened` per island in `opened`, in order.
    async fn send_opened(&mut self, opened: BTreeSet<IslandRef>) -> Next {
        for island in opened {
            if let Next::Close = self.send(&ServerMsg::IslandOpened { island }).await {
                return Next::Close;
            }
        }
        Next::Continue
    }

    async fn refuse_boss(&mut self, reason: BossRefusal) -> Next {
        self.refuse_boss_saying(reason, None).await
    }

    /// Refuses a boss message with the boss's `line`, if any (M4).
    async fn refuse_boss_saying(&mut self, reason: BossRefusal, line: Option<String>) -> Next {
        self.study.counts.boss_refused += 1;
        self.send(&ServerMsg::BossRefused { reason, line }).await
    }

    /// The `locked` line of `boss`, in the player's language, for a
    /// `Locked` refusal of a boss that exists (M4); `None` for any other
    /// refusal, an unknown boss or content without the quiz.
    fn locked_line(&self, boss: &BossId, reason: &BossRefusal) -> Option<String> {
        // Book ch. 6 (match guards): only `Locked`, and only when the boss
        // was found, gets a line.
        match reason {
            BossRefusal::Locked { missing } if *missing != Missing::UnknownBoss => {
                let catalog = self.study.catalog.as_ref()?;
                let lang = lang_of(self.study.lang.tag()).unwrap_or(ContentLang::Pt);
                boss::locked_line(catalog.assessment(), boss, lang)
            }
            _ => None,
        }
    }

    /// Handles one group message (ADR 062), after the study rate limit. The
    /// group itself answers what it can judge; this connection judges where
    /// its player is and what they finished.
    async fn on_group(&mut self, request: GroupRequest) -> Next {
        match self.study.limit.check(Instant::now()) {
            Verdict::Allow => {}
            Verdict::Drop => return self.refuse_group(GroupRefusal::SlowDown, None).await,
            Verdict::Close => {
                tracing::info!(
                    dropped = self.study.limit.dropped(),
                    "closing a client over the study rate limit"
                );
                self.close(close_code::POLICY, "rate limit").await;
                return Next::Close;
            }
        }
        let enters = matches!(request, GroupRequest::Open(_) | GroupRequest::Join(_));
        if enters && self.in_duel() {
            return self.refuse_duel(DuelRefusal::InDuel).await;
        }
        let in_group = self.group.in_group();
        let done = match request {
            GroupRequest::Open(boss) => self.open_group(boss).await,
            GroupRequest::Join(group) => self.join_group(group).await,
            GroupRequest::Remove(player) => self.group.remove(player).map_err(no_line),
            GroupRequest::Start => self.group.start().map_err(no_line),
            GroupRequest::Act(act) => self.group.act(act).map_err(no_line),
            GroupRequest::Leave if in_group => {
                self.group.leave();
                Ok(())
            }
            GroupRequest::Leave => Err(no_line(GroupRefusal::NoGroup)),
        };
        match done {
            // A group takes the place in the duel queue; a refusal does not.
            Ok(()) if enters => self.leave_queue().await,
            Ok(()) => Next::Continue,
            Err((reason, line)) => self.refuse_group(reason, line).await,
        }
    }

    /// Opens a group against `boss`, led by this player. The group's
    /// `GroupState` answers. A refusal changes nothing, not even a chapter
    /// going on.
    async fn open_group(&mut self, boss: BossId) -> Result<(), GroupNo> {
        self.may_fight_here(&boss).await?;
        let player = self.newcomer();
        let settings = self.rooms.settings();
        let setup = FightSetup {
            catalog: self.study.catalog.clone(),
            lang: lang_of(self.member.room().lang.tag()).unwrap_or(ContentLang::Pt),
            turn: settings.group_turn,
            result: settings.group_result,
        };
        self.group
            .open(boss, self.member.inbox(), player, setup)
            .map_err(no_line)?;
        self.end_study_for_group();
        Ok(())
    }

    /// Joins the group `id` of this arena, as [`Session::open_group`] opens
    /// one. The boss's rules are checked with this player's own progress.
    async fn join_group(&mut self, id: GroupId) -> Result<(), GroupNo> {
        if self.arena_island().is_none() {
            return Err(no_line(GroupRefusal::NotInArena));
        }
        let boss = self
            .group
            .boss_of(id, self.member.inbox())
            .ok_or(no_line(GroupRefusal::NotAvailable))?;
        self.may_fight_here(&boss).await?;
        let player = self.newcomer();
        self.group
            .join(id, self.member.inbox(), player)
            .await
            .map_err(no_line)?;
        self.end_study_for_group();
        Ok(())
    }

    /// Whether this player stands in the arena of `boss`'s island and may
    /// fight it, by the rules of `StartBoss` and the progress stored now.
    /// The refusal of a locked boss comes with its line, as there.
    async fn may_fight_here(&mut self, boss: &BossId) -> Result<(), GroupNo> {
        let Some(here) = self.arena_island().cloned() else {
            return Err(no_line(GroupRefusal::NotInArena));
        };
        let unknown = GroupRefusal::Locked {
            missing: Missing::UnknownBoss,
        };
        // As in `start_boss`: a huge id costs no work.
        if boss.as_str().len() > boss::MAX_BOSS_ID_LEN {
            return Err(no_line(unknown));
        }
        let no_quiz = no_line(GroupRefusal::AssessmentUnavailable);
        let Some(catalog) = self.study.catalog.clone() else {
            return Err(no_quiz);
        };
        let Some(outline) = catalog.rules_outline() else {
            return Err(no_quiz);
        };
        match boss::find_island(outline, boss) {
            None => return Err(no_line(unknown)),
            Some(island) if *island != here => return Err(no_line(GroupRefusal::NotInArena)),
            Some(_) => {}
        }
        // Another tab may have finished a master or beaten a boss.
        self.reload_progress().await;
        boss::may_fight(outline, catalog.assessment(), boss, self.player()).map_err(|reason| {
            let line = self.locked_line(boss, &reason);
            (group_refusal(reason), line)
        })
    }

    /// The island whose arena this player is in, if it is an arena.
    fn arena_island(&self) -> Option<&IslandRef> {
        match self.member.room() {
            RoomName {
                key: RoomKind::Arena,
                place: Some(island),
                ..
            } => Some(island),
            _ => None,
        }
    }

    /// This player, as a group knows its members.
    fn newcomer(&self) -> Newcomer {
        let (progress, track) = match self.player() {
            study::Player::Account { progress, track } => (progress.clone(), track),
            study::Player::Guest(progress) => (progress.clone(), None),
        };
        Newcomer {
            id: self.member.id,
            name: self.member.name.clone(),
            look: self.member.look,
            who: self.member.who,
            hides: self.hides.all(),
            progress,
            track,
        }
    }

    /// Passes on what the boss group tells this player. The questions they
    /// answered are remembered, for a report about one.
    async fn on_group_event(&mut self, event: group::Event) -> Next {
        match event {
            group::Event::Say(msg) => self.send(&msg).await,
            group::Event::Judged { result, question } => {
                self.study.remember(Some(question));
                self.send(&result).await
            }
            group::Event::Over(over) => self.group_over(over).await,
        }
    }

    /// The end of a group's fight. A victory that counts for this player is
    /// saved first, as a solo one is, by their own connection: neither the
    /// group nor the other players wait for it. A connection that closes, or
    /// leaves the group, before it gets here saves nothing.
    async fn group_over(&mut self, over: FightOver) -> Next {
        // Only a victory counts.
        let victory = if over.counted {
            match self.record_victory(&over.boss).await {
                Ok(victory) => Some(victory),
                Err(reason) => return self.refuse_group(group_refusal(reason), None).await,
            }
        } else {
            None
        };
        // Book ch. 6 (Option): without a victory there is neither a receipt
        // nor progress to tell.
        let (receipt, before) = match victory {
            Some(Victory { receipt, before }) => (receipt, Some(before)),
            None => (None, None),
        };
        let told = ServerMsg::GroupOver {
            won: over.won,
            counted: over.counted,
            state: over.state,
            receipt,
        };
        if let Next::Close = self.send(&told).await {
            return Next::Close;
        }
        match before {
            Some(before) => self.tell_victory(&before).await,
            None => Next::Continue,
        }
    }

    /// Opening or joining a group ends a chapter, a review and a solo fight,
    /// of which nothing was saved yet, and leaves the lesson circle, as a
    /// solo fight does. A circle joined later does not leave the group: it
    /// only follows a lesson, and it is the lesson that leaves.
    fn end_study_for_group(&mut self) {
        self.study.current = None;
        self.study.fight = None;
        self.circle.leave();
    }

    async fn refuse_group(&mut self, reason: GroupRefusal, line: Option<String>) -> Next {
        self.send(&ServerMsg::GroupRefused { reason, line }).await
    }

    async fn refuse_study(&mut self, reason: StudyRefusal) -> Next {
        self.study.counts.refused(reason);
        self.send(&ServerMsg::StudyRefused { reason }).await
    }

    /// Sends a message from the room; after each `Welcome` (joining, or
    /// going through a door) the chat access follows it, then an
    /// account's progress.
    async fn forward(&mut self, msg: &ServerMsg) -> Next {
        // Not passed on as it is: it is this connection's to decide.
        if let ServerMsg::HelpWanted {
            id,
            chapter: Some(_),
            ..
        } = msg
        {
            return self.on_help_wanted(*id).await;
        }
        if let Some(friends) = &mut self.friends {
            friends.saw(msg);
        }
        if let Some(direct) = &mut self.direct {
            direct.saw(msg);
        }
        if let Next::Close = self.send(msg).await {
            return Next::Close;
        }
        // The room's `Hidden` follows its `Welcome`, so by now the hides the
        // counts leave out are the ones the client knows of.
        if let ServerMsg::Hidden { .. } = msg
            && std::mem::take(&mut self.island_counts.arrived)
            && let Next::Close = self.tell_counts().await
        {
            return Next::Close;
        }
        if let ServerMsg::Welcome { room, .. } = msg {
            self.island_counts.entered(room);
            let access = self.chat.access();
            if let Next::Close = self.tell_access(access).await {
                return Next::Close;
            }
            if let Some(progress) = &self.progress {
                // The clone is the frame's copy; the session keeps its own
                // for the next `Welcome`.
                let msg = ServerMsg::Progress {
                    progress: progress.clone(),
                };
                if let Next::Close = self.send(&msg).await {
                    return Next::Close;
                }
            }
            // A reload, a lost network or another device finds its duel
            // here (ADR 057).
            if let Next::Close = self.join_duel(false).await {
                return Next::Close;
            }
        }
        Next::Continue
    }

    /// Tells the client whether it may write.
    async fn tell_access(&mut self, access: ChatAccess) -> Next {
        self.chat.told = Some(access);
        self.send(&ServerMsg::ChatAccess { access }).await
    }

    /// [`Self::tell_access`], only when it is not what the client was told
    /// last.
    async fn tell_new_access(&mut self) -> Next {
        let access = self.chat.access();
        if self.chat.told == Some(access) {
            return Next::Continue;
        }
        self.tell_access(access).await
    }

    /// Sends `Error { code }` and keeps the connection open if that worked.
    async fn reply_error(&mut self, code: ErrorCode) -> Next {
        self.send(&ServerMsg::Error { code }).await
    }

    /// Encodes and sends one server message.
    async fn send(&mut self, msg: &ServerMsg) -> Next {
        let timeout = self.rooms.settings().write_timeout;
        match send_text(&mut self.socket, encode(msg), timeout).await {
            Ok(()) => Next::Continue,
            Err(()) => Next::Close,
        }
    }

    /// Sends the Close frame. The handshake is finished once the session
    /// ends (see `handle`).
    async fn close(&mut self, code: u16, reason: &'static str) {
        let timeout = self.rooms.settings().write_timeout;
        close_socket(&mut self.socket, code, reason, timeout).await;
        self.closing = true;
    }
}

/// Finishes a close the server started: reads, and drops, whatever the
/// client still sends until its own Close comes back and the stream ends,
/// for at most [`CLOSE_HANDSHAKE`].
///
/// Dropping a socket with client frames still unread makes the operating
/// system reset the connection instead of closing it, and a reset can
/// throw away our Close frame before the browser reads it. The browser
/// then reports 1006 instead of our code, and a replaced tab would
/// reconnect and knock the new one out (board row 430).
async fn finish_close(socket: &mut WebSocket) {
    // Book ch. 17 (futures): `timeout` wraps the whole read loop, so a
    // client that never answers cannot keep this task alive.
    let _ = tokio::time::timeout(CLOSE_HANDSHAKE, async {
        // `recv` gives `None` once the client's Close has been read and
        // the handshake is over, and `Err` on a broken connection.
        while let Some(Ok(_)) = socket.recv().await {}
    })
    .await;
}

/// Ends a connection whose account could not be got ready, after it took
/// the seat (board row 431). The seat is freed first, so the account is
/// never held by a connection that will not play; then the client gets
/// `ServerError` and a 1011 close, and reconnects by itself.
async fn refuse_join(mut socket: WebSocket, seat: Seat, timeout: Duration) {
    // Book ch. 15 (Drop): `drop` runs `Seat`'s `Drop` now rather than at
    // the end of the function, before any wait on the client below. It
    // frees the seat only if no newer connection took it meanwhile.
    drop(seat);
    let error = ServerMsg::Error {
        code: ErrorCode::ServerError,
    };
    if send_text(&mut socket, encode(&error), timeout)
        .await
        .is_ok()
    {
        close_socket(&mut socket, close_code::ERROR, "try again", timeout).await;
        finish_close(&mut socket).await;
    }
}

/// Ends a connection whose account was banned between the lookup and the
/// seat: no welcome and no progress, and it never entered a room. The seat
/// is freed first, as in [`refuse_join`].
async fn refuse_banned(mut socket: WebSocket, seat: Seat, timeout: Duration) {
    drop(seat);
    tracing::info!("refusing a connection of a banned account");
    close_socket(
        &mut socket,
        CLOSE_NO_RECONNECT,
        CLOSE_REASON_BANNED,
        timeout,
    )
    .await;
    finish_close(&mut socket).await;
}

/// Sends a Close frame with `code`, giving up after `timeout`.
async fn close_socket(
    socket: &mut WebSocket,
    code: u16,
    reason: &'static str,
    timeout: std::time::Duration,
) {
    let frame = CloseFrame {
        code,
        reason: reason.into(),
    };
    let _ = tokio::time::timeout(timeout, socket.send(Message::Close(Some(frame)))).await;
}

/// Sends one text frame, giving up after `timeout`: a client that can't take
/// a frame for that long is gone or stuck.
async fn send_text(
    socket: &mut WebSocket,
    text: String,
    timeout: std::time::Duration,
) -> Result<(), ()> {
    match tokio::time::timeout(timeout, socket.send(Message::text(text))).await {
        Ok(Ok(())) => Ok(()),
        Ok(Err(_)) | Err(_) => Err(()),
    }
}

#[cfg(test)]
mod tests {
    use axum::Router;
    use axum::routing::get;
    use futures_util::StreamExt;
    use lambdaria_shared::progress::ChapterProgress;
    use lambdaria_shared::protocol::TilePos;
    use tokio::net::TcpListener;
    use tokio_tungstenite::tungstenite;

    use super::*;
    use crate::Settings;
    use crate::rooms::CHECKS_AT_ONCE;

    /// A real WebSocket pair: the server side, as `handle` gets it, and
    /// the client side that talks to it.
    async fn socket_pair() -> (
        WebSocket,
        tokio_tungstenite::WebSocketStream<
            tokio_tungstenite::MaybeTlsStream<tokio::net::TcpStream>,
        >,
    ) {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        // Book ch. 16 (channels): the upgrade runs in the server's task;
        // the channel hands its socket back to the test.
        let (tx, mut rx) = mpsc::channel::<WebSocket>(1);
        let app = Router::new().route(
            "/",
            get(move |ws: WebSocketUpgrade| async move {
                ws.on_upgrade(move |socket| async move {
                    let _ = tx.send(socket).await;
                })
            }),
        );
        tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
        let (client, _) = tokio_tungstenite::connect_async(format!("ws://{addr}/"))
            .await
            .unwrap();
        (rx.recv().await.unwrap(), client)
    }

    /// A session for `member`, as `handle` builds one, with no database.
    fn session(socket: WebSocket, rooms: Arc<Rooms>, member: Membership) -> Session {
        let settings = rooms.settings().clone();
        let now = Instant::now();
        Session {
            socket,
            member,
            check: Check::new(None, settings.sanctions_check),
            limit: RateLimit::new(
                settings.moves_per_second,
                settings.over_limit_close_after,
                now,
            ),
            gesture_limit: RateLimit::new(
                settings.gestures_per_second,
                settings.over_limit_close_after,
                now,
            ),
            chat: Chat {
                writer: None,
                buckets: Arc::new(ChatBuckets::new(5, Duration::from_secs(10))),
                flood: Flood::new(settings.over_limit_close_after),
                counts: ChatCounts::default(),
                told: None,
            },
            lines: Lines::new(settings.chat_messages),
            hides: Hides {
                watchers: Arc::default(),
                changes: None,
                stored: HashSet::new(),
                local: HashSet::new(),
            },
            friends: None,
            direct: None,
            progress: None,
            notices: None,
            duel: None,
            queue: None,
            circle: CircleLink::new(rooms.circles(), &settings),
            help: HelpLines::default(),
            marked: None,
            island_counts: IslandCounts::default(),
            group: GroupLink::new(rooms.groups()),
            study: Study {
                catalog: None,
                lang: Lang::Pt,
                track: None,
                current: None,
                fight: None,
                judged: Judged::default(),
                guest_progress: Progress::default(),
                keys: Arc::new(KeyStore::new(None)),
                limit: RateLimit::with_burst(
                    settings.study_per_second,
                    settings.study_burst,
                    settings.over_limit_close_after,
                    now,
                ),
                counts: StudyCounts::default(),
            },
            world: WorldCounts::default(),
            rooms,
            closing: false,
        }
    }

    /// Board row 429: a frame the old tab sends after it was replaced is
    /// never played, even when it is read before the seat's news. The
    /// test calls the frame handler directly with the seat already taken,
    /// which is the case `select!` reaches only by chance, so the result
    /// never depends on timing.
    #[tokio::test]
    async fn a_frame_read_after_a_takeover_is_not_played() {
        let rooms = Arc::new(Rooms::new(Settings::default()));
        let (socket, mut client) = socket_pair().await;
        let seat = rooms.take_seat(7);
        let account = seat.account;
        let old = rooms.join_as(
            Lang::Pt,
            "Ana".to_string(),
            crate::guest::look(),
            Some(seat),
            HashSet::new(),
        );
        let old_id = old.id;
        // Someone else in the plaza, who would see the old tab's walk.
        let mut watcher = rooms.join(Lang::Pt);
        let mut old = session(socket, Arc::clone(&rooms), old);

        // The new tab takes the seat; the old one has not heard yet.
        let _new_seat = rooms.take_seat(account);
        let late = ClientMsg::MoveTo {
            to: TilePos { x: 21, y: 14 },
        };
        let next = old.on_client_frame(Message::text(encode(&late))).await;

        assert!(matches!(next, Next::Close), "the old tab is closed");
        // The room handles commands in order: once it has answered this
        // question, it has seen anything the old tab sent before.
        watcher.identify(old_id).await;
        while let Ok(msg) = watcher.outbox.try_recv() {
            assert!(
                !matches!(&msg, ServerMsg::Walk { id, .. } if *id == old_id),
                "the late move was played: {msg:?}"
            );
        }
        // The old tab gets the takeover close.
        let close = loop {
            match client.next().await {
                Some(Ok(tungstenite::Message::Close(Some(frame)))) => break frame,
                Some(Ok(_)) => {}
                other => panic!("expected the close frame, got {other:?}"),
            }
        };
        assert_eq!(u16::from(close.code), CLOSE_NO_RECONNECT);
        assert_eq!(close.reason.as_str(), CLOSE_REASON_REPLACED);
    }

    /// The duel may be told to this connection while it holds a place taken
    /// after the duel's registration cleared the queue (a `JoinDuelQueue`
    /// that was reading the database then). The duel here is registered
    /// without touching the queue, so only `join_duel` can give the place up.
    #[tokio::test]
    async fn joining_a_duel_gives_up_the_queue_place() {
        let rooms = Arc::new(Rooms::new(Settings::default()));
        let (socket, _client) = socket_pair().await;
        let seat = rooms.take_seat(7);
        let member = rooms.join_as(
            Lang::Pt,
            "Ana".to_string(),
            crate::guest::look(),
            Some(seat),
            HashSet::new(),
        );
        let mut session = session(socket, Arc::clone(&rooms), member);
        session.queue = Some(rooms.duels().queue().join(Joiner {
            account: 7,
            rating: rating::START,
            progress: Progress::default(),
            track: None,
            hidden: HashSet::new(),
        }));
        let (_entry, _inbox) = rooms.duels().open([7, 8]).unwrap();

        session.join_duel(false).await;

        assert!(session.duel.is_some());
        assert!(session.queue.is_none());
        assert_eq!(rooms.duels().queue().len(), 0);
    }

    /// A pool whose every query fails at once: nothing listens on port 1.
    fn broken_pool() -> PgPool {
        sqlx::postgres::PgPoolOptions::new()
            .acquire_timeout(Duration::from_millis(500))
            .connect_lazy("postgres://lambdaria@127.0.0.1:1/lambdaria")
            .unwrap()
    }

    #[tokio::test]
    async fn a_rating_that_cannot_be_read_counts_as_the_first_one() {
        let rooms = Arc::new(Rooms::new(Settings::default()));
        let (socket, _client) = socket_pair().await;
        let member = rooms.join(Lang::Pt);
        let mut session = session(socket, Arc::clone(&rooms), member);
        session.chat.writer = Some(Writer {
            account: 7,
            pool: broken_pool(),
            mute: None,
            wait: None,
            needs_lesson: false,
        });

        assert_eq!(session.stored_rating(7).await, rating::START);
    }

    /// The next message, leaving out the friend lists: they come at a time
    /// of their own (ADR 055), and no test here is about them.
    async fn next_msg(
        client: &mut tokio_tungstenite::WebSocketStream<
            tokio_tungstenite::MaybeTlsStream<tokio::net::TcpStream>,
        >,
    ) -> ServerMsg {
        loop {
            match next_frame(client).await {
                ServerMsg::Friends(_) | ServerMsg::FriendsHere { .. } => {}
                msg => return msg,
            }
        }
    }

    /// The next text frame from the server, as a message.
    async fn next_frame(
        client: &mut tokio_tungstenite::WebSocketStream<
            tokio_tungstenite::MaybeTlsStream<tokio::net::TcpStream>,
        >,
    ) -> ServerMsg {
        match client.next().await {
            Some(Ok(tungstenite::Message::Text(text))) => decode(&text).unwrap(),
            other => panic!("expected a text frame, got {other:?}"),
        }
    }

    /// Board row 431: when the reads after taking the seat fail, the seat
    /// is freed before the client is told, the client gets `ServerError`
    /// and a 1011 close (it reconnects), and the next login of the account
    /// takes the seat as usual.
    #[tokio::test]
    async fn a_failed_join_frees_the_seat() {
        const ANA: i64 = 7;
        let rooms = Arc::new(Rooms::new(Settings::default()));
        // An older tab of the account, which the failed join replaces.
        let mut older = rooms.take_seat(ANA);
        let (socket, mut client) = socket_pair().await;
        let player = Player::Account {
            name: "Ana".to_string(),
            look: crate::guest::look(),
            lang: Lang::Pt,
            track: None,
            requests: Arc::default(),
            writer: Writer {
                account: ANA,
                pool: broken_pool(),
                mute: None,
                wait: None,
                needs_lesson: false,
            },
        };
        let task = tokio::spawn(handle(
            socket,
            Arc::clone(&rooms),
            Arc::new(ChatBuckets::new(5, Duration::from_secs(10))),
            Arc::default(),
            None,
            Arc::new(KeyStore::new(None)),
            player,
        ));

        assert!(matches!(
            next_msg(&mut client).await,
            ServerMsg::Hello { .. }
        ));
        assert_eq!(
            next_msg(&mut client).await,
            ServerMsg::Error {
                code: ErrorCode::ServerError
            }
        );
        // Freed before the error was sent, not after the close.
        assert!(
            !rooms.holds_seat(ANA),
            "the failed join still holds the seat"
        );
        assert_eq!(older.ended_now(), Some(Ended::Replaced));
        match client.next().await {
            Some(Ok(tungstenite::Message::Close(Some(frame)))) => {
                assert_eq!(u16::from(frame.code), close_code::ERROR);
            }
            other => panic!("expected the close frame, got {other:?}"),
        }
        // The client's Close reply ends the handshake, and the task.
        let _ = client.next().await;
        tokio::time::timeout(Duration::from_secs(2), task)
            .await
            .expect("the connection ends")
            .unwrap();

        // The next login takes the seat, and nobody tells it to end.
        let mut next = rooms.take_seat(ANA);
        assert!(rooms.holds_seat(ANA));
        assert_eq!(next.ended_now(), None);
    }

    /// A sanction that changes after the account was looked up, but before
    /// the connection takes the seat, sends a notice nobody hears. So
    /// `handle` reads the sanctions itself, once it holds the seat, and
    /// what was true at the lookup does not matter.
    #[sqlx::test]
    async fn sanctions_are_read_after_taking_the_seat(pool: PgPool) {
        let (ana,): (i64,) = sqlx::query_as("INSERT INTO accounts DEFAULT VALUES RETURNING id")
            .fetch_one(&pool)
            .await
            .unwrap();
        sqlx::query(
            "INSERT INTO sanctions (account_id, kind, rule, message, starts_at, ends_at)
             VALUES ($1, 'chat_mute', 'spam', 'Please stop.', now(), now() + interval '1 hour')",
        )
        .bind(ana)
        .execute(&pool)
        .await
        .unwrap();
        let standing = sanctions::standing(&pool, ana).await.unwrap();
        let Standing::Allowed { mute: Some(hold) } = standing else {
            panic!("expected a mute, got {standing:?}");
        };
        let until = hold.until;

        // Given in between: the lookup saw no mute, and the player is muted.
        let told = access_at_join(&pool, ana, None).await;
        assert_eq!(told, ChatAccess::Muted { until });

        // Lifted in between: the lookup saw the mute, and the chat is open.
        sqlx::query("UPDATE sanctions SET lifted_at = now() WHERE account_id = $1")
            .bind(ana)
            .execute(&pool)
            .await
            .unwrap();
        let told = access_at_join(&pool, ana, Some(Wait::from(hold))).await;
        assert_eq!(told, ChatAccess::Open);
    }

    /// A name reset after the account was looked up, but before the
    /// connection takes the seat, sends a notice nobody hears: `handle` reads
    /// the name itself, so nobody in the room sees the old one.
    #[sqlx::test]
    async fn the_name_is_read_after_taking_the_seat(pool: PgPool) {
        let account = new_account(&pool).await;
        sqlx::query("UPDATE accounts SET display_name = 'Panda 42' WHERE id = $1")
            .bind(account)
            .execute(&pool)
            .await
            .unwrap();
        let rooms = Arc::new(Rooms::new(Settings::default()));
        let buckets = Arc::new(ChatBuckets::new(5, Duration::from_secs(10)));
        // The lookup of this helper saw "Ana".
        let (mut client, task) = start_account(&pool, &rooms, &buckets, account, None).await;
        let name = loop {
            if let ServerMsg::Welcome { you, players, .. } = next_msg(&mut client).await {
                let me = players.into_iter().find(|player| player.id == you);
                break me.expect("the player is in the room").name;
            }
        };
        assert_eq!(name, "Panda 42");
        // Gone before the test ends, so its database can be dropped.
        drop(client);
        task.await.unwrap();
    }

    /// A look changed after `upgrade` read it, but before the connection
    /// took the seat, sends a notice nobody hears. So `handle` reads the
    /// look itself once it holds the seat.
    #[sqlx::test]
    async fn the_look_is_read_after_taking_the_seat(pool: PgPool) {
        let stored = Look {
            hair: 3,
            hair_color: 5,
            skin: 7,
            shirt: 7,
            cap: true,
            glasses: true,
            beard: true,
        };
        let (ana,): (i64,) =
            sqlx::query_as("INSERT INTO accounts (look) VALUES ($1::jsonb) RETURNING id")
                .bind(serde_json::to_string(&stored).unwrap())
                .fetch_one(&pool)
                .await
                .unwrap();
        let (socket, mut client) = socket_pair().await;
        let player = Player::Account {
            name: "Ana".to_string(),
            look: Look {
                hair: 0,
                cap: false,
                ..stored
            },
            lang: Lang::Pt,
            track: None,
            requests: Arc::default(),
            writer: Writer {
                account: ana,
                pool: pool.clone(),
                mute: None,
                wait: None,
                needs_lesson: false,
            },
        };
        let task = tokio::spawn(handle(
            socket,
            Arc::new(Rooms::new(Settings::default())),
            Arc::new(ChatBuckets::new(5, Duration::from_secs(10))),
            Arc::default(),
            None,
            Arc::new(KeyStore::new(None)),
            player,
        ));
        let players = loop {
            if let ServerMsg::Welcome { players, .. } = next_msg(&mut client).await {
                break players;
            }
        };
        assert_eq!(players[0].look, stored);
        // Gone before the test ends, so its database can be dropped.
        drop(client);
        task.await.unwrap();
    }

    /// The chat access a new connection of `account` is told, when `seen`
    /// is the mute known before `handle` starts.
    async fn access_at_join(pool: &PgPool, account: i64, seen: Option<Wait>) -> ChatAccess {
        let (socket, mut client) = socket_pair().await;
        let player = Player::Account {
            name: "Ana".to_string(),
            look: crate::guest::look(),
            lang: Lang::Pt,
            track: None,
            requests: Arc::default(),
            writer: Writer {
                account,
                pool: pool.clone(),
                mute: seen,
                wait: None,
                needs_lesson: false,
            },
        };
        let task = tokio::spawn(handle(
            socket,
            Arc::new(Rooms::new(Settings::default())),
            Arc::new(ChatBuckets::new(5, Duration::from_secs(10))),
            Arc::default(),
            None,
            Arc::new(KeyStore::new(None)),
            player,
        ));
        let access = loop {
            if let ServerMsg::ChatAccess { access } = next_msg(&mut client).await {
                break access;
            }
        };
        // Gone before the test ends, so its database can be dropped.
        drop(client);
        task.await.unwrap();
        access
    }

    const SECOND: Duration = Duration::from_secs(1);

    /// The chat side of an account's connection. The mute and the wait end
    /// these many seconds after `now`, and the client is told the same
    /// number as their time.
    fn chat_of(now: tokio::time::Instant, mute: Option<u32>, wait: Option<u32>) -> Chat {
        let ends_in = |secs: u32| Wait {
            opens_at: u64::from(secs),
            until: now + SECOND * secs,
        };
        Chat {
            writer: Some(Writer {
                account: 7,
                pool: broken_pool(),
                mute: mute.map(ends_in),
                wait: wait.map(ends_in),
                needs_lesson: true,
            }),
            buckets: Arc::new(ChatBuckets::new(5, Duration::from_secs(10))),
            flood: Flood::new(Duration::from_secs(5)),
            counts: ChatCounts::default(),
            told: None,
        }
    }

    /// Lets the timer run out again and again, and returns what the client
    /// is told each time: `(seconds since now, access)`.
    fn timeline(chat: &mut Chat, now: tokio::time::Instant) -> Vec<(u64, ChatAccess)> {
        let mut told = Vec::new();
        while let Some(until) = chat.wait_until() {
            chat.learn(None, until);
            told.push(((until - now).as_secs(), chat.access()));
            assert!(told.len() < 5, "the timer never stops: {told:?}");
        }
        told
    }

    /// A mute covers the new account's wait and never erases it, whichever
    /// ends first, and the lesson half still applies at the end.
    #[tokio::test]
    async fn mute_covers_the_wait_and_never_erases_it() {
        let now = tokio::time::Instant::now();
        let waiting = |opens_at| ChatAccess::NewAccount {
            opens_at,
            needs_lesson: true,
        };
        let lesson = ChatAccess::NeedsLesson;

        // The mute ends first: the rest of the wait shows again.
        let mut chat = chat_of(now, Some(10), Some(30));
        assert_eq!(chat.access(), ChatAccess::Muted { until: 10 });
        assert_eq!(
            timeline(&mut chat, now),
            vec![(10, waiting(30)), (30, lesson)]
        );
        // The wait ends first, or both at once: one change, at the end.
        for wait in [5, 10] {
            let mut chat = chat_of(now, Some(10), Some(wait));
            assert_eq!(chat.access(), ChatAccess::Muted { until: 10 });
            assert_eq!(timeline(&mut chat, now), vec![(10, lesson)]);
        }
        // Lifted: at once, with nothing left of the mute.
        let mut chat = chat_of(now, Some(10), Some(30));
        chat.writer.as_mut().unwrap().mute = None;
        assert_eq!(chat.access(), waiting(30));
        assert_eq!(timeline(&mut chat, now), vec![(30, lesson)]);
    }

    /// The timer follows a mute replaced by a shorter or a longer one.
    #[tokio::test]
    async fn timer_follows_a_replaced_mute() {
        let now = tokio::time::Instant::now();
        for (first, second) in [(60, 10), (10, 60)] {
            let mut chat = chat_of(now, Some(first), None);
            assert_eq!(chat.wait_until(), Some(now + SECOND * first));
            chat.writer.as_mut().unwrap().mute = Some(Wait {
                opens_at: u64::from(second),
                until: now + SECOND * second,
            });
            assert_eq!(
                timeline(&mut chat, now),
                vec![(u64::from(second), ChatAccess::NeedsLesson)]
            );
        }
    }

    /// The sanctions cannot be read again after a notice, or after the
    /// database refused a message: the account may be banned, so the
    /// connection ends with 1011, and the client reconnects. Nothing about
    /// the chat is told, so an error never opens it.
    #[tokio::test]
    async fn failed_reread_closes_the_connection() {
        for after_a_notice in [true, false] {
            let rooms = Arc::new(Rooms::new(Settings::default()));
            let (socket, mut client) = socket_pair().await;
            let member = rooms.join(Lang::Pt);
            let mut session = session(socket, Arc::clone(&rooms), member);
            session.chat = chat_of(tokio::time::Instant::now(), Some(3_600), None);

            let next = if after_a_notice {
                session.on_notice(Notice::Sanctions).await
            } else {
                session.refuse_sanctioned().await
            };
            assert!(matches!(next, Next::Close));
            expect_server_error(&mut client).await;
        }
    }

    /// The timer says a mute or a wait is over, and the database cannot say
    /// what holds now: the chat stays closed, the client hears nothing, and
    /// the timer runs again a check later.
    #[tokio::test]
    async fn failed_read_at_the_end_of_a_wait_keeps_the_chat_closed() {
        for (mute, wait) in [(Some(0), None), (None, Some(0)), (Some(0), Some(0))] {
            let rooms = Arc::new(Rooms::new(Settings::default()));
            let (socket, mut client) = socket_pair().await;
            let member = rooms.join(Lang::Pt);
            let mut session = session(socket, Arc::clone(&rooms), member);
            session.chat = chat_of(tokio::time::Instant::now(), mute, wait);
            session.chat.writer.as_mut().unwrap().needs_lesson = false;

            session.check = Check::new(Some(checker(&broken_pool())), 60 * SECOND);
            let failed = async {
                while session.check.asked_at.is_none() || session.check.asking.is_some() {
                    let next = session.check.next(session.chat.wait_until());
                    let found = tokio::time::timeout(Duration::from_millis(10), next).await;
                    assert!(found.is_err(), "{found:?}");
                }
            };
            tokio::time::timeout(LIMIT, failed)
                .await
                .expect("the end of the wait asks");
            assert_ne!(session.chat.access(), ChatAccess::Open);
            let again = session.check.next_ask(session.chat.wait_until());
            let again = again - tokio::time::Instant::now();
            assert!(again > SECOND, "a tight loop: {again:?}");
            // The next frame is one sent after it, so nothing was told.
            session.reply_error(ErrorCode::BadMessage).await;
            let code = ErrorCode::BadMessage;
            assert_eq!(next_msg(&mut client).await, ServerMsg::Error { code });
        }
    }

    /// A check reads beside the loop, so its answer may be older than what a
    /// notice brought. It never undoes that, and asks again at once: here it
    /// says that there is no mute when the notice brought one, and that the
    /// account is banned when the notice says that this is over.
    #[sqlx::test]
    async fn an_old_answer_of_the_check_changes_nothing(pool: PgPool) {
        for banned_before in [false, true] {
            let ana: i64 = sqlx::query_scalar("INSERT INTO accounts DEFAULT VALUES RETURNING id")
                .fetch_one(&pool)
                .await
                .unwrap();
            if banned_before {
                sanction(&pool, ana, "ban").await;
            }
            let rooms = Arc::new(Rooms::new(Settings::default()));
            let (socket, _client) = socket_pair().await;
            let member = rooms.join(Lang::Pt);
            let mut session = session(socket, Arc::clone(&rooms), member);
            session.chat = chat_of(tokio::time::Instant::now(), None, None);
            let writer = session.chat.writer.as_mut().unwrap();
            writer.account = ana;
            writer.pool = pool.clone();
            let mut checker = checker(&pool);
            checker.account = ana;
            let turns = Arc::clone(&checker.turns);
            session.check = Check::new(Some(checker), 3_600 * SECOND);

            // It asks, and the answer arrives while the loop is busy. The
            // task that reads has a pointer to `turns` until it is done.
            let idle = Arc::strong_count(&turns);
            let now = Some(tokio::time::Instant::now());
            let asked = async {
                while session.check.asking.is_none() {
                    // Polled once at a time, so it cannot take the answer yet.
                    tokio::select! {
                        biased;
                        found = session.check.next(now) => panic!("{found:?}"),
                        () = std::future::ready(()) => {}
                    }
                    tokio::task::yield_now().await;
                }
            };
            tokio::time::timeout(LIMIT, asked)
                .await
                .expect("the check asks");
            let answered = async {
                while Arc::strong_count(&turns) > idle || turns.available_permits() < CHECKS_AT_ONCE
                {
                    tokio::time::sleep(Duration::from_millis(1)).await;
                }
            };
            tokio::time::timeout(LIMIT, answered)
                .await
                .expect("the check reads");

            sqlx::query("UPDATE sanctions SET lifted_at = now() WHERE account_id = $1")
                .bind(ana)
                .execute(&pool)
                .await
                .unwrap();
            sanction(&pool, ana, "chat_mute").await;
            assert!(matches!(
                session.on_notice(Notice::Sanctions).await,
                Next::Continue
            ));
            let muted = session.chat.told;
            assert!(matches!(muted, Some(ChatAccess::Muted { .. })), "{muted:?}");

            // The next answer to come out is a new one, long before the
            // period is over.
            let found = tokio::time::timeout(LIMIT, session.check.next(None))
                .await
                .expect("it asks again at once");
            assert!(matches!(session.on_check(found).await, Next::Continue));
            assert_eq!(Some(session.chat.access()), muted);
            assert_eq!(session.chat.told, muted);
            assert!(!session.closing);
        }
    }

    /// The check of a guest never asks the database, and one whose reads
    /// fail goes on trying and never gives an answer.
    #[tokio::test]
    async fn a_check_without_an_answer_gives_none() {
        const PERIOD: Duration = Duration::from_millis(1);
        let guest = next_standing(None, PERIOD);
        let limit = Duration::from_millis(100);
        assert!(tokio::time::timeout(limit, guest).await.is_err());

        // A "database" that hangs up on every caller, and counts them.
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let url = format!(
            "postgres://lambdaria@{}/lambdaria",
            listener.local_addr().unwrap()
        );
        let pool = sqlx::postgres::PgPoolOptions::new()
            .acquire_timeout(Duration::from_millis(200))
            .connect_lazy(&url)
            .unwrap();
        let callers = async {
            for _ in 0..3 {
                drop(listener.accept().await.unwrap());
            }
        };
        // Book ch. 17 (select!): whichever ends first. The third call can
        // only come from a check that went on after a failure.
        tokio::select! {
            standing = next_standing(Some(checker(&pool)), PERIOD) => panic!("{standing:?}"),
            called = tokio::time::timeout(Duration::from_secs(20), callers) => {
                called.expect("it tries again");
            }
        }
    }

    /// Far above any wait in these tests.
    const LIMIT: Duration = Duration::from_secs(20);

    /// What the first check that works finds, with no wait that ends.
    async fn next_standing(checker: Option<Checker>, period: Duration) -> Standing {
        Check::new(checker, period).next(None).await.standing
    }

    /// The checker of an account with no sanction, on a server of its own.
    fn checker(pool: &PgPool) -> Checker {
        Checker {
            pool: pool.clone(),
            account: 7,
            turns: Rooms::new(Settings::default()).check_turns(),
        }
    }

    /// A pool of `size` connections to the test's database, as a server has
    /// one. Each is closed when it comes back, so none is left to stop sqlx
    /// from dropping the database.
    fn pool_of(pool: &PgPool, size: u32) -> PgPool {
        let options = pool.connect_options().as_ref().clone();
        sqlx::postgres::PgPoolOptions::new()
            .max_connections(size)
            .acquire_timeout(Duration::from_secs(5))
            .after_release(|_conn, _meta| Box::pin(async { Ok(false) }))
            .connect_lazy_with(options)
    }

    /// [`pool_of`] one connection that is kept when it comes back, as the
    /// server's are: a test can see that it did.
    fn pool_of_one(pool: &PgPool) -> PgPool {
        sqlx::postgres::PgPoolOptions::new()
            .max_connections(1)
            .acquire_timeout(Duration::from_secs(5))
            .connect_lazy_with(pool.connect_options().as_ref().clone())
    }

    /// Which connection a [`pool_of_one`] has, and the time limit of its
    /// queries.
    async fn connection(small: &PgPool) -> (i32, String) {
        sqlx::query_as("SELECT pg_backend_pid(), current_setting('statement_timeout')")
            .fetch_one(small)
            .await
            .expect("the connection is free")
    }

    /// Keeps every read of the sanctions waiting until it is rolled back.
    async fn hold_sanctions(pool: &PgPool) -> sqlx::postgres::PgTransaction<'static> {
        hold_table(pool, "sanctions").await
    }

    /// Keeps every use of `table` waiting until it is rolled back.
    async fn hold_table(pool: &PgPool, table: &str) -> sqlx::postgres::PgTransaction<'static> {
        let mut held = pool.begin().await.unwrap();
        let sql = format!("LOCK TABLE {table} IN ACCESS EXCLUSIVE MODE");
        sqlx::query(sqlx::AssertSqlSafe(sql))
            .execute(&mut *held)
            .await
            .unwrap();
        held
    }

    /// Waits until `n` queries of this test's database wait for a lock.
    async fn until_waiting(pool: &PgPool, n: u32) {
        let waiting = async {
            loop {
                let count: i64 = sqlx::query_scalar(
                    "SELECT count(*) FROM pg_stat_activity
                     WHERE datname = current_database() AND wait_event_type = 'Lock'",
                )
                .fetch_one(pool)
                .await
                .unwrap();
                if count >= i64::from(n) {
                    return;
                }
            }
        };
        tokio::time::timeout(LIMIT, waiting)
            .await
            .expect("the checks reach the lock");
    }

    type Client = tokio_tungstenite::WebSocketStream<
        tokio_tungstenite::MaybeTlsStream<tokio::net::TcpStream>,
    >;

    /// A new account playing on `rooms`, already told that it may write. The
    /// server uses the pool `small` for it.
    async fn connect_player(
        small: &PgPool,
        rooms: &Arc<Rooms>,
        buckets: &Arc<ChatBuckets>,
    ) -> (i64, Client, tokio::task::JoinHandle<()>) {
        connect_waiting(small, rooms, buckets, None).await
    }

    /// [`connect_player`], for an account that may still have to `wait`.
    async fn connect_waiting(
        small: &PgPool,
        rooms: &Arc<Rooms>,
        buckets: &Arc<ChatBuckets>,
        wait: Option<Wait>,
    ) -> (i64, Client, tokio::task::JoinHandle<()>) {
        let account = new_account(small).await;
        let (_, client, task) = connect_account(small, rooms, buckets, account, wait).await;
        (account, client, task)
    }

    async fn new_account(pool: &PgPool) -> i64 {
        sqlx::query_scalar("INSERT INTO accounts DEFAULT VALUES RETURNING id")
            .fetch_one(pool)
            .await
            .unwrap()
    }

    /// Connects `account`, and returns the chat access it is told first. The
    /// reads of the join are over by then.
    async fn connect_account(
        small: &PgPool,
        rooms: &Arc<Rooms>,
        buckets: &Arc<ChatBuckets>,
        account: i64,
        wait: Option<Wait>,
    ) -> (ChatAccess, Client, tokio::task::JoinHandle<()>) {
        let (mut client, task) = start_account(small, rooms, buckets, account, wait).await;
        // Book ch. 3 (loops): `break` gives the loop its value.
        // The friend lists are read after the join, so wait for both of
        // their frames too: some tests count the reads that come later.
        let (mut told, mut lists, mut here) = (None, false, false);
        while told.is_none() || !lists || !here {
            match next_frame(&mut client).await {
                ServerMsg::ChatAccess { access } => told = Some(access),
                ServerMsg::Friends(_) => lists = true,
                ServerMsg::FriendsHere { .. } => here = true,
                _ => {}
            }
        }
        // Book ch. 6 (`Option`): the loop ends only once `told` is `Some`.
        (told.expect("set by the loop"), client, task)
    }

    /// Connects `account`, and reads nothing yet.
    async fn start_account(
        small: &PgPool,
        rooms: &Arc<Rooms>,
        buckets: &Arc<ChatBuckets>,
        account: i64,
        wait: Option<Wait>,
    ) -> (Client, tokio::task::JoinHandle<()>) {
        start_watched(small, rooms, buckets, &Arc::default(), account, wait).await
    }

    /// [`start_account`], for accounts that share `watchers`, as on a server:
    /// what one does about another reaches both.
    async fn start_watched(
        small: &PgPool,
        rooms: &Arc<Rooms>,
        buckets: &Arc<ChatBuckets>,
        watchers: &Arc<Watchers>,
        account: i64,
        wait: Option<Wait>,
    ) -> (Client, tokio::task::JoinHandle<()>) {
        let (socket, client) = socket_pair().await;
        let player = Player::Account {
            name: "Ana".to_string(),
            look: crate::guest::look(),
            lang: Lang::Pt,
            track: None,
            requests: Arc::default(),
            writer: Writer {
                account,
                pool: small.clone(),
                mute: None,
                wait,
                needs_lesson: false,
            },
        };
        let task = tokio::spawn(handle(
            socket,
            Arc::clone(rooms),
            Arc::clone(buckets),
            Arc::clone(watchers),
            None,
            Arc::new(KeyStore::new(None)),
            player,
        ));
        (client, task)
    }

    /// `players` accounts say something while as many of their checks as may
    /// run wait for a lock. Once the lock is free, the checks must end
    /// although each player also has a message to store, and every message must
    /// be stored.
    async fn talk_during_slow_checks(pool: &PgPool, players: u32) {
        let small = pool_of(pool, players);
        let rooms = Arc::new(Rooms::new(Settings {
            sanctions_check: Duration::from_millis(50),
            ..Settings::default()
        }));
        // One message a minute: an account without a token has a message
        // that passed the checks, and it is on its way to be stored.
        let buckets = Arc::new(ChatBuckets::new(1, Duration::from_secs(60)));
        let mut connected = Vec::new();
        for _ in 0..players {
            connected.push(connect_player(&small, &rooms, &buckets).await);
        }

        let held = hold_sanctions(pool).await;
        until_waiting(pool, players.min(CHECKS_AT_ONCE as u32)).await;
        for (_, client, _) in &mut connected {
            let say = ClientMsg::Say {
                text: "hello".to_string(),
            };
            let frame = tungstenite::Message::text(encode(&say));
            futures_util::SinkExt::send(client, frame).await.unwrap();
        }
        let judged = async {
            for (account, ..) in &connected {
                while buckets.check(*account, tokio::time::Instant::now()).is_ok() {
                    tokio::time::sleep(Duration::from_millis(1)).await;
                }
            }
        };
        tokio::time::timeout(LIMIT, judged)
            .await
            .expect("the messages arrive");
        held.rollback().await.unwrap();

        // Everyone hears a message only after it is stored.
        for (_, client, _) in &mut connected {
            let said = async { while !matches!(next_msg(client).await, ServerMsg::Said { .. }) {} };
            let heard = tokio::time::timeout(LIMIT, said).await;
            assert!(heard.is_ok(), "a message was lost");
        }
        let stored = async {
            while sqlx::query_scalar::<_, i64>("SELECT count(*) FROM messages")
                .fetch_one(pool)
                .await
                .unwrap()
                < i64::from(players)
            {}
        };
        let all = tokio::time::timeout(LIMIT, stored).await;
        assert!(all.is_ok(), "a message was lost");
        // Gone before the test ends, so its database can be dropped.
        for (_, client, task) in connected {
            drop(client);
            task.await.unwrap();
        }
        small.close().await;
    }

    #[sqlx::test]
    async fn a_slow_check_does_not_lose_the_players_message(pool: PgPool) {
        talk_during_slow_checks(&pool, 1).await;
    }

    /// As many players as the server's pool has connections (`db.rs`).
    #[sqlx::test]
    async fn slow_checks_do_not_use_up_the_pool(pool: PgPool) {
        talk_during_slow_checks(&pool, 10).await;
    }

    /// The checks of ten players hang, one period after another. PostgreSQL
    /// never has more of them than the server lets run at once, so it does
    /// not run out of connections, and the pool still serves a message. Once
    /// the lock is free, every player's check works again.
    #[sqlx::test]
    async fn hung_checks_do_not_pile_up(pool: PgPool) {
        // As the server's pool: a connection that comes back is kept.
        let small = sqlx::postgres::PgPoolOptions::new()
            .max_connections(10)
            .acquire_timeout(Duration::from_secs(5))
            .connect_lazy_with(pool.connect_options().as_ref().clone());
        let rooms = Arc::new(Rooms::new(Settings {
            sanctions_check: Duration::from_millis(50),
            ..Settings::default()
        }));
        let buckets = Arc::new(ChatBuckets::new(5, Duration::from_secs(10)));
        let mut connected = Vec::new();
        for _ in 0..10 {
            connected.push(connect_player(&small, &rooms, &buckets).await);
        }

        let mut held = hold_sanctions(&pool).await;
        // Until three rounds of checks were seen waiting, each query once.
        let mut seen = HashSet::new();
        let rounds = async {
            while seen.len() < 3 * CHECKS_AT_ONCE {
                let waiting: Vec<String> = sqlx::query_scalar(
                    "SELECT pid || ' ' || query_start FROM pg_stat_activity
                     WHERE datname = current_database() AND wait_event_type = 'Lock'",
                )
                .fetch_all(&pool)
                .await
                .unwrap();
                assert!(waiting.len() <= CHECKS_AT_ONCE, "{} wait", waiting.len());
                seen.extend(waiting);
                tokio::time::sleep(Duration::from_millis(10)).await;
            }
        };
        tokio::time::timeout(LIMIT, rounds)
            .await
            .expect("checks go on being tried");
        // Without the server's own `chat::store`, which reads the sanctions
        // too and so waits for the same lock.
        let stored =
            sqlx::query("INSERT INTO messages (account_id, room, text) VALUES ($1, 'r', 'hello')")
                .bind(connected[0].0)
                .execute(&small)
                .await;
        assert!(stored.is_ok(), "no connection for a message");

        // A mute for the first player and a ban for the others: each of them
        // hears of it only from a check of its own.
        for (n, (account, ..)) in connected.iter().enumerate() {
            sqlx::query(
                "INSERT INTO sanctions (account_id, kind, rule, message, starts_at, ends_at)
                 VALUES ($1, $2, 'spam', 'Stop.', now(), now() + interval '1 hour')",
            )
            .bind(account)
            .bind(if n == 0 { "chat_mute" } else { "ban" })
            .execute(&mut *held)
            .await
            .unwrap();
        }
        held.commit().await.unwrap();
        let (_, mut muted, muted_task) = connected.remove(0);
        for (_, mut client, task) in connected {
            let closed = async {
                loop {
                    match client.next().await {
                        Some(Ok(tungstenite::Message::Close(frame))) => return frame,
                        Some(Ok(_)) => {}
                        other => panic!("expected the close frame, got {other:?}"),
                    }
                }
            };
            let frame = tokio::time::timeout(LIMIT, closed).await;
            let frame = frame.expect("the ban ends the connection").unwrap();
            assert_eq!(u16::from(frame.code), CLOSE_NO_RECONNECT);
            assert_eq!(frame.reason.as_str(), CLOSE_REASON_BANNED);
            drop(client);
            task.await.unwrap();
        }
        let told = async {
            loop {
                if let ServerMsg::ChatAccess { access } = next_msg(&mut muted).await {
                    return access;
                }
            }
        };
        let access = tokio::time::timeout(LIMIT, told).await;
        assert!(matches!(access, Ok(ChatAccess::Muted { .. })), "{access:?}");
        drop(muted);
        muted_task.await.unwrap();
        small.close().await;
    }

    /// The next change of the chat access that is not `known` already.
    async fn next_access(client: &mut Client, known: ChatAccess) -> ChatAccess {
        let told = async {
            loop {
                if let ServerMsg::ChatAccess { access } = next_msg(client).await
                    && access != known
                {
                    return access;
                }
            }
        };
        tokio::time::timeout(LIMIT, told)
            .await
            .expect("told what holds")
    }

    /// Sends `msg` and a ping, and returns what came before the answer to
    /// the ping. The loop of a connection that waits for the database does
    /// not answer.
    async fn heard_after(client: &mut Client, msg: Option<ClientMsg>) -> Vec<ServerMsg> {
        for msg in msg.into_iter().chain([ClientMsg::Ping { nonce: 9 }]) {
            let frame = tungstenite::Message::text(encode(&msg));
            futures_util::SinkExt::send(client, frame).await.unwrap();
        }
        let heard = async {
            let mut heard = Vec::new();
            loop {
                match next_msg(client).await {
                    ServerMsg::Pong { .. } => return heard,
                    msg => heard.push(msg),
                }
            }
        };
        tokio::time::timeout(LIMIT, heard)
            .await
            .expect("the connection answers")
    }

    /// Gives `account` a sanction of an hour, with no notice.
    async fn sanction(db: impl sqlx::PgExecutor<'_>, account: i64, kind: &str) {
        sqlx::query(
            "INSERT INTO sanctions (account_id, kind, rule, message, starts_at, ends_at)
             VALUES ($1, $2, 'spam', 'Stop.', now(), now() + interval '1 hour')",
        )
        .bind(account)
        .bind(kind)
        .execute(db)
        .await
        .unwrap();
    }

    /// How long the waits last in the tests that end them with
    /// [`end_waits`]. Nobody sits through it, so it can be far longer than
    /// any machine needs to get a test ready. Not the hour of [`sanction`]:
    /// a mute with the same end would be no news to the player.
    const LONG_WAIT: Duration = Duration::from_secs(2 * 3_600);

    /// Moves the server's clock past the end of every wait of at most
    /// [`LONG_WAIT`] that has begun. The test says when a wait ends, so its
    /// set-up never races the clock.
    ///
    /// Every time limit that is running ends too, such as the one on getting
    /// a connection from the pool. So the caller makes sure that the server
    /// is not reading the database at that moment.
    // Book ch. 17 (async): the test and the connections take turns on one
    // thread, and nothing here awaits a socket, so the clock stands still
    // only for the jump and then runs on as usual.
    async fn end_waits() {
        tokio::time::pause();
        tokio::time::advance(LONG_WAIT).await;
        tokio::time::resume();
    }

    /// The waits of several players end together while nobody can read the
    /// sanctions: their mutes, or their waits as new accounts. Every
    /// connection goes on answering with its chat closed, and only as many
    /// reads as may run at once wait in the database. Once the lock is free,
    /// each player is told the truth.
    async fn waits_end_under_a_lock(pool: &PgPool, muted: bool) {
        let small = pool_of(pool, 10);
        let rooms = Arc::new(Rooms::new(Settings {
            sanctions_check: SECOND,
            // The jump of the clock must not look like a silent client.
            idle_timeout: 2 * LONG_WAIT,
            ..Settings::default()
        }));
        let buckets = Arc::new(ChatBuckets::new(5, Duration::from_secs(10)));
        let wait = (!muted).then(|| Wait {
            opens_at: 10,
            until: tokio::time::Instant::now() + LONG_WAIT,
        });
        let mut accounts = Vec::new();
        for _ in 0..5 {
            accounts.push(new_account(pool).await);
        }
        let mut known = ChatAccess::NewAccount {
            opens_at: 10,
            needs_lesson: false,
        };
        if muted {
            let until: i64 = sqlx::query_scalar(
                "WITH ending AS (SELECT clock_timestamp() + make_interval(secs => $1) AS at)
                 INSERT INTO sanctions (account_id, kind, rule, message, starts_at, ends_at)
                 SELECT id, 'chat_mute', 'spam', 'Stop.', now(), ending.at FROM accounts, ending
                 RETURNING ceil(extract(epoch FROM ends_at))::bigint",
            )
            .bind(LONG_WAIT.as_secs_f64())
            .fetch_one(pool)
            .await
            .unwrap();
            known = ChatAccess::Muted {
                until: until.unsigned_abs(),
            };
        }
        // The mutes are older than the connections, so each reads its own as
        // it joins and no notice is needed. A notice is read at once, without
        // a turn, and nothing here could tell when that read is over.
        let mut players = Vec::new();
        for account in accounts {
            let (told, client, task) =
                connect_account(&small, &rooms, &buckets, account, wait).await;
            assert_eq!(told, known);
            players.push((account, client, task));
        }

        // The joins are over, so only the checks still read the sanctions,
        // each with a turn that it keeps until its read is over. With every
        // turn in the test's hands, none is reading. One that becomes due now
        // waits for its turn, which has no time limit, so the jump of the
        // clock cuts nothing short, and nobody hears of an end before the
        // lock.
        // Book ch. 16 (shared state): like a lock, a semaphore makes the
        // others wait, here until the test drops what it took.
        let turns = rooms.check_turns();
        let all_turns = turns.acquire_many(CHECKS_AT_ONCE as u32).await.unwrap();
        let mut held = hold_sanctions(pool).await;
        if muted {
            // The database has a clock of its own, which does not jump.
            sqlx::query("UPDATE sanctions SET ends_at = clock_timestamp()")
                .execute(&mut *held)
                .await
                .unwrap();
        }
        end_waits().await;
        drop(all_turns);
        // Each query that waits counts once: two rounds of them.
        let mut seen = HashSet::new();
        let rounds = async {
            while seen.len() < 2 * CHECKS_AT_ONCE {
                let waiting: Vec<String> = sqlx::query_scalar(
                    "SELECT pid || ' ' || query_start FROM pg_stat_activity
                     WHERE datname = current_database() AND wait_event_type = 'Lock'",
                )
                .fetch_all(pool)
                .await
                .unwrap();
                assert!(waiting.len() <= CHECKS_AT_ONCE, "{} wait", waiting.len());
                seen.extend(waiting);
                for (_, client, _) in &mut players {
                    for msg in heard_after(client, None).await {
                        if let ServerMsg::ChatAccess { access } = msg {
                            assert_eq!(access, known, "told without an answer");
                        }
                    }
                }
                tokio::time::sleep(Duration::from_millis(10)).await;
            }
        };
        tokio::time::timeout(LIMIT, rounds)
            .await
            .expect("reads go on being tried");
        // Refused as before the end, without asking the database.
        let say = ClientMsg::Say {
            text: "hello".to_string(),
        };
        let reason = known.refusal().unwrap();
        let heard = heard_after(&mut players[0].1, Some(say)).await;
        assert!(
            heard.contains(&ServerMsg::ChatRefused { reason }),
            "{heard:?}"
        );

        // Two of them are under something longer, with its notice lost.
        sanction(&mut *held, players[3].0, "chat_mute").await;
        sanction(&mut *held, players[4].0, "ban").await;
        held.commit().await.unwrap();
        for (n, (account, mut client, task)) in players.into_iter().enumerate() {
            match n {
                0..3 => {
                    let told = next_access(&mut client, known).await;
                    assert_eq!(told, ChatAccess::Open);
                    // The periodic check goes on, too.
                    sanction(pool, account, "chat_mute").await;
                    let told = next_access(&mut client, ChatAccess::Open).await;
                    assert!(matches!(told, ChatAccess::Muted { .. }), "{told:?}");
                }
                3 => {
                    let told = next_access(&mut client, known).await;
                    assert!(matches!(told, ChatAccess::Muted { .. }), "{told:?}");
                }
                _ => {
                    let closed = async {
                        loop {
                            match client.next().await {
                                Some(Ok(tungstenite::Message::Close(frame))) => return frame,
                                Some(Ok(tungstenite::Message::Text(text))) => {
                                    let msg: ServerMsg = decode(&text).unwrap();
                                    let open = ChatAccess::Open;
                                    assert_ne!(msg, ServerMsg::ChatAccess { access: open });
                                }
                                Some(Ok(_)) => {}
                                other => panic!("expected the close frame, got {other:?}"),
                            }
                        }
                    };
                    let frame = tokio::time::timeout(LIMIT, closed).await;
                    let frame = frame.expect("the ban ends the connection").unwrap();
                    assert_eq!(frame.reason.as_str(), CLOSE_REASON_BANNED);
                }
            }
            // Gone before the test ends, so its database can be dropped.
            drop(client);
            task.await.unwrap();
        }
        small.close().await;
    }

    #[sqlx::test]
    async fn mutes_that_end_under_a_lock_hold_nobody_up(pool: PgPool) {
        waits_end_under_a_lock(&pool, true).await;
    }

    #[sqlx::test]
    async fn new_accounts_waits_that_end_under_a_lock_hold_nobody_up(pool: PgPool) {
        waits_end_under_a_lock(&pool, false).await;
    }

    /// The end of a wait asks the database once, not again and again, while
    /// the answer is on its way (`locked`) and after it failed; and the next
    /// check is far away here, so a second read could only be a tight loop.
    #[sqlx::test]
    async fn the_end_of_a_wait_asks_once(pool: PgPool) {
        use std::sync::atomic::{AtomicUsize, Ordering};

        for locked in [true, false] {
            // Every connection is new, so counting them counts the reads.
            let reads = Arc::new(AtomicUsize::new(0));
            let count = Arc::clone(&reads);
            let small = sqlx::postgres::PgPoolOptions::new()
                .max_connections(10)
                .after_connect(move |_conn, _meta| {
                    count.fetch_add(1, Ordering::SeqCst);
                    Box::pin(async { Ok(()) })
                })
                .after_release(|_conn, _meta| Box::pin(async { Ok(false) }))
                .connect_lazy_with(pool.connect_options().as_ref().clone());
            let rooms = Arc::new(Rooms::new(Settings {
                // Both still far away after the jump of the clock.
                sanctions_check: 3 * LONG_WAIT,
                idle_timeout: 3 * LONG_WAIT,
                ..Settings::default()
            }));
            let buckets = Arc::new(ChatBuckets::new(5, Duration::from_secs(10)));
            let wait = Wait {
                opens_at: 10,
                until: tokio::time::Instant::now() + LONG_WAIT,
            };
            let (_, mut client, task) = connect_waiting(&small, &rooms, &buckets, Some(wait)).await;
            let before = reads.load(Ordering::SeqCst);

            let held = if locked {
                Some(hold_sanctions(&pool).await)
            } else {
                sqlx::query("ALTER TABLE sanctions RENAME TO sanctions_gone")
                    .execute(&pool)
                    .await
                    .unwrap();
                None
            };
            assert_eq!(reads.load(Ordering::SeqCst), before, "asked too early");
            end_waits().await;
            let asked = async {
                while reads.load(Ordering::SeqCst) == before {
                    tokio::time::sleep(Duration::from_millis(1)).await;
                }
            };
            tokio::time::timeout(LIMIT, asked)
                .await
                .expect("the end of the wait asks");
            let turns = rooms.check_turns();
            let failed = async {
                while !locked && turns.available_permits() < CHECKS_AT_ONCE {
                    tokio::time::sleep(Duration::from_millis(1)).await;
                }
            };
            tokio::time::timeout(LIMIT, failed)
                .await
                .expect("the read fails");
            // The loop turns with each of these, many times. The pause leaves
            // room for the reads that must not come.
            for _ in 0..300 {
                tokio::time::sleep(Duration::from_millis(2)).await;
                for msg in heard_after(&mut client, None).await {
                    assert!(!matches!(msg, ServerMsg::ChatAccess { .. }), "{msg:?}");
                }
            }
            assert_eq!(reads.load(Ordering::SeqCst), before + 1);
            drop(client);
            task.await.unwrap();
            if let Some(held) = held {
                held.rollback().await.unwrap();
            }
            small.close().await;
        }
    }

    /// The database is well, and the next check is far away: the end of a
    /// wait alone opens the chat.
    #[sqlx::test]
    async fn the_end_of_a_wait_opens_the_chat_at_once(pool: PgPool) {
        let small = pool_of(&pool, 2);
        let rooms = Arc::new(Rooms::new(Settings {
            sanctions_check: Duration::from_secs(3_600),
            ..Settings::default()
        }));
        let buckets = Arc::new(ChatBuckets::new(5, Duration::from_secs(10)));
        // One is over before the connection even starts its loop.
        for left in [Duration::ZERO, SECOND] {
            let wait = Wait {
                opens_at: 10,
                until: tokio::time::Instant::now() + left,
            };
            let (_, mut client, task) = connect_waiting(&small, &rooms, &buckets, Some(wait)).await;
            let opened = async {
                loop {
                    let say = ClientMsg::Say {
                        text: "hello".to_string(),
                    };
                    let heard = heard_after(&mut client, Some(say)).await;
                    if heard
                        .iter()
                        .any(|msg| matches!(msg, ServerMsg::Said { .. }))
                    {
                        return;
                    }
                    // Few enough refusals not to count as a flood.
                    tokio::time::sleep(Duration::from_millis(300)).await;
                }
            };
            tokio::time::timeout(LIMIT, opened)
                .await
                .expect("the chat opens");
            drop(client);
            task.await.unwrap();
        }
        small.close().await;
    }

    /// What a check found is applied as it is, with no read of its own: the
    /// table is locked right after the check, and the player still hears of
    /// the mute.
    #[sqlx::test]
    async fn a_check_that_differs_does_not_hold_the_loop(pool: PgPool) {
        let small = pool_of(&pool, 2);
        let rooms = Arc::new(Rooms::new(Settings::default()));
        let (socket, _client) = socket_pair().await;
        let member = rooms.join(Lang::Pt);
        let mut session = session(socket, Arc::clone(&rooms), member);
        session.chat = chat_of(tokio::time::Instant::now(), None, None);
        session.chat.writer.as_mut().unwrap().pool = small.clone();

        let held = hold_sanctions(&pool).await;
        let hold = ChatHold {
            until: 10,
            left: 60 * SECOND,
        };
        let found = Found {
            standing: Standing::Allowed { mute: Some(hold) },
            at: tokio::time::Instant::now(),
        };
        let next = tokio::time::timeout(LIMIT, session.on_check(found)).await;
        assert!(matches!(next, Ok(Next::Continue)), "it reads in the loop");
        assert_eq!(session.chat.told, Some(ChatAccess::Muted { until: 10 }));
        held.rollback().await.unwrap();
        small.close().await;
    }

    /// A notice makes the loop itself read the sanctions, and the table stays
    /// locked: the read is given up and the connection ends with 1011. All
    /// the checks' turns are taken, so no check reads here, and the read that
    /// a notice asks for does not queue behind them.
    #[sqlx::test]
    async fn a_reread_that_hangs_closes_the_connection(pool: PgPool) {
        let small = pool_of(&pool, 2);
        let rooms = Arc::new(Rooms::new(Settings {
            sanctions_check: Duration::from_secs(3_600),
            ..Settings::default()
        }));
        let turns = rooms.check_turns();
        let all = u32::try_from(CHECKS_AT_ONCE).unwrap();
        let _taken = turns.try_acquire_many(all).unwrap();
        let buckets = Arc::new(ChatBuckets::new(5, Duration::from_secs(10)));
        let (account, mut client, task) = connect_player(&small, &rooms, &buckets).await;
        // It plays, and everything sent at the join is read.
        heard_after(&mut client, None).await;

        let held = hold_sanctions(&pool).await;
        assert!(rooms.notify(account, Notice::Sanctions));
        until_waiting(&pool, 1).await;
        tokio::time::timeout(LIMIT, expect_server_error(&mut client))
            .await
            .expect("the read is given up while the lock is held");
        drop(client);
        task.await.unwrap();
        held.rollback().await.unwrap();
        small.close().await;
    }

    /// Each read of a join, with its table locked: the join is refused as
    /// after any other failed read, and its connection is free again while
    /// the lock is still held.
    #[sqlx::test]
    async fn a_join_under_a_lock_is_refused(pool: PgPool) {
        let small = pool_of_one(&pool);
        let rooms = Arc::new(Rooms::new(Settings::default()));
        let buckets = Arc::new(ChatBuckets::new(5, Duration::from_secs(10)));
        let account = new_account(&small).await;
        let first = connection(&small).await;
        // The last two are the first and the last read of the progress.
        for table in [
            "mutes",
            "sanctions",
            "accounts",
            "reviews",
            "boss_victories",
        ] {
            let held = hold_table(&pool, table).await;
            let (mut client, task) = start_account(&small, &rooms, &buckets, account, None).await;
            let refused = async {
                let hello = next_msg(&mut client).await;
                assert!(matches!(hello, ServerMsg::Hello { .. }), "{hello:?}");
                expect_server_error(&mut client).await;
            };
            tokio::time::timeout(LIMIT, refused)
                .await
                .unwrap_or_else(|_| panic!("{table}: the join hangs"));
            assert!(!rooms.holds_seat(account), "{table}");
            assert_eq!(connection(&small).await, first, "{table}");
            drop(client);
            task.await.unwrap();
            held.rollback().await.unwrap();
        }
        // Without a lock the same account joins.
        let (_, client, task) = connect_account(&small, &rooms, &buckets, account, None).await;
        drop(client);
        task.await.unwrap();
        small.close().await;
    }

    /// A message that cannot be stored in time is not stored at all: nobody
    /// hears it, and its sender is told so. That is not the player's fault,
    /// so however often it happens, the connection stays, and the next
    /// message goes through.
    #[sqlx::test]
    async fn a_message_under_a_lock_is_refused_and_not_heard(pool: PgPool) {
        let small = pool_of_one(&pool);
        let rooms = Arc::new(Rooms::new(Settings {
            sanctions_check: Duration::from_secs(3_600),
            // One refusal counted as flooding would close the connection.
            over_limit_close_after: Duration::ZERO,
            ..Settings::default()
        }));
        let buckets = Arc::new(ChatBuckets::new(5, Duration::from_secs(10)));
        let mut other = rooms.join(Lang::Pt);
        let (_, mut client, task) = connect_player(&small, &rooms, &buckets).await;
        heard_after(&mut client, None).await;
        let first = connection(&small).await;

        let held = hold_table(&pool, "messages").await;
        let not_sent = refused(ChatRefusal::NotSent);
        for _ in 0..3 {
            send_msg(&mut client, &say("first")).await;
            assert_eq!(next_answer(&mut client).await, not_sent);
        }
        assert_eq!(connection(&small).await, first);
        held.rollback().await.unwrap();

        send_msg(&mut client, &say("second")).await;
        assert_said(&next_answer(&mut client).await, "second");
        assert_eq!(stored_texts(&pool).await, ["second"]);
        // The sender has heard the second one, so the room is past anything
        // it was given before it.
        assert_eq!(said_so_far(&mut other), ["second"]);
        drop(client);
        task.await.unwrap();
        small.close().await;
    }

    fn say(text: &str) -> ClientMsg {
        ClientMsg::Say {
            text: text.to_string(),
        }
    }

    fn refused(reason: ChatRefusal) -> ServerMsg {
        ServerMsg::ChatRefused { reason }
    }

    async fn send_msg(client: &mut Client, msg: &ClientMsg) {
        let frame = tungstenite::Message::text(encode(msg));
        futures_util::SinkExt::send(client, frame).await.unwrap();
    }

    /// The next answer to a chat message: heard or refused.
    async fn next_answer(client: &mut Client) -> ServerMsg {
        let answer = async {
            loop {
                let msg = next_msg(client).await;
                if let ServerMsg::Said { .. } | ServerMsg::ChatRefused { .. } = msg {
                    return msg;
                }
            }
        };
        tokio::time::timeout(LIMIT, answer)
            .await
            .expect("every message gets an answer")
    }

    #[track_caller]
    fn assert_said(msg: &ServerMsg, expected: &str) {
        assert!(
            matches!(msg, ServerMsg::Said { text, .. } if text == expected),
            "not {expected}: {msg:?}"
        );
    }

    /// The texts in the database, in the order they were stored.
    async fn stored_texts(pool: &PgPool) -> Vec<String> {
        sqlx::query_scalar("SELECT text FROM messages ORDER BY id")
            .fetch_all(pool)
            .await
            .unwrap()
    }

    /// What `member` has heard and not read yet.
    fn said_so_far(member: &mut Membership) -> Vec<String> {
        let mut said = Vec::new();
        while let Ok(msg) = member.outbox.try_recv() {
            if let ServerMsg::Said { text, .. } = msg {
                said.push(text);
            }
        }
        said
    }

    /// Rooms where no check of the sanctions comes by itself during a test,
    /// and where one refusal counted as flooding closes the connection.
    fn strict_rooms() -> Arc<Rooms> {
        Arc::new(Rooms::new(Settings {
            sanctions_check: Duration::from_secs(3_600),
            over_limit_close_after: Duration::ZERO,
            ..Settings::default()
        }))
    }

    /// Rooms where the last messages of a player who left have all the time a
    /// slow machine needs.
    fn patient_rooms() -> Arc<Rooms> {
        Arc::new(Rooms::new(Settings {
            sanctions_check: Duration::from_secs(3_600),
            last_lines: 2 * LIMIT,
            ..Settings::default()
        }))
    }

    /// Room for many messages at once.
    fn many() -> Arc<ChatBuckets> {
        Arc::new(ChatBuckets::new(100, Duration::from_secs(10)))
    }

    /// A pool of one connection, for the tests that keep messages waiting by
    /// taking it. Unlike a query behind a lock, which PostgreSQL ends after 2
    /// seconds, the wait for a connection here lasts longer than any test, so
    /// a slow machine changes nothing. A message waits as soon as a ping sent
    /// after it is answered.
    fn pool_to_hold(pool: &PgPool) -> PgPool {
        pool_to_hold_of(pool, 1)
    }

    /// The same with `size` connections.
    fn pool_to_hold_of(pool: &PgPool, size: u32) -> PgPool {
        sqlx::postgres::PgPoolOptions::new()
            .max_connections(size)
            .acquire_timeout(3 * LIMIT)
            .connect_lazy_with(pool.connect_options().as_ref().clone())
    }

    /// Board row 951: the player walks on while a message waits for the
    /// database. Each step is answered before the message is, and none is
    /// taken back.
    #[sqlx::test]
    async fn steps_are_answered_while_a_message_is_stored(pool: PgPool) {
        let rooms = strict_rooms();
        let account = new_account(&pool).await;
        let small = pool_to_hold(&pool);
        let (mut client, task) = start_account(&small, &rooms, &many(), account, None).await;
        let home = loop {
            if let ServerMsg::Welcome { you, players, .. } = next_msg(&mut client).await {
                break players.iter().find(|p| p.id == you).unwrap().pos;
            }
        };
        heard_after(&mut client, None).await;
        let beside = TilePos {
            x: home.x + 1,
            y: home.y,
        };

        let held = small.acquire().await.unwrap();
        send_msg(&mut client, &say("wait for me")).await;
        for (seq, to) in (1..).zip([beside, home, beside]) {
            send_msg(&mut client, &ClientMsg::Step { to, seq }).await;
            match next_msg(&mut client).await {
                ServerMsg::Walk { path, .. } => assert_eq!(path, [to]),
                other => panic!("step {seq} waited for the message: {other:?}"),
            }
            // The step takes this long; the next one may not come before.
            let step = lambdaria_shared::protocol::STRAIGHT_STEP_MS;
            tokio::time::sleep(Duration::from_millis(step)).await;
        }
        drop(held);
        assert_said(&next_answer(&mut client).await, "wait for me");
        drop(client);
        task.await.unwrap();
        small.close().await;
    }

    /// Messages are stored one at a time, and heard in the order they were
    /// sent. A refusal does not wait behind them.
    #[sqlx::test]
    async fn messages_that_wait_keep_their_order(pool: PgPool) {
        // The first message takes longer than the others, so if they were
        // stored at the same time, they would be heard before it.
        for sql in [
            "CREATE FUNCTION slow() RETURNS trigger LANGUAGE plpgsql
             AS $$ BEGIN PERFORM pg_sleep(0.3); RETURN NEW; END $$",
            "CREATE TRIGGER slow BEFORE INSERT ON messages FOR EACH ROW
             WHEN (NEW.text = 'one') EXECUTE FUNCTION slow()",
        ] {
            sqlx::query(sql).execute(&pool).await.unwrap();
        }
        let small = pool_to_hold_of(&pool, 2);
        let rooms = Arc::new(Rooms::new(Settings::default()));
        // The whole burst of the chat limit, and no more for a long time.
        let buckets = Arc::new(ChatBuckets::new(5, Duration::from_secs(3_600)));
        let (_, mut client, task) = connect_player(&small, &rooms, &buckets).await;
        heard_after(&mut client, None).await;
        let texts = ["one", "two", "three", "four", "five"];

        let held = (
            small.acquire().await.unwrap(),
            small.acquire().await.unwrap(),
        );
        for text in texts {
            send_msg(&mut client, &say(text)).await;
        }
        let heard = heard_after(&mut client, Some(say("six"))).await;
        assert!(
            matches!(
                heard[..],
                [ServerMsg::ChatRefused {
                    reason: ChatRefusal::SlowDown { .. }
                }]
            ),
            "{heard:?}"
        );
        drop(held);
        for text in texts {
            assert_said(&next_answer(&mut client).await, text);
        }
        assert_eq!(stored_texts(&pool).await, texts);
        drop(client);
        task.await.unwrap();
        small.close().await;
    }

    /// The row of messages has an end. One over it is refused at once, never
    /// dropped in silence, and that is not flooding.
    #[sqlx::test]
    async fn a_message_too_many_is_refused(pool: PgPool) {
        let small = pool_to_hold(&pool);
        let rooms = Arc::new(Rooms::new(Settings {
            chat_messages: 2,
            over_limit_close_after: Duration::ZERO,
            ..Settings::default()
        }));
        let (_, mut client, task) = connect_player(&small, &rooms, &many()).await;
        heard_after(&mut client, None).await;

        let held = small.acquire().await.unwrap();
        for text in ["one", "two", "three"] {
            assert_eq!(heard_after(&mut client, Some(say(text))).await, []);
        }
        for text in ["four", "five"] {
            let heard = heard_after(&mut client, Some(say(text))).await;
            assert_eq!(heard, [refused(ChatRefusal::NotSent)]);
        }
        drop(held);
        for text in ["one", "two", "three"] {
            assert_said(&next_answer(&mut client).await, text);
        }
        send_msg(&mut client, &say("six")).await;
        assert_said(&next_answer(&mut client).await, "six");
        assert_eq!(stored_texts(&pool).await, ["one", "two", "three", "six"]);
        drop(client);
        task.await.unwrap();
        small.close().await;
    }

    /// Walks `client` to the study room's door on the plaza, and waits until
    /// it stands there.
    async fn walk_to_the_study(client: &mut Client) {
        let to = TilePos { x: 10, y: 12 };
        send_msg(client, &ClientMsg::MoveTo { to }).await;
        let path = loop {
            if let ServerMsg::Walk { path, .. } = next_msg(client).await {
                break path;
            }
        };
        // As if every step were a diagonal one: long enough for any path.
        let step = Duration::from_millis(lambdaria_shared::protocol::DIAGONAL_STEP_MS);
        tokio::time::sleep(step * path.len() as u32).await;
    }

    /// Through the door the player stands on, into the study room.
    async fn go_in(client: &mut Client) {
        send_msg(client, &ClientMsg::UseDoor).await;
        let inside = async {
            loop {
                match next_msg(client).await {
                    ServerMsg::Welcome { room, .. } => return room.key,
                    ServerMsg::ChatRefused { reason } => panic!("too late: {reason:?}"),
                    _ => {}
                }
            }
        };
        let room = tokio::time::timeout(LIMIT, inside).await;
        assert_eq!(room.expect("the door opens"), RoomKind::StudyRoom);
    }

    /// The player goes through a door while one message is being stored and
    /// another waits: neither is heard in the new room, the sender is told,
    /// and the one that waited is not even stored.
    #[sqlx::test]
    async fn a_message_does_not_follow_its_player_through_a_door(pool: PgPool) {
        let small = pool_to_hold(&pool);
        let rooms = strict_rooms();
        let (_, mut reader, reader_task) = connect_player(&small, &rooms, &many()).await;
        let (_, mut client, task) = connect_player(&small, &rooms, &many()).await;
        let mut plaza = rooms.join(Lang::Pt);
        walk_to_the_study(&mut reader).await;
        go_in(&mut reader).await;
        walk_to_the_study(&mut client).await;
        heard_after(&mut client, None).await;

        let held = small.acquire().await.unwrap();
        send_msg(&mut client, &say("one")).await;
        send_msg(&mut client, &say("two")).await;
        assert_eq!(heard_after(&mut client, None).await, []);
        go_in(&mut client).await;
        // This one is said in the new room, behind the other two.
        send_msg(&mut client, &say("three")).await;
        drop(held);

        let not_sent = refused(ChatRefusal::NotSent);
        assert_eq!(next_answer(&mut client).await, not_sent);
        assert_eq!(next_answer(&mut client).await, not_sent);
        assert_said(&next_answer(&mut client).await, "three");
        assert_said(&next_answer(&mut reader).await, "three");
        assert_eq!(said_so_far(&mut plaza), [""; 0]);
        assert_eq!(stored_texts(&pool).await, ["one", "three"]);
        drop((client, reader));
        task.await.unwrap();
        reader_task.await.unwrap();
        small.close().await;
    }

    /// The database keeps a message out, because of a mute whose notice was
    /// lost. The ones behind it get the same answer, one each, without being
    /// stored, and the connection stays.
    #[sqlx::test]
    async fn a_mute_found_by_a_message_covers_those_behind_it(pool: PgPool) {
        let small = pool_to_hold(&pool);
        // Not `strict_rooms`: the refusal of a sanction counts as flooding.
        let rooms = Arc::new(Rooms::new(Settings {
            sanctions_check: Duration::from_secs(3_600),
            ..Settings::default()
        }));
        let (account, mut client, task) = connect_player(&small, &rooms, &many()).await;
        heard_after(&mut client, None).await;

        let held = small.acquire().await.unwrap();
        for text in ["one", "two", "three"] {
            send_msg(&mut client, &say(text)).await;
        }
        assert_eq!(heard_after(&mut client, None).await, []);
        sanction(&pool, account, "chat_mute").await;
        drop(held);

        for _ in 0..3 {
            let answer = next_answer(&mut client).await;
            let ServerMsg::ChatRefused {
                reason: ChatRefusal::Muted { .. },
            } = answer
            else {
                panic!("not refused as muted: {answer:?}");
            };
        }
        // Still here, with nothing more to say about the three.
        let heard = heard_after(&mut client, None).await;
        assert_eq!(heard, []);
        assert_eq!(count_of(&pool, "messages").await, 0);
        drop(client);
        task.await.unwrap();
        small.close().await;
    }

    /// Reads until the server closes, and gives the code of its Close frame.
    async fn next_close(client: &mut Client) -> u16 {
        let closed = async {
            loop {
                match client.next().await {
                    Some(Ok(tungstenite::Message::Close(Some(frame)))) => return frame.code.into(),
                    Some(Ok(_)) => {}
                    other => panic!("expected the close frame, got {other:?}"),
                }
            }
        };
        tokio::time::timeout(LIMIT, closed)
            .await
            .expect("the server closes")
    }

    /// The same with a ban: the connection ends, and nobody hears what
    /// waited.
    #[sqlx::test]
    async fn a_ban_found_by_a_message_drops_those_behind_it(pool: PgPool) {
        let small = pool_to_hold(&pool);
        let rooms = strict_rooms();
        let (account, mut client, task) = connect_player(&small, &rooms, &many()).await;
        let mut other = rooms.join(Lang::Pt);
        heard_after(&mut client, None).await;

        let held = small.acquire().await.unwrap();
        send_msg(&mut client, &say("one")).await;
        send_msg(&mut client, &say("two")).await;
        assert_eq!(heard_after(&mut client, None).await, []);
        sanction(&pool, account, "ban").await;
        drop(held);

        assert_eq!(next_close(&mut client).await, CLOSE_NO_RECONNECT);
        drop(client);
        task.await.unwrap();
        assert_eq!(said_so_far(&mut other), [""; 0]);
        assert_eq!(count_of(&pool, "messages").await, 0);
        small.close().await;
    }

    /// The server closes a player who floods the chat. Unlike one who left by
    /// themselves, they are not waited for: only the message already on its
    /// way to the database is stored, none of those behind it.
    #[sqlx::test]
    async fn a_flood_drops_the_messages_that_wait(pool: PgPool) {
        let small = pool_to_hold(&pool);
        let rooms = Arc::new(Rooms::new(Settings {
            sanctions_check: Duration::from_secs(3_600),
            over_limit_close_after: Duration::ZERO,
            // If they were waited for, there would be time to store them all.
            last_lines: 2 * LIMIT,
            ..Settings::default()
        }));
        let (_, mut client, task) = connect_player(&small, &rooms, &many()).await;
        let mut other = rooms.join(Lang::Pt);
        heard_after(&mut client, None).await;

        let held = small.acquire().await.unwrap();
        for text in ["one", "two", "three"] {
            send_msg(&mut client, &say(text)).await;
        }
        assert_eq!(heard_after(&mut client, None).await, []);
        // An empty message is refused, and here one refusal is a flood.
        send_msg(&mut client, &say("")).await;
        assert_eq!(next_close(&mut client).await, close_code::POLICY);
        drop(held);
        drop(client);
        // Past this nothing new is stored; "one" may still be on its way.
        task.await.unwrap();
        let settled = async {
            while stored_texts(&pool).await.is_empty() {
                tokio::time::sleep(Duration::from_millis(10)).await;
            }
        };
        tokio::time::timeout(LIMIT, settled)
            .await
            .expect("the first message is stored");
        assert_eq!(stored_texts(&pool).await, ["one"]);
        other.identify(other.id).await;
        assert_eq!(said_so_far(&mut other), [""; 0]);
        small.close().await;
    }

    /// A player says something and closes the tab at once: what was on its
    /// way is still heard, in order, if the database answers soon.
    #[sqlx::test]
    async fn the_last_words_are_heard_after_the_player_left(pool: PgPool) {
        let small = pool_to_hold(&pool);
        let rooms = patient_rooms();
        let (_, mut client, task) = connect_player(&small, &rooms, &many()).await;
        let mut other = rooms.join(Lang::Pt);
        heard_after(&mut client, None).await;

        let held = small.acquire().await.unwrap();
        send_msg(&mut client, &say("good night")).await;
        send_msg(&mut client, &say("bye")).await;
        assert_eq!(heard_after(&mut client, None).await, []);
        client.close(None).await.unwrap();
        // The answer to the close: the server has seen the player leave.
        let seen = async {
            while !matches!(
                client.next().await,
                Some(Ok(tungstenite::Message::Close(_)))
            ) {}
        };
        tokio::time::timeout(LIMIT, seen).await.unwrap();
        drop(held);
        task.await.unwrap();

        // The room answers in order: past this it has heard everything.
        other.identify(other.id).await;
        assert_eq!(said_so_far(&mut other), ["good night", "bye"]);
        assert_eq!(stored_texts(&pool).await, ["good night", "bye"]);
        small.close().await;
    }

    /// Lets `session` store a message by hand: the database's answer comes when
    /// the test sends it, `None` for one that a sanction keeps out.
    type ByHand = oneshot::Sender<Result<Option<(Stored, ChatText)>, sqlx::Error>>;

    fn store_by_hand(session: &mut Session) -> ByHand {
        let spot = Spot::Room(session.member.room().clone());
        store_by_hand_at(session, spot)
    }

    /// [`store_by_hand`], for a line said at `spot`.
    fn store_by_hand_at(session: &mut Session, spot: Spot) -> ByHand {
        let (answer, answered) = oneshot::channel();
        session.lines.storing = Some(Storing {
            spot,
            task: tokio::spawn(async { answered.await.unwrap() }),
        });
        answer
    }

    /// The answer about a message that is stored.
    fn stored(text: &str) -> Result<Option<(Stored, ChatText)>, sqlx::Error> {
        let stored = Stored {
            id: MessageId(1),
            at: 0,
        };
        Ok(Some((stored, ChatText::parse(text).unwrap())))
    }

    /// A session of `account` whose player has left: nothing can be sent.
    async fn left_behind(rooms: &Arc<Rooms>, pool: &PgPool, account: i64) -> Session {
        let (name, look) = ("Ana".to_string(), crate::guest::look());
        let seat = rooms.take_seat(account);
        let member = rooms.join_as(Lang::Pt, name, look, Some(seat), HashSet::new());
        let (socket, _client) = socket_pair().await;
        let mut session = session(socket, Arc::clone(rooms), member);
        session.chat = chat_of(tokio::time::Instant::now(), None, None);
        let writer = session.chat.writer.as_mut().unwrap();
        (writer.account, writer.pool, writer.needs_lesson) = (account, pool.clone(), false);
        // Nothing can be sent after the Close frame.
        session.close(close_code::NORMAL, "bye").await;
        session
    }

    /// Puts a message behind the one being stored.
    fn say_behind(session: &mut Session, text: &str) {
        session.lines.waiting.push_back(Line {
            spot: Spot::Room(session.member.room().clone()),
            text: ChatText::parse(text).unwrap(),
        });
    }

    /// The first of two messages fails after the player left, and they cannot
    /// be told. The second is stored and heard all the same, whether the
    /// failure is what the connection ended on or came later.
    #[sqlx::test]
    async fn a_failed_last_message_does_not_stop_the_next(pool: PgPool) {
        let rooms = patient_rooms();
        let mut other = rooms.join(Lang::Pt);
        for (ends_the_loop, text) in [(true, "one"), (false, "two")] {
            let account = new_account(&pool).await;
            let mut session = left_behind(&rooms, &pool, account).await;
            let answer = store_by_hand(&mut session);
            say_behind(&mut session, text);
            answer.send(Err(sqlx::Error::WorkerCrashed)).unwrap();
            if ends_the_loop {
                let answer = session.lines.next().await;
                let next = session.on_stored(answer).await;
                assert!(matches!(next, Next::Close), "the refusal was not sent");
            }
            session.finish_lines().await;
            other.identify(other.id).await;
            assert_eq!(said_so_far(&mut other), [text]);
        }
        assert_eq!(stored_texts(&pool).await, ["one", "two"]);
    }

    /// A sanction keeps out the first message of a player who left. Nobody is
    /// there to be told which, so the connection does not read it: it ends
    /// although the database has no connection to give, and the ones behind it
    /// are not stored.
    #[sqlx::test]
    async fn a_sanction_found_after_the_player_left_ends_the_row(pool: PgPool) {
        let small = pool_to_hold(&pool);
        let account = new_account(&small).await;
        let mut session = left_behind(&patient_rooms(), &small, account).await;
        let answer = store_by_hand(&mut session);
        say_behind(&mut session, "two");
        let held = small.acquire().await.unwrap();
        answer.send(Ok(None)).unwrap();
        tokio::time::timeout(LIMIT, session.finish_lines())
            .await
            .expect("it reads nothing");
        assert_eq!(session.lines.len(), 1);
        assert_eq!(session.chat.counts.not_sent, 1);
        drop(held);
        drop(session);
        assert_eq!(count_of(&pool, "messages").await, 0);
        small.close().await;
    }

    /// A player leaves with messages on their way, and the account comes in
    /// again. The old connection gives up the rest at once, although the
    /// database has not answered about the first one yet.
    #[sqlx::test]
    async fn a_player_who_is_back_ends_the_row_of_the_old_connection(pool: PgPool) {
        let rooms = patient_rooms();
        let account = new_account(&pool).await;
        let mut session = left_behind(&rooms, &pool, account).await;
        let answer = store_by_hand(&mut session);
        say_behind(&mut session, "two");
        // Polled in this order, so the row is waited for when they come back.
        let (ended, _seat) = tokio::join!(
            biased;
            tokio::time::timeout(LIMIT, session.finish_lines()),
            async { rooms.take_seat(account) },
        );
        ended.expect("it does not wait for the message");
        assert_eq!(session.lines.len(), 2);
        answer.send(stored("one")).unwrap();
        drop(session);
        assert_eq!(count_of(&pool, "messages").await, 0);
    }

    /// While the last message of a player who left is being stored, the room
    /// goes on talking to them. It must not take them for too slow, or nobody
    /// would hear that message.
    #[tokio::test]
    async fn a_busy_room_hears_the_last_message_of_a_player_who_left() {
        let rooms = Arc::new(Rooms::new(Settings {
            outbox: 8,
            last_lines: 2 * LIMIT,
            ..Settings::default()
        }));
        let mut other = rooms.join(Lang::Pt);
        let (socket, _client) = socket_pair().await;
        let mut session = session(socket, Arc::clone(&rooms), rooms.join(Lang::Pt));
        let answer = store_by_hand(&mut session);
        let busy = async {
            for id in 0..20 {
                other.send(Command::Say {
                    id: other.id,
                    msg: MessageId(id),
                    text: "blah".to_string(),
                    at: 0,
                });
                // The room answers in order, so it has sent it by then.
                other.identify(other.id).await;
                assert_eq!(said_so_far(&mut other), ["blah"]);
            }
            answer.send(stored("bye")).unwrap();
        };
        // Book ch. 17 (`join!`): both run in this one task, in turns.
        tokio::join!(session.finish_lines(), busy);
        other.identify(other.id).await;
        assert_eq!(said_so_far(&mut other), ["bye"]);
    }

    /// Puts `link` in the circle of a made-up lesson.
    fn enter_circle(link: &mut CircleLink, master: &str, id: PlayerId, chapter: u8) {
        let view = lambdaria_shared::protocol::CircleMember {
            id,
            name: "Ana".to_string(),
            look: crate::guest::look(),
            chapter: Some(chapter),
            help: None,
        };
        let master = lambdaria_shared::protocol::MasterId::new(master).unwrap();
        link.join(Lang::Pt, master, view, Who::Guest(id), HashSet::new());
    }

    /// A line for a lesson circle is for that circle. A player who left it,
    /// or is in another by the time it is stored, is told it was not sent.
    #[tokio::test]
    async fn a_lesson_line_stays_behind_when_its_circle_is_left() {
        for next in [None, Some("glass-kites")] {
            let rooms = Arc::new(Rooms::new(Settings::default()));
            let (socket, mut client) = socket_pair().await;
            let mut session = session(socket, Arc::clone(&rooms), rooms.join(Lang::Pt));
            let id = session.member.id;
            enter_circle(&mut session.circle, "paper-boats", id, 1);
            let spot = Spot::Circle(session.circle.name().unwrap());
            let answer = store_by_hand_at(&mut session, spot);
            match next {
                Some(master) => enter_circle(&mut session.circle, master, id, 1),
                None => session.circle.leave(),
            }
            answer.send(stored("late")).unwrap();
            let answer = session.lines.next().await;
            session.on_stored(answer).await;
            assert_eq!(session.chat.counts.sent, 0, "{next:?}");
            assert_eq!(
                next_answer(&mut client).await,
                refused(ChatRefusal::NotSent)
            );
        }
    }

    /// While the last lesson line of a player who left is being stored, the
    /// circle goes on talking to them. It must not take them for too slow,
    /// or nobody would hear that line.
    #[tokio::test]
    async fn a_busy_circle_hears_the_last_line_of_a_player_who_left() {
        let rooms = Arc::new(Rooms::new(Settings {
            last_lines: 2 * LIMIT,
            ..Settings::default()
        }));
        let (socket, _client) = socket_pair().await;
        let mut session = session(socket, Arc::clone(&rooms), rooms.join(Lang::Pt));
        let id = session.member.id;
        enter_circle(&mut session.circle, "paper-boats", id, 1);
        let mut other = CircleLink::new(rooms.circles(), rooms.settings());
        let other_id = PlayerId(u32::MAX);
        enter_circle(&mut other, "paper-boats", other_id, 1);
        let spot = Spot::Circle(session.circle.name().unwrap());
        let answer = store_by_hand_at(&mut session, spot);
        let busy = async {
            let first = other.next().await;
            assert!(matches!(first, ServerMsg::Circle { .. }), "{first:?}");
            // Twice what the circle holds for one member.
            for i in 0..64 {
                let chapter = if i % 2 == 0 { 2 } else { 1 };
                enter_circle(&mut other, "paper-boats", other_id, chapter);
                let msg = other.next().await;
                assert!(matches!(msg, ServerMsg::CircleMoved { .. }), "{msg:?}");
            }
            answer.send(stored("bye")).unwrap();
        };
        // Book ch. 17 (`join!`): both run in this one task, in turns.
        tokio::join!(session.finish_lines(), busy);
        let heard = tokio::time::timeout(LIMIT, other.next()).await.unwrap();
        assert!(
            matches!(&heard, ServerMsg::CircleSaid { text, .. } if text == "bye"),
            "{heard:?}"
        );
    }

    /// The connection stays in its circle after the player left only for a
    /// lesson line, whether it is being stored or still waits its turn.
    #[tokio::test]
    async fn only_a_lesson_line_on_its_way_keeps_the_circle() {
        let rooms = Arc::new(Rooms::new(Settings::default()));
        let room = Spot::Room(rooms.join(Lang::Pt).room().clone());
        let mut link = CircleLink::new(rooms.circles(), rooms.settings());
        enter_circle(&mut link, "paper-boats", PlayerId(1), 1);
        let circle = Spot::Circle(link.name().unwrap());
        let line = |spot: &Spot| Line {
            spot: spot.clone(),
            text: ChatText::parse("hi").unwrap(),
        };
        let mut lines = Lines::new(3);
        lines.storing = Some(Storing {
            spot: room.clone(),
            // Book ch. 17 (futures): a task that never ends.
            task: tokio::spawn(std::future::pending()),
        });
        assert!(!lines.has_circle_line());
        lines.waiting.push_back(line(&room));
        assert!(!lines.has_circle_line());
        lines.waiting.push_back(line(&circle));
        assert!(lines.has_circle_line());
    }

    /// Walks `member` to `to` and waits until they stand there.
    async fn walk(member: &mut Membership, to: TilePos) {
        member.send(Command::MoveTo { id: member.id, to });
        let path = loop {
            match member.outbox.recv().await.expect("still in the room") {
                ServerMsg::Walk { id, path } if id == member.id => break path,
                _ => {}
            }
        };
        assert_eq!(path.last(), Some(&to));
        // As if every step were a diagonal one: long enough for any path.
        let step = Duration::from_millis(lambdaria_shared::protocol::DIAGONAL_STEP_MS);
        tokio::time::sleep(step * path.len() as u32).await;
    }

    /// A message is for the room it was said in (ADR 025). A sail while it is
    /// being stored leaves it behind; a player who is back in that room by
    /// then is heard there, as if they had never left.
    #[tokio::test]
    async fn a_sail_leaves_a_message_behind_unless_the_player_is_back() {
        const PLAZA_DOCK: TilePos = TilePos { x: 20, y: 36 };
        const ISLAND_DOCK: TilePos = TilePos { x: 24, y: 33 };
        let rooms = Arc::new(Rooms::new(Settings::default()));
        let mut plaza = rooms.join(Lang::Pt);
        let (socket, mut client) = socket_pair().await;
        let mut session = session(socket, Arc::clone(&rooms), rooms.join(Lang::Pt));
        walk(&mut session.member, PLAZA_DOCK).await;

        let said_in_the_plaza = store_by_hand(&mut session);
        let island = || Place::Island(IslandRef::try_from("java/jvm".to_string()).unwrap());
        // Without a catalog `on_sail` lets nobody go to an island, only back.
        assert!(session.member.sail(island()).await);
        walk(&mut session.member, ISLAND_DOCK).await;
        assert!(matches!(
            session.on_sail(Place::Plaza).await,
            Next::Continue
        ));
        said_in_the_plaza.send(stored("back")).unwrap();
        let answer = session.lines.next().await;
        session.on_stored(answer).await;
        plaza.identify(plaza.id).await;
        assert_eq!(said_so_far(&mut plaza), ["back"]);

        assert!(session.member.sail(island()).await);
        walk(&mut session.member, ISLAND_DOCK).await;
        let said_on_the_island = store_by_hand(&mut session);
        assert!(matches!(
            session.on_sail(Place::Plaza).await,
            Next::Continue
        ));
        said_on_the_island.send(stored("behind")).unwrap();
        let answer = session.lines.next().await;
        session.on_stored(answer).await;
        assert_eq!(
            next_answer(&mut client).await,
            refused(ChatRefusal::NotSent)
        );
        plaza.identify(plaza.id).await;
        assert_eq!(said_so_far(&mut plaza), [""; 0]);
    }

    /// With the database stuck, a player who left does not stay in the room
    /// until it answers, and nobody hears what was waiting.
    #[sqlx::test]
    async fn a_player_who_left_does_not_wait_for_the_database(pool: PgPool) {
        let small = pool_to_hold(&pool);
        let rooms = strict_rooms();
        let (_, mut client, task) = connect_player(&small, &rooms, &many()).await;
        let mut other = rooms.join(Lang::Pt);
        heard_after(&mut client, None).await;

        let held = small.acquire().await.unwrap();
        send_msg(&mut client, &say("one")).await;
        send_msg(&mut client, &say("two")).await;
        assert_eq!(heard_after(&mut client, None).await, []);
        drop(client);
        // The message being stored waits far longer than this.
        tokio::time::timeout(LIMIT, task)
            .await
            .expect("the connection ends")
            .unwrap();
        drop(held);
        other.identify(other.id).await;
        assert_eq!(said_so_far(&mut other), [""; 0]);
        small.close().await;
    }

    /// The task that stores a message panics: that is an error like any
    /// other, and the next message may go.
    #[tokio::test]
    async fn a_store_that_panics_is_an_error() {
        let mut lines = Lines::new(1);
        let rooms = Arc::new(Rooms::new(Settings::default()));
        lines.storing = Some(Storing {
            spot: Spot::Room(rooms.join(Lang::Pt).room().clone()),
            task: tokio::spawn(async { panic!("a panic of the test") }),
        });
        let answer = lines.next().await;
        assert!(matches!(answer.stored, Err(sqlx::Error::WorkerCrashed)));
        assert_eq!(lines.len(), 0);
    }

    /// A newer connection of the account takes over while a message is being
    /// stored: the old one ends at once, and does not wait for the database.
    #[sqlx::test]
    async fn a_takeover_does_not_wait_for_a_message(pool: PgPool) {
        let small = pool_to_hold(&pool);
        let rooms = strict_rooms();
        let (account, mut client, task) = connect_player(&small, &rooms, &many()).await;
        let mut other = rooms.join(Lang::Pt);
        heard_after(&mut client, None).await;

        let held = small.acquire().await.unwrap();
        send_msg(&mut client, &say("one")).await;
        assert_eq!(heard_after(&mut client, None).await, []);
        let _seat = rooms.take_seat(account);
        assert_eq!(next_close(&mut client).await, CLOSE_NO_RECONNECT);
        assert_eq!(count_of(&pool, "messages").await, 0, "not waited for");
        drop(client);
        task.await.unwrap();
        drop(held);
        other.identify(other.id).await;
        assert_eq!(said_so_far(&mut other), [""; 0]);
        small.close().await;
    }

    /// The next list of hidden players.
    async fn next_hidden(client: &mut Client) -> Vec<PlayerId> {
        loop {
            if let ServerMsg::Hidden { ids } = next_msg(client).await {
                return ids;
            }
        }
    }

    /// Reads until the list of hidden players is `expected`.
    async fn until_hidden(client: &mut Client, expected: &[PlayerId]) {
        let listed = async { while next_hidden(client).await != expected {} };
        tokio::time::timeout(LIMIT, listed)
            .await
            .unwrap_or_else(|_| panic!("not told that {expected:?} is the list now"));
    }

    /// Makes a commit with this `change`, such as `INSERT ON blocks`, end only
    /// after the server gave up on it.
    async fn slow_commit(pool: &PgPool, change: &str) {
        // A deferred trigger runs during the commit.
        let trigger = format!(
            "CREATE CONSTRAINT TRIGGER wait AFTER {change}
             DEFERRABLE INITIALLY DEFERRED FOR EACH ROW EXECUTE FUNCTION wait()"
        );
        for sql in [
            "CREATE FUNCTION wait() RETURNS trigger LANGUAGE plpgsql
             AS $$ BEGIN PERFORM pg_sleep(8); RETURN NULL; END $$",
            &trigger,
        ] {
            sqlx::query(sqlx::AssertSqlSafe(sql))
                .execute(pool)
                .await
                .unwrap();
        }
    }

    /// Two players who hear about each other's blocks, as on a server: first
    /// the one with the id 1, then the one with the id 2.
    async fn connect_two(
        pool: &PgPool,
        rooms: &Arc<Rooms>,
    ) -> [(Client, tokio::task::JoinHandle<()>); 2] {
        let watchers = Arc::default();
        let mut players = Vec::new();
        for _ in 0..2 {
            let account = new_account(pool).await;
            let (mut client, task) =
                start_watched(pool, rooms, &many(), &watchers, account, None).await;
            assert_eq!(next_hidden(&mut client).await, []);
            players.push((client, task));
        }
        // Book ch. 9 (`unwrap`): an array of two, or a panic.
        players.try_into().ok().unwrap()
    }

    /// Board row 965: a block that the database refused is no news to the
    /// player it was about, who keeps playing although `blocks` cannot be
    /// read.
    #[sqlx::test]
    async fn a_block_that_failed_does_not_drop_its_target(pool: PgPool) {
        let rooms = strict_rooms();
        let [(mut them, their_task), (mut client, task)] = connect_two(&pool, &rooms).await;
        let held = hold_table(&pool, "blocks").await;
        send_msg(&mut client, &ClientMsg::Block { id: PlayerId(1) }).await;
        // The one who asked cannot know what holds, so their connection ends.
        assert_eq!(next_close(&mut client).await, close_code::ERROR);
        // This panics if the server closes.
        let heard = heard_after(&mut them, None).await;
        let error = heard.iter().any(|m| matches!(m, ServerMsg::Error { .. }));
        assert!(!error, "{heard:?}");
        held.rollback().await.unwrap();
        assert_eq!(count_of(&pool, "blocks").await, 0);
        drop((them, client));
        task.await.unwrap();
        their_task.await.unwrap();
    }

    /// Board row 965: a block whose commit ends after the server gave up on
    /// it. Both players are told once it holds.
    #[sqlx::test]
    async fn a_block_stored_late_reaches_both_players(pool: PgPool) {
        slow_commit(&pool, "INSERT ON blocks").await;
        let rooms = strict_rooms();
        let [(mut them, their_task), (mut client, task)] = connect_two(&pool, &rooms).await;
        send_msg(&mut client, &ClientMsg::Block { id: PlayerId(1) }).await;
        until_hidden(&mut client, &[PlayerId(1)]).await;
        until_hidden(&mut them, &[PlayerId(2)]).await;
        drop((them, client));
        task.await.unwrap();
        their_task.await.unwrap();
    }

    /// The same with an unblock: it holds once the row is gone, and then both
    /// players hear each other again.
    #[sqlx::test]
    async fn an_unblock_stored_late_reaches_both_players(pool: PgPool) {
        slow_commit(&pool, "DELETE ON blocks").await;
        let rooms = strict_rooms();
        let [(mut them, their_task), (mut client, task)] = connect_two(&pool, &rooms).await;
        send_msg(&mut client, &ClientMsg::Block { id: PlayerId(1) }).await;
        until_hidden(&mut client, &[PlayerId(1)]).await;
        until_hidden(&mut them, &[PlayerId(2)]).await;
        send_msg(&mut client, &ClientMsg::Unblock { id: PlayerId(1) }).await;
        until_hidden(&mut client, &[]).await;
        until_hidden(&mut them, &[]).await;
        drop((them, client));
        task.await.unwrap();
        their_task.await.unwrap();
    }

    /// The same with an unmute, which is news only to the player who asked.
    #[sqlx::test]
    async fn an_unmute_stored_late_reaches_the_player_who_asked(pool: PgPool) {
        slow_commit(&pool, "DELETE ON mutes").await;
        let rooms = strict_rooms();
        let [(them, their_task), (mut client, task)] = connect_two(&pool, &rooms).await;
        send_msg(&mut client, &ClientMsg::Mute { id: PlayerId(1) }).await;
        until_hidden(&mut client, &[PlayerId(1)]).await;
        send_msg(&mut client, &ClientMsg::Unmute { id: PlayerId(1) }).await;
        until_hidden(&mut client, &[]).await;
        drop((them, client));
        task.await.unwrap();
        their_task.await.unwrap();
    }

    /// Runs `work` while `table` is locked, on a pool of one connection. It
    /// must end by itself, as an error of the database, and give the
    /// connection back as it was, with nothing of the time limit left on it.
    // Book ch. 13 (closures): `AsyncFnOnce` is a closure that may `.await`.
    // `T` and `E` are generic (ch. 10), so one helper serves every query.
    async fn stopped_by_a_lock<T, E: std::fmt::Debug>(
        pool: &PgPool,
        table: &str,
        work: impl AsyncFnOnce(&PgPool) -> Result<T, E>,
    ) {
        let small = pool_of_one(pool);
        let first = connection(&small).await;
        let held = hold_table(pool, table).await;
        let ended = tokio::time::timeout(LIMIT, work(&small)).await;
        let Err(error) = ended.expect("it does not wait for the lock") else {
            panic!("a success with {table} locked");
        };
        // `query_canceled`: PostgreSQL itself ended the statement.
        let error = format!("{error:?}");
        assert!(error.contains("57014"), "{error}");
        assert_eq!(connection(&small).await, first);
        held.rollback().await.unwrap();
        small.close().await;
    }

    async fn count_of(pool: &PgPool, table: &str) -> i64 {
        let sql = format!("SELECT count(*) FROM {table}");
        sqlx::query_scalar(sqlx::AssertSqlSafe(sql))
            .fetch_one(pool)
            .await
            .unwrap()
    }

    /// A chapter that finishes its master, saved with its first review.
    async fn finish_master(pool: &PgPool, account: i64) -> Result<(), sqlx::Error> {
        let done = ChapterProgress {
            required_done: 1,
            extra_done: false,
        };
        let first = progress::FirstReview {
            now: 1_000,
            day: Duration::from_secs(1),
        };
        let master = MasterId::new("known").unwrap();
        progress::save_chapters(pool, account, &master, done, Some(first)).await
    }

    /// The review is the second thing it writes: the chapter must not stay
    /// without it.
    #[sqlx::test]
    async fn saving_a_chapter_ends_under_a_lock(pool: PgPool) {
        let account = new_account(&pool).await;
        stopped_by_a_lock(&pool, "reviews", async |small| {
            finish_master(small, account).await
        })
        .await;
        assert_eq!(count_of(&pool, "progress_chapters").await, 0);
        finish_master(&pool, account).await.unwrap();
        assert_eq!(count_of(&pool, "progress_chapters").await, 1);
        assert_eq!(count_of(&pool, "reviews").await, 1);
    }

    #[sqlx::test]
    async fn asking_for_a_due_review_ends_under_a_lock(pool: PgPool) {
        let account = new_account(&pool).await;
        let master = MasterId::new("known").unwrap();
        stopped_by_a_lock(&pool, "reviews", async |small| {
            progress::due_step(small, account, &master, 1_000).await
        })
        .await;
    }

    #[sqlx::test]
    async fn saving_a_review_ends_under_a_lock(pool: PgPool) {
        let account = new_account(&pool).await;
        finish_master(&pool, account).await.unwrap();
        let master = MasterId::new("known").unwrap();
        let update = progress::ReviewUpdate {
            step: 1,
            due_in_days: 3,
            needs_review: false,
        };
        let day = Duration::from_secs(1);
        // Long after the first review was due.
        let now = 1_000_000;
        stopped_by_a_lock(&pool, "reviews", async |small| {
            progress::save_review(small, account, &master, update, now, day).await
        })
        .await;
        let step = progress::due_step(&pool, account, &master, now).await;
        assert_eq!(step.unwrap(), Some(0), "still due, as it was");
        let saved = progress::save_review(&pool, account, &master, update, now, day).await;
        assert!(saved.unwrap());
    }

    #[sqlx::test]
    async fn saving_a_victory_ends_under_a_lock(pool: PgPool) {
        let account = new_account(&pool).await;
        let boss = BossId::new("known").unwrap();
        stopped_by_a_lock(&pool, "boss_victories", async |small| {
            progress::save_victory(small, account, &boss).await
        })
        .await;
        assert_eq!(count_of(&pool, "boss_victories").await, 0);
    }

    #[sqlx::test]
    async fn changing_the_track_ends_under_a_lock(pool: PgPool) {
        let account = new_account(&pool).await;
        stopped_by_a_lock(&pool, "accounts", async |small| {
            auth::set_track(small, account, Track::Rust).await
        })
        .await;
        let track: Option<String> = sqlx::query_scalar("SELECT track FROM accounts")
            .fetch_one(&pool)
            .await
            .unwrap();
        assert_eq!(track, None);
    }

    #[sqlx::test]
    async fn muting_and_blocking_end_under_a_lock(pool: PgPool) {
        let (by, of) = (new_account(&pool).await, new_account(&pool).await);
        for (change, table) in [(Change::Mute, "mutes"), (Change::Block, "blocks")] {
            stopped_by_a_lock(&pool, table, async |small| {
                safety::apply(small, change, by, of).await
            })
            .await;
            assert_eq!(count_of(&pool, table).await, 0);
        }
    }

    /// A mute that ends in an error may be stored all the same, when only the
    /// answer of its commit was lost. So the list is read again, and it tells
    /// the player what holds: here the mute is stored.
    #[sqlx::test]
    async fn a_mute_that_fails_reads_the_list_again(pool: PgPool) {
        let rooms = Arc::new(Rooms::new(Settings {
            sanctions_check: Duration::from_secs(3_600),
            ..Settings::default()
        }));
        let buckets = Arc::new(ChatBuckets::new(5, Duration::from_secs(10)));
        // The ids of a server's players count from 1.
        let them = PlayerId(1);
        let (of, other, other_task) = connect_player(&pool, &rooms, &buckets).await;
        let (by, mut client, task) = connect_player(&pool, &rooms, &buckets).await;
        heard_after(&mut client, None).await;
        sqlx::query("INSERT INTO mutes (muter_id, muted_id) VALUES ($1, $2)")
            .bind(by)
            .bind(of)
            .execute(&pool)
            .await
            .unwrap();
        // Writes wait for this lock, reads do not.
        let mut held = pool.begin().await.unwrap();
        sqlx::query("LOCK TABLE mutes IN SHARE MODE")
            .execute(&mut *held)
            .await
            .unwrap();

        let report = ClientMsg::Report {
            id: them,
            msg: None,
            category: None,
            details: None,
            also_mute: true,
        };
        for ask in [ClientMsg::Mute { id: them }, report] {
            let mut heard = heard_after(&mut client, Some(ask)).await;
            let list = async {
                loop {
                    if let Some(ServerMsg::Hidden { ids }) = heard.pop() {
                        return ids;
                    }
                    if heard.is_empty() {
                        heard.push(next_msg(&mut client).await);
                    }
                }
            };
            let ids = tokio::time::timeout(LIMIT, list).await;
            assert_eq!(ids.expect("the list is read again"), [them]);
        }
        held.rollback().await.unwrap();
        drop((other, client));
        task.await.unwrap();
        other_task.await.unwrap();
    }

    /// The player leaves before the answer. What they asked for holds all the
    /// same: the report is stored, and the mute after it.
    #[sqlx::test]
    async fn also_mute_is_stored_when_nobody_reads_the_answer(pool: PgPool) {
        let (by, of) = (new_account(&pool).await, new_account(&pool).await);
        let rooms = Arc::new(Rooms::new(Settings::default()));
        let join = |account| {
            let (name, seat) = ("x".to_string(), rooms.take_seat(account));
            let look = crate::guest::look();
            rooms.join_as(Lang::Pt, name, look, Some(seat), HashSet::new())
        };
        let (member, them) = (join(by), join(of));
        let (socket, _client) = socket_pair().await;
        let mut session = session(socket, Arc::clone(&rooms), member);
        session.chat = chat_of(tokio::time::Instant::now(), None, None);
        let writer = session.chat.writer.as_mut().unwrap();
        (writer.account, writer.pool) = (by, pool.clone());
        // Nothing can be sent after the Close frame.
        session.close(close_code::NORMAL, "bye").await;

        let next = session.on_report(them.id, None, None, None, true).await;
        assert!(matches!(next, Next::Close), "the answer was not sent");
        assert_eq!(count_of(&pool, "reports").await, 1);
        assert_eq!(count_of(&pool, "mutes").await, 1);
    }

    /// The copy of the messages is the last thing a report writes: the report
    /// must not stay without it.
    #[sqlx::test]
    async fn a_report_ends_under_a_lock(pool: PgPool) {
        let (reporter, reported) = (new_account(&pool).await, new_account(&pool).await);
        let new = safety::NewReport {
            reporter,
            reported,
            room: "village-1",
            msg: None,
            category: None,
            details: None,
        };
        stopped_by_a_lock(&pool, "report_messages", async |small| {
            safety::report(small, &new).await
        })
        .await;
        assert_eq!(count_of(&pool, "reports").await, 0);
        safety::report(&pool, &new).await.unwrap();
        assert_eq!(count_of(&pool, "reports").await, 1);
    }

    /// The answer says that it failed, never that it is stored, and nothing
    /// is: a retry goes through.
    #[sqlx::test]
    async fn a_question_report_ends_under_a_lock(pool: PgPool) {
        let account = new_account(&pool).await;
        let judged = JudgedQuestion {
            served: study::Served {
                place: QuestionPlace::Chapter,
                source: "round-trip-time".to_string(),
                question: QuestionId::new("c1-q1").unwrap(),
                variant: None,
                lang: ContentLang::Pt,
            },
            quiz_digest: "d".to_string(),
        };
        let report = async |pool: &PgPool| {
            questions::report(pool, account, &judged, QuestionCategory::Typo, None).await
        };
        stopped_by_a_lock(&pool, "question_reports", async |small| report(small).await).await;
        assert_eq!(count_of(&pool, "question_reports").await, 0);
        report(&pool).await.unwrap();
        assert_eq!(count_of(&pool, "question_reports").await, 1);
    }

    /// The first load of the receipts key. Those who wait for the load of
    /// another connection do not each start one of their own when it fails:
    /// one after the other, eight would take sixteen seconds. The next call
    /// tries again.
    #[sqlx::test]
    async fn everyone_who_waits_for_the_receipts_key_ends_under_a_lock(pool: PgPool) {
        let small = pool_of_one(&pool);
        let first = connection(&small).await;
        let keys = Arc::new(KeyStore::new(Some(small.clone())));
        let held = hold_table(&pool, "server_keys").await;
        // Book ch. 16 (Arc): every task has a pointer of its own to the store.
        let mut callers = tokio::task::JoinSet::new();
        for _ in 0..8 {
            let keys = Arc::clone(&keys);
            callers.spawn(async move { keys.get().await.is_some() });
        }
        let found = tokio::time::timeout(Duration::from_secs(10), callers.join_all()).await;
        assert_eq!(found.expect("they do not queue"), [false; 8]);
        assert_eq!(connection(&small).await, first);
        held.rollback().await.unwrap();
        assert_eq!(count_of(&pool, "server_keys").await, 0);

        assert!(keys.get().await.is_some(), "tried again");
        small.close().await;
    }

    /// The read that follows a change of the progress, inside the loop: under a
    /// lock it ends, and the copy the connection has stays as it was.
    #[sqlx::test]
    async fn a_progress_reload_under_a_lock_keeps_the_old_copy(pool: PgPool) {
        let small = pool_of_one(&pool);
        let first = connection(&small).await;
        let rooms = Arc::new(Rooms::new(Settings::default()));
        let (socket, _client) = socket_pair().await;
        let member = rooms.join(Lang::Pt);
        let mut session = session(socket, Arc::clone(&rooms), member);
        session.chat = chat_of(tokio::time::Instant::now(), None, None);
        session.chat.writer.as_mut().unwrap().pool = small.clone();
        let known = ProgressView {
            reviews_due: vec![MasterId::new("known").unwrap()],
            ..ProgressView::default()
        };
        session.progress = Some(known.clone());

        let held = hold_table(&pool, "reviews").await;
        tokio::time::timeout(LIMIT, session.reload_progress())
            .await
            .expect("the progress is given up");
        assert_eq!(session.progress, Some(known));
        assert_eq!(connection(&small).await, first);
        held.rollback().await.unwrap();

        // Without a lock it reads what is stored: nothing.
        session.reload_progress().await;
        assert_eq!(session.progress, Some(ProgressView::default()));
        drop(session);
        small.close().await;
    }

    /// A check still waiting for its turn when its connection ends goes away
    /// at once: it does not wait on, and never asks the database.
    #[sqlx::test]
    async fn a_waiting_check_ends_with_its_connection(pool: PgPool) {
        let small = pool_of(&pool, 1);
        let checker = checker(&small);
        let turns = Arc::clone(&checker.turns);
        let all = u32::try_from(CHECKS_AT_ONCE).unwrap();
        let taken = Arc::clone(&turns).try_acquire_many_owned(all).unwrap();
        // Whoever may still ask for a turn has a pointer to `turns`.
        let without_check = Arc::strong_count(&turns) - 1;
        // Boxed, not `pin!`: so `drop` ends it here, as `handle` does.
        let mut check = Box::pin(next_standing(Some(checker), Duration::from_millis(1)));
        let asked = async {
            while Arc::strong_count(&turns) <= without_check + 1 {
                tokio::time::sleep(Duration::from_millis(1)).await;
            }
        };
        tokio::select! {
            standing = &mut check => panic!("{standing:?}"),
            asked = tokio::time::timeout(LIMIT, asked) => asked.expect("it asks for a turn"),
        }
        drop(check);
        let gone = async {
            while Arc::strong_count(&turns) > without_check {
                tokio::time::sleep(Duration::from_millis(1)).await;
            }
        };
        let gone = tokio::time::timeout(LIMIT, gone).await;
        assert!(gone.is_ok(), "the check waits on without its connection");
        drop(taken);
        assert_eq!(turns.available_permits(), CHECKS_AT_ONCE);
        assert_eq!(small.size(), 0, "it asked the database");
    }

    /// PostgreSQL ends a read that hangs, also while nobody asks the check
    /// for its answer: the same connection is free again although the lock is
    /// still held, without the check's time limit, and the next check works.
    #[sqlx::test]
    async fn a_check_that_hangs_gives_its_connection_back(pool: PgPool) {
        // Not `pool_of`: this one keeps a connection that comes back, and so
        // waits for its last query, as the server's pool does.
        let small = sqlx::postgres::PgPoolOptions::new()
            .max_connections(1)
            .acquire_timeout(Duration::from_secs(5))
            .connect_lazy_with(pool.connect_options().as_ref().clone());
        // Which connection it is, and the time limit of its queries.
        const CONNECTION: &str = "SELECT pg_backend_pid(), current_setting('statement_timeout')";
        let before: (i32, String) = sqlx::query_as(CONNECTION).fetch_one(&small).await.unwrap();
        let check = next_standing(Some(checker(&small)), Duration::from_millis(1));
        let standing = tokio::time::timeout(LIMIT, check).await;
        assert_eq!(standing, Ok(Standing::Allowed { mute: None }));
        let after: (i32, String) = sqlx::query_as(CONNECTION).fetch_one(&small).await.unwrap();
        assert_eq!(after, before, "after a check that worked");

        let held = hold_sanctions(&pool).await;
        let check = next_standing(Some(checker(&small)), Duration::from_millis(1));
        tokio::pin!(check);
        tokio::select! {
            standing = &mut check => panic!("{standing:?}"),
            () = until_waiting(&pool, 1) => {}
        }
        // From here on nothing polls `check`, as when a handler is busy.
        let after = sqlx::query_as::<_, (i32, String)>(CONNECTION)
            .fetch_one(&small)
            .await;
        assert_eq!(after.expect("the check kept its connection"), before);
        held.rollback().await.unwrap();
        let standing = tokio::time::timeout(LIMIT, check).await;
        assert_eq!(standing, Ok(Standing::Allowed { mute: None }));
        small.close().await;
    }

    /// The network goes silent during a read: the answer never comes, not
    /// even PostgreSQL's own "too long". The check gives that connection up,
    /// and the next one works.
    #[sqlx::test]
    async fn a_check_on_a_dead_network_is_given_up(pool: PgPool) {
        // Between the server and the database: the first connection through
        // it goes silent at the first `send`, and ends when `cut` is dropped.
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let port = listener.local_addr().unwrap().port();
        let options = pool.connect_options().as_ref().clone();
        let database = (options.get_host().to_string(), options.get_port());
        let (cut, silent) = mpsc::channel::<()>(1);
        let network = tokio::spawn(async move {
            let mut silent = Some(silent);
            loop {
                let (mut near, _) = listener.accept().await.unwrap();
                let mut far = tokio::net::TcpStream::connect(&database).await.unwrap();
                let silent = silent.take();
                tokio::spawn(async move {
                    let copy = tokio::io::copy_bidirectional(&mut near, &mut far);
                    let Some(mut silent) = silent else {
                        let _ = copy.await;
                        return;
                    };
                    tokio::select! {
                        _ = copy => {}
                        _ = silent.recv() => { silent.recv().await; }
                    }
                });
            }
        });
        let small = sqlx::postgres::PgPoolOptions::new()
            .max_connections(2)
            .connect_lazy_with(options.host("127.0.0.1").port(port));

        let held = hold_sanctions(&pool).await;
        let check = next_standing(Some(checker(&small)), Duration::from_millis(1));
        tokio::pin!(check);
        tokio::select! {
            standing = &mut check => panic!("{standing:?}"),
            () = until_waiting(&pool, 1) => {}
        }
        cut.send(()).await.unwrap();
        held.rollback().await.unwrap();
        let standing = tokio::time::timeout(LIMIT, check).await;
        assert_eq!(standing, Ok(Standing::Allowed { mute: None }));
        drop(cut);
        small.close().await;
        network.abort();
    }

    /// A read that panics is a failed read: the player stays, and the next
    /// check works.
    #[sqlx::test]
    async fn a_check_that_panics_is_tried_again(pool: PgPool) {
        use std::sync::atomic::{AtomicBool, Ordering};

        let options = pool.connect_options().as_ref().clone();
        let first = Arc::new(AtomicBool::new(true));
        let small = sqlx::postgres::PgPoolOptions::new()
            .max_connections(1)
            .after_connect(move |_conn, _meta| {
                let panics = first.swap(false, Ordering::SeqCst);
                Box::pin(async move {
                    assert!(!panics, "on purpose, for this test");
                    Ok(())
                })
            })
            .connect_lazy_with(options);
        let check = next_standing(Some(checker(&small)), Duration::from_millis(1));
        let standing = tokio::time::timeout(LIMIT, check).await;
        assert_eq!(standing, Ok(Standing::Allowed { mute: None }));
        small.close().await;
    }

    /// The timer fired a hair early: what comes back has almost nothing left,
    /// and still does not end at once.
    #[tokio::test]
    async fn a_hold_with_nothing_left_is_not_asked_again_at_once() {
        let now = tokio::time::Instant::now();
        let hold = Wait::from(ChatHold {
            until: 10,
            left: Duration::from_nanos(1),
        });
        assert!(hold.until >= now + SHORTEST_HOLD);
    }

    /// The client is told `ServerError`, then closed with 1011.
    async fn expect_server_error(
        client: &mut tokio_tungstenite::WebSocketStream<
            tokio_tungstenite::MaybeTlsStream<tokio::net::TcpStream>,
        >,
    ) {
        assert_eq!(
            next_msg(client).await,
            ServerMsg::Error {
                code: ErrorCode::ServerError
            }
        );
        match client.next().await {
            Some(Ok(tungstenite::Message::Close(Some(frame)))) => {
                assert_eq!(u16::from(frame.code), close_code::ERROR);
            }
            other => panic!("expected the close frame, got {other:?}"),
        }
    }

    /// Only the sanctions cannot be read once the connection holds the seat:
    /// not knowing whether the account is banned never lets it in.
    #[sqlx::test]
    async fn failed_sanctions_read_closes_the_join(pool: PgPool) {
        sqlx::query("ALTER TABLE sanctions RENAME TO sanctions_gone")
            .execute(&pool)
            .await
            .unwrap();
        let rooms = Arc::new(Rooms::new(Settings::default()));
        let (socket, mut client) = socket_pair().await;
        let player = Player::Account {
            name: "Ana".to_string(),
            look: crate::guest::look(),
            lang: Lang::Pt,
            track: None,
            requests: Arc::default(),
            writer: Writer {
                account: 7,
                pool,
                mute: None,
                wait: None,
                needs_lesson: false,
            },
        };
        let task = tokio::spawn(handle(
            socket,
            Arc::clone(&rooms),
            Arc::new(ChatBuckets::new(5, Duration::from_secs(10))),
            Arc::default(),
            None,
            Arc::new(KeyStore::new(None)),
            player,
        ));
        let hello = next_msg(&mut client).await;
        assert!(matches!(hello, ServerMsg::Hello { .. }), "{hello:?}");
        expect_server_error(&mut client).await;
        assert!(!rooms.holds_seat(7));
        // Gone before the test ends, so its database can be dropped.
        drop(client);
        task.await.unwrap();
    }

    /// The database refused a message, but the sanction is over by the time
    /// it is read: the sender hears "try again", never a mute with an
    /// invented end.
    #[sqlx::test]
    async fn a_refusal_already_over_asks_to_try_again(pool: PgPool) {
        let rooms = Arc::new(Rooms::new(Settings::default()));
        let (socket, mut client) = socket_pair().await;
        let member = rooms.join(Lang::Pt);
        let mut session = session(socket, Arc::clone(&rooms), member);
        session.chat = chat_of(tokio::time::Instant::now(), None, None);
        let writer = session.chat.writer.as_mut().unwrap();
        writer.needs_lesson = false;
        writer.pool = pool;

        let next = session.refuse_sanctioned().await;
        assert!(matches!(next, Next::Continue));
        assert_eq!(
            next_msg(&mut client).await,
            ServerMsg::ChatRefused {
                reason: ChatRefusal::SlowDown {
                    retry_after_secs: 1
                }
            }
        );
    }

    #[test]
    fn counts_go_out_when_they_change_and_are_looked_at_a_period_later() {
        let mut counts = IslandCounts::default();
        let every = Duration::from_secs(10);
        let now = tokio::time::Instant::now();
        let one = BTreeMap::from([(MasterId::new("paper-boats").unwrap(), 1)]);
        let sent = |counts: &BTreeMap<MasterId, u32>| {
            Some(ServerMsg::StudyCounts {
                counts: counts.clone(),
            })
        };

        // Nobody studies: nothing to say, but the next look is set.
        assert_eq!(counts.check(BTreeMap::new(), now, every), None);
        assert_eq!(counts.due, Some(now + every));
        assert_eq!(counts.check(one.clone(), now, every), sent(&one));
        assert_eq!(counts.check(one.clone(), now + every, every), None);
        assert_eq!(counts.due, Some(now + every + every));
        let none = BTreeMap::new();
        assert_eq!(counts.check(none.clone(), now, every), sent(&none));
    }

    #[test]
    fn counts_are_kept_only_on_an_island() {
        let room = |key, place: Option<&str>| RoomName {
            key,
            n: 1,
            lang: Lang::En,
            place: place.map(|place| IslandRef::try_from(place.to_string()).unwrap()),
        };
        let mut counts = IslandCounts::default();
        counts.entered(&room(RoomKind::Island, Some("java/jvm")));
        assert!(counts.arrived && counts.here.is_some());
        for elsewhere in [
            room(RoomKind::Plaza, None),
            room(RoomKind::Arena, Some("java/jvm")),
        ] {
            counts.due = Some(tokio::time::Instant::now());
            counts.entered(&elsewhere);
            assert!(!counts.arrived && counts.here.is_none() && counts.due.is_none());
        }
    }
}
