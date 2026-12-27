//! A new privacy policy is told, not accepted (ADR 049, M9 Task 19): one
//! notice, once. This browser keeps, under [`KEY`], the date of the last
//! policy its player was told about; the server keeps nothing of it.
//!
//! So an account hears of a change once in each browser it plays in. With
//! the storage blocked there is nothing to compare with, and the notice comes
//! once each time the page loads.
//!
//! Plain Rust over the [`Store`] seam, tested on the host.

use crate::storage::{self, Browser, StorageError, Store};
use crate::ui::legal::PRIVACY_UPDATED;

/// The `localStorage` key. The `v1` lets a later format live next to it.
pub const KEY: &str = "lambdaria.policy.v1";

/// A policy's date: year, month and day, as `PRIVACY_UPDATED` has it.
// Book ch. 3 (tuples) and ch. 10 (traits): tuples compare field by field from
// the left, so of two dates the larger one is the later one.
type Date = (u16, u8, u8);

/// What the browser's console says of a storage that fails.
const WHAT: &str = "the policy's date";

/// Whether the player, about to play, is told that the policy changed. The
/// answer is yes once: the date is kept as it is given.
pub fn news(has_account: bool) -> bool {
    match Browser::open() {
        Ok(mut store) => {
            let (news, kept) = news_in(&mut store, PRIVACY_UPDATED, has_account);
            if let Err(error) = kept {
                storage::warn(WHAT, error);
            }
            news
        }
        Err(error) => {
            storage::warn(WHAT, error);
            is_news(None, PRIVACY_UPDATED, has_account)
        }
    }
}

/// The player has just accepted the documents, the policy linked beside the
/// terms: there is nothing left to tell.
pub fn remember() {
    // Book ch. 9 (`and_then`): the second step runs only if the first worked.
    let kept = Browser::open().and_then(|mut store| keep(&mut store, PRIVACY_UPDATED));
    if let Err(error) = kept {
        storage::warn(WHAT, error);
    }
}

/// The answer of [`news`], and whether the storage did its part: a failure
/// changes no answer.
fn news_in(
    store: &mut impl Store,
    now: Date,
    has_account: bool,
) -> (bool, Result<(), StorageError>) {
    let read = store.get(KEY);
    // Book ch. 10 (lifetimes): `as_ref` and `as_deref` lend the text, so
    // `read` is still whole below.
    let kept = read
        .as_ref()
        .ok()
        .and_then(|text| text.as_deref())
        .and_then(parse);
    // A later date is another tab's, with a newer page: it stays.
    let written = if kept < Some(now) {
        keep(store, now)
    } else {
        Ok(())
    };
    (is_news(kept, now, has_account), read.and(written))
}

/// Whether the policy of `now` is a change for this player. Without a kept
/// date, a guest is new here, and an account is older than this record: it
/// may have seen another version.
fn is_news(kept: Option<Date>, now: Date, has_account: bool) -> bool {
    match kept {
        Some(kept) => kept < now,
        None => has_account,
    }
}

fn keep(store: &mut impl Store, (year, month, day): Date) -> Result<(), StorageError> {
    store.set(KEY, &format!("{year:04}-{month:02}-{day:02}"))
}

/// Reads a kept date. What this client did not write counts as none.
fn parse(text: &str) -> Option<Date> {
    let mut parts = text.split('-');
    // Book ch. 9 (`?` on an `Option`): a missing part ends it with `None`.
    let date = (
        parts.next()?.parse().ok()?,
        parts.next()?.parse().ok()?,
        parts.next()?.parse().ok()?,
    );
    parts.next().is_none().then_some(date)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::storage::Memory;

    const OLD: Date = (2026, 9, 30);
    const NEW: Date = (2026, 12, 1);

    /// `news_in` with a storage that works.
    fn told(store: &mut Memory, now: Date, has_account: bool) -> bool {
        let (news, kept) = news_in(store, now, has_account);
        assert_eq!(kept, Ok(()));
        news
    }

    fn with(date: &str) -> Memory {
        let mut store = Memory::default();
        store.set(KEY, date).unwrap();
        store
    }

    #[test]
    fn a_changed_policy_is_told_once() {
        for has_account in [false, true] {
            let mut store = with("2026-09-30");
            assert!(told(&mut store, NEW, has_account));
            assert!(!told(&mut store, NEW, has_account));
            assert_eq!(store.values[KEY], "2026-12-01");
        }
    }

    #[test]
    fn the_same_policy_is_not_news() {
        let mut store = with("2026-12-01");
        assert!(!told(&mut store, NEW, true));
        // Nor is an older page's, after a newer one was read.
        assert!(!told(&mut store, OLD, true));
        assert_eq!(store.values[KEY], "2026-12-01", "the later date stays");
    }

    #[test]
    fn a_new_guest_is_not_told_but_hears_of_the_next_change() {
        let mut store = Memory::default();
        assert!(!told(&mut store, OLD, false));
        assert!(told(&mut store, NEW, false));
    }

    #[test]
    fn an_account_this_browser_knows_nothing_of_is_told() {
        let mut store = Memory::default();
        assert!(told(&mut store, NEW, true));
        assert!(!told(&mut store, NEW, true));
    }

    #[test]
    fn who_has_just_accepted_the_documents_is_not_told() {
        let mut store = Memory::default();
        keep(&mut store, NEW).unwrap();
        assert!(!told(&mut store, NEW, true));
    }

    #[test]
    fn a_date_this_client_did_not_write_counts_as_none() {
        for bad in [
            "",
            "2026",
            "2026-12",
            "2026-12-01-1",
            "a-b-c",
            "2026-12-999",
        ] {
            assert_eq!(parse(bad), None, "{bad:?}");
        }
        assert_eq!(parse("2026-12-01"), Some(NEW));
        assert!(told(&mut with("yesterday"), NEW, true));
        assert!(!told(&mut with("yesterday"), NEW, false));
    }

    #[test]
    fn a_full_storage_changes_no_answer() {
        for (has_account, kept, news) in [
            (true, None, true),
            (false, None, false),
            (false, Some("2026-09-30"), true),
        ] {
            let mut store = kept.map(with).unwrap_or_default();
            store.fail_writes = true;
            assert_eq!(
                news_in(&mut store, NEW, has_account),
                (news, Err(StorageError::Write))
            );
        }
    }
}
