//! Forming a group for a boss fight, as the client follows it (M8 Task 8,
//! ADR 061 and 062): the signs over the leaders in an arena, and the group
//! the player is in until the fight begins.
//!
//! Driven only by server messages. The server is the judge of who gets in,
//! who leads and who is out; this remembers what it said and which window
//! shows it. A request the player makes gives back the message to send, and
//! changes nothing here before the answer, except leaving: the server does
//! not answer that one.
//!
//! The fight itself is not drawn yet (M8 Task 9). Its messages only keep
//! [`Lobby::fighting`] right.
//!
//! Plain Rust, tested on the host.

use std::collections::{BTreeMap, BTreeSet};

use lambdaria_shared::content::BossId;
use lambdaria_shared::group::{MAX_PLAYERS, MIN_PLAYERS};
use lambdaria_shared::protocol::{
    ClientMsg, GroupId, GroupMember, GroupSign, Look, PlayerId, RoomName, ServerMsg,
};
use lambdaria_shared::study::GroupRefusal;

/// Which window about groups is open.
// Book ch. 6 (one enum per screen): there is never a card over the lobby or
// a lobby beside the list, and the type has no way to write one.
#[derive(Debug, Clone, PartialEq, Eq)]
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
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SignState {
    Open,
    Full,
    Fighting,
}

/// One sign, with what its picture and its row in the list need.
#[derive(Debug, Clone, PartialEq, Eq)]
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
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Led {
    pub gone: String,
    pub leader: String,
    /// The player leads now.
    pub you: bool,
}

/// The group the player is in.
#[derive(Debug, Clone, PartialEq, Eq)]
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

/// Something to tell the player that no window shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Notice {
    Refused(GroupRefusal),
    /// The connection dropped, and the group with it.
    Lost,
}

/// A request that waits for its answer. One at a time, so a double click
/// asks once.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Ask {
    Open,
    Join(GroupId),
    Start,
}

/// What the player knows of the groups around them, and of their own.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Groups {
    /// The room, and the player's id in it.
    place: Option<(RoomName, PlayerId)>,
    /// The players of the room: a sign only has its leader's id.
    people: BTreeMap<PlayerId, (String, Look)>,
    signs: BTreeMap<GroupId, GroupSign>,
    lobby: Option<Lobby>,
    screen: Option<Screen>,
    asked: Option<Ask>,
    /// The group just left. A state sent before the server heard of it must
    /// not bring the lobby back.
    left: Option<Lobby>,
    /// The groups a leader took the player out of.
    removed_from: BTreeSet<GroupId>,
}

impl Groups {
    /// Whether `msg` can change something here. The room sends many others,
    /// and those wake nobody.
    pub fn hears(msg: &ServerMsg) -> bool {
        matches!(
            msg,
            ServerMsg::Welcome { .. }
                | ServerMsg::Joined { .. }
                | ServerMsg::Left { .. }
                | ServerMsg::LookChanged { .. }
                | ServerMsg::GroupSigns { .. }
                | ServerMsg::GroupSign { .. }
                | ServerMsg::GroupSignGone { .. }
                | ServerMsg::GroupState { .. }
                | ServerMsg::GroupTurn { .. }
                | ServerMsg::GroupHelped { .. }
                | ServerMsg::GroupResult { .. }
                | ServerMsg::GroupPassed { .. }
                | ServerMsg::GroupCoffeeDrunk { .. }
                | ServerMsg::GroupWaiting { .. }
                | ServerMsg::GroupOver { .. }
                | ServerMsg::GroupRefused { .. }
        )
    }

    /// Takes a message of the server. Those about something else change
    /// nothing.
    pub fn on_server(&mut self, msg: &ServerMsg) -> Option<Notice> {
        // Book ch. 18 (patterns): `..` skips the fields nothing here reads,
        // and `|` gives one arm to all the messages of a fight.
        match msg {
            ServerMsg::Welcome {
                you, room, players, ..
            } => {
                let place = Some((room.clone(), *you));
                // A `Welcome` to the room the player is already in leaves
                // the group as it is; any other one is a door, a boat or a
                // new connection, and the server forgot the group.
                let stays = self.place == place;
                self.place = place;
                self.people = players
                    .iter()
                    .map(|p| (p.id, (p.name.clone(), p.look)))
                    .collect();
                self.signs.clear();
                self.enter_room(stays);
                return None;
            }
            ServerMsg::Joined { player, .. } => {
                self.people
                    .insert(player.id, (player.name.clone(), player.look));
            }
            ServerMsg::Left { id } => {
                self.people.remove(id);
            }
            ServerMsg::LookChanged { id, look } => {
                if let Some((_, old)) = self.people.get_mut(id) {
                    *old = *look;
                }
            }
            ServerMsg::GroupSigns { signs } => {
                self.signs = signs.iter().map(|s| (s.group, s.clone())).collect();
            }
            ServerMsg::GroupSign { sign } => {
                self.signs.insert(sign.group, sign.clone());
            }
            ServerMsg::GroupSignGone { group } => {
                self.signs.remove(group);
            }
            ServerMsg::GroupState {
                group,
                boss,
                leader,
                you,
                members,
                state,
            } => self.on_state(Lobby {
                group: *group,
                boss: boss.clone(),
                leader: *leader,
                you: *you,
                members: members.clone(),
                fighting: state.is_some(),
                led: None,
            }),
            ServerMsg::GroupTurn { .. }
            | ServerMsg::GroupHelped { .. }
            | ServerMsg::GroupResult { .. }
            | ServerMsg::GroupPassed { .. }
            | ServerMsg::GroupCoffeeDrunk { .. }
            | ServerMsg::GroupWaiting { .. } => self.set_fighting(true),
            ServerMsg::GroupOver { .. } => self.set_fighting(false),
            ServerMsg::GroupRefused { reason, .. } => return self.on_refused(reason),
            _ => return None,
        }
        self.close_if_gone()
    }

    fn enter_room(&mut self, stays: bool) {
        self.left = None;
        self.asked = None;
        if !stays {
            self.lobby = None;
        }
        // The screen that says the connection dropped waits for the player.
        let keeps = match &self.screen {
            Some(Screen::Lost(_)) => true,
            Some(Screen::Lobby | Screen::Removing(_)) => stays,
            Some(Screen::List | Screen::Card(_)) | None => false,
        };
        if !keeps {
            self.screen = None;
        }
    }

    fn on_state(&mut self, mut now: Lobby) {
        if let Some(left) = &mut self.left
            && left.group == now.group
        {
            *left = now;
            return;
        }
        let answers = match self.asked {
            Some(Ask::Open) => self.lobby.as_ref().is_none_or(|l| l.group != now.group),
            Some(Ask::Join(group)) => group == now.group,
            Some(Ask::Start) => now.fighting || !now.leads(),
            None => false,
        };
        if answers {
            self.asked = None;
        }
        self.left = None;
        // Book ch. 6 (`if let`): the same group as before is a change of it,
        // anything else is a group the player has just got into.
        let before = self.lobby.take().filter(|l| l.group == now.group);
        if let Some(before) = before {
            now.led = if before.leader == now.leader {
                before.led
            } else {
                Some(Led {
                    gone: before.leader_name().to_string(),
                    leader: now.leader_name().to_string(),
                    you: now.leads(),
                })
            };
            if let Some(Screen::Removing(id)) = self.screen
                && !now.can_remove(id)
            {
                self.screen = Some(Screen::Lobby);
            }
        } else {
            self.screen = Some(Screen::Lobby);
        }
        self.lobby = Some(now);
    }

    fn set_fighting(&mut self, fighting: bool) {
        let Some(lobby) = &mut self.lobby else {
            return;
        };
        lobby.fighting = fighting;
        if fighting {
            if self.asked == Some(Ask::Start) {
                self.asked = None;
            }
            if matches!(self.screen, Some(Screen::Removing(_))) {
                self.screen = Some(Screen::Lobby);
            }
        }
    }

    fn on_refused(&mut self, reason: &GroupRefusal) -> Option<Notice> {
        let notice = Some(Notice::Refused(reason.clone()));
        // The answer to a new try at a group that took the player out says
        // the same as being taken out of the one they are in now.
        if let (GroupRefusal::Removed, Some(Ask::Join(group))) = (reason, self.asked)
            && self.removed_from.contains(&group)
        {
            self.asked = None;
            return notice;
        }
        let out = matches!(
            reason,
            GroupRefusal::Removed | GroupRefusal::Away | GroupRefusal::NoGroup
        );
        if out && let Some(lobby) = self.lobby.take() {
            if *reason == GroupRefusal::Removed {
                self.removed_from.insert(lobby.group);
            }
            if self.asked == Some(Ask::Start) {
                self.asked = None;
            }
            if self.shows_lobby() {
                self.screen = None;
            }
            return notice;
        }
        if self.asked.take().is_some() || self.lobby.is_some() {
            return notice;
        }
        // The request to leave was one too many in a short time, and the
        // player is still in the group.
        if *reason == GroupRefusal::SlowDown
            && let Some(left) = self.left.take()
        {
            self.lobby = Some(left);
            self.screen = Some(Screen::Lobby);
            return notice;
        }
        // The late answer to something of a group the player left.
        None
    }

    /// Closes the card of a sign that went away, and a list with no sign.
    fn close_if_gone(&mut self) -> Option<Notice> {
        let gone = match self.screen {
            Some(Screen::Card(group)) => !self.seen(group),
            Some(Screen::List) => self.sign_count() == 0,
            _ => false,
        };
        if !gone {
            return None;
        }
        self.screen = None;
        // The answer to a request on its way will say it.
        let answer_comes = matches!(self.asked, Some(Ask::Join(_)));
        (!answer_comes).then_some(Notice::Refused(GroupRefusal::NoGroup))
    }

    /// The connection is not there. The server took the player out of the
    /// group when it dropped. With `quiet` another screen says why (the
    /// account plays in another window, or is banned) and none stays here.
    pub fn connection_lost(&mut self, quiet: bool) -> Option<Notice> {
        let shown = self.shows_lobby();
        self.signs.clear();
        self.left = None;
        self.asked = None;
        self.place = None;
        let lobby = self.lobby.take();
        if quiet {
            self.screen = None;
            return None;
        }
        // Book ch. 6 (matching on two values at once): was there a group,
        // and was it on the screen?
        match (lobby, shown) {
            (Some(lobby), true) => {
                self.screen = Some(Screen::Lost(lobby.boss));
                None
            }
            (Some(_), false) => {
                self.screen = None;
                Some(Notice::Lost)
            }
            (None, _) => {
                if !matches!(self.screen, Some(Screen::Lost(_))) {
                    self.screen = None;
                }
                None
            }
        }
    }

    /// The player began a chapter, a review or a fight alone: the server
    /// takes them out of the group without a word.
    pub fn studies_alone(&mut self) {
        self.left = None;
        if self.lobby.take().is_some() {
            self.asked = None;
            if self.shows_lobby() {
                self.screen = None;
            }
        }
    }

    // ---- What the player asks for ----

    /// A new group against `boss`.
    pub fn open(&mut self, boss: &BossId) -> Option<ClientMsg> {
        if self.asked.is_some() || self.lobby.is_some() {
            return None;
        }
        self.asked = Some(Ask::Open);
        Some(ClientMsg::OpenGroup { boss: boss.clone() })
    }

    /// A place in the group of a sign.
    pub fn join(&mut self, group: GroupId) -> Option<ClientMsg> {
        let sign = self.sign(group)?;
        if self.asked.is_some() || sign.own || sign.state != SignState::Open {
            return None;
        }
        self.asked = Some(Ask::Join(group));
        // Coming back to the group just left: its state counts again.
        if self.left.as_ref().is_some_and(|l| l.group == group) {
            self.left = None;
        }
        Some(ClientMsg::JoinGroup { group })
    }

    pub fn start(&mut self) -> Option<ClientMsg> {
        if self.asked.is_some() || !self.lobby.as_ref()?.can_start() {
            return None;
        }
        self.asked = Some(Ask::Start);
        Some(ClientMsg::StartGroup)
    }

    /// Out of the group. The server does not answer, so the lobby closes
    /// now.
    pub fn leave(&mut self) -> Option<ClientMsg> {
        // Book ch. 6 (`?`): the second click of a double one finds no group
        // and stops here.
        let lobby = self.lobby.take()?;
        self.left = Some(lobby);
        self.asked = None;
        self.screen = None;
        Some(ClientMsg::LeaveGroup)
    }

    /// Opens the question before taking `player` out.
    pub fn ask_remove(&mut self, player: PlayerId) {
        if self.lobby.as_ref().is_some_and(|l| l.can_remove(player)) {
            self.screen = Some(Screen::Removing(player));
        }
    }

    /// Yes to that question. The member goes when the server says so.
    pub fn remove(&mut self) -> Option<ClientMsg> {
        let Some(Screen::Removing(player)) = self.screen else {
            return None;
        };
        self.screen = Some(Screen::Lobby);
        Some(ClientMsg::RemoveFromGroup { player })
    }

    /// The request did not leave: no answer will come.
    pub fn unsent(&mut self) {
        self.asked = None;
    }

    // ---- The windows ----

    /// A sign was touched: its card, or the lobby when it is the player's.
    pub fn show_sign(&mut self, group: GroupId) {
        if let Some(sign) = self.sign(group) {
            self.screen = Some(if sign.own {
                Screen::Lobby
            } else {
                Screen::Card(group)
            });
        }
    }

    pub fn show_list(&mut self) {
        if self.sign_count() > 0 {
            self.screen = Some(Screen::List);
        }
    }

    /// The lobby again, if the player is in a group.
    pub fn show_lobby(&mut self) -> bool {
        if self.lobby.is_some() {
            self.screen = Some(Screen::Lobby);
        }
        self.lobby.is_some()
    }

    /// One step back: from the question to the lobby, from the rest to the
    /// game. Closing the lobby does not leave the group.
    pub fn close(&mut self) {
        if matches!(self.screen, Some(Screen::Removing(_))) {
            self.screen = Some(Screen::Lobby);
            return;
        }
        self.hide();
    }

    /// No window: the player closed it, or another one took its place.
    pub fn hide(&mut self) {
        if self.shows_lobby()
            && let Some(lobby) = &mut self.lobby
        {
            lobby.led = None;
        }
        self.screen = None;
    }

    pub fn screen(&self) -> Option<&Screen> {
        self.screen.as_ref()
    }

    pub fn lobby(&self) -> Option<&Lobby> {
        self.lobby.as_ref()
    }

    /// Whether a request waits for its answer.
    pub fn busy(&self) -> bool {
        self.asked.is_some()
    }

    /// Whether the place asked for in `group` waits for its answer.
    pub fn joining(&self, group: GroupId) -> bool {
        self.asked == Some(Ask::Join(group))
    }

    /// Whether the group being opened waits for its answer.
    pub fn opening(&self) -> bool {
        self.asked == Some(Ask::Open)
    }

    fn shows_lobby(&self) -> bool {
        matches!(self.screen, Some(Screen::Lobby | Screen::Removing(_)))
    }

    fn seen(&self, group: GroupId) -> bool {
        self.sign(group).is_some()
    }

    pub fn sign_count(&self) -> usize {
        self.signs().len()
    }

    /// The sign of `group`, if it is there to be seen.
    pub fn sign(&self, group: GroupId) -> Option<Sign> {
        self.view(self.signs.get(&group)?)
    }

    /// The signs to show, always in the same order. One whose leader is not
    /// in the room has no one to stand over.
    // Book ch. 13 (iterators): `filter_map` keeps what the closure gives and
    // drops each `None`.
    pub fn signs(&self) -> Vec<Sign> {
        self.signs.values().filter_map(|s| self.view(s)).collect()
    }

    fn view(&self, sign: &GroupSign) -> Option<Sign> {
        let (name, look) = self.people.get(&sign.leader)?;
        let state = if !sign.open {
            SignState::Fighting
        } else if usize::from(sign.players) >= MAX_PLAYERS {
            SignState::Full
        } else {
            SignState::Open
        };
        Some(Sign {
            group: sign.group,
            leader: sign.leader,
            name: name.clone(),
            look: *look,
            boss: sign.boss.clone(),
            players: sign.players,
            state,
            own: self.lobby.as_ref().is_some_and(|l| l.group == sign.group),
        })
    }
}

#[cfg(test)]
mod tests;
