//! The workshop (M4.5, build mode spec §8): what a run of a practice
//! exercise ends with, and what the client needs to run one.
//!
//! The code runs only in the player's browser, in a Web Worker (ADR 041,
//! ADR 043); the server never runs, stores or receives it. A workshop run
//! is practice: it counts for nothing (ADR 045), so the browser is trusted
//! to report its own outcome to the player and to no one else.

use serde::{Deserialize, Serialize};

/// How a workshop run ended. The Python worker
/// (`crates/client/workshop/python-worker.js`) posts this shape as JSON,
/// for example `{"outcome":"fail","test":"test_add","message":"..."}`.
///
/// The messages are Python's own words (an exception or an `assert`
/// message) or internal ones (the runtime did not load); the client wraps
/// them in a translated sentence, so no interface text lives here.
// Book ch. 6 (enums): each variant carries only the data that case needs;
// `Pass` and `Timeout` carry none. serde's `tag = "outcome"` writes the
// variant's name as a field next to the variant's data.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "outcome", rename_all = "snake_case")]
pub enum RunOutcome {
    /// The player's code ran and every visible test passed.
    Pass,
    /// The player's code ran, but a test's `assert` failed: the first
    /// failing test's name and the assertion's message (the `assert` line
    /// itself when the assertion has no message).
    Fail { test: String, message: String },
    /// The code raised an exception (or did not compile), or the runtime
    /// could not start: Python's message, such as `"NameError: name 'x' is
    /// not defined"`.
    Error { message: String },
    /// The run did not answer within the time limit and was stopped.
    Timeout,
}

/// One workshop exercise as the client receives it: enough to show it and
/// run it.
///
/// Provisional: M4.5 Task 15 defines the content format and the route
/// (`GET /content/workshop/{track}`) and may add fields (the island it
/// follows, the runtime). The solution is never sent.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExerciseView {
    /// The exercise's id, unique in its track, such as `"01-sum"`.
    pub id: String,
    /// The statement in the player's language (Markdown).
    pub statement: String,
    /// The code the editor starts with.
    pub start: String,
    /// The visible tests: Python source defining `test_*` functions that
    /// use `assert`, run after the player's code in the same namespace.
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
        };
        assert_eq!(
            serde_json::to_string(&fail).unwrap(),
            r#"{"outcome":"fail","test":"test_add","message":"boom"}"#
        );
        assert_eq!(
            serde_json::to_string(&RunOutcome::Pass).unwrap(),
            r#"{"outcome":"pass"}"#
        );
        assert_eq!(
            serde_json::to_string(&RunOutcome::Timeout).unwrap(),
            r#"{"outcome":"timeout"}"#
        );
    }
}
