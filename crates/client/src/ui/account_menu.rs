//! The account menu (M2 Task 18): a button in the HUD with the signed-in
//! name opens it (accounts only, never guests). It offers "Download my
//! data", the list of muted and blocked players with an undo for each,
//! links to the privacy policy and the terms, "Sign out", and "Delete my
//! account", which asks a second time before anything is deleted.
//!
//! No reference draws this menu; it reuses the report dialog's window (a
//! sheet at the bottom on a phone) and the card's action rows. The rules
//! (the delete steps, the rows) are plain Rust tested on the host; the
//! server checks every request again.

use leptos::prelude::*;
use leptos::task::spawn_local;

use crate::api::{self, ApiError, HiddenKind, HiddenRow, api_base, export_url, remove_block_url};
use crate::i18n::{Lang, t, t_text};
use crate::net::SERVER_URL;
use crate::ui::Banner;
use crate::ui::entry::Notice;
use crate::ui::player_card::{CLOSE_ICON, Icon};
use crate::ui::toast::Toast;

/// A head and shoulders: the account.
const PERSON_ICON: &str =
    r#"<circle cx="12" cy="8.5" r="3.5"/><path d="M5 20c.8-3.8 3.6-6 7-6s6.2 2.2 7 6"/>"#;
/// An arrow down into a tray: download.
const DOWNLOAD_ICON: &str = r#"<path d="M12 4v11M7.5 10.5 12 15l4.5-4.5"/><path d="M5 19.5h14"/>"#;
/// An arrow out of a door: sign out (the sign-in icon, mirrored).
const EXIT_ICON: &str =
    r#"<path d="M14 4H5.5v16H14"/><path d="M10 12h10M16.5 8.5 20 12l-3.5 3.5"/>"#;
/// A bin: delete.
const TRASH_ICON: &str = concat!(
    r#"<path d="M4.5 7h15M9.5 7V4.5h5V7"/><path d="M6.5 7l1 12.5h9l1-12.5"/>"#,
    r#"<path d="M10 11v5M14 11v5"/>"#
);

/// Where "Delete my account" is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum DeleteStep {
    #[default]
    Idle,
    Confirming,
    Deleting,
}

// Book ch. 6 (enums and match): each transition is a plain function from
// one step to the next; a press that makes no sense in a step leaves it as
// it is, so no click order can skip the question.
impl DeleteStep {
    /// "Delete my account" was pressed: ask first.
    pub fn press_delete(self) -> DeleteStep {
        match self {
            DeleteStep::Idle => DeleteStep::Confirming,
            other => other,
        }
    }

    /// "Cancel" on the question: back to the menu. Too late once the
    /// request is on its way.
    pub fn cancel(self) -> DeleteStep {
        match self {
            DeleteStep::Confirming => DeleteStep::Idle,
            other => other,
        }
    }

    /// The question's "Delete account" was pressed: the next step, and
    /// whether to send the delete now. Only the question sends it, and
    /// only once.
    pub fn confirm(self) -> (DeleteStep, bool) {
        match self {
            DeleteStep::Confirming => (DeleteStep::Deleting, true),
            other => (other, false),
        }
    }

    /// The delete did not go through: back to the question, to try again
    /// or cancel.
    pub fn failed(self) -> DeleteStep {
        match self {
            DeleteStep::Deleting => DeleteStep::Confirming,
            other => other,
        }
    }
}

/// What the list of muted and blocked players shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Rows {
    Loading,
    Loaded(Vec<HiddenRow>),
    /// `GET /me/blocks` failed: an error banner in its place.
    Failed,
}

/// The menu's state. The app keeps it, so the debug view can fill it in.
// Book ch. 15 (shared state): each field is a signal, a `Copy` handle to
// one value, so the whole struct is `Copy` and every handler gets its own
// handle to the same state.
#[derive(Debug, Clone, Copy)]
pub struct MenuState {
    pub rows: RwSignal<Rows>,
    pub step: RwSignal<DeleteStep>,
    /// The Fluent key of the error banner, after a call failed.
    pub error: RwSignal<Option<&'static str>>,
    /// A sign out or an undo is on its way: those buttons wait.
    pub busy: RwSignal<bool>,
}

impl MenuState {
    pub fn new() -> MenuState {
        MenuState {
            rows: RwSignal::new(Rows::Loading),
            step: RwSignal::new(DeleteStep::Idle),
            error: RwSignal::new(None),
            busy: RwSignal::new(false),
        }
    }

    /// As the menu opens: nothing loaded, nothing asked.
    pub fn reset(self) {
        self.rows.set(Rows::Loading);
        self.step.set(DeleteStep::Idle);
        self.error.set(None);
        self.busy.set(false);
    }
}

/// Asks the server for the list of muted and blocked players. A 401 means
/// the session is gone: `on_leave` takes the player to the entry screen.
pub fn load_rows(state: MenuState, on_leave: Callback<Notice>) {
    // Book ch. 17 (async): the request runs in the background; the menu
    // shows "Loading…" (or the old list) until it answers.
    spawn_local(async move {
        match api::get_blocks(&api_base(SERVER_URL)).await {
            Ok(rows) => state.rows.set(Rows::Loaded(rows)),
            Err(ApiError::Status(401)) => on_leave.run(Notice::Expired),
            Err(_) => state.rows.set(Rows::Failed),
        }
    });
}

/// The name a row shows, or `unnamed` for an account with no name yet.
pub fn shown_name(row: &HiddenRow, unnamed: &str) -> String {
    row.name.clone().unwrap_or_else(|| unnamed.to_string())
}

/// The notice after an undo went through, as from the player card.
pub fn undo_toast(row: &HiddenRow, unnamed: &str) -> Toast {
    let name = shown_name(row, unnamed);
    match row.kind {
        HiddenKind::Mute => Toast::Unmuted(name),
        HiddenKind::Block => Toast::Unblocked(name),
    }
}

/// The Fluent keys of a row's undo button: its short text, and its full
/// label with the name (for screen readers), the card's own.
pub fn undo_keys(kind: HiddenKind) -> (&'static str, &'static str) {
    match kind {
        HiddenKind::Mute => ("account-undo-mute", "action-unmute"),
        HiddenKind::Block => ("account-undo-block", "action-unblock"),
    }
}

/// The Fluent key of a row's kind.
pub fn kind_key(kind: HiddenKind) -> &'static str {
    match kind {
        HiddenKind::Mute => "account-kind-mute",
        HiddenKind::Block => "account-kind-block",
    }
}

/// The HUD button that opens the menu: an icon and the signed-in name.
#[component]
pub fn AccountButton(lang: RwSignal<Lang>, name: String, on_open: Callback<()>) -> impl IntoView {
    let label = {
        let name = name.clone();
        move || t_text(lang.get(), "account-button", &[("name", &name)])
    };
    view! {
        <button class="acct" type="button" aria-haspopup="dialog" aria-label=label
            on:click=move |_| on_open.run(())>
            <Icon paths=PERSON_ICON />
            <span>{name}</span>
        </button>
    }
}

/// The account menu, over a dark veil: a window in the middle on a wide
/// screen, a sheet at the bottom on a phone. `on_leave` reloads to the
/// entry screen with its notice; `on_toast` shows the undo notices.
#[component]
pub fn AccountMenu(
    lang: RwSignal<Lang>,
    name: String,
    state: MenuState,
    wide: bool,
    on_close: Callback<()>,
    on_leave: Callback<Notice>,
    on_toast: Callback<Toast>,
) -> impl IntoView {
    // Book ch. 13 (closures): these capture only signals and callbacks,
    // which are `Copy`, so each closure is `Copy` too and can be handed
    // to several buttons.
    let fail = move |error: ApiError, key: &'static str| {
        if error == ApiError::Status(401) {
            on_leave.run(Notice::Expired);
        } else {
            state.error.set(Some(key));
        }
    };
    let deleting = move || state.step.get() == DeleteStep::Deleting;
    // The veil and the close button close the menu, except while the
    // delete is on its way; on the question they go back to the menu.
    let close = move || match state.step.get_untracked() {
        DeleteStep::Idle => on_close.run(()),
        DeleteStep::Confirming => state.step.update(|s| *s = s.cancel()),
        DeleteStep::Deleting => {}
    };
    let sign_out = move |_| {
        if state.busy.get_untracked() {
            return;
        }
        state.busy.set(true);
        state.error.set(None);
        spawn_local(async move {
            match api::sign_out(&api_base(SERVER_URL)).await {
                Ok(()) => on_leave.run(Notice::SignedOut),
                Err(error) => {
                    state.busy.set(false);
                    fail(error, "account-error-sign-out");
                }
            }
        });
    };
    let press_delete = move |_| {
        state.error.set(None);
        state.step.update(|s| *s = s.press_delete());
    };
    let confirm = move |_| {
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
                    fail(error, "account-error-delete");
                }
            }
        });
    };
    let undo = move |row: HiddenRow| {
        let Some(url) = remove_block_url(&api_base(SERVER_URL), &row.handle) else {
            return;
        };
        state.busy.set(true);
        state.error.set(None);
        spawn_local(async move {
            let result = api::remove_block(&url).await;
            state.busy.set(false);
            match result {
                Ok(()) => {
                    on_toast.run(undo_toast(
                        &row,
                        &t(lang.get_untracked(), "account-no-name"),
                    ));
                    load_rows(state, on_leave);
                }
                // Already undone (in another tab): the list was old.
                Err(ApiError::Status(404)) => load_rows(state, on_leave),
                Err(error) => fail(error, "account-error-undo"),
            }
        });
    };

    let row_view = move |row: HiddenRow| {
        let kind = row.kind;
        let (short, long) = undo_keys(kind);
        let shown = row.name.clone();
        let name = move || {
            shown
                .clone()
                .unwrap_or_else(|| t(lang.get(), "account-no-name"))
        };
        let label = {
            let row = row.clone();
            move || {
                let lang = lang.get();
                let name = shown_name(&row, &t(lang, "account-no-name"));
                t_text(lang, long, &[("name", &name)])
            }
        };
        view! {
            <li>
                <span class="nm">{name}</span>
                <span class="chip" class:block={kind == HiddenKind::Block}>
                    {move || t(lang.get(), kind_key(kind))}
                </span>
                <button type="button" class="btn ghost" aria-label=label
                    disabled=move || state.busy.get() on:click=move |_| undo(row.clone())>
                    {move || t(lang.get(), short)}
                </button>
            </li>
        }
    };
    // Book ch. 6 (match with a guard): the empty list gets its own arm
    // before the general one.
    let rows_view = move || match state.rows.get() {
        Rows::Loading => {
            view! { <p class="empty">{move || t(lang.get(), "account-hidden-loading")}</p> }
                .into_any()
        }
        Rows::Failed => {
            view! { <Banner lang=lang key="account-error-list" info=false /> }.into_any()
        }
        Rows::Loaded(rows) if rows.is_empty() => {
            view! { <p class="empty">{move || t(lang.get(), "account-hidden-empty")}</p> }
                .into_any()
        }
        Rows::Loaded(rows) => view! {
            <ul class="hl">{rows.into_iter().map(row_view).collect_view()}</ul>
        }
        .into_any(),
    };
    let error_view = move || {
        state
            .error
            .get()
            .map(|key| view! { <Banner lang=lang key=key info=false /> })
    };
    let close_button = move || {
        view! {
            <button class="icon-btn" type="button" disabled=deleting
                aria-label=move || t(lang.get(), "dialog-close") on:click=move |_| close()>
                <Icon paths=CLOSE_ICON />
            </button>
        }
    };
    let menu = move || {
        let name = name.clone();
        view! {
            <div class="dh">
                <span class="acct-ic"><Icon paths=PERSON_ICON /></span>
                <h3 id="acct-title">{name}</h3>
                {close_button()}
            </div>
            {error_view}
            <div class="acts">
                // A plain link: the answer is a file to save, so the game
                // stays open (`Content-Disposition: attachment`).
                <a href=export_url(&api_base(SERVER_URL)) download="">
                    <Icon paths=DOWNLOAD_ICON />
                    <span>{move || t(lang.get(), "account-export")}</span>
                </a>
            </div>
            <h4>{move || t(lang.get(), "account-hidden-title")}</h4>
            {rows_view}
            <div class="acts sep">
                <button type="button" disabled=move || state.busy.get() on:click=sign_out>
                    <Icon paths=EXIT_ICON />
                    <span>{move || t(lang.get(), "account-sign-out")}</span>
                </button>
                <button type="button" class="danger" on:click=press_delete>
                    <Icon paths=TRASH_ICON />
                    <span>{move || t(lang.get(), "account-delete")}</span>
                </button>
            </div>
            <nav class="links">
                <a href="#privacy">{move || t(lang.get(), "link-privacy")}</a>
                <span aria-hidden="true">"·"</span>
                <a href="#terms">{move || t(lang.get(), "link-terms")}</a>
            </nav>
        }
    };
    let question = move || {
        view! {
            <div class="dh">
                <h3 id="acct-title">{move || t(lang.get(), "account-delete-title")}</h3>
                {close_button()}
            </div>
            <p class="sub">{move || t(lang.get(), "account-delete-warning")}</p>
            <p class="fine">{move || t(lang.get(), "account-delete-backups")}</p>
            {error_view}
            <div class="row-btns">
                <button type="button" class="btn ghost" disabled=deleting
                    on:click=move |_| state.step.update(|s| *s = s.cancel())>
                    {move || t(lang.get(), "dialog-cancel")}
                </button>
                <button type="button" class="btn danger" disabled=deleting on:click=confirm>
                    {move || {
                        let key = if deleting() {
                            "account-deleting"
                        } else {
                            "account-delete-confirm"
                        };
                        t(lang.get(), key)
                    }}
                </button>
            </div>
        }
    };
    // Rebuilt only when the menu and the question swap, not on each step.
    let asking = Memo::new(move |_| state.step.get() != DeleteStep::Idle);
    view! {
        <div class="scrim" on:click=move |_| close()></div>
        <div class="dlg acct-menu" class:sheetpop=!wide role="dialog" aria-modal="true"
            aria-labelledby="acct-title">
            {move || if asking.get() { question().into_any() } else { menu().into_any() }}
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::api::blocks_answer;

    #[test]
    fn delete_needs_second_confirmation() {
        // The first press only asks.
        let step = DeleteStep::Idle.press_delete();
        assert_eq!(step, DeleteStep::Confirming);
        // Confirming from anywhere else sends nothing.
        assert_eq!(DeleteStep::Idle.confirm(), (DeleteStep::Idle, false));
        // Only the confirm from the confirmation step sends the delete.
        let (step, send) = step.confirm();
        assert_eq!((step, send), (DeleteStep::Deleting, true));
        // A second confirm while it is on its way sends nothing more.
        assert_eq!(step.confirm(), (DeleteStep::Deleting, false));
        // Pressing delete again while deleting changes nothing.
        assert_eq!(step.press_delete(), DeleteStep::Deleting);
        // Cancel returns to the menu.
        assert_eq!(DeleteStep::Confirming.cancel(), DeleteStep::Idle);
        // A failed delete returns to the question, to retry or cancel.
        assert_eq!(step.failed(), DeleteStep::Confirming);
        assert_eq!(DeleteStep::Idle.failed(), DeleteStep::Idle);
    }

    #[test]
    fn menu_lists_hidden_players() {
        // An `id` the server might add one day is dropped on the way in.
        let body = r#"[
            {"name":"Gabi","kind":"mute","handle":"0a1b2c3d-0000-4abc-8def-00112233aabb","id":4242},
            {"name":"Duda","kind":"block","handle":"1a1b2c3d-0000-4abc-8def-00112233aabb"},
            {"name":null,"kind":"mute","handle":"2a1b2c3d-0000-4abc-8def-00112233aabb","account_id":77}
        ]"#;
        let rows = blocks_answer(200, body).expect("rows");
        let shown: Vec<(Option<&str>, HiddenKind)> =
            rows.iter().map(|r| (r.name.as_deref(), r.kind)).collect();
        assert_eq!(
            shown,
            vec![
                (Some("Gabi"), HiddenKind::Mute),
                (Some("Duda"), HiddenKind::Block),
                (None, HiddenKind::Mute),
            ]
        );
        let kept = format!("{rows:?}");
        assert!(!kept.contains("4242") && !kept.contains("77"), "{kept}");
        assert_eq!(kind_key(HiddenKind::Mute), "account-kind-mute");
        assert_eq!(kind_key(HiddenKind::Block), "account-kind-block");
        // The undo notices name the player, or say the account has none.
        assert_eq!(
            undo_toast(&rows[0], "?"),
            Toast::Unmuted("Gabi".to_string())
        );
        assert_eq!(
            undo_toast(&rows[1], "?"),
            Toast::Unblocked("Duda".to_string())
        );
        assert_eq!(shown_name(&rows[2], "Unnamed"), "Unnamed");
        // The empty list, and answers that are not a list.
        assert_eq!(blocks_answer(200, "[]"), Ok(Vec::<HiddenRow>::new()));
        assert_eq!(
            blocks_answer(200, "<html>"),
            Err(crate::api::ApiError::BadBody)
        );
        assert_eq!(
            blocks_answer(401, ""),
            Err(crate::api::ApiError::Status(401))
        );
    }

    /// The privacy policy points to the menu by its labels, word for word.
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
}
