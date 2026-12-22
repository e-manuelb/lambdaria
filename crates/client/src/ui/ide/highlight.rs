//! Syntax colours for the IDE's code (M3 Task 16): one small hand-written
//! tokenizer per language that occurs in `content/` (`java`, `kotlin`,
//! `sql`, `bash`, `yaml`, `json`, `python`, `log` and `text`; `md` has its own line
//! styling in `mdline.rs`). An unknown language is shown plain.
//!
//! Each line becomes a list of pieces, a colour and its text; the colours
//! are the reference's (`m3-lessons-ide`, `lessons.js`, `hlCode`). Pure
//! Rust, tested on the host: no crate, no regular expressions.

/// What a piece of code is, and so its colour.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Plain,
    Keyword,
    /// A type name (Java, Kotlin) or a key (JSON, YAML).
    Type,
    Str,
    Num,
    /// A function call, or a command in a shell line.
    Func,
    /// A Java or Kotlin annotation, such as `@Override`.
    Annot,
    Comment,
    /// A shell variable, such as `$HOME`.
    Var,
    /// A log level: info, warning, error.
    Info,
    Warn,
    Error,
    /// A log line's timestamp.
    Time,
}

impl Kind {
    /// The CSS class that colours this kind (none for plain text).
    pub fn class(self) -> &'static str {
        // Book ch. 6 (`match` on an enum): one arm per kind, and the
        // compiler checks that none is left without a colour.
        match self {
            Kind::Plain => "",
            Kind::Keyword => "k",
            Kind::Type => "ty",
            Kind::Str => "s",
            Kind::Num => "n",
            Kind::Func => "f",
            Kind::Annot => "an",
            Kind::Comment => "c",
            Kind::Var => "v",
            Kind::Info => "lv-i",
            Kind::Warn => "lv-w",
            Kind::Error => "lv-e",
            Kind::Time => "ts",
        }
    }
}

/// One coloured piece of a line.
pub type Piece = (Kind, String);

/// The languages with a tokenizer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Code {
    Java,
    Kotlin,
    Sql,
    Bash,
    Yaml,
    Json,
    Python,
    Log,
    /// `text`, or a language without a tokenizer.
    Plain,
}

impl Code {
    /// The tokenizer for a file's `lang`, such as `"java"`.
    pub fn from_tag(tag: &str) -> Code {
        match tag {
            "java" => Code::Java,
            "kotlin" => Code::Kotlin,
            "sql" => Code::Sql,
            "bash" | "sh" => Code::Bash,
            "yaml" => Code::Yaml,
            "json" => Code::Json,
            "python" => Code::Python,
            "log" => Code::Log,
            _ => Code::Plain,
        }
    }
}

const JAVA: &[&str] = &[
    "abstract",
    "assert",
    "boolean",
    "break",
    "byte",
    "case",
    "catch",
    "char",
    "class",
    "const",
    "continue",
    "default",
    "do",
    "double",
    "else",
    "enum",
    "extends",
    "false",
    "final",
    "finally",
    "float",
    "for",
    "if",
    "implements",
    "import",
    "instanceof",
    "int",
    "interface",
    "long",
    "native",
    "new",
    "null",
    "package",
    "private",
    "protected",
    "public",
    "record",
    "return",
    "short",
    "static",
    "super",
    "switch",
    "synchronized",
    "this",
    "throw",
    "throws",
    "transient",
    "true",
    "try",
    "var",
    "void",
    "volatile",
    "while",
    "yield",
];
const KOTLIN: &[&str] = &[
    "as",
    "break",
    "class",
    "companion",
    "continue",
    "data",
    "do",
    "else",
    "false",
    "for",
    "fun",
    "if",
    "import",
    "in",
    "interface",
    "internal",
    "is",
    "null",
    "object",
    "open",
    "override",
    "package",
    "private",
    "public",
    "return",
    "super",
    "suspend",
    "this",
    "throw",
    "true",
    "try",
    "typealias",
    "val",
    "var",
    "when",
    "while",
];
/// Compared in lower case: SQL keywords are written either way.
const SQL: &[&str] = &[
    "alter", "and", "as", "asc", "begin", "between", "by", "case", "commit", "count", "create",
    "delete", "desc", "distinct", "else", "end", "exists", "from", "group", "having", "in",
    "index", "insert", "into", "is", "join", "key", "left", "like", "limit", "not", "null",
    "offset", "on", "or", "order", "primary", "right", "rollback", "select", "set", "system",
    "table", "then", "unique", "update", "values", "when", "where", "with",
];
const BASH: &[&str] = &[
    "case", "do", "done", "echo", "elif", "else", "esac", "export", "fi", "for", "function", "if",
    "in", "local", "return", "then", "while",
];
const PYTHON: &[&str] = &[
    "False", "None", "True", "and", "as", "assert", "async", "await", "break", "class", "continue",
    "def", "del", "elif", "else", "except", "finally", "for", "from", "global", "if", "import",
    "in", "is", "lambda", "nonlocal", "not", "or", "pass", "raise", "return", "try", "while",
    "with", "yield",
];
const JSON: &[&str] = &["false", "null", "true"];

/// What one language's tokenizer looks for.
// Book ch. 5 (structs): the C-like languages differ only in these few
// switches, so one scanner below serves them all.
struct Rules {
    keywords: &'static [&'static str],
    /// Keywords compared in lower case (SQL).
    any_case: bool,
    line_comment: &'static str,
    /// `/* … */` comments, which may span lines.
    block_comments: bool,
    /// `"""` text blocks, which may span lines (Java, Kotlin, Python).
    text_blocks: bool,
    /// A capitalized word is a type (Java, Kotlin).
    types: bool,
    /// `@Name` is an annotation (Java, Kotlin) or a decorator (Python).
    annotations: bool,
    /// A shell line: `$VAR`, flags and the command word.
    shell: bool,
    /// A string followed by `:` is a key (JSON).
    keys: bool,
}

const fn rules(code: Code) -> Rules {
    let base = Rules {
        keywords: &[],
        any_case: false,
        line_comment: "//",
        block_comments: true,
        text_blocks: false,
        types: false,
        annotations: false,
        shell: false,
        keys: false,
    };
    match code {
        Code::Java | Code::Kotlin => Rules {
            keywords: if matches!(code, Code::Java) {
                JAVA
            } else {
                KOTLIN
            },
            text_blocks: true,
            types: true,
            annotations: true,
            ..base
        },
        Code::Sql => Rules {
            keywords: SQL,
            any_case: true,
            line_comment: "--",
            ..base
        },
        Code::Bash => Rules {
            keywords: BASH,
            line_comment: "#",
            block_comments: false,
            shell: true,
            ..base
        },
        Code::Json => Rules {
            keywords: JSON,
            block_comments: false,
            keys: true,
            ..base
        },
        Code::Python => Rules {
            keywords: PYTHON,
            line_comment: "#",
            block_comments: false,
            text_blocks: true,
            annotations: true,
            ..base
        },
        Code::Yaml | Code::Log | Code::Plain => base,
    }
}

/// What carries over from one line to the next.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
enum Open {
    #[default]
    Nothing,
    /// Inside a `/* … */` comment.
    Comment,
    /// Inside a `"""` text block.
    TextBlock,
}

/// Colours a file line by line, remembering a comment or text block that
/// is still open at the end of a line.
#[derive(Debug, Clone)]
pub struct Highlighter {
    code: Code,
    open: Open,
}

impl Highlighter {
    pub fn new(code: Code) -> Highlighter {
        Highlighter {
            code,
            open: Open::Nothing,
        }
    }

    /// The pieces of the next line of the file.
    pub fn line(&mut self, text: &str) -> Vec<Piece> {
        let mut out = Pieces::default();
        match self.code {
            Code::Plain => out.push(Kind::Plain, text),
            Code::Yaml => yaml(text, &mut out),
            Code::Log => log(text, &mut out),
            _ => self.open = scan(text, &rules(self.code), self.open, &mut out),
        }
        out.0
    }
}

/// The pieces of a line, with neighbours of one kind joined into one.
#[derive(Default)]
struct Pieces(Vec<Piece>);

impl Pieces {
    fn push(&mut self, kind: Kind, text: &str) {
        if text.is_empty() {
            return;
        }
        // Book ch. 6 (`if let`): join onto the last piece when it is of
        // the same kind, so a line has as few pieces as it can.
        if let Some((last, joined)) = self.0.last_mut()
            && *last == kind
        {
            joined.push_str(text);
            return;
        }
        self.0.push((kind, text.to_string()));
    }
}

/// The length in bytes of the start of `text` whose characters pass
/// `keep`.
fn span_while(text: &str, keep: impl Fn(char) -> bool) -> usize {
    // Book ch. 8 (strings): `char_indices` walks the characters with the
    // byte where each starts, so the cut always falls between characters,
    // never inside a multi-byte one such as "ç".
    text.char_indices()
        .find(|&(_, c)| !keep(c))
        .map_or(text.len(), |(at, _)| at)
}

fn is_word(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

/// The length of a quoted string at the start of `text` (which starts
/// with the quote), up to its closing quote or the end of the line.
fn string_len(text: &str, quote: char) -> usize {
    let mut escaped = false;
    // Skip the opening quote, then look for the first unescaped closing one.
    for (at, c) in text.char_indices().skip(1) {
        match c {
            _ if escaped => escaped = false,
            '\\' => escaped = true,
            c if c == quote => return at + c.len_utf8(),
            _ => {}
        }
    }
    text.len()
}

/// The length of a number at the start of `text`: digits, `_` and one
/// decimal part, then an optional type suffix such as `L` or `f`.
fn number_len(text: &str) -> usize {
    let mut len = span_while(text, |c| c.is_ascii_digit() || c == '_');
    let rest = &text[len..];
    if rest.starts_with('.') && rest[1..].starts_with(|c: char| c.is_ascii_digit()) {
        len += 1 + span_while(&rest[1..], |c| c.is_ascii_digit() || c == '_');
    }
    if text[len..].starts_with(['L', 'l', 'F', 'f', 'D', 'd'])
        && !text[len + 1..].starts_with(is_word)
    {
        len += 1;
    }
    len
}

/// The C-like scanner (Java, Kotlin, SQL, shell, JSON). Returns what is
/// still open at the end of the line.
fn scan(line: &str, rules: &Rules, mut open: Open, out: &mut Pieces) -> Open {
    let mut at = 0;
    // The character before `at`, for "a number does not start inside a
    // word" and "a shell flag follows a space".
    let mut before: Option<char> = None;
    while at < line.len() {
        let rest = &line[at..];
        // A comment or text block left open by an earlier line.
        let (kind, len) = match open {
            Open::Comment => {
                let end = rest.find("*/");
                open = if end.is_some() {
                    Open::Nothing
                } else {
                    Open::Comment
                };
                (Kind::Comment, end.map_or(rest.len(), |e| e + 2))
            }
            Open::TextBlock => {
                let end = rest.find("\"\"\"");
                open = if end.is_some() {
                    Open::Nothing
                } else {
                    Open::TextBlock
                };
                (Kind::Str, end.map_or(rest.len(), |e| e + 3))
            }
            Open::Nothing => {
                let lead = line[..at].trim_end().chars().next_back();
                token(rest, before, lead, rules, &mut open)
            }
        };
        out.push(kind, &rest[..len]);
        before = rest[..len].chars().next_back();
        at += len;
    }
    open
}

/// The kind and length of the token at the start of `rest`. `before` is
/// the character just before it, `lead` the last one that is not a space
/// (`None` at the start of the line).
fn token(
    rest: &str,
    before: Option<char>,
    lead: Option<char>,
    rules: &Rules,
    open: &mut Open,
) -> (Kind, usize) {
    // `rest` is never empty here: `scan` stops at the end of the line.
    let c = rest.chars().next().unwrap_or(' ');
    let after_space = before.is_none_or(char::is_whitespace);
    // Book ch. 6 (match guards): the arms are tried in order, so a comment
    // wins over a string, and a string over a word.
    match c {
        _ if rest.starts_with(rules.line_comment) && (!rules.shell || after_space) => {
            (Kind::Comment, rest.len())
        }
        '/' if rules.block_comments && rest.starts_with("/*") => {
            *open = Open::Comment;
            let len = rest[2..].find("*/").map_or(rest.len(), |e| {
                *open = Open::Nothing;
                e + 4
            });
            (Kind::Comment, len)
        }
        '"' if rules.text_blocks && rest.starts_with("\"\"\"") => {
            *open = Open::TextBlock;
            let len = rest[3..].find("\"\"\"").map_or(rest.len(), |e| {
                *open = Open::Nothing;
                e + 6
            });
            (Kind::Str, len)
        }
        '"' | '\'' => {
            let len = string_len(rest, c);
            let key = rules.keys && rest[len..].trim_start().starts_with(':');
            (if key { Kind::Type } else { Kind::Str }, len)
        }
        '$' if rules.shell => {
            let name = &rest[1..];
            let len = if name.starts_with('{') {
                name.find('}').map_or(rest.len(), |e| e + 2)
            } else {
                1 + span_while(name, |c| is_word(c) || "?#@*!".contains(c))
            };
            (if len > 1 { Kind::Var } else { Kind::Plain }, len.max(1))
        }
        '-' if rules.shell
            && after_space
            && rest[1..].starts_with(|c: char| c == '-' || c.is_alphabetic()) =>
        {
            (
                Kind::Keyword,
                1 + span_while(&rest[1..], |c| is_word(c) || c == '-'),
            )
        }
        '@' if rules.annotations && rest[1..].starts_with(char::is_alphabetic) => {
            (Kind::Annot, 1 + span_while(&rest[1..], is_word))
        }
        _ if c.is_ascii_digit() && !before.is_some_and(is_word) => (Kind::Num, number_len(rest)),
        _ if c.is_alphabetic() || c == '_' => {
            let len = if rules.shell {
                span_while(rest, |c| is_word(c) || c == '-' || c == '.')
            } else {
                span_while(rest, is_word)
            };
            (word_kind(&rest[..len], &rest[len..], lead, rules), len)
        }
        _ => (Kind::Plain, c.len_utf8()),
    }
}

/// The kind of a word, from the language's rules and what follows it.
fn word_kind(word: &str, after: &str, lead: Option<char>, rules: &Rules) -> Kind {
    let keyword = if rules.any_case {
        rules.keywords.iter().any(|k| k.eq_ignore_ascii_case(word))
    } else {
        rules.keywords.contains(&word)
    };
    // A shell command: the line's first word, or the first after `|`, `;`
    // or `&`.
    let command = rules.shell && lead.is_none_or(|c| "|;&(".contains(c));
    if keyword {
        Kind::Keyword
    } else if command {
        Kind::Func
    } else if rules.types && word.starts_with(|c: char| c.is_ascii_uppercase()) {
        Kind::Type
    } else if !rules.any_case && !rules.shell && after.trim_start().starts_with('(') {
        Kind::Func
    } else {
        Kind::Plain
    }
}

/// A YAML line: `key: value`, `- item`, comments.
fn yaml(line: &str, out: &mut Pieces) {
    // A comment starts at a `#` at the line's start or after a space.
    let cut = line
        .char_indices()
        .find(|&(at, c)| c == '#' && (at == 0 || line[..at].ends_with(' ')))
        .map_or(line.len(), |(at, _)| at);
    let (body, comment) = line.split_at(cut);
    let indent = body.len() - body.trim_start().len();
    out.push(Kind::Plain, &body[..indent]);
    let mut rest = &body[indent..];
    if let Some(item) = rest
        .strip_prefix("- ")
        .or_else(|| (rest == "-").then_some(""))
    {
        out.push(Kind::Keyword, "-");
        out.push(Kind::Plain, &rest[1..rest.len() - item.len()]);
        rest = item;
    }
    let key_len = span_while(rest, |c| is_word(c) || "-./$".contains(c));
    let tail = &rest[key_len..];
    if key_len > 0 && (tail == ":" || tail.starts_with(": ")) {
        out.push(Kind::Type, &rest[..key_len]);
        out.push(Kind::Plain, ":");
        let value = &tail[1..];
        let spaces = value.len() - value.trim_start().len();
        out.push(Kind::Plain, &value[..spaces]);
        yaml_value(&value[spaces..], out);
    } else {
        yaml_value(rest, out);
    }
    out.push(Kind::Comment, comment);
}

fn yaml_value(value: &str, out: &mut Pieces) {
    let trimmed = value.trim_end();
    let kind = if value.starts_with(['"', '\'']) {
        Kind::Str
    } else if !trimmed.is_empty()
        && trimmed
            .trim_start_matches('-')
            .chars()
            .all(|c| c.is_ascii_digit() || c == '.')
        && trimmed.chars().any(|c| c.is_ascii_digit())
    {
        Kind::Num
    } else if ["true", "false", "null", "yes", "no"].contains(&trimmed) {
        Kind::Keyword
    } else {
        Kind::Plain
    };
    out.push(kind, value);
}

/// A log line: a leading timestamp, level words and numbers; a line that
/// starts with `#` is a comment.
fn log(line: &str, out: &mut Pieces) {
    if line.trim_start().starts_with('#') {
        out.push(Kind::Comment, line);
        return;
    }
    let mut rest = line;
    if rest.starts_with(|c: char| c.is_ascii_digit()) {
        let mut len = span_while(rest, |c| c.is_ascii_digit() || ":.-,TZ+".contains(c));
        // A date and a time with one space between them, such as
        // `2026-12-03 10:00:01`, are one timestamp.
        let more = &rest[len..];
        if rest[..len].contains('-') && more.starts_with(' ') {
            let time = span_while(&more[1..], |c| c.is_ascii_digit() || ":.,".contains(c));
            if more[1..1 + time].contains(':') {
                len += 1 + time;
            }
        }
        if rest[..len].contains([':', '-']) {
            out.push(Kind::Time, &rest[..len]);
            rest = &rest[len..];
        }
    }
    let mut before: Option<char> = None;
    while let Some(c) = rest.chars().next() {
        let len = if is_word(c) {
            span_while(rest, is_word)
        } else {
            c.len_utf8()
        };
        let word = &rest[..len];
        let kind = match word {
            "INFO" => Kind::Info,
            "DEBUG" | "TRACE" => Kind::Comment,
            "WARN" | "WARNING" => Kind::Warn,
            "ERROR" | "FATAL" | "SEVERE" => Kind::Error,
            _ if c.is_ascii_digit() && !before.is_some_and(is_word) => {
                let number = number_len(rest).max(1);
                out.push(Kind::Num, &rest[..number]);
                before = rest[..number].chars().next_back();
                rest = &rest[number..];
                continue;
            }
            _ => Kind::Plain,
        };
        out.push(kind, word);
        before = word.chars().next_back();
        rest = &rest[len..];
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A file's lines as `(kind, text)` with plain pieces dropped, for
    /// short assertions.
    fn colored(code: &str, lang: &str) -> Vec<Vec<(Kind, String)>> {
        let mut h = Highlighter::new(Code::from_tag(lang));
        code.lines()
            .map(|line| {
                h.line(line)
                    .into_iter()
                    .filter(|(kind, _)| *kind != Kind::Plain)
                    .collect()
            })
            .collect()
    }

    fn p(kind: Kind, text: &str) -> (Kind, String) {
        (kind, text.to_string())
    }

    #[test]
    fn java_keywords_strings_comments() {
        let lines = colored(
            concat!(
                "public class Wait {\n",
                "    @Override long sleep = 1_000L; // ms\n",
                "    String s = \"a \\\"quoted\\\" b\"; char c = 'x';\n",
                "    /* open\n",
                "       still */ int n = parse(\"7\");\n",
                "    var json = \"\"\"\n",
                "        {\"k\": 1}\"\"\";\n",
                "    int x2 = 3.5f;\n",
            ),
            "java",
        );
        assert_eq!(
            lines[0],
            [
                p(Kind::Keyword, "public"),
                p(Kind::Keyword, "class"),
                p(Kind::Type, "Wait")
            ]
        );
        assert_eq!(
            lines[1],
            [
                p(Kind::Annot, "@Override"),
                p(Kind::Keyword, "long"),
                p(Kind::Num, "1_000L"),
                p(Kind::Comment, "// ms"),
            ]
        );
        assert_eq!(
            lines[2],
            [
                p(Kind::Type, "String"),
                p(Kind::Str, "\"a \\\"quoted\\\" b\""),
                p(Kind::Keyword, "char"),
                p(Kind::Str, "'x'"),
            ]
        );
        // A block comment spans two lines; after it, code again.
        assert_eq!(lines[3], [p(Kind::Comment, "/* open")]);
        assert_eq!(
            lines[4],
            [
                p(Kind::Comment, "       still */"),
                p(Kind::Keyword, "int"),
                p(Kind::Func, "parse"),
                p(Kind::Str, "\"7\""),
            ]
        );
        // A text block spans lines too.
        assert_eq!(lines[5], [p(Kind::Keyword, "var"), p(Kind::Str, "\"\"\"")]);
        assert_eq!(lines[6], [p(Kind::Str, "        {\"k\": 1}\"\"\"")]);
        // A digit inside a word is not a number.
        assert_eq!(lines[7], [p(Kind::Keyword, "int"), p(Kind::Num, "3.5f")]);
    }

    #[test]
    fn kotlin_keywords_and_types() {
        let lines = colored(
            "data class Hit(val ms: Long) // one\nfun main() = println(\"ok\")",
            "kotlin",
        );
        assert_eq!(
            lines[0],
            [
                p(Kind::Keyword, "data"),
                p(Kind::Keyword, "class"),
                p(Kind::Type, "Hit"),
                p(Kind::Keyword, "val"),
                p(Kind::Type, "Long"),
                p(Kind::Comment, "// one"),
            ]
        );
        assert_eq!(
            lines[1],
            [
                p(Kind::Keyword, "fun"),
                p(Kind::Func, "main"),
                p(Kind::Func, "println"),
                p(Kind::Str, "\"ok\""),
            ]
        );
    }

    #[test]
    fn sql_and_bash_tokens() {
        let sql = colored(
            "-- lag per replica\nSELECT now() AS lag FROM t where id in ('A', 'B') limit 10;",
            "sql",
        );
        assert_eq!(sql[0], [p(Kind::Comment, "-- lag per replica")]);
        assert_eq!(
            sql[1],
            [
                p(Kind::Keyword, "SELECT"),
                p(Kind::Keyword, "AS"),
                p(Kind::Keyword, "FROM"),
                p(Kind::Keyword, "where"),
                p(Kind::Keyword, "in"),
                p(Kind::Str, "'A'"),
                p(Kind::Str, "'B'"),
                p(Kind::Keyword, "limit"),
                p(Kind::Num, "10"),
            ]
        );

        let bash = colored(
            "# rebase\ngit merge --ff-only feature/pix | grep -v x\necho \"$HOME\" ${USER} $1 # done",
            "bash",
        );
        assert_eq!(bash[0], [p(Kind::Comment, "# rebase")]);
        assert_eq!(
            bash[1],
            [
                p(Kind::Func, "git"),
                p(Kind::Keyword, "--ff-only"),
                p(Kind::Func, "grep"),
                p(Kind::Keyword, "-v"),
            ]
        );
        assert_eq!(
            bash[2],
            [
                p(Kind::Keyword, "echo"),
                p(Kind::Str, "\"$HOME\""),
                p(Kind::Var, "${USER}"),
                p(Kind::Var, "$1"),
                p(Kind::Comment, "# done"),
            ]
        );
    }

    #[test]
    fn python_docstrings_comments_and_calls() {
        let lines = colored(
            concat!(
                "@cache\n",
                "def total(prices):  # cents\n",
                "    \"\"\"Adds them,\n",
                "    all of them.\"\"\"\n",
                "    return sum(prices) // 2 or None\n",
                "    raise KeyError('a # b')\n",
            ),
            "python",
        );
        assert_eq!(lines[0], [p(Kind::Annot, "@cache")]);
        assert_eq!(
            lines[1],
            [
                p(Kind::Keyword, "def"),
                p(Kind::Func, "total"),
                p(Kind::Comment, "# cents"),
            ]
        );
        // The docstring spans two lines.
        assert_eq!(lines[2], [p(Kind::Str, "\"\"\"Adds them,")]);
        assert_eq!(lines[3], [p(Kind::Str, "    all of them.\"\"\"")]);
        // `//` divides here; it does not start a comment.
        assert_eq!(
            lines[4],
            [
                p(Kind::Keyword, "return"),
                p(Kind::Func, "sum"),
                p(Kind::Num, "2"),
                p(Kind::Keyword, "or"),
                p(Kind::Keyword, "None"),
            ]
        );
        assert_eq!(
            lines[5],
            [
                p(Kind::Keyword, "raise"),
                p(Kind::Func, "KeyError"),
                p(Kind::Str, "'a # b'"),
            ]
        );
    }

    #[test]
    fn json_keys_and_values() {
        let lines = colored("{ \"id\": 42, \"ok\": true, \"name\": \"pix\" }", "json");
        assert_eq!(
            lines[0],
            [
                p(Kind::Type, "\"id\""),
                p(Kind::Num, "42"),
                p(Kind::Type, "\"ok\""),
                p(Kind::Keyword, "true"),
                p(Kind::Type, "\"name\""),
                p(Kind::Str, "\"pix\""),
            ]
        );
    }

    #[test]
    fn yaml_keys_items_and_comments() {
        let lines = colored(
            "# the pod\nspec:\n  replicas: 3\n  - name: \"orders\" # web\n  enabled: true\n---",
            "yaml",
        );
        assert_eq!(lines[0], [p(Kind::Comment, "# the pod")]);
        assert_eq!(lines[1], [p(Kind::Type, "spec")]);
        assert_eq!(lines[2], [p(Kind::Type, "replicas"), p(Kind::Num, "3")]);
        assert_eq!(
            lines[3],
            [
                p(Kind::Keyword, "-"),
                p(Kind::Type, "name"),
                p(Kind::Str, "\"orders\" "),
                p(Kind::Comment, "# web"),
            ]
        );
        assert_eq!(
            lines[4],
            [p(Kind::Type, "enabled"), p(Kind::Keyword, "true")]
        );
        assert!(lines[5].is_empty());
    }

    #[test]
    fn log_time_levels_and_numbers() {
        let lines = colored(
            "2026-12-03 10:00:01.250 ERROR pool timeout after 30000 ms\n10:00:02 WARN retry 2\n# note\nExecution Time: 0.056 ms",
            "log",
        );
        assert_eq!(
            lines[0],
            [
                p(Kind::Time, "2026-12-03 10:00:01.250"),
                p(Kind::Error, "ERROR"),
                p(Kind::Num, "30000"),
            ]
        );
        assert_eq!(
            lines[1],
            [
                p(Kind::Time, "10:00:02"),
                p(Kind::Warn, "WARN"),
                p(Kind::Num, "2")
            ]
        );
        assert_eq!(lines[2], [p(Kind::Comment, "# note")]);
        assert_eq!(lines[3], [p(Kind::Num, "0.056")]);
    }

    #[test]
    fn unknown_lang_is_plain() {
        for lang in ["text", "toml", "cobol", ""] {
            let mut h = Highlighter::new(Code::from_tag(lang));
            let line = "public class X { // \"not\" 42";
            assert_eq!(h.line(line), [p(Kind::Plain, line)], "{lang}");
        }
    }

    #[test]
    fn pieces_join_back_into_the_line() {
        // Whatever the colours, the text is never changed or lost, even
        // with accents and unclosed quotes.
        let samples = [
            ("java", "String s = \"ação; // não é comentário\"; // é"),
            ("sql", "SELECT 'não fechou"),
            ("bash", "echo $ \"$\" -"),
            ("yaml", "- chave: \"valor # não\" # sim"),
            ("log", "12:00 ERRO ação 3x 4"),
            ("json", "{\"a\":1}"),
        ];
        for (lang, line) in samples {
            let mut h = Highlighter::new(Code::from_tag(lang));
            let joined: String = h.line(line).into_iter().map(|(_, text)| text).collect();
            assert_eq!(joined, line, "{lang}");
        }
    }
}
