//! "My reports" (M9 Task 14): the reports the player made and what came of
//! them, as plain Rust with no browser APIs, so every rule is tested on the
//! host. `ui/profile/reports.rs` draws them and asks the server.
//!
//! The account button carries a mark while there are answers not read yet.
//! The server keeps which ones were read, and is told only of the answers
//! this page really showed.

use lambdaria_shared::moderation::{MAX_OWN_REPORTS, OwnReport, ReportOutcome};

use crate::mod_common::ModError;

/// What the list shows.
#[derive(Clone, PartialEq, Eq, Default)]
pub enum Rows {
    #[default]
    Loading,
    Loaded(Vec<OwnReport>),
    Failed(ModError),
}

/// The list and the mark, for one account.
// No `Debug`: it would print what the player wrote.
#[derive(Default)]
pub struct MyReports {
    login: Option<String>,
    /// How many answers the player has not read, as `/me` said.
    news: u32,
    /// Goes up when answers are read: a `/me` asked for before that still
    /// counts them.
    read: u32,
    open: bool,
    rows: Rows,
    /// How many times the list was asked for.
    asked: u32,
}

impl MyReports {
    /// `/me` is about to be asked: what to give back with its answer.
    pub fn ask_news(&self) -> u32 {
        self.read
    }

    /// `/me`, asked for at `read`, has `news` for the account `login`.
    pub fn news_came(&mut self, login: &str, read: u32, news: u32) {
        if self.login.as_deref() != Some(login) {
            // Another account: nothing of the last one stays, and the
            // answers still on their way to it are known as old.
            *self = MyReports {
                login: Some(login.to_string()),
                news,
                read: self.read + 1,
                asked: self.asked + 1,
                ..MyReports::default()
            };
        } else if read == self.read {
            self.news = news;
        }
    }

    pub fn news(&self) -> u32 {
        self.news
    }

    pub fn is_open(&self) -> bool {
        self.open
    }

    pub fn rows(&self) -> &Rows {
        &self.rows
    }

    /// Opens the list, or asks for it again after it failed. The number goes
    /// back with the answer.
    pub fn open(&mut self) -> u32 {
        self.open = true;
        self.rows = Rows::Loading;
        self.asked += 1;
        self.asked
    }

    pub fn close(&mut self) {
        self.open = false;
    }

    /// The list came. Gives the reports whose answer the player now sees, to
    /// be marked as read. An answer nobody saw stays news: the list was
    /// closed, or did not load.
    pub fn came(&mut self, n: u32, answer: Result<Vec<OwnReport>, ModError>) -> Option<Vec<i64>> {
        if n != self.asked || !self.open {
            return None;
        }
        self.rows = match answer {
            Ok(rows) => Rows::Loaded(rows),
            Err(why) => Rows::Failed(why),
        };
        let Rows::Loaded(rows) = &self.rows else {
            return None;
        };
        // Book ch. 13 (iterators): only what has an answer, and no more than
        // the server takes at once.
        let ids: Vec<i64> = rows
            .iter()
            .filter(|row| row.outcome != ReportOutcome::Open)
            .map(|row| row.id)
            .take(MAX_OWN_REPORTS)
            .collect();
        (!ids.is_empty()).then_some(ids)
    }

    /// The server answered the "read" of the list `n`. Says whether to look
    /// at `/me` again, for the answers that came meanwhile. When it failed
    /// the mark stays, and the next opening tries again.
    pub fn seen(&mut self, n: u32, done: bool) -> bool {
        // An older list is another account's, or was opened again since: that
        // one tells for itself.
        if !done || n != self.asked {
            return false;
        }
        self.read_now();
        true
    }

    /// The answers were read, here or, for the page, in the profile's program:
    /// the mark goes, and a `/me` asked for before no longer counts.
    pub fn read_now(&mut self) {
        self.news = 0;
        self.read += 1;
    }
}

#[cfg(test)]
pub mod tests {
    use lambdaria_shared::moderation::ReportPlace;

    use super::*;

    pub fn report(id: i64, outcome: ReportOutcome) -> OwnReport {
        OwnReport {
            id,
            category: None,
            reported_at: 90,
            place: ReportPlace::Other,
            details: Some("Ele insiste.".to_string()),
            outcome,
            new: outcome != ReportOutcome::Open,
        }
    }

    /// The account of Lia, with two answers not read.
    fn with_news() -> MyReports {
        let mut mine = MyReports::default();
        let read = mine.ask_news();
        mine.news_came("lia", read, 2);
        assert_eq!(mine.news(), 2);
        mine
    }

    fn list() -> Vec<OwnReport> {
        vec![
            report(9, ReportOutcome::Open),
            report(8, ReportOutcome::Acted),
            report(7, ReportOutcome::NotActed),
        ]
    }

    #[test]
    fn news_mark_clears_when_opened() {
        let mut mine = with_news();
        let n = mine.open();
        assert_eq!(mine.news(), 2, "nothing was read yet");
        // Only the answers on the screen are read, not the open report.
        assert_eq!(mine.came(n, Ok(list())), Some(vec![8, 7]));
        assert!(mine.rows() == &Rows::Loaded(list()));
        assert_eq!(mine.news(), 2, "the server does not know yet");
        assert!(mine.seen(n, true), "and /me is read again");
        assert_eq!(mine.news(), 0);
        // The rows keep their "new" while the player reads them.
        assert!(mine.rows() == &Rows::Loaded(list()));
        // The next opening shows what the server says by then.
        mine.close();
        mine.open();
        assert!(mine.rows() == &Rows::Loading);
    }

    #[test]
    fn an_answer_that_comes_later_is_news() {
        let mut mine = with_news();
        let before = mine.ask_news();
        let n = mine.open();
        mine.came(n, Ok(list()));
        mine.seen(n, true);
        // A `/me` from before the reading still counts what was read.
        mine.news_came("lia", before, 2);
        assert_eq!(mine.news(), 0);
        // Report 9 was answered after the list came.
        let read = mine.ask_news();
        mine.news_came("lia", read, 1);
        assert_eq!(mine.news(), 1);
    }

    /// The page only has the mark: the profile's program read the answers.
    #[test]
    fn what_was_read_in_the_profile_is_no_news_here() {
        let mut mine = with_news();
        let before = mine.ask_news();
        mine.read_now();
        assert_eq!(mine.news(), 0);
        mine.news_came("lia", before, 2);
        assert_eq!(mine.news(), 0);
        let read = mine.ask_news();
        mine.news_came("lia", read, 1);
        assert_eq!(mine.news(), 1);
    }

    #[test]
    fn a_reading_the_server_did_not_store_keeps_the_mark() {
        let mut mine = with_news();
        let n = mine.open();
        mine.came(n, Ok(list()));
        assert!(!mine.seen(n, false));
        assert_eq!(mine.news(), 2);
        // The next opening tells it again.
        mine.close();
        let n = mine.open();
        assert_eq!(mine.came(n, Ok(list())), Some(vec![8, 7]));
    }

    #[test]
    fn what_nobody_saw_is_not_read() {
        // Closed before the list came.
        let mut mine = with_news();
        let n = mine.open();
        mine.close();
        assert_eq!(mine.came(n, Ok(list())), None);
        // Closed and opened again: only the last list counts.
        let n = mine.open();
        assert_eq!(mine.came(n - 1, Ok(list())), None);
        assert!(mine.rows() == &Rows::Loading);
        // It failed, or nothing has an answer.
        assert_eq!(mine.came(n, Err(ModError::Offline)), None);
        assert!(mine.rows() == &Rows::Failed(ModError::Offline));
        let n = mine.open();
        assert!(mine.rows() == &Rows::Loading, "tried again");
        let open = vec![report(9, ReportOutcome::Open)];
        assert_eq!(mine.came(n, Ok(open)), None);
        assert_eq!(mine.news(), 2);
    }

    #[test]
    fn no_more_than_the_limit_is_told_at_once() {
        let mut mine = with_news();
        let n = mine.open();
        let many = (0..150).map(|id| report(id, ReportOutcome::Acted));
        let ids = mine.came(n, Ok(many.collect())).unwrap();
        assert_eq!(ids.len(), MAX_OWN_REPORTS);
    }

    #[test]
    fn another_account_starts_with_nothing() {
        let mut mine = with_news();
        let n = mine.open();
        let read = mine.ask_news();
        mine.news_came("ana", read, 1);
        assert_eq!(mine.news(), 1);
        assert!(!mine.is_open());
        // Lia's answers find nobody.
        assert_eq!(mine.came(n, Ok(list())), None);
        assert!(!mine.seen(n, true));
        assert_eq!(mine.news(), 1);
        // Neither does an older `/me` of Ana's own session count twice.
        mine.news_came("ana", read, 5);
        assert_eq!(mine.news(), 1);
    }
}
