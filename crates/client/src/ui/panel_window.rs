//! The page's side of the moderation panel (M9): the window shown while the
//! panel's program is on its way, or when it did not come, and [`ModPanel`],
//! which carries out what `panel_door.rs` decides. The panel itself is
//! another program (`panel.rs`), downloaded by `panel_load.rs`.
//!
//! The window looks like the panel's own, so nothing jumps when it arrives:
//! approved reference `briefs/m9-moderation/carga`. It uses the styles of
//! `report.css` and `moderation.css`.

use std::rc::Rc;
use std::time::Duration;

use lambdaria_shared::lesson::Outline;
use lambdaria_shared::moderation::Role;
use leptos::html;
use leptos::prelude::*;
use leptos::task::spawn_local;
use wasm_bindgen::JsCast;
use web_sys::HtmlElement;

use crate::api::{self, Me, MeAnswer, api_base};
use crate::i18n::{Lang, t};
use crate::net::SERVER_URL;
use crate::panel_door::{Act, LIMIT_MS, PanelDoor, Player, Why, Window};
use crate::panel_link::{self, IslandName, ToPanel};
use crate::panel_load;
use crate::sanction::Ban;
use crate::ui::account_menu::Account;
use crate::ui::catalog::Load;
use crate::ui::chat::page_now_ms;
use crate::ui::icon::Icon;
use crate::ui::parts::{Button, EmptyState, Mark, Panel, TitleBar};
use crate::ui::sanction::keep_keys;
use crate::ui::toast::{Toast, Toasts};

/// The ids of the window, of its title and of what it says. The panel's own are
/// others, as for a moment both windows may be on the page.
const DIALOG_ID: &str = "mod-load";
const TITLE_ID: &str = "mod-load-title";
const STATE_ID: &str = "mod-load-state";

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
            let islands = panel.islands();
            panel.tell(ToPanel::Islands { islands });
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
                    });
                }
            }
            Act::Send(message) => self.send(&message),
            Act::Forget => panel_load::forget(),
            // After the page has drawn the change.
            Act::FocusDialog => request_animation_frame(|| {
                let dialog = document().get_element_by_id(DIALOG_ID);
                if let Some(dialog) = dialog.and_then(|el| el.dyn_into::<HtmlElement>().ok()) {
                    let _ = dialog.focus();
                }
            }),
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
            if panel_load::download(load, wanted, said).await.is_err() {
                self.change(|door| door.broke(load));
            }
        });
    }

    fn send(self, message: &ToPanel) {
        if let Err(load) = panel_load::tell(message) {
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

fn island_names(outline: &Outline) -> Vec<IslandName> {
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

/// The page's own window, over a veil, while there is no panel to show.
/// `unsent`: a text waits in the chat's field, and a new page would lose it.
#[component]
pub fn PanelWindow(
    lang: RwSignal<Lang>,
    panel: ModPanel,
    #[prop(into)] unsent: Signal<bool>,
) -> impl IntoView {
    // Rebuilt only when it opens or closes: what it says changes inside it,
    // so the focus stays where it is.
    let drawn = Memo::new(move |_| panel.window().is_the_pages());
    let why = Memo::new(move |_| match panel.window() {
        Window::Failed(why) => Some(why),
        _ => None,
    });
    let on_close = Callback::new(move |()| panel.cancel());
    let on_retry = Callback::new(move |()| panel.retry());
    // Only when the player asks: a page never loads itself again.
    let on_reload = Callback::new(|()| {
        let _ = window().location().reload();
    });
    move || {
        drawn.get().then(|| {
            // The window has the focus from the first moment, so no key
            // reaches the game.
            let dialog = NodeRef::<html::Div>::new();
            dialog.on_load(|dialog| {
                let _ = dialog.focus();
            });
            view! {
                <div class="report-veil" on:click=move |_| on_close.run(())></div>
                <div class="report">
                    <div class="report-box mod-wide" id=DIALOG_ID role="dialog" aria-modal="true"
                        aria-labelledby=TITLE_ID aria-describedby=STATE_ID tabindex="-1"
                        node_ref=dialog on:keydown=|e| keep_keys(&e)>
                        <Panel>
                            <Inside lang=lang why=why unsent=unsent on_close=on_close
                                on_retry=on_retry on_reload=on_reload />
                        </Panel>
                    </div>
                </div>
            }
        })
    }
}

/// What the window says. `why` is `None` while the panel is on its way.
#[component]
fn Inside(
    lang: RwSignal<Lang>,
    #[prop(into)] why: Signal<Option<Why>>,
    unsent: Signal<bool>,
    on_close: Callback<()>,
    on_retry: Callback<()>,
    on_reload: Callback<()>,
) -> impl IntoView {
    let label = move |key: &'static str| Signal::derive(move || t(lang.get(), key));
    let text = move |key: &'static str| move || t(lang.get(), key);
    let state = move || match why.get() {
        None => view! {
            <EmptyState mark=Mark::Loading>{text("account-hidden-loading")}</EmptyState>
        }
        .into_any(),
        Some(Why::Slow | Why::Broken) => view! {
            <EmptyState mark=Mark::Icon(Icon::Offline)>{text("mod-panel-failed")}</EmptyState>
        }
        .into_any(),
        Some(Why::OtherVersion) => view! {
            <EmptyState mark=Mark::Icon(Icon::Info)>
                {text("status-must-reload")}
                {move || unsent.get().then(|| view! {
                    <p class="report-small">{text("mod-panel-draft-lost")}</p>
                })}
            </EmptyState>
        }
        .into_any(),
    };
    let button = move || {
        let (key, on_press) = match why.get()? {
            Why::Slow | Why::Broken => ("lessons-retry", on_retry),
            Why::OtherVersion => ("mod-panel-reload", on_reload),
        };
        Some(view! {
            <div class="mod-again">
                <Button label=label(key) icon=Icon::Again on_press=on_press />
            </div>
        })
    };
    view! {
        <TitleBar title=label("mod-title") icon=Icon::Shield id=TITLE_ID
            close_label=label("dialog-close") on_close=on_close />
        <div class="ui-scroll report-body">
            // Always on the page: a screen reader reads a change inside a
            // status, not a status that has just come.
            <div role="status" id=STATE_ID>{state}</div>
            {button}
        </div>
    }
}

#[cfg(test)]
mod tests {
    use lambdaria_shared::content::{IslandRef, Track};
    use lambdaria_shared::lesson::{IslandOutline, TrackOutline};

    use super::*;

    fn html(lang: Lang, why: Option<Why>, unsent: bool) -> String {
        let owner = Owner::new();
        owner.set();
        let nothing = Callback::new(|()| ());
        view! {
            <Inside lang=RwSignal::new(lang) why=Signal::derive(move || why)
                unsent=Signal::derive(move || unsent) on_close=nothing on_retry=nothing
                on_reload=nothing />
        }
        .to_html()
    }

    const EVERY_WHY: [Option<Why>; 4] = [
        None,
        Some(Why::Slow),
        Some(Why::Broken),
        Some(Why::OtherVersion),
    ];

    #[test]
    fn each_state_says_its_text_and_has_its_button() {
        let texts = [
            (
                Lang::Pt,
                "Não deu para carregar o painel.",
                "Tentar de novo",
                "O jogo foi atualizado. Recarregue a página.",
                "Recarregar a página",
            ),
            (
                Lang::En,
                "Could not load the panel.",
                "Try again",
                "The game was updated. Please reload the page.",
                "Reload the page",
            ),
        ];
        for (lang, failed, retry, updated, reload) in texts {
            for why in EVERY_WHY {
                let html = html(lang, why, false);
                let broke = matches!(why, Some(Why::Slow | Why::Broken));
                let other = why == Some(Why::OtherVersion);
                for (text, shown) in [
                    (t(lang, "account-hidden-loading").as_str(), why.is_none()),
                    (failed, broke),
                    // Another version comes again however often it is asked
                    // for, so there it is never offered.
                    (retry, broke),
                    (updated, other),
                    (reload, other),
                ] {
                    assert_eq!(
                        html.contains(text),
                        shown,
                        "{lang:?} {why:?} {text}: {html}"
                    );
                }
                // The title, and the way out.
                assert!(html.contains(&t(lang, "mod-title")), "{html}");
                assert!(html.contains(&t(lang, "dialog-close")), "{html}");
            }
        }
    }

    #[test]
    fn a_new_page_warns_of_an_unsent_text_only_when_there_is_one() {
        for lang in [Lang::Pt, Lang::En] {
            for why in EVERY_WHY {
                for unsent in [false, true] {
                    let warned = html(lang, why, unsent).contains(&t(lang, "mod-panel-draft-lost"));
                    let expected = unsent && why == Some(Why::OtherVersion);
                    assert_eq!(warned, expected, "{lang:?} {why:?} {unsent}");
                }
            }
        }
    }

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
}
