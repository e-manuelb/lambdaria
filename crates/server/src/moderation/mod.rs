//! Moderation: who may moderate, the sanctions ([`sanctions`]) and the
//! panel's routes (`routes`), with the reports, the history, the list of
//! moderators (`moderators`) and the appeals (`appeals`) they read and
//! change. `appeals` also has what a player reads about their own reports,
//! `ban_mark` keeps a ban when its account is deleted, and `holding` keeps a
//! serious report, encrypted (`seal`), until the owner releases it. `hiding`
//! takes a reported message out of the chat.
//! `questions` is about reports of the content, not of players.
//!
//! The panel gives and lifts sanctions; the rest of the server enforces
//! them. The chat refuses a message from an account under one
//! (`chat::store`), `auth` lets a banned account reach only a few routes,
//! and `ws.rs` tells an open connection or ends it. The rules both sides
//! share are in `lambdaria_shared::moderation`.
//!
//! The database answers as it is now, each time: a role is never kept in
//! memory, so a removed moderator has none from the next question on.

pub(crate) mod appeals;
pub(crate) mod ban_mark;
mod hiding;
mod history;
mod holding;
mod moderators;
pub(crate) mod questions;
mod reports;
pub(crate) mod routes;
pub mod sanctions;
pub(crate) mod seal;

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
