//! The moderators, for the owner: finding a player by GitHub login, adding
//! them, and removing one.

use lambdaria_shared::moderation::ModeratorView;
use leptos::ev::SubmitEvent;
use leptos::prelude::*;

use super::ModState;
use super::list::{Listing, Texts};
use super::sure::Sure;
use crate::i18n::Lang;
use crate::i18n::panel::{t, t_text};
use crate::mod_common::day_text;
use crate::moderation::{Desk, Pages};
use crate::ui::chat::{local_time, unix_now};
use crate::ui::icon::Icon;
use crate::ui::parts::{Button, ButtonKind, Field, Panel};

const TEXTS: Texts = Texts {
    empty: "mod-team-empty",
    empty_icon: Icon::Check,
    failed: "mod-team-failed",
    failed_icon: Icon::Warn,
    stale: "mod-team-stale",
};

/// Finds the login field, for whoever gives it the focus.
pub const LOGIN_FIELD: &str = ".mod-login input";

/// The id of the "Remove" button of the moderator `handle`.
pub fn remove_id(handle: &str) -> String {
    format!("mod-remove-{handle}")
}

fn pages(desk: &Desk) -> &Pages<ModeratorView> {
    &desk.team.list
}

#[component]
pub fn TeamView(lang: RwSignal<Lang>, state: ModState) -> impl IntoView {
    let desk = state.desk;
    let rows = Memo::new(move |_| desk.with(|desk| desk.team.list.rows().to_vec()));
    view! {
        <Listing lang=lang state=state pages=pages texts=TEXTS again=true
            refresh=Callback::new(move |()| state.ask(Desk::refresh_team))
            top=view! { <Login lang=lang state=state /> }.into_any()>
            <ul class="mod-rows">
                <For each=move || rows.get() key=|row| (row.handle.clone(), row.name.clone())
                    let(row)>
                    <Member lang=lang state=state row=row />
                </For>
            </ul>
        </Listing>
    }
}

/// The login field and "Find".
#[component]
fn Login(lang: RwSignal<Lang>, state: ModState) -> impl IntoView {
    let desk = state.desk;
    let label = move |key: &'static str| Signal::derive(move || t(lang.get(), key));
    let login = Signal::derive(move || desk.with(|desk| desk.team.login().to_string()));
    let problem = Memo::new(move |_| desk.with(Desk::problem));
    let error = Signal::derive(move || problem.get().map(|key| t(lang.get(), key)));
    let finding = Signal::derive(move || desk.with(Desk::finding));
    view! {
        <p class="report-small">{label("mod-team-intro")}</p>
        // Enter in the field sends the form. The page must not reload, so the
        // browser's own way of sending it is stopped.
        <form class="mod-login" autocomplete="off" autocapitalize="none" spellcheck="false"
            on:submit=move |e: SubmitEvent| {
                e.prevent_default();
                state.appoint(Desk::find);
            }>
            <Field label=label("mod-team-login") value=login error=error
                on_input=Callback::new(move |text| {
                    state.change(|desk| desk.type_login(text));
                }) />
            <Button label=label("mod-team-find") kind=ButtonKind::Main busy=finding
                on_press=Callback::new(move |()| state.appoint(Desk::find)) />
        </form>
    }
}

/// One moderator of the list.
#[component]
fn Member(lang: RwSignal<Lang>, state: ModState, row: ModeratorView) -> impl IntoView {
    let ModeratorView {
        handle,
        name,
        appointed_at,
    } = row;
    let since = move || {
        let lang = lang.get();
        let date = day_text(lang, appointed_at, unix_now(), local_time);
        t_text(lang, "mod-team-since", &[("date", &date)])
    };
    let title = name.clone();
    // Every button says "Remove": its name also says whom.
    let full = Signal::derive(move || format!("{} · {name}", t(lang.get(), "mod-team-remove")));
    let id = remove_id(&handle);
    view! {
        <li class="mod-item">
            <Panel>
                <div class="mod-about">
                    <h3>{title}</h3>
                    <p class="report-small">{since}</p>
                </div>
                <Button label=Signal::derive(move || t(lang.get(), "mod-team-remove")) name=full
                    kind=ButtonKind::Danger
                    on_press=Callback::new(move |()| {
                        state.change(|desk| desk.ask_removal(&handle));
                    })
                    attr:id=id />
            </Panel>
        </li>
    }
}

/// "Add Ana?": whom the login names, and what a moderator may do.
#[component]
pub fn Appoint(lang: RwSignal<Lang>, state: ModState, on_close: Callback<()>) -> impl IntoView {
    let found = move |desk: &Desk| desk.team.found().map(str::to_string);
    let says = about(lang, state, found);
    view! {
        <Sure lang=lang state=state title=says("mod-team-add-title")
            yes="mod-team-add" kind=ButtonKind::Main sending_text="mod-saving"
            on_yes=Callback::new(move |()| state.appoint(Desk::add)) on_close=on_close>
            <p><b>{says("mod-team-add-lead")}</b></p>
        </Sure>
    }
}

/// "Remove Ana?".
#[component]
pub fn Remove(lang: RwSignal<Lang>, state: ModState, on_close: Callback<()>) -> impl IntoView {
    let leaving = move |desk: &Desk| desk.team.leaving().map(|row| row.name.clone());
    let says = about(lang, state, leaving);
    view! {
        <Sure lang=lang state=state title=says("mod-team-remove-title")
            yes="mod-team-remove" kind=ButtonKind::Danger sending_text="mod-saving"
            on_yes=Callback::new(move |()| state.remove()) on_close=on_close>
            <p><b>{says("mod-team-remove-lead")}</b></p>
        </Sure>
    }
}

/// Makes texts about the player that `name` finds in the desk.
// Book ch. 13 (returning closures): `impl Fn` is a closure whose type has no
// name; it gives the text of each key it is called with.
fn about(
    lang: RwSignal<Lang>,
    state: ModState,
    name: impl Fn(&Desk) -> Option<String> + Copy + Send + Sync + 'static,
) -> impl Fn(&'static str) -> Signal<String> {
    let name = Memo::new(move |_| state.desk.with(name).unwrap_or_default());
    move |key| Signal::derive(move || t_text(lang.get(), key, &[("name", &name.get())]))
}
