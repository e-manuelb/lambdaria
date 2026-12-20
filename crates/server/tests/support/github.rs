//! `FakeGitHub`: a stand-in for GitHub's public API behind the
//! `GitHubReader` trait (M4.5 Task 6). No socket at all: the build mode
//! tests script the answers here, and only `real_reader_against_mock_server`
//! talks HTTP, to a mock on 127.0.0.1.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use lambdaria_server::build::github::{GitHubAnswer, GitHubError, GitHubReader};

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
