//! Chat messages in the database (ADR 025): storing one before its room
//! hears it, the new-account wait and its lesson half, and deleting messages (and reports,
//! ADR 027) after 30 days.
//!
//! The connection task calls these, never the room: a room must not await
//! (ADR 010), so the connection stores the message and only then hands it
//! to the room to broadcast.

use std::time::Duration;

use lambdaria_shared::chat::{ChatText, MessageId};
use lambdaria_shared::protocol::{RoomKind, RoomName};
use sqlx::PgPool;

/// How long a chat message, and a report, is kept (spec 9).
pub const RETENTION: Duration = Duration::from_secs(30 * 24 * 60 * 60);

/// How often the purge runs.
pub const PURGE_EVERY: Duration = Duration::from_secs(60 * 60);

/// A message once it is stored: its row id and when it was stored (unix
/// seconds), as `Said` carries them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Stored {
    pub id: MessageId,
    pub at: u64,
}

/// The room's key in the `messages` table, such as `plaza:pt:1`,
/// `study:en:2` or `island:java/jvm:pt:1`: the kind, the island for an
/// island or an arena (ADR 040), the language and the plaza's number, so
/// two rooms never share a key. The column is text, so the island needs no
/// migration.
pub(crate) fn room_key(room: &RoomName) -> String {
    let kind = match room.key {
        RoomKind::Plaza => "plaza",
        RoomKind::StudyRoom => "study",
        RoomKind::Island => "island",
        RoomKind::Arena => "arena",
    };
    // Book ch. 6 (Option): only the island and the arena name a place.
    match &room.place {
        Some(island) => format!("{kind}:{island}:{}:{}", room.lang.tag(), room.n),
        None => format!("{kind}:{}:{}", room.lang.tag(), room.n),
    }
}

/// Stores a message from `account` in `room` and returns its id and time.
pub(crate) async fn store(
    pool: &PgPool,
    room: &str,
    account: i64,
    text: &ChatText,
) -> Result<Stored, sqlx::Error> {
    // `created_at` comes from the database clock, the same one the purge
    // compares with.
    let (id, at): (i64, i64) = sqlx::query_as(
        "INSERT INTO messages (room, account_id, text) VALUES ($1, $2, $3)
         RETURNING id, floor(extract(epoch FROM created_at))::bigint",
    )
    .bind(room)
    .bind(account)
    .bind(text.as_str())
    .fetch_one(pool)
    .await?;
    Ok(Stored {
        id: MessageId(id),
        // A time before 1970 cannot come out of `now()`; 0 just in case.
        at: u64::try_from(at).unwrap_or(0),
    })
}

/// The rest of a new account's wait: when its chat opens (unix seconds)
/// and how long that is from now. `None` when the wait is already over
/// (or the account has no finished profile, which never joins as an
/// account).
pub(crate) async fn wait_left(
    pool: &PgPool,
    account: i64,
    wait: Duration,
) -> Result<Option<(u64, Duration)>, sqlx::Error> {
    // Both times from the database clock, so the server's clock does not
    // need to agree with it.
    let row: Option<(Option<f64>, f64)> = sqlx::query_as(
        "SELECT extract(epoch FROM profile_done_at)::float8, extract(epoch FROM now())::float8
         FROM accounts WHERE id = $1",
    )
    .bind(account)
    .fetch_optional(pool)
    .await?;
    let Some((Some(done), now)) = row else {
        return Ok(None);
    };
    let opens = done + wait.as_secs_f64();
    if opens <= now {
        return Ok(None);
    }
    // Rounded up, so a client never shows a time before the real one.
    Ok(Some((
        opens.ceil() as u64,
        Duration::from_secs_f64(opens - now),
    )))
}

/// Whether `account` must still finish a chapter before it may chat
/// (spec 9: "1 completed lesson"; M3 Task 13). Any finished chapter
/// counts, required or extra. An account with a stored message already
/// chatted before this rule, and counts as done too, so it is never locked
/// out again.
pub(crate) async fn needs_lesson(pool: &PgPool, account: i64) -> Result<bool, sqlx::Error> {
    let (needs,): (bool,) = sqlx::query_as(
        "SELECT NOT EXISTS (SELECT 1 FROM progress_chapters
                            WHERE account_id = $1
                              AND (required_done > 0 OR extra_done_at IS NOT NULL))
            AND NOT EXISTS (SELECT 1 FROM messages WHERE account_id = $1)",
    )
    .bind(account)
    .fetch_one(pool)
    .await?;
    Ok(needs)
}

/// What one purge deleted.
// Book ch. 5 (structs): two counts with names, rather than a tuple whose
// order a caller would have to remember.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Purged {
    pub messages: u64,
    pub reports: u64,
}

/// Deletes the messages and the reports (ADR 027) older than `retention`
/// and returns how many of each. A report's context copy goes with it.
pub async fn purge(pool: &PgPool, retention: Duration) -> Result<Purged, sqlx::Error> {
    let secs = retention.as_secs_f64();
    let messages =
        sqlx::query("DELETE FROM messages WHERE created_at < now() - make_interval(secs => $1)")
            .bind(secs)
            .execute(pool)
            .await?;
    let reports =
        sqlx::query("DELETE FROM reports WHERE created_at < now() - make_interval(secs => $1)")
            .bind(secs)
            .execute(pool)
            .await?;
    Ok(Purged {
        messages: messages.rows_affected(),
        reports: reports.rows_affected(),
    })
}

/// Starts the purge: once at once, then every [`PURGE_EVERY`]. Runs only
/// with a database; `main` starts it after the migrations.
pub fn spawn_purge(pool: PgPool, retention: Duration) -> tokio::task::JoinHandle<()> {
    // Book ch. 17 (async tasks): the purge runs as a task of its own, next
    // to the connections and rooms, for as long as the server runs.
    tokio::spawn(async move {
        let mut every = tokio::time::interval(PURGE_EVERY);
        // After a long pause (a suspended VM), run once, not once per
        // missed hour.
        every.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
        loop {
            // Book ch. 17 (.await): the task sleeps here until the next
            // tick, using no thread meanwhile. The first tick is immediate.
            every.tick().await;
            match purge(&pool, retention).await {
                // Counts only: no text, room or account.
                Ok(Purged { messages, reports }) => {
                    tracing::info!(messages, reports, "purged old chat messages and reports")
                }
                Err(error) => tracing::warn!("purging old chat messages failed: {error}"),
            }
        }
    })
}

#[cfg(test)]
mod tests {
    use lambdaria_shared::content::IslandRef;
    use lambdaria_shared::protocol::Lang;

    use super::*;

    #[test]
    fn room_keys_name_kind_language_and_number() {
        let plaza = RoomName {
            key: RoomKind::Plaza,
            n: 1,
            lang: Lang::Pt,
            place: None,
        };
        let study = RoomName {
            key: RoomKind::StudyRoom,
            n: 2,
            lang: Lang::En,
            place: None,
        };
        assert_eq!(room_key(&plaza), "plaza:pt:1");
        assert_eq!(room_key(&study), "study:en:2");
        let island = RoomName {
            key: RoomKind::Island,
            n: 1,
            lang: Lang::Pt,
            place: Some(IslandRef::try_from("java/jvm".to_string()).unwrap()),
        };
        let arena = RoomName {
            key: RoomKind::Arena,
            n: 2,
            lang: Lang::En,
            ..island.clone()
        };
        assert_eq!(room_key(&island), "island:java/jvm:pt:1");
        assert_eq!(room_key(&arena), "arena:java/jvm:en:2");
    }
}
