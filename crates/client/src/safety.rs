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

    /// Whether it is about the mute, and not about the block.
    fn is_mute(self) -> bool {
        matches!(self, Ask::Mute | Ask::Unmute)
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
    id: PlayerId,
    ask: Ask,
    /// The player's name, for the toast.
    name: String,
    /// A guest's mute lasts for this visit only (its toast says so).
    guest: bool,
    /// No toast when it is done: the mute that comes with a report.
    quiet: bool,
    /// What a `Hidden` that lists the player says of it.
    doubt: Doubt,
    /// Whether a `Hidden` came since.
    heard: bool,
}

/// Whether the server took an ask at all. It ignores the block of a guest
/// without a word, and a `Hidden` that lists them for another reason (a
/// mute, or that they came back) would seem to answer it.
// Book ch. 6 (enums): three cases with names, where two `bool`s would allow
// a fourth that means nothing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Doubt {
    /// It did: any ask but the block of a player who may be a guest.
    No,
    /// Unknown, until the player turns out to have an account.
    Yes,
    /// The same, and the game already asked the server who they are.
    LookedUp,
}

/// What this client knows about who it hears, and the report on its way.
#[derive(Debug, Default)]
pub struct Safety {
    // Book ch. 8 (hash sets and maps): one lookup each to ask whether a
    // player is hidden, and what we know of why.
    hidden: HashSet<PlayerId>,
    known: HashMap<PlayerId, Reasons>,
    /// The asks still waiting, oldest first: for each player at most one
    /// about the mute and one about the block.
    asked: Vec<Asked>,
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
        self.ask_with(Doubt::No, id, name, ask, guest)
    }

    /// Asks to block `id`, who may be a guest. It is told and shown only
    /// once they are known to have an account ([`Safety::on_account`]) and
    /// the server's list hides them.
    pub fn block_in_doubt(&mut self, id: PlayerId, name: &str, guest: bool) -> ClientMsg {
        self.ask_with(Doubt::Yes, id, name, Ask::Block, guest)
    }

    fn ask_with(
        &mut self,
        doubt: Doubt,
        id: PlayerId,
        name: &str,
        ask: Ask,
        guest: bool,
    ) -> ClientMsg {
        self.wait_for(Asked {
            id,
            ask,
            name: name.to_string(),
            guest,
            quiet: false,
            doubt,
            heard: false,
        });
        ask.message(id)
    }

    /// Keeps `new` until the server's `Hidden`. It takes the place of an
    /// ask about the same reason, which it repeats or takes back; a mute
    /// waits beside a block, as the server keeps the two apart.
    fn wait_for(&mut self, mut new: Asked) {
        let same = |a: &Asked| a.id == new.id && a.ask.is_mute() == new.ask.is_mute();
        // Book ch. 6 (`Option`): `if let` runs only with such an ask there.
        if let Some(at) = self.asked.iter().position(same) {
            let old = self.asked.remove(at);
            // A report does not silence the mute you asked for yourself.
            new.quiet &= old.quiet || old.ask != new.ask;
        }
        self.asked.push(new);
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
        for a in &mut self.asked {
            a.heard = true;
        }
        // Book ch. 13 (closures): `retain` keeps what we know only about
        // players still hidden; the closure borrows `self.hidden`.
        let hidden = &self.hidden;
        self.known.retain(|id, _| hidden.contains(id));
        self.settle()
    }

    /// Player `id` has an account, so the server took their block. Returns
    /// the toasts for the asks that waited to know it.
    pub fn on_account(&mut self, id: PlayerId) -> Vec<Toast> {
        for a in &mut self.asked {
            if a.id == id {
                a.doubt = Doubt::No;
            }
        }
        self.settle()
    }

    /// Player `id` is a guest, so the server ignored their block: it is
    /// dropped without a word.
    pub fn on_guest(&mut self, id: PlayerId) {
        self.asked.retain(|a| a.id != id || a.doubt == Doubt::No);
    }

    /// The players whose block is still in doubt after the server's list,
    /// to ask it who they are: once for each block.
    pub fn take_doubts(&mut self) -> Vec<PlayerId> {
        let mut ids = Vec::new();
        for a in &mut self.asked {
            if a.heard && a.doubt == Doubt::Yes {
                a.doubt = Doubt::LookedUp;
                ids.push(a.id);
            }
        }
        ids
    }

    /// Notes what the last `Hidden` confirms of the asks made before it, and
    /// returns their toasts. An ask in doubt goes on waiting.
    fn settle(&mut self) -> Vec<Toast> {
        let ready = |a: &Asked| a.heard && a.doubt == Doubt::No;
        let hidden = &self.hidden;
        // Every mute and block asked for a player in the list first: one
        // list may answer several asks, and an undo looks at what is left.
        for a in self.asked.iter().filter(|a| ready(a)) {
            if matches!(a.ask, Ask::Mute | Ask::Block) && hidden.contains(&a.id) {
                // Book ch. 8 (the entry API): what is known of the player,
                // or an empty `Reasons` put in now, changed in place.
                self.known.entry(a.id).or_default().done(a.ask);
            }
        }
        let mut toasts = Vec::new();
        // The asks this list answers: hidden after a mute or block, heard
        // after an unmute or unblock (or still hidden, for the other reason).
        // The others keep waiting, in their order.
        // Book ch. 4 (ownership): `take` moves the asks out and leaves an
        // empty `Vec`, so each one is owned here and its name can move on.
        for a in std::mem::take(&mut self.asked) {
            let hidden = self.hidden.contains(&a.id);
            if !ready(&a) || !self.reasons(a.id).answers(a.ask, hidden) {
                self.asked.push(a);
                continue;
            }
            if let Some(reasons) = self.known.get_mut(&a.id) {
                reasons.done(a.ask);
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
            self.wait_for(Asked {
                id: target.id,
                ask: Ask::Mute,
                name: target.name.clone(),
                guest: false,
                quiet: true,
                doubt: Doubt::No,
                heard: false,
            });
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
                self.report_until.take()?;
                // Nor did the server mute anyone with it.
                self.asked.retain(|a| !a.quiet);
                Some(Toast::ReportFailed)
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

    // Board row 967: a block of someone who may be a guest, beside a mute.
    // The list does not say which of the two it answers.
    #[test]
    fn a_block_in_doubt_waits_until_the_player_is_known() {
        let name = || "Gabi".to_string();
        let mut s = Safety::default();
        assert_eq!(
            s.block_in_doubt(GABI, "Gabi", false),
            ClientMsg::Block { id: GABI }
        );
        assert_eq!(s.take_doubts(), vec![], "no list yet");
        s.ask(GABI, "Gabi", Ask::Mute, false);
        assert_eq!(s.on_hidden(&[GABI]), vec![Toast::Muted(name())]);
        assert_eq!(s.standing(GABI), Standing::Muted);
        assert_eq!(s.take_doubts(), vec![GABI]);
        assert_eq!(s.take_doubts(), vec![], "once");
        assert_eq!(s.on_hidden(&[GABI]), vec![], "still in doubt");
        // An unmute changes nothing on the list while the block stands.
        s.ask(GABI, "Gabi", Ask::Unmute, false);
        assert_eq!(s.on_hidden(&[GABI]), vec![]);
        assert_eq!(s.on_account(DUDA), vec![], "someone else");
        assert_eq!(
            s.on_account(GABI),
            vec![Toast::Blocked(name()), Toast::Unmuted(name())]
        );
        assert_eq!(s.standing(GABI), Standing::Blocked);
        assert_eq!(s.on_account(GABI), vec![], "told once");

        // Alone too: a guest hidden for another reason looks the same.
        let mut s = Safety::default();
        s.block_in_doubt(GABI, "Gabi", false);
        assert_eq!(s.on_hidden(&[DUDA]), vec![], "a list about someone else");
        assert_eq!(s.on_hidden(&[GABI]), vec![]);
        assert_eq!(s.standing(GABI), Standing::Hidden);
        assert_eq!(s.on_account(GABI), vec![Toast::Blocked(name())]);

        // Known before the server's list: nothing is told early.
        let mut s = Safety::default();
        s.block_in_doubt(GABI, "Gabi", false);
        assert_eq!(s.on_account(GABI), vec![]);
        assert_eq!(s.standing(GABI), Standing::Heard);
        assert_eq!(s.on_hidden(&[GABI]), vec![Toast::Blocked(name())]);
    }

    /// A guest blocked and muted, who leaves and comes back between two
    /// lists: the second one is about the mute, not the block.
    #[test]
    fn a_guest_who_comes_back_was_not_blocked() {
        for known in [false, true] {
            let mut s = Safety::default();
            s.block_in_doubt(GABI, "Gabi", false);
            s.ask(GABI, "Gabi", Ask::Mute, false);
            s.on_hidden(&[GABI]);
            if known {
                s.on_guest(DUDA);
                assert_eq!(s.take_doubts(), vec![GABI], "someone else");
                s.on_guest(GABI);
            }
            s.ask(DUDA, "Duda", Ask::Mute, false);
            assert_eq!(s.on_hidden(&[DUDA]), vec![Toast::Muted("Duda".to_string())]);
            assert_eq!(s.on_hidden(&[GABI, DUDA]), vec![], "known: {known}");
            assert_eq!(s.standing(GABI), Standing::Hidden);
        }

        // The mute that waits with the block is no doubt, and stays.
        let mut s = Safety::default();
        s.block_in_doubt(GABI, "Gabi", false);
        s.ask(GABI, "Gabi", Ask::Mute, false);
        s.on_guest(GABI);
        assert_eq!(s.on_hidden(&[GABI]), vec![Toast::Muted("Gabi".to_string())]);
        assert_eq!(s.standing(GABI), Standing::Muted);
        assert_eq!(s.take_doubts(), vec![], "dropped");
    }

    /// What the server keeps about one player, for the test below.
    #[derive(Clone, Copy, PartialEq)]
    struct Stored {
        muted: bool,
        blocked: bool,
    }

    impl Stored {
        fn after(mut self, ask: Ask) -> Stored {
            match ask {
                Ask::Mute | Ask::Unmute => self.muted = ask == Ask::Mute,
                Ask::Block | Ask::Unblock => self.blocked = ask == Ask::Block,
            }
            self
        }

        fn list(self) -> &'static [PlayerId] {
            if self.muted || self.blocked {
                &[GABI]
            } else {
                &[]
            }
        }

        fn standing(self) -> Standing {
            match (self.muted, self.blocked) {
                (_, true) => Standing::Blocked,
                (true, false) => Standing::Muted,
                (false, false) => Standing::Heard,
            }
        }
    }

    fn toast_of(ask: Ask) -> Toast {
        let name = "Gabi".to_string();
        match ask {
            Ask::Mute => Toast::Muted(name),
            Ask::Unmute => Toast::Unmuted(name),
            Ask::Block => Toast::Blocked(name),
            Ask::Unblock => Toast::Unblocked(name),
        }
    }

    // Two asks in every order, from every start, with zero, one and two
    // lists between them. With none between, the server may answer each
    // ask, or both with one list. Whatever the case, the card ends as the
    // server has it and each ask gives its notice once; only an ask that
    // the second one takes back or repeats, before any answer, has none.
    #[test]
    fn two_asks_are_both_kept_and_told_once() {
        const ASKS: [Ask; 4] = [Ask::Mute, Ask::Unmute, Ask::Block, Ask::Unblock];
        let starts = [(false, false), (true, false), (false, true), (true, true)];
        for (muted, blocked) in starts {
            let start = Stored { muted, blocked };
            for first in ASKS {
                for second in ASKS {
                    let (one, two) = (start.after(first), start.after(first).after(second));
                    // How many lists between the asks, and those after.
                    for (between, after) in [
                        (0, vec![one, two]),
                        (0, vec![two]),
                        (1, vec![two]),
                        (2, vec![two]),
                        (2, vec![two, two]),
                    ] {
                        let case = format!(
                            "muted {muted}, blocked {blocked}, {first:?}, {between} lists, \
                             {second:?}, {} lists",
                            after.len()
                        );
                        let mut s = Safety::default();
                        for (on, ask) in [(muted, Ask::Mute), (blocked, Ask::Block)] {
                            if on {
                                s.ask(GABI, "Gabi", ask, false);
                                s.on_hidden(&[GABI]);
                            }
                        }
                        assert!(s.standing(GABI) == start.standing(), "{case}");

                        let mut told = Vec::new();
                        s.ask(GABI, "Gabi", first, false);
                        for _ in 0..between {
                            told.extend(s.on_hidden(one.list()));
                        }
                        s.ask(GABI, "Gabi", second, false);
                        for stored in &after {
                            told.extend(s.on_hidden(stored.list()));
                        }
                        assert_eq!(s.standing(GABI), two.standing(), "{case}");
                        let same_reason = first.is_mute() == second.is_mute();
                        let expected = if between == 0 && same_reason {
                            vec![toast_of(second)]
                        } else {
                            vec![toast_of(first), toast_of(second)]
                        };
                        assert_eq!(told, expected, "{case}");
                        // Nothing is left to be told by a later list.
                        assert_eq!(s.on_hidden(two.list()), vec![], "{case}");
                        assert_eq!(s.on_hidden(&[]), vec![], "{case}");
                        assert_eq!(s.on_hidden(&[GABI]), vec![], "{case}");
                    }
                }
            }
        }
    }

    // "Report" with "Also mute", then Block, and the other way round: the
    // mute is known, but only the block has a notice.
    #[test]
    fn the_quiet_mute_of_a_report_stays_quiet_beside_a_block() {
        for report_first in [true, false] {
            for between in 0..3 {
                let mut s = Safety::default();
                let mut told = Vec::new();
                for report in [report_first, !report_first] {
                    if report {
                        s.report(&form(true), 0.0);
                    } else {
                        s.ask(DUDA, "Duda", Ask::Block, false);
                    }
                    if report == report_first {
                        for _ in 0..between {
                            told.extend(s.on_hidden(&[DUDA]));
                        }
                    }
                }
                told.extend(s.on_hidden(&[DUDA]));
                let case = format!("report first: {report_first}, {between} lists");
                assert_eq!(told, vec![Toast::Blocked("Duda".to_string())], "{case}");
                assert_eq!(s.standing(DUDA), Standing::Blocked, "{case}");
                s.ask(DUDA, "Duda", Ask::Unblock, false);
                assert_eq!(
                    s.on_hidden(&[DUDA]),
                    vec![Toast::Unblocked("Duda".to_string())],
                    "{case}"
                );
                assert_eq!(s.standing(DUDA), Standing::Muted, "{case}");
            }
        }
    }

    // A mute you asked for keeps its notice when a report asks for the
    // same mute before the answer, in either order.
    #[test]
    fn a_report_does_not_silence_a_mute_you_asked_for() {
        for report_first in [true, false] {
            let mut s = Safety::default();
            if report_first {
                s.report(&form(true), 0.0);
            }
            s.ask(DUDA, "Duda", Ask::Mute, false);
            if !report_first {
                s.report(&form(true), 0.0);
            }
            assert_eq!(
                s.on_hidden(&[DUDA]),
                vec![Toast::Muted("Duda".to_string())],
                "report first: {report_first}"
            );
            assert_eq!(s.on_hidden(&[DUDA]), vec![]);
        }
    }

    // The server mutes nobody with a report it refuses, so a block after
    // it is only a block.
    #[test]
    fn a_refused_report_leaves_no_mute_behind() {
        let mut s = Safety::default();
        s.report(&form(true), 0.0);
        assert_eq!(
            s.on_refused(ChatRefusal::Invalid),
            Some(Toast::ReportFailed)
        );
        s.ask(DUDA, "Duda", Ask::Block, false);
        s.on_hidden(&[DUDA]);
        s.ask(DUDA, "Duda", Ask::Unblock, false);
        assert_eq!(s.on_hidden(&[DUDA]), vec![], "not undone yet");
        assert_eq!(s.standing(DUDA), Standing::Blocked);
    }

    #[test]
    fn a_new_room_clears_every_ask() {
        let mut s = Safety::default();
        s.ask(GABI, "Gabi", Ask::Mute, false);
        s.ask(GABI, "Gabi", Ask::Block, false);
        s.report(&form(true), 0.0);
        s.on_welcome();
        assert_eq!(s.on_hidden(&[GABI, DUDA]), vec![]);
        assert_eq!(s.standing(GABI), Standing::Hidden);
        assert_eq!(s.standing(DUDA), Standing::Hidden);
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
            s.report(&form(true), 0.0);
            assert_eq!(s.on_refused(reason), None, "{reason:?}");
            assert_eq!(s.on_reported(), Some(Toast::Reported), "{reason:?}");
            // Its mute is still expected too: known, and with no toast.
            assert_eq!(s.on_hidden(&[DUDA]), vec![], "{reason:?}");
            assert_eq!(s.standing(DUDA), Standing::Muted, "{reason:?}");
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
