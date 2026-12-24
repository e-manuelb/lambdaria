//! The queue: the open reports in the server's order, 30 at a time.

use lambdaria_shared::content::IslandRef;
use lambdaria_shared::moderation::ReportSummary;
use leptos::prelude::*;

use super::ModState;
use super::list::{Listing, Texts};
use crate::i18n::{Lang, t, t_with};
use crate::moderation::{Desk, Pages, day_text, is_urgent, place_text};
use crate::ui::chat::{local_time, unix_now};
use crate::ui::icon::{Glyph, Icon};
use crate::ui::parts::{Button, Chip, Panel};
use crate::ui::report::category_key;

const TEXTS: Texts = Texts {
    empty: "mod-queue-empty",
    failed: "mod-queue-failed",
    stale: "mod-queue-stale",
};

/// The id of the "Open" button of report `id`.
pub fn open_id(id: i64) -> String {
    format!("mod-open-{id}")
}

fn pages(desk: &Desk) -> &Pages<ReportSummary> {
    &desk.queue
}

#[component]
pub fn QueueView(
    lang: RwSignal<Lang>,
    state: ModState,
    island_name: Callback<IslandRef, Option<String>>,
) -> impl IntoView {
    let desk = state.desk;
    let label = move |key: &'static str| Signal::derive(move || t(lang.get(), key));
    let rows = Memo::new(move |_| desk.with(|desk| desk.queue.rows().to_vec()));
    let refreshing = Signal::derive(move || desk.with(|desk| desk.queue.refreshing()));
    let refresh = Callback::new(move |()| state.ask(Desk::refresh));
    view! {
        <Listing lang=lang state=state pages=pages texts=TEXTS refresh=refresh
            more=Callback::new(move |()| state.ask(Desk::more))>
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
        </Listing>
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
        <li class="mod-item" class:mod-urgent=is_urgent(category)>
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
