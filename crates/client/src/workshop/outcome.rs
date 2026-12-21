//! Reading the Python worker's messages (`workshop/python-worker.js`).
//! Pure, so the host tests check it without a browser.

use lambdaria_shared::workshop::RunOutcome;

/// The message the worker posts once Pyodide has loaded and it can take a
/// job. Every other message is a `RunOutcome` as JSON.
pub const READY_MESSAGE: &str = "ready";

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
        assert_eq!(parse_outcome(r#"{"outcome":"pass"}"#), RunOutcome::Pass);
    }

    #[test]
    fn outcome_failure_has_test_name_and_message() {
        let outcome = parse_outcome(
            r#"{"outcome":"fail","test":"test_add","message":"assert add(2, 2) == 4"}"#,
        );
        assert_eq!(
            outcome,
            RunOutcome::Fail {
                test: "test_add".into(),
                message: "assert add(2, 2) == 4".into(),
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
        ] {
            assert!(
                matches!(parse_outcome(garbage), RunOutcome::Error { .. }),
                "{garbage:?} should be an error"
            );
        }
    }

    #[test]
    fn timeout_constant_is_five_seconds() {
        assert_eq!(RUN_TIMEOUT, std::time::Duration::from_secs(5));
    }
}
