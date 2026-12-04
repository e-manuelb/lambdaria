//! The real outputs check against the synthetic fixture tree: it runs the
//! fixture's two Java examples with a real `java`.
//!
//! These tests need Java 21, so they are `#[ignore]`d in the ordinary
//! `cargo test`. The `content` workflow, where `actions/setup-java` sets
//! `JAVA_HOME` to Temurin 21, runs them with
//! `cargo test -p lambdaria-content --test run -- --ignored`; locally, set
//! `JAVA_HOME` to a Java 21 and pass `--ignored` too.

mod common;

use std::path::{Path, PathBuf};

use common::{copy_dir, edit, fresh_dir};
use lambdaria_content::lesson;
use lambdaria_content::run::{self, Example, Verdict};
use lambdaria_shared::content::Lang;

/// Runs the PT examples of the content tree at `root` and returns each
/// verdict with its example.
fn run_tree(root: &Path, name: &str) -> Vec<(Example, Verdict)> {
    assert!(
        std::env::var_os("JAVA_HOME").is_some(),
        "set JAVA_HOME to a Java 21 to run this test"
    );
    let tree = lesson::load_tree(root).expect("the fixture loads");
    let examples = run::collect(&tree, Lang::Pt, None);
    let work = fresh_dir(name).join("work");
    let mut verdicts = Vec::new();
    run::run(
        &examples,
        &run::java_program(),
        &work,
        |example, verdict| {
            verdicts.push((example.clone(), verdict.clone()));
        },
    )
    .expect("the run starts");
    verdicts
}

fn fixture() -> PathBuf {
    common::fixtures().join("content")
}

#[test]
#[ignore = "needs Java 21 in JAVA_HOME; the content workflow runs it"]
fn fixture_examples_match_their_outputs() {
    let verdicts = run_tree(&fixture(), "run-fixture");
    assert_eq!(verdicts.len(), 2);
    for (example, verdict) in &verdicts {
        assert_eq!(verdict, &Verdict::Match, "{}", example.file_name);
    }
}

#[test]
#[ignore = "needs Java 21 in JAVA_HOME; the content workflow runs it"]
fn wrong_output_is_a_mismatch() {
    let root = fresh_dir("run-wrong-output").join("content");
    copy_dir(&fixture(), &root);
    edit(
        &root.join("core/networking/01-round-trip-time/pt.md"),
        "rtt = 60 ms",
        "rtt = 61 ms",
    );
    let verdicts = run_tree(&root, "run-wrong-output-work");
    let mismatches: Vec<&Verdict> = verdicts
        .iter()
        .map(|(_, verdict)| verdict)
        .filter(|verdict| **verdict != Verdict::Match)
        .collect();
    assert_eq!(
        mismatches,
        vec![&Verdict::Mismatch {
            code: Some(0),
            expected: "rtt = 61 ms".to_string(),
            actual: "rtt = 60 ms".to_string(),
            stderr: String::new(),
        }]
    );
}
