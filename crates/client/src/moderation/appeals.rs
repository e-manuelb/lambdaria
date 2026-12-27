//! The appeals that wait, for the owner: each is one sanction, which the owner
//! keeps or lifts.

use lambdaria_shared::moderation::{AppealEntry, AppealOutcome, REPORTS_PAGE, SanctionView};

use super::pages::{Page, Row};
use super::{AskReport, Desk, ModError, Origin, Step, kind_key, period_text};
use crate::chat_wait::LocalTime;
use crate::i18n::Lang;
use crate::i18n::panel::t;
use crate::ui::report::category_key;

/// The sanction of the last appeal of a page: the next page starts after it.
// Book ch. 20 (newtype pattern): as `HeldAfter`, so that no page of one list
// can be asked of another.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AppealsAfter(i64);

impl Row for AppealEntry {
    const PAGE: usize = REPORTS_PAGE;
    type Id = i64;
    type After = AppealsAfter;

    fn id(&self) -> i64 {
        self.id
    }

    fn after(&self) -> AppealsAfter {
        AppealsAfter(self.id)
    }
}

impl Page<AppealsAfter> {
    pub fn url(self, base: &str) -> String {
        match self.after {
            None => format!("{base}/mod/appeals"),
            Some(AppealsAfter(id)) => format!("{base}/mod/appeals?after={id}"),
        }
    }
}

/// An appeal with the decision that waits for "Confirm".
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Appealing {
    pub entry: AppealEntry,
    pub outcome: AppealOutcome,
    /// An earlier try got no clear answer: it may have been stored.
    unsure: bool,
}

/// The decision of an appeal, to send.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SendAppeal {
    pub n: u32,
    /// The sanction's id.
    pub id: i64,
    pub outcome: AppealOutcome,
}

/// Which sanction it is, in one line: "Ban · Harassment · Dec 22–Dec 29".
pub fn sanction_line(
    lang: Lang,
    sanction: &SanctionView,
    now: u64,
    clock: impl Fn(u64) -> LocalTime,
) -> String {
    let kind = t(lang, kind_key(sanction.kind));
    let rule = t(lang, category_key(sanction.rule));
    let period = period_text(lang, sanction.starts_at, sanction.ends_at, now, clock);
    format!("{kind} · {rule} · {period}")
}

/// The Fluent key of why a decision did not go through. The general texts
/// speak of a report.
fn error_key(error: ModError) -> &'static str {
    match error {
        ModError::NotFound => "mod-appeal-gone",
        ModError::OwnAccount => "mod-appeal-own",
        ModError::AlreadyDecided => "mod-appeal-already",
        ModError::NotActive => "mod-appeal-ended",
        error => error.change_key(),
    }
}

// Book ch. 7 (modules): a child module sees the private fields of its
// parent's types, so what the desk does with appeals can stay beside them.
impl Desk {
    /// The appeal being confirmed, or the last one: the focus finds its row.
    pub fn appealing(&self) -> Option<&Appealing> {
        self.appealing.as_ref()
    }

    /// "Refresh", or "Try again" where the appeals should be.
    pub fn refresh_appeals(&mut self) -> Option<Page<AppealsAfter>> {
        self.appeals.refresh()
    }

    pub fn more_appeals(&mut self) -> Option<Page<AppealsAfter>> {
        self.appeals.more()
    }

    /// The answer to a request for a page of the appeals.
    pub fn appeals_came(
        &mut self,
        n: u32,
        answer: Result<Vec<AppealEntry>, ModError>,
    ) -> Option<Page<AppealsAfter>> {
        self.list_came(|desk| &mut desk.appeals, n, answer)
    }

    /// "See the report" on the appeal of sanction `id`.
    pub fn open_appeal_report(&mut self, id: i64) -> Option<AskReport> {
        let mut rows = self.appeals.rows().iter();
        let report = rows.find(|row| row.id == id)?.report_id?;
        self.appealing = None;
        self.origin = Origin::Appeals;
        Some(self.ask_report(report))
    }

    /// "Keep" or "Lift sanction" on the appeal `id`: its confirmation. The
    /// sanction may have ended since the row was drawn, but only the server
    /// knows: this computer's clock may be wrong, so it decides nothing here.
    pub fn ask_appeal(&mut self, id: i64, outcome: AppealOutcome) {
        // The desk keeps a copy, so a refresh behind the confirmation does
        // not change what it is about.
        let mut rows = self.appeals.rows().iter();
        let Some(entry) = rows.find(|row| row.id == id).cloned() else {
            return;
        };
        self.at = None;
        self.appealing = Some(Appealing {
            entry,
            outcome,
            unsure: false,
        });
        self.show(Step::Appeal);
    }

    /// The yes of the confirmation: the decision to send, once.
    pub fn decide_appeal(&mut self) -> Option<SendAppeal> {
        if self.step != Step::Appeal || self.waiting {
            return None;
        }
        let appealing = self.appealing.as_ref()?;
        let (id, outcome) = (appealing.entry.id, appealing.outcome);
        self.problem = None;
        Some(SendAppeal {
            n: self.next(),
            id,
            outcome,
        })
    }

    /// The answer to it. The appeals are asked for again whatever it was:
    /// also a failure may have changed them.
    pub fn appeal_decided(
        &mut self,
        n: u32,
        answer: Result<(), ModError>,
    ) -> Option<Page<AppealsAfter>> {
        if !self.is_awaited(n) {
            return None;
        }
        let appealing = self.appealing.as_mut()?;
        let notice = match answer {
            Ok(()) => match appealing.outcome {
                AppealOutcome::Kept => "mod-appeal-kept-done",
                AppealOutcome::Lifted => "mod-appeal-lifted-done",
            },
            Err(why) if why.ends_it() => {
                self.end(why);
                return None;
            }
            // It may be this owner's own first try: the text blames nobody.
            Err(ModError::AlreadyDecided) if appealing.unsure => "mod-appeal-already-maybe-you",
            // There is nothing left to try here.
            Err(
                why @ (ModError::AlreadyDecided
                | ModError::NotActive
                | ModError::NotFound
                | ModError::OwnAccount),
            ) => error_key(why),
            // The confirmation stays, to try again.
            Err(why) => {
                appealing.unsure |= matches!(why, ModError::Offline | ModError::Broken);
                self.problem = Some(error_key(why));
                return Some(self.appeals.restart());
            }
        };
        let id = appealing.entry.id;
        self.appeals.remove(id);
        self.show(Step::Appeals);
        self.notice = Some(notice.into());
        Some(self.appeals.restart())
    }
}

#[cfg(test)]
pub mod tests {
    use lambdaria_shared::moderation::{ReportCategory, Role, SanctionKind};

    use super::super::tests::report;
    use super::super::{Ask, Opened, Tab, tabs};
    use super::*;
    use crate::chat_wait::tests::clock_from;

    const DAY: u64 = 24 * 60 * 60;
    const OWNER: Option<Role> = Some(Role::Owner);

    /// The appeal of sanction `id`: a week's ban of Ana, from report 37.
    pub fn appeal(id: i64) -> AppealEntry {
        AppealEntry {
            id,
            name: "Ana".to_string(),
            sent_at: DAY,
            text: "Foi uma piada.".to_string(),
            sanction: SanctionView {
                id,
                kind: SanctionKind::Ban,
                rule: ReportCategory::Harassment,
                starts_at: 0,
                ends_at: 7 * DAY,
                lifted_at: None,
            },
            message: "Leia as regras.".to_string(),
            report_id: Some(37),
        }
    }

    /// The panel of an owner, on the appeals of the sanctions 3 and 5.
    pub fn with_appeals() -> Desk {
        let mut desk = Desk::default();
        let page = desk.open();
        desk.page_came(page.n, Ok(Vec::new()));
        let Some(Ask::Appeals(page)) = desk.open_tab(Tab::Appeals, OWNER) else {
            panic!("the tab asks for its list");
        };
        desk.appeals_came(page.n, Ok(vec![appeal(3), appeal(5)]));
        desk
    }

    fn ids(desk: &Desk) -> Vec<i64> {
        desk.appeals.rows().iter().map(|row| row.id).collect()
    }

    /// The desk after the decision of appeal 3 got `answer`.
    fn answered(outcome: AppealOutcome, answer: Result<(), ModError>) -> Desk {
        let mut desk = with_appeals();
        desk.ask_appeal(3, outcome);
        let send = desk.decide_appeal().unwrap();
        assert_eq!((send.id, send.outcome), (3, outcome));
        desk.appeal_decided(send.n, answer);
        desk
    }

    #[test]
    fn only_an_owner_has_the_appeals() {
        assert!(tabs(OWNER).contains(&Tab::Appeals));
        for role in [Some(Role::Moderator), None] {
            assert!(!tabs(role).contains(&Tab::Appeals), "{role:?}");
            let mut desk = Desk::default();
            desk.open();
            assert!(desk.open_tab(Tab::Appeals, role).is_none());
            assert_eq!(desk.step(), Step::Queue);
        }
    }

    #[test]
    fn the_next_page_of_appeals_starts_after_the_last_one() {
        let page = |after: Option<AppealsAfter>| Page { n: 1, after };
        assert_eq!(page(None).url("http://h"), "http://h/mod/appeals");
        let after = Some(appeal(5).after());
        assert_eq!(page(after).url("http://h"), "http://h/mod/appeals?after=5");
    }

    #[test]
    fn a_decided_appeal_leaves_the_list() {
        for (outcome, key) in [
            (AppealOutcome::Kept, "mod-appeal-kept-done"),
            (AppealOutcome::Lifted, "mod-appeal-lifted-done"),
        ] {
            let mut desk = answered(outcome, Ok(()));
            assert_eq!(desk.step(), Step::Appeals);
            assert_eq!(ids(&desk), [5]);
            assert_eq!(desk.take_notice().unwrap().key, key);
        }
    }

    /// What nobody can decide any more goes back to the list, with why.
    #[test]
    fn each_end_of_an_appeal_has_its_text() {
        for (why, key) in [
            (ModError::AlreadyDecided, "mod-appeal-already"),
            (ModError::NotActive, "mod-appeal-ended"),
            (ModError::NotFound, "mod-appeal-gone"),
            (ModError::OwnAccount, "mod-appeal-own"),
        ] {
            let mut desk = answered(AppealOutcome::Lifted, Err(why));
            assert_eq!(desk.step(), Step::Appeals, "{why:?}");
            assert_eq!(desk.take_notice().unwrap().key, key);
            assert_eq!(ids(&desk), [5], "{why:?}");
        }
    }

    #[test]
    fn a_failed_decision_stays_to_try_again() {
        for (why, key) in [
            (ModError::Offline, "mod-unsure-offline"),
            (ModError::Broken, "mod-unsure-broken"),
            (ModError::Busy, "mod-error-busy"),
            (ModError::OwnerOnly, "mod-error-owner-only"),
        ] {
            let mut desk = answered(AppealOutcome::Kept, Err(why));
            assert_eq!(desk.step(), Step::Appeal, "{why:?}");
            assert_eq!(desk.problem(), Some(key));
            assert!(desk.take_notice().is_none());
            assert!(desk.decide_appeal().is_some(), "it can be sent again");
            assert_eq!(desk.problem(), None);
        }
    }

    /// The first try may have been stored: "already decided" is then maybe
    /// this owner's own doing.
    #[test]
    fn an_appeal_decided_by_a_lost_try_blames_nobody() {
        for (first, key) in [
            (ModError::Offline, "mod-appeal-already-maybe-you"),
            (ModError::Broken, "mod-appeal-already-maybe-you"),
            (ModError::Busy, "mod-appeal-already"),
        ] {
            let mut desk = answered(AppealOutcome::Kept, Err(first));
            let send = desk.decide_appeal().unwrap();
            desk.appeal_decided(send.n, Err(ModError::AlreadyDecided));
            assert_eq!(desk.take_notice().unwrap().key, key, "{first:?}");
        }
    }

    #[test]
    fn a_decision_on_an_appeal_goes_once() {
        let mut desk = with_appeals();
        desk.ask_appeal(3, AppealOutcome::Kept);
        let send = desk.decide_appeal().unwrap();
        assert!(desk.sending());
        assert!(desk.decide_appeal().is_none());
        // While it is on its way, nothing leaves the confirmation.
        assert!(desk.back().is_none());
        assert_eq!(desk.step(), Step::Appeal);
        // Closed by a lost place in the game, its answer comes to nothing.
        desk.close();
        assert!(desk.appeal_decided(send.n, Ok(())).is_none());
        assert!(desk.take_notice().is_none());
        assert_eq!(desk.step(), Step::Closed);
    }

    #[test]
    fn a_lost_role_ends_the_appeals() {
        for why in [
            ModError::SignedOut,
            ModError::NoRole,
            ModError::Banned,
            ModError::Terms,
        ] {
            let desk = answered(AppealOutcome::Kept, Err(why));
            assert_eq!(desk.step(), Step::Ended(why));
            assert!(desk.appeals.rows().is_empty(), "nothing stays to read");
            assert!(desk.appealing().is_none());
        }
        let mut desk = with_appeals();
        let page = desk.refresh_appeals().unwrap();
        desk.appeals_came(page.n, Err(ModError::NoRole));
        assert_eq!(desk.step(), Step::Ended(ModError::NoRole));
    }

    /// A sanction that is over by its date can still be asked about: the
    /// clock of the owner's computer may be ahead. The server knows better.
    #[test]
    fn only_the_server_says_that_a_sanction_ended() {
        let mut desk = Desk::default();
        desk.open();
        let Some(Ask::Appeals(page)) = desk.open_tab(Tab::Appeals, OWNER) else {
            panic!("the tab asks for its list");
        };
        // Over since 1970, whatever the clock says.
        let mut ended = appeal(3);
        ended.sanction.ends_at = 1;
        desk.appeals_came(page.n, Ok(vec![ended]));
        desk.ask_appeal(3, AppealOutcome::Lifted);
        assert_eq!(desk.step(), Step::Appeal);
        assert!(desk.take_notice().is_none());
        let send = desk.decide_appeal().expect("it is sent");
        let page = desk.appeal_decided(send.n, Err(ModError::NotActive));
        assert!(page.is_some(), "the list is asked for again");
        assert_eq!(desk.step(), Step::Appeals);
        assert_eq!(desk.take_notice().unwrap().key, "mod-appeal-ended");
    }

    #[test]
    fn cancel_and_escape_go_back_to_the_appeals() {
        for leave in [Desk::back, Desk::escape] {
            let mut desk = with_appeals();
            desk.ask_appeal(3, AppealOutcome::Kept);
            assert!(leave(&mut desk).is_none());
            assert_eq!(desk.step(), Step::Appeals);
            // The focus still finds the row.
            assert_eq!(desk.appealing().unwrap().entry.id, 3);
        }
        let mut desk = with_appeals();
        desk.ask_appeal(3, AppealOutcome::Kept);
        desk.dismiss();
        assert_eq!(desk.step(), Step::Appeals);
    }

    #[test]
    fn the_report_of_an_appeal_leads_back_to_it() {
        let mut desk = with_appeals();
        let ask = desk.open_appeal_report(3).unwrap();
        assert_eq!(ask.id, 37);
        desk.report_came(ask.n, Ok(report(37)));
        assert!(matches!(desk.report(), Some(Opened::Ready(_))));
        assert!(desk.poll(false).is_none(), "the queue is not behind it");
        desk.back();
        assert_eq!(desk.step(), Step::Appeals);
        assert_eq!(ids(&desk), [3, 5]);
    }

    /// The report is deleted before the appeal is decided.
    #[test]
    fn a_report_that_is_gone_leaves_the_appeal() {
        let mut desk = with_appeals();
        let ask = desk.open_appeal_report(3).unwrap();
        let next = desk.report_came(ask.n, Err(ModError::NotFound));
        assert!(matches!(next, Some(Ask::Appeals(_))));
        assert_eq!(desk.step(), Step::Appeals);
        assert_eq!(desk.take_notice().unwrap().key, "mod-appeal-report-gone");
        // An appeal without a report has nothing to open.
        let mut desk = with_appeals();
        desk.appeals.change(3, |row| row.report_id = None);
        assert!(desk.open_appeal_report(3).is_none());
        assert_eq!(desk.step(), Step::Appeals);
    }

    /// A held report opened from here, whose key the server does not have.
    #[test]
    fn a_report_that_does_not_open_says_why_over_the_appeals() {
        let mut desk = with_appeals();
        let ask = desk.open_appeal_report(3).unwrap();
        desk.report_came(ask.n, Err(ModError::NoHoldKey));
        assert_eq!(desk.step(), Step::Appeals);
        assert_eq!(desk.problem(), Some("mod-held-no-key"));
    }

    #[test]
    fn holding_the_report_of_an_appeal_comes_back_here() {
        let mut desk = with_appeals();
        let ask = desk.open_appeal_report(3).unwrap();
        desk.report_came(ask.n, Ok(report(37)));
        desk.ask_hold(OWNER);
        let send = desk.hold().unwrap();
        let next = desk.held_changed(send.n, Ok(()));
        assert!(matches!(next, Some(Ask::Appeals(_))));
        assert_eq!(desk.step(), Step::Appeals);
        assert_eq!(desk.take_notice().unwrap().key, "mod-held-done");
    }

    #[test]
    fn an_appeal_says_which_sanction_it_is() {
        let clock = clock_from((2026, 12, 20));
        let line = |lang| sanction_line(lang, &appeal(3).sanction, 0, &clock);
        for lang in [Lang::Pt, Lang::En] {
            let rule = t(lang, category_key(ReportCategory::Harassment));
            let start = format!("{} · {rule} · ", t(lang, "mod-action-ban"));
            assert!(line(lang).starts_with(&start), "{}", line(lang));
        }
    }
}
