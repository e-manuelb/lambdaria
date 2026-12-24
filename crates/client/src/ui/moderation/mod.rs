//! The moderation panel (M9 Task 11), as in the approved reference
//! `briefs/m9-moderation` (`d-queue`, `d-mod-report`, `d-decide-ban`,
//! `d-confirm-ban`): the queue of open reports, one report, the decision and
//! its confirmation. The rules are in `moderation.rs`, `styles/moderation.css`
//! places it.
//!
//! Only the queue exists yet, so there is no row of tabs: one tab alone says
//! nothing. Task 12 brings the others: the row (`parts::Tabs`) goes under the
//! title of [`queue`] and [`report`], and each tab gets a module here.
// Book ch. 7 (modules): one file for each window, and this one for what they
// share. `queue`, `report` and `decide` are private: the page only needs
// `Moderation` and `ModState`.

mod decide;
mod queue;
mod report;

use std::time::Duration;

use lambdaria_shared::content::IslandRef;
use lambdaria_shared::moderation::Role;
use leptos::html;
use leptos::prelude::*;
use leptos::task::spawn_local;
use wasm_bindgen::JsCast;
use web_sys::HtmlElement;

use crate::api::{self, api_base};
use crate::i18n::{Lang, t};
use crate::moderation::{Desk, Form, ModError, POLL_MS, Page, Step};
use crate::net::SERVER_URL;
use crate::ui::icon::{Glyph, Icon};
use crate::ui::parts::{Button, Panel, TitleBar};
use crate::ui::report::keep_in_view;
use crate::ui::sanction::keep_keys;
use crate::ui::toast::{Toast, Toasts};

use decide::{Confirm, Decide, MESSAGE_ID};
use queue::QueueView;
use report::ReportView;

/// The id of each window's title.
const TITLE_ID: &str = "mod-title";

/// The id of the line that says how the last thing went. The window is
/// described by it, so it is read as the window takes the focus.
const NEWS_ID: &str = "mod-news";

/// The panel's state. It belongs to the page: an answer may come after the
/// panel is closed.
#[derive(Clone, Copy)]
pub struct ModState {
    pub desk: RwSignal<Desk>,
    /// The role of the account that plays. The account menu follows it.
    pub role: RwSignal<Option<Role>>,
    /// The page's notices: how a decision went shows there, over the queue.
    toasts: RwSignal<Toasts>,
}

impl ModState {
    pub fn new(toasts: RwSignal<Toasts>) -> ModState {
        ModState {
            desk: RwSignal::new(Desk::default()),
            role: RwSignal::new(None),
            toasts,
        }
    }

    pub fn is_open(self) -> bool {
        self.desk.with(Desk::is_open)
    }

    /// Changes the desk. When that ends the moderation (the role is gone),
    /// the entry in the menu goes too. What the change has to tell goes to
    /// the notices.
    // Book ch. 10 (generics): `T` is whatever the change returns, most often
    // the request to send.
    fn change<T>(self, change: impl FnOnce(&mut Desk) -> T) -> Option<T> {
        let (made, notice) = self
            .desk
            .try_update(|desk| (change(desk), desk.take_notice()))?;
        if let Some(key) = notice {
            self.toasts
                .update(|toasts| toasts.show(Toast::Moderation(key)));
        }
        if self.desk.with_untracked(Desk::is_over) {
            self.role.set(None);
        }
        Some(made)
    }

    /// Changes the desk and asks for the page of the queue it wants, if any.
    fn ask(self, change: impl FnOnce(&mut Desk) -> Option<Page>) {
        if let Some(page) = self.change(change).flatten() {
            self.fetch(page);
        }
    }

    /// Asks the server for `page`, and then for each page the answer calls
    /// for.
    fn fetch(self, page: Page) {
        spawn_local(async move {
            let mut next = Some(page);
            while let Some(page) = next {
                let answer = api::get_reports(&api_base(SERVER_URL), page).await;
                next = self.change(|desk| desk.page_came(page.n, answer)).flatten();
            }
        });
    }

    /// Changes what is written in the form.
    fn edit(self, edit: impl FnOnce(&mut Form)) {
        self.change(|desk| desk.edit(edit));
    }

    /// Shows a made-up desk (`?moderation=`).
    #[cfg(debug_assertions)]
    pub fn show(self, made_up: Desk) {
        self.change(|desk| *desk = made_up);
    }

    /// Opens the panel on the queue.
    pub fn open(self) {
        self.ask(|desk| Some(desk.open()));
    }

    fn open_report(self, id: i64) {
        let Some(ask) = self.change(|desk| desk.open_report(id)) else {
            return;
        };
        spawn_local(async move {
            let answer = api::get_report(&api_base(SERVER_URL), ask.id).await;
            self.ask(|desk| desk.report_came(ask.n, answer));
        });
    }

    /// Sends the decision on the screen, unless it is already on its way.
    fn confirm(self) {
        let Some(send) = self.change(Desk::confirm).flatten() else {
            return;
        };
        spawn_local(async move {
            let base = api_base(SERVER_URL);
            let answer = api::decide_report(&base, send.id, &send.decision).await;
            self.ask(|desk| desk.decided(send.n, answer));
        });
    }

    /// One step back: "Cancel" and "Back to the queue".
    fn back(self) {
        self.change(Desk::back);
    }

    /// Escape.
    pub fn escape(self) {
        self.change(Desk::escape);
    }

    /// Closes the panel, whatever it shows.
    pub fn close(self) {
        self.change(Desk::close);
    }
}

/// The panel, over a veil. The page draws it only while it is open.
#[component]
pub fn Moderation(
    lang: RwSignal<Lang>,
    state: ModState,
    /// An island's name, once the outline is here.
    island_name: Callback<IslandRef, Option<String>>,
    /// The panel closed by a press; the page gives the focus back.
    on_closed: Callback<()>,
) -> impl IntoView {
    let desk = state.desk;
    let leave = move |how: fn(&mut Desk)| {
        state.change(how);
        if !desk.with_untracked(Desk::is_open) {
            on_closed.run(());
        }
    };
    let dismiss = Callback::new(move |()| leave(Desk::dismiss));
    // Another moderator may decide meanwhile. A tab in the background does
    // not ask: `poll` looks at `hidden`.
    let every = Duration::from_millis(u64::from(POLL_MS));
    let timer = set_interval_with_handle(
        move || state.ask(|desk| desk.poll(document().hidden())),
        every,
    )
    .ok();
    // Book ch. 15 (Drop): the browser's timer is not a Rust value, so nothing
    // stops it by itself when the panel goes.
    on_cleanup(move || {
        if let Some(timer) = timer {
            timer.clear();
        }
    });
    // A memo, so only a new step draws a new window, not each key.
    let step = Memo::new(move |_| desk.with(Desk::step));
    let window = move || match step.get() {
        Step::Closed => ().into_any(),
        Step::Queue => view! {
            <Window state=state class="report-box mod-wide" labelled=TITLE_ID>
                <QueueView lang=lang state=state island_name=island_name on_close=dismiss />
            </Window>
        }
        .into_any(),
        Step::Report => view! {
            <Window state=state class="report-box mod-wide" labelled=report::LABELLED>
                <ReportView lang=lang state=state island_name=island_name on_close=dismiss />
            </Window>
        }
        .into_any(),
        Step::Decide => view! {
            <Window state=state class="report-box mod-form" labelled=TITLE_ID>
                <Decide lang=lang state=state on_close=dismiss />
            </Window>
        }
        .into_any(),
        Step::Confirm => view! {
            <Window state=state class="report-box mod-small" labelled=TITLE_ID>
                <Confirm lang=lang state=state on_close=dismiss />
            </Window>
        }
        .into_any(),
        Step::Ended(why) => view! {
            <Window state=state class="report-box mod-small" labelled=TITLE_ID>
                <Ended lang=lang why=why on_close=dismiss />
            </Window>
        }
        .into_any(),
    };
    let area = keep_in_view(MESSAGE_ID);
    view! {
        <div class="report-veil" on:click=move |_| leave(Desk::tap_outside)></div>
        <div class="report" style=move || area.get()>{window}</div>
    }
}

/// The dialog of one step. It takes the focus as it opens, and again when
/// the button that had it is gone (a report that left the queue), so the keys
/// never reach the game behind it.
#[component]
fn Window(
    state: ModState,
    class: &'static str,
    /// The ids of what names it.
    labelled: &'static str,
    children: Children,
) -> impl IntoView {
    let dialog = NodeRef::<html::Div>::new();
    let desk = state.desk;
    dialog.on_load(move |el| {
        // Back from a report, the focus goes to where it left the queue. A
        // report just decided has no row there, and the dialog takes it.
        let row = desk.with_untracked(|desk| {
            let at = desk.at().filter(|_| desk.step() == Step::Queue)?;
            Some(queue::open_id(at))
        });
        let button = row
            .and_then(|id| document().get_element_by_id(&id))
            .and_then(|found| found.dyn_into::<HtmlElement>().ok());
        let _ = match button {
            Some(button) => button.focus(),
            None => el.focus(),
        };
    });
    Effect::new(move |_| {
        desk.track();
        // After the page has drawn the change.
        request_animation_frame(move || {
            let lost = document()
                .active_element()
                .is_none_or(|active| active.tag_name() == "BODY");
            // `try_`: the window may be gone by the next frame.
            if let Some(dialog) = dialog.try_get_untracked().flatten()
                && lost
            {
                let _ = dialog.focus();
            }
        });
    });
    view! {
        <div class=class role="dialog" aria-modal="true" aria-labelledby=labelled
            aria-describedby=NEWS_ID tabindex="-1" node_ref=dialog
            on:keydown=|e| keep_keys(&e)>
            <Panel>{children()}</Panel>
        </div>
    }
}

/// How the last thing went, in a panel of its own. `bad` is for what went
/// wrong.
#[component]
fn News(icon: Icon, text: String, #[prop(optional)] bad: bool) -> impl IntoView {
    view! {
        <div class="mod-news" class:bad=bad id=NEWS_ID>
            <Panel><Glyph icon=icon /><span>{text}</span></Panel>
        </div>
    }
}

/// The account can no longer moderate, and why.
#[component]
fn Ended(lang: RwSignal<Lang>, why: ModError, on_close: Callback<()>) -> impl IntoView {
    let label = move |key: &'static str| Signal::derive(move || t(lang.get(), key));
    view! {
        <TitleBar title=label("mod-title") icon=Icon::Shield id=TITLE_ID
            close_label=label("dialog-close") on_close=on_close />
        <p class="mod-line" id=NEWS_ID>{label(why.key())}</p>
        <div class="report-foot">
            <Button label=label("dialog-close") on_press=on_close />
        </div>
    }
}

#[cfg(test)]
mod tests {
    use lambdaria_shared::moderation::{ContextLineView, ReportDetail};

    use super::*;
    use crate::chat_wait::tests::clock_from;
    use crate::moderation::tests::report;
    use crate::moderation::{Action, Opened};

    /// The panel on `detail`, as if the server had just sent it.
    fn opened(detail: ReportDetail) -> ModState {
        let state = ModState::new(RwSignal::new(Toasts::default()));
        state.role.set(Some(Role::Moderator));
        state.change(|desk| {
            desk.open();
            let ask = desk.open_report(detail.id);
            desk.report_came(ask.n, Ok(detail));
        });
        state
    }

    fn report_html(lang: Lang, detail: &ReportDetail) -> String {
        let island_name = Callback::new(|_: IslandRef| None);
        report::facts(lang, detail, island_name, 0, clock_from((2026, 12, 20))).to_html()
    }

    /// What players wrote is text: no tag and no link of theirs works.
    #[test]
    fn what_players_wrote_stays_text() {
        let owner = Owner::new();
        owner.set();
        let evil = "<img src=x onerror=alert(1)> https://evil.example";
        let mut detail = report(7);
        detail.details = Some(evil.to_string());
        detail.context = vec![ContextLineView {
            sender: "<b>Bo</b>".to_string(),
            text: evil.to_string(),
            at: 0,
            reported: true,
        }];
        let html = report_html(Lang::En, &detail);
        assert_eq!(html.matches("&lt;img src=x").count(), 2, "{html}");
        assert!(!html.contains("<img") && !html.contains("<b>Bo"), "{html}");
        assert!(!html.contains("<a "), "{html}");
        // The reported line says so in words, not only by its colour.
        assert!(html.contains(">reported<"), "{html}");
    }

    /// Nothing is left blank when the server has nothing.
    #[test]
    fn what_is_missing_has_words() {
        let owner = Owner::new();
        owner.set();
        let mut detail = report(7);
        detail.category = None;
        detail.reported = None;
        detail.held_name = None;
        detail.reporter_name = String::new();
        for (lang, texts) in [
            (
                Lang::En,
                [
                    "not given",
                    "somewhere else",
                    "The reporter wrote nothing.",
                    "No messages saved.",
                    "deleted account",
                    "Unnamed account",
                ],
            ),
            (
                Lang::Pt,
                [
                    "não informado",
                    "outro lugar",
                    "Quem denunciou não escreveu nada.",
                    "Nenhuma mensagem guardada.",
                    "conta excluída",
                    "Conta sem nome",
                ],
            ),
        ] {
            let html = report_html(lang, &detail);
            for text in texts {
                assert!(html.contains(text), "{text}: {html}");
            }
        }
    }

    /// The choices are radios of one name, and what a sanction needs only
    /// comes with one.
    #[test]
    fn the_form_asks_only_what_the_action_needs() {
        let owner = Owner::new();
        owner.set();
        let state = opened(report(7));
        state.change(|desk| desk.decide(Role::Moderator));
        let html = || {
            let lang = RwSignal::new(Lang::En);
            let on_close = Callback::new(|()| ());
            view! { <Decide lang=lang state=state on_close=on_close /> }.to_html()
        };
        let radios = |html: &str, name: &str| html.matches(&format!("name=\"{name}\"")).count();
        let before = html();
        assert_eq!(radios(&before, "mod-action"), 3);
        assert_eq!(radios(&before, "mod-length"), 0);
        assert!(!before.contains("<textarea"), "{before}");
        state.change(|desk| desk.edit(|form| form.choose(Action::Ban)));
        let ban = html();
        assert_eq!(radios(&ban, "mod-length"), 3, "a moderator has no year");
        assert_eq!(radios(&ban, "mod-rule"), 8);
        assert!(ban.contains("<textarea") && ban.contains("0/300"), "{ban}");
        assert!(ban.contains("Don’t say who reported."), "{ban}");
        state.change(|desk| desk.edit(|form| form.choose(Action::Dismiss)));
        assert!(!html().contains("<textarea"));
    }

    /// How a decision went is a notice of the page, shown once.
    #[test]
    fn a_decided_report_shows_a_notice() {
        let owner = Owner::new();
        owner.set();
        let state = opened(report(7));
        let shown = move || state.toasts.with_untracked(|toasts| toasts.now().cloned());
        assert_eq!(shown(), None);
        state.change(|desk| {
            desk.decide(Role::Moderator);
            desk.edit(|form| form.choose(Action::Dismiss));
            desk.review();
            let sent = desk.confirm().expect("a decision to send");
            desk.decided(sent.n, Err(ModError::AlreadyDecided));
        });
        assert_eq!(shown(), Some(Toast::Moderation("mod-already-decided")));
        state.toasts.update(Toasts::hide);
        state.change(Desk::refresh);
        assert_eq!(shown(), None);
    }

    /// The server says that the role is gone: the menu entry goes with it.
    #[test]
    fn a_lost_role_takes_the_entry_away() {
        let owner = Owner::new();
        owner.set();
        let state = ModState::new(RwSignal::new(Toasts::default()));
        state.role.set(Some(Role::Owner));
        let ask = state.change(|desk| desk.open_report(7)).unwrap();
        assert!(state.role.get_untracked().is_some());
        state.change(|desk| desk.report_came(ask.n, Err(ModError::NoRole)));
        assert_eq!(state.role.get_untracked(), None);
        assert!(
            state
                .desk
                .with_untracked(|desk| { !matches!(desk.report(), Some(Opened::Ready(_))) })
        );
    }
}
