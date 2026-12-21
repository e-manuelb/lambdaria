//! The player card (M2 Task 17): a tap on another player opens it, as in
//! the approved reference `chat-ui.html` (`?card=`) and, for a blocked
//! player and for a guest, `accounts-extra.html` (`?card=&blocked=`,
//! `?chatState=guest&card=`). Beside the player on a wide screen, a sheet
//! at the bottom on a phone: a 1:1 portrait, the name, where they are, and
//! Mute, Block and Report. A guest may only mute, for this visit, and is
//! shown the way to sign in.
//!
//! Which actions it offers is [`card_model`], plain Rust tested on the
//! host.

use std::rc::Rc;

use lambdaria_shared::build::BuildProfile;
use lambdaria_shared::protocol::Look;
use leptos::html::{Canvas, Div};
use leptos::prelude::*;
use web_sys::HtmlCanvasElement;

use crate::build_profile::Whose;
use crate::i18n::{Lang, t, t_text};
use crate::safety::{Ask, Standing};
use crate::ui::build_profile::build_section;
use crate::ui::{Anchor, Picked, place_beside};

/// One action of the card or of the message menu.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    Mute,
    /// A guest's mute, for this visit only.
    MuteVisit,
    Unmute,
    Block,
    Unblock,
    /// Report the player (card) or the message (menu).
    Report,
}

impl Action {
    /// What the action asks the server, or `None` for the report, which
    /// opens its dialog first.
    pub fn ask(self) -> Option<Ask> {
        match self {
            Action::Mute | Action::MuteVisit => Some(Ask::Mute),
            Action::Unmute => Some(Ask::Unmute),
            Action::Block => Some(Ask::Block),
            Action::Unblock => Some(Ask::Unblock),
            Action::Report => None,
        }
    }

    /// The Fluent key of its label; `menu` for the message menu, whose
    /// report is about the message.
    pub fn key(self, menu: bool) -> &'static str {
        match self {
            Action::Mute => "action-mute",
            Action::MuteVisit => "action-mute-visit",
            Action::Unmute => "action-unmute",
            Action::Block => "action-block",
            Action::Unblock => "action-unblock",
            Action::Report if menu => "action-report-message",
            Action::Report => "action-report-player",
        }
    }
}

/// What a card shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CardModel {
    /// The actions, top to bottom.
    pub actions: Vec<Action>,
    /// A blocked player: the portrait dimmed, the note "You blocked …"
    /// and Unblock as the main button.
    pub blocked: bool,
    /// A guest: the note that blocking and reporting need an account, and
    /// the Sign in button.
    pub sign_in: bool,
}

/// The card of a player you see as `standing`, for a guest or an account.
pub fn card_model(guest: bool, standing: Standing) -> CardModel {
    // Book ch. 6 (match on a tuple): one arm per case the card can be in;
    // the compiler checks that every pair is covered.
    let (actions, blocked) = match (guest, standing) {
        // A guest has no account to block or report from (ADR 027).
        (true, Standing::Heard) => (vec![Action::MuteVisit], false),
        (true, _) => (vec![Action::Unmute], false),
        (false, Standing::Heard) => (vec![Action::Mute, Action::Block, Action::Report], false),
        (false, Standing::Muted) => (vec![Action::Unmute, Action::Block, Action::Report], false),
        (false, Standing::Blocked) => (vec![Action::Unblock, Action::Report], true),
        (false, Standing::Hidden) => (vec![Action::Unmute, Action::Unblock, Action::Report], false),
    };
    CardModel {
        actions,
        blocked,
        sign_in: guest,
    }
}

/// The portrait's size in CSS pixels: the character at 1:1, as on the
/// map, standing in a frame (reference `portrait()`).
const PORTRAIT_W: u32 = 48;
const PORTRAIT_H: u32 = 72;

/// Draws a character's portrait into a canvas of a size in CSS pixels, at
/// a whole-number zoom: the scene does it, since it holds the character
/// pictures (`Scene::draw_portrait`).
// Book ch. 15 (`Rc`): the card keeps the drawing closure while it is
// open; `Rc<dyn Fn>` shares one closure without copying what it captured.
pub type DrawPortrait = Rc<dyn Fn(&HtmlCanvasElement, &Look, (u32, u32), u32)>;

/// The outline icons of the actions (24 × 24, drawn for Lambdaria in the
/// reference), as SVG paths.
fn icon_paths(action: Action) -> &'static str {
    match action {
        Action::Mute | Action::MuteVisit => {
            r#"<path d="M4 9.5h3.5L12 6v12l-4.5-3.5H4z"/><path d="M16 9.5l5 5M21 9.5l-5 5"/>"#
        }
        Action::Unmute => {
            r#"<path d="M4 9.5h3.5L12 6v12l-4.5-3.5H4z"/><path d="M15.5 9a4 4 0 0 1 0 6M18 6.5a7.5 7.5 0 0 1 0 11"/>"#
        }
        Action::Block | Action::Unblock => {
            r#"<circle cx="12" cy="12" r="8"/><path d="M6.5 6.5l11 11"/>"#
        }
        Action::Report => r#"<path d="M6 21V4"/><path d="M6 4.5h11l-2.5 4 2.5 4H6"/>"#,
    }
}

/// An outline icon from its SVG paths.
#[component]
pub fn Icon(paths: &'static str) -> impl IntoView {
    view! {
        <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"
            stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" inner_html=paths>
        </svg>
    }
}

/// The close cross.
pub const CLOSE_ICON: &str = r#"<path d="M6 6l12 12M18 6 6 18"/>"#;
/// "Enter": an arrow into a door, on the Sign in button.
pub const ENTER_ICON: &str =
    r#"<path d="M10 4h8.5v16H10"/><path d="M4 12h10M10.5 8.5 14 12l-3.5 3.5"/>"#;

/// The list of actions, one 44 px row each; the report in coral.
#[component]
pub fn Actions(
    lang: RwSignal<Lang>,
    name: String,
    actions: Vec<Action>,
    /// The message menu's labels (its report is about the message).
    menu: bool,
    on_action: Callback<Action>,
) -> impl IntoView {
    // Book ch. 13 (iterators and closures): each action becomes a button;
    // the closure moved into `on:click` keeps its own copy of the action.
    let rows = actions
        .into_iter()
        .map(|action| {
            let name = name.clone();
            view! {
                <button role="menuitem" type="button" class:danger={action == Action::Report}
                    on:click=move |_| on_action.run(action)>
                    <Icon paths=icon_paths(action) />
                    <span>{move || t_text(lang.get(), action.key(menu), &[("name", &name)])}</span>
                </button>
            }
        })
        .collect_view();
    view! { <div class="acts" role="menu">{rows}</div> }
}

/// What a guest sees instead of Block and Report: why, and Sign in.
#[component]
pub fn GuestNote(lang: RwSignal<Lang>, on_sign_in: Callback<()>) -> impl IntoView {
    view! {
        <div class="gnote">
            <p>{move || t(lang.get(), "guest-card-note")}</p>
            <button type="button" class="btn primary" on:click=move |_| on_sign_in.run(())>
                <Icon paths=ENTER_ICON />
                <span>{move || t(lang.get(), "chat-guest-sign-in")}</span>
            </button>
        </div>
    }
}

/// Puts the card or menu in `node` beside `anchor` once it is drawn and
/// its size is known; on a phone the CSS makes it a sheet instead.
pub fn place_pop(node: NodeRef<Div>, anchor: Anchor, wide: bool) {
    if !wide {
        return;
    }
    Effect::new(move |_| {
        if let Some(el) = node.get() {
            place_at(el, anchor);
        }
    });
}

/// Moves the card or menu `el` beside `anchor`, once the browser laid it
/// out (so its size is real).
fn place_at(el: web_sys::HtmlDivElement, anchor: Anchor) {
    request_animation_frame(move || {
        let size = (f64::from(el.offset_width()), f64::from(el.offset_height()));
        let view = (
            window()
                .inner_width()
                .ok()
                .and_then(|v| v.as_f64())
                .unwrap_or(0.0),
            window()
                .inner_height()
                .ok()
                .and_then(|v| v.as_f64())
                .unwrap_or(0.0),
        );
        let (x, y) = place_beside(anchor, size, view);
        let _ = el.set_attribute("style", &format!("left:{x}px;top:{y}px"));
    });
}

/// "At JVM Island": where the card says you both are.
pub fn card_where(lang: Lang, place: &str) -> String {
    t_text(lang, "card-where", &[("place", place)])
}

/// The player card.
#[component]
pub fn PlayerCard(
    lang: RwSignal<Lang>,
    picked: Picked,
    /// The place you are both in, as the minimap names it ("JVM Island"),
    /// for "At JVM Island".
    place: Signal<String>,
    /// What it offers, as you see the player now.
    model: Signal<CardModel>,
    wide: bool,
    portrait: DrawPortrait,
    on_action: Callback<Action>,
    on_sign_in: Callback<()>,
    on_close: Callback<()>,
    /// The player's build-mode profile (M4.5 Task 11), from
    /// `GET /build/profile/{handle}`; `None` for a guest, while it loads,
    /// or when there is none.
    profile: Signal<Option<BuildProfile>>,
) -> impl IntoView {
    let node = NodeRef::<Div>::new();
    let canvas = NodeRef::<Canvas>::new();
    place_pop(node, picked.anchor, wide);
    // The profile arrives after the card opened and makes it taller, so
    // the card is placed again to stay on screen.
    let anchor = picked.anchor;
    if wide {
        Effect::new(move |_| {
            profile.track();
            if let Some(el) = node.get_untracked() {
                place_at(el, anchor);
            }
        });
    }
    let look = picked.look;
    Effect::new(move |_| {
        if let Some(canvas) = canvas.get() {
            portrait(&canvas, &look, (PORTRAIT_W, PORTRAIT_H), 1);
        }
    });
    let name = picked.name;
    // Book ch. 13 (closures): `with` reads the label in place, so the
    // card follows the place after any trip or door.
    let where_ = move || place.with(|p| card_where(lang.get(), p));
    // Book ch. 6 (match on the model): a blocked player's card has its own
    // layout; the others list their actions, plus Sign in for a guest.
    let body = {
        let name = name.clone();
        move || {
            let m = model.get();
            let name = name.clone();
            if m.blocked {
                let report: Vec<Action> = m
                    .actions
                    .iter()
                    .copied()
                    .filter(|a| *a != Action::Unblock)
                    .collect();
                let unblock_name = name.clone();
                let note_name = name.clone();
                view! {
                    <p class="bnote">
                        <Icon paths=icon_paths(Action::Block) />
                        <span>{move || t_text(lang.get(), "card-blocked-note", &[("name", &note_name)])}</span>
                    </p>
                    <div class="cbtn">
                        <button type="button" class="btn primary"
                            on:click=move |_| on_action.run(Action::Unblock)>
                            {move || t_text(lang.get(), Action::Unblock.key(false), &[("name", &unblock_name)])}
                        </button>
                    </div>
                    <Actions lang=lang name=name actions=report menu=false on_action=on_action />
                }
                .into_any()
            } else {
                view! {
                    <Actions lang=lang name=name actions=m.actions menu=false on_action=on_action />
                    {m.sign_in.then(|| view! { <GuestNote lang=lang on_sign_in=on_sign_in /> })}
                }
                .into_any()
            }
        }
    };
    let blocked = move || model.with(|m| m.blocked);
    view! {
        <div class="pop card" class:sheetpop=!wide role="dialog" aria-label=name.clone()
            node_ref=node style=wide.then_some("visibility:hidden")>
            <div class="card-top">
                <div class="pf" class:dim=blocked>
                    <canvas class="portrait" node_ref=canvas
                        style=format!("width:{PORTRAIT_W}px;height:{PORTRAIT_H}px")></canvas>
                </div>
                <div class="who">
                    <h3>{name.clone()}</h3>
                    <p>{where_}</p>
                </div>
                <button class="icon-btn" type="button"
                    aria-label=move || t(lang.get(), "dialog-close")
                    on:click=move |_| on_close.run(())>
                    <Icon paths=CLOSE_ICON />
                </button>
            </div>
            // A blocked player's card shows nothing of theirs but the name.
            {move || {
                let profile = profile.get().filter(|_| !blocked());
                build_section(lang.get(), profile.as_ref(), Whose::Other)
            }}
            {body}
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::{minimap_room, place_label};
    use lambdaria_shared::protocol::RoomKind;

    // Book ch. 11 (tests): the card names the place the minimap names,
    // not the scene's map kind (on an island the scene draws a "plaza").
    #[test]
    fn card_names_the_island_you_are_both_on() {
        let island = minimap_room(RoomKind::Plaza, true, true);
        let place = place_label(Lang::En, island, Some("JVM"));
        assert_eq!(card_where(Lang::En, &place), "At JVM Island");
        let place = place_label(Lang::Pt, island, Some("JVM"));
        assert_eq!(card_where(Lang::Pt, &place), "Na Ilha JVM");
        let plaza = place_label(Lang::En, RoomKind::Plaza, None);
        assert_eq!(card_where(Lang::En, &plaza), "At Lambda Plaza");
    }

    #[test]
    fn guest_card_has_mute_only() {
        let card = card_model(true, Standing::Heard);
        assert_eq!(card.actions, vec![Action::MuteVisit]);
        assert!(card.sign_in, "the way to sign in instead");
        assert!(!card.blocked);
        // Muted for the visit: the same card unmutes.
        let card = card_model(true, Standing::Muted);
        assert_eq!(card.actions, vec![Action::Unmute]);
        assert!(card.sign_in);
        // Never block or report, whatever the server hides.
        for standing in [Standing::Blocked, Standing::Hidden] {
            let card = card_model(true, standing);
            assert!(
                card.actions
                    .iter()
                    .all(|a| matches!(a, Action::MuteVisit | Action::Unmute)),
                "{standing:?}"
            );
        }
    }

    #[test]
    fn account_cards() {
        let card = card_model(false, Standing::Heard);
        assert_eq!(
            card.actions,
            vec![Action::Mute, Action::Block, Action::Report]
        );
        assert!(!card.sign_in && !card.blocked);
        assert_eq!(
            card_model(false, Standing::Muted).actions,
            vec![Action::Unmute, Action::Block, Action::Report]
        );
        // Blocked (Task 1's card): Unblock and Report, no Mute.
        let card = card_model(false, Standing::Blocked);
        assert!(card.blocked);
        assert_eq!(card.actions, vec![Action::Unblock, Action::Report]);
        // Hidden for a reason this tab never saw: both ways back.
        assert_eq!(
            card_model(false, Standing::Hidden).actions,
            vec![Action::Unmute, Action::Unblock, Action::Report]
        );
    }

    #[test]
    fn action_keys_and_asks() {
        assert_eq!(Action::Report.key(false), "action-report-player");
        assert_eq!(Action::Report.key(true), "action-report-message");
        assert_eq!(Action::MuteVisit.ask(), Some(Ask::Mute));
        assert_eq!(Action::Report.ask(), None);
    }
}
