//! The build routes (M4.5 Task 7): the project screen, link, "Check my
//! CI", unlink, profile visibility, and the public build profile.
//!
//! Every `/me/build` route needs a session; the screen and the profile
//! read only the database, and only link and check call GitHub, through
//! the shared rate guard (ADR 042). A build result is shown, never used:
//! nothing here writes progress, lesson XP, ratings or gates (ADR 045).

use std::collections::BTreeSet;

use axum::Router;
use axum::body::Bytes;
use axum::extract::{Path, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, http};
use lambdaria_content::project::TrackProject;
use lambdaria_shared::build::{
    BuildScreen, CheckRefused, LinkRefused, ProjectView, StageState, parse_repo_url,
};
use lambdaria_shared::content::{IslandRef, Track};
use lambdaria_shared::protocol::PlayerId;
use serde::Deserialize;
use serde::de::DeserializeOwned;
use sqlx::PgPool;

use super::github::GitHubError;
use super::rules::{self, LAMBDARIA_WORKFLOW};
use super::store::{self, NewProject, Project, StoreError};
use crate::AppState;
use crate::auth::{AuthError, signed_in};
use crate::content::store::Catalog;
use crate::progress;
use crate::safety::Who;

/// The build routes, merged into the app's router with the account
/// routes' CORS.
pub(crate) fn router() -> Router<AppState> {
    Router::new()
        .route("/me/build", get(screen))
        .route("/me/build/link", post(link))
        .route("/me/build/check", post(check))
        .route("/me/build/unlink", post(unlink))
        .route("/me/build/visibility", post(visibility))
        .route("/build/profile/{handle}", get(profile))
}

/// Why a build route did not answer with what was asked. Each variant
/// gets its status in [`IntoResponse`], the one place that decides them.
#[derive(Debug)]
pub(crate) enum BuildError {
    /// No session, or the login side failed: [`AuthError`] answers.
    Auth(AuthError),
    /// The body is not the route's JSON (a track this server does not
    /// know included).
    BadRequest,
    /// The account has no project for this track.
    NotLinked,
    /// No player has this handle right now.
    NoPlayer,
    /// No database or no content on this server.
    Unavailable,
    /// The link was refused; nothing was stored.
    Link(LinkRefused),
    /// The check was refused; GitHub may not have been called.
    Check(CheckRefused),
    /// GitHub did not give a usable answer.
    GitHub(GitHubError),
    /// The database failed.
    Database,
}

// Book ch. 9 (errors as values): a handler returns
// `Result<_, BuildError>`, each `?` turns the error it meets into a
// `BuildError` through these `From`s, and `into_response` below gives
// every one of them its status.
impl From<AuthError> for BuildError {
    fn from(error: AuthError) -> Self {
        BuildError::Auth(error)
    }
}

impl From<sqlx::Error> for BuildError {
    fn from(error: sqlx::Error) -> Self {
        // The message names the failure only: queries bind ids, they are
        // never part of the text.
        tracing::error!("build: database error: {error}");
        BuildError::Database
    }
}

impl From<StoreError> for BuildError {
    fn from(error: StoreError) -> Self {
        match error {
            StoreError::AlreadyLinked => BuildError::Link(LinkRefused::AlreadyLinked),
            StoreError::Database(error) => error.into(),
        }
    }
}

impl IntoResponse for BuildError {
    fn into_response(self) -> Response {
        // Book ch. 6 (match): one arm per kind of failure; a refusal also
        // sends its reason as JSON, for the client's own `match`.
        match self {
            BuildError::Auth(error) => error.into_response(),
            BuildError::BadRequest => StatusCode::BAD_REQUEST.into_response(),
            BuildError::NotLinked | BuildError::NoPlayer => StatusCode::NOT_FOUND.into_response(),
            BuildError::Unavailable => StatusCode::SERVICE_UNAVAILABLE.into_response(),
            BuildError::Link(refused) => {
                let status = match refused {
                    LinkRefused::AlreadyLinked => StatusCode::CONFLICT,
                    _ => StatusCode::UNPROCESSABLE_ENTITY,
                };
                (status, Json(refused)).into_response()
            }
            BuildError::Check(refused) => {
                let status = match refused {
                    CheckRefused::TooSoon { .. } => StatusCode::TOO_MANY_REQUESTS,
                    CheckRefused::GitHubBusy { .. } => StatusCode::SERVICE_UNAVAILABLE,
                    CheckRefused::Relink => StatusCode::CONFLICT,
                };
                (status, Json(refused)).into_response()
            }
            BuildError::GitHub(error) => {
                // `GitHubError` carries no request data: no repository name.
                tracing::warn!("build: {error}");
                StatusCode::BAD_GATEWAY.into_response()
            }
            BuildError::Database => StatusCode::INTERNAL_SERVER_ERROR.into_response(),
        }
    }
}

/// The guard's refusals, with their times as the client shows them;
/// anything else GitHub did is a bad gateway.
fn refused(error: GitHubError) -> BuildError {
    match error {
        GitHubError::TooSoon { retry_at } => BuildError::Check(CheckRefused::TooSoon {
            retry_at: rules::rfc3339(retry_at),
        }),
        GitHubError::GitHubBusy { retry_at } => BuildError::Check(CheckRefused::GitHubBusy {
            retry_at: rules::rfc3339(retry_at),
        }),
        other => BuildError::GitHub(other),
    }
}

/// The body of `POST /me/build/link`.
#[derive(Deserialize)]
struct LinkForm {
    track: Track,
    url: String,
}

/// The body of `POST /me/build/check` and `POST /me/build/unlink`.
#[derive(Deserialize)]
struct TrackForm {
    track: Track,
}

/// The body of `POST /me/build/visibility`.
#[derive(Deserialize)]
struct VisibilityForm {
    track: Track,
    show: bool,
}

/// The route's JSON body, or [`BuildError::BadRequest`]. The body is read
/// as bytes so a bad one gets this one status, not axum's own rejections.
// Book ch. 10 (generics): one function for every form; `T` is whichever
// type the caller asks for, as long as serde can build it.
fn form<T: DeserializeOwned>(body: &Bytes) -> Result<T, BuildError> {
    serde_json::from_slice(body).map_err(|_| BuildError::BadRequest)
}

fn pool(state: &AppState) -> Result<&PgPool, BuildError> {
    state.pool.as_ref().ok_or(BuildError::Unavailable)
}

fn catalog(state: &AppState) -> Result<&Catalog, BuildError> {
    state.catalog.as_deref().ok_or(BuildError::Unavailable)
}

/// `GET /me/build`: the project screen, from the database only (GitHub is
/// read only when the player asks, with "Check my CI").
// Book ch. 17 (async): each handler is an `async fn`; axum awaits it for
// every request, and it awaits the database in turn without holding up
// other requests.
async fn screen(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<BuildScreen>, BuildError> {
    let account = signed_in(state.pool.as_ref(), &headers).await?;
    let pool = pool(&state)?;
    let catalog = catalog(&state)?;
    let won = islands_won(pool, catalog, account.id).await?;
    let linked = store::projects_of(pool, account.id).await?;
    let mut projects = Vec::with_capacity(linked.len());
    for project in linked {
        projects.push(project_view(pool, catalog, &won, project).await?);
    }
    let available_tracks = Track::ALL
        .into_iter()
        .filter(|&track| catalog.project(track).is_some())
        .filter(|&track| !projects.iter().any(|project| project.track == track))
        .collect();
    Ok(Json(BuildScreen {
        projects,
        available_tracks,
        retry_at: None,
    }))
}

/// `POST /me/build/link` with `{"track", "url"}`: links the repository
/// after one call to GitHub, or says why not (spec §3.4).
async fn link(
    State(state): State<AppState>,
    headers: HeaderMap,
    body: Bytes,
) -> Result<Json<ProjectView>, BuildError> {
    let account = signed_in(state.pool.as_ref(), &headers).await?;
    let LinkForm { track, url } = form(&body)?;
    let result = link_project(&state, account.id, track, &url).await;
    tracing::info!(outcome = outcome(&result, "linked"), "build link");
    result.map(Json)
}

async fn link_project(
    state: &AppState,
    account: i64,
    track: Track,
    url: &str,
) -> Result<ProjectView, BuildError> {
    let pool = pool(state)?;
    let catalog = catalog(state)?;
    let repo_ref = parse_repo_url(url).map_err(|_| BuildError::Link(LinkRefused::BadUrl))?;
    let track_project = catalog
        .project(track)
        .ok_or(BuildError::Link(LinkRefused::NoProjectForTrack))?;
    // Refused before GitHub is called: one project per account per track.
    if store::project(pool, account, track).await?.is_some() {
        return Err(BuildError::Link(LinkRefused::AlreadyLinked));
    }

    let github = &state.build_github;
    let mut permit = github.reserve(1).map_err(refused)?;
    let repo = match github
        .repo(&mut permit, &repo_ref.owner, &repo_ref.name)
        .await
    {
        Ok(repo) => repo,
        Err(GitHubError::NotFound) => return Err(BuildError::Link(LinkRefused::NotFound)),
        Err(other) => return Err(BuildError::GitHub(other)),
    };
    let github_user = github_user_id(pool, account).await?;
    rules::check_link(&repo, github_user, &track_project.template).map_err(BuildError::Link)?;

    let project = store::link(
        pool,
        account,
        &NewProject {
            track,
            repo_id: repo.id,
            full_name: repo_ref.full_name(),
            default_branch: repo.default_branch,
        },
    )
    .await?;
    let won = islands_won(pool, catalog, account).await?;
    project_view(pool, catalog, &won, project).await
}

/// `POST /me/build/check` with `{"track"}`: reads the CI of the default
/// branch's head (at most 3 calls), saves the stage results and answers
/// the project as the screen shows it. One log line per check, with its
/// outcome and the budget left; never the account or the repository.
async fn check(
    State(state): State<AppState>,
    headers: HeaderMap,
    body: Bytes,
) -> Result<Json<ProjectView>, BuildError> {
    let account = signed_in(state.pool.as_ref(), &headers).await?;
    let TrackForm { track } = form(&body)?;
    let result = check_project(&state, account.id, track).await;
    let passed = result.as_ref().map_or(0, |project| {
        project
            .stages
            .iter()
            .filter(|stage| {
                matches!(
                    stage.state,
                    StageState::Passed { .. } | StageState::WaitingForIsland { .. }
                )
            })
            .count()
    });
    tracing::info!(
        outcome = outcome(&result, "checked"),
        passed,
        budget = state.build_github.budget(),
        "build check"
    );
    result.map(Json)
}

async fn check_project(
    state: &AppState,
    account: i64,
    track: Track,
) -> Result<ProjectView, BuildError> {
    let pool = pool(state)?;
    let catalog = catalog(state)?;
    let project = store::project(pool, account, track)
        .await?
        .ok_or(BuildError::NotLinked)?;
    let repo_ref = rules::repo_ref(&project.full_name).ok_or(BuildError::Database)?;
    let (owner, name) = (repo_ref.owner.as_str(), repo_ref.name.as_str());

    let github = &state.build_github;
    // The permit gives back, when dropped, any call this check skips.
    let mut permit = github.begin_check(account).map_err(refused)?;
    // The repository is still there, public, and the same one (a deleted
    // and recreated repository has a new id).
    let repo = match github.repo(&mut permit, owner, name).await {
        Ok(repo) => repo,
        Err(GitHubError::NotFound | GitHubError::Status(301)) => {
            return Err(BuildError::Check(CheckRefused::Relink));
        }
        Err(other) => return Err(BuildError::GitHub(other)),
    };
    if repo.private || repo.id != project.repo_id {
        return Err(BuildError::Check(CheckRefused::Relink));
    }
    let runs = match github
        .check_runs(&mut permit, owner, name, &project.default_branch)
        .await
    {
        Ok(runs) => runs,
        // The branch stored at link time is gone.
        Err(GitHubError::NotFound | GitHubError::Status(422)) => {
            return Err(BuildError::Check(CheckRefused::Relink));
        }
        Err(other) => return Err(BuildError::GitHub(other)),
    };
    let results = match runs.first() {
        // No CI on the head yet: nothing to save.
        None => Vec::new(),
        Some(head) => {
            let workflows = github
                .workflow_runs(&mut permit, owner, name, &head.head_sha)
                .await
                .map_err(BuildError::GitHub)?;
            // The suites the template's workflow produced; a stage run from
            // any other workflow does not count.
            let accepted: BTreeSet<u64> = workflows
                .iter()
                .filter(|workflow| workflow.path == LAMBDARIA_WORKFLOW)
                .map(|workflow| workflow.check_suite_id)
                .collect();
            rules::stage_results(&runs, &accepted)
        }
    };
    drop(permit);
    store::save_results(pool, project.id, &results).await?;
    let won = islands_won(pool, catalog, account).await?;
    project_view(pool, catalog, &won, project).await
}

/// `POST /me/build/unlink` with `{"track"}`: forgets the project and its
/// results. 204 whether or not there was one.
async fn unlink(
    State(state): State<AppState>,
    headers: HeaderMap,
    body: Bytes,
) -> Result<StatusCode, BuildError> {
    let account = signed_in(state.pool.as_ref(), &headers).await?;
    let TrackForm { track } = form(&body)?;
    store::unlink(pool(&state)?, account.id, track).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// `POST /me/build/visibility` with `{"track", "show"}`: whether the
/// repository link shows on the public profile. 404 without a project.
async fn visibility(
    State(state): State<AppState>,
    headers: HeaderMap,
    body: Bytes,
) -> Result<StatusCode, BuildError> {
    let account = signed_in(state.pool.as_ref(), &headers).await?;
    let VisibilityForm { track, show } = form(&body)?;
    if store::set_visibility(pool(&state)?, account.id, track, show).await? {
        Ok(StatusCode::NO_CONTENT)
    } else {
        Err(BuildError::NotLinked)
    }
}

/// `GET /build/profile/{handle}`: a player's insignias, project XP and,
/// only when they turned it on, their repository. `handle` is the player
/// id the player card shows (the same handle mute and block use, ADR 027),
/// so it names an account only while that player is online. Public and
/// read-only, from the database.
async fn profile(
    State(state): State<AppState>,
    Path(handle): Path<String>,
) -> Result<Response, BuildError> {
    let id = handle.parse::<u32>().map_err(|_| BuildError::NoPlayer)?;
    let Some(Who::Account(account)) = state.rooms.identify_anywhere(PlayerId(id)).await else {
        // A guest has no build profile, and an unknown handle is the same
        // answer, so a handle tells nothing more than the player card.
        return Err(BuildError::NoPlayer);
    };
    let pool = pool(&state)?;
    let catalog = catalog(&state)?;
    let projects = store::public_profile(pool, account).await?;
    let won = islands_won(pool, catalog, account).await?;
    let profile = rules::profile(&projects, &won, |track| catalog.project(track));
    Ok((
        // Public, but changes with every check: no shared cache keeps it.
        [(http::header::CACHE_CONTROL, "no-store")],
        Json(profile),
    )
        .into_response())
}

/// The islands `account` has won now, read against the catalog's
/// outline. Without the quiz there are no bosses, so none is won.
async fn islands_won(
    pool: &PgPool,
    catalog: &Catalog,
    account: i64,
) -> Result<BTreeSet<IslandRef>, BuildError> {
    let Some(outline) = catalog.rules_outline() else {
        return Ok(BTreeSet::new());
    };
    let progress = progress::load(pool, account).await?;
    Ok(rules::islands_won(outline, &progress))
}

/// `project` as the screen shows it, with its saved results.
async fn project_view(
    pool: &PgPool,
    catalog: &Catalog,
    won: &BTreeSet<IslandRef>,
    project: Project,
) -> Result<ProjectView, BuildError> {
    let results = store::results(pool, project.id).await?;
    let repo = rules::repo_ref(&project.full_name).ok_or(BuildError::Database)?;
    // A track whose project left the catalog shows no stages.
    let stages = catalog
        .project(project.track)
        .map(|track_project: &TrackProject| rules::stage_views(track_project, &results, won))
        .unwrap_or_default();
    Ok(ProjectView {
        track: project.track,
        repo,
        default_branch: project.default_branch,
        linked_at: project.linked_at,
        show_on_profile: project.show_on_profile,
        stages,
        incidents: Vec::new(),
        last_check: rules::last_check(&results),
    })
}

/// The account's GitHub user id, from its login identity; `None` for an
/// account without one. A dev-login account has a negative id (ADR 023),
/// which no real repository owner has.
async fn github_user_id(pool: &PgPool, account: i64) -> Result<Option<i64>, BuildError> {
    let row: Option<(String,)> = sqlx::query_as(
        "SELECT provider_user_id FROM auth_identities
         WHERE account_id = $1 AND provider = 'github'
         ORDER BY provider_user_id LIMIT 1",
    )
    .bind(account)
    .fetch_optional(pool)
    .await?;
    Ok(row.and_then(|(id,)| id.parse().ok()))
}

/// A short name for how a link or a check ended (`ok` when it went
/// through), for the logs: never a name or an id.
fn outcome<T>(result: &Result<T, BuildError>, ok: &'static str) -> &'static str {
    match result {
        Ok(_) => ok,
        Err(BuildError::Auth(_)) => "not_signed_in",
        Err(BuildError::BadRequest) => "bad_request",
        Err(BuildError::NotLinked) => "not_linked",
        Err(BuildError::NoPlayer) => "no_player",
        Err(BuildError::Unavailable) => "unavailable",
        Err(BuildError::Link(refused)) => match refused {
            LinkRefused::BadUrl => "bad_url",
            LinkRefused::NotFound => "not_found",
            LinkRefused::Private => "private",
            LinkRefused::NotYours => "not_yours",
            LinkRefused::WrongTemplate { .. } => "wrong_template",
            LinkRefused::AlreadyLinked => "already_linked",
            LinkRefused::NoProjectForTrack => "no_project_for_track",
        },
        Err(BuildError::Check(refused)) => match refused {
            CheckRefused::TooSoon { .. } => "too_soon",
            CheckRefused::GitHubBusy { .. } => "github_busy",
            CheckRefused::Relink => "relink",
        },
        Err(BuildError::GitHub(_)) => "github_error",
        Err(BuildError::Database) => "database_error",
    }
}
