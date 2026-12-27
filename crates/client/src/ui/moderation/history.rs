//! The history: what moderation did, the newest first, and lifting a
//! sanction from the line that gave it.

use lambdaria_shared::moderation::{HistoryEntry, Role, SanctionKind};
use leptos::prelude::*;

use super::ModState;
use super::list::{Listing, Texts};
use super::sure::Sure;
use crate::chat_wait::LocalTime;
use crate::i18n::Lang;
use crate::i18n::panel::{t, t_text};
use crate::moderation::history::{
    action_text, dates_text, may_lift, sanction_text, target, who_text,
};
use crate::moderation::{Desk, Pages};
use crate::ui::chat::{local_time, unix_now};
use crate::ui::icon::Icon;
use crate::ui::parts::{Button, ButtonKind, Panel};

const TEXTS: Texts = Texts {
    empty: "mod-history-empty",
    empty_icon: Icon::Check,
    failed: "mod-history-failed",
    failed_icon: Icon::Warn,
    stale: "mod-history-stale",
};

/// The id of the "Lift" button of entry `id`.
pub fn lift_id(id: i64) -> String {
    format!("mod-lift-{id}")
}

fn pages(desk: &Desk) -> &Pages<HistoryEntry> {
    &desk.history
}

#[component]
pub fn HistoryView(lang: RwSignal<Lang>, state: ModState) -> impl IntoView {
    let desk = state.desk;
    let role = state.role.get_untracked().unwrap_or(Role::Moderator);
    let intro = match role {
        Role::Owner => "mod-history-intro",
        Role::Moderator => "mod-history-own",
    };
    // Each entry with whether it can be lifted now, so that "Lift" goes with
    // the first change after the sanction ended.
    let rows = Memo::new(move |_| {
        let now = unix_now();
        desk.with(|desk| {
            let rows = desk.history.rows().iter();
            rows.map(|entry| (may_lift(entry, now), entry.clone()))
                .collect::<Vec<_>>()
        })
    });
    view! {
        <HistoryList lang=lang state=state>
            <p class="report-small">{move || t(lang.get(), intro)}</p>
            <ul class="mod-rows">
                <For each=move || rows.get() key=drawn_as let((_, entry))>
                    {row(lang, state, entry, role, unix_now(), local_time)}
                </For>
            </ul>
        </HistoryList>
    }
}

/// The list, with `children` for its rows: those need the browser's clock,
/// which the tests do not have.
#[component]
pub fn HistoryList(lang: RwSignal<Lang>, state: ModState, children: ChildrenFn) -> impl IntoView {
    view! {
        <Listing lang=lang state=state pages=pages texts=TEXTS again=true more_again=true
            refresh=Callback::new(move |()| state.ask(Desk::refresh_history))
            more=Callback::new(move |()| state.ask(Desk::more_history))>
            {children()}
        </Listing>
    }
}

/// What makes an entry another one to draw: its sanction may end or be lifted
/// later, and a player renamed or deleted.
type DrawnAs = (i64, bool, Option<u64>, Option<String>, Option<String>);

fn drawn_as((liftable, entry): &(bool, HistoryEntry)) -> DrawnAs {
    let lifted_at = entry.sanction.as_ref().and_then(|given| given.lifted_at);
    (
        entry.id,
        *liftable,
        lifted_at,
        entry.actor.clone(),
        entry.target.clone(),
    )
}

/// One entry of the history, as it is at `now`.
// Book ch. 13 (closures as arguments): `clock` is the browser's in the game
// and a made-up one in the tests, which have no browser.
pub fn row(
    lang: RwSignal<Lang>,
    state: ModState,
    entry: HistoryEntry,
    role: Role,
    now: u64,
    clock: impl Fn(u64) -> LocalTime + Send + 'static,
) -> impl IntoView {
    let id = entry.id;
    let lift = may_lift(&entry, now).then(|| {
        let name = target(&entry);
        // Every button says "Lift": its name also says whose sanction.
        let full = Signal::derive(move || {
            let lang = lang.get();
            format!("{} · {}", t(lang, "mod-lift"), name.text(lang))
        });
        view! {
            <Button label=Signal::derive(move || t(lang.get(), "mod-lift")) name=full
                on_press=Callback::new(move |()| {
                    state.ask(|desk| desk.ask_lift(id, unix_now()));
                })
                attr:id=lift_id(id) />
        }
    });
    // Book ch. 13 (closures): the text is made again in the other language,
    // so the closure keeps the entry.
    let line = move || {
        let lang = lang.get();
        view! {
            <p><b>{who_text(lang, &entry, role)}</b>" · "{action_text(lang, &entry)}</p>
            <p class="report-small">{dates_text(lang, &entry, now, &clock)}</p>
        }
    };
    view! {
        <li class="mod-item mod-long">
            <Panel>
                <div class="mod-about">{line}</div>
                {lift}
            </Panel>
        </li>
    }
}

/// What a lift does. Another sanction of the player may go on.
pub fn lift_lead(lang: Lang, kind: SanctionKind, name: &str) -> String {
    let key = match kind {
        SanctionKind::ChatMute => "mod-lift-lead-mute",
        SanctionKind::Ban => "mod-lift-lead-ban",
    };
    t_text(lang, key, &[("name", name)])
}

/// "Lift the sanction?": whose, which one, and that it ends now.
#[component]
pub fn Lift(lang: RwSignal<Lang>, state: ModState, on_close: Callback<()>) -> impl IntoView {
    let lines = move || {
        let lang = lang.get();
        state.desk.with(|desk| {
            let entry = desk.lifting()?;
            let sanction = entry.sanction.as_ref()?;
            let lead = lift_lead(lang, sanction.kind, &target(entry).text(lang));
            Some(view! {
                <p><b>{lead}</b></p>
                <p>{sanction_text(lang, sanction, unix_now(), local_time)}</p>
            })
        })
    };
    view! {
        <Sure lang=lang state=state title=Signal::derive(move || t(lang.get(), "mod-lift-title"))
            yes="mod-lift" kind=ButtonKind::Main sending_text="mod-saving"
            on_yes=Callback::new(move |()| state.lift()) on_close=on_close>
            {lines}
        </Sure>
    }
}
