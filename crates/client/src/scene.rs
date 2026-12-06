//! The game canvas: the scene's floor and objects from the cache, the
//! players on them and their names, at 1:1 (one world pixel is one CSS
//! pixel, `dpr` device pixels), with the camera on your own player.
//!
//! The view is isometric (spec 11, ADR 018): `render/iso.rs` places each
//! tile's 64 × 32 diamond, `render/depth.rs` orders what stands on the map
//! and `render/camera.rs` picks the part on screen. The floor and every
//! static object are drawn once into offscreen canvases (`render/cache.rs`):
//! a frame blits the floor, then the objects and players in view in depth
//! order, redrawing only the animated objects. The characters
//! (`render/sprite.rs`) stand with their feet on the middle of their tile,
//! or sit on their seat; their names go on a layer above everything
//! (`render/names.rs`), and what they say goes in speech bubbles over the
//! names (`render/bubble_layout.rs`, drawn by `render/bubbles.rs`). The layer of life (`render/life.rs`) lives in the
//! same world pixels: the moving water and the fish under the objects, the
//! leaves, butterflies and birds over them, the trees' canopies swaying,
//! and the night (`render/life/night.rs`) laid over everything with the
//! halos of the lamps and windows. The click markers and the cloud shadows
//! are drawn on a top-down grid laid flat on the ground by a transform.
//!
//! The layer of life always moves, so a `requestAnimationFrame` loop runs
//! as long as the tab is visible, and stops while it is hidden. Only what
//! is in view is ticked and drawn, and the list of players drawn is one
//! buffer refilled every frame (`World::drawn_into`), shared by the scene,
//! the names and the minimap.
//!
//! It also turns browser input into moves: a click or tap on a tile (pointer
//! events cover mouse and touch together), the arrows or WASD, a tap on a
//! seat (walk next to it, then ask to sit), a tap on another player (their
//! card, M2 Task 17) and the gesture keys 1 and 2.
//! Walking onto a door asks the server to go through it, under a short
//! fade (`door.rs`). The decisions are in `input.rs`, `door.rs` and
//! `hud.rs`; this file only wires the events. And it paints the minimap
//! and works out the gesture buttons the HUD shows (`app.rs`).

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use lambdaria_shared::map::{self, Map, TilePos, maps, spawn_of};
use lambdaria_shared::protocol::{ClientMsg, Gesture, Look, PlayerId, RoomKind, ServerMsg};
use leptos::prelude::{Callable, Callback, Set, WriteSignal};
use wasm_bindgen::JsCast;
use wasm_bindgen::closure::Closure;
use web_sys::{
    CanvasRenderingContext2d, Event, EventTarget, HtmlCanvasElement, HtmlElement, KeyboardEvent,
    PointerEvent,
};

use crate::app::minimap_title;
use crate::chat_log::WIDE_PX;
use crate::door::{self, Answer, DoorTrip, Veil};
use crate::hud::{self, GestureGate, Hud};
use crate::i18n::{Lang, t};
use crate::input::{
    self, Click, Dir, KeyIntent, KeyStep, Keys, Markers, PendingSit, PlayerHit, Seq, SitDue, Tap,
    Taps,
};
use crate::net::Link;
use crate::render::bubble_layout::{self, Ask, HUD_MARGIN, MAX_W, MAX_W_PHONE, NARROW_W, Speaker};
use crate::render::bubbles::{self, BUBBLE_FONT, Bubbles, Content};
use crate::render::cache::{
    FramePaint, Freshness, LifeSprites, Placed, SceneArt, SpriteCache, context, offscreen,
};
use crate::render::camera::{Camera, TopDownCamera, pick_scale};
use crate::render::color::Rgba;
use crate::render::depth::{self, Drawable, Footprint};
use crate::render::iso::{self, Origin, Rect};
use crate::render::life::night::{self, Lights, SHADE};
use crate::render::life::top::{self, Fade};
use crate::render::life::{self, Life};
use crate::render::marker;
use crate::render::minimap::{self, Minimap};
use crate::render::names::{self, HEAD_H, HEAD_W, NameTag, PILL_H, PILL_RADIUS, Pill, pill_alpha};
use crate::render::order::{self, Backrest, DepthKey};
use crate::render::paint::Paint;
use crate::render::palette::Palette;
use crate::render::props;
use crate::render::solid::Pen;
use crate::render::sprite::{self, Arm, Facing, Pose, SpriteKey};
use crate::render::tiles::TILE_PX;
use crate::render::topdown::anchor;
use crate::render::topdown::cache::{MiniArt, TopDownState};
use crate::render::topdown::minimap::TopMinimap;
use crate::render::topdown::palette::VOID;
use crate::render::topdown::sprite::{
    self as top_sprite, Heading, Pose as TopPose, SpriteKey as TopKey,
};
use crate::render::topdown::{self, TILE, View, floors};
use crate::ui::{Anchor, Picked};
use crate::world::{Drawn, World};

/// Names above the players, 12 CSS pixels: readable on a 360 pt phone.
/// The names are drawn in CSS pixels (see `draw_names`), so the font is
/// one fixed string, never built per frame.
const NAME_FONT: &str = "600 12px system-ui, -apple-system, sans-serif";
/// A master's name tag (spec 11, the reference's labels): a gold pill
/// with a gold border and light gold text, and a yellow "!" above it.
const MASTER_PILL: &str = "rgba(90, 62, 10, 0.9)";
const MASTER_GOLD: &str = "#f2c14a";
const MASTER_TEXT: &str = "#ffe08a";
const BANG_INK: &str = "#1d1a24";

/// How the name layer measures heads and bodies, per view.
// Book ch. 5 (structs): a few settings passed as one value; `ISO` is a
// constant of the struct's type.
#[derive(Debug, Clone, Copy)]
struct NameStyle {
    /// A head's box on screen (CSS pixels), which no pill or bubble covers.
    head: (i32, i32),
    /// Half a body's width on screen, for taps.
    body_half: i32,
    /// Whether masters get the gold tag and the "!".
    masters: bool,
}

impl NameStyle {
    /// The isometric view, as in M1.5 and M2.
    const ISO: NameStyle = NameStyle {
        head: (HEAD_W, HEAD_H),
        body_half: 14,
        masters: false,
    };
}

/// A master's yellow "!" in its dark outline, its top at `top`, centred on
/// `cx` (CSS pixels); it bobs 2 pixels about three times a second.
fn draw_bang(ctx: &CanvasRenderingContext2d, cx: i32, top: i32, now: f64) {
    let (w, h) = (anchor::BANG_W, anchor::BANG_H);
    let y = top + ((now / 350.0) as i64 % 2) as i32 * 2;
    let rect = |x: i32, y: i32, w: i32, h: i32, c: &str| {
        ctx.set_fill_style_str(c);
        ctx.fill_rect(x.into(), y.into(), w.into(), h.into());
    };
    rect(cx - w / 2 - 1, y, w + 2, h + 2, BANG_INK);
    rect(cx - w / 2, y + 1, w, h, MASTER_GOLD);
    rect(cx - 1, y + 3, 3, 6, BANG_INK);
    rect(cx - 1, y + h - 3, 3, 2, BANG_INK);
}

/// Where tile (0, 0)'s top corner is in the world. Any point works; the
/// camera follows the player and clamps to the map wherever it is.
const ORIGIN: Origin = Origin { x: 0, y: 0 };
/// A character's ground point, where its feet stand, is the middle of its
/// tile's diamond: this many pixels below the diamond's top corner, as in
/// the reference (`iso-village.html` draws the feet at the tile's centre).
const GROUND_BELOW_CORNER: i32 = iso::TILE_H / 2;
/// A seated character is drawn after the seat it sits on when it faces the
/// viewer, and before it when it faces away, so the backrest is in front.
/// They share a footprint, so only the tie key orders them.
const SEATED_TIE: i32 = 64;
/// The door veil and its panel (HUD sheet, M1.5 Task 3): the veil's dark,
/// the panel's fill and border, its two lines of text and the dot that
/// marks the wait.
const VEIL: &str = "#120f18";
const PANEL_FILL: &str = "rgba(20, 16, 28, 0.78)";
const PANEL_LINE: &str = "#3a3346";
const PANEL_TITLE: &str = "#f4efe4";
const PANEL_TEXT: &str = "#cfc8dc";
const PANEL_DOT_ON: &str = "#ffd75e";
const PANEL_DOT_OFF: &str = "rgba(207, 200, 220, 0.4)";
const PANEL_TITLE_FONT: &str = "600 14px system-ui, -apple-system, sans-serif";
const PANEL_TEXT_FONT: &str = "400 13px system-ui, -apple-system, sans-serif";

/// The texts the canvas draws, translated once when the scene starts.
struct Texts {
    /// "Entering…", under the room's name on the door panel.
    entering: String,
    /// Each room's name, for the door panel.
    plaza: String,
    study_room: String,
}

impl Texts {
    fn new(lang: Lang) -> Texts {
        Texts {
            entering: t(lang, "door-entering"),
            plaza: t(lang, minimap_title(RoomKind::Plaza)),
            study_room: t(lang, minimap_title(RoomKind::StudyRoom)),
        }
    }

    fn room(&self, room: RoomKind) -> &str {
        match room {
            RoomKind::Plaza => &self.plaza,
            RoomKind::StudyRoom => &self.study_room,
        }
    }
}

/// A player's ground point in the world: the middle of the diamond under
/// `pos`, in whole world pixels. Whole pixels keep the sprite sharp while
/// it walks, and match the camera, which rounds the same focus (see
/// `Scene::draw`).
fn ground_point(pos: (f64, f64)) -> (i32, i32) {
    let (x, y) = iso::point_to_screen(ORIGIN, pos);
    (x.round() as i32, y.round() as i32 + GROUND_BELOW_CORNER)
}

/// The world row of a player's sprite top, before the bob: the feet on the
/// ground point, or the hips on the seat.
fn sprite_top(player: &Drawn, ground_y: i32, map: &Map) -> i32 {
    match player.seat {
        Some(seat) if player.pose == Pose::Sit => {
            ground_y - props::seat_height(map, seat.at) - sprite::HIP_Y
        }
        _ => ground_y - sprite::FOOT_Y,
    }
}

/// A player as the depth sort sees it: its footprint and where its sprite
/// goes in the world.
// Book ch. 10 (lifetimes in structs): a small struct that borrows a `Drawn`
// (the `'a` lifetime) and adds the world position its sprite is drawn at.
struct Standing<'a> {
    player: &'a Drawn,
    /// The ground point under the player, in world pixels.
    ground: (i32, i32),
    /// The sprite's top-left corner, bob included, in world pixels.
    at: (i32, i32),
}

impl<'a> Standing<'a> {
    fn new(player: &'a Drawn, map: &Map) -> Standing<'a> {
        let ground = ground_point((player.pos.x, player.pos.y));
        let top = sprite_top(player, ground.1, map) + player.bob;
        Standing {
            player,
            ground,
            at: (ground.0 - sprite::SPRITE_W / 2, top),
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
        // The ground point's height on screen: the lower one is in front.
        let seated = match self.player.seat {
            Some(_) if self.player.facing.front() => SEATED_TIE,
            Some(_) => -SEATED_TIE,
            None => 0,
        };
        self.ground.1 + seated
    }

    fn bounds(&self) -> Rect {
        // The whole sprite, raised arms and hops included (they are inside
        // its picture and in `at`), and the shadow under the feet. The name
        // is laid out on its own layer (`draw_names`), not culled here.
        let shadow_bottom = self.ground.1 + 3;
        let bottom = (self.at.1 + sprite::SPRITE_H).max(shadow_bottom);
        Rect {
            x: self.at.0,
            y: self.at.1,
            w: sprite::SPRITE_W,
            h: bottom - self.at.1,
        }
    }
}

/// One thing the depth sort orders: an object or a player.
// Book ch. 6 (enums with data): each variant carries what it needs, and
// `match` picks the right drawing for each.
enum Item<'a> {
    Thing(&'a Placed),
    Player(Standing<'a>),
}

// Book ch. 10 (traits): `Item` answers the depth sort's questions by
// asking whichever drawable it holds.
impl Drawable for Item<'_> {
    fn footprint(&self) -> Footprint {
        match self {
            Item::Thing(p) => p.footprint(),
            Item::Player(s) => s.footprint(),
        }
    }

    fn tie_key(&self) -> i32 {
        match self {
            Item::Thing(p) => p.tie_key(),
            Item::Player(s) => s.tie_key(),
        }
    }

    fn bounds(&self) -> Rect {
        match self {
            Item::Thing(p) => p.bounds(),
            Item::Player(s) => s.bounds(),
        }
    }
}

/// The minimap's still picture for one map and size, drawn once.
struct MiniBase {
    key: (&'static str, bool),
    layout: Minimap,
    canvas: HtmlCanvasElement,
}

/// The scene on the canvas: the map you are on, drawn from the cache.
pub struct Scene {
    canvas: HtmlCanvasElement,
    /// The minimap's canvas, inside the HUD button (`app.rs`).
    minimap: HtmlCanvasElement,
    /// Tells the HUD which room you are in, for the minimap's title.
    set_room: WriteSignal<RoomKind>,
    /// Tells the HUD how the gesture buttons and the door notice look; the
    /// last value sent, so it is only sent again when it changes.
    set_hud: WriteSignal<Hud>,
    hud: Cell<Hud>,
    /// In a `RefCell`, so the entry screen's language choice can replace
    /// them (`set_lang`) while the scene already runs behind it.
    texts: RefCell<Texts>,
    /// The map you are on, and its id.
    map: Cell<&'static Map>,
    map_id: Cell<&'static str>,
    /// The map forced by `?map=study_room`, in debug builds only.
    forced_map: Option<&'static str>,
    palette: Palette,
    // Book ch. 15 (`RefCell`): the scene is shared through an `Rc`, which
    // only hands out `&Scene`. `RefCell` still lets the world and the cache
    // change, with the borrow rules checked at run time.
    /// The floor and the objects, drawn once per scene and night.
    art: RefCell<Option<SceneArt>>,
    fresh: RefCell<Freshness>,
    mini: RefCell<Option<MiniBase>>,
    world: RefCell<World>,
    /// A small canvas for laying objects back over a window halo, made
    /// the first night it is needed.
    scratch: RefCell<Option<(HtmlCanvasElement, CanvasRenderingContext2d)>>,
    /// The players drawn this frame, refilled in place every frame.
    drawn: RefCell<Vec<Drawn>>,
    sprites: RefCell<SpriteCache>,
    /// The speech bubbles of the lines being said, each drawn once.
    bubbles: RefCell<Bubbles>,
    /// The last bubble check logged (`bubbles-check`), in debug builds.
    #[cfg(debug_assertions)]
    bubble_check: Cell<Option<bubble_layout::Check>>,
    /// Whether a frame is already requested, so a burst of messages asks
    /// for only one.
    frame_pending: Cell<bool>,
    /// The camera of the last frame drawn: a click means the tile shown
    /// under it.
    camera: Cell<Option<Camera>>,
    /// The same for the top-down view (`?view=topdown`): its inverse
    /// projection reads a click. At most one of the two is set.
    top_camera: Cell<Option<TopDownCamera>>,
    /// CSS pixels at the bottom covered by the phone's chat sheet: the
    /// camera keeps the player in the middle of the part above it.
    bottom_inset: Cell<f64>,
    /// The connection, to send your moves; set once connected.
    link: RefCell<Option<Link>>,
    keys: RefCell<Keys>,
    /// Pointer presses that may become taps.
    taps: RefCell<Taps>,
    /// Where each player on screen was drawn in the last frame (body and
    /// name pill), so a tap on one opens their card (M2 Task 17).
    hits: RefCell<Vec<PlayerHit>>,
    /// Opens a player's card (`Some`) or closes it (`None`).
    on_pick: Callback<Option<Picked>>,
    seq: RefCell<Seq>,
    markers: RefCell<Markers>,
    /// A sit asked for by a tap on a seat, sent once the walk there ends.
    pending_sit: Cell<Option<PendingSit>>,
    /// The door trip going on, from the request to the end of the fade in.
    door: Cell<Option<DoorTrip>>,
    /// When the door request goes out, while it has not yet: at once,
    /// except with the debug `?doorDelay`.
    door_send_at: Cell<Option<f64>>,
    /// The door tile you last asked to go through. Standing on it after a
    /// refusal does not ask again; walking off it forgets it.
    door_tried: Cell<Option<TilePos>>,
    /// Server messages held back while the screen fades out for a door.
    held: RefCell<Vec<ServerMsg>>,
    /// Until when the "the door didn't open" notice shows.
    toast_until: Cell<f64>,
    gestures: Cell<GestureGate>,
    /// The ambient particles and where they come from.
    life: RefCell<Life>,
    /// The glows and cloud shadow, drawn once.
    life_sprites: LifeSprites,
    /// The local hour and when it was read (`performance.now()`), so the
    /// clock is read about once a second, not every frame.
    clock: Cell<Option<(f64, f64)>>,
    /// The hour forced by `?hour=H`, in debug builds only.
    forced_hour: Option<f64>,
    /// The renderer chosen by `?view=topdown` (M1.6), in every build.
    view: View,
    /// The top-down view's cached art, minimap and scratch canvas.
    topdown: RefCell<TopDownState>,
    /// The top-down view's drawn list (objects and players in view, back
    /// to front), refilled in place every frame.
    top_drawn: RefCell<Vec<order::Drawn<TopItem>>>,
    /// `?footprints`, in debug builds: the top-down footprint overlay.
    footprints: bool,
    /// The `?sheet` and `?demo` views, in debug builds only.
    // `#[cfg(debug_assertions)]` is conditional compilation (not in the
    // Book): in a release build this field, and every line marked the same
    // way, is left out as if it were never written.
    #[cfg(debug_assertions)]
    debug: RefCell<crate::debug::Debug>,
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

/// Whether the player asked the system for less motion: the door then
/// cuts instead of fading.
fn reduced_motion() -> bool {
    web_sys::window()
        .and_then(|w| w.match_media("(prefers-reduced-motion: reduce)").ok())
        .flatten()
        .is_some_and(|m| m.matches())
}

/// A different sky on every load; the tests seed `Life` themselves.
fn life_seed() -> u64 {
    (web_sys::js_sys::Math::random() * 9_007_199_254_740_992.0) as u64
}

/// The map a room is played on.
fn map_of(room: RoomKind) -> &'static str {
    match room {
        RoomKind::Plaza => map::PLAZA,
        RoomKind::StudyRoom => map::STUDY_ROOM,
    }
}

/// The `map=` parameter of a URL query, `?map=study_room`, if it names a
/// built-in map.
pub fn parse_map(query: &str) -> Option<&'static str> {
    let value = query
        .trim_start_matches('?')
        .split('&')
        .find_map(|pair| pair.strip_prefix("map="))?;
    [map::PLAZA, map::STUDY_ROOM]
        .into_iter()
        .find(|id| *id == value)
}

/// The map forced for testing the drawing of a room. Only debug builds
/// honour it: the server still has you in the plaza, so it is for looking,
/// not for walking.
fn map_override(query: &str) -> Option<&'static str> {
    if cfg!(debug_assertions) {
        parse_map(query)
    } else {
        None
    }
}

impl Scene {
    fn new(canvas: HtmlCanvasElement, minimap: HtmlCanvasElement, hud: SceneHud) -> Option<Scene> {
        let SceneHud {
            set_room,
            set_hud,
            lang,
            on_pick,
        } = hud;
        let palette = Palette::plaza();
        let life_sprites = LifeSprites::new(&palette)?;
        let query = web_sys::window()
            .and_then(|w| w.location().search().ok())
            .unwrap_or_default();
        let forced_map = map_override(&query);
        let id = forced_map.unwrap_or(map::PLAZA);
        let map = maps().get(id)?;
        if let Some(room) = RoomKind::of_map(id) {
            set_room.set(room);
        }
        let view = View::from_query(&query);
        Some(Scene {
            canvas,
            minimap,
            set_room,
            set_hud,
            hud: Cell::new(Hud::default()),
            texts: RefCell::new(Texts::new(lang)),
            map: Cell::new(map),
            map_id: Cell::new(id),
            forced_map,
            life: RefCell::new(Life::new(map, ORIGIN, life_seed())),
            life_sprites,
            clock: Cell::new(None),
            forced_hour: night::hour_override(&query),
            view,
            topdown: RefCell::new(TopDownState::default()),
            top_drawn: RefCell::new(Vec::new()),
            footprints: topdown::footprints_flag(&query),
            #[cfg(debug_assertions)]
            debug: RefCell::new(crate::debug::Debug::from_query(&query)),
            sprites: RefCell::new(SpriteCache::new(palette.character)),
            bubbles: RefCell::new(Bubbles::default()),
            #[cfg(debug_assertions)]
            bubble_check: Cell::new(None),
            palette,
            art: RefCell::new(None),
            fresh: RefCell::new(Freshness::default()),
            mini: RefCell::new(None),
            world: RefCell::new(World::new()),
            drawn: RefCell::new(Vec::new()),
            scratch: RefCell::new(None),
            frame_pending: Cell::new(false),
            camera: Cell::new(None),
            top_camera: Cell::new(None),
            bottom_inset: Cell::new(0.0),
            link: RefCell::new(None),
            keys: RefCell::new(Keys::for_view(view)),
            taps: RefCell::new(Taps::default()),
            hits: RefCell::new(Vec::new()),
            on_pick,
            seq: RefCell::new(Seq::default()),
            markers: RefCell::new(Markers::default()),
            pending_sit: Cell::new(None),
            door: Cell::new(None),
            door_send_at: Cell::new(None),
            door_tried: Cell::new(None),
            held: RefCell::new(Vec::new()),
            toast_until: Cell::new(f64::NEG_INFINITY),
            gestures: Cell::new(GestureGate::default()),
        })
    }

    /// Moves the scene to map `id`: the next frame draws its floor and
    /// objects, the layer of life starts again there, and the minimap's
    /// title follows.
    fn enter(&self, id: &'static str) {
        let id = self.forced_map.unwrap_or(id);
        if id == self.map_id.get() {
            return;
        }
        let Some(map) = maps().get(id) else {
            return;
        };
        self.map.set(map);
        self.map_id.set(id);
        *self.life.borrow_mut() = Life::new(map, ORIGIN, life_seed());
        if let Some(room) = RoomKind::of_map(id) {
            self.set_room.set(room);
        }
    }

    /// Whether the scene is a room (an interior), not an open map.
    fn in_room(&self) -> bool {
        self.map_id.get() != map::PLAZA
    }

    /// Draws the canvas texts in `lang` from now on.
    pub fn set_lang(&self, lang: Lang) {
        *self.texts.borrow_mut() = Texts::new(lang);
    }

    /// How much of the bottom of the screen the chat sheet covers, in CSS
    /// pixels (0 with no sheet).
    pub fn set_bottom_inset(self: &Rc<Self>, css_px: f64) {
        if self.bottom_inset.replace(css_px) != css_px {
            self.request_frame();
        }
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
        // Book ch. 6 (enums/match): whichever view drew the last frame
        // reads the click with its own projection.
        let cam = match (self.camera.get(), self.top_camera.get()) {
            (Some(iso), _) => PointCamera::Iso(iso),
            (None, Some(top)) => PointCamera::Top(top),
            (None, None) => return,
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
        // Nothing moves while the server takes you through a door.
        if self.door_busy() {
            return;
        }
        // A tap on another player opens their card instead of walking
        // there (M2 Task 17); a tap anywhere else closes it.
        // Book ch. 6 (match): `tap_at` names a player or the map.
        let tap = input::tap_at(x.floor() as i32, y.floor() as i32, &self.hits.borrow());
        match tap {
            Tap::Card(id) => {
                if let Some(picked) = self.picked(id) {
                    self.on_pick.run(Some(picked));
                }
                return;
            }
            Tap::Map => self.on_pick.run(None),
        }
        // Mid-walk, plan from the tile reached by time, as the server does.
        let (from, dest, taken, yours) = {
            let world = self.world.borrow();
            match (world.your_tile(now), world.your_dest()) {
                (Some(from), Some(dest)) => (
                    from,
                    dest,
                    world.seats_taken(),
                    world.your_seat().map(|s| s.at),
                ),
                _ => return,
            }
        };
        // The tile the projection puts under the pointer (spec 12.4 and,
        // top-down, spec 11), even where a building's wall, a roof or a
        // canopy is drawn over it.
        let to = cam.screen_to_tile(sx, sy);
        // Book ch. 6 (match): each kind of tap is one arm; `Sit` binds its
        // path and seat in the pattern.
        match input::plan_tap(self.map.get(), from, dest, to, &taken, yours) {
            Click::Go(path) => {
                self.pending_sit.set(None);
                self.walk_to(path, now);
            }
            Click::Sit { path, seat } => {
                // Already walking (or standing) next to the seat: sit once
                // there. Otherwise walk next to it first.
                let stand = match path.last() {
                    Some(&last) => last,
                    None => dest,
                };
                if path.is_empty() || self.walk_to(path, now) {
                    self.pending_sit.set(Some(PendingSit { stand, seat }));
                }
                self.arrivals(now);
            }
            Click::Stay => {}
            Click::Refuse => {
                let cell = cam.screen_to_cell(sx, sy);
                self.markers.borrow_mut().set_refused(cell, now);
            }
        }
        self.request_frame();
    }

    /// The card's view of player `id`: name, look, and where their body was
    /// drawn in the last frame.
    fn picked(&self, id: PlayerId) -> Option<Picked> {
        let anchor = self.anchor_of(id)?;
        let players = self.drawn.borrow();
        let p = players.iter().find(|p| p.id == id)?;
        Some(Picked {
            id,
            name: p.name.to_string(),
            look: p.look,
            anchor,
        })
    }

    /// Where player `id` was drawn in the last frame, in CSS pixels, if on
    /// screen: the box around their body and their name pill together, so
    /// the card beside it covers neither (a moved pill can stick out past
    /// the body).
    pub fn anchor_of(&self, id: PlayerId) -> Option<Anchor> {
        // Book ch. 13 (iterators): `filter` keeps this player's boxes and
        // `reduce` folds them into one box around them all.
        let hits = self.hits.borrow();
        let r = hits
            .iter()
            .filter(|h| h.id == id)
            .map(|h| h.rect)
            .reduce(|a, b| {
                let (x, y) = (a.x.min(b.x), a.y.min(b.y));
                let right = (a.x + a.w).max(b.x + b.w);
                let bottom = (a.y + a.h).max(b.y + b.h);
                Rect {
                    x,
                    y,
                    w: right - x,
                    h: bottom - y,
                }
            })?;
        Some(Anchor {
            x: f64::from(r.x),
            y: f64::from(r.y),
            w: f64::from(r.w),
            h: f64::from(r.h),
        })
    }

    /// Draws `look` standing, facing the viewer, into `canvas` at 1:1 (one
    /// character pixel per CSS pixel, as on the map), its feet near the
    /// bottom of a `w` × `h` CSS pixel frame: the player card's portrait.
    pub fn draw_portrait(&self, canvas: &HtmlCanvasElement, look: &Look, (w, h): (u32, u32)) {
        let dpr = web_sys::window().map_or(1.0, |w| w.device_pixel_ratio());
        let scale = pick_scale(dpr).unsigned_abs();
        canvas.set_width(w * scale);
        canvas.set_height(h * scale);
        let Some(ctx) = context(canvas) else {
            return;
        };
        ctx.set_image_smoothing_enabled(false);
        let s = f64::from(scale);
        let _ = ctx.set_transform(s, 0.0, 0.0, s, 0.0, 0.0);
        let mut sprites = self.sprites.borrow_mut();
        let key = SpriteKey::new(
            look,
            Facing::FrontRight,
            Pose::Stand,
            Arm::Down,
            false,
            sprites.palette(),
        );
        if let Some(sprite) = sprites.get(key) {
            // Centred, with the feet 2 pixels above the frame's bottom.
            let x = (f64::from(w) - f64::from(sprite::SPRITE_W)) / 2.0;
            let y = f64::from(h) - 2.0 - f64::from(sprite::FOOT_Y);
            let _ = ctx.draw_image_with_html_canvas_element(sprite, x.round(), y);
        }
    }

    /// Sends a walk along `path` and walks it at once (local prediction),
    /// with the target marker. Returns whether it went out.
    fn walk_to(&self, path: Vec<TilePos>, now: f64) -> bool {
        let Some(&to) = path.last() else {
            return false;
        };
        if !self.send(&ClientMsg::MoveTo { to }) {
            return false;
        }
        let mut world = self.world.borrow_mut();
        world.predict(path, now);
        let arrive = world.your_walk_end();
        self.markers.borrow_mut().set_target(to, now, arrive);
        true
    }

    /// Whether a door trip is going on: input waits until it is over.
    fn door_busy(&self) -> bool {
        self.door.get().is_some()
    }

    /// What happens when your walk is over: a pending sit is sent, and a
    /// door under your feet is asked for. Only a door that is where your
    /// walk ends counts, not one a walk passes over (HUD sheet, Task 3).
    fn arrivals(&self, now: f64) {
        if self.door_busy() || self.forced_map.is_some() {
            return;
        }
        let (dest, end) = {
            let world = self.world.borrow();
            match world.your_dest() {
                Some(dest) => (dest, world.your_walk_end()),
                None => return,
            }
        };
        if let Some(sit) = self.pending_sit.get() {
            match sit.due(dest, end, now) {
                SitDue::Wait => {}
                SitDue::Drop => self.pending_sit.set(None),
                SitDue::Send(at) => {
                    self.pending_sit.set(None);
                    self.send(&ClientMsg::Sit { at });
                }
            }
        }
        if self.door_tried.get().is_some_and(|tried| tried != dest) {
            self.door_tried.set(None);
        }
        if now < end || self.door_tried.get() == Some(dest) {
            return;
        }
        if let Some(to) = door::door_to(self.map.get(), dest) {
            self.door_tried.set(Some(dest));
            self.start_door(to, now);
        }
    }

    /// Starts a door trip to `to`: the fade begins, and the request goes
    /// out now (or after the debug `?doorDelay`).
    fn start_door(&self, to: RoomKind, now: f64) {
        #[cfg(debug_assertions)]
        let delay = self.debug.borrow().door_delay_ms;
        #[cfg(not(debug_assertions))]
        let delay = 0.0;
        self.pending_sit.set(None);
        self.keys.borrow_mut().clear();
        self.door
            .set(Some(DoorTrip::start(to, now, reduced_motion())));
        self.door_send_at.set(Some(now + delay));
        self.send_door(now);
    }

    /// Sends the door request once it is due. If it cannot go out (not
    /// connected), the trip ends.
    fn send_door(&self, now: f64) {
        if !self.door_send_at.get().is_some_and(|at| now >= at) {
            return;
        }
        self.door_send_at.set(None);
        if !self.send(&ClientMsg::UseDoor) {
            self.door.set(None);
        }
    }

    /// Moves the door trip along at `now`: sends a delayed request, lets
    /// held messages through once the screen is dark, gives up on a
    /// request with no answer, and ends the trip after the fade in.
    fn tick_door(&self, now: f64) {
        let Some(mut trip) = self.door.get() else {
            return;
        };
        self.send_door(now);
        if trip.timed_out(now) {
            trip.answer(Answer::Refused, now);
            self.door.set(Some(trip));
        }
        self.release_held(now);
        // The trip may have changed while the messages went through.
        if let Some(trip) = self.door.get()
            && trip.veil(now).is_none()
        {
            self.door.set(None);
        }
    }

    /// Hands the held messages to the world once the door no longer holds
    /// them back.
    fn release_held(&self, now: f64) {
        if self.door.get().is_some_and(|trip| trip.holds_messages(now)) {
            return;
        }
        let held = std::mem::take(&mut *self.held.borrow_mut());
        for msg in held {
            self.apply_msg(msg, now);
        }
    }

    /// A gesture button or key: sends the gesture, unless its button is
    /// disabled, it would change nothing, or the last one went out too
    /// recently. It shows once the server sends it back.
    pub fn gesture(&self, gesture: Gesture) {
        if !hud::should_send(gesture, &self.hud.get()) {
            return;
        }
        let mut gate = self.gestures.get();
        if gate.pass(now_ms()) && self.send(&ClientMsg::Gesture { gesture }) {
            self.gestures.set(gate);
        }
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
        if self.door_busy() {
            return;
        }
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
        // Book ch. 6 (enums/match): `plan_key_step` matches on the view, and
        // here each kind of step is one arm.
        match input::plan_key_step(self.view, self.map.get(), from, heading) {
            KeyStep::Send(to) => {
                let seq = self.seq.borrow_mut().next();
                if self.send(&ClientMsg::Step { to, seq }) {
                    self.world.borrow_mut().predict(vec![to], at);
                }
            }
            KeyStep::Face(heading) => {
                // Seated in the top-down view, a key that cannot move you
                // leaves you sitting as you are: the server only stands
                // you up for a step it accepts, and spec 11 draws the
                // seated poses front and back only.
                let seated = self.world.borrow().your_seat().is_some();
                if !(seated && self.view == View::TopDown) {
                    self.world.borrow_mut().face(heading.step(), now);
                }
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
    /// While the screen fades out for a door, messages wait (`held`), so
    /// the new room never shows through a half-dark veil.
    pub fn on_server_msg(self: &Rc<Self>, msg: ServerMsg) {
        let now = now_ms();
        self.release_held(now);
        if self.door.get().is_some_and(|trip| trip.holds_messages(now)) {
            self.held.borrow_mut().push(msg);
        } else {
            self.apply_msg(msg, now);
        }
        self.request_frame();
    }

    /// Your own typing dots, on while the chat field sends `ChatTyping`
    /// and off when you clear it (`World::set_you_typing`).
    pub fn set_you_typing(&self, on: bool) {
        self.world.borrow_mut().set_you_typing(on, now_ms());
    }

    /// Applies one server message. A `Welcome` is a fresh snapshot, maybe
    /// of another room and so another map: after a door, or after a
    /// reconnect, which always lands in the plaza (ADR 020). Nothing from
    /// the room before stays: no sit or door waiting, no marker. A
    /// `Corrected` while a door request waits is the server refusing it.
    fn apply_msg(&self, msg: ServerMsg, now: f64) {
        let welcome = matches!(msg, ServerMsg::Welcome { .. });
        match &msg {
            ServerMsg::Welcome { room, .. } => {
                self.enter(map_of(room.key));
                if let Some(mut trip) = self.door.get() {
                    trip.answer(Answer::Entered, now);
                    self.door.set(Some(trip));
                }
                self.door_send_at.set(None);
                self.pending_sit.set(None);
                *self.markers.borrow_mut() = Markers::default();
                self.keys.borrow_mut().clear();
            }
            ServerMsg::Corrected { .. } => {
                if let Some(mut trip) = self.door.get()
                    && trip.waiting()
                    && self.door_send_at.get().is_none()
                {
                    trip.answer(Answer::Refused, now);
                    self.door.set(Some(trip));
                    self.toast_until.set(now + door::TOAST_MS);
                }
            }
            _ => {}
        }
        self.world.borrow_mut().apply(msg, now);
        if welcome {
            // The tile you land on counts as a door already tried: only a
            // walk of yours that ends on a door asks for it (QA, PR #92),
            // never the spot the server put you on.
            self.door_tried.set(self.world.borrow().your_dest());
        }
        // In debug builds, `?demo` adds its guests after a `Welcome`.
        #[cfg(debug_assertions)]
        if welcome && !self.in_room() {
            let mut world = self.world.borrow_mut();
            self.debug
                .borrow_mut()
                .on_welcome(&mut world, self.map.get(), now);
        }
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
        self.tick_door(now);
        #[cfg(debug_assertions)]
        self.debug_door(now);
        self.arrivals(now);
        self.step_keys(now);
        #[cfg(debug_assertions)]
        self.debug
            .borrow_mut()
            .tick(&mut self.world.borrow_mut(), now);
        self.world.borrow_mut().tick(now);
        self.draw(now);
        self.update_hud(now);
        self.request_frame();
    }

    /// `?tryDoor`, in debug builds: asks for a door from wherever you
    /// stand, a while after the `Welcome`, so the server refuses it and
    /// the notice shows, as for a forged request.
    #[cfg(debug_assertions)]
    fn debug_door(&self, now: f64) {
        let due = self.debug.borrow_mut().take_try_door(now);
        if due && !self.door_busy() {
            self.start_door(RoomKind::StudyRoom, now);
        }
    }

    /// Works out the HUD at `now` and hands it to the view if it changed.
    fn update_hud(&self, now: f64) {
        let next = {
            let world = self.world.borrow();
            let you = hud::You {
                known: world.you().is_some(),
                gesture: world.your_gesture(now),
                seated: world.your_seat().is_some(),
            };
            let (wave, dance, wave_left) = hud::buttons(you, self.door_busy());
            Hud {
                wave,
                dance,
                wave_left,
                door_refused: now < self.toast_until.get(),
            }
        };
        if next != self.hud.replace(next) {
            self.set_hud.set(next);
        }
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
    /// part of the scene, the players and their names, then the minimap.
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
        #[cfg(debug_assertions)]
        if self.debug.borrow().sheet {
            if let Some(ctx) = context(&self.canvas) {
                if self.view == View::TopDown {
                    let sprites = &mut self.topdown.borrow_mut().sprites;
                    crate::debug::draw_topdown_sheet(&self.canvas, &ctx, sprites);
                } else {
                    crate::debug::draw_sheet(&self.canvas, &ctx, &mut self.sprites.borrow_mut());
                }
            }
            return;
        }
        if self.view == View::TopDown {
            self.draw_topdown(now, dpr, (w, h));
            return;
        }
        let map = self.map.get();
        let world = self.world.borrow();
        // The camera looks at your feet: the same rounded point `Standing`
        // draws your sprite from, so you never jitter against the ground. In
        // a room you are not in (`?map=`), it looks at the room's door.
        let spawn = spawn_of(map);
        let fallback = (f64::from(spawn.x), f64::from(spawn.y));
        let (fx, fy) = world
            .your_pos(now)
            .map(|p| (p.x, p.y))
            .filter(|_| self.forced_map.is_none())
            .unwrap_or(fallback);
        let (fx, fy) = ground_point((fx, fy));
        let focus = (f64::from(fx), f64::from(fy));
        let scale = pick_scale(dpr);
        let screen = (w as i32, h as i32);
        let map_size = (map.width(), map.height());
        // The player stays in the middle of the part the chat sheet leaves
        // free, and the scene still draws under the sheet.
        let inset = (self.bottom_inset.get() * dpr).round() as i32;
        let free = (screen.0, (screen.1 - inset).max(screen.1 / 4));
        let cam = Camera::follow(focus, ORIGIN, map_size, free, scale).reach_down(screen.1);
        self.camera.set(Some(cam));
        self.top_camera.set(None);

        let lights = Lights::at(self.hour(now));
        self.refresh_art(lights.lit);
        let art = self.art.borrow();
        let Some(art) = art.as_ref() else {
            return;
        };

        let Some(mut ctx) = context(&self.canvas) else {
            return;
        };
        let _ = ctx.set_transform(1.0, 0.0, 0.0, 1.0, 0.0, 0.0);
        ctx.set_global_alpha(1.0);
        ctx.set_fill_style_str(self.palette.ink.css_hex().as_str());
        ctx.fill_rect(0.0, 0.0, w.into(), h.into());
        // Without smoothing, scaling keeps every art pixel a sharp square.
        ctx.set_image_smoothing_enabled(false);
        set_world_transform(&ctx, &cam);
        let (x, y) = art.floor_at;
        let _ = ctx.draw_image_with_html_canvas_element(&art.floor, x.into(), y.into());

        let view = cam.view();
        // Indoors there is no sky: no birds, no cloud shadows, no water.
        let outdoors = !self.in_room();
        let mut life = self.life.borrow_mut();
        if outdoors {
            life.tick(now, &view);
            let mut out = FramePaint::new(&ctx);
            life::draw_water(&mut out, life.anchors(), &view, now, &self.palette);
            life::draw_low(&mut out, &life, &view, now, &self.palette);
        }
        // The target marker lies on the ground: from here, one unit is one
        // pixel of a top-down grid, laid on the diamonds by the transform.
        set_ground_transform(&ctx, &cam);
        self.draw_markers(&mut ctx, &world, now);
        set_world_transform(&ctx, &cam);

        // The players of this frame, in the buffer kept from the last one.
        let mut players = self.drawn.borrow_mut();
        world.drawn_into(now, &mut players);
        // Book ch. 13 (iterators): `chain` joins the objects and the players
        // into one list for the depth sort.
        let items: Vec<Item<'_>> = art
            .placed
            .iter()
            .map(Item::Thing)
            .chain(players.iter().map(|p| Item::Player(Standing::new(p, map))))
            .collect();
        // Only what reaches into the view is sorted and drawn, so the
        // animated objects (fountain, smoke, swaying trees) off screen cost
        // nothing.
        let items = depth::cull(items, &view);
        let order = depth::sort(&items);
        self.draw_items(&ctx, art, &items, &order, now);
        ctx.set_global_alpha(1.0);
        if outdoors {
            life::draw_high(&mut FramePaint::new(&ctx), &life, &view, now, &self.palette);
            set_ground_transform(&ctx, &cam);
            self.draw_clouds(&ctx, ground_view(&cam), now);
        }
        if lights.any() {
            set_world_transform(&ctx, &cam);
            self.draw_night(&ctx, art, &cam, lights, (&items, &order), now);
        }
        // The "can't go there" cross goes over everything in the world: a
        // click on the fountain or a house wall must show it, not hide it
        // behind what was clicked.
        set_ground_transform(&ctx, &cam);
        self.draw_refused(&mut ctx, now);
        self.draw_names(&ctx, (&world, &players), &cam, dpr, now);
        ctx.set_global_alpha(1.0);
        if let Some(veil) = self.door.get().and_then(|trip| trip.veil(now)) {
            self.draw_veil(&ctx, veil, dpr, now);
        }
        self.draw_minimap(map, &world, &players, now);
    }

    /// One frame of the top-down view (spec 11, ADR 024), behind
    /// `?view=topdown`: the cached floor, then the standing objects and the
    /// players back to front, each object a blit of its cached picture.
    /// The characters are the square-headed sprites of spec 11
    /// (`topdown::sprite`), each picture cached once; their names, bubbles
    /// and typing dots go on top (`draw_topdown_names`). The layer of life
    /// (`life::top`): the water's glints on the floor, the swaying trees
    /// and the fountain among the objects, the smoke, butterflies and
    /// fireflies over them; by night the night art laid over the day art
    /// with the night's opacity. The camera is kept for clicks
    /// (`top_camera`).
    fn draw_topdown(&self, now: f64, dpr: f64, (w, h): (u32, u32)) {
        // No iso camera: a click must not be read with the wrong projection.
        self.camera.set(None);
        let map = self.map.get();
        let interior = self.in_room();
        let world = self.world.borrow();
        let spawn = spawn_of(map);
        // Your pixel-locked position (`World::your_px`), the very pixel your
        // sprite is drawn from, so the scenery moves under you by the same
        // whole pixels on both axes of a diagonal.
        let (fx, fy) = world
            .your_px(now)
            .filter(|_| self.forced_map.is_none())
            .unwrap_or((i32::from(spawn.x) * TILE, i32::from(spawn.y) * TILE));
        let zoom = topdown::pick_zoom(f64::from(self.canvas.client_width()), dpr);
        let screen = (w as i32, h as i32);
        let inset = (self.bottom_inset.get() * dpr).round() as i32;
        let free = (screen.0, (screen.1 - inset).max(screen.1 / 4));
        // The camera looks a little above your feet, as the maps sheet
        // frames it, from the same rounded position as your sprite.
        let focus = (f64::from(fx + 16), f64::from(fy + 8));
        let bounds = floors::camera_bounds(map, interior);
        let mut cam =
            TopDownCamera::follow_in(focus, bounds, (map.width(), map.height()), free, zoom);
        // Drawn down to the screen's bottom, under the chat sheet too.
        cam.h = (screen.1 + zoom - 1) / zoom;
        self.top_camera.set(Some(cam));

        let fade = Fade::at(self.hour(now));
        let mut td = self.topdown.borrow_mut();
        // How the cache is checked: in a debug build, the console shows one
        // line per rebuild, so a session by day shows exactly one.
        if let Some(pictures) = td.refresh(self.map_id.get(), map, interior, fade)
            && cfg!(debug_assertions)
        {
            let line = format!(
                "top-down cache: drew {pictures} pictures for {} objects of {} (night {:.2}: day art {}, night art {}); floors drawn so far: {}",
                map.objects().len(),
                self.map_id.get(),
                fade.night,
                td.day.is_some(),
                td.night.is_some(),
                td.fresh.floors + td.fresh_night.floors,
            );
            web_sys::console::log_1(&line.into());
        }
        if td.scratch.is_none() {
            td.scratch = offscreen(top_sprite::SPRITE_W as u32, top_sprite::SPRITE_H as u32);
        }
        td.life(self.map_id.get(), map, interior, life_seed)
            .life
            .tick_at(now, &cam.view(), fade.night);
        let TopDownState {
            day,
            night,
            scratch,
            sprites,
            life,
            ..
        } = &mut *td;
        // The day and the night art, each with the opacity it is laid
        // with: one of them by day or in full night, both during the fade.
        let layers = [
            day.as_ref().zip(fade.day_alpha()),
            night.as_ref().zip(fade.night_alpha()),
        ];
        // Both arts lay the scene out the same way; either gives the
        // pieces, their bounds and depth keys.
        let Some(base) = layers.iter().flatten().map(|(art, _)| *art).next() else {
            return;
        };
        let Some(ctx) = context(&self.canvas) else {
            return;
        };
        let _ = ctx.set_transform(1.0, 0.0, 0.0, 1.0, 0.0, 0.0);
        ctx.set_global_alpha(1.0);
        ctx.set_fill_style_str(VOID.css_hex().as_str());
        ctx.fill_rect(0.0, 0.0, w.into(), h.into());
        ctx.set_image_smoothing_enabled(false);
        let z = f64::from(cam.zoom);
        let _ = ctx.set_transform(z, 0.0, 0.0, z, f64::from(-cam.x) * z, f64::from(-cam.y) * z);
        for (art, alpha) in layers.iter().flatten() {
            ctx.set_global_alpha(*alpha);
            let (x, y) = art.floor_at;
            let _ = ctx.draw_image_with_html_canvas_element(&art.floor, x.into(), y.into());
        }
        let view = cam.view();
        let tint = top::tint(interior);
        let flying = life.as_ref().map(|(_, l)| l);
        if let Some(l) = flying {
            top::draw_glints(
                &mut FramePaint::new(&ctx),
                &l.water,
                &view,
                now,
                tint,
                fade.night,
            );
        }

        let mut players = self.drawn.borrow_mut();
        world.drawn_into(now, &mut players);
        // Book ch. 13 (iterators): the objects and the players become one
        // list of drawables, culled to the view and sorted by depth, in
        // the list kept from the last frame.
        let things = base.pieces.iter().enumerate().map(|(i, p)| order::Drawn {
            key: p.key,
            bounds: p.bounds,
            item: TopItem::Thing(i),
        });
        let people = players.iter().enumerate().map(|(i, p)| top_player(i, p));
        let mut list = self.top_drawn.borrow_mut();
        order::cull_and_sort_into(things.chain(people), &view, &mut list);
        let pal = self.palette.character;
        for d in list.iter() {
            match d.item {
                TopItem::Thing(i) => {
                    // The same frame of the animation in both arts.
                    let frame = base.pieces[i].anim.frame(now, base.pieces[i].frames.len());
                    for (art, alpha) in layers.iter().flatten() {
                        let Some(f) = art.pieces.get(i).and_then(|p| p.frames.get(frame)) else {
                            continue;
                        };
                        ctx.set_global_alpha(*alpha);
                        let _ = ctx.draw_image_with_html_canvas_element(
                            &f.picture,
                            f.at.0.into(),
                            f.at.1.into(),
                        );
                    }
                }
                TopItem::Player {
                    index,
                    at,
                    feet,
                    seated,
                } => {
                    let player = &players[index];
                    ctx.set_global_alpha(player.alpha);
                    if !seated {
                        top_sprite::draw_shadow(&mut FramePaint::new(&ctx), feet);
                    }
                    let key = TopKey::new(&player.look, player.act, &pal);
                    let Some(picture) = sprites.get(key) else {
                        continue;
                    };
                    // By day the sprite as it is; by night darkened by the
                    // night's picture under it, laid over the day sprite
                    // with the night's opacity during the fade.
                    for (art, alpha) in layers.iter().flatten() {
                        ctx.set_global_alpha(player.alpha * alpha);
                        match (&art.shade, scratch.as_ref()) {
                            (Some(shade), Some((canvas, sc))) => {
                                night_sprite(sc, picture, shade, art.floor_at, at);
                                let _ = ctx.draw_image_with_html_canvas_element(
                                    canvas,
                                    at.0.into(),
                                    at.1.into(),
                                );
                            }
                            _ => {
                                let _ = ctx.draw_image_with_html_canvas_element(
                                    picture,
                                    at.0.into(),
                                    at.1.into(),
                                );
                            }
                        }
                    }
                }
            }
        }
        drop(list);
        ctx.set_global_alpha(1.0);
        // Over everything standing: the smoke above the roofs, then the
        // butterflies and fireflies. A room has neither.
        if let Some(l) = flying.filter(|_| !interior) {
            let mut out = FramePaint::new(&ctx);
            top::draw_smoke(&mut out, &base.smoke, &view, now, tint, fade.night);
            top::draw_flyers(&mut out, &l.life, &view, now, tint, fade.night);
        }
        ctx.set_global_alpha(1.0);
        if self.footprints {
            draw_footprints(&ctx, map);
        }
        drop(td);
        self.draw_topdown_names(&ctx, (&world, &players), &cam, dpr, now);
        ctx.set_global_alpha(1.0);
        if let Some(veil) = self.door.get().and_then(|trip| trip.veil(now)) {
            self.draw_veil(&ctx, veil, dpr, now);
        }
        self.draw_topdown_minimap(map, &world, &players, now);
    }

    /// The names, bubbles, typing dots and masters' "!" of the top-down
    /// view, anchored to the new sprites (`topdown::anchor`), laid out and
    /// drawn as in the isometric view.
    fn draw_topdown_names(
        &self,
        ctx: &CanvasRenderingContext2d,
        (world, players): (&World, &[Drawn]),
        cam: &TopDownCamera,
        dpr: f64,
        now: f64,
    ) {
        let (view_w, view_h) = (self.canvas.client_width(), self.canvas.client_height());
        // Book ch. 13 (iterators): one tag per player whose head is on
        // screen; `filter_map` builds and filters in one pass.
        let tags: Vec<(NameTag<'_>, &Drawn)> = players
            .iter()
            .filter_map(|p| {
                let TopItem::Player {
                    at, feet, seated, ..
                } = top_player(0, p).item
                else {
                    return None;
                };
                let pose = if seated { TopPose::Sit } else { TopPose::Stand };
                let a = anchor::anchor(at, feet, &p.look, pose, (cam.x, cam.y), cam.zoom, dpr);
                let on_screen =
                    (-30..=view_w + 30).contains(&a.x) && (-40..=view_h + 10).contains(&a.head_top);
                let tag = NameTag {
                    text: &p.name,
                    x: a.x,
                    head_top: a.head_top,
                    ground: a.ground,
                    tile: (p.pos.x.round() as i32, p.pos.y.round() as i32),
                    you: p.you,
                    crown: if self.is_master(p.id) {
                        anchor::CROWN
                    } else {
                        0
                    },
                };
                on_screen.then_some((tag, p))
            })
            .collect();
        let style = NameStyle {
            head: anchor::head_size(cam.zoom, dpr),
            body_half: anchor::to_css(anchor::BODY_ART_HALF_W, cam.zoom, dpr),
            masters: true,
        };
        self.draw_name_layer(ctx, world, &tags, style, dpr, now);
    }

    /// Whether `id` is drawn as a master. No master stands in the plaza
    /// before M3; in debug builds `?bubbles` makes one guest a master.
    #[cfg(debug_assertions)]
    fn is_master(&self, id: PlayerId) -> bool {
        self.debug.borrow().is_master(id)
    }

    #[cfg(not(debug_assertions))]
    fn is_master(&self, _id: PlayerId) -> bool {
        false
    }

    /// The top-down minimap: its still picture, drawn once per map and
    /// panel size, and the players' dots.
    fn draw_topdown_minimap(&self, map: &Map, world: &World, players: &[Drawn], now: f64) {
        if self.minimap.client_width() == 0 {
            return;
        }
        let wide = minimap::is_wide(self.canvas.client_width());
        let key = (self.map_id.get(), wide);
        let mut td = self.topdown.borrow_mut();
        if td.mini.as_ref().is_none_or(|m| m.key != key) {
            let layout = TopMinimap::new((map.width(), map.height()), wide);
            let Some((canvas, ctx)) = offscreen(layout.w as u32, layout.h as u32) else {
                return;
            };
            layout.draw_base(&mut FramePaint::new(&ctx), map, &self.palette);
            td.mini = Some(MiniArt {
                key,
                layout,
                canvas,
            });
        }
        let Some(base) = td.mini.as_ref() else {
            return;
        };
        let layout = base.layout;
        let (w, h) = (layout.w as u32, layout.h as u32);
        if self.minimap.width() != w || self.minimap.height() != h {
            self.minimap.set_width(w);
            self.minimap.set_height(h);
        }
        let Some(ctx) = context(&self.minimap) else {
            return;
        };
        ctx.clear_rect(0.0, 0.0, w.into(), h.into());
        let _ = ctx.draw_image_with_html_canvas_element(&base.canvas, 0.0, 0.0);
        if self.forced_map.is_some() {
            return;
        }
        let you = world.you();
        let others = players
            .iter()
            .filter(|p| Some(p.id) != you)
            .map(|p| (p.pos.x, p.pos.y));
        let mine = world.your_pos(now).map(|p| (p.x, p.y));
        layout.draw_dots(&mut FramePaint::new(&ctx), others, mine, &self.palette);
    }

    /// The door veil over the whole scene (the HUD stays above it, in the
    /// page), and the panel with the room's name and "Entering…" while
    /// the server takes long. Drawn in CSS pixels, like the names.
    fn draw_veil(&self, ctx: &CanvasRenderingContext2d, veil: Veil, dpr: f64, now: f64) {
        let Some(trip) = self.door.get() else {
            return;
        };
        let (w, h) = (self.canvas.client_width(), self.canvas.client_height());
        let _ = ctx.set_transform(dpr, 0.0, 0.0, dpr, 0.0, 0.0);
        ctx.set_global_alpha(veil.alpha);
        ctx.set_fill_style_str(VEIL);
        ctx.fill_rect(0.0, 0.0, w.into(), h.into());
        ctx.set_global_alpha(1.0);
        if !veil.panel {
            return;
        }
        let texts = self.texts.borrow();
        let room = texts.room(trip.to);
        let entering = texts.entering.as_str();
        let width = |font: &str, text: &str| {
            ctx.set_font(font);
            ctx.measure_text(text).map_or(0.0, |m| m.width()).ceil() as i32
        };
        let text_w = width(PANEL_TITLE_FONT, room).max(width(PANEL_TEXT_FONT, entering));
        let (x, y, pw) = door::panel_box(w, h, text_w);
        let (x, y, pw, ph) = (
            f64::from(x),
            f64::from(y),
            f64::from(pw),
            f64::from(door::PANEL_H),
        );
        ctx.set_fill_style_str(PANEL_FILL);
        rounded_rect(ctx, x, y, pw, ph, 12.0);
        ctx.fill();
        ctx.set_line_width(2.0);
        ctx.set_stroke_style_str(PANEL_LINE);
        rounded_rect(ctx, x + 1.0, y + 1.0, pw - 2.0, ph - 2.0, 11.0);
        ctx.stroke();
        ctx.set_text_align("center");
        ctx.set_text_baseline("middle");
        let cx = x + pw / 2.0;
        ctx.set_font(PANEL_TITLE_FONT);
        ctx.set_fill_style_str(PANEL_TITLE);
        let _ = ctx.fill_text(room, cx, y + 22.0);
        ctx.set_font(PANEL_TEXT_FONT);
        ctx.set_fill_style_str(PANEL_TEXT);
        let _ = ctx.fill_text(entering, cx, y + 42.0);
        // Three dots under the text, one lit in turn, three times a second.
        let lit = (now / 1000.0 * 3.0) as i64 % 3;
        for i in 0..3 {
            ctx.set_fill_style_str(if i == lit {
                PANEL_DOT_ON
            } else {
                PANEL_DOT_OFF
            });
            let dx = cx.round() - 14.0 + 10.0 * i as f64;
            ctx.fill_rect(dx, y + 58.0, 4.0, 4.0);
        }
    }

    /// Draws the floor and the object pictures again if the scene or the
    /// night changed since they were drawn; otherwise does nothing.
    fn refresh_art(&self, lit: bool) {
        let id = self.map_id.get();
        if !self.fresh.borrow().stale(id, lit) {
            return;
        }
        let art = SceneArt::draw(self.map.get(), self.in_room(), ORIGIN, lit, &self.palette);
        let pictures = art.as_ref().map_or(0, SceneArt::pictures);
        let mut fresh = self.fresh.borrow_mut();
        fresh.drawn(id, lit, pictures);
        // How the cache is checked: in a debug build, the console shows one
        // line per rebuild, so a session by day shows exactly one.
        if cfg!(debug_assertions) {
            let objects = self.map.get().objects().len();
            let line = format!(
                "scene cache: drew the floor of {id} ({}) and {pictures} pictures for {objects} objects; floors drawn so far: {}, pictures: {}",
                if lit { "night" } else { "day" },
                fresh.floors,
                fresh.pictures,
            );
            web_sys::console::log_1(&line.into());
        }
        *self.art.borrow_mut() = art;
    }

    /// The objects and players in view, back to front: a cached picture
    /// per static object, the animated ones drawn now, one sprite per
    /// player.
    fn draw_items(
        &self,
        ctx: &CanvasRenderingContext2d,
        art: &SceneArt,
        items: &[Item<'_>],
        order: &[usize],
        now: f64,
    ) {
        let mut sprites = self.sprites.borrow_mut();
        let pal = *sprites.palette();
        let objects = self.map.get().objects();
        let t = now / 1000.0;
        for &i in order {
            match items.get(i) {
                Some(Item::Thing(p)) => {
                    ctx.set_global_alpha(1.0);
                    if let Some((picture, (x, y))) = art.picture(p) {
                        match p.sway {
                            Some(cut) => {
                                draw_swaying(ctx, picture, (x, y), cut, life::sway(now, p.at));
                            }
                            None => {
                                let _ = ctx.draw_image_with_html_canvas_element(
                                    picture,
                                    x.into(),
                                    y.into(),
                                );
                            }
                        }
                    }
                    let Some(o) = objects.get(p.object) else {
                        continue;
                    };
                    let mut out = FramePaint::new(ctx);
                    let mut pen = Pen::new(&mut out, p.at);
                    if p.picture.is_none() {
                        props::draw_standing(&mut pen, o, 0, false, t, &self.palette);
                    }
                    if p.effects {
                        props::draw_effects(&mut pen, o, t, &self.palette);
                    }
                }
                Some(Item::Player(st)) => {
                    let p = st.player;
                    ctx.set_global_alpha(p.alpha);
                    if p.pose != Pose::Sit {
                        sprite::draw_shadow(&mut FramePaint::new(ctx), st.ground, &pal);
                    }
                    let key = SpriteKey::new(&p.look, p.facing, p.pose, p.arm, p.blink, &pal);
                    let Some(picture) = sprites.get(key) else {
                        continue;
                    };
                    let (x, y) = st.at;
                    let _ = ctx.draw_image_with_html_canvas_element(picture, x.into(), y.into());
                }
                None => {}
            }
        }
    }

    /// The cloud shadows drifting over the part of the map on screen.
    fn draw_clouds(&self, ctx: &CanvasRenderingContext2d, view: Rect, now: f64) {
        let map_px = life::cloud_map(self.map.get());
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

    /// The halos of the lit windows of the buildings in view, after the
    /// night shade. Each halo is added (`lighter`), then the objects drawn
    /// after its building that reach into it are laid over it again.
    fn draw_window_halos(
        &self,
        ctx: &CanvasRenderingContext2d,
        art: &SceneArt,
        view: &Rect,
        lights: Lights,
        (items, order): (&[Item<'_>], &[usize]),
        now: f64,
    ) {
        let r = life::WINDOW_HALO_R;
        // Book ch. 13 (iterators): `enumerate` gives each item's place in
        // the draw order; whatever comes later is in front of it.
        for (k, &i) in order.iter().enumerate() {
            let Some(Item::Thing(building)) = items.get(i) else {
                continue;
            };
            for g in art.glows.get(building.windows.clone()).unwrap_or_default() {
                let Some(wall) = g.window else {
                    continue;
                };
                let (x, y) = g.at;
                // The halo sprite: its cut slopes with the wall, so its lit
                // part reaches the sprite's top on one side.
                let lit = Rect {
                    x: x - r,
                    y: y - r,
                    w: 2 * r,
                    h: 2 * r,
                };
                if !lit.intersects(view) {
                    continue;
                }
                let _ = ctx.set_global_composite_operation("lighter");
                ctx.set_global_alpha(lights.windows);
                let _ = ctx.draw_image_with_html_canvas_element(
                    self.life_sprites.window_halo(wall),
                    f64::from(x - r),
                    f64::from(y - r),
                );
                let _ = ctx.set_global_composite_operation("source-over");
                ctx.set_global_alpha(1.0);
                // Book ch. 13 (closures): `in_front` keeps what is drawn after
                // the building and reaches into the halo, in draw order.
                let in_front = order[k + 1..]
                    .iter()
                    .filter_map(|&j| items.get(j))
                    .filter(|item| item.bounds().intersects(&lit));
                self.cover_window(ctx, art, lit, in_front, lights, now);
            }
        }
    }

    /// Lays the objects and players `in_front` over the halo area `lit`
    /// again, shaded for the night like the rest of the scene. They are
    /// drawn into a small scratch canvas, shaded there (`source-atop`
    /// shades only their own pixels), and that canvas is laid on the scene.
    fn cover_window<'i, 'a: 'i>(
        &self,
        ctx: &CanvasRenderingContext2d,
        art: &SceneArt,
        lit: Rect,
        in_front: impl Iterator<Item = &'i Item<'a>>,
        lights: Lights,
        now: f64,
    ) {
        let mut in_front = in_front.peekable();
        if in_front.peek().is_none() {
            return;
        }
        let mut scratch = self.scratch.borrow_mut();
        if scratch.is_none() {
            *scratch = offscreen(lit.w as u32, lit.h as u32);
        }
        let Some((canvas, sc)) = scratch.as_ref() else {
            return;
        };
        let (w, h) = (f64::from(lit.w), f64::from(lit.h));
        let _ = sc.set_transform(1.0, 0.0, 0.0, 1.0, 0.0, 0.0);
        sc.clear_rect(0.0, 0.0, w, h);
        let _ = sc.set_transform(1.0, 0.0, 0.0, 1.0, f64::from(-lit.x), f64::from(-lit.y));
        let mut sprites = self.sprites.borrow_mut();
        let pal = *sprites.palette();
        for item in in_front {
            match item {
                Item::Thing(p) => {
                    if let Some((picture, (x, y))) = art.picture(p) {
                        match p.sway {
                            Some(cut) => {
                                draw_swaying(sc, picture, (x, y), cut, life::sway(now, p.at));
                            }
                            None => {
                                let _ = sc.draw_image_with_html_canvas_element(
                                    picture,
                                    x.into(),
                                    y.into(),
                                );
                            }
                        }
                    }
                }
                Item::Player(st) => {
                    let p = st.player;
                    let key = SpriteKey::new(&p.look, p.facing, p.pose, p.arm, p.blink, &pal);
                    if let Some(picture) = sprites.get(key) {
                        sc.set_global_alpha(p.alpha);
                        let (x, y) = st.at;
                        let _ = sc.draw_image_with_html_canvas_element(picture, x.into(), y.into());
                        sc.set_global_alpha(1.0);
                    }
                }
            }
        }
        let _ = sc.set_transform(1.0, 0.0, 0.0, 1.0, 0.0, 0.0);
        let _ = sc.set_global_composite_operation("source-atop");
        sc.set_global_alpha(lights.shade);
        sc.set_fill_style_str(SHADE.css_hex().as_str());
        sc.fill_rect(0.0, 0.0, w, h);
        let _ = sc.set_global_composite_operation("source-over");
        sc.set_global_alpha(1.0);
        let _ = ctx.draw_image_with_html_canvas_element(canvas, lit.x.into(), lit.y.into());
    }

    /// The night: a dark blue shade laid over the scene, then the halos of
    /// the lamps and of the lit windows (the panes themselves are lit in the
    /// cached pictures), each a blit of a cached sprite in view. A window's
    /// halo stops below the window's top, cut along its wall (no light on
    /// its own roof), and whatever stands in front of the window is laid
    /// over its halo again (`cover_window`), so no halo shines on a nearer
    /// roof (board row 82).
    fn draw_night(
        &self,
        ctx: &CanvasRenderingContext2d,
        art: &SceneArt,
        cam: &Camera,
        lights: Lights,
        drawn: (&[Item<'_>], &[usize]),
        now: f64,
    ) {
        let sprites = &self.life_sprites;
        let view = cam.view();
        // The shade is laid over the scene (`source-over`, as in the
        // reference), so a light colour dims towards a grey and keeps its
        // warmth: cream walls do not turn blue (`night::shaded`).
        ctx.set_global_alpha(lights.shade);
        ctx.set_fill_style_str(SHADE.css_hex().as_str());
        ctx.fill_rect(view.x.into(), view.y.into(), view.w.into(), view.h.into());
        if lights.windows > 0.0 {
            self.draw_window_halos(ctx, art, &view, lights, drawn, now);
        }
        // `lighter` adds the glow's light to what is under it.
        let _ = ctx.set_global_composite_operation("lighter");
        let r = life::LAMP_HALO_R;
        for g in art.glows.iter().filter(|g| g.window.is_none()) {
            let (x, y) = g.at;
            let seen = Rect {
                x: x - r,
                y: y - r,
                w: 2 * r,
                h: 2 * r,
            }
            .intersects(&view);
            if !seen {
                continue;
            }
            // A slow, slight flicker, each lamp in its own phase.
            let flicker = 0.9 + 0.1 * (now / 300.0 + f64::from(x)).sin();
            ctx.set_global_alpha(lights.lamps * flicker);
            let _ = ctx.draw_image_with_html_canvas_element(
                &sprites.lamp_halo,
                f64::from(x - r),
                f64::from(y - r),
            );
        }
        let _ = ctx.set_global_composite_operation("source-over");
        ctx.set_global_alpha(1.0);
    }

    /// The target marker, on the ground under the players. It only shows
    /// while you still head for it: once the server sends you elsewhere,
    /// it goes. The refused cross is drawn later (`draw_refused`).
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
        ctx.set_global_alpha(1.0);
    }

    /// The red cross on a tile you can't walk to, over the objects and
    /// players (the ground transform is set).
    fn draw_refused(&self, ctx: &mut CanvasRenderingContext2d, now: f64) {
        let markers = self.markers.borrow();
        if let Some(m) = markers.refused
            && let Some(t) = m.progress(now)
        {
            // Full strength at first, then fades out.
            ctx.set_global_alpha(1.0 - t * t);
            let at = (m.cell.0 * TILE_PX, m.cell.1 * TILE_PX);
            marker::draw_refused(ctx, at, now - m.start_ms, &self.palette);
            ctx.set_global_alpha(1.0);
        }
    }

    /// The names: light text on a dark pill above each player (yours on a
    /// red one), laid out by `names::layout` so that no pill covers another
    /// or a head, with a thin leader from a moved pill to its head. Drawn in
    /// CSS pixels (scaled by the device pixel ratio), so the text stays the
    /// same size at every scale, after everything else. The speech bubbles
    /// go over them (`draw_bubbles`).
    fn draw_names(
        &self,
        ctx: &CanvasRenderingContext2d,
        (world, players): (&World, &[Drawn]),
        cam: &Camera,
        dpr: f64,
        now: f64,
    ) {
        let map = self.map.get();
        // World pixels to CSS pixels.
        let s = f64::from(cam.scale) / dpr;
        let css = |v: i32| (f64::from(v) * s).round() as i32;
        let (view_w, view_h) = (self.canvas.client_width(), self.canvas.client_height());
        // Book ch. 8 (vectors) and ch. 13 (iterators): one tag per player
        // whose head is on screen, with a margin; `filter_map` builds and
        // filters in one pass. The hop of a dance is left out (`bob`), so
        // names do not bounce.
        let tags: Vec<(NameTag<'_>, &Drawn)> = players
            .iter()
            .filter_map(|p| {
                let (gx, gy) = ground_point((p.pos.x, p.pos.y));
                let hair_top = sprite::hair_top(&p.look);
                let x = css(gx - cam.x);
                let head_top = css(sprite_top(p, gy, map) + hair_top - cam.y);
                let on_screen =
                    (-30..=view_w + 30).contains(&x) && (-40..=view_h + 10).contains(&head_top);
                let tag = NameTag {
                    text: &p.name,
                    x,
                    head_top,
                    ground: css(gy - cam.y),
                    tile: (p.pos.x.round() as i32, p.pos.y.round() as i32),
                    you: p.you,
                    crown: 0,
                };
                on_screen.then_some((tag, p))
            })
            .collect();
        self.draw_name_layer(ctx, world, &tags, NameStyle::ISO, dpr, now);
    }

    /// The names of `tags`, laid out and drawn, then their bubbles: the
    /// part of `draw_names` both views share. `style` says how big the
    /// heads are on screen and whether masters get their gold tag.
    fn draw_name_layer(
        &self,
        ctx: &CanvasRenderingContext2d,
        world: &World,
        tags: &[(NameTag<'_>, &Drawn)],
        style: NameStyle,
        dpr: f64,
        now: f64,
    ) {
        let pal = &self.palette.character;
        let view_w = self.canvas.client_width();
        let _ = ctx.set_transform(dpr, 0.0, 0.0, dpr, 0.0, 0.0);
        ctx.set_font(NAME_FONT);
        ctx.set_text_align("center");
        ctx.set_text_baseline("middle");
        let list: Vec<NameTag<'_>> = tags.iter().map(|(t, _)| *t).collect();
        let text_w = |i: usize, merged: usize| {
            let text = label(&list[i], merged);
            ctx.measure_text(&text).map_or(0.0, |m| m.width()).ceil() as i32
        };
        let pills = names::layout_with(&list, view_w, style.head, text_w);
        let body = style.body_half;
        // Where each player is, for taps: the body (hair to feet, 14 px to
        // each side of the middle, as in the reference) and the pill.
        {
            let mut hits = self.hits.borrow_mut();
            hits.clear();
            hits.extend(tags.iter().map(|(tag, p)| PlayerHit {
                id: p.id,
                you: p.you,
                ground: tag.ground,
                rect: Rect {
                    x: tag.x - body,
                    y: tag.head_top - 2,
                    w: 2 * body,
                    h: tag.ground - tag.head_top + 4,
                },
            }));
            hits.extend(pills.iter().filter_map(|pill| {
                let (tag, p) = tags.get(pill.owner)?;
                Some(PlayerHit {
                    id: p.id,
                    you: p.you,
                    ground: tag.ground,
                    rect: pill.rect,
                })
            }));
        }
        // Debug builds write the other players' bodies on the canvas as
        // `data-hits="Name:x,y,w,h;..."`, so a local test script can tap
        // a player without guessing where they are drawn.
        #[cfg(debug_assertions)]
        {
            let text: String = tags
                .iter()
                .filter(|(_, p)| !p.you)
                .map(|(tag, p)| {
                    let (x, y) = (tag.x - body, tag.head_top - 2);
                    let (w, h) = (2 * body, tag.ground - tag.head_top + 4);
                    format!("{}:{x},{y},{w},{h};", p.name)
                })
                .collect();
            if self.canvas.get_attribute("data-hits").as_deref() != Some(text.as_str()) {
                let _ = self.canvas.set_attribute("data-hits", &text);
            }
        }
        // A player you do not hear has a dimmed pill (`Hidden`).
        let alpha = |pill: &Pill| {
            tags.get(pill.owner)
                .map_or(1.0, |t| pill_alpha(t.1.alpha, t.1.hidden))
        };
        // The HUD panels on screen. A pill that would sit under one is not
        // drawn (the reference's world labels do the same), so no panel
        // ever hides part of a name; the bubbles keep off them too.
        let (hud, chat_open) = hud_panels();
        let shown: Vec<&Pill> = pills
            .iter()
            .filter(|pill| !hud.iter().any(|h| h.intersects(&pill.rect)))
            .collect();
        // The leaders first, under every pill.
        ctx.set_fill_style_str(pal.name_leader.css_hex().as_str());
        for &pill in &shown {
            ctx.set_global_alpha(alpha(pill));
            for seg in &pill.leader {
                ctx.fill_rect(seg.x.into(), seg.y.into(), seg.w.into(), seg.h.into());
            }
        }
        let (backing, you, text) = (
            pal.name_backing.css_hex(),
            pal.name_you.css_hex(),
            pal.name_text.css_hex(),
        );
        for &pill in &shown {
            let Some(tag) = list.get(pill.owner) else {
                continue;
            };
            let r = pill.rect;
            // The pill is the bottom of its rectangle; a master's "!"
            // stands in the room above it (`NameTag::crown`).
            let y = r.y + r.h - PILL_H;
            let master =
                style.masters && tags.get(pill.owner).is_some_and(|t| self.is_master(t.1.id));
            ctx.set_global_alpha(alpha(pill));
            ctx.set_fill_style_str(if master {
                MASTER_PILL
            } else if tag.you {
                you.as_str()
            } else {
                backing.as_str()
            });
            rounded_rect(
                ctx,
                r.x.into(),
                y.into(),
                r.w.into(),
                PILL_H.into(),
                PILL_RADIUS,
            );
            ctx.fill();
            if master {
                ctx.set_line_width(1.0);
                ctx.set_stroke_style_str(MASTER_GOLD);
                ctx.stroke();
            }
            ctx.set_fill_style_str(if master { MASTER_TEXT } else { text.as_str() });
            let (cx, cy) = (
                f64::from(r.x) + f64::from(r.w) / 2.0,
                f64::from(y + PILL_H / 2 + 1),
            );
            let _ = ctx.fill_text(&label(tag, pill.merged), cx, cy);
            if master {
                draw_bang(ctx, cx.round() as i32, r.y, now);
            }
        }
        self.draw_bubbles(
            ctx,
            world,
            (tags, &pills),
            (&hud, chat_open, style.head),
            dpr,
            now,
        );
        #[cfg(debug_assertions)]
        if self.debug.borrow().pop_sheet {
            bubbles::draw_pop_sheet(ctx, view_w);
        }
    }

    /// The speech bubbles of the players on screen who are saying
    /// something, over their name pills, laid out by `bubble_layout` so
    /// that none covers another bubble, a pill, a head or a HUD panel.
    /// `tags` are the names on screen and `pills` their pills, as
    /// `draw_name_layer` laid them out, with the size of a head on screen,
    /// the HUD panels and whether the chat is open; the transform is
    /// already in CSS pixels.
    fn draw_bubbles(
        &self,
        ctx: &CanvasRenderingContext2d,
        world: &World,
        (tags, pills): (&[(NameTag<'_>, &Drawn)], &[Pill]),
        (hud, chat_open, (head_w, head_h)): (&[Rect], bool, (i32, i32)),
        dpr: f64,
        now: f64,
    ) {
        let mut bubbles = self.bubbles.borrow_mut();
        // A bubble's picture is kept while its line (or the dots) lasts,
        // even off screen.
        bubbles.retain(|content| match content {
            Content::Said(msg) => world.says(msg),
            Content::Typing(id) => world.types(id),
        });
        if !world.anyone_saying() {
            #[cfg(debug_assertions)]
            self.report_bubbles(bubble_layout::Check::default());
            return;
        }
        let (view_w, view_h) = (self.canvas.client_width(), self.canvas.client_height());
        let max_w = if f64::from(view_w) < WIDE_PX {
            MAX_W_PHONE
        } else {
            MAX_W
        };
        let still = reduced_motion();
        ctx.set_font(BUBBLE_FONT);
        // Book ch. 13 (iterators): each list is built from the names in
        // one pass, in the same order, so index `i` is the same player in
        // all of them.
        let heads: Vec<Rect> = tags
            .iter()
            .map(|(t, _)| Rect {
                x: t.x - head_w / 2,
                y: t.head_top,
                w: head_w,
                h: head_h,
            })
            .collect();
        let pill_rects: Vec<Rect> = pills.iter().map(|p| p.rect).collect();
        // One ask per speaker on screen, and what drawing it needs: the
        // keys of its pictures (full and narrow wrap) and how opaque it is.
        let mut asks: Vec<Ask> = Vec::new();
        let mut looks: Vec<(bubbles::Key, bubbles::Key, f64)> = Vec::new();
        for (i, (tag, p)) in tags.iter().enumerate() {
            // Typing dots, or the last line. Dots only exist after the
            // player's last line (their next `Said` clears them), so they
            // win when both are there.
            let (content, text, seq, fade) = if world.typing(p.id, now) {
                (Content::Typing(p.id), "", 0, 1.0)
            } else if let Some(said) = world.saying(p.id, now) {
                (
                    Content::Said(said.msg),
                    &*said.text,
                    said.msg.0,
                    bubbles::fade(said.until_ms - now, still),
                )
            } else {
                continue;
            };
            let key = (content, max_w);
            // `?bubbles` lets one guest speak as a master, in debug builds.
            #[cfg(debug_assertions)]
            let master = self.debug.borrow().is_master(p.id);
            #[cfg(not(debug_assertions))]
            let master = false;
            let speaker = match (p.you, master) {
                (true, _) => Speaker::You,
                (false, true) => Speaker::Master,
                (false, false) => Speaker::Player,
            };
            let colors = bubble_layout::colors(speaker);
            let (w, h) = bubbles.size(ctx, key, text, colors);
            // On a phone, the same line wrapped narrower, for a crowd with
            // no room at full width (M2 Task 18b). Dots have one size.
            let narrow_key = (content, NARROW_W);
            let narrow = (max_w == MAX_W_PHONE && !matches!(content, Content::Typing(_)))
                .then(|| bubbles.size(ctx, narrow_key, text, colors))
                .filter(|&size| size != (w, h));
            // The bubble points at the player's own pill; a name merged
            // into another pill points at the head instead.
            let pill = pills.iter().position(|q| q.owner == i);
            let (anchor_x, base) = match pill.map(|k| pills[k].rect) {
                Some(r) => (r.x + r.w / 2, r.y),
                None => (tag.x, tag.head_top - 3),
            };
            asks.push(Ask {
                head: i,
                pill,
                anchor_x,
                base,
                ground: tag.ground,
                w,
                narrow,
                h,
                shown: bubbles.shown(key) || bubbles.shown(narrow_key),
                own: p.you,
                typing: matches!(content, Content::Typing(_)),
                seq,
            });
            looks.push((key, narrow_key, p.alpha * fade));
        }
        let scene = bubble_layout::Scene {
            pills: &pill_rects,
            heads: &heads,
            hud,
            view_w,
            view_h,
            chat_open,
        };
        let placed = bubble_layout::layout(&asks, &scene);
        #[cfg(debug_assertions)]
        self.report_bubbles(bubble_layout::check(&asks, &placed, &scene));
        // Back to front: the front ones were placed first.
        for b in placed.iter().rev() {
            let (full, narrow, alpha) = looks[b.ask];
            let key = if b.narrow { narrow } else { full };
            let typing = matches!(key.0, Content::Typing(_));
            bubbles.draw(
                ctx,
                key,
                (b.rect, b.tail, b.lift),
                asks[b.ask].anchor_x,
                dpr,
                alpha,
                // Dots appear without the pop; the line pops in after.
                !still && !typing,
            );
            if typing {
                bubbles::draw_dots(ctx, b.rect, now, still);
            }
        }
        ctx.set_global_alpha(1.0);
    }

    /// Logs the bubble check of the reference (`chat-ui.html`) to the
    /// console whenever it changes, for QA: `bubbles-check n=… overlaps=…
    /// lifted=… dropped=… queued=… underHud=… cut=…`. Debug builds only.
    #[cfg(debug_assertions)]
    fn report_bubbles(&self, c: bubble_layout::Check) {
        if self.bubble_check.replace(Some(c)) != Some(c) {
            let line = format!(
                "bubbles-check n={} overlaps={} lifted={} dropped={} queued={} underHud={} cut={}",
                c.n, c.overlaps, c.lifted, c.dropped, c.queued, c.under_hud, c.cut
            );
            web_sys::console::log_1(&line.into());
        }
    }

    /// Paints the minimap: its still picture (drawn once per map and
    /// size) and the dots of the players. Nothing while it is collapsed.
    fn draw_minimap(&self, map: &Map, world: &World, players: &[Drawn], now: f64) {
        // A collapsed minimap hides its canvas (`display: none`), which then
        // has no width.
        if self.minimap.client_width() == 0 {
            return;
        }
        let wide = minimap::is_wide(self.canvas.client_width());
        let key = (self.map_id.get(), wide);
        let mut mini = self.mini.borrow_mut();
        if mini.as_ref().is_none_or(|m| m.key != key) {
            let layout = Minimap::new((map.width(), map.height()), self.in_room(), wide);
            let Some((canvas, ctx)) = offscreen(layout.w as u32, layout.h as u32) else {
                return;
            };
            layout.draw_base(&mut FramePaint::new(&ctx), map, &self.palette);
            *mini = Some(MiniBase {
                key,
                layout,
                canvas,
            });
        }
        let Some(base) = mini.as_ref() else {
            return;
        };
        let layout = base.layout;
        let (w, h) = (layout.w as u32, layout.h as u32);
        if self.minimap.width() != w || self.minimap.height() != h {
            self.minimap.set_width(w);
            self.minimap.set_height(h);
        }
        let Some(ctx) = context(&self.minimap) else {
            return;
        };
        ctx.clear_rect(0.0, 0.0, w.into(), h.into());
        let _ = ctx.draw_image_with_html_canvas_element(&base.canvas, 0.0, 0.0);
        if self.forced_map.is_some() {
            return;
        }
        let you = world.you();
        let others = players
            .iter()
            .filter(|p| Some(p.id) != you)
            .map(|p| (p.pos.x, p.pos.y));
        let mine = world.your_pos(now).map(|p| (p.x, p.y));
        layout.draw_dots(&mut FramePaint::new(&ctx), others, mine, &self.palette);
    }
}

/// One thing the top-down view draws in depth order.
// Book ch. 6 (enums with data): an object carries its cached piece, a
// player where its sprite and its feet go.
#[derive(Debug, Clone, Copy, PartialEq)]
enum TopItem {
    /// A standing object: its index in the art's pieces.
    Thing(usize),
    Player {
        /// Its index in the players drawn this frame.
        index: usize,
        /// The sprite's top-left corner, in world pixels.
        at: (i32, i32),
        /// Under the feet, where the shadow goes.
        feet: (i32, i32),
        /// On a seat: no shadow, and the name sits lower.
        seated: bool,
    },
}

/// The camera that drew the last frame, as a click reads it: each view
/// turns a screen pixel back into a tile with its own projection.
#[derive(Debug, Clone, Copy)]
enum PointCamera {
    Iso(Camera),
    Top(TopDownCamera),
}

impl PointCamera {
    /// The tile under a screen pixel, or `None` off the map.
    fn screen_to_tile(&self, sx: i32, sy: i32) -> Option<TilePos> {
        match self {
            PointCamera::Iso(cam) => cam.screen_to_tile(sx, sy),
            PointCamera::Top(cam) => cam.screen_to_tile(sx, sy),
        }
    }

    /// The tile cell under a screen pixel, on or off the map.
    fn screen_to_cell(&self, sx: i32, sy: i32) -> (i32, i32) {
        match self {
            PointCamera::Iso(cam) => cam.screen_to_cell(sx, sy),
            PointCamera::Top(cam) => cam.screen_to_cell(sx, sy),
        }
    }
}

/// Where a standing character's feet go below its tile's top edge (the
/// maps sheet: `y·32 + 29`).
const TOP_FEET_Y: i32 = 29;

/// A player as the top-down depth sort sees it, from its pixel-locked
/// position (`Drawn::px`), the same the camera follows, so it never jitters
/// and walks a diagonal without a staircase.
fn top_player(index: usize, p: &Drawn) -> order::Drawn<TopItem> {
    let (bx, by) = p.px;
    let feet = (bx + TILE / 2, by + TOP_FEET_Y);
    let id = (1u64 << 32) | u64::from(p.id.0);
    let seated = p
        .seat
        .filter(|_| matches!(p.act.pose, TopPose::Sit | TopPose::SitWave(_)));
    let (heading, key) = match seated {
        Some(seat) => {
            let (sx, sy) = (i32::from(seat.at.x), i32::from(seat.at.y));
            let backrest = match seat.facing {
                map::Facing::Ne => Backrest::FacingCamera,
                _ => Backrest::Behind,
            };
            let footprint = Footprint {
                x0: sx,
                y0: sy,
                x1: sx + 1,
                y1: sy + 1,
            };
            (
                Some(Heading::from(seat.facing)),
                DepthKey::seated(footprint, backrest, feet.0, id),
            )
        }
        None => (None, DepthKey::character(feet, id)),
    };
    // The walk's bob and the dance's dip are inside the picture.
    let at = top_sprite::top_left(feet, heading);
    order::Drawn {
        key,
        bounds: Rect {
            x: at.0,
            y: at.1,
            w: top_sprite::SPRITE_W,
            h: top_sprite::SPRITE_H.max(feet.1 + 3 - at.1),
        },
        item: TopItem::Player {
            index,
            at,
            feet,
            seated: heading.is_some(),
        },
    }
}

/// Darkens a character's sprite for the night into the scratch canvas:
/// the sprite, multiplied by the night's picture under it, cut back to
/// the sprite's own pixels.
fn night_sprite(
    sc: &CanvasRenderingContext2d,
    sprite: &HtmlCanvasElement,
    shade: &HtmlCanvasElement,
    floor_at: (i32, i32),
    at: (i32, i32),
) {
    let (w, h) = (
        f64::from(top_sprite::SPRITE_W),
        f64::from(top_sprite::SPRITE_H),
    );
    let _ = sc.set_global_composite_operation("source-over");
    sc.clear_rect(0.0, 0.0, w, h);
    let _ = sc.draw_image_with_html_canvas_element(sprite, 0.0, 0.0);
    let _ = sc.set_global_composite_operation("multiply");
    let _ = sc.draw_image_with_html_canvas_element(
        shade,
        f64::from(floor_at.0 - at.0),
        f64::from(floor_at.1 - at.1),
    );
    let _ = sc.set_global_composite_operation("destination-in");
    let _ = sc.draw_image_with_html_canvas_element(sprite, 0.0, 0.0);
    let _ = sc.set_global_composite_operation("source-over");
}

/// `?footprints` (debug builds): each object's footprint in cyan and the
/// top of its rise (`h=`) dashed in magenta, as on the object sheet.
fn draw_footprints(ctx: &CanvasRenderingContext2d, map: &Map) {
    let mut out = FramePaint::new(ctx);
    let (cyan, magenta) = (Rgba::hex(0x3ff0ff), Rgba::hex(0xff5ad2));
    for o in map.objects() {
        let (x, y) = (i32::from(o.origin.x) * TILE, i32::from(o.origin.y) * TILE);
        let (w, h) = (i32::from(o.width) * TILE, i32::from(o.depth) * TILE);
        out.set_alpha(0.9);
        for i in 0..=i32::from(o.width) {
            out.fill_rect(x + i * TILE - i32::from(i == 0), y, 1, h, cyan);
        }
        for j in 0..=i32::from(o.depth) {
            out.fill_rect(x - 1, y + j * TILE - i32::from(j == 0), w + 2, 1, cyan);
        }
        out.set_alpha(1.0);
        let rise = i32::from(o.height_px);
        if rise > 0 {
            for k in (0..w).step_by(4) {
                out.fill_rect(x + k, y - rise - 1, 2, 1, magenta);
            }
        }
    }
}

/// One unit is one world pixel, with the camera's corner at 0, 0.
fn set_world_transform(ctx: &CanvasRenderingContext2d, cam: &Camera) {
    let s = f64::from(cam.scale);
    let _ = ctx.set_transform(s, 0.0, 0.0, s, f64::from(-cam.x) * s, f64::from(-cam.y) * s);
}

/// Lays the old top-down grid of the layer of life on the isometric ground: a point `(u, v)` of the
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
fn ground_view(cam: &Camera) -> Rect {
    let o = cam.origin();
    let (x0, y0) = (cam.x - o.x, cam.y - o.y);
    let (x1, y1) = (x0 + cam.w, y0 + cam.h);
    let u0 = y0 + x0.div_euclid(2);
    let u1 = y1 + x1.div_euclid(2) + 1;
    let v0 = y0 - x1.div_euclid(2) - 1;
    let v1 = y1 - x0.div_euclid(2) + 1;
    Rect {
        x: u0,
        y: v0,
        w: u1 - u0,
        h: v1 - v0,
    }
}

/// A tree's cached picture blitted in two slices: the trunk below row
/// `cut` where it stands, the canopy above it moved `dx` pixels by the
/// wind.
fn draw_swaying(
    ctx: &CanvasRenderingContext2d,
    picture: &HtmlCanvasElement,
    (x, y): (i32, i32),
    cut: i32,
    dx: i32,
) {
    let (w, h) = (f64::from(picture.width()), f64::from(picture.height()));
    let cut = f64::from(cut).clamp(0.0, h);
    let (x, y) = (f64::from(x), f64::from(y));
    let _ = ctx.draw_image_with_html_canvas_element_and_sw_and_sh_and_dx_and_dy_and_dw_and_dh(
        picture,
        0.0,
        0.0,
        w,
        cut,
        x + f64::from(dx),
        y,
        w,
        cut,
    );
    if cut < h {
        let _ = ctx.draw_image_with_html_canvas_element_and_sw_and_sh_and_dx_and_dy_and_dw_and_dh(
            picture,
            0.0,
            cut,
            w,
            h - cut,
            x,
            y + cut,
            w,
            h - cut,
        );
    }
}

/// The HUD panels on screen, grown by `HUD_MARGIN` on every side, in CSS
/// pixels (the canvas fills the window), and whether the chat panel is
/// open. A hidden panel has an empty box and is left out.
fn hud_panels() -> (Vec<Rect>, bool) {
    // `.acct` is the round account button under the title (M2 Task 18).
    const PANELS: [&str; 7] = [
        "main > header",
        ".acct",
        ".mini",
        ".gest",
        ".chat",
        ".chat-btn",
        ".toast.show",
    ];
    let Some(doc) = web_sys::window().and_then(|w| w.document()) else {
        return (Vec::new(), false);
    };
    let mut chat_open = false;
    let mut rects = Vec::with_capacity(PANELS.len());
    for selector in PANELS {
        let Ok(Some(el)) = doc.query_selector(selector) else {
            continue;
        };
        let r = el.get_bounding_client_rect();
        if r.width() <= 0.0 || r.height() <= 0.0 {
            continue;
        }
        chat_open |= selector == ".chat";
        rects.push(Rect {
            x: r.left().floor() as i32 - HUD_MARGIN,
            y: r.top().floor() as i32 - HUD_MARGIN,
            w: r.width().ceil() as i32 + 2 * HUD_MARGIN,
            h: r.height().ceil() as i32 + 2 * HUD_MARGIN,
        });
    }
    (rects, chat_open)
}

/// The text of a name pill: the name, and " +N" when `merged` other names
/// went into it.
// `Cow` (clone on write) is not taught in the Book; see the `std::borrow::Cow`
// docs. It lends the name as it is in the common case and only builds a new
// `String` (Book ch. 8, strings) for a merged pill.
fn label<'a>(tag: &NameTag<'a>, merged: usize) -> std::borrow::Cow<'a, str> {
    if merged == 0 {
        std::borrow::Cow::Borrowed(tag.text)
    } else {
        std::borrow::Cow::Owned(format!("{} +{merged}", tag.text))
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

/// What the scene tells the HUD (`app.rs`), and the language its own
/// texts are in.
pub struct SceneHud {
    /// Which room you are in, for the minimap's title.
    pub set_room: WriteSignal<RoomKind>,
    /// The gesture buttons and the door notice.
    pub set_hud: WriteSignal<Hud>,
    pub lang: Lang,
    /// A tap on another player opens their card; any other tap closes it.
    pub on_pick: Callback<Option<Picked>>,
}

/// Draws the scene on `canvas` and the minimap on `minimap`, and redraws
/// them whenever the window changes size. Returns the scene, so the
/// network can hand it room messages and the gesture buttons can reach it.
pub fn start(
    canvas: HtmlCanvasElement,
    minimap: HtmlCanvasElement,
    hud: SceneHud,
) -> Option<Rc<Scene>> {
    let scene = Scene::new(canvas, minimap, hud)?;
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
            // Keys typed into a text field (the chat) are text, not steps
            // or gestures. A key-up still counts, as above. Enter and Esc
            // belong to the chat panel (`ui/chat.rs`).
            let typing = down && typing(&e);
            match input::key_intent(&e.key(), &e.code(), typing) {
                // 1 waves and 2 dances, on a fresh press only.
                KeyIntent::Gesture(gesture) => {
                    if down && !e.repeat() {
                        s.gesture(gesture);
                    }
                }
                KeyIntent::Walk(dir) => {
                    // Arrows would scroll the page.
                    e.prevent_default();
                    s.on_key(dir, down, e.repeat());
                }
                KeyIntent::OpenChat | KeyIntent::LeaveField | KeyIntent::Nothing => {}
            }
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
    use super::parse_map;
    use crate::render::paint::Recorder;
    use crate::render::palette::Palette;
    use crate::render::solid::Pen;
    use crate::render::tiles::{self, Floor};

    /// The favicon: one plaza grass tile, its 64 × 32 diamond in a 64 × 64
    /// square, as an SVG with one `<rect>` per rectangle, drawn by the same
    /// code as the floor.
    fn grass_favicon_svg() -> String {
        let mut rec = Recorder::default();
        let mut pen = Pen::new(&mut rec, (32, 16));
        tiles::draw_floor(
            &mut pen,
            (0, 0),
            Floor::Grass { flowers: false },
            &Palette::plaza(),
        );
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
            "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 64 64\" \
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

    #[test]
    fn map_parameter_names_a_built_in_map() {
        assert_eq!(parse_map("?map=study_room"), Some("study_room"));
        assert_eq!(parse_map("?hour=22&map=plaza"), Some("plaza"));
        assert_eq!(parse_map("?map=castle"), None);
        assert_eq!(parse_map(""), None);
    }
}
