//! Spaced review (M3 Task 12, ADR 031): the fixed ladder of 3, 7, 30 and
//! 90 days the Atlas uses, as pure rules.
//!
//! A finished master comes back for a review [`LADDER_DAYS`]`[0]` days
//! later. A review with zero errors moves one step up the ladder (it stays
//! on the last one); any error moves one step down, flags "needs review"
//! and makes it due [`RETRY_DAYS`] later. The server keeps the step and
//! the due time and judges the review; this module only says what comes
//! next.

/// Days until the next review, by step: step 0 is the first review after
/// finishing the master, the last step repeats forever.
// Book ch. 3 (arrays, constants): a fixed-size array known at compile
// time; `const` items are inlined wherever they are used and must have
// their type written out, here `[u32; 4]`.
pub const LADDER_DAYS: [u32; 4] = [3, 7, 30, 90];

/// The highest step, the one that stays at 90 days.
// Book ch. 3 (constants): a constant may be computed from another one,
// as long as the compiler can do it at compile time.
pub const TOP_STEP: u8 = (LADDER_DAYS.len() - 1) as u8;

/// Days until a failed review is due again: the next day.
pub const RETRY_DAYS: u32 = 1;

/// Questions in one review, drawn from different required chapters; fewer
/// when the master has fewer questions.
pub const REVIEW_QUESTIONS: usize = 3;

/// Days from finishing a master to its first review.
pub const fn first_due_in_days() -> u32 {
    LADDER_DAYS[0]
}

/// What a review on `step` gives, `passed` or not: the new step, the days
/// until the next review, and whether the master is flagged "needs
/// review".
///
/// A step above [`TOP_STEP`] (which the server never stores) counts as
/// the top one.
pub fn after(step: u8, passed: bool) -> (u8, u32, bool) {
    let step = step.min(TOP_STEP);
    if passed {
        let up = (step + 1).min(TOP_STEP);
        (up, LADDER_DAYS[usize::from(up)], false)
    } else {
        (step.saturating_sub(1), RETRY_DAYS, true)
    }
}

/// How many days late a review due at `due` is at `now` (both UTC
/// seconds), with days of `day_secs` seconds counted from the Unix epoch:
/// 0 on the day it fell due, 1 the next day, and so on. With a real day
/// (86 400 s) these are UTC calendar days, so a review due at 23:59 is
/// one day late at 00:01. A review not due yet, or a `day_secs` of 0,
/// counts as 0; a huge gap saturates at `u16::MAX`.
pub fn days_late(due: u64, now: u64, day_secs: u64) -> u16 {
    if day_secs == 0 {
        return 0;
    }
    let late = (now / day_secs).saturating_sub(due / day_secs);
    u16::try_from(late).unwrap_or(u16::MAX)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn days_late_counts_utc_days() {
        const DAY: u64 = 86_400;
        // 2027-01-01T00:00:00Z.
        let midnight = 1_798_761_600;
        let due = midnight - 60; // 23:59 the day before.
        let cases = [
            (due, 0),
            (midnight - 1, 0),
            // Two minutes later, but a new UTC day.
            (midnight + 60, 1),
            (midnight + DAY - 1, 1),
            (midnight + DAY, 2),
            (midnight + 4 * DAY + 5, 5),
            // Not due yet.
            (due - DAY, 0),
        ];
        for (now, late) in cases {
            assert_eq!(days_late(due, now, DAY), late, "now {now}");
        }
        // A 60 s review day, as QA sets it: minutes count as days.
        assert_eq!(days_late(120, 299, 60), 2);
        assert_eq!(days_late(120, 300, 0), 0);
        assert_eq!(days_late(0, u64::MAX, 1), u16::MAX);
    }

    #[test]
    fn ladder_up_and_cap_at_90() {
        assert_eq!(first_due_in_days(), 3);
        // Book ch. 11 (table-driven tests): each row is a step and what a
        // passed review on it gives.
        let cases = [
            (0, (1, 7, false)),
            (1, (2, 30, false)),
            (2, (3, 90, false)),
            // It stays at 90.
            (3, (3, 90, false)),
            (200, (3, 90, false)),
        ];
        for (step, expected) in cases {
            assert_eq!(after(step, true), expected, "step {step}");
        }
        // Climbing from the first review reaches 90 and stays there.
        let mut step = 0;
        let mut days = Vec::new();
        for _ in 0..5 {
            let (next, due_in, needs_review) = after(step, true);
            assert!(!needs_review);
            days.push(due_in);
            step = next;
        }
        assert_eq!(days, [7, 30, 90, 90, 90]);
    }

    #[test]
    fn failure_steps_down_and_due_tomorrow() {
        let cases = [
            (0, (0, 1, true)),
            (1, (0, 1, true)),
            (2, (1, 1, true)),
            (3, (2, 1, true)),
            (200, (2, 1, true)),
        ];
        for (step, expected) in cases {
            assert_eq!(after(step, false), expected, "step {step}");
        }
        // A pass after a failure clears the flag and climbs again.
        let (step, _, needs_review) = after(3, false);
        assert!(needs_review);
        assert_eq!(after(step, true), (3, 90, false));
    }
}
