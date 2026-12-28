//! The small window that asks once more before anything is changed: for a
//! decision, a hold, a release, a hidden message, a lift, and a change of the
//! team.

use leptos::prelude::*;

use super::{ModState, NEWS_ID, TITLE_ID};
use crate::i18n::Lang;
use crate::i18n::panel::t;
use crate::moderation::Desk;
use crate::ui::icon::{Glyph, Icon};
use crate::ui::parts::{Button, ButtonKind, TitleBar};

/// `children` says what "yes" does, and the window is described by it.
#[component]
pub fn Sure(
    lang: RwSignal<Lang>,
    state: ModState,
    #[prop(into)] title: Signal<String>,
    #[prop(default = Icon::Warn)] icon: Icon,
    /// The Fluent key of the button that does it.
    yes: &'static str,
    kind: ButtonKind,
    /// The key of what is read aloud while it is on its way.
    sending_text: &'static str,
    on_yes: Callback<()>,
    on_close: Callback<()>,
    children: Children,
) -> impl IntoView {
    let desk = state.desk;
    let label = move |key: &'static str| Signal::derive(move || t(lang.get(), key));
    let sending = Signal::derive(move || desk.with(Desk::sending));
    let problem = Memo::new(move |_| desk.with(Desk::problem));
    view! {
        <TitleBar title=title icon=icon id=TITLE_ID
            close_label=label("dialog-close") on_close=on_close />
        <div class="ui-scroll mod-line" id=NEWS_ID>{children()}</div>
        // The blocks on the button are only for the eye. Always on the page:
        // a screen reader reads what changes inside a status.
        <p class="ui-hidden" role="status">
            {move || sending.get().then(|| t(lang.get(), sending_text))}
        </p>
        <div class="ui-error" aria-live="polite">
            {move || problem.get().map(|key| view! {
                <Glyph icon=Icon::Warn />
                <span>{t(lang.get(), key)}</span>
            })}
        </div>
        <div class="report-foot">
            // `off` and not `disabled`: whoever has the focus keeps it.
            <Button label=label("dialog-cancel") off=sending
                on_press=Callback::new(move |()| state.back()) />
            <Button label=label(yes) kind=kind busy=sending on_press=on_yes />
        </div>
    }
}
