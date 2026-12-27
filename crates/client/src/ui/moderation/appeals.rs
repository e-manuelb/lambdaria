//! The appeals that wait, for the owner, as in the approved `d-appeals`: the
//! list, and the confirmation of "Keep" and of "Lift sanction".

use lambdaria_shared::moderation::{AppealEntry, AppealOutcome, Role};
use leptos::prelude::*;

use super::history::lift_lead;
use super::list::{Listing, Texts};
use super::sure::Sure;
use super::{ModState, Problem};
use crate::chat_wait::LocalTime;
use crate::i18n::Lang;
use crate::i18n::panel::{t, t_text};
use crate::moderation::appeals::sanction_line;
use crate::moderation::history::sanction_text;
use crate::moderation::{Desk, Origin, Pages, Person, when_text};
use crate::ui::chat::{local_time, unix_now};
use crate::ui::icon::Icon;
use crate::ui::parts::{Button, ButtonKind, Panel};

const TEXTS: Texts = Texts {
    empty: "mod-appeals-empty",
    empty_icon: Icon::Check,
    failed: "mod-held-load-failed",
    failed_icon: Icon::Offline,
    stale: "mod-held-stale",
};

fn pages(desk: &Desk) -> &Pages<AppealEntry> {
    &desk.appeals
}

/// The id of the button that answers appeal `id` with `outcome`.
pub fn button_id(outcome: AppealOutcome, id: i64) -> String {
    match outcome {
        AppealOutcome::Kept => format!("mod-appeal-keep-{id}"),
        AppealOutcome::Lifted => format!("mod-appeal-lift-{id}"),
    }
}

fn report_button_id(id: i64) -> String {
    format!("mod-appeal-report-{id}")
}

/// The button that led away from the list, for the focus to go back to.
pub fn back_at(desk: &Desk) -> Option<String> {
    if let Some(appealing) = desk.appealing() {
        return Some(button_id(appealing.outcome, appealing.entry.id));
    }
    if desk.origin() != Origin::Appeals {
        return None;
    }
    let report = desk.at()?;
    let mut rows = desk.appeals.rows().iter();
    let row = rows.find(|row| row.report_id == Some(report))?;
    Some(report_button_id(row.id))
}

/// The list. Nobody but an owner has it: the rows are only drawn for one,
/// whatever the desk says.
#[component]
pub fn AppealsView(lang: RwSignal<Lang>, state: ModState) -> impl IntoView {
    let desk = state.desk;
    let owner = state.role.get_untracked() == Some(Role::Owner);
    let rows = Memo::new(move |_| desk.with(|desk| desk.appeals.rows().to_vec()));
    let head = move || {
        view! {
            <Problem lang=lang state=state />
            <p class="report-small">{move || t(lang.get(), "mod-appeals-intro")}</p>
        }
        .into_any()
    };
    owner.then(|| {
        view! {
            <Listing lang=lang state=state pages=pages texts=TEXTS again=true more_again=true
                refresh=Callback::new(move |()| state.ask(Desk::refresh_appeals))
                more=Callback::new(move |()| state.ask(Desk::more_appeals))
                top=head()>
                <ul class="mod-rows">
                    <For each=move || rows.get() key=|row| row.id let(row)>
                        {move || row_view(lang.get(), state, row.clone(), unix_now(), local_time)}
                    </For>
                </ul>
            </Listing>
        }
    })
}

/// One appeal, as it is at `now`: what it is about, what the player was told
/// and what the player answers.
// Book ch. 13 (closures as arguments): `clock` is the browser's in the game
// and a made-up one in the tests, which have no browser.
pub fn row_view(
    lang: Lang,
    state: ModState,
    entry: AppealEntry,
    now: u64,
    clock: impl Fn(u64) -> LocalTime,
) -> AnyView {
    let id = entry.id;
    let name = Person::named(Some(&entry.name)).text(lang);
    let sanction = sanction_line(lang, &entry.sanction, now, &clock);
    let sent = when_text(lang, entry.sent_at, now, &clock);
    let sent = t_text(lang, "mod-appeal-sent", &[("date", &sent)]);
    // Every row has the same buttons: their names also say whose appeal.
    let named = |key| {
        let label = t(lang, key);
        let full = format!("{label} · {name}");
        (label, full)
    };
    let report = entry.report_id.map(|_| {
        let (label, full) = named("mod-appeal-report");
        view! {
            <Button label=label name=full
                on_press=Callback::new(move |()| state.open_appeal_report(id))
                attr:id=report_button_id(id) />
        }
    });
    let answer = |outcome, key, kind| {
        let (label, full) = named(key);
        view! {
            <Button label=label name=full kind=kind
                on_press=Callback::new(move |()| {
                    state.change(|desk| desk.ask_appeal(id, outcome));
                })
                attr:id=button_id(outcome, id) />
        }
    };
    let keep = answer(
        AppealOutcome::Kept,
        "mod-appeal-keep",
        ButtonKind::Secondary,
    );
    let lift = answer(AppealOutcome::Lifted, "mod-appeal-lift", ButtonKind::Main);
    view! {
        <li class="mod-item mod-appeal">
            <Panel>
                <div class="mod-about">
                    <h3>{name.clone()}</h3>
                    <p class="report-small">{sanction}</p>
                    <p class="report-small">{sent}</p>
                </div>
                <div class="mod-about">
                    <p class="ui-label">{t(lang, "sanction-message")}</p>
                    <p class="mod-words">{entry.message}</p>
                </div>
                <div class="mod-about">
                    <p class="ui-label">{t(lang, "mod-appeal-text")}</p>
                    <p class="mod-words">{entry.text}</p>
                </div>
                <div class="mod-acts">{report} {keep} {lift}</div>
            </Panel>
        </li>
    }
    .into_any()
}

/// The question of the confirmation.
pub fn title_key(outcome: AppealOutcome) -> &'static str {
    match outcome {
        AppealOutcome::Kept => "mod-appeal-keep-title",
        AppealOutcome::Lifted => "mod-lift-title",
    }
}

/// What the answer does: whose sanction ends or goes on, until when it is,
/// and that nobody can appeal it again.
pub fn sure_lines(
    lang: Lang,
    entry: &AppealEntry,
    outcome: AppealOutcome,
    now: u64,
    clock: impl Fn(u64) -> LocalTime,
) -> AnyView {
    let name = Person::named(Some(&entry.name)).text(lang);
    let lead = match outcome {
        AppealOutcome::Kept => t_text(lang, "mod-appeal-keep-lead", &[("name", &name)]),
        AppealOutcome::Lifted => lift_lead(lang, entry.sanction.kind, &name),
    };
    view! {
        <p><b>{lead}</b></p>
        <p>{sanction_text(lang, &entry.sanction, now, clock)}</p>
        <p>{t(lang, "mod-appeal-final")}</p>
    }
    .into_any()
}

/// "Keep the sanction?" or "Lift the sanction?".
#[component]
pub fn AppealSure(lang: RwSignal<Lang>, state: ModState, on_close: Callback<()>) -> impl IntoView {
    // Which of the two does not change while the window is open.
    let outcome = state
        .desk
        .with_untracked(|desk| desk.appealing().map(|appealing| appealing.outcome))
        .unwrap_or(AppealOutcome::Kept);
    let lines = move || {
        let lang = lang.get();
        state.desk.with(|desk| {
            let entry = &desk.appealing()?.entry;
            Some(sure_lines(lang, entry, outcome, unix_now(), local_time))
        })
    };
    let yes = match outcome {
        AppealOutcome::Kept => "mod-appeal-keep",
        AppealOutcome::Lifted => "mod-appeal-lift",
    };
    view! {
        <Sure lang=lang state=state
            title=Signal::derive(move || t(lang.get(), title_key(outcome)))
            yes=yes kind=ButtonKind::Main sending_text="mod-saving"
            on_yes=Callback::new(move |()| state.decide_appeal()) on_close=on_close>
            {lines}
        </Sure>
    }
}
