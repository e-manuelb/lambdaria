//! Helpers shared by the integration tests of this crate.
//!
// Book ch. 11 (test organization): files directly in `tests/` are each
// compiled as their own test crate. A helper module lives in
// `tests/common/mod.rs` instead, so Cargo does not run it as a test crate,
// and each test file that needs it says `mod common;`.
//
// Each test crate uses only some of these helpers; without this `allow`, the
// unused ones would be dead-code warnings in that crate.
#![allow(dead_code)]

use std::fs;
use std::path::{Path, PathBuf};

/// The `tests/fixtures` folder.
pub fn fixtures() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures")
}

pub fn copy_dir(from: &Path, to: &Path) {
    fs::create_dir_all(to).unwrap();
    for entry in fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        let target = to.join(entry.file_name());
        if entry.file_type().unwrap().is_dir() {
            copy_dir(&entry.path(), &target);
        } else {
            fs::copy(entry.path(), target).unwrap();
        }
    }
}

/// An empty folder named after the test, in Cargo's temporary folder for
/// integration tests.
pub fn fresh_dir(name: &str) -> PathBuf {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    if root.exists() {
        fs::remove_dir_all(&root).unwrap();
    }
    fs::create_dir_all(&root).unwrap();
    root
}

/// Replaces the first `from` in the file with `to`; fails if it is absent.
pub fn edit(path: &Path, from: &str, to: &str) {
    let text = fs::read_to_string(path).unwrap();
    assert!(text.contains(from), "{from:?} not in {}", path.display());
    fs::write(path, text.replacen(from, to, 1)).unwrap();
}

/// The line, from 1, of the first line of `path` that contains `needle`.
pub fn line_of(path: &Path, needle: &str) -> usize {
    let text = fs::read_to_string(path).unwrap();
    text.lines().position(|line| line.contains(needle)).unwrap() + 1
}
