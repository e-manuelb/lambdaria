//! The public content routes (spec 12.4, ADR 029): the outline, one
//! master's lesson, every technique and one track's workshop exercises, in
//! one language.
//!
//! They serve the JSON bytes the in-memory [`Catalog`] already holds: no
//! database query per request. They are public: no cookie is read, and
//! CORS allows `GET` from the client's origin without credentials. Nothing
//! from `lambdaria-quiz` is in them (ADR 004): the catalog's assessment is
//! never served.

use axum::Router;
use axum::body::Bytes;
use axum::extract::{Path, Query, Request, State};
use axum::http::{HeaderMap, HeaderValue, Method, StatusCode, header};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use lambdaria_shared::content::{Lang, MasterId, Track};
use serde::Deserialize;

use super::store::{Catalog, lang_of};
use crate::AppState;
use crate::auth::routes::client_origin_of;

/// How long a browser or the proxy may reuse an answer without asking.
/// The content changes only with a deploy, and the ETag carries the
/// version, so a stale copy lasts five minutes at most.
const CACHE_CONTROL: &str = "public, max-age=300";

/// `GET /content/outline`, `GET /content/master/{master_id}`,
/// `GET /content/techniques` and `GET /content/workshop/{track}`, each with
/// `?lang=pt|en`.
pub(crate) fn router() -> Router<AppState> {
    Router::new()
        .route("/content/outline", get(outline))
        .route("/content/master/{master_id}", get(master))
        .route("/content/techniques", get(techniques))
        .route("/content/workshop/{track}", get(workshop))
}

/// The `?lang=` of every content route, and of the build profile.
#[derive(Debug, Deserialize)]
pub(crate) struct LangQuery {
    lang: Option<String>,
}

impl LangQuery {
    /// The language asked for; Portuguese when it is missing or unknown,
    /// as every master has a Portuguese lesson.
    pub(crate) fn lang(&self) -> Lang {
        self.lang.as_deref().and_then(lang_of).unwrap_or(Lang::Pt)
    }
}

/// `GET /content/outline?lang=`: tracks, islands, masters and bosses,
/// without any lesson body.
// Book ch. 10 (traits): each handler argument is an extractor, a type that
// implements axum's `FromRequestParts` trait. axum calls that trait to
// build `State`, `Query` and `HeaderMap` from the request before the
// handler runs, and answers 400 by itself if a `Query` does not parse.
async fn outline(
    State(state): State<AppState>,
    Query(query): Query<LangQuery>,
    headers: HeaderMap,
) -> Response {
    let lang = query.lang();
    serve(&state, &headers, lang, "outline", |catalog| {
        catalog.outline(lang)
    })
}

/// `GET /content/master/{master_id}?lang=`: one master's lesson, fetched
/// when the player opens it. 404 for a master that is not in the catalog.
async fn master(
    State(state): State<AppState>,
    Path(master_id): Path<String>,
    Query(query): Query<LangQuery>,
    headers: HeaderMap,
) -> Response {
    let lang = query.lang();
    // Book ch. 6 (Option): an id that is not kebab-case cannot name a
    // master, so it becomes `None`; `and_then` below keeps it `None`, and a
    // valid id the catalog does not have gives `None` too. Both are 404.
    let master = MasterId::new(master_id).ok();
    let path = match &master {
        Some(id) => format!("master/{id}"),
        None => String::new(),
    };
    serve(&state, &headers, lang, &path, |catalog| {
        master.as_ref().and_then(|id| catalog.lesson(id, lang))
    })
}

/// `GET /content/workshop/{track}?lang=`: the track's workshop exercises, a
/// JSON array of `ExerciseView` in the order to show them. A track without
/// exercises answers `[]`; 404 only for an id that is no track.
///
/// The solutions cannot be here: the catalog never had them.
async fn workshop(
    State(state): State<AppState>,
    Path(track): Path<String>,
    Query(query): Query<LangQuery>,
    headers: HeaderMap,
) -> Response {
    let lang = query.lang();
    let track = Track::from_id(&track);
    let path = match track {
        Some(track) => format!("workshop/{track}"),
        None => String::new(),
    };
    serve(&state, &headers, lang, &path, |catalog| {
        track.and_then(|track| catalog.workshop(track, lang))
    })
}

/// `GET /content/techniques?lang=`: every technique, for the backpack.
async fn techniques(
    State(state): State<AppState>,
    Query(query): Query<LangQuery>,
    headers: HeaderMap,
) -> Response {
    let lang = query.lang();
    serve(&state, &headers, lang, "techniques", |catalog| {
        catalog.techniques(lang)
    })
}

/// Answers with the bytes `pick` finds in the catalog: 503 without a
/// catalog, 404 when `pick` finds nothing, 304 when the client already has
/// this version, and 200 with the JSON otherwise.
fn serve(
    state: &AppState,
    headers: &HeaderMap,
    lang: Lang,
    path: &str,
    pick: impl FnOnce(&Catalog) -> Option<&Bytes>,
) -> Response {
    let Some(catalog) = state.catalog.as_deref() else {
        return StatusCode::SERVICE_UNAVAILABLE.into_response();
    };
    let Some(body) = pick(catalog) else {
        return StatusCode::NOT_FOUND.into_response();
    };
    // The version id changes with every import, so a tag never outlives
    // the content it names.
    let etag = format!("\"{}-{}-{path}\"", catalog.version(), lang.code());
    let validators = [
        (header::ETAG, etag.clone()),
        (header::CACHE_CONTROL, CACHE_CONTROL.to_owned()),
    ];
    if has_tag(headers, &etag) {
        return (StatusCode::NOT_MODIFIED, validators).into_response();
    }
    // Cloning `Bytes` copies a pointer and bumps a count, not the JSON.
    (
        [(header::CONTENT_TYPE, "application/json")],
        validators,
        body.clone(),
    )
        .into_response()
}

/// Whether `If-None-Match` lists `etag` (or `*`). The comparison is the
/// weak one HTTP asks for here, so a `W/` prefix is ignored.
fn has_tag(headers: &HeaderMap, etag: &str) -> bool {
    headers
        .get_all(header::IF_NONE_MATCH)
        .iter()
        .filter_map(|value| value.to_str().ok())
        .flat_map(|value| value.split(','))
        .map(str::trim)
        .any(|tag| tag == "*" || tag.strip_prefix("W/").unwrap_or(tag) == etag)
}

/// Middleware: CORS for the content routes. Only the client's origin may
/// read them from a page, with `GET` and without credentials: they need no
/// cookie, so the browser is never told to send one.
pub(crate) async fn cors(State(state): State<AppState>, request: Request, next: Next) -> Response {
    let allowed = client_origin_of(request.headers(), state.settings.client_origin.as_deref());
    // A preflight from the client's origin is answered here and offers
    // `GET` only; from any other origin it gets no CORS headers.
    let mut response = match (&allowed, request.method()) {
        (Some(_), &Method::OPTIONS) => {
            let mut preflight = StatusCode::NO_CONTENT.into_response();
            let headers = preflight.headers_mut();
            headers.insert(
                header::ACCESS_CONTROL_ALLOW_METHODS,
                HeaderValue::from_static("GET"),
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
    }
    response
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn if_none_match_rules() {
        let tag = "\"7-pt-outline\"";
        let with = |value: &str| {
            let mut headers = HeaderMap::new();
            headers.insert(header::IF_NONE_MATCH, HeaderValue::from_str(value).unwrap());
            headers
        };
        assert!(has_tag(&with(tag), tag));
        assert!(has_tag(&with("W/\"7-pt-outline\""), tag));
        assert!(has_tag(&with("\"x\", \"7-pt-outline\""), tag));
        assert!(has_tag(&with("*"), tag));
        assert!(!has_tag(&with("\"8-pt-outline\""), tag));
        assert!(!has_tag(&with("7-pt-outline"), tag));
        assert!(!has_tag(&HeaderMap::new(), tag));
    }

    #[test]
    fn missing_or_unknown_lang_is_pt() {
        let query = |lang: Option<&str>| LangQuery {
            lang: lang.map(str::to_owned),
        };
        assert_eq!(query(None).lang(), Lang::Pt);
        assert_eq!(query(Some("xx")).lang(), Lang::Pt);
        assert_eq!(query(Some("")).lang(), Lang::Pt);
        assert_eq!(query(Some("en")).lang(), Lang::En);
    }
}
