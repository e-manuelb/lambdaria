//! Reading the logs back in a test.

use std::io::Write;
use std::sync::{Arc, Mutex, Once};

use tracing::Level;
use tracing::subscriber::DefaultGuard;

/// A `Write` that appends to a shared buffer, to read the logs back.
#[derive(Clone, Default)]
pub struct Captured(Arc<Mutex<Vec<u8>>>);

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
    pub fn text(&self) -> String {
        String::from_utf8(self.0.lock().unwrap().clone()).unwrap()
    }
}

/// Sends this thread's logs to a buffer until the guard is dropped.
/// `#[sqlx::test]` runs on a single-thread runtime, so the server's, the
/// mocks' and sqlx's logs land there too.
pub fn capture() -> (DefaultGuard, Captured) {
    listen_on_every_thread();
    let captured = Captured::default();
    let writer = captured.clone();
    let subscriber = tracing_subscriber::fmt()
        .with_max_level(Level::TRACE)
        .with_ansi(false)
        // The time of a line has digits that could look like an id.
        .without_time()
        .with_writer(move || writer.clone())
        .finish();
    (tracing::subscriber::set_default(subscriber), captured)
}

/// Installs, once, a process-wide subscriber that throws everything away.
/// With it, a thread that has no capture of its own (a test still setting
/// up its database, a pool's thread) never makes `tracing` remember a call
/// site as unheard while another test is capturing it.
// Book ch. 16 (concurrency): tests run on parallel threads of one process;
// `Once` runs the closure a single time, whichever thread arrives first,
// and makes the others wait until it is done.
fn listen_on_every_thread() {
    static LISTEN: Once = Once::new();
    LISTEN.call_once(|| {
        let nobody = tracing_subscriber::fmt()
            .with_max_level(Level::TRACE)
            .with_writer(std::io::sink)
            .finish();
        tracing::subscriber::set_global_default(nobody).expect("no other global subscriber");
    });
}
