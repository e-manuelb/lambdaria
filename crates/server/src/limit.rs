//! Rate limits.
//!
//! - [`RateLimit`]: the per-connection limit on movement messages and
//!   gestures (ADR 010), and on study messages (ADR 030). A token bucket:
//!   it holds up to `burst` tokens (one second's worth for moves and
//!   gestures) and refills at `per_second`. Each message takes a token;
//!   with none left the message is dropped.
//! - [`ChatBuckets`]: the per-account limit on chat messages (ADR 025),
//!   shared by all of an account's connections.
//! - [`Flood`]: a connection that keeps going over a limit for
//!   `close_after` is closed.

use std::collections::HashMap;
use std::sync::Mutex;
use std::time::{Duration, Instant};

/// A connection with no drop for this long is back under the limit.
const CALM: Duration = Duration::from_secs(1);

/// What to do with one movement message.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verdict {
    /// Within the limit: pass it to the room.
    Allow,
    /// Over the limit: ignore it.
    Drop,
    /// Over the limit for too long: close the connection.
    Close,
}

#[derive(Debug)]
pub struct RateLimit {
    per_second: f64,
    /// The most tokens the bucket holds.
    burst: f64,
    tokens: f64,
    refilled_at: Instant,
    flood: Flood,
    /// Messages dropped on this connection, for the logs.
    dropped: u64,
}

impl RateLimit {
    /// A bucket holding one second's worth of tokens.
    pub fn new(per_second: u32, close_after: Duration, now: Instant) -> RateLimit {
        RateLimit::with_burst(per_second, per_second, close_after, now)
    }

    /// A bucket holding `burst` tokens, refilled at `per_second`.
    pub fn with_burst(
        per_second: u32,
        burst: u32,
        close_after: Duration,
        now: Instant,
    ) -> RateLimit {
        RateLimit {
            per_second: f64::from(per_second),
            burst: f64::from(burst),
            // Start full, so a fresh connection may send a short burst.
            tokens: f64::from(burst),
            refilled_at: now,
            flood: Flood::new(close_after),
            dropped: 0,
        }
    }

    /// Judges one movement message arriving at `now`. Taking `now` as an
    /// argument instead of reading the clock keeps the tests exact.
    pub fn check(&mut self, now: Instant) -> Verdict {
        let elapsed = now.saturating_duration_since(self.refilled_at);
        self.tokens = (self.tokens + elapsed.as_secs_f64() * self.per_second).min(self.burst);
        self.refilled_at = now;

        if self.tokens >= 1.0 {
            self.tokens -= 1.0;
            return Verdict::Allow;
        }
        self.dropped += 1;
        if self.flood.refused(now) {
            Verdict::Close
        } else {
            Verdict::Drop
        }
    }

    /// How many messages this connection has had dropped.
    pub fn dropped(&self) -> u64 {
        self.dropped
    }
}

/// Tells when a connection has been over a limit for too long: every
/// refused message is reported to it, and a stretch of refusals with no
/// calm second in between that lasts `close_after` means "close".
#[derive(Debug)]
pub struct Flood {
    close_after: Duration,
    /// When the current stretch over the limit began.
    over_since: Option<Instant>,
    last_refused: Option<Instant>,
}

impl Flood {
    pub fn new(close_after: Duration) -> Flood {
        Flood {
            close_after,
            over_since: None,
            last_refused: None,
        }
    }

    /// Records one refused message at `now`, and says whether the
    /// connection has been over the limit for `close_after`.
    pub fn refused(&mut self, now: Instant) -> bool {
        let calm = self
            .last_refused
            .is_none_or(|last| now.saturating_duration_since(last) >= CALM);
        if calm {
            self.over_since = None;
        }
        self.last_refused = Some(now);
        let since = *self.over_since.get_or_insert(now);
        now.saturating_duration_since(since) >= self.close_after
    }
}

/// The chat limit (M2 plan choice 15): `messages` per `window` for each
/// account, counted over all of its connections, so a second tab does not
/// double it.
///
/// Each account has a token bucket holding up to `messages` tokens, which
/// refills one token every `window / messages`. Instead of a token count,
/// the bucket keeps the moment it will be full again (`full_at`): a message
/// adds one token's refill time to it, and a bucket whose `full_at` is more
/// than `window - one token` away is empty. Durations stay exact, with no
/// floating point, and a bucket that is full needs no entry at all.
// The clock is Tokio's, so a test can pause it and move it forward.
#[derive(Debug)]
pub struct ChatBuckets {
    window: Duration,
    /// The refill time of one token.
    per_token: Duration,
    /// Book ch. 16 (Mutex): every connection of every account reads and
    /// changes this map, from many threads. The lock makes them take
    /// turns. It is a plain `std` mutex, locked only inside the synchronous
    /// methods below: a guard held across an `.await` could keep the lock
    /// while the task sleeps, and would make the future not `Send`.
    full_at: Mutex<HashMap<i64, tokio::time::Instant>>,
}

impl ChatBuckets {
    pub fn new(messages: u32, window: Duration) -> ChatBuckets {
        ChatBuckets {
            window,
            per_token: window / messages.max(1),
            full_at: Mutex::new(HashMap::new()),
        }
    }

    /// Whether `account` has a token now, without taking it: `Err` holds
    /// how long until the next one.
    pub fn check(&self, account: i64, now: tokio::time::Instant) -> Result<(), Duration> {
        self.use_bucket(account, now, false)
    }

    /// Takes one token from `account`'s bucket, or says how long until the
    /// next one.
    pub fn take(&self, account: i64, now: tokio::time::Instant) -> Result<(), Duration> {
        self.use_bucket(account, now, true)
    }

    fn use_bucket(
        &self,
        account: i64,
        now: tokio::time::Instant,
        take: bool,
    ) -> Result<(), Duration> {
        // Book ch. 9 (errors): a poisoned lock (a thread panicked while
        // holding it) still holds a usable map, so take it back.
        let mut buckets = self.full_at.lock().unwrap_or_else(|e| e.into_inner());
        // Full buckets carry no information: drop them, so the map only
        // holds the accounts that chatted in the last `window`.
        buckets.retain(|_, full_at| *full_at > now);
        let full_at = buckets.get(&account).copied().unwrap_or(now);
        let until_full = full_at - now;
        // One token is missing per `per_token` until full; at least one
        // must be left.
        if until_full + self.per_token > self.window {
            return Err(until_full + self.per_token - self.window);
        }
        if take {
            buckets.insert(account, full_at + self.per_token);
        }
        Ok(())
        // The guard is dropped here, at the end of the scope: the lock is
        // held for a few map operations, never across an `.await`.
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ms(n: u64) -> Duration {
        Duration::from_millis(n)
    }

    /// The study bucket: 10 at once, then 5 a second.
    #[test]
    fn study_bucket_bursts_ten_then_five_a_second() {
        let t0 = Instant::now();
        let mut limit = RateLimit::with_burst(5, 10, ms(5_000), t0);
        for _ in 0..10 {
            assert_eq!(limit.check(t0), Verdict::Allow);
        }
        assert_eq!(limit.check(t0), Verdict::Drop);
        let t1 = t0 + ms(1_000);
        for _ in 0..5 {
            assert_eq!(limit.check(t1), Verdict::Allow);
        }
        assert_eq!(limit.check(t1), Verdict::Drop);
    }

    #[test]
    fn a_burst_of_ten_passes_then_drops() {
        let t0 = Instant::now();
        let mut limit = RateLimit::new(10, ms(5_000), t0);
        for _ in 0..10 {
            assert_eq!(limit.check(t0), Verdict::Allow);
        }
        assert_eq!(limit.check(t0), Verdict::Drop);
        assert_eq!(limit.dropped(), 1);
    }

    #[test]
    fn tokens_refill_at_the_rate() {
        let t0 = Instant::now();
        let mut limit = RateLimit::new(10, ms(5_000), t0);
        for _ in 0..10 {
            limit.check(t0);
        }
        // 100 ms later, one token is back.
        assert_eq!(limit.check(t0 + ms(100)), Verdict::Allow);
        assert_eq!(limit.check(t0 + ms(100)), Verdict::Drop);
    }

    #[test]
    fn ten_per_second_forever_is_fine() {
        let t0 = Instant::now();
        let mut limit = RateLimit::new(10, ms(5_000), t0);
        for i in 0..1_000 {
            assert_eq!(limit.check(t0 + ms(100 * i)), Verdict::Allow);
        }
    }

    #[test]
    fn five_seconds_over_the_limit_closes() {
        let t0 = Instant::now();
        let mut limit = RateLimit::new(10, ms(5_000), t0);
        // 50 messages a second, five times the limit.
        let verdicts: Vec<(Duration, Verdict)> = (0..400)
            .map(|i| (ms(20 * i), limit.check(t0 + ms(20 * i))))
            .collect();
        let first_drop = verdicts
            .iter()
            .find(|(_, v)| *v == Verdict::Drop)
            .unwrap()
            .0;
        let closed = verdicts
            .iter()
            .find(|(_, v)| *v == Verdict::Close)
            .unwrap()
            .0;
        assert_eq!(
            closed - first_drop,
            ms(5_000),
            "dropped from {first_drop:?}"
        );
    }

    #[test]
    fn chat_bucket_holds_five_per_ten_seconds() {
        let t0 = tokio::time::Instant::now();
        let buckets = ChatBuckets::new(5, ms(10_000));
        for _ in 0..5 {
            assert_eq!(buckets.take(1, t0), Ok(()));
        }
        // Empty: the next token is 2 s away. `check` takes nothing.
        assert_eq!(buckets.check(1, t0), Err(ms(2_000)));
        assert_eq!(buckets.take(1, t0 + ms(500)), Err(ms(1_500)));
        // Another account has its own bucket.
        assert_eq!(buckets.check(2, t0), Ok(()));
        // One token back after 2 s, all five after 10 s.
        assert_eq!(buckets.check(1, t0 + ms(2_000)), Ok(()));
        for _ in 0..5 {
            assert_eq!(buckets.take(1, t0 + ms(10_000)), Ok(()));
        }
        assert!(buckets.take(1, t0 + ms(10_000)).is_err());
    }

    #[test]
    fn a_calm_second_forgives() {
        let t0 = Instant::now();
        let mut limit = RateLimit::new(10, ms(5_000), t0);
        // Over the limit for 4 s...
        for i in 0..200 {
            limit.check(t0 + ms(20 * i));
        }
        // ...then quiet for a second, then over again: the 5 s start over.
        let restart = t0 + ms(5_000);
        for i in 0..200 {
            assert_ne!(limit.check(restart + ms(20 * i)), Verdict::Close);
        }
    }
}
