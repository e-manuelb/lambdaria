//! The report dialog (M2 Task 17, M9 Task 9), as in the approved reference
//! `docs/superpowers/specs/assets/m9-moderation/` (`mod.html?screen=report-message`,
//! `report-player` and `report-child`): a panel over a veil, in the middle
//! on a wide screen and filling a phone's. It quotes the message, asks what
//! the problem is ([`ReportCategory`]), has an optional details field (up
//! to 300 characters) and "Also mute", ticked by default. A note says what
//! the moderators will see. Only the middle scrolls: the title and the
//! buttons stay in sight.
//!
//! [`ReportForm`] holds what the player filled in, as plain Rust tested on
//! the host. The server checks the report again (ADR 027).

use lambdaria_shared::chat::MessageId;
use lambdaria_shared::protocol::{ClientMsg, PlayerId, ReportCategory};
use lambdaria_shared::report::{MAX_REPORT_DETAILS_CHARS, ReportDetails};
use leptos::html;
use leptos::prelude::*;
use wasm_bindgen::JsCast;
use wasm_bindgen::prelude::Closure;

use crate::i18n::{Lang, t, t_text, t_with};
use crate::ui::focus::{hold_focus, wrap_focus};
use crate::ui::icon::{Glyph, Icon};
use crate::ui::parts::{Button, ButtonKind, CheckBox, Panel, TitleBar};

/// A message quoted in the report.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Quoted {
    pub msg: MessageId,
    pub text: String,
    /// When it was said (unix seconds), for "2 min ago".
    pub at: u64,
}

/// Who is reported, and maybe which of their messages.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReportTarget {
    pub id: PlayerId,
    pub name: String,
    /// `None` when the report is about the player (from their card).
    pub msg: Option<Quoted>,
    /// The repository link their card shows (M4.5 Task 11), so the report
    /// covers it too: it goes first in the details the moderators read.
    pub repo: Option<String>,
}

/// The dialog's fields.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReportForm {
    pub target: ReportTarget,
    /// What the report is about: `None` until the player picks it.
    pub category: Option<ReportCategory>,
    details: String,
    /// "Also mute": ticked when the dialog opens.
    pub also_mute: bool,
}

impl ReportForm {
    pub fn new(target: ReportTarget) -> ReportForm {
        ReportForm {
            target,
            category: None,
            details: String::new(),
            also_mute: true,
        }
    }

    /// The player typed `raw` in the details field. Kept to the first
    /// [`MAX_REPORT_DETAILS_CHARS`] characters, the server's own limit.
    pub fn set_details(&mut self, raw: &str) {
        // Book ch. 8 (strings): `chars` walks characters, not bytes, so
        // the cut never splits a multi-byte character.
        self.details = raw.chars().take(MAX_REPORT_DETAILS_CHARS).collect();
    }

    /// The details as kept (what the field shows).
    pub fn details(&self) -> &str {
        &self.details
    }

    /// The report to send, or `None` while no category is picked. The
    /// details are cleaned as the server will clean them, or none when
    /// blank.
    pub fn message(&self) -> Option<ClientMsg> {
        // Book ch. 9 (the `?` operator): on an `Option`, `?` returns `None`
        // at once when there is no value, so no report leaves without one.
        let category = self.category?;
        // Book ch. 6 (match on `Option`): with a repository, its link
        // leads the details; the whole stays within the server's limit,
        // so what the player typed is cut first, never the link.
        let raw = match &self.target.repo {
            Some(url) => format!("{url} {}", self.details),
            None => self.details.clone(),
        };
        let raw: String = raw.chars().take(MAX_REPORT_DETAILS_CHARS).collect();
        let details = ReportDetails::parse(&raw)
            .ok()
            .flatten()
            .map(|d| d.as_str().to_string());
        Some(ClientMsg::Report {
            id: self.target.id,
            msg: self.target.msg.as_ref().map(|q| q.msg),
            category: Some(category),
            details,
            also_mute: self.also_mute,
        })
    }
}

/// Whole minutes since `at`, for the quote's "2 min ago", or `None` under
/// a minute (a line just said needs no age).
pub fn minutes_ago(at: u64, now: u64) -> Option<u64> {
    let minutes = now.saturating_sub(at) / 60;
    (minutes > 0).then_some(minutes)
}

/// The text of a category's option.
pub fn category_key(category: ReportCategory) -> &'static str {
    // Book ch. 6 (match): every variant needs its arm, so a new category
    // does not compile until it has a text.
    match category {
        ReportCategory::Harassment => "mod-cat-harassment",
        ReportCategory::Hate => "mod-cat-hate",
        ReportCategory::Sexual => "mod-cat-sexual",
        ReportCategory::ChildSafety => "mod-cat-child-safety",
        ReportCategory::PersonalInfo => "mod-cat-personal-info",
        ReportCategory::Spam => "mod-cat-spam",
        ReportCategory::Name => "mod-cat-name",
        ReportCategory::Other => "mod-cat-other",
    }
}

/// The note that says what the moderators will see. It follows what the
/// server copies: the message and the ones before it, or the room's latest
/// ones when the report is about the player.
pub fn note_key(target: &ReportTarget) -> &'static str {
    match target.msg {
        Some(_) => "report-context-note",
        None => "mod-note-player",
    }
}

/// The id of the line that says a category is still missing; the options
/// and the send button point at it.
const NEEDS_ID: &str = "report-needs";

/// The id of the details field, which its label points at.
const DETAILS_ID: &str = "report-details-field";

/// Finds that field, by its id.
const DETAILS_FIELD: &str = "#report-details-field";

/// The part of the page the player sees, as the style of a fixed box. Most
/// phones do not resize the page for the on-screen keyboard: only the
/// visual viewport gets shorter, and it may slide down. Zoomed in, it is a
/// window over the page, and the box stays as it is.
fn seen_area(top: f64, height: f64, scale: f64) -> String {
    if scale > 1.01 {
        return String::new();
    }
    format!("top:{}px;height:{}px", top.round(), height.round())
}

/// [`seen_area`], kept up to date while the dialog is open. `field` is the
/// selector of the text fields in it, which must stay in sight over the
/// keyboard.
pub fn keep_in_view(field: &'static str) -> RwSignal<String> {
    let area = RwSignal::new(String::new());
    let measure = move || {
        let Some(view) = window().visual_viewport() else {
            return;
        };
        let now = seen_area(view.offset_top(), view.height(), view.scale());
        if area.try_get_untracked().is_none_or(|before| before == now) {
            return;
        }
        area.set(now);
        // Once the dialog has its new height, the field being typed in is
        // brought back into sight.
        request_animation_frame(move || {
            let active = document().active_element();
            if let Some(active) = active.filter(|el| el.matches(field).unwrap_or(false)) {
                active.scroll_into_view_with_bool(false);
            }
        });
    };
    Effect::new(move |_| {
        measure();
        let Some(view) = window().visual_viewport() else {
            return;
        };
        // Book ch. 15 (Drop): the browser may call the closure only while it
        // is alive, so it is stored with the dialog, and taken off the
        // viewport before the dialog goes.
        let on_change = Closure::<dyn Fn()>::new(measure);
        for kind in ["resize", "scroll"] {
            let _ = view.add_event_listener_with_callback(kind, on_change.as_ref().unchecked_ref());
        }
        let kept = StoredValue::new_local((view, on_change));
        on_cleanup(move || {
            kept.try_with_value(|(view, on_change)| {
                for kind in ["resize", "scroll"] {
                    let _ = view.remove_event_listener_with_callback(
                        kind,
                        on_change.as_ref().unchecked_ref(),
                    );
                }
            });
        });
    });
    area
}

/// The window of a report: the veil, the box in the part of the page the
/// player sees, and what the keyboard does in it. The report of a question
/// (`ui/question.rs`) stands in it too. Escape closes it from the page
/// (`app.rs`). `narrow` is for a window with one column of options.
#[component]
pub(super) fn ReportShell(
    /// The id of the title, which names the window.
    title: &'static str,
    /// Finds its text field, as for [`keep_in_view`].
    field: &'static str,
    /// A press on the veil.
    on_veil: Callback<()>,
    #[prop(optional)] narrow: bool,
    children: Children,
) -> impl IntoView {
    // The dialog takes the focus when it opens, so the keyboard and the
    // screen reader start inside it, and no phone opens its keyboard.
    let dialog = NodeRef::<html::Div>::new();
    dialog.on_load(|el| {
        let _ = el.focus();
    });
    hold_focus(dialog);
    let area = keep_in_view(field);
    let class = if narrow {
        "report-box report-narrow"
    } else {
        "report-box"
    };
    view! {
        <div class="report-veil" on:click=move |_| on_veil.run(())></div>
        <div class="report" style=move || area.get()>
            <div class=class role="dialog" aria-modal="true" aria-labelledby=title
                tabindex="-1" node_ref=dialog
                on:keydown=move |e| {
                    // The arrows, Enter and the letters belong to the dialog,
                    // not to what is behind it.
                    if e.key() == "Escape" {
                        return;
                    }
                    e.stop_propagation();
                    // Tab goes round in the dialog, not out to the page.
                    if e.key() == "Tab"
                        && let Some(dialog) = dialog.try_get_untracked().flatten()
                        && wrap_focus(&dialog, e.shift_key())
                    {
                        e.prevent_default();
                    }
                }>
                {children()}
            </div>
        </div>
    }
}

/// One category of a report. Those with the same `name` are one group: the
/// arrows move in it, and Tab leaves it. The browser does both.
#[component]
pub(super) fn ReportOption(
    name: &'static str,
    value: &'static str,
    #[prop(into)] text: Signal<String>,
    #[prop(into)] picked: Signal<bool>,
    on_pick: Callback<()>,
) -> impl IntoView {
    view! {
        <label class="ui-opt report-opt">
            <input type="radio" name=name value=value prop:checked=move || picked.get()
                on:change=move |_| on_pick.run(()) />
            <span class="ui-face">
                <span class="report-dot" aria-hidden="true"></span>
                <span class="ui-answer">{move || text.get()}</span>
            </span>
        </label>
    }
}

/// The text field of a report. `id` is for its label, and `counter` is the
/// id of the line that counts its characters.
#[component]
pub(super) fn ReportText(
    id: &'static str,
    #[prop(into)] value: Signal<String>,
    on_input: Callback<String>,
    #[prop(optional, into)] hint: MaybeProp<String>,
    #[prop(optional)] counter: Option<&'static str>,
    #[prop(optional, into)] readonly: Signal<bool>,
) -> impl IntoView {
    view! {
        <div class="ui-input report-text">
            <textarea id=id rows="2"
                // The browser counts UTF-16 units; the form keeps the 300
                // characters the server counts.
                maxlength=MAX_REPORT_DETAILS_CHARS * 2
                placeholder=move || hint.get()
                aria-describedby=counter
                readonly=move || readonly.get()
                prop:value=move || value.get()
                on:input=move |e| on_input.run(event_target_value(&e))>
            </textarea>
        </div>
    }
}

/// The report dialog, over a veil, while `form` holds a report. `now` is
/// the unix time, for the quote's age. [`ReportShell`] is what needs a
/// browser: the focus, the keys and the room left on the page;
/// [`ReportPanel`] is the rest.
#[component]
pub fn ReportDialog(
    lang: RwSignal<Lang>,
    form: RwSignal<Option<ReportForm>>,
    now: u64,
    on_send: Callback<ReportForm>,
) -> impl IntoView {
    view! {
        <ReportShell title="report-title" field=DETAILS_FIELD
            on_veil=Callback::new(move |()| form.set(None))>
            <ReportPanel lang=lang form=form now=now on_send=on_send />
        </ReportShell>
    }
}

/// The panel of the dialog: the quote, the options, the details and the
/// buttons.
#[component]
fn ReportPanel(
    lang: RwSignal<Lang>,
    form: RwSignal<Option<ReportForm>>,
    now: u64,
    on_send: Callback<ReportForm>,
) -> impl IntoView {
    let close = Callback::new(move |()| form.set(None));
    // Read once: who and what is reported does not change while it is open.
    let Some(target) = form.with_untracked(|f| f.as_ref().map(|f| f.target.clone())) else {
        return ().into_any();
    };
    // Book ch. 13 (closures): `change` takes what to do to the form as a
    // closure, and `update` lends it the form inside the signal.
    let change = move |edit: &dyn Fn(&mut ReportForm)| {
        form.update(|f| {
            if let Some(f) = f {
                edit(f);
            }
        });
    };
    let name = target.name.clone();
    let title = {
        let name = name.clone();
        let is_message = target.msg.is_some();
        Signal::derive(move || {
            if is_message {
                t(lang.get(), "report-title-message")
            } else {
                t_text(lang.get(), "report-title-player", &[("name", &name)])
            }
        })
    };
    let note = note_key(&target);
    let author = name.clone();
    let quote = target.msg.map(|quote| {
        let ago = minutes_ago(quote.at, now).map(|minutes| {
            let count = i64::try_from(minutes).unwrap_or(i64::MAX);
            view! {
                <span class="report-age">
                    {move || t_with(lang.get(), "time-minutes-ago", &[("count", count)])}
                </span>
                " "
            }
        });
        view! {
            <div class="report-said">
                <Panel>
                    <blockquote class="report-quote">
                        <b>{author}</b>
                        " "
                        {ago}
                        {quote.text}
                    </blockquote>
                </Panel>
            </div>
        }
    });
    // A memo, so typing in the details does not redraw what hangs on it.
    let picked = Memo::new(move |_| form.with(|f| f.as_ref().and_then(|f| f.category)));
    let missing = Signal::derive(move || picked.get().is_none());
    let options = ReportCategory::ALL.map(|category| {
        view! {
            <ReportOption name="report-category" value=category.id()
                text=Signal::derive(move || t(lang.get(), category_key(category)))
                picked=Signal::derive(move || picked.get() == Some(category))
                on_pick=Callback::new(move |()| change(&|f| f.category = Some(category))) />
        }
    });
    let details = Signal::derive(move || {
        form.with(|f| {
            f.as_ref()
                .map(|f| f.details().to_string())
                .unwrap_or_default()
        })
    });
    let also_mute = Signal::derive(move || form.with(|f| f.as_ref().is_some_and(|f| f.also_mute)));
    let send = Callback::new(move |()| {
        if let Some(f) = form.get_untracked() {
            on_send.run(f);
        }
    });
    view! {
        <Panel>
            <TitleBar title=title icon=Icon::Flag id="report-title"
                close_label=Signal::derive(move || t(lang.get(), "dialog-close"))
                on_close=close />
            <div class="ui-scroll report-body">
                {quote}
                <p class="report-small">{move || t(lang.get(), note)}</p>
                <fieldset class="report-options" aria-describedby=NEEDS_ID>
                    <legend>{move || t(lang.get(), "mod-cat-title")}</legend>
                    <div class="report-grid">{options}</div>
                </fieldset>
                <label class="ui-label report-label" for=DETAILS_ID>
                    {move || t(lang.get(), "report-details")}
                </label>
                <ReportText id=DETAILS_ID value=details
                    hint=Signal::derive(move || Some(t(lang.get(), "report-details-hint")))
                    on_input=Callback::new(move |text: String| {
                        change(&|f| f.set_details(&text));
                    }) />
                <CheckBox on=also_mute
                    on_change=Callback::new(move |on| change(&|f| f.also_mute = on))>
                    {move || t_text(lang.get(), "report-also-mute", &[("name", &name)])}
                </CheckBox>
            </div>
            // Always on the page: a screen reader announces a change
            // inside a status, not a status that has just appeared.
            <div class="report-urgent" role="status">
                {move || (picked.get() == Some(ReportCategory::ChildSafety)).then(|| view! {
                    <Panel>
                        <Glyph icon=Icon::Warn />
                        <span>{move || t(lang.get(), "mod-child-emergency")}</span>
                    </Panel>
                })}
            </div>
            // Beside the button it is about: a phone shows it without a scroll.
            <p class="report-small" id=NEEDS_ID hidden=move || !missing.get()>
                // Emptied too: a description is read out even
                // from a hidden line.
                {move || missing.get().then(|| t(lang.get(), "mod-report-needs-category"))}
            </p>
            <div class="report-foot">
                <Button label=Signal::derive(move || t(lang.get(), "dialog-cancel"))
                    on_press=close />
                <Button label=Signal::derive(move || t(lang.get(), "report-send"))
                    kind=ButtonKind::Main disabled=missing on_press=send
                    attr:aria-describedby=NEEDS_ID />
            </div>
        </Panel>
    }
    .into_any()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn target() -> ReportTarget {
        ReportTarget {
            id: PlayerId(4),
            name: "Duda".to_string(),
            msg: Some(Quoted {
                msg: MessageId(12),
                text: "dica: leiam o porquê".to_string(),
                at: 1_000,
            }),
            repo: None,
        }
    }

    /// A form with a category picked, so it can be sent.
    fn ready(target: ReportTarget) -> ReportForm {
        let mut form = ReportForm::new(target);
        form.category = Some(ReportCategory::Spam);
        form
    }

    /// The panel's HTML for `form`, drawn on the host.
    fn drawn(form: ReportForm) -> String {
        let owner = Owner::new();
        owner.with(|| {
            let lang = RwSignal::new(Lang::En);
            let form = RwSignal::new(Some(form));
            view! { <ReportPanel lang=lang form=form now=0 on_send=Callback::new(|_| ()) /> }
                .to_html()
        })
    }

    #[test]
    fn nothing_is_sent_without_a_category() {
        let mut form = ReportForm::new(target());
        form.set_details("rude");
        assert_eq!(form.message(), None);
        for category in ReportCategory::ALL {
            form.category = Some(category);
            let Some(ClientMsg::Report { category: sent, .. }) = form.message() else {
                panic!("a report");
            };
            assert_eq!(sent, Some(category));
        }
    }

    /// The send button is off, and says why, until a category is picked.
    #[test]
    fn send_is_off_until_a_category_is_picked() {
        let send = |html: &str| {
            let at = html.find("ui-main").expect("the send button");
            let start = html[..at].rfind('<').expect("its tag");
            let end = start + html[start..].find('>').expect("the tag's end");
            html[start..end].to_string()
        };
        let html = drawn(ReportForm::new(target()));
        assert!(send(&html).contains(" disabled"), "{}", send(&html));
        assert!(send(&html).contains("aria-describedby=\"report-needs\""));
        assert!(html.contains("id=\"report-needs\""));
        assert!(html.contains("Pick the problem to send."));
        assert_eq!(html.matches("type=\"radio\"").count(), 8);
        let html = drawn(ready(target()));
        assert!(!send(&html).contains(" disabled"), "{}", send(&html));
        assert!(!html.contains("Pick the problem to send."));
    }

    /// Board row 884: on a phone the middle scrolls, and the reason must be
    /// in sight without it.
    #[test]
    fn the_reason_send_is_off_stays_beside_it() {
        let html = drawn(ReportForm::new(target()));
        let at = |part: &str| html.find(part).unwrap_or_else(|| panic!("{part}: {html}"));
        // The status between them ends the part that scrolls.
        assert!(at("class=\"report-urgent\"") < at("id=\"report-needs\""));
        assert!(at("id=\"report-needs\"") < at("class=\"report-foot\""));
    }

    #[test]
    fn child_safety_shows_the_emergency_line() {
        let line = "call your local emergency number";
        for category in ReportCategory::ALL {
            let mut form = ReportForm::new(target());
            form.category = Some(category);
            let shown = drawn(form).contains(line);
            assert_eq!(shown, category == ReportCategory::ChildSafety);
        }
        assert!(!drawn(ReportForm::new(target())).contains(line));
    }

    /// The note says what the server copies; the test of the same name in
    /// the server (`tests/it/report.rs`) checks the copy itself.
    #[test]
    fn note_matches_what_is_copied() {
        assert_eq!(note_key(&target()), "report-context-note");
        let player = ReportTarget {
            msg: None,
            ..target()
        };
        assert_eq!(note_key(&player), "mod-note-player");
        let html = drawn(ReportForm::new(player));
        assert!(html.contains("Moderators see the latest messages of the room."));
    }

    /// Opening the dialog again makes a new form: nothing is left of the
    /// last one.
    #[test]
    fn a_new_form_starts_clean() {
        let mut form = ready(target());
        form.set_details("rude");
        form.also_mute = false;
        let form = ReportForm::new(form.target);
        assert_eq!(form.category, None);
        assert_eq!(form.details(), "");
        assert!(form.also_mute);
        assert!(!drawn(form).contains("rude"));
    }

    #[test]
    fn the_dialog_follows_the_keyboard_but_not_the_zoom() {
        assert_eq!(seen_area(0.0, 460.4, 1.0), "top:0px;height:460px");
        assert_eq!(seen_area(120.0, 460.0, 1.0), "top:120px;height:460px");
        assert_eq!(seen_area(120.0, 230.0, 2.0), "");
    }

    #[test]
    fn report_details_capped_at_300() {
        let mut form = ready(target());
        // Multi-byte characters count as one each, as on the server.
        let long = "é".repeat(MAX_REPORT_DETAILS_CHARS + 20);
        form.set_details(&long);
        assert_eq!(form.details().chars().count(), MAX_REPORT_DETAILS_CHARS);
        let Some(ClientMsg::Report { details, msg, .. }) = form.message() else {
            panic!("a report");
        };
        let details = details.expect("details");
        assert_eq!(details.chars().count(), MAX_REPORT_DETAILS_CHARS);
        assert!(
            ReportDetails::parse(&details).is_ok(),
            "the server takes it"
        );
        assert_eq!(msg, Some(MessageId(12)));
        // Blank details are no details.
        form.set_details("  \n ");
        let Some(ClientMsg::Report { details, .. }) = form.message() else {
            panic!("a report");
        };
        assert_eq!(details, None);
    }

    #[test]
    fn also_mute_default_on() {
        let mut form = ready(target());
        assert!(form.also_mute, "ticked when the dialog opens");
        assert!(matches!(
            form.message(),
            Some(ClientMsg::Report {
                also_mute: true,
                ..
            })
        ));
        form.also_mute = false;
        assert!(matches!(
            form.message(),
            Some(ClientMsg::Report {
                also_mute: false,
                ..
            })
        ));
    }

    #[test]
    fn a_player_report_has_no_message() {
        let form = ready(ReportTarget {
            msg: None,
            ..target()
        });
        assert!(matches!(
            form.message(),
            Some(ClientMsg::Report { msg: None, .. })
        ));
    }

    #[test]
    fn a_report_covers_the_repo_link() {
        let mut form = ready(ReportTarget {
            msg: None,
            repo: Some("https://github.com/enzo-rs/tickets-rust".into()),
            ..target()
        });
        let details = |form: &ReportForm| match form.message() {
            Some(ClientMsg::Report { details, .. }) => details,
            _ => None,
        };
        // Nothing typed: the link alone.
        assert_eq!(
            details(&form).as_deref(),
            Some("https://github.com/enzo-rs/tickets-rust")
        );
        form.set_details("rude words in the README");
        assert_eq!(
            details(&form).as_deref(),
            Some("https://github.com/enzo-rs/tickets-rust rude words in the README")
        );
        // A full field is cut to fit, and the link stays whole.
        form.set_details(&"é".repeat(MAX_REPORT_DETAILS_CHARS));
        let full = details(&form).expect("details");
        assert_eq!(full.chars().count(), MAX_REPORT_DETAILS_CHARS);
        assert!(full.starts_with("https://github.com/enzo-rs/tickets-rust é"));
    }

    #[test]
    fn quote_age_in_minutes() {
        assert_eq!(minutes_ago(1_000, 1_059), None);
        assert_eq!(minutes_ago(1_000, 1_000 + 120), Some(2));
        // A clock behind the server's says nothing rather than panicking.
        assert_eq!(minutes_ago(1_000, 10), None);
    }
}
