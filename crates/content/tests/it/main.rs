//! Every integration test of this crate, built as one test binary.
//!
// Book ch. 11 (test organization): each file directly in `tests/` is a crate
// of its own, linked against all the dependencies, which fills `target/`.
// A folder with a `main.rs` is one crate, and its other files are modules,
// so the dependencies are linked once. A test's full name starts with its
// module: `cargo test --test it -- quiz::`.

mod common;

mod atlas;
mod bias;
mod copied;
mod folders;
mod further_reading;
mod gaps;
mod ids;
mod incidents;
mod lessons;
mod links;
mod parity;
mod project;
mod quiz;
mod quiz_variants;
mod run;
mod variants;
mod view;
mod workflows;
mod workshop;
