//! The open reports about questions of the lessons (M9 Task 24), for every
//! moderator: grouped by question, with a button that closes a whole group.
//!
//! The server sends neither the text of a question nor an answer, and never
//! who reported it. The panel names a question by its ids, which is how the
//! lesson files find it.

use lambdaria_shared::moderation::{
    QuestionGroup, QuestionPlace, QuestionReportView, QuestionReports,
};

use super::pages::{Page, Pages, Row};
use super::{Desk, ModError, Step};
use crate::i18n::Lang;
use crate::i18n::panel::t;
use crate::question_report::category_key;

/// There is no second page: the server sends the oldest reports, and says
/// whether there are more. Closing some brings the next ones.
// Book ch. 20 (newtype pattern): a type of its own and not `()`, which is the
// team's, so the page of one list is never asked of the other.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct QuestionsAfter;

impl Row for QuestionGroup {
    const PAGE: usize = usize::MAX;
    /// See [`group_id`].
    type Id = i64;
    type After = QuestionsAfter;

    fn id(&self) -> i64 {
        group_id(self)
    }

    fn after(&self) -> QuestionsAfter {
        QuestionsAfter
    }
}

impl Page<QuestionsAfter> {
    pub fn url(self, base: &str) -> String {
        format!("{base}/mod/questions")
    }
}

/// What tells a group apart, and what closes it: its oldest report, which
/// stays the first while the group is open. The server never sends a group
/// without reports.
pub fn group_id(group: &QuestionGroup) -> i64 {
    group.reports.first().map_or(0, |report| report.id)
}

/// The "Questions" tab.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Questions {
    pub list: Pages<QuestionGroup>,
    /// The server has more open reports than it sent.
    more: bool,
    /// The group whose "Close" was pressed last.
    closing: Option<i64>,
}

impl Questions {
    /// Whether the server has more open reports than the ones shown.
    pub fn more(&self) -> bool {
        self.more
    }

    /// Everything goes, but the number of the last request for the list.
    pub(super) fn clear(&mut self) {
        self.list.clear();
        self.more = false;
        self.closing = None;
    }
}

/// How the "Close" button of one group stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Closing {
    Ready,
    /// This group is on its way.
    Busy,
    /// Another one is: one at a time.
    Wait,
    /// The last try did not work, and why, as a Fluent key.
    Failed(&'static str),
}

/// A group to close, by the id of one of its reports.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SendClose {
    pub n: u32,
    pub id: i64,
}

/// Which question a group is about: "ownership · c1-q3 · variant java · PT".
pub fn question_line(lang: Lang, group: &QuestionGroup) -> String {
    let mut parts = vec![group.source.clone(), group.question.clone()];
    if let Some(track) = &group.variant {
        parts.push(format!("{} {track}", t(lang, "mod-questions-variant")));
    }
    let shown_in = match group.lang {
        Lang::Pt => "chat-lang-pt",
        Lang::En => "chat-lang-en",
    };
    parts.push(t(lang, shown_in));
    parts.join(" · ")
}

/// What one report says: "Typo in the text: it says 'teh'", or only the
/// category when the player wrote nothing.
pub fn report_line(lang: Lang, report: &QuestionReportView) -> String {
    let category = t(lang, category_key(report.category));
    match &report.text {
        Some(text) => format!("{category}: {text}"),
        None => category,
    }
}

/// The Fluent key of where the question was asked.
pub fn place_key(place: QuestionPlace) -> &'static str {
    // Book ch. 6 (match): with no `_` arm, a new place needs its text here.
    match place {
        QuestionPlace::Chapter => "mod-questions-chapter",
        QuestionPlace::Review => "mod-questions-review",
        QuestionPlace::Boss => "mod-questions-boss",
    }
}

/// How many reports of `group` the server counted but did not send. "Close"
/// closes those too, so the panel says that they are there.
pub fn unseen(group: &QuestionGroup) -> i64 {
    // Book ch. 3 (integer overflow): `saturating_sub` stops at zero, where a
    // plain `-` below it would panic.
    let sent = group.reports.len() as i64;
    i64::from(group.open).saturating_sub(sent).max(0)
}

/// The Fluent key of why a group was not closed. The general texts speak of
/// a report of a player.
fn error_key(error: ModError) -> &'static str {
    match error {
        ModError::NotFound => "mod-questions-gone",
        error => error.change_key(),
    }
}

impl Desk {
    /// "Refresh", or "Try again" where the groups should be.
    pub fn refresh_questions(&mut self) -> Option<Page<QuestionsAfter>> {
        self.questions.list.refresh()
    }

    /// The answer to a request for the groups.
    pub fn questions_came(
        &mut self,
        n: u32,
        answer: Result<QuestionReports, ModError>,
    ) -> Option<Page<QuestionsAfter>> {
        if let Ok(page) = &answer
            && self.questions.list.is_waiting_for(n)
        {
            self.questions.more = page.more;
        }
        let groups = answer.map(|page| page.groups);
        self.list_came(|desk| &mut desk.questions.list, n, groups)
    }

    /// How the button of group `id` stands.
    pub fn closing(&self, id: i64) -> Closing {
        let this = self.questions.closing == Some(id);
        match (self.step == Step::Questions && self.waiting, self.problem) {
            (true, _) if this => Closing::Busy,
            (true, _) => Closing::Wait,
            (false, Some(why)) if this => Closing::Failed(why),
            (false, _) => Closing::Ready,
        }
    }

    /// "Close" on group `id`: what to send, once. There is no confirmation:
    /// nothing happens to a player, and a question that is still wrong is
    /// reported again.
    pub fn close_question(&mut self, id: i64) -> Option<SendClose> {
        let mut rows = self.questions.list.rows().iter();
        let there = rows.any(|group| group_id(group) == id);
        if self.step != Step::Questions || self.waiting || !there {
            return None;
        }
        self.problem = None;
        self.questions.closing = Some(id);
        Some(SendClose { n: self.next(), id })
    }

    /// The answer to it. The groups are asked for again whatever it was: also
    /// a failure may have closed one.
    pub fn question_closed(
        &mut self,
        n: u32,
        answer: Result<(), ModError>,
    ) -> Option<Page<QuestionsAfter>> {
        if !self.is_awaited(n) {
            return None;
        }
        let id = self.questions.closing?;
        let notice = match answer {
            Ok(()) => "mod-questions-closed",
            Err(why) if why.ends_it() => {
                self.end(why);
                return None;
            }
            // There is nothing left to close. The texts blame nobody: it may
            // be this moderator's own first try, whose answer was lost.
            Err(why @ (ModError::AlreadyClosed | ModError::NotFound)) => error_key(why),
            // The group stays, with why on it, to try again.
            Err(why) => {
                self.problem = Some(error_key(why));
                return Some(self.questions.list.restart());
            }
        };
        self.questions.closing = None;
        self.questions.list.remove(id);
        self.notice = Some(notice.into());
        Some(self.questions.list.restart())
    }
}

#[cfg(test)]
pub mod tests {
    use lambdaria_shared::moderation::{QuestionCategory, Role};

    use super::super::{Ask, Shown, Tab, tabs};
    use super::*;

    const ROLES: [Role; 2] = [Role::Owner, Role::Moderator];

    /// One report, with what the player wrote.
    pub fn note(id: i64) -> QuestionReportView {
        QuestionReportView {
            id,
            place: QuestionPlace::Chapter,
            category: QuestionCategory::WrongAnswer,
            reported_at: 0,
            text: Some("Option B compiles too.".to_string()),
            same_version: true,
        }
    }

    /// A group of the reports `ids`.
    pub fn group(ids: &[i64]) -> QuestionGroup {
        QuestionGroup {
            source: "ownership".to_string(),
            question: "c1-q3".to_string(),
            variant: Some("java".to_string()),
            lang: Lang::Pt,
            open: ids.len() as u32,
            reports: ids.iter().map(|&id| note(id)).collect(),
        }
    }

    /// The panel of `role` on the reports 3 and 4 of one question and 5 of
    /// another.
    fn with_questions(role: Role) -> Desk {
        let mut desk = Desk::default();
        desk.open();
        let Some(Ask::Questions(page)) = desk.open_tab(Tab::Questions, Some(role)) else {
            panic!("the tab asks for its list");
        };
        desk.questions_came(page.n, Ok(two_groups(false)));
        desk
    }

    fn two_groups(more: bool) -> QuestionReports {
        QuestionReports {
            groups: vec![group(&[3, 4]), group(&[5])],
            more,
        }
    }

    fn ids(desk: &Desk) -> Vec<i64> {
        desk.questions.list.rows().iter().map(group_id).collect()
    }

    /// The desk after closing group 3 got `answer`.
    fn answered(answer: Result<(), ModError>) -> Desk {
        let mut desk = with_questions(Role::Moderator);
        let send = desk.close_question(3).unwrap();
        assert_eq!(send.id, 3);
        desk.question_closed(send.n, answer);
        desk
    }

    #[test]
    fn every_moderator_has_the_questions_as_the_last_tab() {
        for role in ROLES {
            assert_eq!(tabs(Some(role)).last(), Some(&Tab::Questions));
            let mut desk = with_questions(role);
            assert_eq!(desk.step(), Step::Questions);
            assert_eq!(ids(&desk), [3, 5]);
            // Escape leaves the panel, as on every other list.
            desk.back();
            assert_eq!(desk.step(), Step::Closed);
            assert!(ids(&desk).is_empty(), "nothing stays to read");
        }
    }

    #[test]
    fn the_questions_come_all_at_once() {
        let page = Page {
            n: 1,
            after: Some(QuestionsAfter),
        };
        assert_eq!(page.url("http://h"), "http://h/mod/questions");
        let desk = with_questions(Role::Owner);
        assert!(!desk.questions.list.has_more());
    }

    #[test]
    fn the_questions_tell_loading_empty_and_failed_apart() {
        let mut desk = Desk::default();
        desk.open();
        let Some(Ask::Questions(page)) = desk.open_tab(Tab::Questions, Some(Role::Owner)) else {
            panic!("the tab asks for its list");
        };
        assert_eq!(desk.questions.list.shown(), Shown::Loading);
        desk.questions_came(page.n, Err(ModError::Offline));
        assert_eq!(desk.questions.list.shown(), Shown::Failed);
        let page = desk.refresh_questions().unwrap();
        let none = QuestionReports {
            groups: Vec::new(),
            more: false,
        };
        desk.questions_came(page.n, Ok(none));
        assert_eq!(desk.questions.list.shown(), Shown::Empty);
    }

    #[test]
    fn more_follows_the_answer_that_counts() {
        let mut desk = with_questions(Role::Owner);
        assert!(!desk.questions.more());
        let page = desk.refresh_questions().unwrap();
        desk.questions_came(page.n.wrapping_sub(1), Ok(two_groups(true)));
        assert!(!desk.questions.more(), "an older answer changes nothing");
        desk.questions_came(page.n, Ok(two_groups(true)));
        assert!(desk.questions.more());
    }

    #[test]
    fn a_closed_group_leaves_the_list() {
        for (answer, key) in [
            (Ok(()), "mod-questions-closed"),
            (Err(ModError::AlreadyClosed), "mod-questions-already"),
            (Err(ModError::NotFound), "mod-questions-gone"),
        ] {
            let mut desk = answered(answer);
            assert_eq!(desk.step(), Step::Questions);
            assert_eq!(ids(&desk), [5], "{key}");
            assert_eq!(desk.take_notice().unwrap().key, key);
            assert_eq!(desk.closing(5), Closing::Ready);
        }
    }

    #[test]
    fn a_failed_close_stays_to_try_again() {
        for (why, key) in [
            (ModError::Offline, "mod-unsure-offline"),
            (ModError::Broken, "mod-unsure-broken"),
            (ModError::Busy, "mod-error-busy"),
            (ModError::Refused, "mod-error-refused"),
        ] {
            let mut desk = answered(Err(why));
            assert_eq!(ids(&desk), [3, 5], "{why:?}");
            assert_eq!(desk.closing(3), Closing::Failed(key));
            assert_eq!(desk.closing(5), Closing::Ready, "only its own group");
            assert!(desk.take_notice().is_none());
            assert!(desk.close_question(3).is_some(), "it can be sent again");
            assert_eq!(desk.closing(3), Closing::Busy);
        }
    }

    #[test]
    fn a_group_closes_once_and_one_at_a_time() {
        let mut desk = with_questions(Role::Owner);
        assert!(desk.close_question(4).is_none(), "4 is no group");
        let send = desk.close_question(3).unwrap();
        assert_eq!(desk.closing(3), Closing::Busy);
        assert_eq!(desk.closing(5), Closing::Wait);
        assert!(desk.close_question(3).is_none());
        assert!(desk.close_question(5).is_none());
        assert!(desk.question_closed(send.n, Ok(())).is_some());
        assert!(desk.question_closed(send.n, Ok(())).is_none(), "once");
        assert!(desk.close_question(5).is_some());
    }

    /// Another tab was opened meanwhile. The server closes the group anyway,
    /// and the list is asked for again on the way back.
    #[test]
    fn a_tab_left_behind_waits_for_nothing() {
        let mut desk = with_questions(Role::Moderator);
        let role = Some(Role::Moderator);
        let send = desk.close_question(3).unwrap();
        desk.open_tab(Tab::History, role);
        assert!(desk.question_closed(send.n, Ok(())).is_none());
        assert!(desk.take_notice().is_none());
        assert!(matches!(
            desk.open_tab(Tab::Questions, role),
            Some(Ask::Questions(_))
        ));
        assert_eq!(desk.closing(3), Closing::Ready);
    }

    #[test]
    fn a_lost_role_ends_the_questions() {
        for why in [ModError::SignedOut, ModError::NoRole, ModError::Banned] {
            let desk = answered(Err(why));
            assert_eq!(desk.step(), Step::Ended(why));
            assert!(ids(&desk).is_empty(), "nothing stays to read");
        }
        let mut desk = with_questions(Role::Owner);
        let page = desk.refresh_questions().unwrap();
        desk.questions_came(page.n, Err(ModError::SignedOut));
        assert_eq!(desk.step(), Step::Ended(ModError::SignedOut));
    }

    #[test]
    fn a_group_says_which_question_it_is() {
        let line = |lang, group| question_line(lang, &group);
        let with_variant = "ownership · c1-q3 · variant java · PT";
        assert_eq!(line(Lang::En, group(&[3])), with_variant);
        let original = QuestionGroup {
            variant: None,
            lang: Lang::En,
            ..group(&[3])
        };
        assert_eq!(line(Lang::Pt, original), "ownership · c1-q3 · EN");
    }

    #[test]
    fn a_report_without_a_text_is_its_category() {
        let written = report_line(Lang::En, &note(3));
        assert!(written.ends_with(": Option B compiles too."), "{written}");
        let bare = QuestionReportView {
            text: None,
            ..note(3)
        };
        let category = t(Lang::En, category_key(bare.category));
        assert_eq!(report_line(Lang::En, &bare), category);
    }

    #[test]
    fn the_reports_that_did_not_come_are_counted() {
        assert_eq!(unseen(&group(&[3, 4])), 0);
        let cut = QuestionGroup {
            open: 9,
            ..group(&[3, 4])
        };
        assert_eq!(unseen(&cut), 7);
    }
}
