//! A track's project file, `content/<track>/project.toml` (M4.5 build
//! mode): the template repository the player's project is made from and
//! which island each stage of the project follows.
//!
//! The file is optional: a track without it has no project. The loader
//! reads it as a [`ProjectFile`] (`lesson::load_tree`); [`validate`] checks
//! its rules and turns it into a [`TrackProject`], the shape the bundle
//! carries and the server reads.

use std::collections::hash_map::Entry;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::{Component, Path};

use lambdaria_shared::build::MAX_STAGE;
use lambdaria_shared::content::{IslandRef, Track};
use serde::{Deserialize, Serialize};

use crate::error::ProjectProblem;
use crate::lesson::ContentTree;

/// The file's name inside a track folder.
pub const FILE_NAME: &str = "project.toml";

/// `project.toml` as written. The checks run on it in [`validate`].
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProjectFile {
    /// `<organization>/<repository>` of the template repository.
    pub template: String,
    /// The template's tag the stage tests are pinned to, such as `"v1"`.
    pub template_version: String,
    /// The `[[stage]]` tables, in file order.
    #[serde(rename = "stage", default)]
    pub stages: Vec<StageEntry>,
}

/// One `[[stage]]` table as written.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StageEntry {
    pub n: u8,
    /// `<track>/<island>`, such as `"rust/fundamentals"`.
    pub island: String,
    /// The stage's guide, relative to the template repository's root.
    pub guide: String,
}

/// A track's project, checked: what the bundle carries per track.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TrackProject {
    pub template: String,
    pub template_version: String,
    /// Stages 0 to 8, each once, sorted by number.
    pub stages: Vec<ProjectStage>,
}

/// One stage of a project and the island it follows.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProjectStage {
    pub n: u8,
    pub island: IslandRef,
    pub guide: String,
}

/// The template repository a track's project must be made from.
pub fn expected_template(track: Track) -> String {
    format!("lambdaria/lambdaria-project-{track}")
}

/// Checks `file`, the project of `track`, against the islands of the
/// content tree (`islands`). Every problem is reported, in file order, then
/// the missing stages.
// Book ch. 9 (recoverable errors): the caller gets either a checked
// `TrackProject` or the full list of problems, so one check run shows a
// writer everything to fix, and nothing downstream sees an unchecked file.
pub fn validate(
    track: Track,
    file: &ProjectFile,
    islands: &BTreeSet<IslandRef>,
) -> Result<TrackProject, Vec<ProjectProblem>> {
    let mut problems = Vec::new();
    let expected = expected_template(track);
    if file.template != expected {
        problems.push(ProjectProblem::WrongTemplate { expected });
    }
    if !is_template_version(&file.template_version) {
        problems.push(ProjectProblem::BadTemplateVersion {
            track,
            value: file.template_version.clone(),
        });
    }

    // Book ch. 8 (HashMap): the stage map, number to stage. `entry` looks
    // the number up once: a vacant entry takes the stage, an occupied one
    // means the number was already used.
    let mut by_number: HashMap<u8, ProjectStage> = HashMap::new();
    for entry in &file.stages {
        if entry.n > MAX_STAGE {
            problems.push(ProjectProblem::StageOutOfRange(entry.n));
            continue;
        }
        let island = match resolve_island(track, &entry.island, islands) {
            Ok(island) => Some(island),
            Err(problem) => {
                problems.push(problem);
                None
            }
        };
        if !is_relative_guide(&entry.guide) {
            problems.push(ProjectProblem::GuideNotRelative { stage: entry.n });
        }
        match by_number.entry(entry.n) {
            Entry::Occupied(_) => problems.push(ProjectProblem::DuplicateStage(entry.n)),
            Entry::Vacant(vacant) => {
                if let Some(island) = island {
                    vacant.insert(ProjectStage {
                        n: entry.n,
                        island,
                        guide: entry.guide.clone(),
                    });
                }
            }
        }
    }
    // A stage whose island was wrong is not in the map, but it is not
    // missing either: its own problem is already reported.
    let written: BTreeSet<u8> = file.stages.iter().map(|entry| entry.n).collect();
    for n in (0..=MAX_STAGE).filter(|n| !written.contains(n)) {
        problems.push(ProjectProblem::MissingStage(n));
    }

    if !problems.is_empty() {
        return Err(problems);
    }
    let mut stages: Vec<ProjectStage> = by_number.into_values().collect();
    // A `HashMap` has no order; the project lists its stages 0 to 8.
    stages.sort_by_key(|stage| stage.n);
    Ok(TrackProject {
        template: file.template.clone(),
        template_version: file.template_version.clone(),
        stages,
    })
}

/// The island `key` names, if it is an island of the tree that belongs to
/// `track` or to the core.
fn resolve_island(
    track: Track,
    key: &str,
    islands: &BTreeSet<IslandRef>,
) -> Result<IslandRef, ProjectProblem> {
    let unknown = || ProjectProblem::UnknownIsland(key.to_string());
    let island = IslandRef::try_from(key.to_string()).map_err(|_| unknown())?;
    if !islands.contains(&island) {
        return Err(unknown());
    }
    if island.track() != track && island.track() != Track::Core {
        return Err(ProjectProblem::IslandOfOtherTrack(key.to_string()));
    }
    Ok(island)
}

/// Whether `version` is a template tag: `v` followed by one or more ASCII
/// digits, such as `v1` or `v12`.
fn is_template_version(version: &str) -> bool {
    // Book ch. 6 (`Option`): `strip_prefix` gives `Some(rest)` only
    // when the text starts with `v`.
    version
        .strip_prefix('v')
        .is_some_and(|digits| !digits.is_empty() && digits.bytes().all(|b| b.is_ascii_digit()))
}

/// Whether `guide` is a relative path that stays inside the repository:
/// not empty, no root or drive, no `..`, and no `:` (so no URL either).
fn is_relative_guide(guide: &str) -> bool {
    !guide.is_empty()
        && !guide.contains(':')
        && !guide.contains('\\')
        && Path::new(guide)
            .components()
            .all(|part| matches!(part, Component::Normal(_) | Component::CurDir))
}

/// Every island of the tree.
pub fn known_islands(tree: &ContentTree) -> BTreeSet<IslandRef> {
    tree.tracks
        .iter()
        .flat_map(|track| &track.islands)
        .filter_map(|island| IslandRef::new(island.track, island.meta.id.clone()).ok())
        .collect()
}

/// The checked project of every track that has a valid `project.toml`.
/// A file with problems is left out; `check::lessons` reports them.
pub fn projects(tree: &ContentTree) -> BTreeMap<Track, TrackProject> {
    let islands = known_islands(tree);
    tree.tracks
        .iter()
        .filter_map(|track| {
            let file = track.project.as_ref()?;
            let project = validate(track.track, file, &islands).ok()?;
            Some((track.track, project))
        })
        .collect()
}
