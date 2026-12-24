//! The length baseline (ADR 017): chapters that were already over the
//! Atlas word limit in the Atlas itself. The conversion is faithful, so it
//! does not shorten them; each one is recorded in
//! `lambdaria-quiz/checks/length-baseline.toml` with its reason, and only a
//! new finding fails `check-quiz`.
//!
//! An entry hides its finding only while the chapter does not grow past the
//! recorded word count. An entry whose finding is gone (the chapter was
//! shortened, or the master moved) is stale and fails the check, so the
//! file never hides more than it says.
//!
//! The gaps baseline (`checks/gaps-baseline.toml`, below) follows the same
//! rules for the gap checks of `gaps.rs`, keyed by question id and term.

use std::collections::BTreeSet;
use std::fmt;
use std::path::{Path, PathBuf};

use lambdaria_shared::content::{Lang, Track};
use serde::Deserialize;

use crate::check::Report;
use crate::error::{ContentError, ErrorKind};
use crate::gaps::{Gap, GapCheck};
use crate::lesson::{is_present, read_file, toml_error};

/// Where the baseline lives, relative to the `lambdaria-quiz` root.
pub const LENGTH_BASELINE: &str = "checks/length-baseline.toml";

/// The known length findings.
#[derive(Debug, Default)]
pub struct LengthBaseline {
    /// The file the entries came from; empty for the default baseline.
    pub path: PathBuf,
    pub entries: Vec<LengthEntry>,
}

/// One known finding: a chapter of a master in one language, which had
/// `words` words (lesson and questions together) when it was recorded.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LengthEntry {
    /// `<track>/<island>/<NN>-<master-id>`, as in both trees.
    pub master: String,
    /// The track whose pass of the check found it (ADR 035); an entry
    /// without one is Java's, which sees the originals.
    #[serde(default = "java")]
    pub track: Track,
    pub lang: Lang,
    pub chapter: u8,
    pub words: usize,
    pub reason: String,
}

/// The track of a baseline entry that names none.
// Book ch. 10 (serde defaults): `default = "java"` calls this function for
// a missing key, so every entry written before tracks existed stays valid
// and means what it meant: the Java (original) pass.
fn java() -> Track {
    Track::Java
}

/// `" [rust]"` after an entry's master for another track than Java.
fn track_note(track: Track) -> String {
    if track == Track::Java {
        String::new()
    } else {
        format!(" [{track}]")
    }
}

/// The file's shape: a list of `[[chapters]]` tables.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct BaselineFile {
    #[serde(default)]
    chapters: Vec<LengthEntry>,
}

impl LengthBaseline {
    /// Reads `<quiz_dir>/checks/length-baseline.toml`. No file means an
    /// empty baseline: every finding fails.
    // Book ch. 9 (error handling): a missing file is not an error here, so
    // it becomes `Ok` with an empty baseline; a file that cannot be read or
    // parsed is an `Err` that names the file and the line.
    pub fn load(quiz_dir: &Path) -> Result<LengthBaseline, Vec<ContentError>> {
        let path = quiz_dir.join(LENGTH_BASELINE);
        if !is_present(&path) {
            return Ok(LengthBaseline::default());
        }
        let mut errors = Vec::new();
        let Some(text) = read_file(&path, &mut errors) else {
            return Err(errors);
        };
        LengthBaseline::parse(&path, &text)
    }

    /// Parses the baseline text read from `path`. Every entry needs a
    /// reason, and no chapter is listed twice.
    pub fn parse(path: &Path, text: &str) -> Result<LengthBaseline, Vec<ContentError>> {
        let file: BaselineFile =
            toml::from_str(text).map_err(|err| vec![toml_error(path, text, 1, &err)])?;
        let mut errors = Vec::new();
        // Book ch. 8 (collections): `insert` on a set returns `false` when
        // the value was already there, which finds the duplicates in one pass.
        let mut seen = BTreeSet::new();
        for entry in &file.chapters {
            let key = (
                entry.master.as_str(),
                entry.track,
                entry.lang,
                entry.chapter,
            );
            if entry.reason.trim().is_empty() {
                errors.push(ContentError::new(
                    path,
                    None,
                    ErrorKind::Structure(format!(
                        "length baseline entry {}{} ({}) chapter {} has no reason",
                        entry.master,
                        track_note(entry.track),
                        entry.lang,
                        entry.chapter
                    )),
                ));
            }
            if !seen.insert(key) {
                errors.push(ContentError::new(
                    path,
                    None,
                    ErrorKind::Duplicate {
                        what: "length baseline entry",
                        id: format!(
                            "{}{} ({}) chapter {}",
                            entry.master,
                            track_note(entry.track),
                            entry.lang,
                            entry.chapter
                        ),
                    },
                ));
            }
        }
        if errors.is_empty() {
            Ok(LengthBaseline {
                path: path.to_path_buf(),
                entries: file.chapters,
            })
        } else {
            Err(errors)
        }
    }

    /// The index of the entry that covers this chapter finding, if any: same
    /// master, track, language and chapter, and no more words than recorded.
    pub fn covers(
        &self,
        master: &str,
        track: Track,
        lang: Lang,
        chapter: u8,
        words: usize,
    ) -> Option<usize> {
        self.entries.iter().position(|entry| {
            entry.master == master
                && entry.track == track
                && entry.lang == lang
                && entry.chapter == chapter
                && words <= entry.words
        })
    }

    /// Reports every entry that hid no finding (`used` holds the indexes of
    /// those that did) as a stale-entry error.
    pub fn report_stale(&self, used: &BTreeSet<usize>, report: &mut Report) {
        for (index, entry) in self.entries.iter().enumerate() {
            if !used.contains(&index) {
                report.error(
                    &self.path,
                    None,
                    ErrorKind::Structure(format!(
                        "stale length baseline entry: {}{} ({}) chapter {} has no finding of {} words or fewer; remove or update the entry",
                        entry.master,
                        track_note(entry.track),
                        entry.lang,
                        entry.chapter,
                        entry.words
                    )),
                );
            }
        }
    }
}

// ---------------------------------------------------------------------------
// The gaps baseline
// ---------------------------------------------------------------------------

/// Where the gaps baseline lives, relative to the `lambdaria-quiz` root.
pub const GAPS_BASELINE: &str = "checks/gaps-baseline.toml";

/// The known gap findings (ADR 017): terms that questions, traps and
/// incidents already used before the lesson taught them in the Atlas
/// itself. Written by `check-quiz --write-baseline`; only a new finding
/// fails, and so does an entry whose finding is gone.
#[derive(Debug, Default)]
pub struct GapsBaseline {
    /// The file the entries came from; empty for the default baseline.
    pub path: PathBuf,
    pub entries: Vec<GapEntry>,
}

/// One known gap: a term in one question, trap or incident of a master, in
/// one language, found by one of the two checks.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GapEntry {
    /// `<track>/<island>/<NN>-<master-id>`, as in both trees.
    pub master: String,
    /// The track whose pass found it; none means Java (the originals).
    #[serde(default = "java")]
    pub track: Track,
    pub lang: Lang,
    pub check: GapCheck,
    /// The question id or the trap or incident slot.
    pub id: String,
    pub term: String,
}

/// The file's shape: a list of `[[gaps]]` tables.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct GapsFile {
    #[serde(default)]
    gaps: Vec<GapEntry>,
}

impl GapsBaseline {
    /// Reads `<quiz_dir>/checks/gaps-baseline.toml`. No file means an empty
    /// baseline: every finding fails.
    pub fn load(quiz_dir: &Path) -> Result<GapsBaseline, Vec<ContentError>> {
        let path = quiz_dir.join(GAPS_BASELINE);
        if !is_present(&path) {
            return Ok(GapsBaseline::default());
        }
        let mut errors = Vec::new();
        let Some(text) = read_file(&path, &mut errors) else {
            return Err(errors);
        };
        GapsBaseline::parse(&path, &text)
    }

    /// Parses the baseline text read from `path`. No entry is listed twice.
    pub fn parse(path: &Path, text: &str) -> Result<GapsBaseline, Vec<ContentError>> {
        let file: GapsFile =
            toml::from_str(text).map_err(|err| vec![toml_error(path, text, 1, &err)])?;
        let mut seen = BTreeSet::new();
        let errors: Vec<ContentError> = file
            .gaps
            .iter()
            .filter(|entry| !seen.insert(entry.key()))
            .map(|entry| {
                ContentError::new(
                    path,
                    None,
                    ErrorKind::Duplicate {
                        what: "gaps baseline entry",
                        id: entry.to_string(),
                    },
                )
            })
            .collect();
        if errors.is_empty() {
            Ok(GapsBaseline {
                path: path.to_path_buf(),
                entries: file.gaps,
            })
        } else {
            Err(errors)
        }
    }

    /// The index of the entry that records this finding, if any.
    pub fn covers(&self, gap: &Gap) -> Option<usize> {
        let key = (
            gap.master.as_str(),
            gap.track,
            gap.lang,
            gap.check,
            gap.id.as_str(),
            gap.term.as_str(),
        );
        self.entries.iter().position(|entry| entry.key() == key)
    }

    /// Reports every entry that hid no finding (`used` holds the indexes of
    /// those that did) as a stale-entry error.
    pub fn report_stale(&self, used: &BTreeSet<usize>, report: &mut Report) {
        for (index, entry) in self.entries.iter().enumerate() {
            if !used.contains(&index) {
                report.error(
                    &self.path,
                    None,
                    ErrorKind::Structure(format!(
                        "stale gaps baseline entry: {entry} is no longer found; remove the entry"
                    )),
                );
            }
        }
    }

    /// The baseline file that records exactly `gaps`, one `[[gaps]]` table
    /// per finding, sorted, so two runs on the same trees write the same
    /// bytes. Every value is a path, a language, a check name, a
    /// kebab-case id or a term made of `[A-Za-z0-9_.@]`, so none needs
    /// escaping inside the quotes. `track` is written only for another
    /// track than Java, so a tree without variants writes what it did.
    pub fn render(gaps: &[Gap]) -> String {
        let mut keys: Vec<GapKey> = gaps
            .iter()
            .map(|gap| {
                (
                    gap.master.as_str(),
                    gap.track,
                    gap.lang,
                    gap.check,
                    gap.id.as_str(),
                    gap.term.as_str(),
                )
            })
            .collect();
        keys.sort();
        keys.dedup();
        let mut text = String::from(GAPS_HEADER);
        for (master, track, lang, check, id, term) in keys {
            let track = if track == Track::Java {
                String::new()
            } else {
                format!("track = \"{track}\"\n")
            };
            text.push_str(&format!(
                "\n[[gaps]]\nmaster = \"{master}\"\n{track}lang = \"{lang}\"\ncheck = \"{check}\"\nid = \"{id}\"\nterm = \"{term}\"\n"
            ));
        }
        text
    }
}

/// The comment at the top of the written baseline.
const GAPS_HEADER: &str = "\
# Known gap findings (ADR 017): terms that a question, trap or incident uses
# before its master teaches them, found in the Atlas text itself by the
# ports of the Atlas `checar-lacunas.js` (check = \"lessons\") and
# `checar-lacunas-perguntas.js` (check = \"questions\"). The conversion keeps
# the Atlas text, so `lambdaria-content check-quiz` skips these; any other
# finding fails, and so does an entry whose finding is gone.
#
# Written by `lambdaria-content check-quiz --write-baseline`; do not edit by
# hand. A new finding is fixed in the content, not added here: this file
# only shrinks.
";

/// What makes a gap entry unique: master, track, language, check, id and
/// term.
type GapKey<'a> = (&'a str, Track, Lang, GapCheck, &'a str, &'a str);

impl GapEntry {
    /// What makes an entry unique.
    fn key(&self) -> GapKey<'_> {
        (
            self.master.as_str(),
            self.track,
            self.lang,
            self.check,
            self.id.as_str(),
            self.term.as_str(),
        )
    }
}

impl fmt::Display for GapEntry {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{}{} ({}) `{}` term `{}` ({} check)",
            self.master,
            track_note(self.track),
            self.lang,
            self.id,
            self.term,
            self.check
        )
    }
}
