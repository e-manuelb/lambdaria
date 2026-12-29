//! What the moderation panel shares with the players' own screens (their
//! appeals and "My reports"): why a request did not work, and how a day and a
//! place read. Nothing here is the panel's alone, so no screen of a player
//! has to import `moderation.rs`. Plain Rust, tested on the host.

use lambdaria_shared::content::{IslandRef, MasterId};
use lambdaria_shared::moderation::{ReportPlace, Role};
use lambdaria_shared::protocol::{RoomKind, RoomName};
use serde::Deserialize;
use serde::de::DeserializeOwned;

use crate::api::ApiError;
use crate::chat_wait::LocalTime;
use crate::i18n::{Arg, Lang, t, t_args, t_with};
use crate::sanction::date_line;
use crate::ui::dock::island_place;

/// Whether the account menu shows "Moderation": only to an account with a
/// role that is playing as itself. A guest has none, and a banned player who
/// plays as a guest is one.
pub fn may_open(role: Option<Role>, guest: bool, banned: bool) -> bool {
    role.is_some() && !guest && !banned
}

// ---- What went wrong ----

/// Why a request of the moderation, or a player's own about it, did not work.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModError {
    /// No answer: offline, the server is down, or it took too long.
    Offline,
    /// The session is over.
    SignedOut,
    /// The account no longer has a role.
    NoRole,
    /// The account itself is banned.
    Banned,
    /// The terms changed, and the account has not accepted them yet.
    Terms,
    /// Only an owner may do this.
    OwnerOnly,
    /// The role does not allow this length.
    LengthNotAllowed,
    /// The report is about the account that decides.
    OwnAccount,
    /// The report is about an owner.
    TargetIsOwner,
    /// The report is about a moderator, and only an owner decides that.
    TargetIsModerator,
    /// The report is gone, or not for this account to see.
    NotFound,
    AlreadyDecided,
    /// The reported account was deleted.
    AccountGone,
    /// Someone else gave a sanction that ends later.
    LongerActive,
    /// The sanction was given by someone else, and only an owner lifts it.
    NotYours,
    /// The sanction is over, or was lifted.
    NotActive,
    /// A player's own: they already appealed this sanction.
    AlreadyAppealed,
    /// The reports about this question were closed before.
    AlreadyClosed,
    /// Nobody with this GitHub login has played.
    UnknownLogin,
    /// Two accounts have this GitHub login.
    AmbiguousLogin,
    /// The account has not finished its first login.
    ProfileUnfinished,
    /// The account to appoint is banned.
    TargetBanned,
    AlreadyModerator,
    /// The server has no key to encrypt or open held reports.
    NoHoldKey,
    /// The held report does not open: the wrong key, or damaged content.
    CannotOpen,
    /// The report could not be encrypted.
    CannotSeal,
    /// The report to hold is already held.
    AlreadyHeld,
    /// The report to release is no longer held.
    NotHeld,
    /// The server is up but cannot do this now.
    Busy,
    /// The server did not take the request: this page is older than it, or
    /// has a defect.
    Refused,
    /// The server failed in the middle, or its answer makes no sense.
    Broken,
}

/// The body of a refusal the server explains.
#[derive(Deserialize)]
struct RefusalBody {
    reason: String,
}

impl ModError {
    /// Every error, for the tests.
    #[cfg(test)]
    pub const ALL: [ModError; 31] = [
        ModError::Offline,
        ModError::SignedOut,
        ModError::NoRole,
        ModError::Banned,
        ModError::Terms,
        ModError::OwnerOnly,
        ModError::LengthNotAllowed,
        ModError::OwnAccount,
        ModError::TargetIsOwner,
        ModError::TargetIsModerator,
        ModError::NotFound,
        ModError::AlreadyDecided,
        ModError::AccountGone,
        ModError::LongerActive,
        ModError::NotYours,
        ModError::NotActive,
        ModError::AlreadyAppealed,
        ModError::AlreadyClosed,
        ModError::UnknownLogin,
        ModError::AmbiguousLogin,
        ModError::ProfileUnfinished,
        ModError::TargetBanned,
        ModError::AlreadyModerator,
        ModError::NoHoldKey,
        ModError::CannotOpen,
        ModError::CannotSeal,
        ModError::AlreadyHeld,
        ModError::NotHeld,
        ModError::Busy,
        ModError::Refused,
        ModError::Broken,
    ];

    /// The error in an answer whose status is not a success. The body counts
    /// only when it has a `reason` this page knows; a refusal without one
    /// (a proxy's, or the server's own 500) is told by its status.
    fn from_answer(status: u16, body: &str) -> ModError {
        let reason = serde_json::from_str::<RefusalBody>(body).map(|refusal| refusal.reason);
        // Book ch. 6 (match): the reason as `&str`, or "" without one, so
        // both go through the same arms.
        match reason.as_deref().unwrap_or_default() {
            "no_role" => ModError::NoRole,
            "banned" => ModError::Banned,
            "terms" => ModError::Terms,
            "owner_only" => ModError::OwnerOnly,
            "length_not_allowed" => ModError::LengthNotAllowed,
            "own_account" => ModError::OwnAccount,
            "target_is_owner" => ModError::TargetIsOwner,
            "target_is_moderator" => ModError::TargetIsModerator,
            "not_found" => ModError::NotFound,
            "already_decided" => ModError::AlreadyDecided,
            "account_gone" => ModError::AccountGone,
            "longer_active" => ModError::LongerActive,
            "not_yours" => ModError::NotYours,
            "not_active" => ModError::NotActive,
            "already_appealed" => ModError::AlreadyAppealed,
            "already_closed" => ModError::AlreadyClosed,
            "unknown_login" => ModError::UnknownLogin,
            "ambiguous_login" => ModError::AmbiguousLogin,
            "profile_unfinished" => ModError::ProfileUnfinished,
            "target_banned" => ModError::TargetBanned,
            "already_moderator" => ModError::AlreadyModerator,
            "no_hold_key" => ModError::NoHoldKey,
            "cannot_open" => ModError::CannotOpen,
            "cannot_seal" => ModError::CannotSeal,
            "already_held" => ModError::AlreadyHeld,
            "not_held" => ModError::NotHeld,
            _ => match status {
                401 => ModError::SignedOut,
                429 | 503 => ModError::Busy,
                400..=499 => ModError::Refused,
                _ => ModError::Broken,
            },
        }
    }
}

impl From<ApiError> for ModError {
    fn from(error: ApiError) -> ModError {
        match error {
            ApiError::Network => ModError::Offline,
            ApiError::Status(status) => ModError::from_answer(status, ""),
            ApiError::BadBody => ModError::Broken,
        }
    }
}

/// Reads the answer of a `GET` as a `T`, or why there is none.
// Book ch. 10 (generics): one function reads a page of any list and a
// report; the caller's return type says which.
pub fn read<T: DeserializeOwned>(status: u16, body: &str) -> Result<T, ModError> {
    match status {
        200 => serde_json::from_str(body).map_err(|_| ModError::Broken),
        _ => Err(ModError::from_answer(status, body)),
    }
}

/// Reads the answer of a decision, a hold, a lift or a removal: any success is one,
/// without a body.
pub fn read_done(status: u16, body: &str) -> Result<(), ModError> {
    match status {
        200..=299 => Ok(()),
        _ => Err(ModError::from_answer(status, body)),
    }
}

// ---- The texts ----

/// The day of `at`: "Dec 20".
pub fn day_text(lang: Lang, at: u64, now: u64, clock: impl Fn(u64) -> LocalTime) -> String {
    date_line(lang, "sanction-date", at / 60 * 60, now, clock)
}

/// What a place may need a name for from the content.
// Book ch. 6 (enums with data): one question for both kinds, so the screens
// pass a single function around.
#[derive(Debug, Clone)]
pub enum Named {
    Island(IslandRef),
    Lesson(MasterId),
}

/// Where it happened: "Study room 2 · EN". `content_name` gives an island's
/// name or a lesson's title once the outline is here.
pub fn place_text(
    lang: Lang,
    place: &ReportPlace,
    content_name: impl Fn(Named) -> Option<String>,
) -> String {
    let name = match place {
        ReportPlace::Room { name } => name,
        ReportPlace::Lesson {
            master,
            lang: spoken,
        } => {
            let lesson = match content_name(Named::Lesson(master.clone())) {
                Some(title) => t_args(lang, "mod-room-lesson", &[("name", Arg::Text(&title))]),
                None => t(lang, "mod-room-lesson-unknown"),
            };
            return format!("{lesson} · {}", spoken_text(lang, *spoken));
        }
        ReportPlace::Direct | ReportPlace::Other => return t(lang, "mod-room-other"),
    };
    let RoomName { key, n, place, .. } = name;
    let number = i64::from(*n);
    let island = || {
        let name = place.clone().map(Named::Island).and_then(&content_name);
        let island = match name {
            Some(name) => island_place(lang, &name),
            None => t(lang, "mod-room-island"),
        };
        format!("{island} {n}")
    };
    let room = match key {
        RoomKind::Plaza => t_with(lang, "room-plaza", &[("n", number)]),
        RoomKind::StudyRoom => t_with(lang, "room-study", &[("n", number)]),
        RoomKind::DuelArena => t_with(lang, "room-duel-arena", &[("n", number)]),
        RoomKind::Island => island(),
        RoomKind::Arena => t_args(lang, "place-arena", &[("place", Arg::Text(&island()))]),
    };
    format!("{room} · {}", spoken_text(lang, name.lang))
}

/// The short name of the language a chat is in.
fn spoken_text(lang: Lang, spoken: Lang) -> String {
    let key = match spoken {
        Lang::Pt => "chat-lang-pt",
        Lang::En => "chat-lang-en",
    };
    t(lang, key)
}

#[cfg(test)]
mod tests {
    use lambdaria_shared::moderation::ReportSummary;

    use super::*;

    #[test]
    fn only_an_account_with_a_role_has_the_entry() {
        assert!(may_open(Some(Role::Moderator), false, false));
        assert!(may_open(Some(Role::Owner), false, false));
        assert!(!may_open(None, false, false));
        assert!(!may_open(Some(Role::Owner), true, false), "as a guest");
        assert!(!may_open(Some(Role::Owner), false, true), "banned");
    }

    #[test]
    fn answers_become_errors_by_reason_and_then_by_status() {
        let refused = |status, reason: &str| {
            read_done(status, &format!(r#"{{"reason":"{reason}"}}"#)).unwrap_err()
        };
        for (status, reason, error) in [
            (403, "no_role", ModError::NoRole),
            (403, "banned", ModError::Banned),
            (403, "terms", ModError::Terms),
            (403, "owner_only", ModError::OwnerOnly),
            (403, "length_not_allowed", ModError::LengthNotAllowed),
            (403, "own_account", ModError::OwnAccount),
            (403, "target_is_owner", ModError::TargetIsOwner),
            (403, "target_is_moderator", ModError::TargetIsModerator),
            (404, "not_found", ModError::NotFound),
            (409, "already_decided", ModError::AlreadyDecided),
            (409, "account_gone", ModError::AccountGone),
            (409, "longer_active", ModError::LongerActive),
            (403, "not_yours", ModError::NotYours),
            (409, "not_active", ModError::NotActive),
            (409, "already_appealed", ModError::AlreadyAppealed),
            (409, "already_closed", ModError::AlreadyClosed),
            (404, "unknown_login", ModError::UnknownLogin),
            (409, "ambiguous_login", ModError::AmbiguousLogin),
            (409, "profile_unfinished", ModError::ProfileUnfinished),
            (409, "target_banned", ModError::TargetBanned),
            (409, "already_moderator", ModError::AlreadyModerator),
            // No text of their own, and never "already decided".
            (400, "bad_request", ModError::Refused),
            (409, "something_new", ModError::Refused),
            (503, "no_hold_key", ModError::NoHoldKey),
            (500, "cannot_open", ModError::CannotOpen),
            (500, "cannot_seal", ModError::CannotSeal),
            (409, "already_held", ModError::AlreadyHeld),
            (409, "not_held", ModError::NotHeld),
        ] {
            assert_eq!(refused(status, reason), error, "{status} {reason}");
        }
        for (status, error) in [
            (401, ModError::SignedOut),
            (403, ModError::Refused),
            (429, ModError::Busy),
            (500, ModError::Broken),
            (502, ModError::Broken),
            (503, ModError::Busy),
        ] {
            assert_eq!(read_done(status, "<html>"), Err(error), "{status}");
        }
        assert_eq!(read_done(204, ""), Ok(()));
        assert_eq!(read::<Vec<ReportSummary>>(200, "[]"), Ok(Vec::new()));
        assert_eq!(
            read::<Vec<ReportSummary>>(200, "<html>"),
            Err(ModError::Broken)
        );
        assert_eq!(ModError::from(ApiError::Network), ModError::Offline);
    }

    #[test]
    fn every_place_has_its_text() {
        let named = |named: Named| {
            Some(match named {
                Named::Island(_) => "JVM".to_string(),
                Named::Lesson(_) => "Paper boats".to_string(),
            })
        };
        let place = ReportPlace::from_key;
        for (key, pt, en) in [
            ("plaza:pt:2", "Praça 2 · PT", "Plaza 2 · PT"),
            (
                "study:en:12",
                "Sala de estudo 12 · EN",
                "Study room 12 · EN",
            ),
            (
                "island:java/jvm:pt:1",
                "Ilha JVM 1 · PT",
                "JVM Island 1 · PT",
            ),
            (
                "arena:java/jvm:pt:1",
                "Arena · Ilha JVM 1 · PT",
                "Arena · JVM Island 1 · PT",
            ),
            (
                "lesson:paper-boats:en:1:0123456789abcdef",
                "Lição: Paper boats · EN",
                "Lesson: Paper boats · EN",
            ),
            ("?", "outro lugar", "somewhere else"),
        ] {
            assert_eq!(place_text(Lang::Pt, &place(key), named), pt);
            assert_eq!(place_text(Lang::En, &place(key), named), en);
        }
        // The outline is not here: an island, without saying which.
        let island = place("island:java/jvm:pt:1");
        assert_eq!(place_text(Lang::En, &island, |_| None), "Island 1 · PT");
        let lesson = place("lesson:paper-boats:pt:1:0123456789abcdef");
        assert_eq!(place_text(Lang::Pt, &lesson, |_| None), "Uma lição · PT");
        assert_eq!(place_text(Lang::En, &lesson, |_| None), "A lesson · PT");
    }
}
