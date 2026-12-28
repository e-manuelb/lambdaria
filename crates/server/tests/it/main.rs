//! The server's integration tests, built as one test binary. The ones that
//! check what may be in the logs are in `tests/logs/`; here a few read the
//! errors only, to know why a request failed.
//!
// Book ch. 11 (test organization): a folder with a `main.rs` is one test
// crate, and its other files are modules, so the dependencies are linked
// once. Each file directly in `tests/` would be a crate of its own, linked
// again, which fills `target/`.

// Book ch. 7 (modules): `#[path]` names the file of a module that is not
// where Rust would look, here the helpers both test binaries share.
#[path = "../support/mod.rs"]
mod support;

mod appeals;
mod auth;
mod ban;
mod blocks;
mod boss;
mod build;
mod build_github;
mod build_incidents;
mod build_store;
mod chat;
mod chat_mute;
mod circle;
mod circle_chat;
mod content;
mod db;
mod deadlines;
mod direct;
mod duel;
mod friend_messages;
mod friends;
mod group;
mod group_fight;
mod health;
mod help_line;
mod invites;
mod look;
mod moderation;
mod moderation_store;
mod plaza;
mod presence;
mod privacy;
mod profile;
mod progress;
mod question_reports;
mod receipts;
mod report;
mod restore;
mod retention;
mod review;
mod safety;
mod snippets;
mod study;
mod study_refusals;
mod study_variants;
mod takeover;
mod typing;
mod world;
mod ws;
