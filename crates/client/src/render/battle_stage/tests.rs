use lambdaria_shared::protocol::Look;

use super::layout::{Area, Body, Figure, LEAST_TAG, Layout, POSES, is_phone, layout, whole_zoom};
use super::moments::{BLOCK_LEAST, BLOW_STEPS, Moment, blow, shown};
use super::painter::oval_rows;
use super::{Far, Near, View, room};
use crate::render::boss::{self, BossLook, Frame, Pose};
use crate::render::palette::CHARACTERS;
use crate::render::topdown::sprite::{self, Act, Heading, SpriteKey};
use lambdaria_shared::content::BossId;

const DPRS: [f64; 6] = [1.0, 1.25, 1.5, 2.0, 2.625, 3.0];

/// The stage's sizes in the reference's windows (1000 × 800, 390 × 844 and
/// 360 × 800), alone and in a group, and the shorter ones it takes when the
/// question needs the room.
const ALONE: [(f64, f64); 10] = [
    (1000.0, 520.0),
    (1000.0, 463.0),
    (1000.0, 436.0),
    (1000.0, 300.0),
    (390.0, 495.0),
    (390.0, 256.0),
    (390.0, 236.0),
    (360.0, 451.0),
    (360.0, 256.0),
    (360.0, 236.0),
];
const GROUP: [(f64, f64); 9] = [
    (1000.0, 520.0),
    (1000.0, 430.0),
    (1000.0, 380.0),
    (1000.0, 300.0),
    (390.0, 262.0),
    (390.0, 256.0),
    (390.0, 236.0),
    (360.0, 256.0),
    (360.0, 236.0),
];

/// Every kind of figure a boss can be.
fn bosses() -> [(BossId, BossLook); 4] {
    [
        ("harbor-timeout", "core/networking"),
        ("jvm-golem", "java/jvm"),
        ("jvm-null-pointer", "java/jvm"),
        ("library-n1", "core/data"),
    ]
    .map(|(id, island)| {
        let boss = BossId::new(id).unwrap();
        let look = BossLook::of(id, island, "Some Boss");
        (boss, look)
    })
}

fn look(hair: u8, cap: bool) -> Look {
    Look {
        hair,
        hair_color: 1,
        skin: 2,
        shirt: 1,
        cap,
        glasses: false,
        beard: false,
    }
}

fn near(n: usize) -> Near {
    Near::new(&vec![look(2, false); n]).expect("one to four")
}

fn view((w, h): (f64, f64), dpr: f64) -> View {
    View { w, h, dpr }
}

fn laid(v: View, far: &Far, n: usize, target: usize) -> Layout {
    layout(v, far, Body::of(far), &near(n), target)
}

/// Runs `check` on every reference stage, pixel ratio, far side, number of
/// players and target, with the opaque art pixels of the far side.
fn every_stage(mut check: impl FnMut(View, &Far, &Layout, &str)) {
    let all = bosses();
    let mut fars: Vec<Far> = all
        .iter()
        .map(|(id, look)| Far::Boss { id, look })
        .collect();
    fars.push(Far::Player(look(2, false)));
    for far in &fars {
        // Measured once: it draws every frame of a boss.
        let body = Body::of(far);
        for n in 1..=4 {
            let sizes: &[(f64, f64)] = if n == 1 { &ALONE } else { &GROUP };
            for &size in sizes {
                for dpr in DPRS {
                    for target in 0..n {
                        let v = view(size, dpr);
                        let what = format!(
                            "{size:?} dpr {dpr}, {n} near, target {target}, {}",
                            name(far)
                        );
                        check(v, far, &layout(v, far, body, &near(n), target), &what);
                    }
                }
            }
        }
    }
}

/// One row of a figure's picture: its pose, the row, and where the figure
/// starts and ends on it.
type Row = (Pose, i32, i32, i32);

/// The far figure's silhouette, row by row, in the poses the places share
/// the stage with.
fn silhouette(far: &Far) -> Vec<Row> {
    let Far::Boss { look, .. } = far else {
        let b = Body::PLAYER;
        return (b.top..=b.feet)
            .map(|y| (Pose::Idle, y, b.left, b.right))
            .collect();
    };
    let mut rows = Vec::new();
    for pose in Pose::ALL {
        for n in 0..pose.frames() {
            let pic = boss::standing(look, Frame::still(pose, n));
            for y in 0..pic.h {
                let solid = |x: &i32| pic.alpha_at(*x, y) > 128;
                let l = (0..pic.w).find(solid);
                let r = (0..pic.w).rev().find(solid);
                if let (Some(l), Some(r)) = (l, r) {
                    rows.push((pose, y, l, r + 1));
                }
            }
        }
    }
    rows
}

/// Where a silhouette's rows are on the stage, in CSS pixels.
fn placed(rows: &[Row], f: &Figure, dpr: f64) -> Vec<(Pose, Area)> {
    let css = |device: i32| f64::from(device) / dpr;
    rows.iter()
        .map(|&(pose, y, l, r)| {
            let area = Area {
                x: css(f.left + l * f.zoom),
                y: css(f.top + y * f.zoom),
                w: css((r - l) * f.zoom),
                h: css(f.zoom),
            };
            (pose, area)
        })
        .collect()
}

/// Which far side it is, for a failed test's message.
fn name(far: &Far) -> String {
    match far {
        Far::Boss { id, .. } => id.to_string(),
        Far::Player(_) => "player".to_string(),
    }
}

fn inside(v: View, a: &Area) -> bool {
    a.x >= -0.5 && a.y >= -0.5 && a.right() <= v.w + 0.5 && a.bottom() <= v.h + 0.5
}

#[test]
fn one_to_four_players_fit_the_near_platform() {
    assert_eq!(Near::new(&[]), None, "nobody is not a stage");
    assert_eq!(Near::new(&[look(0, false); 5]), None, "five do not fit");
    every_stage(|v, _, l, what| {
        let p = l.near_platform;
        assert!(!l.near.is_empty() && l.near.len() <= Near::MOST, "{what}");
        for f in &l.near {
            assert!(inside(v, &f.body), "out of the stage: {what}");
            // Both feet, 5 art px each way, are on the oval.
            let foot = 5.0 * f64::from(f.zoom) / v.dpr;
            for x in [f.foot.0 - foot, f.foot.0 + foot] {
                let (dx, dy) = ((x - p.x) / p.rx, (f.foot.1 - p.y) / p.ry);
                assert!(dx * dx + dy * dy <= 1.0, "off the platform: {what}");
            }
        }
        // Left to right, each apart from the next.
        for pair in l.near.windows(2) {
            let apart = pair[1].foot.0 - pair[0].foot.0;
            assert!(apart >= pair[0].body.w * 0.75, "{apart} apart: {what}");
        }
    });
}

#[test]
fn far_side_takes_a_boss_or_a_player() {
    every_stage(|v, far, l, what| {
        assert!(inside(v, &l.far.body), "out of the stage: {what}");
        let first = &l.near[0];
        assert!(l.far.foot.0 > first.foot.0, "far is on the right: {what}");
        let front = l.near.iter().map(|f| f.foot.1).fold(0.0, f64::max);
        assert!(l.far.foot.1 < front, "and further up: {what}");
        match far {
            Far::Boss { .. } => {
                assert_eq!(l.far.w, boss::SIZE * l.far.zoom);
                assert_eq!(l.places.far_tag, None, "the plate names a boss");
            }
            Far::Player(_) => {
                assert_eq!(l.far.w, sprite::SPRITE_W * l.far.zoom);
                assert!(l.places.far_tag.is_some());
                assert!(l.far.zoom <= first.zoom, "no larger than the near ones");
            }
        }
    });
}

#[test]
fn a_boss_is_measured_in_every_pose() {
    assert_eq!(POSES, Pose::ALL);
}

#[test]
fn a_player_body_holds_every_look() {
    let inner = Body::PLAYER;
    for heading in [Heading::BackRight, Heading::FrontLeft] {
        for hair in 0..Look::HAIR_STYLES {
            for cap in [false, true] {
                let act = Act {
                    heading,
                    pose: sprite::Pose::Stand,
                    blink: false,
                };
                let key = SpriteKey::new(&look(hair, cap), act, &CHARACTERS);
                let (x, y, w, _) = sprite::draw(&key, &CHARACTERS).drawn_bounds().unwrap();
                assert!(
                    x >= inner.left && x + w <= inner.right && y >= inner.top,
                    "hair {hair}, cap {cap}, {heading:?}: {x} {y} {w}"
                );
            }
        }
    }
}

#[test]
fn the_blow_ends_at_its_target() {
    every_stage(|v, _, l, what| {
        let path = l.blow.expect("somebody stands at the target");
        let phone = is_phone(v);
        let blocks = blow(path, phone, BLOW_STEPS);
        let (first, last) = (blocks[0], blocks[blocks.len() - 1]);
        assert_eq!((first.x, first.y), path[0], "{what}");
        assert_eq!((last.x, last.y), path[3], "{what}");
        assert!(last.size > first.size, "it grows: {what}");
        // The end is at the target: beside a lone player, or right over the
        // head of the one in turn, and over nobody else's.
        let target = l
            .near
            .iter()
            .min_by(|a, b| {
                let off = |f: &Figure| (f.foot.0 - path[3].0).abs();
                off(a).total_cmp(&off(b))
            })
            .unwrap();
        assert!((path[3].0 - target.foot.0).abs() <= target.body.w, "{what}");
        assert!(path[3].1 < target.foot.1, "{what}");
        // Each step shows what the one before did, and more.
        let mut seen = 0;
        for step in 1..=BLOW_STEPS {
            let now = blow(path, phone, step).len();
            assert!(now > seen, "step {step} adds nothing: {what}");
            seen = now;
        }
    });
    // The target is the one asked for.
    let all = bosses();
    let far = Far::Boss {
        id: &all[1].0,
        look: &all[1].1,
    };
    for target in 0..4 {
        let l = laid(view((1000.0, 380.0), 1.0), &far, 4, target);
        assert_eq!(l.blow.unwrap()[3].0, l.near[target].foot.0);
    }
    assert_eq!(laid(view((1000.0, 380.0), 1.0), &far, 4, 9).blow, None);
}

#[test]
fn a_blow_with_no_way_to_go_is_drawn_where_it_is() {
    let blocks = blow([(5.0, 5.0); 4], true, BLOW_STEPS);
    assert!(blocks.len() >= BLOCK_LEAST);
    assert!(blocks.iter().all(|b| (b.x - 5.0).hypot(b.y - 5.0) < 1e-6));
    assert!(blow([(0.0, 0.0); 4], false, 0).is_empty());
    // A step past the last is the last.
    let path = [(0.0, 0.0), (10.0, 0.0), (20.0, 0.0), (90.0, 0.0)];
    assert_eq!(blow(path, true, 200), blow(path, true, BLOW_STEPS));
}

#[test]
fn moments_move_in_steps_and_come_back() {
    let at = |m, ms: f64| shown(m, true, 1000.0, 1000.0 + ms, false);
    // The blow leaves after the wind-up, reaches the target, then goes.
    assert_eq!(at(Moment::Attack, 0.0).blow, None);
    assert_eq!(at(Moment::Attack, 0.0).far.pose, Pose::Attack);
    let steps: Vec<u8> = (0..1500)
        .filter_map(|ms| at(Moment::Attack, f64::from(ms)).blow)
        .collect();
    assert!(steps.is_sorted());
    assert_eq!((steps[0], steps[steps.len() - 1]), (1, BLOW_STEPS));
    assert_eq!(at(Moment::Attack, 1500.0).blow, None);
    // Right: a white flash first, then a step back, then its place again.
    assert!(at(Moment::Right, 0.0).flash);
    assert!(!at(Moment::Right, 120.0).flash);
    assert!(at(Moment::Right, 120.0).back > 0);
    assert_eq!(at(Moment::Right, 400.0).back, 0);
    // Wrong: the target goes both ways and returns to its place.
    let shake: Vec<i32> = (0..1500)
        .filter_map(|ms| at(Moment::Wrong, f64::from(ms)).hurt)
        .collect();
    assert!(shake.iter().any(|&dx| dx < 0) && shake.iter().any(|&dx| dx > 0));
    assert_eq!(shake.last(), Some(&0));
    assert_eq!(at(Moment::Wrong, 1500.0).hurt, None);
    // The endings stay.
    assert_eq!(at(Moment::Defeated, 5000.0).far.frame, 2);
    assert!(at(Moment::Victorious, 5000.0).near_faded);
    // Only what still changes asks for another frame.
    assert!(at(Moment::Idle, 5000.0).moving, "a boss breathes");
    assert!(!at(Moment::Defeated, 5000.0).moving);
    assert!(!shown(Moment::Idle, false, 0.0, 5000.0, false).moving);
    assert!(shown(Moment::Attack, false, 0.0, 100.0, false).moving);
    assert!(!shown(Moment::Attack, false, 0.0, 5000.0, false).moving);
}

#[test]
fn a_moment_that_has_not_begun_shows_its_start() {
    for m in Moment::ALL {
        for boss in [true, false] {
            let early = shown(m, boss, 9000.0, 1000.0, false);
            assert_eq!(early, shown(m, boss, 1000.0, 1000.0, false), "{m:?}");
        }
        // Times that are not numbers do not panic either.
        shown(m, true, f64::NAN, f64::NAN, false);
        shown(m, true, f64::INFINITY, f64::NEG_INFINITY, false);
    }
}

#[test]
fn reduced_motion_shows_only_final_states() {
    for m in Moment::ALL {
        for boss in [true, false] {
            let first = shown(m, boss, 0.0, 0.0, true);
            assert!(!first.moving, "{m:?} asks for another frame");
            assert_eq!((first.blow, first.hurt), (None, None), "{m:?}");
            assert_eq!((first.flash, first.back), (false, 0), "{m:?}");
            for ms in (0..6000).step_by(10) {
                let later = shown(m, boss, 0.0, f64::from(ms), true);
                assert_eq!(later, first, "{m:?} changes at {ms} ms");
            }
            // It is where the moving one ends.
            let end = shown(m, boss, 0.0, 5000.0, false);
            assert_eq!(first.far.pose, end.far.pose, "{m:?}");
            assert_eq!(
                (first.near_faded, first.far_faded),
                (end.near_faded, end.far_faded),
                "{m:?}"
            );
        }
    }
    assert_eq!(shown(Moment::Defeated, true, 0.0, 0.0, true).far.frame, 2);
}

#[test]
fn plates_and_tags_never_cover_a_figure() {
    let mut shapes = std::collections::HashMap::new();
    every_stage(|v, far, l, what| {
        let p = &l.places;
        let rows = shapes.entry(name(far)).or_insert_with(|| silhouette(far));
        let far_rows = placed(rows, &l.far, v.dpr);
        let mut hung: Vec<(&str, Area)> = p.tags.iter().map(|a| ("tag", *a)).collect();
        hung.extend(p.far_tag.map(|a| ("far tag", a)));
        hung.extend(p.balloon.map(|a| ("balloon", a)));
        hung.push(("-1", p.far_damage));
        hung.push(("lost health", p.near_damage));
        let fixed = [
            ("far plate", p.far_plate),
            ("near plate", p.near_plate),
            ("close", p.close),
        ];
        for (name, a) in hung.iter().chain(&fixed) {
            assert!(inside(v, a), "{name} {a:?} leaves the stage: {what}");
            for f in &l.near {
                assert!(
                    !a.meets(&f.body),
                    "{name} {a:?} covers {:?}: {what}",
                    f.body
                );
            }
        }
        // A group's lost health rises from its plate, which on a phone is
        // before the far side, as in the approved reference: there it keeps off
        // the upper part.
        let rises = is_phone(v) && l.near.len() > 1;
        let low = l.far.body.y + l.far.body.h * 0.4;
        for (name, a) in &hung {
            // The narrowest tag has no room left to give to a passing arm.
            let narrow = is_phone(v) && a.w <= LEAST_TAG + 1.0;
            let allowed = rises && *name == "lost health" && a.y > low;
            // The "-1" comes with a right answer, never with an attack or
            // with an ending.
            let shares = |pose: Pose| match *name {
                "-1" => matches!(pose, Pose::Idle | Pose::Hit),
                "tag" if narrow => pose == Pose::Idle,
                _ => true,
            };
            let hit = far_rows
                .iter()
                .find(|(pose, r)| shares(*pose) && a.meets(r) && !allowed);
            assert!(
                hit.is_none(),
                "{name} {a:?} covers the far side at {hit:?}: {what}"
            );
        }
        // No two of them share any room.
        let all: Vec<_> = hung.iter().chain(&fixed).collect();
        for (i, (one, a)) in all.iter().enumerate() {
            for (other, b) in &all[i + 1..] {
                assert!(!a.meets(b), "{one} {a:?} on {other} {b:?}: {what}");
            }
        }
        for (name, a) in &fixed {
            let covered = far_rows.iter().filter(|(_, r)| a.meets(r));
            // A boss is up to 180 px tall and a phone's short stage 236, with
            // a plate at each end. There, and only there, the near plate
            // stands before its lower half (as in the approved reference),
            // and an arm thrown out in a passing pose goes behind a corner.
            let short = is_phone(v) && v.h < 300.0 && matches!(far, Far::Boss { .. });
            let half = l.far.body.y + l.far.body.h / 2.0;
            for (pose, r) in covered {
                let below = *name == "near plate" && r.y > half;
                assert!(
                    short && (below || *pose != Pose::Idle),
                    "{name} {a:?} covers {r:?}, {pose:?}: {what}"
                );
            }
        }
        for tag in p.tags.iter().chain(&p.far_tag) {
            assert!(
                tag.w >= LEAST_TAG,
                "a tag of {} px says nothing: {what}",
                tag.w
            );
        }
        assert_eq!(p.tags.len(), l.near.len());
        if is_phone(v) {
            assert_eq!(p.balloon, None, "{what}");
        } else {
            assert!(
                p.balloon.is_some_and(|b| b.w >= 180.0),
                "{:?}: {what}",
                p.balloon
            );
        }
    });
}

#[test]
fn figures_use_whole_pixels() {
    for css in [2.0, 3.0] {
        for dpr in DPRS {
            let z = whole_zoom(css, dpr);
            assert!(
                (f64::from(z) - css * dpr).abs() <= 0.5,
                "{css} at {dpr}: {z}"
            );
        }
    }
    assert_eq!(whole_zoom(2.0, 0.1), 1, "never nothing");
    assert_eq!(whole_zoom(2.0, 0.0), 1);
    every_stage(|v, _, l, what| {
        for f in l.near.iter().chain([&l.far]) {
            assert!(f.zoom >= 1, "{what}");
            assert_eq!((f.w % f.zoom, f.h % f.zoom), (0, 0), "{what}");
            // What the screens are told is what is drawn.
            let edge = f64::from(f.top) / v.dpr;
            assert!(f.body.y >= edge && f.body.bottom() <= edge + f64::from(f.h) / v.dpr + 0.01);
        }
    });
    // The reference's sizes on a plain screen: far, near.
    let all = bosses();
    let far = Far::Boss {
        id: &all[0].0,
        look: &all[0].1,
    };
    for (size, n, want) in [
        ((1000.0, 520.0), 1, (3, 3)),
        ((1000.0, 429.0), 1, (2, 3)),
        ((1000.0, 380.0), 4, (2, 3)),
        ((390.0, 495.0), 1, (2, 3)),
        ((390.0, 359.0), 1, (2, 2)),
        ((390.0, 495.0), 2, (2, 2)),
    ] {
        let l = laid(view(size, 1.0), &far, n, 0);
        assert_eq!((l.far.zoom, l.near[0].zoom), want, "{size:?} {n}");
    }
}

#[test]
fn odd_sizes_do_not_panic() {
    let all = bosses();
    let fars = [
        Far::Boss {
            id: &all[2].0,
            look: &all[2].1,
        },
        Far::Player(look(0, true)),
    ];
    let odd = [0.0, -5.0, 1.0, 40.0, f64::NAN, f64::INFINITY];
    for far in &fars {
        let body = Body::of(far);
        for w in odd {
            for h in odd {
                for dpr in [1.0, 0.0, -1.0, f64::NAN, f64::INFINITY] {
                    let v = View { w, h, dpr };
                    for n in 1..=4 {
                        let l = layout(v, far, body, &near(n), 7);
                        let sizes = l.places.tags.iter().chain(&l.places.balloon);
                        for a in sizes.chain([&l.places.far_damage]) {
                            let all = [a.x, a.y, a.w, a.h];
                            assert!(all.iter().all(|n| n.is_finite()), "{v:?}: {a:?}");
                            assert!(a.w >= 0.0 && a.h >= 0.0, "{v:?}: {a:?}");
                        }
                    }
                    if h <= 40.0 || w <= 40.0 {
                        room::draw(v, true);
                    }
                }
            }
        }
    }
    assert_eq!(view((0.0, 0.0), 2.0).device(), (0, 0));
    assert_eq!(view((10.0, 10.0), f64::NAN).device(), (10, 10));
}

#[test]
fn between_the_reference_sizes_nothing_breaks() {
    // Every width a window passes through while it is resized.
    let all = bosses();
    let far = Far::Boss {
        id: &all[1].0,
        look: &all[1].1,
    };
    let body = Body::of(&far);
    for w in 320..1600 {
        for h in [260.0, 340.0, 520.0] {
            for n in 1..=4 {
                let v = view((f64::from(w), h), 1.0);
                let l = layout(v, &far, body, &near(n), 0);
                assert!(inside(v, &l.far.body), "{w}×{h}, {n}: {:?}", l.far.body);
                for f in &l.near {
                    assert!(inside(v, &f.body), "{w}×{h}, {n}: {:?}", f.body);
                    assert!(!f.body.meets(&l.places.near_plate), "{w}×{h}, {n}");
                }
                for (i, a) in l.places.tags.iter().enumerate() {
                    assert!(inside(v, a), "{w}×{h}, {n}: {a:?}");
                    assert!(l.near.iter().all(|f| !f.body.meets(a)), "{w}×{h}, {n}");
                    assert!(l.places.tags[..i].iter().all(|b| !b.meets(a)));
                }
            }
        }
    }
}

#[test]
fn the_room_is_the_arenas_wall_over_a_brick_floor() {
    use crate::render::topdown::palette::island;
    let v = view((1000.0, 520.0), 2.0);
    let day = room::draw(v, false);
    let night = room::draw(v, true);
    // One cell is 2 CSS px, 4 of this screen's.
    assert_eq!(room::cell(2.0), 4);
    assert_eq!((day.w, day.h), (500, 260));
    assert_eq!((night.w, night.h), (day.w, day.h));
    let hz = room::horizon(day.h);
    let row = |px: &crate::render::topdown::art::Pixels, y: i32| {
        (0..px.w).map(|x| px.get_buf(x, y)).collect::<Vec<_>>()
    };
    // Drawn everywhere, and darker by night.
    let sum = |px: &crate::render::topdown::art::Pixels| {
        (0..px.h)
            .flat_map(|y| row(px, y))
            .map(|c| c.luma())
            .sum::<f64>()
    };
    assert!((0..day.h).all(|y| row(&day, y).iter().all(|c| c.a == 255)));
    assert!(sum(&night) < sum(&day) * 0.7);
    // The banners hang over the floor's line: their amber is on the wall
    // and nowhere on the floor. The day's veil tints it a little.
    let near = |c: crate::render::color::Rgba| {
        let a = island::ACCENT;
        c.r.abs_diff(a.r) < 16 && c.g.abs_diff(a.g) < 16 && c.b.abs_diff(a.b) < 16
    };
    assert!((0..hz).any(|y| row(&day, y).into_iter().any(near)));
    assert!(!(hz..day.h).any(|y| row(&day, y).into_iter().any(near)));
    // Bricks grow towards the front: joints are further apart lower down.
    let joints = |y: i32| row(&day, y).windows(2).filter(|p| p[0] != p[1]).count();
    assert!(joints(hz + 40) > joints(day.h - 4));
    // A phone's wall has a banner too.
    let phone = room::draw(view((360.0, 236.0), 3.0), false);
    let hz = room::horizon(phone.h);
    assert!((0..hz).any(|y| row(&phone, y).into_iter().any(near)));
}

#[test]
fn an_oval_has_no_tick_at_its_top_or_bottom() {
    // A platform's radii, and the shadow's under a player.
    for (rx, ry) in [(53, 10), (30, 6), (11, 2)] {
        let rows: Vec<_> = oval_rows(rx, ry).collect();
        assert!(rows.iter().all(|r| r.2 > rx / 2), "{rx}x{ry}: {rows:?}");
        // As wide as asked in the middle, and the same above and below it.
        assert!(rows.contains(&(-rx, 0, 2 * rx + 1)));
        assert_eq!(rows.first().map(|r| -r.1), rows.last().map(|r| r.1));
    }
}
