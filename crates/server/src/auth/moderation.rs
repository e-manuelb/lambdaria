//! The player's side of moderation (M9 Task 13): `POST /me/appeal`,
//! `GET /me/reports` and `POST /me/reports/seen`. The queries are in
//! `moderation::appeals`.
//!
//! The refusals are the panel's ([`ModError`]): a reason the client can
//! show, and only fixed texts in the log. No answer says who decided.

use axum::Json;
use axum::body::Bytes;
use axum::extract::State;
use axum::extract::rejection::BytesRejection;
use axum::http::{HeaderMap, StatusCode, header};
use axum::response::{IntoResponse, Response};
use lambdaria_shared::moderation::{AppealRequest, MAX_OWN_REPORTS, SeenRequest};

use super::routes::from_other_origin;
use super::{AuthError, signed_in, signed_in_even_banned};
use crate::AppState;
use crate::moderation::appeals;
use crate::moderation::routes::ModError;

/// `POST /me/appeal`: an [`AppealRequest`]. 204 when it is stored. A banned
/// player may send one: it is the ban they appeal.
// Book ch. 9 (`?` and `From`): the session, the body and the database fail
// with three different errors, and each becomes a `ModError` on its way out.
pub(super) async fn appeal(
    State(state): State<AppState>,
    headers: HeaderMap,
    body: Result<Bytes, BytesRejection>,
) -> Result<StatusCode, ModError> {
    let account = signed_in_even_banned(state.pool.as_ref(), &headers).await?;
    // A signed-in account always comes with a pool.
    let pool = state.pool.as_ref().ok_or(AuthError::NotSignedIn)?;
    let body = body.map_err(|_| ModError::BadRequest)?;
    // The text is checked here too: `AppealText` has no other way in.
    let request: AppealRequest = serde_json::from_slice(&body).map_err(|_| ModError::BadRequest)?;
    let mut tx = pool.begin().await?;
    appeals::appeal(&mut tx, account.id, &request).await?;
    tx.commit().await?;
    tracing::info!("an appeal was sent");
    Ok(StatusCode::NO_CONTENT)
}

/// `GET /me/reports`: the reports the signed-in account made, as `OwnReport`s,
/// newest first.
///
/// A `GET` with personal data, so, like `/me/blocks`, it checks the origin
/// itself.
pub(super) async fn reports(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Response, ModError> {
    if from_other_origin(&headers, state.settings.client_origin.as_deref()) {
        return Err(ModError::OtherOrigin);
    }
    let account = signed_in(state.pool.as_ref(), &headers).await?;
    let pool = state.pool.as_ref().ok_or(AuthError::NotSignedIn)?;
    let reports = appeals::own_reports(pool, account.id).await?;
    Ok((
        // Personal data: no cache keeps a copy.
        [(header::CACHE_CONTROL, "no-store")],
        Json(reports),
    )
        .into_response())
}

/// `POST /me/reports/seen`: a [`SeenRequest`] with the reports whose outcome
/// the screen showed. Always 204 for a body that reads: an id that is not
/// the account's own is not told apart from one that is.
pub(super) async fn reports_seen(
    State(state): State<AppState>,
    headers: HeaderMap,
    body: Result<Bytes, BytesRejection>,
) -> Result<StatusCode, ModError> {
    let account = signed_in(state.pool.as_ref(), &headers).await?;
    let pool = state.pool.as_ref().ok_or(AuthError::NotSignedIn)?;
    let body = body.map_err(|_| ModError::BadRequest)?;
    let SeenRequest { ids } = serde_json::from_slice(&body).map_err(|_| ModError::BadRequest)?;
    if ids.len() > MAX_OWN_REPORTS {
        return Err(ModError::BadRequest);
    }
    appeals::seen(pool, account.id, &ids).await?;
    Ok(StatusCode::NO_CONTENT)
}
