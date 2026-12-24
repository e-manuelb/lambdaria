//! Build script: turns the Fluent files in `locales/` into the texts that go
//! inside the `.wasm`. Fluent's own parser reads them here, on the computer
//! that compiles, so neither the parser nor the comments are downloaded by
//! the players.
//!
//! Each message becomes one line, `key=text`, in the order of the keys. What
//! changes inside a text stays in braces:
//!
//! - `{$name}`: an argument;
//! - `{other-key}`: another message;
//! - `{$count|0=none|one=one new|*=many new}`: a choice, one `|case=text`
//!   for each case; `*` is the default.
//!
//! `src/i18n.rs` fills them in. It covers the part of Fluent the game uses;
//! anything else in a `.ftl` file stops the build here, saying which message
//! has it, instead of showing wrong on the screen.

use std::path::Path;
use std::{env, fs};

use fluent_syntax::ast::{
    Entry, Expression, InlineExpression, Pattern, PatternElement, VariantKey,
};

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=locales");
    // Two checkouts that share one `target` folder share this script's output
    // as well, and going from one to the other changes no date in `locales`.
    // `touch src/main.rs` compiles the crate again there; this line makes it
    // read the texts again too.
    println!("cargo:rerun-if-changed=src/main.rs");
    // Cargo gives a build script a folder for what it writes.
    let out = env::var("OUT_DIR").expect("Cargo sets OUT_DIR");
    for lang in ["pt", "en"] {
        let path = format!("locales/{lang}/main.ftl");
        let source = fs::read_to_string(&path).expect("the locale file is there");
        // Book ch. 9 (`panic!` or `Result`): a build script has nobody to
        // hand an error to, so a wrong file stops the build with its reason.
        let texts = messages(&source).unwrap_or_else(|reason| panic!("{path}: {reason}"));
        fs::write(Path::new(&out).join(format!("{lang}.txt")), texts).expect("OUT_DIR is ours");
    }
}

/// Every message of a Fluent file, one per line.
fn messages(source: &str) -> Result<String, String> {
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
    Ok(lines
        .iter()
        .map(|(key, text)| format!("{key}={text}\n"))
        .collect())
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
                    for variant in variants {
                        let case = match variant.key {
                            _ if variant.default => "*",
                            VariantKey::Identifier { name } => name,
                            VariantKey::NumberLiteral { value } => value,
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
