//! The workshop exercises (`content/<track>/workshop/<nn-slug>/`, M4.5
//! Task 15, build mode spec §8): short practice the player solves in the
//! browser.
//!
//! Each folder has a `meta.toml`, the statement in `en.md` and `pt.md`, the
//! code the editor starts with (`start.py`), the visible tests (`tests.py`)
//! and a `solution.py`. The solution is public in the repository but stays
//! out of the bundle: only the content job reads it, to prove that the
//! exercise can be solved (`run::workshop`).
//!
//! Everything here works without Python, so `check content` does too.

// Book ch. 7 (modules): `lib.rs` declares this file with
// `pub mod workshop;`. Inside, `pub` items are the crate's interface and
// `pub(crate)` ones are only for its other modules, such as `lesson` and
// `check`.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use lambdaria_shared::content::{IslandRef, Lang, Track};
use lambdaria_shared::workshop::{ExerciseView, Runtime};
use serde::Deserialize;

use crate::check::{self, Report};
use crate::error::{ContentError, ErrorKind, WorkshopProblem};
use crate::incident;
use crate::lesson::{ContentTree, folder_name, kebab_id, read_file, read_toml, subdirs};
use crate::project;

/// The folder of a track that holds its exercises. It is not an island.
pub(crate) const WORKSHOP_DIR: &str = "workshop";

/// One exercise folder.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Exercise {
    pub dir: PathBuf,
    pub track: Track,
    /// Such as `"ticket-total"`: the folder's name after its number.
    pub id: String,
    /// `<track>/<island>` as written; [`check`] resolves it.
    pub island: String,
    pub runtime: Runtime,
    /// Both languages, always: the loader refuses a folder without one.
    pub statements: BTreeMap<Lang, String>,
    pub start: String,
    pub tests: String,
    /// Never leaves this crate: see [`views`].
    pub solution: String,
}

/// `meta.toml` as written.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct MetaFile {
    #[serde(deserialize_with = "kebab_id")]
    id: String,
    island: String,
    runtime: String,
}

/// Loads every exercise of `dir` (`content/<track>/workshop/`), in folder
/// order.
pub(crate) fn load(dir: &Path, track: Track, errors: &mut Vec<ContentError>) -> Vec<Exercise> {
    subdirs(dir, errors)
        .into_iter()
        .filter_map(|folder| load_exercise(folder, track, errors))
        .collect()
}

fn load_exercise(dir: PathBuf, track: Track, errors: &mut Vec<ContentError>) -> Option<Exercise> {
    // Read all six files before giving up, so one run reports every
    // problem of the folder.
    let meta = read_toml::<MetaFile>(&dir, "meta.toml", errors);
    let runtime = meta.as_ref().and_then(|meta| {
        let runtime = Runtime::from_id(&meta.runtime);
        if runtime.is_none() {
            // Book ch. 9 (typed errors): the error keeps the file it is
            // about and a variant of its own, so a test compares it with
            // `==` and a writer reads which file to open.
            let problem = WorkshopProblem::UnknownRuntime(meta.runtime.clone());
            errors.push(ContentError::new(
                dir.join("meta.toml"),
                None,
                ErrorKind::Workshop(problem),
            ));
        }
        runtime
    });
    let mut statements = BTreeMap::new();
    for (lang, name) in [(Lang::Pt, "pt.md"), (Lang::En, "en.md")] {
        if let Some(text) = load_file(&dir, name, errors) {
            statements.insert(lang, text);
        }
    }
    let start = load_file(&dir, "start.py", errors);
    let tests = load_file(&dir, "tests.py", errors);
    let solution = load_file(&dir, "solution.py", errors);
    // Book ch. 6 (`?` on `Option`): a missing part ends the function with
    // `None`; its reason is already in `errors`.
    let meta = meta?;
    Some(Exercise {
        dir,
        track,
        id: meta.id,
        island: meta.island,
        runtime: runtime?,
        statements,
        start: start?,
        tests: tests?,
        solution: solution?,
    })
}

fn load_file(dir: &Path, name: &'static str, errors: &mut Vec<ContentError>) -> Option<String> {
    let path = dir.join(name);
    if !path.exists() {
        errors.push(ContentError::new(dir, None, ErrorKind::MissingFile(name)));
        return None;
    }
    read_file(&path, errors)
}

/// Checks each exercise: its folder's name, its island, its statements'
/// titles and that it has a test the harness would run.
pub(crate) fn check(tree: &ContentTree, report: &mut Report) {
    let exercises = || tree.tracks.iter().flat_map(|track| &track.exercises);
    let ids = exercises().map(|exercise| (exercise.id.clone(), exercise.dir.join("meta.toml")));
    check::duplicates("exercise", ids, report);

    let islands = project::known_islands(tree);
    for exercise in exercises() {
        let meta_path = exercise.dir.join("meta.toml");
        let folder = folder_name(&exercise.dir);
        if !is_folder_of(&folder, &exercise.id) {
            report.error(
                &meta_path,
                None,
                ErrorKind::Naming(format!(
                    "the folder of exercise `{0}` must be `<NN>-{0}`, not `{folder}`",
                    exercise.id
                )),
            );
        }
        if let Err(problem) = resolve_island(exercise, &islands) {
            report.error(&meta_path, None, ErrorKind::Workshop(problem));
        }
        for (lang, statement) in &exercise.statements {
            if incident::parse_text(statement).is_none() {
                report.error(
                    exercise.dir.join(format!("{}.md", lang.code())),
                    Some(1),
                    ErrorKind::Workshop(WorkshopProblem::NoTitle),
                );
            }
        }
        if !has_top_level_test(&exercise.tests) {
            report.error(
                exercise.dir.join("tests.py"),
                None,
                ErrorKind::Workshop(WorkshopProblem::NoTopLevelTest),
            );
        }
    }
}

/// Whether `folder` is `<NN>-<id>`: the two-digit order, then the id.
fn is_folder_of(folder: &str, id: &str) -> bool {
    folder.split_once('-').is_some_and(|(order, slug)| {
        order.len() == 2 && order.bytes().all(|b| b.is_ascii_digit()) && slug == id
    })
}

/// The island the exercise names, if it is one of its own track.
fn resolve_island(
    exercise: &Exercise,
    islands: &BTreeSet<IslandRef>,
) -> Result<IslandRef, WorkshopProblem> {
    let key = &exercise.island;
    match IslandRef::try_from(key.clone()) {
        Ok(island) if islands.contains(&island) => {
            if island.track() == exercise.track {
                Ok(island)
            } else {
                Err(WorkshopProblem::IslandOfOtherTrack(key.clone()))
            }
        }
        _ => Err(WorkshopProblem::UnknownIsland(key.clone())),
    }
}

/// Whether the Python source `tests` has a test the harness would run: a
/// plain `def test_...` directly in the module.
///
/// The harness (`crates/client/workshop/harness.py`) asks Python's own
/// parser; `check content` must work without Python, so this reads just
/// enough of the source. A `def` directly in a module starts a line, with
/// no indentation, and the only other places where a line can start with
/// one are a comment and a string, so those are skipped. A table of cases
/// (`tests/common/mod.rs`) runs through both, so they cannot drift apart.
pub fn has_top_level_test(tests: &str) -> bool {
    let mut rest = tests;
    let mut line_start = true;
    loop {
        if line_start && starts_a_test(rest) {
            return true;
        }
        // Book ch. 8 (strings): a `&str` is UTF-8, so the scan moves by
        // `char` and slices only after a whole one.
        let Some(c) = rest.chars().next() else {
            return false;
        };
        line_start = c == '\n';
        rest = match c {
            '#' => &rest[rest.find('\n').unwrap_or(rest.len())..],
            '"' | '\'' => after_string(rest, c),
            _ => &rest[c.len_utf8()..],
        };
    }
}

/// Whether `line` starts with `def`, blanks and a name in `test_...`.
fn starts_a_test(line: &str) -> bool {
    line.strip_prefix("def").is_some_and(|after| {
        let name = after.trim_start_matches([' ', '\t']);
        name.len() < after.len() && name.starts_with("test_")
    })
}

/// What follows the string literal that `source` starts with; `quote` is
/// its first character. A one-line string that is not closed ends with its
/// line, so a mistake there does not hide the rest of the file.
fn after_string(source: &str, quote: char) -> &str {
    let triple = quote.to_string().repeat(3);
    let (delimiter, one_line) = if source.starts_with(&triple) {
        (triple.as_str(), false)
    } else {
        (&triple[..1], true)
    };
    let mut rest = &source[delimiter.len()..];
    while let Some(c) = rest.chars().next() {
        if let Some(after) = rest.strip_prefix(delimiter) {
            return after;
        }
        if one_line && c == '\n' {
            return rest;
        }
        // A backslash and the character after it, in a raw string too.
        let skipped = if c == '\\' { 2 } else { 1 };
        rest = rest
            .char_indices()
            .nth(skipped)
            .map_or("", |(at, _)| &rest[at..]);
    }
    rest
}

/// Every track's exercises in `lang`, as the route serves them. This is
/// where the solution is left behind: [`ExerciseView`] has no field for it.
/// A track without exercises is not in the map.
pub(crate) fn views(tree: &ContentTree, lang: Lang) -> BTreeMap<Track, Vec<ExerciseView>> {
    let islands = project::known_islands(tree);
    tree.tracks
        .iter()
        .filter(|track| !track.exercises.is_empty())
        .map(|track| {
            // `filter_map` skips an exercise that `check` refuses; the
            // bundle is only built from a tree without any.
            let views = track
                .exercises
                .iter()
                .filter_map(|exercise| {
                    Some(ExerciseView {
                        id: exercise.id.clone(),
                        island: resolve_island(exercise, &islands).ok()?,
                        runtime: exercise.runtime,
                        statement: exercise.statements.get(&lang)?.clone(),
                        start: exercise.start.clone(),
                        tests: exercise.tests.clone(),
                    })
                })
                .collect();
            (track.track, views)
        })
        .collect()
}
