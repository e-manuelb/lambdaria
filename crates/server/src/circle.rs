//! Lesson circles (M7 Task 4): the people who have the same master's lesson
//! open in the same language see each other, whatever plaza they are in.
//!
//! One task per open circle holds its members, as a room's task holds its
//! players. Connections talk to it through [`CircleLink`]. A circle never
//! waits for the database or for a room (ADR 010), and it never waits for a
//! member: whoever does not read in time is taken out of the circle, not out
//! of the game.

use std::collections::{BTreeMap, HashMap, HashSet, VecDeque};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Instant;

use lambdaria_shared::circle::CIRCLE_CAP;
use lambdaria_shared::protocol::{CircleMember, Lang, MasterId, PlayerId, ServerMsg};
use tokio::sync::mpsc;

use crate::Settings;
use crate::limit::{RateLimit, Verdict};
use crate::safety::Who;

/// Messages a circle holds for one member; one more and the member is out.
const MEMBER_QUEUE: usize = 32;

/// A circle is for one master's lesson in one language.
type Key = (Lang, MasterId);

/// Every open circle. A master has more than one when the first is full.
#[derive(Debug, Default)]
pub(crate) struct Circles {
    // Book ch. 16 (Mutex): a plain `std` mutex, as nothing awaits while
    // holding it. The inner map is ordered, so the lowest number with room
    // is found first.
    open: Mutex<HashMap<Key, BTreeMap<u32, Group>>>,
}

/// What the registry knows of one circle.
#[derive(Debug)]
struct Group {
    members: usize,
    inbox: mpsc::UnboundedSender<Command>,
}

/// What a connection tells its circle.
#[derive(Debug)]
enum Command {
    Join(Member),
    Chapter { id: PlayerId, chapter: Option<u8> },
    Hides { id: PlayerId, hides: HashSet<Who> },
    Leave { id: PlayerId },
}

/// One member, as the circle's task holds it.
#[derive(Debug)]
struct Member {
    view: CircleMember,
    who: Who,
    /// Who this member does not hear: muted, and blocked either way.
    hides: HashSet<Who>,
    events: mpsc::Sender<ServerMsg>,
}

impl Circles {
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
        let mut open = self.lock();
        let circles_before: usize = open.values().map(BTreeMap::len).sum();
        let groups = open.entry(key.clone()).or_default();
        // A circle task that ended (it can only panic) can't take anyone.
        groups.retain(|_, group| !group.inbox.is_closed());
        let n = groups
            .iter()
            .find(|(_, group)| group.members < CIRCLE_CAP)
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
            Group { members: 0, inbox }
        });
        group.members += 1;
        // The registry holds a sender, so the task is there to receive.
        let _ = group.inbox.send(Command::Join(member));
        tracing::info!(members = group.members, "joined a circle");
        let inbox = group.inbox.clone();
        drop(open);
        Joined {
            key,
            n,
            id,
            inbox,
            events,
            circles: Arc::clone(self),
        }
    }

    /// One member less in circle `n` of `key`; the last one forgets it.
    fn leave(&self, key: &Key, n: u32, inbox: &mpsc::UnboundedSender<Command>) {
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
        group.members -= 1;
        if group.members == 0 {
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
        match command {
            Command::Join(member) => self.join(member),
            Command::Chapter { id, chapter } => self.set_chapter(id, chapter),
            Command::Hides { id, hides } => self.set_hides(id, hides),
            Command::Leave { id } => self.leave(id),
        }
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
        member.view.chapter = chapter;
        let who = member.who;
        self.announce(who, ServerMsg::CircleMoved { id, chapter });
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
        // Book ch. 8 (collections): a queue of news instead of recursion, as
        // telling of one removal may remove another member.
        let mut news = VecDeque::from([(about, msg)]);
        while let Some((about, msg)) = news.pop_front() {
            let slow: Vec<PlayerId> = self
                .members
                .iter()
                .filter(|m| !m.hides.contains(&about))
                .filter(|m| m.events.try_send(msg.clone()).is_err())
                .map(|m| m.view.id)
                .collect();
            for id in slow {
                if let Some(gone) = self.remove(id) {
                    tracing::info!(
                        members = self.members.len(),
                        "dropped a slow member from a circle"
                    );
                    news.push_back((gone.who, ServerMsg::CircleLeft { id }));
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
    id: PlayerId,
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
        self.circles.leave(&self.key, self.n, &self.inbox);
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
        };
        self.joined = Some(self.circles.join(key, member, events));
    }

    pub(crate) fn leave(&mut self) {
        // Dropping the `Joined` is what leaves.
        self.joined = None;
    }

    /// Leaves if the circle is not in `lang`, the language of the plaza the
    /// player is in now. Returns what tells the client: `CircleLeft` with
    /// the player's own id, as when a slow member is dropped, so it may join
    /// again, now in `lang` (ADR 064).
    // Book ch. 6 (Option): `?` returns `None` when there is no circle.
    pub(crate) fn leave_other_language(&mut self, lang: Lang) -> Option<ServerMsg> {
        let joined = self.joined.as_ref()?;
        if joined.key.0 == lang {
            return None;
        }
        let id = joined.id;
        self.leave();
        Some(ServerMsg::CircleLeft { id })
    }

    /// Leaves unless the circle is `master`'s.
    pub(crate) fn leave_other(&mut self, master: &MasterId) {
        if self.joined.as_ref().is_some_and(|j| j.key.1 != *master) {
            self.leave();
        }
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

    use lambdaria_shared::protocol::Look;

    use super::*;

    fn master() -> MasterId {
        MasterId::new("paper-boats").unwrap()
    }

    fn link(circles: &Arc<Circles>) -> CircleLink {
        CircleLink::new(Arc::clone(circles), &Settings::default())
    }

    fn join(link: &mut CircleLink, id: u32, chapter: Option<u8>) {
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
            Lang::En,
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
}
