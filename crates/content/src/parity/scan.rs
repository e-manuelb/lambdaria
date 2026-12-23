//! A small, language-blind reader of code blocks, enough to tell what a
//! translation may change (names, strings, comments) from what it may not
//! (lines, numbers, operators, structure). It is not a parser of any
//! language: both sides of a pair go through the same rules, so a construct
//! it misreads is misread twice and still compares equal.

use super::strings::{
    End, Escape, Strings, carries_on, closing, delimited_close, heredoc_word, regex_length, strings,
};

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
enum Open {
    Code,
    /// How many `/*` are still open.
    BlockComment(usize),
    /// A string that goes on to a later line, with the text that closes it.
    Str {
        close: String,
        escape: Escape,
    },
}

/// What one line leaves for the next.
struct State {
    open: Open,
    /// The words that end the heredocs opened so far, first one first.
    heredocs: Vec<String>,
    /// Set for the rest of the block once quotes can no longer be trusted to
    /// pair up: no string goes on below its line.
    single_lines: bool,
    /// Inside the page around `<?php ... ?>`, where quotes are loose.
    page: bool,
}

/// Which comment markers a block has.
// Book ch. 5 (structs): named flags read better than a row of `bool`
// arguments.
#[derive(Clone, Copy)]
struct Syntax {
    /// `//` to the end of the line.
    slashes: bool,
    /// `//` and `/*` are comments even right after a word.
    tight_slashes: bool,
    /// `/* */`.
    blocks: bool,
    /// `#` to the end of the line.
    hash: bool,
    /// Where a `#` with no space after it is a comment too.
    tight_hash: TightHash,
    /// `--` anywhere; at the start of a line or after `;` it is a comment
    /// in every block, as a shell ends a command's options with it.
    dashes: bool,
    /// `--` is a comment even right after a word.
    tight_dashes: bool,
}

#[derive(Clone, Copy)]
enum TightHash {
    Never,
    Always,
    /// PHP, where `#[` opens an attribute.
    NotAttribute,
    /// At the start of a word, so `$#` and `a#b` stay code.
    WordStart,
}

/// The markers of a block. Most items name no language of their own, so a
/// block of the default one may well be a script or a query: the first line
/// of a script and the capitals of a query give them away.
fn syntax(language: &str, code: &str) -> Syntax {
    let script = matches!(language, "shell" | "config" | "python" | "ruby");
    let query = language == "sql";
    Syntax {
        slashes: !script && !query,
        // Java is left out: it is the language of a block that declares none,
        // which may well hold a path or a command.
        tight_slashes: matches!(
            language,
            "rust" | "go" | "kotlin" | "js-ts" | "csharp" | "c-cpp" | "php" | "sql"
        ),
        blocks: !script,
        hash: !query,
        tight_hash: match language {
            "python" | "ruby" => TightHash::Always,
            "php" => TightHash::NotAttribute,
            "shell" | "config" => TightHash::WordStart,
            _ => TightHash::Never,
        },
        tight_dashes: query,
        dashes: query || (!script && words_of(code).any(|word| SQL_CLAUSES.contains(&word))),
    }
}

fn words_of(code: &str) -> impl Iterator<Item = &str> {
    code.split(|c: char| !c.is_alphanumeric())
}

/// Reads a block into its lines. `language` adds its own reserved words and
/// says which comment markers it has.
pub fn scan(code: &str, language: &str) -> Vec<Line> {
    // A script says what it is in its first line.
    let language = if code.starts_with("#!") {
        "shell"
    } else {
        language
    };
    let syntax = syntax(language, code);
    let strings = strings(language);
    let mut state = State {
        open: Open::Code,
        heredocs: Vec::new(),
        // A `$$` body of SQL is loose text: an apostrophe in it pairs with
        // nothing.
        single_lines: language == "sql" && code.contains("$$"),
        page: language == "php" && code.contains("<?"),
    };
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
            let reader = Reader {
                line,
                later,
                syntax,
                strings: &strings,
                language,
            };
            let mut read = reader.scan_line(continued, &mut state);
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

/// What stays the same while one line is read.
// Book ch. 10 (lifetimes): every borrow here lives as long as the block.
struct Reader<'a> {
    line: &'a str,
    later: &'a [&'a str],
    syntax: Syntax,
    strings: &'a Strings,
    language: &'a str,
}

/// What a quote turned out to be.
enum Quote {
    /// A whole string of this many bytes.
    Whole(usize),
    /// A string that goes on below.
    Opens(String, Escape),
    /// A string whose end can no longer be found.
    Lost,
    /// A lone mark.
    Stray,
}

impl Reader<'_> {
    // Book ch. 4 (slices): `rest` is a view into the line that only moves
    // forward, so no text is copied while reading.
    fn scan_line(&self, continued: bool, state: &mut State) -> Line {
        let line = self.line;
        let mut found = Line::default();
        let mut rest = line;
        // The character before `rest`, to tell `don't` from the start of `'x'`.
        let mut before = ' ';
        let ends_heredoc = |word: &String| line.trim().trim_end_matches([';', ',', ')']) == word;
        // A marker inside a heredoc body opens nothing.
        let in_heredoc = !state.heredocs.is_empty();
        if state.heredocs.first().is_some_and(ends_heredoc) {
            state.heredocs.remove(0);
        }
        // Set after a `//` or `/*` that was not taken for a comment: it may
        // still be one, so nothing opened after it goes on below.
        let mut doubtful = false;
        // Where the regular expression being read ends.
        let mut regex_end = 0;
        loop {
            match &state.open {
                Open::BlockComment(depth) => {
                    let Some(end) = rest.find("*/") else {
                        if self.nests() {
                            state.open = Open::BlockComment(depth + rest.matches("/*").count());
                        }
                        return found;
                    };
                    let inner = if self.nests() {
                        rest[..end].matches("/*").count()
                    } else {
                        0
                    };
                    state.open = match depth + inner - 1 {
                        0 => Open::Code,
                        left => Open::BlockComment(left),
                    };
                    rest = &rest[end + 2..];
                    // There may be another `*/` to read on this line.
                    continue;
                }
                Open::Str { close, escape } => match closing(rest, close, *escape) {
                    End::At(used) => {
                        before = rest[..used].chars().next_back().unwrap_or(' ');
                        rest = &rest[used..];
                        state.open = Open::Code;
                    }
                    End::Open => return found,
                    // Read this line, and the rest of the block, as code.
                    End::Lost => {
                        state.single_lines = true;
                        state.open = Open::Code;
                    }
                },
                Open::Code => {}
            }
            let Some(first) = rest.chars().next() else {
                return found;
            };
            let at = line.len() - rest.len();
            let read = &line[..at];
            let in_regex = at < regex_end;
            if !in_regex {
                let trimmed = read.trim_end();
                let after_statement = (trimmed.is_empty() && !continued) || trimmed.ends_with(';');
                // With no declared language, `//` may well divide: in the
                // middle of a statement, take it for a comment only when it
                // hides nothing but words.
                let division = self.language == "other"
                    && !ends_statement(trimmed)
                    && rest.strip_prefix("//").is_some_and(|after| {
                        after.contains(|c: char| {
                            c.is_ascii_digit() || "+-*/%=<>&|^()[]{}".contains(c)
                        })
                    });
                if !division && starts_line_comment(rest, before, after_statement, self.syntax) {
                    // In PHP `?>` leaves the code even from a comment.
                    state.page |= self.language == "php" && rest.contains("?>");
                    return found;
                }
                if self.language == "js-ts" {
                    if let Some(length) = regex_length(read, rest) {
                        regex_end = at + length;
                    } else if first == '/' && !rest.starts_with("/*") {
                        // It may be a division or a regular expression the
                        // reader missed, with a lone quote or backtick in it.
                        doubtful = true;
                    }
                }
                // An unclosed comment is valid nowhere, and a glob such as
                // `./*.tmp` has its `/*` inside a word.
                if self.syntax.blocks
                    && state.heredocs.is_empty()
                    && !state.page
                    && (opens_comment(before) || (self.syntax.tight_slashes && before != '\\'))
                    && let Some(after) = rest.strip_prefix("/*")
                    && self.closes_comment(trimmed, after)
                {
                    rest = after;
                    state.open = Open::BlockComment(1);
                    continue;
                }
                // Java is the language of a block that declares none, so a `#`
                // there may be the comment of a script; TOML, among the
                // configuration files, takes one right after a word.
                // MySQL takes `#` for a comment too, and a Java block may
                // be a script.
                doubtful |= (self.syntax.slashes
                    && (self.syntax.tight_slashes || before != ':')
                    && (rest.starts_with("//") || rest.starts_with("/*")))
                    || (matches!(self.language, "java" | "config" | "sql") && first == '#');
                if self.language == "php" {
                    if rest.starts_with("?>") {
                        state.page = true;
                    } else if rest.starts_with("<?php") || rest.starts_with("<?=") {
                        state.page = false;
                    }
                }
            }
            // An escaped quote outside a string opens none.
            let escaped = first == '\\' && rest[1..].starts_with(['"', '\'', '`', '\\']);
            let here_string = rest.starts_with("<<<") && self.strings.heredoc == Some("<<");
            // Ruby writes one character as `?"`.
            let character = self.language == "ruby"
                && !before.is_alphanumeric()
                && first == '?'
                && rest[1..].starts_with(['"', '\''])
                && !rest[2..].starts_with(char::is_alphanumeric);
            let used = if escaped || character || here_string {
                let length = if here_string { 3 } else { 2 };
                let marks = rest[..length].chars().map(Token::Symbol);
                found.tokens.extend(marks);
                before = ' ';
                rest = &rest[length..];
                continue;
            } else if rest.starts_with("'\"'") {
                // A quote between quotes, as in `b'"'`, opens no string.
                found.tokens.push(Token::Text);
                3
            } else if matches!(first, '"' | '\'' | '`') {
                let may_span = state.heredocs.is_empty()
                    && !state.single_lines
                    && !state.page
                    && !doubtful
                    && !in_regex;
                match self.quote(read, rest, before, may_span) {
                    Quote::Whole(length) => {
                        found.tokens.push(Token::Text);
                        length
                    }
                    // `"$(` left open, or with a heredoc inside: the quotes
                    // that follow do not pair up.
                    Quote::Lost => {
                        state.single_lines = true;
                        found.tokens.push(Token::Symbol(first));
                        1
                    }
                    Quote::Opens(close, escape) => {
                        found.tokens.push(Token::Text);
                        state.open = Open::Str { close, escape };
                        return found;
                    }
                    Quote::Stray => {
                        // The next quote may be the end of what this
                        // apostrophe was taken not to open.
                        doubtful |= first == '\'' && before.is_alphanumeric();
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
                push_word(&mut found, &rest[..length], self.language);
                length
            } else {
                if let Some(marker) = self.strings.heredoc
                    && !in_heredoc
                    && let Some(word) = heredoc_word(rest, marker)
                {
                    state.heredocs.push(word.to_string());
                }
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

    /// Whether the `/*` after `read` is closed where a comment would be.
    /// `after` is the rest of its line.
    fn closes_comment(&self, read: &str, after: &str) -> bool {
        // Java is also what most blocks of no declared language hold, so
        // there a path or a glob must not pass for a comment.
        let guarded = matches!(self.language, "java" | "other");
        if after.contains("*/") {
            return self.language != "other" || ends_statement(read);
        }
        if !guarded {
            return self.later.iter().any(|line| line.contains("*/"));
        }
        if self.language == "java" {
            let placed = ends_statement(read) || read.ends_with(['(', ')', ',']);
            return placed && self.later.iter().any(|line| line.contains("*/"));
        }
        // With no language, only the shape of a documentation comment: `/*`
        // alone on its line, then lines that start with `*`.
        let opens = read.is_empty() && !after.starts_with(|c: char| !(c == '*' || c == ' '));
        opens
            && self
                .later
                .iter()
                .map(|line| line.trim())
                .take_while(|line| line.starts_with('*'))
                .any(|line| line.ends_with("*/"))
    }

    /// Whether a `/*` inside a comment opens another one.
    fn nests(&self) -> bool {
        matches!(self.language, "rust" | "kotlin")
    }

    /// Reads the quote at the start of `rest`. With `may_span` false the
    /// string has to close on this line.
    fn quote(&self, read: &str, rest: &str, before: char, may_span: bool) -> Quote {
        let Some(quote) = rest.chars().next() else {
            return Quote::Stray;
        };
        // An apostrophe after a letter starts no literal, except in the shell
        // and PHP, whose loose text is all in comments and heredocs.
        let word = read
            .rsplit(|c: char| !(c.is_alphanumeric() || c == '_'))
            .next()
            .unwrap_or_default();
        let prefix = self
            .strings
            .prefixes
            .iter()
            .any(|prefix| prefix.eq_ignore_ascii_case(word));
        let apostrophe = quote == '\''
            && !prefix
            && self.strings.heredoc.is_none()
            && (before.is_alphanumeric() || before == '\\');
        // In Rust a `'` is a character only as `'x'` or `'\..'`; any other
        // is a lifetime.
        let lifetime = self.language == "rust"
            && quote == '\''
            && !(rest[1..].starts_with('\\') || rest.chars().nth(2) == Some('\''));
        if lifetime {
            return Quote::Stray;
        }
        // A backtick in the text of a tag, `<p>Use `</p>`, is only a mark.
        let may_span =
            may_span && !(self.language == "js-ts" && quote == '`' && !starts_value(read));
        let raw = self
            .strings
            .delimited
            .and_then(|kind| delimited_close(kind, read, rest));
        let listed = self.strings.forms.iter().find(|form| {
            rest.starts_with(form.open)
                && read.ends_with(form.prefix)
                && !(apostrophe && form.open == "'")
        });
        // Book ch. 6 (`match` on a tuple of options): a raw string wins over
        // the plain form of the same quote.
        let (opening, close, escape) = match (raw, listed) {
            (Some(close), _) => (1, close, Escape::None),
            (None, Some(form)) => (form.open.len(), form.close.to_string(), form.escape),
            (None, None) => {
                if apostrophe {
                    return Quote::Stray;
                }
                let (close, escape) = (&rest[..1], Escape::Backslash);
                return match closing(&rest[1..], close, escape) {
                    End::At(length) => Quote::Whole(length + 1),
                    _ if may_span && self.continues(close) => {
                        Quote::Opens(close.to_string(), escape)
                    }
                    _ => Quote::Stray,
                };
            }
        };
        let ends = |text: &str| closing(text, &close, escape);
        let closes = |line: &&str| matches!(ends(line), End::At(_));
        match ends(&rest[opening..]) {
            End::At(length) => Quote::Whole(opening + length),
            End::Lost => Quote::Lost,
            // An unclosed string is valid nowhere.
            End::Open if may_span && self.later.iter().any(closes) => Quote::Opens(close, escape),
            End::Open => Quote::Stray,
        }
    }

    /// Whether a `\` at the end of this line, and of each one after it, leads
    /// to the line that closes the string.
    fn continues(&self, close: &str) -> bool {
        if !(self.strings.continued && carries_on(self.line)) {
            return false;
        }
        for line in self.later {
            if matches!(closing(line, close, Escape::Backslash), End::At(_)) {
                return true;
            }
            if !carries_on(line) {
                break;
            }
        }
        false
    }
}

/// Whether a JavaScript template may start after `read`: where a value does,
/// or right after the name of its tag function.
fn starts_value(read: &str) -> bool {
    let trimmed = read.trim_end();
    let word = trimmed
        .rsplit(|c: char| !(c.is_alphanumeric() || c == '_'))
        .next()
        .unwrap_or_default();
    let tagged = trimmed.len() == read.len() && !word.is_empty();
    tagged
        || trimmed.is_empty()
        || trimmed.ends_with("=>")
        || trimmed.ends_with(|c: char| "=(,:[{?+|&;".contains(c))
        || matches!(
            word,
            "return" | "yield" | "await" | "case" | "of" | "in" | "else" | "throw" | "default"
        )
}

/// Whether what was read so far is nothing, or a finished statement.
fn ends_statement(read: &str) -> bool {
    read.is_empty() || read.ends_with([';', '{', '}'])
}

/// Whether a comment marker may follow `before`: the start of the line, a
/// space or the end of a statement, not the middle of a path or a URL.
fn opens_comment(before: char) -> bool {
    before.is_whitespace() || ";,(){}[]".contains(before)
}

/// `#` and `--` where a comment is usually written, after a space and
/// followed by one, so `#include`, `#[..]` and `i--` stay code; some
/// languages take a `#` with less around it.
fn starts_line_comment(rest: &str, before: char, after_statement: bool, syntax: Syntax) -> bool {
    let spaced = |marker: &str| {
        before.is_whitespace()
            && rest
                .strip_prefix(marker)
                .is_some_and(|after| after.chars().next().is_none_or(char::is_whitespace))
    };
    // Not `://`, and not the escaped slash of a pattern.
    let slashes = rest.starts_with("//")
        && (opens_comment(before) || (syntax.tight_slashes && !":\\".contains(before)));
    let tight_hash = rest.starts_with('#')
        && match syntax.tight_hash {
            TightHash::Never => false,
            TightHash::Always => true,
            TightHash::NotAttribute => !rest.starts_with("#["),
            TightHash::WordStart => before.is_whitespace() || ";&|()<>".contains(before),
        };
    (syntax.slashes && slashes)
        || tight_hash
        || (syntax.tight_dashes && rest.starts_with("--"))
        || (syntax.hash && spaced("#"))
        || ((syntax.dashes || after_statement) && spaced("--"))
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
        let lines = scan("a; /* 1\n2 */ b\ns = \"\"\"3\n4\"\"\" + 5", "java");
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
            assert!(
                numbers_of("zz; /*\n7 */", language).is_empty(),
                "{language}"
            );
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
            "csharp",
        );
        // PHP, with either quote.
        same("$zz = 'um 7\nfim';", "$zz = 'one more\nend 8';", "php");
        // C, continued with a backslash.
        same("zz = \"um 7 \\\nfim\";", "zz = \"one \\\nend 8\";", "c-cpp");
        // SQL, where a quote is doubled.
        same("zz = 'um 7\nfim';", "zz = 'it''s 8\nthe end';", "sql");
        same("zz = 'um';", "zz = 'it''s';", "sql");
        // Both ways of writing a verbatim interpolated string.
        for open in ["$@", "@$"] {
            let code = format!("zz = {open}\"um \\\";\nqq(7)");
            assert_eq!(numbers_of(&code, "csharp"), ["7"], "{code}");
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
    /// The line after `first` changes, and the same quote comes back later.
    /// The change must be read, whatever `first` leaves behind.
    fn change_is_read(first: &str, quote: &str, language: &str) {
        let code = |number| format!("{first}\nzorb {number}\nqq({quote}x{quote})");
        assert_ne!(
            scan(&code(5), language),
            scan(&code(50), language),
            "{language}: {first}"
        );
    }

    #[test]
    fn a_stray_quote_hides_nothing_below_it() {
        for (first, quote, language) in [
            (r"tr '\\' '/' < a", "'", "shell"),
            (r#"s.replace(/"/g, x);"#, "\"", "js-ts"),
            (r"s.split(/`/);", "`", "js-ts"),
            (r"return /`/.test(s);", "`", "js-ts"),
            (r#"let p = r"C:\dir\";"#, "\"", "rust"),
            (r#"let p = br"C:\dir\";"#, "\"", "rust"),
            (r#"fn f<'a>(s: &'a str) { g("'") }"#, "\"", "rust"),
            (r#"echo \""#, "\"", "shell"),
            (r"echo \'", "'", "shell"),
            (r#"#it's "x"#, "\"", "shell"),
            (r#"zz;#say "x"#, "\"", "shell"),
            (r#"#don't "x"#, "\"", "php"),
            (r#"$a=1;#don't "x"#, "\"", "php"),
            (r#"$a=1//say "x"#, "\"", "php"),
            (r#"x=1//say "hi"#, "\"", "java"),
            (r#"zz = 1#say "x"#, "\"", "python"),
            (r#"zz = 1#say """"#, "\"\"\"", "python"),
            (r#"x=1//say `"#, "`", "go"),
            (r#"x=1//say `"#, "`", "js-ts"),
            (r#"x=1/*say ` */"#, "`", "js-ts"),
            (r#"x=1//say "x"#, "\"", "rust"),
            (r#"x=1//say """"#, "\"\"\"", "kotlin"),
            (r#"x=1//say @"x"#, "\"", "csharp"),
            (r#"x=1//say "x"#, "\"", "c-cpp"),
            (r#"zz = 1#say "x"#, "\"", "ruby"),
            (r#"zz = /"/"#, "\"", "ruby"),
            (r#"key: it's "x"#, "\"", "config"),
            (r#"-- it's "x"#, "'", "sql"),
            (r#"zz " qq"#, "\"", "other"),
            (r#"zz " qq"#, "\"", "java"),
            (r#"zz " qq \"#, "\"", "java"),
            (r"zz ` qq", "`", "shell"),
        ] {
            change_is_read(first, quote, language);
        }
    }

    #[test]
    fn rarer_stray_quotes_hide_nothing_either() {
        for (first, quote, language) in [
            ("/* /* */\n say \"x\n */", "\"", "rust"),
            (r#"cat <<A <<B; A"#, "'", "shell"),
            ("cat <<A <<B\nA\n say 'x\nB", "'", "shell"),
            ("zz \"$(cat <<EOF\n say \"x\nEOF\n)\"", "\"", "shell"),
            ("?><p>say \"x</p>", "\"", "php"),
            (r#"zz=1--say 'x"#, "'", "sql"),
            (r#"zz=1/*say ' */"#, "'", "sql"),
            (r"x => /`/.test(x);", "`", "js-ts"),
            (r#"zz=1#say """"#, "\"\"\"", "java"),
            (r#"zz=1/*say """ */"#, "\"\"\"", "java"),
            (r#"zz=1#say """"#, "\"\"\"", "config"),
        ] {
            change_is_read(first, quote, language);
        }
        // PHP has no apostrophes outside strings, comments and heredocs.
        same("zz(print'um\n7');", "zz(print'one\n8');", "php");
    }

    #[test]
    fn a_heredoc_body_opens_no_string() {
        for (language, open) in [
            ("shell", "cat <<EOF"),
            ("shell", "cat <<-'EOF'"),
            ("shell", "cat << \"EOF\""),
            ("php", "$a = <<<EOF"),
        ] {
            for quote in ["'", "\""] {
                let code = |n| format!("{open}\n say {quote}x /*\n */\nEOF\nzorb {n}\nq {quote}");
                assert_ne!(
                    scan(&code(5), language),
                    scan(&code(50), language),
                    "{open}"
                );
            }
        }
        // After the closing word, strings span lines again; `<<<` in a shell
        // is a here-string and opens nothing.
        same(
            "cat <<EOF\nEOF\nzz 'um\n7'",
            "cat <<EOF\nEOF\nzz 'one\n8'",
            "shell",
        );
        same("zz <<<qq 'um\n7'", "zz <<<qq 'one\n8'", "shell");
    }

    #[test]
    fn a_translated_string_of_each_form_is_one_text() {
        for (language, open, close) in [
            ("rust", "\"", "\""),
            ("rust", "r\"", "\""),
            ("rust", "br#\"", "\"#"),
            ("python", "\"\"\"", "\"\"\""),
            ("python", "'''", "'''"),
            ("java", "\"\"\"", "\"\"\""),
            ("kotlin", "\"\"\"", "\"\"\""),
            ("csharp", "\"\"\"", "\"\"\""),
            ("csharp", "@\"", "\""),
            ("csharp", "$@\"", "\""),
            ("config", "\"\"\"", "\"\"\""),
            ("config", "'''", "'''"),
            ("go", "`", "`"),
            ("js-ts", "`", "`"),
            ("shell", "'", "'"),
            ("shell", "\"", "\""),
            ("shell", "$'", "'"),
            ("php", "'", "'"),
            ("php", "\"", "\""),
            ("sql", "'", "'"),
            ("c-cpp", "R\"(", ")\""),
            ("c-cpp", "R\"zz(", ")zz\""),
        ] {
            same(
                &format!("zz = {open}um 7\nfim{close};\nqq(9)"),
                &format!("zz = {open}one more 70\nthe end, 80{close};\nqq(9)"),
                language,
            );
        }
    }

    #[test]
    fn a_backslash_carries_a_string_line_by_line() {
        for (language, quote) in [("c-cpp", "\""), ("python", "\""), ("js-ts", "'")] {
            same(
                &format!("zz = {quote}um 7 \\\nfim \\\n{quote};\nqq(9)"),
                &format!("zz = {quote}one 70 \\\nthe end, 80 \\\n{quote};\nqq(9)"),
                language,
            );
            // A line without the `\` ends the string, closed or not.
            change_is_read(&format!("zz {quote} qq \\"), quote, language);
        }
        // An escaped backslash at the end carries nothing.
        change_is_read(r#"zz " qq \\"#, "\"", "c-cpp");
    }

    #[test]
    fn a_doubled_quote_may_start_a_later_line() {
        same(
            "var s = @\"a\n\"\"um\"\" fim\n\";",
            "var s = @\"a\nthe \"\"one\"\" end\n\";",
            "csharp",
        );
        same("zz = 'a\n''um'' fim';", "zz = 'a\nthe ''one'' end';", "sql");
        // A literal that is a single quote.
        assert_eq!(numbers_of("zz = @\"\"\"\";\n7", "csharp"), ["7"]);
        assert_eq!(numbers_of("zz = ''''; 7", "sql"), ["7"]);
    }

    #[test]
    fn an_escaped_quote_stays_inside_where_the_form_has_escapes() {
        same("zz = \"a \\\" 7\nb\";", "zz = \"c\nd 8\";", "rust");
        same("zz = `a \\` 7\nb`;", "zz = `c\nd 8`;", "js-ts");
        same("zz = $'a \\' 7\nb';", "zz = $'c\nd 8';", "shell");
    }

    /// The line after `first` changes from 5 to 50.
    fn tail_is_read(first: &str, tail: &str, language: &str) {
        let code = |number| format!("{first}\nsleep {number}\n{tail}");
        assert_ne!(
            scan(&code(5), language),
            scan(&code(50), language),
            "{language}: {first}"
        );
    }

    /// A number on the same line changes from 5 to 50.
    fn line_is_read(code: &str, language: &str) {
        assert_ne!(
            scan(&code.replace("NN", "5"), language),
            scan(&code.replace("NN", "50"), language),
            "{language}: {code}"
        );
    }

    #[test]
    fn a_python_prefix_opens_a_string() {
        for prefix in ["f", "r", "b", "rb", "br", "u", "fr", "rf", "F", "Rb"] {
            line_is_read(&format!("zz({prefix}'#{{n}}', total + NN)"), "python");
            line_is_read(&format!("zz({prefix}'#', '', s, count=NN)"), "python");
            line_is_read(&format!("x.split({prefix}'#')[NN]"), "python");
            same(
                &format!("zz = {prefix}'um bolha'"),
                &format!("zz = {prefix}'one more bubble'"),
                "python",
            );
            same(
                &format!("zz = {prefix}\'\'\'um 7\nfim\'\'\'\nqq(9)"),
                &format!("zz = {prefix}\'\'\'one 70\nend\'\'\'\nqq(9)"),
                "python",
            );
        }
        line_is_read("zz = a if b else'#' + NN", "python");
    }

    #[test]
    fn quotes_in_a_substitution_nest() {
        for first in [
            r#"n="$(tr -d '"' < in)""#,
            r#"n="$(awk -F'"' '{print}' f)""#,
            r#"n="$(grep -c '"' f)""#,
            r#"n="`grep -c '"' f`""#,
            r#"n="$(echo "$(tr -d '"' < in)")""#,
            r#"n="${v:-'"'}""#,
        ] {
            tail_is_read(first, "echo 'ok'", "shell");
            tail_is_read(first, "echo \"ok\"", "shell");
        }
        // Across lines, quotes can no longer be trusted.
        tail_is_read("n=\"$(\ntr -d '\"' < in\n)\"", "echo \"ok\"", "shell");
        tail_is_read("n=\"a\n$(tr -d '\"' < in\n)\"", "echo 'ok'", "shell");
        same(
            r#"echo "ha $(grep -c '..".."' f) bolhas""#,
            r#"echo "there are $(grep -c '.."."' f) bubbles in it""#,
            "shell",
        );
        same("zz \"um $(date)\n7\"", "zz \"one $(date)\n8\"", "shell");
    }

    #[test]
    fn a_verbatim_string_may_start_with_quotes() {
        for open in ["@", "$@", "@$"] {
            for body in ["\"\"", "\"\"a\"\""] {
                tail_is_read(
                    &format!("zz = {open}\"{body}\";"),
                    "qq = \"\"\"x\"\"\";",
                    "csharp",
                );
            }
        }
    }

    #[test]
    fn a_lone_backtick_after_a_slash_opens_nothing() {
        for first in [
            "if (a) /`/.test(s);",
            "else /`/.test(s);",
            "typeof /`/;",
            "i++ / 2; // ` tick",
            "i-- / 2; // ` tick",
            "i! / 2; // ` tick",
            "default:// a ` tick",
        ] {
            tail_is_read(first, "qq(`x`)", "js-ts");
        }
        same(
            "zz = 1; /* um */ qq = `um\n7`",
            "zz = 1; /* one */ qq = `one\n8`",
            "js-ts",
        );
    }

    #[test]
    fn loose_text_opens_no_string() {
        tail_is_read("<p>Use ` here</p>", "qq(`x`)", "js-ts");
        tail_is_read("<p> ` </p>", "qq(`x`)", "js-ts");
        tail_is_read("$$ say 'x $$;", "SELECT 'y';", "sql");
        for open in ["zz = ", "f(", "return ", "() => ", "sql", "a + "] {
            same(
                &format!("{open}`um\n7`"),
                &format!("{open}`one\n8`"),
                "js-ts",
            );
        }
    }

    #[test]
    fn the_page_around_php_opens_no_string() {
        for first in [
            "<p>it's</p>\n<?php $a = 1; ?>",
            "<?php $a = 1; ?>\n<p>say \"x</p>",
            "<?php // x ?>\n<p>it's</p>",
            "<p>src /*</p>\n<?php $a = 1; /* b */ ?>",
            "<p>don't",
        ] {
            tail_is_read(first, "<?php echo 'x'; /* */ \"y\"; ?>", "php");
        }
        same(
            "<?php\n$a = 'um 7\nfim';",
            "<?php\n$a = 'one 8\nend';",
            "php",
        );
    }

    #[test]
    fn an_unknown_language_hides_no_later_line() {
        for first in ["du -sh /*", "- /*", "0 * * * * ls /*", "/*", "zz; /*"] {
            tail_is_read(first, "*/5 * * * * run\nls */", "other");
        }
        for first in ["du -sh /*", "- /*"] {
            tail_is_read(first, "*/5 * * * * run", "java");
        }
        line_is_read("total // NN", "other");
        line_is_read("zz = len(a) // NN", "other");
        line_is_read("zz = a // b * qq // NN", "other");
        line_is_read("zz = a // (NN)", "other");
        same(
            "zz(a) // um bolha: sim",
            "zz(a) // one bubble: yes",
            "other",
        );
        assert!(numbers_of("zz; // 7\n// 8\n} // 9", "other").is_empty());
        assert!(numbers_of("/**\n * 7\n */", "other").is_empty());
        assert!(numbers_of("zz; /* 7 */", "other").is_empty());
    }

    #[test]
    fn prefixed_and_hash_commented_sql() {
        for prefix in ["N", "n", "E", "X", "B"] {
            same(
                &format!("zz = {prefix}'um';"),
                &format!("zz = {prefix}'one more';"),
                "sql",
            );
            tail_is_read(&format!("VALUES ({prefix}'', 1);"), "SELECT 'x';", "sql");
        }
        tail_is_read(r"zz = E'a\' b';", "SELECT 'x';", "sql");
        tail_is_read("zz = abc'';", "SELECT 'x';", "sql");
        tail_is_read("SELECT 1; # don't 'x", "SELECT 'x';", "sql");
        tail_is_read("# say 'x", "SELECT 'x';", "sql");
    }

    #[test]
    fn a_hash_after_a_redirect_and_a_ruby_character() {
        tail_is_read("a >#it's", "echo 'x'", "shell");
        line_is_read("zz(?\") + NN # \"", "ruby");
        line_is_read("zz(?') + NN # '", "ruby");
    }
}
