//! Build mode (M4.5): the player's own repository, linked to a track
//! project, and the CI results the server reads from GitHub (build mode
//! spec, ADRs 041–045).
//!
//! - [`store`] keeps the two tables, `build_projects` and `build_results`
//!   (migration 0016).
//!
//! The GitHub reader (Task 6) and the routes (Task 7) join this module
//! later.

// Book ch. 7 (modules): `pub mod` lets the integration tests in `tests/`
// reach the store; the routes added later stay private to the crate.
pub mod store;
