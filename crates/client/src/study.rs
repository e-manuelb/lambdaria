//! The client's study state, driven only by server frames (ADR 030 and
//! 031): the progress the server last sent, and the chapter it last said
//! was done. The catalog and the master dialogue draw from it; nothing here
//! decides a lock or a result (the server is the judge).
//!
//! Plain Rust, tested on the host.

use lambdaria_shared::content::{MasterId, TechniqueId};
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

    /// The progress as the server last sent it.
    pub fn progress(&self) -> &Progress {
        &self.view.progress
    }

    /// The masters whose spaced review is due (always empty for a guest).
    pub fn reviews_due(&self) -> &[MasterId] {
        &self.view.reviews_due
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
}
