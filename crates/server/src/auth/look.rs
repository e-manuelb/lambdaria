//! `POST /me/look` (M5 Task 1, ADR 060): a signed-in player with a finished
//! profile changes how their character looks. The body is checked here, the
//! database is what counts, and the player's open connection is told so
//! their room sees the change.

use axum::Json;
use axum::body::Bytes;
use axum::extract::State;
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use lambdaria_shared::protocol::Look;
use serde::Deserialize;
use serde_json::Value;
use sqlx::PgPool;

use super::profile::Refusal;
use super::{AuthError, signed_in};
use crate::AppState;
use crate::db;
use crate::moderation::routes::object_from;
use crate::object::Object;
use crate::rooms::Notice;

/// The body of `POST /me/look`.
#[derive(Debug, Deserialize)]
struct LookForm {
    look: Value,
}

/// A look from a request: a JSON object with every field, each index below
/// its count. `None` for anything else.
pub(super) fn parse(value: Value) -> Option<Look> {
    let Object(look) = serde_json::from_value::<Object<Look>>(value).ok()?;
    // Book ch. 6 (`Option`): `then_some` turns the check into `Some(look)`.
    look.in_range().then_some(look)
}

/// The look stored for `account`; `None` without the account or a look that
/// reads. It has the time limit of [`db::limited`], as the connection waits
/// for it.
pub(crate) async fn stored(pool: &PgPool, account: i64) -> Result<Option<Look>, sqlx::Error> {
    let row: Option<(Option<String>,)> = db::limited(pool, async |tx| {
        sqlx::query_as("SELECT look::text FROM accounts WHERE id = $1")
            .bind(account)
            .fetch_optional(&mut **tx)
            .await
    })
    .await?;
    Ok(row
        .and_then(|(look,)| look)
        .and_then(|look| serde_json::from_str(&look).ok()))
}

/// Why a look change was refused.
// Book ch. 9 (own error type): one variant per way it can fail, and the
// `From` impls let the handler use `?`.
#[derive(Debug)]
pub(crate) enum LookError {
    /// No session, banned, or the database failed (see [`AuthError`]).
    Auth(AuthError),
    /// Not a look in range: 400.
    Invalid,
    /// The first-login profile is not finished: 403.
    NoProfile,
    /// Changed too recently: 429.
    TooSoon,
}

impl From<AuthError> for LookError {
    fn from(error: AuthError) -> Self {
        LookError::Auth(error)
    }
}

impl From<sqlx::Error> for LookError {
    fn from(error: sqlx::Error) -> Self {
        LookError::Auth(AuthError::Database(error))
    }
}

impl IntoResponse for LookError {
    fn into_response(self) -> Response {
        let (status, reason) = match self {
            LookError::Auth(error) => return error.into_response(),
            LookError::Invalid => (StatusCode::BAD_REQUEST, "look"),
            LookError::NoProfile => (StatusCode::FORBIDDEN, "profile"),
            LookError::TooSoon => (StatusCode::TOO_MANY_REQUESTS, "slow_down"),
        };
        tracing::info!(reason, "look change refused");
        (status, Json(Refusal { reason })).into_response()
    }
}

/// `POST /me/look {look}`: stores a new look and answers 204.
///
/// Refuses with 401 without a session, 403 when banned or without a
/// finished profile, 400 for a body that is no look in range, and 429 within
/// [`Settings::look_change_wait`](crate::Settings::look_change_wait) of the
/// account's last change. A refusal writes nothing.
pub(crate) async fn change(
    State(state): State<AppState>,
    headers: HeaderMap,
    // Read as bytes, so every bad body gets the one reason.
    body: Bytes,
) -> Result<StatusCode, LookError> {
    let account = signed_in(state.pool.as_ref(), &headers).await?;
    let look = object_from::<LookForm>(&body)
        .ok()
        .and_then(|form| parse(form.look))
        .ok_or(LookError::Invalid)?;
    if !account.profile_done {
        return Err(LookError::NoProfile);
    }
    let pool = state.pool.as_ref().ok_or(AuthError::NoDatabase)?;
    // Last of the checks, so a refused request does not use up the turn.
    // Book ch. 16 (Mutex): taking the token is one step under a lock, so of
    // two requests at once, only one passes.
    state
        .look_buckets
        .take(account.id, tokio::time::Instant::now())
        .map_err(|_| LookError::TooSoon)?;
    let json = serde_json::to_string(&look).expect("a Look always serializes");
    let written = db::limited(pool, async |tx| {
        let update = sqlx::query("UPDATE accounts SET look = $2::jsonb WHERE id = $1")
            .bind(account.id)
            .bind(json);
        Ok::<_, sqlx::Error>(update.execute(&mut **tx).await?.rows_affected())
    })
    .await;
    // Told also after an error: out of time during the commit, the look may
    // be stored all the same, and the connection reads what is there.
    state.rooms.notify(account.id, Notice::Look);
    match written? {
        // Deleted since the session was read.
        0 => Err(AuthError::NotSignedIn.into()),
        _ => {
            tracing::info!("look changed");
            Ok(StatusCode::NO_CONTENT)
        }
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use crate::Settings;
    use crate::limit::ChatBuckets;

    /// The default limit, to the millisecond, with the clock passed in.
    #[test]
    fn a_look_changes_once_every_five_seconds() {
        let wait = Settings::default().look_change_wait;
        assert_eq!(wait, Duration::from_secs(5));
        let buckets = ChatBuckets::new(1, wait);
        let start = tokio::time::Instant::now();
        assert!(buckets.take(7, start).is_ok());
        let early = start + wait - Duration::from_millis(1);
        assert!(buckets.take(7, early).is_err());
        // Another account has its own turn.
        assert!(buckets.take(8, early).is_ok());
        assert!(buckets.take(7, start + wait).is_ok());
    }
}
