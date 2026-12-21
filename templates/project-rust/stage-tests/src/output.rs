//! What your service writes to stdout and stderr, kept line by line so the
//! suites can read it (stage 7 checks the log lines on stdout).
//!
//! Each stream is read by a thread of its own until the service exits. The
//! lines are kept, and also printed again, so you still see them when a
//! test fails.

use std::io::{BufRead, BufReader, Read};
use std::sync::{Arc, Mutex, MutexGuard};
use std::thread;

/// The lines of one stream of the service, as they arrive.
pub(crate) struct Output {
    // Book ch. 16.3 (Arc and Mutex): the reader thread adds lines while a
    // test thread reads them; both hold a handle to the same list.
    lines: Arc<Mutex<Vec<String>>>,
}

/// Which stream, so a line is printed again where it came from.
#[derive(Clone, Copy)]
pub(crate) enum Stream {
    Stdout,
    Stderr,
}

impl Output {
    /// Starts a thread that reads `source` to its end.
    pub(crate) fn capture(source: impl Read + Send + 'static, stream: Stream) -> Output {
        let lines = Arc::new(Mutex::new(Vec::new()));
        let kept = Arc::clone(&lines);
        // The thread ends by itself at the end of the stream, which comes
        // when the service process exits.
        thread::spawn(move || {
            let mut reader = BufReader::new(source);
            let mut raw = Vec::new();
            loop {
                raw.clear();
                match reader.read_until(b'\n', &mut raw) {
                    Ok(0) | Err(_) => return,
                    Ok(_) => {}
                }
                // Not valid UTF-8 is still worth reading, so it is kept
                // with the bad bytes replaced.
                let line = String::from_utf8_lossy(&raw)
                    .trim_end_matches(['\r', '\n'])
                    .to_string();
                // The test harness shows these only for a failed test.
                match stream {
                    Stream::Stdout => println!("{line}"),
                    Stream::Stderr => eprintln!("{line}"),
                }
                lock(&kept).push(line);
            }
        });
        Output { lines }
    }

    /// Every line so far, without the line ending.
    pub(crate) fn lines(&self) -> Vec<String> {
        lock(&self.lines).clone()
    }
}

/// A poisoned lock only means a thread panicked while holding it; the
/// lines are still fine to read.
fn lock(lines: &Mutex<Vec<String>>) -> MutexGuard<'_, Vec<String>> {
    lines
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{Duration, Instant};

    #[test]
    fn keeps_every_line() {
        let source: &[u8] = b"one\r\ntwo\n\xffthree";
        let output = Output::capture(source, Stream::Stdout);
        let deadline = Instant::now() + Duration::from_secs(5);
        while output.lines().len() < 3 && Instant::now() < deadline {
            thread::sleep(Duration::from_millis(10));
        }
        assert_eq!(output.lines(), ["one", "two", "\u{fffd}three"]);
    }
}
