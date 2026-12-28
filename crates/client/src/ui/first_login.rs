//! The first-login card: the name in the game (suggested from the saved
//! name, else the GitHub login, and checked as it is typed), the language,
//! the track, the terms box and "Start". On a short phone the fields scroll;
//! "Start", and why the server refused, stay at the foot of the card.
//!
//! A new player also sees a look drawn by lot, which "Randomize" draws again
//! and "Customize" changes in the appearance editor, in this same card. The
//! account keeps a look for ever after its first profile, so who is asked
//! again (their track went away) has no such box: it is changed in the
//! profile, not here.
//!
//! The checks here only help the player: the server checks every rule
//! again when the profile is sent (`POST /me/profile`).

use leptos::html;
use leptos::prelude::*;
use leptos::task::spawn_local;
use wasm_bindgen::JsCast;
use web_sys::{HtmlElement, SubmitEvent};

use lambdaria_shared::account::{DisplayName, MAX_DISPLAY_NAME_CHARS, NameError, Track};

use crate::api::{self, Me, NAME_LIMITS, ProfileRefusal, api_base, name_error_key};
use crate::i18n::{Lang, t, t_text, t_with};
use crate::look_edit::LookEdit;
use crate::net::SERVER_URL;
use crate::ui::icon::{Glyph, Icon};
use crate::ui::look_editor::{DrawShot, LookEditor, Picture, RandomButton, Shot, on_page};
use crate::ui::parts::{Button, ButtonKind, CheckBox};
use crate::ui::{Banner, Choice, LangChoice, Logo};

/// The name the card starts with: the name the account already saved (a
/// player asked again, after their track went away), else the GitHub
/// login, cut to the longest name allowed.
pub fn suggested_name(saved: Option<&str>, login: &str) -> String {
    // Book ch. 6 (Option): `filter` drops a blank saved name, and
    // `unwrap_or` falls back to the login.
    let start = saved
        .filter(|name| !name.trim().is_empty())
        .unwrap_or(login);
    // Book ch. 8 (chars): `take` counts characters, not bytes, so a cut
    // never lands inside a character.
    start.chars().take(MAX_DISPLAY_NAME_CHARS).collect()
}

/// What the line under the name field says.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NameHint {
    /// The name is fine: the usual hint (who sees it, the length limit).
    Rules,
    /// The name breaks this rule.
    Broken(NameError),
}

impl NameHint {
    pub fn key(self) -> &'static str {
        match self {
            NameHint::Rules => "first-name-hint",
            NameHint::Broken(error) => name_error_key(error),
        }
    }
}

/// The hint for `name`, checked with the same rules as the server.
pub fn name_hint(name: &str) -> NameHint {
    match DisplayName::parse(name) {
        Ok(_) => NameHint::Rules,
        Err(error) => NameHint::Broken(error),
    }
}

/// The choices on the card, for deciding whether "Start" can be pressed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Choices {
    pub name_ok: bool,
    pub track: Option<Track>,
    pub terms: bool,
    /// The profile is on its way to the server.
    pub sending: bool,
    /// The editor is on the card, over the fields: Enter on one of its
    /// options is not "Start".
    pub editing: bool,
}

impl Choices {
    /// "Start" is enabled once the terms are accepted, the name passes the
    /// rules and a track is picked, and not while a send is in flight or the
    /// editor is open.
    pub fn can_start(self) -> bool {
        let ready = self.terms && self.name_ok && self.track.is_some();
        ready && !self.sending && !self.editing
    }
}

/// Whether the card asks `me` for a look. The server keeps the one an account
/// has, so a player asked again is not offered a choice that would be lost.
pub fn asks_look(me: &Me) -> bool {
    me.name.is_none()
}

/// The body of `POST /me/profile`, or `None` while "Start" cannot be pressed.
/// The look goes in it only if the card asked for one (`asks_look`).
fn profile_to_send(
    asks_look: bool,
    choices: Choices,
    name: &str,
    lang: Lang,
    look: &LookEdit,
) -> Option<String> {
    let track = choices.track.filter(|_| choices.can_start())?;
    let look = asks_look.then(|| look.draft());
    Some(api::profile_body(name, lang, track, look))
}

/// The look over the fields: its picture, "Customize" and "Randomize".
/// `button` finds "Customize" again when the editor closes. Both buttons are
/// off (`disabled`) while the profile is on its way: what they would change
/// has already been sent.
#[component]
fn LookBox(
    lang: RwSignal<Lang>,
    look: RwSignal<LookEdit>,
    draw: DrawShot,
    disabled: Signal<bool>,
    on_open: Callback<()>,
    button: NodeRef<html::Div>,
) -> impl IntoView {
    let shot = Signal::derive(move || Shot::front(look.with(LookEdit::draft)));
    view! {
        <div class="look-box">
            <div class="look-floor"><Picture draw=draw class="look-big" shot=shot /></div>
            <div class="look-box-acts" node_ref=button>
                <h2>{move || t(lang.get(), "look-section")}</h2>
                <Button label=Signal::derive(move || t(lang.get(), "look-customize"))
                    icon=Icon::Brush disabled=disabled on_press=on_open />
                <RandomButton lang=lang edit=look disabled=disabled />
            </div>
        </div>
    }
}

/// The first-login card for `me`. `on_saved` runs with the account once
/// the server has stored the profile; `on_signed_out` when the session has
/// ended meanwhile.
#[component]
pub fn FirstLogin(
    lang: RwSignal<Lang>,
    me: Me,
    /// The look being picked. The app's, as `editing` is: whether the card
    /// shows the editor instead of its fields. Esc closes it from there
    /// (`Over::esc`), wherever the focus is.
    look: RwSignal<LookEdit>,
    editing: RwSignal<bool>,
    draw: DrawShot,
    on_saved: Callback<Me>,
    on_signed_out: Callback<()>,
) -> impl IntoView {
    let login = me.login.clone();
    let asks_look = asks_look(&me);
    let (name, set_name) = signal(suggested_name(me.name.as_deref(), &me.login));
    let (track, set_track) = signal(None::<Track>);
    let (terms, set_terms) = signal(false);
    let (sending, set_sending) = signal(false);
    // The server's answer to the last send, until the player changes the
    // name (a name refusal) or sends again.
    let (refusal, set_refusal) = signal(None::<ProfileRefusal>);

    // Book ch. 13 (closures): these closures capture only signals, which
    // are `Copy`, so each one is `Copy` too and can be used in several
    // places of the view.
    // A name the server refused shows its reason; otherwise the live check.
    let hint = move || match refusal.get() {
        Some(ProfileRefusal::Name(error)) => NameHint::Broken(error),
        _ => name_hint(&name.get()),
    };
    // A name the server refused stays refused until it is changed.
    let choices = move || Choices {
        name_ok: hint() == NameHint::Rules,
        track: track.get(),
        terms: terms.get(),
        sending: sending.get(),
        editing: editing.get(),
    };
    let hint_text = move || {
        let key = hint().key();
        let lang = lang.get();
        match hint() {
            NameHint::Rules => t_with(lang, key, &[("max", MAX_DISPLAY_NAME_CHARS as i64)]),
            NameHint::Broken(_) => t_with(lang, key, &NAME_LIMITS),
        }
    };
    // Any refusal but the name's shows as a banner above "Start".
    let banner = move || match refusal.get() {
        Some(ProfileRefusal::Name(_)) | None => None,
        Some(other) => Some(view! { <Banner lang=lang key=other.key() info=false /> }),
    };

    let base = api_base(SERVER_URL);
    let submit = move |ev: SubmitEvent| {
        ev.prevent_default();
        let (name, lang) = (name.get_untracked(), lang.get_untracked());
        let body =
            look.with_untracked(|look| profile_to_send(asks_look, choices(), &name, lang, look));
        let Some(body) = body else {
            return;
        };
        let base = base.clone();
        set_sending.set(true);
        set_refusal.set(None);
        // Book ch. 17 (async): `spawn_local` runs the future on the page's
        // one thread; the form stays responsive while it waits.
        spawn_local(async move {
            match api::save_profile(&base, &body).await {
                Ok(me) => on_saved.run(me),
                Err(ProfileRefusal::SignedOut) => on_signed_out.run(()),
                Err(other) => {
                    set_refusal.set(Some(other));
                    set_sending.set(false);
                }
            }
        });
    };

    let track_button = move |choice: Track| {
        view! {
            <Choice
                label=Signal::derive(move || t(lang.get(), choice.key()))
                chosen=Signal::derive(move || track.get() == Some(choice))
                on_pick=Callback::new(move |()| set_track.set(Some(choice)))
            />
        }
    };

    // The focus goes into the editor as it opens, and back to "Customize".
    let customize = NodeRef::<html::Div>::new();
    let editor = NodeRef::<html::Div>::new();
    // Each opening puts another element in `editor`, which runs this again.
    on_page(move || {
        if let Some(editor) = editor.get() {
            let _ = editor.focus();
        }
    });
    let focus_customize = move || {
        let acts = customize.try_get_untracked().flatten();
        let button = acts.and_then(|acts| acts.query_selector("button").ok().flatten());
        if let Some(button) = button.and_then(|b| b.dyn_into::<HtmlElement>().ok()) {
            let _ = button.focus();
        }
    };
    // "Done" and Esc both only set `editing`, so the way back is here. The
    // button can take the focus only once its fields are shown again.
    on_page(move || {
        if editing.get() {
            on_cleanup(move || request_animation_frame(focus_customize));
        }
    });
    let done = Callback::new(move |()| editing.set(false));
    let open = Callback::new(move |()| editing.set(true));

    view! {
        <div class="entry" role="dialog" aria-modal="true"
            aria-labelledby=move || if editing.get() { "look-title" } else { "entry-title" }>
            <form class="ui-panel entry-card entry-first" class:entry-look=asks_look
                class:entry-editing=editing on:submit=submit novalidate>
                <Show when=move || editing.get()>
                    <h1 id="look-title" class="ui-title look-title">
                        {move || t(lang.get(), "look-section")}
                    </h1>
                    <div class="ui-scroll look-scroll" tabindex="-1" node_ref=editor>
                        <LookEditor lang=lang edit=look draw=draw />
                    </div>
                    <div class="look-foot">
                        <Button label=Signal::derive(move || t(lang.get(), "look-done"))
                            kind=ButtonKind::Main icon=Icon::Check on_press=done />
                    </div>
                </Show>
                // The fields scroll on a short phone; "Start" stays below
                // them, never over them (board row 217). Behind the editor they
                // are hidden and not gone, so what was typed stays.
                <div class="ui-scroll entry-fields" hidden=editing>
                    <p class="entry-brand">
                        <Logo />
                        <span>{move || t(lang.get(), "app-title")}</span>
                    </p>
                    <h1 id="entry-title" class="ui-title">
                        {move || t_text(lang.get(), "first-title", &[("login", &login)])}
                    </h1>
                    <p class="entry-lead">{move || t(lang.get(), "first-lead")}</p>
                    {asks_look.then(|| view! {
                        <LookBox lang=lang look=look draw=draw disabled=sending.into()
                            on_open=open button=customize />
                    })}
                    <label class="ui-label entry-label" for="f-name">
                        {move || t(lang.get(), "first-name")}
                    </label>
                    // Not the `Field` part: this one has a length limit and
                    // a hint that is there also when nothing is wrong.
                    <div class="ui-input">
                        <input
                            id="f-name"
                            maxlength=MAX_DISPLAY_NAME_CHARS
                            autocomplete="off"
                            aria-describedby="f-name-hint"
                            aria-invalid=move || matches!(hint(), NameHint::Broken(_)).to_string()
                            prop:value=move || name.get()
                            on:input=move |ev| {
                                set_name.set(event_target_value(&ev));
                                if matches!(refusal.get_untracked(), Some(ProfileRefusal::Name(_))) {
                                    set_refusal.set(None);
                                }
                            }
                        />
                    </div>
                    <p id="f-name-hint" class="entry-small"
                        class:entry-bad=move || matches!(hint(), NameHint::Broken(_))
                        aria-live="polite">
                        {hint_text}
                    </p>
                    <span class="ui-label entry-label">
                        {move || t(lang.get(), "entry-language")} " "
                        <em>{move || t(lang.get(), "first-language-suggested")}</em>
                    </span>
                    <LangChoice lang=lang />
                    <span class="ui-label entry-label">
                        {move || t(lang.get(), "first-track")} " "
                        <em>{move || t(lang.get(), "first-track-hint")}</em>
                    </span>
                    <div class="entry-tracks" role="radiogroup"
                        aria-label=move || t(lang.get(), "first-track")>
                        {Track::ALL.into_iter().map(track_button).collect_view()}
                    </div>
                    <div class="entry-terms">
                        <CheckBox on=terms on_change=Callback::new(move |on| set_terms.set(on))>
                            {move || t(lang.get(), "first-terms-before")} " "
                            <a href="#terms">{move || t(lang.get(), "link-terms")}</a> " "
                            {move || t(lang.get(), "first-terms-and")} " "
                            <a href="#privacy">{move || t(lang.get(), "first-privacy-link")}</a>
                        </CheckBox>
                    </div>
                    <p class="entry-done">
                        <Glyph icon=Icon::Check />
                        <span>{move || t(lang.get(), "first-age-done")}</span>
                    </p>
                </div>
                <div class="entry-start" hidden=editing>
                    // Beside the button just pressed, never below the scroll.
                    {banner}
                    // Not the `Button` part, whose type is "button": Enter in
                    // the name field sends the form through this one.
                    <button type="submit" class="ui-btn ui-main"
                        disabled=move || !choices().can_start()>
                        {move || t(lang.get(), "first-start")}
                    </button>
                </div>
            </form>
        </div>
    }
}

#[cfg(test)]
mod tests {
    use lambdaria_shared::protocol::Look;

    use super::*;
    use crate::css;
    use crate::ui::look_editor::no_drawing;

    const LOOK: Look = Look {
        hair: 1,
        hair_color: 2,
        skin: 3,
        shirt: 4,
        cap: false,
        glasses: false,
        beard: false,
    };

    /// All of the card filled in.
    const READY: Choices = Choices {
        name_ok: true,
        track: Some(Track::Rust),
        terms: true,
        sending: false,
        editing: false,
    };

    /// A new player, or one asked again with the name they have.
    fn player(name: Option<&str>) -> Me {
        // Book ch. 10 (traits): `Me` can be read from the server's own JSON.
        let mut me: Me = serde_json::from_str(r#"{"login":"lia-dev","needs_profile":true}"#)
            .expect("the answer of /me");
        me.name = name.map(String::from);
        me
    }

    /// The card, with the editor open or not.
    fn card(name: Option<&str>, editing: bool) -> String {
        let owner = Owner::new();
        owner.set();
        let look = RwSignal::new(LookEdit::new(LOOK, false));
        let (on_saved, on_signed_out) = (Callback::new(|_| ()), Callback::new(|()| ()));
        view! {
            <FirstLogin lang=RwSignal::new(Lang::En) me=player(name) look=look
                editing=RwSignal::new(editing) draw=no_drawing()
                on_saved=on_saved on_signed_out=on_signed_out />
        }
        .to_html()
    }

    /// The first tag of `html` with this class, as written.
    fn tag<'a>(html: &'a str, class: &str) -> &'a str {
        let mut tags = html.split('<').filter_map(|part| part.split('>').next());
        tags.find(|tag| tag.contains(class))
            .unwrap_or_else(|| panic!("no {class} in {html}"))
    }

    /// The look is asked of who has none: the server would drop another one.
    #[test]
    fn only_a_new_player_is_asked_for_a_look() {
        assert!(asks_look(&player(None)) && !asks_look(&player(Some("Lia"))));
        assert!(card(None, false).contains("look-box"));
        assert!(!card(Some("Lia"), false).contains("look-box"));
        let look = LookEdit::new(LOOK, false);
        for asked in [true, false] {
            let body = profile_to_send(asked, READY, "Lia", Lang::En, &look);
            let expected = api::profile_body("Lia", Lang::En, Track::Rust, asked.then_some(LOOK));
            assert_eq!(body, Some(expected));
        }
    }

    #[test]
    fn nothing_is_sent_from_the_editor() {
        let look = LookEdit::new(LOOK, false);
        for (editing, terms, sent) in [
            (false, true, true),
            (true, true, false),
            (false, false, false),
        ] {
            let choices = Choices {
                editing,
                terms,
                ..READY
            };
            let body = profile_to_send(true, choices, "Lia", Lang::En, &look);
            assert_eq!(body.is_some(), sent, "{choices:?}");
        }
        let code = css::code("src/ui/first_login.rs");
        assert!(code.contains("profile_to_send(asks_look, choices(), &name, lang, look)"));
        assert!(code.contains("editing: editing.get(),"));
    }

    #[test]
    fn the_editor_hides_the_fields_and_start() {
        for editing in [false, true] {
            let html = card(None, editing);
            assert_eq!(html.contains("look-ed"), editing);
            for class in ["entry-fields", "entry-start"] {
                let tag = tag(&html, class);
                assert_eq!(tag.contains(" hidden"), editing, "{tag}");
            }
        }
    }

    /// The app hears Esc on the whole window, also with the focus on nothing.
    /// Which window it closes is `Over::esc`, and there are its tests.
    #[test]
    fn esc_closes_the_editor_wherever_the_focus_is() {
        let app = css::code("src/app.rs");
        for line in [
            "first_look: first_editing.get(),",
            "Esc::FirstLook => return first_editing.set(false),",
            "<FirstLogin lang=lang me=*me look=first_look editing=first_editing ",
        ] {
            assert!(app.contains(line), "{line}");
        }
    }

    #[test]
    fn the_look_box_opens_the_editor_and_draws_lots() {
        let owner = Owner::new();
        owner.set();
        for lang in [Lang::Pt, Lang::En] {
            let look = RwSignal::new(LookEdit::new(LOOK, false));
            let on_open = Callback::new(|()| ());
            let (words, button) = (RwSignal::new(lang), NodeRef::new());
            let sending = RwSignal::new(false);
            let html = || {
                view! {
                    <LookBox lang=words look=look draw=no_drawing() disabled=sending.into()
                        on_open=on_open button=button />
                }
                .to_html()
            };
            for key in ["look-section", "look-customize", "look-random"] {
                assert!(html().contains(&t(lang, key)), "{key} {}", html());
            }
            // Both are off while the profile, with this look, is on its way.
            assert_eq!(html().matches(" disabled").count(), 0, "{}", html());
            sending.set(true);
            assert_eq!(html().matches(" disabled").count(), 2, "{}", html());
        }
        let code = css::code("src/ui/first_login.rs");
        assert!(code.contains("draw=draw disabled=sending.into()"));
    }

    #[test]
    fn suggested_name_is_the_login_cut_to_the_limit() {
        assert_eq!(suggested_name(None, "lia-dev"), "lia-dev");
        assert_eq!(
            suggested_name(None, "a-very-long-github-login"),
            "a-very-long-gith"
        );
    }

    #[test]
    fn suggested_name_keeps_the_saved_name() {
        assert_eq!(suggested_name(Some("Lia"), "lia-dev"), "Lia");
        assert_eq!(suggested_name(Some("  "), "lia-dev"), "lia-dev");
    }

    #[test]
    fn start_disabled_until_terms_accepted() {
        let ready = READY;
        assert!(ready.can_start());
        assert!(
            !Choices {
                terms: false,
                ..ready
            }
            .can_start()
        );
        assert!(
            !Choices {
                name_ok: false,
                ..ready
            }
            .can_start()
        );
        assert!(
            !Choices {
                track: None,
                ..ready
            }
            .can_start()
        );
        assert!(
            !Choices {
                sending: true,
                ..ready
            }
            .can_start(),
            "no double send"
        );
    }

    #[test]
    fn name_hint_shows_rule_errors() {
        assert_eq!(name_hint("lia-dev"), NameHint::Rules);
        assert_eq!(NameHint::Rules.key(), "first-name-hint");
        let cases = [
            ("a", NameError::TooShort, "name-error-too-short"),
            (
                "abcdefghijklmnopq",
                NameError::TooLong,
                "name-error-too-long",
            ),
            (
                "Ana  Clara",
                NameError::DoubleSpace,
                "name-error-double-space",
            ),
            ("a\tb", NameError::ControlChar, "name-error-control-char"),
            ("hi!", NameError::InvalidChar, "name-error-invalid-char"),
        ];
        for (name, error, key) in cases {
            assert_eq!(name_hint(name), NameHint::Broken(error), "{name:?}");
            assert_eq!(name_hint(name).key(), key, "{name:?}");
        }
    }
}
