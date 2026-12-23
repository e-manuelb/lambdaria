//! The ban mark (M9 Task 17, ADR 048): what keeps a ban when the banned
//! account is deleted.
//!
//! The deletion takes the account and its identity, so without this a new
//! sign-in with the same GitHub user would start clean. [`leave`] writes a
//! mark on the ban that stays, `sanctions.ban_mark`, and [`is_marked`] looks
//! it up before a new account is made.
//!
//! The mark is an HMAC-SHA256 of the provider and the user's id there, under
//! a key of its own. GitHub's ids are public and few enough to try them all,
//! so a plain hash would give the id away; without the key, this does not.
//! It is still personal data: no route, log line or export carries it.
//!
//! A mark counts only while its ban is active. A lift erases it at once
//! (`sanctions::lift`). The mark of a ban that ended stays until the next run
//! of `retention.rs`, but nothing finds it.

use std::fmt;
use std::time::Duration;

use sqlx::{AssertSqlSafe, PgConnection};

use super::sanctions::ACTIVE_SQL;
use crate::auth::Provider;
use crate::receipt::{self, KEY_LEN, KeyError, KeySource};
use crate::retention::limit_statements;

/// The row of `server_keys` with the marks' key. Not the receipts' one: each
/// key has one use, and changing one leaves the other alone.
const KEY_NAME: &str = "ban_marks";

/// What the marked text starts with, so a new format can change it.
const DOMAIN: &str = "lambdaria-ban-mark-v1";

/// How long [`is_marked`] may take. It reads a few rows, so only a lock or a
/// database in trouble ever makes it last.
const LOOKUP_LIMIT: Duration = Duration::from_secs(3);

/// The server's key for the marks.
struct BanMarkKey([u8; KEY_LEN]);

// By hand, as for `ReceiptKey`: a derived one would print the bytes.
impl fmt::Debug for BanMarkKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BanMarkKey(..)")
    }
}

// Book ch. 10 (traits): the second type to meet `KeySource`. `mark` asks
// only for "some bytes to key the MAC with", so its tests use a fixed key.
impl KeySource for BanMarkKey {
    fn mac_key(&self) -> &[u8] {
        &self.0
    }
}

/// The mark of the user `user_id` of `provider` (its name in the database).
///
/// One field per line, and the id last: a provider's name has no line break,
/// so two different users never give the same text.
fn mark(key: &impl KeySource, provider: &str, user_id: &str) -> Vec<u8> {
    let text = format!("{DOMAIN}\n{provider}\n{user_id}");
    receipt::hmac_sha256(key.mac_key(), text.as_bytes())
}

/// Marks every active ban of `account`, which is about to be deleted. Does
/// nothing without one.
///
/// Call it in the deletion's transaction, with the account and its reports
/// locked (the order of `moderation::reports`). A new ban locks the account
/// first, so it is either committed and seen here, or finds no account.
pub(crate) async fn leave(conn: &mut PgConnection, account: i64) -> Result<(), KeyError> {
    // The first identity, which every account has (`Account::load`).
    // Only a constant is put into the text; the account is bound.
    let sql = format!(
        "SELECT provider, provider_user_id FROM auth_identities
         WHERE account_id = $1 AND EXISTS (
             SELECT 1 FROM sanctions
             WHERE account_id = $1 AND kind = 'ban' AND {ACTIVE_SQL}
         )
         ORDER BY id LIMIT 1"
    );
    let banned: Option<(String, String)> = sqlx::query_as(AssertSqlSafe(sql))
        .bind(account)
        .fetch_optional(&mut *conn)
        .await?;
    // Book ch. 6 (let else): goes on only with a value.
    let Some((provider, user_id)) = banned else {
        return Ok(());
    };
    // Made on first use, in this transaction: the key is stored with the
    // first mark made with it, or not at all.
    let key = BanMarkKey(receipt::load_or_create_key(conn, KEY_NAME).await?);
    // All of them, so lifting one of two leaves the other in force. A lift
    // may be ending one right now: the `UPDATE` waits for it, then checks
    // the condition again.
    let sql = format!(
        "UPDATE sanctions SET ban_mark = $2
         WHERE account_id = $1 AND kind = 'ban' AND {ACTIVE_SQL}"
    );
    sqlx::query(AssertSqlSafe(sql))
        .bind(account)
        .bind(mark(&key, &provider, &user_id))
        .execute(&mut *conn)
        .await?;
    Ok(())
}

/// Whether an active ban has the mark of this user. Call it in a
/// transaction: PostgreSQL gets the time limit too, only for this lookup, so
/// that a query nobody waits for any more does not keep its connection.
///
/// On an error the caller must refuse the sign-in: "could not check" is not
/// "not banned".
// Book ch. 9 (Result): the two cannot be mixed up here, since the caller
// gets no `bool` out of an `Err`, and `?` ends the sign-in with it.
pub(crate) async fn is_marked(
    conn: &mut PgConnection,
    provider: Provider,
    user_id: &str,
) -> Result<bool, KeyError> {
    in_time(async {
        limit_statements(conn, LOOKUP_LIMIT).await?;
        let marked = look_up(conn, provider, user_id).await?;
        sqlx::query("SET LOCAL statement_timeout TO DEFAULT")
            .execute(&mut *conn)
            .await?;
        Ok(marked)
    })
    .await
}

/// Runs `lookup` for [`LOOKUP_LIMIT`] at most. This is the limit that still
/// holds when the database does not answer at all.
async fn in_time(lookup: impl Future<Output = Result<bool, KeyError>>) -> Result<bool, KeyError> {
    // Book ch. 17 (futures): `timeout` drops the lookup when the time is up,
    // and gives an `Err` of its own around the lookup's `Result`.
    tokio::time::timeout(LOOKUP_LIMIT, lookup)
        .await
        .unwrap_or(Err(KeyError::TimedOut))
}

async fn look_up(
    conn: &mut PgConnection,
    provider: Provider,
    user_id: &str,
) -> Result<bool, KeyError> {
    let sql = format!(
        "SELECT ban_mark FROM sanctions
         WHERE ban_mark IS NOT NULL AND kind = 'ban' AND {ACTIVE_SQL}"
    );
    let marks: Vec<Vec<u8>> = sqlx::query_scalar(AssertSqlSafe(sql))
        .fetch_all(&mut *conn)
        .await?;
    if marks.is_empty() {
        return Ok(false);
    }
    // The marks are read before the key. The key is stored with the first
    // mark, so with a mark in hand a missing key was lost, and nobody can
    // tell whose the marks are.
    let Some(key) = receipt::load_key(conn, KEY_NAME).await? else {
        return Err(KeyError::Missing);
    };
    Ok(marks.contains(&mark(&BanMarkKey(key), provider.as_str(), user_id)))
}

// Book ch. 11 (unit tests): private functions are tested here, next to them.
#[cfg(test)]
mod tests {
    use super::*;

    const KEY: BanMarkKey = BanMarkKey([7; KEY_LEN]);

    #[test]
    fn provider_and_id_are_kept_apart() {
        assert_ne!(mark(&KEY, "github", "12"), mark(&KEY, "github1", "2"));
        assert_ne!(mark(&KEY, "github", "1"), mark(&KEY, "other", "1"));
        assert_eq!(mark(&KEY, "github", "1"), mark(&KEY, "github", "1"));
    }

    #[test]
    fn another_key_gives_another_mark() {
        let other = BanMarkKey([8; KEY_LEN]);
        assert_ne!(mark(&KEY, "github", "1"), mark(&other, "github", "1"));
    }

    #[tokio::test]
    async fn a_lookup_without_an_answer_is_an_error() {
        // `pending` never finishes, like a database that went silent.
        let silent = in_time(std::future::pending());
        let result = tokio::time::timeout(LOOKUP_LIMIT * 3, silent).await;
        assert!(matches!(result, Ok(Err(KeyError::TimedOut))));
    }

    #[test]
    fn debug_shows_no_byte_of_the_key() {
        assert_eq!(format!("{KEY:?}"), "BanMarkKey(..)");
    }
}
