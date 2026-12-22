//! The short notices after a mute, unmute, block, unblock or report (M2
//! Task 17), as in the approved reference `chat-ui.html` (`toast-*`) and
//! `accounts-extra.html` (`toast-unblocked`, `toast-muted-visit`): one notice
//! at the bottom middle, over the buttons, for 2.5 s. The texts never say
//! the other player's gender (the game does not know it).

use leptos::prelude::*;

use crate::i18n::{Lang, t, t_text};
use crate::ui::icon::Icon;
use crate::ui::parts::{Mark, Notice};

/// A notice to show.
// Book ch. 6 (enums): the notices about a player carry their name; the
// report's carry nothing. `key` matches on each one.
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
    /// The report got no answer, or was refused: "try again".
    ReportFailed,
}

/// How long a notice stays, as in the reference.
pub const TOAST_MS: u64 = 2_500;

impl Toast {
    /// The Fluent key of the text.
    pub fn key(&self) -> &'static str {
        match self {
            Toast::Muted(_) => "toast-muted",
            Toast::MutedVisit(_) => "toast-muted-visit",
            Toast::Unmuted(_) => "toast-unmuted",
            Toast::Blocked(_) => "toast-blocked",
            Toast::Unblocked(_) => "toast-unblocked",
            Toast::Reported => "toast-reported",
            Toast::ReportFailed => "toast-report-failed",
        }
    }

    fn icon(&self) -> Icon {
        match self {
            Toast::Muted(_) | Toast::MutedVisit(_) => Icon::Mute,
            Toast::Unmuted(_) => Icon::Sound,
            Toast::Blocked(_) => Icon::Block,
            Toast::Unblocked(_) | Toast::Reported => Icon::Check,
            Toast::ReportFailed => Icon::Warn,
        }
    }

    /// The text in `lang`, with the player's name where there is one.
    pub fn text(&self, lang: Lang) -> String {
        // Book ch. 6 (match with bindings): `|` joins the variants that
        // carry a name, and binds it once for all of them.
        match self {
            Toast::Muted(name)
            | Toast::MutedVisit(name)
            | Toast::Unmuted(name)
            | Toast::Blocked(name)
            | Toast::Unblocked(name) => t_text(lang, self.key(), &[("name", name)]),
            Toast::Reported | Toast::ReportFailed => t(lang, self.key()),
        }
    }
}

/// A notice on screen; `n` grows with each one, so the same text twice in
/// a row still restarts the timer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Shown {
    pub toast: Toast,
    pub n: u64,
}

/// Puts `toast` on screen in `slot`, replacing the one there.
pub fn show(slot: RwSignal<Option<Shown>>, toast: Toast) {
    let n = slot.with_untracked(|s| s.as_ref().map_or(0, |s| s.n + 1));
    slot.set(Some(Shown { toast, n }));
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
/// (or `stay_ms`, for the debug views that photograph it).
#[component]
pub fn ToastLine(
    lang: RwSignal<Lang>,
    shown: RwSignal<Option<Shown>>,
    stay_ms: u64,
) -> impl IntoView {
    // Book ch. 13 (closures): the timer's closure captures `n` by value,
    // so a timer of an older notice does not hide a newer one.
    Effect::new(move |_| {
        if let Some(n) = shown.with(|s| s.as_ref().map(|s| s.n)) {
            set_timeout(
                move || {
                    if shown.with_untracked(|s| s.as_ref().map(|s| s.n)) == Some(n) {
                        shown.set(None);
                    }
                },
                std::time::Duration::from_millis(stay_ms),
            );
        }
    });
    let drawn = Memo::new(move |before| kept(before, shown.get()));
    view! {
        <div class="toast safety" class:show=move || shown.with(Option::is_some) role="status"
            aria-live="polite">
            {move || {
                drawn.get().map(|Shown { toast, .. }| {
                    view! {
                        <Notice mark=Mark::Icon(toast.icon()) live=false>
                            {toast.text(lang.get())}
                        </Notice>
                    }
                })
            }}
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
            Toast::ReportFailed.text(Lang::Pt),
            "Não deu para enviar a denúncia. Tente de novo."
        );
    }
}
