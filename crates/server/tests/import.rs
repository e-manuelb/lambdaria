//! The content importer and the runtime content store (M3 Task 6, ADR 029),
//! against the synthetic fixtures of `crates/content/tests/fixtures`. Every
//! text there is invented; nothing comes from `lambdaria-quiz` (ADR 004).
//!
//! Every test captures the logs (see `capture`): `tracing` decides per log
//! call site whether anyone listens, so a test binary where some tests
//! listen and others do not could miss lines at random.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use axum::body::Body;
use axum::http::{Request, StatusCode};
use lambdaria_content::bundle;
use lambdaria_content::cross::QuizOnly;
use lambdaria_content::quiz;
use lambdaria_content::view::BUNDLE_FORMAT_VERSION;
use lambdaria_server::content::ContentState;
use lambdaria_server::content::import::{self, ImportOutcome};
use lambdaria_server::content::store::ContentStore;
use lambdaria_server::{Settings, app_with_content};
use lambdaria_shared::content::{Lang, Track};
use lambdaria_shared::lesson::{LessonView, Outline};
use sqlx::PgPool;
use tower::ServiceExt;

mod support;

use support::content::{BossNames, content_dir, distinctive_lines, quiz_dir, quiz_strings};

// ---------------------------------------------------------------------------
// Helpers
// ---------------------------------------------------------------------------

fn copy_dir(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).unwrap();
    for entry in std::fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        let target = to.join(entry.file_name());
        if entry.file_type().unwrap().is_dir() {
            copy_dir(&entry.path(), &target);
        } else {
            std::fs::copy(entry.path(), target).unwrap();
        }
    }
}

/// A copy of a fixture tree in a fresh folder named after the test.
fn copy_of(tree: &Path, name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("import-{name}"));
    if dir.exists() {
        std::fs::remove_dir_all(&dir).unwrap();
    }
    copy_dir(tree, &dir);
    dir
}

/// Replaces the first `from` in the file with `to`; fails if it is absent.
fn edit(path: &Path, from: &str, to: &str) {
    let text = std::fs::read_to_string(path).unwrap();
    assert!(text.contains(from), "{from:?} not in {}", path.display());
    std::fs::write(path, text.replacen(from, to, 1)).unwrap();
}

/// A `Write` that appends to a shared buffer, to read the logs back.
#[derive(Clone, Default)]
struct Captured(Arc<Mutex<Vec<u8>>>);

impl Write for Captured {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(bytes);
        Ok(bytes.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

impl Captured {
    fn text(&self) -> String {
        String::from_utf8(self.0.lock().unwrap().clone()).unwrap()
    }
}

/// Sends this thread's logs to a buffer until the guard is dropped.
/// `#[sqlx::test]` runs on a single-thread runtime, so the importer's
/// logs land here.
fn capture() -> (tracing::subscriber::DefaultGuard, Captured) {
    let captured = Captured::default();
    let writer = captured.clone();
    let subscriber = tracing_subscriber::fmt()
        .with_max_level(tracing::Level::TRACE)
        .with_ansi(false)
        .with_writer(move || writer.clone())
        .finish();
    (tracing::subscriber::set_default(subscriber), captured)
}

/// `(id, active, has_quiz)` of every content version, by id.
async fn versions(pool: &PgPool) -> Vec<(i64, bool, bool)> {
    sqlx::query_as("SELECT id, active, has_quiz FROM content_versions ORDER BY id")
        .fetch_all(pool)
        .await
        .unwrap()
}

async fn import_fixtures(pool: &PgPool) -> ImportOutcome {
    import::run(pool, &content_dir(), Some(&quiz_dir()), None)
        .await
        .expect("the fixtures import")
}

/// `GET /health` as JSON, with the given catalog.
async fn health(
    pool: &PgPool,
    catalog: Option<Arc<lambdaria_server::content::store::Catalog>>,
) -> serde_json::Value {
    let response = app_with_content(Settings::default(), Some(pool.clone()), catalog)
        .oneshot(Request::get("/health").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    let body = axum::body::to_bytes(response.into_body(), 4096)
        .await
        .unwrap();
    serde_json::from_slice(&body).unwrap()
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[sqlx::test]
async fn import_writes_active_version(pool: PgPool) {
    let (_guard, _logs) = capture();
    let outcome = import_fixtures(&pool).await;
    let ImportOutcome::Imported { version } = outcome else {
        panic!("first import writes a version: {outcome:?}");
    };
    assert_eq!(versions(&pool).await, vec![(version, true, true)]);

    // One lesson per master and language, one outline per language and one
    // assessment row per master and boss.
    let count = |table: &'static str| {
        let pool = pool.clone();
        async move {
            // The table name is one of the fixed names below, never input.
            let sql = format!("SELECT count(*) FROM {table} WHERE version_id = $1");
            let (n,): (i64,) = sqlx::query_as(sqlx::AssertSqlSafe(sql))
                .bind(version)
                .fetch_one(&pool)
                .await
                .unwrap();
            n
        }
    };
    assert_eq!(count("content_lessons").await, 2 * 2);
    assert_eq!(count("content_outline").await, 2);
    assert_eq!(count("content_assessment").await, 2 + 1);

    let (digest, quiz_digest): (String, Option<String>) =
        sqlx::query_as("SELECT content_digest, quiz_digest FROM content_versions WHERE id = $1")
            .bind(version)
            .fetch_one(&pool)
            .await
            .unwrap();
    let built = bundle::build(&content_dir(), Some(&quiz_dir()), None, QuizOnly::Error).unwrap();
    assert_eq!(digest, built.content_digest);
    assert_eq!(quiz_digest, built.quiz_digest);
}

#[sqlx::test]
async fn second_import_of_same_trees_is_a_no_op(pool: PgPool) {
    let (_guard, logs) = capture();
    let first = import_fixtures(&pool).await;
    let second = import_fixtures(&pool).await;
    assert_eq!(
        second,
        ImportOutcome::Unchanged {
            version: first.version()
        }
    );
    assert_eq!(versions(&pool).await.len(), 1);
    assert!(logs.text().contains("no-op"), "{}", logs.text());
}

#[sqlx::test]
async fn failed_check_keeps_previous_version(pool: PgPool) {
    let (_guard, _logs) = capture();
    let good = import_fixtures(&pool).await.version();

    // A lesson without its Portuguese file fails to load.
    let broken = copy_of(&content_dir(), "failed-check-content");
    std::fs::remove_file(broken.join("core/networking/01-round-trip-time/pt.md")).unwrap();
    let result = import::run(&pool, &broken, Some(&quiz_dir()), None).await;
    assert!(result.is_err(), "{result:?}");

    // An answer index past the options fails `check-quiz`.
    let broken_quiz = copy_of(&quiz_dir(), "failed-check-quiz");
    edit(
        &broken_quiz.join("core/networking/01-round-trip-time/meta.toml"),
        "answer = 1",
        "answer = 9",
    );
    let result = import::run(&pool, &content_dir(), Some(&broken_quiz), None).await;
    assert!(result.is_err(), "{result:?}");

    assert_eq!(versions(&pool).await, vec![(good, true, true)]);
}

#[sqlx::test]
async fn quiz_only_master_is_skipped_with_a_warning(pool: PgPool) {
    let (_guard, logs) = capture();
    // The quiz has a master that content/ does not have yet (its quiz pull
    // request merged first): the import goes on without it.
    let quiz = copy_of(&quiz_dir(), "quiz-only-master");
    let jitter = quiz.join("core/networking/03-jitter");
    copy_dir(&quiz.join("core/networking/02-packet-loss"), &jitter);
    edit(
        &jitter.join("meta.toml"),
        "master = \"packet-loss\"",
        "master = \"jitter\"",
    );

    let version = import::run(&pool, &content_dir(), Some(&quiz), None)
        .await
        .expect("the import skips the quiz-only master")
        .version();
    let masters: Vec<(String,)> = sqlx::query_as(
        "SELECT item_id FROM content_assessment
         WHERE version_id = $1 AND kind = 'master' ORDER BY item_id",
    )
    .bind(version)
    .fetch_all(&pool)
    .await
    .unwrap();
    assert_eq!(
        masters,
        [
            ("packet-loss".to_string(),),
            ("round-trip-time".to_string(),)
        ]
    );
    let text = logs.text();
    assert!(
        text.contains("WARN") && text.contains("core/networking/03-jitter"),
        "{text}"
    );
}

#[sqlx::test]
async fn only_two_versions_kept(pool: PgPool) {
    let (_guard, _logs) = capture();
    // Three different pairs of trees: lessons only, with the quiz, and
    // with a changed content tree (one more line in `i18n.toml`).
    let first = import::run(&pool, &content_dir(), None, None)
        .await
        .unwrap()
        .version();
    let second = import_fixtures(&pool).await.version();
    let changed = copy_of(&content_dir(), "two-versions");
    edit(&changed.join("i18n.toml"), "islands = []", "islands = []\n");
    let third = import::run(&pool, &changed, Some(&quiz_dir()), None)
        .await
        .unwrap()
        .version();

    assert!(first < second && second < third);
    // The new active version and the one before it, for a rollback; the
    // oldest is gone with its rows (ON DELETE CASCADE).
    assert_eq!(
        versions(&pool).await,
        vec![(second, false, true), (third, true, true)]
    );
    let (orphans,): (i64,) =
        sqlx::query_as("SELECT count(*) FROM content_lessons WHERE version_id = $1")
            .bind(first)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(orphans, 0);
}

#[sqlx::test]
async fn import_without_quiz_is_lessons_only(pool: PgPool) {
    let (_guard, _logs) = capture();
    // No `--quiz`.
    let version = import::run(&pool, &content_dir(), None, None)
        .await
        .unwrap()
        .version();
    assert_eq!(versions(&pool).await, vec![(version, true, false)]);
    let (rows,): (i64,) = sqlx::query_as("SELECT count(*) FROM content_assessment")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(rows, 0);

    // An empty quiz folder is the same as no quiz: same digests, no-op.
    let empty = Path::new(env!("CARGO_TARGET_TMPDIR")).join("import-empty-quiz");
    if empty.exists() {
        std::fs::remove_dir_all(&empty).unwrap();
    }
    std::fs::create_dir_all(&empty).unwrap();
    let again = import::run(&pool, &content_dir(), Some(&empty), None)
        .await
        .unwrap();
    assert_eq!(again, ImportOutcome::Unchanged { version });

    let catalog = ContentStore::load_active(&pool).await.unwrap();
    assert_eq!(catalog.state(), ContentState::LessonsOnly);
    assert!(catalog.assessment().is_none());
}

#[sqlx::test]
async fn catalog_loads_active_version(pool: PgPool) {
    let (_guard, _logs) = capture();
    assert!(ContentStore::load_active(&pool).await.is_none());

    let version = import_fixtures(&pool).await.version();
    let catalog = ContentStore::load_active(&pool).await.unwrap();
    assert_eq!(catalog.version(), version);
    assert_eq!(catalog.state(), ContentState::Ok);

    let built = bundle::build(&content_dir(), Some(&quiz_dir()), None, QuizOnly::Error).unwrap();
    for lang in Lang::ALL {
        let views = &built.views[&lang];
        // The outline carries the version the importer gave it.
        let outline: Outline = serde_json::from_slice(catalog.outline(lang).unwrap()).unwrap();
        assert_eq!(outline.version, u32::try_from(version).unwrap());
        assert_eq!(outline.tracks, views.outline.tracks);
        // Each master's lesson, as bytes ready for HTTP.
        for entry in &views.lessons {
            let bytes = catalog.lesson(&entry.master, lang).unwrap();
            let view: LessonView = serde_json::from_slice(bytes).unwrap();
            assert_eq!(view, entry.view);
        }
    }
    // The private half, in memory, never served (Task 7 serves views only).
    assert_eq!(catalog.assessment(), built.assessment.as_ref());
}

#[sqlx::test]
async fn health_reports_content_state(pool: PgPool) {
    let (_guard, _logs) = capture();
    let json = health(&pool, None).await;
    assert_eq!(json["content"], "off");
    assert_eq!(json["content_version"], serde_json::Value::Null);

    let lessons_only = import::run(&pool, &content_dir(), None, None)
        .await
        .unwrap()
        .version();
    let json = health(&pool, ContentStore::load_active(&pool).await).await;
    assert_eq!(json["content"], "lessons-only");
    assert_eq!(json["content_version"], lessons_only);

    let full = import_fixtures(&pool).await.version();
    let json = health(&pool, ContentStore::load_active(&pool).await).await;
    assert_eq!(json["content"], "ok");
    assert_eq!(json["content_version"], full);
    // The fields from before are still there.
    assert_eq!(json["db"], "ok");
    assert_eq!(json["status"], "ok");
}

#[sqlx::test]
async fn import_log_has_no_quiz_text(pool: PgPool) {
    let (_guard, logs) = capture();
    let version = import_fixtures(&pool).await.version();
    import_fixtures(&pool).await;
    // A failing import logs its errors: paths, lines and ids only.
    let broken_quiz = copy_of(&quiz_dir(), "log-no-quiz-text");
    edit(
        &broken_quiz.join("core/networking/01-round-trip-time/meta.toml"),
        "answer = 1",
        "answer = 9",
    );
    assert!(
        import::run(&pool, &content_dir(), Some(&broken_quiz), None)
            .await
            .is_err()
    );

    let text = logs.text();
    let built = bundle::build(&content_dir(), Some(&quiz_dir()), None, QuizOnly::Error).unwrap();
    // What the log must carry: the version id, both digests and the counts.
    assert!(text.contains(&format!("version={version}")), "{text}");
    assert!(text.contains(&built.content_digest), "{text}");
    assert!(
        text.contains(built.quiz_digest.as_deref().unwrap()),
        "{text}"
    );
    assert!(text.contains("questions=6"), "{text}");
    assert!(text.contains("c1-q1"), "the failing id is named: {text}");

    let quiz = quiz::load_tree(&quiz_dir()).unwrap();
    let strings = quiz_strings(&quiz, BossNames::Include);
    assert!(strings.len() > 40, "the fixture quiz texts were collected");
    for string in distinctive_lines(&strings) {
        assert!(!text.contains(string), "quiz text {string:?} in the log");
    }
}

#[test]
fn bundle_digest_is_stable() {
    let first = bundle::build(&content_dir(), Some(&quiz_dir()), None, QuizOnly::Error).unwrap();
    // A copy of the same files, written in another order and at another
    // time, has the same digests.
    let copy = copy_of(&content_dir(), "digest-content");
    let quiz_copy = copy_of(&quiz_dir(), "digest-quiz");
    let second = bundle::build(&copy, Some(&quiz_copy), None, QuizOnly::Error).unwrap();
    assert_eq!(first.content_digest, second.content_digest);
    assert_eq!(first.quiz_digest, second.quiz_digest);
    assert_eq!(first.content_digest.len(), 64, "SHA-256 in hex");
    assert!(first.content_digest.bytes().all(|b| b.is_ascii_hexdigit()));

    // One changed byte changes the digest of that tree only.
    edit(&copy.join("i18n.toml"), "islands = []", "islands = [ ]");
    let third = bundle::build(&copy, Some(&quiz_copy), None, QuizOnly::Error).unwrap();
    assert_ne!(first.content_digest, third.content_digest);
    assert_eq!(first.quiz_digest, third.quiz_digest);

    // Without the quiz there is no quiz digest.
    let lessons_only = bundle::build(&content_dir(), None, None, QuizOnly::Error).unwrap();
    assert_eq!(lessons_only.quiz_digest, None);
    assert_eq!(lessons_only.content_digest, first.content_digest);
}

#[sqlx::test]
async fn format_version_change_forces_reimport(pool: PgPool) {
    let (_guard, _logs) = capture();
    let first = import_fixtures(&pool).await.version();

    // A release that changes the view shape or the view builder bumps
    // `BUNDLE_FORMAT_VERSION`; the same trees then give another content
    // digest, so the import writes a new version instead of a no-op.
    let mut bundle =
        bundle::build(&content_dir(), Some(&quiz_dir()), None, QuizOnly::Error).unwrap();
    let tree = bundle::digest(&content_dir()).unwrap();
    assert_eq!(
        bundle.content_digest,
        bundle::content_digest(&tree, BUNDLE_FORMAT_VERSION, None)
    );
    bundle.content_digest = bundle::content_digest(&tree, BUNDLE_FORMAT_VERSION + 1, None);
    let bumped = import::import(&pool, &bundle).await.unwrap();
    assert!(
        matches!(bumped, ImportOutcome::Imported { version } if version > first),
        "{bumped:?}"
    );

    // A new atlas base URL changes every "Open in Atlas" link: a new
    // version too, and running it again is a no-op.
    let base = Some("https://atlas.example/");
    let moved = import::run(&pool, &content_dir(), Some(&quiz_dir()), base)
        .await
        .unwrap();
    assert!(
        matches!(moved, ImportOutcome::Imported { version } if version > bumped.version()),
        "{moved:?}"
    );
    let again = import::run(&pool, &content_dir(), Some(&quiz_dir()), base)
        .await
        .unwrap();
    assert_eq!(
        again,
        ImportOutcome::Unchanged {
            version: moved.version()
        }
    );
}

// ---------------------------------------------------------------------------
// The track project part (M4.5 Task 4)
// ---------------------------------------------------------------------------

// Book ch. 11 (tests): these import a real tree into a fresh database
// (`#[sqlx::test]`) and read it back through the catalog, the same path
// the server takes at startup.

#[sqlx::test]
async fn store_reads_project_after_import(pool: PgPool) {
    let (_guard, _logs) = capture();
    let tree = support::content::fixtures().join("rust-project");
    import::run(&pool, &tree, None, None)
        .await
        .expect("the project fixture imports");

    let catalog = ContentStore::load_active(&pool).await.unwrap();
    let rust = catalog.project(Track::Rust).expect("the Rust project");
    assert_eq!(rust.template, "lambdaria/lambdaria-project-rust");
    assert_eq!(rust.template_version, "v1");
    let numbers: Vec<u8> = rust.stages.iter().map(|stage| stage.n).collect();
    assert_eq!(numbers, (0..=8).collect::<Vec<u8>>());
    assert_eq!(rust.stages[0].island.to_string(), "core/networking");
    assert_eq!(rust.stages[0].guide, "stages/0/README.md");
    assert_eq!(rust.stages[8].island.to_string(), "rust/ownership");
    // The core has no project file.
    assert!(catalog.project(Track::Core).is_none());

    // The served outline still reads as an outline (the extra part is
    // ignored by readers that do not know it), so open tabs keep working.
    let json = catalog.outline(Lang::Pt).unwrap();
    let outline: Outline = serde_json::from_slice(json).unwrap();
    // The core, Rust, and four tracks without a project file (Java,
    // Kotlin, Python, JS/TS) for the build route tests.
    assert_eq!(outline.tracks.len(), 6);
    for track in [Track::Java, Track::Kotlin, Track::Python, Track::JsTs] {
        assert!(catalog.project(track).is_none(), "{track}");
    }
}

#[sqlx::test]
async fn track_without_project_has_none(pool: PgPool) {
    let (_guard, _logs) = capture();
    import_fixtures(&pool).await;
    let catalog = ContentStore::load_active(&pool).await.unwrap();
    for track in Track::ALL {
        assert!(catalog.project(track).is_none(), "{track}");
    }
}

// The server reads the project part from the Portuguese outline only, so
// the import refuses a bundle whose English outline carries another one.
#[test]
fn import_rejects_projects_that_differ_by_language() {
    let tree = support::content::fixtures().join("rust-project");
    let bundle = bundle::build(&tree, None, None, QuizOnly::Skip).expect("the fixture builds");
    let pt = bundle.stored_outline(Lang::Pt).unwrap();
    let en = bundle.stored_outline(Lang::En).unwrap();
    // As built, both languages carry the same projects.
    import::check_projects_agree(&[(Lang::Pt, pt.clone()), (Lang::En, en.clone())]).unwrap();

    let mut other = en;
    other
        .projects
        .get_mut(&Track::Rust)
        .unwrap()
        .template_version = "v2".to_string();
    let refused = import::check_projects_agree(&[(Lang::Pt, pt.clone()), (Lang::En, other)]);
    assert!(
        matches!(
            refused,
            Err(import::ImportError::ProjectsDiffer { lang: Lang::En })
        ),
        "{refused:?}"
    );
    // The message names the language, so the writer knows where to look.
    assert!(refused.unwrap_err().to_string().contains("en"));

    // An English outline with no project part differs too.
    let mut none = pt.clone();
    none.projects.clear();
    let refused = import::check_projects_agree(&[(Lang::Pt, pt), (Lang::En, none)]);
    assert!(matches!(
        refused,
        Err(import::ImportError::ProjectsDiffer { lang: Lang::En })
    ));
}
