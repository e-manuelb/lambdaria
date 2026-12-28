//! What the windows of a group show: values that the page writes
//! ([`Groups::view`](super::Groups::view)) and the windows' program reads, as
//! part of a message (`group_link.rs`). A change to a type here changes that
//! message, so `group_link::VERSION` goes up with it.
//!
//! Plain Rust, tested on the host.

use lambdaria_shared::content::BossId;
use lambdaria_shared::group::MIN_PLAYERS;
use lambdaria_shared::protocol::{GroupId, GroupMember, Look, PlayerId};
use serde::{Deserialize, Serialize};

/// Which window about groups is open.
// Book ch. 6 (one enum per screen): there is never a card over the lobby or
// a lobby beside the list, and the type has no way to write one.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Screen {
    /// The groups of this arena, the text of the signs.
    List,
    /// The card of one sign.
    Card(GroupId),
    /// The player's group.
    Lobby,
    /// The lobby, asking whether this member is to be taken out.
    Removing(PlayerId),
    /// The connection dropped with the lobby open: which boss it was for.
    Lost(BossId),
}

/// What a sign says of its group.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SignState {
    Open,
    Full,
    Fighting,
}

/// One sign, with what its picture and its row in the list need.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Sign {
    pub group: GroupId,
    pub leader: PlayerId,
    /// The leader's name and look, from the room.
    pub name: String,
    pub look: Look,
    pub boss: BossId,
    pub players: u8,
    pub state: SignState,
    /// The player's own group.
    pub own: bool,
}

/// The leader left, and who leads now.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Led {
    pub gone: String,
    pub leader: String,
    /// The player leads now.
    pub you: bool,
}

/// The group the player is in.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Lobby {
    pub group: GroupId,
    pub boss: BossId,
    pub leader: PlayerId,
    pub you: PlayerId,
    /// In the order they joined, as the server sends them.
    pub members: Vec<GroupMember>,
    /// The fight goes on.
    pub fighting: bool,
    /// Shown once the leader changed, until the lobby is closed.
    pub led: Option<Led>,
}

impl Lobby {
    pub fn leads(&self) -> bool {
        self.leader == self.you
    }

    /// Whether the fight can be asked for: the leader's to do, with someone
    /// else there and no fight going on.
    pub fn can_start(&self) -> bool {
        self.leads() && !self.fighting && self.members.len() >= MIN_PLAYERS
    }

    /// Whether the player may take `id` out of the group.
    pub fn can_remove(&self, id: PlayerId) -> bool {
        self.leads() && !self.fighting && id != self.you && self.member(id).is_some()
    }

    pub fn member(&self, id: PlayerId) -> Option<&GroupMember> {
        self.members.iter().find(|m| m.id == id)
    }

    pub fn leader_name(&self) -> &str {
        self.member(self.leader).map_or("", |m| m.name.as_str())
    }
}

/// A request that waits for its answer. One at a time, so a double click
/// asks once.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Asked {
    Open,
    Join(GroupId),
    Start,
}

/// The names of a boss and of its island, which only the page has.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BossLabel {
    pub id: BossId,
    pub name: String,
    /// The island's number in its track, from 1.
    pub island_n: usize,
    pub island_name: String,
}

/// The open window about groups, with all it needs to be drawn.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct View {
    pub screen: Screen,
    /// Every sign for the list, the one of a card, and none for the rest.
    pub signs: Vec<Sign>,
    /// The player's group, while its window is open.
    pub lobby: Option<Lobby>,
    pub asked: Option<Asked>,
    /// The bosses named in here. One is missing while the names load.
    pub bosses: Vec<BossLabel>,
}

impl View {
    pub fn sign(&self, group: GroupId) -> Option<&Sign> {
        self.signs.iter().find(|s| s.group == group)
    }

    /// Whether a request waits for its answer.
    pub fn busy(&self) -> bool {
        self.asked.is_some()
    }

    /// Whether the place asked for in `group` waits for its answer.
    pub fn joining(&self, group: GroupId) -> bool {
        self.asked == Some(Asked::Join(group))
    }

    pub fn boss(&self, id: &BossId) -> Option<&BossLabel> {
        self.bosses.iter().find(|b| b.id == *id)
    }

    /// The boss's name, or its id while the names are not loaded.
    pub fn boss_name(&self, id: &BossId) -> String {
        self.boss(id)
            .map_or_else(|| id.to_string(), |boss| boss.name.clone())
    }
}
