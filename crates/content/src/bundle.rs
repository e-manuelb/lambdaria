//! Everything the server's importer writes for one content version
//! (ADR 029): the public lesson views per language, the private assessment
//! and a SHA-256 digest of each tree.
//!
//! `build` runs the same checks as `lambdaria-content check` and, when the
//! quiz is given, `check-quiz` (with its baselines). Nothing is built from
//! trees that fail them. With [`QuizOnly::Skip`], a quiz master or boss
//! that `content/` does not have yet is left out with a warning instead.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use lambdaria_shared::content::{IslandRef, Lang, MasterId, QuestionId, TechniqueId, Track};
use lambdaria_shared::lesson::{ChapterView, LessonView, Outline, PanelView, asked_in_version};
use lambdaria_shared::workshop::ExerciseView;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::check::{self, I18nStatus};
use crate::cross::{self, Baselines, QuizOnly};
use crate::error::{ContentError, ErrorKind};
use crate::incident::{self, Incident, IncidentStory};
use crate::lesson::{self, ContentTree};
use crate::project::{self, TrackProject};
use crate::quiz::{
    self, AttackFormat, Boss, IncidentText, Nature, QuestionKind, QuestionText, QuizMaster,
    QuizPanel, QuizTree, Text, TrapText,
};
use crate::view;
use crate::workshop;

/// One content version, ready to be written.
#[derive(Debug)]
pub struct Bundle {
    /// What the views were built from, in lowercase hex: the content
    /// tree's digest together with `BUNDLE_FORMAT_VERSION` and the atlas
    /// base URL (see [`content_digest`]).
    pub content_digest: String,
    /// SHA-256 of the quiz tree; `None` when the import has no quiz.
    pub quiz_digest: Option<String>,
    /// The public views, per language.
    pub views: BTreeMap<Lang, LangViews>,
    /// The private half; `None` without the quiz. Never served (ADR 004).
    pub assessment: Option<Assessment>,
    /// The project part: each track's checked `project.toml`. A track
    /// without the file is not in the map (M4.5 build mode).
    pub projects: BTreeMap<Track, TrackProject>,
    /// The on-call incidents, by id, in both languages (M4.5 build mode).
    pub incidents: Vec<Incident>,
    /// Each track's workshop exercises, per language and already in the
    /// shape the route serves, so without their solutions (M4.5 build
    /// mode).
    pub workshop: BTreeMap<Lang, BTreeMap<Track, Vec<ExerciseView>>>,
    /// The quiz masters and bosses left out because `content/` does not
    /// have them yet, one warning each. Always empty with
    /// [`QuizOnly::Error`].
    pub skipped: Vec<ContentError>,
}

/// The public views of one language.
#[derive(Debug)]
pub struct LangViews {
    /// Its `version` is 0: the importer sets it.
    pub outline: Outline,
    /// One per master, in the tree's order.
    pub lessons: Vec<LessonEntry>,
}

/// One master's lesson in one language, with where it lives.
#[derive(Debug)]
pub struct LessonEntry {
    pub master: MasterId,
    pub track: Track,
    pub island: IslandRef,
    pub view: LessonView,
}

/// The outline document the importer stores per language: the outline
/// itself and, next to it, the project part. Storing the projects inside
/// the outline's JSONB needs no migration (ADR 029: no query looks inside
/// these documents).
///
/// The projects are public data, like the outline: the template name, the
/// stage-to-island map and the guide paths, all from `content/`. So are
/// the on-call incidents and the workshop exercises, which come in the
/// document's language only. An exercise's solution is not here.
// Book ch. 10 (serde attributes): `flatten` writes the outline's own keys
// at the top level, so the document still reads as a plain `Outline` and a
// server or a client that does not know `projects` ignores it. `default`
// reads a document stored before this field existed as "no projects", and
// `skip_serializing_if` leaves an empty map out, so a tree without project
// files stores exactly the outline it stored before.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StoredOutline {
    #[serde(flatten)]
    pub outline: Outline,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub projects: BTreeMap<Track, TrackProject>,
    /// Not the quiz's incidents, which are private: these are the stories
    /// the game puts in a player's GitHub issue.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub project_incidents: Vec<IncidentStory>,
    /// Each track's workshop exercises, in the order to show them.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub workshop: BTreeMap<Track, Vec<ExerciseView>>,
}

/// What the import log reports for each language: counts only (ADR 015).
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Counts {
    pub masters: usize,
    pub chapters: usize,
    pub questions: usize,
    pub traps: usize,
    pub incidents: usize,
    pub bosses: usize,
}

impl Bundle {
    /// Whether this version has the assessment (`has_quiz` in the
    /// database).
    pub fn has_quiz(&self) -> bool {
        self.assessment.is_some()
    }

    /// The document the importer stores for `lang`'s outline: the outline
    /// and the project part. `None` for a language with no views.
    pub fn stored_outline(&self, lang: Lang) -> Option<StoredOutline> {
        let views = self.views.get(&lang)?;
        Some(StoredOutline {
            outline: views.outline.clone(),
            projects: self.projects.clone(),
            project_incidents: incident::stories(&self.incidents, lang),
            workshop: self.workshop.get(&lang).cloned().unwrap_or_default(),
        })
    }

    /// The counts of `lang`: the masters and chapters of its lessons and
    /// the questions, traps, incidents and bosses that have its text.
    pub fn counts(&self, lang: Lang) -> Counts {
        let mut counts = Counts::default();
        if let Some(views) = self.views.get(&lang) {
            counts.masters = views.lessons.len();
            counts.chapters = views
                .lessons
                .iter()
                .map(|entry| entry.view.chapters.len())
                .sum();
        }
        if let Some(assessment) = &self.assessment {
            for master in &assessment.masters {
                counts.questions += master
                    .questions
                    .iter()
                    .filter(|item| item.texts.contains_key(&lang))
                    .count();
                counts.traps += master
                    .traps
                    .iter()
                    .filter(|item| item.texts.contains_key(&lang))
                    .count();
                counts.incidents += master
                    .incidents
                    .iter()
                    .filter(|item| item.texts.contains_key(&lang))
                    .count();
            }
            counts.bosses = assessment
                .bosses
                .iter()
                .filter(|boss| boss.texts.contains_key(&lang))
                .count();
        }
        counts
    }
}

// ---------------------------------------------------------------------------
// The private assessment
// ---------------------------------------------------------------------------
//
// These types are what the server keeps in `content_assessment` and in
// memory to judge answers. They hold the keys and every text, in each
// language (Portuguese where English is missing), so the server never reads
// the quiz files at runtime. No route ever serves them.

/// The answers of a content version: every master's questions, traps and
/// incidents, and every boss, each list sorted by id.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Assessment {
    pub masters: Vec<MasterAssessment>,
    pub bosses: Vec<BossAssessment>,
}

/// One master's assessment.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MasterAssessment {
    pub master: MasterId,
    pub questions: Vec<QuestionItem>,
    pub traps: Vec<TrapItem>,
    pub incidents: Vec<IncidentItem>,
}

/// A chapter question or a boss's phase 2 item, with its key.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct QuestionItem {
    pub id: QuestionId,
    /// From 1; `None` for a boss's phase 2 item.
    pub chapter: Option<u8>,
    pub key: AnswerKey,
    /// `neutral` or a language track id (spec 7.1).
    pub tag: String,
    pub lang: Option<String>,
    pub nature: Option<Nature>,
    pub texts: BTreeMap<Lang, QuestionItemText>,
    /// Other tracks' versions, under the same id (ADR 035).
    // Book ch. 10 (serde defaults): `default` reads an assessment stored
    // before variants existed as "no variants", and `skip_serializing_if`
    // leaves an empty list out, so the stored JSON of a question without
    // variants stays what it was.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub variants: Vec<QuestionVariantItem>,
}

/// Another track's version of a question: its own key, tag, code language
/// and texts.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct QuestionVariantItem {
    pub track: Track,
    pub key: AnswerKey,
    pub tag: String,
    pub lang: Option<String>,
    pub texts: BTreeMap<Lang, QuestionItemText>,
}

impl QuestionItem {
    /// The variant a player on `track` (`None` for a guest) gets, or `None`
    /// when they get the question itself.
    pub fn variant_for(&self, track: Option<Track>) -> Option<&QuestionVariantItem> {
        // Book ch. 6 (`Option`) and ch. 13 (closures): `and_then` looks
        // for a variant only when there is a track; a guest's `None` skips
        // straight to the original.
        track.and_then(|track| self.variants.iter().find(|v| v.track == track))
    }

    /// The question a player on `track` gets (`None` for a guest): the
    /// track's variant under the same id, else the question itself. Either
    /// way the id and chapter stay, so progress and reviews do not change.
    pub fn for_track(&self, track: Option<Track>) -> QuestionItem {
        match self.variant_for(track) {
            Some(variant) => QuestionItem {
                id: self.id.clone(),
                chapter: self.chapter,
                key: variant.key,
                tag: variant.tag.clone(),
                lang: variant.lang.clone(),
                nature: self.nature,
                texts: variant.texts.clone(),
                variants: Vec::new(),
            },
            None => QuestionItem {
                variants: Vec::new(),
                ..self.clone()
            },
        }
    }
}

/// The right answer of a question.
// Book ch. 6 (enums): as in `quiz::QuestionKind`, each kind carries only
// its own key; `tag = "type"` writes it as `{"type": "bug", "line": 4}`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum AnswerKey {
    Choice { answer: u8 },
    Bug { line: u16 },
    Complete { answer: u8 },
}

/// A question's text in one language.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct QuestionItemText {
    pub q: Option<String>,
    pub options: Vec<String>,
    pub code: Option<String>,
    pub why: String,
}

/// A trap ("find the line") and its key.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TrapItem {
    pub slot: String,
    /// The bug line, from 1.
    pub line: u16,
    pub nature: Option<Nature>,
    pub texts: BTreeMap<Lang, TrapItemText>,
    /// Other tracks' versions, under the same slot (ADR 035).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub variants: Vec<TrapVariantItem>,
}

/// Another track's version of a trap: its own bug line, code language and
/// texts.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TrapVariantItem {
    pub track: Track,
    pub line: u16,
    pub lang: String,
    /// The variant's own file name, if it has one. Left out when `None`,
    /// so a stored assessment without names stays as it was.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    pub texts: BTreeMap<Lang, TrapItemText>,
}

impl TrapItem {
    /// The variant a player on `track` gets, if the trap has one; `None`
    /// (the trap itself) for a guest.
    pub fn variant(&self, track: Option<Track>) -> Option<&TrapVariantItem> {
        let track = track?;
        self.variants.iter().find(|variant| variant.track == track)
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TrapItemText {
    pub code: String,
    pub hint: String,
    pub why: String,
    pub panels: Vec<PanelView>,
}

/// An incident and its right option.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct IncidentItem {
    pub slot: String,
    pub answer: u8,
    pub texts: BTreeMap<Lang, IncidentItemText>,
    /// Other tracks' versions, under the same slot (ADR 035).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub variants: Vec<IncidentVariantItem>,
}

/// Another track's version of an incident: its own right option and texts.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct IncidentVariantItem {
    pub track: Track,
    pub answer: u8,
    /// The variant's own file name, if it has one, as for a trap.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    pub texts: BTreeMap<Lang, IncidentItemText>,
}

impl IncidentItem {
    /// The variant a player on `track` gets, if the incident has one;
    /// `None` (the incident itself) for a guest.
    pub fn variant(&self, track: Option<Track>) -> Option<&IncidentVariantItem> {
        let track = track?;
        self.variants.iter().find(|variant| variant.track == track)
    }
}

impl MasterAssessment {
    /// The questions a player on `track` (`None` for a guest) is asked in
    /// `chapter`, a chapter of the master's lesson view: those of the
    /// version the player sees (`ChapterView::for_track`), each as the
    /// track's variant where it has one, in the assessment's order.
    pub fn chapter_questions(
        &self,
        chapter: &ChapterView,
        track: Option<Track>,
    ) -> Vec<QuestionItem> {
        let variants = chapter.variant_tracks();
        let shown = chapter.for_track(track).track;
        self.questions
            .iter()
            .filter(|item| item.chapter == Some(chapter.index))
            .filter(|item| asked_in_version(Track::from_id(&item.tag), &variants, shown))
            .map(|item| item.for_track(track))
            .collect()
    }

    /// The track of the variant [`MasterAssessment::chapter_questions`]
    /// gives for the question `id`, or `None` when it gives the original,
    /// which it does also for a track the question has no variant for.
    pub fn variant_track(&self, id: &QuestionId, track: Option<Track>) -> Option<Track> {
        let item = self.questions.iter().find(|item| item.id == *id)?;
        item.variant_for(track).map(|variant| variant.track)
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct IncidentItemText {
    pub log: String,
    /// Line number (as written in TOML) → note.
    pub notes: BTreeMap<String, String>,
    pub q: String,
    pub options: Vec<String>,
    pub hint: Option<String>,
    pub why: String,
    pub panels: Vec<PanelView>,
}

/// A boss: its requirements, attacks and phase 2 items.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BossAssessment {
    pub id: String,
    /// `<track>/<island>`.
    pub island: String,
    pub requires: Vec<MasterId>,
    pub requires_bosses: Vec<String>,
    pub attacks: Vec<AttackItem>,
    pub phase2: Vec<QuestionItem>,
    pub texts: BTreeMap<Lang, BossItemText>,
}

/// A phase 1 attack and the technique that answers it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AttackItem {
    pub id: String,
    pub format: AttackFormat,
    pub right: TechniqueId,
    pub texts: BTreeMap<Lang, AttackItemText>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AttackItemText {
    pub name: String,
    pub title: String,
    pub text: String,
    pub why: String,
}

/// A boss's name and lines in one language.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BossItemText {
    pub name: String,
    pub start: String,
    pub phase2: String,
    pub defeat: String,
    pub victory: String,
    pub locked: String,
}

// ---------------------------------------------------------------------------
// Building
// ---------------------------------------------------------------------------

/// Loads and checks both trees and builds the bundle. `quiz` is `None` or
/// an empty folder for an import without the assessment. `atlas_base` is
/// the "Open in Atlas" base URL, if one is configured (spec 6.5).
/// `quiz_only` says whether a quiz master or boss that `content/` does not
/// have yet fails the build or is skipped (see [`QuizOnly`]).
// Book ch. 9 (error handling): every load and check error of both trees is
// collected into one `Vec` before returning, instead of stopping at the
// first `Err`, so one run shows a writer everything to fix.
pub fn build(
    content: &Path,
    quiz: Option<&Path>,
    atlas_base: Option<&str>,
    quiz_only: QuizOnly,
) -> Result<Bundle, Vec<ContentError>> {
    let mut errors = Vec::new();
    let mut skipped = Vec::new();
    let quiz = match quiz {
        Some(dir) => match is_empty_dir(dir) {
            Ok(true) => None,
            Ok(false) => Some(dir),
            Err(err) => {
                errors.push(err);
                None
            }
        },
        None => None,
    };

    // The checks of `lambdaria-content check`.
    let i18n = I18nStatus::load(content).unwrap_or_else(|err| {
        errors.push(err);
        I18nStatus::default()
    });
    let tree = match lesson::load_tree(content) {
        Ok(tree) => {
            errors.extend(check::lessons(&tree, &i18n).errors);
            Some(tree)
        }
        Err(found) => {
            errors.extend(found);
            None
        }
    };

    // The checks of `lambdaria-content check-quiz`, with the baselines.
    let quiz_tree = quiz.and_then(|dir| {
        let mut report = check::Report::default();
        let mut baselines = Baselines::load(dir, &mut report);
        errors.extend(report.errors);
        match quiz::load_tree(dir) {
            Ok(mut quiz_tree) => {
                if let Some(tree) = &tree {
                    // Dropped before the checks, so nothing below (checks,
                    // views, assessment, counts) ever sees a skipped item.
                    match quiz_only {
                        QuizOnly::Error => {}
                        QuizOnly::Skip => {
                            skipped = cross::skip_quiz_only(tree, &mut quiz_tree, &mut baselines);
                        }
                    }
                    let checked = cross::check_with_baselines(tree, &quiz_tree, &i18n, &baselines);
                    errors.extend(checked.errors);
                }
                Some(quiz_tree)
            }
            Err(found) => {
                errors.extend(found);
                None
            }
        }
    });

    let content_digest = match digest(content) {
        Ok(tree) => content_digest(&tree, view::BUNDLE_FORMAT_VERSION, atlas_base),
        Err(err) => {
            errors.push(err);
            String::new()
        }
    };
    let quiz_digest = match quiz.map(digest) {
        Some(Ok(digest)) => Some(digest),
        Some(Err(err)) => {
            errors.push(err);
            None
        }
        None => None,
    };

    // Book ch. 6 (`let ... else`): past this point the tree is there and
    // no check failed; otherwise every error goes back at once.
    let (Some(tree), true) = (tree, errors.is_empty()) else {
        return Err(errors);
    };

    let bosses = quiz_tree.as_ref().map_or(&[][..], |q| &q.bosses[..]);
    let views = Lang::ALL
        .into_iter()
        .map(|lang| (lang, lang_views(&tree, bosses, lang, atlas_base)))
        .collect();
    Ok(Bundle {
        content_digest,
        quiz_digest,
        views,
        assessment: quiz_tree.as_ref().map(assessment),
        projects: project::projects(&tree),
        workshop: Lang::ALL
            .into_iter()
            .map(|lang| (lang, workshop::views(&tree, lang)))
            .collect(),
        incidents: tree.incidents,
        skipped,
    })
}

fn lang_views(
    tree: &ContentTree,
    bosses: &[Boss],
    lang: Lang,
    atlas_base: Option<&str>,
) -> LangViews {
    let mut lessons = Vec::new();
    for track in &tree.tracks {
        for island in &track.islands {
            // The loader checked the island id, so this only skips an
            // island of a tree that did not come from `lesson::load_tree`.
            let Ok(island_ref) = IslandRef::new(island.track, island.meta.id.clone()) else {
                continue;
            };
            for master in &island.masters {
                lessons.push(LessonEntry {
                    master: master.meta.id.clone(),
                    track: island.track,
                    island: island_ref.clone(),
                    view: view::lesson(master, lang, atlas_base),
                });
            }
        }
    }
    LangViews {
        outline: view::outline(tree, bosses, lang),
        lessons,
    }
}

/// Whether `dir` has nothing in it but hidden entries (such as `.git`).
fn is_empty_dir(dir: &Path) -> Result<bool, ContentError> {
    let entries = fs::read_dir(dir)
        .map_err(|err| ContentError::new(dir, None, ErrorKind::Io(err.to_string())))?;
    Ok(entries
        .filter_map(Result::ok)
        .all(|entry| entry.file_name().to_string_lossy().starts_with('.')))
}

// ---------------------------------------------------------------------------
// The digest
// ---------------------------------------------------------------------------

/// SHA-256 of every file under `root`, in lowercase hex. Files are taken in
/// the order of their relative paths, and each one adds its path, its
/// length and its bytes, so the digest depends only on names and contents:
/// not on modification times or on the order the folder lists them in.
/// Hidden files and folders (such as `.git`) are left out.
pub fn digest(root: &Path) -> Result<String, ContentError> {
    let mut files = Vec::new();
    collect_files(root, root, &mut files)?;
    files.sort();
    let mut hasher = Sha256::new();
    for (relative, path) in &files {
        let bytes = fs::read(path)
            .map_err(|err| ContentError::new(path, None, ErrorKind::Io(err.to_string())))?;
        hasher.update(relative.as_bytes());
        // The separators keep "ab" + "c" apart from "a" + "bc".
        hasher.update([0]);
        hasher.update((bytes.len() as u64).to_le_bytes());
        hasher.update(&bytes);
    }
    let hash = hasher.finalize();
    Ok(hash.iter().map(|byte| format!("{byte:02x}")).collect())
}

/// The content digest the importer compares: SHA-256 of the content
/// tree's digest (`tree`), the view format version and the atlas base URL.
///
/// The views depend on all three, so a release that changes only the view
/// builder (and bumps `BUNDLE_FORMAT_VERSION`) or only
/// `LAMBDARIA_ATLAS_BASE_URL` gets a new digest and a fresh import instead
/// of a no-op that keeps views built by the old code. Folding them into the
/// existing `content_digest` column needs no migration, and the column
/// already means "what the stored views were built from".
pub fn content_digest(tree: &str, format_version: u32, atlas_base: Option<&str>) -> String {
    let mut hasher = Sha256::new();
    hasher.update(b"lambdaria-bundle");
    hasher.update([0]);
    hasher.update(format_version.to_le_bytes());
    // `None` and `Some("")` differ: a tag byte comes before the URL.
    match atlas_base {
        Some(base) => {
            hasher.update([1]);
            hasher.update((base.len() as u64).to_le_bytes());
            hasher.update(base.as_bytes());
        }
        None => hasher.update([0]),
    }
    hasher.update(tree.as_bytes());
    let hash = hasher.finalize();
    hash.iter().map(|byte| format!("{byte:02x}")).collect()
}

/// Adds `(relative path with '/', full path)` for every file under `dir`.
fn collect_files(
    root: &Path,
    dir: &Path,
    files: &mut Vec<(String, PathBuf)>,
) -> Result<(), ContentError> {
    let io = |err: std::io::Error| ContentError::new(dir, None, ErrorKind::Io(err.to_string()));
    for entry in fs::read_dir(dir).map_err(io)? {
        let path = entry.map_err(io)?.path();
        let name = path.file_name().unwrap_or_default().to_string_lossy();
        if name.starts_with('.') {
            continue;
        }
        if path.is_dir() {
            collect_files(root, &path, files)?;
        } else {
            let relative = path.strip_prefix(root).unwrap_or(&path);
            // The same string on every OS, whatever its path separator.
            let relative: Vec<_> = relative
                .components()
                .map(|part| part.as_os_str().to_string_lossy().into_owned())
                .collect();
            files.push((relative.join("/"), path));
        }
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// From the quiz tree to the assessment
// ---------------------------------------------------------------------------

/// The assessment of the quiz tree, masters and bosses sorted by id: the
/// order the server reads them back in.
fn assessment(tree: &QuizTree) -> Assessment {
    let mut masters: Vec<MasterAssessment> = tree.masters.iter().map(master_assessment).collect();
    masters.sort_by(|a, b| a.master.cmp(&b.master));
    let mut bosses: Vec<BossAssessment> = tree.bosses.iter().map(boss_assessment).collect();
    bosses.sort_by(|a, b| a.id.cmp(&b.id));
    Assessment { masters, bosses }
}

/// For each language, the text of that language, or the Portuguese one;
/// a language with neither is left out.
// Book ch. 13 (closures): `pick` says where an item's text is inside one
// language file; `convert` turns it into the assessment's shape. Each
// caller passes its own two closures.
fn per_lang<F, T, U>(
    texts: &BTreeMap<Lang, Text<F>>,
    pick: impl Fn(&F) -> Option<&T>,
    convert: impl Fn(&T) -> U,
) -> BTreeMap<Lang, U> {
    Lang::ALL
        .into_iter()
        .filter_map(|lang| {
            let found = texts
                .get(&lang)
                .and_then(|text| pick(&text.data))
                .or_else(|| texts.get(&Lang::Pt).and_then(|text| pick(&text.data)))?;
            Some((lang, convert(found)))
        })
        .collect()
}

pub(crate) fn master_assessment(master: &QuizMaster) -> MasterAssessment {
    let texts = &master.texts;
    MasterAssessment {
        master: master.master.clone(),
        questions: master
            .questions
            .iter()
            .map(|question| question_item(question, texts, |t| &t.questions))
            .collect(),
        traps: master
            .traps
            .iter()
            .map(|trap| {
                let slot = trap.slot.as_str();
                TrapItem {
                    slot: trap.slot.clone(),
                    line: trap.line,
                    nature: trap.nature,
                    texts: per_lang(texts, |t| t.traps.get(slot), trap_text),
                    variants: trap
                        .variants
                        .iter()
                        .map(|variant| TrapVariantItem {
                            track: variant.track,
                            line: variant.line,
                            lang: variant.lang.clone(),
                            name: variant.name.clone(),
                            texts: per_lang(
                                texts,
                                |t| t.traps.get(slot)?.variants.get(&variant.track),
                                trap_text,
                            ),
                        })
                        .collect(),
                }
            })
            .collect(),
        incidents: master
            .incidents
            .iter()
            .map(|incident| {
                let slot = incident.slot.as_str();
                IncidentItem {
                    slot: incident.slot.clone(),
                    answer: incident.answer,
                    texts: per_lang(texts, |t| t.incidents.get(slot), incident_text),
                    variants: incident
                        .variants
                        .iter()
                        .map(|variant| IncidentVariantItem {
                            track: variant.track,
                            answer: variant.answer,
                            name: variant.name.clone(),
                            texts: per_lang(
                                texts,
                                |t| t.incidents.get(slot)?.variants.get(&variant.track),
                                incident_text,
                            ),
                        })
                        .collect(),
                }
            })
            .collect(),
    }
}

fn boss_assessment(boss: &Boss) -> BossAssessment {
    let texts = &boss.texts;
    BossAssessment {
        id: boss.id.clone(),
        island: boss.island.clone(),
        requires: boss.requires.clone(),
        requires_bosses: boss.requires_bosses.clone(),
        attacks: boss
            .attacks
            .iter()
            .map(|attack| AttackItem {
                id: attack.id.clone(),
                format: attack.format,
                right: attack.right.clone(),
                texts: per_lang(
                    texts,
                    |t| t.attacks.get(&attack.id),
                    |text| AttackItemText {
                        name: text.name.clone(),
                        title: text.title.clone(),
                        text: text.text.clone(),
                        why: text.why.clone(),
                    },
                ),
            })
            .collect(),
        phase2: boss
            .phase2
            .iter()
            .map(|question| question_item(question, texts, |t| &t.phase2))
            .collect(),
        texts: per_lang(
            texts,
            |text| Some(text),
            |text| BossItemText {
                name: text.name.clone(),
                start: text.lines.start.clone(),
                phase2: text.lines.phase2.clone(),
                defeat: text.lines.defeat.clone(),
                victory: text.lines.victory.clone(),
                locked: text.lines.locked.clone(),
            },
        ),
    }
}

/// A question's item, with its variants. `table` gives the language
/// file's map of question texts: a master's `questions` or a boss's
/// `phase2`.
fn question_item<F>(
    question: &quiz::Question,
    texts: &BTreeMap<Lang, Text<F>>,
    table: impl Fn(&F) -> &BTreeMap<String, QuestionText>,
) -> QuestionItem {
    let id = question.id.as_str();
    QuestionItem {
        id: question.id.clone(),
        chapter: question.chapter,
        key: answer_key(question.kind),
        tag: question.tag.to_string(),
        lang: question.lang.clone(),
        nature: question.nature,
        texts: per_lang(texts, |file| table(file).get(id), question_text),
        variants: question
            .variants
            .iter()
            .map(|variant| QuestionVariantItem {
                track: variant.track,
                key: answer_key(variant.kind),
                tag: variant.tag.to_string(),
                lang: variant.lang.clone(),
                texts: per_lang(
                    texts,
                    |file| table(file).get(id)?.variants.get(&variant.track),
                    question_text,
                ),
            })
            .collect(),
    }
}

fn answer_key(kind: QuestionKind) -> AnswerKey {
    match kind {
        QuestionKind::Choice { answer } => AnswerKey::Choice { answer },
        QuestionKind::Bug { line } => AnswerKey::Bug { line },
        QuestionKind::Complete { answer } => AnswerKey::Complete { answer },
    }
}

fn question_text(text: &QuestionText) -> QuestionItemText {
    QuestionItemText {
        q: text.q.clone(),
        options: text.options.clone(),
        code: text.code.clone(),
        why: text.why.clone(),
    }
}

fn trap_text(text: &TrapText) -> TrapItemText {
    TrapItemText {
        code: text.code.clone(),
        hint: text.hint.clone(),
        why: text.why.clone(),
        panels: panels(&text.panels),
    }
}

fn incident_text(text: &IncidentText) -> IncidentItemText {
    IncidentItemText {
        log: text.log.clone(),
        notes: text.notes.clone(),
        q: text.q.clone(),
        options: text.options.clone(),
        hint: text.hint.clone(),
        why: text.why.clone(),
        panels: panels(&text.panels),
    }
}

fn panels(panels: &[QuizPanel]) -> Vec<PanelView> {
    panels
        .iter()
        .map(|panel| PanelView {
            title: panel.title.clone(),
            caption: panel.caption.clone(),
            // Only lesson panels belong to a track.
            track: None,
            content: view::panel_content(&panel.content),
        })
        .collect()
}
