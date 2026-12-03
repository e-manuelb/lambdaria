//! The game canvas: the plaza drawn from the tile cache, filling the
//! window, at a whole-number scale, with the camera on the player.

use std::rc::Rc;

use lambdaria_shared::map::{Map, plaza};
use wasm_bindgen::JsCast;
use wasm_bindgen::closure::Closure;
use web_sys::HtmlCanvasElement;

use crate::render::cache::{TileCache, context, draw_map};
use crate::render::camera::{Camera, pick_scale};
use crate::render::palette::Palette;
use crate::render::tiles::TILE_PX;

/// Shown around the map when the window is larger than the map.
const BACKDROP: &str = "#1d1a24";

/// The plaza on the canvas.
struct Scene {
    canvas: HtmlCanvasElement,
    map: &'static Map,
    /// The whole map, already drawn (see `cache::draw_map`).
    layer: HtmlCanvasElement,
    /// What the camera follows, in art pixels. For now the spawn tile, where
    /// the server places every new guest; Task 6 feeds it the player's own
    /// position as they walk.
    focus: (i32, i32),
}

impl Scene {
    fn new(canvas: HtmlCanvasElement) -> Option<Scene> {
        let map = plaza();
        let mut cache = TileCache::new(Palette::plaza());
        let layer = draw_map(map, &mut cache)?;
        let spawn = map.spawn();
        let center = |t: u16| i32::from(t) * TILE_PX + TILE_PX / 2;
        Some(Scene {
            canvas,
            map,
            layer,
            focus: (center(spawn.x), center(spawn.y)),
        })
    }

    /// Sizes the canvas to the window in device pixels and draws the visible
    /// part of the map. Called once at start and on every resize, not every
    /// frame: nothing on the map moves yet.
    fn draw(&self) {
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
        let scale = pick_scale(w, h);
        let screen = (w as i32, h as i32);
        let map_size = (self.map.width(), self.map.height());
        let cam = Camera::follow(self.focus, map_size, screen, scale as i32);

        let Some(ctx) = context(&self.canvas) else {
            return;
        };
        let _ = ctx.set_transform(1.0, 0.0, 0.0, 1.0, 0.0, 0.0);
        ctx.set_fill_style_str(BACKDROP);
        ctx.fill_rect(0.0, 0.0, w.into(), h.into());
        // Without smoothing, scaling keeps every art pixel a sharp square.
        ctx.set_image_smoothing_enabled(false);
        let s = f64::from(scale);
        let _ = ctx.set_transform(s, 0.0, 0.0, s, 0.0, 0.0);
        let _ = ctx.draw_image_with_html_canvas_element(
            &self.layer,
            f64::from(-cam.x),
            f64::from(-cam.y),
        );
    }
}

/// Draws the plaza on `canvas` and redraws it whenever the window changes
/// size.
pub fn start(canvas: HtmlCanvasElement) {
    let Some(scene) = Scene::new(canvas) else {
        return;
    };
    // Book ch. 15 (`Rc`): the resize handler and this function both need the
    // scene. `Rc` lets them share one value, freed when the last owner goes.
    let scene = Rc::new(scene);
    scene.draw();

    let Some(window) = web_sys::window() else {
        return;
    };
    // Book ch. 13 (closures): `move` gives the closure its own `Rc` clone of
    // the scene, so it can still draw after `start` returns.
    let on_resize = Closure::<dyn Fn()>::new({
        let scene = Rc::clone(&scene);
        move || scene.draw()
    });
    let _ = window.add_event_listener_with_callback("resize", on_resize.as_ref().unchecked_ref());
    // The handler lives as long as the page, so it is never freed.
    on_resize.forget();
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
