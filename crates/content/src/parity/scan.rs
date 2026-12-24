//! A small reader of code blocks, enough to tell what a translation may
//! change (names, strings, comments) from what it may not (lines, numbers,
//! operators, structure). It is not a parser of any language.
//!
//! Every line is read alone: nothing a line opens reaches the next one, so
//! no misread quote can hide what follows it. A string or a comment is left
//! out of the comparison only when it certainly opens and closes on its
//! line; in any doubt the whole line is compared as written.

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
    /// Every number of the line as written, strings, comments and prose
    /// included.
    numbers: Vec<String>,
    pub tokens: Vec<Token>,
    /// The names of the line, in order, with keywords left out.
    pub names: Vec<String>,
    /// The line reads as a sentence, not as a statement: a plan or a prompt
    /// written where code goes. Only its numbers can be held to parity.
    pub prose: bool,
}

impl Line {
    pub fn numbers(&self) -> Vec<&str> {
        // Book ch. 13 (iterators): `map` turns each `String` into a borrow.
        self.numbers.iter().map(String::as_str).collect()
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

/// `match` is reserved in Rust too. `unsafe` changes what a function may do.
const RUST_KEYWORDS: [&str; 2] = ["match", "unsafe"];

/// A `suspend` function of Kotlin can only be called from a coroutine.
const KOTLIN_KEYWORDS: [&str; 1] = ["suspend"];

/// Reserved words that Portuguese also writes inside a name: `do` ("of the")
/// and `for`, as in `notas-do-dia`.
const NAME_WORDS: [&str; 2] = ["do", "for"];

/// `go` starts a goroutine in Go; elsewhere it is the English for `ir`.
const GO_KEYWORDS: [&str; 1] = ["go"];

/// Stands in a line for a string that was left out. No block holds it.
const TEXT: char = '\u{1}';

/// Reads a block into its lines. `language` adds its own reserved words and
/// says which comment markers it has.
pub fn scan(code: &str, language: &str) -> Vec<Line> {
    // Book ch. 13 (closures): `map` sees one line and nothing else, which is
    // the whole rule of this reader.
    code.lines().map(|line| read_line(line, language)).collect()
}

fn read_line(line: &str, language: &str) -> Line {
    // Book ch. 6 (`Option`): `None` means "not sure", so the line is kept.
    let code = without_text(line, language);
    let mut found = tokenize(code.as_deref().unwrap_or(line), language);
    found.numbers = numbers_of(line);
    // A trailing comment full of words must not turn the statement before it
    // into a sentence.
    let before = &line[..first_mark(line)];
    found.prose = is_prose(line, language)
        && (before.trim().is_empty() || is_prose(before, language))
        && !runs_after_comment(line, language);
    join_names(&mut found.tokens);
    found
}

/// Where something that may be a comment starts, in any language, spaced or
/// not: the end of the line when nothing does. Cutting too early only makes
/// fewer lines read as prose, so this need not know the language.
fn first_mark(line: &str) -> usize {
    // Book ch. 8 (strings): `find` gives the byte position of a match, always
    // on a character boundary.
    ["//", "/*", "#", "--"]
        .iter()
        .filter_map(|mark| line.find(mark))
        .min()
        .unwrap_or(line.len())
}

fn has_block_comments(language: &str) -> bool {
    !matches!(language, "shell" | "config" | "python" | "ruby")
}

/// Whether something follows a `*/`: it may be code that runs after a block
/// comment, so the line is not a sentence however many words the comment has.
fn runs_after_comment(line: &str, language: &str) -> bool {
    // Book ch. 6 (`Option`): `split_once` gives `None` without a `*/`.
    has_block_comments(language)
        && line
            .split_once("*/")
            .is_some_and(|(_, tail)| !tail.trim().is_empty())
}

/// The line without its comments and with `TEXT` for each string, or `None`
/// when one of them may not start or end where it seems to.
fn without_text(line: &str, language: &str) -> Option<String> {
    let blocks = has_block_comments(language);
    let mut kept = String::new();
    // Book ch. 4 (slices): `rest` is a view into the line that only moves
    // forward, so no text is copied to look ahead.
    let mut rest = line;
    while let Some(first) = rest.chars().next() {
        let read = &line[..line.len() - rest.len()];
        if starts_line_comment(read, rest, language) {
            // On the line that closes a block comment, the marker may be
            // inside that comment and the code after `*/` still runs.
            if blocks && rest.contains("*/") {
                return None;
            }
            // An odd quote in a "comment" may close a string from above.
            let paired = |mark| rest.matches(mark).count() % 2 == 0;
            return (paired('"') && paired('`')).then_some(kept);
        }
        let used = if blocks && rest.starts_with("/*") {
            kept.push(' ');
            block_comment_length(read, rest, language)?
        } else if matches!(first, '"' | '\'') {
            kept.push(TEXT);
            string_length(read, rest, language)?
        } else if first == '`' || rest.starts_with("\\\"") || rest.starts_with("\\'") {
            // A template or a command holds code, and an escaped quote
            // outside a string means the pairs cannot be told.
            return None;
        } else {
            kept.push(first);
            first.len_utf8()
        };
        rest = &rest[used..];
    }
    Some(kept)
}

/// Whether the rest of the line is certainly a comment. A marker counts only
/// in a language that has it, at the start of the line, after a space or
/// after a statement, so a URL, a path, `$#` or `i--` stay code.
fn starts_line_comment(read: &str, rest: &str, language: &str) -> bool {
    let after = |marks: &str| {
        read.is_empty() || read.ends_with(|c: char| c.is_whitespace() || marks.contains(c))
    };
    let trimmed = read.trim_end();
    let after_statement = trimmed.is_empty() || trimmed.ends_with([';', '{', '}']);
    let spaced = |marker: &str| {
        rest.strip_prefix(marker)
            .is_some_and(|after| after.chars().next().is_none_or(char::is_whitespace))
    };
    // `${x/ #a/b}` is still inside its expansion. Which `}` closes it is not
    // worth telling: any `${` before and `}` after leave a doubt.
    let expanding = read.contains("${") && rest.contains('}');
    // In `a\ #b` the space is part of the word.
    let mut back = read.chars().rev();
    let escaped = back.next().is_some() && back.next() == Some('\\');
    let slashes = after(";{}")
        && rest.starts_with("//")
        && match language {
            "shell" | "config" | "python" | "ruby" | "sql" => false,
            // A block of no declared language may be Python, which divides
            // with `//`.
            "other" => after_statement,
            _ => true,
        };
    let hash = match language {
        // `{` and `}` do not count here: `${#a}` is the length of `a`.
        "shell" | "config" | "python" | "ruby" => {
            after(";") && !expanding && !escaped && rest.starts_with('#')
        }
        "php" => after(";{}") && spaced("#"),
        _ => false,
    };
    let dashes = language == "sql" && after(";{}") && spaced("--");
    slashes || hash || dashes
}

/// The length of the `/* */` at the start of `rest`, if it is certainly a
/// comment: a glob such as `a/*` or `/*/bin` is not.
fn block_comment_length(read: &str, rest: &str, language: &str) -> Option<usize> {
    // In a block of no declared language, `ls /* x */` may be two globs.
    let trimmed = read.trim_end();
    if language == "other" && !(trimmed.is_empty() || trimmed.ends_with([';', '{', '}'])) {
        return None;
    }
    let length = rest[2..].find("*/")? + 4;
    let apart = |c: char| c.is_whitespace() || ";,(){}[]".contains(c);
    let opens = read.chars().next_back().is_none_or(apart);
    let closes = rest[length..].chars().next().is_none_or(apart);
    (opens && closes).then_some(length)
}

/// The words that may stand right before a quote: `f".."`, `rb'..'`,
/// `N'..'`.
const PREFIXES: [&str; 9] = ["r", "b", "f", "u", "br", "rb", "fr", "n", "x"];

/// The length of the string at the start of `rest`, if it is certain where it
/// starts and ends.
fn string_length(read: &str, rest: &str, language: &str) -> Option<usize> {
    let quote = rest.chars().next()?;
    let in_word = |c: char| c.is_alphanumeric() || c == '_';
    // Book ch. 13 (iterators): `rsplit` cuts from the end, so the first piece
    // is the word that touches the quote.
    let word = read
        .rsplit(|c: char| !in_word(c))
        .next()
        .unwrap_or_default();
    let prefixed = PREFIXES
        .iter()
        .any(|prefix| prefix.eq_ignore_ascii_case(word))
        || word == "E";
    // `don't` opens nothing, and `/"/` is a regular expression.
    if (!word.is_empty() && !prefixed) || read.ends_with(['/', '\\']) {
        return None;
    }
    // `?'` is one character in Ruby, not the start of a string.
    if language == "ruby" && read.ends_with('?') {
        return None;
    }
    // Whether `\` escapes depends on the language and the kind of string: the
    // end is certain only when both readings agree.
    let body = &rest[1..];
    let end = body.find(quote)?;
    let slashes = body[..end].len() - body[..end].trim_end_matches('\\').len();
    if slashes % 2 == 1 {
        return None;
    }
    // In a shell, `"$(..)"` holds code with quotes of its own.
    let may_run = matches!(language, "shell" | "config" | "other") && quote == '"';
    if may_run && (body[..end].contains("$(") || body[..end].contains('`')) {
        return None;
    }
    // A quote that touches a word after it was not the end of a string.
    (!body[end + 1..].starts_with(in_word)).then_some(end + 2)
}

/// The tokens and names of what is left of a line.
fn tokenize(code: &str, language: &str) -> Line {
    let mut found = Line::default();
    let mut rest = code;
    // The character before `rest`.
    let mut before = ' ';
    while let Some(first) = rest.chars().next() {
        let used = if first == TEXT {
            found.tokens.push(Token::Text);
            1
        } else if first.is_ascii_digit() {
            let length = number_length(rest);
            let number = rest[..length].replace('_', "");
            found.tokens.push(Token::Number(number));
            length
        } else if first.is_alphabetic() || first == '_' {
            let length = rest
                .find(|c: char| !(c.is_alphanumeric() || c == '_'))
                .unwrap_or(rest.len());
            let word = &rest[..length];
            let read = &code[..code.len() - rest.len()];
            if NAME_WORDS.contains(&word) && in_hyphenated_name(read, &rest[length..]) {
                push_name(&mut found, word);
            } else {
                let modifier = modifies(read, &rest[length..]);
                push_word(&mut found, word, language, modifier);
            }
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
    found
}

/// Whether a hyphen glues the word between `read` and `after` to another one.
/// The two dashes of a flag such as `--for` glue it to nothing.
fn in_hyphenated_name(read: &str, after: &str) -> bool {
    // Book ch. 8 (strings): `strip_suffix` and `strip_prefix` give what is
    // left beyond the hyphen, if there is one.
    read.strip_suffix('-')
        .is_some_and(|read| read.ends_with(char::is_alphanumeric))
        || after
            .strip_prefix('-')
            .is_some_and(|after| after.starts_with(char::is_alphabetic))
}

/// Every number of a raw line, wherever it stands: `int64`, `\n5` and a
/// number in a comment too.
fn numbers_of(line: &str) -> Vec<String> {
    let mut numbers = Vec::new();
    let mut rest = line;
    while let Some(start) = rest.find(|c: char| c.is_ascii_digit()) {
        // Book ch. 8 (strings): the whole line up to the digit, because
        // `rest` no longer holds what came before an earlier number.
        let read = &line[..line.len() - rest.len() + start];
        // In `t9Zorb` the word after the digit is the rest of the name,
        // which may be translated: it is no suffix.
        let mut length = if in_name(read) && word_follows(&rest[start..]) {
            digits_length(&rest[start..])
        } else {
            number_length(&rest[start..])
        };
        // `1,5` in Portuguese is `1.5` in English: between digits the two
        // marks are one. Only here: the tokens still tell `f(1,5)` from
        // `f(1.5)`.
        while let Some(tail) = rest[start + length..].strip_prefix(['.', ','])
            && tail.starts_with(|c: char| c.is_ascii_digit())
        {
            length += 1 + number_length(tail);
        }
        let number = rest[start..start + length].replace('_', "");
        numbers.push(number.replace(',', "."));
        rest = &rest[start + length..];
    }
    numbers
}

/// The words in a row, split only by spaces, that make a line a sentence.
const PROSE_WORDS: usize = 3;

/// A sentence has several plain words in a row and none of the marks a
/// statement needs.
fn is_prose(line: &str, language: &str) -> bool {
    // `//` divides in Python; elsewhere it starts a comment.
    let floor_division = language == "python" && line.split_whitespace().any(|word| word == "//");
    if floor_division || has_code_mark(line) {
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
const SPACED_OPERATORS: [&str; 25] = [
    "<", ">", "<=", ">=", "!=", "+", "-", "*", "/", "%", "**", "&&", "||", "&", "|", "^", "&^",
    "<<", ">>", ">>>", "->", "<-", "?", "?:", "??",
];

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

/// Whether a digit right after `read` is part of a name. The letter of an
/// escape such as `\n` or `\x4F` belongs to no name.
fn in_name(read: &str) -> bool {
    let mut back = read.chars().rev();
    match back.next() {
        Some('n' | 'r' | 't' | 'x' | 'u' | 'U') if back.next() == Some('\\') => false,
        Some(c) => c.is_alphabetic() || c == '_',
        None => false,
    }
}

/// Whether the digits at the start of `rest` are followed by a capitalised
/// word (`Zorb`), and not by a unit (`ms`, `M`, `GiB`) or hex (`ffee`, `Fee`).
fn word_follows(rest: &str) -> bool {
    // Book ch. 13 (iterators): `take_while` stops at the first non-letter.
    let after = &rest[digits_length(rest)..];
    let word: Vec<char> = after.chars().take_while(|c| c.is_alphabetic()).collect();
    // Book ch. 6 (`matches!` and slice patterns): `Zor..`, or the camel case
    // of `OfZorb`, whose first word is only two letters long.
    let capitalised = match word[..] {
        [first, second, third, ref tail @ ..] if first.is_uppercase() && second.is_lowercase() => {
            third.is_lowercase()
                || (third.is_uppercase() && tail.first().is_some_and(|c| c.is_lowercase()))
        }
        _ => false,
    };
    capitalised && word.iter().any(|c| !c.is_ascii_hexdigit())
}

/// The digits at the start of `rest`, with `_` and decimal points between
/// them, and no letters.
fn digits_length(rest: &str) -> usize {
    // Book ch. 8 (strings): every byte counted here is ASCII, so the length
    // is always on a character boundary.
    let bytes = rest.as_bytes();
    let digit = |at: usize| bytes.get(at).is_some_and(u8::is_ascii_digit);
    let mut length = 0;
    while digit(length) || (matches!(bytes.get(length), Some(b'.' | b'_')) && digit(length + 1)) {
        length += 1;
    }
    length
}

/// A number that starts a word: digits with their `_`, decimal point and
/// suffix or unit (`10_000`, `1.5`, `10ms`, `0xFF_FF`, `5_i32`). Any other
/// `_` ends the number: in `42_zorb` a name follows.
fn number_length(rest: &str) -> usize {
    let hex = rest.starts_with("0x") || rest.starts_with("0X");
    let mut length = 0;
    let mut chars = rest.char_indices().peekable();
    while let Some((at, c)) = chars.next() {
        let next = chars.peek().map_or(' ', |&(_, next)| next);
        let decimal = c == '.' && next.is_ascii_digit();
        let grouped = c == '_'
            && (next.is_ascii_digit()
                || (hex && next.is_ascii_hexdigit())
                || is_type_suffix(&rest[at + 1..]));
        if c.is_ascii_alphanumeric() || decimal || grouped {
            length += 1;
        } else {
            break;
        }
    }
    length
}

/// Whether `rest` starts with a whole Rust number type, as in `5_u64`.
fn is_type_suffix(rest: &str) -> bool {
    let word = rest
        .split(|c: char| !(c.is_alphanumeric() || c == '_'))
        .next()
        .unwrap_or_default();
    // Book ch. 6 (`if let` and `Option`): `strip_prefix` gives `None` when
    // the word does not start so.
    word.strip_prefix(['u', 'i', 'f'])
        .is_some_and(|size| ["8", "16", "32", "64", "128", "size"].contains(&size))
}

/// Whether a `suspend` between `read` and `after` modifies something. It is
/// a soft keyword of Kotlin (`val suspend = 1` is legal), so it counts only
/// before what it can modify: `fun`, a receiver, the `(` of a function type,
/// the `{` of a lambda or the next line.
fn modifies(read: &str, after: &str) -> bool {
    let read = read.trim_end();
    // Book ch. 8 (strings): `rsplit` cuts from the end, so the first piece is
    // the last word read.
    let last_word = read.rsplit(|c: char| !c.is_alphanumeric()).next();
    // The name a `val` or `var` declares, or a member, as in `a.suspend`.
    let named = matches!(last_word, Some("val" | "var")) || read.ends_with('.');
    !named
        && after
            .trim_start()
            .chars()
            .next()
            .is_none_or(|c| c.is_alphabetic() || matches!(c, '_' | '(' | '{' | '@'))
}

fn push_word(line: &mut Line, word: &str, language: &str, modifier: bool) {
    let own: &[&str] = match language {
        "go" => &GO_KEYWORDS,
        "python" => &PYTHON_KEYWORDS,
        "rust" => &RUST_KEYWORDS,
        "kotlin" if modifier => &KOTLIN_KEYWORDS,
        _ => &[],
    };
    // Book ch. 13 (iterators): `chain` walks one list and then the other.
    match KEYWORDS.iter().chain(own).find(|k| **k == word) {
        Some(keyword) => line.tokens.push(Token::Keyword(keyword)),
        None => push_name(line, word),
    }
}

fn push_name(line: &mut Line, word: &str) {
    line.names.push(word.to_string());
    if line.tokens.last() != Some(&Token::Name) {
        line.tokens.push(Token::Name);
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

/// The number of an English month written with three letters (`Jan`, `Sep`).
/// Full names are not read, except `May`.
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
    fn every_number_of_the_line_is_read() {
        assert_eq!(
            line("x = 10_000 + 5u64 + 1.5 + 7_i32;").numbers(),
            ["10000", "5u64", "1.5", "7i32"]
        );
        // Inside a name, a string, an escape and a comment too.
        assert_eq!(
            line(r#"utf8(int64, "a\n5 %d9"); // 3"#).numbers(),
            ["8", "64", "5", "9", "3"]
        );
        // A name goes on after `_`: a translation may change what follows.
        assert_eq!(line("p99_zorb").numbers(), ["99"]);
        assert_eq!(line("p99_bolha").numbers(), ["99"]);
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
    fn a_capitalised_word_after_digits_in_a_name_is_no_suffix() {
        for (pt, en) in [
            ("var t9Zorb = 1;", "var t9Blip = 1;"),
            ("kv7Lontra();", "kv7Walrus();"),
            ("runQx4OfLontra();", "runQx4OfWalrus();"),
            ("qq = 42_umbrela + 1;", "qq = 42_umbrella + 1;"),
            ("qq = 6_inteiro", "qq = 6_integer"),
            ("qq = 8_fatias", "qq = 8_full"),
            ("x = wq3Lontra_i32Zorb;", "x = wq3Walrus_i32Blip;"),
        ] {
            assert_eq!(line(pt).numbers(), line(en).numbers(), "{pt} / {en}");
            assert_eq!(line(pt).tokens, line(en).tokens, "{pt} / {en}");
        }
    }

    #[test]
    fn units_short_suffixes_and_hex_after_a_letter_are_compared() {
        for (pt, en) in [
            (r#"zz("QT10S");"#, r#"zz("QT10M");"#),
            (r#"zz("Q1Y2M");"#, r#"zz("Q1Y2D");"#),
            ("// limite=K10ms", "// limit=K10s"),
            ("color: #a0ff00;", "color: #a0ee00;"),
            (r##"zz("#c0ffee")"##, r##"zz("#c0ffed")"##),
            (r#"zz("a1f3b")"#, r#"zz("a1f3c")"#),
            (r#"fmt("%n5L")"#, r#"fmt("%n5")"#),
            // Mixed case hex is no word, and neither is a unit.
            ("sha b7Fee", "sha b7Fed"),
            ("zz K5Hz", "zz K5s"),
            ("zz K5MHz", "zz K5GHz"),
            ("zz K5GiB", "zz K5MiB"),
            ("zz K5Gi", "zz K5Mi"),
            (r"zz\x4Fqq", r"zz\x4Eqq"),
            (r"zz\n5Mbps", r"zz\n5Kbps"),
        ] {
            assert_ne!(line(pt).numbers(), line(en).numbers(), "{pt} / {en}");
        }
    }

    #[test]
    fn a_changed_number_is_read_with_its_suffix() {
        for (pt, en) in [
            ("wait(10ms);", "wait(10s);"),
            ("wait(10ms);", "wait(11ms);"),
            ("x = 1e5;", "x = 1e6;"),
            ("x = 0xFF;", "x = 0xFE;"),
            ("x = 0xFF_AA;", "x = 0xFF_AB;"),
            ("x = 5L;", "x = 5;"),
            ("x = 1_000;", "x = 1_001;"),
            ("x = 5_i32;", "x = 5_i64;"),
            ("x = 5_usize;", "x = 5_u8;"),
            ("x = 5_f32;", "x = 5_f64;"),
            ("zorb(v2);", "zorb(v3);"),
            ("int64 zz;", "int32 zz;"),
            ("kv7Zorb();", "kv8Zorb();"),
            ("42_zorb", "43_zorb"),
            (r"zz\n5ms", r"zz\n5s"),
            (r"zz\t7L", r"zz\t7"),
            ("sha 7q7z", "sha 7p7z"),
            (r"zz\x4F", r"zz\x4E"),
            (r"zz\u00e9", r"zz\u00e8"),
        ] {
            assert_ne!(line(pt).numbers(), line(en).numbers(), "{pt} / {en}");
        }
    }

    #[test]
    fn every_spaced_operator_makes_a_statement() {
        for (pt, en) in [
            (
                "return zorbs - 1 if ok else zorbs",
                "return zorbs + 1 if ok else zorbs",
            ),
            ("return mask zorb bits % two", "return mask zorb bits / two"),
            (
                "return mask zorb bits << two",
                "return mask zorb bits >> two",
            ),
            ("return mask zorb bits | two", "return mask zorb bits & two"),
            ("return mask zorb bits ^ two", "return mask zorb bits | two"),
            ("zorb the blip -> two", "zorb the blip - two"),
            (
                "return zorb is ok ? one : two",
                "return zorb is ok ? one ! two",
            ),
            ("return zorb to the ** two", "return zorb to the * two"),
            ("return zorb or the ?? two", "return zorb or the || two"),
            ("return zorb or the ?: two", "return zorb or the || two"),
            ("return bits of zorb >>> two", "return bits of zorb >> two"),
            (
                "return value from the <- zorbs",
                "return value from the - zorbs",
            ),
            ("return bits of zorb &^ two", "return bits of zorb & two"),
        ] {
            let (a, b) = (line(pt), line(en));
            assert!(!a.prose && !b.prose, "{pt} / {en}");
            assert_ne!(a.symbols(), b.symbols(), "{pt} / {en}");
        }
        // Spelled out, so dropping one from the list fails here.
        for mark in [
            "-", "%", "**", "<<", ">>", ">>>", "|", "&", "^", "&^", "->", "<-", "?", "?:", "??",
        ] {
            assert!(!line(&format!("zorb the blip {mark} qq")).prose, "{mark}");
        }
        let python = |code| scan(code, "python").remove(0);
        assert!(!python("return zorb and blip // two").prose);
        assert!(line("return zorb and blip // two").prose);
    }

    #[test]
    fn a_line_comment_marker_before_a_closing_block_comment_hides_nothing() {
        for (language, marker) in [
            ("java", "//"),
            ("rust", "//"),
            ("go", "//"),
            ("kotlin", "//"),
            ("js-ts", "//"),
            ("c-cpp", "//"),
            ("csharp", "//"),
            ("php", "//"),
            ("php", "#"),
            ("sql", "--"),
            ("other", "//"),
        ] {
            for (pt, en) in [
                ("if (a < b) {", "if (a > b) {"),
                ("x = a;", "x = !a;"),
                ("zz(a, b)", "zz(a)"),
            ] {
                let read = |word, code| scan(&format!("; {marker} {word} */ {code}"), language);
                assert_ne!(
                    read("nota", pt)[0].symbols(),
                    read("note", en)[0].symbols(),
                    "{language} {marker}: {pt}"
                );
            }
        }
        let tail = |word, op| line(&format!("see // {word} */ if (a {op} b) {{"));
        assert_ne!(tail("nota", "<").tokens, tail("note", ">").tokens);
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

    const LANGUAGES: [&str; 13] = [
        "java", "rust", "python", "go", "kotlin", "js-ts", "shell", "config", "sql", "c-cpp",
        "csharp", "php", "ruby",
    ];

    /// Whether the two blocks read differently: in numbers, tokens or both.
    fn differs(pt: &str, en: &str, language: &str) -> bool {
        scan(pt, language) != scan(en, language)
    }

    /// Lines that open, or seem to open, something that does not end on them.
    const ODD_OPENERS: [&str; 65] = [
        r"tr '\\' '/' < a",
        r#"s.replace(/"/g, x);"#,
        r"s.split(/`/);",
        r"return /`/.test(s);",
        r#"let p = r"C:\dir\";"#,
        r#"fn f<'a>(s: &'a str) { g("'") }"#,
        r#"echo \""#,
        "echo ${#a}",
        "-- sh -c run",
        "i++ // next one please",
        "# if AA",
        "ls /* && cat */",
        r"echo \'",
        r#"#it's "x"#,
        r#"zz;#say "x"#,
        r#"$a=1;#don't "x"#,
        r#"x=1//say "hi"#,
        r#"zz = 1#say """""#,
        r#"x=1//say `"#,
        r#"x=1/*say ` */"#,
        r#"x=1//say @"x"#,
        r#"zz " qq \"#,
        "zz ` qq",
        "cat <<A <<B; A",
        "zz \"$(cat <<EOF",
        "?><p>say \"x</p>",
        r#"zz=1--say 'x"#,
        r#"n="$(tr -d '"' < in)""#,
        "n=\"$(",
        r#"zz = $@""a"";"#,
        "if (a) /`/.test(s);",
        "i++ / 2; // ` tick",
        "default:// a ` tick",
        "<p>Use ` here</p>",
        "$$ say 'x $$;",
        "<p>it's</p>",
        "du -sh /*",
        "- /*",
        "/*",
        "zz; /*",
        "VALUES (N'', 1);",
        r"zz = E'a\' b';",
        "SELECT 1; # don't 'x",
        "a >#it's",
        "zz(?\") # \"",
        // D1: a refused opener, then its closing line.
        "const s = w / 2 + `",
        "a(<br />, `",
        "const s = a - `",
        "a > `",
        "if (ok) `",
        "tag<T>`",
        "`${items.map(i => `",
        "if c == b'a' { s.push_str(\"",
        "SELECT a # b, '",
        // D2: a length in a shell.
        r##"n="${#a}""##,
        // D3: loose backticks and tight globs.
        "<p>tick (`)</p>",
        "rm -rf dist/*",
        "cd $(pwd) /*",
        "x=`cat f | wc`",
        // D4: a quote in a regular expression.
        r#"s.replace(/"/g, pad(5), "x");"#,
        // Plain openers of every multi-line form.
        "zz = \"\"\"",
        "zz = \'\'\'",
        "zz = @\"",
        "zz = r#\"",
        "cat <<EOF",
    ];

    #[test]
    fn no_line_hides_the_lines_after_it() {
        // Book ch. 11 (table tests): every opener in every language.
        for first in ODD_OPENERS {
            for language in LANGUAGES.iter().chain(&["other"]) {
                // What the closing line of a string or comment looks like.
                for between in ["total", "`;", "\";", "';", "*/"] {
                    let numbers = |n| format!("{first}\n{between}\nsleep({n});\nt = \"`x`\"; /**/");
                    assert!(
                        differs(&numbers(5), &numbers(50), language),
                        "{language}: {first}"
                    );
                    let compare = |op| format!("{first}\n{between}\nif (a {op} b)\n\"`x`\" */ '");
                    assert!(
                        differs(&compare("<"), &compare("<="), language),
                        "{language}: {first}"
                    );
                }
            }
        }
    }

    #[test]
    fn a_change_on_the_line_of_a_doubtful_mark_is_read() {
        for (code, language) in [
            (r#"s.replace(/"/g, x < y, "z");"#, "js-ts"),
            (r"s.replace(/'/g, q).pad(a < b, '0')", "js-ts"),
            (r"fn f<'a>(x: &'a u8) where T < U", "rust"),
            (r#"total"; if (a < b) f("x")"#, "java"),
            (r#"a " b < c"#, "java"),
            ("x = `a < b`", "js-ts"),
            (r#"n="$(test a < b)""#, "shell"),
            (r#"echo \"a < b\""#, "shell"),
            (r"echo 'a\' < b 'c'", "shell"),
            ("ls /* a < b */*", "other"),
            ("cp a/* < b c/**/d", "go"),
            ("zz /* a < b", "java"),
            (r#"fim # x"; if a < b"#, "python"),
            ("http://h/x < y", "java"),
            ("total // (a < b)", "other"),
            ("zz # a < b", "sql"),
            ("zorb exec -- qq < y", "shell"),
        ] {
            let other = code.replace('<', "<=");
            assert!(differs(code, &other, language), "{language}: {code}");
        }
    }

    /// What the gate sees: numbers always, tokens unless a side is prose.
    fn reported(pt: &str, en: &str, language: &str) -> bool {
        let (pt, en) = (scan(pt, language).remove(0), scan(en, language).remove(0));
        pt.numbers() != en.numbers() || (!pt.prose && !en.prose && pt.tokens != en.tokens)
    }

    #[test]
    fn what_only_looks_like_a_comment_hides_nothing() {
        const HASH: [&str; 5] = ["shell", "config", "python", "ruby", "php"];
        // Book ch. 11 (table tests): a pair of lines and the languages where
        // the mark really is a comment, which are not asked about.
        let cases: [(&str, &str, &[&str]); 10] = [
            ("echo ${#a} && ls > out", "echo ${#a} && ls >> out", &[]),
            ("[ ${#x} -gt y ] && rm f", "[ ${#x} -gt y ] || rm f", &[]),
            ("echo ${a}#${b} > f", "echo ${a}#${b} >> f", &[]),
            ("echo ${x/ #a/b} > f", "echo ${x/ #a/b} >> f", &[]),
            ("  -- sh -c run && rm x", "  -- sh -c run || rm x", &["sql"]),
            ("-- a > b", "-- a < b", &["sql"]),
            ("# if AA < BB", "# if AA <= BB", &HASH),
            ("  # x < y", "  # x <= y", &HASH),
            (
                "ls /* && cat */",
                "ls /* || cat */",
                &[
                    "java", "rust", "go", "kotlin", "js-ts", "sql", "c-cpp", "csharp", "php",
                ],
            ),
            ("i++ // next one please", "i-- // next one please", &[]),
        ];
        for (pt, en, skipped) in cases {
            for language in LANGUAGES.iter().chain(&["other"]) {
                if !skipped.contains(language) {
                    assert!(reported(pt, en, language), "{language}: {pt} / {en}");
                }
            }
        }
    }

    #[test]
    fn the_words_of_a_trailing_comment_do_not_make_prose() {
        for comment in [
            "// next one please",
            "# it's the next one",
            "/* next one please",
            "-- next one please",
        ] {
            for language in LANGUAGES.iter().chain(&["other"]) {
                let code = format!("i++ {comment}");
                assert!(!scan(&code, language)[0].prose, "{language}: {code}");
            }
        }
        assert!(line("zorb the blip // um").prose);
        assert!(line("# zorb the blip").prose);
    }

    #[test]
    fn a_mark_glued_to_a_statement_hides_nothing() {
        for (pt, en, language) in [
            ("i++// next one please", "i--// next one please", "go"),
            ("i++# next one please", "i--# next one please", "ruby"),
            ("echo ${x/${y}/ #z} > f", "echo ${x/${y}/ #z} >> f", "shell"),
            (r"echo ${x/\}/ #z} > f", r"echo ${x/\}/ #z} >> f", "shell"),
            (r"echo a\ #b > f", r"echo a\ #b >> f", "shell"),
            (r"echo a\;#b > f", r"echo a\;#b >> f", "shell"),
        ] {
            assert!(reported(pt, en, language), "{language}: {pt} / {en}");
        }
    }

    #[test]
    fn a_ruby_character_literal_opens_no_string() {
        for quote in ["?'", "?\""] {
            let pt = format!("zz = {quote} + a < b + {}", &quote[1..]);
            assert!(reported(&pt, &pt.replace('<', "<="), "ruby"), "{pt}");
        }
    }

    #[test]
    fn a_point_and_a_comma_between_digits_are_one_number() {
        for (pt, en) in [
            ("zz(\"1,5\")", "zz(\"1.5\")"),
            ("// 1.000 zz", "// 1,000 zz"),
            ("zorb the blip 1,5", "zorb the blip 1.5"),
        ] {
            assert!(!reported(pt, en, "java"), "{pt} / {en}");
        }
        for (pt, en) in [
            ("zz(\"1.5\")", "zz(\"15\")"),
            ("// 1,000", "// 1000"),
            ("f(1,5)", "f(1.5)"),
            ("f(1.2,3)", "f(1,2.3)"),
        ] {
            for language in LANGUAGES.iter().chain(&["other"]) {
                assert!(reported(pt, en, language), "{language}: {pt} / {en}");
            }
        }
    }

    #[test]
    fn a_string_or_comment_of_one_line_is_left_out() {
        for (pt, en, language) in [
            ("zz(\"a: (um)\")", "zz(\"one, two\")", "java"),
            (r#"zz("say \n oi")"#, r#"zz("say \n hi")"#, "java"),
            ("zz(f'oi, {a}')", "zz(f'hello {a}!')", "python"),
            ("zz = N'um, dois'", "zz = N'one'", "sql"),
            ("zz = E'um?'", "zz = E'one'", "sql"),
            ("zz = @\"um, a\"", "zz = @\"one\"", "csharp"),
            ("zz = 'um''s, a'", "zz = 'one''more'", "sql"),
            ("echo 'oi, $(x)'", "echo 'hello'", "shell"),
            ("zz(a) // um: sim's", "zz(a) // one, two's", "java"),
            ("zz(a) # um: sim", "zz(a) # one, two", "python"),
            ("zz(a) #um: sim", "zz(a) #one, two", "shell"),
            ("zz(a); # um: sim", "zz(a); # one, two", "php"),
            ("zz; /* um: sim */", "zz; /* one, two */", "other"),
            ("zz -- um: sim", "zz -- one, two", "sql"),
            ("zz(a /* um: */, b)", "zz(a /* one, */, b)", "c-cpp"),
        ] {
            assert!(!differs(pt, en, language), "{language}: {pt} / {en}");
        }
    }

    #[test]
    fn a_reserved_word_inside_a_hyphenated_name_is_part_of_the_name() {
        for (pt, en) in [
            ("cat zorbs-do-dia.txt", "cat daily-zorbs.txt"),
            ("./do-zorb.sh", "./zorb.sh"),
            ("open zorbs-do;", "open zorbs;"),
            ("x = \u{60}blip-for-zorb\u{60}", "x = \u{60}zorb-blip\u{60}"),
        ] {
            assert!(!reported(pt, en, "shell"), "{pt} / {en}");
        }
        // On its own, or after a flag's dashes, the word is still compared.
        for (pt, en) in [("zz; do", "zz; zorb"), ("zz --for", "zz --zorb")] {
            assert!(reported(pt, en, "shell"), "{pt} / {en}");
        }
    }

    #[test]
    fn a_modifier_of_a_function_is_compared() {
        for (pt, en, language) in [
            ("unsafe fn zorb() {}", "fn blip() {}", "rust"),
            ("suspend fun zorb() {}", "fun blip() {}", "kotlin"),
        ] {
            assert!(reported(pt, en, language), "{language}: {pt} / {en}");
        }
        // Elsewhere both are names that a translation may change.
        for word in ["unsafe", "suspend"] {
            let pt = format!("{word} zorb();");
            assert!(!reported(&pt, "blip();", "java"), "{word}");
        }
    }

    #[test]
    fn suspend_is_a_keyword_only_where_it_modifies() {
        // As a name, a translation may change it (Kotlin's soft keyword).
        for (pt, en) in [
            ("val pausa = 1", "val suspend = 1"),
            ("var pausa: Boolean = true", "var suspend: Boolean = true"),
            ("zz(pausa, b)", "zz(suspend, b)"),
            ("if (pausa) zz()", "if (suspend) zz()"),
            ("zz = a.pausa", "zz = a.suspend"),
            ("val pausa by lazy { 1 }", "val suspend by lazy { 1 }"),
        ] {
            assert!(!reported(pt, en, "kotlin"), "{pt} / {en}");
        }
        for (with, without) in [
            ("private suspend fun zorb()", "private fun zorb()"),
            ("suspend inline fun zorb()", "inline fun zorb()"),
            ("val f: suspend () -> Unit", "val f: () -> Unit"),
            (
                "fun zz(f: suspend Zorb.() -> Unit)",
                "fun zz(f: Zorb.() -> Unit)",
            ),
            ("zz(suspend { blip() })", "zz({ blip() })"),
            ("suspend", "zorb"),
        ] {
            assert!(reported(with, without, "kotlin"), "{with} / {without}");
        }
    }

    #[test]
    fn a_block_comment_exists_only_where_the_language_has_it() {
        // Here `/*` is a path or a glob, so what follows is code.
        for language in ["shell", "config", "python", "ruby"] {
            assert!(
                reported("zz; /* < */", "zz; /* > */", language),
                "{language}"
            );
        }
        for language in ["java", "kotlin", "sql", "other"] {
            assert!(
                !reported("zz; /* < */", "zz; /* > */", language),
                "{language}"
            );
        }
    }

    #[test]
    fn code_after_a_closing_block_comment_is_not_prose() {
        for language in [
            "java", "rust", "go", "kotlin", "js-ts", "c-cpp", "sql", "other",
        ] {
            for (pt, en) in [
                ("veja a nota */ count++", "see the note */ count--"),
                ("see the note */ count++", "see the note */ count--"),
                ("/* veja a nota */ count++", "/* see the note */ count--"),
            ] {
                assert!(reported(pt, en, language), "{language}: {pt} / {en}");
            }
        }
        assert!(line("zorb the blip */").prose);
    }

    #[test]
    fn a_marker_is_a_comment_only_where_the_language_has_it() {
        let symbols = |code, language| scan(code, language)[0].symbols().len();
        for language in ["shell", "config", "python", "sql"] {
            assert_eq!(symbols("zz // <", language), 3, "{language}");
        }
        assert_eq!(symbols("zz # <", "sql"), 2);
        assert_eq!(symbols("zz #<", "java"), 2);
        assert_eq!(symbols("zz /* < */", "python"), 5);
        assert_eq!(symbols("zz -- <", "java"), 3);
        assert_eq!(symbols("zz--; <", "java"), 4);
        assert_eq!(symbols("a#<", "shell"), 2);
    }
}
