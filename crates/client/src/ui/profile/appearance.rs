//! The "Look" tab: Light, Night, or the one of the sky (`theme.rs`). The
//! choice shows at once and is kept in this browser.

use leptos::prelude::*;

use super::{ErrorLine, ProfileState};
use crate::i18n::{Lang, t};
use crate::storage::Browser;
use crate::theme::{self, Choice};
use crate::ui::icon::{Glyph, Icon};

/// The Fluent key of a choice's name, and its icon while it is not the
/// chosen one, which has a tick.
fn face(choice: Choice) -> (&'static str, Option<Icon>) {
    match choice {
        Choice::Auto => ("theme-auto", None),
        Choice::Light => ("theme-light", Some(Icon::Sun)),
        Choice::Night => ("theme-night", Some(Icon::Moon)),
    }
}

/// The tab.
#[component]
pub fn Appearance(
    lang: RwSignal<Lang>,
    state: ProfileState,
    choice: RwSignal<Choice>,
) -> impl IntoView {
    // Whether the last choice could not be kept for the next visit. The
    // app's, not this tab's: the warning is still true on the way back.
    let lost = state.lost;
    let option = move |this: Choice| {
        let (name, icon) = face(this);
        let chosen = move || choice.get() == this;
        // Real radio buttons under the drawn ones: the browser gives them
        // the arrows, one stop for Tab, and their names.
        view! {
            <label class="prof-choice">
                <input type="radio" name="theme" prop:checked=chosen
                    on:change=move |_| {
                        let kept = theme::choose(choice, this, &mut Browser::open());
                        state.choice_saved(kept.is_ok());
                    } />
                <span class="ui-btn" class:ui-main=chosen>
                    {move || {
                        let icon = if chosen() { Some(Icon::Check) } else { icon };
                        icon.map(|icon| view! { <Glyph icon=icon /> })
                    }}
                    <span>{move || t(lang.get(), name)}</span>
                </span>
            </label>
        }
    };
    view! {
        <div class="prof-half">
            <h3 id="prof-theme">{move || t(lang.get(), "theme-title")}</h3>
            <div class="prof-choices" role="radiogroup" aria-labelledby="prof-theme">
                {Choice::ALL.map(option).collect_view()}
            </div>
            <p class="prof-note">{move || t(lang.get(), "theme-hint")}</p>
            // One line at most, keyed by the failure: the same text again is a
            // new element, or a screen reader would stay silent.
            <For each=move || lost.get() key=|n| *n children=move |_| {
                view! { <ErrorLine lang=lang key="theme-not-kept" /> }
            } />
        </div>
    }
}
