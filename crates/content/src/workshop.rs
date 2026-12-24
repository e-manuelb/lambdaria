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
use crate::error::{ContentError, ErrorKind, Unreadable, WorkshopProblem};
use crate::incident;
use crate::lesson::{
    ContentTree, folder_name, is_present, kebab_id, only_subdirs, read_file, read_toml,
};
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
    only_subdirs(dir, errors)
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
    // A pull request that changes only another track does not start the
    // runtime's own content job, so an exercise there could merge without
    // being run.
    if let (Some(meta), Some(runtime)) = (&meta, runtime)
        && track_of(runtime) != track
    {
        let problem = WorkshopProblem::RuntimeOfOtherTrack {
            runtime: meta.runtime.clone(),
            track,
        };
        errors.push(ContentError::new(
            dir.join("meta.toml"),
            None,
            ErrorKind::Workshop(problem),
        ));
    }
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

/// The one track whose exercises use `runtime`.
// Book ch. 6 (`match`): with no `_` arm, a new runtime does not compile
// until it has a track here.
fn track_of(runtime: Runtime) -> Track {
    match runtime {
        Runtime::Python => Track::Python,
    }
}

fn load_file(dir: &Path, name: &'static str, errors: &mut Vec<ContentError>) -> Option<String> {
    let path = dir.join(name);
    if !is_present(&path) {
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
        let problem = match has_top_level_test(&exercise.tests) {
            Ok(true) => None,
            Ok(false) => Some((None, WorkshopProblem::NoTopLevelTest)),
            Err((line, what)) => Some((Some(line), WorkshopProblem::UnreadableTests(what))),
        };
        if let Some((line, problem)) = problem {
            let path = exercise.dir.join("tests.py");
            report.error(path, line, ErrorKind::Workshop(problem));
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
/// plain `def test_...` directly in the module. The error is the line, from
/// 1, and what is there that this function does not read.
///
/// The harness (`crates/client/workshop/harness.py`) asks Python's own
/// parser and has the last word. `check content` must work without Python,
/// so this reads just enough of the source, and never guesses: for valid
/// Python, `Ok(true)` means that the harness finds a test, `Ok(false)` that
/// it finds none, and what could go either way is an error. A table of
/// cases (`tests/it/common/mod.rs`) runs through both, so they cannot drift
/// apart. When a new case is hard to read, refuse it instead of growing
/// this into a parser.
///
/// A `def` directly in a module starts a line, with no indentation. The
/// other places where a line can start with one are a string and the line
/// after a backslash, so those are followed.
pub fn has_top_level_test(tests: &str) -> Result<bool, (usize, Unreadable)> {
    if tests.starts_with('\u{feff}') {
        return Err((1, Unreadable::ByteOrderMark));
    }
    // Python also ends a line at CRLF and at a lone CR.
    let source = tests.replace("\r\n", "\n").replace('\r', "\n");
    // Book ch. 13 (closures): it borrows `source` to turn what is left to
    // read into a line number.
    let line_of = |rest: &str| source[..source.len() - rest.len()].matches('\n').count() + 1;
    let mut rest = source.as_str();
    let mut line_start = true;
    let mut doubtful_name = None;
    // Book ch. 8 (strings): a `&str` is UTF-8, so the scan moves by `char`
    // and slices only after a whole one.
    while let Some(c) = rest.chars().next() {
        if line_start {
            line_start = false;
            let code = rest.trim_start_matches(BLANKS);
            if code.starts_with("\\\n") {
                // The next line would take its indentation from this one.
                return Err((line_of(code), Unreadable::BlankContinuation));
            }
            // A form feed sets the indentation back to zero.
            let indentation = &rest[..rest.len() - code.len()];
            if (indentation.is_empty() || indentation.ends_with('\u{c}'))
                && let Some(name) = function_name(code)
            {
                if name.starts_with("test_") {
                    return Ok(true);
                }
                if may_read_as_test(name) {
                    doubtful_name.get_or_insert(line_of(code));
                }
            }
            rest = code;
            continue;
        }
        let word_end = rest
            .find(|c: char| !c.is_alphanumeric() && c != '_')
            .unwrap_or(rest.len());
        let (word, after_word) = rest.split_at(word_end);
        rest = if after_word.starts_with(['"', '\'']) {
            // The letters right before a quote say what kind of string it is.
            match word.to_ascii_lowercase().as_str() {
                "f" | "fr" | "rf" | "t" | "tr" | "rt" => after_format_string(after_word)
                    .map_err(|at| (line_of(at), Unreadable::FormatString))?,
                _ => after_string(after_word),
            }
        } else if !word.is_empty() {
            after_word
        } else {
            line_start = c == '\n';
            match c {
                '#' => &rest[rest.find('\n').unwrap_or(rest.len())..],
                // With the line end after it: the line goes on.
                '\\' => skip(rest, 2),
                _ => skip(rest, 1),
            }
        };
    }
    // Only now: a certain test elsewhere in the file settles the question.
    match doubtful_name {
        Some(line) => Err((line, Unreadable::FunctionName)),
        None => Ok(false),
    }
}

/// What Python skips between two words of a line: space, tab, form feed.
const BLANKS: [char; 3] = [' ', '\t', '\u{c}'];

/// `text` without its first `count` characters.
fn skip(text: &str, count: usize) -> &str {
    text.char_indices()
        .nth(count)
        .map_or("", |(at, _)| &text[at..])
}

/// The source from the function's name on, if `code` starts with `def`,
/// blanks (or a backslash and a line end) and something else.
fn function_name(code: &str) -> Option<&str> {
    let after = code.strip_prefix("def")?;
    let mut name = after.trim_start_matches(BLANKS);
    while let Some(next_line) = name.strip_prefix("\\\n") {
        name = next_line.trim_start_matches(BLANKS);
    }
    (name.len() < after.len()).then_some(name)
}

/// Whether Python could read the start of `name` as `test_` although it is
/// not written so: it takes a full-width letter, for example, as the plain
/// one. An ASCII letter is always itself.
fn may_read_as_test(name: &str) -> bool {
    name.chars()
        .zip("test_".chars())
        .find(|(found, wanted)| found != wanted)
        .is_some_and(|(found, _)| !found.is_ascii())
}

/// The quotes that open the string `source` starts with: three or one.
fn delimiter(source: &str) -> &str {
    if source.starts_with("\"\"\"") || source.starts_with("'''") {
        &source[..3]
    } else {
        &source[..1]
    }
}

/// What follows the plain string literal that `source` starts with. A
/// one-line string that is not closed ends with its line, so a mistake
/// there does not hide the rest of the file.
fn after_string(source: &str) -> &str {
    let delimiter = delimiter(source);
    let mut rest = &source[delimiter.len()..];
    while !rest.is_empty() {
        if let Some(after) = rest.strip_prefix(delimiter) {
            return after;
        }
        if delimiter.len() == 1 && rest.starts_with('\n') {
            return rest;
        }
        // A backslash and the character after it, in a raw string too.
        rest = skip(rest, if rest.starts_with('\\') { 2 } else { 1 });
    }
    rest
}

/// What follows the f-string (or t-string) that `source` starts with, its
/// letters left out. The error is the place that cannot be read.
fn after_format_string(source: &str) -> Result<&str, &str> {
    let delimiter = delimiter(source);
    let mut rest = &source[delimiter.len()..];
    while !rest.is_empty() {
        if let Some(after) = rest.strip_prefix(delimiter) {
            return Ok(after);
        }
        if delimiter.len() == 1 && rest.starts_with('\n') {
            return Ok(rest);
        }
        // `{{` is a brace as text. A backslash does not change what a brace
        // after it means.
        rest = if rest.starts_with("{{") {
            skip(rest, 2)
        } else if let Some(field) = rest.strip_prefix('{') {
            after_field(field)?
        } else if rest.starts_with('\\') && !rest[1..].starts_with(['{', '}']) {
            skip(rest, 2)
        } else {
            skip(rest, 1)
        };
    }
    Err(rest)
}

/// What follows the `{...}` of an f-string, `source` being what comes after
/// its `{`: code, and after a `:` the format, which is text again. The
/// error is the place that cannot be read.
fn after_field(source: &str) -> Result<&str, &str> {
    let mut rest = source;
    let mut open = 1;
    let mut in_format = false;
    while let Some(c) = rest.chars().next() {
        match c {
            '\\' => return Err(rest),
            // A comment, except in a format such as `{n:#x}`.
            '#' if !in_format || open > 1 => return Err(rest),
            '"' | '\'' | '\n' if in_format => return Err(rest),
            '"' | '\'' => {
                rest = after_simple_string(rest).ok_or(rest)?;
                continue;
            }
            ':' if open == 1 => in_format = true,
            '{' => open += 1,
            '(' | '[' if !in_format => open += 1,
            '}' => open -= 1,
            ')' | ']' if !in_format => open -= 1,
            _ => {}
        }
        rest = skip(rest, 1);
        if open == 0 {
            return Ok(rest);
        }
    }
    Err(rest)
}

/// What follows the string that `source` starts with, inside the `{}` of an
/// f-string. `None` when it is not a simple one: with braces, for example,
/// it may be an f-string itself.
fn after_simple_string(source: &str) -> Option<&str> {
    let quote = delimiter(source);
    if quote.len() == 3 {
        return None;
    }
    let (text, after) = source[1..].split_once(quote)?;
    (!text.contains(['\\', '{', '}', '\n'])).then_some(after)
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
