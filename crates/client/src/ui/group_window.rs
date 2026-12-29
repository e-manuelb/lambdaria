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
use wasm_bindgen::JsCast;
use web_sys::HtmlCanvasElement;

use crate::file_door::{LIMIT_MS, Step};
use crate::group_door::{Act, GroupDoor};
use crate::group_link::{self, Face, Press, ToPanel};
use crate::i18n::Lang;
use crate::panel_load::{self, Program};
use crate::study::group::{Groups, Notice, Screen};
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

/// The key of the title: the player's own group is on its way, or the signs of
/// the arena.
fn title_of(screen: Option<&Screen>) -> &'static str {
    match screen {
        Some(Screen::Lobby | Screen::Removing(_) | Screen::Lost(_)) => "group-own-title",
        Some(Screen::List | Screen::Card(_)) | None => LOOK.title,
    }
}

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

/// A change of the door, which gives what to do next.
// Book ch. 20 (type aliases): a short name for a long type. `'a` is how long
// the change may borrow what it uses.
type Change<'a> = Box<dyn FnOnce(&mut GroupDoor) -> Vec<Act> + 'a>;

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
        Effect::new(move |_| {
            let view = with_outline(page.outline, |outline| {
                page.groups.with(|groups| view_of(groups, outline))
            });
            // What the open window does not show stops here.
            if !panel.door.with_untracked(|door| door.shows(&view)) {
                panel.change(|door| door.show(view, page_now_ms()));
            }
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

    /// The page's own window is closed ([`GroupDoor::cancel`]).
    pub fn cancel(self) {
        let groups = self.page.groups;
        self.change(|door| {
            groups
                .try_update(|groups| door.cancel(groups))
                .unwrap_or_default()
        });
    }

    /// `?group=load-…`: the page's own window, with no download.
    #[cfg(debug_assertions)]
    pub fn show(self, window: crate::file_door::Window) {
        self.door.set(GroupDoor::made_up(window));
    }

    /// Asks the door what a change calls for, and does it.
    fn change(self, change: impl FnOnce(&mut GroupDoor) -> Vec<Act>) {
        self.carry_out(Box::new(change));
    }

    // Book ch. 18 (trait objects): `dyn` makes this one function for every
    // change. With `impl` the compiler writes a copy for each closure, and the
    // page is a file that every player downloads.
    fn carry_out(self, change: Change<'_>) {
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
            Act::Tell(notice) => self.page.tell.run(notice),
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
        // The only one that is not about the groups.
        if press == Press::Chat {
            return self.page.chat.run(());
        }
        request(self.page.groups, self.page.send, &|g| {
            match press {
                Press::Join(group) => return g.join(group),
                Press::Start => return g.start(),
                Press::Leave => return g.leave(),
                Press::Remove => return g.remove(),
                Press::ShowSign(group) => g.show_sign(group),
                Press::AskRemove(player) => g.ask_remove(player),
                Press::Close => g.close(),
                Press::Chat => {}
            }
            // Only another window: the server hears nothing.
            None
        });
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
        panel_load::download(
            Program::Group,
            load,
            Box::new(move || self.door.with_untracked(|door| door.is_current(load))),
            Box::new(move |text: String| {
                self.change(|door| door.said(load, group_link::read(&text)))
            }),
            Box::new(move || self.change(|door| door.broke(load))),
        );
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
    let title = Signal::derive(move || panel.page.groups.with(|g| title_of(g.screen())));
    view! {
        <LoadWindow lang=lang look=LOOK title=title state=state unsent=unsent
            on_close=Callback::new(move |()| panel.cancel())
            on_retry=Callback::new(move |()| panel.retry()) />
    }
}

#[cfg(test)]
mod tests {
    use lambdaria_shared::protocol::{GroupId, PlayerId};

    use super::*;
    use crate::i18n::t;

    #[test]
    fn the_players_own_group_has_a_title_of_its_own() {
        for screen in [Screen::Lobby, Screen::Removing(PlayerId(2))] {
            let title = title_of(Some(&screen));
            assert_eq!(t(Lang::Pt, title), "Grupo");
            assert_eq!(t(Lang::En, title), "Group");
        }
        for screen in [Some(Screen::List), Some(Screen::Card(GroupId(1))), None] {
            let title = title_of(screen.as_ref());
            assert_eq!(t(Lang::Pt, title), "Grupos nesta arena");
            assert_eq!(t(Lang::En, title), "Groups in this arena");
        }
    }
}
