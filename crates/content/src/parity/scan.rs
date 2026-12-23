//! A small, language-blind reader of code blocks, enough to tell what a
//! translation may change (names, strings, comments) from what it may not
//! (lines, numbers, operators, structure). It is not a parser of any
//! language: both sides of a pair go through the same rules, so a construct
//! it misreads is misread twice and still compares equal.

/// One token of a line of code, with translatable text thrown away.
// Book ch. 6 (enums): each variant carries only what takes part in the
// comparison, so two names are equal whatever they are called.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Token {
    /// One or more names in a row: `Zorb bolha` and `Zorb bubble` are both
    /// one `Name`, and so are `blip name` and `bolha`.
    Name,
    /// A word of the language itself, which is not translated.
    Keyword(&'static str),
    Number(String),
    /// Any string or character literal.
    Text,
    Symbol(char),
}

/// One line of a block.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Line {
    pub tokens: Vec<Token>,
    /// The names of the line, in order, with keywords left out.
    pub names: Vec<String>,
    /// The line reads as a sentence, not as a statement: a plan or a prompt
    /// written where code goes. Only its numbers can be held to parity.
    pub prose: bool,
}

impl Line {
    pub fn numbers(&self) -> Vec<&str> {
        // Book ch. 13 (iterators): `filter_map` keeps and unwraps in one step.
        self.tokens
            .iter()
            .filter_map(|token| match token {
                Token::Number(number) => Some(number.as_str()),
                _ => None,
            })
            .collect()
    }

    pub fn symbols(&self) -> Vec<char> {
        self.tokens
            .iter()
            .filter_map(|token| match token {
                Token::Symbol(symbol) => Some(*symbol),
                _ => None,
            })
            .collect()
    }
}

/// Words that steer a program in the languages of the tracks: changing one
/// changes what the code does, so they are compared as written. `new`, `go`
/// and `final` are left out: they are also the English for `nova`, `ir` and
/// `ultimo`.
const KEYWORDS: [&str; 43] = [
    "if",
    "else",
    "elif",
    "for",
    "foreach",
    "while",
    "do",
    "loop",
    "switch",
    "case",
    "break",
    "continue",
    "return",
    "yield",
    "throw",
    "raise",
    "try",
    "catch",
    "except",
    "finally",
    "await",
    "async",
    "defer",
    "static",
    "const",
    "let",
    "var",
    "mut",
    "true",
    "false",
    "True",
    "False",
    "None",
    "null",
    "volatile",
    "synchronized",
    "JOIN",
    "LEFT",
    "RIGHT",
    "INNER",
    "OUTER",
    "FULL",
    "CROSS",
];

/// Words reserved in Python. Elsewhere `and`, `or` and `not` are the English
/// of a plan, `in` is a fine name for an input and `match` for a function.
const PYTHON_KEYWORDS: [&str; 6] = ["and", "or", "not", "is", "in", "match"];

/// `match` is reserved in Rust too.
const RUST_KEYWORDS: [&str; 1] = ["match"];

/// `go` starts a goroutine in Go; elsewhere it is the English for `ir`.
const GO_KEYWORDS: [&str; 1] = ["go"];

/// What the reader is inside of when a line ends.
#[derive(Clone, Copy)]
enum Open {
    Code,
    BlockComment,
    /// A string that may span lines, with the text that closes it.
    LongText(&'static str),
    /// A quoted string that did not close on its line.
    Quote {
        quote: char,
        verbatim: bool,
    },
}

/// Which comment markers a block has.
// Book ch. 5 (structs): four named flags read better than four `bool`
// arguments.
#[derive(Clone, Copy)]
struct Syntax {
    /// `//` to the end of the line.
    slashes: bool,
    /// `/* */`.
    blocks: bool,
    /// `#` to the end of the line.
    hash: bool,
    /// `--` anywhere; at the start of a line or after `;` it is a comment
    /// in every block, as a shell ends a command's options with it.
    dashes: bool,
}

/// The markers of a block. Most items name no language of their own, so a
/// block of the default one may well be a script or a query: the first line
/// of a script and the capitals of a query give them away.
fn syntax(language: &str, code: &str) -> Syntax {
    let language = if code.starts_with("#!") {
        "shell"
    } else {
        language
    };
    let script = matches!(language, "shell" | "config" | "python");
    let query = language == "sql";
    Syntax {
        slashes: !script && !query,
        blocks: !script,
        hash: !query,
        dashes: query || (!script && words_of(code).any(|word| SQL_CLAUSES.contains(&word))),
    }
}

fn words_of(code: &str) -> impl Iterator<Item = &str> {
    code.split(|c: char| !c.is_alphanumeric())
}

/// Reads a block into its lines. `language` adds its own reserved words and
/// says which comment markers it has.
pub fn scan(code: &str, language: &str) -> Vec<Line> {
    let syntax = syntax(language, code);
    let mut open = Open::Code;
    let lines: Vec<&str> = code.lines().collect();
    lines
        .iter()
        .enumerate()
        .map(|(at, line)| {
            // Book ch. 4 (slices): the lines still to come, to see whether
            // something opened here is ever closed.
            let later = &lines[at + 1..];
            // A `\` carries the command of the line above into this one.
            let continued = at > 0 && lines[at - 1].ends_with('\\');
            let mut read = scan_line(line, later, continued, &mut open, syntax, language);
            read.prose = is_prose(line);
            join_names(&mut read.tokens);
            read
        })
        .collect()
}

/// The words in a row, split only by spaces, that make a line a sentence.
const PROSE_WORDS: usize = 3;

/// A sentence has several plain words in a row and none of the marks a
/// statement needs.
fn is_prose(line: &str) -> bool {
    if has_code_mark(line) {
        return false;
    }
    let mut run = 0;
    line.split_whitespace().any(|word| {
        let word = word.trim_end_matches([',', ':', '.', '?', '!']);
        let plain = !word.is_empty() && word.chars().all(|c| c.is_alphabetic() || c == '\'');
        run = if plain { run + 1 } else { 0 };
        run >= PROSE_WORDS
    })
}

/// Operators that prose does not write between two spaces.
const SPACED_OPERATORS: [&str; 10] = ["<", ">", "<=", ">=", "!=", "+", "*", "/", "&&", "||"];

/// The words that open a SQL clause, when written in capitals.
const SQL_CLAUSES: [&str; 4] = ["SELECT", "FROM", "WHERE", "JOIN"];

/// The words that open a Python statement whose line ends in `:`.
const PYTHON_HEADERS: [&str; 7] = ["if", "elif", "for", "while", "def", "class", "with"];

/// Something only a statement has. A parenthesis alone is not enough, as
/// sentences use them too: it has to touch the name before it, as in a call.
fn has_code_mark(line: &str) -> bool {
    let trimmed = line.trim();
    // Book ch. 8 (strings): `char_indices` gives byte positions, so slicing
    // at one of them never cuts a letter such as `á` in half.
    let call = trimmed.char_indices().any(|(at, c)| {
        matches!(c, '(' | '[') && trimmed[..at].ends_with(|c: char| c.is_alphanumeric() || c == '_')
    });
    let words = || trimmed.split_whitespace();
    let header = trimmed.ends_with(':')
        && words()
            .next()
            .is_some_and(|word| PYTHON_HEADERS.contains(&word));
    // "Use the tool zorb(id) for blips." names a call inside a sentence.
    (call && !trimmed.ends_with(['.', '?', '!']))
        || header
        || trimmed.contains(['{', '}', '=', ';'])
        || words().any(|word| SPACED_OPERATORS.contains(&word) || SQL_CLAUSES.contains(&word))
}

/// Drops what a translated name may bring or take with it: the object
/// shorthand, where `{ bolha, qux: q }` is `{ blip, qux }`.
fn join_names(tokens: &mut Vec<Token>) {
    let opens = |token: &Token| matches!(token, Token::Symbol('{' | ','));
    let closes = |token: &Token| matches!(token, Token::Symbol('}' | ','));
    let mut at = 1;
    // Book ch. 6 (`matches!`): the pattern checks the four tokens around a
    // `key: value` without binding any of them.
    while at + 3 < tokens.len() {
        let pair = matches!(
            tokens[at..at + 3],
            [Token::Name, Token::Symbol(':'), Token::Name]
        );
        if pair && opens(&tokens[at - 1]) && closes(&tokens[at + 3]) {
            tokens.drain(at + 1..at + 3);
        }
        at += 1;
    }
}

// Book ch. 4 (slices): `rest` is a view into `line` that only moves forward,
// so no text is copied while reading.
fn scan_line(
    line: &str,
    later: &[&str],
    continued: bool,
    open: &mut Open,
    syntax: Syntax,
    language: &str,
) -> Line {
    let mut found = Line::default();
    let mut rest = line;
    // The character before `rest`, to tell `don't` from the start of `'x'`.
    let mut before = ' ';
    loop {
        match *open {
            Open::BlockComment => match rest.split_once("*/") {
                Some((_, after)) => {
                    rest = after;
                    *open = Open::Code;
                }
                None => return found,
            },
            Open::LongText(close) => match rest.split_once(close) {
                Some((_, after)) => {
                    rest = after;
                    *open = Open::Code;
                }
                None => return found,
            },
            Open::Quote { quote, verbatim } => match closing(rest, quote, verbatim) {
                Some(used) => {
                    rest = &rest[used..];
                    before = quote;
                    *open = Open::Code;
                }
                None => return found,
            },
            Open::Code => {}
        }
        let Some(first) = rest.chars().next() else {
            return found;
        };
        let read = line[..line.len() - rest.len()].trim_end();
        let after_statement = (read.is_empty() && !continued) || read.ends_with(';');
        if starts_line_comment(rest, before, after_statement, syntax) {
            return found;
        }
        // An unclosed comment is valid nowhere, and a glob such as `./*.tmp`
        // has its `/*` inside a word.
        if syntax.blocks
            && opens_comment(before)
            && let Some(after) = rest.strip_prefix("/*")
            && (after.contains("*/") || later.iter().any(|line| line.contains("*/")))
        {
            rest = after;
            *open = Open::BlockComment;
            continue;
        }
        if let Some(close) = ["\"\"\"", "'''", "`"]
            .into_iter()
            .find(|close| rest.starts_with(close))
        {
            found.tokens.push(Token::Text);
            rest = &rest[close.len()..];
            *open = Open::LongText(close);
            continue;
        }
        // A Rust raw string ends at its quote and as many `#` as it opened.
        if language == "rust"
            && first == '"'
            && let Some(close) = raw_close(&line[..line.len() - rest.len()])
        {
            found.tokens.push(Token::Text);
            rest = &rest[1..];
            *open = Open::LongText(close);
            continue;
        }
        // A quote between quotes, as in `b'"'`, opens no string.
        if rest.starts_with("'\"'") {
            found.tokens.push(Token::Text);
            rest = &rest[3..];
            before = '\'';
            continue;
        }
        // An apostrophe after a letter, or escaped, starts no literal.
        let apostrophe = before.is_alphanumeric() || before == '\\';
        let used = if first == '"' || (first == '\'' && !apostrophe) {
            let read = &line[..line.len() - rest.len()];
            // C# writes `@"..."` for a string without backslash escapes.
            let verbatim = first == '"' && (read.ends_with('@') || read.ends_with("@$"));
            // In Rust a lone `'` is a lifetime, never a string left open.
            let may_span = !(first == '\'' && language == "rust");
            if let Some(length) = closing(&rest[1..], first, verbatim) {
                found.tokens.push(Token::Text);
                length + 1
            } else if may_span
                && later
                    .iter()
                    .any(|line| closing(line, first, verbatim).is_some())
            {
                found.tokens.push(Token::Text);
                *open = Open::Quote {
                    quote: first,
                    verbatim,
                };
                return found;
            } else {
                found.tokens.push(Token::Symbol(first));
                1
            }
        } else if first.is_ascii_digit() {
            let length = number_length(rest);
            let number = rest[..length].replace('_', "");
            found.tokens.push(Token::Number(number));
            length
        } else if first.is_alphabetic() || first == '_' {
            let length = rest
                .find(|c: char| !(c.is_alphanumeric() || c == '_'))
                .unwrap_or(rest.len());
            push_word(&mut found, &rest[..length], language);
            length
        } else {
            if !first.is_whitespace() {
                found.tokens.push(Token::Symbol(first));
            }
            first.len_utf8()
        };
        // A dotted or hyphenated path is one name, however many words the
        // translation needs: `zorb.blips` and `demo.zorb.blips`,
        // `zz.sh` and `zz-check.sh`.
        let joins = (first == '.' || first == '-')
            && before.is_alphanumeric()
            && found.tokens.len() >= 2
            && found.tokens[found.tokens.len() - 2] == Token::Name
            && rest[used..].starts_with(char::is_alphabetic);
        if joins {
            found.tokens.pop();
        }
        before = rest[..used].chars().next_back().unwrap_or(' ');
        rest = &rest[used..];
    }
}

/// What closes the raw string opened after `read`, when `read` ends in `r`
/// and one or more `#`.
fn raw_close(read: &str) -> Option<&'static str> {
    let name = read.trim_end_matches('#');
    let hashes = read.len() - name.len();
    if !name.ends_with('r') {
        return None;
    }
    // Book ch. 8 (slices): `get` gives `None` past the end of the list.
    ["\"#", "\"##", "\"###"]
        .get(hashes.checked_sub(1)?)
        .copied()
}

/// Whether a comment marker may follow `before`: the start of the line, a
/// space or the end of a statement, not the middle of a path or a URL.
fn opens_comment(before: char) -> bool {
    before.is_whitespace() || ";,(){}[]".contains(before)
}

/// `#` and `--` only where a comment is usually written, after a space and
/// followed by one, so `#include`, `#[..]` and `i--` stay code.
fn starts_line_comment(rest: &str, before: char, after_statement: bool, syntax: Syntax) -> bool {
    let spaced = |marker: &str| {
        before.is_whitespace()
            && rest
                .strip_prefix(marker)
                .is_some_and(|after| after.chars().next().is_none_or(char::is_whitespace))
    };
    (syntax.slashes && opens_comment(before) && rest.starts_with("//"))
        || (syntax.hash && spaced("#"))
        || ((syntax.dashes || after_statement) && spaced("--"))
}

/// The bytes up to and including the quote that closes a literal, or `None`
/// when this text does not close it. A doubled quote stays inside in SQL
/// (`'it''s'`) and in C# verbatim strings.
fn closing(text: &str, quote: char, verbatim: bool) -> Option<usize> {
    let doubles = verbatim || quote == '\'';
    // Book ch. 13 (iterators): `peekable` looks one character ahead without
    // taking it.
    let mut chars = text.char_indices().peekable();
    let mut first = true;
    while let Some((at, c)) = chars.next() {
        if c == '\\' && !verbatim {
            chars.next();
        } else if c == quote {
            // `''` right after the opening quote is an empty string.
            let doubled = doubles && !first && chars.peek().is_some_and(|&(_, c)| c == quote);
            if !doubled {
                return Some(at + quote.len_utf8());
            }
            chars.next();
        }
        first = false;
    }
    None
}

/// Digits with their `_`, decimal point and suffix (`10_000`, `1.5`, `5u64`).
fn number_length(rest: &str) -> usize {
    let mut length = 0;
    let mut chars = rest.chars().peekable();
    while let Some(c) = chars.next() {
        let decimal = c == '.' && chars.peek().is_some_and(char::is_ascii_digit);
        if c.is_ascii_alphanumeric() || c == '_' || decimal {
            length += 1;
        } else {
            break;
        }
    }
    length
}

fn push_word(line: &mut Line, word: &str, language: &str) {
    let own: &[&str] = match language {
        "go" => &GO_KEYWORDS,
        "python" => &PYTHON_KEYWORDS,
        "rust" => &RUST_KEYWORDS,
        _ => &[],
    };
    // Book ch. 13 (iterators): `chain` walks one list and then the other.
    match KEYWORDS.iter().chain(own).find(|k| **k == word) {
        Some(keyword) => line.tokens.push(Token::Keyword(keyword)),
        None => {
            line.names.push(word.to_string());
            if line.tokens.last() != Some(&Token::Name) {
                line.tokens.push(Token::Name);
            }
        }
    }
}

/// The numbers of each line of a log, sorted, because a translation may
/// reorder a sentence. What a translation may write differently reads the
/// same: `7,000`, `7.000` and `7 mil`; `0,7` and `0.7`; `13h`, `13:00` and
/// `1 p.m.`; `03/09` and `Sep 3`; `v7` and `version 7`.
///
/// Left out are the numbers a second run of the same program changes: the
/// column of a `file:line:column`, a measured duration such as `9.999s`, a
/// thread id, and anything else that is part of a word (a hash).
pub fn log_numbers(log: &str) -> Vec<Vec<String>> {
    log.lines().map(line_numbers).collect()
}

fn line_numbers(line: &str) -> Vec<String> {
    let thread = line.contains("thread '");
    let words: Vec<&str> = line
        .split_whitespace()
        .map(without_column)
        .flat_map(|word| word.split(|c: char| !(c.is_alphanumeric() || c == '.' || c == ',')))
        .map(|word| word.trim_matches(['.', ',']))
        .filter(|word| !word.is_empty())
        .collect();
    let mut numbers = Vec::new();
    for (at, word) in words.iter().enumerate() {
        // Book ch. 8 (vectors): `get` gives `None` past the end, where
        // indexing would panic.
        let next = words.get(at + 1).copied().unwrap_or_default();
        if let Some(month) = month_of(word) {
            let dated = [at.checked_sub(1).map(|at| words[at]), Some(next)]
                .into_iter()
                .flatten()
                .any(|word| word.starts_with(|c: char| c.is_ascii_digit()));
            if dated {
                numbers.push(month.to_string());
            }
        }
        let word = word
            .strip_prefix('v')
            .filter(|rest| rest.starts_with(|c: char| c.is_ascii_digit()))
            .unwrap_or(word);
        // `13h` and `0h07` are a time: hour, then minutes.
        let (hour, minutes) = word.split_once('h').unwrap_or((word, ""));
        let parts = if minutes.bytes().all(|b| b.is_ascii_digit()) {
            [hour, minutes]
        } else {
            [word, ""]
        };
        for (index, part) in parts.into_iter().enumerate() {
            let Some(mut number) = number_of(part) else {
                continue;
            };
            if thread && number.len() >= THREAD_ID_DIGITS {
                continue;
            }
            // The `00` of `13:00` says nothing that `13h` does not.
            if part == "00" {
                continue;
            }
            if index == 0 {
                number = scaled(number, next);
            }
            numbers.push(number);
        }
    }
    numbers.sort();
    numbers
}

/// `70 mil` is 70000 and `1 p.m.` is 13, judged by the word after.
fn scaled(number: String, next: &str) -> String {
    let Ok(value) = number.parse::<u64>() else {
        return number;
    };
    match next {
        "mil" | "thousand" => value.saturating_mul(1000).to_string(),
        "p.m" | "pm" if value < 12 => (value + 12).to_string(),
        _ => number,
    }
}

/// The number of an English month, long or short.
fn month_of(word: &str) -> Option<usize> {
    const MONTHS: [&str; 12] = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ];
    MONTHS
        .iter()
        .position(|month| word == *month)
        .map(|index| index + 1)
}

/// Thread ids are at least this long; line numbers in a panic are not.
const THREAD_ID_DIGITS: usize = 5;

/// `zz/qq.rs:111:22` without its `:22`. A time such as `07:07:07` keeps
/// all its parts, having no file name in front.
fn without_column(word: &str) -> &str {
    let trimmed = word.trim_end_matches([':', ')', ',']);
    let numeric = |part: &str| !part.is_empty() && part.bytes().all(|b| b.is_ascii_digit());
    // Book ch. 6 (`if let` chains) and ch. 8 (strings): `rsplit_once` cuts
    // at the last `:`.
    if let Some((rest, column)) = trimmed.rsplit_once(':')
        && let Some((file, line)) = rest.rsplit_once(':')
        && numeric(column)
        && numeric(line)
        && file.contains(['.', '/'])
    {
        return rest;
    }
    word
}

/// The number a word of a log is, if it is one: digits, maybe followed by a
/// short unit (`30s`, `512MB`).
fn number_of(word: &str) -> Option<String> {
    let end = word
        .find(|c: char| !(c.is_ascii_digit() || c == '.' || c == ','))
        .unwrap_or(word.len());
    let (number, unit) = word.split_at(end);
    let measured = number.contains('.') && matches!(unit, "s" | "ms" | "us" | "µs" | "ns");
    let short = unit.chars().count() <= 2 && unit.chars().all(char::is_alphabetic);
    (!number.is_empty() && short && !measured).then(|| normalize(number))
}

/// Drops thousands separators and leading zeros, and writes a decimal comma
/// as a point.
fn normalize(number: &str) -> String {
    let groups: Vec<&str> = number.split(['.', ',']).collect();
    let thousands = groups.len() > 1
        && (1..=3).contains(&groups[0].len())
        && groups[0] != "0"
        && groups[1..].iter().all(|group| group.len() == 3);
    let plain = if thousands {
        groups.concat()
    } else {
        number.replace(',', ".")
    };
    let trimmed = plain.trim_start_matches('0');
    if trimmed.is_empty() || trimmed.starts_with('.') {
        format!("0{trimmed}")
    } else {
        trimmed.to_string()
    }
}

// Book ch. 11 (unit tests): a `tests` module in the same file can reach the
// private helpers and limits it pins.
#[cfg(test)]
mod tests {
    use super::*;

    fn line(code: &str) -> Line {
        scan(code, "java").remove(0)
    }

    #[test]
    fn names_strings_and_comments_may_differ() {
        for (pt, en) in [
            ("long enviado = 1; // quando saiu", "long sent = 1; // when"),
            (
                "print(f\"oi {nome}\")  # fim",
                "print(f\"hello {name}\")  # end",
            ),
            (
                "select 'um'; -- comentario",
                "select 'one'; -- a longer comment",
            ),
            ("bolha.estourar(id)", "bubble.pop(id)"),
            ("zorb.blips.x()", "blips.x()"),
            ("./zz.sh &", "./zz-check.sh &"),
            (
                "g(zeta, { blip: bolha, qux: q });",
                "g(zeta, { blip, qux });",
            ),
            ("fn a<'a>(x: &'a str) {}", "fn b<'b>(y: &'b str) {}"),
        ] {
            assert_eq!(line(pt).tokens, line(en).tokens, "{pt} / {en}");
        }
    }

    #[test]
    fn code_may_not_differ() {
        for (pt, en) in [
            ("if a < b {", "if a <= b {"),
            ("while x {", "if x {"),
            ("a - b", "a b"),
            ("f(x, y)", "f(x)"),
            ("i--;", "i;"),
            ("#[test]", "#[ignore(x)]"),
        ] {
            assert_ne!(line(pt).tokens, line(en).tokens, "{pt} / {en}");
        }
    }

    #[test]
    fn numbers_keep_their_suffix_and_lose_separators() {
        assert_eq!(
            line("x = 10_000 + 5u64 + 1.5;").numbers(),
            ["10000", "5u64", "1.5"]
        );
        assert_eq!(line("utf8(int64)").numbers(), Vec::<&str>::new());
    }

    #[test]
    fn block_comments_and_long_strings_span_lines() {
        let lines = scan("a /* 1\n2 */ b\ns = \"\"\"3\n4\"\"\" + 5", "java");
        let numbers: Vec<Vec<&str>> = lines.iter().map(Line::numbers).collect();
        assert_eq!(numbers, [vec![], vec![], vec![], vec!["5"]]);
    }

    #[test]
    fn prose_starts_at_three_words_in_a_row() {
        assert!(!line("public class Zorb").tokens.is_empty());
        assert!(!line("zorb blip, 7 qq zz").prose);
        assert!(line("zorb the blip").prose);
        assert!(!line("zorb blip").prose);
        assert!(line("wait for the zorb, then retry (twice)").prose);
        assert!(!line("public static void main() {").prose);
        assert!(!line("a b c;").prose);
    }

    #[test]
    fn a_translated_log_has_the_same_numbers() {
        for (pt, en) in [
            ("7.000 blips, 0,7 s", "7,000 blips, 0.7 s"),
            ("70 mil zorbs", "70,000 zorbs"),
            ("às 13h e 0h07", "at 1 p.m. and 0:07"),
            ("às 13h", "at 13:00"),
            ("em 03/09", "on Sep 3"),
            ("versão 7 do zorb", "v7 of the zorb"),
            ("  --> zz/bolha.rs:111:22", "  --> zz/bubble.rs:111:99"),
            (
                "panicked at zz/qq.rs:111:22:",
                "panicked at zz/qq.rs:111:33:",
            ),
            ("thread 'demo' (99999) x", "thread 'demo' (88888) x"),
            ("ok  zorb 9.999s", "ok  blip 8.888s"),
            ("sha zz9zz9zz", "sha qq7qq7qq"),
        ] {
            assert_eq!(log_numbers(pt), log_numbers(en), "{pt} / {en}");
        }
    }

    #[test]
    fn a_changed_log_has_other_numbers() {
        for (pt, en) in [
            ("zz/qq.rs:111:22", "zz/qq.rs:112:22"),
            ("07:07:07 ok", "07:07:08 ok"),
            // Four digits are not a thread id.
            ("thread 'demo' (7777) x", "thread 'demo' (7778) x"),
            ("zorb 70s", "zorb 71s"),
            ("zorb 700 ms", "zorb 705 ms"),
            // Two digits after the separator are a decimal, three a thousand.
            ("7.70 zorbs", "770 zorbs"),
            ("0.700 blips", "700 blips"),
            ("777MB", "666MB"),
        ] {
            assert_ne!(log_numbers(pt), log_numbers(en), "{pt} / {en}");
        }
        // A unit of up to two letters leaves a number; a longer word does not.
        assert_eq!(log_numbers("7MB 7abc"), [["7"]]);
    }

    // Book ch. 11 (table tests): one loop over the list itself, so a keyword
    // added later is covered without touching the test.
    #[test]
    fn every_keyword_is_compared_as_written() {
        let read = |code: &str, language| scan(code, language).remove(0).tokens;
        for keyword in KEYWORDS.iter().chain(&PYTHON_KEYWORDS) {
            let code = format!("{keyword};");
            assert_ne!(read(&code, "python"), read("zorb;", "python"), "{keyword}");
        }
        assert_ne!(read("match;", "rust"), read("zorb;", "rust"));
        assert_ne!(read("go zorb()", "go"), read("zorb()", "go"));
        for word in GO_KEYWORDS {
            assert_eq!(read(word, "java"), read("zorb", "java"), "{word}");
        }
        // Where a word is not reserved it is a name like any other.
        for word in PYTHON_KEYWORDS {
            assert_eq!(read(word, "java"), read("zorb", "java"), "{word}");
        }
    }

    #[test]
    fn a_changed_program_word_is_not_a_translation() {
        for (pt, en) in [
            ("zz = True", "zz = False"),
            ("if zz and qq:", "if zz or qq:"),
            ("if zz is None:", "if zz is not None:"),
            ("volatile int zz;", "int qq zz;"),
            ("synchronized void zz() {}", "public void zz() {}"),
            ("SELECT zz FROM a LEFT JOIN b", "SELECT zz FROM a JOIN b"),
            ("zz == null", "zz == this"),
        ] {
            let (a, b) = (scan(pt, "python").remove(0), scan(en, "python").remove(0));
            assert_ne!(a.tokens, b.tokens, "{pt} / {en}");
            assert!(!a.prose && !b.prose, "{pt} / {en}");
        }
    }

    #[test]
    fn a_sentence_that_names_a_call_is_still_prose() {
        assert!(line("Use the tool zorb_blip(id) for blips.").prose);
    }

    #[test]
    fn two_slashes_divide_only_in_python() {
        let numbers = |language| scan("zz = qq // 7", language)[0].numbers().len();
        assert_eq!(numbers("python"), 1);
        assert_eq!(numbers("java"), 0);
    }

    #[test]
    fn dash_comments_and_apostrophes() {
        assert_eq!(line("zz; -- blip 7").numbers(), Vec::<&str>::new());
        assert_eq!(line("zz--; 7").numbers(), ["7"]);
        // An apostrophe after a letter opens no literal that would hide the 7.
        assert_eq!(line("zorb's 7 blips'").numbers(), ["7"]);
    }

    #[test]
    fn thousands_need_groups_of_exactly_three_digits() {
        for (written, read) in [
            ("7,000", "7000"),
            ("777.000", "777000"),
            ("7,00", "7.00"),
            ("7,0000", "7.0000"),
            ("7777,000", "7777.000"),
        ] {
            assert_eq!(log_numbers(written), [[read]], "{written}");
        }
    }

    #[test]
    fn words_after_a_number_scale_it() {
        for (written, read) in [
            ("7 mil", "7000"),
            ("7 thousand", "7000"),
            ("11 p.m.", "23"),
            ("12 p.m.", "12"),
        ] {
            assert_eq!(log_numbers(written), [[read]], "{written}");
        }
    }

    #[test]
    fn a_line_with_the_marks_of_a_statement_is_not_prose() {
        for code in [
            "for zz in blips: qq(zz)",
            "public static int zorb(int a)",
            "SELECT zz FROM blips",
            "zz a b < qq",
            "if zorb is ready:",
            "give me zz[0]",
            "zz run the qq(7)",
        ] {
            assert!(!line(code).prose, "{code}");
        }
        // Each mark alone turns a sentence into a statement. The characters
        // are spelled out, so dropping one from `has_code_mark` fails here.
        assert!(line("zorb the blip").prose);
        let marks = ["{", "}", "=", ";"];
        for mark in marks.iter().chain(&SPACED_OPERATORS).chain(&SQL_CLAUSES) {
            let code = format!("zorb the blip {mark}");
            assert!(!line(&code).prose, "{code}");
        }
    }

    /// The numbers of every line of a block, to see what was read.
    fn numbers_of(code: &str, language: &str) -> Vec<String> {
        scan(code, language)
            .iter()
            .flat_map(Line::numbers)
            .map(String::from)
            .collect()
    }

    #[test]
    fn a_glob_opens_no_block_comment() {
        for code in [
            "rm ./*.tmp\nzz 7",
            "- Path=/zorb/**\nzz: 7",
            "ls blips/* qq\nzz 7",
            "rm -r /*\nzz 7",
            "ls zorb/*\nzz 7\nls */",
        ] {
            assert_eq!(numbers_of(code, "java"), ["7"], "{code}");
        }
        // Where the language has no block comments, a closer changes nothing.
        for language in ["shell", "config", "python"] {
            assert_eq!(numbers_of("zz /*\n7 */", language), ["7"], "{language}");
        }
        for language in ["java", "sql"] {
            assert!(numbers_of("zz /*\n7 */", language).is_empty(), "{language}");
        }
    }

    #[test]
    fn two_slashes_inside_a_word_or_a_url_are_code() {
        for language in ["java", "shell", "config"] {
            let code = "zz http://h/x --max-time 7";
            assert_eq!(numbers_of(code, language), ["7"], "{language}");
        }
        assert_eq!(numbers_of("zz blips//qq 7", "java"), ["7"]);
        for language in ["shell", "config", "sql", "python"] {
            assert_eq!(numbers_of("zz // 7", language), ["7"], "{language}");
        }
        let marks = ";,(){}[]".chars().map(|mark| format!("zz{mark}// 7"));
        for code in ["zz // 7".to_string(), "// 7".to_string()]
            .into_iter()
            .chain(marks)
        {
            assert!(numbers_of(&code, "java").is_empty(), "{code}");
        }
        // A script says what it is in its first line.
        assert_eq!(numbers_of("#!/bin/sh\nzz // 7", "java"), ["7"]);
    }

    #[test]
    fn two_dashes_end_a_command_in_shell() {
        for language in ["java", "shell", "config"] {
            let code = "zorb exec blip -- qq 7";
            assert_eq!(numbers_of(code, language), ["7"], "{language}");
        }
        assert!(numbers_of("-- 7", "java").is_empty());
        // Unless the line goes on from a command above.
        assert_eq!(numbers_of("zorb exec blip \\\n  -- qq 7", "shell"), ["7"]);
        assert!(numbers_of("zz -- 7", "sql").is_empty());
        assert!(numbers_of("SELECT zz\nFROM qq -- 7", "java").is_empty());
    }

    #[test]
    fn a_hash_is_no_comment_in_sql() {
        assert_eq!(numbers_of("zz # 7", "sql"), ["7"]);
        for language in ["java", "shell", "config", "python"] {
            assert!(numbers_of("zz # 7", language).is_empty(), "{language}");
        }
    }

    /// Asserts that two blocks differ only in what a translation may change.
    fn same(pt: &str, en: &str, language: &str) {
        let tokens = |code| {
            scan(code, language)
                .into_iter()
                .map(|line| line.tokens)
                .collect::<Vec<_>>()
        };
        assert_eq!(tokens(pt), tokens(en), "{language}: {pt} / {en}");
    }

    #[test]
    fn a_string_over_several_lines_is_one_text() {
        // Rust.
        same(
            "zz(\"um bolha 7\nfim 8\");\nqq(9)",
            "zz(\"one 70 bubble\nthe last end, 80 of them\");\nqq(9)",
            "rust",
        );
        // C# verbatim: a doubled quote stays inside, a backslash escapes nothing.
        same(
            "zz = @\"diga \"\"oi\"\" 7\nfim\\\";",
            "zz = @\"say 70\nthe end\\\";",
            "other",
        );
        // PHP, with either quote.
        same("$zz = 'um 7\nfim';", "$zz = 'one more\nend 8';", "other");
        // C, continued with a backslash.
        same("zz = \"um 7 \\\nfim\";", "zz = \"one \\\nend 8\";", "other");
        // SQL, where a quote is doubled.
        same("zz = 'um 7\nfim';", "zz = 'it''s 8\nthe end';", "sql");
        same("zz = 'um';", "zz = 'it''s';", "sql");
        // Both ways of writing a verbatim interpolated string.
        for open in ["$@", "@$"] {
            let code = format!("zz = {open}\"um \\\";\nqq(7)");
            assert_eq!(numbers_of(&code, "other"), ["7"], "{code}");
        }
        // Rust raw strings, where a bare quote is text.
        same(
            "zz = r#\"{\n\"um\": \"bolha 7\"\n}\"#;",
            "zz = r#\"{\n\"one\": \"bubble 8\"\n}\"#;",
            "rust",
        );
        assert_eq!(numbers_of("zz = r##\"a \"# b\"##; 7", "rust"), ["7"]);
        // The code after the closing quote is still read.
        assert_eq!(numbers_of("zz(\"a\nb\", 7)", "rust"), ["7"]);
    }

    #[test]
    fn a_quote_that_nothing_closes_opens_no_string() {
        assert_eq!(numbers_of("zz \" qq\n7", "rust"), ["7"]);
        assert_eq!(numbers_of("zz(b'\"');\n7\nqq(\"a\")", "rust"), ["7"]);
        // A lifetime is not a string, even with another quote below.
        assert_eq!(numbers_of("fn zz<'a>\n7\nqq<'b>", "rust"), ["7"]);
        // Nor is an escaped quote in a shell.
        assert_eq!(numbers_of("zz it\\ \\'s\n7\n'qq'", "shell"), ["7"]);
    }
}
