//! The page's side of the moderation panel (M9): [`ModPanel`], which carries
//! out what `panel_door.rs` decides, and the window shown while the panel's
//! program is on its way, or when it did not come (`ui/load_window.rs`). The
//! panel itself is another program (`panel.rs`), downloaded by
//! `panel_load.rs`.

use std::rc::Rc;
use std::time::Duration;

use lambdaria_shared::content::Track as ContentTrack;
use lambdaria_shared::lesson::Outline;
use lambdaria_shared::moderation::Role;
use leptos::html;
use leptos::prelude::*;
use leptos::task::spawn_local;

use crate::api::{self, Me, MeAnswer, api_base};
use crate::file_door::{LIMIT_MS, Window};
use crate::i18n::Lang;
use crate::net::SERVER_URL;
use crate::panel_door::{Act, PanelDoor, Player};
use crate::panel_link::{self, IslandName, LessonName, ToPanel};
use crate::panel_load::{self, Program};
use crate::sanction::Ban;
use crate::ui::account_menu::Account;
use crate::ui::catalog::Load;
use crate::ui::chat::page_now_ms;
use crate::ui::icon::Icon;
use crate::ui::load_window::{LoadWindow, Look};
use crate::ui::toast::{Toast, Toasts};

/// How the page's own window looks before the panel is there.
pub const LOOK: Look = Look {
    title: "mod-title",
    icon: Icon::Shield,
    dialog_id: "mod-load",
    title_id: "mod-load-title",
    state_id: "mod-load-state",
};

/// What the page knows and the panel needs, and where its notices go.
#[derive(Clone, Copy)]
pub struct Page {
    pub lang: RwSignal<Lang>,
    pub account: RwSignal<Option<Account>>,
    pub ban: RwSignal<Ban>,
    pub outline: RwSignal<Load<Rc<Outline>>, LocalStorage>,
    pub toast: RwSignal<Toasts>,
    /// Where the focus goes when the panel closes: the menu that opened it is
    /// gone.
    pub account_button: NodeRef<html::Button>,
}

/// The way into the moderation panel, for `app.rs`.
#[derive(Clone, Copy)]
pub struct ModPanel {
    door: RwSignal<PanelDoor>,
    /// The role of the account that plays, as the server told.
    role: RwSignal<Option<Role>>,
    player: Memo<Player>,
    page: Page,
}

impl ModPanel {
    pub fn new(page: Page) -> ModPanel {
        let role = RwSignal::new(None::<Role>);
        let player = Memo::new(move |_| Player {
            role: role.get(),
            guest: page.account.with(Option::is_none),
            banned: page.ban.with(Ban::is_banned),
        });
        let panel = ModPanel {
            door: RwSignal::new(PanelDoor::default()),
            role,
            player,
            page,
        };
        // The panel is another program and sees none of these signals: it is
        // told of each change.
        Effect::new(move |_| {
            let lang = page.lang.get();
            panel.tell(ToPanel::Lang { lang });
        });
        Effect::new(move |_| {
            page.outline.track();
            let (islands, lessons) = (panel.islands(), panel.lessons());
            panel.tell(ToPanel::Islands { islands, lessons });
        });
        // Only when it ends: the value before is what the last run returned.
        Effect::new(move |before: Option<bool>| {
            let may = player.get().may_open();
            if before == Some(true) && !may {
                panel.change(PanelDoor::barred);
            }
            may
        });
        panel
    }

    /// Whether the account menu shows "Moderation".
    pub fn may_open(self) -> bool {
        self.player.get().may_open()
    }

    /// Whether one of the two windows is over the game.
    pub fn is_open(self) -> bool {
        self.window().is_open()
    }

    /// Whether a new page would lose something written in the panel.
    pub fn holds_writing(self) -> bool {
        let player = self.player.get();
        self.door.with(|door| door.holds_writing(player))
    }

    fn window(self) -> Window {
        self.door.with(PanelDoor::window)
    }

    /// "Moderation" was pressed in the account menu.
    pub fn press(self) {
        let player = self.player.get_untracked();
        self.change(|door| door.press(player, page_now_ms()));
    }

    fn retry(self) {
        let player = self.player.get_untracked();
        self.change(|door| door.retry(player, page_now_ms()));
    }

    fn cancel(self) {
        self.change(PanelDoor::cancel);
    }

    pub fn escape(self) {
        self.change(PanelDoor::escape);
    }

    /// The server told who plays.
    pub fn signed_in(self, me: &Me) {
        let now = self.role.get_untracked();
        let role = self
            .door
            .with_untracked(|door| door.role_after(now, &me.login, me.role, me.needs_terms));
        self.role.set(role);
        self.change(|door| door.signed_in(&me.login, role));
    }

    /// Another tab of the account plays now.
    pub fn taken_over(self) {
        self.change(PanelDoor::taken_over);
    }

    /// The account menu opens.
    pub fn look_again(self) {
        self.change(|door| door.look_again());
    }

    /// `?moderation=`: plays with `role`, whatever the server says.
    #[cfg(debug_assertions)]
    pub fn play_with(self, role: Role) {
        self.role.set(Some(role));
    }

    /// `?moderation=load-…`: the page's own window, with no download.
    #[cfg(debug_assertions)]
    pub fn show(self, window: Window) {
        self.door.set(PanelDoor::made_up(window));
    }

    /// Asks the door what a change calls for, and does it.
    fn change(self, change: impl FnOnce(&mut PanelDoor) -> Vec<Act>) {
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
            Act::Load(load) => self.download(load),
            Act::Timer => set_timeout(
                move || self.door.update(|door| door.tick(page_now_ms())),
                // A little later, so the limit is surely past.
                Duration::from_millis(LIMIT_MS as u64 + 50),
            ),
            Act::Open => {
                // Only an account with a role opens the door.
                let role = self.role.get_untracked();
                let login = self.page.account.with_untracked(|account| {
                    let account = account.as_ref()?;
                    Some(account.login.clone())
                });
                if let (Some(role), Some(login)) = (role, login) {
                    self.send(&ToPanel::Open {
                        lang: self.page.lang.get_untracked(),
                        login,
                        role,
                        islands: self.islands(),
                        lessons: self.lessons(),
                    });
                }
            }
            Act::Send(message) => self.send(&message),
            Act::Forget => panel_load::forget(Program::Moderation),
            Act::FocusDialog => LOOK.focus(),
            Act::FocusAccount => {
                if let Some(button) = self.page.account_button.get_untracked() {
                    let _ = button.focus();
                }
            }
            Act::Notice(notice) => self
                .page
                .toast
                .update(|toasts| toasts.show(Toast::Moderation(notice))),
            Act::HideEntry => self.role.set(None),
            Act::AskWho => spawn_local(async move {
                if let Ok(MeAnswer::SignedIn(me)) = api::get_me(&api_base(SERVER_URL)).await {
                    self.signed_in(&me);
                }
            }),
        }
    }

    fn download(self, load: u32) {
        spawn_local(async move {
            let wanted = move || self.door.with_untracked(|door| door.is_current(load));
            let said =
                move |text: String| self.change(|door| door.said(load, panel_link::read(&text)));
            let loaded = panel_load::download(Program::Moderation, load, wanted, said);
            if loaded.await.is_err() {
                self.change(|door| door.broke(load));
            }
        });
    }

    fn send(self, message: &ToPanel) {
        if let Err(load) = panel_load::tell(Program::Moderation, &panel_link::write(message)) {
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

    /// The titles of the lessons, once the outline is here.
    fn lessons(self) -> Vec<LessonName> {
        self.page.outline.with_untracked(|outline| match outline {
            Load::Ready(outline) => lesson_names(outline, None),
            _ => Vec::new(),
        })
    }
}

/// The title of every master's lesson, as a player on `track` sees it. The
/// moderation panel shows the one of no track.
pub(super) fn lesson_names(outline: &Outline, track: Option<ContentTrack>) -> Vec<LessonName> {
    outline
        .tracks
        .iter()
        .flat_map(|track| &track.islands)
        .flat_map(|island| &island.masters)
        .map(|master| LessonName {
            master: master.id.clone(),
            title: master.title_for(track).to_string(),
        })
        .collect()
}

/// The names the panels show for the islands.
pub(super) fn island_names(outline: &Outline) -> Vec<IslandName> {
    // Book ch. 13 (iterators): `flat_map` makes one list of the islands of
    // every track.
    outline
        .tracks
        .iter()
        .flat_map(|track| &track.islands)
        .map(|island| IslandName {
            island: island.island.clone(),
            name: island.name.clone(),
        })
        .collect()
}

/// The page's own window while there is no panel to show.
#[component]
pub fn PanelWindow(
    lang: RwSignal<Lang>,
    panel: ModPanel,
    #[prop(into)] unsent: Signal<bool>,
) -> impl IntoView {
    view! {
        <LoadWindow lang=lang look=LOOK state=Signal::derive(move || panel.window()) unsent=unsent
            on_close=Callback::new(move |()| panel.cancel())
            on_retry=Callback::new(move |()| panel.retry()) />
    }
}

#[cfg(test)]
mod tests {
    use lambdaria_shared::content::{IslandRef, MasterId, Track};
    use lambdaria_shared::lesson::{IslandOutline, MasterOutline, TrackOutline};

    use super::*;

    #[test]
    fn the_panel_gets_the_name_of_every_island() {
        let island = |track, id: &str, name: &str| IslandOutline {
            island: IslandRef::new(track, id).unwrap(),
            order: 1,
            name: name.to_string(),
            intro: String::new(),
            masters: Vec::new(),
            bosses: Vec::new(),
        };
        let track = |track, islands| TrackOutline {
            track,
            name: String::new(),
            islands,
        };
        let outline = Outline {
            version: 1,
            tracks: vec![
                track(Track::Python, vec![island(Track::Python, "one", "Um")]),
                track(Track::Rust, Vec::new()),
                track(
                    Track::Java,
                    vec![
                        island(Track::Java, "two", "Dois"),
                        island(Track::Java, "three", "Três"),
                    ],
                ),
            ],
        };
        let names: Vec<_> = island_names(&outline)
            .into_iter()
            .map(|named| (named.island.to_string(), named.name))
            .collect();
        let expected = [
            ("python/one", "Um"),
            ("java/two", "Dois"),
            ("java/three", "Três"),
        ];
        assert_eq!(
            names,
            expected.map(|(id, name)| (id.to_string(), name.to_string()))
        );
    }

    #[test]
    fn the_panel_gets_the_title_of_every_lesson() {
        let master = |id: &str, title: &str| MasterOutline {
            id: MasterId::new(id).unwrap(),
            title: title.to_string(),
            track_titles: Default::default(),
            npc: String::new(),
            npc_look: None,
            required_chapters: 1,
            has_extra: false,
            techniques: Vec::new(),
        };
        let track = |track, masters| TrackOutline {
            track,
            name: String::new(),
            islands: vec![IslandOutline {
                island: IslandRef::new(track, "one").unwrap(),
                order: 1,
                name: String::new(),
                intro: String::new(),
                masters,
                bosses: Vec::new(),
            }],
        };
        let outline = Outline {
            version: 1,
            tracks: vec![
                track(Track::Python, vec![master("paper-boats", "Paper boats")]),
                track(
                    Track::Java,
                    vec![
                        master("tin-kites", "Tin kites"),
                        master("glass-drums", "Glass drums"),
                    ],
                ),
            ],
        };
        let titles: Vec<_> = lesson_names(&outline, None)
            .into_iter()
            .map(|named| (named.master, named.title))
            .collect();
        let expected = [
            ("paper-boats", "Paper boats"),
            ("tin-kites", "Tin kites"),
            ("glass-drums", "Glass drums"),
        ];
        assert_eq!(
            titles,
            expected.map(|(id, title)| (MasterId::new(id).unwrap(), title.to_string()))
        );
    }
}
