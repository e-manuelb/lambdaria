//! The languages the game speaks. Each plaza speaks one of them (spec 6.2,
//! ADR 021), and the client shows its texts in one of them.

use serde::{Deserialize, Serialize};

/// A language of the game. On the wire it is its tag, `"pt"` or `"en"`.
// Book ch. 6 (enums): a closed set of choices; adding Spanish later means
// adding a variant, and the compiler then points at every `match` to update.
// Book ch. 10 (traits): deriving `Hash` and `Eq` is what lets a `Lang` be
// (part of) a `HashMap` key, as in the server's plaza directory.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Lang {
    /// Portuguese, the language of a message that does not say (an older
    /// client) and of a guest who asks for none.
    #[default]
    Pt,
    En,
}

impl Lang {
    /// Every language, for tests that check each one has what it needs.
    pub const ALL: [Lang; 2] = [Lang::Pt, Lang::En];

    /// The BCP 47 tag, as on the wire and in `<html lang>`: `"pt"` or `"en"`.
    pub fn tag(self) -> &'static str {
        match self {
            Lang::Pt => "pt",
            Lang::En => "en",
        }
    }

    /// The language with exactly this tag, or `None` for any other text.
    pub fn from_tag(tag: &str) -> Option<Lang> {
        // Book ch. 6 (match): string literals are patterns too; `_` takes
        // everything else.
        match tag {
            "pt" => Some(Lang::Pt),
            "en" => Some(Lang::En),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lang_round_trips() {
        for lang in Lang::ALL {
            assert_eq!(Lang::from_tag(lang.tag()), Some(lang));
            let json = serde_json::to_string(&lang).unwrap();
            assert_eq!(json, format!("\"{}\"", lang.tag()));
            assert_eq!(serde_json::from_str::<Lang>(&json).unwrap(), lang);
        }
    }

    #[test]
    fn unknown_lang_tag_is_none() {
        for tag in ["", "es", "PT", "pt-BR", "english"] {
            assert_eq!(Lang::from_tag(tag), None, "{tag:?}");
        }
        assert!(serde_json::from_str::<Lang>("\"es\"").is_err());
    }
}
