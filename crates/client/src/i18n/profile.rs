//! The texts of the profile, from `locales/<lang>/profile.ftl`, the same way as
//! the project panel's (`project.rs` beside this file). Only the files of
//! `ui/profile` read these: a screen of the game that asked for one would show
//! its bare key.
//!
//! [`t`] and the others look for a key here first and then among the few texts
//! of the main file that the profile shows too. The crate's `build.rs` lists
//! those: the profile's program has no other.

use super::{Arg, Lang, Table, translate};

/// The texts, as `build.rs` wrote them.
pub(super) const PT_TEXTS: &str = include_str!(concat!(env!("OUT_DIR"), "/profile-pt.txt"));
pub(super) const EN_TEXTS: &str = include_str!(concat!(env!("OUT_DIR"), "/profile-en.txt"));

static PROFILE: Table = Table::new(PT_TEXTS, EN_TEXTS);

/// The texts of the main file that the profile shows too, as `build.rs` picked
/// them.
pub(super) const SHARED_PT: &str = include_str!(concat!(env!("OUT_DIR"), "/profile-shared-pt.txt"));
pub(super) const SHARED_EN: &str = include_str!(concat!(env!("OUT_DIR"), "/profile-shared-en.txt"));

static SHARED: Table = Table::new(SHARED_PT, SHARED_EN);

/// The files themselves, for the tests of `i18n.rs`.
#[cfg(test)]
pub(super) const PT_SOURCE: &str = include_str!("../../locales/pt/profile.ftl");
#[cfg(test)]
pub(super) const EN_SOURCE: &str = include_str!("../../locales/en/profile.ftl");

/// Every key of the profile's own. A test checks each one exists in both files.
#[cfg(test)]
pub(super) const KEYS: &[&str] = &[
    "account-via-github",
    "account-export-hint",
    "account-undo-mute",
    "account-undo-mute-name",
    "account-undo-block",
    "account-sign-out",
    "profile-tab-you",
    "profile-tab-look",
    "profile-tab-safety",
    "profile-tab-data",
    "profile-path",
    "profile-path-line",
    "profile-path-failed",
    "profile-muted",
    "profile-muted-empty",
    "profile-blocked",
    "profile-blocked-empty",
    "profile-blocked-note",
    "theme-title",
    "theme-auto",
    "theme-light",
    "theme-night",
    "theme-hint",
    "theme-not-kept",
    "account-error-list",
    "account-error-unmute",
    "account-error-unblock",
    "account-error-sign-out",
    "mod-open",
    "my-reports-open",
    "my-reports-title",
    "my-reports-new",
    "my-reports-back",
    "my-reports-intro",
    "my-reports-item",
    "my-reports-new-mark",
    "my-reports-state-open",
    "my-reports-state-acted",
    "my-reports-state-not-acted",
    "my-reports-empty",
    "my-reports-failed",
    "my-reports-banned",
    "look-save",
    "look-saving",
    "look-unsaved",
    "look-saved",
    "look-error-wait",
    "look-error-network",
    "look-error-generic",
];

/// The text of `key`, still with its braces.
pub(super) fn message(lang: Lang, key: &str) -> Option<&'static str> {
    PROFILE.find(lang, key).or_else(|| SHARED.find(lang, key))
}

/// Makes the functions of `i18n.rs` read these texts, for the code the profile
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

/// Translates `key`, filling in numbers (`{ $n }`).
pub fn t_with(lang: Lang, key: &str, args: &[(&str, i64)]) -> String {
    let args: Vec<(&str, Arg)> = args.iter().map(|(name, n)| (*name, Arg::Num(*n))).collect();
    t_args(lang, key, &args)
}

/// Translates `key`, filling in texts (`{ $name }`).
pub fn t_text(lang: Lang, key: &str, args: &[(&str, &str)]) -> String {
    let args: Vec<(&str, Arg)> = args
        .iter()
        .map(|(name, text)| (*name, Arg::Text(text)))
        .collect();
    t_args(lang, key, &args)
}
