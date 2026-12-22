//! Reading the Python worker's messages (`workshop/python-worker.js`).
//! Pure, so the host tests check it without a browser.

use lambdaria_shared::workshop::RunOutcome;

/// The message the worker posts once Pyodide has loaded and it can take a
/// job.
const READY_MESSAGE: &str = "ready";

/// What a worker says while it loads.
#[derive(Debug, Clone, PartialEq, Eq, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WorkerNews {
    /// It can take a job.
    Ready,
    /// This many bytes of the runtime have arrived.
    Loaded(u64),
    /// The runtime did not load, and why (for the console).
    LoadFailed(String),
}

/// Reads one message of a worker that is loading. Anything else it could
/// say means the load went wrong.
pub fn parse_news(message: &str) -> WorkerNews {
    if message == READY_MESSAGE {
        return WorkerNews::Ready;
    }
    // Book ch. 6 (enums): serde reads `{"loaded":5}` as the variant
    // `Loaded(5)`, the JSON name being the variant's.
    serde_json::from_str(message)
        .unwrap_or_else(|e| WorkerNews::LoadFailed(format!("unreadable worker message: {e}")))
}

/// Turns one message from the worker into a `RunOutcome`. Anything that is
/// not a valid outcome (a bug in the worker, a truncated message) becomes
/// an `Error`, so a run always ends with something to show.
pub fn parse_outcome(message: &str) -> RunOutcome {
    // Book ch. 9 (Result): `from_str` answers `Ok(outcome)` or `Err(e)`;
    // `match` handles both, so a bad message is a value, never a panic.
    // The type annotation picks the shape serde parses into: an unknown
    // `outcome` tag or a missing field is an `Err` too.
    match serde_json::from_str::<RunOutcome>(message) {
        Ok(outcome) => outcome,
        Err(e) => RunOutcome::Error {
            message: format!("unreadable runner message: {e}"),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::workshop::RUN_TIMEOUT;

    #[test]
    fn outcome_pass_parses() {
        assert_eq!(
            parse_outcome(r#"{"outcome":"pass","total":4}"#),
            RunOutcome::Pass { total: 4 }
        );
    }

    #[test]
    fn outcome_failure_has_test_name_and_message() {
        let outcome = parse_outcome(
            r#"{"outcome":"fail","test":"test_add","message":"assert add(2, 2) == 4","failed":1,"total":4}"#,
        );
        assert_eq!(
            outcome,
            RunOutcome::Fail {
                test: "test_add".into(),
                message: "assert add(2, 2) == 4".into(),
                failed: 1,
                total: 4,
            }
        );
    }

    #[test]
    fn outcome_error_parses() {
        let outcome =
            parse_outcome(r#"{"outcome":"error","message":"ZeroDivisionError: division by zero"}"#);
        assert_eq!(
            outcome,
            RunOutcome::Error {
                message: "ZeroDivisionError: division by zero".into(),
            }
        );
    }

    #[test]
    fn garbage_message_is_error() {
        for garbage in [
            "",
            "ready?",
            "{",
            r#"{"outcome":"won"}"#,
            r#"{"outcome":"fail"}"#,
            // An old worker, which did not count.
            r#"{"outcome":"pass"}"#,
        ] {
            assert!(
                matches!(parse_outcome(garbage), RunOutcome::Error { .. }),
                "{garbage:?} should be an error"
            );
        }
    }

    #[test]
    fn loading_news_parse() {
        assert_eq!(parse_news("ready"), WorkerNews::Ready);
        assert_eq!(parse_news(r#"{"loaded":512}"#), WorkerNews::Loaded(512));
        let missing = r#"{"load_failed":"pyodide.asm.wasm: HTTP 404"}"#;
        assert_eq!(
            parse_news(missing),
            WorkerNews::LoadFailed("pyodide.asm.wasm: HTTP 404".into())
        );
        // An unknown message ends the wait instead of prolonging it.
        for garbage in ["", "{}", r#"{"loaded":-1}"#, r#"{"outcome":"timeout"}"#] {
            assert!(
                matches!(parse_news(garbage), WorkerNews::LoadFailed(_)),
                "{garbage:?} should be a failed load"
            );
        }
    }

    #[test]
    fn timeout_constant_is_five_seconds() {
        assert_eq!(RUN_TIMEOUT, std::time::Duration::from_secs(5));
    }
}
