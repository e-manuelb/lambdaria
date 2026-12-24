//! The copy gate of `check-quiz`: an assessment item must ask the player to
//! use what the lesson taught, not to recognise a sentence or a program of
//! the lesson.
//!
//! Every question, trap, incident and boss item is compared with the lessons
//! it assesses, in the same language and as the same track sees them. A
//! master's items are compared with its own lesson; a boss's, with the
//! lessons it requires.
//!
//! Findings that already existed are recorded in
//! `lambdaria-quiz/checks/copy-baseline.toml`: a new finding, or one that got
//! worse, fails. A finding that is not in it, and that holds only because of
//! lines rustc words the same way in any report, is not one. Nothing here prints item text: only the quiz file, the item
//! id, the field, the lesson line and a percentage.

pub mod measure;

use std::borrow::Cow;
use std::collections::BTreeMap;
use std::fmt;
use std::path::{Path, PathBuf};

use lambdaria_shared::content::{Lang, Track};
use serde::Deserialize;

use crate::check::Report;
use crate::cross::track_suffix;
use crate::error::{ContentError, ErrorKind};
use crate::lesson::{
    Chapter, ContentTree, FlowStep, Lesson, Master, Panel, PanelContent, toml_error,
};
use crate::quiz::{
    Boss, Question, QuestionKind, QuestionText, QuizMaster, QuizTree, TrackText, checked_tracks,
};
use measure::{
    CODE_PERCENT, Lines, code_similarity, program_tokens, tokenize, without_compiler_lines, words,
};

/// Where the baseline lives, relative to the `lambdaria-quiz` root.
pub const COPY_BASELINE: &str = "checks/copy-baseline.toml";

/// What was compared.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    Code,
    Text,
}

// Book ch. 10 (traits): `Display` gives the word the baseline file uses.
impl fmt::Display for Kind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Kind::Code => "code",
            Kind::Text => "text",
        })
    }
}

/// What identifies a finding, in the report and in the baseline.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
struct Key {
    /// The item's folder in the quiz: `<track>/<island>/<master>` or
    /// `bosses/<id>`.
    folder: String,
    id: String,
    lang: Lang,
    kind: Kind,
    /// The track variant that holds the text; `None` for the originals,
    /// which several track views may show.
    track: Option<Track>,
    /// Where in the item, such as `code`, `why` or `option-2`.
    field: String,
}

/// A place in a lesson file.
#[derive(Debug, Clone)]
struct Place {
    path: PathBuf,
    line: usize,
}

/// The worst copy found for one key.
#[derive(Debug, Clone)]
struct Finding {
    percent: usize,
    /// The track whose view shows it; Java's view is the originals.
    track: Track,
    lesson: Place,
    /// The quiz file that holds the item's text.
    quiz_file: PathBuf,
}

type Findings = BTreeMap<Key, Finding>;

/// What a player of one track reads in the lessons, in one language.
#[derive(Debug, Default)]
struct Corpus {
    /// Each program as tokens, with the place of each token.
    programs: Vec<(Vec<String>, Vec<Place>)>,
    lines: Lines,
    /// The place of each line of `lines`, by its number.
    places: Vec<Place>,
    /// Each code block, and each output, as one long line, which only a `log` is compared
    /// with: a block pasted as a log is a copy however short its lines are.
    blocks: Lines,
    block_places: Vec<Place>,
    /// Compare logs and blocks without the standard compiler lines.
    skip_compiler_lines: bool,
}

impl Corpus {
    fn text(&mut self, path: &Path, line: usize, text: &str) {
        let words = words(text);
        if words.is_empty() {
            return;
        }
        self.lines.push(words);
        self.places.push(Place {
            path: path.to_path_buf(),
            line,
        });
    }

    fn add_lesson(&mut self, lesson: &Lesson, track: Track) {
        for chapter in &lesson.chapters {
            self.add_chapter(&lesson.path, chapter.for_track(track), track);
        }
    }

    fn add_chapter(&mut self, path: &Path, chapter: &Chapter, track: Track) {
        self.text(path, chapter.line, &chapter.title);
        for bullet in &chapter.summary {
            self.text(path, chapter.line, bullet);
        }
        for file in &chapter.files {
            if let Some(block) = file.block_for(Some(track)) {
                // The code starts on the line after the opening fence.
                let first = block.line + 1;
                if block.lang == "md" {
                    for (offset, text) in block.code.lines().enumerate() {
                        self.text(path, first + offset, text);
                    }
                } else {
                    self.add_program(path, first, &block.code, &block.lang);
                }
                self.add_block(path, first, &block.code);
                // Book ch. 6 (`Option`): only some blocks show an output.
                if let Some(output) = &block.output {
                    self.add_block(path, block.line, output);
                }
                for text in block.output.iter().flat_map(|output| output.lines()) {
                    self.text(path, block.line, text);
                }
                for (number, note) in &block.notes {
                    let line = block.note_lines.get(number).copied();
                    self.text(path, line.unwrap_or(block.line), note);
                }
            }
            for panel in &file.panels {
                self.add_panel(path, panel);
            }
        }
    }

    /// A log, or a block that logs are compared with, as this corpus reads it.
    // Book ch. 15 (smart pointers): `Cow` is either borrowed or owned, so
    // only a filtered text needs a new string.
    fn read<'a>(&self, text: &'a str) -> Cow<'a, str> {
        if self.skip_compiler_lines {
            Cow::Owned(without_compiler_lines(text))
        } else {
            Cow::Borrowed(text)
        }
    }

    fn add_block(&mut self, path: &Path, first: usize, code: &str) {
        self.blocks.push(words(&self.read(code)));
        self.block_places.push(Place {
            path: path.to_path_buf(),
            line: first,
        });
    }

    fn add_program(&mut self, path: &Path, first: usize, code: &str, lang: &str) {
        let (mut tokens, mut places) = (Vec::new(), Vec::new());
        for (offset, (found, comments)) in tokenize(code, lang).into_iter().enumerate() {
            let place = Place {
                path: path.to_path_buf(),
                line: first + offset,
            };
            // Book ch. 8 (collections): `resize` repeats the place once per
            // token of the line, so both vectors stay the same length.
            tokens.extend(found);
            places.resize(tokens.len(), place);
            for comment in comments {
                self.text(path, first + offset, comment);
            }
        }
        self.programs.push((tokens, places));
    }

    fn add_panel(&mut self, path: &Path, panel: &Panel) {
        let mut texts: Vec<&str> = Vec::new();
        texts.extend(panel.title.as_deref());
        texts.extend(panel.caption.as_deref());
        // Book ch. 6 (`match`): every kind of panel has to be listed, so a
        // new kind cannot slip past the gate unread.
        match &panel.content {
            PanelContent::Text { lines } => texts.extend(lines.iter().map(String::as_str)),
            PanelContent::List { items } => texts.extend(items.iter().map(String::as_str)),
            PanelContent::Flow { steps } => {
                for step in steps {
                    match step {
                        FlowStep::One(step) => texts.push(step),
                        FlowStep::Parallel(steps) => {
                            texts.extend(steps.iter().map(String::as_str));
                        }
                    }
                }
            }
            PanelContent::Table { header, rows } => {
                texts.extend(header.iter().map(String::as_str));
                texts.extend(rows.iter().flatten().map(String::as_str));
            }
            PanelContent::Bars { items, .. } => {
                for bar in items {
                    texts.push(&bar.label);
                    texts.extend(bar.text.as_deref());
                }
            }
        }
        for text in texts {
            self.text(path, panel.line, text);
        }
    }
}

/// One item as one track reads it in one language.
struct Item<'a> {
    id: &'a str,
    /// The track, when the text shown is its variant.
    variant: Option<Track>,
    /// The language of the item's code, also of code quoted in its prose.
    code_lang: &'a str,
    code: Option<String>,
    /// The prose fields, each with its name and compared on its own.
    texts: Vec<(String, &'a str)>,
}

/// Who is being compared: the fields of a `Key` and of a `Finding` that all
/// items of one pass share.
struct Pass<'a> {
    folder: &'a str,
    lang: Lang,
    track: Track,
    quiz_file: &'a Path,
    corpus: &'a Corpus,
}

impl Pass<'_> {
    fn compare(&self, item: &Item, findings: &mut Findings) {
        if let Some(code) = &item.code {
            let tokens = program_tokens(code, item.code_lang);
            for (program, places) in &self.corpus.programs {
                if let Some((percent, end)) = code_similarity(&tokens, program) {
                    // `end` is the last token of the match; its start is
                    // about one item length before it.
                    let start = end.saturating_sub(tokens.len() - 1);
                    let place = &places[start];
                    self.record(item, Kind::Code, "code", percent, place, findings);
                }
            }
        }
        for (field, text) in &item.texts {
            let text = if field == "log" {
                self.corpus.read(text)
            } else {
                Cow::Borrowed(*text)
            };
            // A log is a list of lines. Every other field is one piece of
            // prose, so wrapping a sentence over two lines hides nothing.
            let parts: Vec<&str> = if field == "log" {
                text.lines().collect()
            } else {
                vec![text.as_ref()]
            };
            for part in parts {
                if let Some((percent, line)) =
                    self.corpus.lines.copied(&words(part), field != "log")
                {
                    let place = &self.corpus.places[line];
                    self.record(item, Kind::Text, field, percent, place, findings);
                }
            }
            // The whole log against each block. Like a line of it, it needs
            // the long run: a short error message proves no copy.
            if field == "log"
                && let Some((percent, block)) = self.corpus.blocks.copied(&words(&text), false)
            {
                let place = &self.corpus.block_places[block];
                self.record(item, Kind::Text, field, percent, place, findings);
            }
            // A whole lesson program quoted in a prompt (`q`, or a boss
            // attack's `text`) or in an option.
            if field == "q" || field == "text" || field.starts_with("option-") {
                self.compare_quoted(item, field, &text, findings);
            }
        }
    }

    fn compare_quoted(&self, item: &Item, field: &str, text: &str, findings: &mut Findings) {
        // Markdown: a fence line is not code, and a backtick around code must
        // not be read as the start of a string. Some languages do use
        // backticks, so both readings are compared and the higher one stays.
        let unfenced: Vec<&str> = text
            .lines()
            .filter(|line| !line.trim_start().starts_with("```"))
            .collect();
        let unfenced = unfenced.join("\n");
        let mut readings = vec![unfenced.replace('`', " ")];
        if unfenced.contains('`') {
            readings.push(unfenced);
        }
        for reading in readings {
            let tokens = program_tokens(&reading, item.code_lang);
            for (program, places) in &self.corpus.programs {
                // The arguments are swapped on purpose: how much of the
                // program is inside the field, not the other way round.
                // A text this much shorter than a program cannot hold it;
                // most fields are, so this saves most of the work.
                if tokens.len() * 100 >= CODE_PERCENT * program.len()
                    && let Some((percent, _)) = code_similarity(program, &tokens)
                {
                    self.record(item, Kind::Code, field, percent, &places[0], findings);
                }
            }
        }
    }

    /// Keeps the highest percentage seen for each key.
    fn record(
        &self,
        item: &Item,
        kind: Kind,
        field: &str,
        percent: usize,
        lesson: &Place,
        found: &mut Findings,
    ) {
        let key = Key {
            folder: self.folder.to_string(),
            id: item.id.to_string(),
            lang: self.lang,
            kind,
            track: item.variant,
            field: field.to_string(),
        };
        let finding = Finding {
            percent,
            track: self.track,
            lesson: lesson.clone(),
            quiz_file: self.quiz_file.to_path_buf(),
        };
        // Book ch. 8 (the entry API): one lookup both inserts and updates.
        let kept = found.entry(key).or_insert_with(|| finding.clone());
        if percent > kept.percent {
            *kept = finding;
        }
    }
}

/// The code language of an item that does not name one. A language track's
/// view uses that language. The originals' view (Java's) uses the language of
/// the item's folder: `python/...` is written in Python, `core` in Java.
// Book ch. 4 (slices): `split` hands back pieces borrowed from `folder`.
fn default_lang(folder: &str, view: Track) -> &str {
    // `Core` is the view without a track (`checked_tracks`): the originals too.
    if !matches!(view, Track::Java | Track::Core) {
        return view.id();
    }
    match folder.split('/').next() {
        Some("core") | None => Track::Java.id(),
        Some(home) => home,
    }
}

/// The prose fields every list of options has.
fn options(options: &[String]) -> impl Iterator<Item = (String, &str)> {
    options
        .iter()
        .enumerate()
        .map(|(index, option)| (format!("option-{index}"), option.as_str()))
}

/// A question as a `track` player reads it. In a "complete the gap" item the
/// right option is put into the gap: what counts is the program the player
/// ends up with. `home` is the folder that gives the default language.
fn question_item<'a>(
    question: &'a Question,
    text: &'a QuestionText,
    home: &'a str,
    track: Track,
) -> Item<'a> {
    let (kind, _, lang) = question.for_track(track);
    let variant = text.variants.contains_key(&track).then_some(track);
    let text = text.for_track(track);
    let code = text.code.as_ref().map(|code| {
        let gap_filler = match kind {
            QuestionKind::Complete { answer } => text.options.get(usize::from(answer)),
            QuestionKind::Choice { .. } | QuestionKind::Bug { .. } => None,
        };
        match gap_filler {
            Some(option) => fill_gap(code, option),
            None => code.clone(),
        }
    });
    let mut texts: Vec<(String, &str)> = Vec::new();
    texts.extend(text.q.as_deref().map(|q| ("q".to_string(), q)));
    texts.extend(options(&text.options));
    texts.push(("why".to_string(), &text.why));
    Item {
        id: question.id.as_str(),
        variant,
        code_lang: lang.unwrap_or_else(|| default_lang(home, track)),
        code,
        texts,
    }
}

/// Puts `option` where the code has `___` (three underscores or more).
fn fill_gap(code: &str, option: &str) -> String {
    match code.find("___") {
        Some(start) => {
            let after = code[start..].trim_start_matches('_');
            format!("{}{option}{after}", &code[..start])
        }
        None => code.to_string(),
    }
}

fn master_findings(
    master: &Master,
    quiz: &QuizMaster,
    skip_compiler_lines: bool,
    findings: &mut Findings,
) {
    for (&lang, text) in &quiz.texts {
        // Only the same language: an untranslated lesson has nothing to
        // copy from.
        let Some(lesson) = master.lessons.get(&lang) else {
            continue;
        };
        for track in checked_tracks(master, quiz) {
            let mut corpus = Corpus {
                skip_compiler_lines,
                ..Corpus::default()
            };
            corpus.add_lesson(lesson, track);
            let pass = Pass {
                folder: &quiz.key,
                lang,
                track,
                quiz_file: &text.source.path,
                corpus: &corpus,
            };
            for question in &quiz.questions {
                // A chapter variant asks its own track's questions only.
                let asked = question.chapter.is_none_or(|index| {
                    master
                        .meta
                        .chapters
                        .iter()
                        .find(|chapter| chapter.index == index)
                        .is_none_or(|chapter| question.asked_on(chapter, track))
                });
                if let Some(words) = text.data.questions.get(question.id.as_str())
                    && asked
                {
                    let item = question_item(question, words, &quiz.key, track);
                    pass.compare(&item, findings);
                }
            }
            for trap in &quiz.traps {
                let Some(words) = text.data.traps.get(&trap.slot) else {
                    continue;
                };
                let variant = words.variants.contains_key(&track).then_some(track);
                let words = words.for_track(track);
                let item = Item {
                    id: &trap.slot,
                    variant,
                    code_lang: trap.variant(track).map_or_else(
                        || default_lang(&quiz.key, track),
                        |variant| variant.lang.as_str(),
                    ),
                    code: Some(words.code.clone()),
                    texts: vec![
                        ("hint".to_string(), &words.hint),
                        ("why".to_string(), &words.why),
                    ],
                };
                pass.compare(&item, findings);
            }
            for incident in &quiz.incidents {
                let Some(words) = text.data.incidents.get(&incident.slot) else {
                    continue;
                };
                let variant = words.variants.contains_key(&track).then_some(track);
                let words = words.for_track(track);
                // A log is read, not written: it is compared as text.
                let mut texts: Vec<(String, &str)> = vec![
                    ("log".to_string(), &words.log),
                    ("q".to_string(), &words.q),
                    ("why".to_string(), &words.why),
                ];
                texts.extend(
                    words
                        .notes
                        .iter()
                        .map(|(line, note)| (format!("note-{line}"), note.as_str())),
                );
                texts.extend(options(&words.options));
                texts.extend(words.hint.as_deref().map(|hint| ("hint".to_string(), hint)));
                let item = Item {
                    id: &incident.slot,
                    variant,
                    code_lang: default_lang(&quiz.key, track),
                    code: None,
                    texts,
                };
                pass.compare(&item, findings);
            }
        }
    }
}

/// A boss is compared with the lessons it requires, in the originals' view:
/// its items have no track variants of their own.
fn boss_findings(
    content: &ContentTree,
    boss: &Boss,
    skip_compiler_lines: bool,
    findings: &mut Findings,
) {
    let folder = format!("bosses/{}", boss.id);
    for (&lang, text) in &boss.texts {
        let mut corpus = Corpus {
            skip_compiler_lines,
            ..Corpus::default()
        };
        for master in masters(content) {
            if boss.requires.contains(&master.meta.id)
                && let Some(lesson) = master.lessons.get(&lang)
            {
                corpus.add_lesson(lesson, Track::Java);
            }
        }
        let pass = Pass {
            folder: &folder,
            lang,
            track: Track::Java,
            quiz_file: &text.source.path,
            corpus: &corpus,
        };
        for attack in &boss.attacks {
            if let Some(words) = text.data.attacks.get(&attack.id) {
                let item = Item {
                    id: &attack.id,
                    variant: None,
                    code_lang: default_lang(&boss.island, Track::Java),
                    code: None,
                    texts: vec![
                        ("title".to_string(), &words.title),
                        ("text".to_string(), &words.text),
                        ("why".to_string(), &words.why),
                    ],
                };
                pass.compare(&item, findings);
            }
        }
        for question in &boss.phase2 {
            if let Some(words) = text.data.phase2.get(question.id.as_str()) {
                let item = question_item(question, words, &boss.island, Track::Java);
                pass.compare(&item, findings);
            }
        }
    }
}

fn masters(content: &ContentTree) -> impl Iterator<Item = &Master> {
    content
        .tracks
        .iter()
        .flat_map(|track| &track.islands)
        .flat_map(|island| &island.masters)
}

fn findings(content: &ContentTree, quiz: &QuizTree, skip_compiler_lines: bool) -> Findings {
    let mut lessons: BTreeMap<String, &Master> = BTreeMap::new();
    for island in content.tracks.iter().flat_map(|track| &track.islands) {
        for master in &island.masters {
            lessons.insert(format!("{}/{}", island.key(), master.folder()), master);
        }
    }
    let mut found = Findings::new();
    for quiz_master in &quiz.masters {
        // A master without a lesson is the cross check's error.
        if let Some(master) = lessons.get(&quiz_master.key) {
            master_findings(master, quiz_master, skip_compiler_lines, &mut found);
        }
    }
    for boss in &quiz.bosses {
        boss_findings(content, boss, skip_compiler_lines, &mut found);
    }
    found
}

/// The findings the gate acts on. One that is in the baseline is measured on
/// the whole text. A new one must also hold without the standard compiler
/// lines.
// Book ch. 13 (closures): `baselined` answers for either kind of baseline
// that the two callers hold.
fn gated_findings(
    content: &ContentTree,
    quiz: &QuizTree,
    baselined: impl Fn(&Key) -> bool,
) -> Findings {
    let mut found = findings(content, quiz, false);
    // The second pass costs as much as the first: only a new finding needs it.
    if found.keys().any(|key| !baselined(key)) {
        let without = findings(content, quiz, true);
        found.retain(|key, _| baselined(key) || without.contains_key(key));
    }
    found
}

/// One known finding: the highest percentage it may have.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Entry {
    folder: String,
    id: String,
    lang: Lang,
    measure: Kind,
    /// Absent for the originals.
    #[serde(default)]
    track: Option<Track>,
    field: String,
    percent: usize,
}

impl Entry {
    fn key(&self) -> Key {
        Key {
            folder: self.folder.clone(),
            id: self.id.clone(),
            lang: self.lang,
            kind: self.measure,
            track: self.track,
            field: self.field.clone(),
        }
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
    let path = quiz_dir.join(COPY_BASELINE);
    if !path.exists() {
        return Ok(None);
    }
    let text = std::fs::read_to_string(&path)
        .map_err(|err| ContentError::new(&path, None, ErrorKind::Io(err.to_string())))?;
    toml::from_str(&text)
        .map(Some)
        .map_err(|err| toml_error(&path, &text, 1, &err))
}

/// The variant and field of a key, such as `rust variant, why`.
fn part(key: &Key) -> String {
    match key.track {
        Some(track) => format!("{} variant, {}", track.id(), key.field),
        None => key.field.clone(),
    }
}

fn describe(key: &Key, finding: &Finding) -> String {
    format!(
        "copied from the lesson: item {} ({}, {}, {}) is {}% like {}:{}{}",
        key.id,
        key.lang,
        key.kind,
        part(key),
        finding.percent,
        finding.lesson.path.display(),
        finding.lesson.line,
        track_suffix(finding.track),
    )
}

/// The gate: every finding must be in the baseline and no worse than
/// recorded, and every baseline entry must still be needed.
pub fn check(content: &ContentTree, quiz: &QuizTree) -> Report {
    let mut report = Report::default();
    let path = quiz.root.join(COPY_BASELINE);
    let baseline = match load(&quiz.root) {
        Ok(baseline) => baseline.unwrap_or_default(),
        Err(error) => {
            report.errors.push(error);
            return report;
        }
    };
    let mut allowed = BTreeMap::new();
    for entry in &baseline.items {
        if allowed.insert(entry.key(), entry.percent).is_some() {
            report.error(
                &path,
                None,
                ErrorKind::Duplicate {
                    what: "copy baseline entry",
                    id: format!("{}/{} {}", entry.folder, entry.id, part(&entry.key())),
                },
            );
        }
    }
    let found = gated_findings(content, quiz, |key| allowed.contains_key(key));
    for (key, finding) in found {
        let what = describe(&key, &finding);
        // `remove` leaves in `allowed` only the entries nobody needed.
        match allowed.remove(&key) {
            None => report.error(&finding.quiz_file, None, ErrorKind::Structure(what)),
            Some(limit) if finding.percent > limit => report.error(
                &finding.quiz_file,
                None,
                ErrorKind::Structure(format!("{what}; the baseline allows {limit}%")),
            ),
            Some(limit) if finding.percent < limit => report.warning(
                &path,
                None,
                ErrorKind::Structure(format!(
                    "{what}; its baseline value {limit}% can be lowered"
                )),
            ),
            Some(_) => {}
        }
    }
    for key in allowed.into_keys() {
        report.error(
            &path,
            None,
            ErrorKind::Structure(format!(
                "stale copy baseline entry: {} {} ({}, {}, {}) is no longer found; remove it",
                key.folder,
                key.id,
                key.lang,
                key.kind,
                part(&key)
            )),
        );
    }
    report
}

/// `check-quiz --write-copy-baseline`. With no file yet, records every
/// finding. With a file, it only removes entries and lowers values: a new
/// finding never enters, and a value never goes up. Returns the number of
/// entries written.
pub fn write_baseline(content: &ContentTree, quiz: &QuizTree) -> Result<usize, ContentError> {
    // A repeated entry keeps its lowest value: the writer never raises one.
    let old = load(&quiz.root)?.map(|file| {
        let mut old: BTreeMap<Key, usize> = BTreeMap::new();
        for entry in &file.items {
            let limit = old.entry(entry.key()).or_insert(entry.percent);
            *limit = entry.percent.min(*limit);
        }
        old
    });
    let mut text = HEADER.to_string();
    let mut written = 0;
    let found = gated_findings(content, quiz, |key| {
        old.as_ref().is_some_and(|old| old.contains_key(key))
    });
    for (key, finding) in found {
        let value = match &old {
            None => finding.percent,
            Some(old) => match old.get(&key) {
                Some(&limit) => finding.percent.min(limit),
                None => continue,
            },
        };
        let track = key
            .track
            .map_or_else(String::new, |track| format!("track = \"{}\"\n", track.id()));
        text.push_str(&format!(
            "\n[[items]]\nfolder = \"{}\"\nid = \"{}\"\nlang = \"{}\"\nmeasure = \"{}\"\n{track}field = \"{}\"\npercent = {value}\n",
            key.folder, key.id, key.lang, key.kind, key.field,
        ));
        written += 1;
    }
    let path = quiz.root.join(COPY_BASELINE);
    let io_error =
        |err: std::io::Error| ContentError::new(&path, None, ErrorKind::Io(err.to_string()));
    std::fs::create_dir_all(quiz.root.join("checks")).map_err(io_error)?;
    std::fs::write(&path, text).map_err(io_error)?;
    Ok(written)
}

const HEADER: &str = "\
# Assessment items that were already copies of their lesson when the check
# started: code at least 90% like a lesson program, or a run of words taken
# from a lesson line. One entry per item, language, measure, variant and field. `check-quiz` fails on a new one and on one that got
# worse. The writer only lowers values and removes entries once this file
# exists; review any change made to it by hand.
#
# Written by `lambdaria-content check-quiz --write-copy-baseline`.
";

// Book ch. 11 (unit tests): a test module inside the file can call the
// private function directly.
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_view_without_a_track_reads_the_language_of_the_folder() {
        let python = default_lang("python/python-basics/01-hello", Track::Core);
        assert_eq!(python, "python");
        assert_eq!(default_lang("core/money/01-cents", Track::Core), "java");
    }
}
