//! The history: what each entry says, and which sanction can be lifted from
//! it.

use lambdaria_shared::moderation::{
    HISTORY_PAGE, HistoryEntry, ModAction, Role, SanctionKind, SanctionView,
};

use super::pages::{Page, Row};
use super::{ModError, Person, date_text, day_text, when_text};
use crate::chat_wait::LocalTime;
use crate::i18n::Lang;
use crate::i18n::panel::{t, t_text};

impl Row for HistoryEntry {
    const PAGE: usize = HISTORY_PAGE;
    type Id = i64;
    /// The newest come first, so the next page has the ids below this one.
    type After = i64;

    fn id(&self) -> i64 {
        self.id
    }

    fn after(&self) -> i64 {
        self.id
    }
}

// Book ch. 10 (methods on one concrete type): the page of each list has its
// own address, so each `Page<...>` has its own `url`.
impl Page<i64> {
    pub fn url(self, base: &str) -> String {
        match self.after {
            None => format!("{base}/mod/history"),
            Some(id) => format!("{base}/mod/history?before={id}"),
        }
    }
}

/// Whether "Lift" is offered on `entry`: on the line that gave a sanction,
/// while it is active and its player still has an account.
///
/// The role is not asked about: an owner may lift any sanction, a moderator
/// the ones they gave, and a moderator's history has no other. An owner's own
/// old sanction is the one case this cannot see; the server refuses it, with
/// a text of its own ([`lift_error`]).
pub fn may_lift(entry: &HistoryEntry, now: u64) -> bool {
    entry.action == ModAction::Sanctioned
        && entry.target.is_some()
        && entry
            .sanction
            .as_ref()
            .is_some_and(|sanction| sanction.lifted_at.is_none() && sanction.ends_at > now)
}

/// The Fluent key of what was done.
fn action_key(entry: &HistoryEntry) -> &'static str {
    match entry.action {
        ModAction::Viewed => "mod-kind-viewed",
        ModAction::Dismissed => "mod-kind-dismissed",
        ModAction::NameReset => "mod-kind-name-reset",
        ModAction::Sanctioned => match entry.sanction.as_ref().map(|sanction| sanction.kind) {
            Some(SanctionKind::ChatMute) => "mod-kind-muted",
            Some(SanctionKind::Ban) => "mod-kind-banned",
            None => "mod-kind-sanctioned",
        },
        ModAction::Lifted => "mod-kind-lifted",
        ModAction::ModeratorAdded => "mod-kind-added",
        ModAction::ModeratorRemoved => "mod-kind-removed",
        ModAction::AppealDecided => appeal_key(entry),
        ModAction::Held => "mod-kind-held",
        ModAction::Released => "mod-kind-released",
        ModAction::MessageHidden => "mod-kind-message-hidden",
    }
}

/// How an appeal ended. The entry does not say it, but its sanction does: it
/// was active when the appeal was decided, and a decision that lifts it does
/// so at that same moment. Lifted later, it may have been by hand, so the
/// text takes no side.
fn appeal_key(entry: &HistoryEntry) -> &'static str {
    match entry.sanction.as_ref().map(|sanction| sanction.lifted_at) {
        Some(None) => "mod-kind-appeal-kept",
        // The two times are whole seconds, and may fall on two sides of one.
        Some(Some(lifted_at)) if lifted_at <= entry.at + 1 => "mod-kind-appeal-lifted",
        _ => "mod-kind-appeal",
    }
}

/// Whom it was done to.
pub fn target(entry: &HistoryEntry) -> Person {
    Person::named(entry.target.as_deref())
}

/// Who did it. A moderator reads only what they did themselves. An owner
/// reads the names: two players may have the same one, so a name equal to
/// the owner's does not prove that it is "you".
pub fn who_text(lang: Lang, entry: &HistoryEntry, role: Role) -> String {
    match role {
        Role::Moderator => t(lang, "mod-you"),
        Role::Owner => Person::named(entry.actor.as_deref()).text(lang),
    }
}

/// What was done: "banned Ana".
pub fn action_text(lang: Lang, entry: &HistoryEntry) -> String {
    let name = target(entry).text(lang);
    t_text(lang, action_key(entry), &[("name", &name)])
}

/// The day of the entry and, for a sanction, its end: "Dec 22 · until
/// Dec 29", or when it was lifted.
pub fn dates_text(
    lang: Lang,
    entry: &HistoryEntry,
    now: u64,
    clock: impl Fn(u64) -> LocalTime,
) -> String {
    let day = day_text(lang, entry.at, now, &clock);
    let sanction = entry
        .sanction
        .as_ref()
        .filter(|_| entry.action == ModAction::Sanctioned);
    let Some(sanction) = sanction else {
        return day;
    };
    let end = match sanction.lifted_at {
        Some(at) => date_text(lang, "mod-past-lifted", at, now, &clock),
        None => {
            let mut end = day_text(lang, sanction.ends_at, now, &clock);
            // One hour of the same day: the day alone says nothing.
            if end == day {
                end = when_text(lang, sanction.ends_at, now, &clock);
            }
            t_text(lang, "mod-until", &[("end", &end)])
        }
    };
    format!("{day} · {end}")
}

/// Which sanction "Lift" ends, for the confirmation: "Banned until Dec 29 ·
/// 14:30."
pub fn sanction_text(
    lang: Lang,
    sanction: &SanctionView,
    now: u64,
    clock: impl Fn(u64) -> LocalTime,
) -> String {
    let key = match sanction.kind {
        SanctionKind::ChatMute => "mod-lift-mute",
        SanctionKind::Ban => "mod-lift-ban",
    };
    let end = when_text(lang, sanction.ends_at, now, clock);
    t_text(lang, key, &[("end", &end)])
}

/// The Fluent key of why the sanction was not lifted, or may not have been.
pub(super) fn lift_error(error: ModError) -> &'static str {
    match error {
        ModError::NotFound => "mod-lift-gone",
        ModError::OwnAccount => "mod-lift-own",
        error => error.change_key(),
    }
}

#[cfg(test)]
mod tests {
    use lambdaria_shared::moderation::ReportCategory;

    use super::*;
    use crate::chat_wait::tests::clock_from;

    const DAY: u64 = 24 * 60 * 60;

    /// What was done to Ana, by Lia, on the day the clock starts.
    fn entry(action: ModAction) -> HistoryEntry {
        HistoryEntry {
            id: 1,
            at: 0,
            action,
            actor: Some("Lia".to_string()),
            target: Some("Ana".to_string()),
            report_id: None,
            sanction: None,
        }
    }

    /// The same, with a sanction of 7 days.
    fn with_sanction(
        action: ModAction,
        kind: SanctionKind,
        lifted_at: Option<u64>,
    ) -> HistoryEntry {
        HistoryEntry {
            sanction: Some(SanctionView {
                id: 10,
                kind,
                rule: ReportCategory::Harassment,
                starts_at: 0,
                ends_at: 7 * DAY,
                lifted_at,
            }),
            ..entry(action)
        }
    }

    #[test]
    fn lift_shown_only_when_allowed() {
        use ModAction::*;
        let ban = |action| with_sanction(action, SanctionKind::Ban, None);
        assert!(may_lift(&ban(Sanctioned), 0));
        assert!(may_lift(&ban(Sanctioned), 7 * DAY - 1));
        assert!(!may_lift(&ban(Sanctioned), 7 * DAY), "it is over");
        let mute = with_sanction(Sanctioned, SanctionKind::ChatMute, None);
        assert!(may_lift(&mute, 0));
        let lifted = with_sanction(Sanctioned, SanctionKind::Ban, Some(DAY));
        assert!(!may_lift(&lifted, 2 * DAY));
        let mut gone = ban(Sanctioned);
        gone.target = None;
        assert!(!may_lift(&gone, 0), "a deleted account");
        assert!(!may_lift(&entry(Sanctioned), 0), "which one is not known");
        // Only the line that gave it, or two lines would offer the same.
        for action in [Lifted, AppealDecided, Viewed, Dismissed, NameReset] {
            assert!(!may_lift(&ban(action), 0), "{action:?}");
        }
    }

    #[test]
    fn every_action_has_a_true_text() {
        use ModAction::*;
        use SanctionKind::*;
        let texts = [
            (
                entry(Viewed),
                "abriu uma denúncia sobre Ana",
                "opened a report about Ana",
            ),
            (
                entry(Dismissed),
                "arquivou uma denúncia sobre Ana",
                "dismissed a report about Ana",
            ),
            (entry(NameReset), "trocou o nome de Ana", "reset Ana’s name"),
            (
                with_sanction(Sanctioned, ChatMute, None),
                "pausou a conversa de Ana",
                "paused Ana’s chat",
            ),
            (
                with_sanction(Sanctioned, Ban, None),
                "baniu Ana",
                "banned Ana",
            ),
            (entry(Sanctioned), "puniu Ana", "sanctioned Ana"),
            (
                with_sanction(Lifted, Ban, Some(0)),
                "retirou a punição de Ana",
                "lifted Ana’s sanction",
            ),
            (
                entry(ModeratorAdded),
                "adicionou Ana à moderação",
                "added Ana as moderator",
            ),
            (
                entry(ModeratorRemoved),
                "tirou Ana da moderação",
                "removed Ana as moderator",
            ),
            (
                with_sanction(AppealDecided, Ban, None),
                "manteve a decisão no recurso de Ana",
                "kept the decision on Ana’s appeal",
            ),
            (
                with_sanction(AppealDecided, Ban, Some(1)),
                "retirou a punição no recurso de Ana",
                "lifted the sanction on Ana’s appeal",
            ),
            // Lifted later, or nothing known: no side is taken.
            (
                with_sanction(AppealDecided, Ban, Some(2)),
                "decidiu o recurso de Ana",
                "decided Ana’s appeal",
            ),
            (
                entry(AppealDecided),
                "decidiu o recurso de Ana",
                "decided Ana’s appeal",
            ),
            (
                entry(Held),
                "guardou para as autoridades uma denúncia sobre Ana",
                "kept a report about Ana for the authorities",
            ),
            (
                entry(Released),
                "liberou a denúncia guardada sobre Ana",
                "released the kept report about Ana",
            ),
            (
                entry(MessageHidden),
                "escondeu uma mensagem de Ana",
                "hid a message from Ana",
            ),
        ];
        for (entry, pt, en) in &texts {
            assert_eq!(action_text(Lang::Pt, entry), *pt);
            assert_eq!(action_text(Lang::En, entry), *en);
        }
    }

    #[test]
    fn who_is_you_only_for_a_moderator() {
        let mut entry = entry(ModAction::Viewed);
        assert_eq!(who_text(Lang::En, &entry, Role::Owner), "Lia");
        assert_eq!(who_text(Lang::En, &entry, Role::Moderator), "You");
        assert_eq!(who_text(Lang::Pt, &entry, Role::Moderator), "Você");
        entry.actor = None;
        entry.target = None;
        assert_eq!(who_text(Lang::En, &entry, Role::Owner), "deleted account");
        assert_eq!(
            action_text(Lang::Pt, &entry),
            "abriu uma denúncia sobre conta excluída"
        );
    }

    #[test]
    fn a_sanction_says_when_it_ends_or_was_lifted() {
        let clock = clock_from((2026, 12, 20));
        let dates = |lang, entry: &HistoryEntry| dates_text(lang, entry, 0, &clock);
        assert_eq!(dates(Lang::En, &entry(ModAction::Viewed)), "Dec\u{a0}20");
        let ban = with_sanction(ModAction::Sanctioned, SanctionKind::Ban, None);
        assert_eq!(dates(Lang::En, &ban), "Dec\u{a0}20 · until Dec\u{a0}27");
        assert_eq!(dates(Lang::Pt, &ban), "20/12 · até 27/12");
        // An hour of the same day: the day alone would say nothing.
        let mut hour = ban.clone();
        hour.sanction.as_mut().unwrap().ends_at = 60 * 60;
        assert_eq!(
            dates(Lang::En, &hour),
            "Dec\u{a0}20 · until Dec\u{a0}20 · 1:00"
        );
        let lifted = with_sanction(ModAction::Sanctioned, SanctionKind::Ban, Some(DAY));
        assert_eq!(
            dates(Lang::En, &lifted),
            "Dec\u{a0}20 · lifted on Dec\u{a0}21"
        );
        // The line of the lift is of its own day only.
        let lift = with_sanction(ModAction::Lifted, SanctionKind::Ban, Some(0));
        assert_eq!(dates(Lang::En, &lift), "Dec\u{a0}20");
        assert_eq!(
            sanction_text(Lang::En, ban.sanction.as_ref().unwrap(), 0, &clock),
            "Banned until Dec\u{a0}27 · 0:00."
        );
    }
}
