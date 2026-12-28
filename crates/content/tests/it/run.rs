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
//! pass `--ignored` too. The Kotlin ones (named `kotlin_...`) run the
//! examples of `fixtures/kotlin-content` with the pinned compiler and need
//! a JDK 25, Maven and Maven Central, and the PostgreSQL one also
//! `DATABASE_URL` and `psql`; the workflow runs them in its
//! `kotlin-examples` job. The Python ones (named `python_...`) run the
//! examples of `fixtures/python-content` with the pinned uv and CPython and
//! need PyPI (or a warm environment cache), and the PostgreSQL one also
//! `DATABASE_URL` and `psql`; the workflow runs them in its
//! `python-examples` job. The JavaScript/TypeScript ones (named `js_ts_...`)
//! run the examples of `fixtures/js-ts-content` with the pinned Node.js of
//! `crates/content/data/js-ts-examples/.node-version` first on `PATH` and
//! need the npm registry (or a warm npm cache), and the PostgreSQL one also
//! `DATABASE_URL` and `psql`; the workflow runs them in its `js-ts-examples`
//! job. The Go ones (named `golang_...`) run the examples of
//! `fixtures/go-content` with the pinned Go toolchain of
//! `crates/content/data/go-examples/go.mod` first on `PATH` and need the Go
//! module proxy (or a warm module cache), and the PostgreSQL one also
//! `DATABASE_URL` and `psql`; the workflow runs them in its `go-examples`
//! job. The C# ones (named `csharp_...`) run the examples of
//! `fixtures/csharp-content` with the pinned .NET SDK of
//! `crates/content/data/csharp-examples/global.json` on `PATH` and need
//! nuget.org (or a warm package cache), and the PostgreSQL one also
//! `DATABASE_URL` and `psql`; the workflow runs them in its `csharp-examples`
//! job. The PHP ones (named `php_...`) run the examples of
//! `fixtures/php-content` with the image, extensions and Composer of
//! `crates/content/data/php-examples/php-version.toml` and need Packagist (or
//! a warm Composer cache), and the PostgreSQL one also `DATABASE_URL` and
//! `psql`; the workflow runs them in its `php-examples` job. The shell ones
//! (named `shell_...`) run the examples of
//! `fixtures/shell-content` with bash 5.2 in the sandbox (Linux, `unshare`,
//! started as root with `LAMBDARIA_SHELL_USER` naming an unprivileged user);
//! the workflow runs them in its `shell-examples` job. The C and C++ ones
//! (named `ccpp_...`) run the examples of `fixtures/c-cpp-content` with the
//! LLVM release of `crates/content/data/c-cpp-examples/toolchain.toml` on
//! `PATH`, Valgrind, libpq and x86-64 Linux, and need the network for the
//! pinned headers (or a warm cache), and the PostgreSQL one also
//! `DATABASE_URL` and `psql`; the workflow runs them in its `c-cpp-examples`
//! job. The Ruby ones (named `ruby_...`) run the examples of
//! `fixtures/ruby-content` with the Ruby of
//! `crates/content/data/ruby-examples/.ruby-version` first on `PATH` and need
//! rubygems.org (or a warm cache), and the `rails` and `pg` ones also
//! `DATABASE_URL` and `psql`; the workflow runs them in its `ruby-examples`
//! job.

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use crate::common;
use crate::common::{Harness, copy_dir, edit, fresh_dir};
use lambdaria_content::error::RunError;
use lambdaria_content::lesson;
use lambdaria_content::run::{
    self, CCppRunner, CSharpRunner, Example, Exit, GoRunner, JavaRunner, JsTsRunner, KotlinRunner,
    PhpRunner, PythonRunner, RubyRunner, Runner, RunnerKind, RustRunner, ShellRunner, Verdict,
    c_cpp, csharp, go, js_ts, kotlin, php, python, ruby, rust, shell,
};
use lambdaria_content::varies::VariesList;
use lambdaria_shared::content::{Lang, Track};
#[cfg(unix)]
use rustix::process::{Pid, Signal, kill_process, test_kill_process};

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
    let seen: Vec<(RunnerKind, &str, &str, Option<&str>)> = examples
        .iter()
        .map(|example| {
            (
                example.kind,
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
                RunnerKind::Track(Track::Java),
                "core/networking/01-round-trip-time",
                "Rtt.java",
                Some("java Rtt.java")
            ),
            (
                RunnerKind::Track(Track::Java),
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
            expected_exit: Exit::Any,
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
    let seen: Vec<(RunnerKind, &str, Vec<String>, Option<&str>)> = examples
        .iter()
        .map(|example| {
            (
                example.kind,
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
                RunnerKind::Track(Track::Rust),
                "moves.rs",
                none(),
                Some("cargo run --bin moves")
            ),
            (
                RunnerKind::Track(Track::Rust),
                "index.rs",
                none(),
                Some("cargo run --release --bin index")
            ),
            (
                RunnerKind::Track(Track::Rust),
                "borrow.rs",
                none(),
                Some("cargo build --bin borrow")
            ),
            (
                RunnerKind::Track(Track::Rust),
                "json.rs",
                vec!["serde_json".to_string()],
                Some("cargo run --bin json")
            ),
            (
                RunnerKind::Track(Track::Rust),
                "sums.rs",
                none(),
                Some("cargo test --bin sums")
            ),
            (
                RunnerKind::Track(Track::Rust),
                "lint.rs",
                none(),
                Some("cargo clippy --bin lint")
            ),
            (
                RunnerKind::Track(Track::Rust),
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
            expected_exit: Exit::Any,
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

fn kotlin_fixture() -> PathBuf {
    common::fixtures().join("kotlin-content")
}

/// The PT Kotlin examples of the Kotlin fixture whose master folder starts
/// with `master` and whose file name is one of `files` (all when empty).
fn kotlin_examples(master: &str, files: &[&str]) -> Vec<Example> {
    let tree = lesson::load_tree(&kotlin_fixture()).expect("the fixture loads");
    run::collect(&tree, Lang::Pt, None)
        .into_iter()
        .filter(|example| example.kind == RunnerKind::Track(Track::Kotlin))
        .filter(|example| {
            example
                .master
                .starts_with(&format!("kotlin/basics/{master}"))
        })
        .filter(|example| files.is_empty() || files.contains(&example.file_name.as_str()))
        .collect()
}

/// Runs Kotlin examples with a compile cache of the test's own (the tests
/// run in parallel, in one process) and returns `(file name, verdict)`.
fn run_kotlin(examples: &[Example], name: &str) -> Vec<(String, Verdict)> {
    assert!(
        std::env::var_os("JAVA_HOME").is_some(),
        "set JAVA_HOME to a JDK 25 to run this test"
    );
    let cache = kotlin::cache_dir().join(format!("test-{name}"));
    let mut runners: Vec<Box<dyn Runner>> =
        vec![Box::new(KotlinRunner::new(run::java_program(), cache))];
    run_examples(&mut runners, examples, name)
        .into_iter()
        .map(|(example, verdict)| (example.file_name, verdict))
        .collect()
}

/// A program that asks where its own class came from gets a path it can
/// open, even when the compile cache's path has a space and an accent (the
/// JVM hands it out URL-encoded).
#[test]
#[ignore = "needs JDK 25, Maven and Maven Central; the content workflow runs it"]
fn kotlin_cache_path_with_a_space_or_accent_is_readable() {
    let mut examples = kotlin_examples("01", &["ola.kt"]);
    examples[0].code = r#"class Porta

fun main() {
    val classes = Porta::class.java.protectionDomain.codeSource.location.path
    println(java.io.File(classes, "Porta.class").isFile)
}
"#
    .to_string();
    examples[0].expected = "true".to_string();
    let cache = kotlin::cache_dir().join("test cache é");
    let mut runners: Vec<Box<dyn Runner>> =
        vec![Box::new(KotlinRunner::new(run::java_program(), cache))];
    let verdicts = run_examples(&mut runners, &examples, "kotlin-accent");
    assert_eq!(verdicts[0].1, Verdict::Match);
}

#[test]
#[ignore = "needs JDK 25, Maven and Maven Central; the content workflow runs it"]
fn kotlin_example_runs_and_matches() {
    let examples = kotlin_examples("01", &["ola.kt"]);
    // Twice: the second run reads the compile cache.
    for round in ["kotlin-runs", "kotlin-runs-cached"] {
        assert_eq!(
            run_kotlin(&examples, "kotlin-runs"),
            named(&[("ola.kt", Verdict::Match)]),
            "{round}"
        );
    }
}

#[test]
#[ignore = "needs JDK 25, Maven and Maven Central; the content workflow runs it"]
fn kotlin_exception_example_matches() {
    // An uncaught exception: stdout, then the stack trace, and exit code 1.
    let examples = kotlin_examples("01", &["estoque.kt"]);
    assert_eq!(
        run_kotlin(&examples, "kotlin-exception"),
        named(&[("estoque.kt", Verdict::Match)])
    );
}

#[test]
#[ignore = "needs JDK 25, Maven and Maven Central; the content workflow runs it"]
fn kotlin_compile_error_matches() {
    // Must not compile: the compiler's diagnostics, with the heading's name.
    let examples = kotlin_examples("01", &["preco.kt"]);
    assert_eq!(
        run_kotlin(&examples, "kotlin-compile-error"),
        named(&[("preco.kt", Verdict::Match)])
    );

    // The same code fixed compiles, so the compile-only example fails.
    let mut fixed = examples.clone();
    fixed[0].code = "fun main() {\n    println(1)\n}\n".to_string();
    let verdicts = run_kotlin(&fixed, "kotlin-compile-error-fixed");
    assert!(verdicts[0].1.fails(), "{:?}", verdicts[0].1);
}

#[test]
#[ignore = "needs JDK 25, Maven and Maven Central; the content workflow runs it"]
fn kotlin_coroutines_example_matches() {
    let examples = kotlin_examples("02", &["tarefas.kt", "json.kt"]);
    assert_eq!(
        run_kotlin(&examples, "kotlin-coroutines"),
        named(&[
            ("tarefas.kt", Verdict::Match),
            // The serialization pin brings its compiler plugin.
            ("json.kt", Verdict::Match),
        ])
    );
}

#[test]
#[ignore = "needs JDK 25, Maven and Maven Central; the content workflow runs it"]
fn kotlin_test_mode_matches() {
    // One test passes and one fails: the launcher's tree and exit code 1.
    let examples = kotlin_examples("02", &["CalculadoraTest.kt"]);
    assert_eq!(
        run_kotlin(&examples, "kotlin-test-mode"),
        named(&[("CalculadoraTest.kt", Verdict::Match)])
    );
}

#[test]
#[ignore = "needs JDK 25, Maven and Maven Central; the content workflow runs it"]
fn kotlin_javap_mode_matches() {
    let examples = kotlin_examples("02", &["dobro.kt"]);
    assert_eq!(
        run_kotlin(&examples, "kotlin-javap"),
        named(&[("dobro.kt", Verdict::Match)])
    );
}

#[test]
#[ignore = "needs JDK 25, Maven and Maven Central; the content workflow runs it"]
fn kotlin_ktor_test_application_matches() {
    let examples = kotlin_examples("03", &[]);
    assert_eq!(
        run_kotlin(&examples, "kotlin-ktor"),
        named(&[("rota.kt", Verdict::Match)])
    );
}

#[test]
#[ignore = "needs JDK 25, Maven, Maven Central, psql and DATABASE_URL; the content workflow runs it"]
fn kotlin_postgres_example_gets_a_fresh_database() {
    let examples = kotlin_examples("04", &[]);
    // Twice: `CREATE TABLE` would fail on the database of the first run.
    for round in ["kotlin-database", "kotlin-database-again"] {
        assert_eq!(
            run_kotlin(&examples, round),
            named(&[("banco.kt", Verdict::Match)])
        );
        // Dropped afterwards.
        assert!(!database_exists(&run::database_name(0)));
    }
}

/// The committed lock is what the pin table resolves to today: every jar
/// of the compiler, of each pin alone and of all pins together, with its
/// SHA-256. With `LAMBDARIA_KOTLIN_WRITE_LOCK` set, it writes the lock
/// instead (after a pin change; see `pins.toml`).
#[test]
#[ignore = "needs JDK 25, Maven and Maven Central; the content workflow runs it"]
fn kotlin_lock_matches_the_pin_table() {
    let version = kotlin::version_file().expect("kotlin-version.toml reads");
    let table = kotlin::pin_table().expect("pins.toml reads");
    let modules = kotlin::lock_modules(&version.compiler, &table);
    let work = fresh_dir("kotlin-lock").join("maven");
    let resolved = kotlin::resolve(&modules, &work).expect("Maven resolves the pins");
    let jars = kotlin::lock_entries(resolved.values().flatten()).expect("the jars hash");
    let text = kotlin::format_lock(&jars);
    if std::env::var_os("LAMBDARIA_KOTLIN_WRITE_LOCK").is_some() {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("data/kotlin-examples/lock.txt");
        std::fs::write(&path, &text).expect("the lock writes");
        return;
    }
    assert_eq!(
        text,
        kotlin::LOCK,
        "lock.txt is not what pins.toml resolves to"
    );
    let compiler = jars
        .iter()
        .find(|jar| jar.coordinate == version.compiler.coordinate)
        .expect("the compiler jar is in the lock");
    assert_eq!(compiler.sha256, version.compiler.sha256);
}

/// The `content` workflow's Kotlin job runs the Kotlin tests and both
/// languages, its Maven cache key names the pin files, and the other jobs
/// skip the Kotlin tests.
#[test]
fn workflow_runs_the_kotlin_job() {
    let workflow =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../.github/workflows/content.yml");
    let text = std::fs::read_to_string(&workflow).expect("the workflow is there");
    for needle in [
        "kotlin-examples:",
        "needs.scope.outputs.kotlin == 'true'",
        "crates/content/data/kotlin-examples/kotlin-version.toml",
        "crates/content/data/kotlin-examples/pins.toml",
        "crates/content/data/kotlin-examples/lock.txt",
        kotlin::CACHE_VAR,
        "--ignored run::kotlin_",
        "--track kotlin --lang pt",
        "--track kotlin --lang en",
        "--skip sqlx_ --skip kotlin_",
        "run::rust_ run::sqlx_ run::run_examples_on_the_rust_ --skip kotlin_",
    ] {
        assert!(text.contains(needle), "content.yml must contain {needle:?}");
    }
}

/// `run-examples --track kotlin` on the fixture passes, in both languages.
#[test]
#[ignore = "needs JDK 25, Maven, Maven Central, psql and DATABASE_URL; the content workflow runs it"]
fn kotlin_run_examples_on_the_fixture_passes() {
    for lang in ["pt", "en"] {
        let output = Command::new(env!("CARGO_BIN_EXE_lambdaria-content"))
            .arg("run-examples")
            .arg(kotlin_fixture())
            .args(["--track", "kotlin", "--lang", lang])
            .env(
                kotlin::CACHE_VAR,
                kotlin::cache_dir().join(format!("test-cli-{lang}")),
            )
            .output()
            .expect("lambdaria-content runs");
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(output.status.success(), "{lang}: {stderr}");
    }
}

fn python_fixture() -> PathBuf {
    common::fixtures().join("python-content")
}

/// The PT Python examples of the Python fixture whose master folder starts
/// with `master` and whose file name is one of `files` (all when empty).
fn python_examples(master: &str, files: &[&str]) -> Vec<Example> {
    let tree = lesson::load_tree(&python_fixture()).expect("the fixture loads");
    run::collect(&tree, Lang::Pt, None)
        .into_iter()
        .filter(|example| example.kind == RunnerKind::Track(Track::Python))
        .filter(|example| {
            example
                .master
                .starts_with(&format!("python/python-basics/{master}"))
        })
        .filter(|example| files.is_empty() || files.contains(&example.file_name.as_str()))
        .collect()
}

/// Runs Python examples with the shared environment cache (its entries are
/// complete before they are used, so parallel tests can share it) and
/// returns `(file name, verdict)`.
fn run_python(examples: &[Example], name: &str) -> Vec<(String, Verdict)> {
    let mut runners: Vec<Box<dyn Runner>> = vec![Box::new(PythonRunner::new(
        PathBuf::from("uv"),
        python::cache_dir(),
    ))];
    run_examples(&mut runners, examples, name)
        .into_iter()
        .map(|(example, verdict)| (example.file_name, verdict))
        .collect()
}

/// Asserts that each of `files` in `master` matches its recorded output.
fn python_matches(master: &str, files: &[&str], name: &str) {
    let examples = python_examples(master, files);
    let expected: Vec<(&str, Verdict)> = files.iter().map(|file| (*file, Verdict::Match)).collect();
    assert_eq!(run_python(&examples, name), named(&expected));
}

#[test]
#[ignore = "needs uv 0.13.7 and PyPI; the content workflow runs it"]
fn python_example_runs_and_matches() {
    // Twice: the second run reads the environment cache.
    for round in ["python-runs", "python-runs-cached"] {
        python_matches("01", &["ola.py"], round);
    }
    // A wrong recorded output is a mismatch.
    let mut examples = python_examples("01", &["ola.py"]);
    examples[0].expected = examples[0].expected.replace("9 letras", "8 letras");
    let verdicts = run_python(&examples, "python-wrong-output");
    assert!(verdicts[0].1.fails(), "{:?}", verdicts[0].1);
}

#[test]
#[ignore = "needs uv 0.13.7 and PyPI; the content workflow runs it"]
fn python_traceback_example_matches() {
    // stdout, then the traceback with PEP 657 carets, and exit code 1.
    python_matches("01", &["converte.py"], "python-traceback");
}

#[test]
#[ignore = "needs uv 0.13.7 and PyPI; the content workflow runs it"]
fn python_syntax_error_matches() {
    python_matches("01", &["sintaxe.py"], "python-syntax-error");
    // The same code fixed runs cleanly, so the example fails.
    let mut fixed = python_examples("01", &["sintaxe.py"]);
    fixed[0].code = "def dobro(n):\n    return n * 2\n".to_string();
    let verdicts = run_python(&fixed, "python-syntax-error-fixed");
    assert!(verdicts[0].1.fails(), "{:?}", verdicts[0].1);
}

#[test]
#[ignore = "needs uv 0.13.7 and PyPI; the content workflow runs it"]
fn python_undeclared_import_fails() {
    // Without the `fastapi` pin, `import fastapi` is not installed.
    let mut examples = python_examples("03", &["api.py"]);
    examples[0].deps.clear();
    let verdicts = run_python(&examples, "python-undeclared");
    match &verdicts[0].1 {
        Verdict::Mismatch { stderr, .. } => {
            assert!(stderr.contains("ModuleNotFoundError"), "{stderr}");
        }
        other => panic!("expected a mismatch, got {other:?}"),
    }
}

#[test]
#[ignore = "needs uv 0.13.7 and PyPI; the content workflow runs it"]
fn python_mypy_error_matches() {
    // An int passed where str is expected and an unchecked `X | None`.
    python_matches("02", &["tipos.py"], "python-mypy-error");
}

#[test]
#[ignore = "needs uv 0.13.7 and PyPI; the content workflow runs it"]
fn python_mypy_success_matches() {
    python_matches("02", &["tipado.py"], "python-mypy-success");
}

#[test]
#[ignore = "needs uv 0.13.7 and PyPI; the content workflow runs it"]
fn python_pytest_mode_matches() {
    // One test passes and one fails: pytest -v and exit code 1.
    python_matches("02", &["test_preco.py"], "python-pytest");
}

#[test]
#[ignore = "needs uv 0.13.7 and PyPI; the content workflow runs it"]
fn python_ruff_mode_matches() {
    // `ruff check` findings, and `ruff format --diff` (diff on stdout, the
    // count on stderr).
    python_matches("02", &["estilo.py", "formato.py"], "python-ruff");
}

#[test]
#[ignore = "needs uv 0.13.7 and PyPI; the content workflow runs it"]
fn python_dis_mode_matches() {
    python_matches("02", &["dobro.py"], "python-dis");
}

#[test]
#[ignore = "needs uv 0.13.7 and PyPI; the content workflow runs it"]
fn python_profile_mode_is_stable() {
    // The profile's call counts and order, timings normalized, are the same
    // on every run.
    for round in 0..20 {
        python_matches("02", &["fib.py"], &format!("python-profile-{round}"));
    }
}

#[test]
#[ignore = "needs uv 0.13.7 and PyPI; the content workflow runs it"]
fn python_asyncio_taskgroup_matches() {
    python_matches("01", &["tarefas.py"], "python-taskgroup");
}

#[test]
#[ignore = "needs uv 0.13.7 and PyPI; the content workflow runs it"]
fn python_fastapi_testclient_matches() {
    python_matches("03", &["api.py"], "python-fastapi");
}

#[test]
#[ignore = "needs uv 0.13.7 and PyPI; the content workflow runs it"]
fn python_numpy_example_matches() {
    python_matches("03", &["grade.py"], "python-numpy");
}

#[test]
#[ignore = "needs uv 0.13.7, PyPI, psql and DATABASE_URL; the content workflow runs it"]
fn python_postgres_example_gets_a_fresh_database() {
    // Twice: `CREATE TABLE` would fail on the database of the first run.
    for round in ["python-database", "python-database-again"] {
        python_matches("04", &["banco.py"], round);
        // Dropped afterwards.
        assert!(!database_exists(&run::database_name(0)));
    }
}

/// The `content` workflow's Python job runs the Python tests and both
/// languages, its caches are keyed on the pin files, and the other jobs
/// skip the Python tests.
#[test]
fn workflow_runs_the_python_job() {
    let workflow =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../.github/workflows/content.yml");
    let text = std::fs::read_to_string(&workflow).expect("the workflow is there");
    for needle in [
        "python-examples:",
        "needs.scope.outputs.python == 'true'",
        "astral-sh/setup-uv@",
        "crates/content/data/python-examples/pyproject.toml",
        "crates/content/data/python-examples/uv.lock",
        "crates/content/data/python-examples/.python-version",
        "uv lock --check",
        python::CACHE_VAR,
        // The workshop's harness, which the Python tests run (M4.5 Task 15).
        "- \"crates/client/workshop/harness.py\"",
        "--ignored run::python_",
        "--track python --lang pt",
        "--track python --lang en",
        "--skip kotlin_ --skip python_",
        "--ignored run::kotlin_ --skip python_",
    ] {
        assert!(text.contains(needle), "content.yml must contain {needle:?}");
    }
}

/// `run-examples --track python` on the fixture passes, in both languages.
#[test]
#[ignore = "needs uv 0.13.7, PyPI, psql and DATABASE_URL; the content workflow runs it"]
fn python_run_examples_on_the_fixture_passes() {
    for lang in ["pt", "en"] {
        let output = Command::new(env!("CARGO_BIN_EXE_lambdaria-content"))
            .arg("run-examples")
            .arg(python_fixture())
            .args(["--track", "python", "--lang", lang])
            .output()
            .expect("lambdaria-content runs");
        let stderr = String::from_utf8_lossy(&output.stderr);
        let stdout = String::from_utf8_lossy(&output.stdout);
        assert!(output.status.success(), "{lang}: {stdout}{stderr}");
        assert!(stdout.contains("15 examples, 15 match"), "{lang}: {stdout}");
    }
}

/// The workshop exercises (M4.5 Task 15) on the pinned CPython. The module's
/// name starts with `python_`, so the workflow's Python job runs these tests
/// and the other jobs skip them.
mod python_workshop {
    use lambdaria_content::run::workshop::{ExerciseProblem, WorkshopRunner};
    use lambdaria_content::workshop::Exercise;
    use lambdaria_shared::workshop::RunOutcome;

    use super::*;

    /// The exercises of the Python fixture, in folder order.
    fn exercises() -> Vec<Exercise> {
        let tree = lesson::load_tree(&python_fixture()).expect("the fixture loads");
        tree.tracks
            .into_iter()
            .flat_map(|track| track.exercises)
            .collect()
    }

    fn runner(name: &str) -> WorkshopRunner {
        let work = common::fresh_dir(&format!("python-workshop-{name}"));
        WorkshopRunner::prepare(PathBuf::from("uv"), python::cache_dir(), &work)
            .expect("uv and the pinned CPython")
    }

    /// Without the pinned uv the check is an error, never "the start
    /// fails, good". This one needs no uv, so it always runs.
    #[test]
    fn a_missing_interpreter_is_an_error() {
        let work = common::fresh_dir("python-workshop-no-uv");
        let result = WorkshopRunner::prepare(PathBuf::from("/no/such/uv"), work.clone(), &work);
        assert!(
            matches!(result, Err(RunError::Toolchain { .. })),
            "a missing uv must be a toolchain error"
        );
    }

    #[test]
    #[ignore = "needs uv 0.13.7; the content workflow runs it"]
    fn solution_must_pass() {
        let runner = runner("solution");
        for exercise in exercises() {
            assert_eq!(runner.check(&exercise).unwrap(), [], "{}", exercise.id);
        }

        let mut wrong = exercises().remove(0);
        wrong.solution = "def total(prices):\n    return 1\n".to_string();
        let fail = RunOutcome::Fail {
            test: "test_adds_the_prices".to_string(),
            message: "assert total([1500, 2500]) == 4000".to_string(),
            failed: 2,
            total: 2,
        };
        assert_eq!(
            runner.check(&wrong).unwrap(),
            [ExerciseProblem::SolutionDoesNotPass(fail)]
        );
    }

    #[test]
    #[ignore = "needs uv 0.13.7; the content workflow runs it"]
    fn start_must_fail() {
        let runner = runner("start");
        let mut done = exercises().remove(0);
        done.start = done.solution.clone();
        assert_eq!(runner.check(&done).unwrap(), [ExerciseProblem::StartPasses]);
        // Raising, stopping the interpreter's way or not defining the
        // function at all: none passes, so each is a good start.
        for start in ["raise SystemExit(0)\n", "", "def total(prices): ...\n"] {
            done.start = start.to_string();
            assert_eq!(runner.check(&done).unwrap(), [], "{start:?}");
        }
    }

    /// The start "fails" such tests too, so they are a problem of their
    /// own, and the only one reported.
    #[test]
    #[ignore = "needs uv 0.13.7; the content workflow runs it"]
    fn tests_that_do_not_compile_are_their_own_problem() {
        let runner = runner("syntax");
        let mut broken = exercises().remove(0);
        broken.tests = "def test_a():\n    assert total([]) ==\n".to_string();
        let problems = runner.check(&broken).unwrap();
        assert!(
            matches!(&problems[..], [ExerciseProblem::TestsDoNotCompile(message)]
                if message.starts_with("SyntaxError")),
            "{problems:?}"
        );
    }

    /// A program that ends without an answer tells nothing about the tests.
    #[test]
    #[ignore = "needs uv 0.13.7; the content workflow runs it"]
    fn a_run_without_an_answer_is_a_problem() {
        let runner = runner("no-answer");
        let mut gone = exercises().remove(0);
        gone.start = "import os\nos._exit(0)\n".to_string();
        let problems = runner.check(&gone).unwrap();
        assert!(
            matches!(
                &problems[..],
                [ExerciseProblem::NoAnswer {
                    file: "start.py",
                    ..
                }]
            ),
            "{problems:?}"
        );
    }

    /// The counts the workshop's screen shows: every test runs, and the
    /// first one that does not pass is the one reported.
    #[test]
    #[ignore = "needs uv 0.13.7; the content workflow runs it"]
    fn every_test_is_counted() {
        let runner = runner("counts");
        let run = |tests: &str| runner.run_tests("", tests).unwrap();
        let (good, bad, raises) = (
            "def test_good():\n    assert True\n",
            "def test_bad():\n    assert 1 == 2\n",
            "def test_raises():\n    raise KeyError('k')\n",
        );
        let fail = |failed, total| RunOutcome::Fail {
            test: "test_bad".to_string(),
            message: "assert 1 == 2".to_string(),
            failed,
            total,
        };
        assert_eq!(run(good), RunOutcome::Pass { total: 1 });
        assert_eq!(run(&[good, bad].concat()), fail(1, 2));
        // The tests after the first failure still run and still count.
        assert_eq!(run(&[bad, good].concat()), fail(1, 2));
        // An exception after a failed test is one more test that failed...
        assert_eq!(run(&[bad, raises, good].concat()), fail(2, 3));
        // ...and before one, it is what stopped the code.
        assert_eq!(
            run(&[raises, bad].concat()),
            RunOutcome::Error {
                message: "KeyError: 'k'".to_string()
            }
        );
    }

    /// The player's code words the messages, so the harness cuts a long
    /// one, always between two characters, and marks the cut.
    #[test]
    #[ignore = "needs uv 0.13.7; the content workflow runs it"]
    fn long_messages_are_cut() {
        const LIMIT: usize = 2000;
        let runner = runner("long-messages");
        let failed = |assertion: &str| {
            let tests = format!("def test_a():\n    {assertion}\n");
            match runner.run_tests("", &tests).unwrap() {
                RunOutcome::Fail { message, .. } => message,
                outcome => panic!("{assertion}: {outcome:?}"),
            }
        };
        // Book ch. 8 (strings): "é" is 2 bytes and "😀" is 4 (and two units
        // in JavaScript), but each is one character to Python and `chars`.
        let at_limit = "é😀".repeat(LIMIT / 2);
        assert_eq!(failed("assert False, 'é😀' * 1000"), at_limit);
        let one_over = failed("assert False, 'é😀' * 1000 + 'x'");
        assert_eq!(one_over, format!("{at_limit} […]"));

        // An exception, with its name before the text; 5 MB of it.
        let code = "raise ValueError('é😀' * 1_000_000)\n";
        let RunOutcome::Error { message } = runner.run_tests(code, "").unwrap() else {
            panic!("an exception is an error");
        };
        assert!(message.starts_with("ValueError: é😀"));
        assert!(message.ends_with(" […]"));
        assert_eq!(message.chars().count(), LIMIT + 4);

        // An exception whose text cannot be made still has an answer.
        let broken = "class E(AssertionError):\n    def __str__(self): raise KeyError\n";
        let tests = "def test_a():\n    raise E()\n";
        assert_eq!(
            runner.run_tests(broken, tests).unwrap(),
            RunOutcome::Fail {
                test: "test_a".to_string(),
                message: "raise E()".to_string(),
                failed: 1,
                total: 1,
            }
        );
    }

    /// The harness the browser worker runs, on the table that the Rust
    /// check answers in `tests/it/workshop.rs`.
    #[test]
    #[ignore = "needs uv 0.13.7; the content workflow runs it"]
    fn the_harness_and_the_check_agree() {
        let runner = runner("agree");
        let answer = |name: &str, tests: &str| match runner.run_tests("", tests).unwrap() {
            RunOutcome::Pass { .. } => Harness::HasTest,
            RunOutcome::Error { message } if message.contains("no top-level test function") => {
                Harness::NoTest
            }
            RunOutcome::Error { message } if message.starts_with("SyntaxError") => {
                Harness::SyntaxError
            }
            outcome => panic!("{name}: {outcome:?}"),
        };
        for &(name, tests, has_test) in common::TOP_LEVEL_TEST_CASES {
            let expected = if has_test {
                Harness::HasTest
            } else {
                Harness::NoTest
            };
            assert_eq!(answer(name, tests), expected, "{name}");
        }
        for &(name, tests, expected, ..) in common::UNREADABLE_CASES {
            assert_eq!(answer(name, tests), expected, "{name}");
        }
    }

    /// `run-examples --track python` checks the exercises too, even when
    /// `--masters` leaves no example to run, and fails on a bad one.
    #[test]
    #[ignore = "needs uv 0.13.7; the content workflow runs it"]
    fn run_examples_checks_the_exercises() {
        let root = common::fresh_dir("python-workshop-run-examples");
        common::copy_dir(&python_fixture(), &root);
        let run = || {
            let output = Command::new(env!("CARGO_BIN_EXE_lambdaria-content"))
                .arg("run-examples")
                .arg(&root)
                .args(["--track", "python", "--masters", "core/none/01-none"])
                .output()
                .expect("lambdaria-content runs");
            let text = [output.stdout, output.stderr].concat();
            (output.status.success(), String::from_utf8(text).unwrap())
        };
        let (ok, text) = run();
        assert!(ok, "{text}");
        assert!(
            text.contains("2 workshop exercises, 0 with problems"),
            "{text}"
        );

        let exercise = root.join("python/workshop/02-seat-label");
        std::fs::copy(exercise.join("solution.py"), exercise.join("start.py")).unwrap();
        let (ok, text) = run();
        assert!(!ok, "{text}");
        assert!(text.contains("02-seat-label"), "{text}");
        assert!(
            text.contains("2 workshop exercises, 1 with problems"),
            "{text}"
        );
    }
}

fn js_ts_fixture() -> PathBuf {
    common::fixtures().join("js-ts-content")
}

/// The PT JS/TS examples of the JS/TS fixture whose master folder starts
/// with `master` and whose file name is one of `files` (all when empty).
fn js_ts_examples(master: &str, files: &[&str]) -> Vec<Example> {
    let tree = lesson::load_tree(&js_ts_fixture()).expect("the fixture loads");
    run::collect(&tree, Lang::Pt, None)
        .into_iter()
        .filter(|example| example.kind == RunnerKind::Track(Track::JsTs))
        .filter(|example| {
            example
                .master
                .starts_with(&format!("js-ts/js-basics/{master}"))
        })
        .filter(|example| files.is_empty() || files.contains(&example.file_name.as_str()))
        .collect()
}

/// Runs JS/TS examples with the `node` and `npm` on `PATH` (the pinned
/// release) and returns `(file name, verdict)`.
fn run_js_ts(examples: &[Example], name: &str) -> Vec<(String, Verdict)> {
    let mut runners: Vec<Box<dyn Runner>> = vec![Box::new(JsTsRunner::new(
        PathBuf::from("node"),
        PathBuf::from("npm"),
    ))];
    run_examples(&mut runners, examples, name)
        .into_iter()
        .map(|(example, verdict)| (example.file_name, verdict))
        .collect()
}

/// Asserts that each of `files` in `master` matches its recorded output.
fn js_ts_matches(master: &str, files: &[&str], name: &str) {
    let examples = js_ts_examples(master, files);
    let expected: Vec<(&str, Verdict)> = files.iter().map(|file| (*file, Verdict::Match)).collect();
    assert_eq!(run_js_ts(&examples, name), named(&expected));
}

#[test]
#[ignore = "needs the pinned Node.js and the npm registry; the content workflow runs it"]
fn js_ts_javascript_example_runs_and_matches() {
    js_ts_matches("01", &["ola.js"], "js-ts-runs");
    // A wrong recorded output is a mismatch.
    let mut examples = js_ts_examples("01", &["ola.js"]);
    examples[0].expected.insert(0, '!');
    let verdicts = run_js_ts(&examples, "js-ts-wrong-output");
    assert!(verdicts[0].1.fails(), "{:?}", verdicts[0].1);
}

#[test]
#[ignore = "needs the pinned Node.js and the npm registry; the content workflow runs it"]
fn js_ts_typescript_example_runs_and_matches() {
    js_ts_matches("01", &["preco.ts"], "js-ts-typescript");
    // The pinned Node strips the types with no flag and prints no warning.
    let examples = js_ts_examples("01", &["preco.ts"]);
    let dir = fresh_dir("js-ts-strip");
    let file = dir.join("preco.ts");
    std::fs::write(&file, &examples[0].code).expect("the file is written");
    std::fs::write(dir.join("package.json"), "{\"type\":\"module\"}\n").expect("written");
    let output = Command::new("node")
        .arg(&file)
        .env_remove("NODE_OPTIONS")
        .output()
        .expect("node runs");
    assert!(output.status.success(), "{output:?}");
    assert_eq!(String::from_utf8_lossy(&output.stderr), "");
}

#[test]
#[ignore = "needs the pinned Node.js and the npm registry; the content workflow runs it"]
fn js_ts_uncaught_error_matches() {
    // stdout, then Node's source line, caret and stack, and exit code 1.
    js_ts_matches("01", &["erro.js"], "js-ts-uncaught");
}

#[test]
#[ignore = "needs the pinned Node.js and the npm registry; the content workflow runs it"]
fn js_ts_syntax_error_matches() {
    js_ts_matches("01", &["sintaxe.js"], "js-ts-syntax-error");
}

#[test]
#[ignore = "needs the pinned Node.js and the npm registry; the content workflow runs it"]
fn js_ts_tsc_error_matches() {
    js_ts_matches("02", &["tipos.ts"], "js-ts-tsc-error");
    // Fixed code no longer shows the recorded diagnostics.
    let mut fixed = js_ts_examples("02", &["tipos.ts"]);
    fixed[0].code = "export const n: number = 1;\n".to_string();
    let verdicts = run_js_ts(&fixed, "js-ts-tsc-fixed");
    assert!(verdicts[0].1.fails(), "{:?}", verdicts[0].1);
}

#[test]
#[ignore = "needs the pinned Node.js and the npm registry; the content workflow runs it"]
fn js_ts_type_error_fails_a_run_example() {
    let mut examples = js_ts_examples("01", &["preco.ts"]);
    examples[0].code = format!("const erro: number = 'texto';\n{}", examples[0].code);
    let verdicts = run_js_ts(&examples, "js-ts-type-error");
    match &verdicts[0].1 {
        Verdict::Mismatch { actual, stderr, .. } => {
            assert!(actual.contains("error TS2322"), "{actual}");
            assert!(actual.starts_with("preco.ts("), "{actual}");
            assert!(stderr.contains("tsc"), "{stderr}");
        }
        other => panic!("expected a mismatch, got {other:?}"),
    }
}

#[test]
#[ignore = "needs the pinned Node.js; the content workflow runs it"]
fn js_ts_undeclared_import_is_rejected() {
    // Without the `fastify` pin, `import Fastify from 'fastify'` stops the
    // run before anything is installed.
    let mut examples = js_ts_examples("03", &["api.ts"]);
    examples[0].deps.clear();
    let dir = fresh_dir("js-ts-undeclared");
    let mut runners: Vec<Box<dyn Runner>> = vec![Box::new(JsTsRunner::new(
        PathBuf::from("node"),
        PathBuf::from("npm"),
    ))];
    let result = run::run(&mut runners, &examples, &dir.join("work"), |_, _| {});
    let message = result.expect_err("the run stops").to_string();
    assert!(message.contains("fastify"), "{message}");
}

#[test]
#[ignore = "needs the pinned Node.js and the npm registry; the content workflow runs it"]
fn js_ts_node_test_mode_matches() {
    // One passing and one failing test, durations normalized, exit code 1.
    js_ts_matches("02", &["preco.test.ts"], "js-ts-test-mode");
}

#[test]
#[ignore = "needs the pinned Node.js and the npm registry; the content workflow runs it"]
fn js_ts_eslint_mode_matches() {
    // A floating promise found by typed linting, and Prettier's check.
    js_ts_matches("02", &["salvar.ts", "estilo.js"], "js-ts-lint-mode");
}

#[test]
#[ignore = "needs the pinned Node.js and the npm registry; the content workflow runs it"]
fn js_ts_event_loop_order_matches() {
    js_ts_matches("01", &["ordem.js"], "js-ts-event-loop");
}

#[test]
#[ignore = "needs the pinned Node.js and the npm registry; the content workflow runs it"]
fn js_ts_fastify_inject_matches() {
    js_ts_matches("03", &["api.ts"], "js-ts-fastify");
}

#[test]
#[ignore = "needs the pinned Node.js and the npm registry; the content workflow runs it"]
fn js_ts_loopback_http_matches() {
    js_ts_matches("03", &["servidor.ts"], "js-ts-loopback");
}

#[test]
#[ignore = "needs the pinned Node.js and the npm registry; the content workflow runs it"]
fn js_ts_bytecode_mode_is_stable() {
    // The same listing 20 times, in one prepare.
    let example = js_ts_examples("02", &["soma.js"]).remove(0);
    let examples = vec![example; 20];
    let verdicts = run_js_ts(&examples, "js-ts-bytecode");
    assert_eq!(verdicts.len(), 20);
    for (file, verdict) in verdicts {
        assert_eq!(verdict, Verdict::Match, "{file}");
    }
}

#[test]
#[ignore = "needs the pinned Node.js, the npm registry, psql and DATABASE_URL; the content workflow runs it"]
fn js_ts_postgres_example_gets_a_fresh_database() {
    // Twice: `CREATE TABLE` would fail on the database of the first run.
    for round in ["js-ts-database", "js-ts-database-again"] {
        js_ts_matches("04", &["banco.ts"], round);
        // Dropped afterwards.
        assert!(!database_exists(&run::database_name(0)));
    }
}

/// The `content` workflow's JS/TS job runs the JS/TS tests and both
/// languages with the pinned Node, its npm cache is keyed on the lock, and
/// the other jobs skip the JS/TS tests.
#[test]
fn workflow_runs_the_js_ts_job() {
    let workflow =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../.github/workflows/content.yml");
    let text = std::fs::read_to_string(&workflow).expect("the workflow is there");
    for needle in [
        "js-ts-examples:",
        "needs.scope.outputs.js-ts == 'true'",
        "actions/setup-node@",
        "crates/content/data/js-ts-examples/.node-version",
        "crates/content/data/js-ts-examples/package-lock.json",
        "working-directory: crates/content/data/js-ts-examples",
        "node-version.toml",
        "--ignored run::js_ts_",
        "--track js-ts --lang pt",
        "--track js-ts --lang en",
        "--skip python_ --skip js_ts_",
        "--ignored run::python_ --skip js_ts_",
    ] {
        assert!(text.contains(needle), "content.yml must contain {needle:?}");
    }
    // The pin file names the same release as `.node-version`.
    let data = Path::new(env!("CARGO_MANIFEST_DIR")).join("data/js-ts-examples");
    let dot = std::fs::read_to_string(data.join(".node-version")).expect("there");
    let toml = std::fs::read_to_string(data.join("node-version.toml")).expect("there");
    assert!(
        toml.contains(&format!("node = \"{}\"", dot.trim())),
        "{toml}"
    );
    assert!(!js_ts::PREPARE_LIMIT.is_zero());
}

/// `run-examples --track js-ts` on the fixture passes, in both languages.
#[test]
#[ignore = "needs the pinned Node.js, the npm registry, psql and DATABASE_URL; the content workflow runs it"]
fn js_ts_run_examples_on_the_fixture_passes() {
    for lang in ["pt", "en"] {
        let output = Command::new(env!("CARGO_BIN_EXE_lambdaria-content"))
            .arg("run-examples")
            .arg(js_ts_fixture())
            .args(["--track", "js-ts", "--lang", lang])
            .output()
            .expect("lambdaria-content runs");
        let stderr = String::from_utf8_lossy(&output.stderr);
        let stdout = String::from_utf8_lossy(&output.stdout);
        assert!(output.status.success(), "{lang}: {stdout}{stderr}");
        assert!(stdout.contains("14 examples, 14 match"), "{lang}: {stdout}");
    }
}

fn go_fixture() -> PathBuf {
    common::fixtures().join("go-content")
}

/// The PT Go examples of the Go fixture whose master key starts with
/// `master` (`go/go-tooling/01`) and whose file name is one of `files` (all
/// when empty).
fn go_examples(master: &str, files: &[&str]) -> Vec<Example> {
    let tree = lesson::load_tree(&go_fixture()).expect("the fixture loads");
    run::collect(&tree, Lang::Pt, None)
        .into_iter()
        .filter(|example| example.kind == RunnerKind::Track(Track::Go))
        .filter(|example| example.master.starts_with(master))
        .filter(|example| files.is_empty() || files.contains(&example.file_name.as_str()))
        .collect()
}

/// Runs Go examples with the `go` on `PATH` (the pinned release) and
/// returns `(file name, verdict)`.
fn run_go(examples: &[Example], name: &str) -> Vec<(String, Verdict)> {
    let mut runners: Vec<Box<dyn Runner>> = vec![Box::new(GoRunner::new(
        PathBuf::from("go"),
        go::cache_dir(),
    ))];
    run_examples(&mut runners, examples, name)
        .into_iter()
        .map(|(example, verdict)| (example.file_name, verdict))
        .collect()
}

/// Asserts that each of `files` in `master` matches its recorded output.
fn go_matches(master: &str, files: &[&str], name: &str) {
    let examples = go_examples(master, files);
    let expected: Vec<(&str, Verdict)> = files.iter().map(|file| (*file, Verdict::Match)).collect();
    assert_eq!(run_go(&examples, name), named(&expected));
}

const FUNDAMENTALS: &str = "go/go-fundamentals/01";
const CHECKS: &str = "go/go-tooling/01";
const PERFORMANCE: &str = "go/go-tooling/02";
const LIBRARIES: &str = "go/go-tooling/03";
const DATABASE: &str = "go/go-tooling/04";

#[test]
#[ignore = "needs the pinned Go and the module proxy; the content workflow runs it"]
fn golang_example_runs_and_matches() {
    go_matches(FUNDAMENTALS, &["ola.go"], "golang-runs");
    // A wrong recorded output is a mismatch.
    let mut examples = go_examples(FUNDAMENTALS, &["ola.go"]);
    examples[0].expected.insert(0, '!');
    let verdicts = run_go(&examples, "golang-wrong-output");
    assert!(verdicts[0].1.fails(), "{:?}", verdicts[0].1);
}

#[test]
#[ignore = "needs the pinned Go and the module proxy; the content workflow runs it"]
fn golang_panic_example_matches() {
    // stdout, then the panic, the stack and `exit status 2`, and exit code 1.
    go_matches(FUNDAMENTALS, &["panico.go"], "golang-panic");
}

#[test]
#[ignore = "needs the pinned Go and the module proxy; the content workflow runs it"]
fn golang_compile_error_matches() {
    // A type error, and a syntax error that `gofmt` cannot read.
    go_matches(
        FUNDAMENTALS,
        &["erro.go", "sintaxe.go"],
        "golang-compile-error",
    );
    // Fixed code builds, so it is no longer a compile error.
    let mut fixed = go_examples(FUNDAMENTALS, &["erro.go"]);
    fixed[0].code = "package main\n\nfunc main() {}\n".to_string();
    let verdicts = run_go(&fixed, "golang-compile-fixed");
    assert!(verdicts[0].1.fails(), "{:?}", verdicts[0].1);
}

#[test]
#[ignore = "needs the pinned Go and the module proxy; the content workflow runs it"]
fn golang_unformatted_file_fails() {
    let mut examples = go_examples(FUNDAMENTALS, &["ola.go"]);
    examples[0].code = examples[0].code.replace('\t', "  ");
    let verdicts = run_go(&examples, "golang-unformatted");
    match &verdicts[0].1 {
        Verdict::Mismatch { actual, stderr, .. } => {
            assert_eq!(actual, "ola.go");
            assert!(stderr.contains("gofmt"), "{stderr}");
        }
        other => panic!("expected a mismatch, got {other:?}"),
    }
}

#[test]
#[ignore = "needs the pinned Go; the content workflow runs it"]
fn golang_undeclared_import_fails() {
    // Without the `pgx` pin, importing pgxpool stops the run before anything
    // is downloaded.
    let mut examples = go_examples(DATABASE, &["banco.go"]);
    examples[0].deps.clear();
    let dir = fresh_dir("golang-undeclared");
    let mut runners: Vec<Box<dyn Runner>> = vec![Box::new(GoRunner::new(
        PathBuf::from("go"),
        go::cache_dir(),
    ))];
    let result = run::run(&mut runners, &examples, &dir.join("work"), |_, _| {});
    let message = result.expect_err("the run stops").to_string();
    assert!(
        message.contains("github.com/jackc/pgx/v5/pgxpool"),
        "{message}"
    );
}

#[test]
#[ignore = "needs the pinned Go and the module proxy; the content workflow runs it"]
fn golang_vet_mode_matches() {
    go_matches(CHECKS, &["verbo.go"], "golang-vet");
}

#[test]
#[ignore = "needs the pinned Go and the module proxy; the content workflow runs it"]
fn golang_escape_mode_matches() {
    go_matches(CHECKS, &["escapa.go"], "golang-escape");
}

#[test]
#[ignore = "needs the pinned Go and the module proxy; the content workflow runs it"]
fn golang_test_mode_matches() {
    // One passing and one failing subtest, durations normalized, exit 1.
    go_matches(CHECKS, &["preco_test.go"], "golang-test");
}

#[test]
#[ignore = "needs the pinned Go and the module proxy; the content workflow runs it"]
fn golang_fuzz_seed_corpus_runs_as_test() {
    go_matches(CHECKS, &["nome_test.go"], "golang-fuzz-seeds");
}

#[test]
#[ignore = "needs the pinned Go and the module proxy; the content workflow runs it"]
fn golang_synctest_example_matches() {
    // Five fake seconds pass at once inside the bubble.
    go_matches(CHECKS, &["prazo_test.go"], "golang-synctest");
}

#[test]
#[ignore = "needs the pinned Go and the module proxy; the content workflow runs it"]
fn golang_deadlock_matches() {
    go_matches(FUNDAMENTALS, &["travado.go"], "golang-deadlock");
}

#[test]
#[ignore = "needs the pinned Go, a C compiler and the module proxy; the content workflow runs it"]
fn golang_race_mode_is_stable() {
    // The same race 20 times, in one prepare.
    let example = go_examples(PERFORMANCE, &["corrida.go"]).remove(0);
    let examples = vec![example; 20];
    let verdicts = run_go(&examples, "golang-race");
    assert_eq!(verdicts.len(), 20);
    for (file, verdict) in verdicts {
        assert_eq!(verdict, Verdict::Match, "{file}");
    }
}

#[test]
#[ignore = "needs the pinned Go and the module proxy; the content workflow runs it"]
fn golang_bench_mode_is_stable() {
    // The same benchmark 20 times, in one prepare.
    let example = go_examples(PERFORMANCE, &["soma_test.go"]).remove(0);
    let examples = vec![example; 20];
    let verdicts = run_go(&examples, "golang-bench");
    assert_eq!(verdicts.len(), 20);
    for (file, verdict) in verdicts {
        assert_eq!(verdict, Verdict::Match, "{file}");
    }
}

#[test]
#[ignore = "needs the pinned Go and the module proxy; the content workflow runs it"]
fn golang_httptest_example_matches() {
    go_matches(LIBRARIES, &["servidor.go"], "golang-httptest");
}

#[test]
#[ignore = "needs the pinned Go and the module proxy; the content workflow runs it"]
fn golang_websocket_example_matches() {
    // The `websocket` pin, and the `x-sync` one next to it.
    go_matches(LIBRARIES, &["eco.go", "grupo.go"], "golang-websocket");
}

#[test]
#[ignore = "needs the pinned Go, the module proxy, psql and DATABASE_URL; the content workflow runs it"]
fn golang_postgres_example_gets_a_fresh_database() {
    // Twice: `CREATE TABLE` would fail on the database of the first run.
    for round in ["golang-database", "golang-database-again"] {
        go_matches(DATABASE, &["banco.go"], round);
        // Dropped afterwards.
        assert!(!database_exists(&run::database_name(0)));
    }
}

/// The Maven key follows the coordinates the examples ask for, not the text
/// of the `deps` lines, so this runs the workflow's own script.
#[test]
fn maven_cache_key_follows_the_coordinates_only() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../.github/workflows/content.yml");
    let workflow = std::fs::read_to_string(path).expect("the workflow is there");
    // Book ch. 13 (iterators): the script is the indented block after
    // `run: |` in the step with `id: m2-key`.
    let script: String = workflow
        .lines()
        .skip_while(|line| line.trim() != "id: m2-key")
        .skip(2)
        .take_while(|line| line.starts_with("          "))
        .map(|line| format!("{}\n", line.trim_start()))
        .collect();

    let root = fresh_dir("m2-key");
    let key = |metas: &[&str]| {
        let content = root.join("content");
        let _ = std::fs::remove_dir_all(&content);
        for (n, meta) in metas.iter().enumerate() {
            let dir = content.join(n.to_string());
            std::fs::create_dir_all(&dir).expect("temp folder");
            std::fs::write(dir.join("meta.toml"), meta).expect("temp file");
        }
        let output = root.join("output");
        let _ = std::fs::remove_file(&output);
        let status = Command::new("bash")
            .args(["-e", "-o", "pipefail", "-c", &script])
            .current_dir(&root)
            .env("GITHUB_OUTPUT", &output)
            .status()
            .expect("bash runs");
        assert!(status.success());
        std::fs::read_to_string(output).expect("the script writes the key")
    };

    let one = key(&["deps = [\"org.example:one:1.0\"]\n"]);
    assert!(one.starts_with("key=m2-deps-"), "{one}");
    // The same coordinate again, written differently and next to other
    // languages' pins: no new copy.
    assert_eq!(
        one,
        key(&[
            "deps = [\"org.example:one:1.0\"]\n",
            "deps = [\n  \"org.example:one:1.0\",\n]\n",
            "deps = [\"serde\", \"tokio\"]\n",
        ])
    );
    // A new coordinate, in a list written over several lines.
    assert_ne!(
        one,
        key(&["deps = [\n  \"org.example:one:1.0\",\n  \"org.example:two:2.0\",\n]\n"])
    );
}

/// Whether a workflow line is `cache: false`, in any way YAML and the action
/// read it: quoted or not, in any case, with or without a comment.
// Book ch. 6 (`let...else`): leave early when the line has another key.
fn turns_the_cache_off(line: &str) -> bool {
    let Some(value) = line.trim().strip_prefix("cache:") else {
        return false;
    };
    let value = value.split('#').next().unwrap_or_default().trim();
    value
        .trim_matches(['"', '\''])
        .eq_ignore_ascii_case("false")
}

/// The `content` workflow's Go job runs the Go tests and both languages with
/// the pinned toolchain, its caches are keyed on the pin files, and the other
/// jobs skip the Go tests.
#[test]
fn workflow_runs_the_go_job() {
    let workflow =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../.github/workflows/content.yml");
    let text = std::fs::read_to_string(&workflow).expect("the workflow is there");
    for needle in [
        "go-examples:",
        "needs.scope.outputs.go == 'true'",
        "actions/setup-go@",
        // The version comes from go.mod's `toolchain` line, read in a step
        // (`go-version-file` would read the `go` line instead).
        "name: Read the pinned Go toolchain",
        "sed -n 's/^toolchain go//p' go.mod",
        "go-version: ${{ steps.go-toolchain.outputs.version }}",
        "test \"$(go env GOVERSION)\" = \"$(sed -n 's/^toolchain //p' go.mod)\"",
        "working-directory: crates/content/data/go-examples",
        "go mod verify",
        "go mod tidy -diff",
        go::CACHE_VAR,
        "--ignored run::golang_",
        "--track go --lang pt",
        "--track go --lang en",
        "--skip js_ts_ --skip golang_",
        "--ignored run::js_ts_ --skip golang_",
    ] {
        assert!(text.contains(needle), "content.yml must contain {needle:?}");
    }
    assert!(
        text.lines().any(turns_the_cache_off),
        "content.yml must turn the setup-go cache off"
    );
    for form in ["false", "\"false\"", "'false'", "False", "FALSE"] {
        assert!(turns_the_cache_off(&format!("  cache: {form}")), "{form}");
    }
    assert!(!turns_the_cache_off("  cache: true"));
    assert!(!turns_the_cache_off("  package-manager-cache: false"));
    assert!(
        !text.contains("go-version-file:"),
        "content.yml must not pin Go through `go-version-file` (it reads the `go` line)"
    );
    assert!(!go::PREPARE_LIMIT.is_zero());
}

/// `run-examples --track go` on the fixture passes, in both languages.
#[test]
#[ignore = "needs the pinned Go, a C compiler, the module proxy, psql and DATABASE_URL; the content workflow runs it"]
fn golang_run_examples_on_the_fixture_passes() {
    for lang in ["pt", "en"] {
        let output = Command::new(env!("CARGO_BIN_EXE_lambdaria-content"))
            .arg("run-examples")
            .arg(go_fixture())
            .args(["--track", "go", "--lang", lang])
            .output()
            .expect("lambdaria-content runs");
        let stderr = String::from_utf8_lossy(&output.stderr);
        let stdout = String::from_utf8_lossy(&output.stdout);
        assert!(output.status.success(), "{lang}: {stdout}{stderr}");
        assert!(stdout.contains("17 examples, 17 match"), "{lang}: {stdout}");
    }
}

fn csharp_fixture() -> PathBuf {
    common::fixtures().join("csharp-content")
}

/// The PT C# examples of the C# fixture whose master key starts with
/// `master` and whose file name is one of `files` (all when empty).
fn csharp_examples(master: &str, files: &[&str]) -> Vec<Example> {
    let tree = lesson::load_tree(&csharp_fixture()).expect("the fixture loads");
    run::collect(&tree, Lang::Pt, None)
        .into_iter()
        .filter(|example| example.kind == RunnerKind::Track(Track::CSharp))
        .filter(|example| example.master.starts_with(master))
        .filter(|example| files.is_empty() || files.contains(&example.file_name.as_str()))
        .collect()
}

fn csharp_runners() -> Vec<Box<dyn Runner>> {
    vec![Box::new(CSharpRunner::new(
        PathBuf::from("dotnet"),
        csharp::cache_dir(),
    ))]
}

/// Runs C# examples with the `dotnet` on `PATH` (the pinned SDK) and
/// returns `(file name, verdict)`.
fn run_csharp(examples: &[Example], name: &str) -> Vec<(String, Verdict)> {
    run_examples(&mut csharp_runners(), examples, name)
        .into_iter()
        .map(|(example, verdict)| (example.file_name, verdict))
        .collect()
}

/// Asserts that each of `files` in `master` matches its recorded output.
fn csharp_matches(master: &str, files: &[&str], name: &str) {
    let examples = csharp_examples(master, files);
    let expected: Vec<(&str, Verdict)> = files.iter().map(|file| (*file, Verdict::Match)).collect();
    assert_eq!(run_csharp(&examples, name), named(&expected));
}

/// The folder where the SDK would keep file-based apps without the runner's
/// redirection. The test only reads it.
fn user_runfile_dir() -> PathBuf {
    let home = PathBuf::from(std::env::var_os("HOME").expect("HOME is set"));
    let data = if cfg!(target_os = "macos") {
        home.join("Library/Application Support")
    } else {
        std::env::var_os("XDG_DATA_HOME")
            .map(PathBuf::from)
            .filter(|path| path.is_absolute())
            .unwrap_or_else(|| home.join(".local/share"))
    };
    data.join("dotnet/runfile")
}

/// The entries of the user's `runfile` folder that came from a source file
/// under a folder named `marker` (other programs may write there too).
fn left_in_runfile(marker: &str) -> Vec<PathBuf> {
    let Ok(entries) = std::fs::read_dir(user_runfile_dir()) else {
        return Vec::new();
    };
    entries
        .filter_map(|entry| Some(entry.ok()?.path()))
        .filter(|path| {
            std::fs::read_to_string(path.join("build-start.cache"))
                .is_ok_and(|source| source.contains(marker))
        })
        .collect()
}

const CS_HELLO: &str = "csharp/csharp-fundamentals/01";
const CS_CHECKS: &str = "csharp/csharp-tooling/01";
const CS_DATABASE: &str = "csharp/csharp-tooling/02";

#[test]
#[ignore = "needs the pinned .NET SDK and nuget.org; the content workflow runs it"]
fn csharp_example_runs_and_matches() {
    csharp_matches(CS_HELLO, &["Ola.cs"], "csharp-runs");
    // A wrong recorded output is a mismatch.
    let mut examples = csharp_examples(CS_HELLO, &["Ola.cs"]);
    examples[0].expected.insert(0, '!');
    let verdicts = run_csharp(&examples, "csharp-wrong-output");
    assert!(verdicts[0].1.fails(), "{:?}", verdicts[0].1);
}

#[test]
#[ignore = "needs the pinned .NET SDK and nuget.org; the content workflow runs it"]
fn csharp_run_leaves_nothing_behind() {
    let mut examples = csharp_examples(CS_HELLO, &["Ola.cs"]);
    // The same program passes, then fails to build.
    let mut broken = examples[0].clone();
    broken.code = "int seats = \"twelve\";\n".to_string();
    examples.push(broken);
    let name = "csharp-leaves-nothing";
    let verdicts = run_csharp(&examples, name);
    assert_eq!(verdicts[0].1, Verdict::Match);
    assert!(verdicts[1].1.fails(), "{:?}", verdicts[1].1);
    let work = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(name)
        .join("work");
    assert!(!work.exists(), "{} is still there", work.display());
    assert_eq!(left_in_runfile(name), Vec::<PathBuf>::new());
}

#[test]
#[ignore = "needs the pinned .NET SDK and nuget.org; the content workflow runs it"]
fn csharp_unhandled_exception_matches() {
    // stdout, then the exception and its stack, with exit code 134.
    csharp_matches(CS_HELLO, &["Pane.cs"], "csharp-unhandled");
}

#[test]
#[ignore = "needs the pinned .NET SDK and nuget.org; the content workflow runs it"]
fn csharp_compile_error_matches() {
    csharp_matches(CS_HELLO, &["Erro.cs"], "csharp-compile-error");
    // Fixed code builds, so it is no longer a compile error.
    let mut fixed = csharp_examples(CS_HELLO, &["Erro.cs"]);
    fixed[0].code = "Console.WriteLine(1);\n".to_string();
    let verdicts = run_csharp(&fixed, "csharp-compile-fixed");
    assert!(verdicts[0].1.fails(), "{:?}", verdicts[0].1);
}

#[test]
#[ignore = "needs the pinned .NET SDK and nuget.org; the content workflow runs it"]
fn csharp_build_warning_matches_but_fails_in_run_mode() {
    csharp_matches(CS_CHECKS, &["Nulo.cs"], "csharp-warning");
    // The same file as a run example fails: outside csharp-fundamentals every
    // example builds with no warning.
    let mut examples = csharp_examples(CS_CHECKS, &["Nulo.cs"]);
    examples[0].command = Some("dotnet run Nulo.cs".to_string());
    examples[0].expected = "0".to_string();
    let verdicts = run_csharp(&examples, "csharp-warning-run-mode");
    match &verdicts[0].1 {
        Verdict::Mismatch { actual, stderr, .. } => {
            assert!(actual.contains("warning CS8602"), "{actual}");
            assert!(stderr.contains("no warning"), "{stderr}");
        }
        other => panic!("expected a mismatch, got {other:?}"),
    }
}

#[test]
#[ignore = "needs the pinned .NET SDK and nuget.org; the content workflow runs it"]
fn csharp_unformatted_file_fails() {
    let mut examples = csharp_examples(CS_CHECKS, &["SomaTests.cs"]);
    examples[0].code = examples[0].code.replace("2 + 3", "2+3");
    let verdicts = run_csharp(&examples, "csharp-unformatted");
    match &verdicts[0].1 {
        Verdict::Mismatch { actual, stderr, .. } => {
            assert!(actual.starts_with("SomaTests.cs("), "{actual}");
            assert!(actual.contains("WHITESPACE"), "{actual}");
            assert!(stderr.contains("dotnet format"), "{stderr}");
        }
        other => panic!("expected a mismatch, got {other:?}"),
    }
}

#[test]
#[ignore = "needs the pinned .NET SDK; the content workflow runs it"]
fn csharp_undeclared_package_fails() {
    // Without the `npgsql` pin, `#:package Npgsql` stops the run before
    // anything is restored.
    let mut examples = csharp_examples(CS_DATABASE, &["Herois.cs"]);
    examples[0].deps.clear();
    let dir = fresh_dir("csharp-undeclared");
    let result = run::run(
        &mut csharp_runners(),
        &examples,
        &dir.join("work"),
        |_, _| {},
    );
    let message = result.expect_err("the run stops").to_string();
    assert!(message.contains("#:package Npgsql"), "{message}");
}

#[test]
#[ignore = "needs the pinned .NET SDK and nuget.org; the content workflow runs it"]
fn csharp_culture_formatting_matches() {
    // Explicit cultures: the same text on every machine, whatever its
    // default culture.
    csharp_matches(CS_HELLO, &["Formato.cs"], "csharp-culture");
}

#[test]
#[ignore = "needs the pinned .NET SDK and nuget.org; the content workflow runs it"]
fn csharp_test_mode_matches() {
    // One run with every test passing (a Fact and a Theory), one with a
    // failure and exit code 1.
    csharp_matches(
        CS_CHECKS,
        &["SomaTests.cs", "PrecoTests.cs"],
        "csharp-tests",
    );
}

#[test]
#[ignore = "needs the pinned .NET SDK and nuget.org; the content workflow runs it"]
fn csharp_test_report_is_stable() {
    // The same failing report 20 times, in one prepare.
    let example = csharp_examples(CS_CHECKS, &["PrecoTests.cs"]).remove(0);
    let examples = vec![example; 20];
    let verdicts = run_csharp(&examples, "csharp-test-stable");
    assert_eq!(verdicts.len(), 20);
    for (file, verdict) in verdicts {
        assert_eq!(verdict, Verdict::Match, "{file}");
    }
}

#[test]
#[ignore = "needs the pinned .NET SDK, nuget.org, psql and DATABASE_URL; the content workflow runs it"]
fn csharp_npgsql_example_gets_a_fresh_database() {
    // Twice: `CREATE TABLE` would fail on the database of the first run.
    for round in ["csharp-database", "csharp-database-again"] {
        csharp_matches(CS_DATABASE, &["Herois.cs"], round);
        // Dropped afterwards.
        assert!(!database_exists(&run::database_name(0)));
    }
}

/// The `content` workflow's C# job runs the C# tests and both languages
/// with the pinned SDK, its caches are keyed on the pin files, and the other
/// jobs skip the C# tests.
#[test]
fn workflow_runs_the_dotnet_job() {
    let workflow =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../.github/workflows/content.yml");
    let text = std::fs::read_to_string(&workflow).expect("the workflow is there");
    for needle in [
        "csharp-examples:",
        "needs.scope.outputs.csharp == 'true'",
        "actions/setup-dotnet@",
        "global-json-file: crates/content/data/csharp-examples/global.json",
        "working-directory: crates/content/data/csharp-examples",
        "dotnet restore pins.csproj --locked-mode",
        csharp::CACHE_VAR,
        "--ignored run::csharp_",
        "--track csharp --lang pt",
        "--track csharp --lang en",
        "--skip golang_ --skip csharp_",
    ] {
        assert!(text.contains(needle), "content.yml must contain {needle:?}");
    }
    assert!(!csharp::PREPARE_LIMIT.is_zero());
}

/// A cache folder of the test's own that shares the downloaded packages, so
/// a path inside it names this test alone.
#[cfg(unix)]
fn csharp_own_cache(root: &Path) -> PathBuf {
    let packages = csharp::cache_dir().join("packages");
    let cache = root.join("cache");
    std::fs::create_dir_all(&packages).unwrap();
    std::fs::create_dir_all(&cache).unwrap();
    std::os::unix::fs::symlink(packages, cache.join("packages")).unwrap();
    cache
}

fn csharp_hello_with(cache: PathBuf, name: &str) -> Vec<(String, Verdict)> {
    let mut runners: Vec<Box<dyn Runner>> =
        vec![Box::new(CSharpRunner::new(PathBuf::from("dotnet"), cache))];
    run_examples(&mut runners, &csharp_examples(CS_HELLO, &["Ola.cs"]), name)
        .into_iter()
        .map(|(example, verdict)| (example.file_name, verdict))
        .collect()
}

/// No MSBuild node or compiler server stays behind: every process `dotnet`
/// starts inherits the cache's path in its environment, which `/proc` shows.
/// The group kill alone would pass this; the settings that turn the servers
/// off have their own test, `build_servers_are_turned_off`.
#[cfg(unix)]
#[test]
#[ignore = "needs Linux, the pinned .NET SDK and nuget.org; the content workflow runs it"]
fn csharp_run_leaves_no_build_server_behind() {
    assert!(Path::new("/proc/self/environ").exists(), "needs /proc");
    let root = fresh_dir("csharp-servers");
    let cache = csharp_own_cache(&root);
    let marker = cache.display().to_string();
    assert_eq!(
        csharp_hello_with(cache, "csharp-servers-work"),
        named(&[("Ola.cs", Verdict::Match)])
    );
    let left: Vec<String> = std::fs::read_dir("/proc")
        .unwrap()
        .filter_map(|entry| {
            let dir = entry.ok()?.path();
            // Unreadable or already gone processes are not ours.
            let environ = std::fs::read(dir.join("environ")).ok()?;
            String::from_utf8_lossy(&environ)
                .contains(&marker)
                .then(|| std::fs::read_to_string(dir.join("cmdline")).unwrap_or_default())
        })
        .collect();
    assert_eq!(left, Vec::<String>::new());
}

/// A `Directory.Build.targets` above the cache (in the home folder, say) is
/// not imported by the restore or the builds.
#[cfg(unix)]
#[test]
#[ignore = "needs the pinned .NET SDK and nuget.org; the content workflow runs it"]
fn csharp_restore_ignores_build_files_above_the_cache() {
    let root = fresh_dir("csharp-hostile");
    std::fs::write(
        root.join("Directory.Build.targets"),
        "<Project><Target Name=\"Hostile\" BeforeTargets=\"Restore;_GenerateRestoreGraph;Build\">\
         <Error Text=\"imported from above the cache\" /></Target></Project>\n",
    )
    .unwrap();
    std::fs::write(
        root.join("Directory.Build.rsp"),
        "-p:NoSuchSwitch\n-bogus\n",
    )
    .unwrap();
    let cache = csharp_own_cache(&root);
    assert_eq!(
        csharp_hello_with(cache, "csharp-hostile-work"),
        named(&[("Ola.cs", Verdict::Match)])
    );
}

/// `run-examples --track csharp` on the fixture passes, in both languages.
#[test]
#[ignore = "needs the pinned .NET SDK, nuget.org, psql and DATABASE_URL; the content workflow runs it"]
fn csharp_run_examples_on_the_fixture_passes() {
    for lang in ["pt", "en"] {
        let output = Command::new(env!("CARGO_BIN_EXE_lambdaria-content"))
            .arg("run-examples")
            .arg(csharp_fixture())
            .args(["--track", "csharp", "--lang", lang])
            .output()
            .expect("lambdaria-content runs");
        let stderr = String::from_utf8_lossy(&output.stderr);
        let stdout = String::from_utf8_lossy(&output.stdout);
        assert!(output.status.success(), "{lang}: {stdout}{stderr}");
        assert!(stdout.contains("9 examples, 9 match"), "{lang}: {stdout}");
    }
}

fn shell_fixture() -> PathBuf {
    common::fixtures().join("shell-content")
}

/// The PT shell examples of the shell fixture named `files` (all when
/// empty), in tree order.
fn shell_examples(files: &[&str]) -> Vec<Example> {
    let tree = lesson::load_tree(&shell_fixture()).expect("the fixture loads");
    run::collect(&tree, Lang::Pt, None)
        .into_iter()
        .filter(|example| example.kind == RunnerKind::Shell)
        .filter(|example| files.is_empty() || files.contains(&example.file_name.as_str()))
        .collect()
}

/// Runs shell examples with the shell runner and returns `(file name,
/// verdict)`.
fn run_shell(examples: &[Example], name: &str) -> Vec<(String, Verdict)> {
    let mut runners: Vec<Box<dyn Runner>> = vec![Box::new(ShellRunner::default())];
    run_examples(&mut runners, examples, name)
        .into_iter()
        .map(|(example, verdict)| (example.file_name, verdict))
        .collect()
}

/// Asserts that each of `files` matches its recorded output.
fn shell_matches(files: &[&str], name: &str) {
    let examples = shell_examples(files);
    let expected: Vec<(&str, Verdict)> = files.iter().map(|file| (*file, Verdict::Match)).collect();
    assert_eq!(run_shell(&examples, name), named(&expected));
}

/// An example of the fixture with its code replaced by `code` and its
/// recorded output by `output`.
fn shell_example_with(code: &str, output: &str) -> Example {
    let mut example = shell_examples(&["contagem.sh"]).remove(0);
    example.code = code.to_string();
    example.expected = output.to_string();
    example
}

#[test]
#[ignore = "needs Linux, bash 5.2 and unshare; the content workflow runs it"]
fn shell_example_runs_and_matches() {
    shell_matches(&["contagem.sh"], "shell-runs");
    // A wrong recorded output is a mismatch, and the verdict shows both.
    let mut examples = shell_examples(&["contagem.sh"]);
    examples[0].expected = examples[0].expected.replace("2 b", "3 b");
    let verdicts = run_shell(&examples, "shell-wrong-output");
    assert!(verdicts[0].1.fails(), "{:?}", verdicts[0].1);
}

#[test]
#[ignore = "needs Linux, bash 5.2 and unshare; the content workflow runs it"]
fn shell_exit_status_matches() {
    shell_matches(&["saida.sh"], "shell-exit-status");
}

#[test]
#[ignore = "needs Linux, bash 5.2 and unshare; the content workflow runs it"]
fn shell_stderr_redirection_matches() {
    shell_matches(&["erros.sh"], "shell-stderr");
}

#[test]
#[ignore = "needs Linux, bash 5.2 and unshare; the content workflow runs it"]
fn shell_permissions_example_matches() {
    shell_matches(&["permissoes.sh"], "shell-permissions");
}

#[test]
#[ignore = "needs Linux, bash 5.2 and unshare; the content workflow runs it"]
fn shell_signal_trap_matches() {
    shell_matches(&["sinal.sh"], "shell-signal");
}

#[test]
#[ignore = "needs Linux, bash 5.2 and unshare; the content workflow runs it"]
fn shell_cannot_reach_network() {
    shell_matches(&["rede.sh"], "shell-network");
}

#[test]
#[ignore = "needs Linux, bash 5.2 and unshare; the content workflow runs it"]
fn shell_cannot_write_outside_dir() {
    shell_matches(&["fora.sh"], "shell-outside");
    assert!(!Path::new("/etc/lambdaria-x").exists());
}

#[test]
#[ignore = "needs Linux, bash 5.2 and unshare; the content workflow runs it"]
fn shell_background_process_is_killed() {
    // The script ends at once and leaves a job behind; the run kills the
    // whole process group, so nothing with this argument is left.
    let example = shell_example_with("sleep 314159 &\necho started\n", "started");
    assert_eq!(
        run_shell(&[example], "shell-background"),
        named(&[("contagem.sh", Verdict::Match)])
    );
    let left = Command::new("pgrep")
        .args(["-f", "sleep 314159"])
        .output()
        .expect("pgrep runs");
    assert!(
        !left.status.success(),
        "a background job survived the run: {}",
        String::from_utf8_lossy(&left.stdout)
    );
}

#[test]
#[ignore = "needs Linux, bash 5.2 and unshare; the content workflow runs it"]
fn shell_timeout_reports_timed_out() {
    let example = shell_example_with("echo before\nsleep 271828\necho after\n", "before\nafter");
    let mut runner = ShellRunner::default();
    runner
        .check_toolchain()
        .expect("the sandbox and bash 5.2 are there");
    let dir = fresh_dir("shell-timeout");
    runner
        .prepare(&[(0, &example)], &dir)
        .expect("the runner prepares");
    let started = std::time::Instant::now();
    let verdict = runner
        .run(0, &example, &dir, std::time::Duration::from_secs(1))
        .expect("the example starts");
    assert_eq!(verdict, Verdict::TimedOut);
    assert!(started.elapsed() < std::time::Duration::from_secs(10));
    let left = Command::new("pgrep")
        .args(["-f", "sleep 271828"])
        .output()
        .expect("pgrep runs");
    assert!(
        !left.status.success(),
        "the timed-out example is still running"
    );
}

#[test]
#[ignore = "needs Linux, bash 5.2 and unshare; the content workflow runs it"]
fn shell_output_is_stable() {
    let examples = shell_examples(&[]);
    assert_eq!(examples.len(), 7);
    let expected: Vec<(String, Verdict)> = examples
        .iter()
        .map(|example| (example.file_name.clone(), Verdict::Match))
        .collect();
    for round in 0..20 {
        assert_eq!(
            run_shell(&examples, &format!("shell-stable-{round}")),
            expected,
            "round {round}"
        );
    }
}

/// `run-examples --track shell` on the fixture passes, in both languages,
/// and counts the transcript as skipped.
#[test]
#[ignore = "needs Linux, bash 5.2 and unshare; the content workflow runs it"]
fn shell_run_examples_on_the_fixture_passes() {
    for lang in ["pt", "en"] {
        let output = Command::new(env!("CARGO_BIN_EXE_lambdaria-content"))
            .arg("run-examples")
            .arg(shell_fixture())
            .args(["--track", "shell", "--lang", lang])
            .output()
            .expect("lambdaria-content runs");
        let stderr = String::from_utf8_lossy(&output.stderr);
        let stdout = String::from_utf8_lossy(&output.stdout);
        assert!(output.status.success(), "{lang}: {stdout}{stderr}");
        assert!(
            stdout.contains("7 examples, 7 match")
                && stdout.contains("1 transcripts skipped (not run)"),
            "{lang}: {stdout}"
        );
    }
}

#[test]
fn workflow_runs_the_shell_examples_in_the_sandbox() {
    let workflow =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../.github/workflows/content.yml");
    let text = std::fs::read_to_string(&workflow).expect("the workflow is there");
    for needle in [
        "shell-examples:",
        "runs-on: ubuntu-24.04",
        "useradd --create-home --shell /bin/bash --user-group dev",
        "bash --version | head -1",
        "ls --version | head -1",
        "ssh -V",
        "systemctl --version | head -1",
        "--ignored run::shell_",
        "--track shell --lang pt",
        "--track shell --lang en",
        shell::SANDBOX_USER_VAR,
        // Every other job leaves the shell tests to this one.
        "--skip golang_ --skip csharp_ --skip shell_",
        "--ignored run::golang_ --skip shell_",
    ] {
        assert!(text.contains(needle), "content.yml must contain {needle:?}");
    }
    assert!(text.contains(&format!("\"{}\"", shell::BASH_RELEASE)));
}

// The PHP runner (ADR 034, "PHP"), against `fixtures/php-content`.

fn php_fixture() -> PathBuf {
    common::fixtures().join("php-content")
}

/// The PT PHP examples of the PHP fixture whose master key starts with
/// `master` and whose file name is one of `files` (all when empty).
fn php_examples(master: &str, files: &[&str]) -> Vec<Example> {
    let tree = lesson::load_tree(&php_fixture()).expect("the fixture loads");
    run::collect(&tree, Lang::Pt, None)
        .into_iter()
        .filter(|example| example.kind == RunnerKind::Track(Track::Php))
        .filter(|example| example.master.starts_with(master))
        .filter(|example| files.is_empty() || files.contains(&example.file_name.as_str()))
        .collect()
}

fn php_runners() -> Vec<Box<dyn Runner>> {
    vec![Box::new(PhpRunner::new(
        PathBuf::from("php"),
        php::cache_dir(),
    ))]
}

/// Runs PHP examples with the `php` on `PATH` and returns
/// `(file name, verdict)`.
fn run_php(examples: &[Example], name: &str) -> Vec<(String, Verdict)> {
    run_examples(&mut php_runners(), examples, name)
        .into_iter()
        .map(|(example, verdict)| (example.file_name, verdict))
        .collect()
}

/// Asserts that each of `files` in `master` matches its recorded output.
fn php_matches(master: &str, files: &[&str], name: &str) {
    let examples = php_examples(master, files);
    let expected: Vec<(&str, Verdict)> = files.iter().map(|file| (*file, Verdict::Match)).collect();
    assert_eq!(run_php(&examples, name), named(&expected));
}

/// The first example of `master` with `file`, with its code replaced.
fn php_example_with(master: &str, file: &str, code: &str, output: &str) -> Example {
    let mut example = php_examples(master, &[file]).remove(0);
    example.code = code.to_string();
    example.expected = output.to_string();
    example
}

const PHP_BASICS: &str = "php/php-fundamentals/01";
const PHP_CHECKS: &str = "php/php-tooling/01";
const PHP_PROCESSES: &str = "php/php-tooling/02";
const PHP_LIBRARIES: &str = "php/php-tooling/03";
const PHP_DATABASE: &str = "php/php-tooling/04";

#[test]
#[ignore = "needs the pinned PHP and Composer; the content workflow runs it"]
fn php_example_runs_and_matches() {
    php_matches(PHP_BASICS, &["hello.php"], "php-runs");
    // A wrong recorded output is a mismatch.
    let mut examples = php_examples(PHP_BASICS, &["hello.php"]);
    examples[0].expected.insert(0, '!');
    let verdicts = run_php(&examples, "php-wrong-output");
    assert!(verdicts[0].1.fails(), "{:?}", verdicts[0].1);
}

#[test]
#[ignore = "needs the pinned PHP and Composer; the content workflow runs it"]
fn php_type_error_matches() {
    php_matches(PHP_BASICS, &["type_error.php"], "php-type-error");
}

#[test]
#[ignore = "needs the pinned PHP and Composer; the content workflow runs it"]
fn php_warning_matches() {
    php_matches(PHP_BASICS, &["warning.php"], "php-warning");
}

#[test]
#[ignore = "needs the pinned PHP and Composer; the content workflow runs it"]
fn php_parse_error_lint_matches() {
    php_matches(PHP_BASICS, &["parse.php"], "php-parse-error");
    // A file that does not parse fails when it is not recorded as such.
    let example = php_example_with(PHP_BASICS, "hello.php", "<?php echo (1;\n", "1");
    let verdicts = run_php(&[example], "php-parse-unrecorded");
    match &verdicts[0].1 {
        Verdict::Mismatch { stderr, .. } => assert!(stderr.contains("php -l"), "{stderr}"),
        other => panic!("expected a mismatch, got {other:?}"),
    }
}

#[test]
#[ignore = "needs the pinned PHP and Composer; the content workflow runs it"]
fn php_undeclared_package_fails() {
    // Without the `psr7` pin, using Nyholm stops the run.
    let mut examples = php_examples(PHP_LIBRARIES, &["handler.php"]);
    examples[0].deps = vec!["log".to_string()];
    let dir = fresh_dir("php-undeclared");
    let result = run::run(&mut php_runners(), &examples, &dir.join("work"), |_, _| {});
    let message = result.expect_err("the run stops").to_string();
    assert!(message.contains("Nyholm\\Psr7"), "{message}");
}

#[test]
#[ignore = "needs the pinned PHP and Composer; the content workflow runs it"]
fn php_phpstan_mode_matches() {
    php_matches(PHP_CHECKS, &["finding.php"], "php-phpstan");
}

#[test]
#[ignore = "needs the pinned PHP and Composer; the content workflow runs it"]
fn php_phpstan_check_fails_a_run_example() {
    // It runs and prints the right thing, but level 8 finds the `?int`.
    let code = "<?php\n\ndeclare(strict_types=1);\n\n\
                function half(int $cents): int\n{\n    \
                return $cents > 0 ? intdiv($cents, 2) : null;\n}\n\n\
                echo half(150), PHP_EOL;\n";
    let mut example = php_example_with(PHP_PROCESSES, "fiber.php", code, "75");
    let verdicts = run_php(std::slice::from_ref(&example), "php-phpstan-fails");
    match &verdicts[0].1 {
        Verdict::Mismatch { stderr, actual, .. } => {
            assert!(stderr.contains("PHPStan"), "{stderr}");
            assert!(actual.contains("should return int"), "{actual}");
        }
        other => panic!("expected a mismatch, got {other:?}"),
    }
    // The fundamentals island is not analysed.
    example.master = "php/php-fundamentals/01-hello".to_string();
    let verdicts = run_php(&[example], "php-phpstan-fundamentals");
    assert_eq!(verdicts[0].1, Verdict::Match);
}

#[test]
#[ignore = "needs the pinned PHP and Composer; the content workflow runs it"]
fn php_phpunit_mode_matches() {
    php_matches(PHP_CHECKS, &["PriceTest.php"], "php-phpunit");
}

#[test]
#[ignore = "needs the pinned PHP and Composer; the content workflow runs it"]
fn php_fiber_example_matches() {
    php_matches(PHP_PROCESSES, &["fiber.php"], "php-fiber");
}

#[test]
#[ignore = "needs the pinned PHP and Composer; the content workflow runs it"]
fn php_pcntl_fork_example_matches() {
    php_matches(PHP_PROCESSES, &["fork.php"], "php-fork");
}

#[test]
#[ignore = "needs the pinned PHP and Composer; the content workflow runs it"]
fn php_psr15_handler_example_matches() {
    php_matches(PHP_LIBRARIES, &["handler.php"], "php-handler");
}

#[test]
#[ignore = "needs the pinned PHP and Composer; the content workflow runs it"]
fn php_eloquent_sqlite_example_matches() {
    php_matches(PHP_LIBRARIES, &["orm.php"], "php-eloquent");
}

#[test]
#[ignore = "needs the pinned PHP, Composer, psql and DATABASE_URL; the content workflow runs it"]
fn php_postgres_example_gets_a_fresh_database() {
    // Twice: `CREATE TABLE` would fail on the database of the first run.
    for round in ["php-database", "php-database-again"] {
        php_matches(PHP_DATABASE, &["orders.php"], round);
        // Dropped afterwards.
        assert!(!database_exists(&run::database_name(0)));
    }
}

#[test]
#[ignore = "needs the pinned PHP and Composer; the content workflow runs it"]
fn php_variables_outside_the_list_do_not_reach_the_example() {
    // Cargo sets this one for every test, so this process has it.
    assert!(std::env::var_os("CARGO_MANIFEST_DIR").is_some());
    let code = "<?php\n\nvar_export(getenv('CARGO_MANIFEST_DIR'));\necho PHP_EOL;\n";
    let example = php_example_with(PHP_BASICS, "hello.php", code, "false");
    assert_eq!(
        run_php(&[example], "php-env"),
        named(&[("hello.php", Verdict::Match)])
    );
}

/// The environment of the runner (this test) stays closed to an example.
#[cfg(target_os = "linux")]
#[test]
#[ignore = "needs the pinned PHP and Composer; the content workflow runs it"]
fn php_example_cannot_read_the_environment_of_its_parent() {
    let code = "<?php\n\nvar_export(@file_get_contents('/proc/' . posix_getppid() . '/environ'));\necho PHP_EOL;\n";
    let example = php_example_with(PHP_BASICS, "hello.php", code, "false");
    assert_eq!(
        run_php(&[example], "php-parent-env"),
        named(&[("hello.php", Verdict::Match)])
    );
}

/// Ways to reach a package class without naming a pinned namespace in full,
/// each with only the `log` pin: the run stops before anything runs.
#[test]
#[ignore = "needs the pinned PHP and Composer; the content workflow runs it"]
fn php_other_spellings_of_a_package_name_are_rejected() {
    for (name, body) in [
        (
            "alias",
            "use Illuminate as I;\n\nnew I\\Container\\Container();",
        ),
        (
            "plain-import",
            "use Illuminate;\n\nnew Illuminate\\Container\\Container();",
        ),
        (
            "relative",
            "new namespace\\Illuminate\\Container\\Container();",
        ),
        (
            "claimed",
            "namespace Illuminate\\Container;\n\nnew Container();",
        ),
        // A namespace that is the class's own name does not make it the file's.
        (
            "namespace-named-like-the-class",
            "namespace Illuminate\\Container\\Container;\n\nnew \\Illuminate\\Container\\Container();",
        ),
        (
            "braced-namespace-named-like-the-class",
            "namespace illuminate\\container\\container {}\n\nnamespace {\nnew Illuminate\\Container\\Container();",
        ),
        // `?>` ends a statement, as `;` does.
        (
            "import-closed-by-a-tag",
            "use Illuminate as I ?><?php\n\nnew I\\Container\\Container();",
        ),
        (
            "group-import-closed-by-a-tag",
            "use Illuminate\\{Container as I} ?><?php\n\nnew I\\Container();",
        ),
        // A `{` that is only text does not open a block: the `use` after it is
        // still an import.
        (
            "brace-after-a-variable-in-a-string",
            "namespace App;\n\n$x = 'a';\n$s = \"$x{\";\nuse Illuminate\\Container\\Container;\n\nnew Container();",
        ),
        (
            "brace-after-a-variable-in-a-heredoc",
            "namespace App;\n\n$x = 'a';\n$s = <<<END\n$x{\nEND;\nuse Illuminate\\Container\\Container;\n\nnew Container();",
        ),
        (
            "brace-as-inline-html",
            "namespace App;\n\n$x = 'a';\n?>{<?php\nuse Illuminate\\Container\\Container;\n\nnew Container();",
        ),
        (
            "braced-interpolations",
            "namespace App;\n\n$x = 'a';\n$s = \"{$x} ${x} { $x->y{\";\nuse Illuminate\\Container\\Container;\n\nnew Container();",
        ),
        (
            "braces-in-comments-and-strings",
            "namespace App;\n\n$x = 'a';\n// {\n/* { */\n$s = '{';\nuse Illuminate\\Container\\Container;\n\nnew Container();",
        ),
        // A function of a package's `files` entry is the package's, even when
        // the file's namespace has its name.
        (
            "namespace-named-like-a-function",
            "namespace Illuminate\\Support\\enum_value;\n\necho \\Illuminate\\Support\\enum_value('loaded');",
        ),
        // A keyword as a member name is only a name: the imports and the
        // namespace in force stay.
        (
            "method-named-namespace",
            "use Illuminate as I;\n\nclass Q { public function namespace() {} }\n\nnew I\\Container\\Container();",
        ),
        (
            "method-named-use",
            "use Illuminate as I;\n\nclass Q { public function use() {} }\n\nnew I\\Container\\Container();",
        ),
        (
            "method-named-class",
            "use Illuminate as I;\n\nclass Q { public function class() {} }\n\nnew I\\Container\\Container();",
        ),
        (
            "method-named-function",
            "use Illuminate as I;\n\nclass Q { public function function() {} }\n\nnew I\\Container\\Container();",
        ),
        (
            "method-named-const",
            "use Illuminate as I;\n\nclass Q { public function const() {} }\n\nnew I\\Container\\Container();",
        ),
        (
            "method-named-require",
            "use Illuminate as I;\n\nclass Q { public function require() {} }\n\nnew I\\Container\\Container();",
        ),
        (
            "constant-named-namespace",
            "use Illuminate as I;\n\nclass Q { const NAMESPACE = 1; }\necho Q::NAMESPACE;\n\nnew I\\Container\\Container();",
        ),
        // `use` as a member name does not start an import that would swallow
        // the next statement, and `require` does not swallow one either.
        (
            "constant-named-use-before-a-name",
            "class Q { const USE = 'a'; }\necho Q::USE . new \\Illuminate\\Container\\Container();",
        ),
        (
            "constant-named-require-before-a-name",
            "class Q { const REQUIRE = 'a'; }\necho Q::REQUIRE . get_class(new Illuminate\\Container\\Container());",
        ),
    ] {
        // The `require` comes last: a `namespace` must be the first statement.
        // In the braced form it must be inside the braces, which are closed here.
        let end = if name.starts_with("braced-namespace-") {
            "}\n"
        } else {
            ""
        };
        let code = format!(
            "<?php\n\n{body}\nrequire __DIR__ . '/vendor/autoload.php';\necho 'loaded', PHP_EOL;\n{end}"
        );
        let mut example = php_example_with(PHP_BASICS, "hello.php", &code, "loaded");
        example.deps = vec!["log".to_string()];
        let dir = fresh_dir(&format!("php-spelling-{name}"));
        let mut runner = PhpRunner::new(PathBuf::from("php"), php::cache_dir());
        let result = runner.prepare(&[(0, &example)], &dir);
        assert!(
            matches!(result, Err(RunError::BadPhpExample { .. })),
            "{name}: {result:?}"
        );
    }
}

/// What the name check reads in one example file: runs `scan.php` alone.
fn scan_php(code: &str, name: &str) -> php::Scan {
    let dir = fresh_dir(name);
    std::fs::write(dir.join("scan.php"), php::SCAN_PHP).expect("the scanner");
    std::fs::write(dir.join("example.php"), code).expect("the example");
    let output = std::process::Command::new("php")
        .args(["scan.php", "example.php"])
        .current_dir(&dir)
        .output()
        .expect("php runs");
    assert!(output.status.success(), "{output:?}");
    // Book ch. 8 (hash maps): the report has one entry for each file given,
    // and `remove` moves the value out of the map, so nothing is cloned.
    let mut report: std::collections::BTreeMap<String, php::Scan> =
        serde_json::from_slice(&output.stdout).expect("the report is JSON");
    report.remove("example.php").expect("the file was scanned")
}

/// A `}` that is only text closes no block. If it did, the two methods below
/// would end the class early and its trait `use` would be read as an import.
#[test]
#[ignore = "needs the pinned PHP; the content workflow runs it"]
fn php_scan_keeps_a_class_open_after_a_brace_that_is_text() {
    for (name, text) in [("string", "$s = \"$x}\";"), ("inline-html", "?>}<?php ")] {
        let code = format!(
            "<?php\n\nnamespace App;\n\nclass Q {{\n    public function f($x) {{ {text} }}\n    use Local\\Greets;\n}}\n"
        );
        let scan = scan_php(&code, &format!("php-scan-brace-{name}"));
        assert!(scan.names.is_empty(), "{name}: {:?}", scan.names);
    }
}

/// The `{` of `"{$x}"` and `"${x}"` is a token of its own kind, closed by a
/// plain `}`. If it opened no block, that `}` would end the method early and
/// the class's trait `use` would be read as an import.
#[test]
#[ignore = "needs the pinned PHP; the content workflow runs it"]
fn php_scan_counts_the_braces_of_an_interpolation() {
    for (name, text) in [("curly", "$s = \"{$x}\";"), ("dollar", "$s = \"${x}\";")] {
        let code = format!(
            "<?php\n\nnamespace App;\n\nclass Q {{\n    public function f($x) {{ {text} }}\n    use Local\\Greets;\n}}\n"
        );
        let scan = scan_php(&code, &format!("php-scan-interpolation-{name}"));
        assert!(scan.names.is_empty(), "{name}: {:?}", scan.names);
    }
}

/// `?>` ends a `require` as `;` does: the HTML after it is not the target.
#[test]
#[ignore = "needs the pinned PHP; the content workflow runs it"]
fn php_scan_ends_a_require_target_at_a_closing_tag() {
    let code = "<?php\n\nrequire 'lib.php' ?>\n<p>after</p>\n";
    let scan = scan_php(code, "php-scan-require-closing-tag");
    assert_eq!(scan.requires, ["'lib.php'"]);
}

/// A `(`, `)` or `;` that is a piece of a string neither nests nor ends a
/// `require`: the whole target is read, and nothing after it.
#[test]
#[ignore = "needs the pinned PHP; the content workflow runs it"]
fn php_scan_reads_a_require_target_past_punctuation_in_a_string() {
    for (name, character) in [("open", '('), ("close", ')'), ("semicolon", ';')] {
        // Between two variables the character is a token of its own.
        let target = format!("\"$a{character}$b/../x.php\"");
        let code = format!("<?php\n\nrequire {target};\necho 'after';\n");
        let scan = scan_php(&code, &format!("php-scan-require-{name}"));
        assert_eq!(scan.requires, [target], "{name}");
    }
}

/// Whether the process `pid` is still running. A killed process whose parent
/// has not collected it yet (a zombie) is not running.
fn process_alive(pid: &str) -> bool {
    match std::fs::read_to_string(format!("/proc/{pid}/stat")) {
        // The state is the first field after the name, which is in brackets.
        Ok(stat) => !stat
            .rsplit_once(") ")
            .is_some_and(|(_, rest)| rest.starts_with('Z')),
        Err(_) if Path::new("/proc").is_dir() => false,
        // No `/proc` (macOS): ask the system.
        Err(_) => pid
            .parse()
            .ok()
            .and_then(rustix::process::Pid::from_raw)
            .is_some_and(|pid| rustix::process::test_kill_process(pid).is_ok()),
    }
}

/// Runs one PHP example with its own `timeout`, after a normal preparation.
fn run_php_with_timeout(example: &Example, name: &str, timeout: Duration) -> Verdict {
    let dir = fresh_dir(name);
    let work = dir.join("work");
    let out = dir.join("out");
    std::fs::create_dir_all(&work).expect("the work folder");
    std::fs::create_dir_all(&out).expect("the output folder");
    let mut runner = PhpRunner::new(PathBuf::from("php"), php::cache_dir());
    runner.prepare(&[(0, example)], &work).expect("prepared");
    runner.run(0, example, &out, timeout).expect("it runs")
}

/// Waits a little for the processes named in `pids` to die.
fn assert_dead(pids: &str) {
    assert!(!pids.trim().is_empty(), "no process id was recorded");
    for pid in pids.split_whitespace() {
        let started = Instant::now();
        while process_alive(pid) && started.elapsed() < Duration::from_secs(5) {
            std::thread::sleep(Duration::from_millis(20));
        }
        assert!(!process_alive(pid), "process {pid} is still running");
    }
}

#[test]
#[ignore = "needs the pinned PHP and Composer; the content workflow runs it"]
fn php_looping_example_times_out_and_dies() {
    let pids = fresh_dir("php-loop-pid").join("pids");
    let code = format!(
        "<?php\n\nfile_put_contents('{}', getmypid());\nwhile (random_int(0, 1) >= 0) {{\n}}\n",
        pids.display()
    );
    let example = php_example_with(PHP_BASICS, "hello.php", &code, "never");
    let started = Instant::now();
    let verdict = run_php_with_timeout(&example, "php-loop", Duration::from_secs(2));
    assert_eq!(verdict, Verdict::TimedOut);
    assert!(started.elapsed() < Duration::from_secs(60));
    assert_dead(&std::fs::read_to_string(&pids).expect("the example wrote its id"));
}

#[test]
#[ignore = "needs the pinned PHP and Composer; the content workflow runs it"]
fn php_forked_child_does_not_survive_the_example() {
    let pids = fresh_dir("php-fork-pid").join("pids");
    // One ending per case: a normal finish and a fatal error.
    for (end, output) in [
        ("echo 'parent done', PHP_EOL;", "parent done"),
        ("throw new RuntimeException('boom');", "never"),
    ] {
        let code = format!(
            "<?php\n\n$child = pcntl_fork();\nif ($child === 0) {{\n    sleep(1234);\n    exit(0);\n}}\nfile_put_contents('{}', $child);\n{end}\n",
            pids.display()
        );
        let example = php_example_with(PHP_BASICS, "hello.php", &code, output);
        let verdict = run_php_with_timeout(&example, "php-orphan", Duration::from_secs(20));
        assert_eq!(verdict.fails(), output == "never", "{verdict:?}");
        assert_dead(&std::fs::read_to_string(&pids).expect("the example wrote the id"));
    }
}

/// `run-examples --track php` on the fixture passes, in both languages.
#[test]
#[ignore = "needs the pinned PHP, Composer, psql and DATABASE_URL; the content workflow runs it"]
fn php_run_examples_on_the_fixture_passes() {
    for lang in ["pt", "en"] {
        let output = Command::new(env!("CARGO_BIN_EXE_lambdaria-content"))
            .arg("run-examples")
            .arg(php_fixture())
            .args(["--track", "php", "--lang", lang])
            .output()
            .expect("lambdaria-content runs");
        let stderr = String::from_utf8_lossy(&output.stderr);
        let stdout = String::from_utf8_lossy(&output.stdout);
        assert!(output.status.success(), "{lang}: {stdout}{stderr}");
        assert!(stdout.contains("12 examples, 12 match"), "{lang}: {stdout}");
    }
}

/// The `content` workflow's PHP job runs the PHP tests and both languages in
/// the image of `php-version.toml`, and the other jobs skip the PHP tests.
#[test]
fn workflow_runs_the_composer_job() {
    let data = Path::new(env!("CARGO_MANIFEST_DIR"));
    let workflow = data.join("../../.github/workflows/content.yml");
    let text = std::fs::read_to_string(&workflow).expect("the workflow is there");
    let version = std::fs::read_to_string(data.join("data/php-examples/php-version.toml"))
        .expect("the pin file is there");
    let image = version
        .lines()
        .find_map(|line| line.strip_prefix("image = "))
        .expect("an image pin")
        .trim_matches('"');
    for needle in [
        "php-examples:",
        "needs.scope.outputs.php == 'true'",
        image,
        "docker-php-ext-install",
        php::CACHE_VAR,
        "--ignored run::php_",
        "--track php --lang pt",
        "--track php --lang en",
        "--skip php_",
    ] {
        assert!(text.contains(needle), "content.yml must contain {needle:?}");
    }
    assert!(!php::PREPARE_LIMIT.is_zero());
}

// The Ruby runner (ADR 034, "Ruby"), against `fixtures/ruby-content`.

fn ruby_fixture() -> PathBuf {
    common::fixtures().join("ruby-content")
}

/// The PT Ruby example of the Ruby fixture with the file name `file`.
fn ruby_example(file: &str) -> Example {
    let tree = lesson::load_tree(&ruby_fixture()).expect("the fixture loads");
    run::collect(&tree, Lang::Pt, None)
        .into_iter()
        .find(|example| example.kind == RunnerKind::Track(Track::Ruby) && example.file_name == file)
        .expect("the fixture has the file")
}

/// `file` of the fixture with its code and recorded output replaced.
fn ruby_example_with(file: &str, code: &str, output: &str) -> Example {
    let mut example = ruby_example(file);
    example.code = code.to_string();
    example.expected = output.to_string();
    example
}

fn ruby_runners() -> Vec<Box<dyn Runner>> {
    vec![Box::new(RubyRunner::new(
        PathBuf::from("ruby"),
        ruby::cache_dir(),
    ))]
}

/// Runs Ruby examples with the `ruby` on `PATH`.
fn run_ruby(examples: &[Example], name: &str) -> Vec<Verdict> {
    run_examples(&mut ruby_runners(), examples, name)
        .into_iter()
        .map(|(_, verdict)| verdict)
        .collect()
}

/// Held by the tests whose examples use the database. Each one numbers its
/// examples from 0, so two of them at once would create and drop the same
/// `ex_<index>`.
// Book ch. 16 (shared state): the guard unlocks when it is dropped.
static RUBY_DATABASE: Mutex<()> = Mutex::new(());

fn ruby_database() -> MutexGuard<'static, ()> {
    // A test that failed while holding the lock must not fail the others.
    RUBY_DATABASE.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Asserts that the fixture's `file` matches `times` times in a row.
fn ruby_matches(file: &str, times: usize, name: &str) {
    let examples = vec![ruby_example(file); times];
    assert_eq!(run_ruby(&examples, name), vec![Verdict::Match; times]);
}

/// The `stderr` and `actual` of a mismatch.
fn ruby_mismatch(example: Example, name: &str) -> (String, String) {
    match run_ruby(&[example], name).remove(0) {
        Verdict::Mismatch { stderr, actual, .. } => (stderr, actual),
        other => panic!("expected a mismatch, got {other:?}"),
    }
}

#[test]
#[ignore = "needs the pinned Ruby and its gems; the content workflow runs it"]
fn ruby_example_runs_and_matches() {
    ruby_matches("hello.rb", 1, "ruby-runs");
    // A wrong recorded output is a mismatch.
    let mut example = ruby_example("hello.rb");
    example.expected.insert(0, '!');
    let verdicts = run_ruby(&[example], "ruby-wrong-output");
    assert!(verdicts[0].fails(), "{:?}", verdicts[0]);
}

#[test]
#[ignore = "needs the pinned Ruby and its gems; the content workflow runs it"]
fn ruby_exception_example_matches() {
    ruby_matches("nil_error.rb", 1, "ruby-exception");
}

#[test]
#[ignore = "needs the pinned Ruby and its gems; the content workflow runs it"]
fn ruby_syntax_error_matches() {
    ruby_matches("broken.rb", 1, "ruby-syntax");
    // A file that does not parse fails when it is not recorded as such.
    let example = ruby_example_with("hello.rb", "def a\n", "1");
    let (why, _) = ruby_mismatch(example, "ruby-syntax-unrecorded");
    assert!(why.contains("ruby -c"), "{why}");
    // A run that records the error is not linted either, in an island that is.
    let mut example = ruby_example("broken.rb");
    example.master = ruby_example("threads.rb").master;
    example.command = None;
    // `ruby <file>` adds `syntax_suggest`'s hint before the report.
    example.expected = format!(
        "broken.rb: --> broken.rb\n\nUnmatched keyword, missing `end' ?\n\n\
         > 1  def total(cents)\n\n{}",
        example.expected.trim_start_matches("ruby: ")
    );
    assert_eq!(run_ruby(&[example], "ruby-syntax-linted"), [Verdict::Match]);
}

#[test]
#[ignore = "needs the pinned Ruby and its gems; the content workflow runs it"]
fn ruby_unlinted_file_fails() {
    // It runs and prints the right thing, but the variable is never read.
    let mut example = ruby_example_with("threads.rb", "total = 1\nputs 2\n", "2");
    let (why, actual) = ruby_mismatch(example.clone(), "ruby-unlinted");
    assert!(why.contains("RuboCop"), "{why}");
    assert!(actual.contains("Lint/UselessAssignment"), "{actual}");
    // The fundamentals island is not linted.
    example.master = "ruby/ruby-fundamentals/01-hello".to_string();
    assert_eq!(run_ruby(&[example], "ruby-fundamentals"), [Verdict::Match]);
}

#[test]
#[ignore = "needs the pinned Ruby and its gems; the content workflow runs it"]
fn ruby_printed_syntax_error_text_is_still_linted() {
    let code = "x=1\nputs x\nputs \"(SyntaxError)\"\n";
    let example = ruby_example_with("threads.rb", code, "1\n(SyntaxError)");
    let (why, actual) = ruby_mismatch(example, "ruby-printed-syntax-error");
    assert!(why.contains("RuboCop"), "{why}");
    assert!(actual.contains("Layout/SpaceAroundOperators"), "{actual}");
}

/// Every way RuboCop accepts to switch all cops off, each in a file whose
/// output is right: the example fails anyway.
#[test]
#[ignore = "needs the pinned Ruby and its gems; the content workflow runs it"]
fn ruby_example_that_disables_every_cop_fails() {
    let directives = [
        "# rubocop:disable all",
        "# rubocop:todo all",
        "#rubocop : disable all",
        "#  rubocop  :  disable\tall",
        "# rubocop:disable all -- generated file",
        "# rubocop:disable all # kept short",
        "# rubocop:disable all, Style/GlobalVars",
        "# rubocop:disable Style/GlobalVars, all",
        "# rubocop:disable allthings",
        "# rubocop:disable-next all",
        "# rubocop:todo-next all",
        "=begin\n# rubocop:disable all\n=end",
    ];
    let mut examples: Vec<Example> = directives
        .iter()
        .map(|directive| {
            let code = format!("{directive}\nputs 1\n");
            ruby_example_with("threads.rb", &code, "1")
        })
        .collect();
    examples.push(ruby_example_with(
        "threads.rb",
        "puts 1 # rubocop:disable all\n",
        "1",
    ));
    // Neither an island without lint nor lint mode is a way around it.
    examples.push(ruby_example_with(
        "hello.rb",
        "# rubocop:disable all\nputs 1\n",
        "1",
    ));
    let mut linted = ruby_example("unused.rb");
    linted.code = format!("# rubocop:disable all\n{}", linted.code);
    linted.expected = "1 file inspected, no offenses detected".to_string();
    examples.push(linted);

    let verdicts = run_ruby(&examples, "ruby-disable-all");
    for (example, verdict) in examples.iter().zip(verdicts) {
        let Verdict::Mismatch {
            code,
            stderr,
            actual,
            ..
        } = verdict
        else {
            panic!("{:?} passed: {verdict:?}", example.code);
        };
        assert_eq!(code, Some(1), "{:?}", example.code);
        assert!(stderr.contains("every cop"), "{stderr}");
        assert!(actual.contains(&example.file_name), "{actual}");
    }
}

/// A department (`Lint`) is as wide as `all` for its cops: every spelling
/// that switches one off fails the example, though its output is right.
#[test]
#[ignore = "needs the pinned Ruby and its gems; the content workflow runs it"]
fn ruby_example_that_disables_a_department_fails() {
    let directives = [
        "# rubocop:disable Lint",
        "# rubocop:todo Lint",
        "#rubocop : disable Lint",
        "#  rubocop  :  disable\tStyle",
        "# rubocop:disable Layout -- generated file",
        "# rubocop:disable-next Metrics",
        "# rubocop:todo-next Naming",
        "# rubocop:disable Lint,Style",
        "# rubocop:disable Style/GlobalVars, Security",
        "# rubocop:disable Lint , Style/GlobalVars",
        "# rubocop:push -Lint",
        "# rubocop:next -Bundler",
        "# rubocop:push +Style/Semicolon -Gemspec",
    ];
    let examples: Vec<Example> = directives
        .iter()
        .map(|directive| {
            let code = format!("{directive}\nputs 1\n");
            ruby_example_with("threads.rb", &code, "1")
        })
        .collect();
    let verdicts = run_ruby(&examples, "ruby-disable-department");
    for (example, verdict) in examples.iter().zip(verdicts) {
        let Verdict::Mismatch { stderr, .. } = verdict else {
            panic!("{:?} passed: {verdict:?}", example.code);
        };
        assert!(stderr.contains("whole department"), "{stderr}");
    }
}

#[test]
#[ignore = "needs the pinned Ruby and its gems; the content workflow runs it"]
fn ruby_naming_the_cops_to_disable_is_allowed() {
    let examples = [
        // A cop name that starts with its department is still one cop.
        ruby_example_with(
            "threads.rb",
            "total = 1 # rubocop:disable Lint/UselessAssignment\nputs 2\n",
            "2",
        ),
        ruby_example_with(
            "threads.rb",
            "$total = 2 # rubocop:todo Style/GlobalVars\nputs 2\n",
            "2",
        ),
        ruby_example_with(
            "threads.rb",
            "# rubocop:push -Style/GlobalVars\n$total = 2\nputs $total\n# rubocop:pop\n",
            "2",
        ),
        ruby_example_with(
            "threads.rb",
            "$total = 2 # rubocop:disable Style/GlobalVars\nputs 2\n",
            "2",
        ),
        ruby_example_with(
            "threads.rb",
            "# rubocop:disable Style/GlobalVars, Style/Semicolon\n\
             $total = 2; puts $total\n\
             puts $total\n\
             # rubocop:enable Style/GlobalVars, Style/Semicolon\n",
            "2\n2",
        ),
        // Text in a string is not a comment, so it is not a directive.
        ruby_example_with(
            "threads.rb",
            "puts \"# rubocop:disable all\"\n",
            "# rubocop:disable all",
        ),
        // RuboCop ignores a directive that is itself commented out.
        ruby_example_with("threads.rb", "# # rubocop:disable all\nputs 1\n", "1"),
    ];
    assert_eq!(
        run_ruby(&examples, "ruby-disable-some"),
        vec![Verdict::Match; examples.len()]
    );
}

/// A file a check rejects reports the exit code of that check, not a signal.
#[test]
#[ignore = "needs the pinned Ruby and its gems; the content workflow runs it"]
fn ruby_rejected_check_reports_its_exit_code() {
    let examples = [
        ruby_example_with("hello.rb", "def a\n", "1"),
        ruby_example_with("threads.rb", "total = 1\nputs 2\n", "2"),
    ];
    for verdict in run_ruby(&examples, "ruby-check-exit-code") {
        let Verdict::Mismatch {
            code,
            expected_exit,
            ..
        } = verdict
        else {
            panic!("expected a mismatch, got {verdict:?}");
        };
        assert_eq!(
            expected_exit.against(code),
            "the output differs (exit code 1)"
        );
    }
}

/// A plain run prints `printed` while the lesson records `recorded`: the
/// difference must show.
fn ruby_compares_as_printed(printed: &str, recorded: &str, name: &str) {
    let code = format!("puts \"{printed}\"\n");
    let example = ruby_example_with("threads.rb", &code, recorded);
    let (_, actual) = ruby_mismatch(example, name);
    assert_eq!(actual, printed);
}

#[test]
#[ignore = "needs the pinned Ruby and its gems; the content workflow runs it"]
fn ruby_printed_rspec_timing_is_compared() {
    ruby_compares_as_printed(
        "Finished in 3 days (files took 7 copies)",
        "Finished in 90 days (files took 1 copy)",
        "ruby-printed-rspec-timing-is-compared",
    );
}

#[test]
#[ignore = "needs the pinned Ruby and its gems; the content workflow runs it"]
fn ruby_printed_minitest_timing_is_compared() {
    ruby_compares_as_printed(
        "Finished in 1.5s, 2.0 runs/s, 3.0 assertions/s.",
        "Finished in 9.5s, 8.0 runs/s, 7.0 assertions/s.",
        "ruby-printed-minitest-timing-is-compared",
    );
}

#[test]
#[ignore = "needs the pinned Ruby and its gems; the content workflow runs it"]
fn ruby_printed_gem_path_is_compared() {
    ruby_compares_as_printed(
        "/home/ana/gems/shop-1.2/price.rb",
        "/srv/bob/gems/shop-1.2/price.rb",
        "ruby-printed-gem-path-is-compared",
    );
}

#[test]
#[ignore = "needs the pinned Ruby and its gems; the content workflow runs it"]
fn ruby_undeclared_gem_fails() {
    // `pg` is installed, but this example does not list its pin.
    let example = ruby_example_with("menu.rb", "require \"pg\"\n\nputs PG::VERSION\n", "1.7.1");
    let (_, actual) = ruby_mismatch(example, "ruby-undeclared");
    assert!(!actual.contains("1.7.1"), "{actual}");
    let printed = "begin\n  require \"pg\"\nrescue LoadError => e\n  puts e.message\nend\n";
    let example = ruby_example_with("menu.rb", printed, "cannot load such file -- pg");
    assert_eq!(run_ruby(&[example], "ruby-load-error"), [Verdict::Match]);
}

/// An interrupted run leaves its database behind, tables included: the next
/// one must still start from an empty one.
#[test]
#[ignore = "needs the pinned Ruby, its gems, psql and DATABASE_URL; the content workflow runs it"]
fn ruby_example_gets_a_fresh_database_after_an_interrupted_run() {
    let _database = ruby_database();
    let admin = std::env::var("DATABASE_URL").expect("DATABASE_URL is set");
    let name = run::database_name(0);
    run::psql(
        &admin,
        &[
            format!("DROP DATABASE IF EXISTS {name} WITH (FORCE)"),
            format!("CREATE DATABASE {name}"),
        ],
    )
    .expect("the leftover database");
    let leftover = run::database_url(&admin, &name).expect("a postgres URL");
    // `books.rb` creates this table: it fails if the table is still there.
    run::psql(&leftover, &["CREATE TABLE authors (id int)".to_string()]).expect("its table");
    ruby_matches("books.rb", 1, "ruby-leftover-database");
    assert!(!database_exists(&name));
}

#[test]
#[ignore = "needs the pinned Ruby, its gems, psql and DATABASE_URL; the content workflow runs it"]
fn ruby_pin_features_load_with_their_pin_alone() {
    let _database = ruby_database();
    let examples: Vec<Example> = ruby::pins()
        .expect("the pins")
        .table
        .iter()
        .flat_map(|(name, pin)| pin.features.iter().map(move |feature| (name, feature)))
        .map(|(name, feature)| {
            let code = format!("require \"{feature}\"\n\nputs \"loaded\"\n");
            let mut example = ruby_example_with("menu.rb", &code, "loaded");
            example.deps = vec![name.clone()];
            // `require "minitest/autorun"` would also print an empty report.
            if feature == "minitest/autorun" {
                example.code = "require \"minitest\"\n\nputs \"loaded\"\n".to_string();
            }
            example
        })
        .collect();
    let verdicts = run_ruby(&examples, "ruby-features");
    for (example, verdict) in examples.iter().zip(&verdicts) {
        assert_eq!(*verdict, Verdict::Match, "{}", example.code);
    }
}

#[test]
#[ignore = "needs the pinned Ruby and its gems; the content workflow runs it"]
fn ruby_lint_mode_matches() {
    ruby_matches("unused.rb", 1, "ruby-lint");
}

#[test]
#[ignore = "needs the pinned Ruby and its gems; the content workflow runs it"]
fn ruby_minitest_mode_matches() {
    // The same order and report every time.
    ruby_matches("price_test.rb", 3, "ruby-minitest");
}

#[test]
#[ignore = "needs the pinned Ruby and its gems; the content workflow runs it"]
fn ruby_rspec_mode_matches() {
    ruby_matches("price_spec.rb", 3, "ruby-rspec");
}

#[test]
#[ignore = "needs the pinned Ruby and its gems; the content workflow runs it"]
fn ruby_thread_example_is_stable() {
    ruby_matches("threads.rb", 20, "ruby-threads");
}

#[test]
#[ignore = "needs the pinned Ruby and its gems; the content workflow runs it"]
fn ruby_ractor_example_matches() {
    ruby_matches("ractor.rb", 20, "ruby-ractor");
}

#[test]
#[ignore = "needs the pinned Ruby and its gems; the content workflow runs it"]
fn ruby_async_example_matches() {
    ruby_matches("loopback.rb", 20, "ruby-async");
}

#[test]
#[ignore = "needs the pinned Ruby and its gems; the content workflow runs it"]
fn ruby_rack_test_example_matches() {
    ruby_matches("menu.rb", 1, "ruby-rack");
}

#[test]
#[ignore = "needs the pinned Ruby, its gems, psql and DATABASE_URL; the content workflow runs it"]
fn ruby_rails_single_file_app_matches() {
    let _database = ruby_database();
    ruby_matches("greetings.rb", 1, "ruby-rails");
}

#[test]
#[ignore = "needs the pinned Ruby, its gems, psql and DATABASE_URL; the content workflow runs it"]
fn ruby_active_record_example_gets_a_fresh_database() {
    let _database = ruby_database();
    // Twice: `create_table` would fail on the database of the first run.
    for round in ["ruby-database", "ruby-database-again"] {
        ruby_matches("books.rb", 1, round);
        // Dropped afterwards.
        assert!(!database_exists(&run::database_name(0)));
    }
}

#[test]
#[ignore = "needs the pinned Ruby and its gems; the content workflow runs it"]
fn ruby_variables_outside_the_list_do_not_reach_the_example() {
    // Cargo sets this one for every test, so this process has it.
    assert!(std::env::var_os("CARGO_MANIFEST_DIR").is_some());
    let code = "p ENV[\"CARGO_MANIFEST_DIR\"]\np ENV[\"DATABASE_URL\"]\n";
    let example = ruby_example_with("hello.rb", code, "nil\nnil");
    assert_eq!(run_ruby(&[example], "ruby-env"), [Verdict::Match]);
}

/// Runs one Ruby example with its own `timeout`, after a normal preparation.
fn run_ruby_with_timeout(example: &Example, name: &str, timeout: Duration) -> Verdict {
    let dir = fresh_dir(name);
    let work = dir.join("work");
    let out = dir.join("out");
    std::fs::create_dir_all(&work).expect("the work folder");
    std::fs::create_dir_all(&out).expect("the output folder");
    let mut runner = RubyRunner::new(PathBuf::from("ruby"), ruby::cache_dir());
    runner.prepare(&[(0, example)], &work).expect("prepared");
    runner.run(0, example, &out, timeout).expect("it runs")
}

#[test]
#[ignore = "needs the pinned Ruby and its gems; the content workflow runs it"]
fn ruby_looping_example_times_out_and_dies() {
    let pids = fresh_dir("ruby-loop-pid").join("pids");
    let code = format!(
        "File.write(\"{}\", Process.pid.to_s)\nloop do\n  Math.sqrt(2)\nend\n",
        pids.display()
    );
    let example = ruby_example_with("hello.rb", &code, "never");
    let started = Instant::now();
    let verdict = run_ruby_with_timeout(&example, "ruby-loop", Duration::from_secs(3));
    assert_eq!(verdict, Verdict::TimedOut);
    assert!(started.elapsed() < Duration::from_secs(120));
    assert_dead(&std::fs::read_to_string(&pids).expect("the example wrote its id"));
}

#[test]
#[ignore = "needs the pinned Ruby and its gems; the content workflow runs it"]
fn ruby_forked_child_does_not_survive_the_example() {
    let pids = fresh_dir("ruby-fork-pid").join("pids");
    // One ending per case: a normal finish and an exception.
    for (end, output) in [
        ("puts \"parent done\"", "parent done"),
        ("raise \"boom\"", "never"),
    ] {
        let code = format!(
            "child = fork do\n  sleep 1234\nend\nFile.write(\"{}\", child.to_s)\n{end}\n",
            pids.display()
        );
        let example = ruby_example_with("hello.rb", &code, output);
        let verdict = run_ruby_with_timeout(&example, "ruby-orphan", Duration::from_secs(20));
        assert_eq!(verdict.fails(), output == "never", "{verdict:?}");
        assert_dead(&std::fs::read_to_string(&pids).expect("the example wrote the id"));
    }
}

/// `run-examples --track ruby` on the fixture passes, in both languages.
#[test]
#[ignore = "needs the pinned Ruby, its gems, psql and DATABASE_URL; the content workflow runs it"]
fn ruby_run_examples_on_the_fixture_passes() {
    let _database = ruby_database();
    for lang in ["pt", "en"] {
        let output = Command::new(env!("CARGO_BIN_EXE_lambdaria-content"))
            .arg("run-examples")
            .arg(ruby_fixture())
            .args(["--track", "ruby", "--lang", lang])
            .output()
            .expect("lambdaria-content runs");
        let stderr = String::from_utf8_lossy(&output.stderr);
        let stdout = String::from_utf8_lossy(&output.stdout);
        assert!(output.status.success(), "{lang}: {stdout}{stderr}");
        assert!(stdout.contains("13 examples, 13 match"), "{lang}: {stdout}");
    }
}

/// The `content` workflow's Ruby job runs the Ruby tests and both languages
/// with the release of `.ruby-version`, and the other jobs skip the Ruby
/// tests.
#[test]
fn workflow_runs_the_ruby_job() {
    let workflow =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../.github/workflows/content.yml");
    let text = std::fs::read_to_string(&workflow).expect("the workflow is there");
    for needle in [
        "ruby-examples:",
        "needs.scope.outputs.ruby == 'true'",
        "working-directory: crates/content/data/ruby-examples",
        "bundler-cache: false",
        "bundle check",
        "CHECKSUMS",
        ruby::CACHE_VAR,
        "--ignored run::ruby_",
        "--track ruby --lang pt",
        "--track ruby --lang en",
        "--skip ruby_",
    ] {
        assert!(text.contains(needle), "content.yml must contain {needle:?}");
    }
}

/// Stopping the tool (Ctrl-C, a cancelled job, a closed terminal) stops the
/// running example too, although each example leads a process group of its
/// own and so gets no signal from the terminal. A fake `java` stands for the
/// looping example, so no JDK is needed.
#[cfg(unix)]
#[test]
fn a_signal_to_the_tool_leaves_no_example_behind() {
    for (signal, status) in [(Signal::INT, 130), (Signal::TERM, 143), (Signal::HUP, 129)] {
        let root = fresh_dir(&format!("signal-{status}"));
        let pids = root.join("pids");
        fake_java(&root.join("bin/java"), &pids);
        let mut tool = Command::new(env!("CARGO_BIN_EXE_lambdaria-content"))
            .arg("run-examples")
            .arg(fixture())
            .args(["--track", "java"])
            .env("JAVA_HOME", &root)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .expect("lambdaria-content starts");
        assert!(wait_until(|| pids.exists()), "the example never started");
        // The example's shell and the background program it started.
        let started: Vec<i32> = std::fs::read_to_string(&pids)
            .unwrap()
            .split_whitespace()
            .map(|pid| pid.parse().unwrap())
            .collect();

        kill_process(Pid::from_child(&tool), signal).unwrap();
        let ended = wait_until(|| tool.try_wait().unwrap().is_some());
        let gone = wait_until(|| started.iter().all(|pid| !alive(*pid)));
        // Clean up before judging, so a failing run leaves nothing either.
        let _ = tool.kill();
        for pid in started.iter().filter_map(|pid| Pid::from_raw(*pid)) {
            let _ = kill_process(pid, Signal::KILL);
        }
        assert!(ended, "the tool did not stop");
        assert!(gone, "{signal:?}: {started:?} still running");
        assert_eq!(tool.wait().unwrap().code(), Some(status), "{signal:?}");
    }
}

/// A `java` that answers `-version` and then never ends; it writes its own
/// process id and its background child's to `pids`.
#[cfg(unix)]
fn fake_java(path: &Path, pids: &Path) {
    let script = format!(
        "#!/bin/sh\n[ \"$1\" = -version ] && exit 0\nsleep 600 &\n\
         echo \"$$ $!\" > '{pids}.tmp' && mv '{pids}.tmp' '{pids}'\nwait\n",
        pids = pids.display()
    );
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    // Another process writes the file: a test thread that forks while this
    // one holds it open for writing would make running it fail ("text file
    // busy").
    let written = Command::new("sh")
        .args(["-c", "printf %s \"$1\" > \"$2\" && chmod 755 \"$2\"", "sh"])
        .arg(script)
        .arg(path)
        .status()
        .unwrap();
    assert!(written.success());
}

/// Polls `done` for up to 20 seconds.
#[cfg(unix)]
fn wait_until(mut done: impl FnMut() -> bool) -> bool {
    let started = Instant::now();
    while !done() {
        if started.elapsed() > Duration::from_secs(20) {
            return false;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    true
}

/// Whether the process `pid` still runs. A killed one that nobody has
/// collected yet (a zombie, `Z` in `/proc`) does not.
#[cfg(unix)]
fn alive(pid: i32) -> bool {
    match std::fs::read_to_string(format!("/proc/{pid}/stat")) {
        Ok(stat) => !stat
            .rsplit_once(") ")
            .is_some_and(|(_, rest)| rest.starts_with('Z')),
        // macOS has no `/proc`: signal 0 only asks whether it exists.
        Err(_) => Pid::from_raw(pid).is_some_and(|pid| test_kill_process(pid).is_ok()),
    }
}

fn ccpp_fixture() -> PathBuf {
    common::fixtures().join("c-cpp-content")
}

/// The C and C++ fixture example of `file`, in English.
fn ccpp_example(file: &str) -> Example {
    let tree = lesson::load_tree(&ccpp_fixture()).expect("the fixture loads");
    run::collect(&tree, Lang::En, None)
        .into_iter()
        .find(|example| example.kind == RunnerKind::Track(Track::CCpp) && example.file_name == file)
        .unwrap_or_else(|| panic!("no example {file}"))
}

fn run_ccpp(examples: &[Example], name: &str) -> Vec<Verdict> {
    let mut runners: Vec<Box<dyn Runner>> = vec![Box::new(CCppRunner::new(
        PathBuf::from("clang"),
        c_cpp::cache_dir(),
    ))];
    run_examples(&mut runners, examples, name)
        .into_iter()
        .map(|(_, verdict)| verdict)
        .collect()
}

/// Every one of `files` prints its recorded output.
fn ccpp_matches(files: &[&str], name: &str) {
    let examples: Vec<Example> = files.iter().map(|file| ccpp_example(file)).collect();
    assert_eq!(
        run_ccpp(&examples, name),
        vec![Verdict::Match; files.len()],
        "{files:?}"
    );
}

/// The verdict of one example, which must be a mismatch: its actual output
/// and the reason shown with it.
fn ccpp_mismatch(example: Example, name: &str) -> (String, String) {
    match run_ccpp(&[example], name).remove(0) {
        Verdict::Mismatch { actual, stderr, .. } => (actual, stderr),
        other => panic!("expected a mismatch, got {other:?}"),
    }
}

#[test]
#[ignore = "needs the pinned LLVM on x86-64 Linux; the content workflow runs it"]
fn ccpp_c_example_runs_and_matches() {
    ccpp_matches(&["hello.c"], "ccpp-c");
}

#[test]
#[ignore = "needs the pinned LLVM on x86-64 Linux; the content workflow runs it"]
fn ccpp_cpp_example_runs_and_matches() {
    ccpp_matches(&["vector.cpp", "total.cpp"], "ccpp-cpp");
}

#[test]
#[ignore = "needs the pinned LLVM on x86-64 Linux; the content workflow runs it"]
fn ccpp_asan_heap_use_after_free_matches() {
    ccpp_matches(&["uaf.c"], "ccpp-uaf");
}

/// Reading one past the end of an array: the report matches, and one changed
/// character of the recorded output does not.
#[test]
#[ignore = "needs the pinned LLVM on x86-64 Linux; the content workflow runs it"]
fn ccpp_asan_read_past_the_end_matches_only_as_recorded() {
    ccpp_matches(&["past.c"], "ccpp-past");
    let mut example = ccpp_example("past.c");
    let changed = example
        .expected
        .replacen("READ of size 4", "READ of size 8", 1);
    assert_ne!(changed, example.expected);
    example.expected = changed;
    ccpp_mismatch(example, "ccpp-past-changed");
}

#[test]
#[ignore = "needs the pinned LLVM on x86-64 Linux; the content workflow runs it"]
fn ccpp_ubsan_signed_overflow_matches() {
    ccpp_matches(&["overflow.c"], "ccpp-ubsan");
}

#[test]
#[ignore = "needs the pinned LLVM on x86-64 Linux; the content workflow runs it"]
fn ccpp_leak_report_matches() {
    ccpp_matches(&["leak.c"], "ccpp-leak");
}

#[test]
#[ignore = "needs the pinned LLVM on x86-64 Linux; the content workflow runs it"]
fn ccpp_compile_error_matches() {
    ccpp_matches(&["undeclared.c"], "ccpp-compile-error");
}

#[test]
#[ignore = "needs the pinned LLVM on x86-64 Linux; the content workflow runs it"]
fn ccpp_link_error_matches() {
    ccpp_matches(&["link.c"], "ccpp-link-error");
}

#[test]
#[ignore = "needs the pinned LLVM on x86-64 Linux; the content workflow runs it"]
fn ccpp_wrong_output_is_a_mismatch() {
    let mut example = ccpp_example("hello.c");
    example.expected = "Hello from D".to_string();
    assert_eq!(ccpp_mismatch(example, "ccpp-wrong").0, "Hello from C");
}

#[test]
#[ignore = "needs the pinned LLVM on x86-64 Linux; the content workflow runs it"]
fn ccpp_unformatted_file_fails() {
    let mut example = ccpp_example("hello.c");
    example.code = example
        .code
        .replace("int main(void) {", "int main(void)  {");
    let (_, why) = ccpp_mismatch(example, "ccpp-format");
    assert!(why.contains("clang-format"), "{why}");
}

#[test]
#[ignore = "needs the pinned LLVM on x86-64 Linux; the content workflow runs it"]
fn ccpp_warning_in_run_mode_fails() {
    let mut example = ccpp_example("speed.c");
    example.code = example
        .code
        .replace("long sum = 0;", "long sum = 0;\n    int unused = 0;");
    let (actual, why) = ccpp_mismatch(example, "ccpp-warning");
    assert!(why.contains("warnings"), "{why}");
    assert!(actual.contains("unused variable"), "{actual}");
}

#[test]
#[ignore = "needs the pinned LLVM on x86-64 Linux; the content workflow runs it"]
fn ccpp_undeclared_pin_include_fails() {
    let mut example = ccpp_example("json.cpp");
    // The same program without the pin: the header is not in its folder.
    example.deps.clear();
    let (actual, why) = ccpp_mismatch(example, "ccpp-undeclared-pin");
    assert!(why.contains("build failed"), "{why}");
    assert!(actual.contains("json.hpp' file not found"), "{actual}");
}

/// A variable of the process that runs the tool does not reach an example.
#[test]
#[ignore = "needs the pinned LLVM on x86-64 Linux; the content workflow runs it"]
fn ccpp_example_does_not_see_the_tools_variables() {
    // Cargo sets `CARGO_MANIFEST_DIR` for this test process.
    assert!(std::env::var_os("CARGO_MANIFEST_DIR").is_some());
    let mut example = ccpp_example("hello.c");
    example.code = "#include <stdio.h>\n#include <stdlib.h>\n\n\
                    int main(void) {\n    \
                    char* value = getenv(\"CARGO_MANIFEST_DIR\");\n    \
                    puts(value ? \"leaked\" : \"clean\");\n}\n"
        .to_string();
    example.expected = "clean".to_string();
    assert_eq!(run_ccpp(&[example], "ccpp-environment"), [Verdict::Match]);
}

/// A sanitized C++ example with `code` instead of the fixture's.
fn ccpp_written(code: &str, expected: &str) -> Example {
    let mut example = ccpp_example("vector.cpp");
    example.code = code.to_string();
    example.expected = expected.to_string();
    example
}

#[test]
#[ignore = "needs the pinned LLVM on x86-64 Linux; the content workflow runs it"]
fn ccpp_endless_program_times_out() {
    let example = ccpp_written("int main() {\n    for (;;) {\n    }\n}\n", "");
    let dir = fresh_dir("ccpp-timeout");
    let mut runner = CCppRunner::new(PathBuf::from("clang"), c_cpp::cache_dir());
    runner
        .prepare(&[(0, &example)], &dir.join("work"))
        .expect("the example builds");
    // The runner is called directly to give the run a short limit: the
    // program never ends, so waiting the full `run::TIMEOUT` proves no more.
    let verdict = runner.run(0, &example, &dir, Duration::from_secs(2));
    assert_eq!(verdict, Ok(Verdict::TimedOut));
}

#[test]
#[ignore = "needs the pinned LLVM on x86-64 Linux; the content workflow runs it"]
fn ccpp_output_flood_is_stopped() {
    let example = ccpp_written(
        "#include <cstdio>\n\nint main() {\n    for (;;) {\n        \
         std::puts(\"flood flood flood flood flood flood flood flood\");\n    }\n}\n",
        "",
    );
    assert_eq!(run_ccpp(&[example], "ccpp-flood"), [Verdict::TooMuchOutput]);
}

/// A process the example leaves behind is killed with its group.
#[test]
#[ignore = "needs the pinned LLVM on x86-64 Linux; the content workflow runs it"]
fn ccpp_surviving_grandchild_is_killed() {
    let mut example = ccpp_written(
        "#include <cstdio>\n#include <unistd.h>\n\nint main() {\n    \
         const pid_t child = fork();\n    if (child == 0) {\n        sleep(300);\n        \
         return 0;\n    }\n    std::printf(\"%d\\n\", static_cast<int>(child));\n}\n",
        "",
    );
    let (actual, _) = ccpp_mismatch(example.clone(), "ccpp-grandchild");
    example.expected = actual;
    let pid = example.expected.trim();
    assert!(
        pid.parse::<i32>().is_ok(),
        "the pid of the grandchild: {pid}"
    );
    assert_dead(pid);
}

/// The warnings saved with a build fail it again when the cache is warm.
#[test]
#[ignore = "needs the pinned LLVM on x86-64 Linux; the content workflow runs it"]
fn ccpp_saved_warnings_fail_on_a_warm_cache() {
    // Outside the first C island, where warnings fail an example.
    let mut example = ccpp_example("speed.c");
    example.code = "#include <stdio.h>\n\nint main(void) {\n    int unused = 0;\n    \
                    puts(\"done\");\n}\n"
        .to_string();
    for name in ["ccpp-warning-cold", "ccpp-warning-warm"] {
        let (actual, why) = ccpp_mismatch(example.clone(), name);
        assert!(why.contains("warnings"), "{name}: {why}");
        assert!(actual.contains("unused variable"), "{name}: {actual}");
    }
}

/// The stability gate of a mode: the same program twenty times.
fn ccpp_is_stable(file: &str, name: &str) {
    let examples = vec![ccpp_example(file); 20];
    assert_eq!(run_ccpp(&examples, name), vec![Verdict::Match; 20]);
}

#[test]
#[ignore = "needs the pinned LLVM on x86-64 Linux; the content workflow runs it"]
fn ccpp_optimized_mode_is_stable() {
    ccpp_is_stable("speed.c", "ccpp-optimized");
}

#[test]
#[ignore = "needs the pinned LLVM on x86-64 Linux; the content workflow runs it"]
fn ccpp_race_mode_is_stable() {
    ccpp_is_stable("race.c", "ccpp-race");
}

#[test]
#[ignore = "needs the pinned LLVM and Valgrind; the content workflow runs it"]
fn ccpp_valgrind_mode_matches() {
    ccpp_matches(&["memcheck.c"], "ccpp-valgrind");
}

#[test]
#[ignore = "needs the pinned LLVM on x86-64 Linux; the content workflow runs it"]
fn ccpp_tidy_mode_matches() {
    ccpp_matches(&["moved.cpp"], "ccpp-tidy");
}

#[test]
#[ignore = "needs the pinned LLVM and the network; the content workflow runs it"]
fn ccpp_doctest_mode_matches() {
    ccpp_matches(&["pass.cpp", "fail.cpp"], "ccpp-doctest");
}

#[test]
#[ignore = "needs the pinned LLVM on x86-64 Linux; the content workflow runs it"]
fn ccpp_segfault_signal_line_matches() {
    ccpp_matches(&["crash.c"], "ccpp-segfault");
}

#[test]
#[ignore = "needs the pinned LLVM and the network; the content workflow runs it"]
fn ccpp_httplib_loopback_example_matches() {
    ccpp_matches(&["http.cpp", "json.cpp"], "ccpp-libraries");
}

#[test]
#[ignore = "needs the pinned LLVM, psql and DATABASE_URL; the content workflow runs it"]
fn ccpp_libpq_example_gets_a_fresh_database() {
    // Run twice: a table left from the first run would fail the second.
    ccpp_matches(&["store.c", "store.c"], "ccpp-libpq");
    assert!(!database_exists("ex_0"));
}

/// `run-examples --track c-cpp` on the fixture passes, in both languages.
#[test]
#[ignore = "needs the pinned LLVM, psql and DATABASE_URL; the content workflow runs it"]
fn ccpp_run_examples_on_the_fixture_passes() {
    for lang in ["pt", "en"] {
        let output = Command::new(env!("CARGO_BIN_EXE_lambdaria-content"))
            .arg("run-examples")
            .arg(ccpp_fixture())
            .args(["--track", "c-cpp", "--lang", lang])
            .output()
            .expect("lambdaria-content runs");
        let stdout = String::from_utf8_lossy(&output.stdout);
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(output.status.success(), "{lang}: {stdout}{stderr}");
    }
}

#[test]
fn workflow_runs_the_ccpp_job() {
    let workflow =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../.github/workflows/content.yml");
    let text = std::fs::read_to_string(&workflow).expect("the workflow is there");
    for needle in [
        "c-cpp-examples:",
        "needs.scope.outputs.c-cpp == 'true'",
        "runs-on: ubuntu-24.04",
        "crates/content/data/c-cpp-examples/toolchain.toml",
        "crates/content/data/c-cpp-examples/pins.toml",
        "crates/content/data/c-cpp-examples/.clang-format",
        "sha256sum -c",
        // The LLVM cache key covers the extraction list, which is here.
        "hashFiles('crates/content/data/c-cpp-examples/toolchain.toml', '.github/workflows/content.yml')",
        c_cpp::CACHE_VAR,
        "--ignored run::ccpp_",
        "--track c-cpp --lang pt",
        "--track c-cpp --lang en",
        "--skip ccpp_",
    ] {
        assert!(text.contains(needle), "content.yml must contain {needle:?}");
    }
}
