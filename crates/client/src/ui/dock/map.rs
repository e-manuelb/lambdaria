//! The world map in the dock panel (M4 Task 11): its pane next to the
//! island list and the whole map ("See the whole map"), with its legend.
//! The pixels and banners come from `render::worldmap`; this module turns
//! the panel's state into a `MapView`, and paints it on a canvas once per
//! language, zoom and progress.

use std::cell::RefCell;

use lambdaria_shared::content::{IslandRef, Track};
use lambdaria_shared::lesson::Outline;
use lambdaria_shared::progress::Progress;
use lambdaria_shared::world::Visitor;
use leptos::html::Div;
use leptos::prelude::*;
use web_sys::{CanvasRenderingContext2d, HtmlCanvasElement};

use super::{IslandState, island_rows};
use crate::i18n::{Lang, t};
use crate::render::cache::{Capped, context, offscreen};
use crate::render::topdown::art::Pixels;
use crate::render::topdown::cache::to_canvas;
use crate::render::worldmap::{
    Banner, Here, LegendItem, MAP_H, MAP_W, MapView, Names, Reach, banners, crop_for, island_index,
    paint,
};
use crate::ui::player_card::{CLOSE_ICON, Icon};
use crate::visited::Visited;

/// The OpenStreetMap credit (ODbL): the map is drawn from its coastlines,
/// so the credit shows wherever the map does, under the dock's pane and at
/// the end of the whole map's legend.
pub const CREDIT_KEY: &str = "wm-osm-credit";

/// The keys of the notes under the dock panel's map pane.
pub const PANE_NOTES: &[&str] = &[CREDIT_KEY];

/// The keys at the end of the whole map's legend, after its items.
pub const LEGEND_NOTES: &[&str] = &[CREDIT_KEY];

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

/// A folded map: "See the whole map" and the whole map's title.
pub const MAP_ICON: &str = concat!(
    r#"<path d="M3.5 6.5 9 4l6 2.5L20.5 4v13.5L15 20l-6-2.5L3.5 20z"/>"#,
    r#"<path d="M9 4v13.5M15 6.5V20"/>"#
);
const LEFT_ICON: &str = r#"<path d="M15 6l-6 6 6 6"/>"#;
const RIGHT_ICON: &str = r#"<path d="M9 6l6 6-6 6"/>"#;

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

type Key = (MapView, Names, Frame);

thread_local! {
    // Book ch. 15 (`RefCell`): a cache the views share and fill as they
    // draw; `thread_local!` gives each thread (the browser has one) its
    // own, so no lock is needed. A handful of pictures: a new language or
    // progress makes a new one, and the cap forgets the old ones.
    static PICTURES: RefCell<Capped<Key, HtmlCanvasElement>> = RefCell::new(Capped::new(8));
}

const FONT: &str = "px system-ui,-apple-system,sans-serif";

/// The text width in `ctx`'s bold system font of `size` px.
fn text_width(ctx: &CanvasRenderingContext2d, text: &str, size: f64) -> f64 {
    ctx.set_font(&format!("800 {size}{FONT}"));
    ctx.measure_text(text).map_or(0.0, |m| m.width())
}

/// One banner: its frame, plate and badge, then its words.
fn draw_banner(ctx: &mut CanvasRenderingContext2d, b: &Banner, x: i32, y: i32) {
    b.paint(ctx, x, y);
    ctx.set_text_baseline("middle");
    ctx.set_text_align("left");
    let mid = f64::from(y) + f64::from(b.h) / 2.0 + 1.0;
    ctx.set_fill_style_str(b.text_colour().css_hex().as_str());
    ctx.set_font(&format!("800 {}{FONT}", b.font));
    let _ = ctx.fill_text(&b.text, f64::from(x + 6), mid);
    if let Some(sub) = &b.sub {
        ctx.set_fill_style_str("#1d1a24");
        ctx.set_font(&format!("800 {}{FONT}", b.font - 2.5));
        let _ = ctx.fill_text(sub, f64::from(b.sub_x(x) + 3), mid);
    }
}

/// The map in `frame`, with its banners: drawn once and kept.
fn picture(view: &MapView, names: &Names, frame: Frame) -> Option<HtmlCanvasElement> {
    let key = (view.clone(), names.clone(), frame);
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
                        draw_banner(&mut ctx, b, x, y);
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

/// A canvas showing `frame` of the map.
#[component]
fn MapCanvas(lang: Lang, view: MapView, names: Names, frame: Frame) -> impl IntoView {
    let node = NodeRef::<leptos::html::Canvas>::new();
    // Book ch. 13 (closures): the effect runs once the canvas is in the
    // page; it moves its own copies of the view and the names.
    on_mount(move || {
        if let Some(canvas) = node.get()
            && let Some(pic) = picture(&view, &names, frame)
        {
            show(&canvas, &pic);
        }
    });
    view! {
        <canvas node_ref=node role="img" aria-label=t(lang, "wm-aria")
            width=frame.w height=frame.h
            style=format!("width:{}px;height:{}px", frame.w, frame.h)></canvas>
    }
}

/// A small pixel picture at `scale`, for the legend.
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
    view! { <canvas node_ref=node aria-hidden="true" width=w height=h></canvas> }
}

// --- The views ---

/// The dock panel's map pane: the whole map at 1× on a computer; on a
/// phone, a 210 px high window on the chosen track.
#[component]
pub fn DockMap(lang: Lang, view: MapView, names: Names, open_whole: Callback<()>) -> impl IntoView {
    let frame = if narrow() {
        // The panel's padding and the map's frame on each side.
        let w = (inner_width() - 28).clamp(200, MAP_W);
        let h = 210;
        let (ox, oy) = crop_for(view.selected, w, h);
        Frame { z: 1, ox, oy, w, h }
    } else {
        Frame::whole(1)
    };
    let notes = PANE_NOTES
        .iter()
        .map(|key| view! { <p class="wm-osm">{t(lang, key)}</p> })
        .collect_view();
    view! {
        <div class="dk-map">
            <MapCanvas lang=lang view=view names=names frame=frame />
            {notes}
            <button class="alink sm wmlink" type="button" on:click=move |_| open_whole.run(())>
                <Icon paths=MAP_ICON />{t(lang, "dock-open-map")}
            </button>
        </div>
    }
}

/// The whole map over the panel ("See the whole map"): 2× on a computer;
/// 1× on a phone, dragged sideways (or moved with the arrows), starting on
/// the plaza.
#[component]
pub fn WholeMap(lang: Lang, view: MapView, names: Names, close: Callback<()>) -> impl IntoView {
    let z = if narrow() { 1 } else { 2 };
    let frame = Frame::whole(z);
    let scroller = NodeRef::<Div>::new();
    let can_left = RwSignal::new(false);
    let can_right = RwSignal::new(false);
    let update = move || {
        if let Some(el) = scroller.get() {
            let more = el.scroll_width() - el.client_width();
            can_left.set(more > 2 && el.scroll_left() > 2);
            can_right.set(more > 2 && el.scroll_left() < more - 2);
        }
    };
    // Start in the middle, on the plaza.
    on_mount(move || {
        if let Some(el) = scroller.get() {
            let more = el.scroll_width() - el.client_width();
            el.set_scroll_left(start_scroll(more));
            update();
        }
    });
    let pan = move |dir: i32| {
        if let Some(el) = scroller.get() {
            el.set_scroll_left(el.scroll_left() + dir * 120);
            update();
        }
    };
    let legend = LegendItem::ALL
        .iter()
        .map(|item| {
            let pic = match item.picture() {
                Some(px) => view! { <PixelCanvas px=px scale=2 /> }.into_any(),
                None => view! { <i class="wm-yours" aria-hidden="true"></i> }.into_any(),
            };
            view! { <span>{pic}{t(lang, item.key())}</span> }
        })
        .collect_view();
    let notes = LEGEND_NOTES
        .iter()
        .map(|key| view! { <small class="wm-osm">{t(lang, key)}</small> })
        .collect_view();
    view! {
        <div class="scrim wm-scrim" on:click=move |_| close.run(())></div>
        <div class="cat wm" role="dialog" aria-modal="true" aria-labelledby="wm-t">
            <div class="cat-h">
                <span class="bk"><Icon paths=MAP_ICON /></span>
                <h2 id="wm-t">{t(lang, "wm-title")}</h2>
                <button class="icon-btn" type="button" aria-label=t(lang, "dialog-close")
                    on:click=move |_| close.run(())>
                    <Icon paths=CLOSE_ICON />
                </button>
            </div>
            <div class="wm-w">
                <div class="wm-c" node_ref=scroller on:scroll=move |_| update()>
                    <MapCanvas lang=lang view=view names=names frame=frame />
                </div>
                <button class="wm-pan l" type="button" aria-label=t(lang, "wm-pan-left")
                    hidden=move || !can_left.get() on:click=move |_| pan(-1)>
                    <Icon paths=LEFT_ICON />
                </button>
                <button class="wm-pan r" type="button" aria-label=t(lang, "wm-pan-right")
                    hidden=move || !can_right.get() on:click=move |_| pan(1)>
                    <Icon paths=RIGHT_ICON />
                </button>
            </div>
            <div class="wm-lg" role="group" aria-label=t(lang, "wm-legend")>{legend}{notes}</div>
        </div>
    }
}

/// Where the whole map starts scrolled, out of `more` pixels to scroll:
/// the middle, where the plaza is.
fn start_scroll(more: i32) -> i32 {
    (more / 2).max(0)
}
