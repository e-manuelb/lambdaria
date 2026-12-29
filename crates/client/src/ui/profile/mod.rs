//! The player's own profile (M4.6 Task 10): the window behind the account
//! button, with a tab for each subject. "You" has the path, the project and
//! the people you muted; "Look" how your character looks and the colours of
//! the interface; "Safety" the
//! people you blocked and the way out; "Your data" the download, the legal
//! pages and the end of the account. On a wide screen it stands in the
//! middle, on a phone it takes the whole screen.
//!
//! Each tab has a file of its own. A new one is a variant of [`ProfileTab`],
//! a file, and the arms the compiler then asks for. What tabs share is here:
//! the state, the list of hidden players and its undo. The server checks
//! every request again.

// Book ch. 7 (modules in files): this file is the module `ui::profile`, and
// each `mod` below loads `ui/profile/<name>.rs`. Without `pub` they stay
// private: the rest of the game sees only what this file offers.
mod appearance;
mod data;
mod reports;
mod security;
mod you;

use lambdaria_shared::build::BuildProfile;
use lambdaria_shared::protocol::Look;
use leptos::html;
use leptos::prelude::*;
use leptos::task::spawn_local;

use crate::api::{self, ApiError, HiddenKind, HiddenRow, api_base, remove_block_url};
use crate::i18n::Lang;
use crate::i18n::profile::{t, t_text};
use crate::look_edit::LookEdit;
use crate::mod_common::Named;
use crate::my_reports::MyReports;
use crate::net::SERVER_URL;
use crate::theme::Choice;
use crate::ui::account_menu::{Account, Avatar};
use crate::ui::catalog::Load;
use crate::ui::entry::Notice;
use crate::ui::export::Download;
use crate::ui::icon::{Glyph, Icon};
use crate::ui::look_editor::DrawShot;
use crate::ui::parts::{Button, IconButton, Panel, Tabs};
use crate::ui::toast::Toast;

use appearance::{Appearance, LookFoot};
#[cfg(test)]
pub use data::DELETE_ITEMS;
use data::Data;
pub use data::DeleteQuestion;
pub use data::DeleteStep;
use reports::Reports;
pub use reports::ReportsState;
use security::Security;
use you::You;
pub use you::{Path, path_state};

/// The tabs, in their order.
// Book ch. 6 (enums and `match`): one variant per tab. Every `match` on it
// must have an arm for each, so a tab cannot be left without a name or a
// content.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum ProfileTab {
    #[default]
    You,
    Look,
    Safety,
    Data,
}

impl ProfileTab {
    pub const ALL: [ProfileTab; 4] = [
        ProfileTab::You,
        ProfileTab::Look,
        ProfileTab::Safety,
        ProfileTab::Data,
    ];

    /// The Fluent key of its name.
    pub fn key(self) -> &'static str {
        match self {
            ProfileTab::You => "profile-tab-you",
            ProfileTab::Look => "profile-tab-look",
            ProfileTab::Safety => "profile-tab-safety",
            ProfileTab::Data => "profile-tab-data",
        }
    }
}

/// The tab that lists the players hidden this way.
fn tab_of(kind: HiddenKind) -> ProfileTab {
    match kind {
        HiddenKind::Mute => ProfileTab::You,
        HiddenKind::Block => ProfileTab::Safety,
    }
}

/// Whether the server's list has somebody for `tab`: not while it loads, nor
/// after it failed.
fn has_rows(rows: &Rows, tab: ProfileTab) -> bool {
    // Book ch. 18 (`matches!`): a pattern with a condition, as a `bool`.
    matches!(rows, Rows::Loaded(rows) if rows.iter().any(|row| tab_of(row.kind) == tab))
}

/// The rows that `tab` lists, in the server's order. The kind is the
/// server's too: the game itself does not know after a reload whether a
/// hidden player is muted or blocked (`Standing::Hidden`).
fn rows_of(rows: &[HiddenRow], tab: ProfileTab) -> Vec<HiddenRow> {
    // Book ch. 13 (iterators): `filter` borrows each row to look at it, and
    // `cloned` copies only those that stay.
    rows.iter()
        .filter(|row| tab_of(row.kind) == tab)
        .cloned()
        .collect()
}

/// What the lists of muted and blocked players show.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Rows {
    Loading,
    Loaded(Vec<HiddenRow>),
    /// `GET /me/blocks` failed: an error in its place.
    Failed,
}

/// A request on its way from the profile. The other buttons wait for it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Busy {
    SignOut,
    /// The undo of the row with this handle.
    Undo(String),
}

/// The profile's state. Its program keeps it (`profile.rs`), for the answers
/// that come after the window closed.
// Book ch. 15 (shared state): each field is a signal, a `Copy` handle to
// one value, so the whole struct is `Copy` and every handler gets its own
// handle to the same state.
#[derive(Debug, Clone, Copy)]
pub struct ProfileState {
    /// Whether the window is on the screen.
    pub open: RwSignal<bool>,
    pub tab: RwSignal<ProfileTab>,
    pub rows: RwSignal<Rows>,
    pub step: RwSignal<DeleteStep>,
    /// The Fluent key of the error, after a call failed.
    pub error: RwSignal<Option<&'static str>>,
    pub busy: RwSignal<Option<Busy>>,
    /// The browser did not save the last choice of colours: which failure in
    /// a row this is, so the warning is drawn anew for each one.
    pub lost: RwSignal<Option<u32>>,
    /// "Download my data": here, and not in its tab, which comes and goes.
    pub download: RwSignal<Download>,
    /// The appearance editor. Here, so its choices stay from tab to tab.
    pub look: RwSignal<LookEdit>,
    /// How many times the list was asked for.
    asked: StoredValue<u32>,
}

impl ProfileState {
    pub fn new() -> ProfileState {
        ProfileState {
            open: RwSignal::new(false),
            tab: RwSignal::new(ProfileTab::default()),
            rows: RwSignal::new(Rows::Loading),
            step: RwSignal::new(DeleteStep::Idle),
            error: RwSignal::new(None),
            busy: RwSignal::new(None),
            lost: RwSignal::new(None),
            download: RwSignal::new(Download::default()),
            // Until the server says how the player looks (`Welcome`).
            look: RwSignal::new(LookEdit::new(
                Look {
                    hair: 0,
                    hair_color: 0,
                    skin: 0,
                    shirt: 0,
                    cap: false,
                    glasses: false,
                    beard: false,
                },
                // `reset` is told, before the window opens.
                false,
            )),
            asked: StoredValue::new(0),
        }
    }

    /// "Cancel" or Esc on the question before deleting: back to the profile.
    pub fn back_from_delete(self) {
        self.error.set(None);
        self.step.update(|step| *step = step.cancel());
    }

    /// As the profile opens: the first tab, nothing loaded, nothing asked.
    /// A request may still be on its way from before the window closed.
    /// Only its answer ends it, so `busy` and `Deleting` stay and a second
    /// one cannot start. `lost` stays too: the choice is still not saved. And
    /// `download`: its file may have come, or failed, with the window closed.
    /// The editor starts from the saved look, and standing if the system asks
    /// for less motion (`calm`).
    pub fn reset(self, calm: bool) {
        self.tab.set(ProfileTab::default());
        self.rows.set(Rows::Loading);
        self.error.set(None);
        self.look.update(|edit| edit.start_over(calm));
        if self.step.get_untracked() != DeleteStep::Deleting {
            self.step.set(DeleteStep::Idle);
        }
    }

    /// Shows the error of a failed call, by its Fluent key. With the window
    /// closed there is nowhere to show it, and the next opening is no place
    /// for it.
    fn show_error(self, key: &'static str) {
        if self.open.get_untracked() {
            self.error.set(Some(key));
        }
    }

    /// A choice of colours was made, and the browser saved it or not.
    pub fn choice_saved(self, saved: bool) {
        self.lost.update(|lost| {
            *lost = if saved {
                None
            } else {
                Some(lost.map_or(1, |n| n.wrapping_add(1)))
            };
        });
    }

    /// The list is asked for again: the number of this question.
    fn ask_rows(self) -> u32 {
        self.asked.update_value(|asked| *asked += 1);
        self.asked.get_value()
    }

    /// The answer to question `asked`. Answers may come out of order, and
    /// the one to an older question would bring back a row already undone.
    fn show_rows(self, asked: u32, rows: Rows) {
        if asked == self.asked.get_value() {
            self.rows.set(rows);
        }
    }
}

/// Asks the server for the list of muted and blocked players. A 401 means
/// the session is gone: `on_leave` takes the player to the entry screen.
pub fn load_rows(state: ProfileState, on_leave: Callback<Notice>) {
    let asked = state.ask_rows();
    // Book ch. 17 (async): the request runs in the background; the tabs
    // show "Loading…" (or the old list) until it answers.
    spawn_local(async move {
        match api::get_blocks(&api_base(SERVER_URL)).await {
            Ok(rows) => state.show_rows(asked, Rows::Loaded(rows)),
            Err(ApiError::Status(401)) => on_leave.run(Notice::Expired),
            Err(_) => state.show_rows(asked, Rows::Failed),
        }
    });
}

/// A call failed: an ended session leaves the game, the rest is said with
/// the Fluent key `key`.
// Book ch. 17 (async): the code after an `await` may run when the window is
// gone, and with it every signal, `Callback` and `NodeRef` made inside the
// component; using one of those then panics. So this is a plain function,
// and what it gets belongs to the program, which outlives the window.
fn fail(state: ProfileState, on_leave: Callback<Notice>, error: ApiError, key: &'static str) {
    if error == ApiError::Status(401) {
        on_leave.run(Notice::Expired);
    } else {
        state.show_error(key);
    }
}

/// The name a row shows, or `unnamed` for an account with no name yet.
pub fn shown_name(row: &HiddenRow, unnamed: &str) -> String {
    row.name.clone().unwrap_or_else(|| unnamed.to_string())
}

/// The notice after an undo went through, as from the player card.
pub fn undo_toast(kind: HiddenKind, name: String) -> Toast {
    match kind {
        HiddenKind::Mute => Toast::Unmuted(name),
        HiddenKind::Block => Toast::Unblocked(name),
    }
}

/// The Fluent keys of a row's undo button: its short text, and the same with
/// the name, for screen readers.
pub fn undo_keys(kind: HiddenKind) -> (&'static str, &'static str) {
    match kind {
        HiddenKind::Mute => ("account-undo-mute", "account-undo-mute-name"),
        HiddenKind::Block => ("account-undo-block", "action-unblock"),
    }
}

/// The Fluent key of the error after an undo failed. It says which undo: the
/// player may be on another tab when the answer comes.
pub fn undo_error(kind: HiddenKind) -> &'static str {
    match kind {
        HiddenKind::Mute => "account-error-unmute",
        HiddenKind::Block => "account-error-unblock",
    }
}

/// Something went wrong: the warning mark and the text, said at once.
// Book ch. 13 (closures): whoever draws it gives the text as a closure. The
// page draws the question before deleting too, and the texts of the profile
// are not in its program.
#[component]
fn ErrorLine(#[prop(into)] text: Signal<String>) -> impl IntoView {
    view! {
        <p class="prof-error" role="alert">
            <Glyph icon=Icon::Warn />
            <span>{move || text.get()}</span>
        </p>
    }
}

/// The hidden players of `tab`, each with its undo. `empty` is the Fluent
/// key of the line for nobody.
#[component]
fn HiddenList(
    lang: RwSignal<Lang>,
    state: ProfileState,
    tab: ProfileTab,
    empty: &'static str,
    on_undo: Callback<HiddenRow>,
) -> impl IntoView {
    let row_view = move |row: HiddenRow| {
        let (short, long) = undo_keys(row.kind);
        let handle = row.handle.clone();
        // Book ch. 4 (ownership): each closure below keeps the row, or its
        // name, for itself, so each gets a clone.
        let named = row.clone();
        let name = Signal::derive(move || shown_name(&named, &t(lang.get(), "account-no-name")));
        let mine = Signal::derive(move || state.busy.get() == Some(Busy::Undo(handle.clone())));
        view! {
            <li>
                <span>{move || name.get()}</span>
                <Button label=Signal::derive(move || t(lang.get(), short))
                    name=Signal::derive(move || {
                        Some(name.with(|name| t_text(lang.get(), long, &[("name", name)])))
                    })
                    busy=mine
                    disabled=Signal::derive(move || state.busy.get().is_some() && !mine.get())
                    on_press=Callback::new(move |()| on_undo.run(row.clone())) />
            </li>
        }
    };
    let note = move |key: &'static str| {
        view! { <p class="prof-note">{move || t(lang.get(), key)}</p> }.into_any()
    };
    move || match state.rows.get() {
        Rows::Loading => note("account-hidden-loading"),
        Rows::Failed => {
            let text = Signal::derive(move || t(lang.get(), "account-error-list"));
            view! { <ErrorLine text=text /> }.into_any()
        }
        Rows::Loaded(rows) => {
            let rows = rows_of(&rows, tab);
            if rows.is_empty() {
                return note(empty);
            }
            view! { <ul class="prof-people">{rows.into_iter().map(row_view).collect_view()}</ul> }
                .into_any()
        }
    }
}

/// The profile over a dark veil. "Delete my account" swaps it for its
/// question, and "My reports" for the list. `on_leave` goes to the entry
/// screen with its notice; `on_undone` says who is heard again. Both belong
/// to the program: an answer may come after this window is gone.
#[component]
pub fn Profile(
    lang: RwSignal<Lang>,
    account: Account,
    state: ProfileState,
    /// The colours the player chose (`theme.rs`).
    choice: RwSignal<Choice>,
    /// Other colours were chosen. `choice` changes with the page's answer.
    on_theme: Callback<Choice>,
    /// Draws the characters of the appearance editor.
    draw: DrawShot,
    /// How far the player's track is, or `None` without a track.
    path: Signal<Option<Load<Path>>>,
    /// The account's own build profile, read from its project screen;
    /// `None` until that answered.
    project: Signal<Option<BuildProfile>>,
    /// Whether the account has a role in the moderation.
    moderates: Signal<bool>,
    on_moderation: Callback<()>,
    reports: ReportsState,
    /// The content's names, once the outline is here.
    content_name: Callback<Named, Option<String>>,
    /// Answers to reports were read: `/me` has another count.
    on_reports_read: Callback<()>,
    on_close: Callback<()>,
    on_leave: Callback<Notice>,
    on_undone: Callback<(HiddenKind, String)>,
) -> impl IntoView {
    let window = NodeRef::<html::Div>::new();
    // `try_`: an undo calls this after its answer, when the window may be
    // closed and `window` gone with it. Then there is nothing to focus.
    let focus = move || {
        if let Some(window) = window.try_get_untracked().flatten() {
            let _ = window.focus();
        }
    };
    // Rebuilt only when the profile, the question and the reports swap, not
    // on each step.
    let asking = Memo::new(move |_| state.step.get().asking());
    let reading = Memo::new(move |_| reports.reports.with(MyReports::is_open));
    // As it opens, and after a swap, which takes the focused button away.
    Effect::new(move |_| {
        asking.track();
        reading.track();
        if window.get().is_some() {
            focus();
        }
    });
    // The veil and the close button close the window, except while the
    // delete is on its way.
    let close = Callback::new(move |()| {
        if state.step.get_untracked() != DeleteStep::Deleting {
            on_close.run(());
        }
    });
    let undo = Callback::new(move |row: HiddenRow| {
        let Some(url) = remove_block_url(&api_base(SERVER_URL), &row.handle) else {
            return;
        };
        if state.busy.with_untracked(Option::is_some) {
            return;
        }
        state.busy.set(Some(Busy::Undo(row.handle.clone())));
        state.error.set(None);
        spawn_local(async move {
            let result = api::remove_block(&url).await;
            state.busy.set(None);
            match result {
                Ok(()) => {
                    let unnamed = t(lang.get_untracked(), "account-no-name");
                    on_undone.run((row.kind, shown_name(&row, &unnamed)));
                    // The row and its button go away with the new list.
                    focus();
                    load_rows(state, on_leave);
                }
                // Already undone (in another tab): the list was old.
                Err(ApiError::Status(404)) => {
                    focus();
                    load_rows(state, on_leave);
                }
                Err(error) => fail(state, on_leave, error, undo_error(row.kind)),
            }
        });
    });
    let tabs = move || {
        ProfileTab::ALL
            .map(|tab| (tab, Signal::derive(move || t(lang.get(), tab.key()))))
            .to_vec()
    };
    let content = move || match state.tab.get() {
        ProfileTab::You => view! {
            <You lang=lang state=state path=path project=project on_undo=undo
                moderates=moderates on_moderation=on_moderation
                news=Signal::derive(move || reports.news())
                on_reports=Callback::new(move |()| {
                    state.error.set(None);
                    reports.load(on_leave, on_reports_read);
                }) />
        }
        .into_any(),
        ProfileTab::Look => view! {
            <Appearance lang=lang state=state choice=choice on_theme=on_theme draw=draw />
        }
        .into_any(),
        ProfileTab::Safety => view! {
            <Security lang=lang state=state on_undo=undo on_leave=on_leave />
        }
        .into_any(),
        ProfileTab::Data => view! { <Data lang=lang state=state /> }.into_any(),
    };
    let profile = move || {
        let Account { name, login } = account.clone();
        view! {
            <div class="ui-head">
                <Avatar name=name.clone() big=true />
                <div class="prof-who">
                    <h2 id="prof-title">{name}</h2>
                    <p>{move || t_text(lang.get(), "account-via-github", &[("login", &login)])}</p>
                </div>
                <IconButton icon=Icon::Close on_press=close
                    label=Signal::derive(move || t(lang.get(), "dialog-close")) />
            </div>
            {move || state.error.get().map(|key| {
                let text = Signal::derive(move || t(lang.get(), key));
                view! { <ErrorLine text=text /> }
            })}
            <Tabs label=Signal::derive(move || t(lang.get(), "account-title")) tabs=tabs()
                open=state.tab
                on_open=Callback::new(move |tab| {
                    // The error was already read. One that comes later, from
                    // a request of the last tab, shows on the new tab: its
                    // text says what failed.
                    state.error.set(None);
                    state.tab.set(tab);
                })>
                <div class="prof-body">{content}</div>
            </Tabs>
            {move || (state.tab.get() == ProfileTab::Look).then(|| view! {
                <LookFoot lang=lang state=state on_close=close on_leave=on_leave
                    focus=Callback::new(move |()| focus()) />
            })}
        }
    };
    let wide = move || state.tab.get() == ProfileTab::Look && !asking.get() && !reading.get();
    view! {
        <div class="prof-veil" on:click=move |_| close.run(())></div>
        <div class="prof" class:ask=asking class:prof-look=wide role="dialog" aria-modal="true"
            aria-labelledby="prof-title" tabindex="-1" node_ref=window
            on:keydown=|e| {
                // The game listens to the keys on the window, and the
                // character must not walk or wave behind the profile. Esc
                // goes on: the app closes with it.
                if e.key() != "Escape" {
                    e.stop_propagation();
                }
            }>
            <Panel>
                {move || {
                    if asking.get() {
                        view! {
                            <DeleteQuestion lang=lang state=state on_close=close on_leave=on_leave />
                        }
                        .into_any()
                    } else if reading.get() {
                        view! {
                            <Reports lang=lang state=reports content_name=content_name
                                on_leave=on_leave on_news=on_reports_read on_close=close />
                        }
                        .into_any()
                    } else {
                        profile().into_any()
                    }
                }}
            </Panel>
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::api::{LookRefusal, blocks_answer};
    use crate::css;
    use crate::ui::look_editor::no_drawing;

    /// Two muted players, one of them with no name yet, and one blocked.
    const BLOCKS: &str = r#"[
        {"name":"Gabi","kind":"mute","handle":"0a1b2c3d-0000-4abc-8def-00112233aabb","id":4242},
        {"name":"Duda","kind":"block","handle":"1a1b2c3d-0000-4abc-8def-00112233aabb"},
        {"name":null,"kind":"mute","handle":"2a1b2c3d-0000-4abc-8def-00112233aabb","account_id":77}
    ]"#;

    /// The warning is keyed by this number: a new one is a new element, which
    /// a screen reader says again.
    #[test]
    fn each_unsaved_choice_is_a_new_warning() {
        let owner = Owner::new();
        owner.set();
        let state = ProfileState::new();
        assert_eq!(state.lost.get_untracked(), None);
        state.choice_saved(false);
        let first = state.lost.get_untracked();
        assert!(first.is_some());
        state.choice_saved(false);
        let second = state.lost.get_untracked();
        assert!(second.is_some());
        assert_ne!(first, second);
        state.choice_saved(true);
        assert_eq!(state.lost.get_untracked(), None);
    }

    #[test]
    fn muted_and_blocked_go_to_their_tabs() {
        let rows = blocks_answer(200, BLOCKS).expect("rows");
        let names = |tab| -> Vec<Option<String>> {
            rows_of(&rows, tab).into_iter().map(|r| r.name).collect()
        };
        assert_eq!(names(ProfileTab::You), [Some("Gabi".to_string()), None]);
        assert_eq!(names(ProfileTab::Safety), [Some("Duda".to_string())]);
        assert!(names(ProfileTab::Look).is_empty());
        assert!(names(ProfileTab::Data).is_empty());
        // Nobody is on two tabs or on none.
        let shown: usize = ProfileTab::ALL.map(|tab| names(tab).len()).iter().sum();
        assert_eq!(shown, rows.len());
    }

    /// What the two lists draw, in each state of the server's answer.
    #[test]
    fn lists_show_people_nobody_loading_and_failed() {
        let owner = Owner::new();
        owner.set();
        let state = ProfileState::new();
        let lang = RwSignal::new(Lang::Pt);
        let html = |tab, empty| {
            let on_undo = Callback::new(|_| ());
            view! { <HiddenList lang=lang state=state tab=tab empty=empty on_undo=on_undo /> }
                .to_html()
        };
        let muted = || html(ProfileTab::You, "profile-muted-empty");
        let blocked = || html(ProfileTab::Safety, "profile-blocked-empty");
        assert!(muted().contains("Carregando…"));
        state
            .rows
            .set(Rows::Loaded(blocks_answer(200, BLOCKS).expect("rows")));
        assert!(muted().contains(r#"aria-label="Voltar a ouvir Gabi""#));
        assert!(muted().contains("Conta sem nome") && !muted().contains("Duda"));
        assert!(blocked().contains(r#"aria-label="Desbloquear Duda""#));
        assert!(!blocked().contains("Gabi"));
        state.rows.set(Rows::Loaded(Vec::new()));
        assert!(muted().contains("Você não silenciou ninguém."));
        assert!(blocked().contains("Você não bloqueou ninguém."));
        state.rows.set(Rows::Failed);
        assert!(muted().contains("role=\"alert\"") && blocked().contains("role=\"alert\""));
    }

    /// What a screen reader says for a button begins with what it shows.
    #[test]
    fn undo_names_begin_with_their_text() {
        for lang in [Lang::Pt, Lang::En] {
            for kind in [HiddenKind::Mute, HiddenKind::Block] {
                let (short, long) = undo_keys(kind);
                let name = t_text(lang, long, &[("name", "Gabi")]);
                assert!(name.starts_with(&t(lang, short)), "{lang:?} {name}");
                assert!(name.contains("Gabi"), "{lang:?} {name}");
            }
        }
    }

    // The player may be on another tab when it shows, so it names the undo.
    #[test]
    fn undo_error_says_which_undo_failed() {
        for (lang, mute, block) in [
            (Lang::Pt, "voltar a ouvir", "desbloquear"),
            (Lang::En, "unmute", "unblock"),
        ] {
            let mute_text = t(lang, undo_error(HiddenKind::Mute));
            assert!(mute_text.contains(mute), "{lang:?} {mute_text}");
            let block_text = t(lang, undo_error(HiddenKind::Block));
            assert!(block_text.contains(block), "{lang:?} {block_text}");
        }
    }

    #[test]
    fn opening_starts_on_the_first_tab_with_nothing_asked() {
        let owner = Owner::new();
        owner.set();
        let state = ProfileState::new();
        state.tab.set(ProfileTab::Data);
        state.rows.set(Rows::Failed);
        state.step.set(DeleteStep::Confirming { understood: true });
        state.error.set(Some("account-error-unmute"));
        state.reset(false);
        assert_eq!(state.tab.get_untracked(), ProfileTab::You);
        assert_eq!(state.rows.get_untracked(), Rows::Loading);
        assert_eq!(state.step.get_untracked(), DeleteStep::Idle);
        assert_eq!(state.error.get_untracked(), None);
    }

    /// Closing the window does not stop a request, so opening it again must
    /// not let a second one start.
    #[test]
    fn opening_again_keeps_what_is_still_on_its_way() {
        let owner = Owner::new();
        owner.set();
        let state = ProfileState::new();
        let undo = Some(Busy::Undo("0a1b".to_string()));
        state.busy.set(undo.clone());
        state.step.set(DeleteStep::Deleting);
        state.reset(false);
        assert_eq!(state.busy.get_untracked(), undo);
        assert_eq!(state.step.get_untracked(), DeleteStep::Deleting);
    }

    /// Another tab, or the window closed: the download is the state's.
    #[test]
    fn the_data_tab_built_again_still_shows_its_download() {
        let owner = Owner::new();
        owner.set();
        let state = ProfileState::new();
        let page = || {
            let lang = RwSignal::new(Lang::En);
            Owner::new().with(|| view! { <Data lang=lang state=state /> }.to_html())
        };
        assert!(!page().contains("aria-busy"), "{}", page());
        let asked = state.download.try_update(Download::press).flatten();
        assert!(asked.is_some());
        assert!(page().contains("aria-busy"), "{}", page());
        state.reset(false);
        assert!(page().contains("aria-busy"), "{}", page());
    }

    #[test]
    fn an_older_list_never_replaces_a_newer_one() {
        let owner = Owner::new();
        owner.set();
        let state = ProfileState::new();
        let old = Rows::Loaded(blocks_answer(200, BLOCKS).expect("rows"));
        let new = Rows::Loaded(Vec::new());
        let (first, second) = (state.ask_rows(), state.ask_rows());
        state.show_rows(second, new.clone());
        state.show_rows(first, old.clone());
        assert_eq!(state.rows.get_untracked(), new);
        // Nor its failure. In order, each answer shows.
        state.show_rows(first, Rows::Failed);
        assert_eq!(state.rows.get_untracked(), new);
        let third = state.ask_rows();
        state.show_rows(third, old.clone());
        assert_eq!(state.rows.get_untracked(), old);
    }

    #[test]
    fn an_error_shows_only_while_the_window_is_open() {
        let owner = Owner::new();
        owner.set();
        let state = ProfileState::new();
        state.show_error("account-error-sign-out");
        assert_eq!(state.error.get_untracked(), None);
        state.open.set(true);
        state.show_error("account-error-sign-out");
        assert_eq!(state.error.get_untracked(), Some("account-error-sign-out"));
    }

    /// The warning is about this visit, not about the tab or the window.
    #[test]
    fn a_choice_not_saved_is_still_said_after_opening_again() {
        let owner = Owner::new();
        owner.set();
        let state = ProfileState::new();
        let lang = RwSignal::new(Lang::Pt);
        let choice = RwSignal::new(Choice::Night);
        let look = || {
            let on_theme = Callback::new(|_| ());
            view! {
                <Appearance lang=lang state=state choice=choice on_theme=on_theme
                    draw=no_drawing() />
            }
            .to_html()
        };
        assert!(!look().contains("role=\"alert\""));
        state.choice_saved(false);
        assert!(look().contains("role=\"alert\""));
        state.reset(false);
        assert!(look().contains("role=\"alert\""));
    }

    /// Before the room said how the player looks there is nothing to choose
    /// from: a choice over another look would go away as the real one comes.
    #[test]
    fn the_look_is_not_offered_before_the_server_says_it() {
        let owner = Owner::new();
        owner.set();
        let state = ProfileState::new();
        let lang = RwSignal::new(Lang::En);
        let choice = RwSignal::new(Choice::Night);
        let page = || {
            let on_theme = Callback::new(|_| ());
            view! {
                <Appearance lang=lang state=state choice=choice on_theme=on_theme
                    draw=no_drawing() />
            }
            .to_html()
        };
        let loading = t(Lang::En, "account-hidden-loading");
        let themes = |page: &str| page.matches(r#"name="theme""#).count();
        // Opening the window, or again, does not make it known.
        state.reset(false);
        let before = page();
        assert!(before.contains(&loading), "{before}");
        assert!(!before.contains("look-opt") && !before.contains("<canvas"));
        assert_eq!(themes(&before), Choice::ALL.len());

        let look = Look {
            shirt: 6,
            ..state.look.get_untracked().draft()
        };
        state.look.update(|edit| edit.follow(look));
        let after = page();
        assert!(!after.contains(&loading), "{after}");
        assert!(after.contains("look-opt") && after.contains("<canvas"));
        assert_eq!(themes(&after), Choice::ALL.len());
        assert_eq!(state.look.get_untracked().draft(), look);
    }

    /// The state of a player whose look the server said, with a new shirt.
    fn with_a_new_shirt() -> (ProfileState, Look) {
        let state = ProfileState::new();
        let saved = state.look.get_untracked().draft();
        state.look.update(|edit| {
            edit.follow(saved);
            edit.choose(|look| look.shirt = 3);
        });
        (state, saved)
    }

    #[test]
    fn the_look_chosen_stays_from_tab_to_tab_until_the_window_opens_again() {
        let owner = Owner::new();
        owner.set();
        let (state, saved) = with_a_new_shirt();
        state.tab.set(ProfileTab::Data);
        state.tab.set(ProfileTab::Look);
        assert_eq!(state.look.get_untracked().draft().shirt, 3);
        state.reset(false);
        assert_eq!(state.look.get_untracked().draft(), saved);
        assert!(!state.look.get_untracked().dirty());
    }

    /// The preview starts standing for who asked the system for less motion,
    /// here and on the first sign-in.
    #[test]
    fn opening_asks_the_system_about_motion() {
        let owner = Owner::new();
        owner.set();
        let state = ProfileState::new();
        for calm in [true, false] {
            state.reset(calm);
            assert_eq!(state.look.get_untracked().walking(), !calm);
        }
        // The page asks, and the profile is told as it opens.
        let page = css::code("src/ui/profile_window.rs");
        assert!(page.contains("calm: scene::reduced_motion(),"));
        let panel = css::code("src/profile.rs");
        assert!(panel.contains("state.reset(opening.calm);"));
        let app = css::code("src/app.rs");
        assert!(app.contains("LookEdit::new(roll_look(), scene::reduced_motion())"));
    }

    /// The line and the buttons under the editor, in each of its states.
    #[test]
    fn the_foot_of_the_look_says_what_it_can_do() {
        let owner = Owner::new();
        owner.set();
        let (state, _) = with_a_new_shirt();
        let foot = || {
            let lang = RwSignal::new(Lang::En);
            let (on_close, on_leave) = (Callback::new(|()| ()), Callback::new(|_| ()));
            view! {
                <LookFoot lang=lang state=state on_close=on_close on_leave=on_leave focus=on_close />
            }
            .to_html()
        };
        let says = |key| foot().contains(&t(Lang::En, key));
        assert!(says("look-unsaved") && says("dialog-cancel") && says("look-save"));
        assert!(!foot().contains("disabled"), "{}", foot());

        assert!(
            state
                .look
                .try_update(LookEdit::start_save)
                .flatten()
                .is_some()
        );
        assert!(says("look-saving") && !says("look-unsaved"));
        assert_eq!(foot().matches(" disabled").count(), 2, "{}", foot());

        for (why, key) in [
            (LookRefusal::Wait, "look-error-wait"),
            (LookRefusal::Network, "look-error-network"),
            (LookRefusal::Other, "look-error-generic"),
        ] {
            state.look.update(|edit| {
                edit.start_save();
                edit.answered(Err(why));
            });
            assert!(says(key) && says("dialog-cancel"), "{why:?} {}", foot());
            assert!(foot().contains("role=\"alert\""));
        }

        state.look.update(|edit| {
            edit.start_save();
            edit.answered(Ok(()));
        });
        assert!(says("look-saved") && says("dialog-close"), "{}", foot());
        assert_eq!(foot().matches(" disabled").count(), 1, "{}", foot());
    }

    /// "You don't see their messages" needs somebody it speaks of.
    #[test]
    fn the_note_on_blocked_people_needs_one() {
        let owner = Owner::new();
        owner.set();
        let state = ProfileState::new();
        let lang = RwSignal::new(Lang::Pt);
        let noted = || {
            let on_undo = Callback::new(|_| ());
            let on_leave = Callback::new(|_| ());
            view! { <Security lang=lang state=state on_undo=on_undo on_leave=on_leave /> }
                .to_html()
                .contains("nem os balões")
        };
        assert!(!noted(), "loading");
        state.rows.set(Rows::Failed);
        assert!(!noted(), "failed");
        // Two muted and nobody blocked.
        let mut rows = blocks_answer(200, BLOCKS).expect("rows");
        let blocked = rows.remove(1);
        state.rows.set(Rows::Loaded(rows));
        assert!(!noted(), "only muted");
        state.rows.set(Rows::Loaded(vec![blocked]));
        assert!(noted(), "one blocked");
    }

    #[test]
    fn menu_head_shows_the_github_login() {
        assert_eq!(
            t_text(Lang::Pt, "account-via-github", &[("login", "lia-dev")]),
            "via GitHub · @lia-dev"
        );
        assert_eq!(
            t(Lang::Pt, "account-export-hint"),
            "Um arquivo com sua conta, acessos, mensagens, progresso, projetos, amizades, quem você silenciou e bloqueou, suas denúncias, punições e recursos e o que você fez na moderação."
        );
    }

    #[test]
    fn menu_lists_hidden_players() {
        // An `id` the server might add one day is dropped on the way in.
        let rows = blocks_answer(200, BLOCKS).expect("rows");
        let shown: Vec<(Option<&str>, HiddenKind)> =
            rows.iter().map(|r| (r.name.as_deref(), r.kind)).collect();
        assert_eq!(
            shown,
            vec![
                (Some("Gabi"), HiddenKind::Mute),
                (Some("Duda"), HiddenKind::Block),
                (None, HiddenKind::Mute),
            ]
        );
        let kept = format!("{rows:?}");
        assert!(!kept.contains("4242") && !kept.contains("77"), "{kept}");
        // The undo notices name the player, or say the account has none.
        assert_eq!(
            undo_toast(rows[0].kind, shown_name(&rows[0], "?")),
            Toast::Unmuted("Gabi".to_string())
        );
        assert_eq!(
            undo_toast(rows[1].kind, shown_name(&rows[1], "?")),
            Toast::Unblocked("Duda".to_string())
        );
        assert_eq!(shown_name(&rows[2], "Unnamed"), "Unnamed");
        // The empty list, and answers that are not a list.
        assert_eq!(blocks_answer(200, "[]"), Ok(Vec::<HiddenRow>::new()));
        assert_eq!(
            blocks_answer(200, "<html>"),
            Err(crate::api::ApiError::BadBody)
        );
        assert_eq!(
            blocks_answer(401, ""),
            Err(crate::api::ApiError::Status(401))
        );
    }
}
