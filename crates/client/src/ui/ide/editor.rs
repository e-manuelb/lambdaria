//! The IDE's editor (M3 Task 16): numbered lines with syntax colours or
//! `md` styling, notes marked in the gutter, and the typing effect.
//!
//! A long line wraps under its own indent plus two characters, as the
//! reference draws it (choice 19): the indent becomes padding, so only the
//! text after it is typed and coloured.
//!
//! The layout, the typing and the HTML of the lines are plain Rust, tested
//! on the host.

use std::collections::BTreeMap;

use super::highlight::{Code, Highlighter};
use super::html;
use super::mdline::{Block, md_line};

/// One laid-out line of a file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Line {
    /// The line's leading spaces (a tab counts 4).
    pub indent: usize,
    /// A heading or a list item (`md` only).
    pub block: Block,
    /// The text after the indent: `(css class, text)` pieces.
    pub pieces: Vec<(&'static str, String)>,
    /// How many characters the pieces hold: what the typing counts.
    pub chars: usize,
}

/// Lays out a file's code in its language: `md` is styled line by line,
/// every other language coloured by its tokenizer.
pub fn lay_out(code: &str, lang: &str) -> Vec<Line> {
    let mut colours = Highlighter::new(Code::from_tag(lang));
    // Book ch. 13 (iterators): `lines` yields each line without its line
    // break, and `map` turns each into a `Line`; `collect` builds the Vec.
    code.lines()
        .map(|raw| {
            let expanded = raw.replace('\t', "    ");
            let text = expanded.trim_start();
            let indent = expanded.len() - text.len();
            let (block, pieces): (Block, Vec<(&'static str, String)>) = if lang == "md" {
                let line = md_line(text);
                let pieces = line
                    .spans
                    .into_iter()
                    .map(|(style, text)| (style.class(), text))
                    .collect();
                (line.block, pieces)
            } else {
                let pieces = colours
                    .line(text)
                    .into_iter()
                    .map(|(kind, text)| (kind.class(), text))
                    .collect();
                (Block::Text, pieces)
            };
            let chars = pieces.iter().map(|(_, text)| text.chars().count()).sum();
            Line {
                indent,
                block,
                pieces,
                chars,
            }
        })
        .collect()
}

/// The first `n` characters of a line's pieces: the part typed so far.
// Book ch. 10 (generics): any kind of label `K` that can be copied works,
// so the same cut serves the editor's classes and the tests.
pub fn take_chars<K: Copy>(pieces: &[(K, String)], mut n: usize) -> Vec<(K, String)> {
    let mut out = Vec::new();
    for (kind, text) in pieces {
        if n == 0 {
            break;
        }
        let count = text.chars().count();
        if count <= n {
            out.push((*kind, text.clone()));
            n -= count;
        } else {
            out.push((*kind, text.chars().take(n).collect()));
            n = 0;
        }
    }
    out
}

/// Characters typed per tick, and the tick (the reference's pace).
pub const TYPE_CHARS: usize = 3;
pub const TYPE_TICK_MS: u64 = 22;

/// The typing effect of one file: line by line, a few characters per
/// tick, until the end or a tap.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Typing {
    /// Each line's character count.
    lens: Vec<usize>,
    /// The line being typed; `lens.len()` once everything is shown.
    line: usize,
    /// Characters of that line shown so far.
    col: usize,
}

impl Typing {
    /// Starts typing lines of these lengths. With reduced motion
    /// (`prefers-reduced-motion`), everything shows at once.
    pub fn new(lens: Vec<usize>, reduced_motion: bool) -> Typing {
        let mut typing = Typing {
            lens,
            line: 0,
            col: 0,
        };
        if reduced_motion {
            typing.skip();
        }
        typing
    }

    /// One tick: a few more characters, moving to the next line at the
    /// end of one. Returns whether there is still more to type.
    pub fn tick(&mut self) -> bool {
        let mut left = TYPE_CHARS;
        while left > 0 && !self.is_done() {
            let len = self.lens[self.line];
            let step = left.min(len - self.col);
            self.col += step;
            left -= step;
            if self.col >= len {
                self.line += 1;
                self.col = 0;
                // Each new line costs one character, so blank lines still
                // take a moment and the pace reads line by line.
                left = left.saturating_sub(1);
            }
        }
        !self.is_done()
    }

    /// The player tapped: show everything now.
    pub fn skip(&mut self) {
        self.line = self.lens.len();
        self.col = 0;
    }

    pub fn is_done(&self) -> bool {
        self.line >= self.lens.len()
    }

    /// The line being typed and how many of its characters show; every
    /// line before it shows whole, none after it.
    pub fn at(&self) -> (usize, usize) {
        (self.line, self.col)
    }
}

/// What the editor draws on top of the lines.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Marks {
    /// The line whose note is shown (from 1).
    pub selected: Option<u16>,
    /// The typing position, while typing.
    pub typing: Option<(usize, usize)>,
    /// A line the server said was wrong (red), and the right one (green)
    /// (M3 Task 17: traps and `bug` questions).
    pub bad: Option<u16>,
    pub good: Option<u16>,
    /// The lines are an answer still to give: each one takes the focus and
    /// is pressed like a button.
    pub pick: bool,
}

/// The blank of a `complete` question (`____`) in its code.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Blank<'a> {
    /// Plain code: `____` is just text.
    None,
    /// The blank to fill, in gold.
    Open,
    /// After a right answer: the text that filled it, in green.
    Filled(&'a str),
}

/// What marks a blank in a `complete` question's code.
pub const BLANK: &str = "____";

/// The lines of a file as HTML, numbered, with the notes' gutter marks;
/// while typing, only the part typed so far, with the cursor. Each line
/// carries its number in `data-n`, which the editor's click reads.
pub fn lines_html(lines: &[Line], notes: &BTreeMap<u16, String>, marks: Marks) -> String {
    lines_html_with(lines, notes, marks, Blank::None, "")
}

/// [`lines_html`] with a `complete` question's blank; `blank_label` is the
/// blank's spoken name ("blank").
pub fn lines_html_with(
    lines: &[Line],
    notes: &BTreeMap<u16, String>,
    marks: Marks,
    blank: Blank,
    blank_label: &str,
) -> String {
    let shown = marks
        .typing
        .map_or(lines.len(), |(line, _)| (line + 1).min(lines.len()));
    let typing = marks.typing.is_some();
    let mut out = String::new();
    // Book ch. 13 (iterators): `take` stops at the lines typed so far, and
    // `enumerate` gives each its number without a counter by hand.
    for (i, line) in lines.iter().take(shown).enumerate() {
        let number = u16::try_from(i + 1).unwrap_or(u16::MAX);
        // No note marks while typing: the notes come once the file is all
        // there.
        let noted = !typing && notes.contains_key(&number);
        let selected = !typing && marks.selected == Some(number);
        let n = number.to_string();
        out.push_str("<div class=\"l");
        if noted {
            out.push_str(" noted");
        }
        if selected {
            out.push_str(" sel");
        }
        if marks.bad == Some(number) {
            out.push_str(" bad");
        }
        if marks.good == Some(number) {
            out.push_str(" good");
        }
        out.push_str("\" data-n=\"");
        out.push_str(&n);
        out.push('"');
        if marks.pick && !typing {
            // No `aria-label`: a screen reader says the number and the code.
            out.push_str(" tabindex=\"0\" role=\"button\"");
        }
        out.push('>');
        html::span(&mut out, if noted { "g nt" } else { "g" }, &n);
        // The indent is padding; wrapped rows hang 2 characters further.
        // A heading's faint "#" marks or a list item's square come first.
        let (head, cx) = match line.block {
            Block::Heading(level) => (
                Some(("mhm", "#".repeat(usize::from(level)) + " ")),
                if level == 1 { "cx mh1" } else { "cx mh2" },
            ),
            Block::Item => (Some(("mli", String::new())), "cx"),
            Block::Text => (None, "cx"),
        };
        out.push_str("<span class=\"");
        out.push_str(cx);
        out.push_str("\" style=\"padding-left:");
        out.push_str(&(line.indent + 2).to_string());
        out.push_str("ch\">");
        if let Some((class, text)) = head {
            html::span(&mut out, class, &text);
        }
        // Book ch. 6 (`match` guards): only the line being typed is cut.
        let cut = match marks.typing {
            Some((at, col)) if at == i => Some(take_chars(&line.pieces, col)),
            _ => None,
        };
        for (class, text) in cut.as_deref().unwrap_or(&line.pieces) {
            piece_html(&mut out, class, text, blank, blank_label);
        }
        if cut.is_some() {
            html::span(&mut out, "tcur", "");
        }
        out.push_str("</span></div>");
    }
    out
}

/// One coloured piece; with a blank to show, its `____` becomes the gold
/// blank or the green text that filled it.
fn piece_html(out: &mut String, class: &str, text: &str, blank: Blank, label: &str) {
    // Book ch. 6 (`if let` with a tuple pattern): only a piece that holds
    // the blank, in code that has one, is split around it.
    if let (Blank::Open | Blank::Filled(_), Some((before, after))) = (blank, text.split_once(BLANK))
    {
        html::span(out, class, before);
        match blank {
            Blank::Filled(fill) => html::span(out, "qblank fill", fill),
            _ => {
                out.push_str("<span class=\"qblank\" role=\"img\" aria-label=\"");
                html::text(out, label);
                out.push_str("\">");
                out.push_str(BLANK);
                out.push_str("</span>");
            }
        }
        html::span(out, class, after);
    } else {
        html::span(out, class, text);
    }
}

/// What filled the blank: the `filled` line the server sent after a right
/// answer, without the text around the blank in `line` (the question's
/// line with `____`). `None` when the two do not line up.
pub fn fill_of<'a>(line: &str, filled: &'a str) -> Option<&'a str> {
    let (before, after) = line.split_once(BLANK)?;
    // The server trims the end of the filled line.
    let rest = filled.strip_prefix(before)?;
    rest.strip_suffix(after.trim_end())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn typing_skips_on_tap() {
        // Two lines of 4 and 2 characters and a blank one.
        let mut typing = Typing::new(vec![4, 0, 2], false);
        assert_eq!(typing.at(), (0, 0));
        assert!(typing.tick());
        assert_eq!(typing.at(), (0, 3), "3 characters per tick");
        assert!(typing.tick());
        // The end of line 1 (1 char), the blank line costs 1, then 1 more.
        assert_eq!(typing.at(), (2, 0));
        assert!(!typing.is_done());

        // A tap shows everything at once.
        typing.skip();
        assert!(typing.is_done());
        assert!(!typing.tick(), "nothing left to type");
        assert_eq!(typing.at(), (3, 0));
    }

    #[test]
    fn typing_reaches_the_end_by_ticks() {
        let mut typing = Typing::new(vec![5, 5], false);
        let mut ticks = 0;
        while typing.tick() {
            ticks += 1;
            assert!(ticks < 10, "typing must end");
        }
        assert!(typing.is_done());
        assert_eq!(ticks, 3);
    }

    #[test]
    fn reduced_motion_is_instant() {
        let typing = Typing::new(vec![40, 12, 0, 7], true);
        assert!(typing.is_done());
        // An empty file is done at once too.
        assert!(Typing::new(Vec::new(), false).is_done());
    }

    #[test]
    fn take_chars_cuts_inside_a_piece() {
        let pieces = vec![("k", "int".to_string()), ("", " ação".to_string())];
        assert_eq!(take_chars(&pieces, 0), []);
        assert_eq!(take_chars(&pieces, 2), [("k", "in".to_string())]);
        assert_eq!(
            take_chars(&pieces, 6),
            [("k", "int".to_string()), ("", " aç".to_string())]
        );
        assert_eq!(take_chars(&pieces, 99), pieces);
    }

    #[test]
    fn lay_out_keeps_indent_and_styles() {
        let lines = lay_out("class A {\n\tint b = 1;\n}", "java");
        assert_eq!(lines.len(), 3);
        assert_eq!(lines[1].indent, 4, "a tab is 4 spaces");
        assert_eq!(lines[1].pieces[0], ("k", "int".to_string()));
        assert_eq!(lines[1].chars, "int b = 1;".len());

        let md = lay_out("# Title\n  - **one**\n", "md");
        assert_eq!(md[0].block, Block::Heading(1));
        assert_eq!(md[1].indent, 2);
        assert_eq!(md[1].block, Block::Item);
        assert_eq!(md[1].pieces, [("mb", "one".to_string())]);
    }

    #[test]
    fn lines_html_marks_notes_and_typing() {
        let lines = lay_out("a <b>\n  c", "text");
        let notes = BTreeMap::from([(2, "note".to_string())]);
        let all = lines_html(
            &lines,
            &notes,
            Marks {
                selected: Some(2),
                ..Marks::default()
            },
        );
        assert!(all.starts_with("<div class=\"l\" data-n=\"1\"><span class=\"g\">1</span>"));
        assert!(all.contains("a &lt;b&gt;"), "lesson text is escaped");
        assert!(
            all.contains("<div class=\"l noted sel\" data-n=\"2\"><span class=\"g nt\">2</span>")
        );
        assert!(all.contains("padding-left:4ch"));

        // While typing: the first 3 characters of line 1, the cursor, no
        // note marks, no line 2.
        let typed = lines_html(
            &lines,
            &notes,
            Marks {
                selected: Some(2),
                typing: Some((0, 3)),
                ..Marks::default()
            },
        );
        assert!(typed.contains(">a &lt;</span><span class=\"tcur\"></span>"));
        assert!(!typed.contains("data-n=\"2\""));
    }

    #[test]
    fn only_lines_to_pick_take_the_focus() {
        let lines = lay_out("a\nb", "text");
        let html = |pick, typing| {
            let marks = Marks {
                pick,
                typing,
                ..Marks::default()
            };
            lines_html(&lines, &BTreeMap::new(), marks)
        };
        let line = "<div class=\"l\" data-n=\"2\" tabindex=\"0\" role=\"button\"><span";
        assert!(html(true, None).contains(line));
        for still in [html(false, None), html(true, Some((1, 1)))] {
            assert!(still.contains("<div class=\"l\" data-n=\"1\">"), "{still}");
            assert!(!still.contains("tabindex") && !still.contains("role="));
        }
    }

    #[test]
    fn blank_shows_open_then_filled() {
        let lines = lay_out("long rtt = replyAt ____ sentAt;", "java");
        let marks = Marks {
            good: Some(1),
            ..Marks::default()
        };
        let open = lines_html_with(
            &lines,
            &BTreeMap::new(),
            Marks::default(),
            Blank::Open,
            "blank",
        );
        assert!(
            open.contains("<span class=\"qblank\" role=\"img\" aria-label=\"blank\">____</span>")
        );
        let line = "long rtt = replyAt ____ sentAt;";
        let fill = fill_of(line, "long rtt = replyAt - sentAt;");
        assert_eq!(fill, Some("-"));
        let done = lines_html_with(&lines, &BTreeMap::new(), marks, Blank::Filled("-"), "blank");
        assert!(done.contains("class=\"l good\""));
        assert!(done.contains("<span class=\"qblank fill\">-</span>"));
        assert!(!done.contains(BLANK));
        // Plain code keeps `____` as text.
        let plain = lines_html(&lines, &BTreeMap::new(), Marks::default());
        assert!(plain.contains(BLANK) && !plain.contains("blank"));
        assert_eq!(fill_of("x = 1;", "x = 1;"), None, "no blank");
        assert_eq!(fill_of("a ____ b", "c - d"), None, "does not line up");
    }
}
