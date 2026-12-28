//! The tests that read the logs, in a test binary of their own.
//!
//! `tracing` decides once per log call site whether anyone listens, for the
//! whole process. Next to tests running in parallel without a subscriber, a
//! capture misses lines at random, and a test that looks for a secret in the
//! logs then passes without having looked. So every test added here captures
//! the logs, through `support::capture::capture`.

#[path = "../support/mod.rs"]
mod support;

mod appeal_logs;
mod build_logs;
mod chat_logs;
mod circle_logs;
mod duel_logs;
mod group_logs;
mod import;
mod login_logs;
mod moderation_logs;
mod question_report_logs;
mod receipt_logs;
mod report_logs;
mod retention_logs;
mod study_logs;
mod world_logs;
