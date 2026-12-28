//! Boss groups (M8 Task 6): the lobby where 2 to 4 players of one arena
//! gather before they fight its boss together (ADR 061, ADR 062).
//!
//! One task per group owns its members, from the first sign to the last
//! player leaving. Connections talk to it through a [`GroupLink`], and it
//! answers through each member's own queue. It never waits for the database,
//! for the room or for a member: whoever does not read in time is taken out
//! of the group, not out of the game. The fight is in [`fight`]; after it,
//! the same task is a lobby again.
//!
//! Two values own what a group leaves behind, so it goes away by any path:
//!
//! - [`Listing`], in the task: the sign in the arena and the registry entry;
//! - [`Joined`], in the connection: the member's place in the group.

use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex, MutexGuard};

use lambdaria_shared::content::Track;
use lambdaria_shared::group::{HELPS, MAX_PLAYERS};
use lambdaria_shared::progress::Progress;
use lambdaria_shared::protocol::{
    BossId, GroupId, GroupMember, GroupRefusal, GroupSign, Look, PlayerId, ServerMsg,
};
use tokio::sync::mpsc::error::TrySendError;
use tokio::sync::{mpsc, oneshot};
use tokio::time::Instant;

use crate::rooms::Rooms;
use crate::safety::Who;
use crate::study::Served;
use crate::{room, ws};

pub(crate) mod fight;

use fight::{Act, FightOver, FightSetup, Fighting};

/// Messages a group holds for one member; one more and the member is out.
const MEMBER_QUEUE: usize = 32;

/// The most groups one arena has at a time, in the lobby or fighting.
const GROUPS_PER_ARENA: usize = 8;

/// The inbox of an arena's room, which also tells one arena from another.
type Arena = mpsc::UnboundedSender<room::Command>;

/// Every group of the server, by id.
#[derive(Debug, Default)]
pub(crate) struct Groups {
    // Book ch. 16 (Mutex): a plain `std` mutex, as nothing awaits while
    // holding it, and no other lock is taken inside it.
    open: Mutex<HashMap<GroupId, Entry>>,
    /// How many places each account has: more than one only for the moment
    /// it changes groups or connections. Kept by [`Joined`].
    accounts: Mutex<HashMap<i64, usize>>,
}

/// What the registry knows of one group.
#[derive(Debug)]
struct Entry {
    boss: BossId,
    arena: Arena,
    inbox: mpsc::UnboundedSender<Command>,
}

/// What a connection tells its group.
#[derive(Debug)]
enum Command {
    Join {
        member: Member,
        reply: oneshot::Sender<Result<(), GroupRefusal>>,
    },
    Hides {
        id: PlayerId,
        hides: HashSet<Who>,
    },
    Look {
        id: PlayerId,
        look: Look,
    },
    /// `by` wants `player` out.
    Remove {
        by: PlayerId,
        player: PlayerId,
    },
    Start {
        by: PlayerId,
    },
    Act {
        by: PlayerId,
        act: Act,
    },
    Leave {
        id: PlayerId,
    },
}

/// Who opens or joins a group, as their connection knows them.
#[derive(Debug)]
pub(crate) struct Newcomer {
    pub(crate) id: PlayerId,
    pub(crate) name: String,
    pub(crate) look: Look,
    pub(crate) who: Who,
    /// Who they do not hear: muted, and blocked either way.
    pub(crate) hides: HashSet<Who>,
    /// What they finished when they came in, for the fight.
    pub(crate) progress: Progress,
    /// The track whose questions they are asked; `None` for the original.
    pub(crate) track: Option<Track>,
}

/// What a group tells one member's connection.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Event {
    /// To pass on as it is.
    Say(ServerMsg),
    /// The result of this player's own answer, and which question it was.
    /// The question's details stay in the server (ADR 050).
    Judged { result: ServerMsg, question: Served },
    /// The fight ended.
    Over(FightOver),
}

/// One member, as the group's task holds them. Dropping it drops the sender,
/// which tells the connection that it is out.
#[derive(Debug)]
struct Member {
    player: Newcomer,
    events: mpsc::Sender<Event>,
}

impl Groups {
    fn lock(&self) -> MutexGuard<'_, HashMap<GroupId, Entry>> {
        // Book ch. 9 (errors): a poisoned lock still holds a usable list.
        self.open.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn lock_accounts(&self) -> MutexGuard<'_, HashMap<i64, usize>> {
        self.accounts.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Whether the account is in a group, or is being let into one.
    pub(crate) fn has_account(&self, account: i64) -> bool {
        self.lock_accounts().contains_key(&account)
    }

    /// Opens a group against `boss` in `arena`, led by `player`, and starts
    /// its task. A group that `player` is about to leave for this one still
    /// counts to the limit, even if they are alone in it.
    fn open(
        self: &Arc<Self>,
        boss: BossId,
        arena: &Arena,
        player: Newcomer,
        setup: FightSetup,
    ) -> Result<Joined, GroupRefusal> {
        let (inbox, commands) = mpsc::unbounded_channel();
        // Counting and adding under one lock: two players who open the last
        // free place at the same moment cannot both get it.
        let mut open = self.lock();
        let here = open
            .values()
            .filter(|entry| entry.arena.same_channel(arena))
            .count();
        if here >= GROUPS_PER_ARENA {
            return Err(GroupRefusal::TooManyGroups);
        }
        let mut id = random_id();
        while open.contains_key(&id) {
            id = random_id();
        }
        open.insert(
            id,
            Entry {
                boss: boss.clone(),
                arena: arena.clone(),
                inbox: inbox.clone(),
            },
        );
        let groups = open.len();
        // From here on, the listing owns the entry. It is made before the
        // lock goes, but it can only be dropped after: it takes the lock.
        let listing = Listing {
            groups: Arc::clone(self),
            id,
            arena: arena.clone(),
        };
        drop(open);
        tracing::info!(groups, "opened a boss group");

        let (joined, events) = Joined::new(self, id, &player, inbox);
        let lobby = Lobby {
            listing,
            boss,
            members: vec![Member { player, events }],
            removed: HashSet::new(),
            shown: None,
            setup,
            fighting: None,
            stale: false,
        };
        // Book ch. 17 (tasks): the task owns the lobby. When it ends, also by
        // a panic or because the server stops, the lobby is dropped with it.
        tokio::spawn(run(lobby, commands));
        Ok(joined)
    }

    /// The boss and the inbox of the group `id`, if it is in `arena`.
    fn find(&self, id: GroupId, arena: &Arena) -> Option<(BossId, mpsc::UnboundedSender<Command>)> {
        let open = self.lock();
        let entry = open.get(&id)?;
        entry
            .arena
            .same_channel(arena)
            .then(|| (entry.boss.clone(), entry.inbox.clone()))
    }
}

/// A group's id says nothing about how many there were (ADR 062).
// Book ch. 3 (integer types): `as u32` keeps the low 32 bits, all random.
fn random_id() -> GroupId {
    GroupId(ws::shuffle_seed() as u32)
}

/// Looks at the server's groups from outside a connection.
#[derive(Debug, Clone)]
pub struct GroupsHandle {
    pub(crate) rooms: Arc<Rooms>,
}

impl GroupsHandle {
    /// How many groups there are, in a lobby or fighting.
    pub fn open(&self) -> usize {
        self.rooms.groups().lock().len()
    }
}

/// A group's place in the registry, and its sign. Dropping it takes both
/// away.
#[derive(Debug)]
struct Listing {
    groups: Arc<Groups>,
    id: GroupId,
    arena: Arena,
}

// Book ch. 15 (Drop): the group's task owns the listing, so however the task
// ends (the last member left, a panic, the server stopping) this runs, and no
// path leaves a sign or an entry behind.
impl Drop for Listing {
    fn drop(&mut self) {
        // The sign goes first, so the room never holds one more than the
        // registry counts. It fails only if the room is gone, sign and all.
        let _ = self.arena.send(room::Command::HideSign { group: self.id });
        self.groups.lock().remove(&self.id);
    }
}

/// One group's state, in the lobby and in a fight.
#[derive(Debug)]
struct Lobby {
    listing: Listing,
    boss: BossId,
    /// In the order they joined. The first one leads, so when the leader
    /// leaves, the oldest member is next.
    members: Vec<Member>,
    /// Who the leader took out, who may not come back to this group.
    removed: HashSet<Who>,
    /// The sign the room was last told.
    shown: Option<GroupSign>,
    setup: FightSetup,
    /// `None` in the lobby.
    fighting: Option<Fighting>,
    /// Whether something in `GroupState` changed since it was last told.
    stale: bool,
}

/// The group's task: it ends when the last member leaves.
// Book ch. 17 (async): it waits for its inbox and, in a fight, for the
// clock. A join that comes after its end is refused: the inbox is closed and
// emptied, which drops the join's `reply`.
async fn run(mut lobby: Lobby, mut commands: mpsc::UnboundedReceiver<Command>) {
    lobby.stale = true;
    lobby.settle();
    while !lobby.members.is_empty() {
        let deadline = lobby.fighting.as_ref().and_then(Fighting::deadline);
        match next_command(&mut commands, deadline).await {
            Ok(Some(command)) => lobby.handle(command),
            // Never comes: the registry holds a sender as long as the lobby
            // lives.
            Ok(None) => break,
            Err(TimeUp) => lobby.time_up(),
        }
        lobby.settle();
    }
    // Book ch. 17 (channels): a send running while the receiver is dropped can
    // leave its message in the channel, which lives as long as any sender. A
    // join would then wait forever for a `reply` that its own sender keeps
    // alive. After `close`, `recv` returns `None` only once every send that
    // got in has arrived, and each `reply` dropped here refuses its join.
    commands.close();
    while commands.recv().await.is_some() {}
}

/// The deadline came before a command did.
#[derive(Debug)]
struct TimeUp;

/// The next command, or `None` once every sender is gone; [`TimeUp`] if
/// `deadline` comes first.
async fn next_command(
    commands: &mut mpsc::UnboundedReceiver<Command>,
    deadline: Option<Instant>,
) -> Result<Option<Command>, TimeUp> {
    // Book ch. 17 (racing futures): the first branch that is ready runs, and
    // the other is dropped. Both can be: an answer waiting as the time ends.
    // `biased` tries them in order, so the answer counts.
    tokio::select! {
        biased;
        command = commands.recv() => Ok(command),
        () = until(deadline) => Err(TimeUp),
    }
}

/// Waits until `deadline`; forever if there is none.
async fn until(deadline: Option<Instant>) {
    match deadline {
        Some(deadline) => tokio::time::sleep_until(deadline).await,
        None => std::future::pending().await,
    }
}

impl Lobby {
    fn handle(&mut self, command: Command) {
        match command {
            Command::Join { member, reply } => {
                let answer = self.join(member);
                // Fails only if the connection is gone. Its `Joined` is gone
                // too, so its `Leave` follows.
                let _ = reply.send(answer);
            }
            // It counts for whoever joins later, and the room for the signs.
            // Two members already together stay so: either may leave.
            Command::Hides { id, hides } => {
                if let Some(member) = self.members.iter_mut().find(|m| m.player.id == id) {
                    member.player.hides = hides;
                }
            }
            Command::Look { id, look } => {
                if let Some(member) = self.members.iter_mut().find(|m| m.player.id == id) {
                    member.player.look = look;
                    self.stale = true;
                }
            }
            Command::Remove { by, player } => {
                if let Err(reason) = self.remove(by, player) {
                    self.refuse(by, reason);
                }
            }
            Command::Start { by } => {
                if let Err(reason) = self.start(by) {
                    self.refuse(by, reason);
                }
            }
            Command::Act { by, act } => {
                if let Err(reason) = self.act(by, act) {
                    self.refuse(by, reason);
                }
            }
            Command::Leave { id } => {
                // Whoever was removed or was too slow is gone already.
                if self.take(id).is_some() {
                    self.stale = true;
                }
            }
        }
    }

    fn join(&mut self, member: Member) -> Result<(), GroupRefusal> {
        let new = &member.player;
        if self.removed.contains(&new.who) {
            return Err(GroupRefusal::Removed);
        }
        // Both directions, with everyone here. The answer is the one a full
        // group gives, so nobody learns of a mute or a block (ADR 027).
        let apart = self
            .members
            .iter()
            .any(|m| m.player.hides.contains(&new.who) || new.hides.contains(&m.player.who));
        if apart || self.fighting.is_some() || self.members.len() >= MAX_PLAYERS {
            return Err(GroupRefusal::NotAvailable);
        }
        self.members.push(member);
        self.stale = true;
        Ok(())
    }

    /// The leader `by` takes `player` out, in the lobby only. Not
    /// themselves: that is leaving.
    fn remove(&mut self, by: PlayerId, player: PlayerId) -> Result<(), GroupRefusal> {
        if self.leader() != Some(by) {
            return Err(GroupRefusal::NotLeader);
        }
        if player == by || self.fighting.is_some() {
            return Err(GroupRefusal::NotAvailable);
        }
        let gone = self.take(player).ok_or(GroupRefusal::NotAvailable)?;
        self.removed.insert(gone.player.who);
        // The last message of their queue. If it does not fit, the queue
        // still ends, which their connection tells them.
        let _ = gone.events.try_send(Event::Say(ServerMsg::GroupRefused {
            reason: GroupRefusal::Removed,
            line: None,
        }));
        self.stale = true;
        Ok(())
    }

    fn leader(&self) -> Option<PlayerId> {
        self.members.first().map(|m| m.player.id)
    }

    // Book ch. 4 (ownership): the member is moved out to the caller, and with
    // it the only sender of their queue.
    fn take(&mut self, id: PlayerId) -> Option<Member> {
        let at = self.members.iter().position(|m| m.player.id == id)?;
        Some(self.members.remove(at))
    }

    /// Tells `id` why their message changed nothing.
    fn refuse(&mut self, id: PlayerId, reason: GroupRefusal) {
        let Some(member) = self.members.iter().find(|m| m.player.id == id) else {
            return;
        };
        let refused = Event::Say(ServerMsg::GroupRefused { reason, line: None });
        if let Err(lost) = member.events.try_send(refused) {
            self.take(id);
            log_slow(usize::from(is_slow(&lost)));
            self.stale = true;
        }
    }

    /// Brings the group up to date after a command or the clock: the seats
    /// of who left, the news, and the fight's next step. It ends when there
    /// is nothing to do but wait.
    fn settle(&mut self) {
        loop {
            self.empty_seats();
            if self.members.is_empty() {
                // The task ends, and the listing hides the sign.
                if let Some(fighting) = self.fighting.take() {
                    fighting.log();
                }
                return;
            }
            // Book ch. 6 (`mem::take`): reads the flag and leaves `false`.
            // Telling the news can lose a slow member, which is news again.
            if std::mem::take(&mut self.stale) {
                self.tell();
            } else if !self.move_on() {
                break;
            }
        }
        self.show_sign();
    }

    /// Sends each member the event `event` makes for them. Those it does not
    /// reach are out of the group.
    // Book ch. 13 (closures): the caller gives a function instead of one
    // event, as some messages are not the same for everyone.
    fn say(&mut self, event: impl Fn(&Member) -> Event) {
        let mut slow = 0;
        let before = self.members.len();
        // Book ch. 8 (vectors): `retain` keeps the members the message
        // reached. `try_send` never waits, so a slow one holds up nobody.
        self.members.retain(|m| match m.events.try_send(event(m)) {
            Ok(()) => true,
            Err(lost) => {
                slow += usize::from(is_slow(&lost));
                false
            }
        });
        log_slow(slow);
        if self.members.len() < before {
            // Those who stay must hear that somebody went.
            self.stale = true;
        }
    }

    /// Tells every member who is in the group now, and what they have left.
    fn tell(&mut self) {
        let Some(leader) = self.leader() else {
            return;
        };
        let state = self.fighting.as_ref().map(Fighting::state);
        let members: Vec<GroupMember> = self
            .members
            .iter()
            .map(|m| {
                let fighting = self.fighting.as_ref();
                let left = fighting.and_then(|fighting| fighting.left_of(m.player.id));
                // In the lobby everyone has all of it, for the next fight.
                let (helps, coffee, counted) = left.unwrap_or((HELPS, true, false));
                GroupMember {
                    id: m.player.id,
                    name: m.player.name.clone(),
                    look: m.player.look,
                    helps,
                    coffee,
                    counted,
                }
            })
            .collect();
        let (group, boss) = (self.listing.id, self.boss.clone());
        self.say(|m| {
            Event::Say(ServerMsg::GroupState {
                group,
                boss: boss.clone(),
                leader,
                you: m.player.id,
                members: members.clone(),
                state,
            })
        });
    }

    /// Tells the room if the group's sign changed. It is closed during a
    /// fight, and open again after it.
    fn show_sign(&mut self) {
        let Some(leader) = self.leader() else {
            return;
        };
        let sign = GroupSign {
            group: self.listing.id,
            leader,
            boss: self.boss.clone(),
            players: u8::try_from(self.members.len()).unwrap_or(u8::MAX),
            open: self.fighting.is_none(),
        };
        if self.shown.as_ref() != Some(&sign) {
            self.shown = Some(sign.clone());
            // Fails only if the room is gone, and then nobody is there.
            let _ = self.listing.arena.send(room::Command::ShowSign { sign });
        }
    }
}

/// Whether the member did not read in time. Otherwise their connection had
/// ended, or left, and its `Leave` is on the way.
fn is_slow(lost: &TrySendError<Event>) -> bool {
    matches!(lost, TrySendError::Full(_))
}

fn log_slow(members: usize) {
    if members > 0 {
        tracing::info!(members, "took slow members out of a boss group");
    }
}

/// One connection's side of the groups: the one it is in, if any.
#[derive(Debug)]
pub(crate) struct GroupLink {
    groups: Arc<Groups>,
    joined: Option<Joined>,
}

/// A place in a group. Dropping it leaves.
#[derive(Debug)]
struct Joined {
    groups: Arc<Groups>,
    group: GroupId,
    id: PlayerId,
    /// `None` for a guest.
    account: Option<i64>,
    inbox: mpsc::UnboundedSender<Command>,
    events: mpsc::Receiver<Event>,
}

impl Joined {
    /// The place of `player` in `group`, and the sender its member answers
    /// with. From here on, the account counts as in a group.
    fn new(
        groups: &Arc<Groups>,
        group: GroupId,
        player: &Newcomer,
        inbox: mpsc::UnboundedSender<Command>,
    ) -> (Joined, mpsc::Sender<Event>) {
        let (sender, events) = mpsc::channel(MEMBER_QUEUE);
        let account = player.who.account();
        if let Some(account) = account {
            // Book ch. 8 (maps): `entry` finds the count or starts it at 0.
            *groups.lock_accounts().entry(account).or_default() += 1;
        }
        let joined = Joined {
            groups: Arc::clone(groups),
            group,
            id: player.id,
            account,
            inbox,
            events,
        };
        (joined, sender)
    }

    fn tell(&self, command: Command) {
        // Fails only if the group just ended, which `next` is about to say.
        let _ = self.inbox.send(command);
    }
}

// Book ch. 15 (Drop): however the place is given up (a `LeaveGroup`, a door, a
// boat, a lesson, a closed socket, a panic of the connection's task), the
// group hears it. Leaving a group that already let this player go does
// nothing.
impl Drop for Joined {
    fn drop(&mut self) {
        self.tell(Command::Leave { id: self.id });
        let Some(account) = self.account else {
            return;
        };
        let mut accounts = self.groups.lock_accounts();
        if let Some(places) = accounts.get_mut(&account) {
            *places -= 1;
            if *places == 0 {
                accounts.remove(&account);
            }
        }
    }
}

impl GroupLink {
    pub(crate) fn new(groups: Arc<Groups>) -> GroupLink {
        GroupLink {
            groups,
            joined: None,
        }
    }

    /// Opens a group against `boss` in `arena` and leaves any other. The
    /// group answers with `GroupState` through [`GroupLink::next`]. A refusal
    /// changes nothing. `setup` is for the group's fights.
    pub(crate) fn open(
        &mut self,
        boss: BossId,
        arena: &Arena,
        player: Newcomer,
        setup: FightSetup,
    ) -> Result<(), GroupRefusal> {
        // Assigning drops the place this connection had, which leaves it.
        self.joined = Some(self.groups.open(boss, arena, player, setup)?);
        Ok(())
    }

    /// The boss of the group `id`, if it is in `arena`.
    pub(crate) fn boss_of(&self, id: GroupId, arena: &Arena) -> Option<BossId> {
        self.groups.find(id, arena).map(|(boss, _)| boss)
    }

    /// Joins the group `id` in `arena`, leaving any other, as
    /// [`GroupLink::open`] does.
    pub(crate) async fn join(
        &mut self,
        id: GroupId,
        arena: &Arena,
        player: Newcomer,
    ) -> Result<(), GroupRefusal> {
        // Already in it: joining again would only lose the place.
        if self.joined.as_ref().is_some_and(|j| j.group == id) {
            return Err(GroupRefusal::NotAvailable);
        }
        let (_, inbox) = self
            .groups
            .find(id, arena)
            .ok_or(GroupRefusal::NotAvailable)?;
        // The place is made before asking. If this connection ends while it
        // waits for the answer, dropping the place leaves the group.
        let (joined, events) = Joined::new(&self.groups, id, &player, inbox);
        let (reply, answer) = oneshot::channel();
        joined.tell(Command::Join {
            member: Member { player, events },
            reply,
        });
        // Book ch. 16 (oneshot): `Err` means the group ended before it read
        // the request, as when its last member left at the same moment.
        answer.await.unwrap_or(Err(GroupRefusal::NotAvailable))?;
        self.joined = Some(joined);
        Ok(())
    }

    /// The leader takes `player` out. The group answers, as for
    /// [`GroupLink::start`]; `Err` when this connection has no group.
    pub(crate) fn remove(&self, player: PlayerId) -> Result<(), GroupRefusal> {
        let joined = self.joined()?;
        joined.tell(Command::Remove {
            by: joined.id,
            player,
        });
        Ok(())
    }

    /// The leader starts the fight.
    pub(crate) fn start(&self) -> Result<(), GroupRefusal> {
        let joined = self.joined()?;
        joined.tell(Command::Start { by: joined.id });
        Ok(())
    }

    /// Plays: the group's task judges it and answers.
    pub(crate) fn act(&self, act: Act) -> Result<(), GroupRefusal> {
        let joined = self.joined()?;
        joined.tell(Command::Act { by: joined.id, act });
        Ok(())
    }

    fn joined(&self) -> Result<&Joined, GroupRefusal> {
        self.joined.as_ref().ok_or(GroupRefusal::NoGroup)
    }

    pub(crate) fn in_group(&self) -> bool {
        self.joined.is_some()
    }

    /// Leaves the group, if there is one, whatever the reason.
    pub(crate) fn leave(&mut self) {
        // Book ch. 15 (Drop): dropping the place is what leaves.
        self.joined = None;
    }

    /// Who this player does not hear changed.
    pub(crate) fn set_hides(&self, hides: HashSet<Who>) {
        if let Some(joined) = &self.joined {
            joined.tell(Command::Hides {
                id: joined.id,
                hides,
            });
        }
    }

    /// This player looks different now.
    pub(crate) fn set_look(&self, look: Look) {
        if let Some(joined) = &self.joined {
            joined.tell(Command::Look {
                id: joined.id,
                look,
            });
        }
    }

    /// The next event for this player; never, outside a group. When the
    /// group let them go, that is the last one and they are out.
    // Book ch. 17 (async): `recv` loses nothing when `select!` drops this
    // future because another branch was ready first.
    pub(crate) async fn next(&mut self) -> Event {
        let Some(joined) = &mut self.joined else {
            return std::future::pending().await;
        };
        // `None`: this player was too slow, or the group's task failed.
        let gone = Event::Say(ServerMsg::GroupRefused {
            reason: GroupRefusal::NoGroup,
            line: None,
        });
        let event = joined.events.recv().await.unwrap_or(gone);
        if matches!(
            event,
            Event::Say(ServerMsg::GroupRefused {
                reason: GroupRefusal::Removed | GroupRefusal::NoGroup | GroupRefusal::Away,
                ..
            })
        ) {
            self.joined = None;
        }
        event
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use futures_util::FutureExt;
    use lambdaria_shared::content::Lang;
    use tokio::time::timeout;

    use super::*;

    /// Far longer than any message takes: only a missing one waits so long.
    pub(super) const LIMIT: Duration = Duration::from_secs(20);

    /// A room's inbox, whose commands the test reads itself.
    pub(super) fn arena() -> (Arena, mpsc::UnboundedReceiver<room::Command>) {
        mpsc::unbounded_channel()
    }

    pub(super) fn golem() -> BossId {
        BossId::new("jvm-golem").unwrap()
    }

    pub(super) fn player(id: u32) -> Newcomer {
        Newcomer {
            id: PlayerId(id),
            name: crate::guest::name(),
            look: crate::guest::look(),
            who: Who::Guest(PlayerId(id)),
            hides: HashSet::new(),
            progress: Progress::default(),
            track: None,
        }
    }

    /// No content: for a group that never fights.
    fn setup() -> FightSetup {
        FightSetup {
            catalog: None,
            lang: Lang::Pt,
            turn: LIMIT,
            result: LIMIT,
        }
    }

    fn hiding(id: u32, hidden: u32) -> Newcomer {
        Newcomer {
            hides: HashSet::from([Who::Guest(PlayerId(hidden))]),
            ..player(id)
        }
    }

    pub(super) async fn next(link: &mut GroupLink) -> ServerMsg {
        match timeout(LIMIT, link.next()).await.expect("a message") {
            Event::Say(msg) => msg,
            other => panic!("expected a message, got {other:?}"),
        }
    }

    /// The next message, which must be a `GroupState`: the group and its
    /// members, in order.
    pub(super) async fn state(link: &mut GroupLink) -> (GroupId, Vec<u32>) {
        match next(link).await {
            ServerMsg::GroupState {
                group,
                leader,
                members,
                ..
            } => {
                let ids: Vec<u32> = members.iter().map(|m| m.id.0).collect();
                assert_eq!(ids.first(), Some(&leader.0));
                (group, ids)
            }
            other => panic!("expected GroupState, got {other:?}"),
        }
    }

    pub(super) fn refused(reason: GroupRefusal) -> ServerMsg {
        ServerMsg::GroupRefused { reason, line: None }
    }

    /// [`GroupLink::join`], which must be answered: a lost request fails the
    /// test here instead of hanging it.
    // Book ch. 17 (futures): `timeout` can cut it off because it yields while
    // it waits.
    async fn join(
        link: &mut GroupLink,
        group: GroupId,
        arena: &Arena,
        player: Newcomer,
    ) -> Result<(), GroupRefusal> {
        timeout(LIMIT, link.join(group, arena, player))
            .await
            .expect("an answer to the join")
    }

    /// A group led by player 1, whose first state was read.
    pub(super) async fn opened(groups: &Arc<Groups>, arena: &Arena) -> (GroupLink, GroupId) {
        let mut link = GroupLink::new(Arc::clone(groups));
        link.open(golem(), arena, player(1), setup()).unwrap();
        let (group, ids) = state(&mut link).await;
        assert_eq!(ids, [1]);
        (link, group)
    }

    /// Waits until no group is left. The room's commands end with the sign
    /// hidden, for each group that ever showed one.
    pub(super) async fn nothing_left(
        groups: &Groups,
        room: &mut mpsc::UnboundedReceiver<room::Command>,
    ) {
        timeout(LIMIT, async {
            while !groups.lock().is_empty() {
                tokio::time::sleep(Duration::from_millis(5)).await;
            }
        })
        .await
        .expect("the registry empties");
        // `HideSign` is sent before the entry goes, so it is here already.
        assert!(signs_left(room).is_empty());
    }

    /// With a command waiting and the time over, the command comes first.
    #[tokio::test(start_paused = true)]
    async fn a_command_that_waits_goes_before_the_clock() {
        let (inbox, mut commands) = mpsc::unbounded_channel();
        let past = Instant::now();
        // Tokio's timer goes past that moment too, not only the clock: a new
        // `sleep_until(past)` is then ready the first time it is polled.
        tokio::time::sleep(Duration::from_millis(5)).await;
        // `now_or_never` polls once. So the clock's branch is ready at once,
        // and below both are.
        let empty = next_command(&mut commands, Some(past)).now_or_never();
        assert!(matches!(empty, Some(Err(TimeUp))), "{empty:?}");
        // A `select!` that is not `biased` picks the inbox first by chance,
        // half of the times. Forty times in a row it practically cannot.
        for _ in 0..40 {
            inbox.send(Command::Leave { id: PlayerId(1) }).unwrap();
            let next = next_command(&mut commands, Some(past)).await;
            assert!(matches!(next, Ok(Some(Command::Leave { .. }))), "{next:?}");
        }
    }

    pub(super) fn signs_left(
        room: &mut mpsc::UnboundedReceiver<room::Command>,
    ) -> HashSet<GroupId> {
        let mut signs = HashSet::new();
        while let Ok(command) = room.try_recv() {
            match command {
                room::Command::ShowSign { sign } => {
                    signs.insert(sign.group);
                }
                room::Command::HideSign { group } => {
                    signs.remove(&group);
                }
                other => panic!("a group sent {other:?}"),
            }
        }
        signs
    }

    /// The duel invites ask this: an account counts from the moment it asks
    /// for a place until it gives the last one up.
    #[tokio::test]
    async fn an_account_counts_while_it_has_a_place() {
        const ANA: i64 = 7;
        let groups = Arc::new(Groups::default());
        let (arena, _room) = arena();
        let (_leader, group) = opened(&groups, &arena).await;
        let ana = || Newcomer {
            who: Who::Account(ANA),
            ..player(2)
        };
        let mut link = GroupLink::new(Arc::clone(&groups));

        // A refused one leaves no trace.
        let (elsewhere, _other_room) = mpsc::unbounded_channel();
        let refusal = join(&mut link, group, &elsewhere, ana()).await;
        assert_eq!(refusal, Err(GroupRefusal::NotAvailable));
        assert!(!groups.has_account(ANA));

        join(&mut link, group, &arena, ana()).await.unwrap();
        assert!(groups.has_account(ANA));
        // From one group to another, she is never out.
        link.open(golem(), &arena, ana(), setup()).unwrap();
        assert!(groups.has_account(ANA));
        link.leave();
        assert!(!groups.has_account(ANA));
        assert!(groups.lock_accounts().is_empty());
    }

    #[tokio::test]
    async fn the_oldest_member_leads_when_the_leader_leaves() {
        let groups = Arc::new(Groups::default());
        let (arena, mut room) = arena();
        let (mut one, group) = opened(&groups, &arena).await;
        let mut two = GroupLink::new(Arc::clone(&groups));
        let mut three = GroupLink::new(Arc::clone(&groups));
        join(&mut two, group, &arena, player(2)).await.unwrap();
        join(&mut three, group, &arena, player(3)).await.unwrap();
        assert_eq!(state(&mut two).await.1, [1, 2]);
        assert_eq!(state(&mut two).await.1, [1, 2, 3]);
        assert_eq!(signs_left(&mut room), HashSet::from([group]));

        one.leave();
        assert_eq!(state(&mut two).await.1, [2, 3]);
        // The new leader has the leader's rights.
        two.remove(PlayerId(3)).unwrap();
        assert_eq!(state(&mut two).await.1, [2]);
        assert_eq!(state(&mut three).await.1, [1, 2, 3]);
        assert_eq!(state(&mut three).await.1, [2, 3]);
        assert_eq!(next(&mut three).await, refused(GroupRefusal::Removed));
        assert!(!three.in_group());
        assert_eq!(
            join(&mut three, group, &arena, player(3)).await,
            Err(GroupRefusal::Removed)
        );

        two.leave();
        nothing_left(&groups, &mut room).await;
    }

    #[tokio::test]
    async fn full_gone_elsewhere_and_hidden_are_refused_alike() {
        let groups = Arc::new(Groups::default());
        let (arena, mut room) = arena();
        let (one, group) = opened(&groups, &arena).await;
        let mut two = GroupLink::new(Arc::clone(&groups));
        join(&mut two, group, &arena, player(2)).await.unwrap();

        // The hides of the newcomer, then of a member who does not lead.
        let mut late = GroupLink::new(Arc::clone(&groups));
        let no = Err(GroupRefusal::NotAvailable);
        assert_eq!(join(&mut late, group, &arena, hiding(9, 2)).await, no);
        two.set_hides(HashSet::from([Who::Guest(PlayerId(9))]));
        assert_eq!(join(&mut late, group, &arena, player(9)).await, no);
        two.set_hides(HashSet::new());

        // Another arena, and an id nobody has.
        let (other, _other_room) = mpsc::unbounded_channel();
        assert_eq!(join(&mut late, group, &other, player(9)).await, no);
        assert_eq!(late.boss_of(group, &other), None);
        let nobody = GroupId(group.0.wrapping_add(1));
        assert_eq!(join(&mut late, nobody, &arena, player(9)).await, no);

        // Two at once for the last place: one gets it.
        let mut three = GroupLink::new(Arc::clone(&groups));
        join(&mut three, group, &arena, player(3)).await.unwrap();
        let mut four = GroupLink::new(Arc::clone(&groups));
        let (a, b) = tokio::join!(
            join(&mut four, group, &arena, player(4)),
            join(&mut late, group, &arena, player(9)),
        );
        assert_ne!(a.is_ok(), b.is_ok());
        assert_eq!(a.and(b), no);

        drop((one, two, three, four, late));
        nothing_left(&groups, &mut room).await;
    }

    #[tokio::test]
    async fn an_arena_takes_eight_groups_and_another_arena_its_own() {
        let groups = Arc::new(Groups::default());
        let (arena, mut room) = arena();
        let mut links = Vec::new();
        for id in 0..8 {
            let mut link = GroupLink::new(Arc::clone(&groups));
            link.open(golem(), &arena, player(id), setup()).unwrap();
            links.push(link);
        }
        let mut ninth = GroupLink::new(Arc::clone(&groups));
        assert_eq!(
            ninth.open(golem(), &arena, player(9), setup()),
            Err(GroupRefusal::TooManyGroups)
        );
        let (other, mut other_room) = mpsc::unbounded_channel();
        ninth.open(golem(), &other, player(9), setup()).unwrap();
        drop((links, ninth));
        nothing_left(&groups, &mut room).await;
        assert!(signs_left(&mut other_room).is_empty());
    }

    #[tokio::test]
    async fn one_group_per_connection_and_a_refusal_keeps_it() {
        let groups = Arc::new(Groups::default());
        let (arena, mut room) = arena();
        let (mut one, first) = opened(&groups, &arena).await;
        // Joining the group one is in, or one that is not there.
        for group in [first, GroupId(first.0.wrapping_add(1))] {
            assert_eq!(
                join(&mut one, group, &arena, player(1)).await,
                Err(GroupRefusal::NotAvailable)
            );
        }
        assert!(one.in_group());
        one.open(golem(), &arena, player(1), setup()).unwrap();
        let (second, ids) = state(&mut one).await;
        assert_ne!(first, second);
        assert_eq!(ids, [1]);
        timeout(LIMIT, async {
            while groups.lock().contains_key(&first) {
                tokio::time::sleep(Duration::from_millis(5)).await;
            }
        })
        .await
        .expect("the first group ends");
        one.leave();
        nothing_left(&groups, &mut room).await;
    }

    #[tokio::test]
    async fn only_the_leader_removes_and_starts() {
        let groups = Arc::new(Groups::default());
        let (arena, _room) = arena();
        let (mut one, group) = opened(&groups, &arena).await;
        one.start().unwrap();
        assert_eq!(next(&mut one).await, refused(GroupRefusal::NeedTwo));
        let mut two = GroupLink::new(Arc::clone(&groups));
        assert_eq!(two.start(), Err(GroupRefusal::NoGroup));
        assert_eq!(two.remove(PlayerId(1)), Err(GroupRefusal::NoGroup));
        join(&mut two, group, &arena, player(2)).await.unwrap();
        state(&mut one).await;
        state(&mut two).await;

        two.start().unwrap();
        assert_eq!(next(&mut two).await, refused(GroupRefusal::NotLeader));
        two.remove(PlayerId(1)).unwrap();
        assert_eq!(next(&mut two).await, refused(GroupRefusal::NotLeader));
        // The leader removes neither a stranger nor themselves.
        for id in [7, 1] {
            one.remove(PlayerId(id)).unwrap();
            assert_eq!(next(&mut one).await, refused(GroupRefusal::NotAvailable));
        }
    }

    /// Whoever does not read is taken out after 32 messages, and the others
    /// go on.
    #[tokio::test]
    async fn a_slow_member_is_out_and_the_group_goes_on() {
        let groups = Arc::new(Groups::default());
        let (arena, mut room) = arena();
        let (mut one, group) = opened(&groups, &arena).await;
        let mut slow = GroupLink::new(Arc::clone(&groups));
        join(&mut slow, group, &arena, player(2)).await.unwrap();
        assert_eq!(state(&mut one).await.1, [1, 2]);

        // Each visit is news twice; the leader reads all of it.
        let mut visits = 0;
        loop {
            visits += 1;
            assert!(visits <= MEMBER_QUEUE, "the slow member is still in");
            let mut visitor = GroupLink::new(Arc::clone(&groups));
            join(&mut visitor, group, &arena, player(3)).await.unwrap();
            while !state(&mut one).await.1.contains(&3) {}
            visitor.leave();
            let mut ids = state(&mut one).await.1;
            while ids.contains(&3) {
                ids = state(&mut one).await.1;
            }
            if ids == [1] {
                break;
            }
        }
        for _ in 0..MEMBER_QUEUE {
            state(&mut slow).await;
        }
        assert_eq!(next(&mut slow).await, refused(GroupRefusal::NoGroup));
        assert!(!slow.in_group());
        assert!(one.in_group());

        one.leave();
        nothing_left(&groups, &mut room).await;
    }

    /// A refusal that does not fit takes its member out at once: the others
    /// are never told again that they are here.
    #[tokio::test]
    async fn a_member_too_slow_for_a_refusal_is_out() {
        let groups = Arc::new(Groups::default());
        let (arena, _room) = arena();
        let (mut one, group) = opened(&groups, &arena).await;
        let mut slow = GroupLink::new(Arc::clone(&groups));
        join(&mut slow, group, &arena, player(2)).await.unwrap();
        assert_eq!(state(&mut one).await.1, [1, 2]);

        // Their queue holds the state above, so the last refusal is one too
        // many.
        for _ in 0..MEMBER_QUEUE {
            slow.remove(PlayerId(1)).unwrap();
        }
        assert_eq!(state(&mut one).await.1, [1]);

        assert_eq!(state(&mut slow).await.1, [1, 2]);
        for _ in 1..MEMBER_QUEUE {
            assert_eq!(next(&mut slow).await, refused(GroupRefusal::NotLeader));
        }
        assert_eq!(next(&mut slow).await, refused(GroupRefusal::NoGroup));
        assert!(!slow.in_group());
        assert!(one.in_group());
    }

    /// The last member leaves as somebody joins, on two threads: the join
    /// gets the group or is refused, and never a group that is not there.
    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn joining_as_the_last_member_leaves_leaves_nothing_behind() {
        let groups = Arc::new(Groups::default());
        let (arena, mut room) = arena();
        // The two only sometimes cross, so they get many chances to.
        for _ in 0..1000 {
            let (one, group) = opened(&groups, &arena).await;
            let mut two = GroupLink::new(Arc::clone(&groups));
            let leaving = tokio::spawn(async move { drop(one) });
            match join(&mut two, group, &arena, player(2)).await {
                Ok(()) => {
                    // In for good: the states end with this player alone.
                    while state(&mut two).await.1 != [2] {}
                }
                Err(reason) => {
                    assert_eq!(reason, GroupRefusal::NotAvailable);
                    assert!(!two.in_group());
                }
            }
            leaving.await.unwrap();
        }
        nothing_left(&groups, &mut room).await;
    }

    /// The connection's task stops while it waits for the group's answer:
    /// the place it asked for is given back.
    #[tokio::test]
    async fn a_join_nobody_waits_for_gives_the_place_back() {
        let groups = Arc::new(Groups::default());
        let (arena, mut room) = arena();
        let (mut one, group) = opened(&groups, &arena).await;
        let mut two = GroupLink::new(Arc::clone(&groups));
        {
            // On this test's one thread, the first poll sends the request
            // and the group cannot have answered yet.
            let join = two.join(group, &arena, player(2));
            tokio::select! {
                biased;
                _ = join => panic!("the group cannot have answered"),
                () = std::future::ready(()) => {}
            }
        }
        assert!(!two.in_group());
        assert_eq!(state(&mut one).await.1, [1, 2]);
        assert_eq!(state(&mut one).await.1, [1]);
        one.leave();
        nothing_left(&groups, &mut room).await;
    }

    /// A task that is stopped from outside drops what it owns, as one that
    /// panics does.
    #[test]
    fn a_task_that_is_cut_short_leaves_nothing_behind() {
        let groups = Arc::new(Groups::default());
        let (arena, mut room) = arena();
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();
        let (link, group) = runtime.block_on(opened(&groups, &arena));
        assert_eq!(signs_left(&mut room), HashSet::from([group]));
        drop(runtime);
        assert!(groups.lock().is_empty());
        assert!(matches!(
            room.try_recv(),
            Ok(room::Command::HideSign { group: gone }) if gone == group
        ));
        drop(link);
    }
}
