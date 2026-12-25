//! Lambdaria's content format: the lesson and assessment types, their
//! parsers and the checks that CI runs on `content/` and on
//! `lambdaria-quiz` (ADR 013). The server will reuse this
//! library to import the content; the client never depends on it.

// Book ch. 7 (modules): one file per part of the crate.
pub mod atlas;
pub mod baseline;
pub mod bias;
pub mod bundle;
pub mod check;
pub mod copied;
pub mod cross;
pub mod duel;
pub mod error;
pub mod gaps;
pub mod ids;
pub mod incident;
pub mod lesson;
pub mod pair;
pub mod parity;
pub mod project;
pub mod quiz;
pub mod reading;
pub mod run;
pub mod stats;
pub mod varies;
pub mod view;
pub mod workshop;
