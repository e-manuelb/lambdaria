//! When a new account may write in the chat (M4.6 Task 6), in the player's
//! own words for a day: "today at 18:40", "tomorrow at 9:15".
//!
//! The server says the instant (`opens_at`, unix seconds). The day and the
//! hour belong to the player's clock, which only the browser knows, so it
//! comes in as an argument (`clock`): every rule here is tested on the host,
//! and `ui/chat.rs` gives the browser's.

use lambdaria_shared::protocol::Lang;

use crate::chat_log::Missing;
use crate::i18n::{Arg, t, t_args};
use crate::ui::legal::date_text;

/// Year, month (1 to 12) and day of the month.
type Date = (u16, u8, u8);

/// What the player's clock and calendar show at some instant.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LocalTime {
    pub date: Date,
    pub hour: u8,
    pub minute: u8,
}

/// The day the wait ends, seen from now.
// Book ch. 6 (enums): the texts have only two words for a day. `Other` keeps
// every other case apart, so none of them can turn into a false "tomorrow".
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Day {
    Today,
    Tomorrow,
    /// The browser's clock is wrong, or was changed: the text gives the date.
    Other,
}

/// The day `then` falls on, seen from `today`. It compares dates and never
/// counts 24 hours: a day has 23 or 25 of them when the clocks change.
fn day_of(today: Date, then: Date) -> Day {
    if then == today {
        Day::Today
    } else if then == next_day(today) {
        Day::Tomorrow
    } else {
        Day::Other
    }
}

/// The date after this one, over the end of a month or of a year.
fn next_day((year, month, day): Date) -> Date {
    if day < days_in(year, month) {
        (year, month, day + 1)
    } else if month < 12 {
        (year, month + 1, 1)
    } else {
        (year + 1, 1, 1)
    }
}

fn days_in(year: u16, month: u8) -> u8 {
    let leap = year.is_multiple_of(4) && (!year.is_multiple_of(100) || year.is_multiple_of(400));
    match month {
        4 | 6 | 9 | 11 => 30,
        2 if leap => 29,
        2 => 28,
        _ => 31,
    }
}

/// The Fluent key of a wait that ends on `day`.
pub fn wait_key(missing: Missing, day: Day) -> &'static str {
    // Book ch. 6 (match on a tuple): what is missing and the day pick the
    // text together. A chapter alone has no hour, so its arm takes any day.
    match (missing, day) {
        (Missing::Lesson, _) => "chat-new-account-lesson",
        (Missing::Both { .. }, _) => "chat-new-account-both",
        (Missing::Time { .. }, Day::Today) => "chat-new-account-today",
        (Missing::Time { .. }, Day::Tomorrow) => "chat-new-account-tomorrow",
        (Missing::Time { .. }, Day::Other) => "chat-new-account-date",
    }
}

/// What a new account reads in place of the field at `now` (unix seconds).
/// Past the wait by this clock, but not yet by the server's: "in a moment".
/// `clock` tells what the player's clock shows at an instant.
// Book ch. 13 (closures as arguments): `impl Fn` takes the browser's clock in
// the game and a made-up one in the tests.
pub fn wait_text(
    lang: Lang,
    missing: Missing,
    now: u64,
    clock: impl Fn(u64) -> LocalTime,
) -> String {
    let opens_at = match missing {
        Missing::Lesson => return t(lang, wait_key(missing, Day::Today)),
        Missing::Time { opens_at } if opens_at < now => {
            return t(lang, "chat-new-account-soon");
        }
        Missing::Time { opens_at } | Missing::Both { opens_at } => opens_at,
    };
    // Rounded up to the minute, so the chat is open when the clock shows it.
    // The day comes from the rounded instant: 23:59:30 is tomorrow's 0:00.
    let opens = clock(opens_at.div_ceil(60).saturating_mul(60));
    let day = day_of(clock(now).date, opens.date);
    let word = match day {
        Day::Today => "today",
        Day::Tomorrow => "tomorrow",
        Day::Other => "date",
    };
    let time = format!("{}:{:02}", opens.hour, opens.minute);
    t_args(
        lang,
        wait_key(missing, day),
        &[
            ("day", Arg::Text(word)),
            // A number, for the article: "à 1:05", but "às 2:05".
            ("hour", Arg::Num(i64::from(opens.hour))),
            ("time", Arg::Text(&time)),
            ("date", Arg::Text(&date_text(lang, opens.date))),
        ],
    )
}

#[cfg(test)]
pub mod tests {
    use super::*;

    const MIN: u64 = 60;
    const HOUR: u64 = 60 * MIN;
    const DAY: u64 = 24 * HOUR;

    /// A clock whose instant 0 is midnight, as `start` begins.
    pub fn clock_from(start: Date) -> impl Fn(u64) -> LocalTime {
        move |at| {
            let date = (0..at / DAY).fold(start, |date, _| next_day(date));
            LocalTime {
                date,
                hour: (at % DAY / HOUR) as u8,
                minute: (at % HOUR / MIN) as u8,
            }
        }
    }

    const START: Date = (2026, 12, 22);

    fn text(lang: Lang, missing: Missing, now: u64) -> String {
        wait_text(lang, missing, now, clock_from(START))
    }

    #[test]
    fn wait_says_today_or_tomorrow_with_the_hour() {
        let now = 10 * HOUR;
        let today = Missing::Time {
            opens_at: 18 * HOUR + 40 * MIN,
        };
        let tomorrow = Missing::Time {
            opens_at: DAY + 9 * HOUR + 15 * MIN,
        };
        assert_eq!(
            text(Lang::Pt, today, now),
            "Você poderá escrever aqui hoje às 18:40."
        );
        assert_eq!(
            text(Lang::En, today, now),
            "You can write here today at 18:40."
        );
        assert_eq!(
            text(Lang::Pt, tomorrow, now),
            "Você poderá escrever aqui amanhã às 9:15."
        );
        assert_eq!(
            text(Lang::En, tomorrow, now),
            "You can write here tomorrow at 9:15."
        );
    }

    /// The clock passed the end of the wait and the server has not opened
    /// the chat yet: no hour that is already gone.
    #[test]
    fn a_wait_already_over_says_in_a_moment() {
        let missing = Missing::Time { opens_at: 100 };
        for now in [101, 100 + DAY] {
            assert_eq!(
                text(Lang::Pt, missing, now),
                "Você poderá escrever aqui daqui a pouco."
            );
            assert_eq!(
                text(Lang::En, missing, now),
                "You can write here in a moment."
            );
        }
        assert_eq!(
            text(Lang::En, missing, 100),
            "You can write here today at 0:02."
        );
    }

    #[test]
    fn a_missing_chapter_is_said_with_the_hour() {
        let now = 10 * HOUR;
        let today = Missing::Both {
            opens_at: 18 * HOUR + 40 * MIN,
        };
        let tomorrow = Missing::Both {
            opens_at: DAY + 9 * HOUR + 15 * MIN,
        };
        assert_eq!(
            text(Lang::Pt, today, now),
            "Você poderá escrever aqui hoje às 18:40, depois do 1º capítulo."
        );
        assert_eq!(
            text(Lang::En, today, now),
            "You can write here today at 18:40, after your 1st chapter."
        );
        assert_eq!(
            text(Lang::Pt, tomorrow, now),
            "Você poderá escrever aqui amanhã às 9:15, depois do 1º capítulo."
        );
        assert_eq!(
            text(Lang::En, tomorrow, now),
            "You can write here tomorrow at 9:15, after your 1st chapter."
        );
        assert_eq!(
            text(Lang::Pt, Missing::Lesson, now),
            "Você poderá escrever aqui depois do 1º capítulo."
        );
        assert_eq!(
            text(Lang::En, Missing::Lesson, now),
            "You can write here after your 1st chapter."
        );
    }

    /// The panel stays open over midnight: the same wait changes its word at
    /// 0:00, not 24 hours before its end.
    #[test]
    fn wait_over_midnight() {
        let wait = Missing::Time {
            opens_at: DAY + 5 * MIN,
        };
        let en = |now| text(Lang::En, wait, now);
        assert_eq!(en(0), "You can write here tomorrow at 0:05.");
        assert_eq!(en(DAY - 1), "You can write here tomorrow at 0:05.");
        assert_eq!(en(DAY), "You can write here today at 0:05.");
    }

    #[test]
    fn the_minute_is_rounded_up_before_the_day_is_found() {
        let at = |opens_at| text(Lang::En, Missing::Time { opens_at }, 10 * HOUR);
        let noon = 12 * HOUR;
        assert_eq!(at(noon), "You can write here today at 12:00.");
        assert_eq!(at(noon + 1), "You can write here today at 12:01.");
        assert_eq!(at(noon + 59), "You can write here today at 12:01.");
        assert_eq!(at(noon + 60), "You can write here today at 12:01.");
        // 23:59:00 is still today; 23:59:30 is shown as tomorrow's 0:00.
        assert_eq!(at(DAY - 60), "You can write here today at 23:59.");
        assert_eq!(at(DAY - 30), "You can write here tomorrow at 0:00.");
    }

    #[test]
    fn tomorrow_crosses_a_month_and_a_year() {
        for (today, tomorrow) in [
            ((2026, 12, 22), (2026, 12, 23)),
            ((2026, 11, 30), (2026, 12, 1)),
            ((2026, 12, 31), (2027, 1, 1)),
            ((2027, 2, 28), (2027, 3, 1)),
            ((2028, 2, 28), (2028, 2, 29)),
            ((2028, 2, 29), (2028, 3, 1)),
            ((2100, 2, 28), (2100, 3, 1)),
            ((2000, 2, 28), (2000, 2, 29)),
        ] {
            assert_eq!(next_day(today), tomorrow);
            assert_eq!(day_of(today, tomorrow), Day::Tomorrow, "{today:?}");
            assert_eq!(day_of(today, today), Day::Today);
            assert_eq!(day_of(tomorrow, today), Day::Other, "yesterday");
        }
        // The same day of another month or year is another day.
        assert_eq!(day_of((2026, 11, 22), (2026, 12, 22)), Day::Other);
        assert_eq!(day_of((2026, 12, 22), (2027, 12, 23)), Day::Other);
        let new_year = wait_text(
            Lang::Pt,
            Missing::Time {
                opens_at: DAY + 8 * HOUR,
            },
            20 * HOUR,
            clock_from((2026, 12, 31)),
        );
        assert_eq!(new_year, "Você poderá escrever aqui amanhã às 8:00.");
    }

    /// A clock that is wrong or was changed: the date, never "tomorrow".
    #[test]
    fn any_other_day_gets_its_date() {
        let opens_at = 2 * DAY + 9 * HOUR + 15 * MIN;
        let time = Missing::Time { opens_at };
        let both = Missing::Both { opens_at };
        assert_eq!(
            text(Lang::Pt, time, HOUR),
            "Você poderá escrever aqui em 24 de dezembro de 2026 às 9:15."
        );
        assert_eq!(
            text(Lang::En, time, HOUR),
            "You can write here on December 24, 2026 at 9:15."
        );
        assert_eq!(
            text(Lang::Pt, both, HOUR),
            "Você poderá escrever aqui em 24 de dezembro de 2026 às 9:15, depois do 1º capítulo."
        );
        assert_eq!(
            text(Lang::En, both, HOUR),
            "You can write here on December 24, 2026 at 9:15, after your 1st chapter."
        );
    }

    /// Portuguese says "à 1:05", one hour, and "às" for all the others:
    /// zero and thirteen too. Every text with an hour has to agree.
    #[test]
    fn one_o_clock_has_its_own_article_in_portuguese() {
        for (hour, minute, at) in [
            (1, 0, "à 1:00"),
            (1, 5, "à 1:05"),
            (1, 59, "à 1:59"),
            (0, 0, "às 0:00"),
            (0, 30, "às 0:30"),
            (2, 0, "às 2:00"),
            (11, 15, "às 11:15"),
            (13, 5, "às 13:05"),
            (21, 0, "às 21:00"),
        ] {
            for (day, word) in [(0, "hoje"), (1, "amanhã"), (2, "em 24 de dezembro de 2026")] {
                let opens_at = day * DAY + hour * HOUR + minute * MIN;
                assert_eq!(
                    text(Lang::Pt, Missing::Time { opens_at }, 0),
                    format!("Você poderá escrever aqui {word} {at}.")
                );
                assert_eq!(
                    text(Lang::Pt, Missing::Both { opens_at }, 0),
                    format!("Você poderá escrever aqui {word} {at}, depois do 1º capítulo.")
                );
            }
        }
        let opens_at = HOUR + 5 * MIN;
        assert_eq!(
            text(Lang::En, Missing::Time { opens_at }, 0),
            "You can write here today at 1:05."
        );
    }

    /// The hour goes back at 2:00: the day has 25 hours. 24 hours and a half
    /// after its first minutes it is still today.
    #[test]
    fn a_day_of_25_hours_is_one_day() {
        let clock = |at: u64| {
            let shown = if at < 2 * HOUR { at } else { at - HOUR };
            clock_from(START)(shown)
        };
        let at = |opens_at| wait_text(Lang::En, Missing::Time { opens_at }, 0, clock);
        assert_eq!(at(DAY + HOUR / 2), "You can write here today at 23:30.");
        assert_eq!(at(DAY + HOUR), "You can write here tomorrow at 0:00.");
    }
}
