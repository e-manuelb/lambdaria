//! The receipts key never reaches a log, and receipt logs carry counts
//! only (M3 Task 11, ADR 031).
//!
//! A test binary of its own, like `tests/study_logs.rs` (see
//! `tests/login_logs.rs` for why): alone in its binary, the captured
//! subscriber sees every log line.

use std::io::Write;
use std::sync::{Arc, Mutex};

use axum::http::StatusCode;
use lambdaria_server::receipt::to_hex;
use lambdaria_shared::protocol::{ClientMsg, Lang, ServerMsg};
use sqlx::PgPool;

mod support;

use support::chat::{CLIENT_ORIGIN, account};
use support::study::{
    catalog, claim, guest_receipt, spawn_study_server, studier, study_router, study_settings,
};

/// A `Write` that appends to a shared buffer, to read the logs back.
#[derive(Clone, Default)]
struct Captured(Arc<Mutex<Vec<u8>>>);

impl Write for Captured {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(bytes);
        Ok(bytes.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

impl Captured {
    fn text(&self) -> String {
        String::from_utf8(self.0.lock().unwrap().clone()).unwrap()
    }
}

/// The whole flow, guest to claim, with every log line captured at the
/// most detailed level (sqlx's queries included): neither the key, in
/// hex either case or as its list of bytes, nor a receipt's MAC is in
/// them.
#[sqlx::test]
async fn key_is_never_logged(pool: PgPool) {
    let captured = Captured::default();
    let writer = captured.clone();
    let subscriber = tracing_subscriber::fmt()
        .with_max_level(tracing::Level::TRACE)
        .with_ansi(false)
        .with_writer(move || writer.clone())
        .finish();
    // `#[sqlx::test]` runs on a single-thread runtime, so this thread's
    // subscriber sees the server and sqlx.
    let _guard = tracing::subscriber::set_default(subscriber);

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
