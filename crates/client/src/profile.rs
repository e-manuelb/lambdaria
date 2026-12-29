//! The profile (M4.6 Task 10) as a program of its own (`bin/profile.rs`), with
//! the appearance editor: it draws itself in an element the page keeps for
//! it, makes its own requests with the same cookie, and talks to the page
//! with the messages of `profile_link.rs`. What it shows is in `ui/profile/`.
//!
//! The program has its own memory. It shares with the page the HTML document
//! and the styles, and no Rust value.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use lambdaria_shared::build::BuildProfile;
use leptos::mount::mount_to;
use leptos::prelude::*;
use web_sys::js_sys::Function;

use crate::api::HiddenKind;
use crate::i18n::{self, Lang};
use crate::mod_common::Named;
use crate::profile_link::{Names, Opening, ToPage, ToPanel, Why, read, write};
use crate::render::palette::Palette;
use crate::render::topdown::cache::Sprites;
use crate::render::topdown::shot;
use crate::theme::Choice;
use crate::ui::account_menu::Account;
use crate::ui::catalog::Load;
use crate::ui::entry::Notice;
use crate::ui::look_editor::{DrawShot, ShotPen};
use crate::ui::profile::{DeleteStep, Path, Profile, ProfileState, ReportsState, load_rows};
use crate::{page_talk, ui};

/// The id of the element the page keeps for the profile (`app.rs`).
pub const PLACE_ID: &str = "profile";

/// How the ids of the profile's parts start (`ui::parts::set_id_prefix`).
const PART_IDS: &str = "profile-ui";

/// What belongs to one account. Another account gets a new one, so an answer
/// that was on its way for the first is written where nobody looks.
#[derive(Clone, Copy)]
struct Desk {
    login: StoredValue<String>,
    state: ProfileState,
    reports: ReportsState,
}

impl Desk {
    fn new(login: &str) -> Desk {
        let state = ProfileState::new();
        state.download.update(|download| download.signed_in(login));
        Desk {
            login: StoredValue::new(login.to_string()),
            state,
            reports: ReportsState::new(),
        }
    }
}

/// What the page changes in the profile.
// Book ch. 4 (`Copy`): a signal is only the address of its value, so this
// can be copied out of the `Cell` below and used after it.
#[derive(Clone, Copy)]
struct Signals {
    lang: RwSignal<Lang>,
    name: RwSignal<String>,
    choice: RwSignal<Choice>,
    path: RwSignal<Option<Load<Path>>>,
    project: RwSignal<Option<BuildProfile>>,
    moderates: RwSignal<bool>,
    names: RwSignal<Names>,
    desk: RwSignal<Desk>,
    /// Owns every desk, also one made while a message is read.
    root: StoredValue<Owner>,
    say: Callback<ToPage>,
    /// The session is over. In here and not in the view, because an answer
    /// may say it when the window is gone.
    leave: Callback<Notice>,
}

// Book ch. 15 (interior mutability): JavaScript calls `open_profile` and
// `tell_profile` as plain functions, so what they share stands outside of
// both.
thread_local! {
    static SIGNALS: Cell<Option<Signals>> = const { Cell::new(None) };
}

/// Puts the profile on the page, closed, and tells the page that it listens.
pub fn open_profile(say: Function) {
    i18n::profile::use_texts();
    ui::parts::set_id_prefix(PART_IDS);
    let place = page_talk::place(PLACE_ID);
    page_talk::begin(say, write(&ToPage::Broken));
    let mounted = mount_to(place, || {
        // In here, so they belong to the program's root and live as long.
        let say = Callback::new(|message: ToPage| tell_page(&message));
        let signals = Signals::new(say);
        SIGNALS.set(Some(signals));
        signals.view()
    });
    // Book ch. 15 (Drop): dropping this value would take the profile off the
    // page, and it stays until the page is gone.
    mounted.forget();
    // The last thing: the page may answer before this call comes back.
    tell_page(&ToPage::Ready);
}

/// One message from the page. What this version cannot read is left alone:
/// the page finds out from `Ready` that the versions differ.
pub fn tell_profile(text: &str) {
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
/// every write, and the profile would draw a part of itself again.
// Book ch. 10 (trait bounds): for any type whose values can be compared.
fn renew<T: PartialEq + Send + Sync + 'static>(signal: RwSignal<T>, value: T) {
    if signal.with_untracked(|now| *now != value) {
        signal.set(value);
    }
}

/// What the page has to hear when `notice` is why the player leaves.
fn why(notice: Notice) -> Why {
    match notice {
        Notice::SignedOut => Why::SignedOut,
        Notice::Deleted => Why::Deleted,
        // The other two never come from the profile.
        Notice::Expired | Notice::Login(_) | Notice::Banned => Why::Expired,
    }
}

/// Draws the characters of the appearance editor with the code that draws
/// them in the game (`render/topdown/shot.rs`).
fn pen() -> DrawShot {
    // Book ch. 15 (`RefCell<T>`): the closure is shared, and still keeps here
    // each picture it makes, to draw it only once.
    let sprites = RefCell::new(Sprites::default());
    let palette = Palette::plaza();
    let pen: ShotPen = Rc::new(move |canvas, picture| {
        shot::draw_shot(
            canvas,
            picture,
            &mut sprites.borrow_mut(),
            &palette.character,
        );
    });
    StoredValue::new_local(pen)
}

impl Signals {
    fn new(say: Callback<ToPage>) -> Signals {
        Signals {
            lang: RwSignal::new(Lang::Pt),
            name: RwSignal::new(String::new()),
            choice: RwSignal::new(Choice::default()),
            path: RwSignal::new(None),
            project: RwSignal::new(None),
            moderates: RwSignal::new(false),
            names: RwSignal::new(Names::default()),
            desk: RwSignal::new(Desk::new("")),
            root: StoredValue::new(Owner::current().unwrap_or_default()),
            say,
            leave: Callback::new(move |notice| say.run(ToPage::Leave { why: why(notice) })),
        }
    }

    fn hear(self, message: ToPanel) {
        // Book ch. 6 (match): every message has its arm, or this does not
        // compile.
        match message {
            ToPanel::Open { opening } => self.open(*opening),
            ToPanel::Account { login } => self.account(&login),
            ToPanel::Lang { lang } => renew(self.lang, lang),
            ToPanel::Theme { choice, kept } => {
                renew(self.choice, choice);
                self.desk.get_untracked().state.choice_saved(kept);
            }
            ToPanel::Path { path } => renew(self.path, path),
            ToPanel::Project { project } => renew(self.project, project),
            ToPanel::Moderates { moderates } => renew(self.moderates, moderates),
            ToPanel::News { news } => self.news(news),
            ToPanel::Look { look } => {
                let state = self.desk.get_untracked().state;
                state.look.update(|edit| edit.follow(look));
            }
            ToPanel::Names { names } => renew(self.names, names),
            ToPanel::Escape => self.escape(),
            ToPanel::Close => self.close(),
        }
    }

    fn open(self, opening: Opening) {
        self.account(&opening.login);
        renew(self.lang, opening.lang);
        renew(self.name, opening.name);
        renew(self.choice, opening.choice);
        renew(self.path, opening.path);
        renew(self.project, opening.project);
        renew(self.moderates, opening.moderates);
        renew(self.names, opening.names);
        self.news(opening.news);
        let state = self.desk.get_untracked().state;
        // Before `reset`, which starts the editor from the saved look.
        if let Some(look) = opening.look {
            state.look.update(|edit| edit.follow(look));
        }
        state.reset(opening.calm);
        state.open.set(true);
        // The host tests have no server to ask.
        if !cfg!(test) {
            self.ask(opening.calm);
        }
    }

    /// Asks the server for the people hidden, or makes it all up for a debug
    /// view (debug.rs).
    #[cfg_attr(not(debug_assertions), allow(unused_variables))]
    fn ask(self, calm: bool) {
        let state = self.desk.get_untracked().state;
        #[cfg(debug_assertions)]
        {
            let query = window().location().search().unwrap_or_default();
            let now = crate::ui::chat::unix_now();
            if let Some(demo) = crate::debug::profile_demo(&query, now, calm) {
                self.play(demo);
                return;
            }
        }
        load_rows(state, self.leave);
    }

    /// Takes the profile to a made-up state.
    #[cfg(debug_assertions)]
    fn play(self, demo: crate::debug::ProfileDemo) {
        let desk = self.desk.get_untracked();
        desk.state.tab.set(demo.tab);
        desk.state.rows.set(demo.rows);
        desk.state.step.set(demo.step);
        if let Some(edit) = demo.look {
            desk.state.look.set(edit);
        }
        if let Some(mine) = demo.reports {
            desk.reports.reports.set(mine);
        }
    }

    /// How many answers to reports are new, as the page read just now.
    fn news(self, news: u32) {
        let desk = self.desk.get_untracked();
        desk.reports.reports.update(|mine| {
            let read = mine.ask_news();
            desk.login
                .with_value(|login| mine.news_came(login, read, news));
        });
    }

    /// `login` plays. Another account never finds what the last one did.
    fn account(self, login: &str) {
        let desk = self.desk.get_untracked();
        if desk.login.with_value(|now| now == login) {
            return;
        }
        self.close();
        // A file on its way for the last one is not saved.
        desk.state
            .download
            .update(|download| download.signed_in(login));
        let root = self.root.get_value();
        self.desk.set(root.with(|| Desk::new(login)));
    }

    /// One step back: out of the question before deleting, out of "My
    /// reports", or else out of the profile. Not while the account is being
    /// deleted.
    fn escape(self) {
        let Desk { state, reports, .. } = self.desk.get_untracked();
        if !state.open.get_untracked() {
            return;
        }
        match state.step.get_untracked() {
            DeleteStep::Idle => {
                if !reports.close() {
                    self.close();
                }
            }
            DeleteStep::Confirming { .. } => state.back_from_delete(),
            DeleteStep::Deleting => {}
        }
    }

    /// Off the screen, whatever is on it. A request on its way goes on.
    fn close(self) {
        let state = self.desk.get_untracked().state;
        if state.open.get_untracked() {
            state.open.set(false);
            self.say.run(ToPage::Closed);
        }
    }

    fn content_name(self, named: &Named) -> Option<String> {
        self.names.with(|names| match named {
            Named::Island(island) => {
                let found = names.islands.iter().find(|named| named.island == *island);
                found.map(|named| named.name.clone())
            }
            Named::Lesson(master) => {
                let found = names.lessons.iter().find(|named| named.master == *master);
                found.map(|named| named.title.clone())
            }
        })
    }

    fn view(self) -> impl IntoView {
        let draw = pen();
        let content_name = Callback::new(move |named: Named| self.content_name(&named));
        let on_theme = Callback::new(move |choice| self.say.run(ToPage::Theme { choice }));
        let on_moderation = Callback::new(move |()| self.say.run(ToPage::Moderation));
        let on_reports_read = Callback::new(move |()| self.say.run(ToPage::ReportsRead));
        let on_undone = Callback::new(move |(hidden, name): (HiddenKind, String)| {
            self.say.run(ToPage::Undone { hidden, name });
        });
        let on_close = Callback::new(move |()| self.close());
        let open = Memo::new(move |_| self.desk.get().state.open.get());
        // Drawn again only when it opens or closes.
        move || {
            open.get().then(|| {
                let desk = self.desk.get_untracked();
                let account = Account {
                    name: self.name.get_untracked(),
                    login: desk.login.get_value(),
                };
                view! {
                    <Profile lang=self.lang account=account state=desk.state choice=self.choice
                        on_theme=on_theme draw=draw path=self.path.into()
                        project=self.project.into() moderates=self.moderates.into()
                        on_moderation=on_moderation reports=desk.reports
                        content_name=content_name on_reports_read=on_reports_read
                        on_close=on_close on_leave=self.leave on_undone=on_undone />
                }
            })
        }
    }
}

#[cfg(test)]
mod tests {
    use lambdaria_shared::content::{IslandRef, MasterId, Track};

    use super::*;
    use crate::look_edit::LookEdit;
    use crate::my_reports::MyReports;
    use crate::panel_link::{IslandName, LessonName};
    use crate::profile_link::tests::{self as link, LOOK};
    use crate::ui::profile::ProfileTab;

    /// The profile, and what it said so far.
    fn panel() -> (Signals, StoredValue<Vec<ToPage>>) {
        let said = StoredValue::new(Vec::new());
        let say =
            Callback::new(move |message: ToPage| said.update_value(|said| said.push(message)));
        (Signals::new(say), said)
    }

    /// Something in every field.
    fn opening(login: &str) -> Opening {
        Opening {
            lang: Lang::En,
            choice: Choice::Light,
            path: Some(Load::Loading),
            project: Some(BuildProfile::default()),
            moderates: true,
            news: 3,
            look: Some(LOOK),
            ..link::opening(login)
        }
    }

    fn open_for(login: &str) -> ToPanel {
        ToPanel::Open {
            opening: Box::new(opening(login)),
        }
    }

    fn state(signals: Signals) -> ProfileState {
        signals.desk.get_untracked().state
    }

    fn is_open(signals: Signals) -> bool {
        state(signals).open.get_untracked()
    }

    #[test]
    fn the_profile_does_what_the_page_says() {
        let owner = Owner::new();
        owner.set();
        let (signals, said) = panel();
        signals.hear(ToPanel::Account {
            login: "ana".to_string(),
        });
        assert!(!is_open(signals), "loaded, and not opened yet");

        let sent = opening("ana");
        signals.hear(open_for("ana"));
        assert!(is_open(signals));
        assert_eq!(signals.lang.get_untracked(), sent.lang);
        assert_eq!(signals.name.get_untracked(), sent.name);
        assert_eq!(signals.choice.get_untracked(), sent.choice);
        assert_eq!(signals.path.get_untracked(), sent.path);
        assert_eq!(signals.project.get_untracked(), sent.project);
        assert_eq!(signals.moderates.get_untracked(), sent.moderates);
        assert_eq!(signals.names.get_untracked(), sent.names);
        assert_eq!(signals.desk.get_untracked().reports.news(), sent.news);

        // One message for each thing the page may learn later.
        signals.hear(ToPanel::Lang { lang: Lang::Pt });
        assert_eq!(signals.lang.get_untracked(), Lang::Pt);
        signals.hear(ToPanel::Path { path: None });
        assert_eq!(signals.path.get_untracked(), None);
        signals.hear(ToPanel::Project { project: None });
        assert_eq!(signals.project.get_untracked(), None);
        signals.hear(ToPanel::Moderates { moderates: false });
        assert!(!signals.moderates.get_untracked());
        signals.hear(ToPanel::News { news: 7 });
        assert_eq!(signals.desk.get_untracked().reports.news(), 7);

        assert_eq!(said.get_value(), []);
        signals.hear(ToPanel::Close);
        assert!(!is_open(signals));
        assert_eq!(said.get_value(), [ToPage::Closed]);
        // Closed twice, it says so once.
        signals.hear(ToPanel::Close);
        signals.hear(ToPanel::Escape);
        assert_eq!(said.get_value(), [ToPage::Closed]);
    }

    /// The reports name an island and a lesson once the page has the names.
    #[test]
    fn the_names_come_from_the_page() {
        let owner = Owner::new();
        owner.set();
        let (signals, _) = panel();
        let island = IslandRef::new(Track::Python, "one").unwrap();
        let master = MasterId::new("paper-boats").unwrap();
        let island_name = || signals.content_name(&Named::Island(island.clone()));
        let lesson_name = || signals.content_name(&Named::Lesson(master.clone()));
        assert_eq!((island_name(), lesson_name()), (None, None));
        signals.hear(ToPanel::Names {
            names: Names {
                islands: vec![IslandName {
                    island: island.clone(),
                    name: "First steps".to_string(),
                }],
                lessons: vec![LessonName {
                    master: master.clone(),
                    title: "Folded boats".to_string(),
                }],
            },
        });
        assert_eq!(island_name().as_deref(), Some("First steps"));
        assert_eq!(lesson_name().as_deref(), Some("Folded boats"));
    }

    #[test]
    fn each_opening_starts_over_from_the_saved_look() {
        let owner = Owner::new();
        owner.set();
        let (signals, _) = panel();
        signals.hear(open_for("ana"));
        let state = state(signals);
        let draft = || state.look.with_untracked(LookEdit::draft);
        assert_eq!(draft(), LOOK);
        state.tab.set(ProfileTab::Look);
        state.error.set(Some("account-error-list"));
        state
            .look
            .update(|edit| edit.choose(|look| look.cap = !look.cap));
        assert_ne!(draft(), LOOK);

        signals.hear(ToPanel::Close);
        signals.hear(open_for("ana"));
        assert_eq!(state.tab.get_untracked(), ProfileTab::You);
        assert_eq!(state.error.get_untracked(), None);
        assert_eq!(draft(), LOOK);
        // Changed on another device while this one looks at it.
        let mut other = LOOK;
        other.beard = !other.beard;
        signals.hear(ToPanel::Look { look: other });
        assert_eq!(draft(), other);
    }

    #[test]
    fn escape_goes_back_one_step_at_a_time() {
        let owner = Owner::new();
        owner.set();
        let (signals, said) = panel();
        signals.hear(open_for("ana"));
        let desk = signals.desk.get_untracked();
        desk.reports.reports.update(|mine| {
            mine.open();
        });
        desk.state
            .step
            .set(DeleteStep::Confirming { understood: true });
        // The question before deleting, then the reports, then the profile.
        signals.hear(ToPanel::Escape);
        assert_eq!(desk.state.step.get_untracked(), DeleteStep::Idle);
        assert!(desk.reports.reports.with_untracked(MyReports::is_open));
        signals.hear(ToPanel::Escape);
        assert!(!desk.reports.reports.with_untracked(MyReports::is_open));
        assert!(is_open(signals));
        assert_eq!(said.get_value(), []);
        signals.hear(ToPanel::Escape);
        assert!(!is_open(signals));
        assert_eq!(said.get_value(), [ToPage::Closed]);
    }

    /// Escape waits for the server's answer. The page does not: a ban or
    /// another tab takes the screen, and the request goes on.
    #[test]
    fn the_end_of_the_account_keeps_the_window_open() {
        let owner = Owner::new();
        owner.set();
        let (signals, said) = panel();
        signals.hear(open_for("ana"));
        let step = state(signals).step;
        step.set(DeleteStep::Deleting);
        signals.hear(ToPanel::Escape);
        assert!(is_open(signals));
        assert_eq!(said.get_value(), []);
        signals.hear(ToPanel::Close);
        assert!(!is_open(signals));
        // Opened again before the answer: no second request.
        signals.hear(open_for("ana"));
        assert_eq!(step.get_untracked(), DeleteStep::Deleting);
    }

    /// The page applies the colours, which also draw the canvas, and answers.
    #[test]
    fn the_colours_change_with_the_answer_of_the_page() {
        let owner = Owner::new();
        owner.set();
        let (signals, _) = panel();
        signals.hear(open_for("ana"));
        let lost = state(signals).lost;
        signals.hear(ToPanel::Theme {
            choice: Choice::Night,
            kept: false,
        });
        assert_eq!(signals.choice.get_untracked(), Choice::Night);
        assert!(
            lost.get_untracked().is_some(),
            "the browser did not save it"
        );
        signals.hear(ToPanel::Theme {
            choice: Choice::Light,
            kept: true,
        });
        assert_eq!(signals.choice.get_untracked(), Choice::Light);
        assert_eq!(lost.get_untracked(), None);
    }

    #[test]
    fn each_way_out_has_its_notice() {
        let owner = Owner::new();
        owner.set();
        let (signals, said) = panel();
        for notice in [Notice::Expired, Notice::SignedOut, Notice::Deleted] {
            signals.leave.run(notice);
        }
        let told = [Why::Expired, Why::SignedOut, Why::Deleted].map(|why| ToPage::Leave { why });
        assert_eq!(said.get_value(), told);
    }

    #[test]
    fn another_account_finds_nothing_of_the_first() {
        let owner = Owner::new();
        owner.set();
        let (signals, said) = panel();
        signals.hear(open_for("ana"));
        let first = signals.desk.get_untracked();
        first.state.step.set(DeleteStep::Deleting);
        first.state.lost.set(Some(1));
        let file = first.state.download.try_update(|file| file.press());
        assert!(file.flatten().is_some());
        // The same account again keeps it all.
        signals.hear(ToPanel::Account {
            login: "ana".to_string(),
        });
        assert!(is_open(signals));

        signals.hear(ToPanel::Account {
            login: "bia".to_string(),
        });
        assert!(!is_open(signals));
        assert_eq!(said.get_value(), [ToPage::Closed]);
        let second = signals.desk.get_untracked();
        assert_eq!(second.state.step.get_untracked(), DeleteStep::Idle);
        assert_eq!(second.state.lost.get_untracked(), None);
        assert_eq!(second.reports.news(), 0);
        // An answer on its way for the first account, and the next file: both
        // accounts may ask for one.
        first.state.error.set(Some("account-error-list"));
        assert_eq!(second.state.error.get_untracked(), None);
        for desk in [first, second] {
            let file = desk.state.download.try_update(|file| file.press());
            assert!(file.flatten().is_some(), "nothing waits for the old one");
        }
    }
}
