//! Build mode (M4.5): the JSON shapes of the `/me/build/...` routes and the
//! pure rules behind them (build mode spec §3, §5, §6).
//!
//! The server judges with these rules (which repository may be linked,
//! which stages passed, what was earned); the client uses the same shapes
//! to draw the project screen. Refusals are enums: the client maps each
//! variant to a Fluent key, so no visible text lives here.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use serde::{Deserialize, Serialize};

use crate::content::{IslandRef, Track};
use crate::url::percent_encode;

/// The last stage of a track project; stages run from 0 to 8.
pub const MAX_STAGE: u8 = 8;

/// Project XP for each stage insignia.
pub const STAGE_XP: u32 = 100;

/// Project XP for each incident insignia.
pub const INCIDENT_XP: u32 = 50;

/// A GitHub repository: its owner and its name, as in `owner/name`.
// Book ch. 5 (structs): a plain struct with named fields is also the wire
// shape: serde writes it as `{"owner":"...","name":"..."}`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct RepoRef {
    pub owner: String,
    pub name: String,
}

impl RepoRef {
    /// The repository's full name, such as `"octo/tickets"`.
    pub fn full_name(&self) -> String {
        self.to_string()
    }
}

impl fmt::Display for RepoRef {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}/{}", self.owner, self.name)
    }
}

/// The pasted text is not a GitHub repository URL.
///
/// It carries no copy of the text on purpose: build mode logs never hold a
/// repository name.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BadRepoUrl;

// Book ch. 9 (error types): `Display` and `Error` make `BadRepoUrl` a
// proper error, usable with `?` and in messages.
impl fmt::Display for BadRepoUrl {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("not a GitHub repository URL")
    }
}

impl std::error::Error for BadRepoUrl {}

/// Reads the repository a player pasted: `https://github.com/<owner>/<name>`,
/// with an optional trailing `/` or `.git`, or the short `<owner>/<name>`.
/// Other hosts, deeper paths, queries and names GitHub does not allow are
/// refused.
// Book ch. 9 (Result): the caller gets either a `RepoRef` or a typed
// error, and `?` can pass the error on.
pub fn parse_repo_url(text: &str) -> Result<RepoRef, BadRepoUrl> {
    let text = text.trim();
    // Book ch. 8 (string slices): `strip_prefix` and `strip_suffix` return
    // a shorter `&str` borrowed from `text`, or `None` when the piece is
    // not there; nothing is copied.
    let path = text.strip_prefix("https://github.com/").unwrap_or(text);
    let path = path.strip_suffix('/').unwrap_or(path);
    let path = path.strip_suffix(".git").unwrap_or(path);

    // Exactly two pieces: `split_once` cuts at the first `/`, and a second
    // `/` left in the name means a deeper path such as `/tree/main`.
    let (owner, name) = path.split_once('/').ok_or(BadRepoUrl)?;
    if is_valid_owner(owner) && is_valid_repo_name(name) {
        Ok(RepoRef {
            owner: owner.to_string(),
            name: name.to_string(),
        })
    } else {
        Err(BadRepoUrl)
    }
}

/// The longest user or organization name GitHub allows, in characters.
pub const MAX_OWNER_LEN: usize = 39;

/// The longest repository name GitHub allows, in characters.
pub const MAX_REPO_NAME_LEN: usize = 100;

/// A GitHub user or organization name: 1 to 39 ASCII letters, digits and
/// single hyphens, neither first nor last.
fn is_valid_owner(owner: &str) -> bool {
    (1..=MAX_OWNER_LEN).contains(&owner.len())
        && owner.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
        && !owner.starts_with('-')
        && !owner.ends_with('-')
        && !owner.contains("--")
}

/// A GitHub repository name: 1 to 100 ASCII letters, digits, `-`, `_` and
/// `.`, except `.` and `..`.
fn is_valid_repo_name(name: &str) -> bool {
    (1..=MAX_REPO_NAME_LEN).contains(&name.len())
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
        && name != "."
        && name != ".."
}

/// The name of stage `n`'s check run, as the template's workflow reports
/// it: `"lambdaria / stage-<n>"`.
pub fn stage_check_name(n: u8) -> String {
    format!("{STAGE_CHECK_PREFIX}{n}")
}

/// What every stage check run's name starts with.
const STAGE_CHECK_PREFIX: &str = "lambdaria / stage-";

/// The stage a check run's name reports, or `None` when it is not a stage
/// check run (or names a stage past [`MAX_STAGE`]).
fn stage_of(check_name: &str) -> Option<u8> {
    let n: u8 = check_name.strip_prefix(STAGE_CHECK_PREFIX)?.parse().ok()?;
    // `parse` accepts `+3`; only the exact name the workflow writes counts.
    (n <= MAX_STAGE && stage_check_name(n) == check_name).then_some(n)
}

/// Where one stage stands, as of the last "Check my tests".
// Book ch. 6 (enums): each state carries only what it needs; only a
// checked stage has the commit it was checked on.
// `tag = "kind"` writes the variant in a `"kind"` field next to its data:
// `{"kind":"passed","sha":"abc123"}`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum StageState {
    /// No verdict on this stage: no check has seen it yet, or its latest
    /// check run did not run to a result (skipped, cancelled, still going).
    NotChecked,
    /// The stage's check run passed on commit `sha`.
    Passed { sha: String },
    /// The stage's check run ran and failed on commit `sha`.
    Failed { sha: String },
    /// Passed on commit `sha`, but the island it follows is not won yet,
    /// so it earns nothing until then (spec §7).
    WaitingForIsland { sha: String },
}

/// One stage of a linked project, as the project screen shows it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StageView {
    /// The stage number, 0 to 8.
    pub n: u8,
    pub state: StageState,
    /// The stage guide's path in the repository, such as
    /// `"stages/0/README.md"`, when the player may read it (its island is
    /// won).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub guide: Option<String>,
    /// The stage's name in the player's language, without its number;
    /// `None` from a server or content older than this field.
    // Book ch. 6 (`Option`): as in [`IncidentView::title`], a field added
    // later is optional, so an old and a new side still understand each
    // other.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// What the stage asks for, in one or two sentences and in the
    /// player's language; `None` as `title` is.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub summary: Option<String>,
    /// The island the stage follows, won or not; `None` from a server
    /// older than this field.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub island: Option<IslandRef>,
}

/// The name of the check run that proves incident `id` is fixed, such as
/// `"lambdaria / incident-slow-database"`.
pub fn incident_check_name(id: &str) -> String {
    format!("lambdaria / incident-{id}")
}

/// What every incident label starts with; the incident's id follows.
pub const INCIDENT_LABEL_PREFIX: &str = "lambdaria-incident:";

/// The label that ties a GitHub issue to incident `id`, such as
/// `"lambdaria-incident:slow-database"`.
pub fn incident_label(id: &str) -> String {
    format!("{INCIDENT_LABEL_PREFIX}{id}")
}

/// What surrounds the id in an incident's marker, [`incident_marker`].
const INCIDENT_MARKER_START: &str = "<!-- lambdaria-incident:";
const INCIDENT_MARKER_END: &str = " -->";

/// The HTML comment that ties a GitHub issue to incident `id` from inside
/// its text, such as `"<!-- lambdaria-incident:slow-database -->"`. GitHub
/// does not show it. It is there because the repository may not have the
/// label yet, and GitHub does not promise to create it from the link.
pub fn incident_marker(id: &str) -> String {
    format!("{INCIDENT_MARKER_START}{id}{INCIDENT_MARKER_END}")
}

/// The ids of the exact markers in an issue's `body`. Anyone can write one:
/// the caller must know who the author is before it trusts them.
// Book ch. 8 (string slices): `split` cuts the text at every marker start,
// and what comes before the first one is skipped. Each id is a slice
// borrowed from `body`; nothing is copied.
// Book ch. 6 (Option): a start with no end after it gives `None`, which
// `filter_map` drops.
pub fn marked_incidents(body: &str) -> impl Iterator<Item = &str> {
    body.split(INCIDENT_MARKER_START)
        .skip(1)
        .filter_map(|rest| rest.split_once(INCIDENT_MARKER_END))
        .map(|(id, _)| id)
}

/// The page the game opens for incident `id`: [`new_issue_url`] with its
/// label, and its marker as the last paragraph after the story.
pub fn incident_issue_url(repo: &RepoRef, title: &str, story: &str, id: &str) -> String {
    let body = format!("{story}\n\n{}", incident_marker(id));
    new_issue_url(repo, title, &body, &incident_label(id))
}

/// GitHub's new-issue page of `repo`, filled in with this title, body and
/// label. Only the player submits it: the game never writes to GitHub.
// Book ch. 8 (strings): a query is `name=value` pairs joined by `&`, so a
// `&`, `#` or line break inside a value must be percent-encoded. The names
// are ours and safe; every value goes through `percent_encode`, which
// appends to the same growing `String`.
pub fn new_issue_url(repo: &RepoRef, title: &str, body: &str, label: &str) -> String {
    let mut url = String::from("https://github.com/");
    percent_encode(&repo.owner, &mut url);
    url.push('/');
    percent_encode(&repo.name, &mut url);
    url.push_str("/issues/new?title=");
    percent_encode(title, &mut url);
    url.push_str("&body=");
    percent_encode(body, &mut url);
    url.push_str("&labels=");
    percent_encode(label, &mut url);
    url
}

/// Where an incident stands (spec §9).
// Book ch. 6 (enums): only an open incident has an issue to show, so only
// `Open` carries its number: `{"kind":"open","issue":12}`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum IncidentState {
    /// Offered by the game; the player has not opened the issue yet.
    Offered,
    /// Issue number `issue` exists, and the fix is not proven yet: the
    /// issue is still open, or its check run has not passed.
    Open { issue: u32 },
    /// The issue is closed and the incident's check run passed.
    Closed,
}

/// One incident of a linked project.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct IncidentView {
    /// The incident's id in the catalog, such as `"slow-db"`.
    pub id: String,
    /// The stage the project must have passed before this incident.
    pub needs_stage: u8,
    pub state: IncidentState,
    /// The title in the player's language; `None` from a server older than
    /// this field.
    // Book ch. 6 (`Option`): the fields added after the first release are
    // optional, and `#[serde(default)]` reads a missing one as `None`, so
    // an old and a new side of the wire still understand each other.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// What people see going wrong, in one line and in the player's
    /// language; `None` from a server older than this field.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub summary: Option<String>,
    /// While the incident is only offered: GitHub's new-issue page, filled
    /// in ([`new_issue_url`]), so its link survives a page reload.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub link: Option<String>,
    /// The number of a closed incident's issue ([`IncidentState::Closed`]
    /// carries none).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub closed_issue: Option<u32>,
}

/// One incident of the catalog the project has not been offered yet. The
/// client compares `needs_stage` with the stages passed to show it as
/// available or locked; the server checks again when it is asked for.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct IncidentPreview {
    pub id: String,
    /// The title in the player's language.
    pub title: String,
    /// The stage the project must have passed before this incident.
    pub needs_stage: u8,
    /// As in [`IncidentView::summary`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub summary: Option<String>,
}

/// One linked project, as the project screen shows it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProjectView {
    pub track: Track,
    pub repo: RepoRef,
    pub default_branch: String,
    /// When the project was linked (RFC 3339, UTC).
    pub linked_at: String,
    /// Whether the repository link shows on the public profile; off by
    /// default.
    #[serde(default)]
    pub show_on_profile: bool,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub stages: Vec<StageView>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub incidents: Vec<IncidentView>,
    /// The catalog's incidents not in `incidents` yet, in catalog order. A
    /// list of its own, not a new [`IncidentState`]: a client that does not
    /// know the field skips it, but could not read an unknown state.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub not_offered: Vec<IncidentPreview>,
    /// When CI was last read (RFC 3339, UTC); `None` before the first
    /// check.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_check: Option<String>,
}

/// The whole project screen: the linked projects and the tracks that offer
/// one.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct BuildScreen {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub projects: Vec<ProjectView>,
    /// The tracks that have a project the player may link.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub available_tracks: Vec<Track>,
    /// When GitHub is busy: the time to try again (RFC 3339, UTC).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub retry_at: Option<String>,
}

/// Why the server refused to link a repository (spec §3.4). Nothing was
/// stored.
// Book ch. 6 (enums): one variant per reason, so the client's `match`
// must give each one its own line.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum LinkRefused {
    /// The text is not a GitHub repository URL.
    BadUrl,
    /// GitHub knows no such repository (or it is private and hidden).
    NotFound,
    /// The repository is private.
    Private,
    /// The repository belongs to someone else.
    NotYours,
    /// The repository was not made from the track's template, `expected`
    /// (such as `"lambdaria/lambdaria-project-rust"`).
    WrongTemplate { expected: String },
    /// The account already has a project for this track.
    AlreadyLinked,
    /// The track offers no project.
    NoProjectForTrack,
}

impl fmt::Display for LinkRefused {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            LinkRefused::BadUrl => f.write_str("not a GitHub repository URL"),
            LinkRefused::NotFound => f.write_str("repository not found"),
            LinkRefused::Private => f.write_str("repository is private"),
            LinkRefused::NotYours => f.write_str("repository belongs to another account"),
            LinkRefused::WrongTemplate { expected } => {
                write!(f, "repository was not made from {expected}")
            }
            LinkRefused::AlreadyLinked => f.write_str("a project is already linked for this track"),
            LinkRefused::NoProjectForTrack => f.write_str("this track has no project"),
        }
    }
}

impl std::error::Error for LinkRefused {}

/// Why the server refused to offer an incident (spec §9). Nothing was
/// stored.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum OfferRefused {
    /// The catalog has no such incident.
    NoIncident,
    /// The project has not passed stage `needs_stage` yet (or that stage
    /// still waits for its island).
    StageNotPassed { needs_stage: u8 },
    /// The player already fixed this incident in this project.
    AlreadyClosed,
}

impl fmt::Display for OfferRefused {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            OfferRefused::NoIncident => f.write_str("no such incident"),
            OfferRefused::StageNotPassed { needs_stage } => {
                write!(f, "stage {needs_stage} has not passed yet")
            }
            OfferRefused::AlreadyClosed => f.write_str("the incident is already fixed"),
        }
    }
}

impl std::error::Error for OfferRefused {}

/// The answer to an accepted offer: the page to open, from
/// [`incident_issue_url`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct IncidentOffer {
    pub url: String,
}

/// Why the server refused to read CI now (spec §5).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum CheckRefused {
    /// This account checked less than 2 minutes ago; it may again at
    /// `retry_at` (RFC 3339, UTC).
    TooSoon { retry_at: String },
    /// GitHub's hourly budget is down to the reserve; it resets at
    /// `retry_at` (RFC 3339, UTC).
    // `snake_case` alone would write `git_hub_busy`.
    #[serde(rename = "github_busy")]
    GitHubBusy { retry_at: String },
    /// The repository changed (gone, private or renamed): link it again.
    Relink,
}

impl fmt::Display for CheckRefused {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CheckRefused::TooSoon { retry_at } => write!(f, "too soon, retry at {retry_at}"),
            CheckRefused::GitHubBusy { retry_at } => write!(f, "GitHub is busy until {retry_at}"),
            CheckRefused::Relink => f.write_str("the repository must be linked again"),
        }
    }
}

impl std::error::Error for CheckRefused {}

/// One check run read from GitHub: only the fields the rules read.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CheckRun {
    /// Such as `"lambdaria / stage-3"`.
    pub name: String,
    /// `"success"`, `"failure"` and so on; `None` while it still runs.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub conclusion: Option<String>,
    pub head_sha: String,
    /// The check suite the run belongs to; it tells which workflow file
    /// produced it.
    pub check_suite_id: u64,
    /// When it started (RFC 3339, UTC, as GitHub writes it).
    pub started_at: String,
}

/// The stages that pass among `runs`, the check runs of the default
/// branch's head.
///
/// A stage passes when its latest check run (by `started_at`) whose suite
/// `suite_ok` accepts (the suite belongs to `.github/workflows/lambdaria.yml`)
/// concluded `success`. Runs from other workflows are ignored, even with
/// the same name.
// Book ch. 13 (closures): `impl Fn(u64) -> bool` takes any closure that
// answers for a suite id; the server passes one that looks the suite up in
// the workflow runs it read, and the tests pass a plain function.
pub fn passing_stages(runs: &[CheckRun], suite_ok: impl Fn(u64) -> bool) -> BTreeSet<u8> {
    // Book ch. 8 (BTreeMap): the latest accepted run of each stage, keyed
    // by stage number.
    let mut latest: BTreeMap<u8, &CheckRun> = BTreeMap::new();
    // Book ch. 13 (iterators): `filter_map` keeps the runs that are stage
    // runs and pairs each with its stage number.
    let stage_runs = runs
        .iter()
        .filter(|run| suite_ok(run.check_suite_id))
        .filter_map(|run| stage_of(&run.name).map(|n| (n, run)));
    for (n, run) in stage_runs {
        // RFC 3339 times in UTC sort as text in time order.
        let newer = latest
            .get(&n)
            .is_none_or(|kept| run.started_at > kept.started_at);
        if newer {
            latest.insert(n, run);
        }
    }
    latest
        .into_iter()
        .filter(|(_, run)| run.conclusion.as_deref() == Some("success"))
        .map(|(n, _)| n)
        .collect()
}

/// Which island each stage of a track's project follows (from the track's
/// `project.toml`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StageMap {
    pub track: Track,
    /// Stage number to the island it follows.
    pub islands: BTreeMap<u8, IslandRef>,
}

/// An insignia on the profile (spec §6).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Insignia {
    /// Stage `n` of the track's project passed, with its island won.
    Stage { track: Track, n: u8 },
    /// The track's project is finished (stage 8).
    Portfolio { track: Track },
    /// Incident `id` was fixed.
    Incident { track: Track, id: String },
}

/// The stage insignias earned: a passed stage earns only when the island
/// it follows is won, and stage 8 also earns the portfolio insignia.
/// A stage missing from the map earns nothing.
pub fn earned(
    stages_passed: &BTreeSet<u8>,
    islands_won: &BTreeSet<IslandRef>,
    stage_map: &StageMap,
) -> Vec<Insignia> {
    let track = stage_map.track;
    let mut insignias = Vec::new();
    // Book ch. 8 (BTreeSet): iterating a `BTreeSet` goes in sorted order,
    // so the insignias come out stage by stage.
    for &n in stages_passed {
        let island_won = stage_map
            .islands
            .get(&n)
            .is_some_and(|island| islands_won.contains(island));
        if island_won {
            insignias.push(Insignia::Stage { track, n });
            if n == MAX_STAGE {
                insignias.push(Insignia::Portfolio { track });
            }
        }
    }
    insignias
}

/// The project XP of these insignias: 100 per stage, 50 per incident and
/// nothing for the portfolio insignia. It never counts toward lesson XP or
/// any ranking (ADR 045).
pub fn project_xp(insignias: &[Insignia]) -> u32 {
    // Book ch. 13 (iterators): `map` turns each insignia into its XP and
    // `sum` adds them up.
    insignias
        .iter()
        .map(|insignia| match insignia {
            Insignia::Stage { .. } => STAGE_XP,
            Insignia::Incident { .. } => INCIDENT_XP,
            Insignia::Portfolio { .. } => 0,
        })
        .sum()
}

/// What build mode adds to a player's profile.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct BuildProfile {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub insignias: Vec<Insignia>,
    #[serde(default)]
    pub project_xp: u32,
    /// The finished project's repository, only when the player turned the
    /// link on.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub repo: Option<RepoRef>,
    /// The title of each incident in `insignias`, by its id, in the language
    /// asked for. One is missing when the catalog no longer has the incident,
    /// and all of them from a server older than this field.
    // Book ch. 8 (hash maps): a map finds a title by the id. A `BTreeMap`
    // also keeps its keys in order, so equal profiles are equal JSON.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub incident_titles: BTreeMap<String, String>,
}

impl BuildProfile {
    /// The title of the incident `insignia` is for; `None` when it is not
    /// known, or for another kind of insignia.
    pub fn incident_title(&self, insignia: &Insignia) -> Option<&str> {
        match insignia {
            Insignia::Incident { id, .. } => self.incident_titles.get(id).map(String::as_str),
            Insignia::Stage { .. } | Insignia::Portfolio { .. } => None,
        }
    }
}

#[cfg(test)]
mod tests;
