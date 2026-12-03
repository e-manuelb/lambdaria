//! The Lambdaria browser client, compiled to WebAssembly by Trunk.

// Book ch. 7 (modules): each `mod` line loads `src/<name>.rs`.
mod app;
mod i18n;
mod input;
mod net;
mod render;
mod scene;
mod world;

fn main() {
    // Replaces the empty `<body>` of `index.html` with the app.
    leptos::mount::mount_to_body(app::App);
}
