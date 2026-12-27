//! The minimap's panel in the top right corner (M4.6 Task 8): the map, the
//! place's name under it, the button that opens the whole map (Task 9,
//! `place_map.rs`) and the one that hides it. The scene paints the canvas
//! (`draw_minimap` in scene.rs). Where each thing stands is in
//! styles/minimap.css.

use leptos::html::{Canvas, Div};
use leptos::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::{Element, HtmlElement};

use crate::app::minimap_label;
use crate::i18n::{Lang, t};
use crate::ui::focus::shows_focus;
use crate::ui::icon::Icon;
use crate::ui::parts::{Button, IconButton, Panel, TipSide};

/// Under this height the window is a phone's on its side, as in
/// styles/minimap.css.
const SHORT_PX: f64 = 480.0;

/// The smallest window whose three notices end under the open map, with the
/// chat open too: narrower, their lines wrap and they grow taller.
const NOTICES_UNDER: (f64, f64) = (820.0, 680.0);

/// From this width on they stay to the left of the map, at any height.
const NOTICES_BESIDE_W: f64 = 1240.0;

/// Whether the map starts open in a window `w`×`h`: only where no notice
/// would cover it. On a phone it would also cover much of the game. It
/// waits behind its button.
fn open_at_start(w: f64, h: f64) -> bool {
    let under = w >= NOTICES_UNDER.0 && h >= NOTICES_UNDER.1;
    let beside = w >= NOTICES_BESIDE_W && h >= SHORT_PX;
    under || beside
}

/// The map, the place's name (`title`) and the ways to hide it and bring it
/// back. A computer hides it with the button beside the name, and a button
/// takes the corner until the map is wanted again. A phone keeps that corner
/// button, which opens and hides the map under the other buttons.
///
/// The canvas stays in the page while it is hidden: it has no size then, and
/// the scene draws nothing on it.
///
/// `whole` says whether the whole map is open, and `on_expand` opens it.
#[component]
pub fn Minimap(
    lang: RwSignal<Lang>,
    title: Signal<String>,
    canvas: NodeRef<Canvas>,
    whole: RwSignal<bool>,
    on_expand: Callback<()>,
) -> impl IntoView {
    let side = |v: Result<wasm_bindgen::JsValue, _>| v.ok().and_then(|v| v.as_f64());
    let open = RwSignal::new(
        side(window().inner_width())
            .zip(side(window().inner_height()))
            .is_none_or(|(w, h)| open_at_start(w, h)),
    );
    view! { <MapAndButtons lang title canvas open whole on_expand /> }
}

/// What [`Minimap`] shows for `open`. It asks nothing of the browser before
/// a press, so the tests can read its HTML.
///
/// The corner button says in `aria-expanded` whether the map is open. The
/// "×" does not: it is there only while the map is, as in every other panel.
#[component]
fn MapAndButtons(
    lang: RwSignal<Lang>,
    title: Signal<String>,
    canvas: NodeRef<Canvas>,
    open: RwSignal<bool>,
    whole: RwSignal<bool>,
    on_expand: Callback<()>,
) -> impl IntoView {
    let root = NodeRef::<Div>::new();
    // Book ch. 13 (closures): it captures two signals, both `Copy`, so the
    // two buttons below can each have the same closure.
    let toggle = Callback::new(move |()| {
        open.update(|o| *o = !*o);
        // The button just pressed may be gone: the focus goes to the one
        // that undoes it, once the page has drawn the change.
        request_animation_frame(move || focus_shown_button(root));
    });
    let label = Signal::derive(move || t(lang.get(), minimap_label(!open.get())));
    view! {
        <div class="mini" class:open=move || open.get() node_ref=root>
            <div class="mini-btn">
                <IconButton icon=Icon::Map label expanded=open on_press=toggle
                    tip=TipSide::Left />
            </div>
            <div class="mini-map">
                <Panel>
                    <canvas node_ref=canvas aria-hidden="true"></canvas>
                    <div class="mini-foot">
                        // A name longer than three lines is cut; `title` keeps
                        // it whole.
                        <span title=move || title.get()>{move || title.get()}</span>
                        <div class="mini-grow">
                            <Button label=Signal::derive(move || t(lang.get(), "minimap-expand"))
                                name=Signal::derive(move || t(lang.get(), "minimap-expand-name"))
                                popup=whole on_press=on_expand />
                        </div>
                        <IconButton icon=Icon::Close label on_press=toggle tip=TipSide::Below />
                    </div>
                </Panel>
            </div>
        </div>
    }
}

/// The buttons that show and hide the map: the corner's and the "×".
const TOGGLES: &str = ".mini-btn button, .mini-foot > .ui-tipped button";

/// The button that opens the whole map.
const EXPAND: &str = ".mini-grow button";

/// Gives the focus to the one button on screen that shows or hides the map.
fn focus_shown_button(root: NodeRef<Div>) {
    // A frame later, the minimap itself may be gone.
    if let Some(root) = root.try_get_untracked().flatten()
        && let Some(button) = shown(&root, TOGGLES)
    {
        let _ = button.focus();
    }
}

/// The whole map closed: the focus goes back to the button that opened it.
/// The map around it may be hidden by now (a turned phone, the chat's
/// sheet); then to the button that shows it.
///
/// This is for someone on the keyboard. Closed with the mouse or a finger,
/// the button would hold the focus unseen, and the next Enter would open the
/// map again instead of the chat.
pub fn focus_expand() {
    let Some(root) = document().query_selector(".mini").ok().flatten() else {
        return;
    };
    let Some(button) = shown(&root, EXPAND).or_else(|| shown(&root, TOGGLES)) else {
        return;
    };
    let _ = button.focus();
    if !shows_focus(&button) {
        let _ = button.blur();
    }
}

/// The first element of `root` for `selector` that is on screen.
fn shown(root: &Element, selector: &str) -> Option<HtmlElement> {
    let found = root.query_selector_all(selector).ok()?;
    // Book ch. 13 (iterators): `find` stops at the first button with a size;
    // a hidden one has none.
    (0..found.length())
        .filter_map(|i| found.item(i)?.dyn_into::<HtmlElement>().ok())
        .find(|b| b.offset_width() > 0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::css;

    #[test]
    fn the_corner_button_says_whether_the_map_is_open() {
        // The opening tag of each button, in the order of the page.
        let buttons = |open: bool| -> Vec<String> {
            let html = view! {
                <MapAndButtons
                    lang=RwSignal::new(Lang::En)
                    title=Signal::stored("Plaza".to_string())
                    canvas=NodeRef::new()
                    open=RwSignal::new(open)
                    whole=RwSignal::new(false)
                    on_expand=Callback::new(|()| {})
                />
            }
            .to_html();
            html.split("<button")
                .skip(1)
                .filter_map(|rest| rest.split('>').next())
                .map(str::to_string)
                .collect()
        };
        for (open, name, state) in [
            (false, "Show map", "aria-expanded=\"false\""),
            (true, "Hide map", "aria-expanded=\"true\""),
        ] {
            let [corner, _expand, close] = &buttons(open)[..] else {
                panic!("three buttons");
            };
            assert!(corner.contains(state), "{corner}");
            assert!(
                corner.contains(&format!("aria-label=\"{name}\"")),
                "{corner}"
            );
            // It opens no dialog, and the "×" has no state to say.
            assert!(!corner.contains("aria-haspopup"), "{corner}");
            assert!(!close.contains("aria-expanded"), "{close}");
        }
    }

    #[test]
    fn expand_says_what_it_opens_and_whether_it_is_open() {
        for (lang, word, name) in [
            (Lang::Pt, "ampliar", "ampliar o mapa"),
            (Lang::En, "expand", "expand the map"),
        ] {
            // Said out loud, the name has the word on the button, so voice
            // control finds it.
            assert!(name.contains(word));
            for whole in [false, true] {
                let html = view! {
                    <MapAndButtons
                        lang=RwSignal::new(lang)
                        title=Signal::stored("Praça Lambda".to_string())
                        canvas=NodeRef::new()
                        open=RwSignal::new(true)
                        whole=RwSignal::new(whole)
                        on_expand=Callback::new(|()| {})
                    />
                }
                .to_html();
                let (_, from) = html.split_once("mini-grow").expect("the button");
                let (button, _) = from.split_once("</button>").expect("its end");
                for part in [
                    format!("aria-label=\"{name}\""),
                    format!("aria-expanded=\"{whole}\""),
                    "aria-haspopup=\"dialog\"".to_string(),
                    word.to_string(),
                ] {
                    assert!(button.contains(&part), "{part}: {button}");
                }
            }
        }
    }

    /// On a phone the band that names the island you land on covers the
    /// corner for a moment. The button and its map wait for it together, so
    /// the button never says "open" with no map on screen.
    #[test]
    fn map_and_button_wait_for_the_band_together() {
        let css = css::rules(&css::read("styles/minimap.css"));
        let phone = "@media (max-width:699px),(max-height:479px)";
        let seen = |selector| css::value(&css, phone, selector, "visibility");
        assert_eq!(seen("main.landing .mini"), Some("hidden"));
        for alone in ["main.landing .mini-map", "main.landing .mini-btn"] {
            assert_eq!(seen(alone), None, "{alone}");
        }
    }

    #[test]
    fn the_map_starts_open_only_on_a_computer() {
        assert!(open_at_start(1000.0, 800.0));
        assert!(!open_at_start(390.0, 844.0));
        // A phone on its side is wide enough, but not tall enough.
        assert!(!open_at_start(844.0, 390.0));
        assert!(!open_at_start(1300.0, 479.0));
    }

    #[test]
    fn the_map_starts_open_only_where_the_notices_miss_it() {
        // Three notices would cover it here.
        assert!(!open_at_start(700.0, 480.0));
        // Under the map: wide enough and tall enough, to the pixel.
        assert!(open_at_start(820.0, 680.0));
        assert!(!open_at_start(819.0, 680.0));
        assert!(!open_at_start(820.0, 679.0));
        // Beside it: then a low window will do.
        assert!(open_at_start(1240.0, 480.0));
        assert!(!open_at_start(1239.0, 480.0));
    }
}
