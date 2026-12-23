//! How each language writes its strings. A string is read across lines only
//! when its form is in this table; anything else ends with its line, so a
//! stray quote can never hide the lines below it.

/// How a quote is written inside a string without closing it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Escape {
    /// `\"`.
    Backslash,
    /// `""`.
    Doubled,
    /// The first quote closes.
    None,
}

/// A string that may cross lines.
pub struct Form {
    /// What the code before the opening quote must end with.
    pub prefix: &'static str,
    pub open: &'static str,
    pub close: &'static str,
    pub escape: Escape,
}

/// Raw strings, whose closing text is chosen by the one who opens them.
#[derive(Clone, Copy)]
pub enum Delimited {
    /// `r"..."`, `br#"..."#`.
    Rust,
    /// `R"x(...)x"`.
    Cpp,
}

/// Everything the reader needs to know about the strings of a language.
pub struct Strings {
    /// Tried in this order, so a longer opening comes before a shorter one.
    pub forms: &'static [Form],
    pub delimited: Option<Delimited>,
    /// A `\` at the end of a line carries a quoted string onto the next one.
    pub continued: bool,
    /// The marker of a heredoc, whose body is text where quotes are loose.
    pub heredoc: Option<&'static str>,
}

// Book ch. 10 (lifetimes): `'static` means the table lives in the program
// itself, so it can be handed out without copying.
const fn form(open: &'static str, escape: Escape) -> Form {
    Form {
        prefix: "",
        open,
        close: open,
        escape,
    }
}

const fn prefixed(prefix: &'static str, open: &'static str, escape: Escape) -> Form {
    Form {
        prefix,
        ..form(open, escape)
    }
}

const TRIPLE: &str = "\"\"\"";

/// The table.
pub fn strings(language: &str) -> Strings {
    use Escape::{Backslash, Doubled};
    // Book ch. 5 (struct update): each language names only what it has.
    let none = Strings {
        forms: &[],
        delimited: None,
        continued: false,
        heredoc: None,
    };
    match language {
        "java" => Strings {
            forms: const { &[form(TRIPLE, Backslash)] },
            ..none
        },
        "kotlin" => Strings {
            forms: const { &[form(TRIPLE, Escape::None)] },
            ..none
        },
        "python" => Strings {
            forms: const { &[form(TRIPLE, Backslash), form("'''", Backslash)] },
            continued: true,
            ..none
        },
        "rust" => Strings {
            forms: const { &[form("\"", Backslash)] },
            delimited: Some(Delimited::Rust),
            ..none
        },
        "go" => Strings {
            forms: const { &[form("`", Escape::None)] },
            ..none
        },
        "js-ts" => Strings {
            forms: const { &[form("`", Backslash)] },
            continued: true,
            ..none
        },
        "shell" => Strings {
            forms: const {
                &[
                    prefixed("$", "'", Backslash),
                    form("'", Escape::None),
                    form("\"", Backslash),
                ]
            },
            heredoc: Some("<<"),
            ..none
        },
        "php" => Strings {
            forms: const { &[form("'", Backslash), form("\"", Backslash)] },
            heredoc: Some("<<<"),
            ..none
        },
        "csharp" => Strings {
            forms: const {
                &[
                    form(TRIPLE, Escape::None),
                    prefixed("@", "\"", Doubled),
                    prefixed("@$", "\"", Doubled),
                ]
            },
            ..none
        },
        "c-cpp" => Strings {
            delimited: Some(Delimited::Cpp),
            continued: true,
            ..none
        },
        "sql" => Strings {
            forms: const { &[form("'", Doubled)] },
            ..none
        },
        "config" => Strings {
            forms: const { &[form(TRIPLE, Backslash), form("'''", Escape::None)] },
            ..none
        },
        _ => none,
    }
}

/// The closing text of a raw string whose quote comes after `read` and is the
/// start of `rest`.
pub fn delimited_close(kind: Delimited, read: &str, rest: &str) -> Option<String> {
    let inside = rest.strip_prefix('"')?;
    match kind {
        Delimited::Rust => {
            let name = read.trim_end_matches('#');
            let word = name
                .rsplit(|c: char| !(c.is_alphanumeric() || c == '_'))
                .next()
                .unwrap_or_default();
            matches!(word, "r" | "br" | "cr")
                .then(|| format!("\"{}", "#".repeat(read.len() - name.len())))
        }
        Delimited::Cpp => {
            let (delimiter, _) = inside.split_once('(')?;
            read.ends_with('R').then(|| format!("){delimiter}\""))
        }
    }
}

/// The bytes up to and including the `close` that ends a string, or `None`
/// when this text does not end it.
pub fn closing(text: &str, close: &str, escape: Escape) -> Option<usize> {
    // A `''` inside single quotes is read as one string too: it is how SQL
    // writes a quote, and SQL often sits in blocks of no declared language.
    let doubles = escape == Escape::Doubled || (escape == Escape::Backslash && close == "'");
    let mut at = 0;
    // Book ch. 8 (strings): `at` always moves by whole characters, so the
    // slices below never cut one in half.
    while let Some(c) = text[at..].chars().next() {
        if c == '\\' && escape == Escape::Backslash {
            at += 1;
            at += text[at..].chars().next().map_or(0, char::len_utf8);
        } else if text[at..].starts_with(close) {
            let end = at + close.len();
            if !(doubles && text[end..].starts_with(close)) {
                return Some(end);
            }
            at = end + close.len();
        } else {
            at += c.len_utf8();
        }
    }
    None
}

/// Whether the line ends in a `\` that is not itself escaped.
pub fn carries_on(line: &str) -> bool {
    (line.len() - line.trim_end_matches('\\').len()) % 2 == 1
}

/// The word that ends the heredoc opened by `marker` at the start of `rest`.
pub fn heredoc_word<'a>(rest: &'a str, marker: &str) -> Option<&'a str> {
    let after = rest.strip_prefix(marker)?;
    let after = after.strip_prefix(['-', '~']).unwrap_or(after);
    let after = after.trim_start().trim_start_matches(['\'', '"', '\\']);
    let end = after
        .find(|c: char| !(c.is_alphanumeric() || c == '_'))
        .unwrap_or(after.len());
    let word = &after[..end];
    word.starts_with(|c: char| c.is_alphabetic() || c == '_')
        .then_some(word)
}

/// The bytes of the JavaScript regular expression at the start of `rest`,
/// when `read` puts it where a value starts, not a division.
pub fn regex_length(read: &str, rest: &str) -> Option<usize> {
    let read = read.trim_end();
    let value_next = read.is_empty()
        || read.ends_with("return")
        || read.ends_with(|c: char| "(,=:[!&|?{};+-*<>~^%".contains(c));
    let body = rest.strip_prefix('/')?;
    if !value_next || body.starts_with(['/', '*']) {
        return None;
    }
    let mut class = false;
    let mut chars = body.char_indices();
    while let Some((at, c)) = chars.next() {
        match c {
            '\\' => {
                chars.next();
            }
            '[' => class = true,
            ']' => class = false,
            '/' if !class => return Some(at + 2),
            _ => {}
        }
    }
    None
}
