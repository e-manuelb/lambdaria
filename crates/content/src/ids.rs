//! Master, slot, question and boss ids are never renamed or reused
//! (ADR 029): a player's progress and question reports point at them.
//! `check-ids` compares the previous version of a tree (`content/` or a
//! `lambdaria-quiz` checkout) with the new one. An id may only leave a tree
//! through its ledger, [`LEDGER`], and never comes back.
//!
//! Only `meta.toml` files are read, and only the fields that identify an
//! item, so an older tree still loads after the format grows. What is
//! printed is paths and ids, never a text of the quiz (ADR 015).

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use lambdaria_shared::content::{Track, is_kebab_case};
use serde::Deserialize;

use crate::error::{ContentError, ErrorKind};
use crate::lesson::{folder_name, is_present, read_file, subdirs, toml_error};

/// The ledger of retired ids, at the root of a tree: one id per line,
/// sorted, with `#` comments.
pub const LEDGER: &str = "retired-ids.txt";

/// The kinds of id, as written before the `:`. Master and boss ids are
/// unique in the whole tree; the others only inside their owner, which is
/// therefore part of the key: `question:<master>/<id>`.
const PREFIXES: [&str; 5] = ["boss", "boss-question", "master", "question", "slot"];

/// Why the check could not run at all.
// Book ch. 9 (error handling): an enum with one variant per failure, so the
// caller can tell them apart and `?` can carry any of them up.
#[derive(Debug)]
pub enum IdsError {
    /// Files of a tree that could not be read or parsed.
    Tree(Vec<ContentError>),
    /// A line of a ledger that is not an id, or is out of order.
    Ledger {
        path: PathBuf,
        line: usize,
        problem: &'static str,
    },
    /// The previous tree has no id at all: most likely the wrong folder.
    NoIds { dir: PathBuf },
    /// The ledger could not be read or written.
    Io { path: PathBuf, error: io::Error },
}

impl fmt::Display for IdsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            IdsError::Tree(errors) => {
                let lines: Vec<String> = errors.iter().map(ContentError::to_string).collect();
                f.write_str(&lines.join("\n"))
            }
            IdsError::Ledger {
                path,
                line,
                problem,
            } => write!(f, "{}:{line}: {problem}", path.display()),
            IdsError::NoIds { dir } => write!(f, "{}: no ids here", dir.display()),
            IdsError::Io { path, error } => write!(f, "{}: {error}", path.display()),
        }
    }
}

impl std::error::Error for IdsError {}

/// What an item is. An id that changes kind now names another item.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    Choice,
    Bug,
    Complete,
    Trap,
    Incident,
}

impl fmt::Display for Kind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Kind::Choice => "choice",
            Kind::Bug => "bug",
            Kind::Complete => "complete",
            Kind::Trap => "trap",
            Kind::Incident => "incident",
        })
    }
}

/// One broken rule.
#[derive(Debug)]
pub enum Problem {
    /// Gone from the tree without being retired: removed or renamed.
    Removed { id: String, path: PathBuf },
    /// In the ledger and in the tree.
    Reused { id: String, path: PathBuf },
    /// A line of the previous ledger is gone.
    Unretired { id: String, ledger: PathBuf },
    /// The id is now another kind of item.
    Changed {
        id: String,
        path: PathBuf,
        was: Kind,
        now: Kind,
    },
}

impl fmt::Display for Problem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Problem::Removed { id, path } => write!(
                f,
                "{}: `{id}` is gone; ids are never renamed: keep it, or retire it in {LEDGER}",
                path.display()
            ),
            Problem::Reused { id, path } => write!(
                f,
                "{}: `{id}` is retired and is never used again; give the item a new id",
                path.display()
            ),
            Problem::Unretired { id, ledger } => write!(
                f,
                "{}: `{id}` was removed from the ledger, which only grows",
                ledger.display()
            ),
            Problem::Changed { id, path, was, now } => write!(
                f,
                "{}: `{id}` was a {was} and is now a {now}; give the new item a new id",
                path.display()
            ),
        }
    }
}

/// The result of a comparison.
#[derive(Debug, Default)]
pub struct Report {
    /// Each one fails the check.
    pub problems: Vec<Problem>,
    /// Worth a look, but allowed.
    pub notices: Vec<String>,
}

/// An id's data in one tree.
#[derive(Debug)]
struct Item {
    /// The `meta.toml` that defines it.
    path: PathBuf,
    /// `None` for masters and bosses.
    kind: Option<Kind>,
    /// Chapter questions only.
    chapter: Option<u8>,
}

/// The ids of a tree, by ledger key.
// Book ch. 8 (maps): a `BTreeMap` keeps the keys sorted, so findings come
// out in the same order every run.
type Ids = BTreeMap<String, Item>;

/// Compares the tree in `previous` with the one in `new`.
pub fn check(previous: &Path, new: &Path) -> Result<Report, IdsError> {
    let (old_ids, new_ids) = load_both(previous, new)?;
    let old_ledger = Ledger::load(previous)?;
    let ledger = Ledger::load(new)?;
    let mut report = Report::default();

    for id in old_ledger.ids.difference(&ledger.ids) {
        report.problems.push(Problem::Unretired {
            id: id.clone(),
            ledger: ledger.path.clone(),
        });
    }
    for (id, item) in &new_ids {
        if ledger.ids.contains(id) {
            report.problems.push(Problem::Reused {
                id: id.clone(),
                path: item.path.clone(),
            });
        }
    }
    for (id, old) in &old_ids {
        let Some(item) = new_ids.get(id) else {
            if !ledger.ids.contains(id) {
                report.problems.push(Problem::Removed {
                    id: id.clone(),
                    path: old.path.clone(),
                });
            }
            continue;
        };
        // Book ch. 6 (`let` chains): both sides must have a kind, and the
        // two must differ.
        if let (Some(was), Some(now)) = (old.kind, item.kind)
            && was != now
        {
            report.problems.push(Problem::Changed {
                id: id.clone(),
                path: item.path.clone(),
                was,
                now,
            });
        }
        // The chapter is not part of the key the server stores, so a
        // question may move when a lesson is restructured.
        if old.chapter != item.chapter {
            report.notices.push(format!(
                "{}: `{id}` moved to another chapter",
                item.path.display()
            ));
        }
    }
    Ok(report)
}

/// Adds to the ledger of `new` every id that `previous` has and `new` lost.
/// Returns how many lines were added; comments stay where they are.
pub fn write_retired(previous: &Path, new: &Path) -> Result<usize, IdsError> {
    let (old_ids, new_ids) = load_both(previous, new)?;
    let ledger = Ledger::load(new)?;
    let missing: Vec<&String> = old_ids
        .keys()
        .filter(|id| !new_ids.contains_key(*id) && !ledger.ids.contains(*id))
        .collect();
    if missing.is_empty() {
        return Ok(0);
    }
    let mut lines: Vec<&str> = ledger.text.lines().collect();
    for id in &missing {
        // Before the first id that sorts after it, else at the end.
        let at = lines
            .iter()
            .position(|line| entry(line).is_some_and(|other| other > id.as_str()))
            .unwrap_or(lines.len());
        lines.insert(at, id);
    }
    let text = lines.join("\n") + "\n";
    fs::write(&ledger.path, text).map_err(|error| IdsError::Io {
        path: ledger.path.clone(),
        error,
    })?;
    Ok(missing.len())
}

fn load_both(previous: &Path, new: &Path) -> Result<(Ids, Ids), IdsError> {
    let old_ids = load(previous)?;
    if old_ids.is_empty() {
        return Err(IdsError::NoIds {
            dir: previous.to_path_buf(),
        });
    }
    Ok((old_ids, load(new)?))
}

// ---------------------------------------------------------------------------
// The ledger
// ---------------------------------------------------------------------------

struct Ledger {
    path: PathBuf,
    text: String,
    ids: BTreeSet<String>,
}

/// The id written on a line of a ledger, if it is not blank or a comment.
fn entry(line: &str) -> Option<&str> {
    let line = line.trim();
    (!line.is_empty() && !line.starts_with('#')).then_some(line)
}

/// Whether `id` is `<prefix>:<name>` or `<prefix>:<owner>/<name>`, as the
/// prefix asks.
fn is_key(id: &str) -> bool {
    let Some((prefix, rest)) = id.split_once(':') else {
        return false;
    };
    let parts: Vec<&str> = rest.split('/').collect();
    let expected = if matches!(prefix, "master" | "boss") {
        1
    } else {
        2
    };
    PREFIXES.contains(&prefix)
        && parts.len() == expected
        && parts.iter().all(|part| is_kebab_case(part))
}

impl Ledger {
    /// Reads `<root>/retired-ids.txt`. A tree without one has retired
    /// nothing, which is what lets the first ledger be added.
    fn load(root: &Path) -> Result<Ledger, IdsError> {
        let path = root.join(LEDGER);
        // Book ch. 9 (error handling): a missing file is expected, any
        // other failure is not.
        let text = if is_present(&path) {
            match fs::read_to_string(&path) {
                Ok(text) => text,
                Err(error) => return Err(IdsError::Io { path, error }),
            }
        } else {
            String::new()
        };
        let mut ids = BTreeSet::new();
        for (line, id) in (1..).zip(text.lines().map(entry)) {
            let Some(id) = id else { continue };
            let problem = if !is_key(id) {
                Some("not an id of the ledger (`master:<id>`, `question:<master>/<id>`, ...)")
            } else if ids.last().is_some_and(|last: &String| last.as_str() >= id) {
                Some("ids are sorted, each one once")
            } else {
                None
            };
            if let Some(problem) = problem {
                return Err(IdsError::Ledger {
                    path,
                    line,
                    problem,
                });
            }
            ids.insert(id.to_string());
        }
        Ok(Ledger { path, text, ids })
    }
}

// ---------------------------------------------------------------------------
// The trees
// ---------------------------------------------------------------------------

/// The fields of any `meta.toml` that carry ids. A lesson master has `id`
/// and `chapters`, a quiz master `master`, `questions`, `traps` and
/// `incidents`, a boss `id` and `phase2`.
// Book ch. 10 (serde): every field may be absent, and unknown keys are
// skipped, so one struct reads all three shapes.
#[derive(Debug, Deserialize)]
struct Meta {
    id: Option<String>,
    master: Option<String>,
    #[serde(default)]
    chapters: Vec<Chapter>,
    #[serde(default)]
    questions: Vec<Question>,
    #[serde(default)]
    phase2: Vec<Question>,
    #[serde(default)]
    traps: Vec<Slot>,
    #[serde(default)]
    incidents: Vec<Slot>,
}

#[derive(Debug, Deserialize)]
struct Chapter {
    #[serde(default)]
    files: Vec<File>,
    #[serde(default)]
    variants: Vec<Chapter>,
}

#[derive(Debug, Deserialize)]
struct File {
    role: String,
    slot: Option<String>,
}

#[derive(Debug, Deserialize)]
struct Question {
    id: String,
    chapter: Option<u8>,
    #[serde(rename = "type")]
    kind: Kind,
}

#[derive(Debug, Deserialize)]
struct Slot {
    slot: String,
}

/// Every id of the tree under `root`.
fn load(root: &Path) -> Result<Ids, IdsError> {
    let mut errors = Vec::new();
    let mut ids = Ids::new();
    for dir in subdirs(root, &mut errors) {
        let name = folder_name(&dir);
        if name == "bosses" {
            for boss in subdirs(&dir, &mut errors) {
                load_meta(&boss, true, &mut ids, &mut errors);
            }
        } else if Track::from_id(&name).is_some() {
            for island in subdirs(&dir, &mut errors) {
                // The exercises of a track are not an island.
                if folder_name(&island) == crate::workshop::WORKSHOP_DIR {
                    continue;
                }
                for master in subdirs(&island, &mut errors) {
                    load_meta(&master, false, &mut ids, &mut errors);
                }
            }
        }
    }
    if errors.is_empty() {
        Ok(ids)
    } else {
        Err(IdsError::Tree(errors))
    }
}

/// Adds the ids of `dir/meta.toml`, a boss's if `boss`, else a master's.
fn load_meta(dir: &Path, boss: bool, ids: &mut Ids, errors: &mut Vec<ContentError>) {
    let path = dir.join("meta.toml");
    let Some(text) = read_file(&path, errors) else {
        return;
    };
    let meta: Meta = match toml::from_str(&text) {
        Ok(meta) => meta,
        Err(error) => {
            errors.push(toml_error(&path, &text, 1, &error));
            return;
        }
    };
    // A value that is not an id could be anything, question text included,
    // so it is refused here and never printed.
    let mut bad = false;
    let mut add = |prefix: &str, owner: Option<&str>, id: &str, kind, chapter| {
        if !is_kebab_case(id) {
            bad = true;
            return;
        }
        let key = match owner {
            Some(owner) => format!("{prefix}:{owner}/{id}"),
            None => format!("{prefix}:{id}"),
        };
        let item = Item {
            path: path.clone(),
            kind,
            chapter,
        };
        ids.insert(key, item);
    };

    let owner = meta.master.or(meta.id);
    match owner.as_deref() {
        Some(owner) if is_kebab_case(owner) => {
            let (own, question) = if boss {
                ("boss", "boss-question")
            } else {
                ("master", "question")
            };
            add(own, None, owner, None, None);
            for item in meta.questions.iter().chain(&meta.phase2) {
                let kind = Some(item.kind);
                add(question, Some(owner), &item.id, kind, item.chapter);
            }
            for trap in &meta.traps {
                add("slot", Some(owner), &trap.slot, Some(Kind::Trap), None);
            }
            for incident in &meta.incidents {
                let kind = Some(Kind::Incident);
                add("slot", Some(owner), &incident.slot, kind, None);
            }
            let chapters = meta
                .chapters
                .iter()
                .flat_map(|chapter| std::iter::once(chapter).chain(&chapter.variants));
            for file in chapters.flat_map(|chapter| &chapter.files) {
                let kind = match file.role.as_str() {
                    "trap" => Kind::Trap,
                    "incident" => Kind::Incident,
                    _ => continue,
                };
                if let Some(slot) = &file.slot {
                    add("slot", Some(owner), slot, Some(kind), None);
                }
            }
        }
        _ => bad = true,
    }
    if bad {
        let message = "an id is missing or is not kebab-case".to_string();
        errors.push(ContentError::new(&path, None, ErrorKind::Format(message)));
    }
}
