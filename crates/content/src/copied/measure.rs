//! The two measures of the copy gate, with no knowledge of the content
//! trees: how close a piece of code is to a lesson program, and how long a
//! run of words a text shares with a lesson line.

use std::collections::{HashMap, HashSet};

/// Code shorter than this, in tokens, looks like any other code: a loop
/// header or a single call proves no copy.
pub const MIN_CODE_TOKENS: usize = 20;
/// Code at least this similar to a lesson program, in percent, is a copy.
pub const CODE_PERCENT: usize = 90;
/// A run of this many words from one lesson line is a copy.
pub const TEXT_RUN: usize = 10;
/// A shorter run also is one when it is nearly the whole field:
/// at least this many words...
pub const SHORT_RUN: usize = 6;
/// ...covering at least this much of the field, in percent.
pub const SHORT_PERCENT: usize = 90;

/// Words that are part of a language, not names somebody chose. Every other
/// bare name is read as the same token, so renaming variables hides nothing.
const KEYWORDS: [&str; 59] = [
    "if",
    "else",
    "for",
    "while",
    "return",
    "def",
    "class",
    "import",
    "from",
    "in",
    "not",
    "and",
    "or",
    "is",
    "none",
    "true",
    "false",
    "lambda",
    "yield",
    "break",
    "continue",
    "pass",
    "with",
    "as",
    "try",
    "except",
    "raise",
    "func",
    "var",
    "const",
    "type",
    "struct",
    "range",
    "map",
    "package",
    "chan",
    "go",
    "defer",
    "switch",
    "case",
    "let",
    "function",
    "new",
    "of",
    "typeof",
    "this",
    "async",
    "await",
    "interface",
    "null",
    "undefined",
    "nil",
    "len",
    "append",
    "make",
    "int",
    "string",
    "float",
    "bool",
];

/// Two-to-four character operators, longest first so `>>>` wins over `>>`.
const OPERATORS: [&str; 22] = [
    "===", "!==", ">>>>", ">>>", "==", "!=", "<=", ">=", "&&", "||", "++", "--", "+=", "-=", "*=",
    "/=", ":=", "->", "=>", "<<", ">>", "**",
];

/// Whether `lang` starts a comment with `#`; the others use `//`.
pub fn hash_comments(lang: &str) -> bool {
    matches!(
        lang,
        "python" | "py" | "bash" | "sh" | "shell" | "ruby" | "toml" | "yaml"
    )
}

/// The tokens of one line, and the text of each comment in it.
// Book ch. 10 (lifetimes): the comments are slices of the program, so they
// live as long as it does; nothing is copied.
pub type Line<'a> = (Vec<String>, Vec<&'a str>);

/// A comment or multi-line string that is still open.
#[derive(Clone, Copy)]
struct Open {
    close: &'static str,
    /// Its text is a comment, not part of the program.
    comment: bool,
    /// Line and byte where it opened.
    at: (usize, usize),
}

/// Reads a program line by line into tokens.
///
/// Renamed copies are the common case, so bare names become `ID`, numbers
/// `N` and strings `S`. A name after a `.` (a method or a field) is kept:
/// it is part of what the code does.
struct Tokenizer<'l> {
    lang: &'l str,
    // Book ch. 6 (`Option`): `None` means the next line starts as plain code.
    open: Option<Open>,
    /// Openings that never closed, so were not openings at all.
    ignored: HashSet<(usize, usize)>,
}

impl Tokenizer<'_> {
    fn line<'a>(&mut self, number: usize, line: &'a str) -> Line<'a> {
        let hash = hash_comments(self.lang);
        let python = matches!(self.lang, "python" | "py");
        let shell = matches!(self.lang, "bash" | "sh" | "shell");
        let marker = if hash { "#" } else { "//" };
        let mut tokens: Vec<String> = Vec::new();
        let mut comments = Vec::new();
        // Book ch. 8 (strings): a `&str` can only be cut at character
        // borders, so the scan moves `rest` forward by whole characters.
        let mut rest = line.trim_start();
        while let Some(first) = rest.chars().next() {
            if let Some(open) = self.open {
                let end = closing(rest, open.close);
                if open.comment {
                    comments.push(comment_text(&rest[..end.unwrap_or(rest.len())]));
                }
                let Some(end) = end else { break };
                self.open = None;
                rest = rest[end + open.close.len()..].trim_start();
                continue;
            }
            // In shell, `${#x}`, `$#` and `a#b` hold no comment: `#` opens
            // one only where a word starts.
            // Book ch. 8 (strings): `next_back` reads the last character.
            let starts_word = line[..line.len() - rest.len()]
                .chars()
                .next_back()
                .is_none_or(|c| c.is_whitespace() || ";&|()<>".contains(c));
            if (!shell || starts_word)
                && let Some(comment) = rest.strip_prefix(marker)
            {
                comments.push(comment.trim());
                break;
            }
            let at = (number, line.len() - rest.len());
            let may_open = !self.ignored.contains(&at);
            // A Python string that starts a line is a docstring.
            let docstring = python && tokens.is_empty();
            let quoted = if docstring {
                rest.strip_prefix(['r', 'R']).unwrap_or(rest)
            } else {
                rest
            };
            let triple = ["\"\"\"", "'''"]
                .into_iter()
                .find(|close| (python || !hash) && quoted.starts_with(close))
                .filter(|_| may_open);
            // Strings are read first, so a `/*` inside one opens nothing.
            // `[/*]` is a set of characters in a regular expression.
            let length = if may_open
                && !hash
                && rest.starts_with("/*")
                && !(rest.starts_with("/*]") && tokens.last().is_some_and(|last| last == "["))
            {
                self.open = Some(Open {
                    close: "*/",
                    comment: true,
                    at,
                });
                2
            } else if let Some(close) = triple {
                if !docstring {
                    tokens.push("S".to_string());
                }
                self.open = Some(Open {
                    close,
                    comment: docstring,
                    at,
                });
                rest.len() - quoted.len() + close.len()
            } else if matches!(first, '"' | '\'' | '`')
                // A Go raw string has no escapes: `C:\` is closed.
                && let Some(length) = string_length(rest, first, self.lang != "go" || first != '`')
            {
                tokens.push("S".to_string());
                length
            } else if first == '`' && !hash && may_open {
                tokens.push("S".to_string());
                self.open = Some(Open {
                    close: "`",
                    comment: false,
                    at,
                });
                1
            } else if first == '\\' {
                // Outside a string this is a regular expression, where the
                // next character is literal: `\/*` opens no comment.
                let taken: Vec<char> = rest.chars().take(2).collect();
                tokens.extend(taken.iter().map(char::to_string));
                taken.iter().map(|c| c.len_utf8()).sum()
            } else if first.is_alphabetic() || first == '_' {
                let length = run_length(rest, |c| c.is_alphanumeric() || c == '_');
                let name = &rest[..length];
                let kept =
                    KEYWORDS.contains(&name) || tokens.last().is_some_and(|last| last == ".");
                tokens.push(if kept { name } else { "ID" }.to_string());
                length
            } else if first.is_ascii_digit() {
                tokens.push("N".to_string());
                run_length(rest, |c| c.is_ascii_digit() || c == '_' || c == '.')
            } else if let Some(operator) = OPERATORS.iter().find(|op| rest.starts_with(**op)) {
                tokens.push(operator.to_string());
                operator.len()
            } else {
                // A `;` is style in the languages that allow leaving it out.
                if first != ';' {
                    tokens.push(first.to_string());
                }
                first.len_utf8()
            };
            rest = rest[length..].trim_start();
        }
        comments.retain(|comment| !comment.is_empty());
        (tokens, comments)
    }
}

/// A comment's words, without the decoration of a `/** */` block.
fn comment_text(text: &str) -> &str {
    text.trim().trim_start_matches('*').trim()
}

/// Every line of a program written in `lang`. A comment or string that is
/// still open at the end was a mistake of this simple reader (a regular
/// expression, a raw string), so the program is read again without it:
/// losing real code would let a copy pass.
// Book ch. 8 (hash sets): the openings to ignore are only asked "is it in?".
pub fn tokenize<'a>(code: &'a str, lang: &str) -> Vec<Line<'a>> {
    let mut ignored = HashSet::new();
    loop {
        let mut tokenizer = Tokenizer {
            lang,
            open: None,
            ignored,
        };
        let lines = code
            .lines()
            .enumerate()
            .map(|(number, line)| tokenizer.line(number, line))
            .collect();
        let Some(open) = tokenizer.open else {
            return lines;
        };
        ignored = tokenizer.ignored;
        ignored.insert(open.at);
    }
}

/// The tokens of a whole piece of code, comments dropped.
pub fn program_tokens(code: &str, lang: &str) -> Vec<String> {
    tokenize(code, lang)
        .into_iter()
        .flat_map(|line| line.0)
        .collect()
}

/// Where `close` first appears in `text` without a `\` before it.
fn closing(text: &str, close: &str) -> Option<usize> {
    text.match_indices(close)
        .map(|(index, _)| index)
        .find(|&index| close == "*/" || close == "`" || !text[..index].ends_with('\\'))
}

/// The bytes of the run of characters at the start of `text` that pass.
// Book ch. 13 (closures): `keep` is any closure or function from a `char`
// to a `bool`; `impl Fn` lets each caller pass its own rule.
fn run_length(text: &str, keep: impl Fn(char) -> bool) -> usize {
    text.find(|c| !keep(c)).unwrap_or(text.len())
}

/// The bytes of the string literal that opens `text`; `None` when the line
/// never closes it (a Rust lifetime, say).
fn string_length(text: &str, quote: char, escapes: bool) -> Option<usize> {
    let mut escaped = false;
    for (index, c) in text.char_indices().skip(1) {
        if escaped {
            escaped = false;
        } else if c == '\\' && escapes {
            escaped = true;
        } else if c == quote {
            return Some(index + c.len_utf8());
        }
    }
    None
}

/// The closest a stretch of `program` comes to `code`, in percent of the
/// length of `code`, and the index in `program` where that stretch ends.
/// `None` when `code` is too short to judge or nothing reaches
/// `CODE_PERCENT`.
pub fn code_similarity(code: &[String], program: &[String]) -> Option<(usize, usize)> {
    let n = code.len();
    if n < MIN_CODE_TOKENS {
        return None;
    }
    // Each edit can break at most one token of `code`, so a program that
    // does not even hold enough of its tokens cannot reach the limit. This
    // cheap count skips almost every pair.
    // Book ch. 8 (hash maps): the entry API counts repeats.
    let mut available: HashMap<&str, usize> = HashMap::new();
    for token in program {
        *available.entry(token).or_default() += 1;
    }
    let shared = code
        .iter()
        .filter(|token| match available.get_mut(token.as_str()) {
            Some(left) if *left > 0 => {
                *left -= 1;
                true
            }
            _ => false,
        })
        .count();
    if shared * 100 < CODE_PERCENT * n {
        return None;
    }
    // Edit distance between `code` and the best stretch of `program`: the
    // first row of the usual table is all zeros (start anywhere), and the
    // answer is the smallest value in the last row (end anywhere).
    let mut column: Vec<usize> = (0..=n).collect();
    let (mut best, mut end) = (n, 0);
    for (position, token) in program.iter().enumerate() {
        let mut diagonal = column[0];
        for i in 1..=n {
            let substitute = diagonal + usize::from(code[i - 1] != *token);
            diagonal = column[i];
            column[i] = substitute.min(column[i] + 1).min(column[i - 1] + 1);
        }
        if column[n] < best {
            (best, end) = (column[n], position);
        }
    }
    let percent = (n - best) * 100 / n;
    (percent >= CODE_PERCENT).then_some((percent, end))
}

/// Labels rustc puts under the code of a borrow error.
const BORROW_LABELS: [&str; 4] = [
    "borrow later used here",
    "first borrow later used here",
    "immutable borrow later used here",
    "mutable borrow later used here",
];

/// `text` without the lines that rustc words the same way in any report, so
/// sharing them with a lesson proves no copy.
// Book ch. 13 (iterators): `filter` keeps the lines the closure accepts.
pub fn without_compiler_lines(text: &str) -> String {
    text.lines()
        .filter(|line| !is_compiler_line(line))
        .collect::<Vec<_>>()
        .join("\n")
}

/// Only whole lines count: the same words inside a sentence, or after code,
/// are still compared.
fn is_compiler_line(line: &str) -> bool {
    let line = line.trim();
    if let Some(gutter) = line.strip_prefix('|') {
        // Book ch. 8 (strings): an array of `char`s is a pattern too, so
        // this cuts the gutter and the underline before the label.
        let label = gutter.trim_start_matches([' ', '|', '_', '-', '^']);
        return BORROW_LABELS.contains(&label);
    }
    if let Some(codes) = line
        .strip_prefix("Some errors have detailed explanations: ")
        .and_then(|rest| rest.strip_suffix('.'))
    {
        return codes.split(", ").all(is_error_code);
    }
    ["this error", "an error"].iter().any(|which| {
        line.strip_prefix("For more information about ")
            .and_then(|rest| rest.strip_prefix(which))
            .and_then(|rest| rest.strip_prefix(", try `rustc --explain "))
            .and_then(|rest| rest.strip_suffix("`."))
            .is_some_and(is_error_code)
    })
}

/// An error code such as `E0502`.
fn is_error_code(code: &str) -> bool {
    code.strip_prefix('E')
        .is_some_and(|digits| digits.len() == 4 && digits.bytes().all(|b| b.is_ascii_digit()))
}

/// The words of a text, lowercased, without punctuation.
// Book ch. 13 (iterators): `split`, `filter` and `map` are lazy; `collect`
// runs them.
pub fn words(text: &str) -> Vec<String> {
    text.split(|c: char| !c.is_alphanumeric())
        .filter(|word| !word.is_empty())
        .map(str::to_lowercase)
        .collect()
}

/// The lines of a lesson, indexed by every `SHORT_RUN` words in a row, so a
/// text is compared only where it can match.
#[derive(Debug, Default)]
pub struct Lines {
    lines: Vec<Vec<String>>,
    /// Run of words → (line, position in the line) of each place it starts.
    starts: HashMap<Vec<String>, Vec<(usize, usize)>>,
}

impl Lines {
    /// Adds one line; returns its number in this index, from 0.
    pub fn push(&mut self, words: Vec<String>) -> usize {
        let line = self.lines.len();
        for (position, run) in words.windows(SHORT_RUN).enumerate() {
            self.starts
                .entry(run.to_vec())
                .or_default()
                .push((line, position));
        }
        self.lines.push(words);
        line
    }

    /// Whether `field` is copied from one of the lines: the share of its
    /// words in the longest shared run, in percent, and that line. With
    /// `short` off, only a run of `TEXT_RUN` words counts.
    pub fn copied(&self, field: &[String], short: bool) -> Option<(usize, usize)> {
        let mut longest: Option<(usize, usize)> = None;
        for (at, run) in field.windows(SHORT_RUN).enumerate() {
            // Book ch. 8 (hash maps): a map keyed by `Vec<String>` can be
            // asked with a slice, so no new vector is built to look up.
            for &(line, position) in self.starts.get(run).into_iter().flatten() {
                let length = field[at..]
                    .iter()
                    .zip(&self.lines[line][position..])
                    .take_while(|(a, b)| a == b)
                    .count();
                if longest.is_none_or(|(best, _)| length > best) {
                    longest = Some((length, line));
                }
            }
        }
        let (length, line) = longest?;
        let percent = length * 100 / field.len();
        (length >= TEXT_RUN || (short && percent >= SHORT_PERCENT)).then_some((percent, line))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use super::program_tokens as tokens;

    #[test]
    fn renaming_keeps_the_tokens_and_methods_stay() {
        assert_eq!(
            tokens("total += box.weigh(\"a\", 3); // sum", "java"),
            tokens("sum += crate.weigh(\"b\", 40)", "java"),
        );
        assert_ne!(tokens("a.push(1)", "java"), tokens("a.pop(1)", "java"));
        assert_eq!(tokenize("x = 7 // 2  # half", "python")[0].1, ["half"]);
    }

    #[test]
    fn block_comments_are_dropped_across_lines() {
        let plain = tokens("int a = 1;\nint b = a + 2;", "java");
        let padded =
            "/** Adds.\n * Two numbers.\n */\nint /* one */ a = 1; /*\nmore */\nint b = a + 2;";
        assert_eq!(tokens(padded, "java"), plain);
        let lines = tokenize("/** Adds.\n * Two numbers. */ x", "java");
        assert_eq!(lines[0].1, ["Adds."]);
        assert_eq!(lines[1].1, ["Two numbers."]);
    }

    #[test]
    fn a_comment_opener_inside_a_string_opens_nothing() {
        for code in [
            "a = \"/*\";\nb = 2;",
            "a = `\n/* text\n`;\nb = 2;",
            "a = \"\"\"\n/* text\n\"\"\";\nb = 2;",
            "a = /\\/*$/;\nb = 2;",
        ] {
            let found = tokens(code, "js");
            assert!(
                found.ends_with(&["ID".into(), "=".into(), "N".into()]),
                "{found:?}"
            );
        }
    }

    #[test]
    fn code_is_not_lost_after_what_only_looks_like_an_opening() {
        let last: Vec<String> = ["ID", "=", "N"].map(String::from).to_vec();
        for (lang, code) in [
            ("js", "a = /[/*]/;\nb = 2;\n/* real */"),
            ("js", "a = x.split(/a[/*]b/);\nb = 2;"),
            ("rust", "let a = r#\"\n \" /* \n\"#;\nb = 2;"),
            ("csharp", "a = @\"\n/* text\n\";\nb = 2;"),
            ("go", "a = `C:\\`\nb = 2;"),
            ("go", "a = `C:\\`\nc = 3;\nd = `x`\nb = 2;"),
            ("js", "a = `x ${ `y` } /*`;\nb = 2;"),
        ] {
            let found = tokens(code, lang);
            assert!(found.ends_with(&last), "{lang}: {code} -> {found:?}");
        }
    }

    #[test]
    fn python_docstrings_are_comments() {
        let plain = tokens("def f(a):\n    return a", "python");
        let padded = "\"\"\"Module.\nMore words.\n\"\"\"\ndef f(a):\n    '''One line.'''\n    r\"\"\"Raw\n    text\"\"\"\n    return a";
        assert_eq!(tokens(padded, "python"), plain);
        let lines = tokenize("\"\"\"Module.\nMore words.\"\"\"", "python");
        assert_eq!(lines[0].1, ["Module."]);
        assert_eq!(lines[1].1, ["More words."]);
        // A string that is a value stays a string.
        assert_eq!(tokens("x = \"\"\"a\nb\"\"\"", "python"), ["ID", "=", "S"]);
    }

    #[test]
    fn standard_compiler_lines_are_dropped() {
        for line in [
            "For more information about this error, try `rustc --explain E0000`.",
            "For more information about an error, try `rustc --explain E0000`.",
            "Some errors have detailed explanations: E0000, E0001.",
            "   |     ---- borrow later used here",
            "   |     ---- first borrow later used here",
            "   |     ---- immutable borrow later used here",
            "   | |_____^ borrow later used here",
            "   |  _____^ mutable borrow later used here",
        ] {
            assert_eq!(without_compiler_lines(line), "", "{line}");
        }
    }

    #[test]
    fn lines_that_only_resemble_compiler_lines_stay() {
        for line in [
            "The pantry door shows a borrow later used here",
            "7 | shelve(jar); // borrow later used here",
            "   |     ---- the jar is borrowed later used here",
            "For more information about this error, ask the baker.",
            "For more information about this error, try `rustc --explain jars`.",
            "Some errors have detailed explanations: ask the baker.",
            // No gutter.
            "borrow later used here",
            "---- borrow later used here",
            // Words around the label, inside the gutter.
            "   |     ---- the jar: borrow later used here",
            "   |     ---- borrow later used here by the baker",
            // An ending that is missing.
            "Some errors have detailed explanations: E0000, E0001",
            "For more information about this error, try `rustc --explain E0000",
            "For more information about this error, try `rustc --explain E0000`",
            "For more information about this error, try `rustc --explain E0000.",
        ] {
            assert_eq!(without_compiler_lines(line), line);
        }
    }

    #[test]
    fn an_error_code_is_an_e_and_four_digits() {
        assert!(is_error_code("E0000"));
        for code in ["0000", "X0000", "E000", "E00000", "E00x0"] {
            assert!(!is_error_code(code), "{code}");
        }
    }

    #[test]
    fn an_unclosed_quote_is_a_token_of_its_own() {
        assert_eq!(tokens("&'a str", "rust"), ["&", "'", "ID", "ID"]);
    }

    #[test]
    fn a_run_counts_when_long_or_nearly_the_whole_text() {
        let mut lines = Lines::default();
        lines.push(words(
            "a heron waits very still until the small fish swims close to its feet",
        ));
        // Ten words or more, inside a longer text.
        assert!(
            lines
                .copied(&words(
                    "Now the story: a heron waits very still until the small fish swims away, and the rest of this text is new and long enough."
                ), true)
                .is_some()
        );
        // Six words that are the whole text.
        assert_eq!(
            lines.copied(&words("A heron waits very still until."), true),
            Some((100, 0))
        );
        // Six words inside a long text of one's own.
        assert_eq!(
            lines.copied(
                &words("I saw that a heron waits very still until night falls on the lake"),
                true
            ),
            None
        );
        // A short line of a log may be what any program prints.
        assert_eq!(
            lines.copied(&words("A heron waits very still until."), false),
            None
        );
    }

    #[test]
    fn in_shell_a_hash_starts_a_comment_only_at_the_start_of_a_word() {
        for lang in ["bash", "sh", "shell"] {
            let lines = tokenize("echo ${#x} $# a#b ; rm -rf y", lang);
            assert!(lines[0].1.is_empty(), "{lang}: {:?}", lines[0].1);
            assert!(lines[0].0.ends_with(&["ID".into()]), "{lines:?}");
            for code in [
                "# note",
                "  # note",
                "a=1 # note",
                "ls;# note",
                "(ls)# note",
            ] {
                assert_eq!(tokenize(code, lang)[0].1, ["note"], "{lang}: {code}");
            }
        }
        // Python needs no space before its `#`.
        assert_eq!(tokenize("x = 1# note", "python")[0].1, ["note"]);
    }

    /// `n` different tokens, and a program with the first `edits` replaced.
    fn edited(n: usize, edits: usize) -> (Vec<String>, Vec<String>) {
        let code: Vec<String> = (0..n).map(|i| format!("t{i}")).collect();
        let mut program = code.clone();
        program[..edits].fill("other".to_string());
        (code, program)
    }

    #[test]
    fn the_code_thresholds_are_exact() {
        // Literal numbers on purpose: a changed constant must fail here.
        let (code, program) = edited(100, 10);
        assert_eq!(code_similarity(&code, &program), Some((90, 99)));
        let (code, program) = edited(100, 11);
        assert_eq!(code_similarity(&code, &program), None);
        let (code, program) = edited(20, 0);
        assert_eq!(code_similarity(&code, &program), Some((100, 19)));
        let (code, program) = edited(19, 0);
        assert_eq!(code_similarity(&code, &program), None);
    }

    #[test]
    fn the_text_thresholds_are_exact() {
        let numbered = |from: usize, n: usize| -> Vec<String> {
            (from..from + n).map(|i| format!("w{i}")).collect()
        };
        let mut lines = Lines::default();
        lines.push(numbered(0, 100));
        // A run of `run` lesson words followed by `own` new ones.
        let field = |run, own| [numbered(0, run), numbered(500, own)].concat();
        assert!(lines.copied(&field(10, 30), true).is_some());
        assert!(lines.copied(&field(9, 30), true).is_none());
        assert!(lines.copied(&field(6, 0), true).is_some());
        assert!(lines.copied(&field(5, 0), true).is_none());
        // 9 of 10 words is 90%; 8 of 9 is 88%.
        assert!(lines.copied(&field(9, 1), true).is_some());
        assert!(lines.copied(&field(8, 1), true).is_none());
    }
}
