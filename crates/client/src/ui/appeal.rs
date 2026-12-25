//! The appeal of a mute or a ban (M9 Task 14): the form, in the place of the
//! sanction's facts, and how the appeal stands. The rules are in `appeal.rs`
//! and the two screens in `ui/sanction.rs`.

use leptos::prelude::*;
use leptos::task::spawn_local;
use wasm_bindgen::JsCast;
use web_sys::HtmlElement;

use crate::api::{self, api_base};
use crate::appeal::{Appeals, Status, counter, error_text};
use crate::chat_wait::LocalTime;
use crate::i18n::{Lang, t};
use crate::net::SERVER_URL;
use crate::ui::chat::{local_time, unix_now};
use crate::ui::icon::{Glyph, Icon};
use crate::ui::parts::{Button, ButtonKind, Panel, TitleBar};

const FIELD_ID: &str = "appeal-field";
/// The text field, for the part of the page over an on-screen keyboard.
pub const FIELD: &str = "#appeal-field";
const LEAD_ID: &str = "appeal-lead";
const ERROR_ID: &str = "appeal-error";
const OPEN_ID: &str = "appeal-open";
const STATUS_ID: &str = "appeal-status";

/// The player's appeals. The app keeps them: a text outlives the window it
/// was written in.
#[derive(Clone, Copy)]
pub struct AppealState {
    pub appeals: RwSignal<Appeals>,
}

impl AppealState {
    pub fn new() -> AppealState {
        AppealState {
            appeals: RwSignal::new(Appeals::default()),
        }
    }

    /// Whether the form of `sanction` is on the screen.
    pub fn writing(self, sanction: i64) -> bool {
        self.appeals.with(|appeals| appeals.is_open(sanction))
    }

    /// Whether the appeal of `sanction` ended it.
    pub fn lifted(self, sanction: i64) -> bool {
        self.appeals.with(|appeals| appeals.is_lifted(sanction))
    }

    /// Closes the form, if it can close. Says whether no form is open now.
    pub fn close(self) -> bool {
        self.appeals.try_update(Appeals::close).unwrap_or(true)
    }

    /// Sends what is written. `on_news` reads `/me` again, and belongs to the
    /// app: the answer may come after the window is gone.
    fn send(self, on_news: Callback<()>) {
        // Book ch. 6 (`Option`): no request when the text is not good yet.
        // The field then takes the focus, and a screen reader reads why.
        let Some((n, request)) = self.appeals.try_update(Appeals::send).flatten() else {
            focus_first(&[FIELD]);
            return;
        };
        spawn_local(async move {
            let answer = api::send_appeal(&api_base(SERVER_URL), &request).await;
            let look = self.appeals.try_update(|appeals| appeals.came(n, answer));
            if look == Some(true) {
                on_news.run(());
            }
        });
    }
}

/// Puts the focus on the first of `places` that is on the page.
fn focus_first(places: &[&str]) {
    let found = places
        .iter()
        .find_map(|place| document().query_selector(place).ok().flatten());
    if let Some(el) = found.and_then(|el| el.dyn_into::<HtmlElement>().ok()) {
        let _ = el.focus();
    }
}

/// Moves the focus as the form comes and goes, since each swap takes the
/// focused button away: to the field, and back to what is there now, the
/// status of the appeal or the button. `rest` is the last resort.
pub fn follow_form(writing: Memo<bool>, rest: &'static str) {
    // Book ch. 13 (closures): what the closure returns is lent back to it on
    // the next run, so it knows a swap from the first drawing.
    Effect::new(move |before: Option<bool>| {
        let now = writing.get();
        if before.is_some_and(|before| before != now) {
            // On the next frame, when the new view is on the page.
            request_animation_frame(move || {
                if now {
                    focus_first(&[FIELD]);
                } else {
                    focus_first(&["#appeal-status", "#appeal-open", rest]);
                }
            });
        }
        now
    });
}

/// "Appeal", while the sanction has none.
#[component]
pub fn AppealButton(
    lang: RwSignal<Lang>,
    state: AppealState,
    /// The sanction on the screen, once known.
    #[prop(into)]
    sanction: Signal<Option<i64>>,
) -> impl IntoView {
    move || {
        let id = sanction.get()?;
        let free = state.appeals.with(|appeals| appeals.status(id).is_none());
        free.then(|| {
            view! {
                <Button label=Signal::derive(move || t(lang.get(), "sanction-appeal"))
                    kind=ButtonKind::Main
                    on_press=Callback::new(move |()| state.appeals.update(|a| a.open(id)))
                    attr:id=OPEN_ID />
            }
        })
    }
}

/// How the appeal of the sanction stands, once there is one.
#[component]
pub fn AppealCard(
    lang: RwSignal<Lang>,
    state: AppealState,
    #[prop(into)] sanction: Signal<Option<i64>>,
) -> impl IntoView {
    let status = Memo::new(move |_| {
        let id = sanction.get()?;
        state.appeals.with(|appeals| appeals.status(id))
    });
    let shown = Memo::new(move |_| status.with(Option::is_some));
    let line = move || {
        let status = status.get()?;
        Some(status_line(lang.get(), status, unix_now(), local_time))
    };
    // The region is on the page before the text, so an answer that comes
    // while the player looks is read aloud. The card takes the focus as the
    // form goes, so it stays the same one while its words change.
    view! {
        <div role="status">
            {move || shown.get().then(|| view! {
                <div class="sanc-card appeal-card" id=STATUS_ID tabindex="-1">
                    <Panel>{line}</Panel>
                </div>
            })}
        </div>
    }
}

fn status_line(lang: Lang, status: Status, now: u64, clock: impl Fn(u64) -> LocalTime) -> AnyView {
    // The icon goes with the words, which say it all.
    let icon = match status {
        Status::Sent(_) | Status::SentNow => Icon::Hourglass,
        Status::Already | Status::Kept => Icon::Info,
        Status::Lifted => Icon::Check,
    };
    let text = status.text(lang, now, clock);
    view! {
        <p><Glyph icon=icon /><span>{text}</span></p>
    }
    .into_any()
}

/// The form, in the place of the facts.
#[component]
pub fn AppealForm(
    lang: RwSignal<Lang>,
    state: AppealState,
    /// The id of the title, which names the dialog around it.
    title_id: &'static str,
    /// The appeal is there, or the server knows something new.
    on_news: Callback<()>,
    on_close: Callback<()>,
) -> impl IntoView {
    let appeals = state.appeals;
    let label = move |key: &'static str| Signal::derive(move || t(lang.get(), key));
    // Memos, so a letter typed redraws only what it changes.
    let sending = Memo::new(move |_| appeals.with(Appeals::is_sending));
    let error = Memo::new(move |_| appeals.with(Appeals::error));
    let over = Memo::new(move |_| appeals.with(Appeals::is_over));
    let count = Memo::new(move |_| appeals.with(Appeals::count));
    let too_long = Memo::new(move |_| appeals.with(Appeals::is_too_long));
    let invalid = move || {
        let unfit = matches!(
            error.get(),
            Some("appeal-error-empty" | "appeal-error-long")
        );
        (too_long.get() || unfit).then_some("true")
    };
    let why = move || {
        error.get().map(|key| {
            view! { <Glyph icon=Icon::Warn /><span>{error_text(lang.get(), key)}</span> }
        })
    };
    view! {
        <TitleBar title=label("appeal-title") icon=Icon::Doc id=title_id
            close_label=label("dialog-close") on_close=on_close />
        <div class="ui-scroll sanc-body">
            <p class="appeal-lead" id=LEAD_ID>{label("appeal-lead")}</p>
            <label class="ui-label mod-field" for=FIELD_ID>{label("appeal-hint")}</label>
            <div class="ui-input report-text">
                // No `maxlength`: the browser counts an emoji as two and cuts
                // what is pasted without a word. The counter says it instead.
                <textarea id=FIELD_ID rows="5"
                    aria-describedby=format!("{LEAD_ID} {ERROR_ID}")
                    aria-invalid=invalid
                    readonly=move || sending.get()
                    prop:value=move || appeals.with(|a| a.text().to_string())
                    on:input=move |e| {
                        let text = event_target_value(&e);
                        appeals.update(|a| a.write(text));
                    }>
                </textarea>
            </div>
            <div class="mod-under">
                <span></span>
                <span class="mod-count" class:bad=move || too_long.get()>
                    {move || counter(count.get())}
                </span>
            </div>
            // Always on the page, so a screen reader notices the text.
            <p class="sanc-went bad" role="alert" id=ERROR_ID>{why}</p>
        </div>
        <div class="sanc-foot">
            <Button label=label("dialog-cancel") disabled=sending
                on_press=Callback::new(move |()| {
                    state.close();
                }) />
            <Button label=label("appeal-send") kind=ButtonKind::Main busy=sending off=over
                on_press=Callback::new(move |()| state.send(on_news)) />
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::appeal::tests::{told, written};
    use crate::chat_wait::tests::clock_from;
    use crate::moderation::ModError;

    /// How a button that is off looks to a screen reader and to the styles.
    const OFF: &str = "aria-disabled=\"true\"";

    fn state_of(appeals: Appeals) -> AppealState {
        AppealState {
            appeals: RwSignal::new(appeals),
        }
    }

    fn form(state: AppealState) -> String {
        let nothing = Callback::new(|()| ());
        view! {
            <AppealForm lang=RwSignal::new(Lang::En) state=state title_id="appeal-title"
                on_news=nothing on_close=nothing />
        }
        .to_html()
    }

    #[test]
    fn the_form_says_the_limit_and_why_it_failed() {
        let owner = Owner::new();
        owner.set();
        let mut appeals = written();
        let (n, _) = appeals.send().unwrap();
        appeals.came(n, Err(ModError::Offline));
        let html = form(state_of(appeals));
        assert!(html.contains("You can appeal once."), "{html}");
        assert!(html.contains("11/500"), "{html}");
        assert!(html.contains("No connection."), "{html}");
        // The browser would count in another way than the server.
        assert!(!html.contains("maxlength"), "{html}");
        assert!(!html.contains("aria-invalid"), "{html}");
        let mut appeals = written();
        appeals.write("a".repeat(501));
        let html = form(state_of(appeals));
        assert!(html.contains("501/500"), "{html}");
        assert!(html.contains("aria-invalid"), "{html}");
    }

    #[test]
    fn a_form_whose_sanction_ended_says_so() {
        let owner = Owner::new();
        owner.set();
        let state = state_of(written());
        let html = form(state);
        assert!(!html.contains("already over"), "{html}");
        assert!(!html.contains(OFF), "{html}");
        state.appeals.update(|a| {
            a.ended(3);
        });
        let html = form(state);
        assert!(html.contains("This sanction is already over."), "{html}");
        assert!(html.contains("11/500"), "the text is still there: {html}");
        assert!(html.contains(OFF), "nothing to send: {html}");
        assert!(!html.contains("readonly"), "{html}");
    }

    #[test]
    fn the_button_goes_once_there_is_an_appeal() {
        let owner = Owner::new();
        owner.set();
        let state = state_of(Appeals::default());
        let html = |sanction: Option<i64>| {
            view! {
                <AppealButton lang=RwSignal::new(Lang::Pt) state=state
                    sanction=Signal::derive(move || sanction) />
            }
            .to_html()
        };
        assert!(html(Some(3)).contains("appeal-open"));
        assert!(!html(None).contains("appeal-open"), "no ban known yet");
        state
            .appeals
            .update(|a| a.signed_in("lia", vec![told(3, None)]));
        assert!(!html(Some(3)).contains("appeal-open"));
        assert!(html(Some(4)).contains("appeal-open"));
    }

    #[test]
    fn a_status_has_an_icon_and_words() {
        let line = |status| status_line(Lang::En, status, 0, clock_from((2026, 12, 20))).to_html();
        for status in [
            Status::Sent(0),
            Status::SentNow,
            Status::Already,
            Status::Kept,
            Status::Lifted,
        ] {
            assert!(line(status).contains("<svg"), "{status:?}");
        }
        assert!(line(Status::Kept).contains("the decision stands"));
    }
}
