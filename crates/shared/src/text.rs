//! Text helpers shared by the chat and the display names.
//!
//! Some Unicode characters draw nothing but change how the text around
//! them looks: bidirectional controls can flip a line so it reads
//! backwards, and zero-width characters can hide inside a word. Both chat
//! messages and display names remove them before any other check.

/// Variation selector 16: after an emoji such as "❤" or "☀" it asks for
/// the colour emoji form instead of the plain text symbol. It is kept, so
/// "❤️" stays red; the other variation selectors are removed.
pub const VS16: char = '\u{FE0F}';

/// Whether `c` is a bidirectional control, a zero-width character or
/// another invisible format character: it draws nothing, but can reorder
/// or split the text around it.
pub fn is_invisible_format(c: char) -> bool {
    // Book ch. 6 (`matches!` and patterns): ranges of `char`s work as
    // patterns, like ranges of numbers.
    matches!(
        c,
        // Bidirectional controls: LRE, RLE, PDF, LRO, RLO...
        '\u{202A}'..='\u{202E}'
            // ...the isolates LRI, RLI, FSI, PDI...
            | '\u{2066}'..='\u{2069}'
            // ...and the marks LRM and RLM.
            | '\u{200E}'
            | '\u{200F}'
            // Zero-width space, non-joiner and joiner, word joiner, and the
            // zero-width no-break space (the byte order mark).
            | '\u{200B}'..='\u{200D}'
            | '\u{2060}'
            | '\u{FEFF}'
            // Other format characters (Unicode category Cf) that draw
            // nothing and could hide inside a word: soft hyphen, combining
            // grapheme joiner, Arabic letter mark...
            | '\u{00AD}'
            | '\u{034F}'
            | '\u{061C}'
            // ...Mongolian variation selectors and vowel separator...
            | '\u{180B}'..='\u{180F}'
            // ...invisible math operators (function application, invisible
            // times, separator and plus)...
            | '\u{2061}'..='\u{2064}'
            // ...deprecated shaping controls...
            | '\u{206A}'..='\u{206F}'
            // ...variation selectors 1 to 15 (16, `VS16`, is kept)...
            | '\u{FE00}'..='\u{FE0E}'
            // ...interlinear annotation marks...
            | '\u{FFF9}'..='\u{FFFB}'
            // ...and the tag characters.
            | '\u{E0000}'..='\u{E007F}'
    )
}

/// `text` without its invisible format characters (see
/// [`is_invisible_format`]).
pub fn strip_invisible(text: &str) -> String {
    // Book ch. 13 (iterators): `filter` keeps the characters that pass and
    // `collect` builds a new `String` from them.
    text.chars().filter(|&c| !is_invisible_format(c)).collect()
}

/// `raw` cleaned as one line of chat (also used for report details):
/// invisible format characters are removed (see [`is_invisible_format`]),
/// a [`VS16`] that does not follow a visible character is removed too,
/// every whitespace character (spaces, tabs, line breaks) becomes a space,
/// other control characters are removed, the ends are trimmed and runs of
/// spaces collapse to one.
pub fn clean_line(raw: &str) -> String {
    // Book ch. 8 (strings): a `String` is UTF-8 bytes, so the work is
    // done on `chars()`, one Unicode scalar value at a time. Whitespace
    // is also a control character (`\n`, `\t`), so it is kept here and
    // handled by `split_whitespace` below.
    let mut visible = String::with_capacity(raw.len());
    for c in raw.chars() {
        if is_invisible_format(c) || (c.is_control() && !c.is_whitespace()) {
            continue;
        }
        // VS16 draws nothing by itself: it only changes the character
        // before it. Alone, after a space or after another VS16 it would
        // let an invisible message through, so it is dropped there.
        // Book ch. 6 (`Option`): `next_back()` gives the last character
        // kept so far, or `None` at the start; `is_some_and` checks it.
        let after_visible = visible
            .chars()
            .next_back()
            .is_some_and(|prev| prev != VS16 && !prev.is_whitespace());
        if c == VS16 && !after_visible {
            continue;
        }
        visible.push(c);
    }
    // `split_whitespace` skips leading, trailing and repeated
    // whitespace, so joining its words with one space trims and
    // collapses in one go.
    visible.split_whitespace().collect::<Vec<&str>>().join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strips_bidi_and_zero_width_only() {
        assert_eq!(strip_invisible("a\u{202E}b\u{200B}c\u{FEFF}"), "abc");
        assert_eq!(strip_invisible("\u{2066}x\u{2069}\u{200E}\u{200F}"), "x");
        // Ordinary text, accents and emoji are untouched.
        assert_eq!(strip_invisible("olá 👋 ç"), "olá 👋 ç");
    }

    #[test]
    fn strips_format_characters_that_hide_in_a_word() {
        for hidden in [
            '\u{00AD}',  // soft hyphen
            '\u{034F}',  // combining grapheme joiner
            '\u{061C}',  // Arabic letter mark
            '\u{180B}',  // Mongolian free variation selector one
            '\u{180E}',  // Mongolian vowel separator
            '\u{2061}',  // function application
            '\u{2064}',  // invisible plus
            '\u{206A}',  // inhibit symmetric swapping
            '\u{206F}',  // nominal digit shapes
            '\u{FE00}',  // variation selector 1
            '\u{FE0E}',  // variation selector 15 (text presentation)
            '\u{FFF9}',  // interlinear annotation anchor
            '\u{FFFB}',  // interlinear annotation terminator
            '\u{E0001}', // language tag
            '\u{E007F}', // cancel tag
        ] {
            let text = format!("idi{hidden}ota");
            assert_eq!(strip_invisible(&text), "idiota", "U+{:04X}", hidden as u32);
        }
        // Combining accents are visible: they stay (the word filter folds
        // them itself).
        assert_eq!(strip_invisible("ota\u{0301}rio"), "ota\u{0301}rio");
    }

    #[test]
    fn keeps_vs16_emoji_presentation() {
        // VS16 asks for the colour emoji form: "❤️" without it is a plain
        // black heart in most fonts.
        assert_eq!(
            strip_invisible("❤\u{FE0F} ☀\u{FE0F}"),
            "❤\u{FE0F} ☀\u{FE0F}"
        );
        assert_eq!(
            clean_line("oi! ❤\u{FE0F}  ☀\u{FE0F}"),
            "oi! ❤\u{FE0F} ☀\u{FE0F}"
        );
        assert!(!is_invisible_format(VS16));
    }

    #[test]
    fn drops_vs16_that_follows_nothing_visible() {
        assert_eq!(clean_line("\u{FE0F}\u{FE0F}\u{FE0F}"), "");
        assert_eq!(clean_line("  \u{FE0F}  \u{FE0F} "), "");
        assert_eq!(clean_line("\u{FE0E}\u{FE0F}"), "");
        assert_eq!(clean_line("oi \u{FE0F}"), "oi");
        // Only the first VS16 after a symbol is kept.
        assert_eq!(clean_line("❤\u{FE0F}\u{FE0F}"), "❤\u{FE0F}");
    }

    #[test]
    fn still_strips_other_variation_selectors() {
        for c in '\u{FE00}'..='\u{FE0E}' {
            assert!(is_invisible_format(c), "U+{:04X}", c as u32);
            assert_eq!(strip_invisible(&format!("a{c}b")), "ab");
        }
    }
}
