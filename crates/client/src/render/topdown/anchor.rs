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

/// The gap between a master's sign and the top of its tag, in CSS pixels
/// (3, as in the reference's labels).
pub const CROWN_GAP: i32 = 3;

/// The room above a master's tag for its sign ("!", check or "?",
/// `markers.rs`) at this zoom, in CSS pixels: the sign is scaled like the
/// characters, so the room grows with the zoom.
pub fn crown(zoom: i32, dpr: f64) -> i32 {
    to_css(super::markers::CROWN_ART, zoom, dpr) + CROWN_GAP
}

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
    use crate::render::names::{self, NameTag, PILL_H, Pill};
    use crate::render::rect::Rect;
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
            // Duda is a master, with the "!" above her tag.
            tags[3].crown = crown(zoom, dpr);
            let pills = names::layout_with(&tags, view_w, head, width(&tags));
            check(&tags, &pills, head);
            // A master next to a player keeps the "!" above its own pill,
            // inside the pill's rectangle, so nothing covers it.
            let pair = [
                tag("Otto", anchors[3], tiles[3], crown(zoom, dpr)),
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
            assert_eq!(master.rect.h, PILL_H + crown(zoom, dpr));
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

    /// Players by name and tile (with fractions while walking).
    // Book ch. 20 (type aliases): a short name for a long type.
    type Cast = Vec<(String, (f64, f64))>;

    /// The tags of a `cast` (name, tile with fractions) as the scene places
    /// them, moved so the heads are centred across a screen `view_w` wide and
    /// the front feet are 700 pixels down; heads that would leave the screen
    /// are left out, as the scene culls them.
    fn centred<'a>(
        cast: &'a [(String, (f64, f64))],
        zoom: i32,
        dpr: f64,
        view_w: i32,
    ) -> Vec<NameTag<'a>> {
        let mut tags: Vec<NameTag<'a>> = cast
            .iter()
            .enumerate()
            .map(|(i, (name, at))| {
                let a = placed(*at, None, &look((i % 4) as u8), zoom, dpr);
                tag(name, a, (at.0.round() as i32, at.1.round() as i32), 0)
            })
            .collect();
        let mean = tags.iter().map(|t| t.x).sum::<i32>() / tags.len() as i32;
        let front = tags.iter().map(|t| t.ground).max().unwrap_or(0);
        for t in &mut tags {
            t.x += view_w / 2 - mean;
            t.head_top += 700 - front;
            t.ground += 700 - front;
        }
        let half = head_size(zoom, dpr).0 / 2;
        tags.retain(|t| t.x - half >= 4 && t.x + half <= view_w - 4);
        tags
    }

    /// Every rule of the name layout at once, as a list of what broke
    /// (empty when nothing did): no pill over a pill or a head, no leader
    /// over a head or another pill, every pill on the screen, every name
    /// shown once, and every pill with its owner (`check_owned`).
    fn broken(tags: &[NameTag<'_>], pills: &[Pill], head: (i32, i32), view_w: i32) -> Vec<String> {
        let heads: Vec<Rect> = tags
            .iter()
            .map(|t| Rect {
                x: t.x - head.0 / 2,
                y: t.head_top,
                w: head.0,
                h: head.1,
            })
            .collect();
        let mut out = Vec::new();
        let mut owners: Vec<usize> = pills.iter().map(|p| p.owner).collect();
        owners.sort_unstable();
        owners.dedup();
        let shown: usize = pills.iter().map(|p| 1 + p.merged).sum();
        if owners.len() != pills.len() || shown != tags.len() {
            out.push("a name is not shown exactly once".to_string());
        }
        for (k, a) in pills.iter().enumerate() {
            let t = &tags[a.owner];
            if pills[k + 1..].iter().any(|b| a.rect.intersects(&b.rect)) {
                out.push(format!("{} overlaps a pill", t.text));
            }
            if heads.iter().any(|h| a.rect.intersects(h)) {
                out.push(format!("{} covers a head", t.text));
            }
            let crosses = a.leader.iter().any(|s| {
                heads.iter().any(|h| s.intersects(h))
                    || pills
                        .iter()
                        .any(|b| b.owner != a.owner && s.intersects(&b.rect))
            });
            if crosses {
                out.push(format!("{}'s leader crosses something", t.text));
            }
            if a.rect.x < 4 || a.rect.x + a.rect.w > view_w - 4 {
                out.push(format!("{} off screen", t.text));
            }
            let own_column = a.rect.x < t.x + head.0 / 2 && t.x - head.0 / 2 < a.rect.x + a.rect.w;
            let natural = t.head_top - 6 - a.rect.h;
            if (!own_column || natural - a.rect.y > 8) && a.leader.is_empty() {
                out.push(format!("{} displaced without a leader: {a:?}", t.text));
            }
        }
        out
    }

    #[test]
    fn all_unroutable_labels_still_have_leaders() {
        // The QA's case on PR #103, on a 360-pixel phone at zoom 2: six
        // players on one tile and a seventh a fifth of a tile behind them.
        // Its head covers the top of theirs, so no leader can reach them
        // and every pill was left away from its head with none.
        let cast: Cast = [
            ("Longname Number 38", (16.0, 15.0)),
            ("Player39", (16.0, 15.0)),
            ("P40", (16.0, 15.0)),
            ("Player41", (16.0, 15.0)),
            ("P42", (16.0, 15.0)),
            ("Player43", (16.0, 15.0)),
            ("P45", (16.0, 14.8)),
        ]
        .iter()
        .map(|&(name, at)| (name.to_string(), at))
        .collect();
        let (zoom, dpr, view_w) = (2, 1.0, 360);
        let tags = centred(&cast, zoom, dpr, view_w);
        assert_eq!(tags.len(), cast.len());
        let head = head_size(zoom, dpr);
        let pills = names::layout_with(&tags, view_w, head, width(&tags));
        check_owned(&tags, &pills, head);
        assert_eq!(broken(&tags, &pills, head, view_w), Vec::<String>::new());
    }

    /// A small random number generator (a linear congruential one), so the
    /// crowds are random but the same on every run, with no dependency.
    // Book ch. 5 (tuple structs): one field, no name needed.
    struct Lcg(u64);

    impl Lcg {
        /// A number in `0..n`.
        fn below(&mut self, n: u64) -> u64 {
            self.0 = self
                .0
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            (self.0 >> 33) % n
        }
    }

    /// `n` players on 1, 2, 4, 9 or 40 tiles near (14, 14), a third of them
    /// a little off their tile's centre, with short, middle and long names.
    fn random_cast(rng: &mut Lcg, n: usize) -> Cast {
        let tiles = [1, 2, 4, 9, 40][rng.below(5) as usize];
        let spread = tiles.max(2) * 2;
        let spots: Vec<(f64, f64)> = (0..tiles)
            .map(|_| {
                (
                    14.0 + rng.below(spread) as f64,
                    14.0 + rng.below(spread) as f64,
                )
            })
            .collect();
        (0..n)
            .map(|i| {
                let (x, y) = spots[rng.below(tiles) as usize];
                let (jx, jy) = if rng.below(3) == 0 {
                    (
                        rng.below(5) as f64 / 10.0 - 0.2,
                        rng.below(5) as f64 / 10.0 - 0.2,
                    )
                } else {
                    (0.0, 0.0)
                };
                let name = match rng.below(3) {
                    0 => format!("P{i}"),
                    1 => format!("Player{i}"),
                    _ => format!("Longname Number {i}"),
                };
                (name, (x + jx, y + jy))
            })
            .collect()
    }

    #[test]
    fn random_crowds_keep_every_label_with_its_owner() {
        // Desktop, both phones, and the smaller zooms on a phone.
        let screens = [
            (2, 1.0, 1000),
            (3, 3.0, 390),
            (3, 3.0, 360),
            (1, 1.0, 360),
            (2, 1.0, 360),
        ];
        let mut casts: Vec<(Cast, usize)> = Vec::new();
        let mut rng = Lcg(12_345);
        for _ in 0..1500 {
            let n = 2 + rng.below(59) as usize;
            let screen = rng.below(5) as usize;
            casts.push((random_cast(&mut rng, n), screen));
        }
        // Dense crowds where every pill is lifted over a head and no leader
        // can reach any of them: one tile, or two side by side.
        for n in [2, 5, 9, 12, 20, 40, 60] {
            for two in [false, true] {
                let cast: Cast = (0..n)
                    .map(|i| {
                        let x = if two && i % 2 == 1 { 21.0 } else { 20.0 };
                        (format!("Player{i}"), (x, 20.0))
                    })
                    .collect();
                for screen in [2, 3, 4] {
                    casts.push((cast.clone(), screen));
                }
            }
        }
        let mut failures = Vec::new();
        for (cast, screen) in &casts {
            let (zoom, dpr, view_w) = screens[*screen];
            let tags = centred(cast, zoom, dpr, view_w);
            if tags.is_empty() {
                continue;
            }
            let head = head_size(zoom, dpr);
            let pills = names::layout_with(&tags, view_w, head, width(&tags));
            let broke = broken(&tags, &pills, head, view_w);
            if !broke.is_empty() {
                failures.push(format!("{view_w} px, zoom {zoom}: {cast:?}\n  {broke:?}"));
            }
        }
        assert!(
            failures.is_empty(),
            "{} of {} crowds broke a rule, the first: {}",
            failures.len(),
            casts.len(),
            failures[0]
        );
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
