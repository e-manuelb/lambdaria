//! The browser side of the drawing: everything that does not change while
//! you play is drawn once into an offscreen canvas, and a frame only blits
//! those canvases (spec 12.4).
//!
//! - **The floor** of a scene (every tile, the slab, the porches, the room
//!   walls and what hangs on them) is one canvas, drawn when the scene
//!   starts and again when night falls or ends (the windows light up).
//! - **Each static object** is drawn once per look: the 132 trees of the
//!   plaza share two pictures, the 30 fence pieces three. Objects that can
//!   be in front of a character are blitted one by one, in depth order.
//! - **Animated objects** (the fountain) and chimney smoke are drawn every
//!   frame, and only when on screen; a tree's picture is blitted in two
//!   slices so its canopy can sway (`Placed::sway`).
//! - **Character sprites** and the glows of the layer of life, one small
//!   canvas each.
//!
//! `Freshness` decides when the floor and the objects are drawn again, and
//! counts how often; a debug build logs each rebuild to the console.

use std::collections::HashMap;
use std::collections::hash_map::Entry;
use std::hash::Hash;

use lambdaria_shared::map::{Map, Object};
use wasm_bindgen::JsCast;
use web_sys::{CanvasRenderingContext2d, HtmlCanvasElement};

use super::color::Rgba;
use super::depth::{Drawable, Footprint};
use super::iso::{self, Origin, Rect};
use super::life;
use super::paint::Paint;
use super::palette::{CharacterPalette, Palette};
use super::props::{self, Glow, Layer, Look};
use super::solid::{self, Pen};
use super::sprite::{self, SpriteKey};
use super::tiles;

// Book ch. 10 (implementing a trait on a foreign type): `Paint` is ours, so
// we may implement it for the browser's 2D context even though that type
// comes from `web-sys`.
impl Paint for CanvasRenderingContext2d {
    fn fill_rect(&mut self, x: i32, y: i32, w: i32, h: i32, color: Rgba) {
        self.set_fill_style_str(color.css_hex().as_str());
        // Book ch. 20 (fully qualified syntax): the type has its own
        // `fill_rect` (from web-sys) with the same name as this trait method.
        // Naming the type picks its own method, which takes `f64`s.
        CanvasRenderingContext2d::fill_rect(self, x.into(), y.into(), w.into(), h.into());
    }

    fn set_alpha(&mut self, alpha: f64) {
        self.set_global_alpha(alpha);
    }
}

/// A `Paint` for drawing every frame: it only sets the fill colour when it
/// changes, so a run of rectangles in one colour sets it once. The colour
/// string is built on the stack (`Rgba::css_hex`), so a frame allocates
/// nothing for colours.
pub struct FramePaint<'a> {
    ctx: &'a CanvasRenderingContext2d,
    last: Option<Rgba>,
}

impl<'a> FramePaint<'a> {
    pub fn new(ctx: &'a CanvasRenderingContext2d) -> FramePaint<'a> {
        FramePaint { ctx, last: None }
    }
}

impl Paint for FramePaint<'_> {
    fn fill_rect(&mut self, x: i32, y: i32, w: i32, h: i32, color: Rgba) {
        if self.last != Some(color) {
            self.ctx.set_fill_style_str(color.css_hex().as_str());
            self.last = Some(color);
        }
        self.ctx.fill_rect(x.into(), y.into(), w.into(), h.into());
    }

    fn set_alpha(&mut self, alpha: f64) {
        self.ctx.set_global_alpha(alpha);
    }
}

/// A new offscreen canvas (not in the page) and its 2D context.
pub fn offscreen(width: u32, height: u32) -> Option<(HtmlCanvasElement, CanvasRenderingContext2d)> {
    let canvas: HtmlCanvasElement = web_sys::window()?
        .document()?
        .create_element("canvas")
        .ok()?
        .dyn_into()
        .ok()?;
    canvas.set_width(width);
    canvas.set_height(height);
    let ctx = context(&canvas)?;
    Some((canvas, ctx))
}

/// The 2D context of a canvas.
pub fn context(canvas: &HtmlCanvasElement) -> Option<CanvasRenderingContext2d> {
    // `get_context` returns a generic JS object; `dyn_into` checks at run
    // time that it really is a 2D context.
    canvas
        .get_context("2d")
        .ok()
        .flatten()?
        .dyn_into::<CanvasRenderingContext2d>()
        .ok()
}

/// When the floor and the object pictures were last drawn, and how many
/// times. Pure, so its rule is tested on the host: once per scene, and
/// again only when night changes.
#[derive(Debug, Default)]
pub struct Freshness {
    built: Option<(&'static str, bool)>,
    /// How many times a floor was drawn, and how many object pictures.
    pub floors: u32,
    pub pictures: u32,
}

impl Freshness {
    /// Whether the art for map `id` at `night` must be drawn (again).
    pub fn stale(&self, id: &'static str, night: bool) -> bool {
        self.built != Some((id, night))
    }

    /// Notes that the art for `id` at `night` was drawn, with `pictures`
    /// object pictures.
    pub fn drawn(&mut self, id: &'static str, night: bool, pictures: usize) {
        self.built = Some((id, night));
        self.floors += 1;
        self.pictures += u32::try_from(pictures).unwrap_or(u32::MAX);
    }

    /// Forgets what was drawn (the art was let go), so the next `stale`
    /// asks for it again.
    pub fn forget(&mut self) {
        self.built = None;
    }
}

/// Which objects share a picture: one entry per distinct look (the index
/// of the first object with it), and for each object the index of its
/// picture, or `None` for flat and animated objects, which have none.
pub fn group_looks(map: &Map) -> (Vec<usize>, Vec<Option<usize>>) {
    let mut firsts = Vec::new();
    let mut seen: HashMap<Look, usize> = HashMap::new();
    let pictures = map
        .objects()
        .iter()
        .enumerate()
        .map(|(i, o)| {
            if props::layer(o.kind) != Layer::Static {
                return None;
            }
            // Book ch. 8 (the entry API): one lookup finds the look's
            // picture or makes room for a new one.
            let n = firsts.len();
            let id = *seen.entry(Look::of(map, o)).or_insert(n);
            if id == n {
                firsts.push(i);
            }
            Some(id)
        })
        .collect();
    (firsts, pictures)
}

/// An object standing on the map, ready to be ordered and drawn.
pub struct Placed {
    /// Its index in `Map::objects`.
    pub object: usize,
    /// The world pixel of its footprint's top corner.
    pub at: (i32, i32),
    /// Its picture in `SceneArt::pictures`, or `None` if it is drawn every
    /// frame.
    pub picture: Option<usize>,
    /// Whether it adds chimney smoke every frame.
    pub effects: bool,
    /// For a tree, the row of its picture where the swaying canopy
    /// is cut from the still trunk.
    pub sway: Option<i32>,
    /// Its lit windows, as indexes into `SceneArt::glows`: their halos are
    /// drawn right after it, so whatever stands in front covers them.
    pub windows: std::ops::Range<usize>,
    footprint: Footprint,
    bounds: Rect,
    tie: i32,
}

// Book ch. 10 (traits): implementing `Drawable` lets the depth sort order
// objects and characters together.
impl Drawable for Placed {
    fn footprint(&self) -> Footprint {
        self.footprint
    }

    fn tie_key(&self) -> i32 {
        self.tie
    }

    fn bounds(&self) -> Rect {
        self.bounds
    }
}

/// A light at night, in world pixels.
#[derive(Debug, Clone, Copy)]
pub struct WorldGlow {
    /// The wall of a lit window; `None` for a lamp.
    pub window: Option<solid::Wall>,
    pub at: (i32, i32),
}

/// The drawn scene: the floor, one picture per object look, and where
/// everything stands.
pub struct SceneArt {
    pub floor: HtmlCanvasElement,
    /// The world pixel of the floor canvas's top-left corner.
    pub floor_at: (i32, i32),
    /// Each picture and its top-left corner relative to its object's top
    /// corner.
    pictures: Vec<(HtmlCanvasElement, (i32, i32))>,
    pub placed: Vec<Placed>,
    pub glows: Vec<WorldGlow>,
}

impl SceneArt {
    /// Draws the floor and every object picture of `map`. `room` gives the
    /// indoor floor and walls; `night` lights the windows.
    pub fn draw(
        map: &Map,
        room: bool,
        origin: Origin,
        night: bool,
        pal: &Palette,
    ) -> Option<SceneArt> {
        let size = (map.width(), map.height());
        let b = iso::map_bounds(origin, size);
        let top = if room {
            props::room_wall_height() + 24
        } else {
            0
        };
        let side = 12;
        let floor_at = (b.x - side, b.y - top);
        let (fw, fh) = (b.w + 2 * side, b.h + top + tiles::slab_depth(room) + 4);
        let (floor, ctx) = offscreen(fw as u32, fh as u32)?;
        {
            let mut out = FramePaint::new(&ctx);
            let mut pen = Pen::new(&mut out, (origin.x - floor_at.0, origin.y - floor_at.1));
            tiles::draw_ground(&mut pen, map, room, pal);
            if room {
                props::room_walls(&mut pen, (f64::from(size.0), f64::from(size.1)), pal);
            }
            for o in map.objects() {
                let mut at = pen.at(f64::from(o.origin.x), f64::from(o.origin.y));
                props::draw_flat(&mut at, o, night, pal);
            }
        }

        let (firsts, _) = group_looks(map);
        let objects = map.objects();
        // Book ch. 13 (closures and iterators): `map` draws each look's
        // picture; `collect` into `Option<Vec<_>>` gives `None` if any
        // canvas could not be made.
        let pictures = firsts
            .iter()
            .map(|&i| picture(map, &objects[i], night, pal))
            .collect::<Option<Vec<_>>>()?;
        let (placed, glows) = layout(map, origin);
        Some(SceneArt {
            floor,
            floor_at,
            pictures,
            placed,
            glows,
        })
    }

    /// How many object pictures the scene holds.
    pub fn pictures(&self) -> usize {
        self.pictures.len()
    }

    /// The picture of a placed object and where its top-left corner goes
    /// in the world.
    pub fn picture(&self, p: &Placed) -> Option<(&HtmlCanvasElement, (i32, i32))> {
        let (canvas, (dx, dy)) = self.pictures.get(p.picture?)?;
        Some((canvas, (p.at.0 + dx, p.at.1 + dy)))
    }
}

/// Where every object of `map` stands and what it needs each frame, and
/// where its night lights are. Pure: no canvas, so the tests can check
/// what a frame culls.
pub fn layout(map: &Map, origin: Origin) -> (Vec<Placed>, Vec<WorldGlow>) {
    let (_, picture_of) = group_looks(map);
    let mut placed = Vec::new();
    let mut glows = Vec::new();
    for (i, o) in map.objects().iter().enumerate() {
        let at = iso::tile_to_screen(origin, (i32::from(o.origin.x), i32::from(o.origin.y)));
        let first = glows.len();
        for g in props::glows(o) {
            let (window, (gx, gy)) = match g {
                Glow::Lamp(p) => (None, p),
                Glow::Window(p, wall) => (Some(wall), p),
            };
            glows.push(WorldGlow {
                window,
                at: (at.0 + gx.round() as i32, at.1 + gy.round() as i32),
            });
        }
        if props::layer(o.kind) == Layer::Flat {
            continue;
        }
        let r = props::bounds(o);
        let (p, (w, d)) = props::depth_box(o);
        let (x0, y0) = (i32::from(p.x), i32::from(p.y));
        let bottom = iso::tile_to_screen(origin, (x0 + i32::from(w), y0 + i32::from(d))).1;
        let effects = props::has_effects(o);
        // Smoke rises above the picture: its column counts for culling.
        let smoke = if effects {
            solid::SMOKE_RISE as i32 + 16
        } else {
            0
        };
        placed.push(Placed {
            object: i,
            at,
            picture: picture_of[i],
            effects,
            sway: props::sway_split(o).map(|row| row - r.y),
            windows: first..glows.len(),
            footprint: Footprint {
                x0,
                y0,
                x1: x0 + i32::from(w),
                y1: y0 + i32::from(d),
            },
            bounds: Rect {
                x: at.0 + r.x,
                y: at.1 + r.y - smoke,
                w: r.w,
                h: r.h + smoke,
            },
            tie: bottom,
        });
    }
    (placed, glows)
}

/// One object's picture, cropped to `props::bounds`.
fn picture(
    map: &Map,
    o: &Object,
    night: bool,
    pal: &Palette,
) -> Option<(HtmlCanvasElement, (i32, i32))> {
    let r = props::bounds(o);
    let (canvas, ctx) = offscreen(r.w as u32, r.h as u32)?;
    let mut out = FramePaint::new(&ctx);
    let mut pen = Pen::new(&mut out, (-r.x, -r.y));
    props::draw_standing(&mut pen, o, props::fence_links(map, o), night, 0.0, pal);
    Some((canvas, (r.x, r.y)))
}

/// A map that never holds more than `cap` values. When a new value would
/// go past the cap, it forgets everything and starts again: the simplest
/// rule that keeps the memory bounded. Values it forgot are made again the
/// next time they are asked for.
pub struct Capped<K, V> {
    cap: usize,
    map: HashMap<K, V>,
}

// Book ch. 10 (trait bounds): any key that can be hashed and compared works,
// with any value.
impl<K: Hash + Eq, V> Capped<K, V> {
    pub fn new(cap: usize) -> Capped<K, V> {
        Capped {
            cap,
            map: HashMap::new(),
        }
    }

    /// How many values it holds. Only the tests ask.
    #[cfg(test)]
    pub fn len(&self) -> usize {
        self.map.len()
    }

    /// The value for `key`, made by `make` if it is not there yet; `None`
    /// if `make` fails.
    // Book ch. 13 (closures): `FnOnce` is the closure trait for code that
    // runs at most once, here only when the value is missing.
    pub fn get_or_make(&mut self, key: K, make: impl FnOnce() -> Option<V>) -> Option<&V> {
        // Book ch. 8 (HashMap): `clear` drops every entry, so the map is
        // back to zero before it could pass the cap.
        if self.map.len() >= self.cap && !self.map.contains_key(&key) {
            self.map.clear();
        }
        match self.map.entry(key) {
            Entry::Occupied(e) => Some(e.into_mut()),
            Entry::Vacant(slot) => Some(slot.insert(make()?)),
        }
    }
}

/// The most character sprites kept at once. A full plaza (50 guests, each
/// with its own look) walking and standing in every facing, blinks
/// included, uses about 50 × 30 = 1500 (see the test below), so a cap of
/// 2048 is rarely hit; each sprite is a 40 × 66 canvas, about 10 KB, so the
/// cache stays under 22 MB. When full it is emptied and refilled on demand.
pub const SPRITE_CAP: usize = 2048;

/// One canvas per character look × facing × pose (walk frame, seated, a
/// raised arm) × open or shut eyes, drawn the first time it is asked for,
/// at most `SPRITE_CAP` at once.
pub struct SpriteCache {
    palette: CharacterPalette,
    sprites: Capped<SpriteKey, HtmlCanvasElement>,
}

impl SpriteCache {
    pub fn new(palette: CharacterPalette) -> SpriteCache {
        SpriteCache {
            palette,
            sprites: Capped::new(SPRITE_CAP),
        }
    }

    pub fn palette(&self) -> &CharacterPalette {
        &self.palette
    }

    /// The canvas for `key`, drawing it on the first request.
    pub fn get(&mut self, key: SpriteKey) -> Option<&HtmlCanvasElement> {
        let palette = &self.palette;
        self.sprites.get_or_make(key, || {
            let (w, h) = (sprite::SPRITE_W as u32, sprite::SPRITE_H as u32);
            let (canvas, mut ctx) = offscreen(w, h)?;
            sprite::draw(&mut ctx, &key, palette);
            Some(canvas)
        })
    }
}

/// The few pictures the layer of life blits every frame, each drawn once:
/// the night glows and the cloud shadow.
pub struct LifeSprites {
    pub lamp_halo: HtmlCanvasElement,
    /// A window's halo, one per wall: each is cut along its wall's slope.
    pub window_halo_front: HtmlCanvasElement,
    pub window_halo_side: HtmlCanvasElement,
    pub cloud: HtmlCanvasElement,
}

impl LifeSprites {
    pub fn new(pal: &Palette) -> Option<LifeSprites> {
        // Book ch. 13 (closures): `sprite` takes the drawing as a closure,
        // so the three sprites share the offscreen-canvas code.
        // Book ch. 18 (trait objects): each drawing closure has its own
        // type, so `sprite` takes `&dyn Fn(..)`, a trait object: any closure
        // with that signature, called through a pointer at run time. (A
        // closure cannot be generic, so it can't take `impl Fn` here.)
        let sprite = |w: i32, h: i32, draw: &dyn Fn(&mut CanvasRenderingContext2d)| {
            let (canvas, mut ctx) = offscreen(w as u32, h as u32)?;
            draw(&mut ctx);
            Some(canvas)
        };
        let lamp = 2 * life::LAMP_HALO_R;
        let window = 2 * life::WINDOW_HALO_R;
        Some(LifeSprites {
            lamp_halo: sprite(lamp, lamp, &|c| life::draw_lamp_halo(c, pal))?,
            window_halo_front: sprite(window, window, &|c| {
                life::draw_window_halo(c, solid::Wall::Front, pal)
            })?,
            window_halo_side: sprite(window, window, &|c| {
                life::draw_window_halo(c, solid::Wall::Side, pal)
            })?,
            cloud: sprite(life::CLOUD_SIZE.0, life::CLOUD_SIZE.1, &|c| {
                life::draw_cloud(c, pal)
            })?,
        })
    }

    /// The halo sprite for a window on `wall`.
    pub fn window_halo(&self, wall: solid::Wall) -> &HtmlCanvasElement {
        match wall {
            solid::Wall::Front => &self.window_halo_front,
            solid::Wall::Side => &self.window_halo_side,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every sprite a full plaza shows while walking around fits under the
    /// cap at once.
    #[test]
    fn sprite_cap_holds_a_full_plaza() {
        // 50 guests a room (the server's capacity), 4 facings, each walk
        // frame and standing, with eyes open; the two front facings also
        // with eyes shut (the back has no eyes to shut).
        let frames = usize::from(sprite::WALK_FRAMES) + 1;
        let full = 50 * (4 * frames + 2 * frames);
        assert!(full <= SPRITE_CAP, "{full} sprites");
    }

    #[test]
    fn capped_map_never_grows_past_its_cap() {
        let mut cache: Capped<u32, u32> = Capped::new(3);
        let mut made = 0;
        for key in (0..10).chain(0..10) {
            let value = cache.get_or_make(key, || {
                made += 1;
                Some(key * 10)
            });
            assert_eq!(value, Some(&(key * 10)));
            assert!(cache.len() <= 3, "{} entries", cache.len());
        }
        assert_eq!(made, 20, "forgotten values are made again");
        // A value already there is not made again, even when full.
        assert_eq!(cache.get_or_make(9, || None), Some(&90));
        // A failed make adds nothing.
        assert_eq!(cache.get_or_make(42, || None), None);
        assert!(cache.len() <= 3);
    }

    #[test]
    fn floor_is_drawn_once_per_scene_and_night() {
        let mut f = Freshness::default();
        let frame = |f: &mut Freshness, id: &'static str, night: bool| {
            if f.stale(id, night) {
                f.drawn(id, night, 10);
            }
        };
        // A minute of frames by day: drawn once.
        for _ in 0..3600 {
            frame(&mut f, "plaza", false);
        }
        assert_eq!((f.floors, f.pictures), (1, 10));
        // Night falls: drawn again, once.
        for _ in 0..600 {
            frame(&mut f, "plaza", true);
        }
        assert_eq!(f.floors, 2);
        // Into the study room, still at night: once more.
        for _ in 0..600 {
            frame(&mut f, "study_room", true);
        }
        assert_eq!((f.floors, f.pictures), (3, 30));
    }

    #[test]
    fn objects_share_pictures_by_look() {
        let map = lambdaria_shared::map::plaza();
        let (firsts, picture_of) = group_looks(map);
        let standing = picture_of.iter().filter(|p| p.is_some()).count();
        // 194 objects on the plaza; the fountain is animated.
        assert_eq!(picture_of.len(), map.objects().len());
        assert_eq!(standing, map.objects().len() - 1);
        // Two trees, one lamp, four benches, three fence pieces, the
        // buildings...: about twenty pictures for two hundred objects.
        assert!(firsts.len() <= 30, "{} pictures", firsts.len());
        // Every object with a picture points at one with the same look.
        for (i, p) in picture_of.iter().enumerate() {
            if let Some(p) = p {
                let o = &map.objects()[i];
                let first = &map.objects()[firsts[*p]];
                assert_eq!(Look::of(map, o), Look::of(map, first));
            }
        }
    }
}
