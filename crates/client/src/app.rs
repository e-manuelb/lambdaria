//! The root component: the game canvas filling the window, with the title
//! and the connection status on top of it.

use leptos::html::Canvas;
use leptos::prelude::*;

use crate::i18n::{Lang, lang_from_tag, t, t_with};
use crate::net::{self, ConnStatus};
use crate::scene;

/// Text for each connection status, in the player's language.
pub fn status_text(lang: Lang, status: &ConnStatus) -> String {
    // Book ch. 6 (match): one arm per status; a new status will not compile
    // until it gets a text here.
    match status {
        ConnStatus::Connecting => t(lang, "status-connecting"),
        ConnStatus::Connected { protocol } => t_with(
            lang,
            "status-connected",
            &[("protocol", i64::from(*protocol))],
        ),
        ConnStatus::Disconnected => t(lang, "status-disconnected"),
        ConnStatus::MustReload => t(lang, "status-must-reload"),
    }
}

/// The browser's preferred language, falling back to English.
fn browser_lang() -> Lang {
    let tag = window().navigator().language().unwrap_or_default();
    lang_from_tag(&tag)
}

#[component]
pub fn App() -> impl IntoView {
    let lang = browser_lang();
    if let Some(html) = document().document_element() {
        let _ = html.set_attribute("lang", lang.tag());
    }
    document().set_title(&t(lang, "app-title"));

    // A signal is a value the UI reacts to: writing it re-renders only the
    // parts that read it, here the status line.
    let (status, set_status) = signal(ConnStatus::Connecting);

    let canvas = NodeRef::<Canvas>::new();
    // Runs once the `<canvas>` exists in the page: start the scene, then
    // connect, handing every room message to the scene and the connection
    // back to the scene for your moves.
    Effect::new(move |_| {
        if let Some(canvas) = canvas.get() {
            let scene = scene::start(canvas);
            let to_scene = scene.clone();
            let link = net::connect(set_status, move |msg| {
                if let Some(scene) = &to_scene {
                    scene.on_server_msg(msg);
                }
            });
            // The scene sends your clicks and key steps on this link.
            if let Some(scene) = &scene {
                scene.set_link(link);
            }
        }
    });

    view! {
        <main>
            <canvas node_ref=canvas></canvas>
            <header>
                <h1>{t(lang, "app-title")}</h1>
                // Book ch. 13 (closures): passing a closure instead of a value
                // makes this text update whenever `status` changes.
                <p class="status" role="status">{move || status_text(lang, &status.get())}</p>
            </header>
        </main>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn status_texts_in_portuguese() {
        let lang = Lang::Pt;
        assert_eq!(status_text(lang, &ConnStatus::Connecting), "Conectando…");
        assert_eq!(
            status_text(lang, &ConnStatus::Connected { protocol: 1 }),
            "Conectado (protocolo 1)"
        );
        assert_eq!(
            status_text(lang, &ConnStatus::Disconnected),
            "Sem conexão. Tentando de novo…"
        );
        assert_eq!(
            status_text(lang, &ConnStatus::MustReload),
            "O jogo foi atualizado. Recarregue a página."
        );
    }
}
