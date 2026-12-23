//! The notice of a tab whose account opened the game somewhere else
//! (ADR 039): one account plays on one connection at a time, and the
//! newest wins. The tab does not reconnect by itself; "Play here" takes
//! the game back.
//!
//! A panel over the darkened game, with the place's name as its title
//! (styles in `styles/hud.css`).

use leptos::prelude::*;

use crate::i18n::{Lang, t};
use crate::ui::icon::{Glyph, Icon};
use crate::ui::parts::{Button, ButtonKind, Panel};

/// The notice's text and its button's, as Fluent keys.
pub const NOTICE_KEY: &str = "replaced-notice";
pub const PLAY_HERE_KEY: &str = "replaced-play-here";

/// The panel over the game. `place` is where you were, or empty when the
/// tab lost the game before it knew. `on_play_here` connects this tab again.
#[component]
pub fn ReplacedNotice(
    lang: RwSignal<Lang>,
    place: Signal<String>,
    on_play_here: Callback<()>,
) -> impl IntoView {
    let title = move || match place.get() {
        // Book ch. 6 (match guards): the arm only counts when the `if` holds.
        place if place.is_empty() => t(lang.get(), "app-title"),
        place => place,
    };
    view! {
        <div class="cover" role="dialog" aria-modal="true" aria-labelledby="replaced-title">
            <Panel>
                <div class="ui-head">
                    <Glyph icon=Icon::Warn />
                    <h1 class="ui-title" id="replaced-title">{title}</h1>
                </div>
                <p role="status">{move || t(lang.get(), NOTICE_KEY)}</p>
                <Button kind=ButtonKind::Main icon=Icon::Play on_press=on_play_here
                    label=Signal::derive(move || t(lang.get(), PLAY_HERE_KEY)) />
            </Panel>
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn texts_in_both_languages() {
        assert_eq!(
            t(Lang::Pt, NOTICE_KEY),
            "Você entrou em outra janela ou dispositivo. Esta foi desconectada."
        );
        assert_eq!(t(Lang::Pt, PLAY_HERE_KEY), "Jogar aqui");
        assert_eq!(
            t(Lang::En, NOTICE_KEY),
            "You signed in from another window or device. This one was disconnected."
        );
        assert_eq!(t(Lang::En, PLAY_HERE_KEY), "Play here");
    }
}
