//! The account button of the HUD, which opens the profile (`ui/profile`).
//! Accounts only: a guest has no button and no profile. It shows the first
//! letter of the player's name and is called "Open your account", the way
//! the privacy policy and the terms describe.

use lambdaria_shared::protocol::{PlayerId, PlayerView};
use leptos::html;
use leptos::prelude::*;

use crate::i18n::{Lang, t};
use crate::ui::icon::{Glyph, Icon};
use crate::ui::parts::Badge;

/// The signed-in account, as its profile shows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Account {
    /// The display name in the game.
    pub name: String,
    /// The user name at GitHub, for "via GitHub · @login".
    pub login: String,
}

impl Account {
    /// The name the server gives the player `you` among the `players` of a
    /// room, if it is not the one here: a moderator reset it while they
    /// played (M9 Task 15).
    pub fn new_name(&self, you: PlayerId, players: &[PlayerView]) -> Option<String> {
        let mine = players.iter().find(|player| player.id == you)?;
        (mine.name != self.name).then(|| mine.name.clone())
    }
}

/// Whose button the HUD shows, by name. A guest has none, and with it no way
/// to the profile.
pub fn button_owner(account: Option<&Account>) -> Option<String> {
    account.map(|account| account.name.clone())
}

/// The way of an account to its profile, and in it to the appearance editor:
/// its button. A guest gets nothing here.
#[component]
pub fn AccountMenu(
    lang: RwSignal<Lang>,
    account: RwSignal<Option<Account>>,
    open: Signal<bool>,
    on_open: Callback<()>,
    button: NodeRef<html::Button>,
    news: Signal<u32>,
) -> impl IntoView {
    move || {
        let name = account.with(|account| button_owner(account.as_ref()))?;
        Some(view! {
            <AccountButton lang=lang name=name open=open on_open=on_open button=button news=news />
        })
    }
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

/// What a screen reader says for the button: the mark has no name of its own.
fn button_name(lang: Lang, news: u32) -> String {
    let name = t(lang, "account-open");
    if news == 0 {
        return name;
    }
    format!("{name}. {}", t(lang, "my-reports-news"))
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
    /// Answers to the player's reports not read yet (M9 Task 14).
    #[prop(optional, into)]
    news: Signal<u32>,
) -> impl IntoView {
    view! {
        <button class="acct" type="button" node_ref=button aria-haspopup="dialog"
            aria-expanded=move || open.get().to_string()
            aria-label=move || button_name(lang.get(), news.get())
            title=move || t(lang.get(), "account-title")
            on:click=move |_| on_open.run(())>
            <Avatar name=name />
            {move || (news.get() > 0).then(|| view! { <Badge>{news.get()}</Badge> })}
        </button>
    }
}

#[cfg(test)]
mod tests {
    use lambdaria_shared::protocol::{Look, TilePos};

    use super::*;
    use crate::css;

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
    fn a_name_reset_while_playing_is_the_accounts_new_name() {
        let player = |id: u32, name: &str| PlayerView {
            id: PlayerId(id),
            name: name.to_string(),
            look: Look {
                hair: 0,
                hair_color: 0,
                skin: 0,
                shirt: 0,
                cap: false,
                glasses: false,
                beard: false,
            },
            pos: TilePos { x: 1, y: 1 },
            seat: None,
            studying: None,
        };
        let account = Account {
            name: "Ana".to_string(),
            login: "ana-dev".to_string(),
        };
        let players = [player(1, "Bia"), player(2, "Panda 42")];
        assert_eq!(
            account.new_name(PlayerId(2), &players).as_deref(),
            Some("Panda 42")
        );
        assert_eq!(account.new_name(PlayerId(2), &[player(2, "Ana")]), None);
        assert_eq!(account.new_name(PlayerId(3), &players), None);
    }

    /// No button, so no profile and no appearance editor.
    #[test]
    fn a_guest_has_no_account_button() {
        assert_eq!(button_owner(None), None);
        let account = Account {
            name: "Ana".to_string(),
            login: "ana-dev".to_string(),
        };
        assert_eq!(button_owner(Some(&account)).as_deref(), Some("Ana"));
        let html = |account| {
            let owner = Owner::new();
            owner.set();
            view! {
                <AccountMenu lang=RwSignal::new(Lang::En) account=RwSignal::new(account)
                    open=Signal::derive(|| false) on_open=Callback::new(|()| ())
                    button=NodeRef::new() news=Signal::derive(|| 0) />
            }
            .to_html()
        };
        let guest = html(None);
        assert!(!guest.contains("<button"), "{guest}");
        assert!(html(Some(account)).contains("<button"));
        // What opens the profile is given to this button and to nothing else.
        let app = css::code("src/app.rs");
        let (_, menu) = app.split_once("<AccountMenu ").expect("the button");
        let (menu, _) = menu.split_once("/>").expect("its end");
        assert!(menu.contains("on_open=open_profile"), "{menu}");
        let uses = app.matches("open_profile").count();
        assert_eq!(uses, 2, "where it is made, and the button");
    }

    #[test]
    fn the_button_says_that_a_report_was_answered() {
        let owner = Owner::new();
        owner.set();
        let html = |news: u32| {
            view! {
                <AccountButton lang=RwSignal::new(Lang::En) name="lia".to_string()
                    open=Signal::derive(|| false) on_open=Callback::new(|()| ())
                    button=NodeRef::new() news=Signal::derive(move || news) />
            }
            .to_html()
        };
        assert!(!html(0).contains("ui-badge"), "{}", html(0));
        assert!(html(2).contains("ui-badge"), "{}", html(2));
        // The mark is not told by the colour, nor to the eye alone.
        let name = button_name(Lang::En, 2);
        assert!(name.starts_with(&t(Lang::En, "account-open")), "{name}");
        assert!(name.contains("There is a new answer"), "{name}");
        assert_eq!(button_name(Lang::En, 0), t(Lang::En, "account-open"));
    }

    #[test]
    fn avatar_shows_the_initial_or_a_person() {
        let html = |name: &str| view! { <Avatar name=name.to_string() /> }.to_html();
        assert!(html("lia").contains(">L<"));
        assert!(html("  ").contains("<svg"));
    }
}
