//! A room as a Tokio task (ADR 010): it owns its members and their
//! positions, and nothing else can touch them. Connections talk to it by
//! sending [`Command`]s to its inbox; it answers through each member's own
//! outbox.

use std::collections::{HashMap, HashSet, VecDeque};

use lambdaria_shared::map::Map;
use lambdaria_shared::path::{find_path, is_valid_step};
use lambdaria_shared::protocol::{MAX_PATH, PlayerId, PlayerView, RoomName, ServerMsg, TilePos};
use tokio::sync::mpsc;
use tokio::sync::mpsc::error::TrySendError;

use crate::guest;

/// What a connection asks the room to do.
#[derive(Debug)]
pub enum Command {
    /// A guest arrives. The room answers through `outbox`, starting with
    /// `Welcome`.
    Join {
        id: PlayerId,
        outbox: mpsc::Sender<ServerMsg>,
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
    view: PlayerView,
    outbox: mpsc::Sender<ServerMsg>,
    /// The last `Step` seq handled, for `Corrected`.
    last_seq: u32,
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
}

impl Room {
    pub fn new(name: RoomName, map: &'static Map) -> Room {
        Room {
            name,
            map,
            members: HashMap::new(),
        }
    }

    pub fn handle(&mut self, command: Command) {
        match command {
            Command::Join { id, outbox } => self.join(id, outbox),
            Command::Leave { id } => self.leave(id),
            Command::MoveTo { id, to } => self.move_to(id, to),
            Command::Step { id, to, seq } => self.step(id, to, seq),
        }
    }

    fn join(&mut self, id: PlayerId, outbox: mpsc::Sender<ServerMsg>) {
        let view = PlayerView {
            id,
            name: guest::name(),
            look: guest::look(),
            pos: self.free_tile(),
        };
        self.broadcast(ServerMsg::Joined {
            player: view.clone(),
        });
        let member = Member {
            view,
            outbox,
            last_seq: 0,
        };
        self.members.insert(id, member);
        let mut players: Vec<PlayerView> = self.members.values().map(|m| m.view.clone()).collect();
        // `HashMap` has no fixed order; sorting makes the snapshot stable.
        players.sort_by_key(|p| p.id);
        let welcome = ServerMsg::Welcome {
            you: id,
            room: self.name.clone(),
            players,
        };
        self.send_to(id, welcome);
    }

    fn leave(&mut self, id: PlayerId) {
        // A member the room already dropped as too slow leaves twice; the
        // second time there is nothing to do.
        if self.members.remove(&id).is_some() {
            self.broadcast(ServerMsg::Left { id });
        }
    }

    /// A click or tap: plan the path from where the server has the player,
    /// never from anything the client says (ADR 011).
    fn move_to(&mut self, id: PlayerId, to: TilePos) {
        let Some(member) = self.members.get_mut(&id) else {
            return;
        };
        let from = member.view.pos;
        if to == from {
            // Already there: a no-op, with no empty Walk and no Corrected.
            return;
        }
        match find_path(self.map, from, to, MAX_PATH) {
            Some(path) => {
                member.view.pos = to;
                self.broadcast(ServerMsg::Walk { id, path });
            }
            None => {
                let seq = member.last_seq;
                self.send_to(id, ServerMsg::Corrected { pos: from, seq });
            }
        }
    }

    /// A key press: one tile from the stored position.
    fn step(&mut self, id: PlayerId, to: TilePos, seq: u32) {
        let Some(member) = self.members.get_mut(&id) else {
            return;
        };
        member.last_seq = seq;
        let from = member.view.pos;
        if is_valid_step(self.map, from, to) {
            member.view.pos = to;
            self.broadcast(ServerMsg::Walk { id, path: vec![to] });
        } else {
            self.send_to(id, ServerMsg::Corrected { pos: from, seq });
        }
    }

    /// Spawn if nobody stands there, or else the nearest walkable tile with
    /// nobody on it, searching outward step by step.
    fn free_tile(&self) -> TilePos {
        let taken: HashSet<TilePos> = self.members.values().map(|m| m.view.pos).collect();
        let spawn = self.map.spawn();
        let mut seen = HashSet::from([spawn]);
        let mut queue = VecDeque::from([spawn]);
        while let Some(p) = queue.pop_front() {
            if !taken.contains(&p) {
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
        let mut slow = Vec::new();
        for member in self.members.values() {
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

#[cfg(test)]
mod tests {
    use lambdaria_shared::map::plaza;
    use lambdaria_shared::protocol::RoomKind;

    use super::*;

    fn room() -> Room {
        let name = RoomName {
            key: RoomKind::Plaza,
            n: 1,
        };
        Room::new(name, plaza())
    }

    fn join(room: &mut Room, id: u32, capacity: usize) -> mpsc::Receiver<ServerMsg> {
        let (outbox, rx) = mpsc::channel(capacity);
        room.handle(Command::Join {
            id: PlayerId(id),
            outbox,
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
            let Some(ServerMsg::Welcome { players, .. }) = drain(&mut rx).pop() else {
                panic!("no welcome");
            };
            let me = players.iter().find(|p| p.id == PlayerId(id)).unwrap();
            assert!(plaza().is_walkable(me.pos));
            assert!(seen.insert(me.pos), "two guests on {:?}", me.pos);
            outboxes.push(rx);
        }
        assert_eq!(room.len(), 50);
    }

    #[test]
    fn a_full_outbox_drops_the_member_not_the_room() {
        let mut room = room();
        let mut fast = join(&mut room, 1, 64);
        // Capacity 1: the Welcome fills it, and nobody reads it.
        let _slow = join(&mut room, 2, 1);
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
        room.handle(Command::Leave { id: ghost });
        assert!(drain(&mut rx).is_empty());
    }
}
