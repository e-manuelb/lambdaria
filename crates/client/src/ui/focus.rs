//! The keyboard and an open window: Tab goes round in it, and no key reaches
//! the page behind.

use leptos::ev;
use leptos::html::Div;
use leptos::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::{Element, HtmlElement, Node};

/// Whether `el` has the focus and the browser shows it, as it does for
/// someone on the keyboard.
pub fn shows_focus(el: &Element) -> bool {
    el.matches(":focus-visible").unwrap_or(false)
}

/// Whether nothing on the page has the focus. The browser gives it to the
/// body when the focused button is hidden or goes away.
pub fn focus_is_lost() -> bool {
    document()
        .active_element()
        .is_none_or(|focused| focused.tag_name() == "BODY")
}

/// Puts the focus in `window` as it opens, and again when the button that had
/// it goes away after a change of what `watch` reads (new progress, an answer
/// of the server).
pub(super) fn keep_focus(window: NodeRef<Div>, watch: impl Fn() + 'static) {
    // Book ch. 13 (closures): the effect gets what its last run returned,
    // `None` the first time.
    Effect::new(move |opened: Option<bool>| {
        watch();
        let Some(window) = window.get() else {
            return false;
        };
        let focus = move || {
            let _ = window.focus();
        };
        take_focus(
            opened != Some(true),
            focus_is_lost,
            focus,
            request_animation_frame,
        );
        true
    });
}

/// The rule of `keep_focus`: `focus` runs as the window opens (`opening`), and
/// when the focus `is_lost`, now or once the page has been drawn.
// Book ch. 13 (closures): what only a browser can do comes in as closures, so
// a test can pass its own.
fn take_focus(
    opening: bool,
    is_lost: impl Fn() -> bool + 'static,
    focus: impl Fn() + 'static,
    next_frame: impl FnOnce(Box<dyn FnOnce()>),
) {
    if opening || is_lost() {
        focus();
        return;
    }
    // The same change may take the button away only after this, so look again
    // on the next frame.
    // Book ch. 13 (`move`): the closure runs later, so it owns what it uses.
    next_frame(Box::new(move || {
        if is_lost() {
            focus();
        }
    }));
}

/// A key pressed in the open `window`. The game listens to the keys on the
/// page, and the character must not walk behind a window, so they stop here.
/// Esc goes on: the app closes the window with it. Tab goes round inside.
pub(super) fn window_keys(window: NodeRef<Div>, e: &ev::KeyboardEvent) {
    if e.key() != "Escape" {
        e.stop_propagation();
    }
    if e.key() == "Tab"
        && let Some(window) = window.get_untracked()
        && wrap_focus(&window, e.shift_key())
    {
        e.prevent_default();
    }
}

/// While `dialog` is on the page, brings the keyboard back into it. The focus
/// can leave an open window, with a click on a notice above its veil or when
/// the focused button goes away. Then the next Tab returns to a stop of the
/// window, and Enter and Space return to the window instead of pressing what
/// is behind it. A window opened over this one keeps its own keys. Call it in
/// the component of the window: it ends with it.
pub(super) fn hold_focus(dialog: NodeRef<Div>) {
    let on_key = window_event_listener(ev::keydown, move |e| {
        // `try_`: the dialog may be going away.
        let Some(dialog) = dialog.try_get_untracked().flatten() else {
            return;
        };
        let from = e.target().and_then(|t| t.dyn_into::<Node>().ok());
        if dialog.contains(from.as_ref()) || !moves_or_presses(&e.key()) {
            return;
        }
        let from = from.as_ref().and_then(|node| node.dyn_ref::<Element>());
        if from.is_some_and(in_a_window) {
            return;
        }
        if e.key() != "Tab" || !wrap_focus(&dialog, e.shift_key()) {
            let _ = dialog.focus();
        }
        e.prevent_default();
    });
    on_cleanup(move || on_key.remove());
}

/// Whether `el` is in an open window, or is one.
pub(super) fn in_a_window(el: &Element) -> bool {
    matches!(el.closest("[aria-modal='true']"), Ok(Some(_)))
}

/// Whether `key` moves the focus or presses the focused button. The other
/// keys belong to the game, which has its own rule (`keys_taken` in app.rs).
fn moves_or_presses(key: &str) -> bool {
    matches!(key, "Tab" | "Enter" | " ")
}

/// What Tab can stop at. The browser skips a button or a field that is off,
/// so an off "Send" at the end is not the last stop.
const STOPS: &str = "button:not(:disabled), a[href], input:not(:disabled), \
    textarea:not(:disabled), select:not(:disabled), [tabindex='0']";

/// Tab at an end of the window, or outside it: moves the focus to the stop
/// where it goes on and says so. Anywhere else the browser moves it, in the
/// order of the page.
pub(super) fn wrap_focus(window: &HtmlElement, back: bool) -> bool {
    let Ok(found) = window.query_selector_all(STOPS) else {
        return false;
    };
    // What Tab stops at: not a disabled button, nor the closed tabs
    // (`tabindex="-1"`), nor what is hidden, such as the closed list of
    // islands on a phone.
    let mut stops: Vec<HtmlElement> = (0..found.length())
        .filter_map(|n| found.item(n)?.dyn_into().ok())
        .filter(|stop: &HtmlElement| stop.tab_index() >= 0 && stop.offset_parent().is_some())
        .collect();
    let focused = document().active_element();
    let is_focused = |place: &HtmlElement| focused.as_ref() == Some(place.as_ref());
    one_stop_per_group(&mut stops, radio_group, |stop| {
        let chosen = stop.matches(":checked").unwrap_or(false);
        (is_focused(stop), chosen)
    });
    let at = if is_focused(window) {
        Place::Window
    } else {
        match stops.iter().position(is_focused) {
            Some(n) => Place::Stop(n),
            // In the window, on something Tab does not stop at.
            None if window.contains(focused.as_deref()) => return false,
            None => Place::Outside,
        }
    };
    let Some(stop) = wrap_tab(at, stops.len(), back).and_then(|n| stops.get(n)) else {
        return false;
    };
    stop.focus().is_ok()
}

/// The name of the group of a radio button; `None` for any other stop.
fn radio_group(stop: &HtmlElement) -> Option<String> {
    let radio = stop.matches("[type='radio']").unwrap_or(false);
    radio.then(|| stop.get_attribute("name")).flatten()
}

/// The browser's Tab stops once at a whole group of radio buttons, and the
/// arrows move inside it. So only one of each group stays: the one with the
/// highest `rank`, or the first of equals.
fn one_stop_per_group<T>(
    stops: &mut Vec<T>,
    group: impl Fn(&T) -> Option<String>,
    rank: impl Fn(&T) -> (bool, bool),
) {
    // Book ch. 8 (vectors): `dedup_by` lends the next item and the last one
    // kept, both to change, and drops the next one on `true`.
    stops.dedup_by(|next, kept| {
        let same = group(next).is_some_and(|name| group(kept) == Some(name));
        // Tuples compare in order: the focus counts first, then
        // the chosen answer.
        if same && rank(next) > rank(kept) {
            std::mem::swap(next, kept);
        }
        same
    });
}

/// Where the focus is as Tab is pressed.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Place {
    /// The window itself, which has the focus as it opens: before the first
    /// stop.
    Window,
    Stop(usize),
    /// On the page around the window.
    Outside,
}

/// The stop Tab must go to by hand, of `count`, or `None` while the
/// browser's own next one is still in the window. `back` is Shift+Tab.
fn wrap_tab(at: Place, count: usize, back: bool) -> Option<usize> {
    // Book ch. 9 (`?` on an `Option`): with no stops, `count - 1` would
    // overflow; `checked_sub` gives `None`, which `?` returns at once.
    let last = count.checked_sub(1)?;
    match (at, back) {
        (Place::Window | Place::Outside | Place::Stop(0), true) => Some(last),
        (Place::Outside, false) => Some(0),
        (Place::Stop(n), false) if n == last => Some(0),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;
    use std::rc::Rc;

    use super::*;
    use crate::css;

    /// How many times the window took the focus: at once, and after the next
    /// frame. `lost_now` and `lost_later` say whether nothing had it then.
    fn taken(opening: bool, lost_now: bool, lost_later: bool) -> (u32, u32) {
        // Book ch. 15 (`Rc` and interior mutability): the closures and the
        // test share both values.
        let (lost, times) = (Rc::new(Cell::new(lost_now)), Rc::new(Cell::new(0)));
        let frame = Rc::new(Cell::new(None));
        take_focus(
            opening,
            {
                let lost = lost.clone();
                move || lost.get()
            },
            {
                let times = times.clone();
                move || times.set(times.get() + 1)
            },
            {
                let frame = frame.clone();
                move |look| frame.set(Some(look))
            },
        );
        let at_once = times.get();
        lost.set(lost_later);
        if let Some(look) = frame.take() {
            look();
        }
        (at_once, times.get())
    }

    #[test]
    fn a_window_takes_the_focus_as_it_opens_and_when_it_is_lost() {
        assert_eq!(taken(true, false, false), (1, 1));
        assert_eq!(taken(false, true, false), (1, 1));
        // The button goes away only after the change that took it.
        assert_eq!(taken(false, false, true), (0, 1));
        // The player is on something: it stays there.
        assert_eq!(taken(false, false, false), (0, 0));
    }

    #[test]
    fn the_second_look_is_on_the_next_frame() {
        let code = css::code("src/ui/focus.rs");
        let (_, effect) = code.split_once("fn keep_focus(").expect("keep_focus");
        let (effect, _) = effect.split_once("\n}\n").expect("its end");
        for part in ["take_focus(", "focus_is_lost,", "request_animation_frame,"] {
            assert!(effect.contains(part), "{part}: {effect}");
        }
    }

    #[test]
    fn tab_goes_round_inside_the_window() {
        let forward = |at| wrap_tab(at, 3, false);
        assert_eq!(forward(Place::Stop(2)), Some(0));
        assert_eq!(forward(Place::Window), None);
        assert_eq!(forward(Place::Stop(0)), None);
        assert_eq!(forward(Place::Stop(1)), None);
        let back = |at| wrap_tab(at, 3, true);
        assert_eq!(back(Place::Window), Some(2));
        assert_eq!(back(Place::Stop(0)), Some(2));
        assert_eq!(back(Place::Stop(1)), None);
        assert_eq!(back(Place::Stop(2)), None);
        // The loading message has only the button that closes the window.
        assert_eq!(wrap_tab(Place::Stop(0), 1, false), Some(0));
        assert_eq!(wrap_tab(Place::Stop(0), 1, true), Some(0));
        assert_eq!(wrap_tab(Place::Window, 0, true), None);
    }

    #[test]
    fn a_group_of_answers_is_one_stop() {
        // A stop: its name, its group, and whether it has the focus and is
        // chosen.
        type Stop = (&'static str, Option<&'static str>, (bool, bool));
        let kept = |a: (bool, bool), b: (bool, bool), c: (bool, bool)| {
            let mut stops: Vec<Stop> = vec![
                ("close", None, (false, false)),
                ("a", Some("answer"), a),
                ("b", Some("answer"), b),
                ("c", Some("answer"), c),
                ("other", Some("other"), (false, false)),
                ("send", None, (false, false)),
                ("back", None, (false, false)),
            ];
            one_stop_per_group(&mut stops, |s| s.1.map(String::from), |s| s.2);
            stops.iter().map(|s| s.0).collect::<Vec<_>>()
        };
        let (no, chosen, focused) = ((false, false), (false, true), (true, false));
        // Other buttons all stay, and so does another group.
        assert_eq!(kept(no, no, no), ["close", "a", "other", "send", "back"]);
        assert_eq!(kept(no, chosen, no)[1], "b");
        assert_eq!(kept(focused, chosen, no)[1], "a");
        assert_eq!(kept(no, chosen, focused)[1], "c");
    }

    #[test]
    fn tab_from_outside_comes_into_the_window() {
        assert_eq!(wrap_tab(Place::Outside, 3, false), Some(0));
        assert_eq!(wrap_tab(Place::Outside, 3, true), Some(2));
        // Nothing to stop at: `hold_focus` focuses the window itself.
        assert_eq!(wrap_tab(Place::Outside, 0, false), None);
    }

    #[test]
    fn an_open_window_keeps_tab_enter_and_space() {
        for key in ["Tab", "Enter", " "] {
            assert!(moves_or_presses(key), "{key:?}");
        }
        for key in ["Escape", "ArrowUp", "w", "l", "1"] {
            assert!(!moves_or_presses(key), "{key:?}");
        }
    }
}
