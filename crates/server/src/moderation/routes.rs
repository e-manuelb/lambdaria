//! The moderation panel's routes, under `/mod`.
//!
//! Every handler takes an [`Actor`], which exists only for a signed-in
//! account with a role, read again for each request. A refusal carries a
//! reason the panel can show ([`ModError`]); a failure is logged as a fixed
//! text. No answer has a login, a GitHub id or an account id: reports and
//! sanctions are named by their own ids.

use axum::body::Bytes;
use axum::extract::rejection::{BytesRejection, PathRejection, QueryRejection};
use axum::extract::{FromRequestParts, Path, Query, Request, State};
use axum::http::request::Parts;
use axum::http::{HeaderValue, StatusCode, header};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use lambdaria_shared::moderation::{
    Decision, HistoryEntry, ModAction, ReportDetail, ReportStatus, ReportSummary, Role,
};
use serde::Deserialize;
use sqlx::PgPool;
use sqlx::postgres::PgTransaction;

use super::history::{self, Action};
use super::sanctions::{self, SanctionError};
use super::{reports, role_of};
use crate::AppState;
use crate::auth::{AuthError, Refusal, signed_in};
use crate::config::Owners;
use crate::rooms::Notice;

/// The panel's routes. `lib.rs` puts [`no_store`], the account routes' CORS
/// and the Origin check around them.
pub(crate) fn router() -> Router<AppState> {
    Router::new()
        .route("/mod/reports", get(queue))
        .route("/mod/reports/{id}", get(report))
        .route("/mod/reports/{id}/decide", post(decide))
        .route("/mod/sanctions/{id}/lift", post(lift))
        .route("/mod/history", get(history))
}

/// Middleware: no cache keeps any answer under `/mod`. It goes outside
/// everything else, so that it also covers the refusals other layers make,
/// and a path or method that has no route.
pub(crate) async fn no_store(request: Request, next: Next) -> Response {
    let panel = request.uri().path().starts_with("/mod/");
    let mut response = next.run(request).await;
    if panel {
        response
            .headers_mut()
            .insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    }
    response
}

/// Who is using the panel: a signed-in account, not banned, with a role.
#[derive(Clone, Copy)]
pub(super) struct Actor {
    pub account: i64,
    pub role: Role,
}

// Book ch. 18 (implementing a trait): axum calls this for every handler that
// has an `Actor` among its arguments, before the handler. A handler without
// the check would have no actor to work with, so it cannot be forgotten.
impl FromRequestParts<AppState> for Actor {
    type Rejection = ModError;

    async fn from_request_parts(parts: &mut Parts, state: &AppState) -> Result<Actor, ModError> {
        let account = signed_in(state.pool.as_ref(), &parts.headers).await?;
        let role = role_of(pool(state)?, &state.settings.owners, account.id)
            .await?
            .ok_or(ModError::NoRole)?;
        Ok(Actor {
            account: account.id,
            role,
        })
    }
}

/// Why the panel refused a request.
// Book ch. 9 (own error type): each refusal has a name in the code, and one
// place below says how it looks from outside.
#[derive(Debug)]
pub(super) enum ModError {
    /// Signed out, or banned.
    Auth(AuthError),
    /// Signed in, but neither a moderator nor an owner.
    NoRole,
    /// The path, the query or the body does not read.
    BadRequest,
    /// A decision this server cannot carry out yet.
    NotAvailable,
    /// No such report or sanction, or one the actor may not know of.
    NotFound,
    /// The role may not give a sanction this long.
    LengthNotAllowed,
    /// Nobody sanctions themself, or lifts their own sanction.
    OwnAccount,
    /// Nobody sanctions an owner.
    TargetIsOwner,
    /// Only an owner acts on a moderator.
    TargetIsModerator,
    /// A moderator lifts only the sanctions they gave.
    NotYours,
    /// Someone decided the report first.
    AlreadyDecided,
    /// The account was deleted: its report can only be dismissed.
    AccountGone,
    /// A longer sanction from someone else holds.
    LongerActive,
    /// The sanction has ended, or was lifted or replaced.
    NotActive,
    /// The database failed. The error itself is dropped: its text can quote
    /// a row, and nothing here may log or show one.
    Db,
}

// Book ch. 9 (`?` and `From`): with these three, one `?` serves for every
// error the handlers meet.
impl From<sqlx::Error> for ModError {
    fn from(_: sqlx::Error) -> Self {
        ModError::Db
    }
}

impl From<AuthError> for ModError {
    fn from(error: AuthError) -> Self {
        match error {
            // `AuthError` logs the database's own text, which can quote a
            // row; here it is logged as every other failure of the panel.
            AuthError::Database(_) => ModError::Db,
            other => ModError::Auth(other),
        }
    }
}

impl From<SanctionError> for ModError {
    fn from(error: SanctionError) -> Self {
        match error {
            SanctionError::AccountGone => ModError::AccountGone,
            SanctionError::LongerActive => ModError::LongerActive,
            SanctionError::Db(_) => ModError::Db,
        }
    }
}

impl IntoResponse for ModError {
    fn into_response(self) -> Response {
        let (status, reason) = match self {
            ModError::Auth(error) => return error.into_response(),
            ModError::Db => {
                tracing::error!("a moderation query failed");
                return StatusCode::INTERNAL_SERVER_ERROR.into_response();
            }
            ModError::BadRequest => (StatusCode::BAD_REQUEST, "bad_request"),
            ModError::NotAvailable => (StatusCode::BAD_REQUEST, "not_available"),
            ModError::NoRole => (StatusCode::FORBIDDEN, "no_role"),
            ModError::LengthNotAllowed => (StatusCode::FORBIDDEN, "length_not_allowed"),
            ModError::OwnAccount => (StatusCode::FORBIDDEN, "own_account"),
            ModError::TargetIsOwner => (StatusCode::FORBIDDEN, "target_is_owner"),
            ModError::TargetIsModerator => (StatusCode::FORBIDDEN, "target_is_moderator"),
            ModError::NotYours => (StatusCode::FORBIDDEN, "not_yours"),
            ModError::NotFound => (StatusCode::NOT_FOUND, "not_found"),
            ModError::AlreadyDecided => (StatusCode::CONFLICT, "already_decided"),
            ModError::AccountGone => (StatusCode::CONFLICT, "account_gone"),
            ModError::LongerActive => (StatusCode::CONFLICT, "longer_active"),
            ModError::NotActive => (StatusCode::CONFLICT, "not_active"),
        };
        (status, Json(Refusal { reason })).into_response()
    }
}

/// The database. Without one nobody is signed in.
fn pool(state: &AppState) -> Result<&PgPool, ModError> {
    let pool = state.pool.as_ref();
    pool.ok_or(ModError::Auth(AuthError::NotSignedIn))
}

/// The id in the path.
fn id_of(path: Result<Path<i64>, PathRejection>) -> Result<i64, ModError> {
    path.map(|Path(id)| id).map_err(|_| ModError::BadRequest)
}

// An unknown parameter is refused, not ignored: a misspelt `after` would
// answer the first page again and again.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct QueueQuery {
    state: Option<ReportStatus>,
    /// The last report the reader has.
    after: Option<i64>,
}

/// `GET /mod/reports?state=open&after=<id>`: a page of the queue.
// The arguments are read in order, so a request without a role is refused
// before anything else in it is looked at.
async fn queue(
    actor: Actor,
    State(state): State<AppState>,
    query: Result<Query<QueueQuery>, QueryRejection>,
) -> Result<Json<Vec<ReportSummary>>, ModError> {
    let Query(query) = query.map_err(|_| ModError::BadRequest)?;
    let status = query.state.unwrap_or(ReportStatus::Open);
    let owners = &state.settings.owners;
    let page = reports::queue(pool(&state)?, owners, actor, status, query.after).await?;
    Ok(Json(page))
}

/// `GET /mod/reports/{id}`: one report with its context.
async fn report(
    actor: Actor,
    State(state): State<AppState>,
    id: Result<Path<i64>, PathRejection>,
) -> Result<Json<ReportDetail>, ModError> {
    let id = id_of(id)?;
    let detail = reports::detail(pool(&state)?, &state.settings.owners, actor, id).await?;
    Ok(Json(detail))
}

/// `POST /mod/reports/{id}/decide`: a [`Decision`], stored whole or not at
/// all. 204 when it is.
async fn decide(
    actor: Actor,
    State(state): State<AppState>,
    id: Result<Path<i64>, PathRejection>,
    body: Result<Bytes, BytesRejection>,
) -> Result<StatusCode, ModError> {
    let id = id_of(id)?;
    let body = body.map_err(|_| ModError::BadRequest)?;
    // The message is checked here too: `ModMessage` has no other way in.
    let decision: Decision = serde_json::from_slice(&body).map_err(|_| ModError::BadRequest)?;
    let mut tx = pool(&state)?.begin().await?;
    let changed = reports::decide(&mut tx, &state.settings.owners, actor, id, decision).await?;
    commit_and_tell(&state, tx, changed).await?;
    tracing::info!("a report was decided");
    Ok(StatusCode::NO_CONTENT)
}

/// `POST /mod/sanctions/{id}/lift`: ends a sanction now. 204 when it did.
///
/// An owner lifts any but their own, also one of an account that was
/// deleted. A moderator lifts those they gave, and for every other id, known
/// or not, the answer is the same 403: a 404 for some would tell that the
/// others exist, and by elimination that there is one about the moderator or
/// an owner.
async fn lift(
    actor: Actor,
    State(state): State<AppState>,
    id: Result<Path<i64>, PathRejection>,
) -> Result<StatusCode, ModError> {
    let id = id_of(id)?;
    let mut tx = pool(&state)?.begin().await?;
    let target = lift_in(&mut tx, &state.settings.owners, actor, id).await?;
    commit_and_tell(&state, tx, target).await?;
    tracing::info!("a sanction was lifted");
    Ok(StatusCode::NO_CONTENT)
}

/// Lifts sanction `id` in `tx`, and returns whose it was (`None`: a deleted
/// account).
async fn lift_in(
    tx: &mut PgTransaction<'_>,
    owners: &Owners,
    actor: Actor,
    id: i64,
) -> Result<Option<i64>, ModError> {
    // The giver is in the history, not in the sanction; NULL once their
    // account was deleted.
    let row: Option<(Option<i64>, Option<i64>)> = sqlx::query_as(
        "SELECT account_id,
                (SELECT actor_id FROM mod_actions WHERE sanction_id = sanctions.id AND kind = $2)
         FROM sanctions WHERE id = $1",
    )
    .bind(id)
    .bind(ModAction::Sanctioned.id())
    .fetch_optional(&mut **tx)
    .await?;
    let account = match (row, actor.role) {
        (Some((account, _)), Role::Owner) => account,
        // Book ch. 19 (match guards): the arm also needs the `if` to hold.
        (Some((account, giver)), Role::Moderator) if giver == Some(actor.account) => account,
        (_, Role::Moderator) => return Err(ModError::NotYours),
        (None, Role::Owner) => return Err(ModError::NotFound),
    };

    // Only an owner gets here: a mute from before they were one (ADR 046).
    if account == Some(actor.account) {
        return Err(ModError::OwnAccount);
    }

    // The lock order of `reports.rs`. The two links are read again under the
    // account's lock, because a deletion may have emptied them meanwhile,
    // and the report is locked so that the history can name it.
    reports::lock_accounts(tx, owners, actor, account).await?;
    let (report,): (Option<i64>,) = sqlx::query_as(
        "SELECT (SELECT id FROM reports WHERE id = sanctions.report_id FOR KEY SHARE)
         FROM sanctions WHERE id = $1",
    )
    .bind(id)
    .fetch_one(&mut **tx)
    .await?;
    if !sanctions::lift(tx, id).await? {
        return Err(ModError::NotActive);
    }
    let (target,): (Option<i64>,) =
        sqlx::query_as("SELECT account_id FROM sanctions WHERE id = $1")
            .bind(id)
            .fetch_one(&mut **tx)
            .await?;
    let lifted = Action {
        kind: ModAction::Lifted,
        actor: actor.account,
        target,
        report,
        sanction: Some(id),
    };
    history::record(tx, lifted).await?;
    Ok(target)
}

/// Commits, and then makes the open connection of `changed` read its
/// sanctions again.
async fn commit_and_tell(
    state: &AppState,
    tx: PgTransaction<'_>,
    changed: Option<i64>,
) -> Result<(), ModError> {
    let committed = tx.commit().await;
    // Also after an error: the commit may have been stored and only its
    // answer lost, and all the connection does is read again.
    if let Some(account) = changed {
        state.rooms.notify(account, Notice::Sanctions);
    }
    Ok(committed?)
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct HistoryQuery {
    /// The last entry the reader has.
    before: Option<i64>,
}

/// `GET /mod/history?before=<id>`: a page of the history, newest first.
async fn history(
    actor: Actor,
    State(state): State<AppState>,
    query: Result<Query<HistoryQuery>, QueryRejection>,
) -> Result<Json<Vec<HistoryEntry>>, ModError> {
    let Query(query) = query.map_err(|_| ModError::BadRequest)?;
    let page = history::page(pool(&state)?, actor, query.before).await?;
    Ok(Json(page))
}
