//! The workshop (M4.5, build mode spec §8): what a run of a practice
//! exercise ends with, and what the client needs to run one.
//!
//! The code runs only in the player's browser, in a Web Worker (ADR 041,
//! ADR 043); the server never runs, stores or receives it. A workshop run
//! is practice: it counts for nothing (ADR 045), so the browser is trusted
//! to report its own outcome to the player and to no one else.

use serde::{Deserialize, Serialize};

use crate::content::IslandRef;

/// How a workshop run ended. The Python worker
/// (`crates/client/workshop/python-worker.js`) posts this shape as JSON,
/// for example `{"outcome":"pass","total":4}`.
///
/// The messages are Python's own words (an exception or an `assert`
/// message) or internal ones (the runtime did not load, the tests have no
/// test function); the client wraps them in a translated sentence, so no
/// interface text lives here.
/// The harness cuts a long one, and ends it with `[…]`.
// Book ch. 6 (enums): each variant carries only the data that case needs;
// `Timeout` carries none. serde's `tag = "outcome"` writes the variant's
// name as a field next to the variant's data.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "outcome", rename_all = "snake_case")]
pub enum RunOutcome {
    /// The player's code ran and every visible test (`total` of them)
    /// passed.
    Pass { total: u32 },
    /// The player's code ran, but a test's `assert` failed: the first
    /// failing test's name and the assertion's message (the `assert` line
    /// itself when the assertion has no message), and how many of the
    /// `total` tests did not pass.
    Fail {
        test: String,
        message: String,
        failed: u32,
        total: u32,
    },
    /// The code raised an exception before any test failed (or did not
    /// compile), or the runtime could not start: Python's message, such as
    /// `"NameError: name 'x' is not defined"`.
    Error { message: String },
    /// The run did not answer within the time limit and was stopped.
    Timeout,
}

/// The language runtime that runs an exercise in the browser (ADR 043).
/// Only Python today.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Runtime {
    Python,
}

impl Runtime {
    /// The runtime an exercise's `meta.toml` names, such as `"python"`.
    pub fn from_id(id: &str) -> Option<Runtime> {
        match id {
            "python" => Some(Runtime::Python),
            _ => None,
        }
    }
}

/// One workshop exercise as the client receives it from
/// `GET /content/workshop/{track}`: enough to list it, show it and run it.
/// The solution is never sent.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExerciseView {
    /// The exercise's id, unique in the content, such as `"ticket-total"`.
    /// The route's list is already in the order to show.
    pub id: String,
    /// The island whose lessons the exercise practices.
    pub island: IslandRef,
    /// What runs it.
    pub runtime: Runtime,
    /// The statement in the player's language: Markdown whose first line
    /// is the exercise's `# Title`.
    pub statement: String,
    /// The code the editor starts with.
    pub start: String,
    /// The visible tests: Python source defining `test_*` functions that
    /// use `assert`, run after the player's code in the same namespace. At
    /// least one of them is top-level; the content check refuses the rest.
    pub tests: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn run_outcome_wire_shape() {
        let fail = RunOutcome::Fail {
            test: "test_add".into(),
            message: "boom".into(),
            failed: 1,
            total: 4,
        };
        assert_eq!(
            serde_json::to_string(&fail).unwrap(),
            r#"{"outcome":"fail","test":"test_add","message":"boom","failed":1,"total":4}"#
        );
        assert_eq!(
            serde_json::to_string(&RunOutcome::Pass { total: 4 }).unwrap(),
            r#"{"outcome":"pass","total":4}"#
        );
        assert_eq!(
            serde_json::to_string(&RunOutcome::Timeout).unwrap(),
            r#"{"outcome":"timeout"}"#
        );
    }
}
