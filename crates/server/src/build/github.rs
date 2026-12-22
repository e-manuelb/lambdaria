//! Reading GitHub's public API for build mode (M4.5 Task 6, build mode
//! spec §5, ADR 042), with no token.
//!
//! Without a token every call from the server shares GitHub's 60 requests
//! per hour for its IP, so every call goes through a [`RateGuard`]:
//!
//! - a reserve of [`RESERVE`] calls per hour is never spent; a call that
//!   would spend it is refused with [`GitHubError::GitHubBusy`], naming the
//!   end of GitHub's hour;
//! - a check ([`CALLS_PER_CHECK`] calls, or [`CALLS_WITH_ISSUES`] while an
//!   incident waits for its issue) holds all its calls up front in a [`Permit`], so it never stops halfway;
//! - one check per account every [`CHECK_INTERVAL`] ([`GitHubError::TooSoon`]);
//! - an ETag cache: a repeated request sends `If-None-Match`, and a `304`
//!   reuses the body kept from the last `200`.
//!
//! The budget always comes from the `X-RateLimit-Remaining` of the latest
//! answer, a `304` included: measured on 2026-12-20, an unauthenticated
//! `304` costs a call like any other (ADR 042).
//!
//! **On demand only:** nothing here runs on a timer or in a background
//! task; GitHub is called only when a player's request asks for it.
//!
//! Logs carry counts and budget numbers only, never an account id, a
//! GitHub login, a repository name or a URL path.

use std::collections::{HashMap, VecDeque};
use std::fmt;
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Duration;

use axum::body::Bytes;
use axum::http::{HeaderMap, Request, header};
use http_body_util::Full;
use lambdaria_shared::build::{CheckRun, INCIDENT_LABEL_PREFIX, marked_incidents};
use lambdaria_shared::url::percent_encode;
use serde::Deserialize;
use serde::de::DeserializeOwned;
use tokio::time::Instant;

use crate::clock::Clock;
use crate::http_client::{HttpClient, HttpError};

/// GitHub's hourly limit for unauthenticated calls from one IP.
pub const HOURLY_LIMIT: u32 = 60;
/// Calls per hour the guard never spends, kept for whatever else shares
/// the IP and for GitHub's own counting drifting from ours.
pub const RESERVE: u32 = 10;
/// The most calls a check of the stages makes: the repository, its check
/// runs and the workflow runs of the head commit.
pub const CALLS_PER_CHECK: u32 = 3;
/// The same with the issues, read only while the project has an incident
/// offered or open (spec §9).
pub const CALLS_WITH_ISSUES: u32 = CALLS_PER_CHECK + 1;
/// The shortest time between two checks by the same account.
pub const CHECK_INTERVAL: Duration = Duration::from_secs(120);
/// The most URLs the ETag cache keeps.
pub const MAX_CACHED_URLS: usize = 1_000;
/// The largest answer read from GitHub. A page of 100 issues or check runs
/// is a few hundred KB.
const MAX_ANSWER_BYTES: usize = 1024 * 1024;
/// How long the guard waits for GitHub's hour to end when no answer has
/// named its end yet.
const HOUR: Duration = Duration::from_secs(60 * 60);

/// Why a call to GitHub did not give an answer to use.
///
/// The first three are the guard's own refusals: GitHub was not called.
/// The variants carry no request data and no text from GitHub, so printing
/// one never leaks a repository name.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GitHubError {
    /// The hour's budget is down to the reserve; it comes back at
    /// `retry_at` (Unix seconds, from `X-RateLimit-Reset`).
    GitHubBusy { retry_at: u64 },
    /// This account checked less than [`CHECK_INTERVAL`] ago; it may again
    /// at `retry_at` (Unix seconds).
    TooSoon { retry_at: u64 },
    /// The permit's calls are all spent (a bug in the caller: it held
    /// fewer calls than it makes).
    NoCallsLeft,
    /// GitHub answered `404`: no such repository, or it is private.
    NotFound,
    /// GitHub answered with this other status.
    Status(u16),
    /// No answer within the client's timeout.
    Timeout,
    /// The connection or the TLS handshake failed.
    Network,
    /// The answer was too big, not JSON, or missing a field.
    BadAnswer,
}

impl fmt::Display for GitHubError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            GitHubError::GitHubBusy { retry_at } => {
                write!(f, "GitHub budget at the reserve until {retry_at}")
            }
            GitHubError::TooSoon { retry_at } => write!(f, "too soon, retry at {retry_at}"),
            GitHubError::NoCallsLeft => write!(f, "the permit has no calls left"),
            GitHubError::NotFound => write!(f, "GitHub answered 404"),
            GitHubError::Status(status) => write!(f, "GitHub answered HTTP {status}"),
            GitHubError::Timeout => write!(f, "GitHub did not answer in time"),
            GitHubError::Network => write!(f, "could not reach GitHub"),
            GitHubError::BadAnswer => write!(f, "GitHub's answer was not understood"),
        }
    }
}

impl std::error::Error for GitHubError {}

impl From<HttpError> for GitHubError {
    fn from(error: HttpError) -> Self {
        match error {
            HttpError::Timeout => GitHubError::Timeout,
            HttpError::Network => GitHubError::Network,
            HttpError::BadAnswer => GitHubError::BadAnswer,
        }
    }
}

/// One answer from GitHub, whatever its status.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GitHubAnswer {
    /// The HTTP status: `200`, `304`, `404`…
    pub status: u16,
    /// The `ETag` header, to send back as `If-None-Match`.
    pub etag: Option<String>,
    /// `X-RateLimit-Remaining`: calls left this hour for the server's IP.
    pub remaining: Option<u32>,
    /// `X-RateLimit-Reset`: when the hour ends, in Unix seconds.
    pub reset_at: Option<u64>,
    /// The body; empty on a `304`.
    pub body: Vec<u8>,
}

/// Something that can `GET` a path of GitHub's API, sending
/// `If-None-Match: <etag>` when one is given.
///
/// The server uses [`HttpGitHubReader`]; the tests use a fake with
/// scripted answers, so no test reaches GitHub.
// Book ch. 17 (async fn in a trait): `get` is an `async fn` right in the
// trait, with no helper crate; each implementation returns its own future.
// Rust warns that callers of such a public trait cannot require that
// future to be `Send`. The server only calls it through concrete types,
// where the compiler checks `Send` itself; the warning does not apply.
#[allow(
    async_fn_in_trait,
    reason = "callers use concrete reader types, so Send is checked on the real future"
)]
pub trait GitHubReader {
    async fn get(&self, path: &str, etag: Option<&str>) -> Result<GitHubAnswer, GitHubError>;
}

/// The real reader: HTTPS to `base_url` (`LAMBDARIA_GITHUB_API_URL`).
#[derive(Clone)]
pub struct HttpGitHubReader {
    client: HttpClient,
    base_url: String,
}

impl HttpGitHubReader {
    /// A reader for the API at `base_url`, such as `https://api.github.com`.
    pub fn new(base_url: &str) -> HttpGitHubReader {
        HttpGitHubReader {
            client: HttpClient::new(MAX_ANSWER_BYTES),
            base_url: base_url.trim_end_matches('/').to_string(),
        }
    }
}

impl fmt::Debug for HttpGitHubReader {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("HttpGitHubReader")
            .field("base_url", &self.base_url)
            .finish_non_exhaustive()
    }
}

#[allow(
    async_fn_in_trait,
    reason = "callers use concrete reader types, so Send is checked on the real future"
)]
impl GitHubReader for HttpGitHubReader {
    async fn get(&self, path: &str, etag: Option<&str>) -> Result<GitHubAnswer, GitHubError> {
        let mut request = Request::get(format!("{}{path}", self.base_url))
            .header(header::ACCEPT, "application/vnd.github+json")
            .header("x-github-api-version", "2022-11-28");
        if let Some(etag) = etag {
            request = request.header(header::IF_NONE_MATCH, etag);
        }
        let request = request
            .body(Full::new(Bytes::new()))
            .map_err(|_| GitHubError::BadAnswer)?;
        let answer = self.client.send(request).await?;
        Ok(GitHubAnswer {
            status: answer.status.as_u16(),
            etag: header_text(&answer.headers, header::ETAG.as_str()),
            remaining: header_text(&answer.headers, "x-ratelimit-remaining")
                .and_then(|text| text.parse().ok()),
            reset_at: header_text(&answer.headers, "x-ratelimit-reset")
                .and_then(|text| text.parse().ok()),
            body: answer.body.to_vec(),
        })
    }
}

/// A header's value as text, when it is present and plain ASCII.
fn header_text(headers: &HeaderMap, name: &str) -> Option<String> {
    headers
        .get(name)
        .and_then(|value| value.to_str().ok())
        .map(str::to_string)
}

/// The last `200` of each URL with its `ETag`, for at most `max` URLs; when
/// full, the URL stored longest ago is dropped first.
// Book ch. 8 (HashMap as a bounded cache): the map finds a URL's entry at
// once; the queue remembers the order URLs were stored in, so the oldest
// is known when the map is full.
#[derive(Debug)]
pub struct EtagCache {
    entries: HashMap<String, (String, Vec<u8>)>,
    order: VecDeque<String>,
    max: usize,
}

impl EtagCache {
    pub fn new(max: usize) -> EtagCache {
        EtagCache {
            entries: HashMap::new(),
            order: VecDeque::new(),
            max,
        }
    }

    /// Stores `body` and its `etag` for `path`, as the newest entry.
    pub fn insert(&mut self, path: String, etag: String, body: Vec<u8>) {
        if self.entries.contains_key(&path) {
            // Stored again: it moves to the back of the queue. A linear
            // search, fine for 1,000 short strings next to a network call.
            self.order.retain(|kept| kept != &path);
        } else if self.entries.len() >= self.max
            && let Some(oldest) = self.order.pop_front()
        {
            self.entries.remove(&oldest);
        }
        self.order.push_back(path.clone());
        self.entries.insert(path, (etag, body));
    }

    /// The `ETag` kept for `path`, to send as `If-None-Match`.
    pub fn etag(&self, path: &str) -> Option<&str> {
        self.entries.get(path).map(|(etag, _)| etag.as_str())
    }

    /// The body kept for `path`, reused on a `304`.
    pub fn body(&self, path: &str) -> Option<&[u8]> {
        self.entries.get(path).map(|(_, body)| body.as_slice())
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

/// The end of GitHub's current hour, both ways: as Unix seconds, to show
/// the player, and as a Tokio `Instant`, to compare with `Instant::now()`
/// (which a test can move with a paused clock).
#[derive(Debug, Clone, Copy)]
struct Reset {
    unix_secs: u64,
    at: Instant,
}

/// The shared state of the guard: the hour's budget, the last check of
/// each account and the ETag cache.
#[derive(Debug)]
struct RateGuard {
    /// The wall clock, for the times shown to players.
    clock: Clock,
    /// Calls free this hour, by our count: GitHub's latest
    /// `X-RateLimit-Remaining`, minus every call held by a permit since.
    remaining: u32,
    /// Calls held by permits and not yet sent. GitHub has not counted
    /// them, so they are taken off its number too.
    promised: u32,
    /// When the hour ends; `None` until an answer names it, and again
    /// right after it passed.
    reset: Option<Reset>,
    /// When each account (by id) last began a check. Entries older than
    /// [`CHECK_INTERVAL`] are dropped as new checks come in.
    last_check: HashMap<i64, Instant>,
    cache: EtagCache,
}

impl RateGuard {
    fn new(clock: Clock) -> RateGuard {
        RateGuard {
            clock,
            remaining: HOURLY_LIMIT,
            promised: 0,
            reset: None,
            last_check: HashMap::new(),
            cache: EtagCache::new(MAX_CACHED_URLS),
        }
    }

    /// Once GitHub's hour is over, the budget is back to the full hour.
    fn roll_over(&mut self) {
        if let Some(reset) = self.reset
            && Instant::now() >= reset.at
        {
            self.remaining = HOURLY_LIMIT.saturating_sub(self.promised);
            self.reset = None;
            tracing::info!(remaining = self.remaining, "GitHub hour over; budget reset");
        }
    }

    /// When a refused call may try again: the end of the hour, or an hour
    /// from now if no answer has named it yet.
    fn retry_at(&self) -> u64 {
        match self.reset {
            Some(reset) => reset.unix_secs,
            None => self.clock.now_secs() + HOUR.as_secs(),
        }
    }

    /// Holds `calls` calls, or refuses if that would touch the reserve.
    fn reserve(&mut self, calls: u32) -> Result<(), GitHubError> {
        self.roll_over();
        if self.remaining.saturating_sub(RESERVE) < calls {
            let retry_at = self.retry_at();
            tracing::info!(
                remaining = self.remaining,
                asked = calls,
                retry_in_secs = retry_at.saturating_sub(self.clock.now_secs()),
                "GitHub budget at the reserve; refused"
            );
            return Err(GitHubError::GitHubBusy { retry_at });
        }
        self.remaining -= calls;
        self.promised += calls;
        Ok(())
    }

    /// Starts a check for `account`: at most one per [`CHECK_INTERVAL`],
    /// and only with the budget for all its `calls`.
    fn begin_check(&mut self, account: i64, calls: u32) -> Result<(), GitHubError> {
        let now = Instant::now();
        self.last_check
            .retain(|_, began| now.duration_since(*began) < CHECK_INTERVAL);
        if let Some(began) = self.last_check.get(&account) {
            let wait = CHECK_INTERVAL - now.duration_since(*began);
            // Rounded up, so the shown time is never before the real one.
            let wait_secs = wait.as_secs() + u64::from(wait.subsec_nanos() > 0);
            tracing::debug!(retry_in_secs = wait_secs, "check refused: too soon");
            return Err(GitHubError::TooSoon {
                retry_at: self.clock.now_secs() + wait_secs,
            });
        }
        self.reserve(calls)?;
        self.last_check.insert(account, now);
        Ok(())
    }

    /// Gives back calls a permit held but never sent.
    fn give_back(&mut self, calls: u32) {
        self.promised = self.promised.saturating_sub(calls);
        self.remaining = (self.remaining + calls).min(HOURLY_LIMIT);
    }

    /// Takes the budget from an answer's rate limit headers. In a new hour
    /// GitHub's number replaces ours; within the same hour the lower of
    /// the two wins, since answers to calls sent at the same time can
    /// arrive in any order.
    fn record(&mut self, answer: &GitHubAnswer) {
        self.roll_over();
        let Some(left) = answer.remaining else {
            return;
        };
        let free = left.saturating_sub(self.promised);
        let new_hour = match (answer.reset_at, self.reset) {
            (Some(unix_secs), Some(reset)) => unix_secs > reset.unix_secs,
            (Some(_), None) => true,
            (None, _) => false,
        };
        if new_hour && let Some(unix_secs) = answer.reset_at {
            let wait = unix_secs.saturating_sub(self.clock.now_secs());
            self.reset = Some(Reset {
                unix_secs,
                at: Instant::now() + Duration::from_secs(wait),
            });
            self.remaining = free;
        } else {
            self.remaining = self.remaining.min(free);
        }
        tracing::debug!(
            status = answer.status,
            remaining = self.remaining,
            cached_urls = self.cache.len(),
            "GitHub answer"
        );
    }
}

/// Calls held for one piece of work (a check, a link), already taken off
/// the budget. Each typed call spends one; dropping the permit gives the
/// unspent ones back.
#[derive(Debug)]
pub struct Permit {
    guard: Arc<Mutex<RateGuard>>,
    left: u32,
}

impl Permit {
    /// Calls this permit may still make.
    pub fn left(&self) -> u32 {
        self.left
    }
}

// Book ch. 15 (Drop): whichever way the work ends (done, an error, a `?`
// that returned early), the calls it did not make go back to the budget.
impl Drop for Permit {
    fn drop(&mut self) {
        if self.left > 0 {
            lock(&self.guard).give_back(self.left);
        }
    }
}

/// Locks the guard. A panic while it was held leaves numbers that are
/// still usable, so a poisoned lock is taken over rather than spreading
/// the panic.
fn lock(guard: &Mutex<RateGuard>) -> MutexGuard<'_, RateGuard> {
    guard
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

/// A public repository, as the link and check rules need it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Repo {
    /// GitHub's numeric id: it stays the same through a rename.
    pub id: i64,
    pub private: bool,
    pub default_branch: String,
    /// The owner's numeric GitHub id.
    pub owner_id: i64,
    /// `owner/name` of the template it was made from, if any.
    pub template: Option<String>,
}

/// One workflow run: its check suite and the workflow file behind it.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct WorkflowRun {
    pub check_suite_id: u64,
    /// Such as `.github/workflows/lambdaria.yml`.
    pub path: String,
}

/// An issue tied to at least one incident.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Issue {
    pub number: u64,
    /// `true` while open.
    pub open: bool,
    /// The incidents' ids, such as `slow-db`: from its labels, and from the
    /// markers in its text when the repository's owner wrote it. The text
    /// itself is not kept.
    pub incidents: Vec<String>,
    /// When it was opened (RFC 3339, UTC).
    pub created_at: String,
    /// When it was closed (RFC 3339, UTC), if it is.
    pub closed_at: Option<String>,
}

// The shapes of GitHub's JSON; serde ignores every other field.
#[derive(Deserialize)]
struct RepoJson {
    id: i64,
    private: bool,
    default_branch: String,
    owner: UserJson,
    template_repository: Option<TemplateJson>,
}

#[derive(Deserialize)]
struct UserJson {
    id: i64,
}

#[derive(Deserialize)]
struct TemplateJson {
    full_name: String,
}

#[derive(Deserialize)]
struct CheckRunsJson {
    check_runs: Vec<CheckRunJson>,
}

#[derive(Deserialize)]
struct CheckRunJson {
    name: String,
    conclusion: Option<String>,
    head_sha: String,
    started_at: String,
    check_suite: CheckSuiteJson,
}

#[derive(Deserialize)]
struct CheckSuiteJson {
    id: u64,
}

#[derive(Deserialize)]
struct WorkflowRunsJson {
    workflow_runs: Vec<WorkflowRun>,
}

#[derive(Deserialize)]
struct IssueJson {
    number: u64,
    state: String,
    labels: Vec<LabelJson>,
    /// Null when the issue has no text.
    body: Option<String>,
    /// The author; GitHub's schema allows null.
    user: Option<UserJson>,
    created_at: String,
    closed_at: Option<String>,
    /// Present only on pull requests, which this endpoint lists too.
    #[serde(default)]
    pull_request: Option<serde::de::IgnoredAny>,
}

#[derive(Deserialize)]
struct LabelJson {
    name: String,
}

/// GitHub's API behind the rate guard, with one method per call build
/// mode makes. Clones share the guard.
// Book ch. 10 (a generic over a trait): `R` is any `GitHubReader`, the
// real one in the server and a fake in the tests; the guard's code is the
// same for both.
// Book ch. 16 (Arc<Mutex<_>>): every request handler holds a clone, and
// all of them count against the same budget. The lock is a std `Mutex`,
// always released before an `.await`, so no task waits on it while GitHub
// answers another.
#[derive(Debug, Clone)]
pub struct GitHubClient<R> {
    reader: R,
    guard: Arc<Mutex<RateGuard>>,
}

impl<R: GitHubReader> GitHubClient<R> {
    /// A client over `reader`, with a full budget; `clock` gives the times
    /// shown to players.
    pub fn new(reader: R, clock: Clock) -> GitHubClient<R> {
        GitHubClient {
            reader,
            guard: Arc::new(Mutex::new(RateGuard::new(clock))),
        }
    }

    /// Calls free this hour by the guard's count, the reserve included.
    pub fn budget(&self) -> u32 {
        let mut guard = lock(&self.guard);
        guard.roll_over();
        guard.remaining
    }

    /// Holds `calls` calls outside a check (such as the one call of a
    /// link), or refuses with [`GitHubError::GitHubBusy`].
    pub fn reserve(&self, calls: u32) -> Result<Permit, GitHubError> {
        lock(&self.guard).reserve(calls)?;
        Ok(self.permit(calls))
    }

    /// Starts a check for `account`: refused with
    /// [`GitHubError::TooSoon`] within [`CHECK_INTERVAL`] of its last one,
    /// and with [`GitHubError::GitHubBusy`] unless the budget above the
    /// reserve covers all `calls` ([`CALLS_PER_CHECK`] or
    /// [`CALLS_WITH_ISSUES`]).
    pub fn begin_check(&self, account: i64, calls: u32) -> Result<Permit, GitHubError> {
        lock(&self.guard).begin_check(account, calls)?;
        Ok(self.permit(calls))
    }

    fn permit(&self, calls: u32) -> Permit {
        Permit {
            guard: Arc::clone(&self.guard),
            left: calls,
        }
    }

    /// `GET path` with one of the permit's calls: sends the cached ETag,
    /// records the budget, and gives the body of a `2xx` (from the cache
    /// on a `304`).
    async fn fetch(&self, permit: &mut Permit, path: &str) -> Result<Vec<u8>, GitHubError> {
        if permit.left == 0 {
            return Err(GitHubError::NoCallsLeft);
        }
        permit.left -= 1;
        // The lock lives only inside this block, so it is released before
        // the `.await` below.
        let etag = {
            let mut guard = lock(&self.guard);
            guard.promised = guard.promised.saturating_sub(1);
            guard.cache.etag(path).map(str::to_string)
        };
        let answer = self.reader.get(path, etag.as_deref()).await?;
        let mut guard = lock(&self.guard);
        guard.record(&answer);
        match answer.status {
            304 => guard
                .cache
                .body(path)
                .map(<[u8]>::to_vec)
                .ok_or(GitHubError::BadAnswer),
            200..=299 => {
                if let Some(etag) = answer.etag {
                    guard
                        .cache
                        .insert(path.to_string(), etag, answer.body.clone());
                }
                Ok(answer.body)
            }
            404 => Err(GitHubError::NotFound),
            status => Err(GitHubError::Status(status)),
        }
    }

    /// `GET /repos/{owner}/{name}`.
    pub async fn repo(
        &self,
        permit: &mut Permit,
        owner: &str,
        name: &str,
    ) -> Result<Repo, GitHubError> {
        let body = self.fetch(permit, &repo_path(owner, name)).await?;
        let repo: RepoJson = parse(&body)?;
        Ok(Repo {
            id: repo.id,
            private: repo.private,
            default_branch: repo.default_branch,
            owner_id: repo.owner.id,
            template: repo.template_repository.map(|t| t.full_name),
        })
    }

    /// The check runs of `branch`'s head commit (first 100).
    pub async fn check_runs(
        &self,
        permit: &mut Permit,
        owner: &str,
        name: &str,
        branch: &str,
    ) -> Result<Vec<CheckRun>, GitHubError> {
        let mut path = repo_path(owner, name);
        path.push_str("/commits/");
        percent_encode(branch, &mut path);
        path.push_str("/check-runs?per_page=100");
        let body = self.fetch(permit, &path).await?;
        let runs: CheckRunsJson = parse(&body)?;
        Ok(runs
            .check_runs
            .into_iter()
            .map(|run| CheckRun {
                name: run.name,
                conclusion: run.conclusion,
                head_sha: run.head_sha,
                check_suite_id: run.check_suite.id,
                started_at: run.started_at,
            })
            .collect())
    }

    /// The workflow runs of commit `head_sha` (first 100), to match a check
    /// run's suite to its workflow file.
    pub async fn workflow_runs(
        &self,
        permit: &mut Permit,
        owner: &str,
        name: &str,
        head_sha: &str,
    ) -> Result<Vec<WorkflowRun>, GitHubError> {
        let mut path = repo_path(owner, name);
        path.push_str("/actions/runs?head_sha=");
        percent_encode(head_sha, &mut path);
        path.push_str("&per_page=100");
        let body = self.fetch(permit, &path).await?;
        let runs: WorkflowRunsJson = parse(&body)?;
        Ok(runs.workflow_runs)
    }

    /// Open and closed issues tied to at least one incident, pull requests
    /// left out.
    ///
    /// The label `lambdaria-incident:<id>` ties an issue whoever opened it.
    /// The marker in its text (see `incident_marker`) does so only when the
    /// author is `owner_id`, the repository's owner: anyone can open an
    /// issue in a public repository. Ids are compared, not logins, since a
    /// login can change.
    ///
    /// Only what changed at or after `since` (RFC 3339, UTC) is read, one
    /// page of 100, the latest changed first. An issue created after
    /// `since` also changed after it, so none is missed unless 100 other
    /// issues and pull requests changed later still; closing the issue puts
    /// it back on top.
    pub async fn issues(
        &self,
        permit: &mut Permit,
        owner: &str,
        name: &str,
        owner_id: i64,
        since: &str,
    ) -> Result<Vec<Issue>, GitHubError> {
        let mut path = repo_path(owner, name);
        // GitHub sorts in descending order unless told otherwise. `since`
        // is a time of ours (digits, `-`, `:`, `T`, `Z`): safe in a query.
        path.push_str("/issues?state=all&sort=updated&since=");
        path.push_str(since);
        path.push_str("&per_page=100");
        let body = self.fetch(permit, &path).await?;
        let issues: Vec<IssueJson> = parse(&body)?;
        Ok(issues
            .into_iter()
            .filter(|issue| issue.pull_request.is_none())
            .filter_map(|issue| {
                let labeled = issue
                    .labels
                    .iter()
                    .filter_map(|label| label.name.strip_prefix(INCIDENT_LABEL_PREFIX));
                // Book ch. 6 (Option): a null author is nobody's match, and
                // a null text is read as an empty one.
                let by_owner = issue.user.is_some_and(|user| user.id == owner_id);
                let body = issue.body.as_deref().filter(|_| by_owner);
                let incidents: Vec<String> = labeled
                    .chain(marked_incidents(body.unwrap_or_default()))
                    .map(str::to_string)
                    .collect();
                (!incidents.is_empty()).then(|| Issue {
                    number: issue.number,
                    open: issue.state == "open",
                    incidents,
                    created_at: issue.created_at,
                    closed_at: issue.closed_at,
                })
            })
            .collect())
    }
}

/// `/repos/{owner}/{name}`, each part percent-encoded.
fn repo_path(owner: &str, name: &str) -> String {
    let mut path = String::from("/repos/");
    percent_encode(owner, &mut path);
    path.push('/');
    percent_encode(name, &mut path);
    path
}

fn parse<T: DeserializeOwned>(body: &[u8]) -> Result<T, GitHubError> {
    serde_json::from_slice(body).map_err(|_| GitHubError::BadAnswer)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn paths_are_percent_encoded() {
        assert_eq!(
            repo_path("ana-gh", "ticket.service"),
            "/repos/ana-gh/ticket.service"
        );
        assert_eq!(repo_path("a b", "c/d"), "/repos/a%20b/c%2Fd");
    }
}
