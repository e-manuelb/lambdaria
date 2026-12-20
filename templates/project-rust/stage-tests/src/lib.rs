//! Helpers for the stage suites: start your service and talk to it over
//! real HTTP, the way a client on the network would.
//!
//! The official suites are copied into `stage-tests/tests/` by
//! `scripts/fetch-suites.sh`. Each file there is an integration test, so it
//! sees only this crate's public API, never your service's internals.
//!
//! These are test helpers, so they panic with a clear message instead of
//! returning errors: a panic is how a Rust test reports a failure.

use std::io::{self, Read, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::OnceLock;
use std::thread;
use std::time::{Duration, Instant};

/// The package and binary the suites start (see the root `Cargo.toml`).
const SERVICE: &str = "ticket-service";

/// How long the service may take to answer `GET /health` after it starts.
const STARTUP_TIMEOUT: Duration = Duration::from_secs(30);

/// How long one request may take before it counts as a failure.
const REQUEST_TIMEOUT: Duration = Duration::from_secs(10);

/// Your service, running as its own process on a free local port.
///
/// The process is stopped when this value goes out of scope, even when the
/// test fails half-way. A `&Service` can be shared by several threads (for
/// example inside `std::thread::scope`) to send requests at the same time.
pub struct Service {
    child: Child,
    addr: SocketAddr,
}

impl Service {
    /// Builds the service (once per test run), starts it and waits until
    /// `GET /health` answers.
    pub fn start() -> Service {
        Service::start_with_env(&[])
    }

    /// Like [`Service::start`], with extra environment variables for the
    /// service process (for example `DATABASE_URL` in later stages).
    pub fn start_with_env(vars: &[(&str, &str)]) -> Service {
        let port = free_port();
        let child = Command::new(service_binary())
            .env("PORT", port.to_string())
            .envs(vars.iter().copied())
            .stdin(Stdio::null())
            .spawn()
            .unwrap_or_else(|e| panic!("could not start {SERVICE}: {e}"));
        let mut service = Service {
            child,
            addr: SocketAddr::from(([127, 0, 0, 1], port)),
        };
        service.wait_until_healthy();
        service
    }

    /// The address the service listens on, for example `127.0.0.1:41234`.
    pub fn addr(&self) -> SocketAddr {
        self.addr
    }

    /// Sends `GET <path>` and returns the answer.
    pub fn get(&self, path: &str) -> Response {
        self.request("GET", path, None)
    }

    /// Sends `POST <path>` with a JSON body and returns the answer.
    pub fn post(&self, path: &str, json_body: &str) -> Response {
        self.request("POST", path, Some(json_body))
    }

    /// Sends `PATCH <path>` with a JSON body and returns the answer.
    pub fn patch(&self, path: &str, json_body: &str) -> Response {
        self.request("PATCH", path, Some(json_body))
    }

    /// Sends `DELETE <path>` and returns the answer.
    pub fn delete(&self, path: &str) -> Response {
        self.request("DELETE", path, None)
    }

    /// Sends a request with an optional JSON body and returns the answer.
    pub fn request(&self, method: &str, path: &str, json_body: Option<&str>) -> Response {
        self.request_with_headers(method, path, &[], json_body)
    }

    /// Like [`Service::request`], with extra request headers (for example
    /// `Idempotency-Key`).
    pub fn request_with_headers(
        &self,
        method: &str,
        path: &str,
        headers: &[(&str, &str)],
        json_body: Option<&str>,
    ) -> Response {
        send(self.addr, method, path, headers, json_body)
            .unwrap_or_else(|e| panic!("{method} {path} failed: {e}"))
    }

    fn wait_until_healthy(&mut self) {
        let deadline = Instant::now() + STARTUP_TIMEOUT;
        loop {
            // The process ended on its own: no point in waiting longer.
            if let Ok(Some(status)) = self.child.try_wait() {
                panic!("{SERVICE} exited before answering GET /health ({status})");
            }
            if let Ok(response) = send(self.addr, "GET", "/health", &[], None)
                && response.status == 200
            {
                return;
            }
            if Instant::now() >= deadline {
                panic!(
                    "{SERVICE} did not answer GET /health with 200 within {} s",
                    STARTUP_TIMEOUT.as_secs()
                );
            }
            thread::sleep(Duration::from_millis(100));
        }
    }
}

// Book ch. 15.3 (the Drop trait): Rust calls `drop` when a `Service` goes
// out of scope, including while a failed assertion unwinds the test, so no
// service process is left running after the suite.
impl Drop for Service {
    fn drop(&mut self) {
        // Errors are ignored on purpose: the process may have exited already.
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// An HTTP answer: the status code, the headers and the body as text.
#[derive(Debug)]
pub struct Response {
    pub status: u16,
    pub headers: Vec<(String, String)>,
    pub body: String,
}

impl Response {
    /// The value of a header, matched without regard to case.
    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers
            .iter()
            .find(|(key, _)| key.eq_ignore_ascii_case(name))
            .map(|(_, value)| value.as_str())
    }

    /// The body parsed as JSON; panics (fails the test) if it is not JSON.
    pub fn json(&self) -> serde_json::Value {
        serde_json::from_str(&self.body)
            .unwrap_or_else(|e| panic!("the body is not JSON ({e}): {}", self.body))
    }
}

/// Builds the service binary once per test run and returns its path.
///
/// A test in one package cannot ask Cargo for another package's binary
/// (`CARGO_BIN_EXE_<name>` exists only inside the same package), so this
/// runs `cargo build` itself and reads the binary's path from Cargo's JSON
/// messages. Nothing is rebuilt if the binary is already up to date.
fn service_binary() -> &'static Path {
    // `OnceLock`: the tests of a suite run on several threads; the first
    // one builds, the others wait for it and reuse the path.
    static BINARY: OnceLock<PathBuf> = OnceLock::new();
    BINARY.get_or_init(|| {
        // Cargo sets `CARGO` for the tests it runs, so the same Cargo (and
        // toolchain) builds the service.
        let cargo = std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
        // This crate lives in `<workspace>/stage-tests`.
        let workspace = Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .expect("stage-tests is inside the workspace");
        let output = Command::new(cargo)
            .current_dir(workspace)
            .args(["build", "--package", SERVICE, "--bin", SERVICE])
            // Prints compiler errors for people (on stderr) and one JSON
            // object per line for us (on stdout).
            .arg("--message-format=json-render-diagnostics")
            .stderr(Stdio::inherit())
            .output()
            .unwrap_or_else(|e| panic!("could not run cargo build: {e}"));
        assert!(output.status.success(), "cargo build of {SERVICE} failed");
        executable_path(&String::from_utf8_lossy(&output.stdout))
            .unwrap_or_else(|| panic!("cargo build did not report the {SERVICE} binary"))
    })
}

/// Finds the service binary in Cargo's JSON messages, one per line.
fn executable_path(messages: &str) -> Option<PathBuf> {
    messages
        .lines()
        .filter_map(|line| serde_json::from_str::<serde_json::Value>(line).ok())
        .filter(|message| message["target"]["name"] == SERVICE)
        .find_map(|message| message["executable"].as_str().map(PathBuf::from))
}

/// Asks the operating system for a port no one uses right now.
fn free_port() -> u16 {
    // Port 0 means "any free port"; the listener is closed at the end of
    // this function, and the service takes the port right after.
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind a free local port");
    listener
        .local_addr()
        .expect("read the local address")
        .port()
}

/// Sends one HTTP/1.1 request on a new connection and reads the answer.
///
/// `Connection: close` asks the server to close the connection after the
/// answer, so the whole answer is everything read until the end.
fn send(
    addr: SocketAddr,
    method: &str,
    path: &str,
    headers: &[(&str, &str)],
    json_body: Option<&str>,
) -> io::Result<Response> {
    let mut stream = TcpStream::connect_timeout(&addr, REQUEST_TIMEOUT)?;
    stream.set_read_timeout(Some(REQUEST_TIMEOUT))?;
    stream.set_write_timeout(Some(REQUEST_TIMEOUT))?;

    let mut request = format!("{method} {path} HTTP/1.1\r\nHost: {addr}\r\nConnection: close\r\n");
    for (name, value) in headers {
        request.push_str(&format!("{name}: {value}\r\n"));
    }
    if let Some(body) = json_body {
        request.push_str("Content-Type: application/json\r\n");
        request.push_str(&format!("Content-Length: {}\r\n", body.len()));
    }
    request.push_str("\r\n");
    request.push_str(json_body.unwrap_or(""));
    stream.write_all(request.as_bytes())?;

    let mut raw = Vec::new();
    stream.read_to_end(&mut raw)?;
    parse_response(&raw)
}

/// Splits a raw HTTP/1.1 answer into status, headers and body.
fn parse_response(raw: &[u8]) -> io::Result<Response> {
    let invalid = |what: &str| io::Error::new(io::ErrorKind::InvalidData, what.to_string());

    let text = String::from_utf8_lossy(raw);
    let (head, body) = text
        .split_once("\r\n\r\n")
        .ok_or_else(|| invalid("the answer has no end of headers"))?;
    let mut lines = head.lines();
    // The status line looks like `HTTP/1.1 200 OK`.
    let status = lines
        .next()
        .and_then(|line| line.split_whitespace().nth(1))
        .and_then(|code| code.parse().ok())
        .ok_or_else(|| invalid("the answer has no status code"))?;
    let headers: Vec<(String, String)> = lines
        .filter_map(|line| line.split_once(':'))
        .map(|(key, value)| (key.trim().to_string(), value.trim().to_string()))
        .collect();

    let mut response = Response {
        status,
        headers,
        body: body.to_string(),
    };
    if response
        .header("transfer-encoding")
        .is_some_and(|value| value.eq_ignore_ascii_case("chunked"))
    {
        response.body = decode_chunked(body).ok_or_else(|| invalid("bad chunked body"))?;
    }
    Ok(response)
}

/// Joins a `Transfer-Encoding: chunked` body: each chunk is its size in
/// hexadecimal on a line, then that many bytes; a size of 0 ends the body.
fn decode_chunked(mut rest: &str) -> Option<String> {
    let mut body = String::new();
    loop {
        let (size_line, after) = rest.split_once("\r\n")?;
        // A size may carry extensions after `;`, which are ignored.
        let size_hex = size_line.split(';').next()?.trim();
        let size = usize::from_str_radix(size_hex, 16).ok()?;
        if size == 0 {
            return Some(body);
        }
        body.push_str(after.get(..size)?);
        rest = after.get(size..)?.strip_prefix("\r\n")?;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_a_plain_answer() {
        let raw = b"HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: 15\r\n\r\n{\"status\":\"ok\"}";
        let response = parse_response(raw).unwrap();
        assert_eq!(response.status, 200);
        assert_eq!(response.header("Content-Type"), Some("application/json"));
        assert_eq!(response.json(), serde_json::json!({ "status": "ok" }));
    }

    #[test]
    fn joins_a_chunked_body() {
        let raw = b"HTTP/1.1 200 OK\r\ntransfer-encoding: chunked\r\n\r\n4\r\nWiki\r\n5;x=1\r\npedia\r\n0\r\n\r\n";
        assert_eq!(parse_response(raw).unwrap().body, "Wikipedia");
    }

    #[test]
    fn refuses_an_answer_without_a_status() {
        assert!(parse_response(b"garbage").is_err());
    }

    #[test]
    fn a_service_can_be_shared_between_threads() {
        // Book ch. 16.4 (Send and Sync): suites send parallel requests
        // through one `&Service`, which needs `Service: Sync`.
        fn assert_sync<T: Sync>() {}
        assert_sync::<Service>();
    }

    #[test]
    fn finds_the_binary_in_cargo_messages() {
        let messages = concat!(
            r#"{"reason":"compiler-artifact","target":{"name":"axum"},"executable":null}"#,
            "\n",
            r#"{"reason":"compiler-artifact","target":{"name":"ticket-service"},"executable":"/t/debug/ticket-service"}"#,
            "\n",
            r#"{"reason":"build-finished","success":true}"#,
        );
        assert_eq!(
            executable_path(messages),
            Some(PathBuf::from("/t/debug/ticket-service"))
        );
    }
}
