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

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use lambdaria_shared::content::Lang;
use serde::Deserialize;

use crate::check::Report;
use crate::error::{ContentError, ErrorKind};
use crate::lesson::{read_file, toml_error};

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
    pub lang: Lang,
    pub chapter: u8,
    pub words: usize,
    pub reason: String,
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
        if !path.exists() {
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
            let key = (entry.master.as_str(), entry.lang, entry.chapter);
            if entry.reason.trim().is_empty() {
                errors.push(ContentError::new(
                    path,
                    None,
                    ErrorKind::Structure(format!(
                        "length baseline entry {} ({}) chapter {} has no reason",
                        entry.master, entry.lang, entry.chapter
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
                            "{} ({}) chapter {}",
                            entry.master, entry.lang, entry.chapter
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
    /// master, language and chapter, and no more words than recorded.
    pub fn covers(&self, master: &str, lang: Lang, chapter: u8, words: usize) -> Option<usize> {
        self.entries.iter().position(|entry| {
            entry.master == master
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
                        "stale length baseline entry: {} ({}) chapter {} has no finding of {} words or fewer; remove or update the entry",
                        entry.master, entry.lang, entry.chapter, entry.words
                    )),
                );
            }
        }
    }
}
