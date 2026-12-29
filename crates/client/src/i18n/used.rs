//! For the tests only: finds the texts that no code shows any more. It reads
//! the game's code, as the compiler does: from `lib.rs`, through each `mod`
//! line, without the comments and without what only a test or a debug build
//! has. `main.rs` and `bin/` have no text: all they do is call `lib.rs`.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use lambdaria_shared::content::Track;

use super::build_texts;
use crate::look_edit::Part;

/// A piece of Rust code: a word or a number, the inside of a text, or a sign.
// Book ch. 6 (enums) and ch. 10 (lifetimes): each kind holds its own part of
// the file, borrowed from it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Piece<'a> {
    Word(&'a str),
    Text(&'a str),
    Sign(char),
}

use Piece::{Sign, Text, Word};

/// The pieces of a source file. Comments are left out.
fn pieces(source: &str) -> Vec<Piece<'_>> {
    let mut found = Vec::new();
    let mut rest = source;
    // Book ch. 18 (patterns): `while let` goes on as long as there is a next
    // character.
    while let Some(c) = rest.chars().next() {
        let of_word = |c: char| c.is_alphanumeric() || c == '_';
        // How much of `rest` this piece takes, in bytes.
        let taken = if rest.starts_with("//") {
            rest.find('\n').unwrap_or(rest.len())
        } else if rest.starts_with("/*") {
            comment_end(rest)
        } else if let Some((text, taken)) = text_at(rest) {
            found.push(Text(text));
            taken
        } else if c == '\'' {
            // `'"'` is a character, and `'a` a lifetime.
            let mut next = rest.char_indices().skip(1);
            match (next.next(), next.next()) {
                // `'\''`: the end is after the character the `\` is for.
                (Some((_, '\\')), Some((at, escaped))) => {
                    let from = at + escaped.len_utf8();
                    from + rest[from..].find('\'').expect("the end of a character") + 1
                }
                (_, Some((at, '\''))) => at + 1,
                _ => 1,
            }
        } else if of_word(c) {
            let end = rest.find(|c| !of_word(c)).unwrap_or(rest.len());
            found.push(Word(&rest[..end]));
            end
        } else {
            if !c.is_whitespace() {
                found.push(Sign(c));
            }
            c.len_utf8()
        };
        rest = &rest[taken..];
    }
    found
}

/// Where the `/* ... */` that starts `rest` ends. In Rust one may hold others.
fn comment_end(rest: &str) -> usize {
    let mut depth = 0;
    let mut at = 0;
    while at < rest.len() {
        if rest[at..].starts_with("/*") {
            (depth, at) = (depth + 1, at + 2);
        } else if rest[at..].starts_with("*/") {
            (depth, at) = (depth - 1, at + 2);
            if depth == 0 {
                break;
            }
        } else {
            at += rest[at..].chars().next().map_or(1, char::len_utf8);
        }
    }
    at
}

/// The text that starts `rest`, as `"..."` or `r#"..."#`, and all the bytes it
/// takes.
fn text_at(rest: &str) -> Option<(&str, usize)> {
    if let Some(raw) = rest.strip_prefix('r') {
        let inside = raw.trim_start_matches('#');
        let hashes = &raw[..raw.len() - inside.len()];
        let inside = inside.strip_prefix('"')?;
        let end = inside.find(&format!("\"{hashes}"))?;
        // `r`, the hashes on both sides and the two quotes.
        return Some((&inside[..end], end + 2 * hashes.len() + 3));
    }
    let inside = rest.strip_prefix('"')?;
    let mut escaped = false;
    let end = inside.find(|c| {
        let ends = c == '"' && !escaped;
        escaped = c == '\\' && !escaped;
        ends
    })?;
    Some((&inside[..end], end + 2))
}

/// Where the brackets that open at `from` close: the place after the last.
fn close(code: &[Piece], from: usize) -> usize {
    let mut depth = 0;
    for (at, piece) in code.iter().enumerate().skip(from) {
        match piece {
            Sign('(' | '[' | '{') => depth += 1,
            Sign(')' | ']' | '}') => depth -= 1,
            _ => {}
        }
        if depth == 0 {
            return at + 1;
        }
    }
    code.len()
}

/// The attributes of code that the players' programs do not have.
const NOT_SHIPPED: [&str; 4] = [
    "cfg(test)",
    "cfg(debug_assertions)",
    "cfg(any(test,debug_assertions))",
    "test",
];

/// `code` without what only a test or a debug build has.
fn shipped<'a>(code: &[Piece<'a>]) -> Vec<Piece<'a>> {
    let mut kept = Vec::new();
    let mut at = 0;
    while at < code.len() {
        if !code[at..].starts_with(&[Sign('#'), Sign('[')]) {
            kept.push(code[at]);
            at += 1;
            continue;
        }
        let end = close(code, at + 1);
        let attribute: String = code[at + 2..end - 1]
            .iter()
            .map(|piece| match piece {
                Word(text) | Text(text) => text.to_string(),
                Sign(c) => c.to_string(),
            })
            .collect();
        at = if NOT_SHIPPED.contains(&attribute.as_str()) {
            item_end(code, end)
        } else {
            end
        };
    }
    kept
}

/// Where the item, the line or the field that starts at `at` ends.
fn item_end(code: &[Piece], mut at: usize) -> usize {
    // Its other attributes, and who may see it: `pub(crate)`.
    loop {
        if code[at..].starts_with(&[Sign('#'), Sign('[')]) {
            at = close(code, at + 1);
        } else if code[at..].starts_with(&[Word("pub")]) {
            at += 1;
            if code[at..].starts_with(&[Sign('(')]) {
                at = close(code, at);
            }
        } else {
            break;
        }
    }
    let (first, second) = (code.get(at), code.get(at + 1));
    // `let a = { ... };` goes on after its braces.
    let to_semicolon = match first {
        Some(Word("let" | "static" | "use" | "type")) => true,
        Some(Word("const")) => second != Some(&Word("fn")),
        _ => false,
    };
    // `fn a<T, U>() { ... }` goes on after a comma; a field does not.
    let to_comma = !matches!(
        first,
        Some(Word(
            "fn" | "const" | "impl" | "struct" | "enum" | "trait" | "mod" | "let" | "static"
        ))
    );
    while at < code.len() {
        match code[at] {
            Sign('{') if !to_semicolon => return close(code, at),
            Sign('(' | '[' | '{') => at = close(code, at),
            Sign(';') => return at + 1,
            Sign(',') if to_comma => return at + 1,
            // The last one in a list, with no comma after it.
            Sign(')' | ']' | '}') => return at,
            _ => at += 1,
        }
    }
    at
}

/// The texts in `code`. The name of an element or of its style may look like a
/// key, so those are left out.
fn texts_of<'a>(code: &[Piece<'a>]) -> Vec<&'a str> {
    code.iter()
        .enumerate()
        .filter_map(|(at, piece)| match *piece {
            Text(text) if !names_an_element(&code[..at]) => Some(text),
            _ => None,
        })
        .collect()
}

/// Every text in the game's code.
fn texts_in_the_code() -> BTreeSet<String> {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut files = vec![src.join("lib.rs")];
    let mut texts = BTreeSet::new();
    let mut read = 0;
    while let Some(file) = files.pop() {
        let source =
            fs::read_to_string(&file).unwrap_or_else(|e| panic!("{}: {e}", file.display()));
        let code = shipped(&pieces(&source));
        read += 1;
        texts.extend(texts_of(&code).into_iter().map(str::to_string));
        for line in code.windows(3) {
            if let [Word("mod"), Word(name), Sign(';')] = *line {
                files.push(module(&file, name));
            }
        }
    }
    assert!(read > 100, "only {read} files");
    texts
}

/// Whether what comes after `before` is an element's `id=` or `class=`.
fn names_an_element(before: &[Piece]) -> bool {
    matches!(before, [.., Word("id" | "class"), Sign('=')])
}

/// The file of `mod name;` written in `file`.
// Book ch. 7 (modules): a module lives beside `lib.rs` or `mod.rs`, and
// otherwise in a folder with the name of the file that has the `mod`.
fn module(file: &Path, name: &str) -> PathBuf {
    let folder = file.parent().expect("the folder of a file");
    let stem = file.file_stem().and_then(|stem| stem.to_str());
    let folder = match stem {
        Some("lib" | "mod") => folder.to_path_buf(),
        Some(stem) => folder.join(stem),
        None => unreachable!("a Rust file has a name"),
    };
    let beside = folder.join(format!("{name}.rs"));
    if beside.exists() {
        beside
    } else {
        folder.join(name).join("mod.rs")
    }
}

/// The keys the code puts together as it runs: the text it makes them with,
/// and every key that comes out. The list is made by the same types.
fn made_keys() -> Vec<(&'static str, Vec<String>)> {
    // "Core" is what every track shares, and has no name of its own.
    let tracks = Track::ALL.into_iter().filter(|track| *track != Track::Core);
    let options = |part: Part| (0..part.count()).map(move |n| part.option_key(n));
    vec![
        (
            "month-{month}",
            (1..=12).map(|month| format!("month-{month}")).collect(),
        ),
        (
            "track-{}",
            tracks
                .map(|track| format!("track-{}", track.id()))
                .collect(),
        ),
        ("look-hair-{style}", options(Part::Hair).collect()),
        (
            "{}-{n}",
            options(Part::HairColor)
                .chain(options(Part::Shirt))
                .collect(),
        ),
    ]
}

/// The texts of every locale file of one language: which file each is in, and
/// the other texts it shows.
fn locale(lang: &str) -> BTreeMap<String, (String, Vec<String>)> {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("locales")
        .join(lang);
    let main = fs::read_to_string(folder.join("main.ftl")).expect("the main file");
    let mut texts = BTreeMap::new();
    for file in fs::read_dir(&folder).expect("the folder is there") {
        let file = file.expect("a file").file_name();
        let file = file.to_string_lossy().into_owned();
        let source = fs::read_to_string(folder.join(&file)).expect("a Fluent file");
        let lines = match file.as_str() {
            "main.ftl" => build_texts::messages(&source),
            _ => build_texts::messages_beside(&source, &main),
        };
        for line in lines.expect("valid .ftl").lines() {
            let (key, text) = line.split_once('=').expect("`key=text`");
            let shown = build_texts::named(text).map(str::to_string).collect();
            texts.insert(key.to_string(), (file.clone(), shown));
        }
    }
    texts
}

/// Every text in the locale files is on a screen of the game: its key is in
/// the code, the code makes it, or another text on a screen shows it.
#[test]
fn every_text_is_used() {
    // The sign-in for tests on one's own computer (`dev-login`), which only a
    // debug build has.
    const ONLY_IN_DEBUG: [&str; 2] = ["dev-login", "dev-login-name"];

    let code = texts_in_the_code();
    let made = made_keys();
    for lang in ["en", "pt"] {
        let texts = locale(lang);
        for file in ["main.ftl", "panel.ftl", "project.ftl"] {
            let read = texts.values().any(|(from, _)| from == file);
            assert!(read, "no text of {lang}/{file} is looked for");
        }
        let mut unseen: BTreeSet<&str> = texts.keys().map(String::as_str).collect();
        // Book ch. 8 (vectors): a `Vec` as the list of what is still to be
        // looked at, which grows while it is read.
        let mut seen: Vec<&str> = code.iter().map(String::as_str).collect();
        for (with, keys) in &made {
            assert!(code.contains(*with), "nothing makes keys with {with}");
            for key in keys {
                assert!(texts.contains_key(key), "{key} missing in {lang}");
                seen.push(key);
            }
        }
        while let Some(key) = seen.pop() {
            if unseen.remove(key) {
                seen.extend(texts[key].1.iter().map(String::as_str));
            }
        }
        for key in ONLY_IN_DEBUG {
            assert!(unseen.remove(key), "{key} needs no exception");
        }
        let unseen: Vec<String> = unseen
            .iter()
            .map(|key| format!("{lang}/{}: {key}", texts[*key].0))
            .collect();
        assert!(unseen.is_empty(), "no code uses {unseen:#?}");
    }
}

#[test]
fn only_the_code_of_the_game_counts() {
    let source = r##"
        // "comment" and /* "comment" */
        /* "comment" /* "comment" */ "comment" */
        const KEYS: [&str; 2] = ["a", r#"b "x" "#];
        #[cfg(test)]
        const OTHERS: usize = { 1 } + "test".len();
        #[cfg(test)]
        #[path = "test"]
        mod others;
        const QUOTES: [char; 2] = ['\'','"'];
        #[cfg(test)]
        const fn size() -> usize { "test".len() }
        fn say<'a>(c: char) -> &'a str {
            #[cfg(debug_assertions)]
            let _ = { "debug" }.len() + "debug".len();
            #[cfg(debug_assertions)]
            debug::sheet("debug", &["debug"]);
            #[cfg(not(debug_assertions))]
            let d = "d";
            match c {
                '"' | '\"' | '\'' | '\\' | '\u{7f}' => "c \" \\",
                #[cfg(debug_assertions)]
                'x' => "debug",
                _ => t(lang, if c == 'e' { "e" } else { "f" }),
            }
        }
        #[cfg(any(test, debug_assertions))]
        pub(crate) fn both<A, B>(a: A, b: B) -> [u8; 2] { "debug" }
        struct Frame { #[cfg(test)] of: Map<A, B>, g: G }
        struct Last { g: G, #[cfg(test)] of: A }
        view! { <b id="id" class="class" title="g">"h"</b> }
        #[cfg(test)]
        mod tests { fn a() { "test" } #[test] fn b() { "test" } }
        #[test]
        fn alone() { "test" }
        const LAST: &str = "i";
    "##;
    let code = shipped(&pieces(source));
    let expected = ["a", "b \"x\" ", "d", "c \\\" \\\\", "e", "f", "g", "h", "i"];
    assert_eq!(texts_of(&code), expected);
}
