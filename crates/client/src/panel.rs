//! The moderation panel as a program of its own (`bin/moderation.rs`): it
//! draws itself in an element the page keeps for it, and talks to the page
//! with the messages of `panel_link.rs`. What it shows is in
//! `ui/moderation/`.
//!
//! The program has its own memory. It shares with the page the HTML document,
//! the styles and the cookie, and no Rust value.

use std::cell::{Cell, RefCell};

use lambdaria_shared::content::IslandRef;
use leptos::mount::mount_to;
use leptos::prelude::*;
use wasm_bindgen::{JsCast, JsValue};
use web_sys::HtmlElement;
use web_sys::js_sys::Function;

use crate::i18n::{self, Lang};
use crate::panel_link::{IslandName, ToPage, ToPanel, read, write};
use crate::ui;
use crate::ui::moderation::{ModState, Moderation};

/// The id of the element the page keeps for the panel (`app.rs`).
pub const PLACE_ID: &str = "moderation";

/// How the ids of the panel's parts start (`ui::parts::set_id_prefix`).
const PART_IDS: &str = "mod-ui";

/// What the page changes in the panel.
// Book ch. 4 (`Copy`): a signal is only the address of its value, so this
// can be copied out of the `Cell` below and used after it.
#[derive(Clone, Copy)]
struct Signals {
    lang: RwSignal<Lang>,
    islands: RwSignal<Vec<IslandName>>,
    state: ModState,
}

// Book ch. 15 (interior mutability): JavaScript calls `open_panel` and
// `tell_panel` as plain functions, so what they share stands outside of both.
thread_local! {
    /// The page's function that takes a message.
    static SAY: RefCell<Option<Function>> = const { RefCell::new(None) };
    static SIGNALS: Cell<Option<Signals>> = const { Cell::new(None) };
}

/// Puts the panel on the page, closed, and tells the page that it listens.
pub fn open_panel(say: Function) {
    i18n::panel::use_texts();
    ui::parts::set_id_prefix(PART_IDS);
    let place = document()
        .get_element_by_id(PLACE_ID)
        .expect("the page keeps a place for the panel");
    SAY.set(Some(say));
    // Book ch. 9 (panic): WebAssembly has no unwinding, so after a panic the
    // program stays as it was in the middle of its work, and JavaScript could
    // go on calling it. The hook runs first, and the page lets go of it.
    std::panic::set_hook(Box::new(|info| {
        web_sys::console::error_1(&JsValue::from_str(&info.to_string()));
        tell_page(&ToPage::Broken);
    }));
    let mounted = mount_to(place.unchecked_into::<HtmlElement>(), || {
        // In here, so they belong to the panel's root and live as long.
        let signals = Signals::new(Callback::new(|message: ToPage| tell_page(&message)));
        SIGNALS.set(Some(signals));
        signals.view()
    });
    // Book ch. 15 (Drop): dropping this value would take the panel off the
    // page, and it stays until the page is gone.
    mounted.forget();
    // The last thing: the page may answer before this call comes back.
    tell_page(&ToPage::Ready);
}

/// One message from the page. What this version cannot read is left alone:
/// the page finds out from `Ready` that the versions differ.
pub fn tell_panel(text: &str) {
    if let Some(signals) = SIGNALS.get()
        && let Ok(message) = read(text)
    {
        signals.hear(message);
    }
}

fn tell_page(message: &ToPage) {
    // A copy of the handle, so nothing is borrowed while the page runs: it
    // may answer at once, with another message.
    let say = SAY.with_borrow(Clone::clone);
    if let Some(say) = say {
        // The page has nothing to answer here, and its failure is not ours.
        let _ = say.call1(&JsValue::NULL, &JsValue::from_str(&write(message)));
    }
}

impl Signals {
    fn new(say: Callback<ToPage>) -> Signals {
        Signals {
            lang: RwSignal::new(Lang::Pt),
            islands: RwSignal::new(Vec::new()),
            state: ModState::new(say),
        }
    }

    fn hear(self, message: ToPanel) {
        let state = self.state;
        // Book ch. 6 (match): every message has its arm, or this does not
        // compile.
        match message {
            ToPanel::Open {
                lang,
                login,
                role,
                islands,
            } => {
                self.lang.set(lang);
                self.islands.set(islands);
                state.account(&login, Some(role));
                self.open();
            }
            ToPanel::Account { login, role } => state.account(&login, role),
            ToPanel::Islands { islands } => self.islands.set(islands),
            ToPanel::Lang { lang } => self.lang.set(lang),
            ToPanel::Escape => state.escape(),
            ToPanel::TakenOver => state.taken_over(),
            ToPanel::Close => state.close(),
        }
    }

    /// Opens on the queue, or on what `?moderation=` asks for (debug.rs).
    fn open(self) {
        #[cfg(debug_assertions)]
        {
            let query = window().location().search().unwrap_or_default();
            let now = ui::chat::unix_now();
            let demo = crate::debug::moderation_demo(&query, now);
            if let Some(desk) = demo.and_then(|demo| demo.desk()) {
                self.state.show(desk);
                return;
            }
        }
        self.state.open();
    }

    fn island_name(self, island: &IslandRef) -> Option<String> {
        self.islands.with(|islands| {
            let named = islands.iter().find(|named| named.island == *island);
            named.map(|named| named.name.clone())
        })
    }

    fn view(self) -> impl IntoView {
        let Signals { lang, state, .. } = self;
        // Rebuilt only when the panel opens or closes.
        let open = Memo::new(move |_| state.is_open());
        let island_name = Callback::new(move |island: IslandRef| self.island_name(&island));
        move || {
            open.get().then(|| {
                view! { <Moderation lang=lang state=state island_name=island_name /> }
            })
        }
    }
}

#[cfg(test)]
mod tests {
    use lambdaria_shared::content::Track;
    use lambdaria_shared::moderation::Role;

    use super::*;

    #[test]
    fn the_panel_does_what_the_page_says() {
        let owner = Owner::new();
        owner.set();
        let signals = Signals::new(Callback::new(|_: ToPage| ()));
        let island = |id| IslandRef::new(Track::Python, id).unwrap();

        signals.hear(ToPanel::Lang { lang: Lang::En });
        assert_eq!(signals.lang.get_untracked(), Lang::En);

        assert_eq!(signals.island_name(&island("python-basics")), None);
        signals.hear(ToPanel::Islands {
            islands: vec![IslandName {
                island: island("python-basics"),
                name: "First steps".to_string(),
            }],
        });
        let name = signals.island_name(&island("python-basics"));
        assert_eq!(name.as_deref(), Some("First steps"));
        assert_eq!(signals.island_name(&island("python-other")), None);

        for role in [Some(Role::Moderator), None] {
            let login = "ana".to_string();
            signals.hear(ToPanel::Account { login, role });
            assert_eq!(signals.state.role.get_untracked(), role);
        }

        // Another tab, or the page, closes it from any step.
        for close in [ToPanel::TakenOver, ToPanel::Close] {
            signals.state.desk.update(|desk| {
                desk.open();
            });
            assert!(signals.state.is_open());
            signals.hear(close);
            assert!(!signals.state.is_open());
        }
    }
}
