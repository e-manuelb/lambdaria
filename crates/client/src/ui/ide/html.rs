//! A tiny HTML writer for the IDE's long, read-only lists: the editor's
//! lines, the terminal and the side panels.
//!
//! Why strings and not `view!`: every distinct `view!` shape is compiled
//! into its own code in the `.wasm`, and these lists have many shapes (a
//! panel per kind, a line per style). They never change in place (they are
//! redrawn whole), so building their HTML as one string and setting it as
//! the container's `inner_html` costs a few hundred bytes instead of tens
//! of kilobytes. The price: every text from a lesson MUST go through
//! [`text`], which escapes it, so a lesson can never inject markup. Only
//! fixed class names from this crate are written without escaping.

use super::mdline::inline;

/// Writes `value` escaped, safe both as element text and inside a quoted
/// attribute.
pub fn text(out: &mut String, value: &str) {
    // Book ch. 8 (strings): `chars` walks whole characters, so accented
    // letters pass through untouched and only the five markup characters
    // are replaced.
    for c in value.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            _ => out.push(c),
        }
    }
}

/// Writes `<span class="class">value</span>`, the value escaped.
pub fn span(out: &mut String, class: &str, value: &str) {
    out.push_str("<span class=\"");
    out.push_str(class);
    out.push_str("\">");
    text(out, value);
    out.push_str("</span>");
}

/// Writes a text with its `**bold**` and `` `code` `` pieces as spans.
pub fn rich(out: &mut String, value: &str) {
    for (style, piece) in inline(value) {
        span(out, style.class(), &piece);
    }
}

/// Writes `<tag class="class">` + the rich text + `</tag>`.
pub fn rich_in(out: &mut String, tag: &str, class: &str, value: &str) {
    open(out, tag, class);
    rich(out, value);
    close(out, tag);
}

/// Writes an opening tag, with a class when it is not empty.
pub fn open(out: &mut String, tag: &str, class: &str) {
    out.push('<');
    out.push_str(tag);
    if !class.is_empty() {
        out.push_str(" class=\"");
        out.push_str(class);
        out.push('"');
    }
    out.push('>');
}

pub fn close(out: &mut String, tag: &str) {
    out.push_str("</");
    out.push_str(tag);
    out.push('>');
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lesson_text_is_escaped() {
        let mut out = String::new();
        text(&mut out, "a < b && \"c\" > 'd' ação");
        assert_eq!(
            out,
            "a &lt; b &amp;&amp; &quot;c&quot; &gt; &#39;d&#39; ação"
        );

        let mut out = String::new();
        rich_in(&mut out, "li", "", "**<b>** and `<i>`");
        assert_eq!(
            out,
            "<li><span class=\"mb\">&lt;b&gt;</span><span class=\"\"> and </span>\
             <span class=\"mc\">&lt;i&gt;</span></li>"
        );
    }

    #[test]
    fn literal_asterisks_reach_the_page() {
        let mut out = String::new();
        rich(
            &mut out,
            "Allow /a/** and /b/**, hide ******, **never** skip.",
        );
        assert_eq!(
            out,
            "<span class=\"\">Allow /a/** and /b/**, hide ******, </span>\
             <span class=\"mb\">never</span><span class=\"\"> skip.</span>"
        );
    }
}
