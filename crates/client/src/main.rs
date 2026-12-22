//! The Lambdaria browser client, compiled to WebAssembly by Trunk.

// Book ch. 7 (modules): each `mod` line loads `src/<name>.rs`.
mod api;
mod app;
mod arena;
mod build;
mod build_profile;
mod chat_log;
mod content;
mod crossing;
// Screenshot and review views, only in debug builds (`trunk serve`).
#[cfg(debug_assertions)]
mod debug;
mod door;
mod hud;
mod i18n;
mod incidents;
mod input;
mod masters;
mod net;
mod receipts;
mod render;
mod safety;
mod scene;
mod storage;
mod study;
mod typing;
mod ui;
mod visited;
// Until the workshop panel (M4.5 Task 17) calls it, only the debug
// `?workshop` hook uses the runner, so release builds would warn.
#[cfg_attr(not(debug_assertions), allow(dead_code))]
mod workshop;
mod world;

fn main() {
    // `?insigniaSheet` (debug.rs): every insignia on one page, not the game.
    #[cfg(debug_assertions)]
    {
        let query = web_sys::window()
            .and_then(|w| w.location().search().ok())
            .unwrap_or_default();
        if debug::insignia_sheet_asked(&query) {
            leptos::mount::mount_to_body(debug::InsigniaSheet);
            return;
        }
        // `?workshop` (debug.rs): an empty page with a hook to run Python.
        if debug::workshop_asked(&query) {
            debug::install_workshop_hook();
            return;
        }
    }
    // Replaces the empty `<body>` of `index.html` with the app.
    leptos::mount::mount_to_body(app::App);
}
