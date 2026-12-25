//! The held reports, for the owner: the list, and the confirmations of a hold
//! and of a release.

use lambdaria_shared::moderation::{HeldSummary, ReportStatus, Role};
use leptos::prelude::*;

use super::list::{Listing, Texts};
use super::queue::open_id;
use super::sure::Sure;
use super::{ModState, Problem};
use crate::chat_wait::LocalTime;
use crate::i18n::Lang;
use crate::i18n::panel::{t, t_text, t_with};
use crate::mod_common::day_text;
use crate::moderation::held::status_key;
use crate::moderation::{Desk, Opened, Pages};
use crate::ui::chat::{local_time, unix_now};
use crate::ui::icon::{Glyph, Icon};
use crate::ui::parts::{Button, ButtonKind, Chip, Panel, Tone};

const TEXTS: Texts = Texts {
    empty: "mod-held-empty",
    empty_icon: Icon::Lock,
    failed: "mod-held-load-failed",
    failed_icon: Icon::Offline,
    stale: "mod-held-stale",
};

fn pages(desk: &Desk) -> &Pages<HeldSummary> {
    &desk.held
}

/// Where a held report stands. The icon and the word say it, not only the
/// colour.
pub fn status_chip(lang: Lang, status: ReportStatus) -> impl IntoView + use<> {
    let (icon, tone) = match status {
        ReportStatus::Open => (Icon::Hourglass, Tone::Plain),
        ReportStatus::Dismissed => (Icon::Info, Tone::Plain),
        ReportStatus::Acted => (Icon::Check, Tone::Good),
    };
    view! { <Chip tone=tone><Glyph icon=icon /> {t(lang, status_key(status))}</Chip> }
}

/// The list. Nobody but an owner has it: the rows are only drawn for one,
/// whatever the desk says.
#[component]
pub fn HeldView(lang: RwSignal<Lang>, state: ModState) -> impl IntoView {
    let desk = state.desk;
    let label = move |key: &'static str| Signal::derive(move || t(lang.get(), key));
    let owner = state.role.get_untracked() == Some(Role::Owner);
    let rows = Memo::new(move |_| desk.with(|desk| desk.held.rows().to_vec()));
    let problem = Memo::new(move |_| desk.with(Desk::problem).is_some());
    let head = move || {
        view! {
            <div class="mod-bar">
                <h3 class="mod-held-title">
                    <Glyph icon=Icon::Lock />
                    <span>{label("mod-held-title")}</span>
                </h3>
                <Button label=label("mod-back") icon=Icon::Back
                    on_press=Callback::new(move |()| state.back()) />
            </div>
            <Problem lang=lang state=state />
            {move || (!problem.get()).then(|| view! {
                <p class="report-small">{label("mod-held-intro")}</p>
            })}
        }
        .into_any()
    };
    owner.then(|| {
        view! {
            <Listing lang=lang state=state pages=pages texts=TEXTS again=true more_again=true
                refresh=Callback::new(move |()| state.ask(Desk::refresh_held))
                more=Callback::new(move |()| state.ask(Desk::more_held))
                top=head()>
                <ul class="mod-rows">
                    <For each=move || rows.get() key=|row| (row.id, row.status) let(row)>
                        {move || row_view(lang.get(), state, row.clone(), unix_now(), local_time)}
                    </For>
                </ul>
            </Listing>
        }
    })
}

/// One held report, as it is at `now`.
// Book ch. 13 (closures as arguments): `clock` is the browser's in the game
// and a made-up one in the tests, which have no browser.
pub fn row_view(
    lang: Lang,
    state: ModState,
    row: HeldSummary,
    now: u64,
    clock: impl Fn(u64) -> LocalTime,
) -> AnyView {
    let HeldSummary {
        id,
        reported_at,
        held_at,
        status,
        ..
    } = row;
    let title = t_with(lang, "mod-report-title", &[("n", id)]);
    let day = |at| day_text(lang, at, now, &clock);
    let (made, held) = (day(reported_at), day(held_at));
    let dates = t_text(lang, "mod-held-dates", &[("made", &made), ("held", &held)]);
    let open = t(lang, "mod-open-report");
    // Every button says "Open": its name also says which report.
    let name = format!("{open} · {title}");
    view! {
        <li class="mod-item">
            <Panel>
                <div class="mod-about">
                    <div class="mod-name">
                        <h3>{title}</h3>
                        {status_chip(lang, status)}
                    </div>
                    <p class="report-small">{dates}</p>
                </div>
                <Button label=open name=name
                    on_press=Callback::new(move |()| state.open_held_report(id))
                    attr:id=open_id(id) />
            </Panel>
        </li>
    }
    .into_any()
}

/// The title of a confirmation, with the number of the report.
fn title(lang: RwSignal<Lang>, state: ModState, key: &'static str) -> Signal<String> {
    Signal::derive(move || {
        let n = state.desk.with(Desk::at).unwrap_or_default();
        t_with(lang.get(), key, &[("n", n)])
    })
}

/// Whether the reported account is gone, and the name the report keeps.
fn gone(desk: &Desk) -> Option<Option<String>> {
    match desk.report() {
        Some(Opened::Ready(report)) if report.reported.is_none() => Some(report.held_name.clone()),
        _ => None,
    }
}

/// "Hold report 37?": what it does, and that no name is left to keep when the
/// account is gone.
#[component]
pub fn Hold(lang: RwSignal<Lang>, state: ModState, on_close: Callback<()>) -> impl IntoView {
    let lines = move || {
        let lang = lang.get();
        let gone = state.desk.with(gone).is_some();
        view! {
            <p><b>{t(lang, "mod-hold-lead")}</b></p>
            <p>{t(lang, "mod-hold-effect")}</p>
            {gone.then(|| view! { <p>{t(lang, "mod-hold-gone")}</p> })}
        }
    };
    view! {
        <Sure lang=lang state=state title=title(lang, state, "mod-hold-title") icon=Icon::Lock
            yes="mod-hold-confirm" kind=ButtonKind::Main sending_text="mod-saving"
            on_yes=Callback::new(move |()| state.hold()) on_close=on_close>
            {lines}
        </Sure>
    }
}

/// "Release report 37?": that it may be deleted, whether it will be, and the
/// name that is lost with it.
#[component]
pub fn Release(lang: RwSignal<Lang>, state: ModState, on_close: Callback<()>) -> impl IntoView {
    let lines = move || {
        let lang = lang.get();
        let warning = state.desk.with(Desk::release_warning);
        // Book ch. 6 (`Option::flatten`): a name only when the account is gone
        // and the report kept one.
        let name = state.desk.with(gone).flatten();
        let name = name.filter(|name| !name.trim().is_empty());
        // The lead says what a released report goes on to. One that the
        // release erases has nothing to go on to, so the warning stands there
        // instead.
        let lead = warning.unwrap_or("mod-release-lead");
        view! {
            <p><b>{t(lang, lead)}</b></p>
            <p>{t(lang, "mod-release-now")}</p>
            {name.map(|name| view! {
                <p>{t_text(lang, "mod-release-gone", &[("name", &name)])}</p>
            })}
            <p>{t(lang, "mod-release-final")}</p>
        }
    };
    view! {
        <Sure lang=lang state=state title=title(lang, state, "mod-release-title")
            yes="mod-release-confirm" kind=ButtonKind::Danger sending_text="mod-saving"
            on_yes=Callback::new(move |()| state.hold()) on_close=on_close>
            {lines}
        </Sure>
    }
}
