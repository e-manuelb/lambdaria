//! The "Look" tab: the appearance editor, whose choices nobody else sees
//! before "Save look", and under it the colours of the interface: Light,
//! Night, or the one of the sky (`theme.rs`). That choice shows at once and is
//! kept in this browser.

use leptos::prelude::*;
use leptos::task::spawn_local;

use super::{ErrorLine, ProfileState};
use crate::api::{self, LookRefusal, api_base};
use crate::i18n::{Lang, t};
use crate::look_edit::{LookEdit, Note};
use crate::net::SERVER_URL;
use crate::storage::Browser;
use crate::theme::{self, Choice};
use crate::ui::entry::Notice;
use crate::ui::icon::{Glyph, Icon};
use crate::ui::look_editor::{DrawShot, LookEditor};
use crate::ui::parts::{Button, ButtonKind};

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
    draw: DrawShot,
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
    // The room says it as the player comes in, which may take a while. A memo,
    // so the editor is not built again for each choice.
    let look = state.look;
    let waiting = Memo::new(move |_| !look.with(LookEdit::known));
    view! {
        <LookEditor lang=lang edit=look draw=draw waiting=waiting>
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
        </LookEditor>
    }
}

/// "Save look". What it changes belongs to the app, so an answer that comes
/// after the window closed finds it there (`LookEdit::start_over`).
fn save_look(state: ProfileState, on_leave: Callback<Notice>) {
    // Nothing to save, or a save is on its way.
    let Some(look) = state.look.try_update(LookEdit::start_save).flatten() else {
        return;
    };
    spawn_local(async move {
        let answer = api::save_look(&api_base(SERVER_URL), &api::look_body(look)).await;
        save_answered(state.look, on_leave, answer);
    });
}

/// The server's answer to "Save look". A session that ended leaves the game
/// for the entry screen, which says so.
fn save_answered(
    look: RwSignal<LookEdit>,
    on_leave: Callback<Notice>,
    answer: Result<(), LookRefusal>,
) {
    if answer == Err(LookRefusal::SignedOut) {
        on_leave.run(Notice::Expired);
    }
    look.update(|edit| edit.answered(answer));
}

/// The first button of the foot. With choices not saved it takes them back
/// and stays; without any it closes the window.
fn go_back(look: RwSignal<LookEdit>, on_close: Callback<()>, focus: Callback<()>) {
    if look.with_untracked(LookEdit::dirty) {
        look.update(LookEdit::cancel);
        focus.run(());
    } else {
        on_close.run(());
    }
}

/// Under the tab: how the save went, and the two buttons, "Cancel" or "Close"
/// (`go_back`) and "Save look". `focus` puts the focus on the window: the pressed button goes off or
/// becomes the other one.
#[component]
pub fn LookFoot(
    lang: RwSignal<Lang>,
    state: ProfileState,
    on_close: Callback<()>,
    on_leave: Callback<Notice>,
    focus: Callback<()>,
) -> impl IntoView {
    let look = state.look;
    let note = Memo::new(move |_| look.with(LookEdit::note));
    let dirty = Memo::new(move |_| look.with(LookEdit::dirty));
    let sending = Memo::new(move |_| look.with(LookEdit::is_sending));
    let text = move |yes: Memo<bool>, a: &'static str, b: &'static str| {
        Signal::derive(move || t(lang.get(), if yes.get() { a } else { b }))
    };
    let back = Callback::new(move |()| go_back(look, on_close, focus));
    let save = Callback::new(move |()| {
        save_look(state, on_leave);
        focus.run(());
    });
    view! {
        {move || note.get().map(|note| {
            let (key, icon) = note.face();
            let (class, role) = match note {
                Note::Unsaved => ("look-note", "status"),
                Note::Saved => ("look-note look-ok", "status"),
                Note::Refused(_) => ("look-note look-err", "alert"),
            };
            view! {
                <div class=class role=role>
                    <Glyph icon=icon />
                    <span>{move || t(lang.get(), key)}</span>
                </div>
            }
        })}
        <div class="look-foot">
            <Button label=text(dirty, "dialog-cancel", "dialog-close") disabled=sending
                on_press=back />
            <Button label=text(sending, "look-saving", "look-save") kind=ButtonKind::Main
                disabled=Signal::derive(move || sending.get() || !dirty.get()) on_press=save />
        </div>
    }
}

#[cfg(test)]
mod tests {
    use lambdaria_shared::protocol::Look;

    use super::*;
    use crate::css;

    const SAVED: Look = Look {
        hair: 0,
        hair_color: 2,
        skin: 2,
        shirt: 1,
        cap: false,
        glasses: false,
        beard: false,
    };

    /// The editor of a player whose look is [`SAVED`], with a new shirt.
    fn changed() -> RwSignal<LookEdit> {
        let mut edit = LookEdit::new(SAVED, false);
        edit.follow(SAVED);
        edit.choose(|look| look.shirt = 4);
        RwSignal::new(edit)
    }

    /// A callback, and what it was called with last.
    fn heard<T: Clone + Send + Sync + 'static>() -> (Callback<T>, StoredValue<Option<T>>) {
        let last = StoredValue::new(None);
        (Callback::new(move |said| last.set_value(Some(said))), last)
    }

    #[test]
    fn only_a_session_that_ended_leaves_for_the_entry_screen() {
        let owner = Owner::new();
        owner.set();
        for (answer, left) in [
            (Ok(()), None),
            (Err(LookRefusal::Wait), None),
            (Err(LookRefusal::Network), None),
            (Err(LookRefusal::Other), None),
            (Err(LookRefusal::SignedOut), Some(Notice::Expired)),
        ] {
            let look = changed();
            let sent = look.try_update(LookEdit::start_save).flatten();
            let (on_leave, notice) = heard();
            save_answered(look, on_leave, answer);
            assert_eq!(notice.get_value(), left, "{answer:?}");
            // Over in every case, with the choice still on the screen.
            assert!(!look.with_untracked(LookEdit::is_sending));
            assert_eq!(Some(look.with_untracked(LookEdit::draft)), sent);
        }
    }

    #[test]
    fn cancel_takes_the_choices_back_and_close_closes() {
        let owner = Owner::new();
        owner.set();
        let look = changed();
        let (on_close, closed) = heard();
        let (focus, focused) = heard();
        go_back(look, on_close, focus);
        assert_eq!(look.with_untracked(LookEdit::draft), SAVED);
        assert_eq!((closed.get_value(), focused.get_value()), (None, Some(())));
        // Nothing left to take back: the same button is "Close" now.
        go_back(look, on_close, focus);
        assert_eq!(closed.get_value(), Some(()));
    }

    /// A press and an answer only happen in a browser; the lines that hand
    /// them to the two rules can be read.
    #[test]
    fn the_foot_uses_both_rules() {
        let code = css::code("src/ui/profile/appearance.rs");
        for line in [
            "Callback::new(move |()| go_back(look, on_close, focus));",
            "on_press=back />",
            "save_answered(state.look, on_leave, answer);",
        ] {
            assert!(code.contains(line), "{line}");
        }
    }
}
