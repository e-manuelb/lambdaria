//! The incident catalog (`content/project/incidents/<id>/`, M4.5 Task 18,
//! build mode spec §9): the on-call incidents the game offers to a linked
//! project. The same list serves every track.
//!
//! Each folder has a `meta.toml` (the id, the stage the project must have
//! passed and a one-line summary for the game's list) and the title and
//! story in `pt.md` and `en.md`. The game puts the title and the story in a
//! prefilled GitHub issue. The tests that prove a fix
//! live in the track's template repository, never here.

use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use lambdaria_shared::build::{
    MAX_OWNER_LEN, MAX_REPO_NAME_LEN, MAX_STAGE, RepoRef, incident_issue_url,
};
use lambdaria_shared::content::Lang;
use serde::{Deserialize, Serialize};

use crate::check::Report;
use crate::error::{ContentError, ErrorKind};
use crate::lesson::{
    ContentTree, folder_name, is_present, kebab_id, only_subdirs, read_file, read_toml,
};

/// The folder of `content/` that belongs to every track's project.
pub(crate) const PROJECT_DIR: &str = "project";
const INCIDENTS_DIR: &str = "incidents";

/// Word limit of a story, to keep it a short read. It does not bound the
/// link the story travels in: [`ISSUE_LINK_BYTES`] does.
pub const STORY_WORDS: usize = 400;

/// Size limit of an incident's prefilled issue link, in bytes. The title,
/// the story, the marker and the label travel percent-encoded in it, and GitHub refuses
/// links of more than about 8 KB.
pub const ISSUE_LINK_BYTES: usize = 8_000;

/// Character limit of a summary, which shares its row with the title.
pub const SUMMARY_CHARS: usize = 120;

/// One incident folder.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Incident {
    pub dir: PathBuf,
    pub meta: IncidentMeta,
    /// Both languages, always: the loader refuses a folder without one.
    pub texts: BTreeMap<Lang, IncidentText>,
}

/// `meta.toml`: what is the same in every language.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct IncidentMeta {
    /// Such as `"slow-database"`; also the folder's name, the end of the
    /// issue's label and the end of the check run's name.
    #[serde(deserialize_with = "kebab_id")]
    pub id: String,
    /// The stage the project must have passed, 0 to 8.
    pub needs_stage: u8,
    /// The `[summary]` table: what people see going wrong, in one line per
    /// language. Never the cause or the fix, which the player has to find.
    // Book ch. 8 (hash maps): a map keyed by language can lack one, so a
    // missing text is a value the check names, not a TOML error that stops
    // at the first problem.
    #[serde(default)]
    pub summary: BTreeMap<Lang, String>,
}

/// `pt.md` or `en.md`: a `# Title` line, then the story in Markdown.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IncidentText {
    pub title: String,
    pub story: String,
}

/// One incident in one language, as the importer stores it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct IncidentStory {
    pub id: String,
    pub needs_stage: u8,
    pub title: String,
    pub story: String,
    /// `None` only in a document stored before incidents had one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub summary: Option<String>,
}

/// Loads every incident under `dir` (`content/project/`), by id. A tree
/// with no `incidents/` folder has none.
pub(crate) fn load(dir: &Path, errors: &mut Vec<ContentError>) -> Vec<Incident> {
    let mut incidents = Vec::new();
    for folder in only_subdirs(dir, errors) {
        let name = folder_name(&folder);
        if name != INCIDENTS_DIR {
            errors.push(ContentError::new(
                &folder,
                None,
                ErrorKind::Naming(format!("`{name}` is not a folder of `{PROJECT_DIR}/`")),
            ));
            continue;
        }
        for incident_dir in only_subdirs(&folder, errors) {
            incidents.extend(load_incident(incident_dir, errors));
        }
    }
    incidents
}

/// Fails if the files of `dir` cannot be reached.
// Book ch. 9 (recoverable errors): listing a folder needs read permission and
// looking a name up in it needs search permission, so both are tried.
// `try_exists` returns the error that `exists` would report as "not there".
fn readable(dir: &Path) -> io::Result<()> {
    fs::read_dir(dir)?;
    dir.join("meta.toml").try_exists()?;
    Ok(())
}

fn load_incident(dir: PathBuf, errors: &mut Vec<ContentError>) -> Option<Incident> {
    // One error for the folder, not one "missing" error for each file.
    if let Err(err) = readable(&dir) {
        errors.push(ContentError::new(
            &dir,
            None,
            ErrorKind::Io(err.to_string()),
        ));
        return None;
    }
    // Read all three files before giving up, so one run reports every
    // problem of the folder.
    let meta = read_toml(&dir, "meta.toml", errors);
    let mut texts = BTreeMap::new();
    for (lang, name) in [(Lang::Pt, "pt.md"), (Lang::En, "en.md")] {
        if let Some(text) = load_text(&dir, name, errors) {
            texts.insert(lang, text);
        }
    }
    // Book ch. 6 (`?` on `Option`): no `meta.toml`, no incident; the reason
    // is already in `errors`.
    Some(Incident {
        meta: meta?,
        dir,
        texts,
    })
}

fn load_text(
    dir: &Path,
    name: &'static str,
    errors: &mut Vec<ContentError>,
) -> Option<IncidentText> {
    let path = dir.join(name);
    if !is_present(&path) {
        errors.push(ContentError::new(dir, None, ErrorKind::MissingFile(name)));
        return None;
    }
    let source = read_file(&path, errors)?;
    let text = parse_text(&source);
    if text.is_none() {
        errors.push(ContentError::new(
            &path,
            Some(1),
            ErrorKind::Format("expected a `# Title` line and then the story".to_string()),
        ));
    }
    text
}

/// Splits `source` into its title and story; `None` if either is missing.
pub(crate) fn parse_text(source: &str) -> Option<IncidentText> {
    // Book ch. 6 (`?` on `Option`): each step that finds nothing ends the
    // function with `None`.
    let (first, rest) = source.split_once('\n')?;
    // The CR of a CRLF file ends the line: it is not part of the title.
    let first = first.strip_suffix('\r').unwrap_or(first);
    // Line breaks stay in the title, at its ends too, for the check to
    // refuse them; `trim` would drop them without a word.
    // Book ch. 13 (closures): the closure says which characters to cut.
    let title = first
        .strip_prefix("# ")?
        .trim_matches(|c: char| c.is_whitespace() && !is_line_break(c));
    let story = rest.trim();
    // A title of nothing but line breaks is still no title.
    (!title.trim().is_empty() && !story.is_empty()).then(|| IncidentText {
        title: title.to_string(),
        story: story.to_string(),
    })
}

/// Checks every incident of a tree that loaded.
pub(crate) fn check(tree: &ContentTree, report: &mut Report) {
    report.errors.extend(problems(&tree.incidents));
}

/// What is wrong with `incidents`. The loader calls it too: a tree with a
/// load error never reaches `check`.
// Book ch. 4 (slices): `&[Incident]` borrows the list, wherever it is kept.
pub(crate) fn problems(incidents: &[Incident]) -> Vec<ContentError> {
    let mut report = Report::default();
    for incident in incidents {
        check_incident(incident, &mut report);
    }
    report.errors
}

/// Checks one incident: its folder's name, its stage, its summaries, its
/// titles, the length of its stories and the size of its issue links.
fn check_incident(incident: &Incident, report: &mut Report) {
    let IncidentMeta {
        id,
        needs_stage,
        summary,
    } = &incident.meta;
    let meta_path = incident.dir.join("meta.toml");
    let folder = folder_name(&incident.dir);
    if folder != *id {
        report.error(
            &meta_path,
            None,
            ErrorKind::Naming(format!("id `{id}` is not the folder's name, `{folder}`")),
        );
    }
    if *needs_stage > MAX_STAGE {
        report.error(
            &meta_path,
            None,
            ErrorKind::Structure(format!(
                "needs_stage is {needs_stage}, but the last stage is {MAX_STAGE}"
            )),
        );
    }
    for lang in Lang::ALL {
        let text = summary.get(&lang).map_or("", String::as_str);
        for kind in summary_problems(lang, text) {
            report.error(&meta_path, None, kind);
        }
    }
    for (lang, text) in &incident.texts {
        let path = incident.dir.join(format!("{}.md", lang.code()));
        if has_line_break(&text.title) {
            report.error(&path, Some(1), ErrorKind::TitleLineBreak { lang: *lang });
        }
        let words = text.story.split_whitespace().count();
        if words > STORY_WORDS {
            report.error(
                &path,
                None,
                ErrorKind::TooLong {
                    what: "the story".to_string(),
                    words,
                    limit: STORY_WORDS,
                },
            );
        }
        let bytes = issue_link_bytes(id, text);
        if bytes > ISSUE_LINK_BYTES {
            report.error(
                &path,
                None,
                ErrorKind::LinkTooLong {
                    bytes,
                    limit: ISSUE_LINK_BYTES,
                },
            );
        }
    }
}

/// What is wrong with a summary; a missing one comes as `""`.
fn summary_problems(lang: Lang, text: &str) -> Vec<ErrorKind> {
    if text.trim().is_empty() {
        return vec![ErrorKind::SummaryMissing { lang }];
    }
    let mut problems = Vec::new();
    if has_line_break(text) {
        problems.push(ErrorKind::SummaryLineBreak { lang });
    }
    // Book ch. 8 (strings): `len` would count bytes, and an accented letter
    // takes two of them; `chars` counts what the reader sees as letters.
    let chars = text.chars().count();
    if chars > SUMMARY_CHARS {
        problems.push(ErrorKind::SummaryTooLong {
            lang,
            chars,
            limit: SUMMARY_CHARS,
        });
    }
    problems
}

/// Whether `text` would show on more than one line.
fn has_line_break(text: &str) -> bool {
    text.contains(is_line_break)
}

fn is_line_break(c: char) -> bool {
    // Unicode has more line breaks than `\n` and `\r`: vertical tab, form
    // feed, next line, line separator and paragraph separator.
    // Book ch. 8 (strings): a `char` is any Unicode scalar value, written
    // `\u{...}` by its number.
    matches!(
        c,
        '\n' | '\r' | '\u{b}' | '\u{c}' | '\u{85}' | '\u{2028}' | '\u{2029}'
    )
}

/// The size of the link the game would open for this incident, in the
/// repository with the longest names GitHub allows: if that one fits, the
/// link of every player's repository fits.
fn issue_link_bytes(id: &str, text: &IncidentText) -> usize {
    let longest_repo = RepoRef {
        owner: "o".repeat(MAX_OWNER_LEN),
        name: "r".repeat(MAX_REPO_NAME_LEN),
    };
    // Book ch. 8 (strings): `len` counts bytes, not characters. An encoded
    // link is plain ASCII, so here the two are the same number.
    incident_issue_url(&longest_repo, &text.title, &text.story, id).len()
}

/// `incidents` in `lang`, for the importer.
// Book ch. 13 (iterators): `filter_map` with `?` inside skips an incident
// that lacks the language; the loader leaves none like that.
pub(crate) fn stories(incidents: &[Incident], lang: Lang) -> Vec<IncidentStory> {
    incidents
        .iter()
        .filter_map(|incident| {
            let text = incident.texts.get(&lang)?;
            Some(IncidentStory {
                id: incident.meta.id.clone(),
                needs_stage: incident.meta.needs_stage,
                title: text.title.clone(),
                story: text.story.clone(),
                summary: incident.meta.summary.get(&lang).cloned(),
            })
        })
        .collect()
}
