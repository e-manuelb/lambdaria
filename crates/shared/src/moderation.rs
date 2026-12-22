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

use crate::content::IslandRef;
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
#[serde(rename_all = "snake_case")]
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
    /// A place this version does not know.
    // `serde(other)`: an unknown `"type"` reads as this variant, so an old
    // tab can still show a report made in a place added later. This covers
    // the tag only: a `Room` whose room kind or language is unknown still
    // fails to decode, as everywhere else a `RoomName` is sent.
    #[serde(other)]
    Other,
}

impl ReportPlace {
    /// The place a stored room key names, such as `plaza:pt:1`,
    /// `study:en:2` or `island:java/jvm:pt:1`. Any other text is
    /// [`ReportPlace::Other`], never an error: a report must stay readable
    /// even when its place is not.
    pub fn from_key(key: &str) -> ReportPlace {
        match room_from_key(key) {
            Some(name) => ReportPlace::Room { name },
            None => ReportPlace::Other,
        }
    }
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
    /// The copied chat messages, oldest first.
    pub context: Vec<ContextLineView>,
    /// The reported player, or `None` when the account is gone.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reported: Option<ReportedPlayer>,
    pub reporter_name: String,
    /// How many of the reporter's recent reports were dismissed, so abuse
    /// of reporting is visible.
    pub reporter_dismissed: u32,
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
}

impl ModAction {
    /// Every action.
    pub const ALL: [ModAction; 10] = [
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

#[cfg(test)]
mod tests;
