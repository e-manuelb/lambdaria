//! The moderation panel as a program of its own (`bin/moderation.rs`): it
//! draws itself in an element the page keeps for it, and talks to the page
//! with the messages of `panel_link.rs`. What it shows is in
//! `ui/moderation/`.
//!
//! The program has its own memory. It shares with the page the HTML document,
//! the styles and the cookie, and no Rust value.

use std::cell::Cell;

use lambdaria_shared::moderation::Role;
use leptos::mount::mount_to;
use leptos::prelude::*;
use web_sys::js_sys::Function;

use crate::i18n::{self, Lang};
use crate::mod_common::Named;
use crate::panel_link::{IslandName, LessonName, ToPage, ToPanel, read, write};
use crate::ui::moderation::{ModState, Moderation};
use crate::{page_talk, ui};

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
    lessons: RwSignal<Vec<LessonName>>,
    state: ModState,
}

// Book ch. 15 (interior mutability): JavaScript calls `open_panel` and
// `tell_panel` as plain functions, so what they share stands outside of both.
thread_local! {
    static SIGNALS: Cell<Option<Signals>> = const { Cell::new(None) };
}

/// Puts the panel on the page, closed, and tells the page that it listens.
pub fn open_panel(say: Function) {
    i18n::panel::use_texts();
    ui::parts::set_id_prefix(PART_IDS);
    let place = page_talk::place(PLACE_ID);
    page_talk::begin(say, write(&ToPage::Broken));
    let mounted = mount_to(place, || {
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
    page_talk::say(&write(message));
}

impl Signals {
    fn new(say: Callback<ToPage>) -> Signals {
        Signals {
            lang: RwSignal::new(Lang::Pt),
            islands: RwSignal::new(Vec::new()),
            lessons: RwSignal::new(Vec::new()),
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
                lessons,
            } => {
                self.fill(lang, &login, role, islands, lessons);
                self.open();
            }
            ToPanel::Account { login, role } => state.account(&login, role),
            ToPanel::Islands { islands, lessons } => {
                self.islands.set(islands);
                self.lessons.set(lessons);
            }
            ToPanel::Lang { lang } => self.lang.set(lang),
            ToPanel::Escape => state.escape(),
            ToPanel::TakenOver => state.taken_over(),
            ToPanel::Close => state.close(),
        }
    }

    /// Takes in what `Open` carries. Apart from [`Signals::open`], which
    /// needs a browser, so this part is tested on the host.
    fn fill(
        self,
        lang: Lang,
        login: &str,
        role: Role,
        islands: Vec<IslandName>,
        lessons: Vec<LessonName>,
    ) {
        self.lang.set(lang);
        self.islands.set(islands);
        self.lessons.set(lessons);
        self.state.account(login, Some(role));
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

    fn content_name(self, named: &Named) -> Option<String> {
        match named {
            Named::Island(island) => self.islands.with(|islands| {
                let found = islands.iter().find(|named| named.island == *island);
                found.map(|named| named.name.clone())
            }),
            Named::Lesson(master) => self.lessons.with(|lessons| {
                let found = lessons.iter().find(|named| named.master == *master);
                found.map(|named| named.title.clone())
            }),
        }
    }

    fn view(self) -> impl IntoView {
        let Signals { lang, state, .. } = self;
        // Rebuilt only when the panel opens or closes.
        let open = Memo::new(move |_| state.is_open());
        let content_name = Callback::new(move |named: Named| self.content_name(&named));
        move || {
            open.get().then(|| {
                view! { <Moderation lang=lang state=state content_name=content_name /> }
            })
        }
    }
}

#[cfg(test)]
mod tests {
    use lambdaria_shared::content::{IslandRef, MasterId, Track};

    use super::*;

    #[test]
    fn the_panel_does_what_the_page_says() {
        let owner = Owner::new();
        owner.set();
        let signals = Signals::new(Callback::new(|_: ToPage| ()));
        let island = |id| IslandRef::new(Track::Python, id).unwrap();
        let named = |id| Named::Island(island(id));
        let master = MasterId::new("paper-boats").unwrap();
        let lesson = Named::Lesson(master.clone());

        signals.hear(ToPanel::Lang { lang: Lang::En });
        assert_eq!(signals.lang.get_untracked(), Lang::En);

        assert_eq!(signals.content_name(&named("python-basics")), None);
        assert_eq!(signals.content_name(&lesson), None);
        signals.hear(ToPanel::Islands {
            islands: vec![IslandName {
                island: island("python-basics"),
                name: "First steps".to_string(),
            }],
            lessons: vec![LessonName {
                master,
                title: "Paper boats".to_string(),
            }],
        });
        let name = signals.content_name(&lesson);
        assert_eq!(name.as_deref(), Some("Paper boats"));
        let name = signals.content_name(&named("python-basics"));
        assert_eq!(name.as_deref(), Some("First steps"));
        assert_eq!(signals.content_name(&named("python-other")), None);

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

    #[test]
    fn the_panel_keeps_what_it_is_opened_with() {
        let owner = Owner::new();
        owner.set();
        let signals = Signals::new(Callback::new(|_: ToPage| ()));
        let master = MasterId::new("paper-boats").unwrap();
        let lessons = vec![LessonName {
            master: master.clone(),
            title: "Paper boats".to_string(),
        }];

        signals.fill(Lang::En, "ana", Role::Moderator, Vec::new(), lessons);

        let name = signals.content_name(&Named::Lesson(master));
        assert_eq!(name.as_deref(), Some("Paper boats"));
        assert_eq!(signals.lang.get_untracked(), Lang::En);
        assert_eq!(signals.state.role.get_untracked(), Some(Role::Moderator));
    }
}
