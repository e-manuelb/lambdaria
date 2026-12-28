//! A study session: one chapter of one master, judged on the server
//! (M3 Task 10, ADR 030).
//!
//! The session is pure: it reads the outline, the lesson and the master's
//! assessment it is given, and answers each study message with the frames
//! to send or a refusal. It does no I/O; the connection (`ws.rs`) loads
//! and saves progress, and sends the frames.
//!
//! What it guarantees (Review Focus 1 and 2):
//! - a trap, an incident or a question reaches the client only when the
//!   player gets to it, one at a time;
//! - a question's options are shuffled for each asking, and the session
//!   keeps the order, so a `Pick::Option` is the index as shown;
//! - a right option, a bug line or a filled-in code line is never sent
//!   before the player answered it right;
//! - a chapter is finished only when every slot and every question was
//!   answered right in this session.
//!
//! A spaced review (M3 Task 12, ADR 031) is a session too: no slots, and
//! up to three questions drawn from different required chapters, asked
//! and judged exactly as a chapter's. It passes only with zero wrong
//! answers.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use lambdaria_content::bundle::{
    AnswerKey, IncidentItemText, MasterAssessment, QuestionItem, QuestionItemText, TrapItemText,
};
use lambdaria_content::quiz;
use lambdaria_shared::circle::StudyStep;
use lambdaria_shared::content::{IslandRef, Lang, MasterId, QuestionId, SlotId, Track};
use lambdaria_shared::lesson::{FileRoleView, LessonView, MasterOutline, Outline};
use lambdaria_shared::moderation::QuestionPlace;
use lambdaria_shared::progress::{self, ChapterProgress, Progress};
use lambdaria_shared::protocol::ServerMsg;
use lambdaria_shared::review;
use lambdaria_shared::study::{Nature, Pick, QuestionView, SlotView, StudyRefusal};

/// The blank of a `complete` question's code, filled by the right option.
pub const BLANK: &str = "____";

/// Who is studying.
#[derive(Debug, Clone, Copy)]
pub enum Player<'a> {
    /// A guest, with the progress of this connection (what its valid
    /// receipts and the chapters finished here say, ADR 031); only the
    /// first island of each track.
    Guest(&'a Progress),
    /// A signed-in account, with its progress and the track it chose at
    /// first login (M2), which picks the variants it is asked (ADR 035).
    Account {
        progress: &'a Progress,
        track: Option<Track>,
    },
}

impl Player<'_> {
    /// The track whose variants this player gets: the account's; `None`
    /// for a guest, who gets the originals.
    pub fn track(&self) -> Option<Track> {
        match self {
            Player::Guest(_) => None,
            Player::Account { track, .. } => *track,
        }
    }
}

/// A small random number generator for shuffling options (SplitMix64).
///
/// Shuffling needs no secret randomness, only an order the client cannot
/// guess in advance; the connection seeds it from the operating system.
/// The tests seed it with a fixed number, so they are exact.
#[derive(Debug, Clone)]
pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Rng {
        Rng(seed)
    }

    pub(crate) fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// A random order of `0..n`: `order[shown]` is the content's index of
    /// the option shown at `shown`.
    pub(crate) fn order(&mut self, n: usize) -> Vec<u8> {
        // Book ch. 8 (vectors): the permutation is a `Vec` the session
        // keeps; `Pick::Option(i)` is looked up in it with `get(i)`, which
        // gives `None` for an index the player was never shown.
        let mut order: Vec<u8> = (0..n).filter_map(|i| u8::try_from(i).ok()).collect();
        // Fisher-Yates: swap each position, from the last one down, with
        // a random one at or before it.
        for i in (1..order.len()).rev() {
            let j = (self.next_u64() % (i as u64 + 1)) as usize;
            order.swap(i, j);
        }
        order
    }
}

/// One chapter, or one review, being studied.
#[derive(Debug)]
pub struct Session {
    master: MasterId,
    mode: Mode,
    slots: Vec<Slot>,
    questions: Vec<Question>,
    /// The question asked now; `None` before the first one.
    asked: Option<Asked>,
    /// What the player is on now, for a request for help (M7).
    spot: Spot,
    rng: Rng,
}

/// What the player of a session is on: the last thing they opened or were
/// asked.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Spot {
    /// No trap, incident or question on screen.
    Reading,
    /// Into `Session::slots`.
    Slot(usize),
    /// Into `Session::questions`.
    Question(usize),
}

/// Where in a chapter a player is, as the session on the server has it.
/// Two equal places are the same step: two traps of one chapter are not,
/// although both are shown as [`StudyStep::Trap`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Place {
    pub(crate) master: MasterId,
    pub(crate) chapter: u8,
    pub(crate) step: StudyStep,
    spot: Spot,
}

/// What the session is for.
// Book ch. 6 (enums with data): a chapter knows its index, a review its
// ladder step, how many answers were wrong and the chapters they came
// from; a `match` on the mode gets only the data of the kind it is.
#[derive(Debug, Clone)]
enum Mode {
    Chapter {
        chapter: u8,
        extra: bool,
    },
    Review {
        step: u8,
        errors: u32,
        /// The chapters with a wrong answer, sorted, each once.
        missed: BTreeSet<u8>,
    },
}

/// A trap or an incident of the chapter.
#[derive(Debug)]
struct Slot {
    id: SlotId,
    item: SlotItem,
    opened: bool,
    solved: bool,
}

/// A slot's key and its text in the player's language.
#[derive(Debug)]
enum SlotItem {
    Trap {
        line: u16,
        lang: String,
        nature: Option<Nature>,
        /// The track variant's own file name, if it has one.
        name: Option<String>,
        text: TrapItemText,
    },
    Incident {
        answer: u8,
        name: Option<String>,
        text: IncidentItemText,
    },
}

/// A chapter question (or a boss's phase 2 item, `boss.rs`), its key and
/// its text in the player's language.
pub(crate) struct Question {
    id: QuestionId,
    /// In a review, the master's chapter the question came from.
    // Book ch. 6 (Option): a chapter session and a boss leave it `None`.
    chapter: Option<u8>,
    key: AnswerKey,
    lang: Option<String>,
    nature: Option<Nature>,
    text: QuestionItemText,
    /// The track of the variant this is, `None` for the original question.
    variant: Option<Track>,
    /// The language of `text`: Portuguese when the player's is missing.
    text_lang: Lang,
}

/// Which question a player saw, for a report about it (ADR 050): what the
/// server showed, not what the player says they saw. It has neither the
/// answer nor whether they got it right.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Served {
    pub place: QuestionPlace,
    /// The master's id, or the boss's.
    pub source: String,
    pub question: QuestionId,
    /// `None` for the original question.
    pub variant: Option<Track>,
    pub lang: Lang,
}

// Book ch. 10 (traits): written by hand instead of derived, so printing a
// fight or a session never shows a question's key or its explanation.
impl fmt::Debug for Question {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Question")
            .field("id", &self.id)
            .finish_non_exhaustive()
    }
}

/// The question asked now.
#[derive(Debug)]
struct Asked {
    /// Into `Session::questions`.
    index: usize,
    /// This asking's order of the options (see [`Rng::order`]).
    order: Vec<u8>,
    solved: bool,
}

/// A chapter that may be recorded: every slot and question was answered
/// right.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finished {
    pub master: MasterId,
    pub chapter: u8,
    pub extra: bool,
}

/// A review whose questions were all answered right in the end.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reviewed {
    pub master: MasterId,
    /// No answer was wrong.
    pub passed: bool,
    /// The ladder step after this review.
    pub step: u8,
    /// Days until the next review.
    pub due_in_days: u32,
    pub needs_review: bool,
    /// The chapters with a wrong answer, sorted, each once; empty when
    /// the review passed.
    pub missed: Vec<u8>,
}

impl Reviewed {
    /// The `ReviewDone` frame.
    pub fn done(&self) -> ServerMsg {
        ServerMsg::ReviewDone {
            master: self.master.clone(),
            passed: self.passed,
            next_due_in_days: self.due_in_days,
            missed: self.missed.clone(),
        }
    }
}

/// What recording a finished chapter changes.
#[derive(Debug, Clone, PartialEq)]
pub struct Recorded {
    /// The master's chapters after this one.
    pub chapters: ChapterProgress,
    /// Whether every required chapter of the master is done now.
    pub master_done: bool,
    /// The progress after this chapter.
    pub progress: Progress,
    /// The `ChapterDone` frame.
    pub done: ServerMsg,
}

/// Starts chapter `chapter` of `lesson`'s master for `player`, or says why
/// not.
///
/// - The master must be in the outline, its island open for this player
///   (Task 9's rules), and a guest may play only the first island of each
///   track.
/// - Chapter k needs chapters 1..k-1 done; the extra chapter needs every
///   required chapter. A chapter already done can be taken again.
/// - Every trap, incident and question of the chapter needs its key and a
///   text, in `lang` or in Portuguese.
// Book ch. 9 (recoverable errors): a refusal is the `Err` of a `Result`,
// so the caller cannot use a session that was refused, and `?` passes the
// reason up from the helpers.
pub fn start(
    outline: &Outline,
    lesson: &LessonView,
    assessment: Option<&MasterAssessment>,
    player: Player<'_>,
    lang: Lang,
    chapter: u8,
    rng: Rng,
) -> Result<Session, StudyRefusal> {
    let (master, progress) = may_study(outline, &lesson.master, player)?;
    let track = player.track();
    let chapter_view = lesson
        .chapters
        .iter()
        .find(|view| view.index == chapter)
        .ok_or(StudyRefusal::Locked)?;
    // The version the player sees: a language-bound chapter's variant for
    // the player's track, else the chapter. Its slots are the ones asked.
    let view = chapter_view.for_track(track);
    let done = progress
        .chapters
        .get(&master.id)
        .copied()
        .unwrap_or_default();
    let in_order = if view.extra {
        done.required_done >= master.required_chapters
    } else {
        done.required_done >= chapter.saturating_sub(1)
    };
    if !in_order {
        return Err(StudyRefusal::OutOfOrder);
    }

    let slots = view
        .files
        .iter()
        .filter_map(|file| Some((file, file.slot.clone()?)))
        .map(|(file, id)| {
            let item = slot_item(assessment, file.role, &file.lang, &id, lang, track)?;
            Ok(Slot {
                id,
                item,
                opened: false,
                solved: false,
            })
        })
        .collect::<Result<Vec<Slot>, StudyRefusal>>()?;
    let questions = assessment
        .map(|master| master.chapter_questions(chapter_view, track))
        .unwrap_or_default()
        .iter()
        .map(|item| {
            let variant = assessment.and_then(|master| master.variant_track(&item.id, track));
            question(item, lang, variant)
        })
        .collect::<Result<Vec<Question>, StudyRefusal>>()?;
    Ok(Session {
        master: master.id.clone(),
        mode: Mode::Chapter {
            chapter,
            extra: view.extra,
        },
        slots,
        questions,
        asked: None,
        spot: Spot::Reading,
        rng,
    })
}

/// Whether `player` may study `master`: its island is open to them, and for
/// a guest it is one of the first islands. A chapter and a lesson circle ask
/// this same question. Returns the master and the player's progress.
// Book ch. 10 (lifetimes): the two results borrow from two different
// arguments, so each has a lifetime of its own.
pub(crate) fn may_study<'o, 'p>(
    outline: &'o Outline,
    master: &MasterId,
    player: Player<'p>,
) -> Result<(&'o MasterOutline, &'p Progress), StudyRefusal> {
    let (island, master) = find_master(outline, master).ok_or(StudyRefusal::Locked)?;
    let progress = match player {
        Player::Guest(progress) => {
            if !progress::guest_may_play(outline, island) {
                return Err(StudyRefusal::SignInToPlay);
            }
            progress
        }
        Player::Account { progress, .. } => progress,
    };
    if !progress::open_islands(outline, progress).contains(island) {
        return Err(StudyRefusal::Locked);
    }
    Ok((master, progress))
}

/// Starts a review of `lesson`'s master, on ladder step `step`, for an
/// account on `track`, or says why not. The caller has already checked
/// that the player is an account and that the master's review is due
/// (both need the database).
///
/// Up to [`review::REVIEW_QUESTIONS`] questions are drawn as the Atlas
/// does: the required chapters (never the extra one) in a random order,
/// each with its questions in a random order, then one question from each
/// chapter in turn until there are enough. So they come from different
/// chapters whenever the master has enough chapters, and a master with
/// fewer questions gets fewer.
///
/// Each chapter's questions are the ones a chapter session would ask the
/// player (`MasterAssessment::chapter_questions`): the track's variants
/// keep their question's id, so the same draw gives the same ids on every
/// track, and so does the review ladder.
pub fn start_review(
    lesson: &LessonView,
    assessment: Option<&MasterAssessment>,
    lang: Lang,
    track: Option<Track>,
    step: u8,
    mut rng: Rng,
) -> Result<Session, StudyRefusal> {
    let assessment = assessment.ok_or(StudyRefusal::AssessmentUnavailable)?;
    // Each question keeps the index of its chapter, for the review's results.
    let chapters: Vec<Vec<(u8, QuestionItem)>> = lesson
        .chapters
        .iter()
        .filter(|chapter| !chapter.extra)
        .map(|chapter| {
            assessment
                .chapter_questions(chapter, track)
                .into_iter()
                .map(|item| (chapter.index, item))
                .collect()
        })
        .collect();
    let drawn = draw_questions(&chapters, review::REVIEW_QUESTIONS, &mut rng);
    if drawn.is_empty() {
        return Err(StudyRefusal::AssessmentUnavailable);
    }
    let questions = drawn
        .into_iter()
        .map(|(chapter, item)| {
            let variant = assessment.variant_track(&item.id, track);
            Ok(Question {
                chapter: Some(chapter),
                ..question(&item, lang, variant)?
            })
        })
        .collect::<Result<Vec<Question>, StudyRefusal>>()?;
    Ok(Session {
        master: lesson.master.clone(),
        mode: Mode::Review {
            step,
            errors: 0,
            missed: BTreeSet::new(),
        },
        slots: Vec::new(),
        questions,
        asked: None,
        spot: Spot::Reading,
        rng,
    })
}

/// Up to `count` questions from `chapters`, one chapter at a time: the
/// chapters in a random order, each with its questions in a random order,
/// then one question from each in turn until there are enough. Fewer when
/// the chapters have fewer; never the same one twice.
// Book ch. 10 (generics): the draw only moves the questions around, so it
// works for any `T` that can be cloned. A review draws pairs of a chapter's
// index and a question; the group fight (`boss/group.rs`), plain references.
pub(crate) fn draw_questions<T: Clone>(chapters: &[Vec<T>], count: usize, rng: &mut Rng) -> Vec<T> {
    // Book ch. 8 (vectors): one queue of questions per chapter, each
    // shuffled, and the queues shuffled too.
    let mut queues: Vec<Vec<&T>> = Vec::new();
    for i in rng.order(chapters.len()) {
        let items = &chapters[usize::from(i)];
        let queue = rng
            .order(items.len())
            .into_iter()
            .map(|j| &items[usize::from(j)])
            .collect();
        queues.push(queue);
    }
    let mut drawn: Vec<T> = Vec::new();
    // Book ch. 3 (loops): each round takes the next question of every
    // queue that still has one; the loop ends with enough questions, or
    // when a round finds none left.
    let mut round = 0;
    while drawn.len() < count {
        let next: Vec<&T> = queues
            .iter()
            .filter_map(|queue| queue.get(round).copied())
            .collect();
        if next.is_empty() {
            break;
        }
        let room = count - drawn.len();
        drawn.extend(next.into_iter().take(room).cloned());
        round += 1;
    }
    drawn
}

/// A question with its key and its text in `lang` (or Portuguese). `item`
/// is already the player's version; `variant` says which one that is.
pub(crate) fn question(
    item: &QuestionItem,
    lang: Lang,
    variant: Option<Track>,
) -> Result<Question, StudyRefusal> {
    Ok(Question {
        id: item.id.clone(),
        chapter: None,
        key: item.key,
        lang: item.lang.clone(),
        nature: item.nature.map(nature),
        text: in_lang(&item.texts, lang)
            .ok_or(StudyRefusal::AssessmentUnavailable)?
            .clone(),
        variant,
        // The same fallback as `in_lang`.
        text_lang: if item.texts.contains_key(&lang) {
            lang
        } else {
            Lang::Pt
        },
    })
}

/// The key and text of the slot `id`, a trap or an incident.
fn slot_item(
    assessment: Option<&MasterAssessment>,
    role: FileRoleView,
    file_lang: &str,
    id: &SlotId,
    lang: Lang,
    track: Option<Track>,
) -> Result<SlotItem, StudyRefusal> {
    let missing = StudyRefusal::AssessmentUnavailable;
    let assessment = assessment.ok_or(missing)?;
    // Book ch. 6 (match): only traps and incidents have slots; an idea or
    // an example with one would be a content error the checks catch.
    match role {
        FileRoleView::Trap => {
            let trap = assessment
                .traps
                .iter()
                .find(|trap| trap.slot == id.as_str())
                .ok_or(missing)?;
            // Book ch. 6 (`Option` and `match`): the track's variant, with
            // its own line, language, file name (if it names one) and
            // text, or the trap itself, which keeps the lesson file's name.
            let (line, code_lang, name, texts) = match trap.variant(track) {
                Some(variant) => (
                    variant.line,
                    variant.lang.as_str(),
                    variant.name.clone(),
                    &variant.texts,
                ),
                None => (trap.line, file_lang, None, &trap.texts),
            };
            Ok(SlotItem::Trap {
                line,
                lang: code_lang.to_string(),
                nature: trap.nature.map(nature),
                name,
                text: in_lang(texts, lang).ok_or(missing)?.clone(),
            })
        }
        FileRoleView::Incident => {
            let incident = assessment
                .incidents
                .iter()
                .find(|incident| incident.slot == id.as_str())
                .ok_or(missing)?;
            let (answer, name, texts) = match incident.variant(track) {
                Some(variant) => (variant.answer, variant.name.clone(), &variant.texts),
                None => (incident.answer, None, &incident.texts),
            };
            Ok(SlotItem::Incident {
                answer,
                name,
                text: in_lang(texts, lang).ok_or(missing)?.clone(),
            })
        }
        FileRoleView::Idea | FileRoleView::Example => Err(missing),
    }
}

/// The text in `lang`, or in Portuguese when `lang` has none.
pub(crate) fn in_lang<T>(texts: &BTreeMap<Lang, T>, lang: Lang) -> Option<&T> {
    texts.get(&lang).or_else(|| texts.get(&Lang::Pt))
}

fn nature(nature: quiz::Nature) -> Nature {
    match nature {
        quiz::Nature::Practice => Nature::Practice,
        quiz::Nature::Security => Nature::Security,
    }
}

/// The master `id` and its island.
pub(crate) fn find_master<'a>(
    outline: &'a Outline,
    id: &MasterId,
) -> Option<(&'a IslandRef, &'a MasterOutline)> {
    outline
        .tracks
        .iter()
        .flat_map(|track| &track.islands)
        .find_map(|island| {
            let master = island.masters.iter().find(|master| &master.id == id)?;
            Some((&island.island, master))
        })
}

impl Session {
    /// The `ChapterStarted` frame, or `ReviewStarted` for a review.
    pub fn started(&self) -> ServerMsg {
        let questions = u8::try_from(self.questions.len()).unwrap_or(u8::MAX);
        match self.mode {
            Mode::Chapter { chapter, .. } => ServerMsg::ChapterStarted {
                master: self.master.clone(),
                chapter,
                slots: self.slots.iter().map(|slot| slot.id.clone()).collect(),
                questions,
            },
            Mode::Review { .. } => ServerMsg::ReviewStarted {
                master: self.master.clone(),
                questions,
            },
        }
    }

    /// Where the player of a chapter is; `None` for a review, which is
    /// not shared (M7).
    pub(crate) fn place(&self) -> Option<Place> {
        let Mode::Chapter { chapter, .. } = self.mode else {
            return None;
        };
        // Book ch. 6 (match): every spot has its step, and the compiler
        // refuses a new one that is not handled here.
        let step = match self.spot {
            Spot::Reading => StudyStep::Reading,
            Spot::Slot(at) => match self.slots[at].item {
                SlotItem::Trap { .. } => StudyStep::Trap,
                SlotItem::Incident { .. } => StudyStep::Incident,
            },
            Spot::Question(at) => StudyStep::Question {
                n: u8::try_from(at + 1).unwrap_or(u8::MAX),
            },
        };
        Some(Place {
            master: self.master.clone(),
            chapter,
            step,
            spot: self.spot,
        })
    }

    /// Shows the trap or incident `id` of this chapter. It may be opened
    /// again (a reload of the IDE), even once solved.
    pub fn open_slot(&mut self, id: &SlotId) -> Result<ServerMsg, StudyRefusal> {
        let at = self.slot_at(id).ok_or(StudyRefusal::NotAsked)?;
        let slot = &mut self.slots[at];
        slot.opened = true;
        // Looking back at a solved one is not moving on.
        if !slot.solved {
            self.spot = Spot::Slot(at);
        }
        let view = match &slot.item {
            SlotItem::Trap {
                lang,
                nature,
                name,
                text,
                ..
            } => SlotView::Trap {
                code: text.code.clone(),
                lang: lang.clone(),
                nature: *nature,
                // The bundle already made these `PanelView`s with
                // `content::view::panel_content`, the same as a lesson's
                // panels. They are teaching aids: no kind of panel has a
                // field for a line, an option, a hint or a why.
                panels: text.panels.clone(),
                name: name.clone(),
            },
            SlotItem::Incident { name, text, .. } => SlotView::Incident {
                log: text.log.clone(),
                // The notes are keyed by line as written in TOML; a key
                // that is not a line number is dropped.
                notes: text
                    .notes
                    .iter()
                    .filter_map(|(line, note)| Some((line.parse().ok()?, note.clone())))
                    .collect(),
                q: text.q.clone(),
                options: text.options.clone(),
                panels: text.panels.clone(),
                name: name.clone(),
            },
        };
        Ok(ServerMsg::SlotOpened {
            slot: slot.id.clone(),
            view,
        })
    }

    /// Judges an answer to the open slot `id`: a wrong one sends the hint,
    /// a right one the explanation (and a trap's line).
    pub fn answer_slot(&mut self, id: &SlotId, pick: Pick) -> Result<ServerMsg, StudyRefusal> {
        let at = self.slot_at(id).ok_or(StudyRefusal::NotAsked)?;
        let slot = &mut self.slots[at];
        if !slot.opened || slot.solved {
            return Err(StudyRefusal::NotAsked);
        }
        // Book ch. 6 (match on a tuple): the kind of slot and the kind of
        // pick together; any pair that does not fit is a wrong answer.
        let (right, hint, why, line) = match (&slot.item, pick) {
            (SlotItem::Trap { line, text, .. }, Pick::Line(picked)) => {
                (picked == *line, Some(&text.hint), &text.why, Some(*line))
            }
            (SlotItem::Trap { text, .. }, Pick::Option(_)) => {
                (false, Some(&text.hint), &text.why, None)
            }
            (SlotItem::Incident { answer, text, .. }, Pick::Option(picked)) => {
                (picked == *answer, text.hint.as_ref(), &text.why, None)
            }
            (SlotItem::Incident { text, .. }, Pick::Line(_)) => {
                (false, text.hint.as_ref(), &text.why, None)
            }
        };
        slot.solved = right;
        // Solved: the player goes on reading.
        if right && self.spot == Spot::Slot(at) {
            self.spot = Spot::Reading;
        }
        let msg = if right {
            ServerMsg::SlotResult {
                slot: slot.id.clone(),
                right: true,
                text: Some(why.clone()),
                line,
            }
        } else {
            ServerMsg::SlotResult {
                slot: slot.id.clone(),
                right: false,
                text: hint.cloned(),
                line: None,
            }
        };
        Ok(msg)
    }

    /// Asks the next question: the first one, or the one after the
    /// question answered right.
    pub fn next_question(&mut self) -> Result<ServerMsg, StudyRefusal> {
        let index = match &self.asked {
            None => 0,
            Some(asked) if asked.solved => asked.index + 1,
            Some(_) => return Err(StudyRefusal::OutOfOrder),
        };
        if index >= self.questions.len() {
            return Err(StudyRefusal::OutOfOrder);
        }
        Ok(self.ask(index))
    }

    /// Judges an answer to the question asked now. A right one sends the
    /// explanation (and a `complete` question's filled line); a wrong one
    /// sends the explanation and asks the same question again, reshuffled.
    pub fn answer_question(
        &mut self,
        id: &QuestionId,
        pick: Pick,
    ) -> Result<Vec<ServerMsg>, StudyRefusal> {
        let asked = match &self.asked {
            Some(asked) if !asked.solved && self.questions[asked.index].id == *id => asked,
            _ => return Err(StudyRefusal::NotAsked),
        };
        let index = asked.index;
        let question = &self.questions[index];
        let right_option = question.judge(&asked.order, pick);
        let right = right_option.is_some();
        let filled = match (question.key, right_option) {
            (AnswerKey::Complete { .. }, Some(answer)) => question
                .text
                .options
                .get(usize::from(answer))
                .map(|option| filled_line(question.text.code.as_deref(), option)),
            _ => None,
        };
        let result = ServerMsg::QuestionResult {
            id: question.id.clone(),
            right,
            why: question.text.why.clone(),
            filled,
            chapter: question.chapter,
        };
        if right {
            if let Some(asked) = &mut self.asked {
                asked.solved = true;
            }
            Ok(vec![result])
        } else {
            // A review counts every wrong answer: one is enough to fail it.
            // The set keeps each chapter once, in order.
            let chapter = question.chapter;
            if let Mode::Review { errors, missed, .. } = &mut self.mode {
                *errors += 1;
                missed.extend(chapter);
            }
            Ok(vec![result, self.ask(index)])
        }
    }

    /// The question asked now, or answered last, as the player saw it.
    pub fn served(&self) -> Option<Served> {
        let asked = self.asked.as_ref()?;
        let place = match self.mode {
            Mode::Chapter { .. } => QuestionPlace::Chapter,
            Mode::Review { .. } => QuestionPlace::Review,
        };
        Some(self.questions[asked.index].served(place, self.master.as_str()))
    }

    /// Whether the chapter may be recorded: every slot and every question
    /// answered right in this session.
    /// A review is not a chapter: `FinishChapter` during one is refused
    /// with `NoSession` (a review ends by itself, see [`Session::reviewed`]).
    pub fn finish(&self) -> Result<Finished, StudyRefusal> {
        let Mode::Chapter { chapter, extra } = self.mode else {
            return Err(StudyRefusal::NoSession);
        };
        let slots_done = self.slots.iter().all(|slot| slot.solved);
        if !(slots_done && self.questions_done()) {
            return Err(StudyRefusal::OutOfOrder);
        }
        Ok(Finished {
            master: self.master.clone(),
            chapter,
            extra,
        })
    }

    /// Whether the last question was answered right.
    fn questions_done(&self) -> bool {
        match &self.asked {
            None => self.questions.is_empty(),
            Some(asked) => asked.solved && asked.index + 1 == self.questions.len(),
        }
    }

    /// When this is a review and its last question was just answered
    /// right: whether it passed (no wrong answer) and what it changes.
    /// `None` for a chapter, or a review still going on.
    pub fn reviewed(&self) -> Option<Reviewed> {
        let Mode::Review {
            step,
            errors,
            ref missed,
        } = self.mode
        else {
            return None;
        };
        if !self.questions_done() {
            return None;
        }
        let passed = errors == 0;
        let (step, due_in_days, needs_review) = review::after(step, passed);
        Some(Reviewed {
            master: self.master.clone(),
            passed,
            step,
            due_in_days,
            needs_review,
            missed: missed.iter().copied().collect(),
        })
    }

    /// Asks question `index` with a new order of its options.
    fn ask(&mut self, index: usize) -> ServerMsg {
        let question = &self.questions[index];
        let order = self.rng.order(question.text.options.len());
        let view = question.view(&order);
        let msg = ServerMsg::QuestionAsked {
            id: question.id.clone(),
            n: u8::try_from(index + 1).unwrap_or(u8::MAX),
            of: u8::try_from(self.questions.len()).unwrap_or(u8::MAX),
            view,
        };
        self.asked = Some(Asked {
            index,
            order,
            solved: false,
        });
        self.spot = Spot::Question(index);
        msg
    }

    fn slot_at(&self, id: &SlotId) -> Option<usize> {
        self.slots.iter().position(|slot| slot.id == *id)
    }
}

impl Question {
    pub(crate) fn id(&self) -> &QuestionId {
        &self.id
    }

    /// This question as seen at `place`, asked by `source`.
    pub(crate) fn served(&self, place: QuestionPlace, source: &str) -> Served {
        Served {
            place,
            source: source.to_string(),
            question: self.id.clone(),
            variant: self.variant,
            lang: self.text_lang,
        }
    }

    pub(crate) fn why(&self) -> &str {
        &self.text.why
    }

    /// How many options it has (none for a `bug` question).
    pub(crate) fn options(&self) -> usize {
        self.text.options.len()
    }

    /// The question as the player sees it, with its options in `order`
    /// (see [`Rng::order`]). Never the key.
    pub(crate) fn view(&self, order: &[u8]) -> QuestionView {
        let text = &self.text;
        let options: Vec<String> = order
            .iter()
            .filter_map(|&i| text.options.get(usize::from(i)).cloned())
            .collect();
        match self.key {
            // The code the question is about goes with it, in a chapter, a
            // review and a boss fight alike.
            AnswerKey::Choice { .. } => QuestionView::Choice {
                q: text.q.clone(),
                options,
                snippet: text.code.clone(),
                // Book ch. 13 (closures): `filter` keeps the language only
                // when there is code to read in it.
                lang: self.lang.clone().filter(|_| text.code.is_some()),
            },
            AnswerKey::Bug { .. } => QuestionView::Bug {
                q: text.q.clone(),
                code: text.code.clone().unwrap_or_default(),
                lang: self.lang.clone(),
                nature: self.nature,
            },
            AnswerKey::Complete { .. } => QuestionView::Complete {
                q: text.q.clone(),
                code: text.code.clone().unwrap_or_default(),
                lang: self.lang.clone(),
                options,
            },
        }
    }

    /// Judges `pick` against the key, the options shown in `order`: the
    /// content's index of the right option (0 for a right `bug` line) when
    /// right, `None` when wrong.
    pub(crate) fn judge(&self, order: &[u8], pick: Pick) -> Option<u8> {
        // The content's index of the option the player saw at `shown`.
        let picked = |shown: u8| order.get(usize::from(shown)).copied();
        match (self.key, pick) {
            (AnswerKey::Choice { answer }, Pick::Option(shown))
            | (AnswerKey::Complete { answer }, Pick::Option(shown)) => {
                (picked(shown) == Some(answer)).then_some(answer)
            }
            (AnswerKey::Bug { line }, Pick::Line(picked)) => (picked == line).then_some(0),
            _ => None,
        }
    }

    /// Whether `pick` is one this asking offered, right or wrong: an
    /// option shown (`order` holds one entry per option shown) for a
    /// question with options, or a line of the code (from 1) for a `bug`
    /// question.
    pub(crate) fn offers(&self, order: &[u8], pick: Pick) -> bool {
        // Book ch. 6 (match on a tuple): the key and the pick are matched
        // together, so a pick of the wrong kind falls to `_`.
        match (self.key, pick) {
            (AnswerKey::Choice { .. } | AnswerKey::Complete { .. }, Pick::Option(shown)) => {
                usize::from(shown) < order.len()
            }
            (AnswerKey::Bug { .. }, Pick::Line(line)) => {
                let lines = self
                    .text
                    .code
                    .as_deref()
                    .map_or(0, |code| code.lines().count());
                line >= 1 && usize::from(line) <= lines
            }
            _ => false,
        }
    }

    /// The right answer as shown in `order`: the bug line, or where the
    /// right option was shown. Only for a result, after the answer.
    pub(crate) fn right_pick(&self, order: &[u8]) -> Pick {
        match self.key {
            AnswerKey::Bug { line } => Pick::Line(line),
            AnswerKey::Choice { answer } | AnswerKey::Complete { answer } => {
                let shown = order.iter().position(|&i| i == answer).unwrap_or_default();
                Pick::Option(u8::try_from(shown).unwrap_or_default())
            }
        }
    }
}

/// The line of `code` with the blank, filled with `option`; just the
/// option when the code has no blank.
fn filled_line(code: Option<&str>, option: &str) -> String {
    code.unwrap_or_default()
        .lines()
        .find(|line| line.contains(BLANK))
        .map_or_else(
            || option.to_string(),
            |line| line.replacen(BLANK, option, 1).trim_end().to_string(),
        )
}

/// What recording `finished` on top of `before` gives: the master's new
/// chapters, whether the master is done, and the `ChapterDone` frame with
/// the techniques the chapter put in the backpack (only when it finished
/// the master just now).
pub fn record(outline: &Outline, before: &Progress, finished: &Finished) -> Recorded {
    let old = before
        .chapters
        .get(&finished.master)
        .copied()
        .unwrap_or_default();
    // Progress only grows (ADR 031): a chapter taken again changes nothing.
    let chapters = if finished.extra {
        ChapterProgress {
            extra_done: true,
            ..old
        }
    } else {
        ChapterProgress {
            required_done: old.required_done.max(finished.chapter),
            ..old
        }
    };
    let mut progress = before.clone();
    progress.chapters.insert(finished.master.clone(), chapters);
    let was_done = progress::master_done(outline, before, &finished.master);
    let master_done = progress::master_done(outline, &progress, &finished.master);
    let techniques = match find_master(outline, &finished.master) {
        Some((_, master)) if master_done && !was_done => master.techniques.clone(),
        _ => Vec::new(),
    };
    Recorded {
        chapters,
        master_done,
        done: ServerMsg::ChapterDone {
            master: finished.master.clone(),
            chapter: finished.chapter,
            master_done,
            techniques,
            // The connection adds a guest's receipt (`receipt.rs`).
            receipt: None,
        },
        progress,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::safety::Who;
    use lambdaria_content::bundle::{
        IncidentItem, IncidentVariantItem, QuestionVariantItem, TrapItem, TrapVariantItem,
    };
    use lambdaria_shared::content::TechniqueId;
    use lambdaria_shared::lesson::{ChapterView, FileView, IslandOutline, TrackOutline};
    use lambdaria_shared::protocol::{self, CircleMember, CircleRefusal, Look, PlayerId};

    fn m(id: &str) -> MasterId {
        MasterId::new(id).unwrap()
    }

    fn slot(id: &str) -> SlotId {
        SlotId::new(id).unwrap()
    }

    fn qid(id: &str) -> QuestionId {
        QuestionId::new(id).unwrap()
    }

    fn strings(list: &[&str]) -> Vec<String> {
        list.iter().map(|s| s.to_string()).collect()
    }

    /// One island with one master, `rtt`: one required chapter and the
    /// extra one.
    fn outline() -> Outline {
        Outline {
            version: 1,
            tracks: vec![TrackOutline {
                track: Track::Core,
                name: "Core".to_string(),
                islands: vec![IslandOutline {
                    island: IslandRef::try_from("core/networking".to_string()).unwrap(),
                    order: 1,
                    name: "Networking".to_string(),
                    intro: String::new(),
                    masters: vec![MasterOutline {
                        id: m("rtt"),
                        title: "RTT".to_string(),
                        track_titles: Default::default(),
                        npc: "Ada".to_string(),
                        npc_look: None,
                        required_chapters: 1,
                        has_extra: true,
                        techniques: vec![TechniqueId::new("measure-rtt").unwrap()],
                    }],
                    bosses: Vec::new(),
                }],
            }],
        }
    }

    fn file(role: FileRoleView, slot_id: Option<&str>) -> FileView {
        FileView {
            name: "f".to_string(),
            role,
            lang: "java".to_string(),
            command: None,
            variants: Vec::new(),
            panels: Vec::new(),
            slot: slot_id.map(slot),
        }
    }

    fn lesson() -> LessonView {
        LessonView {
            master: m("rtt"),
            title: "RTT".to_string(),
            track_titles: Default::default(),
            npc: "Ada".to_string(),
            npc_look: None,
            hello: Vec::new(),
            after: String::new(),
            atlas_url: None,
            further_reading: Vec::new(),
            techniques: Vec::new(),
            chapters: vec![
                ChapterView {
                    index: 1,
                    title: "One".to_string(),
                    summary: Vec::new(),
                    extra: false,
                    files: vec![
                        file(FileRoleView::Idea, None),
                        file(FileRoleView::Trap, Some("c1-trap")),
                        file(FileRoleView::Incident, Some("c1-incident")),
                    ],
                    track: None,
                    variants: Vec::new(),
                },
                ChapterView {
                    index: 2,
                    title: "Extra".to_string(),
                    summary: Vec::new(),
                    extra: true,
                    files: Vec::new(),
                    track: None,
                    variants: Vec::new(),
                },
            ],
        }
    }

    fn question(id: &str, key: AnswerKey, options: &[&str], code: Option<&str>) -> QuestionItem {
        QuestionItem {
            id: qid(id),
            chapter: Some(1),
            key,
            tag: "neutral".to_string(),
            lang: None,
            nature: None,
            texts: [(
                Lang::Pt,
                QuestionItemText {
                    q: Some(format!("question {id}")),
                    options: strings(options),
                    code: code.map(str::to_string),
                    why: format!("why {id}"),
                },
            )]
            .into(),
            variants: Vec::new(),
        }
    }

    /// Chapter 1: a trap (line 3), an incident (option 1), a choice
    /// question (option 2 of 4), a bug question (line 4) and a complete
    /// question (option 0).
    fn assessment() -> MasterAssessment {
        MasterAssessment {
            master: m("rtt"),
            questions: vec![
                question(
                    "c1-q1",
                    AnswerKey::Choice { answer: 2 },
                    &["zero", "one", "two", "three"],
                    None,
                ),
                question("c1-q2", AnswerKey::Bug { line: 4 }, &[], Some("a\nb\nc\nd")),
                question(
                    "c1-q3",
                    AnswerKey::Complete { answer: 0 },
                    &["-", "+", "*"],
                    Some("int a = 1;\n    long rtt = reply ____ sent;\n"),
                ),
            ],
            traps: vec![TrapItem {
                slot: "c1-trap".to_string(),
                line: 3,
                nature: None,
                texts: [(
                    Lang::Pt,
                    TrapItemText {
                        code: "x\ny\nz".to_string(),
                        hint: "trap hint".to_string(),
                        why: "trap why".to_string(),
                        panels: Vec::new(),
                    },
                )]
                .into(),
                variants: Vec::new(),
            }],
            incidents: vec![IncidentItem {
                slot: "c1-incident".to_string(),
                answer: 1,
                texts: [(
                    Lang::Pt,
                    IncidentItemText {
                        log: "log".to_string(),
                        notes: [("1".to_string(), "note".to_string())].into(),
                        q: "incident q".to_string(),
                        options: strings(&["a", "b"]),
                        hint: Some("incident hint".to_string()),
                        why: "incident why".to_string(),
                        panels: Vec::new(),
                    },
                )]
                .into(),
                variants: Vec::new(),
            }],
        }
    }

    fn session(seed: u64) -> Session {
        start(
            &outline(),
            &lesson(),
            Some(&assessment()),
            Player::Account {
                progress: &Progress::default(),
                track: None,
            },
            Lang::En,
            1,
            Rng::new(seed),
        )
        .expect("chapter 1 starts")
    }

    /// The options of a `QuestionAsked`.
    fn shown(msg: &ServerMsg) -> Vec<String> {
        match msg {
            ServerMsg::QuestionAsked {
                view: QuestionView::Choice { options, .. } | QuestionView::Complete { options, .. },
                ..
            } => options.clone(),
            other => panic!("expected a question with options, got {other:?}"),
        }
    }

    /// Where `option` is shown.
    fn index_of(options: &[String], option: &str) -> u8 {
        options.iter().position(|o| o == option).unwrap() as u8
    }

    fn right(results: &[ServerMsg]) -> bool {
        match results.first() {
            Some(ServerMsg::QuestionResult { right, .. }) => *right,
            other => panic!("expected a QuestionResult, got {other:?}"),
        }
    }

    /// Solves both slots and the three questions.
    fn solve_all(session: &mut Session) {
        for id in ["c1-trap", "c1-incident"] {
            session.open_slot(&slot(id)).unwrap();
        }
        session
            .answer_slot(&slot("c1-trap"), Pick::Line(3))
            .unwrap();
        session
            .answer_slot(&slot("c1-incident"), Pick::Option(1))
            .unwrap();
        let options = shown(&session.next_question().unwrap());
        let pick = Pick::Option(index_of(&options, "two"));
        assert!(right(
            &session.answer_question(&qid("c1-q1"), pick).unwrap()
        ));
        session.next_question().unwrap();
        assert!(right(
            &session
                .answer_question(&qid("c1-q2"), Pick::Line(4))
                .unwrap()
        ));
        let options = shown(&session.next_question().unwrap());
        let pick = Pick::Option(index_of(&options, "-"));
        assert!(right(
            &session.answer_question(&qid("c1-q3"), pick).unwrap()
        ));
    }

    #[test]
    fn options_shuffled_and_mapped_back() {
        // Across seeds the right option shows up at different places, and
        // picking it where it is shown is always right.
        let mut places = std::collections::BTreeSet::new();
        for seed in 0..32 {
            let mut session = session(seed);
            let options = shown(&session.next_question().unwrap());
            let mut sorted = options.clone();
            sorted.sort();
            assert_eq!(sorted, strings(&["one", "three", "two", "zero"]));
            let at = index_of(&options, "two");
            places.insert(at);
            let results = session
                .answer_question(&qid("c1-q1"), Pick::Option(at))
                .unwrap();
            assert!(right(&results), "seed {seed}");
        }
        assert!(places.len() > 1, "never shuffled: {places:?}");

        // The content's index (2) is wrong where "two" is shown elsewhere.
        let mut session = session(7);
        let options = shown(&session.next_question().unwrap());
        let wrong = (0..4u8)
            .find(|&i| options[usize::from(i)] != "two")
            .unwrap();
        let results = session
            .answer_question(&qid("c1-q1"), Pick::Option(wrong))
            .unwrap();
        assert!(!right(&results));
        // An index never shown is wrong too, not a panic.
        let results = session
            .answer_question(&qid("c1-q1"), Pick::Option(9))
            .unwrap();
        assert!(!right(&results));
    }

    #[test]
    fn wrong_answer_reasks_same_question() {
        let mut session = session(1);
        let first = session.next_question().unwrap();
        let options = shown(&first);
        let wrong = Pick::Option(index_of(&options, "zero"));
        let results = session.answer_question(&qid("c1-q1"), wrong).unwrap();
        assert_eq!(results.len(), 2, "{results:?}");
        assert_eq!(
            results[0],
            ServerMsg::QuestionResult {
                id: qid("c1-q1"),
                right: false,
                why: "why c1-q1".to_string(),
                filled: None,
                chapter: None,
            }
        );
        let ServerMsg::QuestionAsked { id, n, of, .. } = &results[1] else {
            panic!("expected the question again, got {:?}", results[1]);
        };
        assert_eq!((id, *n, *of), (&qid("c1-q1"), 1, 3));
        // The new order is the one judged now.
        let again = shown(&results[1]);
        let pick = Pick::Option(index_of(&again, "two"));
        assert!(right(
            &session.answer_question(&qid("c1-q1"), pick).unwrap()
        ));
    }

    #[test]
    fn next_only_after_right() {
        let mut session = session(2);
        // No question asked yet: nothing to answer.
        assert_eq!(
            session.answer_question(&qid("c1-q1"), Pick::Option(0)),
            Err(StudyRefusal::NotAsked)
        );
        let options = shown(&session.next_question().unwrap());
        assert_eq!(session.next_question(), Err(StudyRefusal::OutOfOrder));
        // An answer to another question than the one asked.
        assert_eq!(
            session.answer_question(&qid("c1-q2"), Pick::Line(4)),
            Err(StudyRefusal::NotAsked)
        );
        let pick = Pick::Option(index_of(&options, "two"));
        session.answer_question(&qid("c1-q1"), pick).unwrap();
        // Answered right: no second answer, and the next one may come.
        assert_eq!(
            session.answer_question(&qid("c1-q1"), pick),
            Err(StudyRefusal::NotAsked)
        );
        let ServerMsg::QuestionAsked { id, n, .. } = session.next_question().unwrap() else {
            panic!("expected the next question");
        };
        assert_eq!((id, n), (qid("c1-q2"), 2));
    }

    #[test]
    fn finish_needs_every_slot_and_question() {
        let mut session = session(3);
        assert_eq!(session.finish(), Err(StudyRefusal::OutOfOrder));
        solve_all(&mut session);
        assert_eq!(
            session.finish(),
            Ok(Finished {
                master: m("rtt"),
                chapter: 1,
                extra: false,
            })
        );

        // Every question but no slot: still not done.
        let mut session = super::tests::session(4);
        let options = shown(&session.next_question().unwrap());
        let pick = Pick::Option(index_of(&options, "two"));
        session.answer_question(&qid("c1-q1"), pick).unwrap();
        session.next_question().unwrap();
        session
            .answer_question(&qid("c1-q2"), Pick::Line(4))
            .unwrap();
        let options = shown(&session.next_question().unwrap());
        let pick = Pick::Option(index_of(&options, "-"));
        session.answer_question(&qid("c1-q3"), pick).unwrap();
        assert_eq!(session.finish(), Err(StudyRefusal::OutOfOrder));
        session.open_slot(&slot("c1-trap")).unwrap();
        session
            .answer_slot(&slot("c1-trap"), Pick::Line(3))
            .unwrap();
        assert_eq!(session.finish(), Err(StudyRefusal::OutOfOrder));
    }

    #[test]
    fn trap_wrong_line_gives_hint() {
        let mut session = session(5);
        // Not opened yet.
        assert_eq!(
            session.answer_slot(&slot("c1-trap"), Pick::Line(3)),
            Err(StudyRefusal::NotAsked)
        );
        let opened = session.open_slot(&slot("c1-trap")).unwrap();
        assert_eq!(
            opened,
            ServerMsg::SlotOpened {
                slot: slot("c1-trap"),
                view: SlotView::Trap {
                    code: "x\ny\nz".to_string(),
                    lang: "java".to_string(),
                    nature: None,
                    panels: Vec::new(),
                    name: None,
                },
            }
        );
        assert_eq!(
            session.answer_slot(&slot("c1-trap"), Pick::Line(2)),
            Ok(ServerMsg::SlotResult {
                slot: slot("c1-trap"),
                right: false,
                text: Some("trap hint".to_string()),
                line: None,
            })
        );
        assert_eq!(
            session.answer_slot(&slot("c1-trap"), Pick::Line(3)),
            Ok(ServerMsg::SlotResult {
                slot: slot("c1-trap"),
                right: true,
                text: Some("trap why".to_string()),
                line: Some(3),
            })
        );
        // Solved: no second answer.
        assert_eq!(
            session.answer_slot(&slot("c1-trap"), Pick::Line(3)),
            Err(StudyRefusal::NotAsked)
        );
        // An incident's wrong option gives its hint; a slot of no chapter
        // is not asked.
        session.open_slot(&slot("c1-incident")).unwrap();
        assert_eq!(
            session.answer_slot(&slot("c1-incident"), Pick::Option(0)),
            Ok(ServerMsg::SlotResult {
                slot: slot("c1-incident"),
                right: false,
                text: Some("incident hint".to_string()),
                line: None,
            })
        );
        assert_eq!(
            session.open_slot(&slot("c9-trap")),
            Err(StudyRefusal::NotAsked)
        );
    }

    #[test]
    fn complete_fills_only_after_right() {
        let mut session = session(6);
        let options = shown(&session.next_question().unwrap());
        session
            .answer_question(&qid("c1-q1"), Pick::Option(index_of(&options, "two")))
            .unwrap();
        session.next_question().unwrap();
        session
            .answer_question(&qid("c1-q2"), Pick::Line(4))
            .unwrap();
        let asked = session.next_question().unwrap();
        let ServerMsg::QuestionAsked {
            view: QuestionView::Complete { code, .. },
            ..
        } = &asked
        else {
            panic!("expected the complete question, got {asked:?}");
        };
        assert!(code.contains(BLANK), "the blank is still there: {code}");
        let options = shown(&asked);
        let wrong = Pick::Option(index_of(&options, "+"));
        let results = session.answer_question(&qid("c1-q3"), wrong).unwrap();
        let ServerMsg::QuestionResult { right, filled, .. } = &results[0] else {
            panic!("expected a result");
        };
        assert!(!right);
        assert_eq!(filled, &None);
        let options = shown(&results[1]);
        let results = session
            .answer_question(&qid("c1-q3"), Pick::Option(index_of(&options, "-")))
            .unwrap();
        assert_eq!(
            results,
            vec![ServerMsg::QuestionResult {
                id: qid("c1-q3"),
                right: true,
                why: "why c1-q3".to_string(),
                filled: Some("    long rtt = reply - sent;".to_string()),
                chapter: None,
            }]
        );
    }

    #[test]
    fn start_rules() {
        let outline = outline();
        let lesson = lesson();
        let assessment = assessment();
        let start_as = |player: Player<'_>, chapter: u8| {
            start(
                &outline,
                &lesson,
                Some(&assessment),
                player,
                Lang::Pt,
                chapter,
                Rng::new(0),
            )
            .map(|session| session.started())
        };
        let none = Progress::default();
        // The extra chapter needs the required one.
        assert_eq!(
            start_as(
                Player::Account {
                    progress: &none,
                    track: None,
                },
                2
            )
            .unwrap_err(),
            StudyRefusal::OutOfOrder
        );
        assert_eq!(
            start_as(
                Player::Account {
                    progress: &none,
                    track: None,
                },
                3
            )
            .unwrap_err(),
            StudyRefusal::Locked
        );
        let mut done = Progress::default();
        done.chapters.insert(
            m("rtt"),
            ChapterProgress {
                required_done: 1,
                extra_done: false,
            },
        );
        assert!(
            start_as(
                Player::Account {
                    progress: &done,
                    track: None,
                },
                2
            )
            .is_ok()
        );
        // A done chapter may be taken again.
        assert!(
            start_as(
                Player::Account {
                    progress: &done,
                    track: None,
                },
                1
            )
            .is_ok()
        );
        // The first island is a guest's.
        assert!(start_as(Player::Guest(&Progress::default()), 1).is_ok());
        // A guest's receipts count as its progress: chapter 1 done opens
        // the extra chapter.
        assert!(start_as(Player::Guest(&done), 2).is_ok());
        assert_eq!(
            start_as(Player::Guest(&Progress::default()), 2).unwrap_err(),
            StudyRefusal::OutOfOrder
        );
        // Without the master's assessment, a chapter with slots cannot be
        // judged.
        assert_eq!(
            start(
                &outline,
                &lesson,
                None,
                Player::Guest(&Progress::default()),
                Lang::Pt,
                1,
                Rng::new(0)
            )
            .unwrap_err(),
            StudyRefusal::AssessmentUnavailable
        );
    }

    #[test]
    fn record_counts_once_and_gives_techniques_once() {
        let outline = outline();
        let finished = Finished {
            master: m("rtt"),
            chapter: 1,
            extra: false,
        };
        let first = record(&outline, &Progress::default(), &finished);
        assert!(first.master_done);
        assert_eq!(
            first.done,
            ServerMsg::ChapterDone {
                master: m("rtt"),
                chapter: 1,
                master_done: true,
                techniques: vec![TechniqueId::new("measure-rtt").unwrap()],
                receipt: None,
            }
        );
        // Again: nothing new.
        let again = record(&outline, &first.progress, &finished);
        assert_eq!(again.progress, first.progress);
        let ServerMsg::ChapterDone { techniques, .. } = again.done else {
            panic!("expected ChapterDone");
        };
        assert!(techniques.is_empty());
        // The extra chapter keeps the count.
        let extra = record(
            &outline,
            &first.progress,
            &Finished {
                chapter: 2,
                extra: true,
                ..finished
            },
        );
        assert_eq!(
            extra.chapters,
            ChapterProgress {
                required_done: 1,
                extra_done: true,
            }
        );
    }

    /// A master with `per_chapter[k]` choice questions in required
    /// chapter k+1 (ids `c{k+1}-q{n}`, right option 0), and two questions
    /// in an extra chapter after them.
    fn review_master(per_chapter: &[usize]) -> (LessonView, MasterAssessment) {
        let required = per_chapter.len() as u8;
        let mut chapters: Vec<ChapterView> = (1..=required)
            .map(|index| ChapterView {
                index,
                title: format!("Chapter {index}"),
                summary: Vec::new(),
                extra: false,
                files: Vec::new(),
                track: None,
                variants: Vec::new(),
            })
            .collect();
        chapters.push(ChapterView {
            index: required + 1,
            title: "Extra".to_string(),
            summary: Vec::new(),
            extra: true,
            files: Vec::new(),
            track: None,
            variants: Vec::new(),
        });
        let mut questions = Vec::new();
        let counts = per_chapter.iter().copied().chain([2]);
        for (index, count) in (1..=required + 1).zip(counts) {
            for n in 1..=count {
                let mut item = question(
                    &format!("c{index}-q{n}"),
                    AnswerKey::Choice { answer: 0 },
                    &["right", "wrong"],
                    None,
                );
                item.chapter = Some(index);
                questions.push(item);
            }
        }
        let lesson = LessonView {
            chapters,
            ..lesson()
        };
        let assessment = MasterAssessment {
            questions,
            traps: Vec::new(),
            incidents: Vec::new(),
            ..assessment()
        };
        (lesson, assessment)
    }

    /// The chapters of the questions a review asks, in order, answering
    /// each one right.
    fn review_chapters(session: &mut Session) -> Vec<u8> {
        let mut chapters = Vec::new();
        while let Ok(asked) = session.next_question() {
            let ServerMsg::QuestionAsked { id, .. } = &asked else {
                panic!("expected a question, got {asked:?}");
            };
            let chapter = id.as_str()[1..2].parse().unwrap();
            chapters.push(chapter);
            let pick = Pick::Option(index_of(&shown(&asked), "right"));
            assert!(right(&session.answer_question(id, pick).unwrap()));
        }
        chapters
    }

    #[test]
    fn review_draws_from_different_chapters() {
        // Four required chapters of two questions each: three questions,
        // each from a different required chapter, never the extra one,
        // and not always the same three.
        let (lesson, assessment) = review_master(&[2, 2, 2, 2]);
        let mut drawn = std::collections::BTreeSet::new();
        for seed in 0..32 {
            let mut session = start_review(
                &lesson,
                Some(&assessment),
                Lang::En,
                None,
                0,
                Rng::new(seed),
            )
            .unwrap();
            assert_eq!(
                session.started(),
                ServerMsg::ReviewStarted {
                    master: m("rtt"),
                    questions: 3,
                }
            );
            let chapters = review_chapters(&mut session);
            let distinct: std::collections::BTreeSet<u8> = chapters.iter().copied().collect();
            assert_eq!(distinct.len(), 3, "seed {seed}: {chapters:?}");
            assert!(
                chapters.iter().all(|&c| c <= 4),
                "the extra chapter: {chapters:?}"
            );
            drawn.insert(chapters);
            // Answered right every time: passed, one step up.
            let reviewed = session.reviewed().expect("the review is over");
            assert!(reviewed.passed);
            assert_eq!((reviewed.step, reviewed.due_in_days), (1, 7));
        }
        assert!(drawn.len() > 1, "always the same draw: {drawn:?}");

        // Two chapters, of one and three questions: both chapters, then
        // the rest from the bigger one.
        let (lesson, assessment) = review_master(&[1, 3]);
        let mut session =
            start_review(&lesson, Some(&assessment), Lang::En, None, 0, Rng::new(3)).unwrap();
        let mut chapters = review_chapters(&mut session);
        chapters.sort();
        assert_eq!(chapters, [1, 2, 2]);

        // Fewer questions than three: all of them.
        let (lesson, assessment) = review_master(&[1, 1]);
        let mut session =
            start_review(&lesson, Some(&assessment), Lang::En, None, 0, Rng::new(3)).unwrap();
        assert_eq!(review_chapters(&mut session).len(), 2);

        // Without the assessment nothing can be reviewed.
        assert_eq!(
            start_review(&lesson, None, Lang::En, None, 0, Rng::new(0)).unwrap_err(),
            StudyRefusal::AssessmentUnavailable
        );
    }

    /// The exact questions and option places of one seed: moving the draw
    /// to `draw_questions` kept every call to the random generator.
    #[test]
    fn a_seeded_review_is_always_the_same() {
        let (lesson, assessment) = review_master(&[2, 3, 1, 2]);
        let mut session =
            start_review(&lesson, Some(&assessment), Lang::En, None, 0, Rng::new(5)).unwrap();
        let mut asked = Vec::new();
        while let Ok(msg) = session.next_question() {
            let ServerMsg::QuestionAsked { id, .. } = &msg else {
                panic!("expected a question, got {msg:?}");
            };
            let place = index_of(&shown(&msg), "right");
            asked.push(format!("{id} {place}"));
            session.answer_question(id, Pick::Option(place)).unwrap();
        }
        assert_eq!(asked, ["c1-q1 0", "c4-q1 1", "c2-q1 0",]);
    }

    #[test]
    fn review_with_a_wrong_answer_fails_and_cannot_be_finished_as_a_chapter() {
        let (lesson, assessment) = review_master(&[1, 1, 1]);
        let mut session =
            start_review(&lesson, Some(&assessment), Lang::En, None, 2, Rng::new(9)).unwrap();
        assert_eq!(session.finish(), Err(StudyRefusal::NoSession));
        let asked = session.next_question().unwrap();
        let ServerMsg::QuestionAsked { id, .. } = &asked else {
            panic!("expected a question");
        };
        let missed: u8 = id.as_str()[1..2].parse().unwrap();
        let wrong = Pick::Option(index_of(&shown(&asked), "wrong"));
        let results = session.answer_question(id, wrong).unwrap();
        assert!(!right(&results));
        assert_eq!(session.reviewed(), None, "not over yet");
        let pick = Pick::Option(index_of(&shown(&results[1]), "right"));
        assert!(right(&session.answer_question(id, pick).unwrap()));
        review_chapters(&mut session);
        let reviewed = session.reviewed().unwrap();
        assert_eq!(
            reviewed,
            Reviewed {
                master: m("rtt"),
                passed: false,
                step: 1,
                due_in_days: 1,
                needs_review: true,
                missed: vec![missed],
            }
        );
        assert_eq!(
            reviewed.done(),
            ServerMsg::ReviewDone {
                master: m("rtt"),
                passed: false,
                next_due_in_days: 1,
                missed: vec![missed],
            }
        );
    }

    /// Each result of a review names its question's chapter, and the
    /// review lists every chapter with a wrong answer once, sorted,
    /// whatever order they were asked in.
    #[test]
    fn review_results_name_chapters_and_missed_are_sorted() {
        let (lesson, assessment) = review_master(&[1, 1, 1]);
        for seed in 0..8 {
            let mut session = start_review(
                &lesson,
                Some(&assessment),
                Lang::En,
                None,
                0,
                Rng::new(seed),
            )
            .unwrap();
            let mut wrong_in = Vec::new();
            while let Ok(mut asked) = session.next_question() {
                let ServerMsg::QuestionAsked { id, .. } = &asked else {
                    panic!("expected a question, got {asked:?}");
                };
                let id = id.clone();
                let chapter: u8 = id.as_str()[1..2].parse().unwrap();
                // Chapters 1 and 3 are answered wrong twice, 2 right.
                if chapter != 2 {
                    for _ in 0..2 {
                        let pick = Pick::Option(index_of(&shown(&asked), "wrong"));
                        let results = session.answer_question(&id, pick).unwrap();
                        assert!(matches!(
                            results[0],
                            ServerMsg::QuestionResult { right: false, chapter: Some(c), .. } if c == chapter
                        ));
                        asked = results[1].clone();
                    }
                    wrong_in.push(chapter);
                }
                let pick = Pick::Option(index_of(&shown(&asked), "right"));
                let results = session.answer_question(&id, pick).unwrap();
                assert!(matches!(
                    results[0],
                    ServerMsg::QuestionResult { right: true, chapter: Some(c), .. } if c == chapter
                ));
            }
            assert_eq!(wrong_in.len(), 2, "seed {seed}");
            let reviewed = session.reviewed().expect("the review is over");
            assert!(!reviewed.passed);
            assert_eq!(reviewed.missed, [1, 3], "seed {seed}: asked {wrong_in:?}");
        }
    }

    // -----------------------------------------------------------------
    // Track variants (C1 Task 4, ADR 035)
    // -----------------------------------------------------------------

    /// `assessment()` with Rust variants of the choice question (`c1-q1`,
    /// three options, the first right), the bug question (`c1-q2`, line
    /// 2), the trap (line 1) and the incident (option 2 of 3).
    fn variant_assessment() -> MasterAssessment {
        let mut assessment = assessment();
        let text = |q: &str, options: &[&str], code: Option<&str>| QuestionItemText {
            q: Some(q.to_string()),
            options: strings(options),
            code: code.map(str::to_string),
            why: format!("why {q}"),
        };
        assessment.questions[0].variants = vec![QuestionVariantItem {
            track: Track::Rust,
            key: AnswerKey::Choice { answer: 0 },
            tag: "rust".to_string(),
            lang: Some("rust".to_string()),
            texts: [(Lang::Pt, text("rust q1", &["uno", "dos", "tres"], None))].into(),
        }];
        assessment.questions[1].variants = vec![QuestionVariantItem {
            track: Track::Rust,
            key: AnswerKey::Bug { line: 2 },
            tag: "rust".to_string(),
            lang: Some("rust".to_string()),
            texts: [(Lang::Pt, text("rust q2", &[], Some("fn\nmain\nx")))].into(),
        }];
        assessment.traps[0].variants = vec![TrapVariantItem {
            track: Track::Rust,
            line: 1,
            lang: "rust".to_string(),
            name: Some("change.rs".to_string()),
            texts: [(
                Lang::Pt,
                TrapItemText {
                    code: "r1\nr2".to_string(),
                    hint: "rust trap hint".to_string(),
                    why: "rust trap why".to_string(),
                    panels: Vec::new(),
                },
            )]
            .into(),
        }];
        assessment.incidents[0].variants = vec![IncidentVariantItem {
            track: Track::Rust,
            answer: 2,
            name: None,
            texts: [(
                Lang::Pt,
                IncidentItemText {
                    log: "rust log".to_string(),
                    notes: BTreeMap::new(),
                    q: "rust incident q".to_string(),
                    options: strings(&["ra", "rb", "rc"]),
                    hint: None,
                    why: "rust incident why".to_string(),
                    panels: Vec::new(),
                },
            )]
            .into(),
        }];
        assessment
    }

    /// Chapter 1 of `variant_assessment()` for `player`.
    fn variant_session(player: Player<'_>) -> Session {
        start(
            &outline(),
            &lesson(),
            Some(&variant_assessment()),
            player,
            Lang::En,
            1,
            Rng::new(11),
        )
        .expect("chapter 1 starts")
    }

    fn account(track: Option<Track>) -> Player<'static> {
        // Book ch. 10 (lifetimes): a `static` lives for the whole program,
        // so the `&'static Progress` it lends outlives any session.
        static NONE: std::sync::LazyLock<Progress> = std::sync::LazyLock::new(Progress::default);
        Player::Account {
            progress: &NONE,
            track,
        }
    }

    /// The trap's code and language, the incident's options and the first
    /// question's options, as `player` is shown them.
    fn shown_versions(player: Player<'_>) -> (String, String, Vec<String>, Vec<String>) {
        let mut session = variant_session(player);
        let ServerMsg::SlotOpened {
            view: SlotView::Trap { code, lang, .. },
            ..
        } = session.open_slot(&slot("c1-trap")).unwrap()
        else {
            panic!("a trap");
        };
        let ServerMsg::SlotOpened {
            view: SlotView::Incident { options, .. },
            ..
        } = session.open_slot(&slot("c1-incident")).unwrap()
        else {
            panic!("an incident");
        };
        let mut question = shown(&session.next_question().unwrap());
        question.sort();
        (code, lang, options, question)
    }

    /// The file names `player` is shown for the trap and the incident:
    /// `Some` only where the picked variant names its own file.
    fn shown_names(player: Player<'_>) -> (Option<String>, Option<String>) {
        let mut session = variant_session(player);
        let ServerMsg::SlotOpened {
            view: SlotView::Trap { name: trap, .. },
            ..
        } = session.open_slot(&slot("c1-trap")).unwrap()
        else {
            panic!("a trap");
        };
        let ServerMsg::SlotOpened {
            view: SlotView::Incident { name: incident, .. },
            ..
        } = session.open_slot(&slot("c1-incident")).unwrap()
        else {
            panic!("an incident");
        };
        (trap, incident)
    }

    #[test]
    fn variant_shows_its_own_file_name() {
        // The trap's Rust variant names `change.rs`; the incident's has no
        // name, so the client keeps the file's own.
        assert_eq!(
            shown_names(account(Some(Track::Rust))),
            (Some("change.rs".to_string()), None)
        );
        // A Java account and a guest get the originals: no name at all.
        let none = Progress::default();
        for player in [account(Some(Track::Java)), Player::Guest(&none)] {
            assert_eq!(shown_names(player), (None, None));
        }
    }

    #[test]
    fn rust_player_gets_rust_variant() {
        let (code, lang, incident, question) = shown_versions(account(Some(Track::Rust)));
        assert_eq!((code.as_str(), lang.as_str()), ("r1\nr2", "rust"));
        assert_eq!(incident, strings(&["ra", "rb", "rc"]));
        assert_eq!(question, strings(&["dos", "tres", "uno"]));

        // Judged with the variant's keys, under the same ids.
        let mut session = variant_session(account(Some(Track::Rust)));
        session.open_slot(&slot("c1-trap")).unwrap();
        session.open_slot(&slot("c1-incident")).unwrap();
        assert_eq!(
            session.answer_slot(&slot("c1-trap"), Pick::Line(3)),
            Ok(ServerMsg::SlotResult {
                slot: slot("c1-trap"),
                right: false,
                text: Some("rust trap hint".to_string()),
                line: None,
            })
        );
        let trap = session.answer_slot(&slot("c1-trap"), Pick::Line(1));
        assert!(matches!(
            trap,
            Ok(ServerMsg::SlotResult { right: true, .. })
        ));
        let incident = session.answer_slot(&slot("c1-incident"), Pick::Option(2));
        assert!(matches!(
            incident,
            Ok(ServerMsg::SlotResult { right: true, .. })
        ));
        let options = shown(&session.next_question().unwrap());
        let pick = Pick::Option(index_of(&options, "uno"));
        assert!(right(
            &session.answer_question(&qid("c1-q1"), pick).unwrap()
        ));
        session.next_question().unwrap();
        assert!(right(
            &session
                .answer_question(&qid("c1-q2"), Pick::Line(2))
                .unwrap()
        ));
        // The third question has no variant: the original, for every track.
        let options = shown(&session.next_question().unwrap());
        let pick = Pick::Option(index_of(&options, "-"));
        assert!(right(
            &session.answer_question(&qid("c1-q3"), pick).unwrap()
        ));
        assert!(session.finish().is_ok());

        // A language-bound chapter with a Rust variant: the Rust player is
        // asked the variant's slot and questions, by their own ids.
        let (lesson, assessment) = bound_master();
        let session = |player| {
            start(
                &outline(),
                &lesson,
                Some(&assessment),
                player,
                Lang::En,
                1,
                Rng::new(3),
            )
            .unwrap()
        };
        let mut rust = session(account(Some(Track::Rust)));
        assert!(rust.open_slot(&slot("c1-rust-trap")).is_ok());
        assert_eq!(
            rust.open_slot(&slot("c1-trap")),
            Err(StudyRefusal::NotAsked)
        );
        let ServerMsg::QuestionAsked { id, .. } = rust.next_question().unwrap() else {
            panic!("a question");
        };
        assert_eq!(id, qid("c1-rust-q1"));
        // Java and guests: the chapter itself.
        for player in [
            account(Some(Track::Java)),
            Player::Guest(&Progress::default()),
        ] {
            let mut java = session(player);
            assert!(java.open_slot(&slot("c1-trap")).is_ok());
            assert_eq!(
                java.open_slot(&slot("c1-rust-trap")),
                Err(StudyRefusal::NotAsked)
            );
            let ServerMsg::QuestionAsked { id, .. } = java.next_question().unwrap() else {
                panic!("a question");
            };
            assert_eq!(id, qid("c1-q1"));
        }
    }

    /// A master whose chapter 1 is bound to Java and has a Rust variant
    /// with its own trap (`c1-rust-trap`) and question (`c1-rust-q1`).
    fn bound_master() -> (LessonView, MasterAssessment) {
        let mut lesson = lesson();
        let chapter = &mut lesson.chapters[0];
        chapter.files = vec![file(FileRoleView::Trap, Some("c1-trap"))];
        chapter.variants = vec![ChapterView {
            title: "One in Rust".to_string(),
            files: vec![file(FileRoleView::Trap, Some("c1-rust-trap"))],
            track: Some(Track::Rust),
            ..chapter.clone()
        }];
        let base = assessment();
        let mut java_q = base.questions[0].clone();
        java_q.tag = "java".to_string();
        let mut rust_q = question(
            "c1-rust-q1",
            AnswerKey::Choice { answer: 0 },
            &["right", "wrong"],
            None,
        );
        rust_q.tag = "rust".to_string();
        let mut rust_trap = base.traps[0].clone();
        rust_trap.slot = "c1-rust-trap".to_string();
        let assessment = MasterAssessment {
            questions: vec![java_q, rust_q],
            traps: vec![base.traps[0].clone(), rust_trap],
            incidents: Vec::new(),
            ..base
        };
        (lesson, assessment)
    }

    #[test]
    fn java_player_unchanged() {
        // A Java account gets exactly what every player got before
        // variants: the originals of `assessment()`, judged as before.
        let (code, lang, incident, question) = shown_versions(account(Some(Track::Java)));
        assert_eq!((code.as_str(), lang.as_str()), ("x\ny\nz", "java"));
        assert_eq!(incident, strings(&["a", "b"]));
        assert_eq!(question, strings(&["one", "three", "two", "zero"]));
        let mut session = variant_session(account(Some(Track::Java)));
        solve_all(&mut session);
        assert!(session.finish().is_ok());
        // An account whose stored track is unknown gets the originals too.
        let mut session = variant_session(account(None));
        solve_all(&mut session);
        assert!(session.finish().is_ok());
    }

    #[test]
    fn guest_gets_original() {
        let guest = Player::Guest(&Progress::default());
        assert_eq!(guest.track(), None);
        let (code, lang, incident, question) = shown_versions(guest);
        assert_eq!((code.as_str(), lang.as_str()), ("x\ny\nz", "java"));
        assert_eq!(incident, strings(&["a", "b"]));
        assert_eq!(question, strings(&["one", "three", "two", "zero"]));
        let mut session = variant_session(Player::Guest(&Progress::default()));
        solve_all(&mut session);
        assert!(session.finish().is_ok());
    }

    #[test]
    fn review_uses_same_id_across_tracks() {
        // Three required chapters of one question each, every question
        // with a Rust variant whose right option is another text.
        let (lesson, mut assessment) = review_master(&[1, 1, 1]);
        for item in &mut assessment.questions {
            let mut texts = item.texts.clone();
            for text in texts.values_mut() {
                text.options = strings(&["wrong", "rust right"]);
            }
            item.variants = vec![QuestionVariantItem {
                track: Track::Rust,
                key: AnswerKey::Choice { answer: 1 },
                tag: "rust".to_string(),
                lang: None,
                texts,
            }];
        }
        // The ids asked, answering each with the option `right_text`.
        let asked = |track: Option<Track>, right_text: &str, seed: u64| -> Vec<QuestionId> {
            let mut session = start_review(
                &lesson,
                Some(&assessment),
                Lang::En,
                track,
                1,
                Rng::new(seed),
            )
            .unwrap();
            let mut ids = Vec::new();
            while let Ok(asked) = session.next_question() {
                let ServerMsg::QuestionAsked { id, .. } = &asked else {
                    panic!("a question");
                };
                let pick = Pick::Option(index_of(&shown(&asked), right_text));
                assert!(right(&session.answer_question(id, pick).unwrap()));
                ids.push(id.clone());
            }
            let reviewed = session.reviewed().expect("the review is over");
            assert!(reviewed.passed && reviewed.step == 2);
            ids
        };
        // The same draw gives the same ids on every track; only the text
        // and the key are the track's.
        for seed in 0..8 {
            let java = asked(Some(Track::Java), "right", seed);
            assert_eq!(java.len(), 3);
            assert_eq!(asked(Some(Track::Rust), "rust right", seed), java);
            assert_eq!(asked(None, "right", seed), java);
        }
    }

    /// Which question it was, in the words of the server: the variant shown,
    /// not the player's track, and the language of the text, not theirs.
    #[test]
    fn served_says_what_was_shown() {
        let rust = account(Some(Track::Rust));
        for (player, variant) in [
            (rust, Some(Track::Rust)),
            (account(Some(Track::Java)), None),
            (account(None), None),
            (Player::Guest(&Progress::default()), None),
        ] {
            let mut session = variant_session(player);
            assert_eq!(session.served(), None, "nothing asked yet");
            session.next_question().unwrap();
            // An answer to another question is judged by nobody.
            assert!(
                session
                    .answer_question(&qid("c1-q2"), Pick::Line(1))
                    .is_err()
            );
            session
                .answer_question(&qid("c1-q1"), Pick::Option(9))
                .unwrap();
            let served = Served {
                place: QuestionPlace::Chapter,
                source: "rtt".to_string(),
                question: qid("c1-q1"),
                variant,
                // Asked for in English; these texts are in Portuguese only.
                lang: Lang::Pt,
            };
            assert_eq!(session.served(), Some(served));
        }

        // The third question has no Rust variant.
        let item = &variant_assessment().questions[2];
        let track = Some(Track::Rust);
        assert_eq!(variant_assessment().variant_track(&item.id, track), None);

        // With an English text, it is what an English player sees.
        let mut assessment = variant_assessment();
        let texts = &mut assessment.questions[0].texts;
        let english = texts[&Lang::Pt].clone();
        texts.insert(Lang::En, english);
        for (lang, shown) in [(Lang::En, Lang::En), (Lang::Pt, Lang::Pt)] {
            let asked = super::question(&assessment.questions[0], lang, None).unwrap();
            assert_eq!(asked.text_lang, shown);
        }
    }

    #[test]
    fn a_review_says_it_is_one() {
        let (lesson, assessment) = review_master(&[1, 1, 1]);
        let mut session =
            start_review(&lesson, Some(&assessment), Lang::Pt, None, 0, Rng::new(3)).unwrap();
        let ServerMsg::QuestionAsked { id, .. } = session.next_question().unwrap() else {
            panic!("a question");
        };
        session.answer_question(&id, Pick::Option(9)).unwrap();
        let served = session.served().unwrap();
        assert_eq!((served.place, served.question), (QuestionPlace::Review, id));
    }

    /// A choice brings its code as the content has it, with its language.
    /// Without code there is no language either, even if its meta names
    /// one, so the JSON of a plain choice does not change.
    #[test]
    fn choice_view_has_its_code_and_language() {
        let view = |code: Option<&str>| {
            let question = Question {
                id: qid("c1-q1"),
                chapter: None,
                key: AnswerKey::Choice { answer: 0 },
                lang: Some("java".to_string()),
                nature: None,
                text: QuestionItemText {
                    q: None,
                    options: strings(&["a", "b"]),
                    // Book ch. 6 (Option): `map` changes what is inside
                    // and leaves a `None` alone.
                    code: code.map(str::to_string),
                    why: "why".to_string(),
                },
                variant: None,
                text_lang: Lang::Pt,
            };
            question.view(&[1, 0])
        };
        let code = "    if (x) {\n        a();\n    }\n";
        assert_eq!(
            view(Some(code)),
            QuestionView::Choice {
                q: None,
                options: strings(&["b", "a"]),
                snippet: Some(code.to_string()),
                lang: Some("java".to_string()),
            }
        );
        assert_eq!(
            view(None),
            QuestionView::Choice {
                q: None,
                options: strings(&["b", "a"]),
                snippet: None,
                lang: None,
            }
        );
    }

    #[test]
    fn filled_line_without_blank_is_the_option() {
        assert_eq!(filled_line(Some("a\nb"), "x"), "x");
        assert_eq!(filled_line(None, "x"), "x");
        assert_eq!(filled_line(Some("x = ____;"), "1"), "x = 1;");
    }

    fn step(session: &Session) -> Option<StudyStep> {
        session.place().map(|place| place.step)
    }

    #[test]
    fn a_wrong_answer_or_a_look_back_is_the_same_place() {
        let mut session = session(1);
        assert_eq!(step(&session), Some(StudyStep::Reading));
        session.open_slot(&slot("c1-trap")).unwrap();
        let trap = session.place();
        session
            .answer_slot(&slot("c1-trap"), Pick::Line(1))
            .unwrap();
        assert_eq!(session.place(), trap);
        session
            .answer_slot(&slot("c1-trap"), Pick::Line(3))
            .unwrap();
        assert_eq!(step(&session), Some(StudyStep::Reading));
        // Opening a solved slot again is looking back, not moving on.
        session.open_slot(&slot("c1-trap")).unwrap();
        assert_eq!(step(&session), Some(StudyStep::Reading));

        let asked = session.next_question().unwrap();
        let question = session.place();
        assert_eq!(step(&session), Some(StudyStep::Question { n: 1 }));
        let wrong = Pick::Option(index_of(&shown(&asked), "zero"));
        session.answer_question(&qid("c1-q1"), wrong).unwrap();
        assert_eq!(session.place(), question);
    }

    #[test]
    fn a_review_has_no_place_to_ask_from() {
        let (lesson, assessment) = review_master(&[1, 1, 1]);
        let session =
            start_review(&lesson, Some(&assessment), Lang::En, None, 0, Rng::new(3)).unwrap();
        assert_eq!(session.place(), None);
    }

    #[tokio::test]
    async fn a_chapter_of_another_master_cannot_ask_this_circle() {
        let circles = std::sync::Arc::new(crate::circle::Circles::default());
        let settings = crate::Settings::default();
        let mut link = crate::circle::CircleLink::new(circles, &settings);
        let id = PlayerId(1);
        let view = CircleMember {
            id,
            name: "sailor".to_string(),
            look: Look {
                hair: 0,
                hair_color: 0,
                skin: 0,
                shirt: 0,
                cap: false,
                glasses: false,
                beard: false,
            },
            chapter: Some(1),
            help: None,
        };
        link.join(
            protocol::Lang::En,
            m("sorting"),
            view,
            Who::Guest(id),
            Default::default(),
        );
        assert_eq!(
            link.ask_for_help(session(1).place(), settings.help_every),
            Err(CircleRefusal::NoChapter)
        );
    }

    #[tokio::test]
    async fn another_trap_or_incident_ends_the_request_for_help() {
        // A second trap in the chapter: both are `StudyStep::Trap`, so only
        // the slot tells them apart.
        let mut lesson = lesson();
        lesson.chapters[0]
            .files
            .push(file(FileRoleView::Trap, Some("c1-trap-b")));
        let mut assessment = assessment();
        let mut second = assessment.traps[0].clone();
        second.slot = "c1-trap-b".to_string();
        assessment.traps.push(second);
        for (from, to) in [("c1-trap", "c1-trap-b"), ("c1-trap", "c1-incident")] {
            let mut session = start(
                &outline(),
                &lesson,
                Some(&assessment),
                Player::Account {
                    progress: &Progress::default(),
                    track: None,
                },
                Lang::En,
                1,
                Rng::new(1),
            )
            .expect("chapter 1 starts");
            let circles = std::sync::Arc::new(crate::circle::Circles::default());
            let settings = crate::Settings::default();
            let mut link = crate::circle::CircleLink::new(circles, &settings);
            let id = PlayerId(1);
            let view = CircleMember {
                id,
                name: "sailor".to_string(),
                look: Look {
                    hair: 0,
                    hair_color: 0,
                    skin: 0,
                    shirt: 0,
                    cap: false,
                    glasses: false,
                    beard: false,
                },
                chapter: Some(1),
                help: None,
            };
            link.join(
                protocol::Lang::En,
                m("rtt"),
                view,
                Who::Guest(id),
                Default::default(),
            );
            session.open_slot(&slot(from)).unwrap();
            link.ask_for_help(session.place(), settings.help_every)
                .unwrap();
            session.open_slot(&slot(to)).unwrap();
            link.follow(session.place().as_ref());

            // The snapshot, the request to itself, and its end.
            let mut got = Vec::new();
            for _ in 0..3 {
                let next = tokio::time::timeout(std::time::Duration::from_secs(20), link.next());
                got.push(next.await.expect("a message from the circle"));
            }
            assert!(
                matches!(got[2], ServerMsg::CircleHelp { step: None, .. }),
                "{from} to {to}: {got:?}"
            );
        }
    }
}
