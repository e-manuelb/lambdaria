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
    /// One or more names in a row: `String nome` and `String name` are both
    /// one `Name`, and so are `user name` and `usuário`.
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
const KEYWORDS: [&str; 31] = [
    "if", "else", "elif", "for", "foreach", "while", "do", "loop", "switch", "match", "case",
    "break", "continue", "return", "yield", "throw", "raise", "try", "catch", "except", "finally",
    "await", "async", "defer", "static", "const", "let", "var", "mut", "true", "false",
];

/// What the reader is inside of when a line ends.
#[derive(Clone, Copy)]
enum Open {
    Code,
    BlockComment,
    /// A string that may span lines, with the text that closes it.
    LongText(&'static str),
}

/// Reads a block into its lines.
pub fn scan(code: &str) -> Vec<Line> {
    let mut open = Open::Code;
    code.lines()
        .map(|line| {
            let mut read = scan_line(line, &mut open);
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
    if line.contains(['{', '}', '=', ';']) {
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

/// Drops what a translated name may bring or take with it: the object
/// shorthand, where `{ agente, sinal: corte }` is `{ agent, signal }`.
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
fn scan_line(line: &str, open: &mut Open) -> Line {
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
            Open::Code => {}
        }
        let Some(first) = rest.chars().next() else {
            return found;
        };
        if starts_line_comment(rest, before) {
            return found;
        }
        if let Some(after) = rest.strip_prefix("/*") {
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
        let used = if first == '"' || (first == '\'' && !before.is_alphanumeric()) {
            match text_length(rest, first) {
                Some(length) => {
                    found.tokens.push(Token::Text);
                    length
                }
                None => {
                    found.tokens.push(Token::Symbol(first));
                    1
                }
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
            push_word(&mut found, &rest[..length]);
            length
        } else {
            if !first.is_whitespace() {
                found.tokens.push(Token::Symbol(first));
            }
            first.len_utf8()
        };
        // A dotted or hyphenated path is one name, however many words the
        // translation needs: `loja.pedidos` and `example.shop.orders`,
        // `testes.sh` and `unit-tests.sh`.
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

/// `//` anywhere; `#` and `--` only where a comment is usually written, at
/// the start or after a space and followed by one, so `#include`, `#[..]`
/// and `i--` stay code.
fn starts_line_comment(rest: &str, before: char) -> bool {
    let spaced = |marker: &str| {
        before.is_whitespace()
            && rest
                .strip_prefix(marker)
                .is_some_and(|after| after.chars().next().is_none_or(char::is_whitespace))
    };
    rest.starts_with("//") || spaced("#") || spaced("--")
}

/// The bytes of the literal at the start of `rest`, quotes included, or
/// `None` when the line does not close it (a Rust lifetime, an apostrophe).
fn text_length(rest: &str, quote: char) -> Option<usize> {
    let mut escaped = false;
    for (at, c) in rest.char_indices().skip(1) {
        if escaped {
            escaped = false;
        } else if c == '\\' {
            escaped = true;
        } else if c == quote {
            return Some(at + 1);
        }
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

fn push_word(line: &mut Line, word: &str) {
    match KEYWORDS.iter().find(|keyword| **keyword == word) {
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
/// same: `1,000`, `1.000` and `1 mil`; `0,5` and `0.5`; `14h`, `14:00` and
/// `2 p.m.`; `01/11` and `Nov 1`; `v2` and `version 2`.
///
/// Left out are the numbers a second run of the same program changes: the
/// column of a `file:line:column`, a measured duration such as `0.255s`, a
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
        // `14h` and `0h10` are a time: hour, then minutes.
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
            // The `00` of `14:00` says nothing that `14h` does not.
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

/// `60 mil` is 60000 and `2 p.m.` is 14, judged by the word after.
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

/// `src/main.rs:16:29` without its `:29`. A time such as `09:00:12` keeps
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
        scan(code).remove(0)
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
            ("usuario.salvar(id)", "user.save(id)"),
            ("loja.pedidos.x()", "shop.x()"),
            ("./testes.sh &", "./unit-tests.sh &"),
            (
                "f(url, { agent: agente, signal: s });",
                "f(url, { agent, signal });",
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
        let lines = scan("a /* 1\n2 */ b\ns = \"\"\"3\n4\"\"\" + 5");
        let numbers: Vec<Vec<&str>> = lines.iter().map(Line::numbers).collect();
        assert_eq!(numbers, [vec![], vec![], vec![], vec!["5"]]);
    }

    #[test]
    fn prose_starts_at_three_words_in_a_row() {
        assert!(!line("public class Rtt").tokens.is_empty());
        assert!(!line("return value").prose);
        assert!(line("wait for it, then retry (twice)").prose);
        assert!(!line("public static void main() {").prose);
        assert!(!line("a b c;").prose);
    }

    #[test]
    fn a_translated_log_has_the_same_numbers() {
        for (pt, en) in [
            ("1.000 pedidos, 0,5 s", "1,000 orders, 0.5 s"),
            ("60 mil por hora", "60,000 per hour"),
            ("às 14h e 0h10", "at 2 p.m. and 0:10"),
            ("às 14h", "at 14:00"),
            ("em 01/11", "on Nov 1"),
            ("versão 2 no ar", "v2 is live"),
            ("  --> src/reles.rs:7:33", "  --> src/relay.rs:7:36"),
            (
                "panicked at src/main.rs:3:37:",
                "panicked at src/main.rs:3:35:",
            ),
            ("thread 'main' (71925) x", "thread 'main' (71923) x"),
            ("ok  escola 0.255s", "ok  school 0.246s"),
            ("sha e580d4b1", "sha dac35507"),
        ] {
            assert_eq!(log_numbers(pt), log_numbers(en), "{pt} / {en}");
        }
    }

    #[test]
    fn a_changed_log_has_other_numbers() {
        for (pt, en) in [
            ("src/main.rs:16:29", "src/main.rs:17:29"),
            ("09:00:12 ok", "09:00:13 ok"),
            // Four digits are not a thread id.
            ("thread 'main' (7192) x", "thread 'main' (7193) x"),
            ("timeout 30s", "timeout 31s"),
            ("took 300 ms", "took 305 ms"),
            // Two digits after the separator are a decimal, three a thousand.
            ("1.50 reais", "150 reais"),
            ("0.500 kg", "500 kg"),
            ("512MB", "256MB"),
        ] {
            assert_ne!(log_numbers(pt), log_numbers(en), "{pt} / {en}");
        }
        // A unit of up to two letters leaves a number; a longer word does not.
        assert_eq!(log_numbers("5MB 5abc"), [["5"]]);
    }
}
