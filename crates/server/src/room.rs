//! A room as a Tokio task (ADR 010): it owns its members and their
//! positions, and nothing else can touch them. Connections talk to it by
//! sending [`Command`]s to its inbox; it answers through each member's own
//! outbox.

use std::collections::{BTreeMap, HashMap, HashSet, VecDeque};
use std::time::Duration;

use lambdaria_shared::content::IslandRef;
use lambdaria_shared::map::{Link, Map, spawn_of};
use lambdaria_shared::path::{is_valid_step, steps_walked, tile_after, walk_ms};
use lambdaria_shared::protocol::{
    Gesture, GroupId, GroupSign, Look, MAX_PATH, MasterId, MessageId, MessagePlace, PlayerId,
    PlayerView, RoomKind, RoomName, STEP_EARLY_SLACK_MS, SailRefusal, ServerMsg, TilePos,
};
use lambdaria_shared::walk::walk_path;
use lambdaria_shared::world::{Barred, Place, map_of};
use tokio::sync::mpsc::error::TrySendError;
use tokio::sync::{mpsc, oneshot};
use tokio::time::Instant;

use crate::safety::Who;

/// What a connection asks the room to do.
// Book ch. 6 (enums): one variant per request, each carrying exactly the
// data that request needs; `Room::handle_at` must match every one.
#[derive(Debug)]
pub enum Command {
    /// A guest arrives, at the free tile nearest `at` (the room's spawn when
    /// `None`). The room answers through `outbox`, starting with `Welcome`.
    Join {
        id: PlayerId,
        name: String,
        look: Look,
        at: Option<TilePos>,
        outbox: mpsc::Sender<ServerMsg>,
        /// The account behind the player, or the guest (ADR 027).
        who: Who,
        /// Who this player does not hear.
        hides: HashSet<Who>,
        /// Whether the chat announces the arrival; `false` when the
        /// player is only back (see `rooms::announces_arrival`).
        announce: bool,
        /// The master whose lesson the player has open, carried from the
        /// room they come from (M7).
        studying: Option<MasterId>,
    },
    /// Sends the member `id` the room's `Welcome` and hidden list again,
    /// as on arrival. Nothing moves and the others hear nothing.
    Resync {
        id: PlayerId,
    },
    /// The guest's connection closed.
    Leave {
        id: PlayerId,
    },
    MoveTo {
        id: PlayerId,
        to: TilePos,
    },
    Step {
        id: PlayerId,
        to: TilePos,
        seq: u32,
    },
    /// Go through the door on the tile the room has the guest on. On a
    /// linked door the room lets the guest go and hands them back through
    /// `reply` as an [`Exit`]; otherwise it sends `Corrected` and replies
    /// why not.
    UseDoor {
        id: PlayerId,
        /// Whether the connection may open this island's arena door
        /// (`world::may_enter` for the arena, ADR 040), judged with its
        /// progress, which the room does not have. Only an arena door reads
        /// it.
        arena: Result<(), Barred>,
        // Book ch. 16 (channels): a oneshot channel carries exactly one
        // answer back to the one connection waiting for it.
        reply: oneshot::Sender<Result<Exit, DoorRefused>>,
    },
    /// An invite (M5): let the member go to `to` from wherever they stand.
    /// No tile is checked; the connection and the directory already
    /// judged the move. `None` for a member the room does not know.
    Depart {
        id: PlayerId,
        to: Destination,
        reply: oneshot::Sender<Option<Exit>>,
    },
    /// Sail to `to` from the sailing point the room has the guest on
    /// (ADR 040). The connection has already judged `to` with
    /// `world::may_enter`; the room checks the tile and that the walk is
    /// over. Accepted, the guest leaves and comes back through `reply` as
    /// an [`Exit`]; refused, the room sends `SailRefused { NotAtDock }` and
    /// `Corrected`, and replies `None`.
    Sail {
        id: PlayerId,
        to: Place,
        reply: oneshot::Sender<Option<Exit>>,
    },
    Sit {
        id: PlayerId,
        at: TilePos,
    },
    Gesture {
        id: PlayerId,
        gesture: Gesture,
    },
    /// A chat message the connection has already checked and stored
    /// (ADR 025): the room only broadcasts it, so it never waits for the
    /// database.
    Say {
        id: PlayerId,
        msg: MessageId,
        text: String,
        at: u64,
    },
    /// The member `id` is typing (the typing indicator). Relayed like a
    /// `Say`, but never back to the typist, and never stored.
    Typing {
        id: PlayerId,
    },
    /// `id` asked for help in the lesson of `master` (M7). Each connection
    /// that gets it decides whether its player reads it.
    HelpWanted {
        id: PlayerId,
        master: MasterId,
        chapter: u8,
    },
    /// Who the member `id` is, for a mute or a block the connection is
    /// about to apply (ADR 027). `None` for an id not in this room.
    Identify {
        id: PlayerId,
        reply: oneshot::Sender<Option<Who>>,
    },
    /// Which members of the room are among `accounts`, such as a player's
    /// friends (ADR 055).
    Among {
        accounts: HashSet<Who>,
        reply: oneshot::Sender<Vec<PlayerId>>,
    },
    /// The member `id` does not hear `hides` from now on. The room answers
    /// with a fresh `Hidden`.
    SetHides {
        id: PlayerId,
        hides: HashSet<Who>,
    },
    /// The member `id` looks like this from now on (ADR 060). Everyone in
    /// the room, the member included, is told.
    SetLook {
        id: PlayerId,
        look: Look,
    },
    /// The member `id` has the lesson of `master` open from now on, or none
    /// (M7). Those who hear them are told, and so is whoever arrives later.
    Studying {
        id: PlayerId,
        master: Option<MasterId>,
    },
    /// A boss group in this arena opened or changed (ADR 062). The room
    /// shows its sign to whoever may see it, and never waits for the group.
    ShowSign {
        sign: GroupSign,
    },
    /// The group ended, and its sign goes away.
    HideSign {
        group: GroupId,
    },
    /// A moderator hid the chat message `msg` (ADR 066). Everyone here but its
    /// author is told, whether or not they had it: the room keeps no messages,
    /// so it cannot know.
    HideMessage {
        msg: MessageId,
        author: Who,
    },
}

/// A guest who went through a door or sailed: who they are, their outbox,
/// and where they go. The connection takes it to the directory, which puts
/// the guest in the next room (`Rooms::go_through`).
// Book ch. 4 (ownership): the outbox's sender moves out of the room inside
// this struct, so the guest's connection keeps the same queue, and the old
// room can no longer send to it.
#[derive(Debug)]
pub struct Exit {
    pub name: String,
    pub look: Look,
    pub outbox: mpsc::Sender<ServerMsg>,
    /// Who the player is and who they do not hear travel with them, like
    /// the outbox, so a mute holds in the next room too (ADR 027).
    pub who: Who,
    pub hides: HashSet<Who>,
    /// The lesson they have open, which a door or a boat does not close.
    pub studying: Option<MasterId>,
    pub to: Destination,
}

/// Where a guest who left a room goes: a room of their plaza, and the tile
/// to land on there.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Destination {
    pub kind: RoomKind,
    /// For an island or an arena, which island; `None` otherwise.
    pub island: Option<IslandRef>,
    /// The tile a door's link names, or `None` to land where the room
    /// receives boats: an island's spawn, the plaza's dock.
    pub at: Option<TilePos>,
}

impl Destination {
    /// Where a boat to `place` goes, or `None` for an arena, which is
    /// entered only through its island's door.
    pub fn by_boat(place: &Place) -> Option<Destination> {
        // Book ch. 6 (match): every kind of place is named, so a new one
        // must say whether a boat goes there.
        let (kind, island) = match place {
            Place::Plaza => (RoomKind::Plaza, None),
            Place::Island(island) => (RoomKind::Island, Some(island.clone())),
            Place::Arena(_) => return None,
        };
        Some(Destination {
            kind,
            island,
            at: None,
        })
    }

    /// The place this destination is, if it is one: the plaza, an island
    /// or an arena (an interior, such as the study room, is not a place).
    pub fn place(&self) -> Option<Place> {
        match (self.kind, &self.island) {
            (RoomKind::Plaza, _) => Some(Place::Plaza),
            (RoomKind::Island, Some(island)) => Some(Place::Island(island.clone())),
            (RoomKind::Arena, Some(island)) => Some(Place::Arena(island.clone())),
            _ => None,
        }
    }
}

/// Where the door `link` leads from the room `from`, or `None` for a link
/// to a map no room is made for. In the plaza and its interiors, a link
/// names its room by map (`RoomKind::of_map`). On an island or in its
/// arena, the island's own maps lead to its own rooms: the arena door to
/// the island's arena, the arena's way out back to the island. Asking
/// from the room keeps one generic map (M4 Task 17) usable by many
/// islands.
pub fn door_destination(from: &RoomName, link: &Link) -> Option<Destination> {
    let (kind, island) = match &from.place {
        Some(island) => {
            let arena = Place::Arena(island.clone());
            let isle = Place::Island(island.clone());
            let kind = if map_of(&arena) == Some(link.map.as_str()) {
                RoomKind::Arena
            } else if map_of(&isle) == Some(link.map.as_str()) {
                RoomKind::Island
            } else {
                return None;
            };
            (kind, Some(island.clone()))
        }
        None => (RoomKind::of_map(&link.map)?, None),
    };
    Some(Destination {
        kind,
        island,
        at: Some(link.at),
    })
}

/// Starts a room task and returns its inbox. The task ends when every
/// sender of the inbox is gone.
pub fn spawn(name: RoomName, map: &'static Map) -> mpsc::UnboundedSender<Command> {
    // Book ch. 16 (channels): many connections send into one inbox, and
    // only the room task receives. The inbox is unbounded, but its senders
    // are not: a connection sends at most a join, a leave and the moves its
    // rate limit allows (ADR 010).
    let (inbox, mut commands) = mpsc::unbounded_channel();
    let mut room = Room::new(name, map);
    // Book ch. 17 (async tasks): `tokio::spawn` runs the room on its own,
    // next to every connection. Book ch. 16 (Send): the task may move
    // between threads, so everything it owns must be `Send`; the compiler
    // checks that here.
    tokio::spawn(async move {
        while let Some(command) = commands.recv().await {
            room.handle(command);
        }
    });
    inbox
}

/// One member as the room sees them.
#[derive(Debug)]
struct Member {
    /// `view.pos` is where the member stands, or where their walk ends.
    view: PlayerView,
    outbox: mpsc::Sender<ServerMsg>,
    /// The last `Step` seq handled, for `Corrected`.
    last_seq: u32,
    /// The last walk the room accepted, so it knows which tile the member
    /// has reached by now. `None` until the first move.
    walk: Option<Walk>,
    who: Who,
    /// Whose chat and gestures this member does not get (ADR 027).
    // Book ch. 8 (HashSet): "is the sender in here?" is one lookup, however
    // many players the member muted.
    hides: HashSet<Who>,
    /// The group signs this member was last shown, in group order.
    signs: Vec<GroupSign>,
}

impl Member {
    /// The tile the member is on at `now`: the tile of their walk they
    /// stand on or have just entered, or `view.pos` once it is over.
    fn tile(&self, now: Instant) -> TilePos {
        self.walk
            .as_ref()
            .map_or(self.view.pos, |walk| walk.tile(now))
    }

    /// The earliest a new walk may start at `now`: now, or the start of the
    /// walk in progress if that is still to come (a key step taken a little
    /// early, see `step_start`). Until then the walker is still on the way
    /// to that walk's first tile, so nothing may leave from there sooner.
    fn earliest_start(&self, now: Instant) -> Instant {
        self.walk.as_ref().map_or(now, |walk| walk.start.max(now))
    }

    /// Whether the member has finished their walk at `now` and stands on
    /// `view.pos`, give or take `STEP_EARLY_SLACK`, as for a key step: the
    /// client sends a door or a seat request when its own animation
    /// arrives, a little ahead of the server's clock.
    fn arrived(&self, now: Instant) -> bool {
        self.walk
            .as_ref()
            .is_none_or(|walk| now + STEP_EARLY_SLACK >= walk.arrival())
    }

    /// Where and when a key step arriving at `now` starts, or `None` when
    /// it comes too early: the walker can't have reached the tile it
    /// steps from at walking speed.
    ///
    /// - Mid-walk, before the last step: from the current tile, like a
    ///   re-route, and no sooner than that walk starts (`earliest_start`).
    ///   A walk still to come has not left its first tile, `walk.from`.
    /// - On the last step of a walk, or after it: from the walk's end, once
    ///   the walker gets there. A step up to `STEP_EARLY_SLACK` early is
    ///   accepted, and starts when the walk ends, not when it arrived, so
    ///   held-key steps chain however the network delays them, and still
    ///   never go faster than walking speed.
    /// - Standing: from where the member stands, now.
    // Book ch. 5 (methods): `&self` borrows the member to read it; the
    // caller decides what to change. Book ch. 19 (match guards) and
    // ch. 6 (`Option`): `if` on an arm picks it only while the walk is not
    // on its last step, and `bool::then` turns the speed check into `Some`
    // or `None`.
    fn step_start(&self, now: Instant) -> Option<(TilePos, Instant)> {
        match &self.walk {
            Some(walk) if !walk.on_last_step(now) => {
                Some((walk.tile(now), self.earliest_start(now)))
            }
            Some(walk) => {
                let arrival = walk.arrival();
                (now + STEP_EARLY_SLACK >= arrival).then(|| (self.view.pos, arrival.max(now)))
            }
            None => Some((self.view.pos, now)),
        }
    }
}

/// How early a key step may arrive before the walk it follows ends
/// ([`STEP_EARLY_SLACK_MS`], shared with the client, says why 100 ms).
///
/// It is not a speed bonus: an early step starts when the walk before it
/// ends, so the slack lets a walker be ahead of the clock by at most
/// 100 ms, once, never walk faster than 4 tiles a second.
const STEP_EARLY_SLACK: Duration = Duration::from_millis(STEP_EARLY_SLACK_MS);

/// A walk the room accepted: the tile it starts from, its path, and when
/// it started. Nothing ticks it: the tile reached is worked out from the
/// time whenever a move needs it (ADR 011).
#[derive(Debug)]
struct Walk {
    from: TilePos,
    path: Vec<TilePos>,
    start: Instant,
}

impl Walk {
    /// Whole steps taken by `now`, at the shared walking speed (a
    /// diagonal step takes `DIAGONAL_STEP_MS`, see `path::step_ms`).
    fn steps(&self, now: Instant) -> usize {
        // `saturating_duration_since` gives zero instead of panicking if
        // `now` is somehow before `start`. Whole microseconds over 1000
        // give the ms exactly at a step's end (354 ms is 354.0, never
        // 353.999...).
        let elapsed = now.saturating_duration_since(self.start);
        steps_walked(self.from, &self.path, elapsed.as_micros() as f64 / 1000.0)
    }

    /// The tile this walk is on at `now` (see `path::tile_after`).
    fn tile(&self, now: Instant) -> TilePos {
        tile_after(self.from, &self.path, self.steps(now))
    }

    /// Whether the walker is entering the last tile, or has arrived.
    fn on_last_step(&self, now: Instant) -> bool {
        self.steps(now) + 1 >= self.path.len()
    }

    /// When the walker reaches the last tile, at the shared walking speed:
    /// the time of each step added up (`path::walk_ms`).
    fn arrival(&self) -> Instant {
        self.start + Duration::from_millis(walk_ms(self.from, &self.path))
    }
}

/// The room's state. Every method is plain, synchronous Rust, so the tests
/// drive it directly without a runtime.
#[derive(Debug)]
pub struct Room {
    name: RoomName,
    map: &'static Map,
    // Book ch. 8 (HashMap): members by id, so a command finds its member
    // without searching.
    members: HashMap<PlayerId, Member>,
    /// The signs of the boss groups in this arena (ADR 062), as the groups
    /// sent them. Empty in every other room.
    // Book ch. 8 (collections): a `BTreeMap` keeps its keys sorted, so the
    // signs always go out in the same order.
    signs: BTreeMap<GroupId, GroupSign>,
}

impl Room {
    pub fn new(name: RoomName, map: &'static Map) -> Room {
        Room {
            name,
            map,
            members: HashMap::new(),
            signs: BTreeMap::new(),
        }
    }

    pub fn handle(&mut self, command: Command) {
        // Book ch. 17 (async and Tokio): `tokio::time::Instant` reads the
        // runtime's clock, which a test can pause and move forward. The room
        // never sleeps or waits on a timer: it reads the time when a command
        // arrives, so the task stays free for the next one (ADR 010).
        self.handle_at(command, Instant::now());
    }

    /// Handles `command` as if it arrived at `now`, so the tests can choose
    /// the time.
    pub fn handle_at(&mut self, command: Command, now: Instant) {
        match command {
            Command::Join {
                id,
                name,
                look,
                at,
                outbox,
                who,
                hides,
                announce,
                studying,
            } => {
                let view = PlayerView {
                    id,
                    name,
                    look,
                    pos: self.free_tile(at),
                    seat: None,
                    studying,
                };
                self.join(view, outbox, who, hides, announce);
            }
            Command::Resync { id } => {
                if self.members.contains_key(&id) {
                    self.welcome(id);
                }
            }
            Command::Leave { id } => self.leave(id),
            Command::MoveTo { id, to } => self.move_to(id, to, now),
            Command::Step { id, to, seq } => self.step(id, to, seq, now),
            Command::UseDoor { id, arena, reply } => self.use_door(id, arena, reply, now),
            // Book ch. 16 (oneshot): the answer goes back to the one
            // connection that asked. If it is gone, the exit is dropped
            // with its outbox.
            Command::Depart { id, to, reply } => {
                let _ = reply.send(self.let_go(id, to));
            }
            Command::Sail { id, to, reply } => self.sail(id, &to, reply, now),
            Command::Sit { id, at } => self.sit(id, at, now),
            Command::Gesture { id, gesture } => {
                self.broadcast_from(id, ServerMsg::Gesture { id, gesture });
            }
            // To everyone in this room who hears the sender, the sender
            // too, with `try_send` like every broadcast: no backlog, and
            // nobody outside hears it.
            Command::Say { id, msg, text, at } => {
                self.broadcast_from(id, ServerMsg::Said { id, msg, text, at });
            }
            // The same filter as `Said`; the typist knows they type.
            Command::Typing { id } => {
                self.relay_from(id, ServerMsg::Typing { player: id }, false);
            }
            // The same filter again; the asker has their circle's news.
            Command::HelpWanted {
                id,
                master,
                chapter,
            } => {
                let chapter = Some(chapter);
                let msg = ServerMsg::HelpWanted {
                    id,
                    master,
                    chapter,
                };
                self.relay_from(id, msg, false);
            }
            Command::Identify { id, reply } => {
                // Dropped answer: the connection is gone, nothing to do.
                let _ = reply.send(self.members.get(&id).map(|m| m.who));
            }
            Command::Among { accounts, reply } => {
                // Book ch. 13 (iterators): keep the members whose account is
                // in the set, then only their ids.
                let mut ids: Vec<PlayerId> = self
                    .members
                    .values()
                    .filter(|m| accounts.contains(&m.who))
                    .map(|m| m.view.id)
                    .collect();
                ids.sort();
                // Dropped answer: the connection is gone, nothing to do.
                let _ = reply.send(ids);
            }
            Command::SetHides { id, hides } => {
                if let Some(member) = self.members.get_mut(&id) {
                    // Book ch. 4 (ownership): `replace` puts the new list in
                    // and hands the old one back, to compare the two.
                    let before = std::mem::replace(&mut member.hides, hides);
                    self.send_hidden(id);
                    self.refresh_marks(id, &before);
                    self.refresh_signs();
                }
            }
            // Book ch. 6 (`if let` chains): a member who left, or who
            // already looks like this, is news to nobody.
            Command::SetLook { id, look } => {
                if let Some(member) = self.members.get_mut(&id)
                    && member.view.look != look
                {
                    member.view.look = look;
                    self.broadcast(ServerMsg::LookChanged { id, look });
                }
            }
            Command::Studying { id, master } => {
                if let Some(member) = self.members.get_mut(&id)
                    && member.view.studying != master
                {
                    member.view.studying = master.clone();
                    self.broadcast_from(id, ServerMsg::Studying { id, master });
                }
            }
            Command::ShowSign { sign } => {
                self.signs.insert(sign.group, sign);
                self.refresh_signs();
            }
            Command::HideSign { group } => {
                self.signs.remove(&group);
                self.refresh_signs();
            }
            Command::HideMessage { msg, author } => {
                let hidden = ServerMsg::MessageHidden {
                    place: MessagePlace::Chat,
                    msg,
                };
                let mut slow = Vec::new();
                for member in self.members.values().filter(|m| m.who != author) {
                    if too_slow(member, hidden.clone()) {
                        slow.push(member.view.id);
                    }
                }
                self.drop_members(slow);
            }
        }
    }

    fn join(
        &mut self,
        view: PlayerView,
        outbox: mpsc::Sender<ServerMsg>,
        who: Who,
        hides: HashSet<Who>,
        announce: bool,
    ) {
        let id = view.id;
        // Book ch. 13 (closures): each member gets their own copy, without
        // the mark of a newcomer they do not hear.
        self.broadcast_each(|member| ServerMsg::Joined {
            player: seen_by(member, who, &view),
            quiet: !announce,
        });
        let member = Member {
            view,
            outbox,
            last_seq: 0,
            walk: None,
            who,
            hides,
            signs: Vec::new(),
        };
        self.members.insert(id, member);
        self.welcome(id);
        // Members who do not hear the newcomer get a fresh list naming
        // them too.
        let hiding: Vec<PlayerId> = self
            .members
            .values()
            .filter(|m| m.view.id != id && m.hides.contains(&who))
            .map(|m| m.view.id)
            .collect();
        for other in hiding {
            self.send_hidden(other);
        }
    }

    /// Sends the member `id` the room as it is now: `Welcome`, then who in
    /// it they do not hear, then, in an arena, the signs of its groups.
    fn welcome(&mut self, id: PlayerId) {
        let Some(reader) = self.members.get(&id) else {
            return;
        };
        let mut players: Vec<PlayerView> = self
            .members
            .values()
            .map(|m| seen_by(reader, m.who, &m.view))
            .collect();
        // `HashMap` has no fixed order; sorting makes the snapshot stable.
        players.sort_by_key(|p| p.id);
        let welcome = ServerMsg::Welcome {
            you: id,
            room: self.name.clone(),
            players,
        };
        self.send_to(id, welcome);
        self.send_hidden(id);
        if self.name.key == RoomKind::Arena {
            self.send_signs(id);
        }
    }

    /// After the member `id` changed who they do not hear (`before` is the
    /// old list): the marks of the newly hidden go, and those of the newly
    /// heard come back.
    fn refresh_marks(&mut self, id: PlayerId, before: &HashSet<Who>) {
        let Some(reader) = self.members.get(&id) else {
            return;
        };
        // Book ch. 13 (iterators): `filter_map` keeps only the members
        // whose mark changes for this reader.
        let news: Vec<ServerMsg> = self
            .members
            .values()
            .filter(|m| m.view.id != id)
            .filter_map(|m| {
                let master = m.view.studying.as_ref()?;
                let master = match (before.contains(&m.who), reader.hides.contains(&m.who)) {
                    (false, true) => None,
                    (true, false) => Some(master.clone()),
                    _ => return None,
                };
                Some(ServerMsg::Studying {
                    id: m.view.id,
                    master,
                })
            })
            .collect();
        for msg in news {
            self.send_to(id, msg);
        }
    }

    /// Sends the member `id` every group sign they may see.
    fn send_signs(&mut self, id: PlayerId) {
        // `send_hidden` may just have dropped a member who is too slow.
        let Some(member) = self.members.get(&id) else {
            return;
        };
        let signs = self.signs_for(member);
        if let Some(member) = self.members.get_mut(&id) {
            member.signs = signs.clone();
        }
        self.send_to(id, ServerMsg::GroupSigns { signs });
    }

    /// The signs `member` may see: not one whose leader they do not hear,
    /// nor one whose leader does not hear them (ADR 027). A leader who is
    /// not in the room has no head to hang a sign over: the group is about
    /// to say who leads now.
    // Book ch. 13 (iterators): `filter` keeps the signs that pass, and
    // `cloned` turns the borrowed ones into owned ones.
    fn signs_for(&self, member: &Member) -> Vec<GroupSign> {
        self.signs
            .values()
            .filter(|sign| {
                self.members.get(&sign.leader).is_some_and(|leader| {
                    !member.hides.contains(&leader.who) && !leader.hides.contains(&member.who)
                })
            })
            .cloned()
            .collect()
    }

    /// Tells each member what changed among the signs they may see, and
    /// nothing to those for whom nothing did. A sign that somebody just hid
    /// goes away exactly like one whose group ended.
    fn refresh_signs(&mut self) {
        // Book ch. 4 (borrowing): what each member may see is read first,
        // while `self` is only borrowed; the changes come after.
        let visible: Vec<(PlayerId, Vec<GroupSign>)> = self
            .members
            .iter()
            .map(|(id, member)| (*id, self.signs_for(member)))
            .collect();
        let mut slow = Vec::new();
        for (id, signs) in visible {
            let Some(member) = self.members.get_mut(&id) else {
                continue;
            };
            let gone = member
                .signs
                .iter()
                .filter(|old| signs.iter().all(|new| new.group != old.group))
                .map(|old| ServerMsg::GroupSignGone { group: old.group });
            let changed = signs
                .iter()
                .filter(|new| !member.signs.contains(new))
                .map(|new| ServerMsg::GroupSign { sign: new.clone() });
            let news: Vec<ServerMsg> = gone.chain(changed).collect();
            member.signs = signs;
            // `any` stops at the first message that does not fit: that
            // member is out anyway.
            if news.into_iter().any(|msg| too_slow(member, msg)) {
                slow.push(id);
            }
        }
        self.drop_members(slow);
    }

    /// Sends `Hidden` to the member `id`: the players in this room whose
    /// chat and gestures they do not get, sorted.
    fn send_hidden(&mut self, id: PlayerId) {
        let Some(member) = self.members.get(&id) else {
            return;
        };
        let mut ids: Vec<PlayerId> = self
            .members
            .values()
            .filter(|m| m.view.id != id && member.hides.contains(&m.who))
            .map(|m| m.view.id)
            .collect();
        ids.sort();
        self.send_to(id, ServerMsg::Hidden { ids });
    }

    fn leave(&mut self, id: PlayerId) {
        // A member the room already dropped as too slow leaves twice; the
        // second time there is nothing to do.
        if self.members.remove(&id).is_some() {
            self.broadcast(ServerMsg::Left { id });
        }
    }

    /// A click or tap: plan the walk from the tile the server has the
    /// player on at `now`, never from anything the client says. The walk is
    /// the greedy click walk (`walk::walk_path`, ADR 038), the same one the
    /// client predicts from the same tile. Mid-walk,
    /// that is the last whole tile reached by time, so the new walk may
    /// step back by up to just under one tile from where the walker is
    /// drawn (ADR 011).
    fn move_to(&mut self, id: PlayerId, to: TilePos, now: Instant) {
        let Some(member) = self.members.get(&id) else {
            return;
        };
        let from = member.tile(now);
        if to == from || to == member.view.pos {
            // Already there, or already heading there: a no-op, with no
            // empty Walk and no Corrected. A seated player stands up.
            self.stand_up(id);
            return;
        }
        match walk_path(self.map, from, to, MAX_PATH) {
            Some(path) => {
                let start = member.earliest_start(now);
                self.start_walk(id, from, to, path, start);
            }
            None => {
                // Refused: the walk in progress, if any, goes on, so the
                // player still ends where it ends.
                let pos = member.view.pos;
                let seq = member.last_seq;
                self.send_to(id, ServerMsg::Corrected { pos, seq });
            }
        }
    }

    /// A key press: one tile from where the player is, and no sooner than
    /// walking speed allows (see `Member::step_start`).
    fn step(&mut self, id: PlayerId, to: TilePos, seq: u32, now: Instant) {
        let Some(member) = self.members.get_mut(&id) else {
            return;
        };
        member.last_seq = seq;
        // Book ch. 6 (`if let` chains): the step goes ahead only if it is
        // in time and one legal tile from where it starts.
        if let Some((from, start)) = member.step_start(now)
            && is_valid_step(self.map, from, to)
        {
            self.start_walk(id, from, to, vec![to], start);
        } else {
            // Too early or not one legal tile: refused, and the walk in
            // progress, if any, goes on.
            let pos = member.view.pos;
            self.send_to(id, ServerMsg::Corrected { pos, seq });
        }
    }

    /// Remembers the accepted walk to `to`, starting at `start`, and tells
    /// the whole room. Any move stands a seated player up first, so the
    /// room hears `Stood` before the `Walk`.
    fn start_walk(
        &mut self,
        id: PlayerId,
        from: TilePos,
        to: TilePos,
        path: Vec<TilePos>,
        start: Instant,
    ) {
        self.stand_up(id);
        // Telling the room about `Stood` may have dropped this very member
        // as too slow; then there is nobody left to walk.
        let Some(member) = self.members.get_mut(&id) else {
            return;
        };
        member.view.pos = to;
        // Book ch. 4 (ownership): the room keeps one copy of the path and
        // the message takes the other; at most `MAX_PATH` tiles.
        member.walk = Some(Walk {
            from,
            path: path.clone(),
            start,
        });
        self.broadcast(ServerMsg::Walk { id, path });
    }

    /// Stands a seated member up, back on their `view.pos`, and tells the
    /// room. Nothing happens for a member standing already.
    fn stand_up(&mut self, id: PlayerId) {
        // Book ch. 18 (`Option::take`): takes the seat out and leaves `None`
        // in its place, in one step.
        let stood = self
            .members
            .get_mut(&id)
            .and_then(|member| member.view.seat.take());
        if stood.is_some() {
            self.broadcast(ServerMsg::Stood { id });
        }
    }

    /// A door: only from a door tile with a link, after the walk there is
    /// over (ADR 020), and for an arena door only if the connection says
    /// `arena` is open (ADR 040). The member leaves this room (the others
    /// get `Left`) and goes back to their connection through `reply`, which
    /// takes them to the linked room. Anything else is refused with
    /// `Corrected` (after `DoorRefused` for a shut arena door), and the
    /// member stays.
    fn use_door(
        &mut self,
        id: PlayerId,
        arena: Result<(), Barred>,
        reply: oneshot::Sender<Result<Exit, DoorRefused>>,
        now: Instant,
    ) {
        let Some(member) = self.members.get(&id) else {
            // Unknown here (dropped as too slow): dropping `reply` tells
            // the connection nothing happened.
            return;
        };
        // Book ch. 9 (recoverable errors): `door_way` returns a `Result`,
        // and a refusal is one more answer to send, not a panic.
        // `and_then` runs the arena check only on a door that leads
        // somewhere; a shut arena door carries its reason along.
        let way =
            door_way(&self.name, self.map, member, now).and_then(|to| match (to.kind, arena) {
                (RoomKind::Arena, Err(reason)) => Err((DoorRefused::Barred, Some(reason))),
                _ => Ok(to),
            });
        let to = match way {
            Ok(to) => to,
            Err((refused, reason)) => {
                let (pos, seq) = (member.view.pos, member.last_seq);
                if let Some(reason) = reason {
                    self.send_to(id, ServerMsg::DoorRefused { reason });
                }
                self.send_to(id, ServerMsg::Corrected { pos, seq });
                let _ = reply.send(Err(refused));
                return;
            }
        };
        if let Some(exit) = self.let_go(id, to) {
            // Fails only if the connection is gone; the exit, with the
            // outbox, is dropped with the error, and so is the guest.
            let _ = reply.send(Ok(exit));
        }
    }

    /// A boat: only from a sailing point's front tile, after the walk
    /// there is over, as for a door (ADR 040). The connection has already
    /// judged where to. Refused: `SailRefused { NotAtDock }`, then
    /// `Corrected`, and the member stays.
    fn sail(
        &mut self,
        id: PlayerId,
        to: &Place,
        reply: oneshot::Sender<Option<Exit>>,
        now: Instant,
    ) {
        let Some(member) = self.members.get(&id) else {
            return;
        };
        let at_dock = self.map.sailing_point_at(member.view.pos).is_some() && member.arrived(now);
        // Book ch. 6 (`if let` chains): the boat leaves only if the member
        // is at the dock and the place is one a boat goes to.
        if at_dock && let Some(destination) = Destination::by_boat(to) {
            if let Some(exit) = self.let_go(id, destination) {
                let _ = reply.send(Some(exit));
            }
        } else {
            let (pos, seq) = (member.view.pos, member.last_seq);
            self.send_to(
                id,
                ServerMsg::SailRefused {
                    reason: SailRefusal::NotAtDock,
                },
            );
            self.send_to(id, ServerMsg::Corrected { pos, seq });
            let _ = reply.send(None);
        }
    }

    /// Takes the member `id` out of this room, tells the others, and gives
    /// back what the next room needs, bound for `to`.
    fn let_go(&mut self, id: PlayerId, to: Destination) -> Option<Exit> {
        let member = self.members.remove(&id)?;
        self.broadcast(ServerMsg::Left { id });
        Some(Exit {
            name: member.view.name,
            look: member.view.look,
            outbox: member.outbox,
            who: member.who,
            hides: member.hides,
            studying: member.view.studying,
            to,
        })
    }

    /// A seat: only a free seat tile next to the tile the member stands on
    /// (diagonals count) or under it, once their walk is over. The room
    /// sees the seat and its facing in `Sat`; anything else is refused with
    /// `Corrected`.
    fn sit(&mut self, id: PlayerId, at: TilePos, now: Instant) {
        let Some(member) = self.members.get(&id) else {
            return;
        };
        let stand = member.view.pos;
        if member.view.seat.is_some_and(|seat| seat.at == at) {
            // Already sitting there: a no-op.
            return;
        }
        let taken = self
            .members
            .values()
            .any(|m| m.view.seat.is_some_and(|seat| seat.at == at));
        let near = stand.x.abs_diff(at.x) <= 1 && stand.y.abs_diff(at.y) <= 1;
        // Book ch. 6 (`if let` chains): every condition must hold, and the
        // seat found on the way is bound for the body.
        if let Some(seat) = self.map.seat_at(at)
            && near
            && !taken
            && member.arrived(now)
        {
            if let Some(member) = self.members.get_mut(&id) {
                member.view.seat = Some(seat);
            }
            self.broadcast(ServerMsg::Sat { id, seat });
        } else {
            let seq = member.last_seq;
            self.send_to(id, ServerMsg::Corrected { pos: stand, seq });
        }
    }

    /// `near` if nobody stands there, or else the nearest walkable tile
    /// with nobody on it, searching outward step by step. Without `near`,
    /// the map's spawn (`spawn_of` never panics, even on an interior,
    /// whose guests always come with the tile their door leads to).
    fn free_tile(&self, near: Option<TilePos>) -> TilePos {
        let taken: HashSet<TilePos> = self.members.values().map(|m| m.view.pos).collect();
        let spawn = near.unwrap_or_else(|| spawn_of(self.map));
        let mut seen = HashSet::from([spawn]);
        let mut queue = VecDeque::from([spawn]);
        while let Some(p) = queue.pop_front() {
            // Never on a door tile: a player standing there has not walked
            // to the door, but the client would ask for it at once (QA,
            // PR #92), and the server would rightly take them through.
            if !taken.contains(&p) && self.map.door_at(p).is_none() {
                return p;
            }
            let neighbours = [
                (Some(p.x), p.y.checked_sub(1)),
                (p.x.checked_sub(1), Some(p.y)),
                (p.x.checked_add(1), Some(p.y)),
                (Some(p.x), p.y.checked_add(1)),
            ];
            for (x, y) in neighbours {
                let (Some(x), Some(y)) = (x, y) else { continue };
                let n = TilePos { x, y };
                if self.map.is_walkable(n) && seen.insert(n) {
                    queue.push_back(n);
                }
            }
        }
        // Every reachable tile is taken, far beyond the plaza cap: share
        // spawn rather than refuse the guest.
        spawn
    }

    /// Sends `msg` to one member, dropping them if they can't keep up.
    fn send_to(&mut self, id: PlayerId, msg: ServerMsg) {
        let Some(member) = self.members.get(&id) else {
            return;
        };
        if too_slow(member, msg) {
            self.drop_members(vec![id]);
        }
    }

    /// Sends `msg` to every member, dropping those who can't keep up.
    fn broadcast(&mut self, msg: ServerMsg) {
        self.broadcast_each(|_| msg.clone());
    }

    /// [`Room::broadcast`], with a message made for each member.
    // Book ch. 13 (closures): `impl Fn` takes any closure that only reads
    // what it captured, so it may be called once per member.
    fn broadcast_each(&mut self, msg: impl Fn(&Member) -> ServerMsg) {
        let mut slow = Vec::new();
        for member in self.members.values() {
            if too_slow(member, msg(member)) {
                slow.push(member.view.id);
            }
        }
        self.drop_members(slow);
    }

    /// Sends `msg`, from the member `from`, to every member who hears
    /// them (ADR 027): a member who muted or blocked the sender, or was
    /// blocked by them, gets nothing. Unknown senders send nothing.
    fn broadcast_from(&mut self, from: PlayerId, msg: ServerMsg) {
        self.relay_from(from, msg, true);
    }

    /// [`Room::broadcast_from`], with the sender among the receivers only
    /// when `to_sender` is true.
    fn relay_from(&mut self, from: PlayerId, msg: ServerMsg, to_sender: bool) {
        let Some(sender) = self.members.get(&from) else {
            return;
        };
        let who = sender.who;
        let mut slow = Vec::new();
        // Book ch. 13 (iterators): `filter` skips the members who do not
        // hear the sender before anything is queued for them.
        let hears = |m: &&Member| !m.hides.contains(&who) && (to_sender || m.view.id != from);
        for member in self.members.values().filter(hears) {
            if too_slow(member, msg.clone()) {
                slow.push(member.view.id);
            }
        }
        self.drop_members(slow);
    }

    /// Removes members the room can no longer reach and tells the others.
    /// Removing a member drops its outbox sender, which ends its connection.
    fn drop_members(&mut self, mut ids: Vec<PlayerId>) {
        // Telling the others can find more slow members, so keep going
        // until a round drops nobody.
        while !ids.is_empty() {
            for id in &ids {
                self.members.remove(id);
            }
            tracing::info!(dropped = ids.len(), "dropped slow members");
            let mut slow = Vec::new();
            for id in ids {
                let left = ServerMsg::Left { id };
                for member in self.members.values() {
                    if too_slow(member, left.clone()) && !slow.contains(&member.view.id) {
                        slow.push(member.view.id);
                    }
                }
            }
            ids = slow;
        }
    }

    /// How many members the room has.
    #[cfg(test)]
    fn len(&self) -> usize {
        self.members.len()
    }
}

/// `view`, the player `who`, as `reader` gets it: with no lesson mark when
/// the reader does not hear them (ADR 027).
fn seen_by(reader: &Member, who: Who, view: &PlayerView) -> PlayerView {
    let mut view = view.clone();
    if reader.hides.contains(&who) {
        view.studying = None;
    }
    view
}

/// Queues `msg` for `member` and says whether they are too slow: their
/// outbox is full.
///
/// `try_send` never waits, so the room never blocks for anyone (ADR 010).
/// A closed outbox is not "slow": that connection has already ended, and
/// its `Leave` is on the way.
// Book ch. 9 (recoverable errors): `try_send` returns a `Result`, and the
// error says why it failed. `matches!` checks for one kind of error only.
fn too_slow(member: &Member, msg: ServerMsg) -> bool {
    matches!(member.outbox.try_send(msg), Err(TrySendError::Full(_)))
}

/// Why the room refuses a door request (ADR 020). The member hears it as
/// `Corrected`; the variants keep the reasons apart for the code, the
/// connection's counts and the tests.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DoorRefused {
    /// No door on the tile the member stands on in *this* room.
    NotOnADoor,
    /// The member is still walking.
    StillWalking,
    /// A door with no link, or a link to a map no room is made for (a
    /// closed door, like the café's).
    Closed,
    /// An arena door the connection may not open yet (ADR 040); the member
    /// also got `DoorRefused` with the reason.
    Barred,
}

/// Where the door `member` stands on in `map` leads from the room `from`,
/// once their walk is over. Everything is checked against the room the
/// member is in now and the tile the server has for them, never against
/// what the client says. The error's second half is the reason a shut
/// arena door shows; the room's own refusals have none.
fn door_way(
    from: &RoomName,
    map: &'static Map,
    member: &Member,
    now: Instant,
) -> Result<Destination, (DoorRefused, Option<Barred>)> {
    // Book ch. 6 (`Option`): `ok_or` turns "no door here" (`None`) into
    // the error that explains it, so `?` can return it early.
    let door = map
        .door_at(member.view.pos)
        .ok_or((DoorRefused::NotOnADoor, None))?;
    if !member.arrived(now) {
        return Err((DoorRefused::StillWalking, None));
    }
    door.link
        .as_ref()
        .and_then(|link| door_destination(from, link))
        .ok_or((DoorRefused::Closed, None))
}

#[cfg(test)]
mod tests {
    use std::sync::OnceLock;

    use lambdaria_shared::path::find_path;
    use lambdaria_shared::protocol::{
        BossId, DIAGONAL_STEP_MS, RoomKind, STEP_CATCH_UP_MS, TILES_PER_SEC,
    };

    use super::*;

    /// The map the room's rules are tested on: the M1 plaza, frozen as a
    /// fixture so these tests do not move when the real plaza's layout
    /// changes. The real plaza is exercised end to end in `tests/it/plaza.rs`.
    fn m1_plaza() -> &'static Map {
        static MAP: OnceLock<Map> = OnceLock::new();
        MAP.get_or_init(|| {
            Map::parse(include_str!("../tests/fixtures/m1-plaza.map"))
                .expect("the fixture is valid")
        })
    }

    fn room() -> Room {
        let name = RoomName {
            key: RoomKind::Plaza,
            n: 1,
            lang: lambdaria_shared::Lang::Pt,
            place: None,
        };
        Room::new(name, m1_plaza())
    }

    fn join(room: &mut Room, id: u32, capacity: usize) -> mpsc::Receiver<ServerMsg> {
        let (outbox, rx) = mpsc::channel(capacity);
        room.handle(Command::Join {
            id: PlayerId(id),
            name: crate::guest::name(),
            look: crate::guest::look(),
            at: None,
            outbox,
            who: Who::Guest(PlayerId(id)),
            hides: HashSet::new(),
            announce: true,
            studying: None,
        });
        rx
    }

    fn drain(rx: &mut mpsc::Receiver<ServerMsg>) -> Vec<ServerMsg> {
        let mut out = Vec::new();
        while let Ok(msg) = rx.try_recv() {
            out.push(msg);
        }
        out
    }

    #[test]
    fn guests_get_free_tiles() {
        let mut room = room();
        let mut seen = HashSet::new();
        // Keep every outbox open: a closed one counts as a member gone.
        let mut outboxes = Vec::new();
        for id in 1..=50 {
            let mut rx = join(&mut room, id, 64);
            let Some(ServerMsg::Welcome { players, .. }) = drain(&mut rx).into_iter().next() else {
                panic!("no welcome");
            };
            let me = players.iter().find(|p| p.id == PlayerId(id)).unwrap();
            assert!(m1_plaza().is_walkable(me.pos));
            assert!(seen.insert(me.pos), "two guests on {:?}", me.pos);
            outboxes.push(rx);
        }
        assert_eq!(room.len(), 50);
    }

    #[test]
    fn a_full_outbox_drops_the_member_not_the_room() {
        let mut room = room();
        let mut fast = join(&mut room, 1, 64);
        // Capacity 2: the Welcome and the hidden list fill it, and nobody
        // reads it.
        let _slow = join(&mut room, 2, 2);
        assert_eq!(room.len(), 2);
        drain(&mut fast);

        room.handle(Command::Step {
            id: PlayerId(1),
            to: TilePos { x: 20, y: 14 },
            seq: 1,
        });
        assert_eq!(room.len(), 1, "the slow member is gone");
        let got = drain(&mut fast);
        assert!(matches!(got[0], ServerMsg::Walk { .. }), "{got:?}");
        assert_eq!(got[1], ServerMsg::Left { id: PlayerId(2) });
    }

    #[test]
    fn a_hidden_message_reaches_everyone_but_its_author() {
        let mut room = room();
        let author = Who::Account(7);
        let (outbox, mut by_author) = mpsc::channel(64);
        room.handle(Command::Join {
            id: PlayerId(1),
            name: crate::guest::name(),
            look: crate::guest::look(),
            at: None,
            outbox,
            who: author,
            hides: HashSet::new(),
            studying: None,
            announce: true,
        });
        let mut other = join(&mut room, 2, 64);
        // Capacity 2: full once it joined, as in the test above.
        let _slow = join(&mut room, 3, 2);
        drain(&mut by_author);
        drain(&mut other);

        let msg = MessageId(9);
        room.handle(Command::HideMessage { msg, author });
        let hidden = ServerMsg::MessageHidden {
            place: MessagePlace::Chat,
            msg,
        };
        let left = ServerMsg::Left { id: PlayerId(3) };
        assert_eq!(drain(&mut other), [hidden, left.clone()]);
        assert_eq!(drain(&mut by_author), [left]);
        assert_eq!(room.len(), 2, "the slow member is gone");
    }

    /// Every `Walk` in `msgs`, as paths.
    fn walks(msgs: Vec<ServerMsg>) -> Vec<Vec<TilePos>> {
        msgs.into_iter()
            .filter_map(|m| match m {
                ServerMsg::Walk { path, .. } => Some(path),
                _ => None,
            })
            .collect()
    }

    fn ms(n: u64) -> std::time::Duration {
        std::time::Duration::from_millis(n)
    }

    fn move_to(room: &mut Room, to: TilePos, at: Instant) {
        let id = PlayerId(1);
        room.handle_at(Command::MoveTo { id, to }, at);
    }

    #[test]
    fn reroute_starts_from_the_tile_reached_by_time() {
        let mut room = room();
        let mut rx = join(&mut room, 1, 64);
        drain(&mut rx);
        let t0 = Instant::now();
        // From spawn (19, 14) west along row 14.
        move_to(&mut room, TilePos { x: 9, y: 14 }, t0);
        // 600 ms at 4 tiles a second: 2.4 tiles, so the walker has entered
        // the second tile, (17, 14).
        move_to(&mut room, TilePos { x: 17, y: 20 }, t0 + ms(600));
        let got = walks(drain(&mut rx));
        assert_eq!(got.len(), 2, "{got:?}");
        assert_eq!(
            got[1][0],
            TilePos { x: 17, y: 15 },
            "turns south at (17, 14)"
        );
    }

    #[test]
    fn reroute_at_the_first_instant_and_after_the_end() {
        let mut room = room();
        let mut rx = join(&mut room, 1, 64);
        drain(&mut rx);
        let t0 = Instant::now();
        move_to(&mut room, TilePos { x: 21, y: 14 }, t0);
        // At once: still on spawn, so the new walk starts next to it.
        move_to(&mut room, TilePos { x: 19, y: 16 }, t0);
        // Long after: the walk is over, so it starts from its end.
        move_to(&mut room, TilePos { x: 20, y: 16 }, t0 + ms(10_000));
        let got = walks(drain(&mut rx));
        assert_eq!(got[1], [TilePos { x: 19, y: 15 }, TilePos { x: 19, y: 16 }]);
        assert_eq!(got[2], [TilePos { x: 20, y: 16 }]);
    }

    #[test]
    fn a_click_on_the_current_tile_or_destination_is_a_no_op() {
        let mut room = room();
        let mut rx = join(&mut room, 1, 64);
        drain(&mut rx);
        let t0 = Instant::now();
        move_to(&mut room, TilePos { x: 15, y: 14 }, t0);
        drain(&mut rx);
        // At 300 ms the walker has entered (18, 14).
        move_to(&mut room, TilePos { x: 18, y: 14 }, t0 + ms(300));
        move_to(&mut room, TilePos { x: 15, y: 14 }, t0 + ms(400));
        assert!(drain(&mut rx).is_empty());
    }

    #[test]
    fn held_key_steps_chain_however_late_or_early() {
        let mut room = room();
        let mut rx = join(&mut room, 1, 64);
        drain(&mut rx);
        let t0 = Instant::now();
        // Three steps west, the second one a little early, the third late.
        for (i, at) in [0, 240, 700].into_iter().enumerate() {
            let seq = i as u32 + 1;
            let to = TilePos {
                x: 18 - i as u16,
                y: 14,
            };
            room.handle_at(
                Command::Step {
                    id: PlayerId(1),
                    to,
                    seq,
                },
                t0 + ms(at),
            );
        }
        let got = drain(&mut rx);
        assert_eq!(walks(got.clone()).len(), 3, "{got:?}");
    }

    #[test]
    fn a_step_mid_walk_counts_from_the_current_tile() {
        let mut room = room();
        let mut rx = join(&mut room, 1, 64);
        drain(&mut rx);
        let t0 = Instant::now();
        move_to(&mut room, TilePos { x: 9, y: 14 }, t0);
        drain(&mut rx);
        let step = |to: TilePos, seq: u32| Command::Step {
            id: PlayerId(1),
            to,
            seq,
        };
        // At 600 ms the walker is on (17, 14): a step from the destination
        // is refused, with the destination as the position.
        room.handle_at(step(TilePos { x: 8, y: 14 }, 1), t0 + ms(600));
        assert_eq!(
            drain(&mut rx),
            [ServerMsg::Corrected {
                pos: TilePos { x: 9, y: 14 },
                seq: 1
            }]
        );
        room.handle_at(step(TilePos { x: 17, y: 15 }, 2), t0 + ms(650));
        assert_eq!(walks(drain(&mut rx)), [vec![TilePos { x: 17, y: 15 }]]);
    }

    /// A key step west of where the server has player 1 going, sent at
    /// `at` as a forged client would: always the tile next to the server's
    /// destination, so only the timing can make the room refuse it.
    /// Returns whether the room accepted it.
    fn step_on(room: &mut Room, rx: &mut mpsc::Receiver<ServerMsg>, dx: i32, at: Instant) -> bool {
        let member = &room.members[&PlayerId(1)];
        let (dest, seq) = (member.view.pos, member.last_seq + 1);
        let x = u16::try_from(i32::from(dest.x) + dx).unwrap();
        let to = TilePos { x, y: dest.y };
        room.handle_at(
            Command::Step {
                id: PlayerId(1),
                to,
                seq,
            },
            at,
        );
        match drain(rx).as_slice() {
            [ServerMsg::Walk { path, .. }] => {
                assert_eq!(path, &[to]);
                true
            }
            [ServerMsg::Corrected { pos, .. }] => {
                assert_eq!(*pos, dest, "the walk in progress goes on");
                false
            }
            other => panic!("unexpected {other:?}"),
        }
    }

    /// When the walk player 1 is on reaches its last tile.
    fn arrival(room: &Room) -> Instant {
        room.members[&PlayerId(1)].walk.as_ref().unwrap().arrival()
    }

    // Book ch. 11 (tests): each test below drives the room with chosen
    // times through `handle_at`, so timing rules are checked exactly, with
    // no sleeping and no flaky clock.
    #[test]
    fn a_burst_of_steps_is_held_to_walking_speed() {
        let mut room = room();
        let mut rx = join(&mut room, 1, 64);
        drain(&mut rx);
        let t0 = Instant::now();
        // Ten steps west at once, as fast as a forged client can send them:
        // only the first is reachable at walking speed.
        let accepted = (0..10)
            .filter(|_| step_on(&mut room, &mut rx, -1, t0))
            .count();
        assert_eq!(accepted, 1);
        // Within `STEP_EARLY_SLACK` of the first step's end, the next one is
        // accepted, and it starts when the first one ends.
        let first_end = arrival(&room);
        assert!(!step_on(&mut room, &mut rx, -1, first_end - ms(101)));
        assert!(step_on(&mut room, &mut rx, -1, first_end - ms(100)));
        assert_eq!(arrival(&room), first_end + ms(250));
    }

    #[test]
    fn sustained_fast_steps_walk_no_faster_than_walking_speed() {
        let mut room = room();
        let mut rx = join(&mut room, 1, 64);
        drain(&mut rx);
        let t0 = Instant::now();
        // Nine steps a second for three seconds (under the 10/s rate limit).
        let mut tiles = 0u32;
        for i in 0..27 {
            if step_on(&mut room, &mut rx, -1, t0 + ms(i * 111)) {
                tiles += 1;
            }
        }
        // The walker gets no farther than 4 tiles a second allows: every
        // tile accepted takes its full 250 ms on the server's clock.
        let walked = arrival(&room) - t0;
        assert!(
            walked >= ms(250) * tiles,
            "{tiles} tiles in {walked:?} is faster than walking speed"
        );
        // And it still walks at full speed, not slower.
        assert_eq!(tiles, 12, "3 s at 4 tiles a second");
    }

    #[test]
    fn honest_key_steps_are_never_refused() {
        // Steps one walking step apart (250 ms) and a little slower, each
        // with its own network delay of up to 80 ms: a held key in a real
        // browser. Back and forth along row 14, 8 tiles each way.
        let delays = [0, 80, 10, 60, 0, 40, 80, 0, 25];
        for interval in [250, 260] {
            for jitter in [false, true] {
                let mut room = room();
                let mut rx = join(&mut room, 1, 64);
                drain(&mut rx);
                let t0 = Instant::now();
                for k in 0..64u64 {
                    let delay = if jitter { delays[k as usize % 9] } else { 0 };
                    let dx = if (k / 8) % 2 == 0 { -1 } else { 1 };
                    let at = t0 + ms(k * interval + delay);
                    assert!(
                        step_on(&mut room, &mut rx, dx, at),
                        "step {k} every {interval} ms (jitter: {jitter}) refused"
                    );
                }
            }
        }
    }

    #[test]
    fn a_click_never_starts_before_the_step_it_cuts() {
        let mut room = room();
        let mut rx = join(&mut room, 1, 64);
        drain(&mut rx);
        let t0 = Instant::now();
        assert!(step_on(&mut room, &mut rx, -1, t0));
        // A step taken early (within the slack) starts at 250 ms...
        assert!(step_on(&mut room, &mut rx, -1, t0 + ms(150)));
        // ...so a click at once is planned from where that step starts,
        // (18, 14), and also starts at 250 ms: an early step plus a click
        // can't add up to more than walking speed.
        move_to(&mut room, TilePos { x: 15, y: 14 }, t0 + ms(150));
        let got = walks(drain(&mut rx));
        assert_eq!(
            got,
            [vec![
                TilePos { x: 17, y: 14 },
                TilePos { x: 16, y: 14 },
                TilePos { x: 15, y: 14 }
            ]]
        );
        assert_eq!(arrival(&room), t0 + ms(250 + 3 * 250));
    }

    /// Sends player 1 a key step to `to` at `at`; whether the room took it.
    fn step_to(
        room: &mut Room,
        rx: &mut mpsc::Receiver<ServerMsg>,
        to: TilePos,
        at: Instant,
    ) -> bool {
        let seq = room.members[&PlayerId(1)].last_seq + 1;
        let id = PlayerId(1);
        room.handle_at(Command::Step { id, to, seq }, at);
        !walks(drain(rx)).is_empty()
    }

    #[test]
    fn a_step_cutting_a_click_that_has_not_started_waits_for_it() {
        let mut room = room();
        let mut rx = join(&mut room, 1, 64);
        drain(&mut rx);
        let t0 = Instant::now();
        let west = |x: u16| TilePos { x, y: 14 };
        assert!(step_to(&mut room, &mut rx, west(18), t0));
        // A forged client, 100 ms before each arrival, alternates two
        // tricks, staying under 10 messages a second:
        // - an early step, then a click from that step's end (both start
        //   when the walk in progress ends), then a step that cuts the
        //   click before it has started;
        // - a plain early step.
        let mut trick = true;
        while arrival(&room) < t0 + ms(3000) {
            let at = arrival(&room) - ms(100);
            let x = room.members[&PlayerId(1)].view.pos.x;
            assert!(step_to(&mut room, &mut rx, west(x - 1), at));
            if trick {
                move_to(&mut room, west(x - 3), at);
                drain(&mut rx);
                step_to(&mut room, &mut rx, west(x - 1), at);
            }
            trick = !trick;
        }
        let member = &room.members[&PlayerId(1)];
        let tiles = f64::from(19 - member.view.pos.x);
        let secs = (arrival(&room) - t0).as_secs_f64();
        let speed = tiles / secs;
        println!("{tiles} tiles in {secs} s: {speed:.2} tiles/s");
        assert!(speed <= TILES_PER_SEC, "{speed:.2} tiles/s");
    }

    #[test]
    fn honest_key_steps_after_a_frame_hitch_are_never_refused() {
        // The send times of a held key in a real client (`Keys::due`): one
        // step every `STEP_MS`, on the beat while a frame is at most
        // `STEP_CATCH_UP_MS` late; one step sent `hitch` ms late restarts
        // the beat from when it was sent. Each step then crosses the network
        // with its own delay of up to 80 ms.
        // One walking step in whole ms (250 at 4 tiles a second).
        // Book ch. 3 (constants): a `const` may cast a float to an integer;
        // it is worked out at compile time.
        const STEP_MS: u64 = (1000.0 / TILES_PER_SEC) as u64;
        let delays = [0, 80, 10, 60, 0, 40, 80, 0, 25];
        let catch_up = STEP_CATCH_UP_MS;
        let hitches = [
            16,
            catch_up - 1,
            catch_up,
            catch_up + 1,
            50,
            99,
            100,
            101,
            120,
            200,
            240,
        ];
        for hitch in hitches {
            for shift in 0..delays.len() {
                let mut room = room();
                let mut rx = join(&mut room, 1, 64);
                drain(&mut rx);
                let t0 = Instant::now();
                let mut beat = 0;
                for k in 0..16u64 {
                    let late = if k == 2 { hitch } else { 0 };
                    let sent = beat + late;
                    beat = if late > catch_up { sent } else { beat } + STEP_MS;
                    let delay = delays[(k as usize + shift) % delays.len()];
                    assert!(
                        step_on(&mut room, &mut rx, -1, t0 + ms(sent + delay)),
                        "step {k} (hitch {hitch} ms, shift {shift}) refused"
                    );
                }
            }
        }
    }

    #[test]
    fn a_refused_reroute_leaves_the_walk_going_on() {
        let mut room = room();
        let mut rx = join(&mut room, 1, 64);
        drain(&mut rx);
        let t0 = Instant::now();
        move_to(&mut room, TilePos { x: 9, y: 14 }, t0);
        drain(&mut rx);
        let before = arrival(&room);
        // A bench: refused at 400 ms.
        move_to(&mut room, TilePos { x: 13, y: 12 }, t0 + ms(400));
        assert_eq!(
            drain(&mut rx),
            [ServerMsg::Corrected {
                pos: TilePos { x: 9, y: 14 },
                seq: 0
            }]
        );
        // Same walk, same timing: by 1 s the walker has gone on to (15, 14).
        assert_eq!(arrival(&room), before);
        let member = &room.members[&PlayerId(1)];
        assert_eq!(member.tile(t0 + ms(1000)), TilePos { x: 15, y: 14 });
        assert_eq!(member.view.pos, TilePos { x: 9, y: 14 });
    }

    #[test]
    fn diagonal_step_is_accepted() {
        let mut room = room();
        let mut rx = join(&mut room, 1, 64);
        drain(&mut rx);
        let t0 = Instant::now();
        // From spawn (19, 14) one tile up and right, onto open cobbles.
        let to = TilePos { x: 20, y: 13 };
        room.handle_at(
            Command::Step {
                id: PlayerId(1),
                to,
                seq: 1,
            },
            t0,
        );
        assert_eq!(walks(drain(&mut rx)), [vec![to]]);
        // A diagonal step takes √2 times as long as a straight one, so the
        // speed is the same in every direction (ADR 032).
        assert_eq!(arrival(&room), t0 + ms(DIAGONAL_STEP_MS));
    }

    /// Held diagonal keys: each step starts when the one before ends, at
    /// `DIAGONAL_STEP_MS` apart, and the server takes every one.
    #[test]
    fn diagonal_key_steps_chain_at_the_diagonal_pace() {
        let mut room = room();
        let mut rx = join(&mut room, 1, 64);
        drain(&mut rx);
        let t0 = Instant::now();
        // Up and right from the spawn (19, 14), with up to 80 ms of jitter.
        let delays = [0, 80, 10, 60];
        for k in 0..4u16 {
            let to = TilePos {
                x: 20 + k,
                y: 13 - k,
            };
            let sent = u64::from(k) * DIAGONAL_STEP_MS;
            let at = t0 + ms(sent + delays[usize::from(k)]);
            assert!(step_to(&mut room, &mut rx, to, at), "step {k} refused");
        }
        // Four diagonal steps, no faster than √2 × 250 ms each.
        assert!(arrival(&room) >= t0 + ms(4 * DIAGONAL_STEP_MS));
    }

    /// During a deploy an old client (diagonal steps 250 ms apart) may talk
    /// to this server for a while. Its early diagonal steps get a
    /// `Corrected`, but the player is never stuck: each refused step leaves
    /// the walk in progress going, the next step is taken, and the player
    /// keeps moving at no more than the diagonal pace.
    #[test]
    fn an_old_client_holding_a_diagonal_is_corrected_not_frozen() {
        let mut room = room();
        let mut rx = join(&mut room, 1, 64);
        drain(&mut rx);
        let t0 = Instant::now();
        let mut corrected = 0;
        // The old client's beat: a step every 250 ms, planned from where
        // it thinks it is (its last accepted tile, after a correction).
        for k in 0..8u64 {
            let here = room.members[&PlayerId(1)].view.pos;
            let to = TilePos {
                x: here.x + 1,
                y: here.y - 1,
            };
            let seq = room.members[&PlayerId(1)].last_seq + 1;
            let id = PlayerId(1);
            room.handle_at(Command::Step { id, to, seq }, t0 + ms(k * 250));
            let got = drain(&mut rx);
            if got.iter().any(|m| matches!(m, ServerMsg::Corrected { .. })) {
                corrected += 1;
            }
        }
        let member = &room.members[&PlayerId(1)];
        let walked = member.view.pos.x - 19;
        assert!(corrected > 0, "the old pace is too fast for the server");
        assert!(walked >= 4, "kept moving: {walked} diagonal steps in 2 s");
        assert!(arrival(&room) >= t0 + ms(u64::from(walked) * DIAGONAL_STEP_MS));
    }

    #[test]
    fn corner_cut_step_is_corrected() {
        let mut room = room();
        let mut rx = join(&mut room, 1, 64);
        drain(&mut rx);
        let t0 = Instant::now();
        // Walk to (12, 12), just left of the bench at (13, 12).
        let beside_bench = TilePos { x: 12, y: 12 };
        move_to(&mut room, beside_bench, t0);
        drain(&mut rx);
        let at = arrival(&room);
        // Down and right to (13, 13) is a walkable tile, but the step would
        // cut the corner of the bench: refused, and the player stays put.
        let seq = room.members[&PlayerId(1)].last_seq + 1;
        let id = PlayerId(1);
        let cut = TilePos { x: 13, y: 13 };
        assert!(m1_plaza().is_walkable(cut));
        room.handle_at(Command::Step { id, to: cut, seq }, at);
        assert_eq!(
            drain(&mut rx),
            [ServerMsg::Corrected {
                pos: beside_bench,
                seq
            }]
        );
        // The same corner the long way round, one straight step at a time,
        // is fine.
        assert!(step_to(
            &mut room,
            &mut rx,
            TilePos { x: 12, y: 13 },
            at + ms(10)
        ));
    }

    /// A test map wider than the plaza, so a walk can be longer than
    /// `MAX_PATH` (no plaza walk is: its longest is 39 steps). Two rows of
    /// open grass joined at the far end by a gap in a wall:
    ///
    /// ```text
    /// @.........(70 tiles)
    /// WWWWWWWWW.
    /// ..........
    /// ```
    ///
    /// The room needs a `&'static Map`, as the plaza is.
    fn long_map() -> &'static Map {
        const WIDTH: usize = 70;
        let open = ".".repeat(WIDTH);
        let top = format!("@{}", &open[1..]);
        let wall = format!("{}.", "W".repeat(WIDTH - 1));
        let text = format!("legend\n. grass\nW wall\n@ grass spawn\nmap\n{top}\n{wall}\n{open}\n");
        let map = Map::parse(&text).expect("test map is valid");
        // Book ch. 15 (Box): `Box::leak` gives up ownership of the heap
        // value and returns a reference that lives as long as the program.
        // Fine for a test; a real map is a `static` (`map::plaza`).
        Box::leak(Box::new(map))
    }

    #[test]
    fn no_walk_longer_than_max_path_is_ever_broadcast() {
        let name = RoomName {
            key: RoomKind::Plaza,
            n: 1,
            lang: lambdaria_shared::Lang::Pt,
            place: None,
        };
        let map = long_map();
        let mut room = Room::new(name, map);
        let mut walker = join(&mut room, 1, 64);
        let mut other = join(&mut room, 2, 64);
        drain(&mut walker);
        drain(&mut other);
        let t0 = Instant::now();
        let spawn = spawn_of(map);
        let row = |x: usize, y: u16| TilePos {
            x: u16::try_from(x).unwrap(),
            y,
        };

        // Straight along the top row: exactly `MAX_PATH` steps is fine,
        // and the other member sees the whole walk.
        move_to(&mut room, row(MAX_PATH, 0), t0);
        assert_eq!(drain(&mut walker).len(), 1);
        let seen = walks(drain(&mut other));
        assert_eq!(seen.len(), 1, "{seen:?}");
        assert_eq!(seen[0].len(), MAX_PATH);

        // Back at spawn, long after, two requests past the cap: one step
        // farther along the row, and the tile just below spawn, which is
        // close as the crow flies but only reachable round the far end of
        // the wall. Both are refused to the walker, and the other member
        // gets no `Walk` at all.
        let later = t0 + ms(60_000);
        move_to(&mut room, spawn, later);
        drain(&mut walker);
        drain(&mut other);
        let below = row(0, 2);
        let round = find_path(map, spawn, below, usize::MAX).expect("reachable");
        assert!(round.len() > MAX_PATH, "{} steps", round.len());
        for to in [row(MAX_PATH + 1, 0), below] {
            move_to(&mut room, to, later + ms(60_000));
            assert_eq!(
                drain(&mut walker),
                [ServerMsg::Corrected { pos: spawn, seq: 0 }],
                "{to:?}"
            );
            assert!(drain(&mut other).is_empty(), "{to:?}");
        }
    }

    /// Board row 420: a click on a free tile that no walk reaches (grass
    /// walled in on every side) is refused with `Corrected`, and the
    /// player stays where they are; nobody else hears of it.
    #[test]
    fn move_to_a_walled_in_tile_is_refused() {
        let text = "legend\n. grass\nW wall\n@ grass spawn\nmap\n\
                    @....\n\
                    .....\n\
                    ..WWW\n\
                    ..W.W\n\
                    ..WWW\n";
        let map: &'static Map = Box::leak(Box::new(Map::parse(text).expect("test map is valid")));
        let name = RoomName {
            key: RoomKind::Plaza,
            n: 1,
            lang: lambdaria_shared::Lang::Pt,
            place: None,
        };
        let mut room = Room::new(name, map);
        let mut walker = join(&mut room, 1, 64);
        let mut other = join(&mut room, 2, 64);
        drain(&mut walker);
        drain(&mut other);
        let spawn = spawn_of(map);
        let inside = TilePos { x: 3, y: 3 };
        assert!(map.is_walkable(inside), "the target is free grass");

        move_to(&mut room, inside, Instant::now());

        assert_eq!(
            drain(&mut walker),
            [ServerMsg::Corrected { pos: spawn, seq: 0 }]
        );
        assert!(drain(&mut other).is_empty());
        // Still at spawn, as a newcomer sees.
        let mut late = join(&mut room, 3, 64);
        let Some(ServerMsg::Welcome { players, .. }) = drain(&mut late).into_iter().next() else {
            panic!("no welcome");
        };
        let at = players.iter().find(|p| p.id == PlayerId(1)).unwrap().pos;
        assert_eq!(at, spawn);
    }

    /// A player who is only back joins quietly: the others see them come,
    /// with no arrival for the chat (board rows 427, 428).
    #[test]
    fn a_quiet_join_says_so() {
        let mut room = room();
        let mut other = join(&mut room, 1, 64);
        drain(&mut other);
        let (outbox, _back) = mpsc::channel(64);
        room.handle(Command::Join {
            id: PlayerId(2),
            name: "Ana".to_string(),
            look: crate::guest::look(),
            at: None,
            outbox,
            who: Who::Account(7),
            hides: HashSet::new(),
            announce: false,
            studying: None,
        });
        let got = drain(&mut other);
        assert!(
            matches!(&got[..], [ServerMsg::Joined { player, quiet: true }] if player.id == PlayerId(2)),
            "{got:?}"
        );
    }

    #[test]
    fn commands_from_unknown_ids_are_ignored() {
        let mut room = room();
        let mut rx = join(&mut room, 1, 64);
        drain(&mut rx);
        let ghost = PlayerId(99);
        let to = TilePos { x: 20, y: 14 };
        room.handle(Command::MoveTo { id: ghost, to });
        room.handle(Command::Step {
            id: ghost,
            to,
            seq: 1,
        });
        room.handle(Command::Sit { id: ghost, at: to });
        room.handle(Command::Gesture {
            id: ghost,
            gesture: Gesture::Wave,
        });
        room.handle(Command::Say {
            id: ghost,
            msg: MessageId(1),
            text: "boo".to_string(),
            at: 0,
        });
        room.handle(Command::Typing { id: ghost });
        let (reply, mut answer) = oneshot::channel();
        room.handle(Command::UseDoor {
            id: ghost,
            arena: Ok(()),
            reply,
        });
        let (reply, mut sailed) = oneshot::channel();
        room.handle(Command::Sail {
            id: ghost,
            to: Place::Plaza,
            reply,
        });
        assert!(sailed.try_recv().is_err(), "no boat for a ghost");
        assert!(answer.try_recv().is_err(), "no exit for a ghost");
        room.handle(Command::Leave { id: ghost });
        assert!(drain(&mut rx).is_empty());
    }

    #[test]
    fn a_request_for_help_goes_to_the_others_who_hear_the_asker() {
        let mut room = room();
        let mut asker = join(&mut room, 1, 64);
        let mut muter = join(&mut room, 2, 64);
        let mut other = join(&mut room, 3, 64);
        room.handle(Command::SetHides {
            id: PlayerId(2),
            hides: HashSet::from([Who::Guest(PlayerId(1))]),
        });
        for rx in [&mut asker, &mut muter, &mut other] {
            drain(rx);
        }
        let master = MasterId::new("paper-boats").unwrap();
        room.handle(Command::HelpWanted {
            id: PlayerId(1),
            master: master.clone(),
            chapter: 2,
        });
        assert_eq!(drain(&mut asker), []);
        assert_eq!(drain(&mut muter), []);
        assert_eq!(
            drain(&mut other),
            [ServerMsg::HelpWanted {
                id: PlayerId(1),
                master,
                chapter: Some(2),
            }]
        );
    }

    #[test]
    fn a_look_the_member_already_has_is_not_announced() {
        let mut room = room();
        let mut rx = join(&mut room, 1, 64);
        let Some(ServerMsg::Welcome { players, .. }) = drain(&mut rx).into_iter().next() else {
            panic!("no welcome");
        };
        room.handle(Command::SetLook {
            id: PlayerId(1),
            look: players[0].look,
        });
        assert!(drain(&mut rx).is_empty());
    }

    #[test]
    fn a_member_who_hides_the_sender_gets_none_of_their_chat_or_gestures() {
        let mut room = room();
        let mut sender = join(&mut room, 1, 64);
        let mut muter = join(&mut room, 2, 64);
        let mut other = join(&mut room, 3, 64);
        room.handle(Command::SetHides {
            id: PlayerId(2),
            hides: HashSet::from([Who::Guest(PlayerId(1))]),
        });
        assert_eq!(
            drain(&mut muter).pop(),
            Some(ServerMsg::Hidden {
                ids: vec![PlayerId(1)]
            })
        );
        drain(&mut sender);
        drain(&mut other);

        let id = PlayerId(1);
        room.handle(Command::Gesture {
            id,
            gesture: Gesture::Wave,
        });
        room.handle(Command::Say {
            id,
            msg: MessageId(1),
            text: "oi".to_string(),
            at: 0,
        });
        room.handle(Command::Typing { id });
        assert!(drain(&mut muter).is_empty());
        assert_eq!(drain(&mut sender).len(), 2, "its own, but not its typing");
        assert_eq!(drain(&mut other).len(), 3);
    }

    /// On a map without a spawn (board row 69), a guest with no tile to
    /// go to still gets one, and nothing panics.
    #[test]
    fn a_room_on_a_map_without_spawn_never_panics() {
        let name = RoomName {
            key: RoomKind::StudyRoom,
            n: 1,
            lang: lambdaria_shared::Lang::Pt,
            place: None,
        };
        let map = lambdaria_shared::map::maps()
            .get(lambdaria_shared::map::STUDY_ROOM)
            .expect("the study room");
        let mut room = Room::new(name, map);
        let mut rx = join(&mut room, 1, 64);
        let Some(ServerMsg::Welcome { players, .. }) = drain(&mut rx).into_iter().next() else {
            panic!("no welcome");
        };
        assert!(map.is_walkable(players[0].pos));
    }

    /// A door hands the member back with their name, look and outbox; the
    /// others hear `Left`.
    #[test]
    fn a_door_hands_the_member_back() {
        let name = RoomName {
            key: RoomKind::StudyRoom,
            n: 1,
            lang: lambdaria_shared::Lang::Pt,
            place: None,
        };
        let map = lambdaria_shared::map::maps()
            .get(lambdaria_shared::map::STUDY_ROOM)
            .expect("the study room");
        let mut room = Room::new(name, map);
        let door = TilePos { x: 2, y: 7 };
        let (outbox, mut rx) = mpsc::channel(64);
        room.handle(Command::Join {
            id: PlayerId(1),
            name: "Kiwi 12".to_string(),
            look: crate::guest::look(),
            at: Some(door),
            outbox,
            who: Who::Account(7),
            hides: HashSet::from([Who::Account(8)]),
            announce: true,
            studying: None,
        });
        let mut other = join(&mut room, 2, 64);
        let now = Instant::now();
        // Nobody lands on a door tile: the member walks there first.
        room.handle_at(
            Command::MoveTo {
                id: PlayerId(1),
                to: door,
            },
            now,
        );
        drain(&mut rx);
        drain(&mut other);

        let (reply, mut answer) = oneshot::channel();
        room.handle_at(
            Command::UseDoor {
                id: PlayerId(1),
                arena: Ok(()),
                reply,
            },
            now + ms(1000),
        );
        let exit = answer.try_recv().unwrap().expect("through the door");
        assert_eq!(exit.name, "Kiwi 12");
        assert_eq!(exit.who, Who::Account(7));
        assert_eq!(exit.hides, HashSet::from([Who::Account(8)]));
        assert_eq!(exit.to.kind, RoomKind::Plaza);
        assert_eq!(exit.to.at, Some(TilePos { x: 10, y: 13 }));
        assert_eq!(drain(&mut other), [ServerMsg::Left { id: PlayerId(1) }]);
        assert_eq!(room.len(), 1);
        // The outbox is the same queue: what the next room sends arrives.
        exit.outbox.try_send(ServerMsg::Pong { nonce: 1 }).unwrap();
        assert_eq!(drain(&mut rx), [ServerMsg::Pong { nonce: 1 }]);
    }

    /// Asked for a free tile next to a door, the room never picks the
    /// door tile itself, even when it is the nearest free one.
    #[test]
    fn nobody_lands_on_a_door_tile() {
        let name = RoomName {
            key: RoomKind::StudyRoom,
            n: 1,
            lang: lambdaria_shared::Lang::Pt,
            place: None,
        };
        let map = lambdaria_shared::map::maps()
            .get(lambdaria_shared::map::STUDY_ROOM)
            .expect("the study room");
        let room = Room::new(name, map);
        let door = TilePos { x: 2, y: 7 };
        assert_ne!(room.free_tile(Some(door)), door);
    }

    /// The reasons a door is refused, each from the member's own room and
    /// tile.
    #[test]
    fn door_refusals_have_reasons() {
        let name = RoomName {
            key: RoomKind::Plaza,
            n: 1,
            lang: lambdaria_shared::Lang::Pt,
            place: None,
        };
        let mut room = Room::new(name, lambdaria_shared::map::plaza());
        let _rx = join(&mut room, 1, 64);
        let now = Instant::now();
        let member = room.members.get(&PlayerId(1)).unwrap();
        // Book ch. 9 (`Result`): the refusal is a value the test can
        // compare, not a panic.
        assert_eq!(
            door_way(&room.name, room.map, member, now),
            Err((DoorRefused::NotOnADoor, None))
        );

        let study_door = TilePos { x: 10, y: 12 };
        room.handle_at(
            Command::MoveTo {
                id: PlayerId(1),
                to: study_door,
            },
            now,
        );
        let member = room.members.get(&PlayerId(1)).unwrap();
        let later = now + ms(60_000);
        let to = door_way(&room.name, room.map, member, later).expect("an open door");
        assert_eq!(to.kind, RoomKind::StudyRoom);
    }

    /// M6 Task 11: the arena's door on the plaza is still shut. Whatever a
    /// tab sends from it, the answer is `Corrected` and the player stays, so
    /// no screen waits for a room that does not come.
    #[test]
    fn the_duel_arena_door_is_still_shut() {
        let mut room = Room::new(plaza_name(), lambdaria_shared::map::plaza());
        let mut rx = join(&mut room, 1, 64);
        drain(&mut rx);
        let door = pos(19, 10);
        room.members.get_mut(&PlayerId(1)).unwrap().view.pos = door;

        let (reply, mut answer) = oneshot::channel();
        room.handle(Command::UseDoor {
            id: PlayerId(1),
            arena: Ok(()),
            reply,
        });
        assert!(matches!(answer.try_recv(), Ok(Err(DoorRefused::Closed))));
        assert_eq!(drain(&mut rx), [ServerMsg::Corrected { pos: door, seq: 0 }]);
        assert_eq!(room.len(), 1);
    }

    /// M6: a link to the Duel Arena's map leads to that room, and its way out
    /// back to the plaza, in front of the arena.
    #[test]
    fn the_duel_arena_door_pair_is_understood() {
        let into = Link {
            map: lambdaria_shared::map::DUEL_ARENA.to_string(),
            at: pos(5, 7),
        };
        let to = door_destination(&plaza_name(), &into).expect("a room");
        assert_eq!(to.kind, RoomKind::DuelArena);
        assert_eq!(to.place(), None);

        let map = lambdaria_shared::map::maps()
            .get(lambdaria_shared::map::DUEL_ARENA)
            .expect("the Duel Arena");
        let out = map
            .door_at(pos(5, 8))
            .and_then(|door| door.link.as_ref())
            .expect("the way out");
        let from = RoomName {
            key: RoomKind::DuelArena,
            ..plaza_name()
        };
        let back = door_destination(&from, out).expect("the plaza");
        assert_eq!(back.kind, RoomKind::Plaza);
        assert_eq!(back.at, Some(pos(19, 11)));
    }

    fn jvm() -> IslandRef {
        IslandRef::try_from("java/jvm".to_string()).unwrap()
    }

    fn pos(x: u16, y: u16) -> TilePos {
        TilePos { x, y }
    }

    /// Sends `Sail { to }` at `at` and returns the room's answer.
    fn sail_at(room: &mut Room, to: Place, at: Instant) -> Option<Exit> {
        let (reply, mut answer) = oneshot::channel();
        room.handle_at(
            Command::Sail {
                id: PlayerId(1),
                to,
                reply,
            },
            at,
        );
        answer.try_recv().unwrap()
    }

    /// A boat leaves only from a sailing point's front tile, once the walk
    /// there is over, and never for an arena (ADR 040).
    #[test]
    fn a_sail_needs_the_dock_and_the_walk_over() {
        static MAP: OnceLock<Map> = OnceLock::new();
        let map = MAP.get_or_init(|| {
            Map::parse(include_str!("../tests/fixtures/plaza-dock.map")).expect("the fixture")
        });
        let name = RoomName {
            key: RoomKind::Plaza,
            n: 1,
            lang: lambdaria_shared::Lang::Pt,
            place: None,
        };
        let mut room = Room::new(name, map);
        let mut rx = join(&mut room, 1, 64);
        drain(&mut rx);
        let now = Instant::now();
        let not_at_dock = |pos| {
            vec![
                ServerMsg::SailRefused {
                    reason: SailRefusal::NotAtDock,
                },
                ServerMsg::Corrected { pos, seq: 0 },
            ]
        };

        // On the spawn, three tiles from the dock.
        assert!(sail_at(&mut room, Place::Island(jvm()), now).is_none());
        assert_eq!(drain(&mut rx), not_at_dock(pos(5, 3)));

        // Walking there: 750 ms, so not yet at 100 ms.
        room.handle_at(
            Command::MoveTo {
                id: PlayerId(1),
                to: pos(5, 6),
            },
            now,
        );
        drain(&mut rx);
        assert!(sail_at(&mut room, Place::Island(jvm()), now + ms(100)).is_none());
        assert_eq!(drain(&mut rx), not_at_dock(pos(5, 6)));

        // There, but an arena is no boat trip.
        let later = now + ms(1_000);
        assert!(sail_at(&mut room, Place::Arena(jvm()), later).is_none());
        assert_eq!(drain(&mut rx), not_at_dock(pos(5, 6)));

        let exit = sail_at(&mut room, Place::Island(jvm()), later).expect("sailed");
        assert_eq!(
            exit.to,
            Destination {
                kind: RoomKind::Island,
                island: Some(jvm()),
                at: None,
            }
        );
        assert_eq!(room.len(), 0);
    }

    /// The arena door opens only when the connection says so, and says why
    /// it stays shut; its way out leads back to the same island.
    #[test]
    fn an_arena_door_is_gated_and_leads_to_its_island() {
        let island = RoomName {
            key: RoomKind::Island,
            n: 2,
            lang: lambdaria_shared::Lang::En,
            place: Some(jvm()),
        };
        let maps = lambdaria_shared::map::maps();
        let map = maps.get(lambdaria_shared::map::ISLAND_JVM).unwrap();
        let mut room = Room::new(island.clone(), map);
        let (outbox, mut rx) = mpsc::channel(64);
        room.handle(Command::Join {
            id: PlayerId(1),
            name: "Kiwi 12".to_string(),
            look: crate::guest::look(),
            at: Some(pos(23, 9)),
            outbox,
            who: Who::Guest(PlayerId(1)),
            hides: HashSet::new(),
            announce: true,
            studying: None,
        });
        let now = Instant::now();
        room.handle_at(
            Command::MoveTo {
                id: PlayerId(1),
                to: pos(23, 8),
            },
            now,
        );
        drain(&mut rx);
        let use_door = |room: &mut Room, arena| {
            let (reply, mut answer) = oneshot::channel();
            room.handle_at(
                Command::UseDoor {
                    id: PlayerId(1),
                    arena,
                    reply,
                },
                now + ms(1_000),
            );
            answer.try_recv().unwrap()
        };

        let shut = use_door(&mut room, Err(Barred::SignInToPlay));
        assert_eq!(shut.err(), Some(DoorRefused::Barred));
        assert_eq!(
            drain(&mut rx),
            [
                ServerMsg::DoorRefused {
                    reason: Barred::SignInToPlay
                },
                ServerMsg::Corrected {
                    pos: pos(23, 8),
                    seq: 0
                },
            ]
        );
        let exit = use_door(&mut room, Ok(())).expect("the door opens");
        assert_eq!(
            exit.to,
            Destination {
                kind: RoomKind::Arena,
                island: Some(jvm()),
                at: Some(pos(5, 7)),
            }
        );

        // From the arena of that island, the way out is the island; from
        // the plaza, a link to an island map is no door at all.
        let arena = RoomName {
            key: RoomKind::Arena,
            ..island
        };
        let out = Link {
            map: lambdaria_shared::map::ISLAND_JVM.to_string(),
            at: pos(23, 9),
        };
        assert_eq!(
            door_destination(&arena, &out),
            Some(Destination {
                kind: RoomKind::Island,
                island: Some(jvm()),
                at: Some(pos(23, 9)),
            })
        );
        assert_eq!(door_destination(&plaza_name(), &out), None);
    }

    fn plaza_name() -> RoomName {
        RoomName {
            key: RoomKind::Plaza,
            n: 1,
            lang: lambdaria_shared::Lang::Pt,
            place: None,
        }
    }

    /// The room as an arena, whose members get the group signs.
    fn arena() -> Room {
        let name = RoomName {
            key: RoomKind::Arena,
            place: Some(jvm()),
            ..plaza_name()
        };
        Room::new(name, m1_plaza())
    }

    /// Group `group`, led by `leader`, with `players` in it.
    fn sign(group: u32, leader: u32, players: u8) -> GroupSign {
        GroupSign {
            group: GroupId(group),
            leader: PlayerId(leader),
            boss: BossId::new("jvm-golem").unwrap(),
            players,
            open: true,
        }
    }

    fn hide(room: &mut Room, id: u32, hidden: &[u32]) {
        room.handle(Command::SetHides {
            id: PlayerId(id),
            hides: hidden.iter().map(|&h| Who::Guest(PlayerId(h))).collect(),
        });
    }

    /// Only the messages about signs, in order.
    fn sign_news(rx: &mut mpsc::Receiver<ServerMsg>) -> Vec<ServerMsg> {
        let mut news = drain(rx);
        news.retain(|msg| {
            matches!(
                msg,
                ServerMsg::GroupSigns { .. }
                    | ServerMsg::GroupSign { .. }
                    | ServerMsg::GroupSignGone { .. }
            )
        });
        news
    }

    #[test]
    fn whoever_arrives_in_an_arena_gets_its_signs_last() {
        let mut room = arena();
        let mut leader = join(&mut room, 1, 64);
        assert_eq!(
            sign_news(&mut leader),
            [ServerMsg::GroupSigns { signs: vec![] }]
        );
        room.handle(Command::ShowSign {
            sign: sign(5, 1, 1),
        });
        assert_eq!(
            sign_news(&mut leader),
            [ServerMsg::GroupSign {
                sign: sign(5, 1, 1)
            }]
        );
        let mut late = join(&mut room, 2, 64);
        let got = drain(&mut late);
        assert!(matches!(got[0], ServerMsg::Welcome { .. }));
        assert!(matches!(got[1], ServerMsg::Hidden { .. }));
        assert_eq!(
            got[2],
            ServerMsg::GroupSigns {
                signs: vec![sign(5, 1, 1)]
            }
        );
        // A resync tells the same again.
        room.handle(Command::Resync { id: PlayerId(2) });
        assert_eq!(
            sign_news(&mut late),
            [ServerMsg::GroupSigns {
                signs: vec![sign(5, 1, 1)]
            }]
        );
    }

    #[test]
    fn a_sign_changes_and_goes_and_is_told_once() {
        let mut room = arena();
        let mut rx = join(&mut room, 1, 64);
        drain(&mut rx);
        for _ in 0..2 {
            room.handle(Command::ShowSign {
                sign: sign(5, 1, 2),
            });
        }
        room.handle(Command::HideSign { group: GroupId(5) });
        room.handle(Command::HideSign { group: GroupId(5) });
        assert_eq!(
            drain(&mut rx),
            [
                ServerMsg::GroupSign {
                    sign: sign(5, 1, 2)
                },
                ServerMsg::GroupSignGone { group: GroupId(5) },
            ]
        );
        assert!(room.signs.is_empty());
    }

    #[test]
    fn a_plaza_sends_no_signs_on_arrival() {
        let mut room = room();
        let mut rx = join(&mut room, 1, 64);
        assert!(sign_news(&mut rx).is_empty());
    }

    #[test]
    fn a_hide_in_either_direction_hides_the_sign() {
        let mut room = arena();
        let mut leader = join(&mut room, 1, 64);
        let mut other = join(&mut room, 2, 64);
        room.handle(Command::ShowSign {
            sign: sign(5, 1, 1),
        });
        drain(&mut leader);
        drain(&mut other);

        // The other hides the leader, and stops: gone, then back.
        hide(&mut room, 2, &[1]);
        assert_eq!(
            sign_news(&mut other),
            [ServerMsg::GroupSignGone { group: GroupId(5) }]
        );
        hide(&mut room, 2, &[]);
        assert_eq!(sign_news(&mut other).len(), 1);

        // The leader hides the other: the same, and the leader keeps their
        // own sign.
        hide(&mut room, 1, &[2]);
        assert_eq!(
            sign_news(&mut other),
            [ServerMsg::GroupSignGone { group: GroupId(5) }]
        );
        assert!(sign_news(&mut leader).is_empty());

        // A change to a hidden sign is not told, and an arrival that the
        // leader hides does not see it either.
        room.handle(Command::ShowSign {
            sign: sign(5, 1, 2),
        });
        assert!(sign_news(&mut other).is_empty());
        room.handle(Command::Resync { id: PlayerId(2) });
        assert_eq!(
            sign_news(&mut other),
            [ServerMsg::GroupSigns { signs: vec![] }]
        );
    }

    #[test]
    fn a_member_too_slow_for_a_sign_is_dropped_alone() {
        let mut room = arena();
        let mut quick = join(&mut room, 1, 64);
        // Room for the three messages of an arrival, and no more.
        let _slow = join(&mut room, 2, 3);
        drain(&mut quick);
        room.handle(Command::ShowSign {
            sign: sign(5, 1, 1),
        });
        assert_eq!(
            drain(&mut quick),
            [
                ServerMsg::GroupSign {
                    sign: sign(5, 1, 1)
                },
                ServerMsg::Left { id: PlayerId(2) },
            ]
        );
        assert_eq!(room.len(), 1);
    }

    fn study(room: &mut Room, id: u32, master: Option<&str>) {
        room.handle(Command::Studying {
            id: PlayerId(id),
            master: master.map(|master| MasterId::new(master).unwrap()),
        });
    }

    fn mark(id: u32, master: Option<&str>) -> ServerMsg {
        ServerMsg::Studying {
            id: PlayerId(id),
            master: master.map(|master| MasterId::new(master).unwrap()),
        }
    }

    /// Who studies what in the `Welcome` among `msgs`.
    fn marks(msgs: &[ServerMsg]) -> Vec<(u32, Option<String>)> {
        msgs.iter()
            .find_map(|msg| match msg {
                ServerMsg::Welcome { players, .. } => Some(
                    players
                        .iter()
                        .map(|p| {
                            let master = p.studying.as_ref().map(|m| m.as_str().to_string());
                            (p.id.0, master)
                        })
                        .collect(),
                ),
                _ => None,
            })
            .expect("a Welcome")
    }

    #[test]
    fn a_mark_is_told_once_and_kept_for_newcomers() {
        let mut room = room();
        let mut a = join(&mut room, 1, 64);
        let mut b = join(&mut room, 2, 64);
        drain(&mut a);
        drain(&mut b);

        study(&mut room, 1, Some("paper-boats"));
        study(&mut room, 1, Some("paper-boats"));
        assert_eq!(drain(&mut a), vec![mark(1, Some("paper-boats"))]);
        assert_eq!(drain(&mut b), vec![mark(1, Some("paper-boats"))]);

        let mut c = join(&mut room, 3, 64);
        let seen = Some("paper-boats".to_string());
        assert_eq!(marks(&drain(&mut c)), vec![(1, seen), (2, None), (3, None)]);
        drain(&mut b);

        study(&mut room, 1, None);
        assert_eq!(drain(&mut b), vec![mark(1, None)]);
        let mut d = join(&mut room, 4, 64);
        assert!(marks(&drain(&mut d)).iter().all(|(_, m)| m.is_none()));
    }

    #[test]
    fn whoever_does_not_hear_a_player_gets_no_mark() {
        let mut room = room();
        let mut a = join(&mut room, 1, 64);
        let mut b = join(&mut room, 2, 64);
        study(&mut room, 2, Some("paper-boats"));
        drain(&mut a);
        drain(&mut b);

        // Hidden during the lesson: the mark goes, and only theirs.
        hide(&mut room, 1, &[2]);
        let news = drain(&mut a);
        assert!(news.contains(&mark(2, None)), "{news:?}");
        study(&mut room, 2, Some("tin-cans"));
        assert_eq!(drain(&mut a), vec![]);
        room.handle(Command::Resync { id: PlayerId(1) });
        assert_eq!(marks(&drain(&mut a)), vec![(1, None), (2, None)]);

        // Heard again: it comes back.
        hide(&mut room, 1, &[]);
        let news = drain(&mut a);
        assert!(news.contains(&mark(2, Some("tin-cans"))), "{news:?}");
    }

    #[test]
    fn an_arrival_keeps_its_mark_only_for_those_who_hear() {
        let mut room = room();
        let mut a = join(&mut room, 1, 64);
        let mut b = join(&mut room, 2, 64);
        hide(&mut room, 1, &[3]);
        drain(&mut a);
        drain(&mut b);
        let (outbox, _c) = mpsc::channel(64);
        room.handle(Command::Join {
            id: PlayerId(3),
            name: crate::guest::name(),
            look: crate::guest::look(),
            at: None,
            outbox,
            who: Who::Guest(PlayerId(3)),
            hides: HashSet::new(),
            announce: true,
            studying: Some(MasterId::new("paper-boats").unwrap()),
        });
        let joined = |msgs: Vec<ServerMsg>| {
            msgs.into_iter().find_map(|msg| match msg {
                ServerMsg::Joined { player, .. } => Some(player.studying),
                _ => None,
            })
        };
        assert_eq!(joined(drain(&mut a)), Some(None));
        let seen = Some(MasterId::new("paper-boats").unwrap());
        assert_eq!(joined(drain(&mut b)), Some(seen));
    }
}
