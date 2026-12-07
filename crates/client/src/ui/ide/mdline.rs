//! Line styling for `md` files (M3 Task 16), as the reference's `mdLine`:
//! headings, list items, **bold** and `inline code`. Not a Markdown parser:
//! each line is styled on its own, which is all an idea file needs. The
//! same inline styling serves the chapter summary and the side panels.
//!
//! Pure Rust, tested on the host.

/// What a whole line is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Block {
    Text,
    /// `#` is 1, `##` is 2, and so on.
    Heading(u8),
    /// `- item` or `* item`.
    Item,
}

/// The style of a piece inside a line.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Inline {
    Plain,
    Bold,
    Code,
}

impl Inline {
    /// The CSS class of the piece in the editor.
    pub fn class(self) -> &'static str {
        match self {
            Inline::Plain => "",
            Inline::Bold => "mb",
            Inline::Code => "mc",
        }
    }
}

/// One styled line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MdLine {
    pub block: Block,
    pub spans: Vec<(Inline, String)>,
}

/// Styles one line of an `md` file (without its leading spaces).
pub fn md_line(line: &str) -> MdLine {
    let hashes = line.len() - line.trim_start_matches('#').len();
    let after = &line[hashes..];
    if (1..=6).contains(&hashes) && after.starts_with(' ') {
        return MdLine {
            block: Block::Heading(hashes as u8),
            spans: inline(after.trim_start()),
        };
    }
    // Book ch. 6 (`Option` combinators): `or_else` tries the second marker
    // only when the first is not there.
    if let Some(item) = line.strip_prefix("- ").or_else(|| line.strip_prefix("* ")) {
        return MdLine {
            block: Block::Item,
            spans: inline(item.trim_start()),
        };
    }
    MdLine {
        block: Block::Text,
        spans: inline(line),
    }
}

/// Splits a text into plain, `**bold**` and `` `code` `` pieces. A marker
/// without its closing pair stays as it is.
pub fn inline(text: &str) -> Vec<(Inline, String)> {
    let mut out: Vec<(Inline, String)> = Vec::new();
    let mut plain = String::new();
    let mut rest = text;
    // Book ch. 8 (strings): `chars().next()` reads one whole character, so
    // the slices below always start between characters.
    while let Some(c) = rest.chars().next() {
        let marker = match c {
            '*' if rest.starts_with("**") => Some(("**", Inline::Bold)),
            '`' => Some(("`", Inline::Code)),
            _ => None,
        };
        let closed = marker.and_then(|(mark, style)| {
            let body = &rest[mark.len()..];
            let end = body.find(mark).filter(|&end| end > 0)?;
            Some((style, &body[..end], mark.len() * 2 + end))
        });
        match closed {
            Some((style, body, len)) => {
                if !plain.is_empty() {
                    out.push((Inline::Plain, std::mem::take(&mut plain)));
                }
                out.push((style, body.to_string()));
                rest = &rest[len..];
            }
            None => {
                plain.push(c);
                rest = &rest[c.len_utf8()..];
            }
        }
    }
    if !plain.is_empty() {
        out.push((Inline::Plain, plain));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn s(style: Inline, text: &str) -> (Inline, String) {
        (style, text.to_string())
    }

    #[test]
    fn md_heading_bold_code_list() {
        let heading = md_line("# Round-trip time");
        assert_eq!(heading.block, Block::Heading(1));
        assert_eq!(heading.spans, [s(Inline::Plain, "Round-trip time")]);
        assert_eq!(md_line("## Why **double**").block, Block::Heading(2));
        assert_eq!(
            md_line("## Why **double**").spans,
            [s(Inline::Plain, "Why "), s(Inline::Bold, "double")]
        );
        // `#hashtag` with no space is text, not a heading.
        assert_eq!(md_line("#hashtag").block, Block::Text);

        let item = md_line("- **DNS** swaps the name for the `IP`.");
        assert_eq!(item.block, Block::Item);
        assert_eq!(
            item.spans,
            [
                s(Inline::Bold, "DNS"),
                s(Inline::Plain, " swaps the name for the "),
                s(Inline::Code, "IP"),
                s(Inline::Plain, "."),
            ]
        );
        assert_eq!(md_line("* star item").block, Block::Item);

        let text = md_line("Use `wait * 2`, not ** or a lone `tick.");
        assert_eq!(text.block, Block::Text);
        assert_eq!(
            text.spans,
            [
                s(Inline::Plain, "Use "),
                s(Inline::Code, "wait * 2"),
                s(Inline::Plain, ", not ** or a lone `tick."),
            ]
        );
        assert_eq!(md_line("").spans, []);
        assert_eq!(md_line("Ação **é** já").spans[1], s(Inline::Bold, "é"));
    }
}
