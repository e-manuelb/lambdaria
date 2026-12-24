//! One report: what it says, the conversation saved with it, who was
//! reported and who reported.

use lambdaria_shared::content::IslandRef;
use lambdaria_shared::moderation::{ContextLineView, ReportDetail, ReportedPlayer, SanctionView};
use leptos::prelude::*;

use super::{ModState, TITLE_ID};
use crate::chat_wait::LocalTime;
use crate::i18n::{Lang, t, t_with};
use crate::moderation::{
    Desk, Opened, Person, age_text, closed_reason, dismissed_text, kind_key, period_text,
    place_text, when_text,
};
use crate::sanction::date_line;
use crate::ui::chat::{local_time, unix_now};
use crate::ui::icon::{Glyph, Icon};
use crate::ui::parts::{Button, ButtonKind, Chip, EmptyState, Mark, TitleBar, Tone};
use crate::ui::report::category_key;

/// What names the window: "Moderation" and "Report 37".
pub const LABELLED: &str = "mod-title mod-sub";

#[component]
pub fn ReportView(
    lang: RwSignal<Lang>,
    state: ModState,
    island_name: Callback<IslandRef, Option<String>>,
    on_close: Callback<()>,
) -> impl IntoView {
    let desk = state.desk;
    let label = move |key: &'static str| Signal::derive(move || t(lang.get(), key));
    let number = Memo::new(move |_| desk.with(Desk::at));
    let title = move || {
        number
            .get()
            .map(|n| t_with(lang.get(), "mod-report-title", &[("n", n)]))
    };
    let opened = Memo::new(move |_| desk.with(|desk| desk.report().cloned()));
    let instead = move || {
        let (mark, key) = match opened.get()? {
            Opened::Loading => (Mark::Loading, "account-hidden-loading"),
            Opened::Failed(why) => (Mark::Icon(Icon::Warn), why.key()),
            Opened::Ready(_) => return None,
        };
        Some(view! { <EmptyState mark=mark>{t(lang.get(), key)}</EmptyState> })
    };
    let again = Callback::new(move |()| {
        if let Some(id) = number.get_untracked() {
            state.open_report(id);
        }
    });
    let content = move || match opened.get()? {
        // Asking again helps only when the server may answer otherwise.
        Opened::Failed(why) if why.may_pass() => Some(
            view! {
                <div class="mod-again">
                    <Button label=label("lessons-retry") icon=Icon::Again on_press=again />
                </div>
            }
            .into_any(),
        ),
        Opened::Loading | Opened::Failed(_) => None,
        Opened::Ready(report) => Some(facts(
            lang.get(),
            &report,
            island_name,
            unix_now(),
            local_time,
        )),
    };
    let decide = Callback::new(move |()| {
        if let Some(role) = state.role.get_untracked() {
            state.change(|desk| desk.decide(role));
        }
    });
    // Only an open report can be decided. For any other, the reason stands in
    // the button's place.
    let foot = move || {
        let Some(Opened::Ready(report)) = opened.get() else {
            return None;
        };
        let inside = match closed_reason(&report) {
            Some(why) => view! { <p class="mod-line">{t(lang.get(), why)}</p> }.into_any(),
            None => view! {
                <Button label=label("mod-decide") kind=ButtonKind::Main on_press=decide />
            }
            .into_any(),
        };
        Some(view! { <div class="report-foot">{inside}</div> })
    };
    view! {
        <TitleBar title=label("mod-title") icon=Icon::Shield id=TITLE_ID
            close_label=label("dialog-close") on_close=on_close />
        <div class="mod-bar">
            <h3 id="mod-sub">{title}</h3>
            <Button label=label("mod-back") icon=Icon::Back
                on_press=Callback::new(move |()| state.back()) />
        </div>
        <div class="ui-scroll report-body">
            <div role="status">{instead}</div>
            {content}
        </div>
        {foot}
    }
}

/// All that the report says. Whatever a player wrote goes on the page as
/// text: Leptos escapes it, and nothing here makes a link of it.
pub fn facts(
    lang: Lang,
    report: &ReportDetail,
    island_name: Callback<IslandRef, Option<String>>,
    now: u64,
    clock: impl Fn(u64) -> LocalTime,
) -> AnyView {
    let text = move |key: &str| t(lang, key);
    let place = place_text(lang, &report.place, |island| {
        island_name.run(island.clone())
    });
    let details = report
        .details
        .clone()
        .unwrap_or_else(|| text("mod-no-details"));
    let context = if report.context.is_empty() {
        view! { <p class="report-small">{text("mod-no-context")}</p> }.into_any()
    } else {
        let lines: Vec<_> = report.context.iter().map(|line| said(lang, line)).collect();
        view! { <div class="mod-said">{lines}</div> }.into_any()
    };
    let reporter = if report.reporter_name.trim().is_empty() {
        text("account-no-name")
    } else {
        report.reporter_name.clone()
    };
    let held = report.held.then(|| text("mod-held"));
    view! {
        <dl class="mod-facts">
            <dt>{text("mod-category")}</dt>
            <dd>{text(report.category.map_or("mod-cat-none", category_key))}</dd>
            <dt>{text("mod-when")}</dt>
            <dd>{when_text(lang, report.reported_at, now, &clock)}</dd>
            <dt>{text("mod-room")}</dt>
            <dd>{place}</dd>
            <dt>{text("mod-details")}</dt>
            <dd class="mod-words">{details}</dd>
        </dl>
        {held.map(|held| view! {
            <Chip tone=Tone::Off><Glyph icon=Icon::Lock /> {held}</Chip>
        })}
        <h3>{text("mod-context")}</h3>
        {context}
        <div class="mod-people">
            <section>
                <h3>{text("mod-reported")}</h3>
                {reported(lang, report, now, &clock)}
            </section>
            <section>
                <h3>{text("mod-reporter")}</h3>
                <p>{reporter}</p>
                <p class="report-small">{dismissed_text(lang, report.reporter_dismissed)}</p>
            </section>
        </div>
    }
    .into_any()
}

/// A line of the saved conversation. The one reported has a flag, and a word
/// for screen readers, not only another colour.
fn said(lang: Lang, line: &ContextLineView) -> impl IntoView + use<> {
    let nobody = line.sender.trim().is_empty();
    let sender = if nobody {
        t(lang, "mod-unknown-author")
    } else {
        line.sender.clone()
    };
    let flag = line.reported.then(|| {
        view! {
            <Glyph icon=Icon::Flag />
            <span class="ui-hidden">{t(lang, "mod-line-reported")}</span>
            " "
        }
    });
    view! {
        <p class:mod-bad=line.reported>
            {flag}
            <b class:mod-nobody=nobody>{sender}</b>
            " "
            {line.text.clone()}
        </p>
    }
}

/// Who was reported: the name, the age of the account and its sanctions.
fn reported(
    lang: Lang,
    report: &ReportDetail,
    now: u64,
    clock: impl Fn(u64) -> LocalTime,
) -> AnyView {
    let person = Person::of(report).text(lang);
    let Some(ReportedPlayer {
        account_days,
        sanctions,
        ..
    }) = &report.reported
    else {
        // The name kept with a report set aside, when there is one.
        let kept = report.held_name.clone().filter(|name| !name.is_empty());
        return view! {
            {kept.map(|name| view! { <p>{name}</p> })}
            <p>{person}</p>
        }
        .into_any();
    };
    let past = if sanctions.is_empty() {
        view! { <p class="report-small">{t(lang, "mod-past-none")}</p> }.into_any()
    } else {
        let lines: Vec<_> = sanctions
            .iter()
            .map(|sanction| view! { <li>{past_text(lang, sanction, now, &clock)}</li> })
            .collect();
        view! {
            <p class="mod-past">{t(lang, "mod-past")}</p>
            <ul class="report-small">{lines}</ul>
        }
        .into_any()
    };
    view! {
        <p>{person}</p>
        <p class="report-small">{age_text(lang, *account_days)}</p>
        {past}
    }
    .into_any()
}

/// "Pause chat · Spam or advertising · Dec 3–Dec 4", and when it was lifted.
fn past_text(
    lang: Lang,
    sanction: &SanctionView,
    now: u64,
    clock: impl Fn(u64) -> LocalTime,
) -> String {
    let mut parts = vec![
        t(lang, kind_key(sanction.kind)),
        t(lang, category_key(sanction.rule)),
        period_text(lang, sanction.starts_at, sanction.ends_at, now, &clock),
    ];
    if let Some(at) = sanction.lifted_at {
        parts.push(date_line(
            lang,
            "mod-past-lifted",
            at / 60 * 60,
            now,
            &clock,
        ));
    }
    parts.join(" · ")
}
