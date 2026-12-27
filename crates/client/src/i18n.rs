//! Translations. Every text the player sees comes from a Fluent key that
//! exists in both `locales/pt/main.ftl` and `locales/en/main.ftl`.
//!
//! Nothing here touches browser APIs, so the tests run on the host with
//! `cargo test -p lambdaria-client`.

use std::sync::OnceLock;

/// The texts of `locales/<lang>/main.ftl`, as `build.rs` wrote them: a line
/// per message, sorted by key. They are compiled into the binary, so there
/// is no extra download.
const PT_TEXTS: &str = include_str!(concat!(env!("OUT_DIR"), "/pt.txt"));
const EN_TEXTS: &str = include_str!(concat!(env!("OUT_DIR"), "/en.txt"));

/// The files themselves, for the tests.
#[cfg(test)]
const PT_SOURCE: &str = include_str!("../locales/pt/main.ftl");
#[cfg(test)]
const EN_SOURCE: &str = include_str!("../locales/en/main.ftl");

/// The part of `build.rs` that reads them, with its own tests.
#[cfg(test)]
#[path = "../build_texts.rs"]
mod build_texts;

/// Every key the client uses. A test checks each one exists in both files.
#[cfg(test)]
const KEYS: &[&str] = &[
    "app-title",
    "status-connecting",
    "hud-here",
    "hud-alone",
    "status-disconnected",
    "status-must-reload",
    "replaced-notice",
    "replaced-play-here",
    "minimap-plaza",
    "minimap-study-room",
    "minimap-show",
    "minimap-hide",
    "minimap-expand",
    "minimap-expand-name",
    "place-map-title",
    "place-map-unnamed",
    "place-map-about",
    "map-you",
    "map-others",
    "map-doors",
    "map-lesson",
    "map-lesson-done",
    "map-boss",
    "map-fight",
    "map-boat",
    "gesture-group",
    "gesture-wave",
    "gesture-dance",
    "door-entering",
    "door-rejected",
    "entry-tagline",
    "entry-age",
    "entry-github",
    "entry-guest",
    "entry-guest-note",
    "entry-language",
    "lang-pt",
    "lang-en",
    "link-privacy",
    "link-terms",
    "login-error-cancelled",
    "login-error-allowlist",
    "login-error-banned",
    "login-error-unavailable",
    "login-error-generic",
    "signed-out-expired",
    "first-title",
    "first-lead",
    "first-name",
    "first-name-hint",
    "first-language-suggested",
    "first-track",
    "first-track-hint",
    "first-terms-before",
    "first-terms-and",
    "first-privacy-link",
    "first-age-done",
    "first-start",
    "profile-error-terms",
    "profile-error-age",
    "profile-error-lang",
    "profile-error-track",
    "profile-error-network",
    "profile-error-generic",
    "dev-login-name",
    "dev-login",
    "chat-title",
    "chat-title-room",
    "chat-room-language",
    "chat-lang-pt",
    "chat-lang-en",
    "chat-collapse",
    "chat-button",
    "chat-open",
    "chat-open-unread",
    "chat-input",
    "chat-input-room",
    "chat-placeholder",
    "chat-placeholder-desktop",
    "chat-placeholder-desktop-focused",
    "chat-send",
    "chat-joined",
    "chat-joined-room",
    "chat-guest-locked",
    "chat-guest-sign-in",
    "chat-slow-down",
    "chat-invalid",
    "chat-not-sent",
    "chat-new-account-study",
    "chat-new-account-today",
    "chat-new-account-tomorrow",
    "chat-new-account-date",
    "chat-new-account-lesson",
    "chat-new-account-both",
    "at-time",
    "card-where",
    "card-blocked-note",
    "guest-card-note",
    "card-workshop",
    "card-wave",
    "card-mute",
    "card-unmute",
    "card-block",
    "card-unblock",
    "card-report",
    "chat-message-actions",
    "action-mute",
    "action-mute-visit",
    "action-unmute",
    "action-block",
    "action-unblock",
    "action-report-player",
    "action-report-message",
    "report-title-message",
    "report-title-player",
    "report-details",
    "report-details-hint",
    "report-also-mute",
    "report-context-note",
    "report-send",
    "mod-cat-title",
    "mod-cat-harassment",
    "mod-cat-hate",
    "mod-cat-sexual",
    "mod-cat-child-safety",
    "mod-cat-personal-info",
    "mod-cat-spam",
    "mod-cat-name",
    "mod-cat-other",
    "mod-child-emergency",
    "mod-note-player",
    "mod-report-needs-category",
    "mod-open",
    "mod-title",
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
    "mod-room-other",
    "mod-room-island",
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
    "sanction-appeal",
    "sanction-lifted",
    "appeal-title",
    "appeal-lead",
    "appeal-hint",
    "appeal-send",
    "appeal-sent",
    "appeal-sent-now",
    "appeal-kept",
    "appeal-lifted",
    "appeal-error-empty",
    "appeal-error-long",
    "appeal-error-already",
    "appeal-error-ended",
    "appeal-error-gone",
    "appeal-error-signed-out",
    "appeal-error-busy",
    "appeal-error-refused",
    "appeal-error-offline",
    "appeal-error-broken",
    "my-reports-open",
    "my-reports-title",
    "my-reports-new",
    "my-reports-news",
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
    "dialog-cancel",
    "dialog-close",
    "time-minutes-ago",
    "toast-muted",
    "toast-muted-visit",
    "toast-unmuted",
    "toast-blocked",
    "toast-unblocked",
    "toast-reported",
    "toast-report-failed",
    "account-open",
    "account-title",
    "account-via-github",
    "account-export",
    "account-export-hint",
    "account-export-running",
    "account-export-done",
    "account-export-offline",
    "account-export-signed-out",
    "account-export-refused",
    "account-export-busy",
    "account-export-failed",
    "account-hidden-loading",
    "account-undo-mute",
    "account-undo-mute-name",
    "account-undo-block",
    "account-no-name",
    "account-sign-out",
    "account-delete",
    "delete-title",
    "delete-lead",
    "delete-item-account",
    "delete-item-profile",
    "delete-item-consent",
    "delete-item-lists",
    "delete-item-messages",
    "delete-cannot-undo",
    "delete-backups",
    "delete-confirm",
    "account-deleting",
    "account-error-list",
    "account-error-unmute",
    "account-error-unblock",
    "account-error-sign-out",
    "account-error-delete",
    "signed-out-by-you",
    "signed-out-deleted",
    "legal-back",
    "legal-updated",
    "legal-date",
    "month-1",
    "month-2",
    "month-3",
    "month-4",
    "month-5",
    "month-6",
    "month-7",
    "month-8",
    "month-9",
    "month-10",
    "month-11",
    "month-12",
    // The Lessons button, the catalog and the master dialogue (M3 Task
    // 15, reference `m3-lessons-ide`), the loading and error lines, and
    // the variant notice the lesson IDE shows (Task 16).
    "hud-lessons",
    "catalog-title",
    "catalog-tracks",
    "catalog-your-track",
    "catalog-guest-note",
    "island-open",
    "island-locked",
    "island-cleared",
    "island-locked-by-boss",
    "island-locked-by-bosses",
    "island-guest-sign-in",
    "master-with",
    "master-progress",
    "master-done",
    "master-review-due",
    "master-extra-available",
    "master-extra-done",
    "master-extra-locked",
    "boss-available",
    "boss-fight",
    "boss-beaten",
    "boss-missing-masters",
    "boss-missing-boss",
    "catalog-tab-core",
    "catalog-count",
    "catalog-now",
    "catalog-now-boss",
    "catalog-now-island",
    "catalog-now-done",
    "catalog-islands",
    "catalog-change-island",
    "catalog-empty",
    "catalog-boss",
    "island-current",
    "master-continue",
    "master-open",
    "arena-door-open",
    "arena-mark-hint",
    "arena-mark-again",
    "arena-boss-step",
    "arena-all-beaten",
    "dialogue-next",
    "dialogue-chapters",
    "dialogue-chapter-item",
    "dialogue-extra-item",
    "dialogue-extra-locked",
    "dialogue-later",
    "dialogue-chapter-done",
    "dialogue-continue",
    "dialogue-techniques",
    "dialogue-take-extra",
    "dialogue-open-atlas",
    "dialogue-further-reading",
    "dialogue-reading-by",
    "dialogue-reading-by-author",
    "chapter-done",
    "chapter-current",
    "chapter-locked",
    "variant-notice",
    // The lesson IDE (M3 Task 16).
    "ide-chapter-title",
    "ide-extra-title",
    "ide-summary",
    "ide-step",
    "ide-files",
    "ide-notes",
    "ide-terminal",
    "ide-run",
    "ide-next",
    "ide-next-locked",
    "ide-tap-skip",
    "ide-file-done",
    "ide-file-current",
    "ide-file-locked",
    "ide-quiz-file",
    "ide-note-line",
    "ide-note-of",
    "ide-note-prev",
    "ide-note-next",
    "ide-note-hint",
    "ide-terminal-idle",
    "ide-exit-code",
    "assessment-unavailable",
    "assessment-unavailable-hint",
    "lessons-loading",
    "lessons-error",
    "lessons-retry",
    // The judged steps (M3 Task 17).
    "trap-find-bug",
    "trap-find-practice",
    "trap-find-security",
    "trap-wrong",
    "trap-right",
    "trap-check",
    "ide-hint",
    "ide-why",
    "answer-wrong",
    "answer-right",
    "incident-question",
    "quiz-question-of",
    "quiz-pick-line",
    "quiz-pick-option",
    "quiz-try-again",
    "quiz-answer-again",
    "quiz-next-question",
    "quiz-finish",
    "quiz-blank",
    "quiz-snippet",
    "connection-lost",
    "connection-restart",
    "study-locked",
    "study-out-of-order",
    "study-not-asked",
    "study-no-session",
    "study-slow-down",
    "study-server-error",
    // M3 Task 18: the backpack, reviews and notices.
    "hud-backpack",
    "hud-backpack-reviews",
    "backpack-title",
    "backpack-count",
    "backpack-tab-techniques",
    "backpack-tab-reviews",
    "backpack-island-eyebrow",
    "backpack-master",
    "backpack-empty",
    "backpack-open-lessons",
    "backpack-guest-note",
    "reviews-intro",
    "review-start",
    "review-start-label",
    "reviews-empty-now",
    "reviews-guest",
    "dialogue-review",
    "dialogue-review-now",
    "review-title",
    "review-kind",
    "review-finish",
    "review-passed",
    "review-failed",
    "review-due-tomorrow",
    "review-ladder",
    "review-ladder-step",
    "toast-chapter-done",
    "toast-master-done",
    "toast-techniques",
    "toast-more",
    "toast-open-backpack",
    "toast-extra",
    "toast-extra-take",
    "toast-island-open",
    "toast-boss-beaten",
    "toast-guest",
    "toast-progress-moved",
    "battle-phase",
    "battle-island-chip",
    "battle-boss-life",
    "battle-life",
    "battle-life-aria",
    "battle-you",
    "battle-hp",
    "battle-hp-aria",
    "battle-coffee",
    "battle-coffee-drink",
    "battle-coffee-heal",
    "battle-coffee-drink-aria",
    "battle-coffee-full",
    "battle-coffee-none",
    "battle-canvas-aria",
    "battle-boss-uses",
    "battle-boss-asks",
    "battle-boss-hit",
    "battle-wrong-cost",
    "battle-come-back",
    "battle-coffee-drunk",
    "battle-coffee-kept-turn",
    "battle-continue",
    "battle-answer-to-go-on",
    "battle-start",
    "battle-rules-title",
    "battle-rule-items",
    "battle-rule-hp",
    "battle-rule-coffee",
    "battle-phase2-intro",
    "battle-which-technique",
    "battle-technique-aria",
    "battle-pick-code",
    "battle-marked-right",
    "battle-marked-wrong",
    "card-stack",
    "card-log",
    "card-ticket",
    "battle-victory-title",
    "battle-defeat-title",
    "battle-victory-text",
    "battle-defeat-text",
    "battle-errors",
    "battle-coffees-used",
    "battle-island-open",
    "battle-island-sign-in",
    "battle-guest-kept",
    "battle-fight-again",
    "battle-back",
    "battle-locked",
    "battle-locked-missing",
    "battle-lost",
    "battle-caused-by",
    "battle-key-enter",
    "hud-build",
    "build-title",
    "build-tab-project",
    "build-tab-workshop",
    "build-tab-oncall",
    "build-track",
    "build-external",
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
    "build-unlink",
    "build-unlink-title",
    "build-unlink-body",
    "build-unlink-loss",
    "build-cancel",
    "build-complete-title",
    "build-complete-body",
    "workshop-intro",
    "oncall-intro",
    "oncall-no-project",
    "oncall-go-project",
    // Build mode on the profile (M4.6 Task 7).
    "insignia-incident-untitled",
    "profile-build-xp-short",
    "profile-build-repo-hidden",
    // The profile (M4.6 Task 10).
    "profile-tab-you",
    "profile-tab-look",
    "profile-tab-safety",
    "profile-tab-data",
    "profile-path",
    "profile-path-line",
    "profile-path-failed",
    "profile-workshop-line",
    "profile-insignias",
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
    // Sanctions (M9 Task 10).
    "toast-reported-not-muted",
    "chat-new-account-soon",
    "sanction-end",
    "sanction-date",
    "sanction-muted",
    "sanction-muted-ending",
    "sanction-why",
    "sanction-mute-title",
    "sanction-ban-title",
    "sanction-ban-lead",
    "sanction-rule",
    "sanction-message",
    "sanction-ends",
    "sanction-local-time",
    "sanction-person",
    "sanction-terms",
    "sanction-guest",
    "sanction-back-to-ban",
    "sanction-no-reason",
    "sanction-hide-projects",
    "sanction-unlink-projects",
    "sanction-unlink-title",
    "sanction-unlink-body",
    "sanction-unlink-loss",
    "sanction-projects-hidden",
    "sanction-projects-unlinked",
    "sanction-projects-none",
    "sanction-projects-failed",
    "entry-no-answer",
];

/// Languages the game is translated into. The same type names a plaza's
/// language on the wire, so the client asks for a plaza in the language it
/// shows (ADR 021).
pub use lambdaria_shared::Lang;

/// Picks the language from a browser tag such as `pt-BR` or `es-AR`. Any
/// Portuguese variant gives `Pt`; everything else falls back to `En`.
pub fn lang_from_tag(tag: &str) -> Lang {
    // Only the primary subtag matters: `pt-BR` and `pt_PT` both start with
    // `pt`. `split` returns an iterator; `next()` takes its first item.
    let primary = tag.split(['-', '_']).next().unwrap_or_default();
    if primary.eq_ignore_ascii_case("pt") {
        Lang::Pt
    } else {
        Lang::En
    }
}

/// Translates `key` with no arguments.
pub fn t(lang: Lang, key: &str) -> String {
    t_with(lang, key, &[])
}

/// Translates `key`, filling in numeric arguments such as `$protocol`.
/// A missing key returns the key itself, so a gap shows up on screen instead
/// of crashing the page.
pub fn t_with(lang: Lang, key: &str, args: &[(&str, i64)]) -> String {
    let args: Vec<_> = args.iter().map(|&(name, n)| (name, Arg::Num(n))).collect();
    t_args(lang, key, &args)
}

/// Translates `key`, filling in text arguments such as `$login`.
pub fn t_text(lang: Lang, key: &str, args: &[(&str, &str)]) -> String {
    let args: Vec<_> = args.iter().map(|&(name, s)| (name, Arg::Text(s))).collect();
    t_args(lang, key, &args)
}

/// One argument of a message: a number (which picks a plural form, as in
/// "1 master to go") or a text (a name or a title).
// Book ch. 6 (enums with data): each variant carries its own kind of
// value, so one list can mix numbers and texts.
#[derive(Debug, Clone, Copy)]
pub enum Arg<'a> {
    Num(i64),
    Text(&'a str),
}

/// Translates `key`, filling in numbers and texts together, such as
/// `$k`, `$n` and `$title` in "Chapter 1 of 3 done, next is …".
pub fn t_args(lang: Lang, key: &str, args: &[(&str, Arg)]) -> String {
    let mut out = String::new();
    match message(lang, key) {
        Some(text) => fill(&mut out, lang, text, args),
        None => out.push_str(key),
    }
    out
}

/// The text of `key`, still with its braces.
fn message(lang: Lang, key: &str) -> Option<&'static str> {
    // Book ch. 20 (static variables): a `static` lives as long as the
    // program. `OnceLock` fills it in the first time a text is needed, and
    // every later call reads the same list.
    static PT: OnceLock<Vec<(&str, &str)>> = OnceLock::new();
    static EN: OnceLock<Vec<(&str, &str)>> = OnceLock::new();
    let (list, texts) = match lang {
        Lang::Pt => (&PT, PT_TEXTS),
        Lang::En => (&EN, EN_TEXTS),
    };
    let list = list.get_or_init(|| {
        let lines = texts.lines();
        lines.filter_map(|line| line.split_once('=')).collect()
    });
    // The lines are in the order of the keys, so halving finds one.
    let at = list.binary_search_by_key(&key, |&(key, _)| key).ok()?;
    Some(list[at].1)
}

/// Adds `text` to `out`, with each pair of braces filled in. `build.rs`
/// lists what can be between them.
fn fill(out: &mut String, lang: Lang, text: &str, args: &[(&str, Arg)]) {
    let mut rest = text;
    // Book ch. 19 (`while let`): one turn per pair of braces.
    while let Some((before, from_brace)) = rest.split_once('{') {
        out.push_str(before);
        let (inside, after) = split_at_close(from_brace);
        rest = after;
        let (name, cases) = match inside.split_once('|') {
            Some((name, cases)) => (name, Some(cases)),
            None => (inside, None),
        };
        let Some(arg) = name.strip_prefix('$') else {
            // Another message, which gets the same arguments.
            fill(out, lang, message(lang, name).unwrap_or(name), args);
            continue;
        };
        let value = args.iter().find(|(name, _)| *name == arg);
        match (cases, value) {
            (Some(cases), _) => {
                let chosen = choose(lang, cases, value.map(|(_, value)| *value));
                fill(out, lang, chosen, args);
            }
            (None, Some((_, Arg::Num(n)))) => out.push_str(&n.to_string()),
            (None, Some((_, Arg::Text(s)))) => out.push_str(s),
            // An argument nobody gave shows its name, a gap to be seen.
            (None, None) => out.push_str(&format!("{{{name}}}")),
        }
    }
    out.push_str(rest);
}

/// Splits `text`, which starts right after a `{`, at the `}` that closes it:
/// what is inside, and what comes after.
fn split_at_close(text: &str) -> (&str, &str) {
    let mut open = 1;
    for (at, c) in text.char_indices() {
        match c {
            '{' => open += 1,
            '}' => open -= 1,
            _ => {}
        }
        if open == 0 {
            // Book ch. 8 (slicing strings): `}` is one byte long, so both
            // cuts fall between characters.
            return (&text[..at], &text[at + 1..]);
        }
    }
    (text, "")
}

/// The text of the first case that fits `value`: the number or the word
/// itself, or the plural form of the number. The default fits everything.
fn choose<'a>(lang: Lang, cases: &'a str, value: Option<Arg>) -> &'a str {
    let fits = |case: &str| match value {
        _ if case == "*" => true,
        Some(Arg::Num(n)) => case == n.to_string() || (case == "one" && is_one(lang, n)),
        // The text "1" is not the number 1, so it never takes the case `[1]`.
        // A word of a choice starts with a letter.
        Some(Arg::Text(word)) => {
            case == word && word.starts_with(|c: char| c.is_ascii_alphabetic())
        }
        None => false,
    };
    cases
        .split('|')
        .filter_map(|case| case.split_once('='))
        .find(|(case, _)| fits(case))
        .map_or("", |(_, text)| text)
}

/// Whether `n` takes the singular. Portuguese says "0 técnica" in the
/// singular too; English only 1.
fn is_one(lang: Lang, n: i64) -> bool {
    match lang {
        Lang::Pt => matches!(n, -1..=1),
        Lang::En => matches!(n, -1 | 1),
    }
}

#[cfg(test)]
mod tests {
    use std::collections::{BTreeSet, HashSet};

    use fluent_syntax::ast::Entry;

    use super::*;
    use crate::sanction::guest_key;

    #[test]
    fn lang_from_tag() {
        assert_eq!(super::lang_from_tag("pt-BR"), Lang::Pt);
        assert_eq!(super::lang_from_tag("pt-PT"), Lang::Pt);
        assert_eq!(super::lang_from_tag("pt"), Lang::Pt);
        assert_eq!(super::lang_from_tag("PT-br"), Lang::Pt);
        assert_eq!(super::lang_from_tag("en-US"), Lang::En);
        assert_eq!(super::lang_from_tag("es-AR"), Lang::En);
        assert_eq!(super::lang_from_tag(""), Lang::En);
        // A tag that only starts with the letters "pt" is another language.
        assert_eq!(super::lang_from_tag("ptx"), Lang::En);
    }

    #[test]
    fn t_interpolates() {
        let text = t_with(Lang::Pt, "hud-here", &[("n", 12)]);
        assert_eq!(text, "12 por aqui");
        let text = t_with(Lang::En, "hud-here", &[("n", 12)]);
        assert_eq!(text, "12 around");
    }

    /// The server names rooms with a key and a number (`RoomName` in the
    /// protocol); the text is built here.
    #[test]
    fn room_names() {
        assert_eq!(t_with(Lang::Pt, "room-plaza", &[("n", 2)]), "Praça 2");
        assert_eq!(t_with(Lang::En, "room-plaza", &[("n", 2)]), "Plaza 2");
        assert_eq!(
            t_with(Lang::Pt, "room-study", &[("n", 1)]),
            "Sala de estudo 1"
        );
        assert_eq!(t_with(Lang::En, "room-study", &[("n", 1)]), "Study room 1");
    }

    #[test]
    fn t_without_args() {
        assert_eq!(t(Lang::En, "status-connecting"), "Connecting…");
    }

    #[test]
    fn missing_key_falls_back_to_the_key() {
        assert_eq!(t(Lang::Pt, "no-such-key"), "no-such-key");
    }

    fn keys(source: &str) -> HashSet<String> {
        let resource = fluent_syntax::parser::parse(source).expect("valid .ftl");
        resource
            .body
            .iter()
            .filter_map(|entry| match entry {
                Entry::Message(message) => Some(message.id.name.to_string()),
                _ => None,
            })
            .collect()
    }

    /// The server names rooms by `RoomKind`; each one needs its text in
    /// every language, or the raw key would show.
    #[test]
    fn every_room_kind_has_a_name() {
        for kind in lambdaria_shared::protocol::RoomKind::ALL {
            assert!(
                keys(PT_SOURCE).contains(kind.key()),
                "{kind:?} missing in pt"
            );
            assert!(
                keys(EN_SOURCE).contains(kind.key()),
                "{kind:?} missing in en"
            );
        }
    }

    /// The first-login screen names each track by its key; every track
    /// needs its text in both languages.
    #[test]
    fn every_track_has_pt_and_en_key() {
        for track in lambdaria_shared::account::Track::ALL {
            assert!(
                keys(PT_SOURCE).contains(track.key()),
                "{track:?} missing in pt"
            );
            assert!(
                keys(EN_SOURCE).contains(track.key()),
                "{track:?} missing in en"
            );
        }
    }

    /// Every key the entry screen and the first-login card use, and the
    /// text of every reason the server can refuse a name or a profile
    /// with, exist in both languages.
    #[test]
    fn every_new_key_in_pt_and_en() {
        use lambdaria_shared::account::NameError;
        use lambdaria_shared::chat::ChatRefusal;

        use crate::api::{ProfileRefusal, name_error_key};
        use crate::ui::entry::{LoginError, Notice};

        let pt = keys(PT_SOURCE);
        let en = keys(EN_SOURCE);
        let mut needed: Vec<&str> = KEYS.to_vec();
        needed.extend(NameError::ALL.map(name_error_key));
        needed.extend(
            [
                ProfileRefusal::Terms,
                ProfileRefusal::Age,
                ProfileRefusal::Lang,
                ProfileRefusal::Track,
                ProfileRefusal::SignedOut,
                ProfileRefusal::Network,
                ProfileRefusal::Unexpected,
            ]
            .map(ProfileRefusal::key),
        );
        needed.extend(
            [
                LoginError::Cancelled,
                LoginError::NotAllowed,
                LoginError::Banned,
                LoginError::Unavailable,
                LoginError::Failed,
            ]
            .map(|error| Notice::Login(error).key()),
        );
        needed.extend([Notice::Expired, Notice::SignedOut, Notice::Deleted].map(Notice::key));
        // The profile's undo buttons and delete list (M2 Task 18).
        {
            use crate::api::HiddenKind;
            use crate::ui::profile::{DELETE_ITEMS, undo_keys};
            for kind in [HiddenKind::Mute, HiddenKind::Block] {
                let (short, long) = undo_keys(kind);
                needed.extend([short, long]);
            }
            needed.extend(DELETE_ITEMS);
        }
        // Every text the chat field can show, for every refusal.
        needed.extend(
            [
                ChatRefusal::Guest,
                ChatRefusal::NewAccount { opens_at: 0 },
                ChatRefusal::SlowDown {
                    retry_after_secs: 0,
                },
                ChatRefusal::Invalid,
                ChatRefusal::NeedsLesson,
                ChatRefusal::Muted { until: 0 },
                ChatRefusal::NotSent,
            ]
            .into_iter()
            .filter_map(crate::chat_log::refusal_key),
        );
        // The text of every reason the server can refuse a study message
        // with (M3 Task 17).
        needed.extend(
            lambdaria_shared::study::StudyRefusal::ALL.map(crate::study::chapter::refusal_key),
        );
        for key in needed {
            assert!(pt.contains(key), "{key} missing in pt");
            assert!(en.contains(key), "{key} missing in en");
        }
    }

    /// Plurals pick their form by the number (Fluent's plural rules), and
    /// numbers and texts mix in one message.
    #[test]
    fn lesson_plurals_and_mixed_args() {
        let missing =
            |lang, count| t_args(lang, "boss-missing-masters", &[("count", Arg::Num(count))]);
        assert_eq!(missing(Lang::Pt, 1), "Falta 1 mestre");
        assert_eq!(missing(Lang::Pt, 3), "Faltam 3 mestres");
        assert_eq!(missing(Lang::En, 1), "1 master to go");
        assert_eq!(missing(Lang::En, 2), "2 masters to go");
        assert_eq!(
            t_args(Lang::En, "dialogue-chapters", &[("count", Arg::Num(1))]),
            "My course has 1 chapter. Where do we go next?"
        );
        assert_eq!(
            t_args(
                Lang::Pt,
                "dialogue-chapter-done",
                &[
                    ("k", Arg::Num(1)),
                    ("n", Arg::Num(3)),
                    ("title", Arg::Text("DNS"))
                ]
            ),
            "Capítulo 1 de 3 concluído, o próximo é DNS."
        );
    }

    /// The closed chat button's name counts the unread messages: one is
    /// "nova", more are "novas". The badge stops at "9+", the name does not.
    #[test]
    fn unread_messages_agree_with_their_number() {
        let unread = |lang, count| t_with(lang, "chat-open-unread", &[("count", count)]);
        assert_eq!(unread(Lang::Pt, 1), "Abrir conversa, 1 nova");
        assert_eq!(unread(Lang::Pt, 2), "Abrir conversa, 2 novas");
        assert_eq!(unread(Lang::Pt, 12), "Abrir conversa, 12 novas");
        assert_eq!(unread(Lang::En, 1), "Open chat, 1 new");
        assert_eq!(unread(Lang::En, 2), "Open chat, 2 new");
        assert_eq!(unread(Lang::En, 12), "Open chat, 12 new");
    }

    #[test]
    fn locales_have_same_keys() {
        assert_eq!(keys(PT_SOURCE), keys(EN_SOURCE));
    }

    /// A text that says "sign in" either has another one for a banned guest
    /// (`guest_key`) or is listed here, with why they never read it.
    #[test]
    fn every_sign_in_text_is_settled_for_a_banned_guest() {
        // The start screen, before anyone plays.
        const START: [&str; 6] = [
            "entry-github",
            "entry-guest-note",
            "login-error-allowlist",
            "signed-out-expired",
            "profile-error-age",
            "dev-login",
        ];
        // Their view leaves them out for a banned guest.
        const LEFT_OUT: [&str; 2] = ["catalog-guest-note", "battle-guest-kept"];
        // Their session ended: signing in again is how they get back to the
        // ban, and the server lets them.
        const SESSION_ENDED: [&str; 2] = ["account-export-signed-out", "appeal-error-signed-out"];
        for line in EN_SOURCE.lines().filter(|line| !line.starts_with('#')) {
            // Book ch. 6 (`let ... else`): only the lines `key = text`.
            let Some((key, text)) = line.split_once(" = ") else {
                continue;
            };
            if !text.to_lowercase().contains("sign in") {
                continue;
            }
            assert!(
                guest_key(true, key) != key
                    || START.contains(&key)
                    || LEFT_OUT.contains(&key)
                    || SESSION_ENDED.contains(&key),
                "{key} asks a banned guest to sign in"
            );
        }
    }

    #[test]
    fn every_used_key_exists() {
        for lang in [Lang::Pt, Lang::En] {
            for key in KEYS {
                assert_ne!(t(lang, key), *key, "{key} missing for {lang:?}");
            }
        }
    }

    /// Every text of both languages, with every kind of argument, is the
    /// text Fluent itself gives for the same file.
    #[test]
    fn every_text_is_the_one_fluent_gives() {
        use fluent_bundle::{FluentArgs, FluentBundle, FluentResource, FluentValue};

        // Every number and word a choice in the files looks for, others
        // around them, and texts that look like what the code looks for.
        let mut values: Vec<Arg> = (-2..=32).map(Arg::Num).collect();
        values.extend([100, 111, 1_000_000].map(Arg::Num));
        values.extend(["today", "tomorrow", "this", "Zé", "{$n}|*=", ""].map(Arg::Text));
        // A number written as a text is a word to Fluent, not a number.
        values.extend(["0", "1", "12", "one", "other"].map(Arg::Text));
        for (lang, source) in [(Lang::Pt, PT_SOURCE), (Lang::En, EN_SOURCE)] {
            let mut bundle = FluentBundle::new(vec![lang.tag().parse().expect("a tag")]);
            // Fluent marks where an argument starts and ends with invisible
            // characters, for languages written in both directions.
            bundle.set_use_isolating(false);
            let resource = FluentResource::try_new(source.to_string()).expect("valid .ftl");
            bundle.add_resource(resource).expect("no key twice");
            // The names after every `$` of the texts.
            let texts = if lang == Lang::Pt { PT_TEXTS } else { EN_TEXTS };
            let names: BTreeSet<&str> = texts
                .split('$')
                .skip(1)
                .filter_map(|rest| rest.split(['|', '}']).next())
                .collect();
            for key in keys(source) {
                let message = bundle.get_message(&key).expect("the key is there");
                let pattern = message.value().expect("it has a text");
                for first in 0..values.len() {
                    // Each argument gets a value of its own, and all of them
                    // go through every value.
                    let args: Vec<(&str, Arg)> = names
                        .iter()
                        .enumerate()
                        .map(|(i, name)| (*name, values[(first + 5 * i) % values.len()]))
                        .collect();
                    let mut fluent = FluentArgs::new();
                    for (name, value) in &args {
                        fluent.set(
                            *name,
                            match value {
                                Arg::Num(n) => FluentValue::from(*n),
                                Arg::Text(text) => FluentValue::from(*text),
                            },
                        );
                    }
                    let expected = bundle.format_pattern(pattern, Some(&fluent), &mut Vec::new());
                    assert_eq!(t_args(lang, &key, &args), expected, "{key} with {args:?}");
                }
                // With no arguments the gaps show the same way.
                let expected = bundle.format_pattern(pattern, None, &mut Vec::new());
                assert_eq!(t(lang, &key), expected, "{key} with no arguments");
            }
        }
    }
}
