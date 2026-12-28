//! What a muted or a banned player is told (M9 Task 10), as plain Rust with
//! no browser APIs, so every rule is tested on the host. `ui/sanction.rs`
//! draws it and `app.rs` asks the server.
//!
//! The server is the judge. It closes the chat or the connection, and it
//! says when each opens again: nothing here opens by the browser's clock.

use lambdaria_shared::chat::ChatAccess;
use lambdaria_shared::content::Track;
use lambdaria_shared::moderation::OwnSanction;
use lambdaria_shared::protocol::Lang;

use crate::api::{ApiError, track_body, visibility_body};
use crate::chat_wait::LocalTime;
use crate::i18n::{Arg, t, t_args};

/// What a banned account may still do with its projects. The server does not
/// tell it which ones there are, so each action goes to every track.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProjectsAction {
    /// The repositories' links leave the profile.
    Hide,
    /// The projects leave the account.
    Unlink,
}

impl ProjectsAction {
    /// The last part of the route, and the body for one track.
    pub fn request(self, track: Track) -> (&'static str, String) {
        match self {
            ProjectsAction::Hide => ("visibility", visibility_body(track, false)),
            ProjectsAction::Unlink => ("unlink", track_body(track)),
        }
    }

    /// How it went, from the answer of each track. "404" to a hide means no
    /// project on that track.
    pub fn outcome(self, answers: &[Result<(), ApiError>]) -> Outcome {
        let absent = |a: &Result<(), ApiError>| {
            self == ProjectsAction::Hide && matches!(a, Err(ApiError::Status(404)))
        };
        // Book ch. 13 (iterators): `any` and `all` stop at the first answer
        // that decides.
        if answers.iter().any(|a| a.is_err() && !absent(a)) {
            Outcome::Failed
        } else if answers.iter().all(absent) {
            Outcome::NoProject
        } else {
            Outcome::Done
        }
    }
}

/// How a [`ProjectsAction`] went.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    Done,
    /// There was no project to hide.
    NoProject,
    /// On one track at least: the player may try again.
    Failed,
}

/// The two project buttons of the ban screen: how the last press went, and
/// what is done for good.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Projects {
    last: Option<(ProjectsAction, Outcome)>,
    hidden: bool,
    unlinked: bool,
}

impl Projects {
    /// A new request leaves: the last line goes.
    pub fn start(&mut self) {
        self.last = None;
    }

    pub fn end(&mut self, action: ProjectsAction, outcome: Outcome) {
        self.last = Some((action, outcome));
        if outcome == Outcome::Done {
            // Unlinked projects have no link left to hide.
            self.hidden = true;
            self.unlinked |= action == ProjectsAction::Unlink;
        }
    }

    /// Whether the button of `action` has nothing left to do.
    pub fn is_off(&self, action: ProjectsAction) -> bool {
        match action {
            ProjectsAction::Hide => self.hidden,
            ProjectsAction::Unlink => self.unlinked,
        }
    }

    /// How `action` went, for the line under its button, if it was the last.
    pub fn outcome_of(&self, action: ProjectsAction) -> Option<Outcome> {
        // Book ch. 6 (`Option::filter` and `map`): only the last action has
        // a line, and only its outcome is of interest.
        self.last.filter(|(a, _)| *a == action).map(|(_, o)| o)
    }
}

/// The Fluent key to show in place of `key`, one of the texts that ask a
/// guest to sign in, or the button beside them. Other keys stay. A banned player has an account
/// already: they read that it is banned, and the button goes to the ban.
pub fn guest_key(banned: bool, key: &'static str) -> &'static str {
    if !banned {
        return key;
    }
    // Book ch. 6 (match): the texts are listed, so a key that asks for
    // nothing stays as it is.
    match key {
        "chat-guest-sign-in" => "sanction-back-to-ban",
        "chat-guest-locked"
        | "guest-card-note"
        | "dock-guest-locked"
        | "island-guest-sign-in"
        | "battle-island-sign-in"
        | "backpack-guest-note"
        | "reviews-guest"
        | "toast-guest"
        | "group-refused-sign-in" => "sanction-ban-title",
        other => other,
    }
}

/// What the page knows of a ban on this browser's account.
// Book ch. 6 (enums): "banned, reason not here yet" is a state of its own,
// so no view can show an empty reason by mistake.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum Ban {
    #[default]
    None,
    /// The connection closed with a ban, and `/me` has not answered yet.
    Untold,
    /// What `/me` said.
    Told(OwnSanction),
}

impl Ban {
    pub fn is_banned(&self) -> bool {
        *self != Ban::None
    }

    /// The rule, the message and the end, once known.
    pub fn told(&self) -> Option<&OwnSanction> {
        match self {
            Ban::Told(ban) => Some(ban),
            Ban::None | Ban::Untold => None,
        }
    }
}

/// How long the ban screen waits, at `now` (unix seconds), before it asks
/// `/me` again: until the ban ends, but no longer than five minutes, since a
/// moderator may lift it early. A clock that runs ahead asks every five
/// seconds, not in a tight loop.
pub fn ask_again_ms(ends_at: u64, now: u64) -> u32 {
    let seconds = ends_at.saturating_sub(now).saturating_add(1).clamp(5, 300);
    u32::try_from(seconds * 1000).unwrap_or(u32::MAX)
}

/// Whether the room took the player for somebody else than the page did: a
/// guest on an account's page, or an account on a guest's. It happens when a
/// reconnection falls after a ban began or ended, or after a sign-in in
/// another tab. `app.rs` then asks `/me` who is right.
pub fn is_someone_else(signed_in: bool, access: ChatAccess) -> bool {
    signed_in == (access == ChatAccess::Guest)
}

/// When a sanction ends, by the player's own clock: "29/12 às 14:30", with
/// the year when it is not this one.
// Book ch. 13 (closures as arguments): `clock` is the browser's in the game
// and a made-up one in the tests.
pub fn end_text(lang: Lang, ends_at: u64, now: u64, clock: impl Fn(u64) -> LocalTime) -> String {
    date_line(lang, "sanction-end", ends_at, now, clock)
}

/// What a muted player reads in place of the chat field at `now` (unix
/// seconds). Past the end by this clock but not yet by the server's: "in a
/// moment", as an hour already gone would read like a mistake.
pub fn muted_text(lang: Lang, until: u64, now: u64, clock: impl Fn(u64) -> LocalTime) -> String {
    if until <= now {
        return t(lang, "sanction-muted-ending");
    }
    date_line(lang, "sanction-muted", until, now, clock)
}

/// The text `key`, which holds the date and hour of `at`.
pub fn date_line(
    lang: Lang,
    key: &str,
    at: u64,
    now: u64,
    clock: impl Fn(u64) -> LocalTime,
) -> String {
    date_line_by(t_args, lang, key, at, now, clock)
}

/// The same with the texts `translate` knows: the panel has a table of its
/// own.
pub fn date_line_by(
    translate: impl Fn(Lang, &str, &[(&str, Arg)]) -> String,
    lang: Lang,
    key: &str,
    at: u64,
    now: u64,
    clock: impl Fn(u64) -> LocalTime,
) -> String {
    // Rounded up to the minute, so it is over when the clock shows it.
    let end = clock(at.div_ceil(60).saturating_mul(60));
    let (year, month, day) = end.date;
    let year = if year == clock(now).date.0 {
        "this".to_string()
    } else {
        year.to_string()
    };
    translate(
        lang,
        key,
        &[
            ("dd", Arg::Text(&format!("{day:02}"))),
            ("mm", Arg::Text(&format!("{month:02}"))),
            ("day", Arg::Num(i64::from(day))),
            ("month", Arg::Num(i64::from(month))),
            ("year", Arg::Text(&year)),
            // A number, for the article: "à 1:05", but "às 2:05".
            ("hour", Arg::Num(i64::from(end.hour))),
            (
                "time",
                Arg::Text(&format!("{}:{:02}", end.hour, end.minute)),
            ),
        ],
    )
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use crate::chat_log::{Field, Gate};
    use crate::chat_wait::tests::clock_from;
    use lambdaria_shared::moderation::SanctionKind;
    use lambdaria_shared::protocol::ReportCategory;

    /// A ban of an invented player that ends at `ends_at`.
    pub fn ban(ends_at: u64) -> OwnSanction {
        OwnSanction {
            id: 3,
            kind: SanctionKind::Ban,
            rule: ReportCategory::Spam,
            message: "Pare com os anúncios.".to_string(),
            ends_at,
        }
    }

    const MIN: u64 = 60;
    const HOUR: u64 = 60 * MIN;
    const DAY: u64 = 24 * HOUR;

    #[test]
    fn the_project_actions_tell_how_they_went() {
        use ProjectsAction::{Hide, Unlink};
        let none = Err(ApiError::Status(404));
        // One project among the tracks is enough.
        assert_eq!(Hide.outcome(&[none, Ok(()), none]), Outcome::Done);
        assert_eq!(Hide.outcome(&[none, none]), Outcome::NoProject);
        assert_eq!(Unlink.outcome(&[Ok(()); 2]), Outcome::Done);
        // Done in part is not done: the player tries again.
        for failed in [ApiError::Network, ApiError::Status(500)] {
            for action in [Hide, Unlink] {
                let answers = [Ok(()), Err(failed), none];
                assert_eq!(action.outcome(&answers), Outcome::Failed);
            }
        }
        // Only a hide may answer "no project".
        assert_eq!(Unlink.outcome(&[none]), Outcome::Failed);
    }

    #[test]
    fn a_project_button_goes_off_once_it_worked() {
        use ProjectsAction::{Hide, Unlink};
        let mut projects = Projects::default();
        for outcome in [Outcome::Failed, Outcome::NoProject] {
            projects.end(Hide, outcome);
            assert!(!projects.is_off(Hide), "{outcome:?}");
            assert_eq!(projects.outcome_of(Hide), Some(outcome));
        }
        projects.end(Hide, Outcome::Done);
        assert!(projects.is_off(Hide) && !projects.is_off(Unlink));
        // One line, under the button pressed last.
        projects.start();
        assert_eq!(projects.outcome_of(Hide), None);
        projects.end(Unlink, Outcome::Failed);
        assert!(!projects.is_off(Unlink));
        assert_eq!(projects.outcome_of(Hide), None);
        assert_eq!(projects.outcome_of(Unlink), Some(Outcome::Failed));
        // Unlinked: nothing is left for either.
        let mut projects = Projects::default();
        projects.end(Unlink, Outcome::Done);
        assert!(projects.is_off(Hide) && projects.is_off(Unlink));
    }

    /// A banned player who visits as a guest has an account: no text asks
    /// them to sign in.
    #[test]
    fn a_banned_guest_is_never_asked_to_sign_in() {
        for note in [
            "chat-guest-locked",
            "guest-card-note",
            "dock-guest-locked",
            "island-guest-sign-in",
            "battle-island-sign-in",
            "backpack-guest-note",
            "reviews-guest",
            "toast-guest",
            "group-refused-sign-in",
        ] {
            assert_eq!(guest_key(false, note), note);
            assert_eq!(guest_key(true, note), "sanction-ban-title");
        }
        // Not a request to sign in.
        assert_eq!(guest_key(true, "study-locked"), "study-locked");
        let button = "chat-guest-sign-in";
        assert_eq!(guest_key(false, button), button);
        assert_eq!(guest_key(true, button), "sanction-back-to-ban");
    }

    #[test]
    fn the_project_actions_never_show_a_link() {
        let (route, body) = ProjectsAction::Hide.request(Track::Go);
        assert_eq!(
            (route, body),
            ("visibility", visibility_body(Track::Go, false))
        );
        assert_eq!(ProjectsAction::Unlink.request(Track::Go).0, "unlink");
    }

    #[test]
    fn end_time_text_in_pt_and_en() {
        let text = |lang, at| end_text(lang, at, 0, clock_from((2026, 12, 22)));
        for (at, pt, en) in [
            (
                7 * DAY + 14 * HOUR + 30 * MIN,
                "29/12 às 14:30",
                "Dec\u{a0}29 at 14:30",
            ),
            // One o'clock takes the singular article; midnight does not.
            (DAY + HOUR + 5 * MIN, "23/12 à 1:05", "Dec\u{a0}23 at 1:05"),
            (DAY + 30 * MIN, "23/12 às 0:30", "Dec\u{a0}23 at 0:30"),
            // Another year is said.
            (
                10 * DAY - 1,
                "01/01/2027 às 0:00",
                "Jan\u{a0}1,\u{a0}2027 at 0:00",
            ),
            // Rounded up to the minute, never down.
            (13 * HOUR + 1, "22/12 às 13:01", "Dec\u{a0}22 at 13:01"),
            (13 * HOUR, "22/12 às 13:00", "Dec\u{a0}22 at 13:00"),
        ] {
            assert_eq!(text(Lang::Pt, at), pt);
            assert_eq!(text(Lang::En, at), en);
        }
    }

    /// The field closes with the end on it, and opens by itself when the
    /// server says the mute is over, not when this clock does.
    #[test]
    fn mute_reopens_at_its_end() {
        let until = 7 * DAY + 14 * HOUR + 30 * MIN;
        let text = |now| muted_text(Lang::Pt, until, now, clock_from((2026, 12, 22)));
        let mut gate = Gate::default();
        gate.on_access(ChatAccess::Muted { until });
        for now in [0, until - 1, until, until + HOUR] {
            assert_eq!(gate.field(now), Field::Muted { until });
        }
        assert_eq!(text(0), "Sua conversa está pausada até 29/12 às 14:30.");
        assert_eq!(text(until - 1), text(0), "until the last second");
        assert_eq!(text(until), "Sua conversa volta daqui a pouco.");
        assert_eq!(
            muted_text(Lang::En, until, 0, clock_from((2026, 12, 22))),
            "Your chat is paused until Dec\u{a0}29 at 14:30."
        );
        gate.on_access(ChatAccess::Open);
        assert_eq!(
            gate.field(until - HOUR),
            Field::Write,
            "also when lifted early"
        );
    }

    #[test]
    fn a_ban_is_asked_about_again_at_its_end() {
        assert_eq!(ask_again_ms(100, 40), 61_000, "a second past the end");
        assert_eq!(ask_again_ms(7 * DAY, 0), 300_000, "it may be lifted");
        // Over by this clock, not by the server's: no tight loop.
        assert_eq!(ask_again_ms(100, 100), 5_000);
        assert_eq!(ask_again_ms(100, 9_000), 5_000);
        assert_eq!(ask_again_ms(u64::MAX, 0), 300_000);
    }

    #[test]
    fn a_ban_without_its_reason_is_still_a_ban() {
        assert!(!Ban::default().is_banned());
        assert!(Ban::Untold.is_banned());
        assert_eq!(Ban::Untold.told(), None);
        assert_eq!(Ban::Told(ban(90)).told(), Some(&ban(90)));
    }

    /// The page and the room disagree on who plays (board row 949, and a
    /// ban that begins or ends between two connections).
    #[test]
    fn the_room_may_take_the_player_for_someone_else() {
        let muted = ChatAccess::Muted { until: 9 };
        assert!(is_someone_else(true, ChatAccess::Guest));
        assert!(!is_someone_else(false, ChatAccess::Guest));
        for access in [ChatAccess::Open, muted] {
            assert!(is_someone_else(false, access));
            assert!(!is_someone_else(true, access));
        }
    }
}
