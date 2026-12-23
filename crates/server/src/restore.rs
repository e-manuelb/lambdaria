//! After a backup is restored: deleting again the accounts that were deleted
//! since it was made (M9 Task 18, ADR 048). The operator runs it as
//! `lambdaria-server replay-deletions`; the steps are in docs/deploy.md,
//! "Restoring a backup".

use std::fmt;

use sqlx::PgPool;

use crate::privacy;

/// One line of the list, as `account_deletions` has it.
struct Listed {
    account: i64,
    /// Left as text: only the database reads it.
    deleted_at: String,
}

/// What a replay did.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Replayed {
    pub listed: usize,
    /// The others were not in the database, or their number belongs to
    /// someone who came after that deletion.
    pub deleted: usize,
}

/// Why a replay stopped.
// Book ch. 9 (own error type): each variant is one thing the operator can do
// something about. None carries a number or a date of the list.
#[derive(Debug)]
pub enum ReplayError {
    /// This line is not a number, a comma and a date. Nothing was changed.
    BadLine(usize),
    /// A date is not one, or has not come yet. Nothing was changed.
    BadDate,
    /// The list could not be stored. Nothing was changed.
    NotStored,
    /// A deletion failed. The `done` lines before it are finished.
    Stopped { done: usize, listed: usize },
}

impl fmt::Display for ReplayError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ReplayError::BadLine(line) => write!(
                f,
                "line {line} of the list is not `<account number>,<date>`; nothing was changed"
            ),
            ReplayError::BadDate => f.write_str(
                "the list has a date that is not one or is in the future; nothing was changed",
            ),
            ReplayError::NotStored => {
                f.write_str("the list could not be stored; nothing was changed, run it again")
            }
            ReplayError::Stopped { done, listed } => write!(
                f,
                "stopped after {done} of {listed} listed deletions; \
                 run it again with the same list"
            ),
        }
    }
}

impl std::error::Error for ReplayError {}

/// Deletes again every account of `list`: one `<account number>,<date>` per
/// line, as docs/deploy.md reads it from `account_deletions`.
///
/// Each one goes through [`privacy::delete_listed`], the same deletion as
/// the player's own. A restored database also has its old account numbers
/// back, so a listed one may by now belong to someone new: an account made
/// after the listed date is never deleted. And before anything else the next
/// number moves past the listed ones, so none of them is given out again.
///
/// Running it twice changes nothing more.
pub async fn replay_deletions(pool: &PgPool, list: &str) -> Result<Replayed, ReplayError> {
    let listed = parse(list)?;
    store(pool, &listed).await?;
    let mut deleted = 0;
    for (done, line) in listed.iter().enumerate() {
        match privacy::delete_listed(pool, line.account, &line.deleted_at).await {
            Ok(true) => deleted += 1,
            Ok(false) => {}
            Err(_) => {
                return Err(ReplayError::Stopped {
                    done,
                    listed: listed.len(),
                });
            }
        }
    }
    Ok(Replayed {
        listed: listed.len(),
        deleted,
    })
}

/// Reads the whole list before anything is deleted, so that a wrong file
/// changes nothing.
fn parse(list: &str) -> Result<Vec<Listed>, ReplayError> {
    // Book ch. 13 (iterators): `collect` into a `Result` stops at the first
    // `Err` and returns it.
    list.lines()
        .enumerate()
        .filter(|(_, line)| !line.trim().is_empty())
        .map(|(at, line)| parse_line(line).ok_or(ReplayError::BadLine(at + 1)))
        .collect()
}

fn parse_line(line: &str) -> Option<Listed> {
    let (account, deleted_at) = line.trim().split_once(',')?;
    let account: i64 = account.parse().ok()?;
    // PostgreSQL also reads words such as `now` as dates.
    let is_date = deleted_at.starts_with(|c: char| c.is_ascii_digit());
    (account > 0 && is_date).then(|| Listed {
        account,
        deleted_at: deleted_at.to_string(),
    })
}

/// Keeps the list in this database, with its own dates, so that a second
/// restore still knows it, and moves the next account number past it.
async fn store(pool: &PgPool, listed: &[Listed]) -> Result<(), ReplayError> {
    if listed.is_empty() {
        return Ok(());
    }
    let accounts: Vec<i64> = listed.iter().map(|line| line.account).collect();
    let dates: Vec<&str> = listed.iter().map(|line| line.deleted_at.as_str()).collect();
    // The database reads the dates before it changes anything.
    let past: Result<bool, _> =
        sqlx::query_scalar("SELECT bool_and(d::timestamptz <= now()) FROM unnest($1::text[]) AS d")
            .bind(&dates)
            .fetch_one(pool)
            .await;
    match past {
        Ok(true) => {}
        Ok(false) => return Err(ReplayError::BadDate),
        // Book ch. 19 (match guards): `if` narrows the arm to the errors about
        // the value itself: SQLSTATE class 22, "data exception".
        Err(sqlx::Error::Database(error)) if error.code().is_some_and(|c| c.starts_with("22")) => {
            return Err(ReplayError::BadDate);
        }
        Err(_) => return Err(ReplayError::NotStored),
    }
    let stored = async {
        let mut tx = pool.begin().await?;
        // A number listed twice keeps its latest date.
        sqlx::query(
            "INSERT INTO account_deletions (account_id, deleted_at)
             SELECT id, max(d::timestamptz) FROM unnest($1::bigint[], $2::text[]) AS line (id, d)
             GROUP BY id ORDER BY id
             ON CONFLICT (account_id) DO UPDATE
             SET deleted_at = GREATEST(account_deletions.deleted_at, EXCLUDED.deleted_at)",
        )
        .bind(&accounts)
        .bind(&dates)
        .execute(&mut *tx)
        .await?;
        sqlx::query(
            "SELECT setval(pg_get_serial_sequence('accounts', 'id'), GREATEST(last_value, $1))
             FROM accounts_id_seq",
        )
        .bind(accounts.iter().max())
        .execute(&mut *tx)
        .await?;
        tx.commit().await
    };
    // Book ch. 17 (async blocks): `?` inside the block ends only the block,
    // so one `map_err` here covers all of its steps.
    stored
        .await
        .map_err(|_: sqlx::Error| ReplayError::NotStored)
}
