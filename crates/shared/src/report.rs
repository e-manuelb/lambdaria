//! Report rules shared by the server and the client (ADR 027): what the
//! optional details of a report may hold.
//!
//! The details follow the chat's text rules ([`crate::text::clean_line`]),
//! with a longer limit. The client checks them early; the server checks
//! them again, since it never trusts the client.

use std::fmt;

use crate::text::clean_line;

/// The longest report details, counted in `char`s, like a chat message.
pub const MAX_REPORT_DETAILS_CHARS: usize = 300;

/// The details a reporter wrote, cleaned and within the limit.
// Book ch. 5 (the newtype pattern): `parse` is the only way to get one,
// so any `ReportDetails` in the code is known to be clean.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReportDetails(String);

/// Why report details are refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReportDetailsError {
    /// More than [`MAX_REPORT_DETAILS_CHARS`] characters once cleaned.
    TooLong,
}

impl fmt::Display for ReportDetailsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ReportDetailsError::TooLong => write!(
                f,
                "the report details are over {MAX_REPORT_DETAILS_CHARS} characters"
            ),
        }
    }
}

impl std::error::Error for ReportDetailsError {}

impl ReportDetails {
    /// Cleans `raw` as a chat message is cleaned and checks its length.
    /// Details are optional, so text that cleans to nothing is no details
    /// at all: `Ok(None)`.
    pub fn parse(raw: &str) -> Result<Option<ReportDetails>, ReportDetailsError> {
        let text = clean_line(raw);
        match text.chars().count() {
            0 => Ok(None),
            n if n > MAX_REPORT_DETAILS_CHARS => Err(ReportDetailsError::TooLong),
            _ => Ok(Some(ReportDetails(text))),
        }
    }

    /// The cleaned text.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parsed(raw: &str) -> Result<Option<String>, ReportDetailsError> {
        ReportDetails::parse(raw).map(|d| d.map(|d| d.as_str().to_string()))
    }

    #[test]
    fn details_follow_the_chat_rules() {
        assert_eq!(
            parsed("  he \n said\u{202E} it "),
            Ok(Some("he said it".into()))
        );
        // Blank details are no details.
        for blank in ["", "   ", "\u{200B}\n"] {
            assert_eq!(parsed(blank), Ok(None), "{blank:?}");
        }
    }

    #[test]
    fn details_up_to_300_characters() {
        let max = "é".repeat(MAX_REPORT_DETAILS_CHARS);
        assert_eq!(parsed(&max), Ok(Some(max.clone())));
        assert_eq!(parsed(&format!("{max}a")), Err(ReportDetailsError::TooLong));
    }
}
