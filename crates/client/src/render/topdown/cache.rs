//! The browser side of the top-down drawing: the pictures of a `Stage`
//! (`scene.rs`) handed to the browser once, as offscreen canvases.
//!
//! - **The floor** of a scene is one canvas, made when the scene starts
//!   (`Freshness`, from `render/cache.rs`).
//! - **Each standing look** is one canvas per frame of its animation,
//!   shared by every object with that look (the plaza's 132 trees share
//!   two looks, in three sway frames each).
//! - **By night**, the same again with the night drawn in, and the night's
//!   own picture, to darken the characters. During the hour-long fade at
//!   dusk and dawn both the day and the night art are kept, and the night
//!   is laid over the day (`life::top::Fade`); otherwise only the one in
//!   use is.
//! - **Each character picture** (look × facing × frame, `sprite.rs`) is
//!   one canvas, made the first time it is asked for (`Sprites`).
//!
//! A frame only blits these canvases.

use std::rc::Rc;

use wasm_bindgen::Clamped;
use web_sys::{CanvasRenderingContext2d, HtmlCanvasElement, ImageData};

use super::art::Pixels;
use super::floors;
use super::minimap::{StillKey, still};
use super::palette::Tint;
use super::scene::{self, Anim, Stage};
use super::sprite::{self, SpriteKey};
use crate::render::cache::{Capped, Freshness, SPRITE_CAP, offscreen};
use crate::render::life::top::{Fade, TopLife};
use crate::render::order::DepthKey;
use crate::render::palette::{CHARACTERS, Palette};
use crate::render::rect::Rect;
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

/// One picture of a standing object, ready to blit at `at` (world pixels).
pub struct PieceFrame {
    // Book ch. 15 (`Rc`): every object with the same look holds the same
    // canvas. `Rc` counts the owners and frees the canvas when the last
    // one goes, when the scene's art is replaced.
    pub picture: Rc<HtmlCanvasElement>,
    pub at: (i32, i32),
}

/// A standing object, ready to blit: its pictures, one per frame of its
/// animation (`anim` picks one each frame).
pub struct Piece {
    pub frames: Vec<PieceFrame>,
    pub anim: Anim,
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
    /// Where each chimney's smoke rises from, in world pixels.
    pub smoke: Vec<(i32, i32)>,
    /// How many canvases were made, for the debug log.
    pub pictures: usize,
}

impl TopDownArt {
    /// Lays out `map` (in `biome`'s colours, on a generic island) and hands
    /// its pictures to the browser.
    pub fn new(map: &Map, interior: bool, night: bool, biome: Option<Tint>) -> Option<TopDownArt> {
        let Stage {
            floor,
            shade,
            pictures,
            placed,
            smoke,
        } = scene::stage(map, interior, night, biome);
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
                frames: p
                    .frames
                    .iter()
                    .map(|f| PieceFrame {
                        picture: Rc::clone(&canvases[f.picture]),
                        at: f.at,
                    })
                    .collect(),
                anim: p.anim,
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
            smoke,
            pictures: canvases.len(),
        })
    }
}

/// Everything the top-down view keeps between frames.
#[derive(Default)]
pub struct TopDownState {
    /// The day art, while any day shows (`Fade::day_alpha`).
    pub day: Option<TopDownArt>,
    /// The night art, while any night shows (`Fade::night_alpha`).
    pub night: Option<TopDownArt>,
    pub fresh: Freshness,
    pub fresh_night: Freshness,
    /// The biome tint the art was drawn in: two islands on the generic map
    /// share its id but not its colours (M4 Task 17).
    pub biome: Option<Tint>,
    /// The butterflies, fireflies and water glints of the scene shown,
    /// and its map id.
    pub life: Option<(&'static str, TopLife)>,
    /// A sprite-sized canvas to darken a character at night.
    pub scratch: Option<(HtmlCanvasElement, CanvasRenderingContext2d)>,
    /// The minimap's still picture, for one map, hour and biome: a new one
    /// takes its place.
    pub mini: MiniStill,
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

/// A map's still picture as a canvas: only the last one, so it takes the
/// same memory after an evening of sailing. The minimap has one of these and
/// the enlarged map, while open, has another: with one for both, each would
/// throw the other's picture out on every frame.
// Book ch. 10 (generics): `T` is what is kept of the picture. The game keeps
// a canvas, which is why it is the default, and the tests keep the pixels.
pub struct MiniStill<T = HtmlCanvasElement> {
    /// By what it shows and by its pixels per tile.
    kept: Capped<(StillKey, i32), T>,
}

impl<T> Default for MiniStill<T> {
    fn default() -> MiniStill<T> {
        MiniStill {
            kept: Capped::new(1),
        }
    }
}

impl<T> MiniStill<T> {
    /// The picture for `key` at `px` pixels per tile, whose map is `map`:
    /// drawn, and turned by `keep` into what is kept, only on the first
    /// request.
    pub fn get(
        &mut self,
        key: StillKey,
        px: i32,
        map: &Map,
        pal: &Palette,
        keep: impl FnOnce(Pixels) -> Option<T>,
    ) -> Option<&T> {
        let (_, night, biome) = key;
        self.kept.get_or_make((key, px), || {
            keep(still::picture_at(map, pal, night, biome, px))
        })
    }
}

impl TopDownState {
    /// Makes the art the hour needs (`fade`), day or night or both, if the
    /// scene (map or biome) changed since it was made, and lets go of the
    /// art the hour no longer shows. Returns how many pictures it made, or
    /// `None` if nothing was to do.
    pub fn refresh(
        &mut self,
        id: &'static str,
        map: &Map,
        interior: bool,
        biome: Option<Tint>,
        fade: Fade,
    ) -> Option<usize> {
        if self.biome != biome {
            self.biome = biome;
            self.fresh.forget();
            self.fresh_night.forget();
        }
        let mut made = None;
        // Book ch. 13 (closures): one closure makes either art, so the day
        // and the night follow the same steps.
        let mut keep =
            |art: &mut Option<TopDownArt>, fresh: &mut Freshness, night: bool, wanted: bool| {
                if !wanted {
                    *art = None;
                    fresh.forget();
                } else if fresh.stale(id, night) {
                    *art = TopDownArt::new(map, interior, night, biome);
                    let pictures = art.as_ref().map_or(0, |a| a.pictures);
                    fresh.drawn(id, night, pictures);
                    made = Some(made.unwrap_or(0) + pictures);
                }
            };
        keep(
            &mut self.day,
            &mut self.fresh,
            false,
            fade.day_alpha().is_some(),
        );
        keep(
            &mut self.night,
            &mut self.fresh_night,
            true,
            fade.night_alpha().is_some(),
        );
        made
    }

    /// The layer of life of map `id`, started again when the map changes.
    /// `seed` is only called when the life starts.
    pub fn life(
        &mut self,
        id: &'static str,
        map: &Map,
        interior: bool,
        seed: impl FnOnce() -> u64,
    ) -> &mut TopLife {
        if self.life.as_ref().is_some_and(|(at, _)| *at != id) {
            self.life = None;
        }
        // Book ch. 6 (`Option`): `get_or_insert_with` fills an empty slot
        // and hands back a mutable borrow of what is in it.
        let (_, life) = self
            .life
            .get_or_insert_with(|| (id, TopLife::new(map, interior, seed())));
        life
    }
}
