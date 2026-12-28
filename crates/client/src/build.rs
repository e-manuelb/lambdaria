//! Build mode's project screen (M4.5 Task 10), as plain data: whether the
//! HUD shows its entry, which tracks and tab states the panel shows, the
//! next stage, the Fluent key of each refusal, and the times in the
//! player's own clock.
//!
//! Nothing here touches the browser, so every rule is tested on the host;
//! `ui/build.rs` draws what these functions decide. The server judges
//! everything (ADR 041): the client only shows the answers of the
//! `/me/build/...` routes.

use lambdaria_shared::build::{
    BuildScreen, CheckRefused, INCIDENT_XP, IncidentState, LinkRefused, ProjectView, RepoRef,
    STAGE_XP, StageState, StageView,
};
use lambdaria_shared::content::Track;

use crate::api::ApiError;
use crate::content::ContentError;
use crate::i18n::project::t_args;
use crate::i18n::{Arg, Lang};

/// Whether the HUD shows the Workshop button: never for a guest; for an
/// account, when some track has a project (linked or to link) or workshop
/// exercises. `screen` is `None` until `GET /me/build` answered (or when
/// it failed): then there is nothing to show yet.
pub fn entry_visible(guest: bool, screen: Option<&BuildScreen>, workshop: &[Track]) -> bool {
    // The panel cannot show anything without the account's screen, so the
    // exercises alone do not open it before that answer.
    let Some(screen) = screen else {
        return false;
    };
    let has_project = !screen.projects.is_empty() || !screen.available_tracks.is_empty();
    !guest && (has_project || !workshop.is_empty())
}

/// Whether a track counts as one with exercises, after the page asked. A
/// failure counts too: the player finds the "try again" in the panel. An
/// empty list (Rust has no exercises, for one) does not.
pub fn has_bench(answer: Result<bool, ContentError>) -> bool {
    // Book ch. 9 (Result): the value inside, or this one after an error.
    answer.unwrap_or(true)
}

/// Adds `track` to the tracks with exercises, once and in order. The list
/// must be in order, without repeats. It is: this function keeps it so, and
/// the project panel sends it that way (`Workshop::tracks_beside`).
pub fn add_bench(benches: &mut Vec<Track>, track: Track) {
    // Book ch. 6 (`if let`): the search gives `Ok` when the track is there
    // already, and otherwise `Err` with the place where it belongs.
    if let Err(at) = benches.binary_search(&track) {
        benches.insert(at, track);
    }
}

/// How long a `GET /me/build` may take, in seconds: the server gives up on a
/// busy database after 5, and a slow phone network needs some more.
pub const REFRESH_LIMIT: u64 = 15;

/// The `GET /me/build` requests: one on its way at a time, each with its
/// number, so that a late answer is known from the one waited for.
#[derive(Default)]
pub struct Refresh {
    last: u32,
    busy: bool,
    again: bool,
}

impl Refresh {
    /// The request to send now. If one is on its way, another follows it: the
    /// server may have read that one before the latest news.
    pub fn ask(&mut self) -> Option<u32> {
        self.again = self.busy;
        if self.busy { None } else { self.send() }
    }

    /// After the answer of request `n`: whether it may be shown, and the
    /// request to send next. If the panel `wrote` meanwhile, the answer may
    /// be older than that. An answer past its limit is still good news while
    /// no newer request was sent.
    pub fn answered(&mut self, n: u32, wrote: bool) -> (bool, Option<u32>) {
        (n == self.last && !wrote, self.end(n, wrote))
    }

    /// Request `n` reached its time limit: the request to send next, only if
    /// one was asked for meanwhile. A server that hangs is not asked for ever.
    pub fn expired(&mut self, n: u32) -> Option<u32> {
        self.end(n, false)
    }

    fn waits_for(&self, n: u32) -> bool {
        self.busy && n == self.last
    }

    /// Ends request `n`, unless it had already ended.
    fn end(&mut self, n: u32, more: bool) -> Option<u32> {
        if !self.waits_for(n) {
            return None;
        }
        self.busy = false;
        // Book ch. 4 (`&mut`): `take` reads the flag and clears it.
        if std::mem::take(&mut self.again) || more {
            self.send()
        } else {
            None
        }
    }

    fn send(&mut self) -> Option<u32> {
        self.busy = true;
        self.last += 1;
        Some(self.last)
    }
}

/// The part of the screen about `track`: all that its tabs draw.
pub fn only(mut screen: BuildScreen, track: Track) -> BuildScreen {
    screen.projects.retain(|p| p.track == track);
    screen.available_tracks.retain(|t| *t == track);
    screen
}

/// The tracks the panel offers, once each, in the game's track order: the
/// account's own track (`mine`), the ones with a linked project and the
/// ones with workshop exercises. Another track's project to link is never
/// offered: a Java player must not be handed the Rust template. Only an
/// account with no track yet is offered every track with a project.
pub fn tracks(screen: &BuildScreen, workshop: &[Track], mine: Option<Track>) -> Vec<Track> {
    // Book ch. 13 (closures and iterators): `filter` keeps the tracks the
    // closure says yes to; the closure reads `screen`, `workshop` and
    // `mine` from the function around it.
    Track::ALL
        .into_iter()
        .filter(|track| {
            mine == Some(*track)
                || screen.projects.iter().any(|p| p.track == *track)
                || workshop.contains(track)
                || (mine.is_none() && screen.available_tracks.contains(track))
        })
        .collect()
}

/// The track the panel opens on: the account's own track when it is
/// offered, else the first one.
pub fn pick_track(tracks: &[Track], mine: Option<Track>) -> Option<Track> {
    match mine {
        Some(mine) if tracks.contains(&mine) => Some(mine),
        _ => tracks.first().copied(),
    }
}

/// What the "Your project" tab shows for one track.
// Book ch. 6 (enums): the four cases are four variants, and only the
// linked one carries a project; a `match` in the view must draw all four.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProjectTab<'a> {
    /// A repository is linked: its stages, "Check my tests", unlink.
    Linked(&'a ProjectView),
    /// The track has a project and nothing is linked: create and link.
    NotLinked,
    /// The track has no project, and no workshop exercises that this page
    /// knows of: the tab says the project has not opened yet.
    NoProject,
    /// The track has only workshop exercises: the tab is dormant and sends
    /// the player to the Bench.
    Dormant,
}

/// The "Your project" tab of `track`, when `workshop` lists the tracks with
/// workshop exercises.
pub fn project_tab<'a>(
    screen: &'a BuildScreen,
    track: Track,
    workshop: &[Track],
) -> ProjectTab<'a> {
    if let Some(project) = screen.projects.iter().find(|p| p.track == track) {
        ProjectTab::Linked(project)
    } else if screen.available_tracks.contains(&track) {
        ProjectTab::NotLinked
    } else if workshop.contains(&track) {
        ProjectTab::Dormant
    } else {
        ProjectTab::NoProject
    }
}

/// The stage to work on next: the first one that has not passed. A stage
/// that passed but waits for its island counts as not passed, like a
/// failed one: it has no insignia yet. `None` when every stage passed.
pub fn next_stage(stages: &[StageView]) -> Option<&StageView> {
    stages
        .iter()
        .find(|stage| !matches!(stage.state, StageState::Passed { .. }))
}

/// How many stages have their insignia.
pub fn stages_done(stages: &[StageView]) -> usize {
    stages
        .iter()
        .filter(|stage| matches!(stage.state, StageState::Passed { .. }))
        .count()
}

/// Whether every stage of the project passed: the portfolio is done.
pub fn is_complete(stages: &[StageView]) -> bool {
    !stages.is_empty() && stages_done(stages) == stages.len()
}

/// The project XP the screen shows: 100 per stage insignia and 50 per
/// closed incident, as the server counts it (ADR 045: off every ranking).
pub fn project_xp(project: &ProjectView) -> u32 {
    let stages = stages_done(&project.stages) as u32 * STAGE_XP;
    let incidents = project
        .incidents
        .iter()
        .filter(|i| i.state == IncidentState::Closed)
        .count() as u32
        * INCIDENT_XP;
    stages + incidents
}

/// A stage's mark in its row: icon, label and colour.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mark {
    Passed,
    Failed,
    NotChecked,
    Waiting,
}

impl Mark {
    /// The mark of a stage state.
    pub fn of(state: &StageState) -> Mark {
        // Book ch. 6 (match): the sha inside each variant is not needed
        // here, so `{ .. }` skips it.
        match state {
            StageState::Passed { .. } => Mark::Passed,
            StageState::Failed { .. } => Mark::Failed,
            StageState::NotChecked => Mark::NotChecked,
            StageState::WaitingForIsland { .. } => Mark::Waiting,
        }
    }

    /// The mark's label.
    pub fn key(self) -> &'static str {
        match self {
            Mark::Passed => "build-stage-passed",
            Mark::Failed => "build-stage-failed",
            Mark::NotChecked => "build-stage-not-checked",
            Mark::Waiting => "build-stage-waiting",
        }
    }
}

/// The line under a stage's name: the island it goes with, or what is still
/// missing for its insignia. `None` without the island's name: an older
/// server does not send the island, and the lessons' list, which has the
/// names, may not be here yet.
pub fn stage_line(lang: Lang, state: &StageState, island: Option<&str>) -> Option<String> {
    // Book ch. 6 (`?` on an `Option`): no name, no line.
    let island = [("island", Arg::Text(island?))];
    let key = match Mark::of(state) {
        Mark::Waiting => "build-stage-waiting-hint",
        Mark::Passed | Mark::Failed | Mark::NotChecked => "build-stage-follows",
    };
    Some(t_args(lang, key, &island))
}

/// The Fluent key that explains a refused link.
// Book ch. 6 (match): one arm per variant, with no `_` arm, so a new
// refusal in `lambdaria-shared` does not compile until it has its text.
pub fn link_refusal_key(refused: &LinkRefused) -> &'static str {
    match refused {
        LinkRefused::BadUrl => "build-refused-bad-url",
        LinkRefused::NotFound => "build-refused-not-found",
        LinkRefused::Private => "build-refused-private",
        LinkRefused::NotYours => "build-refused-not-yours",
        LinkRefused::WrongTemplate { .. } => "build-refused-wrong-template",
        LinkRefused::AlreadyLinked => "build-refused-already-linked",
        LinkRefused::NoProjectForTrack => "build-refused-no-project",
    }
}

/// The Fluent key that explains a refused "Check my tests".
pub fn check_refusal_key(refused: &CheckRefused) -> &'static str {
    match refused {
        CheckRefused::TooSoon { .. } => "build-too-soon",
        CheckRefused::GitHubBusy { .. } => "build-busy",
        CheckRefused::Relink => "build-relink",
    }
}

/// The time a refusal names, when it names one.
pub fn check_retry_at(refused: &CheckRefused) -> Option<&str> {
    match refused {
        CheckRefused::TooSoon { retry_at } | CheckRefused::GitHubBusy { retry_at } => {
            Some(retry_at)
        }
        CheckRefused::Relink => None,
    }
}

/// The Fluent key for a request that got no usable answer: the network
/// failed, or the server answered with something unexpected.
pub fn failure_key(error: &ApiError) -> &'static str {
    match error {
        ApiError::Network => "profile-error-network",
        ApiError::Status(_) | ApiError::BadBody => "study-server-error",
    }
}

/// A moment in the player's own clock.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LocalTime {
    pub year: u16,
    pub month: u8,
    pub day: u8,
    pub hour: u8,
    pub minute: u8,
}

/// Reads a server time (RFC 3339 in UTC, `"2026-12-21T14:32:00Z"`) and
/// moves it to the player's clock, `offset_minutes` ahead of UTC (Brazil
/// is -180). `None` for a text that is not such a time.
///
/// The offset comes in as a parameter so this stays pure: the screen
/// reads it from the browser (`Date.getTimezoneOffset`, whose sign is the
/// other way round).
pub fn local_time(utc: &str, offset_minutes: i32) -> Option<LocalTime> {
    local_at(unix_seconds(utc)?.div_euclid(60), offset_minutes)
}

/// Minutes since 1970-01-01 00:00 UTC, moved by the offset, back to a
/// calendar date and a time of day.
fn local_at(utc_minutes: i64, offset_minutes: i32) -> Option<LocalTime> {
    let minutes = utc_minutes + i64::from(offset_minutes);
    let (days, of_day) = (minutes.div_euclid(1440), minutes.rem_euclid(1440));
    let (year, month, day) = civil_from_days(days);
    Some(LocalTime {
        year: u16::try_from(year).ok()?,
        month: month as u8,
        day: day as u8,
        hour: (of_day / 60) as u8,
        minute: (of_day % 60) as u8,
    })
}

/// A server time (`"2026-12-21T14:32:00Z"`) in seconds since 1970-01-01
/// UTC, or `None` for a text that is not such a time. The seconds are
/// optional (`"2026-12-21T14:32Z"` reads too).
pub fn unix_seconds(utc: &str) -> Option<i64> {
    // Book ch. 8 (string slices): `get(a..b)` borrows a piece of the text,
    // or gives `None` when the text is shorter; nothing is copied.
    let num = |range: std::ops::Range<usize>| utc.get(range)?.parse::<i64>().ok();
    let shape_ok = utc.get(4..5) == Some("-")
        && utc.get(7..8) == Some("-")
        && utc.get(10..11) == Some("T")
        && utc.get(13..14) == Some(":");
    if !shape_ok {
        return None;
    }
    let (year, month, day) = (num(0..4)?, num(5..7)?, num(8..10)?);
    let (hour, minute) = (num(11..13)?, num(14..16)?);
    let second = match utc.get(16..17) {
        Some(":") => num(17..19)?,
        _ => 0,
    };
    if !(1..=12).contains(&month)
        || !(1..=31).contains(&day)
        || hour > 23
        || minute > 59
        || second > 59
    {
        return None;
    }
    Some((days_from_civil(year, month, day) * 1440 + hour * 60 + minute) * 60 + second)
}

/// A moment in seconds since 1970-01-01 UTC as a server time, the
/// other way round from [`unix_seconds`]. Only the debug views and the
/// tests make server times, so release builds leave it out.
#[cfg(any(test, debug_assertions))]
pub fn utc_text(unix: i64) -> String {
    let (days, of_day) = (unix.div_euclid(86_400), unix.rem_euclid(86_400));
    let (year, month, day) = civil_from_days(days);
    format!(
        "{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}Z",
        of_day / 3600,
        of_day / 60 % 60,
        of_day % 60
    )
}

/// A server time as `HH:MM` in the player's clock, as the banners and
/// "Last check" show it.
pub fn local_hhmm(utc: &str, offset_minutes: i32) -> Option<String> {
    let at = local_time(utc, offset_minutes)?;
    Some(format!("{:02}:{:02}", at.hour, at.minute))
}

/// A "try again at" time as `HH:MM` in the player's clock, rounded up to
/// the next minute when it has seconds: the server refuses until that
/// second, so the minute shown must not come before it.
pub fn retry_hhmm(utc: &str, offset_minutes: i32) -> Option<String> {
    // `div_euclid` rounds down; adding 59 seconds first makes it round up,
    // and an exact minute stays where it is.
    let minutes = (unix_seconds(utc)? + 59).div_euclid(60);
    let at = local_at(minutes, offset_minutes)?;
    Some(format!("{:02}:{:02}", at.hour, at.minute))
}

/// "Last check: today at 14:34", or `None` when `utc` is not a server time.
pub fn last_check_text(lang: Lang, utc: &str, offset_minutes: i32) -> Option<String> {
    let time = local_hhmm(utc, offset_minutes)?;
    Some(at_time(lang, "build-last-check", &time))
}

/// The text of a refused "Check my tests" that says when to try again.
pub fn retry_text(lang: Lang, refused: &CheckRefused, offset_minutes: i32) -> String {
    let time = check_retry_at(refused)
        .and_then(|at| retry_hhmm(at, offset_minutes))
        .unwrap_or_default();
    at_time(lang, check_refusal_key(refused), &time)
}

/// A text with an `HH:MM` time in it. The hour goes along as a number, for
/// the Portuguese article: "à 01:05", but "às 02:05" (`at-time`).
fn at_time(lang: Lang, key: &str, time: &str) -> String {
    // Book ch. 6 (`Option`): `HH:MM` always has its hour; a time that could
    // not be read is an empty text, and takes the usual article.
    let hour = time.split(':').next().and_then(|hour| hour.parse().ok());
    let args = [
        ("hour", Arg::Num(hour.unwrap_or_default())),
        ("time", Arg::Text(time)),
    ];
    t_args(lang, key, &args)
}

/// Days since 1970-01-01 of a calendar date (Howard Hinnant's algorithm).
fn days_from_civil(year: i64, month: i64, day: i64) -> i64 {
    let year = if month <= 2 { year - 1 } else { year };
    let era = year.div_euclid(400);
    let yoe = year - era * 400;
    let mp = (month + 9) % 12;
    let doy = (153 * mp + 2) / 5 + day - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

/// The calendar date of a day count since 1970-01-01.
fn civil_from_days(days: i64) -> (i64, i64, i64) {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    (year, month, day)
}

/// The template repository of a track's project, such as
/// `"lambdaria/lambdaria-project-rust"`. The server checks a link against
/// the same name (`lambdaria-content`'s `expected_template`); the client
/// only needs it for the "Create my project" link and its hint.
pub fn template(track: Track) -> String {
    format!("lambdaria/lambdaria-project-{}", track.id())
}

/// GitHub's "Use this template" page for `track`'s template.
pub fn generate_url(track: Track) -> String {
    format!("https://github.com/{}/generate", template(track))
}

/// A repository's page on GitHub.
pub fn repo_url(repo: &RepoRef) -> String {
    format!("https://github.com/{}/{}", repo.owner, repo.name)
}

/// The page of issue number `issue` of a repository.
pub fn issue_url(repo: &RepoRef, issue: u32) -> String {
    format!("{}/issues/{issue}", repo_url(repo))
}

/// The guide file in the player's language. `path` names the English guide;
/// the Portuguese one sits beside it, as `README.pt.md` beside `README.md`.
pub fn guide_file(path: &str, lang: Lang) -> String {
    // Book ch. 6 (Option): `strip_suffix` gives `None` when the path does
    // not end in `.md`, and then the path stays as it is.
    match (lang, path.strip_suffix(".md")) {
        (Lang::Pt, Some(stem)) => format!("{stem}.pt.md"),
        _ => path.to_string(),
    }
}

/// A stage guide's page on GitHub, on the project's default branch.
pub fn guide_url(project: &ProjectView, path: &str) -> String {
    format!(
        "{}/blob/{}/{}",
        repo_url(&project.repo),
        project.default_branch,
        path
    )
}

/// The screen after a link went through: the project joins the list and
/// its track no longer waits for one.
pub fn with_linked(screen: &mut BuildScreen, project: ProjectView) {
    let track = project.track;
    screen.available_tracks.retain(|t| *t != track);
    with_checked(screen, project);
}

/// The screen after "Check my tests" (or a link): the project's new view
/// replaces the old one, or joins the list.
pub fn with_checked(screen: &mut BuildScreen, project: ProjectView) {
    // Book ch. 8 (vectors): `iter_mut` lends each item mutably, so the
    // matching one is overwritten in place.
    match screen
        .projects
        .iter_mut()
        .find(|p| p.track == project.track)
    {
        Some(old) => *old = project,
        None => screen.projects.push(project),
    }
}

/// The screen after an unlink: the project goes, and its track offers a
/// project to link again.
pub fn with_unlinked(screen: &mut BuildScreen, track: Track) {
    screen.projects.retain(|p| p.track != track);
    if !screen.available_tracks.contains(&track) {
        screen.available_tracks.push(track);
    }
}

/// The screen after the profile switch was saved.
pub fn with_shown(screen: &mut BuildScreen, track: Track, show: bool) {
    if let Some(project) = screen.projects.iter_mut().find(|p| p.track == track) {
        project.show_on_profile = show;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use lambdaria_shared::build::MAX_STAGE;

    fn stage(n: u8, state: StageState) -> StageView {
        StageView {
            n,
            state,
            guide: Some(format!("stages/{n}/README.md")),
            title: None,
            summary: None,
            island: None,
        }
    }

    fn passed(n: u8) -> StageView {
        stage(n, StageState::Passed { sha: "abc".into() })
    }

    fn project(track: Track, stages: Vec<StageView>) -> ProjectView {
        ProjectView {
            track,
            repo: RepoRef {
                owner: "lia-dev".into(),
                name: "tickets-rust".into(),
            },
            default_branch: "main".into(),
            linked_at: "2026-12-12T10:00:00Z".into(),
            show_on_profile: false,
            stages,
            incidents: Vec::new(),
            not_offered: Vec::new(),
            last_check: None,
        }
    }

    #[test]
    fn view_model_hides_for_guest() {
        let screen = BuildScreen {
            available_tracks: vec![Track::Rust],
            ..BuildScreen::default()
        };
        // A guest never sees the entry, whatever the tracks offer.
        assert!(!entry_visible(true, Some(&screen), &[Track::Python]));
        assert!(!entry_visible(true, None, &[]));
        // An account sees it when a track has a project to link...
        assert!(entry_visible(false, Some(&screen), &[]));
        // ...or a linked one...
        let linked = BuildScreen {
            projects: vec![project(Track::Rust, Vec::new())],
            ..BuildScreen::default()
        };
        assert!(entry_visible(false, Some(&linked), &[]));
        // ...and not when no track has either, or before the answer.
        assert!(!entry_visible(false, Some(&BuildScreen::default()), &[]));
        assert!(!entry_visible(false, None, &[]));
    }

    #[test]
    fn hidden_for_guest() {
        // The Bench tab is inside the panel, and a guest has no way in,
        // even when exercises exist.
        assert!(!entry_visible(true, None, &[Track::Python]));
        assert!(!entry_visible(
            true,
            Some(&BuildScreen::default()),
            &[Track::Python]
        ));
    }

    /// What the page learns of each track's exercises: Python has some, Java
    /// and Rust none, and the answer about Go did not come.
    #[test]
    fn the_page_counts_the_tracks_with_exercises() {
        let mut benches = Vec::new();
        for (track, answer) in [
            (Track::Python, Ok(true)),
            (Track::Java, Ok(false)),
            (Track::Rust, Ok(false)),
            (Track::Go, Err(ContentError::Network)),
            // The same list in the other language.
            (Track::Python, Ok(true)),
        ] {
            if has_bench(answer) {
                add_bench(&mut benches, track);
            }
        }
        assert_eq!(benches, [Track::Python, Track::Go]);
    }

    #[test]
    fn exercises_stay_in_the_tracks_order_without_repeats() {
        let mut benches = Vec::new();
        let mut expected = Vec::new();
        for track in [
            Track::Go,
            Track::Ruby,
            Track::Java,
            Track::Go,
            Track::Python,
            Track::Java,
            Track::Ruby,
        ] {
            add_bench(&mut benches, track);
            expected.push(track);
            expected.sort();
            expected.dedup();
            assert_eq!(benches, expected);
        }
    }

    #[test]
    fn project_entry_shows_with_workshop_only() {
        let screen = BuildScreen::default();
        // Only workshop exercises: the entry shows...
        assert!(entry_visible(false, Some(&screen), &[Track::Python]));
        // (not before the account's screen is here: the panel needs it)
        assert!(!entry_visible(false, None, &[Track::Python]));
        // ...the panel offers that track, with a dormant project tab.
        assert_eq!(tracks(&screen, &[Track::Python], None), vec![Track::Python]);
        assert_eq!(
            project_tab(&screen, Track::Python, &[Track::Python]),
            ProjectTab::Dormant
        );
        // A track with a project to link is not dormant; a linked one
        // shows its project. The list keeps the game's track order.
        let rust = project(Track::Rust, Vec::new());
        let mixed = BuildScreen {
            projects: vec![rust.clone()],
            available_tracks: vec![Track::Go],
            retry_at: None,
        };
        assert_eq!(
            tracks(&mixed, &[Track::Python, Track::Rust], Some(Track::Go)),
            vec![Track::Python, Track::Go, Track::Rust]
        );
        assert_eq!(project_tab(&mixed, Track::Go, &[]), ProjectTab::NotLinked);
        assert_eq!(
            project_tab(&mixed, Track::Rust, &[]),
            ProjectTab::Linked(&rust)
        );
        // The panel opens on the account's track when it is offered.
        let offered = tracks(&mixed, &[Track::Python], None);
        assert_eq!(pick_track(&offered, Some(Track::Rust)), Some(Track::Rust));
        assert_eq!(pick_track(&offered, Some(Track::Php)), Some(Track::Python));
        assert_eq!(pick_track(&[], Some(Track::Rust)), None);
    }

    #[test]
    fn project_of_other_track_is_not_offered() {
        // Only Rust has a project file; the player is on the Java track.
        let screen = BuildScreen {
            available_tracks: vec![Track::Rust],
            ..BuildScreen::default()
        };
        let java = Some(Track::Java);
        let offered = tracks(&screen, &[], java);
        assert_eq!(offered, vec![Track::Java], "never the Rust project");
        assert_eq!(pick_track(&offered, java), Some(Track::Java));
        // A track the player already linked stays offered next to theirs.
        let linked = BuildScreen {
            projects: vec![project(Track::Rust, Vec::new())],
            available_tracks: vec![Track::Go],
            retry_at: None,
        };
        assert_eq!(tracks(&linked, &[], java), vec![Track::Java, Track::Rust]);
        // On the Rust track itself, its project is offered.
        assert_eq!(tracks(&screen, &[], Some(Track::Rust)), vec![Track::Rust]);
    }

    #[test]
    fn track_without_project_or_exercises_says_so() {
        let screen = BuildScreen {
            available_tracks: vec![Track::Rust],
            ..BuildScreen::default()
        };
        assert_eq!(
            project_tab(&screen, Track::Java, &[Track::Python]),
            ProjectTab::NoProject
        );
        // With exercises it is dormant, and a track with a project file is
        // still to link.
        assert_eq!(
            project_tab(&screen, Track::Go, &[Track::Go]),
            ProjectTab::Dormant
        );
        assert_eq!(
            project_tab(&screen, Track::Rust, &[]),
            ProjectTab::NotLinked
        );
    }

    #[test]
    fn next_stage_is_first_not_passed() {
        let sha = || "abc".to_string();
        let stages = vec![
            passed(0),
            passed(1),
            stage(2, StageState::Failed { sha: sha() }),
            stage(3, StageState::WaitingForIsland { sha: sha() }),
            stage(4, StageState::NotChecked),
        ];
        assert_eq!(next_stage(&stages).map(|s| s.n), Some(2));
        assert_eq!(stages_done(&stages), 2);
        // Waiting for the island is not passed yet: it is next.
        let waiting = vec![
            passed(0),
            stage(1, StageState::WaitingForIsland { sha: sha() }),
        ];
        assert_eq!(next_stage(&waiting).map(|s| s.n), Some(1));
        // Nothing checked: stage 0.
        let fresh: Vec<StageView> = (0..=MAX_STAGE)
            .map(|n| stage(n, StageState::NotChecked))
            .collect();
        assert_eq!(next_stage(&fresh).map(|s| s.n), Some(0));
        assert!(!is_complete(&fresh));
        // All nine passed: no next stage, the portfolio is complete, and
        // the XP is 100 per stage.
        let all: Vec<StageView> = (0..=MAX_STAGE).map(passed).collect();
        assert_eq!(next_stage(&all), None);
        assert!(is_complete(&all));
        assert_eq!(project_xp(&project(Track::Rust, all)), 900);
        assert_eq!(Mark::of(&stages[3].state), Mark::Waiting);
        assert_eq!(Mark::Waiting.key(), "build-stage-waiting");
    }

    #[test]
    fn stage_line_names_the_island() {
        let sha = || "abc".to_string();
        let line = |lang, state| stage_line(lang, &state, Some("HTTP"));
        for state in [
            StageState::Passed { sha: sha() },
            StageState::Failed { sha: sha() },
            StageState::NotChecked,
        ] {
            assert_eq!(
                line(Lang::En, state).as_deref(),
                Some("Follows the HTTP island")
            );
        }
        let waiting = || StageState::WaitingForIsland { sha: sha() };
        assert_eq!(
            line(Lang::En, waiting()).as_deref(),
            Some("Passed; beat the HTTP island to earn the badge.")
        );
        assert_eq!(
            line(Lang::Pt, waiting()).as_deref(),
            Some("Passou; vença a ilha HTTP para ganhar a insígnia.")
        );
        // An older server: no island, and no half sentence.
        assert_eq!(stage_line(Lang::Pt, &waiting(), None), None);
    }

    #[test]
    fn refusal_maps_to_key() {
        let cases = [
            (LinkRefused::BadUrl, "build-refused-bad-url"),
            (LinkRefused::NotFound, "build-refused-not-found"),
            (LinkRefused::Private, "build-refused-private"),
            (LinkRefused::NotYours, "build-refused-not-yours"),
            (
                LinkRefused::WrongTemplate {
                    expected: template(Track::Rust),
                },
                "build-refused-wrong-template",
            ),
            (LinkRefused::AlreadyLinked, "build-refused-already-linked"),
            (LinkRefused::NoProjectForTrack, "build-refused-no-project"),
        ];
        for (refused, key) in cases {
            assert_eq!(link_refusal_key(&refused), key, "{refused:?}");
        }
        let at = "2026-12-21T17:34:00Z".to_string();
        let too_soon = CheckRefused::TooSoon {
            retry_at: at.clone(),
        };
        let busy = CheckRefused::GitHubBusy {
            retry_at: at.clone(),
        };
        assert_eq!(check_refusal_key(&too_soon), "build-too-soon");
        assert_eq!(check_refusal_key(&busy), "build-busy");
        assert_eq!(check_refusal_key(&CheckRefused::Relink), "build-relink");
        assert_eq!(check_retry_at(&busy), Some(at.as_str()));
        assert_eq!(check_retry_at(&CheckRefused::Relink), None);
        // The template the hint and the "Create" link name.
        assert_eq!(
            generate_url(Track::Rust),
            "https://github.com/lambdaria/lambdaria-project-rust/generate"
        );
    }

    #[test]
    fn retry_time_formats_local() {
        // A server time and back.
        let at = unix_seconds("2026-12-21T17:34:05Z").expect("a time");
        assert_eq!(utc_text(at), "2026-12-21T17:34:05Z");
        assert_eq!(unix_seconds("2026-12-21T17:34Z"), Some(at - 5));
        assert_eq!(unix_seconds("1970-01-01T00:00:00Z"), Some(0));
        assert_eq!(unix_seconds("today"), None);
        // Brazil is three hours behind UTC.
        assert_eq!(
            local_hhmm("2026-12-21T17:34:00Z", -180).as_deref(),
            Some("14:34")
        );
        assert_eq!(
            local_hhmm("2026-12-21T17:34:00Z", 0).as_deref(),
            Some("17:34")
        );
        // Across midnight, both ways, and into a new year.
        assert_eq!(
            local_time("2027-01-01T01:15:00Z", -180),
            Some(LocalTime {
                year: 2026,
                month: 12,
                day: 31,
                hour: 22,
                minute: 15
            })
        );
        assert_eq!(
            local_time("2026-12-31T23:30:00Z", 330),
            Some(LocalTime {
                year: 2027,
                month: 1,
                day: 1,
                hour: 5,
                minute: 0
            })
        );
        // Not a server time.
        assert_eq!(local_hhmm("soon", 0), None);
        assert_eq!(local_hhmm("2026-13-01T00:00:00Z", 0), None);
        assert_eq!(local_hhmm("", 0), None);
    }

    #[test]
    fn retry_time_rounds_up_to_next_minute() {
        // An exact minute stays; any second past it is the next minute,
        // so a click at the time shown is never refused again.
        assert_eq!(
            retry_hhmm("2026-12-21T14:32:00Z", 0).as_deref(),
            Some("14:32")
        );
        assert_eq!(
            retry_hhmm("2026-12-21T14:32:01Z", 0).as_deref(),
            Some("14:33")
        );
        assert_eq!(
            retry_hhmm("2026-12-21T14:32:59Z", 0).as_deref(),
            Some("14:33")
        );
        // Into the next day, and in the player's clock.
        assert_eq!(
            retry_hhmm("2026-12-21T23:59:30Z", 0).as_deref(),
            Some("00:00")
        );
        assert_eq!(
            retry_hhmm("2026-12-21T17:34:05Z", -180).as_deref(),
            Some("14:35")
        );
        assert_eq!(retry_hhmm("soon", 0), None);
        // "Last check" keeps the minute it happened in.
        assert_eq!(
            local_hhmm("2026-12-21T14:32:01Z", 0).as_deref(),
            Some("14:32")
        );
    }

    /// Portuguese says "à 01:05", one hour, and "às" for all the others:
    /// zero and thirteen too. The hour is the player's, not the server's.
    #[test]
    fn one_o_clock_has_its_own_article_in_every_build_text() {
        for (utc, offset, pt) in [
            ("01:05", 0, "à 01:05"),
            ("01:59", 0, "à 01:59"),
            ("00:00", 0, "às 00:00"),
            ("00:30", 0, "às 00:30"),
            ("02:00", 0, "às 02:00"),
            ("13:05", 0, "às 13:05"),
            // Brazil is three hours behind UTC.
            ("04:05", -180, "à 01:05"),
            ("01:05", -180, "às 22:05"),
        ] {
            let retry_at = format!("2026-12-21T{utc}:00Z");
            let en = pt.replace("às ", "at ").replace("à ", "at ");
            let last = |lang| last_check_text(lang, &retry_at, offset);
            assert_eq!(
                last(Lang::Pt),
                Some(format!("Última conferência: hoje {pt}"))
            );
            assert_eq!(last(Lang::En), Some(format!("Last check: today {en}")));
            let too_soon = CheckRefused::TooSoon {
                retry_at: retry_at.clone(),
            };
            assert_eq!(
                retry_text(Lang::Pt, &too_soon, offset),
                format!("Você conferiu há pouco. Tente de novo {pt}.")
            );
            assert_eq!(
                retry_text(Lang::En, &too_soon, offset),
                format!("You checked a moment ago. Try again {en}.")
            );
            let busy = CheckRefused::GitHubBusy { retry_at };
            assert_eq!(
                retry_text(Lang::Pt, &busy, offset),
                format!("O GitHub está ocupado agora. Tente de novo {pt}.")
            );
            assert_eq!(
                retry_text(Lang::En, &busy, offset),
                format!("GitHub is busy right now. Try again {en}.")
            );
        }
        // The rounding up to the next minute can reach one o'clock.
        let retry_at = "2026-12-21T00:59:30Z".to_string();
        assert_eq!(
            retry_text(Lang::Pt, &CheckRefused::TooSoon { retry_at }, 0),
            "Você conferiu há pouco. Tente de novo à 01:00."
        );
        assert_eq!(last_check_text(Lang::Pt, "soon", 0), None);
    }

    #[test]
    fn screen_follows_link_check_and_unlink() {
        let mut screen = BuildScreen {
            available_tracks: vec![Track::Rust],
            ..BuildScreen::default()
        };
        let linked = project(Track::Rust, Vec::new());
        with_linked(&mut screen, linked.clone());
        assert_eq!(screen.projects, vec![linked.clone()]);
        assert!(screen.available_tracks.is_empty());
        let checked = project(Track::Rust, vec![passed(0)]);
        with_checked(&mut screen, checked.clone());
        assert_eq!(screen.projects, vec![checked]);
        with_shown(&mut screen, Track::Rust, true);
        assert!(screen.projects[0].show_on_profile);
        with_unlinked(&mut screen, Track::Rust);
        assert!(screen.projects.is_empty());
        assert_eq!(screen.available_tracks, vec![Track::Rust]);
        assert_eq!(
            guide_url(&linked, "stages/2/README.md"),
            "https://github.com/lia-dev/tickets-rust/blob/main/stages/2/README.md"
        );
        assert_eq!(
            issue_url(&linked.repo, 12),
            "https://github.com/lia-dev/tickets-rust/issues/12"
        );
    }

    #[test]
    fn guide_opens_in_the_players_language() {
        let project = project(Track::Rust, Vec::new());
        let blob = "https://github.com/lia-dev/tickets-rust/blob/main";
        for (path, lang, file) in [
            ("stages/0/README.md", Lang::En, "stages/0/README.md"),
            ("stages/0/README.md", Lang::Pt, "stages/0/README.pt.md"),
            ("stages/8/README.md", Lang::En, "stages/8/README.md"),
            ("stages/8/README.md", Lang::Pt, "stages/8/README.pt.md"),
            // Not a Markdown file: no translated name to guess.
            ("stages/8/guide", Lang::Pt, "stages/8/guide"),
        ] {
            let url = guide_url(&project, &guide_file(path, lang));
            assert_eq!(url, format!("{blob}/{file}"));
        }
    }

    #[test]
    fn refresh_sends_one_request_at_a_time() {
        let mut refresh = Refresh::default();
        assert_eq!(refresh.ask(), Some(1));
        assert_eq!(refresh.answered(1, false), (true, None));
        // Opened twice more while one is on its way: one more, after it.
        assert_eq!(refresh.ask(), Some(2));
        assert_eq!((refresh.ask(), refresh.ask()), (None, None));
        assert_eq!(refresh.answered(2, false), (true, Some(3)));
        // The panel wrote meanwhile: the answer is dropped, not the news.
        // Opened again as well: still only one more.
        assert_eq!(refresh.ask(), None);
        assert_eq!(refresh.answered(3, true), (false, Some(4)));
        assert_eq!(refresh.answered(4, false), (true, None));
        // It wrote, and nobody opened the panel again: one more all the same.
        assert_eq!(refresh.ask(), Some(5));
        assert_eq!(refresh.answered(5, true), (false, Some(6)));
    }

    #[test]
    fn a_request_past_its_limit_holds_nothing() {
        let mut refresh = Refresh::default();
        assert_eq!(refresh.ask(), Some(1));
        // Nobody asked meanwhile: nothing is sent, and its late answer is the
        // newest there is, unless the panel wrote.
        assert_eq!(refresh.expired(1), None);
        assert_eq!(refresh.answered(1, true), (false, None));
        assert_eq!(refresh.answered(1, false), (true, None));
        assert_eq!(refresh.ask(), Some(2));
        // Asked meanwhile: the next one goes now.
        assert_eq!(refresh.ask(), None);
        assert_eq!(refresh.expired(2), Some(3));
        // The late answer neither frees request 3 nor uses up the ask.
        assert_eq!(refresh.ask(), None);
        assert_eq!(refresh.answered(2, false), (false, None));
        assert_eq!(refresh.answered(3, false), (true, Some(4)));
        // The timer of an answered request does nothing to the next one.
        assert_eq!(refresh.expired(3), None);
        assert_eq!(refresh.answered(4, false), (true, None));
        assert_eq!(refresh.expired(4), None);
        assert_eq!(refresh.ask(), Some(5));
    }

    #[test]
    fn another_tracks_news_changes_nothing_here() {
        let mut screen = BuildScreen {
            available_tracks: vec![Track::Go, Track::Rust],
            ..BuildScreen::default()
        };
        let before = only(screen.clone(), Track::Go);
        with_linked(&mut screen, project(Track::Rust, Vec::new()));
        assert_eq!(only(screen.clone(), Track::Go), before);
        assert_eq!(only(screen.clone(), Track::Rust).projects, screen.projects);
    }
}
