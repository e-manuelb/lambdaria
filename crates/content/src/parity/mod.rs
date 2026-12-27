//! The parity gate of `check-quiz`: the PT and EN texts of an item must show
//! the same program and the same log. A translation may rename, reword
//! strings and comments; it may not change the lines, numbers, operators or
//! structure, or an answer that is right in one language is wrong in the
//! other.
//!
//! It also warns about a name that the Portuguese lesson translates but a
//! Portuguese item still writes in English.
//!
//! Findings that already existed are recorded in
//! `lambdaria-quiz/checks/parity-baseline.toml`: a new finding, or one on
//! more lines than recorded, fails. Nothing here prints item text: only the
//! quiz file, the item id, the field, the kind and a line number.

pub mod scan;

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::path::Path;

use lambdaria_shared::content::{Lang, Track};
use serde::Deserialize;

use crate::check::Report;
use crate::error::{ContentError, ErrorKind};
use crate::lesson::{ContentTree, Master, is_present, toml_error};
use crate::quiz::{
    AttackFormat, Boss, IncidentText, Question, QuestionText, QuizMaster, QuizTree, Source,
    TrapText,
};
use scan::{log_numbers, scan};

/// Where the baseline lives, relative to the `lambdaria-quiz` root.
pub const PARITY_BASELINE: &str = "checks/parity-baseline.toml";

/// How the two texts differ.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    /// One side has more lines, or only one side has the block.
    Lines,
    Numbers,
    Operators,
    Structure,
    /// PT keeps a name the PT lesson translates.
    Identifier,
    /// The PT text quotes a name of the EN code that the PT code renames.
    Quoted,
}

// Book ch. 10 (traits): `Display` gives the word the baseline file uses.
impl fmt::Display for Kind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Kind::Lines => "lines",
            Kind::Numbers => "numbers",
            Kind::Operators => "operators",
            Kind::Structure => "structure",
            Kind::Identifier => "identifier",
            Kind::Quoted => "quoted",
        })
    }
}

/// What identifies a finding, in the report and in the baseline.
// Book ch. 5 (structs) and appendix C (derive): deriving `Ord` lets the key
// sort a `BTreeMap`, so two runs report in the same order.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
struct Key {
    /// `<track>/<island>/<master>` or `bosses/<id>`.
    folder: String,
    id: String,
    /// The track variant that holds the text; `None` for the originals.
    track: Option<Track>,
    /// `code`, `log` or `text`.
    field: &'static str,
    kind: Kind,
}

#[derive(Debug)]
struct Finding {
    /// The first line of the block that differs, from 1.
    line: usize,
    /// How many lines of the block differ.
    count: usize,
    file: std::path::PathBuf,
}

type Findings = BTreeMap<Key, Finding>;

/// The shortest name the identifier rule looks at.
const MIN_NAME: usize = 3;

/// Name in the EN lesson's code to the names the PT lesson writes instead.
type Renames = BTreeMap<String, BTreeSet<String>>;

/// The renames of each code language: a core lesson shows one program in
/// several, and translates `add` in its Python block but not in its Java one.
type Dictionary = BTreeMap<&'static str, Renames>;

/// The names a master's PT lesson translates.
fn renames(master: &Master) -> Dictionary {
    let blocks = |lang: Lang| {
        master
            .lessons
            .get(&lang)
            .and_then(|lesson| std::fs::read_to_string(&lesson.path).ok())
            .map(|text| fenced_blocks(&text))
            .unwrap_or_default()
    };
    renames_of(&blocks(Lang::Pt), &blocks(Lang::En))
}

/// The words that introduce a name of the lesson's own. Only such names
/// are held to the rule: the others are mostly words of a library or of a
/// file format (`name`, `module`, `import`), which nobody translates.
const DECLARERS: [&str; 11] = [
    "class",
    "record",
    "interface",
    "struct",
    "enum",
    "trait",
    "def",
    "fn",
    "fun",
    "func",
    "void",
];

/// A name is translated when an EN block and the PT block at the same place
/// write it differently and no PT block of that language writes it at all.
fn renames_of(pt: &[Block], en: &[Block]) -> Dictionary {
    let mut found = Dictionary::new();
    // Blocks are paired by position, which only means something when both
    // files have as many.
    if pt.len() != en.len() {
        return found;
    }
    let mut kept: BTreeMap<&str, BTreeSet<String>> = BTreeMap::new();
    let mut declared: BTreeSet<String> = BTreeSet::new();
    for (pt, en) in pt.iter().zip(en) {
        let lang = language(&pt.lang);
        let (pt, en) = (scan(&pt.code, lang), scan(&en.code, lang));
        kept.entry(lang)
            .or_default()
            .extend(pt.iter().flat_map(|line| line.names.clone()));
        // Book ch. 8 (slices): `windows(2)` walks every pair of neighbors.
        for pair in en.iter().flat_map(|line| line.names.windows(2)) {
            if DECLARERS.contains(&pair[0].as_str()) {
                declared.insert(pair[1].clone());
            }
        }
        if pt.len() != en.len() {
            continue;
        }
        for (pt, en) in pt.iter().zip(&en) {
            if pt.tokens != en.tokens || pt.names.len() != en.names.len() {
                continue;
            }
            for (pt, en) in pt.names.iter().zip(&en.names) {
                if pt != en {
                    found
                        .entry(lang)
                        .or_default()
                        .entry(en.clone())
                        .or_default()
                        .insert(pt.clone());
                }
            }
        }
    }
    for (lang, renames) in &mut found {
        renames.retain(|english, _| {
            declared.contains(english) && !kept.get(lang).is_some_and(|kept| kept.contains(english))
        });
    }
    found
}

/// One name for the ways a lesson or an item writes a code language.
fn language(tag: &str) -> &'static str {
    match tag {
        "java" => "java",
        "rust" => "rust",
        "python" => "python",
        "go" => "go",
        "kotlin" => "kotlin",
        "js" | "ts" | "javascript" | "typescript" | "js-ts" => "js-ts",
        "bash" | "sh" | "shell" => "shell",
        "yaml" | "yml" | "toml" | "ini" | "properties" => "config",
        "sql" => "sql",
        "c" | "cpp" | "c++" | "c-cpp" => "c-cpp",
        "cs" | "c#" | "csharp" => "csharp",
        "php" => "php",
        "rb" | "ruby" => "ruby",
        _ => "other",
    }
}

/// A fenced code block of a lesson file and the language after its fence.
struct Block {
    lang: String,
    code: String,
}

/// The fenced code blocks of a lesson file, in order.
fn fenced_blocks(markdown: &str) -> Vec<Block> {
    let mut blocks = Vec::new();
    let mut open: Option<Block> = None;
    for line in markdown.lines() {
        if let Some(info) = line.trim_start().strip_prefix("```") {
            match open.take() {
                Some(block) => blocks.push(block),
                None => {
                    let lang = info.split_whitespace().next().unwrap_or_default();
                    open = Some(Block {
                        lang: lang.to_string(),
                        code: String::new(),
                    });
                }
            }
        } else if let Some(block) = &mut open {
            block.code.push_str(line);
            block.code.push('\n');
        }
    }
    blocks
}

/// Collects the findings of one item's field.
struct Comparison<'a> {
    folder: &'a str,
    id: &'a str,
    track: Option<Track>,
    file: &'a Path,
    /// The language the item's code is read as: `other` when nobody says
    /// which it is.
    language: &'static str,
    renames: &'a Renames,
}

impl Comparison<'_> {
    fn add(&self, found: &mut Findings, field: &'static str, kind: Kind, line: usize) {
        let key = Key {
            folder: self.folder.to_string(),
            id: self.id.to_string(),
            track: self.track,
            field,
            kind,
        };
        // Book ch. 8 (hash maps): the entry API updates a finding that is
        // already there or inserts a new one with a single lookup.
        found
            .entry(key)
            .and_modify(|finding| finding.count += 1)
            .or_insert_with(|| Finding {
                line,
                count: 1,
                file: self.file.to_path_buf(),
            });
    }

    fn code(&self, found: &mut Findings, pt: Option<&str>, en: Option<&str>) {
        let (pt, en) = match (pt, en) {
            (Some(pt), Some(en)) => (
                scan(pt.trim_end(), self.language),
                scan(en.trim_end(), self.language),
            ),
            (None, None) => return,
            _ => return self.add(found, "code", Kind::Lines, 1),
        };
        if pt.len() != en.len() {
            // Past this point the lines no longer pair up.
            return self.add(found, "code", Kind::Lines, first_difference(&pt, &en));
        }
        for (index, (pt, en)) in pt.iter().zip(&en).enumerate() {
            let line = index + 1;
            if pt.numbers() != en.numbers() {
                self.add(found, "code", Kind::Numbers, line);
            } else if pt.prose || en.prose {
                continue;
            } else if pt.symbols() != en.symbols() {
                self.add(found, "code", Kind::Operators, line);
            } else if pt.tokens != en.tokens {
                self.add(found, "code", Kind::Structure, line);
            }
            // Short names (`c`, `id`) mean something else in each program.
            let english = pt.names.iter().any(|name| {
                name.len() >= MIN_NAME && self.renames.contains_key(name) && en.names.contains(name)
            });
            if english {
                self.add(found, "code", Kind::Identifier, line);
            }
        }
    }

    /// The names between backticks in the PT `q`, options, `hint` and `why`
    /// must be names the PT program has. One that only the EN program has
    /// was left untranslated: the player cannot find it, or finds the answer
    /// by it.
    fn quoted(&self, found: &mut Findings, texts: &[&str], pt: &str, en: &str) {
        // Every word of the PT code, strings and comments included, so that
        // a name it mentions anywhere is never held against the text.
        let kept: BTreeSet<&str> = words(pt).collect();
        let english: BTreeSet<String> = scan(en, self.language)
            .into_iter()
            .flat_map(|line| line.names)
            .collect();
        for (index, text) in texts.iter().enumerate() {
            // Splitting on the backtick, the odd pieces are the quoted ones.
            let stale = text
                .split('`')
                .skip(1)
                .step_by(2)
                .flat_map(words)
                .any(|word| {
                    word.len() >= MIN_NAME && english.contains(word) && !kept.contains(word)
                });
            if stale {
                self.add(found, "text", Kind::Quoted, index + 1);
            }
        }
    }

    fn log(&self, found: &mut Findings, pt: &str, en: &str) {
        let (pt, en) = (log_numbers(pt.trim_end()), log_numbers(en.trim_end()));
        if pt.len() != en.len() {
            let line = first_difference(&pt, &en);
            return self.add(found, "log", Kind::Lines, line);
        }
        for (index, (pt, en)) in pt.iter().zip(&en).enumerate() {
            if pt != en {
                self.add(found, "log", Kind::Numbers, index + 1);
            }
        }
    }
}

/// The words of a text that could be names.
// Book ch. 10 (lifetimes): the words borrow from `text`, so no copy is made.
fn words(text: &str) -> impl Iterator<Item = &str> {
    text.split(|c: char| !(c.is_alphanumeric() || c == '_'))
        .filter(|word| !word.is_empty())
}

/// The first line, from 1, where two blocks of different length part.
// Book ch. 10 (generics): one function for code lines and log lines; the
// `PartialEq` bound is all it needs from them.
fn first_difference<T: PartialEq>(one: &[T], other: &[T]) -> usize {
    one.iter()
        .zip(other)
        .position(|(one, other)| one != other)
        .unwrap_or_else(|| one.len().min(other.len()))
        + 1
}

/// The PT and EN entries of one map of texts, for the keys both have: a
/// missing translation is another check's error.
fn pairs<'a, T>(
    pt: &'a BTreeMap<String, T>,
    en: &'a BTreeMap<String, T>,
) -> impl Iterator<Item = (&'a str, &'a T, &'a T)> {
    pt.iter()
        .filter_map(|(id, pt)| en.get(id).map(|en| (id.as_str(), pt, en)))
}

/// Compares an item's original texts, then each track variant both have.
// Book ch. 13 (closures): `compare` is what differs between questions, traps
// and incidents; the walk over the variants is written once.
fn each_variant<T: crate::quiz::TrackText>(
    pt: &T,
    en: &T,
    mut compare: impl FnMut(Option<Track>, &T, &T),
) {
    compare(None, pt, en);
    for (track, pt) in pt.variants() {
        if let Some(en) = en.variants().get(track) {
            compare(Some(*track), pt, en);
        }
    }
}

struct Folder<'a> {
    name: &'a str,
    pt: &'a Source,
    renames: Dictionary,
    /// The language of an original item's code: the folder's track, and
    /// Java for the core.
    language: &'static str,
    /// A core folder: an original that declares no language may be in any,
    /// whatever `language` says for its renames.
    core: bool,
    /// The originals whose `meta.toml` names another language.
    item_languages: BTreeMap<&'a str, &'static str>,
    /// For items that name no renames of their language.
    none: Renames,
}

impl Folder<'_> {
    fn comparison<'a>(&'a self, id: &'a str, track: Option<Track>) -> Comparison<'a> {
        // Book ch. 6 (`Option`): the variant's track decides first, then what
        // the item declares, then the folder.
        let declared = track
            .map(|track| language(track.id()))
            .or_else(|| self.item_languages.get(id).copied());
        let language = declared.unwrap_or(self.language);
        let read_as = match declared {
            None if self.core => "other",
            _ => language,
        };
        Comparison {
            folder: self.name,
            id,
            track,
            file: &self.pt.path,
            language: read_as,
            renames: self.renames.get(language).unwrap_or(&self.none),
        }
    }

    fn questions(
        &self,
        found: &mut Findings,
        pt: &BTreeMap<String, QuestionText>,
        en: &BTreeMap<String, QuestionText>,
    ) {
        for (id, pt, en) in pairs(pt, en) {
            each_variant(pt, en, |track, pt, en| {
                let comparison = self.comparison(id, track);
                comparison.code(found, pt.code.as_deref(), en.code.as_deref());
                if let (Some(code), Some(english)) = (&pt.code, &en.code) {
                    let mut texts: Vec<&str> = vec![pt.q.as_deref().unwrap_or_default()];
                    texts.extend(pt.options.iter().map(String::as_str));
                    texts.push(&pt.why);
                    comparison.quoted(found, &texts, code, english);
                }
            });
        }
    }

    fn traps(
        &self,
        found: &mut Findings,
        pt: &BTreeMap<String, TrapText>,
        en: &BTreeMap<String, TrapText>,
    ) {
        for (id, pt, en) in pairs(pt, en) {
            each_variant(pt, en, |track, pt, en| {
                let comparison = self.comparison(id, track);
                comparison.code(found, Some(&pt.code), Some(&en.code));
                comparison.quoted(found, &[&pt.hint, &pt.why], &pt.code, &en.code);
            });
        }
    }

    fn incidents(
        &self,
        found: &mut Findings,
        pt: &BTreeMap<String, IncidentText>,
        en: &BTreeMap<String, IncidentText>,
    ) {
        for (id, pt, en) in pairs(pt, en) {
            each_variant(pt, en, |track, pt, en| {
                self.comparison(id, track).log(found, &pt.log, &en.log);
            });
        }
    }
}

/// The languages that questions declare for their own code.
fn declared_languages(questions: &[Question]) -> BTreeMap<&str, &'static str> {
    questions
        .iter()
        .filter_map(|question| {
            let tag = question.lang.as_deref()?;
            Some((question.id.as_str(), language(tag)))
        })
        .collect()
}

/// The code language of a master's originals, from its track folder.
fn folder_language(key: &str) -> &'static str {
    match key.split_once('/') {
        Some(("core", _)) | None => "java",
        Some((track, _)) => language(track),
    }
}

fn is_core(key: &str) -> bool {
    key.split('/').next() == Some("core")
}

fn master_findings(master: Option<&Master>, quiz: &QuizMaster, found: &mut Findings) {
    let (Some(pt), Some(en)) = (quiz.texts.get(&Lang::Pt), quiz.texts.get(&Lang::En)) else {
        return;
    };
    let folder = Folder {
        name: &quiz.key,
        pt: &pt.source,
        renames: master.map(renames).unwrap_or_default(),
        language: folder_language(&quiz.key),
        core: is_core(&quiz.key),
        item_languages: declared_languages(&quiz.questions),
        none: Renames::new(),
    };
    folder.questions(found, &pt.data.questions, &en.data.questions);
    folder.traps(found, &pt.data.traps, &en.data.traps);
    folder.incidents(found, &pt.data.incidents, &en.data.incidents);
}

fn boss_findings(boss: &Boss, found: &mut Findings) {
    let (Some(pt), Some(en)) = (boss.texts.get(&Lang::Pt), boss.texts.get(&Lang::En)) else {
        return;
    };
    let name = format!("bosses/{}", boss.id);
    // A boss has no lesson of its own, so no names to hold it to.
    let folder = Folder {
        name: &name,
        pt: &pt.source,
        renames: Dictionary::new(),
        language: folder_language(&boss.island),
        core: is_core(&boss.island),
        item_languages: declared_languages(&boss.phase2),
        none: Renames::new(),
    };
    folder.questions(found, &pt.data.phase2, &en.data.phase2);
    // A ticket is prose; a stack trace and a log are not.
    for attack in &boss.attacks {
        if attack.format == AttackFormat::Ticket {
            continue;
        }
        let id = attack.id.as_str();
        if let (Some(pt), Some(en)) = (pt.data.attacks.get(id), en.data.attacks.get(id)) {
            folder.comparison(id, None).log(found, &pt.text, &en.text);
        }
    }
}

fn findings(content: &ContentTree, quiz: &QuizTree) -> Findings {
    let mut lessons: BTreeMap<String, &Master> = BTreeMap::new();
    for island in content.tracks.iter().flat_map(|track| &track.islands) {
        for master in &island.masters {
            lessons.insert(format!("{}/{}", island.key(), master.folder()), master);
        }
    }
    let mut found = Findings::new();
    for quiz_master in &quiz.masters {
        master_findings(
            lessons.get(&quiz_master.key).copied(),
            quiz_master,
            &mut found,
        );
    }
    for boss in &quiz.bosses {
        boss_findings(boss, &mut found);
    }
    found
}

/// One known finding: the most lines it may have.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Entry {
    folder: String,
    id: String,
    /// Absent for the originals.
    #[serde(default)]
    track: Option<Track>,
    field: String,
    kind: Kind,
    lines: usize,
}

/// The same identity as `Key`, borrowed, to look entries up.
type Id<'a> = (&'a str, &'a str, Option<Track>, &'a str, Kind);

impl Entry {
    fn id(&self) -> Id<'_> {
        (&self.folder, &self.id, self.track, &self.field, self.kind)
    }
}

impl Key {
    fn id(&self) -> Id<'_> {
        (&self.folder, &self.id, self.track, self.field, self.kind)
    }
}

#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
struct BaselineFile {
    #[serde(default)]
    items: Vec<Entry>,
}

/// Reads the baseline; `None` when the quiz has no such file.
// Book ch. 9 (error handling): `Result<Option<_>, _>` keeps the three cases
// apart: a baseline, no file at all, and a file that cannot be used.
fn load(quiz_dir: &Path) -> Result<Option<BaselineFile>, ContentError> {
    let path = quiz_dir.join(PARITY_BASELINE);
    if !is_present(&path) {
        return Ok(None);
    }
    let text = std::fs::read_to_string(&path)
        .map_err(|err| ContentError::new(&path, None, ErrorKind::Io(err.to_string())))?;
    toml::from_str(&text)
        .map(Some)
        .map_err(|err| toml_error(&path, &text, 1, &err))
}

fn part(track: Option<Track>, field: &str) -> String {
    match track {
        Some(track) => format!("{} variant, {field}", track.id()),
        None => field.to_string(),
    }
}

/// The gate: every finding must be in the baseline and on no more lines
/// than recorded, and every baseline entry must still be needed.
pub fn check(content: &ContentTree, quiz: &QuizTree) -> Report {
    let mut report = Report::default();
    let path = quiz.root.join(PARITY_BASELINE);
    let baseline = match load(&quiz.root) {
        Ok(baseline) => baseline.unwrap_or_default(),
        Err(error) => {
            report.errors.push(error);
            return report;
        }
    };
    let mut allowed = BTreeMap::new();
    for entry in &baseline.items {
        if allowed.insert(entry.id(), entry.lines).is_some() {
            report.error(
                &path,
                None,
                ErrorKind::Duplicate {
                    what: "parity baseline entry",
                    id: format!(
                        "{}/{} {} {}",
                        entry.folder,
                        entry.id,
                        part(entry.track, &entry.field),
                        entry.kind
                    ),
                },
            );
        }
    }
    let found = findings(content, quiz);
    for (key, finding) in &found {
        let what = format!(
            "PT and EN differ: item {} ({}), {}, {} {}",
            key.id,
            part(key.track, key.field),
            key.kind,
            // A `text` finding counts the field (q, options, why), not a
            // line of code.
            if key.field == "text" {
                "text field"
            } else {
                "block line"
            },
            finding.line
        );
        // A name kept in English is too often a library's or a word
        // Portuguese also uses to fail a build on: it is a warning.
        if key.kind == Kind::Identifier {
            report.warning(&finding.file, None, ErrorKind::Structure(what));
            continue;
        }
        // `remove` leaves in `allowed` only the entries nobody needed.
        match allowed.remove(&key.id()) {
            None => report.error(&finding.file, None, ErrorKind::Structure(what)),
            Some(limit) if finding.count > limit => report.error(
                &finding.file,
                None,
                ErrorKind::Structure(format!(
                    "{what}; {} lines differ, the baseline allows {limit}",
                    finding.count
                )),
            ),
            Some(limit) if finding.count < limit => report.warning(
                &path,
                None,
                ErrorKind::Structure(format!("{what}; its baseline value {limit} can be lowered")),
            ),
            Some(_) => {}
        }
    }
    for (folder, id, track, field, kind) in allowed.into_keys() {
        report.error(
            &path,
            None,
            ErrorKind::Structure(format!(
                "stale parity baseline entry: {folder} {id} ({}) {kind} is no longer found; remove it",
                part(track, field)
            )),
        );
    }
    report
}

/// `check-quiz --write-parity-baseline`. With no file yet, records every
/// finding. With a file, it only removes entries and lowers values. Returns
/// the number of entries written.
pub fn write_baseline(content: &ContentTree, quiz: &QuizTree) -> Result<usize, ContentError> {
    let old = load(&quiz.root)?;
    let found = findings(content, quiz);
    let mut text = HEADER.to_string();
    let mut written = 0;
    for (key, finding) in found.iter().filter(|(key, _)| key.kind != Kind::Identifier) {
        let lines = match &old {
            None => finding.count,
            // A repeated entry keeps its lowest value: never raise one.
            Some(old) => match old
                .items
                .iter()
                .filter(|entry| entry.id() == key.id())
                .map(|entry| entry.lines)
                .min()
            {
                Some(limit) => finding.count.min(limit),
                None => continue,
            },
        };
        let track = key
            .track
            .map_or_else(String::new, |track| format!("track = \"{}\"\n", track.id()));
        text.push_str(&format!(
            "\n[[items]]\nfolder = \"{}\"\nid = \"{}\"\n{track}field = \"{}\"\nkind = \"{}\"\nlines = {lines}\n",
            key.folder, key.id, key.field, key.kind,
        ));
        written += 1;
    }
    let path = quiz.root.join(PARITY_BASELINE);
    let io_error =
        |err: std::io::Error| ContentError::new(&path, None, ErrorKind::Io(err.to_string()));
    std::fs::create_dir_all(quiz.root.join("checks")).map_err(io_error)?;
    std::fs::write(&path, text).map_err(io_error)?;
    Ok(written)
}

const HEADER: &str = "\
# Quiz items whose PT and EN code or log already differed when the parity
# check started. One entry per item, variant, field and kind of difference,
# with the number of lines that differ. `check-quiz` fails on a new one and
# on one that got worse. The writer only lowers values and removes entries
# once this file exists; review any change made to it by hand.
#
# Written by `lambdaria-content check-quiz --write-parity-baseline`.
";

// Book ch. 11 (unit tests): the guards of the rename dictionary are private,
// so they are pinned here.
#[cfg(test)]
mod tests {
    use super::*;

    fn block(lang: &str, code: &str) -> Block {
        Block {
            lang: lang.to_string(),
            code: code.to_string(),
        }
    }

    /// Whether the dictionary of one PT and EN block renames `english`.
    fn renamed(lang: &str, pt: &str, en: &str, english: &str) -> bool {
        renames_of(&[block(lang, pt)], &[block(lang, en)])
            .get(language(lang))
            .is_some_and(|renames| renames.contains_key(english))
    }

    #[test]
    fn only_a_declared_name_that_pt_never_keeps_is_a_rename() {
        assert!(renamed(
            "java",
            "void contar() {}",
            "void count() {}",
            "count"
        ));
        // Nothing declares it: it may be a library's word.
        assert!(!renamed("java", "contar();", "count();", "count"));
        // A PT block writes the English name too.
        assert!(!renamed(
            "java",
            "void contar() {}\ncount();",
            "void count() {}\ncount();",
            "count"
        ));
    }

    #[test]
    fn blocks_that_do_not_pair_give_no_renames() {
        let pt = [block("java", "void contar() {}")];
        let en = [block("java", "void count() {}"), block("java", "x();")];
        assert!(renames_of(&pt, &en).is_empty());
    }

    #[test]
    fn a_rename_belongs_to_the_language_that_made_it() {
        let found = renames_of(
            &[block("python", "def contar(): pass")],
            &[block("python", "def count(): pass")],
        );
        assert!(found.contains_key("python") && !found.contains_key("java"));
    }

    #[test]
    fn a_track_variant_is_held_to_the_renames_of_its_track() {
        let source = Source {
            path: "f".into(),
            text: String::new(),
        };
        let renames = |name: &str| Renames::from([(name.to_string(), BTreeSet::new())]);
        let folder = Folder {
            name: "f",
            pt: &source,
            renames: Dictionary::from([("java", renames("qqq")), ("python", renames("zzz"))]),
            language: "java",
            core: true,
            item_languages: BTreeMap::new(),
            none: Renames::new(),
        };
        let original = folder.comparison("i", None);
        let variant = folder.comparison("i", Some(Track::Python));
        assert!(original.renames.contains_key("qqq"));
        assert!(variant.renames.contains_key("zzz"));
        // A core original that declares nothing is in no known language.
        assert_eq!((original.language, variant.language), ("other", "python"));
    }

    fn kinds(english: &str, portuguese: &str, pt: &str, en: &str, quote: &str) -> Vec<Kind> {
        let renames = Renames::from([(
            english.to_string(),
            BTreeSet::from([portuguese.to_string()]),
        )]);
        let comparison = Comparison {
            folder: "f",
            id: "i",
            track: None,
            file: Path::new("f"),
            language: "java",
            renames: &renames,
        };
        let mut found = Findings::new();
        comparison.code(&mut found, Some(pt), Some(en));
        comparison.quoted(&mut found, &[quote], pt, en);
        found.into_keys().map(|key| key.kind).collect()
    }

    #[test]
    fn names_shorter_than_three_letters_are_left_alone() {
        assert_eq!(
            kinds("qqq", "zzz", "qqq();", "qqq();", "."),
            [Kind::Identifier]
        );
        assert_eq!(kinds("qq", "zz", "qq();", "qq();", "."), []);
        assert_eq!(kinds("-", "-", "zzz();", "qqq();", "`qqq`"), [Kind::Quoted]);
        assert_eq!(kinds("-", "-", "zz();", "qq();", "`qq`"), []);
    }
}
