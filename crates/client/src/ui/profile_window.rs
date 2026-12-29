//! The page's side of the profile: [`ProfilePanel`], which carries out what
//! `profile_door.rs` decides, and the window shown while the profile's program
//! is on its way, or when it did not come (`ui/load_window.rs`). The profile
//! itself is another program (`profile.rs`), downloaded by `panel_load.rs`.

use std::rc::Rc;
use std::time::Duration;

use lambdaria_shared::build::BuildProfile;
use lambdaria_shared::content::Track as ContentTrack;
use lambdaria_shared::lesson::Outline;
use lambdaria_shared::protocol::Look as Character;
use leptos::html;
use leptos::prelude::*;
use leptos::task::spawn_local;

use crate::file_door::{LIMIT_MS, Step, Window};
use crate::i18n::Lang;
use crate::my_reports::MyReports;
use crate::panel_load::{self, Program};
use crate::profile_door::{Act, ProfileDoor};
use crate::profile_link::{self, Names, Opening, ToPanel, Why};
use crate::scene;
use crate::storage::Browser;
use crate::theme::{self, Choice};
use crate::ui::account_menu::Account;
use crate::ui::catalog::Load;
use crate::ui::chat::page_now_ms;
use crate::ui::entry::Notice;
use crate::ui::icon::Icon;
use crate::ui::load_window::{LoadWindow, Look};
use crate::ui::panel_window::{island_names, lesson_names};
use crate::ui::profile::{Path, ReportsState, undo_toast};
use crate::ui::toast::Toasts;

/// How the page's own window looks before the profile is there.
pub const LOOK: Look = Look {
    title: "account-title",
    icon: Icon::Person,
    dialog_id: "profile-load",
    title_id: "profile-load-title",
    state_id: "profile-load-state",
};

/// What the page knows and the profile needs, and where its news go.
#[derive(Clone, Copy)]
pub struct Page {
    pub lang: RwSignal<Lang>,
    pub account: RwSignal<Option<Account>>,
    /// The colours the player chose. They also draw the canvas, so the page
    /// is the one that changes them.
    pub choice: RwSignal<Choice>,
    /// The account's own track, and how far it is.
    pub track: RwSignal<Option<ContentTrack>>,
    pub path: Memo<Option<Load<Path>>>,
    /// The account's own build profile, read from its project screen.
    pub project: Memo<Option<BuildProfile>>,
    pub moderates: Memo<bool>,
    /// The page only reads its count of news.
    pub reports: ReportsState,
    /// The saved look, as the room says it.
    pub look: RwSignal<Option<Character>>,
    pub outline: RwSignal<Load<Rc<Outline>>, LocalStorage>,
    pub toast: RwSignal<Toasts>,
    /// Where the focus goes when the profile closes.
    pub account_button: NodeRef<html::Button>,
}

/// What the profile asks of the rest of the page.
#[derive(Clone, Copy)]
pub struct Orders {
    /// To the entry screen, with this notice.
    pub leave: Callback<Notice>,
    pub open_moderation: Callback<()>,
    /// Answers to reports were read: `/me` has another count.
    pub reports_read: Callback<()>,
}

/// The way into the profile, for `app.rs`.
#[derive(Clone, Copy)]
pub struct ProfilePanel {
    door: RwSignal<ProfileDoor>,
    page: Page,
    orders: StoredValue<Option<Orders>>,
}

impl ProfilePanel {
    pub fn new(page: Page) -> ProfilePanel {
        let panel = ProfilePanel {
            door: RwSignal::new(ProfileDoor::default()),
            page,
            orders: StoredValue::new(None),
        };
        // The profile is another program and sees none of these signals: it is
        // told of each change. Of the colours it is told in `paint`.
        Effect::new(move |_| {
            let lang = page.lang.get();
            panel.tell(ToPanel::Lang { lang });
        });
        Effect::new(move |_| {
            let path = page.path.get();
            panel.tell(ToPanel::Path { path });
        });
        Effect::new(move |_| {
            let project = page.project.get();
            panel.tell(ToPanel::Project { project });
        });
        Effect::new(move |_| {
            let moderates = page.moderates.get();
            panel.tell(ToPanel::Moderates { moderates });
        });
        Effect::new(move |_| {
            let news = page.reports.news();
            panel.tell(ToPanel::News { news });
        });
        Effect::new(move |_| {
            if let Some(look) = page.look.get() {
                panel.tell(ToPanel::Look { look });
            }
        });
        Effect::new(move |_| {
            let names = page
                .outline
                .with(|outline| names(outline, page.track.get()));
            panel.tell(ToPanel::Names { names });
        });
        panel
    }

    /// Who carries out what the profile asks. The app makes these callbacks
    /// after the panel, whose door they use.
    pub fn listen(self, orders: Orders) {
        self.orders.set_value(Some(orders));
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
        self.door.with(ProfileDoor::window)
    }

    /// The account button.
    pub fn press(self) {
        let may = self.page.account.with_untracked(Option::is_some);
        self.change(|door| door.press(may, page_now_ms()));
    }

    fn retry(self) {
        self.change(|door| door.retry(page_now_ms()));
    }

    fn cancel(self) {
        self.change(ProfileDoor::cancel);
    }

    pub fn escape(self) {
        self.change(ProfileDoor::escape);
    }

    /// The server told who plays.
    pub fn signed_in(self, login: &str) {
        self.change(|door| door.signed_in(login));
    }

    /// Something else has the screen now.
    pub fn leave(self) {
        self.change(ProfileDoor::leave);
    }

    /// `?profile=load-…`: the page's own window, with no download.
    #[cfg(debug_assertions)]
    pub fn show(self, window: Window) {
        self.door.set(ProfileDoor::made_up(window));
    }

    /// Asks the door what a change calls for, and does it.
    fn change(self, change: impl FnOnce(&mut ProfileDoor) -> Vec<Act>) {
        // Only when the door is free again: the profile may answer a message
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
        let orders = self.orders.get_value();
        match act {
            Act::File(step) => self.step(step),
            Act::Send(message) => self.send(&message),
            Act::Theme(picked) => self.paint(picked),
            Act::Undone { hidden, name } => {
                self.page
                    .toast
                    .update(|toasts| toasts.show(undo_toast(hidden, name)));
            }
            Act::Leave(why) => {
                if let Some(orders) = orders {
                    orders.leave.run(notice(why));
                }
            }
            Act::Moderation => {
                if let Some(orders) = orders {
                    orders.open_moderation.run(());
                }
            }
            Act::ReportsRead => {
                self.page.reports.reports.update(MyReports::read_now);
                if let Some(orders) = orders {
                    orders.reports_read.run(());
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
            Step::Forget => panel_load::forget(Program::Profile),
            Step::FocusDialog => LOOK.focus(),
            Step::FocusBack => {
                if let Some(button) = self.page.account_button.get_untracked() {
                    let _ = button.focus();
                }
            }
        }
    }

    fn open(self) {
        let page = self.page;
        // The button is only there for an account.
        let Some(Account { name, login }) = page.account.get_untracked() else {
            return;
        };
        let track = page.track.get_untracked();
        let opening = Opening {
            lang: page.lang.get_untracked(),
            name,
            login,
            choice: page.choice.get_untracked(),
            path: page.path.get_untracked(),
            project: page.project.get_untracked(),
            moderates: page.moderates.get_untracked(),
            news: page.reports.reports.with_untracked(MyReports::news),
            look: page.look.get_untracked(),
            calm: scene::reduced_motion(),
            names: page.outline.with_untracked(|outline| names(outline, track)),
        };
        self.send(&ToPanel::Open {
            opening: Box::new(opening),
        });
    }

    /// New colours, for the page and its canvas. The profile hears whether
    /// the browser kept them for the next visit.
    fn paint(self, picked: Choice) {
        let kept = theme::choose(self.page.choice, picked, &mut Browser::open());
        self.tell(ToPanel::Theme {
            choice: picked,
            kept: kept.is_ok(),
        });
    }

    fn download(self, load: u32) {
        spawn_local(async move {
            let wanted = move || self.door.with_untracked(|door| door.is_current(load));
            let said =
                move |text: String| self.change(|door| door.said(load, profile_link::read(&text)));
            let loaded = panel_load::download(Program::Profile, load, wanted, said);
            if loaded.await.is_err() {
                self.change(|door| door.broke(load));
            }
        });
    }

    fn send(self, message: &ToPanel) {
        let text = profile_link::write(message);
        if let Err(load) = panel_load::tell(Program::Profile, &text) {
            self.change(|door| door.broke(load));
        }
    }
}

/// What the entry screen says when the session ended this way.
fn notice(why: Why) -> Notice {
    match why {
        Why::Expired => Notice::Expired,
        Why::SignedOut => Notice::SignedOut,
        Why::Deleted => Notice::Deleted,
    }
}

/// The names that a report may speak of, once the outline is here, as a player
/// on `track` sees them.
fn names(outline: &Load<Rc<Outline>>, track: Option<ContentTrack>) -> Names {
    match outline {
        Load::Ready(outline) => Names {
            islands: island_names(outline),
            lessons: lesson_names(outline, track),
        },
        _ => Names::default(),
    }
}

/// The page's own window while there is no profile to show.
#[component]
pub fn ProfileWindow(
    lang: RwSignal<Lang>,
    panel: ProfilePanel,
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
    use lambdaria_shared::content::{IslandRef, MasterId};
    use lambdaria_shared::lesson::{IslandOutline, MasterOutline, TrackOutline};

    use super::*;

    #[test]
    fn a_lesson_is_named_by_its_master() {
        let master = |id: &str| MasterId::new(id).unwrap();
        let outline = Outline {
            version: 1,
            tracks: vec![TrackOutline {
                track: ContentTrack::Python,
                name: String::new(),
                islands: vec![IslandOutline {
                    island: IslandRef::new(ContentTrack::Python, "one").unwrap(),
                    order: 1,
                    name: String::new(),
                    intro: String::new(),
                    masters: vec![MasterOutline {
                        id: master("paper-boats"),
                        title: "Paper boats".to_string(),
                        track_titles: [(ContentTrack::Python, "Folded boats".to_string())].into(),
                        npc: String::new(),
                        npc_look: None,
                        required_chapters: 1,
                        has_extra: false,
                        techniques: Vec::new(),
                    }],
                    bosses: Vec::new(),
                }],
            }],
        };
        let outline = Load::Ready(Rc::new(outline));
        let title = |name, track| {
            let lessons = names(&outline, track).lessons;
            let found = lessons
                .into_iter()
                .find(|named| named.master == master(name));
            found.map(|named| named.title)
        };
        let python = title("paper-boats", Some(ContentTrack::Python));
        assert_eq!(python.as_deref(), Some("Folded boats"));
        let guest = title("paper-boats", None);
        assert_eq!(guest.as_deref(), Some("Paper boats"));
        assert_eq!(title("tin-kites", None), None);
        // The outline is still on its way.
        assert_eq!(names(&Load::Loading, None), Names::default());
    }
}
