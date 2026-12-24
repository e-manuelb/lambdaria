//! The minimap's panel in the top right corner (M4.6 Task 8): the map, the
//! place's name under it and the button that hides it. The scene paints the
//! canvas (`draw_minimap` in scene.rs). Where each thing stands is in
//! styles/minimap.css.

use leptos::html::{Canvas, Div};
use leptos::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::HtmlElement;

use crate::app::minimap_label;
use crate::chat_log::WIDE_PX;
use crate::i18n::{Lang, t};
use crate::ui::icon::Icon;
use crate::ui::parts::{IconButton, Panel, TipSide};

/// Under this height the window is a phone's on its side, as in
/// styles/minimap.css.
const SHORT_PX: f64 = 480.0;

/// Whether the map starts open in a window `w`×`h`: on a phone it would
/// cover much of the game, so it waits behind its button.
fn open_at_start(w: f64, h: f64) -> bool {
    w >= WIDE_PX && h >= SHORT_PX
}

/// The map, the place's name (`title`) and the ways to hide it and bring it
/// back. A computer hides it with the button beside the name, and a button
/// takes the corner until the map is wanted again. A phone keeps that corner
/// button, which opens and hides the map under the other buttons.
///
/// The canvas stays in the page while it is hidden: it has no size then, and
/// the scene draws nothing on it.
#[component]
pub fn Minimap(
    lang: RwSignal<Lang>,
    title: Signal<String>,
    canvas: NodeRef<Canvas>,
) -> impl IntoView {
    let side = |v: Result<wasm_bindgen::JsValue, _>| v.ok().and_then(|v| v.as_f64());
    let open = RwSignal::new(
        side(window().inner_width())
            .zip(side(window().inner_height()))
            .is_none_or(|(w, h)| open_at_start(w, h)),
    );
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
                <IconButton icon=Icon::Map label on_press=toggle tip=TipSide::Left />
            </div>
            <div class="mini-map">
                <Panel>
                    <canvas node_ref=canvas aria-hidden="true"></canvas>
                    <div class="mini-foot">
                        // A name longer than two lines is cut; `title` keeps
                        // it whole.
                        <span title=move || title.get()>{move || title.get()}</span>
                        <IconButton icon=Icon::Close label on_press=toggle tip=TipSide::Below />
                    </div>
                </Panel>
            </div>
        </div>
    }
}

/// Gives the focus to the one button of the minimap that is on screen.
fn focus_shown_button(root: NodeRef<Div>) {
    let Some(buttons) = root
        .get_untracked()
        .and_then(|el| el.query_selector_all("button").ok())
    else {
        return;
    };
    // Book ch. 13 (iterators): `find` stops at the first button with a size;
    // a hidden one has none.
    let shown = (0..buttons.length())
        .filter_map(|i| buttons.item(i)?.dyn_into::<HtmlElement>().ok())
        .find(|b| b.offset_width() > 0);
    if let Some(button) = shown {
        let _ = button.focus();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_map_starts_open_only_on_a_computer() {
        assert!(open_at_start(1000.0, 800.0));
        assert!(open_at_start(700.0, 480.0));
        assert!(!open_at_start(699.0, 800.0));
        assert!(!open_at_start(390.0, 844.0));
        // A phone on its side is wide enough, but not tall enough.
        assert!(!open_at_start(844.0, 390.0));
    }
}
