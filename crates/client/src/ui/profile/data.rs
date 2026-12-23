//! The "Your data" tab: "Download my data" with what the file holds, the
//! privacy policy, the terms, and "Delete my account".
//!
//! Deleting opens its own window with what goes away, "This cannot be
//! undone." and a box to tick: the button stays off until the box is
//! ticked. The steps are plain Rust tested on the host.

use leptos::prelude::*;
use leptos::task::spawn_local;

use super::{ErrorLine, ProfileState};
use crate::api::{self, ApiError, api_base, export_url};
use crate::i18n::{Lang, t};
use crate::net::SERVER_URL;
use crate::ui::entry::Notice;
use crate::ui::icon::{Glyph, Icon};
use crate::ui::parts::{Button, ButtonKind, CheckBox, IconButton};

/// Where "Delete my account" is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum DeleteStep {
    #[default]
    Idle,
    /// The window is open; `understood` is the box "I understand this
    /// cannot be undone".
    Confirming {
        understood: bool,
    },
    Deleting,
}

// Book ch. 6 (enums and match): each transition is a plain function from
// one step to the next; a press that makes no sense in a step leaves it as
// it is, so no click order can skip the question or the box.
impl DeleteStep {
    /// "Delete my account" on the tab was pressed: ask first, with the
    /// box not ticked.
    pub fn press_delete(self) -> DeleteStep {
        match self {
            DeleteStep::Idle => DeleteStep::Confirming { understood: false },
            other => other,
        }
    }

    /// The box was ticked or unticked.
    pub fn set_understood(self, on: bool) -> DeleteStep {
        match self {
            DeleteStep::Confirming { .. } => DeleteStep::Confirming { understood: on },
            other => other,
        }
    }

    /// The window's delete button can be pressed: only with the box
    /// ticked, and not while the delete is on its way.
    pub fn can_confirm(self) -> bool {
        self == DeleteStep::Confirming { understood: true }
    }

    /// "Cancel" on the question: back to the profile. Too late once the
    /// request is on its way.
    pub fn cancel(self) -> DeleteStep {
        match self {
            DeleteStep::Confirming { .. } => DeleteStep::Idle,
            other => other,
        }
    }

    /// The window's "Delete my account" was pressed: the next step, and
    /// whether to send the delete now. Only the window with its box ticked
    /// sends it, and only once.
    pub fn confirm(self) -> (DeleteStep, bool) {
        match self {
            DeleteStep::Confirming { understood: true } => (DeleteStep::Deleting, true),
            other => (other, false),
        }
    }

    /// The delete did not go through: back to the window, box still
    /// ticked, to try again or cancel.
    pub fn failed(self) -> DeleteStep {
        match self {
            DeleteStep::Deleting => DeleteStep::Confirming { understood: true },
            other => other,
        }
    }

    /// The window is showing (or the delete is on its way from it).
    pub fn asking(self) -> bool {
        self != DeleteStep::Idle
    }
}

/// The Fluent keys of the list of what a deleted account loses, in the
/// reference's order.
pub const DELETE_ITEMS: [&str; 5] = [
    "delete-item-account",
    "delete-item-profile",
    "delete-item-consent",
    "delete-item-lists",
    "delete-item-messages",
];

/// The tab.
#[component]
pub fn Data(lang: RwSignal<Lang>, state: ProfileState) -> impl IntoView {
    view! {
        <div class="prof-stack">
            // A plain link: the answer is a file to save, so the game stays
            // open (`Content-Disposition: attachment`).
            <a class="ui-btn prof-wide" href=export_url(&api_base(SERVER_URL)) download="">
                <Glyph icon=Icon::Download />
                <span>{move || t(lang.get(), "account-export")}</span>
            </a>
            <p class="prof-note">{move || t(lang.get(), "account-export-hint")}</p>
            <p class="prof-links">
                <a href="#privacy">{move || t(lang.get(), "link-privacy")}</a>
                <a href="#terms">{move || t(lang.get(), "link-terms")}</a>
            </p>
            <hr />
            <div class="prof-wide">
                <Button kind=ButtonKind::Danger icon=Icon::Trash
                    label=Signal::derive(move || t(lang.get(), "account-delete"))
                    on_press=Callback::new(move |()| {
                        state.error.set(None);
                        state.step.update(|s| *s = s.press_delete());
                    }) />
            </div>
        </div>
    }
}

/// The question before the account goes, in place of the profile.
#[component]
pub fn DeleteQuestion(
    lang: RwSignal<Lang>,
    state: ProfileState,
    on_close: Callback<()>,
    on_fail: Callback<(ApiError, &'static str)>,
    on_leave: Callback<Notice>,
) -> impl IntoView {
    let text = move |key: &'static str| Signal::derive(move || t(lang.get(), key));
    let deleting = Signal::derive(move || state.step.get() == DeleteStep::Deleting);
    let understood = Signal::derive(move || deleting.get() || state.step.get().can_confirm());
    let confirm = Callback::new(move |()| {
        // The step decides, not the button: with the box unticked nothing
        // is sent, even if a click reaches the button.
        let (next, send) = state.step.get_untracked().confirm();
        state.step.set(next);
        if !send {
            return;
        }
        state.error.set(None);
        spawn_local(async move {
            match api::delete_account(&api_base(SERVER_URL)).await {
                Ok(()) => on_leave.run(Notice::Deleted),
                Err(error) => {
                    state.step.update(|s| *s = s.failed());
                    on_fail.run((error, "account-error-delete"));
                }
            }
        });
    });
    let delete_label = Signal::derive(move || {
        let key = if deleting.get() {
            "account-deleting"
        } else {
            "account-delete"
        };
        t(lang.get(), key)
    });
    let items = DELETE_ITEMS
        .map(|key| view! { <li>{move || t(lang.get(), key)}</li> })
        .collect_view();
    view! {
        <div class="ui-head">
            <Glyph icon=Icon::Warn />
            <h2 class="ui-title" id="prof-title">{text("delete-title")}</h2>
            <IconButton icon=Icon::Close label=text("dialog-close") disabled=deleting
                on_press=on_close />
        </div>
        <div class="prof-ask">
            <p>{text("delete-lead")}</p>
            <ul>{items}</ul>
            <p class="prof-forever">{text("delete-cannot-undo")}</p>
            <p class="prof-note">{text("delete-backups")}</p>
            <CheckBox on=understood disabled=deleting
                on_change=Callback::new(move |on| {
                    state.step.update(|s| *s = s.set_understood(on));
                })>
                {text("delete-confirm")}
            </CheckBox>
            {move || state.error.get().map(|key| view! { <ErrorLine lang=lang key=key /> })}
            <div class="prof-ask-row">
                <Button label=text("dialog-cancel") disabled=deleting
                    on_press=Callback::new(move |()| state.back_from_delete()) />
                <Button kind=ButtonKind::Danger icon=Icon::Trash label=delete_label busy=deleting
                    disabled=Signal::derive(move || !understood.get())
                    on_press=confirm />
            </div>
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn delete_needs_second_confirmation() {
        // The first press only asks, with the box not ticked.
        let step = DeleteStep::Idle.press_delete();
        assert_eq!(step, DeleteStep::Confirming { understood: false });
        assert!(step.asking());
        // Confirming from anywhere else sends nothing.
        assert_eq!(DeleteStep::Idle.confirm(), (DeleteStep::Idle, false));
        // Only the confirm from the window, box ticked, sends the delete.
        let step = step.set_understood(true);
        let (step, send) = step.confirm();
        assert_eq!((step, send), (DeleteStep::Deleting, true));
        // A second confirm while it is on its way sends nothing more.
        assert_eq!(step.confirm(), (DeleteStep::Deleting, false));
        assert!(!step.can_confirm());
        // Pressing delete again or unticking while deleting changes nothing.
        assert_eq!(step.press_delete(), DeleteStep::Deleting);
        assert_eq!(step.set_understood(false), DeleteStep::Deleting);
        // Cancel returns to the menu.
        assert_eq!(
            DeleteStep::Confirming { understood: true }.cancel(),
            DeleteStep::Idle
        );
        // A failed delete returns to the window, to retry or cancel.
        assert_eq!(step.failed(), DeleteStep::Confirming { understood: true });
        assert_eq!(DeleteStep::Idle.failed(), DeleteStep::Idle);
    }

    #[test]
    fn delete_needs_checkbox() {
        let open = DeleteStep::Idle.press_delete();
        // Box not ticked: the button is off, and a press sends nothing.
        assert!(!open.can_confirm());
        assert_eq!(open.confirm(), (open, false));
        // Ticked, the button works; unticked again, it is off again.
        let ticked = open.set_understood(true);
        assert!(ticked.can_confirm());
        let unticked = ticked.set_understood(false);
        assert!(!unticked.can_confirm());
        assert_eq!(unticked.confirm(), (unticked, false));
        // The box means nothing outside the window.
        assert_eq!(DeleteStep::Idle.set_understood(true), DeleteStep::Idle);
        assert!(!DeleteStep::Idle.can_confirm());
        // Cancel and open again: the box starts unticked.
        let again = ticked.cancel().press_delete();
        assert_eq!(again, DeleteStep::Confirming { understood: false });
    }

    #[test]
    fn delete_window_texts_in_both_languages() {
        for lang in [Lang::Pt, Lang::En] {
            for key in DELETE_ITEMS {
                assert_ne!(t(lang, key), key, "{key} {lang:?}");
            }
        }
        assert_eq!(t(Lang::Pt, "delete-cannot-undo"), "Não dá para desfazer.");
        assert_eq!(
            t(Lang::Pt, "delete-confirm"),
            "Entendo que isso não pode ser desfeito"
        );
        assert_eq!(t(Lang::En, "delete-title"), "Delete your account?");
        // The privacy policy keeps backups for up to 30 days; the window says so.
        assert_eq!(
            t(Lang::En, "delete-backups"),
            "Backups may keep a copy for up to 30 days."
        );
        assert_eq!(
            t(Lang::Pt, "delete-backups"),
            "Os backups podem guardar uma cópia por até 30 dias."
        );
    }

    /// The privacy policy points to the profile by its labels, word for word.
    #[test]
    fn menu_labels_match_the_privacy_policy() {
        use crate::ui::legal::Doc;
        for (lang, export, delete) in [
            (Lang::Pt, "Baixar meus dados", "Excluir minha conta"),
            (Lang::En, "Download my data", "Delete my account"),
        ] {
            assert_eq!(t(lang, "account-export"), export);
            assert_eq!(t(lang, "account-delete"), delete);
            let policy = Doc::Privacy.source(lang);
            assert!(policy.contains(&format!("\"{export}\"")), "{lang:?}");
            assert!(policy.contains(&format!("\"{delete}\"")), "{lang:?}");
        }
        assert!(
            Doc::Terms
                .source(Lang::En)
                .contains("\"Delete my account\"")
        );
        assert!(
            Doc::Terms
                .source(Lang::Pt)
                .contains("\"Excluir minha conta\"")
        );
    }

    /// The button that deletes is off until the box is ticked.
    #[test]
    fn delete_button_waits_for_the_box() {
        let owner = Owner::new();
        owner.set();
        let state = ProfileState::new();
        let html = |step| {
            state.step.set(step);
            view! {
                <DeleteQuestion lang=RwSignal::new(Lang::En) state=state
                    on_close=Callback::new(|()| ()) on_fail=Callback::new(|_| ())
                    on_leave=Callback::new(|_| ()) />
            }
            .to_html()
        };
        let off = |html: String| {
            // Its whole tag: attributes stand on both sides of the class.
            let tag = html.split('<').find(|tag| tag.contains("ui-danger"));
            let (tag, _) = tag.and_then(|t| t.split_once('>')).expect("the button");
            tag.contains(" disabled")
        };
        assert!(off(html(DeleteStep::Confirming { understood: false })));
        assert!(!off(html(DeleteStep::Confirming { understood: true })));
    }
}
