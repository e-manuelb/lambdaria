//! Session tokens and the session cookie (ADR 023).
//!
//! A token is 32 random bytes from the operating system, sent to the
//! browser in the `__Host-lambdaria_session` cookie as 64 hex characters.
//! The database keeps only its SHA-256, so someone who reads the
//! `sessions` table still cannot sign in as anyone.

use std::fmt;
use std::time::Duration;

use axum::http::{HeaderMap, header};
use sha2::{Digest, Sha256};
use sqlx::{PgConnection, PgPool};

use super::AuthError;
use crate::db;

/// The cookie's name. The `__Host-` prefix makes browsers accept it only
/// with `Secure`, `Path=/` and no `Domain`, so it stays on the API host and
/// no other subdomain can set or overwrite it.
pub const COOKIE_NAME: &str = "__Host-lambdaria_session";

/// How long a session lasts: 30 days from sign-in, fixed (ADR 023).
pub const SESSION_TTL: Duration = Duration::from_secs(30 * 24 * 60 * 60);

/// A session token. Only the browser has it; the server keeps its hash.
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct Token([u8; 32]);

// Book ch. 10 (traits): a hand-written `Debug` that never prints the bytes,
// so a token can't leak through a `{:?}` in a log line or a test failure.
impl fmt::Debug for Token {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Token(<redacted>)")
    }
}

impl Token {
    /// A new token from the operating system's random source.
    pub fn generate() -> Result<Token, AuthError> {
        let mut bytes = [0u8; 32];
        getrandom::fill(&mut bytes).map_err(AuthError::Random)?;
        Ok(Token(bytes))
    }

    pub fn as_bytes(&self) -> &[u8; 32] {
        &self.0
    }

    /// The token as 64 lowercase hex characters, the cookie's value.
    pub fn to_hex(&self) -> String {
        self.0.iter().map(|byte| format!("{byte:02x}")).collect()
    }

    /// Reads a token back from its hex form; `None` for anything else.
    pub fn from_hex(text: &str) -> Option<Token> {
        if text.len() != 64 || !text.is_ascii() {
            return None;
        }
        let mut bytes = [0u8; 32];
        // Book ch. 8 (strings): `is_ascii` above makes every character one
        // byte, so slicing by two bytes never cuts a character in half.
        for (i, byte) in bytes.iter_mut().enumerate() {
            *byte = u8::from_str_radix(&text[2 * i..2 * i + 2], 16).ok()?;
        }
        Some(Token(bytes))
    }

    /// The SHA-256 stored in `sessions.token_hash`.
    fn hash(&self) -> [u8; 32] {
        Sha256::digest(self.0).into()
    }
}

/// [`create_in`], in a transaction of its own.
pub async fn create(pool: &PgPool, account_id: i64, ttl: Duration) -> Result<Token, AuthError> {
    db::limited(pool, async |tx| create_in(tx, account_id, ttl).await).await
}

/// Starts a session for `account_id`, lasting `ttl`, and returns its token.
/// The account's expired sessions are removed on the way. The token is good
/// once the caller's transaction is committed.
// Book ch. 17 (async): each query waits on the database; `.await` lets
// Tokio serve other connections meanwhile.
pub(crate) async fn create_in(
    conn: &mut PgConnection,
    account_id: i64,
    ttl: Duration,
) -> Result<Token, AuthError> {
    let token = Token::generate()?;
    sqlx::query("DELETE FROM sessions WHERE account_id = $1 AND expires_at <= now()")
        .bind(account_id)
        .execute(&mut *conn)
        .await?;
    sqlx::query(
        "INSERT INTO sessions (token_hash, account_id, expires_at)
         VALUES ($1, $2, now() + make_interval(secs => $3))",
    )
    .bind(token.hash().as_slice())
    .bind(account_id)
    .bind(ttl.as_secs_f64())
    .execute(conn)
    .await?;
    Ok(token)
}

/// The account a token signs in, or `None` if there is no such session or
/// it has expired. An expired session is removed.
pub async fn account_of(conn: &mut PgConnection, token: &Token) -> Result<Option<i64>, AuthError> {
    let hash = token.hash();
    sqlx::query("DELETE FROM sessions WHERE token_hash = $1 AND expires_at <= now()")
        .bind(hash.as_slice())
        .execute(&mut *conn)
        .await?;
    let row: Option<(i64,)> = sqlx::query_as(
        "SELECT account_id FROM sessions WHERE token_hash = $1 AND expires_at > now()",
    )
    .bind(hash.as_slice())
    .fetch_optional(conn)
    .await?;
    // Book ch. 13 (closures): `map` takes the id out of the one-field row.
    Ok(row.map(|(id,)| id))
}

/// Ends a session (signing out). Nothing happens if it does not exist.
pub async fn delete(pool: &PgPool, token: &Token) -> Result<(), AuthError> {
    db::limited(pool, async |tx| {
        sqlx::query("DELETE FROM sessions WHERE token_hash = $1")
            .bind(token.hash().as_slice())
            .execute(&mut **tx)
            .await?;
        Ok(())
    })
    .await
}

/// The `Set-Cookie` value that stores `token` in the browser for `max_age`.
///
/// - `HttpOnly`: page scripts can't read it.
/// - `Secure`: sent over HTTPS only (browsers treat `localhost` as secure).
/// - `SameSite=Lax`: not sent on cross-site requests, apart from top-level
///   navigations.
/// - `Path=/` and no `Domain`, as the `__Host-` prefix requires.
pub fn set_cookie(token: &Token, max_age: Duration) -> String {
    format!(
        "{COOKIE_NAME}={}; Max-Age={}; Path=/; Secure; HttpOnly; SameSite=Lax",
        token.to_hex(),
        max_age.as_secs()
    )
}

/// The `Set-Cookie` value that deletes the cookie (`Max-Age=0`).
pub fn clear_cookie() -> String {
    format!("{COOKIE_NAME}=; Max-Age=0; Path=/; Secure; HttpOnly; SameSite=Lax")
}

/// The session token in the request's `Cookie` headers, if there is a
/// well-formed one.
pub fn token_from(headers: &HeaderMap) -> Option<Token> {
    cookie_value(headers, COOKIE_NAME).and_then(Token::from_hex)
}

/// The value of the cookie `name` in the request's `Cookie` headers.
pub(crate) fn cookie_value<'a>(headers: &'a HeaderMap, name: &str) -> Option<&'a str> {
    // A request may carry several `Cookie` headers, each with several
    // `name=value` pairs separated by `;`.
    // Book ch. 10 (lifetimes): the `&str` returned points into `headers`,
    // so `'a` ties it to them: it can't outlive the request.
    headers
        .get_all(header::COOKIE)
        .iter()
        .filter_map(|value| value.to_str().ok())
        .flat_map(|value| value.split(';'))
        .filter_map(|pair| pair.trim().split_once('='))
        .find(|(cookie, _)| *cookie == name)
        .map(|(_, value)| value)
}

#[cfg(test)]
mod tests {
    use axum::http::HeaderValue;

    use super::*;

    #[test]
    fn hex_round_trips() {
        let token = Token::generate().unwrap();
        assert_eq!(Token::from_hex(&token.to_hex()), Some(token));
        assert_eq!(Token::from_hex("zz"), None);
        assert_eq!(Token::from_hex(&"g".repeat(64)), None);
        assert_eq!(Token::from_hex(&"é".repeat(32)), None);
    }

    #[test]
    fn debug_hides_the_token() {
        let token = Token::generate().unwrap();
        assert!(!format!("{token:?}").contains(&token.to_hex()[..8]));
    }

    #[test]
    fn reads_the_cookie_among_others() {
        let token = Token::generate().unwrap();
        let mut headers = HeaderMap::new();
        headers.append(header::COOKIE, HeaderValue::from_static("theme=dark"));
        let value = format!("a=1; {COOKIE_NAME}={}; b=2", token.to_hex());
        headers.append(header::COOKIE, value.parse().unwrap());
        assert_eq!(token_from(&headers), Some(token));
        assert_eq!(token_from(&HeaderMap::new()), None);
    }
}
