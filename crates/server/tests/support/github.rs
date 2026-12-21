//! `FakeGitHub`: a stand-in for GitHub's public API behind the
//! `GitHubReader` trait (M4.5 Task 6). The reader tests call it directly,
//! with no socket. The build route tests (Task 7) start the whole server,
//! whose real reader speaks HTTP, so [`FakeGitHub::serve`] puts the same
//! scripted answers behind a listener on 127.0.0.1: no test reaches
//! GitHub.

use std::collections::HashMap;
use std::net::SocketAddr;
use std::sync::{Arc, Mutex};

use axum::Router;
use axum::extract::{OriginalUri, State as AxumState};
use axum::http::{HeaderMap, HeaderValue, StatusCode, header};
use axum::response::{IntoResponse, Response};
use lambdaria_server::build::github::{GitHubAnswer, GitHubError, GitHubReader};
use tokio::net::TcpListener;

/// One request the fake received: the path and the `If-None-Match` sent.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Call {
    pub path: String,
    pub etag: Option<String>,
}

#[derive(Debug, Default)]
struct State {
    /// Path → (body, ETag). A path not here answers 404.
    pages: HashMap<String, (String, String)>,
    /// GitHub's own counter for the server's IP, lowered by every request
    /// (a `304` too, as measured on 2026-12-20).
    remaining: u32,
    /// When GitHub's hour ends, in Unix seconds.
    reset_at: u64,
    calls: Vec<Call>,
}

/// Scripted GitHub. Clones share the same state, so a test keeps one clone
/// to script and inspect while the code under test owns the other.
// Book ch. 11 (test doubles): the fake implements the same trait as the
// real reader, so the rate guard cannot tell them apart; it also records
// what it was asked, which the real GitHub never tells us.
// Book ch. 16 (Arc<Mutex<_>>): the test and the guard share the state.
#[derive(Debug, Clone, Default)]
pub struct FakeGitHub {
    state: Arc<Mutex<State>>,
}

impl FakeGitHub {
    /// A fake whose hour has `remaining` calls left and ends at `reset_at`.
    pub fn new(remaining: u32, reset_at: u64) -> FakeGitHub {
        let fake = FakeGitHub::default();
        fake.set_budget(remaining, reset_at);
        fake
    }

    /// Starts a new hour on GitHub's side.
    pub fn set_budget(&self, remaining: u32, reset_at: u64) {
        let mut state = self.state.lock().unwrap();
        state.remaining = remaining;
        state.reset_at = reset_at;
    }

    /// Serves `body` at `path`, with this `ETag`.
    pub fn page(&self, path: &str, body: &str, etag: &str) {
        self.state
            .lock()
            .unwrap()
            .pages
            .insert(path.to_string(), (body.to_string(), etag.to_string()));
    }

    /// Stops serving `path`: it answers 404 from now on, as for a
    /// repository deleted or made private.
    pub fn forget(&self, path: &str) {
        self.state.lock().unwrap().pages.remove(path);
    }

    /// Every request so far, in order.
    pub fn calls(&self) -> Vec<Call> {
        self.state.lock().unwrap().calls.clone()
    }

    pub fn call_count(&self) -> usize {
        self.state.lock().unwrap().calls.len()
    }

    /// GitHub's own count of calls left.
    pub fn remaining(&self) -> u32 {
        self.state.lock().unwrap().remaining
    }

    /// Serves the scripted answers over HTTP on 127.0.0.1, with GitHub's
    /// headers (`ETag`, `X-RateLimit-Remaining`, `X-RateLimit-Reset`), for
    /// a server whose `github_api_url` points here. Every request is
    /// recorded as with a direct call.
    pub async fn serve(&self) -> SocketAddr {
        // Book ch. 17 (async handlers): the one handler answers every path;
        // it awaits the fake's own `get`, which never waits on anything.
        async fn answer(
            AxumState(fake): AxumState<FakeGitHub>,
            OriginalUri(uri): OriginalUri,
            headers: HeaderMap,
        ) -> Response {
            let path = uri.path_and_query().map_or(uri.path(), |p| p.as_str());
            let etag = headers
                .get(header::IF_NONE_MATCH)
                .and_then(|value| value.to_str().ok());
            let Ok(answer) = fake.get(path, etag).await else {
                return StatusCode::INTERNAL_SERVER_ERROR.into_response();
            };
            let status = StatusCode::from_u16(answer.status).unwrap();
            let mut response = (status, answer.body).into_response();
            let out = response.headers_mut();
            if let Some(etag) = answer.etag {
                out.insert(header::ETAG, HeaderValue::from_str(&etag).unwrap());
            }
            for (name, value) in [
                ("x-ratelimit-remaining", answer.remaining.map(u64::from)),
                ("x-ratelimit-reset", answer.reset_at),
            ] {
                if let Some(value) = value {
                    out.insert(name, HeaderValue::from(value));
                }
            }
            response
        }
        let app = Router::new().fallback(answer).with_state(self.clone());
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
        addr
    }
}

#[allow(
    async_fn_in_trait,
    reason = "the tests use the concrete fake type, so Send is checked on the real future"
)]
impl GitHubReader for FakeGitHub {
    async fn get(&self, path: &str, etag: Option<&str>) -> Result<GitHubAnswer, GitHubError> {
        let mut state = self.state.lock().unwrap();
        state.calls.push(Call {
            path: path.to_string(),
            etag: etag.map(str::to_string),
        });
        state.remaining = state.remaining.saturating_sub(1);
        let (status, body, page_etag) = match state.pages.get(path) {
            Some((_, page_etag)) if etag == Some(page_etag.as_str()) => {
                (304, String::new(), Some(page_etag.clone()))
            }
            Some((body, page_etag)) => (200, body.clone(), Some(page_etag.clone())),
            None => (404, r#"{"message":"Not Found"}"#.to_string(), None),
        };
        Ok(GitHubAnswer {
            status,
            etag: page_etag,
            remaining: Some(state.remaining),
            reset_at: Some(state.reset_at),
            body: body.into_bytes(),
        })
    }
}
