//! The account routes, the `Origin` check and CORS (ADR 023).

use axum::Json;
use axum::Router;
use axum::body::Bytes;
use axum::extract::{Query, Request, State};
use axum::http::{HeaderMap, HeaderValue, Method, StatusCode, header};
use axum::middleware::Next;
use axum::response::{IntoResponse, Redirect, Response};
use axum::routing::{get, post};
use lambdaria_shared::moderation::{OwnAppeal, OwnSanction, Role};
use lambdaria_shared::protocol::Lang;
use serde::{Deserialize, Serialize};
use sqlx::PgPool;

use super::oauth_state::{self, LoginStart, STATE_TTL};
use super::session::Token;
use super::{
    Account, AuthError, IdentityProvider, LoginRefusal, session, sign_in, signed_in_even_banned,
};
use crate::AppState;
use crate::config::Owners;
use crate::db;
use crate::moderation::appeals;
use crate::moderation::role_of;
use crate::moderation::routes::object_from;
use crate::moderation::sanctions::{self, ActiveSanctions};
use crate::privacy::{self, PrivacyError};

/// `GET /me`, `POST /me/profile`, `POST /me/name`, `POST /me/terms`,
/// `GET /me/export`, `POST /me/delete`,
/// `GET /me/blocks`, `POST /me/blocks/{handle}/remove`, `POST /me/appeal`,
/// `GET /me/reports`, `POST /me/reports/seen`, `POST /me/progress/claim`,
/// `POST /auth/logout`, the GitHub login (`GET /auth/github/start` and
/// `GET /auth/github/callback`), `POST /me/look` and, with the `dev-login`
/// feature only, `GET /auth/dev`.
pub(crate) fn router() -> Router<AppState> {
    let router = Router::new()
        .route("/me", get(me))
        .route("/me/profile", post(super::profile::save))
        .route("/me/name", post(super::name::save))
        .route("/me/terms", post(super::terms::accept))
        .route("/me/export", get(export))
        .route("/me/delete", post(delete))
        .route("/me/blocks", get(super::blocks::list))
        .route("/me/blocks/{handle}/remove", post(super::blocks::remove))
        .route("/me/appeal", post(super::moderation::appeal))
        .route("/me/reports", get(super::moderation::reports))
        .route("/me/reports/seen", post(super::moderation::reports_seen))
        .route("/me/progress/claim", post(super::claim::claim))
        .route("/auth/logout", post(logout))
        .route("/auth/github/start", get(github_start))
        .route("/auth/github/callback", get(github_callback))
        .route("/me/look", post(super::look::change));
    // Book ch. 14 (features): this line is compiled only when the crate is
    // built with `--features dev-login`. Without it the route does not
    // exist at all, so `/auth/dev` answers 404.
    #[cfg(feature = "dev-login")]
    let router = router.route("/auth/dev", get(dev::login));
    router
}

/// What `/me` tells the client about the signed-in account.
#[derive(Debug, Serialize)]
pub(crate) struct MeView {
    id: i64,
    /// The user name at the identity provider (GitHub for now), from which
    /// the first-login screen suggests a name.
    login: String,
    name: Option<String>,
    /// The moderator's message, while the name is one they reset and the
    /// player has not saved another: the client then asks for one. `null`
    /// otherwise. An older client ignores it.
    name_reset: Option<String>,
    lang: Option<String>,
    track: Option<String>,
    /// The first-login screen is due: no profile yet, or a track that is
    /// no track any more (`POST /me/profile`).
    needs_profile: bool,
    /// The terms changed since the account accepted them, and its profile is
    /// otherwise done (`POST /me/terms`). Until then it plays as a guest. An
    /// older client ignores it.
    needs_terms: bool,
    /// Whether the GitHub login works on this server.
    login_available: bool,
    /// The ban the account is under, with its rule and the message to the
    /// player, or `null`.
    ban: Option<OwnSanction>,
    /// The same for a chat mute. An older client ignores both fields.
    mute: Option<OwnSanction>,
    /// The appeals it sent, of an active sanction or decided lately: how the
    /// player reads "lifted" once the sanction is no longer shown.
    appeals: Vec<OwnAppeal>,
    /// How many reports in `GET /me/reports` have an answer it has not seen.
    reports_news: u32,
    /// What the account may do in moderation, or `null`. It only tells the
    /// client whether to show the panel: every route under `/mod` asks
    /// again for itself.
    role: Option<Role>,
}

impl MeView {
    /// The view of `account`, with its sanctions and appeals as they are now;
    /// `owners` and `login_available` as in [`AppState`]. The reads share the
    /// time limit of one [`db::limited`], so a locked table is an error, not
    /// a wait without end.
    pub(crate) async fn load(
        pool: &PgPool,
        owners: &Owners,
        account: Account,
        login_available: bool,
    ) -> Result<MeView, AuthError> {
        let (active, appeals, reports_news, role) = db::limited(pool, async |tx| {
            // Book ch. 4 (references): `&mut **tx` lends out the connection
            // inside the transaction, for one read at a time.
            let active = sanctions::active(&mut **tx, account.id).await?;
            let appeals = appeals::own(&mut **tx, account.id).await?;
            // A banned player can open neither the list nor the panel, so
            // there is no news and no role to show.
            let reports_news = if account.banned {
                0
            } else {
                appeals::reports_news(&mut **tx, account.id).await?
            };
            // The panel is closed under old terms too (`Actor`).
            let role = if account.banned || !account.accepted_terms() {
                None
            } else {
                role_of(&mut **tx, owners, account.id).await?
            };
            Ok::<_, AuthError>((active, appeals, reports_news, role))
        })
        .await?;
        let ActiveSanctions { mute, ban } = active;
        // Book ch. 4 (ownership): asked before the fields below move out
        // of `account`.
        let needs_profile = account.needs_profile();
        let needs_terms = account.needs_terms();
        Ok(MeView {
            id: account.id,
            login: account.login,
            name: account.display_name,
            name_reset: account.name_reset_message,
            lang: account.lang,
            track: account.track,
            needs_profile,
            needs_terms,
            login_available,
            ban,
            mute,
            appeals,
            reports_news,
            role,
        })
    }
}

/// The body of `/me`'s 401: no account, but the client still learns
/// whether to offer the GitHub button or show "login unavailable".
#[derive(Debug, Serialize)]
struct SignedOutView {
    login_available: bool,
}

/// `GET /me`: the signed-in account, banned or not, or 401 with
/// `login_available`.
// Book ch. 9 (? in handlers): the handler returns `Result`, and axum turns
// an `Err(AuthError)` into a response through `IntoResponse`, so `?`
// answers 500 by itself. "Not signed in" is matched first, to add a body.
async fn me(State(state): State<AppState>, headers: HeaderMap) -> Result<Response, AuthError> {
    let login_available = state.login_available();
    let account = match signed_in_even_banned(state.pool.as_ref(), &headers).await {
        Ok(account) => account,
        Err(AuthError::NotSignedIn) => {
            let body = Json(SignedOutView { login_available });
            return Ok((StatusCode::UNAUTHORIZED, body).into_response());
        }
        Err(error) => return Err(error),
    };
    // A signed-in account always comes with a pool.
    let pool = state.pool.as_ref().ok_or(AuthError::NotSignedIn)?;
    let view = MeView::load(pool, &state.settings.owners, account, login_available).await?;
    Ok(Json(view).into_response())
}

/// `POST /auth/logout`: ends the session, if there is one, and deletes the
/// cookie. Always 204, so signing out twice is not an error. It never looks
/// at the account, so a banned player signs out like anyone else.
async fn logout(State(state): State<AppState>, headers: HeaderMap) -> Result<Response, AuthError> {
    if let (Some(pool), Some(token)) = (state.pool.as_ref(), session::token_from(&headers)) {
        session::delete(pool, &token).await?;
    }
    Ok((
        StatusCode::NO_CONTENT,
        [(header::SET_COOKIE, session::clear_cookie())],
    )
        .into_response())
}

/// `GET /me/export`: everything stored about the signed-in account, as a
/// JSON file to download (ADR 028).
///
/// A `GET`, so the general `Origin` check lets it through; it checks the
/// origin itself, because the answer is personal data: a page on another
/// site gets 403 (CORS would already stop it from reading the answer).
/// 503 while another export of the account runs, or
/// [`EXPORTS_AT_ONCE`](crate::export_places::EXPORTS_AT_ONCE) of others.
async fn export(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Response, PrivacyError> {
    if from_other_origin(&headers, state.settings.client_origin.as_deref()) {
        return Err(PrivacyError::OtherOrigin);
    }
    let account = signed_in_even_banned(state.pool.as_ref(), &headers).await?;
    // A signed-in account always comes with a pool.
    let pool = state.pool.as_ref().ok_or(AuthError::NotSignedIn)?;
    // The export may outlive this request, so it owns what it uses. A clone
    // of the pool is another handle to the same connections.
    let pool = pool.clone();
    let export = async move {
        // `None`: deleted between the session check and the export.
        let export = privacy::export(&pool, account.id)
            .await?
            .ok_or(AuthError::NotSignedIn)?;
        // `Json` sets `Content-Type: application/json`.
        Ok(Json(export).into_response())
    };
    let file = state.exports.run(account.id, export).await?;
    tracing::info!("exported an account's data");
    let disposition = format!(
        "attachment; filename=\"lambdaria-export-{}.json\"",
        account.id
    );
    Ok((
        [
            (header::CONTENT_DISPOSITION, disposition),
            // Personal data: no cache keeps a copy.
            (header::CACHE_CONTROL, "no-store".to_string()),
        ],
        file,
    )
        .into_response())
}

/// The body of `POST /me/delete`.
#[derive(Debug, Deserialize)]
struct DeleteForm {
    confirm: bool,
}

/// `POST /me/delete` with `{"confirm": true}`: deletes the signed-in
/// account (ADR 028), closes its open WebSocket connections and clears the
/// session cookie. Anything else in the body is refused with 400.
///
/// The `Origin` check (`check_origin`) has already run, as for every
/// `POST`.
// Book ch. 9 (errors as values): the body is read as bytes and parsed
// here, so a missing body, bad JSON, or `confirm` that is not `true` all
// become the same `NotConfirmed`, rather than axum's own rejections.
// `object_from` also refuses `[true]`, which serde would take for the form.
async fn delete(
    State(state): State<AppState>,
    headers: HeaderMap,
    body: Bytes,
) -> Result<Response, PrivacyError> {
    let account = signed_in_even_banned(state.pool.as_ref(), &headers).await?;
    let confirmed = object_from::<DeleteForm>(&body).is_ok_and(|form| form.confirm);
    if !confirmed {
        return Err(PrivacyError::NotConfirmed);
    }
    let pool = state.pool.as_ref().ok_or(AuthError::NotSignedIn)?;
    // Rare, and accepted: out of time during the commit itself, the account
    // may be gone all the same ([`db::limited_to`]). The answer is then an
    // error, and its connections are not closed.
    let related = privacy::delete(pool, account.id).await?;
    // After the commit: the account is gone, so its connections go too.
    let closed = state.rooms.close_account(account.id);
    // Those connected send their friend lists again, without this account.
    for other in related {
        state.watchers.friends_changed(other);
    }
    // Counts only, never the id (ADR 010).
    tracing::info!(connections = closed, "deleted an account");
    Ok((
        StatusCode::NO_CONTENT,
        [(header::SET_COOKIE, session::clear_cookie())],
    )
        .into_response())
}

/// The query of `/auth/github/start`. Every field is optional text, so a
/// missing or odd value is refused by the handler, not by a parse error.
#[derive(Debug, Deserialize)]
struct StartQuery {
    /// `1` when the 16+ box of the entry screen is ticked.
    age: Option<String>,
    /// The language picked on the entry screen: `pt` or `en`.
    lang: Option<String>,
}

/// `GET /auth/github/start?age=1&lang=pt|en`: starts a GitHub login.
///
/// 503 when login is unavailable, 400 without the 16+ confirmation;
/// otherwise sets the state cookie and redirects to GitHub.
async fn github_start(
    State(state): State<AppState>,
    Query(query): Query<StartQuery>,
) -> Result<Response, AuthError> {
    // Book ch. 6 (let else): take the provider out of the `Option`, or
    // answer 503 right away.
    let Some(github) = state.github.as_ref().filter(|_| state.login_available()) else {
        return Ok(StatusCode::SERVICE_UNAVAILABLE.into_response());
    };
    if query.age.as_deref() != Some("1") {
        return Ok(StatusCode::BAD_REQUEST.into_response());
    }
    // An unknown or missing language falls back to the default plaza's.
    let lang = query
        .lang
        .as_deref()
        .and_then(Lang::from_tag)
        .unwrap_or(Lang::Pt);
    let start = LoginStart {
        state: Token::generate()?,
        lang,
    };
    if !state.pending_logins.insert(start.state.clone(), STATE_TTL) {
        tracing::warn!("too many logins in progress");
        return Ok(StatusCode::SERVICE_UNAVAILABLE.into_response());
    }
    tracing::info!("login started");
    let location = github.authorize_url(&start.state.to_hex());
    Ok((
        [(header::SET_COOKIE, start.set_cookie())],
        Redirect::to(&location),
    )
        .into_response())
}

/// The query GitHub sends back to the callback: `code` and `state` on
/// success, `error` (such as `access_denied`) and `state` when the player
/// cancelled.
// No `Debug`: the code must never end up in a log line.
#[derive(Deserialize)]
struct CallbackQuery {
    code: Option<String>,
    state: Option<String>,
    error: Option<String>,
}

/// `GET /auth/github/callback?code&state`: finishes a GitHub login and
/// sends the browser back to the client, signed in, or with
/// `?login=cancelled|not_allowed|banned|unavailable|failed`. The state cookie
/// is deleted either way.
async fn github_callback(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<CallbackQuery>,
) -> Response {
    let Some(origin) = state.settings.client_origin.as_deref() else {
        // Nowhere to send the browser back to: login is unavailable.
        return StatusCode::SERVICE_UNAVAILABLE.into_response();
    };
    let clear_state = (header::SET_COOKIE, oauth_state::clear_cookie());
    match finish_oauth_login(&state, &headers, query).await {
        Ok(session_cookie) => (
            // Two `Set-Cookie` headers: an array of pairs appends both.
            [clear_state, (header::SET_COOKIE, session_cookie)],
            Redirect::to(&format!("{origin}/")),
        )
            .into_response(),
        Err(refusal) => {
            tracing::info!(reason = refusal.as_str(), "login refused");
            (
                [clear_state],
                Redirect::to(&format!("{origin}/?login={}", refusal.as_str())),
            )
                .into_response()
        }
    }
}

/// The checks of the callback, in order; the first that fails decides the
/// reason. Returns the session cookie.
// Book ch. 9 (the ? operator): `Option`s become a refusal with
// `ok_or(..)?`, and `sign_in`'s `AuthError` becomes one through
// `From<AuthError> for LoginRefusal`, so the flow reads top to bottom.
async fn finish_oauth_login(
    state: &AppState,
    headers: &HeaderMap,
    query: CallbackQuery,
) -> Result<String, LoginRefusal> {
    let github = state
        .github
        .as_ref()
        .filter(|_| state.login_available())
        .ok_or(LoginRefusal::Unavailable)?;
    // The state must match this browser's cookie (it started the login)
    // and still be pending on the server (single use, not expired).
    let started = LoginStart::from_headers(headers).ok_or(LoginRefusal::Failed)?;
    let returned = query
        .state
        .as_deref()
        .and_then(Token::from_hex)
        .ok_or(LoginRefusal::Failed)?;
    if returned != started.state || !state.pending_logins.take(&started.state) {
        return Err(LoginRefusal::Failed);
    }
    if query.error.is_some() {
        return Err(LoginRefusal::Cancelled);
    }
    let code = query.code.ok_or(LoginRefusal::Failed)?;
    // Book ch. 17 (async): this await covers both calls to GitHub and the
    // database writes; the task waits here without blocking a thread.
    Ok(sign_in(state, github, &code, Some(started.lang)).await?)
}

/// The local-only dev login (`dev-login` feature).
#[cfg(feature = "dev-login")]
mod dev {
    use axum::extract::{Query, State};
    use axum::http::{StatusCode, header};
    use axum::response::{IntoResponse, Redirect, Response};
    use serde::Deserialize;

    use crate::AppState;
    use crate::auth::provider::FakeProvider;
    use crate::auth::{AuthError, sign_in};

    #[derive(Debug, Deserialize)]
    pub(super) struct DevQuery {
        login: String,
    }

    /// `GET /auth/dev?login=<name>`: signs in the fake user `<name>`, if the
    /// allowlist lets them, then goes back to the client (or answers 204
    /// when no client origin is set).
    pub(super) async fn login(
        State(state): State<AppState>,
        Query(query): Query<DevQuery>,
    ) -> Result<Response, AuthError> {
        let cookie = sign_in(&state, &FakeProvider, &query.login, None).await?;
        let headers = [(header::SET_COOKIE, cookie)];
        Ok(match &state.settings.client_origin {
            Some(origin) => (headers, Redirect::to(origin)).into_response(),
            None => (StatusCode::NO_CONTENT, headers).into_response(),
        })
    }
}

/// Whether a request carries an `Origin` header that is not the client's.
///
/// Browsers send `Origin` on every WebSocket upgrade and every `POST`, so a
/// request from a page on another site always has one. A request without
/// it comes from a program, not a browser, and carries no victim's cookie,
/// so it is let through. With no client origin configured, every `Origin`
/// is foreign.
pub(super) fn from_other_origin(headers: &HeaderMap, client_origin: Option<&str>) -> bool {
    match headers.get(header::ORIGIN) {
        None => false,
        Some(origin) => client_origin.is_none_or(|allowed| origin.as_bytes() != allowed.as_bytes()),
    }
}

/// Middleware: refuses with 403 a state-changing request (any method but
/// `GET`, `HEAD` and `OPTIONS`) or a WebSocket upgrade that comes from
/// another site's page. This stops cross-site request forgery and
/// cross-site WebSocket hijacking, which would ride the session cookie.
pub(crate) async fn check_origin(
    State(state): State<AppState>,
    request: Request,
    next: Next,
) -> Response {
    let safe_method = matches!(
        *request.method(),
        Method::GET | Method::HEAD | Method::OPTIONS
    );
    let upgrade = request
        .headers()
        .get(header::UPGRADE)
        .is_some_and(|value| value.as_bytes().eq_ignore_ascii_case(b"websocket"));
    if (!safe_method || upgrade)
        && from_other_origin(request.headers(), state.settings.client_origin.as_deref())
    {
        // The origin itself is not logged: logs carry counts only.
        tracing::info!("refused a request from another origin");
        return StatusCode::FORBIDDEN.into_response();
    }
    next.run(request).await
}

/// The request's `Origin`, as a header value, when it is the client's
/// origin; `None` for any other origin, or none at all.
pub(crate) fn client_origin_of(
    headers: &HeaderMap,
    client_origin: Option<&str>,
) -> Option<HeaderValue> {
    match (client_origin, headers.get(header::ORIGIN)) {
        (Some(client), Some(origin)) if origin.as_bytes() == client.as_bytes() => {
            Some(origin.clone())
        }
        _ => None,
    }
}

/// Middleware: CORS for the account routes. Only the client's origin may
/// call them from a page, with the cookie (`credentials: 'include'`).
pub(crate) async fn cors(State(state): State<AppState>, request: Request, next: Next) -> Response {
    let allowed = client_origin_of(request.headers(), state.settings.client_origin.as_deref());
    // A preflight from the client's origin is answered here; from any other
    // origin it gets no CORS headers, so the browser stops the real request.
    let mut response = match (&allowed, request.method()) {
        (Some(_), &Method::OPTIONS) => {
            let mut preflight = StatusCode::NO_CONTENT.into_response();
            let headers = preflight.headers_mut();
            headers.insert(
                header::ACCESS_CONTROL_ALLOW_METHODS,
                HeaderValue::from_static("GET, POST"),
            );
            headers.insert(
                header::ACCESS_CONTROL_ALLOW_HEADERS,
                HeaderValue::from_static("content-type"),
            );
            headers.insert(
                header::ACCESS_CONTROL_MAX_AGE,
                HeaderValue::from_static("600"),
            );
            preflight
        }
        _ => next.run(request).await,
    };
    let headers = response.headers_mut();
    // The answer depends on `Origin`, so caches must keep one per origin.
    headers.append(header::VARY, HeaderValue::from_static("origin"));
    if let Some(origin) = allowed {
        headers.insert(header::ACCESS_CONTROL_ALLOW_ORIGIN, origin);
        headers.insert(
            header::ACCESS_CONTROL_ALLOW_CREDENTIALS,
            HeaderValue::from_static("true"),
        );
    }
    response
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;

    /// The sanctions and the appeals are both in `sanctions`. `/me` itself
    /// never gets here with that table locked: its session check reads it
    /// first. So the view is loaded directly, for an account it only needs
    /// the id of.
    #[sqlx::test]
    async fn view_does_not_wait_for_locked_sanctions(pool: PgPool) {
        let load = async || {
            let account = Account {
                id: 1,
                login: "ana".to_string(),
                display_name: None,
                name_reset_message: None,
                lang: None,
                track: None,
                look: None,
                profile_done: false,
                terms_version: None,
                banned: false,
            };
            let owners = Owners::default();
            let view = MeView::load(&pool, &owners, account, true);
            // Far above the limit.
            tokio::time::timeout(Duration::from_secs(20), view)
                .await
                .expect("an answer")
        };
        let mut held = pool.begin().await.unwrap();
        sqlx::query("LOCK TABLE sanctions IN ACCESS EXCLUSIVE MODE")
            .execute(&mut *held)
            .await
            .unwrap();
        let error = load().await.unwrap_err();
        assert!(matches!(error, AuthError::Database(_)), "{error}");
        held.rollback().await.unwrap();
        assert_eq!(load().await.unwrap().id, 1);
    }

    #[test]
    fn origin_rules() {
        let with = |origin: &str| {
            let mut headers = HeaderMap::new();
            headers.insert(header::ORIGIN, origin.parse().unwrap());
            headers
        };
        let client = Some("https://staging.lambdaria.dev");
        assert!(!from_other_origin(
            &with("https://staging.lambdaria.dev"),
            client
        ));
        assert!(from_other_origin(&with("https://evil.example"), client));
        assert!(from_other_origin(&with("null"), client));
        // A program (no `Origin`) is let through.
        assert!(!from_other_origin(&HeaderMap::new(), client));
        // Unset: every browser origin is foreign.
        assert!(from_other_origin(
            &with("https://staging.lambdaria.dev"),
            None
        ));
        assert!(!from_other_origin(&HeaderMap::new(), None));
    }
}
