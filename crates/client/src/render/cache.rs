//! The browser side of the tiles and sprites: each `TileKey` and each
//! `SpriteKey` is drawn once into its own small offscreen canvas, and the
//! whole map is put together once from the tiles. A frame then costs one
//! `drawImage` for the map, however many tiles are on screen, and one per
//! character. The glows and cloud shadows of the layer of life are drawn
//! once too (`LifeSprites`).

use std::collections::HashMap;
use std::collections::hash_map::Entry;
use std::hash::Hash;

use lambdaria_shared::map::{Map, TilePos};
use wasm_bindgen::JsCast;
use web_sys::{CanvasRenderingContext2d, HtmlCanvasElement};

use super::color::Rgba;
use super::life;
use super::paint::Paint;
use super::palette::{CharacterPalette, Palette};
use super::sprite::{self, SpriteKey};
use super::tiles::{self, TILE_PX, TileKey};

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

/// One small canvas per tile look, drawn the first time it is asked for.
pub struct TileCache {
    palette: Palette,
    // Book ch. 8 (HashMap): `TileKey` derives `Hash` and `Eq`, which is all
    // a key needs.
    tiles: HashMap<TileKey, HtmlCanvasElement>,
}

impl TileCache {
    pub fn new(palette: Palette) -> TileCache {
        TileCache {
            palette,
            tiles: HashMap::new(),
        }
    }

    /// The canvas for `key`, drawing it on the first request.
    pub fn get(&mut self, key: TileKey) -> Option<&HtmlCanvasElement> {
        // Book ch. 8 (the entry API): one lookup either finds the canvas or
        // gives a slot to put a new one in.
        match self.tiles.entry(key) {
            Entry::Occupied(e) => Some(e.into_mut()),
            Entry::Vacant(slot) => {
                let side = TILE_PX as u32;
                let (canvas, mut ctx) = offscreen(side, side)?;
                tiles::draw(&mut ctx, &key, &self.palette);
                Some(slot.insert(canvas))
            }
        }
    }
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
/// with its own look) walking in every direction uses 50 × 8 facings × 4
/// frames = 1600, so a cap of 2048 is never hit in normal play; each sprite
/// is a 32 × 32 canvas, about 4 KB, so the cache stays under 8 MB.
pub const SPRITE_CAP: usize = 2048;

/// One 32 × 32 canvas per character look × facing × frame, drawn the first
/// time it is asked for, at most `SPRITE_CAP` at once.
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
            let side = TILE_PX as u32;
            let (canvas, mut ctx) = offscreen(side, side)?;
            sprite::draw(&mut ctx, &key, palette);
            Some(canvas)
        })
    }
}

/// The whole map in one canvas, at one canvas pixel per art pixel, built
/// from the cache, with the chimneys, barrels and pots over it. Built once;
/// the map does not change while playing.
pub fn draw_map(map: &Map, cache: &mut TileCache) -> Option<HtmlCanvasElement> {
    let w = u32::from(map.width()) * TILE_PX as u32;
    let h = u32::from(map.height()) * TILE_PX as u32;
    let (canvas, mut ctx) = offscreen(w, h)?;
    for y in 0..map.height() {
        for x in 0..map.width() {
            let pos = TilePos { x, y };
            // Book ch. 6 (`let ... else`): bind the value inside the
            // `Option`, or run the `else` block, which must leave the loop
            // turn (`continue`) or the function.
            let Some(key) = tiles::key_at(map, pos) else {
                continue;
            };
            let Some(tile) = cache.get(key) else {
                continue;
            };
            let _ = ctx.draw_image_with_html_canvas_element(
                tile,
                f64::from(i32::from(x) * TILE_PX),
                f64::from(i32::from(y) * TILE_PX),
            );
        }
    }
    tiles::draw_extras(&mut ctx, map, &cache.palette);
    Some(canvas)
}

/// The few pictures the layer of life blits every frame, each drawn once:
/// the night glows and the cloud shadow.
pub struct LifeSprites {
    pub lamp_halo: HtmlCanvasElement,
    pub window_halo: HtmlCanvasElement,
    pub window_panes: HtmlCanvasElement,
    pub cloud: HtmlCanvasElement,
}

impl LifeSprites {
    pub fn new(pal: &Palette) -> Option<LifeSprites> {
        // Book ch. 13 (closures): `sprite` takes the drawing as a closure,
        // so the four sprites share the offscreen-canvas code.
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
            window_halo: sprite(window, window, &|c| life::draw_window_halo(c, pal))?,
            window_panes: sprite(TILE_PX, TILE_PX, &|c| life::draw_window_panes(c, pal))?,
            cloud: sprite(life::CLOUD_SIZE.0, life::CLOUD_SIZE.1, &|c| {
                life::draw_cloud(c, pal)
            })?,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every sprite a full plaza can show fits under the cap at once.
    #[test]
    fn sprite_cap_holds_a_full_plaza() {
        // 50 guests a room (the server's capacity), 8 facings.
        let full = 50 * 8 * usize::from(sprite::WALK_FRAMES);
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
}
