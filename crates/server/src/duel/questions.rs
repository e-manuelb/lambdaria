//! What two players may be asked (M6 Task 5).
//!
//! [`Bank`] is built once from a content version: it keeps the versions of
//! the questions that fit a duel, so their words are not counted again.
//! [`topics`] narrows it to what two given players have both studied, and
//! [`draw`] deals the rounds, each player's in their language and with the
//! options in their own order.
//!
//! It is pure: random numbers are passed in, and it does no I/O. None of
//! its errors or `Debug` texts holds a question, a key or an option.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::sync::Arc;

use lambdaria_content::bundle::{Assessment, MasterAssessment, QuestionItem};
use lambdaria_content::duel::{fits, required_chapter};
use lambdaria_shared::content::{Lang, MasterId, Track};
use lambdaria_shared::duel::{MIN_TOPICS, ROUNDS, Side};
use lambdaria_shared::lesson::Outline;
use lambdaria_shared::progress::{self, Progress};
use lambdaria_shared::study::{Pick, QuestionView};

use crate::study::{self, Question, Rng};

/// A master is a topic only with at least this many questions for the two.
pub(crate) const MIN_QUESTIONS: usize = 3;

/// The questions of a content version that fit a duel, by master.
pub(crate) struct Bank {
    // Book ch. 8 (maps): looked up by master id, without scanning.
    masters: BTreeMap<MasterId, Vec<Entry>>,
}

/// One question: its original and its track variants, each `None` when
/// that version does not fit a duel.
struct Entry {
    chapter: Option<u8>,
    // Book ch. 15 (`Arc`): a topic shares a question with the bank instead
    // of copying its texts.
    original: Option<Arc<QuestionItem>>,
    variants: Vec<(Track, Option<Arc<QuestionItem>>)>,
}

impl Bank {
    pub(crate) fn new(assessment: &Assessment) -> Bank {
        let masters = assessment
            .masters
            .iter()
            .map(|master| (master.master.clone(), entries(master)))
            .collect();
        Bank { masters }
    }
}

impl fmt::Debug for Bank {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Bank")
            .field("masters", &self.masters.len())
            .finish_non_exhaustive()
    }
}

fn entries(master: &MasterAssessment) -> Vec<Entry> {
    // Book ch. 13 (closures): `then` wraps the version only when it fits.
    let fitting = |item: QuestionItem| fits(&item).then(|| Arc::new(item));
    master
        .questions
        .iter()
        .map(|item| Entry {
            chapter: item.chapter,
            original: fitting(item.for_track(None)),
            variants: item
                .variants
                .iter()
                .map(|v| (v.track, fitting(item.for_track(Some(v.track)))))
                .collect(),
        })
        .collect()
}

impl Entry {
    /// The version two players get: the variant of the track they share,
    /// else the original, so both always read the same question.
    fn version(&self, shared: Option<Track>) -> Option<&Arc<QuestionItem>> {
        let variant =
            shared.and_then(|track| self.variants.iter().find(|(other, _)| *other == track));
        // Book ch. 6 (`match` on `Option`): a variant that does not fit
        // does not fall back to the original, which these two never read.
        match variant {
            Some((_, item)) => item.as_ref(),
            None => self.original.as_ref(),
        }
    }
}

/// One of the two players, as the choice of questions sees them.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Duelist<'a> {
    pub(crate) progress: &'a Progress,
    /// The track chosen at first login, which picks variants (ADR 035).
    pub(crate) track: Option<Track>,
}

/// A master both players finished, with the questions they may get.
#[derive(Clone)]
pub(crate) struct Topic {
    pub(crate) master: MasterId,
    questions: Vec<Arc<QuestionItem>>,
}

impl fmt::Debug for Topic {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Topic")
            .field("master", &self.master)
            .field("questions", &self.questions.len())
            .finish()
    }
}

/// The topics of a duel between `a` and `b`, in the outline's order: the
/// masters both finished with at least [`MIN_QUESTIONS`] questions from a
/// required chapter, neutral or of a track both know.
pub(crate) fn topics(outline: &Outline, bank: &Bank, a: Duelist, b: Duelist) -> Vec<Topic> {
    let done = |player: Duelist, master: &MasterId| {
        progress::master_done(outline, player.progress, master)
    };
    // Book ch. 8 (sets): the tracks in which each of the two finished some
    // master, not necessarily the same one.
    let known: BTreeSet<Track> = outline
        .tracks
        .iter()
        .filter(|track| {
            let finished = |player| {
                track
                    .islands
                    .iter()
                    .flat_map(|island| &island.masters)
                    .any(|master| done(player, &master.id))
            };
            finished(a) && finished(b)
        })
        .map(|track| track.track)
        .collect();
    let allowed = |tag: &str| {
        tag == "neutral" || Track::from_id(tag).is_some_and(|track| known.contains(&track))
    };
    let shared = a.track.filter(|&track| b.track == Some(track));

    outline
        .tracks
        .iter()
        .flat_map(|track| &track.islands)
        .flat_map(|island| &island.masters)
        .filter(|master| done(a, &master.id) && done(b, &master.id))
        .filter_map(|master| {
            let questions: Vec<Arc<QuestionItem>> = bank
                .masters
                .get(&master.id)?
                .iter()
                .filter(|entry| required_chapter(entry.chapter, master.required_chapters))
                .filter_map(|entry| entry.version(shared))
                .filter(|item| allowed(&item.tag))
                .cloned()
                .collect();
            (questions.len() >= MIN_QUESTIONS).then(|| Topic {
                master: master.id.clone(),
                questions,
            })
        })
        .collect()
}

/// Why no rounds could be dealt.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum DrawError {
    /// Fewer than [`MIN_TOPICS`] topics.
    TooFewTopics,
    /// The topics do not have [`ROUNDS`] questions between them.
    TooFewQuestions,
    /// A question has no text in a player's language nor in Portuguese.
    MissingText,
}

impl fmt::Display for DrawError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            DrawError::TooFewTopics => "too few topics for a duel",
            DrawError::TooFewQuestions => "too few questions for a duel",
            DrawError::MissingText => "a duel question has no text",
        })
    }
}

// Book ch. 9 (errors): the trait lets `?` and logs treat it as an error.
impl std::error::Error for DrawError {}

/// One round: the same question for both players.
pub(crate) struct Round {
    pub(crate) master: MasterId,
    /// For side A and side B.
    dealt: [Dealt; 2],
}

/// The question as one player got it.
struct Dealt {
    question: Question,
    /// This player's order of the options (see [`Rng::order`]).
    order: Vec<u8>,
}

impl Round {
    fn dealt(&self, side: Side) -> &Dealt {
        let [a, b] = &self.dealt;
        match side {
            Side::A => a,
            Side::B => b,
        }
    }

    /// The question as `side` sees it. Never the key.
    pub(crate) fn view(&self, side: Side) -> QuestionView {
        let dealt = self.dealt(side);
        dealt.question.view(&dealt.order)
    }

    /// Whether `pick` is one of the options `side` was shown.
    pub(crate) fn offers(&self, side: Side, pick: Pick) -> bool {
        let dealt = self.dealt(side);
        dealt.question.offers(&dealt.order, pick)
    }

    /// Whether `side`'s `pick` is right.
    pub(crate) fn judge(&self, side: Side, pick: Pick) -> bool {
        let dealt = self.dealt(side);
        dealt.question.judge(&dealt.order, pick).is_some()
    }

    /// The explanation in `side`'s language, for after the duel.
    pub(crate) fn why(&self, side: Side) -> &str {
        self.dealt(side).question.why()
    }
}

impl fmt::Debug for Round {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Round")
            .field("master", &self.master)
            .finish_non_exhaustive()
    }
}

/// Deals [`ROUNDS`] questions with no repeats, going round `topics` in a
/// random order. `langs` are side A's and side B's.
pub(crate) fn draw(
    topics: &[Topic],
    langs: [Lang; 2],
    rng: &mut Rng,
) -> Result<Vec<Round>, DrawError> {
    if topics.len() < MIN_TOPICS {
        return Err(DrawError::TooFewTopics);
    }
    // Book ch. 8 (vectors): one queue of questions per topic, each shuffled,
    // and the queues shuffled too.
    let queues: Vec<(&MasterId, Vec<&QuestionItem>)> = rng
        .order(topics.len())
        .into_iter()
        .map(|i| {
            let topic = &topics[usize::from(i)];
            let questions = rng
                .order(topic.questions.len())
                .into_iter()
                .map(|j| topic.questions[usize::from(j)].as_ref())
                .collect();
            (&topic.master, questions)
        })
        .collect();
    let rounds = usize::from(ROUNDS);
    let longest = queues.iter().map(|(_, queue)| queue.len()).max();
    // Book ch. 13 (iterators): pass `n` takes the `n`th question of every
    // queue that still has one; `take` stops at the last round. Iterators
    // are lazy, so nothing past it is visited.
    let drawn: Vec<(&MasterId, &QuestionItem)> = (0..longest.unwrap_or(0))
        .flat_map(|n| {
            queues
                .iter()
                .filter_map(move |(master, queue)| Some((*master, *queue.get(n)?)))
        })
        .take(rounds)
        .collect();
    if drawn.len() < rounds {
        return Err(DrawError::TooFewQuestions);
    }

    let mut deal = |item: &QuestionItem, lang: Lang| {
        let question = study::question(item, lang).map_err(|_| DrawError::MissingText)?;
        let order = rng.order(question.options());
        Ok::<Dealt, DrawError>(Dealt { question, order })
    };
    // Book ch. 9 (`?` and collecting `Result`s): the first error ends the
    // whole draw.
    drawn
        .into_iter()
        .map(|(master, item)| {
            Ok(Round {
                master: master.clone(),
                dealt: [deal(item, langs[0])?, deal(item, langs[1])?],
            })
        })
        .collect()
}

#[cfg(test)]
mod tests;
