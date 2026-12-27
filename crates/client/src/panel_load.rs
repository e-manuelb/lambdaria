//! Downloads the moderation panel's program, starts it and passes messages to
//! it: the only file that touches the program itself. When to do that is
//! decided in `panel_door.rs`.

use std::cell::RefCell;

use leptos::prelude::document;
use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::JsFuture;
use wasm_bindgen_futures::js_sys::{Function, Object, Promise, Reflect};

use crate::panel::PLACE_ID;
use crate::panel_link::{ToPanel, write};

/// Where Trunk puts the program (`index.html`): the JavaScript that starts it
/// and its WebAssembly.
const SCRIPT: &str = "/moderation/moderation.js";
const PROGRAM: &str = "/moderation/moderation_bg.wasm";

// `import(...)` is part of the JavaScript language, not a function that Rust
// could name, so one line of JavaScript wraps it.
#[wasm_bindgen(inline_js = "export function load(address) { return import(address); }")]
extern "C" {
    #[wasm_bindgen(catch)]
    fn load(address: &str) -> Result<Promise, JsValue>;
}

// What the loaded file exports: `default` starts the WebAssembly, and `start`
// and `hear` are the functions of `bin/moderation.rs`. `catch` turns a
// JavaScript exception into an `Err`.
#[wasm_bindgen]
extern "C" {
    #[derive(Clone)]
    type PanelModule;

    #[wasm_bindgen(method, catch, js_name = default)]
    fn init(this: &PanelModule, options: &JsValue) -> Result<Promise, JsValue>;

    #[wasm_bindgen(method, catch)]
    fn start(this: &PanelModule, say: &Function) -> Result<(), JsValue>;

    #[wasm_bindgen(method, catch)]
    fn hear(this: &PanelModule, text: &str) -> Result<(), JsValue>;
}

/// A program that runs, and the number of the try that brought it.
#[derive(Clone)]
struct Running {
    load: u32,
    module: PanelModule,
}

// Book ch. 15 (interior mutability): there is one panel, and only this file
// sees it. A signal could not hold it, as a JavaScript value stays on the
// thread that made it.
thread_local! {
    static RUNNING: RefCell<Option<Running>> = const { RefCell::new(None) };
}

/// The addresses of try number `load`. A browser may remember that an
/// `import` failed and never ask for the same address again, so every try
/// after the first has its own. The WebAssembly gets the same ending: the two
/// files must be of one build.
fn addresses(load: u32) -> (String, String) {
    let ending = if load > 1 {
        format!("?again={load}")
    } else {
        String::new()
    };
    (format!("{SCRIPT}{ending}"), format!("{PROGRAM}{ending}"))
}

/// Try number `load`: downloads the panel and starts it. `said` gets what the
/// panel says, from then on. When `wanted` says that another try took its
/// place, this one stops, so two panels never run.
// Book ch. 17 (async): each `await` leaves the page free while the browser
// downloads, and much may have changed when it goes on.
pub async fn download(
    load: u32,
    wanted: impl Fn() -> bool,
    said: impl Fn(String) + 'static,
) -> Result<(), JsValue> {
    let (script, program) = addresses(load);
    let module = JsFuture::from(self::load(&script)?).await?;
    if !wanted() {
        return Ok(());
    }
    let module = module.unchecked_into::<PanelModule>();
    let options = Object::new();
    Reflect::set(
        &options,
        &JsValue::from_str("module_or_path"),
        &JsValue::from_str(&program),
    )?;
    JsFuture::from(module.init(&options)?).await?;
    if !wanted() {
        return Ok(());
    }

    // Nothing of an earlier panel stays under the new one.
    clear_place();
    // In its place before it starts: the panel speaks while it starts, and
    // the page answers at once.
    RUNNING.set(Some(Running {
        load,
        module: module.clone(),
    }));
    // Book ch. 13 (closures): `into_js_value` hands the closure to
    // JavaScript, which keeps it for as long as the panel does.
    let said = Closure::<dyn Fn(String)>::new(said).into_js_value();
    module.start(said.unchecked_ref::<Function>())
}

/// Tells the panel something, if it runs. The error is the number of the try
/// whose program stopped working.
pub fn tell(message: &ToPanel) -> Result<(), u32> {
    // A copy of the handle, so nothing is borrowed while the panel runs: what
    // it says back may bring another message here.
    let Some(Running { load, module }) = RUNNING.with_borrow(Clone::clone) else {
        return Ok(());
    };
    module.hear(&write(message)).map_err(|_| load)
}

/// Lets go of the panel's program and clears what it drew.
pub fn forget() {
    RUNNING.set(None);
    clear_place();
}

fn clear_place() {
    if let Some(place) = document().get_element_by_id(PLACE_ID) {
        place.set_inner_html("");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_try_has_its_own_address() {
        let (script, program) = addresses(1);
        assert_eq!((script.as_str(), program.as_str()), (SCRIPT, PROGRAM));
        let mut seen = Vec::new();
        for load in 1..5 {
            let (script, program) = addresses(load);
            // The same ending, or the two could be of different builds.
            assert_eq!(
                script.strip_prefix(SCRIPT),
                program.strip_prefix(PROGRAM),
                "{load}"
            );
            assert!(!seen.contains(&script), "{script}");
            seen.push(script);
        }
    }

    /// The addresses are the ones `index.html` asks Trunk for.
    #[test]
    fn the_page_file_puts_the_panel_there() {
        let page = crate::css::read("index.html");
        let link = page
            .split("<link ")
            .find(|link| link.contains(r#"data-bin="moderation""#))
            .expect("a link for the panel");
        assert!(link.contains(r#"data-target-path="moderation""#), "{link}");
        assert!(link.contains(r#"data-type="worker""#), "{link}");
        // Without it the file has no exports, and `import` finds no `default`.
        assert!(link.contains(r#"data-bindgen-target="web""#), "{link}");
    }
}
