//! For the tests only: reads the style sheets, so a test can tie a rule in
//! `styles/` to its selector and its `@media`. It reads what our own files
//! use, not all of CSS.

use std::path::Path;

/// A file of this crate, read when the test runs.
pub fn read(path: &str) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(path);
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

/// The code of a source file, without its tests. It is for the one line where
/// a view hands a browser's event or frame to a rule tested elsewhere: that
/// line cannot run here, but it can be read.
pub fn code(path: &str) -> String {
    let source = read(path);
    let (code, _) = source.split_once("mod tests {").expect("its tests");
    code.to_string()
}

pub fn without_comments(css: &str) -> String {
    css.split("/*")
        .enumerate()
        .map(|(i, part)| match i {
            0 => part,
            _ => part.split_once("*/").expect("the end of the comment").1,
        })
        .collect()
}

/// One rule of a style sheet: `selectors { name: value; ... }`.
#[derive(Debug)]
pub struct Rule {
    /// The `@media`, `@supports` or `@keyframes` around it, from the outside
    /// in; empty for a rule that always counts.
    pub at: String,
    selectors: Vec<String>,
    declarations: Vec<(String, String)>,
}

impl Rule {
    /// The value this rule gives to `property`: the last one, as in a
    /// browser.
    // Book ch. 10 (lifetimes): the value is borrowed from the rule. There are
    // two borrowed inputs, but with `&self` the result lives as long as it.
    pub fn value(&self, property: &str) -> Option<&str> {
        let mut all = self.declarations.iter().rev();
        all.find(|(name, _)| name == property)
            .map(|(_, value)| value.as_str())
    }

    /// The names of the variables (`--name`) this rule sets.
    pub fn variables(&self) -> impl Iterator<Item = &str> {
        let names = self.declarations.iter().map(|(name, _)| name.as_str());
        names.filter(|name| name.starts_with("--"))
    }
}

/// `text` with one way of spacing, so two of the same CSS compare equal.
fn tidy(text: &str) -> String {
    let mut text = text.split_whitespace().collect::<Vec<_>>().join(" ");
    for (loose, tight) in [
        (": ", ":"),
        (" :", ":"),
        (", ", ","),
        ("( ", "("),
        (" )", ")"),
    ] {
        text = text.replace(loose, tight);
    }
    text
}

/// The selectors of a list. A comma inside `:is(.a, .b)` does not end one.
fn split_list(list: &str) -> Vec<&str> {
    // Book ch. 13 (closures): `split` takes any test of a character, and this
    // one changes `depth`, which it borrows from around it, as it goes.
    let mut depth = 0;
    list.split(|c| {
        match c {
            '(' => depth += 1,
            ')' => depth -= 1,
            _ => {}
        }
        c == ',' && depth == 0
    })
    .collect()
}

/// Every rule of `css`, in its order.
pub fn rules(css: &str) -> Vec<Rule> {
    let mut rules = Vec::new();
    // Book ch. 8 (vectors): a `Vec` as a stack, with what stands before each
    // `{` still open.
    let mut open: Vec<String> = Vec::new();
    let mut text = String::new();
    for c in without_comments(css).chars() {
        match c {
            '{' => open.push(std::mem::take(&mut text)),
            '}' => {
                let head = open.pop().expect("a `{` for each `}`");
                let body = std::mem::take(&mut text);
                let declarations: Vec<(String, String)> = body
                    .split(';')
                    .filter_map(|line| line.split_once(':'))
                    .map(|(name, value)| (tidy(name), tidy(value)))
                    .collect();
                // Not the end of an `@media`, whose rules are in the list.
                if !declarations.is_empty() {
                    let around: Vec<String> = open.iter().map(|at| tidy(at)).collect();
                    // Only the spaces: `.a :b` and `.a:b` are not the same.
                    let selector = |s: &str| s.split_whitespace().collect::<Vec<_>>().join(" ");
                    rules.push(Rule {
                        at: around.join(" "),
                        selectors: split_list(&head).into_iter().map(selector).collect(),
                        declarations,
                    });
                }
            }
            _ => text.push(c),
        }
    }
    assert!(open.is_empty(), "no `}}` for {open:?}");
    rules
}

/// The rules for exactly `selector`, alone or in a list with others.
pub fn rules_for<'a>(rules: &'a [Rule], selector: &str) -> Vec<&'a Rule> {
    let named = |rule: &&Rule| rule.selectors.iter().any(|s| s == selector);
    rules.iter().filter(named).collect()
}

/// What `selector` gets for `property` inside `at` (`""`: always).
pub fn value<'a>(rules: &'a [Rule], at: &str, selector: &str, property: &str) -> Option<&'a str> {
    let named = rules_for(rules, selector).into_iter().rev();
    named
        .filter(|rule| rule.at == at)
        .find_map(|rule| rule.value(property))
}

#[test]
fn a_rule_is_read_with_its_selector_and_its_media() {
    let css = "/* .a { top: 9px; } */ .a,\n .b  .c{top:1px;top : 2px}
        @media (max-width:9px),( max-height: 8px ) { .a { top: 3px; } } .a.b { left: 4px; }
        :is(.a, .b) .d, .e { top: 5px; }";
    let rules = rules(css);
    let low = "@media (max-width:9px),(max-height:8px)";
    for (at, selector, property, expected) in [
        ("", ".a", "top", Some("2px")),
        ("", ".b .c", "top", Some("2px")),
        (low, ".a", "top", Some("3px")),
        (low, ".b .c", "top", None),
        ("", ".a", "left", None),
        ("", ".b", "left", None),
        ("", ":is(.a, .b) .d", "top", Some("5px")),
        ("", ".e", "top", Some("5px")),
        ("", ".b) .d", "top", None),
    ] {
        let found = value(&rules, at, selector, property);
        assert_eq!(found, expected, "{at} {selector} {property}");
    }
}
