//! `POST /me/name`: a new display name, for the player whose name a
//! moderator reset (M9 Task 15).
//!
//! It is not `POST /me/profile`: that one also stores a language, a track and
//! an accepted version of the terms, and this form shows none of them.

use axum::Json;
use axum::extract::State;
use axum::http::HeaderMap;
use axum::response::{IntoResponse, Response};
use lambdaria_shared::account::{DisplayName, NameError};
use serde::Deserialize;

use super::profile::ProfileError;
use super::routes::MeView;
use super::{Account, AuthError, signed_in};
use crate::AppState;
use crate::db;
use crate::filter;
use crate::object::Object;

/// The body of `POST /me/name`.
#[derive(Deserialize)]
pub(crate) struct NameForm {
    name: String,
}

/// `POST /me/name {name}`: stores the name, forgets the reset and answers 200
/// with the same view as `GET /me`.
///
/// Refuses as `POST /me/profile` does: 401 without a session, 403 under a ban
/// or without the 16+ confirmation, and 400 with the reason for a name that
/// breaks a rule. Nothing changes then, and the reset stays.
///
/// The account does not have the old name, so it cannot be refused here: a
/// player who types it again is reported again.
///
/// It does not ask whether a reset is pending: a name sent twice, or from two
/// tabs, is stored as sent, and the later one holds. It gives no right that
/// `POST /me/profile` does not.
pub(crate) async fn save(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(Object(form)): Json<Object<NameForm>>,
) -> Result<Response, ProfileError> {
    let account = signed_in(state.pool.as_ref(), &headers).await?;
    // Book ch. 9 (`?`): a `NameError` becomes a `ProfileError` through the
    // `From` impl of `profile.rs`.
    let name = checked(&form.name)?;
    // The `pool` is there: `signed_in` found a session in it.
    let Some(pool) = state.pool.as_ref() else {
        return Err(AuthError::NoDatabase.into());
    };
    let account = db::limited(pool, async |tx| {
        // One statement, so the row's lock puts it before or after a reset,
        // never in the middle: the later of the two is what holds.
        let saved = sqlx::query(
            "UPDATE accounts SET
                 display_name = $2, name_reset_at = NULL, name_reset_message = NULL
             WHERE id = $1 AND age_confirmed_at IS NOT NULL",
        )
        .bind(account.id)
        .bind(name.as_str())
        .execute(&mut **tx)
        .await?;
        if saved.rows_affected() == 0 {
            return Err(ProfileError::AgeNotConfirmed);
        }
        let account = Account::load(&mut **tx, account.id).await?;
        Ok(account.ok_or(AuthError::NotSignedIn)?)
    })
    .await?;
    tracing::info!("name saved after a reset");
    let owners = &state.settings.owners;
    let view = MeView::load(pool, owners, account, state.login_available()).await?;
    Ok(Json(view).into_response())
}

/// `raw` as a display name, by the rules of the profile: first the word
/// filter, on the text as sent, then the format.
fn checked(raw: &str) -> Result<DisplayName, NameError> {
    if filter::has_filtered_word(raw) {
        return Err(NameError::Filtered);
    }
    DisplayName::parse(raw)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What a reset gives (`guest::name`) is a name the player could have
    /// saved, so nothing that reads a name meets one it does not expect.
    #[test]
    fn a_neutral_name_passes_the_rules_of_the_profile() {
        for _ in 0..1_000 {
            let name = crate::guest::name();
            let parsed = checked(&name).map(|parsed| parsed.as_str().to_string());
            assert_eq!(parsed, Ok(name));
        }
    }
}
