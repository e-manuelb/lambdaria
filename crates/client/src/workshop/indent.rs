//! What Tab, Shift+Tab and Enter do to the code in the Workshop's editor.
//! Pure logic: the browser side is in `ui/ide/workshop.rs`.

use std::ops::Range;

/// One level of indent.
const INDENT: &str = "    ";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EditKey {
    Tab,
    ShiftTab,
    Enter,
}

/// A replacement in the text field. The offsets are the browser's, in
/// UTF-16 units.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Edit {
    /// What to replace, in the old text.
    pub range: Range<usize>,
    pub text: String,
    /// What to select afterwards, in the new text.
    pub selection: Range<usize>,
}

/// The edit `key` makes in `code`, or `None` when nothing changes.
pub fn edit(code: &str, selection: Range<usize>, key: EditKey) -> Option<Edit> {
    let start = byte_at(code, selection.start);
    let end = byte_at(code, selection.end);
    let line = code[..start].rfind('\n').map_or(0, |i| i + 1);
    let text = match key {
        EditKey::Tab if !code[start..end].contains('\n') => INDENT.to_string(),
        EditKey::Tab | EditKey::ShiftTab => return shift_lines(code, line, start..end, key),
        EditKey::Enter => {
            let before = &code[line..start];
            let indent = &before[..before.len() - before.trim_start().len()];
            let deeper = if before.trim_end().ends_with(':') {
                INDENT
            } else {
                ""
            };
            format!("\n{indent}{deeper}")
        }
    };
    let caret = selection.start + units(&text);
    Some(Edit {
        range: selection,
        text,
        selection: caret..caret,
    })
}

/// Moves the lines of the `selected` bytes one level in or out; `first` is
/// where the first of them starts.
fn shift_lines(code: &str, first: usize, selected: Range<usize>, key: EditKey) -> Option<Edit> {
    let Range { start, end } = selected;
    // A line that starts where the selection ends is not part of it.
    let last = if end > start && code[..end].ends_with('\n') {
        end - 1
    } else {
        end
    };
    let stop = code[last..].find('\n').map_or(code.len(), |i| last + i);
    let old = &code[first..stop];

    let mut text = String::new();
    let mut selection = units(&code[..start])..units(&code[..end]);
    let mut at = first;
    for line in old.split_inclusive('\n') {
        let (added, removed) = match key {
            EditKey::ShiftTab => ("", outdent(line)),
            _ if line == "\n" => ("", 0),
            _ => (INDENT, 0),
        };
        text.push_str(added);
        text.push_str(&line[removed..]);
        // Both ends stay on the same text. An end inside the removed
        // spaces goes to the start of its line, and no further.
        for (old, new) in [(start, &mut selection.start), (end, &mut selection.end)] {
            if old > at {
                *new = *new + added.len() - removed.min(old - at);
            }
        }
        at += line.len();
    }
    if text == old {
        return None;
    }
    // The end that stays the same is not part of the edit: undo selects
    // what was replaced, and the next key would write over it.
    let same: usize = old
        .chars()
        .rev()
        .zip(text.chars().rev())
        .take_while(|(a, b)| a == b)
        .map(|(c, _)| c.len_utf8())
        .sum();
    text.truncate(text.len() - same);
    let from = units(&code[..first]);
    Some(Edit {
        range: from..from + units(&old[..old.len() - same]),
        text,
        selection,
    })
}

/// Which line of `code`, from 0, the browser's `offset` is on.
pub fn line_at(code: &str, offset: usize) -> usize {
    let before = code.encode_utf16().take(offset);
    before.filter(|unit| *unit == u16::from(b'\n')).count()
}

/// How many bytes Shift+Tab takes from the start of `line`: a tab, or up to
/// four spaces.
fn outdent(line: &str) -> usize {
    if line.starts_with('\t') {
        return 1;
    }
    let spaces = line.bytes().take_while(|b| *b == b' ').count();
    spaces.min(INDENT.len())
}

// Book ch. 8 (strings): a `String` is UTF-8 and is sliced by bytes, but the
// browser counts UTF-16 units. "é" is 2 bytes and 1 unit, an emoji is
// 4 bytes and 2 units, so an offset is converted before it is used.

/// The byte where `units` UTF-16 units of `text` end.
fn byte_at(text: &str, units: usize) -> usize {
    let mut seen = 0;
    for (byte, c) in text.char_indices() {
        if seen >= units {
            return byte;
        }
        seen += c.len_utf16();
    }
    text.len()
}

/// The length of `text` as the browser counts it.
fn units(text: &str) -> usize {
    text.encode_utf16().count()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Presses `key` in `before`, where `[` and `]` are the ends of the
    /// selection and `|` is a caret, and gives the text in the same form.
    fn press(before: &str, key: EditKey) -> Option<String> {
        let marks = ['[', ']', '|'];
        let at = |mark| {
            let byte = before.find(mark)?;
            let text: String = before[..byte].replace(marks, "");
            Some(text.encode_utf16().count())
        };
        let start = at('[').or_else(|| at('|')).unwrap();
        let end = at(']').unwrap_or(start);
        let code: Vec<u16> = before.replace(marks, "").encode_utf16().collect();

        let edit = edit(&String::from_utf16(&code).unwrap(), start..end, key)?;
        // The browser's side of it: every offset counts UTF-16 units.
        let mut units = code;
        units.splice(edit.range, edit.text.encode_utf16());
        let piece = |range: Range<usize>| String::from_utf16(&units[range]).unwrap();
        let Range { start, end } = edit.selection;
        let (head, tail) = (piece(0..start), piece(end..units.len()));
        Some(if start == end {
            format!("{head}|{tail}")
        } else {
            format!("{head}[{}]{tail}", piece(start..end))
        })
    }

    #[track_caller]
    fn check(key: EditKey, before: &str, after: &str) {
        assert_eq!(press(before, key).as_deref(), Some(after), "{before:?}");
    }

    #[test]
    fn tab_puts_four_spaces_at_the_caret() {
        check(EditKey::Tab, "ab|c", "ab    |c");
        check(EditKey::Tab, "|abc\nd", "    |abc\nd");
        check(EditKey::Tab, "|", "    |");
        check(EditKey::Tab, "a\n|", "a\n    |");
        check(EditKey::Tab, "a[bc]d\ne", "a    |d\ne");
    }

    #[test]
    fn tab_indents_each_selected_line() {
        check(EditKey::Tab, "x\n[a\nb]\ny", "x\n[    a\n    b]\ny");
        check(EditKey::Tab, "a[b\nc]d", "    a[b\n    c]d");
        check(EditKey::Tab, "[a\n\nb]", "[    a\n\n    b]");
        // The selection ends where the line `b` starts: `b` stays.
        check(EditKey::Tab, "[a\n]b", "[    a\n]b");
        check(EditKey::Tab, "[\na]", "[\n    a]");
        assert_eq!(press("[\n\n]", EditKey::Tab), None);
    }

    #[test]
    fn shift_tab_removes_up_to_four_spaces() {
        assert_eq!(press("a|b", EditKey::ShiftTab), None);
        assert_eq!(press("|", EditKey::ShiftTab), None);
        check(EditKey::ShiftTab, "  a|b", "a|b");
        check(EditKey::ShiftTab, "    a|b", "a|b");
        check(EditKey::ShiftTab, "x\n      a|b\ny", "x\n  a|b\ny");
        check(EditKey::ShiftTab, "\t\ta|b", "\ta|b");
        check(EditKey::ShiftTab, "x\n    |", "x\n|");
        // The caret inside the indent never leaves its line.
        check(EditKey::ShiftTab, "x\n  |    a", "x\n|  a");
        check(EditKey::ShiftTab, "x\n     | a", "x\n | a");
    }

    #[test]
    fn shift_tab_works_on_each_selected_line() {
        check(
            EditKey::ShiftTab,
            "[    a\n\n  b\nc\n\td]",
            "[a\n\nb\nc\nd]",
        );
        check(EditKey::ShiftTab, "    a[b\n    c]d", "a[b\nc]d");
        check(EditKey::ShiftTab, "[    a\n]    b", "[a\n]    b");
        check(EditKey::ShiftTab, "    [ab]", "[ab]");
        check(EditKey::ShiftTab, "  [  a\n  ]  b", "[a\n]b");
    }

    /// Undo selects what an edit replaced, so an edit replaces no more than
    /// it has to.
    #[test]
    fn an_edit_leaves_out_the_end_that_stays() {
        let shift = |code: &str, selection| {
            let edit = edit(code, selection, EditKey::ShiftTab).unwrap();
            (edit.range, edit.text)
        };
        assert_eq!(shift("x = 1\n    abc = 2", 14..14), (6..10, String::new()));
        assert_eq!(shift("      a", 6..6), (0..4, String::new()));
        assert_eq!(shift("    ", 4..4), (0..4, String::new()));
        // "é🐍" is 3 units; the last line's text stays out of the edit.
        assert_eq!(
            shift("é🐍\n    ã🐍\n    ç🐍", 4..19),
            (4..16, "ã🐍\n".to_string())
        );
        let tab = edit("ã\n🐍 é", 0..5, EditKey::Tab).unwrap();
        assert_eq!((tab.range, tab.text), (0..2, "    ã\n    ".to_string()));
    }

    #[test]
    fn enter_keeps_the_indent() {
        check(EditKey::Enter, "ab|", "ab\n|");
        check(EditKey::Enter, "|", "\n|");
        check(EditKey::Enter, "x\n    ab|", "x\n    ab\n    |");
        check(EditKey::Enter, "\tab|", "\tab\n\t|");
        check(EditKey::Enter, "    a|b", "    a\n    |b");
        // Only the indent before the caret counts.
        check(EditKey::Enter, "  |  ab", "  \n  |  ab");
        check(EditKey::Enter, "|    ab", "\n|    ab");
        check(EditKey::Enter, "  a[b\n  c]d", "  a\n  |d");
    }

    #[test]
    fn enter_after_a_colon_goes_one_level_in() {
        check(EditKey::Enter, "if x:|", "if x:\n    |");
        check(EditKey::Enter, "    if x:  |", "    if x:  \n        |");
        check(EditKey::Enter, "if x:|  y", "if x:\n    |  y");
        check(EditKey::Enter, "{1:|2}", "{1:\n    |2}");
        check(EditKey::Enter, "if x:  # why|", "if x:  # why\n|");
        check(EditKey::Enter, "if x|:", "if x\n|:");
    }

    #[test]
    fn the_line_of_an_offset() {
        assert_eq!(line_at("", 0), 0);
        assert_eq!(line_at("🐍\nb", 2), 0);
        assert_eq!(line_at("🐍\nb", 3), 1);
        assert_eq!(line_at("a\n", 2), 1);
    }

    #[test]
    fn accents_and_emoji_do_not_move_the_caret() {
        check(EditKey::Tab, "# ação 🐍|x", "# ação 🐍    |x");
        check(EditKey::Tab, "é[ã🐍]x", "é    |x");
        check(EditKey::Tab, "🐍\n[é\n🐍]é", "🐍\n[    é\n    🐍]é");
        check(EditKey::ShiftTab, "é🐍\n    ã🐍|x", "é🐍\nã🐍|x");
        check(EditKey::Enter, "é\n  \"🐍\":|", "é\n  \"🐍\":\n      |");
    }
}
