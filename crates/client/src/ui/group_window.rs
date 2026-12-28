//! The page's side of a group's windows: [`GroupPanel`], which carries out what
//! `group_door.rs` decides, and the window shown while their program is on its
//! way, or when it did not come (`ui/load_window.rs`). The windows themselves
//! are in another program (`group.rs`), downloaded by `panel_load.rs`.
//!
//! The groups stay here, in `study/group.rs`: this file sends the program what
//! the open window shows, and does what its buttons ask for.

use std::time::Duration;

use lambdaria_shared::protocol::ClientMsg;
use leptos::prelude::*;
use leptos::task::spawn_local;
use wasm_bindgen::JsCast;
use web_sys::HtmlCanvasElement;

use crate::file_door::{LIMIT_MS, Step, Window};
use crate::group_door::{Act, GroupDoor};
use crate::group_link::{self, Face, Press, ToPanel};
use crate::i18n::Lang;
use crate::panel_load::{self, Program};
use crate::study::group::{Groups, Notice};
use crate::ui::catalog::Drawer;
use crate::ui::chat::page_now_ms;
use crate::ui::group::{OutlineSignal, request, view_of, with_outline};
use crate::ui::icon::Icon;
use crate::ui::load_window::{LoadWindow, Look};

/// How the page's own window looks before the program is there.
pub const LOOK: Look = Look {
    title: "group-signs-title",
    icon: Icon::Flag,
    dialog_id: "group-load",
    title_id: "group-load-title",
    state_id: "group-load-state",
};

/// What the page has and the windows need.
#[derive(Clone, Copy)]
pub struct Page {
    pub lang: RwSignal<Lang>,
    pub groups: RwSignal<Groups>,
    /// The names of the bosses and of their islands.
    pub outline: OutlineSignal,
    pub send: Callback<ClientMsg, bool>,
    /// "Chat": the group stays, and the room's chat opens.
    pub chat: Callback<()>,
    /// Draws a player's face.
    pub draw: Drawer,
    /// Tells the player what no window did.
    pub tell: Callback<Notice>,
}

/// The way into the windows of a group, for `app.rs`.
#[derive(Clone, Copy)]
pub struct GroupPanel {
    door: RwSignal<GroupDoor>,
    page: Page,
}

impl GroupPanel {
    pub fn new(page: Page) -> GroupPanel {
        let panel = GroupPanel {
            door: RwSignal::new(GroupDoor::default()),
            page,
        };
        // The windows are drawn by another program, which sees none of these
        // signals: it is told of each change.
        Effect::new(move |_| {
            let lang = page.lang.get();
            panel.change(|door| door.lang(lang));
        });
        // The memo stops here what the open window does not show.
        let view = Memo::new(move |_| {
            with_outline(page.outline, |outline| {
                page.groups.with(|groups| view_of(groups, outline))
            })
        });
        Effect::new(move |_| {
            let view = view.get();
            panel.change(|door| door.show(view, page_now_ms()));
        });
        panel
    }

    /// Whether the page's own window is over the game, for a key: nothing
    /// runs again when it changes.
    pub fn waits_now(self) -> bool {
        self.door
            .with_untracked(|door| door.window().is_the_pages())
    }

    fn retry(self) {
        self.change(|door| door.retry(page_now_ms()));
    }

    /// The page's own window is closed. The group stays, and the button of
    /// the list or the sign opens it again. That window said nothing of a
    /// connection that dropped meanwhile, so it is told now.
    pub fn cancel(self) {
        self.change(GroupDoor::cancel);
        let mut unsaid = None;
        self.page.groups.update(|groups| unsaid = groups.dismiss());
        if let Some(notice) = unsaid {
            self.page.tell.run(notice);
        }
    }

    /// `?group=load-…`: the page's own window, with no download.
    #[cfg(debug_assertions)]
    pub fn show(self, window: Window) {
        self.door.set(GroupDoor::made_up(window));
    }

    /// Asks the door what a change calls for, and does it.
    fn change(self, change: impl FnOnce(&mut GroupDoor) -> Vec<Act>) {
        // Only when the door is free again: the program may answer a message
        // before it returns, and that comes back here.
        for act in self.door.try_update(change).unwrap_or_default() {
            self.run(act);
        }
    }

    // Book ch. 6 (match): one arm for each thing the door may ask for.
    fn run(self, act: Act) {
        match act {
            Act::File(step) => self.step(step),
            Act::Send(message) => self.send(&message),
            Act::Press(press) => self.pressed(press),
            Act::Draw(face) => self.draw(&face),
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
            Step::Forget => panel_load::forget(Program::Group),
            Step::FocusDialog => LOOK.focus(),
            // `Open` comes as a message of its own, and the groups say when a
            // window closes. The page gives the focus back as it does for the
            // lessons (`app.rs`).
            Step::Open | Step::Escape | Step::Close | Step::FocusBack => {}
        }
    }

    /// A button of the open window: a request to the server, or another
    /// window. The change of the groups that follows goes back to the
    /// program.
    fn pressed(self, press: Press) {
        let Page { groups, send, .. } = self.page;
        match press {
            Press::Join(group) => request(groups, send, |g| g.join(group)),
            Press::Start => request(groups, send, Groups::start),
            Press::Leave => request(groups, send, Groups::leave),
            Press::Remove => request(groups, send, Groups::remove),
            Press::ShowSign(group) => groups.update(|g| g.show_sign(group)),
            Press::AskRemove(player) => groups.update(|g| g.ask_remove(player)),
            Press::Close => groups.update(Groups::close),
            Press::Chat => self.page.chat.run(()),
        }
    }

    /// Draws a face in the canvas that the program made. It is gone if its
    /// window closed meanwhile.
    fn draw(self, face: &Face) {
        let canvas = document().get_element_by_id(&face.canvas);
        if let Some(canvas) = canvas.and_then(|el| el.dyn_into::<HtmlCanvasElement>().ok()) {
            let size = (face.width, face.height);
            self.page
                .draw
                .with_value(|draw| draw(&canvas, &face.look, size, face.zoom));
        }
    }

    fn download(self, load: u32) {
        spawn_local(async move {
            let wanted = move || self.door.with_untracked(|door| door.is_current(load));
            let said =
                move |text: String| self.change(|door| door.said(load, group_link::read(&text)));
            let loaded = panel_load::download(Program::Group, load, wanted, said);
            if loaded.await.is_err() {
                self.change(|door| door.broke(load));
            }
        });
    }

    fn send(self, message: &ToPanel) {
        let text = group_link::write(message);
        if let Err(load) = panel_load::tell(Program::Group, &text) {
            self.change(|door| door.broke(load));
        }
    }
}

/// The page's own window while there is no program to show the group.
#[component]
pub fn GroupLoadWindow(
    lang: RwSignal<Lang>,
    panel: GroupPanel,
    #[prop(into)] unsent: Signal<bool>,
) -> impl IntoView {
    let state = Signal::derive(move || panel.door.with(GroupDoor::window));
    view! {
        <LoadWindow lang=lang look=LOOK state=state unsent=unsent
            on_close=Callback::new(move |()| panel.cancel())
            on_retry=Callback::new(move |()| panel.retry()) />
    }
}
