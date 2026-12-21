//! The account menu (M2 Task 18), as the approved reference
//! `m2-accounts-extra` draws it (`accounts-extra.html`, `?account` and
//! `?account=delete`): a round button with the player's initial, just
//! below the status panel, opens it (accounts only, never guests). At the
//! top the avatar, the name and "via GitHub · @login"; then the list of
//! blocked and muted players with an undo for each, "Download my data"
//! with what the file holds, the privacy policy and the terms, "Sign out"
//! and, last, "Delete my account". On a wide screen the menu hangs under
//! the button; on a phone it is a sheet at the bottom.
//!
//! "Delete my account" opens its own window with what is deleted, "This
//! cannot be undone." and a box to tick: the delete button stays off
//! until the box is ticked. The rules (the delete steps, the initial) are
//! plain Rust tested on the host; the server checks every request again.

use lambdaria_shared::build::BuildProfile;
use leptos::prelude::*;
use leptos::task::spawn_local;

use crate::api::{self, ApiError, HiddenKind, HiddenRow, api_base, export_url, remove_block_url};
use crate::build_profile::Whose;
use crate::i18n::{Lang, t, t_text};
use crate::net::SERVER_URL;
use crate::ui::build_profile::build_section;
use crate::ui::entry::Notice;
use crate::ui::player_card::{CLOSE_ICON, Icon};
use crate::ui::toast::Toast;
use crate::ui::{Banner, CheckIcon};

/// A head and shoulders: the account, for a name with no letter to show.
const PERSON_ICON: &str =
    r#"<circle cx="12" cy="8.5" r="3.5"/><path d="M5 20c.8-3.8 3.6-6 7-6s6.2 2.2 7 6"/>"#;
/// An arrow down into a tray: download.
const DOWNLOAD_ICON: &str = r#"<path d="M12 4v11M7.5 10.5 12 15l4.5-4.5"/><path d="M5 19.5h14"/>"#;
/// A page with a folded corner: the privacy policy and the terms.
const DOC_ICON: &str =
    r#"<path d="M6 3.5h8.5L18.5 7.5V20.5H6z"/><path d="M14 3.5V8h4.5M9 12h6M9 15.5h6"/>"#;
/// An arrow out of a door: sign out (the sign-in icon, mirrored).
const EXIT_ICON: &str =
    r#"<path d="M14 4H5.5v16H14"/><path d="M10 12h10M16.5 8.5 20 12l-3.5 3.5"/>"#;
/// A bin: delete.
const TRASH_ICON: &str = concat!(
    r#"<path d="M4.5 7h15M9.5 7V4.5h5V7"/><path d="M6.5 7l1 13h9l1-13"/>"#,
    r#"<path d="M10.5 11v5.5M13.5 11v5.5"/>"#
);
/// A warning triangle: "This cannot be undone."
const WARN_ICON: &str = concat!(
    r#"<path d="M12 3.8 21.2 19.5H2.8z"/><path d="M12 9.5v4.8"/>"#,
    r#"<circle cx="12" cy="16.9" r=".9" fill="currentColor" stroke="none"/>"#
);

/// The signed-in account, as the menu shows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Account {
    /// The display name in the game.
    pub name: String,
    /// The user name at GitHub, for "via GitHub · @login".
    pub login: String,
}

/// The letter on the round account button: the name's first character in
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
    /// "Delete my account" in the menu was pressed: ask first, with the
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

    /// "Cancel" on the question: back to the menu. Too late once the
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

/// The Fluent keys of the list of what a deleted account loses, in the
/// reference's order.
pub const DELETE_ITEMS: [&str; 5] = [
    "delete-item-account",
    "delete-item-profile",
    "delete-item-consent",
    "delete-item-lists",
    "delete-item-messages",
];

/// The coral disc with the initial (or the person icon); `big` in the
/// menu's head.
#[component]
fn Avatar(name: String, #[prop(optional)] big: bool) -> impl IntoView {
    let face = match initial(&name) {
        Some(letter) => letter.into_any(),
        None => view! { <Icon paths=PERSON_ICON /> }.into_any(),
    };
    view! { <span class="av" class:big=big aria-hidden="true">{face}</span> }
}

/// The round HUD button that opens the menu, with the player's initial.
#[component]
pub fn AccountButton(
    lang: RwSignal<Lang>,
    name: String,
    /// The menu is open: the ring turns gold.
    open: Signal<bool>,
    on_open: Callback<()>,
) -> impl IntoView {
    view! {
        <button class="acct" type="button" aria-haspopup="dialog"
            aria-expanded=move || open.get().to_string()
            aria-label=move || t(lang.get(), "account-open")
            title=move || t(lang.get(), "account-title")
            on:click=move |_| on_open.run(())>
            <Avatar name=name />
        </button>
    }
}

/// The account menu over a dark veil: hung under the account button on a
/// wide screen, a sheet at the bottom on a phone. "Delete my account"
/// swaps it for the delete window (in the middle, or a sheet).
/// `on_leave` reloads to the entry screen with its notice; `on_toast`
/// shows the undo notices. `profile` is the account's own build-mode
/// profile (M4.5 Task 11), read from its project screen; `None` until
/// that answered.
#[component]
pub fn AccountMenu(
    lang: RwSignal<Lang>,
    account: Account,
    state: MenuState,
    wide: bool,
    profile: Signal<Option<BuildProfile>>,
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
    // delete is on its way; on the delete window they close it.
    let close = move || match state.step.get_untracked() {
        DeleteStep::Idle => on_close.run(()),
        DeleteStep::Confirming { .. } => on_close.run(()),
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
                <span class="ptag" class:blocked={kind == HiddenKind::Block}>
                    {move || t(lang.get(), kind_key(kind))}
                </span>
                <button type="button" class="btn small" aria-label=label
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
            <ul class="blist" aria-labelledby="acct-list">
                {rows.into_iter().map(row_view).collect_view()}
            </ul>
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
        let Account { name, login } = account.clone();
        view! {
            <div class="acc-head">
                <Avatar name=name.clone() big=true />
                <div class="who">
                    <h3 id="acct-title">{name}</h3>
                    <p>{move || t_text(lang.get(), "account-via-github", &[("login", &login)])}</p>
                </div>
                {close_button()}
            </div>
            {error_view}
            <h4 id="acct-list">{move || t(lang.get(), "account-hidden-title")}</h4>
            {rows_view}
            {move || profile.with(|p| build_section(lang.get(), p.as_ref(), Whose::Own))}
            <hr class="sep" />
            <div class="acts">
                // A plain link: the answer is a file to save, so the game
                // stays open (`Content-Disposition: attachment`).
                <a href=export_url(&api_base(SERVER_URL)) download="">
                    <Icon paths=DOWNLOAD_ICON />
                    <span>{move || t(lang.get(), "account-export")}</span>
                </a>
                <p class="xhint">{move || t(lang.get(), "account-export-hint")}</p>
                <a href="#privacy">
                    <Icon paths=DOC_ICON />
                    <span>{move || t(lang.get(), "first-privacy-link")}</span>
                </a>
                <a href="#terms">
                    <Icon paths=DOC_ICON />
                    <span>{move || t(lang.get(), "link-terms")}</span>
                </a>
            </div>
            <hr class="sep" />
            <div class="acts">
                <button type="button" disabled=move || state.busy.get() on:click=sign_out>
                    <Icon paths=EXIT_ICON />
                    <span>{move || t(lang.get(), "account-sign-out")}</span>
                </button>
                <button type="button" class="danger" on:click=press_delete>
                    <Icon paths=TRASH_ICON />
                    <span>{move || t(lang.get(), "account-delete")}</span>
                </button>
            </div>
        }
    };
    let question = move || {
        let items = DELETE_ITEMS
            .iter()
            .map(|key| view! { <li>{move || t(lang.get(), key)}</li> })
            .collect_view();
        view! {
            <div class="dh">
                <h3 id="acct-title">{move || t(lang.get(), "delete-title")}</h3>
                {close_button()}
            </div>
            <p class="sub">{move || t(lang.get(), "delete-lead")}</p>
            <ul class="dlist">{items}</ul>
            <p class="warnline">
                <Icon paths=WARN_ICON />
                <span>{move || t(lang.get(), "delete-cannot-undo")}</span>
            </p>
            <p class="delnote">{move || t(lang.get(), "delete-backups")}</p>
            <label class="chk">
                <input type="checkbox" disabled=deleting
                    prop:checked=move || {
                        matches!(state.step.get(), DeleteStep::Confirming { understood: true })
                            || deleting()
                    }
                    on:change=move |ev| {
                        let on = event_target_checked(&ev);
                        state.step.update(|s| *s = s.set_understood(on));
                    } />
                <span class="box"><CheckIcon /></span>
                <span>{move || t(lang.get(), "delete-confirm")}</span>
            </label>
            {error_view}
            <div class="row-btns del">
                <button type="button" class="btn ghost" disabled=deleting
                    on:click=move |_| state.step.update(|s| *s = s.cancel())>
                    {move || t(lang.get(), "dialog-cancel")}
                </button>
                <button type="button" class="btn danger"
                    disabled=move || !state.step.get().can_confirm() on:click=confirm>
                    {move || {
                        let key = if deleting() { "account-deleting" } else { "account-delete" };
                        t(lang.get(), key)
                    }}
                </button>
            </div>
        }
    };
    // Rebuilt only when the menu and the question swap, not on each step.
    let asking = Memo::new(move |_| state.step.get().asking());
    view! {
        <div class="scrim" on:click=move |_| close()></div>
        <div class="dlg" class:acc=move || !asking.get() class:anchored=move || wide && !asking.get()
            class:sheetpop=!wide role="dialog" aria-modal="true" aria-labelledby="acct-title">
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
    fn menu_head_shows_the_github_login() {
        assert_eq!(
            t_text(Lang::Pt, "account-via-github", &[("login", "lia-dev")]),
            "via GitHub · @lia-dev"
        );
        assert_eq!(
            t(Lang::Pt, "account-export-hint"),
            "Um arquivo JSON com sua conta, configurações, silêncios, bloqueios e suas mensagens."
        );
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
