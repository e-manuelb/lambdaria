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
use sqlx::{AssertSqlSafe, PgExecutor, PgPool};

use crate::db;
use crate::moderation::sanctions::MAY_WRITE_SQL;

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

/// Stores a message from `account` in `room` and returns its id and time,
/// or `None`, with nothing stored, when a chat mute or a ban is active on
/// the account ([`MAY_WRITE_SQL`]).
///
/// It has the time limit of [`db::limited`]. On an error the caller must not
/// show the message: it is not stored, or, if the time ran out during the
/// commit, nobody knows. Such a message may be in the sender's export although
/// no one heard it.
// Book ch. 6 and 9 (`Option` inside `Result`): a refusal is an answer, not a
// failure, so the caller cannot mistake one for the other.
pub(crate) async fn store(
    pool: &PgPool,
    room: &str,
    account: i64,
    text: &ChatText,
) -> Result<Option<Stored>, sqlx::Error> {
    // `created_at` comes from the database clock, the same one the purge
    // compares with. The sanctions are checked in the same statement, so no
    // mute can start between a check and the insert.
    let sql = format!(
        "INSERT INTO messages (account_id, room, text)
         SELECT $1, $2, $3 WHERE {MAY_WRITE_SQL}
         RETURNING id, floor(extract(epoch FROM created_at))::bigint"
    );
    // sqlx takes a text built at run time only with this promise that it is
    // safe: both parts are constants, and every value is bound.
    let insert = sqlx::query_as(AssertSqlSafe(sql))
        .bind(account)
        .bind(room)
        .bind(text.as_str());
    let row: Option<(i64, i64)> =
        db::limited(pool, async |tx| insert.fetch_optional(&mut **tx).await).await?;
    Ok(row.map(|(id, at)| Stored {
        id: MessageId(id),
        // A time before 1970 cannot come out of `now()`; 0 just in case.
        at: u64::try_from(at).unwrap_or(0),
    }))
}

/// The rest of a new account's wait: when its chat opens (unix seconds)
/// and how long that is from now. `None` when the wait is already over
/// (or the account has no finished profile, which never joins as an
/// account).
pub(crate) async fn wait_left(
    db: impl PgExecutor<'_>,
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
    .fetch_optional(db)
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
pub(crate) async fn needs_lesson(
    db: impl PgExecutor<'_>,
    account: i64,
) -> Result<bool, sqlx::Error> {
    let (needs,): (bool,) = sqlx::query_as(
        "SELECT NOT EXISTS (SELECT 1 FROM progress_chapters
                            WHERE account_id = $1
                              AND (required_done > 0 OR extra_done_at IS NOT NULL))
            AND NOT EXISTS (SELECT 1 FROM messages WHERE account_id = $1)",
    )
    .bind(account)
    .fetch_one(db)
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
/// and returns how many of each. A report's context copy goes with it. A
/// held report stays until the owner releases it (ADR 054).
pub async fn purge(pool: &PgPool, retention: Duration) -> Result<Purged, sqlx::Error> {
    let secs = retention.as_secs_f64();
    let messages =
        sqlx::query("DELETE FROM messages WHERE created_at < now() - make_interval(secs => $1)")
            .bind(secs)
            .execute(pool)
            .await?;
    // Locked by id first, as `privacy::delete` does. A plain `DELETE` locks
    // the rows as it finds them: with two reports about one account, each
    // side could have one of them and wait for the other.
    let reports = sqlx::query(
        "WITH old AS MATERIALIZED (
             SELECT id FROM reports
             WHERE created_at < now() - make_interval(secs => $1) AND held_at IS NULL
             ORDER BY id FOR UPDATE)
         DELETE FROM reports WHERE id IN (SELECT id FROM old)",
    )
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
    use lambdaria_shared::moderation::ReportPlace;
    use lambdaria_shared::protocol::Lang;

    use super::*;
    use crate::moderation::sanctions::{Standing, standing};

    /// The rule itself, with no connection in the way: an active mute or ban
    /// stops the insert, and one that ended or was lifted does not.
    #[sqlx::test]
    async fn muted_account_cannot_store(pool: PgPool) {
        // `(kind, end in seconds from now, lifted, may write)`; each on an
        // account of its own.
        let cases = [
            ("chat_mute", 3_600.0, false, false),
            ("ban", 3_600.0, false, false),
            ("chat_mute", 3_600.0, true, true),
            ("ban", 3_600.0, true, true),
            ("chat_mute", -1.0, false, true),
            ("ban", -1.0, false, true),
        ];
        let text = ChatText::parse("oi").unwrap();
        let (free,): (i64,) = sqlx::query_as("INSERT INTO accounts DEFAULT VALUES RETURNING id")
            .fetch_one(&pool)
            .await
            .unwrap();
        for (kind, ends_in, lifted, may_write) in cases {
            let (account,): (i64,) =
                sqlx::query_as("INSERT INTO accounts DEFAULT VALUES RETURNING id")
                    .fetch_one(&pool)
                    .await
                    .unwrap();
            sqlx::query(
                "INSERT INTO sanctions
                     (account_id, kind, rule, message, starts_at, ends_at, lifted_at)
                 VALUES ($1, $2, 'spam', 'Please stop.', now() - interval '1 hour',
                         now() + make_interval(secs => $3), CASE WHEN $4 THEN now() END)",
            )
            .bind(account)
            .bind(kind)
            .bind(ends_in)
            .bind(lifted)
            .execute(&pool)
            .await
            .unwrap();
            let case = format!("{kind} ending in {ends_in} s, lifted: {lifted}");
            let stored = store(&pool, "plaza:pt:1", account, &text).await.unwrap();
            assert_eq!(stored.is_some(), may_write, "{case}");
            // What the player is told agrees with what the insert does.
            let told = standing(&pool, account).await.unwrap();
            let told_free = told == Standing::Allowed { mute: None };
            assert_eq!(told_free, may_write, "{case}");
            // Someone else's sanction changes nothing.
            let other = store(&pool, "plaza:pt:1", free, &text).await.unwrap();
            assert!(other.is_some(), "{case}");
        }
    }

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

    /// A report stores `room_key`, and the panel reads it back with
    /// `ReportPlace::from_key`, in another crate: the two must agree.
    #[test]
    fn report_place_reads_every_room_key() {
        for key in [
            RoomKind::Plaza,
            RoomKind::StudyRoom,
            RoomKind::Island,
            RoomKind::Arena,
        ] {
            // Book ch. 6 (match): a new kind of room does not compile until
            // it is added here, and so to the list above.
            let place = match key {
                RoomKind::Plaza | RoomKind::StudyRoom => None,
                RoomKind::Island | RoomKind::Arena => {
                    Some(IslandRef::try_from("java/jvm".to_string()).unwrap())
                }
            };
            for lang in [Lang::Pt, Lang::En] {
                let name = RoomName {
                    key,
                    n: 12,
                    lang,
                    place: place.clone(),
                };
                let stored = room_key(&name);
                assert_eq!(ReportPlace::from_key(&stored), ReportPlace::Room { name });
            }
        }
    }
}
