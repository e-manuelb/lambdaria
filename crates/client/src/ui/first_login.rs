//! The first-login card: the name in the game (suggested from the saved
//! name, else the GitHub login, and checked as it is typed), the language,
//! the track, the terms box and "Start". On a short phone the fields scroll;
//! "Start", and why the server refused, stay at the foot of the card.
//!
//! The checks here only help the player: the server checks every rule
//! again when the profile is sent (`POST /me/profile`).

use leptos::prelude::*;
use leptos::task::spawn_local;
use web_sys::SubmitEvent;

use lambdaria_shared::account::{DisplayName, MAX_DISPLAY_NAME_CHARS, NameError, Track};

use crate::api::{self, Me, NAME_LIMITS, ProfileRefusal, api_base, name_error_key};
use crate::i18n::{Lang, t, t_text, t_with};
use crate::net::SERVER_URL;
use crate::ui::icon::{Glyph, Icon};
use crate::ui::parts::CheckBox;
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
}

impl Choices {
    /// "Start" is enabled once the terms are accepted, the name passes the
    /// rules and a track is picked, and not while a send is in flight.
    pub fn can_start(self) -> bool {
        self.terms && self.name_ok && self.track.is_some() && !self.sending
    }
}

/// The first-login card for `me`. `on_saved` runs with the account once
/// the server has stored the profile; `on_signed_out` when the session has
/// ended meanwhile.
#[component]
pub fn FirstLogin(
    lang: RwSignal<Lang>,
    me: Me,
    on_saved: Callback<Me>,
    on_signed_out: Callback<()>,
) -> impl IntoView {
    let login = me.login.clone();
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
        let Some(picked) = track.get_untracked().filter(|_| choices().can_start()) else {
            return;
        };
        let body = api::profile_body(&name.get_untracked(), lang.get_untracked(), picked);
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

    view! {
        <div class="entry" role="dialog" aria-modal="true" aria-labelledby="entry-title">
            <form class="ui-panel entry-card entry-first" on:submit=submit novalidate>
                // The fields scroll on a short phone; "Start" stays below
                // them, never over them (board row 217).
                <div class="ui-scroll entry-fields">
                    <p class="entry-brand">
                        <Logo />
                        <span>{move || t(lang.get(), "app-title")}</span>
                    </p>
                    <h1 id="entry-title" class="ui-title">
                        {move || t_text(lang.get(), "first-title", &[("login", &login)])}
                    </h1>
                    <p class="entry-lead">{move || t(lang.get(), "first-lead")}</p>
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
                <div class="entry-start">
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
    use super::*;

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
        let ready = Choices {
            name_ok: true,
            track: Some(Track::Rust),
            terms: true,
            sending: false,
        };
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
