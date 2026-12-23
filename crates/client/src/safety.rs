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

use lambdaria_shared::protocol::{ClientMsg, PlayerId};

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
}

/// Why this tab knows a player is hidden. The two are apart: a block does
/// not undo a mute, nor the other way round, and the server hides the
/// player while either stands.
// Book ch. 5 (structs): two flags of their own instead of one enum, which
// could hold only the last reason.
#[derive(Debug, Clone, Copy, Default)]
struct Reasons {
    muted: bool,
    blocked: bool,
}

impl Reasons {
    /// Whether a `Hidden` that lists the player (`hidden`) or not answers
    /// `ask`. Undoing one reason leaves the player listed when this tab
    /// knows the other one, so then the next list is the answer.
    fn answers(self, ask: Ask, hidden: bool) -> bool {
        match ask {
            Ask::Mute | Ask::Block => hidden,
            Ask::Unmute => !hidden || self.blocked,
            Ask::Unblock => !hidden || self.muted,
        }
    }

    /// Notes that `ask` was done.
    fn done(&mut self, ask: Ask) {
        match ask {
            Ask::Mute => self.muted = true,
            Ask::Unmute => self.muted = false,
            Ask::Block => self.blocked = true,
            Ask::Unblock => self.blocked = false,
        }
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
    known: HashMap<PlayerId, Reasons>,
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
        // Blocked first: it hides more than a mute does.
        match self.reasons(id) {
            Reasons { blocked: true, .. } => Standing::Blocked,
            Reasons { muted: true, .. } => Standing::Muted,
            _ => Standing::Hidden,
        }
    }

    /// Why this tab knows `id` is hidden; nothing for a player it never
    /// asked about.
    fn reasons(&self, id: PlayerId) -> Reasons {
        self.known.get(&id).copied().unwrap_or_default()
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
        // after an unmute or unblock (or still hidden, for the other reason).
        // The others keep waiting.
        let done: Vec<PlayerId> = self
            .asked
            .iter()
            .filter(|(id, a)| self.reasons(**id).answers(a.ask, hidden.contains(id)))
            .map(|(id, _)| *id)
            .collect();
        for id in done {
            let Some(a) = self.asked.remove(&id) else {
                continue;
            };
            // Book ch. 8 (the entry API): what is known of the player, or
            // an empty `Reasons` put in now, changed in place.
            self.known.entry(id).or_default().done(a.ask);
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
    /// waits, the refusal is its answer (ADR 027) and the player is told
    /// it was not sent: `Some(toast)`. Otherwise it is the chat's.
    pub fn on_refused(&mut self) -> Option<Toast> {
        self.report_until.take().map(|_| Toast::ReportFailed)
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

    // Board row 906: the mute stays under the block, so the server still
    // lists the player after the unblock. The card must not say "You
    // blocked" until a reload.
    #[test]
    fn unblocking_a_muted_player_leaves_the_mute() {
        let mut s = Safety::default();
        s.ask(GABI, "Gabi", Ask::Mute, false);
        s.on_hidden(&[GABI]);
        s.ask(GABI, "Gabi", Ask::Block, false);
        assert_eq!(
            s.on_hidden(&[GABI]),
            vec![Toast::Blocked("Gabi".to_string())]
        );
        assert_eq!(s.standing(GABI), Standing::Blocked);
        s.ask(GABI, "Gabi", Ask::Unblock, false);
        assert_eq!(s.standing(GABI), Standing::Blocked, "until the server");
        assert_eq!(
            s.on_hidden(&[GABI]),
            vec![Toast::Unblocked("Gabi".to_string())]
        );
        assert_eq!(s.standing(GABI), Standing::Muted);
        s.ask(GABI, "Gabi", Ask::Unmute, false);
        assert_eq!(s.on_hidden(&[]), vec![Toast::Unmuted("Gabi".to_string())]);
        assert_eq!(s.standing(GABI), Standing::Heard);
    }

    // Reporting a player you blocked, with "Also mute" ticked, mutes them
    // too: they are still blocked, and unblocking leaves the mute.
    #[test]
    fn the_mute_of_a_report_does_not_hide_a_block() {
        let mut s = Safety::default();
        s.ask(DUDA, "Duda", Ask::Block, false);
        s.on_hidden(&[DUDA]);
        s.report(&form(true), 0.0);
        assert_eq!(s.on_hidden(&[DUDA]), vec![]);
        assert_eq!(s.standing(DUDA), Standing::Blocked);
        s.ask(DUDA, "Duda", Ask::Unblock, false);
        s.on_hidden(&[DUDA]);
        assert_eq!(s.standing(DUDA), Standing::Muted);
    }

    // Hidden for a reason this tab does not know (perhaps they blocked
    // you): an undo that changes nothing is not told as done.
    #[test]
    fn an_undo_with_no_known_reason_is_not_confirmed() {
        for ask in [Ask::Unmute, Ask::Unblock] {
            let mut s = Safety::default();
            s.on_hidden(&[GABI]);
            s.ask(GABI, "Gabi", ask, false);
            assert_eq!(s.on_hidden(&[GABI]), vec![], "{ask:?}");
            assert_eq!(s.standing(GABI), Standing::Hidden);
        }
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
        assert_eq!(s.on_refused(), None);
        // A refused report: "could not send", once.
        s.report(&form(false), 0.0);
        assert_eq!(s.on_refused(), Some(Toast::ReportFailed));
        assert_eq!(s.on_refused(), None);
        assert_eq!(s.check_report(REPORT_TIMEOUT_MS * 2.0), None);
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
