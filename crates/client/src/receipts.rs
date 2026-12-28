//! A guest's signed receipts, kept in this browser (M3 Task 18, ADR 031).
//!
//! The server signs each chapter a guest finishes and each boss a guest
//! beats (`ChapterDone` and `BossOver` carry the receipt). The client
//! keeps them under [`KEY`] in `localStorage`, sends them back with
//! `GuestProgress` after every `Welcome`, and, once the player signs in,
//! posts them to `/me/progress/claim`, clearing them only when the claim
//! succeeded.
//!
//! The client never checks a receipt: it cannot (the key is the
//! server's), and it does not need to. It only keeps the list small:
//! duplicates merged, at most [`MAX_RECEIPTS`], none older than
//! [`MAX_AGE_SECS`] (the server ignores those anyway).
//!
//! Plain Rust over the [`Store`] seam, tested on the host.

use std::collections::BTreeMap;

use lambdaria_shared::study::{ClaimRequest, ClaimResult, Receipt, ReceiptKind};

use crate::api::ApiError;
use crate::sorting::{Key, sorted};
use crate::storage::{StorageError, Store};

pub use lambdaria_shared::study::MAX_RECEIPTS;

/// The `localStorage` key. The `v1` lets a later format live next to it.
pub const KEY: &str = "lambdaria.guest.receipts.v1";

/// Receipts older than this (30 days) are dropped: the server ignores
/// them.
pub const MAX_AGE_SECS: u64 = 30 * 24 * 60 * 60;

/// Whether `receipt` is at most [`MAX_AGE_SECS`] old at `now` (unix
/// seconds). One from the future (a clock that is off) is kept.
pub fn is_fresh(receipt: &Receipt, now: u64) -> bool {
    now.saturating_sub(receipt.issued_at) <= MAX_AGE_SECS
}

/// What a receipt is about, as a key that sorts: the same chapter or the
/// same boss twice is one entry.
fn identity(kind: &ReceiptKind) -> (u8, String, u8, bool) {
    match kind {
        ReceiptKind::Chapter {
            master,
            chapter,
            extra,
        } => (0, master.to_string(), *chapter, *extra),
        ReceiptKind::Boss { boss } => (1, boss.to_string(), 0, false),
    }
}

/// The key that puts the newest receipt first. `issued_at` is read from the
/// browser's storage, so it can be any `u64`, and half of those do not fit in
/// an `i64`. Split into its half and its last bit, every one does.
fn newest_first(receipt: &Receipt) -> Key {
    let half = (receipt.issued_at / 2) as i64;
    let last_bit = (receipt.issued_at % 2) as i64;
    [-half, -last_bit, 0, 0]
}

/// `kept` and `new` together: one receipt per chapter or boss (the newest
/// one), none older than 30 days at `now`, and at most [`MAX_RECEIPTS`]
/// (the newest), oldest first.
pub fn merge(kept: Vec<Receipt>, new: Vec<Receipt>, now: u64) -> Vec<Receipt> {
    // Book ch. 8 (BTreeMap): one entry per chapter or boss; a second
    // receipt for the same one replaces the first only if it is newer.
    let mut by_kind: BTreeMap<(u8, String, u8, bool), Receipt> = BTreeMap::new();
    // Book ch. 13 (iterators and closures): `chain` walks both lists as
    // one, and `filter` drops the old receipts before they are kept.
    for receipt in kept.into_iter().chain(new).filter(|r| is_fresh(r, now)) {
        let key = identity(&receipt.kind);
        match by_kind.get(&key) {
            Some(old) if old.issued_at >= receipt.issued_at => {}
            _ => {
                by_kind.insert(key, receipt);
            }
        }
    }
    let list: Vec<Receipt> = by_kind.into_values().collect();
    // Newest first, so the cap keeps the newest; then back to oldest first.
    let mut list = sorted(list, newest_first);
    list.truncate(MAX_RECEIPTS);
    list.reverse();
    list
}

/// The receipts stored in `store`, without the old ones. Nothing stored
/// is an empty list.
pub fn load(store: &impl Store, now: u64) -> Result<Vec<Receipt>, StorageError> {
    let Some(text) = store.get(KEY)? else {
        return Ok(Vec::new());
    };
    // Book ch. 9 (`map_err` and `?`): JSON this client did not write is
    // `BadData`, which the caller logs before going on.
    let list: Vec<Receipt> = serde_json::from_str(&text).map_err(|_| StorageError::BadData)?;
    Ok(merge(list, Vec::new(), now))
}

/// Writes `list` to `store` (or removes the key when it is empty).
fn save(store: &mut impl Store, list: &[Receipt]) -> Result<(), StorageError> {
    if list.is_empty() {
        return store.remove(KEY);
    }
    // A list of receipts always serializes (strings and numbers only).
    let text = serde_json::to_string(list).map_err(|_| StorageError::BadData)?;
    store.set(KEY, &text)
}

/// Adds `receipt` to what `store` keeps, and returns the list now kept.
/// Unreadable stored data is replaced (the warning is the caller's): a
/// guest loses old receipts rather than the new one.
pub fn add(
    store: &mut impl Store,
    receipt: Receipt,
    now: u64,
) -> Result<Vec<Receipt>, StorageError> {
    // Book ch. 9 (recovering from an error): unreadable data counts as
    // nothing stored; any other error is the caller's to log.
    let kept = match load(store, now) {
        Ok(kept) => kept,
        Err(StorageError::BadData) => Vec::new(),
        Err(error) => return Err(error),
    };
    let list = merge(kept, vec![receipt], now);
    save(store, &list)?;
    Ok(list)
}

/// The body of `POST /me/progress/claim` for `list`.
pub fn claim_body(list: &[Receipt]) -> String {
    let request = ClaimRequest {
        receipts: list.to_vec(),
    };
    // Strings and numbers only: it always serializes.
    serde_json::to_string(&request).unwrap_or_default()
}

/// What became of a claim.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Claimed {
    /// The server merged the receipts; they were cleared from the browser
    /// (`cleared` is false if the browser refused to clear them: the next
    /// claim sends them again, which changes nothing on the server).
    Moved { result: ClaimResult, cleared: bool },
    /// No answer, or an error: the receipts stay for the next try.
    Kept(ApiError),
}

/// Settles a claim with the server's `answer`: clears `store` only when
/// the claim succeeded.
pub fn settle(store: &mut impl Store, answer: Result<ClaimResult, ApiError>) -> Claimed {
    match answer {
        Ok(result) => Claimed::Moved {
            result,
            cleared: store.remove(KEY).is_ok(),
        },
        Err(error) => Claimed::Kept(error),
    }
}

pub use browser::{claim_stored, keep, stored};

/// The calls on the browser's storage and the claim request. Not
/// unit-tested: each only joins the pure functions above to
/// `storage::Browser` and `api::claim_progress`, and logs what failed.
mod browser {
    use super::{Claimed, Receipt, add, claim_body, load, settle};
    use crate::api::claim_progress;
    use crate::storage::{Browser, StorageError, warn};

    const WHAT: &str = "guest receipts";

    /// The receipts kept in this browser. A storage problem is logged and
    /// counts as none: the guest then plays on without them.
    pub fn stored(now: u64) -> Vec<Receipt> {
        // Book ch. 9 (`and_then` on `Result`): opening and reading each
        // may fail; the first error is the one logged.
        match Browser::open().and_then(|store| load(&store, now)) {
            Ok(list) => list,
            Err(error) => {
                warn(WHAT, error);
                Vec::new()
            }
        }
    }

    /// Keeps `receipt` in this browser; a full or blocked storage is
    /// logged, and the game goes on.
    pub fn keep(receipt: Receipt, now: u64) {
        if let Err(error) = Browser::open().and_then(|mut store| add(&mut store, receipt, now)) {
            warn(WHAT, error);
        }
    }

    /// Posts the stored receipts to `/me/progress/claim` (the player is
    /// signed in) and clears them only if the server merged them. `None`
    /// when there was nothing to claim; otherwise what became of the claim
    /// and the receipts sent.
    pub async fn claim_stored(base: &str, now: u64) -> Option<(Claimed, Vec<Receipt>)> {
        let list = stored(now);
        if list.is_empty() {
            return None;
        }
        let answer = claim_progress(base, &claim_body(&list)).await;
        let claimed = match Browser::open() {
            Ok(mut store) => settle(&mut store, answer),
            // The storage was readable a moment ago; if it no longer is,
            // nothing can be cleared, and a claim sent again is harmless.
            Err(error) => {
                warn(WHAT, error);
                return None;
            }
        };
        match claimed {
            Claimed::Moved { cleared: false, .. } => warn(WHAT, StorageError::Write),
            Claimed::Kept(error) => web_sys::console::warn_1(
                &format!("claiming {WHAT} failed ({error:?}); kept for the next try").into(),
            ),
            Claimed::Moved { .. } => {}
        }
        Some((claimed, list))
    }
}

#[cfg(test)]
mod tests {
    use lambdaria_shared::content::{BossId, MasterId};

    use super::*;
    use crate::storage::Memory;

    const NOW: u64 = 1_800_000_000;
    const DAY: u64 = 24 * 60 * 60;

    fn chapter(master: &str, chapter: u8, issued_at: u64) -> Receipt {
        Receipt {
            kind: ReceiptKind::Chapter {
                master: MasterId::new(master).unwrap(),
                chapter,
                extra: false,
            },
            issued_at,
            mac: format!("{master}-{chapter}-{issued_at}"),
        }
    }

    fn boss(id: &str, issued_at: u64) -> Receipt {
        Receipt {
            kind: ReceiptKind::Boss {
                boss: BossId::new(id).unwrap(),
            },
            issued_at,
            mac: format!("{id}-{issued_at}"),
        }
    }

    #[test]
    fn receipts_merge_dedupe_and_cap() {
        // The same chapter twice keeps the newest receipt; another chapter
        // and a boss stay; the list comes out oldest first.
        let kept = vec![chapter("rtt", 1, NOW - 50), boss("lag", NOW - 40)];
        let new = vec![chapter("rtt", 1, NOW - 10), chapter("rtt", 2, NOW - 20)];
        let merged = merge(kept, new, NOW);
        assert_eq!(
            merged,
            vec![
                boss("lag", NOW - 40),
                chapter("rtt", 2, NOW - 20),
                chapter("rtt", 1, NOW - 10),
            ]
        );
        // The extra chapter is not the required chapter of the same index.
        let mut extra = chapter("rtt", 2, NOW - 5);
        extra.kind = ReceiptKind::Chapter {
            master: MasterId::new("rtt").unwrap(),
            chapter: 2,
            extra: true,
        };
        assert_eq!(merge(merged, vec![extra], NOW).len(), 4);

        // Over the cap, the newest ones stay.
        let many: Vec<Receipt> = (0..MAX_RECEIPTS as u64 + 10)
            .map(|i| chapter(&format!("m{i}"), 1, NOW - 1_000 + i))
            .collect();
        let capped = merge(Vec::new(), many, NOW);
        assert_eq!(capped.len(), MAX_RECEIPTS);
        assert_eq!(capped[0], chapter("m10", 1, NOW - 1_000 + 10));
        assert_eq!(
            capped.last(),
            Some(&chapter(
                &format!("m{}", MAX_RECEIPTS + 9),
                1,
                NOW - 1_000 + MAX_RECEIPTS as u64 + 9
            ))
        );

        // `add` goes through the store, and unreadable data is replaced.
        let mut store = Memory::default();
        store.values.insert(KEY.to_string(), "not json".to_string());
        let list = add(&mut store, chapter("rtt", 1, NOW), NOW).unwrap();
        assert_eq!(list, vec![chapter("rtt", 1, NOW)]);
        let list = add(&mut store, chapter("rtt", 1, NOW + 5), NOW + 5).unwrap();
        assert_eq!(list, vec![chapter("rtt", 1, NOW + 5)]);
        assert_eq!(load(&store, NOW + 5).unwrap(), list);
        // A full storage is an error the caller logs; nothing panics.
        store.fail_writes = true;
        assert_eq!(
            add(&mut store, boss("lag", NOW), NOW),
            Err(StorageError::Write)
        );
    }

    #[test]
    fn receipts_sort_by_any_time_a_u64_holds() {
        let middle = i64::MAX as u64;
        let times = [5, u64::MAX, middle + 1, 0, middle, u64::MAX - 1, 4, 5];
        // The chapter's number tells the two receipts of the same time apart.
        let list: Vec<Receipt> = (1..)
            .zip(times)
            .map(|(n, time)| chapter("rtt", n, time))
            .collect();
        let mut expected = list.clone();
        expected.sort_by_key(|r| std::cmp::Reverse(r.issued_at));
        assert_eq!(sorted(list, newest_first), expected);
    }

    #[test]
    fn old_receipts_dropped() {
        let old = chapter("rtt", 1, NOW - MAX_AGE_SECS - 1);
        let edge = chapter("rtt", 2, NOW - MAX_AGE_SECS);
        let fresh = chapter("dns", 1, NOW - DAY);
        assert!(!is_fresh(&old, NOW));
        assert!(is_fresh(&edge, NOW));
        assert_eq!(
            merge(vec![old.clone(), edge.clone()], vec![fresh.clone()], NOW),
            vec![edge.clone(), fresh.clone()]
        );
        // Loading drops them too, as time goes by.
        let mut store = Memory::default();
        add(&mut store, edge.clone(), NOW).unwrap();
        add(&mut store, fresh.clone(), NOW).unwrap();
        assert_eq!(load(&store, NOW + 1).unwrap(), vec![fresh]);
        // Nothing stored is an empty list, not an error.
        assert_eq!(load(&Memory::default(), NOW), Ok(Vec::new()));
    }

    #[test]
    fn claim_clears_only_on_success() {
        let stored = || {
            let mut store = Memory::default();
            add(&mut store, chapter("rtt", 1, NOW), NOW).unwrap();
            store
        };
        let body = claim_body(&[chapter("rtt", 1, NOW)]);
        let parsed: ClaimRequest = serde_json::from_str(&body).unwrap();
        assert_eq!(parsed.receipts, vec![chapter("rtt", 1, NOW)]);

        // No answer, a server error, a refused session: kept for the next
        // sign-in or `Welcome`.
        for error in [
            ApiError::Network,
            ApiError::Status(500),
            ApiError::Status(401),
            ApiError::BadBody,
        ] {
            let mut store = stored();
            assert_eq!(settle(&mut store, Err(error)), Claimed::Kept(error));
            assert_eq!(load(&store, NOW).unwrap().len(), 1, "{error:?}");
        }

        // Merged: cleared.
        let result = ClaimResult {
            merged: 1,
            ignored: 0,
        };
        let mut store = stored();
        assert_eq!(
            settle(&mut store, Ok(result)),
            Claimed::Moved {
                result,
                cleared: true
            }
        );
        assert!(store.values.is_empty());

        // Merged, but the browser refuses to clear: still moved.
        let mut store = stored();
        store.fail_writes = true;
        assert_eq!(
            settle(&mut store, Ok(result)),
            Claimed::Moved {
                result,
                cleared: false
            }
        );
    }
}
