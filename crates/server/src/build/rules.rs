//! The decisions behind the build routes, apart from HTTP and the
//! database: whether a repository may be linked (spec §3.4), what a check
//! saves, and what the screen and the profile show (spec §6–§7).
//!
//! Nothing here writes progress, lesson XP, ratings or gates: a build
//! result is shown, never used to open anything (ADR 045).

use std::collections::{BTreeSet, HashMap};

use lambdaria_content::project::TrackProject;
use lambdaria_shared::build::{
    BuildProfile, CheckRun, IncidentState, Insignia, LinkRefused, MAX_STAGE, RepoRef, StageMap,
    StageState, StageView, earned, incident_check_name, passing_stages, project_xp,
    stage_check_name,
};
use lambdaria_shared::content::{IslandRef, Track};
use lambdaria_shared::lesson::Outline;
use lambdaria_shared::progress::Progress;

use super::github::{Issue, Repo};
use super::store::{
    NewResult, ProfileProject, ResultKind, STATUS_FIXED, STATUS_OPEN, STATUS_PASSED, StoredResult,
};

/// The workflow file every stage check run must come from; a run with a
/// stage's name from any other file does not count.
pub(crate) const LAMBDARIA_WORKFLOW: &str = ".github/workflows/lambdaria.yml";

/// The status a stage gets when its latest check run did not pass.
pub(crate) const STATUS_FAILED: &str = "failed";

/// Whether `repo` may be linked by the account whose GitHub user id is
/// `github_user` (`None`: the account has no GitHub identity), for a
/// track whose template is `expected_template`.
// Book ch. 9 (Result): each rule returns its `Err` early, in the order
// the player fixes them: visibility, owner, then template.
pub(crate) fn check_link(
    repo: &Repo,
    github_user: Option<i64>,
    expected_template: &str,
) -> Result<(), LinkRefused> {
    if repo.private {
        return Err(LinkRefused::Private);
    }
    if github_user != Some(repo.owner_id) {
        return Err(LinkRefused::NotYours);
    }
    if repo.template.as_deref() != Some(expected_template) {
        return Err(LinkRefused::WrongTemplate {
            expected: expected_template.to_string(),
        });
    }
    Ok(())
}

/// The islands `progress` has won: every boss beaten, and at least one
/// boss (an island with nothing to beat is never won, as in
/// `open_islands`).
pub(crate) fn islands_won(outline: &Outline, progress: &Progress) -> BTreeSet<IslandRef> {
    outline
        .tracks
        .iter()
        .flat_map(|track| &track.islands)
        .filter(|island| {
            !island.bosses.is_empty()
                && island
                    .bosses
                    .iter()
                    .all(|boss| progress.bosses.contains(&boss.id))
        })
        .map(|island| island.island.clone())
        .collect()
}

/// Which island each stage of `track`'s project follows.
pub(crate) fn stage_map(track: Track, project: &TrackProject) -> StageMap {
    StageMap {
        track,
        islands: project
            .stages
            .iter()
            .map(|stage| (stage.n, stage.island.clone()))
            .collect(),
    }
}

/// What a check saves, from the check runs of the default branch's head:
/// one result per stage that has a finished run from an accepted suite
/// (`passed` or `failed`, with its commit). A stage with no such run gets
/// nothing, so its last result stays.
pub(crate) fn stage_results(runs: &[CheckRun], accepted_suites: &BTreeSet<u64>) -> Vec<NewResult> {
    let accepted = |suite: u64| accepted_suites.contains(&suite);
    let passing = passing_stages(runs, accepted);
    (0..=MAX_STAGE)
        .filter_map(|n| {
            let name = stage_check_name(n);
            // The commit of a finished, accepted run of this stage.
            let run = runs.iter().find(|run| {
                run.name == name && accepted(run.check_suite_id) && run.conclusion.is_some()
            })?;
            let status = if passing.contains(&n) {
                STATUS_PASSED
            } else {
                STATUS_FAILED
            };
            Some(NewResult {
                kind: ResultKind::Stage,
                item: n.to_string(),
                status: status.to_string(),
                commit_sha: Some(run.head_sha.clone()),
                issue_number: None,
                offered_at_now: false,
            })
        })
        .collect()
}

/// An incident offered and not fixed yet: a check must read its issue.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct WaitingIncident<'a> {
    pub(crate) id: &'a str,
    /// When it was first offered (RFC 3339, UTC, whole seconds).
    pub(crate) offered_at: &'a str,
}

/// The incidents among `results` that are offered or open. While there is
/// none, a check does not ask GitHub for issues.
// Book ch. 13 (iterators): a chain that filters, then borrows the two
// fields the rule needs; nothing is copied.
pub(crate) fn waiting_incidents(results: &[StoredResult]) -> Vec<WaitingIncident<'_>> {
    results
        .iter()
        .filter(|result| result.kind == ResultKind::Incident && result.status != STATUS_FIXED)
        .filter_map(|result| {
            Some(WaitingIncident {
                id: &result.item,
                offered_at: result.offered_at.as_deref()?,
            })
        })
        .collect()
}

/// What a check saves for the waiting incidents (the close rule, spec §9).
///
/// An incident's issues are those tied to its exact id (by the label, or by
/// the owner's marker: see [`Issue::incidents`]), created after the offer.
/// It is fixed when one of them is closed and the latest accepted run of
/// its check, on the default branch's head, passed and started after that
/// issue was created. With an issue but no such proof it is open. With no
/// issue it gets nothing, so its saved state stays.
pub(crate) fn incident_results(
    waiting: &[WaitingIncident<'_>],
    issues: &[Issue],
    runs: &[CheckRun],
    accepted_suites: &BTreeSet<u64>,
) -> Vec<NewResult> {
    waiting
        .iter()
        .filter_map(|incident| {
            // RFC 3339 times in UTC sort as text in time order. An issue
            // number too big for the column pairs with nothing.
            let mine: Vec<(i32, &Issue)> = issues
                .iter()
                .filter(|issue| {
                    issue.incidents.iter().any(|id| id == incident.id)
                        && issue.created_at.as_str() > incident.offered_at
                })
                .filter_map(|issue| Some((i32::try_from(issue.number).ok()?, issue)))
                .collect();
            let name = incident_check_name(incident.id);
            let green_run = runs
                .iter()
                .filter(|run| run.name == name && accepted_suites.contains(&run.check_suite_id))
                .max_by_key(|run| run.started_at.as_str())
                .filter(|run| run.conclusion.as_deref() == Some("success"));
            // Book ch. 13 (closures): the inner closure borrows `mine` and
            // looks for an issue that this run proves fixed.
            let proof = green_run.and_then(|run| {
                mine.iter()
                    .find(|(_, issue)| !issue.open && run.started_at > issue.created_at)
                    .map(|(number, _)| (*number, run))
            });
            let (status, number, commit_sha) = match proof {
                Some((number, run)) => (STATUS_FIXED, number, Some(run.head_sha.clone())),
                None => {
                    // Several issues: show one still open, else the newest.
                    // Book ch. 3 (tuples) compare field by field.
                    let (number, _) = mine.iter().max_by_key(|(n, issue)| (issue.open, *n))?;
                    (STATUS_OPEN, *number, None)
                }
            };
            Some(NewResult {
                kind: ResultKind::Incident,
                item: incident.id.to_string(),
                status: status.to_string(),
                commit_sha,
                issue_number: Some(number),
                offered_at_now: false,
            })
        })
        .collect()
}

/// Where a saved incident stands, as the screen shows it.
pub(crate) fn incident_state(result: &StoredResult) -> IncidentState {
    let issue = result.issue_number.and_then(|n| u32::try_from(n).ok());
    // Book ch. 6 (match): an open incident always has its issue's number;
    // without one there is no issue to show, so it is still only offered.
    match (result.status.as_str(), issue) {
        (STATUS_FIXED, _) => IncidentState::Closed,
        (STATUS_OPEN, Some(issue)) => IncidentState::Open { issue },
        _ => IncidentState::Offered,
    }
}

/// Every stage of `project`, as the screen shows it: the saved results,
/// read against the islands won now. A passed stage on an island not won
/// waits for it, and a stage's guide shows only once its island is won.
pub(crate) fn stage_views(
    project: &TrackProject,
    results: &[StoredResult],
    won: &BTreeSet<IslandRef>,
) -> Vec<StageView> {
    // Book ch. 8 (HashMap): the stage results by item, looked up once per
    // stage below.
    let by_stage: HashMap<&str, &StoredResult> = results
        .iter()
        .filter(|result| result.kind == ResultKind::Stage)
        .map(|result| (result.item.as_str(), result))
        .collect();
    project
        .stages
        .iter()
        .map(|stage| {
            let island_won = won.contains(&stage.island);
            let result = by_stage.get(stage.n.to_string().as_str());
            let sha = || {
                result
                    .and_then(|result| result.commit_sha.clone())
                    .unwrap_or_default()
            };
            // Book ch. 6 (match): the saved status and the island together
            // decide the state; every pair has its own arm.
            let state = match (result.map(|result| result.status.as_str()), island_won) {
                (None, _) => StageState::NotChecked,
                (Some(STATUS_PASSED), true) => StageState::Passed { sha: sha() },
                (Some(STATUS_PASSED), false) => StageState::WaitingForIsland { sha: sha() },
                (Some(_), _) => StageState::Failed { sha: sha() },
            };
            StageView {
                n: stage.n,
                state,
                guide: island_won.then(|| stage.guide.clone()),
            }
        })
        .collect()
}

/// When CI was last read for these results: the latest `checked_at` of a
/// stage (the times are RFC 3339 in UTC, so they sort as text).
pub(crate) fn last_check(results: &[StoredResult]) -> Option<String> {
    results
        .iter()
        .filter(|result| result.kind == ResultKind::Stage)
        .map(|result| result.checked_at.clone())
        .max()
}

/// The public profile: the insignias earned by each project (a stage
/// counts only with its island won), their XP, and the repository of the
/// first project whose link the player turned on.
///
/// `project_of` gives each track's project from the catalog; a track
/// that no longer has one earns no stage insignia.
pub(crate) fn profile<'a>(
    projects: &[ProfileProject],
    won: &BTreeSet<IslandRef>,
    project_of: impl Fn(Track) -> Option<&'a TrackProject>,
) -> BuildProfile {
    let mut insignias = Vec::new();
    for project in projects {
        if let Some(track_project) = project_of(project.track) {
            let map = stage_map(project.track, track_project);
            insignias.extend(earned(&project.stages_passed, won, &map));
        }
        insignias.extend(project.incidents_fixed.iter().map(|id| Insignia::Incident {
            track: project.track,
            id: id.clone(),
        }));
    }
    insignias.sort();
    BuildProfile {
        project_xp: project_xp(&insignias),
        insignias,
        repo: projects
            .iter()
            .find_map(|project| project.repo.as_deref().and_then(repo_ref)),
    }
}

/// A stored full name, `owner/name`, as a [`RepoRef`].
pub(crate) fn repo_ref(full_name: &str) -> Option<RepoRef> {
    let (owner, name) = full_name.split_once('/')?;
    Some(RepoRef {
        owner: owner.to_string(),
        name: name.to_string(),
    })
}

/// Unix seconds as RFC 3339 in UTC, such as `"2027-01-15T08:00:00Z"`: the
/// times the guard gives (`retry_at`) as the client shows them.
pub(crate) fn rfc3339(unix_secs: u64) -> String {
    let days = unix_secs / 86_400;
    let secs = unix_secs % 86_400;
    let (year, month, day) = civil_from_days(days);
    format!(
        "{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}Z",
        secs / 3_600,
        secs % 3_600 / 60,
        secs % 60
    )
}

/// The calendar date `days` days after 1970-01-01 (Howard Hinnant's
/// `civil_from_days`, for dates from 1970 on): years counted from March,
/// so the leap day is the last day of the year.
fn civil_from_days(days: u64) -> (u64, u64, u64) {
    let z = days + 719_468;
    let era = z / 146_097;
    let day_of_era = z % 146_097;
    let year_of_era =
        (day_of_era - day_of_era / 1_460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let month_index = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * month_index + 2) / 5 + 1;
    let month = if month_index < 10 {
        month_index + 3
    } else {
        month_index - 9
    };
    let year = year_of_era + era * 400 + u64::from(month <= 2);
    (year, month, day)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn repo(private: bool, owner_id: i64, template: Option<&str>) -> Repo {
        Repo {
            id: 1,
            private,
            default_branch: "main".to_string(),
            owner_id,
            template: template.map(str::to_string),
        }
    }

    const TEMPLATE: &str = "lambdaria/lambdaria-project-rust";

    // Book ch. 11 (unit tests): `#[cfg(test)]` keeps this module out of
    // the release build; `cargo test` runs each `#[test]` on its own.
    #[test]
    fn link_rules_in_order() {
        assert_eq!(
            check_link(&repo(false, 7, Some(TEMPLATE)), Some(7), TEMPLATE),
            Ok(())
        );
        // Private wins over the other two.
        assert_eq!(
            check_link(&repo(true, 8, None), Some(7), TEMPLATE),
            Err(LinkRefused::Private)
        );
        assert_eq!(
            check_link(&repo(false, 8, None), Some(7), TEMPLATE),
            Err(LinkRefused::NotYours)
        );
        // An account without a GitHub identity owns nothing.
        assert_eq!(
            check_link(&repo(false, 7, Some(TEMPLATE)), None, TEMPLATE),
            Err(LinkRefused::NotYours)
        );
        assert_eq!(
            check_link(&repo(false, 7, None), Some(7), TEMPLATE),
            Err(LinkRefused::WrongTemplate {
                expected: TEMPLATE.to_string()
            })
        );
    }

    #[test]
    fn rfc3339_matches_known_dates() {
        assert_eq!(rfc3339(0), "1970-01-01T00:00:00Z");
        assert_eq!(rfc3339(951_782_400), "2000-02-29T00:00:00Z");
        assert_eq!(rfc3339(1_800_000_000), "2027-01-15T08:00:00Z");
        assert_eq!(rfc3339(1_800_001_800 + 59), "2027-01-15T08:30:59Z");
        assert_eq!(rfc3339(4_102_444_799), "2099-12-31T23:59:59Z");
    }

    fn run(name: &str, conclusion: Option<&str>, suite: u64, started_at: &str) -> CheckRun {
        CheckRun {
            name: name.to_string(),
            conclusion: conclusion.map(str::to_string),
            head_sha: "abc".to_string(),
            check_suite_id: suite,
            started_at: started_at.to_string(),
        }
    }

    #[test]
    fn stage_results_keep_accepted_finished_runs() {
        let runs = [
            run(
                "lambdaria / stage-0",
                Some("success"),
                1,
                "2027-01-01T00:00:00Z",
            ),
            run(
                "lambdaria / stage-1",
                Some("failure"),
                1,
                "2027-01-01T00:00:00Z",
            ),
            // From another workflow: ignored.
            run(
                "lambdaria / stage-2",
                Some("success"),
                2,
                "2027-01-01T00:00:00Z",
            ),
            // Still running: nothing to save yet.
            run("lambdaria / stage-3", None, 1, "2027-01-01T00:00:00Z"),
        ];
        let results = stage_results(&runs, &BTreeSet::from([1]));
        let saved: Vec<(&str, &str)> = results
            .iter()
            .map(|result| (result.item.as_str(), result.status.as_str()))
            .collect();
        assert_eq!(saved, [("0", "passed"), ("1", "failed")]);
        assert!(
            results
                .iter()
                .all(|result| result.commit_sha.as_deref() == Some("abc"))
        );
    }

    fn issue(number: u64, open: bool, created_at: &str) -> Issue {
        Issue {
            number,
            open,
            incidents: vec!["slow-db".to_string()],
            created_at: created_at.to_string(),
            closed_at: None,
        }
    }

    /// The saved status and issue of one incident offered at midnight of
    /// 2027-01-01; `None` when the check saves nothing.
    fn judge(issues: &[Issue], runs: &[CheckRun]) -> Option<(String, Option<i32>)> {
        let waiting = [WaitingIncident {
            id: "slow-db",
            offered_at: "2027-01-01T00:00:00Z",
        }];
        incident_results(&waiting, issues, runs, &BTreeSet::from([1]))
            .pop()
            .map(|result| (result.status, result.issue_number))
    }

    #[test]
    fn several_issues_of_one_incident() {
        let green = [run(
            "lambdaria / incident-slow-db",
            Some("success"),
            1,
            "2027-01-03T00:00:00Z",
        )];
        let (early, late) = ("2027-01-02T00:00:00Z", "2027-01-04T00:00:00Z");
        let fixed = |n| Some((STATUS_FIXED.to_string(), Some(n)));
        let open = |n| Some((STATUS_OPEN.to_string(), Some(n)));

        // One closed issue the run proves is enough, whatever the others.
        let issues = [issue(9, true, late), issue(5, false, early)];
        assert_eq!(judge(&issues, &green), fixed(5));
        // No proof: the open one shows, even if it is not the newest.
        let issues = [issue(9, false, late), issue(5, true, early)];
        assert_eq!(judge(&issues, &green), open(5));
        // All closed after the run: the newest shows.
        let issues = [issue(9, false, late), issue(8, false, late)];
        assert_eq!(judge(&issues, &green), open(9));
        assert_eq!(judge(&[], &green), None);
    }

    #[test]
    fn the_latest_incident_run_decides() {
        let name = "lambdaria / incident-slow-db";
        let closed = [issue(5, false, "2027-01-02T00:00:00Z")];
        let green = run(name, Some("success"), 1, "2027-01-03T00:00:00Z");
        // A later run failed, or is still going.
        for conclusion in [Some("failure"), None] {
            let later = run(name, conclusion, 1, "2027-01-04T00:00:00Z");
            assert_eq!(
                judge(&closed, &[green.clone(), later]),
                Some((STATUS_OPEN.to_string(), Some(5)))
            );
        }
    }

    #[test]
    fn fixed_incident_earns_its_insignia_and_xp() {
        let project = ProfileProject {
            track: Track::Rust,
            repo: None,
            stages_passed: BTreeSet::new(),
            incidents_fixed: vec!["slow-db".to_string()],
        };
        let profile = profile(&[project], &BTreeSet::new(), |_| None);
        assert_eq!(
            profile.insignias,
            [Insignia::Incident {
                track: Track::Rust,
                id: "slow-db".to_string()
            }]
        );
        assert_eq!(profile.project_xp, 50);
    }

    #[test]
    fn repo_ref_splits_the_full_name() {
        assert_eq!(
            repo_ref("octo/tickets"),
            Some(RepoRef {
                owner: "octo".to_string(),
                name: "tickets".to_string()
            })
        );
        assert_eq!(repo_ref("octo"), None);
    }
}
