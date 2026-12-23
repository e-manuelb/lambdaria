//! The screens in front of the game (M2 Task 14): the entry screen and the
//! first-login card, drawn over the darkened plaza, and the bits they
//! share (the logo, the language choice, the notice banner, the icons).
//!
//! Which screen shows is decided by [`screen_for`], from the answer of
//! `GET /me`; that and every other rule here is plain Rust, tested on the
//! host. The look follows the approved reference `chat-ui.html`
//! (`?screen=entry` and `?screen=first`) and, for the error banners,
//! `accounts-extra.html` (`?screen=entry&err=...`).

// Book ch. 7 (modules): each `pub mod` loads `ui/<name>.rs`; `pub` lets
// `app.rs` reach the components inside.
pub mod account_menu;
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
pub mod first_login;
pub mod hud;
pub mod icon;
pub mod ide;
pub mod incidents;
pub mod legal;
pub mod message_menu;
pub mod notices;
pub mod npc;
// The HUD uses the panel, the buttons, the badge, the bar and the notice;
// the other parts wait for their screens (M4.6, Tasks 6 to 20). `expect` is
// on the whole module because `#[component]` does not pass it on to the
// struct it writes, and it complains when nothing is unused any more.
#[cfg_attr(not(any(test, debug_assertions)), expect(dead_code))]
pub mod parts;
pub mod pixel;
pub mod player_card;
pub mod profile;
pub mod replaced;
pub mod report;
pub mod review;
pub mod toast;
pub mod workshop;

use lambdaria_shared::protocol::{Look, PlayerId};
use leptos::prelude::*;

use crate::api::{ApiError, Me, MeAnswer};
use crate::i18n::{Lang, t};
use crate::ui::report::Quoted;

/// What the page shows over the canvas.
// Book ch. 6 (enums): each screen is one variant; only the first-login
// card carries data, the account it is for. A `match` on a `Screen` must
// handle all four, so a new screen cannot be forgotten in the view.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Screen {
    /// Waiting for `GET /me`: the darkened plaza, nothing else.
    Loading,
    /// Signed out: sign in with GitHub or play as a guest.
    Entry,
    /// Signed in, but the profile (name, language, track, terms) is not
    /// done yet.
    FirstLogin(Me),
    /// Playing: the HUD over the game.
    Plaza,
}

/// The screen for the answer of `GET /me`. A failed request shows the
/// entry screen, as for a signed-out player: playing as a guest still
/// works when the account API does not.
pub fn screen_for(answer: &Result<MeAnswer, ApiError>) -> Screen {
    match answer {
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

/// The Lambdaria mark: an isometric grass block with a gold λ standing on
/// it, as in the reference.
#[component]
pub fn Logo() -> impl IntoView {
    view! {
        <svg class="logo" viewBox="0 0 72 64" aria-hidden="true" shape-rendering="crispEdges">
            <path d="M36 22 64 36 36 50 8 36z" fill="#68a84e"></path>
            <path d="M8 36 36 50v10L8 46z" fill="#9c6a3e"></path>
            <path d="M64 36 36 50v10l28-14z" fill="#7a5235"></path>
            <path d="M36 22 64 36v10L36 60 8 46V36z" fill="none" stroke="#1d1a24"
                stroke-width="2.5" stroke-linejoin="round"></path>
            <path d="M8.5 36.5 36 50.2 63.5 36.5" fill="none" stroke="#a9d98a"
                stroke-width="1.2"></path>
            <path d="M27 9h5l13 29M37.6 22 28 38" fill="none" stroke="#1d1a24" stroke-width="8"
                stroke-linecap="round" stroke-linejoin="round"></path>
            <path d="M27 9h5l13 29M37.6 22 28 38" fill="none" stroke="#ffd75e" stroke-width="4.5"
                stroke-linecap="round" stroke-linejoin="round"></path>
        </svg>
    }
}

/// The tick inside a checked box.
#[component]
pub fn CheckIcon() -> impl IntoView {
    view! {
        <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="3"
            stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
            <path d="M5 12.5 10 17 19 7.5"></path>
        </svg>
    }
}

/// The Português · English choice. Picking one switches every text on the
/// page at once, since every text reads `lang`.
#[component]
pub fn LangChoice(lang: RwSignal<Lang>) -> impl IntoView {
    let option = move |choice: Lang, key: &'static str| {
        view! {
            <button
                type="button"
                role="radio"
                aria-checked=move || (lang.get() == choice).to_string()
                on:click=move |_| lang.set(choice)
            >
                {move || t(lang.get(), key)}
            </button>
        }
    };
    view! {
        <div class="seg" role="radiogroup" aria-label=move || t(lang.get(), "entry-language")>
            {option(Lang::Pt, "lang-pt")}
            {option(Lang::En, "lang-en")}
        </div>
    }
}

/// A notice inside a card: `info` (blue, an "i") or an error (warm orange,
/// a triangle), as in the reference's login error states.
#[component]
pub fn Banner(lang: RwSignal<Lang>, key: &'static str, info: bool) -> impl IntoView {
    let icon = if info {
        view! {
            <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"
                stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                <circle cx="12" cy="12" r="8.5"></circle>
                <path d="M12 11v5.5"></path>
                <circle cx="12" cy="7.8" r=".9" fill="currentColor" stroke="none"></circle>
            </svg>
        }
        .into_any()
    } else {
        view! {
            <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"
                stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                <path d="M12 3.8 21.2 19.5H2.8z"></path>
                <path d="M12 9.5v4.8"></path>
                <circle cx="12" cy="16.9" r=".9" fill="currentColor" stroke="none"></circle>
            </svg>
        }
        .into_any()
    };
    view! {
        <div class="banner" class:info=info class:err={!info} role={if info { "status" } else { "alert" }}>
            {icon}
            <span>{move || t(lang.get(), key)}</span>
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn me(needs_profile: bool) -> Me {
        Me {
            login: "lia-dev".to_string(),
            name: None,
            lang: None,
            track: None,
            needs_profile,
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
        // The account API failing still lets the player in as a guest.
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
