//! The queue: the open reports in the server's order, 30 at a time.

use lambdaria_shared::content::IslandRef;
use lambdaria_shared::moderation::ReportSummary;
use leptos::prelude::*;

use super::{ModState, News, TITLE_ID};
use crate::i18n::{Lang, t, t_with};
use crate::moderation::{Desk, Shown, day_text, is_urgent, place_text};
use crate::ui::chat::{local_time, unix_now};
use crate::ui::icon::{Glyph, Icon};
use crate::ui::parts::{Button, Chip, EmptyState, Mark, Panel, TitleBar};
use crate::ui::report::category_key;

/// The id of the "Open" button of report `id`.
pub fn open_id(id: i64) -> String {
    format!("mod-open-{id}")
}

#[component]
pub fn QueueView(
    lang: RwSignal<Lang>,
    state: ModState,
    island_name: Callback<IslandRef, Option<String>>,
    on_close: Callback<()>,
) -> impl IntoView {
    let desk = state.desk;
    let label = move |key: &'static str| Signal::derive(move || t(lang.get(), key));
    // Book ch. 13 (closures): a memo runs its closure again when the desk
    // changes, but tells its readers only when the result is another one. A
    // refresh with the same reports draws nothing, and the page keeps its
    // place.
    let shown = Memo::new(move |_| desk.with(|desk| desk.queue.shown()));
    let rows = Memo::new(move |_| desk.with(|desk| desk.queue.rows().to_vec()));
    let has_more = Memo::new(move |_| desk.with(|desk| desk.queue.has_more()));
    let stale = Memo::new(move |_| desk.with(|desk| desk.queue.stale()));
    let notice = Memo::new(move |_| desk.with(Desk::notice));
    let refreshing = Signal::derive(move || desk.with(|desk| desk.queue.refreshing()));
    let loading_more = Signal::derive(move || desk.with(|desk| desk.queue.loading_more()));
    let refresh = Callback::new(move |()| state.ask(Desk::refresh));
    let more = Callback::new(move |()| state.ask(Desk::more));

    let instead = move || {
        let (mark, key) = match shown.get() {
            Shown::Loading => (Mark::Loading, "account-hidden-loading"),
            Shown::Failed => (Mark::Icon(Icon::Warn), "mod-queue-failed"),
            Shown::Empty => (Mark::Icon(Icon::Check), "mod-queue-empty"),
            Shown::Rows => return None,
        };
        Some(view! { <EmptyState mark=mark>{t(lang.get(), key)}</EmptyState> })
    };
    let content = move || match shown.get() {
        Shown::Loading => ().into_any(),
        Shown::Failed => view! {
            <div class="mod-again">
                <Button label=label("lessons-retry") icon=Icon::Again on_press=refresh />
            </div>
        }
        .into_any(),
        Shown::Empty => view! {
            <div class="mod-again">
                <Button label=label("mod-refresh") icon=Icon::Again busy=refreshing
                    on_press=refresh />
            </div>
        }
        .into_any(),
        Shown::Rows => view! {
            <div class="mod-bar">
                <p class="report-small">{label("mod-queue-intro")}</p>
                <Button label=label("mod-refresh") icon=Icon::Again busy=refreshing
                    on_press=refresh />
            </div>
            <ul class="mod-rows">
                <For each=move || rows.get() key=|report| report.id let(report)>
                    <Row lang=lang state=state report=report island_name=island_name />
                </For>
            </ul>
            {move || has_more.get().then(|| view! {
                <div class="mod-more">
                    <Button label=label("mod-queue-more") busy=loading_more on_press=more />
                </div>
            })}
        }
        .into_any(),
    };
    view! {
        <TitleBar title=label("mod-title") icon=Icon::Shield id=TITLE_ID
            close_label=label("dialog-close") on_close=on_close />
        <div class="ui-scroll report-body">
            // Always on the page: a screen reader reads a change inside a
            // status, not a status that has just come.
            <div role="status">{instead}</div>
            {content}
        </div>
        <p class="mod-stale" role="status">
            {move || stale.get().then(|| view! {
                <Glyph icon=Icon::Warn />
                <span>{t(lang.get(), "mod-queue-stale")}</span>
            })}
        </p>
        {move || notice.get().map(|key| {
            view! { <News icon=Icon::Info text=t(lang.get(), key) /> }
        })}
    }
}

/// One report of the queue.
#[component]
fn Row(
    lang: RwSignal<Lang>,
    state: ModState,
    report: ReportSummary,
    island_name: Callback<IslandRef, Option<String>>,
) -> impl IntoView {
    let ReportSummary {
        id,
        category,
        reported_at,
        place,
    } = report;
    let title = move || t_with(lang.get(), "mod-report-title", &[("n", id)]);
    let place_and_day = move || {
        let lang = lang.get();
        let day = day_text(lang, reported_at, unix_now(), local_time);
        let place = place_text(lang, &place, |island| island_name.run(island.clone()));
        format!("{day} · {place}")
    };
    // Every button says "Open": its name also says which report.
    let name =
        Signal::derive(move || format!("{} · {}", t(lang.get(), "mod-open-report"), title()));
    view! {
        <li class="mod-item">
            <Panel>
                <div class="mod-about">
                    <h3>{title}</h3>
                    <p>{move || t(lang.get(), category.map_or("mod-cat-none", category_key))}</p>
                    <p class="report-small">{place_and_day}</p>
                </div>
                {is_urgent(category).then(|| view! {
                    <Chip>
                        <Glyph icon=Icon::Warn />
                        {move || t(lang.get(), "mod-urgent")}
                    </Chip>
                })}
                <Button label=Signal::derive(move || t(lang.get(), "mod-open-report")) name=name
                    on_press=Callback::new(move |()| state.open_report(id))
                    attr:id=open_id(id) />
            </Panel>
        </li>
    }
}
