//! The screens in front of the game (M2 Task 14): the entry screen and the
//! first-login card, on the page's plain background, and the bits they
//! share (the logo, the language choice, the notice banner).
//!
//! Which screen shows is decided by [`screen_for`], from the answer of
//! `GET /me`; that and every other rule here is plain Rust, tested on the
//! host. The look (`styles/entry.css`) is the one of M4.6 Task 20.

// Book ch. 7 (modules): each `pub mod` loads `ui/<name>.rs`; `pub` lets
// `app.rs` reach the components inside.
pub mod account_menu;
pub mod appeal;
pub mod backpack;
pub mod battle;
pub mod build;
pub mod build_profile;
pub mod catalog;
pub mod chat;
pub mod crossing;
pub mod dialogue;
pub mod dock;
pub mod entry;
pub mod export;
pub mod first_login;
pub mod focus;
pub mod hud;
pub mod icon;
pub mod ide;
pub mod incidents;
pub mod legal;
pub mod load_window;
pub mod look_editor;
pub mod message_menu;
pub mod minimap;
pub mod moderation;
pub mod notices;
pub mod npc;
pub mod panel_window;
// The HUD uses the panel, the buttons, the badge, the bar and the notice;
// the other parts wait for their screens (M4.6, Tasks 6 to 20). `expect` is
// on the whole module because `#[component]` does not pass it on to the
// struct it writes, and it complains when nothing is unused any more.
#[cfg_attr(not(any(test, debug_assertions)), expect(dead_code))]
pub mod parts;
pub mod pixel;
pub mod place_map;
pub mod player_card;
pub mod profile;
pub mod project_window;
pub mod question;
pub mod rename;
pub mod replaced;
pub mod report;
pub mod review;
pub mod sanction;
pub mod terms;
pub mod toast;
pub mod workshop;

use lambdaria_shared::protocol::{Look, MessageId, MessagePlace, PlayerId};
use leptos::prelude::*;

use crate::api::{ApiError, Me, MeAnswer};
use crate::chat_log::WIDE_PX;
use crate::i18n::{Lang, t};
use crate::ui::icon::{Glyph, Icon};
use crate::ui::report::Quoted;

/// What the page shows over the canvas.
// Book ch. 6 (enums): each screen is one variant; only the two forms carry
// data, the account they are for. A `match` on a `Screen` must handle all
// seven, so a new screen cannot be forgotten in the view.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Screen {
    /// Waiting for `GET /me`: the page's plain background, nothing else.
    Loading,
    /// Signed out: sign in with GitHub or play as a guest.
    Entry,
    /// This browser's account is banned (M9): why, until when, and what
    /// the player can still do.
    Ban,
    /// The terms changed since the account accepted them (M9 Task 19): the
    /// new ones, and what the player can still do without them.
    Terms,
    /// A moderator reset the account's name (M9 Task 15): the message, and
    /// the form for a new one.
    Rename(Box<Me>),
    /// Signed in, but the profile (name, language, track, terms) is not
    /// done yet.
    FirstLogin(Box<Me>),
    /// Playing: the HUD over the game.
    Plaza,
}

/// The screen for the answer of `GET /me`. A failed request shows the
/// entry screen, as for a signed-out player, while `start.rs` asks again.
/// A ban goes before the rest: a banned account can send none of it. New
/// terms go next, since the account is not used until they are accepted. A
/// name reset goes before the first login, which would save a name too, and
/// the moderator's message would never be read.
pub fn screen_for(answer: &Result<MeAnswer, ApiError>) -> Screen {
    match answer {
        Ok(MeAnswer::SignedIn(me)) if me.ban.is_some() => Screen::Ban,
        Ok(MeAnswer::SignedIn(me)) if me.needs_terms => Screen::Terms,
        Ok(MeAnswer::SignedIn(me)) if me.name_reset.is_some() => Screen::Rename(me.clone()),
        Ok(MeAnswer::SignedIn(me)) if me.needs_profile => Screen::FirstLogin(me.clone()),
        Ok(MeAnswer::SignedIn(_)) => Screen::Plaza,
        Ok(MeAnswer::SignedOut { .. }) | Err(_) => Screen::Entry,
    }
}

/// A box on screen in CSS pixels, from the window's top-left corner: a
/// player's body or a chat line, that a card or a menu opens beside.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Anchor {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}

/// A player tapped on the canvas, for their card.
#[derive(Debug, Clone, PartialEq)]
pub struct Picked {
    pub id: PlayerId,
    pub name: String,
    pub look: Look,
    /// Where their body is drawn.
    pub anchor: Anchor,
}

/// A chat line whose "⋯" was pressed, for its menu.
#[derive(Debug, Clone, PartialEq)]
pub struct MenuLine {
    /// The line's key in the list (`chat_log::Line::key`), to mark it.
    pub key: u64,
    pub id: PlayerId,
    pub name: String,
    pub quote: Quoted,
    pub anchor: Anchor,
}

/// The small window open over the game, if any (M2 Task 17).
// Book ch. 6 (enums): the card and the menu never show together, so one
// value holds either; each variant carries what its window needs.
#[derive(Debug, Clone, PartialEq)]
pub enum Pop {
    Card(Picked),
    Menu(MenuLine),
}

impl Pop {
    /// Whether this is the menu of that very message: it closes when a
    /// moderator hides the line (M9 Task 26B).
    pub fn is_about(&self, place: MessagePlace, msg: MessageId) -> bool {
        // Book ch. 19 (match guards): the arm holds only when the `if` does.
        match self {
            Pop::Menu(line) if place == MessagePlace::Chat => line.quote.msg == msg,
            _ => false,
        }
    }
}

/// Space between a card or menu and what it opens beside, and the least
/// space it keeps from the window's edges.
const POP_GAP: f64 = 8.0;
const POP_MARGIN: f64 = 12.0;

/// Where a card or menu of `size` goes on a wide screen `view`: to the
/// right of `anchor`, or to its left when the right has no room, centred
/// on it and kept inside the window, as in the reference. When neither
/// side has room, below the anchor, or above it. For a player the anchor
/// is the body and the name pill together (`Scene::anchor_of`), so the
/// card never covers the player or their name.
pub fn place_beside(anchor: Anchor, (w, h): (f64, f64), (vw, vh): (f64, f64)) -> (f64, f64) {
    // Book ch. 13 (closures): small helpers that capture the sizes; `fits`
    // says whether a left edge keeps the whole box inside the margins.
    let fits = |x: f64, size: f64, room: f64| x >= POP_MARGIN && x + size <= room - POP_MARGIN;
    let clamp = |v: f64, size: f64, room: f64| v.min(room - POP_MARGIN - size).max(POP_MARGIN);
    let right = anchor.x + anchor.w + POP_GAP;
    let left = anchor.x - POP_GAP - w;
    let middle_y = clamp(anchor.y + anchor.h / 2.0 - h / 2.0, h, vh);
    let (x, y) = if fits(right, w, vw) {
        (right, middle_y)
    } else if fits(left, w, vw) {
        (left, middle_y)
    } else {
        // Too wide for either side: under the anchor, or over it.
        let x = clamp(anchor.x + anchor.w / 2.0 - w / 2.0, w, vw);
        let below = anchor.y + anchor.h + POP_GAP;
        let above = anchor.y - POP_GAP - h;
        if fits(below, h, vh) {
            (x, below)
        } else if fits(above, h, vh) {
            (x, above)
        } else {
            // A window too small for any clean spot: inside it at least.
            (clamp(right, w, vw), middle_y)
        }
    };
    (x.round(), y.round())
}

/// What a notice has to fit into while a card is open.
#[derive(Debug, Clone, Copy)]
pub struct NoticeRoom {
    /// The window, in CSS pixels.
    pub view: (f64, f64),
    /// The chat is open: on a wide window its panel is at the left.
    pub chat: bool,
    /// How much of the bottom a phone's chat sheet and keyboard take.
    pub sheet: f64,
    /// What the phone keeps for itself.
    pub safe: Insets,
}

/// The strips at the window's edges under a phone's notch, round corners or
/// home bar, in CSS pixels: `env(safe-area-inset-*)`, which `:root` holds as
/// `--safe-*` (`styles/tokens.css`).
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Insets {
    pub right: f64,
    pub bottom: f64,
    pub left: f64,
}

/// A length as the browser gives it, "34px", as a number; 0 for anything
/// else.
///
/// It reads the two sides of the point as whole numbers. `parse::<f64>()`
/// also takes exponents and rounds any number of digits exactly, with tables
/// that add 14 KB to the download, and nothing else in the client needs it.
pub fn px_length(css: &str) -> f64 {
    // Book ch. 6 (`let ... else`): go on only with a length in pixels.
    let Some(number) = css.trim().strip_suffix("px") else {
        return 0.0;
    };
    let (whole, part) = number.split_once('.').unwrap_or((number, "0"));
    // Book ch. 19 (patterns): one `match` looks at both results at once.
    match (whole.parse::<u32>(), part.parse::<u32>()) {
        (Ok(whole), Ok(digits)) => {
            f64::from(whole) + f64::from(digits) / 10_f64.powi(part.len() as i32)
        }
        _ => 0.0,
    }
}

/// Where a notice steps aside to: its middle and its widest, and how far
/// its bottom is from the window's (`main.aside` in `styles/hud.css`). The
/// insets are counted here, so the style adds none.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct NoticeSpot {
    pub x: f64,
    pub bottom: f64,
    pub max_w: f64,
}

/// The widest a notice gets, and the height kept for one: the tallest, the
/// three lines of an open island with its button, takes 160 px on a 360 px
/// phone.
const NOTICE_W: f64 = 440.0;
const NOTICE_H: f64 = 176.0;
/// The narrowest room beside the card worth taking.
const NOTICE_SIDE: f64 = 200.0;
/// Where the open chat panel ends on a wide window (`styles/hud.css`).
const CHAT_END: f64 = 374.0;

/// Where a notice goes so it does not cover `card`: `None` when its usual
/// place, over the bottom middle, is clear of it. Else beside the card, on
/// the side with more room, at the usual height; else over the card; else
/// under it.
pub fn notice_spot(card: Anchor, room: NoticeRoom) -> Option<NoticeSpot> {
    let (vw, vh) = room.view;
    let safe = room.safe;
    // The usual place, as the style has it: in the middle of the window, or
    // of what is right of the chat panel.
    let (start, end) = if room.chat && vw >= WIDE_PX {
        (safe.left + CHAT_END, vw - POP_MARGIN)
    } else {
        (POP_MARGIN, vw - POP_MARGIN)
    };
    let middle = (start + end) / 2.0;
    let half = NOTICE_W.min(end - start) / 2.0;
    // Where a notice may go instead: never over a strip of the phone's.
    let (edge, right) = (safe.left + POP_MARGIN, end - safe.right);
    let left = start.max(edge);
    let low = safe.bottom + if notices::is_low(vh) { 72.0 } else { 80.0 };
    // Over a phone's chat sheet, when that leaves the notice its height.
    let bottom = if room.sheet > 0.0 && vh - room.sheet - POP_GAP >= NOTICE_H {
        room.sheet + POP_GAP
    } else {
        low
    };
    let (card_right, card_bottom) = (card.x + card.w, card.y + card.h);

    let aside = card_right + POP_GAP <= middle - half || card.x - POP_GAP >= middle + half;
    let over = vh - bottom + POP_GAP <= card.y;
    let under = vh - bottom - NOTICE_H >= card_bottom + POP_GAP;
    if aside || over || under {
        return None;
    }

    // Book ch. 13 (closures): the free stretch on either side of the card,
    // from `from` on; the wider one wins.
    let widest = |from: f64| {
        let before = (from, card.x - POP_GAP);
        let after = (from.max(card_right + POP_GAP), right);
        if before.1 - before.0 >= after.1 - after.0 {
            before
        } else {
            after
        }
    };
    let within = |(from, to): (f64, f64), bottom: f64| {
        let max_w = NOTICE_W.min(to - from).max(0.0);
        NoticeSpot {
            // As near the usual middle as the room lets it.
            x: middle.min(to - max_w / 2.0).max(from + max_w / 2.0).round(),
            bottom: bottom.round(),
            max_w: max_w.floor(),
        }
    };
    let side = widest(left);
    if side.1 - side.0 >= NOTICE_SIDE {
        return Some(within(side, bottom));
    }
    let across = |bottom: f64| within((left, right), bottom);
    if card.y - POP_GAP >= NOTICE_H {
        return Some(across(vh - card.y + POP_GAP));
    }
    let lowest = safe.bottom + POP_MARGIN;
    if vh - card_bottom - POP_GAP - lowest >= NOTICE_H {
        return Some(across(lowest));
    }
    // No clean room at all. Over the chat panel rather than over the card,
    // when that leaves a readable width; else as high as the window lets it.
    let side = widest(edge);
    if side.1 - side.0 >= NOTICE_SIDE / 2.0 {
        return Some(within(side, bottom));
    }
    let top = (vh - POP_MARGIN - NOTICE_H).max(lowest);
    Some(across((vh - card.y + POP_GAP).min(top)))
}

/// What the notices do about the window open over the game.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct NoticePlan {
    /// Where they step aside to; `None` in their usual place.
    pub spot: Option<NoticeSpot>,
    /// How many progress notices show at once; the others wait.
    pub max: usize,
}

impl NoticePlan {
    /// The class `<main>` has while the notices step aside
    /// (`styles/hud.css`).
    pub fn class(self) -> Option<&'static str> {
        self.spot.map(|_| "aside")
    }

    /// The spot for that class's rules, to go after the other variables of
    /// the `style` of `<main>`; empty without one.
    pub fn style(self) -> String {
        self.spot.map_or_else(String::new, |at| {
            format!(
                ";--nt-x:{}px;--nt-b:{}px;--nt-w:{}px",
                at.x, at.bottom, at.max_w
            )
        })
    }
}

/// The plan with `pop` open, a card lying at `card_box`: a player's card
/// moves the notices away and leaves room for one of them, from before it is
/// placed. The menu of a chat line changes nothing, nor does the box of a
/// card that closed.
pub fn notice_plan(pop: Option<&Pop>, card_box: Option<Anchor>, room: NoticeRoom) -> NoticePlan {
    // Book ch. 6 (match): the `_` arm is "no window" and "a menu" together.
    match pop {
        Some(Pop::Card(_)) => NoticePlan {
            spot: card_box.and_then(|card| notice_spot(card, room)),
            max: 1,
        },
        _ => NoticePlan {
            spot: None,
            max: notices::max_notices(room.view.0, room.view.1),
        },
    }
}

/// Whether a player's card has the window, `h` CSS pixels high, for itself:
/// on a low one there is no room beside it, so the chat and the minimap hide
/// under it (`main.card-alone` in `styles/hud.css`) and a chat asked for
/// closes it.
pub fn card_alone(pop: Option<&Pop>, h: f64) -> bool {
    matches!(pop, Some(Pop::Card(_))) && notices::is_low(h)
}

/// The value of `name` in a URL query such as `?a=1&login=failed`, or
/// `None` when it is not there. Values are not percent-decoded: the
/// parameters read here are plain ASCII codes.
pub fn query_param<'a>(query: &'a str, name: &str) -> Option<&'a str> {
    // Book ch. 10 (lifetimes): the value returned is a slice of `query`,
    // so it lives as long as `query`, which `'a` tells the compiler.
    query
        .trim_start_matches('?')
        .split('&')
        .find_map(|pair| match pair.split_once('=') {
            Some((key, value)) if key == name => Some(value),
            None if pair == name => Some(""),
            _ => None,
        })
}

/// `query` without the parameter `name`, as `?a=1&b=2`, or an empty string
/// when nothing is left.
pub fn query_without(query: &str, name: &str) -> String {
    let kept: Vec<&str> = query
        .trim_start_matches('?')
        .split('&')
        .filter(|pair| !pair.is_empty() && pair.split('=').next() != Some(name))
        .collect();
    if kept.is_empty() {
        String::new()
    } else {
        format!("?{}", kept.join("&"))
    }
}

/// The λ of the logo, on a 12 × 12 grid. The title font's own looks like an
/// upside-down Y, so it is drawn, as in every text field
/// (`styles/parts.css`).
const LAMBDA: &str = "M2 0h2v1h-2zM3 1h2v2h-2zM4 3h2v2h-2zM3 5h4v2h-4zM2 7h2v2h-2z\
    M6 7h2v2h-2zM1 9h2v2h-2zM7 9h2v2h-2zM0 11h2v1h-2zM8 11h3v1h-3z";

/// The drawn λ that stands before the name of the game. It has the colour of
/// the text around it.
#[component]
pub fn Logo() -> impl IntoView {
    view! {
        <svg class="entry-logo" viewBox="0 0 12 12" aria-hidden="true"
            shape-rendering="crispEdges">
            <path d=LAMBDA fill="currentColor"></path>
        </svg>
    }
}

/// One option of a group where one is chosen (the language, the track): a
/// button that says "radio" to screen readers. The chosen one has the face of
/// the main button and a tick, so the colour is not alone in saying it.
#[component]
fn Choice(
    #[prop(into)] label: Signal<String>,
    #[prop(into)] chosen: Signal<bool>,
    on_pick: Callback<()>,
) -> impl IntoView {
    view! {
        <button
            type="button"
            role="radio"
            class="ui-btn"
            class:ui-main=move || chosen.get()
            aria-checked=move || chosen.get().to_string()
            on:click=move |_| on_pick.run(())
        >
            {move || chosen.get().then(|| view! { <Glyph icon=Icon::Check /> })}
            <span>{move || label.get()}</span>
        </button>
    }
}

/// The Português · English choice. Picking one switches every text on the
/// page at once, since every text reads `lang`.
#[component]
pub fn LangChoice(lang: RwSignal<Lang>) -> impl IntoView {
    let option = move |choice: Lang, key: &'static str| {
        view! {
            <Choice
                label=Signal::derive(move || t(lang.get(), key))
                chosen=Signal::derive(move || lang.get() == choice)
                on_pick=Callback::new(move |()| lang.set(choice))
            />
        }
    };
    view! {
        <div class="entry-langs" role="radiogroup" aria-label=move || t(lang.get(), "entry-language")>
            {option(Lang::Pt, "lang-pt")}
            {option(Lang::En, "lang-en")}
        </div>
    }
}

/// A notice inside a card: `info` (teal, an "i") or an error (red, a warning
/// sign), so the icon says it too, not the colour alone.
#[component]
pub fn Banner(lang: RwSignal<Lang>, key: &'static str, info: bool) -> impl IntoView {
    // Book ch. 3 (`if` is an expression): one `if` gives the three things
    // that change together, as a tuple.
    let (class, role, icon) = if info {
        ("ui-panel entry-notice", "status", Icon::Info)
    } else {
        ("ui-panel entry-notice entry-refused", "alert", Icon::Warn)
    };
    view! {
        <div class=class role=role>
            <Glyph icon=icon />
            <span>{move || t(lang.get(), key)}</span>
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::css;

    fn me(needs_profile: bool) -> Box<Me> {
        Box::new(Me {
            login: "lia-dev".to_string(),
            name: None,
            lang: None,
            track: None,
            needs_profile,
            needs_terms: false,
            ban: None,
            mute: None,
            role: None,
            appeals: Vec::new(),
            reports_news: 0,
            name_reset: None,
        })
    }

    #[test]
    fn the_logo_is_the_lambda_of_the_text_fields() {
        let parts = css::read("styles/parts.css");
        assert!(parts.contains(&format!("path(\"{LAMBDA}\")")), "{LAMBDA}");
    }

    /// The chosen option is said three times: to a screen reader, by the
    /// colour and by the tick.
    #[test]
    fn a_chosen_option_has_more_than_a_colour() {
        let html = |chosen: bool| {
            view! {
                <Choice label=Signal::derive(|| "Rust".to_string())
                    chosen=Signal::derive(move || chosen) on_pick=Callback::new(|()| {}) />
            }
            .to_html()
        };
        let (on, off) = (html(true), html(false));
        assert!(on.contains("aria-checked=\"true\""), "{on}");
        assert!(on.contains("ui-main") && on.contains("ui-ico"), "{on}");
        assert!(off.contains("aria-checked=\"false\""), "{off}");
        assert!(!off.contains("ui-main") && !off.contains("ui-ico"), "{off}");
    }

    /// The screens in the new look stand inside the page's `<main>`, which
    /// gives the old one: what it sets, each of their roots sets again. A
    /// `<main>` inside a screen (the legal pages) gets nothing from it.
    #[test]
    fn the_old_look_of_main_stops_at_the_page() {
        let base = css::rules(&css::read("styles/base.css"));
        for (file, root) in [("entry", ".entry"), ("legal", ".legal")] {
            let screen = css::rules(&css::read(&format!("styles/{file}.css")));
            for property in ["color", "font-variant-ligatures", "color-scheme"] {
                assert_eq!(css::value(&base, "", "main", property), None);
                assert!(css::value(&base, "", "body > main", property).is_some());
                assert!(
                    css::value(&screen, "", root, property).is_some(),
                    "{root} {property}"
                );
            }
            let font = css::value(&screen, "", root, "font").expect(root);
            assert!(font.ends_with("var(--font-text)"), "{root}: {font}");
        }
    }

    #[test]
    fn me_response_routes_to_screen() {
        let signed_out = Ok(MeAnswer::SignedOut {
            login_available: true,
        });
        assert_eq!(screen_for(&signed_out), Screen::Entry);
        let no_profile = Ok(MeAnswer::SignedIn(me(true)));
        assert_eq!(screen_for(&no_profile), Screen::FirstLogin(me(true)));
        let profile = Ok(MeAnswer::SignedIn(me(false)));
        assert_eq!(screen_for(&profile), Screen::Plaza);
        // A reset name goes before the first login, new terms before it, and a
        // ban before them all.
        let mut reset = me(true);
        reset.name_reset = Some("Pick another.".to_string());
        let answer = Ok(MeAnswer::SignedIn(reset.clone()));
        assert_eq!(screen_for(&answer), Screen::Rename(reset.clone()));
        reset.needs_terms = true;
        let answer = Ok(MeAnswer::SignedIn(reset.clone()));
        assert_eq!(screen_for(&answer), Screen::Terms);
        reset.ban = Some(crate::sanction::tests::ban(90));
        assert_eq!(screen_for(&Ok(MeAnswer::SignedIn(reset))), Screen::Ban);
        // The account API failing shows the entry screen all the same.
        assert_eq!(screen_for(&Err(ApiError::Network)), Screen::Entry);
        assert_eq!(screen_for(&Err(ApiError::Status(500))), Screen::Entry);
    }

    #[test]
    fn pops_open_beside_their_anchor() {
        let view = (1000.0, 800.0);
        let body = Anchor {
            x: 600.0,
            y: 300.0,
            w: 28.0,
            h: 80.0,
        };
        // Right of the player, centred on them.
        assert_eq!(place_beside(body, (250.0, 200.0), view), (636.0, 240.0));
        // No room on the right: on the left.
        let far = Anchor { x: 900.0, ..body };
        assert_eq!(place_beside(far, (250.0, 200.0), view), (642.0, 240.0));
        // Never past the top or bottom edge.
        let low = Anchor { y: 760.0, ..body };
        assert_eq!(place_beside(low, (250.0, 200.0), view).1, 588.0);
        let high = Anchor { y: 0.0, ..body };
        assert_eq!(place_beside(high, (250.0, 200.0), view).1, 12.0);
    }

    /// Whether two boxes share any point.
    fn overlap(a: Anchor, (x, y, w, h): (f64, f64, f64, f64)) -> bool {
        a.x < x + w && x < a.x + a.w && a.y < y + h && y < a.y + a.h
    }

    fn alone(w: f64, h: f64) -> NoticeRoom {
        NoticeRoom {
            view: (w, h),
            chat: false,
            sheet: 0.0,
            safe: Insets::default(),
        }
    }

    // Board row 893: the notice lay over the card's buttons.
    #[test]
    fn a_notice_steps_aside_for_the_card() {
        let card = |x, y, w, h| Anchor { x, y, w, h };
        // A computer: beside the card, on the side with more room.
        let tall = card(540.0, 200.0, 300.0, 580.0);
        let spot = notice_spot(tall, alone(1000.0, 800.0)).expect("the card is in the way");
        assert_eq!((spot.bottom, spot.max_w), (80.0, 440.0));
        assert_eq!(spot.x, 312.0, "up to the card's gap");
        // A card that ends well over the usual place moves nothing.
        let high = card(540.0, 100.0, 300.0, 300.0);
        assert_eq!(notice_spot(high, alone(1000.0, 800.0)), None);
        // Nor does one off to the side.
        let far = card(1100.0, 300.0, 300.0, 580.0);
        assert_eq!(notice_spot(far, alone(1440.0, 900.0)), None);
        // An upright phone: over the sheet, in the middle.
        let sheet = card(4.0, 420.0, 382.0, 420.0);
        let spot = notice_spot(sheet, alone(390.0, 844.0)).expect("in the way");
        assert_eq!((spot.x, spot.bottom, spot.max_w), (195.0, 432.0, 366.0));
        // The chat panel is kept free too while there is room elsewhere:
        // here, over the card.
        let room = NoticeRoom {
            chat: true,
            ..alone(1000.0, 800.0)
        };
        let low = card(540.0, 400.0, 300.0, 380.0);
        let spot = notice_spot(low, room).expect("in the way");
        assert_eq!((spot.x, spot.bottom), (681.0, 408.0));
        // No room there: over the chat, never over the card.
        let taller = card(540.0, 100.0, 300.0, 680.0);
        let spot = notice_spot(taller, room).expect("in the way");
        assert!(spot.x + spot.max_w / 2.0 <= 532.0, "{spot:?}");
        // A phone on its side: over the chat's sheet while the notice fits
        // there, else over the buttons as with the chat closed.
        let side = card(364.0, 20.0, 300.0, 351.0);
        for (sheet, bottom) in [(191.0, 199.0), (192.0, 72.0)] {
            let room = NoticeRoom {
                chat: true,
                sheet,
                ..alone(667.0, 375.0)
            };
            let spot = notice_spot(side, room).expect("in the way");
            assert_eq!(spot.bottom, bottom, "sheet: {sheet}");
        }
    }

    const STRIPS: Insets = Insets {
        right: 47.0,
        bottom: 21.0,
        left: 44.0,
    };

    // Every window the game is played in, the card anywhere in it: the
    // notice's box and the card's never meet, and it stays in the window.
    #[test]
    fn a_notice_never_covers_the_card() {
        // Book ch. 8 (vectors): an array of the cases, walked in order.
        for (w, h, chat) in [
            (1920.0, 1080.0, true),
            (1000.0, 800.0, false),
            (1000.0, 800.0, true),
            (844.0, 390.0, false),
            (844.0, 390.0, true),
            (720.0, 600.0, true),
        ] {
            // Without and with the strips of a phone's edges.
            for (card_h, safe) in [220.0, 330.0, h - 24.0]
                .into_iter()
                .flat_map(|card_h| [(card_h, Insets::default()), (card_h, STRIPS)])
            {
                let room = NoticeRoom {
                    chat,
                    safe,
                    ..alone(w, h)
                };
                let mut x = 12.0;
                while x <= w - 312.0 {
                    let mut y = 12.0;
                    while y + card_h <= h - 12.0 {
                        let card = Anchor {
                            x,
                            y,
                            w: 300.0,
                            h: card_h,
                        };
                        check_clear(card, room);
                        y += 20.0;
                    }
                    x += 20.0;
                }
            }
        }
        // Phones: a sheet at the bottom, as `.pcard.sheet` sizes it, or at
        // the right of a phone on its side.
        for (w, h) in [(390.0, 844.0), (360.0, 800.0), (320.0, 568.0)] {
            for card_h in [220.0, h - 200.0] {
                let card = Anchor {
                    x: 4.0,
                    y: h - 4.0 - card_h,
                    w: w - 8.0,
                    h: card_h,
                };
                check_clear(card, alone(w, h));
            }
        }
        for (w, h) in [(667.0, 375.0), (568.0, 320.0)] {
            let card = Anchor {
                x: w - 304.0,
                y: 20.0,
                w: 300.0,
                h: h - 24.0,
            };
            check_clear(card, alone(w, h));
        }
    }

    // The strips a phone keeps (notch, home bar) are counted here and
    // nowhere else, so a notice is over none of them.
    #[test]
    fn a_notice_keeps_out_of_the_phones_own_strips() {
        let card = |x, y, w, h| Anchor { x, y, w, h };
        let with = |room| NoticeRoom {
            safe: STRIPS,
            ..room
        };
        // Beside the card on the right: the left strip and the bottom one.
        let side = card(319.0, 20.0, 300.0, 330.0);
        let spot = notice_spot(side, with(alone(667.0, 375.0))).expect("in the way");
        assert_eq!((spot.x, spot.max_w), (184.0, 255.0), "from 56 to 311");
        assert_eq!(spot.bottom, 93.0, "72 over the strip");
        // On the other side: up to the right strip.
        let west = card(189.0, 33.0, 300.0, 345.0);
        let spot = notice_spot(west, with(alone(844.0, 390.0))).expect("in the way");
        assert_eq!((spot.x, spot.max_w), (641.0, 288.0), "from 497 to 785");
        // Over the card of an upright phone: the card is over the strip
        // already, so it is not counted twice.
        let home = Insets {
            bottom: 34.0,
            ..Insets::default()
        };
        let sheet = card(4.0, 386.0, 382.0, 420.0);
        let room = NoticeRoom {
            safe: home,
            ..alone(390.0, 844.0)
        };
        let spot = notice_spot(sheet, room).expect("in the way");
        assert_eq!((spot.x, spot.bottom, spot.max_w), (195.0, 466.0, 366.0));
        // Under a card high up: over the strip.
        let high = card(12.0, 12.0, 366.0, 580.0);
        let spot = notice_spot(high, room).expect("in the way");
        assert_eq!(spot.bottom, 46.0);
        // The strip lifts the usual place too, into a card that ends 8 px
        // short of it without one: exactly there, and one pixel lower.
        let clear = 844.0 - 80.0 - NOTICE_H - 8.0;
        let ends = |at: f64| card(12.0, at - 300.0, 366.0, 300.0);
        assert_eq!(notice_spot(ends(clear - 34.0), room), None);
        assert!(notice_spot(ends(clear - 33.0), room).is_some());
        // With the chat open its panel moves over with the strip.
        let chat = NoticeRoom {
            chat: true,
            ..with(alone(1000.0, 800.0))
        };
        let low = card(540.0, 400.0, 300.0, 380.0);
        let spot = notice_spot(low, chat).expect("in the way");
        assert!(spot.x - spot.max_w / 2.0 >= 418.0, "{spot:?}");
        assert!(spot.x + spot.max_w / 2.0 <= 941.0, "{spot:?}");
        let east = card(700.0, 400.0, 288.0, 380.0);
        let spot = notice_spot(east, chat).expect("in the way");
        assert_eq!((spot.x, spot.max_w), (555.0, 274.0), "from 418 to 692");
    }

    #[test]
    fn a_length_from_the_browser() {
        assert_eq!(px_length("34px"), 34.0);
        assert_eq!(px_length(" 20.5px "), 20.5);
        assert_eq!(px_length("47.0625px"), 47.0625);
        // No such variable, or a browser that left it as written.
        assert_eq!(px_length(""), 0.0);
        assert_eq!(px_length("env(safe-area-inset-left)"), 0.0);
    }

    /// A player's card, and a line's menu.
    fn pops() -> (Pop, Pop) {
        let card = Pop::Card(Picked {
            id: PlayerId(5),
            name: "Enzo".to_string(),
            look: Look {
                hair: 0,
                hair_color: 0,
                skin: 0,
                shirt: 0,
                cap: false,
                glasses: false,
                beard: false,
            },
            anchor: Anchor::default(),
        });
        let menu = Pop::Menu(MenuLine {
            key: 1,
            id: PlayerId(5),
            name: "Enzo".to_string(),
            quote: Quoted {
                msg: MessageId(7),
                text: "hi".to_string(),
                at: 0,
            },
            anchor: Anchor::default(),
        });
        (card, menu)
    }

    /// M9 Task 26B: only the menu of the hidden line closes.
    #[test]
    fn a_menu_is_about_its_own_line() {
        let (card, menu) = pops();
        assert!(menu.is_about(MessagePlace::Chat, MessageId(7)));
        assert!(!menu.is_about(MessagePlace::Chat, MessageId(8)));
        assert!(!menu.is_about(MessagePlace::Direct, MessageId(7)));
        assert!(!card.is_about(MessagePlace::Chat, MessageId(7)));
    }

    #[test]
    fn a_card_has_only_a_low_window_for_itself() {
        let (card, menu) = pops();
        for (h, low) in [(320.0, true), (479.0, true), (480.0, false), (800.0, false)] {
            assert_eq!(card_alone(Some(&card), h), low, "{h}");
            assert!(!card_alone(Some(&menu), h), "{h}");
            assert!(!card_alone(None, h), "{h}");
        }
    }

    /// `card_alone` already looked at the height, so its class hides the two
    /// with no `@media` around the rule: a second limit could disagree.
    #[test]
    fn a_card_alone_hides_the_minimap_and_the_chat() {
        let hud = css::rules(&css::read("styles/hud.css"));
        for under in [".mini", ".chat"] {
            let selector = format!("main.card-alone {under}");
            let seen = css::value(&hud, "", &selector, "visibility");
            assert_eq!(seen, Some("hidden"), "{selector}");
        }
    }

    /// Wave and Dance go from under a card on a narrow window, and also on a
    /// low one of any width: the two limits are those of `WIDE_PX` and
    /// `is_low`, which the styles cannot read.
    #[test]
    fn a_card_hides_the_gestures_on_a_narrow_or_a_low_window() {
        let hud = css::rules(&css::read("styles/hud.css"));
        // Book ch. 13 (iterators): a range is one, so this is the last whole
        // height still low.
        let lows = (0..2_000).take_while(|h| notices::is_low(f64::from(*h)));
        let low = lows.last().expect("a low window");
        let gone: Vec<&str> = css::rules_for(&hud, "main.carded .gest")
            .into_iter()
            .filter(|rule| rule.value("display") == Some("none"))
            .filter_map(|rule| rule.at.strip_prefix("@media "))
            // A comma in a `@media` means "or".
            .flat_map(|media| media.split(','))
            .collect();
        for limit in [
            format!("(max-width:{}px)", WIDE_PX - 1.0),
            format!("(max-height:{low}px)"),
        ] {
            assert!(gone.contains(&limit.as_str()), "{limit} in {gone:?}");
        }
    }

    #[test]
    fn only_a_card_moves_the_notices_and_leaves_room_for_one() {
        let (card, menu) = pops();
        let room = alone(1000.0, 800.0);
        let usual = notices::max_notices(1000.0, 800.0);
        assert!(usual > 1);
        let in_the_way = Anchor {
            x: 540.0,
            y: 200.0,
            w: 300.0,
            h: 580.0,
        };

        let plan = notice_plan(Some(&card), Some(in_the_way), room);
        assert_eq!(plan.spot, notice_spot(in_the_way, room));
        assert_eq!((plan.max, plan.class()), (1, Some("aside")));
        assert_eq!(plan.style(), ";--nt-x:312px;--nt-b:80px;--nt-w:440px");
        // Open but not drawn yet, or well clear: the usual place, still one.
        let clear = Anchor {
            y: 12.0,
            h: 300.0,
            ..in_the_way
        };
        for at in [None, Some(clear)] {
            let plan = notice_plan(Some(&card), at, room);
            assert_eq!((plan.spot, plan.max), (None, 1), "{at:?}");
            assert_eq!((plan.class(), plan.style()), (None, String::new()));
        }
        // No card, whatever box the last one left behind: as ever.
        for pop in [None, Some(&menu)] {
            let plan = notice_plan(pop, Some(in_the_way), room);
            assert_eq!((plan.spot, plan.max), (None, usual), "{pop:?}");
            assert_eq!(plan.class(), None);
        }
    }

    fn check_clear(card: Anchor, room: NoticeRoom) {
        let Some(at) = notice_spot(card, room) else {
            return;
        };
        let (vw, vh) = room.view;
        let notice = (
            at.x - at.max_w / 2.0,
            vh - at.bottom - NOTICE_H,
            at.max_w,
            NOTICE_H,
        );
        assert!(!overlap(card, notice), "{room:?} {card:?} {at:?}");
        assert!(at.max_w >= NOTICE_SIDE / 2.0, "{room:?} {card:?} {at:?}");
        let safe = room.safe;
        assert!(notice.0 >= safe.left, "{room:?} {card:?} {at:?}");
        assert!(notice.0 + at.max_w <= vw - safe.right, "{room:?} {at:?}");
        assert!(notice.1 >= 0.0 && at.bottom >= safe.bottom, "{at:?}");
    }

    #[test]
    fn card_never_covers_the_player_or_leaves_the_window() {
        // A player (body and name pill: "Zebra 60" is wider than the
        // body) anywhere on a 1000 x 800 screen, the card 250 x 230.
        let view = (1000.0, 800.0);
        let size = (250.0, 230.0);
        for x in (0..=940).step_by(10) {
            for y in (0..=720).step_by(20) {
                let player = Anchor {
                    x: f64::from(x),
                    y: f64::from(y),
                    w: 60.0,
                    h: 80.0,
                };
                let (cx, cy) = place_beside(player, size, view);
                let card = (cx, cy, size.0, size.1);
                assert!(!overlap(player, card), "{player:?} -> {card:?}");
                assert!(cx >= 12.0 && cx + size.0 <= view.0 - 12.0, "{card:?}");
                assert!(cy >= 12.0 && cy + size.1 <= view.1 - 12.0, "{card:?}");
            }
        }
        // Near the right edge it flips to the left; near the left edge it
        // stays on the right.
        let near_right = Anchor {
            x: 800.0,
            y: 300.0,
            w: 60.0,
            h: 80.0,
        };
        assert!(place_beside(near_right, size, view).0 < near_right.x);
        let near_left = Anchor {
            x: 20.0,
            ..near_right
        };
        assert!(place_beside(near_left, size, view).0 > near_left.x + near_left.w);
        // A screen too narrow for either side: under the player.
        let narrow = (400.0, 800.0);
        let mid = Anchor {
            x: 170.0,
            ..near_right
        };
        let (_, y) = place_beside(mid, size, narrow);
        assert!(y >= mid.y + mid.h, "{y}");
    }

    #[test]
    fn query_params() {
        assert_eq!(query_param("?login=failed", "login"), Some("failed"));
        assert_eq!(
            query_param("?a=1&login=cancelled&b", "login"),
            Some("cancelled")
        );
        assert_eq!(query_param("?dev", "dev"), Some(""));
        assert_eq!(query_param("?developer=1", "dev"), None);
        assert_eq!(query_param("", "login"), None);
        assert_eq!(query_without("?login=failed", "login"), "");
        assert_eq!(query_without("?a=1&login=failed&b", "login"), "?a=1&b");
        assert_eq!(query_without("", "login"), "");
    }
}
