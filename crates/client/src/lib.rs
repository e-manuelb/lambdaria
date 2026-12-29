//! The Lambdaria browser client. It is a library, as four programs are made
//! of it: `main.rs`, the page, and three that the page downloads only when
//! somebody opens them: `bin/moderation.rs`, the moderation panel,
//! `bin/project.rs`, the project panel with the workshop, and
//! `bin/profile.rs`, the profile with the appearance editor.

// Each view is one type that holds the types of everything inside it, and the
// workshop's is deeper than the 128 levels the compiler follows by default.
#![recursion_limit = "256"]

// Book ch. 7 (modules): each `mod` line loads `src/<name>.rs`. They are
// private: a program only needs the functions below, and the compiler goes on
// pointing at whatever nothing uses.
mod api;
mod app;
mod appeal;
mod arena;
mod build;
mod build_profile;
mod chat_log;
mod chat_wait;
mod content;
mod crossing;
// Only the tests read the style sheets.
#[cfg(test)]
mod css;
// Screenshot and review views, only in debug builds (`trunk serve`).
#[cfg(debug_assertions)]
mod debug;
mod door;
mod envelope;
mod file_door;
mod hud;
mod i18n;
mod incidents;
mod input;
mod look_edit;
mod look_watch;
mod masters;
mod mod_common;
mod moderation;
mod my_reports;
mod net;
mod over;
mod page_talk;
mod panel;
mod panel_door;
mod panel_link;
mod panel_load;
mod policy;
mod profile;
mod profile_door;
mod profile_link;
mod project;
mod project_door;
mod project_link;
mod question_report;
mod receipts;
mod render;
mod safety;
mod sanction;
mod scene;
mod sorting;
mod start;
mod storage;
mod study;
mod theme;
mod typing;
mod ui;
mod visited;
mod workshop;
mod world;

pub use panel::{open_panel, tell_panel};
pub use profile::{open_profile, tell_profile};
pub use project::{open_project, tell_project};

/// Puts the game on the page.
pub fn open_game() {
    i18n::use_main_texts();
    ui::parts::set_id_prefix(ui::parts::PAGE_IDS);
    // Before anything is drawn, so no screen starts in the other theme.
    theme::show(theme::theme_for(
        theme::saved_choice(),
        scene::page_is_night(),
    ));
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
        // `?uiSheet` (debug/ui_sheet.rs): the interface's parts and icons.
        if debug::ui_sheet::asked(&query) {
            leptos::mount::mount_to_body(debug::ui_sheet::UiSheet);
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
