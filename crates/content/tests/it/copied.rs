//! Tests of the copy gate of `check-quiz` (`copied/`). The lesson is the
//! synthetic fixture and every item here is made up (ADR 004).

use std::fs;
use std::path::{Path, PathBuf};

use crate::common::{copy_dir, fixtures, fresh_dir};
use lambdaria_content::check::Report;
use lambdaria_content::copied::{self, COPY_BASELINE};
use lambdaria_content::{lesson, quiz};

const MASTER: &str = "core/networking/01-round-trip-time";

/// The program of the fixture lesson, word for word.
const LITERAL: &str = r#"public class Rtt {
    public static void main(String[] args) {
        long sentAt = 100;
        long replyAt = 160;
        System.out.println("rtt = " + (replyAt - sentAt) + " ms");
    }
}"#;

/// The same program with every name and value changed.
const RENAMED: &str = r#"public class Echo {
    public static void main(String[] argv) {
        long left = 7; // when the call left
        long back = 9000;
        System.out.println("took " + (back - left) + " seconds");
    }
}"#;

/// A program of its own about the same subject.
const ORIGINAL: &str = r#"static long slowest(long[] samples) {
    long worst = 0;
    for (long sample : samples) {
        worst = Math.max(worst, sample);
    }
    return worst;
}"#;

/// A sentence of the fixture lesson, eleven words long.
const SENTENCE: &str = "A request travels to the server, and the reply travels back.";

fn quiz_tree(name: &str) -> PathBuf {
    let root = fresh_dir(name);
    copy_dir(&fixtures().join("quiz"), &root);
    root
}

/// Appends one English choice question to the fixture master.
fn add_question(root: &Path, id: &str, code: &str, why: &str) {
    append(
        &root.join(MASTER).join("meta.toml"),
        &format!(
            "\n[[questions]]\nid = \"{id}\"\nchapter = 1\ntype = \"choice\"\nanswer = 0\ntag = \"neutral\"\n"
        ),
    );
    append(
        &root.join(MASTER).join("en.toml"),
        &format!(
            "\n[questions.{id}]\nq = \"Pick one.\"\noptions = [\"Yes\", \"No\"]\ncode = '''\n{code}\n'''\nwhy = \"{why}\"\n"
        ),
    );
}

fn append(path: &Path, more: &str) {
    let old = fs::read_to_string(path).unwrap();
    fs::write(path, old + more).unwrap();
}

fn check(root: &Path) -> Report {
    let content = lesson::load_tree(&fixtures().join("content")).unwrap();
    copied::check(&content, &quiz::load_tree(root).unwrap())
}

fn write_baseline(root: &Path) -> usize {
    let content = lesson::load_tree(&fixtures().join("content")).unwrap();
    copied::write_baseline(&content, &quiz::load_tree(root).unwrap()).unwrap()
}

fn errors(report: &Report) -> Vec<String> {
    report.errors.iter().map(ToString::to_string).collect()
}

fn baseline(root: &Path, id: &str, measure: &str, percent: usize) {
    fs::create_dir_all(root.join("checks")).unwrap();
    fs::write(
        root.join(COPY_BASELINE),
        format!(
            "[[items]]\nfolder = \"{MASTER}\"\nid = \"{id}\"\nlang = \"en\"\nmeasure = \"{measure}\"\npercent = {percent}\n"
        ),
    )
    .unwrap();
}

#[test]
fn an_original_item_passes() {
    let root = quiz_tree("copied_original");
    add_question(&root, "new", ORIGINAL, "The maximum keeps the worst case.");
    let report = check(&root);
    assert!(report.is_ok(), "{report}");
}

#[test]
fn a_literal_or_renamed_program_fails() {
    for (name, code) in [("literal", LITERAL), ("renamed", RENAMED)] {
        let root = quiz_tree(&format!("copied_{name}"));
        add_question(&root, "new", code, "Short and new.");
        let found = errors(&check(&root));
        assert_eq!(found.len(), 1, "{found:#?}");
        let message = &found[0];
        assert!(
            message.contains("item new (en, code) is 100% like"),
            "{message}"
        );
        assert!(message.contains("en.md:"), "{message}");
        // Never the text of the item.
        assert!(!message.contains("println"), "{message}");
    }
}

#[test]
fn a_sentence_of_the_lesson_fails() {
    let root = quiz_tree("copied_sentence");
    add_question(&root, "new", ORIGINAL, SENTENCE);
    let found = errors(&check(&root));
    assert_eq!(found.len(), 1, "{found:#?}");
    assert!(
        found[0].contains("item new (en, text) is 100% like"),
        "{}",
        found[0]
    );
    assert!(!found[0].contains("request"), "{}", found[0]);
}

#[test]
fn the_baseline_allows_what_it_records_and_nothing_worse() {
    let root = quiz_tree("copied_baseline");
    add_question(&root, "old", LITERAL, "Short and new.");
    baseline(&root, "old", "code", 100);
    assert!(check(&root).is_ok());

    baseline(&root, "old", "code", 95);
    let found = errors(&check(&root));
    assert!(found[0].contains("the baseline allows 95%"), "{found:#?}");

    // A second copy is new: it is not in the baseline.
    baseline(&root, "old", "code", 100);
    add_question(&root, "new", RENAMED, "Short and new.");
    let found = errors(&check(&root));
    assert_eq!(found.len(), 1, "{found:#?}");
    assert!(found[0].contains("item new"), "{found:#?}");
}

#[test]
fn a_baseline_entry_no_longer_needed_is_stale() {
    let root = quiz_tree("copied_stale");
    add_question(&root, "old", ORIGINAL, "Short and new.");
    baseline(&root, "old", "code", 100);
    let found = errors(&check(&root));
    assert_eq!(found.len(), 1, "{found:#?}");
    assert!(found[0].contains("stale"), "{found:#?}");
}

#[test]
fn the_writer_records_once_and_then_only_shrinks() {
    let root = quiz_tree("copied_writer");
    add_question(&root, "old", LITERAL, "Short and new.");
    assert_eq!(write_baseline(&root), 1);
    assert!(check(&root).is_ok());

    add_question(&root, "new", RENAMED, "Short and new.");
    assert_eq!(write_baseline(&root), 1);
    let found = errors(&check(&root));
    assert_eq!(found.len(), 1, "{found:#?}");
    assert!(found[0].contains("item new"), "{found:#?}");

    // A value written by hand below the finding is never raised.
    baseline(&root, "old", "code", 91);
    write_baseline(&root);
    let text = fs::read_to_string(root.join(COPY_BASELINE)).unwrap();
    assert!(text.contains("percent = 91"), "{text}");
}
