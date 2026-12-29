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
            '{' => {
                // Ours have no rule inside a rule: this reader would miss
                // what stands before it.
                assert!(!text.contains(';'), "a rule inside a rule: {text}");
                open.push(std::mem::take(&mut text));
            }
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

#[test]
#[should_panic(expected = "a rule inside a rule")]
fn a_rule_inside_a_rule_is_refused() {
    rules(".a { top: 1px; .b { left: 2px; } }");
}

/// The names CSS gives to colours. `transparent` and `currentColor` are not
/// colours of their own, so they are not here.
const NAMED: &str = "\
    aliceblue antiquewhite aqua aquamarine azure beige bisque black \
    blanchedalmond blue blueviolet brown burlywood cadetblue chartreuse \
    chocolate coral cornflowerblue cornsilk crimson cyan darkblue darkcyan \
    darkgoldenrod darkgray darkgreen darkgrey darkkhaki darkmagenta \
    darkolivegreen darkorange darkorchid darkred darksalmon darkseagreen \
    darkslateblue darkslategray darkslategrey darkturquoise darkviolet \
    deeppink deepskyblue dimgray dimgrey dodgerblue firebrick floralwhite \
    forestgreen fuchsia gainsboro ghostwhite gold goldenrod gray green \
    greenyellow grey honeydew hotpink indianred indigo ivory khaki \
    lavender lavenderblush lawngreen lemonchiffon lightblue lightcoral \
    lightcyan lightgoldenrodyellow lightgray lightgreen lightgrey \
    lightpink lightsalmon lightseagreen lightskyblue lightslategray \
    lightslategrey lightsteelblue lightyellow lime limegreen linen magenta \
    maroon mediumaquamarine mediumblue mediumorchid mediumpurple \
    mediumseagreen mediumslateblue mediumspringgreen mediumturquoise \
    mediumvioletred midnightblue mintcream mistyrose moccasin navajowhite \
    navy oldlace olive olivedrab orange orangered orchid palegoldenrod \
    palegreen paleturquoise palevioletred papayawhip peachpuff peru pink \
    plum powderblue purple rebeccapurple red rosybrown royalblue \
    saddlebrown salmon sandybrown seagreen seashell sienna silver skyblue \
    slateblue slategray slategrey snow springgreen steelblue tan teal \
    thistle tomato turquoise violet wheat white whitesmoke yellow \
    yellowgreen";

/// The ways to write a colour as a function. `color-mix` is not one: it mixes
/// the colours it is given, and those are read like any other.
const FUNCTIONS: [&str; 11] = [
    "rgb",
    "rgba",
    "hsl",
    "hsla",
    "hwb",
    "lab",
    "lch",
    "oklab",
    "oklch",
    "color",
    "device-cmyk",
];

/// Every colour written out in a value: `#fff`, `rgb(...)` or `white`, and
/// not `var(--white)`.
fn colours(value: &str) -> Vec<String> {
    let mut found = Vec::new();
    let mut rest = value;
    // Book ch. 8 (strings): `find` gives a place in bytes, always the start of
    // a character here, so the slices below are safe.
    let of_word = |c: char| c.is_alphanumeric() || matches!(c, '#' | '-' | '_');
    while let Some(start) = rest.find(of_word) {
        let word = &rest[start..];
        let end = word.find(|c| !of_word(c)).unwrap_or(word.len());
        let (word, after) = word.split_at(end);
        rest = after;
        let name = word.to_ascii_lowercase();
        let is_colour = match name.strip_prefix('#') {
            Some(hex) => {
                matches!(hex.len(), 3 | 4 | 6 | 8) && hex.chars().all(|c| c.is_ascii_hexdigit())
            }
            None if after.starts_with('(') => FUNCTIONS.contains(&name.as_str()),
            None => NAMED.split(' ').any(|named| named == name),
        };
        if is_colour {
            found.push(word.to_string());
        }
    }
    found
}

/// The name and the text of every style sheet; a new one is read too.
// Book ch. 11 (tests): a test may read the project's own files, and so hold a
// rule the compiler knows nothing about.
fn sheets() -> Vec<(String, String)> {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("styles");
    let files = std::fs::read_dir(folder).expect("the folder is there");
    let sheets: Vec<(String, String)> = files
        .map(|file| {
            let name = file.expect("a file").file_name();
            let name = name.to_string_lossy().into_owned();
            assert!(name.ends_with(".css"), "styles/{name} is not read");
            let text = read(&format!("styles/{name}"));
            (name, text)
        })
        .collect();
    assert!(sheets.iter().any(|(name, _)| name == "tokens.css"));
    sheets
}

/// The colours of the style sheets are all in `tokens.css`, for Light and for
/// Night, where their contrast is checked.
#[test]
fn colours_live_in_tokens() {
    let mut allowed = vec![
        // The page before the .wasm loads: there is no theme yet.
        ("base.css", "background", "#1d1a24"),
        // How much of the card's text a mask lets through. Any opaque colour
        // does the same, and none of it is seen.
        ("card.css", "-webkit-mask-image", "#000"),
        ("card.css", "mask-image", "#000"),
    ];
    let mut wrong = Vec::new();
    for (file, css) in sheets() {
        if file == "tokens.css" {
            continue;
        }
        for rule in rules(&css) {
            for (property, value) in &rule.declarations {
                for colour in colours(value) {
                    let one = (file.as_str(), property.as_str(), colour.as_str());
                    if let Some(at) = allowed.iter().position(|allowed| *allowed == one) {
                        // Each exception is for one place only.
                        allowed.swap_remove(at);
                    } else {
                        let selectors = &rule.selectors;
                        wrong.push(format!("{file}: {selectors:?} {property}: {value}"));
                    }
                }
            }
        }
    }
    assert!(wrong.is_empty(), "colours outside tokens.css: {wrong:#?}");
    assert!(allowed.is_empty(), "no longer needed: {allowed:?}");
}

/// Everything has square corners, or the pixel ones of `parts.css`.
#[test]
fn no_corner_is_round() {
    // Any way to write it: one corner, by its side or by the direction of the
    // text, or a browser's own name for it.
    let rounds = |property: &str| property.to_ascii_lowercase().ends_with("radius");
    for (property, expected) in [
        ("border-radius", true),
        ("Border-Top-Left-Radius", true),
        ("border-start-end-radius", true),
        ("-webkit-border-radius", true),
        ("border-image", false),
    ] {
        assert_eq!(rounds(property), expected, "{property}");
    }
    for (file, css) in sheets() {
        for rule in rules(&css) {
            for (property, value) in &rule.declarations {
                let selectors = &rule.selectors;
                assert!(
                    !rounds(property),
                    "{file}: {selectors:?} {property}: {value}"
                );
            }
        }
    }
}

#[test]
fn a_colour_is_seen_however_it_is_written() {
    for (value, expected) in [
        ("1px solid #FFF", vec!["#FFF"]),
        (
            "0 0 4px rgba(0,0,0,.4),0 0 #1d1a2480",
            vec!["rgba", "#1d1a2480"],
        ),
        ("OKLCH(50% 0.1 20)", vec!["OKLCH"]),
        ("linear-gradient(red,var(--bg,White))", vec!["red", "White"]),
        ("color-mix(in srgb,var(--text) 20%,tan)", vec!["tan"]),
        ("color-mix(in srgb,var(--red) 20%,transparent)", vec![]),
        ("var(--ide-white) currentColor none", vec![]),
        ("url(#clip-1)", vec![]),
        // Letters a colour has too, but five of them.
        ("url(#added) #fade", vec!["#fade"]),
        ("slide-red 2s infinite", vec![]),
    ] {
        assert_eq!(colours(value), expected, "{value}");
    }
}
