//! Lambdaria's content format: the lesson types, their parser and the
//! checks that CI runs on `content/` (ADR 013). The server will reuse this
//! library to import the content; the client never depends on it.

// Book ch. 7 (modules): one file per part of the crate.
pub mod check;
pub mod error;
pub mod lesson;
pub mod stats;
