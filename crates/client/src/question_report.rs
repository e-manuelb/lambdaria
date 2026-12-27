//! Telling the moderators that something is wrong with a question (M9 Task
//! 24, ADR 050): which question can be reported now, what the player filled
//! in, and what became of it.
//!
//! The server is the judge: it only takes a question this connection has
//! answered, and says so if it is another. Nothing here knows a right answer.
//!
//! Every report goes out with a ping behind it. The server answers in order,
//! so the `Pong` says that the report's answer is not coming any more (a
//! server too old to know the message stays silent). Plain Rust, tested on
//! the host; `ui/question.rs` draws it.

use std::collections::VecDeque;

use lambdaria_shared::moderation::{QuestionCategory, QuestionPlace};
use lambdaria_shared::protocol::{ClientMsg, QuestionId, QuestionReportRefusal};
use lambdaria_shared::report::{MAX_REPORT_DETAILS_CHARS, ReportDetails};
use lambdaria_shared::study::BossView;

use crate::i18n::{Lang, t, t_with};
use crate::safety::REPORT_TIMEOUT_MS;
use crate::study::battle::{BattlePlay, Screen};
use crate::study::chapter::ChapterPlay;

/// The first number of the pings behind these reports. The ones of
/// `safety.rs` start lower and never come near it.
const FIRST_QUESTION_PING: u32 = 3 << 30;

/// One question, as a report names it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Target {
    pub place: QuestionPlace,
    /// The master or the boss that asked it.
    pub source: String,
    pub question: QuestionId,
}

/// What asks the question on the screen.
#[derive(Clone, Copy)]
pub enum Seen<'a> {
    /// A chapter or a review.
    Lesson(&'a ChapterPlay),
    Fight(&'a BattlePlay),
}

/// The question that can be reported now: the one on the screen, once the
/// server judged its answer, right or wrong. `None` for a guest, whose
/// reports the server refuses, and when the screen shows no such question.
pub fn target(seen: Seen, guest: bool) -> Option<Target> {
    if guest {
        return None;
    }
    // Book ch. 6 (`Option` and `?`): each `?` ends here with `None` when
    // there is no question, or no result of it yet.
    match seen {
        Seen::Lesson(play) => {
            if play.is_lost() || play.unavailable() || play.is_done() || play.ending_asked() {
                return None;
            }
            play.quiz.verdict.as_ref()?;
            let asked = play.quiz.asked.as_ref()?;
            Some(Target {
                place: if play.is_review() {
                    QuestionPlace::Review
                } else {
                    QuestionPlace::Chapter
                },
                source: play.master().to_string(),
                question: asked.id.clone(),
            })
        }
        Seen::Fight(play) => {
            if *play.screen() != Screen::Turn {
                return None;
            }
            play.result()?;
            // An attack is no question.
            let Some(BossView::Question { id, .. }) = play.turn() else {
                return None;
            };
            Some(Target {
                place: QuestionPlace::Boss,
                source: play.boss().to_string(),
                question: id.clone(),
            })
        }
    }
}

/// What stands under the question's result.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Spot {
    #[default]
    Nothing,
    Button,
    /// This question was reported: the thanks, in the button's place.
    Sent,
}

/// The spot of the question `target`, when the ones in `sent` were reported.
pub fn spot(target: Option<&Target>, sent: &[Target]) -> Spot {
    match target {
        None => Spot::Nothing,
        Some(target) if sent.contains(target) => Spot::Sent,
        Some(_) => Spot::Button,
    }
}

/// The text of a category. The panel shows it too.
pub fn category_key(category: QuestionCategory) -> &'static str {
    // Book ch. 6 (match): with no `_` arm, a new category does not compile
    // until it has a text here.
    match category {
        QuestionCategory::WrongAnswer => "question-wrong-answer",
        QuestionCategory::Unclear => "question-unclear",
        QuestionCategory::Typo => "question-typo",
        QuestionCategory::Other => "question-other",
    }
}

/// Why the report on the screen did not go through.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Trouble {
    /// It never left: there is no connection.
    Offline,
    /// It left, and no answer came: nobody knows whether it was stored.
    NoAnswer,
    Refused(QuestionReportRefusal),
}

impl Trouble {
    fn key(self) -> &'static str {
        // As for the categories: a new refusal needs its own text.
        match self {
            Trouble::Offline => "question-offline",
            Trouble::NoAnswer => "question-no-answer",
            Trouble::Refused(reason) => match reason {
                QuestionReportRefusal::Guest => "question-guest",
                QuestionReportRefusal::TooLong => "question-too-long",
                QuestionReportRefusal::NotAnswered => "question-not-answered",
                QuestionReportRefusal::AlreadyOpen => "question-already-open",
                // Messages sent too fast: over at once, so no minute is named.
                // Book ch. 19 (patterns): `0..=5` matches a range of values.
                QuestionReportRefusal::SlowDown {
                    retry_after_secs: 0..=5,
                } => "study-slow-down",
                QuestionReportRefusal::SlowDown { .. } => "question-slow-down",
                QuestionReportRefusal::Failed => "question-failed",
            },
        }
    }

    pub fn text(self, lang: Lang) -> String {
        let count = match self {
            Trouble::Refused(QuestionReportRefusal::TooLong) => {
                i64::try_from(MAX_REPORT_DETAILS_CHARS).unwrap_or(i64::MAX)
            }
            Trouble::Refused(QuestionReportRefusal::SlowDown { retry_after_secs }) => {
                minutes(retry_after_secs)
            }
            _ => return t(lang, self.key()),
        };
        t_with(lang, self.key(), &[("count", count)])
    }

    /// Whether sending the same report again can end differently.
    fn can_pass(self) -> bool {
        !matches!(
            self,
            Trouble::Refused(
                QuestionReportRefusal::Guest
                    | QuestionReportRefusal::NotAnswered
                    | QuestionReportRefusal::AlreadyOpen
            )
        )
    }
}

/// A wait in whole minutes, never less than one nor than the wait.
fn minutes(secs: u32) -> i64 {
    i64::from(secs.div_ceil(60).max(1))
}

/// The dialog of one report.
#[derive(Debug, Clone, PartialEq)]
pub struct Form {
    /// The question the dialog was opened for. It stays the same whatever
    /// the screen behind shows meanwhile.
    target: Target,
    pub category: Option<QuestionCategory>,
    text: String,
    /// The ping behind the last try, whose answer this form waits for.
    ping: Option<u32>,
    /// Sending, until then (page time, ms) at most.
    until: Option<f64>,
    pub trouble: Option<Trouble>,
}

impl Form {
    fn new(target: Target) -> Form {
        Form {
            target,
            category: None,
            text: String::new(),
            ping: None,
            until: None,
            trouble: None,
        }
    }

    /// Keeps what was typed, up to the server's limit of characters.
    pub fn set_text(&mut self, raw: &str) {
        self.text = raw.chars().take(MAX_REPORT_DETAILS_CHARS).collect();
    }

    pub fn text(&self) -> &str {
        &self.text
    }

    /// How much of the text field is used: "22/300".
    pub fn counter(&self) -> String {
        format!("{}/{MAX_REPORT_DETAILS_CHARS}", self.text.chars().count())
    }

    pub fn sending(&self) -> bool {
        self.until.is_some()
    }

    /// Whether "Send note" is worth pressing: a category is picked, and the
    /// last try, if any, did not fail for good.
    pub fn can_send(&self) -> bool {
        self.category.is_some() && self.trouble.is_none_or(Trouble::can_pass)
    }

    fn message(&self) -> Option<ClientMsg> {
        Some(ClientMsg::ReportQuestion {
            place: self.target.place,
            source: self.target.source.clone(),
            question: self.target.question.clone(),
            category: self.category?,
            // Cleaned as the server cleans it; none when blank.
            text: ReportDetails::parse(&self.text)
                .ok()
                .flatten()
                .map(|text| text.as_str().to_string()),
        })
    }

    fn stop(&mut self, trouble: Trouble) {
        self.until = None;
        self.trouble = Some(trouble);
    }
}

/// The reports of questions of this visit.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct QuestionNotes {
    /// The open dialog.
    form: Option<Form>,
    /// The questions already reported.
    sent: Vec<Target>,
    /// The reports on their way, oldest first: the ping behind each one, and
    /// its question. The answers come in this order.
    waiting: VecDeque<(u32, Target)>,
    /// How many were sent, for the number of the next ping.
    pings: u32,
}

impl QuestionNotes {
    pub fn form(&self) -> Option<&Form> {
        self.form.as_ref()
    }

    pub fn is_open(&self) -> bool {
        self.form.is_some()
    }

    pub fn sent(&self) -> &[Target] {
        &self.sent
    }

    /// Opens an empty dialog about `target`, unless one is open.
    pub fn open(&mut self, target: Target) {
        self.form.get_or_insert_with(|| Form::new(target));
    }

    /// Changes the form, unless it is on its way.
    pub fn edit(&mut self, change: impl FnOnce(&mut Form)) {
        // Book ch. 13 (closures): `FnOnce`, as it is called once at most.
        if let Some(form) = self.form.as_mut().filter(|form| !form.sending()) {
            change(form);
        }
    }

    /// Closes the dialog. While the report is on its way it stays, for a few
    /// seconds at most, so the player reads how it ended.
    pub fn close(&mut self) {
        self.form.take_if(|form| !form.sending());
    }

    /// Another tab took over: the dialog goes, whatever its state.
    pub fn clear(&mut self) {
        self.form = None;
        self.waiting.clear();
    }

    /// Sends the form: its message and the ping behind it. `None` when it
    /// cannot go, or is on its way already (a second press).
    pub fn send(&mut self, now_ms: f64) -> Option<[ClientMsg; 2]> {
        let form = self.form.as_mut()?;
        if form.sending() || !form.can_send() {
            return None;
        }
        let message = form.message()?;
        let nonce = FIRST_QUESTION_PING + self.pings;
        self.pings += 1;
        form.ping = Some(nonce);
        form.until = Some(now_ms + REPORT_TIMEOUT_MS);
        form.trouble = None;
        self.waiting.push_back((nonce, form.target.clone()));
        Some([message, ClientMsg::Ping { nonce }])
    }

    /// The form, if the report behind which `ping` went is its last try.
    fn asking(&mut self, ping: u32) -> Option<&mut Form> {
        self.form.as_mut().filter(|form| form.ping == Some(ping))
    }

    /// The connection did not take what [`QuestionNotes::send`] gave.
    pub fn not_sent(&mut self) {
        if let Some((ping, _)) = self.waiting.pop_back()
            && let Some(form) = self.asking(ping)
        {
            form.stop(Trouble::Offline);
        }
    }

    /// `QuestionReported`: the question of the oldest report on its way, to
    /// thank for. Its dialog closes, also when it had given up waiting.
    pub fn on_reported(&mut self) -> Option<Target> {
        let (_, target) = self.waiting.pop_front()?;
        self.form.take_if(|form| form.target == target);
        if !self.sent.contains(&target) {
            self.sent.push(target.clone());
        }
        Some(target)
    }

    /// `QuestionReportRefused`, about the oldest report on its way. It only
    /// shows in the dialog that sent it.
    pub fn on_refused(&mut self, reason: QuestionReportRefusal) {
        if let Some((ping, _)) = self.waiting.pop_front()
            && let Some(form) = self.asking(ping)
        {
            form.stop(Trouble::Refused(reason));
        }
    }

    /// The `Pong` of ping `nonce`: the reports sent before it that have no
    /// answer yet will have none.
    pub fn on_pong(&mut self, nonce: u32) {
        while let Some(&(ping, _)) = self.waiting.front()
            && ping <= nonce
        {
            self.waiting.pop_front();
            if let Some(form) = self.asking(ping) {
                form.stop(Trouble::NoAnswer);
            }
        }
    }

    /// The connection dropped: no answer is coming. What was filled in stays
    /// for another try.
    pub fn on_connection_lost(&mut self) {
        self.waiting.clear();
        if let Some(form) = self.form.as_mut().filter(|form| form.sending()) {
            form.stop(Trouble::NoAnswer);
        }
    }

    /// At `now_ms`: a report without an answer for too long stops waiting.
    /// One that comes later still counts.
    pub fn on_time(&mut self, now_ms: f64) {
        if let Some(form) = &mut self.form
            && form.until.is_some_and(|until| now_ms >= until)
        {
            form.stop(Trouble::NoAnswer);
        }
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use lambdaria_shared::battle::BattleState;
    use lambdaria_shared::content::{BossId, MasterId, TechniqueId};
    use lambdaria_shared::protocol::ServerMsg;
    use lambdaria_shared::study::{AttackFormat, BossPick, Pick, QuestionView};

    use super::*;

    const START: f64 = 1_000.0;

    fn view() -> QuestionView {
        QuestionView::Choice {
            q: Some("q".to_string()),
            options: vec!["a".to_string(), "b".to_string()],
            snippet: None,
            lang: None,
        }
    }

    fn qid(id: &str) -> QuestionId {
        QuestionId::new(id).unwrap()
    }

    fn master() -> MasterId {
        MasterId::new("borrow-master").unwrap()
    }

    fn asked(id: &str, n: u8) -> ServerMsg {
        ServerMsg::QuestionAsked {
            id: qid(id),
            n,
            of: 2,
            view: view(),
        }
    }

    fn judged(id: &str, right: bool) -> ServerMsg {
        ServerMsg::QuestionResult {
            id: qid(id),
            right,
            why: "w".to_string(),
            filled: None,
            chapter: None,
        }
    }

    /// A lesson on its first question, not answered yet.
    fn lesson(review: bool) -> ChapterPlay {
        let (mut play, _) = if review {
            ChapterPlay::review(master())
        } else {
            ChapterPlay::start(master(), 1)
        };
        play.enter_quiz();
        play.on_server(&if review {
            ServerMsg::ReviewStarted {
                master: master(),
                questions: 2,
            }
        } else {
            ServerMsg::ChapterStarted {
                master: master(),
                chapter: 1,
                slots: Vec::new(),
                questions: 2,
            }
        });
        play.on_server(&asked("c1-q1", 1));
        play
    }

    /// The first question of a chapter, or of a review, already answered.
    pub(crate) fn answered(review: bool, right: bool) -> ChapterPlay {
        let mut play = lesson(review);
        play.answer(Pick::Option(0)).expect("an answer");
        play.on_server(&judged("c1-q1", right));
        play
    }

    fn state(phase: u8) -> BattleState {
        BattleState {
            hp: 75,
            coffees: 2,
            boss_life: 1,
            total: 2,
            phase,
        }
    }

    fn boss_question(id: &str) -> BossView {
        BossView::Question {
            id: qid(id),
            view: view(),
        }
    }

    fn boss_attack() -> BossView {
        BossView::Attack {
            id: "a1".to_string(),
            format: AttackFormat::Stack,
            name: "n".to_string(),
            title: "t".to_string(),
            text: "x".to_string(),
            options: vec![TechniqueId::new("a").unwrap()],
            ticket: None,
        }
    }

    fn turn(view: BossView, phase: u8) -> ServerMsg {
        ServerMsg::BossTurn {
            view,
            n: 1,
            of: 2,
            phase,
        }
    }

    /// A fight on its first turn, `view`, not answered yet.
    fn fight(view: BossView, phase: u8) -> BattlePlay {
        let boss = BossId::new("lag-wraith").unwrap();
        let (mut play, _) = BattlePlay::start(boss.clone());
        play.on_server(&ServerMsg::BossStarted {
            boss,
            state: state(phase),
            lines: None,
        });
        play.on_server(&turn(view, phase));
        play.begin();
        play
    }

    fn boss_judged(pick: BossPick, phase: u8) -> ServerMsg {
        ServerMsg::BossResult {
            right: false,
            reveal: pick,
            why: "w".to_string(),
            state: state(phase),
        }
    }

    fn about(place: QuestionPlace, source: &str, id: &str) -> Target {
        Target {
            place,
            source: source.to_string(),
            question: qid(id),
        }
    }

    pub(crate) fn a_target() -> Target {
        about(QuestionPlace::Chapter, "borrow-master", "c1-q1")
    }

    /// Notes with the dialog open and a category picked.
    pub(crate) fn ready() -> QuestionNotes {
        let mut notes = QuestionNotes::default();
        notes.open(a_target());
        notes.edit(|form| form.category = Some(QuestionCategory::Typo));
        notes
    }

    /// Notes whose report is on its way, and its ping.
    fn sent() -> (QuestionNotes, u32) {
        let mut notes = ready();
        let Some([_, ClientMsg::Ping { nonce }]) = notes.send(START) else {
            panic!("a report and its ping");
        };
        (notes, nonce)
    }

    fn trouble(notes: &QuestionNotes) -> Option<Trouble> {
        notes.form().and_then(|form| form.trouble)
    }

    const REFUSALS: [QuestionReportRefusal; 6] = [
        QuestionReportRefusal::Guest,
        QuestionReportRefusal::TooLong,
        QuestionReportRefusal::NotAnswered,
        QuestionReportRefusal::AlreadyOpen,
        QuestionReportRefusal::SlowDown {
            retry_after_secs: 61,
        },
        QuestionReportRefusal::Failed,
    ];

    #[test]
    fn button_only_after_the_answer() {
        for (review, place) in [
            (false, QuestionPlace::Chapter),
            (true, QuestionPlace::Review),
        ] {
            let mut play = lesson(review);
            assert_eq!(target(Seen::Lesson(&play), false), None, "not answered");
            play.answer(Pick::Option(0)).expect("an answer");
            assert_eq!(target(Seen::Lesson(&play), false), None, "on its way");
            // Right or wrong, the question can be reported.
            for right in [true, false] {
                let play = answered(review, right);
                assert_eq!(
                    target(Seen::Lesson(&play), false),
                    Some(about(place, "borrow-master", "c1-q1"))
                );
            }
        }
        // Asked again, it waits for the new answer.
        let mut play = answered(false, false);
        play.on_server(&asked("c1-q1", 1));
        assert!(target(Seen::Lesson(&play), false).is_some());
        assert!(play.answer_again());
        assert_eq!(target(Seen::Lesson(&play), false), None);
    }

    #[test]
    fn a_boss_question_can_be_reported_until_continue() {
        let mut play = fight(boss_question("p2-1"), 2);
        assert_eq!(target(Seen::Fight(&play), false), None, "not answered");
        play.answer(BossPick::Answer(Pick::Option(0)))
            .expect("an answer");
        play.on_server(&boss_judged(BossPick::Answer(Pick::Option(0)), 2));
        let here = Some(about(QuestionPlace::Boss, "lag-wraith", "p2-1"));
        assert_eq!(target(Seen::Fight(&play), false), here);
        // The next turn waits behind the result: the question is the same.
        let mut next = play.clone();
        next.on_server(&turn(boss_question("p2-2"), 2));
        assert_eq!(target(Seen::Fight(&next), false), here);
        next.go_on();
        assert_eq!(target(Seen::Fight(&next), false), None);
        // The last of the fight too, until the ending takes its place.
        play.on_server(&ServerMsg::BossOver {
            won: false,
            state: state(2),
            receipt: None,
            boss: None,
        });
        assert_eq!(target(Seen::Fight(&play), false), here);
        play.go_on();
        assert_eq!(target(Seen::Fight(&play), false), None, "the ending");
    }

    #[test]
    fn an_attack_is_no_question() {
        let mut play = fight(boss_attack(), 1);
        let pick = BossPick::Technique(TechniqueId::new("a").unwrap());
        play.answer(pick.clone()).expect("an answer");
        play.on_server(&boss_judged(pick, 1));
        assert!(play.result().is_some());
        assert_eq!(target(Seen::Fight(&play), false), None);
    }

    #[test]
    fn hidden_for_guests() {
        let play = answered(false, true);
        assert!(target(Seen::Lesson(&play), false).is_some());
        assert_eq!(target(Seen::Lesson(&play), true), None);
        let mut play = fight(boss_question("p2-1"), 2);
        play.answer(BossPick::Answer(Pick::Option(0)))
            .expect("an answer");
        play.on_server(&boss_judged(BossPick::Answer(Pick::Option(0)), 2));
        assert_eq!(target(Seen::Fight(&play), true), None);
        assert_eq!(spot(None, &[a_target()]), Spot::Nothing);
    }

    #[test]
    fn no_button_on_the_other_screens_of_a_lesson() {
        // The connection dropped: the lesson says so instead.
        let mut play = answered(false, true);
        play.on_disconnect();
        assert_eq!(target(Seen::Lesson(&play), false), None);
        // The review's ending, asked for after its last question.
        let mut play = answered(true, true);
        play.next_question();
        play.on_server(&asked("c1-q2", 2));
        play.answer(Pick::Option(0)).expect("an answer");
        play.on_server(&judged("c1-q2", true));
        assert!(target(Seen::Lesson(&play), false).is_some());
        play.next_question();
        assert!(play.ending_asked());
        assert_eq!(target(Seen::Lesson(&play), false), None);
    }

    #[test]
    fn the_thanks_stay_under_their_own_question() {
        let (mut notes, _) = sent();
        assert_eq!(notes.on_reported(), Some(a_target()));
        assert!(!notes.is_open());
        assert_eq!(spot(Some(&a_target()), notes.sent()), Spot::Sent);
        let next = about(QuestionPlace::Chapter, "borrow-master", "c1-q2");
        assert_eq!(spot(Some(&next), notes.sent()), Spot::Button);
        // The same id elsewhere is another question.
        let review = about(QuestionPlace::Review, "borrow-master", "c1-q1");
        assert_eq!(spot(Some(&review), notes.sent()), Spot::Button);
    }

    #[test]
    fn each_refusal_has_its_text() {
        let mut troubles = vec![Trouble::Offline, Trouble::NoAnswer];
        troubles.extend(REFUSALS.map(Trouble::Refused));
        for lang in [Lang::Pt, Lang::En] {
            let texts: Vec<String> = troubles.iter().map(|t| t.text(lang)).collect();
            for (n, text) in texts.iter().enumerate() {
                assert!(!text.starts_with("question-"), "{text} is only a key");
                assert!(!text.contains('$'), "{text}");
                assert!(!texts[..n].contains(text), "{text} is there twice");
            }
        }
        // The wait is never said shorter than it is.
        let slow = |retry_after_secs| {
            Trouble::Refused(QuestionReportRefusal::SlowDown { retry_after_secs }).text(Lang::En)
        };
        for secs in [0, 1, 5] {
            assert_eq!(slow(secs), t(Lang::En, "study-slow-down"));
        }
        assert!(slow(6).ends_with("in 1 minute."), "{}", slow(6));
        assert!(slow(60).ends_with("in 1 minute."));
        assert!(slow(61).ends_with("in 2 minutes."));
        let long = Trouble::Refused(QuestionReportRefusal::TooLong).text(Lang::Pt);
        assert!(long.contains("300"), "{long}");
    }

    #[test]
    fn a_refusal_says_whether_to_try_again() {
        for reason in REFUSALS {
            let (mut notes, _) = sent();
            notes.on_refused(reason);
            assert_eq!(trouble(&notes), Some(Trouble::Refused(reason)));
            assert!(notes.sent().is_empty(), "nothing to thank for");
            let again = matches!(
                reason,
                QuestionReportRefusal::TooLong
                    | QuestionReportRefusal::SlowDown { .. }
                    | QuestionReportRefusal::Failed
            );
            assert_eq!(notes.send(START).is_some(), again, "{reason:?}");
        }
    }

    #[test]
    fn a_report_needs_a_category() {
        let mut notes = QuestionNotes::default();
        assert_eq!(notes.send(START), None, "no dialog");
        notes.open(a_target());
        assert_eq!(notes.form().and_then(|f| f.category), None);
        assert_eq!(notes.send(START), None);
        for category in QuestionCategory::ALL {
            let mut notes = notes.clone();
            notes.edit(|form| {
                form.category = Some(category);
                form.set_text("  the second option is right too ");
            });
            let Some([msg, _]) = notes.send(START) else {
                panic!("a report");
            };
            assert_eq!(
                msg,
                ClientMsg::ReportQuestion {
                    place: QuestionPlace::Chapter,
                    source: "borrow-master".to_string(),
                    question: qid("c1-q1"),
                    category,
                    text: Some("the second option is right too".to_string()),
                }
            );
        }
    }

    #[test]
    fn the_text_keeps_to_the_limit() {
        let mut form = Form::new(a_target());
        assert_eq!(form.counter(), "0/300");
        form.set_text(&"é".repeat(MAX_REPORT_DETAILS_CHARS + 20));
        assert_eq!(form.counter(), "300/300");
        assert!(ReportDetails::parse(form.text()).is_ok(), "the server too");
        // Blank is no text.
        form.set_text(" \n ");
        form.category = Some(QuestionCategory::Other);
        assert!(matches!(
            form.message(),
            Some(ClientMsg::ReportQuestion { text: None, .. })
        ));
    }

    /// Whatever the screen behind does, the report is about the question the
    /// dialog was opened for.
    #[test]
    fn the_report_is_about_the_question_it_was_opened_for() {
        let mut notes = ready();
        notes.open(about(QuestionPlace::Boss, "lag-wraith", "p2-1"));
        let Some([ClientMsg::ReportQuestion { question, .. }, _]) = notes.send(START) else {
            panic!("a report");
        };
        assert_eq!(question, qid("c1-q1"));
    }

    #[test]
    fn a_second_press_sends_nothing() {
        let (mut notes, _) = sent();
        assert!(notes.form().is_some_and(Form::sending));
        assert_eq!(notes.send(START + 5.0), None);
        // Nor does what is on its way change, or its dialog close.
        notes.edit(|form| form.category = Some(QuestionCategory::Other));
        notes.close();
        let category = notes.form().and_then(|form| form.category);
        assert_eq!(category, Some(QuestionCategory::Typo));
    }

    #[test]
    fn offline_keeps_the_form_for_another_try() {
        let mut notes = ready();
        notes.edit(|form| form.set_text("typed"));
        assert!(notes.send(START).is_some());
        notes.not_sent();
        assert_eq!(trouble(&notes), Some(Trouble::Offline));
        assert_eq!(notes.form().map(Form::text), Some("typed"));
        assert!(notes.send(START).is_some(), "sent again");
        assert_eq!(trouble(&notes), None);
        // A try that never left waits for no answer.
        assert_eq!(notes.on_reported(), Some(a_target()));
        assert_eq!(notes.on_reported(), None);
    }

    #[test]
    fn no_answer_ends_the_wait() {
        // The pong of its ping came first: a server that does not know the
        // message.
        let (mut notes, nonce) = sent();
        notes.on_pong(3);
        assert_eq!(trouble(&notes), None, "another ping");
        notes.on_pong(nonce);
        assert_eq!(trouble(&notes), Some(Trouble::NoAnswer));
        // Nothing at all came.
        let (mut notes, _) = sent();
        notes.on_time(START + REPORT_TIMEOUT_MS - 1.0);
        assert_eq!(trouble(&notes), None);
        notes.on_time(START + REPORT_TIMEOUT_MS);
        assert_eq!(trouble(&notes), Some(Trouble::NoAnswer));
        assert!(notes.form().is_some_and(Form::can_send));
        // The connection dropped.
        let (mut notes, _) = sent();
        notes.on_connection_lost();
        assert_eq!(trouble(&notes), Some(Trouble::NoAnswer));
        // While nothing is on its way, a drop changes nothing.
        let mut notes = ready();
        let before = notes.clone();
        notes.on_connection_lost();
        assert_eq!(notes, before);
    }

    /// The first try is answered after the player gave up on it and sent
    /// another: a refusal of it is old news, and a success is not.
    #[test]
    fn a_late_answer_belongs_to_its_own_try() {
        let late = || {
            let (mut notes, _) = sent();
            notes.on_time(START + REPORT_TIMEOUT_MS);
            assert!(notes.send(START + REPORT_TIMEOUT_MS).is_some());
            notes
        };
        let mut notes = late();
        notes.on_refused(QuestionReportRefusal::Failed);
        assert_eq!(trouble(&notes), None, "the second try goes on");
        assert!(notes.form().is_some_and(Form::sending));
        let mut notes = late();
        assert_eq!(notes.on_reported(), Some(a_target()));
        assert!(!notes.is_open());
        // The second is then refused as already open, with no one to tell.
        notes.on_refused(QuestionReportRefusal::AlreadyOpen);
        assert!(!notes.is_open());
        assert_eq!(notes.sent(), &[a_target()]);
    }

    /// Closed after giving up, and open again about another question: the
    /// late answer does not touch that dialog.
    #[test]
    fn a_late_answer_leaves_another_dialog_alone() {
        let (mut notes, _) = sent();
        notes.on_time(START + REPORT_TIMEOUT_MS);
        notes.close();
        assert!(!notes.is_open());
        let next = about(QuestionPlace::Chapter, "borrow-master", "c1-q2");
        notes.open(next);
        assert_eq!(notes.on_reported(), Some(a_target()));
        assert!(notes.is_open());
    }

    #[test]
    fn another_tab_taking_over_closes_everything() {
        let (mut notes, _) = sent();
        notes.clear();
        assert!(!notes.is_open());
        assert_eq!(notes.on_reported(), None);
    }
}
