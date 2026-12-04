//! The assessment half of the content (the private `lambdaria-quiz`
//! repository): its types and the parser that loads a whole tree. The
//! format is described in `docs/content-format.md` and ADR 015.
//!
//! This half holds the answers, so errors about it name files, ids and
//! counts, never question text: the quiz CI logs must not leak it.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::path::{Path, PathBuf};

use lambdaria_shared::content::{InvalidId, Lang, MasterId, QuestionId, Track, is_kebab_case};
use serde::Deserialize;
use serde::de::DeserializeOwned;

use crate::error::{ContentError, ErrorKind};
use crate::lesson::{
    PanelContent, folder_name, kebab_id, kebab_ids, read_file, subdirs, toml_error,
};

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
        // Book ch. 18 (patterns): `|` lets one arm match two variants, and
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
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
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
}

/// An incident's neutral data: its slot and the right option index.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Incident {
    #[serde(deserialize_with = "kebab_id")]
    pub slot: String,
    pub answer: u8,
}

/// A technique id, such as `"set-timeouts"`. Always kebab-case.
// Book ch. 5 (structs): the same newtype pattern as `MasterId` in
// `shared`. It lives here, not in `shared`, because only the content tools
// need it in C0.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Deserialize)]
#[serde(try_from = "String")]
pub struct TechniqueId(String);

impl TechniqueId {
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl TryFrom<String> for TechniqueId {
    type Error = InvalidId;

    fn try_from(id: String) -> Result<TechniqueId, InvalidId> {
        if is_kebab_case(&id) {
            Ok(TechniqueId(id))
        } else {
            Err(InvalidId(id))
        }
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
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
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
}

#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(rename_all = "lowercase")]
enum RawKind {
    Choice,
    Bug,
    Complete,
}

impl RawQuestion {
    fn into_question(self) -> Result<Question, String> {
        // Book ch. 18 (patterns): matching on a tuple checks the type and
        // which of `answer` and `line` are set, all in one place. The match
        // guard `if line >= 1` adds a condition the pattern cannot express.
        let kind = match (self.kind, self.answer, self.line) {
            (RawKind::Choice, Some(answer), None) => QuestionKind::Choice { answer },
            (RawKind::Complete, Some(answer), None) => QuestionKind::Complete { answer },
            (RawKind::Bug, None, Some(line)) if line >= 1 => QuestionKind::Bug { line },
            (RawKind::Bug, ..) => {
                return Err(format!(
                    "`{}`: a `bug` question has `line` (from 1) and no `answer`",
                    self.id
                ));
            }
            (RawKind::Choice | RawKind::Complete, ..) => {
                return Err(format!(
                    "`{}`: a `choice` or `complete` question has `answer` and no `line`",
                    self.id
                ));
            }
        };
        Ok(Question {
            id: self.id,
            chapter: self.chapter,
            kind,
            tag: self.tag,
            lang: self.lang,
            nature: self.nature,
        })
    }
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
    for dir in subdirs(root, &mut errors) {
        let name = folder_name(&dir);
        match name.as_str() {
            "bosses" => {
                for boss in subdirs(&dir, &mut errors) {
                    bosses.extend(load_boss(&boss, &mut errors));
                }
            }
            // The one-shot Atlas snapshot (ADR 016) and the check baselines
            // (ADR 017), which `check-quiz` reads on its own.
            "import" | "checks" => {}
            _ if Track::from_id(&name).is_some() => {
                for island in subdirs(&dir, &mut errors) {
                    for master in subdirs(&island, &mut errors) {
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
                    "`{name}` is not a track id, `bosses`, `checks` or `import`"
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
    if !path.exists() {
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
        if (lang == Lang::Pt || dir.join(name).exists())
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
    for trap in data.traps.iter().filter(|trap| trap.line == 0) {
        errors.push(ContentError::new(
            &source.path,
            source.key_line("slot", &trap.slot),
            ErrorKind::Format(format!("trap `{}`: `line` starts at 1", trap.slot)),
        ));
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
