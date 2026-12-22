//! Sanctions given straight to the store, without the panel's routes, and what
//! those routes need: a role and a report.

use lambdaria_server::moderation::sanctions::{NewSanction, active, apply, lift};
use lambdaria_shared::moderation::{
    ModMessage, OwnSanction, ReportCategory, Role, SanctionKind, SanctionLength,
};
use sqlx::PgPool;

/// What the sanctioned player is told.
pub const TOLD: &str = "Please stop.";

/// Gives `target` a sanction and returns its id.
pub async fn sanction(
    pool: &PgPool,
    target: i64,
    kind: SanctionKind,
    length: SanctionLength,
) -> i64 {
    let new = NewSanction {
        target,
        report: None,
        kind,
        rule: ReportCategory::Spam,
        message: ModMessage::parse(TOLD).unwrap(),
        length,
        // Who gives it does not matter here.
        actor: target,
        actor_role: Role::Owner,
    };
    let mut tx = pool.begin().await.unwrap();
    let id = apply(&mut tx, &new).await.unwrap();
    tx.commit().await.unwrap();
    id
}

pub async fn ban(pool: &PgPool, target: i64, length: SanctionLength) -> i64 {
    sanction(pool, target, SanctionKind::Ban, length).await
}

pub async fn mute(pool: &PgPool, target: i64, length: SanctionLength) -> i64 {
    sanction(pool, target, SanctionKind::ChatMute, length).await
}

pub async fn lift_now(pool: &PgPool, id: i64) {
    let mut tx = pool.begin().await.unwrap();
    assert!(lift(&mut tx, id).await.unwrap(), "it was active");
    tx.commit().await.unwrap();
}

/// The active mute of `account`, which has one.
pub async fn active_mute(pool: &PgPool, account: i64) -> OwnSanction {
    active(pool, account).await.unwrap().mute.unwrap()
}

/// The GitHub id of `account`, which names it in `Settings::owners`.
pub async fn github_id(pool: &PgPool, account: i64) -> i64 {
    sqlx::query_scalar("SELECT provider_user_id::bigint FROM auth_identities WHERE account_id = $1")
        .bind(account)
        .fetch_one(pool)
        .await
        .unwrap()
}

/// Makes `account` a moderator.
pub async fn appoint(pool: &PgPool, account: i64) {
    sqlx::query("INSERT INTO moderators (account_id) VALUES ($1)")
        .bind(account)
        .execute(pool)
        .await
        .unwrap();
}

/// The words of the report [`report`] makes, and of the message it is about.
pub const DETAILS: &str = "giraffe-lantern-5520";
pub const SAID: &str = "walrus-teapot-9031";

/// An open report from `reporter` about `reported`, with two lines of
/// context: one of the reporter's, then the reported message. Returns its id.
pub async fn report(pool: &PgPool, reporter: i64, reported: i64) -> i64 {
    let id: i64 = sqlx::query_scalar(
        "INSERT INTO reports (reporter_id, reported_id, room, message_id, details)
         VALUES ($1, $2, 'plaza:pt:1', 12, $3) RETURNING id",
    )
    .bind(reporter)
    .bind(reported)
    .bind(DETAILS)
    .fetch_one(pool)
    .await
    .unwrap();
    for (message, sender, text) in [(11, reporter, "oi"), (12, reported, SAID)] {
        sqlx::query(
            "INSERT INTO report_messages (report_id, message_id, account_id, text, sent_at)
             VALUES ($1, $2, $3, $4, now())",
        )
        .bind(id)
        .bind(message)
        .bind(sender)
        .bind(text)
        .execute(pool)
        .await
        .unwrap();
    }
    id
}
