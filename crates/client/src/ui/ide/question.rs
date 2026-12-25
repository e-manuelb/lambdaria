//! What a question needs around its HTML (`judge.rs`), the same in a chapter
//! (`mod.rs`) and in a spaced review (`review.rs`): the master who asks,
//! marking an option, the keys, and the focus and the scroll when the server
//! moves the question on.

use lambdaria_shared::protocol::Look;
use leptos::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::{Element, HtmlElement, ScrollIntoViewOptions, ScrollLogicalPosition};

use super::judge::{self, QuizAction};
use super::wide;
use crate::i18n::Lang;
use crate::study::chapter::ChapterPlay;
use crate::ui::catalog::{Drawer, Portrait};

/// The master who asks: the portrait, the name, and the chips. Outside the
/// question's own HTML, so the portrait is drawn once.
#[component]
pub(crate) fn QuizHead(
    lang: Lang,
    look: Look,
    npc: String,
    draw: Drawer,
    play: RwSignal<Option<ChapterPlay>>,
    #[prop(optional)] review: bool,
) -> impl IntoView {
    let chips = move || {
        play.with(|p| {
            // Book ch. 13 (closures): `map` runs this only with a play.
            p.as_ref()
                .map(|p| judge::quiz_chips(lang, &p.quiz, review))
                .unwrap_or_default()
        })
    };
    view! {
        <div class="qz-by">
            <div class="qz-pic"><Portrait look=look zoom=2 draw=draw /></div>
            <div>
                <h3>{npc}</h3>
                <p class="chips" inner_html=chips></p>
            </div>
        </div>
    }
}

/// What the main button does now, as a value that changes only when the
/// button does. `marked` counts the marks: see [`mark`].
pub(crate) fn action_of(
    play: RwSignal<Option<ChapterPlay>>,
    marked: RwSignal<u32>,
) -> Memo<QuizAction> {
    Memo::new(move |_| {
        let _ = marked.get();
        play.with(|p| p.as_ref().map_or(QuizAction::Locked, judge::quiz_action))
    })
}

/// A radio button of the question changed: keeps the mark and tells
/// `marked`, for the main button. The question is not written again (the
/// browser moved the tick by itself), so the focus stays on the option.
pub(crate) fn mark(
    ev: &web_sys::Event,
    play: RwSignal<Option<ChapterPlay>>,
    marked: RwSignal<u32>,
) {
    let option = ev
        .target()
        .and_then(|target| target.dyn_into::<Element>().ok())
        .and_then(|input| input.get_attribute("data-opt"))
        .and_then(|option| option.parse().ok());
    let Some(option) = option else {
        return;
    };
    let mut changed = false;
    play.update_untracked(|p| changed = p.as_mut().is_some_and(|p| p.choose(option)));
    if changed {
        marked.update(|n| *n += 1);
    }
}

/// What a key pressed in a question does, besides what the browser does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Key {
    /// Nothing of the question's: it goes on to the game.
    Pass,
    /// The question's or its code's: the game must not see it.
    Keep,
    /// Enter on an option: "Answer".
    Answer,
    /// Enter held down: it must not press the next button too.
    Drop,
}

/// Where a key was pressed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum On {
    /// An option of a question.
    Option,
    /// The question's card, or its code block.
    Card,
    /// A button of the screen, or anything else.
    Other,
}

/// The arrows move between the options or scroll the code instead of
/// walking, and Enter does not open the chat. Tab, Escape and the letters
/// go on as anywhere else.
fn key(name: &str, held: bool, on: On) -> Key {
    // Book ch. 6 (`match` on a tuple, with guards): the first row that fits
    // decides, so the held Enter comes before the others.
    match (name, on) {
        ("Enter", _) if held => Key::Drop,
        ("Enter", On::Option) => Key::Answer,
        ("Enter" | "ArrowUp" | "ArrowDown" | "ArrowLeft" | "ArrowRight", On::Option | On::Card) => {
            Key::Keep
        }
        _ => Key::Pass,
    }
}

/// The keys of a question, for the dialog's `on:keydown`; the game listens
/// on the window. Returns whether to send the answer.
pub(crate) fn quiz_key(ev: &web_sys::KeyboardEvent) -> bool {
    let on = ev
        .target()
        .and_then(|target| target.dyn_into::<Element>().ok())
        .map_or(On::Other, |el| {
            let is = |selector: &str| el.matches(selector).unwrap_or(false);
            if is(".ui-opt > input") {
                On::Option
            } else if is(".snip, .qz") {
                On::Card
            } else {
                On::Other
            }
        });
    let key = key(&ev.key(), ev.repeat(), on);
    match key {
        Key::Pass => {}
        Key::Keep | Key::Answer => ev.stop_propagation(),
        Key::Drop => {
            ev.prevent_default();
            ev.stop_propagation();
        }
    }
    key == Key::Answer
}

/// Whether a click is the second of a double click. "Answer", "Answer again"
/// and "Next question" take turns in one place, so it would skip a result.
pub(crate) fn second_click(ev: &web_sys::MouseEvent) -> bool {
    ev.detail() > 1
}

fn find(selector: &str) -> Option<Element> {
    // Book ch. 9 (`Result` to `Option`): these selectors are written here, so
    // an error would only mean "not found".
    document().query_selector(selector).ok().flatten()
}

/// The main button of the layout shown now: the last of its bar.
fn main_button() -> Option<Element> {
    find(if wide() {
        ".ide-f > button:last-child:enabled"
    } else {
        ".ide-bar > button:last-child:enabled"
    })
}

/// Call before the HTML of a question, or of the buttons, is replaced: that
/// drops the focus and leaves the scroll anywhere. Once the new one is there:
///
/// - the focus goes back to the same option or to the main button, or to the
///   card when another question came;
/// - a new question starts at its top, and a new result is scrolled into
///   view.
pub(crate) fn keep_place() {
    let result = || find(".qz .res");
    let had_result = result().is_some();
    let focused = document()
        .active_element()
        .filter(|el| {
            el.matches(".qz, .qz *, .ide-f > button:last-child, .ide-bar > button:last-child")
                .unwrap_or(false)
        })
        .map(|el| el.get_attribute("data-opt"));
    if focused.is_none() && find(".qz").is_none() {
        return;
    }
    // Book ch. 13 (closures): `move` hands the closure what was noted, since
    // it runs after this function has returned.
    request_animation_frame(move || {
        let result = result();
        let card = find("#quiz-card");
        let asked_anew = had_result && result.is_none() && card.is_some();
        // The body has the focus when the element that had it is gone.
        let lost = document()
            .active_element()
            .is_none_or(|el| el.tag_name() == "BODY");
        if let Some(option) = focused.filter(|_| lost) {
            let same = option
                .filter(|_| !asked_anew)
                .and_then(|n| find(&format!(".qz [data-opt=\"{n}\"]:enabled")));
            let button = || (!asked_anew).then(main_button).flatten();
            let next = same.or_else(button).or(card);
            if let Some(el) = next.and_then(|el| el.dyn_into::<HtmlElement>().ok()) {
                let _ = el.focus();
            }
        }
        if asked_anew {
            if let Some(editor) = find(".ide .ed") {
                editor.set_scroll_top(0);
            }
        } else if let Some(result) = result.filter(|_| !had_result) {
            let nearest = ScrollIntoViewOptions::new();
            nearest.set_block(ScrollLogicalPosition::Nearest);
            result.scroll_into_view_with_scroll_into_view_options(&nearest);
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn question_keeps_only_its_own_keys() {
        let arrows = ["ArrowUp", "ArrowDown", "ArrowLeft", "ArrowRight"];
        for name in arrows {
            assert_eq!(key(name, false, On::Card), Key::Keep, "{name}");
            // Held, an arrow goes on scrolling the code.
            assert_eq!(key(name, true, On::Card), Key::Keep, "{name}");
            assert_eq!(key(name, false, On::Option), Key::Keep, "{name}");
            assert_eq!(key(name, false, On::Other), Key::Pass, "{name}");
        }
        assert_eq!(key("Enter", false, On::Card), Key::Keep);
        for name in ["Tab", "Escape", "1", "c", "w"] {
            for on in [On::Option, On::Card, On::Other] {
                assert_eq!(key(name, false, on), Key::Pass, "{name}");
            }
        }
    }

    #[test]
    fn enter_on_an_option_answers_once() {
        assert_eq!(key("Enter", false, On::Option), Key::Answer);
        // Held down, it would press "Answer again" or "Next question" as
        // soon as they take the place of "Answer".
        for on in [On::Option, On::Card, On::Other] {
            assert_eq!(key("Enter", true, on), Key::Drop);
        }
        assert_eq!(key("Enter", false, On::Other), Key::Pass, "a button");
    }
}
