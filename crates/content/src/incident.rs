//! The incident catalog (`content/project/incidents/<id>/`, M4.5 Task 18,
//! build mode spec §9): the on-call incidents the game offers to a linked
//! project. The same list serves every track.
//!
//! Each folder has a `meta.toml` (the id and the stage the project must
//! have passed) and the title and story in `pt.md` and `en.md`. The game
//! puts both texts in a prefilled GitHub issue. The tests that prove a fix
//! live in the track's template repository, never here.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use lambdaria_shared::build::{
    MAX_OWNER_LEN, MAX_REPO_NAME_LEN, MAX_STAGE, RepoRef, incident_label, new_issue_url,
};
use lambdaria_shared::content::Lang;
use serde::{Deserialize, Serialize};

use crate::check::Report;
use crate::error::{ContentError, ErrorKind};
use crate::lesson::{ContentTree, folder_name, kebab_id, read_file, read_toml, subdirs};

/// The folder of `content/` that belongs to every track's project.
pub(crate) const PROJECT_DIR: &str = "project";
const INCIDENTS_DIR: &str = "incidents";

/// Word limit of a story, to keep it a short read. It does not bound the
/// link the story travels in: [`ISSUE_LINK_BYTES`] does.
pub const STORY_WORDS: usize = 400;

/// Size limit of an incident's prefilled issue link, in bytes. The title,
/// the story and the label travel percent-encoded in it, and GitHub refuses
/// links of more than about 8 KB.
pub const ISSUE_LINK_BYTES: usize = 8_000;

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
}

/// Loads every incident under `dir` (`content/project/`), by id. A tree
/// with no `incidents/` folder has none.
pub(crate) fn load(dir: &Path, errors: &mut Vec<ContentError>) -> Vec<Incident> {
    let mut incidents = Vec::new();
    for folder in subdirs(dir, errors) {
        let name = folder_name(&folder);
        if name != INCIDENTS_DIR {
            errors.push(ContentError::new(
                &folder,
                None,
                ErrorKind::Naming(format!("`{name}` is not a folder of `{PROJECT_DIR}/`")),
            ));
            continue;
        }
        for incident_dir in subdirs(&folder, errors) {
            incidents.extend(load_incident(incident_dir, errors));
        }
    }
    incidents
}

fn load_incident(dir: PathBuf, errors: &mut Vec<ContentError>) -> Option<Incident> {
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
    if !path.exists() {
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
    let title = first.strip_prefix("# ")?.trim();
    let story = rest.trim();
    (!title.is_empty() && !story.is_empty()).then(|| IncidentText {
        title: title.to_string(),
        story: story.to_string(),
    })
}

/// Checks each incident: its folder's name, its stage, the length of
/// its stories and the size of its issue links.
pub(crate) fn check(tree: &ContentTree, report: &mut Report) {
    for incident in &tree.incidents {
        let IncidentMeta { id, needs_stage } = &incident.meta;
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
        for (lang, text) in &incident.texts {
            let path = incident.dir.join(format!("{}.md", lang.code()));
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
    new_issue_url(&longest_repo, &text.title, &text.story, &incident_label(id)).len()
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
            })
        })
        .collect()
}
