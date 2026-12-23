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

use std::collections::BTreeMap;

use lambdaria_shared::build::{
    BuildProfile, BuildScreen, IncidentState, Insignia, StageState, project_xp,
};
use lambdaria_shared::content::Track;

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

/// The repository a report about this player covers, when their card
/// shows its link.
pub fn reported_repo(profile: Option<&BuildProfile>) -> Option<String> {
    match repo_line(profile?, Whose::Other) {
        RepoLine::Link { url, .. } => Some(url),
        RepoLine::Hidden | RepoLine::Nothing => None,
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
        assert_eq!(reported_repo(Some(&hidden)), None);
        assert_eq!(reported_repo(None), None);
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
            reported_repo(Some(&shown)).as_deref(),
            Some("https://github.com/lia-dev/tickets-rust")
        );
    }
}
