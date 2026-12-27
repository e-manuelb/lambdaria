//! `POST /me/profile`: the first-login profile (M2 Task 8). The player
//! picks a display name, a language and a track, and accepts the terms;
//! the server checks each rule again and gives the account a random look,
//! once. A sail to a language track's island changes the track later
//! (M4 Task 8, [`set_track`]).

use axum::Json;
use axum::extract::State;
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use lambdaria_shared::account::{DisplayName, NameError, TERMS_VERSION, Track};
use lambdaria_shared::content::Track as ContentTrack;
use lambdaria_shared::protocol::Lang;
use serde::{Deserialize, Serialize};
use sqlx::PgPool;

use super::{AuthError, look, signed_in};
use crate::AppState;
use crate::db;
use crate::filter;
use crate::guest;
use crate::object::Object;

/// The body of `POST /me/profile`. Every field is plain text, so an unknown
/// language or track is refused by the handler with its reason, not by a
/// parse error.
#[derive(Debug, Deserialize)]
pub(crate) struct ProfileForm {
    name: String,
    lang: String,
    track: String,
    /// The terms version the player accepted: must be [`TERMS_VERSION`].
    accept_terms: String,
    /// The look chosen on the screen (ADR 060). Left out, the server draws
    /// one. Kept as plain JSON so a bad one is refused with its reason.
    look: Option<serde_json::Value>,
}

/// Why a profile was refused.
// Book ch. 9 (own error type): each rule that can fail is one variant.
// The `From` impls below let the handler use `?` on a name check or on the
// session lookup, and `IntoResponse` turns each variant into its status.
#[derive(Debug)]
pub(crate) enum ProfileError {
    /// No session, or the database failed (see [`AuthError`]).
    Auth(AuthError),
    /// The 16+ confirmation is not recorded on the account: 403.
    AgeNotConfirmed,
    /// Not the current terms version: 400.
    Terms,
    /// The name breaks a rule: 400 with the rule's reason.
    Name(NameError),
    /// Not `pt` or `en`: 400.
    Lang,
    /// Not a look, or an index past its count: 400.
    Look,
    /// Not a known track id: 400.
    Track,
}

impl From<AuthError> for ProfileError {
    fn from(error: AuthError) -> Self {
        ProfileError::Auth(error)
    }
}

impl From<NameError> for ProfileError {
    fn from(error: NameError) -> Self {
        ProfileError::Name(error)
    }
}

impl From<sqlx::Error> for ProfileError {
    fn from(error: sqlx::Error) -> Self {
        ProfileError::Auth(AuthError::Database(error))
    }
}

/// The body of a refusal: a stable code the client maps to a Fluent key.
#[derive(Debug, Serialize)]
pub(super) struct Refusal {
    pub(super) reason: &'static str,
}

impl IntoResponse for ProfileError {
    fn into_response(self) -> Response {
        let (status, reason) = match self {
            ProfileError::Auth(error) => return error.into_response(),
            ProfileError::AgeNotConfirmed => (StatusCode::FORBIDDEN, "age"),
            ProfileError::Terms => (StatusCode::BAD_REQUEST, "terms"),
            ProfileError::Name(error) => (StatusCode::BAD_REQUEST, error.reason()),
            ProfileError::Lang => (StatusCode::BAD_REQUEST, "lang"),
            ProfileError::Look => (StatusCode::BAD_REQUEST, "look"),
            ProfileError::Track => (StatusCode::BAD_REQUEST, "track"),
        };
        // Logs carry the reason only, never the name that was sent.
        tracing::info!(reason, "profile refused");
        (status, Json(Refusal { reason })).into_response()
    }
}

/// `POST /me/profile {name, lang, track, accept_terms, look?}`: finishes the
/// first-login profile and answers 200 with the same view as `GET /me`.
///
/// Refuses with 401 without a session, 403 without the 16+ confirmation
/// and 400 (with `{"reason": ..}`) for an old terms version, a name that
/// breaks a rule, an unknown language or track, or a `look` out of range.
/// Sending it again replaces the name, language and track, but keeps the
/// look: after the first profile, only `POST /me/look` changes it.
pub(crate) async fn save(
    State(state): State<AppState>,
    headers: HeaderMap,
    // Refused by axum, before the session is read: 400 for what is not JSON,
    // 422 for JSON that is no such object.
    Json(Object(form)): Json<Object<ProfileForm>>,
) -> Result<Response, ProfileError> {
    let account = signed_in(state.pool.as_ref(), &headers).await?;
    // Every check runs before anything is written. Book ch. 9 (`?`):
    // `DisplayName::parse` returns `Result<_, NameError>`, and `?` turns a
    // `NameError` into a `ProfileError` through the `From` impl above.
    if form.accept_terms != TERMS_VERSION {
        return Err(ProfileError::Terms);
    }
    // The filter looks at the name as sent, before the format rules: a
    // filtered word with an accent typed as its own combining mark would
    // otherwise be refused only as an invalid character.
    if filter::has_filtered_word(&form.name) {
        return Err(NameError::Filtered.into());
    }
    let name = DisplayName::parse(&form.name)?;
    let lang = Lang::from_tag(&form.lang).ok_or(ProfileError::Lang)?;
    let track = Track::from_id(&form.track).ok_or(ProfileError::Track)?;
    // Book ch. 6 (`Option`): `match` keeps "no look sent" apart from "a look
    // that does not hold", which `and_then` would merge.
    let chosen = match form.look {
        Some(value) => Some(look::parse(value).ok_or(ProfileError::Look)?),
        None => None,
    };

    // The `pool` is there: `signed_in` found a session in it.
    let Some(pool) = state.pool.as_ref() else {
        return Err(AuthError::NoDatabase.into());
    };
    // The chosen look, or a random one, kept from the first profile on:
    // `COALESCE` writes it only while `look` is still NULL. The 16+ check
    // is part of the same statement, so no row means it is not recorded.
    let look = chosen.unwrap_or_else(guest::look);
    let look = serde_json::to_string(&look).expect("a Look always serializes");
    let save = sqlx::query(
        "UPDATE accounts SET
             display_name = $2, lang = $3, track = $4,
             look = COALESCE(look, $5::jsonb),
             terms_version = $6, terms_accepted_at = now(),
             profile_done_at = COALESCE(profile_done_at, now()),
             name_reset_at = NULL, name_reset_message = NULL
         WHERE id = $1 AND age_confirmed_at IS NOT NULL",
    )
    .bind(account.id)
    .bind(name.as_str())
    .bind(lang.tag())
    .bind(track.id())
    .bind(look)
    .bind(TERMS_VERSION);
    // The write and the read after it share one transaction and its time
    // limit: when the read fails, the profile is not stored either. Book
    // ch. 9 (`?`): each `?` ends the closure, and `limited` rolls back.
    let account = db::limited(pool, async |tx| {
        if save.execute(&mut **tx).await?.rows_affected() == 0 {
            return Err(ProfileError::AgeNotConfirmed);
        }
        // Answer with the account as it is now, as `GET /me` would.
        let account = super::Account::load(&mut **tx, account.id).await?;
        Ok(account.ok_or(AuthError::NotSignedIn)?)
    })
    .await?;
    tracing::info!("profile saved");
    let owners = &state.settings.owners;
    let view = super::routes::MeView::load(pool, owners, account, state.login_available()).await?;
    Ok(Json(view).into_response())
}

/// Stores `track` as the account's track, in the column the profile
/// writes and `/me` reads (M2): what an accepted sail to a language
/// track's island does (M4 Task 8). The caller passes a language track,
/// from `world::track_set_by`, which never gives the core. It has the time
/// limit of [`db::limited`], as the connection's loop waits for it.
pub(crate) async fn set_track(
    pool: &PgPool,
    account: i64,
    track: ContentTrack,
) -> Result<(), sqlx::Error> {
    db::limited(pool, async |tx| {
        sqlx::query("UPDATE accounts SET track = $2 WHERE id = $1")
            .bind(account)
            .bind(track.id())
            .execute(&mut **tx)
            .await?;
        Ok(())
    })
    .await
}
