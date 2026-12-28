//! The client's study state, driven only by server frames (ADR 030 and
//! 031): the progress the server last sent, and the chapter it last said
//! was done. The catalog and the master dialogue draw from it; nothing here
//! decides a lock or a result (the server is the judge).
//!
//! The chapter going on in the IDE, judged by the server, is in
//! [`chapter`] (M3 Task 17); the boss fight in [`battle`] (M3 Task 19); the
//! groups of an arena in [`group`] (M8 Task 8).
//!
//! Plain Rust, tested on the host.

pub mod battle;
pub mod chapter;
pub mod group;

use lambdaria_shared::content::{BossId, MasterId, TechniqueId};
use lambdaria_shared::progress::{ChapterProgress, Progress, ProgressView};
use lambdaria_shared::protocol::ServerMsg;

/// A chapter the server recorded as done (`ServerMsg::ChapterDone`), kept
/// until the master's dialogue shows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finished {
    pub master: MasterId,
    pub chapter: u8,
    /// Every required chapter of the master is now done.
    pub master_done: bool,
    /// What this chapter put in the backpack.
    pub techniques: Vec<TechniqueId>,
}

/// What the server has said about the player's lessons.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Study {
    /// The last `Progress` frame; empty until one arrives (a guest without
    /// receipts never gets one: nothing is done yet).
    view: ProgressView,
    /// The last chapter done, not shown yet.
    finished: Option<Finished>,
}

impl Study {
    /// Takes in one server frame. Returns whether anything changed, so the
    /// view is told only then.
    pub fn apply(&mut self, msg: &ServerMsg) -> bool {
        // Book ch. 6 (match): only two frames matter here; every other one
        // leaves the state as it is.
        match msg {
            ServerMsg::Progress { progress } => {
                self.view = progress.clone();
                true
            }
            ServerMsg::ChapterDone {
                master,
                chapter,
                master_done,
                techniques,
                ..
            } => {
                self.finished = Some(Finished {
                    master: master.clone(),
                    chapter: *chapter,
                    master_done: *master_done,
                    techniques: techniques.clone(),
                });
                true
            }
            _ => false,
        }
    }

    /// Shows chapter `chapter` of `master` as done (`extra` for the extra
    /// chapter) after the server's `ChapterDone`. A guest gets no
    /// `Progress` frame (M3 Task 11), so without this the master's list
    /// would still show that chapter as the current one. Progress only
    /// grows, as on the server; an account's next `Progress` replaces it.
    pub fn show_done(&mut self, master: &MasterId, chapter: u8, extra: bool) {
        let row = self
            .view
            .progress
            .chapters
            .entry(master.clone())
            .or_default();
        if extra {
            row.extra_done = true;
        } else {
            row.required_done = row.required_done.max(chapter);
        }
    }

    /// Shows `boss` as beaten after the server's `BossOver` with a guest's
    /// receipt. A guest gets no `Progress` frame (M3 Task 11), so without
    /// this the catalog would still show the next island closed; an
    /// account's next `Progress` replaces it.
    pub fn show_boss_beaten(&mut self, boss: &BossId) {
        self.view.progress.bosses.insert(boss.clone());
    }

    /// The progress as the server last sent it.
    pub fn progress(&self) -> &Progress {
        &self.view.progress
    }

    /// The masters whose spaced review is due (always empty for a guest).
    pub fn reviews_due(&self) -> &[MasterId] {
        &self.view.reviews_due
    }

    /// How many days late `master`'s due review is (0: due today), or
    /// `None` when the server did not say (an older server).
    pub fn days_late(&self, master: &MasterId) -> Option<u16> {
        self.view.reviews_late.get(master).copied()
    }

    /// `master`'s chapters done, if any.
    pub fn chapters_of(&self, master: &MasterId) -> Option<ChapterProgress> {
        self.view.progress.chapters.get(master).copied()
    }

    /// The chapter `master` finished last, taken out so it is shown once.
    pub fn take_finished(&mut self, master: &MasterId) -> Option<Finished> {
        // Book ch. 6 (`Option::take_if`): moves the value out only when the
        // closure says so, leaving `None` behind.
        self.finished.take_if(|done| &done.master == master)
    }
}

#[cfg(test)]
mod tests {
    use lambdaria_shared::progress::ChapterProgress;

    use super::*;

    fn m(id: &str) -> MasterId {
        MasterId::new(id).unwrap()
    }

    #[test]
    fn progress_and_chapter_done_come_from_the_server() {
        let mut study = Study::default();
        assert!(study.chapters_of(&m("rtt")).is_none());

        let mut view = ProgressView::default();
        view.progress.chapters.insert(
            m("rtt"),
            ChapterProgress {
                required_done: 2,
                extra_done: false,
            },
        );
        view.reviews_due.push(m("dns"));
        assert!(study.apply(&ServerMsg::Progress { progress: view }));
        assert_eq!(
            study.chapters_of(&m("rtt")).map(|c| c.required_done),
            Some(2)
        );
        assert_eq!(study.reviews_due(), [m("dns")]);

        let done = ServerMsg::ChapterDone {
            master: m("rtt"),
            chapter: 3,
            master_done: true,
            techniques: Vec::new(),
            receipt: None,
        };
        assert!(study.apply(&done));
        // Only the dialogue of that master takes it, once.
        assert!(study.take_finished(&m("dns")).is_none());
        assert_eq!(study.take_finished(&m("rtt")).map(|f| f.chapter), Some(3));
        assert!(study.take_finished(&m("rtt")).is_none());

        assert!(!study.apply(&ServerMsg::Reported));
    }

    #[test]
    fn a_guests_boss_victory_shows_in_the_progress() {
        let mut study = Study::default();
        let boss = BossId::new("harbor-timeout").unwrap();
        study.show_boss_beaten(&boss);
        study.show_boss_beaten(&boss);
        assert_eq!(study.progress().bosses.len(), 1);
        assert!(study.progress().bosses.contains(&boss));
    }

    #[test]
    fn chapter_done_shows_in_the_list_and_only_grows() {
        let mut study = Study::default();
        study.show_done(&m("rtt"), 1, false);
        assert_eq!(
            study.chapters_of(&m("rtt")).map(|c| c.required_done),
            Some(1)
        );
        // Taking chapter 1 again after 2 does not go back.
        study.show_done(&m("rtt"), 2, false);
        study.show_done(&m("rtt"), 1, false);
        study.show_done(&m("rtt"), 4, true);
        assert_eq!(
            study.chapters_of(&m("rtt")),
            Some(ChapterProgress {
                required_done: 2,
                extra_done: true
            })
        );
    }
}
