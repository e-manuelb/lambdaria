//! Rendering helpers (TOML values and fenced Markdown blocks) and the
//! writing of the converted trees to disk.
//!
//! The converter writes TOML by hand instead of through a serializer: the
//! key order, the multi-line strings for code and the one-item-per-line
//! lists are then exactly as `docs/content-format.md` shows them, and a
//! rerun gives byte-identical files.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use super::Output;
use crate::error::AtlasError;

/// The `content/i18n.toml` written when the content folder has none.
const DEFAULT_I18N: &str = "\
# Islands whose English must be complete. The check reports every missing
# EN file everywhere, but fails only for the islands listed here (ADR 017).
islands = []
";

/// Appends the line `key = value`.
pub fn kv(out: &mut String, key: &str, value: &str) {
    out.push_str(key);
    out.push_str(" = ");
    out.push_str(value);
    out.push('\n');
}

/// A TOML basic string, `"..."`, on one line.
pub fn toml_str(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + 2);
    out.push('"');
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if c.is_control() => out.push_str(&format!("\\u{:04X}", u32::from(c))),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// A TOML multi-line basic string for code or a log: `"""`, a newline, the
/// lines, and `"""` on its own line. The value is `text` plus a final
/// newline, so it has as many lines as `text`.
pub fn toml_block(text: &str) -> String {
    if text.is_empty() {
        return "\"\"".to_string();
    }
    let mut out = String::from("\"\"\"\n");
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '\\' => out.push_str("\\\\"),
            // A quote is escaped when another quote follows it, so the text
            // never holds three quotes in a row (the closing delimiter).
            '"' if chars.peek() == Some(&'"') => out.push_str("\\\""),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if c.is_control() && c != '\n' => {
                out.push_str(&format!("\\u{:04X}", u32::from(c)));
            }
            c => out.push(c),
        }
    }
    // The closing `"""` goes on its own line, so a last quote in the text
    // never touches it.
    out.push_str("\n\"\"\"");
    out
}

/// A TOML array of strings on one line: `["a", "b"]`.
pub fn toml_list<S: AsRef<str>>(items: &[S]) -> String {
    let items: Vec<String> = items.iter().map(|item| toml_str(item.as_ref())).collect();
    format!("[{}]", items.join(", "))
}

/// A TOML array with one value per line, for lists of sentences. Each item
/// is already a TOML value.
pub fn toml_lines(items: &[String]) -> String {
    if items.is_empty() {
        return "[]".to_string();
    }
    let mut out = String::from("[\n");
    for item in items {
        out.push_str("  ");
        out.push_str(item);
        out.push_str(",\n");
    }
    out.push(']');
    out
}

/// A fenced Markdown block whose content is `lines`, one per line. The
/// fence is one backtick longer than any backtick run inside, so the
/// content can never close it early.
pub fn fenced<S: AsRef<str>>(info: &str, lines: &[S]) -> String {
    let longest = lines
        .iter()
        .map(|line| longest_run(line.as_ref(), '`'))
        .max()
        .unwrap_or(0);
    let fence = "`".repeat((longest + 1).max(3));
    let mut out = format!("{fence}{info}\n");
    for line in lines {
        out.push_str(line.as_ref());
        out.push('\n');
    }
    out.push_str(&fence);
    out.push('\n');
    out
}

fn longest_run(text: &str, c: char) -> usize {
    let mut longest = 0;
    let mut run = 0;
    for found in text.chars() {
        run = if found == c { run + 1 } else { 0 };
        longest = longest.max(run);
    }
    longest
}

/// Writes both trees. Existing files with the same paths are replaced;
/// other files are left alone. `content/i18n.toml` is written only if the
/// content folder has none, so a list of finished islands is never reset.
pub fn write_output(output: &Output, content: &Path, quiz: &Path) -> Result<(), AtlasError> {
    write_tree(content, &output.content)?;
    write_tree(quiz, &output.quiz)?;
    let i18n = content.join("i18n.toml");
    if !i18n.exists() {
        write_file(&i18n, DEFAULT_I18N)?;
    }
    Ok(())
}

fn write_tree(root: &Path, files: &BTreeMap<PathBuf, String>) -> Result<(), AtlasError> {
    for (relative, text) in files {
        write_file(&root.join(relative), text)?;
    }
    Ok(())
}

fn write_file(path: &Path, text: &str) -> Result<(), AtlasError> {
    // Book ch. 12 (an I/O project): `create_dir_all` makes the folder and
    // its parents (and does nothing if they exist); `fs::write` creates or
    // replaces the file with the whole text at once.
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir).map_err(|err| AtlasError::io(dir, &err))?;
    }
    fs::write(path, text).map_err(|err| AtlasError::io(path, &err))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Parses `value` as the value of key `v` and returns the string.
    fn parse(value: &str) -> String {
        let table: toml::Table = toml::from_str(&format!("v = {value}\n")).unwrap();
        table["v"].as_str().unwrap().to_string()
    }

    #[test]
    fn strings_round_trip() {
        for text in [
            "plain",
            "quote \" and \\ backslash",
            "tab\tand\nnewline",
            "bell \u{7}",
        ] {
            assert_eq!(parse(&toml_str(text)), text);
        }
    }

    #[test]
    fn blocks_round_trip_with_one_more_newline() {
        for text in [
            "a\nb",
            "say(\"\"\"x\"\"\")",
            "ends with a quote\"",
            "ends with an escaped quote \\\"",
            "C:\\path\\",
            "  indented\n\n\ttab",
        ] {
            assert_eq!(parse(&toml_block(text)), format!("{text}\n"), "{text:?}");
        }
        assert_eq!(parse(&toml_block("")), "");
    }

    #[test]
    fn fence_is_longer_than_inner_backticks() {
        assert_eq!(fenced("md", &["a"]), "```md\na\n```\n");
        assert_eq!(
            fenced("md", &["```java", "x", "```"]),
            "````md\n```java\nx\n```\n````\n"
        );
        assert_eq!(fenced("md", &[""]), "```md\n\n```\n");
    }
}
