//! The player's own appeals (M9 Task 14), as plain Rust with no browser APIs,
//! so every rule is tested on the host. `ui/appeal.rs` draws them and sends.
//!
//! A sanction is appealed once, and the server is the judge of that: `/me`
//! says which ones were. What the player wrote lives only here, in the page's
//! memory, for the account and the sanction it was written for.

use std::collections::BTreeMap;

use lambdaria_shared::moderation::{
    AppealOutcome, AppealRequest, AppealText, AppealTextError, MAX_APPEAL_CHARS, OwnAppeal,
};
use lambdaria_shared::text::clean_line;

use crate::chat_wait::LocalTime;
use crate::i18n::{Lang, t, t_with};
use crate::moderation::ModError;
use crate::sanction::date_line;

/// Why a sanction takes no appeal any more: it ended, or it is not there.
const OVER_ENDED: &str = "appeal-error-ended";
const OVER_GONE: &str = "appeal-error-gone";

/// How the appeal of one sanction stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    /// Sent at this time (unix seconds), and not answered yet.
    Sent(u64),
    /// The server just took it. `/me` has not said when yet, and no date is
    /// made up for it.
    SentNow,
    /// The server says there is one already. The same: no date yet.
    Already,
    Kept,
    Lifted,
}

impl Status {
    fn of(appeal: &OwnAppeal) -> Status {
        match appeal.outcome {
            None => Status::Sent(appeal.sent_at),
            Some(AppealOutcome::Kept) => Status::Kept,
            Some(AppealOutcome::Lifted) => Status::Lifted,
        }
    }

    /// The status in words, by the player's clock.
    pub fn text(self, lang: Lang, now: u64, clock: impl Fn(u64) -> LocalTime) -> String {
        match self {
            // The minute it was sent in: `date_line` rounds an end up.
            Status::Sent(at) => date_line(lang, "appeal-sent", at / 60 * 60, now, clock),
            Status::SentNow => t(lang, "appeal-sent-now"),
            Status::Already => t(lang, "appeal-error-already"),
            Status::Kept => t(lang, "appeal-kept"),
            Status::Lifted => t(lang, "appeal-lifted"),
        }
    }
}

/// What the page does when a sanction ends while the player is there.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ended {
    /// The player's appeal ended it, and `/me` said so before: tell them.
    Lifted,
    /// Only `/me` knows why: ask it, and [`Appeals::take_lifted`] tells.
    Ask,
    /// It ended by itself, or by something else than the appeal.
    Plain,
}

/// The player's appeals, and the one being written.
// No `Debug`: it would print what the player wrote.
#[derive(Default)]
pub struct Appeals {
    login: Option<String>,
    /// What `/me` last said.
    told: Vec<OwnAppeal>,
    /// What the server answered here, by sanction, until `/me` tells it too.
    // Book ch. 8 (maps): the sanction's id is the key, so each sanction has
    // one status and one draft at most.
    answered: BTreeMap<i64, Status>,
    drafts: BTreeMap<i64, String>,
    /// The sanction whose form is open.
    open: Option<i64>,
    /// The number of the request on its way, and its sanction.
    sending: Option<(u32, i64)>,
    error: Option<&'static str>,
    /// A sanction that ended, until `/me` says whether the appeal ended it.
    why_ended: Option<i64>,
    /// The sanction that takes no appeal any more, although its form is
    /// there with what was written, and the text that says why.
    over: Option<(i64, &'static str)>,
    /// How many requests left.
    count: u32,
}

impl Appeals {
    /// `/me` answered for the account `login`. Another account starts with
    /// nothing: it never sees what the last one wrote.
    pub fn signed_in(&mut self, login: &str, told: Vec<OwnAppeal>) {
        if self.login.as_deref() != Some(login) {
            // Book ch. 5 (struct update): everything new but the count, so
            // an answer to the other account's request is known as old.
            *self = Appeals {
                login: Some(login.to_string()),
                count: self.count,
                ..Appeals::default()
            };
        }
        self.told = told;
        // Sent from another tab: the form has nothing left to do.
        if let Some(sanction) = self.open
            && self.status(sanction).is_some()
        {
            self.finish(sanction);
        }
    }

    /// How the appeal of `sanction` stands, or `None` when it can still be
    /// sent.
    pub fn status(&self, sanction: i64) -> Option<Status> {
        let told = self.told.iter().find(|a| a.sanction == sanction);
        told.map(Status::of)
            .or_else(|| self.answered.get(&sanction).copied())
    }

    /// Whether the appeal of `sanction` ended it.
    pub fn is_lifted(&self, sanction: i64) -> bool {
        self.status(sanction) == Some(Status::Lifted)
    }

    /// Whether the appeal of `sanction` waits for its decision.
    pub fn is_waiting(&self, sanction: i64) -> bool {
        matches!(
            self.status(sanction),
            Some(Status::Sent(_) | Status::SentNow | Status::Already)
        )
    }

    /// `sanction` is over. A form with a text in it, or with its request on
    /// the way, stays open: the text can be copied and the answer read. An
    /// empty one closes.
    pub fn ended(&mut self, sanction: i64) -> Ended {
        if self.is_open(sanction) {
            if self.is_sending() || !self.text().trim().is_empty() {
                self.over = Some((sanction, OVER_ENDED));
            } else {
                self.close();
            }
        }
        match self.status(sanction) {
            Some(Status::Lifted) => Ended::Lifted,
            Some(Status::Kept) => Ended::Plain,
            // Also without an appeal known here: another tab may have sent it.
            None | Some(Status::Sent(_) | Status::SentNow | Status::Already) => {
                self.why_ended = Some(sanction);
                Ended::Ask
            }
        }
    }

    /// After any [`Appeals::signed_in`]: whether to say now that a sanction
    /// was lifted. It does not matter which read of `/me` brought it, and it
    /// is said once.
    pub fn take_lifted(&mut self) -> bool {
        // Book ch. 6 (`Option`): `take` leaves `None` behind, so the next
        // read finds nothing to say.
        let Some(sanction) = self.why_ended.take() else {
            return false;
        };
        if self.is_waiting(sanction) {
            // Read before the decision: the answer is still to come.
            self.why_ended = Some(sanction);
        }
        self.is_lifted(sanction)
    }

    /// Whether the ban screen waits for its form: `/me` says that `now` is
    /// the ban in force, and the form of `shown` is still open.
    pub fn holds_ban(&self, shown: Option<i64>, now: Option<i64>) -> bool {
        // Book ch. 6 (`Option`): `None`, no ban at all, also differs from
        // the one shown.
        shown != now && shown.is_some_and(|ban| self.is_open(ban))
    }

    /// Whether the window of `sanction`, which is over, has nothing left to
    /// show: neither its form nor how its appeal went.
    pub fn is_done(&self, sanction: i64) -> bool {
        !self.is_open(sanction) && self.status(sanction).is_none()
    }

    /// Whether the form of `sanction` is on the screen.
    pub fn is_open(&self, sanction: i64) -> bool {
        self.open == Some(sanction) && self.status(sanction).is_none()
    }

    /// Opens the form, with what was written before.
    pub fn open(&mut self, sanction: i64) {
        if self.status(sanction).is_none() && self.sending.is_none() {
            self.open = Some(sanction);
            self.error = None;
        }
    }

    /// Closes the form and keeps the text. Not while it is being sent: the
    /// answer has to be read. Says whether no form is open now.
    pub fn close(&mut self) -> bool {
        if self.is_sending() {
            return false;
        }
        self.open = None;
        self.error = None;
        true
    }

    pub fn is_sending(&self) -> bool {
        self.sending.is_some()
    }

    /// What the form says is wrong. A sanction that is over comes before any
    /// other error: "try again" would be a lie.
    pub fn error(&self) -> Option<&'static str> {
        self.over_now().or(self.error)
    }

    /// Why the sanction of the open form takes no appeal any more. It waits
    /// for the answer to a request on its way, which is the true outcome.
    fn over_now(&self) -> Option<&'static str> {
        // Book ch. 13 (closures): `filter` keeps what is over only when its
        // form is the open one.
        self.over
            .filter(|(sanction, _)| self.open == Some(*sanction) && !self.is_sending())
            .map(|(_, why)| why)
    }

    /// Whether the form says that its sanction takes no appeal any more: the
    /// text stays, to be copied, and is not sent.
    pub fn is_over(&self) -> bool {
        self.over_now().is_some()
    }

    /// The text of the open form.
    pub fn text(&self) -> &str {
        self.open
            .and_then(|sanction| self.drafts.get(&sanction))
            .map_or("", String::as_str)
    }

    pub fn write(&mut self, text: String) {
        if self.is_sending() {
            return;
        }
        if let Some(sanction) = self.open {
            self.drafts.insert(sanction, text);
            self.error = None;
        }
    }

    /// How long the text is, as the server counts it.
    pub fn count(&self) -> usize {
        clean_line(self.text()).chars().count()
    }

    pub fn is_too_long(&self) -> bool {
        AppealText::parse(self.text()) == Err(AppealTextError::TooLong)
    }

    /// The request to send, once, with its number. A text the server would
    /// refuse does not leave: the form says what is wrong with it.
    pub fn send(&mut self) -> Option<(u32, AppealRequest)> {
        let sanction = self.open?;
        if self.is_sending() || self.is_over() || self.status(sanction).is_some() {
            return None;
        }
        match AppealText::parse(self.text()) {
            Ok(text) => {
                self.error = None;
                self.count += 1;
                self.sending = Some((self.count, sanction));
                Some((self.count, AppealRequest { sanction, text }))
            }
            Err(why) => {
                self.error = Some(match why {
                    AppealTextError::Empty => "appeal-error-empty",
                    AppealTextError::TooLong => "appeal-error-long",
                });
                None
            }
        }
    }

    /// The answer to request `n`. Says whether `/me` has something new to
    /// tell: when it was sent, or whether it was stored at all.
    pub fn came(&mut self, n: u32, answer: Result<(), ModError>) -> bool {
        // Book ch. 6 (`let ... else`): the answer to another account's
        // request ends here.
        let Some((_, sanction)) = self.sending.filter(|(sent, _)| *sent == n) else {
            return false;
        };
        self.sending = None;
        let status = match answer {
            Ok(()) => Status::SentNow,
            Err(ModError::AlreadyAppealed) => Status::Already,
            Err(why) => {
                // `/me` may have closed the form meanwhile: the appeal is
                // there, and this failure says nothing true about it.
                if self.is_open(sanction) {
                    match error_key(why) {
                        // Another try would get the same answer, so typing
                        // does not take this one away.
                        key @ (OVER_ENDED | OVER_GONE) => self.over = Some((sanction, key)),
                        key => self.error = Some(key),
                    }
                }
                return matches!(
                    why,
                    ModError::NotActive | ModError::NotFound | ModError::Offline | ModError::Broken
                );
            }
        };
        self.answered.insert(sanction, status);
        self.finish(sanction);
        true
    }

    /// The appeal of `sanction` is with the server: its form and its draft go.
    fn finish(&mut self, sanction: i64) {
        self.drafts.remove(&sanction);
        if self.open == Some(sanction) {
            self.open = None;
            self.error = None;
        }
    }
}

/// The Fluent key of why an appeal was not sent. The moderation's own texts
/// speak of reports.
fn error_key(why: ModError) -> &'static str {
    match why {
        ModError::NotActive => OVER_ENDED,
        ModError::NotFound => OVER_GONE,
        ModError::SignedOut => "appeal-error-signed-out",
        ModError::Busy => "appeal-error-busy",
        ModError::Offline => "appeal-error-offline",
        ModError::Broken => "appeal-error-broken",
        // The server knows more refusals, for moderators. None of them
        // answers an appeal, and all of them mean the same here.
        _ => "appeal-error-refused",
    }
}

/// The text of [`Appeals::error`].
pub fn error_text(lang: Lang, key: &'static str) -> String {
    t_with(lang, key, &[("max", MAX_APPEAL_CHARS as i64)])
}

/// "120/500", under the text.
pub fn counter(count: usize) -> String {
    format!("{count}/{MAX_APPEAL_CHARS}")
}

#[cfg(test)]
pub mod tests {
    use lambdaria_shared::moderation::SanctionKind;

    use super::*;
    use crate::chat_wait::tests::clock_from;

    const DAY: u64 = 24 * 60 * 60;

    /// The appeal of `sanction`, sent on the first day at 0:01.
    pub fn told(sanction: i64, outcome: Option<AppealOutcome>) -> OwnAppeal {
        OwnAppeal {
            sanction,
            kind: SanctionKind::Ban,
            sent_at: 90,
            outcome,
        }
    }

    /// The form of sanction 3, with a text in it.
    pub fn written() -> Appeals {
        let mut appeals = Appeals::default();
        appeals.signed_in("lia", Vec::new());
        appeals.open(3);
        appeals.write("Foi engano.".to_string());
        appeals
    }

    /// The form after its request got `answer`, and what `came` said.
    fn after(answer: Result<(), ModError>) -> (Appeals, bool) {
        let mut appeals = written();
        let (n, _) = appeals.send().expect("a good text leaves");
        let look = appeals.came(n, answer);
        (appeals, look)
    }

    #[test]
    fn appeal_form_hidden_after_sending() {
        let (mut appeals, look) = after(Ok(()));
        assert!(look, "/me knows when it was sent");
        assert!(!appeals.is_open(3));
        assert_eq!(appeals.status(3), Some(Status::SentNow));
        assert!(appeals.is_waiting(3));
        // It does not come back, by a press or by a `/me` that is older.
        appeals.open(3);
        assert!(!appeals.is_open(3) && appeals.send().is_none());
        appeals.signed_in("lia", Vec::new());
        assert_eq!(appeals.status(3), Some(Status::SentNow));
        // With the date, once it is known.
        appeals.signed_in("lia", vec![told(3, None)]);
        assert_eq!(appeals.status(3), Some(Status::Sent(90)));
        // Another sanction has its own appeal.
        appeals.open(4);
        assert!(appeals.is_open(4));
        assert_eq!(appeals.text(), "");
    }

    #[test]
    fn an_appeal_from_another_tab_closes_the_form() {
        let mut appeals = written();
        appeals.signed_in("lia", vec![told(3, None)]);
        assert!(!appeals.is_open(3));
        assert_eq!(appeals.status(3), Some(Status::Sent(90)));
        // Or the server says so before `/me` does: no date is made up.
        let (appeals, look) = after(Err(ModError::AlreadyAppealed));
        assert!(look && !appeals.is_open(3));
        assert_eq!(appeals.status(3), Some(Status::Already));
        assert_eq!(appeals.error(), None);
    }

    #[test]
    fn each_refused_appeal_has_its_text_and_keeps_the_draft() {
        for (why, key, look) in [
            (ModError::NotActive, "appeal-error-ended", true),
            (ModError::NotFound, "appeal-error-gone", true),
            (ModError::SignedOut, "appeal-error-signed-out", false),
            (ModError::Busy, "appeal-error-busy", false),
            (ModError::Refused, "appeal-error-refused", false),
            (ModError::Offline, "appeal-error-offline", true),
            (ModError::Broken, "appeal-error-broken", true),
        ] {
            let (mut appeals, looks) = after(Err(why));
            assert_eq!(appeals.error(), Some(key), "{why:?}");
            assert_eq!(looks, look, "{why:?}");
            assert!(appeals.is_open(3), "{why:?}");
            assert_eq!(appeals.text(), "Foi engano.", "{why:?}");
            assert_eq!(appeals.status(3), None, "{why:?}: no success is claimed");
            for lang in [Lang::Pt, Lang::En] {
                let text = error_text(lang, key);
                assert!(!text.contains(key), "{lang:?} {text}");
            }
            // It can be sent again, and the old error goes. Unless the
            // sanction takes no appeal any more: more typing changes nothing.
            let over = matches!(why, ModError::NotActive | ModError::NotFound);
            assert_eq!(appeals.is_over(), over, "{why:?}");
            if over {
                appeals.write("Foi engano meu.".to_string());
                assert_eq!(appeals.error(), Some(key), "{why:?}");
            }
            assert_eq!(appeals.send().is_none(), over, "{why:?}");
            assert_eq!(appeals.error().is_some(), over, "{why:?}");
        }
    }

    #[test]
    fn a_text_the_server_would_refuse_does_not_leave() {
        let mut appeals = written();
        for (text, key) in [
            (" \n ".to_string(), "appeal-error-empty"),
            ("a".repeat(MAX_APPEAL_CHARS + 1), "appeal-error-long"),
        ] {
            appeals.write(text.clone());
            assert_eq!(appeals.error(), None);
            assert!(appeals.send().is_none());
            assert_eq!(appeals.error(), Some(key));
            assert_eq!(appeals.text(), text, "nothing is cut");
        }
        assert!(appeals.is_too_long());
        assert!(error_text(Lang::En, "appeal-error-long").contains("500"));
        // Counted as the server counts: an emoji is one, and the spaces at
        // the ends are none.
        appeals.write(format!("  {}  ", "🦀".repeat(MAX_APPEAL_CHARS)));
        assert_eq!(counter(appeals.count()), "500/500");
        assert!(!appeals.is_too_long());
        let (_, request) = appeals.send().unwrap();
        assert_eq!(request.sanction, 3);
        assert_eq!(request.text.as_str().chars().count(), MAX_APPEAL_CHARS);
    }

    #[test]
    fn an_appeal_goes_once() {
        let mut appeals = written();
        let (n, _) = appeals.send().unwrap();
        assert!(appeals.send().is_none(), "a second press");
        // Nothing changes under the request.
        appeals.write("Outra coisa.".to_string());
        assert_eq!(appeals.text(), "Foi engano.");
        assert!(!appeals.close());
        assert!(appeals.is_open(3));
        assert!(appeals.came(n, Ok(())));
        assert!(!appeals.came(n, Err(ModError::Offline)), "answered already");
        assert_eq!(appeals.status(3), Some(Status::SentNow));
    }

    #[test]
    fn the_draft_waits_for_the_same_account_and_sanction() {
        let mut appeals = written();
        assert!(appeals.close());
        assert!(!appeals.is_open(3));
        // The connection came back, and `/me` was read again.
        appeals.signed_in("lia", Vec::new());
        appeals.open(4);
        assert_eq!(appeals.text(), "");
        appeals.open(3);
        assert_eq!(appeals.text(), "Foi engano.");
        // Another account, and then the first one again.
        appeals.signed_in("ana", Vec::new());
        assert!(!appeals.is_open(3));
        appeals.open(3);
        assert_eq!(appeals.text(), "");
        appeals.signed_in("lia", Vec::new());
        appeals.open(3);
        assert_eq!(appeals.text(), "");
    }

    #[test]
    fn a_late_answer_says_nothing_about_another_account() {
        let mut appeals = written();
        let (n, _) = appeals.send().unwrap();
        appeals.signed_in("ana", Vec::new());
        assert!(!appeals.is_sending());
        appeals.open(3);
        appeals.write("Oi.".to_string());
        let (second, _) = appeals.send().unwrap();
        assert_ne!(n, second);
        assert!(!appeals.came(n, Ok(())));
        assert_eq!(appeals.status(3), None);
        assert!(appeals.is_sending());
    }

    /// The first try was stored, and `/me` said so before the request gave up.
    #[test]
    fn a_failure_after_the_appeal_was_seen_says_nothing() {
        let mut appeals = written();
        let (n, _) = appeals.send().unwrap();
        appeals.signed_in("lia", vec![told(3, None)]);
        appeals.came(n, Err(ModError::Offline));
        assert_eq!(appeals.error(), None);
        assert_eq!(appeals.status(3), Some(Status::Sent(90)));
    }

    #[test]
    fn a_lifted_sanction_is_told_once_by_whichever_read_brings_it() {
        let lifted = || vec![told(3, Some(AppealOutcome::Lifted))];
        let mut appeals = Appeals::default();
        appeals.signed_in("lia", vec![told(3, None)]);
        assert!(!appeals.take_lifted(), "nothing ended yet");
        assert_eq!(appeals.ended(3), Ended::Ask);
        // A read from before the decision does not use the question up.
        appeals.signed_in("lia", vec![told(3, None)]);
        assert!(!appeals.take_lifted());
        // The read asked for the end may have been cancelled: any other does.
        appeals.signed_in("lia", lifted());
        assert!(appeals.take_lifted());
        appeals.signed_in("lia", lifted());
        assert!(!appeals.take_lifted(), "said already");
    }

    #[test]
    fn a_lift_known_before_the_end_is_told_at_the_end() {
        let mut appeals = Appeals::default();
        appeals.signed_in("lia", vec![told(3, Some(AppealOutcome::Lifted))]);
        assert!(
            !appeals.take_lifted(),
            "the sanction is still in force here"
        );
        assert_eq!(appeals.ended(3), Ended::Lifted);
        appeals.signed_in("lia", vec![told(3, Some(AppealOutcome::Lifted))]);
        assert!(!appeals.take_lifted(), "said already");
    }

    #[test]
    fn a_sanction_that_ended_by_itself_is_not_called_lifted() {
        // Without an appeal, and with one that was refused before or after.
        let mut appeals = Appeals::default();
        appeals.signed_in("lia", Vec::new());
        assert_eq!(appeals.ended(3), Ended::Ask);
        appeals.signed_in("lia", Vec::new());
        assert!(!appeals.take_lifted());
        let kept = || vec![told(4, Some(AppealOutcome::Kept))];
        assert_eq!(appeals.ended(4), Ended::Ask);
        appeals.signed_in("lia", kept());
        assert!(!appeals.take_lifted());
        assert_eq!(appeals.ended(4), Ended::Plain);
        // The question is used up: a later lift is about something else.
        appeals.signed_in("lia", vec![told(4, Some(AppealOutcome::Lifted))]);
        assert!(!appeals.take_lifted());
    }

    #[test]
    fn another_account_does_not_hear_of_the_lift() {
        let mut appeals = Appeals::default();
        appeals.signed_in("lia", vec![told(3, None)]);
        assert_eq!(appeals.ended(3), Ended::Ask);
        appeals.signed_in("ana", vec![told(3, Some(AppealOutcome::Lifted))]);
        assert!(!appeals.take_lifted());
    }

    #[test]
    fn a_sanction_that_ends_leaves_the_written_text_on_the_screen() {
        let mut appeals = written();
        appeals.ended(3);
        assert!(appeals.is_open(3) && !appeals.is_done(3));
        assert_eq!(appeals.text(), "Foi engano.");
        assert_eq!(appeals.error(), Some("appeal-error-ended"));
        // Another letter does not hide it, and neither does a read of `/me`.
        appeals.write("Foi engano meu.".to_string());
        appeals.signed_in("lia", Vec::new());
        assert_eq!(appeals.error(), Some("appeal-error-ended"));
        assert_eq!(appeals.text(), "Foi engano meu.");
        assert!(appeals.is_over() && appeals.send().is_none());
        // Closed by the player: nothing is left of it.
        assert!(appeals.close());
        assert!(appeals.is_done(3));
        assert_eq!(appeals.error(), None);
        // The form of another sanction says nothing of this one.
        appeals.open(4);
        assert_eq!(appeals.error(), None);
        // With nothing written there is nothing to keep.
        appeals.ended(4);
        assert!(!appeals.is_open(4) && appeals.is_done(4));
    }

    #[test]
    fn a_ban_that_ends_waits_for_the_written_text() {
        // Seen by the server first, or by `/me`.
        for refused in [false, true] {
            let mut appeals = written();
            assert!(!appeals.holds_ban(Some(3), Some(3)), "still banned");
            if refused {
                let (n, _) = appeals.send().unwrap();
                appeals.came(n, Err(ModError::NotActive));
            }
            appeals.signed_in("lia", Vec::new());
            appeals.ended(3);
            assert!(appeals.holds_ban(Some(3), None), "no ban any more");
            assert!(appeals.holds_ban(Some(3), Some(4)), "another ban");
            assert_eq!(appeals.error(), Some("appeal-error-ended"));
            assert_eq!(appeals.text(), "Foi engano.");
            // Closed by the player: the game may start.
            appeals.close();
            assert!(!appeals.holds_ban(Some(3), None));
        }
        // Nothing written, or no ban on the screen: nothing to wait for.
        let mut appeals = written();
        appeals.write("  ".to_string());
        appeals.ended(3);
        assert!(!appeals.holds_ban(Some(3), None));
        assert!(!written().holds_ban(None, None));
    }

    #[test]
    fn a_sanction_that_ends_while_its_appeal_is_sent_shows_the_true_outcome() {
        for (answer, error, status) in [
            (Ok(()), None, Some(Status::SentNow)),
            (Err(ModError::NotActive), Some("appeal-error-ended"), None),
            // Whether it arrived is not known, but `/me` will tell. Sending it
            // again is of no use.
            (Err(ModError::Offline), Some("appeal-error-ended"), None),
        ] {
            let mut appeals = written();
            let (n, _) = appeals.send().unwrap();
            appeals.ended(3);
            assert!(appeals.is_open(3) && appeals.is_sending());
            assert_eq!(appeals.error(), None, "the answer is not known yet");
            appeals.came(n, answer);
            assert_eq!(appeals.error(), error);
            assert_eq!(appeals.status(3), status);
            assert_eq!(appeals.is_open(3), status.is_none());
            assert_eq!(appeals.is_over(), error.is_some());
            assert!(appeals.send().is_none(), "nothing leaves again");
            assert!(!appeals.is_done(3), "the window has something to show");
        }
    }

    #[test]
    fn a_sanction_that_ends_takes_the_place_of_an_earlier_error() {
        let offline = || after(Err(ModError::Offline)).0;
        let too_long = || {
            let mut appeals = written();
            appeals.write("a".repeat(MAX_APPEAL_CHARS + 1));
            assert!(appeals.send().is_none());
            appeals
        };
        for mut appeals in [offline(), too_long()] {
            assert!(appeals.error().is_some() && !appeals.is_over());
            appeals.ended(3);
            assert_eq!(appeals.error(), Some("appeal-error-ended"));
            assert!(appeals.is_over() && appeals.send().is_none());
        }
    }

    #[test]
    fn each_status_of_an_appeal_has_its_text() {
        let text = |lang, status: Status| status.text(lang, DAY, clock_from((2026, 12, 20)));
        let kept = Status::of(&told(3, Some(AppealOutcome::Kept)));
        let lifted = Status::of(&told(3, Some(AppealOutcome::Lifted)));
        for (status, pt, en) in [
            (
                Status::of(&told(3, None)),
                "Recurso enviado em 20/12. Aguarde a resposta.",
                "Appeal sent on Dec\u{a0}20. Wait for the answer.",
            ),
            (
                Status::SentNow,
                "Recurso enviado. Aguarde a resposta.",
                "Appeal sent. Wait for the answer.",
            ),
            (
                Status::Already,
                "Você já recorreu desta decisão.",
                "You already appealed this decision.",
            ),
            (
                kept,
                "Recurso analisado: a decisão foi mantida.",
                "Appeal reviewed: the decision stands.",
            ),
            (
                lifted,
                "Recurso analisado: a punição foi retirada.",
                "Appeal reviewed: the sanction was lifted.",
            ),
        ] {
            assert_eq!(text(Lang::Pt, status), pt);
            assert_eq!(text(Lang::En, status), en);
        }
        // An answered appeal waits for nothing.
        let mut appeals = Appeals::default();
        for (outcome, waits) in [
            (None, true),
            (Some(AppealOutcome::Kept), false),
            (Some(AppealOutcome::Lifted), false),
        ] {
            appeals.signed_in("lia", vec![told(3, outcome)]);
            assert_eq!(appeals.is_waiting(3), waits, "{outcome:?}");
        }
    }
}
