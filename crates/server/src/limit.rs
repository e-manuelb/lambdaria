//! The per-connection rate limit on movement messages (ADR 010).
//!
//! A token bucket: it holds up to one second's worth of tokens and refills
//! at `per_second`. Each movement message takes a token; with none left the
//! message is dropped. A connection that keeps being dropped for
//! `close_after` is closed.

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
    tokens: f64,
    refilled_at: Instant,
    close_after: Duration,
    /// When the current stretch over the limit began.
    over_since: Option<Instant>,
    last_drop: Option<Instant>,
    /// Messages dropped on this connection, for the logs.
    dropped: u64,
}

impl RateLimit {
    pub fn new(per_second: u32, close_after: Duration, now: Instant) -> RateLimit {
        RateLimit {
            per_second: f64::from(per_second),
            // Start full, so a fresh connection may send a short burst.
            tokens: f64::from(per_second),
            refilled_at: now,
            close_after,
            over_since: None,
            last_drop: None,
            dropped: 0,
        }
    }

    /// Judges one movement message arriving at `now`. Taking `now` as an
    /// argument instead of reading the clock keeps the tests exact.
    pub fn check(&mut self, now: Instant) -> Verdict {
        let elapsed = now.saturating_duration_since(self.refilled_at);
        self.tokens = (self.tokens + elapsed.as_secs_f64() * self.per_second).min(self.per_second);
        self.refilled_at = now;

        let calm = self
            .last_drop
            .is_none_or(|last| now.saturating_duration_since(last) >= CALM);
        if calm {
            self.over_since = None;
        }

        if self.tokens >= 1.0 {
            self.tokens -= 1.0;
            return Verdict::Allow;
        }
        self.dropped += 1;
        self.last_drop = Some(now);
        let since = *self.over_since.get_or_insert(now);
        if now.saturating_duration_since(since) >= self.close_after {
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

#[cfg(test)]
mod tests {
    use super::*;

    fn ms(n: u64) -> Duration {
        Duration::from_millis(n)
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
