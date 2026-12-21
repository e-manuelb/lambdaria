//! Network faults between your service and Postgres (stage 6), through the
//! Toxiproxy of `docker-compose.yml`.
//!
//! Toxiproxy is a TCP proxy with an HTTP API. The helpers make one proxy
//! named `postgres`: it listens on port 15432 and forwards to the Postgres
//! server. A service started with [`crate::Service::start_through`] gets a
//! `DATABASE_URL` that goes through that port, so every byte between the
//! service and its database passes the proxy, and the test can add
//! "toxics" to it: latency, a connection reset, a connection that stops
//! answering.
//!
//! Settings (environment variables, all optional):
//! - `TOXIPROXY_URL`: the API, default `http://127.0.0.1:8474`.
//! - `TOXIPROXY_UPSTREAM`: where the proxy forwards, as Toxiproxy sees it,
//!   default `postgres:5432` (the Postgres of the same docker compose).
//!   With a Postgres running on your machine instead, use
//!   `host.docker.internal:5432`.

use std::net::{SocketAddr, ToSocketAddrs};
use std::sync::{Mutex, MutexGuard};
use std::thread;
use std::time::{Duration, Instant};

use serde_json::{Value, json};

use crate::Response;

/// The name of the proxy the helpers manage.
const PROXY: &str = "postgres";

/// Where the proxy listens inside its container, and where the tests reach
/// it (the port docker-compose.yml publishes).
const LISTEN: &str = "0.0.0.0:15432";
const PROXIED_ADDR: &str = "127.0.0.1:15432";

const DEFAULT_API: &str = "http://127.0.0.1:8474";
const DEFAULT_UPSTREAM: &str = "postgres:5432";

/// How long the API may take to come up (right after `docker compose up`).
const API_TIMEOUT: Duration = Duration::from_secs(20);

/// Every test of a run shares the one proxy, so only one test at a time
/// may hold it; the others wait here.
///
/// Book ch. 16.3 (Mutex): a `static` lock, shared by the test threads of
/// the suite. The guard it gives out lives inside [`Toxiproxy`], so the
/// next test starts when the previous one's `Toxiproxy` is dropped.
static PROXY_LOCK: Mutex<()> = Mutex::new(());

/// The `postgres` proxy, all to this test until dropped. It starts with no
/// toxic, and every toxic is removed again on drop.
pub struct Toxiproxy {
    api: SocketAddr,
    _turn: MutexGuard<'static, ()>,
}

impl Toxiproxy {
    /// Waits for this test's turn, then makes sure the proxy exists,
    /// forwards to the right place and has no toxic.
    pub fn start() -> Toxiproxy {
        // A test that failed while holding the lock poisons it; the proxy
        // is reset below anyway, so the next test can go on.
        let turn = PROXY_LOCK
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let proxy = Toxiproxy {
            api: api_addr(),
            _turn: turn,
        };
        proxy.wait_for_api();
        let upstream = std::env::var("TOXIPROXY_UPSTREAM")
            .ok()
            .filter(|value| !value.is_empty())
            .unwrap_or_else(|| DEFAULT_UPSTREAM.to_string());
        // `/populate` creates the proxy, or replaces one with other settings.
        let config = json!([{
            "name": PROXY,
            "listen": LISTEN,
            "upstream": upstream,
            "enabled": true,
        }]);
        proxy.call("POST", "/populate", Some(&config), &[200, 201]);
        proxy.reset();
        proxy
    }

    /// The `host:port` to reach Postgres through the proxy.
    pub fn database_addr(&self) -> &'static str {
        PROXIED_ADDR
    }

    /// Adds a toxic to the answers coming back from Postgres. `kind` is a
    /// Toxiproxy toxic type (`latency`, `reset_peer`, `timeout`, ...) and
    /// `attributes` its settings, for example `{"latency": 3000}`.
    pub fn add_toxic(&self, name: &str, kind: &str, attributes: Value) {
        let toxic = json!({
            "name": name,
            "type": kind,
            "stream": "downstream",
            "toxicity": 1.0,
            "attributes": attributes,
        });
        self.call(
            "POST",
            &format!("/proxies/{PROXY}/toxics"),
            Some(&toxic),
            &[200],
        );
    }

    /// Removes one toxic: the connection is healthy again.
    pub fn remove_toxic(&self, name: &str) {
        self.call(
            "DELETE",
            &format!("/proxies/{PROXY}/toxics/{name}"),
            None,
            &[204],
        );
    }

    /// Removes every toxic and turns every proxy back on.
    fn reset(&self) {
        self.call("POST", "/reset", None, &[204]);
    }

    fn wait_for_api(&self) {
        let deadline = Instant::now() + API_TIMEOUT;
        loop {
            match crate::send(self.api, "GET", "/version", &[], None) {
                Ok(response) if response.status == 200 => return,
                _ if Instant::now() >= deadline => panic!(
                    "Toxiproxy does not answer at {}: start it with \
                     `docker compose up -d toxiproxy` (see stages/6/README.md)",
                    self.api
                ),
                _ => thread::sleep(Duration::from_millis(200)),
            }
        }
    }

    fn call(&self, method: &str, path: &str, body: Option<&Value>, ok: &[u16]) -> Response {
        let body = body.map(Value::to_string);
        let response = crate::send(self.api, method, path, &[], body.as_deref())
            .unwrap_or_else(|e| panic!("Toxiproxy {method} {path} failed: {e}"));
        assert!(
            ok.contains(&response.status),
            "Toxiproxy {method} {path} answered {}: {}",
            response.status,
            response.body
        );
        response
    }
}

impl Drop for Toxiproxy {
    fn drop(&mut self) {
        // Ignored on failure: a panic inside `drop` would hide the test's
        // own failure, and the next test resets the proxy anyway.
        let _ = crate::send(self.api, "POST", "/reset", &[], None);
    }
}

/// The API address from `TOXIPROXY_URL` (`http://host:port`).
fn api_addr() -> SocketAddr {
    let url = std::env::var("TOXIPROXY_URL")
        .ok()
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| DEFAULT_API.to_string());
    let host_port = url
        .trim_start_matches("http://")
        .trim_end_matches('/')
        .to_string();
    host_port
        .to_socket_addrs()
        .ok()
        .and_then(|mut addrs| addrs.next())
        .unwrap_or_else(|| panic!("TOXIPROXY_URL={url} is not http://host:port"))
}
