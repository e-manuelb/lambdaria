//! The on-call incidents, which the screen calls "tickets" (M4.5 Task 20),
//! as plain data: where each one stands on the player's list, which one
//! "Give me a ticket" asks for, and the Fluent key of each state and refusal.
//!
//! Nothing here touches the browser, so every rule is tested on the host;
//! `ui/incidents.rs` draws what these functions decide. Whether an offer
//! is allowed is the server's decision (ADR 044): "available" here only
//! says what to show and what to ask for.

use lambdaria_shared::build::{
    BuildScreen, IncidentState, IncidentView, OfferRefused, ProjectView, StageState,
};
use lambdaria_shared::content::Track;

use crate::sorting::sorted;

/// Where an incident stands on the list.
// Book ch. 6 (enums with data): each state carries only what its row needs,
// so a locked row cannot have an issue number by mistake.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RowState {
    /// Fixed. The issue's number, when the server knows it.
    Closed { issue: Option<u32> },
    /// The issue is in the repository, and the fix is not proven yet.
    Open { issue: u32 },
    /// Offered: GitHub's filled-in page is one click away. `None` from a
    /// server that does not send the address yet.
    Offered { link: Option<String> },
    /// Not offered yet, and its stage passed.
    Available,
    /// Not offered yet, and its stage has not passed.
    Locked,
}

impl RowState {
    /// The state's label; an available incident has none, since there is
    /// nothing to tell the player about it yet.
    // Book ch. 6 (match): one arm per variant and no `_` arm, so a new
    // state does not compile until it has its text.
    pub fn key(&self) -> Option<&'static str> {
        match self {
            RowState::Closed { .. } => Some("oncall-state-closed"),
            RowState::Open { .. } => Some("oncall-state-open"),
            RowState::Offered { .. } => Some("oncall-state-offered"),
            RowState::Available => None,
            RowState::Locked => Some("oncall-state-locked"),
        }
    }
}

/// One line of the list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row {
    pub id: String,
    pub title: String,
    /// What people see going wrong; `None` from an older server.
    pub summary: Option<String>,
    pub needs_stage: u8,
    pub state: RowState,
}

/// Whether stage `n` has its insignia. One that passed but waits for its
/// island does not count, as on the server.
fn stage_passed(project: &ProjectView, n: u8) -> bool {
    project
        .stages
        .iter()
        .any(|stage| stage.n == n && matches!(stage.state, StageState::Passed { .. }))
}

/// Every incident of the project, in the order the list shows them: fixed,
/// open, offered, available, then locked.
pub fn rows(project: &ProjectView) -> Vec<Row> {
    let seen = project.incidents.iter().map(|incident| Row {
        id: incident.id.clone(),
        // Book ch. 6 (`Option`): an older server sends no title; the id is
        // still a readable name for it.
        title: incident
            .title
            .clone()
            .unwrap_or_else(|| incident.id.clone()),
        summary: incident.summary.clone(),
        needs_stage: incident.needs_stage,
        state: match incident.state {
            IncidentState::Closed => RowState::Closed {
                issue: incident.closed_issue,
            },
            IncidentState::Open { issue } => RowState::Open { issue },
            IncidentState::Offered => RowState::Offered {
                link: incident.link.clone(),
            },
        },
    });
    let unseen = project.not_offered.iter().map(|incident| Row {
        id: incident.id.clone(),
        title: incident.title.clone(),
        summary: incident.summary.clone(),
        needs_stage: incident.needs_stage,
        state: if stage_passed(project, incident.needs_stage) {
            RowState::Available
        } else {
            RowState::Locked
        },
    });
    let rows: Vec<Row> = seen.chain(unseen).collect();
    // `sorted` is stable: rows of the same state keep the catalog's order.
    sorted(rows, |row| {
        let rank = match row.state {
            RowState::Closed { .. } => 0,
            RowState::Open { .. } => 1,
            RowState::Offered { .. } => 2,
            RowState::Available => 3,
            RowState::Locked => 4,
        };
        [rank, 0, 0, 0]
    })
}

/// The incident "Give me a ticket" asks for: the first available one.
/// `None` when everything left is locked or nothing is left.
pub fn first_available(rows: &[Row]) -> Option<&Row> {
    // Book ch. 13 (iterators): `find` stops at the first item the closure
    // says yes to and lends it back, or gives `None` at the end.
    rows.iter().find(|row| row.state == RowState::Available)
}

/// The stage to pass for a first incident, when every incident is locked:
/// the lowest one. `None` when the player already has an incident or could
/// get one now, and when the catalog has no incident at all.
pub fn first_stage_needed(rows: &[Row]) -> Option<u8> {
    if rows.iter().any(|row| row.state != RowState::Locked) {
        return None;
    }
    rows.iter().map(|row| row.needs_stage).min()
}

/// The Fluent key that says why there is no incident to give, for a list
/// with none available. Passing a stage only helps when the track has
/// incidents at all.
pub fn none_left_key(rows: &[Row]) -> &'static str {
    if rows.is_empty() {
        "oncall-no-catalog"
    } else {
        "oncall-none-left"
    }
}

/// The Fluent key that explains a refused offer.
pub fn offer_refusal_key(refused: &OfferRefused) -> &'static str {
    match refused {
        OfferRefused::StageNotPassed { .. } => "oncall-empty",
        // The list on the screen was older than the server's.
        OfferRefused::NoIncident | OfferRefused::AlreadyClosed => "oncall-stale",
    }
}

/// The screen after an offer went through: incident `id` of `track` is
/// offered now, with the page the server answered.
pub fn with_offered(screen: &mut BuildScreen, track: Track, id: &str, url: String) {
    let Some(project) = screen.projects.iter_mut().find(|p| p.track == track) else {
        return;
    };
    let Some(at) = project.not_offered.iter().position(|i| i.id == id) else {
        return;
    };
    // Book ch. 4 (ownership): `remove` hands the preview over, so its
    // texts move into the new view without a copy.
    let preview = project.not_offered.remove(at);
    project.incidents.push(IncidentView {
        id: preview.id,
        needs_stage: preview.needs_stage,
        state: IncidentState::Offered,
        title: Some(preview.title),
        summary: preview.summary,
        link: Some(url),
        closed_issue: None,
    });
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use lambdaria_shared::build::{IncidentPreview, RepoRef, StageView};

    pub(crate) fn preview(id: &str, needs_stage: u8) -> IncidentPreview {
        IncidentPreview {
            id: id.into(),
            title: format!("Title of {id}"),
            needs_stage,
            summary: Some(format!("Summary of {id}")),
        }
    }

    pub(crate) fn view(id: &str, state: IncidentState) -> IncidentView {
        IncidentView {
            id: id.into(),
            needs_stage: 0,
            state,
            title: Some(format!("Title of {id}")),
            summary: Some(format!("Summary of {id}")),
            link: None,
            closed_issue: None,
        }
    }

    /// A project with stage 0 passed, 1 waiting for its island, 2 failed
    /// and 3 not checked.
    pub(crate) fn project(
        incidents: Vec<IncidentView>,
        not_offered: Vec<IncidentPreview>,
    ) -> ProjectView {
        let sha = || "abc".to_string();
        let states = [
            StageState::Passed { sha: sha() },
            StageState::WaitingForIsland { sha: sha() },
            StageState::Failed { sha: sha() },
            StageState::NotChecked,
        ];
        ProjectView {
            track: Track::Rust,
            repo: RepoRef {
                owner: "lia-dev".into(),
                name: "tickets-rust".into(),
            },
            default_branch: "main".into(),
            linked_at: "2026-12-12T10:00:00Z".into(),
            show_on_profile: false,
            stages: (0..)
                .zip(states)
                .map(|(n, state)| StageView {
                    n,
                    state,
                    guide: None,
                    title: None,
                    summary: None,
                    island: None,
                })
                .collect(),
            incidents,
            not_offered,
            last_check: None,
        }
    }

    fn ids(rows: &[Row]) -> Vec<&str> {
        rows.iter().map(|row| row.id.as_str()).collect()
    }

    #[test]
    fn available_needs_stage() {
        let previews = (0..=4).map(|n| preview(&format!("s{n}"), n)).collect();
        let rows = rows(&project(Vec::new(), previews));
        let states: Vec<_> = rows.iter().map(|row| row.state.clone()).collect();
        // Only a stage with its insignia unlocks; stage 4 is not even in
        // the project.
        assert_eq!(states[0], RowState::Available);
        assert!(states[1..].iter().all(|s| *s == RowState::Locked));
        assert_eq!(first_stage_needed(&rows), None);
        // Everything locked: the lowest stage is the one to pass.
        assert_eq!(first_stage_needed(&rows[2..]), Some(2));
        assert_eq!(first_stage_needed(&[]), None);
    }

    #[test]
    fn give_me_picks_first_unoffered() {
        let mut screen = BuildScreen {
            projects: vec![project(
                vec![view("aa", IncidentState::Offered)],
                vec![preview("bb", 3), preview("cc", 0), preview("dd", 0)],
            )],
            ..BuildScreen::default()
        };
        let next = |screen: &BuildScreen| {
            first_available(&rows(&screen.projects[0])).map(|row| row.id.clone())
        };
        // "aa" is offered and "bb" is locked.
        assert_eq!(next(&screen).as_deref(), Some("cc"));
        with_offered(&mut screen, Track::Rust, "cc", "https://page".into());
        assert_eq!(next(&screen).as_deref(), Some("dd"));
        let offered = &rows(&screen.projects[0])[1];
        assert_eq!(
            (offered.id.as_str(), offered.title.as_str()),
            ("cc", "Title of cc")
        );
        // The row built after the offer keeps the preview's summary.
        assert_eq!(offered.summary.as_deref(), Some("Summary of cc"));
        assert_eq!(
            offered.state,
            RowState::Offered {
                link: Some("https://page".into())
            }
        );
        with_offered(&mut screen, Track::Rust, "dd", "https://page".into());
        assert_eq!(next(&screen), None);

        // An answer for an incident or a track that is gone changes
        // nothing.
        let before = screen.clone();
        with_offered(&mut screen, Track::Rust, "cc", "https://other".into());
        with_offered(&mut screen, Track::Go, "bb", "https://other".into());
        assert_eq!(screen, before);
    }

    #[test]
    fn empty_catalog_has_its_own_text() {
        let empty = rows(&project(Vec::new(), Vec::new()));
        assert_eq!(none_left_key(&empty), "oncall-no-catalog");
        // One offered and one locked: none left to give, but passing a
        // stage unlocks more.
        let left = rows(&project(
            vec![view("aa", IncidentState::Offered)],
            vec![preview("bb", 3)],
        ));
        assert_eq!(first_available(&left), None);
        assert_eq!(none_left_key(&left), "oncall-none-left");
    }

    #[test]
    fn every_state_has_its_summary() {
        let incidents = vec![
            view("closed", IncidentState::Closed),
            view("open", IncidentState::Open { issue: 15 }),
            view("offered", IncidentState::Offered),
        ];
        let previews = vec![preview("available", 0), preview("locked", 3)];
        let mut project = project(incidents, previews);
        for row in rows(&project) {
            assert_eq!(row.summary, Some(format!("Summary of {}", row.id)));
        }

        // An older server sends none, and nothing stands in for it.
        project.incidents[0].summary = None;
        project.not_offered[0].summary = None;
        let without: Vec<String> = rows(&project)
            .into_iter()
            .filter(|row| row.summary.is_none())
            .map(|row| row.id)
            .collect();
        assert_eq!(without, ["closed", "available"]);
    }

    #[test]
    fn states_map_to_keys() {
        let mut closed = view("closed", IncidentState::Closed);
        closed.closed_issue = Some(12);
        let mut untitled = view("offered", IncidentState::Offered);
        untitled.title = None;
        let list = rows(&project(
            vec![
                untitled,
                view("open", IncidentState::Open { issue: 15 }),
                closed,
            ],
            vec![preview("locked", 3), preview("available", 0)],
        ));
        assert_eq!(
            ids(&list),
            ["closed", "open", "offered", "available", "locked"]
        );
        assert_eq!(list[0].state, RowState::Closed { issue: Some(12) });
        assert_eq!(list[1].state, RowState::Open { issue: 15 });
        assert_eq!(list[2].title, "offered", "no title: the id");
        let keys: Vec<_> = list.iter().map(|row| row.state.key()).collect();
        assert_eq!(
            keys,
            [
                Some("oncall-state-closed"),
                Some("oncall-state-open"),
                Some("oncall-state-offered"),
                None,
                Some("oncall-state-locked"),
            ]
        );

        assert_eq!(
            offer_refusal_key(&OfferRefused::StageNotPassed { needs_stage: 3 }),
            "oncall-empty"
        );
        for stale in [OfferRefused::NoIncident, OfferRefused::AlreadyClosed] {
            assert_eq!(offer_refusal_key(&stale), "oncall-stale");
        }
    }
}
