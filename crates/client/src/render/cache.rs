//! The browser side of the tiles and sprites: each `TileKey` and each
//! `SpriteKey` is drawn once into its own small offscreen canvas, and the
//! whole map is put together once from the tiles. A frame then costs one
//! `drawImage` for the map, however many tiles are on screen, and one per
//! character.

use std::collections::HashMap;

use lambdaria_shared::map::{Map, TilePos};
use wasm_bindgen::JsCast;
use web_sys::{CanvasRenderingContext2d, HtmlCanvasElement};

use super::color::Rgba;
use super::paint::Paint;
use super::palette::{CharacterPalette, Palette};
use super::sprite::{self, SpriteKey};
use super::tiles::{self, TILE_PX, TileKey};

// Book ch. 10 (implementing a trait on a foreign type): `Paint` is ours, so
// we may implement it for the browser's 2D context even though that type
// comes from `web-sys`.
impl Paint for CanvasRenderingContext2d {
    fn fill_rect(&mut self, x: i32, y: i32, w: i32, h: i32, color: Rgba) {
        self.set_fill_style_str(&color.css());
        // Book ch. 20 (fully qualified syntax): the type has its own
        // `fill_rect` (from web-sys) with the same name as this trait method.
        // Naming the type picks its own method, which takes `f64`s.
        CanvasRenderingContext2d::fill_rect(self, x.into(), y.into(), w.into(), h.into());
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
            std::collections::hash_map::Entry::Occupied(e) => Some(e.into_mut()),
            std::collections::hash_map::Entry::Vacant(slot) => {
                let side = TILE_PX as u32;
                let (canvas, mut ctx) = offscreen(side, side)?;
                tiles::draw(&mut ctx, &key, &self.palette);
                Some(slot.insert(canvas))
            }
        }
    }
}

/// One 32 × 32 canvas per character look × facing × frame, drawn the first
/// time it is asked for.
pub struct SpriteCache {
    palette: CharacterPalette,
    sprites: HashMap<SpriteKey, HtmlCanvasElement>,
}

impl SpriteCache {
    pub fn new(palette: CharacterPalette) -> SpriteCache {
        SpriteCache {
            palette,
            sprites: HashMap::new(),
        }
    }

    pub fn palette(&self) -> &CharacterPalette {
        &self.palette
    }

    /// The canvas for `key`, drawing it on the first request.
    pub fn get(&mut self, key: SpriteKey) -> Option<&HtmlCanvasElement> {
        match self.sprites.entry(key) {
            std::collections::hash_map::Entry::Occupied(e) => Some(e.into_mut()),
            std::collections::hash_map::Entry::Vacant(slot) => {
                let side = TILE_PX as u32;
                let (canvas, mut ctx) = offscreen(side, side)?;
                sprite::draw(&mut ctx, &key, &self.palette);
                Some(slot.insert(canvas))
            }
        }
    }
}

/// The whole map in one canvas, at one canvas pixel per art pixel, built
/// from the cache. Built once; the map does not change while playing.
pub fn draw_map(map: &Map, cache: &mut TileCache) -> Option<HtmlCanvasElement> {
    let w = u32::from(map.width()) * TILE_PX as u32;
    let h = u32::from(map.height()) * TILE_PX as u32;
    let (canvas, ctx) = offscreen(w, h)?;
    for y in 0..map.height() {
        for x in 0..map.width() {
            let pos = TilePos { x, y };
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
    Some(canvas)
}
