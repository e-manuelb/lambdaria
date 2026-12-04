//! The real outputs check against the synthetic fixture tree: it runs the
//! fixture's two Java examples with a real `java`.
//!
//! The tests that run Java need a JDK 25 (running the examples with
//! `--source 21`, ADR 017), so they are `#[ignore]`d in the ordinary
//! `cargo test`. The `content` workflow, where `actions/setup-java` sets
//! `JAVA_HOME` to Temurin 25, runs them with
//! `cargo test -p lambdaria-content --test run -- --ignored`; locally, set
//! `JAVA_HOME` to a JDK 25 and pass `--ignored` too.

mod common;

use std::path::{Path, PathBuf};

use common::{copy_dir, edit, fresh_dir};
use lambdaria_content::lesson;
use lambdaria_content::run::{self, Example, Verdict};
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
