//! Hiding the reported message from the players (ADR 066): what stands beside
//! the marked line of the report, and the window that asks once more.

use lambdaria_shared::moderation::{MessageState, ReportDetail};
use leptos::prelude::*;

use super::ModState;
use super::sure::Sure;
use crate::i18n::Lang;
use crate::i18n::panel::t;
use crate::moderation::hide::may_hide;
use crate::ui::icon::{Glyph, Icon};
use crate::ui::parts::{Button, ButtonKind};

/// The id of "Hide message", and of the line that takes its place once the
/// message is hidden or gone: the focus comes back to whichever is there.
pub const HIDE_ID: &str = "mod-hide";

/// What stands beside the reported line: the button, or what became of the
/// message. `None` when the report is about no message.
pub fn action(lang: Lang, state: ModState, report: &ReportDetail) -> Option<AnyView> {
    let role = state.role.get_untracked();
    // Book ch. 6 (match): with no `_`, a new state of a message does not
    // compile until this says what it looks like.
    let (icon, key) = match report.message? {
        MessageState::Shown => {
            let ask = Callback::new(move |()| {
                state.change(|desk| desk.ask_hide(role));
            });
            return may_hide(report, role).then(|| {
                view! {
                    <Button label=t(lang, "mod-hide") icon=Icon::EyeOff on_press=ask
                        attr:id=HIDE_ID />
                }
                .into_any()
            });
        }
        MessageState::Hidden => (Icon::EyeOff, "mod-hide-hidden"),
        MessageState::Gone => (Icon::Info, "mod-hide-gone"),
    };
    Some(
        view! {
            <div class="mod-hit-state" role="status" tabindex="-1" id=HIDE_ID>
                <Glyph icon=icon />
                <span>{t(lang, key)}</span>
            </div>
        }
        .into_any(),
    )
}

/// "Hide this message?": who stops seeing it, who does not, and that it
/// cannot be undone.
#[component]
pub fn Hide(lang: RwSignal<Lang>, state: ModState, on_close: Callback<()>) -> impl IntoView {
    let title = Signal::derive(move || t(lang.get(), "mod-hide-title"));
    let lines = move || {
        let lang = lang.get();
        view! {
            <p><b>{t(lang, "mod-hide-lead")}</b></p>
            <p>{t(lang, "mod-hide-author")}</p>
            <p>{t(lang, "mod-hide-report")}</p>
            <p>{t(lang, "mod-hide-final")}</p>
        }
    };
    view! {
        <Sure lang=lang state=state title=title icon=Icon::EyeOff
            yes="mod-hide-confirm" kind=ButtonKind::Danger sending_text="mod-hide-sending"
            on_yes=Callback::new(move |()| state.hide()) on_close=on_close>
            {lines}
        </Sure>
    }
}
