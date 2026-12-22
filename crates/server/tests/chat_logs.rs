//! Chat logs carry counts only, never the text, the names or the logins
//! (M2 Task 9, Review Focus 5), and those of a mute or a ban never whose it
//! is or what it says (M9).
//!
//! A test binary of its own, like `tests/login_logs.rs` (which says why):
//! alone in its binary, the captured subscriber sees every log line.

use std::io::Write;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use lambdaria_shared::protocol::{ChatAccess, ChatRefusal, Lang, ServerMsg};
use sqlx::PgPool;

mod support;

use support::chat::{
    account, join, next_chat, say, say_and_read, settings, spawn_server_and_notifier,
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

/// Waits until `text` is in the logs `times` times.
async fn wait_for_logs(captured: &Captured, text: &str, times: usize) {
    let deadline = tokio::time::Instant::now() + Duration::from_secs(10);
    while captured.text().matches(text).count() < times {
        assert!(
            tokio::time::Instant::now() < deadline,
            "{text:?} is not in the logs {times} times:\n{}",
            captured.text()
        );
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
}

#[sqlx::test]
async fn logs_never_contain_text(pool: PgPool) {
    // Account ids that cannot be in a log by chance, set before the capture
    // starts, as this statement names one.
    sqlx::query("ALTER TABLE accounts ALTER COLUMN id RESTART WITH 918273640")
        .execute(&pool)
        .await
        .unwrap();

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
    let (caro_id, caro) = account(&pool, "Carolina", Lang::Pt, 0).await;
    let (duda_id, duda) = account(&pool, "Eduarda", Lang::Pt, 0).await;
    assert!(duda_id > 918_273_600);
    let (addr, notifier) = spawn_server_and_notifier(settings(), Some(pool.clone())).await;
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
    // A mute, whose message to the player is as private as the chat, met by
    // a connection that was never told of it.
    let mut c = join(addr, Some(&caro), Lang::Pt).await;
    // And a ban, which ends the connection it finds and makes the next one
    // a guest's.
    let d = join(addr, Some(&duda), Lang::Pt).await;
    for (id, kind) in [(caro_id, "chat_mute"), (duda_id, "ban")] {
        sqlx::query(
            "INSERT INTO sanctions (account_id, kind, rule, message, starts_at, ends_at)
             VALUES ($1, $2, 'spam', $3, now(), now() + interval '1 hour')",
        )
        .bind(id)
        .bind(kind)
        .bind(TEXT)
        .execute(&pool)
        .await
        .unwrap();
    }
    assert!(notifier.sanctions_changed(duda_id));
    wait_for_logs(&captured, "closing a connection of a banned account", 1).await;
    let banned = join(addr, Some(&duda), Lang::Pt).await;
    assert_eq!(banned.access, ChatAccess::Guest);
    assert!(matches!(
        say_and_read(&mut c, TEXT).await,
        ServerMsg::ChatRefused {
            reason: ChatRefusal::Muted { .. }
        }
    ));
    assert!(matches!(
        next_chat(&mut c.client).await,
        ServerMsg::ChatAccess {
            access: ChatAccess::Muted { .. }
        }
    ));
    // A notice whose read fails is logged with a fixed text.
    sqlx::query("ALTER TABLE sanctions RENAME TO sanctions_gone")
        .execute(&pool)
        .await
        .unwrap();
    assert!(notifier.sanctions_changed(caro_id));
    wait_for_logs(&captured, "sanctions again failed", 1).await;
    // The counts are logged when a connection ends.
    drop((a, b, c, d, banned, guest));
    wait_for_logs(&captured, "chat counts", 4).await;

    let logs = captured.text();
    // The capture works: the counts are there.
    assert!(logs.contains("sent=5"), "{logs}");
    assert!(logs.contains("slow_down=1"), "{logs}");
    assert!(logs.contains("guest=1"), "{logs}");
    assert!(logs.contains("invalid=1"), "{logs}");
    assert!(logs.contains("muted=1"), "{logs}");
    // A ban is a rule doing its job, not an error.
    assert!(!logs.contains("joining as a guest"), "{logs}");
    // `9182736` starts every account id here.
    for secret in [
        TEXT,
        "zebra",
        "9182736",
        "Anastacia",
        "Bianca",
        "Carolina",
        "Eduarda",
    ] {
        assert!(!logs.contains(secret), "{secret:?} in the logs:\n{logs}");
    }
    // No account id next to a chat line either. sqlx's own lines are left
    // out: they show a query's text, which names columns such as
    // `account_id` and the kind `chat_mute`, but never a bound value.
    let ours = logs.lines().filter(|l| !l.contains("sqlx::query"));
    for line in ours.filter(|l| l.contains("chat") || l.contains("sanctions")) {
        assert!(!line.contains("account"), "{line}");
    }
}
