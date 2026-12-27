//! The held reports, for the owner: set aside for an authority, encrypted,
//! and never deleted until they are released (ADR 054).

use lambdaria_shared::moderation::{HeldSummary, REPORTS_PAGE, ReportStatus};

use super::ModError;
use super::pages::{Page, Row};

/// The number of the last report of a page: the next page starts after it.
// Book ch. 20 (newtype pattern): the history's pages start at an `i64` too. A
// type of its own keeps the two apart, and each has its own `url`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HeldAfter(i64);

impl Row for HeldSummary {
    const PAGE: usize = REPORTS_PAGE;
    type Id = i64;
    type After = HeldAfter;

    fn id(&self) -> i64 {
        self.id
    }

    fn after(&self) -> HeldAfter {
        HeldAfter(self.id)
    }
}

impl Page<HeldAfter> {
    pub fn url(self, base: &str) -> String {
        match self.after {
            None => format!("{base}/mod/reports/held"),
            Some(HeldAfter(id)) => format!("{base}/mod/reports/held?after={id}"),
        }
    }
}

/// The Fluent key of where a held report stands.
pub fn status_key(status: ReportStatus) -> &'static str {
    match status {
        ReportStatus::Open => "mod-held-status-open",
        ReportStatus::Dismissed => "mod-held-status-dismissed",
        ReportStatus::Acted => "mod-held-status-acted",
    }
}

/// What to say before a release that deletes the report, or `None` when that
/// is not known. `row` is the report in the list, and `status` that of the
/// report on the screen, which is newer.
///
/// The list may be old, and the text must be true all the same. There are two
/// reasons for `release_deletes`, and the row does not say which. An account
/// that is gone stays gone, whatever is decided. A period that is over stays
/// over until a decision starts a new one. So the row only counts while no
/// decision came after it: the list, which is asked for again after each one,
/// then says what holds. And the text for an open report does not promise
/// that a decision saves it.
pub(super) fn release_warning(
    row: Option<&HeldSummary>,
    status: ReportStatus,
) -> Option<&'static str> {
    // Book ch. 6 (`Option`): `filter` keeps the row only when it counts, and
    // `?` ends here without one.
    row.filter(|row| row.release_deletes && row.status == status)?;
    Some(match status {
        ReportStatus::Open => "mod-release-deletes-open",
        ReportStatus::Dismissed | ReportStatus::Acted => "mod-release-deletes",
    })
}

/// The key about a decision that ended, for a held report: the general texts
/// speak of the queue.
pub(super) fn decided_key(key: &'static str) -> &'static str {
    match key {
        "mod-already-decided" => "mod-held-already-decided",
        "mod-error-not-found" => "mod-held-not-found",
        key => key,
    }
}

/// Why the report was not held, or may have been.
pub(super) fn hold_error(error: ModError) -> &'static str {
    match error {
        ModError::NoHoldKey => "mod-hold-no-key",
        error => error.change_key(),
    }
}

/// Why the report was not released, or may have been.
pub(super) fn release_error(error: ModError) -> &'static str {
    match error {
        ModError::NotFound => "mod-held-not-found",
        error => error.change_key(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::i18n::Lang;
    use crate::i18n::panel::{t, t_text, t_with};

    fn row(status: ReportStatus, release_deletes: bool) -> HeldSummary {
        HeldSummary {
            id: 7,
            reported_at: 0,
            held_at: 0,
            status,
            release_deletes,
        }
    }

    #[test]
    fn the_warning_is_only_for_a_release_that_deletes() {
        use ReportStatus::{Acted, Dismissed, Open};
        for (row, status, key) in [
            (
                Some(row(Open, true)),
                Open,
                Some("mod-release-deletes-open"),
            ),
            (Some(row(Acted, true)), Acted, Some("mod-release-deletes")),
            (
                Some(row(Dismissed, true)),
                Dismissed,
                Some("mod-release-deletes"),
            ),
            (Some(row(Open, false)), Open, None),
            // Decided after the list came: a new period, or no report left.
            (Some(row(Open, true)), Acted, None),
            (None, Open, None),
        ] {
            assert_eq!(release_warning(row.as_ref(), status), key, "{row:?}");
        }
    }

    /// The texts of the held reports that say a number, a name or a day.
    #[test]
    fn the_texts_are_filled_in_in_both_languages() {
        for (lang, title, notice, dates, gone) in [
            (
                Lang::Pt,
                "Guardar denúncia 37?",
                "Denúncia 37 liberada.",
                "Feita em 3/12 · Guardada em 5/12",
                "o nome Ana se perde",
            ),
            (
                Lang::En,
                "Hold report 37?",
                "Report 37 was released.",
                "Made 3/12 · Held 5/12",
                "the name Ana will be lost",
            ),
        ] {
            let n = [("n", 37)];
            assert_eq!(t_with(lang, "mod-hold-title", &n), title);
            assert_eq!(t_with(lang, "mod-released-done", &n), notice);
            let days = [("made", "3/12"), ("held", "5/12")];
            assert_eq!(t_text(lang, "mod-held-dates", &days), dates);
            let text = t_text(lang, "mod-release-gone", &[("name", "Ana")]);
            assert!(text.contains(gone), "{text}");
        }
    }

    /// The three statuses have three words, and a refusal of a hold is not
    /// that of a release.
    #[test]
    fn each_status_and_refusal_has_its_text() {
        for lang in [Lang::Pt, Lang::En] {
            let [open, dismissed, acted] = [
                ReportStatus::Open,
                ReportStatus::Dismissed,
                ReportStatus::Acted,
            ]
            .map(|status| t(lang, status_key(status)));
            assert!(open != dismissed && dismissed != acted && open != acted);
        }
        assert_eq!(hold_error(ModError::NoHoldKey), "mod-hold-no-key");
        assert_eq!(release_error(ModError::NoHoldKey), "mod-held-no-key");
        assert_eq!(release_error(ModError::NotHeld), "mod-already-released");
    }
}
