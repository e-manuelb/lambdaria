//! The report of a question (M9 Task 24): the button under the question's
//! result, the thanks in its place, and the dialog. What each one shows is
//! decided in `question_report.rs`; the window is the one of the other
//! reports (`ui/report.rs`), with one column of options.

use std::time::Duration;

use lambdaria_shared::moderation::QuestionCategory;
use lambdaria_shared::protocol::ClientMsg;
use leptos::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::HtmlElement;

use crate::i18n::{Lang, t};
use crate::question_report::{Form, QuestionNotes, Seen, Spot, Target, category_key, spot, target};
use crate::safety::REPORT_TIMEOUT_MS;
use crate::ui::chat::page_now_ms;
use crate::ui::icon::{Glyph, Icon, svg};
use crate::ui::ide::html;
use crate::ui::parts::{Button, ButtonKind, Panel, TitleBar};
use crate::ui::report::{ReportOption, ReportShell, ReportText};

const TITLE_ID: &str = "question-title";
/// The line that says a category is still missing.
const NEEDS_ID: &str = "question-needs";
const TEXT_ID: &str = "question-field";
/// Finds that field, by its id.
const TEXT_FIELD: &str = "#question-field";
const COUNT_ID: &str = "question-count";

/// What the screens that ask questions need for their reports. It only holds
/// handles, so each screen gets its own copy.
#[derive(Clone, Copy)]
pub struct QuestionDesk {
    pub notes: RwSignal<QuestionNotes>,
    /// The questions already reported, apart, so a key typed in the dialog
    /// does not redraw the screen behind it.
    sent: Memo<Vec<Target>>,
    guest: Memo<bool>,
    /// Sends a message to the server, and says whether it left.
    send: Callback<ClientMsg, bool>,
}

impl QuestionDesk {
    pub fn new(
        notes: RwSignal<QuestionNotes>,
        guest: Memo<bool>,
        send: Callback<ClientMsg, bool>,
    ) -> QuestionDesk {
        QuestionDesk {
            notes,
            sent: Memo::new(move |_| notes.with(|notes| notes.sent().to_vec())),
            guest,
            send,
        }
    }

    /// What goes under the result of the question on the screen.
    pub fn spot(self, seen: Seen) -> Spot {
        let target = target(seen, self.guest.get());
        self.sent.with(|sent| spot(target.as_ref(), sent))
    }

    /// The button was pressed: the dialog about the question on the screen.
    pub fn open(self, seen: Seen) {
        if let Some(target) = target(seen, self.guest.get_untracked()) {
            self.notes.update(|notes| notes.open(target));
        }
    }

    pub fn is_open(self) -> bool {
        self.notes.with_untracked(QuestionNotes::is_open)
    }

    pub fn close(self) {
        self.notes.update(QuestionNotes::close);
    }

    fn send(self) {
        let Some(Some([note, ping])) = self.notes.try_update(|notes| notes.send(page_now_ms()))
        else {
            return;
        };
        if !self.send.run(note) {
            // A moment later, so that a second try takes the first one's
            // words off the page before it writes the same ones: a screen
            // reader only reads out a change.
            set_timeout(
                move || self.notes.update(QuestionNotes::not_sent),
                Duration::from_millis(50),
            );
            return;
        }
        // Should only the ping be lost, the time below ends the wait.
        self.send.run(ping);
        set_timeout(
            move || self.notes.update(|notes| notes.on_time(page_now_ms())),
            Duration::from_millis(REPORT_TIMEOUT_MS as u64 + 50),
        );
    }
}

/// Writes the button, or the thanks in its place. `data-question` is where
/// the focus goes when the dialog closes.
pub fn spot_html(out: &mut String, l: Lang, spot: Spot) {
    match spot {
        Spot::Nothing => {}
        Spot::Button => {
            out.push_str(
                "<div class=\"question-spot\"><button class=\"ui-btn\" type=\"button\" \
                 data-act=\"question\" data-question aria-haspopup=\"dialog\">",
            );
            out.push_str(&svg(Icon::Flag));
            html::span(out, "", &t(l, "question-report"));
            out.push_str("</button></div>");
        }
        Spot::Sent => {
            out.push_str(
                "<p class=\"question-spot question-thanks\" role=\"status\" tabindex=\"-1\" \
                 data-question>",
            );
            out.push_str(&svg(Icon::Check));
            html::span(out, "", &t(l, "question-sent"));
            out.push_str("</p>");
        }
    }
}

/// The dialog, over the lesson or the fight, while the notes have a form.
#[component]
pub fn QuestionDialog(lang: RwSignal<Lang>, desk: QuestionDesk) -> impl IntoView {
    on_cleanup(|| {
        // On the next frame the screen behind already has the thanks.
        request_animation_frame(focus_back);
    });
    view! {
        <div class="question-over">
            <ReportShell title=TITLE_ID field=TEXT_FIELD narrow=true
                on_veil=Callback::new(move |()| desk.close())>
                <QuestionPanel lang=lang desk=desk />
            </ReportShell>
        </div>
    }
}

/// Gives the focus back to the button, or to the thanks. If the screen went
/// on to another question meanwhile, to the first button of its window.
fn focus_back() {
    let page = document();
    let found = ["[data-question]", "[role='dialog'] button"]
        .into_iter()
        .find_map(|place| page.query_selector(place).ok().flatten());
    if let Some(el) = found.and_then(|el| el.dyn_into::<HtmlElement>().ok()) {
        let _ = el.focus();
    }
}

/// The panel of the dialog.
#[component]
fn QuestionPanel(lang: RwSignal<Lang>, desk: QuestionDesk) -> impl IntoView {
    let notes = desk.notes;
    // Memos, so a key typed in the text redraws only the text.
    // Book ch. 13 (closures): each reads one thing of the form, if it is
    // still there.
    let picked = Memo::new(move |_| notes.with(|n| n.form().and_then(|form| form.category)));
    let sending = Memo::new(move |_| notes.with(|n| n.form().is_some_and(Form::sending)));
    let can_send = Memo::new(move |_| notes.with(|n| n.form().is_some_and(Form::can_send)));
    let trouble = Memo::new(move |_| notes.with(|n| n.form().and_then(|form| form.trouble)));
    let missing = Signal::derive(move || picked.get().is_none());
    let close = Callback::new(move |()| desk.close());
    let options = QuestionCategory::ALL.map(|category| {
        view! {
            <ReportOption name="question-category" value=category.id()
                text=Signal::derive(move || t(lang.get(), category_key(category)))
                picked=Signal::derive(move || picked.get() == Some(category))
                on_pick=Callback::new(move |()| {
                    notes.update(|n| n.edit(|form| form.category = Some(category)));
                }) />
        }
    });
    view! {
        <Panel>
            <TitleBar title=Signal::derive(move || t(lang.get(), "question-report-title"))
                icon=Icon::Flag id=TITLE_ID
                close_label=Signal::derive(move || t(lang.get(), "dialog-close"))
                on_close=close />
            <div class="ui-scroll report-body">
                <fieldset class="report-options" aria-labelledby=TITLE_ID
                    aria-describedby=NEEDS_ID disabled=move || sending.get()>
                    <div class="report-grid">{options}</div>
                </fieldset>
                <label class="ui-label report-label" for=TEXT_ID>
                    {move || t(lang.get(), "question-details")}
                </label>
                <ReportText id=TEXT_ID counter=COUNT_ID readonly=sending
                    value=Signal::derive(move || {
                        notes.with(|n| n.form().map(|form| form.text().to_string()))
                            .unwrap_or_default()
                    })
                    on_input=Callback::new(move |text: String| {
                        notes.update(|n| n.edit(|form| form.set_text(&text)));
                    }) />
                <p class="report-small question-count" id=COUNT_ID>
                    {move || notes.with(|n| n.form().map(Form::counter))}
                </p>
            </div>
            // Always on the page: a screen reader announces a change inside
            // a status, not a status that has just appeared.
            <div class="report-urgent" role="status">
                {move || trouble.get().map(|trouble| view! {
                    <Panel>
                        <Glyph icon=Icon::Warn />
                        <span>{move || trouble.text(lang.get())}</span>
                    </Panel>
                })}
            </div>
            // Beside the button it is about: a phone shows it without a scroll.
            <p class="report-small" id=NEEDS_ID hidden=move || !missing.get()>
                // Emptied too: a description is read out even from a
                // hidden line.
                {move || missing.get().then(|| t(lang.get(), "mod-report-needs-category"))}
            </p>
            <div class="report-foot">
                <Button label=Signal::derive(move || t(lang.get(), "dialog-cancel"))
                    on_press=close off=sending />
                <Button label=Signal::derive(move || t(lang.get(), "question-send"))
                    kind=ButtonKind::Main disabled=missing busy=sending
                    off=Signal::derive(move || !missing.get() && !can_send.get())
                    on_press=Callback::new(move |()| desk.send())
                    attr:aria-describedby=NEEDS_ID />
            </div>
        </Panel>
    }
}

#[cfg(test)]
mod tests {
    use lambdaria_shared::protocol::QuestionReportRefusal;

    use super::*;
    use crate::question_report::Trouble;
    use crate::question_report::tests::{a_target, answered, ready};

    /// The panel's HTML for `notes`, drawn on the host.
    fn drawn(notes: QuestionNotes) -> String {
        Owner::new().with(|| {
            let lang = RwSignal::new(Lang::En);
            let desk = QuestionDesk::new(
                RwSignal::new(notes),
                Memo::new(|_| false),
                Callback::new(|_| true),
            );
            view! { <QuestionPanel lang=lang desk=desk /> }.to_html()
        })
    }

    fn empty() -> QuestionNotes {
        let mut notes = QuestionNotes::default();
        notes.open(a_target());
        notes
    }

    /// The tag that has `mark` in it.
    fn tag<'a>(html: &'a str, mark: &str) -> &'a str {
        let at = html.find(mark).unwrap_or_else(|| panic!("no {mark}"));
        // `at` itself included: the mark may be the start of the tag.
        let start = html[..=at].rfind('<').expect("its start");
        let end = start + html[start..].find('>').expect("its end");
        &html[start..end]
    }

    #[test]
    fn the_button_and_the_thanks_have_words_and_an_icon() {
        let drawn = |spot| {
            let mut out = String::new();
            spot_html(&mut out, Lang::En, spot);
            out
        };
        assert_eq!(drawn(Spot::Nothing), "");
        let button = drawn(Spot::Button);
        assert!(button.contains("data-act=\"question\""), "{button}");
        assert!(button.contains("Report this question"), "{button}");
        assert!(button.contains("<svg"), "{button}");
        let sent = drawn(Spot::Sent);
        assert!(!sent.contains("<button"), "{sent}");
        assert!(sent.contains("role=\"status\""), "{sent}");
        assert!(sent.contains("Note sent. Thank you."), "{sent}");
        assert!(sent.contains("<svg"), "{sent}");
    }

    /// The desk reads the same question for the button and for the dialog.
    #[test]
    fn the_button_opens_the_dialog_of_its_question() {
        Owner::new().with(|| {
            let desk = QuestionDesk::new(
                RwSignal::new(QuestionNotes::default()),
                Memo::new(|_| false),
                Callback::new(|_| true),
            );
            let play = answered(false, false);
            assert_eq!(desk.spot(Seen::Lesson(&play)), Spot::Button);
            assert!(!desk.is_open());
            desk.open(Seen::Lesson(&play));
            assert!(desk.is_open());
            desk.close();
            assert!(!desk.is_open());
        });
    }

    #[test]
    fn nothing_is_chosen_when_the_dialog_opens() {
        let html = drawn(empty());
        assert_eq!(html.matches("type=\"radio\"").count(), 4);
        assert_eq!(html.matches("name=\"question-category\"").count(), 4);
        assert!(html.contains("Pick the problem to send."), "{html}");
        assert!(html.contains("0/300"), "{html}");
        let send = tag(&html, "ui-main");
        assert!(send.contains(" disabled"), "{send}");
        assert!(send.contains("aria-describedby=\"question-needs\""));
        let html = drawn(ready());
        assert!(!tag(&html, "ui-main").contains(" disabled"));
        assert!(!html.contains("Pick the problem to send."));
    }

    /// The options are one group with a name, and the text has its label and
    /// its counter.
    #[test]
    fn everything_in_the_dialog_has_a_name() {
        let html = drawn(empty());
        assert!(html.contains("id=\"question-title\""));
        assert!(tag(&html, "<fieldset").contains("aria-labelledby=\"question-title\""));
        assert!(html.contains("for=\"question-field\""));
        let text = tag(&html, "<textarea");
        assert!(text.contains("id=\"question-field\""), "{text}");
        assert!(
            text.contains("aria-describedby=\"question-count\""),
            "{text}"
        );
        assert!(html.contains("id=\"question-count\""));
    }

    #[test]
    fn sending_shows_and_locks_the_form() {
        let mut notes = ready();
        notes.send(0.0).expect("a report");
        let html = drawn(notes);
        assert!(tag(&html, "ui-main").contains("aria-busy=\"true\""));
        assert!(tag(&html, "<fieldset").contains(" disabled"));
        assert!(tag(&html, "<textarea").contains(" readonly"));
    }

    /// A refusal stands in words inside the status, and "Send note" only
    /// stays on when another try can end differently.
    #[test]
    fn a_refusal_shows_in_the_dialog() {
        for (reason, off) in [
            (QuestionReportRefusal::Failed, false),
            (QuestionReportRefusal::NotAnswered, true),
        ] {
            let mut notes = ready();
            notes.send(0.0).expect("a report");
            notes.on_refused(reason);
            let html = drawn(notes);
            let text = Trouble::Refused(reason).text(Lang::En);
            let status = html.find("role=\"status\"").expect("the status");
            assert!(html[status..].contains(&text), "{html}");
            let send = tag(&html, "ui-main");
            assert_eq!(send.contains("aria-disabled=\"true\""), off, "{send}");
        }
    }
}
