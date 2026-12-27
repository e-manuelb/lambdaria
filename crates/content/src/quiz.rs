//! The assessment half of the content (the private `lambdaria-quiz`
//! repository): its types and the parser that loads a whole tree. The
//! format is described in `docs/content-format.md` and ADR 015.
//!
//! This half holds the answers, so errors about it name files, ids and
//! counts, never question text: the quiz CI logs must not leak it.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::path::{Path, PathBuf};

use lambdaria_shared::content::{Lang, MasterId, QuestionId, Track};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

use crate::error::{ContentError, ErrorKind};
use crate::lesson::{
    ChapterMeta, Master, PanelContent, folder_name, is_present, kebab_id, kebab_ids,
    one_io_error_per_path, read_file, subdirs_beside_files, subdirs_of_root, toml_error,
};
use lambdaria_shared::lesson::asked_in_version;
// `TechniqueId` moved to `shared` in M3 (the lesson views carry it); the
// re-export keeps `lambdaria_content::quiz::TechniqueId` working.
pub use lambdaria_shared::content::TechniqueId;

/// Everything in a `lambdaria-quiz` checkout.
#[derive(Debug)]
pub struct QuizTree {
    pub root: PathBuf,
    /// In folder order.
    pub masters: Vec<QuizMaster>,
    /// In folder order.
    pub bosses: Vec<Boss>,
}

/// A file's path and text, kept so that the checks can point at a line.
#[derive(Debug)]
pub struct Source {
    pub path: PathBuf,
    pub text: String,
}

impl Source {
    /// The line, from 1, of the first line that contains `needle`.
    pub fn line_of(&self, needle: &str) -> Option<usize> {
        self.text
            .lines()
            .position(|line| line.contains(needle))
            .map(|index| index + 1)
    }

    /// The line that sets `key = "value"`, such as `id = "c1-q1"`.
    pub fn key_line(&self, key: &str, value: &str) -> Option<usize> {
        self.line_of(&format!("{key} = \"{value}\""))
    }

    /// The line of the table header `[table.id]`, such as
    /// `[questions.c1-q1]`.
    pub fn table_line(&self, table: &str, id: &str) -> Option<usize> {
        self.line_of(&format!("[{table}.{id}]"))
    }
}

/// One parsed language file, `pt.toml` or `en.toml`, with its source.
// Book ch. 10 (generics): `Text<T>` is one definition that works for any
// parsed type `T`: `Text<MasterText>` for a master, `Text<BossText>` for a
// boss. The compiler makes a concrete copy for each `T` it is used with.
#[derive(Debug)]
pub struct Text<T> {
    pub source: Source,
    pub data: T,
}

/// A master folder of the quiz tree, such as
/// `core/networking/01-round-trip-time/`.
#[derive(Debug)]
pub struct QuizMaster {
    pub dir: PathBuf,
    /// `<track>/<island>/<NN>-<master-id>`: the same path as in `content/`.
    pub key: String,
    pub master: MasterId,
    pub questions: Vec<Question>,
    pub traps: Vec<Trap>,
    pub incidents: Vec<Incident>,
    /// `meta.toml`.
    pub meta: Source,
    /// The text in each language found; English may be missing.
    pub texts: BTreeMap<Lang, Text<MasterText>>,
}

/// A question's neutral data: the same in every language.
#[derive(Debug, Clone, PartialEq)]
pub struct Question {
    pub id: QuestionId,
    /// The chapter, from 1. `None` only for a boss's phase 2 item.
    pub chapter: Option<u8>,
    pub kind: QuestionKind,
    pub tag: Tag,
    /// The language of the question's code, if it has code.
    pub lang: Option<String>,
    pub nature: Option<Nature>,
    /// Other tracks' versions of the question, under the same id
    /// (`[[questions.variants]]`, ADR 035). Empty for most questions.
    pub variants: Vec<QuestionVariant>,
}

/// Another track's version of a question: the same id, chapter and type,
/// with its own key, tag and code language. Its text is under
/// `[questions.<id>.variants.<track>]` in each language file.
#[derive(Debug, Clone, PartialEq)]
pub struct QuestionVariant {
    pub track: Track,
    pub kind: QuestionKind,
    pub tag: Tag,
    pub lang: Option<String>,
}

impl Question {
    /// The variant for `track`, if the question has one.
    pub fn variant(&self, track: Track) -> Option<&QuestionVariant> {
        self.variants.iter().find(|variant| variant.track == track)
    }

    /// The key, tag and code language a player on `track` gets: the
    /// track's variant, else the question's own.
    // Book ch. 6 (`Option`) and ch. 13 (closures): `map_or` gives the
    // question's own data when there is no variant, and turns a variant
    // into the same tuple otherwise.
    pub fn for_track(&self, track: Track) -> (QuestionKind, Tag, Option<&str>) {
        self.variant(track)
            .map_or((self.kind, self.tag, self.lang.as_deref()), |variant| {
                (variant.kind, variant.tag, variant.lang.as_deref())
            })
    }

    /// Whether a player on `track` is asked this question in its chapter,
    /// whose `meta.toml` entry is `chapter`: a chapter variant asks the
    /// questions tagged with its track, the chapter itself every other one
    /// (`asked_in_version`, the rule the server uses too).
    pub fn asked_on(&self, chapter: &ChapterMeta, track: Track) -> bool {
        let variants = chapter.variant_tracks();
        let shown = variants.contains(&track).then_some(track);
        asked_in_version(self.tag.track(), &variants, shown)
    }
}

/// The tracks the checks run once each for a master (ADR 035): Java first,
/// whose pass sees the original of every item (the baselines' entries
/// without a track), then every other track that one of the master's
/// lesson or assessment variants is for.
///
/// Every track with a marked lesson panel gets a pass too. A `Track::Core`
/// pass is added when some panel is marked, or when some original text is
/// read by none of the track passes. No variant or panel is ever for `core`,
/// so reading as `core` is reading as a visitor, or as a player of a track
/// without a variant or a panel here.
// Book ch. 8 (collections): a `BTreeSet` drops the repeats and keeps the
// tracks in a stable order, so the findings come out the same every run.
pub fn checked_tracks(master: &Master, quiz: &QuizMaster) -> Vec<Track> {
    let mut found = BTreeSet::new();
    for chapter in &master.meta.chapters {
        found.extend(chapter.variant_tracks());
        for file in &chapter.files {
            found.extend(file.variants.iter().map(|variant| variant.track));
        }
    }
    for question in &quiz.questions {
        found.extend(question.variants.iter().map(|variant| variant.track));
    }
    for trap in &quiz.traps {
        found.extend(trap.variants.iter().map(|variant| variant.track));
    }
    for incident in &quiz.incidents {
        found.extend(incident.variants.iter().map(|variant| variant.track));
    }
    found.remove(&Track::Java);
    let mut tracks: Vec<Track> = std::iter::once(Track::Java).chain(found).collect();
    if has_unread_original(master, quiz, &tracks) {
        tracks.push(Track::Core);
    }
    add_panel_passes(&mut tracks, master);
    tracks
}

/// Adds the passes that `master`'s marked panels need: one for each track
/// that has a panel, and `Track::Core` for a player who sees none of them.
/// A master without marked panels adds nothing.
// Book ch. 4 (mutable references): `&mut Vec<Track>` lets the function grow
// the caller's list instead of building a new one.
pub(crate) fn add_panel_passes(tracks: &mut Vec<Track>, master: &Master) {
    // Book ch. 13 (iterators): `flat_map` walks the nested lists as one, and
    // `filter_map` keeps only the panels that name a track.
    let marked: BTreeSet<Track> = master
        .lessons
        .values()
        .flat_map(|lesson| &lesson.chapters)
        .flat_map(|chapter| &chapter.files)
        .flat_map(|file| &file.panels)
        .filter_map(|panel| panel.track)
        .collect();
    if marked.is_empty() {
        return;
    }
    for track in marked.into_iter().chain([Track::Core]) {
        if !tracks.contains(&track) {
            tracks.push(track);
        }
    }
}

/// Whether some original chapter, code block or assessment item has its
/// own version for every one of `tracks`, so no pass over them reads it.
fn has_unread_original(master: &Master, quiz: &QuizMaster, tracks: &[Track]) -> bool {
    // Book ch. 13 (iterators and closures): `any` and `all` stop as soon as
    // the answer is known.
    let lesson = master.lessons.values().any(|lesson| {
        lesson.chapters.iter().any(|chapter| {
            // Book ch. 4 (references): `ptr::eq` asks whether two references
            // point at the same value, not whether two values look alike.
            let readers: Vec<Track> = tracks
                .iter()
                .copied()
                .filter(|&track| std::ptr::eq(chapter.for_track(track), chapter))
                .collect();
            readers.is_empty()
                || chapter.files.iter().any(|file| {
                    file.block_for(None).is_some_and(|original| {
                        !readers.iter().any(|&track| {
                            file.block_for(Some(track))
                                .is_some_and(|block| std::ptr::eq(block, original))
                        })
                    })
                })
        })
    });
    let all_have = |has: &dyn Fn(Track) -> bool| tracks.iter().all(|&track| has(track));
    lesson
        || quiz
            .questions
            .iter()
            .any(|question| all_have(&|track| question.variant(track).is_some()))
        || quiz
            .traps
            .iter()
            .any(|trap| all_have(&|track| trap.variant(track).is_some()))
        || quiz
            .incidents
            .iter()
            .any(|incident| all_have(&|track| incident.variant(track).is_some()))
}

/// The type of a question, with its answer key.
// Book ch. 6 (enums): each variant carries only the data its kind of
// question needs. A `Bug` question has a line and no option index, and the
// type makes "a bug question with an answer index" impossible to build.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QuestionKind {
    /// Pick the right option; `answer` is its index, from 0.
    Choice { answer: u8 },
    /// Point at the buggy line of the code; `line` is from 1.
    Bug { line: u16 },
    /// Fill the gap in the code with one of the options.
    Complete { answer: u8 },
}

impl QuestionKind {
    /// The right option index, for the kinds that have options.
    pub fn answer(self) -> Option<u8> {
        // Book ch. 19 (patterns): `|` lets one arm match two variants, and
        // since both bind a field called `answer`, the arm can use it.
        // `{ .. }` ignores the fields of `Bug`.
        match self {
            QuestionKind::Choice { answer } | QuestionKind::Complete { answer } => Some(answer),
            QuestionKind::Bug { .. } => None,
        }
    }

    /// The `type` value in `meta.toml`.
    pub fn name(self) -> &'static str {
        match self {
            QuestionKind::Choice { .. } => "choice",
            QuestionKind::Bug { .. } => "bug",
            QuestionKind::Complete { .. } => "complete",
        }
    }
}

/// Who may get a question in a duel (spec 7.1): every track, or only the
/// players of one track because it shows that track's code.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(try_from = "String")]
pub enum Tag {
    Neutral,
    Track(Track),
}

impl Tag {
    /// The track of a track tag; `None` for `neutral`.
    pub fn track(self) -> Option<Track> {
        match self {
            Tag::Neutral => None,
            Tag::Track(track) => Some(track),
        }
    }
}

impl TryFrom<String> for Tag {
    type Error = String;

    fn try_from(tag: String) -> Result<Tag, String> {
        match (tag.as_str(), Track::from_id(&tag)) {
            ("neutral", _) => Ok(Tag::Neutral),
            // The core is not a language: its questions are `neutral`.
            (_, Some(track)) if track != Track::Core => Ok(Tag::Track(track)),
            _ => Err(format!(
                "tag `{tag}` is not \"neutral\" or a language track id"
            )),
        }
    }
}

impl fmt::Display for Tag {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Tag::Neutral => f.write_str("neutral"),
            Tag::Track(track) => write!(f, "{track}"),
        }
    }
}

/// The Atlas `natureza` of a question or trap.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Nature {
    Practice,
    Security,
}

/// A trap's neutral data. Its code, hint and explanation are in the
/// language files.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Trap {
    #[serde(deserialize_with = "kebab_id")]
    pub slot: String,
    /// The bug line, from 1.
    pub line: u16,
    pub nature: Option<Nature>,
    /// Other tracks' versions of the trap (`[[traps.variants]]`, ADR 035).
    // Book ch. 10 (serde defaults): a missing key is an empty list, so the
    // quiz files written before variants existed still load unchanged.
    #[serde(default)]
    pub variants: Vec<TrapVariant>,
}

/// Another track's version of a trap: the same slot, with its own bug line
/// and code language. Its code, hint and explanation are under
/// `[traps.<slot>.variants.<track>]` in each language file.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TrapVariant {
    pub track: Track,
    /// The bug line in the variant's code, from 1.
    pub line: u16,
    /// The language of the variant's code, such as `"rust"`.
    pub lang: String,
    /// The file name this track's players see, such as `"change.rs"`;
    /// `None` keeps the lesson file's name (ADR 035).
    // Book ch. 6 (`Option`): serde reads a missing optional key as `None`,
    // so quiz files written before this field still load unchanged.
    pub name: Option<String>,
}

/// An incident's neutral data: its slot and the right option index.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Incident {
    #[serde(deserialize_with = "kebab_id")]
    pub slot: String,
    pub answer: u8,
    /// Other tracks' versions of the incident (`[[incidents.variants]]`).
    #[serde(default)]
    pub variants: Vec<IncidentVariant>,
}

/// Another track's version of an incident: the same slot, with its own
/// right option. Its log, notes, question and options are under
/// `[incidents.<slot>.variants.<track>]` in each language file.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct IncidentVariant {
    pub track: Track,
    pub answer: u8,
    /// The file name this track's players see; `None` keeps the lesson
    /// file's name, as for a trap variant.
    pub name: Option<String>,
}

impl Trap {
    /// The variant for `track`, if the trap has one.
    pub fn variant(&self, track: Track) -> Option<&TrapVariant> {
        self.variants.iter().find(|variant| variant.track == track)
    }
}

impl Incident {
    /// The variant for `track`, if the incident has one.
    pub fn variant(&self, track: Track) -> Option<&IncidentVariant> {
        self.variants.iter().find(|variant| variant.track == track)
    }
}

/// A boss folder, `bosses/<boss-id>/`.
#[derive(Debug)]
pub struct Boss {
    pub dir: PathBuf,
    pub id: String,
    pub atlas_id: Option<String>,
    /// `<track>/<island>`, such as `"core/networking"`.
    pub island: String,
    pub requires: Vec<MasterId>,
    /// Bosses that must be beaten before this one.
    pub requires_bosses: Vec<String>,
    pub attacks: Vec<Attack>,
    pub phase2: Vec<Question>,
    /// `meta.toml`.
    pub meta: Source,
    pub texts: BTreeMap<Lang, Text<BossText>>,
}

/// One phase 1 attack of a boss.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Attack {
    #[serde(deserialize_with = "kebab_id")]
    pub id: String,
    pub format: AttackFormat,
    /// The technique that answers this attack.
    pub right: TechniqueId,
}

/// How an attack is shown.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum AttackFormat {
    Stack,
    Log,
    Ticket,
}

// ---------------------------------------------------------------------------
// The language files
// ---------------------------------------------------------------------------

/// A master's `pt.toml` or `en.toml`. The maps are keyed by question id
/// and slot id.
#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MasterText {
    #[serde(default)]
    pub questions: BTreeMap<String, QuestionText>,
    #[serde(default)]
    pub traps: BTreeMap<String, TrapText>,
    #[serde(default)]
    pub incidents: BTreeMap<String, IncidentText>,
}

/// A question's text in one language.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct QuestionText {
    pub q: Option<String>,
    #[serde(default)]
    pub options: Vec<String>,
    pub code: Option<String>,
    pub why: String,
    /// The text of each track variant, `[questions.<id>.variants.<track>]`.
    /// A variant's own `variants` must stay empty (`check-quiz`).
    // Book ch. 8 (collections): a map keyed by track, so the text of the
    // player's track is one `get` away.
    #[serde(default)]
    pub variants: BTreeMap<Track, QuestionText>,
}

/// A trap's text in one language.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TrapText {
    pub code: String,
    pub hint: String,
    pub why: String,
    #[serde(default)]
    pub panels: Vec<QuizPanel>,
    /// The text of each track variant, `[traps.<slot>.variants.<track>]`.
    #[serde(default)]
    pub variants: BTreeMap<Track, TrapText>,
}

/// An incident's text in one language.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct IncidentText {
    pub log: String,
    /// Line number (as written in TOML, a string key) → note.
    #[serde(default)]
    pub notes: BTreeMap<String, String>,
    pub q: String,
    pub options: Vec<String>,
    /// A few Atlas incidents have no hint.
    pub hint: Option<String>,
    pub why: String,
    #[serde(default)]
    pub panels: Vec<QuizPanel>,
    /// The text of each track variant,
    /// `[incidents.<slot>.variants.<track>]`.
    #[serde(default)]
    pub variants: BTreeMap<Track, IncidentText>,
}

/// The text a player on `track` reads: the track variant's, else the
/// item's own. Implemented by the three item texts, which all keep their
/// variants in a `variants` map.
// Book ch. 10 (traits): one small trait gives the three text types the
// same `for_track` method, so the checks and the views pick a variant's
// text the same way for questions, traps and incidents.
pub trait TrackText: Sized {
    fn variants(&self) -> &BTreeMap<Track, Self>;

    fn for_track(&self, track: Track) -> &Self {
        self.variants().get(&track).unwrap_or(self)
    }
}

impl TrackText for QuestionText {
    fn variants(&self) -> &BTreeMap<Track, Self> {
        &self.variants
    }
}

impl TrackText for TrapText {
    fn variants(&self) -> &BTreeMap<Track, Self> {
        &self.variants
    }
}

impl TrackText for IncidentText {
    fn variants(&self) -> &BTreeMap<Track, Self> {
        &self.variants
    }
}

/// A side panel next to a trap or incident: the same kinds as a lesson
/// panel.
#[derive(Debug, Deserialize)]
pub struct QuizPanel {
    pub title: Option<String>,
    pub caption: Option<String>,
    // `flatten` reads `kind` and the kind's fields from the same table.
    #[serde(flatten)]
    pub content: PanelContent,
}

/// A boss's `pt.toml` or `en.toml`.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BossText {
    pub name: String,
    pub lines: BossLines,
    #[serde(default)]
    pub attacks: BTreeMap<String, AttackText>,
    #[serde(default)]
    pub phase2: BTreeMap<String, QuestionText>,
}

/// What a boss says at each moment of the fight.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BossLines {
    pub start: String,
    pub phase2: String,
    pub defeat: String,
    pub victory: String,
    pub locked: String,
}

/// An attack's text in one language.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AttackText {
    pub name: String,
    pub title: String,
    pub text: String,
    pub why: String,
}

// ---------------------------------------------------------------------------
// The `meta.toml` files as written
// ---------------------------------------------------------------------------

/// A master's `meta.toml` as written.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct MasterMeta {
    master: MasterId,
    #[serde(default)]
    questions: Vec<RawQuestion>,
    #[serde(default)]
    traps: Vec<Trap>,
    #[serde(default)]
    incidents: Vec<Incident>,
}

/// A boss's `meta.toml` as written.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct BossMeta {
    #[serde(deserialize_with = "kebab_id")]
    id: String,
    atlas_id: Option<String>,
    island: String,
    requires: Vec<MasterId>,
    #[serde(default, deserialize_with = "kebab_ids")]
    requires_bosses: Vec<String>,
    #[serde(default)]
    attacks: Vec<Attack>,
    #[serde(default)]
    phase2: Vec<RawQuestion>,
}

/// A `[[questions]]` or `[[phase2]]` entry as written: `answer` and `line`
/// are both optional here, and `into_question` checks that the right one is
/// set for the question's type.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct RawQuestion {
    id: QuestionId,
    chapter: Option<u8>,
    #[serde(rename = "type")]
    kind: RawKind,
    answer: Option<u8>,
    line: Option<u16>,
    lang: Option<String>,
    tag: Tag,
    nature: Option<Nature>,
    #[serde(default)]
    variants: Vec<RawVariant>,
}

/// A `[[questions.variants]]` entry as written: the variant's track, its
/// key (`answer` or `line`, for the question's type), tag and code
/// language.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct RawVariant {
    track: Track,
    answer: Option<u8>,
    line: Option<u16>,
    lang: Option<String>,
    tag: Tag,
}

#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(rename_all = "lowercase")]
enum RawKind {
    Choice,
    Bug,
    Complete,
}

impl RawKind {
    /// The question kind with its key, if `answer` and `line` fit the type.
    fn with_key(self, answer: Option<u8>, line: Option<u16>) -> Option<QuestionKind> {
        // Book ch. 19 (patterns): matching on a tuple checks the type and
        // which of `answer` and `line` are set, all in one place. The match
        // guard `if line >= 1` adds a condition the pattern cannot express.
        match (self, answer, line) {
            (RawKind::Choice, Some(answer), None) => Some(QuestionKind::Choice { answer }),
            (RawKind::Complete, Some(answer), None) => Some(QuestionKind::Complete { answer }),
            (RawKind::Bug, None, Some(line)) if line >= 1 => Some(QuestionKind::Bug { line }),
            _ => None,
        }
    }

    /// What a question of this type needs, for the error message.
    fn needs(self) -> &'static str {
        match self {
            RawKind::Bug => "a `bug` question has `line` (from 1) and no `answer`",
            RawKind::Choice | RawKind::Complete => {
                "a `choice` or `complete` question has `answer` and no `line`"
            }
        }
    }
}

impl RawQuestion {
    fn into_question(self) -> Result<Question, String> {
        let id = &self.id;
        let kind = self
            .kind
            .with_key(self.answer, self.line)
            .ok_or_else(|| format!("`{id}`: {}", self.kind.needs()))?;
        let mut tracks = BTreeSet::new();
        let mut variants = Vec::new();
        for raw in self.variants {
            let track = raw.track;
            if track == Track::Core {
                return Err(format!(
                    "`{id}`: a variant names a language track, not `core`"
                ));
            }
            if !tracks.insert(track) {
                return Err(format!("`{id}`: a track has at most one variant ({track})"));
            }
            // A variant has the question's type, with its own key.
            let kind = self
                .kind
                .with_key(raw.answer, raw.line)
                .ok_or_else(|| format!("`{id}`, {track} variant: {}", self.kind.needs()))?;
            variants.push(QuestionVariant {
                track,
                kind,
                tag: raw.tag,
                lang: raw.lang,
            });
        }
        Ok(Question {
            id: self.id,
            chapter: self.chapter,
            kind,
            tag: self.tag,
            lang: self.lang,
            nature: self.nature,
            variants,
        })
    }
}

/// What is wrong with the tracks of a trap's or incident's variants, if
/// anything: each names a language track, at most once.
fn variant_tracks_problem(tracks: impl Iterator<Item = Track>) -> Option<String> {
    let mut seen = BTreeSet::new();
    for track in tracks {
        if track == Track::Core {
            return Some("a variant names a language track, not `core`".to_string());
        }
        if !seen.insert(track) {
            return Some(format!("a track has at most one variant ({track})"));
        }
    }
    None
}

// ---------------------------------------------------------------------------
// Loading the tree
// ---------------------------------------------------------------------------

/// Loads every master and boss under `root`, a `lambdaria-quiz` checkout.
///
/// Like `lesson::load_tree`, it reads the whole tree even after a problem
/// and returns every error it found.
pub fn load_tree(root: &Path) -> Result<QuizTree, Vec<ContentError>> {
    let mut errors = Vec::new();
    let mut masters = Vec::new();
    let mut bosses = Vec::new();
    // `checks` is here for the baselines: a file with that name would make
    // each of them read as absent.
    let is_folder_name =
        |name: &str| name == "bosses" || name == "checks" || Track::from_id(name).is_some();
    for dir in subdirs_of_root(root, is_folder_name, &mut errors) {
        let name = folder_name(&dir);
        match name.as_str() {
            "bosses" => {
                for boss in subdirs_beside_files(&dir, &mut errors) {
                    bosses.extend(load_boss(&boss, &mut errors));
                }
            }
            // The one-shot Atlas snapshot (ADR 016), the check baselines
            // (ADR 017), which `check-quiz` reads on its own, and the
            // private reference solutions of the track projects (code, not
            // assessment), which have their own workflow.
            "import" | "checks" | "projects" => {}
            _ if Track::from_id(&name).is_some() => {
                for island in subdirs_beside_files(&dir, &mut errors) {
                    for master in subdirs_beside_files(&island, &mut errors) {
                        let key =
                            format!("{name}/{}/{}", folder_name(&island), folder_name(&master));
                        masters.extend(load_master(&master, key, &mut errors));
                    }
                }
            }
            _ => errors.push(ContentError::new(
                &dir,
                None,
                ErrorKind::Naming(format!(
                    "`{name}` is not a track id, `bosses`, `checks`, `import` or `projects`"
                )),
            )),
        }
    }
    if errors.is_empty() {
        Ok(QuizTree {
            root: root.to_path_buf(),
            masters,
            bosses,
        })
    } else {
        one_io_error_per_path(&mut errors);
        Err(errors)
    }
}

/// Reads and parses the required TOML file `dir/name`. Unlike the lesson
/// loader, it does not reject assessment keys: this is where they belong.
fn read_toml<T: DeserializeOwned>(
    dir: &Path,
    name: &'static str,
    errors: &mut Vec<ContentError>,
) -> Option<Text<T>> {
    let path = dir.join(name);
    if !is_present(&path) {
        errors.push(ContentError::new(dir, None, ErrorKind::MissingFile(name)));
        return None;
    }
    let text = read_file(&path, errors)?;
    match toml::from_str(&text) {
        Ok(data) => Some(Text {
            source: Source { path, text },
            data,
        }),
        Err(err) => {
            errors.push(toml_error(&path, &text, 1, &err));
            None
        }
    }
}

/// Loads `pt.toml` (required) and `en.toml` (may be missing; the check
/// reports it).
fn load_texts<T: DeserializeOwned>(
    dir: &Path,
    errors: &mut Vec<ContentError>,
) -> BTreeMap<Lang, Text<T>> {
    let mut texts = BTreeMap::new();
    for lang in Lang::ALL {
        let name = match lang {
            Lang::Pt => "pt.toml",
            Lang::En => "en.toml",
        };
        if (lang == Lang::Pt || is_present(&dir.join(name)))
            && let Some(text) = read_toml(dir, name, errors)
        {
            texts.insert(lang, text);
        }
    }
    texts
}

/// Turns the written questions into `Question`s. `phase2` tells a boss's
/// phase 2 items (no chapter) from a master's questions (a chapter each).
fn questions(
    raw: Vec<RawQuestion>,
    meta: &Source,
    phase2: bool,
    errors: &mut Vec<ContentError>,
) -> Vec<Question> {
    let mut seen = BTreeSet::new();
    let mut questions = Vec::new();
    for raw in raw {
        let line = meta.key_line("id", raw.id.as_str());
        if !seen.insert(raw.id.clone()) {
            errors.push(ContentError::new(
                &meta.path,
                line,
                ErrorKind::Duplicate {
                    what: "question",
                    id: raw.id.to_string(),
                },
            ));
            continue;
        }
        let mut problem = |message: String| {
            errors.push(ContentError::new(
                &meta.path,
                line,
                ErrorKind::Format(message),
            ));
        };
        match (phase2, raw.chapter) {
            (false, None) => problem(format!("`{}` needs a `chapter`", raw.id)),
            (true, Some(_)) => problem(format!("phase 2 item `{}` has no `chapter`", raw.id)),
            _ => match raw.into_question() {
                Ok(question) => questions.push(question),
                Err(message) => problem(message),
            },
        }
    }
    questions
}

fn load_master(dir: &Path, key: String, errors: &mut Vec<ContentError>) -> Option<QuizMaster> {
    let meta: Option<Text<MasterMeta>> = read_toml(dir, "meta.toml", errors);
    let texts = load_texts(dir, errors);
    let Text { source, data } = meta?;
    let questions = questions(data.questions, &source, false, errors);
    for trap in &data.traps {
        let lines = std::iter::once(trap.line).chain(trap.variants.iter().map(|v| v.line));
        let problem = if lines.into_iter().any(|line| line == 0) {
            Some("`line` starts at 1".to_string())
        } else {
            variant_tracks_problem(trap.variants.iter().map(|v| v.track))
        };
        if let Some(problem) = problem {
            errors.push(ContentError::new(
                &source.path,
                source.key_line("slot", &trap.slot),
                ErrorKind::Format(format!("trap `{}`: {problem}", trap.slot)),
            ));
        }
    }
    for incident in &data.incidents {
        if let Some(problem) = variant_tracks_problem(incident.variants.iter().map(|v| v.track)) {
            errors.push(ContentError::new(
                &source.path,
                source.key_line("slot", &incident.slot),
                ErrorKind::Format(format!("incident `{}`: {problem}", incident.slot)),
            ));
        }
    }
    Some(QuizMaster {
        dir: dir.to_path_buf(),
        key,
        master: data.master,
        questions,
        traps: data.traps,
        incidents: data.incidents,
        meta: source,
        texts,
    })
}

fn load_boss(dir: &Path, errors: &mut Vec<ContentError>) -> Option<Boss> {
    let meta: Option<Text<BossMeta>> = read_toml(dir, "meta.toml", errors);
    let texts = load_texts(dir, errors);
    let Text { source, data } = meta?;
    if data.id != folder_name(dir) {
        errors.push(ContentError::new(
            &source.path,
            source.key_line("id", &data.id),
            ErrorKind::Naming(format!(
                "boss id `{}` does not match its folder `{}`",
                data.id,
                folder_name(dir)
            )),
        ));
    }
    let mut seen = BTreeSet::new();
    for attack in &data.attacks {
        if !seen.insert(attack.id.as_str()) {
            errors.push(ContentError::new(
                &source.path,
                source.key_line("id", &attack.id),
                ErrorKind::Duplicate {
                    what: "attack",
                    id: attack.id.clone(),
                },
            ));
        }
    }
    let phase2 = questions(data.phase2, &source, true, errors);
    Some(Boss {
        dir: dir.to_path_buf(),
        id: data.id,
        atlas_id: data.atlas_id,
        island: data.island,
        requires: data.requires,
        requires_bosses: data.requires_bosses,
        attacks: data.attacks,
        phase2,
        meta: source,
        texts,
    })
}
