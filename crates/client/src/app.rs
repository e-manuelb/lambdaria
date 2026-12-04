//! The root component: the game canvas filling the window, with the title
//! and the connection status on top of it, and the minimap in the corner.

use leptos::html::Canvas;
use leptos::prelude::*;

use lambdaria_shared::protocol::RoomKind;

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

/// The Fluent key of the minimap's title in each room.
pub fn minimap_title(room: RoomKind) -> &'static str {
    match room {
        RoomKind::Plaza => "minimap-plaza",
        RoomKind::StudyRoom => "minimap-study-room",
    }
}

/// The minimap's button label: what a tap does next.
pub fn minimap_label(collapsed: bool) -> &'static str {
    if collapsed {
        "minimap-show"
    } else {
        "minimap-hide"
    }
}

/// The minimap in the top-right corner (HUD sheet, M1.5 Task 3): the whole
/// panel is a button; a tap collapses it to a 44 px button with a map icon,
/// and back. The scene paints the canvas (`scene.rs`).
#[component]
fn Minimap(lang: Lang, room: ReadSignal<RoomKind>, canvas: NodeRef<Canvas>) -> impl IntoView {
    let (collapsed, set_collapsed) = signal(false);
    view! {
        <button
            class="mini"
            type="button"
            class:collapsed=move || collapsed.get()
            aria-expanded=move || (!collapsed.get()).to_string()
            aria-label=move || t(lang, minimap_label(collapsed.get()))
            // Book ch. 13 (closures): `update` takes a closure that changes
            // the value in place.
            on:click=move |_| set_collapsed.update(|c| *c = !*c)
        >
            <canvas node_ref=canvas></canvas>
            <span class="mt">{move || t(lang, minimap_title(room.get()))}</span>
            // Two stacked diamonds and a coral dot: the collapsed icon.
            <svg class="mi" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"
                stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                <path d="M12 4.5 21 9.5 12 14.5 3 9.5Z"></path>
                <path d="M3 14l9 5 9-5"></path>
                <circle cx="12" cy="9.5" r="1.7" fill="#ff5a4f" stroke="none"></circle>
            </svg>
        </button>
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

    let (room, set_room) = signal(RoomKind::Plaza);

    let canvas = NodeRef::<Canvas>::new();
    let minimap = NodeRef::<Canvas>::new();
    // Runs once the `<canvas>` exists in the page: start the scene, then
    // connect, handing every room message to the scene and the connection
    // back to the scene for your moves.
    Effect::new(move |_| {
        if let (Some(canvas), Some(minimap)) = (canvas.get(), minimap.get()) {
            let scene = scene::start(canvas, minimap, set_room);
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
            <canvas class="game" node_ref=canvas></canvas>
            <header>
                <h1>{t(lang, "app-title")}</h1>
                // Book ch. 13 (closures): passing a closure instead of a value
                // makes this text update whenever `status` changes.
                <p class="status" role="status">{move || status_text(lang, &status.get())}</p>
            </header>
            <Minimap lang=lang room=room canvas=minimap />
        </main>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn minimap_texts_in_both_languages() {
        assert_eq!(t(Lang::Pt, minimap_title(RoomKind::Plaza)), "Praça Lambda");
        assert_eq!(
            t(Lang::En, minimap_title(RoomKind::StudyRoom)),
            "Rust Academy"
        );
        assert_eq!(t(Lang::Pt, minimap_label(false)), "Esconder mapa");
        assert_eq!(t(Lang::En, minimap_label(true)), "Show map");
    }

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
