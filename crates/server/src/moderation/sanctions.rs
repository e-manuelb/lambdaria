//! Sanctions: which ones are active on an account, giving one and lifting
//! one (M9 Task 4).
//!
//! At most one sanction of each kind is active per account. A replacement
//! shows as the old row's `lifted_at` plus the new `sanctioned` row in the
//! history: there is no `lifted` row for it, since nobody lifted it.

use std::fmt;
use std::time::Duration;

use lambdaria_shared::moderation::{
    ModAction, ModMessage, OwnSanction, ReportCategory, Role, SanctionKind, SanctionLength,
};
use sqlx::postgres::{PgExecutor, PgTransaction};

/// The sanctions an account is under right now.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ActiveSanctions {
    /// When the chat mute ends, in unix seconds.
    pub muted_until: Option<u64>,
    /// The ban, as the banned player reads it.
    pub ban: Option<OwnSanction>,
}

/// The sanctions of `account` that were not lifted and have not ended, by
/// the database's clock. End times are rounded up to the second, so none is
/// over before the time shown.
pub async fn active(db: impl PgExecutor<'_>, account: i64) -> Result<ActiveSanctions, sqlx::Error> {
    let rows: Vec<(String, String, String, i64)> = sqlx::query_as(
        "SELECT kind, rule, message, ceil(extract(epoch FROM ends_at))::bigint
         FROM sanctions
         WHERE account_id = $1 AND lifted_at IS NULL AND ends_at > now()
         ORDER BY ends_at",
    )
    .bind(account)
    .fetch_all(db)
    .await?;
    let mut active = ActiveSanctions::default();
    for (kind, rule, message, ends_at) in rows {
        // In the future, so never negative.
        let ends_at = ends_at.unsigned_abs();
        match SanctionKind::from_id(&kind) {
            Some(SanctionKind::ChatMute) => active.muted_until = Some(ends_at),
            Some(SanctionKind::Ban) => {
                active.ban = Some(OwnSanction {
                    kind: SanctionKind::Ban,
                    // A rule from a newer server, after a rollback: the ban
                    // must still hold, so it reads as `Other`, not an error.
                    rule: ReportCategory::from_id(&rule).unwrap_or(ReportCategory::Other),
                    message,
                    ends_at,
                });
            }
            // A kind from a newer server, which this one cannot enforce.
            None => {}
        }
    }
    Ok(active)
}

/// The SQL condition for "this account may write in the chat": no chat mute
/// and no ban is active on it, with "active" as in [`active`]. `$1` must be
/// the account's id in the query that uses it.
///
/// `chat::store` puts it in the `WHERE` of its insert, so the check and the
/// write are one statement. Whatever a connection believes, a message from a
/// sanctioned account is not stored.
pub const MAY_WRITE_SQL: &str = "NOT EXISTS (
    SELECT 1 FROM sanctions
    WHERE account_id = $1 AND kind IN ('chat_mute', 'ban')
      AND lifted_at IS NULL AND ends_at > now()
)";

/// What keeps an account from writing in the chat.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ChatHold {
    /// When it ends (unix seconds), rounded up, so the player is never shown
    /// a time before the real one.
    pub until: u64,
    /// How long that is from now, not rounded: for a timer.
    pub left: Duration,
}

/// Whether a sanction keeps `account` from writing in the chat, and until
/// when: `None` exactly when [`MAY_WRITE_SQL`] holds.
///
/// A ban counts too, so under a ban and a mute this is the later of the two
/// ends: the moment the account may really write again.
// Book ch. 6 (Option): "no sanction" is `None`, not a time in the past that
// every caller would have to compare with the clock.
pub async fn chat_state(
    db: impl PgExecutor<'_>,
    account: i64,
) -> Result<Option<ChatHold>, sqlx::Error> {
    // Both numbers from the database clock, so the server's clock does not
    // need to agree with it.
    let row: Option<(i64, f64)> = sqlx::query_as(
        "SELECT ceil(extract(epoch FROM ends_at))::bigint,
                extract(epoch FROM ends_at - now())::float8
         FROM sanctions
         WHERE account_id = $1 AND kind IN ('chat_mute', 'ban')
           AND lifted_at IS NULL AND ends_at > now()
         ORDER BY ends_at DESC LIMIT 1",
    )
    .bind(account)
    .fetch_optional(db)
    .await?;
    // Both are positive: the end is in the future.
    Ok(row.map(|(until, left)| ChatHold {
        until: until.unsigned_abs(),
        left: Duration::from_secs_f64(left),
    }))
}

/// A sanction to give.
// Book ch. 5 (structs): named fields keep the two account ids apart, which
// two `i64` arguments in a row would not.
#[derive(Debug, Clone)]
pub struct NewSanction {
    /// The account to sanction.
    pub target: i64,
    /// The report that led to it, if any.
    pub report: Option<i64>,
    pub kind: SanctionKind,
    pub rule: ReportCategory,
    pub message: ModMessage,
    pub length: SanctionLength,
    /// The account that gives it.
    pub actor: i64,
    pub actor_role: Role,
}

/// Why a sanction was not given.
// Book ch. 9 (own error type): the first two are answers a moderator can
// act on, apart from a database that failed.
#[derive(Debug)]
pub enum SanctionError {
    /// The account does not exist (any more).
    AccountGone,
    /// Someone else's sanction of this kind is active and ends later; only
    /// the owner may replace it.
    LongerActive,
    /// The database failed.
    Db(sqlx::Error),
}

// Book ch. 9 (`?` and `From`): `?` turns a `sqlx::Error` into a
// `SanctionError::Db` on its way out of `apply`.
impl From<sqlx::Error> for SanctionError {
    fn from(error: sqlx::Error) -> Self {
        SanctionError::Db(error)
    }
}

// Fixed texts only: a database error can quote a row's values, and logs
// never carry an id or a moderator's message.
impl fmt::Display for SanctionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SanctionError::AccountGone => write!(f, "the account no longer exists"),
            SanctionError::LongerActive => write!(f, "a longer sanction is already active"),
            SanctionError::Db(_) => write!(f, "a sanction query failed"),
        }
    }
}

impl std::error::Error for SanctionError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            SanctionError::Db(error) => Some(error),
            _ => None,
        }
    }
}

/// Gives a sanction, replacing the active one of the same kind, and writes
/// its `sanctioned` row in the history. Returns the new sanction's id.
///
/// A moderator cannot replace a sanction that someone else gave and that
/// ends strictly later than the new one would: that is
/// [`SanctionError::LongerActive`], and no row changes. The owner replaces
/// any.
///
/// This is only the store. **Not checked here**, and up to the caller (the
/// panel's decision route, M9 Task 7): that the actor has the role it
/// claims, that `may_sanction` allows the length, and that the target is
/// not the actor, the owner or, for a moderator, another moderator.
///
/// Nothing is stored until the caller commits. The transaction must have
/// PostgreSQL's default isolation (`READ COMMITTED`), so that after waiting
/// for another sanction it sees what that one wrote.
// It takes a transaction, not any executor: outside one, the lock below
// would be released as soon as its own query ended.
pub async fn apply(tx: &mut PgTransaction<'_>, new: &NewSanction) -> Result<i64, SanctionError> {
    // Sanctions of one account, and its deletion, go one at a time from
    // here to the commit. `NO KEY`: a plain `FOR UPDATE` would also hold up
    // every insert whose foreign key names the account, such as its chat
    // messages.
    // Book ch. 17 (async): waiting for the lock is one more `.await`; other
    // tasks go on meanwhile.
    let locked: Option<(i64,)> =
        sqlx::query_as("SELECT id FROM accounts WHERE id = $1 FOR NO KEY UPDATE")
            .bind(new.target)
            .fetch_optional(&mut **tx)
            .await?;
    if locked.is_none() {
        return Err(SanctionError::AccountGone);
    }

    // `now()` stands still at the start of the transaction, which may be
    // before the lock was free: this sanction would start before the one it
    // replaces. So the clock is read once, after the lock. Both times stay
    // text on this side: they only go back to the database.
    let (now, ends_at): (String, String) = sqlx::query_as(
        "SELECT t::text, (t + make_interval(secs => $1))::text FROM clock_timestamp() AS t",
    )
    // Whole seconds up to a year: exact in an `f64`.
    .bind(new.length.as_secs() as f64)
    .fetch_one(&mut **tx)
    .await?;

    if new.actor_role != Role::Owner {
        // Who gave a sanction is in the history. A giver whose account was
        // deleted is NULL there, which `IS DISTINCT FROM` counts as someone
        // else, where `<>` would answer neither yes nor no.
        let (longer,): (bool,) = sqlx::query_as(
            "SELECT EXISTS (
                 SELECT 1 FROM sanctions
                 WHERE account_id = $1 AND kind = $2 AND lifted_at IS NULL
                   AND ends_at > $3::timestamptz AND ends_at > $4::timestamptz
                   AND (SELECT actor_id FROM mod_actions
                        WHERE sanction_id = sanctions.id AND kind = $5)
                       IS DISTINCT FROM $6
             )",
        )
        .bind(new.target)
        .bind(new.kind.id())
        .bind(&now)
        .bind(&ends_at)
        .bind(ModAction::Sanctioned.id())
        .bind(new.actor)
        .fetch_one(&mut **tx)
        .await?;
        if longer {
            return Err(SanctionError::LongerActive);
        }
    }

    sqlx::query(
        "UPDATE sanctions SET lifted_at = $3::timestamptz
         WHERE account_id = $1 AND kind = $2 AND lifted_at IS NULL
           AND ends_at > $3::timestamptz",
    )
    .bind(new.target)
    .bind(new.kind.id())
    .bind(&now)
    .execute(&mut **tx)
    .await?;
    let (id,): (i64,) = sqlx::query_as(
        "INSERT INTO sanctions (account_id, report_id, kind, rule, message, starts_at, ends_at)
         VALUES ($1, $2, $3, $4, $5, $6::timestamptz, $7::timestamptz)
         RETURNING id",
    )
    .bind(new.target)
    .bind(new.report)
    .bind(new.kind.id())
    .bind(new.rule.id())
    .bind(new.message.as_str())
    .bind(&now)
    .bind(&ends_at)
    .fetch_one(&mut **tx)
    .await?;
    sqlx::query(
        "INSERT INTO mod_actions (actor_id, target_id, report_id, sanction_id, kind, created_at)
         VALUES ($1, $2, $3, $4, $5, $6::timestamptz)",
    )
    .bind(new.actor)
    .bind(new.target)
    .bind(new.report)
    .bind(id)
    .bind(ModAction::Sanctioned.id())
    .bind(&now)
    .execute(&mut **tx)
    .await?;
    Ok(id)
}

/// Ends sanction `id` now, if it is still active, and returns whether it
/// did: `false` when it was already lifted or replaced, has ended, or does
/// not exist.
///
/// It writes no history: the caller adds the `lifted` row, in the same
/// transaction, and checks who may lift it (M9 Task 7).
pub async fn lift(tx: &mut PgTransaction<'_>, id: i64) -> Result<bool, sqlx::Error> {
    // `clock_timestamp()`, as in `apply`: `now()` could be before the
    // sanction's own start, if it was given after this transaction began.
    let lifted = sqlx::query(
        "UPDATE sanctions SET lifted_at = clock_timestamp()
         WHERE id = $1 AND lifted_at IS NULL AND ends_at > clock_timestamp()",
    )
    .bind(id)
    .execute(&mut **tx)
    .await?;
    Ok(lifted.rows_affected() == 1)
}
