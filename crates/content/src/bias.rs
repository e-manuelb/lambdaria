//! The length-bias gate of `check-quiz`: a player must not be able to guess
//! the right option by its length. Per island and language, the right option
//! may be the longest one in at most 45% of the items, and the shortest one
//! in at most 45%.
//!
//! An island that was already over is recorded in
//! `lambdaria-quiz/checks/length-bias-baseline.toml` and may only get
//! better. Nothing here prints or stores an option or an item id: only
//! islands, languages, counts and percentages.

use std::collections::BTreeMap;
use std::fmt;
use std::path::Path;

use lambdaria_shared::content::Lang;
use serde::Deserialize;

use crate::check::Report;
use crate::error::{ContentError, ErrorKind};
use crate::lesson::{read_file, toml_error};
use crate::quiz::{QuizTree, TrackText};

/// Where the baseline lives, relative to the `lambdaria-quiz` root.
pub const BIAS_BASELINE: &str = "checks/length-bias-baseline.toml";

/// The limit, in percent. Exactly this much passes.
const LIMIT_PERCENT: u64 = 45;
/// Islands with fewer items are too small to judge.
const MIN_ITEMS: u64 = 20;
/// Items with fewer options are skipped (two options have no middle).
const MIN_OPTIONS: usize = 3;
/// The credit of one item. When `n` options tie for longest, each gets
/// `ITEM / n`. 27720 divides by every number up to 12, so the sums stay
/// whole numbers and "exactly 45%" needs no floating point.
const ITEM: u64 = 27_720;

/// Which end of the lengths the right option sits at.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Direction {
    Longest,
    Shortest,
}

impl Direction {
    const ALL: [Direction; 2] = [Direction::Longest, Direction::Shortest];
}

// Book ch. 10 (traits): implementing `Display` lets `{direction}` in a
// format string print the word the baseline file uses.
impl fmt::Display for Direction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Direction::Longest => "longest",
            Direction::Shortest => "shortest",
        })
    }
}

/// The counts of one island in one language.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Measure {
    /// `<track>/<island>`.
    pub island: String,
    pub lang: Lang,
    pub items: u64,
    /// In units of `ITEM`.
    longest: u64,
    shortest: u64,
}

impl Measure {
    /// How many items have the right option as the longest, ties shared.
    pub fn longest_count(&self) -> f64 {
        self.longest as f64 / ITEM as f64
    }

    fn units(&self, direction: Direction) -> u64 {
        match direction {
            Direction::Longest => self.longest,
            Direction::Shortest => self.shortest,
        }
    }

    /// Whether this direction breaks the rule.
    fn over(&self, direction: Direction) -> bool {
        self.items >= MIN_ITEMS && self.units(direction) * 100 > LIMIT_PERCENT * self.items * ITEM
    }

    /// The percentage in hundredths (4750 is 47.50%), rounded up so that a
    /// recorded value always covers the measure it came from.
    fn hundredths(&self, direction: Direction) -> u64 {
        (self.units(direction) * 10_000).div_ceil(self.items * ITEM)
    }

    /// Adds one item: its options and the index of the right one.
    fn add(&mut self, options: &[String], answer: u8) {
        if options.len() < MIN_OPTIONS {
            return;
        }
        // Book ch. 8 (strings): `len` counts bytes; `chars().count()` counts
        // characters, so an accent does not make an option "longer".
        let lengths: Vec<usize> = options.iter().map(|o| o.chars().count()).collect();
        let Some(&right) = lengths.get(usize::from(answer)) else {
            return; // a bad index is another check's error
        };
        self.items += 1;
        let share = |extreme: Option<&usize>| match extreme {
            Some(&extreme) if extreme == right => {
                ITEM / lengths.iter().filter(|&&n| n == extreme).count() as u64
            }
            _ => 0,
        };
        self.longest += share(lengths.iter().max());
        self.shortest += share(lengths.iter().min());
    }
}

/// Counts every island and language of the quiz: chapter questions and
/// incidents, each track variant as one more item. Boss items are not in an
/// island folder and are not counted.
pub fn measure(quiz: &QuizTree) -> Vec<Measure> {
    // Book ch. 8 (hash maps): a `BTreeMap` is a map that also keeps its keys
    // sorted, so the report comes out in the same order every run.
    let mut found: BTreeMap<(&str, Lang), Measure> = BTreeMap::new();
    for master in &quiz.masters {
        // `<track>/<island>/<master>` without the last part.
        let Some((island, _)) = master.key.rsplit_once('/') else {
            continue;
        };
        for (&lang, text) in &master.texts {
            // Book ch. 8 (the entry API): make the island's counter the first
            // time it is seen, then keep adding to it.
            let measure = found.entry((island, lang)).or_insert_with(|| Measure {
                island: island.to_string(),
                lang,
                items: 0,
                longest: 0,
                shortest: 0,
            });
            for question in &master.questions {
                let Some(words) = text.data.questions.get(question.id.as_str()) else {
                    continue;
                };
                if let Some(answer) = question.kind.answer() {
                    measure.add(&words.options, answer);
                }
                for variant in &question.variants {
                    if let Some(answer) = variant.kind.answer() {
                        let words = words.for_track(variant.track);
                        measure.add(&words.options, answer);
                    }
                }
            }
            for incident in &master.incidents {
                let Some(words) = text.data.incidents.get(&incident.slot) else {
                    continue;
                };
                measure.add(&words.options, incident.answer);
                for variant in &incident.variants {
                    measure.add(&words.for_track(variant.track).options, variant.answer);
                }
            }
        }
    }
    found.into_values().collect()
}

/// One known finding: the highest percentage an island is allowed.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Entry {
    island: String,
    lang: Lang,
    direction: Direction,
    percent: f64,
}

impl Entry {
    fn key(&self) -> (&str, Lang, Direction) {
        (&self.island, self.lang, self.direction)
    }

    fn hundredths(&self) -> u64 {
        (self.percent * 100.0).round() as u64
    }
}

#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
struct BaselineFile {
    #[serde(default)]
    islands: Vec<Entry>,
}

/// Reads the baseline; `None` when the quiz has no such file.
// Book ch. 9 (error handling): `Result<Option<_>, _>` keeps the three cases
// apart: a baseline, no file at all, and a file that cannot be used.
fn load(quiz_dir: &Path) -> Result<Option<BaselineFile>, ContentError> {
    let path = quiz_dir.join(BIAS_BASELINE);
    if !path.exists() {
        return Ok(None);
    }
    let mut errors = Vec::new();
    let Some(text) = read_file(&path, &mut errors) else {
        // `read_file` pushes exactly one error when it gives no text.
        return Err(errors.remove(0));
    };
    toml::from_str(&text)
        .map(Some)
        .map_err(|err| toml_error(&path, &text, 1, &err))
}

/// `12` or `9.50`: ties make halves and thirds.
fn count(units: u64) -> String {
    if units.is_multiple_of(ITEM) {
        (units / ITEM).to_string()
    } else {
        format!("{:.2}", units as f64 / ITEM as f64)
    }
}

fn percent(hundredths: u64) -> String {
    format!("{}.{:02}", hundredths / 100, hundredths % 100)
}

fn describe(measure: &Measure, direction: Direction) -> String {
    format!(
        "length bias: {} ({}): the right option is the {direction} in {} of {} items ({}%)",
        measure.island,
        measure.lang,
        count(measure.units(direction)),
        measure.items,
        percent(measure.hundredths(direction)),
    )
}

/// The gate: every island over the limit must be in the baseline and no
/// worse than recorded, and every baseline entry must still be needed.
pub fn check(quiz: &QuizTree) -> Report {
    let mut report = Report::default();
    let path = quiz.root.join(BIAS_BASELINE);
    let baseline = match load(&quiz.root) {
        Ok(baseline) => baseline.unwrap_or_default(),
        Err(error) => {
            report.errors.push(error);
            return report;
        }
    };
    // Book ch. 10 (lifetimes): `allowed` borrows island names from both the
    // baseline and the measures, so both are bound before it to outlive it.
    let measures = measure(quiz);
    let mut allowed = BTreeMap::new();
    for entry in &baseline.islands {
        if allowed.insert(entry.key(), entry.hundredths()).is_some() {
            let id = format!("{} ({}) {}", entry.island, entry.lang, entry.direction);
            report.error(
                &path,
                None,
                ErrorKind::Duplicate {
                    what: "length-bias baseline entry",
                    id,
                },
            );
        }
    }
    for measure in &measures {
        for direction in Direction::ALL {
            if !measure.over(direction) {
                continue;
            }
            // `remove` leaves in `allowed` only the entries nobody needed.
            let limit = allowed.remove(&(measure.island.as_str(), measure.lang, direction));
            let now = measure.hundredths(direction);
            let what = describe(measure, direction);
            let folder = quiz.root.join(&measure.island);
            match limit {
                None => report.error(
                    folder,
                    None,
                    ErrorKind::Structure(format!("{what}; the limit is {LIMIT_PERCENT}%")),
                ),
                Some(limit) if now > limit => report.error(
                    folder,
                    None,
                    ErrorKind::Structure(format!(
                        "{what}; the baseline allows {}%",
                        percent(limit)
                    )),
                ),
                Some(limit) if now < limit => report.warning(
                    &path,
                    None,
                    ErrorKind::Structure(format!(
                        "{what}; its baseline value {}% can be lowered",
                        percent(limit)
                    )),
                ),
                Some(_) => {}
            }
        }
    }
    for (island, lang, direction) in allowed.into_keys() {
        report.error(
            &path,
            None,
            ErrorKind::Structure(format!(
                "stale length-bias baseline entry: {island} ({lang}) {direction} is no longer over the limit; remove it"
            )),
        );
    }
    report
}

/// `check-quiz --write-bias-baseline`. With no file yet, records every island
/// over the limit. With a file, it only removes entries and lowers values: a
/// new island never enters, and a value never goes up. Returns the number of
/// entries written.
pub fn write_baseline(quiz: &QuizTree) -> Result<usize, ContentError> {
    let old = load(&quiz.root)?;
    let mut text = HEADER.to_string();
    let mut written = 0;
    for measure in measure(quiz) {
        for direction in Direction::ALL {
            if !measure.over(direction) {
                continue;
            }
            let now = measure.hundredths(direction);
            let value = match &old {
                None => now,
                Some(old) => {
                    let key = (measure.island.as_str(), measure.lang, direction);
                    match old.islands.iter().find(|entry| entry.key() == key) {
                        Some(entry) => now.min(entry.hundredths()),
                        None => continue,
                    }
                }
            };
            text.push_str(&format!(
                "\n[[islands]]\nisland = \"{}\"\nlang = \"{}\"\ndirection = \"{direction}\"\npercent = {}\n",
                measure.island,
                measure.lang,
                percent(value),
            ));
            written += 1;
        }
    }
    let path = quiz.root.join(BIAS_BASELINE);
    let io_error =
        |err: std::io::Error| ContentError::new(&path, None, ErrorKind::Io(err.to_string()));
    std::fs::create_dir_all(quiz.root.join("checks")).map_err(io_error)?;
    std::fs::write(&path, text).map_err(io_error)?;
    Ok(written)
}

const HEADER: &str = "\
# Islands whose right option was already the longest, or the shortest, in
# more than 45% of the items. `check-quiz` fails when a value gets worse.
# Values only go down, and a new island never enters this file.
#
# Written by `lambdaria-content check-quiz --write-bias-baseline`.
";
