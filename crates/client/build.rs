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

/// The same for the profile, which also has the appearance editor of the first
/// sign-in and the question of the ban screen.
const PROFILE_SHARED: [&str; 113] = [
    "account-delete",
    "account-deleting",
    "account-error-delete",
    "account-export",
    "account-export-busy",
    "account-export-done",
    "account-export-failed",
    "account-export-offline",
    "account-export-refused",
    "account-export-running",
    "account-export-signed-out",
    "account-hidden-loading",
    "account-no-name",
    "account-title",
    "action-unblock",
    "build-external",
    "card-workshop",
    "chat-lang-en",
    "chat-lang-pt",
    "delete-backups",
    "delete-cannot-undo",
    "delete-confirm",
    "delete-item-account",
    "delete-item-consent",
    "delete-item-lists",
    "delete-item-messages",
    "delete-item-profile",
    "delete-lead",
    "delete-title",
    "dialog-cancel",
    "dialog-close",
    "hud-build",
    "insignia-incident",
    "insignia-incident-untitled",
    "insignia-portfolio",
    "insignia-stage",
    "insignia-unearned",
    "lessons-retry",
    "link-privacy",
    "link-terms",
    "look-all-facings",
    "look-beard",
    "look-cap",
    "look-dress-hint",
    "look-extras",
    "look-facing-back",
    "look-facing-back-left",
    "look-facing-back-right",
    "look-facing-front",
    "look-facing-front-left",
    "look-facing-front-right",
    "look-facing-left",
    "look-facing-right",
    "look-glasses",
    "look-hair",
    "look-hair-bald",
    "look-hair-bun",
    "look-hair-color",
    "look-hair-color-0",
    "look-hair-color-1",
    "look-hair-color-2",
    "look-hair-color-3",
    "look-hair-color-4",
    "look-hair-color-5",
    "look-hair-long",
    "look-hair-short",
    "look-preview",
    "look-random",
    "look-shirt",
    "look-shirt-0",
    "look-shirt-1",
    "look-shirt-2",
    "look-shirt-3",
    "look-shirt-4",
    "look-shirt-5",
    "look-shirt-6",
    "look-shirt-7",
    "look-skin",
    "look-skin-n",
    "look-stand",
    "look-turn-left",
    "look-turn-right",
    "look-walk",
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
    "place-arena",
    "profile-build-repo-hidden",
    "profile-build-xp-short",
    "profile-insignias",
    "profile-workshop-line",
    "room-plaza",
    "room-study",
    "sanction-date",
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
        let profile = read("profile.ftl");
        // The page has the first table, and each other program two of the
        // others.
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
                "profile.ftl",
                format!("profile-{lang}.txt"),
                build_texts::messages_beside(&profile, &main),
            ),
            (
                "main.ftl",
                format!("profile-shared-{lang}.txt"),
                build_texts::only(&main, &PROFILE_SHARED),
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
