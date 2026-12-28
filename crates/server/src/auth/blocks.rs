//! `GET /me/blocks` and `POST /me/blocks/{handle}/remove` (M2 Task 17b):
//! the people the signed-in account muted or blocked, and a way to undo
//! one that does not need that person in the same room (ADR 027).
//!
//! Each row is named by its random handle (migration 0008), never by an
//! account or player id. The answers carry data only; the client turns
//! the kind into text.

use std::fmt;

use axum::Json;
use axum::extract::{Path, State};
use axum::http::{HeaderMap, StatusCode, header};
use axum::response::{IntoResponse, Response};

use super::routes::from_other_origin;
use super::{AuthError, signed_in};
use crate::AppState;
use crate::safety::{self, Handle, Kind, SafetyError};

/// Why a list or a removal failed.
// Book ch. 9 (own error type): the session check and the database each
// come in through a `From` impl below, so the handlers use `?` throughout;
// `IntoResponse` turns each variant into its status.
#[derive(Debug)]
pub(crate) enum BlocksError {
    /// No session (401), or the session lookup failed (see [`AuthError`]).
    Auth(AuthError),
    /// A mute or block query failed: 500.
    Safety(SafetyError),
    /// No such row of this account's, whatever the reason: 404.
    NotFound,
    /// `GET /me/blocks` from another site's page: 403.
    OtherOrigin,
}

impl From<AuthError> for BlocksError {
    fn from(error: AuthError) -> Self {
        BlocksError::Auth(error)
    }
}

impl From<SafetyError> for BlocksError {
    fn from(error: SafetyError) -> Self {
        BlocksError::Safety(error)
    }
}

impl fmt::Display for BlocksError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            BlocksError::Auth(error) => write!(f, "{error}"),
            BlocksError::Safety(error) => write!(f, "{error}"),
            BlocksError::NotFound => write!(f, "no such mute or block"),
            BlocksError::OtherOrigin => write!(f, "request from another origin"),
        }
    }
}

impl std::error::Error for BlocksError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            BlocksError::Auth(error) => Some(error),
            BlocksError::Safety(error) => Some(error),
            _ => None,
        }
    }
}

impl IntoResponse for BlocksError {
    fn into_response(self) -> Response {
        match self {
            BlocksError::Auth(error) => error.into_response(),
            BlocksError::Safety(error) => {
                // A fixed text, with no ids (see `SafetyError`).
                tracing::error!("{error}");
                StatusCode::INTERNAL_SERVER_ERROR.into_response()
            }
            // An empty body: a foreign, unknown or malformed handle all
            // look the same, so a guess learns nothing.
            BlocksError::NotFound => StatusCode::NOT_FOUND.into_response(),
            BlocksError::OtherOrigin => {
                tracing::info!("refused a request from another origin");
                StatusCode::FORBIDDEN.into_response()
            }
        }
    }
}

/// `GET /me/blocks`: a JSON array of `{"name", "kind", "handle"}`, one per
/// mute or block the signed-in account made, newest first. A person both
/// muted and blocked appears twice, with two handles.
///
/// A `GET` with personal data, so, like `/me/export`, it checks the origin
/// itself.
pub(crate) async fn list(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Response, BlocksError> {
    if from_other_origin(&headers, state.settings.client_origin.as_deref()) {
        return Err(BlocksError::OtherOrigin);
    }
    let account = signed_in(state.pool.as_ref(), &headers).await?;
    // A signed-in account always comes with a pool.
    let pool = state.pool.as_ref().ok_or(AuthError::NotSignedIn)?;
    // Book ch. 17 (async): `.await` yields this task while the database
    // answers, so the server keeps serving other requests meanwhile.
    let entries = safety::own_list(pool, account.id).await?;
    Ok((
        // Personal data: no cache keeps a copy.
        [(header::CACHE_CONTROL, "no-store")],
        Json(entries),
    )
        .into_response())
}

/// `POST /me/blocks/{handle}/remove`: deletes the signed-in account's mute
/// or block with that handle and answers 204. A handle that is not one of
/// its rows (another account's, unknown, or not a handle at all) gets the
/// same empty 404.
///
/// The `Origin` check (`check_origin`) has already run, as for every
/// `POST`.
pub(crate) async fn remove(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(handle): Path<String>,
) -> Result<Response, BlocksError> {
    let account = signed_in(state.pool.as_ref(), &headers).await?;
    let pool = state.pool.as_ref().ok_or(AuthError::NotSignedIn)?;
    let handle = Handle::parse(&handle).ok_or(BlocksError::NotFound)?;
    let removed = safety::remove(pool, account.id, &handle)
        .await?
        .ok_or(BlocksError::NotFound)?;
    // The same `()` notice an in-room Unmute or Unblock sends: every open
    // connection of the account reads its list again and gets a new
    // `Hidden`. A block hid both ways, so the other side hears too.
    state.watchers.changed(account.id);
    // An unmuted friend's lesson comes back to the friends list (ADR 065).
    state.watchers.friends_changed(account.id);
    if removed.kind == Kind::Block {
        state.watchers.changed(removed.other);
    }
    // Counts only, never ids (ADR 010).
    tracing::info!("removed a mute or block by handle");
    Ok(StatusCode::NO_CONTENT.into_response())
}
