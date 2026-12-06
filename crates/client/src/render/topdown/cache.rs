//! The browser side of the top-down drawing: the pictures of a `Stage`
//! (`scene.rs`) handed to the browser once, as offscreen canvases.
//!
//! - **The floor** of a scene is one canvas, made when the scene starts and
//!   again when night falls or ends (`Freshness`, shared with the
//!   isometric cache).
//! - **Each standing look** is one canvas, shared by every object with that
//!   look (the plaza's 132 trees share two).
//! - **By night**, the night's own picture, to darken the characters.
//! - **Each character picture** (look × facing × frame, `sprite.rs`) is
//!   one canvas, made the first time it is asked for (`Sprites`).
//!
//! A frame only blits these canvases.

use std::rc::Rc;

use wasm_bindgen::Clamped;
use web_sys::{CanvasRenderingContext2d, HtmlCanvasElement, ImageData};

use super::art::Pixels;
use super::floors;
use super::minimap::TopMinimap;
use super::scene::{self, Stage};
use super::sprite::{self, SpriteKey};
use crate::render::cache::{Capped, Freshness, SPRITE_CAP, offscreen};
use crate::render::iso::Rect;
use crate::render::order::DepthKey;
use crate::render::palette::CHARACTERS;
use lambdaria_shared::map::Map;

/// A pixel buffer as a canvas of the same size.
pub fn to_canvas(px: &Pixels) -> Option<HtmlCanvasElement> {
    let (canvas, ctx) = offscreen(px.w.max(1) as u32, px.h.max(1) as u32)?;
    if px.w > 0 && px.h > 0 {
        // `Clamped` tells the browser the bytes are 0–255 colour channels.
        let image = ImageData::new_with_u8_clamped_array_and_sh(
            Clamped(px.data()),
            px.w as u32,
            px.h as u32,
        )
        .ok()?;
        ctx.put_image_data(&image, 0.0, 0.0).ok()?;
    }
    Some(canvas)
}

/// A standing object, ready to blit.
pub struct Piece {
    // Book ch. 15 (`Rc`): every object with the same look holds the same
    // canvas. `Rc` counts the owners and frees the canvas when the last
    // one goes, when the scene's art is replaced.
    pub picture: Rc<HtmlCanvasElement>,
    pub bounds: Rect,
    pub key: DepthKey,
}

/// A scene's static art as canvases.
pub struct TopDownArt {
    pub floor: HtmlCanvasElement,
    /// The world pixel of the floor canvas's top-left corner.
    pub floor_at: (i32, i32),
    /// By night, the night's picture, placed like the floor.
    pub shade: Option<HtmlCanvasElement>,
    pub pieces: Vec<Piece>,
    /// How many canvases were made, for the debug log.
    pub pictures: usize,
}

impl TopDownArt {
    /// Lays out `map` and hands its pictures to the browser.
    pub fn new(map: &Map, interior: bool, night: bool) -> Option<TopDownArt> {
        let Stage {
            floor,
            shade,
            pictures,
            placed,
        } = scene::stage(map, interior, night);
        let frame = floors::frame(map, interior);
        // Book ch. 13 (iterators): `collect` into an `Option<Vec<_>>` stops
        // at the first canvas that could not be made.
        let canvases: Vec<Rc<HtmlCanvasElement>> = pictures
            .iter()
            .map(|p| to_canvas(p).map(Rc::new))
            .collect::<Option<_>>()?;
        let pieces = placed
            .into_iter()
            .map(|p| Piece {
                picture: Rc::clone(&canvases[p.picture]),
                bounds: p.bounds,
                key: p.key,
            })
            .collect();
        Some(TopDownArt {
            floor: to_canvas(&floor)?,
            floor_at: (frame.x, frame.y),
            shade: match &shade {
                Some(s) => Some(to_canvas(s)?),
                None => None,
            },
            pieces,
            pictures: canvases.len(),
        })
    }
}

/// Everything the top-down view keeps between frames.
#[derive(Default)]
pub struct TopDownState {
    pub art: Option<TopDownArt>,
    pub fresh: Freshness,
    /// A sprite-sized canvas to darken a character at night.
    pub scratch: Option<(HtmlCanvasElement, CanvasRenderingContext2d)>,
    /// The minimap's still picture, for one map and panel size.
    pub mini: Option<MiniArt>,
    /// The character pictures drawn so far.
    pub sprites: Sprites,
}

/// One canvas per character look × facing × frame × open or shut eyes,
/// drawn the first time it is asked for, at most `SPRITE_CAP` at once.
pub struct Sprites {
    // Book ch. 8 (collections): a `HashMap` (inside `Capped`) from each
    // `SpriteKey` to its canvas: a picture is drawn once, then found by
    // one lookup every frame.
    pictures: Capped<SpriteKey, HtmlCanvasElement>,
}

impl Default for Sprites {
    fn default() -> Sprites {
        Sprites {
            pictures: Capped::new(SPRITE_CAP),
        }
    }
}

impl Sprites {
    /// The canvas for `key`, drawing it on the first request.
    pub fn get(&mut self, key: SpriteKey) -> Option<&HtmlCanvasElement> {
        self.pictures
            .get_or_make(key, || to_canvas(&sprite::draw(&key, &CHARACTERS)))
    }
}

/// The top-down minimap's still picture.
pub struct MiniArt {
    pub key: (&'static str, bool),
    pub layout: TopMinimap,
    pub canvas: HtmlCanvasElement,
}

impl TopDownState {
    /// Makes the art again if the scene or the night changed since it was
    /// made; returns how many pictures it made, or `None` if nothing was
    /// to do.
    pub fn refresh(
        &mut self,
        id: &'static str,
        map: &Map,
        interior: bool,
        night: bool,
    ) -> Option<usize> {
        if !self.fresh.stale(id, night) {
            return None;
        }
        self.art = TopDownArt::new(map, interior, night);
        let pictures = self.art.as_ref().map_or(0, |a| a.pictures);
        self.fresh.drawn(id, night, pictures);
        Some(pictures)
    }
}
