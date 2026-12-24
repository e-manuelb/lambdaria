//! The list of examples whose output varies by machine
//! (`crates/content/data/run-examples-varies.toml`, ADR 017).
//!
//! Some recorded outputs cannot be the same everywhere: a timing, an
//! operating system message, a count that depends on identity hashing.
//! `run-examples` still runs a listed example, and it must still finish
//! without an error or a timeout, but its output is not compared: it is a
//! warning. Like the baselines of `baseline.rs`, every entry needs a
//! reason, no entry is listed twice, and an entry that names no example is
//! stale and fails the run.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use lambdaria_shared::content::{Lang, Track};
use serde::Deserialize;

use crate::error::{ContentError, ErrorKind};
use crate::lesson::{ContentTree, toml_error};
use crate::run::{self, Example, RunnerKind};

/// Where the list lives, relative to the repository root.
pub const VARIES_FILE: &str = "crates/content/data/run-examples-varies.toml";

/// The reviewed list shipped with the crate.
const BUNDLED: &str = include_str!("../data/run-examples-varies.toml");

/// The examples whose output is not compared.
#[derive(Debug, Default)]
pub struct VariesList {
    /// The file the entries came from.
    pub path: PathBuf,
    pub entries: Vec<VariesEntry>,
}

/// One listed example: a file of a master, with the reason its output
/// varies.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct VariesEntry {
    /// `<track>/<island>/<NN>-<master-id>`, as in the content tree.
    pub master: String,
    /// The example's file name, as the lesson's `##` heading shows it.
    pub file: String,
    /// The example's track (`java`, `rust`, `kotlin`, `python`, `js-ts` or
    /// `go`, `csharp`, `php`, `c-cpp` or `ruby`), so a core file with variants in several languages can list
    /// only one of them. Absent means `java`, so the entries written before
    /// the Rust runner keep their meaning.
    #[serde(default)]
    pub track: Option<Track>,
    pub reason: String,
}

impl VariesEntry {
    /// Whether this entry names `example`.
    pub fn names(&self, example: &Example) -> bool {
        // Book ch. 6 (`Option`): `unwrap_or` gives the default for `None`,
        // here the track the list had before it had a `track` key.
        self.master == example.master
            && self.file == example.file_name
            && RunnerKind::Track(self.track.unwrap_or(Track::Java)) == example.kind
    }
}

/// The file's shape: a list of `[[examples]]` tables.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct VariesFile {
    #[serde(default)]
    examples: Vec<VariesEntry>,
}

impl VariesList {
    /// The list in `crates/content/data/run-examples-varies.toml`.
    pub fn bundled() -> Result<VariesList, Vec<ContentError>> {
        VariesList::parse(Path::new(VARIES_FILE), BUNDLED)
    }

    /// Parses the list text read from `path`. Every entry needs a reason,
    /// and no example is listed twice.
    pub fn parse(path: &Path, text: &str) -> Result<VariesList, Vec<ContentError>> {
        let file: VariesFile =
            toml::from_str(text).map_err(|err| vec![toml_error(path, text, 1, &err)])?;
        let mut errors = Vec::new();
        // Book ch. 8 (collections): `insert` on a set returns `false` when
        // the value was already there, which finds the duplicates in one pass.
        let mut seen = BTreeSet::new();
        for entry in &file.examples {
            if entry.reason.trim().is_empty() {
                errors.push(ContentError::new(
                    path,
                    None,
                    ErrorKind::Structure(format!(
                        "varies entry {} {} has no reason",
                        entry.master, entry.file
                    )),
                ));
            }
            if !seen.insert((entry.master.as_str(), entry.file.as_str())) {
                errors.push(ContentError::new(
                    path,
                    None,
                    ErrorKind::Duplicate {
                        what: "varies entry",
                        id: format!("{} {}", entry.master, entry.file),
                    },
                ));
            }
        }
        if errors.is_empty() {
            Ok(VariesList {
                path: path.to_path_buf(),
                entries: file.examples,
            })
        } else {
            Err(errors)
        }
    }

    /// The reason recorded for this example, if it is listed.
    // Book ch. 6 (`Option`): `None` means "not listed", so the caller has to
    // handle both cases.
    pub fn reason(&self, example: &Example) -> Option<&str> {
        self.entries
            .iter()
            .find(|entry| entry.names(example))
            .map(|entry| entry.reason.as_str())
    }

    /// Sets `varies` on every listed example of `examples`.
    pub fn mark(&self, examples: &mut [Example]) {
        for example in examples {
            example.varies = self.reason(example).map(str::to_string);
        }
    }

    /// The entries that do not name exactly one example: stale ones (no
    /// example with an output in any language of the whole `tree`) and
    /// ambiguous ones (more than one in the same language). The whole tree
    /// counts, whatever `--lang` and `--only` select, so a narrow run does
    /// not call an entry stale.
    pub fn check(&self, tree: &ContentTree) -> Vec<ContentError> {
        // Book ch. 13 (iterators): `map` and `collect` build one list of
        // examples per language.
        let per_lang: Vec<(Lang, Vec<Example>)> = Lang::ALL
            .iter()
            .map(|&lang| (lang, run::collect(tree, lang, None)))
            .collect();
        let mut errors = Vec::new();
        for entry in &self.entries {
            let mut found = false;
            for (lang, examples) in &per_lang {
                let count = examples
                    .iter()
                    .filter(|example| entry.names(example))
                    .count();
                found |= count > 0;
                if count > 1 {
                    errors.push(ContentError::new(
                        &self.path,
                        None,
                        ErrorKind::Structure(format!(
                            "ambiguous varies entry: {} {} names {count} examples in {lang}",
                            entry.master, entry.file
                        )),
                    ));
                }
            }
            if !found {
                errors.push(ContentError::new(
                    &self.path,
                    None,
                    ErrorKind::Structure(format!(
                        "stale varies entry: {} {} is not an example with an output; remove the entry",
                        entry.master, entry.file
                    )),
                ));
            }
        }
        errors
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(text: &str) -> Result<VariesList, Vec<ContentError>> {
        VariesList::parse(Path::new("varies.toml"), text)
    }

    #[test]
    fn varies_entry_needs_a_reason() {
        let errors = parse(
            "[[examples]]\nmaster = \"core/networking/01-round-trip-time\"\nfile = \"Rtt.java\"\nreason = \"  \"\n",
        )
        .unwrap_err();
        assert_eq!(errors.len(), 1);
        assert!(
            errors[0].to_string().contains("has no reason"),
            "{}",
            errors[0]
        );
        // A missing `reason` key is a TOML error.
        assert!(
            parse("[[examples]]\nmaster = \"core/networking/01-round-trip-time\"\nfile = \"Rtt.java\"\n")
                .is_err()
        );
    }

    #[test]
    fn varies_entry_listed_twice_fails() {
        let entry =
            "[[examples]]\nmaster = \"core/a/01-b\"\nfile = \"A.java\"\nreason = \"timing\"\n";
        let errors = parse(&format!("{entry}{entry}")).unwrap_err();
        assert_eq!(errors.len(), 1);
        assert!(
            errors[0].to_string().contains("duplicate varies entry"),
            "{}",
            errors[0]
        );
        assert_eq!(parse(entry).unwrap().entries.len(), 1);
    }

    fn example(master: &str, file: &str, track: Track) -> Example {
        Example {
            kind: RunnerKind::Track(track),
            lang: String::new(),
            path: PathBuf::from("pt.md"),
            master: master.to_string(),
            line: 1,
            file_name: file.to_string(),
            code: String::new(),
            expected: String::new(),
            deps: vec![],
            command: None,
            varies: None,
        }
    }

    #[test]
    fn varies_entry_matches_by_track() {
        let list = parse(
            "[[examples]]\nmaster = \"core/a/01-b\"\nfile = \"Rtt.java\"\ntrack = \"rust\"\nreason = \"timing\"\n",
        )
        .unwrap();
        let rust = example("core/a/01-b", "Rtt.java", Track::Rust);
        let java = example("core/a/01-b", "Rtt.java", Track::Java);
        assert_eq!(list.reason(&rust), Some("timing"));
        assert_eq!(list.reason(&java), None);
        // An unknown track is a TOML error.
        assert!(
            parse(
                "[[examples]]\nmaster = \"a\"\nfile = \"b\"\ntrack = \"cobol\"\nreason = \"r\"\n"
            )
            .is_err()
        );
    }

    #[test]
    fn varies_entry_without_track_means_java() {
        let list = parse(
            "[[examples]]\nmaster = \"core/a/01-b\"\nfile = \"main.rs\"\nreason = \"timing\"\n",
        )
        .unwrap();
        assert_eq!(list.entries[0].track, None);
        assert_eq!(
            list.reason(&example("core/a/01-b", "main.rs", Track::Java)),
            Some("timing")
        );
        assert_eq!(
            list.reason(&example("core/a/01-b", "main.rs", Track::Rust)),
            None
        );
    }

    #[test]
    fn bundled_list_parses() {
        let list = VariesList::bundled().expect("the bundled list parses");
        assert_eq!(list.entries.len(), 8);
    }
}
