//! Reads a Fluent file into the lines `src/i18n.rs` fills in. `build.rs` says
//! what a line looks like and calls this while the client compiles; the tests
//! compile the same file again, so a check can be seen refusing a wrong text
//! without breaking the build.

use std::collections::BTreeMap;

use fluent_syntax::ast::{
    Entry, Expression, InlineExpression, Pattern, PatternElement, VariantKey,
};

/// Every message of a Fluent file, one per line.
pub fn messages(source: &str) -> Result<String, String> {
    messages_beside(source, "")
}

/// The same for a file whose texts may also name the messages of `main`. The
/// game looks for a key in both, so none may be in both.
pub fn messages_beside(source: &str, main: &str) -> Result<String, String> {
    let (lines, others) = (read(source)?, read(main)?);
    let mut texts: BTreeMap<&str, &str> =
        others.iter().map(|(key, text)| (*key, &**text)).collect();
    for (key, text) in &lines {
        // Book ch. 8 (hash maps; a `BTreeMap` does the same): `insert` gives
        // back the value the key had, if any.
        if texts.insert(key, text).is_some() {
            return Err(format!("{key} is in the main file too"));
        }
    }
    for (key, _) in &lines {
        follow(&texts, &mut vec![*key])?;
    }
    Ok(lines
        .iter()
        .map(|(key, text)| format!("{key}={text}\n"))
        .collect())
}

/// Only the messages `keys` of a file, and the ones their texts name: what a
/// program without the whole file needs of it. A key that is not there is an
/// error.
pub fn only(source: &str, keys: &[&str]) -> Result<String, String> {
    let lines = read(source)?;
    let texts: BTreeMap<&str, &str> = lines.iter().map(|(key, text)| (*key, &**text)).collect();
    // Book ch. 8 (vectors): a `Vec` as the list of what is still to be looked
    // at, which grows while it is read.
    let mut wanted: Vec<&str> = keys.to_vec();
    let mut chosen: BTreeMap<&str, &str> = BTreeMap::new();
    while let Some(key) = wanted.pop() {
        let Some((&key, &text)) = texts.get_key_value(key) else {
            return Err(format!("{key} is not there"));
        };
        if chosen.insert(key, text).is_none() {
            wanted.extend(named(text));
        }
    }
    Ok(chosen
        .iter()
        .map(|(key, text)| format!("{key}={text}\n"))
        .collect())
}

/// The messages a text names. A text holds no brace of its own, so each `{`
/// starts a name; the ones with a `$` are arguments.
pub fn named(text: &str) -> impl Iterator<Item = &str> {
    let braces = text.split('{').skip(1);
    braces
        .filter(|inside| !inside.starts_with('$'))
        .map(|inside| inside.split('}').next().unwrap_or(inside))
}

/// The key and the text of every message of a file, in the order of the keys.
fn read(source: &str) -> Result<Vec<(&str, String)>, String> {
    let resource =
        fluent_syntax::parser::parse(source).map_err(|(_, errors)| format!("{errors:?}"))?;
    let mut lines = Vec::new();
    for entry in &resource.body {
        match entry {
            Entry::Message(message) if message.attributes.is_empty() => {
                let key = message.id.name;
                let value = message.value.as_ref().ok_or(format!("{key} has no text"))?;
                // Book ch. 9 (`?`): the first message with something the
                // game cannot show ends the work, with its key.
                let text = text(value, false).map_err(|what| format!("{key} has {what}"))?;
                lines.push((key, text));
            }
            Entry::Comment(_) | Entry::GroupComment(_) | Entry::ResourceComment(_) => {}
            other => return Err(format!("not a plain message: {other:?}")),
        }
    }
    lines.sort();
    if let Some(twice) = lines.windows(2).find(|pair| pair[0].0 == pair[1].0) {
        return Err(format!("{} is there twice", twice[0].0));
    }
    Ok(lines)
}

/// Goes from the last message of `path` to every message its text names, and
/// on from there. A name nobody has, or one already in `path`, is an error:
/// the game would show the bare name, or never finish filling in the text.
// Book ch. 4 (borrowing): one `Vec`, lent to each step, which takes its own
// name off again before it gives the `Vec` back.
fn follow<'a>(texts: &BTreeMap<&'a str, &'a str>, path: &mut Vec<&'a str>) -> Result<(), String> {
    let key = path[path.len() - 1];
    for name in named(texts[key]) {
        if !texts.contains_key(name) {
            return Err(format!("{key} names {{ {name} }}, which is not there"));
        }
        let round = path.iter().position(|&seen| seen == name);
        path.push(name);
        if let Some(start) = round {
            return Err(format!("{name} goes round: {}", path[start..].join(" > ")));
        }
        follow(texts, path)?;
        path.pop();
    }
    Ok(())
}

/// One text with its braces. `inside` says it is a case of a choice, which
/// cannot hold another choice: `src/i18n.rs` splits the cases at every `|`.
fn text(pattern: &Pattern<&str>, inside: bool) -> Result<String, String> {
    let mut out = String::new();
    for element in &pattern.elements {
        match element {
            PatternElement::TextElement { value } if value.contains(['{', '}', '|', '\n']) => {
                return Err(format!("a brace, a bar or a line break in {value:?}"));
            }
            PatternElement::TextElement { value } => out.push_str(value),
            PatternElement::Placeable { expression } => match expression {
                Expression::Inline(inline) => out.push_str(&format!("{{{}}}", name(inline)?)),
                Expression::Select { .. } if inside => {
                    return Err("a choice inside a choice".to_string());
                }
                Expression::Select { selector, variants } => {
                    out.push_str(&format!("{{{}", name(selector)?));
                    // The game takes the first case that fits, and the default
                    // fits everything: a case after it would never show.
                    if variants.last().is_none_or(|last| !last.default) {
                        return Err("a choice whose default (`*`) is not the last case".to_string());
                    }
                    for variant in variants {
                        let case = if variant.default {
                            "*"
                        } else {
                            case(&variant.key)?
                        };
                        out.push_str(&format!("|{case}={}", text(&variant.value, true)?));
                    }
                    out.push('}');
                }
            },
        }
    }
    Ok(out)
}

/// What a case that is not the default looks for: a number, a word, or `one`,
/// the only plural form `src/i18n.rs` knows.
fn case<'a>(key: &VariantKey<&'a str>) -> Result<&'a str, String> {
    match *key {
        VariantKey::Identifier {
            name: name @ ("zero" | "two" | "few" | "many" | "other"),
        } => Err(format!(
            "the plural form [{name}], which only the default can be"
        )),
        VariantKey::Identifier { name } => Ok(name),
        // The game compares it with the number as Rust writes it: `[1.0]`
        // would never fit.
        VariantKey::NumberLiteral { value }
            if value.parse::<i64>().map(|n| n.to_string()).as_deref() != Ok(value) =>
        {
            Err(format!("[{value}], which is not a plain whole number"))
        }
        VariantKey::NumberLiteral { value } => Ok(value),
    }
}

/// What a brace names: `$count` for an argument, `at-time` for a message.
fn name(inline: &InlineExpression<&str>) -> Result<String, String> {
    match inline {
        InlineExpression::VariableReference { id } => Ok(format!("${}", id.name)),
        InlineExpression::MessageReference {
            id,
            attribute: None,
        } => Ok(id.name.to_string()),
        other => Err(format!("something the game does not fill in: {other:?}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The reason the build stops with, for a file with `source`.
    fn refusal(source: &str) -> String {
        messages(source).expect_err("this file must stop the build")
    }

    #[test]
    fn a_choice_is_one_line() {
        let source = "k = { $n ->\n    [0] none\n    [one] one\n   *[other] { $n } of them\n }\n";
        assert_eq!(
            messages(source).unwrap(),
            "k={$n|0=none|one=one|*={$n} of them}\n"
        );
    }

    #[test]
    fn the_default_comes_last() {
        let reason = refusal("late = { $n ->\n   *[other] many\n    [one] one\n }\n");
        assert!(reason.starts_with("late has"), "{reason}");
        assert!(reason.contains("default"), "{reason}");
    }

    #[test]
    fn one_is_the_only_plural_form_that_is_not_the_default() {
        for form in ["zero", "two", "few", "many", "other"] {
            let source = format!("plural = {{ $n ->\n    [{form}] a\n   *[else] b\n }}\n");
            let reason = refusal(&source);
            assert!(reason.starts_with("plural has"), "{reason}");
            assert!(reason.contains(&format!("[{form}]")), "{reason}");
        }
        // As the default it fits everything, whatever its name.
        assert!(messages("k = { $n ->\n    [one] a\n   *[many] b\n }\n").is_ok());
    }

    #[test]
    fn a_number_is_written_the_way_the_game_writes_it() {
        for number in ["1.0", "01", "-0"] {
            let source = format!("k = {{ $n ->\n    [{number}] a\n   *[other] b\n }}\n");
            assert!(refusal(&source).contains(number));
        }
        assert!(messages("k = { $n ->\n    [-1] a\n   *[other] b\n }\n").is_ok());
    }

    /// Only a choice may go over several lines: its cases, not their text.
    #[test]
    fn a_text_is_one_line() {
        for source in [
            "k = one\n    two\n",
            "k =\n    one\n    two\n",
            "k = { $n ->\n   *[other] one\n        two\n }\n",
        ] {
            let reason = refusal(source);
            assert!(reason.starts_with("k has"), "{reason}");
            assert!(reason.contains("a line break"), "{reason}");
        }
    }

    #[test]
    fn a_brace_holds_no_literal() {
        for literal in ["\"text\"", "\"\"", "5"] {
            let reason = refusal(&format!("k = a {{ {literal} }}\n"));
            assert!(reason.contains("does not fill in"), "{reason}");
        }
    }

    #[test]
    fn a_message_it_names_is_there() {
        let reason = refusal("a = see { gone }\n");
        assert_eq!(reason, "a names { gone }, which is not there");
        // Also from a case of a choice.
        let reason = refusal("a = { $n ->\n    [one] { gone }\n   *[other] b\n }\n");
        assert_eq!(reason, "a names { gone }, which is not there");
        assert_eq!(
            messages("a = see { b }\nb = B\n").unwrap(),
            "a=see {b}\nb=B\n"
        );
    }

    #[test]
    fn a_second_file_may_name_messages_of_the_main_one() {
        let main = "date = { $dd }\n";
        // Only its own messages come out.
        assert_eq!(
            messages_beside("when = { date }, { $time }\n", main).unwrap(),
            "when={date}, {$time}\n"
        );
        let refusal = |source| messages_beside(source, main).expect_err("it must stop the build");
        assert_eq!(
            refusal("when = { gone }\n"),
            "when names { gone }, which is not there"
        );
        assert_eq!(refusal("date = today\n"), "date is in the main file too");
        // What is wrong in one file alone is still refused.
        assert_eq!(refusal("a = { a }\n"), "a goes round: a > a");
        assert!(refusal("a = x { \"text\" }\n").contains("does not fill in"));
    }

    /// The messages a text names come with it, and theirs too.
    #[test]
    fn a_part_of_a_file_has_all_it_names() {
        let source = "a = { b }\nb = { $n ->\n    [one] { c }\n   *[other] x\n }\nc = C\nd = D\n";
        assert_eq!(
            only(source, &["a"]).unwrap(),
            "a={b}\nb={$n|one={c}|*=x}\nc=C\n"
        );
        assert_eq!(only(source, &["d", "c", "d"]).unwrap(), "c=C\nd=D\n");
        assert_eq!(only(source, &["gone"]).unwrap_err(), "gone is not there");
    }

    #[test]
    fn messages_do_not_go_round() {
        assert_eq!(refusal("a = { a }\n"), "a goes round: a > a");
        let reason =
            refusal("a = { b }\nb = { c }\nc = { $n ->\n    [one] x\n   *[other] { b }\n }\n");
        assert_eq!(reason, "b goes round: b > c > b");
        // Two ways to the same message are not a circle.
        assert!(messages("a = { b } { c }\nb = { d }\nc = { d }\nd = D\n").is_ok());
    }
}
