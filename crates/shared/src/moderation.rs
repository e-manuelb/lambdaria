//! Moderation rules and shapes (M9): who may give which sanction and for
//! how long, what a moderator's message may hold, and the JSON of the
//! moderation panel.
//!
//! The rules are here so the panel's buttons and the server's check read
//! the same ones. No answer carries a login, a GitHub id or an account id:
//! a moderator works with report and sanction ids, and display names. The
//! one shape with a login is a request, [`AppointRequest`].
//!
//! Times are unix seconds.

use std::fmt;

use serde::{Deserialize, Serialize};

use crate::content::{IslandRef, MasterId};
use crate::lang::Lang;
use crate::protocol::{RoomKind, RoomName};
use crate::text::clean_line;

/// What an account may do in moderation. A player has no role at all
/// (`Option<Role>`), so there is no variant for one.
// Book ch. 10 (deriving traits): `derive` writes the usual implementations.
// `Copy` suits a small value with no data to own, and `Eq` lets the tests
// compare two of them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Role {
    Moderator,
    Owner,
}

/// What a sanction takes away. On the wire and in the database it is its
/// stable id.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SanctionKind {
    /// Cannot write in the chat; the rest of the game stays open.
    ChatMute,
    /// Cannot play with the account.
    Ban,
}

impl SanctionKind {
    /// Every kind.
    pub const ALL: [SanctionKind; 2] = [SanctionKind::ChatMute, SanctionKind::Ban];

    /// The stable id, as on the wire and in the database.
    pub fn id(self) -> &'static str {
        match self {
            SanctionKind::ChatMute => "chat_mute",
            SanctionKind::Ban => "ban",
        }
    }

    /// The kind with exactly this id, or `None` for any other text.
    pub fn from_id(id: &str) -> Option<SanctionKind> {
        SanctionKind::ALL.into_iter().find(|kind| kind.id() == id)
    }
}

/// What a report is about. It is also the rule a sanction names: one list,
/// so a report and its sanction speak of the same things. On the wire and
/// in the database it is its stable id.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
// Derived alone, serde would also read a variant from a map with one entry,
// `{"spam":null}`. `try_from` makes it read a `String` first and hand it to
// the `TryFrom` below, so anything but a string is refused. Writing is still
// derived, and gives the same ids as `id`.
#[serde(rename_all = "snake_case", try_from = "String")]
pub enum ReportCategory {
    Harassment,
    Hate,
    Sexual,
    /// A child at risk.
    ChildSafety,
    /// Someone's personal data, such as an address or a phone number.
    PersonalInfo,
    Spam,
    /// The display name itself.
    Name,
    Other,
}

impl ReportCategory {
    /// Every category.
    pub const ALL: [ReportCategory; 8] = [
        ReportCategory::Harassment,
        ReportCategory::Hate,
        ReportCategory::Sexual,
        ReportCategory::ChildSafety,
        ReportCategory::PersonalInfo,
        ReportCategory::Spam,
        ReportCategory::Name,
        ReportCategory::Other,
    ];

    /// The stable id, as on the wire and in the database.
    // Book ch. 6 (match): the match must cover every variant, so a new
    // category does not compile until it has an id here.
    pub fn id(self) -> &'static str {
        match self {
            ReportCategory::Harassment => "harassment",
            ReportCategory::Hate => "hate",
            ReportCategory::Sexual => "sexual",
            ReportCategory::ChildSafety => "child_safety",
            ReportCategory::PersonalInfo => "personal_info",
            ReportCategory::Spam => "spam",
            ReportCategory::Name => "name",
            ReportCategory::Other => "other",
        }
    }

    /// The category with exactly this id, or `None` for any other text.
    pub fn from_id(id: &str) -> Option<ReportCategory> {
        ReportCategory::ALL
            .into_iter()
            .find(|category| category.id() == id)
    }
}

/// The text is not the id of any [`ReportCategory`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UnknownCategory;

impl fmt::Display for UnknownCategory {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "unknown report category")
    }
}

impl std::error::Error for UnknownCategory {}

// Book ch. 10 (traits): `TryFrom` is the standard trait for a conversion
// that can fail; serde calls it through `try_from` above.
impl TryFrom<String> for ReportCategory {
    type Error = UnknownCategory;

    fn try_from(id: String) -> Result<ReportCategory, UnknownCategory> {
        // Book ch. 9 (`Result`): `ok_or` turns "none found" into an error.
        ReportCategory::from_id(&id).ok_or(UnknownCategory)
    }
}

/// How long a sanction lasts. A closed list: nobody types a number, and
/// nothing lasts forever.
// `Hours24` and `Day1` last the same on purpose. The first is a mute's
// length and the second a ban's, so `lengths` can offer one without the
// other, and changing the ban's shortest length later leaves the mute's
// alone.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SanctionLength {
    Hour1,
    Hours24,
    Day1,
    Days7,
    Days30,
    /// 365 days.
    Year1,
}

impl SanctionLength {
    /// The length in seconds.
    pub fn as_secs(self) -> u64 {
        const HOUR: u64 = 60 * 60;
        const DAY: u64 = 24 * HOUR;
        match self {
            SanctionLength::Hour1 => HOUR,
            SanctionLength::Hours24 => 24 * HOUR,
            SanctionLength::Day1 => DAY,
            SanctionLength::Days7 => 7 * DAY,
            SanctionLength::Days30 => 30 * DAY,
            SanctionLength::Year1 => 365 * DAY,
        }
    }
}

/// The lengths `role` may give a sanction of this kind, shortest first.
/// The only list there is: [`may_sanction`] reads it too.
// Book ch. 6 (matching a tuple): both values are matched at once, and the
// compiler checks that every pair of kind and role has an answer.
pub fn lengths(kind: SanctionKind, role: Role) -> &'static [SanctionLength] {
    use SanctionLength::*;

    match (kind, role) {
        (SanctionKind::ChatMute, Role::Moderator | Role::Owner) => &[Hour1, Hours24, Days7],
        (SanctionKind::Ban, Role::Moderator) => &[Day1, Days7, Days30],
        (SanctionKind::Ban, Role::Owner) => &[Day1, Days7, Days30, Year1],
    }
}

/// Whether `role` may give a sanction of this kind and length.
pub fn may_sanction(role: Role, kind: SanctionKind, length: SanctionLength) -> bool {
    lengths(kind, role).contains(&length)
}

/// How many days back [`ReportDetail::reporter_dismissed`] counts. The server
/// keeps a dismissed report that long, and the panel says the number.
pub const DISMISSED_REPORT_DAYS: u32 = 30;

/// How many reports one page of the queue has. The server sends no more, and
/// the panel takes a page with fewer for the last one.
pub const REPORTS_PAGE: usize = 30;

/// The same for the history.
pub const HISTORY_PAGE: usize = 30;

/// The longest moderator's message, counted in `char`s, like report details.
pub const MAX_MOD_MESSAGE_CHARS: usize = 300;

/// What a moderator tells the player with a decision: cleaned as a chat
/// message is, and 1 to [`MAX_MOD_MESSAGE_CHARS`] characters.
// Book ch. 5 (the newtype pattern): the field is private and `parse` is the
// only way in, so any `ModMessage` in the code is known to be clean.
// `try_from = "String"` keeps that true for JSON: serde reads a `String` and
// passes it through `TryFrom` below, instead of filling the field itself.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct ModMessage(String);

/// Why a text is not a valid moderator's message.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModMessageError {
    /// Nothing left once cleaned. Unlike report details, the message is
    /// required: the player is always told why.
    Empty,
    /// More than [`MAX_MOD_MESSAGE_CHARS`] characters once cleaned.
    TooLong,
}

impl fmt::Display for ModMessageError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ModMessageError::Empty => write!(f, "the moderator's message is empty"),
            ModMessageError::TooLong => write!(
                f,
                "the moderator's message is over {MAX_MOD_MESSAGE_CHARS} characters"
            ),
        }
    }
}

impl std::error::Error for ModMessageError {}

impl ModMessage {
    /// Cleans `raw` as a chat message is cleaned and checks its length.
    pub fn parse(raw: &str) -> Result<ModMessage, ModMessageError> {
        let text = clean_line(raw);
        match text.chars().count() {
            0 => Err(ModMessageError::Empty),
            n if n > MAX_MOD_MESSAGE_CHARS => Err(ModMessageError::TooLong),
            _ => Ok(ModMessage(text)),
        }
    }

    /// The cleaned text.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl TryFrom<String> for ModMessage {
    type Error = ModMessageError;

    fn try_from(raw: String) -> Result<ModMessage, ModMessageError> {
        ModMessage::parse(&raw)
    }
}

impl From<ModMessage> for String {
    fn from(message: ModMessage) -> String {
        message.0
    }
}

/// The longest appeal, counted in `char`s, like a moderator's message.
pub const MAX_APPEAL_CHARS: usize = 500;

/// What a player writes to appeal a sanction: cleaned as a chat message is,
/// and 1 to [`MAX_APPEAL_CHARS`] characters. No word is masked: whoever
/// decides reads what was written.
// Book ch. 5 (the newtype pattern): as in `ModMessage`, `parse` is the only
// way in. With a type of its own, an appeal cannot be passed where a
// moderator's message is expected, although both are text inside.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct AppealText(String);

/// Why a text is not a valid appeal.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppealTextError {
    /// Nothing left once cleaned.
    Empty,
    /// More than [`MAX_APPEAL_CHARS`] characters once cleaned.
    TooLong,
}

impl fmt::Display for AppealTextError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AppealTextError::Empty => write!(f, "the appeal is empty"),
            AppealTextError::TooLong => {
                write!(f, "the appeal is over {MAX_APPEAL_CHARS} characters")
            }
        }
    }
}

impl std::error::Error for AppealTextError {}

impl AppealText {
    /// Cleans `raw` as a chat message is cleaned and checks its length.
    // Book ch. 9 (errors as values): a bad text is an expected answer, so it
    // is an `Err` the caller must look at, not a panic.
    pub fn parse(raw: &str) -> Result<AppealText, AppealTextError> {
        let text = clean_line(raw);
        match text.chars().count() {
            0 => Err(AppealTextError::Empty),
            n if n > MAX_APPEAL_CHARS => Err(AppealTextError::TooLong),
            _ => Ok(AppealText(text)),
        }
    }

    /// The cleaned text.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

// Written by hand, where a derived one would print the text: it must not
// reach a log, not even by mistake.
impl fmt::Debug for AppealText {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("AppealText").finish_non_exhaustive()
    }
}

impl TryFrom<String> for AppealText {
    type Error = AppealTextError;

    fn try_from(raw: String) -> Result<AppealText, AppealTextError> {
        AppealText::parse(&raw)
    }
}

impl From<AppealText> for String {
    fn from(text: AppealText) -> String {
        text.0
    }
}

/// What a moderator decides about a report.
// Book ch. 6 (enums): each decision carries only its own data, so a
// dismissal cannot have a length and a sanction cannot lack one.
// The tag is `"type"`, not `"kind"` as in the chat's enums: `Sanction` has
// a field called `kind`, and the two would share one JSON key.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Decision {
    /// Nothing to do.
    Dismiss,
    /// The display name breaks the rules: the player must pick another.
    ResetName { message: ModMessage },
    /// Mute or ban the reported player.
    Sanction {
        kind: SanctionKind,
        length: SanctionLength,
        rule: ReportCategory,
        message: ModMessage,
    },
}

/// Where a report was made.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ReportPlace {
    /// A room of the game.
    Room { name: RoomName },
    /// A direct conversation between two friends (M5, ADR 059).
    Direct,
    /// The chat of a master's lesson in one language (M7, "lesson circle").
    // A new variant goes after the older ones. `Other` still has to be the
    // last one: serde demands it of the variant marked `other`.
    Lesson { master: MasterId, lang: Lang },
    /// A place this version does not know.
    // `serde(other)`: an unknown `"type"` reads as this variant, so an old
    // tab can still show a report made in a place added later. This covers
    // the tag only: a `Room` whose room kind or language is unknown still
    // fails to decode, as everywhere else a `RoomName` is sent.
    #[serde(other)]
    Other,
}

impl ReportPlace {
    /// What a report of a direct message stores in place of a room key.
    pub const DIRECT_KEY: &'static str = "direct";

    /// The place a stored room key names, such as `plaza:pt:1`,
    /// `study:en:2` or `island:java/jvm:pt:1`, or a lesson's chat, such as
    /// `lesson:paper-boats:en:1:00ff00ff00ff00ff`. Any other text is
    /// [`ReportPlace::Other`], never an error: a report must stay readable
    /// even when its place is not.
    pub fn from_key(key: &str) -> ReportPlace {
        if key == ReportPlace::DIRECT_KEY {
            return ReportPlace::Direct;
        }
        // Book ch. 6 (`Option`): `or_else` tries the second reading only if
        // the first one found nothing.
        room_from_key(key)
            .map(|name| ReportPlace::Room { name })
            .or_else(|| lesson_from_key(key))
            .unwrap_or(ReportPlace::Other)
    }
}

/// The lesson chat a stored key names, or `None` if it is not exactly one:
/// `lesson:<master>:<lang>:<n>:<16 hex digits>`, as the server writes it.
/// The number and the last part tell one circle from another, and the panel
/// shows neither.
fn lesson_from_key(key: &str) -> Option<ReportPlace> {
    let parts: Vec<&str> = key.split(':').collect();
    // Book ch. 6 (`let...else`): leaves early unless the pattern matches.
    let ["lesson", master, lang, n, instance] = parts.as_slice() else {
        return None;
    };
    room_number(n)?;
    let hex = |byte: u8| matches!(byte, b'0'..=b'9' | b'a'..=b'f');
    if instance.len() != 16 || !instance.bytes().all(hex) {
        return None;
    }
    Some(ReportPlace::Lesson {
        master: MasterId::new(*master).ok()?,
        lang: Lang::from_tag(lang)?,
    })
}

/// The room a stored key names, or `None` if it is not exactly a room's key.
fn room_from_key(key: &str) -> Option<RoomName> {
    let parts: Vec<&str> = key.split(':').collect();
    // Book ch. 19 (slice patterns): a slice pattern checks the number of
    // parts and names them in one go. Only the island and the arena have
    // four, with the island second.
    let (kind, place, lang, n) = match parts.as_slice() {
        ["plaza", lang, n] => (RoomKind::Plaza, None, lang, n),
        ["study", lang, n] => (RoomKind::StudyRoom, None, lang, n),
        ["duel_arena", lang, n] => (RoomKind::DuelArena, None, lang, n),
        ["island", place, lang, n] => (RoomKind::Island, Some(place), lang, n),
        ["arena", place, lang, n] => (RoomKind::Arena, Some(place), lang, n),
        _ => return None,
    };
    let place = match place {
        // Book ch. 9 (`?` on an `Option`): `ok()` turns the error into
        // `None`, and `?` returns it from the function.
        Some(island) => Some(IslandRef::try_from(island.to_string()).ok()?),
        None => None,
    };
    Some(RoomName {
        key: kind,
        n: room_number(n)?,
        lang: Lang::from_tag(lang)?,
        place,
    })
}

/// A room number, from 1, written the one way a key writes it. `parse`
/// alone would also take `"+1"` and `"01"`.
fn room_number(text: &str) -> Option<u32> {
    let n: u32 = text.parse().ok()?;
    (n > 0 && n.to_string() == text).then_some(n)
}

/// Where a report stands. On the wire and in the database it is its
/// stable id.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ReportStatus {
    /// Waiting for a decision.
    Open,
    /// Decided: nothing to do.
    Dismissed,
    /// Decided: a sanction or a name reset.
    Acted,
}

impl ReportStatus {
    /// Every status.
    pub const ALL: [ReportStatus; 3] = [
        ReportStatus::Open,
        ReportStatus::Dismissed,
        ReportStatus::Acted,
    ];

    /// The stable id, as on the wire and in the database.
    pub fn id(self) -> &'static str {
        match self {
            ReportStatus::Open => "open",
            ReportStatus::Dismissed => "dismissed",
            ReportStatus::Acted => "acted",
        }
    }

    /// The status with exactly this id, or `None` for any other text.
    pub fn from_id(id: &str) -> Option<ReportStatus> {
        ReportStatus::ALL
            .into_iter()
            .find(|status| status.id() == id)
    }
}

/// One report in the queue. It has no text and no name: those are only in
/// [`ReportDetail`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReportSummary {
    pub id: i64,
    /// `None` for a report made without one, and then left out of the
    /// JSON, like every optional field below.
    // Book ch. 6 (Option): the type says the value may be missing, so the
    // code that shows it must handle both cases.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub category: Option<ReportCategory>,
    pub reported_at: u64,
    pub place: ReportPlace,
}

/// One line of the owner's list of held reports. It says nothing about their
/// content, which is encrypted: opening one shows it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HeldSummary {
    pub id: i64,
    pub reported_at: u64,
    pub held_at: u64,
    pub status: ReportStatus,
    /// Whether the report would be deleted if it were released now, by the
    /// release itself or by the next purge: its period is over, or its
    /// reporter's account is gone.
    pub release_deletes: bool,
}

/// One report, with all a moderator needs to decide it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReportDetail {
    pub id: i64,
    /// `None` for a report made without one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub category: Option<ReportCategory>,
    pub reported_at: u64,
    pub place: ReportPlace,
    /// What the reporter wrote, if anything.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub details: Option<String>,
    pub status: ReportStatus,
    /// Whether the report is kept past its usual deletion.
    pub held: bool,
    /// What became of the reported message, in the chat. `None` for a report
    /// made from the player's card, and from a server older than ADR 066.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub message: Option<MessageState>,
    /// The copied chat messages, oldest first.
    pub context: Vec<ContextLineView>,
    /// The reported player, or `None` when the account is gone.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reported: Option<ReportedPlayer>,
    /// The reported player's name on the day the report was held: it stays
    /// when `reported` is gone. Only a held report has it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub held_name: Option<String>,
    pub reporter_name: String,
    /// How many of the reporter's reports were dismissed in the last
    /// [`DISMISSED_REPORT_DAYS`], so abuse of reporting is visible.
    pub reporter_dismissed: u32,
}

/// What became of a reported message. The copy in the report is there in every
/// case.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MessageState {
    /// It is where it was sent.
    Shown,
    /// A moderator hid it: only its author still reads it.
    Hidden,
    /// It was erased, by its period or with its author's account.
    Gone,
}

/// One chat message in a report's context.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ContextLineView {
    /// The sender's display name.
    pub sender: String,
    pub text: String,
    pub at: u64,
    /// Whether this is the reported message itself.
    pub reported: bool,
}

/// The reported player, as a moderator sees them.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReportedPlayer {
    /// The current display name.
    pub name: String,
    /// The account's age in whole days.
    pub account_days: u32,
    /// The player's past sanctions.
    pub sanctions: Vec<SanctionView>,
}

/// A sanction, as a moderator sees it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SanctionView {
    pub id: i64,
    pub kind: SanctionKind,
    pub rule: ReportCategory,
    pub starts_at: u64,
    pub ends_at: u64,
    /// When it was lifted before its end, if it was.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lifted_at: Option<u64>,
}

/// A sanction, as the sanctioned player reads it. It never says who decided
/// it or that a report led to it, which protects both.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OwnSanction {
    /// Names the sanction in an [`AppealRequest`].
    pub id: i64,
    pub kind: SanctionKind,
    pub rule: ReportCategory,
    /// The moderator's message.
    pub message: String,
    pub ends_at: u64,
}

/// What was done, in the moderation history. On the wire and in the
/// database it is its stable id.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ModAction {
    /// Opened a report.
    Viewed,
    /// Dismissed a report.
    Dismissed,
    /// Reset a display name.
    NameReset,
    /// Gave a sanction.
    Sanctioned,
    /// Lifted a sanction before its end.
    Lifted,
    ModeratorAdded,
    ModeratorRemoved,
    /// Answered an appeal.
    AppealDecided,
    /// Kept a report past its usual deletion.
    Held,
    /// Ended a hold.
    Released,
    /// Hid a reported message.
    MessageHidden,
}

impl ModAction {
    /// Every action.
    pub const ALL: [ModAction; 11] = [
        ModAction::Viewed,
        ModAction::Dismissed,
        ModAction::NameReset,
        ModAction::Sanctioned,
        ModAction::Lifted,
        ModAction::ModeratorAdded,
        ModAction::ModeratorRemoved,
        ModAction::AppealDecided,
        ModAction::Held,
        ModAction::Released,
        ModAction::MessageHidden,
    ];

    /// The stable id, as on the wire and in the database.
    pub fn id(self) -> &'static str {
        match self {
            ModAction::Viewed => "viewed",
            ModAction::Dismissed => "dismissed",
            ModAction::NameReset => "name_reset",
            ModAction::Sanctioned => "sanctioned",
            ModAction::Lifted => "lifted",
            ModAction::ModeratorAdded => "moderator_added",
            ModAction::ModeratorRemoved => "moderator_removed",
            ModAction::AppealDecided => "appeal_decided",
            ModAction::Held => "held",
            ModAction::Released => "released",
            ModAction::MessageHidden => "message_hidden",
        }
    }

    /// The action with exactly this id, or `None` for any other text.
    pub fn from_id(id: &str) -> Option<ModAction> {
        ModAction::ALL.into_iter().find(|action| action.id() == id)
    }
}

/// One line of the moderation history.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HistoryEntry {
    pub id: i64,
    pub at: u64,
    pub action: ModAction,
    /// The display name of who did it, or `None` when the account was
    /// deleted.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub actor: Option<String>,
    /// The display name of whom it was done to, or `None` when the account
    /// was deleted.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub target: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub report_id: Option<i64>,
    /// The sanction given or lifted, if any.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sanction: Option<SanctionView>,
}

/// One moderator, as the owner's list shows them.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ModeratorView {
    /// The random name of the appointment, for removing it. A moderator who
    /// is appointed again gets a new one.
    pub handle: String,
    /// The display name.
    pub name: String,
    pub appointed_at: u64,
}

/// What the owner sends to appoint a moderator.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AppointRequest {
    /// The GitHub login, in any case.
    pub login: String,
    /// Without it nothing is stored: the answer only says whom the login
    /// names, for the owner to check.
    #[serde(default)]
    pub confirm: bool,
}

// Written by hand, where a derived one would print the login: it must not
// reach a log, not even by mistake.
impl fmt::Debug for AppointRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("AppointRequest")
            .field("confirm", &self.confirm)
            .finish_non_exhaustive()
    }
}

/// The answer to an [`AppointRequest`] that was not refused.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Appointment {
    /// The display name of the account the login names.
    pub name: String,
    /// Whether the account is a moderator now; `false` without `confirm`.
    pub stored: bool,
}

/// What the owner decided about an appeal. On the wire and in the database
/// it is its stable id.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AppealOutcome {
    /// The sanction goes on.
    Kept,
    /// The sanction ended with the decision.
    Lifted,
}

impl AppealOutcome {
    /// Every outcome.
    pub const ALL: [AppealOutcome; 2] = [AppealOutcome::Kept, AppealOutcome::Lifted];

    /// The stable id, as on the wire and in the database.
    pub fn id(self) -> &'static str {
        match self {
            AppealOutcome::Kept => "kept",
            AppealOutcome::Lifted => "lifted",
        }
    }

    /// The outcome with exactly this id, or `None` for any other text.
    pub fn from_id(id: &str) -> Option<AppealOutcome> {
        AppealOutcome::ALL
            .into_iter()
            .find(|outcome| outcome.id() == id)
    }
}

/// What a player sends to appeal a sanction of theirs, once per sanction.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AppealRequest {
    /// The [`OwnSanction::id`]. The kind alone would not do: a sanction
    /// replaced meanwhile would be appealed in place of the one the player
    /// read about.
    pub sanction: i64,
    pub text: AppealText,
}

// By hand, as for `AppealText`: neither the text nor the id may be printed.
impl fmt::Debug for AppealRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("AppealRequest").finish_non_exhaustive()
    }
}

/// An appeal, as the player who sent it reads it. It has no id of its own:
/// it is named by its sanction. It never says who decided it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OwnAppeal {
    /// The sanction it is about.
    pub sanction: i64,
    pub kind: SanctionKind,
    pub sent_at: u64,
    /// `None` while it waits.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub outcome: Option<AppealOutcome>,
}

/// One appeal that waits, as the owner reads it.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AppealEntry {
    /// The sanction's id, which also names the appeal.
    pub id: i64,
    /// The player's display name.
    pub name: String,
    pub sent_at: u64,
    /// What the player wrote.
    pub text: String,
    pub sanction: SanctionView,
    /// What the player was told with the sanction.
    pub message: String,
    /// The report that led to the sanction, if there was one and it is
    /// still stored.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub report_id: Option<i64>,
}

// By hand: it holds the text, a name and the message.
impl fmt::Debug for AppealEntry {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("AppealEntry").finish_non_exhaustive()
    }
}

/// What the owner sends to decide an appeal.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AppealDecision {
    pub outcome: AppealOutcome,
}

/// What a reporter's list tells about a report of theirs. Which sanction it
/// was is not theirs to know.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ReportOutcome {
    /// Waiting for a decision.
    Open,
    /// Something was done.
    Acted,
    /// Nothing was done. Also every report whose reported account is gone,
    /// even one that was `Acted` before.
    NotActed,
}

impl ReportOutcome {
    /// Every outcome.
    pub const ALL: [ReportOutcome; 3] = [
        ReportOutcome::Open,
        ReportOutcome::Acted,
        ReportOutcome::NotActed,
    ];

    /// The stable id, as on the wire.
    pub fn id(self) -> &'static str {
        match self {
            ReportOutcome::Open => "open",
            ReportOutcome::Acted => "acted",
            ReportOutcome::NotActed => "not_acted",
        }
    }

    /// The outcome with exactly this id, or `None` for any other text.
    pub fn from_id(id: &str) -> Option<ReportOutcome> {
        ReportOutcome::ALL
            .into_iter()
            .find(|outcome| outcome.id() == id)
    }
}

/// The most reports a player's own list has, and the most ids one
/// [`SeenRequest`] may name.
pub const MAX_OWN_REPORTS: usize = 100;

/// A report, as the player who made it reads it. It never names whom it was
/// about.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OwnReport {
    pub id: i64,
    /// What the reporter chose. `None` for a report made without one, and
    /// from a server that does not send it yet.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub category: Option<ReportCategory>,
    pub reported_at: u64,
    pub place: ReportPlace,
    /// What the reporter wrote, if anything.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub details: Option<String>,
    pub outcome: ReportOutcome,
    /// Whether the reporter has not seen this answer yet: the reports that
    /// `/me` counts as news. Never true for an open one.
    // Without `default`, a list from a server that does not send it yet
    // would not read at all.
    #[serde(default)]
    pub new: bool,
}

/// What a player sends once their list showed the outcomes of these reports.
// The ids, and not a bare "I saw the list": that would also clear an answer
// that arrived after the list was read, which nobody saw.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SeenRequest {
    /// At most [`MAX_OWN_REPORTS`].
    pub ids: Vec<i64>,
}

/// The most question reports one page of the panel reads
/// (`GET /mod/questions`). Closing some brings the next ones.
pub const QUESTION_REPORTS_PAGE: usize = 200;

/// What a player says is wrong with a question (ADR 050). On the wire and
/// in the database it is its stable id.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
// `try_from` as for `ReportCategory`: only a string is read.
#[serde(rename_all = "snake_case", try_from = "String")]
pub enum QuestionCategory {
    /// The option marked as right is not, or another one is right too.
    WrongAnswer,
    Unclear,
    Typo,
    Other,
}

impl QuestionCategory {
    /// Every category.
    pub const ALL: [QuestionCategory; 4] = [
        QuestionCategory::WrongAnswer,
        QuestionCategory::Unclear,
        QuestionCategory::Typo,
        QuestionCategory::Other,
    ];

    /// The stable id, as on the wire and in the database.
    pub fn id(self) -> &'static str {
        match self {
            QuestionCategory::WrongAnswer => "wrong_answer",
            QuestionCategory::Unclear => "unclear",
            QuestionCategory::Typo => "typo",
            QuestionCategory::Other => "other",
        }
    }

    /// The category with exactly this id, or `None` for any other text.
    pub fn from_id(id: &str) -> Option<QuestionCategory> {
        QuestionCategory::ALL
            .into_iter()
            .find(|category| category.id() == id)
    }
}

impl TryFrom<String> for QuestionCategory {
    type Error = UnknownCategory;

    fn try_from(id: String) -> Result<QuestionCategory, UnknownCategory> {
        QuestionCategory::from_id(&id).ok_or(UnknownCategory)
    }
}

/// Where a reported question was answered (ADR 050). On the wire and in the
/// database it is its stable id.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", try_from = "String")]
pub enum QuestionPlace {
    Chapter,
    /// The spaced review of a master.
    Review,
    /// The second phase of a boss.
    Boss,
}

impl QuestionPlace {
    /// Every place.
    pub const ALL: [QuestionPlace; 3] = [
        QuestionPlace::Chapter,
        QuestionPlace::Review,
        QuestionPlace::Boss,
    ];

    /// The stable id, as on the wire and in the database.
    pub fn id(self) -> &'static str {
        match self {
            QuestionPlace::Chapter => "chapter",
            QuestionPlace::Review => "review",
            QuestionPlace::Boss => "boss",
        }
    }

    /// The place with exactly this id, or `None` for any other text.
    pub fn from_id(id: &str) -> Option<QuestionPlace> {
        QuestionPlace::ALL
            .into_iter()
            .find(|place| place.id() == id)
    }
}

/// The text is not the id of any [`QuestionPlace`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UnknownQuestionPlace;

impl fmt::Display for UnknownQuestionPlace {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "unknown question place")
    }
}

impl std::error::Error for UnknownQuestionPlace {}

impl TryFrom<String> for QuestionPlace {
    type Error = UnknownQuestionPlace;

    fn try_from(id: String) -> Result<QuestionPlace, UnknownQuestionPlace> {
        QuestionPlace::from_id(&id).ok_or(UnknownQuestionPlace)
    }
}

/// What a moderator reads about the reported questions
/// (`GET /mod/questions`): the open reports, grouped by question.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct QuestionReports {
    /// The group with the oldest report first.
    pub groups: Vec<QuestionGroup>,
    /// Whether there are more open reports than the page reads
    /// ([`QUESTION_REPORTS_PAGE`]). Then a group may have more of them too,
    /// and closing it closes those as well.
    pub more: bool,
}

/// The open reports of one question, in one language and one variant.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct QuestionGroup {
    /// The master, or the boss, that asked it.
    pub source: String,
    pub question: String,
    /// The track of the variant shown; `None` for the original question.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub variant: Option<String>,
    /// The language of the text shown.
    pub lang: Lang,
    /// How many open reports the question has, in this variant and language.
    /// More than `reports` holds when the page cut the group.
    pub open: u32,
    /// Oldest first, never empty.
    pub reports: Vec<QuestionReportView>,
}

/// One report of a question. It never says who sent it, nor what they
/// answered: the server did not store the answer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct QuestionReportView {
    /// What `POST /mod/questions/{id}/close` takes. Any id of a group closes
    /// the whole group.
    pub id: i64,
    pub place: QuestionPlace,
    pub category: QuestionCategory,
    pub reported_at: u64,
    /// What the player wrote, if anything.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    /// Whether the questions served now are the ones it was sent about. When
    /// `false`, the question may have been corrected since.
    pub same_version: bool,
}

#[cfg(test)]
mod tests;
