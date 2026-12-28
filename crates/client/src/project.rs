//! The project panel (Your project, Bench and On call) as a program of its own
//! (`bin/project.rs`): it draws itself in an element the page keeps for it,
//! makes its own requests with the same cookie, and talks to the page with
//! the messages of `project_link.rs`. What it shows is in `ui/build.rs`,
//! `ui/workshop.rs` and `ui/incidents.rs`.
//!
//! The program has its own memory. It shares with the page the HTML document
//! and the styles, and no Rust value.

use std::cell::Cell;

use lambdaria_shared::build::BuildScreen;
use lambdaria_shared::content::{IslandRef, Track};
use leptos::mount::mount_to;
use leptos::prelude::*;
use web_sys::js_sys::Function;

use crate::i18n::{self, Lang};
use crate::panel_link::IslandName;
use crate::project_link::{ToPage, ToPanel, read, write};
use crate::ui::build::{Build, Start};
use crate::ui::workshop::Workshop;
use crate::{page_talk, ui};

/// The id of the element the page keeps for the panel (`app.rs`).
pub const PLACE_ID: &str = "project";

/// How the ids of the panel's parts start (`ui::parts::set_id_prefix`).
const PART_IDS: &str = "project-ui";

/// What belongs to one account. Another account gets a new one, so an answer
/// that was on its way for the first is written where nobody looks.
#[derive(Clone, Copy)]
struct Desk {
    login: StoredValue<String>,
    /// The account's own track.
    mine: RwSignal<Option<Track>>,
    /// `None` until this account opens the panel.
    screen: RwSignal<Option<BuildScreen>>,
    /// The tracks with exercises, as the page told.
    told: RwSignal<Vec<Track>>,
    /// It keeps the code typed and the results while the page is open.
    ws: Workshop,
}

impl Desk {
    fn new(login: &str, ws: Workshop) -> Desk {
        Desk {
            login: StoredValue::new(login.to_string()),
            mine: RwSignal::new(None),
            screen: RwSignal::new(None),
            told: RwSignal::new(Vec::new()),
            ws,
        }
    }
}

/// What the page changes in the panel.
// Book ch. 4 (`Copy`): a signal is only the address of its value, so this
// can be copied out of the `Cell` below and used after it.
#[derive(Clone, Copy)]
struct Signals {
    lang: RwSignal<Lang>,
    islands: RwSignal<Vec<IslandName>>,
    open: RwSignal<bool>,
    desk: RwSignal<Desk>,
    /// Owns every desk, also one made while a message is read.
    root: StoredValue<Owner>,
    say: Callback<ToPage>,
}

// Book ch. 15 (interior mutability): JavaScript calls `open_project` and
// `tell_project` as plain functions, so what they share stands outside of
// both.
thread_local! {
    static SIGNALS: Cell<Option<Signals>> = const { Cell::new(None) };
}

/// Puts the panel on the page, closed, and tells the page that it listens.
pub fn open_project(say: Function) {
    i18n::project::use_texts();
    ui::parts::set_id_prefix(PART_IDS);
    let place = page_talk::place(PLACE_ID);
    page_talk::begin(say, write(&ToPage::Broken));
    let mounted = mount_to(place, || {
        // In here, so they belong to the panel's root and live as long.
        let say = Callback::new(|message: ToPage| tell_page(&message));
        let signals = Signals::new(say, Workshop::new());
        SIGNALS.set(Some(signals));
        signals.tell_news();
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
pub fn tell_project(text: &str) {
    if let Some(signals) = SIGNALS.get()
        && let Ok(message) = read(text)
    {
        signals.hear(message);
    }
}

fn tell_page(message: &ToPage) {
    page_talk::say(&write(message));
}

/// Writes `value` only when it is another one: a signal tells its readers of
/// every write, and the panel would draw itself again, or answer the page
/// with its own news.
// Book ch. 10 (trait bounds): for any type whose values can be compared.
fn renew<T: PartialEq + Send + Sync + 'static>(signal: RwSignal<T>, value: T) {
    if signal.with_untracked(|now| *now != value) {
        signal.set(value);
    }
}

impl Signals {
    fn new(say: Callback<ToPage>, ws: Workshop) -> Signals {
        Signals {
            lang: RwSignal::new(Lang::Pt),
            islands: RwSignal::new(Vec::new()),
            open: RwSignal::new(false),
            desk: RwSignal::new(Desk::new("", ws)),
            root: StoredValue::new(Owner::current().unwrap_or_default()),
            say,
        }
    }

    fn hear(self, message: ToPanel) {
        // Book ch. 6 (match): every message has its arm, or this does not
        // compile.
        match message {
            ToPanel::Open {
                lang,
                login,
                mine,
                islands,
                screen,
                benches,
            } => {
                self.account(&login);
                renew(self.lang, lang);
                renew(self.islands, islands);
                let desk = self.desk.get_untracked();
                renew(desk.mine, mine);
                renew(desk.told, benches);
                renew(desk.screen, Some(screen));
                self.open.set(true);
            }
            ToPanel::Account { login } => self.account(&login),
            ToPanel::Islands { islands } => renew(self.islands, islands),
            ToPanel::Lang { lang } => renew(self.lang, lang),
            // Before the account opens the panel there is nothing to renew:
            // `Open` brings it all.
            ToPanel::Screen { screen } => {
                let desk = self.desk.get_untracked();
                if desk.screen.with_untracked(Option::is_some) {
                    renew(desk.screen, Some(screen));
                }
            }
            ToPanel::Benches { benches } => renew(self.desk.get_untracked().told, benches),
            ToPanel::Escape => self.escape(),
            ToPanel::Close => self.close(),
        }
    }

    /// `login` plays. Another account never finds what the last one typed.
    fn account(self, login: &str) {
        let desk = self.desk.get_untracked();
        if desk.login.with_value(|now| now == login) {
            return;
        }
        self.close();
        let root = self.root.get_value();
        let desk = root.with(|| Desk::new(login, desk.ws.for_another()));
        self.desk.set(desk);
    }

    /// One step back: out of an exercise or the download card, or else out
    /// of the panel.
    fn escape(self) {
        if self.open.get_untracked() && !self.desk.get_untracked().ws.go_back() {
            self.close();
        }
    }

    /// Off the screen. As it leaves, `Build` stops a download or a run. What
    /// was typed stays.
    fn close(self) {
        if self.open.get_untracked() {
            self.open.set(false);
            self.say.run(ToPage::Closed);
        }
    }

    /// The project screen, for the page to show the same. Nothing before the
    /// account opened the panel.
    fn screen_news(self) -> Option<ToPage> {
        let screen = self.desk.get().screen.get()?;
        Some(ToPage::Screen { screen })
    }

    /// The tracks with exercises, likewise.
    fn bench_news(self) -> Option<ToPage> {
        let desk = self.desk.get();
        let opened = desk.screen.with(Option::is_some);
        opened.then(|| ToPage::Benches {
            benches: self.benches(),
        })
    }

    fn benches(self) -> Vec<Track> {
        let desk = self.desk.get();
        desk.told.with(|told| desk.ws.tracks_beside(told))
    }

    /// Tells the page whenever one of the two changes.
    fn tell_news(self) {
        Effect::new(move |_| {
            if let Some(news) = self.screen_news() {
                self.say.run(news);
            }
        });
        // The memo stops here what did not change.
        let benches = Memo::new(move |_| self.bench_news());
        Effect::new(move |_| {
            if let Some(news) = benches.get() {
                self.say.run(news);
            }
        });
    }

    fn island_name(self, island: &IslandRef) -> Option<String> {
        self.islands.with(|islands| {
            let named = islands.iter().find(|named| named.island == *island);
            named.map(|named| named.name.clone())
        })
    }

    /// How the panel opens: on the "Your project" tab, or as `?build=` asks for
    /// (debug.rs).
    fn start(self) -> Start {
        #[cfg(debug_assertions)]
        {
            let query = window().location().search().unwrap_or_default();
            let now = (web_sys::js_sys::Date::now() / 1000.0) as i64;
            let demo = crate::debug::build_demo(&query, now, self.lang.get_untracked());
            if let Some((_, shop, start)) = demo {
                if let Some(shop) = shop {
                    self.desk.get_untracked().ws.demo(shop);
                }
                return start.unwrap_or_default();
            }
        }
        Start::default()
    }

    fn view(self) -> impl IntoView {
        let open = Memo::new(move |_| self.open.get());
        let workshop = Memo::new(move |_| self.benches());
        let island_name = Callback::new(move |island: IslandRef| self.island_name(&island));
        let on_close = Callback::new(move |()| self.close());
        // Drawn again only when it opens or closes, and in a new language.
        move || {
            open.get().then(|| {
                let desk = self.desk.get();
                let lang = self.lang.get();
                view! {
                    <Build lang=lang screen=desk.screen workshop=workshop ws=desk.ws
                        mine=desk.mine.get_untracked() login=desk.login.get_value()
                        island_name=island_name start=self.start() on_close=on_close />
                }
            })
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::workshop::panel::{Kept, Shelf};

    /// The panel, and what it said so far.
    fn panel() -> (Signals, StoredValue<Vec<ToPage>>) {
        let said = StoredValue::new(Vec::new());
        let say =
            Callback::new(move |message: ToPage| said.update_value(|said| said.push(message)));
        let signals = Signals::new(say, Workshop::with(Kept::default()));
        (signals, said)
    }

    fn screen() -> BuildScreen {
        BuildScreen {
            available_tracks: vec![Track::Rust],
            ..BuildScreen::default()
        }
    }

    fn open_for(login: &str) -> ToPanel {
        ToPanel::Open {
            lang: Lang::En,
            login: login.to_string(),
            mine: Some(Track::Java),
            islands: Vec::new(),
            screen: screen(),
            benches: vec![Track::Python],
        }
    }

    #[test]
    fn the_panel_does_what_the_page_says() {
        let owner = Owner::new();
        owner.set();
        let (signals, said) = panel();
        // Loaded, and not opened yet: it tells no news that would take the
        // button off the HUD.
        signals.hear(ToPanel::Account {
            login: "ana".to_string(),
        });
        signals.hear(ToPanel::Screen { screen: screen() });
        assert_eq!(signals.screen_news(), None);
        assert_eq!(signals.bench_news(), None);

        signals.hear(open_for("ana"));
        assert!(signals.open.get_untracked());
        assert_eq!(signals.lang.get_untracked(), Lang::En);
        let desk = signals.desk.get_untracked();
        assert_eq!(desk.mine.get_untracked(), Some(Track::Java));
        assert_eq!(signals.benches(), [Track::Python]);

        let island = IslandRef::new(Track::Python, "python-basics").unwrap();
        assert_eq!(signals.island_name(&island), None);
        signals.hear(ToPanel::Islands {
            islands: vec![IslandName {
                island: island.clone(),
                name: "First steps".to_string(),
            }],
        });
        let name = signals.island_name(&island);
        assert_eq!(name.as_deref(), Some("First steps"));
        signals.hear(ToPanel::Lang { lang: Lang::Pt });
        assert_eq!(signals.lang.get_untracked(), Lang::Pt);

        // The page asked again, and the answer is on the panel.
        let news = BuildScreen::default();
        signals.hear(ToPanel::Screen {
            screen: news.clone(),
        });
        assert_eq!(signals.screen_news(), Some(ToPage::Screen { screen: news }));

        assert_eq!(said.get_value(), []);
        signals.hear(ToPanel::Close);
        assert!(!signals.open.get_untracked());
        assert_eq!(said.get_value(), [ToPage::Closed]);
        // Closed twice, it says so once.
        signals.hear(ToPanel::Close);
        signals.hear(ToPanel::Escape);
        assert_eq!(said.get_value(), [ToPage::Closed]);
    }

    /// The HUD and the profile show what the panel's own requests brought.
    #[test]
    fn a_new_screen_of_the_panel_is_news() {
        let owner = Owner::new();
        owner.set();
        let (signals, _) = panel();
        signals.hear(open_for("ana"));
        let linked = BuildScreen {
            retry_at: Some("2026-12-28T10:00:00Z".to_string()),
            ..screen()
        };
        let desk = signals.desk.get_untracked();
        desk.screen.set(Some(linked.clone()));
        let news = ToPage::Screen { screen: linked };
        assert_eq!(signals.screen_news(), Some(news));
    }

    /// What the page knew counts until the panel has the list itself.
    #[test]
    fn a_list_that_arrived_empty_takes_the_track_away() {
        let owner = Owner::new();
        owner.set();
        let (signals, _) = panel();
        signals.hear(open_for("ana"));
        let ws = signals.desk.get_untracked().ws;
        ws.set_shelf(Track::Python, Lang::En, Shelf::Retrying);
        assert_eq!(signals.benches(), [Track::Python]);
        ws.set_shelf(Track::Python, Lang::En, Shelf::Ready(Vec::new()));
        assert_eq!(signals.benches(), []);
        let news = ToPage::Benches {
            benches: Vec::new(),
        };
        assert_eq!(signals.bench_news(), Some(news));
    }

    #[test]
    fn another_account_finds_nothing_of_the_first() {
        let owner = Owner::new();
        owner.set();
        let (signals, said) = panel();
        signals.hear(open_for("ana"));
        let first = signals.desk.get_untracked();
        first.ws.keep_draft("list-1", "secret = 1".to_string());
        // The same account again keeps it all.
        signals.hear(ToPanel::Account {
            login: "ana".to_string(),
        });
        assert!(signals.open.get_untracked());

        signals.hear(ToPanel::Account {
            login: "bia".to_string(),
        });
        assert!(!signals.open.get_untracked());
        assert_eq!(said.get_value(), [ToPage::Closed]);
        let second = signals.desk.get_untracked();
        assert!(!second.ws.has_draft("list-1"));
        assert_eq!(second.screen.get_untracked(), None);
        // An answer on its way for the first account.
        first.screen.set(Some(BuildScreen::default()));
        assert_eq!(second.screen.get_untracked(), None);

        // Reopened by the same account, a draft is still there.
        second.ws.keep_draft("list-1", "mine = 2".to_string());
        signals.hear(open_for("bia"));
        signals.hear(ToPanel::Close);
        signals.hear(open_for("bia"));
        let again = signals.desk.get_untracked();
        assert!(again.ws.has_draft("list-1"));
    }
}
