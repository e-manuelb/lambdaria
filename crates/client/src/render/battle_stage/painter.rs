//! The browser side of the battle's stage: puts the room, the platforms,
//! the figures and the blow on a canvas, as `layout` and `moments` say.
//!
//! Every picture is made once and kept: the room per size and per day or
//! night, each figure per frame. A frame of the fight only blits them and
//! fills a few hundred rectangles.

use std::collections::HashMap;

use lambdaria_shared::protocol::Look;
use web_sys::{CanvasRenderingContext2d, HtmlCanvasElement};

use super::layout::{Body, Figure, Layout, Oval, is_phone, layout};
use super::moments::{BLOW_STEPS, Block, SPARK, Shown, blow, shown, sparks};
use super::{Far, Scene, View, room};
use crate::render::boss::{self, ArtKey, FigureCache};
use crate::render::cache::{Capped, FramePaint, context};
use crate::render::color::Rgba;
use crate::render::paint::Paint;
use crate::render::palette::CHARACTERS;
use crate::render::topdown::art::{INK, blob_rows, dark};
use crate::render::topdown::cache::to_canvas;
use crate::render::topdown::sprite::{self, Act, Heading, Pose, SpriteKey};
use crate::sorting::order_by;

/// The rooms kept: day and night of the size shown, and of the one before,
/// so dragging a window's edge never piles up a picture per size.
const ROOM_CAP: usize = 4;
/// The player pictures kept: four near and one far, plain and marked, many
/// times over.
const PLAYER_CAP: usize = 64;

/// The blow's squares and the sparks where it lands.
const BLOW: Rgba = Rgba::hex(0xf0b85a);
/// The red over a hurt player, and the sparks beside it.
const HURT: Rgba = Rgba::hex(0xff3c28).alpha(107);
const HURT_SPARK: Rgba = Rgba::hex(0xff8f7a);
/// How much of a loser is left to see.
const FADED: f64 = 0.45;

/// An oval platform's four layers, from the shadow under it to its middle.
const PLATFORM_DAY: [Rgba; 4] = [
    Rgba::hex(0x5b5068),
    Rgba::hex(0x9a8fae),
    Rgba::hex(0xb3a9c6),
    Rgba::hex(0xc2b9d2),
];
const PLATFORM_NIGHT: [Rgba; 4] = [
    Rgba::hex(0x120f1c),
    Rgba::hex(0x4a4160),
    Rgba::hex(0x5c5276),
    Rgba::hex(0x655b80),
];

/// A colour laid over a player's picture.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Mark {
    None,
    /// All white, as a boss when it is hit.
    Flash,
    Hurt,
}

/// What a room's picture depends on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(super) struct RoomKey {
    size: (i32, i32),
    /// The phone's wall has one banner. The size does not say which it is:
    /// 699.8 and 700 CSS pixels are as many device pixels.
    phone: bool,
    // Book ch. 8 (HashMap keys): an `f64` cannot be a key, because NaN is
    // not equal to itself. Its bits can.
    dpr: u64,
    night: bool,
}

impl RoomKey {
    pub(super) fn of(view: View, night: bool) -> RoomKey {
        RoomKey {
            size: view.device(),
            phone: is_phone(view),
            dpr: view.dpr.to_bits(),
            night,
        }
    }
}

/// The stage's pictures. A screen makes one and keeps it while it is open.
pub struct BattleStage {
    rooms: Capped<RoomKey, HtmlCanvasElement>,
    players: Capped<(SpriteKey, Mark), HtmlCanvasElement>,
    bosses: FigureCache<Option<HtmlCanvasElement>>,
    /// Each boss's size, measured once.
    bodies: HashMap<String, Body>,
}

impl Default for BattleStage {
    fn default() -> BattleStage {
        BattleStage {
            rooms: Capped::new(ROOM_CAP),
            players: Capped::new(PLAYER_CAP),
            bosses: FigureCache::default(),
            bodies: HashMap::new(),
        }
    }
}

impl BattleStage {
    /// Where everything goes, without drawing it.
    pub fn layout(&mut self, scene: &Scene) -> Layout {
        let body = match scene.far {
            Far::Boss { id, .. } => *self
                .bodies
                .entry(id.to_string())
                .or_insert_with(|| Body::of(&scene.far)),
            Far::Player(_) => Body::PLAYER,
        };
        layout(scene.view, &scene.far, body, scene.near, scene.target)
    }

    /// Paints `scene` over the whole of `canvas`, resizing it if needed.
    /// Answers whether the picture still moves: when it is `false`, nothing
    /// changes until the scene does, and no other frame is needed.
    pub fn paint(&mut self, canvas: &HtmlCanvasElement, scene: &Scene) -> bool {
        let view = scene.view.sane();
        let (w, h) = view.device();
        // Setting a canvas's size also clears it, so only when it changed.
        if (canvas.width(), canvas.height()) != (w as u32, h as u32) {
            canvas.set_width(w as u32);
            canvas.set_height(h as u32);
        }
        if w == 0 || h == 0 {
            return false;
        }
        let Some(ctx) = context(canvas) else {
            return false;
        };
        ctx.set_image_smoothing_enabled(false);
        let at = self.layout(scene);
        let boss = matches!(scene.far, Far::Boss { .. });
        let now = shown(scene.moment, boss, scene.since, scene.now, scene.still);

        self.room(&ctx, view, scene.night);
        platform(&ctx, view, at.far_platform, scene.night);
        platform(&ctx, view, at.near_platform, scene.night);
        self.far(&ctx, scene, &at.far, &now);
        self.near(&ctx, scene, &at.near, &now);
        if let (Some(path), Some(step)) = (at.blow, now.blow) {
            let blocks = blow(path, is_phone(view), step);
            blow_squares(&ctx, view, &blocks);
            if step == BLOW_STEPS {
                let alone = at.near.len() == 1;
                landing(&ctx, view, sparks(path[3], alone));
            }
        }
        now.moving
    }

    fn room(&mut self, ctx: &CanvasRenderingContext2d, view: View, night: bool) {
        let key = RoomKey::of(view, night);
        let make = || to_canvas(&room::draw(view, night));
        if let Some(picture) = self.rooms.get_or_make(key, make) {
            blit(ctx, picture, (0, 0), room::cell(view.dpr));
        }
    }

    fn far(&mut self, ctx: &CanvasRenderingContext2d, scene: &Scene, at: &Figure, now: &Shown) {
        match scene.far {
            Far::Boss { id, look } => {
                // The figure has no night of its own: it stands in the
                // light, as in the reference.
                let key = ArtKey::new(id, now.far);
                let picture = self.bosses.get_or_make(key, || {
                    crate::ui::battle::to_canvas(&boss::standing(look, now.far))
                });
                if let Some(picture) = picture {
                    blit(ctx, &picture, (at.left, at.top), at.zoom);
                }
            }
            Far::Player(look) => {
                let mark = if now.flash { Mark::Flash } else { Mark::None };
                shadow(ctx, scene.view.sane(), at);
                self.player(
                    ctx,
                    &look,
                    Heading::FrontLeft,
                    mark,
                    at,
                    now.back,
                    now.far_faded,
                );
            }
        }
    }

    /// The near players, the furthest back first.
    fn near(&mut self, ctx: &CanvasRenderingContext2d, scene: &Scene, at: &[Figure], now: &Shown) {
        let looks = scene.near.looks();
        // Each look has its figure at the same index.
        let len = looks.len().min(at.len());
        // Book ch. 13 (closures): the key is the row of the figure's top.
        for i in order_by(len, |i| [i64::from(at[i].top), 0, 0, 0]) {
            let (look, figure) = (&looks[i], &at[i]);
            shadow(ctx, scene.view.sane(), figure);
            let hurt = now.hurt.filter(|_| i == scene.target);
            let mark = hurt.map_or(Mark::None, |_| Mark::Hurt);
            let dx = hurt.unwrap_or(0);
            self.player(
                ctx,
                look,
                Heading::BackRight,
                mark,
                figure,
                dx,
                now.near_faded,
            );
            if hurt.is_some() {
                hurt_sparks(ctx, figure);
            }
        }
    }

    /// One player's picture, `dx` art pixels from its place.
    #[expect(
        clippy::too_many_arguments,
        reason = "one private helper for both sides; a struct would only rename them"
    )]
    fn player(
        &mut self,
        ctx: &CanvasRenderingContext2d,
        look: &Look,
        heading: Heading,
        mark: Mark,
        at: &Figure,
        dx: i32,
        faded: bool,
    ) {
        let act = Act {
            heading,
            pose: Pose::Stand,
            blink: false,
        };
        let key = SpriteKey::new(look, act, &CHARACTERS);
        let make = || to_canvas(&marked(&key, mark));
        let Some(picture) = self.players.get_or_make((key, mark), make) else {
            return;
        };
        ctx.set_global_alpha(if faded { FADED } else { 1.0 });
        blit(ctx, picture, (at.left + dx * at.zoom, at.top), at.zoom);
        ctx.set_global_alpha(1.0);
    }
}

/// The player of `key` with `mark` over its own pixels.
fn marked(key: &SpriteKey, mark: Mark) -> crate::render::topdown::art::Pixels {
    let mut px = sprite::draw(key, &CHARACTERS);
    let over = match mark {
        Mark::None => return px,
        Mark::Flash => Rgba::WHITE,
        Mark::Hurt => HURT,
    };
    for y in 0..px.h {
        for x in 0..px.w {
            if px.get_buf(x, y).a > 0 {
                px.blend_buf(x, y, over);
            }
        }
    }
    px
}

/// Lays a picture on the canvas, each of its pixels `zoom` device pixels
/// wide: never a fraction, so its edges stay sharp.
fn blit(
    ctx: &CanvasRenderingContext2d,
    picture: &HtmlCanvasElement,
    (x, y): (i32, i32),
    zoom: i32,
) {
    let zoom = f64::from(zoom);
    let _ = ctx.draw_image_with_html_canvas_element_and_dw_and_dh(
        picture,
        x.into(),
        y.into(),
        f64::from(picture.width()) * zoom,
        f64::from(picture.height()) * zoom,
    );
}

/// The rows of an oval, `(left, row, width)` in cells from its middle, without
/// the single cell `blob_rows` ends on: it shows as a tick on a wide, flat oval.
pub(super) fn oval_rows(rx: i32, ry: i32) -> impl Iterator<Item = (i32, i32, i32)> {
    // Book ch. 13 (iterators): `filter` only borrows each row to look at it,
    // so the closure takes a reference and the row itself moves on.
    blob_rows(0, 0, rx, ry).filter(|&(_, _, width)| width > 1)
}

/// An ellipse in rows of one room cell each, centred on a device pixel.
fn oval(out: &mut FramePaint, cell: i32, (x, y): (i32, i32), rx: i32, ry: i32, c: Rgba) {
    // A radius of 0 would mean "round" to `blob_rows`.
    if rx <= 0 || ry <= 0 {
        return;
    }
    for (left, row, w) in oval_rows(rx, ry) {
        out.fill_rect(x + left * cell, y + row * cell, w * cell, cell, c);
    }
}

fn platform(ctx: &CanvasRenderingContext2d, view: View, at: Oval, night: bool) {
    let cell = room::cell(view.dpr);
    let colours = if night { PLATFORM_NIGHT } else { PLATFORM_DAY };
    let device = |css: f64| (css * view.dpr).round() as i32;
    let cells = |css: f64| (css * view.dpr / f64::from(cell)).round() as i32;
    let (x, y) = (device(at.x), device(at.y));
    let (rx, ry) = (cells(at.rx), cells(at.ry));
    let mut out = FramePaint::new(ctx);
    // How far down each layer sits and how much smaller it is, in cells.
    let layers = [(2, 0, 0), (0, 0, 0), (-1, 4, 2), (-1, 12, 4)];
    for ((down, side, deep), colour) in layers.into_iter().zip(colours) {
        let centre = (x, y + down * cell);
        oval(&mut out, cell, centre, rx - side, ry - deep, colour);
    }
}

/// The soft shadow under a player's feet.
fn shadow(ctx: &CanvasRenderingContext2d, view: View, at: &Figure) {
    let foot = |css: f64| (css * view.dpr).round() as i32;
    let centre = (foot(at.foot.0), foot(at.foot.1));
    let mut out = FramePaint::new(ctx);
    oval(&mut out, at.zoom, centre, 11, 2, dark(0.28));
}

/// Three short lines on each side of whoever is hurt.
fn hurt_sparks(ctx: &CanvasRenderingContext2d, at: &Figure) {
    let z = at.zoom;
    let mut out = FramePaint::new(ctx);
    for x in [at.left - 4 * z, at.left + at.w + z] {
        for line in 0..3 {
            let y = at.top + (13 + 5 * line) * z;
            out.fill_rect(x, y, 3 * z, z, HURT_SPARK);
        }
    }
}

/// The blow's squares.
fn blow_squares(ctx: &CanvasRenderingContext2d, view: View, blocks: &[Block]) {
    let device = |css: f64| (css * view.dpr).round() as i32;
    let edge = device(1.0).max(1);
    let mut out = FramePaint::new(ctx);
    let mut square = |x: i32, y: i32, side: i32, c: Rgba| {
        out.fill_rect(x - side / 2, y - side / 2, side, side, c);
    };
    for b in blocks {
        let (x, y, side) = (device(b.x), device(b.y), device(b.size).max(1));
        square(x, y, side + 2 * edge, INK);
        square(x, y, side, BLOW);
    }
}

/// Four white sparks where the blow lands, from their top-left corners.
fn landing(ctx: &CanvasRenderingContext2d, view: View, corners: [(f64, f64); 4]) {
    let device = |css: f64| (css * view.dpr).round() as i32;
    let side = device(SPARK).max(1);
    let mut out = FramePaint::new(ctx);
    for (x, y) in corners {
        out.fill_rect(device(x), device(y), side, side, Rgba::WHITE);
    }
}
