//! The typing indicator's timing (M2 Task 16b): when this client tells the
//! server the player is typing, and how long the three dots of another
//! player last (`World::typing`).
//!
//! Pure, no browser APIs: time comes in as `now_ms`, so the tests need no
//! clock and no browser.

/// While the player types, at most one `ChatTyping` every 3 s.
pub const SEND_EVERY_MS: f64 = 3_000.0;

/// The dots of a player go away this long after their last `Typing`, if
/// no other one comes (and at once when their line arrives).
pub const DOTS_MS: f64 = 5_000.0;

/// Decides when to send `ClientMsg::ChatTyping` for the chat field.
#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub struct TypingSender {
    /// When the last `ChatTyping` went out, while the player is typing;
    /// `None` once they sent the line or cleared the field.
    last_sent_ms: Option<f64>,
}

impl TypingSender {
    /// The field now holds `text`, edited at `now_ms`; `can_write` says
    /// whether this player may chat (signed in, chat open to them).
    /// Returns whether to send `ChatTyping` now.
    pub fn on_input(&mut self, text: &str, can_write: bool, now_ms: f64) -> bool {
        // A field cleared by hand stops it, as sending does.
        if !can_write || text.trim().is_empty() {
            self.stop();
            return false;
        }
        // Book ch. 6 (Option): `is_none_or` is true for `None` (nothing
        // sent yet) or when the closure says enough time has passed.
        let due = self
            .last_sent_ms
            .is_none_or(|last| now_ms - last >= SEND_EVERY_MS);
        if due {
            self.last_sent_ms = Some(now_ms);
        }
        due
    }

    /// The line was sent or the field cleared: the next keystroke sends
    /// at once again.
    pub fn stop(&mut self) {
        self.last_sent_ms = None;
    }

    /// Whether the player counts as typing (a `ChatTyping` went out and
    /// they have not sent or cleared since).
    pub fn is_typing(&self) -> bool {
        self.last_sent_ms.is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sends_at_most_every_3s() {
        let mut t = TypingSender::default();
        assert!(t.on_input("o", true, 0.0), "the first key sends");
        assert!(!t.on_input("oi", true, 100.0));
        assert!(!t.on_input("oi ", true, 2_999.0));
        assert!(t.on_input("oi g", true, 3_000.0), "3 s later, again");
        assert!(!t.on_input("oi ge", true, 4_000.0));
        assert!(t.is_typing());
    }

    #[test]
    fn sending_or_clearing_stops_it() {
        let mut t = TypingSender::default();
        assert!(t.on_input("oi", true, 0.0));
        // Sent: the next line starts at once.
        t.stop();
        assert!(!t.is_typing());
        assert!(t.on_input("e", true, 500.0));
        // Cleared by hand (or only spaces left): nothing goes out.
        assert!(!t.on_input("", true, 600.0));
        assert!(!t.is_typing());
        assert!(!t.on_input("   ", true, 700.0));
        assert!(t.on_input("a", true, 800.0), "typing again sends at once");
    }

    #[test]
    fn never_sent_by_a_guest() {
        let mut t = TypingSender::default();
        assert!(!t.on_input("oi", false, 0.0));
        assert!(!t.on_input("oi gente", false, 5_000.0));
        assert!(!t.is_typing());
    }
}
