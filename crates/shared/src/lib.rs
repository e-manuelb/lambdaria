//! Code shared by the Lambdaria server and client: today the protocol, the
//! languages, the account and chat rules, lesson circles, the maps, path finding, the
//! content ids, the lesson views, the progress rules, the review ladder,
//! the study protocol's pieces, friendship lists, the solo boss battle, the
//! quiz duel, the group battle, the places of the world with who may enter
//! them, build mode's shapes and rules, the workshop's run outcome, the
//! moderation rules and shapes, and URL encoding; more game rules come later.
//! It must stay free of runtime-specific dependencies.

// Book ch. 7 (modules): declares the modules that live in `src/account.rs`,
// `src/battle.rs`, `src/build.rs`, `src/chat.rs`, `src/circle.rs`, `src/content.rs`,
// `src/duel.rs`, `src/friends.rs`, `src/group.rs`, `src/lang.rs`,
// `src/lesson.rs`, `src/map.rs`, `src/moderation.rs`, `src/path.rs`,
// `src/progress.rs`, `src/protocol.rs`, `src/report.rs`, `src/review.rs`,
// `src/study.rs`, `src/text.rs`, `src/url.rs`, `src/walk.rs`,
// `src/workshop.rs` and `src/world.rs`.
pub mod account;
pub mod battle;
pub mod build;
pub mod chat;
pub mod circle;
pub mod content;
pub mod direct;
pub mod duel;
pub mod friends;
pub mod group;
pub mod lang;
pub mod lesson;
pub mod map;
pub mod moderation;
pub mod path;
pub mod progress;
pub mod protocol;
pub mod report;
pub mod review;
pub mod study;
pub mod text;
pub mod url;
pub mod walk;
pub mod workshop;
pub mod world;

// Book ch. 7 (re-exports): `pub use` makes `lambdaria_shared::Lang` a
// shorter path to the same type as `lambdaria_shared::lang::Lang`.
pub use lang::Lang;

/// Returns this crate's version, for example `"0.1.0"`.
///
/// Book ch. 14.3 (Cargo workspaces): the version is inherited from
/// `[workspace.package]` in the root `Cargo.toml`, and Cargo passes it to the
/// compiler as the `CARGO_PKG_VERSION` environment variable.
pub const fn crate_version() -> &'static str {
    // `env!` reads the variable at compile time, so the result is a string
    // literal baked into the binary and the function can be `const`.
    env!("CARGO_PKG_VERSION")
}

// Book ch. 11 (writing tests): `#[cfg(test)]` compiles this module only for
// `cargo test`, so tests never end up in the release build.
#[cfg(test)]
mod tests {
    // Book ch. 7 (modules): `super` is the parent module, the crate root here.
    use super::*;

    #[test]
    fn crate_version_is_semver() {
        assert_eq!(crate_version().split('.').count(), 3);
    }
}
