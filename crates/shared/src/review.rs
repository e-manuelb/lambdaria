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

#[cfg(test)]
mod tests {
    use super::*;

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
