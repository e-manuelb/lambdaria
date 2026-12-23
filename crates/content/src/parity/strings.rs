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
    /// Shell `"..."`: `\"`, and `$(..)`, `${..}` and backticks bring their
    /// own quotes.
    Shell,
}

/// How far a string goes in one piece of text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum End {
    /// It closes after this many bytes.
    At(usize),
    /// It does not close here.
    Open,
    /// A substitution inside it does not end here, so from now on quotes
    /// cannot be told apart.
    Lost,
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
    /// The words, in any case, after which a `'` opens a string and is no
    /// apostrophe.
    pub prefixes: &'static [&'static str],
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
        prefixes: &[],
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
            prefixes: &[
                "f", "r", "b", "u", "rb", "br", "fr", "rf", "else", "in", "and", "or", "not", "if",
                "is", "return",
            ],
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
                    form("\"", Escape::Shell),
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
                    // Before `"""`: `@""""` is a verbatim string of one quote.
                    prefixed("@", "\"", Doubled),
                    prefixed("@$", "\"", Doubled),
                    form(TRIPLE, Escape::None),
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
            // `E'..'` takes backslashes; `N'..'`, `X'..'` and `B'..'` do not.
            forms: const {
                &[
                    prefixed("E", "'", Backslash),
                    prefixed("e", "'", Backslash),
                    form("'", Doubled),
                ]
            },
            prefixes: &["n", "e", "x", "b"],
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

/// Where the `close` that ends a string is in this text.
pub fn closing(text: &str, close: &str, escape: Escape) -> End {
    if escape == Escape::Shell {
        return shell_closing(text);
    }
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
                return End::At(end);
            }
            at = end + close.len();
        } else {
            at += c.len_utf8();
        }
    }
    End::Open
}

/// The end of a shell `"..."`, stepping over the substitutions inside it.
fn shell_closing(text: &str) -> End {
    let mut at = 0;
    while let Some(c) = text[at..].chars().next() {
        let rest = &text[at..];
        // Book ch. 6 (`match` guards): each arm says how many bytes to skip.
        let skip = match c {
            '"' => return End::At(at + 1),
            '\\' => Some(1 + rest[1..].chars().next().map_or(0, char::len_utf8)),
            '`' => backtick(&rest[1..]).map(|length| 1 + length),
            '$' if rest[1..].starts_with('(') => {
                substitution(&rest[2..], '(', ')').map(|length| 2 + length)
            }
            '$' if rest[1..].starts_with('{') => {
                substitution(&rest[2..], '{', '}').map(|length| 2 + length)
            }
            _ => Some(c.len_utf8()),
        };
        match skip {
            Some(length) => at += length,
            None => return End::Lost,
        }
    }
    End::Open
}

/// The bytes up to and including the next backtick that is not escaped.
fn backtick(text: &str) -> Option<usize> {
    let mut chars = text.char_indices();
    while let Some((at, c)) = chars.next() {
        match c {
            '\\' => {
                chars.next();
            }
            '`' => return Some(at + 1),
            _ => {}
        }
    }
    None
}

/// The bytes of the code of a substitution, its closing mark included, or
/// `None` when this text does not show where it ends.
// Book ch. 5 (methods and functions): this one calls itself back through
// `shell_closing`, as the shell nests quotes and substitutions.
fn substitution(text: &str, open: char, close: char) -> Option<usize> {
    let mut depth = 1;
    let mut at = 0;
    let mut before = ' ';
    while let Some(c) = text[at..].chars().next() {
        let rest = &text[at..];
        let word_start = !(before.is_alphanumeric() || before == '_');
        let mut length = c.len_utf8();
        match c {
            '\\' => length += rest[1..].chars().next().map_or(0, char::len_utf8),
            '\'' if before == '$' => match closing(&rest[1..], "'", Escape::Backslash) {
                End::At(inside) => length += inside,
                _ => return None,
            },
            '\'' => length += rest[1..].find('\'')? + 1,
            '"' => match shell_closing(&rest[1..]) {
                End::At(inside) => length += inside,
                _ => return None,
            },
            '`' => length += backtick(&rest[1..])?,
            // A comment, a heredoc or a `case` pattern may hold marks that
            // pair with nothing.
            '#' if before.is_whitespace() || before == ';' => return None,
            '<' if rest.starts_with("<<<") => length = 3,
            '<' if rest.starts_with("<<") => return None,
            'c' if word_start && rest.starts_with("case ") => return None,
            _ if c == open => depth += 1,
            _ if c == close => {
                depth -= 1;
                if depth == 0 {
                    return Some(at + 1);
                }
            }
            _ => {}
        }
        before = c;
        at += length;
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
    // `i++ / 2` and TypeScript's `i! / 2` divide.
    let postfix = read.ends_with("++")
        || read.ends_with("--")
        || read.strip_suffix('!').is_some_and(|value| {
            value.ends_with(|c: char| c.is_alphanumeric() || "_)]".contains(c))
        });
    let value_next = !postfix
        && (read.is_empty()
            || read.ends_with("return")
            || read.ends_with(|c: char| "(,=:[!&|?{};+-*<>~^%".contains(c)));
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
            // A closing `/` that starts a comment marker was a division.
            '/' if !class => {
                return (!body[at + 1..].starts_with(['/', '*'])).then_some(at + 2);
            }
            _ => {}
        }
    }
    None
}
