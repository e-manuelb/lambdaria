//! The OAuth `state` of a login in progress (ADR 023, M2 Task 7).
//!
//! `/auth/github/start` draws a random state and keeps it in two places:
//! - the short-lived `__Host-lambdaria_oauth` cookie, with the 16+
//!   confirmation and the language, so the callback only accepts the
//!   browser that started the login (no login forgery);
//! - [`PendingLogins`] on the server, so each state is accepted once, even
//!   if someone replays the callback URL with the same cookie.

use std::collections::HashMap;
use std::sync::Mutex;
use std::time::{Duration, Instant};

use axum::http::HeaderMap;
use lambdaria_shared::protocol::Lang;

use super::session::{Token, cookie_value};

/// The cookie's name; `__Host-` as for the session cookie.
pub const COOKIE_NAME: &str = "__Host-lambdaria_oauth";

/// How long a login may take between start and callback (cookie and
/// pending state alike).
pub const STATE_TTL: Duration = Duration::from_secs(10 * 60);

/// Most logins in progress at once. `start` needs no account, so without a
/// cap anyone could fill the memory with states.
const MAX_PENDING: usize = 10_000;

/// What the cookie carries from `start` to the callback. The 16+ box was
/// ticked: `start` refuses without it, and the cookie records it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LoginStart {
    pub state: Token,
    pub lang: Lang,
}

impl LoginStart {
    /// The `Set-Cookie` value: `<state hex>.1.<lang>`, where `1` is the
    /// 16+ confirmation.
    pub fn set_cookie(&self) -> String {
        format!(
            "{COOKIE_NAME}={}.1.{}; Max-Age={}; Path=/; Secure; HttpOnly; SameSite=Lax",
            self.state.to_hex(),
            self.lang.tag(),
            STATE_TTL.as_secs()
        )
    }

    /// Reads the cookie back. `None` if it is missing, malformed or lacks
    /// the 16+ confirmation.
    pub fn from_headers(headers: &HeaderMap) -> Option<LoginStart> {
        let value = cookie_value(headers, COOKIE_NAME)?;
        // Book ch. 8 (strings): `splitn` cuts the text at the first two
        // dots only, and `let else` below refuses any other shape.
        let mut parts = value.splitn(3, '.');
        let (Some(state), Some("1"), Some(lang)) = (parts.next(), parts.next(), parts.next())
        else {
            return None;
        };
        Some(LoginStart {
            state: Token::from_hex(state)?,
            lang: Lang::from_tag(lang)?,
        })
    }
}

/// The `Set-Cookie` value that deletes the state cookie: a state is used
/// once, whatever the callback's outcome.
pub fn clear_cookie() -> String {
    format!("{COOKIE_NAME}=; Max-Age=0; Path=/; Secure; HttpOnly; SameSite=Lax")
}

/// The states handed out by `start` and not yet used, with when each
/// expires.
// Book ch. 16 (Mutex): every request may add or take a state, from any
// thread. The lock is held only for a map operation, never across an
// `.await`, so a plain `std::sync::Mutex` is enough.
#[derive(Debug, Default)]
pub struct PendingLogins {
    states: Mutex<HashMap<Token, Instant>>,
}

impl PendingLogins {
    /// Remembers a new state for `ttl`. `false` if too many logins are in
    /// progress (the caller answers 503).
    pub fn insert(&self, state: Token, ttl: Duration) -> bool {
        let now = Instant::now();
        let mut states = self
            .states
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        if states.len() >= MAX_PENDING {
            // Book ch. 8 (hash maps): `retain` keeps only the entries for
            // which the closure says `true`, here the unexpired ones.
            states.retain(|_, expires| *expires > now);
            if states.len() >= MAX_PENDING {
                return false;
            }
        }
        states.insert(state, now + ttl);
        true
    }

    /// Takes a state out: `true` only the first time, and only before it
    /// expires.
    pub fn take(&self, state: &Token) -> bool {
        let mut states = self
            .states
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        states
            .remove(state)
            .is_some_and(|expires| expires > Instant::now())
    }
}

#[cfg(test)]
mod tests {
    use axum::http::{HeaderValue, header};

    use super::*;

    #[test]
    fn cookie_round_trips_and_needs_the_age_flag() {
        let start = LoginStart {
            state: Token::generate().unwrap(),
            lang: Lang::En,
        };
        let set = start.set_cookie();
        let pair = set.split(';').next().unwrap();
        let mut headers = HeaderMap::new();
        headers.insert(header::COOKIE, HeaderValue::from_str(pair).unwrap());
        assert_eq!(LoginStart::from_headers(&headers), Some(start.clone()));

        let without_age = pair.replace(".1.", ".0.");
        headers.insert(header::COOKIE, HeaderValue::from_str(&without_age).unwrap());
        assert_eq!(LoginStart::from_headers(&headers), None);
    }

    #[test]
    fn a_state_is_taken_once_and_expires() {
        let pending = PendingLogins::default();
        let state = Token::generate().unwrap();
        assert!(pending.insert(state.clone(), STATE_TTL));
        assert!(pending.take(&state));
        assert!(!pending.take(&state));

        let old = Token::generate().unwrap();
        assert!(pending.insert(old.clone(), Duration::ZERO));
        assert!(!pending.take(&old));
    }
}
