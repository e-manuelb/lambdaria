//! Translations. Every text the player sees comes from a Fluent key that
//! exists in both `locales/pt/main.ftl` and `locales/en/main.ftl`. The ones
//! only the moderation panel shows are in `panel.ftl` beside them, and only
//! [`panel`] reads those; the project panel has `project.ftl` and [`project`],
//! and the profile `profile.ftl` and [`profile`].
//!
//! The page and these three are four programs, each with texts of its own
//! inside. The code they share (a date, the name of a room) asks [`t`] all the
//! same, and each program says at its start where that looks:
//! [`use_main_texts`], [`panel::use_texts`], [`profile::use_texts`] or
//! [`project::use_texts`].
//!
//! Nothing here touches browser APIs, so the tests run on the host with
//! `cargo test -p lambdaria-client`.

pub mod panel;
pub mod profile;
pub mod project;

use std::cell::Cell;
use std::sync::OnceLock;

/// The texts of `locales/<lang>/main.ftl`, as `build.rs` wrote them: a line
/// per message, sorted by key. They are compiled into the binary, so there
/// is no extra download.
const PT_TEXTS: &str = include_str!(concat!(env!("OUT_DIR"), "/pt.txt"));
const EN_TEXTS: &str = include_str!(concat!(env!("OUT_DIR"), "/en.txt"));

static MAIN: Table = Table::new(PT_TEXTS, EN_TEXTS);

/// The files themselves, for the tests.
#[cfg(test)]
const PT_SOURCE: &str = include_str!("../locales/pt/main.ftl");
#[cfg(test)]
const EN_SOURCE: &str = include_str!("../locales/en/main.ftl");

/// The part of `build.rs` that reads them, with its own tests.
#[cfg(test)]
#[path = "../build_texts.rs"]
mod build_texts;

/// Every key the client uses, but the panel's own. A test checks each one
/// exists in both files.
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
    "question-report",
    "question-report-title",
    "question-wrong-answer",
    "question-unclear",
    "question-typo",
    "question-other",
    "question-details",
    "question-send",
    "question-sent",
    "question-offline",
    "question-no-answer",
    "question-guest",
    "question-too-long",
    "question-not-answered",
    "question-already-open",
    "question-slow-down",
    "question-failed",
    "mod-title",
    "mod-panel-failed",
    "mod-panel-reload",
    "mod-panel-draft-lost",
    "mod-room-other",
    "mod-room-island",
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
    "my-reports-news",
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
    "account-export",
    "account-export-running",
    "account-export-done",
    "account-export-offline",
    "account-export-signed-out",
    "account-export-refused",
    "account-export-busy",
    "account-export-failed",
    "account-hidden-loading",
    "account-no-name",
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
    "quiz-answer",
    "quiz-confirm",
    "quiz-no-health",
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
    "battle-start",
    "battle-rules-title",
    "battle-rule-items",
    "battle-rule-hp",
    "battle-rule-coffee",
    "battle-phase2-intro",
    "battle-which-technique",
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
    "hud-build",
    "build-title",
    "build-external",
    "build-unlink",
    // Build mode on the profile (M4.6 Task 7).
    "insignia-incident-untitled",
    "profile-build-xp-short",
    "profile-build-repo-hidden",
    // The profile (M4.6 Task 10).
    "profile-workshop-line",
    "profile-insignias",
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
    // A name reset by moderation (M9 Task 15).
    "rename-title",
    "rename-lead",
    "rename-save",
    "rename-later",
    // New terms, and a new privacy policy (M9 Task 19).
    "terms-changed-title",
    "terms-changed-lead",
    "terms-summary-name",
    "terms-accept",
    "terms-guest",
    "policy-changed-notice",
    "policy-read",
    "look-section",
    "look-customize",
    "look-done",
    "look-random",
    "look-preview",
    "look-stand",
    "look-walk",
    "look-turn-left",
    "look-turn-right",
    "look-all-facings",
    "look-facing-front",
    "look-facing-front-right",
    "look-facing-right",
    "look-facing-back-right",
    "look-facing-back",
    "look-facing-back-left",
    "look-facing-left",
    "look-facing-front-left",
    "look-hair",
    "look-hair-short",
    "look-hair-long",
    "look-hair-bun",
    "look-hair-bald",
    "look-hair-color",
    "look-hair-color-0",
    "look-hair-color-1",
    "look-hair-color-2",
    "look-hair-color-3",
    "look-hair-color-4",
    "look-hair-color-5",
    "look-skin",
    "look-skin-n",
    "look-shirt",
    "look-shirt-0",
    "look-shirt-1",
    "look-shirt-2",
    "look-shirt-3",
    "look-shirt-4",
    "look-shirt-5",
    "look-shirt-6",
    "look-shirt-7",
    "look-dress-hint",
    "look-extras",
    "look-cap",
    "look-glasses",
    "look-beard",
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
    translate(TEXTS.get(), lang, key, args)
}

// Book ch. 16 (threads): a `thread_local!` value belongs to one thread, so it
// can be a plain `Cell`. The browser runs each program on a single one, and
// every test has its own.
thread_local! {
    /// The texts of this program.
    static TEXTS: Cell<Find> = const { Cell::new(AT_FIRST) };
}

/// Where a text is looked for until the program says it. Naming the main table
/// here would put it inside the panel's program too, so there is nothing yet.
#[cfg(not(test))]
const AT_FIRST: Find = |_, _| None;
/// The tests are about the page, unless they say otherwise.
#[cfg(test)]
const AT_FIRST: Find = message;

/// Makes the functions here read the page's texts. Called before anything is
/// drawn.
pub fn use_main_texts() {
    TEXTS.set(message);
}

/// The text of `key` in the main table, still with its braces.
fn message(lang: Lang, key: &str) -> Option<&'static str> {
    MAIN.find(lang, key)
}

/// The texts of one file in both languages, and the lists made of them.
struct Table {
    pt: &'static str,
    en: &'static str,
    // Book ch. 20 (static variables): a table is a `static`, which lives as
    // long as the program. `OnceLock` fills a list in the first time a text
    // is needed, and every later call reads the same list.
    pt_list: OnceLock<Vec<(&'static str, &'static str)>>,
    en_list: OnceLock<Vec<(&'static str, &'static str)>>,
}

impl Table {
    // A `const fn` can run while compiling, which the value of a `static`
    // needs.
    const fn new(pt: &'static str, en: &'static str) -> Table {
        Table {
            pt,
            en,
            pt_list: OnceLock::new(),
            en_list: OnceLock::new(),
        }
    }

    /// The text of `key`, still with its braces.
    fn find(&self, lang: Lang, key: &str) -> Option<&'static str> {
        let (list, texts) = match lang {
            Lang::Pt => (&self.pt_list, self.pt),
            Lang::En => (&self.en_list, self.en),
        };
        let list = list.get_or_init(|| {
            let lines = texts.lines();
            lines.filter_map(|line| line.split_once('=')).collect()
        });
        // The lines are in the order of the keys, so halving finds one.
        let at = list.binary_search_by_key(&key, |&(key, _)| key).ok()?;
        Some(list[at].1)
    }
}

/// How the text of a key is found: in the main table, or in the panel's and
/// then among the ones both have.
// Book ch. 20 (function pointers): `fn` is the type of a plain function, so
// the code that fills texts in serves both.
type Find = fn(Lang, &str) -> Option<&'static str>;

/// The text `find` gives for `key`, filled in. A missing key gives itself.
fn translate(find: Find, lang: Lang, key: &str, args: &[(&str, Arg)]) -> String {
    let mut out = String::new();
    match find(lang, key) {
        Some(text) => fill(find, &mut out, lang, text, args),
        None => out.push_str(key),
    }
    out
}

/// Adds `text` to `out`, with each pair of braces filled in. `build.rs`
/// lists what can be between them.
fn fill(find: Find, out: &mut String, lang: Lang, text: &str, args: &[(&str, Arg)]) {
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
            fill(find, out, lang, find(lang, name).unwrap_or(name), args);
            continue;
        };
        let value = args.iter().find(|(name, _)| *name == arg);
        match (cases, value) {
            (Some(cases), _) => {
                let chosen = choose(lang, cases, value.map(|(_, value)| *value));
                fill(find, out, lang, chosen, args);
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
    use std::fs;
    use std::path::Path;

    use fluent_syntax::ast::Entry;

    use super::*;
    use crate::css;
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
                ProfileRefusal::Banned,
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
        // What a deleted account loses (M2 Task 18).
        needed.extend(crate::ui::profile::DELETE_ITEMS);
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
        assert_eq!(keys(panel::PT_SOURCE), keys(panel::EN_SOURCE));
        assert_eq!(keys(project::PT_SOURCE), keys(project::EN_SOURCE));
        assert_eq!(keys(profile::PT_SOURCE), keys(profile::EN_SOURCE));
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
        let lines = [
            EN_SOURCE,
            panel::EN_SOURCE,
            project::EN_SOURCE,
            profile::EN_SOURCE,
        ]
        .into_iter()
        .flat_map(str::lines);
        for line in lines.filter(|line| !line.starts_with('#')) {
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
            for key in panel::KEYS {
                assert_ne!(panel::t(lang, key), *key, "{key} missing for {lang:?}");
            }
            for key in project::KEYS {
                assert_ne!(project::t(lang, key), *key, "{key} missing for {lang:?}");
            }
            for key in profile::KEYS {
                assert_ne!(profile::t(lang, key), *key, "{key} missing for {lang:?}");
            }
        }
        // The list is the whole file.
        let listed: HashSet<String> = project::KEYS.iter().map(|key| key.to_string()).collect();
        assert_eq!(listed, keys(project::EN_SOURCE));
        let listed: HashSet<String> = profile::KEYS.iter().map(|key| key.to_string()).collect();
        assert_eq!(listed, keys(profile::EN_SOURCE));
    }

    /// The panel finds the texts of both files, and a player's screen only the
    /// main one's.
    #[test]
    fn only_the_panel_reads_its_texts() {
        let mine = keys(panel::EN_SOURCE);
        assert!(mine.is_disjoint(&keys(EN_SOURCE)), "a key in both files");
        for key in &mine {
            assert_eq!(t(Lang::En, key), *key);
        }
        // One of the main file that both have, and one only the page needs.
        assert_eq!(panel::t(Lang::En, "mod-title"), "Moderation");
        assert_eq!(panel::t(Lang::En, "mod-open"), "mod-open");
        assert_eq!(panel::t(Lang::Pt, "no-such-key"), "no-such-key");
        // A text of the panel that holds one of the main file.
        let args = [
            ("time", "18:42"),
            ("month", "12"),
            ("dd", "20"),
            ("mm", "12"),
        ];
        let date = panel::t_text(Lang::Pt, "mod-date-time", &args);
        assert!(date.ends_with(" · 18:42") && !date.contains("sanction-date"));
    }

    /// The same for the project panel.
    #[test]
    fn only_the_project_panel_reads_its_texts() {
        use lambdaria_shared::content::Track;

        let mine = keys(project::EN_SOURCE);
        assert!(mine.is_disjoint(&keys(EN_SOURCE)), "a key in both files");
        assert!(
            mine.is_disjoint(&keys(panel::EN_SOURCE)),
            "a key in both panels"
        );
        for key in &mine {
            assert_eq!(t(Lang::En, key), *key);
        }
        assert_eq!(project::t(Lang::En, "build-title"), "Build mode");
        assert_eq!(project::t(Lang::En, "hud-build"), "hud-build");
        // A text of the panel that holds one of the main file.
        let time = [("time", Arg::Text("18:42"))];
        assert_eq!(
            project::t_args(Lang::En, "build-busy", &time),
            "GitHub is busy right now. Try again at 18:42."
        );
        // The names made of a number or of a track.
        for lang in [Lang::Pt, Lang::En] {
            let months = (1..=12).map(|month| format!("month-{month}"));
            // "Core" is what every track shares, and has no name of its own.
            let tracks = Track::ALL.into_iter().filter(|track| *track != Track::Core);
            for key in months.chain(tracks.map(|track| format!("track-{}", track.id()))) {
                assert_eq!(project::t(lang, &key), t(lang, &key));
                assert_ne!(t(lang, &key), key);
            }
        }
    }

    /// The same for the profile.
    #[test]
    fn only_the_profile_reads_its_texts() {
        use crate::api::HiddenKind;
        use crate::ui::profile::undo_keys;

        let mine = keys(profile::EN_SOURCE);
        for (file, source) in [
            ("main", EN_SOURCE),
            ("panel", panel::EN_SOURCE),
            ("project", project::EN_SOURCE),
        ] {
            assert!(mine.is_disjoint(&keys(source)), "a key also in {file}.ftl");
        }
        for key in &mine {
            assert_eq!(t(Lang::En, key), *key);
        }
        assert_eq!(profile::t(Lang::En, "account-title"), "Your account");
        assert_eq!(profile::t(Lang::En, "account-open"), "account-open");
        // The undo buttons of the two lists: some are the player card's too.
        for lang in [Lang::Pt, Lang::En] {
            for kind in [HiddenKind::Mute, HiddenKind::Block] {
                let (short, long) = undo_keys(kind);
                for key in [short, long] {
                    assert_ne!(profile::t(lang, key), key);
                }
            }
        }
    }

    /// The other programs hold only the texts of the main file that
    /// `build.rs` lists, as they are there.
    #[test]
    fn the_shared_texts_are_the_main_ones() {
        // The profile's are more: it has the whole appearance editor, which
        // the first sign-in shows too.
        for (shared, main, limit) in [
            (panel::SHARED_PT, PT_TEXTS, 50),
            (panel::SHARED_EN, EN_TEXTS, 50),
            (project::SHARED_PT, PT_TEXTS, 50),
            (project::SHARED_EN, EN_TEXTS, 50),
            (profile::SHARED_PT, PT_TEXTS, 130),
            (profile::SHARED_EN, EN_TEXTS, 130),
        ] {
            let main: HashSet<&str> = main.lines().collect();
            for line in shared.lines() {
                assert!(main.contains(line), "{line}");
            }
            assert!(shared.lines().count() < limit, "a panel holds too much");
        }
    }

    /// Every key of the main file written in the panel's code is a text the
    /// panel's program has. One that is missing here goes in the list of
    /// `build.rs`.
    #[test]
    fn the_panel_has_every_text_it_names() {
        let mut files = vec![
            "src/panel.rs".to_string(),
            "src/moderation.rs".to_string(),
            "src/mod_common.rs".to_string(),
        ];
        for folder in ["src/moderation", "src/ui/moderation"] {
            let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(folder);
            for entry in fs::read_dir(path).expect("the folder is there") {
                let name = entry.expect("a file").file_name();
                files.push(format!("{folder}/{}", name.to_string_lossy()));
            }
        }
        assert!(files.len() > 15, "{files:?}");
        has_what_it_names(&files, panel::message);
    }

    /// The same for the project panel. `shared_code_says_the_same_in_the_project_panel`
    /// is about the code it shares with the page.
    #[test]
    fn the_project_panel_has_every_text_it_names() {
        let files = [
            "src/project.rs",
            "src/build.rs",
            "src/incidents.rs",
            "src/ui/build.rs",
            "src/ui/workshop.rs",
            "src/ui/incidents.rs",
            "src/ui/ide/workshop.rs",
            "src/workshop/mod.rs",
            "src/workshop/indent.rs",
            "src/workshop/outcome.rs",
            "src/workshop/panel.rs",
        ];
        has_what_it_names(&files.map(str::to_string), project::message);
    }

    /// The same for the profile. The parts of the look, whose keys are made of
    /// a number, are in `shared_code_says_the_same_in_the_profile`.
    #[test]
    fn the_profile_has_every_text_it_names() {
        let files = [
            "src/profile.rs",
            "src/build_profile.rs",
            "src/look_edit.rs",
            "src/mod_common.rs",
            "src/ui/build_profile.rs",
            "src/ui/export.rs",
            "src/ui/look_editor.rs",
            "src/ui/profile/appearance.rs",
            "src/ui/profile/data.rs",
            "src/ui/profile/mod.rs",
            "src/ui/profile/reports.rs",
            "src/ui/profile/security.rs",
            "src/ui/profile/you.rs",
        ];
        has_what_it_names(&files.map(str::to_string), profile::message);
    }

    /// Every key of the main file that `files` name is one `find` finds.
    fn has_what_it_names(files: &[String], find: Find) {
        let main = keys(EN_SOURCE);
        for file in files {
            let code = css::read(file);
            // The tests at the end of a file are not in the program.
            let code = code.split("mod tests {").next().unwrap_or_default();
            for key in main
                .iter()
                .filter(|key| code.contains(&format!("\"{key}\"")))
            {
                assert!(
                    find(Lang::En, key).is_some(),
                    "{file} shows {key}, which the panel does not have"
                );
            }
        }
    }

    /// The code both programs use says the same in each of them.
    #[test]
    fn shared_code_says_the_same_in_the_panel() {
        use lambdaria_shared::moderation::{QuestionCategory, ReportPlace};
        use lambdaria_shared::protocol::ReportCategory;

        use crate::chat_wait::tests::clock_from;
        use crate::mod_common::{day_text, place_text};
        use crate::ui::report::category_key;

        let texts = || {
            let mut said = Vec::new();
            for lang in [Lang::Pt, Lang::En] {
                // This year and another one.
                for now in [0, 400 * 86_400] {
                    said.push(day_text(lang, 0, now, clock_from((2026, 12, 20))));
                }
                said.extend(ReportCategory::ALL.map(|category| t(lang, category_key(category))));
                said.extend(
                    QuestionCategory::ALL
                        .map(|category| t(lang, crate::question_report::category_key(category))),
                );
                for key in [
                    "plaza:pt:2",
                    "study:en:12",
                    "island:java/jvm:pt:1",
                    "arena:java/jvm:pt:1",
                    "lesson:paper-boats:en:1:0123456789abcdef",
                    "?",
                ] {
                    let place = ReportPlace::from_key(key);
                    said.push(place_text(lang, &place, |_| None));
                    said.push(place_text(lang, &place, |_| Some("JVM".to_string())));
                }
            }
            said
        };
        let on_the_page = texts();
        panel::use_texts();
        let in_the_panel = texts();
        let of_the_page_only = t(Lang::En, "hud-alone");
        // Another test may run on this thread.
        use_main_texts();
        assert_eq!(in_the_panel, on_the_page);
        assert_eq!(of_the_page_only, "hud-alone", "the main table is not used");
        assert_ne!(t(Lang::En, "hud-alone"), "hud-alone");
    }

    /// The same for what the project panel shares with the page: a date, and
    /// the names of the badges.
    #[test]
    fn shared_code_says_the_same_in_the_project_panel() {
        use lambdaria_shared::build::Insignia;
        use lambdaria_shared::content::Track;

        use crate::build_profile::insignia_label;
        use crate::ui::legal::date_text;

        let texts = || {
            let mut said: Vec<String> = (1..=12)
                .map(|month| date_text(Lang::En, (2026, month, 28)))
                .collect();
            let track = Track::Java;
            let id = "slow-query".to_string();
            let badges = [
                Insignia::Stage { track, n: 2 },
                Insignia::Portfolio { track },
                Insignia::Incident { track, id },
            ];
            for badge in &badges {
                said.push(insignia_label(Lang::Pt, badge, None, false));
                said.push(insignia_label(Lang::En, badge, Some("Slow query"), true));
            }
            said
        };
        let on_the_page = texts();
        project::use_texts();
        let in_the_panel = texts();
        // Another test may run on this thread.
        use_main_texts();
        assert_eq!(in_the_panel, on_the_page);
        assert!(on_the_page[0].contains("January"), "{on_the_page:?}");
    }

    /// The same for what the profile shares with the page: the parts of the
    /// look, the errors of the download, the badges, and the places and
    /// subjects of a report.
    #[test]
    fn shared_code_says_the_same_in_the_profile() {
        use lambdaria_shared::build::Insignia;
        use lambdaria_shared::content::Track;
        use lambdaria_shared::moderation::ReportPlace;
        use lambdaria_shared::protocol::ReportCategory;

        use crate::api::{ApiError, export_error_key};
        use crate::build_profile::insignia_label;
        use crate::chat_wait::tests::clock_from;
        use crate::look_edit::{Extra, FACINGS, Part};
        use crate::mod_common::{day_text, place_text};
        use crate::ui::report::category_key;

        let texts = || {
            let mut said = Vec::new();
            for lang in [Lang::Pt, Lang::En] {
                for part in Part::ALL {
                    said.push(t(lang, part.key()));
                    said.extend((0..part.count()).map(|n| {
                        let number = [("n", i64::from(n) + 1)];
                        t_with(lang, &part.option_key(n), &number)
                    }));
                }
                said.extend(Extra::ALL.map(|extra| t(lang, extra.key())));
                said.extend(FACINGS.map(|key| t(lang, key)));
                said.extend(
                    [
                        ApiError::Network,
                        ApiError::BadBody,
                        ApiError::Status(401),
                        ApiError::Status(403),
                        ApiError::Status(429),
                        ApiError::Status(500),
                    ]
                    .map(|error| t(lang, export_error_key(error))),
                );
                said.extend(ReportCategory::ALL.map(|category| t(lang, category_key(category))));
                said.push(day_text(lang, 0, 0, clock_from((2026, 12, 20))));
                for key in ["plaza:pt:2", "study:en:12", "island:java/jvm:pt:1", "?"] {
                    said.push(place_text(lang, &ReportPlace::from_key(key), |_| None));
                }
                for track in Track::ALL.into_iter().filter(|track| *track != Track::Core) {
                    let badge = Insignia::Portfolio { track };
                    said.push(insignia_label(lang, &badge, None, false));
                }
            }
            said
        };
        let on_the_page = texts();
        profile::use_texts();
        let in_the_profile = texts();
        // Another test may run on this thread.
        use_main_texts();
        assert_eq!(in_the_profile, on_the_page);
    }

    /// Every text of both languages, with every kind of argument, is the
    /// text Fluent itself gives for the same file.
    #[test]
    fn every_text_is_the_one_fluent_gives() {
        use fluent_bundle::{FluentArgs, FluentBundle, FluentResource, FluentValue};

        // Book ch. 20 (function pointers): each file has its own function.
        type Ours = fn(Lang, &str, &[(&str, Arg)]) -> String;
        let of_main: Ours = t_args;
        let of_panel: Ours = panel::t_args;
        let of_project: Ours = project::t_args;
        let of_profile: Ours = profile::t_args;

        // Every number and word a choice in the files looks for, others
        // around them, and texts that look like what the code looks for.
        let mut values: Vec<Arg> = (-2..=32).map(Arg::Num).collect();
        values.extend([100, 111, 1_000_000].map(Arg::Num));
        values.extend(["today", "tomorrow", "this", "Zé", "{$n}|*=", ""].map(Arg::Text));
        // A number written as a text is a word to Fluent, not a number.
        values.extend(["0", "1", "12", "one", "other"].map(Arg::Text));
        // Each file, the texts made of it, and for a panel's the main file
        // too, whose messages it may name.
        for (ours, lang, source, texts, beside) in [
            (of_main, Lang::Pt, PT_SOURCE, PT_TEXTS, None),
            (of_main, Lang::En, EN_SOURCE, EN_TEXTS, None),
            (
                of_panel,
                Lang::Pt,
                panel::PT_SOURCE,
                panel::PT_TEXTS,
                Some((PT_SOURCE, PT_TEXTS)),
            ),
            (
                of_panel,
                Lang::En,
                panel::EN_SOURCE,
                panel::EN_TEXTS,
                Some((EN_SOURCE, EN_TEXTS)),
            ),
            (
                of_project,
                Lang::Pt,
                project::PT_SOURCE,
                project::PT_TEXTS,
                Some((PT_SOURCE, PT_TEXTS)),
            ),
            (
                of_project,
                Lang::En,
                project::EN_SOURCE,
                project::EN_TEXTS,
                Some((EN_SOURCE, EN_TEXTS)),
            ),
            (
                of_profile,
                Lang::Pt,
                profile::PT_SOURCE,
                profile::PT_TEXTS,
                Some((PT_SOURCE, PT_TEXTS)),
            ),
            (
                of_profile,
                Lang::En,
                profile::EN_SOURCE,
                profile::EN_TEXTS,
                Some((EN_SOURCE, EN_TEXTS)),
            ),
        ] {
            let mut bundle = FluentBundle::new(vec![lang.tag().parse().expect("a tag")]);
            // Fluent marks where an argument starts and ends with invisible
            // characters, for languages written in both directions.
            bundle.set_use_isolating(false);
            for source in [Some(source), beside.map(|(source, _)| source)]
                .into_iter()
                .flatten()
            {
                let resource = FluentResource::try_new(source.to_string()).expect("valid .ftl");
                bundle.add_resource(resource).expect("no key twice");
            }
            // The names after every `$` of the texts.
            let texts = [Some(texts), beside.map(|(_, texts)| texts)];
            let names: BTreeSet<&str> = texts
                .into_iter()
                .flatten()
                .flat_map(|texts| texts.split('$').skip(1))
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
                    assert_eq!(ours(lang, &key, &args), expected, "{key} with {args:?}");
                }
                // With no arguments the gaps show the same way.
                let expected = bundle.format_pattern(pattern, None, &mut Vec::new());
                assert_eq!(ours(lang, &key, &[]), expected, "{key} with no arguments");
            }
        }
    }
}
