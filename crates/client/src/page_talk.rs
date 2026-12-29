//! How a program that the page downloaded talks back to it: the function it
//! gets from the page, and what happens when the program breaks. Used by
//! `panel.rs`, `project.rs` and `group.rs`. Each runs in a program, and a memory, of its
//! own, so each has its own [`SAY`].

use std::cell::RefCell;

use leptos::prelude::document;
use wasm_bindgen::{JsCast, JsValue};
use web_sys::HtmlElement;
use web_sys::js_sys::Function;

// Book ch. 15 (interior mutability): JavaScript calls the program's functions
// as plain functions, so what they share stands outside of all of them.
thread_local! {
    /// The page's function that takes a message.
    static SAY: RefCell<Option<Function>> = const { RefCell::new(None) };
}

/// Keeps the page's function, and says `broken` with it if the program
/// panics.
pub fn begin(say_to_page: Function, broken: String) {
    SAY.set(Some(say_to_page));
    // Book ch. 9 (panic): WebAssembly has no unwinding, so after a panic the
    // program stays as it was in the middle of its work, and JavaScript could
    // go on calling it. The hook runs first, and the page lets go of it.
    std::panic::set_hook(Box::new(move |info| {
        web_sys::console::error_1(&JsValue::from_str(&info.to_string()));
        say(&broken);
    }));
}

/// Tells the page something, as JSON text.
pub fn say(text: &str) {
    // A copy of the handle, so nothing is borrowed while the page runs: it
    // may answer at once, with another message.
    let to_page = SAY.with_borrow(Clone::clone);
    if let Some(to_page) = to_page {
        // The page has nothing to answer here, and its failure is not ours.
        let _ = to_page.call1(&JsValue::NULL, &JsValue::from_str(text));
    }
}

/// The element the page keeps for the program to draw itself in.
pub fn place(id: &str) -> HtmlElement {
    document()
        .get_element_by_id(id)
        .expect("the page keeps a place for the program")
        .unchecked_into()
}
