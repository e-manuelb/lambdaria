//! Downloads the programs that are not in the game's file, starts them and
//! passes messages to them: the only file that touches such a program. When to
//! do that is decided in `file_door.rs`.

use std::cell::RefCell;

use leptos::prelude::document;
use leptos::task::spawn_local;
use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::JsFuture;
use wasm_bindgen_futures::js_sys::{Function, Object, Promise, Reflect};

use crate::{group, panel, project};

/// A program that the page downloads only when a player opens it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Program {
    Moderation,
    Project,
    Group,
}

impl Program {
    /// Where Trunk puts it (`index.html`): the JavaScript that starts it and
    /// its WebAssembly.
    fn files(self) -> (&'static str, &'static str) {
        match self {
            Program::Moderation => (
                "/moderation/moderation.js",
                "/moderation/moderation_bg.wasm",
            ),
            Program::Project => ("/project/project.js", "/project/project_bg.wasm"),
            Program::Group => ("/group/group.js", "/group/group_bg.wasm"),
        }
    }

    /// The id of the element it draws itself in.
    fn place_id(self) -> &'static str {
        match self {
            Program::Moderation => panel::PLACE_ID,
            Program::Project => project::PLACE_ID,
            Program::Group => group::PLACE_ID,
        }
    }
}

// `import(...)` is part of the JavaScript language, not a function that Rust
// could name, so one line of JavaScript wraps it.
#[wasm_bindgen(inline_js = "export function load(address) { return import(address); }")]
extern "C" {
    #[wasm_bindgen(catch)]
    fn load(address: &str) -> Result<Promise, JsValue>;
}

// What the loaded file exports: `default` starts the WebAssembly, and `start`
// and `hear` are the functions of `bin/moderation.rs`, `bin/project.rs` and
// `bin/group.rs`.
// `catch` turns a JavaScript exception into an `Err`.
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
    program: Program,
    load: u32,
    module: PanelModule,
}

// Book ch. 15 (interior mutability): each program runs once at most, and only
// this file sees them. A signal could not hold one, as a JavaScript value
// stays on the thread that made it.
thread_local! {
    static RUNNING: RefCell<Vec<Running>> = const { RefCell::new(Vec::new()) };
}

/// The addresses of try number `load`. A browser may remember that an
/// `import` failed and never ask for the same address again, so every try
/// after the first has its own. The WebAssembly gets the same ending: the two
/// files must be of one build.
fn addresses(program: Program, load: u32) -> (String, String) {
    let (script, wasm) = program.files();
    let ending = if load > 1 {
        format!("?again={load}")
    } else {
        String::new()
    };
    (format!("{script}{ending}"), format!("{wasm}{ending}"))
}

/// Try number `load`: downloads `program` and starts it. `said` gets what it
/// says, from then on, and `broke` runs if it does not come. When `wanted`
/// says that another try took its place, this one stops, so no program ever
/// runs twice.
// Book ch. 18 (trait objects): the closures come in boxes, so the panels share
// one compiled download instead of having a copy each.
pub fn download(
    program: Program,
    load: u32,
    wanted: Box<dyn Fn() -> bool>,
    said: Box<dyn Fn(String)>,
    broke: Box<dyn Fn()>,
) {
    spawn_local(async move {
        if bring(program, load, wanted, said).await.is_err() {
            broke();
        }
    });
}

// Book ch. 17 (async): each `await` leaves the page free while the browser
// downloads, and much may have changed when it goes on.
async fn bring(
    program: Program,
    load: u32,
    wanted: Box<dyn Fn() -> bool>,
    said: Box<dyn Fn(String)>,
) -> Result<(), JsValue> {
    let (script, wasm) = addresses(program, load);
    let module = JsFuture::from(self::load(&script)?).await?;
    if !wanted() {
        return Ok(());
    }
    let module = module.unchecked_into::<PanelModule>();
    let options = Object::new();
    Reflect::set(
        &options,
        &JsValue::from_str("module_or_path"),
        &JsValue::from_str(&wasm),
    )?;
    JsFuture::from(module.init(&options)?).await?;
    if !wanted() {
        return Ok(());
    }

    // Nothing of an earlier one stays under the new one.
    forget(program);
    // In its place before it starts: it speaks while it starts, and the page
    // answers at once.
    let running = Running {
        program,
        load,
        module: module.clone(),
    };
    RUNNING.with_borrow_mut(|all| all.push(running));
    // Book ch. 13 (closures): `into_js_value` hands the closure to
    // JavaScript, which keeps it for as long as the program does.
    let said = Closure::<dyn Fn(String)>::new(said).into_js_value();
    module.start(said.unchecked_ref::<Function>())
}

/// Tells `program` something (JSON text), if it runs. The error is the number
/// of the try whose program stopped working.
pub fn tell(program: Program, text: &str) -> Result<(), u32> {
    // A copy of the handle, so nothing is borrowed while the program runs:
    // what it says back may bring another message here.
    let running = RUNNING.with_borrow(|all| {
        let mut all = all.iter();
        all.find(|running| running.program == program).cloned()
    });
    let Some(Running { load, module, .. }) = running else {
        return Ok(());
    };
    module.hear(text).map_err(|_| load)
}

/// Lets go of `program` and clears what it drew.
pub fn forget(program: Program) {
    RUNNING.with_borrow_mut(|all| all.retain(|running| running.program != program));
    if let Some(place) = document().get_element_by_id(program.place_id()) {
        place.set_inner_html("");
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;

    const PROGRAMS: [(Program, &str); 3] = [
        (Program::Moderation, "moderation"),
        (Program::Project, "project"),
        (Program::Group, "group"),
    ];

    #[test]
    fn each_try_has_its_own_address() {
        let mut seen = Vec::new();
        for (program, _) in PROGRAMS {
            let files = program.files();
            let first = addresses(program, 1);
            assert_eq!((first.0.as_str(), first.1.as_str()), files);
            for load in 1..5 {
                let (script, wasm) = addresses(program, load);
                // The same ending, or the two could be of different builds.
                let endings = (script.strip_prefix(files.0), wasm.strip_prefix(files.1));
                assert!(endings.0.is_some(), "{script}");
                assert_eq!(endings.0, endings.1, "{load}");
                assert!(!seen.contains(&script), "{script}");
                seen.push(script);
            }
        }
    }

    /// The addresses are the ones `index.html` asks Trunk for.
    #[test]
    fn the_page_file_puts_the_programs_there() {
        let page = crate::css::read("index.html");
        for (program, name) in PROGRAMS {
            let files = (
                format!("/{name}/{name}.js"),
                format!("/{name}/{name}_bg.wasm"),
            );
            assert_eq!(program.files(), (files.0.as_str(), files.1.as_str()));
            let link = page
                .split("<link ")
                .find(|link| link.contains(&format!(r#"data-bin="{name}""#)))
                .expect("a link for each program");
            let folder = format!(r#"data-target-path="{name}""#);
            assert!(link.contains(&folder), "{link}");
            assert!(link.contains(r#"data-type="worker""#), "{link}");
            // Without it the file has no exports, and `import` finds no
            // `default`.
            assert!(link.contains(r#"data-bindgen-target="web""#), "{link}");
        }
    }

    /// Two programs on one page never draw in the same place.
    #[test]
    fn each_program_has_its_own_place() {
        let places: HashSet<&str> = PROGRAMS
            .iter()
            .map(|(program, _)| program.place_id())
            .collect();
        assert_eq!(places.len(), PROGRAMS.len());
    }
}
