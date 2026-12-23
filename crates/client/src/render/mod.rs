//! Drawing the world on the canvas.
//!
//! - `color`, `palette`: colours, the characters' palette and the
//!   minimap's colours.
//! - `paint`: the `Paint` trait the drawing code writes to.
//! - `rect`: a rectangle of pixels.
//! - `topdown`: the top-down view of spec 11 (ADR 024): the projection,
//!   tile to screen and back, the whole-number zoom, and in its submodules
//!   the floors, the objects, the scene cache, the minimap and the
//!   square-headed characters.
//! - `camera`: which part of the world is on screen, on whole pixels.
//! - `order`: the draw order, by screen height, and culling.
//! - `names`: where the players' name pills go, so none covers another
//!   or a head.
//! - `bubble_layout`: where the speech bubbles go over the name pills, and
//!   their colours, wrapping and lifetime, in screen rectangles only.
//! - `bubbles`: the browser side of the bubbles: each message's bubble
//!   drawn once into an offscreen canvas, then placed every frame.
//! - `marker`: the click target and "can't go there" markers.
//! - `life`: the layer of life: smoke, glints, butterflies, fireflies and
//!   the fade between day and night.
//! - `cache`: the browser side shared by every picture cache: offscreen
//!   canvases and a capped cache.
//! - `insignia`: the build-mode insignias (M4.5 Task 11), drawn by code
//!   as SVG and kept in a small cache.
//! - `dais`: where the arena's boss and its sockets go on the dais (M4
//!   Task 14).
//! - `battle_stage`: the stage every battle is fought on (M4.6 Task 16A):
//!   the arena's wall, a brick floor and the two sides, for the boss
//!   battle, the group battle and the code review duel.
//! - `boss`: the boss figures of the battle screen (M3 Task 19), drawn
//!   pixel by pixel in their island's palette, every pose and frame.
//! - `worldmap`: the world map of the dock panel (M4 Task 11): the real
//!   archipelagos' outlines (`worldmap_outlines`, baked from OpenStreetMap
//!   data by `tools/worldmap/bake.mjs`), each track's biome, the island
//!   states, links, routes, markers and where the banners go.
//!
//! Every module but `cache`, `bubbles`, `topdown::cache` and
//! `battle_stage::painter` is free of browser APIs, so its tests run on
//! the host with `cargo test`.

// Book ch. 7 (modules): `render/mod.rs` is the `render` module; each line
// below loads a file from `render/`. `pub` lets `scene.rs` use them.
// Deleting the isometric renderer (M1.6 Task 9) was deleting its files and
// their lines here (`iso`, `depth`, `solid`, `tiles`, `props`, `sprite`,
// `minimap`): a module the tree no longer declares is no longer compiled,
// and every `use` path into it had to go or point elsewhere.
// No screen shows the stage yet: Task 16B of M4.6 puts it in the battle.
// `expect` complains when nothing is unused any more, so this line leaves
// then. Debug builds show it in `?bossSheet&stage`.
#[cfg_attr(not(any(test, debug_assertions)), expect(dead_code))]
pub mod battle_stage;
pub mod boss;
pub mod bubble_layout;
pub mod bubbles;
pub mod cache;
pub mod camera;
pub mod color;
pub mod dais;
pub mod insignia;
pub mod life;
pub mod marker;
pub mod names;
pub mod order;
pub mod paint;
pub mod palette;
pub mod rect;
pub mod topdown;
pub mod worldmap;
pub mod worldmap_outlines;
