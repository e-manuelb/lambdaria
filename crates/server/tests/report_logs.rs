//! Report logs carry no details, no message text and no names (M2
//! Task 12, ADR 027).
//!
//! A test binary of its own, like `tests/chat_logs.rs`: alone in its
//! binary, the captured subscriber sees every log line.

use std::io::Write;
use std::sync::{Arc, Mutex};

use futures_util::SinkExt;
use lambdaria_shared::protocol::{ClientMsg, Lang, ServerMsg, encode};
use sqlx::PgPool;
use tokio_tungstenite::tungstenite::Message;

mod support;

use support::chat::{account, join, next_chat, next_msg, say, settings, spawn_server};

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

#[sqlx::test]
async fn report_logs_never_contain_details_or_text(pool: PgPool) {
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

    const TEXT: &str = "walrus-teapot-9031";
    const DETAILS: &str = "giraffe-lantern-5520";
    let (_, ana) = account(&pool, "Anastacia", Lang::Pt, 0).await;
    let (_, bia) = account(&pool, "Bianca", Lang::Pt, 0).await;
    let addr = spawn_server(settings(), Some(pool.clone())).await;
    let mut a = join(addr, Some(&ana), Lang::Pt).await;
    let mut b = join(addr, Some(&bia), Lang::Pt).await;
    say(&mut b, TEXT).await;
    let ServerMsg::Said { msg, .. } = next_chat(&mut a.client).await else {
        panic!("expected Said");
    };
    let report = ClientMsg::Report {
        id: b.id,
        msg: Some(msg),
        details: Some(DETAILS.to_string()),
        also_mute: true,
    };
    a.client.send(Message::text(encode(&report))).await.unwrap();
    loop {
        if next_msg(&mut a.client).await == ServerMsg::Reported {
            break;
        }
    }
    // Stored: the details and the copy are in the database...
    let (n,): (i64,) =
        sqlx::query_as("SELECT count(*) FROM reports r JOIN report_messages m ON m.report_id = r.id WHERE r.details = $1 AND m.text = $2")
            .bind(DETAILS)
            .bind(TEXT)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(n, 1);
    drop((a, b));

    // ...and nowhere in the logs.
    let logs = String::from_utf8(captured.0.lock().unwrap().clone()).unwrap();
    assert!(logs.contains("client connected"), "the capture works");
    for secret in [TEXT, DETAILS, "walrus", "giraffe", "Anastacia", "Bianca"] {
        assert!(!logs.contains(secret), "{secret:?} in the logs:\n{logs}");
    }
}
