//! The real outputs check against the synthetic fixture trees: it runs the
//! two Java examples of `fixtures/content` with a real `java`, and the three
//! Rust examples of `fixtures/rust-content` with a real `cargo`.
//!
//! The tests that run Java need a JDK 25 (running the examples with
//! `--source 21`, ADR 017), and the ones that run Rust need the pinned
//! toolchain (`run::rust::TOOLCHAIN`) and crates.io (ADR 034), so they are
//! `#[ignore]`d in the ordinary `cargo test`. The `content` workflow, which
//! installs both, runs them with
//! `cargo test -p lambdaria-content --test run -- --ignored`; locally, set
//! `JAVA_HOME` to a JDK 25, install the toolchain and pass `--ignored` too.

mod common;

use std::path::{Path, PathBuf};

use common::{copy_dir, edit, fresh_dir};
use lambdaria_content::lesson;
use lambdaria_content::run::{self, Example, Language, Verdict};
use lambdaria_content::varies::VariesList;
use lambdaria_shared::content::Lang;

/// Runs the PT examples of the content tree at `root` and returns each
/// verdict with its example.
fn run_tree(root: &Path, name: &str) -> Vec<(Example, Verdict)> {
    run_tree_with(root, name, &VariesList::default())
}

/// `run_tree` with the examples of `varies` marked as varying.
fn run_tree_with(root: &Path, name: &str, varies: &VariesList) -> Vec<(Example, Verdict)> {
    assert!(
        std::env::var_os("JAVA_HOME").is_some(),
        "set JAVA_HOME to a JDK 25 to run this test"
    );
    let tree = lesson::load_tree(root).expect("the fixture loads");
    let mut examples = run::collect(&tree, Lang::Pt, None);
    varies.mark(&mut examples);
    run_examples(&examples, name)
}

/// Runs `examples` in a fresh folder named after the test, with a target
/// folder of its own (the tests run in parallel, and the Rust package names
/// only differ inside one run).
fn run_examples(examples: &[Example], name: &str) -> Vec<(Example, Verdict)> {
    let dir = fresh_dir(name);
    let mut verdicts = Vec::new();
    run::run(
        examples,
        &dir.join("work"),
        &dir.join("target"),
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
#[ignore = "needs JDK 25 in JAVA_HOME; the content workflow runs it"]
fn fixture_examples_match_their_outputs() {
    let verdicts = run_tree(&fixture(), "run-fixture");
    assert_eq!(verdicts.len(), 2);
    for (example, verdict) in &verdicts {
        assert_eq!(verdict, &Verdict::Match, "{}", example.file_name);
    }
}

#[test]
#[ignore = "needs JDK 25 in JAVA_HOME; the content workflow runs it"]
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

/// The `content` workflow runs `--lang en` over the whole tree, so a master
/// without an `en.md` (an island not translated yet) must give no EN
/// examples instead of an error. No Java needed: this only collects.
#[test]
fn en_run_skips_masters_without_en() {
    let root = fresh_dir("run-en-partial").join("content");
    copy_dir(&fixture(), &root);
    std::fs::remove_file(root.join("core/networking/02-packet-loss/en.md"))
        .expect("the fixture has this file");
    let tree = lesson::load_tree(&root).expect("a tree with a missing EN loads");
    let masters = |lang| -> Vec<String> {
        run::collect(&tree, lang, None)
            .into_iter()
            .map(|example| example.master)
            .collect()
    };
    assert_eq!(masters(Lang::En), ["core/networking/01-round-trip-time"]);
    assert_eq!(masters(Lang::Pt).len(), 2);
}

/// A varies list for the fixture tree, parsed from `text`.
fn varies(text: &str) -> VariesList {
    VariesList::parse(Path::new("varies.toml"), text).expect("the list parses")
}

#[test]
fn stale_varies_entry_fails() {
    let tree = lesson::load_tree(&fixture()).expect("the fixture loads");
    let listed = varies(
        "[[examples]]\nmaster = \"core/networking/01-round-trip-time\"\nfile = \"Rtt.java\"\nreason = \"timing\"\n",
    );
    assert_eq!(listed.check(&tree), vec![]);
    // Another file name, or a master that does not exist: stale.
    for (master, file) in [
        ("core/networking/01-round-trip-time", "Gone.java"),
        ("core/networking/09-gone", "Rtt.java"),
    ] {
        let stale = varies(&format!(
            "[[examples]]\nmaster = \"{master}\"\nfile = \"{file}\"\nreason = \"timing\"\n"
        ));
        let errors = stale.check(&tree);
        assert_eq!(errors.len(), 1, "{master} {file}");
        assert!(
            errors[0].to_string().contains("stale varies entry"),
            "{}",
            errors[0]
        );
    }
}

#[test]
fn varies_list_marks_its_examples() {
    let tree = lesson::load_tree(&fixture()).expect("the fixture loads");
    let mut examples = run::collect(&tree, Lang::Pt, None);
    varies(
        "[[examples]]\nmaster = \"core/networking/02-packet-loss\"\nfile = \"Retry.java\"\nreason = \"timing\"\n",
    )
    .mark(&mut examples);
    let marked: Vec<(&str, Option<&str>)> = examples
        .iter()
        .map(|example| (example.file_name.as_str(), example.varies.as_deref()))
        .collect();
    assert_eq!(
        marked,
        vec![("Rtt.java", None), ("Retry.java", Some("timing"))]
    );
}

#[test]
#[ignore = "needs JDK 25 in JAVA_HOME; the content workflow runs it"]
fn listed_example_is_run_but_not_compared() {
    let root = fresh_dir("run-varies").join("content");
    copy_dir(&fixture(), &root);
    // The output changes but the example is listed: a warning.
    edit(
        &root.join("core/networking/01-round-trip-time/pt.md"),
        "rtt = 60 ms",
        "rtt = 61 ms",
    );
    // This listed example now throws: it still fails.
    edit(
        &root.join("core/networking/02-packet-loss/pt.md"),
        "esperaMs *= 2;",
        "esperaMs *= 2; if (tentativa == 3) throw new IllegalStateException(\"boom\");",
    );
    let list = varies(
        "[[examples]]\nmaster = \"core/networking/01-round-trip-time\"\nfile = \"Rtt.java\"\nreason = \"timing\"\n\n[[examples]]\nmaster = \"core/networking/02-packet-loss\"\nfile = \"Retry.java\"\nreason = \"timing\"\n",
    );
    let verdicts = run_tree_with(&root, "run-varies-work", &list);
    assert_eq!(
        verdicts[0].1,
        Verdict::Varies {
            reason: "timing".to_string()
        }
    );
    assert!(verdicts[1].1.fails(), "{:?}", verdicts[1].1);
}

#[test]
fn bundled_varies_list_names_real_examples() {
    let content = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content");
    let tree = lesson::load_tree(&content).expect("the content tree loads");
    let list = VariesList::bundled().expect("the bundled list parses");
    assert_eq!(list.check(&tree), vec![]);
}

// The Rust runner (ADR 034), against `fixtures/rust-content`.

fn rust_fixture() -> PathBuf {
    common::fixtures().join("rust-content")
}

/// The varies entry for the fixture's panic example: the panic line holds
/// the thread's id, which changes on every run.
const PANIC_VARIES: &str = "[[examples]]\nmaster = \"rust/ownership/02-panics\"\nfile = \"index.rs\"\nreason = \"the panic line shows the thread id\"\n";

/// Runs the PT Rust examples of the tree at `root`, with `varies` marked.
fn run_rust_tree(root: &Path, name: &str, varies_text: &str) -> Vec<(Example, Verdict)> {
    let tree = lesson::load_tree(root).expect("the fixture loads");
    let mut examples = run::collect(&tree, Lang::Pt, None);
    varies(varies_text).mark(&mut examples);
    run_examples(&examples, name)
}

/// Collecting needs no toolchain: each `rust` block with an `output` is an
/// example, its deps are the crate ones only, and its file name is the IDE
/// name.
#[test]
fn rust_blocks_are_collected() {
    let tree = lesson::load_tree(&rust_fixture()).expect("the fixture loads");
    let examples = run::collect(&tree, Lang::Pt, None);
    let seen: Vec<(Language, &str, &str, Vec<String>)> = examples
        .iter()
        .map(|example| {
            (
                example.language,
                example.master.as_str(),
                example.file_name.as_str(),
                example.deps.clone(),
            )
        })
        .collect();
    assert_eq!(
        seen,
        vec![
            (Language::Rust, "rust/ownership/01-moves", "main.rs", vec![]),
            (
                Language::Rust,
                "rust/ownership/01-moves",
                "digits.rs",
                vec!["itoa@=1.0.19".to_string()]
            ),
            // The Maven coordinate in its `deps` is left to the Java runner.
            (
                Language::Rust,
                "rust/ownership/02-panics",
                "index.rs",
                vec![]
            ),
        ]
    );
    assert_eq!(
        examples[2].command.as_deref(),
        Some("cargo run --release -- 7")
    );
    // The Java fixture's examples are Java ones.
    let tree = lesson::load_tree(&fixture()).expect("the fixture loads");
    assert!(
        run::collect(&tree, Lang::Pt, None)
            .iter()
            .all(|example| example.language == Language::Java)
    );
    // Its panic example is a valid varies entry.
    assert_eq!(varies(PANIC_VARIES).check(&tree).len(), 1);
    let rust_tree = lesson::load_tree(&rust_fixture()).unwrap();
    assert_eq!(varies(PANIC_VARIES).check(&rust_tree), vec![]);
}

#[test]
#[ignore = "needs the pinned Rust toolchain and crates.io; the content workflow runs it"]
fn rust_fixture_examples_match_their_outputs() {
    let verdicts = run_rust_tree(&rust_fixture(), "run-rust-fixture", PANIC_VARIES);
    let verdicts: Vec<(&str, &Verdict)> = verdicts
        .iter()
        .map(|(example, verdict)| (example.file_name.as_str(), verdict))
        .collect();
    assert_eq!(
        verdicts,
        vec![
            ("main.rs", &Verdict::Match),
            // With a crates.io dependency.
            ("digits.rs", &Verdict::Match),
            // Run with `--release -- 7`: it panics as recorded.
            (
                "index.rs",
                &Verdict::Varies {
                    reason: "the panic line shows the thread id".to_string()
                }
            ),
        ]
    );
}

#[test]
#[ignore = "needs the pinned Rust toolchain and crates.io; the content workflow runs it"]
fn rust_wrong_output_is_a_mismatch() {
    let root = fresh_dir("run-rust-wrong-output").join("content");
    copy_dir(&rust_fixture(), &root);
    edit(
        &root.join("rust/ownership/01-moves/pt.md"),
        "len = 5",
        "len = 6",
    );
    // Code that does not compile is a mismatch with the compiler's message.
    edit(
        &root.join("rust/ownership/01-moves/pt.md"),
        "texto.len());",
        "texto.len()); let _x: u8 = \"no\";",
    );
    let verdicts = run_rust_tree(&root, "run-rust-wrong-output-work", PANIC_VARIES);
    assert_eq!(
        verdicts[0].1,
        Verdict::Mismatch {
            code: Some(0),
            expected: "movida = hello\nlen = 6".to_string(),
            actual: "movida = hello\nlen = 5".to_string(),
            stderr: String::new(),
        }
    );
    match &verdicts[1].1 {
        Verdict::Mismatch { actual, stderr, .. } => {
            assert_eq!(actual, "");
            assert!(stderr.contains("error[E0308]"), "{stderr}");
        }
        other => panic!("expected a mismatch, got {other:?}"),
    }
}

#[test]
#[ignore = "needs the pinned Rust toolchain and crates.io; the content workflow runs it"]
fn rust_listed_example_is_run_but_not_compared() {
    let root = fresh_dir("run-rust-varies").join("content");
    copy_dir(&rust_fixture(), &root);
    // The output changes but the example is listed: a warning.
    edit(
        &root.join("rust/ownership/01-moves/pt.md"),
        "len = 5",
        "len = 6",
    );
    // The panic example now reads a valid index: it no longer panics as
    // recorded, so it fails although it is listed.
    edit(
        &root.join("rust/ownership/02-panics/meta.toml"),
        "-- 7",
        "-- 1",
    );
    let list = format!(
        "[[examples]]\nmaster = \"rust/ownership/01-moves\"\nfile = \"main.rs\"\nreason = \"timing\"\n\n{PANIC_VARIES}"
    );
    let verdicts = run_rust_tree(&root, "run-rust-varies-work", &list);
    assert_eq!(
        verdicts[0].1,
        Verdict::Varies {
            reason: "timing".to_string()
        }
    );
    assert_eq!(verdicts[1].1, Verdict::Match);
    assert!(verdicts[2].1.fails(), "{:?}", verdicts[2].1);
}

/// The `content` workflow installs the toolchain the runner builds with.
#[test]
fn workflow_installs_the_pinned_rust_toolchain() {
    let workflow =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../.github/workflows/content.yml");
    let text = std::fs::read_to_string(&workflow).expect("the workflow is there");
    let line = format!("RUST_EXAMPLES_TOOLCHAIN: \"{}\"", run::rust::TOOLCHAIN);
    assert!(text.contains(&line), "content.yml must set {line}");
}
