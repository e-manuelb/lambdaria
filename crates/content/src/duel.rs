//! Which questions are fit for a quiz duel, whoever plays (M6 Task 5).
//!
//! The server picks the questions two players get (`server/src/duel`), and
//! `lambdaria-content stats` counts them per master. Both use the rules
//! here, so Content sees the same numbers the server plays with. What
//! depends on the two players (finished masters and tracks) stays in the
//! server.

use lambdaria_shared::duel::MAX_WORDS;

use crate::bundle::{AnswerKey, QuestionItem, QuestionItemText};

/// The words a player has to read: question, options and code. The `why`
/// is shown only after the duel, so it does not count.
pub fn words(text: &QuestionItemText) -> usize {
    // Book ch. 13 (iterators): `chain` reads the three sources as one
    // sequence, and `Option::iter` yields nothing for a missing part.
    text.q
        .iter()
        .chain(&text.options)
        .chain(&text.code)
        .map(|part| part.split_whitespace().count())
        .sum()
}

/// Whether one version of a question may be asked in a duel: a choice or a
/// "complete the code", with at most [`MAX_WORDS`] in every language.
pub fn fits(item: &QuestionItem) -> bool {
    // Book ch. 6 (`match` and enums): a "click the line" question needs a
    // tap on code, which a duel round does not offer.
    let kind = match item.key {
        AnswerKey::Choice { .. } | AnswerKey::Complete { .. } => true,
        AnswerKey::Bug { .. } => false,
    };
    kind && item.texts.values().all(|text| words(text) <= MAX_WORDS)
}

/// Whether `chapter` is one of a master's `required` chapters, which come
/// first, numbered from 1. The extra chapter and a boss's items (`None`)
/// are not.
pub fn required_chapter(chapter: Option<u8>, required: u8) -> bool {
    chapter.is_some_and(|chapter| (1..=required).contains(&chapter))
}
