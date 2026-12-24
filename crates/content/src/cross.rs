//! The cross-repository check (ADR 015): the assessment half
//! (`lambdaria-quiz`) against the lesson half (`content/`). It runs in the
//! quiz CI, which has both checkouts, as `lambdaria-content check-quiz`.
//!
//! Errors name files, lines, ids and counts, never question text, so the
//! quiz CI logs do not leak answers.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::path::{Path, PathBuf};

use lambdaria_shared::content::{Lang, Track};

use crate::baseline::{GAPS_BASELINE, GapsBaseline, LengthBaseline};
use crate::bias;
use crate::check::{
    CHAPTER_WORDS, EXTRA_CHAPTER_WORDS, I18nStatus, NOTE_WORDS, Report, missing_en,
};
use crate::copied;
use crate::error::{ContentError, ErrorKind};
use crate::gaps::{self, Gap};
use crate::lesson::{
    self, Bar, Chapter, ChapterMeta, ContentTree, FileMeta, FileRole, FlowStep, Island, Master,
    MetaRole, PanelContent, track_for_lang,
};
use crate::parity;
use crate::quiz::{
    self, Boss, MasterText, Question, QuestionKind, QuestionText, QuizMaster, QuizPanel, QuizTree,
    Source, Tag, TrackText,
};

/// The known findings that `check-quiz` skips, from the quiz repository's
/// `checks/` folder (ADR 017).
#[derive(Debug, Default)]
pub struct Baselines {
    pub length: LengthBaseline,
    pub gaps: GapsBaseline,
}

impl Baselines {
    /// Loads both baseline files; a missing file is an empty baseline. A
    /// file that cannot be read gives its errors, and an empty baseline.
    pub fn load(quiz_dir: &Path, report: &mut Report) -> Baselines {
        // Book ch. 9 (error handling): `unwrap_or_else` turns an `Err` into
        // a value with a closure; here the closure keeps the errors.
        let length = LengthBaseline::load(quiz_dir).unwrap_or_else(|errors| {
            report.errors.extend(errors);
            LengthBaseline::default()
        });
        let gaps = GapsBaseline::load(quiz_dir).unwrap_or_else(|errors| {
            report.errors.extend(errors);
            GapsBaseline::default()
        });
        Baselines { length, gaps }
    }
}

/// Loads both trees, `content/i18n.toml` and the quiz repository's
/// baselines, and runs the cross check. Load errors come back as the
/// report's errors.
pub fn run(content_dir: &Path, quiz_dir: &Path) -> Report {
    let mut report = Report::default();
    let i18n = match I18nStatus::load(content_dir) {
        Ok(i18n) => i18n,
        Err(err) => {
            report.errors.push(err);
            I18nStatus::default()
        }
    };
    let baselines = Baselines::load(quiz_dir, &mut report);
    match load_trees(content_dir, quiz_dir) {
        Ok((content, quiz)) => {
            let checked = check_with_baselines(&content, &quiz, &i18n, &baselines);
            report.errors.extend(checked.errors);
            report.warnings.extend(checked.warnings);
            // Only here, not in `check_with_baselines`: the length bias is a
            // quality gate for new quiz text, and must not stop a deploy.
            let biased = bias::check(&quiz, &bias::chapter_tracks(&content));
            report.errors.extend(biased.errors);
            report.warnings.extend(biased.warnings);
            // Like the bias gate, a quality gate that never stops a deploy.
            let copies = copied::check(&content, &quiz);
            report.errors.extend(copies.errors);
            report.warnings.extend(copies.warnings);
            let unequal = parity::check(&content, &quiz);
            report.errors.extend(unequal.errors);
            report.warnings.extend(unequal.warnings);
        }
        Err(errors) => report.errors.extend(errors),
    }
    report
}

/// Loads both trees, or gives the load errors of either.
fn load_trees(
    content_dir: &Path,
    quiz_dir: &Path,
) -> Result<(ContentTree, QuizTree), Vec<ContentError>> {
    match (lesson::load_tree(content_dir), quiz::load_tree(quiz_dir)) {
        (Ok(content), Ok(quiz)) => Ok((content, quiz)),
        (content, quiz) => {
            // Book ch. 6.3 (`if let`): `if let Err(..)` takes the error list
            // out of whichever `Result` failed, and ignores an `Ok`.
            let mut errors = Vec::new();
            if let Err(found) = content {
                errors.extend(found);
            }
            if let Err(found) = quiz {
                errors.extend(found);
            }
            Err(errors)
        }
    }
}

/// `check-quiz --write-baseline`: loads both trees, finds every gap and
/// writes them all to `<quiz_dir>/checks/gaps-baseline.toml`, replacing
/// the file. Returns the gaps written. The length baseline is not touched:
/// each of its entries carries a reason written by hand.
pub fn write_gaps_baseline(
    content_dir: &Path,
    quiz_dir: &Path,
) -> Result<Vec<Gap>, Vec<ContentError>> {
    let (content, quiz) = load_trees(content_dir, quiz_dir)?;
    let found = gaps::find(&content, &quiz);
    let path = quiz_dir.join(GAPS_BASELINE);
    let io_error = |err: std::io::Error| {
        vec![ContentError::new(
            &path,
            None,
            ErrorKind::Io(err.to_string()),
        )]
    };
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(io_error)?;
    }
    std::fs::write(&path, GapsBaseline::render(&found)).map_err(io_error)?;
    Ok(found)
}

/// `check-quiz --write-bias-baseline`: loads both trees and rewrites the
/// length-bias baseline, which this writer only shrinks once it exists. Returns the
/// number of entries written.
pub fn write_bias_baseline(
    content_dir: &Path,
    quiz_dir: &Path,
) -> Result<usize, Vec<ContentError>> {
    let (content, quiz) = load_trees(content_dir, quiz_dir)?;
    // Book ch. 9 (error handling): `map_err` turns the one error into the
    // list of errors this function returns.
    bias::write_baseline(&quiz, &bias::chapter_tracks(&content)).map_err(|error| vec![error])
}

/// `check-quiz --write-copy-baseline`: the same for the copy gate.
pub fn write_copy_baseline(
    content_dir: &Path,
    quiz_dir: &Path,
) -> Result<usize, Vec<ContentError>> {
    let (content, quiz) = load_trees(content_dir, quiz_dir)?;
    copied::write_baseline(&content, &quiz).map_err(|error| vec![error])
}

/// `check-quiz --write-parity-baseline`: the same for the PT/EN parity gate.
pub fn write_parity_baseline(
    content_dir: &Path,
    quiz_dir: &Path,
) -> Result<usize, Vec<ContentError>> {
    let (content, quiz) = load_trees(content_dir, quiz_dir)?;
    parity::write_baseline(&content, &quiz).map_err(|error| vec![error])
}

/// What to do with a quiz master or boss that `content/` does not have yet.
///
/// The quiz pull request of a master pair merges first, so for a while the
/// quiz `main` has a master (or boss) that the public `main` lacks. The
/// quiz CI checks against the public branch of the pair and keeps this an
/// error; the staging import, which may run on an older public commit,
/// leaves such an entry out instead (ADR 029).
// Book ch. 6 (enums): two named choices instead of a `bool` argument, so a
// call reads `QuizOnly::Skip` rather than a bare `true`, and a `match` on it
// must handle both.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QuizOnly {
    /// Report it as an error: `check-quiz` and the quiz CI.
    Error,
    /// Leave it out with a warning: the server import.
    Skip,
}

/// Removes from `quiz` every master whose folder `content/` does not have,
/// with its baseline entries, and every boss that `content/` does not list
/// yet (no such island, or not in the island's `bosses`). Returns one
/// warning per item removed, naming its quiz path and key. What is left
/// still goes through every check.
pub fn skip_quiz_only(
    content: &ContentTree,
    quiz: &mut QuizTree,
    baselines: &mut Baselines,
) -> Vec<ContentError> {
    let index = Index::new(content);
    let mut warnings = Vec::new();
    let mut skipped = HashSet::new();

    // Book ch. 8 (collections) and ch. 13 (closures): `retain` keeps the
    // items for which the closure returns `true`; the closure also borrows
    // `warnings` and `skipped` mutably to note what it drops.
    quiz.masters.retain(|master| {
        let known = index.masters.contains_key(&master.key);
        if !known {
            warnings.push(ContentError::new(
                &master.meta.path,
                None,
                ErrorKind::Structure(format!(
                    "content/ has no master folder `{}` yet; skipped by the import",
                    master.key
                )),
            ));
            skipped.insert(master.key.clone());
        }
        known
    });
    baselines
        .length
        .entries
        .retain(|entry| !skipped.contains(&entry.master));
    baselines
        .gaps
        .entries
        .retain(|entry| !skipped.contains(&entry.master));

    quiz.bosses.retain(|boss| {
        let listed = index
            .islands
            .get(&boss.island)
            .is_some_and(|island| island.meta.bosses.contains(&boss.id));
        if !listed {
            warnings.push(ContentError::new(
                &boss.meta.path,
                None,
                ErrorKind::Structure(format!(
                    "content/ does not list boss `{}` in `{}` yet; skipped by the import",
                    boss.id, boss.island
                )),
            ));
        }
        listed
    });
    warnings
}

/// Runs every cross-repository check, with no baselines.
pub fn check(content: &ContentTree, quiz: &QuizTree, i18n: &I18nStatus) -> Report {
    check_with_baselines(content, quiz, i18n, &Baselines::default())
}

/// Runs every cross-repository check. A length or gap finding that
/// `baselines` records is not reported; a baseline entry that hides
/// nothing is.
pub fn check_with_baselines(
    content: &ContentTree,
    quiz: &QuizTree,
    i18n: &I18nStatus,
    baselines: &Baselines,
) -> Report {
    let mut report = Report::default();
    let index = Index::new(content);
    let mut lengths = Lengths {
        baseline: &baselines.length,
        used: BTreeSet::new(),
    };

    let mut with_quiz = HashSet::new();
    for quiz_master in &quiz.masters {
        match index.masters.get(&quiz_master.key) {
            Some(&(island, master)) => {
                with_quiz.insert(quiz_master.key.as_str());
                let needs_en = i18n.requires_en(island);
                check_master(master, quiz_master, needs_en, &mut lengths, &mut report);
            }
            None => report.error(
                &quiz_master.meta.path,
                None,
                ErrorKind::Structure(format!(
                    "content/ has no master folder `{}`",
                    quiz_master.key
                )),
            ),
        }
    }
    // A master with no assessment folder: each of its slots lacks its trap
    // or incident.
    for (key, (_, master)) in &index.masters {
        if with_quiz.contains(key.as_str()) {
            continue;
        }
        let meta = master.dir.join("meta.toml");
        for (slot, _) in slots(master) {
            report.error(
                &meta,
                line_in_file(&meta, &format!("slot = \"{slot}\"")),
                ErrorKind::SlotWithoutQuiz(slot.to_string()),
            );
        }
    }

    baselines.length.report_stale(&lengths.used, &mut report);
    check_gaps(content, quiz, &baselines.gaps, &mut report);

    for boss in &quiz.bosses {
        check_boss(boss, &index, i18n, &mut report);
    }
    // Book ch. 8 (collections): a `HashSet` answers "is this id in the
    // set?" in constant time, however many bosses there are, instead of
    // scanning a list for every lookup.
    let boss_ids: HashSet<&str> = quiz.bosses.iter().map(|boss| boss.id.as_str()).collect();
    for boss in &quiz.bosses {
        for id in boss
            .requires_bosses
            .iter()
            .filter(|id| !boss_ids.contains(id.as_str()))
        {
            report.error(
                &boss.meta.path,
                boss.meta.line_of("requires_bosses ="),
                ErrorKind::Structure(format!("required boss `{id}` has no folder")),
            );
        }
    }
    for island in index.islands.values() {
        for id in island
            .meta
            .bosses
            .iter()
            .filter(|id| !boss_ids.contains(id.as_str()))
        {
            let path = island.dir.join("island.toml");
            report.error(
                &path,
                line_in_file(&path, "bosses"),
                ErrorKind::Structure(format!("boss `{id}` has no folder in lambdaria-quiz")),
            );
        }
    }
    report
}

/// Lookups into the content tree.
// Book ch. 10 (lifetimes): `Index` holds references into the `ContentTree`
// instead of copies. The lifetime `'a` tells the compiler that an `Index`
// must not outlive the tree it borrows from.
struct Index<'a> {
    /// Masters by path, `<track>/<island>/<NN>-<master-id>`. A `BTreeMap`,
    /// so walking it gives errors in a stable order.
    masters: BTreeMap<String, (&'a Island, &'a Master)>,
    /// Islands by key, `<track>/<island>`.
    islands: BTreeMap<String, &'a Island>,
    /// The techniques each master teaches, by master id.
    techniques: HashMap<&'a str, HashSet<&'a str>>,
}

impl<'a> Index<'a> {
    fn new(content: &'a ContentTree) -> Index<'a> {
        let mut index = Index {
            masters: BTreeMap::new(),
            islands: BTreeMap::new(),
            techniques: HashMap::new(),
        };
        for island in content.tracks.iter().flat_map(|track| &track.islands) {
            index.islands.insert(island.key(), island);
            for master in &island.masters {
                let key = format!("{}/{}", island.key(), master.folder());
                index.masters.insert(key, (island, master));
                let taught = master.meta.techniques.iter().map(String::as_str).collect();
                index.techniques.insert(master.meta.id.as_str(), taught);
            }
        }
        index
    }
}

/// The line, from 1, of the first line of the file at `path` that contains
/// `needle`, for errors that point at a content file.
fn line_in_file(path: &Path, needle: &str) -> Option<usize> {
    let text = std::fs::read_to_string(path).ok()?;
    text.lines()
        .position(|line| line.contains(needle))
        .map(|index| index + 1)
}

/// The slots of a lesson, with the role (trap or incident) of each: the
/// chapters' and their chapter variants' (ADR 035).
fn slots(master: &Master) -> Vec<(&str, MetaRole)> {
    master
        .meta
        .chapters
        .iter()
        .flat_map(|chapter| {
            chapter
                .files
                .iter()
                .chain(chapter.variants.iter().flat_map(|variant| &variant.files))
        })
        .filter_map(|file| file.slot.as_deref().map(|slot| (slot, file.role)))
        .collect()
}

/// The lesson file of the slot `slot` and its chapter.
fn slot_file<'a>(master: &'a Master, slot: &str) -> Option<(&'a ChapterMeta, &'a FileMeta)> {
    master.meta.chapters.iter().find_map(|chapter| {
        chapter
            .files
            .iter()
            .chain(chapter.variants.iter().flat_map(|variant| &variant.files))
            .find(|file| file.slot.as_deref() == Some(slot))
            .map(|file| (chapter, file))
    })
}

fn role_name(role: MetaRole) -> &'static str {
    match role {
        MetaRole::Idea => "idea",
        MetaRole::Example => "example",
        MetaRole::Trap => "trap",
        MetaRole::Incident => "incident",
    }
}

// ---------------------------------------------------------------------------
// Masters
// ---------------------------------------------------------------------------

fn check_master(
    master: &Master,
    quiz: &QuizMaster,
    needs_en: bool,
    lengths: &mut Lengths,
    report: &mut Report,
) {
    let meta = &quiz.meta;
    if quiz.master != master.meta.id {
        report.error(
            &meta.path,
            meta.line_of("master ="),
            ErrorKind::Structure(format!(
                "master `{}`, but content/ has `{}` at this path",
                quiz.master, master.meta.id
            )),
        );
    }

    let chapters = master.meta.chapters.len();
    for question in &quiz.questions {
        let chapter = question.chapter.unwrap_or(0);
        if chapter == 0 || usize::from(chapter) > chapters {
            report.error(
                &meta.path,
                meta.key_line("id", question.id.as_str()),
                ErrorKind::Structure(format!(
                    "`{}` is in chapter {chapter}, but the master has {chapters} chapters",
                    question.id
                )),
            );
            continue;
        }
        // A language-bound chapter (spec 7.1) is rewritten per track, its
        // questions included, so each of them carries the track of the
        // chapter or of one of its variants (ADR 035), and has no
        // same-id variants: a chapter variant asks its own questions.
        let Some(chapter_meta) = master.meta.chapters.iter().find(|m| m.index == chapter) else {
            continue;
        };
        let line = meta.key_line("id", question.id.as_str());
        // Book ch. 6.3 (`if let` chains): `if let Some(track) = ...`
        // binds `track` only when there is one, and `&&` adds a plain
        // condition that can already use it (Rust 2024 edition).
        if let Some(track) = chapter_meta.bound {
            let fits = |tag: Tag| match tag {
                Tag::Track(own) => own == track || chapter_meta.variant_tracks().contains(&own),
                Tag::Neutral => false,
            };
            if !fits(question.tag) {
                report.error(
                    &meta.path,
                    line,
                    ErrorKind::BoundChapterTag {
                        id: question.id.to_string(),
                        chapter,
                        track,
                    },
                );
            }
            if !question.variants.is_empty() {
                report.error(
                    &meta.path,
                    line,
                    ErrorKind::Structure(format!(
                        "`{}` is in language-bound chapter {chapter}, so it has no variants: a chapter variant has questions of its own",
                        question.id
                    )),
                );
            }
        }
    }

    check_slot_variants(master, quiz, report);
    check_slots(master, quiz, report);

    if !quiz.texts.contains_key(&Lang::En) {
        missing_en(quiz.dir.join("en.toml"), needs_en, report);
    }
    let langs: Vec<LangQuestions> = quiz
        .texts
        .iter()
        .map(|(lang, text)| LangQuestions {
            lang: *lang,
            source: &text.source,
            questions: &text.data.questions,
        })
        .collect();
    check_questions("questions", &quiz.questions, meta, &langs, report);
    for text in quiz.texts.values() {
        check_traps_and_incidents(quiz, &text.source, &text.data, report);
    }
    if let (Some(pt), Some(en)) = (quiz.texts.get(&Lang::Pt), quiz.texts.get(&Lang::En)) {
        slot_parity(&pt.data, &en.data, &en.source, report);
    }
    check_lengths(master, quiz, lengths, report);
}

/// The variants of the traps and incidents: never in a language-bound
/// chapter (its chapter variant has slots of its own), and a trap
/// variant's code is in its track's language, another than the file's.
fn check_slot_variants(master: &Master, quiz: &QuizMaster, report: &mut Report) {
    let meta = &quiz.meta;
    let tracks_of = |slot: &str| -> Vec<Track> {
        let traps = quiz.traps.iter().filter(|trap| trap.slot == slot);
        let incidents = quiz.incidents.iter().filter(|i| i.slot == slot);
        traps
            .flat_map(|trap| trap.variants.iter().map(|v| v.track))
            .chain(incidents.flat_map(|i| i.variants.iter().map(|v| v.track)))
            .collect()
    };
    for (slot, _) in slots(master) {
        let tracks = tracks_of(slot);
        if tracks.is_empty() {
            continue;
        }
        let Some((chapter, file)) = slot_file(master, slot) else {
            continue;
        };
        let line = meta.key_line("slot", slot);
        let mut problem = |message: String| {
            report.error(&meta.path, line, ErrorKind::Structure(message));
        };
        if chapter.bound.is_some() {
            problem(format!(
                "slot `{slot}` is in language-bound chapter {}, so it has no variants: a chapter variant has slots of its own",
                chapter.index
            ));
            continue;
        }
        let own = track_for_lang(&file.lang);
        for track in tracks.iter().filter(|track| Some(**track) == own) {
            problem(format!(
                "slot `{slot}`: a {track} variant is for another track than the file's own language"
            ));
        }
    }
    for trap in &quiz.traps {
        for variant in &trap.variants {
            if track_for_lang(&variant.lang) != Some(variant.track) {
                report.error(
                    &meta.path,
                    meta.key_line("slot", &trap.slot),
                    ErrorKind::Structure(format!(
                        "trap `{}`, {} variant: `lang = \"{}\"` is not a {} language",
                        trap.slot, variant.track, variant.lang, variant.track
                    )),
                );
            }
        }
    }
}

/// Every lesson slot has exactly one trap or incident of its role, and
/// every trap and incident has a slot.
fn check_slots(master: &Master, quiz: &QuizMaster, report: &mut Report) {
    let meta = &quiz.meta;
    let lesson_slots = slots(master);
    let quiz_slots: Vec<(&str, MetaRole)> = quiz
        .traps
        .iter()
        .map(|trap| (trap.slot.as_str(), MetaRole::Trap))
        .chain(
            quiz.incidents
                .iter()
                .map(|incident| (incident.slot.as_str(), MetaRole::Incident)),
        )
        .collect();

    for (slot, role) in &lesson_slots {
        let found: Vec<MetaRole> = quiz_slots
            .iter()
            .filter(|(quiz_slot, _)| quiz_slot == slot)
            .map(|(_, quiz_role)| *quiz_role)
            .collect();
        let line = meta.key_line("slot", slot);
        // Book ch. 19 (patterns): slice patterns match on how many items
        // `found` has: none, exactly one, or more.
        match found.as_slice() {
            [] => report.error(
                &meta.path,
                None,
                ErrorKind::SlotWithoutQuiz(slot.to_string()),
            ),
            [quiz_role] if quiz_role != role => report.error(
                &meta.path,
                line,
                ErrorKind::Structure(format!(
                    "slot `{slot}` is a {} in content/ but a {} here",
                    role_name(*role),
                    role_name(*quiz_role)
                )),
            ),
            [_] => {}
            _ => report.error(
                &meta.path,
                line,
                ErrorKind::Duplicate {
                    what: "slot",
                    id: slot.to_string(),
                },
            ),
        }
    }

    // Book ch. 8 (collections): the lesson's slots in a `HashSet`, so each
    // trap and incident is looked up without scanning the list.
    let known: HashSet<&str> = lesson_slots.iter().map(|(slot, _)| *slot).collect();
    for (slot, _) in quiz_slots.iter().filter(|(slot, _)| !known.contains(slot)) {
        report.error(
            &meta.path,
            meta.key_line("slot", slot),
            ErrorKind::QuizWithoutSlot(slot.to_string()),
        );
    }
}

/// Every id of `meta_ids` has a `[table.<id>]` in the language file, and
/// the language file has no other.
fn same_ids<'a>(
    table: &str,
    meta_ids: &BTreeSet<&str>,
    text_ids: impl Iterator<Item = &'a String>,
    source: &Source,
    report: &mut Report,
) {
    let text_ids: BTreeSet<&str> = text_ids.map(String::as_str).collect();
    for id in meta_ids.difference(&text_ids) {
        report.error(
            &source.path,
            None,
            ErrorKind::Structure(format!("no `[{table}.{id}]` table")),
        );
    }
    for id in text_ids.difference(meta_ids) {
        report.error(
            &source.path,
            source.table_line(table, id),
            ErrorKind::Structure(format!("`[{table}.{id}]` is not in meta.toml")),
        );
    }
}

/// The question texts of one language: a master's `questions` or a boss's
/// `phase2`.
struct LangQuestions<'a> {
    lang: Lang,
    source: &'a Source,
    questions: &'a BTreeMap<String, QuestionText>,
}

/// Text ids, answer ranges, bug lines, track tags and PT/EN parity of a
/// list of questions and of their track variants (ADR 035). `table` is
/// the language files' table name.
fn check_questions(
    table: &str,
    questions: &[Question],
    meta: &Source,
    langs: &[LangQuestions],
    report: &mut Report,
) {
    let ids: BTreeSet<&str> = questions.iter().map(|q| q.id.as_str()).collect();
    for lang in langs {
        same_ids(table, &ids, lang.questions.keys(), lang.source, report);
        for question in questions {
            if let Some(text) = lang.questions.get(question.id.as_str()) {
                let id = question.id.as_str();
                check_question_text(table, id, question.kind, text, lang.source, report);
                check_variant_texts(table, question, text, lang.source, report);
            }
        }
    }

    for question in questions {
        let line = meta.key_line("id", question.id.as_str());
        let id = question.id.as_str();
        let own_code = |lang: &LangQuestions| {
            lang.questions
                .get(id)
                .is_some_and(|text| text.code.is_some())
        };
        let has_code = langs.iter().any(own_code);
        let mut problems = Vec::new();
        problems.extend(code_tag_problem(
            id,
            None,
            question.lang.as_deref(),
            question.tag,
            has_code,
        ));
        for variant in &question.variants {
            let track = variant.track;
            let has_code = langs.iter().any(|lang| {
                lang.questions
                    .get(id)
                    .and_then(|text| text.variants.get(&track))
                    .is_some_and(|text| text.code.is_some())
            });
            problems.extend(code_tag_problem(
                id,
                Some(track),
                variant.lang.as_deref(),
                variant.tag,
                has_code,
            ));
            let problem = if variant.tag != Tag::Track(track) {
                Some(format!("its tag must be \"{track}\""))
            } else if question.tag == Tag::Track(track) {
                Some("a variant is for another track than the question's own".to_string())
            } else {
                None
            };
            if let Some(problem) = problem {
                problems.push(ErrorKind::Structure(format!(
                    "`{id}`, {track} variant: {problem}"
                )));
            }
        }
        for problem in problems {
            report.error(&meta.path, line, problem);
        }
    }

    let pt = langs.iter().find(|lang| lang.lang == Lang::Pt);
    let en = langs.iter().find(|lang| lang.lang == Lang::En);
    if let (Some(pt), Some(en)) = (pt, en) {
        for question in questions {
            let id = question.id.as_str();
            let (Some(pt_text), Some(en_text)) = (pt.questions.get(id), en.questions.get(id))
            else {
                continue;
            };
            let line = en.source.table_line(table, id);
            // The question itself, then each variant found in both
            // languages: each has its own option and code line counts.
            let pairs = std::iter::once((None, pt_text, en_text)).chain(
                question.variants.iter().filter_map(|variant| {
                    let track = variant.track;
                    Some((
                        Some(track),
                        pt_text.variants.get(&track)?,
                        en_text.variants.get(&track)?,
                    ))
                }),
            );
            for (track, pt_text, en_text) in pairs {
                let label = match track {
                    None => id.to_string(),
                    Some(track) => format!("{id} ({track} variant)"),
                };
                counts_match(
                    &label,
                    "options",
                    pt_text.options.len(),
                    en_text.options.len(),
                )
                .into_iter()
                .chain(counts_match(
                    &label,
                    "code lines",
                    code_lines(pt_text.code.as_deref()),
                    code_lines(en_text.code.as_deref()),
                ))
                .for_each(|message| {
                    report.error(&en.source.path, line, ErrorKind::Parity(message))
                });
            }
        }
    }
}

/// What is wrong with a question's (or its `track` variant's) code
/// language and tag, if anything: with code, it names its language, and a
/// language of a track carries that track's tag.
fn code_tag_problem(
    id: &str,
    track: Option<Track>,
    lang: Option<&str>,
    tag: Tag,
    has_code: bool,
) -> Option<ErrorKind> {
    // Book ch. 19 (patterns): one `match` on the pair covers "code with no
    // language", "a language", and "neither".
    match (lang, has_code) {
        (None, true) => {
            let what = match track {
                None => format!("`{id}`"),
                Some(track) => format!("`{id}`, {track} variant,"),
            };
            Some(ErrorKind::Structure(format!(
                "{what} has code, so it needs `lang` (the code's language)"
            )))
        }
        (Some(lang), _) => match track_for_lang(lang) {
            Some(code_track) if tag != Tag::Track(code_track) => Some(ErrorKind::TrackTag {
                id: id.to_string(),
                track: code_track,
            }),
            _ => None,
        },
        (None, false) => None,
    }
}

/// The variant texts of a question in one language: one per variant in
/// `meta.toml` and no other, none with variants of its own, and each with
/// its answer among its options and its bug line in its code.
fn check_variant_texts(
    table: &str,
    question: &Question,
    text: &QuestionText,
    source: &Source,
    report: &mut Report,
) {
    let id = question.id.as_str();
    let line = source.table_line(table, id);
    let listed: BTreeSet<Track> = question.variants.iter().map(|v| v.track).collect();
    let written: BTreeSet<Track> = text.variants.keys().copied().collect();
    for track in listed.symmetric_difference(&written) {
        let message = if listed.contains(track) {
            format!("no `[{table}.{id}.variants.{track}]` table")
        } else {
            format!("`[{table}.{id}.variants.{track}]` is not in meta.toml")
        };
        report.error(&source.path, line, ErrorKind::Structure(message));
    }
    for variant in &question.variants {
        let Some(variant_text) = text.variants.get(&variant.track) else {
            continue;
        };
        if !variant_text.variants.is_empty() {
            report.error(
                &source.path,
                line,
                ErrorKind::Structure(format!(
                    "`{id}`, {} variant: a variant has no variants of its own",
                    variant.track
                )),
            );
        }
        check_question_text(table, id, variant.kind, variant_text, source, report);
    }
}

fn code_lines(code: Option<&str>) -> usize {
    code.map_or(0, |code| code.lines().count())
}

/// A parity message if PT and EN have different counts of `what`.
fn counts_match(id: &str, what: &str, pt: usize, en: usize) -> Option<String> {
    (pt != en).then(|| format!("`{id}`: PT has {pt} {what}, EN has {en}"))
}

/// The answer is one of the options, and the bug line is in the code, in
/// this language. `kind` is the question's, or its variant's for a
/// variant's text.
fn check_question_text(
    table: &str,
    id: &str,
    kind: QuestionKind,
    text: &QuestionText,
    source: &Source,
    report: &mut Report,
) {
    let line = source.table_line(table, id);
    let id = id.to_string();
    if let Some(answer) = kind.answer()
        && usize::from(answer) >= text.options.len()
    {
        let options = text.options.len();
        report.error(
            &source.path,
            line,
            ErrorKind::AnswerOutOfRange {
                id,
                answer,
                options,
            },
        );
    } else if let QuestionKind::Bug { line: bug } = kind {
        match &text.code {
            None => report.error(
                &source.path,
                line,
                ErrorKind::Structure(format!("`{id}` is a `bug` question with no `code`")),
            ),
            Some(code) if usize::from(bug) > code.lines().count() => report.error(
                &source.path,
                line,
                ErrorKind::LineOutsideCode {
                    id,
                    line: bug,
                    lines: code.lines().count(),
                },
            ),
            Some(_) => {}
        }
    }
}

/// The trap and incident texts of one language match `meta.toml`, with
/// bug lines in the trap code and answers among the incident options.
fn check_traps_and_incidents(
    quiz: &QuizMaster,
    source: &Source,
    text: &MasterText,
    report: &mut Report,
) {
    let trap_ids: BTreeSet<&str> = quiz.traps.iter().map(|t| t.slot.as_str()).collect();
    same_ids("traps", &trap_ids, text.traps.keys(), source, report);
    let incident_ids: BTreeSet<&str> = quiz.incidents.iter().map(|i| i.slot.as_str()).collect();
    same_ids(
        "incidents",
        &incident_ids,
        text.incidents.keys(),
        source,
        report,
    );

    for trap in &quiz.traps {
        let Some(trap_text) = text.traps.get(&trap.slot) else {
            continue;
        };
        let tracks = trap.variants.iter().map(|v| v.track);
        variant_ids(
            "traps",
            &trap.slot,
            tracks,
            &trap_text.variants,
            source,
            report,
        );
        // The trap's own code and line, then each variant's.
        let versions = std::iter::once((trap.line, trap_text)).chain(
            trap.variants
                .iter()
                .filter_map(|v| Some((v.line, trap_text.variants.get(&v.track)?))),
        );
        for (line, version) in versions {
            let lines = version.code.lines().count();
            if usize::from(line) > lines {
                report.error(
                    &source.path,
                    source.table_line("traps", &trap.slot),
                    ErrorKind::LineOutsideCode {
                        id: trap.slot.clone(),
                        line,
                        lines,
                    },
                );
            }
        }
    }
    for incident in &quiz.incidents {
        let Some(incident_text) = text.incidents.get(&incident.slot) else {
            continue;
        };
        let tracks = incident.variants.iter().map(|v| v.track);
        let slot = &incident.slot;
        variant_ids(
            "incidents",
            slot,
            tracks,
            &incident_text.variants,
            source,
            report,
        );
        let versions = std::iter::once((incident.answer, incident_text)).chain(
            incident
                .variants
                .iter()
                .filter_map(|v| Some((v.answer, incident_text.variants.get(&v.track)?))),
        );
        for (answer, version) in versions {
            let options = version.options.len();
            if usize::from(answer) >= options {
                report.error(
                    &source.path,
                    source.table_line("incidents", slot),
                    ErrorKind::AnswerOutOfRange {
                        id: slot.clone(),
                        answer,
                        options,
                    },
                );
            }
        }
    }
}

/// A trap's or incident's variant texts in one language: one per variant
/// in `meta.toml` and no other, and none with variants of its own.
fn variant_ids<T: TrackText>(
    table: &str,
    slot: &str,
    listed: impl Iterator<Item = Track>,
    written: &BTreeMap<Track, T>,
    source: &Source,
    report: &mut Report,
) {
    let line = source.table_line(table, slot);
    let listed: BTreeSet<Track> = listed.collect();
    let mut problems = Vec::new();
    for track in &listed {
        match written.get(track) {
            None => problems.push(format!("no `[{table}.{slot}.variants.{track}]` table")),
            Some(text) if !text.variants().is_empty() => problems.push(format!(
                "`{slot}`, {track} variant: a variant has no variants of its own"
            )),
            Some(_) => {}
        }
    }
    for track in written.keys().filter(|track| !listed.contains(track)) {
        problems.push(format!(
            "`[{table}.{slot}.variants.{track}]` is not in meta.toml"
        ));
    }
    for problem in problems {
        report.error(&source.path, line, ErrorKind::Structure(problem));
    }
}

/// PT and EN traps have the same code line counts; incidents the same log
/// line counts and option counts.
fn slot_parity(pt: &MasterText, en: &MasterText, source: &Source, report: &mut Report) {
    let mut differ = |table: &str, id: &str, message: Option<String>| {
        if let Some(message) = message {
            report.error(
                &source.path,
                source.table_line(table, id),
                ErrorKind::Parity(message),
            );
        }
    };
    // Book ch. 13 (iterators): each item with its variants found in both
    // languages, as `(label, pt, en)`; `chain` puts the item first.
    for (slot, en_trap) in &en.traps {
        let Some(pt_trap) = pt.traps.get(slot) else {
            continue;
        };
        for (label, pt_trap, en_trap) in with_variants(slot, pt_trap, en_trap) {
            let (pt_lines, en_lines) = (pt_trap.code.lines().count(), en_trap.code.lines().count());
            differ(
                "traps",
                slot,
                counts_match(&label, "code lines", pt_lines, en_lines),
            );
        }
    }
    for (slot, en_incident) in &en.incidents {
        let Some(pt_incident) = pt.incidents.get(slot) else {
            continue;
        };
        for (label, pt_incident, en_incident) in with_variants(slot, pt_incident, en_incident) {
            let (pt_lines, en_lines) = (
                pt_incident.log.lines().count(),
                en_incident.log.lines().count(),
            );
            differ(
                "incidents",
                slot,
                counts_match(&label, "log lines", pt_lines, en_lines),
            );
            let (pt_options, en_options) = (pt_incident.options.len(), en_incident.options.len());
            differ(
                "incidents",
                slot,
                counts_match(&label, "options", pt_options, en_options),
            );
        }
    }
}

/// An item's PT and EN texts, then those of each variant that both
/// languages have, each with a label for parity messages.
fn with_variants<'a, T: TrackText>(id: &str, pt: &'a T, en: &'a T) -> Vec<(String, &'a T, &'a T)> {
    let mut pairs = vec![(id.to_string(), pt, en)];
    for (track, pt_variant) in pt.variants() {
        if let Some(en_variant) = en.variants().get(track) {
            pairs.push((format!("{id} ({track} variant)"), pt_variant, en_variant));
        }
    }
    pairs
}

// ---------------------------------------------------------------------------
// Length limits, lesson and questions together
// ---------------------------------------------------------------------------

/// The length baseline and the indexes of its entries that hid a finding.
struct Lengths<'a> {
    baseline: &'a LengthBaseline,
    used: BTreeSet<usize>,
}

/// The Atlas word count (`medir-mestre.js`): words split on whitespace,
/// where a word made only of `*` and backticks does not count.
fn words(text: &str) -> usize {
    text.split_whitespace()
        .filter(|word| word.chars().any(|c| c != '*' && c != '`'))
        .count()
}

fn words_of<'a>(texts: impl IntoIterator<Item = &'a str>) -> usize {
    texts.into_iter().map(words).sum()
}

/// Each chapter, with its questions, traps and incidents, stays within the
/// Atlas limits in every language: 550 words, 800 for the extra chapter,
/// 30 per note. As in `medir-mestre.js`, the count covers the summary, idea
/// files, panels, notes, questions (`q`, options, `why`), the trap's `why`
/// and the incident's log, question, options, `why` and hint. Code does not
/// count. A chapter finding recorded in the length baseline is skipped.
///
/// The count runs once per track of `quiz::checked_tracks` (ADR 035), on
/// what a player of that track reads: the chapter variant, the code blocks
/// and the question, trap and incident variants of the track, with the
/// original standing in where it has none. A track's finding that the Java
/// pass already made (same chapter, same count) is reported once.
fn check_lengths(master: &Master, quiz: &QuizMaster, lengths: &mut Lengths, report: &mut Report) {
    // The chapter totals of the Java pass, and the notes already reported.
    let mut java_totals: HashMap<(Lang, u8), usize> = HashMap::new();
    let mut long_notes: HashSet<(Lang, u8, &str)> = HashSet::new();
    // Book ch. 13 (iterators): the same count, once per track; each pass
    // only changes which version of each item it reads.
    for track in quiz::checked_tracks(master, quiz) {
        for (lang, lesson) in &master.lessons {
            let Some(text) = quiz.texts.get(lang) else {
                continue;
            };
            for (chapter, chapter_meta) in lesson.chapters.iter().zip(&master.meta.chapters) {
                let index = chapter_meta.index;
                let chapter = chapter.for_track(track);
                let mut notes: Vec<(&str, &Path)> = chapter
                    .files
                    .iter()
                    .flat_map(|file| file.block_for(Some(track)))
                    .flat_map(|block| block.notes.values())
                    .map(|note| (note.as_str(), lesson.path.as_path()))
                    .collect();
                let assessment = chapter_assessment(chapter_meta, track, quiz, &text.data);
                notes.extend(
                    assessment
                        .notes
                        .iter()
                        .map(|note| (*note, text.source.path.as_path())),
                );

                let total = lesson_words(chapter, track)
                    + assessment.words
                    + notes.iter().map(|(note, _)| words(note)).sum::<usize>();
                let limit = if chapter_meta.extra {
                    EXTRA_CHAPTER_WORDS
                } else {
                    CHAPTER_WORDS
                };
                let same_as_java =
                    track != Track::Java && java_totals.get(&(*lang, index)) == Some(&total);
                if track == Track::Java {
                    java_totals.insert((*lang, index), total);
                }
                if total > limit && !same_as_java {
                    // Book ch. 6 (`Option` and `match`): `covers` returns the
                    // index of the baseline entry that records this finding,
                    // or `None` for a new finding, which is an error.
                    match lengths
                        .baseline
                        .covers(&quiz.key, track, *lang, index, total)
                    {
                        Some(entry) => {
                            lengths.used.insert(entry);
                        }
                        None => report.error(
                            &lesson.path,
                            Some(chapter.line),
                            ErrorKind::TooLong {
                                what: format!(
                                    "chapter {index} with its questions{}",
                                    track_suffix(track)
                                ),
                                words: total,
                                limit,
                            },
                        ),
                    }
                }
                for (note, path) in notes {
                    let count = words(note);
                    if count > NOTE_WORDS && long_notes.insert((*lang, index, note)) {
                        report.error(
                            PathBuf::from(path),
                            None,
                            ErrorKind::TooLong {
                                what: format!("a note of chapter {index}"),
                                words: count,
                                limit: NOTE_WORDS,
                            },
                        );
                    }
                }
            }
        }
    }
}

/// `" (rust track)"` for a track's own pass of a check; nothing for Java's,
/// which sees the originals.
pub(crate) fn track_suffix(track: Track) -> String {
    // Book ch. 6 (`match`): `Core` stands for a reader without a variant
    // (`quiz::checked_tracks`).
    match track {
        Track::Java => String::new(),
        Track::Core => " (no track)".to_string(),
        _ => format!(" ({track} track)"),
    }
}

/// The lesson's words in one chapter, as a player on `track` reads it,
/// without notes (counted apart). A panel of one track counts only for that
/// track, so the pass without one (`Track::Core`) counts the untagged
/// panels only, as `check content` does.
fn lesson_words(chapter: &Chapter, track: Track) -> usize {
    let summary = words_of(chapter.summary.iter().map(String::as_str));
    let files: usize = chapter
        .files
        .iter()
        .map(|file| {
            let idea = match file.role {
                FileRole::Idea => words_of(
                    file.block_for(Some(track))
                        .into_iter()
                        .map(|block| block.code.as_str()),
                ),
                _ => 0,
            };
            let panels: usize = file
                .panels
                .iter()
                .filter(|panel| panel.track.is_none_or(|own| own == track))
                .map(|panel| {
                    panel_words(
                        panel.title.as_deref(),
                        panel.caption.as_deref(),
                        &panel.content,
                    )
                })
                .sum();
            idea + panels
        })
        .sum();
    summary + files
}

/// The words of a panel, as the Atlas counts them: title, caption and the
/// texts of its kind. A table's header does not count.
fn panel_words(title: Option<&str>, caption: Option<&str>, content: &PanelContent) -> usize {
    let texts: Vec<&str> = match content {
        PanelContent::Text { lines } => lines.iter().map(String::as_str).collect(),
        PanelContent::List { items } => items.iter().map(String::as_str).collect(),
        PanelContent::Flow { steps } => steps
            .iter()
            .flat_map(|step| match step {
                FlowStep::One(text) => vec![text.as_str()],
                FlowStep::Parallel(texts) => texts.iter().map(String::as_str).collect(),
            })
            .collect(),
        PanelContent::Table { rows, .. } => rows.iter().flatten().map(String::as_str).collect(),
        PanelContent::Bars { items, .. } => {
            return words_of(title.into_iter().chain(caption))
                + items.iter().map(bar_words).sum::<usize>();
        }
    };
    words_of(title.into_iter().chain(caption).chain(texts))
}

/// The words of one bar, as `medir-mestre.js` counts them: it counts the
/// bar's JSON text (`{"label":"a b","text":"c d"}`), so the label and the
/// text are glued into one word where the JSON joins them. That is one
/// word, plus one for each space inside the label and the text.
fn bar_words(bar: &Bar) -> usize {
    1 + std::iter::once(bar.label.as_str())
        .chain(bar.text.as_deref())
        .map(|text| words(text).saturating_sub(1))
        .sum::<usize>()
}

/// The assessment words of one chapter in one language, and its notes.
struct ChapterAssessment<'a> {
    words: usize,
    notes: Vec<&'a str>,
}

/// What a player on `track` is asked in one chapter, in one language: the
/// questions of the version shown, with the track's variant texts, and the
/// slots of the version shown.
fn chapter_assessment<'a>(
    chapter: &ChapterMeta,
    track: Track,
    quiz: &QuizMaster,
    text: &'a MasterText,
) -> ChapterAssessment<'a> {
    let mut assessment = ChapterAssessment {
        words: 0,
        notes: Vec::new(),
    };
    for question in quiz.questions.iter().filter(|question| {
        question.chapter == Some(chapter.index) && question.asked_on(chapter, track)
    }) {
        if let Some(question_text) = text.questions.get(question.id.as_str()) {
            let question_text = question_text.for_track(track);
            assessment.words += words_of(
                question_text
                    .q
                    .as_deref()
                    .into_iter()
                    .chain(question_text.options.iter().map(String::as_str))
                    .chain([question_text.why.as_str()]),
            );
        }
    }
    let slots = chapter
        .files_for(track)
        .iter()
        .filter_map(|file| file.slot.as_deref());
    for slot in slots {
        if let Some(trap) = text.traps.get(slot) {
            let trap = trap.for_track(track);
            assessment.words += words(&trap.why) + panels_words(&trap.panels);
        }
        if let Some(incident) = text.incidents.get(slot) {
            let incident = incident.for_track(track);
            assessment.words += words_of(
                [
                    incident.log.as_str(),
                    incident.q.as_str(),
                    incident.why.as_str(),
                ]
                .into_iter()
                .chain(incident.hint.as_deref())
                .chain(incident.options.iter().map(String::as_str)),
            ) + panels_words(&incident.panels);
            assessment
                .notes
                .extend(incident.notes.values().map(String::as_str));
        }
    }
    assessment
}

fn panels_words(panels: &[QuizPanel]) -> usize {
    panels
        .iter()
        .map(|panel| {
            panel_words(
                panel.title.as_deref(),
                panel.caption.as_deref(),
                &panel.content,
            )
        })
        .sum()
}

// ---------------------------------------------------------------------------
// Gaps: only ask what was taught before
// ---------------------------------------------------------------------------

/// Reports every gap (`gaps.rs`) that the baseline does not record, at the
/// question's, trap's or incident's table in its language file, and every
/// baseline entry that hid nothing.
fn check_gaps(
    content: &ContentTree,
    quiz: &QuizTree,
    baseline: &GapsBaseline,
    report: &mut Report,
) {
    let mut used = BTreeSet::new();
    for gap in gaps::find(content, quiz) {
        // Book ch. 6.3 (`if let`): only the `Some` case needs a name; the
        // `None` case is a new finding.
        if let Some(entry) = baseline.covers(&gap) {
            used.insert(entry);
        } else {
            report.error(
                gap.path,
                gap.line,
                ErrorKind::Gap {
                    check: gap.check,
                    track: gap.track,
                    id: gap.id,
                    term: gap.term,
                },
            );
        }
    }
    baseline.report_stale(&used, report);
}

// ---------------------------------------------------------------------------
// Bosses
// ---------------------------------------------------------------------------

fn check_boss(boss: &Boss, index: &Index, i18n: &I18nStatus, report: &mut Report) {
    let meta = &boss.meta;
    match index.islands.get(&boss.island) {
        None => report.error(
            &meta.path,
            meta.line_of("island ="),
            ErrorKind::Structure(format!("content/ has no island `{}`", boss.island)),
        ),
        Some(island) => {
            if !island.meta.bosses.contains(&boss.id) {
                report.error(
                    &meta.path,
                    meta.line_of("island ="),
                    ErrorKind::Structure(format!(
                        "the island.toml of `{}` does not list boss `{}`",
                        boss.island, boss.id
                    )),
                );
            }
            if !boss.texts.contains_key(&Lang::En) {
                missing_en(boss.dir.join("en.toml"), i18n.requires_en(island), report);
            }
        }
    }

    for master in &boss.requires {
        // Book ch. 8 (collections): `contains_key` on a `HashMap` is a
        // constant-time lookup by key.
        if !index.techniques.contains_key(master.as_str()) {
            report.error(
                &meta.path,
                meta.line_of("requires ="),
                ErrorKind::UnknownMaster(master.to_string()),
            );
        }
    }

    // The techniques taught by the required masters, in one set.
    let taught: HashSet<&str> = boss
        .requires
        .iter()
        .filter_map(|master| index.techniques.get(master.as_str()))
        .flatten()
        .copied()
        .collect();
    for attack in &boss.attacks {
        if !taught.contains(attack.right.as_str()) {
            report.error(
                &meta.path,
                meta.key_line("id", &attack.id),
                ErrorKind::TechniqueNotTaught {
                    attack: attack.id.clone(),
                    technique: attack.right.as_str().to_string(),
                },
            );
        }
    }

    let attack_ids: BTreeSet<&str> = boss.attacks.iter().map(|a| a.id.as_str()).collect();
    for text in boss.texts.values() {
        same_ids(
            "attacks",
            &attack_ids,
            text.data.attacks.keys(),
            &text.source,
            report,
        );
    }
    let langs: Vec<LangQuestions> = boss
        .texts
        .iter()
        .map(|(lang, text)| LangQuestions {
            lang: *lang,
            source: &text.source,
            questions: &text.data.phase2,
        })
        .collect();
    check_questions("phase2", &boss.phase2, meta, &langs, report);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bar(label: &str, text: Option<&str>) -> Bar {
        Bar {
            label: label.to_string(),
            value: 1.0,
            color: None,
            text: text.map(str::to_string),
        }
    }

    #[test]
    fn bar_words_match_the_atlas_count() {
        // `{"label":"one two","text":"three four"}` splits into 3 words.
        assert_eq!(bar_words(&bar("one two", Some("three four"))), 3);
        assert_eq!(bar_words(&bar("one", Some("two"))), 1);
        assert_eq!(bar_words(&bar("one two", None)), 2);
    }
}
