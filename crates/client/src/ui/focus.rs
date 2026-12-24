//! Tab inside a window: the focus goes round in it and never to the page
//! behind.

use leptos::prelude::document;
use wasm_bindgen::JsCast;
use web_sys::HtmlElement;

/// Tab at an end of the window: moves the focus to the other end and says
/// so. Anywhere else the browser moves it, in the order of the page.
pub(super) fn wrap_focus(window: &HtmlElement, back: bool) -> bool {
    let Ok(found) = window.query_selector_all("button, [tabindex='0']") else {
        return false;
    };
    // What Tab stops at: not the closed tabs (`tabindex="-1"`), nor what is
    // hidden, such as the closed list of islands on a phone.
    let stops: Vec<HtmlElement> = (0..found.length())
        .filter_map(|n| found.item(n)?.dyn_into().ok())
        .filter(|stop: &HtmlElement| stop.tab_index() >= 0 && stop.offset_parent().is_some())
        .collect();
    let focused = document().active_element();
    let is_focused = |place: &HtmlElement| focused.as_ref() == Some(place.as_ref());
    let at = if is_focused(window) {
        Place::Window
    } else {
        match stops.iter().position(is_focused) {
            Some(n) => Place::Stop(n),
            None => return false,
        }
    };
    let Some(stop) = wrap_tab(at, stops.len(), back).and_then(|n| stops.get(n)) else {
        return false;
    };
    stop.focus().is_ok()
}

/// Where the focus is as Tab is pressed.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Place {
    /// The window itself, which has the focus as it opens: before the first
    /// stop.
    Window,
    Stop(usize),
}

/// The stop Tab must go to by hand, of `count`, or `None` while the
/// browser's own next one is still in the window. `back` is Shift+Tab.
fn wrap_tab(at: Place, count: usize, back: bool) -> Option<usize> {
    // Book ch. 9 (`?` on an `Option`): with no stops, `count - 1` would
    // overflow; `checked_sub` gives `None`, which `?` returns at once.
    let last = count.checked_sub(1)?;
    match (at, back) {
        (Place::Window | Place::Stop(0), true) => Some(last),
        (Place::Stop(n), false) if n == last => Some(0),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
}
