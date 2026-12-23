//! The player card (M2 Task 17, redrawn in M4.6 Task 7): a tap on another
//! player opens it, beside them on a wide screen and at the bottom on a
//! phone. It has the portrait, the name, where they are, what they earned
//! with their project, "Wave to ..." as the main button, and Mute, Block
//! and Report. A guest may only wave and mute, for this visit, and is shown
//! the way to sign in.
//!
//! The look is `styles/card.css`. The menu of a chat line
//! (`message_menu.rs`) shares `Action`, `Actions` and `GuestNote`, and still
//! has the older look.
//!
//! Which actions it offers is [`card_model`], plain Rust tested on the
//! host.

use std::rc::Rc;

use lambdaria_shared::build::BuildProfile;
use lambdaria_shared::protocol::Look;
use leptos::html::{Canvas, Div};
use leptos::prelude::*;
use web_sys::HtmlCanvasElement;

use crate::i18n::{Lang, t, t_text};
use crate::render::topdown::sprite::{SPRITE_H, SPRITE_W};
use crate::safety::{Ask, Standing};
use crate::ui::build_profile::card_build_section;
use crate::ui::icon::Icon as Pixels;
use crate::ui::parts::{Button, ButtonKind, IconButton, Panel};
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

    /// The Fluent key of the short label on the card's button. The whole
    /// one (`key`), with the player's name, is what a screen reader says;
    /// it starts with the same words.
    fn short_key(self) -> &'static str {
        match self {
            Action::Mute | Action::MuteVisit => "card-mute",
            Action::Unmute => "card-unmute",
            Action::Block => "card-block",
            Action::Unblock => "card-unblock",
            Action::Report => "card-report",
        }
    }

    /// The icon on the card's button.
    fn icon(self) -> Pixels {
        match self {
            Action::Mute | Action::MuteVisit => Pixels::Mute,
            Action::Unmute => Pixels::Sound,
            Action::Block | Action::Unblock => Pixels::Block,
            Action::Report => Pixels::Flag,
        }
    }
}

/// "Wave to ..." on the card: `wave` asks for the gesture and says whether
/// it went out. Only then does the card close: a refused press (the pause
/// after the last one, a lost connection) waved to nobody.
// Book ch. 13 (closures): `FnOnce` is a closure run at most once, all this
// needs; the test hands over its own two.
fn wave_and_close(wave: impl FnOnce() -> bool, close: impl FnOnce()) {
    if wave() {
        close();
    }
}

/// What a card shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CardModel {
    /// The actions, in their order.
    pub actions: Vec<Action>,
    /// A blocked player: the portrait dimmed and the note "You blocked …".
    pub blocked: bool,
    /// The wave button. None for a player you blocked, nor for one who may
    /// be blocked: after a reload an account sees both the muted and the
    /// blocked as `Hidden`, and a wave to the blocked reaches nobody.
    pub wave: bool,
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
    // A guest cannot block, so whoever is hidden from one is only muted.
    let wave = guest || matches!(standing, Standing::Heard | Standing::Muted);
    CardModel {
        actions,
        blocked,
        wave,
        sign_in: guest,
    }
}

/// CSS pixels per character pixel of the portrait. The canvas holds the
/// whole character and `.pcard-face` shows its head and shoulders.
const PORTRAIT_ZOOM: u32 = 3;
const PORTRAIT_W: u32 = SPRITE_W.unsigned_abs() * PORTRAIT_ZOOM;
const PORTRAIT_H: u32 = SPRITE_H.unsigned_abs() * PORTRAIT_ZOOM;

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
const ENTER_ICON: &str =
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

/// One of the card's actions: a short label for the eye, the whole one,
/// with the player's name, for a screen reader.
#[component]
fn ActionButton(
    lang: RwSignal<Lang>,
    name: StoredValue<String>,
    action: Action,
    on_action: Callback<Action>,
) -> impl IntoView {
    let kind = match action {
        Action::Report => ButtonKind::Danger,
        _ => ButtonKind::Secondary,
    };
    let whole = move || name.with_value(|n| t_text(lang.get(), action.key(false), &[("name", n)]));
    view! {
        <Button label=Signal::derive(move || t(lang.get(), action.short_key()))
            name=Signal::derive(move || Some(whole())) kind=kind icon=action.icon()
            on_press=Callback::new(move |()| on_action.run(action)) />
    }
}

/// The card's wave button, when the card has one (`CardModel::wave`).
fn wave_button(
    shown: bool,
    label: Signal<String>,
    off: Signal<bool>,
    on_press: Callback<()>,
) -> Option<impl IntoView> {
    // Book ch. 6 (`Option`): `then` runs the closure only when true.
    shown.then(|| {
        view! {
            <Button label kind=ButtonKind::Main icon=Pixels::Wave disabled=off on_press />
        }
    })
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
    /// The HUD's wave button is disabled, so this one is too.
    wave_off: Signal<bool>,
    /// Waves as the HUD's button does; whether the wave went out.
    on_wave: Callback<(), bool>,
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
    let look = picked.look;
    Effect::new(move |_| {
        if let Some(canvas) = canvas.get() {
            portrait(&canvas, &look, (PORTRAIT_W, PORTRAIT_H), PORTRAIT_ZOOM);
        }
    });
    // Whoever else is muted or blocked while the card is open does not
    // change it: a `Memo` passes on only a different model, so the buttons
    // stay, with the focus one of them may have.
    let model = Memo::new(move |_| model.get());
    // The card may grow while it is open: the profile arrives later, and
    // so may the server's answer to an Unblock, which brings the profile
    // and the wave back. So it is placed again, to keep its last buttons
    // on screen.
    let anchor = picked.anchor;
    if wide {
        Effect::new(move |_| {
            profile.track();
            model.track();
            lang.track();
            if let Some(el) = node.get_untracked() {
                place_at(el, anchor);
            }
        });
    }
    let blocked = move || model.with(|m| m.blocked);
    // Book ch. 15 (smart pointers): one name, read by every closure below
    // through a small `Copy` handle instead of a `String` cloned for each.
    let name = StoredValue::new(picked.name);
    let with_name =
        move |key: &'static str| name.with_value(|n| t_text(lang.get(), key, &[("name", n)]));
    // Book ch. 13 (closures): `with` reads the label in place, so the
    // card follows the place after any trip or door.
    let where_ = move || place.with(|p| card_where(lang.get(), p));
    let body = move || {
        let m = model.get();
        // One or two actions take a row each; three share one.
        let rows = m.blocked || m.sign_in;
        // Book ch. 13 (iterators): each action becomes its button.
        let actions = m
            .actions
            .into_iter()
            .map(|action| view! { <ActionButton lang name action on_action /> })
            .collect_view();
        let press = move |()| wave_and_close(|| on_wave.run(()), || on_close.run(()));
        let label = Signal::derive(move || with_name("card-wave"));
        let wave = wave_button(m.wave, label, wave_off, Callback::new(press));
        let note = m
            .blocked
            .then(|| view! { <p class="pcard-note">{move || with_name("card-blocked-note")}</p> });
        let sign_in = m.sign_in.then(|| {
            view! {
                <p class="pcard-note muted">{move || t(lang.get(), "guest-card-note")}</p>
                <Button label=Signal::derive(move || t(lang.get(), "chat-guest-sign-in"))
                    on_press=on_sign_in />
            }
        });
        view! {
            {note}
            {wave}
            <div class="pcard-acts" class:rows=rows>{actions}</div>
            {sign_in}
        }
    };
    view! {
        <div class="pcard" class:sheet=!wide role="dialog" aria-label=name.get_value()
            node_ref=node style=wide.then_some("visibility:hidden")>
            <Panel>
                <div class="pcard-top">
                    <div class="pcard-face" class:dim=blocked>
                        <canvas class="portrait" node_ref=canvas
                            style=format!("width:{PORTRAIT_W}px;height:{PORTRAIT_H}px")></canvas>
                    </div>
                    <div class="pcard-who">
                        <h2 class="ui-title">{name.get_value()}</h2>
                        <p>{where_}</p>
                    </div>
                    <IconButton icon=Pixels::Close
                        label=Signal::derive(move || t(lang.get(), "dialog-close"))
                        on_press=on_close />
                </div>
                <div class="pcard-body ui-scroll">
                    // A blocked player's card shows nothing of theirs but
                    // the name.
                    {move || {
                        let profile = profile.get().filter(|_| !blocked());
                        card_build_section(lang.get(), profile.as_ref())
                    }}
                    {body}
                </div>
            </Panel>
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::{minimap_room, place_label};
    use crate::hud::{GESTURE_GAP_MS, GestureGate, Hud, send_gesture};
    use lambdaria_shared::protocol::{Gesture, RoomKind};
    use std::cell::Cell;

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

    // After a reload a blocked player arrives as `Hidden`, like a muted
    // one, so an account's card offers no wave there.
    #[test]
    fn card_waves_only_at_who_can_see_it() {
        for (guest, standing, wave) in [
            (false, Standing::Heard, true),
            (false, Standing::Muted, true),
            (false, Standing::Blocked, false),
            (false, Standing::Hidden, false),
            // A guest cannot block: hidden is only muted.
            (true, Standing::Heard, true),
            (true, Standing::Muted, true),
            (true, Standing::Hidden, true),
        ] {
            assert_eq!(
                card_model(guest, standing).wave,
                wave,
                "guest: {guest}, {standing:?}"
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

    // The card and the HUD's button hand the same gate to `send_gesture`,
    // as `Scene::gesture` does, so a wave from one pauses the other.
    #[test]
    fn card_wave_obeys_the_gate() {
        // Book ch. 15 (`Rc` and interior mutability): two owners of one
        // gate; the `Cell` inside lets both change it.
        let gate = Rc::new(Cell::new(GestureGate::default()));
        let hud_gate = Rc::clone(&gate);
        let hud = Hud::default();
        let (sent, closed) = (Cell::new(0), Cell::new(0));
        let press = |hud: &Hud, now: f64, online: bool| {
            wave_and_close(
                || {
                    send_gesture(Gesture::Wave, hud, &gate, now, || {
                        sent.set(sent.get() + i32::from(online));
                        online
                    })
                },
                || closed.set(closed.get() + 1),
            );
            (sent.get(), closed.get())
        };
        assert_eq!(press(&hud, 0.0, true), (1, 1), "waves and closes");
        // Too soon: nothing goes out and the card stays.
        assert_eq!(press(&hud, GESTURE_GAP_MS - 1.0, true), (1, 1));
        // The pause over, but the HUD's button is disabled (a door trip).
        let mut off = hud;
        off.wave.disabled = true;
        assert_eq!(press(&off, GESTURE_GAP_MS, true), (1, 1));
        // No connection: the card stays, and no pause begins.
        assert_eq!(press(&hud, GESTURE_GAP_MS, false), (1, 1));
        assert_eq!(press(&hud, GESTURE_GAP_MS + 1.0, true), (2, 2));
        // The other way round: a wave from the HUD holds the card's.
        let later = 10.0 * GESTURE_GAP_MS;
        assert!(send_gesture(Gesture::Wave, &hud, &hud_gate, later, || true));
        assert_eq!(press(&hud, later + 1.0, true), (2, 2));
        assert_eq!(press(&hud, later + GESTURE_GAP_MS, true), (3, 3));
    }

    // What a button shows is part of what a screen reader says, so saying
    // "click Mute" to the computer finds it (WCAG 2.5.3).
    #[test]
    fn wave_button_is_off_with_the_huds_and_gone_when_not_shown() {
        let html = |shown, off: bool| {
            let label = Signal::derive(|| "Wave to Duda".to_string());
            let off = Signal::derive(move || off);
            wave_button(shown, label, off, Callback::new(|()| {})).map(|v| v.to_html())
        };
        let on = html(true, false).expect("a wave button");
        assert!(on.contains("Wave to Duda"), "{on}");
        let off = html(true, true).expect("a wave button");
        assert_ne!(on, off, "the button shows it is off");
        assert!(off.contains("disabled"), "{off}");
        assert!(html(false, false).is_none(), "no button at all");
    }

    #[test]
    fn card_labels_are_part_of_the_accessible_names() {
        for lang in [Lang::Pt, Lang::En] {
            for action in [
                Action::Mute,
                Action::MuteVisit,
                Action::Unmute,
                Action::Block,
                Action::Unblock,
                Action::Report,
            ] {
                let shown = t(lang, action.short_key());
                let said = t_text(lang, action.key(false), &[("name", "Enzo")]);
                assert!(said.contains("Enzo"), "{lang:?} {said}");
                assert!(said.starts_with(&shown), "{lang:?} {shown} in {said}");
            }
        }
    }
}
