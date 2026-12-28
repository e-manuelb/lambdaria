//! Hiding the reported message from the players (ADR 066): when the button
//! shows, and what the server's answers mean. The message is not deleted, and
//! the report stays as it is.

use lambdaria_shared::moderation::{MessageState, ReportDetail, Role};

use super::ModError;
use crate::mod_common::{RefusalBody, read_done};

/// Whether the button shows: only while the players still see the message, and
/// on a held report only for an owner. A decided report has it too. The
/// server checks all of it again, and whose message it is.
pub fn may_hide(report: &ReportDetail, role: Option<Role>) -> bool {
    report.message == Some(MessageState::Shown) && (!report.held || role == Some(Role::Owner))
}

/// Reads the answer: what became of the message, or why nothing did. One that
/// was already hidden is a success as well. One that is gone is no error
/// either: there is nothing left to try again.
pub fn read_hidden(status: u16, body: &str) -> Result<MessageState, ModError> {
    // Book ch. 9 (`Result`): `map` changes what is in an `Ok`, and an `Err`
    // passes through as it is.
    let done = read_done(status, body).map(|()| MessageState::Hidden);
    let gone = serde_json::from_str::<RefusalBody>(body)
        .is_ok_and(|refusal| refusal.reason == "message_gone");
    if done.is_err() && gone {
        return Ok(MessageState::Gone);
    }
    done
}

/// Why the message was not hidden. Without an answer it may have been, and
/// pressing again is safe: the second time is a success too.
pub(super) fn hide_error(error: ModError) -> &'static str {
    match error {
        ModError::NoHoldKey => "mod-hide-no-key",
        error => error.key(),
    }
}

#[cfg(test)]
mod tests {
    use lambdaria_shared::moderation::ReportStatus;

    use super::*;
    use crate::moderation::tests::report;

    const MODERATOR: Option<Role> = Some(Role::Moderator);
    const OWNER: Option<Role> = Some(Role::Owner);

    #[test]
    fn the_button_follows_the_state_of_the_message() {
        for (message, shows) in [
            (Some(MessageState::Shown), true),
            (Some(MessageState::Hidden), false),
            (Some(MessageState::Gone), false),
            // Made from a player's card: about no message.
            (None, false),
        ] {
            let mut report = report(2);
            report.message = message;
            for status in [
                ReportStatus::Open,
                ReportStatus::Dismissed,
                ReportStatus::Acted,
            ] {
                report.status = status;
                assert_eq!(may_hide(&report, MODERATOR), shows, "{message:?}");
                assert_eq!(may_hide(&report, OWNER), shows, "{message:?}");
            }
            // A held report is an owner's.
            report.held = true;
            assert!(!may_hide(&report, MODERATOR));
            assert!(!may_hide(&report, None));
            assert_eq!(may_hide(&report, OWNER), shows);
        }
    }

    #[test]
    fn each_answer_is_read() {
        assert_eq!(read_hidden(204, ""), Ok(MessageState::Hidden));
        let gone = r#"{"error":"conflict","reason":"message_gone"}"#;
        assert_eq!(read_hidden(409, gone), Ok(MessageState::Gone));
        for (status, reason, error) in [
            (409, "no_message", ModError::Refused),
            (409, "account_gone", ModError::AccountGone),
            (403, "own_account", ModError::OwnAccount),
            (403, "target_is_owner", ModError::TargetIsOwner),
            (403, "target_is_moderator", ModError::TargetIsModerator),
            (503, "no_hold_key", ModError::NoHoldKey),
        ] {
            let body = format!(r#"{{"reason":"{reason}"}}"#);
            assert_eq!(read_hidden(status, &body), Err(error), "{reason}");
        }
        assert_eq!(read_hidden(500, ""), Err(ModError::Broken));
    }

    #[test]
    fn a_missing_key_has_a_text_of_its_own() {
        assert_eq!(hide_error(ModError::NoHoldKey), "mod-hide-no-key");
        assert_eq!(hide_error(ModError::Offline), "mod-error-offline");
        assert_eq!(
            hide_error(ModError::TargetIsOwner),
            "mod-error-target-owner"
        );
    }
}
