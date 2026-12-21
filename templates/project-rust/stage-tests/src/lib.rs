//! Helpers for the stage suites: start your service and talk to it over
//! real HTTP, the way a client on the network would.
//!
//! The official suites are copied into `stage-tests/tests/` by
//! `scripts/fetch-suites.sh`. Each file there is an integration test, so it
//! sees only this crate's public API, never your service's internals.
//!
//! Two things every service started here gets, whatever its stage:
//! - **A database of its own (stage 3 onwards).** When the tests run with
//!   `DATABASE_URL` set (the CI always sets it), each service gets a fresh,
//!   empty Postgres database, passed to it as its own `DATABASE_URL`, and
//!   dropped when the service stops. Without `DATABASE_URL`, no database is
//!   made and stages 0 to 2 still run.
//! - **A token (stage 4 onwards).** Each service gets `AUTH_SEED_TOKEN`, a
//!   random token for a user named `seed`, and every request sent by
//!   [`Service::get`], [`Service::post`] and friends carries
//!   `Authorization: Bearer <that token>`. A service before stage 4 ignores
//!   both; one from stage 4 accepts them, so the suites of stages 0 to 3
//!   keep passing unchanged. [`Service::request_as`] sends other
//!   credentials, or none.
//!
//! And helpers for later stages:
//! - [`EventSink`] (stage 5): a small HTTP server that receives the events
//!   your service sends and records them.
//! - [`Toxiproxy`] (stage 6): network faults between your service and its
//!   database; [`Service::start_through`] routes the database through it.
//! - The service's output (stage 7): everything it writes to stdout and
//!   stderr is kept line by line ([`Service::stdout_lines`],
//!   [`Service::wait_for_log`]), and [`Service::metrics`] reads
//!   `GET /metrics` with [`Metrics`].
//! - [`project_root`] (stage 8): the folder of your project, to check the
//!   files in it, and [`sections`], which reads the level-2 headings of
//!   `DESIGN.md` (fenced code skipped).
//!
//! These are test helpers, so they panic with a clear message instead of
//! returning errors: a panic is how a Rust test reports a failure.

mod design;
mod metrics;
mod output;
mod sink;
mod toxiproxy;

pub use design::{Section, sections};
pub use metrics::{Metrics, Sample};
pub use sink::{Delivery, EventSink};
pub use toxiproxy::Toxiproxy;

use output::{Output, Stream};

use std::hash::{BuildHasher, RandomState};
use std::io::{self, Read, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::OnceLock;
use std::sync::atomic::{AtomicU64, Ordering};
use std::thread;
use std::time::{Duration, Instant, SystemTime};

/// The package and binary the suites start (see the root `Cargo.toml`).
const SERVICE: &str = "ticket-service";

/// How long the service may take to answer `GET /health` after it starts.
const STARTUP_TIMEOUT: Duration = Duration::from_secs(30);

/// How long one request may take before it counts as a failure.
const REQUEST_TIMEOUT: Duration = Duration::from_secs(10);

/// How long [`Service::wait_for_log`] waits for a log line.
const LOG_TIMEOUT: Duration = Duration::from_secs(10);

/// The variable that names the Postgres server, for the tests and (with a
/// database of its own) for the service.
pub const DATABASE_URL: &str = "DATABASE_URL";

/// The variable that gives the service the seed user's token (stage 4).
pub const AUTH_SEED_TOKEN: &str = "AUTH_SEED_TOKEN";

/// The variable that tells the service where to send its events
/// (stage 5): the URL of an [`EventSink`].
pub const EVENT_SINK_URL: &str = "EVENT_SINK_URL";

/// Your service, running as its own process on a free local port.
///
/// The process is stopped when this value goes out of scope, even when the
/// test fails half-way. A `&Service` can be shared by several threads (for
/// example inside `std::thread::scope`) to send requests at the same time.
pub struct Service {
    child: Child,
    addr: SocketAddr,
    seed_token: String,
    stdout: Output,
    stderr: Output,
    // Fields are dropped after `Drop::drop` below has stopped the process,
    // so the database goes away only once nothing is connected to it.
    _database: Option<TestDatabase>,
}

/// Which credentials a request carries (stage 4).
#[derive(Debug, Clone, Copy)]
pub enum Auth<'a> {
    /// The seed user's token: what every plain request method sends.
    Seed,
    /// `Authorization: Bearer <token>`.
    Bearer(&'a str),
    /// The `Authorization` header exactly as given, for example `Basic x`.
    Raw(&'a str),
    /// No `Authorization` header at all.
    None,
}

impl Service {
    /// Builds the service (once per test run), starts it and waits until
    /// `GET /health` answers. With `DATABASE_URL` set, the service gets a
    /// fresh database of its own.
    pub fn start() -> Service {
        Service::start_with_env(&[])
    }

    /// Like [`Service::start`], with extra environment variables for the
    /// service process.
    pub fn start_with_env(vars: &[(&str, &str)]) -> Service {
        match TestDatabase::create_if_configured() {
            Some(database) => {
                let mut service = Service::spawn(Some(database.url()), database.seed_token(), vars);
                service._database = Some(database);
                service
            }
            None => Service::spawn(None, &random_hex(), vars),
        }
    }

    /// Starts the service on a database the test owns, for example to stop
    /// the service and start it again on the same data. The seed token
    /// belongs to the database, so it stays the same across restarts.
    pub fn start_on(database: &TestDatabase) -> Service {
        Service::start_on_with_env(database, &[])
    }

    /// Like [`Service::start_on`], with extra environment variables.
    pub fn start_on_with_env(database: &TestDatabase, vars: &[(&str, &str)]) -> Service {
        Service::spawn(Some(database.url()), database.seed_token(), vars)
    }

    /// Starts the service on a fresh database that it reaches through
    /// Toxiproxy (stage 6), so the test can slow down or break that
    /// connection. Needs `DATABASE_URL`, like [`TestDatabase::create`].
    pub fn start_through(proxy: &Toxiproxy, vars: &[(&str, &str)]) -> Service {
        let database = TestDatabase::create();
        let url = with_server(database.url(), proxy.database_addr());
        let mut service = Service::spawn(Some(&url), database.seed_token(), vars);
        service._database = Some(database);
        service
    }

    fn spawn(database_url: Option<&str>, seed_token: &str, vars: &[(&str, &str)]) -> Service {
        let port = free_port();
        let mut command = Command::new(service_binary());
        command
            .env("PORT", port.to_string())
            .env(AUTH_SEED_TOKEN, seed_token);
        if let Some(url) = database_url {
            command.env(DATABASE_URL, url);
        }
        let mut child = command
            .envs(vars.iter().copied())
            .stdin(Stdio::null())
            // Both streams come to this process, so the suites can read
            // the service's logs (stage 7).
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap_or_else(|e| panic!("could not start {SERVICE}: {e}"));
        // Book ch. 6.1 (Option): `take` moves each pipe out of `child`, into
        // its reader thread, and leaves `None`; `child` keeps the process.
        let stdout = Output::capture(child.stdout.take().expect("piped stdout"), Stream::Stdout);
        let stderr = Output::capture(child.stderr.take().expect("piped stderr"), Stream::Stderr);
        let mut service = Service {
            child,
            addr: SocketAddr::from(([127, 0, 0, 1], port)),
            seed_token: seed_token.to_string(),
            stdout,
            stderr,
            _database: None,
        };
        service.wait_until_healthy();
        service
    }

    /// The address the service listens on, for example `127.0.0.1:41234`.
    pub fn addr(&self) -> SocketAddr {
        self.addr
    }

    /// The seed user's token, the one plain requests carry.
    pub fn seed_token(&self) -> &str {
        &self.seed_token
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
        self.request_as(Auth::Seed, method, path, headers, json_body)
    }

    /// Sends a request with the given credentials instead of the seed
    /// user's token.
    pub fn request_as(
        &self,
        auth: Auth<'_>,
        method: &str,
        path: &str,
        headers: &[(&str, &str)],
        json_body: Option<&str>,
    ) -> Response {
        let authorization = match auth {
            Auth::Seed => Some(format!("Bearer {}", self.seed_token)),
            Auth::Bearer(token) => Some(format!("Bearer {token}")),
            Auth::Raw(value) => Some(value.to_string()),
            Auth::None => None,
        };
        let mut all: Vec<(&str, &str)> = Vec::new();
        if let Some(value) = &authorization {
            all.push(("Authorization", value));
        }
        all.extend_from_slice(headers);
        send(self.addr, method, path, &all, json_body)
            .unwrap_or_else(|e| panic!("{method} {path} failed: {e}"))
    }

    /// Every line the service wrote to stdout so far, without the line
    /// ending (stage 7: its log lines).
    pub fn stdout_lines(&self) -> Vec<String> {
        self.stdout.lines()
    }

    /// Every line the service wrote to stderr so far.
    pub fn stderr_lines(&self) -> Vec<String> {
        self.stderr.lines()
    }

    /// The stdout lines that are JSON objects, parsed; other lines are
    /// left out.
    pub fn log_records(&self) -> Vec<serde_json::Value> {
        self.stdout_lines()
            .iter()
            .filter_map(|line| serde_json::from_str::<serde_json::Value>(line).ok())
            .filter(serde_json::Value::is_object)
            .collect()
    }

    /// Waits until a stdout line is a JSON object that `matches` accepts,
    /// and returns it; fails the test after 10 s, naming `what` it waited
    /// for. A log line may arrive a moment after the answer it describes.
    pub fn wait_for_log(
        &self,
        what: &str,
        matches: impl Fn(&serde_json::Value) -> bool,
    ) -> serde_json::Value {
        let deadline = Instant::now() + LOG_TIMEOUT;
        loop {
            if let Some(record) = self.log_records().into_iter().find(|r| matches(r)) {
                return record;
            }
            if Instant::now() >= deadline {
                panic!(
                    "waited {} s for a log line with {what}; stdout had:\n{}",
                    LOG_TIMEOUT.as_secs(),
                    self.stdout_lines().join("\n")
                );
            }
            thread::sleep(Duration::from_millis(50));
        }
    }

    /// Sends `GET /metrics` without a token and reads the answer (stage 7);
    /// fails the test unless it is `200` in the Prometheus text format.
    pub fn metrics(&self) -> Metrics {
        let response = self.request_as(Auth::None, "GET", "/metrics", &[], None);
        assert_eq!(
            response.status, 200,
            "GET /metrics without a token: {}",
            response.body
        );
        Metrics::parse(&response.body)
            .unwrap_or_else(|e| panic!("GET /metrics is not the Prometheus text format: {e}"))
    }

    fn wait_until_healthy(&mut self) {
        let deadline = Instant::now() + STARTUP_TIMEOUT;
        loop {
            // The process ended on its own: no point in waiting longer.
            if let Ok(Some(status)) = self.child.try_wait() {
                // A moment for the reader threads to get the last lines.
                thread::sleep(Duration::from_millis(200));
                panic!(
                    "{SERVICE} exited before answering GET /health ({status}); stderr:\n{}",
                    self.stderr_lines().join("\n")
                );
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

/// A fresh, empty Postgres database on the server `DATABASE_URL` names,
/// dropped when this value goes out of scope (stage 3 onwards).
pub struct TestDatabase {
    admin_url: String,
    name: String,
    url: String,
    seed_token: String,
}

impl TestDatabase {
    /// Makes a new database; panics when `DATABASE_URL` is not set.
    pub fn create() -> TestDatabase {
        TestDatabase::create_if_configured().unwrap_or_else(|| {
            panic!(
                "this suite needs Postgres: start it with `docker compose up -d postgres` \
                 and set {DATABASE_URL}=postgres://tickets:tickets-local@localhost:5432/tickets"
            )
        })
    }

    /// Makes a new database when `DATABASE_URL` is set, else `None`.
    fn create_if_configured() -> Option<TestDatabase> {
        let admin_url = std::env::var(DATABASE_URL)
            .ok()
            .filter(|url| !url.is_empty())?;
        // Letters and digits only, so the name needs no quoting rules.
        let name = format!("stage_tests_{}", random_hex());
        let url = with_database(&admin_url, &name);
        let mut admin = connect(&admin_url);
        admin
            .batch_execute(&format!("CREATE DATABASE {name}"))
            .unwrap_or_else(|e| panic!("could not create the database {name}: {e}"));
        Some(TestDatabase {
            admin_url,
            name,
            url,
            seed_token: random_hex(),
        })
    }

    /// The URL of this database, the `DATABASE_URL` its services get.
    pub fn url(&self) -> &str {
        &self.url
    }

    /// The seed user's token of every service started on this database.
    pub fn seed_token(&self) -> &str {
        &self.seed_token
    }

    /// A new connection to this database, to look at what the service
    /// stored.
    pub fn connect(&self) -> postgres::Client {
        connect(&self.url)
    }
}

impl Drop for TestDatabase {
    fn drop(&mut self) {
        // `WITH (FORCE)` closes connections still open (a service that did
        // not stop yet). Errors are ignored: a leftover test database is
        // harmless, and a panic inside `drop` would hide the real failure.
        if let Ok(mut admin) = postgres::Client::connect(&self.admin_url, postgres::NoTls) {
            let _ = admin.batch_execute(&format!(
                "DROP DATABASE IF EXISTS {} WITH (FORCE)",
                self.name
            ));
        }
    }
}

fn connect(url: &str) -> postgres::Client {
    postgres::Client::connect(url, postgres::NoTls)
        .unwrap_or_else(|e| panic!("could not connect to Postgres at {DATABASE_URL}: {e}"))
}

/// The same server URL with another database name:
/// `postgres://u:p@host:5432/tickets?x=1` becomes `.../<name>?x=1`.
fn with_database(url: &str, name: &str) -> String {
    let (main, query) = match url.split_once('?') {
        Some((main, query)) => (main, Some(query)),
        None => (url, None),
    };
    // The path starts at the first `/` after `scheme://`.
    let authority_start = main.find("://").map_or(0, |i| i + 3);
    let server = match main[authority_start..].find('/') {
        Some(slash) => &main[..authority_start + slash],
        None => main,
    };
    match query {
        Some(query) => format!("{server}/{name}?{query}"),
        None => format!("{server}/{name}"),
    }
}

/// The same URL with another `host:port`:
/// `postgres://u:p@localhost:5432/db?x=1` becomes `postgres://u:p@<addr>/db?x=1`.
fn with_server(url: &str, addr: &str) -> String {
    let authority_start = url.find("://").map_or(0, |i| i + 3);
    let rest = &url[authority_start..];
    let authority_end = rest.find(['/', '?']).unwrap_or(rest.len());
    let authority = &rest[..authority_end];
    // Keep `user:password@` when there is one.
    let credentials = match authority.rfind('@') {
        Some(at) => &authority[..=at],
        None => "",
    };
    format!(
        "{}{credentials}{addr}{}",
        &url[..authority_start],
        &rest[authority_end..]
    )
}

/// The root folder of your project (where `Cargo.toml` and `stages/` are),
/// for checks on the files in it (stage 8).
pub fn project_root() -> &'static Path {
    // This crate lives in `<project>/stage-tests`.
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("stage-tests is inside the project")
}

/// 32 lowercase hex characters, different on every call: names for test
/// databases, seed tokens and trace ids in the suites. Not for real
/// secrets, only for telling tests apart.
pub fn random_hex() -> String {
    static CALLS: AtomicU64 = AtomicU64::new(0);
    let call = CALLS.fetch_add(1, Ordering::Relaxed);
    let nanos = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_nanos());
    // `RandomState` is seeded at random by the standard library (it keeps
    // `HashMap` safe from crafted keys); two of them give 128 bits.
    let input = (std::process::id(), call, nanos);
    let high = RandomState::new().hash_one(input);
    let low = RandomState::new().hash_one(input);
    format!("{high:016x}{low:016x}")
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
        let output = Command::new(cargo)
            .current_dir(project_root())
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
    // A service may refuse a body that is too large (`413`) and close the
    // connection before reading all of it; the write then fails, yet the
    // answer is already on its way. So a failed write is reported only
    // when no answer arrives at all. `read_to_end` keeps the bytes read
    // before an error, such as a reset right after the answer.
    let written = stream.write_all(request.as_bytes());

    let mut raw = Vec::new();
    let read = stream.read_to_end(&mut raw);
    if raw.is_empty() {
        written?;
        read?;
    }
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
    fn swaps_the_database_name_in_a_url() {
        assert_eq!(
            with_database("postgres://u:p@localhost:5432/tickets", "t1"),
            "postgres://u:p@localhost:5432/t1"
        );
        assert_eq!(
            with_database("postgres://u@db/tickets?sslmode=disable", "t1"),
            "postgres://u@db/t1?sslmode=disable"
        );
        assert_eq!(
            with_database("postgres://localhost", "t1"),
            "postgres://localhost/t1"
        );
    }

    #[test]
    fn swaps_the_server_in_a_url() {
        assert_eq!(
            with_server("postgres://u:p@localhost:5432/t1", "127.0.0.1:15432"),
            "postgres://u:p@127.0.0.1:15432/t1"
        );
        assert_eq!(
            with_server("postgres://db/t1?sslmode=disable", "127.0.0.1:15432"),
            "postgres://127.0.0.1:15432/t1?sslmode=disable"
        );
    }

    #[test]
    fn random_names_differ() {
        let (a, b) = (random_hex(), random_hex());
        assert_ne!(a, b);
        assert_eq!(a.len(), 32);
        assert!(a.chars().all(|c| c.is_ascii_hexdigit()));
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
