//! Build mode (M4.5): the player's own repository, linked to a track
//! project, and the CI results the server reads from GitHub (build mode
//! spec, ADRs 041–045).
//!
//! - [`store`] keeps the two tables, `build_projects` and `build_results`
//!   (migration 0016).
//! - [`github`] reads GitHub's public API, with no token, behind the rate
//!   guard (ADR 042).
//! - [`rules`] decides what may be linked, what a check saves and what
//!   the screen and the profile show (spec §3.4, §6–§7).
//! - [`routes`] serves `/me/build/*` and `/build/profile/{handle}`.

// Book ch. 7 (modules): `pub mod` lets the integration tests in `tests/`
// reach the store and the reader; the routes and the rules stay private
// to the crate, reached only through HTTP.
pub mod github;
pub(crate) mod routes;
pub(crate) mod rules;
pub mod store;

/// The GitHub client the server's routes share: the real reader, over
/// HTTPS.
pub(crate) type BuildGitHub = github::GitHubClient<github::HttpGitHubReader>;
