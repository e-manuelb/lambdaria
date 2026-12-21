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

/// Tests sources and whether they have a top-level test (M4.5 Task 15).
/// One table, two readers: `check content`'s rule in Rust
/// (`tests/workshop.rs`) and the harness itself on the pinned CPython
/// (`tests/run.rs`) must both answer what the last column says, so neither
/// can change alone.
pub const TOP_LEVEL_TEST_CASES: [(&str, &str, bool); 18] = [
    ("a plain function", "def test_a():\n    pass\n", true),
    (
        "after other code",
        "import math\n\nX = {'a': [1, 2]}\n\ndef helper():\n    return 1\n\ndef test_a():\n    pass\n",
        true,
    ),
    (
        "decorated",
        "def same(f):\n    return f\n\n@same\ndef test_a():\n    pass\n",
        true,
    ),
    ("odd spacing", "def \t test_a ():\n    pass\n", true),
    (
        "after a docstring with quotes",
        "\"\"\"It's a \\\"\"\" quote.\"\"\"\ndef test_a():\n    pass\n",
        true,
    ),
    (
        "after a comment with a quote",
        "# don't stop here \"\"\"\ndef test_a():\n    pass\n",
        true,
    ),
    (
        "after a hash and a quote in strings",
        "A = '# \\' \"\"\"'\nB = r'\\''\ndef test_a():\n    pass\n",
        true,
    ),
    ("empty", "", false),
    ("only a helper", "def helper():\n    pass\n", false),
    (
        "a name that only starts alike",
        "def testing():\n    pass\n",
        false,
    ),
    (
        "a method",
        "class TestA:\n    def test_a(self):\n        pass\n",
        false,
    ),
    ("async", "async def test_a():\n    pass\n", false),
    (
        "inside an if",
        "if True:\n    def test_a():\n        pass\n",
        false,
    ),
    (
        "inside a for, a try and a with",
        "from contextlib import nullcontext\nfor _ in [1]:\n    def test_a():\n        pass\ntry:\n    def test_b():\n        pass\nfinally:\n    pass\nwith nullcontext():\n    def test_c():\n        pass\n",
        false,
    ),
    ("assigned", "test_a = lambda: None\n", false),
    ("imported", "from math import sqrt as test_a\n", false),
    (
        "in triple-quoted strings",
        "A = \"\"\"\ndef test_a():\n    pass\n\"\"\"\nB = '''\ndef test_b():\n    pass\n'''\n",
        false,
    ),
    ("in a comment", "# def test_a():\n#def test_b():\n", false),
];
