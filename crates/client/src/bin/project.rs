//! The project panel's program (Your project, Bench and On call), which Trunk
//! compiles to a `.wasm` of its own. The page (`main.rs`) downloads it when a
//! player opens the panel. All of it is in `lib.rs`.
//!
//! JavaScript runs `main` as the file is loaded, and then the page calls
//! `start` once and `hear` for each message. An older page may still be
//! open when a newer panel is published, so these two names, and that each
//! takes one value, must never change (`project_link.rs`).

// Nothing in Rust calls the two functions below: they are called from
// JavaScript, and a build for the computer has none.
#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]

use wasm_bindgen::prelude::wasm_bindgen;
use web_sys::js_sys::Function;

/// Every program has a `main`. This one waits for `start`.
fn main() {}

/// Puts the panel on the page, closed. It calls `say` with each message for
/// the page.
// Book ch. 20 (attribute macros): `#[wasm_bindgen]` writes the code that lets
// JavaScript call a Rust function.
#[wasm_bindgen]
pub fn start(say: Function) {
    lambdaria_client::open_project(say);
}

/// One message from the page.
#[wasm_bindgen]
pub fn hear(text: &str) {
    lambdaria_client::tell_project(text);
}
