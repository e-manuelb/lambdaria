//! The notice of a tab whose account opened the game somewhere else
//! (ADR 039): one account plays on one connection at a time, and the
//! newest wins. The tab does not reconnect by itself; "Play here" takes
//! the game back.
//!
//! No new look: the entry screen's card over the darkened plaza, its
//! logo and title, an information banner and its primary button
//! (`entry.rs`, styles in `styles/entry.css`).

use leptos::prelude::*;

use crate::i18n::{Lang, t};
use crate::ui::{Banner, Logo};

/// The notice's text and its button's, as Fluent keys.
pub const NOTICE_KEY: &str = "replaced-notice";
pub const PLAY_HERE_KEY: &str = "replaced-play-here";

/// The card over the game. `on_play_here` connects this tab again.
#[component]
pub fn ReplacedNotice(lang: RwSignal<Lang>, on_play_here: Callback<()>) -> impl IntoView {
    view! {
        <div class="entry" role="dialog" aria-modal="true" aria-labelledby="replaced-title">
            <div class="ecard">
                <div class="brand">
                    <Logo />
                    <h1 id="replaced-title">{move || t(lang.get(), "app-title")}</h1>
                </div>
                <Banner lang=lang key=NOTICE_KEY info=true />
                <button type="button" class="btn primary" on:click=move |_| on_play_here.run(())>
                    {move || t(lang.get(), PLAY_HERE_KEY)}
                </button>
            </div>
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
