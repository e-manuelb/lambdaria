//! The gap checks (spec 7.3, ADR 017): "only ask what was taught before".
//!
//! A port of the two Atlas scripts, with the same rules:
//!
//! - **`lessons`** (`tools/checar-lacunas.js`): the text a player is asked
//!   to read (a trap's hint and explanation; an incident's question,
//!   explanation and hint; a chapter question and its explanation) against
//!   the lesson text taught so far in the master, up to and including the
//!   chapter: titles, summaries, idea files, example code, outputs, notes,
//!   panels, and the incident logs, notes and panels.
//! - **`questions`** (`tools/checar-lacunas-perguntas.js`): only the
//!   explanation (`why`) of a chapter question or incident, cut at its
//!   "Ponto extra" (extra point) tail, against the same lesson text plus
//!   the traps' explanations and the questions of the earlier chapters,
//!   and against the question's own text, options and code.
//!
//! A term is a backticked token or a CamelCase or `@Annotation` word, with
//! more than 3 characters (see [`terms`]). It is taught if the taught text
//! contains it, ignoring case. As in the Atlas, each master starts from
//! nothing: what another master taught does not count, unless a chapter
//! declares it in `prerequisites` (spec 6.6), which may name a master or
//! one chapter of a master on any track.
//!
//! Each language is checked on its own text; a language with no lesson or
//! no assessment text is skipped.
//!
//! Both checks run once per track of `quiz::checked_tracks` (ADR 035): Java
//! first, on the originals, then each track that one of the master's
//! variants is for, on what a player of that track reads (the chapter
//! variant, the code blocks and the question, trap and incident variants
//! of the track, with the original standing in where it has none). A gap
//! that the Java pass already found is reported once, as Java's. Marked
//! lesson panels, of the master or of a prerequisite, add a pass for each
//! marked track. A pass without a track (`Track::Core`) runs when there is
//! such a panel, or when some original text is read by none of the others.

use std::collections::{HashMap, HashSet};
use std::fmt;
use std::path::PathBuf;
use std::sync::LazyLock;

use lambdaria_shared::content::{Lang, Track};
use regex::Regex;
use serde::Deserialize;

use crate::lesson::{Chapter, ContentTree, FileRole, FlowStep, Master, PanelContent};
use crate::quiz::{
    self, MasterText, QuestionText, QuizMaster, QuizPanel, QuizTree, Source, TrackText,
};

/// Which of the two Atlas scripts found a gap.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum GapCheck {
    /// `checar-lacunas.js`: questions, traps and incidents against the
    /// lesson.
    Lessons,
    /// `checar-lacunas-perguntas.js`: explanations against the lesson and
    /// the earlier questions.
    Questions,
}

impl GapCheck {
    /// The name used in the baseline file and in messages.
    pub fn name(self) -> &'static str {
        match self {
            GapCheck::Lessons => "lessons",
            GapCheck::Questions => "questions",
        }
    }
}

impl fmt::Display for GapCheck {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

/// One term that a question, trap or incident uses before it is taught.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Gap {
    /// `<track>/<island>/<NN>-<master-id>`, as in both trees.
    pub master: String,
    /// The track whose pass found it: Java for the originals.
    pub track: Track,
    pub lang: Lang,
    pub check: GapCheck,
    /// The question id (`c1-q2`) or the trap or incident slot
    /// (`c1-trap-1`).
    pub id: String,
    pub term: String,
    /// The assessment language file that holds the text, and the line of
    /// its table.
    pub path: PathBuf,
    pub line: Option<usize>,
}

// ---------------------------------------------------------------------------
// Terms
// ---------------------------------------------------------------------------

/// A backticked span: `` `([^`]+)` `` in the Atlas.
static BACKTICKS: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"`([^`]+)`").expect("valid regex"));

/// A CamelCase word (`HashMap`), a lower camelCase word (`getId`) or an
/// annotation (`@Bean`), as a whole word. The Atlas regex runs in
/// JavaScript, where `\b` and `\w` know only ASCII letters, digits and `_`;
/// `(?-u:...)` gives the Rust regex the same ASCII meaning, so a word next
/// to an accented letter splits exactly where it does in the Atlas.
static IDENTIFIER: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"(?-u:\b)([A-Z][a-z0-9]+(?:[A-Z][a-z0-9]*)+|[a-z]+[A-Z](?-u:\w)*|@[A-Z](?-u:\w)+)(?-u:\b)",
    )
    .expect("valid regex")
});

/// Whether `c` belongs to a token inside backticks: the Atlas splits a
/// backticked span on anything that is not `[A-Za-z0-9_.@]`.
fn is_token_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || matches!(c, '_' | '.' | '@')
}

/// The technical terms of a text, as the Atlas `termos` function finds
/// them:
///
/// - each token of a backticked span (split on anything but letters,
///   digits, `_`, `.` and `@`) that is longer than 3 characters and has a
///   letter, without one final `.`;
/// - each CamelCase, camelCase or `@Annotation` word.
// Book ch. 8 (collections): a `HashSet` keeps each term once, however many
// times the text repeats it, as the Atlas `Set` does.
pub fn terms(text: &str) -> HashSet<String> {
    let mut found = HashSet::new();
    // Book ch. 13 (iterators and closures): each step is a closure applied
    // lazily: every backticked span, split into tokens, filtered, then
    // trimmed. `extend` pulls the items through the chain into the set.
    found.extend(
        BACKTICKS
            .captures_iter(text)
            .filter_map(|captures| captures.get(1))
            .flat_map(|span| span.as_str().split(|c: char| !is_token_char(c)))
            .filter(|token| token.len() > 3 && token.chars().any(|c| c.is_ascii_alphabetic()))
            .map(|token| token.strip_suffix('.').unwrap_or(token).to_string()),
    );
    found.extend(
        IDENTIFIER
            .captures_iter(text)
            .filter_map(|captures| captures.get(1))
            .map(|word| word.as_str().to_string()),
    );
    found
}

/// The "extra point" marker that starts the optional tail of an
/// explanation, which the `questions` check ignores.
fn extra_marker(lang: Lang) -> &'static str {
    match lang {
        Lang::Pt => "Ponto extra",
        Lang::En => "Extra point",
    }
}

/// The explanation up to its "extra point" tail, which the Atlas cuts with
/// `split(/Ponto extra/i)[0]` (ASCII case-insensitive).
fn before_extra(why: &str, lang: Lang) -> &str {
    let marker = extra_marker(lang);
    why.char_indices()
        .map(|(index, _)| index)
        .find(|&index| {
            why[index..]
                .get(..marker.len())
                .is_some_and(|start| start.eq_ignore_ascii_case(marker))
        })
        .map_or(why, |index| &why[..index])
}

// ---------------------------------------------------------------------------
// Taught text
// ---------------------------------------------------------------------------

/// Appends `text` to the taught text, after a space, as the Atlas joins
/// its pieces with `' '`. Terms never hold a space, so no term can match
/// across two pieces.
fn push(out: &mut String, text: &str) {
    out.push(' ');
    out.push_str(text);
}

/// The texts of a side panel, as the Atlas reads a `lado` entry: title,
/// caption, header and every text of its kind.
fn push_panel(
    out: &mut String,
    title: Option<&str>,
    caption: Option<&str>,
    content: &PanelContent,
) {
    for text in title.into_iter().chain(caption) {
        push(out, text);
    }
    match content {
        PanelContent::Text { lines } => lines.iter().for_each(|line| push(out, line)),
        PanelContent::List { items } => items.iter().for_each(|item| push(out, item)),
        PanelContent::Flow { steps } => {
            for step in steps {
                match step {
                    FlowStep::One(text) => push(out, text),
                    FlowStep::Parallel(texts) => texts.iter().for_each(|text| push(out, text)),
                }
            }
        }
        PanelContent::Table { header, rows } => {
            header
                .iter()
                .chain(rows.iter().flatten())
                .for_each(|cell| push(out, cell));
        }
        PanelContent::Bars { unit, items, .. } => {
            if let Some(unit) = unit {
                push(out, unit);
            }
            for bar in items {
                push(out, &bar.label);
                for text in bar.color.iter().chain(&bar.text) {
                    push(out, text);
                }
            }
        }
    }
}

fn push_quiz_panels(out: &mut String, panels: &[QuizPanel]) {
    for panel in panels {
        push_panel(
            out,
            panel.title.as_deref(),
            panel.caption.as_deref(),
            &panel.content,
        );
    }
}

/// One chapter of a master in one language, as a player on `track` reads
/// it: its lesson (or chapter variant) and, when the master has an
/// assessment half in that language, its assessment text.
struct ChapterView<'a> {
    track: Track,
    lesson: &'a Chapter,
    text: Option<&'a Source>,
    data: Option<&'a MasterText>,
    /// The chapter's questions, in `meta.toml` order.
    questions: Vec<(&'a str, &'a QuestionText)>,
}

/// The chapters of `master` in `lang` for a player on `track`, or `None`
/// if it has no lesson in that language.
fn chapters<'a>(
    master: &'a Master,
    quiz: Option<&'a QuizMaster>,
    lang: Lang,
    track: Track,
) -> Option<Vec<ChapterView<'a>>> {
    let lesson = master.lessons.get(&lang)?;
    let text = quiz.and_then(|quiz| quiz.texts.get(&lang));
    let views = lesson
        .chapters
        .iter()
        .zip(&master.meta.chapters)
        .map(|(chapter, meta)| ChapterView {
            track,
            lesson: chapter.for_track(track),
            text: text.map(|text| &text.source),
            data: text.map(|text| &text.data),
            questions: match (quiz, text) {
                (Some(quiz), Some(text)) => quiz
                    .questions
                    .iter()
                    .filter(|question| {
                        question.chapter == Some(meta.index) && question.asked_on(meta, track)
                    })
                    .filter_map(|question| {
                        let id = question.id.as_str();
                        let text = text.data.questions.get(id)?;
                        Some((id, text.for_track(track)))
                    })
                    .collect(),
                _ => Vec::new(),
            },
        })
        .collect();
    Some(views)
}

/// Appends what one chapter teaches: the title, the summary, every idea
/// and example file (code, output, notes, panels) and every incident's
/// log, notes and panels. The `questions` check also counts each trap's
/// explanation as taught; the trap's code never is.
fn push_taught(out: &mut String, chapter: &ChapterView, check: GapCheck) {
    push(out, &chapter.lesson.title);
    chapter
        .lesson
        .summary
        .iter()
        .for_each(|item| push(out, item));
    for file in &chapter.lesson.files {
        match &file.role {
            FileRole::Idea | FileRole::Example => {
                if let Some(block) = file.block_for(Some(chapter.track)) {
                    push(out, &block.code);
                    if let Some(output) = &block.output {
                        push(out, output);
                    }
                    block.notes.values().for_each(|note| push(out, note));
                }
                // Book ch. 13 (closures): a panel of another track teaches
                // nothing to a player of this one.
                let shown = file
                    .panels
                    .iter()
                    .filter(|panel| panel.track.is_none_or(|own| own == chapter.track));
                for panel in shown {
                    push_panel(
                        out,
                        panel.title.as_deref(),
                        panel.caption.as_deref(),
                        &panel.content,
                    );
                }
            }
            FileRole::QuizSlot(slot) => {
                let Some(data) = chapter.data else { continue };
                let track = chapter.track;
                if let Some(trap) = data.traps.get(slot) {
                    if check == GapCheck::Questions {
                        push(out, &trap.for_track(track).why);
                    }
                } else if let Some(incident) = data.incidents.get(slot) {
                    let incident = incident.for_track(track);
                    push(out, &incident.log);
                    incident.notes.values().for_each(|note| push(out, note));
                    push_quiz_panels(out, &incident.panels);
                }
            }
        }
    }
}

/// Appends a chapter's questions and explanations, which the `questions`
/// check counts as taught once the chapter is over.
fn push_questions(out: &mut String, chapter: &ChapterView) {
    for (_, question) in &chapter.questions {
        if let Some(q) = &question.q {
            push(out, q);
        }
        push(out, &question.why);
    }
}

// ---------------------------------------------------------------------------
// The checks
// ---------------------------------------------------------------------------

/// Every master of both trees by master id, for the prerequisites.
type ById<'a> = HashMap<&'a str, (&'a Master, Option<&'a QuizMaster>)>;

/// Finds every gap of both checks, in every language, sorted by master,
/// language, check, id and term.
pub fn find(content: &ContentTree, quiz: &QuizTree) -> Vec<Gap> {
    // Book ch. 8 (collections): `HashMap`s from the path and from the id
    // to the master, built once, so each lookup below is direct.
    let by_key: HashMap<&str, &QuizMaster> = quiz
        .masters
        .iter()
        .map(|master| (master.key.as_str(), master))
        .collect();
    let mut by_id: ById = HashMap::new();
    let mut pairs = Vec::new();
    for island in content.tracks.iter().flat_map(|track| &track.islands) {
        for master in &island.masters {
            let key = format!("{}/{}", island.key(), master.folder());
            let quiz_master = by_key.get(key.as_str()).copied();
            by_id.insert(master.meta.id.as_str(), (master, quiz_master));
            if let Some(quiz_master) = quiz_master {
                pairs.push((master, quiz_master));
            }
        }
    }

    let mut gaps = Vec::new();
    for (master, quiz_master) in pairs {
        // Book ch. 13 (iterators): the same two checks, once per track the
        // master has variants for; each pass reads that track's versions.
        let mut tracks = quiz::checked_tracks(master, quiz_master);
        // A prerequisite's marked panel teaches only some of the players
        // of this master, so it needs the same passes.
        for prerequisite in master.meta.chapters.iter().flat_map(|c| &c.prerequisites) {
            let id = prerequisite
                .split_once('#')
                .map_or(prerequisite.as_str(), |(id, _)| id);
            if let Some(&(required, _)) = by_id.get(id) {
                quiz::add_panel_passes(&mut tracks, required);
            }
        }
        for track in tracks {
            for &lang in quiz_master.texts.keys() {
                for check in [GapCheck::Lessons, GapCheck::Questions] {
                    let pass = Pass { lang, check, track };
                    master_gaps(master, quiz_master, pass, &by_id, &mut gaps);
                }
            }
        }
    }
    // A gap of another track's pass that Java's also found is the same
    // finding: it is kept once, as Java's.
    let java: HashSet<(String, Lang, GapCheck, String, String)> = gaps
        .iter()
        .filter(|gap| gap.track == Track::Java)
        .map(|gap| {
            (
                gap.master.clone(),
                gap.lang,
                gap.check,
                gap.id.clone(),
                gap.term.clone(),
            )
        })
        .collect();
    gaps.retain(|gap| {
        gap.track == Track::Java
            || !java.contains(&(
                gap.master.clone(),
                gap.lang,
                gap.check,
                gap.id.clone(),
                gap.term.clone(),
            ))
    });
    gaps.sort();
    gaps
}

/// One run of one check: its language, which check, and the track whose
/// versions it reads.
#[derive(Debug, Clone, Copy)]
struct Pass {
    lang: Lang,
    check: GapCheck,
    track: Track,
}

/// One item to test: its table and id in the language file, the text whose
/// terms must be taught, and the text that may also hold them (the
/// `questions` check only).
struct Item<'a> {
    table: &'static str,
    id: &'a str,
    text: String,
    context: String,
}

/// The items one check tests in a chapter.
fn items<'a>(chapter: &ChapterView<'a>, check: GapCheck, lang: Lang) -> Vec<Item<'a>> {
    let mut items = Vec::new();
    let Some(data) = chapter.data else {
        return items;
    };
    let join = |texts: &[&str]| texts.join(" ");
    for file in &chapter.lesson.files {
        let FileRole::QuizSlot(slot) = &file.role else {
            continue;
        };
        // Book ch. 19 (patterns): a tuple pattern picks the arm from the
        // check and from what the slot holds at once.
        let track = chapter.track;
        let trap = data.traps.get(slot).map(|trap| trap.for_track(track));
        let incident = data.incidents.get(slot).map(|i| i.for_track(track));
        match (check, trap, incident) {
            (GapCheck::Lessons, Some(trap), _) => items.push(Item {
                table: "traps",
                id: slot,
                text: join(&[&trap.hint, &trap.why]),
                context: String::new(),
            }),
            (GapCheck::Lessons, None, Some(incident)) => items.push(Item {
                table: "incidents",
                id: slot,
                text: join(&[
                    &incident.q,
                    &incident.why,
                    incident.hint.as_deref().unwrap_or(""),
                ]),
                context: String::new(),
            }),
            (GapCheck::Questions, None, Some(incident)) => {
                let mut context = incident.q.clone();
                incident
                    .options
                    .iter()
                    .for_each(|option| push(&mut context, option));
                items.push(Item {
                    table: "incidents",
                    id: slot,
                    text: before_extra(&incident.why, lang).to_string(),
                    context,
                });
            }
            _ => {}
        }
    }
    for &(id, question) in &chapter.questions {
        let q = question.q.as_deref().unwrap_or("");
        let item = match check {
            GapCheck::Lessons => Item {
                table: "questions",
                id,
                text: join(&[q, &question.why]),
                context: String::new(),
            },
            GapCheck::Questions => {
                let mut context = q.to_string();
                question
                    .options
                    .iter()
                    .for_each(|option| push(&mut context, option));
                if let Some(code) = &question.code {
                    push(&mut context, code);
                }
                Item {
                    table: "questions",
                    id,
                    text: before_extra(&question.why, lang).to_string(),
                    context,
                }
            }
        };
        items.push(item);
    }
    items
}

/// Appends what the chapter's prerequisites teach: the whole master for
/// `"<master-id>"`, one chapter for `"<master-id>#<index>"`. An unknown
/// master or chapter adds nothing; `check` reports the bad form.
fn push_prerequisites(out: &mut String, prerequisites: &[String], pass: Pass, by_id: &ById) {
    let Pass { lang, check, track } = pass;
    for prerequisite in prerequisites {
        let (id, index) = match prerequisite.split_once('#') {
            Some((id, index)) => (id, index.parse::<u8>().ok()),
            None => (prerequisite.as_str(), None),
        };
        let Some(&(master, quiz)) = by_id.get(id) else {
            continue;
        };
        let Some(views) = chapters(master, quiz, lang, track) else {
            continue;
        };
        for (view, meta) in views.iter().zip(&master.meta.chapters) {
            if index.is_none_or(|index| index == meta.index) {
                push_taught(out, view, check);
                if check == GapCheck::Questions {
                    push_questions(out, view);
                }
            }
        }
    }
}

/// Runs one check on one master in one language, as the Atlas script runs
/// it on one master file: the taught text grows chapter by chapter, and
/// each chapter's items are tested once the whole chapter is in.
fn master_gaps(master: &Master, quiz: &QuizMaster, pass: Pass, by_id: &ById, gaps: &mut Vec<Gap>) {
    let Pass { lang, check, track } = pass;
    let Some(views) = chapters(master, Some(quiz), lang, track) else {
        return;
    };
    let mut taught = String::new();
    for (view, meta) in views.iter().zip(&master.meta.chapters) {
        push_prerequisites(&mut taught, &meta.prerequisites, pass, by_id);
        push_taught(&mut taught, view, check);
        let lower = taught.to_lowercase();
        for item in items(view, check, lang) {
            let context = item.context.to_lowercase();
            // Book ch. 13 (iterators and closures): the closure borrows
            // `lower` and `context` to keep only the terms found in neither.
            let mut new: Vec<String> = terms(&item.text)
                .into_iter()
                .filter(|term| {
                    let term = term.to_lowercase();
                    !lower.contains(&term) && !context.contains(&term)
                })
                .collect();
            new.sort();
            let source = view.text;
            gaps.extend(new.into_iter().map(|term| Gap {
                master: quiz.key.clone(),
                track,
                lang,
                check,
                id: item.id.to_string(),
                term,
                path: source.map(|source| source.path.clone()).unwrap_or_default(),
                line: source.and_then(|source| source.table_line(item.table, item.id)),
            }));
        }
        if check == GapCheck::Questions {
            push_questions(&mut taught, view);
        }
    }
}

/// `(findings, terms)` of one check in one language, counted as the Atlas
/// scripts print them: a finding is a question, trap or incident with at
/// least one new term. `gaps` must be sorted, as [`find`] returns them.
pub fn counts(gaps: &[Gap], lang: Lang, check: GapCheck) -> (usize, usize) {
    let selected: Vec<&Gap> = gaps
        .iter()
        .filter(|gap| gap.lang == lang && gap.check == check)
        .collect();
    let mut items: Vec<(&str, &str)> = selected
        .iter()
        .map(|gap| (gap.master.as_str(), gap.id.as_str()))
        .collect();
    items.dedup();
    (items.len(), selected.len())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sorted(text: &str) -> Vec<String> {
        let mut found: Vec<String> = terms(text).into_iter().collect();
        found.sort();
        found
    }

    // Book ch. 11 (tests): unit tests sit next to the private functions
    // they test, in a `tests` module compiled only by `cargo test`.
    #[test]
    fn finds_terms_like_the_atlas() {
        // Backticked tokens: split on other characters, longer than 3, one
        // final dot dropped; short or digit-only tokens are skipped.
        assert_eq!(
            sorted("Use `map.get(key)` and `a.b`, `1234`, `pom.xml.` here."),
            ["map.get", "pom.xml"]
        );
        // CamelCase, camelCase and annotations, whole words only.
        assert_eq!(
            sorted("A HashMap, getId, HTTPServer, Hash."),
            ["HashMap", "getId"]
        );
        // JavaScript's `\b` is ASCII-only: an accented letter splits words,
        // and `@` starts an annotation only right after a word character.
        assert_eq!(sorted("inicializaçãoTardia"), ["oTardia"]);
        assert_eq!(sorted("x@Inject and @Bean"), ["@Inject"]);
        assert_eq!(sorted("`@Bean`"), ["@Bean"]);
    }

    #[test]
    fn cuts_the_extra_point_tail() {
        assert_eq!(before_extra("Um. Ponto extra: mais.", Lang::Pt), "Um. ");
        assert_eq!(before_extra("Um. PONTO EXTRA: mais.", Lang::Pt), "Um. ");
        assert_eq!(before_extra("Ação. Extra point: more.", Lang::En), "Ação. ");
        assert_eq!(before_extra("Sem cauda.", Lang::Pt), "Sem cauda.");
    }
}
