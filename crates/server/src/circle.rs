//! Lesson circles (M7 Task 4): the people who have the same master's lesson
//! open in the same language see each other, whatever plaza they are in.
//!
//! One task per open circle holds its members, as a room's task holds its
//! players. Connections talk to it through [`CircleLink`]. A circle never
//! waits for the database or for a room (ADR 010), and it never waits for a
//! member: whoever does not read in time is taken out of the circle, not out
//! of the game.
//!
//! The lesson chat (M7 Task 6) goes through the same task: a line reaches it
//! already checked and stored, and it only relays it.

use std::collections::{BTreeMap, HashMap, HashSet, VecDeque};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant};

use lambdaria_shared::circle::{CIRCLE_CAP, StudyStep};
use lambdaria_shared::protocol::{
    CircleMember, CircleRefusal, Lang, Look, MasterId, MessageId, PlayerId, ServerMsg,
};
use tokio::sync::{mpsc, oneshot};

use crate::Settings;
use crate::help::{HelpBoard, OpenCall};
use crate::limit::{RateLimit, Verdict};
use crate::safety::Who;
use crate::study::Place;

/// Messages a circle holds for one member; one more and the member is out.
const MEMBER_QUEUE: usize = 32;

/// A circle is for one master's lesson in one language.
type Key = (Lang, MasterId);

/// One open circle: its lesson, its number and which opening of that number
/// it is. Chat lines are stored under its [`key`](CircleName::key), as a
/// room's are under the room's.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct CircleName {
    lang: Lang,
    master: MasterId,
    n: u32,
    instance: u64,
}

impl CircleName {
    /// What `messages.room` holds: `lesson:<master>:<lang>:<n>:<instance>`.
    /// The number is used again once its circle closes, and after a restart;
    /// the random `instance` is not, so a report never copies the lines of
    /// an earlier circle.
    pub(crate) fn key(&self) -> String {
        let (master, tag) = (&self.master, self.lang.tag());
        // Book ch. 8 (strings): `{:016x}` writes a number as 16 hex digits.
        format!("lesson:{master}:{tag}:{}:{:016x}", self.n, self.instance)
    }
}

/// Every open circle. A master has more than one when the first is full.
#[derive(Debug, Default)]
pub(crate) struct Circles {
    // Book ch. 16 (Mutex): a plain `std` mutex, as nothing awaits while
    // holding it. The inner map is ordered, so the lowest number with room
    // is found first.
    open: Mutex<HashMap<Key, BTreeMap<u32, Group>>>,
    /// When help was last asked for. Kept here, not in the connection, so
    /// that leaving does not reset the wait, nor, for an account, does
    /// connecting again. A guest is known by its connection only.
    asked: Mutex<HashMap<Who, Instant>>,
    /// The same requests as the rooms hear of them.
    board: HelpBoard,
}

/// What the registry knows of one circle.
#[derive(Debug)]
struct Group {
    /// Who is in it, for the counts of an island.
    // Book ch. 8 (maps): by id, so one member leaves in one lookup.
    members: HashMap<PlayerId, Who>,
    /// Drawn when the circle opens; see [`CircleName::key`].
    instance: u64,
    inbox: mpsc::UnboundedSender<Command>,
}

/// What a connection tells its circle.
#[derive(Debug)]
enum Command {
    Join(Member),
    Chapter {
        id: PlayerId,
        chapter: Option<u8>,
    },
    Hides {
        id: PlayerId,
        hides: HashSet<Who>,
    },
    Look {
        id: PlayerId,
        look: Look,
    },
    Leave {
        id: PlayerId,
    },
    Ask {
        id: PlayerId,
        chapter: u8,
        step: StudyStep,
        /// Dropped, and so ended, if the circle does not keep it.
        call: OpenCall,
    },
    Done {
        id: PlayerId,
    },
    /// A stored chat line of `id`, for everyone who hears them.
    Say {
        id: PlayerId,
        msg: MessageId,
        text: String,
        at: u64,
    },
    /// Who the member `id` is, for a mute, a block or a report.
    // Book ch. 16 (channels): the question carries the channel its one
    // answer comes back on.
    Identify {
        id: PlayerId,
        reply: oneshot::Sender<Option<Who>>,
    },
}

/// One member, as the circle's task holds it.
#[derive(Debug)]
struct Member {
    view: CircleMember,
    who: Who,
    /// Who this member does not hear: muted, and blocked either way.
    hides: HashSet<Who>,
    events: mpsc::Sender<ServerMsg>,
    /// The open request for help, as the rooms hear of it.
    call: Option<OpenCall>,
}

impl Circles {
    pub(crate) fn board(&self) -> &HelpBoard {
        &self.board
    }

    fn lock(&self) -> MutexGuard<'_, HashMap<Key, BTreeMap<u32, Group>>> {
        // Book ch. 9 (errors): a poisoned lock still holds a usable list.
        self.open.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Puts `member` in the first circle of `key` with room, opening one if
    /// all are full. The circle answers with `Circle` through the events.
    fn join(
        self: &Arc<Self>,
        key: Key,
        member: Member,
        events: mpsc::Receiver<ServerMsg>,
    ) -> Joined {
        let id = member.view.id;
        let who = member.who;
        let mut open = self.lock();
        let circles_before: usize = open.values().map(BTreeMap::len).sum();
        let groups = open.entry(key.clone()).or_default();
        // A circle task that ended (it can only panic) can't take anyone.
        groups.retain(|_, group| !group.inbox.is_closed());
        let n = groups
            .iter()
            .find(|(_, group)| group.members.len() < CIRCLE_CAP)
            .map(|(&n, _)| n)
            .unwrap_or_else(|| (1..).find(|n| !groups.contains_key(n)).unwrap());
        // Book ch. 8 (entry API): the task is only started if the circle is
        // not there yet.
        let group = groups.entry(n).or_insert_with(|| {
            let (inbox, commands) = mpsc::unbounded_channel();
            // Book ch. 17 (tasks): the circle runs on its own and ends when
            // every sender of its inbox is gone.
            tokio::spawn(run(key.1.clone(), n, commands));
            tracing::info!(circles = circles_before + 1, "opened a circle");
            Group {
                members: HashMap::new(),
                instance: crate::ws::shuffle_seed(),
                inbox,
            }
        });
        group.members.insert(id, who);
        // The registry holds a sender, so the task is there to receive.
        let _ = group.inbox.send(Command::Join(member));
        tracing::info!(members = group.members.len(), "joined a circle");
        let (instance, inbox) = (group.instance, group.inbox.clone());
        drop(open);
        Joined {
            key,
            n,
            instance,
            id,
            who,
            asked: None,
            inbox,
            events,
            circles: Arc::clone(self),
        }
    }

    /// How many people study each of `masters` in `lang`, in all their
    /// circles together, leaving out those in `hides`. A master with
    /// nobody is not listed.
    pub(crate) fn count(
        &self,
        lang: Lang,
        masters: impl IntoIterator<Item = MasterId>,
        hides: &HashSet<Who>,
    ) -> BTreeMap<MasterId, u32> {
        let open = self.lock();
        // Book ch. 13 (iterators and closures): `filter_map` drops the
        // masters the closure answers `None` for; `flat_map` walks the
        // members of every group as one list.
        masters
            .into_iter()
            .filter_map(|master| {
                let key = (lang, master);
                let seen = open
                    .get(&key)?
                    .values()
                    .flat_map(|group| group.members.values())
                    .filter(|&who| !hides.contains(who))
                    .count();
                let seen = u32::try_from(seen).unwrap_or(u32::MAX);
                (seen > 0).then_some((key.1, seen))
            })
            .collect()
    }

    /// Counts a request for help by `who` at `now`, unless the last one
    /// was less than `every` ago: then `Err` has the seconds left.
    // Book ch. 17 (time): an `Instant` only goes forward, so the wait does
    // not change if someone sets the computer's clock.
    fn may_ask(&self, who: Who, every: Duration, now: Instant) -> Result<(), u32> {
        let mut asked = self.asked.lock().unwrap_or_else(|e| e.into_inner());
        // Waits that are over are forgotten, so the map stays small.
        asked.retain(|_, at| now.saturating_duration_since(*at) < every);
        if let Some(at) = asked.get(&who) {
            let left = every.saturating_sub(now.saturating_duration_since(*at));
            // Rounded up, so it never says "0 seconds".
            return Err(u32::try_from(left.as_millis().div_ceil(1000)).unwrap_or(u32::MAX));
        }
        asked.insert(who, now);
        Ok(())
    }

    /// One member less in circle `n` of `key`; the last one forgets it.
    fn leave(&self, key: &Key, n: u32, inbox: &mpsc::UnboundedSender<Command>, id: PlayerId) {
        let mut open = self.lock();
        let Some(groups) = open.get_mut(key) else {
            return;
        };
        // `same_channel`: never count down a newer circle with this number.
        let Some(group) = groups
            .get_mut(&n)
            .filter(|group| group.inbox.same_channel(inbox))
        else {
            return;
        };
        group.members.remove(&id);
        if group.members.is_empty() {
            groups.remove(&n);
            if groups.is_empty() {
                open.remove(key);
            }
            let circles: usize = open.values().map(BTreeMap::len).sum();
            tracing::info!(circles, "closed a circle");
        }
    }
}

/// The task of one circle.
async fn run(master: MasterId, n: u32, mut commands: mpsc::UnboundedReceiver<Command>) {
    let mut circle = Circle {
        master,
        n,
        members: Vec::new(),
    };
    while let Some(command) = commands.recv().await {
        circle.handle(command);
    }
}

/// The state of one circle, owned by its task.
struct Circle {
    master: MasterId,
    n: u32,
    /// In the order they joined.
    members: Vec<Member>,
}

impl Circle {
    fn handle(&mut self, command: Command) {
        // Book ch. 6 (match): the arms must cover every variant, so a new
        // command does not compile until the circle handles it.
        match command {
            Command::Join(member) => self.join(member),
            Command::Chapter { id, chapter } => self.set_chapter(id, chapter),
            Command::Hides { id, hides } => self.set_hides(id, hides),
            Command::Look { id, look } => self.set_look(id, look),
            Command::Leave { id } => self.leave(id),
            Command::Ask {
                id,
                chapter,
                step,
                call,
            } => self.ask(id, chapter, step, call),
            Command::Done { id } => self.end_help(id),
            Command::Say { id, msg, text, at } => self.say(id, msg, text, at),
            Command::Identify { id, reply } => {
                let who = self.members.iter().find(|m| m.view.id == id).map(|m| m.who);
                // Nobody waits any more: the connection ended.
                let _ = reply.send(who);
            }
        }
    }

    /// Relays a line of `id` to everyone who hears them, `id` included.
    /// Nothing is kept: whoever joins later does not get it.
    fn say(&mut self, id: PlayerId, msg: MessageId, text: String, at: u64) {
        let Some(who) = self.members.iter().find(|m| m.view.id == id).map(|m| m.who) else {
            return;
        };
        self.announce(who, ServerMsg::CircleSaid { id, msg, text, at });
    }

    /// Opens (or replaces) the request for help of `id`, on `step` of
    /// `chapter`, and tells the asker how many people were told.
    fn ask(&mut self, id: PlayerId, chapter: u8, step: StudyStep, call: OpenCall) {
        // The session says which chapter it is, whatever `JoinCircle` said.
        self.set_chapter(id, Some(chapter));
        let Some(asker) = self.members.iter_mut().find(|m| m.view.id == id) else {
            return;
        };
        // Kept on the member, so whoever joins later sees it.
        asker.view.help = Some(step);
        asker.call = Some(call);
        let who = asker.who;
        let Some(asker) = self.members.iter().find(|m| m.view.id == id) else {
            return;
        };
        // Who gets it and is heard by the asker. Only this task sends on
        // these channels, so one with room takes the message below.
        let told = self
            .members
            .iter()
            .filter(|other| other.view.id != id)
            .filter(|other| !other.hides.contains(&who) && !asker.hides.contains(&other.who))
            .filter(|other| !other.events.is_closed() && other.events.capacity() > 0)
            .count();
        let help = |told| ServerMsg::CircleHelp {
            id,
            step: Some(step),
            told,
        };
        self.announce_except(who, Some(id), help(None));
        let asker = self.members.iter().find(|m| m.view.id == id);
        let told = u8::try_from(told).unwrap_or(u8::MAX);
        if asker.is_some_and(|m| m.events.try_send(help(Some(told))).is_err()) {
            tracing::info!("dropped a slow member from a circle");
            self.leave(id);
        }
        tracing::info!(told, "asked for help in a circle");
    }

    /// Ends the request for help of `id`, if one is open.
    fn end_help(&mut self, id: PlayerId) {
        let Some(member) = self.members.iter_mut().find(|m| m.view.id == id) else {
            return;
        };
        // Book ch. 6 (Option): `take` leaves `None` behind and says whether
        // there was something to end.
        if member.view.help.take().is_none() {
            return;
        }
        // Dropping the call is what tells the readers in the rooms.
        drop(member.call.take());
        let who = member.who;
        self.announce(
            who,
            ServerMsg::CircleHelp {
                id,
                step: None,
                told: None,
            },
        );
    }

    fn join(&mut self, member: Member) {
        // The others hear of the newcomer, who is not among them yet.
        self.announce(
            member.who,
            ServerMsg::CircleJoined {
                member: member.view.clone(),
            },
        );
        let members = self
            .members
            .iter()
            .filter(|other| !member.hides.contains(&other.who))
            .map(|other| other.view.clone())
            .chain([member.view.clone()])
            .collect();
        // The queue is new, so this fits; it fails only if the connection is
        // already gone, and then its `Leave` follows.
        let _ = member.events.try_send(ServerMsg::Circle {
            master: self.master.clone(),
            n: self.n,
            members,
        });
        self.members.push(member);
    }

    fn set_chapter(&mut self, id: PlayerId, chapter: Option<u8>) {
        let Some(member) = self.members.iter_mut().find(|m| m.view.id == id) else {
            return;
        };
        if member.view.chapter == chapter {
            return;
        }
        // Another chapter is another step: the request is over.
        self.end_help(id);
        let Some(member) = self.members.iter_mut().find(|m| m.view.id == id) else {
            return;
        };
        member.view.chapter = chapter;
        let who = member.who;
        self.announce(who, ServerMsg::CircleMoved { id, chapter });
    }

    /// The new look of `id` (ADR 060): kept for whoever joins or appears
    /// later, and told to the others. `id` hears it from its own room.
    fn set_look(&mut self, id: PlayerId, look: Look) {
        let Some(member) = self.members.iter_mut().find(|m| m.view.id == id) else {
            return;
        };
        member.view.look = look;
        let who = member.who;
        self.announce_except(who, Some(id), ServerMsg::LookChanged { id, look });
    }

    /// A new list of who `id` does not hear: the newly hidden leave their
    /// sight and the newly heard appear again.
    fn set_hides(&mut self, id: PlayerId, hides: HashSet<Who>) {
        let Some(at) = self.members.iter().position(|m| m.view.id == id) else {
            return;
        };
        let before = std::mem::replace(&mut self.members[at].hides, hides);
        let reader = &self.members[at];
        let mut full = false;
        for other in self.members.iter().filter(|other| other.view.id != id) {
            let msg = match (
                before.contains(&other.who),
                reader.hides.contains(&other.who),
            ) {
                (false, true) => ServerMsg::CircleLeft { id: other.view.id },
                (true, false) => ServerMsg::CircleJoined {
                    member: other.view.clone(),
                },
                _ => continue,
            };
            if reader.events.try_send(msg).is_err() {
                full = true;
                break;
            }
        }
        if full {
            tracing::info!("dropped a slow member from a circle");
            self.leave(id);
        }
    }

    fn leave(&mut self, id: PlayerId) {
        if let Some(gone) = self.remove(id) {
            self.announce(gone.who, ServerMsg::CircleLeft { id });
        }
    }

    // Book ch. 4 (ownership): the member is moved out to the caller; dropping
    // it drops its sender, which tells its connection that it is out.
    fn remove(&mut self, id: PlayerId) -> Option<Member> {
        let at = self.members.iter().position(|m| m.view.id == id)?;
        Some(self.members.remove(at))
    }

    /// Sends `msg`, which is about `about`, to everyone who hears them. A
    /// member whose queue is full is removed, and that is news too.
    fn announce(&mut self, about: Who, msg: ServerMsg) {
        self.announce_except(about, None, msg);
    }

    /// As [`Circle::announce`], leaving `except` out of `msg` (but not of
    /// the news of a removal that follows from it).
    fn announce_except(&mut self, about: Who, except: Option<PlayerId>, msg: ServerMsg) {
        // Book ch. 8 (collections): a queue of news instead of recursion, as
        // telling of one removal may remove another member.
        let mut news = VecDeque::from([(about, except, msg)]);
        while let Some((about, except, msg)) = news.pop_front() {
            let slow: Vec<PlayerId> = self
                .members
                .iter()
                .filter(|m| !m.hides.contains(&about) && Some(m.view.id) != except)
                .filter(|m| m.events.try_send(msg.clone()).is_err())
                .map(|m| m.view.id)
                .collect();
            for id in slow {
                if let Some(gone) = self.remove(id) {
                    tracing::info!(
                        members = self.members.len(),
                        "dropped a slow member from a circle"
                    );
                    news.push_back((gone.who, None, ServerMsg::CircleLeft { id }));
                }
            }
        }
    }
}

/// One connection's side of the circles: the circle it is in, if any.
pub(crate) struct CircleLink {
    circles: Arc<Circles>,
    joined: Option<Joined>,
    /// Joining and leaving have the study limit's numbers but a count of
    /// their own, so they never use up the lesson's.
    limit: RateLimit,
}

/// A place in a circle. Dropping it leaves.
struct Joined {
    key: Key,
    n: u32,
    instance: u64,
    id: PlayerId,
    who: Who,
    /// Where the player was when they asked for help; `None` with no
    /// request. The circle may have ended it already (another chapter).
    asked: Option<Place>,
    inbox: mpsc::UnboundedSender<Command>,
    events: mpsc::Receiver<ServerMsg>,
    circles: Arc<Circles>,
}

// Book ch. 15 (Drop): however the place is given up (a `LeaveCircle`, another
// lesson, a closed socket, a panic of the connection's task), the registry
// forgets it, so no path leaves an entry behind.
impl Drop for Joined {
    fn drop(&mut self) {
        let _ = self.inbox.send(Command::Leave { id: self.id });
        self.circles.leave(&self.key, self.n, &self.inbox, self.id);
    }
}

impl CircleLink {
    pub(crate) fn new(circles: Arc<Circles>, settings: &Settings) -> CircleLink {
        CircleLink {
            circles,
            joined: None,
            limit: RateLimit::with_burst(
                settings.study_per_second,
                settings.study_burst,
                settings.over_limit_close_after,
                Instant::now(),
            ),
        }
    }

    /// Counts one `JoinCircle` or `LeaveCircle` against the rate limit.
    pub(crate) fn check_limit(&mut self) -> Verdict {
        self.limit.check(Instant::now())
    }

    /// Messages dropped by the limit, for the log.
    pub(crate) fn dropped(&self) -> u64 {
        self.limit.dropped()
    }

    /// Joins the circle of `master` in `lang`, leaving any other. In that
    /// circle already, only the chapter changes.
    pub(crate) fn join(
        &mut self,
        lang: Lang,
        master: MasterId,
        view: CircleMember,
        who: Who,
        hides: HashSet<Who>,
    ) {
        let key = (lang, master);
        if let Some(joined) = self.joined.as_ref().filter(|joined| joined.key == key) {
            let _ = joined.inbox.send(Command::Chapter {
                id: joined.id,
                chapter: view.chapter,
            });
            return;
        }
        self.leave();
        // Book ch. 16 (channels): bounded, from the circle to the connection.
        let (sender, events) = mpsc::channel(MEMBER_QUEUE);
        let member = Member {
            view,
            who,
            hides,
            events: sender,
            call: None,
        };
        self.joined = Some(self.circles.join(key, member, events));
    }

    pub(crate) fn leave(&mut self) {
        // Dropping the `Joined` is what leaves.
        self.joined = None;
    }

    /// The master whose circle this connection is in, if any.
    pub(crate) fn master(&self) -> Option<&MasterId> {
        self.joined.as_ref().map(|joined| &joined.key.1)
    }

    /// Leaves if the circle is not in `lang`, the language of the plaza the
    /// player is in now. Returns what tells the client: `CircleLeft` with
    /// the player's own id, as when a slow member is dropped, so it may join
    /// again, now in `lang` (ADR 064).
    // Book ch. 6 (Option): `?` returns `None` when there is no circle.
    pub(crate) fn leave_other_language(&mut self, lang: Lang) -> Option<ServerMsg> {
        if self.joined.as_ref()?.key.0 == lang {
            return None;
        }
        self.leave_and_tell()
    }

    /// Leaves for a reason the client did not ask for, and returns what
    /// tells it so; `None` when it was in no circle.
    pub(crate) fn leave_and_tell(&mut self) -> Option<ServerMsg> {
        let id = self.joined.as_ref()?.id;
        self.leave();
        Some(ServerMsg::CircleLeft { id })
    }

    /// The player changed their look: the circle shows it from now on.
    pub(crate) fn set_look(&self, look: Look) {
        if let Some(joined) = &self.joined {
            // Book ch. 16 (channels): the circle's task owns the members, so
            // a change to one is a message to it, not a lock.
            let _ = joined.inbox.send(Command::Look {
                id: joined.id,
                look,
            });
        }
    }

    /// Leaves unless the circle is `master`'s.
    pub(crate) fn leave_other(&mut self, master: &MasterId) {
        if self.joined.as_ref().is_some_and(|j| j.key.1 != *master) {
            self.leave();
        }
    }

    /// Asks the circle for help. `place` is where this connection's own
    /// study session is; the client says nothing about it. Returns the
    /// lesson and chapter asked about, for the room to hear.
    pub(crate) fn ask_for_help(
        &mut self,
        place: Option<Place>,
        every: Duration,
    ) -> Result<(MasterId, u8), CircleRefusal> {
        // Not in a circle: there is nobody to ask.
        let joined = self.joined.as_mut().ok_or(CircleRefusal::NotAllowed)?;
        // Book ch. 6 (Option): no chapter open, or one of another master
        // than this circle's, is no place to ask from.
        let place = place
            .filter(|place| place.master == joined.key.1)
            .ok_or(CircleRefusal::NoChapter)?;
        joined
            .circles
            .may_ask(joined.who, every, Instant::now())
            .map_err(|retry_after_secs| CircleRefusal::TooSoon { retry_after_secs })?;
        let (master, chapter) = (place.master.clone(), place.chapter);
        // Raised here, before the room hears of it, so a connection there
        // always finds it.
        let call = joined
            .circles
            .board
            .raise(joined.id, joined.who, master.clone(), chapter);
        let _ = joined.inbox.send(Command::Ask {
            id: joined.id,
            chapter,
            step: place.step,
            call,
        });
        joined.asked = Some(place);
        Ok((master, chapter))
    }

    /// "Got it": ends the request for help, if one is open.
    pub(crate) fn end_help(&mut self) {
        if let Some(joined) = &mut self.joined
            && joined.asked.take().is_some()
        {
            let _ = joined.inbox.send(Command::Done { id: joined.id });
        }
    }

    /// Ends the request for help if the player moved on from where they
    /// asked: `now` is where their study session is.
    pub(crate) fn follow(&mut self, now: Option<&Place>) {
        let asked = self
            .joined
            .as_ref()
            .and_then(|joined| joined.asked.as_ref());
        if asked.is_some_and(|asked| now != Some(asked)) {
            self.end_help();
        }
    }

    /// The circle this connection is in.
    pub(crate) fn name(&self) -> Option<CircleName> {
        self.joined.as_ref().map(|joined| CircleName {
            lang: joined.key.0,
            master: joined.key.1.clone(),
            n: joined.n,
            instance: joined.instance,
        })
    }

    /// Sends a stored chat line to the circle.
    pub(crate) fn say(&self, msg: MessageId, text: String, at: u64) {
        if let Some(joined) = &self.joined {
            let id = joined.id;
            let _ = joined.inbox.send(Command::Say { id, msg, text, at });
        }
    }

    /// Who the member `id` of this connection's circle is; `None` outside a
    /// circle or with no such member.
    pub(crate) async fn identify(&self, id: PlayerId) -> Option<Who> {
        let joined = self.joined.as_ref()?;
        let (reply, answer) = oneshot::channel();
        joined.inbox.send(Command::Identify { id, reply }).ok()?;
        // `Err`: the circle's task ended; nobody to identify.
        answer.await.ok().flatten()
    }

    pub(crate) fn set_hides(&self, hides: HashSet<Who>) {
        if let Some(joined) = &self.joined {
            let _ = joined.inbox.send(Command::Hides {
                id: joined.id,
                hides,
            });
        }
    }

    /// The next message of the circle; waits forever outside one. When the
    /// circle drops this connection for being slow, it is `CircleLeft` with
    /// the player's own id, and the client may join again.
    ///
    /// Safe to drop before it finishes, as `select!` does: nothing is lost.
    // Book ch. 17 (futures): `pending` is a future that never completes, so
    // this branch of the `select!` stays silent.
    pub(crate) async fn next(&mut self) -> ServerMsg {
        let Some(joined) = self.joined.as_mut() else {
            return std::future::pending().await;
        };
        match joined.events.recv().await {
            Some(msg) => msg,
            None => {
                let id = joined.id;
                self.joined = None;
                ServerMsg::CircleLeft { id }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use lambdaria_shared::moderation::ReportPlace;

    use super::*;

    fn master() -> MasterId {
        MasterId::new("paper-boats").unwrap()
    }

    fn link(circles: &Arc<Circles>) -> CircleLink {
        CircleLink::new(Arc::clone(circles), &Settings::default())
    }

    /// A report of a lesson chat stores this key, and the panel reads it
    /// back with `ReportPlace::from_key`, in another crate: the two must
    /// agree.
    #[test]
    fn report_place_reads_a_lesson_key() {
        for lang in [Lang::Pt, Lang::En] {
            for instance in [0, 0xab, u64::MAX] {
                let name = CircleName {
                    lang,
                    master: master(),
                    n: 12,
                    instance,
                };
                let place = ReportPlace::Lesson {
                    master: master(),
                    lang,
                };
                assert_eq!(ReportPlace::from_key(&name.key()), place);
            }
        }
    }

    fn join(link: &mut CircleLink, id: u32, chapter: Option<u8>) {
        join_in(link, Lang::En, id, chapter);
    }

    fn join_in(link: &mut CircleLink, lang: Lang, id: u32, chapter: Option<u8>) {
        let view = CircleMember {
            id: PlayerId(id),
            name: format!("sailor{id}"),
            look: Look {
                hair: 0,
                hair_color: 0,
                skin: 0,
                shirt: 0,
                cap: false,
                glasses: false,
                beard: false,
            },
            chapter,
            help: None,
        };
        link.join(
            lang,
            master(),
            view,
            Who::Guest(PlayerId(id)),
            HashSet::new(),
        );
    }

    async fn next(link: &mut CircleLink) -> ServerMsg {
        tokio::time::timeout(Duration::from_secs(20), link.next())
            .await
            .expect("a message from the circle")
    }

    fn snapshot(msg: ServerMsg) -> (u32, usize) {
        match msg {
            ServerMsg::Circle { n, members, .. } => (n, members.len()),
            other => panic!("expected the circle, got {other:?}"),
        }
    }

    #[test]
    fn the_next_request_waits_its_time() {
        let circles = Circles::default();
        let (who, other) = (Who::Account(1), Who::Account(2));
        let (every, start) = (Duration::from_secs(120), Instant::now());
        assert_eq!(circles.may_ask(who, every, start), Ok(()));
        let later = start + Duration::from_millis(500);
        assert_eq!(circles.may_ask(who, every, later), Err(120));
        assert_eq!(circles.may_ask(other, every, later), Ok(()));
        assert_eq!(circles.may_ask(who, every, start + every), Ok(()));
    }

    #[tokio::test]
    async fn a_new_look_is_told_to_the_others_only() {
        let circles = Arc::new(Circles::default());
        let (mut a, mut b) = (link(&circles), link(&circles));
        join(&mut a, 1, Some(1));
        join(&mut b, 2, Some(1));
        assert_eq!(snapshot(next(&mut a).await), (1, 1));
        assert!(matches!(next(&mut a).await, ServerMsg::CircleJoined { .. }));
        assert_eq!(snapshot(next(&mut b).await), (1, 2));
        let look = Look {
            hair: 1,
            hair_color: 1,
            skin: 1,
            shirt: 1,
            cap: true,
            glasses: true,
            beard: true,
        };
        a.set_look(look);
        let changed = ServerMsg::LookChanged {
            id: PlayerId(1),
            look,
        };
        assert_eq!(next(&mut b).await, changed);
        // The next thing `a` hears is the other's move, not its own look.
        join(&mut b, 2, Some(2));
        let msg = next(&mut a).await;
        assert!(matches!(msg, ServerMsg::CircleMoved { .. }), "{msg:?}");
    }

    #[tokio::test]
    async fn a_full_queue_takes_the_member_out_and_says_so() {
        let circles = Arc::new(Circles::default());
        let (mut slow, mut quick) = (link(&circles), link(&circles));
        join(&mut slow, 1, Some(1));
        join(&mut quick, 2, Some(1));
        assert_eq!(snapshot(next(&mut quick).await), (1, 2));
        // `slow` holds its circle and one arrival; the rest of its queue
        // fills with the other's chapter changes, read by their sender.
        for i in 0..MEMBER_QUEUE - 1 {
            join(&mut quick, 2, Some(if i % 2 == 0 { 2 } else { 1 }));
            let msg = next(&mut quick).await;
            assert!(matches!(msg, ServerMsg::CircleMoved { .. }), "{msg:?}");
        }
        assert_eq!(
            next(&mut quick).await,
            ServerMsg::CircleLeft { id: PlayerId(1) }
        );
        for _ in 0..MEMBER_QUEUE {
            let msg = next(&mut slow).await;
            assert!(!matches!(msg, ServerMsg::CircleLeft { .. }), "{msg:?}");
        }
        assert_eq!(
            next(&mut slow).await,
            ServerMsg::CircleLeft { id: PlayerId(1) }
        );
        // It may join again.
        join(&mut slow, 1, Some(1));
        assert_eq!(snapshot(next(&mut slow).await), (1, 2));
        drop((slow, quick));
        assert!(circles.lock().is_empty());
    }

    #[tokio::test]
    async fn the_twenty_first_opens_a_second_circle() {
        let circles = Arc::new(Circles::default());
        let mut links = Vec::new();
        for id in 1..=CIRCLE_CAP as u32 + 1 {
            let mut new = link(&circles);
            join(&mut new, id, None);
            let expected = if id as usize <= CIRCLE_CAP {
                (1, id as usize)
            } else {
                (2, 1)
            };
            assert_eq!(snapshot(next(&mut new).await), expected);
            links.push(new);
        }
        drop(links);
        assert!(circles.lock().is_empty());
    }

    /// The key without its last part, which is drawn at random.
    fn place(link: &CircleLink) -> String {
        let key = link.name().expect("in a circle").key();
        key.rsplit_once(':').unwrap().0.to_string()
    }

    #[tokio::test]
    async fn the_second_circle_has_a_key_of_its_own_number() {
        let circles = Arc::new(Circles::default());
        let mut links = Vec::new();
        for id in 1..=CIRCLE_CAP as u32 + 1 {
            let mut new = link(&circles);
            join(&mut new, id, None);
            links.push(new);
        }
        assert_eq!(place(&links[0]), "lesson:paper-boats:en:1");
        assert_eq!(place(&links[CIRCLE_CAP]), "lesson:paper-boats:en:2");
    }

    #[tokio::test]
    async fn a_portuguese_circle_has_a_portuguese_key() {
        let circles = Arc::new(Circles::default());
        let mut one = link(&circles);
        join_in(&mut one, Lang::Pt, 1, None);
        assert_eq!(place(&one), "lesson:paper-boats:pt:1");
    }

    #[tokio::test]
    async fn a_circle_opened_again_has_a_new_key() {
        let circles = Arc::new(Circles::default());
        let mut one = link(&circles);
        join(&mut one, 1, None);
        let first = one.name().unwrap().key();
        one.leave();
        join(&mut one, 1, None);
        assert_ne!(one.name().unwrap().key(), first);
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 4)]
    async fn joins_and_leaves_at_once_leave_no_circle_behind() {
        let circles = Arc::new(Circles::default());
        let tasks: Vec<_> = (1..=50)
            .map(|id| {
                let circles = Arc::clone(&circles);
                tokio::spawn(async move {
                    let mut one = link(&circles);
                    join(&mut one, id, None);
                    tokio::task::yield_now().await;
                    one.leave();
                    join(&mut one, id, Some(1));
                })
            })
            .collect();
        for task in tasks {
            task.await.unwrap();
        }
        assert!(circles.lock().is_empty());
    }

    // Book ch. 17 (tasks): `join` starts the circle's task, so this needs
    // a runtime even though the count reads only the registry.
    #[tokio::test]
    async fn the_counts_add_up_the_groups_and_leave_out_the_hidden() {
        let circles = Arc::new(Circles::default());
        let count = |lang, hidden: &[u32]| {
            let hides = hidden.iter().map(|&id| Who::Guest(PlayerId(id))).collect();
            let other = MasterId::new("tin-cans").unwrap();
            circles.count(lang, [master(), other], &hides)
        };
        // One more than a circle holds, so there are two groups.
        let full = u32::try_from(CIRCLE_CAP).unwrap();
        let mut links: Vec<CircleLink> = (0..=full).map(|_| link(&circles)).collect();
        for (link, id) in links.iter_mut().zip(1..) {
            join(link, id, None);
        }
        assert_eq!(count(Lang::En, &[]), BTreeMap::from([(master(), full + 1)]));
        assert_eq!(
            count(Lang::En, &[1, 2]),
            BTreeMap::from([(master(), full - 1)])
        );
        assert_eq!(count(Lang::Pt, &[]), BTreeMap::new());
        links.clear();
        assert_eq!(count(Lang::En, &[]), BTreeMap::new());
    }
}
