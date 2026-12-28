//! Hiding a reported message (M9 Task 26A, ADR 066): it leaves the chat for
//! everyone but its author, and stays in the database with a mark until its
//! period ends.
//!
//! The report says which message: the request names none, so a moderator can
//! hide only what somebody reported. `messages` and `direct_messages` number
//! their rows apart, so the same number may be in both, and the report's room
//! says which table is meant. The author is checked too: a message is only
//! found as one of the reported account's.
//!
//! **Lock order**: that of `reports.rs`, with the message after the report and
//! before the history.

use lambdaria_shared::moderation::{MessageState, ModAction, ReportPlace, Role};
use lambdaria_shared::protocol::{MessageId, MessagePlace};
use sqlx::postgres::PgTransaction;

use super::history::{self, Action};
use super::reports::{ToDecide, lock_to_act, may_act_on};
use super::routes::{Actor, ModError};
use super::seal::HoldKeys;
use super::{holding, role_of};
use crate::config::Owners;

/// The message a report is about, as the report names it.
pub(super) struct ReportedMessage {
    /// Which table it is in.
    pub place: MessagePlace,
    pub id: i64,
}

impl ReportedMessage {
    /// The message `id` of the stored `room`, or `None` for a report made
    /// from the player's card, which has no message.
    pub fn new(room: &str, id: Option<i64>) -> Option<ReportedMessage> {
        // Book ch. 6 (match): the key of any room, also one this server does
        // not know, means the table of the room chat.
        let place = match ReportPlace::from_key(room) {
            ReportPlace::Direct => MessagePlace::Direct,
            // The lines of a lesson's chat are in the table of the rooms.
            ReportPlace::Room { .. } | ReportPlace::Lesson { .. } | ReportPlace::Other => {
                MessagePlace::Chat
            }
        };
        // Book ch. 13 (closures): `map` builds the struct only when there is
        // an id.
        id.map(|id| ReportedMessage { place, id })
    }
}

/// A message that is hidden, and what its open screens need to drop it.
// Book ch. 6 (enums): a room message was read by a whole room, a direct one by
// a single friend. Each variant has only the data of its own case.
pub(super) enum Hidden {
    Chat { msg: MessageId, author: i64 },
    Direct { msg: MessageId, reader: i64 },
}

/// Hides the message report `id` is about, all in `tx`, with its entry in the
/// history. The report itself does not change, and may be decided or not.
/// Nothing is stored until the caller commits, and only then may anyone be
/// told.
///
/// One that is hidden already stays as it is, and is returned again, so that
/// a notice that got lost can be repeated.
pub(super) async fn hide(
    tx: &mut PgTransaction<'_>,
    owners: &Owners,
    keys: &HoldKeys,
    actor: Actor,
    id: i64,
) -> Result<Hidden, ModError> {
    let ToDecide { target, report } = lock_to_act(tx, owners, actor, id).await?;
    // Read after the lock, so it is the author's role as of now.
    let target_role = match target {
        Some(target) => role_of(&mut **tx, owners, target).await?,
        None => None,
    };
    if actor.role == Role::Moderator && target_role == Some(Role::Moderator) {
        return Err(ModError::TargetIsModerator);
    }
    let author = may_act_on(actor, target, target_role)?;

    let message = match holding::content(tx, keys, id).await? {
        // The row of a held report no longer says where the message is: only
        // the sealed content does, and reading that needs the key.
        Some(content) => content.message(),
        None => {
            let (room, message): (String, Option<i64>) =
                sqlx::query_as("SELECT room, message_id FROM reports WHERE id = $1")
                    .bind(id)
                    .fetch_one(&mut **tx)
                    .await?;
            ReportedMessage::new(&room, message)
        }
    }
    .ok_or(ModError::NoMessage)?;

    let (already, hidden) = lock_message(tx, &message, author)
        .await?
        .ok_or(ModError::MessageGone)?;
    if !already {
        mark(tx, &message).await?;
        let action = Action {
            kind: ModAction::MessageHidden,
            actor: actor.account,
            target: Some(author),
            report,
            sanction: None,
        };
        history::record(tx, action).await?;
    }
    Ok(hidden)
}

/// Locks `message`, if it still exists and `author` wrote it, and says whether
/// it is hidden already. Until the transaction ends, the hourly purge skips it
/// and a second request waits.
async fn lock_message(
    tx: &mut PgTransaction<'_>,
    message: &ReportedMessage,
    author: i64,
) -> Result<Option<(bool, Hidden)>, sqlx::Error> {
    let msg = MessageId(message.id);
    match message.place {
        MessagePlace::Chat => {
            let row: Option<(bool,)> = sqlx::query_as(
                "SELECT hidden_at IS NOT NULL FROM messages
                 WHERE id = $1 AND account_id = $2 FOR NO KEY UPDATE",
            )
            .bind(message.id)
            .bind(author)
            .fetch_optional(&mut **tx)
            .await?;
            Ok(row.map(|(already,)| (already, Hidden::Chat { msg, author })))
        }
        MessagePlace::Direct => {
            let row: Option<(bool, i64)> = sqlx::query_as(
                "SELECT hidden_at IS NOT NULL, recipient_id FROM direct_messages
                 WHERE id = $1 AND sender_id = $2 FOR NO KEY UPDATE",
            )
            .bind(message.id)
            .bind(author)
            .fetch_optional(&mut **tx)
            .await?;
            Ok(row.map(|(already, reader)| (already, Hidden::Direct { msg, reader })))
        }
    }
}

/// Marks `message`, which the caller has locked.
async fn mark(tx: &mut PgTransaction<'_>, message: &ReportedMessage) -> Result<(), sqlx::Error> {
    let sql = match message.place {
        MessagePlace::Chat => "UPDATE messages SET hidden_at = clock_timestamp() WHERE id = $1",
        MessagePlace::Direct => {
            "UPDATE direct_messages SET hidden_at = clock_timestamp() WHERE id = $1"
        }
    };
    sqlx::query(sql).bind(message.id).execute(&mut **tx).await?;
    Ok(())
}

/// What became of the message of a report, for the panel: `None` when the
/// report has none. `author` is the reported account (`None`: deleted, and its
/// messages with it).
pub(super) async fn state(
    tx: &mut PgTransaction<'_>,
    message: Option<ReportedMessage>,
    author: Option<i64>,
) -> Result<Option<MessageState>, sqlx::Error> {
    let Some(message) = message else {
        return Ok(None);
    };
    let sql = match message.place {
        MessagePlace::Chat => {
            "SELECT hidden_at IS NOT NULL FROM messages WHERE id = $1 AND account_id = $2"
        }
        MessagePlace::Direct => {
            "SELECT hidden_at IS NOT NULL FROM direct_messages WHERE id = $1 AND sender_id = $2"
        }
    };
    // With no author, `= NULL` is true for no row.
    let row: Option<(bool,)> = sqlx::query_as(sql)
        .bind(message.id)
        .bind(author)
        .fetch_optional(&mut **tx)
        .await?;
    Ok(Some(match row {
        Some((true,)) => MessageState::Hidden,
        Some((false,)) => MessageState::Shown,
        None => MessageState::Gone,
    }))
}
