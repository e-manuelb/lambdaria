//! `POST /me/progress/claim` (M3 Task 11, ADR 031): on login, a guest's
//! receipts become the signed-in account's progress.
//!
//! Receipts are checked as on the WebSocket (`crate::receipt`): forged,
//! expired or out-of-bounds ones are ignored and counted, not refused. The
//! valid ones are merged into the stored progress, which only grows, so
//! claiming the same receipts twice changes nothing. The account's live
//! connection, if any, is then told (M4): it sends its tab the new
//! progress and an `IslandOpened` per island the claim opened.

use std::fmt;

use axum::Json;
use axum::body::Bytes;
use axum::extract::State;
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use lambdaria_shared::progress::{master_done, newly_opened};
use lambdaria_shared::study::{ClaimRequest, ClaimResult};

use super::{AuthError, signed_in};
use crate::moderation::routes::object_from;
use crate::receipt::{self, Merged};
use crate::rooms::Notice;
use crate::{AppState, progress};

/// Why a claim failed. Nothing was saved, or only part of the valid
/// receipts (progress only grows, so sending them again finishes it).
// Book ch. 9 (own error type): the session check and the database come in
// through `From`, so the handler uses `?`; `IntoResponse` picks a status.
#[derive(Debug)]
pub(crate) enum ClaimError {
    /// No session (401), or the session lookup failed.
    Auth(AuthError),
    /// The body is not `{"receipts": [...]}`: 400.
    BadBody,
    /// No lessons loaded, or no receipts key: nothing can be checked, 503.
    /// The browser keeps its receipts and tries again later.
    Unavailable,
    /// Reading or saving progress failed: 500.
    Database(sqlx::Error),
}

impl From<AuthError> for ClaimError {
    fn from(error: AuthError) -> Self {
        ClaimError::Auth(error)
    }
}

impl From<sqlx::Error> for ClaimError {
    fn from(error: sqlx::Error) -> Self {
        ClaimError::Database(error)
    }
}

impl fmt::Display for ClaimError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ClaimError::Auth(error) => write!(f, "{error}"),
            ClaimError::BadBody => f.write_str("a claim body that is not a list of receipts"),
            ClaimError::Unavailable => f.write_str("receipts cannot be checked now"),
            ClaimError::Database(error) => write!(f, "claiming receipts failed: {error}"),
        }
    }
}

impl std::error::Error for ClaimError {}

impl IntoResponse for ClaimError {
    fn into_response(self) -> Response {
        match self {
            ClaimError::Auth(error) => error.into_response(),
            ClaimError::BadBody => StatusCode::BAD_REQUEST.into_response(),
            ClaimError::Unavailable => StatusCode::SERVICE_UNAVAILABLE.into_response(),
            ClaimError::Database(_) => {
                // The text names the failure only: no id, no receipt.
                tracing::error!("{self}");
                StatusCode::INTERNAL_SERVER_ERROR.into_response()
            }
        }
    }
}

/// `POST /me/progress/claim` with `{"receipts": [...]}`: merges the valid
/// receipts into the signed-in account's progress and answers
/// `{"merged": n, "ignored": m}` ([`ClaimResult`]).
///
/// The `Origin` check (`check_origin`) has already run, as for every
/// `POST`: a page on another site gets 403 before this handler.
pub(crate) async fn claim(
    State(state): State<AppState>,
    headers: HeaderMap,
    body: Bytes,
) -> Result<Response, ClaimError> {
    let account = signed_in(state.pool.as_ref(), &headers).await?;
    // A signed-in account always comes with a pool.
    let pool = state.pool.as_ref().ok_or(AuthError::NotSignedIn)?;
    let request: ClaimRequest = object_from(&body).map_err(|_| ClaimError::BadBody)?;
    let outline = state
        .catalog
        .as_ref()
        .and_then(|catalog| catalog.rules_outline())
        .ok_or(ClaimError::Unavailable)?;
    let key = state.keys.get().await.ok_or(ClaimError::Unavailable)?;

    let before = progress::load(pool, account.id).await?;
    let (after, merged) = receipt::merge(
        key,
        outline,
        &before,
        &request.receipts,
        receipt::now_secs(),
    );
    // Only what changed is written; each save keeps the larger count, so a
    // claim racing a chapter finished on another tab loses nothing.
    let now = state.settings.clock.now_secs();
    for master in receipt::changed_masters(&before, &after) {
        let done = after.chapters[master];
        // A master the guest finished gets its first review, as if it had
        // been finished signed in (ADR 031); one already scheduled stays.
        let first_review = master_done(outline, &after, master).then_some(progress::FirstReview {
            now,
            day: state.settings.review_day,
        });
        progress::save_chapters(pool, account.id, master, done, first_review).await?;
    }
    for boss in after.bosses.difference(&before.bosses) {
        progress::save_victory(pool, account.id, boss).await?;
    }
    merged.log("claim");
    // The account's live connection, if any (the seat holder, ADR 039),
    // shows the claimed progress and the islands it opened without a
    // reload. With none, the next connection reads it all at its join.
    let opened = newly_opened(outline, &before, &after);
    state.rooms.notify(account.id, Notice::Claimed { opened });
    Ok(Json(answer(merged)).into_response())
}

fn answer(merged: Merged) -> ClaimResult {
    ClaimResult {
        merged: merged.valid,
        ignored: merged.ignored(),
    }
}
