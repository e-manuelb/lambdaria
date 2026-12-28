//! What the chat panel shows (M2 Task 15), as plain Rust with no browser
//! APIs, so every rule is unit-tested on the host:
//!
//! - [`ChatLog`]: the lines of the room's chat (at most [`MAX_LINES`]), the
//!   players' names, who is hidden, and the unread counter;
//! - [`Gate`]: what the field shows, from the server's `ChatAccess` and
//!   `ChatRefused`, and whether a message may go out.
//!
//! The server is the judge (ADR 025): these only reflect what it said. A
//! message the gate lets through is still checked again on the server.

use std::collections::{HashMap, HashSet, VecDeque};

use lambdaria_shared::chat::{ChatAccess, ChatRefusal, ChatText, ChatTextError, MessageId};
use lambdaria_shared::protocol::{
    ClientMsg, Lang, MessagePlace, PlayerId, RoomKind, RoomName, ServerMsg,
};

/// The most lines the panel keeps; older ones are dropped.
pub const MAX_LINES: usize = 100;

/// One line of the chat list.
// Book ch. 6 (enums): a chat line and a system line carry different data;
// the panel draws each kind its own way.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LineKind {
    /// Someone said something (you too).
    Said {
        msg: MessageId,
        name: String,
        text: String,
        mine: bool,
        /// When it was said (unix seconds), for a report's quote.
        at: u64,
    },
    /// "Gabi arrived at the plaza", in the muted colour.
    Arrived { name: String },
}

/// A line and who it is about.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Line {
    /// Unique within the page, so the list can keep each line's element
    /// when others come and go.
    pub key: u64,
    /// The player in the room the line is from or about.
    pub from: PlayerId,
    pub kind: LineKind,
}

/// The chat of the room you are in.
#[derive(Debug, Default)]
pub struct ChatLog {
    // Book ch. 8 (`VecDeque`): a queue open at both ends. New lines go in
    // at the back and, past `MAX_LINES`, the oldest leaves at the front,
    // each in constant time (a `Vec` would shift every line on `remove(0)`).
    lines: VecDeque<Line>,
    /// Names of the players seen in this room, kept after they leave so
    /// their past lines still show who wrote them.
    names: HashMap<PlayerId, String>,
    /// The players you do not hear (`ServerMsg::Hidden`).
    hidden: HashSet<PlayerId>,
    you: Option<PlayerId>,
    room: Option<RoomName>,
    open: bool,
    /// The open panel is under a player's card (`ui::card_alone`).
    covered: bool,
    /// The key of the last line read: lines after it, while the panel is
    /// not seen, are new. The counter is worked out from the lines, so a
    /// later `Hidden` takes that player's lines out of it too.
    read_upto: u64,
    next_key: u64,
    answers: Answers,
}

/// What the log heard about your own messages since the last
/// [`ChatLog::take_answers`], for [`Gate::on_answers`].
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Answers {
    /// Your messages that the room heard.
    pub said: usize,
    /// This is another connection: what the last one sent has no answer
    /// any more.
    pub reconnected: bool,
}

impl ChatLog {
    /// An empty log, with the panel open or collapsed.
    pub fn new(open: bool) -> ChatLog {
        ChatLog {
            open,
            ..ChatLog::default()
        }
    }

    /// Follows one message from the server. A `Welcome` starts the chat of
    /// a new room (after a door or a reconnect): there is no backlog, a
    /// player sees what is said after they arrive (ADR 025).
    pub fn apply(&mut self, msg: &ServerMsg) {
        match msg {
            ServerMsg::Welcome { you, room, players } => {
                self.lines.clear();
                self.hidden.clear();
                self.read_upto = self.next_key;
                // A door keeps your id and the messages on their way; a new
                // connection gets a new one. (A server that restarted may
                // give the same again: then an unanswered message stays
                // counted, and refused texts do not come back.)
                if self.you != Some(*you) {
                    self.answers = Answers {
                        said: 0,
                        reconnected: true,
                    };
                }
                self.you = Some(*you);
                self.room = Some(room.clone());
                // Book ch. 13 (iterators): `map` turns each player into a
                // pair and `collect` builds the map from the pairs.
                self.names = players.iter().map(|p| (p.id, p.name.clone())).collect();
            }
            ServerMsg::Joined { player, quiet } => {
                self.names.insert(player.id, player.name.clone());
                // A quiet join is the same player back (a takeover or a
                // quick reconnect, board rows 427 and 428): their name is
                // needed for their next lines, but nobody "arrived".
                if !quiet {
                    let name = player.name.clone();
                    self.push(player.id, LineKind::Arrived { name });
                }
            }
            ServerMsg::Said { id, msg, text, at } => {
                // A line from someone never seen in this room has no name
                // to show; the server never sends one.
                let Some(name) = self.names.get(id).cloned() else {
                    return;
                };
                let mine = self.you == Some(*id);
                self.answers.said += usize::from(mine);
                let kind = LineKind::Said {
                    msg: *msg,
                    name,
                    text: text.clone(),
                    mine,
                    at: *at,
                };
                self.push(*id, kind);
            }
            ServerMsg::Hidden { ids } => {
                self.hidden = ids.iter().copied().collect();
            }
            // A moderator hid the line (ADR 066). A direct message may have the
            // same number, so only the chat's own counts. `unread` counts the
            // lines that are here, so it follows by itself.
            // Book ch. 8 (removing from a collection): `retain` keeps what the
            // closure says yes to, and an unknown number removes nothing.
            ServerMsg::MessageHidden {
                place: MessagePlace::Chat,
                msg,
            } => self.lines.retain(
                |line| !matches!(&line.kind, LineKind::Said { msg: said, .. } if said == msg),
            ),
            // Everything else is the world's business.
            _ => {}
        }
    }

    /// Whether the message `msg` of `place` is one of the lines here. Never a
    /// direct message, which counts apart.
    pub fn holds(&self, place: MessagePlace, msg: MessageId) -> bool {
        place == MessagePlace::Chat
            && self
                .lines
                .iter()
                .any(|line| matches!(&line.kind, LineKind::Said { msg: said, .. } if *said == msg))
    }

    fn push(&mut self, from: PlayerId, kind: LineKind) {
        self.next_key += 1;
        self.lines.push_back(Line {
            key: self.next_key,
            from,
            kind,
        });
        while self.lines.len() > MAX_LINES {
            self.lines.pop_front();
        }
        self.read();
    }

    /// Whether the player sees the lines: the panel is open, with no card
    /// over it.
    pub fn is_seen(&self) -> bool {
        self.open && !self.covered
    }

    /// Every line so far is read, when the player sees them.
    fn read(&mut self) {
        if self.is_seen() {
            self.read_upto = self.next_key;
        }
    }

    /// The answers to your messages since the last call.
    pub fn take_answers(&mut self) -> Answers {
        // `mem::take` moves the value out and leaves an empty one behind.
        std::mem::take(&mut self.answers)
    }

    /// The lines to show, oldest first. Lines of a player you do not hear
    /// (muted, blocked or blocking you) are left out, the past ones too
    /// (M2 Task 11); they come back if the player is heard again. Their
    /// "arrived" line stays, as in the reference.
    pub fn lines(&self) -> impl Iterator<Item = &Line> {
        // Book ch. 13 (closures): `filter` takes a closure that borrows
        // `self.hidden` to test each line.
        self.lines.iter().filter(|line| match line.kind {
            LineKind::Said { .. } => !self.hidden.contains(&line.from),
            LineKind::Arrived { .. } => true,
        })
    }

    /// Opens or collapses the panel; opening reads every new line.
    pub fn set_open(&mut self, open: bool) {
        self.open = open;
        self.read();
    }

    /// A card hides the panel, or no longer does: then an open one is read.
    pub fn set_covered(&mut self, covered: bool) {
        self.covered = covered;
        self.read();
    }

    pub fn is_open(&self) -> bool {
        self.open
    }

    /// Lines from other players that came while the panel was not seen.
    /// Your own lines, "arrived" lines and lines of players you do not
    /// hear are not counted.
    pub fn unread(&self) -> u32 {
        if self.is_seen() {
            return 0;
        }
        let new = self
            .lines()
            .filter(|line| line.key > self.read_upto)
            .filter(|line| matches!(line.kind, LineKind::Said { mine: false, .. }))
            .count();
        u32::try_from(new).unwrap_or(u32::MAX)
    }

    /// The kind of room, the plaza until the first `Welcome`.
    pub fn room(&self) -> RoomKind {
        self.room.as_ref().map_or(RoomKind::Plaza, |room| room.key)
    }

    /// The language spoken in the room, if known yet.
    pub fn room_lang(&self) -> Option<Lang> {
        self.room.as_ref().map(|room| room.lang)
    }
}

/// The text on the collapsed button's counter: up to 9, then "9+".
pub fn badge(unread: u32) -> Option<String> {
    match unread {
        0 => None,
        1..=9 => Some(unread.to_string()),
        _ => Some("9+".to_string()),
    }
}

/// What the bottom of the panel shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Field {
    /// The field and Send.
    Write,
    /// The field, with a note: the last message was refused as empty or
    /// too long.
    Invalid,
    /// The field, with a note: the server could not store the last message.
    NotSent,
    /// The field, with a note and Send disabled for these seconds.
    SlowDown { seconds: u64 },
    /// No field: guests read only, with a Sign in button.
    Guest,
    /// No field: a new account waits (spec 9: 24 h and one finished
    /// chapter), for what is still missing.
    Wait(Missing),
    /// No field: a moderator muted the account until this instant (unix
    /// seconds). `sanction::muted_text` puts it in words (M9 Task 10).
    Muted { until: u64 },
}

/// What a new account still needs before it may write (M3 Task 13).
/// `chat_wait::wait_text` puts it in words.
// Book ch. 6 (enums with data): the instant the wait ends (unix seconds)
// travels with the variants that have one; "a chapter" has none.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Missing {
    /// Only the wait.
    Time { opens_at: u64 },
    /// Only a finished chapter.
    Lesson,
    /// Both the wait and a chapter.
    Both { opens_at: u64 },
}

impl Missing {
    /// Whether finishing a chapter is part of it: only then does the lock
    /// row offer "Study".
    pub fn needs_lesson(self) -> bool {
        matches!(self, Missing::Lesson | Missing::Both { .. })
    }
}

impl Field {
    /// The Fluent key of the note or lock text, if the field alone says it.
    /// Not so for a wait or a mute: their texts need the clock too
    /// (`chat_wait::wait_key`, `sanction::muted_text`). Every text comes from a key: a server's or an
    /// error's own text never reaches the screen.
    pub fn key(self) -> Option<&'static str> {
        match self {
            Field::Write | Field::Muted { .. } | Field::Wait(_) => None,
            Field::Invalid => Some("chat-invalid"),
            Field::NotSent => Some("chat-not-sent"),
            Field::SlowDown { .. } => Some("chat-slow-down"),
            Field::Guest => Some("chat-guest-locked"),
        }
    }

    /// Whether the field is shown (else the lock row is).
    pub fn has_input(self) -> bool {
        matches!(
            self,
            Field::Write | Field::Invalid | Field::NotSent | Field::SlowDown { .. }
        )
    }

    /// Whether Send is enabled.
    pub fn can_send(self) -> bool {
        matches!(self, Field::Write | Field::Invalid | Field::NotSent)
    }
}

/// The Fluent key shown for each reason the server can refuse a message:
/// what [`Gate::field`] shows after [`Gate::on_refused`]. The tests use it
/// to check every reason has a text in both languages.
#[cfg(test)]
pub fn refusal_key(reason: ChatRefusal) -> Option<&'static str> {
    // Book ch. 6 (match): no `_` arm, so a new reason does not compile
    // until it is answered here.
    match reason {
        ChatRefusal::Guest => Some("chat-guest-locked"),
        ChatRefusal::NewAccount { .. } => Some("chat-new-account-today"),
        ChatRefusal::NeedsLesson => Some("chat-new-account-lesson"),
        ChatRefusal::SlowDown { .. } => Some("chat-slow-down"),
        ChatRefusal::Invalid => Some("chat-invalid"),
        ChatRefusal::Muted { .. } => Some("sanction-muted"),
        ChatRefusal::NotSent => Some("chat-not-sent"),
    }
}

/// Whether this connection may write, as the server last said.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Gate {
    access: ChatAccess,
    /// Unix seconds until which the server asked to slow down.
    slow_until: u64,
    invalid: bool,
    /// The server could not store the last message.
    not_sent: bool,
    /// How many notes were asked for so far (`Gate::notes`).
    notes: u64,
    /// The last text sent: if the server refuses it, it goes back into the
    /// field instead of being lost (`Gate::on_refused` says when).
    sent: Option<String>,
    /// How many messages went out and have no answer yet.
    unanswered: usize,
    /// A refused text waiting to go back into the field, also through a
    /// mute or a new account's wait: there is no field until it ends.
    restore: Option<Restore>,
    /// A message was refused: your own typing dots must go now, as when
    /// the field is cleared (board row 247), since no `Said` will come to
    /// replace them.
    stop_typing: bool,
}

/// A refused text on its way back into the field.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Restore {
    pub text: String,
    /// Whether the field takes the keys again, to try at once. Not after
    /// `NotSent`: it may come seconds later, when the player walks again, and
    /// the keys would type into the chat.
    pub focus: bool,
}

impl Default for Gate {
    /// Open until the server says otherwise (right after the `Welcome`);
    /// the server refuses anyway what it must.
    fn default() -> Gate {
        Gate {
            access: ChatAccess::Open,
            slow_until: 0,
            invalid: false,
            not_sent: false,
            notes: 0,
            sent: None,
            unanswered: 0,
            restore: None,
            stop_typing: false,
        }
    }
}

impl Gate {
    /// Whether the server says you play as a guest.
    pub fn is_guest(&self) -> bool {
        self.access == ChatAccess::Guest
    }

    pub fn on_access(&mut self, access: ChatAccess) {
        self.access = access;
        // A guest never gets the field: nothing to give back.
        if self.is_guest() {
            self.restore = None;
        }
    }

    /// Your messages that the room heard, or a new connection.
    pub fn on_answers(&mut self, answers: Answers) {
        if answers.reconnected {
            self.unanswered = 0;
        }
        self.unanswered = self.unanswered.saturating_sub(answers.said);
    }

    /// The server refused one of your messages at `now` (unix seconds).
    ///
    /// It does not say which. A refusal comes straight from the connection
    /// and a `Said` through the room, so the refusal of a second message can
    /// overtake the `Said` of the first. It can also overtake the refusal of
    /// the first, which may wait for the database. So when this one answers
    /// the only message left, the last text was refused, now or before. Only
    /// then does it go back: with more on their way it could be one that the
    /// others heard, and be sent twice.
    /// A mute or a wait gives it back once the server opens the chat, with
    /// no focus: that may be hours later, while the player walks.
    pub fn on_refused(&mut self, reason: ChatRefusal, now: u64) {
        self.stop_typing = true;
        // Book ch. 6 (`Option`): `take_if` empties the option only when the
        // closure says so.
        let only = self.unanswered == 1;
        let refused = self.sent.take_if(|_| only);
        self.unanswered = self.unanswered.saturating_sub(1);
        let restore = |focus| refused.map(|text| Restore { text, focus });
        match reason {
            ChatRefusal::Guest => self.on_access(ChatAccess::Guest),
            ChatRefusal::NewAccount { opens_at } => {
                // The wait is refused first (`ChatAccess::refusal`): a
                // missing chapter the server told before still holds.
                let needs_lesson = matches!(
                    self.access,
                    ChatAccess::NewAccount {
                        needs_lesson: true,
                        ..
                    } | ChatAccess::NeedsLesson
                );
                self.access = ChatAccess::NewAccount {
                    opens_at,
                    needs_lesson,
                };
                self.restore = restore(false);
            }
            ChatRefusal::NeedsLesson => {
                self.access = ChatAccess::NeedsLesson;
                self.restore = restore(false);
            }
            ChatRefusal::Muted { until } => {
                self.access = ChatAccess::Muted { until };
                self.restore = restore(false);
            }
            ChatRefusal::SlowDown { retry_after_secs } => {
                self.slow_until = now.saturating_add(u64::from(retry_after_secs));
                self.notes += 1;
                self.restore = restore(true);
            }
            ChatRefusal::Invalid => {
                self.invalid = true;
                self.notes += 1;
                self.restore = restore(true);
            }
            ChatRefusal::NotSent => {
                self.not_sent = true;
                self.notes += 1;
                self.restore = restore(false);
            }
        }
    }

    /// Grows with each "invalid", "not sent" or "slow down", also when the note is
    /// already there: the panel then puts the note up again, or a screen
    /// reader would say nothing the second time.
    pub fn notes(&self) -> u64 {
        self.notes
    }

    /// Whether a refusal came since the last call: your own typing dots
    /// stop at once (board row 247). Answers `true` once per refusal.
    pub fn take_stop_typing(&mut self) -> bool {
        // `std::mem::replace` reads the flag and resets it in one step.
        std::mem::replace(&mut self.stop_typing, false)
    }

    /// The text of a refused message, once, to put back into the field that
    /// now holds `draft`. What the player typed meanwhile is never
    /// overwritten: the refused text is dropped then, and the note alone says
    /// that it was not sent. While the chat is locked it stays here.
    pub fn take_restore(&mut self, draft: &str) -> Option<Restore> {
        if self.access != ChatAccess::Open {
            return None;
        }
        // Book ch. 6 (`Option`): `take` moves the value out and leaves
        // `None` behind.
        self.restore.take().filter(|_| draft.is_empty())
    }

    /// What the field shows at `now` (unix seconds). Counts down by
    /// itself: the caller only has to ask again each second.
    pub fn field(&self, now: u64) -> Field {
        match self.access {
            ChatAccess::Guest => Field::Guest,
            // Locked until the server says otherwise, not until `until` by
            // this clock: it sends the next access when the mute ends, and
            // only it knows whether a new account's wait still applies.
            ChatAccess::Muted { until } => Field::Muted { until },
            // The same for a new account's wait (board row 814): a clock
            // that runs ahead would open a field whose message is refused.
            ChatAccess::NewAccount {
                opens_at,
                needs_lesson: false,
            } => Field::Wait(Missing::Time { opens_at }),
            ChatAccess::NewAccount {
                opens_at,
                needs_lesson: true,
            } if opens_at > now => Field::Wait(Missing::Both { opens_at }),
            // The wait is over by the clock, but no chapter yet.
            ChatAccess::NeedsLesson | ChatAccess::NewAccount { .. } => Field::Wait(Missing::Lesson),
            ChatAccess::Open => {
                if self.slow_until > now {
                    Field::SlowDown {
                        seconds: self.slow_until - now,
                    }
                } else if self.invalid {
                    Field::Invalid
                } else if self.not_sent {
                    Field::NotSent
                } else {
                    Field::Write
                }
            }
        }
    }

    /// The player changed the text: the old "invalid" or "not sent" note
    /// goes.
    pub fn edited(&mut self) {
        self.invalid = false;
        self.not_sent = false;
    }

    /// The message to send for the field's text `raw` at `now`, or `None`
    /// when nothing goes out: the field is locked or counting down, the
    /// text is empty, or it is over 200 characters once cleaned
    /// (`ChatText::parse`, the server's own rule), which shows the note.
    pub fn send(&mut self, raw: &str, now: u64) -> Option<ClientMsg> {
        if !self.field(now).can_send() {
            return None;
        }
        match ChatText::parse(raw) {
            Ok(text) => {
                self.edited();
                let text = text.into_string();
                self.sent = Some(text.clone());
                self.unanswered += 1;
                Some(ClientMsg::Say { text })
            }
            Err(ChatTextError::TooLong) => {
                self.invalid = true;
                self.notes += 1;
                None
            }
            Err(ChatTextError::Empty) => None,
        }
    }
}

/// Whether pressing Enter leaves the chat field, back to walking, when
/// `draft` is what the field still holds: on a wide screen, once the text
/// went out or there was none. A text that did not go out keeps the focus,
/// to try again; a phone keeps it always, so its keyboard stays up.
pub fn leaves_field(wide: bool, draft: &str) -> bool {
    wide && draft.trim().is_empty()
}

/// The phone's chat sheet height in CSS pixels for a window `w`×`h`, or 0
/// on a wide screen (the desktop panel sits beside the scene). As drawn:
/// 44% of the height (at most 340 px), 38% under 700 px; with the on-screen
/// keyboard up, 220 px, or 204 px on a screen under 740 px (Task 1).
pub fn sheet_height(w: f64, h: f64, keyboard: bool) -> f64 {
    if w >= WIDE_PX {
        0.0
    } else if keyboard {
        if h >= 740.0 { 220.0 } else { 204.0 }
    } else if h < 700.0 {
        (h * 0.38).round()
    } else {
        (h * 0.44).min(340.0).round()
    }
}

/// From this width on, the layout is the desktop one (as in the HUD).
pub const WIDE_PX: f64 = 700.0;

/// How close to the end the list may be scrolled and still count as at
/// the bottom, in CSS pixels (scroll positions can be fractional).
const BOTTOM_SLACK_PX: f64 = 4.0;

/// Whether the chat list follows its newest line. It does while the player
/// is at the bottom; once they scroll up to read, nothing moves the list
/// (a new line, a note appearing or going, the sheet resizing) until they
/// scroll back down.
///
/// The browser tells of a scroll one frame late. Meanwhile another line may
/// come, or the window may shrink, so the end is no longer where the scroll
/// left the list. That distance alone does not mean that the player left:
/// only a list that went *up* does (board row 938).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Follow {
    at_bottom: bool,
    /// Where the list was when it was last at its newest line.
    top: f64,
}

impl Default for Follow {
    fn default() -> Follow {
        Follow {
            at_bottom: true,
            top: 0.0,
        }
    }
}

impl Follow {
    /// After the player (or the list itself) scrolled: `top` is how far
    /// down it is, `height` how tall its content is and `client` how tall
    /// its window is.
    pub fn on_scroll(&mut self, top: f64, height: f64, client: f64) {
        if height - top - client <= BOTTOM_SLACK_PX {
            self.placed(top);
        } else if top < self.top {
            self.at_bottom = false;
        }
    }

    /// The list is at its newest line, `top` down.
    pub fn placed(&mut self, top: f64) {
        // Book ch. 4 (references): through `&mut self` the caller's own
        // value changes, not a copy of it.
        *self = Follow {
            at_bottom: true,
            top,
        };
    }

    /// Whether to put the list back at its newest line after it changed.
    pub fn sticks(self) -> bool {
        self.at_bottom
    }
}

#[cfg(test)]
mod tests {
    use lambdaria_shared::protocol::{Look, PlayerView, TilePos};

    use super::*;
    use crate::chat_wait::{Day, wait_key};

    fn player(id: u32, name: &str) -> PlayerView {
        PlayerView {
            id: PlayerId(id),
            name: name.to_string(),
            look: Look {
                hair: 0,
                hair_color: 0,
                skin: 0,
                shirt: 0,
                cap: false,
                glasses: false,
                beard: false,
            },
            pos: TilePos { x: 1, y: 1 },
            seat: None,
            studying: None,
        }
    }

    fn welcome(kind: RoomKind) -> ServerMsg {
        ServerMsg::Welcome {
            you: PlayerId(1),
            room: RoomName {
                key: kind,
                n: 1,
                lang: Lang::Pt,
                place: None,
            },
            players: vec![player(1, "Lia"), player(2, "Bia"), player(3, "Caio")],
        }
    }

    fn said(id: u32, msg: i64, text: &str) -> ServerMsg {
        ServerMsg::Said {
            id: PlayerId(id),
            msg: MessageId(msg),
            text: text.to_string(),
            at: 0,
        }
    }

    fn texts(log: &ChatLog) -> Vec<String> {
        log.lines()
            .map(|line| match &line.kind {
                LineKind::Said { name, text, .. } => format!("{name}: {text}"),
                LineKind::Arrived { name } => format!("+{name}"),
            })
            .collect()
    }

    fn back(text: &str, focus: bool) -> Option<Restore> {
        let text = text.to_string();
        Some(Restore { text, focus })
    }

    /// Board row 247: a refused message stops your own typing dots at
    /// once, through the same path as clearing the field, instead of
    /// leaving them up until they expire.
    #[test]
    fn refused_message_stops_own_typing() {
        let mut gate = Gate::default();
        assert!(gate.send("oi", 0).is_some());
        assert!(!gate.take_stop_typing(), "nothing refused yet");
        for reason in [
            ChatRefusal::SlowDown {
                retry_after_secs: 3,
            },
            ChatRefusal::Invalid,
            ChatRefusal::NotSent,
            ChatRefusal::Guest,
            ChatRefusal::NewAccount { opens_at: 99 },
        ] {
            gate.on_refused(reason, 0);
            assert!(gate.take_stop_typing(), "{reason:?}");
            assert!(!gate.take_stop_typing(), "once per refusal");
        }
    }

    #[test]
    fn log_keeps_last_100() {
        let mut log = ChatLog::new(true);
        log.apply(&welcome(RoomKind::Plaza));
        for i in 0..150 {
            log.apply(&said(2, i, &format!("m{i}")));
        }
        let lines = texts(&log);
        assert_eq!(lines.len(), MAX_LINES);
        assert_eq!(lines.first().map(String::as_str), Some("Bia: m50"));
        assert_eq!(lines.last().map(String::as_str), Some("Bia: m149"));
    }

    #[test]
    fn unread_counts_only_while_collapsed() {
        let mut log = ChatLog::new(true);
        log.apply(&welcome(RoomKind::Plaza));
        log.apply(&said(2, 1, "oi"));
        assert_eq!(log.unread(), 0, "open: read as it comes");
        log.set_open(false);
        log.apply(&said(2, 2, "tudo bem?"));
        log.apply(&said(3, 3, "bora"));
        // Your own lines and "arrived" lines are not new messages.
        log.apply(&said(1, 4, "eu"));
        log.apply(&ServerMsg::Joined {
            player: player(4, "Gabi"),
            quiet: false,
        });
        assert_eq!(log.unread(), 2);
        assert_eq!(badge(log.unread()).as_deref(), Some("2"));
        log.set_open(true);
        assert_eq!(log.unread(), 0);
        assert_eq!(badge(0), None);
        assert_eq!(badge(12).as_deref(), Some("9+"));
    }

    fn hide(place: MessagePlace, msg: i64) -> ServerMsg {
        ServerMsg::MessageHidden {
            place,
            msg: MessageId(msg),
        }
    }

    /// M9 Task 26B: a line hidden before it was read is not waited for.
    #[test]
    fn it_is_not_counted_as_unread() {
        let mut log = ChatLog::new(true);
        log.apply(&welcome(RoomKind::Plaza));
        log.apply(&said(2, 1, "oi"));
        log.set_open(false);
        log.apply(&said(2, 2, "tudo bem?"));
        log.apply(&said(3, 3, "bora"));
        assert_eq!(log.unread(), 2);
        log.apply(&hide(MessagePlace::Chat, 2));
        assert_eq!(log.unread(), 1);
        // One already read was not counted, so its going changes nothing.
        log.apply(&hide(MessagePlace::Chat, 1));
        assert_eq!(log.unread(), 1);
        // The last one that waited: the badge goes too.
        log.apply(&hide(MessagePlace::Chat, 3));
        assert_eq!(log.unread(), 0);
        assert_eq!(badge(log.unread()), None);
        // What comes later is counted as ever.
        log.apply(&said(3, 4, "alguém?"));
        assert_eq!(log.unread(), 1);
    }

    /// M9 Task 26B: the server may name a line that never came here, or say
    /// it twice, or mean a direct message with the same number.
    #[test]
    fn an_unknown_line_changes_nothing() {
        let mut log = ChatLog::new(false);
        log.apply(&hide(MessagePlace::Chat, 1));
        log.apply(&welcome(RoomKind::Plaza));
        log.apply(&said(2, 1, "oi"));
        log.apply(&said(3, 2, "bora"));
        log.apply(&hide(MessagePlace::Chat, 9));
        log.apply(&hide(MessagePlace::Direct, 1));
        assert_eq!(texts(&log), ["Bia: oi", "Caio: bora"]);
        // So the keyboard, on another line, stays where it is.
        assert!(log.holds(MessagePlace::Chat, MessageId(1)));
        assert!(!log.holds(MessagePlace::Chat, MessageId(9)));
        assert!(!log.holds(MessagePlace::Direct, MessageId(1)));
        assert_eq!(log.unread(), 2);
        log.apply(&hide(MessagePlace::Chat, 1));
        log.apply(&hide(MessagePlace::Chat, 1));
        assert_eq!(texts(&log), ["Caio: bora"]);
        assert_eq!(log.unread(), 1);
    }

    /// A card over the open panel, on a low window: what comes meanwhile was
    /// not read, until the panel is seen again.
    #[test]
    fn lines_under_a_card_are_unread() {
        let mut log = ChatLog::new(true);
        log.apply(&welcome(RoomKind::Plaza));
        log.apply(&said(2, 1, "oi"));
        log.set_covered(true);
        assert!(log.is_open() && !log.is_seen());
        assert_eq!(log.unread(), 0, "read before the card came");
        log.apply(&said(2, 2, "tudo bem?"));
        assert_eq!(log.unread(), 1);
        // Opened while the card is still there: not seen yet.
        log.set_open(true);
        assert_eq!(log.unread(), 1);
        log.set_covered(false);
        assert_eq!(log.unread(), 0);
        // Collapsed, the card changes nothing.
        log.set_open(false);
        log.apply(&said(2, 3, "bora"));
        log.set_covered(true);
        log.set_covered(false);
        assert_eq!(log.unread(), 1);
    }

    #[test]
    fn hidden_player_lines_removed() {
        let mut log = ChatLog::new(false);
        log.apply(&welcome(RoomKind::Plaza));
        log.apply(&said(2, 1, "antes"));
        log.apply(&said(3, 2, "oi"));
        log.apply(&ServerMsg::Hidden {
            ids: vec![PlayerId(2)],
        });
        // Bia's past line is gone from the list...
        assert_eq!(texts(&log), ["Caio: oi"]);
        // ...and her new ones neither show nor count as unread.
        let unread = log.unread();
        log.apply(&said(2, 3, "depois"));
        assert_eq!(texts(&log), ["Caio: oi"]);
        assert_eq!(log.unread(), unread);
        // Heard again: her lines come back.
        log.apply(&ServerMsg::Hidden { ids: vec![] });
        assert_eq!(texts(&log), ["Bia: antes", "Caio: oi", "Bia: depois"]);
    }

    /// Designer's review of PR #89: a mute that arrives while the chat is
    /// collapsed takes that player's lines out of the unread counter too.
    #[test]
    fn hidden_after_lines_recounts_unread() {
        let mut log = ChatLog::new(false);
        log.apply(&welcome(RoomKind::Plaza));
        log.apply(&ServerMsg::Joined {
            player: player(4, "Gabi"),
            quiet: false,
        });
        log.apply(&said(2, 1, "oi"));
        log.apply(&said(3, 2, "bora"));
        log.apply(&said(4, 3, "eu também"));
        log.apply(&said(3, 4, "alguém?"));
        assert_eq!(log.unread(), 4);
        log.apply(&ServerMsg::Hidden {
            ids: vec![PlayerId(3)],
        });
        assert_eq!(log.unread(), 2, "Caio's two lines no longer count");
        // Heard again: their lines are new again.
        log.apply(&ServerMsg::Hidden { ids: vec![] });
        assert_eq!(log.unread(), 4);
    }

    /// A player only back (a quiet join) adds no "arrived" line, but what
    /// they say next still shows with their name.
    #[test]
    fn a_quiet_join_is_not_an_arrival() {
        let mut log = ChatLog::new(true);
        log.apply(&welcome(RoomKind::Plaza));
        log.apply(&ServerMsg::Joined {
            player: player(4, "Gabi"),
            quiet: true,
        });
        log.apply(&said(4, 1, "voltei"));
        assert_eq!(texts(&log), ["Gabi: voltei"]);
    }

    #[test]
    fn lines_know_names_mine_and_arrivals() {
        let mut log = ChatLog::new(true);
        log.apply(&welcome(RoomKind::StudyRoom));
        assert_eq!(log.room(), RoomKind::StudyRoom);
        assert_eq!(log.room_lang(), Some(Lang::Pt));
        log.apply(&ServerMsg::Joined {
            player: player(4, "Gabi"),
            quiet: false,
        });
        log.apply(&said(4, 1, "cheguei"));
        log.apply(&ServerMsg::Left { id: PlayerId(4) });
        log.apply(&said(1, 2, "oi Gabi"));
        // Someone never seen in the room: no name, no line.
        log.apply(&said(99, 3, "?"));
        assert_eq!(texts(&log), ["+Gabi", "Gabi: cheguei", "Lia: oi Gabi"]);
        let mine: Vec<bool> = log
            .lines()
            .filter_map(|line| match line.kind {
                LineKind::Said { mine, .. } => Some(mine),
                LineKind::Arrived { .. } => None,
            })
            .collect();
        assert_eq!(mine, [false, true]);
        // A new room starts an empty chat.
        log.apply(&welcome(RoomKind::Plaza));
        assert!(texts(&log).is_empty());
        assert_eq!(log.room(), RoomKind::Plaza);
    }

    #[test]
    fn access_maps_to_field_state() {
        let now = 1_000_000;
        let mut gate = Gate::default();
        assert_eq!(gate.field(now), Field::Write);
        gate.on_access(ChatAccess::Guest);
        assert_eq!(gate.field(now), Field::Guest);
        assert!(!gate.field(now).has_input());
        gate.on_access(ChatAccess::NewAccount {
            opens_at: now + 23 * 3600 - 10,
            needs_lesson: false,
        });
        let opens_at = now + 23 * 3600 - 10;
        let wait = Field::Wait(Missing::Time { opens_at });
        assert_eq!(gate.field(now), wait);
        assert_eq!(gate.field(opens_at - 1), wait, "until the last second");
        // Past it by this clock, but only the server opens the field: its
        // next access comes when the wait ends (board row 814).
        assert_eq!(gate.field(opens_at + 3600), wait);
        assert_eq!(gate.send("oi", opens_at + 3600), None);
        // With a chapter missing too, the chapter is what is left.
        gate.on_access(ChatAccess::NewAccount {
            opens_at,
            needs_lesson: true,
        });
        assert_eq!(gate.field(now), Field::Wait(Missing::Both { opens_at }));
        assert_eq!(gate.field(opens_at), Field::Wait(Missing::Lesson));
        gate.on_access(ChatAccess::Open);
        assert_eq!(gate.field(now), Field::Write);
        // A refusal tells the same as an access change.
        gate.on_refused(ChatRefusal::Guest, now);
        assert_eq!(gate.field(now), Field::Guest);
        gate.on_refused(ChatRefusal::NewAccount { opens_at: now + 60 }, now);
        assert_eq!(
            gate.field(now),
            Field::Wait(Missing::Time { opens_at: now + 60 })
        );
        gate.on_access(ChatAccess::Open);
        gate.on_refused(ChatRefusal::Invalid, now);
        assert_eq!(gate.field(now), Field::Invalid);
        gate.edited();
        assert_eq!(gate.field(now), Field::Write);
    }

    /// Muted: no field, no text of another state, and nothing goes out,
    /// until the server says the mute is over.
    #[test]
    fn muted_locks_the_field_until_the_server_opens_it() {
        let now = 1_000_000;
        let mut by_access = Gate::default();
        by_access.on_access(ChatAccess::Muted { until: now + 60 });
        let mut by_refusal = Gate::default();
        by_refusal.on_refused(ChatRefusal::Muted { until: now + 60 }, now);
        for mut gate in [by_access, by_refusal] {
            for at in [now, now + 59, now + 61] {
                assert_eq!(gate.field(at), Field::Muted { until: now + 60 });
                assert!(!gate.field(at).has_input());
                assert_eq!(gate.send("oi", at), None);
            }
            gate.on_access(ChatAccess::Open);
            assert_eq!(gate.field(now), Field::Write);
        }
    }

    #[test]
    fn slow_down_countdown_enables_send() {
        let now = 500;
        let mut gate = Gate::default();
        gate.on_refused(
            ChatRefusal::SlowDown {
                retry_after_secs: 5,
            },
            now,
        );
        assert_eq!(gate.field(now), Field::SlowDown { seconds: 5 });
        assert!(gate.field(now).has_input(), "the field stays");
        assert!(!gate.field(now).can_send());
        assert_eq!(gate.send("oi", now + 1), None);
        assert_eq!(gate.field(now + 4), Field::SlowDown { seconds: 1 });
        assert_eq!(gate.take_restore(""), None, "nothing was sent");
        // A message the server refuses for going too fast goes back into
        // the field, once.
        let mut gate = Gate::default();
        assert!(gate.send("e mais uma coisa", now).is_some());
        gate.on_refused(
            ChatRefusal::SlowDown {
                retry_after_secs: 5,
            },
            now,
        );
        assert_eq!(gate.take_restore(""), back("e mais uma coisa", true));
        assert_eq!(gate.take_restore(""), None);
        assert_eq!(gate.field(now + 5), Field::Write);
        assert_eq!(
            gate.send("oi", now + 5),
            Some(ClientMsg::Say {
                text: "oi".to_string()
            })
        );
    }

    #[test]
    fn text_over_200_not_sent() {
        let mut gate = Gate::default();
        let max = "é".repeat(lambdaria_shared::chat::MAX_CHAT_CHARS);
        assert_eq!(gate.send(&format!("{max}a"), 0), None);
        assert_eq!(gate.field(0), Field::Invalid, "the note says why");
        // Empty or blank: nothing goes out, and no note.
        gate.edited();
        assert_eq!(gate.send("   ", 0), None);
        assert_eq!(gate.field(0), Field::Write);
        // Cleaned as the server cleans it.
        assert_eq!(
            gate.send(&format!("  {max} "), 0),
            Some(ClientMsg::Say { text: max.clone() })
        );
        // Locked: nothing goes out.
        gate.on_access(ChatAccess::Guest);
        assert_eq!(gate.send("oi", 0), None);
    }

    #[test]
    fn every_refusal_maps_to_a_key() {
        let reasons = [
            ChatRefusal::Guest,
            ChatRefusal::NewAccount { opens_at: 9 },
            ChatRefusal::SlowDown {
                retry_after_secs: 3,
            },
            ChatRefusal::Invalid,
            ChatRefusal::NeedsLesson,
            ChatRefusal::Muted { until: 9 },
            ChatRefusal::NotSent,
        ];
        for reason in reasons {
            let mut gate = Gate::default();
            gate.on_refused(reason, 0);
            // What the field shows after a refusal is that refusal's text.
            // A wait takes its key from the day too: here, today.
            let field = gate.field(0);
            let key = match field {
                Field::Wait(missing) => Some(wait_key(missing, Day::Today)),
                Field::Muted { .. } => Some("sanction-muted"),
                _ => field.key(),
            };
            assert_eq!(key, refusal_key(reason), "{reason:?}");
        }
    }

    /// A message the server could not store: the text comes back, Send stays
    /// enabled, and the note goes with an edit or when it is sent again.
    #[test]
    fn a_message_not_sent_can_be_sent_again() {
        let mut gate = Gate::default();
        for n in 1..=2 {
            let say = Some(ClientMsg::Say {
                text: "oi".to_string(),
            });
            assert_eq!(gate.send(" oi ", 0), say);
            assert_eq!(gate.field(0), Field::Write, "the old note is gone");
            gate.on_refused(ChatRefusal::NotSent, 0);
            assert_eq!((gate.field(0), gate.notes()), (Field::NotSent, n));
            assert!(gate.field(0).has_input() && gate.field(0).can_send());
            // Without the focus: the player may be walking by now.
            assert_eq!(gate.take_restore(""), back("oi", false));
        }
        gate.edited();
        assert_eq!(gate.field(0), Field::Write);
    }

    /// Board rows 771 and 814: a mute or a wait that lands on a message
    /// keeps its text, which comes back when the server opens the chat.
    #[test]
    fn a_text_refused_by_a_mute_or_a_wait_comes_back_when_the_chat_opens() {
        for reason in [
            ChatRefusal::Muted { until: 9 },
            ChatRefusal::NewAccount { opens_at: 9 },
            ChatRefusal::NeedsLesson,
        ] {
            let refused = |sent: &[&str]| {
                let mut gate = Gate::default();
                for text in sent {
                    assert!(gate.send(text, 0).is_some());
                }
                gate.on_refused(reason, 0);
                gate
            };
            let mut gate = refused(&["oi"]);
            // Not by the clock, nor by another lock.
            assert_eq!(gate.take_restore(""), None, "{reason:?}");
            gate.on_access(ChatAccess::Muted { until: 99 });
            assert_eq!(gate.take_restore(""), None, "{reason:?}");
            gate.on_access(ChatAccess::Open);
            assert_eq!(gate.take_restore(""), back("oi", false), "{reason:?}");
            assert_eq!(gate.take_restore(""), None, "once");
            // Never over a new draft.
            let mut gate = refused(&["oi"]);
            gate.on_access(ChatAccess::Open);
            assert_eq!(gate.take_restore("tudo b"), None);
            // It may be about either of two messages.
            let mut gate = refused(&["a", "b"]);
            gate.on_access(ChatAccess::Open);
            assert_eq!(gate.take_restore(""), None);
            // The page plays as a guest now.
            let mut gate = refused(&["oi"]);
            gate.on_access(ChatAccess::Guest);
            gate.on_access(ChatAccess::Open);
            assert_eq!(gate.take_restore(""), None);
        }
    }

    /// What the player typed meanwhile stays, and the refused text does not
    /// come back later either.
    #[test]
    fn a_new_draft_is_never_overwritten() {
        let mut gate = Gate::default();
        assert!(gate.send("oi", 0).is_some());
        gate.on_refused(ChatRefusal::NotSent, 0);
        assert_eq!(gate.take_restore("tudo b"), None);
        assert_eq!(gate.field(0), Field::NotSent, "the note still says it");
        assert_eq!(gate.take_restore(""), None);
    }

    /// Two messages on their way: the first refusal may be about either (the
    /// `Said` of the first one can come after it), so no text comes back.
    #[test]
    fn a_refusal_that_may_be_about_two_messages_restores_nothing() {
        let mut log = ChatLog::new(true);
        let mut gate = Gate::default();
        log.apply(&welcome(RoomKind::Plaza));
        gate.on_answers(log.take_answers());

        // "a" stored, "b" refused, and the refusal first.
        assert!(gate.send("a", 0).is_some());
        assert!(gate.send("b", 0).is_some());
        gate.on_refused(ChatRefusal::NotSent, 0);
        assert_eq!(gate.field(0), Field::NotSent, "the note comes");
        assert_eq!(gate.take_restore(""), None);
        log.apply(&said(1, 7, "a"));
        gate.on_answers(log.take_answers());

        // Both answered: the next one is alone again. The server masks words,
        // so its `Said` need not have the text that was sent.
        assert!(gate.send("c", 0).is_some());
        assert!(gate.send("d", 0).is_some());
        log.apply(&said(2, 8, "c"));
        gate.on_answers(log.take_answers());
        log.apply(&said(1, 9, "*"));
        gate.on_answers(log.take_answers());
        gate.on_refused(ChatRefusal::NotSent, 0);
        assert_eq!(gate.take_restore(""), back("d", false));

        // Both refused: the second refusal is about the last text.
        assert!(gate.send("e", 0).is_some());
        assert!(gate.send("f", 0).is_some());
        gate.on_refused(ChatRefusal::NotSent, 0);
        assert_eq!(gate.take_restore(""), None);
        gate.on_refused(ChatRefusal::NotSent, 0);
        assert_eq!(gate.take_restore(""), back("f", false));

        // "j" is refused at once and overtakes "i", which waits for the
        // database and then fails: the last text comes back, never "i".
        assert!(gate.send("i", 0).is_some());
        assert!(gate.send("j", 0).is_some());
        gate.on_refused(ChatRefusal::Invalid, 0);
        assert_eq!(gate.take_restore(""), None);
        gate.on_refused(ChatRefusal::NotSent, 0);
        assert_eq!(gate.take_restore(""), back("j", false));

        // Heard, then a refusal that is not about it.
        assert!(gate.send("g", 0).is_some());
        log.apply(&said(1, 10, "g"));
        gate.on_answers(log.take_answers());
        gate.on_refused(ChatRefusal::NotSent, 0);
        assert_eq!(gate.take_restore(""), None);
    }

    /// Every refusal answers a message, also those that restore nothing, and
    /// a text that never went out is not waited for.
    #[test]
    fn every_refusal_answers_one_message() {
        for reason in [
            ChatRefusal::Guest,
            ChatRefusal::NeedsLesson,
            ChatRefusal::NewAccount { opens_at: 9 },
            ChatRefusal::Muted { until: 9 },
        ] {
            let mut gate = Gate::default();
            assert!(gate.send("a", 0).is_some());
            gate.on_refused(reason, 0);
            gate.on_access(ChatAccess::Open);
            let _ = gate.take_restore("");
            let long = "a".repeat(lambdaria_shared::chat::MAX_CHAT_CHARS + 1);
            assert_eq!(gate.send(&long, 0), None);
            assert_eq!(gate.send(" ", 0), None);
            assert!(gate.send("b", 0).is_some());
            gate.on_refused(ChatRefusal::NotSent, 0);
            assert_eq!(gate.take_restore(""), back("b", false), "{reason:?}");
        }
    }

    /// A door keeps the messages on their way; a new connection has none.
    #[test]
    fn only_a_new_connection_forgets_unanswered_messages() {
        let mut log = ChatLog::new(true);
        let mut gate = Gate::default();
        log.apply(&welcome(RoomKind::Plaza));
        gate.on_answers(log.take_answers());

        assert!(gate.send("a", 0).is_some());
        log.apply(&welcome(RoomKind::StudyRoom));
        gate.on_answers(log.take_answers());
        assert!(gate.send("b", 0).is_some());
        gate.on_refused(ChatRefusal::NotSent, 0);
        assert_eq!(gate.take_restore(""), None, "it may be about \"a\"");

        // "b" is still on its way when the connection drops.
        let mut again = welcome(RoomKind::Plaza);
        if let ServerMsg::Welcome { you, .. } = &mut again {
            *you = PlayerId(3);
        }
        log.apply(&again);
        gate.on_answers(log.take_answers());
        assert!(gate.send("c", 0).is_some());
        gate.on_refused(ChatRefusal::NotSent, 0);
        assert_eq!(gate.take_restore(""), back("c", false));
    }

    /// The same note twice in a row is two notes, so the panel can put it up
    /// again for a screen reader.
    #[test]
    fn each_note_is_counted_even_when_the_same() {
        let mut gate = Gate::default();
        assert_eq!(gate.notes(), 0);
        let long = "a".repeat(lambdaria_shared::chat::MAX_CHAT_CHARS + 1);
        for n in 1..=2 {
            assert_eq!(gate.send(&long, 0), None);
            assert_eq!((gate.field(0), gate.notes()), (Field::Invalid, n));
        }
        gate.on_refused(ChatRefusal::Invalid, 0);
        assert_eq!(gate.notes(), 3);
        for n in 4..=5 {
            gate.on_refused(
                ChatRefusal::SlowDown {
                    retry_after_secs: 5,
                },
                0,
            );
            assert_eq!(gate.notes(), n);
        }
        // The countdown and a message that goes out bring no note.
        assert_eq!(gate.field(1), Field::SlowDown { seconds: 4 });
        assert!(gate.send("oi", 9).is_some());
        gate.on_refused(ChatRefusal::Guest, 9);
        assert_eq!(gate.notes(), 5);
    }

    #[test]
    fn enter_leaves_the_field_on_desktop_only() {
        assert!(leaves_field(true, ""), "sent, or nothing to send");
        assert!(leaves_field(true, "  "), "blank is nothing to send");
        assert!(!leaves_field(true, "oi"), "not sent: try again");
        assert!(!leaves_field(false, ""), "a phone keeps its keyboard");
    }

    #[test]
    fn sheet_heights_follow_the_reference() {
        assert_eq!(sheet_height(1000.0, 800.0, false), 0.0);
        assert_eq!(sheet_height(360.0, 800.0, false), 340.0);
        assert_eq!(sheet_height(390.0, 744.0, false), 327.0);
        assert_eq!(sheet_height(375.0, 667.0, false), 253.0);
        assert_eq!(sheet_height(360.0, 800.0, true), 220.0);
        assert_eq!(sheet_height(375.0, 667.0, true), 204.0);
    }

    #[test]
    fn keeps_scroll_when_scrolled_up_and_note_removed() {
        let mut follow = Follow::default();
        // At first, and at the bottom, the list follows its newest line.
        assert!(follow.sticks());
        follow.on_scroll(400.0, 600.0, 200.0);
        assert!(follow.sticks());
        // Scrolled up to read: a note going away (the list grows, no
        // scroll happens) leaves it where it is.
        follow.on_scroll(120.0, 600.0, 200.0);
        assert!(!follow.sticks());
        // Back down, within a few pixels: it follows again.
        follow.on_scroll(397.5, 600.0, 200.0);
        assert!(follow.sticks());
        // A list too short to scroll is always at the bottom.
        follow.on_scroll(0.0, 150.0, 200.0);
        assert!(follow.sticks());
    }

    /// Board row 938: the first line put the list at 400; the browser tells
    /// of it only when a second line is there too.
    #[test]
    fn a_second_line_before_the_scroll_is_told_keeps_following() {
        let mut follow = Follow::default();
        follow.on_scroll(400.0, 600.0, 200.0);
        follow.placed(420.0);
        follow.on_scroll(420.0, 660.0, 200.0);
        assert!(follow.sticks(), "nobody scrolled up");
        // The player did scroll up, in that same frame: the list lets go.
        follow.on_scroll(405.0, 660.0, 200.0);
        assert!(!follow.sticks());
        // More lines, and a scroll down that stops short of the end, do
        // not take the player back.
        follow.on_scroll(430.0, 700.0, 200.0);
        assert!(!follow.sticks());
        follow.on_scroll(500.0, 700.0, 200.0);
        assert!(follow.sticks());
    }

    /// Board row 938: a note puts the list lower, and before the browser
    /// tells of it the window of a phone on its side shrinks.
    #[test]
    fn a_window_that_shrinks_before_the_scroll_is_told_keeps_following() {
        let mut follow = Follow::default();
        follow.placed(440.0);
        follow.on_scroll(440.0, 600.0, 100.0);
        assert!(follow.sticks());
        // A window that grows moves the list up by itself, to its end.
        follow.on_scroll(380.0, 600.0, 220.0);
        assert!(follow.sticks());
        // Scrolled up pixel by pixel, the first ones still at the end.
        for top in [378.0, 376.0] {
            follow.on_scroll(top, 600.0, 220.0);
            assert!(follow.sticks());
        }
        follow.on_scroll(375.0, 600.0, 220.0);
        assert!(!follow.sticks());
    }
}
