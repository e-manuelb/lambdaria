//! The decision about a report: what to do, for how long, the broken rule
//! and the message to the player; then the same decision in one sentence, to
//! confirm.

use lambdaria_shared::moderation::{Decision, ReportCategory, SanctionLength};
use leptos::prelude::*;

use super::{ModState, NEWS_ID, News, TITLE_ID};
use crate::i18n::{Lang, t, t_with};
use crate::moderation::{Action, Desk, Form, Opened, Person, confirm_text, counter, length_key};
use crate::ui::icon::{Glyph, Icon};
use crate::ui::parts::{Button, ButtonKind, TitleBar};
use crate::ui::report::category_key;

/// The id of the message field, which its label points at.
pub const MESSAGE_ID: &str = "mod-message-field";

/// The id of the warning under it.
const WARNING_ID: &str = "mod-message-warning";

/// The id of the line that says what is still missing; the "Review" button
/// points at it.
const NEEDS_ID: &str = "mod-needs";

/// A part of the form, for what only that part draws.
// Book ch. 19 (function pointers): `read` is a plain function, such as
// `Form::action`, so it is copied into the memo and captures nothing.
fn pick<T>(state: ModState, read: fn(&Form) -> Option<T>) -> Memo<Option<T>>
where
    T: PartialEq + Send + Sync + 'static,
{
    Memo::new(move |_| state.desk.with(|desk| desk.form().and_then(read)))
}

fn actions(desk: &Desk) -> &'static [Action] {
    desk.form().map_or(&[], Form::actions)
}

fn lengths(desk: &Desk) -> &'static [SanctionLength] {
    desk.form().map_or(&[], Form::lengths)
}

/// The choices of one question, side by side. They are radios of the same
/// `name`: the browser moves between them with the arrows and tells a screen
/// reader that only one counts.
// Book ch. 10 (generics): the action, the length and the rule are three
// types, and `T` stands for each.
fn choices<T>(
    lang: RwSignal<Lang>,
    name: &'static str,
    items: &'static [T],
    key: fn(T) -> &'static str,
    picked: Memo<Option<T>>,
    choose: Callback<T>,
) -> impl IntoView
where
    T: Copy + PartialEq + Send + Sync + 'static,
{
    let chips: Vec<_> = items
        .iter()
        .map(|&item| {
            let chosen = move || picked.get() == Some(item);
            view! {
                <label class="ui-opt mod-opt">
                    <input type="radio" name=name prop:checked=chosen
                        on:change=move |_| choose.run(item) />
                    <span class="ui-face mod-face">
                        // The check says it without the colour.
                        {move || chosen().then(|| view! { <Glyph icon=Icon::Check /> })}
                        <span class="ui-answer">{move || t(lang.get(), key(item))}</span>
                    </span>
                </label>
            }
        })
        .collect();
    view! { <div class="mod-chips">{chips}</div> }
}

#[component]
pub fn Decide(lang: RwSignal<Lang>, state: ModState, on_close: Callback<()>) -> impl IntoView {
    let desk = state.desk;
    let label = move |key: &'static str| Signal::derive(move || t(lang.get(), key));
    let number = Memo::new(move |_| desk.with(Desk::at));
    let title = Signal::derive(move || {
        let n = number.get().unwrap_or_default();
        t_with(lang.get(), "mod-decision-title", &[("n", n)])
    });

    let action = pick(state, Form::action);
    let length = pick(state, Form::length);
    let rule = pick(state, |form| form.rule);
    let missing = pick(state, Form::missing);
    let offered = Memo::new(move |_| desk.with(actions));
    let allowed = Memo::new(move |_| desk.with(lengths));
    let is_sanction =
        Memo::new(move |_| desk.with(|desk| desk.form().is_some_and(Form::is_sanction)));
    let count = Memo::new(move |_| desk.with(|desk| desk.form().map_or(0, Form::count)));
    let too_long = move || missing.get() == Some("mod-message-too-long");
    let message = move || {
        desk.with(|desk| {
            desk.form()
                .map(|form| form.message.clone())
                .unwrap_or_default()
        })
    };
    // How the last try went, or that there is nobody left to sanction.
    let news = pick(state, |form| {
        form.error.or(form.gone.then_some("mod-account-gone"))
    });

    let news_view = move || {
        news.get().map(|key| {
            let icon = match key {
                "mod-send-failed" => Icon::Offline,
                "mod-account-gone" => Icon::Info,
                _ => Icon::Warn,
            };
            let bad = key != "mod-account-gone";
            view! { <News icon=icon text=t(lang.get(), key) bad=bad /> }
        })
    };
    let choose_action =
        Callback::new(move |item| state.edit(move |form: &mut Form| form.choose(item)));
    let choose_length =
        Callback::new(move |item| state.edit(move |form: &mut Form| form.choose_length(item)));
    let choose_rule =
        Callback::new(move |item| state.edit(move |form: &mut Form| form.rule = Some(item)));

    let sanction = move || {
        is_sanction.get().then(|| {
            view! {
                <fieldset class="report-options">
                    <legend>{label("mod-length")}</legend>
                    {move || {
                        choices(lang, "mod-length", allowed.get(), length_key, length, choose_length)
                    }}
                </fieldset>
                <fieldset class="report-options">
                    <legend>{label("mod-rule")}</legend>
                    {choices(
                        lang,
                        "mod-rule",
                        &ReportCategory::ALL,
                        category_key,
                        rule,
                        choose_rule,
                    )}
                </fieldset>
                <label class="ui-label mod-field" for=MESSAGE_ID>{label("mod-message")}</label>
                <div class="ui-input report-text">
                    // No `maxlength`: the browser counts an emoji as two and
                    // cuts what is pasted without a word. Here all of it
                    // stays, and the counter says that it is too much.
                    <textarea id=MESSAGE_ID rows="3"
                        aria-describedby=format!("{WARNING_ID} {NEEDS_ID}")
                        aria-invalid=move || too_long().then_some("true")
                        prop:value=message
                        on:input=move |e| {
                            let text = event_target_value(&e);
                            state.edit(|form| form.message = text);
                        }>
                    </textarea>
                </div>
                <div class="mod-under">
                    <p class="mod-warning" id=WARNING_ID>
                        <Glyph icon=Icon::Warn />
                        <span>{label("mod-message-warning")}</span>
                    </p>
                    <span class="mod-count" class:bad=too_long>
                        {move || counter(count.get())}
                    </span>
                </div>
            }
        })
    };
    view! {
        <TitleBar title=title icon=Icon::Shield id=TITLE_ID
            close_label=label("dialog-close") on_close=on_close />
        <div class="ui-scroll report-body">
            {news_view}
            <fieldset class="report-options">
                <legend>{label("mod-action")}</legend>
                {move || {
                    choices(lang, "mod-action", offered.get(), Action::key, action, choose_action)
                }}
            </fieldset>
            {sanction}
            <p class="report-small" id=NEEDS_ID hidden=move || missing.get().is_none()>
                {move || missing.get().map(|key| t(lang.get(), key))}
            </p>
        </div>
        <div class="report-foot">
            <Button label=label("dialog-cancel")
                on_press=Callback::new(move |()| state.back()) />
            <Button label=label("mod-review") kind=ButtonKind::Main
                disabled=Signal::derive(move || missing.get().is_some())
                on_press=Callback::new(move |()| {
                    state.change(Desk::review);
                })
                attr:aria-describedby=NEEDS_ID />
        </div>
    }
}

/// "Confirm decision": the sentence says exactly what "Confirm" sends.
#[component]
pub fn Confirm(lang: RwSignal<Lang>, state: ModState, on_close: Callback<()>) -> impl IntoView {
    let desk = state.desk;
    let label = move |key: &'static str| Signal::derive(move || t(lang.get(), key));
    let sentence = move || {
        desk.with(|desk| {
            let Some(Opened::Ready(report)) = desk.report() else {
                return None;
            };
            let decision = desk.review_of()?;
            Some(confirm_text(lang.get(), decision, &Person::of(report)))
        })
    };
    let sending = Signal::derive(move || desk.with(Desk::sending));
    // Red only for what hurts somebody.
    let kind = match desk.with_untracked(|desk| desk.review_of().cloned()) {
        Some(Decision::Dismiss) => ButtonKind::Main,
        _ => ButtonKind::Danger,
    };
    view! {
        <TitleBar title=label("mod-confirm-title") icon=Icon::Warn id=TITLE_ID
            close_label=label("dialog-close") on_close=on_close />
        <p class="mod-line" id=NEWS_ID><b>{sentence}</b></p>
        // The blocks on the button are only for the eye. Always on the page:
        // a screen reader reads what changes inside a status.
        <p class="ui-hidden" role="status">
            {move || sending.get().then(|| t(lang.get(), "mod-sending"))}
        </p>
        <div class="report-foot">
            // `off` and not `disabled`: whoever has the focus keeps it.
            <Button label=label("dialog-cancel") off=sending
                on_press=Callback::new(move |()| state.back()) />
            <Button label=label("mod-confirm") kind=kind busy=sending
                on_press=Callback::new(move |()| state.confirm()) />
        </div>
    }
}
