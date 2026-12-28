//! The texts of the project panel, from `locales/<lang>/project.ftl`, the same
//! way as the moderation panel's (`panel.rs` beside this file). Only
//! `build.rs`, `incidents.rs`, `ui/build.rs`, `ui/workshop.rs`,
//! `ui/incidents.rs` and `ui/ide/workshop.rs` read these: a screen of the game
//! that asked for one would show its bare key.
//!
//! [`t`] and [`t_args`] look for a key here first and then among the few texts
//! of the main file that the panel shows too. The crate's `build.rs` lists
//! those: the panel's program has no other.

use super::{Arg, Lang, Table, translate};

/// The texts, as `build.rs` wrote them.
pub(super) const PT_TEXTS: &str = include_str!(concat!(env!("OUT_DIR"), "/project-pt.txt"));
pub(super) const EN_TEXTS: &str = include_str!(concat!(env!("OUT_DIR"), "/project-en.txt"));

static PROJECT: Table = Table::new(PT_TEXTS, EN_TEXTS);

/// The texts of the main file that the panel shows too, as `build.rs` picked
/// them.
pub(super) const SHARED_PT: &str = include_str!(concat!(env!("OUT_DIR"), "/project-shared-pt.txt"));
pub(super) const SHARED_EN: &str = include_str!(concat!(env!("OUT_DIR"), "/project-shared-en.txt"));

static SHARED: Table = Table::new(SHARED_PT, SHARED_EN);

/// The files themselves, for the tests of `i18n.rs`.
#[cfg(test)]
pub(super) const PT_SOURCE: &str = include_str!("../../locales/pt/project.ftl");
#[cfg(test)]
pub(super) const EN_SOURCE: &str = include_str!("../../locales/en/project.ftl");

/// Every key of the panel's own. A test checks each one exists in both files.
#[cfg(test)]
pub(super) const KEYS: &[&str] = &[
    "build-tab-project",
    "build-tab-workshop",
    "build-tab-oncall",
    "build-track",
    "build-intro",
    "build-step-create",
    "build-step-create-hint",
    "build-create-button",
    "build-step-link",
    "build-link-label",
    "build-link-placeholder",
    "build-link-button",
    "build-linking",
    "build-refused-bad-url",
    "build-refused-not-found",
    "build-refused-private",
    "build-refused-not-yours",
    "build-refused-wrong-template",
    "build-refused-already-linked",
    "build-refused-no-project",
    "build-dormant",
    "build-dormant-only",
    "build-open-workshop",
    "build-branch",
    "build-linked-on",
    "build-stages-title",
    "build-stages-count",
    "build-stage-n",
    "build-stage-passed",
    "build-stage-failed",
    "build-stage-not-checked",
    "build-stage-waiting",
    "build-stage-follows",
    "build-stage-waiting-hint",
    "build-next-title",
    "build-open-guide",
    "build-check-button",
    "build-checking",
    "build-last-check",
    "build-xp",
    "build-too-soon",
    "build-busy",
    "build-relink",
    "build-relink-button",
    "build-show-repo",
    "build-show-repo-off",
    "build-show-repo-on",
    "build-unlink-title",
    "build-unlink-body",
    "build-unlink-loss",
    "build-cancel",
    "build-complete-title",
    "build-complete-body",
    "workshop-intro",
    "workshop-local-note",
    "workshop-exercises",
    "workshop-count",
    "workshop-exercise-n",
    "workshop-done",
    "workshop-open",
    "workshop-empty",
    "workshop-download-title",
    "workshop-download-body",
    "workshop-download-mobile",
    "workshop-download",
    "workshop-not-now",
    "workshop-downloading",
    "workshop-progress",
    "workshop-download-failed-title",
    "workshop-download-failed-body",
    "workshop-retry",
    "workshop-ide-title",
    "workshop-statement",
    "workshop-editor-keys",
    "workshop-mark-done",
    "workshop-mark-hint",
    "workshop-running",
    "workshop-run-idle",
    "workshop-run-pass",
    "workshop-run-fail",
    "workshop-run-error",
    "workshop-run-timeout",
    "workshop-marked-toast",
    "workshop-mark-not-kept",
    "oncall-intro",
    "oncall-no-project",
    "oncall-go-project",
    "oncall-give-me",
    "oncall-how-title",
    "oncall-how-1",
    "oncall-how-2",
    "oncall-how-3",
    "oncall-needs",
    "oncall-state-closed",
    "oncall-state-open",
    "oncall-state-offered",
    "oncall-state-locked",
    "oncall-open-issue",
    "oncall-view-issue",
    "oncall-empty",
    "oncall-none-left",
    "oncall-no-catalog",
    "oncall-stale",
];

/// The text of `key`, still with its braces.
pub(super) fn message(lang: Lang, key: &str) -> Option<&'static str> {
    PROJECT.find(lang, key).or_else(|| SHARED.find(lang, key))
}

/// Makes the functions of `i18n.rs` read these texts, for the code the panel
/// shares with the page. Called before anything is drawn.
pub fn use_texts() {
    super::TEXTS.set(message);
}

/// Translates `key` with no arguments.
pub fn t(lang: Lang, key: &str) -> String {
    t_args(lang, key, &[])
}

/// Translates `key`, filling in numbers and texts together.
pub fn t_args(lang: Lang, key: &str, args: &[(&str, Arg)]) -> String {
    translate(message, lang, key, args)
}
