//! The word filter (M2 Task 10): insults and slurs, in Portuguese and in
//! English, masked in chat and refused in display names.
//!
//! The lists live in `crates/server/filters/*.txt` and are built into the
//! binary. Both lists apply everywhere, since players mix languages.
//!
//! Matching works on whole words only, after normalizing both the word and
//! the list entry the same way: lowercase, Portuguese accents folded,
//! common "leet" swaps undone (`0` → `o`, `@` → `a`...) and repeated letters
//! collapsed. So "0T4ÁÁRIO" matches "otário", but "computador" does not
//! match "puta": a longer word that merely contains a listed one is fine.

use std::collections::HashSet;
use std::sync::OnceLock;

// Book ch. 7 (paths): `include_str!` reads the file at compile time,
// relative to this source file, and embeds it as a `&'static str`.
const PT_LIST: &str = include_str!("../filters/pt.txt");
const EN_LIST: &str = include_str!("../filters/en.txt");

/// What each character of a filtered word becomes in chat.
pub const MASK: char = '•';

/// The normalized words of both lists, parsed on first use.
fn filtered_words() -> &'static HashSet<String> {
    // Book ch. 16 (shared state): a `OnceLock` runs the closure once, even
    // if many connections ask at the same moment, and then hands everyone
    // a reference to the same set. No `Mutex` is needed: the set is never
    // changed after that.
    static WORDS: OnceLock<HashSet<String>> = OnceLock::new();
    // Book ch. 8 (HashSet): looking a word up is one hash, however long
    // the lists grow.
    WORDS.get_or_init(|| parse_list(PT_LIST).chain(parse_list(EN_LIST)).collect())
}

/// The normalized entries of one list: one word per line, `#` comments and
/// blank lines skipped.
// Book ch. 13 (iterators): the result is a lazy iterator; nothing is
// parsed until someone consumes it. The `'_` says it borrows `source`.
fn parse_list(source: &str) -> impl Iterator<Item = String> + '_ {
    source
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .map(normalize)
}

/// Whether `c` belongs to a word. Digits, `@` and `$` do, because they stand
/// in for letters ("@sshole", "a$$hole").
fn is_word_char(c: char) -> bool {
    c.is_alphanumeric() || c == '@' || c == '$'
}

/// One character with its accent folded and its leet swap undone.
fn fold(c: char) -> char {
    match c {
        'á' | 'à' | 'â' | 'ã' | 'ä' | '4' | '@' => 'a',
        'é' | 'ê' | '3' => 'e',
        'í' | '1' => 'i',
        'ó' | 'ô' | 'õ' | '0' => 'o',
        'ú' | 'ü' => 'u',
        'ç' => 'c',
        '5' | '$' => 's',
        other => other,
    }
}

/// The form a word is compared in: lowercase, folded, and with each run of
/// the same letter collapsed to one ("otaaario" → "otario").
fn normalize(word: &str) -> String {
    let mut normal = String::with_capacity(word.len());
    // Book ch. 8 (strings): lowercasing one `char` may give more than one
    // (`'İ'` gives two), so `to_lowercase` returns an iterator and
    // `flat_map` flattens them all into one stream.
    for c in word.chars().flat_map(char::to_lowercase).map(fold) {
        if !normal.ends_with(c) {
            normal.push(c);
        }
    }
    normal
}

/// Whether one whole word is on a list.
fn is_filtered(word: &str) -> bool {
    !word.is_empty() && filtered_words().contains(&normalize(word))
}

/// Whether `text` has a filtered word, for display names.
pub fn has_filtered_word(text: &str) -> bool {
    // Book ch. 13 (iterators): `split` with a closure cuts the text at
    // every non-word character; `any` stops at the first filtered word.
    text.split(|c: char| !is_word_char(c)).any(is_filtered)
}

/// `text` with each filtered word replaced by [`MASK`], one per character,
/// so the message keeps its length and its spaces.
pub fn mask(text: &str) -> String {
    let mut masked = String::with_capacity(text.len());
    let mut word = String::new();
    for c in text.chars() {
        if is_word_char(c) {
            word.push(c);
        } else {
            push_word(&mut masked, &mut word);
            masked.push(c);
        }
    }
    push_word(&mut masked, &mut word);
    masked
}

/// Moves the `word` gathered so far into `masked`, masked if filtered.
// Book ch. 4 (references): both are `&mut` borrows, so this helper writes
// into the caller's strings instead of returning new ones.
fn push_word(masked: &mut String, word: &mut String) {
    if is_filtered(word) {
        masked.extend(std::iter::repeat_n(MASK, word.chars().count()));
    } else {
        masked.push_str(word);
    }
    word.clear();
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `n` mask characters.
    fn dots(n: usize) -> String {
        MASK.to_string().repeat(n)
    }

    #[test]
    fn masks_listed_word() {
        assert_eq!(mask("você é um idiota"), format!("você é um {}", dots(6)));
        // Case does not matter, and punctuation around the word stays.
        assert_eq!(mask("IDIOTA!"), format!("{}!", dots(6)));
        assert_eq!(mask("(babaca)"), format!("({})", dots(6)));
        // A message with no filtered word is left as it is.
        assert_eq!(mask("olá, tudo bem?"), "olá, tudo bem?");
    }

    #[test]
    fn masks_accented_and_leet_variants() {
        for variant in [
            "otário",
            "otario",
            "OTÁRIO",
            "0t4r10",
            "otááário",
            "0taaarioo",
        ] {
            assert_eq!(mask(variant), dots(variant.chars().count()), "{variant}");
        }
        for variant in ["a55hole", "@sshole", "a$$hole", "aaasssshole", "4SSH0LE"] {
            assert_eq!(mask(variant), dots(variant.chars().count()), "{variant}");
        }
        assert_eq!(mask("desgraçado"), dots(10));
        assert_eq!(mask("desgracado"), dots(10));
    }

    #[test]
    fn does_not_mask_inside_longer_word() {
        // "puta", "cunt", "spic" and "imbecil" each hide inside these.
        for clean in [
            "computador",
            "Scunthorpe",
            "spicy food",
            "imbecilidade",
            "idiotice",
        ] {
            assert_eq!(mask(clean), clean);
            assert!(!has_filtered_word(clean), "{clean}");
        }
    }

    #[test]
    fn mask_keeps_length() {
        for text in [
            "idiota",
            "seu 0T4ÁR10!!",
            "ççç desgraçada ççç",
            "a$$hole, moron.",
            "nada aqui",
        ] {
            let masked = mask(text);
            assert_eq!(masked.chars().count(), text.chars().count(), "{text}");
            // Only word characters were replaced: the spaces are where they
            // were.
            let spaces = |s: &str| s.match_indices(' ').count();
            assert_eq!(spaces(&masked), spaces(text), "{text}");
        }
    }

    #[test]
    fn both_languages_apply() {
        assert_eq!(mask("idiot, idiota"), format!("{}, {}", dots(5), dots(6)));
        assert!(has_filtered_word("moron"));
        assert!(has_filtered_word("babaca"));
    }

    #[test]
    fn filtered_name_is_refused() {
        // The profile route refuses these (see `tests/profile.rs`); names
        // are checked word by word, with `_ - .` and spaces between.
        for name in ["idiota", "Ana Babaca", "dev_moron", "m0r0n.42", "Otário"] {
            assert!(has_filtered_word(name), "{name}");
        }
        for name in ["Ana Clara", "dev_42", "Scunthorpe", "computador"] {
            assert!(!has_filtered_word(name), "{name}");
        }
    }

    #[test]
    fn lists_parse_and_have_no_duplicates() {
        for (lang, list) in [("pt", PT_LIST), ("en", EN_LIST)] {
            let entries: Vec<String> = parse_list(list).collect();
            assert!(!entries.is_empty(), "{lang} list is empty");
            let unique: HashSet<&String> = entries.iter().collect();
            assert_eq!(unique.len(), entries.len(), "{lang} list has a duplicate");
            for line in list.lines().map(str::trim) {
                if line.is_empty() || line.starts_with('#') {
                    continue;
                }
                // One lowercase whole word per line.
                assert_eq!(line, line.to_lowercase(), "{lang}: {line}");
                assert!(line.chars().all(char::is_alphabetic), "{lang}: {line}");
            }
        }
        // Every entry is in the set both lists build.
        let all = filtered_words();
        assert!(
            parse_list(PT_LIST)
                .chain(parse_list(EN_LIST))
                .all(|w| all.contains(&w))
        );
    }
}
