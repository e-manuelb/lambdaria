//! `lambdaria-content pair`: a seeded random sample of an island's
//! questions, with each question's PT and EN text paired line by line, for
//! QA's translation parity sample. The same seed always gives the same
//! sample, so a QA verdict can name the seed and anyone can repeat it.
//!
//! This prints question text, so it is a local tool for QA; CI never runs
//! it (ADR 015: CI logs print ids and counts only).

use lambdaria_shared::content::Lang;

use crate::quiz::{Question, QuestionKind, QuestionText, QuizMaster, QuizTree};

/// A tiny deterministic random number generator (SplitMix64).
///
/// Written by hand instead of adding the `rand` crate: QA only needs a
/// repeatable shuffle, which takes a dozen lines, and one dependency less
/// is less to build and audit. Not for anything that must be unpredictable.
struct SplitMix64 {
    state: u64,
}

impl SplitMix64 {
    fn new(seed: u64) -> SplitMix64 {
        SplitMix64 { state: seed }
    }

    fn next_u64(&mut self) -> u64 {
        // `wrapping_*` makes the overflow explicit: in Rust, plain `+` and
        // `*` that overflow panic in debug builds.
        self.state = self.state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// A number in `0..n`. The modulo has a tiny bias, which does not
    /// matter for picking a sample. `n` must not be 0.
    fn below(&mut self, n: usize) -> usize {
        // `usize` is at most 64 bits on the platforms Rust supports, so
        // both conversions are lossless.
        (self.next_u64() % n as u64) as usize
    }
}

/// Picks `n` questions (or all, if there are fewer) of the island at
/// `island` (`<track>/<island>`), in a random order given by `seed`.
/// Only masters that already have EN text count: an island translated in
/// batches would otherwise show untranslated questions as "(missing)".
pub fn sample<'a>(
    quiz: &'a QuizTree,
    island: &str,
    n: usize,
    seed: u64,
) -> Result<Vec<(&'a QuizMaster, &'a Question)>, String> {
    let prefix = format!("{island}/");
    let mut pool: Vec<(&QuizMaster, &Question)> = quiz
        .masters
        .iter()
        .filter(|master| master.key.starts_with(&prefix))
        .filter(|master| master.texts.contains_key(&Lang::En))
        .flat_map(|master| {
            master
                .questions
                .iter()
                .map(move |question| (master, question))
        })
        .collect();
    if pool.is_empty() {
        return Err(format!("no translated questions under `{island}`"));
    }
    // A partial Fisher-Yates shuffle: position `i` gets a random item from
    // the ones not picked yet.
    let mut rng = SplitMix64::new(seed);
    let n = n.min(pool.len());
    for i in 0..n {
        let j = i + rng.below(pool.len() - i);
        pool.swap(i, j);
    }
    pool.truncate(n);
    Ok(pool)
}

/// The sample as text: one block per question, starting with a `== ` line
/// (path, id, type, answer key, tag), then each part of the question as a
/// `PT |` line with its `EN |` line right under it.
pub fn render(quiz: &QuizTree, island: &str, n: usize, seed: u64) -> Result<String, String> {
    let blocks: Vec<String> = sample(quiz, island, n, seed)?
        .into_iter()
        .map(|(master, question)| render_one(master, question))
        .collect();
    Ok(blocks.join("\n"))
}

fn render_one(master: &QuizMaster, question: &Question) -> String {
    let key = match question.kind {
        QuestionKind::Choice { answer } | QuestionKind::Complete { answer } => {
            format!("answer {answer}")
        }
        QuestionKind::Bug { line } => format!("line {line}"),
    };
    let mut out = format!(
        "== {} {} ({}, {key}, {})\n",
        master.key,
        question.id,
        question.kind.name(),
        question.tag
    );
    let text = |lang: Lang| -> Option<&QuestionText> {
        master
            .texts
            .get(&lang)
            .and_then(|text| text.data.questions.get(question.id.as_str()))
    };
    let (pt, en) = (text(Lang::Pt), text(Lang::En));

    pair_row(
        &mut out,
        "q",
        pt.and_then(|t| t.q.as_deref()),
        en.and_then(|t| t.q.as_deref()),
    );
    let options = pt
        .map_or(0, |t| t.options.len())
        .max(en.map_or(0, |t| t.options.len()));
    for i in 0..options {
        pair_row(&mut out, &format!("[{i}]"), option(pt, i), option(en, i));
    }
    for i in 0..code_lines(pt).max(code_lines(en)) {
        pair_row(
            &mut out,
            &format!("{:>3}", i + 1),
            code_line(pt, i),
            code_line(en, i),
        );
    }
    pair_row(
        &mut out,
        "why",
        pt.map(|t| t.why.as_str()),
        en.map(|t| t.why.as_str()),
    );
    out
}

/// Option `i` of a question's text, if both exist.
// Book ch. 10 (lifetimes): with one reference parameter, the elision rules
// give the returned `&str` the lifetime of `text`: it borrows from it. A
// closure gets no such rule for its return value, which is why these are
// small functions and not closures inside `render_one`.
fn option(text: Option<&QuestionText>, i: usize) -> Option<&str> {
    text.and_then(|t| t.options.get(i)).map(String::as_str)
}

/// Line `i` (from 0) of a question's code, if it exists.
fn code_line(text: Option<&QuestionText>, i: usize) -> Option<&str> {
    text.and_then(|t| t.code.as_deref())
        .and_then(|code| code.lines().nth(i))
}

fn code_lines(text: Option<&QuestionText>) -> usize {
    text.and_then(|t| t.code.as_deref())
        .map_or(0, |code| code.lines().count())
}

/// One part of a question: the PT line, then the EN line under it.
fn pair_row(out: &mut String, label: &str, pt: Option<&str>, en: Option<&str>) {
    let missing = "(missing)";
    out.push_str(&format!("{label:<5} PT | {}\n", pt.unwrap_or(missing)));
    out.push_str(&format!("{:<5} EN | {}\n", "", en.unwrap_or(missing)));
}
