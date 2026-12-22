//! Tests of the workshop exercises (`content/<track>/workshop/<nn-slug>/`,
//! M4.5 Task 15) against the synthetic `fixtures/python-content` tree. The
//! tests that run the exercises' Python are in `run.rs`: they need uv.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::common;
use lambdaria_content::bundle::{self, StoredOutline};
use lambdaria_content::check;
use lambdaria_content::cross::QuizOnly;
use lambdaria_content::error::{ContentError, ErrorKind, WorkshopProblem};
use lambdaria_content::lesson;
use lambdaria_content::run;
use lambdaria_content::stats::Stats;
use lambdaria_content::workshop::has_top_level_test;
use lambdaria_shared::content::{Lang, Track};
use lambdaria_shared::workshop::Runtime;

fn fixture() -> PathBuf {
    common::fixtures().join("python-content")
}

/// A copy of the fixture in a fresh folder named after the test, and the
/// folder of its first exercise.
fn copy(name: &str) -> (PathBuf, PathBuf) {
    let root = common::fresh_dir(&format!("workshop-{name}"));
    common::copy_dir(&fixture(), &root);
    let exercise = root.join("python/workshop/01-ticket-total");
    (root, exercise)
}

/// The one error of a check that must find exactly one, with its file.
fn only_error(root: &Path) -> (PathBuf, ErrorKind) {
    let mut errors = check::run(root).errors;
    assert_eq!(errors.len(), 1, "{errors:?}");
    let error = errors.remove(0);
    (error.path, error.kind)
}

// Book ch. 11 (tests): one test for the good tree, then one small broken
// copy per rule, each asserting the exact error and the file it names.
#[test]
fn exercise_parses() {
    let tree = lesson::load_tree(&fixture()).expect("the fixture loads");
    assert!(check::run(&fixture()).is_ok());
    let python = tree
        .tracks
        .iter()
        .find(|track| track.track == Track::Python)
        .unwrap();
    // The folder's order, and `workshop` is not one of the islands.
    let ids: Vec<&str> = python.exercises.iter().map(|e| e.id.as_str()).collect();
    assert_eq!(ids, ["ticket-total", "seat-label"]);
    assert_eq!(python.islands.len(), 1);

    let first = &python.exercises[0];
    assert_eq!(first.island, "python/python-basics");
    assert_eq!(first.runtime, Runtime::Python);
    assert!(first.statements[&Lang::En].starts_with("# Ticket total\n"));
    assert!(first.statements[&Lang::Pt].starts_with("# Total dos ingressos\n"));
    assert!(first.start.contains("NotImplementedError"));
    assert!(first.tests.contains("def test_adds_the_prices"));
    assert!(first.solution.contains("accumulated_cents"));
}

#[test]
fn each_missing_file_is_named() {
    for name in [
        "meta.toml",
        "en.md",
        "pt.md",
        "start.py",
        "tests.py",
        "solution.py",
    ] {
        let (root, exercise) = copy(&format!("missing-{name}"));
        fs::remove_file(exercise.join(name)).unwrap();
        assert_eq!(only_error(&root), (exercise, ErrorKind::MissingFile(name)));
    }
}

#[test]
fn a_statement_needs_a_title() {
    let (root, exercise) = copy("no-title");
    fs::write(exercise.join("en.md"), "Write a function.\n").unwrap();
    let (path, kind) = only_error(&root);
    assert_eq!(path, exercise.join("en.md"));
    assert_eq!(kind, ErrorKind::Workshop(WorkshopProblem::NoTitle));
}

#[test]
fn unknown_keys_and_runtimes_are_refused() {
    let (root, exercise) = copy("unknown-key");
    let meta = exercise.join("meta.toml");
    common::edit(&meta, "runtime", "level = 3\nruntime");
    let (path, kind) = only_error(&root);
    assert_eq!(path, meta);
    assert!(
        matches!(&kind, ErrorKind::Toml(message) if message.contains("level")),
        "{kind:?}"
    );

    let (root, exercise) = copy("unknown-runtime");
    let meta = exercise.join("meta.toml");
    common::edit(&meta, "\"python\"", "\"cobol\"");
    let problem = WorkshopProblem::UnknownRuntime("cobol".to_string());
    assert_eq!(only_error(&root), (meta, ErrorKind::Workshop(problem)));
}

#[test]
fn duplicate_ids_are_refused() {
    let (root, exercise) = copy("duplicate");
    let second = root.join("python/workshop/03-ticket-total");
    common::copy_dir(&exercise, &second);
    let duplicate = ErrorKind::Duplicate {
        what: "exercise",
        id: "ticket-total".to_string(),
    };
    assert_eq!(only_error(&root), (second.join("meta.toml"), duplicate));
}

#[test]
fn the_folder_is_the_order_and_the_id() {
    for folder in ["01-other", "1-ticket-total", "ticket-total"] {
        let (root, exercise) = copy(&format!("folder-{folder}"));
        let renamed = root.join("python/workshop").join(folder);
        fs::rename(&exercise, &renamed).unwrap();
        let (path, kind) = only_error(&root);
        assert_eq!(path, renamed.join("meta.toml"));
        assert!(matches!(kind, ErrorKind::Naming(_)), "{kind:?}");
    }
}

#[test]
fn the_island_must_exist_in_the_track() {
    // No such island, no track in the key, and an island of another track.
    let unknown = |key: &str| WorkshopProblem::UnknownIsland(key.to_string());
    for (key, problem) in [
        ("python/nowhere", unknown("python/nowhere")),
        ("python-basics", unknown("python-basics")),
        (
            "core/money",
            WorkshopProblem::IslandOfOtherTrack("core/money".to_string()),
        ),
    ] {
        let (root, exercise) = copy(&format!("island-{}", key.replace('/', "-")));
        let meta = exercise.join("meta.toml");
        common::edit(&meta, "python/python-basics", key);
        assert_eq!(only_error(&root), (meta, ErrorKind::Workshop(problem)));
    }
}

/// The table that `python_workshop::the_harness_and_the_check_agree`
/// (`run.rs`) runs through the harness itself.
#[test]
fn top_level_test_rule() {
    for &(name, source, expected) in common::TOP_LEVEL_TEST_CASES {
        assert_eq!(
            has_top_level_test(source),
            Ok(expected),
            "{name}:\n{source}"
        );
    }
    for &(name, source, _, line, what) in common::UNREADABLE_CASES {
        assert_eq!(
            has_top_level_test(source),
            Err((line, what)),
            "{name}:\n{source}"
        );
    }
}

#[test]
fn tests_without_a_top_level_test_are_refused() {
    for &(name, source, expected) in common::TOP_LEVEL_TEST_CASES {
        let (root, exercise) = copy("no-tests");
        let tests = exercise.join("tests.py");
        fs::write(&tests, source).unwrap();
        if expected {
            assert!(check::run(&root).is_ok(), "{name}");
        } else {
            let problem = ErrorKind::Workshop(WorkshopProblem::NoTopLevelTest);
            assert_eq!(only_error(&root), (tests, problem), "{name}");
        }
    }
}

/// The message names the file and the line and says what to write instead;
/// it never says that there is no test.
#[test]
fn tests_the_check_cannot_read_are_refused_as_such() {
    for &(name, source, _, line, what) in common::UNREADABLE_CASES {
        let (root, exercise) = copy("unreadable-tests");
        let tests = exercise.join("tests.py");
        fs::write(&tests, source).unwrap();
        let errors = check::run(&root).errors;
        let kind = ErrorKind::Workshop(WorkshopProblem::UnreadableTests(what));
        let expected = ContentError::new(&tests, Some(line), kind);
        assert_eq!(errors, [expected], "{name}");
        let message = errors[0].to_string();
        assert!(message.contains(&format!("tests.py:{line}: ")), "{message}");
        assert!(!message.contains("no top-level"), "{message}");
    }
}

/// A pull request that changes only another track does not start the Python
/// job, so an exercise there could merge without being run.
#[test]
fn a_runtime_of_another_track_is_refused() {
    let (root, exercise) = copy("runtime-track");
    let moved = root.join("core/workshop/01-ticket-total");
    common::copy_dir(&exercise, &moved);
    fs::remove_dir_all(&exercise).unwrap();
    let meta = moved.join("meta.toml");
    common::edit(&meta, "python/python-basics", "core/money");
    let errors = check::run(&root).errors;
    let problem = WorkshopProblem::RuntimeOfOtherTrack {
        runtime: "python".to_string(),
        track: Track::Core,
    };
    let expected = ContentError::new(meta, None, ErrorKind::Workshop(problem));
    assert_eq!(errors, [expected]);
    let message = errors[0].to_string();
    for part in ["01-ticket-total/meta.toml", "`python`", "track core"] {
        assert!(message.contains(part), "{message}");
    }
    // The same exercise under python is the fixture itself, which passes.
}

/// The folder is no island for the tools that walk the tree.
#[test]
fn the_workshop_is_not_an_island() {
    let (without, _) = copy("without");
    fs::remove_dir_all(without.join("python/workshop")).unwrap();
    let [with, without] = [fixture(), without].map(|dir| lesson::load_tree(&dir).unwrap());
    assert_eq!(
        format!("{:?}", Stats::of(&with).rows()),
        format!("{:?}", Stats::of(&without).rows())
    );
    for lang in Lang::ALL {
        assert_eq!(
            run::collect(&with, lang, None).len(),
            run::collect(&without, lang, None).len()
        );
    }

    // A track with exercises and nothing else is not an empty placeholder.
    let (root, _) = copy("alone");
    fs::create_dir_all(root.join("ruby/workshop")).unwrap();
    let errors = check::run(&root).errors;
    assert!(
        errors
            .iter()
            .any(|error| error.kind == ErrorKind::MissingFile("track.toml")),
        "{errors:?}"
    );
}

#[test]
fn the_bundle_has_the_exercises_without_the_solution() {
    let bundle = bundle::build(&fixture(), None, None, QuizOnly::Error).unwrap();
    // `Debug` prints every field, so nothing in the bundle can hide it.
    assert!(!format!("{bundle:?}").contains("accumulated_cents"));

    let en = bundle.stored_outline(Lang::En).unwrap();
    let pt = bundle.stored_outline(Lang::Pt).unwrap();
    let exercise = &en.workshop[&Track::Python][0];
    assert_eq!(exercise.id, "ticket-total");
    assert_eq!(exercise.island.to_string(), "python/python-basics");
    assert_eq!(exercise.runtime, Runtime::Python);
    assert!(exercise.statement.starts_with("# Ticket total"));
    let portuguese = &pt.workshop[&Track::Python][0];
    assert!(portuguese.statement.starts_with("# Total dos ingressos"));
    assert_eq!(portuguese.tests, exercise.tests);

    let json = serde_json::to_string(&en).unwrap();
    assert_eq!(serde_json::from_str::<StoredOutline>(&json).unwrap(), en);
}

/// A tree without exercises stores the document it stored before, and such
/// a document reads as no exercises.
#[test]
fn a_document_without_exercises_still_reads() {
    let (root, _) = copy("none");
    fs::remove_dir_all(root.join("python/workshop")).unwrap();
    let bundle = bundle::build(&root, None, None, QuizOnly::Error).unwrap();
    let stored = bundle.stored_outline(Lang::Pt).unwrap();
    let json = serde_json::to_value(&stored).unwrap();
    assert_eq!(json, serde_json::to_value(&stored.outline).unwrap());
    let old: StoredOutline = serde_json::from_value(json).unwrap();
    assert!(old.workshop.is_empty());
}

/// The leak check of `content/` (`tools/atlas/leak-check.mjs`, ADR 004)
/// also searches the workshop folder: a planted private text is found in
/// any of an exercise's files, and named by its file only.
#[test]
fn leak_check_covers_the_workshop() {
    let repo = common::fresh_dir("workshop-leak");
    common::copy_dir(&fixture(), &repo.join("content"));
    let git = Command::new("git")
        .args(["init", "--quiet"])
        .current_dir(&repo)
        .status()
        .expect("git runs");
    assert!(git.success());
    let secret = "an invented private explanation about turnstiles";
    let snapshot = repo.join("snapshot.json");
    fs::write(&snapshot, format!(r#"{{"why": "{secret}"}}"#)).unwrap();

    let leak_check = || {
        let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tools/atlas/leak-check.mjs");
        let output = Command::new("node")
            .arg(script)
            .arg(&snapshot)
            .arg("--repo")
            .arg(&repo)
            .output()
            .expect("node runs");
        let stdout = String::from_utf8(output.stdout).unwrap();
        (output.status.code(), stdout)
    };
    let (code, stdout) = leak_check();
    assert_eq!(code, Some(0), "{stdout}");

    for name in ["en.md", "pt.md", "start.py", "tests.py", "solution.py"] {
        let file = format!("content/python/workshop/01-ticket-total/{name}");
        let clean = fs::read_to_string(repo.join(&file)).unwrap();
        fs::write(repo.join(&file), format!("{clean}# {secret}\n")).unwrap();
        let (code, stdout) = leak_check();
        assert_eq!(code, Some(1), "{name}: {stdout}");
        assert!(stdout.contains(&file), "{name}: {stdout}");
        assert!(!stdout.contains(secret), "the text itself is not printed");
        fs::write(repo.join(&file), clean).unwrap();
    }
}

/// The other half of that guard: a quiz key has no place in `meta.toml`.
#[test]
fn a_quiz_key_in_an_exercise_is_refused() {
    let (root, exercise) = copy("quiz-key");
    let meta = exercise.join("meta.toml");
    common::edit(&meta, "runtime", "hint = \"use sum\"\nruntime");
    let key = ErrorKind::AssessmentKey("hint".to_string());
    assert_eq!(only_error(&root), (meta, key));
}
