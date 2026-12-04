//! The screens in front of the game (M2 Task 14): the entry screen and the
//! first-login card, drawn over the darkened plaza, and the bits they
//! share (the logo, the language choice, the notice banner, the icons).
//!
//! Which screen shows is decided by [`screen_for`], from the answer of
//! `GET /me`; that and every other rule here is plain Rust, tested on the
//! host. The look follows the approved reference `chat-ui.html`
//! (`?screen=entry` and `?screen=first`) and, for the error banners,
//! `accounts-extra.html` (`?screen=entry&err=...`).

pub mod chat;
pub mod entry;
pub mod first_login;

use leptos::prelude::*;

use crate::api::{ApiError, Me, MeAnswer};
use crate::i18n::{Lang, t};

/// What the page shows over the canvas.
// Book ch. 6 (enums): each screen is one variant; only the first-login
// card carries data, the account it is for. A `match` on a `Screen` must
// handle all four, so a new screen cannot be forgotten in the view.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Screen {
    /// Waiting for `GET /me`: the darkened plaza, nothing else.
    Loading,
    /// Signed out: sign in with GitHub or play as a guest.
    Entry,
    /// Signed in, but the profile (name, language, track, terms) is not
    /// done yet.
    FirstLogin(Me),
    /// Playing: the HUD over the game.
    Plaza,
}

/// The screen for the answer of `GET /me`. A failed request shows the
/// entry screen, as for a signed-out player: playing as a guest still
/// works when the account API does not.
pub fn screen_for(answer: &Result<MeAnswer, ApiError>) -> Screen {
    match answer {
        Ok(MeAnswer::SignedIn(me)) if me.needs_profile => Screen::FirstLogin(me.clone()),
        Ok(MeAnswer::SignedIn(_)) => Screen::Plaza,
        Ok(MeAnswer::SignedOut { .. }) | Err(_) => Screen::Entry,
    }
}

/// The value of `name` in a URL query such as `?a=1&login=failed`, or
/// `None` when it is not there. Values are not percent-decoded: the
/// parameters read here are plain ASCII codes.
pub fn query_param<'a>(query: &'a str, name: &str) -> Option<&'a str> {
    // Book ch. 10 (lifetimes): the value returned is a slice of `query`,
    // so it lives as long as `query`, which `'a` tells the compiler.
    query
        .trim_start_matches('?')
        .split('&')
        .find_map(|pair| match pair.split_once('=') {
            Some((key, value)) if key == name => Some(value),
            None if pair == name => Some(""),
            _ => None,
        })
}

/// `query` without the parameter `name`, as `?a=1&b=2`, or an empty string
/// when nothing is left.
pub fn query_without(query: &str, name: &str) -> String {
    let kept: Vec<&str> = query
        .trim_start_matches('?')
        .split('&')
        .filter(|pair| !pair.is_empty() && pair.split('=').next() != Some(name))
        .collect();
    if kept.is_empty() {
        String::new()
    } else {
        format!("?{}", kept.join("&"))
    }
}

/// The Lambdaria mark: an isometric grass block with a gold λ standing on
/// it, as in the reference.
#[component]
pub fn Logo() -> impl IntoView {
    view! {
        <svg class="logo" viewBox="0 0 72 64" aria-hidden="true" shape-rendering="crispEdges">
            <path d="M36 22 64 36 36 50 8 36z" fill="#68a84e"></path>
            <path d="M8 36 36 50v10L8 46z" fill="#9c6a3e"></path>
            <path d="M64 36 36 50v10l28-14z" fill="#7a5235"></path>
            <path d="M36 22 64 36v10L36 60 8 46V36z" fill="none" stroke="#1d1a24"
                stroke-width="2.5" stroke-linejoin="round"></path>
            <path d="M8.5 36.5 36 50.2 63.5 36.5" fill="none" stroke="#a9d98a"
                stroke-width="1.2"></path>
            <path d="M27 9h5l13 29M37.6 22 28 38" fill="none" stroke="#1d1a24" stroke-width="8"
                stroke-linecap="round" stroke-linejoin="round"></path>
            <path d="M27 9h5l13 29M37.6 22 28 38" fill="none" stroke="#ffd75e" stroke-width="4.5"
                stroke-linecap="round" stroke-linejoin="round"></path>
        </svg>
    }
}

/// The tick inside a checked box.
#[component]
pub fn CheckIcon() -> impl IntoView {
    view! {
        <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="3"
            stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
            <path d="M5 12.5 10 17 19 7.5"></path>
        </svg>
    }
}

/// The Português · English choice. Picking one switches every text on the
/// page at once, since every text reads `lang`.
#[component]
pub fn LangChoice(lang: RwSignal<Lang>) -> impl IntoView {
    let option = move |choice: Lang, key: &'static str| {
        view! {
            <button
                type="button"
                role="radio"
                aria-checked=move || (lang.get() == choice).to_string()
                on:click=move |_| lang.set(choice)
            >
                {move || t(lang.get(), key)}
            </button>
        }
    };
    view! {
        <div class="seg" role="radiogroup" aria-label=move || t(lang.get(), "entry-language")>
            {option(Lang::Pt, "lang-pt")}
            {option(Lang::En, "lang-en")}
        </div>
    }
}

/// A notice inside a card: `info` (blue, an "i") or an error (warm orange,
/// a triangle), as in the reference's login error states.
#[component]
pub fn Banner(lang: RwSignal<Lang>, key: &'static str, info: bool) -> impl IntoView {
    let icon = if info {
        view! {
            <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"
                stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                <circle cx="12" cy="12" r="8.5"></circle>
                <path d="M12 11v5.5"></path>
                <circle cx="12" cy="7.8" r=".9" fill="currentColor" stroke="none"></circle>
            </svg>
        }
        .into_any()
    } else {
        view! {
            <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"
                stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                <path d="M12 3.8 21.2 19.5H2.8z"></path>
                <path d="M12 9.5v4.8"></path>
                <circle cx="12" cy="16.9" r=".9" fill="currentColor" stroke="none"></circle>
            </svg>
        }
        .into_any()
    };
    view! {
        <div class="banner" class:info=info class:err={!info} role={if info { "status" } else { "alert" }}>
            {icon}
            <span>{move || t(lang.get(), key)}</span>
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn me(needs_profile: bool) -> Me {
        Me {
            login: "lia-dev".to_string(),
            name: None,
            lang: None,
            needs_profile,
        }
    }

    #[test]
    fn me_response_routes_to_screen() {
        let signed_out = Ok(MeAnswer::SignedOut {
            login_available: true,
        });
        assert_eq!(screen_for(&signed_out), Screen::Entry);
        let no_profile = Ok(MeAnswer::SignedIn(me(true)));
        assert_eq!(screen_for(&no_profile), Screen::FirstLogin(me(true)));
        let profile = Ok(MeAnswer::SignedIn(me(false)));
        assert_eq!(screen_for(&profile), Screen::Plaza);
        // The account API failing still lets the player in as a guest.
        assert_eq!(screen_for(&Err(ApiError::Network)), Screen::Entry);
        assert_eq!(screen_for(&Err(ApiError::Status(500))), Screen::Entry);
    }

    #[test]
    fn query_params() {
        assert_eq!(query_param("?login=failed", "login"), Some("failed"));
        assert_eq!(
            query_param("?a=1&login=cancelled&b", "login"),
            Some("cancelled")
        );
        assert_eq!(query_param("?dev", "dev"), Some(""));
        assert_eq!(query_param("?developer=1", "dev"), None);
        assert_eq!(query_param("", "login"), None);
        assert_eq!(query_without("?login=failed", "login"), "");
        assert_eq!(query_without("?a=1&login=failed&b", "login"), "?a=1&b");
        assert_eq!(query_without("", "login"), "");
    }
}
