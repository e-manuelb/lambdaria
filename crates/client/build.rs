//! Build script: turns the Fluent files in `locales/` into the texts that go
//! inside the `.wasm`. Fluent's own parser reads them here, on the computer
//! that compiles, so neither the parser nor the comments are downloaded by
//! the players.
//!
//! Each message becomes one line, `key=text`, in the order of the keys. What
//! changes inside a text stays in braces:
//!
//! - `{$name}`: an argument;
//! - `{other-key}`: another message;
//! - `{$count|0=none|one=one new|*=many new}`: a choice, one `|case=text`
//!   for each case; `*` is the default, always the last. A case is a number
//!   (`0`), a word (`today`) or `one`, the singular; a number given as
//!   `Arg::Text` is a word.
//!
//! `src/i18n.rs` fills them in. It covers the part of Fluent the game uses;
//! anything else in a `.ftl` file stops the build here, saying which message
//! has it, instead of showing wrong on the screen.

use std::path::Path;
use std::{env, fs};

// The reading itself, in a file of its own because the tests use it too.
mod build_texts;

/// The messages of `main.ftl` that the moderation panel shows too. It is a
/// program of its own, without the rest of that file. The ones these name
/// come with them. A test of `src/i18n.rs` finds what is missing here.
const PANEL_SHARED: [&str; 31] = [
    "account-hidden-loading",
    "account-no-name",
    "appeal-error-already",
    "chat-lang-en",
    "chat-lang-pt",
    "dialog-cancel",
    "dialog-close",
    "lessons-retry",
    "mod-cat-child-safety",
    "mod-cat-harassment",
    "mod-cat-hate",
    "mod-cat-name",
    "mod-cat-other",
    "mod-cat-personal-info",
    "mod-cat-sexual",
    "mod-cat-spam",
    "mod-room-island",
    "mod-room-lesson",
    "mod-room-lesson-unknown",
    "mod-room-other",
    "mod-title",
    "place-arena",
    "place-island",
    "question-other",
    "question-typo",
    "question-unclear",
    "question-wrong-answer",
    "room-plaza",
    "room-study",
    "sanction-date",
    "sanction-message",
];

/// The same for the project panel (Project, Bench and On call), a program of
/// its own too.
const PROJECT_SHARED: [&str; 40] = [
    "at-time",
    "build-external",
    "build-title",
    "build-unlink",
    "catalog-tracks",
    "dialog-close",
    "ide-files",
    "ide-run",
    "ide-terminal",
    "insignia-incident",
    "insignia-incident-untitled",
    "insignia-portfolio",
    "insignia-stage",
    "insignia-unearned",
    "legal-date",
    "lessons-loading",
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
    "profile-error-network",
    "study-server-error",
    "track-c-cpp",
    "track-csharp",
    "track-go",
    "track-java",
    "track-js-ts",
    "track-kotlin",
    "track-php",
    "track-python",
    "track-ruby",
    "track-rust",
];

/// The same for the windows of a group, the third program of this kind.
const GROUP_SHARED: [&str; 12] = [
    "battle-back",
    "battle-island-chip",
    "catalog-boss",
    "chat-button",
    "dialog-cancel",
    "dialog-close",
    "group-lost-lobby",
    "group-sign",
    "group-sign-fighting",
    "group-sign-full",
    "group-sign-own",
    "group-signs-title",
];

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=build_texts.rs");
    println!("cargo:rerun-if-changed=locales");
    // Two checkouts that share one `target` folder share this script's output
    // as well, and going from one to the other changes no date in `locales`.
    // `touch src/lib.rs` compiles the crate again there; this line makes it
    // read the texts again too.
    println!("cargo:rerun-if-changed=src/lib.rs");
    // Cargo gives a build script a folder for what it writes.
    let out = env::var("OUT_DIR").expect("Cargo sets OUT_DIR");
    for lang in ["pt", "en"] {
        let read = |file: &str| {
            fs::read_to_string(format!("locales/{lang}/{file}")).expect("the locale file is there")
        };
        let main = read("main.ftl");
        let (panel, project) = (read("panel.ftl"), read("project.ftl"));
        let group = read("group.ftl");
        // The page has the first table, and each panel two of the others.
        for (file, name, texts) in [
            (
                "main.ftl",
                format!("{lang}.txt"),
                build_texts::messages(&main),
            ),
            (
                "panel.ftl",
                format!("panel-{lang}.txt"),
                build_texts::messages_beside(&panel, &main),
            ),
            (
                "main.ftl",
                format!("shared-{lang}.txt"),
                build_texts::only(&main, &PANEL_SHARED),
            ),
            (
                "project.ftl",
                format!("project-{lang}.txt"),
                build_texts::messages_beside(&project, &main),
            ),
            (
                "main.ftl",
                format!("project-shared-{lang}.txt"),
                build_texts::only(&main, &PROJECT_SHARED),
            ),
            (
                "group.ftl",
                format!("group-{lang}.txt"),
                build_texts::messages_beside(&group, &main),
            ),
            (
                "main.ftl",
                format!("group-shared-{lang}.txt"),
                build_texts::only(&main, &GROUP_SHARED),
            ),
        ] {
            // Book ch. 9 (`panic!` or `Result`): a build script has nobody to
            // hand an error to, so a wrong file stops the build with its
            // reason.
            let texts = texts.unwrap_or_else(|reason| panic!("locales/{lang}/{file}: {reason}"));
            fs::write(Path::new(&out).join(name), texts).expect("OUT_DIR is ours");
        }
    }
}
