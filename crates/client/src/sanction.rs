//! What a muted or a banned player is told (M9 Task 10), as plain Rust with
//! no browser APIs, so every rule is tested on the host. `ui/sanction.rs`
//! draws it and `app.rs` asks the server.
//!
//! The server is the judge. It closes the chat or the connection, and it
//! says when each opens again: nothing here opens by the browser's clock.

use lambdaria_shared::protocol::Lang;

use crate::chat_wait::LocalTime;
use crate::i18n::{Arg, t, t_args};

/// When a sanction ends, by the player's own clock: "29/12 às 14:30", with
/// the year when it is not this one.
// Book ch. 13 (closures as arguments): `clock` is the browser's in the game
// and a made-up one in the tests.
pub fn end_text(lang: Lang, ends_at: u64, now: u64, clock: impl Fn(u64) -> LocalTime) -> String {
    date_line(lang, "sanction-end", ends_at, now, clock)
}

/// What a muted player reads in place of the chat field at `now` (unix
/// seconds). Past the end by this clock but not yet by the server's: "in a
/// moment", as an hour already gone would read like a mistake.
pub fn muted_text(lang: Lang, until: u64, now: u64, clock: impl Fn(u64) -> LocalTime) -> String {
    if until <= now {
        return t(lang, "sanction-muted-ending");
    }
    date_line(lang, "sanction-muted", until, now, clock)
}

/// The text `key`, which holds the date and hour of `at`.
fn date_line(lang: Lang, key: &str, at: u64, now: u64, clock: impl Fn(u64) -> LocalTime) -> String {
    // Rounded up to the minute, so it is over when the clock shows it.
    let end = clock(at.div_ceil(60).saturating_mul(60));
    let (year, month, day) = end.date;
    let year = if year == clock(now).date.0 {
        "this".to_string()
    } else {
        year.to_string()
    };
    t_args(
        lang,
        key,
        &[
            ("dd", Arg::Text(&format!("{day:02}"))),
            ("mm", Arg::Text(&format!("{month:02}"))),
            ("day", Arg::Num(i64::from(day))),
            ("month", Arg::Num(i64::from(month))),
            ("year", Arg::Text(&year)),
            // A number, for the article: "à 1:05", but "às 2:05".
            ("hour", Arg::Num(i64::from(end.hour))),
            (
                "time",
                Arg::Text(&format!("{}:{:02}", end.hour, end.minute)),
            ),
        ],
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::chat_log::{Field, Gate};
    use crate::chat_wait::tests::clock_from;
    use lambdaria_shared::chat::ChatAccess;

    const MIN: u64 = 60;
    const HOUR: u64 = 60 * MIN;
    const DAY: u64 = 24 * HOUR;

    #[test]
    fn end_time_text_in_pt_and_en() {
        let text = |lang, at| end_text(lang, at, 0, clock_from((2026, 12, 22)));
        for (at, pt, en) in [
            (
                7 * DAY + 14 * HOUR + 30 * MIN,
                "29/12 às 14:30",
                "Dec 29 at 14:30",
            ),
            // One o'clock takes the singular article; midnight does not.
            (DAY + HOUR + 5 * MIN, "23/12 à 1:05", "Dec 23 at 1:05"),
            (DAY + 30 * MIN, "23/12 às 0:30", "Dec 23 at 0:30"),
            // Another year is said.
            (10 * DAY - 1, "01/01/2027 às 0:00", "Jan 1, 2027 at 0:00"),
            // Rounded up to the minute, never down.
            (13 * HOUR + 1, "22/12 às 13:01", "Dec 22 at 13:01"),
            (13 * HOUR, "22/12 às 13:00", "Dec 22 at 13:00"),
        ] {
            assert_eq!(text(Lang::Pt, at), pt);
            assert_eq!(text(Lang::En, at), en);
        }
    }

    /// The field closes with the end on it, and opens by itself when the
    /// server says the mute is over, not when this clock does.
    #[test]
    fn mute_reopens_at_its_end() {
        let until = 7 * DAY + 14 * HOUR + 30 * MIN;
        let text = |now| muted_text(Lang::Pt, until, now, clock_from((2026, 12, 22)));
        let mut gate = Gate::default();
        gate.on_access(ChatAccess::Muted { until });
        for now in [0, until - 1, until, until + HOUR] {
            assert_eq!(gate.field(now), Field::Muted { until });
        }
        assert_eq!(text(0), "Sua conversa está pausada até 29/12 às 14:30.");
        assert_eq!(text(until - 1), text(0), "until the last second");
        assert_eq!(text(until), "Sua conversa volta daqui a pouco.");
        assert_eq!(
            muted_text(Lang::En, until, 0, clock_from((2026, 12, 22))),
            "Your chat is paused until Dec 29 at 14:30."
        );
        gate.on_access(ChatAccess::Open);
        assert_eq!(
            gate.field(until - HOUR),
            Field::Write,
            "also when lifted early"
        );
    }
}
