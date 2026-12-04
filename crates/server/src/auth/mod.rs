//! Accounts and sessions (ADR 023): who is signed in, and how they sign in.
//!
//! - [`session`]: the session token, its cookie and its row in `sessions`.
//! - [`provider`]: the [`IdentityProvider`] trait that the GitHub login
//!   (Task 7) and the fake login for tests and `dev-login` implement.
//! - `routes`: `GET /me`, `POST /auth/logout`, `/auth/dev` (with the
//!   `dev-login` feature only), the `Origin` check and CORS.

pub mod provider;
pub(crate) mod routes;
pub mod session;

use std::fmt;

use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use lambdaria_shared::protocol::{Lang, Look};
use sqlx::PgPool;

pub use provider::{IdentityProvider, ProviderUser};

/// Why an account request failed.
// Book ch. 9 (errors): one error type for the whole login and session
// flow. Each variant is one reason, and `IntoResponse` below turns each into
// its HTTP status, so a handler can use `?` all the way down.
#[derive(Debug)]
pub enum AuthError {
    /// No valid session cookie: answered with 401.
    NotSignedIn,
    /// The identity provider refused the code (or, for the fake provider,
    /// the login is not a valid name).
    InvalidCode,
    /// The user is not on `LAMBDARIA_LOGIN_ALLOWLIST`.
    NotAllowed,
    /// The server runs without a database, so there are no accounts.
    NoDatabase,
    /// A query failed.
    Database(sqlx::Error),
    /// The operating system gave no random bytes for a token.
    Random(getrandom::Error),
}

impl fmt::Display for AuthError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AuthError::NotSignedIn => write!(f, "not signed in"),
            AuthError::InvalidCode => write!(f, "the identity provider refused the code"),
            AuthError::NotAllowed => write!(f, "not on the login allowlist"),
            AuthError::NoDatabase => write!(f, "accounts are off (no database)"),
            AuthError::Database(error) => write!(f, "database error: {error}"),
            AuthError::Random(error) => write!(f, "no random bytes from the OS: {error}"),
        }
    }
}

impl std::error::Error for AuthError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            AuthError::Database(error) => Some(error),
            AuthError::Random(error) => Some(error),
            _ => None,
        }
    }
}

// Book ch. 9 (the ? operator): with this `From`, `?` on a sqlx `Result`
// inside a function returning `Result<_, AuthError>` converts the error by
// itself.
impl From<sqlx::Error> for AuthError {
    fn from(error: sqlx::Error) -> Self {
        AuthError::Database(error)
    }
}

impl IntoResponse for AuthError {
    fn into_response(self) -> Response {
        let status = match &self {
            AuthError::NotSignedIn => StatusCode::UNAUTHORIZED,
            AuthError::InvalidCode => StatusCode::BAD_REQUEST,
            AuthError::NotAllowed => StatusCode::FORBIDDEN,
            AuthError::NoDatabase => StatusCode::SERVICE_UNAVAILABLE,
            AuthError::Database(_) | AuthError::Random(_) => {
                // The message names the failure only: no token, login or
                // account id is ever part of it.
                tracing::error!("{self}");
                StatusCode::INTERNAL_SERVER_ERROR
            }
        };
        // The body stays empty: the status is all the client needs.
        status.into_response()
    }
}

/// An account row, as `/me` and the WebSocket need it.
#[derive(Debug, sqlx::FromRow)]
pub(crate) struct Account {
    pub id: i64,
    pub github_login: String,
    pub display_name: Option<String>,
    pub lang: Option<String>,
    pub track: Option<String>,
    /// The `Look` as JSON text (`look::text`), so no sqlx JSON feature is
    /// needed.
    pub look: Option<String>,
    pub profile_done: bool,
}

impl Account {
    /// Loads the account with this id.
    pub async fn load(pool: &PgPool, id: i64) -> Result<Option<Account>, AuthError> {
        let account = sqlx::query_as(
            "SELECT id, github_login, display_name, lang, track, look::text AS look,
                    profile_done_at IS NOT NULL AS profile_done
             FROM accounts WHERE id = $1",
        )
        .bind(id)
        .fetch_optional(pool)
        .await?;
        Ok(account)
    }

    /// The name, look and language the account plays with, once the
    /// first-login profile is done; `None` before (the player is a guest).
    pub fn player(&self) -> Option<(String, Look, Lang)> {
        if !self.profile_done {
            return None;
        }
        // Book ch. 9 (? on Option): `?` returns `None` early if any part
        // is missing or does not parse.
        let name = self.display_name.clone()?;
        let look = serde_json::from_str(self.look.as_deref()?).ok()?;
        let lang = Lang::from_tag(self.lang.as_deref()?)?;
        Some((name, look, lang))
    }
}

/// The account signed in through the request's session cookie, if any.
/// Fails with [`AuthError::NotSignedIn`] without a valid session.
pub(crate) async fn signed_in(
    pool: Option<&PgPool>,
    headers: &HeaderMap,
) -> Result<Account, AuthError> {
    let pool = pool.ok_or(AuthError::NotSignedIn)?;
    let token = session::token_from(headers).ok_or(AuthError::NotSignedIn)?;
    let id = session::account_of(pool, &token)
        .await?
        .ok_or(AuthError::NotSignedIn)?;
    // A session whose account is gone is removed by the cascade, so this
    // is only a race with a deletion.
    Account::load(pool, id).await?.ok_or(AuthError::NotSignedIn)
}

/// Signs in the user behind `code` at `provider`: checks the allowlist,
/// creates the account on first sight (refreshing the login on later
/// ones), starts a session and returns the `Set-Cookie` value for it.
// Book ch. 10 (trait bounds): `P: IdentityProvider` accepts any provider,
// the fake one or GitHub's (Task 7); the compiler makes one copy of this
// function per provider type, so the async call is resolved statically.
#[cfg_attr(
    not(any(test, feature = "dev-login")),
    allow(
        dead_code,
        reason = "the GitHub callback (M2 Task 7) is the first caller in release builds"
    )
)]
pub(crate) async fn sign_in<P: IdentityProvider>(
    state: &crate::AppState,
    provider: &P,
    code: &str,
) -> Result<String, AuthError> {
    let pool = state.pool.as_ref().ok_or(AuthError::NoDatabase)?;
    // Book ch. 17 (.await on a trait method): the provider's `async fn`
    // returns a future; `.await` runs it, here without leaving the task.
    let user = provider.exchange(code).await?;
    if !state.settings.login_allowlist.allows(user.id) {
        return Err(AuthError::NotAllowed);
    }
    let (account_id,): (i64,) = sqlx::query_as(
        "INSERT INTO accounts (github_id, github_login) VALUES ($1, $2)
         ON CONFLICT (github_id) DO UPDATE SET github_login = EXCLUDED.github_login
         RETURNING id",
    )
    .bind(user.id)
    .bind(&user.login)
    .fetch_one(pool)
    .await?;
    let token = session::create(pool, account_id, state.settings.session_ttl).await?;
    tracing::info!("signed in");
    Ok(session::set_cookie(&token, state.settings.session_ttl))
}

#[cfg(test)]
mod tests {
    use super::provider::FakeProvider;
    use super::*;
    use crate::config::Allowlist;
    use crate::{AppState, Settings};

    fn state(pool: PgPool, login_allowlist: Allowlist) -> AppState {
        AppState::new(
            Settings {
                login_allowlist,
                ..Settings::default()
            },
            Some(pool),
        )
    }

    async fn accounts(pool: &PgPool) -> Vec<(i64, String)> {
        sqlx::query_as("SELECT github_id, github_login FROM accounts ORDER BY id")
            .fetch_all(pool)
            .await
            .unwrap()
    }

    #[sqlx::test]
    async fn sign_in_follows_the_allowlist(pool: PgPool) {
        let alice = FakeProvider::id_of("alice");
        // Unset allowlist: nobody, and no account is created.
        let refused = sign_in(
            &state(pool.clone(), Allowlist::Nobody),
            &FakeProvider,
            "alice",
        )
        .await;
        assert!(matches!(refused, Err(AuthError::NotAllowed)));
        let others = Allowlist::Ids([1, 2].into());
        let refused = sign_in(&state(pool.clone(), others), &FakeProvider, "alice").await;
        assert!(matches!(refused, Err(AuthError::NotAllowed)));
        assert!(accounts(&pool).await.is_empty());

        let listed = Allowlist::Ids([alice].into());
        let cookie = sign_in(&state(pool.clone(), listed), &FakeProvider, "alice")
            .await
            .unwrap();
        assert!(cookie.starts_with(session::COOKIE_NAME));
        assert_eq!(accounts(&pool).await, vec![(alice, "alice".to_string())]);

        // Signing in again reuses the account.
        let everyone = state(pool.clone(), Allowlist::Everyone);
        sign_in(&everyone, &FakeProvider, "alice").await.unwrap();
        assert_eq!(accounts(&pool).await.len(), 1);
        let (sessions,): (i64,) = sqlx::query_as("SELECT count(*) FROM sessions")
            .fetch_one(&pool)
            .await
            .unwrap();
        assert_eq!(sessions, 2);
    }
}
