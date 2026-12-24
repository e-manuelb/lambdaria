//! The lesson half of the content (`content/`): its types and the parser
//! that loads a whole tree. The format is described in
//! `docs/content-format.md` and ADR 014.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io;
use std::ops::Range;
use std::path::{Path, PathBuf};

use lambdaria_shared::content::{InvalidId, Lang, MasterId, Track, is_kebab_case};
use pulldown_cmark::{CodeBlockKind, Event, HeadingLevel, Parser, Tag};
use serde::de::{DeserializeOwned, Error as _};
use serde::{Deserialize, Deserializer};

use crate::error::{ContentError, ErrorKind};
use crate::incident::{self, Incident};
use crate::project::{self, ProjectFile};
use crate::reading::PublisherAllowlist;
use crate::workshop::{self, Exercise};

/// Keys that only the assessment half uses. None of them may appear in
/// `content/` (ADR 004 and ADR 014).
pub const ASSESSMENT_KEYS: [&str; 9] = [
    "answer", "correct", "line", "bug_line", "right", "q", "options", "why", "hint",
];

/// Everything under `content/`.
#[derive(Debug)]
pub struct ContentTree {
    pub root: PathBuf,
    pub tracks: Vec<TrackContent>,
    /// `publisher-allowlist.txt`: the domains a further reading
    /// `publisher_url` may point at. Empty when the file is missing.
    pub publisher_allowlist: PublisherAllowlist,
    /// `project/incidents/`: the on-call incidents, by id. Empty when the
    /// folder is missing (M4.5 build mode).
    pub incidents: Vec<Incident>,
}

/// A track folder, such as `content/core/`.
#[derive(Debug)]
pub struct TrackContent {
    pub dir: PathBuf,
    pub track: Track,
    /// Name and intro per language; English may be missing.
    pub texts: BTreeMap<Lang, NameText>,
    pub islands: Vec<Island>,
    /// `project.toml` as written, if the track has one (M4.5 build mode).
    /// Checked by `check::lessons`, not here.
    pub project: Option<ProjectFile>,
    /// `workshop/`: the practice exercises, in folder order. Empty when
    /// the folder is missing (M4.5 build mode).
    pub exercises: Vec<Exercise>,
}

/// The `name` and `intro` of a track or island in one language.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NameText {
    pub name: String,
    pub intro: String,
}

/// An island folder, such as `content/core/networking/`.
#[derive(Debug)]
pub struct Island {
    pub dir: PathBuf,
    pub track: Track,
    pub meta: IslandMeta,
    pub texts: BTreeMap<Lang, NameText>,
    /// In folder order.
    pub masters: Vec<Master>,
}

impl Island {
    /// The island's key in `i18n.toml`, such as `"core/networking"`.
    pub fn key(&self) -> String {
        format!("{}/{}", self.track, self.meta.id)
    }
}

/// `island.toml`: neutral island data.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct IslandMeta {
    #[serde(deserialize_with = "kebab_id")]
    pub id: String,
    pub order: u16,
    #[serde(default)]
    pub atlas_regions: Vec<String>,
    /// Boss ids only; the bosses live in lambdaria-quiz.
    #[serde(default, deserialize_with = "kebab_ids")]
    pub bosses: Vec<String>,
}

/// A master folder, such as `01-round-trip-time/`.
#[derive(Debug)]
pub struct Master {
    pub dir: PathBuf,
    pub meta: MasterMeta,
    /// The lesson in each language found; English may be missing.
    pub lessons: BTreeMap<Lang, Lesson>,
}

impl Master {
    /// The folder name, such as `"01-round-trip-time"`.
    pub fn folder(&self) -> &str {
        self.dir
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or("")
    }
}

/// A master's `meta.toml`: the data that is the same in every language.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MasterMeta {
    pub id: MasterId,
    pub atlas_id: Option<String>,
    pub order: u16,
    pub atlas_page: Option<String>,
    #[serde(deserialize_with = "kebab_ids")]
    pub techniques: Vec<String>,
    pub topic: Option<String>,
    pub npc_look: Option<NpcLook>,
    pub chapters: Vec<ChapterMeta>,
}

/// The master NPC's look, from the Atlas map: colors (CSS strings) and a
/// few shape hints.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NpcLook {
    pub skin: Option<String>,
    pub hair: Option<String>,
    pub shirt: Option<String>,
    pub pants: Option<String>,
    pub hat: Option<String>,
    pub beard: Option<bool>,
    /// The beard's color; absent means the default.
    pub beard_color: Option<String>,
    pub glasses: Option<bool>,
    /// The frame's color; absent means the default.
    pub glasses_color: Option<String>,
    /// `bald` or `long`; absent means short hair.
    pub hair_style: Option<String>,
    /// A hair bun.
    pub bun: Option<bool>,
    /// A dress instead of shirt and pants.
    pub dress: Option<bool>,
}

/// One `[[chapters]]` entry of `meta.toml`.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ChapterMeta {
    pub index: u8,
    #[serde(default)]
    pub extra: bool,
    #[serde(default)]
    pub prerequisites: Vec<String>,
    /// For a language-bound core chapter (spec 7.1), the track whose
    /// language it is about, such as `java`. `None` means neutral: the text
    /// is written once and only the code blocks vary per track.
    pub bound: Option<Track>,
    pub files: Vec<FileMeta>,
    /// A language-bound chapter's versions for other tracks
    /// (`[[chapters.variants]]`, ADR 035).
    // Book ch. 10 (serde defaults): `default` makes a missing key an empty
    // list, so every `meta.toml` written before variants existed still
    // loads unchanged.
    #[serde(default)]
    pub variants: Vec<ChapterVariantMeta>,
}

/// One `[[chapters.variants]]` entry: another track's version of a
/// language-bound chapter. It has no `index`: it keeps its chapter's, so
/// progress and reviews need no change (ADR 035).
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ChapterVariantMeta {
    pub track: Track,
    /// Its own IDE files (`[[chapters.variants.files]]`), with slot ids of
    /// its own.
    pub files: Vec<FileMeta>,
}

/// One `[[chapters.files]]` entry of `meta.toml`: an IDE file.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FileMeta {
    pub name: String,
    pub role: MetaRole,
    pub lang: String,
    pub command: Option<String>,
    #[serde(default)]
    pub deps: Vec<String>,
    pub slot: Option<String>,
    /// `transcript = true`: an example shown with its output but never run
    /// (`systemctl`, `ssh`, `docker`: what cannot run safely or the same way
    /// in CI). Its first line says so (`# Transcript: <why>`).
    #[serde(default)]
    pub transcript: bool,
    /// Other tracks' versions of an idea or example file
    /// (`[[chapters.files.variants]]`, ADR 035).
    #[serde(default)]
    pub variants: Vec<FileVariantMeta>,
}

/// One `[[chapters.files.variants]]` entry: the neutral data of another
/// track's version of a file. Its code is a block of that track's language
/// in the same `##` section of `pt.md` and `en.md`.
// Book ch. 5 (structs): the same three fields as the file's own `name`,
// `command` and `deps`, grouped per track, so each variant runs and shows
// with its own.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FileVariantMeta {
    pub track: Track,
    /// The file name, as `files.name` for the file's own code.
    pub name: String,
    pub command: Option<String>,
    #[serde(default)]
    pub deps: Vec<String>,
}

impl ChapterMeta {
    /// The IDE files of the version a player on `track` sees: its chapter
    /// variant's, else the chapter's own.
    pub fn files_for(&self, track: Track) -> &[FileMeta] {
        self.variants
            .iter()
            .find(|variant| variant.track == track)
            .map_or(&self.files[..], |variant| &variant.files[..])
    }

    /// The tracks this chapter has variants for.
    pub fn variant_tracks(&self) -> Vec<Track> {
        self.variants.iter().map(|variant| variant.track).collect()
    }
}

impl FileMeta {
    /// The variant of this file for `track`, if `meta.toml` lists one.
    pub fn variant(&self, track: Track) -> Option<&FileVariantMeta> {
        self.variants.iter().find(|variant| variant.track == track)
    }
}

/// `files.role` in `meta.toml`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum MetaRole {
    Idea,
    Example,
    Trap,
    Incident,
}

/// One language file of a master, `pt.md` or `en.md`.
#[derive(Debug)]
pub struct Lesson {
    pub path: PathBuf,
    pub lang: Lang,
    pub front: FrontMatter,
    pub chapters: Vec<Chapter>,
}

/// `track.toml`: neutral track data.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct TrackMeta {
    id: Track,
}

/// The TOML front matter of a lesson, between the `+++` lines.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FrontMatter {
    pub title: String,
    pub npc: String,
    pub hello: Vec<String>,
    pub after: String,
    #[serde(default)]
    pub techniques: BTreeMap<String, TechniqueText>,
    /// `[track_titles]`: the master's title for a track, such as
    /// `rust = "..."`, for a core master whose required chapters are all
    /// language-bound, or whose chapter 1 is neutral and the other required
    /// ones are bound to one language (ADR 035). The views do not carry it
    /// yet.
    #[serde(default)]
    pub track_titles: BTreeMap<Track, String>,
    /// `[[further_reading]]`: books to read after the lesson, shown at its
    /// end. Optional; written in each language, since the chapter text (and
    /// the "and" between authors) is translated.
    #[serde(default)]
    pub further_reading: Vec<FurtherReading>,
}

/// One `[[further_reading]]` entry of a lesson's front matter.
// Book ch. 5 (structs): one struct groups the four keys of an entry.
// `title` and `author` default to an empty string when missing, so
// `content check` can name the entry and the key instead of failing on a
// TOML shape error.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FurtherReading {
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub author: String,
    /// Free short text in the lesson's language, such as "chapter 11",
    /// "Parts 3-4" or "the chapters on bounded contexts". Left out when
    /// the whole book is the reading.
    // Book ch. 6 (`Option`): `None` when the key is not written.
    pub chapter: Option<String>,
    /// The book's page on its publisher's official site.
    // Book ch. 6 (`Option`): most entries have no link, and `Option` says
    // so in the type instead of an empty string.
    pub publisher_url: Option<String>,
}

/// A technique's `name` and `desc` in one language.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TechniqueText {
    pub name: String,
    pub desc: String,
}

/// One chapter of a lesson: a `#` heading and what follows it.
#[derive(Debug)]
pub struct Chapter {
    pub title: String,
    /// The line of the `#` heading.
    pub line: usize,
    /// The bullet list under the heading.
    pub summary: Vec<String>,
    pub files: Vec<IdeFile>,
    /// Other tracks' versions of this chapter, in file order: the `#`
    /// headings with a `{track=<id>}` suffix that follow it (ADR 035).
    pub variants: Vec<ChapterVariant>,
}

/// Another track's version of a language-bound chapter.
#[derive(Debug)]
pub struct ChapterVariant {
    pub track: Track,
    /// Its title, summary and files; its own `variants` stays empty.
    pub chapter: Chapter,
}

/// One IDE file of a chapter: a `##` heading and its blocks.
#[derive(Debug)]
pub struct IdeFile {
    /// The file name in this language (the heading text).
    pub name: String,
    /// The line of the `##` heading.
    pub line: usize,
    pub role: FileRole,
    /// The content blocks: one per track variant. Empty for a quiz slot.
    pub body: Vec<CodeBlock>,
    pub panels: Vec<Panel>,
}

/// What an IDE file is, as the lesson sees it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FileRole {
    Idea,
    Example,
    /// A trap or incident: only its slot id is public.
    QuizSlot(String),
}

/// A fenced content block with its `output` and `notes`.
#[derive(Debug)]
pub struct CodeBlock {
    /// The info string, such as `"java"` or `"md"`.
    pub lang: String,
    /// The track this block is a variant for; `None` means every track.
    pub track: Option<Track>,
    /// A track variant's file name in this language, from `name=<file>` in
    /// the info string (ADR 035). `None` for the file's own code, whose name
    /// is the `##` heading.
    pub name: Option<String>,
    pub code: String,
    /// The line of the opening fence.
    pub line: usize,
    pub output: Option<String>,
    // Book ch. 8 (collections): a `BTreeMap` keeps its keys sorted, so notes
    // come out in line order and two maps compare key by key, which the
    // PT/EN parity check relies on.
    pub notes: BTreeMap<u16, String>,
    /// The line of each note key, for error messages.
    pub note_lines: BTreeMap<u16, usize>,
}

impl Chapter {
    /// The version of this chapter a player on `track` sees: its chapter
    /// variant, else the chapter itself (the same rule as the client's).
    pub fn for_track(&self, track: Track) -> &Chapter {
        self.variants
            .iter()
            .find(|variant| variant.track == track)
            .map_or(self, |variant| &variant.chapter)
    }
}

impl IdeFile {
    /// The block of this file that a player on `track` reads (`None` for
    /// the original view): the track's own, else one every track sees, else
    /// the first (the original, shown with a notice). A player reads one
    /// block, never the original and another together. The same rule as the
    /// client's `pick_variant`.
    // Book ch. 6 (`Option`): `and_then` searches only when there is a track,
    // and each `or_else` runs only when the search before it found nothing.
    pub fn block_for(&self, track: Option<Track>) -> Option<&CodeBlock> {
        track
            .and_then(|track| self.body.iter().find(|block| block.track == Some(track)))
            .or_else(|| self.body.iter().find(|block| block.track.is_none()))
            .or_else(|| self.body.first())
    }
}

/// A side panel next to an IDE file.
#[derive(Debug)]
pub struct Panel {
    pub title: Option<String>,
    pub caption: Option<String>,
    /// The one track whose players see the panel (`track = "java"`).
    pub track: Option<Track>,
    pub content: PanelContent,
    /// The line of the opening fence.
    pub line: usize,
}

/// The kind of a panel, with its fields.
#[derive(Debug, Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum PanelContent {
    Text {
        lines: Vec<String>,
    },
    List {
        items: Vec<String>,
    },
    Flow {
        steps: Vec<FlowStep>,
    },
    Table {
        header: Vec<String>,
        rows: Vec<Vec<String>>,
    },
    Bars {
        unit: Option<String>,
        #[serde(default)]
        stacked: bool,
        items: Vec<Bar>,
    },
}

/// One step of a `flow` panel: a single step or steps that run in parallel.
#[derive(Debug, Deserialize)]
#[serde(untagged)]
pub enum FlowStep {
    One(String),
    Parallel(Vec<String>),
}

/// One bar of a `bars` panel.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Bar {
    pub label: String,
    pub value: f64,
    pub color: Option<String>,
    pub text: Option<String>,
}

/// Serde helper: a `String` field that must be a kebab-case id.
pub(crate) fn kebab_id<'de, D: Deserializer<'de>>(deserializer: D) -> Result<String, D::Error> {
    let id = String::deserialize(deserializer)?;
    if is_kebab_case(&id) {
        Ok(id)
    } else {
        Err(D::Error::custom(InvalidId(id)))
    }
}

/// Serde helper: a list of kebab-case ids.
pub(crate) fn kebab_ids<'de, D: Deserializer<'de>>(
    deserializer: D,
) -> Result<Vec<String>, D::Error> {
    let ids = Vec::<String>::deserialize(deserializer)?;
    match ids.iter().find(|id| !is_kebab_case(id)) {
        Some(bad) => Err(D::Error::custom(InvalidId(bad.clone()))),
        None => Ok(ids),
    }
}

/// The track that a code block's info string makes it a variant for, or
/// `None` for a language every track sees (`md`, `sql`, `yaml`, ...).
pub fn track_for_lang(lang: &str) -> Option<Track> {
    let track = match lang {
        "java" => Track::Java,
        "kotlin" | "kt" => Track::Kotlin,
        "python" | "py" => Track::Python,
        "javascript" | "js" | "typescript" | "ts" => Track::JsTs,
        "go" => Track::Go,
        "rust" | "rs" => Track::Rust,
        "c" | "cpp" | "c++" => Track::CCpp,
        "csharp" | "cs" => Track::CSharp,
        "php" => Track::Php,
        "ruby" | "rb" => Track::Ruby,
        _ => return None,
    };
    Some(track)
}

// ---------------------------------------------------------------------------
// Loading the tree
// ---------------------------------------------------------------------------

/// Loads every track, island and master under `root`.
///
/// It reads the whole tree even after a problem, so the caller gets every
/// error with its file and line, not only the first one.
// Book ch. 9 (error handling): instead of returning at the first `Err` with
// `?`, each loader pushes its problems into one `Vec<ContentError>` and goes
// on. The `Result` at the end is `Ok` only if that list stayed empty.
pub fn load_tree(root: &Path) -> Result<ContentTree, Vec<ContentError>> {
    let mut errors = Vec::new();
    let mut tracks = Vec::new();
    let mut incidents = Vec::new();
    // A file with the name of one of these folders would leave all that the
    // folder holds out, in silence.
    let is_folder_name =
        |name: &str| name == incident::PROJECT_DIR || Track::from_id(name).is_some();
    for dir in subdirs_of_root(root, is_folder_name, &mut errors) {
        let name = folder_name(&dir);
        // The one folder here that is not a track: it serves all of them.
        if name == incident::PROJECT_DIR {
            incidents = incident::load(&dir, &mut errors);
            continue;
        }
        match Track::from_id(&name) {
            Some(track) => {
                if let Some(content) = load_track(&dir, track, &mut errors) {
                    tracks.push(content);
                }
            }
            None => errors.push(ContentError::new(
                &dir,
                None,
                ErrorKind::Naming(format!("`{name}` is not a track id")),
            )),
        }
    }
    let publisher_allowlist = PublisherAllowlist::load(root).unwrap_or_else(|err| {
        errors.push(err);
        PublisherAllowlist::default()
    });
    if errors.is_empty() {
        Ok(ContentTree {
            root: root.to_path_buf(),
            tracks,
            publisher_allowlist,
            incidents,
        })
    } else {
        // The incidents that did load are checked here, so a problem in any
        // other folder does not hide theirs.
        errors.extend(incident::problems(&incidents));
        one_io_error_per_path(&mut errors);
        Err(errors)
    }
}

/// Keeps only the first `Io` error of each path: the folder walk and the
/// reader of a file can both report the same broken entry.
// Book ch. 8 (collections): `insert` on a set answers `false` for a value it
// already holds, so `retain` drops the repeats and keeps the order.
pub(crate) fn one_io_error_per_path(errors: &mut Vec<ContentError>) {
    let mut unreadable = BTreeSet::new();
    errors.retain(|error| match error.kind {
        ErrorKind::Io(_) => unreadable.insert(error.path.clone()),
        _ => true,
    });
}

pub(crate) fn folder_name(path: &Path) -> String {
    path.file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default()
}

/// The subfolders of `dir`, sorted by name, without hidden ones.
///
/// A folder that cannot be listed or searched is one error, and so is each
/// entry that cannot be looked up, such as a broken symlink: nothing is
/// left out without a word.
pub(crate) fn subdirs(dir: &Path, errors: &mut Vec<ContentError>) -> Vec<PathBuf> {
    let (dirs, _files) = entries(dir, errors);
    dirs
}

/// [`subdirs`] for a folder that holds folders only: each file in it is an
/// error too. Hidden entries (`.DS_Store`) are still left alone.
pub(crate) fn only_subdirs(dir: &Path, errors: &mut Vec<ContentError>) -> Vec<PathBuf> {
    let (dirs, files) = entries(dir, errors);
    errors.extend(files.iter().map(|file| not_a_folder(file)));
    dirs
}

/// [`subdirs`] for a folder whose own files all have an extension
/// (`track.toml`, `README.md`). The name of a folder in it has none, so a
/// file without one stands where a folder should be, and is an error.
pub(crate) fn subdirs_beside_files(dir: &Path, errors: &mut Vec<ContentError>) -> Vec<PathBuf> {
    let (dirs, files) = entries(dir, errors);
    let misplaced = files.iter().filter(|file| file.extension().is_none());
    errors.extend(misplaced.map(|file| not_a_folder(file)));
    dirs
}

/// [`subdirs`] for the root of a tree, which holds files of any name
/// (`LICENSE`): only a file that `is_folder_name` knows is an error.
// Book ch. 13 (closures): the caller passes in the rule, so the lesson and
// the quiz trees share the walk and keep their own folder names.
pub(crate) fn subdirs_of_root(
    dir: &Path,
    is_folder_name: impl Fn(&str) -> bool,
    errors: &mut Vec<ContentError>,
) -> Vec<PathBuf> {
    let (dirs, files) = entries(dir, errors);
    let misplaced = files
        .iter()
        .filter(|file| is_folder_name(&folder_name(file)));
    errors.extend(misplaced.map(|file| not_a_folder(file)));
    dirs
}

fn not_a_folder(path: &Path) -> ContentError {
    let name = folder_name(path);
    ContentError::new(
        path,
        None,
        ErrorKind::Naming(format!("`{name}` is a file where a folder is expected")),
    )
}

/// The subfolders and the other entries of `dir`, without hidden ones.
// Book ch. 3 (tuples): one walk of the folder returns both lists.
fn entries(dir: &Path, errors: &mut Vec<ContentError>) -> (Vec<PathBuf>, Vec<PathBuf>) {
    let io_error = |path: &Path, err: std::io::Error| {
        ContentError::new(path, None, ErrorKind::Io(err.to_string()))
    };
    // Book ch. 9 (recoverable errors): listing a folder needs read
    // permission, and looking a name up in it (here `.`) needs search
    // permission.
    let entries = fs::read_dir(dir).and_then(|entries| {
        dir.join(".").try_exists()?;
        Ok(entries)
    });
    let entries = match entries {
        Ok(entries) => entries,
        Err(err) => {
            errors.push(io_error(dir, err));
            return (Vec::new(), Vec::new());
        }
    };
    let mut paths = Vec::new();
    for entry in entries {
        match entry {
            Ok(entry) => paths.push(entry.path()),
            Err(err) => errors.push(io_error(dir, err)),
        }
    }
    paths.sort();
    let mut dirs = Vec::new();
    let mut files = Vec::new();
    for path in paths {
        if folder_name(&path).starts_with('.') {
            continue;
        }
        // `Path::is_dir` answers `false` when the lookup fails; `metadata`,
        // which also follows symlinks, returns the error instead.
        match fs::metadata(&path) {
            Ok(metadata) if metadata.is_dir() => dirs.push(path),
            Ok(_) => files.push(path),
            Err(err) => errors.push(io_error(&path, err)),
        }
    }
    (dirs, files)
}

/// Whether something stands at `path`, so that it must be read. Only a
/// "not found" answer means the file is absent.
// Book ch. 9 (`ErrorKind`): `Path::exists` follows symlinks and answers
// `false` for a broken link or a failed lookup, which would hide both.
// `symlink_metadata` looks at the entry itself; reading it then reports
// what is wrong with it.
pub(crate) fn is_present(path: &Path) -> bool {
    !matches!(fs::symlink_metadata(path), Err(err) if err.kind() == io::ErrorKind::NotFound)
}

pub(crate) fn read_file(path: &Path, errors: &mut Vec<ContentError>) -> Option<String> {
    match fs::read_to_string(path) {
        Ok(text) => Some(text),
        Err(err) => {
            errors.push(ContentError::new(
                path,
                None,
                ErrorKind::Io(err.to_string()),
            ));
            None
        }
    }
}

/// Reads and parses the required TOML file `dir/name`.
pub(crate) fn read_toml<T: DeserializeOwned>(
    dir: &Path,
    name: &'static str,
    errors: &mut Vec<ContentError>,
) -> Option<T> {
    let path = dir.join(name);
    if !is_present(&path) {
        errors.push(ContentError::new(dir, None, ErrorKind::MissingFile(name)));
        return None;
    }
    let text = read_file(&path, errors)?;
    parse_toml(&path, &text, 1, errors)
}

/// Parses TOML that starts on line `first_line` of `path`: first as a plain
/// table, to reject assessment keys by name, then as `T`.
fn parse_toml<T: DeserializeOwned>(
    path: &Path,
    src: &str,
    first_line: usize,
    errors: &mut Vec<ContentError>,
) -> Option<T> {
    let table: toml::Table = match toml::from_str(src) {
        Ok(table) => table,
        Err(err) => {
            errors.push(toml_error(path, src, first_line, &err));
            return None;
        }
    };
    let mut found = Vec::new();
    assessment_keys(&table, &mut found);
    if !found.is_empty() {
        found.sort();
        found.dedup();
        for key in found {
            let line = first_line + key_line(src, &key).unwrap_or(0);
            errors.push(ContentError::new(
                path,
                Some(line),
                ErrorKind::AssessmentKey(key),
            ));
        }
        return None;
    }
    match toml::from_str(src) {
        Ok(value) => Some(value),
        Err(err) => {
            errors.push(toml_error(path, src, first_line, &err));
            None
        }
    }
}

pub(crate) fn toml_error(
    path: &Path,
    src: &str,
    first_line: usize,
    err: &toml::de::Error,
) -> ContentError {
    let start = err.span().map(|span| span.start);
    let line = start
        .and_then(|start| src.get(..start))
        .map(|before| first_line + before.matches('\n').count());
    let key = start.and_then(|start| key_before(src, start));
    ContentError::new(path, line, ErrorKind::Toml(toml_message(err, key)))
}

/// The start of serde's messages that quote the offending value, such as
/// `invalid type: string "...", expected a sequence`.
const VALUE_MESSAGES: [&str; 4] = [
    "invalid type:",
    "invalid value:",
    "invalid length",
    "unknown variant",
];

/// The message of a TOML error, without ever echoing a value from the file:
/// a wrong-typed value may be question text, and CI logs are not private.
/// Syntax errors and missing or unknown keys only name keys, so they stay.
pub(crate) fn toml_message(err: &toml::de::Error, key: Option<&str>) -> String {
    let message = err.message();
    if !VALUE_MESSAGES
        .iter()
        .any(|prefix| message.starts_with(prefix))
    {
        return message.to_string();
    }
    let mut safe = String::from("wrong type or malformed value");
    if let Some(key) = key {
        safe.push_str(&format!(" for key `{key}`"));
    }
    // Book ch. 9 (error handling): serde builds these messages as
    // "<the value it found>, expected <the type it wanted>". Only the part
    // after the last ", expected " comes from our types, never from the
    // file, so that is the only part we keep.
    if let Some((_, expected)) = message.rsplit_once(", expected ") {
        safe.push_str(&format!("; expected {expected}"));
    }
    safe
}

/// The bare key written before `offset` on its line (`key = <value>`), if
/// there is exactly that. Anything else, such as an inline table that may
/// hold text, gives `None`.
fn key_before(src: &str, offset: usize) -> Option<&str> {
    let before = src.get(..offset)?;
    let line_start = before.rfind('\n').map_or(0, |newline| newline + 1);
    let (key, _) = before[line_start..].rsplit_once('=')?;
    let key = key.trim();
    let bare = !key.is_empty()
        && key
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '.'));
    bare.then_some(key)
}

/// Collects the assessment keys anywhere in `table`, nested tables included.
fn assessment_keys(table: &toml::Table, found: &mut Vec<String>) {
    for (key, value) in table {
        if ASSESSMENT_KEYS.contains(&key.as_str()) {
            found.push(key.clone());
        }
        match value {
            toml::Value::Table(inner) => assessment_keys(inner, found),
            toml::Value::Array(items) => {
                for item in items {
                    if let toml::Value::Table(inner) = item {
                        assessment_keys(inner, found);
                    }
                }
            }
            _ => {}
        }
    }
}

/// The index, from 0, of the first line of `src` that sets `key`.
fn key_line(src: &str, key: &str) -> Option<usize> {
    let sets_key = |line: &str| {
        line.trim_start().strip_prefix(key).is_some_and(|rest| {
            let rest = rest.trim_start();
            rest.starts_with('=') || rest.starts_with('.')
        })
    };
    let inline = format!("{key} =");
    src.lines()
        .position(sets_key)
        .or_else(|| src.lines().position(|line| line.contains(&inline)))
}

fn load_track(dir: &Path, track: Track, errors: &mut Vec<ContentError>) -> Option<TrackContent> {
    // Every folder of a track is an island, except its workshop. Taking it
    // out here keeps it from every tool that walks the tree's islands.
    // Book ch. 13 (iterators): `partition` splits one list in two.
    let (workshop_dirs, island_dirs): (Vec<PathBuf>, Vec<PathBuf>) =
        subdirs_beside_files(dir, errors)
            .into_iter()
            .partition(|dir| folder_name(dir) == workshop::WORKSHOP_DIR);
    // A track folder with no folder inside and no `track.toml` (only a
    // `.gitkeep`) is a placeholder for content to come.
    // The folder walk above already reports a broken `track.toml`.
    if island_dirs.is_empty() && workshop_dirs.is_empty() && !dir.join("track.toml").exists() {
        return None;
    }
    if let Some(meta) = read_toml::<TrackMeta>(dir, "track.toml", errors)
        && meta.id != track
    {
        errors.push(ContentError::new(
            dir.join("track.toml"),
            Some(1),
            ErrorKind::Naming(format!("track id `{}` does not match its folder", meta.id)),
        ));
    }
    let texts = load_texts(dir, errors);
    let islands = island_dirs
        .iter()
        .filter_map(|island| load_island(island, track, errors))
        .collect();
    // The project file is optional: a track without one has no project.
    // The folder walk already reports a broken link that this probe misses.
    let project = if dir.join(project::FILE_NAME).exists() {
        read_toml(dir, project::FILE_NAME, errors)
    } else {
        None
    };
    let exercises = workshop_dirs
        .iter()
        .flat_map(|workshop| workshop::load(workshop, track, errors))
        .collect();
    Some(TrackContent {
        dir: dir.to_path_buf(),
        track,
        texts,
        islands,
        project,
        exercises,
    })
}

/// Loads `pt.toml` (required) and `en.toml` (may be missing) of a track or
/// island.
fn load_texts(dir: &Path, errors: &mut Vec<ContentError>) -> BTreeMap<Lang, NameText> {
    let mut texts = BTreeMap::new();
    for lang in Lang::ALL {
        let name = match lang {
            Lang::Pt => "pt.toml",
            Lang::En => "en.toml",
        };
        // Only `pt.toml` is required: a missing English file is reported by
        // the checks, not here.
        let required = lang == Lang::Pt;
        // The folder walk already reports a broken link that this probe misses.
        if (required || dir.join(name).exists())
            && let Some(text) = read_toml(dir, name, errors)
        {
            texts.insert(lang, text);
        }
    }
    texts
}

fn load_island(dir: &Path, track: Track, errors: &mut Vec<ContentError>) -> Option<Island> {
    let meta: Option<IslandMeta> = read_toml(dir, "island.toml", errors);
    if let Some(meta) = &meta
        && meta.id != folder_name(dir)
    {
        errors.push(ContentError::new(
            dir.join("island.toml"),
            Some(1),
            ErrorKind::Naming(format!(
                "island id `{}` does not match its folder `{}`",
                meta.id,
                folder_name(dir)
            )),
        ));
    }
    let texts = load_texts(dir, errors);
    let masters = subdirs_beside_files(dir, errors)
        .iter()
        .filter_map(|master| load_master(master, errors))
        .collect();
    Some(Island {
        dir: dir.to_path_buf(),
        track,
        meta: meta?,
        texts,
        masters,
    })
}

fn load_master(dir: &Path, errors: &mut Vec<ContentError>) -> Option<Master> {
    let meta: Option<MasterMeta> = read_toml(dir, "meta.toml", errors);
    let mut lessons = BTreeMap::new();
    for lang in Lang::ALL {
        let path = dir.join(format!("{lang}.md"));
        if !is_present(&path) {
            if lang == Lang::Pt {
                errors.push(ContentError::new(
                    dir,
                    None,
                    ErrorKind::MissingFile("pt.md"),
                ));
            }
            continue;
        }
        let Some(src) = read_file(&path, errors) else {
            continue;
        };
        if let Some(lesson) = parse_lesson(&path, lang, &src, meta.as_ref(), errors) {
            lessons.insert(lang, lesson);
        }
    }
    Some(Master {
        dir: dir.to_path_buf(),
        meta: meta?,
        lessons,
    })
}

// ---------------------------------------------------------------------------
// Parsing one lesson file
// ---------------------------------------------------------------------------

/// Parses `pt.md` or `en.md`. `meta` (if it loaded) tells idea files from
/// example files.
pub fn parse_lesson(
    path: &Path,
    lang: Lang,
    src: &str,
    meta: Option<&MasterMeta>,
    errors: &mut Vec<ContentError>,
) -> Option<Lesson> {
    let format_error = |line, message: &str| {
        ContentError::new(path, Some(line), ErrorKind::Format(message.to_string()))
    };
    let Some(rest) = src.strip_prefix("+++\n") else {
        errors.push(format_error(
            1,
            "a lesson starts with a `+++` line and TOML front matter",
        ));
        return None;
    };
    let Some(end) = rest.find("\n+++\n") else {
        errors.push(format_error(
            1,
            "the front matter has no closing `+++` line",
        ));
        return None;
    };
    let front_src = &rest[..=end];
    let body = &rest[end + 5..];
    // Line 1 is `+++`, the front matter follows, then the closing `+++`.
    let body_first_line = front_src.matches('\n').count() + 3;

    let errors_before = errors.len();
    let front: Option<FrontMatter> = parse_toml(path, front_src, 2, errors);
    let mut chapters = BodyParser {
        path,
        body,
        first_line: body_first_line,
        errors,
        chapters: Vec::new(),
    }
    .parse();

    if let Some(meta) = meta {
        for (chapter, chapter_meta) in chapters.iter_mut().zip(&meta.chapters) {
            mark_examples(&mut chapter.files, &chapter_meta.files);
            for variant in &mut chapter.variants {
                let track = variant.track;
                if let Some(variant_meta) = chapter_meta.variants.iter().find(|v| v.track == track)
                {
                    mark_examples(&mut variant.chapter.files, &variant_meta.files);
                }
            }
        }
    }

    if errors.len() > errors_before {
        return None;
    }
    Some(Lesson {
        path: path.to_path_buf(),
        lang,
        front: front?,
        chapters,
    })
}

/// Turns the idea files that `meta.toml` calls examples into examples: the
/// Markdown alone cannot tell them apart.
fn mark_examples(files: &mut [IdeFile], metas: &[FileMeta]) {
    for (file, file_meta) in files.iter_mut().zip(metas) {
        if file.role == FileRole::Idea && file_meta.role == MetaRole::Example {
            file.role = FileRole::Example;
        }
    }
}

/// The chapter that `##` headings, lists and blocks go to: the last
/// chapter's last variant if it has one, else the last chapter.
fn current(chapters: &mut [Chapter]) -> Option<&mut Chapter> {
    let last = chapters.last_mut()?;
    // Book ch. 4 (borrowing): `last` is one mutable borrow of the chapter.
    // `is_empty` only reads it and ends there, so either branch may hand
    // out a mutable borrow: the whole chapter, or its last variant.
    if last.variants.is_empty() {
        Some(last)
    } else {
        last.variants.last_mut().map(|variant| &mut variant.chapter)
    }
}

/// Splits a `#` heading into its title and the track id of a
/// `{track=<id>}` suffix, which makes it a chapter variant (ADR 035).
fn split_variant_heading(heading: &str) -> (&str, Option<&str>) {
    match heading
        .strip_suffix('}')
        .and_then(|rest| rest.rsplit_once("{track="))
    {
        Some((title, track)) => (title.trim_end(), Some(track)),
        None => (heading, None),
    }
}

/// The file name of a `name=<file>` info string word, the only word allowed
/// after the language (ADR 035). `Err` for any other word.
fn info_name<'a>(words: impl Iterator<Item = &'a str>) -> Result<Option<String>, ()> {
    let mut name = None;
    for word in words {
        match word.strip_prefix("name=") {
            Some(file) if !file.is_empty() && name.is_none() => name = Some(file.to_string()),
            _ => return Err(()),
        }
    }
    Ok(name)
}

/// Walks the Markdown body of a lesson, block by block.
struct BodyParser<'a> {
    path: &'a Path,
    body: &'a str,
    /// The line of the file where `body` starts.
    first_line: usize,
    errors: &'a mut Vec<ContentError>,
    chapters: Vec<Chapter>,
}

const BAD_INFO: &str = "a fenced block's info string is its language, then only \
     `name=<file>` for another track's variant of the file";

const UNEXPECTED: &str = "unexpected Markdown here: a lesson body holds only `#` and `##` \
     headings, the summary list, fenced blocks and `{{quiz:<slot>}}` lines";

impl BodyParser<'_> {
    fn parse(mut self) -> Vec<Chapter> {
        let body = self.body;
        let mut events = Parser::new(body).into_offset_iter();
        while let Some((event, range)) = events.next() {
            let Event::Start(tag) = event else {
                self.error(range.start, UNEXPECTED);
                continue;
            };
            // Every block is handled as a whole: its inner events are taken
            // out of the iterator here.
            let inner = take_inner(&mut events);
            match tag {
                Tag::Heading { level, .. } => self.heading(level, range),
                Tag::List(None) => self.summary(&inner, range),
                Tag::CodeBlock(CodeBlockKind::Fenced(info)) => {
                    let mut words = info.split_whitespace();
                    let lang = words.next().unwrap_or("").to_string();
                    let Ok(name) = info_name(words) else {
                        self.error(range.start, BAD_INFO);
                        continue;
                    };
                    let code: String = inner
                        .iter()
                        .filter_map(|(event, _)| match event {
                            Event::Text(text) => Some(text.as_ref()),
                            _ => None,
                        })
                        .collect();
                    self.fenced(lang, name, code, range.start);
                }
                Tag::Paragraph => {
                    let raw = body[range.clone()].trim();
                    match raw
                        .strip_prefix("{{quiz:")
                        .and_then(|r| r.strip_suffix("}}"))
                    {
                        Some(slot) => self.slot(slot, range.start),
                        None => self.error(range.start, UNEXPECTED),
                    }
                }
                _ => self.error(range.start, UNEXPECTED),
            }
        }
        self.chapters
    }

    /// The file line of a byte offset in the body.
    fn line(&self, offset: usize) -> usize {
        self.first_line + self.body[..offset].matches('\n').count()
    }

    fn error(&mut self, offset: usize, message: &str) {
        let line = self.line(offset);
        self.errors.push(ContentError::new(
            self.path,
            Some(line),
            ErrorKind::Format(message.to_string()),
        ));
    }

    fn heading(&mut self, level: HeadingLevel, range: Range<usize>) {
        let raw = self.body[range.clone()].trim();
        if !raw.starts_with('#') {
            self.error(range.start, "use `#` headings, not underlined ones");
            return;
        }
        let title = raw.trim_start_matches('#').trim();
        let line = self.line(range.start);
        match level {
            HeadingLevel::H1 => {
                let (title, variant) = split_variant_heading(title);
                let chapter = Chapter {
                    title: title.to_string(),
                    line,
                    summary: Vec::new(),
                    files: Vec::new(),
                    variants: Vec::new(),
                };
                // Book ch. 6 (`Option` and `match`): a heading without the
                // suffix is a chapter; with it, a variant of the chapter
                // before, which must exist and name a known track.
                let Some(id) = variant else {
                    self.chapters.push(chapter);
                    return;
                };
                let problem = match (Track::from_id(id), self.chapters.last_mut()) {
                    (Some(track), Some(original)) => {
                        original.variants.push(ChapterVariant { track, chapter });
                        None
                    }
                    (None, _) => Some(format!("`{id}` in `{{track=<id>}}` is not a track id")),
                    (_, None) => Some("a chapter variant follows its chapter".to_string()),
                };
                if let Some(message) = problem {
                    self.error(range.start, &message);
                }
            }
            HeadingLevel::H2 => {
                // The mark would silently become part of the file name.
                // Spaces and capitals are ignored, so a misspelled mark is caught too.
                let squashed: String = title.split_whitespace().collect();
                if squashed.to_ascii_lowercase().contains("{track=") {
                    self.error(
                        range.start,
                        "`{track=<id>}` goes only on a `#` chapter heading; a file's \
                         variant is a code block with `name=<file>`",
                    );
                }
                match current(&mut self.chapters) {
                    Some(chapter) => chapter.files.push(IdeFile {
                        name: title.to_string(),
                        line,
                        role: FileRole::Idea,
                        body: Vec::new(),
                        panels: Vec::new(),
                    }),
                    None => {
                        self.error(range.start, "a `##` file heading needs a `#` chapter first")
                    }
                }
            }
            _ => self.error(
                range.start,
                "only `#` (chapter) and `##` (file) headings are allowed",
            ),
        }
    }

    /// The bullet list right under a chapter heading.
    fn summary(&mut self, inner: &[(Event<'_>, Range<usize>)], range: Range<usize>) {
        let body = self.body;
        let Some(chapter) = current(&mut self.chapters)
            .filter(|chapter| chapter.files.is_empty() && chapter.summary.is_empty())
        else {
            self.error(
                range.start,
                "a list is allowed only right under a `#` chapter heading",
            );
            return;
        };
        // Only the list's own items, not the items of a nested list.
        let mut depth = 0;
        for (event, item_range) in inner {
            match event {
                Event::Start(tag) => {
                    if depth == 0 && matches!(tag, Tag::Item) {
                        let raw = body[item_range.clone()].trim();
                        let raw = raw
                            .strip_prefix(['-', '*', '+'])
                            .unwrap_or(raw)
                            .trim_start();
                        let text: Vec<&str> = raw.lines().map(str::trim).collect();
                        chapter.summary.push(text.join(" "));
                    }
                    depth += 1;
                }
                Event::End(_) => depth -= 1,
                _ => {}
            }
        }
    }

    fn fenced(&mut self, lang: String, name: Option<String>, code: String, offset: usize) {
        let fence_line = self.line(offset);
        let Some(file) = current(&mut self.chapters).and_then(|c| c.files.last_mut()) else {
            self.error(
                offset,
                "a fenced block belongs to a file section (`##` heading)",
            );
            return;
        };
        let problem = if let FileRole::QuizSlot(_) = file.role {
            Some("a quiz slot section holds only its `{{quiz:<slot>}}` line")
        } else if lang.is_empty() {
            Some("a fenced block needs an info string: its language")
        } else if name.is_some() && matches!(lang.as_str(), "panel" | "output" | "notes") {
            Some("only a content block names a file (`name=<file>`)")
        } else if lang == "panel" {
            if let Some(panel) = parse_panel(self.path, &code, fence_line, self.errors) {
                file.panels.push(panel);
            }
            None
        } else if !file.panels.is_empty() {
            Some("`panel` blocks come last in a file section")
        } else if lang == "output" {
            match file.body.last_mut() {
                None => Some("an `output` block follows a content block"),
                Some(block) if block.output.is_some() => {
                    Some("a content block has at most one `output` block")
                }
                Some(block) if !block.notes.is_empty() => {
                    Some("the `output` block comes before the `notes` block")
                }
                Some(block) => {
                    block.output = Some(code);
                    None
                }
            }
        } else if lang == "notes" {
            match file.body.last_mut() {
                None => Some("a `notes` block follows a content block"),
                Some(block) if !block.notes.is_empty() => {
                    Some("a content block has at most one `notes` block")
                }
                Some(block) => {
                    parse_notes(self.path, &code, fence_line + 1, block, self.errors);
                    None
                }
            }
        } else {
            file.body.push(CodeBlock {
                track: track_for_lang(&lang),
                name,
                lang,
                code,
                line: fence_line,
                output: None,
                notes: BTreeMap::new(),
                note_lines: BTreeMap::new(),
            });
            None
        };
        if let Some(message) = problem {
            self.error(offset, message);
        }
    }

    fn slot(&mut self, slot: &str, offset: usize) {
        let problem = match current(&mut self.chapters).and_then(|c| c.files.last_mut()) {
            None => Some("a `{{quiz:<slot>}}` line belongs to a file section".to_string()),
            Some(file) if !file.body.is_empty() || file.role != FileRole::Idea => {
                Some("a quiz slot section holds only its `{{quiz:<slot>}}` line".to_string())
            }
            Some(_) if !is_kebab_case(slot) => Some(InvalidId(slot.to_string()).to_string()),
            Some(file) => {
                file.role = FileRole::QuizSlot(slot.to_string());
                None
            }
        };
        if let Some(message) = problem {
            self.error(offset, &message);
        }
    }
}

/// Takes the events inside the block that just started, up to and
/// including its end, out of `events`.
fn take_inner<'a>(
    events: &mut impl Iterator<Item = (Event<'a>, Range<usize>)>,
) -> Vec<(Event<'a>, Range<usize>)> {
    let mut depth = 1;
    let mut inner = Vec::new();
    for (event, range) in events.by_ref() {
        match event {
            Event::Start(_) => depth += 1,
            Event::End(_) => {
                depth -= 1;
                if depth == 0 {
                    break;
                }
            }
            _ => {}
        }
        inner.push((event, range));
    }
    inner
}

/// Parses a `notes` block (TOML, line number → note) into `block`.
fn parse_notes(
    path: &Path,
    src: &str,
    first_line: usize,
    block: &mut CodeBlock,
    errors: &mut Vec<ContentError>,
) {
    let Some(notes) = parse_toml::<BTreeMap<String, String>>(path, src, first_line, errors) else {
        return;
    };
    for (key, note) in notes {
        let line = first_line + key_line(src, &key).unwrap_or(0);
        match key.parse::<u16>() {
            Ok(number) => {
                block.notes.insert(number, note);
                block.note_lines.insert(number, line);
            }
            Err(_) => errors.push(ContentError::new(
                path,
                Some(line),
                ErrorKind::Format(format!("note key `{key}` is not a line number")),
            )),
        }
    }
}

/// Parses a `panel` block whose fence is on `fence_line`.
fn parse_panel(
    path: &Path,
    src: &str,
    fence_line: usize,
    errors: &mut Vec<ContentError>,
) -> Option<Panel> {
    let mut table: toml::Table = parse_toml(path, src, fence_line + 1, errors)?;
    let mut problem = |message: String| {
        errors.push(ContentError::new(
            path,
            Some(fence_line),
            ErrorKind::Format(message),
        ));
    };
    let fields: &[&str] = match table.get("kind").and_then(toml::Value::as_str) {
        Some("text") => &["lines"],
        Some("list") => &["items"],
        Some("flow") => &["steps"],
        Some("table") => &["header", "rows"],
        Some("bars") => &["unit", "stacked", "items"],
        _ => {
            problem("a panel needs `kind`: text, list, flow, table or bars".to_string());
            return None;
        }
    };
    let mut text_field = |name: &str| match table.remove(name) {
        None => Ok(None),
        Some(toml::Value::String(text)) => Ok(Some(text)),
        Some(_) => Err(format!("panel `{name}` must be a string")),
    };
    let (title, caption, track) = match (
        text_field("title"),
        text_field("caption"),
        text_field("track"),
    ) {
        (Ok(title), Ok(caption), Ok(track)) => (title, caption, track),
        (Err(message), ..) | (_, Err(message), _) | (.., Err(message)) => {
            problem(message);
            return None;
        }
    };
    // Book ch. 13 (iterators): `find` returns `None` for a name that no
    // track has, which is an error here, not "no track".
    let track = match track {
        None => None,
        Some(id) => match Track::ALL.into_iter().find(|track| track.id() == id) {
            Some(track) => Some(track),
            None => {
                problem(format!("panel `track`: `{id}` is not a track id"));
                return None;
            }
        },
    };
    if let Some(key) = table
        .keys()
        .find(|key| *key != "kind" && !fields.contains(&key.as_str()))
    {
        problem(format!("unknown panel key `{key}`"));
        return None;
    }
    match toml::Value::Table(table).try_into::<PanelContent>() {
        Ok(content) => Some(Panel {
            title,
            caption,
            track,
            content,
            line: fence_line,
        }),
        Err(err) => {
            problem(format!("panel: {}", toml_message(&err, None)));
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rb_info_string_is_ruby() {
        assert_eq!(track_for_lang("ruby"), Some(Track::Ruby));
        assert_eq!(track_for_lang("rb"), Some(Track::Ruby));
        // Swift left the launch: a `swift` block is no track's variant.
        assert_eq!(track_for_lang("swift"), None);
    }
}
