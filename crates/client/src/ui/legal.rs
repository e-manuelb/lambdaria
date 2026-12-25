//! The privacy policy and the terms of use (M2 Task 18): a page over the
//! game, in the UI language, opened by the `#privacy` and `#terms` links of
//! the entry screen, the first-login card and the profile. "Back"
//! returns to whatever was under it.
//!
//! The texts are the Markdown files in `docs/legal/`, compiled into the
//! client. A small parser turns the part of Markdown they use (`#` and `##`
//! headings, paragraphs, `-` lists, `**bold**` and links) into [`Block`]s,
//! which the view draws as elements, never as raw HTML.

use leptos::prelude::*;

use crate::i18n::{Lang, t, t_text};
use crate::ui::icon::Icon;
use crate::ui::parts::Button;

// `include_str!` (a standard macro) reads the file at compile time, from a
// path relative to this source file, so the four texts live in the `.wasm`
// and the page needs no download. A missing file fails the build.
const PRIVACY_PT: &str = include_str!("../../../../docs/legal/privacy.pt.md");
const PRIVACY_EN: &str = include_str!("../../../../docs/legal/privacy.en.md");
const TERMS_PT: &str = include_str!("../../../../docs/legal/terms.pt.md");
const TERMS_EN: &str = include_str!("../../../../docs/legal/terms.en.md");

/// One of the two legal pages.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Doc {
    Privacy,
    Terms,
}

impl Doc {
    #[cfg(test)]
    pub const ALL: [Doc; 2] = [Doc::Privacy, Doc::Terms];

    /// The page a URL fragment asks for: `#privacy` or `#terms`.
    pub fn from_hash(hash: &str) -> Option<Doc> {
        match hash.trim_start_matches('#') {
            "privacy" => Some(Doc::Privacy),
            "terms" => Some(Doc::Terms),
            _ => None,
        }
    }

    /// The day this page last changed. The texts carry no date of their
    /// own, so each page keeps its date here.
    pub fn updated(self) -> (u16, u8, u8) {
        match self {
            Doc::Privacy => PRIVACY_UPDATED,
            Doc::Terms => TERMS_UPDATED,
        }
    }

    /// The Markdown of this page in `lang`.
    pub fn source(self, lang: Lang) -> &'static str {
        // Book ch. 6 (match on a tuple): both values are matched at once,
        // and the compiler checks that all four pairs are covered.
        match (self, lang) {
            (Doc::Privacy, Lang::Pt) => PRIVACY_PT,
            (Doc::Privacy, Lang::En) => PRIVACY_EN,
            (Doc::Terms, Lang::Pt) => TERMS_PT,
            (Doc::Terms, Lang::En) => TERMS_EN,
        }
    }
}

/// A run of text inside a heading, paragraph or list item.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Span {
    Text(String),
    Bold(String),
    Link { text: String, href: String },
}

/// A block of a page.
// Book ch. 6 (enums with data): each kind of block carries what it needs;
// a list is a `Vec` of items, each item its own spans.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Block {
    Heading { level: u8, spans: Vec<Span> },
    Paragraph(Vec<Span>),
    List(Vec<Vec<Span>>),
}

/// Parses the Markdown subset the pages use into blocks.
///
/// Lines next to each other make one paragraph; a blank line ends it. A
/// line starting with `- ` is a list item, and an indented line right
/// after it continues that item. A line of 1 to 6 `#` and a space is a
/// heading.
pub fn parse(source: &str) -> Vec<Block> {
    let mut blocks = Vec::new();
    // The paragraph and the list being read, until something ends them.
    let mut lines: Vec<&str> = Vec::new();
    let mut items: Vec<String> = Vec::new();
    for line in source.lines() {
        if let Some((level, text)) = heading(line) {
            end_paragraph(&mut lines, &mut blocks);
            end_list(&mut items, &mut blocks);
            blocks.push(Block::Heading {
                level,
                spans: inline(text),
            });
        } else if let Some(item) = line.strip_prefix("- ") {
            end_paragraph(&mut lines, &mut blocks);
            items.push(item.trim().to_string());
        } else if line.trim().is_empty() {
            end_paragraph(&mut lines, &mut blocks);
            end_list(&mut items, &mut blocks);
        } else if line.starts_with(' ')
            && let Some(last) = items.last_mut()
        {
            // An indented line goes on with the list item above it.
            last.push(' ');
            last.push_str(line.trim());
        } else {
            end_list(&mut items, &mut blocks);
            lines.push(line.trim());
        }
    }
    end_paragraph(&mut lines, &mut blocks);
    end_list(&mut items, &mut blocks);
    blocks
}

/// `Some((level, text))` for a heading line such as `## 1. Who`.
fn heading(line: &str) -> Option<(u8, &str)> {
    // Book ch. 13 (iterators): `take_while` stops at the first character
    // that is not a `#`; `count` says how many came before it.
    let hashes = line.chars().take_while(|&c| c == '#').count();
    if !(1..=6).contains(&hashes) {
        return None;
    }
    let text = line[hashes..].strip_prefix(' ')?;
    // `hashes` is at most 6, so it always fits in a `u8`.
    Some((hashes as u8, text.trim()))
}

/// Turns the lines read so far into a paragraph, if there are any.
// Book ch. 4 (borrowing): the function borrows both vectors mutably for
// the length of the call; `clear` empties `lines` in place, so `parse`
// reuses it for the next paragraph.
fn end_paragraph(lines: &mut Vec<&str>, blocks: &mut Vec<Block>) {
    if !lines.is_empty() {
        blocks.push(Block::Paragraph(inline(&lines.join(" "))));
        lines.clear();
    }
}

/// Turns the items read so far into a list, if there are any.
fn end_list(items: &mut Vec<String>, blocks: &mut Vec<Block>) {
    if !items.is_empty() {
        // Book ch. 13 (iterators and closures): `map` parses each item's
        // text; `collect` gathers the results into a new `Vec`.
        let list = items.drain(..).map(|item| inline(&item)).collect();
        blocks.push(Block::List(list));
    }
}

/// Splits a line of text into plain, bold and link spans. A `**` or `[`
/// with no partner is kept as text.
pub fn inline(text: &str) -> Vec<Span> {
    let mut spans = Vec::new();
    let mut rest = text;
    while !rest.is_empty() {
        // The next marker: whichever of `**` and `[` comes first.
        let next = [rest.find("**"), rest.find('[')]
            .into_iter()
            .flatten()
            .min();
        let Some(at) = next else {
            push_text(&mut spans, rest);
            break;
        };
        // Book ch. 8 (strings): `find` gives a byte index, and slicing a
        // `str` must land on a character boundary. The markers are ASCII,
        // one byte each, so `at` and `at + 2` always do.
        push_text(&mut spans, &rest[..at]);
        let marked = &rest[at..];
        // Book ch. 6 (`if let` chains): each branch runs only when every
        // pattern in it matches, here a closing marker found after the
        // opening one.
        if let Some(after) = marked.strip_prefix("**")
            && let Some((inner, tail)) = after.split_once("**")
        {
            spans.push(Span::Bold(inner.to_string()));
            rest = tail;
        } else if let Some(after) = marked.strip_prefix('[')
            && let Some((label, tail)) = after.split_once("](")
            && let Some((href, tail)) = tail.split_once(')')
        {
            spans.push(Span::Link {
                text: label.to_string(),
                href: href.to_string(),
            });
            rest = tail;
        } else {
            // No partner: the marker is plain text.
            let len = if marked.starts_with("**") { 2 } else { 1 };
            push_text(&mut spans, &marked[..len]);
            rest = &marked[len..];
        }
    }
    spans
}

/// Adds `text` to the spans, joined to the text before it, if any.
fn push_text(spans: &mut Vec<Span>, text: &str) {
    if text.is_empty() {
        return;
    }
    match spans.last_mut() {
        Some(Span::Text(last)) => last.push_str(text),
        _ => spans.push(Span::Text(text.to_string())),
    }
}

/// A word of the texts that stays on one line: a browser may break a line
/// after its hyphen, and "e-" alone at the end of one reads badly.
const WHOLE_WORD: &str = "e-mail";

/// Cuts `text` before and after each [`WHOLE_WORD`], in small or capital
/// letters; `true` marks the word. The pieces together are `text`, unchanged.
// Book ch. 4 (slices): each piece is a view into `text`, not a copy.
fn cut_words(text: &str) -> Vec<(&str, bool)> {
    // Only ASCII letters change, one byte for one byte, so a place in `lower`
    // is the same place in `text`.
    let lower = text.to_ascii_lowercase();
    let mut pieces = Vec::new();
    let mut done = 0;
    for (start, word) in lower.match_indices(WHOLE_WORD) {
        let end = start + word.len();
        pieces.push((&text[done..start], false));
        pieces.push((&text[start..end], true));
        done = end;
    }
    pieces.push((&text[done..], false));
    pieces.retain(|(piece, _)| !piece.is_empty());
    pieces
}

/// Draws a text with its whole words kept together (`styles/legal.css`).
fn words_view(text: &str) -> impl IntoView + use<> {
    cut_words(text)
        .into_iter()
        .map(|(piece, whole)| {
            let piece = piece.to_string();
            if whole {
                view! { <span class="legal-word">{piece}</span> }.into_any()
            } else {
                piece.into_any()
            }
        })
        .collect_view()
}

/// Draws spans as text, `<strong>` and links. Only web links are links;
/// anything else shows as its text.
fn spans_view(spans: Vec<Span>) -> impl IntoView {
    spans
        .into_iter()
        .map(|span| match span {
            Span::Text(text) => words_view(&text).into_any(),
            Span::Bold(text) => view! { <strong>{words_view(&text)}</strong> }.into_any(),
            Span::Link { text, href } if href.starts_with("https://") => view! {
                <a href=href target="_blank" rel="noopener noreferrer">{words_view(&text)}</a>
            }
            .into_any(),
            Span::Link { text, .. } => words_view(&text).into_any(),
        })
        .collect_view()
}

/// A page cut into the parts that are laid out apart: the title, and the
/// rest.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Page {
    pub title: Vec<Span>,
    pub body: Vec<Block>,
}

/// Takes the first heading out of `blocks` as the title; the rest is the
/// body.
pub fn split_page(blocks: Vec<Block>) -> Page {
    let mut page = Page {
        title: Vec::new(),
        body: Vec::new(),
    };
    // Book ch. 13 (iterators): `into_iter` hands each block over by value,
    // so it moves into its part without a copy.
    for block in blocks {
        match block {
            Block::Heading { spans, .. } if page.title.is_empty() => page.title = spans,
            other => page.body.push(other),
        }
    }
    page
}

/// The day the terms last changed, as (year, month, day). A new day here
/// goes with a new `TERMS_VERSION` in `crates/shared` (ADR 049).
pub const TERMS_UPDATED: (u16, u8, u8) = (2026, 12, 22);

/// The day the privacy policy last changed.
pub const PRIVACY_UPDATED: (u16, u8, u8) = (2026, 12, 23);

/// A date in `lang`'s words: "4 de dezembro de 2026", "December 4, 2026".
pub fn date_text(lang: Lang, (year, month, day): (u16, u8, u8)) -> String {
    let month = t(lang, &format!("month-{month}"));
    t_text(
        lang,
        "legal-date",
        &[
            ("day", &day.to_string()),
            ("month", &month),
            ("year", &year.to_string()),
        ],
    )
}

/// Draws the blocks of a page's body.
fn blocks_view(blocks: Vec<Block>) -> impl IntoView {
    blocks
        .into_iter()
        .map(|block| match block {
            Block::Heading {
                level: 1 | 2,
                spans,
            } => view! { <h2>{spans_view(spans)}</h2> }.into_any(),
            Block::Heading { spans, .. } => view! { <h3>{spans_view(spans)}</h3> }.into_any(),
            Block::Paragraph(spans) => view! { <p>{spans_view(spans)}</p> }.into_any(),
            Block::List(items) => view! {
                <ul>
                    {items
                        .into_iter()
                        .map(|item| view! { <li>{spans_view(item)}</li> })
                        .collect_view()}
                </ul>
            }
            .into_any(),
        })
        .collect_view()
}

/// The page in `lang`: "Back to the game", the title, the date and the
/// text.
fn page_view(lang: Lang, doc: Doc, on_close: Callback<()>) -> impl IntoView {
    // Book ch. 5 (destructuring a struct): both fields move out into
    // variables of the same names.
    let Page { title, body } = split_page(parse(doc.source(lang)));
    view! {
        // Its own <main>, inside the page's: what styles/base.css gives the
        // page's does not reach this one.
        <main class="ui-panel legal-page">
            <Button label=Signal::derive(move || t(lang, "legal-back")) icon=Icon::Back
                on_press=on_close />
            <h1 id="legal-title">{spans_view(title)}</h1>
            <p class="legal-date">
                {t_text(lang, "legal-updated", &[("date", &date_text(lang, doc.updated()))])}
            </p>
            {blocks_view(body)}
        </main>
    }
}

/// The page `doc` over everything else, in the UI language: one panel with
/// the way back, the title, the date and the text. `on_close` runs on "Back
/// to the game".
#[component]
pub fn LegalPage(lang: RwSignal<Lang>, doc: Doc, on_close: Callback<()>) -> impl IntoView {
    // Every page opens at its top. Leptos may reuse the page's element when
    // one page follows another (Privacy, Back, Terms), and the browser
    // would keep the old scroll; so each time this runs (a page opens, or
    // the language changes) the page goes back to the top once drawn.
    // Book ch. 13 (closures): the effect reruns when a signal it read
    // (`lang`) changes.
    Effect::new(move |_| {
        lang.track();
        request_animation_frame(|| {
            if let Ok(Some(el)) = document().query_selector(".legal") {
                el.set_scroll_top(0);
            }
        });
    });
    view! {
        <div class="legal" role="dialog" aria-modal="true" aria-labelledby="legal-title">
            // The page follows the language choice at once.
            {move || page_view(lang.get(), doc, on_close)}
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::css;
    use lambdaria_shared::account::TERMS_VERSION;

    const CONTACT: &str = "privacy@lambdaria.dev";

    fn text(s: &str) -> Span {
        Span::Text(s.to_string())
    }

    fn bold(s: &str) -> Span {
        Span::Bold(s.to_string())
    }

    /// The level and number of each heading: `(2, "3")` for `## 3. ...`.
    fn outline(source: &str) -> Vec<(u8, Option<String>)> {
        parse(source)
            .into_iter()
            .filter_map(|block| match block {
                Block::Heading { level, spans } => {
                    let words: String = spans
                        .iter()
                        .map(|s| match s {
                            Span::Text(t) | Span::Bold(t) => t.as_str(),
                            Span::Link { text, .. } => text.as_str(),
                        })
                        .collect();
                    let number = words
                        .split_once(". ")
                        .map(|(n, _)| n.to_string())
                        .filter(|n| n.chars().all(|c| c.is_ascii_digit()));
                    Some((level, number))
                }
                _ => None,
            })
            .collect()
    }

    #[test]
    fn legal_pages_exist_in_pt_and_en() {
        for doc in Doc::ALL {
            for lang in [Lang::Pt, Lang::En] {
                let source = doc.source(lang);
                // The title comes first: no notice above it.
                assert!(source.starts_with("# "), "{doc:?} {lang:?}");
                // No draft notice and no blank left to fill, in any language.
                let lower = source.to_lowercase();
                for word in [
                    "draft",
                    "rascunho",
                    "lawyer",
                    "advogado",
                    "to be filled by the owner",
                    "a preencher pelo dono",
                ] {
                    assert!(!lower.contains(word), "{doc:?} {lang:?}: {word}");
                }
                // The contact, and no other e-mail address.
                assert!(source.contains(CONTACT), "{doc:?} {lang:?}");
                assert_eq!(
                    source.matches('@').count(),
                    source.matches(CONTACT).count(),
                    "{doc:?} {lang:?}"
                );
                assert!(!parse(source).is_empty(), "{doc:?} {lang:?} parses");
            }
        }
        assert_ne!(Doc::Privacy.source(Lang::Pt), Doc::Privacy.source(Lang::En));
    }

    /// How many items each list of a page has, in order.
    fn list_sizes(source: &str) -> Vec<usize> {
        parse(source)
            .into_iter()
            .filter_map(|block| match block {
                Block::List(items) => Some(items.len()),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn legal_pages_have_same_headings_in_both_languages() {
        for doc in Doc::ALL {
            let pt = outline(doc.source(Lang::Pt));
            let en = outline(doc.source(Lang::En));
            assert_eq!(pt, en, "{doc:?}");
            // One title, then any sections numbered 1, 2, 3...
            assert_eq!(pt[0], (1, None), "{doc:?}");
            for (n, heading) in pt[1..].iter().enumerate() {
                assert_eq!(heading, &(2, Some((n + 1).to_string())), "{doc:?}");
            }
            // Line for line: a list item in one language has its pair.
            assert_eq!(
                list_sizes(doc.source(Lang::Pt)),
                list_sizes(doc.source(Lang::En)),
                "{doc:?}"
            );
        }
    }

    /// Nothing the pages use falls outside the subset: no `**`, `#` or
    /// link syntax left over as text.
    #[test]
    fn legal_pages_use_only_the_supported_markdown() {
        for doc in Doc::ALL {
            for lang in [Lang::Pt, Lang::En] {
                let blocks = parse(doc.source(lang));
                let spans = blocks.iter().flat_map(|block| match block {
                    Block::Heading { spans, .. } | Block::Paragraph(spans) => spans.clone(),
                    Block::List(items) => items.concat(),
                });
                for span in spans {
                    if let Span::Text(t) = span {
                        for marker in ["**", "](", "# ", "__", "`"] {
                            assert!(!t.contains(marker), "{doc:?} {lang:?}: {t:?}");
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn page_splits_into_title_and_body() {
        let page = split_page(parse("# Title\n\nText\n\n## 1. Part"));
        assert_eq!(page.title, vec![text("Title")]);
        assert_eq!(page.body.len(), 2);
        for doc in Doc::ALL {
            for lang in [Lang::Pt, Lang::En] {
                let page = split_page(parse(doc.source(lang)));
                assert!(!page.title.is_empty(), "{doc:?} {lang:?}");
                assert!(!page.body.is_empty(), "{doc:?} {lang:?}");
            }
        }
    }

    #[test]
    fn each_page_has_its_own_date() {
        assert_eq!(Doc::Privacy.updated(), (2026, 12, 23));
        assert_eq!(Doc::Terms.updated(), (2026, 12, 22));
        assert_eq!(
            date_text(Lang::En, Doc::Privacy.updated()),
            "December 23, 2026"
        );
    }

    /// ADR 049: a changed text of the terms raises `TERMS_VERSION`, which
    /// is the day of the change.
    #[test]
    fn terms_version_is_the_date_of_the_terms() {
        let (year, month, day) = Doc::Terms.updated();
        assert_eq!(TERMS_VERSION, format!("{year}-{month:02}-{day:02}"));
    }

    #[test]
    fn update_date_per_language() {
        let date = Doc::Terms.updated();
        assert_eq!(date_text(Lang::Pt, date), "22 de dezembro de 2026");
        assert_eq!(date_text(Lang::En, date), "December 22, 2026");
        assert_eq!(
            t_text(
                Lang::Pt,
                "legal-updated",
                &[("date", &date_text(Lang::Pt, date))]
            ),
            "Última atualização: 22 de dezembro de 2026"
        );
        assert_eq!(t(Lang::Pt, "legal-back"), "Voltar ao jogo");
    }

    #[test]
    fn page_from_hash() {
        assert_eq!(Doc::from_hash("#privacy"), Some(Doc::Privacy));
        assert_eq!(Doc::from_hash("#terms"), Some(Doc::Terms));
        assert_eq!(Doc::from_hash(""), None);
        assert_eq!(Doc::from_hash("#other"), None);
    }

    #[test]
    fn parses_headings_paragraphs_and_lists() {
        let source =
            "Draft\nsecond line\n\n# Title\n\nOne\ntwo.\n\n## 1. Part\n\n- a\n- b\n  more\n\nEnd";
        assert_eq!(
            parse(source),
            vec![
                Block::Paragraph(vec![text("Draft second line")]),
                Block::Heading {
                    level: 1,
                    spans: vec![text("Title")]
                },
                Block::Paragraph(vec![text("One two.")]),
                Block::Heading {
                    level: 2,
                    spans: vec![text("1. Part")]
                },
                Block::List(vec![vec![text("a")], vec![text("b more")]]),
                Block::Paragraph(vec![text("End")]),
            ]
        );
    }

    #[test]
    fn a_list_right_after_a_paragraph_ends_it() {
        assert_eq!(
            parse("Intro:\n- one\nAfter"),
            vec![
                Block::Paragraph(vec![text("Intro:")]),
                Block::List(vec![vec![text("one")]]),
                Block::Paragraph(vec![text("After")]),
            ]
        );
        // `#x` with no space is not a heading.
        assert_eq!(parse("#x"), vec![Block::Paragraph(vec![text("#x")])]);
    }

    #[test]
    fn a_whole_word_is_cut_out_and_nothing_is_lost() {
        assert_eq!(
            cut_words("Your e-mail, not e-mails."),
            vec![
                ("Your ", false),
                ("e-mail", true),
                (", not ", false),
                ("e-mail", true),
                ("s.", false),
            ]
        );
        // The case stays, and letters of more than one byte do not move it.
        assert_eq!(
            cut_words("ção E-mail"),
            vec![("ção ", false), ("E-mail", true)]
        );
        assert_eq!(cut_words("none"), vec![("none", false)]);
        assert!(cut_words("").is_empty());
    }

    /// Every "e-mail" the pages say is kept together, and the pieces still
    /// give the text of the file, letter by letter.
    #[test]
    fn legal_pages_keep_their_words_and_the_whole_ones() {
        let mut kept = 0;
        for doc in Doc::ALL {
            for lang in [Lang::Pt, Lang::En] {
                let source = doc.source(lang);
                let pieces = cut_words(source);
                let joined: String = pieces.iter().map(|(piece, _)| *piece).collect();
                assert_eq!(joined, source, "{doc:?} {lang:?}");
                let whole = pieces.iter().filter(|(_, whole)| *whole).count();
                let said = source.to_lowercase().matches(WHOLE_WORD).count();
                assert_eq!(whole, said, "{doc:?} {lang:?}");
                kept += whole;
            }
        }
        assert!(kept > 0, "no page says {WHOLE_WORD:?} any more");
    }

    /// In a text, in bold and in a link; and the class does what it says.
    #[test]
    fn whole_words_are_drawn_on_one_line() {
        let source = "an e-mail, **the e-mail**, [this e-mail](https://example.test/x)";
        let html = spans_view(inline(source)).to_html();
        let whole = "<span class=\"legal-word\">e-mail";
        assert_eq!(html.matches(whole).count(), 3, "{html}");
        let css = css::rules(&css::read("styles/legal.css"));
        assert_eq!(
            css::value(&css, "", ".legal-word", "white-space"),
            Some("nowrap")
        );
    }

    #[test]
    fn inline_bold_and_links() {
        assert_eq!(inline("a **b** c"), vec![text("a "), bold("b"), text(" c")]);
        assert_eq!(inline("**all**"), vec![bold("all")]);
        assert_eq!(
            inline("see [the code](https://example.test/x) now"),
            vec![
                text("see "),
                Span::Link {
                    text: "the code".to_string(),
                    href: "https://example.test/x".to_string()
                },
                text(" now"),
            ]
        );
        // Markers with no partner stay as text.
        assert_eq!(inline("a ** b"), vec![text("a ** b")]);
        assert_eq!(inline("[not a link"), vec![text("[not a link")]);
        assert_eq!(inline("[x] (y)"), vec![text("[x] (y)")]);
        assert_eq!(inline(""), Vec::<Span>::new());
    }
}
