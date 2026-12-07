//! The server's wall clock for spaced review (M3 Task 12, ADR 031): UTC
//! seconds since the Unix epoch.
//!
//! Reviews are days apart, so their tests cannot wait for real time, and
//! Tokio's paused clock does not move the database's or the system's
//! clock. Instead the server reads the time through a [`Clock`] in its
//! `Settings`: the system clock in production, a clock the test holds
//! still and moves by hand in tests.

use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

/// Where the server reads the time of day from.
// Book ch. 6 (enums): two kinds of clock, one type, so `Settings` holds
// either without generics.
#[derive(Debug, Clone, Default)]
pub enum Clock {
    /// The operating system's clock.
    #[default]
    System,
    /// A clock that only moves when [`Clock::advance`] moves it (tests).
    // Book ch. 16 (shared state): every clone of `Settings` shares the same
    // number through the `Arc`, and the atomic lets the test move it while
    // the server's tasks read it, without a lock.
    Manual(Arc<AtomicU64>),
}

impl Clock {
    /// A manual clock that reads `start_secs` until it is moved.
    pub fn manual(start_secs: u64) -> Clock {
        Clock::Manual(Arc::new(AtomicU64::new(start_secs)))
    }

    /// Seconds since the Unix epoch, in UTC.
    pub fn now_secs(&self) -> u64 {
        match self {
            Clock::System => SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map_or(0, |since| since.as_secs()),
            Clock::Manual(secs) => secs.load(Ordering::SeqCst),
        }
    }

    /// Moves a manual clock forward by `secs`; the system clock moves on
    /// its own, so it ignores this.
    pub fn advance(&self, secs: u64) {
        if let Clock::Manual(now) = self {
            now.fetch_add(secs, Ordering::SeqCst);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn manual_clock_moves_only_when_told_and_clones_share_it() {
        let clock = Clock::manual(1_000);
        let copy = clock.clone();
        assert_eq!(clock.now_secs(), 1_000);
        copy.advance(86_400);
        assert_eq!(clock.now_secs(), 87_400);
    }

    #[test]
    fn system_clock_is_after_2026() {
        // 2026-01-01T00:00:00Z.
        assert!(Clock::System.now_secs() > 1_767_225_600);
    }
}
