//! A tiny HTTP server that plays the "other system" your service sends its
//! events to (stage 5): it records every request it gets and answers `200`,
//! or a failure when the test asks for one.
//!
//! Only the standard library: one thread accepts connections, and each
//! request is read and answered on that thread, one at a time, which is all
//! a test needs.

use std::io::{self, BufRead, BufReader, Read, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

/// How long [`EventSink::wait_for`] waits before it fails the test.
const WAIT_TIMEOUT: Duration = Duration::from_secs(20);

/// How long the sink waits for the rest of a request that started.
const READ_TIMEOUT: Duration = Duration::from_secs(5);

/// The largest request body the sink reads (events are small).
const MAX_BODY: usize = 1024 * 1024;

/// One request the sink received, and the status it answered.
#[derive(Debug, Clone)]
pub struct Delivery {
    pub method: String,
    pub path: String,
    pub body: String,
    /// `200` when the sink accepted it, else the failure it answered.
    pub status: u16,
    /// When the whole request had arrived, to measure the pauses between
    /// tries.
    pub at: Instant,
}

impl Delivery {
    /// Whether the sink answered with a 2xx status.
    pub fn accepted(&self) -> bool {
        (200..300).contains(&self.status)
    }

    /// The body parsed as JSON; panics (fails the test) if it is not JSON.
    pub fn event(&self) -> serde_json::Value {
        serde_json::from_str(&self.body)
            .unwrap_or_else(|e| panic!("the event is not JSON ({e}): {}", self.body))
    }
}

#[derive(Default)]
struct State {
    deliveries: Vec<Delivery>,
    /// How many of the next requests get `503` instead of `200`.
    fail_next: usize,
    /// The `Retry-After` seconds those `503` answers carry, if any.
    retry_after: Option<u64>,
    /// How long the sink takes before it answers.
    delay: Duration,
}

/// The event sink: give [`EventSink::url`] to the service as
/// `EVENT_SINK_URL`. It stops when this value goes out of scope.
pub struct EventSink {
    addr: SocketAddr,
    // Book ch. 16.3 (Arc and Mutex): the server thread writes what it
    // receives, the test thread reads it; both own a handle to the same
    // state, and the lock lets one of them in at a time.
    state: Arc<Mutex<State>>,
    stop: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
}

impl EventSink {
    /// Starts the sink on a free local port.
    pub fn start() -> EventSink {
        let listener = TcpListener::bind("127.0.0.1:0").expect("bind the event sink");
        let addr = listener.local_addr().expect("read the sink's address");
        let state = Arc::new(Mutex::new(State::default()));
        let stop = Arc::new(AtomicBool::new(false));
        // Book ch. 16.1 (move closures): the thread takes its own clones of
        // the two `Arc`s, so it can outlive this function.
        let thread = {
            let state = Arc::clone(&state);
            let stop = Arc::clone(&stop);
            thread::spawn(move || {
                for stream in listener.incoming() {
                    if stop.load(Ordering::SeqCst) {
                        return;
                    }
                    if let Ok(stream) = stream {
                        // A broken request is the service's problem to
                        // retry; the sink just moves on.
                        let _ = serve(stream, &state);
                    }
                }
            })
        };
        EventSink {
            addr,
            state,
            stop,
            thread: Some(thread),
        }
    }

    /// The URL to give the service, `http://127.0.0.1:<port>/events`.
    pub fn url(&self) -> String {
        format!("http://{}/events", self.addr)
    }

    /// The next `n` requests get `503 Service Unavailable` (and are still
    /// recorded); later ones get `200` again.
    pub fn fail_next(&self, n: usize) {
        let mut state = self.lock();
        state.fail_next = n;
        state.retry_after = None;
    }

    /// Like [`EventSink::fail_next`], and each of those `503` answers also
    /// carries `Retry-After: <seconds>`: the sink says when to come back.
    pub fn fail_next_retry_after(&self, n: usize, seconds: u64) {
        let mut state = self.lock();
        state.fail_next = n;
        state.retry_after = Some(seconds);
    }

    /// From now on the sink waits `delay` before each answer: a slow
    /// receiver.
    pub fn answer_after(&self, delay: Duration) {
        self.lock().delay = delay;
    }

    /// Every request so far, in the order received.
    pub fn deliveries(&self) -> Vec<Delivery> {
        self.lock().deliveries.clone()
    }

    /// The events of the requests the sink accepted, in order.
    pub fn accepted_events(&self) -> Vec<serde_json::Value> {
        self.deliveries()
            .iter()
            .filter(|d| d.accepted())
            .map(Delivery::event)
            .collect()
    }

    /// Waits until `done` is true of the deliveries so far and returns
    /// them; fails the test after 20 s, naming `what` it waited for.
    ///
    /// Book ch. 13.1 (closures as arguments): the caller says what "done"
    /// means; `impl Fn` accepts any closure that only reads.
    pub fn wait_for(&self, what: &str, done: impl Fn(&[Delivery]) -> bool) -> Vec<Delivery> {
        let deadline = Instant::now() + WAIT_TIMEOUT;
        loop {
            let deliveries = self.deliveries();
            if done(&deliveries) {
                return deliveries;
            }
            if Instant::now() >= deadline {
                panic!(
                    "waited {} s for {what}; the sink received: {deliveries:#?}",
                    WAIT_TIMEOUT.as_secs()
                );
            }
            thread::sleep(Duration::from_millis(50));
        }
    }

    fn lock(&self) -> MutexGuard<'_, State> {
        lock(&self.state)
    }
}

impl Drop for EventSink {
    fn drop(&mut self) {
        // The accept loop checks `stop` after each connection, so one last
        // connection of our own wakes it up to see the flag.
        self.stop.store(true, Ordering::SeqCst);
        let _ = TcpStream::connect(self.addr);
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

/// A poisoned lock only means a test thread panicked while holding it; the
/// recorded data is still fine to read.
fn lock(state: &Mutex<State>) -> MutexGuard<'_, State> {
    state
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

/// Reads one request, records it and answers it, then closes the
/// connection (`Connection: close`).
fn serve(stream: TcpStream, state: &Mutex<State>) -> io::Result<()> {
    stream.set_read_timeout(Some(READ_TIMEOUT))?;
    let mut reader = BufReader::new(stream.try_clone()?);

    let mut request_line = String::new();
    if reader.read_line(&mut request_line)? == 0 {
        // A connection closed without a request, such as the one `Drop`
        // makes.
        return Ok(());
    }
    let mut parts = request_line.split_whitespace();
    let method = parts.next().unwrap_or_default().to_string();
    let path = parts.next().unwrap_or_default().to_string();

    let mut content_length = 0;
    let mut chunked = false;
    loop {
        let mut line = String::new();
        if reader.read_line(&mut line)? == 0 || line == "\r\n" || line == "\n" {
            break;
        }
        if let Some((name, value)) = line.split_once(':') {
            let (name, value) = (name.trim(), value.trim());
            if name.eq_ignore_ascii_case("content-length") {
                content_length = value.parse().unwrap_or(0);
            } else if name.eq_ignore_ascii_case("transfer-encoding") {
                chunked = value.eq_ignore_ascii_case("chunked");
            }
        }
    }

    let body = if chunked {
        read_chunked(&mut reader)?
    } else {
        let mut bytes = vec![0; content_length.min(MAX_BODY)];
        reader.read_exact(&mut bytes)?;
        String::from_utf8_lossy(&bytes).into_owned()
    };

    let (status, retry_after, delay) = {
        let mut state = lock(state);
        let (status, retry_after) = if state.fail_next > 0 {
            state.fail_next -= 1;
            (503, state.retry_after)
        } else {
            (200, None)
        };
        state.deliveries.push(Delivery {
            method,
            path,
            body,
            status,
            at: Instant::now(),
        });
        (status, retry_after, state.delay)
    };
    // Outside the lock, so the test can still read what has arrived.
    thread::sleep(delay);
    let reason = if status == 200 {
        "OK"
    } else {
        "Service Unavailable"
    };
    let retry_after =
        retry_after.map_or_else(String::new, |secs| format!("Retry-After: {secs}\r\n"));
    let mut stream = reader.into_inner();
    write!(
        stream,
        "HTTP/1.1 {status} {reason}\r\n{retry_after}Content-Length: 0\r\nConnection: close\r\n\r\n"
    )?;
    stream.flush()
}

/// Reads a `Transfer-Encoding: chunked` body to its end.
fn read_chunked(reader: &mut impl BufRead) -> io::Result<String> {
    let mut body = Vec::new();
    loop {
        let mut size_line = String::new();
        reader.read_line(&mut size_line)?;
        let size_hex = size_line.split(';').next().unwrap_or_default().trim();
        let size = usize::from_str_radix(size_hex, 16)
            .map_err(|_| io::Error::new(io::ErrorKind::InvalidData, "bad chunk size"))?;
        if size == 0 || body.len() + size > MAX_BODY {
            return Ok(String::from_utf8_lossy(&body).into_owned());
        }
        let mut chunk = vec![0; size + 2]; // the chunk and its "\r\n"
        reader.read_exact(&mut chunk)?;
        body.extend_from_slice(&chunk[..size]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn records_and_answers_deliveries() {
        let sink = EventSink::start();
        sink.fail_next(1);
        let addr = sink.addr;
        let first = crate::send(addr, "POST", "/events", &[], Some(r#"{"n":1}"#)).unwrap();
        let second = crate::send(addr, "POST", "/events", &[], Some(r#"{"n":2}"#)).unwrap();

        assert_eq!(first.status, 503);
        assert_eq!(second.status, 200);
        let deliveries = sink.deliveries();
        assert_eq!(deliveries.len(), 2);
        assert_eq!(deliveries[0].method, "POST");
        assert_eq!(deliveries[0].path, "/events");
        assert!(!deliveries[0].accepted());
        assert_eq!(sink.accepted_events(), [serde_json::json!({ "n": 2 })]);
    }

    #[test]
    fn a_failure_can_say_when_to_come_back() {
        let sink = EventSink::start();
        sink.fail_next_retry_after(1, 7);
        sink.answer_after(Duration::from_millis(50));
        let started = Instant::now();
        let first = crate::send(sink.addr, "POST", "/events", &[], Some("{}")).unwrap();
        let second = crate::send(sink.addr, "POST", "/events", &[], Some("{}")).unwrap();

        assert_eq!(first.header("Retry-After"), Some("7"));
        assert_eq!(second.header("Retry-After"), None);
        assert!(started.elapsed() >= Duration::from_millis(100));
    }

    #[test]
    fn reads_a_chunked_body() {
        let mut raw: &[u8] = b"4\r\n{\"a\"\r\n3\r\n:1}\r\n0\r\n\r\n";
        assert_eq!(read_chunked(&mut raw).unwrap(), r#"{"a":1}"#);
    }
}
