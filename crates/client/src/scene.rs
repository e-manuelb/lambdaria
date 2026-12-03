//! The game canvas: the plaza drawn from the tile cache, the players on it
//! and their names, filling the window at a whole-number scale, with the
//! camera on your own player.
//!
//! Nothing is drawn while nothing changes. A walk or a fade starts a
//! `requestAnimationFrame` loop, which stops by itself once the world is
//! still again.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use lambdaria_shared::map::{Map, plaza};
use lambdaria_shared::protocol::ServerMsg;
use wasm_bindgen::JsCast;
use wasm_bindgen::closure::Closure;
use web_sys::{CanvasRenderingContext2d, HtmlCanvasElement};

use crate::render::cache::{SpriteCache, TileCache, context, draw_map};
use crate::render::camera::{Camera, pick_scale};
use crate::render::palette::Palette;
use crate::render::sprite::SpriteKey;
use crate::render::tiles::TILE_PX;
use crate::world::{Drawn, World};

/// Names above the players, in CSS pixels: readable on a 360 pt phone.
const NAME_FONT_PX: f64 = 12.0;
/// Space between the name and the edge of its backing, in CSS pixels.
const NAME_PAD_PX: f64 = 4.0;
/// How far above the tile the bottom of the name backing sits, in art
/// pixels; the sprite's head starts at the top of its tile.
const NAME_GAP_ART: i32 = 2;

/// The plaza on the canvas.
pub struct Scene {
    canvas: HtmlCanvasElement,
    map: &'static Map,
    palette: Palette,
    /// The whole map, already drawn (see `cache::draw_map`).
    layer: HtmlCanvasElement,
    // Book ch. 15 (`RefCell`): the scene is shared through an `Rc`, which
    // only hands out `&Scene`. `RefCell` still lets the world and the cache
    // change, with the borrow rules checked at run time.
    world: RefCell<World>,
    sprites: RefCell<SpriteCache>,
    /// Whether a frame is already requested, so a burst of messages asks
    /// for only one.
    frame_pending: Cell<bool>,
    /// The spawn tile in art pixels: the camera's focus before `Welcome`.
    spawn: (i32, i32),
}

/// The current time in milliseconds, on the same clock as the
/// `requestAnimationFrame` timestamps.
fn now_ms() -> f64 {
    web_sys::window()
        .and_then(|w| w.performance())
        .map_or(0.0, |p| p.now())
}

impl Scene {
    fn new(canvas: HtmlCanvasElement) -> Option<Scene> {
        let map = plaza();
        let palette = Palette::plaza();
        let mut cache = TileCache::new(palette.clone());
        let layer = draw_map(map, &mut cache)?;
        let spawn = map.spawn();
        let center = |t: u16| i32::from(t) * TILE_PX + TILE_PX / 2;
        Some(Scene {
            canvas,
            map,
            sprites: RefCell::new(SpriteCache::new(palette.character)),
            palette,
            layer,
            world: RefCell::new(World::new()),
            frame_pending: Cell::new(false),
            spawn: (center(spawn.x), center(spawn.y)),
        })
    }

    /// Hands a room message from the server to the world and redraws.
    pub fn on_server_msg(self: &Rc<Self>, msg: ServerMsg) {
        self.world.borrow_mut().apply(msg, now_ms());
        self.request_frame();
    }

    /// Asks the browser for one animation frame, unless one is pending.
    fn request_frame(self: &Rc<Self>) {
        if self.frame_pending.replace(true) {
            return;
        }
        let Some(window) = web_sys::window() else {
            return;
        };
        // Book ch. 13 (closures): `move` gives the closure its own `Rc` of
        // the scene. A frame callback runs once, so `once_into_js` frees it
        // after that call.
        let scene = Rc::clone(self);
        let callback = Closure::once_into_js(move |t: f64| scene.frame(t));
        if window
            .request_animation_frame(callback.unchecked_ref())
            .is_err()
        {
            self.frame_pending.set(false);
        }
    }

    /// One animation frame: draw, then ask for another only while something
    /// still walks or fades. Otherwise the loop stops here and the page
    /// stays idle until the next message or resize.
    fn frame(self: &Rc<Self>, now: f64) {
        self.frame_pending.set(false);
        let busy = self.world.borrow_mut().tick(now);
        self.draw(now);
        if busy {
            self.request_frame();
        }
    }

    /// Sizes the canvas to the window in device pixels and draws the visible
    /// part of the map, the players and their names.
    fn draw(&self, now: f64) {
        let dpr = web_sys::window().map_or(1.0, |w| w.device_pixel_ratio());
        // The canvas fills the window by CSS; its pixel buffer is made the
        // same size in device pixels, so one canvas pixel is one screen pixel.
        let to_device = |css: i32| (f64::from(css) * dpr).round().max(1.0) as u32;
        let (w, h) = (
            to_device(self.canvas.client_width()),
            to_device(self.canvas.client_height()),
        );
        if self.canvas.width() != w || self.canvas.height() != h {
            self.canvas.set_width(w);
            self.canvas.set_height(h);
        }
        let world = self.world.borrow();
        let focus = world.your_pos(now).map_or(self.spawn, |p| {
            let art = |t: f64| (t * f64::from(TILE_PX)).round() as i32 + TILE_PX / 2;
            (art(p.x), art(p.y))
        });
        let scale = pick_scale(w, h);
        let screen = (w as i32, h as i32);
        let map_size = (self.map.width(), self.map.height());
        let cam = Camera::follow(focus, map_size, screen, scale as i32);

        let Some(ctx) = context(&self.canvas) else {
            return;
        };
        let _ = ctx.set_transform(1.0, 0.0, 0.0, 1.0, 0.0, 0.0);
        ctx.set_global_alpha(1.0);
        ctx.set_fill_style_str(&self.palette.ink.css());
        ctx.fill_rect(0.0, 0.0, w.into(), h.into());
        // Without smoothing, scaling keeps every art pixel a sharp square.
        ctx.set_image_smoothing_enabled(false);
        let s = f64::from(scale);
        // From here on, one unit is one art pixel, with the camera's corner
        // at the origin.
        let _ = ctx.set_transform(s, 0.0, 0.0, s, f64::from(-cam.x) * s, f64::from(-cam.y) * s);
        let _ = ctx.draw_image_with_html_canvas_element(&self.layer, 0.0, 0.0);

        let players = world.drawn(now);
        self.draw_players(&ctx, &players);
        let _ = ctx.set_transform(1.0, 0.0, 0.0, 1.0, 0.0, 0.0);
        self.draw_names(&ctx, &players, &cam, dpr);
        ctx.set_global_alpha(1.0);
    }

    /// Each player is one blit of a cached sprite, back to front.
    fn draw_players(&self, ctx: &CanvasRenderingContext2d, players: &[Drawn<'_>]) {
        let mut sprites = self.sprites.borrow_mut();
        let pal = *sprites.palette();
        for p in players {
            let key = SpriteKey::new(p.look, p.facing, p.frame, &pal);
            let Some(sprite) = sprites.get(key) else {
                continue;
            };
            // Whole art pixels keep the sprite sharp while it walks.
            let x = (p.pos.x * f64::from(TILE_PX)).round();
            let y = (p.pos.y * f64::from(TILE_PX)).round();
            ctx.set_global_alpha(p.alpha);
            let _ = ctx.draw_image_with_html_canvas_element(sprite, x, y);
        }
    }

    /// The names, light text on a dark rounded backing, centred above each
    /// player. Drawn in screen pixels, so the text stays the same size at
    /// every scale.
    fn draw_names(
        &self,
        ctx: &CanvasRenderingContext2d,
        players: &[Drawn<'_>],
        cam: &Camera,
        dpr: f64,
    ) {
        let pal = &self.palette.character;
        let font_px = (NAME_FONT_PX * dpr).round();
        let pad = (NAME_PAD_PX * dpr).round();
        let box_h = font_px + pad;
        ctx.set_font(&format!("600 {font_px}px system-ui, sans-serif"));
        ctx.set_text_align("center");
        ctx.set_text_baseline("middle");
        let art = f64::from(TILE_PX);
        let s = f64::from(cam.scale);
        for p in players {
            let cx = ((p.pos.x * art).round() + art / 2.0 - f64::from(cam.x)) * s;
            let bottom = ((p.pos.y * art).round() - f64::from(NAME_GAP_ART + cam.y)) * s;
            let text_w = ctx.measure_text(p.name).map_or(0.0, |m| m.width());
            let box_w = text_w + 2.0 * pad;
            ctx.set_global_alpha(p.alpha);
            ctx.set_fill_style_str(&pal.name_backing.css());
            rounded_rect(
                ctx,
                cx - box_w / 2.0,
                bottom - box_h,
                box_w,
                box_h,
                box_h / 2.0,
            );
            ctx.fill();
            ctx.set_fill_style_str(&pal.name_text.css());
            let _ = ctx.fill_text(p.name, cx, bottom - box_h / 2.0);
        }
    }
}

/// A rectangle with round corners of radius `r`, as a path ready to fill.
fn rounded_rect(ctx: &CanvasRenderingContext2d, x: f64, y: f64, w: f64, h: f64, r: f64) {
    let r = r.min(w / 2.0).min(h / 2.0);
    ctx.begin_path();
    ctx.move_to(x + r, y);
    let _ = ctx.arc_to(x + w, y, x + w, y + h, r);
    let _ = ctx.arc_to(x + w, y + h, x, y + h, r);
    let _ = ctx.arc_to(x, y + h, x, y, r);
    let _ = ctx.arc_to(x, y, x + w, y, r);
    ctx.close_path();
}

/// Draws the plaza on `canvas` and redraws it whenever the window changes
/// size. Returns the scene, so the network can hand it room messages.
pub fn start(canvas: HtmlCanvasElement) -> Option<Rc<Scene>> {
    let scene = Scene::new(canvas)?;
    // Book ch. 15 (`Rc`): the resize handler, the frame callbacks and the
    // network all need the scene. `Rc` lets them share one value, freed
    // when the last owner goes.
    let scene = Rc::new(scene);
    scene.request_frame();

    let window = web_sys::window()?;
    // Book ch. 13 (closures): `move` gives the closure its own `Rc` clone of
    // the scene, so it can still draw after `start` returns.
    let on_resize = Closure::<dyn Fn()>::new({
        let scene = Rc::clone(&scene);
        move || scene.request_frame()
    });
    let _ = window.add_event_listener_with_callback("resize", on_resize.as_ref().unchecked_ref());
    // The handler lives as long as the page, so it is never freed.
    on_resize.forget();
    Some(scene)
}

#[cfg(test)]
mod tests {
    use lambdaria_shared::map::Tile;

    use crate::render::paint::Recorder;
    use crate::render::palette::Palette;
    use crate::render::tiles::{self, Neighbors, TILE_PX, TileKey};

    /// The favicon: one plaza grass tile (look 0, nothing around it) as an
    /// SVG, one `<rect>` per rectangle, drawn by the same code as the map.
    fn grass_favicon_svg() -> String {
        let key = TileKey {
            tile: Tile::Grass,
            floor: Tile::Grass,
            variant: 0,
            odd_col: false,
            odd_row: false,
            window: false,
            chimney: false,
            near: Neighbors {
                up: None,
                down: None,
                left: None,
                right: None,
            },
        };
        let mut rec = Recorder::default();
        tiles::draw(&mut rec, &key, &Palette::plaza());
        // Book ch. 13 (iterators): `map` turns each rectangle into a line of
        // SVG and `collect` joins them into one `String`.
        let rects: String = rec
            .rects
            .iter()
            .map(|r| {
                format!(
                    "  <rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" fill=\"{}\"/>\n",
                    r.x,
                    r.y,
                    r.w,
                    r.h,
                    r.color.css()
                )
            })
            .collect();
        format!(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {TILE_PX} {TILE_PX}\" \
             shape-rendering=\"crispEdges\">\n{rects}</svg>\n"
        )
    }

    // The favicon is the grass tile, written as SVG. If the tile changes,
    // regenerate the file with the ignored test below:
    //   cargo test -p lambdaria-client write_favicon -- --ignored
    #[test]
    fn favicon_is_the_grass_tile() {
        assert_eq!(include_str!("../favicon.svg"), grass_favicon_svg());
    }

    #[test]
    #[ignore = "writes crates/client/favicon.svg; run it only to regenerate"]
    fn write_favicon() {
        // `CARGO_MANIFEST_DIR` is this crate's folder, set by Cargo at
        // compile time.
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/favicon.svg");
        std::fs::write(path, grass_favicon_svg()).expect("write favicon.svg");
    }

    #[test]
    fn favicon_svg_is_opaque_grass() {
        let svg = grass_favicon_svg();
        assert!(svg.starts_with("<svg "));
        assert!(
            !svg.contains("rgba("),
            "the favicon has no see-through parts"
        );
    }
}
