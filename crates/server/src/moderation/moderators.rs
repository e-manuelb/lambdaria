//! The moderators the owner appoints (ADR 046): the list, appointing one by
//! GitHub login, and removing one by the random handle of the appointment.
//!
//! Both changes lock the account first ([`lock_accounts`]), as a ban does,
//! so a ban and an appointment of one account go one after the other, and
//! whatever a moderator is doing while they are removed is stored before the
//! removal or refused.

use lambdaria_shared::moderation::{Appointment, ModAction, ModeratorView, Role};
use sqlx::postgres::{PgExecutor, PgTransaction};

use super::history::{self, Action, secs};
use super::reports::lock_accounts;
use super::role_of;
use super::routes::{Actor, ModError};
use super::sanctions::{self, Standing};
use crate::auth::Provider;
use crate::config::Owners;
use crate::safety::Handle;

/// The longest login looked up; GitHub allows 39 characters.
const MAX_LOGIN: usize = 39;

/// Every moderator, the first appointed first.
pub(super) async fn list(db: impl PgExecutor<'_>) -> Result<Vec<ModeratorView>, sqlx::Error> {
    // The handle settles the order of two appointed at the same moment.
    let rows: Vec<(String, String, i64)> = sqlx::query_as(
        "SELECT m.handle::text, COALESCE(a.display_name, ''),
                floor(extract(epoch FROM m.created_at))::bigint
         FROM moderators m JOIN accounts a ON a.id = m.account_id
         ORDER BY m.created_at, m.handle",
    )
    .fetch_all(db)
    .await?;
    Ok(rows
        .into_iter()
        .map(|(handle, name, at)| ModeratorView {
            handle,
            name,
            appointed_at: secs(at),
        })
        .collect())
}

/// Appoints the account that `login` names, all in `tx`; without `confirm`
/// it writes nothing and only says whom the login names. The checks, the
/// locks and the refusals are the same either way.
pub(super) async fn appoint(
    tx: &mut PgTransaction<'_>,
    owners: &Owners,
    actor: Actor,
    login: &str,
    confirm: bool,
) -> Result<Appointment, ModError> {
    let login = search_form(login).ok_or(ModError::UnknownLogin)?;
    // Which account to lock depends on the login, so it is looked up once
    // without a lock, and again with one: the account may have been deleted,
    // or signed in after a rename, while this waited.
    let target = account_named(tx, &login).await?;
    lock_accounts(tx, owners, actor, [Some(target)]).await?;
    if account_named(tx, &login).await? != target {
        // The login passed from one account to another during this request.
        return Err(ModError::AmbiguousLogin);
    }

    if target == actor.account {
        return Err(ModError::OwnAccount);
    }
    // Book ch. 6 (match): each role has its own refusal, and only an account
    // without one goes on.
    match role_of(&mut **tx, owners, target).await? {
        Some(Role::Owner) => return Err(ModError::TargetIsOwner),
        Some(Role::Moderator) => return Err(ModError::AlreadyModerator),
        None => {}
    }
    if sanctions::standing(&mut **tx, target).await? == Standing::Banned {
        return Err(ModError::TargetBanned);
    }
    // Finished once is enough: a player asked to pick a track again
    // (`Account::needs_profile`) still has a name, and one who has not
    // accepted the newest terms finds the panel closed until they do (`Actor`).
    let (name, finished): (String, bool) = sqlx::query_as(
        "SELECT COALESCE(display_name, ''), profile_done_at IS NOT NULL
         FROM accounts WHERE id = $1",
    )
    .bind(target)
    .fetch_one(&mut **tx)
    .await?;
    if !finished {
        return Err(ModError::ProfileUnfinished);
    }

    if confirm {
        // The clock and not the column's default, `now()`: that is when the
        // transaction began, before it waited for the locks.
        sqlx::query(
            "INSERT INTO moderators (account_id, created_at) VALUES ($1, clock_timestamp())",
        )
        .bind(target)
        .execute(&mut **tx)
        .await?;
        record(tx, ModAction::ModeratorAdded, actor, target).await?;
    }
    Ok(Appointment {
        name,
        stored: confirm,
    })
}

/// What was typed as [`account_named`] looks it up: without the spaces
/// around it and in lower case. `None` if no login can look like this.
fn search_form(typed: &str) -> Option<String> {
    let login = typed.trim();
    // Only visible ASCII. That also keeps out the NUL character, which a
    // Rust string may hold and PostgreSQL's text may not: it would be a
    // failed query, not a login nobody has.
    let possible =
        (1..=MAX_LOGIN).contains(&login.len()) && login.bytes().all(|b| b.is_ascii_graphic());
    // Book ch. 8 (strings): a `String` is UTF-8, and `to_lowercase` follows
    // Unicode, where a letter can change its length and the Kelvin sign
    // becomes a plain `k`. GitHub logins are ASCII, so `to_ascii_lowercase`,
    // which changes only A to Z, is the whole rule, and no odd letter can
    // turn into someone's login.
    possible.then(|| login.to_ascii_lowercase())
}

/// The one account with this GitHub login, given in lower case.
///
/// A login is what GitHub said at the last sign-in, so two accounts can have
/// the same one: a player renamed theirs and someone else took it. Then this
/// is [`ModError::AmbiguousLogin`], never a guess.
async fn account_named(tx: &mut PgTransaction<'_>, login: &str) -> Result<i64, ModError> {
    // `COLLATE "C"` makes `lower` change only A to Z, as the Rust side did,
    // whatever language the database is set to.
    let accounts: Vec<i64> = sqlx::query_scalar(
        r#"SELECT DISTINCT account_id FROM auth_identities
           WHERE provider = $1 AND lower(login COLLATE "C") = $2
           LIMIT 2"#,
    )
    .bind(Provider::Github.as_str())
    .bind(login)
    .fetch_all(&mut **tx)
    .await?;
    // Book ch. 19 (slice patterns): none, exactly one, or more.
    match accounts.as_slice() {
        [] => Err(ModError::UnknownLogin),
        [account] => Ok(*account),
        _ => Err(ModError::AmbiguousLogin),
    }
}

/// Removes the moderator whose appointment has this handle, all in `tx`.
/// [`ModError::NotFound`] if there is none, or no longer.
///
/// It may be the row of an owner, the actor included, from before they were
/// one. That is not acting on an owner: their role comes from the
/// configuration, so the row gives nothing and its end takes nothing.
pub(super) async fn remove(
    tx: &mut PgTransaction<'_>,
    owners: &Owners,
    actor: Actor,
    handle: &Handle,
) -> Result<(), ModError> {
    let account: Option<i64> =
        sqlx::query_scalar("SELECT account_id FROM moderators WHERE handle = $1::uuid")
            .bind(handle.as_str())
            .fetch_optional(&mut **tx)
            .await?;
    let account = account.ok_or(ModError::NotFound)?;
    lock_accounts(tx, owners, actor, [Some(account)]).await?;
    // By the handle and not the account: whoever was removed and appointed
    // again meanwhile has another one, and stays.
    let removed = sqlx::query("DELETE FROM moderators WHERE handle = $1::uuid")
        .bind(handle.as_str())
        .execute(&mut **tx)
        .await?;
    if removed.rows_affected() == 0 {
        return Err(ModError::NotFound);
    }
    record(tx, ModAction::ModeratorRemoved, actor, account).await?;
    Ok(())
}

/// The history row of an appointment or a removal: no report led to it.
async fn record(
    tx: &mut PgTransaction<'_>,
    kind: ModAction,
    actor: Actor,
    target: i64,
) -> Result<(), sqlx::Error> {
    let action = Action {
        kind,
        actor: actor.account,
        target: Some(target),
        report: None,
        sanction: None,
    };
    history::record(tx, action).await
}
