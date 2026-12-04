//! The game canvas: the plaza drawn from the tile cache, the players on it
//! and their names, filling the window at a whole-number scale, with the
//! camera on your own player.
//!
//! The view is isometric (spec 11, ADR 018): `render/iso.rs` places each
//! tile's 64 × 32 diamond, `render/depth.rs` orders what stands on the map
//! and `render/camera.rs` picks the part on screen. Until the isometric art
//! arrives (M1.5 Tasks 7, 8 and 10), the old top-down drawings are reused:
//! the cached map and the layer of life are drawn through a transform that
//! turns each 32 × 32 square into its diamond, and the characters stand on
//! the projected tiles.
//!
//! The layer of life (`render/life.rs`) always moves: smoke, birds, water
//! and the night light. So a `requestAnimationFrame` loop runs as long as
//! the tab is visible, and stops while it is hidden. Each frame is one blit
//! of the cached map, the particles, a few glow sprites and the players.
//!
//! It also turns browser input into moves: a click or tap on a tile (pointer
//! events cover mouse and touch together) and the arrows or WASD. The
//! decisions are in `input.rs`; this file only wires the events.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use lambdaria_shared::map::{Map, plaza, spawn_of};
use lambdaria_shared::protocol::{ClientMsg, ServerMsg};
use wasm_bindgen::JsCast;
use wasm_bindgen::closure::Closure;
use web_sys::{
    CanvasRenderingContext2d, Event, EventTarget, HtmlCanvasElement, HtmlElement, KeyboardEvent,
    PointerEvent,
};

use crate::input::{self, Click, Dir, KeyStep, Keys, Markers, Seq, Taps};
use crate::net::Link;
use crate::render::cache::{FramePaint, LifeSprites, SpriteCache, TileCache, context, draw_map};
use crate::render::camera::{Camera, pick_scale};
use crate::render::depth::{self, Drawable, Footprint};
use crate::render::iso::{self, Origin, Rect};
use crate::render::life::night::{self, Lights};
use crate::render::life::{self, Life, View};
use crate::render::marker;
use crate::render::palette::Palette;
use crate::render::sprite::SpriteKey;
use crate::render::stand_in::display_map;
use crate::render::tiles::TILE_PX;
use crate::world::{Drawn, World};

/// Names above the players, 12 CSS pixels: readable on a 360 pt phone.
/// The names are drawn in CSS pixels (see `draw_names`), so the font is
/// one fixed string, never built per frame.
const NAME_FONT: &str = "600 12px system-ui, sans-serif";
/// The font size in `NAME_FONT`, in CSS pixels.
const NAME_FONT_PX: f64 = 12.0;
/// Space between the name and the edge of its backing, in CSS pixels.
const NAME_PAD_PX: f64 = 4.0;
/// How far above the sprite's top the bottom of the name backing sits, in
/// world pixels.
const NAME_GAP_ART: i32 = 2;
/// Where tile (0, 0)'s top corner is in the world. Any point works; the
/// camera follows the player and clamps to the map wherever it is.
const ORIGIN: Origin = Origin { x: 0, y: 0 };
/// The old top-down sprite is `TILE_PX` square with the feet at its bottom.
/// It is drawn with its feet this many pixels below the top corner of its
/// tile's diamond: the middle of the diamond, a little lower so the feet
/// sit on the tile, not on its far edge.
const FEET_BELOW_CORNER: i32 = 20;

/// A player as the depth sort sees it: its footprint and where its sprite
/// goes in the world.
// Book ch. 5 (structs): a small struct that borrows a `Drawn` (the `'a`
// lifetime) and adds the world position its sprite is drawn at.
struct Standing<'a> {
    player: &'a Drawn<'a>,
    /// The sprite's top-left corner, in whole world pixels.
    at: (i32, i32),
}

impl<'a> Standing<'a> {
    fn new(player: &'a Drawn<'a>) -> Standing<'a> {
        let (x, y) = iso::point_to_screen(ORIGIN, (player.pos.x, player.pos.y));
        // Whole world pixels keep the sprite sharp while it walks, and match
        // the camera, which rounds the same focus (see `Scene::draw`).
        let (x, y) = (x.round() as i32, y.round() as i32);
        Standing {
            player,
            at: (x - TILE_PX / 2, y + FEET_BELOW_CORNER - TILE_PX),
        }
    }
}

// Book ch. 10 (traits): implementing `Drawable` is all it takes for the
// depth sort and the culling to handle players.
impl Drawable for Standing<'_> {
    fn footprint(&self) -> Footprint {
        // A walking player covers both tiles it is between.
        Footprint::at(self.player.pos.x, self.player.pos.y)
    }

    fn tie_key(&self) -> i32 {
        // The feet's height on screen: the lower one is in front.
        self.at.1
    }

    fn bounds(&self) -> Rect {
        Rect {
            x: self.at.0,
            y: self.at.1,
            w: TILE_PX,
            h: TILE_PX,
        }
    }
}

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
    /// The spawn tile, in tiles: the camera's focus before `Welcome`.
    spawn: (f64, f64),
    /// The camera of the last frame drawn: a click means the tile shown
    /// under it.
    camera: Cell<Option<Camera>>,
    /// The connection, to send your moves; set once connected.
    link: RefCell<Option<Link>>,
    keys: RefCell<Keys>,
    /// Pointer presses that may become taps.
    taps: RefCell<Taps>,
    seq: RefCell<Seq>,
    markers: RefCell<Markers>,
    /// The ambient particles and where they come from.
    life: RefCell<Life>,
    /// The glows and cloud shadow, drawn once.
    life_sprites: LifeSprites,
    /// The local hour and when it was read (`performance.now()`), so the
    /// clock is read about once a second, not every frame.
    clock: Cell<Option<(f64, f64)>>,
    /// The hour forced by `?hour=H`, in debug builds only.
    forced_hour: Option<f64>,
}

/// The current time in milliseconds, on the same clock as the
/// `requestAnimationFrame` timestamps.
fn now_ms() -> f64 {
    web_sys::window()
        .and_then(|w| w.performance())
        .map_or(0.0, |p| p.now())
}

/// The browser's local time of day in hours, `13.5` at 13:30.
fn clock_hour() -> f64 {
    // `js_sys` comes with `web-sys` (re-exported), so this adds no crate.
    let date = web_sys::js_sys::Date::new_0();
    f64::from(date.get_hours()) + f64::from(date.get_minutes()) / 60.0
}

/// Whether the page's tab is hidden (another tab, or a minimised window).
fn tab_hidden() -> bool {
    web_sys::window()
        .and_then(|w| w.document())
        .is_some_and(|d| d.hidden())
}

impl Scene {
    fn new(canvas: HtmlCanvasElement) -> Option<Scene> {
        let map = plaza();
        // Drawn with the objects shown as M1 tiles; moves are planned on
        // the real map.
        let shown = display_map(map);
        let palette = Palette::plaza();
        let mut cache = TileCache::new(palette.clone());
        let layer = draw_map(&shown, &mut cache)?;
        let life_sprites = LifeSprites::new(&palette)?;
        let spawn = spawn_of(map);
        // A different sky on every load; the tests seed `Life` themselves.
        let seed = (web_sys::js_sys::Math::random() * 9_007_199_254_740_992.0) as u64;
        let query = web_sys::window()
            .and_then(|w| w.location().search().ok())
            .unwrap_or_default();
        Some(Scene {
            canvas,
            map,
            life: RefCell::new(Life::new(&shown, seed)),
            life_sprites,
            clock: Cell::new(None),
            forced_hour: night::hour_override(&query),
            sprites: RefCell::new(SpriteCache::new(palette.character)),
            palette,
            layer,
            world: RefCell::new(World::new()),
            frame_pending: Cell::new(false),
            spawn: (f64::from(spawn.x), f64::from(spawn.y)),
            camera: Cell::new(None),
            link: RefCell::new(None),
            keys: RefCell::new(Keys::default()),
            taps: RefCell::new(Taps::default()),
            seq: RefCell::new(Seq::default()),
            markers: RefCell::new(Markers::default()),
        })
    }

    /// Gives the scene the connection to send your moves on.
    pub fn set_link(&self, link: Link) {
        *self.link.borrow_mut() = Some(link);
    }

    /// Sends a move; `false` if it could not go out (not connected).
    fn send(&self, msg: &ClientMsg) -> bool {
        self.link
            .borrow()
            .as_ref()
            .is_some_and(|link| link.send(msg))
    }

    /// A click or tap at `(x, y)` CSS pixels from the canvas corner.
    fn on_point(self: &Rc<Self>, x: f64, y: f64) {
        let Some(cam) = self.camera.get() else {
            return;
        };
        // The canvas buffer is in device pixels and the event in CSS
        // pixels; their ratio is the device pixel ratio as the last frame
        // applied it.
        let ratio = |device: u32, css: i32| {
            if css > 0 {
                f64::from(device) / f64::from(css)
            } else {
                1.0
            }
        };
        let sx = (x * ratio(self.canvas.width(), self.canvas.client_width())).floor() as i32;
        let sy = (y * ratio(self.canvas.height(), self.canvas.client_height())).floor() as i32;
        let now = now_ms();
        // Mid-walk, plan from the tile reached by time, as the server does.
        let (from, dest) = {
            let world = self.world.borrow();
            match (world.your_tile(now), world.your_dest()) {
                (Some(from), Some(dest)) => (from, dest),
                _ => return,
            }
        };
        match input::plan_click(self.map, from, dest, cam.screen_to_tile(sx, sy)) {
            Click::Go(path) => {
                let Some(&to) = path.last() else {
                    return;
                };
                if self.send(&ClientMsg::MoveTo { to }) {
                    let mut world = self.world.borrow_mut();
                    world.predict(path, now);
                    let arrive = world.your_walk_end();
                    self.markers.borrow_mut().set_target(to, now, arrive);
                }
            }
            Click::Stay => {}
            Click::Refuse => {
                let cell = cam.screen_to_cell(sx, sy);
                self.markers.borrow_mut().set_refused(cell, now);
            }
        }
        self.request_frame();
    }

    /// A direction key went down (`down`) or up.
    fn on_key(self: &Rc<Self>, dir: Dir, down: bool, repeat: bool) {
        let now = now_ms();
        {
            let mut keys = self.keys.borrow_mut();
            if down {
                keys.press(dir, repeat, now);
            } else {
                keys.release(dir);
            }
        }
        // At once, not at the next frame: a short tap still steps.
        self.step_keys(now);
        self.request_frame();
    }

    /// Takes the step a held key owes at `now`, if any: sends it and walks
    /// it, or only turns to face a wall. A key held against a wall stalls:
    /// after the first try, each frame only compares two values.
    fn step_keys(&self, now: f64) {
        let Some(from) = self.world.borrow().your_dest() else {
            return;
        };
        if self.keys.borrow().stalled_at(from) {
            return;
        }
        let free = self.world.borrow().your_walk_end();
        let Some((heading, at)) = self.keys.borrow_mut().due(now, free) else {
            return;
        };
        match input::plan_step(self.map, from, heading) {
            KeyStep::Send(to) => {
                let seq = self.seq.borrow_mut().next();
                if self.send(&ClientMsg::Step { to, seq }) {
                    self.world.borrow_mut().predict(vec![to], at);
                }
            }
            KeyStep::Face(facing) => {
                self.world.borrow_mut().face(facing, now);
                self.keys.borrow_mut().stall(heading, from);
            }
        }
    }

    /// Forgets every held key and pointer press, for when their release
    /// events may never arrive.
    fn let_go(&self) {
        self.keys.borrow_mut().clear();
        self.taps.borrow_mut().clear();
    }

    /// Hands a room message from the server to the world and redraws.
    pub fn on_server_msg(self: &Rc<Self>, msg: ServerMsg) {
        self.world.borrow_mut().apply(msg, now_ms());
        self.request_frame();
    }

    /// Asks the browser for one animation frame, unless one is pending or
    /// the tab is hidden.
    fn request_frame(self: &Rc<Self>) {
        if tab_hidden() || self.frame_pending.replace(true) {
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

    /// One animation frame: draw, then ask for the next. The ambient life
    /// never stands still, so the loop goes on while the tab is visible;
    /// `request_frame` ends it once the tab is hidden, and the
    /// `visibilitychange` listener in `start` brings it back.
    fn frame(self: &Rc<Self>, now: f64) {
        self.frame_pending.set(false);
        self.step_keys(now);
        self.world.borrow_mut().tick(now);
        self.draw(now);
        self.request_frame();
    }

    /// The hour for the night: forced by `?hour=H` in a debug build, or the
    /// local clock, read again at most once a second.
    fn hour(&self, now: f64) -> f64 {
        if let Some(h) = self.forced_hour {
            return h;
        }
        match self.clock.get() {
            Some((at, h)) if (at..at + 1000.0).contains(&now) => h,
            _ => {
                let h = clock_hour();
                self.clock.set(Some((now, h)));
                h
            }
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
        // The camera looks at your feet: the same rounded point `Standing`
        // draws your sprite from, so you never jitter against the ground.
        let (fx, fy) = world.your_pos(now).map_or(self.spawn, |p| (p.x, p.y));
        let (fx, fy) = iso::point_to_screen(ORIGIN, (fx, fy));
        let focus = (fx.round(), fy.round() + f64::from(FEET_BELOW_CORNER));
        let scale = pick_scale(dpr);
        let screen = (w as i32, h as i32);
        let map_size = (self.map.width(), self.map.height());
        let cam = Camera::follow(focus, ORIGIN, map_size, screen, scale);
        self.camera.set(Some(cam));

        let Some(mut ctx) = context(&self.canvas) else {
            return;
        };
        let _ = ctx.set_transform(1.0, 0.0, 0.0, 1.0, 0.0, 0.0);
        ctx.set_global_alpha(1.0);
        ctx.set_fill_style_str(self.palette.ink.css_hex().as_str());
        ctx.fill_rect(0.0, 0.0, w.into(), h.into());
        // Without smoothing, scaling keeps every art pixel a sharp square.
        ctx.set_image_smoothing_enabled(false);
        // From here on, one unit is one pixel of the old top-down map, and
        // the transform lays each of its 32 × 32 squares on its diamond.
        set_ground_transform(&ctx, &cam);
        let _ = ctx.draw_image_with_html_canvas_element(&self.layer, 0.0, 0.0);
        let view = ground_view(&cam);
        let mut life = self.life.borrow_mut();
        life.tick(now, view);
        life::draw_water(
            &mut FramePaint::new(&ctx),
            life.anchors(),
            view,
            now,
            &self.palette,
        );
        self.draw_markers(&mut ctx, &world, now);
        life::draw_low(&mut FramePaint::new(&ctx), &life, now, &self.palette);

        let players = world.drawn(now);
        // Book ch. 8 (vectors): `iter().map(..).collect()` builds a new
        // vector that borrows each player.
        let standing: Vec<Standing<'_>> = players.iter().map(Standing::new).collect();
        let standing = depth::cull(standing, &cam.view());
        let order = depth::sort(&standing);
        self.draw_players(&ctx, &cam, &standing, &order);
        ctx.set_global_alpha(1.0);
        set_ground_transform(&ctx, &cam);
        life::draw_high(&mut FramePaint::new(&ctx), &life, now, &self.palette);
        self.draw_clouds(&ctx, view, now);
        let lights = Lights::at(self.hour(now));
        if lights.any() {
            self.draw_night(&ctx, &life, view, lights, now);
        }
        self.draw_names(&ctx, &standing, &cam, dpr);
        ctx.set_global_alpha(1.0);
    }

    /// The cloud shadows drifting over the part of the map on screen.
    fn draw_clouds(&self, ctx: &CanvasRenderingContext2d, view: View, now: f64) {
        let art = |tiles: u16| i32::from(tiles) * TILE_PX;
        let map_px = (art(self.map.width()), art(self.map.height()));
        let (cw, ch) = (f64::from(life::CLOUD_SIZE.0), f64::from(life::CLOUD_SIZE.1));
        for (x, y) in life::clouds(now, map_px) {
            let seen = x < f64::from(view.x + view.w)
                && x + cw > f64::from(view.x)
                && y < f64::from(view.y + view.h)
                && y + ch > f64::from(view.y);
            if seen {
                let (x, y) = (x.round(), y.round());
                let _ = ctx.draw_image_with_html_canvas_element(&self.life_sprites.cloud, x, y);
            }
        }
    }

    /// The night: a dark blue tint over the scene, then the lamp halos and
    /// the lit windows, each a blit of a cached sprite.
    fn draw_night(
        &self,
        ctx: &CanvasRenderingContext2d,
        life: &Life,
        view: View,
        lights: Lights,
        now: f64,
    ) {
        let sprites = &self.life_sprites;
        let corner = |(tx, ty): (i32, i32)| (f64::from(tx * TILE_PX), f64::from(ty * TILE_PX));
        // `multiply` darkens each pixel by the tint's colour, so the scene
        // goes darker and bluer but keeps its own colours.
        ctx.set_global_alpha(lights.tint);
        let _ = ctx.set_global_composite_operation("multiply");
        ctx.set_fill_style_str(self.palette.life.night_tint.css_hex().as_str());
        ctx.fill_rect(view.x.into(), view.y.into(), view.w.into(), view.h.into());
        // `lighter` adds the glow's light to what is under it.
        let _ = ctx.set_global_composite_operation("lighter");
        let anchors = life.anchors();
        let lamp_r = life::LAMP_HALO_R;
        for &lamp in anchors.lamps.iter().filter(|t| view.sees_tile(**t, lamp_r)) {
            let (x, y) = corner(lamp);
            // A slow, slight flicker, each lamp in its own phase.
            let flicker = 0.9 + 0.1 * (now / 300.0 + x).sin();
            ctx.set_global_alpha(lights.lamps * flicker);
            let (gx, gy) = life::LAMP_GLASS;
            let _ = ctx.draw_image_with_html_canvas_element(
                &sprites.lamp_halo,
                x + f64::from(gx - lamp_r),
                y + f64::from(gy - lamp_r),
            );
        }
        let window_r = life::WINDOW_HALO_R;
        let windows = || {
            anchors
                .windows
                .iter()
                .filter(move |t| view.sees_tile(**t, window_r))
        };
        ctx.set_global_alpha(lights.windows);
        for &window in windows() {
            let (x, y) = corner(window);
            let (gx, gy) = life::WINDOW_GLASS;
            let _ = ctx.draw_image_with_html_canvas_element(
                &sprites.window_halo,
                x + f64::from(gx - window_r),
                y + f64::from(gy - window_r),
            );
        }
        let _ = ctx.set_global_composite_operation("source-over");
        for &window in windows() {
            let (x, y) = corner(window);
            let _ = ctx.draw_image_with_html_canvas_element(&sprites.window_panes, x, y);
        }
        ctx.set_global_alpha(1.0);
    }

    /// The click markers, on the ground under the players. The target only
    /// shows while you still head for it: once the server sends you
    /// elsewhere, it goes.
    fn draw_markers(&self, ctx: &mut CanvasRenderingContext2d, world: &World, now: f64) {
        let markers = self.markers.borrow();
        let art = |(x, y): (i32, i32)| (x * TILE_PX, y * TILE_PX);
        // Book ch. 6 (`if let` chains): `if let Some(m) = ... && ...` binds
        // `m` and goes on testing it in the same condition; the block runs
        // only if every part holds. The Book's ch. 6 shows `if let` alone;
        // chaining it with `&&` is new in edition 2024.
        if let Some(m) = markers.target
            && m.progress(now).is_some()
            && world
                .your_dest()
                .is_some_and(|d| (i32::from(d.x), i32::from(d.y)) == m.cell)
        {
            ctx.set_global_alpha(1.0);
            marker::draw_target(ctx, art(m.cell), now - m.start_ms, &self.palette);
        }
        if let Some(m) = markers.refused
            && let Some(t) = m.progress(now)
        {
            // Full strength at first, then fades out.
            ctx.set_global_alpha(1.0 - t * t);
            marker::draw_refused(ctx, art(m.cell), now - m.start_ms, &self.palette);
        }
        ctx.set_global_alpha(1.0);
    }

    /// Each player is one blit of a cached sprite, in the depth `order`.
    fn draw_players(
        &self,
        ctx: &CanvasRenderingContext2d,
        cam: &Camera,
        standing: &[Standing<'_>],
        order: &[usize],
    ) {
        let s = f64::from(cam.scale);
        // One unit is one world pixel, with the camera's corner at 0, 0.
        let _ = ctx.set_transform(s, 0.0, 0.0, s, f64::from(-cam.x) * s, f64::from(-cam.y) * s);
        let mut sprites = self.sprites.borrow_mut();
        let pal = *sprites.palette();
        for &i in order {
            let Some(st) = standing.get(i) else {
                continue;
            };
            let p = st.player;
            let key = SpriteKey::new(p.look, p.facing, p.frame, &pal);
            let Some(sprite) = sprites.get(key) else {
                continue;
            };
            ctx.set_global_alpha(p.alpha);
            let (x, y) = st.at;
            let _ = ctx.draw_image_with_html_canvas_element(sprite, x.into(), y.into());
        }
    }

    /// The names, light text on a dark rounded backing, centred above each
    /// player. Drawn in CSS pixels (scaled by the device pixel ratio), so
    /// the text stays the same size at every scale.
    fn draw_names(
        &self,
        ctx: &CanvasRenderingContext2d,
        standing: &[Standing<'_>],
        cam: &Camera,
        dpr: f64,
    ) {
        let pal = &self.palette.character;
        let _ = ctx.set_transform(dpr, 0.0, 0.0, dpr, 0.0, 0.0);
        let box_h = NAME_FONT_PX + NAME_PAD_PX;
        let pad = NAME_PAD_PX;
        ctx.set_font(NAME_FONT);
        ctx.set_text_align("center");
        ctx.set_text_baseline("middle");
        // World pixels to CSS pixels.
        let s = f64::from(cam.scale) / dpr;
        let (backing, text) = (pal.name_backing.css_hex(), pal.name_text.css_hex());
        for st in standing {
            let p = st.player;
            let (x, y) = st.at;
            let cx = f64::from(x + TILE_PX / 2 - cam.x) * s;
            let bottom = f64::from(y - NAME_GAP_ART - cam.y) * s;
            let text_w = ctx.measure_text(p.name).map_or(0.0, |m| m.width());
            let box_w = text_w + 2.0 * pad;
            ctx.set_global_alpha(p.alpha);
            ctx.set_fill_style_str(backing.as_str());
            rounded_rect(
                ctx,
                cx - box_w / 2.0,
                bottom - box_h,
                box_w,
                box_h,
                box_h / 2.0,
            );
            ctx.fill();
            ctx.set_fill_style_str(text.as_str());
            let _ = ctx.fill_text(p.name, cx, bottom - box_h / 2.0);
        }
    }
}

/// Lays the old top-down map on the isometric grid: a point `(u, v)` of the
/// 32-pixels-per-tile map goes to world `(u − v, (u + v) / 2)`, which puts
/// each tile's square exactly on its 64 × 32 diamond (`iso::tile_to_screen`
/// with `ORIGIN`), then the camera and the scale apply.
fn set_ground_transform(ctx: &CanvasRenderingContext2d, cam: &Camera) {
    let s = f64::from(cam.scale);
    let o = cam.origin();
    let (ex, ey) = (f64::from(o.x - cam.x) * s, f64::from(o.y - cam.y) * s);
    let _ = ctx.set_transform(s, s / 2.0, -s, s / 2.0, ex, ey);
}

/// The part of the old top-down map that can be on screen: the box, in its
/// pixels, around the screen's corners taken back through the ground
/// transform (`u = y + x / 2`, `v = y − x / 2`). The layer of life culls
/// its particles with it.
fn ground_view(cam: &Camera) -> View {
    let o = cam.origin();
    let (x0, y0) = (cam.x - o.x, cam.y - o.y);
    let (x1, y1) = (x0 + cam.w, y0 + cam.h);
    let u0 = y0 + x0.div_euclid(2);
    let u1 = y1 + x1.div_euclid(2) + 1;
    let v0 = y0 - x1.div_euclid(2) - 1;
    let v1 = y1 - x0.div_euclid(2) + 1;
    View {
        x: u0,
        y: v0,
        w: u1 - u0,
        h: v1 - v0,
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
    // Book ch. 13 (closures): `move` gives each closure its own `Rc` clone of
    // the scene, so it can still act after `start` returns.
    let s = Rc::clone(&scene);
    listen(&window, "resize", move |_: Event| s.request_frame());

    // Clicks and taps move on release, and only if the press was a tap:
    // a drag, a long press or a pinch moves nothing (`input::Taps`). On a
    // touch screen `touch-action: none` (index.html) keeps the browser from
    // scrolling or zooming; `prevent_default` also stops the text selection
    // and focus changes a press would start.
    let at = |e: &PointerEvent| (f64::from(e.offset_x()), f64::from(e.offset_y()));
    let s = Rc::clone(&scene);
    listen(&scene.canvas, "pointerdown", move |e: PointerEvent| {
        e.prevent_default();
        // Capturing the pointer sends its move and up events to the canvas
        // even when it leaves it, so no press is left half-finished.
        let _ = s.canvas.set_pointer_capture(e.pointer_id());
        let (x, y) = at(&e);
        let main = e.is_primary() && e.button() == 0;
        s.taps
            .borrow_mut()
            .down(e.pointer_id(), x, y, main, now_ms());
    });
    let s = Rc::clone(&scene);
    listen(&scene.canvas, "pointermove", move |e: PointerEvent| {
        let (x, y) = at(&e);
        s.taps.borrow_mut().moved(e.pointer_id(), x, y);
    });
    let s = Rc::clone(&scene);
    listen(&scene.canvas, "pointerup", move |e: PointerEvent| {
        e.prevent_default();
        let (x, y) = at(&e);
        let tap = s.taps.borrow_mut().up(e.pointer_id(), x, y, now_ms());
        if let Some((x, y)) = tap {
            s.on_point(x, y);
        }
    });
    let s = Rc::clone(&scene);
    listen(&scene.canvas, "pointercancel", move |e: PointerEvent| {
        s.taps.borrow_mut().cancel(e.pointer_id());
    });
    // Older mobile browsers without `touch-action` scroll or zoom on touch
    // events; refusing those events on the canvas stops that too.
    for kind in ["touchstart", "touchmove"] {
        listen(&scene.canvas, kind, |e: Event| e.prevent_default());
    }

    // Book ch. 13 (closures): a function that returns a closure; `down`
    // is captured, so the same code handles both key events.
    let on_key = |down: bool| {
        let s = Rc::clone(&scene);
        move |e: KeyboardEvent| {
            // Shortcuts such as Ctrl+W belong to the browser. A key-up always
            // counts, so a key is never stuck down.
            if down && (e.ctrl_key() || e.meta_key() || e.alt_key()) {
                return;
            }
            // Keys typed into a text field (a chat box, later) are text, not
            // steps. A key-up still counts, as above.
            if down && typing(&e) {
                return;
            }
            // `key` follows the keyboard layout; `code` is the physical
            // key, for layouts whose letters are not Latin.
            let Some(dir) = Dir::from_key(&e.key()).or_else(|| Dir::from_key(&e.code())) else {
                return;
            };
            // Arrows would scroll the page.
            e.prevent_default();
            s.on_key(dir, down, e.repeat());
        }
    };
    listen(&window, "keydown", on_key(true));
    listen(&window, "keyup", on_key(false));
    // Key-ups while the window is not focused never arrive: let go of all.
    let s = Rc::clone(&scene);
    listen(&window, "blur", move |_: Event| s.let_go());
    // A hidden tab stops the frame loop (see `request_frame`); showing it
    // again starts the loop anew. Hiding also lets go of every key and
    // pointer: after Cmd+Tab on macOS the key-up may never come, not even
    // a `blur`.
    let s = Rc::clone(&scene);
    let document = window.document()?;
    listen(&document, "visibilitychange", move |_: Event| {
        if tab_hidden() {
            s.let_go();
        } else {
            s.request_frame();
        }
    });
    Some(scene)
}

/// Whether a key event is aimed at a text field or other editable element.
fn typing(e: &KeyboardEvent) -> bool {
    e.target()
        .and_then(|t| t.dyn_into::<HtmlElement>().ok())
        .is_some_and(|el| input::is_typing_target(&el.tag_name(), el.is_content_editable()))
}

/// Calls `handler` for every `kind` event on `target`, as the event type
/// `E`. The handler lives as long as the page, so it is never freed.
// Book ch. 10 (generics): one function for every event type; `JsCast` is
// the trait that checks at run time that the event really is an `E`.
fn listen<E: JsCast>(target: &EventTarget, kind: &str, handler: impl Fn(E) + 'static) {
    let closure = Closure::<dyn Fn(Event)>::new(move |event: Event| {
        if let Ok(event) = event.dyn_into::<E>() {
            handler(event);
        }
    });
    let _ = target.add_event_listener_with_callback(kind, closure.as_ref().unchecked_ref());
    closure.forget();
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
