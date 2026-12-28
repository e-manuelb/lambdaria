//! The page's side of the project panel: [`ProjectPanel`], which carries out
//! what `project_door.rs` decides, and the window shown while the panel's
//! program is on its way, or when it did not come (`ui/load_window.rs`). The
//! panel itself is another program (`project.rs`), downloaded by
//! `panel_load.rs`.

use std::rc::Rc;
use std::time::Duration;

use lambdaria_shared::build::BuildScreen;
use lambdaria_shared::content::Track;
use lambdaria_shared::lesson::Outline;
use leptos::prelude::*;
// `Track` above is a language's track; this is the trait with that name,
// for `.track()` on a signal.
use leptos::prelude::Track as _;
use leptos::task::spawn_local;
use wasm_bindgen::JsCast;
use web_sys::HtmlElement;

use crate::file_door::{LIMIT_MS, Step, Window};
use crate::i18n::Lang;
use crate::panel_link::IslandName;
use crate::panel_load::{self, Program};
use crate::project_door::{Act, ProjectDoor};
use crate::project_link::{self, ToPanel};
use crate::ui::account_menu::Account;
use crate::ui::catalog::Load;
use crate::ui::chat::page_now_ms;
use crate::ui::icon::Icon;
use crate::ui::load_window::{LoadWindow, Look};
use crate::ui::panel_window::island_names;

/// How the page's own window looks before the panel is there.
pub const LOOK: Look = Look {
    title: "build-title",
    icon: Icon::Hammer,
    dialog_id: "project-load",
    title_id: "project-load-title",
    state_id: "project-load-state",
};

/// The HUD's Workshop button. It gets the focus back when the panel closes;
/// the HUD draws it again and again, so it is looked for at that moment.
const BUTTON: &str = ".hud-row [aria-keyshortcuts='P']";

/// What the page knows and the panel needs.
#[derive(Clone, Copy)]
pub struct Page {
    pub lang: RwSignal<Lang>,
    pub account: RwSignal<Option<Account>>,
    /// The account's own track.
    pub track: RwSignal<Option<Track>>,
    pub outline: RwSignal<Load<Rc<Outline>>, LocalStorage>,
    /// The project screen, which the HUD and the profile read too.
    pub build: RwSignal<Option<BuildScreen>>,
    /// The tracks with exercises, sorted.
    pub benches: RwSignal<Vec<Track>>,
    /// Whether the HUD shows the Workshop button.
    pub entry: Memo<bool>,
}

/// The way into the project panel, for `app.rs`.
#[derive(Clone, Copy)]
pub struct ProjectPanel {
    door: RwSignal<ProjectDoor>,
    page: Page,
}

impl ProjectPanel {
    pub fn new(page: Page) -> ProjectPanel {
        let panel = ProjectPanel {
            door: RwSignal::new(ProjectDoor::default()),
            page,
        };
        // The panel is another program and sees none of these signals: it is
        // told of each change. What it knows already it leaves alone, so its
        // own news do not go round.
        Effect::new(move |_| {
            let lang = page.lang.get();
            panel.tell(ToPanel::Lang { lang });
        });
        Effect::new(move |_| {
            page.outline.track();
            let islands = panel.islands();
            panel.tell(ToPanel::Islands { islands });
        });
        Effect::new(move |_| {
            if let Some(screen) = page.build.get() {
                panel.tell(ToPanel::Screen { screen });
            }
        });
        Effect::new(move |_| {
            let benches = page.benches.get();
            panel.tell(ToPanel::Benches { benches });
        });
        panel
    }

    /// Whether one of the two windows is over the game.
    pub fn is_open(self) -> bool {
        self.window().is_open()
    }

    /// The same, for a key: nothing runs again when it changes.
    pub fn is_open_now(self) -> bool {
        self.door.with_untracked(|door| door.window().is_open())
    }

    fn window(self) -> Window {
        self.door.with(ProjectDoor::window)
    }

    /// The Workshop button, or the P key.
    pub fn press(self) {
        let may = self.page.entry.get_untracked();
        self.change(|door| door.press(may, page_now_ms()));
    }

    fn retry(self) {
        self.change(|door| door.retry(page_now_ms()));
    }

    fn cancel(self) {
        self.change(ProjectDoor::cancel);
    }

    pub fn escape(self) {
        self.change(ProjectDoor::escape);
    }

    /// The server told who plays.
    pub fn signed_in(self, login: &str) {
        self.change(|door| door.signed_in(login));
    }

    /// Something else has the screen now.
    pub fn leave(self) {
        self.change(ProjectDoor::leave);
    }

    /// `?build=load-…`: the page's own window, with no download.
    #[cfg(debug_assertions)]
    pub fn show(self, window: Window) {
        self.door.set(ProjectDoor::made_up(window));
    }

    /// The other `?build=` words: the panel, also where the HUD would have
    /// no button for what they show.
    #[cfg(debug_assertions)]
    pub fn open_demo(self) {
        self.change(|door| door.press(true, page_now_ms()));
    }

    /// Asks the door what a change calls for, and does it.
    fn change(self, change: impl FnOnce(&mut ProjectDoor) -> Vec<Act>) {
        // Only when the door is free again: the panel may answer a message
        // before it returns, and that comes back here.
        for act in self.door.try_update(change).unwrap_or_default() {
            self.run(act);
        }
    }

    fn tell(self, message: ToPanel) {
        for act in self.door.with_untracked(|door| door.tell(message)) {
            self.run(act);
        }
    }

    // Book ch. 6 (match): one arm for each thing the door may ask for.
    fn run(self, act: Act) {
        match act {
            Act::File(step) => self.step(step),
            Act::Send(message) => self.send(&message),
            // Only what is new: a signal tells its readers of every write.
            Act::Screen(screen) => {
                if self
                    .page
                    .build
                    .with_untracked(|now| now.as_ref() != Some(&screen))
                {
                    self.page.build.set(Some(screen));
                }
            }
            Act::Benches(benches) => {
                if self.page.benches.with_untracked(|now| *now != benches) {
                    self.page.benches.set(benches);
                }
            }
        }
    }

    fn step(self, step: Step) {
        match step {
            Step::Load(load) => self.download(load),
            Step::Timer => set_timeout(
                move || self.door.update(|door| door.tick(page_now_ms())),
                // A little later, so the limit is surely past.
                Duration::from_millis(LIMIT_MS as u64 + 50),
            ),
            Step::Open => self.open(),
            Step::Escape => self.send(&ToPanel::Escape),
            Step::Close => self.send(&ToPanel::Close),
            Step::Forget => panel_load::forget(Program::Project),
            Step::FocusDialog => LOOK.focus(),
            Step::FocusBack => {
                let button = document().query_selector(BUTTON).ok().flatten();
                if let Some(button) = button.and_then(|el| el.dyn_into::<HtmlElement>().ok()) {
                    let _ = button.focus();
                }
            }
        }
    }

    fn open(self) {
        let page = self.page;
        let login = page
            .account
            .with_untracked(|account| account.as_ref().map(|account| account.login.clone()));
        // The button is only there for an account with its screen.
        if let (Some(login), Some(screen)) = (login, page.build.get_untracked()) {
            self.send(&ToPanel::Open {
                lang: page.lang.get_untracked(),
                login,
                mine: page.track.get_untracked(),
                islands: self.islands(),
                screen,
                benches: page.benches.get_untracked(),
            });
        }
    }

    fn download(self, load: u32) {
        spawn_local(async move {
            let wanted = move || self.door.with_untracked(|door| door.is_current(load));
            let said =
                move |text: String| self.change(|door| door.said(load, project_link::read(&text)));
            let loaded = panel_load::download(Program::Project, load, wanted, said);
            if loaded.await.is_err() {
                self.change(|door| door.broke(load));
            }
        });
    }

    fn send(self, message: &ToPanel) {
        let text = project_link::write(message);
        if let Err(load) = panel_load::tell(Program::Project, &text) {
            self.change(|door| door.broke(load));
        }
    }

    /// The names of the islands, once the outline is here.
    fn islands(self) -> Vec<IslandName> {
        self.page.outline.with_untracked(|outline| match outline {
            Load::Ready(outline) => island_names(outline),
            _ => Vec::new(),
        })
    }
}

/// The page's own window while there is no panel to show.
#[component]
pub fn ProjectWindow(
    lang: RwSignal<Lang>,
    panel: ProjectPanel,
    #[prop(into)] unsent: Signal<bool>,
) -> impl IntoView {
    view! {
        <LoadWindow lang=lang look=LOOK state=Signal::derive(move || panel.window()) unsent=unsent
            on_close=Callback::new(move |()| panel.cancel())
            on_retry=Callback::new(move |()| panel.retry()) />
    }
}
