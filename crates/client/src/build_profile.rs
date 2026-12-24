//! What build mode adds to a profile (M4.5 Task 11), as plain data: the
//! insignias in their order, the project XP line (kept apart from lesson
//! XP) and the repository line, for the profile and for a player
//! card.
//!
//! Nothing here touches the browser, so the rules are tested on the host;
//! `ui/build_profile.rs` draws what these functions decide. The server
//! judges (ADR 041): another player's insignias come from
//! `GET /build/profile/{handle}`, and the account's own are read from the
//! `GET /me/build` screen the game already loaded.

use std::collections::{BTreeMap, HashMap};

use lambdaria_shared::build::{
    BuildProfile, BuildScreen, IncidentState, Insignia, StageState, project_xp,
};
use lambdaria_shared::content::Track;
use lambdaria_shared::protocol::PlayerId;

use crate::build::{is_complete, repo_url};
use crate::i18n::{Arg, Lang, t, t_args};

/// Where an insignia goes in a row: stages first, by number, then the
/// portfolio, then the incidents. Ties (the same stage on two tracks) go
/// in the game's track order, then by incident id.
// Book ch. 6 (match): the rank is a tuple, so comparing two ranks
// compares the kind first, then the number, then the track.
fn rank(insignia: &Insignia) -> (u8, u8, Track, &str) {
    match insignia {
        Insignia::Stage { track, n } => (0, *n, *track, ""),
        Insignia::Portfolio { track } => (1, 0, *track, ""),
        Insignia::Incident { track, id } => (2, 0, *track, id.as_str()),
    }
}

/// Puts `insignias` in the order the profile shows them (see [`rank`]).
pub fn insignia_order(insignias: &mut [Insignia]) {
    // Book ch. 8 (Vec ordering): `sort_by` takes a closure that compares
    // two items; comparing their ranks sorts by kind, then number. The
    // sort is stable, so equal ranks keep their order.
    insignias.sort_by(|a, b| rank(a).cmp(&rank(b)));
}

/// The account's own build profile, read from its project screen as the
/// server counts it: a stage that passed (with its island won) earns its
/// insignia, a finished project its portfolio, a closed incident its own.
/// The repository is the first one whose link the player turned on.
pub fn own_profile(screen: &BuildScreen) -> BuildProfile {
    let mut insignias = Vec::new();
    let mut incident_titles = BTreeMap::new();
    for project in &screen.projects {
        let track = project.track;
        insignias.extend(
            project
                .stages
                .iter()
                .filter(|stage| matches!(stage.state, StageState::Passed { .. }))
                .map(|stage| Insignia::Stage { track, n: stage.n }),
        );
        if is_complete(&project.stages) {
            insignias.push(Insignia::Portfolio { track });
        }
        let closed = project
            .incidents
            .iter()
            .filter(|incident| incident.state == IncidentState::Closed);
        for incident in closed {
            insignias.push(Insignia::Incident {
                track,
                id: incident.id.clone(),
            });
            if let Some(title) = &incident.title {
                incident_titles.insert(incident.id.clone(), title.clone());
            }
        }
    }
    insignia_order(&mut insignias);
    BuildProfile {
        project_xp: project_xp(&insignias),
        insignias,
        repo: screen
            .projects
            .iter()
            .find(|project| project.show_on_profile)
            .map(|project| project.repo.clone()),
        incident_titles,
    }
}

/// Whose profile the section is on: the account's own (in its window) or
/// another player's (on their card).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Whose {
    Own,
    Other,
}

/// The repository line under the insignias.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RepoLine {
    /// The repository's link: its `owner/name` and its page.
    Link { name: String, url: String },
    /// "The repository link is hidden." (only on the account's own profile).
    Hidden,
    /// No line at all (another player who kept the link hidden).
    Nothing,
}

/// The repository line of `profile`: the link only when the owner turned
/// it on (the server leaves `repo` out otherwise). The account's own
/// profile says that it is hidden; another player's card says nothing.
pub fn repo_line(profile: &BuildProfile, whose: Whose) -> RepoLine {
    match (&profile.repo, whose) {
        (Some(repo), _) => RepoLine::Link {
            name: format!("{}/{}", repo.owner, repo.name),
            url: repo_url(repo),
        },
        (None, Whose::Own) => RepoLine::Hidden,
        (None, Whose::Other) => RepoLine::Nothing,
    }
}

/// What another player's card shows of `profile`: nothing for a player you
/// blocked, nor without an insignia.
pub fn on_card(profile: Option<&BuildProfile>, blocked: bool) -> Option<&BuildProfile> {
    // Book ch. 13 (closures): `filter` keeps the value only when true.
    profile.filter(|p| !blocked && shows(Some(p)))
}

/// The repository a report from this player's card covers: the one whose
/// link the card shows.
pub fn reported_repo(profile: Option<&BuildProfile>, blocked: bool) -> Option<String> {
    match repo_line(on_card(profile, blocked)?, Whose::Other) {
        RepoLine::Link { url, .. } => Some(url),
        RepoLine::Hidden | RepoLine::Nothing => None,
    }
}

/// What is known of who a player is, from the last answer about them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Who {
    Account,
    /// No account with a profile: a guest, who cannot be blocked nor
    /// reported (ADR 027). An account between two rooms looks the same.
    Guest,
    /// The request failed, or takes too long: they may be either.
    NoAnswer,
}

/// The build profile of the open card, and the count of cards asked for.
/// Answers come in any order: only the one for the latest ask counts, so a
/// slow answer never lands on the next card, nor on the same player's card
/// opened again, nor in the language left behind.
///
/// Who a player is outlives the card: the same card opened again, or in
/// another language, starts from it.
#[derive(Debug, Default)]
pub struct CardProfiles {
    asked: u64,
    /// The first ask of this connection: a player's number in an older
    /// answer may be someone else's now.
    since: u64,
    /// Whether the server answered the latest ask.
    answered: bool,
    loaded: Option<(PlayerId, BuildProfile)>,
    who: HashMap<PlayerId, Who>,
}

/// How long a card waits for the answer before it stops holding Block and
/// Report back.
pub const CARD_ANSWER_MS: u64 = 4_000;

impl CardProfiles {
    /// The open card, or the page's language, changed: forgets the profile
    /// and voids the answers on their way. Gives the number the answer to
    /// this card must bring back.
    pub fn ask(&mut self) -> u64 {
        self.asked += 1;
        self.answered = false;
        self.loaded = None;
        self.asked
    }

    /// The server's answer to ask number `n`, about player `id`: their
    /// profile, or `None` when there is no account behind the handle.
    ///
    /// Too late for its card, it still says who the player is, when they
    /// have an account: that does not change.
    pub fn answered(&mut self, n: u64, id: PlayerId, profile: Option<BuildProfile>) {
        self.answered_beside(n, id, profile.is_some());
        if n == self.asked {
            self.answered = true;
            let who = profile.as_ref().map_or(Who::Guest, |_| Who::Account);
            self.who.insert(id, who);
            self.loaded = profile.map(|p| (id, p));
        }
    }

    /// An answer that is not for the open card, asked for when `n` was the
    /// latest ask: whether there is an `account` behind player `id`. Without
    /// one nothing is noted, as in [`CardProfiles::no_answer`].
    pub fn answered_beside(&mut self, n: u64, id: PlayerId, account: bool) {
        if self.counts(n) && account {
            self.who.insert(id, Who::Account);
        }
    }

    /// Whether an answer to ask number `n` is still about the same player:
    /// not one asked for before this connection.
    pub fn counts(&self, n: u64) -> bool {
        n >= self.since
    }

    /// Ask number `n`, about player `id`, failed or is late. An answer that
    /// still comes counts as ever; one that came already stands.
    ///
    /// An account is still one. A guest may not be: an account between two
    /// rooms gets the same answer, and must not stay without Block and
    /// Report because of it.
    pub fn no_answer(&mut self, n: u64, id: PlayerId) {
        if n == self.asked && !self.answered && self.who.get(&id) != Some(&Who::Account) {
            self.who.insert(id, Who::NoAnswer);
        }
    }

    /// A new connection: after the server restarted, its numbers name other
    /// players.
    pub fn on_welcome(&mut self) {
        self.who.clear();
        self.since = self.ask();
    }

    /// The number of the latest ask, for a question of who a player is that
    /// is not about the open card.
    pub fn latest(&self) -> u64 {
        self.asked
    }

    /// Player `id` wrote in the chat, which only an account can.
    pub fn wrote(&mut self, id: PlayerId) {
        self.who.insert(id, Who::Account);
    }

    /// Whether player `id` is known to have an account.
    pub fn is_account(&self, id: PlayerId) -> bool {
        self.who.get(&id) == Some(&Who::Account)
    }

    /// Player `id`'s profile, once it is here.
    pub fn of(&self, id: PlayerId) -> Option<&BuildProfile> {
        self.loaded
            .as_ref()
            .filter(|(of, _)| *of == id)
            .map(|(_, profile)| profile)
    }

    /// Whether player `id` is a guest, as the server last said.
    pub fn is_guest(&self, id: PlayerId) -> bool {
        self.who.get(&id) == Some(&Who::Guest)
    }

    /// Whether player `id` is a guest, or was asked about without an answer.
    pub fn may_be_guest(&self, id: PlayerId) -> bool {
        matches!(self.who.get(&id), Some(Who::Guest | Who::NoAnswer))
    }

    /// Whether the first answer about player `id` is still on its way. Not
    /// after it failed: who cannot be asked about can be blocked.
    pub fn is_waiting(&self, id: PlayerId) -> bool {
        !self.who.contains_key(&id)
    }
}

/// Whether the section shows at all: never without an insignia (a guest,
/// or an account that has not earned one yet).
pub fn shows(profile: Option<&BuildProfile>) -> bool {
    profile.is_some_and(|p| !p.insignias.is_empty())
}

/// The project XP line of a player's card. It says "project XP", never
/// plain "XP", so it is not read as lesson XP (ADR 045).
pub fn xp_label(lang: Lang, xp: u32) -> String {
    t_args(
        lang,
        "profile-build-xp-short",
        &[("xp", Arg::Num(i64::from(xp)))],
    )
}

/// The same on the account's own profile, with the count of insignias:
/// "950 project XP · 11 badges".
pub fn own_line(lang: Lang, profile: &BuildProfile) -> String {
    t_args(
        lang,
        "profile-workshop-line",
        &[
            ("xp", Arg::Num(i64::from(profile.project_xp))),
            ("n", Arg::Num(profile.insignias.len() as i64)),
        ],
    )
}

/// The title of the section on a player's card, "Project · 4 badges".
pub fn card_title(lang: Lang, n: usize) -> String {
    t_args(lang, "card-workshop", &[("n", Arg::Num(n as i64))])
}

/// What a screen reader says for an insignia: its stage and track, the
/// track's portfolio or the incident, and "not earned yet" when grey.
/// `title` is the incident's, in the player's language; without one the
/// label names no incident, as its id means nothing to a player.
pub fn insignia_label(
    lang: Lang,
    insignia: &Insignia,
    title: Option<&str>,
    earned: bool,
) -> String {
    let track_name = |track: &Track| t(lang, &format!("track-{}", track.id()));
    let name = match insignia {
        Insignia::Stage { track, n } => t_args(
            lang,
            "insignia-stage",
            &[
                ("n", Arg::Num(i64::from(*n))),
                ("title", Arg::Text(&track_name(track))),
            ],
        ),
        Insignia::Portfolio { track } => t_args(
            lang,
            "insignia-portfolio",
            &[("track", Arg::Text(&track_name(track)))],
        ),
        // Book ch. 6 (`Option` in a match): the two cases are two texts.
        Insignia::Incident { .. } => match title {
            Some(title) => t_args(lang, "insignia-incident", &[("title", Arg::Text(title))]),
            None => t(lang, "insignia-incident-untitled"),
        },
    };
    if earned {
        name
    } else {
        t_args(lang, "insignia-unearned", &[("name", Arg::Text(&name))])
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use lambdaria_shared::build::{IncidentView, MAX_STAGE, ProjectView, RepoRef, StageView};

    fn project(track: Track, passed: u8, closed: &[&str]) -> ProjectView {
        ProjectView {
            track,
            repo: RepoRef {
                owner: "lia-dev".into(),
                name: format!("tickets-{}", track.id()),
            },
            default_branch: "main".into(),
            linked_at: "2026-12-12T10:00:00Z".into(),
            show_on_profile: false,
            stages: (0..=MAX_STAGE)
                .map(|n| StageView {
                    n,
                    state: if n < passed {
                        StageState::Passed { sha: "abc".into() }
                    } else {
                        StageState::NotChecked
                    },
                    guide: None,
                    title: None,
                    summary: None,
                    island: None,
                })
                .collect(),
            incidents: closed
                .iter()
                .map(|id| IncidentView {
                    id: id.to_string(),
                    needs_stage: 3,
                    state: IncidentState::Closed,
                    title: None,
                    summary: None,
                    link: None,
                    closed_issue: None,
                })
                .collect(),
            not_offered: Vec::new(),
            last_check: None,
        }
    }

    fn stage(track: Track, n: u8) -> Insignia {
        Insignia::Stage { track, n }
    }

    #[test]
    fn insignia_order_stages_then_portfolio_then_incidents() {
        let incident = |id: &str| Insignia::Incident {
            track: Track::Rust,
            id: id.into(),
        };
        let mut row = vec![
            incident("slow-query"),
            Insignia::Portfolio { track: Track::Rust },
            stage(Track::Rust, 8),
            incident("leaky-cache"),
            stage(Track::Rust, 0),
            stage(Track::Python, 3),
            stage(Track::Rust, 3),
        ];
        insignia_order(&mut row);
        assert_eq!(
            row,
            vec![
                stage(Track::Rust, 0),
                stage(Track::Python, 3),
                stage(Track::Rust, 3),
                stage(Track::Rust, 8),
                Insignia::Portfolio { track: Track::Rust },
                incident("leaky-cache"),
                incident("slow-query"),
            ]
        );
        // The account's own profile comes out in the same order: a whole
        // project, its portfolio and its fixed incident.
        let screen = BuildScreen {
            projects: vec![project(Track::Rust, MAX_STAGE + 1, &["slow-query"])],
            ..BuildScreen::default()
        };
        let own = own_profile(&screen);
        assert_eq!(own.insignias.len(), 11);
        assert_eq!(own.insignias[0], stage(Track::Rust, 0));
        assert_eq!(own.insignias[9], Insignia::Portfolio { track: Track::Rust });
        assert_eq!(own.insignias[10], incident("slow-query"));
    }

    #[test]
    fn xp_label_is_separate_from_lesson_xp() {
        // Project XP counts insignias only: 100 a stage, 50 an incident.
        let screen = BuildScreen {
            projects: vec![project(Track::Rust, MAX_STAGE + 1, &["slow-query"])],
            ..BuildScreen::default()
        };
        let own = own_profile(&screen);
        assert_eq!(own.project_xp, 950);
        // The own profile and a card both name it project XP, never bare
        // XP.
        assert_eq!(own_line(Lang::En, &own), "950 project XP · 11 badges");
        assert_eq!(own_line(Lang::Pt, &own), "950 XP de projeto · 11 insígnias");
        let first = BuildProfile {
            insignias: vec![stage(Track::Rust, 0)],
            project_xp: 100,
            ..BuildProfile::default()
        };
        assert_eq!(own_line(Lang::En, &first), "100 project XP · 1 badge");
        assert_eq!(own_line(Lang::Pt, &first), "100 XP de projeto · 1 insígnia");
        assert_eq!(xp_label(Lang::En, 400), "Project XP: 400");
        assert_eq!(xp_label(Lang::Pt, 400), "XP de projeto: 400");
        assert_eq!(card_title(Lang::En, 1), "Project · 1 badge");
        assert_eq!(card_title(Lang::En, 4), "Project · 4 badges");
        assert_eq!(card_title(Lang::Pt, 1), "Projeto · 1 insígnia");
        assert_eq!(card_title(Lang::Pt, 11), "Projeto · 11 insígnias");
        // Nothing earned yet: no section, as for a guest.
        let fresh = BuildScreen {
            projects: vec![project(Track::Rust, 0, &[])],
            ..BuildScreen::default()
        };
        assert!(!shows(Some(&own_profile(&fresh))));
        assert!(!shows(None));
        assert!(shows(Some(&own_profile(&screen))));
        assert_eq!(
            insignia_label(Lang::En, &stage(Track::Rust, 3), None, true),
            "Stage 3 badge: Rust"
        );
        assert_eq!(
            insignia_label(
                Lang::En,
                &Insignia::Portfolio { track: Track::Rust },
                None,
                false
            ),
            "Rust portfolio badge (not earned yet)"
        );
    }

    #[test]
    fn incident_insignia_says_the_title() {
        let mut screen = BuildScreen {
            projects: vec![project(Track::Rust, 5, &["slow-query", "leaky-cache"])],
            ..BuildScreen::default()
        };
        screen.projects[0].incidents[0].title = Some("The slow list".into());
        let own = own_profile(&screen);
        let labels = |lang, profile: &BuildProfile| {
            profile
                .insignias
                .iter()
                .filter(|i| matches!(i, Insignia::Incident { .. }))
                .map(|i| insignia_label(lang, i, profile.incident_title(i), true))
                .collect::<Vec<_>>()
        };
        // The second came from a server older than the titles.
        assert_eq!(
            labels(Lang::En, &own),
            ["Incident badge", "Incident badge: The slow list"]
        );
        // Another player's, as the server's profile brings it.
        let card = |titles: &str| -> BuildProfile {
            serde_json::from_str(&format!(
                r#"{{"insignias":[{{"kind":"incident","track":"rust","id":"slow-query"}}],
                    "project_xp":50{titles}}}"#
            ))
            .unwrap()
        };
        assert_eq!(
            labels(
                Lang::Pt,
                &card(r#","incident_titles":{"slow-query":"A lista lenta"}"#)
            ),
            ["Insígnia de incidente: A lista lenta"]
        );
        assert_eq!(labels(Lang::Pt, &card("")), ["Insígnia de incidente"]);
    }

    #[test]
    fn repo_link_only_when_shown() {
        let mut screen = BuildScreen {
            projects: vec![project(Track::Rust, 2, &[])],
            ..BuildScreen::default()
        };
        // Kept hidden: the own profile says so, a card says nothing, and a
        // report has no link to cover.
        let hidden = own_profile(&screen);
        assert_eq!(hidden.repo, None);
        assert_eq!(repo_line(&hidden, Whose::Own), RepoLine::Hidden);
        assert_eq!(repo_line(&hidden, Whose::Other), RepoLine::Nothing);
        assert_eq!(reported_repo(Some(&hidden), false), None);
        assert_eq!(reported_repo(None, false), None);
        // Turned on: the link, on both, and the report covers it.
        screen.projects[0].show_on_profile = true;
        let shown = own_profile(&screen);
        let link = RepoLine::Link {
            name: "lia-dev/tickets-rust".into(),
            url: "https://github.com/lia-dev/tickets-rust".into(),
        };
        assert_eq!(repo_line(&shown, Whose::Own), link);
        assert_eq!(repo_line(&shown, Whose::Other), link);
        assert_eq!(
            reported_repo(Some(&shown), false).as_deref(),
            Some("https://github.com/lia-dev/tickets-rust")
        );
        // A card that shows no link sends none: a blocked player's, and
        // one with no insignia, whose section is not drawn at all.
        assert_eq!(reported_repo(Some(&shown), true), None);
        let bare = BuildProfile {
            insignias: Vec::new(),
            ..shown
        };
        assert_eq!(reported_repo(Some(&bare), false), None);
    }

    const BIA: PlayerId = PlayerId(2);
    const ENZO: PlayerId = PlayerId(5);

    fn with_xp(project_xp: u32) -> Option<BuildProfile> {
        Some(BuildProfile {
            project_xp,
            ..BuildProfile::default()
        })
    }

    fn xp(profiles: &CardProfiles, id: PlayerId) -> Option<u32> {
        profiles.of(id).map(|p| p.project_xp)
    }

    // Board row 906: Bia's card, then Enzo's before her answer came.
    #[test]
    fn a_late_answer_does_not_replace_the_open_cards() {
        let mut p = CardProfiles::default();
        let bia = p.ask();
        let enzo = p.ask();
        p.answered(enzo, ENZO, with_xp(50));
        p.answered(bia, BIA, with_xp(10));
        assert_eq!(xp(&p, ENZO), Some(50));
        assert_eq!(xp(&p, BIA), None);
        // The other order too: hers first, and it shows on no card.
        let bia = p.ask();
        let enzo = p.ask();
        p.answered(bia, BIA, with_xp(10));
        assert_eq!((xp(&p, BIA), xp(&p, ENZO)), (None, None));
        p.answered(enzo, ENZO, with_xp(50));
        assert_eq!(xp(&p, ENZO), Some(50));
    }

    // Bia, Enzo and Bia again; the first answer is about the right player
    // but from the first opening. A new language asks again the same way.
    #[test]
    fn only_the_last_opening_or_language_counts() {
        let mut p = CardProfiles::default();
        let first = p.ask();
        p.ask();
        let last = p.ask();
        p.answered(last, BIA, with_xp(20));
        p.answered(first, BIA, with_xp(10));
        assert_eq!(xp(&p, BIA), Some(20));
        let english = p.ask();
        assert_eq!(xp(&p, BIA), None, "nothing in the old language");
        p.answered(last, BIA, with_xp(20));
        assert_eq!(xp(&p, BIA), None);
        p.answered(english, BIA, with_xp(30));
        assert_eq!(xp(&p, BIA), Some(30));
    }

    #[test]
    fn a_closed_card_takes_no_answer() {
        let mut p = CardProfiles::default();
        let bia = p.ask();
        // Closing asks for nothing, and voids the answer on its way.
        p.ask();
        p.answered(bia, BIA, with_xp(10));
        assert_eq!(xp(&p, BIA), None);
    }

    /// Board row 967: the card asked, was closed and opened again before
    /// the answer. It is too late for the first card, but says who they are;
    /// not after a new connection, where the number may be someone else's.
    #[test]
    fn a_late_answer_still_tells_an_account() {
        let id = PlayerId(3);
        let mut p = CardProfiles::default();
        let first = p.ask();
        p.no_answer(first, id);
        let second = p.ask();
        p.answered(first, id, Some(BuildProfile::default()));
        assert!(p.is_account(id));
        assert_eq!(p.of(id), None, "the second card's own is on its way");
        p.no_answer(second, id);
        assert!(p.is_account(id), "a failure takes nothing back");

        p.on_welcome();
        assert!(!p.is_account(id));
        p.answered(second, id, Some(BuildProfile::default()));
        assert!(!p.is_account(id), "asked before the new connection");
        // A question beside the card, and a chat line.
        p.answered_beside(p.latest(), id, false);
        assert!(p.is_waiting(id));
        p.answered_beside(p.latest(), id, true);
        assert!(p.is_account(id));
        p.wrote(PlayerId(4));
        assert!(p.is_account(PlayerId(4)));
    }

    #[test]
    fn a_guest_is_known_by_the_answer_only() {
        let mut p = CardProfiles::default();
        let n = p.ask();
        assert!(!p.is_guest(BIA) && p.is_waiting(BIA), "while it loads");
        p.answered(n, BIA, None);
        assert!(p.is_guest(BIA));
        assert!(!p.is_guest(ENZO) && p.is_waiting(ENZO), "said of Bia only");
        assert_eq!(xp(&p, BIA), None);
        // An account with nothing earned yet is no guest.
        let n = p.ask();
        p.answered(n, ENZO, with_xp(0));
        assert!(!p.is_guest(ENZO) && !p.is_waiting(ENZO));
    }

    // Another language or a second opening asks again, but who they are is
    // known by then; only the profile, with its texts, is not.
    #[test]
    fn who_a_player_is_outlives_the_card() {
        let mut p = CardProfiles::default();
        let n = p.ask();
        p.answered(n, BIA, None);
        p.ask();
        assert!(p.is_guest(BIA) && !p.is_waiting(BIA));
        let n = p.ask();
        p.answered(n, ENZO, with_xp(50));
        let n = p.ask();
        assert_eq!(xp(&p, ENZO), None);
        assert!(!p.is_waiting(ENZO));
        // Nor does a failure take back an account.
        p.no_answer(n, ENZO);
        assert!(!p.is_guest(ENZO) && !p.may_be_guest(ENZO));
        // Another connection: the same number may be someone else.
        p.on_welcome();
        assert!(p.is_waiting(BIA) && p.is_waiting(ENZO));
    }

    // An account between two rooms gets the answer a guest gets. When the
    // next request fails, it must not stay without Block and Report.
    #[test]
    fn a_failure_does_not_keep_a_guest_remembered() {
        let mut p = CardProfiles::default();
        let n = p.ask();
        p.answered(n, BIA, None);
        // The four seconds end after the answer: they change nothing.
        p.no_answer(n, BIA);
        assert!(p.is_guest(BIA), "answered in time");
        let n = p.ask();
        assert!(p.is_guest(BIA), "until this request ends");
        p.no_answer(n, BIA);
        assert!(!p.is_guest(BIA) && !p.is_waiting(BIA));
        assert!(p.may_be_guest(BIA));
        // Every new answer replaces what was known, also a late one.
        p.answered(n, BIA, with_xp(10));
        assert!(!p.is_guest(BIA) && !p.may_be_guest(BIA));
        let n = p.ask();
        p.answered(n, BIA, None);
        assert!(p.is_guest(BIA));
        let n = p.ask();
        p.answered(n, BIA, with_xp(10));
        p.no_answer(n, BIA);
        assert!(!p.may_be_guest(BIA));
    }

    #[test]
    fn a_failed_or_late_request_ends_the_wait() {
        let mut p = CardProfiles::default();
        let old = p.ask();
        let n = p.ask();
        p.no_answer(old, BIA);
        assert!(p.is_waiting(BIA), "about the card before");
        p.no_answer(n, BIA);
        assert!(!p.is_waiting(BIA) && !p.is_guest(BIA));
        // Opened again: still not held back.
        let n = p.ask();
        assert!(!p.is_waiting(BIA));
        // The answer comes after all.
        p.answered(n, BIA, None);
        assert!(p.is_guest(BIA));
    }
}
