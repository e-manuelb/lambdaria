//! The game canvas: the world seen from above (spec 11, ADR 024), with
//! the camera on your own player at a whole-number zoom: a tile about 48
//! CSS px on a computer, 32 on a phone (`topdown::pick_zoom`), a room
//! filling the screen (`topdown::room_zoom`).
//!
//! The floor and every standing object are drawn once into offscreen
//! canvases (`render/topdown/cache.rs`): a frame blits the floor, then the
//! objects and players in view in depth order (`render/order.rs`, lower on
//! the screen is in front). The characters are the square-headed sprites
//! of `render/topdown/sprite.rs`, each picture cached once; their names go
//! on a layer above everything (`render/names.rs`), and what they say goes
//! in speech bubbles over the names (`render/bubble_layout.rs`, drawn by
//! `render/bubbles.rs`). The layer of life (`render/life/top.rs`): the
//! water's glints on the floor, the swaying trees and the fountain among
//! the objects, the smoke, butterflies and fireflies over them; by night
//! the night art laid over the day art with the night's opacity. The click
//! markers lie on the ground, the "can't go there" cross over everything.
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

use lambdaria_shared::content::{BossId, IslandRef, MasterId};
use lambdaria_shared::lesson::NpcLookView;
use lambdaria_shared::map::{self, Map, NpcFacing, NpcRole, Object, TilePos, maps, spawn_of};
use lambdaria_shared::protocol::{
    ClientMsg, Gesture, GroupId, Look, PlayerId, RoomKind, RoomName, ServerMsg,
};
use lambdaria_shared::world::{self, Place};
use leptos::prelude::{Callable, Callback, Set, WriteSignal};
use wasm_bindgen::JsCast;
use wasm_bindgen::closure::Closure;
use web_sys::{
    CanvasRenderingContext2d, Event, EventTarget, HtmlCanvasElement, HtmlElement, KeyboardEvent,
    PointerEvent,
};

use crate::arena::{self, Dais, MarkWatch};
use crate::chat_log::WIDE_PX;
use crate::crossing::Crossing;
use crate::door::{self, Answer, DoorTrip, Refusals, Veil};
use crate::hud::{self, DoorNotice, GestureGate, Hud};
use crate::i18n::{Lang, t};
use crate::input::{
    self, Click, Dir, KeyIntent, KeyStep, Keys, Markers, PendingSit, PlayerHit, Seq, SitDue, Tap,
    Taps,
};
use crate::masters::{self, IslandMaster, Marker, PendingTalk, Placed, Placement, Talk, TalkDue};
use crate::net::Link;
use crate::render::boss::{self, ArtKey, BossLook, FigureCache, Pose as BossPose};
use crate::render::bubble_layout::{self, Ask, HUD_MARGIN, MAX_W, MAX_W_PHONE, NARROW_W, Speaker};
use crate::render::bubbles::{self, BUBBLE_FONT, Bubbles, Content};
use crate::render::cache::{FramePaint, context, offscreen};
use crate::render::camera::{Camera, pick_scale};
use crate::render::color::Rgba;
use crate::render::dais;
use crate::render::group_signs::{self, GroupSign};
use crate::render::life::night;
use crate::render::life::top::{self, Fade};
use crate::render::marker;
use crate::render::names::{
    self, MASTER_FONT, MASTER_GOLD, MASTER_PLATE, MASTER_TEXT, NPC_PILL, NPC_TEXT, NameTag, PILL_H,
    PILL_RADIUS, Pill, pill_alpha,
};
use crate::render::order::{self, Backrest, DepthKey, Footprint};
use crate::render::paint::Paint;
use crate::render::palette::Palette;
use crate::render::rect::Rect;
use crate::render::topdown::cache::{MiniStill, TopDownState, to_canvas};
use crate::render::topdown::minimap::{self, Mark, still};
use crate::render::topdown::palette::{self, Tint, VOID};
use crate::render::topdown::sprite::{
    self as top_sprite, Act, Heading, Pose as TopPose, SpriteKey as TopKey,
};
use crate::render::topdown::{self, TILE, floors, sea};
use crate::render::topdown::{anchor, markers as signs};
use crate::theme::Theme;
use crate::ui::dock::{self, BoatTap, DockWatch};
use crate::ui::look_editor::Shot;
use crate::ui::npc::portrait_look;
use crate::ui::{Anchor, Picked};
use crate::world::{Drawn, Point, World};

/// Names above the players, 12 CSS pixels: readable on a 360 pt phone.
/// The names are drawn in CSS pixels (see `draw_names`), so the font is
/// one fixed string, never built per frame.
const NAME_FONT: &str = "600 12px system-ui, -apple-system, sans-serif";
/// How the name layer measures heads and bodies at the current zoom.
// Book ch. 5 (structs): two settings passed as one value.
#[derive(Debug, Clone, Copy)]
struct NameStyle {
    /// A head's box on screen (CSS pixels), which no pill or bubble covers.
    head: (i32, i32),
    /// Half a body's width on screen, for taps.
    body_half: i32,
    /// The scene's zoom (device pixels per art pixel), for the masters'
    /// signs.
    zoom: i32,
}

/// One group's sign in this frame (`Scene::place_signs`).
struct Signed {
    /// Which sign, and which tag its leader is.
    sign: usize,
    tag: usize,
    head: Rect,
    /// Its place, or `None` with no room for it: only the list says it.
    rect: Option<Rect>,
}

/// A master's gold tag in the box `r` (CSS pixels): the frame with its
/// corners cut and the plate inside (`names::gold_tag`).
fn draw_gold_tag(ctx: &CanvasRenderingContext2d, r: Rect) {
    let tag = names::gold_tag(r);
    let fill = |r: Rect| ctx.fill_rect(r.x.into(), r.y.into(), r.w.into(), r.h.into());
    ctx.set_fill_style_str(MASTER_GOLD);
    tag.frame.into_iter().for_each(fill);
    ctx.set_fill_style_str(MASTER_PLATE);
    fill(tag.plate);
}

/// The masters of the island you are on (M4 Task 13), as the app last
/// sent them, and where they stand.
#[derive(Debug, Default)]
struct IslandCrew {
    /// The island, and the map it is played on (`world::map_of`).
    island: Option<IslandRef>,
    map: Option<&'static str>,
    list: Vec<IslandMaster>,
    placement: Placement,
    /// The islands whose leftover masters were already warned about, so
    /// the console says it once per island, not once per update.
    warned: Vec<IslandRef>,
}

/// The door veil's dark (HUD sheet, M1.5 Task 3).
const VEIL: &str = "#120f18";

/// The texts the canvas draws, translated once when the scene starts.
struct Texts {
    /// The ferryman's name tag (M4 Task 10).
    ferryman: Rc<str>,
}

impl Texts {
    fn new(lang: Lang) -> Texts {
        Texts {
            ferryman: Rc::from(t(lang, "npc-ferryman")),
        }
    }
}

/// The enlarged map (M4.6 Task 9), from the moment its dialog opens until it
/// closes. Its picture goes away with it.
struct Enlarged {
    canvas: HtmlCanvasElement,
    /// The room its dialog leaves for the map, in CSS pixels, once measured.
    room: Option<(i32, i32)>,
    /// Its own still picture, so it and the minimap's never take each
    /// other's place.
    still: MiniStill,
    /// Tells the dialog which marks its legend names; the last ones sent, so
    /// they are only sent again when they change.
    marks: Vec<Mark>,
    set_marks: WriteSignal<Vec<Mark>>,
}

/// The scene on the canvas: the map you are on, drawn from the cache.
pub struct Scene {
    canvas: HtmlCanvasElement,
    /// The minimap's canvas, inside the HUD button (`app.rs`).
    minimap: HtmlCanvasElement,
    /// The enlarged map, while it is open.
    enlarged: RefCell<Option<Enlarged>>,
    /// Tells the HUD which room you are in, for the minimap's title.
    set_room: WriteSignal<RoomKind>,
    /// Tells the HUD how the gesture buttons and the door notice look; the
    /// last value sent, so it is only sent again when it changes.
    set_hud: WriteSignal<Hud>,
    hud: Cell<Hud>,
    /// Tells the page when the sky turns to night or to day, for the theme
    /// of the interface (`theme.rs`), and the last value sent, if any.
    set_night: WriteSignal<bool>,
    night: Cell<Option<bool>>,
    /// In a `RefCell`, so the entry screen's language choice can replace
    /// them (`set_lang`) while the scene already runs behind it.
    texts: RefCell<Texts>,
    /// The map you are on, and its id.
    map: Cell<&'static Map>,
    map_id: Cell<&'static str>,
    /// The map forced by `?map=<id>`, in debug builds only: drawn around a
    /// player of the client's own, with no server (`debug::map_welcome`).
    forced_map: Option<&'static str>,
    /// The zoom forced by `?zoom=N`, in debug builds only (a whole island
    /// on one screen for the overview).
    forced_zoom: Option<i32>,
    palette: Palette,
    // Book ch. 15 (`RefCell`): the scene is shared through an `Rc`, which
    // only hands out `&Scene`. `RefCell` still lets the world and the cache
    // change, with the borrow rules checked at run time.
    world: RefCell<World>,
    /// The players drawn this frame, refilled in place every frame.
    drawn: RefCell<Vec<Drawn>>,
    /// The speech bubbles of the lines being said, each drawn once.
    bubbles: RefCell<Bubbles>,
    /// The last bubble check logged (`bubbles-check`), in debug builds.
    #[cfg(debug_assertions)]
    bubble_check: Cell<Option<bubble_layout::Check>>,
    /// Whether a frame is already requested, so a burst of messages asks
    /// for only one.
    frame_pending: Cell<bool>,
    /// The camera of the last frame drawn: a click means the tile shown
    /// under it, by its inverse projection.
    camera: Cell<Option<Camera>>,
    /// CSS pixels at the bottom covered by the phone's chat sheet: the
    /// camera keeps the player in the middle of the part above it.
    bottom_inset: Cell<f64>,
    /// A panel over the map takes the keys (the boss battle): no step or
    /// gesture from the keyboard while it is open.
    keys_taken: Cell<bool>,
    /// The connection, to send your moves; set once connected.
    link: RefCell<Option<Link>>,
    keys: RefCell<Keys>,
    /// Pointer presses that may become taps.
    taps: RefCell<Taps>,
    /// Where each player on screen was drawn in the last frame (body and
    /// name pill), so a tap on one opens their card (M2 Task 17).
    hits: RefCell<Vec<PlayerHit>>,
    /// The signs of the arena's groups and the look they are painted in
    /// (`set_signs`), and where each was drawn in the last frame, so a tap
    /// on one opens its group's card (M8 Task 8).
    group_signs: RefCell<(Theme, Vec<GroupSign>)>,
    sign_hits: RefCell<Vec<(GroupId, Rect)>>,
    on_sign: Callback<GroupId>,
    /// Opens a player's card (`Some`) or closes it (`None`).
    on_pick: Callback<Option<Picked>>,
    /// Opens the dock panel (M4 Task 10).
    on_dock: Callback<()>,
    /// When a walk ending on the boat's front tile opens the panel.
    dock_watch: Cell<DockWatch>,
    /// Where the boat's hint goes this frame, in CSS pixels (its arrow's
    /// tip), when the player is near the boat.
    boat_hint: Cell<Option<(i32, i32)>>,
    /// How the ferryman looks (each master has its own look, `masters`).
    npc_look: Look,
    /// The island's masters on their spots (M4 Task 13).
    masters: RefCell<IslandCrew>,
    /// A master's dialogue asked for by a click on the master, opened once
    /// the walk to the tile in front of it is over.
    pending_talk: RefCell<Option<PendingTalk>>,
    /// Opens a master's dialogue (`app.rs`, the catalog's own action).
    on_master: Callback<MasterId>,
    /// The dais of the arena of this island (M4 Task 14): the boss on it
    /// and the sockets, worked out by the app from the progress.
    dais: RefCell<Option<(IslandRef, Dais)>>,
    /// The island of the room you are in (its map or its arena), from the
    /// last `Welcome`: its doors lead to its own rooms (`door::door_to`).
    island: RefCell<Option<IslandRef>>,
    /// When stopping on the arena's floor mark starts the fight.
    mark_watch: Cell<MarkWatch>,
    /// Starts the fight against the boss on the dais (`app.rs`).
    on_mark: Callback<BossId>,
    /// The boss and its sockets as a picture, made on the first frame in
    /// the arena.
    dais_art: RefCell<Option<DaisArt>>,
    /// Where the arena door's plate and the arena's sign point this frame,
    /// in CSS pixels (like `boat_hint`).
    door_plate: Cell<Option<(i32, i32)>>,
    arena_sign: Cell<Option<(i32, i32)>>,
    /// A master's dialogue is open: your own name is not drawn, as it
    /// would sit on the master.
    talking: Cell<bool>,
    seq: RefCell<Seq>,
    markers: RefCell<Markers>,
    /// A sit asked for by a tap on a seat, sent once the walk there ends.
    pending_sit: Cell<Option<PendingSit>>,
    /// The door trip going on, from the request to the end of the fade in.
    door: Cell<Option<DoorTrip>>,
    /// The door tile you last asked to go through. Standing on it after a
    /// refusal does not ask again; walking off it forgets it.
    door_tried: Cell<Option<TilePos>>,
    /// Server messages held back while the screen fades out for a door.
    held: RefCell<Vec<ServerMsg>>,
    /// The boat crossing (M4 Task 12): ashore, at sea, or just arrived.
    crossing: RefCell<Crossing>,
    /// The crossing is over: the messages it held go to the app, which
    /// hands them back to the scene (`on_server_msg`).
    on_landed: Callback<Vec<ServerMsg>>,
    /// The sea's pictures, made on the first crossing, by day or by night.
    sea: RefCell<Option<SeaArt>>,
    /// For the "the door didn't open" notice.
    refusals: Cell<Refusals>,
    gestures: Cell<GestureGate>,
    /// The local hour and when it was read (`performance.now()`), so the
    /// clock is read about once a second, not every frame.
    clock: Cell<Option<(f64, f64)>>,
    /// The hour forced by `?hour=H`, in debug builds only.
    forced_hour: Option<f64>,
    /// The cached art, character pictures, layer of life, minimap and
    /// scratch canvas.
    topdown: RefCell<TopDownState>,
    /// The drawn list (objects and players in view, back to front),
    /// refilled in place every frame.
    top_drawn: RefCell<Vec<order::Drawn<TopItem>>>,
    /// `?footprints`, in debug builds: the footprint overlay.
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

/// Whether it is night on this page now, before there is a scene: the same
/// clock and the same rule as [`Scene::is_night`], `?hour=H` included.
pub fn page_is_night() -> bool {
    let query = web_sys::window()
        .and_then(|w| w.location().search().ok())
        .unwrap_or_default();
    // Book ch. 6 (`Option`): the forced hour if there is one, else the clock.
    let hour = night::hour_override(&query).unwrap_or_else(clock_hour);
    Fade::at(hour).is_night()
}

/// Whether the page's tab is hidden (another tab, or a minimised window).
fn tab_hidden() -> bool {
    web_sys::window()
        .and_then(|w| w.document())
        .is_some_and(|d| d.hidden())
}

/// Whether the player asked the system for less motion: the door then
/// cuts instead of fading, and the lesson IDE types nothing out.
pub(crate) fn reduced_motion() -> bool {
    web_sys::window()
        .and_then(|w| w.match_media("(prefers-reduced-motion: reduce)").ok())
        .flatten()
        .is_some_and(|m| m.matches())
}

/// Different butterflies on every load; the tests seed `Life` themselves.
fn life_seed() -> u64 {
    (web_sys::js_sys::Math::random() * 9_007_199_254_740_992.0) as u64
}

/// The map a room is played on. An island's or an arena's depends on
/// which island it is (`world::map_of`, the server's own table); a name
/// without its island, or an island this build has no map for, falls
/// back to the plaza.
fn map_of(room: &RoomName) -> &'static str {
    // Book ch. 6 (match): the island and the arena carry their island in
    // `place`; `and_then` asks the shared table only when it is there.
    let place = match room.key {
        RoomKind::Plaza => return map::PLAZA,
        RoomKind::StudyRoom => return map::STUDY_ROOM,
        RoomKind::Island => room.place.clone().map(Place::Island),
        RoomKind::Arena => room.place.clone().map(Place::Arena),
    };
    place.as_ref().and_then(world::map_of).unwrap_or(map::PLAZA)
}

/// A fresh world, waiting for the server's `Welcome`; on a map forced by
/// `?map=` (debug builds), with the client's own player already on it.
fn start_world(forced: Option<&Map>, query: &str) -> World {
    #[cfg(debug_assertions)]
    if let Some(map) = forced {
        let mut world = World::new();
        world.apply(crate::debug::map_welcome(map, query), now_ms());
        return world;
    }
    // A release build never forces a map.
    let _ = (forced, query);
    World::new()
}

/// The `map=` parameter of a URL query, `?map=study_room`, if it names a
/// built-in map.
pub fn parse_map(query: &str) -> Option<&'static str> {
    let value = query
        .trim_start_matches('?')
        .split('&')
        .find_map(|pair| pair.strip_prefix("map="))?;
    [
        map::PLAZA,
        map::STUDY_ROOM,
        map::ISLAND_JVM,
        map::ARENA_JVM,
        map::ISLAND_GENERIC,
        map::ARENA_GENERIC,
    ]
    .into_iter()
    .find(|id| *id == value)
}

/// The map forced for looking at its drawing. Only debug builds honour
/// it: the map is drawn around a player of the client's own, and the
/// server's room messages are ignored, so it is for looking, not for
/// walking.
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
            set_night,
            lang,
            on_pick,
            on_dock,
            on_landed,
            on_master,
            on_mark,
            on_sign,
        } = hud;
        let palette = Palette::plaza();
        let query = web_sys::window()
            .and_then(|w| w.location().search().ok())
            .unwrap_or_default();
        let forced_map = map_override(&query);
        let id = forced_map.unwrap_or(map::PLAZA);
        let map = maps().get(id)?;
        if let Some(room) = RoomKind::of_map(id) {
            set_room.set(room);
        }
        let world = start_world(forced_map.map(|_| map), &query);
        Some(Scene {
            canvas,
            minimap,
            enlarged: RefCell::new(None),
            set_room,
            set_hud,
            hud: Cell::new(Hud::default()),
            set_night,
            night: Cell::new(None),
            texts: RefCell::new(Texts::new(lang)),
            map: Cell::new(map),
            map_id: Cell::new(id),
            forced_map,
            forced_zoom: topdown::zoom_override(&query),
            clock: Cell::new(None),
            forced_hour: night::hour_override(&query),
            topdown: RefCell::new(TopDownState::default()),
            top_drawn: RefCell::new(Vec::new()),
            footprints: topdown::footprints_flag(&query),
            #[cfg(debug_assertions)]
            debug: RefCell::new(crate::debug::Debug::from_query(&query)),
            bubbles: RefCell::new(Bubbles::default()),
            #[cfg(debug_assertions)]
            bubble_check: Cell::new(None),
            palette,
            world: RefCell::new(world),
            drawn: RefCell::new(Vec::new()),
            frame_pending: Cell::new(false),
            camera: Cell::new(None),
            bottom_inset: Cell::new(0.0),
            keys_taken: Cell::new(false),
            link: RefCell::new(None),
            keys: RefCell::new(Keys::default()),
            taps: RefCell::new(Taps::default()),
            hits: RefCell::new(Vec::new()),
            group_signs: RefCell::new((Theme::Light, Vec::new())),
            sign_hits: RefCell::new(Vec::new()),
            on_sign,
            on_pick,
            on_dock,
            dock_watch: Cell::new(DockWatch::default()),
            boat_hint: Cell::new(None),
            npc_look: ferryman_look(),
            masters: RefCell::new(IslandCrew::default()),
            pending_talk: RefCell::new(None),
            on_master,
            dais: RefCell::new(None),
            island: RefCell::new(None),
            mark_watch: Cell::new(MarkWatch::default()),
            on_mark,
            dais_art: RefCell::new(None),
            door_plate: Cell::new(None),
            arena_sign: Cell::new(None),
            talking: Cell::new(false),
            seq: RefCell::new(Seq::default()),
            markers: RefCell::new(Markers::default()),
            pending_sit: Cell::new(None),
            door: Cell::new(None),
            door_tried: Cell::new(None),
            held: RefCell::new(Vec::new()),
            crossing: RefCell::new(Crossing::default()),
            on_landed,
            sea: RefCell::new(None),
            refusals: Cell::new(Refusals::default()),
            gestures: Cell::new(GestureGate::default()),
        })
    }

    /// Moves the scene to map `id`: the next frame draws its floor and
    /// objects and starts its layer of life, and the minimap's title
    /// follows.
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
        if let Some(room) = RoomKind::of_map(id) {
            self.set_room.set(room);
        }
    }

    /// Whether the scene is a room (an interior), not an open map. Open
    /// maps (the plaza, the islands) have a spawn; rooms (the study room,
    /// the arena) are entered through a door.
    fn in_room(&self) -> bool {
        self.map.get().spawn().is_none()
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

    /// Whether a panel over the map takes the keys for itself. Taking them
    /// lets go of the keys held now, so the player stops walking.
    pub fn set_keys_taken(&self, taken: bool) {
        if !self.keys_taken.replace(taken) && taken {
            self.let_go();
        }
    }

    /// Draws the whole place on `canvas` from now on, once `set_place_room`
    /// says how large it may be, and tells `set_marks` what a legend has to
    /// name. A map already open gives its place to this one.
    pub fn show_place_map(&self, canvas: HtmlCanvasElement, set_marks: WriteSignal<Vec<Mark>>) {
        let marks = self.marks_here(self.map.get());
        set_marks.try_set(marks.clone());
        *self.enlarged.borrow_mut() = Some(Enlarged {
            canvas,
            room: None,
            still: MiniStill::default(),
            marks,
            set_marks,
        });
    }

    /// The room for the enlarged map, in CSS pixels: another one when the
    /// window or the dialog's texts change size.
    pub fn set_place_room(&self, room: (i32, i32)) {
        if let Some(big) = self.enlarged.borrow_mut().as_mut() {
            big.room = Some(room);
        }
    }

    /// The dialog closed: its canvas and its picture go.
    pub fn hide_place_map(&self) {
        *self.enlarged.borrow_mut() = None;
    }

    /// Gives the scene the connection to send your moves on.
    pub fn set_link(&self, link: Link) {
        *self.link.borrow_mut() = Some(link);
    }

    /// The masters of `island` (in content order, with their markers), or
    /// `None` off the islands. Each stands on its spot of the island's map
    /// (`masters::place`); the ones without a spot stay in the catalog,
    /// and the console says so once per island.
    pub fn set_masters(&self, island: Option<IslandRef>, list: Vec<IslandMaster>) {
        // `?masters=new,done,review,none` (debug builds, `debug.rs`): the
        // markers of the screenshots, whatever the progress says.
        #[cfg(debug_assertions)]
        let list = self.debug.borrow().force_markers(list);
        let mut crew = self.masters.borrow_mut();
        if crew.island == island && crew.list == list {
            return;
        }
        let map = island
            .clone()
            .and_then(|i| world::map_of(&Place::Island(i)));
        crew.placement = match map.and_then(|id| maps().get(id)) {
            Some(map) => masters::place(map, &list),
            // An island this build has no map for: nobody stands anywhere.
            None => Placement {
                placed: Vec::new(),
                catalog_only: list.iter().map(|m| m.id.clone()).collect(),
            },
        };
        if let Some(island) = &island
            && !crew.warned.contains(island)
            && let Some(line) = masters::leftover_warning(island, &crew.placement.catalog_only)
        {
            web_sys::console::warn_1(&line.into());
            crew.warned.push(island.clone());
        }
        crew.map = map;
        crew.island = island;
        crew.list = list;
    }

    /// Whether a master's dialogue is open (`app.rs`).
    /// The frame loop always runs, so the next frame shows it.
    pub fn set_talking(&self, talking: bool) {
        self.talking.set(talking);
    }

    /// The signs over the leaders of the arena's groups (M8 Task 8), in the
    /// look of the interface. The next frame shows them.
    pub fn set_signs(&self, theme: Theme, signs: Vec<GroupSign>) {
        *self.group_signs.borrow_mut() = (theme, signs);
    }

    /// The dais of `island`'s arena (M4 Task 14), or `None` off the
    /// islands: the boss standing on it and the sockets.
    pub fn set_dais(&self, island: Option<IslandRef>, dais: Option<Dais>) {
        *self.dais.borrow_mut() = island.zip(dais);
    }

    /// The island of the room you are in: the last `Welcome`'s, or, on a
    /// map forced by `?map=` (debug builds, no server), the dais's.
    /// The biome tint of the map shown: the track's of the island you are
    /// on, when it is played on the generic island or arena (M4 Task 17).
    fn biome(&self) -> Option<Tint> {
        palette::biome_of(self.map_id.get(), self.island_here().as_ref())
    }

    fn island_here(&self) -> Option<IslandRef> {
        let welcomed = self.island.borrow().clone();
        welcomed.or_else(|| {
            self.dais
                .borrow()
                .as_ref()
                .map(|(island, _)| island.clone())
        })
    }

    /// The dais of the arena you are in now, with its island; `None`
    /// anywhere else.
    fn dais_here(&self) -> Option<(IslandRef, Dais)> {
        let dais = self.dais.borrow();
        let (island, _) = dais.as_ref()?;
        let here = world::map_of(&Place::Arena(island.clone()))?;
        (here == self.map_id.get()).then(|| dais.clone()).flatten()
    }

    /// Starts the fight against the boss on the dais, if there is one here.
    fn fight_here(&self) {
        if let Some((_, dais)) = self.dais_here() {
            self.on_mark.run(dais.boss);
        }
    }

    /// Runs `f` on the masters standing on the map you are on now (none
    /// when the masters sent are another map's).
    // Book ch. 13 (closures): the caller's closure reads the list while
    // the `RefCell` is borrowed, so nothing is cloned to look at it.
    fn with_placed<R>(&self, f: impl FnOnce(&[Placed]) -> R) -> R {
        let crew = self.masters.borrow();
        if crew.map == Some(self.map_id.get()) {
            f(&crew.placement.placed)
        } else {
            f(&[])
        }
    }

    /// The master drawn under NPC id `id`, if that NPC is a master.
    fn master_of(&self, id: PlayerId) -> Option<Placed> {
        if !is_npc(id) {
            return None;
        }
        let npc = self.map.get().npcs().get((id.0 - NPC_IDS) as usize)?;
        if npc.role != NpcRole::Master {
            return None;
        }
        self.with_placed(|placed| masters::master_at(placed, npc.at).cloned())
    }

    /// The sign over `id`'s tag when `id` is drawn as a master: one of the
    /// island's masters, or (debug builds) the `?bubbles` guest.
    fn master_marker(&self, id: PlayerId) -> Option<Marker> {
        #[cfg(debug_assertions)]
        if self.debug.borrow().is_master(id) {
            return Some(Marker::New);
        }
        self.master_of(id).map(|m| m.master.marker)
    }

    /// Whether `id` is drawn as a master (gold tag).
    fn is_master(&self, id: PlayerId) -> bool {
        self.master_marker(id).is_some()
    }

    /// The master you stand in front of, your walk over: Enter opens its
    /// dialogue (`masters::talk_on_enter`).
    fn master_in_front(&self, now: f64) -> Option<MasterId> {
        let (dest, over) = {
            let world = self.world.borrow();
            (world.your_dest()?, now >= world.your_walk_end())
        };
        self.with_placed(|placed| {
            masters::talk_on_enter(placed, dest, over).map(|p| p.master.id.clone())
        })
    }

    /// Whether you stand in front of a master, your walk over: Enter then
    /// talks to it, not to the chat (`input::world_key_intent`).
    pub fn master_near(&self) -> bool {
        !self.door_busy() && self.master_in_front(now_ms()).is_some()
    }

    /// Enter in front of a master: its dialogue opens.
    fn talk_here(&self) {
        if self.door_busy() {
            return;
        }
        if let Some(id) = self.master_in_front(now_ms()) {
            self.pending_talk.replace(None);
            self.on_master.run(id);
        }
    }

    /// A click on master `who`: walk to the tile in front of it, and open
    /// the dialogue there (`talk_arrival`), or at once if you stand there.
    fn talk_to(&self, who: &Placed, (from, dest): (TilePos, TilePos), now: f64) {
        let over = now >= self.world.borrow().your_walk_end();
        // Book ch. 6 (match): each answer of `plan_talk` is one arm.
        match masters::plan_talk(self.map.get(), from, dest, over, who) {
            Talk::Open(id) => {
                self.pending_talk.replace(None);
                self.on_master.run(id);
            }
            Talk::Go { path, pending } => {
                self.pending_sit.set(None);
                if path.is_empty() || self.walk_to(path, now) {
                    self.pending_talk.replace(Some(pending));
                }
                self.talk_arrival(now);
            }
            Talk::Refuse => {
                let front = (i32::from(who.front.x), i32::from(who.front.y));
                self.markers.borrow_mut().set_refused(front, now);
            }
        }
    }

    /// Opens the pending master's dialogue once your walk to it is over;
    /// forgets it once you are going elsewhere.
    fn talk_arrival(&self, now: f64) {
        if self.door_busy() {
            return;
        }
        let Some(pending) = self.pending_talk.borrow().clone() else {
            return;
        };
        let (dest, end) = {
            let world = self.world.borrow();
            match world.your_dest() {
                Some(dest) => (dest, world.your_walk_end()),
                None => return,
            }
        };
        match pending.due(dest, end, now) {
            TalkDue::Wait => {}
            TalkDue::Drop => {
                self.pending_talk.replace(None);
            }
            TalkDue::Open(id) => {
                self.pending_talk.replace(None);
                self.on_master.run(id);
            }
        }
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
        // Nothing moves while the server takes you through a door.
        if self.door_busy() {
            return;
        }
        // A group's sign first, as it is drawn over everyone: it opens the
        // group's card, and nobody walks.
        let sign = group_signs::hit(x.floor() as i32, y.floor() as i32, &self.sign_hits.borrow());
        if let Some(group) = sign {
            self.on_pick.run(None);
            self.on_sign.run(group);
            return;
        }
        // A tap on another player opens their card instead of walking
        // there (M2 Task 17); a tap anywhere else closes it.
        // Book ch. 6 (match): `tap_at` names a player or the map.
        let tap = input::tap_at(x.floor() as i32, y.floor() as i32, &self.hits.borrow());
        // A tap on a master (its body or its gold tag) talks to it, opening
        // no card (M4 Task 13).
        let mut master = None;
        match tap {
            Tap::Card(id) => match self.master_of(id) {
                Some(placed) => master = Some(placed),
                None => {
                    if let Some(picked) = self.picked(id) {
                        self.on_pick.run(Some(picked));
                    }
                    return;
                }
            },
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
        // The tile the projection puts under the pointer (spec 11), even
        // where a roof or a canopy is drawn over it.
        let to = cam.screen_to_tile(sx, sy);
        // A master is also hit by its own tile, under its feet.
        let master = master.or_else(|| {
            to.and_then(|tile| self.with_placed(|placed| masters::master_at(placed, tile).cloned()))
        });
        if let Some(who) = master {
            self.talk_to(&who, (from, dest), now);
            self.request_frame();
            return;
        }
        // Any other tap goes somewhere else: the dialogue asked for by a
        // tap on a master is forgotten (`masters::PendingTalk`).
        self.pending_talk.replace(None);
        // The boat is the dock's target (M4 Task 10): a tap on it walks to
        // its front tile on the pier, and arriving there opens the panel
        // (`arrivals`).
        if let Some(front) = to.and_then(|tile| dock::boat_at(self.map.get(), tile)) {
            match dock::plan_boat_tap(self.map.get(), from, dest, front) {
                BoatTap::Walk(path) => {
                    self.pending_sit.set(None);
                    self.walk_to(path, now);
                }
                BoatTap::Here => {
                    if now >= self.world.borrow().your_walk_end() {
                        self.on_dock.run(());
                    }
                }
                BoatTap::Refuse => {
                    let cell = cam.screen_to_cell(sx, sy);
                    self.markers.borrow_mut().set_refused(cell, now);
                }
            }
            self.request_frame();
            return;
        }
        // The arena's floor mark and the dais behind it (M4 Task 14): a
        // tap walks to the mark, and stopping there starts the fight
        // (`arrivals`); standing on it already, the fight starts at once.
        if let Some(mark) = to.and_then(|tile| arena::mark_target(self.map.get(), tile)) {
            let over = now >= self.world.borrow().your_walk_end();
            if dest == mark && over {
                self.fight_here();
            } else if let Click::Go(path) =
                input::plan_tap(self.map.get(), from, dest, Some(mark), &taken, yours)
            {
                self.pending_sit.set(None);
                self.walk_to(path, now);
            }
            self.request_frame();
            return;
        }
        // A tap on the door you already stand on asks for it again, as
        // stepping off and back on would; the walk plan alone would stay.
        let over = now >= self.world.borrow().your_walk_end();
        let island = self.island_here();
        if self.forced_map.is_none()
            && let Some(room) = door::door_on_tap(self.map.get(), to, dest, over, island.as_ref())
        {
            self.door_tried.set(Some(dest));
            self.start_door(room, now);
            self.request_frame();
            return;
        }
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

    /// Draws `look` standing, facing the viewer, into `canvas` at `zoom`
    /// CSS pixels per character pixel (1 for the player card, 2 for a
    /// master in the dialogue), its feet near the bottom of a `w` × `h`
    /// CSS pixel frame.
    pub fn draw_portrait(
        &self,
        canvas: &HtmlCanvasElement,
        look: &Look,
        (w, h): (u32, u32),
        zoom: u32,
    ) {
        let dpr = web_sys::window().map_or(1.0, |w| w.device_pixel_ratio());
        let scale = pick_scale(dpr).unsigned_abs();
        canvas.set_width(w * scale);
        canvas.set_height(h * scale);
        let Some(ctx) = context(canvas) else {
            return;
        };
        ctx.set_image_smoothing_enabled(false);
        let zoom = zoom.max(1);
        let s = f64::from(scale * zoom);
        let _ = ctx.set_transform(s, 0.0, 0.0, s, 0.0, 0.0);
        // Centred, with the feet 2 pixels above the frame's bottom, in
        // character pixels.
        let (w, h) = (f64::from(w / zoom), f64::from(h / zoom));
        let x = (w - f64::from(top_sprite::SPRITE_W)) / 2.0;
        let y = h - 2.0 - f64::from(top_sprite::FOOT_ROW);
        self.draw_character(&ctx, look, Act::default(), (x.round(), y));
    }

    /// Draws a picture of the appearance editor into `canvas`, one canvas
    /// pixel per character pixel: `styles/look.css` enlarges it by a whole
    /// number, without smoothing.
    pub fn draw_shot(&self, canvas: &HtmlCanvasElement, shot: &Shot) {
        // A new size also clears what was drawn before.
        canvas.set_width(top_sprite::SPRITE_W.unsigned_abs());
        canvas.set_height(shot.height.unsigned_abs());
        let Some(ctx) = context(canvas) else {
            return;
        };
        let feet = top_sprite::FOOT_ROW - shot.top;
        if feet < shot.height {
            top_sprite::draw_shadow(&mut FramePaint::new(&ctx), (top_sprite::CENTER_X, feet));
        }
        let act = Act {
            heading: shot.heading,
            pose: shot.step.map_or(TopPose::Stand, TopPose::Walk),
            blink: false,
        };
        self.draw_character(&ctx, &shot.look, act, (0.0, -f64::from(shot.top)));
    }

    /// The character's picture, from the cache the room uses, at `x`, `y`.
    fn draw_character(
        &self,
        ctx: &CanvasRenderingContext2d,
        look: &Look,
        act: Act,
        (x, y): (f64, f64),
    ) {
        let key = TopKey::new(look, act, &self.palette.character);
        let mut td = self.topdown.borrow_mut();
        if let Some(sprite) = td.sprites.get(key) {
            let _ = ctx.draw_image_with_html_canvas_element(sprite, x, y);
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

    /// Whether a door trip or a boat crossing is going on: input waits
    /// until it is over.
    fn door_busy(&self) -> bool {
        self.door.get().is_some() || self.crossing.borrow().at_sea()
    }

    /// "Set sail" went out (M4 Task 12): the boat is at sea at once, from
    /// `from` to `to`. Nothing you do moves you until it lands.
    pub fn set_sail(self: &Rc<Self>, from: Place, to: Place) {
        self.pending_sit.set(None);
        self.pending_talk.replace(None);
        self.let_go();
        self.crossing
            .borrow_mut()
            .set_sail(from, to, now_ms(), reduced_motion());
        self.request_frame();
    }

    /// A message from the server, through the crossing first: the messages
    /// to handle now (it, none, or the held ones with it). See
    /// `Crossing::offer`.
    pub fn through_crossing(&self, msg: ServerMsg) -> Vec<ServerMsg> {
        self.crossing.borrow_mut().offer(msg, now_ms())
    }

    /// The connection dropped: no crossing goes on, and the reconnect lands
    /// in the plaza.
    pub fn cancel_crossing(&self) {
        self.crossing.borrow_mut().disconnected();
    }

    /// The connection dropped: the count of players goes at once, without
    /// waiting for a frame (a hidden tab has none), so the old one cannot
    /// show between the reconnect and its `Welcome`.
    pub fn connection_lost(&self) {
        self.world.borrow_mut().connection_lost();
        self.update_hud(now_ms());
    }

    /// Moves the crossing along at `now`; once it lands, its held messages
    /// go to the app. The `borrow_mut` ends before the callback runs, since
    /// the messages come back into the scene.
    fn tick_crossing(&self, now: f64) {
        let landed = self.crossing.borrow_mut().tick(now);
        if !landed.is_empty() {
            self.on_landed.run(landed);
        }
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
                    // Right after the walk there, the legs keep walking
                    // until the `Sat` comes back: no idle frame between.
                    if self.send(&ClientMsg::Sit { at }) {
                        self.world.borrow_mut().expect_sit(now);
                    }
                }
            }
        }
        // A walk that ends on the boat's front tile opens the dock panel,
        // once per stay (a tap on the boat or a walk there).
        let mut watch = self.dock_watch.get();
        if watch.arrive(self.map.get(), dest, now >= end) {
            self.on_dock.run(());
        }
        self.dock_watch.set(watch);
        // Stopping on the arena's floor mark starts the fight against the
        // boss on the dais, once per stay (M4 Task 14).
        let mut mark = self.mark_watch.get();
        let dais = self.dais_here();
        let fight = mark.step(
            self.map.get(),
            dest,
            now < end,
            dais.as_ref().map(|(_, d)| d),
        );
        self.mark_watch.set(mark);
        if let Some(boss) = fight {
            self.on_mark.run(boss);
        }
        if self.door_tried.get().is_some_and(|tried| tried != dest) {
            self.door_tried.set(None);
        }
        if now < end || self.door_tried.get() == Some(dest) {
            return;
        }
        if let Some(to) = door::door_to(self.map.get(), dest, self.island_here().as_ref()) {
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
        self.pending_talk.replace(None);
        self.keys.borrow_mut().clear();
        let from = self.world.borrow().your_dest();
        let trip = DoorTrip::start(to, from, now, now + delay, reduced_motion());
        self.door.set(Some(trip));
        self.send_door(now);
    }

    /// Sends the door request once it is due. If it cannot go out (not
    /// connected), the trip ends.
    fn send_door(&self, now: f64) {
        let Some(mut trip) = self.door.get() else {
            return;
        };
        let due = trip.take_request(self.world.borrow().your_dest(), now);
        self.door.set(Some(trip));
        if due && !self.send(&ClientMsg::UseDoor) {
            self.door.set(None);
        }
    }

    /// Moves the door trip along at `now`: gives up on a request with no
    /// answer, sends a delayed one (a retry), lets held messages through
    /// once the screen is dark, and ends the trip after the fade in.
    fn tick_door(&self, now: f64) {
        let Some(mut trip) = self.door.get() else {
            return;
        };
        // Before sending: a tab hidden past the limit must not ask late.
        if trip.timed_out(now) {
            trip.answer(Answer::Refused, now);
            self.door.set(Some(trip));
        }
        self.send_door(now);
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

    /// A gesture button or key, or the player card: sends the gesture,
    /// unless its button is disabled, it would change nothing, or the last
    /// one went out too recently. It shows once the server sends it back.
    /// Returns whether it went out.
    pub fn gesture(&self, gesture: Gesture) -> bool {
        // Book ch. 13 (closures): the message is sent only if the gate
        // lets it through, so what to do is handed over, not its result.
        hud::send_gesture(gesture, &self.hud.get(), &self.gestures, now_ms(), || {
            self.send(&ClientMsg::Gesture { gesture })
        })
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
        // Book ch. 6 (enums/match): each kind of step is one arm.
        match input::plan_step_sliding(self.map.get(), from, heading) {
            KeyStep::Send(to) => {
                let seq = self.seq.borrow_mut().next();
                if self.send(&ClientMsg::Step { to, seq }) {
                    self.world.borrow_mut().predict(vec![to], at);
                }
            }
            KeyStep::Face(heading) => {
                // Seated, a key that cannot move you leaves you sitting as
                // you are: the server only stands you up for a step it
                // accepts, and spec 11 draws the seated poses front and
                // back only.
                let seated = self.world.borrow().your_seat().is_some();
                if !seated {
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
        // A forced map (`?map=`, debug builds) has its own player: the
        // server's rooms are not drawn.
        if self.forced_map.is_some() {
            return;
        }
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
    /// `Corrected` while a door request waits is the server refusing it
    /// (`DoorTrip::on_server` says what then).
    fn apply_msg(&self, msg: ServerMsg, now: f64) {
        let welcome = matches!(msg, ServerMsg::Welcome { .. });
        if let Some(mut trip) = self.door.get() {
            let shut = trip.on_server(&msg, now);
            self.door.set(Some(trip));
            if shut {
                let mut refusals = self.refusals.get();
                refusals.add(now);
                self.refusals.set(refusals);
            }
        }
        if let ServerMsg::Welcome { room, .. } = &msg {
            self.enter(map_of(room));
            *self.island.borrow_mut() = room
                .place
                .clone()
                .filter(|_| matches!(room.key, RoomKind::Island | RoomKind::Arena));
            self.pending_sit.set(None);
            self.pending_talk.replace(None);
            *self.markers.borrow_mut() = Markers::default();
            self.keys.borrow_mut().clear();
        }
        self.world.borrow_mut().apply(msg, now);
        if welcome {
            // The tile you land on counts as a door already tried: only a
            // walk of yours that ends on a door asks for it (QA, PR #92),
            // never the spot the server put you on.
            self.door_tried.set(self.world.borrow().your_dest());
            // Nor does landing by the boat open the dock panel.
            let mut watch = self.dock_watch.get();
            watch.landed(self.world.borrow().your_dest());
            self.dock_watch.set(watch);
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
        self.tick_crossing(now);
        self.tick_door(now);
        #[cfg(debug_assertions)]
        self.debug_door(now);
        self.arrivals(now);
        self.talk_arrival(now);
        self.step_keys(now);
        #[cfg(debug_assertions)]
        self.debug
            .borrow_mut()
            .tick(&mut self.world.borrow_mut(), now);
        self.world.borrow_mut().tick(now);
        self.draw(now);
        self.update_hud(now);
        self.update_night(now);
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
                here: world.here(),
                door: self.door_notice(now),
                boat_hint: self.boat_hint.get().filter(|_| !self.door_busy()),
                door_plate: self.door_plate.get().filter(|_| !self.door_busy()),
                arena_sign: self.arena_sign.get().filter(|_| !self.door_busy()),
                crossing: self.crossing.borrow().percent(now),
                arrival: self.crossing.borrow().arrival(now).is_some(),
            }
        };
        if next != self.hud.replace(next) {
            self.set_hud.set(next);
        }
    }

    /// What the door's notice says at `now`: a door you are waiting for
    /// comes before the refusal of an earlier one.
    fn door_notice(&self, now: f64) -> Option<DoorNotice> {
        let veil = self.door.get().and_then(|trip| trip.veil(now));
        if veil.is_some_and(|veil| veil.panel) {
            Some(DoorNotice::Opening)
        } else {
            self.refusals.get().showing(now).map(DoorNotice::Refused)
        }
    }

    /// Tells the page when night falls or ends. Every frame, on any screen:
    /// the world is drawn behind the entry and legal pages too.
    fn update_night(&self, now: f64) {
        let night = self.is_night(now);
        // Book ch. 6 (`Option`): `None` differs from both, so the first
        // frame always sends.
        if self.night.replace(Some(night)) != Some(night) {
            self.set_night.set(night);
        }
    }

    /// You as the world shows you: the name and the look (the boss battle's
    /// plate and figure).
    pub fn you(&self) -> Option<(String, Look)> {
        let world = self.world.borrow();
        let you = world.yourself()?;
        Some((you.name.to_string(), you.look))
    }

    /// Whether it is night more than day now (the dock's world map
    /// follows the plaza's sky).
    pub fn is_night(&self, now: f64) -> bool {
        Fade::at(self.hour(now)).is_night()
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
                let sprites = &mut self.topdown.borrow_mut().sprites;
                crate::debug::draw_sheet(&self.canvas, &ctx, sprites);
            }
            return;
        }
        #[cfg(debug_assertions)]
        if self.debug.borrow().art_sheet {
            let key = Some((w, h, Fade::at(self.hour(now)).is_night()));
            let mut debug = self.debug.borrow_mut();
            if debug.art_sheet_drawn != key
                && let (Some(ctx), Some((_, _, night))) = (context(&self.canvas), key)
            {
                crate::debug::draw_art_sheet(&self.canvas, &ctx, night);
                debug.art_sheet_drawn = key;
            }
            return;
        }
        if self.crossing.borrow().at_sea() {
            self.draw_sea(now, dpr, (w, h));
        } else {
            self.draw_world(now, dpr, (w, h));
        }
    }

    /// One frame of a crossing (M4 Task 12, the reference's crossing
    /// screen): the open sea running west under the ferry, its wake behind
    /// it, and you standing on the deck facing the bow, at the same whole
    /// zoom as the world. While the boat is at sea the next place's floor
    /// and objects are drawn into their caches, so landing shows it at once.
    fn draw_sea(&self, now: f64, dpr: f64, (w, h): (u32, u32)) {
        let fade = Fade::at(self.hour(now));
        let night = fade.is_night();
        let crossing = self.crossing.borrow();
        let Some(voyage) = crossing.voyage() else {
            return;
        };
        self.prepare_landing(&voyage.to, fade);
        let mut sea_slot = self.sea.borrow_mut();
        if sea_slot.as_ref().is_none_or(|s| s.night != night) {
            *sea_slot = SeaArt::new(night);
        }
        let Some(art) = sea_slot.as_ref() else {
            return;
        };
        let zoom = self.forced_zoom.unwrap_or_else(|| {
            topdown::pick_zoom(
                f64::from(self.canvas.client_width()),
                f64::from(self.canvas.client_height()),
                dpr,
            )
        });
        // A camera centred on the world's origin: the sea has no edges.
        let far = 1 << 20;
        let bounds = Rect {
            x: -far,
            y: -far,
            w: 2 * far,
            h: 2 * far,
        };
        let cam = Camera::follow_in((0.0, 0.0), bounds, (1, 1), (w as i32, h as i32), zoom);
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
        // The water, tiled over the view and moved west as the boat goes.
        let shift = crossing.sea_shift(now);
        let view = cam.view();
        let size = (art.water.width() as i32, art.water.height() as i32);
        for (x, y) in sea::blocks(&view, shift, size) {
            let _ = ctx.draw_image_with_html_canvas_element(&art.water, x.into(), y.into());
        }
        // Its glints, drifting as in the world and running west with it.
        sea::draw_glints(
            &mut FramePaint::new(&ctx),
            &art.glints,
            &view,
            shift,
            crossing.glint_clock(now),
            if night { 1.0 } else { 0.0 },
        );
        // The boat in the middle, its wake and waterline under it.
        let (bx, by) = (sea::BOAT_FROM_CENTRE.0, sea::BOAT_FROM_CENTRE.1);
        let foam = if night { SEA_FOAM_NIGHT } else { SEA_FOAM };
        for (r, shade) in sea::wake(shift, bx - cam.x) {
            ctx.set_fill_style_str(foam[usize::from(shade)]);
            ctx.fill_rect(
                f64::from(bx + r.x),
                f64::from(by + r.y),
                f64::from(r.w),
                f64::from(r.h),
            );
        }
        let (wx, wy) = art.waterline.1;
        let _ = ctx.draw_image_with_html_canvas_element(
            &art.waterline.0,
            f64::from(bx - wx),
            f64::from(by - wy),
        );
        if let Some((boat, (ox, oy))) = art.boat.get(crossing.boat_frame(now)) {
            let _ = ctx.draw_image_with_html_canvas_element(
                boat,
                f64::from(bx - ox),
                f64::from(by - oy),
            );
        }
        // You on the deck, bobbing with it, facing the bow, with your name.
        let world = self.world.borrow();
        let you = self.drawn.borrow().iter().find(|p| p.you).cloned();
        if let Some(mut you) = you {
            let feet = (
                bx + sea::DECK_FEET.0,
                by + sea::DECK_FEET.1 + crossing.bob(now),
            );
            you.px = (feet.0 - TILE / 2, feet.1 - TOP_FEET_Y);
            you.act = Act {
                heading: Heading::Right,
                pose: TopPose::Stand,
                blink: false,
            };
            you.seat = None;
            you.seat_depth = None;
            you.seat_lift = 0;
            you.alpha = 1.0;
            let at = top_sprite::top_left(feet, None);
            top_sprite::draw_shadow(&mut FramePaint::new(&ctx), feet);
            let key = TopKey::new(&you.look, you.act, &self.palette.character);
            let mut td = self.topdown.borrow_mut();
            if td.scratch.is_none() {
                td.scratch = offscreen(top_sprite::SPRITE_W as u32, top_sprite::SPRITE_H as u32);
            }
            let TopDownState {
                scratch, sprites, ..
            } = &mut *td;
            if let Some(picture) = sprites.get(key) {
                match (&art.shade, scratch.as_ref()) {
                    // By night the sprite is darkened by the sea's night,
                    // as on land.
                    (Some(shade), Some((canvas, sc))) => {
                        night_sprite(sc, picture, shade, at, at);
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
            drop(td);
            self.draw_names(&ctx, (&world, std::slice::from_ref(&you)), &cam, dpr, now);
        }
        ctx.set_global_alpha(1.0);
    }

    /// While the boat is at sea: the place it sails to gets its floor,
    /// objects and layer of life drawn into the caches now, so the frame
    /// after landing only blits them.
    fn prepare_landing(&self, to: &Place, fade: Fade) {
        let Some(id) = world::map_of(to).map(|id| self.forced_map.unwrap_or(id)) else {
            return;
        };
        let Some(map) = maps().get(id) else {
            return;
        };
        let interior = map.spawn().is_none();
        let island = match to {
            Place::Island(island) | Place::Arena(island) => Some(island),
            Place::Plaza => None,
        };
        let mut td = self.topdown.borrow_mut();
        td.refresh(id, map, interior, palette::biome_of(id, island), fade);
        td.life(id, map, interior, life_seed);
    }

    /// One frame of the world (spec 11, ADR 024): the cached floor, the
    /// target marker on it, then the standing objects and the players back
    /// to front, each object a blit of its cached picture.
    /// The characters are the square-headed sprites of spec 11
    /// (`topdown::sprite`), each picture cached once; their names, bubbles
    /// and typing dots go on top (`draw_topdown_names`). The layer of life
    /// (`life::top`): the water's glints on the floor, the swaying trees
    /// and the fountain among the objects, the smoke, butterflies and
    /// fireflies over them; by night the night art laid over the day art
    /// with the night's opacity. The camera is kept for clicks
    /// (`camera`).
    fn draw_world(&self, now: f64, dpr: f64, (w, h): (u32, u32)) {
        let map = self.map.get();
        let interior = self.in_room();
        let world = self.world.borrow();
        let spawn = spawn_of(map);
        // Your pixel-locked position (`World::your_px`), the very pixel your
        // sprite is drawn from, so the scenery moves under you by the same
        // whole pixels on both axes of a diagonal.
        let (fx, fy) = world
            .your_px(now)
            .unwrap_or((i32::from(spawn.x) * TILE, i32::from(spawn.y) * TILE));
        let zoom = self.forced_zoom.unwrap_or_else(|| {
            topdown::pick_zoom(
                f64::from(self.canvas.client_width()),
                f64::from(self.canvas.client_height()),
                dpr,
            )
        });
        let screen = (w as i32, h as i32);
        let inset = (self.bottom_inset.get() * dpr).round() as i32;
        let free = (screen.0, (screen.1 - inset).max(screen.1 / 4));
        // The camera looks a little above your feet, as the maps sheet
        // frames it, from the same rounded position as your sprite.
        let focus = (f64::from(fx + 16), f64::from(fy + 8));
        let bounds = floors::camera_bounds(map, interior);
        // A room fills the screen with its walls (`room_zoom`).
        let zoom = if interior && self.forced_zoom.is_none() {
            topdown::room_zoom(zoom, free, bounds)
        } else {
            zoom
        };
        let mut cam = Camera::follow_in(focus, bounds, (map.width(), map.height()), free, zoom);
        // Drawn down to the screen's bottom, under the chat sheet too.
        cam.h = (screen.1 + zoom - 1) / zoom;
        self.camera.set(Some(cam));

        let fade = Fade::at(self.hour(now));
        let biome = self.biome();
        let mut td = self.topdown.borrow_mut();
        // How the cache is checked: in a debug build, the console shows one
        // line per rebuild, so a session by day shows exactly one.
        if let Some(pictures) = td.refresh(self.map_id.get(), map, interior, biome, fade)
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
        let Some(mut ctx) = context(&self.canvas) else {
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
        // The target marker lies on the ground, under the objects and
        // players.
        ctx.set_global_alpha(1.0);
        self.draw_markers(&mut ctx, &world, now);

        let mut players = self.drawn.borrow_mut();
        world.drawn_into(now, &mut players);
        self.with_placed(|placed| {
            npcs_into(
                map,
                &self.texts.borrow(),
                (self.npc_look, placed),
                &mut players,
            );
        });
        // Not right after landing by the boat: only once you walk there.
        let hint_shown = !self.door_busy() && self.dock_watch.get().hint_shown();
        self.boat_hint
            .set(boat_hint(map, &world, &cam, dpr, now).filter(|_| hint_shown));
        let island = self.island_here();
        self.door_plate
            .set(door_plate(map, island.as_ref(), &world, &cam, dpr, now));
        let dais_here = self.dais_here();
        self.arena_sign
            .set(dais_here.as_ref().and_then(|_| arena_sign(map, &cam, dpr)));
        #[cfg(debug_assertions)]
        if self.debug.borrow().trace
            && let Some(you) = players.iter().find(|p| p.you)
        {
            let tile = world.your_tile(now).map_or((0, 0), |t| (t.x, t.y));
            // The walk frame (0..=3), or -1 when not walking.
            let walking = match you.act.pose {
                TopPose::Walk(frame) => i32::from(frame),
                _ => -1,
            };
            let line = format!(
                "trace,{now:.2},{},{},{},{},{:?},{},{},{},{},{}",
                you.px.0,
                you.px.1,
                tile.0,
                tile.1,
                you.act.heading,
                walking,
                u8::from(you.seat.is_some()),
                cam.x,
                cam.y,
                cam.zoom,
            );
            web_sys::console::log_1(&line.into());
        }
        // Book ch. 13 (iterators): the objects and the players become one
        // list of drawables, culled to the view and sorted by depth, in
        // the list kept from the last frame.
        let things = base.pieces.iter().enumerate().map(|(i, p)| order::Drawn {
            key: p.key,
            bounds: p.bounds,
            item: TopItem::Thing(i),
        });
        let people = players.iter().enumerate().map(|(i, p)| top_player(i, p));
        // The arena's boss on its dais, with the sockets (M4 Task 14).
        let mut dais_art = self.dais_art.borrow_mut();
        let boss = dais_here.and_then(|(island, d)| {
            let object = map.boss_dais()?;
            if dais_art.is_none() {
                *dais_art = DaisArt::new();
            }
            dais_art.as_mut()?.compose(&island, &d, object, now);
            Some(dais_item(object))
        });
        let mut list = self.top_drawn.borrow_mut();
        order::cull_and_sort_into(things.chain(people).chain(boss), &view, &mut list);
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
                TopItem::Boss { at } => {
                    let Some(art) = dais_art.as_ref() else {
                        continue;
                    };
                    // Darkened by the night like a character.
                    for (layer, alpha) in layers.iter().flatten() {
                        ctx.set_global_alpha(*alpha);
                        let picture = match &layer.shade {
                            Some(shade) => {
                                night_sprite(
                                    &art.scratch_ctx,
                                    &art.canvas,
                                    shade,
                                    layer.floor_at,
                                    at,
                                );
                                &art.scratch
                            }
                            None => &art.canvas,
                        };
                        let _ = ctx.draw_image_with_html_canvas_element(
                            picture,
                            at.0.into(),
                            at.1.into(),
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
        drop(dais_art);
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
        // The "can't go there" cross goes over everything in the world: a
        // click on the fountain or a roof must show it, not hide it behind
        // what was clicked.
        self.draw_refused(&mut ctx, now);
        self.draw_names(&ctx, (&world, &players), &cam, dpr, now);
        ctx.set_global_alpha(1.0);
        if let Some(veil) = self.door.get().and_then(|trip| trip.veil(now)) {
            self.draw_veil(&ctx, veil, dpr);
        }
        self.draw_minimap(map, (&world, &players), now);
        self.draw_place_map(map, (&world, &players), now);
    }

    /// The names: light text on a dark pill above each player (yours on a
    /// red one, a master's gold with a "!"), anchored to the sprites
    /// (`topdown::anchor`) and laid out by `names::layout` so that no pill
    /// covers another or a head. Drawn in CSS pixels (scaled by the device
    /// pixel ratio), so the text stays the same size at every zoom, after
    /// everything else. The speech bubbles and typing dots go over them
    /// (`draw_bubbles`).
    fn draw_names(
        &self,
        ctx: &CanvasRenderingContext2d,
        (world, players): (&World, &[Drawn]),
        cam: &Camera,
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
                // Talking to a master, your own name is left out.
                if p.you && self.talking.get() {
                    return None;
                }
                let tag = NameTag {
                    text: &p.name,
                    x: a.x,
                    head_top: a.head_top,
                    ground: a.ground,
                    tile: (p.pos.x.round() as i32, p.pos.y.round() as i32),
                    you: p.you,
                    crown: if self.is_master(p.id) {
                        anchor::crown(cam.zoom, dpr)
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
            zoom: cam.zoom,
        };
        self.draw_name_layer(ctx, world, &tags, style, dpr, now);
    }

    /// Paints the minimap: the part of the map around you. Nothing while it
    /// is hidden.
    fn draw_minimap(&self, map: &Map, people: (&World, &[Drawn]), now: f64) {
        // A hidden minimap's canvas (`display: none`) has no width.
        if self.minimap.client_width() == 0 {
            return;
        }
        let mine = people.0.your_pos(now).map(|p| (p.x, p.y));
        let view = minimap::View::new((map.width(), map.height()), mine);
        let mut td = self.topdown.borrow_mut();
        self.paint_map(&self.minimap, view, &mut td.mini, map, people, now);
    }

    /// Paints the enlarged map, while its dialog is open: the whole place,
    /// as large as fits, and the marks for its legend. Closed, it costs one
    /// look at an empty `Option` per frame.
    fn draw_place_map(&self, map: &Map, people: (&World, &[Drawn]), now: f64) {
        let mut enlarged = self.enlarged.borrow_mut();
        // Book ch. 6 (let-else): not open, or not measured yet, and there is
        // nothing to draw.
        let Some(big) = enlarged.as_mut() else {
            return;
        };
        let Some(room) = big.room else {
            return;
        };
        let view = minimap::View::whole(map, minimap::fit(map, room));
        self.paint_map(&big.canvas, view, &mut big.still, map, people, now);
        let marks = self.marks_here(map);
        if marks != big.marks {
            big.marks.clone_from(&marks);
            let set_marks = big.set_marks;
            // Book ch. 15 (`RefCell`): the borrow ends before the page hears
            // of it, as it may call the scene back.
            drop(enlarged);
            // `try_set`: the dialog may be closing in this very frame, and
            // its signal is gone before its canvas is.
            set_marks.try_set(marks);
        }
    }

    /// The marks on the map you are on, for a legend.
    fn marks_here(&self, map: &Map) -> Vec<Mark> {
        let crew = self.masters.borrow();
        let here = crew.map == Some(self.map_id.get());
        let placed = crew.placement.placed.iter().filter(|_| here);
        minimap::marks(map, placed.map(|p| p.master.marker))
    }

    /// Paints what `view` shows of the map on `canvas`: the piece of its
    /// still picture, then the masters and the players in view. The minimap
    /// and the enlarged map are both this, each with its own view and its
    /// own `still`.
    fn paint_map(
        &self,
        canvas: &HtmlCanvasElement,
        view: minimap::View,
        still: &mut MiniStill,
        map: &Map,
        (world, players): (&World, &[Drawn]),
        now: f64,
    ) {
        let night = self.is_night(now);
        let (w, h) = view.size();
        if canvas.width() != w as u32 || canvas.height() != h as u32 {
            canvas.set_width(w as u32);
            canvas.set_height(h as u32);
        }
        let Some(ctx) = context(canvas) else {
            return;
        };
        let mut paint = FramePaint::new(&ctx);
        let key = (self.map_id.get(), night, self.biome());
        let picture = still.get(key, view.px(), map, &self.palette, |p| to_canvas(&p));
        let Some(picture) = picture else {
            return;
        };
        let size = (picture.width() as i32, picture.height() as i32);
        let piece = view.piece(size, still::pad(view.px()));
        // A room is smaller than the minimap: the ground goes around it.
        if piece.size != (w, h) {
            let ground = still::ground(map, &self.palette, night);
            paint.fill_rect(0, 0, w, h, ground);
        }
        // Book ch. 4 (borrowing): the picture is only borrowed from the
        // cache, for this one copy.
        let (pw, ph) = (f64::from(piece.size.0), f64::from(piece.size.1));
        let _ = ctx.draw_image_with_html_canvas_element_and_sw_and_sh_and_dx_and_dy_and_dw_and_dh(
            picture,
            piece.from.0.into(),
            piece.from.1.into(),
            pw,
            ph,
            piece.to.0.into(),
            piece.to.1.into(),
            pw,
            ph,
        );
        // The island's masters, once they stand on this map.
        {
            let crew = self.masters.borrow();
            if crew.map == Some(self.map_id.get()) {
                let spots = crew
                    .placement
                    .placed
                    .iter()
                    .map(|p| (p.at, p.master.marker));
                view.draw_masters(&mut paint, spots, &self.palette);
            }
        }
        let you = world.you();
        let others = players
            .iter()
            .filter(|p| Some(p.id) != you && !is_npc(p.id))
            .map(|p| (p.pos.x, p.pos.y));
        let mine = world.your_pos(now).map(|p| (p.x, p.y));
        view.draw_dots(&mut paint, others, mine, &self.palette, night);
    }

    /// The door veil over the whole scene; the HUD stays above it, in the
    /// page, with the "Entering…" notice.
    fn draw_veil(&self, ctx: &CanvasRenderingContext2d, veil: Veil, dpr: f64) {
        let (w, h) = (self.canvas.client_width(), self.canvas.client_height());
        let _ = ctx.set_transform(dpr, 0.0, 0.0, dpr, 0.0, 0.0);
        ctx.set_global_alpha(veil.alpha);
        ctx.set_fill_style_str(VEIL);
        ctx.fill_rect(0.0, 0.0, w.into(), h.into());
        ctx.set_global_alpha(1.0);
    }

    /// The target marker, on the ground under the players. It only shows
    /// while you still head for it: once the server sends you elsewhere,
    /// it goes. The refused cross is drawn later (`draw_refused`).
    fn draw_markers(&self, ctx: &mut CanvasRenderingContext2d, world: &World, now: f64) {
        let markers = self.markers.borrow();
        let art = |(x, y): (i32, i32)| (x * TILE, y * TILE);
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
    /// players (the world transform is set).
    fn draw_refused(&self, ctx: &mut CanvasRenderingContext2d, now: f64) {
        let markers = self.markers.borrow();
        if let Some(m) = markers.refused
            && let Some(t) = m.progress(now)
        {
            // Full strength at first, then fades out.
            ctx.set_global_alpha(1.0 - t * t);
            let at = (m.cell.0 * TILE, m.cell.1 * TILE);
            marker::draw_refused(ctx, at, now - m.start_ms, &self.palette);
            ctx.set_global_alpha(1.0);
        }
    }

    /// The names of `tags`, laid out and drawn, then their bubbles. `style`
    /// says how big the heads are and the bodies are wide on screen.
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
        // A master's name is bold (the gold tag), so it is measured in its
        // own font.
        let masters: Vec<bool> = tags.iter().map(|(_, p)| self.is_master(p.id)).collect();
        let text_w = |i: usize, merged: usize| {
            let text = label(&list[i], merged);
            ctx.set_font(if masters[i] { MASTER_FONT } else { NAME_FONT });
            ctx.measure_text(&text).map_or(0.0, |m| m.width()).ceil() as i32
        };
        // The HUD panels on screen. A pill that would sit under one is not
        // drawn (the reference's world labels do the same), so no panel
        // ever hides part of a name; the bubbles keep off them too, and the
        // groups' signs go round them.
        let (hud, chat_open) = hud_panels();
        // A leader's sign takes the place of the name (M8 Task 8), so it is
        // placed first and the names keep off it.
        let kept = self.group_signs.borrow();
        let (theme, signs) = &*kept;
        let signed = self.place_signs(ctx, (tags, signs), &hud, style.head);
        // Book ch. 13 (iterators): the tags with no sign, by index. `pills`
        // is laid out for these alone, then points at `tags` again.
        let named: Vec<usize> = (0..tags.len())
            .filter(|&i| !signed.iter().any(|s| s.tag == i))
            .collect();
        let bare: Vec<NameTag<'_>> = named.iter().map(|&i| list[i]).collect();
        // The signs, and the heads that have no pill of their own.
        let taken: Vec<Rect> = signed
            .iter()
            .filter_map(|s| s.rect)
            .chain(signed.iter().map(|s| s.head))
            .collect();
        let mut pills = names::layout_around(&bare, view_w, style.head, &taken, |i, merged| {
            text_w(named[i], merged)
        });
        for pill in &mut pills {
            pill.owner = named[pill.owner];
        }
        let body = style.body_half;
        // Where each player is, for taps: the body (hair to feet, 14 px to
        // each side of the middle, as in the reference) and the pill.
        {
            let mut hits = self.hits.borrow_mut();
            hits.clear();
            // The ferryman is part of the scenery: a tap on him walks
            // there, it opens no card. A tap on a master talks to it
            // (`on_point`).
            let tappable = |p: &Drawn| !is_npc(p.id) || self.is_master(p.id);
            let people = || tags.iter().filter(|(_, p)| tappable(p));
            hits.extend(people().map(|(tag, p)| PlayerHit {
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
                let (tag, p) = tags.get(pill.owner).filter(|(_, p)| tappable(p))?;
                Some(PlayerHit {
                    id: p.id,
                    you: p.you,
                    ground: tag.ground,
                    rect: pill.rect,
                })
            }));
        }
        // Debug builds write the other players' and the masters' bodies on
        // the canvas as `data-hits="Name:x,y,w,h;..."`, so a local test
        // script can tap one without guessing where it is drawn.
        #[cfg(debug_assertions)]
        {
            let text: String = tags
                .iter()
                .filter(|(_, p)| !p.you && (!is_npc(p.id) || self.is_master(p.id)))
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
        let shown: Vec<&Pill> = pills
            .iter()
            .filter(|pill| !hud.iter().any(|h| h.intersects(&pill.rect)))
            .collect();
        // The boat's hint (set this frame by `boat_hint`) rises above any
        // pill it would cover, and above your own body (hair to feet), so
        // neither a name nor you hides under it on a phone.
        // Book ch. 13 (iterators): `chain` adds your body, if any, to the
        // pills.
        let you = tags.iter().find(|(_, p)| p.you).map(|(tag, _)| Rect {
            x: tag.x - body,
            y: tag.head_top - 2,
            w: 2 * body,
            h: tag.ground - tag.head_top + 4,
        });
        if let Some((x, y)) = self.boat_hint.get() {
            let rects: Vec<Rect> = shown.iter().map(|pill| pill.rect).chain(you).collect();
            let tip = names::hint_clear_of((x, y), names::HINT_H, view_w, &rects);
            self.boat_hint.set(Some((x, tip)));
        }
        // So does the arena door's plate (M4 Task 14).
        if let Some((x, y)) = self.door_plate.get() {
            let rects: Vec<Rect> = shown
                .iter()
                .map(|pill| pill.rect)
                .chain(signed.iter().filter_map(|s| s.rect))
                .collect();
            let tip = names::hint_clear_of((x, y), names::DOOR_PLATE_H, view_w, &rects);
            self.door_plate.set(Some((x, tip)));
        }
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
            // The pill is the bottom of its rectangle; a master's sign
            // stands in the room above it (`NameTag::crown`).
            let y = r.y + r.h - PILL_H;
            let marker = tags
                .get(pill.owner)
                .and_then(|t| self.master_marker(t.1.id));
            let npc = tags.get(pill.owner).is_some_and(|t| is_npc(t.1.id));
            ctx.set_global_alpha(alpha(pill));
            let (cx, cy) = (
                f64::from(r.x) + f64::from(r.w) / 2.0,
                f64::from(y + PILL_H / 2 + 1),
            );
            if let Some(marker) = marker {
                let plate = Rect {
                    x: r.x,
                    y,
                    w: r.w,
                    h: PILL_H,
                };
                draw_gold_tag(ctx, plate);
                ctx.set_font(MASTER_FONT);
                ctx.set_fill_style_str(MASTER_TEXT);
                let _ = ctx.fill_text(&label(tag, pill.merged), cx, cy);
                ctx.set_font(NAME_FONT);
                // The sign, in device pixels at the scene's zoom, like the
                // characters, its bottom `CROWN_GAP` above the tag.
                let _ = ctx.set_transform(1.0, 0.0, 0.0, 1.0, 0.0, 0.0);
                let bottom = f64::from(y - anchor::CROWN_GAP) * dpr;
                let lift = signs::bob(marker, now, reduced_motion());
                // Over the master's own head, not the tag's middle: a tag
                // pushed in from the edge must not carry the sign away.
                let px = |v: i32| (f64::from(v) * dpr).round() as i32;
                let sx = signs::sign_x(
                    px(tag.x),
                    (px(r.x), px(r.x + r.w)),
                    signs::half_width(marker, style.zoom),
                );
                signs::draw_marker(
                    &mut FramePaint::new(ctx),
                    marker,
                    (sx, bottom.round() as i32),
                    style.zoom,
                    lift,
                );
                let _ = ctx.set_transform(dpr, 0.0, 0.0, dpr, 0.0, 0.0);
                continue;
            }
            ctx.set_fill_style_str(if npc {
                NPC_PILL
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
            ctx.set_fill_style_str(if npc { NPC_TEXT } else { text.as_str() });
            let _ = ctx.fill_text(&label(tag, pill.merged), cx, cy);
        }
        // The signs, over the names. To the bubbles each is its leader's pill,
        // so what the leader says points at it.
        for s in &signed {
            let Some(rect) = s.rect else {
                continue;
            };
            ctx.set_global_alpha(tags[s.tag].1.alpha);
            group_signs::draw(ctx, &signs[s.sign], rect, *theme, dpr);
            pills.push(Pill {
                owner: s.tag,
                merged: 0,
                rect,
                lift: 0,
                side: 0,
                leader: Vec::new(),
            });
        }
        ctx.set_text_align("center");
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

    /// Where the signs of the leaders in `tags` go, off the heads and the
    /// panels, kept for the taps too (`sign_hits`).
    fn place_signs(
        &self,
        ctx: &CanvasRenderingContext2d,
        (tags, signs): (&[(NameTag<'_>, &Drawn)], &[GroupSign]),
        hud: &[Rect],
        (head_w, head_h): (i32, i32),
    ) -> Vec<Signed> {
        let mut hits = self.sign_hits.borrow_mut();
        hits.clear();
        if signs.is_empty() {
            return Vec::new();
        }
        let view = (self.canvas.client_width(), self.canvas.client_height());
        let head = |tag: &NameTag<'_>| Rect {
            x: tag.x - head_w / 2,
            y: tag.head_top,
            w: head_w,
            h: head_h,
        };
        let line_w = |font: &str, text: &str| {
            ctx.set_font(font);
            ctx.measure_text(text).map_or(0.0, |m| m.width()).ceil() as i32
        };
        // Book ch. 13 (iterators): a sign whose leader is off the screen
        // finds no tag, and `filter_map` drops it.
        let mut signed: Vec<Signed> = signs
            .iter()
            .enumerate()
            .filter_map(|(sign, s)| {
                let tag = tags.iter().position(|(_, p)| p.id == s.leader)?;
                Some(Signed {
                    sign,
                    tag,
                    head: head(&tags[tag].0),
                    rect: None,
                })
            })
            .collect();
        let spots: Vec<group_signs::Spot> = signed
            .iter()
            .map(|s| {
                let (tag, sign) = (&tags[s.tag].0, &signs[s.sign]);
                let whose = line_w(group_signs::WHOSE_FONT, &sign.whose);
                let how = line_w(group_signs::HOW_FONT, &sign.how);
                group_signs::Spot {
                    x: tag.x,
                    head_top: tag.head_top,
                    ground: tag.ground,
                    w: group_signs::width(whose.max(how), view.0),
                }
            })
            .collect();
        ctx.set_font(NAME_FONT);
        let taken: Vec<Rect> = tags
            .iter()
            .map(|(tag, _)| head(tag))
            .chain(hud.iter().copied())
            .collect();
        let placed = group_signs::place(&spots, view, &taken);
        for (s, rect) in signed.iter_mut().zip(placed) {
            s.rect = rect;
            if let Some(rect) = rect {
                hits.push((signs[s.sign].group, rect));
            }
        }
        // As `data-hits`, for a local test script.
        #[cfg(debug_assertions)]
        {
            let text: String = hits
                .iter()
                .map(|(group, r)| format!("{}:{},{},{},{};", group.0, r.x, r.y, r.w, r.h))
                .collect();
            if self.canvas.get_attribute("data-signs").as_deref() != Some(text.as_str()) {
                let _ = self.canvas.set_attribute("data-signs", &text);
            }
        }
        signed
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
}

/// One thing the frame draws in depth order.
// Book ch. 6 (enums with data): an object carries its cached piece, a
// player where its sprite and its feet go.
#[derive(Debug, Clone, Copy, PartialEq)]
enum TopItem {
    /// A standing object: its index in the art's pieces.
    Thing(usize),
    /// The arena's boss on the dais, with the sockets (M4 Task 14): the
    /// picture's top-left corner, in world pixels.
    Boss { at: (i32, i32) },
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

/// Where a standing character's feet go below its tile's top edge (the
/// maps sheet: `y·32 + 29`).
const TOP_FEET_Y: i32 = 29;

/// Player ids from here up are the map's NPCs, drawn by the client only:
/// far above the server's ids and the debug guests'.
const NPC_IDS: u32 = u32::MAX - 255;

/// Whether `id` is one of the map's NPCs (the ferryman), not a player.
fn is_npc(id: PlayerId) -> bool {
    id.0 >= NPC_IDS
}

/// The ferryman's look: the reference's colours (`m4-content.js`), matched
/// to the character palette as a master's are.
fn ferryman_look() -> Look {
    let css = |c: &str| Some(c.to_string());
    portrait_look(Some(&NpcLookView {
        skin: css("#a8724c"),
        hair: css("#e8e0d0"),
        shirt: css("#2f5a8a"),
        pants: css("#2a2a35"),
        hat: css("#1f3a5a"),
        beard: Some(true),
        beard_color: css("#e8e0d0"),
        glasses: None,
        glasses_color: None,
        hair_style: None,
        bun: None,
        dress: None,
    }))
}

/// Adds the map's NPCs to the players drawn this frame, so they are
/// sorted, drawn and tagged like everyone, under ids no player has: the
/// ferryman (`ferryman`'s look), and each master on its spot (`placed`,
/// with its own look and name from the content), standing there and
/// facing its way. A master spot with no master stays empty.
fn npcs_into(
    map: &Map,
    texts: &Texts,
    (ferryman, placed): (Look, &[Placed]),
    out: &mut Vec<Drawn>,
) {
    // Book ch. 13 (iterators): `zip` numbers the NPCs from `NPC_IDS`.
    for (npc, id) in map.npcs().iter().zip(NPC_IDS..) {
        let heading = match npc.facing {
            NpcFacing::Down => top_sprite::Heading::Front,
            NpcFacing::Up => top_sprite::Heading::Back,
            NpcFacing::Left => top_sprite::Heading::Left,
            NpcFacing::Right => top_sprite::Heading::Right,
        };
        let (name, look) = match npc.role {
            NpcRole::Ferryman => (Rc::clone(&texts.ferryman), ferryman),
            NpcRole::Master => match masters::master_at(placed, npc.at) {
                Some(p) => (Rc::clone(&p.master.name), p.master.look),
                None => continue,
            },
        };
        out.push(Drawn {
            id: PlayerId(id),
            name,
            look,
            pos: Point::from(npc.at),
            px: (i32::from(npc.at.x) * TILE, i32::from(npc.at.y) * TILE),
            act: Act {
                heading,
                ..Act::default()
            },
            seat: None,
            you: false,
            alpha: 1.0,
            hidden: false,
            seat_depth: None,
            seat_lift: 0,
        });
    }
}

/// How near the boat's front tile (in steps) the player must be for the
/// boat's hint to show.
const HINT_NEAR: i32 = 5;

/// Where the boat's hint points this frame, in CSS pixels: the top of the
/// boat's mast, when the player stands or walks within `HINT_NEAR` steps
/// of its front tile and the boat is on screen.
fn boat_hint(map: &Map, world: &World, cam: &Camera, dpr: f64, now: f64) -> Option<(i32, i32)> {
    let you = world.your_tile(now)?;
    let boat = map.objects().iter().find(|o| {
        o.sailing_front.is_some_and(|f| {
            let (dx, dy) = (
                i32::from(f.x) - i32::from(you.x),
                i32::from(f.y) - i32::from(you.y),
            );
            dx.abs().max(dy.abs()) <= HINT_NEAR
        })
    })?;
    let wx = i32::from(boat.origin.x) * TILE + i32::from(boat.width) * TILE / 2;
    let wy = i32::from(boat.origin.y) * TILE - i32::from(boat.height_px) + 4;
    let css = |world_px: i32, cam_px: i32| {
        (f64::from((world_px - cam_px) * cam.zoom) / dpr).round() as i32
    };
    let (x, y) = (css(wx, cam.x), css(wy, cam.y));
    let (w, h) = (
        (f64::from(cam.w * cam.zoom) / dpr) as i32,
        (f64::from(cam.h * cam.zoom) / dpr) as i32,
    );
    ((0..w).contains(&x) && (40..h).contains(&y)).then_some((x, y))
}

/// A world point in CSS pixels from the canvas corner, under `cam`.
fn to_css(cam: &Camera, dpr: f64, (wx, wy): (i32, i32)) -> (i32, i32) {
    let css = |world_px: i32, cam_px: i32| {
        (f64::from((world_px - cam_px) * cam.zoom) / dpr).round() as i32
    };
    (css(wx, cam.x), css(wy, cam.y))
}

/// Whether a CSS point is on the canvas, below the top band of the HUD.
fn on_screen(cam: &Camera, dpr: f64, (x, y): (i32, i32)) -> bool {
    let (w, h) = (
        (f64::from(cam.w * cam.zoom) / dpr) as i32,
        (f64::from(cam.h * cam.zoom) / dpr) as i32,
    );
    (0..w).contains(&x) && (40..h).contains(&y)
}

/// Where the arena door's plate points (M4 Task 14), in CSS pixels: above
/// the island's arena door, while the player is within `HINT_NEAR` steps
/// of the tile in front of it (as the boat's hint).
fn door_plate(
    map: &Map,
    island: Option<&IslandRef>,
    world: &World,
    cam: &Camera,
    dpr: f64,
    now: f64,
) -> Option<(i32, i32)> {
    let you = world.your_tile(now)?;
    // Book ch. 13 (iterators): `filter_map` keeps only the objects with a
    // door, and `find` stops at the first one leading into an arena.
    let door = map
        .objects()
        .iter()
        .filter_map(|o| o.door.as_ref())
        .find(|d| door::door_to(map, d.at, island) == Some(RoomKind::Arena))?;
    let (dx, dy) = (
        i32::from(door.front.x) - i32::from(you.x),
        i32::from(door.front.y) - i32::from(you.y),
    );
    if dx.abs().max(dy.abs()) > HINT_NEAR {
        return None;
    }
    let tip = to_css(
        cam,
        dpr,
        (
            i32::from(door.at.x) * TILE + TILE / 2,
            i32::from(door.at.y) * TILE - DOOR_PLATE_RISE,
        ),
    );
    on_screen(cam, dpr, tip).then_some(tip)
}

/// How far above the door tile's top edge the door plate's arrow points:
/// over the arena's lintel (the reference: `y·32 − 50`).
const DOOR_PLATE_RISE: i32 = 50;

/// Where the arena's sign points (M4 Task 14), in CSS pixels: just under
/// the floor mark, the sign hanging below it.
fn arena_sign(map: &Map, cam: &Camera, dpr: f64) -> Option<(i32, i32)> {
    let mark = map.fight_mark()?;
    let tip = to_css(
        cam,
        dpr,
        (
            i32::from(mark.x) * TILE + TILE / 2,
            (i32::from(mark.y) + 1) * TILE - 4,
        ),
    );
    on_screen(cam, dpr, tip).then_some(tip)
}

/// The arena's boss on `dais`, as the depth sort sees it.
fn dais_item(dais: &Object) -> order::Drawn<TopItem> {
    let at = dais::figure_at(dais);
    order::Drawn {
        key: dais::depth_key(dais),
        bounds: Rect {
            x: at.0,
            y: at.1,
            w: dais::ART_W,
            h: dais::ART_H,
        },
        item: TopItem::Boss { at },
    }
}

/// The arena's boss and its sockets as one canvas (M4 Task 14): each frame
/// of the figure made once (`boss::standing`), then laid with the sockets
/// into a picture of `dais::ART_W` × `dais::ART_H`, which the frame draws
/// (and darkens at night, with its own scratch canvas).
struct DaisArt {
    figures: FigureCache<Option<HtmlCanvasElement>>,
    canvas: HtmlCanvasElement,
    ctx: CanvasRenderingContext2d,
    scratch: HtmlCanvasElement,
    scratch_ctx: CanvasRenderingContext2d,
}

impl DaisArt {
    fn new() -> Option<DaisArt> {
        let (w, h) = (dais::ART_W as u32, dais::ART_H as u32);
        let (canvas, ctx) = offscreen(w, h)?;
        let (scratch, scratch_ctx) = offscreen(w, h)?;
        Some(DaisArt {
            figures: FigureCache::default(),
            canvas,
            ctx,
            scratch,
            scratch_ctx,
        })
    }

    /// Lays the boss of `d` (standing still, or in its idle loop) and the
    /// sockets on `object`'s step into the picture, for the frame at
    /// `now`.
    fn compose(&mut self, island: &IslandRef, d: &Dais, object: &Object, now: f64) {
        let frame = boss::frame_at(BossPose::Idle, 0.0, now, crate::ui::battle::still_now());
        let figure = self.figures.get_or_make(ArtKey::new(&d.boss, frame), || {
            let look = BossLook::of(d.boss.as_str(), &island.to_string(), &d.name);
            crate::ui::battle::to_canvas(&boss::standing(&look, frame))
        });
        let ctx = &self.ctx;
        ctx.clear_rect(0.0, 0.0, f64::from(dais::ART_W), f64::from(dais::ART_H));
        if let Some(figure) = &figure {
            let _ = ctx.draw_image_with_html_canvas_element(figure, 0.0, 0.0);
        }
        let (ox, oy) = dais::figure_at(object);
        for ((x, y, w, h), colour) in dais::socket_fills(object, &d.sockets) {
            ctx.set_fill_style_str(colour);
            ctx.fill_rect(
                f64::from(x - ox),
                f64::from(y - oy),
                f64::from(w),
                f64::from(h),
            );
        }
    }
}

/// A player as the depth sort sees it, from its pixel-locked
/// position (`Drawn::px`), the same the camera follows, so it never jitters
/// and walks a diagonal without a staircase.
///
/// Sliding onto a seat, seated, and standing up while still on the seat's
/// tile, the player sorts by the seat (`Drawn::seat_depth`), so the order
/// against the seat never flips on the sit frame. The seat's lift grows
/// and shrinks with the step (`Drawn::seat_lift`), so the sprite and the
/// name tag above it do not jump either.
fn top_player(index: usize, p: &Drawn) -> order::Drawn<TopItem> {
    let (bx, by) = p.px;
    let feet = (bx + TILE / 2, by + TOP_FEET_Y);
    let id = (1u64 << 32) | u64::from(p.id.0);
    let seated = p
        .seat
        .filter(|_| matches!(p.act.pose, TopPose::Sit | TopPose::SitWave(_)));
    let key = match p.seat_depth {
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
            DepthKey::seated(footprint, backrest, feet.0, id)
        }
        None => DepthKey::character(feet, id),
    };
    // The walk's bob and the dance's dip are inside the picture; the
    // seat's lift (all of it seated) moves the whole picture up.
    let at = top_sprite::top_left((feet.0, feet.1 - p.seat_lift), None);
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
            seated: seated.is_some(),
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
    // The sprite's own size: a character's, or the arena boss's picture.
    let (w, h) = (f64::from(sprite.width()), f64::from(sprite.height()));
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

/// The HUD panels on screen, grown by `HUD_MARGIN` on every side, in CSS
/// pixels (the canvas fills the window), and whether the chat panel is
/// open. A hidden panel is left out (`takes_room`).
fn hud_panels() -> (Vec<Rect>, bool) {
    // `.place` is the panel with the place's name, `.hud-row` the account,
    // Lessons, Backpack and Project buttons under it, `.tsts` the progress
    // notices, `.mini-btn` and `.mini-map` the minimap's button and panel.
    const PANELS: [&str; 11] = [
        ".place",
        ".hud-row",
        ".tsts",
        ".mini-btn",
        ".mini-map",
        ".gest",
        ".chat",
        ".chat-btn",
        ".toast.show",
        // The island's name as you arrive and the dock's hint (M4 Task 13:
        // names never under the HUD, as in the reference's camera rule).
        ".placebn",
        ".plate.show",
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
        // Reading a style costs a little on every frame, so only the
        // minimap's two are asked: it hides without losing its box.
        let hides = matches!(selector, ".mini-btn" | ".mini-map");
        if !takes_room(r.width(), r.height(), || !hides || is_visible(&el)) {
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

/// Whether the names keep clear of a panel `w`×`h`. `visible` is asked only
/// of a panel that has a size.
// Book ch. 13 (closures): `FnOnce` puts the question off, so a panel that is
// not there never has its style read.
fn takes_room(w: f64, h: f64, visible: impl FnOnce() -> bool) -> bool {
    w > 0.0 && h > 0.0 && visible()
}

/// Whether `el` is drawn: `visibility: hidden` keeps its box.
fn is_visible(el: &web_sys::Element) -> bool {
    let style = web_sys::window().and_then(|w| w.get_computed_style(el).ok().flatten());
    let value = style.and_then(|s| s.get_property_value("visibility").ok());
    value.is_none_or(|v| v != "hidden")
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
    /// Whether it is night, for the theme of the interface.
    pub set_night: WriteSignal<bool>,
    pub lang: Lang,
    /// A tap on another player opens their card; any other tap closes it.
    pub on_pick: Callback<Option<Picked>>,
    /// The boat opens the dock panel (M4 Task 10).
    pub on_dock: Callback<()>,
    /// A crossing landed: the server's messages it held, in order (M4
    /// Task 12).
    pub on_landed: Callback<Vec<ServerMsg>>,
    /// A master's dialogue is asked for from the map (M4 Task 13): a walk
    /// to the master ended, or Enter in front of it.
    pub on_master: Callback<MasterId>,
    /// Stopping on the arena's floor mark, or a tap on it or on the dais
    /// while standing there, starts the fight against the boss on the dais
    /// (M4 Task 14).
    pub on_mark: Callback<BossId>,
    /// A tap on a group's sign opens the group's card (M8 Task 8).
    pub on_sign: Callback<GroupId>,
}

/// The wake's foam, white near the boat to pale blue far behind, by day
/// and by night (the reference's crossing screen).
const SEA_FOAM: [&str; 3] = ["#ffffff", "#d6eef7", "#a3dcf2"];
const SEA_FOAM_NIGHT: [&str; 3] = ["#8a93a8", "#6f7f96", "#5b6f88"];

/// The sea's pictures as canvases (`topdown::sea`), each picture with the
/// offset it is drawn from.
struct SeaArt {
    night: bool,
    water: HtmlCanvasElement,
    shade: Option<HtmlCanvasElement>,
    waterline: (HtmlCanvasElement, (i32, i32)),
    boat: Vec<(HtmlCanvasElement, (i32, i32))>,
    /// The water tiles of a block, for their glints.
    glints: Vec<top::Water>,
}

impl SeaArt {
    fn new(night: bool) -> Option<SeaArt> {
        let stage = sea::stage(night);
        let with_offset = |px: &topdown::art::Pixels| Some((to_canvas(px)?, (px.ox, px.oy)));
        Some(SeaArt {
            night,
            water: to_canvas(&stage.water)?,
            shade: match &stage.shade {
                Some(shade) => Some(to_canvas(shade)?),
                None => None,
            },
            waterline: with_offset(&stage.waterline)?,
            // Book ch. 13 (iterators): `collect` into an `Option<Vec<_>>`
            // gives `None` if any canvas could not be made.
            boat: stage.boat.iter().map(with_offset).collect::<Option<_>>()?,
            glints: stage.glints,
        })
    }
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
    // touch screen `touch-action: none` (styles/base.css) keeps the browser
    // from scrolling or zooming; `prevent_default` also stops the text
    // selection and focus changes a press would start.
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
        // The press kept the focus where it was (`prevent_default`), so a
        // text field still has the keys: give them back to the map. Not on
        // `pointerdown`: on a phone the keyboard closing moves the map, and
        // the tap would land on another tile.
        leave_focus();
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
            // A panel that takes the keys (the boss battle) keeps them
            // from the world; a key-up still counts.
            let taken = down && s.keys_taken.get();
            // In front of a master, Enter talks to it instead (M4 Task 13).
            let by_master = down && s.master_near();
            match input::world_key_intent(&e.key(), &e.code(), typing, taken, by_master) {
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
                // Enter in front of a master opens its dialogue; the chat
                // panel sees the same intent and stays shut.
                KeyIntent::Talk => {
                    if !e.repeat() {
                        e.prevent_default();
                        s.talk_here();
                    }
                }
                // The chat panel and the lesson catalog (`app.rs`) take
                // these.
                KeyIntent::OpenChat
                | KeyIntent::OpenLessons
                | KeyIntent::OpenBackpack
                | KeyIntent::OpenProject
                | KeyIntent::LeaveField
                | KeyIntent::Nothing => {}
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

/// Takes the focus off whatever has it (the chat field), so that the keys
/// walk again.
pub fn leave_focus() {
    let active = web_sys::window()
        .and_then(|w| w.document())
        .and_then(|d| d.active_element())
        .and_then(|el| el.dyn_into::<HtmlElement>().ok());
    if let Some(el) = active {
        let _ = el.blur();
    }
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
    use super::*;
    use lambdaria_shared::protocol::Seat;

    #[test]
    fn names_ignore_a_panel_that_is_not_drawn() {
        assert!(takes_room(212.0, 216.0, || true));
        // The minimap under the band that names an island: a box, unseen.
        assert!(!takes_room(212.0, 216.0, || false));
        // An empty box needs no other question.
        let ask = || -> bool { panic!("its style was read") };
        assert!(!takes_room(0.0, 216.0, ask));
        assert!(!takes_room(212.0, 0.0, ask));
    }

    /// Ana drawn at world pixel `px` in `pose`, sorted by `seat_depth`.
    fn ana(px: (i32, i32), pose: TopPose, seat: Option<Seat>, seat_depth: Option<Seat>) -> Drawn {
        Drawn {
            id: PlayerId(7),
            name: Rc::from("Ana"),
            look: Look {
                hair: 0,
                hair_color: 0,
                skin: 0,
                shirt: 0,
                cap: false,
                glasses: false,
                beard: false,
            },
            pos: crate::world::Point {
                x: f64::from(px.0) / 32.0,
                y: f64::from(px.1) / 32.0,
            },
            px,
            act: Act {
                pose,
                ..Act::default()
            },
            seat,
            you: true,
            alpha: 1.0,
            hidden: false,
            seat_depth,
            seat_lift: 0,
        }
    }

    /// Sliding onto a seat, and still on its tile standing up, the player
    /// has the seated player's depth key, whatever the pose.
    #[test]
    fn seat_walk_has_the_seated_depth_key() {
        let seat = Seat {
            at: TilePos { x: 22, y: 23 },
            facing: map::Facing::Ne,
        };
        let seated = top_player(0, &ana((704, 736), TopPose::Sit, Some(seat), Some(seat)));
        // Half-way up the slide from the tile below.
        let sliding = top_player(
            0,
            &ana((704, 752), TopPose::Walk(1), Some(seat), Some(seat)),
        );
        assert_eq!(
            (sliding.key.y, sliding.key.id),
            (seated.key.y, seated.key.id)
        );
        // Stepping off, still on the seat's tile (the seat is gone).
        let leaving = top_player(0, &ana((698, 730), TopPose::Walk(0), None, Some(seat)));
        assert_eq!(
            (leaving.key.y, leaving.key.id),
            (seated.key.y, seated.key.id)
        );
        // Off the seat's tile: sorted by the feet again.
        let off = top_player(0, &ana((690, 720), TopPose::Walk(0), None, None));
        assert_eq!(off.key.y, 720 + TOP_FEET_Y);
    }

    #[test]
    fn map_parameter_names_a_built_in_map() {
        assert_eq!(parse_map("?map=study_room"), Some("study_room"));
        assert_eq!(parse_map("?hour=22&map=plaza"), Some("plaza"));
        assert_eq!(parse_map("?map=island_jvm"), Some("island_jvm"));
        assert_eq!(parse_map("?map=arena_jvm&hour=22"), Some("arena_jvm"));
        assert_eq!(parse_map("?map=castle"), None);
        assert_eq!(parse_map(""), None);
    }
}
