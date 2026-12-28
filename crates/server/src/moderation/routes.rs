//! The moderation panel's routes, under `/mod`.
//!
//! Every handler takes an [`Actor`], which exists only for a signed-in
//! account with a role, read again for each request. A refusal carries a
//! reason the panel can show ([`ModError`]); a failure is logged as a fixed
//! text. No answer has a login, a GitHub id or an account id: reports and
//! sanctions are named by their own ids, moderators by a random handle.
//!
//! Every query runs in [`db::limited`], so a locked table ends in a 500. The
//! guard runs it twice (session, then role) and the handler once, so no answer
//! takes longer than three times its worst case.
//!
//! The routes about the moderators, the appeals and the held reports take an
//! [`OwnerOnly`] instead.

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
    AppealDecision, AppealEntry, AppointRequest, Appointment, Decision, HeldSummary, HistoryEntry,
    ModAction, ModeratorView, QuestionReports, ReportDetail, ReportStatus, ReportSummary, Role,
};
use serde::Deserialize;
use serde::de::DeserializeOwned;
use sqlx::PgPool;
use sqlx::postgres::PgTransaction;

use super::hiding::{self, Hidden};
use super::history::{self, Action};
use super::reports::Cursor;
use super::sanctions::{self, SanctionError};
use super::seal::SealError;
use super::{appeals, holding, moderators, questions, reports, role_of};
use crate::AppState;
use crate::auth::{AuthError, Refusal, signed_in};
use crate::config::Owners;
use crate::db;
use crate::object::Object;
use crate::rooms::Notice;
use crate::safety::{Handle, Who};

/// The panel's routes. `lib.rs` puts [`no_store`], the account routes' CORS
/// and the Origin check around them.
pub(crate) fn router() -> Router<AppState> {
    Router::new()
        .route("/mod/reports", get(queue))
        .route("/mod/reports/held", get(list_held))
        .route("/mod/reports/{id}", get(report))
        .route("/mod/reports/{id}/decide", post(decide))
        .route("/mod/reports/{id}/hold", post(hold))
        .route("/mod/reports/{id}/release", post(release))
        .route("/mod/reports/{id}/hide-message", post(hide_message))
        .route("/mod/sanctions/{id}/lift", post(lift))
        .route("/mod/appeals", get(list_appeals))
        .route("/mod/appeals/{id}/decide", post(decide_appeal))
        .route("/mod/questions", get(list_questions))
        .route("/mod/questions/{id}/close", post(close_question))
        .route("/mod/history", get(history))
        .route("/mod/moderators", get(list_moderators).post(appoint))
        .route("/mod/moderators/{handle}/remove", post(remove_moderator))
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

/// Who is using the panel: a signed-in account, not banned, with a role, that
/// accepted the current terms.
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
        let owners = &state.settings.owners;
        let role = db::limited(pool(state)?, async |tx| {
            role_of(&mut **tx, owners, account.id).await
        })
        .await?
        .ok_or(ModError::NoRole)?;
        // Until they accept the terms they play as a guest, and a guest has
        // no panel (ADR 049). Told only to someone with a role.
        if !account.accepted_terms() {
            return Err(ModError::TermsNotAccepted);
        }
        Ok(Actor {
            account: account.id,
            role,
        })
    }
}

/// An [`Actor`] who is an owner: for the routes a moderator may not use.
// Book ch. 5 (the newtype pattern): a type of its own, so a handler asks for
// the owner in its arguments, where it is checked before the path and the
// body are read. A moderator learns nothing from what they sent.
pub(super) struct OwnerOnly(Actor);

impl FromRequestParts<AppState> for OwnerOnly {
    type Rejection = ModError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<OwnerOnly, ModError> {
        let actor = Actor::from_request_parts(parts, state).await?;
        match actor.role {
            Role::Owner => Ok(OwnerOnly(actor)),
            Role::Moderator => Err(ModError::OwnerOnly),
        }
    }
}

/// Why the panel refused a request, or one of the player's own moderation
/// routes did (`auth::moderation`).
// Book ch. 9 (own error type): each refusal has a name in the code, and one
// place below says how it looks from outside.
#[derive(Debug)]
pub(crate) enum ModError {
    /// Signed out, or banned.
    Auth(AuthError),
    /// Signed in, but neither a moderator nor an owner.
    NoRole,
    /// Has a role, but the terms changed and it has not accepted them.
    TermsNotAccepted,
    /// A moderator, where only an owner may.
    OwnerOnly,
    /// The path, the query or the body does not read.
    BadRequest,
    /// No such report, sanction, appeal or moderator, or one the caller may
    /// not know of.
    NotFound,
    /// The role may not give a sanction this long.
    LengthNotAllowed,
    /// Nobody sanctions or appoints themself, lifts their own sanction or
    /// decides their own appeal.
    OwnAccount,
    /// Nobody sanctions or appoints an owner.
    TargetIsOwner,
    /// Only an owner acts on a moderator.
    TargetIsModerator,
    /// A moderator lifts only the sanctions they gave.
    NotYours,
    /// Someone decided the report or the appeal first.
    AlreadyDecided,
    /// The report is held already.
    AlreadyHeld,
    /// The question's report was closed first.
    AlreadyClosed,
    /// The report is there, and nobody holds it.
    NotHeld,
    /// The report was made from the player's card: there is no message.
    NoMessage,
    /// The report is about a message that was erased.
    MessageGone,
    /// A held report could not be encrypted or decrypted.
    Seal(SealError),
    /// The account was deleted: its report can only be dismissed.
    AccountGone,
    /// A longer sanction from someone else holds.
    LongerActive,
    /// The sanction has ended, or was lifted or replaced.
    NotActive,
    /// The sanction was appealed before; there is one appeal for each.
    AlreadyAppealed,
    /// No account signed in with this GitHub login.
    UnknownLogin,
    /// More than one account has this login, until the renamed one signs in
    /// again; or it passed to another account during the request, and trying
    /// again is enough.
    AmbiguousLogin,
    /// The account to appoint never finished its profile.
    ProfileUnfinished,
    /// The account to appoint is under a ban.
    TargetBanned,
    /// The account to appoint is a moderator.
    AlreadyModerator,
    /// A `GET` with personal data, from another site's page. Only the
    /// player's route checks it itself. Under `/mod` a `GET` is answered
    /// whatever its `Origin`, and CORS keeps the other site's page from
    /// reading the answer; the middleware refuses only what may write.
    OtherOrigin,
    /// The database failed. The error itself is dropped: its text can quote
    /// a row, and nothing here may log or show one. Only whether it ran out
    /// of time is kept (`late`), which the log tells and the answer does not.
    Db { late: bool },
}

// Book ch. 9 (`?` and `From`): with these, one `?` serves for every
// error the handlers meet.
impl From<sqlx::Error> for ModError {
    fn from(error: sqlx::Error) -> Self {
        ModError::Db {
            late: db::out_of_time(&error),
        }
    }
}

impl From<AuthError> for ModError {
    fn from(error: AuthError) -> Self {
        match error {
            // `AuthError` logs the database's own text, which can quote a
            // row; here it is logged as every other failure of the panel.
            AuthError::Database(error) => error.into(),
            other => ModError::Auth(other),
        }
    }
}

impl From<SealError> for ModError {
    fn from(error: SealError) -> Self {
        ModError::Seal(error)
    }
}

impl From<SanctionError> for ModError {
    fn from(error: SanctionError) -> Self {
        match error {
            SanctionError::AccountGone => ModError::AccountGone,
            SanctionError::LongerActive => ModError::LongerActive,
            SanctionError::Db(error) => error.into(),
        }
    }
}

impl IntoResponse for ModError {
    fn into_response(self) -> Response {
        let (status, reason) = match self {
            ModError::Auth(error) => return error.into_response(),
            ModError::Db { late } => {
                if late {
                    tracing::error!("a moderation query failed: out of time");
                } else {
                    tracing::error!("a moderation query failed");
                }
                return StatusCode::INTERNAL_SERVER_ERROR.into_response();
            }
            // No body, as for every request from another origin.
            ModError::OtherOrigin => {
                tracing::info!("refused a request from another origin");
                return StatusCode::FORBIDDEN.into_response();
            }
            ModError::BadRequest => (StatusCode::BAD_REQUEST, "bad_request"),
            ModError::NoRole => (StatusCode::FORBIDDEN, "no_role"),
            ModError::TermsNotAccepted => (StatusCode::FORBIDDEN, "terms"),
            ModError::OwnerOnly => (StatusCode::FORBIDDEN, "owner_only"),
            ModError::LengthNotAllowed => (StatusCode::FORBIDDEN, "length_not_allowed"),
            ModError::OwnAccount => (StatusCode::FORBIDDEN, "own_account"),
            ModError::TargetIsOwner => (StatusCode::FORBIDDEN, "target_is_owner"),
            ModError::TargetIsModerator => (StatusCode::FORBIDDEN, "target_is_moderator"),
            ModError::NotYours => (StatusCode::FORBIDDEN, "not_yours"),
            ModError::NotFound => (StatusCode::NOT_FOUND, "not_found"),
            ModError::AlreadyDecided => (StatusCode::CONFLICT, "already_decided"),
            ModError::AlreadyHeld => (StatusCode::CONFLICT, "already_held"),
            ModError::AlreadyClosed => (StatusCode::CONFLICT, "already_closed"),
            ModError::NotHeld => (StatusCode::CONFLICT, "not_held"),
            ModError::NoMessage => (StatusCode::CONFLICT, "no_message"),
            ModError::MessageGone => (StatusCode::CONFLICT, "message_gone"),
            ModError::Seal(error) => {
                // Book ch. 19 (nested patterns): this error has three causes,
                // and the owner needs to know which.
                let (status, reason) = match error {
                    SealError::NoKey => (StatusCode::SERVICE_UNAVAILABLE, "no_hold_key"),
                    SealError::Failed => (StatusCode::INTERNAL_SERVER_ERROR, "cannot_seal"),
                    SealError::CannotOpen => (StatusCode::INTERNAL_SERVER_ERROR, "cannot_open"),
                };
                tracing::error!("a held report failed: {reason}");
                (status, reason)
            }
            ModError::AccountGone => (StatusCode::CONFLICT, "account_gone"),
            ModError::LongerActive => (StatusCode::CONFLICT, "longer_active"),
            ModError::NotActive => (StatusCode::CONFLICT, "not_active"),
            ModError::AlreadyAppealed => (StatusCode::CONFLICT, "already_appealed"),
            ModError::UnknownLogin => (StatusCode::NOT_FOUND, "unknown_login"),
            ModError::AmbiguousLogin => (StatusCode::CONFLICT, "ambiguous_login"),
            ModError::ProfileUnfinished => (StatusCode::CONFLICT, "profile_unfinished"),
            ModError::TargetBanned => (StatusCode::CONFLICT, "target_banned"),
            ModError::AlreadyModerator => (StatusCode::CONFLICT, "already_moderator"),
        };
        (status, Json(Refusal { reason })).into_response()
    }
}

/// The database. Without one nobody is signed in.
fn pool(state: &AppState) -> Result<&PgPool, ModError> {
    let pool = state.pool.as_ref();
    pool.ok_or(ModError::Auth(AuthError::NotSignedIn))
}

/// The JSON object in `body`, as a `T`. 400 for anything else, also for an
/// array ([`Object`]).
// Book ch. 10 (generics): one check for every body type. `DeserializeOwned`
// is a `T` that borrows nothing from `body`.
pub(crate) fn object_from<T: DeserializeOwned>(body: &[u8]) -> Result<T, ModError> {
    let Object(value) = serde_json::from_slice(body).map_err(|_| ModError::BadRequest)?;
    Ok(value)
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
    /// Whether that report is a child-safety one; left out, it is not.
    after_child: Option<bool>,
}

/// `GET /mod/reports?state=open&after=<id>&after_child=true`: a page of the
/// queue.
// The arguments are read in order, so a request without a role is refused
// before anything else in it is looked at.
async fn queue(
    actor: Actor,
    State(state): State<AppState>,
    query: Result<Query<QueueQuery>, QueryRejection>,
) -> Result<Json<Vec<ReportSummary>>, ModError> {
    let Query(query) = query.map_err(|_| ModError::BadRequest)?;
    let status = query.state.unwrap_or(ReportStatus::Open);
    // Book ch. 19 (patterns): matching the pair names every combination.
    let after = match (query.after, query.after_child) {
        (Some(id), child) => Some(Cursor {
            id,
            child_safety: child.unwrap_or(false),
        }),
        (None, None) => None,
        // It says something about a report it does not name.
        (None, Some(_)) => return Err(ModError::BadRequest),
    };
    let owners = &state.settings.owners;
    let page = db::limited(pool(&state)?, async |tx| {
        reports::queue(&mut **tx, owners, actor, status, after).await
    })
    .await?;
    Ok(Json(page))
}

/// `GET /mod/reports/{id}`: one report with its context.
async fn report(
    actor: Actor,
    State(state): State<AppState>,
    id: Result<Path<i64>, PathRejection>,
) -> Result<Json<ReportDetail>, ModError> {
    let id = id_of(id)?;
    let (owners, keys) = (&state.settings.owners, &state.settings.hold_keys);
    let detail = db::limited(pool(&state)?, async |tx| {
        reports::detail(tx, owners, keys, actor, id).await
    })
    .await?;
    if detail.held {
        tracing::info!("a held report was opened");
    }
    Ok(Json(detail))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct HeldQuery {
    /// The last held report the reader has.
    after: Option<i64>,
}

/// `GET /mod/reports/held?after=<id>`: a page of the held reports, without
/// their content.
async fn list_held(
    _: OwnerOnly,
    State(state): State<AppState>,
    query: Result<Query<HeldQuery>, QueryRejection>,
) -> Result<Json<Vec<HeldSummary>>, ModError> {
    let Query(query) = query.map_err(|_| ModError::BadRequest)?;
    let page = db::limited(pool(&state)?, async |tx| {
        holding::list(&mut **tx, query.after).await
    })
    .await?;
    Ok(Json(page))
}

/// `POST /mod/reports/{id}/hold`: keeps a report past its usual deletion,
/// encrypted. 204 when it is.
async fn hold(
    OwnerOnly(actor): OwnerOnly,
    State(state): State<AppState>,
    id: Result<Path<i64>, PathRejection>,
) -> Result<StatusCode, ModError> {
    let id = id_of(id)?;
    let (owners, keys) = (&state.settings.owners, &state.settings.hold_keys);
    db::limited(pool(&state)?, async |tx| {
        holding::hold(tx, owners, keys, actor, id).await
    })
    .await?;
    tracing::info!("a report was held");
    Ok(StatusCode::NO_CONTENT)
}

/// `POST /mod/reports/{id}/release`: ends the hold. 204 when it did.
async fn release(
    OwnerOnly(actor): OwnerOnly,
    State(state): State<AppState>,
    id: Result<Path<i64>, PathRejection>,
) -> Result<StatusCode, ModError> {
    let id = id_of(id)?;
    let (owners, keys) = (&state.settings.owners, &state.settings.hold_keys);
    db::limited(pool(&state)?, async |tx| {
        holding::release(tx, owners, keys, actor, id).await
    })
    .await?;
    tracing::info!("a report was released");
    Ok(StatusCode::NO_CONTENT)
}

/// `POST /mod/reports/{id}/hide-message`: takes the reported message out of
/// the chat for everyone but its author. 204 when it is hidden, also if it was
/// before.
async fn hide_message(
    actor: Actor,
    State(state): State<AppState>,
    id: Result<Path<i64>, PathRejection>,
) -> Result<StatusCode, ModError> {
    let id = id_of(id)?;
    let (owners, keys) = (&state.settings.owners, &state.settings.hold_keys);
    // Unlike `store_and_tell`, nobody is told after an error: the notice says
    // that the message is hidden, so it has to be. If only the answer of the
    // commit was lost, asking again tells them.
    let hidden = db::limited(pool(&state)?, async |tx| {
        hiding::hide(tx, owners, keys, actor, id).await
    })
    .await?;
    // The author is told nothing: a line that vanished would say who reported
    // it, above all in a conversation of two.
    match hidden {
        Hidden::Chat { msg, author } => state.rooms.hide_message(msg, Who::Account(author)),
        Hidden::Direct { msg, reader } => {
            state.rooms.notify(reader, Notice::DirectHidden(msg));
            // It may have been unread, and then the count is one less.
            state.watchers.direct_changed(reader);
        }
    }
    tracing::info!("a reported message was hidden");
    Ok(StatusCode::NO_CONTENT)
}

/// `POST /mod/reports/{id}/decide`: a [`Decision`], stored whole or not at
/// all. 204 when it is. An owner also decides a held report, which stays held.
async fn decide(
    actor: Actor,
    State(state): State<AppState>,
    id: Result<Path<i64>, PathRejection>,
    body: Result<Bytes, BytesRejection>,
) -> Result<StatusCode, ModError> {
    let id = id_of(id)?;
    let body = body.map_err(|_| ModError::BadRequest)?;
    // The message is checked here too: `ModMessage` has no other way in.
    let decision: Decision = object_from(&body)?;
    let owners = &state.settings.owners;
    // Book ch. 6 (match): asked before `decision` moves into the closure.
    let notice = match &decision {
        Decision::ResetName { .. } => Notice::Renamed,
        Decision::Dismiss | Decision::Sanction { .. } => Notice::Sanctions,
    };
    store_and_tell(&state, notice, async |tx| {
        reports::decide(tx, owners, actor, id, decision).await
    })
    .await?;
    tracing::info!("a report was decided");
    Ok(StatusCode::NO_CONTENT)
}

/// `GET /mod/questions`: the open reports about questions, by question
/// ([`QuestionReports`]). It never says who sent one.
async fn list_questions(
    _: Actor,
    State(state): State<AppState>,
) -> Result<Json<QuestionReports>, ModError> {
    let catalog = state.catalog.as_ref();
    let quiz_digest = catalog.and_then(|catalog| catalog.quiz_digest());
    let page = db::limited(pool(&state)?, async |tx| {
        questions::open(tx, quiz_digest).await
    })
    .await?;
    Ok(Json(page))
}

/// `POST /mod/questions/{id}/close`: closes the report and the rest of its
/// group. 204 when it did, 409 when it was closed before. It leaves no trace
/// of who closed: neither in the table nor in the history, which is about
/// what is done to players.
async fn close_question(
    _: Actor,
    State(state): State<AppState>,
    id: Result<Path<i64>, PathRejection>,
) -> Result<StatusCode, ModError> {
    let id = id_of(id)?;
    let closed = db::limited(pool(&state)?, async |tx| questions::close(tx, id).await).await?;
    tracing::info!(closed, "question reports were closed");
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
    let owners = &state.settings.owners;
    store_and_tell(&state, Notice::Sanctions, async |tx| {
        lift_in(tx, owners, actor, id).await
    })
    .await?;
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

    reports::lock_accounts(tx, owners, actor, [account]).await?;
    lift_locked(tx, actor, id).await
}

/// The report behind sanction `id`, if it still exists, locked so that the
/// history can name it. Call it before changing the sanction: that is the
/// lock order of `reports.rs`.
pub(super) async fn report_of(
    tx: &mut PgTransaction<'_>,
    id: i64,
) -> Result<Option<i64>, sqlx::Error> {
    let (report,): (Option<i64>,) = sqlx::query_as(
        "SELECT (SELECT id FROM reports WHERE id = sanctions.report_id FOR KEY SHARE)
         FROM sanctions WHERE id = $1",
    )
    .bind(id)
    .fetch_one(&mut **tx)
    .await?;
    Ok(report)
}

/// The lift itself, with its row in the history; returns whose sanction it
/// was. For a caller that has checked that the actor may, and holds the lock
/// of [`reports::lock_accounts`]: a direct lift, or an appeal that led to
/// one.
pub(super) async fn lift_locked(
    tx: &mut PgTransaction<'_>,
    actor: Actor,
    id: i64,
) -> Result<Option<i64>, ModError> {
    // Both links are read here, under the account's lock, because a deletion
    // may have emptied them before it.
    let report = report_of(tx, id).await?;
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

/// Runs `work` in a transaction ([`db::limited`]), and then sends `notice` to
/// the open connection of the account it returns.
async fn store_and_tell(
    state: &AppState,
    notice: Notice,
    work: impl AsyncFnOnce(&mut PgTransaction<'_>) -> Result<Option<i64>, ModError>,
) -> Result<(), ModError> {
    let mut changed = None;
    let stored = db::limited(pool(state)?, async |tx| {
        changed = work(tx).await?;
        Ok(())
    })
    .await;
    // Also after an error: the commit may have been stored and only its
    // answer lost, and all the connection does is read again, or come back
    // and read then. The moderator gets a 500, and sees what holds by loading
    // the page again.
    if let Some(account) = changed {
        state.rooms.notify(account, notice);
    }
    stored
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct AppealsQuery {
    /// The last appeal the reader has, by its sanction's id.
    after: Option<i64>,
}

/// `GET /mod/appeals?after=<id>`: a page of the appeals that wait, the
/// oldest sanction first.
async fn list_appeals(
    OwnerOnly(actor): OwnerOnly,
    State(state): State<AppState>,
    query: Result<Query<AppealsQuery>, QueryRejection>,
) -> Result<Json<Vec<AppealEntry>>, ModError> {
    let Query(query) = query.map_err(|_| ModError::BadRequest)?;
    let page = db::limited(pool(&state)?, async |tx| {
        appeals::waiting(&mut **tx, actor, query.after).await
    })
    .await?;
    Ok(Json(page))
}

/// `POST /mod/appeals/{id}/decide`: an [`AppealDecision`] about the appeal of
/// sanction `id`. 204 when it is stored; `lifted` also ended the sanction.
async fn decide_appeal(
    OwnerOnly(actor): OwnerOnly,
    State(state): State<AppState>,
    id: Result<Path<i64>, PathRejection>,
    body: Result<Bytes, BytesRejection>,
) -> Result<StatusCode, ModError> {
    let id = id_of(id)?;
    let body = body.map_err(|_| ModError::BadRequest)?;
    let AppealDecision { outcome } = object_from(&body)?;
    let owners = &state.settings.owners;
    store_and_tell(&state, Notice::Sanctions, async |tx| {
        appeals::decide(tx, owners, actor, id, outcome).await
    })
    .await?;
    tracing::info!("an appeal was decided");
    Ok(StatusCode::NO_CONTENT)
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
    let page = db::limited(pool(&state)?, async |tx| {
        history::page(&mut **tx, actor, query.before).await
    })
    .await?;
    Ok(Json(page))
}

/// `GET /mod/moderators`: every moderator, the first appointed first.
async fn list_moderators(
    _: OwnerOnly,
    State(state): State<AppState>,
) -> Result<Json<Vec<ModeratorView>>, ModError> {
    let all = db::limited(pool(&state)?, async |tx| moderators::list(&mut **tx).await).await?;
    Ok(Json(all))
}

/// `POST /mod/moderators`: an [`AppointRequest`]. 200 with the name of the
/// account, which is a moderator from then on only if the request confirmed.
async fn appoint(
    OwnerOnly(actor): OwnerOnly,
    State(state): State<AppState>,
    body: Result<Bytes, BytesRejection>,
) -> Result<Json<Appointment>, ModError> {
    let body = body.map_err(|_| ModError::BadRequest)?;
    let AppointRequest { login, confirm } = object_from(&body)?;
    let owners = &state.settings.owners;
    // Book ch. 9 (errors as values): a refusal is an `Err`, so the
    // transaction is rolled back.
    let appointment = db::limited(pool(&state)?, async |tx| {
        moderators::appoint(tx, owners, actor, &login, confirm).await
    })
    .await?;
    if appointment.stored {
        tracing::info!("a moderator was appointed");
    }
    Ok(Json(appointment))
}

/// `POST /mod/moderators/{handle}/remove`: 204 when it did. A handle that is
/// unknown, malformed or already removed gets one and the same 404.
async fn remove_moderator(
    OwnerOnly(actor): OwnerOnly,
    State(state): State<AppState>,
    handle: Result<Path<String>, PathRejection>,
) -> Result<StatusCode, ModError> {
    let Path(handle) = handle.map_err(|_| ModError::NotFound)?;
    let handle = Handle::parse(&handle).ok_or(ModError::NotFound)?;
    let owners = &state.settings.owners;
    db::limited(pool(&state)?, async |tx| {
        moderators::remove(tx, owners, actor, &handle).await
    })
    .await?;
    tracing::info!("a moderator was removed");
    Ok(StatusCode::NO_CONTENT)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Whichever way a database error comes in, only running out of time
    /// counts as that.
    #[test]
    fn a_database_error_keeps_whether_it_was_late() {
        let late = || sqlx::Error::Io(std::io::ErrorKind::TimedOut.into());
        let other = || sqlx::Error::RowNotFound;
        for (error, expected) in [
            (ModError::from(late()), true),
            (AuthError::Database(late()).into(), true),
            (SanctionError::Db(late()).into(), true),
            (ModError::from(other()), false),
            (AuthError::Database(other()).into(), false),
            (SanctionError::Db(other()).into(), false),
        ] {
            let ModError::Db { late } = error else {
                panic!("{error:?}");
            };
            assert_eq!(late, expected);
        }
    }
}
