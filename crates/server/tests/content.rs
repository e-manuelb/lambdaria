//! The public content routes (M3 Task 7): the outline, one master's lesson
//! and the techniques, served from the in-memory catalog with version
//! ETags, against the synthetic fixtures of `crates/content/tests/fixtures`.

use std::sync::Arc;

use axum::Router;
use axum::body::Body;
use axum::http::{HeaderMap, Method, Request, StatusCode, header};
use lambdaria_content::bundle;
use lambdaria_content::cross::QuizOnly;
use lambdaria_content::quiz;
use lambdaria_server::content::import;
use lambdaria_server::content::store::{Catalog, ContentStore};
use lambdaria_server::{Settings, app_with_content};
use lambdaria_shared::content::Lang;
use lambdaria_shared::lesson::{LessonView, Outline, TechniqueView};
use lambdaria_shared::workshop::{ExerciseView, Runtime};
use sqlx::PgPool;
use tower::ServiceExt;

mod support;

use support::content::{
    BossNames, content_dir, distinctive_lines, fixtures, quiz_dir, quiz_strings,
};

const CLIENT_ORIGIN: &str = "http://127.0.0.1:8081";

// ---------------------------------------------------------------------------
// Helpers
// ---------------------------------------------------------------------------

/// Imports the fixtures (with the quiz) and loads the active catalog.
async fn catalog(pool: &PgPool) -> Arc<Catalog> {
    import::run(pool, &content_dir(), Some(&quiz_dir()), None)
        .await
        .expect("the fixtures import");
    ContentStore::load_active(pool)
        .await
        .expect("the catalog loads")
}

/// Imports the Python fixture, the one with workshop exercises (it has no
/// quiz), and loads the active catalog.
async fn python_catalog(pool: &PgPool) -> Arc<Catalog> {
    import::run(pool, &fixtures().join("python-content"), None, None)
        .await
        .expect("the Python fixture imports");
    ContentStore::load_active(pool)
        .await
        .expect("the catalog loads")
}

/// The app with the client origin set and the given catalog.
fn app(pool: &PgPool, catalog: Option<Arc<Catalog>>) -> Router {
    let settings = Settings {
        client_origin: Some(CLIENT_ORIGIN.to_owned()),
        ..Settings::default()
    };
    app_with_content(settings, Some(pool.clone()), catalog)
}

/// One answer: status, headers and body.
struct Answer {
    status: StatusCode,
    headers: HeaderMap,
    body: Vec<u8>,
}

impl Answer {
    fn header(&self, name: header::HeaderName) -> Option<&str> {
        self.headers.get(name).map(|value| value.to_str().unwrap())
    }

    fn text(&self) -> String {
        String::from_utf8(self.body.clone()).unwrap()
    }
}

async fn send(app: &Router, request: Request<Body>) -> Answer {
    let response = app.clone().oneshot(request).await.unwrap();
    let status = response.status();
    let headers = response.headers().clone();
    let body = axum::body::to_bytes(response.into_body(), 1 << 20)
        .await
        .unwrap()
        .to_vec();
    Answer {
        status,
        headers,
        body,
    }
}

/// Every file of the public content tree, concatenated.
fn public_text(dir: &std::path::Path) -> String {
    let mut text = String::new();
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            text.push_str(&public_text(&path));
        } else {
            text.push_str(&std::fs::read_to_string(&path).unwrap());
            text.push('\n');
        }
    }
    text
}

async fn get(app: &Router, uri: &str) -> Answer {
    send(app, Request::get(uri).body(Body::empty()).unwrap()).await
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[sqlx::test]
async fn outline_lists_tracks_islands_masters(pool: PgPool) {
    let catalog = catalog(&pool).await;
    let app = app(&pool, Some(catalog.clone()));
    let built = bundle::build(&content_dir(), Some(&quiz_dir()), None, QuizOnly::Error).unwrap();

    for lang in Lang::ALL {
        let answer = get(&app, &format!("/content/outline?lang={}", lang.code())).await;
        assert_eq!(answer.status, StatusCode::OK);
        assert_eq!(
            answer.header(header::CONTENT_TYPE),
            Some("application/json")
        );
        let outline: Outline = serde_json::from_slice(&answer.body).unwrap();
        assert_eq!(outline.version, u32::try_from(catalog.version()).unwrap());
        assert_eq!(outline.tracks, built.views[&lang].outline.tracks);
        let island = &outline.tracks[0].islands[0];
        let masters: Vec<&str> = island.masters.iter().map(|m| m.id.as_str()).collect();
        assert_eq!(masters, ["round-trip-time", "packet-loss"]);
        assert_eq!(island.bosses.len(), 1);

        // Spec 12.4: each master is fetched when it is opened, so the
        // outline holds no lesson body (no chapter, file or greeting).
        let text = answer.text();
        for view in &built.views[&lang].lessons {
            let body = view.view.hello.iter().chain([&view.view.after]);
            for line in body.filter(|line| line.len() >= 12) {
                assert!(!text.contains(line.as_str()), "lesson text {line:?}");
            }
        }
        for field in ["\"chapters\"", "\"files\"", "\"hello\"", "\"variants\""] {
            assert!(!text.contains(field), "{field} in the outline");
        }
    }
}

#[sqlx::test]
async fn master_view_in_each_language(pool: PgPool) {
    let catalog = catalog(&pool).await;
    let app = app(&pool, Some(catalog));
    let built = bundle::build(&content_dir(), Some(&quiz_dir()), None, QuizOnly::Error).unwrap();

    for lang in Lang::ALL {
        for entry in &built.views[&lang].lessons {
            let uri = format!("/content/master/{}?lang={}", entry.master, lang.code());
            let answer = get(&app, &uri).await;
            assert_eq!(answer.status, StatusCode::OK, "{uri}");
            let view: LessonView = serde_json::from_slice(&answer.body).unwrap();
            assert_eq!(view, entry.view, "{uri}");
        }
    }
    // The two languages really differ.
    let pt = get(&app, "/content/master/round-trip-time?lang=pt").await;
    let en = get(&app, "/content/master/round-trip-time?lang=en").await;
    assert_ne!(pt.body, en.body);

    // The techniques: every master's, once each, per language.
    for lang in Lang::ALL {
        let answer = get(&app, &format!("/content/techniques?lang={}", lang.code())).await;
        assert_eq!(answer.status, StatusCode::OK);
        let techniques: Vec<TechniqueView> = serde_json::from_slice(&answer.body).unwrap();
        let mut expected: Vec<TechniqueView> = built.views[&lang]
            .lessons
            .iter()
            .flat_map(|entry| entry.view.techniques.clone())
            .collect();
        expected.sort_by(|a, b| a.id.cmp(&b.id));
        assert_eq!(techniques, expected);
        assert_eq!(techniques.len(), 3);
    }
}

#[sqlx::test]
async fn unknown_master_is_404(pool: PgPool) {
    let app = app(&pool, Some(catalog(&pool).await));
    for uri in [
        "/content/master/no-such-master?lang=pt",
        "/content/master/no-such-master",
        // Not even a valid id.
        "/content/master/Not_An_Id?lang=en",
    ] {
        let answer = get(&app, uri).await;
        assert_eq!(answer.status, StatusCode::NOT_FOUND, "{uri}");
    }
}

#[sqlx::test]
async fn missing_lang_defaults_to_pt(pool: PgPool) {
    let catalog = catalog(&pool).await;
    let app = app(&pool, Some(catalog.clone()));
    let version = catalog.version();
    for path in [
        "/content/outline",
        "/content/master/packet-loss",
        "/content/techniques",
    ] {
        let pt = get(&app, &format!("{path}?lang=pt")).await;
        assert_eq!(pt.status, StatusCode::OK, "{path}");
        for uri in [
            path.to_owned(),
            format!("{path}?lang=xx"),
            format!("{path}?lang="),
        ] {
            let answer = get(&app, &uri).await;
            assert_eq!(answer.status, StatusCode::OK, "{uri}");
            assert_eq!(answer.body, pt.body, "{uri} is the pt answer");
            let etag = answer.header(header::ETAG).unwrap();
            assert!(etag.starts_with(&format!("\"{version}-pt-")), "{etag}");
        }
    }
}

#[sqlx::test]
async fn etag_and_304(pool: PgPool) {
    let catalog = catalog(&pool).await;
    let app = app(&pool, Some(catalog.clone()));
    let version = catalog.version();

    let cases = [
        (
            "/content/outline?lang=en",
            format!("\"{version}-en-outline\""),
        ),
        (
            "/content/master/round-trip-time?lang=pt",
            format!("\"{version}-pt-master/round-trip-time\""),
        ),
        (
            "/content/techniques?lang=en",
            format!("\"{version}-en-techniques\""),
        ),
    ];
    for (uri, etag) in &cases {
        let first = get(&app, uri).await;
        assert_eq!(first.status, StatusCode::OK, "{uri}");
        assert_eq!(first.header(header::ETAG), Some(etag.as_str()), "{uri}");
        assert_eq!(
            first.header(header::CACHE_CONTROL),
            Some("public, max-age=300")
        );

        // The same tag back: 304, no body, the same validators.
        for sent in [
            etag.clone(),
            format!("\"other\", {etag}"),
            format!("W/{etag}"),
        ] {
            let request = Request::get(*uri)
                .header(header::IF_NONE_MATCH, sent.as_str())
                .body(Body::empty())
                .unwrap();
            let again = send(&app, request).await;
            assert_eq!(again.status, StatusCode::NOT_MODIFIED, "{uri} {sent}");
            assert!(again.body.is_empty());
            assert_eq!(again.header(header::ETAG), Some(etag.as_str()));
            assert_eq!(
                again.header(header::CACHE_CONTROL),
                Some("public, max-age=300")
            );
        }

        // A tag from another version or language: the full answer.
        let request = Request::get(*uri)
            .header(
                header::IF_NONE_MATCH,
                format!("\"{}-pt-outline\"", version + 1),
            )
            .body(Body::empty())
            .unwrap();
        let stale = send(&app, request).await;
        assert_eq!(stale.status, StatusCode::OK);
        assert_eq!(stale.body, first.body);
    }
}

#[sqlx::test]
async fn no_catalog_is_503(pool: PgPool) {
    let app = app(&pool, None);
    for uri in [
        "/content/outline?lang=pt",
        "/content/master/round-trip-time?lang=en",
        "/content/techniques",
        "/content/workshop/python",
    ] {
        let answer = get(&app, uri).await;
        assert_eq!(answer.status, StatusCode::SERVICE_UNAVAILABLE, "{uri}");
        assert!(answer.header(header::ETAG).is_none());
    }
}

#[sqlx::test]
async fn responses_contain_no_quiz_text(pool: PgPool) {
    let catalog = catalog(&pool).await;
    let app = app(&pool, Some(catalog));
    let built = bundle::build(&content_dir(), Some(&quiz_dir()), None, QuizOnly::Error).unwrap();

    let mut bodies = Vec::new();
    for lang in Lang::ALL {
        let code = lang.code();
        bodies.push(get(&app, &format!("/content/outline?lang={code}")).await);
        bodies.push(get(&app, &format!("/content/techniques?lang={code}")).await);
        // Every fixture master.
        for entry in &built.views[&lang].lessons {
            let uri = format!("/content/master/{}?lang={code}", entry.master);
            bodies.push(get(&app, &uri).await);
        }
    }
    assert_eq!(bodies.len(), 2 * (2 + 2));
    // The exercises live in another fixture: a second import, a second app.
    let python = self::app(&pool, Some(python_catalog(&pool).await));
    for lang in Lang::ALL {
        let uri = format!("/content/workshop/python?lang={}", lang.code());
        let answer = get(&python, &uri).await;
        assert!(answer.text().contains("ticket-total"));
        bodies.push(answer);
    }

    let quiz = quiz::load_tree(&quiz_dir()).unwrap();
    // Boss names are left out: the outline shows them on purpose.
    let strings = quiz_strings(&quiz, BossNames::Exclude);
    // A line that the public lesson files also have (a common code line
    // such as `public static void main(String[] args) {`) is not a leak.
    let public = public_text(&content_dir());
    let lines: Vec<&str> = distinctive_lines(&strings)
        .into_iter()
        .filter(|line| !public.contains(line))
        .collect();
    assert!(lines.len() > 30, "the fixture quiz texts were collected");
    for answer in &bodies {
        assert_eq!(answer.status, StatusCode::OK);
        let text = answer.text();
        for line in &lines {
            assert!(!text.contains(line), "quiz text {line:?} in a response");
        }
        // No field that could carry an answer.
        for field in ["\"why\"", "\"hint\"", "\"answer\"", "\"right\"", "\"key\""] {
            assert!(!text.contains(field), "{field} in a response");
        }
    }
}

#[sqlx::test]
async fn route_serves_without_solution(pool: PgPool) {
    let app = app(&pool, Some(python_catalog(&pool).await));
    for (lang, title) in [("en", "# Ticket total"), ("pt", "# Total dos ingressos")] {
        let answer = get(&app, &format!("/content/workshop/python?lang={lang}")).await;
        assert_eq!(answer.status, StatusCode::OK);
        assert_eq!(
            answer.header(header::CONTENT_TYPE),
            Some("application/json")
        );
        let exercises: Vec<ExerciseView> = serde_json::from_slice(&answer.body).unwrap();
        let ids: Vec<&str> = exercises.iter().map(|e| e.id.as_str()).collect();
        assert_eq!(ids, ["ticket-total", "seat-label"]);
        let first = &exercises[0];
        assert!(first.statement.starts_with(title), "{}", first.statement);
        assert_eq!(first.island.to_string(), "python/python-basics");
        assert_eq!(first.runtime, Runtime::Python);
        assert!(first.start.contains("NotImplementedError"));
        assert!(first.tests.contains("def test_adds_the_prices"));

        // The same validators as the other content routes.
        let etag = answer.header(header::ETAG).unwrap();
        assert!(
            etag.ends_with(&format!("-{lang}-workshop/python\"")),
            "{etag}"
        );
        assert_eq!(
            answer.header(header::CACHE_CONTROL),
            Some("public, max-age=300")
        );

        // A word only `solution.py` has: not here, and not in the outline,
        // whose stored document carries the exercises.
        let outline = get(&app, &format!("/content/outline?lang={lang}")).await;
        for answer in [answer, outline] {
            assert_eq!(answer.status, StatusCode::OK);
            assert!(!answer.text().contains("accumulated_cents"));
            assert!(!answer.text().contains("\"solution\""));
        }
    }
    // Portuguese when the language is missing or unknown, as elsewhere.
    for uri in [
        "/content/workshop/python",
        "/content/workshop/python?lang=xx",
    ] {
        assert!(
            get(&app, uri)
                .await
                .text()
                .contains("# Total dos ingressos")
        );
    }
}

#[sqlx::test]
async fn track_without_workshop_is_empty(pool: PgPool) {
    let app = app(&pool, Some(python_catalog(&pool).await));
    for track in ["java", "rust", "kotlin"] {
        for lang in ["pt", "en"] {
            let answer = get(&app, &format!("/content/workshop/{track}?lang={lang}")).await;
            assert_eq!(answer.status, StatusCode::OK, "{track}");
            assert_eq!(answer.text(), "[]", "{track}");
        }
    }
    for track in ["cobol", "Python", "workshop"] {
        let answer = get(&app, &format!("/content/workshop/{track}")).await;
        assert_eq!(answer.status, StatusCode::NOT_FOUND, "{track}");
    }
}

#[sqlx::test]
async fn cors_allows_client_origin_get_only(pool: PgPool) {
    let app = app(&pool, Some(catalog(&pool).await));

    // A GET from the client's page: allowed for that origin, no cookie.
    let request = Request::get("/content/outline?lang=en")
        .header(header::ORIGIN, CLIENT_ORIGIN)
        .body(Body::empty())
        .unwrap();
    let answer = send(&app, request).await;
    assert_eq!(answer.status, StatusCode::OK);
    assert_eq!(
        answer.header(header::ACCESS_CONTROL_ALLOW_ORIGIN),
        Some(CLIENT_ORIGIN)
    );
    assert!(
        answer
            .headers
            .get(header::ACCESS_CONTROL_ALLOW_CREDENTIALS)
            .is_none()
    );
    assert!(
        answer
            .headers
            .get_all(header::VARY)
            .iter()
            .any(|value| value.as_bytes().eq_ignore_ascii_case(b"origin"))
    );

    // The preflight from the client's origin offers GET only.
    let request = Request::builder()
        .method(Method::OPTIONS)
        .uri("/content/master/round-trip-time")
        .header(header::ORIGIN, CLIENT_ORIGIN)
        .header(header::ACCESS_CONTROL_REQUEST_METHOD, "POST")
        .body(Body::empty())
        .unwrap();
    let preflight = send(&app, request).await;
    assert_eq!(
        preflight.header(header::ACCESS_CONTROL_ALLOW_METHODS),
        Some("GET")
    );
    assert!(
        preflight
            .headers
            .get(header::ACCESS_CONTROL_ALLOW_CREDENTIALS)
            .is_none()
    );

    // Another origin gets no CORS headers, so its page cannot read it.
    let request = Request::get("/content/outline?lang=en")
        .header(header::ORIGIN, "https://evil.example")
        .body(Body::empty())
        .unwrap();
    let foreign = send(&app, request).await;
    assert!(
        foreign
            .headers
            .get(header::ACCESS_CONTROL_ALLOW_ORIGIN)
            .is_none()
    );
    let request = Request::builder()
        .method(Method::OPTIONS)
        .uri("/content/outline")
        .header(header::ORIGIN, "https://evil.example")
        .header(header::ACCESS_CONTROL_REQUEST_METHOD, "GET")
        .body(Body::empty())
        .unwrap();
    let foreign = send(&app, request).await;
    assert!(
        foreign
            .headers
            .get(header::ACCESS_CONTROL_ALLOW_ORIGIN)
            .is_none()
    );
    assert!(
        foreign
            .headers
            .get(header::ACCESS_CONTROL_ALLOW_METHODS)
            .is_none()
    );

    // Other methods are not routes: refused, even from the client.
    for method in [Method::POST, Method::PUT, Method::DELETE] {
        let request = Request::builder()
            .method(method.clone())
            .uri("/content/outline")
            .header(header::ORIGIN, CLIENT_ORIGIN)
            .body(Body::empty())
            .unwrap();
        let answer = send(&app, request).await;
        assert_eq!(answer.status, StatusCode::METHOD_NOT_ALLOWED, "{method}");
    }
}
