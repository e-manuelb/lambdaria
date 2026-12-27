//! The player card (M2 Task 17, redrawn in M4.6 Task 7): a tap on another
//! player opens it, beside them on a wide screen and at the bottom on a
//! phone. It has the portrait, the name, where they are, what they earned
//! with their project, "Wave to ..." as the main button, and Mute, Block
//! and Report. A guest may only wave and mute, for this visit, and is shown
//! the way to sign in.
//!
//! The look is `styles/card.css`. The menu of a chat line
//! (`message_menu.rs`) has the same actions, each with its icon and kind.
//!
//! Which actions it offers is [`card_model`], plain Rust tested on the
//! host.

use std::rc::Rc;

use lambdaria_shared::build::BuildProfile;
use lambdaria_shared::protocol::Look;
use leptos::html::{Canvas, Div};
use leptos::prelude::*;
use wasm_bindgen::JsCast;
use wasm_bindgen::closure::Closure;
use web_sys::{HtmlCanvasElement, HtmlElement};

use crate::build_profile::on_card;
use crate::i18n::{Lang, t, t_text};
use crate::render::topdown::sprite::{SPRITE_H, SPRITE_W};
use crate::safety::{Ask, Standing};
use crate::ui::build_profile::card_build_section;
use crate::ui::icon::Icon as Pixels;
use crate::ui::parts::{Button, ButtonKind, IconButton, Panel};
use crate::ui::sanction::guest_text;
use crate::ui::{Anchor, Picked, place_beside};

/// One action of the card or of the message menu.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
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

    /// The icon on its button.
    pub fn icon(self) -> Pixels {
        match self {
            Action::Mute | Action::MuteVisit => Pixels::Mute,
            Action::Unmute => Pixels::Sound,
            Action::Block | Action::Unblock => Pixels::Block,
            Action::Report => Pixels::Flag,
        }
    }

    /// Whether it needs the player to have an account (ADR 027).
    fn needs_account(self) -> bool {
        matches!(self, Action::Block | Action::Unblock | Action::Report)
    }

    /// The report stands out from the others.
    pub fn kind(self) -> ButtonKind {
        match self {
            Action::Report => ButtonKind::Danger,
            _ => ButtonKind::Secondary,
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
    /// The server has not said yet whether the player has an account: what
    /// needs one is there, but disabled.
    pub waiting: bool,
}

impl CardModel {
    /// The same card before the server said who the player is. Whoever you
    /// blocked has an account, so nothing waits there.
    pub fn before_the_answer(mut self) -> CardModel {
        self.waiting = !self.blocked && self.actions.iter().any(|a| a.needs_account());
        self
    }

    /// Whether `action` is on the card but does nothing yet.
    fn holds(&self, action: Action) -> bool {
        self.waiting && action.needs_account()
    }

    /// The same card once the server said the player is a guest: they have
    /// no account to block or report (ADR 027), so those would do nothing.
    /// Muting works on them, and whoever hides a guest only muted them, so
    /// a wave reaches them.
    // Book ch. 5 (methods): `self` by value takes the model and gives it
    // back changed.
    pub fn of_a_guest(mut self) -> CardModel {
        if !self.blocked {
            self.actions.retain(|a| !a.needs_account());
            self.wave = true;
        }
        self
    }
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
        waiting: false,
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
    request_animation_frame(move || put_beside(&el, anchor));
}

fn put_beside(el: &web_sys::HtmlDivElement, anchor: Anchor) {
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
}

/// Runs a closure when an element is first laid out and at each new size of
/// it, before the browser paints that size. Dropped, it stops.
pub(super) struct SizeWatch {
    observer: web_sys::ResizeObserver,
    /// The browser calls this one, so it must live as long as `observer`.
    _on_size: Closure<dyn FnMut()>,
}

impl SizeWatch {
    pub(super) fn new(el: &web_sys::Element, on_size: impl FnMut() + 'static) -> Option<SizeWatch> {
        let on_size = Closure::<dyn FnMut()>::new(on_size);
        let observer = web_sys::ResizeObserver::new(on_size.as_ref().unchecked_ref()).ok()?;
        observer.observe(el);
        Some(SizeWatch {
            observer,
            _on_size: on_size,
        })
    }
}

// Book ch. 15 (`Drop`): runs by itself when the value goes away, so the
// browser never calls a closure that is gone.
impl Drop for SizeWatch {
    fn drop(&mut self) {
        self.observer.disconnect();
    }
}

/// The focus inside the card, for when its element goes away under it: the
/// browser would drop it to the page, and the next Tab would start over.
#[derive(Clone, Copy)]
struct CardFocus {
    card: NodeRef<Div>,
    /// The element with the focus, or the one that had it when it went away.
    last: StoredValue<Option<HtmlElement>, LocalStorage>,
}

impl CardFocus {
    fn came(self) {
        let at = document()
            .active_element()
            .and_then(|el| el.dyn_into().ok());
        self.last.set_value(at);
    }

    /// The focus left an element. When it is still on the page, the player
    /// moved on, and nothing brings the focus back to the card.
    fn left(self) {
        // Once the page settled: an element on its way out is gone by then.
        request_animation_frame(move || {
            let active = document().active_element();
            // `try_`: the card may have closed meanwhile.
            self.last.try_update_value(|last| {
                last.take_if(|el| el.is_connected() && active.as_ref() != Some(&**el))
            });
        });
    }

    /// The card changed: a focus whose element went away goes to the close
    /// button, which every card has and which does no harm.
    fn keep(self) {
        request_animation_frame(move || {
            // Book ch. 6 (`Option`): `is_some_and` is false with nothing in.
            let gone =
                |last: &Option<HtmlElement>| last.as_ref().is_some_and(|el| !el.is_connected());
            let nowhere = document()
                .active_element()
                .is_none_or(|el| el.tag_name() == "BODY");
            if !nowhere || !self.last.try_with_value(gone).unwrap_or(false) {
                return;
            }
            let close = self
                .card
                .try_get_untracked()
                .flatten()
                .and_then(|card| card.query_selector(".pcard-top button").ok().flatten())
                .and_then(|el| el.dyn_into::<HtmlElement>().ok());
            if let Some(close) = close {
                let _ = close.focus();
            }
        });
    }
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
    disabled: Signal<bool>,
    on_action: Callback<Action>,
) -> impl IntoView {
    let whole = move || name.with_value(|n| t_text(lang.get(), action.key(false), &[("name", n)]));
    view! {
        <Button label=Signal::derive(move || t(lang.get(), action.short_key()))
            name=Signal::derive(move || Some(whole())) kind=action.kind() icon=action.icon()
            disabled on_press=Callback::new(move |()| on_action.run(action)) />
    }
}

/// The card's wave button, when the card has one (`CardModel::wave`). A
/// door trip turns it off for a moment, so it keeps the focus.
fn wave_button(
    shown: bool,
    label: Signal<String>,
    off: Signal<bool>,
    on_press: Callback<()>,
) -> Option<impl IntoView> {
    // Book ch. 6 (`Option`): `then` runs the closure only when true.
    shown.then(|| {
        view! {
            <Button label kind=ButtonKind::Main icon=Pixels::Wave off on_press />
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
    /// The window's size: another one places the card again.
    #[prop(into)]
    size: Signal<(f64, f64)>,
    /// Told where the card lies, each time it was placed.
    on_placed: Callback<Anchor>,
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
    // The card may grow while it is open: the profile arrives later, so may
    // the server's answer to an Unblock, and a name wraps when its font
    // loads. Each size, and each size of the window, places it again, to
    // keep its last buttons on screen, and `on_placed` hears of it. A
    // phone's sheet is placed by the CSS, and only told.
    let anchor = picked.anchor;
    Effect::new(move |_| {
        let Some(el) = node.get() else {
            return;
        };
        let watched = el.clone();
        let settle = move || {
            if wide {
                put_beside(&el, anchor);
            }
            let r = el.get_bounding_client_rect();
            on_placed.run(Anchor {
                x: r.x(),
                y: r.y(),
                w: r.width(),
                h: r.height(),
            });
        };
        size.track();
        if let Some(watch) = SizeWatch::new(&watched, settle) {
            // Kept until this effect runs again or the card closes.
            StoredValue::new_local(watch);
        }
    });
    let blocked = move || model.with(|m| m.blocked);
    // Book ch. 15 (smart pointers): one name, read by every closure below
    // through a small `Copy` handle instead of a `String` cloned for each.
    let name = StoredValue::new(picked.name);
    let with_name =
        move |key: &'static str| name.with_value(|n| t_text(lang.get(), key, &[("name", n)]));
    // Book ch. 13 (closures): `with` reads the label in place, so the
    // card follows the place after any trip or door.
    let where_ = move || place.with(|p| card_where(lang.get(), p));
    let note = move || {
        blocked()
            .then(|| view! { <p class="pcard-note">{move || with_name("card-blocked-note")}</p> })
    };
    // Each part of the foot follows its own piece of the model, so a new
    // one leaves the other buttons, and the focus on them, alone.
    let has_wave = Memo::new(move |_| model.with(|m| m.wave));
    let wave = move || {
        let press = move |()| wave_and_close(|| on_wave.run(()), || on_close.run(()));
        let label = Signal::derive(move || with_name("card-wave"));
        wave_button(has_wave.get(), label, wave_off, Callback::new(press))
    };
    // One or two actions take a row each; three share one.
    let rows = move || model.with(|m| m.actions.len() < 3);
    // Keyed by the action (`For`): a button never turns into another one
    // under the finger, or under the focus.
    let actions = move || model.with(|m| m.actions.clone());
    let button = move |action: Action| {
        let held = Signal::derive(move || model.with(|m| m.holds(action)));
        view! { <ActionButton lang name action disabled=held on_action /> }
    };
    let is_guest = Memo::new(move |_| model.with(|m| m.sign_in));
    let sign_in = move || {
        is_guest.get().then(|| {
            view! {
                <p class="pcard-note muted">{move || guest_text(lang.get(), "guest-card-note")}</p>
                <Button label=Signal::derive(move || guest_text(lang.get(), "chat-guest-sign-in"))
                    on_press=on_sign_in />
            }
        })
    };
    let focus = CardFocus {
        card: node,
        last: StoredValue::new_local(None),
    };
    // Whatever may take an element of the card away.
    Effect::new(move |_| {
        model.track();
        profile.track();
        lang.track();
        focus.keep();
    });
    view! {
        <div class="pcard" class:sheet=!wide role="dialog" aria-label=name.get_value()
            node_ref=node style=wide.then_some("visibility:hidden")
            on:focusin=move |_| focus.came() on:focusout=move |_| focus.left()>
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
                // A low screen scrolls this part, and what you came to do
                // stays whole under it.
                <div class="pcard-body ui-scroll">
                    // A blocked player's card shows nothing of theirs but
                    // the name.
                    {move || {
                        profile.with(|p| {
                            card_build_section(lang.get(), on_card(p.as_ref(), blocked()))
                        })
                    }}
                    {note}
                </div>
                <div class="pcard-foot ui-scroll">
                    {wave}
                    <div class="pcard-acts" class:rows=rows>
                        <For each=actions key=|action| *action children=button />
                    </div>
                    {sign_in}
                </div>
            </Panel>
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::{minimap_room, place_label};
    use crate::css;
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

    // Board row 906: the server ignores a block of a guest and refuses a
    // report about one.
    #[test]
    fn an_accounts_card_of_a_guest_waves_and_mutes_only() {
        for (standing, action) in [
            (Standing::Heard, Action::Mute),
            (Standing::Muted, Action::Unmute),
            (Standing::Hidden, Action::Unmute),
        ] {
            let card = card_model(false, standing).of_a_guest();
            assert_eq!(card.actions, vec![action], "{standing:?}");
            assert!(card.wave, "{standing:?}");
            assert!(!card.sign_in, "you are signed in: {standing:?}");
        }
        // A guest's own card of a guest was this already.
        let card = card_model(true, Standing::Heard);
        assert_eq!(card.clone().of_a_guest(), card);
        // Blocked, so they had an account: the way back stays.
        let card = card_model(false, Standing::Blocked);
        assert_eq!(card.clone().of_a_guest(), card);
    }

    // Block and Report are in their places from the start, and wait for
    // the server to say that there is an account to block or report.
    #[test]
    fn what_needs_an_account_waits_for_the_answer() {
        for (standing, held) in [
            (Standing::Heard, vec![Action::Block, Action::Report]),
            (Standing::Muted, vec![Action::Block, Action::Report]),
            (Standing::Hidden, vec![Action::Unblock, Action::Report]),
            // You blocked them, so they have one.
            (Standing::Blocked, vec![]),
        ] {
            let known = card_model(false, standing);
            let card = known.clone().before_the_answer();
            assert_eq!(card.actions, known.actions, "nothing moves: {standing:?}");
            assert_eq!(card.wave, known.wave);
            let off = |card: &CardModel| -> Vec<Action> {
                let actions = card.actions.iter().copied();
                actions.filter(|a| card.holds(*a)).collect()
            };
            assert_eq!(off(&card), held, "{standing:?}");
            assert_eq!(off(&known), vec![], "{standing:?}");
        }
        // A guest's own cards have nothing to wait for.
        let card = card_model(true, Standing::Heard);
        assert_eq!(card.clone().before_the_answer(), card);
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
        assert!(off.contains(r#"aria-disabled="true""#), "{off}");
        assert!(!off.contains(" disabled"), "it would lose the focus: {off}");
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

    /// The text of a card fades at the bottom while there is more of it: a
    /// mask as long as `--cfade`, which the scroll takes to nothing.
    #[test]
    fn the_cards_text_fades_until_its_end() {
        let card = css::rules(&css::read("styles/card.css"));
        let scrolls = "@supports (animation-timeline:scroll())";
        let body = |property| css::value(&card, scrolls, ".pcard-body", property);
        for mask in ["mask-image", "-webkit-mask-image"] {
            let fade = "linear-gradient(to top,transparent,#000 var(--cfade))";
            assert_eq!(body(mask), Some(fade), "{mask}");
        }
        assert_eq!(body("animation"), Some("cfade linear both"));
        assert_eq!(body("animation-timeline"), Some("scroll(self block)"));
        // Without a type, a browser would not move the length step by step.
        let syntax = css::value(&card, "", "@property --cfade", "syntax");
        assert_eq!(syntax, Some("\"<length>\""));
        // Whole until near the end, gone at the end. A link reached with Tab
        // stops above it.
        let at = |step| css::value(&card, "@keyframes cfade", step, "--cfade");
        let long = css::value(&card, "", ".pcard-body", "scroll-padding-bottom");
        assert!(long.is_some_and(|px| px != "0px"), "{long:?}");
        assert_eq!((at("0%"), at("80%")), (long, long));
        assert_eq!(at("100%"), Some("0px"));
    }
}
