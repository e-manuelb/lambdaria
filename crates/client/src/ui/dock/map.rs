//! The world map in the dock panel (M4 Task 11): its pane next to the
//! island list and the whole map ("See the whole map"), with its legend.
//! The pixels and banners come from `render::worldmap`; this module turns
//! the panel's state into a `MapView`, and paints it on a canvas once per
//! language, zoom, progress and theme.

use std::cell::RefCell;

use lambdaria_shared::content::{IslandRef, Track};
use lambdaria_shared::lesson::Outline;
use lambdaria_shared::progress::Progress;
use lambdaria_shared::world::Visitor;
use leptos::html::Div;
use leptos::prelude::*;
use leptos::task::spawn_local;
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::JsFuture;
use web_sys::{CanvasRenderingContext2d, HtmlCanvasElement, HtmlElement};

use super::{IslandState, island_rows};
use crate::i18n::{Lang, t};
use crate::render::cache::{Capped, context, offscreen};
use crate::render::topdown::art::Pixels;
use crate::render::topdown::cache::to_canvas;
use crate::render::worldmap::{
    Banner, GOLD, Here, LabelColours, LegendItem, MAP_H, MAP_W, MapView, Names, Reach, SEA,
    banners, crop_for, island_index, paint,
};
use crate::theme::Theme;
use crate::ui::focus::{hold_focus, wrap_focus};
use crate::ui::icon::Icon;
use crate::ui::parts::{Button, IconButton, Panel, TitleBar};
use crate::visited::Visited;

/// The OpenStreetMap credit (ODbL): the map is drawn from its coastlines,
/// so the credit shows wherever the map does. It stands under the map and
/// not on it, where it could cover a track's name.
pub const CREDIT_KEY: &str = "wm-osm-credit";

/// Every key the world map adds, for the test that each one is in both
/// languages.
#[cfg(test)]
pub const NEW_KEYS: &[&str] = &[
    "wm-title",
    "wm-aria",
    "wm-here",
    "wm-further",
    "wm-route",
    "wm-link",
    "wm-pan-left",
    "wm-pan-right",
    "wm-legend",
    "wm-osm-credit",
    "dock-open-map",
];

// --- From the game's state to the map ---

/// Each track's islands as the map sees them, from the same rules as the
/// panel's list: a track the content does not have yet is left out (all
/// "coming soon").
pub fn map_reach(
    outline: &Outline,
    progress: &Progress,
    visitor: Visitor,
    visited: &Visited,
) -> Vec<(Track, Vec<Reach>)> {
    outline
        .tracks
        .iter()
        .map(|track| {
            let reach = island_rows(outline, track, progress, visitor, visited)
                .iter()
                .map(|row| match row.state {
                    IslandState::Visited | IslandState::Here => Reach::Visited,
                    IslandState::Open => Reach::Open,
                    IslandState::Soon => Reach::Soon,
                    IslandState::Locked { .. } | IslandState::SignIn => Reach::Locked,
                })
                .collect();
            (track.track, reach)
        })
        .collect()
}

/// Where `island` is on the map: its track's island at its place in the
/// content's order.
pub fn map_island(outline: &Outline, island: &IslandRef) -> Option<usize> {
    outline.tracks.iter().find_map(|track| {
        let mut order: Vec<_> = track.islands.iter().collect();
        order.sort_by_key(|i| i.order);
        let i = order.iter().position(|i| &i.island == island)?;
        island_index(track.track, i)
    })
}

/// "You are here": the island the player is on, else the plaza's dock.
pub fn here_on_map(outline: &Outline, here: Option<&IslandRef>) -> Here {
    here.and_then(|island| map_island(outline, island))
        .map_or(Here::Plaza, Here::Island)
}

/// The names on the map: each track's from the content (or its key when
/// the content has none yet), and the plaza's.
pub fn map_names(lang: Lang, outline: &Outline, your: bool) -> Names {
    let tracks = Track::ALL
        .iter()
        .map(|track| {
            outline
                .tracks
                .iter()
                .find(|t| t.track == *track)
                .map(|t| t.name.clone())
                .unwrap_or_else(|| t(lang, &format!("track-{}", track.id())))
        })
        .collect();
    Names {
        tracks,
        plaza: t(lang, "minimap-plaza"),
        your: your.then(|| t(lang, "catalog-your-track")),
    }
}

/// The browser window's width in CSS pixels.
// Book ch. 11 (`cfg`): like `#[cfg(test)]`, `target_arch` keeps code in or
// out of the build. Off the browser (the host tests that render these
// views to HTML) there is no window, and calling into it would panic.
#[cfg(target_arch = "wasm32")]
fn window_width() -> Option<f64> {
    web_sys::window()
        .and_then(|w| w.inner_width().ok())
        .and_then(|w| w.as_f64())
}

#[cfg(not(target_arch = "wasm32"))]
fn window_width() -> Option<f64> {
    None
}

/// Runs `f` once the view is in the page, and again when a signal it
/// reads changes (an effect). Off the browser there is no page and no task
/// runner for effects, so nothing runs: the host tests only read the HTML.
#[cfg(target_arch = "wasm32")]
fn on_mount(mut f: impl FnMut() + 'static) {
    Effect::new(move |_| f());
}

#[cfg(not(target_arch = "wasm32"))]
fn on_mount(_f: impl FnMut() + 'static) {}

/// Whether the screen is a phone's: the map at 1×, dragged sideways.
fn narrow() -> bool {
    window_width().is_some_and(|w| w < 700.0)
}

fn inner_width() -> i32 {
    window_width().map_or(1000, |w| w as i32)
}

// --- Painting ---

/// The part of the map a canvas shows: its top-left in map pixels and its
/// size in screen pixels, at zoom `z`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct Frame {
    z: i32,
    ox: i32,
    oy: i32,
    w: i32,
    h: i32,
}

impl Frame {
    fn whole(z: i32) -> Frame {
        Frame {
            z,
            ox: 0,
            oy: 0,
            w: MAP_W * z,
            h: MAP_H * z,
        }
    }
}

/// What a picture is made from. The last one says whether the page's font
/// was there to write the names with.
type Key = (MapView, Names, Frame, Theme, bool);

thread_local! {
    // Book ch. 15 (`RefCell`): a cache the views share and fill as they
    // draw; `thread_local!` gives each thread (the browser has one) its
    // own, so no lock is needed. A handful of pictures: a new language,
    // theme or progress makes a new one, and the cap forgets the old ones.
    static PICTURES: RefCell<Capped<Key, HtmlCanvasElement>> = RefCell::new(Capped::new(8));
}

/// The font of the names at `size` px: the interface's text font
/// (`--font-text` in styles/tokens.css), in bold.
fn label_font(size: f64) -> String {
    format!("700 {size}px \"Space Grotesk\",system-ui,sans-serif")
}

/// Whether the font of the names is loaded. A canvas does not wait for a
/// font, nor draw again when it comes: it writes with the next one of the
/// list, for good.
fn label_font_ready() -> bool {
    document().fonts().check(&label_font(13.0)).unwrap_or(true)
}

/// Asks the browser for the font of the names and waits for it.
async fn load_label_font() {
    // Book ch. 17 (async): a JavaScript `Promise` awaited as a future. If the
    // font does not come, the names keep the system's.
    let _ = JsFuture::from(document().fonts().load(&label_font(13.0))).await;
}

/// The width of `text` in `ctx`, in the font of the names at `size` px.
fn text_width(ctx: &CanvasRenderingContext2d, text: &str, size: f64) -> f64 {
    ctx.set_font(&label_font(size));
    ctx.measure_text(text).map_or(0.0, |m| m.width())
}

/// One banner: its frame, plate and badge, then its words.
fn draw_banner(
    ctx: &mut CanvasRenderingContext2d,
    b: &Banner,
    colours: &LabelColours,
    (x, y): (i32, i32),
) {
    b.paint(ctx, colours, x, y);
    ctx.set_text_baseline("middle");
    ctx.set_text_align("left");
    let mid = f64::from(y) + f64::from(b.h) / 2.0 + 1.0;
    ctx.set_fill_style_str(colours.text.css_hex().as_str());
    ctx.set_font(&label_font(b.font));
    let _ = ctx.fill_text(&b.text, f64::from(x + 6), mid);
    if let Some(sub) = &b.sub {
        ctx.set_fill_style_str(colours.badge_text.css_hex().as_str());
        ctx.set_font(&label_font(b.font - 2.5));
        let _ = ctx.fill_text(sub, f64::from(b.sub_x(x) + 3), mid);
    }
}

/// The map in `frame`, with its banners: drawn once and kept.
fn picture(
    view: &MapView,
    names: &Names,
    frame: Frame,
    theme: Theme,
    font: bool,
) -> Option<HtmlCanvasElement> {
    let key = (view.clone(), names.clone(), frame, theme, font);
    let colours = LabelColours::of(theme);
    PICTURES.with(|cache| {
        cache
            .borrow_mut()
            .get_or_make(key, || {
                let base = to_canvas(&paint(view))?;
                let (canvas, mut ctx) = offscreen(frame.w as u32, frame.h as u32)?;
                ctx.set_image_smoothing_enabled(false);
                let z = f64::from(frame.z);
                ctx.draw_image_with_html_canvas_element_and_dw_and_dh(
                    &base,
                    -f64::from(frame.ox) * z,
                    -f64::from(frame.oy) * z,
                    f64::from(MAP_W) * z,
                    f64::from(MAP_H) * z,
                )
                .ok()?;
                let measure = |text: &str, size: f64| text_width(&ctx, text, size);
                let placed = banners(view, frame.z, names, &measure);
                // The plaza's name last, over the rest (as the reference).
                for b in placed
                    .iter()
                    .filter(|b| !b.small)
                    .chain(placed.iter().filter(|b| b.small))
                {
                    if let Some((x, y)) =
                        b.in_view(frame.ox * frame.z, frame.oy * frame.z, frame.w, frame.h)
                    {
                        draw_banner(&mut ctx, b, &colours, (x, y));
                    }
                }
                Some(canvas)
            })
            .cloned()
    })
}

/// Copies a picture onto a visible canvas of the same size.
fn show(canvas: &HtmlCanvasElement, picture: &HtmlCanvasElement) {
    canvas.set_width(picture.width());
    canvas.set_height(picture.height());
    if let Some(ctx) = context(canvas) {
        let _ = ctx.draw_image_with_html_canvas_element(picture, 0.0, 0.0);
    }
}

/// A canvas showing `frame` of the map. It is drawn again when the view, the
/// frame or the theme changes, and when the font of the names comes.
#[component]
fn MapCanvas(
    lang: Lang,
    view: Signal<MapView>,
    names: Names,
    frame: Signal<Frame>,
    theme: Signal<Theme>,
) -> impl IntoView {
    let node = NodeRef::<leptos::html::Canvas>::new();
    let font = RwSignal::new(false);
    on_mount(move || {
        if label_font_ready() {
            font.set(true);
            return;
        }
        spawn_local(async move {
            load_label_font().await;
            // `try_`: the map may be closed by now, and its signal gone.
            let _ = font.try_set(label_font_ready());
        });
    });
    // Book ch. 13 (closures): the effect runs once the canvas is in the
    // page; it moves its own copy of the names.
    on_mount(move || {
        let Some(canvas) = node.get() else { return };
        let (frame, theme, font) = (frame.get(), theme.get(), font.get());
        let pic = view.with(|view| picture(view, &names, frame, theme, font));
        if let Some(pic) = pic {
            show(&canvas, &pic);
        }
    });
    // Only the corner of a frame changes while it shows, never its size.
    let Frame { w, h, .. } = frame.get_untracked();
    view! {
        <canvas node_ref=node role="img" aria-label=t(lang, "wm-aria") width=w height=h></canvas>
    }
}

/// A small pixel picture at `scale`, for the legend. It stands on the map's
/// sea, where its colours were chosen to be seen.
#[component]
fn PixelCanvas(px: Pixels, scale: i32) -> impl IntoView {
    let node = NodeRef::<leptos::html::Canvas>::new();
    let (w, h) = (px.w * scale, px.h * scale);
    on_mount(move || {
        let Some(canvas) = node.get() else { return };
        let Some(src) = to_canvas(&px) else { return };
        let Some(ctx) = context(&canvas) else { return };
        ctx.set_image_smoothing_enabled(false);
        let _ = ctx.draw_image_with_html_canvas_element_and_dw_and_dh(
            &src,
            0.0,
            0.0,
            f64::from(w),
            f64::from(h),
        );
    });
    let sea = SEA.css_hex();
    view! {
        <canvas node_ref=node aria-hidden="true" width=w height=h
            style:background=sea.as_str().to_string()></canvas>
    }
}

// --- The views ---

/// What the pane of a phone's panel leaves beside the canvas: the window's
/// margins, the panel's padding and the map's frame (styles/dock.css).
const PANE_SIDES: i32 = 2 * (6 + 12 + 2);

/// The dock panel's map pane: the whole map at 1× on a computer; on a
/// phone, a 210 px high window on the chosen track.
#[component]
pub fn DockMap(
    lang: Lang,
    view: Signal<MapView>,
    names: Names,
    theme: Signal<Theme>,
    open_whole: Callback<()>,
) -> impl IntoView {
    let phone = narrow().then(|| ((inner_width() - PANE_SIDES).clamp(200, MAP_W), 210));
    let frame = Memo::new(move |_| match phone {
        Some((w, h)) => {
            let (ox, oy) = crop_for(view.with(|v| v.selected), w, h);
            Frame { z: 1, ox, oy, w, h }
        }
        None => Frame::whole(1),
    });
    view! {
        <div class="dk-map">
            <div class="dk-frame">
                <MapCanvas lang=lang view=view names=names frame=frame.into() theme=theme />
            </div>
            <p class="wm-osm">{t(lang, CREDIT_KEY)}</p>
            <div class="dk-whole">
                <Button label=t(lang, "dock-open-map") icon=Icon::Map on_press=open_whole />
            </div>
        </div>
    }
}

/// Puts the focus back on "See the whole map", when the whole map closes.
pub fn focus_open_whole() {
    let button = document().query_selector(".dk-whole button").ok().flatten();
    // Book ch. 9 (`?` and `ok`): a failed cast becomes `None`, and with no
    // button there is nothing to focus.
    if let Some(button) = button.and_then(|b| b.dyn_into::<HtmlElement>().ok()) {
        let _ = button.focus();
    }
}

/// The whole map over the panel ("See the whole map"): 2× on a computer;
/// 1× on a phone, dragged sideways (or moved with the arrows), starting on
/// the plaza. Esc closes it and leaves the panel open.
#[component]
pub fn WholeMap(
    lang: Lang,
    view: Signal<MapView>,
    names: Names,
    theme: Signal<Theme>,
    close: Callback<()>,
) -> impl IntoView {
    let z = if narrow() { 1 } else { 2 };
    let frame = Signal::stored(Frame::whole(z));
    let window = NodeRef::<Div>::new();
    let scroller = NodeRef::<Div>::new();
    let can_left = RwSignal::new(false);
    let can_right = RwSignal::new(false);
    let update = move || {
        if let Some(el) = scroller.get_untracked() {
            let more = el.scroll_width() - el.client_width();
            can_left.set(more > PAN_FROM && el.scroll_left() > 2);
            can_right.set(more > PAN_FROM && el.scroll_left() < more - 2);
        }
    };
    // Start in the middle, on the plaza.
    on_mount(move || {
        if let Some(el) = scroller.get() {
            let more = el.scroll_width() - el.client_width();
            el.set_scroll_left(start_scroll(more));
            el.set_scroll_top(start_scroll(el.scroll_height() - el.client_height()));
            update();
        }
    });
    on_mount(move || {
        if let Some(window) = window.get() {
            let _ = window.focus();
        }
    });
    on_mount(move || hold_focus(window));
    let on_key = move |e: leptos::ev::KeyboardEvent| {
        // No key reaches the panel under the map, nor the game.
        e.stop_propagation();
        if e.key() == "Escape" {
            close.run(());
        } else if e.key() == "Tab"
            && let Some(window) = window.get_untracked()
            && wrap_focus(&window, e.shift_key())
        {
            e.prevent_default();
        }
    };
    let pan = move |dir: i32| {
        if let Some(el) = scroller.get_untracked() {
            el.set_scroll_left(el.scroll_left() + dir * 120);
            update();
            // At the end its button goes away, and the focus would go with it.
            let more = if dir < 0 { can_left } else { can_right };
            if !more.get_untracked() {
                let _ = el.focus();
            }
        }
    };
    let legend = LegendItem::ALL
        .iter()
        .map(|item| {
            let pic = match item.picture() {
                Some(px) => view! { <PixelCanvas px=px scale=2 /> }.into_any(),
                None => {
                    let (sea, gold) = (SEA.css_hex(), GOLD.css_hex());
                    let style =
                        format!("background:{};border-color:{}", sea.as_str(), gold.as_str());
                    view! { <i class="wm-yours" aria-hidden="true" style=style></i> }.into_any()
                }
            };
            view! { <span>{pic}{t(lang, item.key())}</span> }
        })
        .collect_view();
    view! {
        <div class="wm-veil" on:click=move |_| close.run(())></div>
        <div class="wm" role="dialog" aria-modal="true" aria-labelledby="wm-t" tabindex="-1"
            node_ref=window on:keydown=on_key>
            <Panel>
                <TitleBar title=t(lang, "wm-title") icon=Icon::Map id="wm-t"
                    close_label=t(lang, "dialog-close") on_close=close />
                <div class="wm-in ui-scroll">
                    <div class="wm-w">
                        <div class="wm-c" node_ref=scroller tabindex="0" role="group"
                            aria-label=t(lang, "wm-title") on:scroll=move |_| update()>
                            <MapCanvas lang=lang view=view names=names frame=frame theme=theme />
                        </div>
                        <div class="wm-pan l" hidden=move || !can_left.get()>
                            <IconButton icon=Icon::Left label=t(lang, "wm-pan-left")
                                on_press=Callback::new(move |()| pan(-1)) />
                        </div>
                        <div class="wm-pan r" hidden=move || !can_right.get()>
                            <IconButton icon=Icon::Right label=t(lang, "wm-pan-right")
                                on_press=Callback::new(move |()| pan(1)) />
                        </div>
                    </div>
                    <div class="wm-foot">
                        <p class="wm-osm">{t(lang, CREDIT_KEY)}</p>
                        <div class="wm-lg" role="group" aria-labelledby="wm-lg-t">
                            <h3 id="wm-lg-t">{t(lang, "wm-legend")}</h3>
                            {legend}
                        </div>
                    </div>
                </div>
            </Panel>
        </div>
    }
}

/// The arrows show only when more than this is hidden, in pixels. At 1000 px
/// the window's edges and a scroll bar cut about 35, and that is only sea.
const PAN_FROM: i32 = 40;

/// Where the whole map starts scrolled, out of `more` pixels to scroll:
/// the middle, where the plaza is.
fn start_scroll(more: i32) -> i32 {
    (more / 2).max(0)
}
