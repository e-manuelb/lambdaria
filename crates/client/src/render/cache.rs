//! The browser side shared by every picture cache: the `Paint` trait on a
//! canvas, offscreen canvases, when a scene's art must be drawn again
//! (`Freshness`) and a cache that never grows past a cap (`Capped`). The
//! top-down pictures themselves live in `topdown::cache`.

use std::collections::HashMap;
use std::collections::hash_map::Entry;
use std::hash::Hash;

use wasm_bindgen::JsCast;
use web_sys::{CanvasRenderingContext2d, HtmlCanvasElement};

use super::color::Rgba;
use super::paint::Paint;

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

/// The most character pictures kept at once. Each is a 30 × 46 canvas,
/// about 5.5 KB, so the cache stays under 12 MB. When full it is emptied
/// and refilled on demand.
pub const SPRITE_CAP: usize = 2048;

#[cfg(test)]
mod tests {
    use super::*;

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
}
