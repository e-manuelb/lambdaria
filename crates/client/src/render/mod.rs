//! Drawing the world on the canvas.
//!
//! - `color`, `palette`: colours and each region's palette.
//! - `paint`: the `Paint` trait the drawing code writes to.
//! - `tiles`: every tile drawn by code at 32 × 32 (no browser APIs).
//! - `stand_in`: the map's objects shown as M1 tiles, until objects are
//!   drawn (no browser APIs).
//! - `sprite`: the "A · Compact" characters, drawn by code (no browser
//!   APIs).
//! - `iso`: the isometric projection of spec 12.4, tile to screen and back
//!   (no browser APIs).
//! - `depth`: footprints, the `Drawable` trait, culling and the back-to-front
//!   order (no browser APIs).
//! - `camera`: which part of the world is on screen, on whole pixels (no
//!   browser APIs).
//! - `marker`: the click target and "can't go there" markers (no browser
//!   APIs).
//! - `life`: the layer of life, ambient creatures, moving water and the
//!   night (no browser APIs).
//! - `cache`: the browser side, offscreen canvases per tile and per sprite.

// Book ch. 7 (modules): `render/mod.rs` is the `render` module; each line
// below loads a file from `render/`. `pub` lets `scene.rs` use them.
pub mod cache;
pub mod camera;
pub mod color;
pub mod depth;
pub mod iso;
pub mod life;
pub mod marker;
pub mod paint;
pub mod palette;
pub mod sprite;
pub mod stand_in;
pub mod tiles;
