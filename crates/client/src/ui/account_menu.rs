//! The account button of the HUD, which opens the profile (`ui/profile`).
//! Accounts only: a guest has no button and no profile. It shows the first
//! letter of the player's name and is called "Open your account", the way
//! the privacy policy and the terms describe.

use leptos::html;
use leptos::prelude::*;

use crate::i18n::{Lang, t};
use crate::ui::icon::{Glyph, Icon};

/// The signed-in account, as its profile shows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Account {
    /// The display name in the game.
    pub name: String,
    /// The user name at GitHub, for "via GitHub · @login".
    pub login: String,
}

/// The letter on the account button: the name's first character in
/// upper case, or `None` for a name with nothing to show (the button then
/// shows the person icon).
pub fn initial(name: &str) -> Option<String> {
    // Book ch. 8 (strings): a `String` is UTF-8, so it is not indexed by
    // position; `chars()` walks it one Unicode scalar value at a time, and
    // `next()` takes the first. An emoji is one such value (or starts with
    // one), so it is never cut in the middle of its bytes.
    let first = name.trim().chars().next()?;
    // Some letters turn into two in upper case ("ß" is "SS"), so
    // `to_uppercase` gives an iterator of characters, collected here.
    Some(first.to_uppercase().collect())
}

/// The square with the player's initial, or a person for a name with no
/// letter to show; `big` at the top of the profile.
#[component]
pub fn Avatar(name: String, #[prop(optional)] big: bool) -> impl IntoView {
    let face = match initial(&name) {
        Some(letter) => letter.into_any(),
        None => view! { <Glyph icon=Icon::Person /> }.into_any(),
    };
    view! { <span class="av" class:big=big aria-hidden="true">{face}</span> }
}

/// The HUD button that opens the profile, with the player's initial.
#[component]
pub fn AccountButton(
    lang: RwSignal<Lang>,
    name: String,
    /// The profile is open.
    open: Signal<bool>,
    on_open: Callback<()>,
    /// For the caller, which gives the focus back when the profile closes.
    button: NodeRef<html::Button>,
) -> impl IntoView {
    view! {
        <button class="acct" type="button" node_ref=button aria-haspopup="dialog"
            aria-expanded=move || open.get().to_string()
            aria-label=move || t(lang.get(), "account-open")
            title=move || t(lang.get(), "account-title")
            on:click=move |_| on_open.run(())>
            <Avatar name=name />
        </button>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn account_button_initial() {
        assert_eq!(initial("lia").as_deref(), Some("L"));
        assert_eq!(initial("  Zebra 60").as_deref(), Some("Z"));
        assert_eq!(initial("ícaro").as_deref(), Some("Í"));
        // A letter that is two in upper case stays whole.
        assert_eq!(initial("ßeta").as_deref(), Some("SS"));
        // An emoji is kept whole, never cut inside its bytes.
        assert_eq!(initial("☀️ sol").as_deref(), Some("☀"));
        assert_eq!(initial("🦀").as_deref(), Some("🦀"));
        // Nothing to show: the button shows the person icon instead.
        assert_eq!(initial(""), None);
        assert_eq!(initial("   "), None);
    }

    #[test]
    fn avatar_shows_the_initial_or_a_person() {
        let html = |name: &str| view! { <Avatar name=name.to_string() /> }.to_html();
        assert!(html("lia").contains(">L<"));
        assert!(html("  ").contains("<svg"));
    }
}
