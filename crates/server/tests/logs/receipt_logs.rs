//! The receipts key never reaches a log, and receipt logs carry counts
//! only (M3 Task 11, ADR 031).

use axum::http::StatusCode;
use lambdaria_server::receipt::to_hex;
use lambdaria_shared::protocol::{ClientMsg, Lang, ServerMsg};
use sqlx::PgPool;

use crate::support::capture::capture;
use crate::support::chat::{CLIENT_ORIGIN, account};
use crate::support::study::{
    catalog, claim, guest_receipt, spawn_study_server, studier, study_router, study_settings,
};

/// The whole flow, guest to claim, with every log line captured at the
/// most detailed level (sqlx's queries included): neither the key, in
/// hex either case or as its list of bytes, nor a receipt's MAC is in
/// them.
#[sqlx::test]
async fn key_is_never_logged(pool: PgPool) {
    let (_guard, captured) = capture();

    let (_, cookie) = account(&pool, "Ana", Lang::En, 0).await;
    let catalog = catalog(&pool, true).await;
    let addr =
        spawn_study_server(study_settings(), Some(pool.clone()), Some(catalog.clone())).await;
    let receipt = guest_receipt(addr).await;
    let (mut rec, ..) = studier(addr, None).await;
    let restored = rec
        .ask(ClientMsg::GuestProgress {
            receipts: vec![receipt.clone()],
        })
        .await;
    assert!(
        matches!(restored, ServerMsg::Progress { .. }),
        "{restored:?}"
    );
    let body = serde_json::json!({ "receipts": [receipt.clone()] }).to_string();
    let app = study_router(&pool, catalog);
    let (status, _) = claim(&app, Some(&cookie), Some(CLIENT_ORIGIN), &body).await;
    assert_eq!(status, StatusCode::OK);
    drop(rec);
    // Let the connections log their counts as they end.
    tokio::time::sleep(std::time::Duration::from_millis(200)).await;

    let (key,): (Vec<u8>,) = sqlx::query_as("SELECT key FROM server_keys WHERE name = 'receipts'")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(key.len(), 32);
    let logs = captured.text();
    // The capture works: the counts are there.
    assert!(logs.contains("receipts read"), "{logs}");
    assert!(logs.contains("receipts_issued=1"), "{logs}");
    let hex = to_hex(&key);
    assert!(!logs.contains(&hex), "the key in hex is in the logs");
    assert!(
        !logs.contains(&hex.to_uppercase()),
        "the key in upper-case hex is in the logs"
    );
    assert!(
        !logs.contains(&format!("{key:?}")),
        "the key's bytes are in the logs"
    );
    assert!(
        !logs.contains(&receipt.mac),
        "a receipt's MAC is in the logs"
    );
}
