//! Accounts and sessions (ADR 023): who is signed in, and how they sign in.
//!
//! - [`session`]: the session token, its cookie and its row in `sessions`.
//! - [`provider`]: the [`IdentityProvider`] trait that the GitHub login
//!   and the fake login for tests and `dev-login` implement, and the
//!   [`Provider`] names stored in `auth_identities` (ADR 026).
//! - [`github`]: the GitHub provider (Task 7).
//! - [`oauth_state`]: the single-use OAuth `state` of a login in progress.
//! - `profile`: `POST /me/profile`, the first-login profile (Task 8).
//! - `name`: `POST /me/name`, a new name after a moderator reset it (M9
//!   Task 15).
//! - `terms`: `POST /me/terms`, accepting the terms after they changed (M9
//!   Task 19, ADR 049).
//! - `blocks`: `GET /me/blocks` and `POST /me/blocks/{handle}/remove`, the
//!   account's own mutes and blocks (Task 17b).
//! - `look`: `POST /me/look`, a new look for a finished profile (M5 Task 1,
//!   ADR 060).
//! - `claim`: `POST /me/progress/claim`, a guest's receipts becoming the
//!   account's progress (M3 Task 11, ADR 031).
//! - `moderation`: `POST /me/appeal`, `GET /me/reports` and
//!   `POST /me/reports/seen`, the player's side of moderation (M9 Task 13).
//! - `routes`: `GET /me`, `GET /me/export`, `POST /me/delete` (ADR 028),
//!   `POST /auth/logout`, the GitHub login routes,
//!   `/auth/dev` (with the `dev-login` feature only), the `Origin` check
//!   and CORS.

mod blocks;
mod claim;
pub mod github;
pub(crate) mod look;
mod moderation;
mod name;
pub mod oauth_state;
mod profile;
pub mod provider;
pub(crate) mod routes;
pub mod session;
mod terms;

use std::fmt;

use axum::Json;
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use lambdaria_shared::account::TERMS_VERSION;
use lambdaria_shared::content::Track;
use lambdaria_shared::protocol::{Lang, Look};
use serde::Serialize;
use sqlx::{AssertSqlSafe, PgConnection, PgExecutor, PgPool};

pub(crate) use profile::set_track;
pub use provider::{IdentityProvider, Provider, ProviderUser};

use crate::db;
use crate::moderation::ban_mark;
use crate::moderation::sanctions::ACTIVE_SQL;
use crate::receipt::KeyError;

/// Why an account request failed.
// Book ch. 9 (errors): one error type for the whole login and session
// flow. Each variant is one reason, and `IntoResponse` below turns each into
// its HTTP status, so a handler can use `?` all the way down.
#[derive(Debug)]
pub enum AuthError {
    /// No valid session cookie: answered with 401.
    NotSignedIn,
    /// Signed in, but the account is under a ban (M9 Task 6), or signing in
    /// for the first time while the ban of a deleted account of the same user
    /// is active (M9 Task 17): 403 with `{"reason": "banned"}`.
    Banned,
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
    /// The key of the ban marks could not be used, so nobody knows whether
    /// this user is banned.
    Key(KeyError),
    /// The call to the identity provider failed (network, timeout or an
    /// answer it could not read).
    Provider(github::ProviderError),
}

impl fmt::Display for AuthError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AuthError::NotSignedIn => write!(f, "not signed in"),
            AuthError::Banned => write!(f, "the account is banned"),
            AuthError::InvalidCode => write!(f, "the identity provider refused the code"),
            AuthError::NotAllowed => write!(f, "not on the login allowlist"),
            AuthError::NoDatabase => write!(f, "accounts are off (no database)"),
            AuthError::Database(error) => write!(f, "database error: {error}"),
            AuthError::Random(error) => write!(f, "no random bytes from the OS: {error}"),
            AuthError::Key(error) => write!(f, "{error}"),
            AuthError::Provider(error) => write!(f, "identity provider: {error}"),
        }
    }
}

impl std::error::Error for AuthError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            AuthError::Database(error) => Some(error),
            AuthError::Random(error) => Some(error),
            AuthError::Key(error) => Some(error),
            AuthError::Provider(error) => Some(error),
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

impl From<KeyError> for AuthError {
    fn from(error: KeyError) -> Self {
        match error {
            KeyError::Database(error) => AuthError::Database(error),
            other => AuthError::Key(other),
        }
    }
}

impl From<github::ProviderError> for AuthError {
    fn from(error: github::ProviderError) -> Self {
        AuthError::Provider(error)
    }
}

/// The body of a refusal that says why, as a ban's 403 does: it tells it
/// from the other refusals with that status.
#[derive(Debug, Serialize)]
pub(crate) struct Refusal {
    pub reason: &'static str,
}

impl IntoResponse for AuthError {
    fn into_response(self) -> Response {
        let status = match &self {
            AuthError::NotSignedIn => StatusCode::UNAUTHORIZED,
            AuthError::Banned => {
                let body = Json(Refusal { reason: "banned" });
                return (StatusCode::FORBIDDEN, body).into_response();
            }
            AuthError::InvalidCode => StatusCode::BAD_REQUEST,
            AuthError::NotAllowed => StatusCode::FORBIDDEN,
            AuthError::NoDatabase => StatusCode::SERVICE_UNAVAILABLE,
            AuthError::Provider(_) => StatusCode::BAD_GATEWAY,
            AuthError::Database(_) | AuthError::Random(_) | AuthError::Key(_) => {
                // The message names the failure only: no token, login or
                // account id is ever part of it.
                tracing::error!("{self}");
                StatusCode::INTERNAL_SERVER_ERROR
            }
        };
        // No body for the others: the status is all the client needs.
        status.into_response()
    }
}

/// Why a login did not go through, as the client sees it: the callback
/// redirects to the client with `?login=<reason>` and nothing else, so no
/// detail of the failure reaches the address bar.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LoginRefusal {
    /// The player said no on GitHub's page.
    Cancelled,
    /// The GitHub account is not on the allowlist.
    NotAllowed,
    /// The GitHub account is under a ban that outlived the account here.
    /// Nothing else is said: not until when, nor why.
    Banned,
    /// Login is switched off here (no OAuth app or no database).
    Unavailable,
    /// Anything else: a wrong or reused state, a refused code, GitHub or
    /// the database failing.
    Failed,
}

impl LoginRefusal {
    /// The value of the `login=` parameter.
    pub fn as_str(self) -> &'static str {
        match self {
            LoginRefusal::Cancelled => "cancelled",
            LoginRefusal::NotAllowed => "not_allowed",
            LoginRefusal::Banned => "banned",
            LoginRefusal::Unavailable => "unavailable",
            LoginRefusal::Failed => "failed",
        }
    }
}

// Book ch. 9 (mapping errors): each detailed `AuthError` becomes one of the
// five reasons the client may see. With this `From`, `?` on an
// `AuthError` inside a function returning `Result<_, LoginRefusal>` does
// the mapping by itself.
impl From<AuthError> for LoginRefusal {
    fn from(error: AuthError) -> Self {
        match error {
            AuthError::NotAllowed => LoginRefusal::NotAllowed,
            AuthError::NoDatabase => LoginRefusal::Unavailable,
            // Only without an account: a banned player who still has one may
            // sign in, to appeal, export or delete it.
            AuthError::Banned => LoginRefusal::Banned,
            AuthError::NotSignedIn | AuthError::InvalidCode => LoginRefusal::Failed,
            AuthError::Database(_)
            | AuthError::Random(_)
            | AuthError::Key(_)
            | AuthError::Provider(_) => {
                // For the operator: the kind of failure only. None of these
                // messages holds a code, token, secret or login.
                tracing::warn!("login failed: {error}");
                LoginRefusal::Failed
            }
        }
    }
}

/// An account row, as `/me` and the WebSocket need it.
#[derive(Debug, sqlx::FromRow)]
pub(crate) struct Account {
    pub id: i64,
    /// The user name at the identity provider (ADR 026).
    pub login: String,
    pub display_name: Option<String>,
    /// What a moderator wrote when they reset the name, until the player
    /// saves one (M9 Task 15). Read with the name, so the two always match.
    pub name_reset_message: Option<String>,
    pub lang: Option<String>,
    pub track: Option<String>,
    /// The `Look` as JSON text (`look::text`), so no sqlx JSON feature is
    /// needed.
    pub look: Option<String>,
    pub profile_done: bool,
    /// The version of the terms it accepted last, if any.
    pub terms_version: Option<String>,
    /// A ban is active right now, by the database's clock.
    pub banned: bool,
}

impl Account {
    /// Loads the account with this id.
    ///
    /// The login comes from the account's first identity (ADR 026). Every
    /// account has one: migration 0004 copied the old accounts, and a login
    /// creates the account and its identity in one transaction. The join
    /// skips an account without one, which then counts as signed out.
    pub async fn load(db: impl PgExecutor<'_>, id: i64) -> Result<Option<Account>, AuthError> {
        // The ban comes with the account, in one statement: whoever has the
        // account has the answer, and there is no second read to forget or
        // to fail. Only a constant is put into the text; the id is bound.
        let sql = format!(
            "SELECT a.id, i.login,
                    a.display_name, a.name_reset_message, a.lang, a.track, a.look::text AS look,
                    a.profile_done_at IS NOT NULL AS profile_done,
                    a.terms_version,
                    EXISTS (
                        SELECT 1 FROM sanctions
                        WHERE account_id = a.id AND kind = 'ban' AND {ACTIVE_SQL}
                    ) AS banned
             FROM accounts a
             JOIN LATERAL (
                 SELECT login FROM auth_identities
                 WHERE account_id = a.id ORDER BY id LIMIT 1
             ) i ON true
             WHERE a.id = $1"
        );
        let account = sqlx::query_as(AssertSqlSafe(sql))
            .bind(id)
            .fetch_optional(db)
            .await?;
        Ok(account)
    }

    /// Whether the client shows the first-login screen: the profile is not
    /// done, or its stored track is no track any more (a former Swift
    /// player, whose track migration 0015 cleared). Saving the profile again
    /// keeps `profile_done_at`, so the new-account chat wait is not reset.
    pub fn needs_profile(&self) -> bool {
        // Book ch. 6 (Option): `and_then` gives `None` for a missing track
        // and for an id `Track::from_id` does not know.
        let track = self.track.as_deref().and_then(Track::from_id);
        !self.profile_done || track.is_none()
    }

    /// Whether the account accepted the terms as they are now.
    pub fn accepted_terms(&self) -> bool {
        // Book ch. 6 (Option): `as_deref` lends the `String` as `&str`, so an
        // account that never accepted any (`None`) is simply not equal.
        self.terms_version.as_deref() == Some(TERMS_VERSION)
    }

    /// Whether the client asks for the new terms on a screen of their own
    /// (ADR 049). Not while the profile is asked for: its form has the same
    /// question, and nobody is asked twice.
    pub fn needs_terms(&self) -> bool {
        !self.needs_profile() && !self.accepted_terms()
    }

    /// The name, look and language the account plays with, once the
    /// first-login profile is done and the current terms are accepted;
    /// `None` before (the player is a guest).
    pub fn player(&self) -> Option<(String, Look, Lang)> {
        if !self.profile_done || !self.accepted_terms() {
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
/// Fails with [`AuthError::NotSignedIn`] without a valid session, and with
/// [`AuthError::Banned`] while the account is under a ban.
///
/// The one to use in a new route. Its reads have the time limit of
/// [`db::limited`]; what the route does after them needs its own.
pub(crate) async fn signed_in(
    pool: Option<&PgPool>,
    headers: &HeaderMap,
) -> Result<Account, AuthError> {
    let account = signed_in_even_banned(pool, headers).await?;
    // Book ch. 9 (errors as values): a ban is one more reason to refuse, so
    // each route's `?` passes it on, with nothing new to write there.
    if account.banned {
        return Err(AuthError::Banned);
    }
    Ok(account)
}

/// [`signed_in`], but a banned account passes too. Only for what a ban does
/// not take away: seeing one's own account and ban (`GET /me`), its data
/// (`GET /me/export`), appealing (`POST /me/appeal`), deleting the account
/// (`POST /me/delete`), and taking the build page off the public profile
/// (`POST /me/build/unlink`, and `POST /me/build/visibility` to hide it).
/// `tests/it/ban.rs` has every route of the source in a table, and fails for
/// any other one that lets a ban through.
pub(crate) async fn signed_in_even_banned(
    pool: Option<&PgPool>,
    headers: &HeaderMap,
) -> Result<Account, AuthError> {
    let pool = pool.ok_or(AuthError::NotSignedIn)?;
    let token = session::token_from(headers).ok_or(AuthError::NotSignedIn)?;
    let account = db::limited(pool, async |tx| {
        // `None`, not an error, so that the transaction is committed: an
        // expired session was just removed.
        let Some(id) = session::account_of(tx, &token).await? else {
            return Ok(None);
        };
        Account::load(&mut **tx, id).await
    })
    .await?;
    // A session whose account is gone is removed by the cascade, so `None`
    // from `Account::load` is only a race with a deletion.
    account.ok_or(AuthError::NotSignedIn)
}

/// Signs in the user behind `code` at `provider`: checks the allowlist,
/// creates the account on first sight (refreshing the login on later
/// ones), starts a session and returns the `Set-Cookie` value for it.
/// Fails with [`AuthError::Banned`], with nothing written, for a new account
/// of a user whose ban is still active (M9 Task 17).
///
/// Callers come here only after the 16+ confirmation: the GitHub start
/// refuses without it, and the local dev login stands in for the whole
/// entry screen. So a new account records `age_confirmed_at`, and `lang`
/// (the language picked on the entry screen) as its first language, which
/// the first-login profile can still change.
// Book ch. 10 (trait bounds): `P: IdentityProvider` accepts any provider,
// the fake one or GitHub's; the compiler makes one copy of this function
// per provider type, so the async call is resolved statically.
pub(crate) async fn sign_in<P: IdentityProvider>(
    state: &crate::AppState,
    provider: &P,
    code: &str,
    lang: Option<Lang>,
) -> Result<String, AuthError> {
    let pool = state.pool.as_ref().ok_or(AuthError::NoDatabase)?;
    // Book ch. 17 (.await on a trait method): the provider's `async fn`
    // returns a future; `.await` runs it, here without leaving the task.
    let user = provider.exchange(code).await?;
    // Book ch. 6 (match on an enum): each provider has its own allowlist
    // rule. Only GitHub exists, and its allowlist holds GitHub numeric ids
    // (the identity's `provider_user_id`).
    let allowed = match provider.provider() {
        Provider::Github => state.settings.login_allowlist.allows(user.id),
    };
    if !allowed {
        return Err(AuthError::NotAllowed);
    }
    // Only now, so no connection waits for the provider above. The account
    // and its session in one transaction: a failed login leaves neither.
    // Book ch. 9 (`?` in a closure): it ends the closure, not `sign_in`, with
    // an `Err`, and `limited` then rolls everything back.
    let token = db::limited(pool, async |tx| {
        let account_id = upsert_account(tx, provider.provider(), &user, lang).await?;
        session::create_in(tx, account_id, state.settings.session_ttl).await
    })
    .await?;
    tracing::info!("signed in");
    Ok(session::set_cookie(&token, state.settings.session_ttl))
}

/// Finds or creates the account of `user` at `provider`, inside the
/// caller's transaction, and returns its id. Only `auth_identities` says
/// who the user is (ADR 026; migration 0014 dropped the old GitHub columns
/// of `accounts`).
///
/// - Known identity: refreshes its login (it may have been renamed; the id
///   never changes).
/// - Unknown identity: creates the account and its identity, unless an active
///   ban of a deleted account has its mark. A known one is not asked about:
///   its ban, if any, is on the account itself.
///
/// A new account records `age_confirmed_at` and `lang`, as [`sign_in`]
/// explains.
// Book ch. 15 (deref coercion): `sign_in` passes `tx`, a transaction;
// it derefs to its `PgConnection`, so the compiler turns it into the
// `&mut PgConnection` asked for here, and every query runs inside it.
// Each query takes `&mut *conn`, a fresh short borrow (Book ch. 4), so
// `conn` can be used again by the next one.
async fn upsert_account(
    conn: &mut PgConnection,
    provider: Provider,
    user: &ProviderUser,
    lang: Option<Lang>,
) -> Result<i64, AuthError> {
    let provider_user_id = user.provider_user_id();
    if let Some(account_id) = find_identity(conn, provider, &provider_user_id).await? {
        refresh(conn, account_id, provider, user).await?;
        return Ok(account_id);
    }

    // Before any write. On an error `?` ends the sign-in here, so a check
    // that failed lets nobody in.
    if ban_mark::is_marked(conn, provider, &provider_user_id).await? {
        return Err(AuthError::Banned);
    }

    // First sight of this user: a new account, then its identity.
    let (account_id,): (i64,) = sqlx::query_as(
        "INSERT INTO accounts (lang, age_confirmed_at) VALUES ($1, now()) RETURNING id",
    )
    .bind(lang.map(Lang::tag))
    .fetch_one(&mut *conn)
    .await?;
    // Concurrent first logins of one user (a double click, several tabs):
    // each found no identity above and made its own account. The unique
    // key `(provider, provider_user_id)` lets only one identity in. A
    // second insert waits until the first transaction ends; if it
    // committed, `DO NOTHING` inserts nothing and `RETURNING` gives no
    // row, so this login lost the race.
    let claimed: Option<(i64,)> = sqlx::query_as(
        "INSERT INTO auth_identities (account_id, provider, provider_user_id, login)
         VALUES ($1, $2, $3, $4)
         ON CONFLICT (provider, provider_user_id) DO NOTHING
         RETURNING account_id",
    )
    .bind(account_id)
    .bind(provider.as_str())
    .bind(&provider_user_id)
    .bind(&user.login)
    .fetch_optional(&mut *conn)
    .await?;
    if claimed.is_some() {
        return Ok(account_id);
    }

    // Lost the race: drop the account just made (nothing else points to
    // it yet) and sign in to the winner's, as a later login would.
    sqlx::query("DELETE FROM accounts WHERE id = $1")
        .bind(account_id)
        .execute(&mut *conn)
        .await?;
    // The winner committed, so its identity is visible now; it is gone
    // only if that account was deleted in between, a race too rare to
    // retry (the player signs in again). Book ch. 9 (`ok_or` then `?`):
    // the missing row becomes an error, the transaction rolls back, and
    // the account deleted above comes back as if nothing happened.
    let winner = find_identity(conn, provider, &provider_user_id)
        .await?
        .ok_or(AuthError::Database(sqlx::Error::RowNotFound))?;
    refresh(conn, winner, provider, user).await?;
    Ok(winner)
}

/// The account id of an identity, if it exists.
async fn find_identity(
    conn: &mut PgConnection,
    provider: Provider,
    provider_user_id: &str,
) -> Result<Option<i64>, AuthError> {
    // This lookup takes no lock; see the lock order in `refresh`.
    let row: Option<(i64,)> = sqlx::query_as(
        "SELECT account_id FROM auth_identities
         WHERE provider = $1 AND provider_user_id = $2",
    )
    .bind(provider.as_str())
    .bind(provider_user_id)
    .fetch_optional(&mut *conn)
    .await?;
    Ok(row.map(|(account_id,)| account_id))
}

/// A later login of a known identity: confirms the account's age (an
/// account from before the 16+ box has none) and refreshes the login.
///
/// Lock order: the account row first, the identity row second. Two logins
/// of the same user at once then wait for each other on the account row
/// and never hold the two locks crosswise (which PostgreSQL ends with
/// "deadlock detected"); the account row's lock, held until the commit,
/// makes them run one after the other.
async fn refresh(
    conn: &mut PgConnection,
    account_id: i64,
    provider: Provider,
    user: &ProviderUser,
) -> Result<(), AuthError> {
    sqlx::query(
        "UPDATE accounts SET age_confirmed_at = COALESCE(age_confirmed_at, now())
         WHERE id = $1",
    )
    .bind(account_id)
    .execute(&mut *conn)
    .await?;
    sqlx::query(
        "UPDATE auth_identities SET login = $3
         WHERE provider = $1 AND provider_user_id = $2",
    )
    .bind(provider.as_str())
    .bind(user.provider_user_id())
    .bind(&user.login)
    .execute(&mut *conn)
    .await?;
    Ok(())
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
            None,
        )
    }

    /// `(provider user id, login)` of every account, from its identity.
    async fn accounts(pool: &PgPool) -> Vec<(i64, String)> {
        sqlx::query_as(
            "SELECT i.provider_user_id::bigint, i.login
             FROM accounts a JOIN auth_identities i ON i.account_id = a.id
             ORDER BY a.id",
        )
        .fetch_all(pool)
        .await
        .unwrap()
    }

    /// Many logins of the same new user at once (a double click, several
    /// tabs) all succeed and share one account and one identity. Each login
    /// runs on its own task and connection, so the transactions overlap in
    /// PostgreSQL; if they took their row locks in different orders, some
    /// would end in "deadlock detected" (QA, PR #76). On a slow machine a
    /// login may wait for the others past its time limit; like a player, it
    /// then signs in again. No other error is accepted.
    // The test database's default pool has 5 connections; this one takes
    // the test's options and allows 20 (the most sqlx allows a test pool),
    // so all 20 logins run at once.
    #[sqlx::test]
    async fn concurrent_first_logins_share_one_account(
        pool_options: sqlx::postgres::PgPoolOptions,
        connect_options: sqlx::postgres::PgConnectOptions,
    ) {
        let pool = pool_options
            .max_connections(20)
            .connect_with(connect_options)
            .await
            .unwrap();
        for round in 0..10 {
            let login = format!("new-{round}");
            let state = state(pool.clone(), Allowlist::Everyone);
            let tasks: Vec<_> = (0..20u64)
                .map(|i| {
                    let state = state.clone();
                    let login = login.clone();
                    tokio::spawn(async move {
                        // Spread the starts over a few milliseconds, as
                        // real requests arrive: the early ones create the
                        // account, the later ones find the identity.
                        tokio::time::sleep(std::time::Duration::from_millis(i % 7)).await;
                        loop {
                            match sign_in(&state, &FakeProvider, &login, None).await {
                                Err(AuthError::Database(error)) if db::out_of_time(&error) => {}
                                answer => return answer,
                            }
                        }
                    })
                })
                .collect();
            for task in tasks {
                let result = tokio::time::timeout(std::time::Duration::from_secs(60), task)
                    .await
                    .expect("a login that ends in time")
                    .unwrap();
                assert!(result.is_ok(), "round {round}: {:?}", result.err());
            }
            let (accounts, identities): (i64, i64) = sqlx::query_as(
                "SELECT (SELECT count(*) FROM accounts),
                        (SELECT count(*) FROM auth_identities WHERE login = $1)",
            )
            .bind(&login)
            .fetch_one(&pool)
            .await
            .unwrap();
            // One new account per round: a login that lost the race
            // left no account behind.
            assert_eq!((accounts, identities), (round + 1, 1), "round {round}");
        }
    }

    #[sqlx::test]
    async fn sign_in_follows_the_allowlist(pool: PgPool) {
        let alice = FakeProvider::id_of("alice");
        // Unset allowlist: nobody, and no account is created.
        let refused = sign_in(
            &state(pool.clone(), Allowlist::Nobody),
            &FakeProvider,
            "alice",
            None,
        )
        .await;
        assert!(matches!(refused, Err(AuthError::NotAllowed)));
        let others = Allowlist::Ids([1, 2].into());
        let refused = sign_in(&state(pool.clone(), others), &FakeProvider, "alice", None).await;
        assert!(matches!(refused, Err(AuthError::NotAllowed)));
        assert!(accounts(&pool).await.is_empty());

        let listed = Allowlist::Ids([alice].into());
        let cookie = sign_in(&state(pool.clone(), listed), &FakeProvider, "alice", None)
            .await
            .unwrap();
        assert!(cookie.starts_with(session::COOKIE_NAME));
        assert_eq!(accounts(&pool).await, vec![(alice, "alice".to_string())]);

        // Signing in again reuses the account.
        let everyone = state(pool.clone(), Allowlist::Everyone);
        sign_in(&everyone, &FakeProvider, "alice", None)
            .await
            .unwrap();
        assert_eq!(accounts(&pool).await.len(), 1);
        let (sessions,): (i64,) = sqlx::query_as("SELECT count(*) FROM sessions")
            .fetch_one(&pool)
            .await
            .unwrap();
        assert_eq!(sessions, 2);
    }
}
