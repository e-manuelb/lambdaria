//! Text helpers shared by the chat and the display names.
//!
//! Some Unicode characters draw nothing but change how the text around
//! them looks: bidirectional controls can flip a line so it reads
//! backwards, and zero-width characters can hide inside a word. Both chat
//! messages and display names remove them before any other check.

/// Whether `c` is a bidirectional control or a zero-width character:
/// invisible, but able to reorder or split the text around it.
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
    )
}

/// `text` without its bidirectional controls and zero-width characters.
pub fn strip_invisible(text: &str) -> String {
    // Book ch. 13 (iterators): `filter` keeps the characters that pass and
    // `collect` builds a new `String` from them.
    text.chars().filter(|&c| !is_invisible_format(c)).collect()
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
}
