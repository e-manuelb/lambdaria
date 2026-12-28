//! One chapter played against the server (M3 Task 17, ADR 030): what the
//! IDE sends and what it shows of the traps, the incidents and `quiz.sh`.
//!
//! The server is the judge. This machine never knows a right line or a
//! right option: it keeps the views the server sent, the pick the player
//! made, and the result the server gave for it. "Next" unlocks only on a
//! right result from the server. Every method that acts returns the
//! message to send (if any); [`ChapterPlay::on_server`] takes one server
//! frame and returns what must follow it.
//!
//! Plain Rust, tested on the host.

use std::collections::BTreeMap;

use lambdaria_shared::content::{MasterId, QuestionId, SlotId};
use lambdaria_shared::protocol::{ClientMsg, ServerMsg};
use lambdaria_shared::study::{Pick, QuestionView, SlotView, StudyRefusal};

/// What the server said about one pick.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Verdict {
    /// What the player picked (a line, or an option as shown).
    pub pick: Pick,
    pub right: bool,
    /// For a slot: the hint when wrong (an incident may have none), the
    /// explanation when right. For a question: its `why`.
    pub text: Option<String>,
    /// A solved trap's line (only when right).
    pub line: Option<u16>,
    /// A `complete` question's filled code line (only when right).
    pub filled: Option<String>,
}

/// A trap or an incident of the chapter.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SlotPlay {
    /// What the server showed (`SlotOpened`).
    pub view: Option<SlotView>,
    /// `OpenSlot` is wanted (sent, or to send once the chapter started).
    wanted: bool,
    /// The pick sent, waiting for its result.
    // Book ch. 17 (async): the result arrives later, as its own frame, so
    // what was sent is kept here until then (and dropped if the
    // connection goes).
    sent: Option<Pick>,
    /// The result of the last pick.
    pub verdict: Option<Verdict>,
}

impl SlotPlay {
    /// The server said the last pick was right.
    pub fn solved(&self) -> bool {
        self.verdict.as_ref().is_some_and(|v| v.right)
    }

    /// A pick is on its way to the server.
    pub fn waiting(&self) -> bool {
        self.sent.is_some()
    }
}

/// A question as the server asked it (`QuestionAsked`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Asked {
    pub id: QuestionId,
    /// Its number (from 1) and how many the chapter has.
    pub n: u8,
    pub of: u8,
    pub view: QuestionView,
}

/// `quiz.sh`: the question asked now and its result.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct QuizPlay {
    pub asked: Option<Asked>,
    /// The option marked and not sent yet: only "Answer" sends it.
    // Book ch. 6 (`Option`): `None` is "nothing chosen", which no option
    // number could say.
    chosen: Option<u8>,
    /// `NextQuestion` is wanted (sent, or to send once started).
    wanted: bool,
    sent: Option<Pick>,
    pub verdict: Option<Verdict>,
    /// After a wrong answer the server asks the same question again, with
    /// a new order; it shows when the player taps "Answer again".
    again: Option<Asked>,
    /// The question shown is asked again ("Try again").
    pub retry: bool,
}

impl QuizPlay {
    /// The question shown was answered right.
    pub fn right(&self) -> bool {
        self.verdict.as_ref().is_some_and(|v| v.right)
    }

    /// It was the chapter's last question.
    pub fn is_last(&self) -> bool {
        self.asked.as_ref().is_some_and(|a| a.n >= a.of)
    }

    /// The player may pick now: asked, not answered yet, nothing on its way.
    pub fn can_pick(&self) -> bool {
        self.asked.is_some() && self.verdict.is_none() && self.sent.is_none()
    }

    /// The option the player marked, by its place on the screen.
    pub fn chosen(&self) -> Option<u8> {
        self.chosen
    }

    /// The answer is on its way to the server.
    pub fn waiting(&self) -> bool {
        self.sent.is_some()
    }
}

/// How a spaced review ended, as the server said (`ReviewDone`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ended {
    pub passed: bool,
    /// Days until the master's next review.
    pub next_due_in_days: u32,
    /// The chapters with a wrong answer, sorted (empty from an older
    /// server).
    pub missed: Vec<u8>,
}

/// One chapter going on, as the server last described it. A spaced
/// review (M3 Task 18) plays the same way, with questions only: it starts
/// with `StartReview`, and the server ends it by itself after the right
/// answer to its last question (`ReviewDone`).
#[derive(Debug, Clone, PartialEq)]
pub struct ChapterPlay {
    master: MasterId,
    /// The chapter's index; 0 for a review.
    chapter: u8,
    /// A spaced review instead of a chapter.
    review: bool,
    /// The review's result, once the server sent it.
    ended: Option<Ended>,
    /// The player pressed "Finish review": the ending shows once `ended`
    /// is here.
    show_end: bool,
    /// `ChapterStarted` arrived for this chapter.
    started: bool,
    /// How many questions the chapter has (from `ChapterStarted`).
    questions: Option<u8>,
    slots: BTreeMap<SlotId, SlotPlay>,
    pub quiz: QuizPlay,
    /// `FinishChapter` was sent.
    finishing: bool,
    /// `ChapterDone` arrived.
    done: bool,
    /// The connection dropped; the chapter restarts when it is back.
    lost: bool,
    /// The chapter started over after a reconnect.
    restarted: bool,
    /// The content has no quiz: nothing can be judged.
    unavailable: bool,
    /// The last refusal, until the next frame that moves the chapter on.
    refusal: Option<StudyRefusal>,
    /// How many times it started over: the IDE goes back to step 1 when
    /// this changes.
    epoch: u32,
}

/// The Fluent key of the text shown for a refusal.
pub fn refusal_key(reason: StudyRefusal) -> &'static str {
    // Book ch. 6 (`match` on an enum): one text per reason, and a new
    // reason in `shared` fails to compile here until it has one.
    match reason {
        StudyRefusal::Locked => "study-locked",
        StudyRefusal::OutOfOrder => "study-out-of-order",
        StudyRefusal::SignInToPlay => "island-guest-sign-in",
        StudyRefusal::AssessmentUnavailable => "assessment-unavailable",
        StudyRefusal::NotAsked => "study-not-asked",
        StudyRefusal::NoSession => "study-no-session",
        StudyRefusal::SlowDown => "study-slow-down",
        StudyRefusal::ServerError => "study-server-error",
    }
}

impl ChapterPlay {
    /// Chapter `chapter` of `master`, and the `StartChapter` to send.
    pub fn start(master: MasterId, chapter: u8) -> (ChapterPlay, ClientMsg) {
        let play = ChapterPlay {
            master,
            chapter,
            review: false,
            ended: None,
            show_end: false,
            started: false,
            questions: None,
            slots: BTreeMap::new(),
            quiz: QuizPlay::default(),
            finishing: false,
            done: false,
            lost: false,
            restarted: false,
            unavailable: false,
            refusal: None,
            epoch: 0,
        };
        let msg = play.start_msg();
        (play, msg)
    }

    /// A spaced review of `master`, and the `StartReview` to send.
    pub fn review(master: MasterId) -> (ChapterPlay, ClientMsg) {
        let (mut play, _) = ChapterPlay::start(master, 0);
        play.review = true;
        let msg = play.start_msg();
        (play, msg)
    }

    fn start_msg(&self) -> ClientMsg {
        if self.review {
            return ClientMsg::StartReview {
                master: self.master.clone(),
            };
        }
        ClientMsg::StartChapter {
            master: self.master.clone(),
            chapter: self.chapter,
        }
    }

    pub fn master(&self) -> &MasterId {
        &self.master
    }

    /// Whether this is a spaced review instead of a chapter.
    pub fn is_review(&self) -> bool {
        self.review
    }

    /// "Finish review" was pressed: the ending, here or on its way, takes
    /// the question's place.
    pub fn ending_asked(&self) -> bool {
        self.show_end
    }

    /// The review's ending, once the player asked for it and the server
    /// sent it.
    pub fn ending(&self) -> Option<Ended> {
        self.ended.clone().filter(|_| self.show_end)
    }

    /// "Finish review" was pressed, and the server's result is on its way.
    pub fn ending_soon(&self) -> bool {
        self.show_end && self.ended.is_none()
    }

    pub fn slot(&self, id: &SlotId) -> Option<&SlotPlay> {
        self.slots.get(id)
    }

    pub fn slot_solved(&self, id: &SlotId) -> bool {
        self.slot(id).is_some_and(SlotPlay::solved)
    }

    /// Whether `quiz.sh` is done for "Next": its question answered right,
    /// or a chapter without questions.
    pub fn quiz_done(&self) -> bool {
        self.quiz.right() || (self.started && self.questions == Some(0))
    }

    /// Whether the next step of `quiz.sh` is finishing the chapter.
    pub fn quiz_last(&self) -> bool {
        self.quiz.is_last() || self.questions == Some(0)
    }

    pub fn is_done(&self) -> bool {
        self.done
    }

    pub fn is_lost(&self) -> bool {
        self.lost
    }

    pub fn restarted(&self) -> bool {
        self.restarted
    }

    pub fn unavailable(&self) -> bool {
        self.unavailable
    }

    pub fn refusal(&self) -> Option<StudyRefusal> {
        self.refusal
    }

    pub fn epoch(&self) -> u32 {
        self.epoch
    }

    /// Nothing can be sent now: the connection is down, or the chapter is
    /// finishing.
    fn blocked(&self) -> bool {
        self.lost || self.finishing || self.done || self.show_end
    }

    /// The IDE reached the trap or incident `slot`: `OpenSlot`, now or once
    /// the chapter started. Opened already: nothing.
    pub fn open_slot(&mut self, slot: &SlotId) -> Option<ClientMsg> {
        let ready = self.started && !self.lost;
        let entry = self.slots.entry(slot.clone()).or_default();
        if entry.view.is_some() || entry.wanted {
            return None;
        }
        entry.wanted = true;
        ready.then(|| ClientMsg::OpenSlot { slot: slot.clone() })
    }

    /// A click on line `line` of the open trap `slot`.
    pub fn pick_line(&mut self, slot: &SlotId, line: u16) -> Option<ClientMsg> {
        let is_trap = |s: &SlotPlay| matches!(s.view, Some(SlotView::Trap { .. }));
        self.answer_slot(slot, Pick::Line(line), is_trap)
    }

    /// A tap on option `option` (as shown) of the open incident `slot`.
    pub fn pick_option(&mut self, slot: &SlotId, option: u8) -> Option<ClientMsg> {
        let is_incident = |s: &SlotPlay| matches!(s.view, Some(SlotView::Incident { .. }));
        self.answer_slot(slot, Pick::Option(option), is_incident)
    }

    fn answer_slot(
        &mut self,
        slot: &SlotId,
        pick: Pick,
        fits: impl Fn(&SlotPlay) -> bool,
    ) -> Option<ClientMsg> {
        if self.blocked() {
            return None;
        }
        // Book ch. 6 (`Option` and `?`): an unknown slot ends here.
        let entry = self.slots.get_mut(slot)?;
        if !fits(entry) || entry.solved() || entry.waiting() {
            return None;
        }
        entry.sent = Some(pick);
        Some(ClientMsg::AnswerSlot {
            slot: slot.clone(),
            pick,
        })
    }

    /// The IDE reached `quiz.sh`: the first `NextQuestion`, now or once
    /// the chapter started.
    pub fn enter_quiz(&mut self) -> Option<ClientMsg> {
        if self.quiz.asked.is_some() || self.quiz.wanted {
            return None;
        }
        self.quiz.wanted = true;
        (self.started && !self.lost).then_some(ClientMsg::NextQuestion)
    }

    /// Marks option `option` (as shown) of the question. Nothing goes to
    /// the server, so the player may still change it. Returns whether it
    /// changed anything.
    pub fn choose(&mut self, option: u8) -> bool {
        if self.blocked() || !self.quiz.can_pick() || self.quiz.chosen == Some(option) {
            return false;
        }
        // Book ch. 6 (`match`): a `bug` question has lines and no options.
        let count = match self.quiz.asked.as_ref().map(|asked| &asked.view) {
            Some(QuestionView::Choice { options, .. } | QuestionView::Complete { options, .. }) => {
                options.len()
            }
            Some(QuestionView::Bug { .. }) | None => 0,
        };
        if usize::from(option) >= count {
            return false;
        }
        self.quiz.chosen = Some(option);
        true
    }

    /// "Answer": sends the marked option, once. A refusal keeps the mark, so
    /// the player can send it again.
    pub fn answer_chosen(&mut self) -> Option<ClientMsg> {
        // Book ch. 6 (`Option` and `?`): with nothing marked it ends here.
        let option = self.quiz.chosen?;
        self.answer(Pick::Option(option))
    }

    /// An answer to the question shown: a line or an option as shown.
    pub fn answer(&mut self, pick: Pick) -> Option<ClientMsg> {
        if self.blocked() || !self.quiz.can_pick() {
            return None;
        }
        let asked = self.quiz.asked.as_ref()?;
        self.quiz.sent = Some(pick);
        Some(ClientMsg::AnswerQuestion {
            question: asked.id.clone(),
            pick,
        })
    }

    /// "Answer again" after a wrong answer: the server's new asking of
    /// the same question. Returns whether it changed anything.
    pub fn answer_again(&mut self) -> bool {
        if self.quiz.right() {
            return false;
        }
        match self.quiz.again.take() {
            Some(again) => {
                self.quiz.asked = Some(again);
                self.quiz.chosen = None;
                self.quiz.verdict = None;
                self.quiz.retry = true;
                true
            }
            None => false,
        }
    }

    /// "Next question" or "Finish chapter" on `quiz.sh`, only after the
    /// server said the answer was right.
    pub fn next_question(&mut self) -> Option<ClientMsg> {
        if self.blocked() || !self.quiz_done() || self.quiz.wanted {
            return None;
        }
        if self.quiz_last() {
            // A review ends by itself on the server: "Finish review" only
            // shows the result it sent.
            if self.review {
                self.show_end = true;
                return None;
            }
            self.finishing = true;
            return Some(ClientMsg::FinishChapter);
        }
        self.quiz.wanted = true;
        Some(ClientMsg::NextQuestion)
    }

    /// The player closes the chapter: the server drops it, keeping nothing.
    pub fn leave(&self) -> Option<ClientMsg> {
        (!self.done && self.ended.is_none() && !self.lost).then_some(ClientMsg::LeaveStudy)
    }

    /// The connection dropped: the server forgot this chapter.
    pub fn on_disconnect(&mut self) {
        if self.done || self.ended.is_some() {
            return;
        }
        self.lost = true;
        self.started = false;
        // Nothing on its way will be answered.
        for slot in self.slots.values_mut() {
            slot.sent = None;
        }
        self.quiz.sent = None;
        // The server asks again from the start, perhaps in another order: a
        // mark kept here could land on another answer.
        self.quiz.chosen = None;
        self.finishing = false;
    }

    /// Takes in one server frame; returns the messages that must follow.
    pub fn on_server(&mut self, msg: &ServerMsg) -> Vec<ClientMsg> {
        // Book ch. 6 (`match` on the server's enum): each study frame moves
        // the chapter on; every other frame leaves it as it is.
        match msg {
            // Back in a room after the connection dropped: the server lost
            // the chapter, so it starts over (nothing is saved before
            // `ChapterDone`).
            ServerMsg::Welcome { .. } if self.lost => vec![self.restart()],
            ServerMsg::ChapterStarted {
                master,
                chapter,
                questions,
                ..
            } if !self.review && *master == self.master && *chapter == self.chapter => {
                self.on_started(*questions)
            }
            ServerMsg::ReviewStarted { master, questions }
                if self.review && *master == self.master =>
            {
                self.on_started(*questions)
            }
            ServerMsg::ReviewDone {
                master,
                passed,
                next_due_in_days,
                missed,
            } if self.review && *master == self.master => {
                self.ended = Some(Ended {
                    passed: *passed,
                    next_due_in_days: *next_due_in_days,
                    missed: missed.clone(),
                });
                Vec::new()
            }
            ServerMsg::SlotOpened { slot, view } => {
                let entry = self.slots.entry(slot.clone()).or_default();
                entry.view = Some(view.clone());
                self.refusal = None;
                Vec::new()
            }
            ServerMsg::SlotResult {
                slot,
                right,
                text,
                line,
            } => {
                if let Some(entry) = self.slots.get_mut(slot)
                    && let Some(pick) = entry.sent.take()
                {
                    entry.verdict = Some(Verdict {
                        pick,
                        right: *right,
                        text: text.clone(),
                        line: *line,
                        filled: None,
                    });
                    self.refusal = None;
                }
                Vec::new()
            }
            ServerMsg::QuestionAsked { id, n, of, view } => {
                let asked = Asked {
                    id: id.clone(),
                    n: *n,
                    of: *of,
                    view: view.clone(),
                };
                let wrong_here = self.quiz.verdict.as_ref().is_some_and(|v| !v.right)
                    && self.quiz.asked.as_ref().is_some_and(|a| a.id == *id);
                if wrong_here {
                    // The same question, asked again in a new order: it
                    // waits for "Answer again".
                    self.quiz.again = Some(asked);
                } else {
                    self.quiz = QuizPlay {
                        asked: Some(asked),
                        ..QuizPlay::default()
                    };
                }
                self.refusal = None;
                Vec::new()
            }
            ServerMsg::QuestionResult {
                id,
                right,
                why,
                filled,
                ..
            } => {
                let asked_here = self.quiz.asked.as_ref().is_some_and(|a| a.id == *id);
                if asked_here && let Some(pick) = self.quiz.sent.take() {
                    self.quiz.verdict = Some(Verdict {
                        pick,
                        right: *right,
                        text: Some(why.clone()),
                        line: None,
                        filled: filled.clone(),
                    });
                    self.refusal = None;
                }
                Vec::new()
            }
            ServerMsg::ChapterDone {
                master, chapter, ..
            } if *master == self.master && *chapter == self.chapter => {
                self.done = true;
                self.finishing = false;
                Vec::new()
            }
            ServerMsg::StudyRefused { reason } => {
                self.refuse(*reason);
                Vec::new()
            }
            _ => Vec::new(),
        }
    }

    /// A refusal: nothing changed on the server, so whatever was on its
    /// way may be tried again.
    fn refuse(&mut self, reason: StudyRefusal) {
        self.refusal = Some(reason);
        if reason == StudyRefusal::AssessmentUnavailable {
            self.unavailable = true;
        }
        for slot in self.slots.values_mut() {
            slot.sent = None;
        }
        self.quiz.sent = None;
        // Once started, an `OpenSlot` or `NextQuestion` refused was not
        // done: the IDE may ask again (showing the file again does).
        // Before that, they wait for `ChapterStarted`.
        if self.started {
            for slot in self.slots.values_mut().filter(|s| s.view.is_none()) {
                slot.wanted = false;
            }
            self.quiz.wanted = false;
        }
        self.finishing = false;
    }

    /// `ChapterStarted` or `ReviewStarted` with `questions` questions:
    /// what was asked for before it is sent now.
    fn on_started(&mut self, questions: u8) -> Vec<ClientMsg> {
        self.started = true;
        self.questions = Some(questions);
        self.refusal = None;
        // What the IDE asked for before the chapter started.
        // Book ch. 13 (iterators): the wanted slots without a view
        // become `OpenSlot` messages, in slot order.
        let mut out: Vec<ClientMsg> = self
            .slots
            .iter()
            .filter(|(_, s)| s.wanted && s.view.is_none())
            .map(|(id, _)| ClientMsg::OpenSlot { slot: id.clone() })
            .collect();
        if self.quiz.wanted && self.quiz.asked.is_none() {
            out.push(ClientMsg::NextQuestion);
        }
        out
    }

    /// Starts the chapter over (after a reconnect): everything judged is
    /// forgotten, as on the server.
    fn restart(&mut self) -> ClientMsg {
        let (fresh, msg) = if self.review {
            ChapterPlay::review(self.master.clone())
        } else {
            ChapterPlay::start(self.master.clone(), self.chapter)
        };
        let epoch = self.epoch + 1;
        *self = ChapterPlay {
            restarted: true,
            epoch,
            ..fresh
        };
        msg
    }
}

#[cfg(test)]
mod tests {
    use lambdaria_shared::protocol::{PlayerId, RoomKind, RoomName};

    use super::*;

    fn rtt() -> MasterId {
        MasterId::new("round-trip-time").unwrap()
    }

    fn slot(id: &str) -> SlotId {
        SlotId::new(id).unwrap()
    }

    fn qid(id: &str) -> QuestionId {
        QuestionId::new(id).unwrap()
    }

    /// Chapter 1, started by the server with one trap, one incident and
    /// two questions.
    fn started() -> ChapterPlay {
        let (mut play, msg) = ChapterPlay::start(rtt(), 1);
        assert_eq!(
            msg,
            ClientMsg::StartChapter {
                master: rtt(),
                chapter: 1
            }
        );
        let out = play.on_server(&ServerMsg::ChapterStarted {
            master: rtt(),
            chapter: 1,
            slots: vec![slot("c1-trap-1"), slot("c1-incident-1")],
            questions: 2,
        });
        assert!(out.is_empty());
        play
    }

    fn trap_view() -> SlotView {
        SlotView::Trap {
            code: "a\nb\nc\nd".to_string(),
            lang: "java".to_string(),
            nature: None,
            panels: Vec::new(),
            name: None,
        }
    }

    fn opened_trap() -> ChapterPlay {
        let mut play = started();
        assert_eq!(
            play.open_slot(&slot("c1-trap-1")),
            Some(ClientMsg::OpenSlot {
                slot: slot("c1-trap-1")
            })
        );
        play.on_server(&ServerMsg::SlotOpened {
            slot: slot("c1-trap-1"),
            view: trap_view(),
        });
        play
    }

    fn choice(id: &str, n: u8, options: &[&str]) -> ServerMsg {
        ServerMsg::QuestionAsked {
            id: qid(id),
            n,
            of: 2,
            view: QuestionView::Choice {
                q: Some("q".to_string()),
                options: options.iter().map(|o| o.to_string()).collect(),
                snippet: None,
                lang: None,
            },
        }
    }

    fn result(id: &str, right: bool, filled: Option<&str>) -> ServerMsg {
        ServerMsg::QuestionResult {
            id: qid(id),
            right,
            why: "w".to_string(),
            filled: filled.map(str::to_string),
            chapter: None,
        }
    }

    #[test]
    fn trap_click_sends_line_pick() {
        let mut play = opened_trap();
        assert_eq!(
            play.pick_line(&slot("c1-trap-1"), 4),
            Some(ClientMsg::AnswerSlot {
                slot: slot("c1-trap-1"),
                pick: Pick::Line(4)
            })
        );
        // One pick at a time: a second click waits for the result.
        assert_eq!(play.pick_line(&slot("c1-trap-1"), 2), None);
        // An option is not a trap's kind of answer, and an unknown slot
        // sends nothing.
        play.on_server(&ServerMsg::SlotResult {
            slot: slot("c1-trap-1"),
            right: false,
            text: Some("hint".to_string()),
            line: None,
        });
        assert_eq!(play.pick_option(&slot("c1-trap-1"), 0), None);
        assert_eq!(play.pick_line(&slot("c9-trap-9"), 1), None);
        // After a wrong result the player clicks again.
        assert!(play.pick_line(&slot("c1-trap-1"), 3).is_some());
    }

    #[test]
    fn next_locked_until_server_result() {
        let mut play = opened_trap();
        let trap = slot("c1-trap-1");
        assert!(!play.slot_solved(&trap));
        play.pick_line(&trap, 3);
        // Sent, but not judged: still locked.
        assert!(!play.slot_solved(&trap));
        play.on_server(&ServerMsg::SlotResult {
            slot: trap.clone(),
            right: false,
            text: Some("hint".to_string()),
            line: None,
        });
        assert!(!play.slot_solved(&trap), "a wrong result keeps it locked");
        let verdict = play.slot(&trap).and_then(|s| s.verdict.clone()).unwrap();
        assert_eq!(
            (verdict.pick, verdict.text.as_deref()),
            (Pick::Line(3), Some("hint"))
        );
        play.pick_line(&trap, 2);
        play.on_server(&ServerMsg::SlotResult {
            slot: trap.clone(),
            right: true,
            text: Some("why".to_string()),
            line: Some(2),
        });
        assert!(play.slot_solved(&trap));
        // A result nobody asked for changes nothing.
        let mut fresh = opened_trap();
        fresh.on_server(&ServerMsg::SlotResult {
            slot: trap.clone(),
            right: true,
            text: None,
            line: Some(2),
        });
        assert!(!fresh.slot_solved(&trap));

        // quiz.sh: "Next question" only after the server's right result.
        assert_eq!(play.enter_quiz(), Some(ClientMsg::NextQuestion));
        assert_eq!(play.next_question(), None, "nothing asked yet");
        play.on_server(&choice("c1-q1", 1, &["a", "b"]));
        assert!(!play.quiz_done());
        assert!(play.answer(Pick::Option(1)).is_some());
        assert!(!play.quiz_done(), "sent is not judged");
        assert_eq!(play.next_question(), None);
        play.on_server(&result("c1-q1", true, None));
        assert!(play.quiz_done());
        assert_eq!(play.next_question(), Some(ClientMsg::NextQuestion));
        // The last question, right: "Finish chapter".
        play.on_server(&choice("c1-q2", 2, &["a", "b"]));
        assert!(!play.quiz_done());
        play.answer(Pick::Option(0));
        play.on_server(&result("c1-q2", true, None));
        assert!(play.quiz_last());
        assert_eq!(play.next_question(), Some(ClientMsg::FinishChapter));
        assert_eq!(play.next_question(), None, "sent once");
        play.on_server(&ServerMsg::ChapterDone {
            master: rtt(),
            chapter: 1,
            master_done: false,
            techniques: Vec::new(),
            receipt: None,
        });
        assert!(play.is_done());
    }

    #[test]
    fn wrong_result_reasks_with_new_order() {
        let mut play = started();
        play.enter_quiz();
        play.on_server(&choice("c1-q1", 1, &["a", "b", "c"]));
        play.answer(Pick::Option(0));
        // The server sends the result, then the same question reshuffled.
        play.on_server(&result("c1-q1", false, None));
        play.on_server(&choice("c1-q1", 1, &["c", "a", "b"]));
        // The wrong answer and its why stay on screen until "Answer again".
        let verdict = play.quiz.verdict.clone().unwrap();
        assert!(!verdict.right);
        assert_eq!(verdict.text.as_deref(), Some("w"));
        assert!(!play.quiz.can_pick());
        assert_eq!(play.answer(Pick::Option(1)), None);
        assert_eq!(play.next_question(), None, "still locked");

        assert!(play.answer_again());
        let asked = play.quiz.asked.clone().unwrap();
        assert_eq!(
            asked.view,
            QuestionView::Choice {
                q: Some("q".to_string()),
                options: vec!["c".to_string(), "a".to_string(), "b".to_string()],
                snippet: None,
                lang: None,
            },
            "the server's new order"
        );
        assert!(play.quiz.retry);
        assert!(play.quiz.verdict.is_none());
        assert!(!play.answer_again(), "once per asking");
        assert_eq!(
            play.answer(Pick::Option(1)),
            Some(ClientMsg::AnswerQuestion {
                question: qid("c1-q1"),
                pick: Pick::Option(1)
            })
        );
    }

    /// The first question, asked and not answered.
    fn asked_first() -> ChapterPlay {
        let mut play = started();
        play.enter_quiz();
        play.on_server(&choice("c1-q1", 1, &["a", "b", "c"]));
        play
    }

    fn sends(option: u8) -> Option<ClientMsg> {
        Some(ClientMsg::AnswerQuestion {
            question: qid("c1-q1"),
            pick: Pick::Option(option),
        })
    }

    #[test]
    fn choosing_sends_nothing() {
        let mut play = asked_first();
        assert_eq!(play.quiz.chosen(), None);
        assert_eq!(play.answer_chosen(), None, "nothing marked");
        // `choose` has no message to return; the machine is not waiting for
        // a result either.
        assert!(play.choose(1));
        assert_eq!(play.quiz.chosen(), Some(1));
        assert!(!play.quiz.waiting() && play.quiz.can_pick());
        // An option that is not there marks nothing.
        assert!(!play.choose(3));
        assert_eq!(play.quiz.chosen(), Some(1));
    }

    #[test]
    fn answer_sends_once() {
        let mut play = asked_first();
        play.choose(1);
        assert_eq!(play.answer_chosen(), sends(1));
        // A double click, or Enter and then a click.
        assert_eq!(play.answer_chosen(), None);
        assert!(!play.choose(2), "no change while it is on its way");
        assert_eq!(play.quiz.chosen(), Some(1));
        // The server judges what was sent.
        play.on_server(&result("c1-q1", false, None));
        assert_eq!(play.quiz.verdict.as_ref().unwrap().pick, Pick::Option(1));
        assert_eq!(play.answer_chosen(), None, "judged already");
        // Asked again: the old mark is gone.
        play.on_server(&choice("c1-q1", 1, &["c", "a", "b"]));
        assert!(play.answer_again());
        assert_eq!(play.quiz.chosen(), None);
        // The next question starts with no mark too.
        play.choose(0);
        assert_eq!(play.answer_chosen(), sends(0));
        play.on_server(&result("c1-q1", true, None));
        assert_eq!(play.next_question(), Some(ClientMsg::NextQuestion));
        play.on_server(&choice("c1-q2", 2, &["a", "b"]));
        assert_eq!(play.quiz.chosen(), None);
    }

    #[test]
    fn choice_can_change_before_answering() {
        let mut play = asked_first();
        assert!(play.choose(0));
        assert!(play.choose(2));
        assert!(!play.choose(2), "marked already");
        assert_eq!(play.answer_chosen(), sends(2), "the last one marked");
    }

    #[test]
    fn lost_connection_clears_the_choice() {
        let mut play = asked_first();
        play.choose(1);
        play.on_disconnect();
        assert_eq!(play.quiz.chosen(), None);
        assert!(!play.choose(0), "nothing to mark while it is down");
        assert_eq!(play.answer_chosen(), None);
    }

    #[test]
    fn refused_answer_keeps_the_choice() {
        let mut play = asked_first();
        play.choose(1);
        play.answer_chosen();
        play.on_server(&ServerMsg::StudyRefused {
            reason: StudyRefusal::SlowDown,
        });
        assert_eq!(play.quiz.chosen(), Some(1));
        assert_eq!(play.answer_chosen(), sends(1), "sent again");
    }

    #[test]
    fn question_about_a_line_has_no_option_to_mark() {
        let mut play = started();
        play.enter_quiz();
        play.on_server(&ServerMsg::QuestionAsked {
            id: qid("c1-q1"),
            n: 1,
            of: 2,
            view: QuestionView::Bug {
                q: None,
                code: "a\nb".to_string(),
                lang: None,
                nature: None,
            },
        });
        assert!(!play.choose(0));
        assert!(play.answer(Pick::Line(1)).is_some(), "a tap answers");
    }

    #[test]
    fn complete_shows_filled_line_after_right() {
        let mut play = started();
        play.enter_quiz();
        play.on_server(&ServerMsg::QuestionAsked {
            id: qid("c1-q3"),
            n: 1,
            of: 2,
            view: QuestionView::Complete {
                q: None,
                code: "long rtt = replyAt ____ sentAt;".to_string(),
                lang: Some("java".to_string()),
                options: vec!["+".to_string(), "-".to_string()],
            },
        });
        // Wrong: no filled line.
        play.answer(Pick::Option(0));
        play.on_server(&result("c1-q3", false, None));
        assert_eq!(play.quiz.verdict.as_ref().unwrap().filled, None);
        play.on_server(&ServerMsg::QuestionAsked {
            id: qid("c1-q3"),
            n: 1,
            of: 2,
            view: QuestionView::Complete {
                q: None,
                code: "long rtt = replyAt ____ sentAt;".to_string(),
                lang: Some("java".to_string()),
                options: vec!["-".to_string(), "+".to_string()],
            },
        });
        play.answer_again();
        play.answer(Pick::Option(0));
        play.on_server(&result("c1-q3", true, Some("long rtt = replyAt - sentAt;")));
        let verdict = play.quiz.verdict.clone().unwrap();
        assert!(verdict.right);
        assert_eq!(
            verdict.filled.as_deref(),
            Some("long rtt = replyAt - sentAt;")
        );
    }

    #[test]
    fn refusal_maps_to_key() {
        // Each reason has its own text, and a refusal frees what was on its
        // way so it may be tried again.
        let keys: std::collections::HashSet<&str> =
            StudyRefusal::ALL.into_iter().map(refusal_key).collect();
        assert_eq!(keys.len(), StudyRefusal::ALL.len());
        assert_eq!(
            refusal_key(StudyRefusal::AssessmentUnavailable),
            "assessment-unavailable"
        );
        assert_eq!(refusal_key(StudyRefusal::SlowDown), "study-slow-down");

        let mut play = opened_trap();
        play.pick_line(&slot("c1-trap-1"), 2);
        play.on_server(&ServerMsg::StudyRefused {
            reason: StudyRefusal::SlowDown,
        });
        assert_eq!(play.refusal(), Some(StudyRefusal::SlowDown));
        assert!(!play.unavailable());
        assert!(play.pick_line(&slot("c1-trap-1"), 2).is_some());
        // The next frame that moves on clears the notice.
        play.on_server(&ServerMsg::SlotResult {
            slot: slot("c1-trap-1"),
            right: false,
            text: None,
            line: None,
        });
        assert_eq!(play.refusal(), None);

        // Without the quiz, nothing can be judged until it starts over.
        let (mut bare, _) = ChapterPlay::start(rtt(), 1);
        bare.on_server(&ServerMsg::StudyRefused {
            reason: StudyRefusal::AssessmentUnavailable,
        });
        assert!(bare.unavailable());
    }

    /// A spaced review (M3 Task 18): questions only, ended by the server
    /// after the right answer to the last one; "Finish review" sends
    /// nothing and shows the server's result.
    #[test]
    fn review_runs_until_the_server_ends_it() {
        // The review's only question (the master has one).
        let only = || match choice("q1", 1, &["a", "b"]) {
            ServerMsg::QuestionAsked { id, view, .. } => ServerMsg::QuestionAsked {
                id,
                n: 1,
                of: 1,
                view,
            },
            other => other,
        };
        let (mut play, msg) = ChapterPlay::review(rtt());
        assert_eq!(msg, ClientMsg::StartReview { master: rtt() });
        // The view asks for the first question before the server answers.
        assert_eq!(play.enter_quiz(), None);
        assert!(
            play.on_server(&ServerMsg::ChapterStarted {
                master: rtt(),
                chapter: 0,
                slots: Vec::new(),
                questions: 1,
            })
            .is_empty(),
            "a chapter frame is not this review's"
        );
        let out = play.on_server(&ServerMsg::ReviewStarted {
            master: rtt(),
            questions: 1,
        });
        assert_eq!(out, vec![ClientMsg::NextQuestion]);
        play.on_server(&only());
        // Fewer questions than 3: this one is the last.
        assert!(play.quiz.is_last());
        assert!(play.answer(Pick::Option(0)).is_some());
        play.on_server(&result("q1", true, None));
        play.on_server(&ServerMsg::ReviewDone {
            master: rtt(),
            passed: true,
            next_due_in_days: 7,
            missed: Vec::new(),
        });
        // The result waits for "Finish review"…
        assert_eq!(play.ending(), None);
        assert_eq!(play.next_question(), None, "nothing to send");
        assert_eq!(
            play.ending(),
            Some(Ended {
                passed: true,
                next_due_in_days: 7,
                missed: Vec::new(),
            })
        );
        // …and the review is over: closing sends nothing.
        assert_eq!(play.leave(), None);

        // Pressed before `ReviewDone` arrives: the ending waits for it.
        let (mut play, _) = ChapterPlay::review(rtt());
        play.enter_quiz();
        play.on_server(&ServerMsg::ReviewStarted {
            master: rtt(),
            questions: 1,
        });
        play.on_server(&only());
        play.answer(Pick::Option(1));
        play.on_server(&result("q1", true, None));
        assert_eq!(play.next_question(), None);
        assert!(play.ending_soon());
        play.on_server(&ServerMsg::ReviewDone {
            master: rtt(),
            passed: false,
            next_due_in_days: 1,
            missed: vec![1],
        });
        assert_eq!(
            play.ending().map(|e| (e.passed, e.missed)),
            Some((false, vec![1]))
        );

        // A dropped connection restarts the review, not a chapter.
        let (mut play, _) = ChapterPlay::review(rtt());
        play.on_disconnect();
        let welcome = ServerMsg::Welcome {
            you: PlayerId(1),
            room: RoomName {
                key: RoomKind::Plaza,
                n: 1,
                lang: lambdaria_shared::Lang::Pt,
                place: None,
            },
            players: Vec::new(),
        };
        assert_eq!(
            play.on_server(&welcome),
            vec![ClientMsg::StartReview { master: rtt() }]
        );
    }

    #[test]
    fn reconnect_restarts_chapter() {
        let mut play = opened_trap();
        play.pick_line(&slot("c1-trap-1"), 2);
        play.on_server(&ServerMsg::SlotResult {
            slot: slot("c1-trap-1"),
            right: true,
            text: Some("why".to_string()),
            line: Some(2),
        });
        play.enter_quiz();
        assert_eq!(play.epoch(), 0);

        play.on_disconnect();
        assert!(play.is_lost());
        // While it is down, nothing goes out.
        assert_eq!(play.answer(Pick::Option(0)), None);
        assert_eq!(play.leave(), None);
        // A `Welcome` while connected (a door) changes nothing...
        let welcome = ServerMsg::Welcome {
            you: PlayerId(1),
            room: RoomName {
                key: RoomKind::Plaza,
                n: 1,
                lang: lambdaria_shared::Lang::En,
                place: None,
            },
            players: Vec::new(),
        };
        let mut connected = opened_trap();
        assert!(connected.on_server(&welcome).is_empty());
        // ...but after a drop it starts the chapter over: nothing judged is
        // kept, the IDE goes back to step 1, with the notice.
        assert_eq!(
            play.on_server(&welcome),
            vec![ClientMsg::StartChapter {
                master: rtt(),
                chapter: 1
            }]
        );
        assert!(!play.is_lost());
        assert!(play.restarted());
        assert_eq!(play.epoch(), 1);
        assert!(!play.slot_solved(&slot("c1-trap-1")));
        assert!(play.slot(&slot("c1-trap-1")).is_none());
        assert!(play.quiz.asked.is_none());
        // Slots wanted before `ChapterStarted` go out with it.
        assert_eq!(play.open_slot(&slot("c1-trap-1")), None);
        let out = play.on_server(&ServerMsg::ChapterStarted {
            master: rtt(),
            chapter: 1,
            slots: vec![slot("c1-trap-1")],
            questions: 2,
        });
        assert_eq!(
            out,
            vec![ClientMsg::OpenSlot {
                slot: slot("c1-trap-1")
            }]
        );
    }
}
