//! The account routes, the `Origin` check and CORS (ADR 023).

use axum::Json;
use axum::Router;
use axum::extract::{Request, State};
use axum::http::{HeaderMap, HeaderValue, Method, StatusCode, header};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use serde::Serialize;

use super::{AuthError, session, signed_in};
use crate::AppState;

/// `GET /me`, `POST /auth/logout` and, with the `dev-login` feature only,
/// `GET /auth/dev`.
pub(crate) fn router() -> Router<AppState> {
    let router = Router::new()
        .route("/me", get(me))
        .route("/auth/logout", post(logout));
    // Book ch. 14 (features): this line is compiled only when the crate is
    // built with `--features dev-login`. Without it the route does not
    // exist at all, so `/auth/dev` answers 404.
    #[cfg(feature = "dev-login")]
    let router = router.route("/auth/dev", get(dev::login));
    router
}

/// What `/me` tells the client about the signed-in account.
#[derive(Debug, Serialize)]
struct MeView {
    id: i64,
    /// The GitHub login, from which the first-login screen suggests a name.
    login: String,
    name: Option<String>,
    lang: Option<String>,
    track: Option<String>,
    /// The first-login profile is not done yet (Task 8).
    needs_profile: bool,
}

/// `GET /me`: the signed-in account, or 401.
// Book ch. 9 (? in handlers): the handler returns `Result`, and axum turns
// an `Err(AuthError)` into a response through `IntoResponse`, so `?`
// answers 401 or 500 by itself.
async fn me(State(state): State<AppState>, headers: HeaderMap) -> Result<Json<MeView>, AuthError> {
    let account = signed_in(state.pool.as_ref(), &headers).await?;
    Ok(Json(MeView {
        id: account.id,
        login: account.github_login,
        name: account.display_name,
        lang: account.lang,
        track: account.track,
        needs_profile: !account.profile_done,
    }))
}

/// `POST /auth/logout`: ends the session, if there is one, and deletes the
/// cookie. Always 204, so signing out twice is not an error.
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
        let cookie = sign_in(&state, &FakeProvider, &query.login).await?;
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
fn from_other_origin(headers: &HeaderMap, client_origin: Option<&str>) -> bool {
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

/// Middleware: CORS for the account routes. Only the client's origin may
/// call them from a page, with the cookie (`credentials: 'include'`).
pub(crate) async fn cors(State(state): State<AppState>, request: Request, next: Next) -> Response {
    // The client's origin as a header value, when this request comes from it.
    let allowed = match (
        &state.settings.client_origin,
        request.headers().get(header::ORIGIN),
    ) {
        (Some(client), Some(origin)) if origin.as_bytes() == client.as_bytes() => {
            Some(origin.clone())
        }
        _ => None,
    };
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
    use super::*;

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
