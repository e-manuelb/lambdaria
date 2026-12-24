//! The checks of the lesson half that public CI runs (ADR 017): ids, order,
//! slots, the match between each lesson and its `meta.toml`, PT/EN parity,
//! note lines, lesson-only lengths and English completeness.
//!
//! Assessment keys are rejected while loading (`lesson::load_tree`), since
//! the typed structs could not even hold them.

use std::collections::BTreeSet;
use std::fmt;
use std::path::{Path, PathBuf};

use lambdaria_shared::content::{Lang, Track, is_kebab_case};
use lambdaria_shared::lesson::asked_in_version;
use serde::Deserialize;

use crate::error::{ContentError, ErrorKind};
use crate::incident;
use crate::lesson::{
    self, Chapter, ChapterMeta, CodeBlock, ContentTree, FileMeta, FileRole, IdeFile, Island,
    Lesson, Master, MetaRole, PanelContent, track_for_lang,
};
use crate::project;
use crate::reading::{self, PublisherAllowlist};
use crate::workshop;

/// Word limit of a chapter, as in the Atlas `medir-mestre.js`.
pub const CHAPTER_WORDS: usize = 550;
/// Word limit of the optional extra chapter.
pub const EXTRA_CHAPTER_WORDS: usize = 800;
/// Word limit of one note.
pub const NOTE_WORDS: usize = 30;

/// `content/i18n.toml`: the islands whose English must be complete.
#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct I18nStatus {
    /// Island keys, such as `"core/career"`.
    pub islands: Vec<String>,
}

impl I18nStatus {
    /// Reads `<root>/i18n.toml`.
    pub fn load(root: &Path) -> Result<I18nStatus, ContentError> {
        let path = root.join("i18n.toml");
        let text = std::fs::read_to_string(&path)
            .map_err(|err| ContentError::new(&path, None, ErrorKind::Io(err.to_string())))?;
        toml::from_str(&text).map_err(|err| crate::lesson::toml_error(&path, &text, 1, &err))
    }

    /// Whether `island` is listed, so its English must be complete.
    pub fn requires_en(&self, island: &Island) -> bool {
        self.islands.contains(&island.key())
    }
}

/// The result of a check. A warning has the same shape as an error but does
/// not fail the check.
#[derive(Debug, Default)]
pub struct Report {
    pub errors: Vec<ContentError>,
    pub warnings: Vec<ContentError>,
}

impl Report {
    pub fn is_ok(&self) -> bool {
        self.errors.is_empty()
    }

    pub(crate) fn error(&mut self, path: impl Into<PathBuf>, line: Option<usize>, kind: ErrorKind) {
        self.errors.push(ContentError::new(path, line, kind));
    }

    pub(crate) fn warning(
        &mut self,
        path: impl Into<PathBuf>,
        line: Option<usize>,
        kind: ErrorKind,
    ) {
        self.warnings.push(ContentError::new(path, line, kind));
    }
}

// Book ch. 10 (traits): `Display` is a trait from the standard library.
// Implementing its one method, `fmt`, for `Report` is what lets the CLI
// print a whole report with `{report}`, the same way as a number or a
// string. Each `ContentError` inside is printed through its own `Display`.
impl fmt::Display for Report {
    /// One `warning: ...` line per warning, then one `error: ...` line per
    /// error.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for warning in &self.warnings {
            writeln!(f, "warning: {warning}")?;
        }
        for error in &self.errors {
            writeln!(f, "error: {error}")?;
        }
        Ok(())
    }
}

/// Loads the tree and `i18n.toml` under `root` and checks the lessons. Load
/// errors come back as the report's errors.
pub fn run(root: &Path) -> Report {
    let mut report = Report::default();
    let i18n = match I18nStatus::load(root) {
        Ok(i18n) => i18n,
        Err(err) => {
            report.errors.push(err);
            I18nStatus::default()
        }
    };
    match lesson::load_tree(root) {
        Ok(tree) => {
            let checked = lessons(&tree, &i18n);
            report.errors.extend(checked.errors);
            report.warnings.extend(checked.warnings);
        }
        Err(errors) => report.errors.extend(errors),
    }
    report
}

/// Runs every lesson check on a loaded tree.
pub fn lessons(tree: &ContentTree, i18n: &I18nStatus) -> Report {
    let mut report = Report::default();
    unique_ids(tree, &mut report);
    i18n_islands_exist(tree, i18n, &mut report);
    for track in &tree.tracks {
        let mut orders: Vec<(u16, PathBuf)> = track
            .islands
            .iter()
            .map(|island| (island.meta.order, island.dir.join("island.toml")))
            .collect();
        order_has_no_gaps("island", &mut orders, &mut report);

        let track_needs_en = track.islands.iter().any(|island| i18n.requires_en(island));
        if !track.texts.contains_key(&Lang::En) {
            missing_en(track.dir.join("en.toml"), track_needs_en, &mut report);
        }
        for island in &track.islands {
            check_island(
                island,
                i18n.requires_en(island),
                &tree.publisher_allowlist,
                &mut report,
            );
        }
    }
    check_projects(tree, &mut report);
    incident::check(tree, &mut report);
    workshop::check(tree, &mut report);
    report
}

/// Each track's `project.toml`, when it has one: its template, its stages
/// and their islands and guides (`project::validate`).
fn check_projects(tree: &ContentTree, report: &mut Report) {
    let islands = project::known_islands(tree);
    for track in &tree.tracks {
        let Some(file) = &track.project else {
            continue;
        };
        if let Err(problems) = project::validate(track.track, file, &islands) {
            let path = track.dir.join(project::FILE_NAME);
            for problem in problems {
                report.error(&path, None, ErrorKind::Project(problem));
            }
        }
    }
}

/// Master, island and technique ids are unique across the whole tree.
fn unique_ids(tree: &ContentTree, report: &mut Report) {
    let islands = tree.tracks.iter().flat_map(|track| &track.islands);
    let masters = islands.clone().flat_map(|island| &island.masters);

    let island_ids = islands.map(|island| (island.meta.id.clone(), island.dir.join("island.toml")));
    duplicates("island", island_ids, report);

    let master_ids = masters
        .clone()
        .map(|master| (master.meta.id.to_string(), master.dir.join("meta.toml")));
    duplicates("master", master_ids, report);

    let technique_ids = masters.flat_map(|master| {
        master
            .meta
            .techniques
            .iter()
            .map(|id| (id.clone(), master.dir.join("meta.toml")))
    });
    duplicates("technique", technique_ids, report);
}

/// Reports every id that appears more than once.
pub(crate) fn duplicates(
    what: &'static str,
    ids: impl Iterator<Item = (String, PathBuf)>,
    report: &mut Report,
) {
    let mut seen = BTreeSet::new();
    for (id, path) in ids {
        // `insert` returns false when the set already held the id.
        if !seen.insert(id.clone()) {
            report.error(path, None, ErrorKind::Duplicate { what, id });
        }
    }
}

/// Orders (or indexes) sorted must be exactly 1, 2, 3, ...
fn order_has_no_gaps(what: &str, orders: &mut [(u16, PathBuf)], report: &mut Report) {
    orders.sort();
    for (expected, (order, path)) in (1..).zip(orders.iter()) {
        if *order != expected {
            report.error(
                path,
                None,
                ErrorKind::Order(format!(
                    "{what} order {order} found where {expected} was expected"
                )),
            );
            // One message per sequence is enough to show the gap.
            return;
        }
    }
}

fn i18n_islands_exist(tree: &ContentTree, i18n: &I18nStatus, report: &mut Report) {
    let known: BTreeSet<String> = tree
        .tracks
        .iter()
        .flat_map(|track| &track.islands)
        .map(Island::key)
        .collect();
    for key in i18n.islands.iter().filter(|key| !known.contains(*key)) {
        report.error(
            tree.root.join("i18n.toml"),
            None,
            ErrorKind::Structure(format!("i18n.toml lists `{key}`, which is not an island")),
        );
    }
}

pub(crate) fn missing_en(path: PathBuf, required: bool, report: &mut Report) {
    if required {
        report.error(path, None, ErrorKind::MissingEn);
    } else {
        report.warning(path, None, ErrorKind::MissingEn);
    }
}

fn check_island(
    island: &Island,
    needs_en: bool,
    allowlist: &PublisherAllowlist,
    report: &mut Report,
) {
    if !island.texts.contains_key(&Lang::En) {
        missing_en(island.dir.join("en.toml"), needs_en, report);
    }
    let mut orders: Vec<(u16, PathBuf)> = island
        .masters
        .iter()
        .map(|master| (master.meta.order, master.dir.join("meta.toml")))
        .collect();
    order_has_no_gaps("master", &mut orders, report);

    for master in &island.masters {
        check_folder_name(master, report);
        check_meta(master, report);
        check_bound_chapters(island.track, master, report);
        for lesson in master.lessons.values() {
            check_lesson_against_meta(master, lesson, report);
            check_notes_and_lengths(master, lesson, report);
            check_panel_tracks(island.track, lesson, report);
            reading::check_lesson(master, lesson, allowlist, report);
        }
        match (master.lessons.get(&Lang::Pt), master.lessons.get(&Lang::En)) {
            (Some(pt), Some(en)) => check_parity(pt, en, report),
            (_, None) => missing_en(master.dir.join("en.md"), needs_en, report),
            (None, Some(_)) => {} // reported while loading: `pt.md` is required
        }
    }
}

/// The folder is `<NN>-<id>`, with `NN` equal to `order`.
fn check_folder_name(master: &Master, report: &mut Report) {
    let folder = master.folder();
    let expected = format!("{:02}-{}", master.meta.order, master.meta.id);
    if folder != expected {
        report.error(
            &master.dir,
            None,
            ErrorKind::Naming(format!(
                "master folder `{folder}` should be `{expected}` (order and id from meta.toml)"
            )),
        );
    }
}

/// Rules inside one `meta.toml`: chapter indexes, the extra chapter, slots
/// and which keys each file role may use.
fn check_meta(master: &Master, report: &mut Report) {
    let path = master.dir.join("meta.toml");
    let chapters = &master.meta.chapters;

    let mut indexes: Vec<(u16, PathBuf)> = chapters
        .iter()
        .map(|chapter| (u16::from(chapter.index), path.clone()))
        .collect();
    order_has_no_gaps("chapter", &mut indexes, report);

    let last = chapters.len();
    for (position, chapter) in (1..).zip(chapters) {
        if chapter.extra && position != last {
            report.error(
                &path,
                None,
                ErrorKind::Structure(format!(
                    "chapter {} is `extra` but is not the last chapter",
                    chapter.index
                )),
            );
        }
        if chapter.files.is_empty() {
            report.error(
                &path,
                None,
                ErrorKind::Structure(format!("chapter {} has no files", chapter.index)),
            );
        }
        for prerequisite in &chapter.prerequisites {
            let (id, index) = match prerequisite.split_once('#') {
                Some((id, index)) => (id, Some(index)),
                None => (prerequisite.as_str(), None),
            };
            let index_ok = index.is_none_or(|index| index.parse::<u8>().is_ok_and(|i| i >= 1));
            if !is_kebab_case(id) || !index_ok {
                report.error(
                    &path,
                    None,
                    ErrorKind::Naming(format!(
                        "prerequisite `{prerequisite}` is not `<master-id>` or `<master-id>#<chapter>`"
                    )),
                );
            }
        }
    }

    // Book ch. 13 (iterators): `flat_map` turns "chapters, each with files"
    // into one stream of files, and `filter_map` keeps the slot ids only.
    // Nothing runs until the `for` loop pulls items through the chain. A
    // chapter variant's files are in the stream too, so their slot ids are
    // unique within the master (ADR 035).
    let slots = chapters
        .iter()
        .flat_map(all_files)
        .filter_map(|file| file.slot.clone())
        .map(|slot| (slot, path.clone()));
    duplicates("slot", slots, report);

    for file in chapters.iter().flat_map(all_files) {
        let quiz = matches!(file.role, MetaRole::Trap | MetaRole::Incident);
        let problem = match &file.slot {
            None if quiz => Some("a trap or incident file needs a `slot`".to_string()),
            Some(_) if !quiz => Some("only trap and incident files have a `slot`".to_string()),
            Some(slot) if !is_kebab_case(slot) => Some(format!("slot `{slot}` is not kebab-case")),
            _ => None,
        };
        let example_only =
            file.role != MetaRole::Example && (file.command.is_some() || !file.deps.is_empty());
        let transcript_not_example = file.transcript && file.role != MetaRole::Example;
        let problem = problem
            .or_else(|| {
                example_only.then(|| "only example files have `command` and `deps`".to_string())
            })
            .or_else(|| {
                transcript_not_example
                    .then(|| "only example files can be a `transcript`".to_string())
            })
            .or_else(|| file_variants_problem(file));
        if let Some(message) = problem {
            report.error(
                &path,
                None,
                ErrorKind::Structure(format!("file `{}`: {message}", file.name)),
            );
        }
    }
}

/// Every `[[chapters.files]]` entry of a chapter: its own files, then each
/// variant's.
fn all_files(chapter: &ChapterMeta) -> impl Iterator<Item = &FileMeta> {
    chapter
        .files
        .iter()
        .chain(chapter.variants.iter().flat_map(|variant| &variant.files))
}

/// What is wrong with a file's `[[chapters.files.variants]]`, if anything:
/// only idea and example files have them, each names a language track other
/// than the file's own, once, and only an example's has `command` or `deps`.
fn file_variants_problem(file: &FileMeta) -> Option<String> {
    let own = track_for_lang(&file.lang);
    let mut seen = BTreeSet::new();
    for variant in &file.variants {
        let problem = if matches!(file.role, MetaRole::Trap | MetaRole::Incident) {
            "a trap or incident file has no variants: its code lives in lambdaria-quiz"
        } else if variant.track == Track::Core {
            "a file variant names a language track, not `core`"
        } else if Some(variant.track) == own {
            "a file variant is for another track than the file's own language"
        } else if !seen.insert(variant.track) {
            "a track has at most one variant of a file"
        } else if file.role != MetaRole::Example
            && (variant.command.is_some() || !variant.deps.is_empty())
        {
            "only an example's variants have `command` and `deps`"
        } else {
            continue;
        };
        return Some(format!("{} variant: {problem}", variant.track));
    }
    None
}

/// `bound` marks a language-bound chapter of the core (spec 7.1), so it
/// names a language track, and only core masters use it: every chapter of
/// a track is already bound to that track's language.
fn check_bound_chapters(track: Track, master: &Master, report: &mut Report) {
    for chapter in &master.meta.chapters {
        // Book ch. 6 (enums and `match`): `bound` is an `Option<Track>`, and
        // `match` must cover every case. Ch. 19 (patterns): `Some(_) if ...`
        // is a match guard; arms are tried top to bottom, so `Some(Track::Core)`
        // wins before the catch-all `Some(_)` arms.
        let problem = match chapter.bound {
            None => None,
            Some(Track::Core) => Some("`bound` must name a language track, not `core`"),
            Some(_) if track != Track::Core => {
                Some("only core chapters are language-bound; a track's chapters already are")
            }
            Some(_) => None,
        };
        if let Some(message) = problem {
            report.error(
                master.dir.join("meta.toml"),
                None,
                ErrorKind::Structure(format!("chapter {}: {message}", chapter.index)),
            );
        }
        check_chapter_variants(chapter, master, report);
    }
}

/// A chapter's `[[chapters.variants]]` (ADR 035): only a language-bound
/// chapter has them (and so only in the core), each for a language track
/// other than the bound one, once, with files whose own entries have no
/// variants (a chapter variant is already one track's).
fn check_chapter_variants(chapter: &ChapterMeta, master: &Master, report: &mut Report) {
    let mut seen = BTreeSet::new();
    for variant in &chapter.variants {
        let problem = if chapter.bound.is_none() {
            "only a language-bound chapter (`bound`) has variants"
        } else if variant.track == Track::Core || Some(variant.track) == chapter.bound {
            "a chapter variant is for a language track other than the bound one"
        } else if !seen.insert(variant.track) {
            "a track has at most one variant of a chapter"
        } else if variant.files.is_empty() {
            "a chapter variant has no files"
        } else if variant.files.iter().any(|file| !file.variants.is_empty()) {
            "the files of a chapter variant have no variants of their own"
        } else {
            continue;
        };
        report.error(
            master.dir.join("meta.toml"),
            None,
            ErrorKind::Structure(format!(
                "chapter {}, {} variant: {problem}",
                chapter.index, variant.track
            )),
        );
    }
}

/// A lesson has the chapters, files, slots and techniques of its
/// `meta.toml`.
fn check_lesson_against_meta(master: &Master, lesson: &Lesson, report: &mut Report) {
    let path = &lesson.path;
    let meta = &master.meta;

    let listed: BTreeSet<&String> = meta.techniques.iter().collect();
    let described: BTreeSet<&String> = lesson.front.techniques.keys().collect();
    if listed != described {
        report.error(
            path,
            Some(2),
            ErrorKind::Structure(format!(
                "the front matter describes techniques {described:?}, meta.toml lists {listed:?}"
            )),
        );
    }

    if lesson.chapters.len() != meta.chapters.len() {
        report.error(
            path,
            None,
            ErrorKind::Structure(format!(
                "{} has {} chapters, meta.toml has {}",
                lesson.lang,
                lesson.chapters.len(),
                meta.chapters.len()
            )),
        );
    }
    check_track_titles(master, lesson, report);
    for (chapter, chapter_meta) in lesson.chapters.iter().zip(&meta.chapters) {
        let index = chapter_meta.index;
        chapter_against_meta(
            path,
            lesson.lang,
            index,
            chapter,
            &chapter_meta.files,
            report,
        );
        // The variants of the lesson and of `meta.toml`, in the same order.
        let tracks: Vec<Track> = chapter.variants.iter().map(|v| v.track).collect();
        let listed: Vec<Track> = chapter_meta.variants.iter().map(|v| v.track).collect();
        if tracks != listed {
            report.error(
                path,
                Some(chapter.line),
                ErrorKind::Structure(format!(
                    "chapter {index} has variants for {tracks:?}, meta.toml for {listed:?}"
                )),
            );
            continue;
        }
        for (variant, variant_meta) in chapter.variants.iter().zip(&chapter_meta.variants) {
            chapter_against_meta(
                path,
                lesson.lang,
                index,
                &variant.chapter,
                &variant_meta.files,
                report,
            );
        }
    }
}

/// One chapter (or chapter variant) of a lesson has the files of its
/// `meta.toml` entry, with matching roles, slots, languages and variants,
/// and each transcript with its note line and output in `lang`.
fn chapter_against_meta(
    path: &Path,
    lang: Lang,
    index: u8,
    chapter: &Chapter,
    files_meta: &[FileMeta],
    report: &mut Report,
) {
    if chapter.files.len() != files_meta.len() {
        report.error(
            path,
            Some(chapter.line),
            ErrorKind::Structure(format!(
                "chapter {index} has {} files, meta.toml has {}",
                chapter.files.len(),
                files_meta.len()
            )),
        );
        return;
    }
    for (file, file_meta) in chapter.files.iter().zip(files_meta) {
        let problem = match (&file.role, file_meta.role) {
            (FileRole::QuizSlot(slot), MetaRole::Trap | MetaRole::Incident) => {
                (file_meta.slot.as_ref() != Some(slot)).then(|| {
                    format!(
                        "slot `{slot}` does not match meta.toml's {:?}",
                        file_meta.slot
                    )
                })
            }
            (FileRole::QuizSlot(_), _) => Some(format!(
                "`{}` is not a trap or incident in meta.toml",
                file_meta.name
            )),
            (_, MetaRole::Trap | MetaRole::Incident) => Some(format!(
                "`{}` is a trap or incident: its section holds only `{{{{quiz:<slot>}}}}`",
                file_meta.name
            )),
            (role, _) => match file.body.first() {
                None => Some("the file section has no content block".to_string()),
                Some(block) if block.lang != file_meta.lang => Some(format!(
                    "the content block is `{}`, meta.toml says `{}`",
                    block.lang, file_meta.lang
                )),
                Some(_)
                    if *role == FileRole::Idea
                        && file.body.iter().any(|block| block.output.is_some()) =>
                {
                    Some("only example files have an `output` block".to_string())
                }
                Some(_) => variant_blocks_problem(file, file_meta).or_else(|| {
                    file_meta
                        .transcript
                        .then(|| transcript_problem(file, lang))
                        .flatten()
                }),
            },
        };
        if let Some(message) = problem {
            report.error(path, Some(file.line), ErrorKind::Structure(message));
        }
    }
}

/// The word a transcript's first line starts with, after the comment
/// marker, in each language.
pub fn transcript_note(lang: Lang) -> &'static str {
    match lang {
        Lang::Pt => "Transcrição",
        Lang::En => "Transcript",
    }
}

/// What is wrong with a `transcript = true` example in `lang`, if anything:
/// every block of it starts with a comment line `# Transcript: <why>` (PT
/// `# Transcrição: <motivo>`; `//` or `--` for languages whose comments
/// start so) and has the `output` it shows.
fn transcript_problem(file: &IdeFile, lang: Lang) -> Option<String> {
    let note = transcript_note(lang);
    let has_note = |block: &CodeBlock| {
        let first = block.code.lines().next().unwrap_or("").trim_start();
        ["#", "//", "--"].iter().any(|marker| {
            first
                .strip_prefix(marker)
                .is_some_and(|rest| rest.trim_start().starts_with(note))
        })
    };
    if !file.body.iter().all(has_note) {
        Some(format!(
            "`{}` is a transcript: its first line must be a comment starting with `# {note}`",
            file.name
        ))
    } else if !file.body.iter().all(|block| block.output.is_some()) {
        Some(format!(
            "`{}` is a transcript: it shows a recorded run, so it needs an `output` block",
            file.name
        ))
    } else {
        None
    }
}

/// The blocks of a file section against its `[[chapters.files.variants]]`
/// (ADR 035): the first block is the file's own code and names no file;
/// every later block has a language track: it is a variant listed in
/// `meta.toml`, once, and names its file with `name=<file>`; every listed
/// variant has its block.
fn variant_blocks_problem(file: &IdeFile, file_meta: &FileMeta) -> Option<String> {
    let mut seen = BTreeSet::new();
    for (position, block) in file.body.iter().enumerate() {
        // Book ch. 6 (`match` on a tuple of `Option`s): the block's track,
        // whether `meta.toml` lists a variant for it, and its `name=`.
        let listed = block.track.and_then(|track| file_meta.variant(track));
        let problem = match (block.track, listed, &block.name) {
            (_, _, Some(_)) if position == 0 => {
                "the file's own block takes its name from the `##` heading, not `name=`"
            }
            (Some(_), Some(_), None) => "a track variant's block names its file: `name=<file>`",
            (Some(track), Some(_), Some(_)) if !seen.insert(track) => {
                "a track has at most one block in a file section"
            }
            (Some(_), None, _) if position > 0 => {
                "another track's block needs its `[[chapters.files.variants]]` entry"
            }
            (_, None, Some(_)) => "only a track variant's block names its file (`name=<file>`)",
            // A player reads one block of a file, so a second block shown to
            // every track would never be seen, nor counted.
            (None, _, None) if position > 0 => "a later block needs a track",
            _ => continue,
        };
        return Some(format!("`{}`: {problem}", file.name));
    }
    let missing = file_meta.variants.iter().find(|variant| {
        !file
            .body
            .iter()
            .any(|block| block.track == Some(variant.track))
    })?;
    Some(format!(
        "`{}`: meta.toml lists a {} variant, the section has no {} block",
        file.name, missing.track, missing.track
    ))
}

/// `[track_titles]` in the front matter (ADR 035): only a core master whose
/// required chapters are all language-bound has them (chapter 1 may be
/// neutral, if the others are bound to one language), each for a language
/// track. Every title has some text, and its track has a variant in this
/// lesson (a chapter variant or a file's variant block).
fn check_track_titles(master: &Master, lesson: &Lesson, report: &mut Report) {
    let titles = &lesson.front.track_titles;
    if titles.is_empty() {
        return;
    }
    let required: Vec<&ChapterMeta> = master
        .meta
        .chapters
        .iter()
        .filter(|chapter| !chapter.extra)
        .collect();
    // Book ch. 19 (slice patterns): the neutral opening case
    // takes chapter 1 apart from the chapters after it.
    let language_master = match required.as_slice() {
        [first, second, rest @ ..] if first.index == 1 && first.bound.is_none() => {
            second.bound.is_some() && rest.iter().all(|chapter| chapter.bound == second.bound)
        }
        chapters => chapters.iter().all(|chapter| chapter.bound.is_some()),
    };
    let problem = if titles.contains_key(&Track::Core) {
        Some("`track_titles` names language tracks, not `core`")
    } else if !language_master {
        Some(
            "`track_titles` is only for a master whose required chapters are all language-bound \
             (chapter 1 may be neutral)",
        )
    } else {
        None
    };
    if let Some(message) = problem {
        report.error(
            &lesson.path,
            Some(2),
            ErrorKind::Structure(message.to_string()),
        );
        return;
    }
    for (&track, title) in titles {
        let problem = if title.trim().is_empty() {
            format!("the `track_titles` entry for {track} is empty")
        } else if !has_variant(lesson, track) {
            format!("`track_titles` names {track}, but the lesson has no {track} variant")
        } else {
            continue;
        };
        report.error(&lesson.path, Some(2), ErrorKind::Structure(problem));
    }
}

/// Whether the lesson has something written for `track` besides the
/// original: a whole chapter, or one file's block with its `name=`.
fn has_variant(lesson: &Lesson, track: Track) -> bool {
    // Book ch. 13 (iterators): `any` stops at the first item that matches.
    lesson.chapters.iter().any(|chapter| {
        chapter
            .variants
            .iter()
            .any(|variant| variant.track == track)
            || chapter
                .files
                .iter()
                .flat_map(|file| &file.body)
                .any(|block| block.track == Some(track) && block.name.is_some())
    })
}

/// Every note points at a line of its code, and lesson text stays within
/// the Atlas word limits (warnings: the full limit also counts questions,
/// which only the quiz CI sees).
fn check_notes_and_lengths(master: &Master, lesson: &Lesson, report: &mut Report) {
    for (chapter, chapter_meta) in lesson.chapters.iter().zip(&master.meta.chapters) {
        // A chapter variant has the same limits as its chapter (ADR 035).
        let variants = chapter.variants.iter().map(|variant| &variant.chapter);
        for chapter in std::iter::once(chapter).chain(variants) {
            chapter_notes_and_length(lesson, chapter, chapter_meta, report);
        }
    }
}

fn chapter_notes_and_length(
    lesson: &Lesson,
    chapter: &Chapter,
    chapter_meta: &ChapterMeta,
    report: &mut Report,
) {
    for block in chapter.files.iter().flat_map(|file| &file.body) {
        let lines = block.code.lines().count();
        for (&note, text) in &block.notes {
            let line = block.note_lines.get(&note).copied();
            if note == 0 || usize::from(note) > lines {
                report.error(
                    &lesson.path,
                    line,
                    ErrorKind::NoteOutsideCode { note, lines },
                );
            }
            let words = text.split_whitespace().count();
            if words > NOTE_WORDS {
                report.warning(
                    &lesson.path,
                    line,
                    ErrorKind::TooLong {
                        what: format!("note {note}"),
                        words,
                        limit: NOTE_WORDS,
                    },
                );
            }
        }
    }
    let limit = if chapter_meta.extra {
        EXTRA_CHAPTER_WORDS
    } else {
        CHAPTER_WORDS
    };
    // Each view is measured on its own: a player reads one version of a
    // file, never the original and another track's together.
    let original = chapter_words(chapter, None);
    let block_tracks = chapter
        .files
        .iter()
        .flat_map(|file| &file.body)
        .filter_map(|block| block.track);
    let panel_tracks = chapter
        .files
        .iter()
        .flat_map(|file| &file.panels)
        .filter_map(|panel| panel.track);
    let tracks: BTreeSet<Track> = block_tracks.chain(panel_tracks).collect();
    let mut views = vec![(None, original)];
    // Book ch. 13 (iterators): a track that reads as many words as the
    // original would only repeat its warning, so `filter` leaves it out.
    views.extend(
        tracks
            .into_iter()
            .map(|track| (Some(track), chapter_words(chapter, Some(track))))
            .filter(|&(_, words)| words != original),
    );
    for (track, words) in views {
        if words <= limit {
            continue;
        }
        let suffix = track.map_or_else(String::new, |track| format!(" ({track} track)"));
        report.warning(
            &lesson.path,
            Some(chapter.line),
            ErrorKind::TooLong {
                what: format!("chapter {}{suffix}", chapter_meta.index),
                words,
                limit,
            },
        );
    }
}

/// The prose words of a chapter as a player on `track` reads it: summary,
/// idea files, notes and panels. Example code and outputs are not prose and
/// do not count. A panel of one track counts only for that track.
fn chapter_words(chapter: &Chapter, track: Option<Track>) -> usize {
    let count = |text: &str| text.split_whitespace().count();
    let summary: usize = chapter.summary.iter().map(|line| count(line)).sum();
    let files: usize = chapter
        .files
        .iter()
        .map(|file| {
            let block = file.block_for(track);
            let idea: usize = match file.role {
                FileRole::Idea => block.map_or(0, |block| count(&block.code)),
                _ => 0,
            };
            let notes: usize = block
                .into_iter()
                .flat_map(|block| block.notes.values())
                .map(|note| count(note))
                .sum();
            let panels: usize = file
                .panels
                .iter()
                .filter(|panel| panel.track.is_none() || panel.track == track)
                .flat_map(|panel| panel_texts(&panel.content))
                .map(count)
                .sum();
            idea + notes + panels
        })
        .sum();
    summary + files
}

fn panel_texts(content: &PanelContent) -> Vec<&str> {
    use lesson::FlowStep;
    match content {
        PanelContent::Text { lines } => lines.iter().map(String::as_str).collect(),
        PanelContent::List { items } => items.iter().map(String::as_str).collect(),
        PanelContent::Flow { steps } => steps
            .iter()
            .flat_map(|step| match step {
                FlowStep::One(text) => vec![text.as_str()],
                FlowStep::Parallel(texts) => texts.iter().map(String::as_str).collect(),
            })
            .collect(),
        PanelContent::Table { header, rows } => header
            .iter()
            .chain(rows.iter().flatten())
            .map(String::as_str)
            .collect(),
        PanelContent::Bars { items, .. } => items
            .iter()
            .flat_map(|bar| std::iter::once(bar.label.as_str()).chain(bar.text.as_deref()))
            .collect(),
    }
}

/// A panel's `track` is for a core lesson, names a language, and names one
/// that can see the chapter it is in; anything else would never be shown,
/// or would hide the panel from a player the folder is written for.
fn check_panel_tracks(folder: Track, lesson: &Lesson, report: &mut Report) {
    for chapter in &lesson.chapters {
        let variants: Vec<Track> = chapter.variants.iter().map(|v| v.track).collect();
        // Book ch. 13 (iterators): the chapter as written (no variant track)
        // first, then each track's version of it.
        let versions = std::iter::once((None, chapter))
            .chain(chapter.variants.iter().map(|v| (Some(v.track), &v.chapter)));
        for (shown, version) in versions {
            for panel in version.files.iter().flat_map(|file| &file.panels) {
                // Book ch. 6 (`let else`): most panels have no track.
                let Some(tag) = panel.track else { continue };
                let problem = if folder != Track::Core {
                    "only a core lesson's panel has a `track`; this folder is already one track's"
                } else if tag == Track::Core {
                    "`track` must name a language track, not `core`"
                } else if !asked_in_version(Some(tag), &variants, shown) {
                    // The same rule that picks a version's questions.
                    "no player of this track reads this version of the chapter"
                } else {
                    continue;
                };
                report.error(
                    &lesson.path,
                    Some(panel.line),
                    ErrorKind::Structure(format!("panel `track = \"{tag}\"`: {problem}")),
                );
            }
        }
    }
}

/// PT and EN have the same chapters, chapter variants, files, slots,
/// blocks, code line counts, note lines and panel data.
fn check_parity(pt: &Lesson, en: &Lesson, report: &mut Report) {
    let mut differ = |line: Option<usize>, message: String| {
        report.error(&en.path, line, ErrorKind::Parity(message));
    };
    if pt.chapters.len() != en.chapters.len() {
        differ(
            None,
            format!(
                "PT has {} chapters, EN has {}",
                pt.chapters.len(),
                en.chapters.len()
            ),
        );
    }
    let pt_titles: Vec<&Track> = pt.front.track_titles.keys().collect();
    let en_titles: Vec<&Track> = en.front.track_titles.keys().collect();
    if pt_titles != en_titles {
        differ(
            Some(2),
            format!("track titles differ: PT {pt_titles:?}, EN {en_titles:?}"),
        );
    }
    // The further reading lists name the same books with the same links;
    // only the author list and the chapter text are translated.
    let books = |lesson: &Lesson| -> Vec<(String, Option<String>)> {
        lesson
            .front
            .further_reading
            .iter()
            .map(|r| (r.title.clone(), r.publisher_url.clone()))
            .collect()
    };
    if books(pt) != books(en) {
        differ(
            Some(2),
            format!(
                "further reading differs (titles and publisher_url must match): PT {:?}, EN {:?}",
                books(pt),
                books(en)
            ),
        );
    }
    for (index, (pt_chapter, en_chapter)) in (1..).zip(pt.chapters.iter().zip(&en.chapters)) {
        chapter_parity(
            &format!("chapter {index}"),
            pt_chapter,
            en_chapter,
            &mut differ,
        );
        let pt_tracks: Vec<Track> = pt_chapter.variants.iter().map(|v| v.track).collect();
        let en_tracks: Vec<Track> = en_chapter.variants.iter().map(|v| v.track).collect();
        if pt_tracks != en_tracks {
            differ(
                Some(en_chapter.line),
                format!("chapter {index}: variants for PT {pt_tracks:?}, EN {en_tracks:?}"),
            );
            continue;
        }
        for (pt_variant, en_variant) in pt_chapter.variants.iter().zip(&en_chapter.variants) {
            let label = format!("chapter {index}, {} variant", en_variant.track);
            chapter_parity(
                &label,
                &pt_variant.chapter,
                &en_variant.chapter,
                &mut differ,
            );
        }
    }
}

/// The parity of one chapter (or chapter variant), `label` in the messages.
// Book ch. 13 (closures): `differ` is the caller's closure, borrowed as
// `&mut impl FnMut`, so every message still lands in the one report.
fn chapter_parity(
    label: &str,
    pt_chapter: &Chapter,
    en_chapter: &Chapter,
    differ: &mut impl FnMut(Option<usize>, String),
) {
    if pt_chapter.files.len() != en_chapter.files.len() {
        differ(
            Some(en_chapter.line),
            format!(
                "{label}: PT has {} files, EN has {}",
                pt_chapter.files.len(),
                en_chapter.files.len()
            ),
        );
        return;
    }
    for (pt_file, en_file) in pt_chapter.files.iter().zip(&en_chapter.files) {
        let line = Some(en_file.line);
        if pt_file.role != en_file.role {
            differ(
                line,
                format!(
                    "`{}`: PT is {:?}, EN is {:?}",
                    en_file.name, pt_file.role, en_file.role
                ),
            );
            continue;
        }
        if pt_file.body.len() != en_file.body.len() {
            differ(
                line,
                format!("`{}`: different number of blocks", en_file.name),
            );
        }
        for (pt_block, en_block) in pt_file.body.iter().zip(&en_file.body) {
            if let Some(message) = block_parity(pt_block, en_block) {
                differ(
                    Some(en_block.line),
                    format!("`{}`: {message}", en_file.name),
                );
            }
        }
        let pt_tags: Vec<Option<Track>> = pt_file.panels.iter().map(|p| p.track).collect();
        let en_tags: Vec<Option<Track>> = en_file.panels.iter().map(|p| p.track).collect();
        // With another number of panels the message below already says so.
        if pt_tags.len() == en_tags.len() && pt_tags != en_tags {
            let ids = |tags: &[Option<Track>]| -> Vec<&str> {
                tags.iter()
                    .map(|tag| tag.map_or("none", Track::id))
                    .collect()
            };
            differ(
                line,
                format!(
                    "`{}`: panel tracks differ: PT {:?}, EN {:?}",
                    en_file.name,
                    ids(&pt_tags),
                    ids(&en_tags)
                ),
            );
        }
        let pt_panels: Vec<String> = pt_file.panels.iter().map(|p| neutral(&p.content)).collect();
        let en_panels: Vec<String> = en_file.panels.iter().map(|p| neutral(&p.content)).collect();
        if pt_panels != en_panels {
            differ(
                line,
                format!(
                    "`{}`: panels differ in number, kind or non-text fields",
                    en_file.name
                ),
            );
        }
    }
}

fn block_parity(pt: &CodeBlock, en: &CodeBlock) -> Option<String> {
    let (pt_lines, en_lines) = (pt.code.lines().count(), en.code.lines().count());
    // Collect the note line numbers only; the note text is translated.
    let pt_keys: Vec<&u16> = pt.notes.keys().collect();
    let en_keys: Vec<&u16> = en.notes.keys().collect();
    if pt.lang != en.lang {
        Some(format!(
            "PT block is `{}`, EN block is `{}`",
            pt.lang, en.lang
        ))
    } else if pt_lines != en_lines {
        Some(format!("PT code has {pt_lines} lines, EN has {en_lines}"))
    } else if pt.output.is_some() != en.output.is_some() {
        Some("only one language has an `output` block".to_string())
    } else if pt_keys != en_keys {
        Some(format!("note lines differ: PT {pt_keys:?}, EN {en_keys:?}"))
    } else if extension(&pt.name) != extension(&en.name) {
        // A variant's file name is translated, but both languages name it,
        // and with the same extension (`regras.rs`, `borrow_rules.rs`).
        Some(format!(
            "variant file names differ in kind: PT {:?}, EN {:?}",
            pt.name, en.name
        ))
    } else {
        None
    }
}

/// The extension of a variant's file name, `Some("")` for a name without
/// one, and `None` for a block that names no file.
fn extension(name: &Option<String>) -> Option<&str> {
    // Book ch. 6 (`Option` combinators): `as_deref` turns `&Option<String>`
    // into `Option<&str>`, and `map` works only on the `Some` case.
    name.as_deref()
        .map(|name| name.rsplit_once('.').map_or("", |(_, ext)| ext))
}

/// The fields of a panel that must be equal in every language.
fn neutral(content: &PanelContent) -> String {
    match content {
        PanelContent::Text { .. } => "text".to_string(),
        PanelContent::List { .. } => "list".to_string(),
        PanelContent::Flow { .. } => "flow".to_string(),
        PanelContent::Table { .. } => "table".to_string(),
        PanelContent::Bars { stacked, items, .. } => {
            let bars: Vec<(f64, Option<&str>)> = items
                .iter()
                .map(|bar| (bar.value, bar.color.as_deref()))
                .collect();
            format!("bars stacked={stacked} {bars:?}")
        }
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::*;

    fn block(code: &str, output: Option<&str>) -> CodeBlock {
        CodeBlock {
            lang: "bash".to_string(),
            track: None,
            name: None,
            code: code.to_string(),
            line: 3,
            output: output.map(str::to_string),
            notes: BTreeMap::new(),
            note_lines: BTreeMap::new(),
        }
    }

    fn file(body: Vec<CodeBlock>) -> IdeFile {
        IdeFile {
            name: "status.sh".to_string(),
            line: 1,
            role: FileRole::Example,
            body,
            panels: vec![],
        }
    }

    #[test]
    fn transcript_needs_note_line_and_output() {
        let en = file(vec![block(
            "# Transcript: needs systemd\nsystemctl status web\n",
            Some("active (running)"),
        )]);
        assert_eq!(transcript_problem(&en, Lang::En), None);
        // The PT file says it in Portuguese; the English word is not enough.
        assert!(transcript_problem(&en, Lang::Pt).is_some());
        let pt = file(vec![block(
            "# Transcrição: precisa do systemd\nsystemctl status web\n",
            Some("active (running)"),
        )]);
        assert_eq!(transcript_problem(&pt, Lang::Pt), None);
        // Another comment style is fine for a language whose comments use it.
        let java = file(vec![block(
            "// Transcript: needs a running server\nnew Client().get();\n",
            Some("200"),
        )]);
        assert_eq!(transcript_problem(&java, Lang::En), None);
        // No note on the first line.
        let late = file(vec![block(
            "systemctl status web\n# Transcript: needs systemd\n",
            Some("active (running)"),
        )]);
        let problem = transcript_problem(&late, Lang::En).unwrap();
        assert!(problem.contains("first line"), "{problem}");
        // No output.
        let silent = file(vec![block(
            "# Transcript: needs systemd\nsystemctl status web\n",
            None,
        )]);
        let problem = transcript_problem(&silent, Lang::En).unwrap();
        assert!(problem.contains("output"), "{problem}");
    }
}
