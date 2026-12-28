//! The texts of the moderation panel, from `locales/<lang>/panel.ftl`. Only
//! `moderation.rs`, `ui/moderation/` and what is under them read these: a
//! screen of a player that asked for one would show its bare key.
//!
//! The functions are the ones of `i18n.rs` by the same names. They look for a
//! key here first and then among the few texts of the main file that the panel
//! shares with the rest of the game ("Cancel", the problems of a report, the
//! dates). `build.rs` lists those: the panel's program has no other.

use super::{Arg, Lang, Table, translate};

/// The texts, as `build.rs` wrote them.
pub(super) const PT_TEXTS: &str = include_str!(concat!(env!("OUT_DIR"), "/panel-pt.txt"));
pub(super) const EN_TEXTS: &str = include_str!(concat!(env!("OUT_DIR"), "/panel-en.txt"));

static PANEL: Table = Table::new(PT_TEXTS, EN_TEXTS);

/// The texts of the main file that the panel shows too, as `build.rs` picked
/// them.
pub(super) const SHARED_PT: &str = include_str!(concat!(env!("OUT_DIR"), "/shared-pt.txt"));
pub(super) const SHARED_EN: &str = include_str!(concat!(env!("OUT_DIR"), "/shared-en.txt"));

static SHARED: Table = Table::new(SHARED_PT, SHARED_EN);

/// The files themselves, for the tests of `i18n.rs`.
#[cfg(test)]
pub(super) const PT_SOURCE: &str = include_str!("../../locales/pt/panel.ftl");
#[cfg(test)]
pub(super) const EN_SOURCE: &str = include_str!("../../locales/en/panel.ftl");

/// Every key of the panel's own. A test checks each one exists in both files.
#[cfg(test)]
pub(super) const KEYS: &[&str] = &[
    "mod-refresh",
    "mod-queue-intro",
    "mod-queue-empty",
    "mod-queue-failed",
    "mod-queue-stale",
    "mod-queue-more",
    "mod-urgent",
    "mod-open-report",
    "mod-report-title",
    "mod-back",
    "mod-category",
    "mod-cat-none",
    "mod-when",
    "mod-date-time",
    "mod-room",
    "mod-details",
    "mod-no-details",
    "mod-context",
    "mod-no-context",
    "mod-unknown-author",
    "mod-line-reported",
    "mod-reported",
    "mod-deleted-account",
    "mod-account-age",
    "mod-past",
    "mod-past-none",
    "mod-past-lifted",
    "mod-reporter",
    "mod-reporter-dismissed",
    "mod-decide",
    "mod-held",
    "mod-report-closed",
    "mod-decision-title",
    "mod-action",
    "mod-action-dismiss",
    "mod-action-reset",
    "mod-action-mute",
    "mod-action-ban",
    "mod-length",
    "mod-length-1h",
    "mod-length-24h",
    "mod-length-1d",
    "mod-length-7d",
    "mod-length-30d",
    "mod-length-1y",
    "mod-rule",
    "mod-message",
    "mod-message-warning",
    "mod-needs-action",
    "mod-needs-length",
    "mod-needs-rule",
    "mod-needs-message",
    "mod-message-too-long",
    "mod-review",
    "mod-confirm-title",
    "mod-confirm-ban",
    "mod-confirm-mute",
    "mod-confirm-reset",
    "mod-confirm-dismiss",
    "mod-confirm-dismiss-gone",
    "mod-confirm",
    "mod-sending",
    "mod-decided",
    "mod-already-decided",
    "mod-already-decided-maybe-you",
    "mod-send-failed",
    "mod-send-unsure",
    "mod-account-gone",
    "mod-error-offline",
    "mod-error-signed-out",
    "mod-error-signed-out-draft",
    "mod-error-no-role",
    "mod-error-banned",
    "mod-error-terms",
    "mod-error-terms-draft",
    "mod-error-owner-only",
    "mod-error-length",
    "mod-error-own-account",
    "mod-error-target-owner",
    "mod-error-target-moderator",
    "mod-error-not-found",
    "mod-error-longer-active",
    "mod-error-busy",
    "mod-error-refused",
    "mod-error-broken",
    "mod-tab-queue",
    "mod-tab-history",
    "mod-tab-team",
    "mod-history-intro",
    "mod-history-own",
    "mod-history-empty",
    "mod-history-failed",
    "mod-history-stale",
    "mod-you",
    "mod-kind-viewed",
    "mod-kind-dismissed",
    "mod-kind-name-reset",
    "mod-kind-muted",
    "mod-kind-banned",
    "mod-kind-sanctioned",
    "mod-kind-lifted",
    "mod-kind-added",
    "mod-kind-removed",
    "mod-kind-appeal-kept",
    "mod-kind-appeal-lifted",
    "mod-kind-appeal",
    "mod-kind-held",
    "mod-kind-released",
    "mod-until",
    "mod-lift",
    "mod-lift-title",
    "mod-lift-lead-mute",
    "mod-lift-lead-ban",
    "mod-lift-mute",
    "mod-lift-ban",
    "mod-lifted",
    "mod-lift-gone",
    "mod-lift-own",
    "mod-error-not-yours",
    "mod-error-not-active",
    "mod-saving",
    "mod-unsure-offline",
    "mod-unsure-broken",
    "mod-team-intro",
    "mod-team-login",
    "mod-team-find",
    "mod-team-empty",
    "mod-team-failed",
    "mod-team-stale",
    "mod-team-needs-login",
    "mod-team-unknown",
    "mod-team-ambiguous",
    "mod-team-unfinished",
    "mod-team-banned",
    "mod-team-already",
    "mod-team-own",
    "mod-team-owner",
    "mod-team-add-title",
    "mod-team-add-lead",
    "mod-team-add",
    "mod-team-added",
    "mod-team-since",
    "mod-team-remove",
    "mod-team-remove-title",
    "mod-team-remove-lead",
    "mod-team-removed",
    "mod-team-gone",
    "mod-hold",
    "mod-release",
    "mod-held-open",
    "mod-held-title",
    "mod-held-intro",
    "mod-held-empty",
    "mod-held-load-failed",
    "mod-held-stale",
    "mod-held-dates",
    "mod-held-status",
    "mod-held-status-open",
    "mod-held-status-dismissed",
    "mod-held-status-acted",
    "mod-held-back",
    "mod-held-name",
    "mod-hold-title",
    "mod-hold-lead",
    "mod-hold-effect",
    "mod-hold-gone",
    "mod-hold-confirm",
    "mod-release-title",
    "mod-release-lead",
    "mod-release-deletes",
    "mod-release-deletes-open",
    "mod-release-now",
    "mod-release-gone",
    "mod-release-final",
    "mod-release-confirm",
    "mod-held-done",
    "mod-released-done",
    "mod-held-already-decided",
    "mod-hold-no-key",
    "mod-hold-cannot-seal",
    "mod-held-no-key",
    "mod-held-cannot-open",
    "mod-already-held",
    "mod-already-released",
    "mod-held-not-found",
    "mod-hide",
    "mod-hide-title",
    "mod-hide-lead",
    "mod-hide-author",
    "mod-hide-report",
    "mod-hide-final",
    "mod-hide-confirm",
    "mod-hide-sending",
    "mod-hide-hidden",
    "mod-hide-gone",
    "mod-hide-no-key",
    "mod-tab-appeals",
    "mod-appeals-intro",
    "mod-appeals-empty",
    "mod-appeals-back",
    "mod-appeal-sent",
    "mod-appeal-text",
    "mod-appeal-report",
    "mod-appeal-keep",
    "mod-appeal-lift",
    "mod-appeal-keep-title",
    "mod-appeal-keep-lead",
    "mod-appeal-final",
    "mod-appeal-kept-done",
    "mod-appeal-lifted-done",
    "mod-appeal-already",
    "mod-appeal-already-maybe-you",
    "mod-appeal-ended",
    "mod-appeal-gone",
    "mod-appeal-own",
    "mod-appeal-report-gone",
    "mod-tab-questions",
    "mod-questions-intro",
    "mod-questions-empty",
    "mod-questions-count",
    "mod-questions-close",
    "mod-questions-variant",
    "mod-questions-chapter",
    "mod-questions-review",
    "mod-questions-boss",
    "mod-questions-changed",
    "mod-questions-unseen",
    "mod-questions-more",
    "mod-questions-closed",
    "mod-questions-already",
    "mod-questions-gone",
];

/// The text of `key`, still with its braces.
pub(super) fn message(lang: Lang, key: &str) -> Option<&'static str> {
    PANEL.find(lang, key).or_else(|| SHARED.find(lang, key))
}

/// Makes the functions of `i18n.rs` read these texts: in the panel's program,
/// what it shares with the page has no others. Called before anything is
/// drawn.
pub fn use_texts() {
    super::TEXTS.set(message);
}

/// Translates `key` with no arguments.
pub fn t(lang: Lang, key: &str) -> String {
    t_args(lang, key, &[])
}

/// Translates `key`, filling in numbers.
pub fn t_with(lang: Lang, key: &str, args: &[(&str, i64)]) -> String {
    let args: Vec<_> = args.iter().map(|&(name, n)| (name, Arg::Num(n))).collect();
    t_args(lang, key, &args)
}

/// Translates `key`, filling in texts.
pub fn t_text(lang: Lang, key: &str, args: &[(&str, &str)]) -> String {
    let args: Vec<_> = args.iter().map(|&(name, s)| (name, Arg::Text(s))).collect();
    t_args(lang, key, &args)
}

/// Translates `key`, filling in numbers and texts together.
pub fn t_args(lang: Lang, key: &str, args: &[(&str, Arg)]) -> String {
    translate(message, lang, key, args)
}
