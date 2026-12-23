//! Sanctions given straight to the store, without the panel's routes, and what
//! those routes need: a role and a report.

use lambdaria_server::moderation::sanctions::{NewSanction, active, apply, lift};
use lambdaria_server::receipt::hmac_sha256;
use lambdaria_server::retention::{self, Rule};
use lambdaria_shared::moderation::{
    ModMessage, OwnSanction, ReportCategory, Role, SanctionKind, SanctionLength,
};
use sqlx::PgPool;

/// What the sanctioned player is told.
pub const TOLD: &str = "Please stop.";

/// A sanction of `target`, to give through the store.
pub fn new_sanction(target: i64, kind: SanctionKind, length: SanctionLength) -> NewSanction {
    NewSanction {
        target,
        report: None,
        kind,
        rule: ReportCategory::Spam,
        message: ModMessage::parse(TOLD).unwrap(),
        length,
        // Who gives it does not matter here.
        actor: target,
        actor_role: Role::Owner,
    }
}

/// Gives `target` a sanction and returns its id.
pub async fn sanction(
    pool: &PgPool,
    target: i64,
    kind: SanctionKind,
    length: SanctionLength,
) -> i64 {
    let mut tx = pool.begin().await.unwrap();
    let new = new_sanction(target, kind, length);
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

/// Every ban mark stored, by its sanction's id.
pub async fn marks(pool: &PgPool) -> Vec<(i64, Vec<u8>)> {
    sqlx::query_as("SELECT id, ban_mark FROM sanctions WHERE ban_mark IS NOT NULL ORDER BY id")
        .fetch_all(pool)
        .await
        .unwrap()
}

/// The mark of the GitHub user `id`, made here from its parts and the key
/// stored under `key_name`. It also pins the format: a server that made it
/// another way would no longer know the marks already stored.
pub async fn mark_of(pool: &PgPool, key_name: &str, id: i64) -> Vec<u8> {
    let key: Vec<u8> = sqlx::query_scalar("SELECT key FROM server_keys WHERE name = $1")
        .bind(key_name)
        .fetch_one(pool)
        .await
        .unwrap();
    let text = format!("lambdaria-ban-mark-v1\ngithub\n{id}");
    hmac_sha256(&key, text.as_bytes())
}

/// Runs the retention job once, with the server's time limit, and returns how
/// many rows `rule` took. Fails if any rule did not finish.
pub async fn purge(pool: &PgPool, rule: Rule) -> u64 {
    let outcomes = retention::run(pool, retention::LIMIT).await;
    assert!(outcomes.iter().all(|one| !one.failed), "{outcomes:?}");
    outcomes.iter().find(|one| one.rule == rule).unwrap().rows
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

/// The fixed key that seals held reports in the tests, and nowhere else.
pub const HOLD_KEY: &str = "3ad9f0174c6be25883d1a7f60e4b92c57f1e08d6b3a94c2de57086f1b9c42ad3";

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
