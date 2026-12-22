//! Moderation in the database (M9 Task 4): who may moderate, and the
//! sanctions in [`sanctions`].
//!
//! The chat enforces sanctions (M9 Task 5): `chat::store` refuses a message
//! from an account under one, and `ws.rs` tells the player. The ban at
//! sign-in and the panel, whose routes will give sanctions, come in later
//! tasks of the M9 plan. The rules both sides share are in
//! `lambdaria_shared::moderation`.
//!
//! The database answers as it is now, each time: a role is never kept in
//! memory, so a removed moderator has none from the next question on.

pub mod sanctions;

use lambdaria_shared::moderation::Role;
use sqlx::postgres::PgExecutor;

use crate::auth::provider::Provider;
use crate::config::Owners;

/// What `account` may do in moderation, or `None` for a player: the owner
/// if its GitHub id is in `owners`, else a moderator if it is in
/// `moderators`.
///
/// On an error the caller must treat the account as a player.
// Book ch. 10 (generics and trait bounds): `impl PgExecutor` takes the pool
// or an open transaction, whichever the caller has. An executor is used up
// by its query, which is why one query answers both questions.
pub async fn role_of(
    db: impl PgExecutor<'_>,
    owners: &Owners,
    account: i64,
) -> Result<Option<Role>, sqlx::Error> {
    let (owner, moderator): (bool, bool) = sqlx::query_as(
        "SELECT EXISTS (SELECT 1 FROM auth_identities
                        WHERE account_id = $1 AND provider = $2
                          AND provider_user_id = ANY($3)),
                EXISTS (SELECT 1 FROM moderators WHERE account_id = $1)",
    )
    .bind(account)
    .bind(Provider::Github.as_str())
    .bind(owners.provider_user_ids())
    .fetch_one(db)
    .await?;
    // Book ch. 6 (matching a tuple): the first arm wins, so an owner who is
    // also in `moderators` is the owner.
    Ok(match (owner, moderator) {
        (true, _) => Some(Role::Owner),
        (false, true) => Some(Role::Moderator),
        (false, false) => None,
    })
}
