//! One report: what it says, the conversation saved with it, who was
//! reported and who reported.

use lambdaria_shared::moderation::{
    ContextLineView, ReportDetail, ReportedPlayer, Role, SanctionView,
};
use leptos::prelude::*;

use super::held::status_chip;
use super::{ModState, Problem, TITLE_ID, hide};
use crate::chat_wait::LocalTime;
use crate::i18n::Lang;
use crate::i18n::panel::{t, t_text, t_with};
use crate::mod_common::{Named, place_text};
use crate::moderation::{
    Desk, Opened, Origin, Person, age_text, closed_reason, date_text, dismissed_text, kind_key,
    period_text, when_text,
};
use crate::ui::chat::{local_time, unix_now};
use crate::ui::icon::{Glyph, Icon};
use crate::ui::parts::{Button, ButtonKind, Chip, EmptyState, Mark, TitleBar};
use crate::ui::report::category_key;

/// What names the window: "Moderation" and "Report 37".
pub const LABELLED: &str = "mod-title mod-sub";

#[component]
pub fn ReportView(
    lang: RwSignal<Lang>,
    state: ModState,
    content_name: Callback<Named, Option<String>>,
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
    let again = Callback::new(move |()| state.ask(Desk::reopen));
    let held = move || {
        let report = opened.get();
        let held = matches!(&report, Some(Opened::Ready(report)) if report.held);
        held.then(|| {
            view! {
                <Chip><Glyph icon=Icon::Lock /> {t(lang.get(), "mod-held")}</Chip>
            }
        })
    };
    // Where the report was opened does not change while it is on the screen.
    let back = match desk.with_untracked(Desk::origin) {
        Origin::Queue => "mod-back",
        Origin::Held => "mod-held-back",
        Origin::Appeals => "mod-appeals-back",
    };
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
            hide::action(lang.get(), state, &report),
            content_name,
            unix_now(),
            local_time,
        )),
    };
    let foot = move || match opened.get() {
        Some(Opened::Ready(report)) => Some(foot(lang.get(), state, &report)),
        _ => None,
    };
    view! {
        <TitleBar title=label("mod-title") icon=Icon::Shield id=TITLE_ID
            close_label=label("dialog-close") on_close=on_close />
        <div class="mod-bar">
            <div class="mod-name"><h3 id="mod-sub">{title}</h3> {held}</div>
            <Button label=label(back) icon=Icon::Back
                on_press=Callback::new(move |()| state.back()) />
        </div>
        <Problem lang=lang state=state />
        <div class="ui-scroll report-body">
            <div role="status">{instead}</div>
            {content}
        </div>
        {foot}
    }
}

/// What can be done with the report. Only an open one can be decided: for any
/// other, the reason stands in the button's place. An owner holds or releases
/// any of them.
pub fn foot(lang: Lang, state: ModState, report: &ReportDetail) -> AnyView {
    let decide = Callback::new(move |()| {
        if let Some(role) = state.role.get_untracked() {
            state.change(|desk| desk.decide(role));
        }
    });
    let ask_hold = Callback::new(move |()| {
        let role = state.role.get_untracked();
        state.change(|desk| desk.ask_hold(role));
    });
    let (key, icon) = if report.held {
        ("mod-release", Icon::Unlock)
    } else {
        ("mod-hold", Icon::Lock)
    };
    let owner = state.role.get_untracked() == Some(Role::Owner);
    let hold = owner.then(|| view! { <Button label=t(lang, key) icon=icon on_press=ask_hold /> });
    match closed_reason(report) {
        // The reason stands before the button, at the start of the line.
        Some(why) => view! {
            <div class="report-foot">
                <p class="mod-closed">{t(lang, why)}</p>
                {hold}
            </div>
        }
        .into_any(),
        None => view! {
            <div class="report-foot">
                {hold}
                <Button label=t(lang, "mod-decide") kind=ButtonKind::Main on_press=decide />
            </div>
        }
        .into_any(),
    }
}

/// All that the report says. Whatever a player wrote goes on the page as
/// text: Leptos escapes it, and nothing here makes a link of it. `action`
/// stands beside the reported line.
pub fn facts(
    lang: Lang,
    report: &ReportDetail,
    mut action: Option<AnyView>,
    content_name: Callback<Named, Option<String>>,
    now: u64,
    clock: impl Fn(u64) -> LocalTime,
) -> AnyView {
    let text = move |key: &str| t(lang, key);
    let place = place_text(lang, &report.place, |named| content_name.run(named));
    let details = report
        .details
        .clone()
        .unwrap_or_else(|| text("mod-no-details"));
    let context = if report.context.is_empty() {
        view! { <p class="report-small">{text("mod-no-context")}</p> }.into_any()
    } else {
        let mut lines = Vec::new();
        for line in &report.context {
            // Book ch. 6 (`Option::take`): the first reported line gets the
            // action, and `None` stays for the others.
            let beside = if line.reported { action.take() } else { None };
            lines.push(said(lang, line, beside));
        }
        view! { <div class="mod-said">{lines}</div> }.into_any()
    };
    let reporter = if report.reporter_name.trim().is_empty() {
        text("account-no-name")
    } else {
        report.reporter_name.clone()
    };
    // Among the held reports there are decided ones too.
    let status = report.held.then(|| {
        view! {
            <dt>{text("mod-held-status")}</dt>
            <dd>{status_chip(lang, report.status)}</dd>
        }
    });
    view! {
        <dl class="mod-facts">
            {status}
            <dt>{text("mod-category")}</dt>
            <dd>{text(report.category.map_or("mod-cat-none", category_key))}</dd>
            <dt>{text("mod-when")}</dt>
            <dd>{when_text(lang, report.reported_at, now, &clock)}</dd>
            <dt>{text("mod-room")}</dt>
            <dd>{place}</dd>
            <dt>{text("mod-details")}</dt>
            <dd class="mod-words">{details}</dd>
        </dl>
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
/// for screen readers, not only another colour. `action` stands beside it.
fn said(lang: Lang, line: &ContextLineView, action: Option<AnyView>) -> AnyView {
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
    let words = view! {
        {flag}
        <b class:mod-nobody=nobody>{sender}</b>
        " "
        {line.text.clone()}
    };
    match action {
        Some(action) => view! {
            <div class="mod-bad mod-hit">
                <p>{words}</p>
                {action}
            </div>
        }
        .into_any(),
        None => view! { <p class:mod-bad=line.reported>{words}</p> }.into_any(),
    }
}

/// Who was reported: the name, the age of the account and its sanctions.
fn reported(
    lang: Lang,
    report: &ReportDetail,
    now: u64,
    clock: impl Fn(u64) -> LocalTime,
) -> AnyView {
    let person = Person::of(report);
    // The name a held report was kept with, when the account is gone or has
    // another one now.
    let kept = report.held_name.clone().filter(|name| {
        let now = report.reported.as_ref().map(|player| &player.name);
        !name.trim().is_empty() && now != Some(name)
    });
    let kept = kept.map(|name| {
        view! { <p class="report-small">{t_text(lang, "mod-held-name", &[("name", &name)])}</p> }
    });
    let person = person.text(lang);
    let Some(ReportedPlayer {
        account_days,
        sanctions,
        ..
    }) = &report.reported
    else {
        return view! {
            <p>{person}</p>
            {kept}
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
        {kept}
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
        parts.push(date_text(lang, "mod-past-lifted", at, now, &clock));
    }
    parts.join(" · ")
}
