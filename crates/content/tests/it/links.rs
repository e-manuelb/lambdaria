//! A broken symlink in place of a content file is an error, never an absent
//! optional file (board row 1099).
#![cfg(unix)]

use std::fs;
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};

use crate::common;
use lambdaria_content::baseline::{GAPS_BASELINE, GapsBaseline, LENGTH_BASELINE, LengthBaseline};
use lambdaria_content::bias::{self, BIAS_BASELINE, MIDDLE_BASELINE};
use lambdaria_content::copied::{self, COPY_BASELINE};
use lambdaria_content::error::{ContentError, ErrorKind};
use lambdaria_content::ids::{self, LEDGER};
use lambdaria_content::parity::{self, PARITY_BASELINE};
use lambdaria_content::reading::PublisherAllowlist;
use lambdaria_content::{lesson, quiz};

/// A copy of the fixture tree `fixture` in a fresh folder.
fn copy(fixture: &str, name: &str) -> PathBuf {
    let root = common::fresh_dir(&format!("links-{name}"));
    common::copy_dir(&common::fixtures().join(fixture), &root);
    root
}

/// Puts a symlink to nothing at `path`, in place of the file there, if any.
fn break_link(path: &Path) {
    if path.exists() {
        fs::remove_file(path).unwrap();
    }
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    symlink("nowhere", path).unwrap();
}

/// Checks that exactly one error names `path`, and says that it could not
/// be read.
fn assert_unreadable(errors: &[ContentError], path: &Path) {
    let found: Vec<_> = errors.iter().filter(|error| error.path == path).collect();
    assert_eq!(found.len(), 1, "{errors:?}");
    assert!(matches!(found[0].kind, ErrorKind::Io(_)), "{errors:?}");
}

fn broken_in_content(fixture: &str, name: &str, relative: &str) {
    let root = copy(fixture, name);
    let path = root.join(relative);
    break_link(&path);
    let errors = lesson::load_tree(&root).expect_err("the broken link is refused");
    assert_unreadable(&errors, &path);
}

fn broken_in_quiz(name: &str, relative: &str) {
    let root = copy("quiz", name);
    let path = root.join(relative);
    break_link(&path);
    let errors = quiz::load_tree(&root).expect_err("the broken link is refused");
    assert_unreadable(&errors, &path);
}

// Book ch. 11 (tests): one test per kind of file, so a failure names it.
#[test]
fn a_broken_link_as_an_english_lesson() {
    broken_in_content(
        "content",
        "lesson-en",
        "core/networking/02-packet-loss/en.md",
    );
}

#[test]
fn a_broken_link_as_a_portuguese_lesson() {
    broken_in_content(
        "content",
        "lesson-pt",
        "core/networking/02-packet-loss/pt.md",
    );
}

// The island name, project and placeholder tests (and the ledger one below)
// pass even without the fix, since the folder walk already reports the link.
// They stay to hold that behavior.
#[test]
fn a_broken_link_as_an_english_island_name() {
    broken_in_content("content", "island-en", "core/networking/en.toml");
}

#[test]
fn a_broken_link_as_a_project_file() {
    broken_in_content("content", "project", "core/project.toml");
}

/// A folder with no island is a placeholder only when `track.toml` is absent.
#[test]
fn a_broken_link_as_the_track_file_of_a_placeholder() {
    broken_in_content("content", "placeholder", "rust/track.toml");
}

#[test]
fn a_broken_link_as_an_incident_text() {
    broken_in_content("content", "incident", "project/incidents/retry-storm/en.md");
}

#[test]
fn a_broken_link_as_an_exercise_file() {
    broken_in_content(
        "python-content",
        "exercise",
        "python/workshop/01-ticket-total/en.md",
    );
}

#[test]
fn a_broken_link_as_an_english_quiz_text() {
    broken_in_quiz("quiz-en", "core/networking/02-packet-loss/en.toml");
}

#[test]
fn a_broken_link_as_a_quiz_meta_file() {
    broken_in_quiz("quiz-meta", "core/networking/02-packet-loss/meta.toml");
}

#[test]
fn a_broken_link_as_the_length_baseline() {
    let root = copy("quiz", "length");
    let path = root.join(LENGTH_BASELINE);
    break_link(&path);
    let errors = LengthBaseline::load(&root).expect_err("the broken link is refused");
    assert_unreadable(&errors, &path);
}

#[test]
fn a_broken_link_as_the_gaps_baseline() {
    let root = copy("quiz", "gaps");
    let path = root.join(GAPS_BASELINE);
    break_link(&path);
    let errors = GapsBaseline::load(&root).expect_err("the broken link is refused");
    assert_unreadable(&errors, &path);
}

/// The baselines that a gate reads after both trees have loaded.
#[test]
fn a_broken_link_as_a_gate_baseline() {
    let content = lesson::load_tree(&common::fixtures().join("content")).unwrap();
    for (index, file) in [
        BIAS_BASELINE,
        MIDDLE_BASELINE,
        COPY_BASELINE,
        PARITY_BASELINE,
    ]
    .into_iter()
    .enumerate()
    {
        let root = copy("quiz", &format!("gate-{index}"));
        let path = root.join(file);
        break_link(&path);
        let quiz = quiz::load_tree(&root).unwrap();
        let report = match file {
            COPY_BASELINE => copied::check(&content, &quiz),
            PARITY_BASELINE => parity::check(&content, &quiz),
            _ => bias::check(&quiz, &bias::chapter_tracks(&content)),
        };
        assert_unreadable(&report.errors, &path);
    }
}

#[test]
fn a_broken_link_as_the_publisher_allowlist() {
    let root = common::fresh_dir("links-allowlist");
    let path = root.join("publisher-allowlist.txt");
    break_link(&path);
    let error = PublisherAllowlist::load(&root).expect_err("the broken link is refused");
    assert_unreadable(&[error], &path);
}

#[test]
fn a_broken_link_as_the_retired_ids_ledger() {
    let previous = copy("quiz", "ledger-previous");
    let new = common::fresh_dir("links-ledger-new");
    let path = new.join(LEDGER);
    break_link(&path);
    let error = ids::check(&previous, &new).expect_err("the broken link is refused");
    // This passes without the fix too.
    // The walk of the tree's root may see the link before the ledger is
    // read, so only the path in the message is fixed.
    let message = error.to_string();
    assert!(message.contains(&path.display().to_string()), "{message}");
}

/// The folder walk and the reader both see this link, and one of the two
/// errors is dropped.
#[test]
fn a_broken_link_as_an_island_file_is_one_error() {
    let root = copy("content", "island-file");
    let path = root.join("core/networking/island.toml");
    break_link(&path);
    let errors = lesson::load_tree(&root).expect_err("the broken link is refused");
    assert_eq!(errors.len(), 1, "{errors:?}");
    assert_unreadable(&errors, &path);
}

/// No folder walk lists a master's files, so only the reader can report this.
#[test]
fn a_broken_link_as_a_master_meta_file() {
    broken_in_content(
        "content",
        "master-meta",
        "core/networking/02-packet-loss/meta.toml",
    );
}

/// A lookup that fails for another reason than "not found" is not an absent
/// file either.
// Book ch. 9 (`ErrorKind`): a path below a regular file fails with "not a
// directory", which says nothing about the file being absent.
#[test]
fn a_failed_lookup_is_not_an_absent_file() {
    let root = common::fresh_dir("links-not-a-folder").join("file");
    fs::write(&root, "").unwrap();
    let error = PublisherAllowlist::load(&root).expect_err("the lookup fails");
    assert_unreadable(&[error], &root.join("publisher-allowlist.txt"));
}

#[test]
fn a_link_to_a_real_file_is_read() {
    let root = copy("content", "valid");
    let path = root.join("core/networking/02-packet-loss/en.md");
    let target = root.join("packet-loss-en.md");
    fs::rename(&path, &target).unwrap();
    symlink(&target, &path).unwrap();
    lesson::load_tree(&root).expect("the link is followed");
}
