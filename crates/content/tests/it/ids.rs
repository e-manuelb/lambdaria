//! `check-ids`: ids are never renamed or reused (ADR 029). Every tree here
//! is invented and built by the test.

use std::fs;
use std::path::{Path, PathBuf};

use lambdaria_content::ids::{self, IdsError, LEDGER, Problem, Report};

use crate::common::fresh_dir;

fn write(root: &Path, path: &str, text: &str) {
    let path = root.join(path);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

const MASTER: &str = "core/sample/01-pebble/meta.toml";
const BOSS: &str = "bosses/sample-ogre/meta.toml";

const QUIZ: &str = r#"master = "pebble"
[[questions]]
id = "c1-q1"
chapter = 1
type = "choice"
[[questions]]
id = "c1-q2"
chapter = 1
type = "bug"
[[traps]]
slot = "c1-trap-1"
[[incidents]]
slot = "c1-incident-1"
"#;

const BOSS_META: &str = r#"id = "sample-ogre"
[[phase2]]
id = "p2-1"
type = "choice"
"#;

const LESSON: &str = r#"id = "pebble"
[[chapters]]
index = 1
[[chapters.files]]
role = "trap"
slot = "c1-trap-1"
[[chapters.variants]]
track = "rust"
[[chapters.variants.files]]
role = "incident"
slot = "c1-incident-9"
"#;

/// A quiz-shaped tree, under `<test>/<name>`.
fn quiz(test: &Path, name: &str) -> PathBuf {
    let root = test.join(name);
    write(&root, MASTER, QUIZ);
    write(&root, BOSS, BOSS_META);
    root
}

fn pair(name: &str) -> (PathBuf, PathBuf) {
    let test = fresh_dir(name);
    (quiz(&test, "old"), quiz(&test, "new"))
}

fn change(root: &Path, path: &str, from: &str, to: &str) {
    crate::common::edit(&root.join(path), from, to);
}

fn run(old: &Path, new: &Path) -> Report {
    ids::check(old, new).unwrap()
}

/// The problems as their messages.
fn messages(report: &Report) -> Vec<String> {
    report.problems.iter().map(Problem::to_string).collect()
}

fn assert_one(report: &Report, needles: &[&str]) {
    let messages = messages(report);
    assert_eq!(messages.len(), 1, "{messages:?}");
    for needle in needles {
        assert!(messages[0].contains(needle), "{needle:?} in {messages:?}");
    }
}

#[test]
fn unchanged_trees_pass() {
    let (old, new) = pair("ids-unchanged");
    let report = run(&old, &new);
    assert!(report.problems.is_empty(), "{:?}", messages(&report));
    assert!(report.notices.is_empty());
}

#[test]
fn a_renamed_id_fails_until_it_is_retired() {
    let (old, new) = pair("ids-renamed");
    change(&new, MASTER, "c1-q2", "c1-q3");
    assert_one(&run(&old, &new), &["question:pebble/c1-q2", "gone"]);

    write(&new, LEDGER, "# retired\n\nquestion:pebble/c1-q2\n");
    assert!(run(&old, &new).problems.is_empty());
}

#[test]
fn removed_masters_slots_bosses_and_phase2_items_fail() {
    let (old, new) = pair("ids-removed");
    fs::remove_dir_all(new.join("core")).unwrap();
    write(&new, BOSS, "id = \"sample-troll\"\n");
    let found = messages(&run(&old, &new)).join("\n");
    for id in [
        "master:pebble",
        "slot:pebble/c1-trap-1",
        "slot:pebble/c1-incident-1",
        "question:pebble/c1-q1",
        "boss:sample-ogre",
        "boss-question:sample-ogre/p2-1",
    ] {
        assert!(found.contains(id), "{id} in {found}");
    }
}

#[test]
fn a_retired_id_is_never_reused() {
    let (old, new) = pair("ids-reused");
    write(&old, LEDGER, "question:pebble/c1-q1\n");
    write(&new, LEDGER, "question:pebble/c1-q1\n");
    assert_one(&run(&old, &new), &["question:pebble/c1-q1", "retired"]);
}

#[test]
fn the_ledger_is_append_only() {
    let (old, new) = pair("ids-ledger-shrinks");
    write(&old, LEDGER, "master:old-one\nmaster:old-two\n");
    write(&new, LEDGER, "master:old-two\n");
    assert_one(&run(&old, &new), &["master:old-one", "ledger"]);

    fs::remove_file(new.join(LEDGER)).unwrap();
    assert_eq!(run(&old, &new).problems.len(), 2);
}

#[test]
fn a_question_that_changes_type_fails() {
    let (old, new) = pair("ids-type");
    change(&new, MASTER, "\"bug\"", "\"complete\"");
    assert_one(
        &run(&old, &new),
        &["question:pebble/c1-q2", "bug", "complete"],
    );
}

#[test]
fn a_slot_that_turns_from_trap_into_incident_fails() {
    let (old, new) = pair("ids-slot-kind");
    change(&new, MASTER, "[[traps]]", "[[incidents]]");
    assert_one(
        &run(&old, &new),
        &["slot:pebble/c1-trap-1", "trap", "incident"],
    );
}

#[test]
fn a_question_that_only_moves_chapter_is_a_notice() {
    let (old, new) = pair("ids-chapter");
    change(&new, MASTER, "chapter = 1", "chapter = 2");
    let report = run(&old, &new);
    assert!(report.problems.is_empty(), "{:?}", messages(&report));
    assert_eq!(report.notices.len(), 1);
    assert!(report.notices[0].contains("question:pebble/c1-q1"));
}

#[test]
fn a_lesson_tree_has_masters_and_slots_and_skips_other_folders() {
    let test = fresh_dir("ids-lessons");
    let (old, new) = (test.join("old"), test.join("new"));
    for root in [&old, &new] {
        write(root, MASTER, LESSON);
    }
    // Neither exercises nor project incidents are masters.
    write(&old, "core/workshop/01-sum/meta.toml", "id = \"sum\"\n");
    write(&old, "project/incidents/x/meta.toml", "id = \"x\"\n");
    assert!(run(&old, &new).problems.is_empty());

    change(&new, MASTER, "c1-incident-9", "c1-incident-8");
    assert_one(&run(&old, &new), &["slot:pebble/c1-incident-9"]);
}

#[test]
fn a_master_that_moves_island_keeps_its_id() {
    let (old, new) = pair("ids-moved-island");
    fs::create_dir_all(new.join("core/other")).unwrap();
    fs::rename(
        new.join("core/sample/01-pebble"),
        new.join("core/other/04-pebble"),
    )
    .unwrap();
    assert!(run(&old, &new).problems.is_empty());
}

#[test]
fn a_bad_ledger_is_reported_without_quoting_it() {
    for (name, text) in [
        ("ids-ledger-junk", "some words that are not an id\n"),
        ("ids-ledger-prefix", "widget:some-words\n"),
        ("ids-ledger-order", "master:b\nmaster:a\n"),
        ("ids-ledger-twice", "master:a\nmaster:a\n"),
    ] {
        let (old, new) = pair(name);
        write(&new, LEDGER, text);
        let error = ids::check(&old, &new).unwrap_err();
        assert!(matches!(error, IdsError::Ledger { .. }), "{name}");
        assert!(!error.to_string().contains("words"), "{error}");
    }
}

#[test]
fn errors_never_quote_a_value_of_the_tree() {
    let (old, new) = pair("ids-private");
    for (from, to) in [
        ("\"c1-q1\"", "\"Secret words here\""),
        ("\"choice\"", "\"Secret words here\""),
        ("chapter = 1", "chapter = \"Secret words here\""),
    ] {
        write(&new, MASTER, QUIZ);
        change(&new, MASTER, from, to);
        let error = ids::check(&old, &new).unwrap_err().to_string();
        assert!(error.contains("meta.toml"), "{error}");
        assert!(!error.contains("Secret"), "{error}");
    }
}

#[test]
fn a_wrong_folder_does_not_pass_silently() {
    let (_, new) = pair("ids-wrong-folder");
    let empty = fresh_dir("ids-wrong-folder-empty");
    assert!(matches!(
        ids::check(&empty, &new),
        Err(IdsError::NoIds { .. })
    ));
    assert!(ids::check(&empty.join("absent"), &new).is_err());
    assert!(ids::check(&new, &empty.join("absent")).is_err());
}

#[test]
fn write_retired_adds_the_missing_lines_in_order() {
    let (old, new) = pair("ids-write");
    write(&new, LEDGER, "# kept comment\nmaster:zed\n");
    write(&old, LEDGER, "master:zed\n");
    change(&new, MASTER, "c1-q2", "c1-q3");
    change(&new, BOSS, "p2-1", "p2-2");

    assert_eq!(ids::write_retired(&old, &new).unwrap(), 2);
    assert_eq!(
        fs::read_to_string(new.join(LEDGER)).unwrap(),
        "# kept comment\nboss-question:sample-ogre/p2-1\nmaster:zed\nquestion:pebble/c1-q2\n"
    );
    assert!(run(&old, &new).problems.is_empty());
    assert_eq!(ids::write_retired(&old, &new).unwrap(), 0);
}
