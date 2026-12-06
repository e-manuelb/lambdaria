//! Drawing the world on the canvas.
//!
//! - `color`, `palette`: colours and each region's palette.
//! - `paint`: the `Paint` trait the drawing code writes to.
//! - `iso`: the isometric projection of spec 12.4, tile to screen and back.
//! - `solid`: the pen, boxes with shaded faces, roofs and buildings.
//! - `tiles`: the floors on 64 × 32 diamonds.
//! - `props`: every object of the plaza and the study room.
//! - `minimap`: the map in the corner, in flat colours.
//! - `sprite`: the isometric characters, drawn by code.
//! - `names`: where the players' name pills go, so none covers another
//!   or a head.
//! - `bubble_layout`: where the speech bubbles go over the name pills, and
//!   their colours, wrapping and lifetime, in screen rectangles only.
//! - `bubbles`: the browser side of the bubbles: each message's bubble
//!   drawn once into an offscreen canvas, then placed every frame.
//! - `depth`: footprints, the `Drawable` trait, culling and the back-to-front
//!   order.
//! - `camera`: which part of the world is on screen, on whole pixels, for
//!   the isometric view and the top-down one.
//! - `topdown`: the top-down projection of spec 11 (ADR 024), tile to
//!   screen and back, and the whole-number zoom.
//! - `order`: the top-down draw order, by screen height, and culling.
//! - `marker`: the click target and "can't go there" markers.
//! - `life`: the layer of life, ambient creatures, moving water and the
//!   night.
//! - `cache`: the browser side: the floor, the objects and the sprites drawn
//!   once into offscreen canvases.
//!
//! Every module but `cache` and `bubbles` is free of browser APIs, so its tests run on
//! the host with `cargo test`.

// Book ch. 7 (modules): `render/mod.rs` is the `render` module; each line
// below loads a file from `render/`. `pub` lets `scene.rs` use them.
pub mod bubble_layout;
pub mod bubbles;
pub mod cache;
pub mod camera;
pub mod color;
pub mod depth;
pub mod iso;
pub mod life;
pub mod marker;
pub mod minimap;
pub mod names;
// The top-down helpers are only used by their tests until the top-down
// drawing arrives (M1.6 Task 5), behind `?view=topdown`.
#[allow(dead_code)]
pub mod order;
pub mod paint;
pub mod palette;
pub mod props;
pub mod solid;
pub mod sprite;
pub mod tiles;
#[allow(dead_code)]
pub mod topdown;
