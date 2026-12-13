//! The real outputs check against the synthetic fixture trees: it runs the
//! Java examples of `fixtures/content` with a real `java`, and the Rust
//! examples of `fixtures/rust-content` with the pinned toolchain.
//!
//! The tests that run Java need a JDK 25 (running the examples with
//! `--source 21`, ADR 017); the ones that run Rust (named `rust_...` and
//! `sqlx_...`) need the pinned toolchain of
//! `crates/content/data/rust-examples/rust-toolchain.toml` and crates.io,
//! and the sqlx one also `DATABASE_URL` and `psql` (ADR 034). So they are
//! `#[ignore]`d in the ordinary `cargo test`. The `content` workflow runs
//! them with `--ignored`, the Java ones in its `java-examples` job and the
//! Rust ones in its `rust-examples` job; locally, install what they need and
//! pass `--ignored` too.

mod common;

use std::path::{Path, PathBuf};
use std::process::Command;

use common::{copy_dir, edit, fresh_dir};
use lambdaria_content::lesson;
use lambdaria_content::run::{self, Example, JavaRunner, Runner, RustRunner, Verdict, rust};
use lambdaria_content::varies::VariesList;
use lambdaria_shared::content::{Lang, Track};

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
    let mut runners: Vec<Box<dyn Runner>> = vec![Box::new(JavaRunner::default())];
    run_examples(&mut runners, &examples, name)
}

/// Runs `examples` with `runners` in a fresh folder named after the test.
fn run_examples(
    runners: &mut [Box<dyn Runner>],
    examples: &[Example],
    name: &str,
) -> Vec<(Example, Verdict)> {
    let dir = fresh_dir(name);
    let mut verdicts = Vec::new();
    run::run(runners, examples, &dir.join("work"), |example, verdict| {
        verdicts.push((example.clone(), verdict.clone()));
    })
    .expect("the run starts");
    verdicts
}

fn fixture() -> PathBuf {
    common::fixtures().join("content")
}

/// The Java examples come out as before the runners were split: the Java
/// file name, the file's deps and its shown command. No Java needed.
#[test]
fn java_examples_are_collected_as_before() {
    let tree = lesson::load_tree(&fixture()).expect("the fixture loads");
    let examples = run::collect(&tree, Lang::Pt, None);
    let seen: Vec<(Track, &str, &str, Option<&str>)> = examples
        .iter()
        .map(|example| {
            (
                example.track,
                example.master.as_str(),
                example.file_name.as_str(),
                example.command.as_deref(),
            )
        })
        .collect();
    assert_eq!(
        seen,
        vec![
            (
                Track::Java,
                "core/networking/01-round-trip-time",
                "Rtt.java",
                Some("java Rtt.java")
            ),
            (
                Track::Java,
                "core/networking/02-packet-loss",
                "Retry.java",
                Some("java Retry.java")
            ),
        ]
    );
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

/// `--masters` keeps only the examples of the masters it names, and gives
/// back the keys that name no master of the tree (a typo, or a master the
/// pull request deleted) so the caller can warn about them. No Java needed.
#[test]
fn master_filter_keeps_only_the_named_masters() {
    let tree = lesson::load_tree(&fixture()).expect("the fixture loads");
    let masters_of = |examples: &[Example]| -> Vec<String> {
        examples
            .iter()
            .map(|example| example.master.clone())
            .collect()
    };

    let mut examples = run::collect(&tree, Lang::Pt, None);
    let unknown = run::retain_masters(
        &mut examples,
        &tree,
        &["core/networking/02-packet-loss".to_string()],
    );
    assert_eq!(masters_of(&examples), ["core/networking/02-packet-loss"]);
    assert!(unknown.is_empty());

    // Two masters: both stay, in the tree's order.
    let mut examples = run::collect(&tree, Lang::Pt, None);
    let unknown = run::retain_masters(
        &mut examples,
        &tree,
        &[
            "core/networking/02-packet-loss".to_string(),
            "core/networking/01-round-trip-time".to_string(),
        ],
    );
    assert_eq!(examples.len(), 2);
    assert!(unknown.is_empty());

    // An unknown key is reported and skipped; with nothing else named,
    // nothing is left to run.
    let mut examples = run::collect(&tree, Lang::Pt, None);
    let unknown = run::retain_masters(
        &mut examples,
        &tree,
        &["core/networking/09-gone".to_string()],
    );
    assert!(examples.is_empty());
    assert_eq!(unknown, ["core/networking/09-gone"]);
}

/// A master that exists but has no examples in the selected language is a
/// known key: it gives an empty selection, not a warning.
#[test]
fn master_filter_knows_masters_without_examples_in_a_language() {
    let root = fresh_dir("run-masters-en-partial").join("content");
    copy_dir(&fixture(), &root);
    std::fs::remove_file(root.join("core/networking/02-packet-loss/en.md"))
        .expect("the fixture has this file");
    let tree = lesson::load_tree(&root).expect("a tree with a missing EN loads");
    let mut examples = run::collect(&tree, Lang::En, None);
    let unknown = run::retain_masters(
        &mut examples,
        &tree,
        &["core/networking/02-packet-loss".to_string()],
    );
    assert!(examples.is_empty());
    assert!(unknown.is_empty());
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

/// The PT Rust examples of the tree at `root`, of the master folders whose
/// name starts with `master`, with `varies` marked.
fn rust_examples(root: &Path, master: &str, varies_text: &str) -> Vec<Example> {
    let tree = lesson::load_tree(root).expect("the fixture loads");
    let mut examples: Vec<Example> = run::collect(&tree, Lang::Pt, None)
        .into_iter()
        .filter(|example| {
            example
                .master
                .starts_with(&format!("rust/ownership/{master}"))
        })
        .collect();
    varies(varies_text).mark(&mut examples);
    examples
}

/// Runs Rust examples with a target folder of the test's own, inside the
/// shared one: the tests run in parallel, and the member names only differ
/// inside one run. The `content` workflow caches the shared folder.
fn run_rust(examples: &[Example], name: &str) -> Vec<(String, Verdict)> {
    let target = rust::target_dir().join(format!("test-{name}"));
    let mut runners: Vec<Box<dyn Runner>> = vec![Box::new(RustRunner::new(target))];
    run_examples(&mut runners, examples, name)
        .into_iter()
        .map(|(example, verdict)| (example.file_name, verdict))
        .collect()
}

/// `(file name, verdict)` pairs as `run_rust` returns them.
fn named(pairs: &[(&str, Verdict)]) -> Vec<(String, Verdict)> {
    pairs
        .iter()
        .map(|(name, verdict)| (name.to_string(), verdict.clone()))
        .collect()
}

/// Collecting needs no toolchain: each `rust` block with an `output` is a
/// Rust example with its file name, crate names and shown command.
#[test]
fn rust_blocks_are_collected() {
    let examples = rust_examples(&rust_fixture(), "", "");
    let seen: Vec<(Track, &str, Vec<String>, Option<&str>)> = examples
        .iter()
        .map(|example| {
            (
                example.track,
                example.file_name.as_str(),
                example.deps.clone(),
                example.command.as_deref(),
            )
        })
        .collect();
    let none = Vec::<String>::new;
    assert_eq!(
        seen,
        vec![
            (
                Track::Rust,
                "moves.rs",
                none(),
                Some("cargo run --bin moves")
            ),
            (
                Track::Rust,
                "index.rs",
                none(),
                Some("cargo run --release --bin index")
            ),
            (
                Track::Rust,
                "borrow.rs",
                none(),
                Some("cargo build --bin borrow")
            ),
            (
                Track::Rust,
                "json.rs",
                vec!["serde_json".to_string()],
                Some("cargo run --bin json")
            ),
            (
                Track::Rust,
                "sums.rs",
                none(),
                Some("cargo test --bin sums")
            ),
            (
                Track::Rust,
                "lint.rs",
                none(),
                Some("cargo clippy --bin lint")
            ),
            (
                Track::Rust,
                "store.rs",
                vec!["sqlx".to_string(), "tokio".to_string()],
                Some("cargo run --bin store")
            ),
        ]
    );
    // A varies entry for a Rust example needs `track = "rust"`.
    let tree = lesson::load_tree(&rust_fixture()).unwrap();
    let java_entry = "[[examples]]\nmaster = \"rust/ownership/01-moves\"\nfile = \"moves.rs\"\nreason = \"timing\"\n";
    assert_eq!(varies(java_entry).check(&tree).len(), 1);
    let rust_entry = format!("{java_entry}track = \"rust\"\n");
    assert_eq!(varies(&rust_entry).check(&tree), vec![]);
}

#[test]
#[ignore = "needs the pinned Rust toolchain and crates.io; the content workflow runs it"]
fn rust_example_runs_and_matches() {
    let examples = rust_examples(&rust_fixture(), "01", "");
    let verdicts = run_rust(&examples, "rust-runs");
    assert_eq!(
        verdicts,
        named(&[
            ("moves.rs", Verdict::Match),
            // A panic, with `--release`: stderr and exit code 101.
            ("index.rs", Verdict::Match),
            // Must not compile: the compiler's message.
            ("borrow.rs", Verdict::Match),
            // With a crate of the pin table.
            ("json.rs", Verdict::Match),
        ])
    );
}

#[test]
#[ignore = "needs the pinned Rust toolchain and crates.io; the content workflow runs it"]
fn rust_wrong_output_is_a_mismatch() {
    let root = fresh_dir("rust-wrong-output").join("content");
    copy_dir(&rust_fixture(), &root);
    let lesson = root.join("rust/ownership/01-moves/pt.md");
    edit(&lesson, "len = 5", "len = 6");
    // `moves.rs` no longer compiles, though it is a `cargo run` example.
    edit(
        &lesson,
        "movida.len());",
        "movida.len()); let _x: u8 = \"no\";",
    );
    // `json.rs` prints something else: a plain mismatch.
    edit(&lesson, "\"patas\": 10", "\"patas\": 8");
    let examples = rust_examples(&root, "01", "");
    let verdicts = run_rust(&examples, "rust-wrong-output-work");
    match &verdicts[0].1 {
        Verdict::Mismatch { actual, stderr, .. } => {
            assert_eq!(actual, "");
            assert!(stderr.contains("error[E0308]"), "{stderr}");
            assert!(stderr.contains("--> moves.rs:"), "{stderr}");
        }
        other => panic!("expected a mismatch, got {other:?}"),
    }
    assert_eq!(verdicts[1].1, Verdict::Match);
    assert_eq!(verdicts[2].1, Verdict::Match);
    assert_eq!(
        verdicts[3].1,
        Verdict::Mismatch {
            code: Some(0),
            expected: "{\"nome\":\"Ferris\",\"patas\":10}".to_string(),
            actual: "{\"nome\":\"Ferris\",\"patas\":8}".to_string(),
            stderr: String::new(),
        }
    );
}

#[test]
#[ignore = "needs the pinned Rust toolchain and crates.io; the content workflow runs it"]
fn rust_compile_error_matches() {
    let root = fresh_dir("rust-compile-error").join("content");
    copy_dir(&rust_fixture(), &root);
    let examples = rust_examples(&root, "01", "");
    let borrow: Vec<Example> = examples
        .into_iter()
        .filter(|example| example.file_name == "borrow.rs")
        .collect();
    assert_eq!(
        run_rust(&borrow, "rust-compile-error-work"),
        named(&[("borrow.rs", Verdict::Match)])
    );
    // Fixed so it compiles: a `cargo build` example must fail to build.
    edit(
        &root.join("rust/ownership/01-moves/pt.md"),
        "let dono = texto;",
        "let dono = texto.clone();",
    );
    let fixed: Vec<Example> = rust_examples(&root, "01", "")
        .into_iter()
        .filter(|example| example.file_name == "borrow.rs")
        .collect();
    let verdicts = run_rust(&fixed, "rust-compile-error-fixed");
    assert!(verdicts[0].1.fails(), "{:?}", verdicts[0].1);
}

#[test]
#[ignore = "needs the pinned Rust toolchain and crates.io; the content workflow runs it"]
fn rust_test_mode_matches() {
    let examples = rust_examples(&rust_fixture(), "02", "");
    assert_eq!(
        run_rust(&examples, "rust-test-mode"),
        named(&[("sums.rs", Verdict::Match), ("lint.rs", Verdict::Match)])
    );
}

#[test]
#[ignore = "needs the pinned Rust toolchain and crates.io; the content workflow runs it"]
fn rust_listed_example_is_run_but_not_compared() {
    let root = fresh_dir("rust-varies").join("content");
    copy_dir(&rust_fixture(), &root);
    let lesson = root.join("rust/ownership/01-moves/pt.md");
    // The output changes but the example is listed: a warning.
    edit(&lesson, "len = 5", "len = 6");
    // The panic example now reads a valid index: it no longer panics as
    // recorded, so it fails although it is listed.
    edit(&lesson, "numeros.len() + 4", "numeros.len() - 1");
    let list = "[[examples]]\nmaster = \"rust/ownership/01-moves\"\nfile = \"moves.rs\"\ntrack = \"rust\"\nreason = \"timing\"\n\n[[examples]]\nmaster = \"rust/ownership/01-moves\"\nfile = \"index.rs\"\ntrack = \"rust\"\nreason = \"timing\"\n";
    let examples: Vec<Example> = rust_examples(&root, "01", list)
        .into_iter()
        .filter(|example| ["moves.rs", "index.rs"].contains(&example.file_name.as_str()))
        .collect();
    let verdicts = run_rust(&examples, "rust-varies-work");
    assert_eq!(
        verdicts[0].1,
        Verdict::Varies {
            reason: "timing".to_string()
        }
    );
    assert!(verdicts[1].1.fails(), "{:?}", verdicts[1].1);
}

/// Whether the database `name` exists on the server of `DATABASE_URL`.
fn database_exists(name: &str) -> bool {
    let url = std::env::var("DATABASE_URL").expect("DATABASE_URL is set");
    let output = Command::new("psql")
        .args(["-X", "-At", "-d", &url, "-c"])
        .arg(format!(
            "SELECT 1 FROM pg_database WHERE datname = '{name}'"
        ))
        .output()
        .expect("psql runs");
    assert!(output.status.success(), "{output:?}");
    String::from_utf8_lossy(&output.stdout).trim() == "1"
}

#[test]
#[ignore = "needs the pinned Rust toolchain, crates.io, psql and DATABASE_URL; the content workflow runs it"]
fn sqlx_example_gets_a_fresh_database() {
    let examples = rust_examples(&rust_fixture(), "03", "");
    // Twice: the second run gets a fresh database again, so the table the
    // first run created is gone ("tabelas no inicio: 0").
    for round in ["sqlx-database", "sqlx-database-again"] {
        assert_eq!(
            run_rust(&examples, round),
            named(&[("store.rs", Verdict::Match)])
        );
        // Dropped afterwards.
        assert!(!database_exists(&rust::database_name(0)));
    }
}

/// The `content` workflow's Rust job installs the toolchain of the pinned
/// file, and its cache key names the files that decide the build.
#[test]
fn workflow_uses_the_pinned_rust_files() {
    let workflow =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../.github/workflows/content.yml");
    let text = std::fs::read_to_string(&workflow).expect("the workflow is there");
    for needle in [
        "rust-examples:",
        "java-examples:",
        "crates/content/data/rust-examples/rust-toolchain.toml",
        "crates/content/data/rust-examples/Cargo.lock",
        "crates/content/data/rust-examples/Cargo.toml",
        "--track rust --lang pt",
        "--track rust --lang en",
        "--track java --lang pt",
        "--track java --lang en",
    ] {
        assert!(text.contains(needle), "content.yml must contain {needle:?}");
    }
}

/// `run-examples` on a tree other than the repo's `content/` ignores the
/// bundled varies list's Java entries instead of calling them stale: the
/// list is checked only against the repo's own tree.
#[test]
#[ignore = "needs the pinned Rust toolchain, crates.io, psql and DATABASE_URL; the content workflow runs it"]
fn run_examples_on_the_rust_fixture_passes() {
    let output = Command::new(env!("CARGO_BIN_EXE_lambdaria-content"))
        .arg("run-examples")
        .arg(rust_fixture())
        .args(["--track", "rust"])
        .output()
        .expect("lambdaria-content runs");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(!stderr.contains("stale varies entry"), "{stderr}");
    assert!(output.status.success(), "{stderr}");
}
