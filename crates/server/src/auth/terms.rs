//! `POST /me/terms`: accepting the terms again, after they changed (M9
//! Task 19, ADR 049).
//!
//! It is not `POST /me/profile`: that one also stores a name, a language and
//! a track. An account whose profile is not finished accepts the terms there.

use axum::Json;
use axum::extract::State;
use axum::http::HeaderMap;
use axum::response::{IntoResponse, Response};
use lambdaria_shared::account::TERMS_VERSION;
use serde::Deserialize;

use super::profile::ProfileError;
use super::routes::MeView;
use super::{Account, AuthError, signed_in};
use crate::AppState;
use crate::db;
use crate::object::Object;

/// The body of `POST /me/terms`.
#[derive(Deserialize)]
pub(crate) struct TermsForm {
    /// The version of the terms the player had on the screen.
    version: String,
}

/// `POST /me/terms {version}`: stores that the account accepted the current
/// terms, and when, and answers 200 with the same view as `GET /me`.
///
/// Refuses as `POST /me/profile` does: 401 without a session, 403 under a ban
/// or without the 16+ confirmation, and 400 `terms` for any version but
/// [`TERMS_VERSION`]. A page from before the change sends an old one, and
/// nobody accepts a text they were not shown.
///
/// Sent twice, or from two tabs, it answers the same, and the date stays the
/// one of the first.
pub(crate) async fn accept(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(Object(form)): Json<Object<TermsForm>>,
) -> Result<Response, ProfileError> {
    let account = signed_in(state.pool.as_ref(), &headers).await?;
    if form.version != TERMS_VERSION {
        return Err(ProfileError::Terms);
    }
    // The `pool` is there: `signed_in` found a session in it.
    let Some(pool) = state.pool.as_ref() else {
        return Err(AuthError::NoDatabase.into());
    };
    let account = db::limited(pool, async |tx| {
        // One statement: the version and its date are never one without the
        // other. The right side of a `SET` reads the row as it was, so the
        // `CASE` still sees the version that was accepted before.
        let saved = sqlx::query(
            "UPDATE accounts SET
                 terms_version = $2,
                 terms_accepted_at = CASE WHEN terms_version = $2
                     THEN COALESCE(terms_accepted_at, now()) ELSE now() END
             WHERE id = $1 AND age_confirmed_at IS NOT NULL",
        )
        .bind(account.id)
        .bind(TERMS_VERSION)
        .execute(&mut **tx)
        .await?;
        // Book ch. 9 (errors as values): no row is a rule that refused, not
        // a failure of the database, so it has its own error.
        if saved.rows_affected() == 0 {
            return Err(ProfileError::AgeNotConfirmed);
        }
        let account = Account::load(&mut **tx, account.id).await?;
        Ok(account.ok_or(AuthError::NotSignedIn)?)
    })
    .await?;
    tracing::info!("terms accepted");
    let owners = &state.settings.owners;
    let view = MeView::load(pool, owners, account, state.login_available()).await?;
    Ok(Json(view).into_response())
}
