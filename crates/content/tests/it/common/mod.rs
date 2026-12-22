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

use lambdaria_content::error::Unreadable;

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
/// (`tests/it/workshop.rs`) and the harness itself on the pinned CPython
/// (`tests/it/run.rs`) must both answer what the last column says, so neither
/// can change alone. What the check refuses to read is in
/// [`UNREADABLE_CASES`].
pub const TOP_LEVEL_TEST_CASES: &[(&str, &str, bool)] = &[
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
    (
        "CRLF line ends",
        "X = 1\r\ndef test_a():\r\n    pass\r\n",
        true,
    ),
    (
        "lone CR line ends",
        "X = 1\rdef test_a():\r    pass\r",
        true,
    ),
    (
        "a comment ended by a lone CR",
        "# a comment\rdef test_a():\r    pass\r",
        true,
    ),
    (
        "a string continued before a CRLF",
        "X = 'a\\\r\ndef test_a(): \\\r\n'\r\n",
        false,
    ),
    (
        "a test after a string continued before a CRLF",
        "X = 'a\\\r\nb'\r\ndef test_a():\r\n    pass\r\n",
        true,
    ),
    (
        "a form feed before def",
        "X = 1\n\u{c}def test_a():\n    pass\n",
        true,
    ),
    (
        "a form feed after the indentation, which it cancels",
        "X = 1\n    \u{c}def test_a():\n    pass\n",
        true,
    ),
    (
        "a form feed before the indentation of a method",
        "class A:\n\u{c}    def test_a(self):\n        pass\n",
        false,
    ),
    (
        "a form feed after def",
        "def\u{c}test_a():\n    pass\n",
        true,
    ),
    (
        "def, a backslash and the name on the next line",
        "def \\\ntest_a():\n    pass\n",
        true,
    ),
    (
        "def, a backslash and the name on the next line, CRLF",
        "def\\\r\n  test_a():\r\n    pass\r\n",
        true,
    ),
    (
        "async, a backslash and def on the next line",
        "async \\\ndef test_a():\n    pass\n",
        false,
    ),
    (
        "a backslash at the end of a line of code",
        "X = 1 + \\\n    2\nassert X == 3, \\\n    'sum'\ndef test_a():\n    pass\n",
        true,
    ),
    (
        "a backslash at the end of a comment",
        "# a comment \\\ndef test_a():\n    pass\n",
        true,
    ),
    (
        "non-ASCII text in strings, comments and names",
        "# preço é ótimo\nX = 'ação 😀 ｔest_'\ndef média():\n    '''Média.'''\ndef test_ação():\n    pass\n",
        true,
    ),
    (
        "a full-width name and then a plain test",
        "def ｔest_b():\n    pass\ndef test_a():\n    pass\n",
        true,
    ),
    ("only a non-ASCII helper", "def média():\n    pass\n", false),
    (
        "a plain f-string",
        "X = 1\nY = f'{X} and {X!r:>10} and {X:#x}, {{braces}} {{\\''\ndef test_a():\n    pass\n",
        true,
    ),
    (
        "an f-string with a string in its braces",
        "D = {'a': 1}\nX = f\"{D['a']} {D[\"a\"]} {D.get('b', '')}\"\ndef test_a():\n    pass\n",
        true,
    ),
    (
        "an f-string with nested braces",
        "W = 5\nX = f'{W:{W}} {W:>{W}.{W}f} {[W][0:1]} { {W: 1}[W] }'\ndef test_a():\n    pass\n",
        true,
    ),
    (
        "an f-string with a quote as text",
        "X = f\"it's {1} o'clock\" rf'\\'{1}\\{2}'\ndef test_a():\n    pass\n",
        true,
    ),
    (
        "triple quotes as text in the braces of an f-string",
        "X = f\"{\"'''\"}\"\ndef test_a():\n    pass\n",
        true,
    ),
    (
        "a triple-quoted f-string",
        "X = f'''\ndef test_a():\n    {1}\n    {\n        2\n    }\n'''\n",
        false,
    ),
    (
        "a test after a triple-quoted f-string",
        "X = F\"\"\"\n'{1}' \"{2}\" \\N{BULLET}\n\"\"\"\ndef test_a():\n    pass\n",
        true,
    ),
    (
        "a plain string after a keyword that ends in f",
        "X = 1 if'{'else 2\ndef test_a():\n    pass\n",
        true,
    ),
    (
        "a plain string with braces and quotes",
        "X = '{\"' + r\"{'\"\ndef test_a():\n    pass\n",
        true,
    ),
];

/// What the harness answers for a source of [`UNREADABLE_CASES`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Harness {
    HasTest,
    NoTest,
    SyntaxError,
}

/// Tests sources that the check refuses because it does not read them: what
/// the harness answers, then the line and the construct the check names.
pub const UNREADABLE_CASES: &[(&str, &str, Harness, usize, Unreadable)] = &[
    (
        "a byte order mark",
        "\u{feff}def test_a():\n    pass\n",
        Harness::SyntaxError,
        1,
        Unreadable::ByteOrderMark,
    ),
    (
        "a triple quote in the braces of an f-string",
        "X = f\"{'''\ndef test_a():\n'''}\"\n",
        Harness::NoTest,
        1,
        Unreadable::FormatString,
    ),
    (
        "a triple quote in nested f-strings",
        "X = f\"{f'{\"\"\"\ndef test_a():\n\"\"\"}'}\"\n",
        Harness::NoTest,
        1,
        Unreadable::FormatString,
    ),
    (
        "a triple quote in an f-string, then a test",
        "X = 1\nY = f\"{'''\n'''}\"\ndef test_a():\n    pass\n",
        Harness::HasTest,
        2,
        Unreadable::FormatString,
    ),
    (
        "a nested f-string with braces",
        "X = f\"{f'{1}'}\"\ndef test_a():\n    pass\n",
        Harness::HasTest,
        1,
        Unreadable::FormatString,
    ),
    (
        "a backslash in the braces of an f-string",
        "X = f\"{'\\''}\"\ndef test_a():\n    pass\n",
        Harness::HasTest,
        1,
        Unreadable::FormatString,
    ),
    (
        "a comment in the braces of an f-string",
        "X = f'''{\n    1 # '''\n}'''\ndef test_a():\n    pass\n",
        Harness::HasTest,
        2,
        Unreadable::FormatString,
    ),
    (
        "a quote in the format of an f-string",
        "X = f\"{1:'>5}\"\ndef test_a():\n    pass\n",
        Harness::HasTest,
        1,
        Unreadable::FormatString,
    ),
    (
        "a triple quote in a t-string",
        "X = t\"{'''\ndef test_a():\n'''}\"\n",
        Harness::NoTest,
        1,
        Unreadable::FormatString,
    ),
    (
        "an indented line with only a backslash",
        "class A:\n    X = 1\n    \\\ndef test_a(): pass\n",
        Harness::NoTest,
        3,
        Unreadable::BlankContinuation,
    ),
    (
        "a line with only a backslash",
        "\\\ndef test_a():\n    pass\n",
        Harness::HasTest,
        1,
        Unreadable::BlankContinuation,
    ),
    (
        "a full-width name",
        "X = 1\ndef ｔｅｓｔ＿a():\n    pass\n",
        Harness::HasTest,
        2,
        Unreadable::FunctionName,
    ),
    (
        "one full-width letter in a name",
        "def tesｔ_a():\n    pass\n",
        Harness::HasTest,
        1,
        Unreadable::FunctionName,
    ),
];
