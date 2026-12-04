//! Chat logs carry counts only, never the text, the names or the logins
//! (M2 Task 9, Review Focus 5).
//!
//! A test binary of its own, like `tests/login_logs.rs` (which says why):
//! alone in its binary, the captured subscriber sees every log line.

use std::io::Write;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use lambdaria_shared::protocol::{ChatRefusal, Lang, ServerMsg};
use sqlx::PgPool;

mod support;

use support::chat::{account, join, next_chat, say, say_and_read, settings, spawn_server};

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

#[sqlx::test]
async fn logs_never_contain_text(pool: PgPool) {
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

    const TEXT: &str = "zebra-umbrella-4417";
    let (_, ana) = account(&pool, "Anastacia", Lang::Pt, 0).await;
    let (_, bia) = account(&pool, "Bianca", Lang::Pt, 0).await;
    let addr = spawn_server(settings(), Some(pool)).await;
    let mut a = join(addr, Some(&ana), Lang::Pt).await;
    let mut b = join(addr, Some(&bia), Lang::Pt).await;
    let mut guest = join(addr, None, Lang::Pt).await;

    for i in 0..5 {
        say(&mut a, &format!("{TEXT} {i}")).await;
        // The sender and the room hear it.
        for client in [&mut a.client, &mut b.client, &mut guest.client] {
            assert!(matches!(next_chat(client).await, ServerMsg::Said { .. }));
        }
    }
    assert!(matches!(
        say_and_read(&mut a, TEXT).await,
        ServerMsg::ChatRefused {
            reason: ChatRefusal::SlowDown { .. }
        }
    ));
    assert_eq!(
        say_and_read(&mut guest, TEXT).await,
        ServerMsg::ChatRefused {
            reason: ChatRefusal::Guest
        }
    );
    assert_eq!(
        say_and_read(&mut b, &format!("{TEXT}\u{0}{}", "x".repeat(300))).await,
        ServerMsg::ChatRefused {
            reason: ChatRefusal::Invalid
        }
    );
    // The counts are logged when a connection ends.
    drop((a, b, guest));
    let deadline = tokio::time::Instant::now() + Duration::from_secs(5);
    while captured.text().matches("chat counts").count() < 3 {
        assert!(
            tokio::time::Instant::now() < deadline,
            "no chat counts in the logs:\n{}",
            captured.text()
        );
        tokio::time::sleep(Duration::from_millis(20)).await;
    }

    let logs = captured.text();
    // The capture works: the counts are there.
    assert!(logs.contains("sent=5"), "{logs}");
    assert!(logs.contains("slow_down=1"), "{logs}");
    assert!(logs.contains("guest=1"), "{logs}");
    assert!(logs.contains("invalid=1"), "{logs}");
    for secret in [TEXT, "zebra", "Anastacia", "Bianca"] {
        assert!(!logs.contains(secret), "{secret:?} in the logs:\n{logs}");
    }
    // No account id next to a chat line either.
    for line in logs.lines().filter(|l| l.contains("chat")) {
        assert!(!line.contains("account"), "{line}");
    }
}
