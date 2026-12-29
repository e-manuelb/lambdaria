//! The "Safety" tab: who you blocked, each with "Unblock", and the way out
//! of the account.

use leptos::prelude::*;
use leptos::task::spawn_local;

use super::{Busy, HiddenList, ProfileState, ProfileTab, fail, has_rows};
use crate::api::{self, HiddenRow, api_base};
use crate::i18n::Lang;
use crate::i18n::profile::t;
use crate::net::SERVER_URL;
use crate::ui::entry::Notice;
use crate::ui::icon::{Glyph, Icon};
use crate::ui::parts::Button;

/// The tab.
#[component]
pub fn Security(
    lang: RwSignal<Lang>,
    state: ProfileState,
    on_undo: Callback<HiddenRow>,
    on_leave: Callback<Notice>,
) -> impl IntoView {
    let sign_out = Callback::new(move |()| {
        if state.busy.with_untracked(Option::is_some) {
            return;
        }
        state.busy.set(Some(Busy::SignOut));
        state.error.set(None);
        spawn_local(async move {
            match api::sign_out(&api_base(SERVER_URL)).await {
                // Still busy: no button may ask anything of the ended
                // session while the page goes to the entry screen.
                Ok(()) => on_leave.run(Notice::SignedOut),
                Err(error) => {
                    state.busy.set(None);
                    fail(state, on_leave, error, "account-error-sign-out");
                }
            }
        });
    });
    let leaving = Signal::derive(move || state.busy.get() == Some(Busy::SignOut));
    view! {
        <h3><Glyph icon=Icon::Block /> {move || t(lang.get(), "profile-blocked")}</h3>
        <HiddenList lang=lang state=state tab=ProfileTab::Safety empty="profile-blocked-empty"
            on_undo=on_undo />
        {move || {
            // About the people above, so only with somebody there.
            state.rows.with(|rows| has_rows(rows, ProfileTab::Safety)).then(|| {
                view! { <p class="prof-note">{move || t(lang.get(), "profile-blocked-note")}</p> }
            })
        }}
        <hr />
        <div class="prof-wide">
            <Button icon=Icon::SignOut label=Signal::derive(move || t(lang.get(), "account-sign-out"))
                busy=leaving
                disabled=Signal::derive(move || state.busy.get().is_some() && !leaving.get())
                on_press=sign_out />
        </div>
    }
}
