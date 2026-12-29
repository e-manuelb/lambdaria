//! The texts of the windows of a group, from `locales/<lang>/group.ftl`, the
//! same way as the project panel's (`project.rs` beside this file). Only
//! `ui/group/windows.rs` reads these: a screen of the game that asked for one
//! would show its bare key.
//!
//! [`t`] and [`t_args`] look for a key here first and then among the few texts
//! of the main file that the panel shows too. The crate's `build.rs` lists
//! those: the panel's program has no other.

use super::{Arg, Lang, Table, translate};

/// The texts, as `build.rs` wrote them.
pub(super) const PT_TEXTS: &str = include_str!(concat!(env!("OUT_DIR"), "/group-pt.txt"));
pub(super) const EN_TEXTS: &str = include_str!(concat!(env!("OUT_DIR"), "/group-en.txt"));

static GROUP: Table = Table::new(PT_TEXTS, EN_TEXTS);

/// The texts of the main file that the panel shows too, as `build.rs` picked
/// them.
pub(super) const SHARED_PT: &str = include_str!(concat!(env!("OUT_DIR"), "/group-shared-pt.txt"));
pub(super) const SHARED_EN: &str = include_str!(concat!(env!("OUT_DIR"), "/group-shared-en.txt"));

static SHARED: Table = Table::new(SHARED_PT, SHARED_EN);

/// The files themselves, for the tests of `i18n.rs`.
#[cfg(test)]
pub(super) const PT_SOURCE: &str = include_str!("../../locales/pt/group.ftl");
#[cfg(test)]
pub(super) const EN_SOURCE: &str = include_str!("../../locales/en/group.ftl");

/// Every key of the panel's own. A test checks each one exists in both files.
#[cfg(test)]
pub(super) const KEYS: &[&str] = &[
    "group-state-open",
    "group-state-full",
    "group-state-fighting",
    "group-signs-hint",
    "group-against",
    "group-leads",
    "group-join",
    "group-full-note",
    "group-fighting-note",
    "group-title",
    "group-tag-leader",
    "group-tag-you",
    "group-free",
    "group-waiting-second",
    "group-waiting-leader",
    "group-you-start",
    "group-start",
    "group-leave",
    "group-remove",
    "group-remove-aria",
    "group-remove-title",
    "group-remove-note",
    "group-new-leader",
    "group-new-leader-you",
    "group-rules-title",
    "group-rule-health",
    "group-rule-turns",
    "group-rule-helps",
    "group-rule-coffee",
    "group-rule-boss",
    "group-rule-victory",
];

/// The text of `key`, still with its braces.
pub(super) fn message(lang: Lang, key: &str) -> Option<&'static str> {
    GROUP.find(lang, key).or_else(|| SHARED.find(lang, key))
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
