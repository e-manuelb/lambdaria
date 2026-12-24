//! The moderation panel (M9 Tasks 11 and 12), as in the approved reference
//! `briefs/m9-moderation` (`d-queue`, `d-mod-report`, `d-decide-ban`,
//! `d-confirm-ban`): the queue of open reports, one report, the decision and
//! its confirmation; the history; and, for an owner, the moderators. The
//! rules are in `moderation.rs`, `styles/moderation.css`
//! places it.
//!
//! The queue, the history and the moderators are the tabs of one window
//! ([`Lists`]). A report has no tabs: "Back to the queue" leaves it, so no
//! tab can take a written decision away.
// Book ch. 7 (modules): one file for each tab and window, `list` and `sure`
// for what several of them draw, and this one for what all share. They are
// private: the page only needs `Moderation` and `ModState`.

mod decide;
mod history;
mod list;
mod queue;
mod report;
mod sure;
mod team;

use std::time::Duration;

use lambdaria_shared::content::IslandRef;
use lambdaria_shared::moderation::Role;
use leptos::html;
use leptos::prelude::*;
use leptos::task::spawn_local;
use wasm_bindgen::JsCast;
use web_sys::HtmlElement;

use crate::api::{self, Me, MeAnswer, api_base};
use crate::i18n::{Lang, t};
use crate::moderation::{Ask, Desk, Form, ModError, POLL_MS, SendAppoint, Step, Tab, tabs};
use crate::net::SERVER_URL;
use crate::ui::icon::{Glyph, Icon};
use crate::ui::parts::{Button, Panel, Tabs, TitleBar};
use crate::ui::report::keep_in_view;
use crate::ui::sanction::keep_keys;
use crate::ui::toast::{Toast, Toasts};

use decide::{Confirm, Decide};
use history::{HistoryView, Lift};
use queue::QueueView;
use report::ReportView;
use team::{Appoint, Remove, TeamView};

/// The id of each window's title.
const TITLE_ID: &str = "mod-title";

/// The id of what a window has to say first: how the last thing went, or
/// what is about to be confirmed. The window is described by it, so it is read
/// as the window takes the focus.
const NEWS_ID: &str = "mod-news";

/// The fields that must stay in sight over the on-screen keyboard: the
/// message (`decide::MESSAGE_ID`) and the login (`team::LOGIN_FIELD`).
const FIELDS: &str = "#mod-message-field, .mod-login input";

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

    /// The account that plays, as the server tells it: its role, and what it
    /// wrote before.
    pub fn signed_in(self, me: &Me) {
        self.change(|desk| desk.signed_in(&me.login));
        self.role.set(me.role);
    }

    /// Asks who plays, when a written decision waits for the way back to it:
    /// the session or the role may have come back since it was lost. If not,
    /// nothing changes.
    pub fn look_again(self) {
        if !self.desk.with_untracked(Desk::keeps_a_draft) {
            return;
        }
        spawn_local(async move {
            if let Ok(MeAnswer::SignedIn(me)) = api::get_me(&api_base(SERVER_URL)).await {
                self.signed_in(&me);
            }
        });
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
        if let Some(outcome) = notice {
            self.toasts
                .update(|toasts| toasts.show(Toast::Moderation(outcome)));
        }
        if self.desk.with_untracked(Desk::is_over) {
            self.role.set(None);
        }
        Some(made)
    }

    /// Changes the desk and asks for the page of a list it wants, if any.
    // Book ch. 10 (trait bounds): each list has pages of its own type, and
    // each of them turns into an `Ask`.
    fn ask<P: Into<Ask>>(self, change: impl FnOnce(&mut Desk) -> Option<P>) {
        if let Some(page) = self.change(change).flatten() {
            self.fetch(page.into());
        }
    }

    /// Asks the server for a page, and then for each page the answer calls
    /// for.
    fn fetch(self, ask: Ask) {
        spawn_local(async move {
            let base = api_base(SERVER_URL);
            let mut next = Some(ask);
            while let Some(ask) = next {
                next = match ask {
                    Ask::Queue(page) => {
                        let answer = api::get_reports(&base, page).await;
                        let more = self.change(|desk| desk.page_came(page.n, answer));
                        more.flatten().map(Ask::Queue)
                    }
                    Ask::History(page) => {
                        let answer = api::get_history(&base, page).await;
                        let more = self.change(|desk| desk.history_came(page.n, answer));
                        more.flatten().map(Ask::History)
                    }
                    Ask::Team(page) => {
                        let answer = api::get_moderators(&base, page).await;
                        let more = self.change(|desk| desk.team_came(page.n, answer));
                        more.flatten().map(Ask::Team)
                    }
                };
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

    /// Lifts the sanction on the screen, unless that is already on its way.
    fn lift(self) {
        let Some(send) = self.change(Desk::lift).flatten() else {
            return;
        };
        spawn_local(async move {
            let answer = api::lift_sanction(&api_base(SERVER_URL), send.id).await;
            self.ask(|desk| desk.lifted(send.n, answer));
        });
    }

    /// Looks a login up or appoints its player: `make` is [`Desk::find`] or
    /// [`Desk::add`].
    fn appoint(self, make: fn(&mut Desk) -> Option<SendAppoint>) {
        let Some(send) = self.change(make).flatten() else {
            return;
        };
        spawn_local(async move {
            let base = api_base(SERVER_URL);
            let answer = api::appoint_moderator(&base, &send.request).await;
            self.ask(|desk| desk.appointed(send.n, answer));
        });
    }

    /// Removes the moderator on the screen, unless that is already on its
    /// way.
    fn remove(self) {
        let Some(send) = self.change(Desk::remove).flatten() else {
            return;
        };
        spawn_local(async move {
            let answer = api::remove_moderator(&api_base(SERVER_URL), &send.handle).await;
            self.ask(|desk| desk.removed(send.n, answer));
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
    // not ask, and neither does a tab of the panel that is not the queue:
    // `poll` looks at both.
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
    // A memo, so only a new step draws a new window, not each key. The tabs
    // share one window: a new one would take the focus from the row of tabs.
    let step = Memo::new(move |_| {
        let step = desk.with(Desk::step);
        if step.tab().is_some() {
            Step::Queue
        } else {
            step
        }
    });
    let window = move || match step.get() {
        Step::Closed => ().into_any(),
        Step::Queue | Step::History | Step::Team => view! {
            <Window state=state class="report-box mod-wide" labelled=TITLE_ID>
                <Lists lang=lang state=state island_name=island_name on_close=dismiss />
            </Window>
        }
        .into_any(),
        Step::Lift => view! {
            <Window state=state class="report-box mod-small" labelled=TITLE_ID>
                <Lift lang=lang state=state on_close=dismiss />
            </Window>
        }
        .into_any(),
        Step::Appoint => view! {
            <Window state=state class="report-box mod-small" labelled=TITLE_ID>
                <Appoint lang=lang state=state on_close=dismiss />
            </Window>
        }
        .into_any(),
        Step::Remove => view! {
            <Window state=state class="report-box mod-small" labelled=TITLE_ID>
                <Remove lang=lang state=state on_close=dismiss />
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
    let area = keep_in_view(FIELDS);
    view! {
        <div class="report-veil" on:click=move |_| leave(Desk::tap_outside)></div>
        <div class="report" style=move || area.get()>{window}</div>
    }
}

/// The queue, the history and, for an owner, the moderators: one tab each.
#[component]
fn Lists(
    lang: RwSignal<Lang>,
    state: ModState,
    island_name: Callback<IslandRef, Option<String>>,
    on_close: Callback<()>,
) -> impl IntoView {
    let desk = state.desk;
    let label = move |key: &'static str| Signal::derive(move || t(lang.get(), key));
    let role = state.role.get_untracked();
    let offered: Vec<_> = tabs(role)
        .iter()
        .map(|&tab| (tab, label(tab.key())))
        .collect();
    // The last tab stays while the window goes: the step that follows has
    // none.
    let open = Memo::new(move |before: Option<&Tab>| {
        let now = desk.with(|desk| desk.step().tab());
        now.or(before.copied()).unwrap_or(Tab::Queue)
    });
    let list = move || match open.get() {
        Tab::Queue => {
            view! { <QueueView lang=lang state=state island_name=island_name /> }.into_any()
        }
        Tab::History => view! { <HistoryView lang=lang state=state /> }.into_any(),
        Tab::Team => view! { <TeamView lang=lang state=state /> }.into_any(),
    };
    view! {
        <TitleBar title=label("mod-title") icon=Icon::Shield id=TITLE_ID
            close_label=label("dialog-close") on_close=on_close />
        <Tabs label=label("mod-title") tabs=offered open=open
            on_open=Callback::new(move |tab| state.ask(|desk| desk.open_tab(tab, role)))>
            {list}
        </Tabs>
    }
}

/// What takes the focus as the window of `desk` opens, to go on from where
/// the player was: the row that was opened, or the login that was refused. A
/// selector, or `None` for the window itself.
fn focus_at(desk: &Desk) -> Option<String> {
    match desk.step() {
        Step::Queue => desk.at().map(|id| format!("#{}", queue::open_id(id))),
        Step::History => desk
            .lifting()
            .map(|entry| format!("#{}", history::lift_id(entry.id))),
        Step::Team => match desk.team.leaving() {
            Some(row) => Some(format!("#{}", team::remove_id(&row.handle))),
            // The login is still to be appointed, or was refused: its error
            // is read with the field.
            None if !desk.team.login().is_empty() => Some(team::LOGIN_FIELD.to_string()),
            None => None,
        },
        _ => None,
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
        // A row that is gone (its report was decided) leaves the focus to the
        // dialog.
        let back_at = desk
            .with_untracked(focus_at)
            .and_then(|selector| document().query_selector(&selector).ok().flatten())
            .and_then(|found| found.dyn_into::<HtmlElement>().ok());
        let _ = match back_at {
            Some(found) => found.focus(),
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
    use lambdaria_shared::moderation::{
        Appointment, ContextLineView, HistoryEntry, ModAction, ModeratorView, ReportCategory,
        ReportDetail, SanctionKind, SanctionLength, SanctionView,
    };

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

    /// The panel of an account with `role`, on `tab`, with its list as
    /// `came` answers it.
    fn on_tab(role: Role, tab: Tab, came: impl FnOnce(&mut Desk, Ask)) -> ModState {
        let state = ModState::new(RwSignal::new(Toasts::default()));
        state.role.set(Some(role));
        state.change(|desk| {
            desk.open();
            let ask = desk.open_tab(tab, Some(role)).expect("the tab opens");
            came(desk, ask);
        });
        state
    }

    /// Lia banned Ana until second 1000.
    fn banned() -> HistoryEntry {
        HistoryEntry {
            id: 5,
            at: 0,
            action: ModAction::Sanctioned,
            actor: Some("Lia".to_string()),
            target: Some("Ana".to_string()),
            report_id: None,
            sanction: Some(SanctionView {
                id: 50,
                kind: SanctionKind::Ban,
                rule: ReportCategory::Harassment,
                starts_at: 0,
                ends_at: 1000,
                lifted_at: None,
            }),
        }
    }

    /// A history with only that ban.
    fn on_history(role: Role) -> ModState {
        on_tab(role, Tab::History, |desk, ask| {
            let Ask::History(page) = ask else {
                panic!("the history is asked for");
            };
            desk.history_came(page.n, Ok(vec![banned()]));
        })
    }

    /// An owner's team, with Lia in it.
    fn on_team() -> ModState {
        on_tab(Role::Owner, Tab::Team, |desk, ask| {
            let Ask::Team(page) = ask else {
                panic!("the team is asked for");
            };
            let lia = ModeratorView {
                handle: "a1".to_string(),
                name: "Lia".to_string(),
                appointed_at: 0,
            };
            desk.team_came(page.n, Ok(vec![lia]));
        })
    }

    fn close() -> Callback<()> {
        Callback::new(|()| ())
    }

    fn lists_html(lang: Lang, state: ModState) -> String {
        let (lang, island_name) = (RwSignal::new(lang), Callback::new(|_: IslandRef| None));
        view! { <Lists lang=lang state=state island_name=island_name on_close=close() /> }.to_html()
    }

    /// The owner has a tab more, and a list that is not here yet does not
    /// pass for an empty one.
    #[test]
    fn the_tabs_follow_the_role() {
        let owner = Owner::new();
        owner.set();
        for (role, count) in [(Role::Owner, 3), (Role::Moderator, 2)] {
            for (lang, team) in [(Lang::Pt, "Moderadores"), (Lang::En, "Moderators")] {
                let html = lists_html(lang, on_tab(role, Tab::History, |_, _| ()));
                assert_eq!(html.matches("role=\"tab\"").count(), count, "{html}");
                assert_eq!(html.contains(team), role == Role::Owner, "{html}");
                let empty = t(lang, "mod-history-empty");
                assert!(!html.contains(&empty), "{html}");
            }
        }
    }

    #[test]
    fn lift_is_drawn_only_on_an_active_sanction() {
        let owner = Owner::new();
        owner.set();
        for role in [Role::Owner, Role::Moderator] {
            let state = on_history(role);
            let html = |now| {
                let lang = RwSignal::new(Lang::En);
                let clock = clock_from((2026, 12, 20));
                history::row(lang, state, banned(), role, now, clock).to_html()
            };
            let active = html(999);
            // Its name also says whose sanction.
            assert!(active.contains("Lift · Ana"), "{active}");
            let who = if role == Role::Owner { "Lia" } else { "You" };
            assert!(active.contains(who), "{active}");
            let over = html(1000);
            assert!(over.contains("banned Ana"), "{over}");
            assert!(!over.contains("Lift"), "{over}");
        }
    }

    /// Each confirmation says whom it is about, and none shows the login.
    #[test]
    fn confirmations_name_the_player() {
        let owner = Owner::new();
        owner.set();
        let lang = RwSignal::new(Lang::En);
        let state = on_team();
        state.change(|desk| {
            desk.type_login("bia-on-github".to_string());
            let sent = desk.find().expect("a login to look up");
            let found = Appointment {
                name: "Bia".to_string(),
                stored: false,
            };
            desk.appointed(sent.n, Ok(found));
        });
        let html = view! { <Appoint lang=lang state=state on_close=close() /> }.to_html();
        assert!(html.contains("Add Bia?"), "{html}");
        assert!(!html.contains("bia-on-github"), "{html}");

        let state = on_team();
        state.change(|desk| desk.ask_removal("a1"));
        let html = view! { <Remove lang=lang state=state on_close=close() /> }.to_html();
        assert!(html.contains("Remove Lia?"), "{html}");
    }

    /// After a window of the panel, the focus goes back to where it came
    /// from.
    #[test]
    fn the_focus_goes_back_to_its_row() {
        let owner = Owner::new();
        owner.set();
        let at = |state: ModState| state.desk.with_untracked(focus_at);
        let state = on_history(Role::Owner);
        assert_eq!(at(state), None);
        state.change(|desk| desk.ask_lift(5, 0));
        state.back();
        assert_eq!(at(state).as_deref(), Some("#mod-lift-5"));
        let state = on_team();
        assert_eq!(at(state), None);
        state.change(|desk| desk.ask_removal("a1"));
        state.back();
        assert_eq!(at(state).as_deref(), Some("#mod-remove-a1"));
        // A login that was refused is the last thing done.
        state.change(|desk| {
            desk.type_login("nobody".to_string());
            let sent = desk.find().expect("a login to look up");
            desk.appointed(sent.n, Err(ModError::UnknownLogin));
        });
        assert_eq!(at(state).as_deref(), Some(team::LOGIN_FIELD));
    }

    /// Why a login was refused is under its field.
    #[test]
    fn a_refused_login_says_why() {
        let owner = Owner::new();
        owner.set();
        let state = on_tab(Role::Owner, Tab::Team, |desk, _| {
            desk.find();
        });
        let html = lists_html(Lang::En, state);
        assert!(html.contains("Type the GitHub username."), "{html}");
        assert!(html.contains("aria-invalid=\"true\""), "{html}");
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
        assert_eq!(
            shown(),
            Some(Toast::Moderation("mod-already-decided".into()))
        );
        state.toasts.update(Toasts::hide);
        state.change(Desk::refresh);
        assert_eq!(shown(), None);
    }

    /// The role came back: the entry is there again, with what was written.
    /// Another account finds nothing.
    #[test]
    fn a_role_that_came_back_finds_its_draft() {
        let owner = Owner::new();
        owner.set();
        let me = |login: &str| Me {
            login: login.to_string(),
            name: None,
            lang: None,
            track: None,
            needs_profile: false,
            ban: None,
            mute: None,
            role: Some(Role::Moderator),
        };
        let state = opened(report(7));
        state.signed_in(&me("ana"));
        state.change(|desk| {
            desk.decide(Role::Moderator);
            desk.edit(|form| {
                form.choose(Action::Mute);
                form.choose_length(SanctionLength::Hour1);
                form.rule = Some(ReportCategory::Spam);
                form.message = "Read the rules.".to_string();
            });
            desk.review();
            let sent = desk.confirm().expect("a decision to send");
            desk.decided(sent.n, Err(ModError::NoRole));
        });
        let keeps = move || state.desk.with_untracked(Desk::keeps_a_draft);
        assert_eq!(state.role.get_untracked(), None);
        assert!(keeps());
        state.close();
        state.signed_in(&me("ana"));
        assert_eq!(state.role.get_untracked(), Some(Role::Moderator));
        assert!(keeps());
        state.signed_in(&me("bia"));
        assert!(!keeps());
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
