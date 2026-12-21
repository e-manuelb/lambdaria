//! The Lambdaria browser client, compiled to WebAssembly by Trunk.

// Book ch. 7 (modules): each `mod` line loads `src/<name>.rs`.
mod api;
mod app;
mod arena;
mod build;
mod chat_log;
mod content;
mod crossing;
// Screenshot and review views, only in debug builds (`trunk serve`).
#[cfg(debug_assertions)]
mod debug;
mod door;
mod hud;
mod i18n;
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
mod world;

fn main() {
    // Replaces the empty `<body>` of `index.html` with the app.
    leptos::mount::mount_to_body(app::App);
}
