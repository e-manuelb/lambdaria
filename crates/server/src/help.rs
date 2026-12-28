//! The line a request for help puts in the room (M7 Task 8, ADR 064).
//!
//! The room only passes the request on. Each connection decides whether its
//! player reads it, and whoever showed the line is told when the request
//! ends, in whatever room either of them is by then. That is why the end
//! does not go through a room: a [`Call`] keeps its own list of readers.

use std::collections::{HashMap, HashSet, VecDeque};
use std::sync::{Arc, Mutex, MutexGuard, Weak};
use std::time::{Duration, Instant};

use lambdaria_shared::protocol::{MasterId, PlayerId, ServerMsg};
use tokio::sync::mpsc;

use crate::safety::Who;

/// One request for help, shared by the circle's member who asked (who ends
/// it) and the connections that showed its line.
#[derive(Debug)]
pub(crate) struct Call {
    asker: PlayerId,
    who: Who,
    master: MasterId,
    chapter: u8,
    /// Who to tell at the end; `None` once it is over.
    readers: Mutex<Option<Vec<mpsc::UnboundedSender<PlayerId>>>>,
}

impl Call {
    pub(crate) fn master(&self) -> &MasterId {
        &self.master
    }

    fn readers(&self) -> MutexGuard<'_, Option<Vec<mpsc::UnboundedSender<PlayerId>>>> {
        // Book ch. 9 (errors): a poisoned lock still holds a usable list.
        self.readers.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn is_over(&self) -> bool {
        self.readers().is_none()
    }

    /// Ends the request and tells every reader; a second time does nothing.
    fn end(&self) {
        for reader in self.readers().take().into_iter().flatten() {
            // `Err`: that reader disconnected.
            let _ = reader.send(self.asker);
        }
    }

    /// Adds a reader, unless the request is over or `admit` says no.
    // Book ch. 13 (closures): `admit` runs only if there is still a line to
    // show, and under the lock, so the request cannot end in between.
    fn listen(
        &self,
        reader: &mpsc::UnboundedSender<PlayerId>,
        admit: impl FnOnce() -> bool,
    ) -> bool {
        let mut readers = self.readers();
        let Some(readers) = readers.as_mut() else {
            return false;
        };
        let admitted = admit();
        if admitted {
            readers.push(reader.clone());
        }
        admitted
    }
}

/// The asker's hold on a request: dropping it ends the request.
// Book ch. 15 (Drop): the circle keeps this on the member who asked, so every
// way the request can end (the next step, "Got it", leaving, a closed
// socket, a duel) drops it, and none can forget to tell the readers.
#[derive(Debug)]
pub(crate) struct OpenCall(Arc<Call>);

impl Drop for OpenCall {
    fn drop(&mut self) {
        self.0.end();
    }
}

/// The requests open now, and when each person was last shown a line.
#[derive(Debug, Default)]
pub(crate) struct HelpBoard {
    // Book ch. 15 (`Weak`): the board only finds a call, it does not keep
    // it alive.
    calls: Mutex<HashMap<PlayerId, Weak<Call>>>,
    /// Kept here, not in the connection, so that connecting again does not
    /// reset an account's wait.
    lined: Mutex<HashMap<Who, Instant>>,
}

impl HelpBoard {
    /// Opens the request of `asker`, ending the one they had.
    pub(crate) fn raise(
        &self,
        asker: PlayerId,
        who: Who,
        master: MasterId,
        chapter: u8,
    ) -> OpenCall {
        let call = Arc::new(Call {
            asker,
            who,
            master,
            chapter,
            readers: Mutex::new(Some(Vec::new())),
        });
        let mut calls = self.calls.lock().unwrap_or_else(|e| e.into_inner());
        // Calls nobody holds any more are forgotten, so the map stays small.
        calls.retain(|_, call| call.strong_count() > 0);
        if let Some(old) = calls.insert(asker, Arc::downgrade(&call)) {
            // Over before anyone can find the new one, so a reader hears the
            // end of the old line first.
            if let Some(old) = old.upgrade() {
                old.end();
            }
        }
        OpenCall(call)
    }

    /// The last request of `asker`, if anyone still holds it.
    pub(crate) fn find(&self, asker: PlayerId) -> Option<Arc<Call>> {
        let calls = self.calls.lock().unwrap_or_else(|e| e.into_inner());
        calls.get(&asker)?.upgrade()
    }

    /// Counts a line shown to `who` at `now`, unless the last one was less
    /// than `every` ago.
    pub(crate) fn may_line(&self, who: Who, every: Duration, now: Instant) -> bool {
        let mut lined = self.lined.lock().unwrap_or_else(|e| e.into_inner());
        lined.retain(|_, at| now.saturating_duration_since(*at) < every);
        if lined.contains_key(&who) {
            return false;
        }
        lined.insert(who, now);
        true
    }
}

/// One connection's side: the lines it shows, and the news of their ends.
#[derive(Debug)]
pub(crate) struct HelpLines {
    // The connection keeps a sender of its own, so `ends` never closes.
    reader: mpsc::UnboundedSender<PlayerId>,
    ends: mpsc::UnboundedReceiver<PlayerId>,
    shown: Vec<Arc<Call>>,
    /// Lines taken down here while their request goes on.
    withdrawn: VecDeque<ServerMsg>,
}

impl Default for HelpLines {
    fn default() -> HelpLines {
        let (reader, ends) = mpsc::unbounded_channel();
        HelpLines {
            reader,
            ends,
            shown: Vec::new(),
            withdrawn: VecDeque::new(),
        }
    }
}

/// What tells the client that the line of `call` is gone.
fn gone(call: &Call) -> ServerMsg {
    ServerMsg::HelpWanted {
        id: call.asker,
        master: call.master.clone(),
        chapter: None,
    }
}

impl HelpLines {
    /// The line of `call`, to send to the client, if the asker is not in
    /// `hidden`, the request is still open and `admit` agrees.
    pub(crate) fn show(
        &mut self,
        call: Arc<Call>,
        hidden: &HashSet<Who>,
        admit: impl FnOnce() -> bool,
    ) -> Option<ServerMsg> {
        if hidden.contains(&call.who) || !call.listen(&self.reader, admit) {
            return None;
        }
        let line = ServerMsg::HelpWanted {
            id: call.asker,
            master: call.master.clone(),
            chapter: Some(call.chapter),
        };
        self.shown.push(call);
        Some(line)
    }

    /// Takes down the lines of those this player no longer hears.
    pub(crate) fn hide(&mut self, hidden: &HashSet<Who>) {
        // Book ch. 13 (closures): `retain` keeps what the closure says yes
        // to, and the closure may use `withdrawn` while `shown` is changed.
        let withdrawn = &mut self.withdrawn;
        self.shown.retain(|call| {
            let keep = !hidden.contains(&call.who);
            if !keep {
                withdrawn.push_back(gone(call));
            }
            keep
        });
    }

    /// Takes down the line of `asker` whose request is over.
    fn take_down(&mut self, asker: PlayerId) -> Option<ServerMsg> {
        let at = self
            .shown
            .iter()
            .position(|call| call.asker == asker && call.is_over())?;
        Some(gone(&self.shown.remove(at)))
    }

    /// The ends that already arrived.
    pub(crate) fn ended(&mut self) -> Vec<ServerMsg> {
        let mut msgs: Vec<ServerMsg> = self.withdrawn.drain(..).collect();
        while let Ok(asker) = self.ends.try_recv() {
            msgs.extend(self.take_down(asker));
        }
        msgs
    }

    /// The next line to take down. Safe to drop before it finishes, as
    /// `select!` does: nothing is lost.
    pub(crate) async fn next(&mut self) -> ServerMsg {
        if let Some(msg) = self.withdrawn.pop_front() {
            return msg;
        }
        loop {
            // Book ch. 17 (futures): `pending` never completes; it stands in
            // for a closed channel, which cannot happen (see `reader`).
            let Some(asker) = self.ends.recv().await else {
                return std::future::pending().await;
            };
            if let Some(msg) = self.take_down(asker) {
                return msg;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn raise(board: &HelpBoard, asker: u32) -> OpenCall {
        let master = MasterId::new("paper-boats").unwrap();
        let id = PlayerId(asker);
        board.raise(id, Who::Account(i64::from(asker)), master, 1)
    }

    fn line(id: u32, chapter: Option<u8>) -> ServerMsg {
        ServerMsg::HelpWanted {
            id: PlayerId(id),
            master: MasterId::new("paper-boats").unwrap(),
            chapter,
        }
    }

    #[test]
    fn a_hidden_asker_is_not_shown_nor_counted() {
        let board = HelpBoard::default();
        let open = raise(&board, 1);
        let mut lines = HelpLines::default();
        let hidden = HashSet::from([Who::Account(1)]);
        let call = board.find(PlayerId(1)).unwrap();
        let shown = lines.show(call, &hidden, || panic!("counted a hidden line"));
        assert_eq!(shown, None);
        drop(open);
        assert_eq!(lines.ended(), []);
    }

    #[test]
    fn a_request_over_before_it_is_read_shows_nothing() {
        let board = HelpBoard::default();
        let open = raise(&board, 1);
        let call = board.find(PlayerId(1)).unwrap();
        drop(open);
        let mut lines = HelpLines::default();
        let shown = lines.show(call, &HashSet::new(), || panic!("counted a dead line"));
        assert_eq!(shown, None);
    }

    #[test]
    fn a_new_request_ends_the_old_line_before_it_shows_its_own() {
        let board = HelpBoard::default();
        let mut lines = HelpLines::default();
        let none = HashSet::new();
        let old = raise(&board, 1);
        let call = board.find(PlayerId(1)).unwrap();
        assert_eq!(lines.show(call, &none, || true), Some(line(1, Some(1))));
        let new = raise(&board, 1);
        assert_eq!(lines.ended(), [line(1, None)]);
        let call = board.find(PlayerId(1)).unwrap();
        assert_eq!(lines.show(call, &none, || true), Some(line(1, Some(1))));
        // The old hold going later does not take the new line down.
        drop(old);
        assert_eq!(lines.ended(), []);
        drop(new);
        assert_eq!(lines.ended(), [line(1, None)]);
    }

    #[test]
    fn a_line_hidden_later_is_taken_down_once() {
        let board = HelpBoard::default();
        let mut lines = HelpLines::default();
        let open = raise(&board, 1);
        let call = board.find(PlayerId(1)).unwrap();
        lines.show(call, &HashSet::new(), || true).unwrap();
        lines.hide(&HashSet::from([Who::Account(1)]));
        assert_eq!(lines.ended(), [line(1, None)]);
        drop(open);
        assert_eq!(lines.ended(), []);
    }

    #[test]
    fn the_next_line_waits_its_time() {
        let board = HelpBoard::default();
        let (who, other) = (Who::Account(1), Who::Account(2));
        let (every, start) = (Duration::from_secs(600), Instant::now());
        assert!(board.may_line(who, every, start));
        assert!(!board.may_line(who, every, start + Duration::from_secs(599)));
        assert!(board.may_line(other, every, start));
        assert!(board.may_line(who, every, start + every));
    }
}
