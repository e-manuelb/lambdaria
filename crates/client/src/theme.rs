//! Light and Night, the two looks of the interface (M4.6 Task 3, ADR 051):
//! which one shows, and the player's choice, kept in this browser.
//!
//! The theme follows the sky by default. The scene says when it is night
//! (`Fade::is_night`); no hour is written here. The page gets
//! `data-theme="light"` or `"night"` on `<html>`, and `styles/tokens.css`
//! has the colours of each.

use leptos::prelude::{RwSignal, Set};

use crate::storage::{Browser, StorageError, Store};

/// Where the choice is kept in the browser's storage.
const KEY: &str = "lambdaria.theme.v1";

/// What the player chose.
// Book ch. 6 (enums): three choices but only two looks, so each has a type
// of its own and a `match` has to say what "automatic" means.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Choice {
    /// Light by day and Night by night, with the sky of the world.
    #[default]
    Auto,
    Light,
    Night,
}

impl Choice {
    /// Every choice, in the order they are offered.
    pub const ALL: [Choice; 3] = [Choice::Auto, Choice::Light, Choice::Night];

    /// The word kept in the storage. It never changes, or saved choices are
    /// lost.
    fn word(self) -> &'static str {
        match self {
            Choice::Auto => "auto",
            Choice::Light => "light",
            Choice::Night => "night",
        }
    }

    /// The choice a stored word stands for, if it is one of ours.
    fn from_word(word: &str) -> Option<Choice> {
        // Book ch. 13 (iterators): `find` compares with the words above, so
        // they are written once.
        Choice::ALL.into_iter().find(|choice| choice.word() == word)
    }
}

/// The look on the screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Theme {
    Light,
    Night,
}

impl Theme {
    /// The value of `data-theme` that `styles/tokens.css` answers to.
    fn name(self) -> &'static str {
        match self {
            Theme::Light => "light",
            Theme::Night => "night",
        }
    }
}

/// The look for `choice` while the sky is `is_night`.
pub fn theme_for(choice: Choice, is_night: bool) -> Theme {
    // Book ch. 6 (`match`): a fixed choice never looks at the sky.
    match choice {
        Choice::Light => Theme::Light,
        Choice::Night => Theme::Night,
        Choice::Auto if is_night => Theme::Night,
        Choice::Auto => Theme::Light,
    }
}

/// The choice kept in `store`. Storage that is blocked or fails, nothing
/// stored and a word this client does not know all mean automatic: the game
/// works the same, so there is nothing to tell the player.
// Book ch. 10 (generics): any `Store` will do, the browser's or the tests'.
fn read_choice<S: Store>(store: Result<S, StorageError>) -> Choice {
    // Book ch. 9 (falling back on a `Result`): `and_then` goes on only after
    // a success, and `unwrap_or_default` turns what is missing into `Auto`.
    store
        .and_then(|s| s.get(KEY))
        .ok()
        .flatten()
        .and_then(|word| Choice::from_word(&word))
        .unwrap_or_default()
}

/// Keeps `choice` in `store`, for the next visit.
fn save_choice(store: &mut impl Store, choice: Choice) -> Result<(), StorageError> {
    store.set(KEY, choice.word())
}

/// The player picked `picked`: it shows at once through `shown`, then goes to
/// `store`. An error says it will not last after this visit.
pub fn choose<S: Store>(
    shown: RwSignal<Choice>,
    picked: Choice,
    store: &mut Result<S, StorageError>,
) -> Result<(), StorageError> {
    shown.set(picked);
    // Book ch. 9 (`?`): storage that did not open ends here, with its error.
    // `as_mut` borrows what is inside the `Result` instead of moving it out.
    let store = store.as_mut().map_err(|error| *error)?;
    save_choice(store, picked)
}

/// The choice that counts for who is on the page. Only an account can change
/// it, so whoever has none (a guest, the entry screen) follows the sky and is
/// never left with the look of an account that signed out here.
pub fn choice_for(no_account: bool, saved: Choice) -> Choice {
    if no_account { Choice::Auto } else { saved }
}

/// The choice kept in this browser.
pub fn saved_choice() -> Choice {
    read_choice(Browser::open())
}

/// Puts `theme` on the page: `data-theme` on `<html>`.
pub fn show(theme: Theme) {
    let html = web_sys::window()
        .and_then(|w| w.document())
        .and_then(|d| d.document_element());
    if let Some(html) = html {
        // It fails only for an invalid attribute name, and this one is fixed.
        let _ = html.set_attribute("data-theme", theme.name());
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;
    use std::path::Path;

    use leptos::prelude::{GetUntracked, Owner};

    use super::*;
    use crate::render::life::top::Fade;
    use crate::storage::Memory;
    use crate::ui::icon::{CLASSES, Icon};

    #[test]
    fn auto_follows_the_sky() {
        assert_eq!(theme_for(Choice::Auto, false), Theme::Light);
        assert_eq!(theme_for(Choice::Auto, true), Theme::Night);
        // Through the scene's own rule, around both changes of the day.
        let at = |hour: f64| theme_for(Choice::Auto, Fade::at(hour).is_night());
        assert_eq!(at(18.0), Theme::Light);
        assert_eq!(at(18.98), Theme::Light);
        assert_eq!(at(19.0), Theme::Night);
        assert_eq!(at(20.0), Theme::Night);
        assert_eq!(at(0.0), Theme::Night);
        assert_eq!(at(5.98), Theme::Night);
        assert_eq!(at(6.02), Theme::Light);
    }

    #[test]
    fn fixed_choice_ignores_the_sky() {
        for is_night in [false, true] {
            assert_eq!(theme_for(Choice::Light, is_night), Theme::Light);
            assert_eq!(theme_for(Choice::Night, is_night), Theme::Night);
        }
    }

    #[test]
    fn saved_choice_comes_back() {
        for choice in [Choice::Auto, Choice::Light, Choice::Night] {
            let mut store = Memory::default();
            assert_eq!(save_choice(&mut store, choice), Ok(()));
            assert!(store.values.contains_key("lambdaria.theme.v1"));
            assert_eq!(read_choice(Ok(store)), choice);
        }
    }

    #[test]
    fn theme_choice_applies_and_is_saved() {
        let owner = Owner::new();
        owner.set();
        let shown = RwSignal::new(Choice::Auto);
        let mut store = Ok(Memory::default());
        for (picked, by_day) in [
            (Choice::Night, Theme::Night),
            (Choice::Light, Theme::Light),
            (Choice::Auto, Theme::Light),
        ] {
            assert_eq!(choose(shown, picked, &mut store), Ok(()));
            assert_eq!(theme_for(shown.get_untracked(), false), by_day);
            let kept = store.as_ref().map(|s: &Memory| s.values[KEY].clone());
            assert_eq!(kept.as_deref(), Ok(picked.word()));
        }
        // Nothing can be kept: it still shows, and the caller is told.
        for (mut broken, error) in [
            (Ok(Broken), StorageError::Write),
            (Err(StorageError::Unavailable), StorageError::Unavailable),
        ] {
            shown.set(Choice::Auto);
            assert_eq!(choose(shown, Choice::Night, &mut broken), Err(error));
            assert_eq!(shown.get_untracked(), Choice::Night);
        }
    }

    #[test]
    fn without_an_account_the_sky_decides() {
        for saved in Choice::ALL {
            assert_eq!(choice_for(true, saved), Choice::Auto);
            assert_eq!(choice_for(false, saved), saved);
        }
    }

    #[test]
    fn bad_stored_value_is_auto() {
        assert_eq!(read_choice(Ok(Memory::default())), Choice::Auto);
        for bad in ["", "dark", "Night", " night", "\"night\"", "1"] {
            let mut store = Memory::default();
            store.values.insert(KEY.to_string(), bad.to_string());
            assert_eq!(read_choice(Ok(store)), Choice::Auto, "{bad:?}");
        }
    }

    /// A store that opens but answers nothing.
    struct Broken;

    impl Store for Broken {
        fn get(&self, _: &str) -> Result<Option<String>, StorageError> {
            Err(StorageError::Read)
        }
        fn set(&mut self, _: &str, _: &str) -> Result<(), StorageError> {
            Err(StorageError::Write)
        }
        fn remove(&mut self, _: &str) -> Result<(), StorageError> {
            Err(StorageError::Write)
        }
    }

    #[test]
    fn blocked_storage_is_auto() {
        let blocked: Result<Memory, StorageError> = Err(StorageError::Unavailable);
        assert_eq!(read_choice(blocked), Choice::Auto);
        assert_eq!(read_choice(Ok(Broken)), Choice::Auto);
        // Saving tells the caller, who can say the choice will not last.
        assert_eq!(
            save_choice(&mut Broken, Choice::Night),
            Err(StorageError::Write)
        );
    }

    /// A file of this crate, read when the test runs.
    fn read(path: &str) -> String {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(path);
        std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
    }

    /// The tokens of one theme in `tokens.css`, name to value.
    fn tokens(css: &str, theme: Theme) -> BTreeMap<String, String> {
        let start = format!("[data-theme=\"{}\"] {{", theme.name());
        let (_, rest) = css.split_once(&start).expect("the theme's block");
        let (block, _) = rest.split_once('}').expect("the end of the block");
        // Comments go first: one may hold a `:` or a `;`.
        let mut plain = String::new();
        for (i, part) in block.split("/*").enumerate() {
            let code = match i {
                0 => part,
                _ => part.split_once("*/").expect("the end of the comment").1,
            };
            plain.push_str(code);
        }
        plain
            .split(';')
            .filter_map(|line| line.split_once(':'))
            .map(|(name, value)| (name.trim().to_string(), value.trim().to_string()))
            .collect()
    }

    /// The red, green and blue of a `#rrggbb` colour, 0 to 255 each.
    fn channels(color: &str) -> [f64; 3] {
        let hex = color.strip_prefix('#').filter(|h| h.len() == 6);
        let hex = hex.unwrap_or_else(|| panic!("{color} is not #rrggbb"));
        [0, 2, 4].map(|at| {
            let v = u8::from_str_radix(&hex[at..at + 2], 16).expect("a hex colour");
            f64::from(v)
        })
    }

    /// `share` (0 to 1) of `a` and the rest of `b`, as `color-mix` does.
    fn mix(a: &str, b: &str, share: f64) -> String {
        let (a, b) = (channels(a), channels(b));
        let [r, g, b] = [0, 1, 2].map(|i| (a[i] * share + b[i] * (1.0 - share)).round() as u8);
        format!("#{r:02x}{g:02x}{b:02x}")
    }

    /// How light a `#rrggbb` colour is, 0 to 1 (WCAG 2.1, relative
    /// luminance).
    fn luminance(color: &str) -> f64 {
        let [r, g, b] = channels(color).map(|v| {
            let v = v / 255.0;
            if v <= 0.04045 {
                v / 12.92
            } else {
                ((v + 0.055) / 1.055).powf(2.4)
            }
        });
        0.2126 * r + 0.7152 * g + 0.0722 * b
    }

    /// The WCAG contrast ratio, 1 to 21.
    fn contrast(a: &str, b: &str) -> f64 {
        let (a, b) = (luminance(a), luminance(b));
        (a.max(b) + 0.05) / (a.min(b) + 0.05)
    }

    /// Text and the backgrounds it is used on, from the approved table.
    const TEXT: &[(&str, &[&str])] = &[
        (
            "text",
            &[
                "bg",
                "bg-2",
                "bg-hover",
                "bg-code",
                "ok-bg",
                "danger-bg",
                "teal-bg",
            ],
        ),
        ("muted", &["bg", "bg-2", "bg-hover", "bg-code", "off-bg"]),
        ("title", &["bg", "bg-2"]),
        ("link", &["bg", "bg-2"]),
        ("on-pri", &["pri", "pri-hover", "pri-press"]),
        ("on-avatar", &["avatar"]),
        (
            "teal-text",
            &["teal-bg", "bg", "bg-2", "bg-hover", "ok-bg", "danger-bg"],
        ),
        ("ok", &["ok-bg", "bg"]),
        ("danger", &["danger-bg", "bg", "bg-2"]),
        ("warn", &["warn-bg", "bg"]),
        ("off-text", &["off-bg", "bg"]),
        ("name-1", &["bg"]),
        ("name-2", &["bg"]),
        ("name-3", &["bg"]),
        ("name-4", &["bg"]),
        ("syn-k", &["bg-code", "ed-hl"]),
        ("syn-ty", &["bg-code", "ed-hl"]),
        ("syn-s", &["bg-code", "ed-hl"]),
        ("syn-n", &["bg-code", "ed-hl"]),
        ("syn-f", &["bg-code", "ed-hl"]),
        ("syn-an", &["bg-code", "ed-hl"]),
        ("syn-c", &["bg-code", "ed-hl"]),
        ("syn-v", &["bg-code", "ed-hl"]),
        ("lv-i", &["bg-code", "ed-hl"]),
        ("lv-w", &["bg-code", "ed-hl"]),
        ("lv-e", &["bg-code", "ed-hl"]),
        ("ts", &["bg-code", "ed-hl"]),
    ];

    /// Outlines, the focus ring and state marks, which need less.
    const EDGES: &[(&str, &[&str])] = &[
        ("focus", &["bg", "bg-2"]),
        ("field-edge", &["bg", "bg-2", "bg-code", "bg-hover"]),
        ("edge", &["bg", "bg-2"]),
        ("edge-pri", &["bg", "bg-code"]),
        ("ok", &["bg"]),
        ("danger-edge", &["bg"]),
        ("bar-fill", &["bg-code", "bg-hover"]),
    ];

    #[test]
    fn token_pairs_meet_contrast() {
        let css = read("styles/tokens.css");
        // Book ch. 8 (vectors): every bad pair is collected, so one run
        // shows them all.
        let mut bad = Vec::new();
        for theme in [Theme::Light, Theme::Night] {
            let tokens = tokens(&css, theme);
            let color = |name: &str| {
                tokens
                    .get(&format!("--{name}"))
                    .unwrap_or_else(|| panic!("{theme:?} has no --{name}"))
            };
            for (pairs, least) in [(TEXT, 4.5), (EDGES, 3.0)] {
                for (front, backs) in pairs {
                    for back in *backs {
                        let ratio = contrast(color(front), color(back));
                        if ratio < least {
                            bad.push(format!("{theme:?} {front} on {back}: {ratio:.2} < {least}"));
                        }
                    }
                }
            }
        }
        assert!(bad.is_empty(), "{bad:#?}");
    }

    /// The contrast of `--bar-fill` only counts if the bar is painted with it.
    #[test]
    fn progress_bar_is_filled_with_its_own_token() {
        let parts = read("styles/parts.css");
        for part in ["-webkit-progress-value", "-moz-progress-bar"] {
            let (_, rule) = parts.split_once(part).expect("the rule of the filled part");
            let (rule, _) = rule.split_once('}').expect("the end of the rule");
            assert!(
                rule.contains("background: var(--bar-fill);"),
                "{part}: {rule}"
            );
        }
    }

    /// The "!" of the warning is painted on the icon's own fill, not on the
    /// screen, so it needs a colour that reads there in both themes.
    #[test]
    fn warning_mark_reads_on_its_fill() {
        let (css, parts) = (read("styles/tokens.css"), read("styles/parts.css"));
        // The class of the "!", taken from the drawing: fifth row, middle.
        let mark = Icon::Warn.rows()[4].chars().nth(5);
        let class = CLASSES.iter().find(|(c, _)| Some(*c) == mark);
        let (_, class) = class.expect("a painted cell");
        let rule = format!(".{class} {{\n  fill: ");
        let (_, rest) = parts.split_once(&rule).expect("the rule of the mark");
        let (paint, _) = rest.split_once(';').expect("the end of the rule");
        for theme in [Theme::Light, Theme::Night] {
            let tokens = tokens(&css, theme);
            // One token can name another: `var(--ico-line)` is `var(--text)`.
            let mut color = paint;
            while let Some(name) = color.strip_prefix("var(") {
                color = &tokens[name.trim_end_matches(')')];
            }
            let fill = &tokens["--ico-fill"];
            let ratio = contrast(color, fill);
            assert!(ratio >= 3.0, "{theme:?} {color} on {fill}: {ratio:.2}");
        }
    }

    /// The danger button's faces under the pointer and pressed are not tokens:
    /// `parts.css` mixes `--danger`, which is also the text, into `--bg`.
    #[test]
    fn danger_text_reads_on_its_mixed_faces() {
        let (css, parts) = (read("styles/tokens.css"), read("styles/parts.css"));
        let shares: Vec<f64> = parts
            .split("color-mix(in srgb, var(--danger) ")
            .skip(1)
            .filter_map(|rest| rest.split_once("%, var(--bg))"))
            .filter_map(|(share, _)| share.parse().ok())
            .collect();
        assert!(shares.len() >= 2, "{shares:?}");
        for theme in [Theme::Light, Theme::Night] {
            let tokens = tokens(&css, theme);
            let (danger, bg) = (&tokens["--danger"], &tokens["--bg"]);
            for share in &shares {
                let ratio = contrast(danger, &mix(danger, bg, share / 100.0));
                assert!(ratio >= 4.5, "{theme:?} {share}%: {ratio:.2}");
            }
        }
    }

    /// A colour in one theme only would be missing in the other.
    #[test]
    fn both_themes_have_the_same_tokens() {
        let css = read("styles/tokens.css");
        let names = |theme| tokens(&css, theme).into_keys().collect::<Vec<_>>();
        assert_eq!(names(Theme::Light), names(Theme::Night));
    }

    /// Each address in `fonts.css` is a file, and each font file is used
    /// (`tools/fonts/subset.sh` writes both; `--verify` looks inside them).
    #[test]
    fn font_addresses_match_the_files() {
        let css = read("styles/fonts.css");
        let mut named: Vec<&str> = css
            .split("url(\"")
            .skip(1)
            .filter_map(|rest| rest.split('"').next())
            .collect();
        named.sort_unstable();
        let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("fonts");
        let mut files: Vec<String> = std::fs::read_dir(folder)
            .expect("the fonts folder")
            .map(|entry| entry.expect("a file").file_name())
            .filter_map(|name| name.into_string().ok())
            .filter(|name| name.ends_with(".woff2"))
            .map(|name| format!("/fonts/{name}"))
            .collect();
        files.sort_unstable();
        assert_eq!(named, files);
        assert_eq!(files.len(), 3);
        // And the tokens ask for the families by those names.
        let tokens = read("styles/tokens.css");
        for family in ["Pixelify Sans", "Space Grotesk", "Lambdaria Mono"] {
            assert!(css.contains(&format!("font-family: \"{family}\";")));
            assert!(tokens.contains(&format!(": \"{family}\", ")));
        }
    }
}
