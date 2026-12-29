//! The versioned JSON protocol spoken over the WebSocket.
//!
//! Every frame is an [`Envelope`]: `{"v":<version>,"msg":{"type":"...",...}}`.
//! The server is the judge, so it decodes every client frame with [`decode`]
//! and never trusts a message it cannot parse.

use std::collections::BTreeMap;
use std::fmt;

use crate::direct::{DirectMessage, DirectRefusal, DirectUnread};
use crate::friends::{FriendLists, FriendRefusal, InviteId, InviteKind, InviteRefusal};
use serde::de::{DeserializeOwned, IgnoredAny};
use serde::{Deserialize, Serialize};

use crate::duel;

pub use crate::battle::BattleState;
pub use crate::chat::{ChatAccess, ChatRefusal, MessageId};
pub use crate::circle::{CircleMember, CircleRefusal, StudyStep};
pub use crate::content::{BossId, IslandRef, MasterId, QuestionId, SlotId, TechniqueId};
pub use crate::lang::Lang;
pub use crate::map::{Facing, Seat, TilePos};
pub use crate::moderation::{QuestionCategory, QuestionPlace, ReportCategory};
pub use crate::progress::{Missing, ProgressView};
pub use crate::study::{
    BossLines, BossPick, BossRefusal, BossView, GroupRefusal, Pick, QuestionView, Receipt,
    ReceiptKind, SlotView, StudyRefusal, TicketView,
};
pub use crate::world::{Barred, Place};

/// Version of the wire format. Bump it on any incompatible change.
///
/// Version 2 (M1) adds presence and movement in the plaza. M1.5 adds doors,
/// seats and gestures without a bump: every change is an addition a
/// version-2 client of M1 safely ignores (ADR 020). M2 adds the plaza's
/// language to [`RoomName`] the same way (ADR 021), and room chat
/// ([`ClientMsg::Say`], [`ServerMsg::Said`], [`ServerMsg::ChatAccess`] and
/// [`ServerMsg::ChatRefused`], ADR 025), and mute and block
/// ([`ClientMsg::Mute`], [`ClientMsg::Block`] and their undo, and
/// [`ServerMsg::Hidden`], ADR 027), and reports ([`ClientMsg::Report`]
/// and [`ServerMsg::Reported`], ADR 027), and the typing indicator
/// ([`ClientMsg::ChatTyping`] and [`ServerMsg::Typing`]). M3 adds the
/// progress snapshot ([`ServerMsg::Progress`], ADR 031) and the study
/// messages ([`ClientMsg::StartChapter`] and the rest, ADR 030), and the
/// guests' receipts ([`ClientMsg::GuestProgress`], and an optional
/// `receipt` in [`ServerMsg::ChapterDone`] that is left out of the JSON
/// for an account, ADR 031), and spaced review ([`ClientMsg::StartReview`],
/// [`ServerMsg::ReviewStarted`] and [`ServerMsg::ReviewDone`], ADR 031),
/// and the solo boss battle ([`ClientMsg::StartBoss`] and the rest,
/// [`ServerMsg::BossStarted`] and the rest, ADR 033). M4 adds
/// [`ServerMsg::IslandOpened`] and an optional `boss` in
/// [`ServerMsg::BossOver`] (ADR 031), and the boss's lines, the turn's
/// counters, a ticket's header and a choice's code in the boss messages
/// (ADR 033), all optional fields, and the places of the world (ADR 040):
/// [`RoomKind::Island`] and [`RoomKind::Arena`], an optional `place` in
/// [`RoomName`] left out of the JSON for the plaza and the study room,
/// [`ClientMsg::Sail`], [`ServerMsg::SailRefused`] and
/// [`ServerMsg::DoorRefused`]. M9 adds [`ChatAccess::Muted`],
/// [`ChatRefusal::Muted`] and [`ChatRefusal::NotSent`], and reports of a
/// question ([`ClientMsg::ReportQuestion`], [`ServerMsg::QuestionReported`]
/// and [`ServerMsg::QuestionReportRefused`], ADR 050). M5 adds
/// [`ServerMsg::LookChanged`] (ADR 060).
/// All are new messages an older client cannot decode and drops, and an
/// older server answers with [`ErrorCode::BadMessage`] and keeps the
/// connection.
/// M9 also adds an optional `category` to [`ClientMsg::Report`], a message
/// that already existed: an older server ignores the field and stores the
/// report.
/// M6 adds the duel: [`ClientMsg::JoinDuelQueue`] and the other duel
/// messages, and [`ServerMsg::DuelQueue`] and the rest, all of them new
/// messages with `duel` in their type, so again with no bump. So is
/// [`RoomKind::DuelArena`]: no door of an older client's plaza leads there.
/// M7 adds the lesson circle: [`ClientMsg::JoinCircle`] and the other circle
/// messages, [`ServerMsg::Circle`] and the rest, and an optional `studying`
/// in [`PlayerView`], left out of the JSON when empty.
/// M8 adds the group fight in the same way: [`ClientMsg::OpenGroup`],
/// [`ServerMsg::GroupSigns`] and the rest, each with `group` in its type
/// (ADR 061 and 062).
/// M9 also adds [`ServerMsg::MessageHidden`] (ADR 066).
pub const PROTOCOL_VERSION: u16 = 2;

/// The close code after which a client must not reconnect by itself.
/// Codes 4000-4999 are left to applications by RFC 6455. The server sends
/// it on a protocol mismatch, when another connection of the same account
/// took this one's place ([`CLOSE_REASON_REPLACED`], ADR 039) and when the
/// account is banned ([`CLOSE_REASON_BANNED`], M9). The reason tells them
/// apart.
pub const CLOSE_NO_RECONNECT: u16 = 4001;

/// The close reason, with [`CLOSE_NO_RECONNECT`], of a connection whose
/// account opened a newer one, in another tab or on another device: one
/// account plays on one connection at a time (ADR 039). A client that
/// knows it says so and offers to play here again; an older client knows
/// only the code, so it stops and asks for a reload instead of
/// reconnecting and knocking the newer tab out in turn.
pub const CLOSE_REASON_REPLACED: &str = "replaced";

/// The close reason, with [`CLOSE_NO_RECONNECT`], of a connection whose
/// account is banned (M9). A client that knows it shows the ban and offers
/// to play as a guest; an older client stops and asks for a reload, as for
/// a version mismatch.
pub const CLOSE_REASON_BANNED: &str = "banned";

/// The longest walk, in steps, the server accepts for one
/// [`ClientMsg::MoveTo`] and sends in one [`ServerMsg::Walk`].
///
/// `decode` does not check it: the server enforces it when it plans a path
/// (`walk::walk_path(.., MAX_PATH)`, M1 Task 4, ADR 038).
pub const MAX_PATH: usize = 64;

/// Walking speed: every walk moves at a constant 4 tiles per second along
/// a straight line, the same speed on a diagonal (spec 6.4, ADR 032). The
/// client animates at this speed, and the server uses it to know which tile
/// a walker has reached (`path::steps_walked`, ADR 011).
pub const TILES_PER_SEC: f64 = 4.0;

/// How long a straight step (up, down, left or right) takes, in ms: one
/// tile at [`TILES_PER_SEC`].
pub const STRAIGHT_STEP_MS: u64 = 250;

/// How long a diagonal step takes, in ms: it covers √2 tiles, so √2 ×
/// [`STRAIGHT_STEP_MS`] = 353.55 ms, rounded up to a whole ms so a diagonal
/// is never faster than a straight line (spec 6.4, ADR 032). Client and
/// server use this one value (`path::step_ms`).
pub const DIAGONAL_STEP_MS: u64 = 354;

/// How early, in ms, a key step may reach the server before the walk it
/// follows ends, and still be accepted (ADR 011). The server uses it to
/// judge a step; the client, to know how late it may send one.
///
/// Each step crosses the network with its own delay, so a step can arrive
/// sooner after the one before than 250 ms by as much as that delay varies
/// (jitter). The slack covers [`STEP_CATCH_UP_MS`] of lateness the client
/// makes up, plus 80 ms of jitter, and is still under half a step.
pub const STEP_EARLY_SLACK_MS: u64 = 100;

/// How late, in ms, a held key's step may be sent and still keep the beat
/// (the next one 250 ms after the beat, not after the send): more than an
/// animation frame at 60 Hz. A step sent later restarts the beat from when
/// it was sent; catching up more would eat into the 80 ms of jitter
/// [`STEP_EARLY_SLACK_MS`] allows for, and the server could refuse an
/// honest step.
pub const STEP_CATCH_UP_MS: u64 = 20;

/// The longest player name, counted in `char`s (Unicode scalar values, what
/// `str::chars` yields), not in bytes or in visible characters.
///
/// `decode` does not check it: the server enforces it when it makes a name.
pub const MAX_NAME_CHARS: usize = 24;

/// Largest frame the server accepts, in bytes (64 KiB).
pub const MAX_FRAME_BYTES: usize = 64 * 1024;

/// Wraps every message with the protocol version it was written for.
///
/// Book ch. 10 (generics): `T` is the message type, so the same struct wraps
/// both [`ClientMsg`] and [`ServerMsg`].
// Book ch. 5 (structs): a struct with named fields; `pub` on each field makes
// it readable outside this module.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Envelope<T> {
    pub v: u16,
    pub msg: T,
}

impl<T> Envelope<T> {
    /// Wraps `msg` with the current [`PROTOCOL_VERSION`].
    pub fn new(msg: T) -> Self {
        Self {
            v: PROTOCOL_VERSION,
            msg,
        }
    }
}

/// A player's id, unique in the server while they are connected.
///
/// Book ch. 5 (structs, the newtype pattern): wrapping the number in its own
/// type means a `PlayerId` can't be mixed up with a `seq` or any other `u32`
/// by accident. On the wire it is still a plain number.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct PlayerId(pub u32);

/// How a character looks: the isometric characters of spec section 11.
/// The numbers are indexes into palettes the client owns; the server picks
/// them below the counts here.
///
/// The client must not trust them to be in range: a bad index has to fall
/// back to a default, never panic.
// Book ch. 10 (derive): `derive` writes the trait impls for us. `Copy` and
// `Eq` are fine here because the struct only holds numbers and booleans.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Look {
    /// 0 short, 1 long, 2 bun, 3 bald. Below [`Look::HAIR_STYLES`].
    pub hair: u8,
    /// Hair colour (beard too). Below [`Look::HAIR_COLORS`].
    pub hair_color: u8,
    /// Skin tone, lightest first. Below [`Look::SKIN_TONES`].
    pub skin: u8,
    /// Shirt colour. Below [`Look::SHIRT_COLORS`].
    pub shirt: u8,
    pub cap: bool,
    pub glasses: bool,
    pub beard: bool,
}

impl Look {
    /// How many hair styles there are.
    pub const HAIR_STYLES: u8 = 4;
    /// How many hair colours there are.
    pub const HAIR_COLORS: u8 = 6;
    /// How many skin tones there are.
    pub const SKIN_TONES: u8 = 8;
    /// How many shirt colours there are.
    pub const SHIRT_COLORS: u8 = 8;

    /// Whether every index is below its count. A look from outside is
    /// checked here before it is stored or shown to others.
    // Book ch. 5 (methods): `self` by value is fine, as `Look` is `Copy`.
    pub fn in_range(self) -> bool {
        self.hair < Look::HAIR_STYLES
            && self.hair_color < Look::HAIR_COLORS
            && self.skin < Look::SKIN_TONES
            && self.shirt < Look::SHIRT_COLORS
    }
}

/// What everyone in the room knows about one player.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlayerView {
    pub id: PlayerId,
    /// At most [`MAX_NAME_CHARS`] characters.
    pub name: String,
    pub look: Look,
    /// The tile the player stands on, or is walking to. A seated player
    /// still has the tile they sat down from here, and stands up there.
    pub pos: TilePos,
    /// The seat the player sits on, `None` while standing.
    ///
    /// Left out of the JSON while standing, so a standing player looks
    /// exactly as in M1, and an M1 client, which ignores fields it does
    /// not know, still reads a seated one (ADR 020).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub seat: Option<Seat>,
    /// The master whose lesson the player is studying, `None` for someone
    /// who is not, or who studies unseen (M7). Left out of the JSON then,
    /// like `seat`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub studying: Option<MasterId>,
}

/// A kind of room. On the wire it is the Fluent key of its name, such as
/// `"room-plaza"`, so a key the client does not know fails to decode instead
/// of reaching the screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum RoomKind {
    #[serde(rename = "room-plaza")]
    Plaza,
    /// The study room behind the Rust Academy's door (ADR 020).
    #[serde(rename = "room-study")]
    StudyRoom,
    /// An island of a plaza instance, reached by boat (ADR 040). Added in
    /// M4: an older client cannot decode a `Welcome` naming it and skips
    /// the frame, but only a `Sail`, which it cannot send, leads there.
    #[serde(rename = "room-island")]
    Island,
    /// An island's boss arena, behind its door (ADR 040). Added in M4,
    /// like `Island`.
    #[serde(rename = "room-arena")]
    Arena,
    /// The Duel Arena of a plaza instance (M6), an interior like the study
    /// room. An older client cannot decode a `Welcome` naming it, so nothing
    /// may move one there: its own plaza map has no link on the arena's
    /// door, and so it never asks to go through it.
    #[serde(rename = "room-duel-arena")]
    DuelArena,
}

impl RoomKind {
    /// Every kind the client names with a Fluent key, so tests can check
    /// each one has a translation. The island and the arena are not here
    /// yet: the client names them after their island, from the content,
    /// and their keys come with the client in M4 Task 9.
    pub const ALL: [RoomKind; 3] = [RoomKind::Plaza, RoomKind::StudyRoom, RoomKind::DuelArena];

    /// The Fluent key of the room's name, as written on the wire.
    pub fn key(self) -> &'static str {
        match self {
            RoomKind::Plaza => "room-plaza",
            RoomKind::StudyRoom => "room-study",
            RoomKind::Island => "room-island",
            RoomKind::Arena => "room-arena",
            RoomKind::DuelArena => "room-duel-arena",
        }
    }

    /// The kind of room a map id (`map::PLAZA`, `map::STUDY_ROOM`,
    /// `map::DUEL_ARENA`) is played in, or `None` for a map no room is made for.
    pub fn of_map(id: &str) -> Option<RoomKind> {
        match id {
            crate::map::PLAZA => Some(RoomKind::Plaza),
            crate::map::STUDY_ROOM => Some(RoomKind::StudyRoom),
            crate::map::DUEL_ARENA => Some(RoomKind::DuelArena),
            _ => None,
        }
    }
}

/// A gesture a player makes for the whole room to see.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Gesture {
    Wave,
    Dance,
}

/// A room's name as a kind and a number, such as the plaza and 2 for
/// "Plaza 2". The client builds the text in the player's language; the
/// server never sends display text.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RoomName {
    /// Also the Fluent key of the name, in the client's `locales/`.
    pub key: RoomKind,
    /// Which instance of the room, from 1. Each language numbers its own
    /// plazas, so there is a "Plaza 2" in Portuguese and one in English.
    pub n: u32,
    /// The language spoken in the room: the plaza's, or for an interior,
    /// its plaza's (ADR 021). `#[serde(default)]` reads a name sent without
    /// it as `Lang::Pt`, the only language before M2.
    #[serde(default)]
    pub lang: Lang,
    /// For an island or an arena, which island (M4, ADR 040). `None` for
    /// the plaza and the study room, and left out of the JSON then, so
    /// their names are as before and an older sender's read as `None`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub place: Option<IslandRef>,
}

/// Messages the client sends to the server.
// Book ch. 6 (enums): each message kind is a variant; match forces handling
// all of them.
// `tag = "type"` puts the variant name in a `"type"` field next to its data.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ClientMsg {
    /// Keep-alive; the server answers with [`ServerMsg::Pong`] and the same
    /// nonce.
    Ping { nonce: u32 },
    /// Walk to a tile (a click or a tap). The server plans the path from the
    /// player's position as it knows it.
    MoveTo { to: TilePos },
    /// Move one tile (a key press). `seq` counts the client's steps, so a
    /// [`ServerMsg::Corrected`] can say which step it answers.
    Step { to: TilePos, seq: u32 },
    /// Go through the door on the tile the player stands on. The server
    /// checks the tile it has the player on, never one the client names,
    /// so the message carries nothing: `{"type":"use_door"}`.
    UseDoor,
    /// Sit on the seat on tile `at`, next to the player or under them. Any
    /// move afterwards stands the player up.
    Sit { at: TilePos },
    /// Make a gesture. Limited per connection, like moves.
    Gesture { gesture: Gesture },
    /// Say something in the room chat. The server cleans and checks `text`
    /// (`ChatText::parse`), whatever the client did.
    Say { text: String },
    /// The player is typing in the chat field. Sent at most once every
    /// 3 s while there is text in it; carries nothing, and the server
    /// relays it to the room as [`ServerMsg::Typing`] without storing it.
    ChatTyping,
    /// Stop hearing this player's chat and gestures. A signed-in player's
    /// mute of another account is stored; any other mute lasts for this
    /// connection only. Players are named by their id in the room; the
    /// server finds the account behind it.
    Mute { id: PlayerId },
    /// Undo a [`ClientMsg::Mute`].
    Unmute { id: PlayerId },
    /// Accounts only: neither player hears the other's chat or gestures.
    /// Stored. Ignored from a guest, or for a guest.
    Block { id: PlayerId },
    /// Undo a [`ClientMsg::Block`].
    Unblock { id: PlayerId },
    /// Accounts only: report the player `id` in the sender's room, and
    /// maybe one of their messages, `msg`. `details` are optional, up to
    /// 300 characters, cleaned as chat is
    /// ([`crate::report::ReportDetails`]). With `also_mute`, the sender
    /// also mutes them, as [`ClientMsg::Mute`] does. The server answers
    /// [`ServerMsg::Reported`] or [`ServerMsg::ChatRefused`].
    Report {
        id: PlayerId,
        msg: Option<MessageId>,
        /// What the report is about. `None` from a tab opened before
        /// reports had a category (M9): its report still counts.
        // Book ch. 6 (Option): "no category" is a value of the type, so the
        // compiler makes the server handle it. A category this enum does
        // not have is not `None`: the message does not decode at all.
        // serde reads a missing `Option` as `None` even without the
        // attribute below; it is there to say the field may be missing.
        #[serde(default)]
        category: Option<ReportCategory>,
        details: Option<String>,
        also_mute: bool,
    },
    /// Start chapter `chapter` (from 1) of `master`, ending any chapter
    /// going on (ADR 030). Answered by [`ServerMsg::ChapterStarted`] or
    /// [`ServerMsg::StudyRefused`].
    StartChapter { master: MasterId, chapter: u8 },
    /// Show the trap or incident `slot` of the chapter going on.
    OpenSlot { slot: SlotId },
    /// Answer the open trap or incident `slot`.
    AnswerSlot { slot: SlotId, pick: Pick },
    /// Ask the next question of the chapter: the first one, or the one
    /// after a question answered right.
    NextQuestion,
    /// Answer the question asked now. A [`Pick::Option`] is the index as
    /// shown in that asking.
    AnswerQuestion { question: QuestionId, pick: Pick },
    /// Finish the chapter: every slot and question must have been answered
    /// right in this session.
    FinishChapter,
    /// Stop the chapter going on, keeping nothing.
    LeaveStudy,
    /// A guest's receipts, sent after `Welcome` (ADR 031): the server
    /// keeps the valid ones as this connection's progress and answers
    /// with [`ServerMsg::Progress`]. Forged, old or out-of-bounds receipts
    /// are ignored, not refused; at most
    /// [`crate::study::MAX_RECEIPTS`] are read.
    GuestProgress { receipts: Vec<Receipt> },
    /// Start the spaced review of `master`, ending any chapter or review
    /// going on (ADR 031). Accounts only, and only when the master is
    /// due. Answered by [`ServerMsg::ReviewStarted`] or
    /// [`ServerMsg::StudyRefused`]; its questions then go through
    /// [`ClientMsg::NextQuestion`] and [`ClientMsg::AnswerQuestion`], as in
    /// a chapter.
    StartReview { master: MasterId },
    /// Fight `boss` alone, ending any chapter, review or fight going on
    /// (ADR 033). Answered by [`ServerMsg::BossStarted`] and the first
    /// [`ServerMsg::BossTurn`], or by [`ServerMsg::BossRefused`].
    StartBoss { boss: BossId },
    /// Answer the boss's current item: a [`BossPick::Technique`] against an
    /// attack, a [`BossPick::Answer`] to a phase 2 question (an option is
    /// the index as shown in that asking).
    BossAnswer { pick: BossPick },
    /// Drink a coffee: +50 health, up to 100, without using the turn.
    DrinkCoffee,
    /// Stop the fight, keeping nothing.
    LeaveBoss,
    /// Sail to `to` (ADR 040): from the plaza's sailing point to an island,
    /// or back from an island's. The server checks the tile it has the
    /// player on and `world::may_enter`, never the client's word, and
    /// answers by moving the player (a new `Welcome`) or with
    /// [`ServerMsg::SailRefused`].
    Sail { to: Place },
    /// Accounts only: say that something is wrong with a question (ADR
    /// 050). The question must be one of the last
    /// [`MAX_JUDGED_QUESTIONS`] whose answer the server judged on this
    /// connection; the server knows by itself which version, language and
    /// variant it showed. `text` is optional, cleaned as in
    /// [`ClientMsg::Report`]. Answered by [`ServerMsg::QuestionReported`]
    /// or [`ServerMsg::QuestionReportRefused`].
    ReportQuestion {
        place: QuestionPlace,
        /// The master's id, or the boss's for [`QuestionPlace::Boss`].
        source: String,
        question: QuestionId,
        category: QuestionCategory,
        #[serde(default)]
        text: Option<String>,
    },
    /// Wait in the Arena queue for an opponent. Accounts only; joining
    /// twice is one place. Answered by [`ServerMsg::DuelQueue`] or
    /// [`ServerMsg::DuelRefused`].
    JoinDuelQueue,
    /// Give up the place in the queue.
    LeaveDuelQueue,
    /// Accept the duel of [`ServerMsg::DuelFound`].
    AcceptDuel { duel: DuelId },
    /// Turn it down.
    DeclineDuel { duel: DuelId },
    /// Ban or pick: `topic` is an index into [`DraftState::topics`], as
    /// step number `step`. Naming the step means a message sent twice
    /// cannot use up the next step too.
    DuelDraft { step: u8, topic: u8 },
    /// Answer the question of `round` (from 0) with a [`Pick::Option`], the
    /// index as shown. The first answer is final. The server's clock
    /// counts, so there is no time here.
    DuelAnswer { round: u8, pick: Pick },
    /// Wave or dance on the duel screen.
    DuelGesture { gesture: Gesture },
    /// Give up the duel. A forfeit at any time, bans and picks included.
    LeaveDuel,

    // Studying together (M7): the lesson circle.
    /// Join the circle of `master`'s lesson; sent again when the chapter
    /// changes. Nobody is shown as studying without it. `chapter` (from 1)
    /// is missing for someone who only came to help.
    JoinCircle {
        master: MasterId,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        chapter: Option<u8>,
    },
    /// Leave the circle.
    LeaveCircle,
    /// A chat line for the circle, checked like [`ClientMsg::Say`].
    SayInCircle { text: String },
    /// Ask the others for help. It carries nothing: the server knows the
    /// step from the chapter going on.
    AskForHelp,
    /// "Got it": end your request for help.
    HelpDone,

    // Friendships (M5, ADR 055). Accounts only; answered by a fresh
    // [`ServerMsg::Friends`] when something changes for the sender, or by
    // [`ServerMsg::FriendRefused`].
    /// Ask the player `id` in the sender's room to be friends.
    AskFriend { id: PlayerId },
    /// Accept the request received under `handle`.
    AcceptFriend { handle: String },
    /// Decline it, silently: its sender is told nothing.
    DeclineFriend { handle: String },
    /// End the friendship under `handle`.
    RemoveFriend { handle: String },
    /// [`ClientMsg::Mute`] for a friend, wherever they are.
    MuteFriend { handle: String },
    /// [`ClientMsg::Block`] for a friend, wherever they are.
    BlockFriend { handle: String },
    // Direct messages (M5, ADR 059), between friends; `handle` is the
    // friend's. Answered by [`ServerMsg::DirectRefused`] when refused.
    /// Send `text`; answered by [`ServerMsg::DirectSent`].
    SendDirect { handle: String, text: String },
    /// The 50 messages before `before` (the latest without one); answered by
    /// [`ServerMsg::DirectPage`].
    DirectHistory {
        handle: String,
        before: Option<MessageId>,
    },
    /// The friend's messages up to `upto` were read.
    DirectRead { handle: String, upto: MessageId },
    /// [`ClientMsg::Report`] of the friend's message `msg`; answered by
    /// [`ServerMsg::Reported`] or [`ServerMsg::ChatRefused`].
    ReportDirect {
        handle: String,
        msg: MessageId,
        #[serde(default)]
        category: Option<ReportCategory>,
        details: Option<String>,
        also_mute: bool,
    },

    // Invites (M5, ADR 055 F8). Accounts only.
    /// Invite the friend under `handle`. Answered by
    /// [`ServerMsg::InviteSent`] or [`ServerMsg::InviteRefused`].
    InviteFriend { handle: String, kind: InviteKind },
    /// Accept the invite received as `invite`. The server moves the player
    /// (a new `Welcome`) or answers [`ServerMsg::InviteRefused`]. A player
    /// already in the friend's room gets the `Welcome` of that room again.
    /// A move to a plaza of the other language also leaves the lesson
    /// circle ([`ServerMsg::CircleLeft`] with the player's own id).
    /// A duel invite starts the duel instead, and nobody moves.
    AcceptInvite { invite: InviteId },
    /// Put the invite away. Nobody is told.
    DismissInvite { invite: InviteId },
    /// Invite the player `id` of the same room to a duel (M6): the way to
    /// invite someone who is not a friend. Answered by
    /// [`ServerMsg::ChallengeSent`] or [`ServerMsg::InviteRefused`].
    InvitePlayer { id: PlayerId },
    // The group fight (M8, ADR 061 and 062). A connection is in one group at
    // most, so only joining names the group. A refused message changes
    // nothing and is answered by [`ServerMsg::GroupRefused`].
    /// Open a group against `boss`, in the arena of its island, and lead it.
    /// Answered by [`ServerMsg::GroupState`].
    OpenGroup { boss: BossId },
    /// Join the group of a [`ServerMsg::GroupSign`]. Answered by
    /// [`ServerMsg::GroupState`].
    JoinGroup { group: GroupId },
    /// The leader only, before the start: take `player` out. That player is
    /// told with [`GroupRefusal::Removed`].
    RemoveFromGroup { player: PlayerId },
    /// The leader only: start the fight, with two players or more. Everyone
    /// gets [`ServerMsg::BossStarted`] and the first
    /// [`ServerMsg::GroupTurn`].
    StartGroup,
    /// Answer turn number `turn`, when it is yours. The turn is named
    /// because the clock may pass it while the answer is on its way; without
    /// the number, the answer would be judged against another item.
    GroupAnswer { turn: u32, pick: BossPick },
    /// Take one wrong option away from the player of turn number `turn`,
    /// who is never oneself. The server draws which one.
    GroupHelp { turn: u32 },
    /// Drink your coffee: +50 health for the group, up to 100, at any time.
    GroupCoffee,
    /// "Continue": you have read the result of turn number `turn`.
    GroupReady { turn: u32 },
    /// Leave the group, before, during or after the fight.
    LeaveGroup,
}

/// How many answered questions a connection can still report.
pub const MAX_JUDGED_QUESTIONS: usize = 50;

/// Messages the server sends to the client.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ServerMsg {
    /// First frame after connecting.
    Hello {
        protocol: u16,
        server_version: String,
    },
    /// Answer to [`ClientMsg::Ping`].
    Pong { nonce: u32 },
    /// The last client frame was rejected.
    Error { code: ErrorCode },
    /// Sent once after joining a room: who you are, where, and everyone in
    /// it, you included.
    Welcome {
        you: PlayerId,
        room: RoomName,
        players: Vec<PlayerView>,
    },
    /// Someone entered your room. `quiet` when the player is only back
    /// (another tab of the account took over, or it reconnected within
    /// seconds): the world shows them, but the chat does not announce an
    /// arrival. Left out of the JSON when `false`, so older clients read
    /// it as before.
    Joined {
        player: PlayerView,
        #[serde(default, skip_serializing_if = "is_false")]
        quiet: bool,
    },
    /// Someone left your room.
    Left { id: PlayerId },
    /// A player walks these tiles in order, not counting where they stand
    /// now. At most [`MAX_PATH`] tiles.
    Walk { id: PlayerId, path: Vec<TilePos> },
    /// Sent only to the mover: your last move was refused, you are at `pos`.
    /// `seq` is the last [`ClientMsg::Step`] the server handled (0 before
    /// the first).
    Corrected { pos: TilePos, seq: u32 },
    /// A player sat down on `seat`, facing the seat's way.
    Sat { id: PlayerId, seat: Seat },
    /// A seated player stood up, back on their `PlayerView::pos`. Sent
    /// before the `Walk` of the move that stood them up.
    Stood { id: PlayerId },
    /// A player made a gesture.
    Gesture { id: PlayerId, gesture: Gesture },
    /// A chat message, to everyone in the room (the sender too). `msg` is
    /// its stored id, `at` when it was stored (unix seconds).
    Said {
        id: PlayerId,
        msg: MessageId,
        text: String,
        at: u64,
    },
    /// Whether you may write in the chat. Sent after each `Welcome`, and
    /// again when it changes (a new account's wait ends, or a moderator's
    /// mute starts or ends).
    ChatAccess { access: ChatAccess },
    /// Your last chat message was refused, and nobody else got it.
    ChatRefused { reason: ChatRefusal },
    /// The players in your room you do not hear (muted, blocked or
    /// blocking you), sorted. Sent after each `Welcome`, and again when it
    /// changes, so the client can dim their name pills.
    Hidden { ids: Vec<PlayerId> },
    /// Your last [`ClientMsg::Report`] was stored.
    Reported,
    /// `player` is typing a chat message (their [`ClientMsg::ChatTyping`]).
    /// Sent to the others in the room who hear them; the client shows
    /// three dots for a few seconds, or until their `Said` arrives.
    Typing { player: PlayerId },
    /// The account's progress in the lessons (ADR 031). Sent after each
    /// `Welcome` (after the chat access), and again after every change.
    Progress { progress: ProgressView },
    /// A chapter started: its traps and incidents (to open with
    /// [`ClientMsg::OpenSlot`]) and how many questions it has.
    ChapterStarted {
        master: MasterId,
        chapter: u8,
        slots: Vec<SlotId>,
        questions: u8,
    },
    /// The trap or incident `slot`, to answer.
    SlotOpened { slot: SlotId, view: SlotView },
    /// The result of [`ClientMsg::AnswerSlot`]: when wrong, `text` is the
    /// hint (an incident may have none); when right, the explanation, plus
    /// `line` for a solved trap.
    SlotResult {
        slot: SlotId,
        right: bool,
        text: Option<String>,
        line: Option<u16>,
    },
    /// Question `n` of `of` (from 1), with its options shuffled for this
    /// asking.
    QuestionAsked {
        id: QuestionId,
        n: u8,
        of: u8,
        view: QuestionView,
    },
    /// The result of [`ClientMsg::AnswerQuestion`], with the explanation.
    /// `filled` is the completed code line of a `complete` question, only
    /// when right. After a wrong answer the same question is asked again.
    /// `chapter` (M4) is, in a spaced review, the master's chapter the
    /// question came from (not an answer); `None` in a chapter, and left
    /// out of the JSON then.
    QuestionResult {
        id: QuestionId,
        right: bool,
        why: String,
        filled: Option<String>,
        // Book ch. 6 (Option): "which chapter" only means something in a
        // review; an older server's frame without it reads as `None`.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        chapter: Option<u8>,
    },
    /// The chapter is done and recorded. `master_done` says whether every
    /// required chapter of the master is now done; `techniques` are those
    /// this chapter put in the backpack (empty unless it finished the
    /// master just now). A guest also gets the chapter's signed
    /// `receipt`, to keep in the browser and send back (ADR 031); for an
    /// account it is left out of the JSON, as in Task 10.
    ChapterDone {
        master: MasterId,
        chapter: u8,
        master_done: bool,
        techniques: Vec<TechniqueId>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        receipt: Option<Receipt>,
    },
    /// The last study message was refused, and changed nothing.
    StudyRefused { reason: StudyRefusal },
    /// A review of `master` started, with `questions` questions (3, or
    /// fewer when the master has fewer), asked one at a time with
    /// [`ServerMsg::QuestionAsked`] as in a chapter.
    ReviewStarted { master: MasterId, questions: u8 },
    /// The review is over (sent after the right answer to its last
    /// question) and recorded: `passed` when no answer was wrong, and the
    /// days until the master's next review. `missed` (M4) lists the
    /// chapters with at least one wrong answer, sorted, each once; empty
    /// (and left out of the JSON) when the review passed. A
    /// [`ServerMsg::Progress`] follows.
    ReviewDone {
        master: MasterId,
        passed: bool,
        next_due_in_days: u32,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        missed: Vec<u8>,
    },
    /// A fight against `boss` started; its first [`ServerMsg::BossTurn`]
    /// follows.
    /// `lines` (M4) are the boss's lines in the player's language; the
    /// server always fills them, and an older server's frame without them
    /// reads as `None`.
    BossStarted {
        boss: BossId,
        state: BattleState,
        // Book ch. 6 (Option): a field added to an existing message must
        // not break old frames; see `BossOver::boss`.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        lines: Option<BossLines>,
    },
    /// The boss's item to answer now. `n`, `of` and `phase` (M4) count it:
    /// item `n` (from 1) of the `of` items of `phase` (1 for the attacks,
    /// 2 for the questions). `n` is how many of the phase are beaten, plus
    /// one: a wrong answer sends the item to the end of its queue and the
    /// count stays. An older server's frame reads as 0, "not counted".
    BossTurn {
        view: BossView,
        #[serde(default)]
        n: u8,
        #[serde(default)]
        of: u8,
        #[serde(default)]
        phase: u8,
    },
    /// The result of [`ClientMsg::BossAnswer`]: `reveal` is the right
    /// technique or answer (as shown in that asking) and `why` the
    /// explanation, both sent only now, after the answer, as the Atlas
    /// does. A wrong item comes back at the end of its queue. The next
    /// [`ServerMsg::BossTurn`] or the [`ServerMsg::BossOver`] follows.
    BossResult {
        right: bool,
        reveal: BossPick,
        why: String,
        state: BattleState,
    },
    /// A coffee was drunk: `healed` health given back. The turn is the same.
    BossCoffee { healed: u8, state: BattleState },
    /// The fight is over. A victory is recorded; a guest also gets the
    /// victory's signed `receipt` (left out of the JSON otherwise), and an
    /// account its new [`ServerMsg::Progress`] right after. `boss` names
    /// the boss fought (M4); the server always fills it.
    BossOver {
        won: bool,
        state: BattleState,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        receipt: Option<Receipt>,
        // Book ch. 6 (Option): a field added to an existing message must
        // not break old frames. `default` reads one without it as `None`,
        // and `skip_serializing_if` leaves a `None` out of the JSON.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        boss: Option<BossId>,
    },
    /// A victory, or a claim of a guest's receipts, opened `island` (M4,
    /// ADR 031): one per island. An account gets it after the new
    /// [`ServerMsg::Progress`], a guest after the [`ServerMsg::BossOver`].
    IslandOpened { island: IslandRef },
    /// The last boss message was refused, and changed nothing. `line`
    /// (M4) is the boss's `locked` line, in the player's language, on a
    /// `Locked` refusal of a boss that exists; left out of the JSON
    /// otherwise.
    BossRefused {
        reason: BossRefusal,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        line: Option<String>,
    },
    /// The last [`ClientMsg::Sail`] was refused, and the player did not
    /// move (ADR 040).
    SailRefused { reason: SailRefusal },
    /// The door the player tried (the arena's) stays shut; `reason` says
    /// what is missing, which the door shows (ADR 040).
    DoorRefused { reason: Barred },
    /// The last [`ClientMsg::ReportQuestion`] was stored.
    QuestionReported,
    /// The last [`ClientMsg::ReportQuestion`] was refused.
    QuestionReportRefused { reason: QuestionReportRefusal },
    /// Whether you have a place in the duel queue now.
    DuelQueue { waiting: bool },
    /// The queue found an opponent: accept within `seconds`.
    DuelFound { duel: DuelId, seconds: u8 },
    /// The duel began. `you` is your side; `rated` says whether it counts
    /// for the rating (only queue duels do).
    DuelStarted {
        duel: DuelId,
        you: DuelSide,
        opponent: DuelPlayer,
        rated: bool,
    },
    /// The step of the bans and picks being played now.
    // Book ch. 6 (enums): a variant can wrap a struct. With an internally
    // tagged enum, serde writes the struct's fields next to `"type"`, and
    // `DuelStage::Draft` reuses the same struct.
    DuelDraftState(DraftState),
    /// A round opened: its question, to answer.
    DuelRound(RoundQuestion),
    /// Your opponent answered the open round. It says nothing else.
    DuelAnswered,
    /// The round closed. `None` is a player who did not answer. The right
    /// option is not sent (ADR 030).
    DuelRoundOver {
        round: u8,
        yours: Option<DuelResult>,
        theirs: Option<DuelResult>,
        score: DuelScore,
    },
    /// Whether your opponent is connected.
    DuelOpponent { here: bool },
    /// `side` waved or danced; sent to both players.
    DuelGesture { side: DuelSide, gesture: Gesture },
    /// The duel is over. `missed` lists the rounds you did not get right,
    /// each with its explanation in your language: the only duel message
    /// with a `why`.
    DuelOver {
        ending: DuelEnding,
        score: DuelScore,
        missed: Vec<DuelMissed>,
    },
    /// The last duel message was refused.
    DuelRefused { reason: DuelRefusal },
    /// The duel as it is now, for a player who connects again (a reload, a
    /// lost network or another device). `score` counts closed rounds only.
    DuelSnapshot {
        duel: DuelId,
        you: DuelSide,
        opponent: DuelPlayer,
        rated: bool,
        score: DuelScore,
        opponent_here: bool,
        stage: DuelStage,
    },

    // Studying together (M7): the lesson circle.
    /// The circle you joined, you included. `n` numbers the group (from 1)
    /// and is never shown.
    Circle {
        master: MasterId,
        n: u32,
        members: Vec<CircleMember>,
    },
    /// Someone joined your circle.
    CircleJoined { member: CircleMember },
    /// Someone left your circle. With your own `id`, the server dropped
    /// you from it (a full channel).
    CircleLeft { id: PlayerId },
    /// A member is in another chapter now, or in none.
    CircleMoved {
        id: PlayerId,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        chapter: Option<u8>,
    },
    /// A chat line of the circle, as [`ServerMsg::Said`].
    CircleSaid {
        id: PlayerId,
        msg: MessageId,
        text: String,
        at: u64,
    },
    /// A member asked for help on `step`; a missing `step` means the request
    /// is over. `told`, sent only to the asker, is how many people were
    /// told.
    CircleHelp {
        id: PlayerId,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        step: Option<StudyStep>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        told: Option<u8>,
    },
    /// Your last circle message was refused.
    CircleRefused { reason: CircleRefusal },
    /// A player in your room is studying `master`, or, with no `master`, no
    /// longer is.
    Studying {
        id: PlayerId,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        master: Option<MasterId>,
    },
    /// How many people study each master of the island you are on. A master
    /// that is not listed has nobody.
    // Book ch. 8 (maps): a `BTreeMap` keeps its keys sorted, so the same
    // counts are always written the same way.
    StudyCounts { counts: BTreeMap<MasterId, u32> },
    /// Someone in your room asks for help with `master`; a missing `chapter`
    /// means the request is over.
    HelpWanted {
        id: PlayerId,
        master: MasterId,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        chapter: Option<u8>,
    },

    // Friendships (M5, ADR 055), to accounts only.
    /// The whole list: after each [`ServerMsg::Welcome`] and after every
    /// change, at most one per second.
    Friends(FriendLists),
    /// The players in this room who are your friends: after each
    /// [`ServerMsg::Welcome`] and when that changes by a friend arriving or a
    /// friendship starting or ending. It replaces the one before.
    FriendsHere { ids: Vec<PlayerId> },
    /// The last friendship message did nothing.
    FriendRefused { reason: FriendRefusal },
    // Direct messages (M5, ADR 059), to accounts only.
    /// The conversations with unread messages, newest first: after a
    /// [`ServerMsg::Welcome`] if there are any, and after every change, at
    /// most one per second. It replaces the one before.
    DirectUnread { conversations: Vec<DirectUnread> },
    /// The sender's message to `handle` is stored.
    DirectSent {
        handle: String,
        message: DirectMessage,
    },
    /// A page of the conversation with `handle`, newest first. `more` says
    /// that older messages are left.
    DirectPage {
        handle: String,
        before: Option<MessageId>,
        messages: Vec<DirectMessage>,
        more: bool,
    },
    /// The last direct message request did nothing.
    DirectRefused {
        handle: String,
        reason: DirectRefusal,
    },
    // Invites (M5, ADR 055 F8), to accounts only.
    /// The friend under `handle` (as in [`ServerMsg::Friends`]) invites
    /// you; the invite lasts `seconds`. It replaces an earlier one from the
    /// same friend.
    Invited {
        invite: InviteId,
        handle: String,
        kind: InviteKind,
        seconds: u16,
    },
    /// Your invite to the friend under `handle` reached them.
    InviteSent { handle: String, kind: InviteKind },
    /// An invite was not sent, or not accepted, and nothing changed.
    /// `invite` names the one you tried to accept.
    InviteRefused {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        invite: Option<InviteId>,
        reason: InviteRefusal,
    },
    /// A player of your room invited you to a duel ([`ClientMsg::InvitePlayer`]);
    /// the invite lasts `seconds`. Answered like [`ServerMsg::Invited`], with
    /// `accept_invite` or `dismiss_invite`.
    Challenged {
        invite: InviteId,
        from: DuelPlayer,
        seconds: u16,
    },
    /// Your duel invite reached the player `id`.
    ChallengeSent { id: PlayerId },
    /// The player `id`, who may be the receiver, changed their look
    /// (`POST /me/look`, ADR 060). The other members of its lesson circle
    /// get it too, so one in the same room may get it twice. An older client
    /// drops it and keeps drawing the old look until it joins a room again.
    LookChanged { id: PlayerId, look: Look },
    // The group fight (M8, ADR 061 and 062). The signs go to the arena; the
    // rest only to the group's members, each in a frame of their own, since
    // `you`, `can_help` and `counted` are about the receiver.
    // [`ServerMsg::BossStarted`] is reused for the boss's lines.
    /// Every sign in the arena the player entered, after its
    /// [`ServerMsg::Welcome`]. It replaces the ones before.
    GroupSigns { signs: Vec<GroupSign> },
    /// A sign is new, or changed: it replaces the one with the same id.
    GroupSign { sign: GroupSign },
    /// The sign of `group` is gone.
    GroupSignGone { group: GroupId },
    /// Your group as it is now: after every change of members, helps,
    /// coffees or who the victory already counts for. `members` are those
    /// still here, in the order they joined, which is the order of the
    /// turns. `state` is there during a fight only: a player who leaves
    /// takes their coffee and some questions away, so it changes too.
    GroupState {
        group: GroupId,
        boss: BossId,
        leader: PlayerId,
        you: PlayerId,
        members: Vec<GroupMember>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        state: Option<BattleState>,
    },
    /// Turn number `turn` (from 1, never repeated in a fight) began:
    /// `target` answers `view`, and everyone sees the same options in the
    /// same places. `n`, `of` and `phase` count the item as in
    /// [`ServerMsg::BossTurn`]. `can_help` says whether the receiver may
    /// help in this turn, never which option would go.
    GroupTurn {
        turn: u32,
        target: PlayerId,
        /// Seconds to answer. `None` when only one player is left: there is
        /// no clock then.
        seconds: Option<u32>,
        view: BossView,
        n: u8,
        of: u8,
        phase: u8,
        can_help: bool,
        /// The master that lent an extra question: a report about it names
        /// [`QuestionPlace::Chapter`] and this source. Missing for an attack
        /// and for the boss's own questions, whose report names
        /// [`QuestionPlace::Boss`] and the boss.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        lender: Option<String>,
    },
    /// `by` helped the player of turn number `turn`. `removed` is a wrong
    /// option, always: it keeps its place, and picking it is
    /// [`GroupRefusal::InvalidPick`]. `can_help` is the receiver's, now.
    GroupHelped {
        turn: u32,
        by: PlayerId,
        removed: BossPick,
        can_help: bool,
    },
    /// `by` answered turn number `turn` with `pick`. As in
    /// [`ServerMsg::BossResult`], `reveal` is the right one and `why` the
    /// explanation, and this is the first message to carry either.
    GroupResult {
        turn: u32,
        by: PlayerId,
        pick: BossPick,
        right: bool,
        reveal: BossPick,
        why: String,
        state: BattleState,
    },
    /// The clock ran out on `by`, in turn number `turn`. The item comes back
    /// later, so its answer is not told.
    GroupPassed { turn: u32, by: PlayerId },
    /// `by` drank their coffee. The turn is the same.
    GroupCoffeeDrunk { by: PlayerId, state: BattleState },
    /// The result of turn number `turn` is being read. `ready` are the
    /// players who already pressed "Continue"; the next turn waits for the
    /// others, for [`crate::group::RESULT_SECS`] at most.
    GroupWaiting { turn: u32, ready: Vec<PlayerId> },
    /// The fight is over; the group stays together. `counted` says whether
    /// the victory counts for the receiver, who needs a right answer of
    /// their own. A guest it counts for also gets the signed `receipt`.
    GroupOver {
        won: bool,
        counted: bool,
        state: BattleState,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        receipt: Option<Receipt>,
    },
    /// The last group message was refused and changed nothing, or you are
    /// out of the group: the leader took you out ([`GroupRefusal::Removed`])
    /// or you missed too many turns ([`GroupRefusal::Away`]). At the end of a
    /// fight, [`GroupRefusal::ServerError`] says that your victory was not
    /// saved. `line` is the boss's `locked` line, as in
    /// [`ServerMsg::BossRefused`].
    GroupRefused {
        reason: GroupRefusal,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        line: Option<String>,
    },
    /// A moderator hid message `msg` of `place` (M9, ADR 066): take its line
    /// away, if it is on the screen. Its author never gets this, and keeps the
    /// line. It may come more than once, and for a line the receiver never
    /// had. A [`ServerMsg::DirectPage`] being read at that very moment may
    /// still bring the line once; the next one does not.
    MessageHidden { place: MessagePlace, msg: MessageId },
}

/// Where a chat message was sent. The two count their messages apart, so a
/// [`MessageId`] alone may name one of each.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MessagePlace {
    /// The chat of a room or of a lesson, which count their messages together.
    Chat,
    /// A conversation between friends.
    Direct,
}

/// Why a [`ClientMsg::ReportQuestion`] was refused. Written as `"guest"`,
/// `"too_long"`, `"not_answered"`, `"already_open"`,
/// `{"slow_down": {"retry_after_secs": 60}}` or `"failed"`. None of them
/// says anything about the question's right answer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum QuestionReportRefusal {
    /// Only an account can report.
    Guest,
    /// The text is over [`crate::report::MAX_REPORT_DETAILS_CHARS`].
    TooLong,
    /// The question is not in the connection's list: it was never answered
    /// here, or [`MAX_JUDGED_QUESTIONS`] others were answered since.
    NotAnswered,
    /// The account's report of this question is still open.
    AlreadyOpen,
    /// Over the reports of questions an account may send in an hour, or over
    /// the messages a connection may send in a second.
    SlowDown { retry_after_secs: u32 },
    /// The database gave an error or did not answer in time. The report is
    /// most likely not stored, but the server cannot promise that: a retry
    /// then answers [`QuestionReportRefusal::AlreadyOpen`].
    Failed,
}

/// Why a [`ClientMsg::Sail`] was refused: a [`Barred`] reason, with the
/// same wire name, or one about the sailing itself. Written as
/// `{"locked": {...}}`, `"sign_in_to_play"`, `"no_map"`,
/// `"unknown_island"`, `"not_at_dock"` or `"slow_down"`.
// Book ch. 6 (enums): the reasons are listed flat rather than wrapped in a
// `Barred(Barred)` variant, so the wire stays one level deep and the
// client matches one enum; `From<Barred>` below keeps them in step.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SailRefusal {
    /// See [`Barred::Locked`].
    Locked(Missing),
    /// See [`Barred::SignInToPlay`].
    SignInToPlay,
    /// See [`Barred::NoMap`].
    NoMap,
    /// See [`Barred::UnknownIsland`].
    UnknownIsland,
    /// The player is not standing on a sailing point, or is still walking.
    NotAtDock,
    /// Over the rate limit for sailing; the message was dropped.
    SlowDown,
}

// Book ch. 10 (traits): `From` lets the server write
// `may_enter(...).map_err(SailRefusal::from)`, and gives `into()` for free.
impl From<Barred> for SailRefusal {
    fn from(barred: Barred) -> SailRefusal {
        match barred {
            Barred::Locked(missing) => SailRefusal::Locked(missing),
            Barred::SignInToPlay => SailRefusal::SignInToPlay,
            Barred::NoMap => SailRefusal::NoMap,
            Barred::UnknownIsland => SailRefusal::UnknownIsland,
        }
    }
}

/// A duel's id, to name it while accepting or declining.
// Book ch. 5 (structs, the newtype pattern): like `PlayerId`, a number
// that cannot be mixed up with another kind of number.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct DuelId(pub u32);

/// One of the two players of a duel, as on the wire.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DuelSide {
    A,
    B,
}

// Book ch. 10 (traits): `From` turns the rules' type into the wire's, so
// the rules in `duel.rs` need to know nothing about serde.
impl From<duel::Side> for DuelSide {
    fn from(side: duel::Side) -> DuelSide {
        match side {
            duel::Side::A => DuelSide::A,
            duel::Side::B => DuelSide::B,
        }
    }
}

/// What a draft step does with its topic, as on the wire.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DraftAction {
    Ban,
    Pick,
}

impl From<duel::Action> for DraftAction {
    fn from(action: duel::Action) -> DraftAction {
        match action {
            duel::Action::Ban => DraftAction::Ban,
            duel::Action::Pick => DraftAction::Pick,
        }
    }
}

/// What a player knows about the opponent: a name and a look. No id, so
/// there is nothing to use elsewhere.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DuelPlayer {
    pub name: String,
    pub look: Look,
}

/// The two totals, from the reader's point of view.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct DuelScore {
    pub yours: u32,
    pub theirs: u32,
}

/// One player's answer to a closed round. Never sent for an open one.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct DuelResult {
    pub right: bool,
    pub points: u32,
}

/// The bans and picks as they are.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DraftState {
    /// The topics shown; the other fields index into them.
    pub topics: Vec<MasterId>,
    /// The step being played, from 0 to 5.
    pub step: u8,
    /// Whose step it is.
    pub turn: DuelSide,
    pub action: DraftAction,
    pub banned: Vec<u8>,
    pub picked: Vec<u8>,
    /// Time left for this step.
    pub seconds: u8,
}

/// The question of an open round.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RoundQuestion {
    /// From 0.
    pub round: u8,
    pub topic: MasterId,
    /// The question in the reader's language, with the options in the
    /// reader's own order.
    pub view: QuestionView,
    /// Time left to answer.
    pub seconds: u8,
}

/// Where a duel is, in a [`ServerMsg::DuelSnapshot`].
// Book ch. 6 (enums): each stage carries only its own data, so an open
// round has no place to put a verdict.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "stage", rename_all = "snake_case")]
pub enum DuelStage {
    /// Bans and picks.
    Draft(DraftState),
    /// A round is open. Only who has answered, never how.
    Round {
        question: RoundQuestion,
        answered: bool,
        opponent_answered: bool,
    },
    /// The pause after `round`, with `seconds` left.
    Pause {
        round: u8,
        yours: Option<DuelResult>,
        theirs: Option<DuelResult>,
        seconds: u8,
    },
}

/// How a duel ended, from the reader's point of view.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DuelEnding {
    Won,
    Lost,
    Draw,
    /// The other player left, or stopped answering.
    WonByForfeit,
    /// You left, or stopped answering.
    LostByForfeit,
    /// It counts for nobody.
    Cancelled,
}

impl DuelEnding {
    /// What `ending` means to the player on side `you`.
    pub fn seen_by(ending: duel::Ending, you: duel::Side) -> DuelEnding {
        // Book ch. 6 (match guards): the guarded arm is tried first, and
        // the next one takes the same variant when the guard is false.
        match ending {
            duel::Ending::Won(winner) if winner == you => DuelEnding::Won,
            duel::Ending::Won(_) => DuelEnding::Lost,
            duel::Ending::Forfeit { winner } if winner == you => DuelEnding::WonByForfeit,
            duel::Ending::Forfeit { .. } => DuelEnding::LostByForfeit,
            duel::Ending::Draw => DuelEnding::Draw,
            duel::Ending::Cancelled => DuelEnding::Cancelled,
        }
    }
}

/// A round the reader did not get right, for the end of the duel. It holds
/// the question again, so a player who reloaded can still read it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DuelMissed {
    /// From 0.
    pub round: u8,
    pub view: QuestionView,
    pub why: String,
}

/// Why a duel message was refused. Internally tagged, like
/// [`ChatRefusal`], so a reason can gain data later.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum DuelRefusal {
    /// Duels need an account.
    SignInToPlay,
    /// In a chapter, a review, a boss fight or a boss group.
    Busy,
    /// Already in a duel.
    InDuel,
    /// Fewer than [`duel::MIN_TOPICS`] topics in common.
    TooFewTopics,
    /// The duel or the player cannot be had. It never says why, so a mute
    /// or a block is not revealed (ADR 027).
    NotAvailable,
    /// Over the rate limit; the message was dropped.
    SlowDown,
    /// A reason added by a newer server.
    // `serde(other)`: an unknown `"kind"` reads as this variant instead of
    // losing the whole frame. It must be a unit variant, and the last one.
    #[serde(other)]
    Unknown,
}

/// A group's id: random, and valid only while the group lives (ADR 062).
// Book ch. 5 (structs, the newtype pattern): like `DuelId`, so a group can
// never be passed where a player's id is expected.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct GroupId(pub u32);

/// A group's sign in the arena, over its leader.
// Book ch. 10 (traits): `derive` writes the `Serialize` and `Deserialize`
// implementations. It can, because the type of every field has them too.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GroupSign {
    pub group: GroupId,
    pub leader: PlayerId,
    pub boss: BossId,
    /// How many players are in it: at most [`crate::group::MAX_PLAYERS`],
    /// and then it is full.
    pub players: u8,
    /// `true` in the lobby, also when the group is full; `false` while it
    /// fights.
    pub open: bool,
}

/// One member of a group, as everyone in it sees them.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GroupMember {
    pub id: PlayerId,
    pub name: String,
    pub look: Look,
    /// Helps left in this fight, from [`crate::group::HELPS`] down to 0.
    pub helps: u8,
    /// Whether they still have their coffee.
    pub coffee: bool,
    /// Whether they gave a right answer, so a victory counts for them.
    pub counted: bool,
}

/// Why the server rejected a client frame, or could not serve the client.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ErrorCode {
    /// Not valid JSON, or not a known message.
    BadMessage,
    /// Written for another [`PROTOCOL_VERSION`]; the client must reload.
    ProtocolMismatch,
    /// The server failed to get the player ready (a database error). The
    /// connection then closes with 1011, and the client reconnects.
    ServerError,
}

/// Why [`decode`] failed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DecodeError {
    /// Not valid JSON, not an envelope, or an unknown message.
    Malformed,
    /// A well-formed envelope for another protocol version.
    Version { got: u16 },
}

// Book ch. 10 (traits): implementing `Display` gives the error a
// human-readable message, which `std::error::Error` requires.
impl fmt::Display for DecodeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // Book ch. 6 (match): every variant must be handled, or this won't
        // compile.
        match self {
            DecodeError::Malformed => write!(f, "malformed message"),
            DecodeError::Version { got } => {
                write!(f, "protocol version {got}, expected {PROTOCOL_VERSION}")
            }
        }
    }
}

// Book ch. 9 (error types): with `Debug` and `Display` in place, the default
// methods of `Error` are enough, so the impl block is empty.
impl std::error::Error for DecodeError {}

/// For `skip_serializing_if`: leaves a `false` flag out of the JSON. serde
/// calls it with a reference, hence `&bool`.
fn is_false(flag: &bool) -> bool {
    !*flag
}

/// Wraps `msg` in an [`Envelope`] and serializes it to JSON.
///
/// Book ch. 10 (trait bounds): `T: Serialize` accepts any type that serde can
/// serialize, and nothing else, checked at compile time.
pub fn encode<T: Serialize>(msg: &T) -> String {
    // Book ch. 4 (borrowing): the envelope holds `&T`, a reference, so encoding
    // never copies or takes ownership of the caller's message.
    serde_json::to_string(&Envelope::new(msg))
        // `ClientMsg` and `ServerMsg` only hold numbers, strings and enums,
        // which always serialize. Other `T: Serialize` types could fail (for
        // example a map with non-string keys), but this function is only
        // meant for protocol messages.
        .expect("protocol messages always serialize to JSON")
}

/// Parses one JSON frame and checks its protocol version.
///
/// Book ch. 10 (trait bounds): `DeserializeOwned` means the result owns its
/// data and does not borrow from `text`.
pub fn decode<T: DeserializeOwned>(text: &str) -> Result<T, DecodeError> {
    // Book ch. 9 (Result and ?): `map_err` turns serde's error into ours, and
    // `?` returns it early on failure.
    // First pass: read only the version. `IgnoredAny` checks that `msg` is
    // there and is valid JSON but keeps none of it, so a frame from another
    // version reports `Version`, not `Malformed`.
    let header: Envelope<IgnoredAny> =
        serde_json::from_str(text).map_err(|_| DecodeError::Malformed)?;
    if header.v != PROTOCOL_VERSION {
        return Err(DecodeError::Version { got: header.v });
    }
    // Second pass: parse the typed message straight from the text. Going
    // through a `serde_json::Value` tree instead also works, but
    // Book ch. 10 (generics, monomorphization): a generic function is
    // compiled once for each type it is used with, so every message's
    // deserializer would be built for `Value` and pull in its code; from
    // the text it is about 2 KB smaller in the client's gzip .wasm.
    let envelope: Envelope<T> = serde_json::from_str(text).map_err(|_| DecodeError::Malformed)?;
    Ok(envelope.msg)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::study::{AttackFormat, Nature};

    fn pos(x: u16, y: u16) -> TilePos {
        TilePos { x, y }
    }

    fn ana() -> PlayerView {
        PlayerView {
            id: PlayerId(7),
            name: "Ana".to_string(),
            look: Look {
                hair: 2,
                hair_color: 3,
                skin: 5,
                shirt: 1,
                cap: false,
                glasses: true,
                beard: false,
            },
            pos: pos(19, 14),
            seat: None,
            studying: None,
        }
    }

    const ANA_JSON: &str = concat!(
        r#"{"id":7,"name":"Ana","#,
        r#""look":{"hair":2,"hair_color":3,"skin":5,"shirt":1,"cap":false,"glasses":true,"beard":false},"#,
        r#""pos":{"x":19,"y":14}}"#
    );

    /// Checks that `msg` encodes to exactly `wire` and decodes back to `msg`.
    // Book ch. 10 (trait bounds): one helper works for both message enums,
    // because each implements every trait listed here.
    fn pinned<T>(msg: T, wire: &str)
    where
        T: Serialize + DeserializeOwned + PartialEq + fmt::Debug,
    {
        assert_eq!(encode(&msg), wire);
        assert_eq!(decode::<T>(wire), Ok(msg));
    }

    #[test]
    fn ping_round_trip() {
        let wire = encode(&ClientMsg::Ping { nonce: 7 });
        assert_eq!(decode::<ClientMsg>(&wire), Ok(ClientMsg::Ping { nonce: 7 }));
    }

    #[test]
    fn wire_format_is_stable() {
        pinned(
            ClientMsg::Ping { nonce: 7 },
            r#"{"v":2,"msg":{"type":"ping","nonce":7}}"#,
        );
    }

    #[test]
    fn move_to_wire_format() {
        pinned(
            ClientMsg::MoveTo { to: pos(3, 4) },
            r#"{"v":2,"msg":{"type":"move_to","to":{"x":3,"y":4}}}"#,
        );
    }

    #[test]
    fn step_wire_format() {
        pinned(
            ClientMsg::Step {
                to: pos(20, 14),
                seq: 9,
            },
            r#"{"v":2,"msg":{"type":"step","to":{"x":20,"y":14},"seq":9}}"#,
        );
    }

    #[test]
    fn welcome_wire_format() {
        let msg = ServerMsg::Welcome {
            you: PlayerId(7),
            room: RoomName {
                key: RoomKind::Plaza,
                n: 1,
                lang: Lang::En,
                place: None,
            },
            players: vec![ana()],
        };
        let wire = format!(
            r#"{{"v":2,"msg":{{"type":"welcome","you":7,"room":{{"key":"room-plaza","n":1,"lang":"en"}},"players":[{ANA_JSON}]}}}}"#
        );
        pinned(msg, &wire);
    }

    /// A room key the client does not know is a malformed frame, not text
    /// that ends up on screen.
    #[test]
    fn unknown_room_is_malformed() {
        let wire = r#"{"v":2,"msg":{"type":"welcome","you":7,"room":{"key":"room-moon","n":1},"players":[]}}"#;
        assert_eq!(decode::<ServerMsg>(wire), Err(DecodeError::Malformed));
    }

    /// An M1.5 server (or any sender that predates plazas per language)
    /// names rooms without `lang`; they were all Portuguese plazas.
    #[test]
    fn room_name_without_lang_decodes_as_pt() {
        let room: RoomName = serde_json::from_str(r#"{"key":"room-plaza","n":2}"#).unwrap();
        assert_eq!(
            room,
            RoomName {
                key: RoomKind::Plaza,
                n: 2,
                lang: Lang::Pt,
                place: None,
            }
        );
        let room: RoomName =
            serde_json::from_str(r#"{"key":"room-study","n":1,"lang":"en"}"#).unwrap();
        assert_eq!(room.lang, Lang::En);
    }

    /// A plaza or study room's name, from any server, has no `place`; an
    /// island's or an arena's names its island (M4).
    #[test]
    fn room_name_without_place_decodes() {
        let room: RoomName =
            serde_json::from_str(r#"{"key":"room-plaza","n":1,"lang":"en"}"#).unwrap();
        assert_eq!(room.place, None);
        // Left out of the JSON when empty, so the plaza's name is as before.
        assert_eq!(
            serde_json::to_string(&room).unwrap(),
            r#"{"key":"room-plaza","n":1,"lang":"en"}"#
        );
        let island = RoomName {
            key: RoomKind::Island,
            n: 1,
            lang: Lang::Pt,
            place: Some(IslandRef::try_from("java/jvm".to_string()).unwrap()),
        };
        let wire = r#"{"key":"room-island","n":1,"lang":"pt","place":"java/jvm"}"#;
        assert_eq!(serde_json::to_string(&island).unwrap(), wire);
        assert_eq!(serde_json::from_str::<RoomName>(wire).unwrap(), island);
        let arena: RoomName =
            serde_json::from_str(r#"{"key":"room-arena","n":2,"lang":"en","place":"java/jvm"}"#)
                .unwrap();
        assert_eq!(arena.key, RoomKind::Arena);
    }

    /// What a client from before M4 does with a `Welcome` to an island: its
    /// `RoomKind` has no `room-island`, so the frame does not decode and it
    /// skips it, as it skips any unknown message (ADR 020). It never gets
    /// one in practice, since only a `Sail` (which it cannot send) leads
    /// there. Replayed here with the M3 shapes of `RoomKind` and `RoomName`.
    /// The Duel Arena (M6) is unreadable to it in the same way, and to every
    /// client from before M6.
    #[test]
    fn unknown_room_kind_is_skipped_by_old_decoder() {
        // Book ch. 6 (enums): the old enum simply has no `Island` variant.
        #[derive(Debug, Deserialize)]
        #[allow(dead_code)]
        enum OldRoomKind {
            #[serde(rename = "room-plaza")]
            Plaza,
            #[serde(rename = "room-study")]
            StudyRoom,
        }
        #[derive(Debug, Deserialize)]
        #[allow(dead_code)]
        struct OldRoomName {
            key: OldRoomKind,
            n: u32,
            #[serde(default)]
            lang: Lang,
        }
        #[derive(Debug, Deserialize)]
        #[serde(tag = "type", rename_all = "snake_case")]
        #[allow(dead_code)]
        enum OldServerMsg {
            Welcome {
                you: PlayerId,
                room: OldRoomName,
                players: Vec<PlayerView>,
            },
        }
        let welcome = |key: RoomKind, place: Option<&str>| {
            encode(&ServerMsg::Welcome {
                you: PlayerId(7),
                room: RoomName {
                    key,
                    n: 1,
                    lang: Lang::En,
                    place: place.map(|key| IslandRef::try_from(key.to_string()).unwrap()),
                },
                players: vec![ana()],
            })
        };
        for key in [RoomKind::Island, RoomKind::Arena] {
            assert!(matches!(
                decode::<OldServerMsg>(&welcome(key, Some("java/jvm"))),
                Err(DecodeError::Malformed)
            ));
        }
        assert!(matches!(
            decode::<OldServerMsg>(&welcome(RoomKind::DuelArena, None)),
            Err(DecodeError::Malformed)
        ));
        // The plaza's `Welcome` still decodes, exactly as before.
        assert!(decode::<OldServerMsg>(&welcome(RoomKind::Plaza, None)).is_ok());
    }

    /// `key()` matches the wire name of every kind, and `ALL` lists the
    /// kinds named by a Fluent key today.
    #[test]
    fn room_kind_keys() {
        for kind in [
            RoomKind::Plaza,
            RoomKind::StudyRoom,
            RoomKind::Island,
            RoomKind::Arena,
            RoomKind::DuelArena,
        ] {
            let wire = serde_json::to_string(&kind).unwrap();
            assert_eq!(wire, format!("\"{}\"", kind.key()));
            // Stops compiling when a kind is added, as a reminder to add it
            // to this list and, once the client names it, to `ALL`.
            match kind {
                RoomKind::Plaza | RoomKind::StudyRoom | RoomKind::DuelArena => {
                    assert!(RoomKind::ALL.contains(&kind));
                }
                RoomKind::Island | RoomKind::Arena => {}
            }
        }
    }

    #[test]
    fn sailing_and_door_wire_format() {
        let jvm = IslandRef::try_from("java/jvm".to_string()).unwrap();
        pinned(
            ClientMsg::Sail {
                to: Place::Island(jvm.clone()),
            },
            r#"{"v":2,"msg":{"type":"sail","to":{"island":"java/jvm"}}}"#,
        );
        pinned(
            ClientMsg::Sail { to: Place::Plaza },
            r#"{"v":2,"msg":{"type":"sail","to":"plaza"}}"#,
        );
        pinned(
            ServerMsg::SailRefused {
                reason: SailRefusal::NotAtDock,
            },
            r#"{"v":2,"msg":{"type":"sail_refused","reason":"not_at_dock"}}"#,
        );
        pinned(
            ServerMsg::SailRefused {
                reason: SailRefusal::SlowDown,
            },
            r#"{"v":2,"msg":{"type":"sail_refused","reason":"slow_down"}}"#,
        );
        pinned(
            ServerMsg::SailRefused {
                reason: SailRefusal::from(Barred::SignInToPlay),
            },
            r#"{"v":2,"msg":{"type":"sail_refused","reason":"sign_in_to_play"}}"#,
        );
        pinned(
            ServerMsg::SailRefused {
                reason: SailRefusal::from(Barred::Locked(Missing::Bosses(vec![
                    BossId::new("jvm-golem").unwrap(),
                ]))),
            },
            r#"{"v":2,"msg":{"type":"sail_refused","reason":{"locked":{"bosses":["jvm-golem"]}}}}"#,
        );
        pinned(
            ServerMsg::DoorRefused {
                reason: Barred::Locked(Missing::Masters(vec![MasterId::new("jit").unwrap()])),
            },
            r#"{"v":2,"msg":{"type":"door_refused","reason":{"locked":{"masters":["jit"]}}}}"#,
        );
        // Every `Barred` reason has a `SailRefusal` with the same wire name.
        for barred in [
            Barred::Locked(Missing::IslandLocked(jvm)),
            Barred::SignInToPlay,
            Barred::NoMap,
            Barred::UnknownIsland,
        ] {
            assert_eq!(
                serde_json::to_string(&SailRefusal::from(barred.clone())).unwrap(),
                serde_json::to_string(&barred).unwrap()
            );
        }
    }

    #[test]
    fn joined_wire_format() {
        let wire = format!(r#"{{"v":2,"msg":{{"type":"joined","player":{ANA_JSON}}}}}"#);
        pinned(
            ServerMsg::Joined {
                player: ana(),
                quiet: false,
            },
            &wire,
        );
        // A quiet arrival says so; a message without the field is loud.
        let quiet =
            format!(r#"{{"v":2,"msg":{{"type":"joined","player":{ANA_JSON},"quiet":true}}}}"#);
        pinned(
            ServerMsg::Joined {
                player: ana(),
                quiet: true,
            },
            &quiet,
        );
    }

    #[test]
    fn server_error_wire_format() {
        pinned(
            ServerMsg::Error {
                code: ErrorCode::ServerError,
            },
            r#"{"v":2,"msg":{"type":"error","code":"server_error"}}"#,
        );
    }

    #[test]
    fn left_wire_format() {
        pinned(
            ServerMsg::Left { id: PlayerId(7) },
            r#"{"v":2,"msg":{"type":"left","id":7}}"#,
        );
    }

    #[test]
    fn walk_wire_format() {
        pinned(
            ServerMsg::Walk {
                id: PlayerId(7),
                path: vec![pos(20, 14), pos(20, 15)],
            },
            r#"{"v":2,"msg":{"type":"walk","id":7,"path":[{"x":20,"y":14},{"x":20,"y":15}]}}"#,
        );
    }

    #[test]
    fn corrected_wire_format() {
        pinned(
            ServerMsg::Corrected {
                pos: pos(19, 14),
                seq: 9,
            },
            r#"{"v":2,"msg":{"type":"corrected","pos":{"x":19,"y":14},"seq":9}}"#,
        );
    }

    #[test]
    fn door_seat_and_gesture_wire_format() {
        pinned(ClientMsg::UseDoor, r#"{"v":2,"msg":{"type":"use_door"}}"#);
        pinned(
            ClientMsg::Sit { at: pos(3, 1) },
            r#"{"v":2,"msg":{"type":"sit","at":{"x":3,"y":1}}}"#,
        );
        pinned(
            ClientMsg::Gesture {
                gesture: Gesture::Wave,
            },
            r#"{"v":2,"msg":{"type":"gesture","gesture":"wave"}}"#,
        );
        let seat = Seat {
            at: pos(3, 1),
            facing: Facing::Nw,
        };
        pinned(
            ServerMsg::Sat {
                id: PlayerId(7),
                seat,
            },
            r#"{"v":2,"msg":{"type":"sat","id":7,"seat":{"at":{"x":3,"y":1},"facing":"nw"}}}"#,
        );
        pinned(
            ServerMsg::Stood { id: PlayerId(7) },
            r#"{"v":2,"msg":{"type":"stood","id":7}}"#,
        );
        pinned(
            ServerMsg::Gesture {
                id: PlayerId(7),
                gesture: Gesture::Dance,
            },
            r#"{"v":2,"msg":{"type":"gesture","id":7,"gesture":"dance"}}"#,
        );
    }

    /// A seated player carries the seat in the snapshot; a standing one
    /// is written exactly as in M1 (see `joined_wire_format`).
    #[test]
    fn seated_player_view_wire_format() {
        let seated = PlayerView {
            seat: Some(Seat {
                at: pos(19, 13),
                facing: Facing::Se,
            }),
            ..ana()
        };
        // Ana's JSON without its closing brace, so the seat goes inside.
        let json = ANA_JSON.strip_suffix('}').unwrap();
        let wire = format!(
            r#"{{"v":2,"msg":{{"type":"joined","player":{json},"seat":{{"at":{{"x":19,"y":13}},"facing":"se"}}}}}}}}"#
        );
        pinned(
            ServerMsg::Joined {
                player: seated,
                quiet: false,
            },
            &wire,
        );
    }

    /// What an M1 client does with the M1.5 messages: its `ServerMsg` has
    /// no `Sat`, `Stood` or `Gesture`, so they fail to decode and it skips
    /// them, and its `PlayerView` has no `seat`, which serde skips as an
    /// unknown field. Replayed here with the M1 shape of `PlayerView`.
    #[test]
    fn an_m1_client_reads_a_seated_player() {
        #[derive(Deserialize)]
        #[allow(dead_code)]
        struct M1PlayerView {
            id: PlayerId,
            name: String,
            look: Look,
            pos: TilePos,
        }
        let seated = PlayerView {
            seat: Some(Seat {
                at: pos(19, 13),
                facing: Facing::Se,
            }),
            ..ana()
        };
        let json = serde_json::to_string(&seated).unwrap();
        let m1: M1PlayerView = serde_json::from_str(&json).unwrap();
        assert_eq!(m1.pos, pos(19, 14));
    }

    #[test]
    fn every_built_in_map_has_a_room_kind() {
        assert_eq!(RoomKind::of_map(crate::map::PLAZA), Some(RoomKind::Plaza));
        assert_eq!(
            RoomKind::of_map(crate::map::STUDY_ROOM),
            Some(RoomKind::StudyRoom)
        );
        assert_eq!(
            RoomKind::of_map(crate::map::DUEL_ARENA),
            Some(RoomKind::DuelArena)
        );
        assert_eq!(RoomKind::of_map("moon"), None);
    }

    #[test]
    fn chat_wire_format() {
        pinned(
            ClientMsg::Say {
                text: "oi".to_string(),
            },
            r#"{"v":2,"msg":{"type":"say","text":"oi"}}"#,
        );
        pinned(
            ServerMsg::Said {
                id: PlayerId(7),
                msg: MessageId(41),
                text: "oi".to_string(),
                at: 1_764_806_400,
            },
            r#"{"v":2,"msg":{"type":"said","id":7,"msg":41,"text":"oi","at":1764806400}}"#,
        );
        pinned(
            ServerMsg::ChatAccess {
                access: ChatAccess::Open,
            },
            r#"{"v":2,"msg":{"type":"chat_access","access":{"kind":"open"}}}"#,
        );
        pinned(
            ServerMsg::ChatAccess {
                access: ChatAccess::NewAccount {
                    opens_at: 9,
                    needs_lesson: true,
                },
            },
            r#"{"v":2,"msg":{"type":"chat_access","access":{"kind":"new_account","opens_at":9,"needs_lesson":true}}}"#,
        );
        pinned(
            ServerMsg::ChatAccess {
                access: ChatAccess::NeedsLesson,
            },
            r#"{"v":2,"msg":{"type":"chat_access","access":{"kind":"needs_lesson"}}}"#,
        );
        pinned(
            ServerMsg::ChatRefused {
                reason: ChatRefusal::NeedsLesson,
            },
            r#"{"v":2,"msg":{"type":"chat_refused","reason":{"kind":"needs_lesson"}}}"#,
        );
        pinned(
            ServerMsg::ChatAccess {
                access: ChatAccess::Muted { until: 9 },
            },
            r#"{"v":2,"msg":{"type":"chat_access","access":{"kind":"muted","until":9}}}"#,
        );
        pinned(
            ServerMsg::ChatRefused {
                reason: ChatRefusal::Muted { until: 9 },
            },
            r#"{"v":2,"msg":{"type":"chat_refused","reason":{"kind":"muted","until":9}}}"#,
        );
        pinned(
            ServerMsg::ChatRefused {
                reason: ChatRefusal::NotSent,
            },
            r#"{"v":2,"msg":{"type":"chat_refused","reason":{"kind":"not_sent"}}}"#,
        );
        // A server from before M3 Task 13 sends no `needs_lesson`.
        assert_eq!(
            decode::<ServerMsg>(
                r#"{"v":2,"msg":{"type":"chat_access","access":{"kind":"new_account","opens_at":9}}}"#
            ),
            Ok(ServerMsg::ChatAccess {
                access: ChatAccess::NewAccount {
                    opens_at: 9,
                    needs_lesson: false,
                },
            })
        );
        pinned(
            ServerMsg::ChatRefused {
                reason: ChatRefusal::SlowDown {
                    retry_after_secs: 2,
                },
            },
            r#"{"v":2,"msg":{"type":"chat_refused","reason":{"kind":"slow_down","retry_after_secs":2}}}"#,
        );
        pinned(
            ServerMsg::ChatRefused {
                reason: ChatRefusal::Guest,
            },
            r#"{"v":2,"msg":{"type":"chat_refused","reason":{"kind":"guest"}}}"#,
        );
    }

    /// What a client from before M3 Task 13 makes of the new access
    /// frames: its `ChatAccess` had no `needs_lesson` and no
    /// `NeedsLesson`.
    #[test]
    fn older_client_reads_the_lesson_half() {
        #[derive(Debug, PartialEq, Deserialize)]
        #[serde(tag = "kind", rename_all = "snake_case")]
        enum OldChatAccess {
            Open,
            Guest,
            NewAccount { opens_at: u64 },
        }
        // The extra field is ignored: the old client shows the wait.
        let both = r#"{"kind":"new_account","opens_at":9,"needs_lesson":true}"#;
        assert_eq!(
            serde_json::from_str::<OldChatAccess>(both).ok(),
            Some(OldChatAccess::NewAccount { opens_at: 9 })
        );
        // The new variant does not decode: the old client's `decode`
        // fails and `Session::on_text` drops the frame.
        let lesson = r#"{"kind":"needs_lesson"}"#;
        assert!(serde_json::from_str::<OldChatAccess>(lesson).is_err());
        // The frames it already knew are unchanged.
        for (wire, old) in [
            (r#"{"kind":"open"}"#, OldChatAccess::Open),
            (r#"{"kind":"guest"}"#, OldChatAccess::Guest),
        ] {
            assert_eq!(serde_json::from_str::<OldChatAccess>(wire).ok(), Some(old));
        }
    }

    /// What a tab opened before M9 Task 5 makes of a mute: neither frame
    /// decodes, so it drops both. Its field stays open and its messages are
    /// refused without a text, until the page is reloaded. A message that
    /// could not be stored is the same: no text, as before M9.
    #[test]
    fn old_client_drops_the_new_variants() {
        #[derive(Debug, PartialEq, Deserialize)]
        #[serde(tag = "kind", rename_all = "snake_case")]
        enum OldChatAccess {
            Open,
            Guest,
            NewAccount { opens_at: u64, needs_lesson: bool },
            NeedsLesson,
        }
        #[derive(Debug, PartialEq, Deserialize)]
        #[serde(tag = "kind", rename_all = "snake_case")]
        enum OldChatRefusal {
            Guest,
            NewAccount { opens_at: u64 },
            SlowDown { retry_after_secs: u32 },
            Invalid,
            NeedsLesson,
        }
        // Book ch. 9 (Result): the unknown `kind` is an ordinary decoding
        // error, which the client answers by ignoring the frame.
        let access = serde_json::to_string(&ChatAccess::Muted { until: 9 }).unwrap();
        assert!(serde_json::from_str::<OldChatAccess>(&access).is_err());
        for refusal in [ChatRefusal::Muted { until: 9 }, ChatRefusal::NotSent] {
            let wire = serde_json::to_string(&refusal).unwrap();
            assert!(
                serde_json::from_str::<OldChatRefusal>(&wire).is_err(),
                "{wire}"
            );
        }
        // The frames it already knew are unchanged.
        for (new, old) in [
            (ChatAccess::Open, OldChatAccess::Open),
            (ChatAccess::Guest, OldChatAccess::Guest),
            (
                ChatAccess::NewAccount {
                    opens_at: 9,
                    needs_lesson: true,
                },
                OldChatAccess::NewAccount {
                    opens_at: 9,
                    needs_lesson: true,
                },
            ),
            (ChatAccess::NeedsLesson, OldChatAccess::NeedsLesson),
        ] {
            let wire = serde_json::to_string(&new).unwrap();
            assert_eq!(serde_json::from_str::<OldChatAccess>(&wire).ok(), Some(old));
        }
        for (new, old) in [
            (ChatRefusal::Guest, OldChatRefusal::Guest),
            (
                ChatRefusal::NewAccount { opens_at: 9 },
                OldChatRefusal::NewAccount { opens_at: 9 },
            ),
            (
                ChatRefusal::SlowDown {
                    retry_after_secs: 2,
                },
                OldChatRefusal::SlowDown {
                    retry_after_secs: 2,
                },
            ),
            (ChatRefusal::Invalid, OldChatRefusal::Invalid),
            (ChatRefusal::NeedsLesson, OldChatRefusal::NeedsLesson),
        ] {
            let wire = serde_json::to_string(&new).unwrap();
            assert_eq!(
                serde_json::from_str::<OldChatRefusal>(&wire).ok(),
                Some(old)
            );
        }
    }

    #[test]
    fn mute_and_block_wire_format() {
        let id = PlayerId(7);
        pinned(
            ClientMsg::Mute { id },
            r#"{"v":2,"msg":{"type":"mute","id":7}}"#,
        );
        pinned(
            ClientMsg::Unmute { id },
            r#"{"v":2,"msg":{"type":"unmute","id":7}}"#,
        );
        pinned(
            ClientMsg::Block { id },
            r#"{"v":2,"msg":{"type":"block","id":7}}"#,
        );
        pinned(
            ClientMsg::Unblock { id },
            r#"{"v":2,"msg":{"type":"unblock","id":7}}"#,
        );
        pinned(
            ServerMsg::Hidden {
                ids: vec![PlayerId(3), id],
            },
            r#"{"v":2,"msg":{"type":"hidden","ids":[3,7]}}"#,
        );
    }

    #[test]
    fn report_wire_format() {
        pinned(
            ClientMsg::Report {
                id: PlayerId(7),
                msg: Some(MessageId(41)),
                category: Some(ReportCategory::ChildSafety),
                details: Some("rude".to_string()),
                also_mute: true,
            },
            r#"{"v":2,"msg":{"type":"report","id":7,"msg":41,"category":"child_safety","details":"rude","also_mute":true}}"#,
        );
        pinned(
            ClientMsg::Report {
                id: PlayerId(7),
                msg: None,
                category: None,
                details: None,
                also_mute: false,
            },
            r#"{"v":2,"msg":{"type":"report","id":7,"msg":null,"category":null,"details":null,"also_mute":false}}"#,
        );
        // A client may leave the optional fields out.
        assert_eq!(
            decode::<ClientMsg>(r#"{"v":2,"msg":{"type":"report","id":7,"also_mute":false}}"#),
            Ok(ClientMsg::Report {
                id: PlayerId(7),
                msg: None,
                category: None,
                details: None,
                also_mute: false,
            })
        );
        pinned(ServerMsg::Reported, r#"{"v":2,"msg":{"type":"reported"}}"#);
    }

    /// A tab opened before the deploy sends no category, and its report
    /// must not be lost.
    #[test]
    fn report_without_category_still_reads() {
        for category in ["", r#""category":null,"#] {
            let text = format!(
                r#"{{"v":2,"msg":{{"type":"report","id":7,"msg":41,{category}"details":null,"also_mute":true}}}}"#
            );
            assert_eq!(
                decode::<ClientMsg>(&text),
                Ok(ClientMsg::Report {
                    id: PlayerId(7),
                    msg: Some(MessageId(41)),
                    category: None,
                    details: None,
                    also_mute: true,
                }),
                "{text}"
            );
        }
    }

    #[test]
    fn report_category_must_be_known() {
        let report = |category: &str| {
            decode::<ClientMsg>(&format!(
                r#"{{"v":2,"msg":{{"type":"report","id":7,"category":{category},"also_mute":false}}}}"#
            ))
        };
        for known in ReportCategory::ALL {
            let Ok(ClientMsg::Report { category, .. }) = report(&format!("\"{}\"", known.id()))
            else {
                panic!("{known:?} does not read");
            };
            assert_eq!(category, Some(known));
        }
        for unknown in [r#""rude""#, r#""Spam""#, r#"" ""#, "3", r#"{"spam":null}"#] {
            assert!(report(unknown).is_err(), "{unknown}");
        }
    }

    #[test]
    fn question_report_wire_format() {
        let question = QuestionId::new("c1-q1").unwrap();
        pinned(
            ClientMsg::ReportQuestion {
                place: QuestionPlace::Chapter,
                source: "round-trip-time".to_string(),
                question: question.clone(),
                category: QuestionCategory::WrongAnswer,
                text: Some("Two are right.".to_string()),
            },
            r#"{"v":2,"msg":{"type":"report_question","place":"chapter","source":"round-trip-time","question":"c1-q1","category":"wrong_answer","text":"Two are right."}}"#,
        );
        // The text may be left out, but not the category.
        assert_eq!(
            decode::<ClientMsg>(
                r#"{"v":2,"msg":{"type":"report_question","place":"boss","source":"lag-wraith","question":"c1-q1","category":"typo"}}"#
            ),
            Ok(ClientMsg::ReportQuestion {
                place: QuestionPlace::Boss,
                source: "lag-wraith".to_string(),
                question,
                category: QuestionCategory::Typo,
                text: None,
            })
        );
        for bad in [
            r#""place":"chapter","source":"a","question":"c1-q1""#,
            r#""place":"chapter","source":"a","question":"c1-q1","category":"rude""#,
            r#""place":"plaza","source":"a","question":"c1-q1","category":"typo""#,
        ] {
            let text = format!(r#"{{"v":2,"msg":{{"type":"report_question",{bad}}}}}"#);
            assert!(decode::<ClientMsg>(&text).is_err(), "{text}");
        }
        pinned(
            ServerMsg::QuestionReported,
            r#"{"v":2,"msg":{"type":"question_reported"}}"#,
        );
        for (reason, wire) in [
            (QuestionReportRefusal::Guest, r#""guest""#),
            (QuestionReportRefusal::TooLong, r#""too_long""#),
            (QuestionReportRefusal::NotAnswered, r#""not_answered""#),
            (QuestionReportRefusal::AlreadyOpen, r#""already_open""#),
            (
                QuestionReportRefusal::SlowDown {
                    retry_after_secs: 60,
                },
                r#"{"slow_down":{"retry_after_secs":60}}"#,
            ),
            (QuestionReportRefusal::Failed, r#""failed""#),
        ] {
            pinned(
                ServerMsg::QuestionReportRefused { reason },
                &format!(r#"{{"v":2,"msg":{{"type":"question_report_refused","reason":{wire}}}}}"#),
            );
        }
    }

    /// A tab opened before the deploy skips the answers, and a server from
    /// before it answers the report with `BadMessage`, as for the typing
    /// indicator below.
    #[test]
    fn question_reports_are_malformed_for_older_peers() {
        #[derive(Debug, Deserialize)]
        #[serde(tag = "type", rename_all = "snake_case")]
        enum OldServerMsg {
            Reported,
        }
        #[derive(Debug, Deserialize)]
        #[serde(tag = "type", rename_all = "snake_case")]
        enum OldClientMsg {
            LeaveStudy,
        }
        for new in [
            ServerMsg::QuestionReported,
            ServerMsg::QuestionReportRefused {
                reason: QuestionReportRefusal::Guest,
            },
        ] {
            assert!(matches!(
                decode::<OldServerMsg>(&encode(&new)),
                Err(DecodeError::Malformed)
            ));
        }
        let report = encode(&ClientMsg::ReportQuestion {
            place: QuestionPlace::Review,
            source: "round-trip-time".to_string(),
            question: QuestionId::new("c1-q1").unwrap(),
            category: QuestionCategory::Other,
            text: None,
        });
        assert!(matches!(
            decode::<OldClientMsg>(&report),
            Err(DecodeError::Malformed)
        ));
        // What those peers do know still reads.
        assert!(decode::<OldServerMsg>(&encode(&ServerMsg::Reported)).is_ok());
        assert!(decode::<OldClientMsg>(&encode(&ClientMsg::LeaveStudy)).is_ok());
    }

    #[test]
    fn typing_wire_format() {
        pinned(
            ClientMsg::ChatTyping,
            r#"{"v":2,"msg":{"type":"chat_typing"}}"#,
        );
        pinned(
            ServerMsg::Typing {
                player: PlayerId(7),
            },
            r#"{"v":2,"msg":{"type":"typing","player":7}}"#,
        );
    }

    /// What an older client (or server) does with the typing frames: its
    /// message enum has no such variant, so `decode` says `Malformed`,
    /// which a client skips and a server answers with `BadMessage`,
    /// keeping the connection (as for chat in M2 Task 9). Replayed here
    /// with a message enum from before the typing indicator.
    #[test]
    fn typing_is_malformed_for_older_peers() {
        // Book ch. 6 (enums): the old enum simply has no `Typing` variant.
        #[derive(Debug, Deserialize)]
        #[serde(tag = "type", rename_all = "snake_case")]
        #[allow(dead_code)]
        enum OldServerMsg {
            Said {
                id: PlayerId,
                msg: MessageId,
                text: String,
                at: u64,
            },
        }
        #[derive(Debug, Deserialize)]
        #[serde(tag = "type", rename_all = "snake_case")]
        #[allow(dead_code)]
        enum OldClientMsg {
            Say { text: String },
        }
        let typing = encode(&ServerMsg::Typing {
            player: PlayerId(7),
        });
        assert!(matches!(
            decode::<OldServerMsg>(&typing),
            Err(DecodeError::Malformed)
        ));
        let chat_typing = encode(&ClientMsg::ChatTyping);
        assert!(matches!(
            decode::<OldClientMsg>(&chat_typing),
            Err(DecodeError::Malformed)
        ));
    }

    #[test]
    fn look_changed_wire_format() {
        pinned(
            ServerMsg::LookChanged {
                id: PlayerId(7),
                look: Look {
                    hair: 1,
                    hair_color: 2,
                    skin: 3,
                    shirt: 4,
                    cap: true,
                    glasses: false,
                    beard: true,
                },
            },
            r#"{"v":2,"msg":{"type":"look_changed","id":7,"look":{"hair":1,"hair_color":2,"skin":3,"shirt":4,"cap":true,"glasses":false,"beard":true}}}"#,
        );
    }

    /// A client from before M5 has no `LookChanged`: the frame does not
    /// decode and it drops it, keeping the connection (ADR 020).
    #[test]
    fn look_changed_is_malformed_for_older_clients() {
        #[derive(Debug, Deserialize)]
        #[serde(tag = "type", rename_all = "snake_case")]
        #[allow(dead_code)]
        enum OldServerMsg {
            Left { id: PlayerId },
        }
        let changed = encode(&ServerMsg::LookChanged {
            id: PlayerId(7),
            look: ana().look,
        });
        assert!(matches!(
            decode::<OldServerMsg>(&changed),
            Err(DecodeError::Malformed)
        ));
    }

    /// Each index of a look: its last value is in range, one past is not.
    #[test]
    fn look_in_range_stops_at_each_count() {
        let base = ana().look;
        // Book ch. 20 (function pointers): each closure captures nothing,
        // so it is a plain `fn` that writes one field.
        type Set = fn(&mut Look, u8);
        let fields: [(u8, Set); 4] = [
            (Look::HAIR_STYLES, |l, v| l.hair = v),
            (Look::HAIR_COLORS, |l, v| l.hair_color = v),
            (Look::SKIN_TONES, |l, v| l.skin = v),
            (Look::SHIRT_COLORS, |l, v| l.shirt = v),
        ];
        for (count, set) in fields {
            let mut look = base;
            set(&mut look, count - 1);
            assert!(look.in_range(), "{look:?}");
            set(&mut look, count);
            assert!(!look.in_range(), "{look:?}");
        }
    }

    #[test]
    fn progress_wire_format() {
        pinned(
            ServerMsg::Progress {
                progress: ProgressView::default(),
            },
            r#"{"v":2,"msg":{"type":"progress","progress":{"chapters":{},"bosses":[],"reviews_due":[]}}}"#,
        );
    }

    #[test]
    fn study_wire_format() {
        let master = MasterId::new("round-trip-time").unwrap();
        let slot = SlotId::new("c1-trap-1").unwrap();
        let question = QuestionId::new("c1-q1").unwrap();
        pinned(
            ClientMsg::StartChapter {
                master: master.clone(),
                chapter: 1,
            },
            r#"{"v":2,"msg":{"type":"start_chapter","master":"round-trip-time","chapter":1}}"#,
        );
        pinned(
            ClientMsg::AnswerSlot {
                slot: slot.clone(),
                pick: Pick::Line(3),
            },
            r#"{"v":2,"msg":{"type":"answer_slot","slot":"c1-trap-1","pick":{"line":3}}}"#,
        );
        pinned(
            ClientMsg::AnswerQuestion {
                question: question.clone(),
                pick: Pick::Option(0),
            },
            r#"{"v":2,"msg":{"type":"answer_question","question":"c1-q1","pick":{"option":0}}}"#,
        );
        pinned(
            ClientMsg::NextQuestion,
            r#"{"v":2,"msg":{"type":"next_question"}}"#,
        );
        pinned(
            ServerMsg::ChapterStarted {
                master: master.clone(),
                chapter: 1,
                slots: vec![slot.clone()],
                questions: 3,
            },
            r#"{"v":2,"msg":{"type":"chapter_started","master":"round-trip-time","chapter":1,"slots":["c1-trap-1"],"questions":3}}"#,
        );
        pinned(
            ServerMsg::SlotResult {
                slot,
                right: false,
                text: Some("hint".to_string()),
                line: None,
            },
            r#"{"v":2,"msg":{"type":"slot_result","slot":"c1-trap-1","right":false,"text":"hint","line":null}}"#,
        );
        pinned(
            ServerMsg::QuestionResult {
                id: question,
                right: true,
                why: "why".to_string(),
                filled: None,
                chapter: None,
            },
            r#"{"v":2,"msg":{"type":"question_result","id":"c1-q1","right":true,"why":"why","filled":null}}"#,
        );
        pinned(
            ServerMsg::ChapterDone {
                master,
                chapter: 1,
                master_done: true,
                techniques: vec![TechniqueId::new("measure-rtt").unwrap()],
                receipt: None,
            },
            r#"{"v":2,"msg":{"type":"chapter_done","master":"round-trip-time","chapter":1,"master_done":true,"techniques":["measure-rtt"]}}"#,
        );
        pinned(
            ServerMsg::StudyRefused {
                reason: StudyRefusal::OutOfOrder,
            },
            r#"{"v":2,"msg":{"type":"study_refused","reason":"out_of_order"}}"#,
        );
    }

    #[test]
    fn review_wire_format() {
        let master = MasterId::new("round-trip-time").unwrap();
        pinned(
            ClientMsg::StartReview {
                master: master.clone(),
            },
            r#"{"v":2,"msg":{"type":"start_review","master":"round-trip-time"}}"#,
        );
        pinned(
            ServerMsg::ReviewStarted {
                master: master.clone(),
                questions: 3,
            },
            r#"{"v":2,"msg":{"type":"review_started","master":"round-trip-time","questions":3}}"#,
        );
        pinned(
            ServerMsg::ReviewDone {
                master: master.clone(),
                passed: false,
                next_due_in_days: 1,
                missed: vec![1, 3],
            },
            r#"{"v":2,"msg":{"type":"review_done","master":"round-trip-time","passed":false,"next_due_in_days":1,"missed":[1,3]}}"#,
        );
        pinned(
            ServerMsg::ReviewDone {
                master,
                passed: true,
                next_due_in_days: 7,
                missed: Vec::new(),
            },
            r#"{"v":2,"msg":{"type":"review_done","master":"round-trip-time","passed":true,"next_due_in_days":7}}"#,
        );
        pinned(
            ServerMsg::QuestionResult {
                id: QuestionId::new("c2-q1").unwrap(),
                right: false,
                why: "why".to_string(),
                filled: None,
                chapter: Some(2),
            },
            r#"{"v":2,"msg":{"type":"question_result","id":"c2-q1","right":false,"why":"why","filled":null,"chapter":2}}"#,
        );
    }

    /// A review's frames from a server older than `chapter` and `missed`
    /// still decode, with neither (ADR 020: additive only).
    #[test]
    fn old_review_frames_still_decode() {
        let result = r#"{"v":2,"msg":{"type":"question_result","id":"c1-q1","right":false,"why":"why","filled":null}}"#;
        assert!(matches!(
            decode::<ServerMsg>(result).unwrap(),
            ServerMsg::QuestionResult { chapter: None, .. }
        ));
        let done = r#"{"v":2,"msg":{"type":"review_done","master":"round-trip-time","passed":false,"next_due_in_days":1}}"#;
        let ServerMsg::ReviewDone { missed, .. } = decode::<ServerMsg>(done).unwrap() else {
            panic!("expected ReviewDone");
        };
        assert!(missed.is_empty());
    }

    #[test]
    fn boss_over_names_the_boss() {
        let state = BattleState {
            hp: 100,
            coffees: 2,
            boss_life: 0,
            total: 2,
            phase: 2,
        };
        pinned(
            ServerMsg::BossOver {
                won: true,
                state,
                receipt: None,
                boss: Some(BossId::new("jvm-golem").unwrap()),
            },
            r#"{"v":2,"msg":{"type":"boss_over","won":true,"state":{"hp":100,"coffees":2,"boss_life":0,"total":2,"phase":2},"boss":"jvm-golem"}}"#,
        );
    }

    /// A `BossOver` from a server older than the `boss` field still
    /// decodes, with no boss (ADR 020: additive only).
    #[test]
    fn boss_over_without_boss_still_decodes() {
        let old = r#"{"v":2,"msg":{"type":"boss_over","won":false,"state":{"hp":0,"coffees":2,"boss_life":2,"total":2,"phase":1}}}"#;
        let ServerMsg::BossOver { won, boss, .. } = decode::<ServerMsg>(old).unwrap() else {
            panic!("expected a BossOver");
        };
        assert!(!won);
        assert_eq!(boss, None);
    }

    #[test]
    fn island_opened_wire_format() {
        pinned(
            ServerMsg::IslandOpened {
                island: IslandRef::try_from("java/spring".to_string()).unwrap(),
            },
            r#"{"v":2,"msg":{"type":"island_opened","island":"java/spring"}}"#,
        );
    }

    fn master() -> MasterId {
        MasterId::new("round-trip-time").unwrap()
    }

    fn rival() -> DuelPlayer {
        DuelPlayer {
            name: "Ana".to_string(),
            look: ana().look,
        }
    }

    const SCORE: DuelScore = DuelScore {
        yours: 150,
        theirs: 0,
    };

    const RIGHT: DuelResult = DuelResult {
        right: true,
        points: 150,
    };

    fn draft_state() -> DraftState {
        DraftState {
            topics: vec![master()],
            step: 2,
            turn: DuelSide::B,
            action: DraftAction::Pick,
            banned: vec![0, 1],
            picked: vec![],
            seconds: 15,
        }
    }

    fn choice() -> QuestionView {
        QuestionView::Choice {
            q: Some("How many legs?".to_string()),
            options: vec!["two".to_string(), "four".to_string()],
            snippet: None,
            lang: None,
        }
    }

    fn round_question() -> RoundQuestion {
        RoundQuestion {
            round: 0,
            topic: master(),
            view: QuestionView::Complete {
                q: None,
                code: "let x = ____;".to_string(),
                lang: Some("rust".to_string()),
                options: vec!["1".to_string(), "\"one\"".to_string()],
            },
            seconds: 30,
        }
    }

    fn snapshot(stage: DuelStage) -> ServerMsg {
        ServerMsg::DuelSnapshot {
            duel: DuelId(4),
            you: DuelSide::A,
            opponent: rival(),
            rated: true,
            score: SCORE,
            opponent_here: false,
            stage,
        }
    }

    fn open_round_stage() -> DuelStage {
        DuelStage::Round {
            question: round_question(),
            answered: true,
            opponent_answered: false,
        }
    }

    fn duel_over() -> ServerMsg {
        ServerMsg::DuelOver {
            ending: DuelEnding::WonByForfeit,
            score: SCORE,
            missed: vec![DuelMissed {
                round: 3,
                view: choice(),
                why: "Count them.".to_string(),
            }],
        }
    }

    fn duel_client_messages() -> Vec<ClientMsg> {
        vec![
            ClientMsg::JoinDuelQueue,
            ClientMsg::LeaveDuelQueue,
            ClientMsg::AcceptDuel { duel: DuelId(4) },
            ClientMsg::DeclineDuel { duel: DuelId(4) },
            ClientMsg::DuelDraft { step: 1, topic: 5 },
            ClientMsg::DuelAnswer {
                round: 6,
                pick: Pick::Option(3),
            },
            ClientMsg::DuelGesture {
                gesture: Gesture::Wave,
            },
            ClientMsg::LeaveDuel,
        ]
    }

    /// Every duel message of the server but `DuelOver`, with each stage of
    /// a snapshot.
    fn duel_messages_before_the_end() -> Vec<ServerMsg> {
        vec![
            ServerMsg::DuelQueue { waiting: true },
            ServerMsg::DuelFound {
                duel: DuelId(4),
                seconds: 15,
            },
            ServerMsg::DuelStarted {
                duel: DuelId(4),
                you: DuelSide::A,
                opponent: rival(),
                rated: false,
            },
            ServerMsg::DuelDraftState(draft_state()),
            ServerMsg::DuelRound(round_question()),
            ServerMsg::DuelAnswered,
            ServerMsg::DuelRoundOver {
                round: 0,
                yours: Some(RIGHT),
                theirs: None,
                score: SCORE,
            },
            ServerMsg::DuelOpponent { here: false },
            ServerMsg::DuelGesture {
                side: DuelSide::B,
                gesture: Gesture::Dance,
            },
            ServerMsg::DuelRefused {
                reason: DuelRefusal::TooFewTopics,
            },
            snapshot(DuelStage::Draft(draft_state())),
            snapshot(open_round_stage()),
            snapshot(DuelStage::Pause {
                round: 0,
                yours: Some(RIGHT),
                theirs: None,
                seconds: 5,
            }),
        ]
    }

    fn json<T: Serialize>(value: &T) -> serde_json::Value {
        serde_json::to_value(value).unwrap()
    }

    /// The names of all the fields in `value`, however deep.
    // Book ch. 8 (collections): a set keeps each name once, in order.
    fn field_names(value: &serde_json::Value, names: &mut std::collections::BTreeSet<String>) {
        match value {
            serde_json::Value::Object(map) => {
                for (name, inner) in map {
                    names.insert(name.clone());
                    field_names(inner, names);
                }
            }
            serde_json::Value::Array(items) => {
                for item in items {
                    field_names(item, names);
                }
            }
            _ => {}
        }
    }

    fn keys(value: &serde_json::Value) -> Vec<&str> {
        let mut keys: Vec<&str> = value
            .as_object()
            .unwrap()
            .keys()
            .map(String::as_str)
            .collect();
        keys.sort_unstable();
        keys
    }

    #[test]
    fn every_duel_message_round_trips() {
        for msg in duel_client_messages() {
            assert_eq!(decode::<ClientMsg>(&encode(&msg)), Ok(msg));
        }
        let mut server = duel_messages_before_the_end();
        server.push(duel_over());
        for msg in server {
            assert_eq!(decode::<ServerMsg>(&encode(&msg)), Ok(msg));
        }
        for ending in [
            DuelEnding::Won,
            DuelEnding::Lost,
            DuelEnding::Draw,
            DuelEnding::WonByForfeit,
            DuelEnding::LostByForfeit,
            DuelEnding::Cancelled,
        ] {
            let msg = ServerMsg::DuelOver {
                ending,
                score: SCORE,
                missed: Vec::new(),
            };
            assert_eq!(decode::<ServerMsg>(&encode(&msg)), Ok(msg));
        }
        for reason in [
            DuelRefusal::SignInToPlay,
            DuelRefusal::Busy,
            DuelRefusal::InDuel,
            DuelRefusal::TooFewTopics,
            DuelRefusal::NotAvailable,
            DuelRefusal::SlowDown,
            DuelRefusal::Unknown,
        ] {
            let msg = ServerMsg::DuelRefused { reason };
            assert_eq!(decode::<ServerMsg>(&encode(&msg)), Ok(msg));
        }
    }

    #[test]
    fn duel_wire_format() {
        pinned(
            ClientMsg::JoinDuelQueue,
            r#"{"v":2,"msg":{"type":"join_duel_queue"}}"#,
        );
        pinned(
            ClientMsg::AcceptDuel { duel: DuelId(4) },
            r#"{"v":2,"msg":{"type":"accept_duel","duel":4}}"#,
        );
        pinned(
            ClientMsg::DuelDraft { step: 1, topic: 5 },
            r#"{"v":2,"msg":{"type":"duel_draft","step":1,"topic":5}}"#,
        );
        pinned(
            ClientMsg::DuelAnswer {
                round: 6,
                pick: Pick::Option(3),
            },
            r#"{"v":2,"msg":{"type":"duel_answer","round":6,"pick":{"option":3}}}"#,
        );
        pinned(
            ClientMsg::LeaveDuel,
            r#"{"v":2,"msg":{"type":"leave_duel"}}"#,
        );
        pinned(
            ServerMsg::DuelDraftState(draft_state()),
            r#"{"v":2,"msg":{"type":"duel_draft_state","topics":["round-trip-time"],"step":2,"turn":"b","action":"pick","banned":[0,1],"picked":[],"seconds":15}}"#,
        );
        pinned(
            ServerMsg::DuelAnswered,
            r#"{"v":2,"msg":{"type":"duel_answered"}}"#,
        );
        pinned(
            ServerMsg::DuelRoundOver {
                round: 0,
                yours: Some(RIGHT),
                theirs: None,
                score: SCORE,
            },
            r#"{"v":2,"msg":{"type":"duel_round_over","round":0,"yours":{"right":true,"points":150},"theirs":null,"score":{"yours":150,"theirs":0}}}"#,
        );
        pinned(
            ServerMsg::DuelRefused {
                reason: DuelRefusal::NotAvailable,
            },
            r#"{"v":2,"msg":{"type":"duel_refused","reason":{"kind":"not_available"}}}"#,
        );
    }

    /// ADR 020: a client or server from before M6 cannot decode a duel
    /// message, so it drops it (or answers `BadMessage`). Every type has
    /// `duel` in it, which no older message has, so none is mistaken for
    /// one an old peer knows.
    #[test]
    fn peers_without_m6_skip_every_duel_message() {
        #[derive(Debug, Deserialize)]
        #[serde(tag = "type", rename_all = "snake_case")]
        #[allow(dead_code)]
        enum OldServerMsg {
            Gesture { id: PlayerId, gesture: Gesture },
        }
        #[derive(Debug, Deserialize)]
        #[serde(tag = "type", rename_all = "snake_case")]
        #[allow(dead_code)]
        enum OldClientMsg {
            Gesture { gesture: Gesture },
        }
        let mut server = duel_messages_before_the_end();
        server.push(duel_over());
        for msg in server {
            let kind = json(&msg)["type"].as_str().unwrap().to_string();
            assert!(kind.contains("duel"), "{kind}");
            assert!(matches!(
                decode::<OldServerMsg>(&encode(&msg)),
                Err(DecodeError::Malformed)
            ));
        }
        for msg in duel_client_messages() {
            let kind = json(&msg)["type"].as_str().unwrap().to_string();
            assert!(kind.contains("duel"), "{kind}");
            assert!(matches!(
                decode::<OldClientMsg>(&encode(&msg)),
                Err(DecodeError::Malformed)
            ));
        }
        assert_eq!(PROTOCOL_VERSION, 2);
    }

    /// The lists are every field name a duel message may have before the
    /// end. A new one, such as a `why` or the right option, fails here and
    /// has to be judged. The client's names are apart: it sends an `option`
    /// it picked, which the server must never send back.
    #[test]
    fn no_duel_message_has_a_field_that_gives_an_answer_away() {
        let mut names = std::collections::BTreeSet::new();
        for msg in duel_messages_before_the_end() {
            field_names(&json(&msg), &mut names);
        }
        let mut sent = std::collections::BTreeSet::new();
        for msg in duel_client_messages() {
            field_names(&json(&msg), &mut sent);
        }
        let from_client = [
            "duel", "gesture", "option", "pick", "round", "step", "topic", "type",
        ];
        for name in &sent {
            assert!(from_client.contains(&name.as_str()), "new field: {name}");
        }
        let allowed = [
            "action",
            "answered",
            "banned",
            "beard",
            "cap",
            "code",
            "duel",
            "gesture",
            "glasses",
            "hair",
            "hair_color",
            "here",
            "kind",
            "lang",
            "look",
            "name",
            "opponent",
            "opponent_answered",
            "opponent_here",
            "options",
            "picked",
            "points",
            "q",
            "question",
            "rated",
            "reason",
            "right",
            "round",
            "score",
            "seconds",
            "shirt",
            "side",
            "skin",
            "stage",
            "step",
            "theirs",
            "topic",
            "topics",
            "turn",
            "type",
            "view",
            "waiting",
            "you",
            "yours",
        ];
        for name in &names {
            assert!(allowed.contains(&name.as_str()), "new field: {name}");
        }
        // The end adds only the explanations of what was missed.
        let mut at_the_end = std::collections::BTreeSet::new();
        field_names(&json(&duel_over()), &mut at_the_end);
        let added: Vec<&str> = at_the_end
            .iter()
            .map(String::as_str)
            .filter(|name| !allowed.contains(name))
            .collect();
        assert_eq!(added, ["ending", "missed", "why"]);
    }

    #[test]
    fn an_open_round_does_not_say_whether_an_answer_was_right() {
        let msg = json(&snapshot(open_round_stage()));
        assert_eq!(
            keys(&msg),
            [
                "duel",
                "opponent",
                "opponent_here",
                "rated",
                "score",
                "stage",
                "type",
                "you"
            ]
        );
        assert_eq!(
            keys(&msg["stage"]),
            ["answered", "opponent_answered", "question", "stage"]
        );
        assert_eq!(
            keys(&msg["stage"]["question"]),
            ["round", "seconds", "topic", "view"]
        );
        assert_eq!(keys(&json(&ServerMsg::DuelAnswered)), ["type"]);
    }

    #[test]
    fn the_opponent_is_a_name_and_a_look() {
        assert_eq!(keys(&json(&rival())), ["look", "name"]);
    }

    #[test]
    fn a_newer_duel_refusal_reads_as_unknown() {
        let wire =
            r#"{"v":2,"msg":{"type":"duel_refused","reason":{"kind":"from_the_future","secs":9}}}"#;
        assert_eq!(
            decode::<ServerMsg>(wire),
            Ok(ServerMsg::DuelRefused {
                reason: DuelRefusal::Unknown
            })
        );
    }

    #[test]
    fn the_wire_says_sides_steps_and_endings_as_the_rules_do() {
        use duel::{Action, Ending, Side};

        assert_eq!(DuelSide::from(Side::A), DuelSide::A);
        assert_eq!(DuelSide::from(Side::B), DuelSide::B);
        assert_eq!(DraftAction::from(Action::Ban), DraftAction::Ban);
        assert_eq!(DraftAction::from(Action::Pick), DraftAction::Pick);
        for you in [Side::A, Side::B] {
            let them = you.other();
            for (ending, seen) in [
                (Ending::Won(you), DuelEnding::Won),
                (Ending::Won(them), DuelEnding::Lost),
                (Ending::Forfeit { winner: you }, DuelEnding::WonByForfeit),
                (Ending::Forfeit { winner: them }, DuelEnding::LostByForfeit),
                (Ending::Draw, DuelEnding::Draw),
                (Ending::Cancelled, DuelEnding::Cancelled),
            ] {
                assert_eq!(DuelEnding::seen_by(ending, you), seen);
            }
        }
    }

    fn bia() -> PlayerId {
        PlayerId(9)
    }

    fn golem() -> BossId {
        BossId::new("jvm-golem").unwrap()
    }

    /// The right answer to `attack()`: the word to look for in the frames.
    const RIGHT_TECHNIQUE: &str = "warm-up-before-ready";

    fn technique(id: &str) -> BossPick {
        BossPick::Technique(TechniqueId::new(id).unwrap())
    }

    /// A ticket: the attack with the most fields.
    fn attack() -> BossView {
        BossView::Attack {
            id: "cold-start".to_string(),
            format: AttackFormat::Ticket,
            name: "Cold Start".to_string(),
            title: "Slow after each deploy".to_string(),
            text: "INC-1 - SEV-2 - The first calls time out.".to_string(),
            options: [RIGHT_TECHNIQUE, "set-timeouts", "add-an-index"]
                .map(|id| TechniqueId::new(id).unwrap())
                .to_vec(),
            ticket: Some(TicketView {
                id: Some("INC-1".to_string()),
                severity: Some("SEV-2".to_string()),
                body: "The first calls time out.".to_string(),
            }),
        }
    }

    fn group_state() -> BattleState {
        BattleState {
            hp: 75,
            coffees: 2,
            boss_life: 14,
            total: 15,
            phase: 1,
        }
    }

    fn group_sign() -> GroupSign {
        GroupSign {
            group: GroupId(5),
            leader: PlayerId(7),
            boss: golem(),
            players: 2,
            open: true,
        }
    }

    fn group_turn(view: BossView) -> ServerMsg {
        ServerMsg::GroupTurn {
            turn: 3,
            target: bia(),
            seconds: Some(120),
            view,
            n: 2,
            of: 8,
            phase: 1,
            can_help: true,
            lender: None,
        }
    }

    /// A turn with an extra question, which a master lent.
    fn lent_turn() -> ServerMsg {
        ServerMsg::GroupTurn {
            turn: 13,
            target: bia(),
            seconds: Some(120),
            view: BossView::Question {
                id: QuestionId::new("c1-q1").unwrap(),
                view: choice(),
            },
            n: 5,
            of: 7,
            phase: 2,
            can_help: true,
            lender: Some("round-trip-time".to_string()),
        }
    }

    /// A turn with an attack, one with each kind of question, and one with
    /// an extra question.
    fn group_turns() -> Vec<ServerMsg> {
        let questions = [
            QuestionView::Choice {
                q: Some("What does it print?".to_string()),
                options: vec!["1".to_string(), "2".to_string()],
                snippet: Some("print(1)".to_string()),
                lang: Some("java".to_string()),
            },
            QuestionView::Bug {
                q: None,
                code: "a();\nb();".to_string(),
                lang: None,
                nature: Some(Nature::Security),
            },
            QuestionView::Complete {
                q: None,
                code: "let x = ____;".to_string(),
                lang: None,
                options: vec!["1".to_string(), "2".to_string()],
            },
        ];
        // Book ch. 13 (iterators): one turn per view, the attack first.
        std::iter::once(attack())
            .chain(questions.map(|view| BossView::Question {
                id: QuestionId::new("p2-1").unwrap(),
                view,
            }))
            .map(group_turn)
            .chain([lent_turn()])
            .collect()
    }

    fn group_helped() -> ServerMsg {
        ServerMsg::GroupHelped {
            turn: 3,
            by: PlayerId(7),
            removed: technique("set-timeouts"),
            can_help: false,
        }
    }

    fn group_client_messages() -> Vec<ClientMsg> {
        vec![
            ClientMsg::OpenGroup { boss: golem() },
            ClientMsg::JoinGroup { group: GroupId(5) },
            ClientMsg::RemoveFromGroup { player: bia() },
            ClientMsg::StartGroup,
            ClientMsg::GroupAnswer {
                turn: 3,
                pick: technique(RIGHT_TECHNIQUE),
            },
            ClientMsg::GroupHelp { turn: 3 },
            ClientMsg::GroupCoffee,
            ClientMsg::GroupReady { turn: 3 },
            ClientMsg::LeaveGroup,
        ]
    }

    /// Every group message a member can get while an item is still to
    /// answer: all but `GroupResult` and `GroupOver`.
    fn group_messages_before_a_result() -> Vec<ServerMsg> {
        let mut msgs = group_turns();
        msgs.extend([
            ServerMsg::GroupSigns {
                signs: vec![group_sign()],
            },
            ServerMsg::GroupSign { sign: group_sign() },
            ServerMsg::GroupSignGone { group: GroupId(5) },
            ServerMsg::GroupState {
                group: GroupId(5),
                boss: golem(),
                leader: PlayerId(7),
                you: bia(),
                members: vec![GroupMember {
                    id: PlayerId(7),
                    name: "Ana".to_string(),
                    look: ana().look,
                    helps: 1,
                    coffee: true,
                    counted: false,
                }],
                state: Some(group_state()),
            },
            group_helped(),
            ServerMsg::GroupPassed { turn: 3, by: bia() },
            ServerMsg::GroupCoffeeDrunk {
                by: bia(),
                state: group_state(),
            },
            ServerMsg::GroupWaiting {
                turn: 3,
                ready: vec![bia()],
            },
            ServerMsg::GroupRefused {
                reason: GroupRefusal::NotAvailable,
                line: None,
            },
        ]);
        msgs
    }

    fn group_messages_with_a_result() -> Vec<ServerMsg> {
        vec![
            ServerMsg::GroupResult {
                turn: 3,
                by: bia(),
                pick: technique("add-an-index"),
                right: false,
                reveal: technique(RIGHT_TECHNIQUE),
                why: "Warm it up first.".to_string(),
                state: group_state(),
            },
            ServerMsg::GroupOver {
                won: true,
                counted: true,
                state: group_state(),
                receipt: Some(Receipt {
                    kind: ReceiptKind::Boss { boss: golem() },
                    issued_at: 1_700_000_000,
                    mac: "00".to_string(),
                }),
            },
        ]
    }

    fn group_server_messages() -> Vec<ServerMsg> {
        let mut msgs = group_messages_before_a_result();
        msgs.extend(group_messages_with_a_result());
        msgs
    }

    #[test]
    fn every_group_message_round_trips() {
        for msg in group_client_messages() {
            assert_eq!(decode::<ClientMsg>(&encode(&msg)), Ok(msg));
        }
        for msg in group_server_messages() {
            assert_eq!(decode::<ServerMsg>(&encode(&msg)), Ok(msg));
        }
    }

    #[test]
    fn group_wire_format() {
        pinned(
            ClientMsg::JoinGroup { group: GroupId(5) },
            r#"{"v":2,"msg":{"type":"join_group","group":5}}"#,
        );
        pinned(
            ClientMsg::GroupAnswer {
                turn: 3,
                pick: BossPick::Answer(Pick::Option(1)),
            },
            r#"{"v":2,"msg":{"type":"group_answer","turn":3,"pick":{"answer":{"option":1}}}}"#,
        );
        pinned(
            ServerMsg::GroupSign { sign: group_sign() },
            r#"{"v":2,"msg":{"type":"group_sign","sign":{"group":5,"leader":7,"boss":"jvm-golem","players":2,"open":true}}}"#,
        );
        pinned(
            group_helped(),
            r#"{"v":2,"msg":{"type":"group_helped","turn":3,"by":7,"removed":{"technique":"set-timeouts"},"can_help":false}}"#,
        );
        // The last player left has no clock. A question of the boss's own has
        // no `lender`, and a turn without that field decodes.
        pinned(
            ServerMsg::GroupTurn {
                turn: 4,
                target: bia(),
                seconds: None,
                view: BossView::Question {
                    id: QuestionId::new("p2-1").unwrap(),
                    view: choice(),
                },
                n: 1,
                of: 4,
                phase: 2,
                can_help: false,
                lender: None,
            },
            r#"{"v":2,"msg":{"type":"group_turn","turn":4,"target":9,"seconds":null,"view":{"kind":"question","id":"p2-1","view":{"kind":"choice","q":"How many legs?","options":["two","four"]}},"n":1,"of":4,"phase":2,"can_help":false}}"#,
        );
        // Without a receipt or a line, the JSON has no such field.
        pinned(
            ServerMsg::GroupOver {
                won: false,
                counted: false,
                state: group_state(),
                receipt: None,
            },
            r#"{"v":2,"msg":{"type":"group_over","won":false,"counted":false,"state":{"hp":75,"coffees":2,"boss_life":14,"total":15,"phase":1}}}"#,
        );
        pinned(
            ServerMsg::GroupRefused {
                reason: GroupRefusal::Removed,
                line: None,
            },
            r#"{"v":2,"msg":{"type":"group_refused","reason":{"kind":"removed"}}}"#,
        );
        pinned(
            ServerMsg::GroupRefused {
                reason: GroupRefusal::Away,
                line: None,
            },
            r#"{"v":2,"msg":{"type":"group_refused","reason":{"kind":"away"}}}"#,
        );
        pinned(
            ServerMsg::GroupRefused {
                reason: GroupRefusal::Locked {
                    missing: Missing::Masters(vec![master()]),
                },
                line: Some("Not yet.".to_string()),
            },
            r#"{"v":2,"msg":{"type":"group_refused","reason":{"kind":"locked","missing":{"masters":["round-trip-time"]}},"line":"Not yet."}}"#,
        );
    }

    /// The other messages of the lobby (M8 Task 6), as a browser reads them.
    #[test]
    fn group_lobby_wire_format() {
        pinned(
            ClientMsg::OpenGroup { boss: golem() },
            r#"{"v":2,"msg":{"type":"open_group","boss":"jvm-golem"}}"#,
        );
        pinned(
            ClientMsg::RemoveFromGroup { player: bia() },
            r#"{"v":2,"msg":{"type":"remove_from_group","player":9}}"#,
        );
        pinned(
            ClientMsg::StartGroup,
            r#"{"v":2,"msg":{"type":"start_group"}}"#,
        );
        pinned(
            ClientMsg::LeaveGroup,
            r#"{"v":2,"msg":{"type":"leave_group"}}"#,
        );
        pinned(
            ServerMsg::GroupSigns {
                signs: vec![group_sign()],
            },
            r#"{"v":2,"msg":{"type":"group_signs","signs":[{"group":5,"leader":7,"boss":"jvm-golem","players":2,"open":true}]}}"#,
        );
        pinned(
            ServerMsg::GroupSignGone { group: GroupId(5) },
            r#"{"v":2,"msg":{"type":"group_sign_gone","group":5}}"#,
        );
        // Before the fight there is no `state` field.
        pinned(
            ServerMsg::GroupState {
                group: GroupId(5),
                boss: golem(),
                leader: PlayerId(7),
                you: bia(),
                members: vec![GroupMember {
                    id: PlayerId(7),
                    name: "Ana".to_string(),
                    look: ana().look,
                    helps: 2,
                    coffee: true,
                    counted: false,
                }],
                state: None,
            },
            r#"{"v":2,"msg":{"type":"group_state","group":5,"boss":"jvm-golem","leader":7,"you":9,"members":[{"id":7,"name":"Ana","look":{"hair":2,"hair_color":3,"skin":5,"shirt":1,"cap":false,"glasses":true,"beard":false},"helps":2,"coffee":true,"counted":false}]}}"#,
        );
        for (reason, kind) in [
            (GroupRefusal::SignInToPlay, "sign_in_to_play"),
            (
                GroupRefusal::AssessmentUnavailable,
                "assessment_unavailable",
            ),
            (GroupRefusal::NotInArena, "not_in_arena"),
            (GroupRefusal::NotAvailable, "not_available"),
            (GroupRefusal::TooManyGroups, "too_many_groups"),
            (GroupRefusal::NeedTwo, "need_two"),
            (GroupRefusal::NotLeader, "not_leader"),
            (GroupRefusal::NoGroup, "no_group"),
            (GroupRefusal::SlowDown, "slow_down"),
        ] {
            pinned(
                ServerMsg::GroupRefused { reason, line: None },
                &format!(
                    r#"{{"v":2,"msg":{{"type":"group_refused","reason":{{"kind":"{kind}"}}}}}}"#
                ),
            );
        }
    }

    /// The messages of the fight itself (M8 Task 7), as a browser reads them.
    #[test]
    fn group_fight_wire_format() {
        pinned(
            ClientMsg::GroupAnswer {
                turn: 3,
                pick: technique("set-timeouts"),
            },
            r#"{"v":2,"msg":{"type":"group_answer","turn":3,"pick":{"technique":"set-timeouts"}}}"#,
        );
        pinned(
            ClientMsg::GroupAnswer {
                turn: 4,
                pick: BossPick::Answer(Pick::Line(2)),
            },
            r#"{"v":2,"msg":{"type":"group_answer","turn":4,"pick":{"answer":{"line":2}}}}"#,
        );
        pinned(
            ClientMsg::GroupHelp { turn: 3 },
            r#"{"v":2,"msg":{"type":"group_help","turn":3}}"#,
        );
        pinned(
            ClientMsg::GroupCoffee,
            r#"{"v":2,"msg":{"type":"group_coffee"}}"#,
        );
        pinned(
            ClientMsg::GroupReady { turn: 3 },
            r#"{"v":2,"msg":{"type":"group_ready","turn":3}}"#,
        );
        // With a clock, and an attack with every field.
        pinned(
            group_turn(attack()),
            r#"{"v":2,"msg":{"type":"group_turn","turn":3,"target":9,"seconds":120,"view":{"kind":"attack","id":"cold-start","format":"ticket","name":"Cold Start","title":"Slow after each deploy","text":"INC-1 - SEV-2 - The first calls time out.","options":["warm-up-before-ready","set-timeouts","add-an-index"],"ticket":{"id":"INC-1","severity":"SEV-2","body":"The first calls time out."}},"n":2,"of":8,"phase":1,"can_help":true}}"#,
        );
        // An extra question names the master that lent it.
        pinned(
            lent_turn(),
            r#"{"v":2,"msg":{"type":"group_turn","turn":13,"target":9,"seconds":120,"view":{"kind":"question","id":"c1-q1","view":{"kind":"choice","q":"How many legs?","options":["two","four"]}},"n":5,"of":7,"phase":2,"can_help":true,"lender":"round-trip-time"}}"#,
        );
        // A help that took an option by its place.
        pinned(
            ServerMsg::GroupHelped {
                turn: 4,
                by: PlayerId(7),
                removed: BossPick::Answer(Pick::Option(3)),
                can_help: true,
            },
            r#"{"v":2,"msg":{"type":"group_helped","turn":4,"by":7,"removed":{"answer":{"option":3}},"can_help":true}}"#,
        );
        pinned(
            ServerMsg::GroupResult {
                turn: 3,
                by: bia(),
                pick: technique("add-an-index"),
                right: false,
                reveal: technique(RIGHT_TECHNIQUE),
                why: "Warm it up first.".to_string(),
                state: group_state(),
            },
            r#"{"v":2,"msg":{"type":"group_result","turn":3,"by":9,"pick":{"technique":"add-an-index"},"right":false,"reveal":{"technique":"warm-up-before-ready"},"why":"Warm it up first.","state":{"hp":75,"coffees":2,"boss_life":14,"total":15,"phase":1}}}"#,
        );
        pinned(
            ServerMsg::GroupPassed { turn: 3, by: bia() },
            r#"{"v":2,"msg":{"type":"group_passed","turn":3,"by":9}}"#,
        );
        pinned(
            ServerMsg::GroupCoffeeDrunk {
                by: bia(),
                state: group_state(),
            },
            r#"{"v":2,"msg":{"type":"group_coffee_drunk","by":9,"state":{"hp":75,"coffees":2,"boss_life":14,"total":15,"phase":1}}}"#,
        );
        pinned(
            ServerMsg::GroupWaiting {
                turn: 3,
                ready: vec![bia(), PlayerId(7)],
            },
            r#"{"v":2,"msg":{"type":"group_waiting","turn":3,"ready":[9,7]}}"#,
        );
        // A guest's victory that counts carries the signed proof.
        pinned(
            ServerMsg::GroupOver {
                won: true,
                counted: true,
                state: group_state(),
                receipt: Some(Receipt {
                    kind: ReceiptKind::Boss { boss: golem() },
                    issued_at: 1_700_000_000,
                    mac: "00".to_string(),
                }),
            },
            r#"{"v":2,"msg":{"type":"group_over","won":true,"counted":true,"state":{"hp":75,"coffees":2,"boss_life":14,"total":15,"phase":1},"receipt":{"kind":{"type":"boss","boss":"jvm-golem"},"issued_at":1700000000,"mac":"00"}}}"#,
        );
        for (reason, kind) in [
            (GroupRefusal::NotYourTurn, "not_your_turn"),
            (GroupRefusal::CannotHelp, "cannot_help"),
            (GroupRefusal::NoCoffee, "no_coffee"),
            (GroupRefusal::InvalidPick, "invalid_pick"),
            (GroupRefusal::ServerError, "server_error"),
        ] {
            pinned(
                ServerMsg::GroupRefused { reason, line: None },
                &format!(
                    r#"{{"v":2,"msg":{{"type":"group_refused","reason":{{"kind":"{kind}"}}}}}}"#
                ),
            );
        }
    }

    /// ADR 020, as for the duel: a peer from before M8 cannot decode a group
    /// message, so a client drops it and a server answers `BadMessage`. No
    /// older type has `group` in it, so none is taken for a known one.
    #[test]
    fn peers_without_m8_skip_every_group_message() {
        #[derive(Debug, Deserialize)]
        #[serde(tag = "type", rename_all = "snake_case")]
        #[allow(dead_code)]
        enum OldServerMsg {
            BossCoffee { healed: u8, state: BattleState },
        }
        #[derive(Debug, Deserialize)]
        #[serde(tag = "type", rename_all = "snake_case")]
        #[allow(dead_code)]
        enum OldClientMsg {
            BossAnswer { pick: BossPick },
        }
        for msg in group_server_messages() {
            let kind = json(&msg)["type"].as_str().unwrap().to_string();
            assert!(kind.contains("group"), "{kind}");
            assert!(matches!(
                decode::<OldServerMsg>(&encode(&msg)),
                Err(DecodeError::Malformed)
            ));
        }
        for msg in group_client_messages() {
            let kind = json(&msg)["type"].as_str().unwrap().to_string();
            assert!(kind.contains("group"), "{kind}");
            assert!(matches!(
                decode::<OldClientMsg>(&encode(&msg)),
                Err(DecodeError::Malformed)
            ));
        }
        assert_eq!(PROTOCOL_VERSION, 2);
    }

    /// Every field a turn has, however deep, over an attack and each kind of
    /// question. A new one fails here and has to be judged: could it tell
    /// the right answer?
    #[test]
    fn a_group_turn_has_no_field_for_the_right_answer() {
        let mut names = std::collections::BTreeSet::new();
        for turn in group_turns() {
            field_names(&json(&turn), &mut names);
        }
        let names: Vec<&str> = names.iter().map(String::as_str).collect();
        assert_eq!(
            names,
            [
                "body", "can_help", "code", "format", "id", "kind", "lang", "lender", "n", "name",
                "nature", "of", "options", "phase", "q", "seconds", "severity", "snippet",
                "target", "text", "ticket", "title", "turn", "type", "view",
            ]
        );
        // The right technique is there once: among the options.
        let turn = json(&group_turn(attack()));
        assert_eq!(turn.to_string().matches(RIGHT_TECHNIQUE).count(), 1);
        assert_eq!(turn["view"]["options"][0], RIGHT_TECHNIQUE);
    }

    /// A help names one option, the one it took away, and nothing else that
    /// could be an answer.
    #[test]
    fn a_group_help_has_no_field_for_the_right_answer() {
        let helped = json(&group_helped());
        assert_eq!(keys(&helped), ["by", "can_help", "removed", "turn", "type"]);
        assert_eq!(keys(&helped["removed"]), ["technique"]);
    }

    /// What a result adds is in no group message before it.
    #[test]
    fn only_a_group_result_tells_the_answer() {
        let mut names = std::collections::BTreeSet::new();
        for msg in group_messages_before_a_result() {
            field_names(&json(&msg), &mut names);
        }
        for told in ["pick", "right", "reveal", "why"] {
            assert!(!names.contains(told), "{told} before the result");
        }
        assert_eq!(
            keys(&json(&group_messages_with_a_result()[0])),
            [
                "by", "pick", "reveal", "right", "state", "turn", "type", "why"
            ]
        );
    }

    /// In the lobby there is no fight to tell about.
    #[test]
    fn a_group_state_has_the_fight_only_during_one() {
        let group = |state| ServerMsg::GroupState {
            group: GroupId(5),
            boss: golem(),
            leader: PlayerId(7),
            you: bia(),
            members: Vec::new(),
            state,
        };
        let lobby = group(None);
        assert_eq!(
            keys(&json(&lobby)),
            ["boss", "group", "leader", "members", "type", "you"]
        );
        assert_eq!(decode::<ServerMsg>(&encode(&lobby)), Ok(lobby));
        assert_eq!(
            keys(&json(&group(Some(group_state())))),
            ["boss", "group", "leader", "members", "state", "type", "you"]
        );
    }

    #[test]
    fn every_group_refusal_round_trips() {
        for reason in [
            GroupRefusal::Locked {
                missing: Missing::UnknownBoss,
            },
            GroupRefusal::Locked {
                missing: Missing::Bosses(vec![golem()]),
            },
            GroupRefusal::SignInToPlay,
            GroupRefusal::AssessmentUnavailable,
            GroupRefusal::NotInArena,
            GroupRefusal::NotAvailable,
            GroupRefusal::Removed,
            GroupRefusal::TooManyGroups,
            GroupRefusal::NeedTwo,
            GroupRefusal::NotLeader,
            GroupRefusal::NotYourTurn,
            GroupRefusal::CannotHelp,
            GroupRefusal::NoCoffee,
            GroupRefusal::InvalidPick,
            GroupRefusal::NoGroup,
            GroupRefusal::SlowDown,
            GroupRefusal::ServerError,
            GroupRefusal::Away,
            GroupRefusal::Unknown,
        ] {
            let msg = ServerMsg::GroupRefused { reason, line: None };
            assert_eq!(decode::<ServerMsg>(&encode(&msg)), Ok(msg));
        }
    }

    #[test]
    fn a_newer_group_refusal_reads_as_unknown() {
        for reason in [
            r#"{"kind":"from_the_future"}"#,
            r#"{"kind":"from_the_future","secs":9,"missing":{"masters":[]}}"#,
        ] {
            let wire = format!(r#"{{"v":2,"msg":{{"type":"group_refused","reason":{reason}}}}}"#);
            assert_eq!(
                decode::<ServerMsg>(&wire),
                Ok(ServerMsg::GroupRefused {
                    reason: GroupRefusal::Unknown,
                    line: None,
                }),
                "{reason}"
            );
        }
    }

    /// Nothing a client sends in a group is free text: an id or a pick that
    /// is not one does not decode.
    #[test]
    fn forged_group_messages_are_malformed() {
        for msg in [
            r#"{"type":"open_group","boss":"Not An Id"}"#,
            r#"{"type":"join_group","group":-1}"#,
            r#"{"type":"join_group","group":4294967296}"#,
            r#"{"type":"group_answer","turn":3}"#,
            r#"{"type":"group_answer","turn":3,"pick":{"technique":"Not An Id"}}"#,
            r#"{"type":"group_answer","turn":3,"pick":{"answer":{"option":256}}}"#,
            r#"{"type":"group_help"}"#,
        ] {
            let wire = format!(r#"{{"v":2,"msg":{msg}}}"#);
            assert_eq!(
                decode::<ClientMsg>(&wire),
                Err(DecodeError::Malformed),
                "{msg}"
            );
        }
    }

    #[test]
    fn v1_is_mismatch() {
        let wire = r#"{"v":1,"msg":{"type":"ping","nonce":1}}"#;
        assert_eq!(
            decode::<ClientMsg>(wire),
            Err(DecodeError::Version { got: 1 })
        );
    }

    #[test]
    fn wrong_version_is_rejected() {
        let wire = r#"{"v":3,"msg":{"type":"ping","nonce":1}}"#;
        assert_eq!(
            decode::<ClientMsg>(wire),
            Err(DecodeError::Version { got: 3 })
        );
    }

    #[test]
    fn other_version_wins_over_an_unknown_message() {
        // A frame from another version reports `Version` even when its
        // message means nothing to this version.
        let wire = r#"{"v":3,"msg":{"type":"from_the_future","x":[1,2]}}"#;
        assert_eq!(
            decode::<ClientMsg>(wire),
            Err(DecodeError::Version { got: 3 })
        );
    }

    #[test]
    fn frame_without_msg_is_malformed() {
        // The version alone is not a frame, whatever its number.
        assert_eq!(
            decode::<ClientMsg>(r#"{"v":2}"#),
            Err(DecodeError::Malformed)
        );
        assert_eq!(
            decode::<ClientMsg>(r#"{"v":3}"#),
            Err(DecodeError::Malformed)
        );
        let truncated = r#"{"v":3,"msg":{"type":"ping","#;
        assert_eq!(decode::<ClientMsg>(truncated), Err(DecodeError::Malformed));
    }

    #[test]
    fn garbage_is_malformed() {
        assert_eq!(decode::<ClientMsg>("not json"), Err(DecodeError::Malformed));
        let unknown = r#"{"v":2,"msg":{"type":"nope"}}"#;
        assert_eq!(decode::<ClientMsg>(unknown), Err(DecodeError::Malformed));
        // A tile position must be two numbers that fit in a u16.
        let off = r#"{"v":2,"msg":{"type":"move_to","to":{"x":70000,"y":1}}}"#;
        assert_eq!(decode::<ClientMsg>(off), Err(DecodeError::Malformed));
        let negative = r#"{"v":2,"msg":{"type":"step","to":{"x":-1,"y":1},"seq":1}}"#;
        assert_eq!(decode::<ClientMsg>(negative), Err(DecodeError::Malformed));
    }

    /// What a client from before M5 Task 10 makes of the direct message
    /// frames: their `type` is unknown to it, so it drops them, and goes on
    /// reading the ones it knows.
    #[test]
    fn old_client_drops_the_direct_message_frames() {
        #[derive(Debug, Deserialize)]
        #[serde(tag = "type", rename_all = "snake_case")]
        enum OldServerMsg {
            Pong {},
        }
        // Book ch. 9 (Result): an unknown `type` is an ordinary decoding
        // error, not a panic.
        for new in [
            r#"{"type":"direct_unread","conversations":[]}"#,
            r#"{"type":"direct_sent"}"#,
            r#"{"type":"direct_page"}"#,
            r#"{"type":"direct_refused"}"#,
            // M9 Task 26A: an older client keeps the line until it reloads.
            r#"{"type":"message_hidden","place":"direct","msg":9}"#,
        ] {
            assert!(serde_json::from_str::<OldServerMsg>(new).is_err(), "{new}");
        }
        let pong = serde_json::to_string(&ServerMsg::Pong { nonce: 1 }).unwrap();
        assert!(serde_json::from_str::<OldServerMsg>(&pong).is_ok());
    }

    #[test]
    fn message_hidden_wire_format() {
        let hidden = |place| ServerMsg::MessageHidden {
            place,
            msg: MessageId(9),
        };
        pinned(
            hidden(MessagePlace::Chat),
            r#"{"v":2,"msg":{"type":"message_hidden","place":"chat","msg":9}}"#,
        );
        pinned(
            hidden(MessagePlace::Direct),
            r#"{"v":2,"msg":{"type":"message_hidden","place":"direct","msg":9}}"#,
        );
    }

    #[test]
    fn direct_message_wire_format() {
        let handle = || "h1".to_string();
        pinned(
            ClientMsg::SendDirect {
                handle: handle(),
                text: "oi".to_string(),
            },
            r#"{"v":2,"msg":{"type":"send_direct","handle":"h1","text":"oi"}}"#,
        );
        pinned(
            ClientMsg::DirectHistory {
                handle: handle(),
                before: Some(MessageId(9)),
            },
            r#"{"v":2,"msg":{"type":"direct_history","handle":"h1","before":9}}"#,
        );
        pinned(
            ClientMsg::DirectRead {
                handle: handle(),
                upto: MessageId(9),
            },
            r#"{"v":2,"msg":{"type":"direct_read","handle":"h1","upto":9}}"#,
        );
        pinned(
            ClientMsg::ReportDirect {
                handle: handle(),
                msg: MessageId(9),
                category: Some(ReportCategory::Hate),
                details: None,
                also_mute: true,
            },
            r#"{"v":2,"msg":{"type":"report_direct","handle":"h1","msg":9,"category":"hate","details":null,"also_mute":true}}"#,
        );
        let message = || DirectMessage {
            id: MessageId(9),
            mine: true,
            text: "oi".to_string(),
            at: 5,
        };
        pinned(
            ServerMsg::DirectUnread {
                conversations: vec![DirectUnread {
                    handle: handle(),
                    unread: 2,
                    last: MessageId(9),
                }],
            },
            r#"{"v":2,"msg":{"type":"direct_unread","conversations":[{"handle":"h1","unread":2,"last":9}]}}"#,
        );
        pinned(
            ServerMsg::DirectSent {
                handle: handle(),
                message: message(),
            },
            r#"{"v":2,"msg":{"type":"direct_sent","handle":"h1","message":{"id":9,"mine":true,"text":"oi","at":5}}}"#,
        );
        pinned(
            ServerMsg::DirectPage {
                handle: handle(),
                before: None,
                messages: vec![message()],
                more: false,
            },
            r#"{"v":2,"msg":{"type":"direct_page","handle":"h1","before":null,"messages":[{"id":9,"mine":true,"text":"oi","at":5}],"more":false}}"#,
        );
        pinned(
            ServerMsg::DirectRefused {
                handle: handle(),
                reason: DirectRefusal::Chat {
                    why: ChatRefusal::Invalid,
                },
            },
            r#"{"v":2,"msg":{"type":"direct_refused","handle":"h1","reason":{"type":"chat","why":{"kind":"invalid"}}}}"#,
        );
    }
}
