//! The form for a new name, after a moderator reset the old one (M9 Task
//! 15): the moderator's message, the name field, "Save name" and "Later",
//! which goes on under the neutral name. It opens at the next load of the
//! page for as long as no new name is saved.
//!
//! What the form accepts only helps the player: the server checks the name
//! again (`POST /me/name`).

use leptos::html;
use leptos::prelude::*;
use leptos::task::spawn_local;
use web_sys::SubmitEvent;

use lambdaria_shared::account::{DisplayName, NameError};

use crate::api::{self, Me, NAME_LIMITS, ProfileRefusal, api_base, name_error_key};
use crate::i18n::{Lang, t, t_text, t_with};
use crate::net::SERVER_URL;
use crate::ui::parts::{Button, Field, Panel};
use crate::ui::report::keep_in_view;
use crate::ui::{Banner, Logo};

/// The field that stays in sight over a phone's keyboard.
const FIELD: &str = ".entry input";

/// What is in the form. The page keeps it, not the view, so a screen that is
/// built again has the text still.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RenameForm {
    name: String,
    /// Why the last save failed, until the text changes or is sent again.
    refusal: Option<ProfileRefusal>,
    sending: bool,
}

impl RenameForm {
    /// The player typed. Nothing changes while a name is on its way: the
    /// answer is about the text in the field.
    pub fn typed(&mut self, text: String) {
        if !self.sending {
            self.name = text;
            self.refusal = None;
        }
    }

    /// The rule the name breaks. An empty field breaks none yet.
    // Book ch. 6 and 9 (`Option` and `Result`): `err()` keeps only the
    // error of a `Result`, as an `Option`.
    pub fn problem(&self) -> Option<NameError> {
        match self.refusal {
            Some(ProfileRefusal::Name(error)) => Some(error),
            _ if self.name.is_empty() => None,
            _ => DisplayName::parse(&self.name).err(),
        }
    }

    /// Whether "Save name" can be pressed.
    pub fn can_save(&self) -> bool {
        !self.sending && !self.name.is_empty() && self.problem().is_none()
    }

    /// Starts a save. Returns the name to send, or `None` when there is
    /// nothing to send now.
    pub fn start(&mut self) -> Option<String> {
        if !self.can_save() {
            return None;
        }
        self.sending = true;
        self.refusal = None;
        Some(self.name.clone())
    }

    /// The server did not save it. The text stays.
    pub fn refused(&mut self, why: ProfileRefusal) {
        self.sending = false;
        self.refusal = Some(why);
    }

    /// The form opens again. It only opens for an account that is not banned,
    /// so a ban that refused the last save is over.
    pub fn opened(&mut self) {
        if self.refusal == Some(ProfileRefusal::Banned) {
            self.refusal = None;
        }
    }

    /// The text beside the buttons: any refusal but the name's, which is
    /// said under the field.
    pub fn banner(&self) -> Option<&'static str> {
        match self.refusal {
            Some(ProfileRefusal::Name(_)) | None => None,
            Some(other) => Some(other.key()),
        }
    }
}

/// The form for `me`. `on_play` goes on, with the account as the server saved
/// it or, after "Later", as it is; `on_signed_out` when the session has
/// ended, and `on_banned` when the account was banned meanwhile.
#[component]
pub fn Rename(
    lang: RwSignal<Lang>,
    me: Me,
    form: RwSignal<RenameForm>,
    on_play: Callback<Me>,
    on_signed_out: Callback<()>,
    on_banned: Callback<()>,
) -> impl IntoView {
    form.update(RenameForm::opened);
    // The keyboard starts in the field. Without a tap, no phone opens its own
    // over the message.
    let input = NodeRef::<html::Input>::new();
    input.on_load(|el| {
        let _ = el.focus();
    });
    let area = keep_in_view(FIELD);
    view! {
        <div class="entry" role="dialog" aria-labelledby="entry-title"
            aria-describedby="rename-why" style=move || area.get()>
            <RenamePanel lang=lang me=me form=form input=input on_play=on_play
                on_signed_out=on_signed_out on_banned=on_banned />
        </div>
    }
}

/// The panel itself, without what needs a browser, so tests can draw it.
#[component]
fn RenamePanel(
    lang: RwSignal<Lang>,
    me: Me,
    form: RwSignal<RenameForm>,
    input: NodeRef<html::Input>,
    on_play: Callback<Me>,
    on_signed_out: Callback<()>,
    on_banned: Callback<()>,
) -> impl IntoView {
    let text = move |key: &'static str| move || t(lang.get(), key);
    let now = me.name.clone().unwrap_or_else(|| me.login.clone());
    let message = me.name_reset.clone().unwrap_or_default();
    let message = message.trim().to_string();

    // Memos: a text that did not change is not announced at each letter.
    let error = Memo::new(move |_| {
        let error = form.with(RenameForm::problem)?;
        Some(t_with(lang.get(), name_error_key(error), &NAME_LIMITS))
    });
    let banner = Memo::new(move |_| form.with(RenameForm::banner));

    let base = api_base(SERVER_URL);
    let submit = move |ev: SubmitEvent| {
        ev.prevent_default();
        let Some(name) = form.try_update(RenameForm::start).flatten() else {
            return;
        };
        let body = api::name_body(&name);
        let base = base.clone();
        spawn_local(async move {
            match api::save_name(&base, &body).await {
                Ok(me) => {
                    form.set(RenameForm::default());
                    on_play.run(me);
                }
                Err(ProfileRefusal::SignedOut) => {
                    // The next account here starts with an empty one.
                    form.set(RenameForm::default());
                    on_signed_out.run(());
                }
                Err(why) => {
                    form.update(|form| form.refused(why));
                    if why == ProfileRefusal::Banned {
                        on_banned.run(());
                    }
                }
            }
        });
    };
    let later = Callback::new(move |()| {
        form.set(RenameForm::default());
        on_play.run(me.clone());
    });

    view! {
        <form class="ui-panel entry-card entry-first" on:submit=submit novalidate>
            // As on the first sign-in: the fields scroll on a short
            // phone, and the buttons stay below them.
            <div class="ui-scroll entry-fields">
                <div class="rename-title">
                    <Logo />
                    <h1 id="entry-title" class="ui-title">{text("rename-title")}</h1>
                </div>
                <div id="rename-why" class="rename-why">
                    <p class="entry-lead">
                        {move || t_text(lang.get(), "rename-lead", &[("name", &now)])}
                    </p>
                    {(!message.is_empty()).then(|| view! {
                        <p class="sanc-label">{text("sanction-message")}</p>
                        <div class="sanc-said sanc-card"><Panel><p>{message}</p></Panel></div>
                    })}
                </div>
                <Field
                    label=Signal::derive(text("first-name"))
                    value=Signal::derive(move || form.with(|form| form.name.clone()))
                    on_input=Callback::new(move |name| form.update(|form| form.typed(name)))
                    error=error
                    input_ref=input
                />
            </div>
            <div class="entry-start">
                {move || {
                    banner.get().map(|key| view! { <Banner lang=lang key=key info=false /> })
                }}
                <div class="rename-acts">
                    <Button
                        label=Signal::derive(text("rename-later"))
                        disabled=Signal::derive(move || form.with(|form| form.sending))
                        on_press=later
                    />
                    // Not the `Button` part, whose type is "button": Enter
                    // in the field sends the form through this one.
                    <button type="submit" class="ui-btn ui-main"
                        disabled=move || !form.with(RenameForm::can_save)>
                        {text("rename-save")}
                    </button>
                </div>
            </div>
        </form>
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::css;

    fn typed(name: &str) -> RenameForm {
        let mut form = RenameForm::default();
        form.typed(name.to_string());
        form
    }

    #[test]
    fn a_name_is_checked_as_it_is_typed() {
        let empty = RenameForm::default();
        assert_eq!((empty.problem(), empty.can_save()), (None, false));
        assert!(typed("Ana Clara").can_save());
        for (name, error) in [
            ("a", NameError::TooShort),
            ("abcdefghijklmnopq", NameError::TooLong),
            ("Ana  Clara", NameError::DoubleSpace),
            ("hi!", NameError::InvalidChar),
            ("   ", NameError::TooShort),
        ] {
            let form = typed(name);
            assert_eq!(form.problem(), Some(error), "{name:?}");
            assert!(!form.can_save(), "{name:?}");
        }
    }

    #[test]
    fn a_failed_save_keeps_the_text_and_can_be_tried_again() {
        for why in [
            ProfileRefusal::Network,
            ProfileRefusal::Unexpected,
            ProfileRefusal::Age,
            ProfileRefusal::Banned,
        ] {
            let mut form = typed("Ana");
            assert_eq!(form.start().as_deref(), Some("Ana"));
            form.refused(why);
            assert_eq!(form.name, "Ana");
            assert_eq!(form.banner(), Some(why.key()));
            assert_eq!(form.problem(), None, "the name is not to blame");
            assert_eq!(form.start().as_deref(), Some("Ana"));
            assert_eq!(form.banner(), None, "gone while it is sent again");
        }
    }

    #[test]
    fn a_ban_that_ended_is_not_said_when_the_form_opens_again() {
        let mut form = typed("Ana");
        form.start();
        form.refused(ProfileRefusal::Banned);
        form.opened();
        assert_eq!(form.banner(), None);
        assert_eq!(form.start().as_deref(), Some("Ana"), "the text stays");
        // Any other refusal is still true.
        form.refused(ProfileRefusal::Network);
        form.opened();
        assert_eq!(form.banner(), Some(ProfileRefusal::Network.key()));
    }

    #[test]
    fn a_refused_name_is_not_sent_again() {
        let mut form = typed("Ana");
        form.start();
        form.refused(ProfileRefusal::Name(NameError::Filtered));
        assert_eq!(form.name, "Ana");
        assert_eq!(form.problem(), Some(NameError::Filtered));
        assert_eq!(form.banner(), None, "it is said under the field");
        assert_eq!(form.start(), None);
        form.typed("Ana B".to_string());
        assert_eq!(form.start().as_deref(), Some("Ana B"));
    }

    #[test]
    fn a_name_on_its_way_is_sent_once_and_does_not_change() {
        let mut form = typed("Ana");
        assert!(form.start().is_some());
        assert_eq!(form.start(), None);
        form.typed("Bia".to_string());
        assert_eq!(form.name, "Ana");
    }

    fn html(lang: Lang, message: &str, form: RenameForm) -> String {
        let owner = Owner::new();
        owner.set();
        let body = serde_json::json!({
            "login": "lia-dev", "name": "Panda 42", "needs_profile": false,
            "name_reset": message,
        });
        let me: Me = serde_json::from_value(body).unwrap();
        view! {
            <RenamePanel lang=RwSignal::new(lang) me=me form=RwSignal::new(form)
                input=NodeRef::new() on_play=Callback::new(|_: Me| ())
                on_signed_out=Callback::new(|()| ()) on_banned=Callback::new(|()| ()) />
        }
        .to_html()
    }

    /// The opening tag of the submit button.
    fn save_tag(html: &str) -> &str {
        let from = html.find("type=\"submit\"").expect("a submit button");
        &html[from..from + html[from..].find('>').unwrap()]
    }

    #[test]
    fn the_form_has_the_message_and_both_ways_on() {
        for (lang, texts) in [
            (
                Lang::Pt,
                [
                    "Escolha um novo nome",
                    "A moderação trocou seu nome. Por enquanto você é Panda 42.",
                    "Salvar nome",
                    "Depois",
                ],
            ),
            (
                Lang::En,
                [
                    "Choose a new name",
                    "Moderation reset your name. For now you are Panda 42.",
                    "Save name",
                    "Later",
                ],
            ),
        ] {
            let html = html(lang, "Use <b>outro</b>.", RenameForm::default());
            for text in texts {
                assert!(html.contains(text), "{text}: {html}");
            }
            // Text, never HTML.
            assert!(!html.contains("<b>outro"), "{html}");
            assert!(html.contains("outro"), "{html}");
            assert!(save_tag(&html).contains("disabled"), "nothing to save yet");
            // It would count an emoji as two.
            assert!(!html.contains("maxlength"), "{html}");
        }
        let html = html(Lang::En, " ", RenameForm::default());
        assert!(!html.contains("sanc-said"), "no empty box: {html}");
    }

    #[test]
    fn each_refusal_is_said_once_in_its_place() {
        let shown = |why| {
            let mut form = typed("Ana");
            form.start();
            form.refused(why);
            html(Lang::En, "Pick another.", form)
        };
        for why in [
            ProfileRefusal::Network,
            ProfileRefusal::Unexpected,
            ProfileRefusal::Age,
            ProfileRefusal::Banned,
        ] {
            let html = shown(why);
            assert_eq!(html.matches("role=\"alert\"").count(), 1, "{why:?}: {html}");
            assert!(!html.contains("aria-invalid=\"true\""), "{why:?}: {html}");
            assert!(!save_tag(&html).contains("disabled"), "{why:?}");
        }
        let html = shown(ProfileRefusal::Name(NameError::Filtered));
        assert!(!html.contains("role=\"alert\""), "{html}");
        assert!(html.contains("aria-invalid=\"true\""), "{html}");
        assert!(save_tag(&html).contains("disabled"), "{html}");
    }

    /// "Start" fills the foot of the first sign-in; here two buttons share it.
    #[test]
    fn the_two_buttons_share_the_foot() {
        let rules = css::rules(&css::read("styles/entry.css"));
        let columns = css::value(&rules, "", ".rename-acts", "grid-template-columns");
        assert_eq!(columns, Some("1fr 1fr"));
    }
}
