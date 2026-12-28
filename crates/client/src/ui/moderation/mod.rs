//! The moderation panel (M9 Tasks 11 and 12), as in the approved reference
//! `briefs/m9-moderation` (`d-queue`, `d-mod-report`, `d-decide-ban`,
//! `d-confirm-ban`): the queue of open reports, one report, the decision and
//! its confirmation; the history; the reports about questions (`d-questions`,
//! M9 Task 24); and, for an owner, the moderators, the appeals (`d-appeals`)
//! and the held reports. The rules are in `moderation.rs`,
//! `styles/moderation.css` places it.
//!
//! The queue, the history, the moderators, the appeals and the questions are
//! the tabs of one window ([`Lists`]). The held reports take the queue's place under its tab.
//! A report has no tabs: "Back" leaves it, so no tab can take a written
//! decision away.
// Book ch. 7 (modules): one file for each tab and window, `list` and `sure`
// for what several of them draw, and this one for what all share. They are
// private: `panel.rs`, which puts the panel on the page, only needs
// `Moderation` and `ModState`.

mod appeals;
mod decide;
mod held;
mod hide;
mod history;
mod list;
mod questions;
mod queue;
mod report;
mod requests;
mod sure;
mod team;

use std::time::Duration;

use lambdaria_shared::moderation::Role;
use leptos::html;
use leptos::prelude::*;
use leptos::task::spawn_local;
use wasm_bindgen::JsCast;
use web_sys::HtmlElement;

use crate::api::api_base;
use crate::i18n::Lang;
use crate::i18n::panel::{t, t_with};
use crate::mod_common::{ModError, Named};
use crate::moderation::{Ask, Desk, Form, POLL_MS, SendAppoint, Step, Tab, tabs};
use crate::net::SERVER_URL;
use crate::panel_link::ToPage;
use crate::ui::icon::{Glyph, Icon};
use crate::ui::parts::{Button, Panel, Tabs, TitleBar};
use crate::ui::report::keep_in_view;
use crate::ui::sanction::keep_keys;

use appeals::{AppealSure, AppealsView};
use decide::{Confirm, Decide};
use held::{HeldView, Hold, Release};
use hide::Hide;
use history::{HistoryView, Lift};
use questions::QuestionsView;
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

/// The panel's state. It lives as long as its program, not as its window: an
/// answer may come after the panel is closed.
#[derive(Clone, Copy)]
pub struct ModState {
    pub desk: RwSignal<Desk>,
    /// The role of the account that plays, as the page told it.
    pub role: RwSignal<Option<Role>>,
    /// Tells the page something: the page shows how a decision went, and has
    /// the entry of the menu.
    say: Callback<ToPage>,
}

/// What the page is told about when it changes.
#[derive(Clone, Copy)]
struct Seen {
    open: bool,
    draft: bool,
    /// Why the account can no longer moderate.
    ended: Option<ModError>,
}

impl Seen {
    fn of(desk: &Desk) -> Seen {
        Seen {
            open: desk.is_open(),
            draft: desk.keeps_a_draft(),
            ended: match desk.step() {
                Step::Ended(why) => Some(why),
                _ => None,
            },
        }
    }
}

impl ModState {
    pub fn new(say: Callback<ToPage>) -> ModState {
        ModState {
            desk: RwSignal::new(Desk::default()),
            role: RwSignal::new(None),
            say,
        }
    }

    /// The account that plays, as the server told the page: its role, and
    /// what it wrote before. Another account finds nothing.
    pub fn account(self, login: &str, role: Option<Role>) {
        self.change(|desk| desk.signed_in(login));
        self.role.set(role);
    }

    pub fn is_open(self) -> bool {
        self.desk.with(Desk::is_open)
    }

    /// Changes the desk and tells the page what it needs to know of it. When
    /// the change ends the moderation (the role is gone), the entry in the
    /// menu goes too.
    // Book ch. 10 (generics): `T` is whatever the change returns, most often
    // the request to send.
    fn change<T>(self, change: impl FnOnce(&mut Desk) -> T) -> Option<T> {
        // The page may answer at once, so nothing is said before the desk is
        // free again.
        let (made, before, now, notice) = self.desk.try_update(|desk| {
            let before = Seen::of(desk);
            let made = change(desk);
            (made, before, Seen::of(desk), desk.take_notice())
        })?;
        if let Some(outcome) = notice {
            self.say.run(ToPage::Notice {
                notice: outcome.notice(),
            });
        }
        if let Some(why) = now.ended
            && self.role.get_untracked().is_some()
        {
            self.role.set(None);
            self.say.run(match why {
                ModError::SignedOut => ToPage::SessionLost,
                _ => ToPage::RoleLost,
            });
        }
        if before.draft != now.draft {
            self.say.run(ToPage::Draft { kept: now.draft });
        }
        if before.open != now.open {
            self.say.run(if now.open {
                ToPage::Opened
            } else {
                ToPage::Closed
            });
        }
        Some(made)
    }

    /// Changes the desk and asks for the page of a list, or the report, it
    /// wants, if any.
    // Book ch. 10 (trait bounds): each list has pages of its own type, and
    // each of them turns into an `Ask`.
    fn ask<P: Into<Ask>>(self, change: impl FnOnce(&mut Desk) -> Option<P>) {
        if let Some(page) = self.change(change).flatten() {
            self.fetch(page.into());
        }
    }

    /// Asks the server for a page or a report, and then for whatever the
    /// answer calls for.
    fn fetch(self, ask: Ask) {
        spawn_local(async move {
            let base = api_base(SERVER_URL);
            let mut next = Some(ask);
            while let Some(ask) = next {
                next = match ask {
                    Ask::Queue(page) => {
                        let answer = requests::get_reports(&base, page).await;
                        let more = self.change(|desk| desk.page_came(page.n, answer));
                        more.flatten().map(Ask::Queue)
                    }
                    Ask::History(page) => {
                        let answer = requests::get_history(&base, page).await;
                        let more = self.change(|desk| desk.history_came(page.n, answer));
                        more.flatten().map(Ask::History)
                    }
                    Ask::Team(page) => {
                        let answer = requests::get_moderators(&base, page).await;
                        let more = self.change(|desk| desk.team_came(page.n, answer));
                        more.flatten().map(Ask::Team)
                    }
                    Ask::Held(page) => {
                        let answer = requests::get_held(&base, page).await;
                        let more = self.change(|desk| desk.held_came(page.n, answer));
                        more.flatten().map(Ask::Held)
                    }
                    Ask::Appeals(page) => {
                        let answer = requests::get_appeals(&base, page).await;
                        let more = self.change(|desk| desk.appeals_came(page.n, answer));
                        more.flatten().map(Ask::Appeals)
                    }
                    Ask::Questions(page) => {
                        let answer = requests::get_questions(&base, page).await;
                        let more = self.change(|desk| desk.questions_came(page.n, answer));
                        more.flatten().map(Ask::Questions)
                    }
                    Ask::Report(ask) => {
                        let answer = requests::get_report(&base, ask.id).await;
                        self.change(|desk| desk.report_came(ask.n, answer))
                            .flatten()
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
        self.ask(|desk| Some(desk.open_report(id)));
    }

    /// The held reports, if the account that plays is an owner's.
    fn open_held(self) {
        let role = self.role.get_untracked();
        self.ask(|desk| desk.open_held(role));
    }

    fn open_held_report(self, id: i64) {
        self.ask(|desk| Some(desk.open_held_report(id)));
    }

    /// Sends the decision on the screen, unless it is already on its way.
    fn confirm(self) {
        let Some(send) = self.change(Desk::confirm).flatten() else {
            return;
        };
        spawn_local(async move {
            let base = api_base(SERVER_URL);
            let answer = requests::decide_report(&base, send.id, &send.decision).await;
            self.ask(|desk| desk.decided(send.n, answer));
        });
    }

    /// Holds or releases the report on the screen, whichever is being
    /// confirmed, unless that is already on its way.
    fn hold(self) {
        let Some(send) = self.change(Desk::hold).flatten() else {
            return;
        };
        spawn_local(async move {
            let answer = requests::hold_report(&api_base(SERVER_URL), send.id, send.hold).await;
            self.ask(|desk| desk.held_changed(send.n, answer));
        });
    }

    /// Hides the message of the report on the screen, unless that is already on
    /// its way.
    fn hide(self) {
        let Some(send) = self.change(Desk::hide).flatten() else {
            return;
        };
        spawn_local(async move {
            let answer = requests::hide_message(&api_base(SERVER_URL), send.id).await;
            self.ask(|desk| desk.message_hidden(send.n, answer));
        });
    }

    /// Lifts the sanction on the screen, unless that is already on its way.
    fn lift(self) {
        let Some(send) = self.change(Desk::lift).flatten() else {
            return;
        };
        spawn_local(async move {
            let answer = requests::lift_sanction(&api_base(SERVER_URL), send.id).await;
            self.ask(|desk| desk.lifted(send.n, answer));
        });
    }

    /// The report of the appeal `id`, if it has one.
    fn open_appeal_report(self, id: i64) {
        self.ask(|desk| desk.open_appeal_report(id));
    }

    /// Keeps or lifts the sanction of the appeal on the screen, unless that
    /// is already on its way.
    fn decide_appeal(self) {
        let Some(send) = self.change(Desk::decide_appeal).flatten() else {
            return;
        };
        spawn_local(async move {
            let answer =
                requests::decide_appeal(&api_base(SERVER_URL), send.id, send.outcome).await;
            self.ask(|desk| desk.appeal_decided(send.n, answer));
        });
    }

    /// Closes the reports about a question, unless a closing is already on
    /// its way.
    fn close_question(self, id: i64) {
        let Some(send) = self.change(|desk| desk.close_question(id)).flatten() else {
            return;
        };
        spawn_local(async move {
            let answer = requests::close_question(&api_base(SERVER_URL), send.id).await;
            self.ask(|desk| desk.question_closed(send.n, answer));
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
            let answer = requests::appoint_moderator(&base, &send.request).await;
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
            let answer = requests::remove_moderator(&api_base(SERVER_URL), &send.handle).await;
            self.ask(|desk| desk.removed(send.n, answer));
        });
    }

    /// One step back: "Cancel" and "Back".
    fn back(self) {
        self.ask(Desk::back);
    }

    /// Escape.
    pub fn escape(self) {
        self.ask(Desk::escape);
    }

    /// Another tab of the account plays now.
    pub fn taken_over(self) {
        self.change(Desk::taken_over);
    }

    /// The page wants it closed.
    pub fn close(self) {
        self.change(Desk::close);
    }
}

/// The panel, over a veil. `panel.rs` draws it only while it is open.
#[component]
pub fn Moderation(
    lang: RwSignal<Lang>,
    state: ModState,
    /// The content's names, once the outline is here.
    content_name: Callback<Named, Option<String>>,
) -> impl IntoView {
    let desk = state.desk;
    // The page is told when that closes the panel, and takes the focus back.
    let leave = move |how: fn(&mut Desk)| {
        state.change(how);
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
        Step::Queue | Step::Held | Step::History | Step::Team | Step::Appeals | Step::Questions => {
            view! {
                <Window state=state class="report-box mod-wide" labelled=TITLE_ID>
                    <Lists lang=lang state=state content_name=content_name on_close=dismiss />
                </Window>
            }
            .into_any()
        }
        Step::Hold => view! {
            <Window state=state class="report-box mod-small mod-keep" labelled=TITLE_ID>
                <Hold lang=lang state=state on_close=dismiss />
            </Window>
        }
        .into_any(),
        Step::Release => view! {
            <Window state=state class="report-box mod-small mod-keep" labelled=TITLE_ID>
                <Release lang=lang state=state on_close=dismiss />
            </Window>
        }
        .into_any(),
        Step::Hide => view! {
            <Window state=state class="report-box mod-small" labelled=TITLE_ID>
                <Hide lang=lang state=state on_close=dismiss />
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
        Step::Appeal => view! {
            <Window state=state class="report-box mod-small" labelled=TITLE_ID>
                <AppealSure lang=lang state=state on_close=dismiss />
            </Window>
        }
        .into_any(),
        Step::Report => view! {
            <Window state=state class="report-box mod-wide" labelled=report::LABELLED>
                <ReportView lang=lang state=state content_name=content_name on_close=dismiss />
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
                <Ended lang=lang state=state why=why on_close=dismiss />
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

/// The queue, the history, the questions and, for an owner, the moderators
/// and the appeals: one tab each.
/// The held reports are under the queue's.
#[component]
fn Lists(
    lang: RwSignal<Lang>,
    state: ModState,
    content_name: Callback<Named, Option<String>>,
    on_close: Callback<()>,
) -> impl IntoView {
    let desk = state.desk;
    let label = move |key: &'static str| Signal::derive(move || t(lang.get(), key));
    let role = state.role.get_untracked();
    let offered: Vec<_> = tabs(role)
        .iter()
        .map(|&tab| (tab, label(tab.key())))
        .collect();
    // The last list stays while the window goes: the step that follows is
    // none.
    let shown = Memo::new(move |before: Option<&Step>| {
        let now = desk.with(Desk::step);
        match before {
            Some(before) if now.tab().is_none() => *before,
            _ => now,
        }
    });
    let open = Memo::new(move |_| shown.get().tab().unwrap_or(Tab::Queue));
    let list = move || match shown.get() {
        Step::Held => view! { <HeldView lang=lang state=state /> }.into_any(),
        Step::History => view! { <HistoryView lang=lang state=state /> }.into_any(),
        Step::Team => view! { <TeamView lang=lang state=state /> }.into_any(),
        Step::Appeals => view! { <AppealsView lang=lang state=state /> }.into_any(),
        Step::Questions => view! { <QuestionsView lang=lang state=state /> }.into_any(),
        _ => view! { <QueueView lang=lang state=state content_name=content_name /> }.into_any(),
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
/// the player was: the row or the list that was opened, the reported message,
/// or the login that was refused. A selector, or `None` for the window itself.
fn focus_at(desk: &Desk) -> Option<String> {
    match desk.step() {
        Step::Queue if desk.left_held() => Some(format!("#{}", queue::HELD_ID)),
        Step::Queue | Step::Held => desk.at().map(|id| format!("#{}", queue::open_id(id))),
        Step::Report if desk.left_hide() => Some(format!("#{}", hide::HIDE_ID)),
        Step::History => desk
            .lifting()
            .map(|entry| format!("#{}", history::lift_id(entry.id))),
        Step::Appeals => appeals::back_at(desk).map(|id| format!("#{id}")),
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
/// the button that had it is gone (a report that left the queue, or the way
/// into the held ones), so the keys never reach the game behind it.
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
    // A row that is gone (its report was decided) leaves the focus to the
    // dialog.
    let take_focus = move |dialog: web_sys::HtmlDivElement| {
        let back_at = desk
            .with_untracked(focus_at)
            .and_then(|selector| document().query_selector(&selector).ok().flatten())
            .and_then(|found| found.dyn_into::<HtmlElement>().ok());
        let _ = match back_at {
            Some(found) => found.focus(),
            None => dialog.focus(),
        };
    };
    dialog.on_load(take_focus);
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
                take_focus(dialog);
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
fn News(
    icon: Icon,
    text: String,
    #[prop(optional)] bad: bool,
    /// `None` for one that does not describe the window.
    #[prop(default = Some(NEWS_ID))]
    id: Option<&'static str>,
) -> impl IntoView {
    view! {
        <div class="mod-news" class:bad=bad id=id>
            <Panel><Glyph icon=icon /><span>{text}</span></Panel>
        </div>
    }
}

/// What went wrong with a held report, over the report or the list it leads
/// back to. That window has just opened, and is described by it.
#[component]
fn Problem(lang: RwSignal<Lang>, state: ModState) -> impl IntoView {
    let desk = state.desk;
    let problem = Memo::new(move |_| desk.with(Desk::problem));
    move || {
        problem.get().map(|key| {
            let (icon, bad) = match key {
                // Someone else did what was asked for: nothing is wrong.
                "mod-already-held" => (Icon::Info, false),
                "mod-unsure-offline" => (Icon::Offline, true),
                _ => (Icon::Warn, true),
            };
            view! { <News icon=icon bad=bad text=t(lang.get(), key) /> }
        })
    }
}

/// The account can no longer moderate, and why. When the page has to be loaded
/// again, what was written is here to be copied.
#[component]
fn Ended(
    lang: RwSignal<Lang>,
    state: ModState,
    why: ModError,
    on_close: Callback<()>,
) -> impl IntoView {
    let label = move |key: &'static str| Signal::derive(move || t(lang.get(), key));
    let written = move || {
        let kept = state.desk.with(|desk| {
            let messages = desk.kept_messages().filter(|_| why.asks_to_reload());
            // Book ch. 13 (iterators): the list is owned, so nothing stays
            // borrowed from the desk once it is on the page.
            messages
                .map(|(id, message)| (id, message.to_string()))
                .collect::<Vec<_>>()
        });
        let lang = lang.get();
        let one = |(id, message): (i64, String)| {
            view! {
                <p class="report-small">{t_with(lang, "mod-report-title", &[("n", id)])}</p>
                <p class="mod-words mod-kept">{message}</p>
            }
        };
        kept.into_iter().map(one).collect::<Vec<_>>()
    };
    view! {
        <TitleBar title=label("mod-title") icon=Icon::Shield id=TITLE_ID
            close_label=label("dialog-close") on_close=on_close />
        <div class="ui-scroll mod-line">
            <p id=NEWS_ID>
                {move || t(lang.get(), state.desk.with(|desk| desk.ended_key(why)))}
            </p>
            {written}
        </div>
        <div class="report-foot">
            <Button label=label("dialog-close") on_press=on_close />
        </div>
    }
}

#[cfg(test)]
mod tests {
    use lambdaria_shared::moderation::{
        AppealEntry, AppealOutcome, Appointment, ContextLineView, HeldSummary, HistoryEntry,
        MessageState, ModAction, ModeratorView, QuestionReports, ReportCategory, ReportDetail,
        ReportStatus, SanctionKind, SanctionLength, SanctionView,
    };

    use super::*;
    use crate::chat_wait::tests::clock_from;
    use crate::moderation::appeals::tests::appeal;
    use crate::moderation::questions::tests::group;
    use crate::moderation::tests::report;
    use crate::moderation::{Action, Opened, Outcome};

    /// A panel that was just loaded, and what it told the page so far.
    fn state_and_told() -> (ModState, StoredValue<Vec<ToPage>>) {
        let told = StoredValue::new(Vec::new());
        let say = Callback::new(move |message: ToPage| {
            told.update_value(|told| told.push(message));
        });
        (ModState::new(say), told)
    }

    fn new_state() -> ModState {
        state_and_told().0
    }

    /// The panel on `detail`, as if the server had just sent it.
    fn opened(detail: ReportDetail) -> ModState {
        let state = new_state();
        state.role.set(Some(Role::Moderator));
        state.change(|desk| {
            desk.open();
            let ask = desk.open_report(detail.id);
            desk.report_came(ask.n, Ok(detail));
        });
        state
    }

    fn report_html(lang: Lang, detail: &ReportDetail) -> String {
        let content_name = Callback::new(|_: Named| None);
        let clock = clock_from((2026, 12, 20));
        report::facts(lang, detail, None, content_name, 0, clock).to_html()
    }

    /// Report 7, about a line of Bo's that stands as `message` says.
    fn about(message: Option<MessageState>) -> ReportDetail {
        let line = |sender: &str, reported| ContextLineView {
            sender: sender.to_string(),
            text: "oi".to_string(),
            at: 0,
            reported,
        };
        ReportDetail {
            message,
            context: vec![line("Ana", false), line("Bo", true)],
            ..report(7)
        }
    }

    /// The report on the screen, with what stands beside the reported line.
    fn message_html(lang: Lang, state: ModState, detail: &ReportDetail) -> String {
        let content_name = Callback::new(|_: Named| None);
        let clock = clock_from((2026, 12, 20));
        let action = hide::action(lang, state, detail);
        report::facts(lang, detail, action, content_name, 0, clock).to_html()
    }

    /// The button is there while the players see the message, and then the
    /// line that says what became of it.
    #[test]
    fn the_reported_line_has_the_button_or_the_state() {
        let owner = Owner::new();
        owner.set();
        for (lang, hide, hidden, gone) in [
            (
                Lang::Pt,
                "Ocultar mensagem",
                "Oculta para os outros jogadores",
                "Esta mensagem não existe mais.",
            ),
            (
                Lang::En,
                "Hide message",
                "Hidden from other players",
                "This message no longer exists.",
            ),
        ] {
            for (message, shown) in [
                (None, None),
                (Some(MessageState::Shown), Some(hide)),
                (Some(MessageState::Hidden), Some(hidden)),
                (Some(MessageState::Gone), Some(gone)),
            ] {
                let detail = about(message);
                let html = message_html(lang, opened(detail.clone()), &detail);
                for text in [hide, hidden, gone] {
                    assert_eq!(html.contains(text), shown == Some(text), "{text}: {html}");
                }
                let count = html.matches("id=\"mod-hide\"").count();
                assert_eq!(count, usize::from(shown.is_some()), "{html}");
                let button = message == Some(MessageState::Shown);
                assert_eq!(html.contains("<button"), button, "{html}");
            }
        }
    }

    /// A decided report has the button too, and a held one only an owner's.
    #[test]
    fn a_held_report_has_the_button_only_for_an_owner() {
        let owner = Owner::new();
        owner.set();
        let mut detail = about(Some(MessageState::Shown));
        detail.status = ReportStatus::Dismissed;
        let state = opened(detail.clone());
        assert!(message_html(Lang::En, state, &detail).contains("Hide message"));
        detail.held = true;
        assert!(!message_html(Lang::En, state, &detail).contains("Hide message"));
        let state = on_held_report(detail.clone());
        assert!(message_html(Lang::En, state, &detail).contains("Hide message"));
    }

    /// The window says who still sees the message, keeps the reason of a
    /// refusal, and gives the focus back to what stands beside the line.
    #[test]
    fn the_window_about_a_message_asks_and_goes_back() {
        let owner = Owner::new();
        owner.set();
        let state = opened(about(Some(MessageState::Shown)));
        let at = |state: ModState| state.desk.with_untracked(focus_at);
        let html = |lang: Lang| {
            let lang = RwSignal::new(lang);
            view! { <Hide lang=lang state=state on_close=close() /> }.to_html()
        };
        assert_eq!(at(state), None);
        state.change(|desk| desk.ask_hide(Some(Role::Moderator)));
        for lang in [Lang::Pt, Lang::En] {
            let html = html(lang);
            for key in [
                "mod-hide-title",
                "mod-hide-lead",
                "mod-hide-author",
                "mod-hide-report",
                "mod-hide-final",
                "mod-hide-confirm",
            ] {
                assert!(html.contains(&t(lang, key)), "{key}: {html}");
            }
            assert!(!html.contains(&t(lang, "mod-hide-sending")), "{html}");
        }
        let sent = state.change(Desk::hide).flatten().expect("it goes out");
        assert!(html(Lang::En).contains(&t(Lang::En, "mod-hide-sending")));
        state.change(|desk| desk.message_hidden(sent.n, Err(ModError::NoHoldKey)));
        assert!(html(Lang::En).contains(&t(Lang::En, "mod-hide-no-key")));
        state.back();
        assert_eq!(at(state).as_deref(), Some("#mod-hide"));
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

    /// The choices are radios of one name, what a sanction needs only comes
    /// with one, and a reset asks for the message alone.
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
        assert_eq!(radios(&before, "mod-action"), 4);
        assert_eq!(radios(&before, "mod-length"), 0);
        assert!(!before.contains("<textarea"), "{before}");
        state.change(|desk| desk.edit(|form| form.choose(Action::Ban)));
        let ban = html();
        assert_eq!(radios(&ban, "mod-length"), 3, "a moderator has no year");
        assert_eq!(radios(&ban, "mod-rule"), 8);
        assert!(ban.contains("<textarea") && ban.contains("0/300"), "{ban}");
        assert!(ban.contains("Don’t say who reported."), "{ban}");
        state.change(|desk| desk.edit(|form| form.choose(Action::ResetName)));
        let reset = html();
        assert_eq!(radios(&reset, "mod-length"), 0);
        assert_eq!(radios(&reset, "mod-rule"), 0);
        assert!(reset.contains("<textarea"), "{reset}");
        assert!(reset.contains("Don’t say who reported."), "{reset}");
        state.change(|desk| desk.edit(|form| form.choose(Action::Dismiss)));
        assert!(!html().contains("<textarea"));
    }

    /// The panel of an account with `role`, on `tab`, with its list as
    /// `came` answers it.
    fn on_tab(role: Role, tab: Tab, came: impl FnOnce(&mut Desk, Ask)) -> ModState {
        let state = new_state();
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
        let (lang, content_name) = (RwSignal::new(lang), Callback::new(|_: Named| None));
        view! { <Lists lang=lang state=state content_name=content_name on_close=close() /> }
            .to_html()
    }

    /// The owner has two tabs more, and a list that is not here yet does not
    /// pass for an empty one.
    #[test]
    fn the_tabs_follow_the_role() {
        let owner = Owner::new();
        owner.set();
        for (role, count) in [(Role::Owner, 5), (Role::Moderator, 3)] {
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

    fn held_row(id: i64, status: ReportStatus) -> HeldSummary {
        HeldSummary {
            id,
            reported_at: 0,
            held_at: 0,
            status,
            release_deletes: false,
        }
    }

    /// An owner's panel on the held reports `rows`.
    fn on_held(rows: Vec<HeldSummary>) -> ModState {
        let state = new_state();
        state.role.set(Some(Role::Owner));
        state.change(|desk| {
            desk.open();
            let page = desk.open_held(Some(Role::Owner)).expect("an owner's list");
            desk.held_came(page.n, Ok(rows));
        });
        state
    }

    /// The same, with `detail` open.
    fn on_held_report(detail: ReportDetail) -> ModState {
        let state = on_held(vec![held_row(detail.id, detail.status)]);
        state.change(|desk| {
            let ask = desk.open_held_report(detail.id);
            desk.report_came(ask.n, Ok(detail));
        });
        state
    }

    /// The buttons under a report.
    fn foot_html(state: ModState, detail: &ReportDetail) -> String {
        report::foot(Lang::En, state, detail).to_html()
    }

    /// The way to the held reports is there for an owner, whatever the queue
    /// shows, and never for a moderator, who has no list either.
    #[test]
    fn only_an_owner_has_the_held_reports() {
        let owner = Owner::new();
        owner.set();
        for (role, buttons) in [(Role::Owner, 1), (Role::Moderator, 0)] {
            for came in [None, Some(Ok(Vec::new())), Some(Err(ModError::Offline))] {
                let state = new_state();
                state.role.set(Some(role));
                state.change(|desk| {
                    let page = desk.open();
                    if let Some(answer) = came {
                        desk.page_came(page.n, answer);
                    }
                });
                let html = lists_html(Lang::En, state);
                assert_eq!(html.matches(queue::HELD_ID).count(), buttons, "{html}");
            }
        }
        let state = on_held(Vec::new());
        for (lang, none) in [
            (Lang::Pt, "Nenhuma denúncia guardada."),
            (Lang::En, "No held reports."),
        ] {
            state.role.set(Some(Role::Owner));
            let html = lists_html(lang, state);
            assert!(html.contains(none), "{html}");
            assert_eq!(html.matches("aria-selected=\"true\"").count(), 1);
            // Whatever the desk says, a moderator is shown none of it.
            state.role.set(Some(Role::Moderator));
            let html = lists_html(lang, state);
            assert!(!html.contains(none), "{html}");
            assert!(!html.contains("mod-held-title"), "{html}");
        }
    }

    /// Each row has its number, both days and its status in words.
    #[test]
    fn a_held_row_says_how_it_stands() {
        let owner = Owner::new();
        owner.set();
        let state = on_held(Vec::new());
        let html = |lang, status| {
            let clock = clock_from((2026, 12, 20));
            let row = HeldSummary {
                held_at: 86_400,
                ..held_row(37, status)
            };
            held::row_view(lang, state, row, 86_400, clock).to_html()
        };
        for (lang, words) in [
            (Lang::Pt, ["sem decisão", "arquivada", "com medida"]),
            (Lang::En, ["not decided", "dismissed", "action taken"]),
        ] {
            let all = [
                ReportStatus::Open,
                ReportStatus::Dismissed,
                ReportStatus::Acted,
            ];
            for (status, word) in all.into_iter().zip(words) {
                let html = html(lang, status);
                assert!(html.contains(word), "{word}: {html}");
            }
        }
        let html = html(Lang::En, ReportStatus::Open);
        assert!(
            html.contains("Made Dec\u{a0}20 · Held Dec\u{a0}21"),
            "{html}"
        );
        // Its name also says which report.
        assert!(html.contains("Open · Report 37"), "{html}");
    }

    /// The next page failed: the button under the rows tries again, and no
    /// line calls the rows old.
    #[test]
    fn a_failed_page_of_held_reports_offers_another_try() {
        const TEXTS: list::Texts = list::Texts {
            empty: "mod-held-empty",
            empty_icon: Icon::Lock,
            failed: "mod-held-load-failed",
            failed_icon: Icon::Offline,
            stale: "mod-held-stale",
        };
        let owner = Owner::new();
        owner.set();
        let rows = (1..=30).map(|id| held_row(id, ReportStatus::Open));
        let state = on_held(rows.collect());
        // The rows themselves need the browser's clock.
        let html = || {
            let nothing = Callback::new(|()| ());
            view! {
                <list::Listing lang=RwSignal::new(Lang::En) state=state texts=TEXTS
                    pages=|desk: &Desk| &desk.held again=true more_again=true
                    refresh=nothing more=nothing>
                    "the rows"
                </list::Listing>
            }
            .to_html()
        };
        assert!(html().contains("Show 30 more"), "{}", html());
        state.change(|desk| {
            let page = desk.more_held().expect("a full page has a next one");
            desk.held_came(page.n, Err(ModError::Offline));
        });
        let html = html();
        assert!(html.contains("the rows"), "{html}");
        assert!(html.contains("Could not load the list."), "{html}");
        assert_eq!(html.matches("Try again").count(), 1, "{html}");
        assert!(!html.contains("Show 30 more"), "{html}");
        assert!(!html.contains("may be out of date"), "{html}");
    }

    /// The same for the history: the next page is what is missing.
    #[test]
    fn a_failed_page_of_the_history_offers_another_try() {
        let owner = Owner::new();
        owner.set();
        let state = on_tab(Role::Owner, Tab::History, |desk, ask| {
            let Ask::History(page) = ask else {
                panic!("the history is asked for");
            };
            let rows = (1..=30).rev().map(|id| HistoryEntry { id, ..banned() });
            desk.history_came(page.n, Ok(rows.collect()));
            let page = desk.more_history().expect("a full page has a next one");
            desk.history_came(page.n, Err(ModError::Offline));
        });
        for (lang, failed, again) in [
            (
                Lang::Pt,
                "Não deu para carregar o histórico.",
                "Tentar de novo",
            ),
            (Lang::En, "Could not load the history.", "Try again"),
        ] {
            let lang = RwSignal::new(lang);
            let html = view! {
                <history::HistoryList lang=lang state=state>"the rows"</history::HistoryList>
            }
            .to_html();
            assert!(html.contains("the rows") && html.contains(failed), "{html}");
            assert_eq!(html.matches(again).count(), 1, "{html}");
            let stale = t(lang.get_untracked(), "mod-history-stale");
            assert!(!html.contains(&stale), "{html}");
        }
    }

    /// An owner's panel on the appeals, as `came` answers.
    fn on_appeals(came: Result<Vec<AppealEntry>, ModError>) -> ModState {
        on_tab(Role::Owner, Tab::Appeals, |desk, ask| {
            let Ask::Appeals(page) = ask else {
                panic!("the appeals are asked for");
            };
            desk.appeals_came(page.n, came);
        })
    }

    /// Whose appeal, which sanction, what was said and what the player wrote,
    /// as text, with what can be done. "See the report" needs one.
    #[test]
    fn an_appeal_shows_what_is_needed_to_decide() {
        let owner = Owner::new();
        owner.set();
        let state = on_appeals(Ok(Vec::new()));
        let html = |lang, entry| {
            let clock = clock_from((2026, 12, 20));
            appeals::row_view(lang, state, entry, 86_400, clock).to_html()
        };
        for (lang, words) in [
            (
                Lang::Pt,
                [
                    "Ver a denúncia · Ana",
                    "Manter · Ana",
                    "Retirar punição · Ana",
                ],
            ),
            (
                Lang::En,
                ["See the report · Ana", "Keep · Ana", "Lift sanction · Ana"],
            ),
        ] {
            let html = html(lang, appeal(3));
            for text in words
                .into_iter()
                .chain(["Foi uma piada.", "Leia as regras."])
            {
                assert!(html.contains(text), "{text}: {html}");
            }
        }
        let evil = AppealEntry {
            text: "<img src=x>".to_string(),
            report_id: None,
            name: String::new(),
            ..appeal(3)
        };
        let html = html(Lang::En, evil);
        assert!(!html.contains("<img"), "{html}");
        assert!(!html.contains("See the report"), "{html}");
        assert!(html.contains("Unnamed account"), "{html}");
    }

    /// Loading, empty and failed never pass for one another, and a moderator
    /// is shown none of it.
    #[test]
    fn the_appeals_say_why_there_are_none() {
        let owner = Owner::new();
        owner.set();
        for (lang, none, failed, again) in [
            (
                Lang::Pt,
                "Nenhum recurso esperando.",
                "Não deu para carregar a lista.",
                "Tentar de novo",
            ),
            (
                Lang::En,
                "No appeals waiting.",
                "Could not load the list.",
                "Try again",
            ),
        ] {
            let has = |state| {
                let html = lists_html(lang, state);
                [none, failed, again].map(|text| html.contains(text))
            };
            let loading = on_tab(Role::Owner, Tab::Appeals, |_, _| ());
            assert_eq!(has(loading), [false; 3]);
            let empty = on_appeals(Ok(Vec::new()));
            assert_eq!(has(empty), [true, false, false]);
            assert_eq!(has(on_appeals(Err(ModError::Offline))), [false, true, true]);
            empty.role.set(Some(Role::Moderator));
            assert_eq!(has(empty), [false; 3]);
        }
    }

    /// A moderator's panel on the questions, as `came` answers.
    fn on_questions(came: Result<QuestionReports, ModError>) -> ModState {
        on_tab(Role::Moderator, Tab::Questions, |desk, ask| {
            let Ask::Questions(page) = ask else {
                panic!("the questions are asked for");
            };
            desk.questions_came(page.n, came);
        })
    }

    fn some_questions() -> QuestionReports {
        QuestionReports {
            groups: vec![group(&[3, 4]), group(&[5])],
            more: false,
        }
    }

    /// Which question, how many, what each report says and where it was, as
    /// text, and a button that says what it closes.
    #[test]
    fn a_question_shows_what_its_reports_say() {
        let owner = Owner::new();
        owner.set();
        let state = on_questions(Ok(some_questions()));
        let html = |lang, group| {
            let clock = clock_from((2026, 12, 20));
            questions::card(lang, state, group, 86_400, clock).to_html()
        };
        for (lang, words) in [
            (
                Lang::Pt,
                [
                    "ownership · c1-q3 · variante java · PT",
                    ">2 avisos<",
                    "Lição · 20/12 · 0:00",
                    "aria-label=\"Fechar aviso · ownership · c1-q3 ·",
                ],
            ),
            (
                Lang::En,
                [
                    "ownership · c1-q3 · variant java · PT",
                    ">2 notes<",
                    "Lesson · Dec\u{a0}20 · 0:00",
                    "aria-label=\"Close note · ownership · c1-q3 ·",
                ],
            ),
        ] {
            let html = html(lang, group(&[3, 4]));
            for text in words {
                assert!(html.contains(text), "{text}: {html}");
            }
            assert_eq!(html.matches("Option B compiles too.").count(), 2, "{html}");
            assert!(!html.contains(&t(lang, "mod-questions-changed")), "{html}");
        }
        let mut evil = group(&[3]);
        evil.reports[0].text = Some("<img src=x>".to_string());
        let html = html(Lang::En, evil);
        assert!(!html.contains("<img"), "{html}");
        assert!(html.contains(">1 note<"), "{html}");
    }

    /// The questions changed since, and reports that did not come: in words.
    #[test]
    fn a_question_says_what_may_be_out_of_date() {
        let owner = Owner::new();
        owner.set();
        let state = on_questions(Ok(some_questions()));
        let mut old = group(&[3, 4]);
        old.reports[0].same_version = false;
        old.open = 9;
        let clock = clock_from((2026, 12, 20));
        let html = questions::card(Lang::En, state, old, 86_400, clock).to_html();
        let changed = t(Lang::En, "mod-questions-changed");
        assert_eq!(html.matches(&changed).count(), 1, "only the old one");
        assert!(html.contains(">9 notes<"), "{html}");
        assert!(html.contains("7 more notes are not shown here"), "{html}");
    }

    /// The pressed button is busy, the others wait, and a failure says why in
    /// words, on its own card.
    #[test]
    fn closing_a_question_shows_on_its_card() {
        let owner = Owner::new();
        owner.set();
        let state = on_questions(Ok(some_questions()));
        let html = |ids: &[i64]| {
            let clock = clock_from((2026, 12, 20));
            questions::card(Lang::En, state, group(ids), 86_400, clock).to_html()
        };
        let send = state.change(|desk| desk.close_question(3)).flatten();
        let send = send.expect("the group is there");
        assert!(html(&[3, 4]).contains("aria-busy=\"true\""));
        let other = html(&[5]);
        assert!(!other.contains("aria-busy"), "{other}");
        assert!(other.contains(" disabled"), "{other}");
        state.change(|desk| desk.question_closed(send.n, Err(ModError::Busy)));
        let why = t(Lang::En, "mod-error-busy");
        assert!(html(&[3, 4]).contains(&why));
        assert!(!html(&[5]).contains(&why));
    }

    /// Loading, empty and failed never pass for one another, for a moderator
    /// too.
    #[test]
    fn the_questions_say_why_there_are_none() {
        let owner = Owner::new();
        owner.set();
        for (lang, none, failed) in [
            (
                Lang::Pt,
                "Nenhum aviso sobre perguntas.",
                "Não deu para carregar a lista.",
            ),
            (
                Lang::En,
                "No notes about questions.",
                "Could not load the list.",
            ),
        ] {
            let has = |state| {
                let html = lists_html(lang, state);
                [none, failed].map(|text| html.contains(text))
            };
            let loading = on_tab(Role::Moderator, Tab::Questions, |_, _| ());
            assert_eq!(has(loading), [false; 2]);
            let nothing = QuestionReports {
                groups: Vec::new(),
                more: false,
            };
            assert_eq!(has(on_questions(Ok(nothing))), [true, false]);
            assert_eq!(has(on_questions(Err(ModError::Offline))), [false, true]);
        }
    }

    /// Each answer to an appeal is confirmed with what it does.
    #[test]
    fn the_confirmation_of_an_appeal_says_what_ends() {
        let owner = Owner::new();
        owner.set();
        for (outcome, words) in [
            (
                AppealOutcome::Kept,
                ["Keep the sanction?", "sanction goes on as it is."],
            ),
            (
                AppealOutcome::Lifted,
                ["Lift the sanction?", "ban ends now."],
            ),
        ] {
            let clock = clock_from((2026, 12, 20));
            let html = appeals::sure_lines(Lang::En, &appeal(3), outcome, 0, clock).to_html();
            for text in ["Ana", words[1], "Banned until", "The appeal ends here"] {
                assert!(html.contains(text), "{text}: {html}");
            }
            let state = on_appeals(Ok(vec![appeal(3)]));
            state.change(|desk| desk.ask_appeal(3, outcome));
            assert_eq!(state.desk.with_untracked(Desk::step), Step::Appeal);
            assert_eq!(t(Lang::En, appeals::title_key(outcome)), words[0]);
            // The focus goes back to the button that was pressed.
            state.back();
            let button = appeals::button_id(outcome, 3);
            assert_eq!(
                state.desk.with_untracked(focus_at),
                Some(format!("#{button}"))
            );
        }
        let state = on_appeals(Ok(vec![appeal(3)]));
        state.change(|desk| {
            let ask = desk.open_appeal_report(3).expect("it has a report");
            desk.report_came(ask.n, Ok(report(37)));
        });
        state.back();
        let at = state.desk.with_untracked(focus_at);
        assert_eq!(at.as_deref(), Some("#mod-appeal-report-3"));
    }

    /// A mute may be lifted under a ban that goes on, so neither text says
    /// that the player is back.
    #[test]
    fn a_lift_says_only_what_ends() {
        let owner = Owner::new();
        owner.set();
        for (kind, pt, en) in [
            (
                SanctionKind::ChatMute,
                "A pausa na conversa de Ana termina agora.",
                "Ana’s chat pause ends now.",
            ),
            (
                SanctionKind::Ban,
                "O banimento de Ana termina agora.",
                "Ana’s ban ends now.",
            ),
        ] {
            assert_eq!(history::lift_lead(Lang::Pt, kind, "Ana"), pt);
            assert_eq!(history::lift_lead(Lang::En, kind, "Ana"), en);
        }
    }

    /// Hold, release and "Decide", each only where it can be done.
    #[test]
    fn the_buttons_of_a_report_follow_the_role_and_the_status() {
        let owner = Owner::new();
        owner.set();
        let (hold, release, decide) = ("Keep for authorities", "Release for erasing", "Decide");
        let has = |role, held, status| {
            let detail = ReportDetail {
                held,
                status,
                ..report(7)
            };
            let state = on_held_report(detail.clone());
            state.role.set(Some(role));
            let html = foot_html(state, &detail);
            [hold, release, decide].map(|text| html.contains(&format!(">{text}<")))
        };
        let (open, acted) = (ReportStatus::Open, ReportStatus::Acted);
        assert_eq!(has(Role::Moderator, false, open), [false, false, true]);
        assert_eq!(has(Role::Owner, false, open), [true, false, true]);
        assert_eq!(has(Role::Owner, false, acted), [true, false, false]);
        assert_eq!(has(Role::Owner, true, open), [false, true, true]);
        assert_eq!(has(Role::Owner, true, acted), [false, true, false]);
        assert_eq!(has(Role::Moderator, true, acted), [false, false, false]);
    }

    /// The name kept with a held report shows when the account does not tell
    /// it any more.
    #[test]
    fn a_held_report_keeps_the_name_it_had() {
        let owner = Owner::new();
        owner.set();
        let kept = "Name when it was held: Ana";
        let mut detail = report(7);
        detail.held = true;
        detail.held_name = Some("Ana".to_string());
        assert!(!report_html(Lang::En, &detail).contains(kept), "the same");
        if let Some(player) = &mut detail.reported {
            player.name = "Bia".to_string();
        }
        assert!(report_html(Lang::En, &detail).contains(kept), "renamed");
        detail.reported = None;
        let html = report_html(Lang::En, &detail);
        assert!(html.contains(kept) && html.contains("deleted account"));
        let html = report_html(Lang::Pt, &detail);
        assert!(html.contains("Nome quando foi guardada: Ana"), "{html}");
    }

    /// What a hold and a release do, with the number, in both languages; and
    /// the warning only for a release that deletes.
    #[test]
    fn the_held_confirmations_say_what_they_do() {
        let owner = Owner::new();
        owner.set();
        let detail = ReportDetail {
            held: true,
            ..report(7)
        };
        for (lang, hold, release, deletes) in [
            (
                Lang::Pt,
                "Guardar denúncia 7?",
                "Liberar denúncia 7?",
                "Se for decidir, decida antes de liberar.",
            ),
            (
                Lang::En,
                "Hold report 7?",
                "Release report 7?",
                "To decide it, do so before releasing.",
            ),
        ] {
            let lang = RwSignal::new(lang);
            let state = opened(report(7));
            state.change(|desk| desk.ask_hold(Some(Role::Owner)));
            let html = view! { <Hold lang=lang state=state on_close=close() /> }.to_html();
            let lead = t(lang.get_untracked(), "mod-hold-lead");
            assert!(html.contains(hold) && html.contains(&lead), "{html}");
            let gone = t(lang.get_untracked(), "mod-hold-gone");
            assert!(!html.contains(&gone), "{html}");

            let state = on_held_report(detail.clone());
            state.change(|desk| desk.ask_hold(Some(Role::Owner)));
            let html = || view! { <Release lang=lang state=state on_close=close() /> }.to_html();
            assert!(html().contains(release), "{}", html());
            assert!(!html().contains(deletes), "{}", html());
            let lead = t(lang.get_untracked(), "mod-release-lead");
            assert!(html().contains(&lead), "{}", html());
            state.change(|desk| {
                let page = desk.refresh_held().expect("the list again");
                let row = HeldSummary {
                    release_deletes: true,
                    ..held_row(7, ReportStatus::Open)
                };
                desk.held_came(page.n, Ok(vec![row]));
            });
            assert!(html().contains(deletes), "{}", html());
            // It is erased: nothing beside that says what comes after.
            assert!(!html().contains(&lead), "{}", html());
        }
    }

    /// Why a hold failed is on the report, once, and describes the window.
    #[test]
    fn a_refused_hold_is_told_on_the_report() {
        let owner = Owner::new();
        owner.set();
        let state = opened(report(7));
        state.role.set(Some(Role::Owner));
        state.change(|desk| {
            desk.ask_hold(Some(Role::Owner));
            let sent = desk.hold().expect("a hold to send");
            desk.held_changed(sent.n, Err(ModError::NoHoldKey));
        });
        for lang in [Lang::Pt, Lang::En] {
            let html = view! { <Problem lang=RwSignal::new(lang) state=state /> }.to_html();
            assert!(html.contains(&t(lang, "mod-hold-no-key")), "{html}");
            assert_eq!(html.matches("id=\"mod-news\"").count(), 1, "{html}");
        }
    }

    /// From a held report the focus finds its row, and from the held ones
    /// the button that opened them.
    #[test]
    fn the_focus_goes_back_through_the_held_reports() {
        let owner = Owner::new();
        owner.set();
        let at = |state: ModState| state.desk.with_untracked(focus_at);
        let state = on_held(vec![held_row(7, ReportStatus::Open)]);
        assert_eq!(at(state), None);
        state.change(|desk| {
            desk.open_held_report(7);
            desk.back()
        });
        assert_eq!(at(state).as_deref(), Some("#mod-open-7"));
        state.change(Desk::back);
        assert_eq!(at(state).as_deref(), Some("#mod-open-held"));
    }

    /// How a decision went is a notice of the page, shown once.
    #[test]
    fn a_decided_report_shows_a_notice() {
        let owner = Owner::new();
        owner.set();
        let (state, told) = state_and_told();
        state.role.set(Some(Role::Moderator));
        state.change(|desk| {
            let ask = desk.open_report(7);
            desk.report_came(ask.n, Ok(report(7)));
            desk.decide(Role::Moderator);
            desk.edit(|form| form.choose(Action::Dismiss));
            desk.review();
            let sent = desk.confirm().expect("a decision to send");
            desk.decided(sent.n, Err(ModError::AlreadyDecided));
        });
        let notice = Outcome::from("mod-already-decided").notice();
        let notice = ToPage::Notice { notice };
        assert_eq!(told.get_value(), [notice, ToPage::Opened]);
        state.change(Desk::refresh);
        assert_eq!(told.get_value().len(), 2);
    }

    /// A lost session with a message says to copy it, and shows it. Without
    /// one, or for another reason, there is nothing to copy.
    #[test]
    fn a_lost_session_shows_what_to_copy() {
        let owner = Owner::new();
        owner.set();
        let html = |lang, message: &str, why| {
            let state = new_state();
            state.change(|desk| {
                // The queue is there, so the next minute asks for it again.
                let page = desk.open();
                desk.page_came(page.n, Ok(Vec::new()));
                let ask = desk.open_report(7);
                desk.report_came(ask.n, Ok(report(7)));
                desk.decide(Role::Moderator);
                desk.edit(|form| {
                    form.choose(Action::Mute);
                    form.choose_length(SanctionLength::Hour1);
                    form.rule = Some(ReportCategory::Spam);
                    form.message = message.to_string();
                });
                let page = desk.poll(false).expect("the queue behind the form");
                desk.page_came(page.n, Err(why));
            });
            let lang = RwSignal::new(lang);
            view! { <Ended lang=lang state=state why=why on_close=close() /> }.to_html()
        };
        let lost = ModError::SignedOut;
        for (lang, copy, report) in [
            (
                Lang::Pt,
                "Sua sessão terminou. Copie o que escreveu antes de recarregar a página.",
                "Denúncia 7",
            ),
            (
                Lang::En,
                "Your session is over. Copy what you wrote before you reload the page.",
                "Report 7",
            ),
        ] {
            let html = |message, why| html(lang, message, why);
            let with = html("Read the rules.", lost);
            assert!(with.contains(copy) && with.contains(report), "{with}");
            assert!(with.contains("Read the rules."), "{with}");
            for (message, why) in [("  ", lost), ("Read the rules.", ModError::NoRole)] {
                let without = html(message, why);
                assert!(without.contains(&t(lang, why.key())), "{without}");
                assert!(!without.contains("Read the rules."), "{without}");
                assert!(!without.contains(copy), "{without}");
            }
            // The terms changed: the page loads again there too.
            let terms = html("Read the rules.", ModError::Terms);
            assert!(terms.contains(&t(lang, "mod-error-terms-draft")), "{terms}");
            assert!(terms.contains("Read the rules."), "{terms}");
            let terms = html("  ", ModError::Terms);
            assert!(terms.contains(&t(lang, "mod-error-terms")), "{terms}");
        }
    }

    /// The role came back: the entry is there again, with what was written.
    /// Another account finds nothing.
    #[test]
    fn a_role_that_came_back_finds_its_draft() {
        let owner = Owner::new();
        owner.set();
        let role = Some(Role::Moderator);
        let (state, told) = state_and_told();
        state.account("ana", role);
        state.change(|desk| {
            desk.open();
            let ask = desk.open_report(7);
            desk.report_came(ask.n, Ok(report(7)));
        });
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
        state.back();
        state.account("ana", role);
        assert_eq!(state.role.get_untracked(), role);
        assert!(keeps());
        state.account("bia", role);
        assert!(!keeps());
        // The page knew when to ask who plays.
        let drafts = told.get_value().into_iter();
        let drafts = drafts.filter(|said| matches!(said, ToPage::Draft { .. }));
        let kept = |kept| ToPage::Draft { kept };
        assert_eq!(drafts.collect::<Vec<_>>(), [kept(true), kept(false)]);
    }

    /// The server says that the role is gone: the menu entry goes with it.
    #[test]
    fn a_lost_role_takes_the_entry_away() {
        let owner = Owner::new();
        owner.set();
        for (why, lost) in [
            (ModError::NoRole, ToPage::RoleLost),
            (ModError::Terms, ToPage::RoleLost),
            (ModError::SignedOut, ToPage::SessionLost),
        ] {
            let (state, told) = state_and_told();
            state.role.set(Some(Role::Owner));
            let ask = state.change(|desk| desk.open_report(7)).unwrap();
            assert!(state.role.get_untracked().is_some());
            state.change(|desk| desk.report_came(ask.n, Err(why)));
            assert_eq!(state.role.get_untracked(), None);
            assert!(
                state
                    .desk
                    .with_untracked(|desk| { !matches!(desk.report(), Some(Opened::Ready(_))) })
            );
            // The window that says why is still the panel's.
            assert_eq!(told.get_value(), [ToPage::Opened, lost.clone()]);
            // It is told once.
            state.change(Desk::refresh);
            state.close();
            assert_eq!(told.get_value(), [ToPage::Opened, lost, ToPage::Closed]);
        }
    }

    /// The page hears when the panel opens and closes, whichever way, and
    /// nothing while it stays as it is.
    #[test]
    fn the_page_hears_when_it_opens_and_closes() {
        let owner = Owner::new();
        owner.set();
        let (state, told) = state_and_told();
        let ways: [fn(ModState); 4] = [
            ModState::close,
            ModState::taken_over,
            |state| state.account("bia", Some(Role::Owner)),
            |state| {
                state.change(Desk::dismiss);
            },
        ];
        for close in ways {
            state.account("ana", Some(Role::Moderator));
            state.change(|desk| {
                desk.open();
            });
            state.change(Desk::refresh);
            assert_eq!(told.get_value(), [ToPage::Opened]);
            close(state);
            state.taken_over();
            assert_eq!(told.get_value(), [ToPage::Opened, ToPage::Closed]);
            told.set_value(Vec::new());
        }
    }
}
