//! The reports about questions, as in the approved `d-questions`: a card for
//! each question, with what its reports say and "Close".

use lambdaria_shared::moderation::{QuestionGroup, QuestionReportView};
use leptos::prelude::*;

use super::list::{Listing, Texts};
use super::{ModState, News};
use crate::chat_wait::LocalTime;
use crate::i18n::Lang;
use crate::i18n::panel::{t, t_with};
use crate::moderation::questions::{
    Closing, group_id, place_key, question_line, report_line, unseen,
};
use crate::moderation::{Desk, Pages, when_text};
use crate::ui::chat::{local_time, unix_now};
use crate::ui::icon::Icon;
use crate::ui::parts::{Button, Chip, Panel};

const TEXTS: Texts = Texts {
    empty: "mod-questions-empty",
    empty_icon: Icon::Check,
    failed: "mod-held-load-failed",
    failed_icon: Icon::Offline,
    stale: "mod-held-stale",
};

fn pages(desk: &Desk) -> &Pages<QuestionGroup> {
    &desk.questions.list
}

/// What a card shows of its group, as a key: a report that came or went, or
/// a new version of the questions, draws the card again.
fn card_key(group: &QuestionGroup) -> (i64, Option<i64>, u32, usize, usize) {
    let reports = &group.reports;
    let current = reports.iter().filter(|report| report.same_version).count();
    let last = reports.last().map(|report| report.id);
    (group_id(group), last, group.open, reports.len(), current)
}

#[component]
pub fn QuestionsView(lang: RwSignal<Lang>, state: ModState) -> impl IntoView {
    let desk = state.desk;
    let rows = Memo::new(move |_| desk.with(|desk| desk.questions.list.rows().to_vec()));
    let more = Memo::new(move |_| desk.with(|desk| desk.questions.more()));
    let intro = view! {
        <p class="report-small">{move || t(lang.get(), "mod-questions-intro")}</p>
    };
    view! {
        <Listing lang=lang state=state pages=pages texts=TEXTS again=true
            refresh=Callback::new(move |()| state.ask(Desk::refresh_questions))
            top=intro.into_any()>
            <ul class="mod-rows">
                <For each=move || rows.get() key=card_key let(group)>
                    {move || card(lang.get(), state, group.clone(), unix_now(), local_time)}
                </For>
            </ul>
            {move || more.get().then(|| view! {
                <p class="report-small mod-questions-more">
                    {t(lang.get(), "mod-questions-more")}
                </p>
            })}
        </Listing>
    }
}

/// One question, as it is at `now`.
pub fn card(
    lang: Lang,
    state: ModState,
    group: QuestionGroup,
    now: u64,
    clock: impl Fn(u64) -> LocalTime,
) -> AnyView {
    let id = group_id(&group);
    let question = question_line(lang, &group);
    let count = t_with(
        lang,
        "mod-questions-count",
        &[("count", i64::from(group.open))],
    );
    let reports: Vec<_> = group
        .reports
        .iter()
        .map(|report| report_view(lang, report, now, &clock))
        .collect();
    let left = unseen(&group);
    let left = (left > 0).then(|| {
        let text = t_with(lang, "mod-questions-unseen", &[("count", left)]);
        view! { <p class="report-small">{text}</p> }
    });
    let label = t(lang, "mod-questions-close");
    // Every card has the same button: its name also says which question.
    let name = format!("{label} · {question}");
    let closing = Memo::new(move |_| state.desk.with(|desk| desk.closing(id)));
    let failed = move || match closing.get() {
        Closing::Failed(why) => {
            let icon = match why {
                "mod-unsure-offline" => Icon::Offline,
                _ => Icon::Warn,
            };
            Some(view! { <News icon=icon bad=true id=None text=t(lang, why) /> })
        }
        _ => None,
    };
    view! {
        <li class="mod-item mod-question">
            <Panel>
                <h3>{question}</h3>
                <Chip>{count}</Chip>
                <ul class="mod-said">{reports}</ul>
                {left}
                // Always on the page, so a screen reader reads what comes.
                <div role="status">{failed}</div>
                <div class="mod-acts">
                    <Button label=label name=name
                        busy=Signal::derive(move || closing.get() == Closing::Busy)
                        disabled=Signal::derive(move || closing.get() == Closing::Wait)
                        on_press=Callback::new(move |()| state.close_question(id)) />
                </div>
            </Panel>
        </li>
    }
    .into_any()
}

/// One report: what it says, where and when, and whether the questions are
/// others by now. Never who sent it: the server does not tell.
fn report_view(
    lang: Lang,
    report: &QuestionReportView,
    now: u64,
    clock: impl Fn(u64) -> LocalTime,
) -> AnyView {
    let place = t(lang, place_key(report.place));
    let when = when_text(lang, report.reported_at, now, clock);
    let old = (!report.same_version).then(|| {
        view! { <p class="report-small">{t(lang, "mod-questions-changed")}</p> }
    });
    view! {
        <li>
            <p class="mod-words">{report_line(lang, report)}</p>
            <p class="report-small">{format!("{place} · {when}")}</p>
            {old}
        </li>
    }
    .into_any()
}
