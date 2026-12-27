//! The length-bias gate of `check-quiz`: a player must not be able to guess
//! the right option by its length. Per island and language, the right option
//! may be the longest one in at most 45% of the items, the shortest one in at
//! most 45%, and one of middle length in at most 45%.
//!
//! The three are shares of one whole. Sort an item's options by length,
//! breaking ties at random: the right one ends up first, last or in between,
//! with chances that add up to 1.
//!
//! An island is measured once per track, on the items a player of that track
//! is asked, and judged by its worst track (ADR 035).
//!
//! An island that was already over is recorded in
//! `lambdaria-quiz/checks/length-bias-baseline.toml` (longest and shortest) or
//! `length-middle-baseline.toml` (middle) and fails when it gets worse than
//! its value. Nothing here prints or stores an option or an item id: only
//! islands, languages, counts and percentages.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::path::Path;

use lambdaria_shared::content::{Lang, Track};
use lambdaria_shared::lesson::asked_in_version;
use serde::Deserialize;

use crate::check::Report;
use crate::cross::track_suffix;
use crate::error::{ContentError, ErrorKind};
use crate::lesson::{ContentTree, is_present, read_file, toml_error};
use crate::quiz::{QuizMaster, QuizTree, TrackText};

/// Where the longest and shortest baseline lives, relative to the
/// `lambdaria-quiz` root.
pub const BIAS_BASELINE: &str = "checks/length-bias-baseline.toml";
/// Where the middle baseline lives. It is a file of its own because a tool
/// that does not know the middle direction rejects it in the file above.
pub const MIDDLE_BASELINE: &str = "checks/length-middle-baseline.toml";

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

/// Where the right option sits among the lengths.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Direction {
    Longest,
    Shortest,
    Middle,
}

impl Direction {
    const ALL: [Direction; 3] = [Direction::Longest, Direction::Shortest, Direction::Middle];
}

/// One baseline file and the directions it may hold.
struct BaselineSpec {
    path: &'static str,
    directions: &'static [Direction],
    header: &'static str,
}

const BASELINES: [BaselineSpec; 2] = [
    BaselineSpec {
        path: BIAS_BASELINE,
        directions: &[Direction::Longest, Direction::Shortest],
        header: HEADER,
    },
    BaselineSpec {
        path: MIDDLE_BASELINE,
        directions: &[Direction::Middle],
        header: MIDDLE_HEADER,
    },
];

// Book ch. 10 (traits): implementing `Display` lets `{direction}` in a
// format string print the word the baseline file uses.
impl fmt::Display for Direction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Direction::Longest => "longest",
            Direction::Shortest => "shortest",
            Direction::Middle => "middle",
        })
    }
}

/// The tracks each chapter has its own version for, keyed by master folder
/// (`<track>/<island>/<NN>-<master-id>`) and chapter index.
pub type ChapterTracks = BTreeMap<(String, u8), Vec<Track>>;

/// Reads the chapter variants from the lessons: the gate needs them to know
/// which questions a track is asked.
pub fn chapter_tracks(content: &ContentTree) -> ChapterTracks {
    let mut found = ChapterTracks::new();
    for island in content.tracks.iter().flat_map(|track| &track.islands) {
        for master in &island.masters {
            let key = format!("{}/{}", island.key(), master.folder());
            for chapter in &master.meta.chapters {
                if !chapter.variants.is_empty() {
                    found.insert((key.clone(), chapter.index), chapter.variant_tracks());
                }
            }
        }
    }
    found
}

/// The counts of one island in one language, as one track sees it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Measure {
    /// `<track>/<island>`.
    pub island: String,
    pub lang: Lang,
    /// Java's view is the originals.
    pub track: Track,
    pub items: u64,
    /// In units of `ITEM`.
    longest: u64,
    shortest: u64,
    middle: u64,
}

impl Measure {
    /// How many items have the right option as the longest, ties shared.
    pub fn longest_count(&self) -> f64 {
        self.longest as f64 / ITEM as f64
    }

    /// How many items have the right option at a middle length, ties shared.
    pub fn middle_count(&self) -> f64 {
        self.middle as f64 / ITEM as f64
    }

    fn units(&self, direction: Direction) -> u64 {
        match direction {
            Direction::Longest => self.longest,
            Direction::Shortest => self.shortest,
            Direction::Middle => self.middle,
        }
    }

    /// Whether this direction breaks the rule.
    fn over(&self, direction: Direction) -> bool {
        self.items >= MIN_ITEMS && self.units(direction) * 100 > LIMIT_PERCENT * self.items * ITEM
    }

    /// Whether the share of this view is higher than `other`'s.
    fn worse_than(&self, other: &Measure, direction: Direction) -> bool {
        // Cross-multiplying compares two fractions without dividing.
        self.units(direction) * other.items > other.units(direction) * self.items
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
        let longest = share(lengths.iter().max());
        let shortest = share(lengths.iter().min());
        self.longest += longest;
        self.shortest += shortest;
        // What the two ends did not take. It cannot go below zero: with all
        // `n >= 3` options tied, each end takes `ITEM / n`.
        self.middle += ITEM - longest - shortest;
    }
}

/// The tracks an island looks different to: Java first, which sees the
/// originals, then every track with a variant of a question, an incident or
/// a chapter.
fn views(masters: &[&QuizMaster], chapters: &ChapterTracks) -> Vec<Track> {
    let mut found = BTreeSet::new();
    for master in masters {
        for question in &master.questions {
            found.extend(question.variants.iter().map(|variant| variant.track));
        }
        for incident in &master.incidents {
            found.extend(incident.variants.iter().map(|variant| variant.track));
        }
        // Book ch. 8 (maps): a `BTreeMap` with tuple keys can be searched
        // by range: every chapter index of this one master.
        let of_master = (master.key.clone(), 0)..=(master.key.clone(), u8::MAX);
        found.extend(chapters.range(of_master).flat_map(|(_, tracks)| tracks));
    }
    found.remove(&Track::Java);
    std::iter::once(Track::Java).chain(found).collect()
}

/// Adds what a player of `measure.track` is asked by one master: its
/// variant where an item has one, the original elsewhere.
fn add_master(measure: &mut Measure, master: &QuizMaster, chapters: &ChapterTracks) {
    let track = measure.track;
    let Some(text) = master.texts.get(&measure.lang) else {
        return;
    };
    for question in &master.questions {
        // The rule of the lessons (`asked_in_version`): in a chapter with a
        // version for this track, only that version's questions.
        let variants = question
            .chapter
            .and_then(|chapter| chapters.get(&(master.key.clone(), chapter)))
            .map_or(&[][..], Vec::as_slice);
        let shown = variants.contains(&track).then_some(track);
        if !asked_in_version(question.tag.track(), variants, shown) {
            continue;
        }
        let (kind, ..) = question.for_track(track);
        if let (Some(answer), Some(words)) =
            (kind.answer(), text.data.questions.get(question.id.as_str()))
        {
            measure.add(&words.for_track(track).options, answer);
        }
    }
    for incident in &master.incidents {
        let answer = incident
            .variant(track)
            .map_or(incident.answer, |variant| variant.answer);
        if let Some(words) = text.data.incidents.get(&incident.slot) {
            measure.add(&words.for_track(track).options, answer);
        }
    }
}

/// Counts every island, language and track of the quiz. Boss items are not
/// in an island folder and are not counted.
pub fn measure(quiz: &QuizTree, chapters: &ChapterTracks) -> Vec<Measure> {
    // Book ch. 8 (hash maps): a `BTreeMap` is a map that also keeps its keys
    // sorted, so the report comes out in the same order every run.
    let mut islands: BTreeMap<&str, Vec<&QuizMaster>> = BTreeMap::new();
    for master in &quiz.masters {
        // `<track>/<island>/<master>` without the last part.
        if let Some((island, _)) = master.key.rsplit_once('/') {
            // Book ch. 8 (the entry API): make the island's list the first
            // time it is seen, then keep adding to it.
            islands.entry(island).or_default().push(master);
        }
    }
    let mut found = Vec::new();
    for (island, masters) in islands {
        for lang in Lang::ALL {
            if !masters.iter().any(|m| m.texts.contains_key(&lang)) {
                continue;
            }
            for track in views(&masters, chapters) {
                let mut measure = Measure {
                    island: island.to_string(),
                    lang,
                    track,
                    items: 0,
                    longest: 0,
                    shortest: 0,
                    middle: 0,
                };
                for master in &masters {
                    add_master(&mut measure, master, chapters);
                }
                found.push(measure);
            }
        }
    }
    found
}

/// For each island, language and direction over the limit, its worst view.
fn worst_over(measures: &[Measure]) -> BTreeMap<(&str, Lang, Direction), &Measure> {
    // Book ch. 10 (lifetimes): the map borrows names and measures from
    // `measures`; the elided lifetime ties the result to that slice.
    let mut worst: BTreeMap<_, &Measure> = BTreeMap::new();
    for measure in measures {
        for direction in Direction::ALL {
            if !measure.over(direction) {
                continue;
            }
            let key = (measure.island.as_str(), measure.lang, direction);
            let kept = worst.entry(key).or_insert(measure);
            if measure.worse_than(kept, direction) {
                *kept = measure;
            }
        }
    }
    worst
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

/// Reads one baseline file; `None` when the quiz has no such file.
// Book ch. 9 (error handling): `Result<Option<_>, _>` keeps the three cases
// apart: a baseline, no file at all, and a file that cannot be used.
fn load(quiz_dir: &Path, file: &str) -> Result<Option<BaselineFile>, ContentError> {
    let path = quiz_dir.join(file);
    if !is_present(&path) {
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
    let place = match direction {
        Direction::Longest => "the longest",
        Direction::Shortest => "the shortest",
        Direction::Middle => "of middle length",
    };
    format!(
        "length bias: {} ({}): the right option is {place} in {} of {} items ({}%){}",
        measure.island,
        measure.lang,
        count(measure.units(direction)),
        measure.items,
        percent(measure.hundredths(direction)),
        track_suffix(measure.track),
    )
}

/// The gate: every island over the limit must be in the baseline and no
/// worse than recorded, and every baseline entry must still be needed.
pub fn check(quiz: &QuizTree, chapters: &ChapterTracks) -> Report {
    let mut report = Report::default();
    let mut baselines = Vec::new();
    for spec in &BASELINES {
        match load(&quiz.root, spec.path) {
            Ok(file) => baselines.push((spec, file.unwrap_or_default())),
            Err(error) => report.errors.push(error),
        }
    }
    // A file that cannot be read would turn its entries into new findings.
    if !report.errors.is_empty() {
        return report;
    }
    // Book ch. 10 (lifetimes): `allowed` borrows island names from both the
    // baselines and the measures, so both are bound before it to outlive it.
    let measures = measure(quiz, chapters);
    let mut allowed = BTreeMap::new();
    for (spec, baseline) in &baselines {
        let path = quiz.root.join(spec.path);
        for entry in &baseline.islands {
            let id = format!("{} ({}) {}", entry.island, entry.lang, entry.direction);
            if !spec.directions.contains(&entry.direction) {
                report.error(
                    &path,
                    None,
                    ErrorKind::Structure(format!(
                        "length-bias baseline entry {id}: this direction belongs in the other baseline file"
                    )),
                );
                continue;
            }
            // A value the writer can never produce was typed by hand.
            if !(LIMIT_PERCENT * 100 + 1..=10_000).contains(&entry.hundredths()) {
                report.error(
                    &path,
                    None,
                    ErrorKind::Structure(format!(
                        "length-bias baseline entry {id}: its value must be above {LIMIT_PERCENT} and at most 100"
                    )),
                );
            }
            if allowed.insert(entry.key(), entry.hundredths()).is_some() {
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
    }
    for (key, measure) in worst_over(&measures) {
        let (_, _, direction) = key;
        // `remove` leaves in `allowed` only the entries nobody needed.
        let limit = allowed.remove(&key);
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
                ErrorKind::Structure(format!("{what}; the baseline allows {}%", percent(limit))),
            ),
            Some(limit) if now < limit => report.warning(
                quiz.root.join(file_of(direction)),
                None,
                ErrorKind::Structure(format!(
                    "{what}; its baseline value {}% can be lowered",
                    percent(limit)
                )),
            ),
            Some(_) => {}
        }
    }
    for (island, lang, direction) in allowed.into_keys() {
        report.error(
            quiz.root.join(file_of(direction)),
            None,
            ErrorKind::Structure(format!(
                "stale length-bias baseline entry: {island} ({lang}) {direction} is no longer over the limit; remove it"
            )),
        );
    }
    report
}

/// The baseline file that records `direction`.
fn file_of(direction: Direction) -> &'static str {
    match direction {
        Direction::Longest | Direction::Shortest => BIAS_BASELINE,
        Direction::Middle => MIDDLE_BASELINE,
    }
}

/// `check-quiz --write-bias-baseline`. A baseline file that does not exist yet
/// records every island over its limit. One that exists only loses entries and
/// gets lower values: a new island never enters, and a value never goes up.
/// Returns the number of entries written to both files.
pub fn write_baseline(quiz: &QuizTree, chapters: &ChapterTracks) -> Result<usize, ContentError> {
    // Both are read before either is written, so a broken file changes nothing.
    // Book ch. 13 (iterators): `collect` into a `Result` stops at the first
    // error.
    let olds = BASELINES
        .iter()
        .map(|spec| load(&quiz.root, spec.path))
        .collect::<Result<Vec<_>, _>>()?;
    let measures = measure(quiz, chapters);
    let worst = worst_over(&measures);
    let mut written = 0;
    for (spec, old) in BASELINES.iter().zip(olds) {
        let mut text = spec.header.to_string();
        for (&key, measure) in &worst {
            let (island, lang, direction) = key;
            if !spec.directions.contains(&direction) {
                continue;
            }
            let now = measure.hundredths(direction);
            let value = match &old {
                None => now,
                Some(old) => match old.islands.iter().find(|entry| entry.key() == key) {
                    Some(entry) => now.min(entry.hundredths()),
                    None => continue,
                },
            };
            text.push_str(&format!(
                "\n[[islands]]\nisland = \"{island}\"\nlang = \"{lang}\"\ndirection = \"{direction}\"\npercent = {}\n",
                percent(value),
            ));
            written += 1;
        }
        let path = quiz.root.join(spec.path);
        let io_error =
            |err: std::io::Error| ContentError::new(&path, None, ErrorKind::Io(err.to_string()));
        std::fs::create_dir_all(quiz.root.join("checks")).map_err(io_error)?;
        std::fs::write(&path, text).map_err(io_error)?;
    }
    Ok(written)
}

const HEADER: &str = "\
# Islands whose right option was already the longest, or the shortest, in
# more than 45% of the items, as the worst track sees them. `check-quiz`
# fails when an island gets worse than its value. The writer only lowers
# values and never adds an island once this file exists; review any change
# made to it by hand.
#
# Written by `lambdaria-content check-quiz --write-bias-baseline`.
";

const MIDDLE_HEADER: &str = "\
# Islands whose right option was already of middle length, neither the longest
# nor the shortest, in more than 45% of the items, as the worst track sees
# them. `check-quiz` fails when an island gets worse than its value. The writer
# only lowers values and never adds an island once this file exists; review any
# change made to it by hand.
#
# Written by `lambdaria-content check-quiz --write-bias-baseline`.
";
