//! A regular file where a folder is expected is refused, so no content is
//! left out in silence (board row 1093).

use std::fs;
use std::path::{Path, PathBuf};

use crate::common;
use lambdaria_content::error::{ContentError, ErrorKind};
use lambdaria_content::{lesson, quiz};

/// A copy of the fixture tree `fixture` in a fresh folder.
fn copy(fixture: &str, name: &str) -> PathBuf {
    let root = common::fresh_dir(&format!("folders-{name}"));
    common::copy_dir(&common::fixtures().join(fixture), &root);
    root
}

/// Puts a regular file at `path`, in place of the folder there, if any.
fn put_file(path: &Path) {
    if path.is_dir() {
        fs::remove_dir_all(path).unwrap();
    }
    fs::write(path, "not a folder\n").unwrap();
}

/// Checks that the one error is the file at `path`.
fn assert_only_refused(errors: Vec<ContentError>, path: &Path) {
    assert_eq!(errors.len(), 1, "{errors:?}");
    assert_eq!(errors[0].path, path);
    assert!(matches!(errors[0].kind, ErrorKind::Naming(_)), "{errors:?}");
}

fn refused_in_content(fixture: &str, name: &str, relative: &str) {
    let root = copy(fixture, name);
    let path = root.join(relative);
    put_file(&path);
    let errors = lesson::load_tree(&root).expect_err("the file is refused");
    assert_only_refused(errors, &path);
}

fn refused_in_quiz(name: &str, relative: &str) {
    let root = copy("quiz", name);
    let path = root.join(relative);
    put_file(&path);
    let errors = quiz::load_tree(&root).expect_err("the file is refused");
    assert_only_refused(errors, &path);
}

// Book ch. 11 (tests): one test per folder level, so a failure names it.
#[test]
fn a_file_in_place_of_a_track_is_an_error() {
    refused_in_content("content", "track", "core");
}

#[test]
fn a_file_in_place_of_an_island_is_an_error() {
    refused_in_content("content", "island", "core/networking");
}

#[test]
fn a_file_in_place_of_a_master_is_an_error() {
    refused_in_content("content", "master", "core/networking/02-packet-loss");
}

#[test]
fn a_file_in_place_of_a_workshop_is_an_error() {
    refused_in_content("python-content", "workshop", "python/workshop");
}

#[test]
fn a_file_in_place_of_an_exercise_is_an_error() {
    refused_in_content(
        "python-content",
        "exercise",
        "python/workshop/01-ticket-total",
    );
}

/// Unlike a track folder, `workshop/` holds folders only.
#[test]
fn any_file_in_a_workshop_is_an_error() {
    refused_in_content(
        "python-content",
        "workshop-notes",
        "python/workshop/notes.txt",
    );
}

#[test]
fn a_file_in_place_of_a_quiz_track_is_an_error() {
    refused_in_quiz("quiz-track", "core");
}

#[test]
fn a_file_in_place_of_a_quiz_island_is_an_error() {
    refused_in_quiz("quiz-island", "core/networking");
}

#[test]
fn a_file_in_place_of_a_quiz_master_is_an_error() {
    refused_in_quiz("quiz-master", "core/networking/02-packet-loss");
}

#[test]
fn a_file_in_place_of_bosses_is_an_error() {
    refused_in_quiz("quiz-bosses", "bosses");
}

#[test]
fn a_file_in_place_of_a_boss_is_an_error() {
    refused_in_quiz("quiz-boss", "bosses/lag-wraith");
}

#[test]
fn a_file_in_place_of_checks_is_an_error() {
    refused_in_quiz("quiz-checks", "checks");
}

#[test]
fn hidden_files_and_documents_are_accepted() {
    let content = copy("python-content", "stray-content");
    for file in [
        "LICENSE",
        "notes.txt",
        "python/.gitkeep",
        "python/README.md",
        "python/python-basics/.DS_Store",
        "python/python-basics/README.md",
        "python/workshop/.DS_Store",
    ] {
        fs::write(content.join(file), "stray\n").unwrap();
    }
    lesson::load_tree(&content).expect("the lesson tree loads");

    let quiz_root = copy("quiz", "stray-quiz");
    for file in [
        "LICENSE",
        "README.md",
        "bosses/.gitkeep",
        "bosses/README.md",
        "core/.gitkeep",
        "core/README.md",
        "core/networking/.DS_Store",
        "core/networking/README.md",
    ] {
        fs::write(quiz_root.join(file), "stray\n").unwrap();
    }
    quiz::load_tree(&quiz_root).expect("the quiz tree loads");
}
