//! Mute, block and report as this client sees them (M2 Task 17, ADR 027),
//! as plain Rust with no browser APIs, so every rule is tested on the host.
//!
//! The server is the judge. A tap on "Mute" only sends `ClientMsg::Mute`:
//! nothing changes on screen until the server's `ServerMsg::Hidden` lists
//! the player, and only then does the toast say it is done. A report
//! waits for `Reported` or `ChatRefused`; with neither after
//! [`REPORT_TIMEOUT_MS`], the player is told it did not go out.
//!
//! `Hidden` lists everyone this connection does not hear, without saying
//! why (muted, blocked, or blocking you). The card wants to say which, so
//! [`Safety`] remembers what this tab asked for; a player hidden for a
//! reason it never asked about (a mute from another tab, a block stored
//! before this visit) is [`Standing::Hidden`].

use std::collections::{HashMap, HashSet};

use lambdaria_shared::protocol::{ChatRefusal, ClientMsg, PlayerId};

use crate::ui::report::ReportForm;
use crate::ui::toast::Toast;

/// How long a report waits for the server's answer before the player is
/// told it could not be sent (board row 199).
pub const REPORT_TIMEOUT_MS: f64 = 10_000.0;

/// Whether you hear a player, and if not, why, as far as this tab knows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Standing {
    /// You hear them.
    Heard,
    /// You muted them (this tab asked, and the server confirmed).
    Muted,
    /// You blocked them (this tab asked, and the server confirmed).
    Blocked,
    /// The server hides them, for a reason this tab did not ask for.
    Hidden,
}

/// A change this tab asked the server for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ask {
    Mute,
    Unmute,
    Block,
    Unblock,
}

impl Ask {
    /// The message that asks for it.
    pub fn message(self, id: PlayerId) -> ClientMsg {
        // Book ch. 6 (match): one arm per variant, each building its own
        // message; a new kind of ask will not compile until it has one.
        match self {
            Ask::Mute => ClientMsg::Mute { id },
            Ask::Unmute => ClientMsg::Unmute { id },
            Ask::Block => ClientMsg::Block { id },
            Ask::Unblock => ClientMsg::Unblock { id },
        }
    }

    /// Whether the player is hidden once the server has done it.
    fn hides(self) -> bool {
        matches!(self, Ask::Mute | Ask::Block)
    }
}

/// An ask waiting for the server's `Hidden`.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Asked {
    ask: Ask,
    /// The player's name, for the toast.
    name: String,
    /// A guest's mute lasts for this visit only (its toast says so).
    guest: bool,
    /// No toast when it is done: the mute that comes with a report.
    quiet: bool,
}

/// What this client knows about who it hears, and the report on its way.
#[derive(Debug, Default)]
pub struct Safety {
    // Book ch. 8 (hash sets and maps): one lookup each to ask whether a
    // player is hidden, what we know of why, and what we asked about them.
    hidden: HashSet<PlayerId>,
    known: HashMap<PlayerId, Standing>,
    asked: HashMap<PlayerId, Asked>,
    /// While a report waits for its answer: until when (ms).
    report_until: Option<f64>,
}

impl Safety {
    /// Whether you hear `id`, as the server last said and this tab knows.
    pub fn standing(&self, id: PlayerId) -> Standing {
        if !self.hidden.contains(&id) {
            return Standing::Heard;
        }
        self.known.get(&id).copied().unwrap_or(Standing::Hidden)
    }

    /// Asks the server to mute, unmute, block or unblock `id`, shown as
    /// `name`. `guest` says whether you play as a guest. Returns the
    /// message to send; nothing changes until the server's `Hidden`.
    pub fn ask(&mut self, id: PlayerId, name: &str, ask: Ask, guest: bool) -> ClientMsg {
        let asked = Asked {
            ask,
            name: name.to_string(),
            guest,
            quiet: false,
        };
        self.asked.insert(id, asked);
        ask.message(id)
    }

    /// A new room (`Welcome`): its own `Hidden` comes right after, and an
    /// ask still unanswered from the last room will not be.
    pub fn on_welcome(&mut self) {
        self.hidden.clear();
        self.asked.clear();
    }

    /// The server's list of players you do not hear. Returns the toasts
    /// for the asks it confirms.
    pub fn on_hidden(&mut self, ids: &[PlayerId]) -> Vec<Toast> {
        self.hidden = ids.iter().copied().collect();
        // Book ch. 13 (closures): `retain` keeps what we know only about
        // players still hidden; the closure borrows `self.hidden`.
        let hidden = &self.hidden;
        self.known.retain(|id, _| hidden.contains(id));
        let mut toasts = Vec::new();
        // The asks this list answers: hidden after a mute or block, heard
        // after an unmute or unblock. The others keep waiting.
        let done: Vec<PlayerId> = self
            .asked
            .iter()
            .filter(|(id, a)| a.ask.hides() == hidden.contains(id))
            .map(|(id, _)| *id)
            .collect();
        for id in done {
            let Some(a) = self.asked.remove(&id) else {
                continue;
            };
            match a.ask {
                Ask::Mute => {
                    self.known.insert(id, Standing::Muted);
                }
                Ask::Block => {
                    self.known.insert(id, Standing::Blocked);
                }
                Ask::Unmute | Ask::Unblock => {
                    self.known.remove(&id);
                }
            }
            if a.quiet {
                continue;
            }
            toasts.push(match a.ask {
                Ask::Mute if a.guest => Toast::MutedVisit(a.name),
                Ask::Mute => Toast::Muted(a.name),
                Ask::Unmute => Toast::Unmuted(a.name),
                Ask::Block => Toast::Blocked(a.name),
                Ask::Unblock => Toast::Unblocked(a.name),
            });
        }
        toasts
    }

    /// Sends `form` as a report at `now_ms`: the message to send, and a
    /// quiet mute is remembered when "Also mute" is ticked (the server
    /// mutes them with the report). A form with no category sends nothing,
    /// so nothing is waited for either.
    pub fn report(&mut self, form: &ReportForm, now_ms: f64) -> Option<ClientMsg> {
        let msg = form.message()?;
        self.report_until = Some(now_ms + REPORT_TIMEOUT_MS);
        if form.also_mute {
            let target = &form.target;
            let asked = Asked {
                ask: Ask::Mute,
                name: target.name.clone(),
                guest: false,
                quiet: true,
            };
            self.asked.insert(target.id, asked);
        }
        Some(msg)
    }

    /// The server stored the report: "Report sent".
    pub fn on_reported(&mut self) -> Option<Toast> {
        // Book ch. 6 (`Option`): `take` empties the slot, so the answer
        // is used once; `map` turns a waiting report into the toast.
        self.report_until.take().map(|_| Toast::Reported)
    }

    /// The server refused something with `ChatRefused`. While a report
    /// waits, a `reason` a report can get is its answer (ADR 027) and the
    /// player is told it was not sent: `Some(toast)`. Otherwise it is the
    /// chat's, and the report goes on waiting.
    pub fn on_refused(&mut self, reason: ChatRefusal) -> Option<Toast> {
        // Book ch. 6 (match): no `_` arm, so a new reason must choose.
        match reason {
            ChatRefusal::Guest | ChatRefusal::Invalid | ChatRefusal::SlowDown { .. } => {
                self.report_until.take().map(|_| Toast::ReportFailed)
            }
            ChatRefusal::NewAccount { .. }
            | ChatRefusal::NeedsLesson
            | ChatRefusal::Muted { .. }
            | ChatRefusal::NotSent => None,
        }
    }

    /// At `now_ms`: a report still unanswered after [`REPORT_TIMEOUT_MS`]
    /// gives up, with the "could not send" toast.
    pub fn check_report(&mut self, now_ms: f64) -> Option<Toast> {
        let until = self.report_until?;
        if now_ms < until {
            return None;
        }
        self.report_until = None;
        Some(Toast::ReportFailed)
    }
}

#[cfg(test)]
mod tests {
    use lambdaria_shared::chat::MessageId;
    use lambdaria_shared::protocol::ReportCategory;

    use super::*;
    use crate::ui::report::{Quoted, ReportTarget};

    const GABI: PlayerId = PlayerId(3);
    const DUDA: PlayerId = PlayerId(4);

    fn form(also_mute: bool) -> ReportForm {
        let mut form = ReportForm::new(ReportTarget {
            id: DUDA,
            name: "Duda".to_string(),
            msg: Some(Quoted {
                msg: MessageId(9),
                text: "oi".to_string(),
                at: 0,
            }),
            repo: None,
        });
        form.category = Some(ReportCategory::Harassment);
        form.also_mute = also_mute;
        form
    }

    /// Mute is shown only once the server's `Hidden` lists the player,
    /// and that is when its toast comes; unmute the same way.
    #[test]
    fn mute_waits_for_hidden() {
        let mut s = Safety::default();
        assert_eq!(
            s.ask(GABI, "Gabi", Ask::Mute, false),
            ClientMsg::Mute { id: GABI }
        );
        assert_eq!(s.standing(GABI), Standing::Heard, "not before the server");
        // A `Hidden` about someone else confirms nothing.
        assert_eq!(s.on_hidden(&[DUDA]), vec![]);
        assert_eq!(s.standing(GABI), Standing::Heard);
        assert_eq!(s.standing(DUDA), Standing::Hidden, "hidden, reason unknown");
        assert_eq!(
            s.on_hidden(&[GABI, DUDA]),
            vec![Toast::Muted("Gabi".to_string())]
        );
        assert_eq!(s.standing(GABI), Standing::Muted);
        // Told once only.
        assert_eq!(s.on_hidden(&[GABI, DUDA]), vec![]);
        s.ask(GABI, "Gabi", Ask::Unmute, false);
        assert_eq!(s.standing(GABI), Standing::Muted, "until the server");
        assert_eq!(
            s.on_hidden(&[DUDA]),
            vec![Toast::Unmuted("Gabi".to_string())]
        );
        assert_eq!(s.standing(GABI), Standing::Heard);
    }

    #[test]
    fn block_unblock_and_a_guests_mute() {
        let mut s = Safety::default();
        assert_eq!(
            s.ask(GABI, "Gabi", Ask::Block, false),
            ClientMsg::Block { id: GABI }
        );
        assert_eq!(
            s.on_hidden(&[GABI]),
            vec![Toast::Blocked("Gabi".to_string())]
        );
        assert_eq!(s.standing(GABI), Standing::Blocked);
        s.ask(GABI, "Gabi", Ask::Unblock, false);
        assert_eq!(s.on_hidden(&[]), vec![Toast::Unblocked("Gabi".to_string())]);
        assert_eq!(s.standing(GABI), Standing::Heard);
        // A guest's mute lasts for the visit, and its toast says so.
        s.ask(DUDA, "Duda", Ask::Mute, true);
        assert_eq!(
            s.on_hidden(&[DUDA]),
            vec![Toast::MutedVisit("Duda".to_string())]
        );
        // Unhidden by another tab: no longer muted here either.
        assert_eq!(s.on_hidden(&[]), vec![]);
        assert_eq!(s.standing(DUDA), Standing::Heard);
    }

    #[test]
    fn report_answered_or_refused() {
        let mut s = Safety::default();
        let msg = s.report(&form(true), 0.0);
        assert!(matches!(
            msg,
            Some(ClientMsg::Report {
                id: DUDA,
                also_mute: true,
                ..
            })
        ));
        assert_eq!(s.on_reported(), Some(Toast::Reported));
        // The mute that came with it gives no toast of its own.
        assert_eq!(s.on_hidden(&[DUDA]), vec![]);
        assert_eq!(s.standing(DUDA), Standing::Muted);
        // A second `Reported` with no report waiting says nothing.
        assert_eq!(s.on_reported(), None);
        // A chat refusal with no report waiting is the chat's.
        assert_eq!(s.on_refused(ChatRefusal::Invalid), None);
        // A refused report: "could not send", once.
        for reason in [
            ChatRefusal::Guest,
            ChatRefusal::Invalid,
            ChatRefusal::SlowDown {
                retry_after_secs: 9,
            },
        ] {
            s.report(&form(false), 0.0);
            assert_eq!(s.on_refused(reason), Some(Toast::ReportFailed));
            assert_eq!(s.on_refused(reason), None);
            assert_eq!(s.check_report(REPORT_TIMEOUT_MS * 2.0), None);
        }
    }

    /// The reasons only a chat message gets are left to the chat, and the
    /// report goes on waiting for its own answer.
    #[test]
    fn a_chat_refusal_does_not_answer_the_report() {
        for reason in [
            ChatRefusal::NotSent,
            ChatRefusal::Muted { until: 9 },
            ChatRefusal::NeedsLesson,
            ChatRefusal::NewAccount { opens_at: 9 },
        ] {
            let mut s = Safety::default();
            s.report(&form(false), 0.0);
            assert_eq!(s.on_refused(reason), None, "{reason:?}");
            assert_eq!(s.on_reported(), Some(Toast::Reported), "{reason:?}");
        }
    }

    /// With no category there is no report: nothing to send, no answer to
    /// wait for, and no mute taken as asked.
    #[test]
    fn report_without_category_is_not_sent() {
        let mut s = Safety::default();
        let mut form = form(true);
        form.category = None;
        assert_eq!(s.report(&form, 0.0), None);
        assert_eq!(s.check_report(REPORT_TIMEOUT_MS * 2.0), None);
        assert_eq!(s.on_reported(), None);
        s.on_hidden(&[DUDA]);
        assert_eq!(s.standing(DUDA), Standing::Hidden, "not asked by this tab");
    }

    /// Board row 199: no `Reported` and no `ChatRefused` within 10 s
    /// tells the player the report could not be sent.
    #[test]
    fn report_without_answer_times_out() {
        let mut s = Safety::default();
        s.report(&form(false), 1_000.0);
        assert_eq!(s.check_report(1_000.0 + REPORT_TIMEOUT_MS - 1.0), None);
        assert_eq!(
            s.check_report(1_000.0 + REPORT_TIMEOUT_MS),
            Some(Toast::ReportFailed)
        );
        // Given up: told once, and a late answer is not toasted again.
        assert_eq!(s.check_report(1_000.0 + REPORT_TIMEOUT_MS * 2.0), None);
        assert_eq!(s.on_reported(), None);
        // Answered in time: no timeout afterwards.
        s.report(&form(false), 50_000.0);
        assert_eq!(s.on_reported(), Some(Toast::Reported));
        assert_eq!(s.check_report(50_000.0 + REPORT_TIMEOUT_MS), None);
    }
}
