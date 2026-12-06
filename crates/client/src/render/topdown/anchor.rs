//! Where the social layer hangs on a top-down character: the names, the
//! speech bubbles, the typing dots and a master's "!" (spec 11, Review
//! Focus 7). The layouts themselves are the M1.5/M2 ones (`names.rs`,
//! `bubble_layout.rs`); this module only says where a character's head is
//! on the screen, in CSS pixels, from its sprite (`sprite.rs`).
//!
//! Pure, no browser APIs: the tests lay out names and bubbles over real
//! sprite geometry.

use lambdaria_shared::protocol::Look;

use super::sprite::{self, Pose};

/// The box of a head no name or bubble may cover, in sprite pixels, from
/// the top of the hair: the 18-pixel head with its hair and outline (22
/// wide), down past the chin.
pub const HEAD_ART_W: i32 = 22;
pub const HEAD_ART_H: i32 = 24;
/// Half the body's width, in sprite pixels, for taps on a character.
pub const BODY_ART_HALF_W: i32 = 11;

/// The room above a master's pill for the yellow "!": a 14-pixel sign
/// with its 1-pixel outline, and a gap (CSS pixels, as in the reference).
pub const BANG_W: i32 = 8;
pub const BANG_H: i32 = 14;
pub const CROWN: i32 = BANG_H + 2 + 4;

/// One character's anchors on the screen, in CSS pixels.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Anchor {
    /// The middle of the head.
    pub x: i32,
    /// The top of the hair, without the walk's bob or the dance's dip.
    pub head_top: i32,
    /// The feet point, for the front-first order.
    pub ground: i32,
}

/// World pixels on screen to CSS pixels: `zoom` device pixels per world
/// pixel, `dpr` device pixels per CSS pixel.
pub fn to_css(v: i32, zoom: i32, dpr: f64) -> i32 {
    (f64::from(v * zoom) / dpr).round() as i32
}

/// The anchors of a character whose picture's top-left corner is at `at`
/// and whose feet point is `feet` (world pixels, `sprite::top_left`), with
/// the camera's corner at `cam`.
pub fn anchor(
    at: (i32, i32),
    feet: (i32, i32),
    look: &Look,
    pose: Pose,
    cam: (i32, i32),
    zoom: i32,
    dpr: f64,
) -> Anchor {
    let css = |v: i32| to_css(v, zoom, dpr);
    Anchor {
        x: css(at.0 + sprite::CENTER_X - cam.0),
        head_top: css(at.1 + sprite::name_row(look, pose) - cam.1),
        ground: css(feet.1 - cam.1),
    }
}

/// The head box's width and height in CSS pixels at this zoom.
pub fn head_size(zoom: i32, dpr: f64) -> (i32, i32) {
    (to_css(HEAD_ART_W, zoom, dpr), to_css(HEAD_ART_H, zoom, dpr))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::render::bubble_layout::{self, Ask, Scene};
    use crate::render::iso::Rect;
    use crate::render::names::{self, NameTag, PILL_H, Pill};
    use crate::render::topdown::TILE;
    use crate::render::topdown::sprite::{Heading, top_left};

    fn look(hair: u8) -> Look {
        Look {
            hair,
            hair_color: 0,
            skin: 1,
            shirt: 2,
            cap: false,
            glasses: false,
            beard: false,
        }
    }

    /// A character on tile `(x, y)` (fractions while walking), seated on it
    /// facing `seat` if any, as the scene places it.
    fn placed((x, y): (f64, f64), seat: Option<Heading>, l: &Look, zoom: i32, dpr: f64) -> Anchor {
        let t = f64::from(TILE);
        let feet = (
            (x * t).round() as i32 + TILE / 2,
            (y * t).round() as i32 + 29,
        );
        let pose = if seat.is_some() {
            Pose::Sit
        } else {
            Pose::Stand
        };
        anchor(top_left(feet, seat), feet, l, pose, (500, 500), zoom, dpr)
    }

    fn tag<'a>(text: &'a str, a: Anchor, tile: (i32, i32), crown: i32) -> NameTag<'a> {
        NameTag {
            text,
            x: a.x,
            head_top: a.head_top,
            ground: a.ground,
            tile,
            you: false,
            crown,
        }
    }

    fn width<'a>(tags: &'a [NameTag<'a>]) -> impl FnMut(usize, usize) -> i32 + 'a {
        move |i, merged| 7 * (tags[i].text.chars().count() as i32 + if merged > 0 { 3 } else { 0 })
    }

    fn check(tags: &[NameTag<'_>], pills: &[Pill], head: (i32, i32)) {
        let heads: Vec<Rect> = tags
            .iter()
            .map(|t| Rect {
                x: t.x - head.0 / 2,
                y: t.head_top,
                w: head.0,
                h: head.1,
            })
            .collect();
        for (k, a) in pills.iter().enumerate() {
            for b in &pills[k + 1..] {
                assert!(!a.rect.intersects(&b.rect), "{:?} over {:?}", a, b);
            }
            for h in &heads {
                assert!(!a.rect.intersects(h), "a pill covers a head");
            }
        }
        let shown: usize = pills.iter().map(|p| 1 + p.merged).sum();
        assert_eq!(shown, tags.len(), "every name shown");
    }

    #[test]
    fn names_do_not_overlap_on_shared_tile() {
        // Desktop (zoom 2, dpr 1) and phone (zoom 3, dpr 3).
        for (zoom, dpr, view_w) in [(2, 1.0, 1000), (3, 3.0, 360)] {
            let head = head_size(zoom, dpr);
            let (a, b, c) = (look(0), look(2), look(1));
            // Two on one tile, one passing through it, one a step away.
            let anchors = [
                placed((20.0, 20.0), None, &a, zoom, dpr),
                placed((20.0, 20.0), None, &b, zoom, dpr),
                placed((20.3, 20.0), None, &c, zoom, dpr),
                placed((21.0, 20.0), None, &a, zoom, dpr),
                placed((20.0, 21.0), Some(Heading::Back), &b, zoom, dpr),
            ];
            let names = ["Ana", "Bia", "Caio", "Duda", "Enzo"];
            let tiles = [(20, 20), (20, 20), (20, 20), (21, 20), (20, 21)];
            let mut tags: Vec<NameTag<'_>> = (0..5)
                .map(|i| tag(names[i], anchors[i], tiles[i], 0))
                .collect();
            // Duda is a master, with the "!" above her pill.
            tags[3].crown = CROWN;
            let pills = names::layout_with(&tags, view_w, head, width(&tags));
            check(&tags, &pills, head);
            // A master next to a player keeps the "!" above its own pill,
            // inside the pill's rectangle, so nothing covers it.
            let pair = [
                tag("Otto", anchors[3], tiles[3], CROWN),
                tag(
                    "Ana",
                    placed((22.0, 20.0), None, &a, zoom, dpr),
                    (22, 20),
                    0,
                ),
            ];
            let pills = names::layout_with(&pair, view_w, head, width(&pair));
            check(&pair, &pills, head);
            let master = pills.iter().find(|p| p.owner == 0).expect("own pill");
            assert_eq!(master.rect.h, PILL_H + CROWN);
        }
    }

    /// Every pill stays with its owner: over its own head's column and
    /// barely lifted, or joined to its head by a leader.
    fn check_owned(tags: &[NameTag<'_>], pills: &[Pill], head: (i32, i32)) {
        for p in pills {
            let t = &tags[p.owner];
            let own_column = p.rect.x < t.x + head.0 / 2 && t.x - head.0 / 2 < p.rect.x + p.rect.w;
            let natural = t.head_top - 6 - p.rect.h;
            let displaced = !own_column || natural - p.rect.y > 8;
            assert!(
                !displaced || !p.leader.is_empty(),
                "{} displaced without a leader: {:?}",
                t.text,
                p
            );
        }
    }

    #[test]
    fn displaced_label_always_has_leader() {
        // The plaza's cluster by the fountain (PR #103 review): you stand
        // on Hugo's tile, hidden behind him, next to Kai, with Gabi and
        // Iara one and two rows up. Desktop, and both phones.
        for (zoom, dpr, view_w) in [(2, 1.0, 1000), (3, 3.0, 390), (3, 3.0, 360)] {
            let head = head_size(zoom, dpr);
            for hair in 0..4 {
                for you_first in [true, false] {
                    let you = look(hair);
                    let mut cast = vec![
                        ("João", (19.0, 21.0), look(0)),
                        ("Hugo", (20.0, 21.0), look(3)),
                        ("Gabi", (21.0, 20.0), look(1)),
                        ("Kai", (22.0, 21.0), look(3)),
                        ("Iara", (21.0, 19.0), look(2)),
                    ];
                    let me = ("Flamingo 52", (20.0, 21.0), you);
                    if you_first {
                        cast.insert(0, me);
                    } else {
                        cast.push(me);
                    }
                    let tags: Vec<NameTag<'_>> = cast
                        .iter()
                        .map(|(name, at, l)| {
                            let a = placed(*at, None, l, zoom, dpr);
                            tag(name, a, (at.0 as i32, at.1 as i32), 0)
                        })
                        .collect();
                    let pills = names::layout_with(&tags, view_w, head, width(&tags));
                    check(&tags, &pills, head);
                    check_owned(&tags, &pills, head);
                }
            }
        }
    }

    #[test]
    fn bubble_anchor_above_new_sprite() {
        for (zoom, dpr) in [(2, 1.0), (3, 3.0), (1, 1.0)] {
            for (l, seat) in [
                (look(0), None),
                (look(2), None),
                (look(3), Some(Heading::Front)),
                (look(1), Some(Heading::Back)),
            ] {
                let a = placed((20.0, 20.0), seat, &l, zoom, dpr);
                // The head's top is the hair's top row of the very sprite.
                let feet = (20 * TILE + 16, 20 * TILE + 29);
                let at = top_left(feet, seat);
                let pose = if seat.is_some() {
                    Pose::Sit
                } else {
                    Pose::Stand
                };
                let top_px = at.1 + sprite::name_row(&l, pose);
                assert_eq!(a.head_top, to_css(top_px - 500, zoom, dpr));
                let tags = [tag("Ana", a, (20, 20), 0)];
                let head = head_size(zoom, dpr);
                let pills = names::layout_with(&tags, 1000, head, width(&tags));
                let pill = pills[0].rect;
                assert!(pill.y + pill.h <= a.head_top, "the name is above the hair");
                let heads = [Rect {
                    x: a.x - head.0 / 2,
                    y: a.head_top,
                    w: head.0,
                    h: head.1,
                }];
                let asks = [Ask {
                    head: 0,
                    pill: Some(0),
                    anchor_x: pill.x + pill.w / 2,
                    base: pill.y,
                    ground: a.ground,
                    w: 80,
                    narrow: None,
                    h: 24,
                    shown: false,
                    own: false,
                    typing: false,
                    seq: 1,
                }];
                let scene = Scene {
                    pills: &[pill],
                    heads: &heads,
                    hud: &[],
                    view_w: 1000,
                    view_h: 800,
                    chat_open: false,
                };
                let placed = bubble_layout::layout(&asks, &scene);
                let b = placed.first().expect("a bubble");
                assert!(
                    b.rect.y + b.rect.h <= pill.y,
                    "the bubble sits over the name"
                );
                assert!(
                    b.tail.y + b.tail.h <= pill.y,
                    "the tail stops above the pill"
                );
                assert!(
                    (b.rect.x..b.rect.x + b.rect.w).contains(&a.x),
                    "the bubble is over its speaker"
                );
            }
        }
    }
}
