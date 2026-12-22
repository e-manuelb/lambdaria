//! Sanctions given straight to the store, as the panel's routes will.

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
