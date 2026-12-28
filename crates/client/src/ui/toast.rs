//! The short notices after a mute, unmute, block, unblock or report (M2
//! Task 17), as in the approved reference `chat-ui.html` (`toast-*`) and
//! `accounts-extra.html` (`toast-unblocked`, `toast-muted-visit`): one notice
//! at the bottom middle, over the buttons, for 2.5 s. The texts never say
//! the other player's gender (the game does not know it).

use leptos::prelude::*;

use crate::i18n::{Lang, t, t_text};
use crate::panel_link::PanelNotice;
use crate::ui::icon::Icon;
use crate::ui::parts::{Mark, Notice};

/// A notice to show.
// Book ch. 6 (enums): the notices about a player carry their name; the
// report's carry nothing. `text` matches on each one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Toast {
    /// "You muted Gabi and no longer see their messages."
    Muted(String),
    /// A guest's mute, for this visit only.
    MutedVisit(String),
    Unmuted(String),
    Blocked(String),
    Unblocked(String),
    /// "Report sent. Thank you!"
    Reported,
    /// The report of a question arrived, and the question is no longer on
    /// the screen to say so under it.
    QuestionReported,
    /// The report got no answer, or was refused: "try again".
    ReportFailed,
    /// The report was stored, but the mute that came with it was not.
    ReportedNotMuted(String),
    /// The player's own appeal was accepted: the mute or the ban is over.
    SanctionLifted,
    /// How something went in the moderation panel.
    Moderation(PanelNotice),
    /// What the server refused about a group, or that the group is gone.
    /// Written in both languages when it happens, with the names of then.
    Group {
        pt: String,
        en: String,
    },
}

/// How long a notice stays, as in the reference.
pub const TOAST_MS: u64 = 2_500;

/// The least time a moderation or a group notice stays: its texts are two
/// sentences.
const MODERATION_MS: u64 = 6_000;

impl Toast {
    fn icon(&self) -> Icon {
        match self {
            Toast::Muted(_) | Toast::MutedVisit(_) => Icon::Mute,
            Toast::Unmuted(_) => Icon::Sound,
            Toast::Blocked(_) => Icon::Block,
            Toast::Unblocked(_)
            | Toast::Reported
            | Toast::QuestionReported
            | Toast::SanctionLifted => Icon::Check,
            Toast::ReportFailed | Toast::ReportedNotMuted(_) | Toast::Group { .. } => Icon::Warn,
            Toast::Moderation(notice) if notice.done => Icon::Check,
            Toast::Moderation(_) => Icon::Info,
        }
    }

    /// How long it stays, where most stay `usual`.
    fn stay_ms(&self, usual: u64) -> u64 {
        match self {
            Toast::Moderation(_) | Toast::SanctionLifted | Toast::Group { .. } => {
                usual.max(MODERATION_MS)
            }
            _ => usual,
        }
    }

    /// The text in `lang`, with the player's name where there is one.
    pub fn text(&self, lang: Lang) -> String {
        // Book ch. 6 (match): each arm gives the Fluent key and the name; the
        // notices that come as finished texts return at once.
        let (key, name) = match self {
            Toast::Moderation(notice) => return notice.text(lang).to_string(),
            Toast::Group { pt, en } => {
                return match lang {
                    Lang::Pt => pt.clone(),
                    Lang::En => en.clone(),
                };
            }
            Toast::Muted(name) => ("toast-muted", Some(name)),
            Toast::MutedVisit(name) => ("toast-muted-visit", Some(name)),
            Toast::Unmuted(name) => ("toast-unmuted", Some(name)),
            Toast::Blocked(name) => ("toast-blocked", Some(name)),
            Toast::Unblocked(name) => ("toast-unblocked", Some(name)),
            Toast::ReportedNotMuted(name) => ("toast-reported-not-muted", Some(name)),
            Toast::Reported => ("toast-reported", None),
            Toast::QuestionReported => ("question-sent", None),
            Toast::ReportFailed => ("toast-report-failed", None),
            Toast::SanctionLifted => ("sanction-lifted", None),
        };
        match name {
            Some(name) => t_text(lang, key, &[("name", name)]),
            None => t(lang, key),
        }
    }
}

/// A notice and its number, which no other notice has: the same text again
/// is still a new notice, with its own time on screen, and is read aloud
/// again.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Shown {
    pub toast: Toast,
    pub n: u64,
}

/// The notice on screen, if any, and how many came before the next one.
#[derive(Debug, Default)]
pub struct Toasts {
    now: Option<Shown>,
    // Counted here and not in `now`: the count must outlive the notice.
    count: u64,
}

impl Toasts {
    /// Puts `toast` on screen, replacing the one there.
    pub fn show(&mut self, toast: Toast) {
        let n = self.count;
        self.count += 1;
        self.now = Some(Shown { toast, n });
    }

    /// Takes the notice off the screen.
    pub fn hide(&mut self) {
        self.now = None;
    }

    /// The number of the notice on screen.
    fn number(&self) -> Option<u64> {
        self.now.as_ref().map(|s| s.n)
    }
}

/// What a notice line draws: the notice that shows `now` or, once it is
/// gone, the one from `before`, so its text is still there while the line
/// fades out (`.toast` in `styles/hud.css`, which then hides it from screen
/// readers too). For a `Memo`, which gives its last value as `before`.
pub fn kept<T: Clone>(before: Option<&Option<T>>, now: Option<T>) -> Option<T> {
    // Book ch. 6 and 13 (`Option`, closures): `or_else` runs its closure
    // only when there is no notice now.
    now.or_else(|| before.cloned().flatten())
}

/// The notice line. It hides itself [`TOAST_MS`] after each new notice
/// (or `stay_ms`, for the debug views that photograph it); a moderation
/// notice stays longer.
#[component]
pub fn ToastLine(lang: RwSignal<Lang>, toasts: RwSignal<Toasts>, stay_ms: u64) -> impl IntoView {
    // Book ch. 13 (closures): the timer's closure captures `n` by value,
    // so a timer of an older notice does not hide a newer one.
    Effect::new(move |_| {
        let shown = toasts.with(|t| t.now.as_ref().map(|s| (s.n, s.toast.stay_ms(stay_ms))));
        if let Some((n, stay_ms)) = shown {
            set_timeout(
                move || {
                    if toasts.with_untracked(Toasts::number) == Some(n) {
                        toasts.update(Toasts::hide);
                    }
                },
                std::time::Duration::from_millis(stay_ms),
            );
        }
    });
    let drawn = Memo::new(move |before| kept(before, toasts.with(|t| t.now.clone())));
    view! {
        <div class="toast safety" class:show=move || toasts.with(|t| t.now.is_some()) role="status"
            aria-live="polite">
            // A screen reader speaks when the page changes. Another number
            // is another key, so `For` puts in a new element even when the
            // text is the same; a plain closure would leave the old one.
            <For each=move || drawn.get() key=|s| s.n let(Shown { toast, .. })>
                <Notice mark=Mark::Icon(toast.icon()) live=false>
                    {move || toast.text(lang.get())}
                </Notice>
            </For>
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_notice_keeps_its_text_while_it_fades() {
        // The value a memo of `kept` goes through as the notice comes and
        // goes: only a new one replaces the text.
        assert_eq!(kept(None::<&Option<u8>>, None), None);
        assert_eq!(kept(Some(&None), Some(1)), Some(1));
        assert_eq!(kept(Some(&Some(1)), None), Some(1));
        assert_eq!(kept(Some(&Some(1)), Some(2)), Some(2));
    }

    #[test]
    fn the_same_notice_again_is_a_new_one() {
        let mut toasts = Toasts::default();
        toasts.show(Toast::Reported);
        let first = kept(None, toasts.now.clone());
        // Gone, but its text fades out: nothing to read again.
        toasts.hide();
        let gone = kept(Some(&first), toasts.now.clone());
        assert_eq!(gone, first);
        // The same one after that, and once more while it shows.
        toasts.show(Toast::Reported);
        let second = kept(Some(&gone), toasts.now.clone());
        assert_ne!(second, first);
        toasts.show(Toast::Reported);
        let third = kept(Some(&second), toasts.now.clone());
        assert_ne!(third, second);
        assert_ne!(third, first);
    }

    #[test]
    fn a_moderation_notice_stays_long_enough_to_read() {
        let notice = |done| PanelNotice {
            done,
            pt: "A fila foi atualizada.".to_string(),
            en: "The queue was updated.".to_string(),
        };
        let decided = Toast::Moderation(notice(false));
        assert_eq!(decided.stay_ms(TOAST_MS), 6_000);
        assert_eq!(decided.stay_ms(60_000), 60_000, "a debug view");
        assert_eq!(Toast::Reported.stay_ms(TOAST_MS), TOAST_MS);
        // The panel's own texts and marks are tested in `moderation.rs`.
        assert_eq!(decided.text(Lang::En), "The queue was updated.");
        assert_eq!(decided.text(Lang::Pt), "A fila foi atualizada.");
        assert_eq!(decided.icon(), Icon::Info);
        assert_eq!(Toast::Moderation(notice(true)).icon(), Icon::Check);
        // An accepted appeal is as long to read, wherever the player is.
        assert_eq!(Toast::SanctionLifted.stay_ms(TOAST_MS), 6_000);
        assert_eq!(
            Toast::SanctionLifted.text(Lang::En),
            "Your sanction was lifted."
        );
    }

    #[test]
    fn a_group_notice_follows_the_language_and_stays() {
        let refused = Toast::Group {
            pt: "Não é a sua vez.".to_string(),
            en: "It is not your turn.".to_string(),
        };
        assert_eq!(refused.text(Lang::Pt), "Não é a sua vez.");
        assert_eq!(refused.text(Lang::En), "It is not your turn.");
        assert_eq!(refused.icon(), Icon::Warn);
        assert_eq!(refused.stay_ms(TOAST_MS), 6_000);
    }

    #[test]
    fn toast_texts_in_both_languages() {
        let gabi = || "Gabi".to_string();
        assert_eq!(
            Toast::Muted(gabi()).text(Lang::Pt),
            "Você silenciou Gabi e não vê mais as mensagens."
        );
        assert_eq!(Toast::Unmuted(gabi()).text(Lang::En), "You unmuted Gabi.");
        assert_eq!(Toast::Blocked(gabi()).text(Lang::Pt), "Você bloqueou Gabi.");
        assert_eq!(
            Toast::Unblocked(gabi()).text(Lang::En),
            "You unblocked Gabi."
        );
        assert_eq!(
            Toast::MutedVisit(gabi()).text(Lang::Pt),
            "Você silenciou Gabi até sair do jogo."
        );
        assert_eq!(Toast::Reported.text(Lang::En), "Report sent. Thank you!");
        assert_eq!(
            Toast::QuestionReported.text(Lang::Pt),
            "Aviso enviado. Obrigado."
        );
        assert_eq!(
            Toast::ReportFailed.text(Lang::Pt),
            "Não deu para enviar a denúncia. Tente de novo."
        );
        assert_eq!(
            Toast::ReportedNotMuted(gabi()).text(Lang::Pt),
            "Denúncia enviada, mas não deu para silenciar Gabi."
        );
        assert_eq!(
            Toast::ReportedNotMuted(gabi()).text(Lang::En),
            "Report sent, but Gabi could not be muted."
        );
    }
}
