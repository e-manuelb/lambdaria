//! The world map's rules, on the host: the very pixels and banners the
//! game shows.

use super::*;
use crate::sorting::Dice;

/// A text width rule close to a bold system font: 0.6 of the font size
/// per character.
fn measure(text: &str, font: f64) -> f64 {
    text.chars().count() as f64 * font * 0.6
}

fn names(pt: bool) -> Names {
    let tracks = [
        ("Núcleo comum", "Shared core"),
        ("Java", "Java"),
        ("Kotlin", "Kotlin"),
        ("Python", "Python"),
        ("JavaScript · TypeScript", "JavaScript · TypeScript"),
        ("Go", "Go"),
        ("Rust", "Rust"),
        ("C · C++", "C · C++"),
        ("C#", "C#"),
        ("PHP", "PHP"),
        ("Ruby", "Ruby"),
    ];
    Names {
        tracks: tracks
            .iter()
            .map(|(p, e)| if pt { p } else { e }.to_string())
            .collect(),
        plaza: if pt { "Praça Lambda" } else { "Lambda Plaza" }.to_string(),
        your: Some(if pt { "Sua trilha" } else { "Your track" }.to_string()),
    }
}

/// An account with Java progress: the core's island 1 visited and 2 open,
/// JVM visited and Spring locked, Rust's island 1 open and the rest locked;
/// Java is "your" track.
fn java_progress() -> MapView {
    use Reach::*;
    let mut view = MapView::new(&[
        (Track::Core, vec![Visited, Open, Locked, Locked, Locked]),
        (Track::Java, vec![Visited, Locked]),
        (
            Track::Rust,
            vec![Open, Locked, Locked, Locked, Locked, Locked, Locked, Locked],
        ),
    ]);
    view.mine = vec![Track::Java];
    view
}

fn guest() -> MapView {
    use Reach::*;
    MapView::new(&[
        (Track::Core, vec![Open, Locked, Locked]),
        (Track::Java, vec![Open, Locked]),
        (Track::Rust, vec![Open, Locked, Locked, Locked]),
    ])
}

#[test]
fn layout_is_deterministic() {
    let geo = geometry();
    assert_eq!(geo.islands.len(), 1 + baked::CORE_PIECES + 10 * 8);
    // Every island has land of its own, and the plaza is in the middle.
    for (k, g) in geo.islands.iter().enumerate() {
        assert!(g.max_depth > 0.0, "island {k} has no land");
    }
    assert_eq!(baked::ISLANDS[0].pole, (240, 160));
    assert!(geo.islands[0].land(240, 160));
    // The core's rim is around the plaza, every track's group elsewhere.
    for track in Track::ALL {
        let group = &geo.groups[track_index(track)];
        assert!(!group.edge.is_empty(), "{track:?} has no shallows");
    }
    // The same view draws the same pixels and the same banners, every time.
    let view = java_progress();
    assert_eq!(paint(&view), paint(&view));
    let n = names(true);
    assert_eq!(
        banners(&view, 2, &n, &measure),
        banners(&view, 2, &n, &measure)
    );
    // A fill of a baked shape round-trips its rule: a 2 × 1 box from (1, 1)
    // to (3, 2), and a second ring, which starts again from the grid's
    // corner: one pixel at (0, 0).
    let boxes: &[i16] = &[2, 1, 1, 2, 1, 2, 0, 0, 1, 1];
    let mask = fill_shape(boxes, 4, 3);
    let on: Vec<usize> = (0..12).filter(|i| mask[*i]).collect();
    assert_eq!(on, vec![0, 5, 6]);
}

#[test]
fn one_padlock_per_archipelago() {
    use Reach::*;
    let fresh = MapView::new(
        &Track::ALL
            .iter()
            .map(|t| {
                let mut r = vec![Locked; island_count(*t)];
                r[0] = Open;
                (*t, r)
            })
            .collect::<Vec<_>>(),
    );
    let all_open = MapView::new(
        &Track::ALL
            .iter()
            .map(|t| (*t, vec![Open; island_count(*t)]))
            .collect::<Vec<_>>(),
    );
    for (name, view, expect) in [
        (
            "java progress",
            java_progress(),
            Some(vec![Track::Core, Track::Java, Track::Rust]),
        ),
        (
            "guest",
            guest(),
            Some(vec![Track::Core, Track::Java, Track::Rust]),
        ),
        ("fresh", fresh, Some(Track::ALL.to_vec())),
        ("all open", all_open, Some(Vec::new())),
    ] {
        let pads: Vec<Track> = markers(&view)
            .iter()
            .filter(|m| m.kind == Marker::Padlock)
            .filter_map(|m| m.island.and_then(island_track))
            .collect();
        for track in Track::ALL {
            let n = pads.iter().filter(|t| **t == track).count();
            assert!(n <= 1, "{name}: {track:?} has {n} padlocks");
        }
        if let Some(expect) = expect {
            let mut got = pads.clone();
            got.sort_by_key(|t| track_index(*t));
            assert_eq!(got, expect, "{name}");
        }
    }
    // The padlock is on the island right after the last open one.
    let view = java_progress();
    let spring = island_index(Track::Java, 1).unwrap();
    assert_eq!(view.looks[spring], Look::Locked);
    assert!(
        markers(&view)
            .iter()
            .any(|m| m.kind == Marker::Padlock && m.island == Some(spring))
    );
}

#[test]
fn further_islands_are_silhouettes() {
    let view = java_progress();
    let rust_3 = island_index(Track::Rust, 2).unwrap();
    let rust_8 = island_index(Track::Rust, 7).unwrap();
    for (k, look) in view.looks.iter().enumerate().take(rust_8 + 1).skip(rust_3) {
        assert_eq!(*look, Look::Far, "Rust island {k}");
    }
    // Islands not in the content yet are dotted ("Coming soon").
    let java_3 = island_index(Track::Java, 2).unwrap();
    assert_eq!(view.looks[java_3], Look::Planned);
    // A silhouette's land is only the dim blues: no sand, no ground, no
    // houses; and no padlock on it.
    let silhouette = [0x2f5d82, 0x4f80a4, 0x8aaec4, 0xc4dce6, 0xa9c8d8].map(Rgba::hex);
    let px = paint(&view);
    let geo = geometry();
    let marks = markers(&view);
    for (k, g) in geo.islands.iter().enumerate().take(rust_8 + 1).skip(rust_3) {
        let (a, b, c, d) = g.bounds;
        let covered = |x: i32, y: i32| {
            marks
                .iter()
                .any(|m| x >= m.x && x < m.x + 9 && y >= m.y && y < m.y + 10)
        };
        let mut seen = 0;
        for y in b..=d {
            for x in a..=c {
                if g.land(x, y) && !covered(x, y) {
                    let col = px.get(x, y);
                    assert!(
                        silhouette.contains(&col),
                        "island {k} at ({x}, {y}): {col:?}"
                    );
                    seen += 1;
                }
            }
        }
        assert!(seen > 0);
        assert!(!marks.iter().any(|m| m.island == Some(k)));
    }
    // The open island of the same track is in colour: its biome's beach,
    // ground or slopes.
    let rust_1 = island_index(Track::Rust, 0).unwrap();
    let g = &geo.islands[rust_1];
    let (a, b, c, d) = g.bounds;
    let rust = biome(Track::Rust);
    let beach = [rust.sand, rust.sand.shade(-0.12), rust.sand.shade(0.1)];
    let coloured = (b..=d).any(|y| (a..=c).any(|x| g.land(x, y) && beach.contains(&px.get(x, y))));
    assert!(coloured, "the open Rust island shows its beach");
}

#[test]
fn every_track_has_a_biome_rule() {
    let all: Vec<Biome> = Track::ALL.iter().map(|t| biome(*t)).collect();
    for (track, b) in Track::ALL.iter().zip(&all) {
        assert!(
            !b.details.is_empty(),
            "{track:?} has nothing on its islands"
        );
        assert_ne!(b.ground, b.roof, "{track:?}");
    }
    // No two tracks look the same: ground, roof and details together differ.
    for i in 0..all.len() {
        for j in i + 1..all.len() {
            let (a, b) = (&all[i], &all[j]);
            assert!(
                (a.ground, a.roof, a.details) != (b.ground, b.roof, b.details),
                "{:?} and {:?} share a biome",
                Track::ALL[i],
                Track::ALL[j]
            );
        }
    }
    // And each track's frame colour is its own.
    for i in 0..Track::ALL.len() {
        for j in i + 1..Track::ALL.len() {
            assert_ne!(tint(Track::ALL[i]), tint(Track::ALL[j]));
        }
    }
}

#[test]
fn ruby_tint_differs_from_every_other() {
    // The approved reference's crimson rose, not Rust's orange red.
    assert_eq!(tint(Track::Ruby), Rgba::hex(0xe0407e));
    for track in Track::ALL.into_iter().filter(|t| *t != Track::Ruby) {
        assert_ne!(tint(track), tint(Track::Ruby), "{track:?}");
    }
}

#[test]
fn ruby_biome_is_red_sandstone_and_hot_springs() {
    let b = biome(Track::Ruby);
    assert_eq!(b.ground, Rgba::hex(0xb4623e));
    assert_eq!(b.sand, Rgba::hex(0xecc8a0));
    assert_eq!(b.shore, None);
    assert!(b.cliff);
    assert_eq!(b.details, &[Detail::Spring, Detail::House, Detail::Spring]);
    assert_eq!(
        b.cliff_colors,
        Some([Rgba::hex(0x5e2620), Rgba::hex(0x84402e)])
    );
    assert!(b.upland.is_some());
    // Every other track keeps the shared cliff and upland colours.
    for track in Track::ALL.into_iter().filter(|t| *t != Track::Ruby) {
        assert_eq!(biome(track).cliff_colors, None, "{track:?}");
        assert_eq!(biome(track).upland, None, "{track:?}");
    }
}

#[test]
fn ruby_big_island_has_a_spot_per_detail() {
    // The bake gave Swift's big island two spots; Ruby's three details get
    // the third from the prototype, and the baked two stay first.
    let k = island_index(Track::Ruby, 0).unwrap();
    let spots = island_spots(k);
    assert_eq!(spots.len(), biome(Track::Ruby).details.len());
    assert_eq!(&spots[..2], baked::ISLANDS[k].spots);
    // Every other island draws its baked spots.
    for (j, island) in baked::ISLANDS.iter().enumerate() {
        if j != k {
            assert_eq!(island_spots(j), island.spots, "island {j}");
        }
    }
}

#[test]
fn labels_do_not_overlap() {
    for pt in [true, false] {
        for view in [java_progress(), guest()] {
            for z in [1, 2] {
                let n = names(pt);
                let placed = banners(&view, z, &n, &measure);
                // Every track has its banner; the plaza's name only at 2×.
                let tracks = placed.iter().filter(|b| !b.small).count();
                assert_eq!(tracks, Track::ALL.len(), "pt={pt} z={z}");
                assert_eq!(placed.iter().any(|b| b.small), z >= 2);
                for (i, a) in placed.iter().enumerate() {
                    let o = a.outer();
                    assert!(o.0 >= 0 && o.1 >= 0, "{} off the map", a.text);
                    assert!(
                        o.0 + o.2 <= MAP_W * z && o.1 + o.3 <= MAP_H * z,
                        "{}",
                        a.text
                    );
                    for b in &placed[i + 1..] {
                        assert!(
                            !overlaps(o, b.outer()),
                            "pt={pt} z={z}: {} over {}",
                            a.text,
                            b.text
                        );
                    }
                }
            }
        }
    }
    // Your track's banner is gold and says so.
    let placed = banners(&java_progress(), 2, &names(false), &measure);
    let java = placed.iter().find(|b| b.text == "Java").unwrap();
    assert_eq!(java.frame, GOLD);
    assert_eq!(java.sub.as_deref(), Some("Your track"));
    let go = placed.iter().find(|b| b.text == "Go").unwrap();
    assert_eq!(go.frame, tint(Track::Go));
    assert_eq!(go.sub, None);
}

/// `styles/tokens.css` is where the interface's colours are, and its pairs
/// are checked there (`token_pairs_meet_contrast` in src/theme.rs). The map
/// has a copy: a token that changes must change here too.
#[test]
fn names_wear_the_colours_of_the_theme() {
    let css = crate::css::rules(&crate::css::read("styles/tokens.css"));
    for (theme, name) in [(Theme::Light, "light"), (Theme::Night, "night")] {
        let colours = LabelColours::of(theme);
        for (token, colour) in [
            ("--bg", colours.plate),
            ("--edge", colours.edge),
            ("--text", colours.text),
            ("--pri", colours.badge),
            ("--on-pri", colours.badge_text),
        ] {
            let selector = format!("[data-theme=\"{name}\"]");
            let value = crate::css::value(&css, "", &selector, token);
            assert_eq!(value, Some(colour.css_hex().as_str()), "{name} {token}");
        }
    }
}

/// The plate and the badge as painted, not only as chosen.
#[test]
fn a_name_is_painted_in_the_colours_of_the_theme() {
    let placed = banners(&java_progress(), 2, &names(false), &measure);
    let java = placed.iter().find(|b| b.text == "Java").unwrap();
    for theme in [Theme::Light, Theme::Night] {
        let colours = LabelColours::of(theme);
        let (w, h) = (java.w + 20, java.h + 20);
        let mut px = Pixels::new(w, h, (0, 0));
        java.paint(&mut px, &colours, 10, 10);
        let at = |x: i32, y: i32| px.get(x, y);
        assert_eq!(at(9, 14), GOLD, "the frame stays the track's");
        assert_eq!(at(10, 14), colours.edge);
        assert_eq!(at(12, 14), colours.plate);
        assert_eq!(at(java.sub_x(10), 10 + java.h / 2), colours.badge);
    }
}

/// How far each island near the boat is from it: the shortest straight
/// line from one of its painted pixels to that island's land, by island.
fn boat_distances(at: (i32, i32)) -> Vec<(usize, f32)> {
    let geo = geometry();
    let boat: Vec<(i32, i32)> = boat_pixels()
        .iter()
        .map(|(x, y)| (at.0 + x, at.1 + y))
        .collect();
    let mut near: Vec<(usize, f32)> = Vec::new();
    let r = 20;
    for my in at.1 - r..at.1 + 8 + r {
        for mx in at.0 - r..at.0 + 9 + r {
            if !(0..MAP_W).contains(&mx) || !(0..MAP_H).contains(&my) {
                continue;
            }
            let k = geo.own[(my * MAP_W + mx) as usize];
            if k < 0 {
                continue;
            }
            let d = boat
                .iter()
                .map(|(bx, by)| ((bx - mx) as f32).hypot((by - my) as f32))
                .fold(f32::MAX, f32::min);
            match near.iter_mut().find(|(j, _)| *j == k as usize) {
                Some((_, best)) => *best = best.min(d),
                None => near.push((k as usize, d)),
            }
        }
    }
    near.sort_by(|a, b| a.1.total_cmp(&b.1));
    near
}

#[test]
fn you_are_here_follows_place() {
    let boat = |view: &MapView| {
        let m = markers(view);
        let boats: Vec<&Placed> = m.iter().filter(|m| m.kind == Marker::Boat).collect();
        assert_eq!(boats.len(), 1, "one boat");
        (boats[0].x, boats[0].y)
    };
    let mut view = java_progress();
    assert_eq!(boat(&view), baked::DOCK, "at the plaza: the dock");
    // On every island, the boat sits against that island's own land: at
    // most 4 pixels from it, never on it, and no other island is closer.
    let mut seen = Vec::new();
    for k in 0..baked::ISLANDS.len() {
        view.here = Here::Island(k);
        let at = boat(&view);
        let near = boat_distances(at);
        let own = near.iter().find(|(j, _)| *j == k).map(|(_, d)| *d);
        assert!(
            own.is_some_and(|d| d > 0.0 && d <= 4.0),
            "island {k}: the boat at {at:?} is {own:?} px from its land (nearest {near:?})"
        );
        assert_eq!(
            near[0].0, k,
            "island {k}: the boat at {at:?} is nearer island {} ({near:?})",
            near[0].0
        );
        seen.push(at);
    }
    // Another island, another place; and the picture changes with it.
    let jvm = island_index(Track::Java, 0).unwrap();
    let networking = island_index(Track::Core, 0).unwrap();
    assert_ne!(seen[jvm], seen[networking]);
    view.here = Here::Island(jvm);
    let mut there = view.clone();
    there.here = Here::Island(networking);
    assert_ne!(paint(&there), paint(&view));
}

#[test]
fn core_has_twelve_rim_pieces() {
    // The core's rim is cut into 12 pieces (core Linux Task 2), and the
    // map draws one island per piece.
    assert_eq!(baked::CORE_PIECES, 12);
    assert_eq!(island_count(Track::Core), 12);
    let rim: Vec<&BakedIsland> = baked::ISLANDS
        .iter()
        .filter(|i| i.track == Track::Core && !i.plaza)
        .collect();
    assert_eq!(rim.len(), 12);
    assert!(rim.iter().all(|i| i.relief == Relief::Rim));
    // The pieces come right after the plaza, and a bridge joins the plaza
    // to piece 1 and each piece k to piece k + 1.
    for i in 0..12 {
        let k = island_index(Track::Core, i).unwrap();
        assert_eq!(k, 1 + i);
        assert_eq!(baked::ISLANDS[k].track, Track::Core);
        assert!(!baked::ISLANDS[k].plaza);
        assert!(
            baked::LINKS
                .iter()
                .any(|l| l.from == k - 1 && l.to == k && l.kind == LinkKind::Bridge),
            "no bridge into core piece {}",
            i + 1
        );
    }
    assert_eq!(island_index(Track::Core, 12), None);
}

#[test]
fn island_indexes_do_not_collide() {
    // Book ch. 8 (hash maps): a `HashSet` holds each index once, so
    // `insert` returning false means two islands share a baked index.
    let mut seen = std::collections::HashSet::new();
    for track in Track::ALL {
        for i in 0..island_count(track) {
            let k = island_index(track, i).unwrap();
            assert!(k < baked::ISLANDS.len(), "{track:?} {i}: {k} out of range");
            assert_eq!(baked::ISLANDS[k].track, track, "{track:?} {i}: index {k}");
            assert!(!baked::ISLANDS[k].plaza, "{track:?} {i} is the plaza");
            assert!(seen.insert(k), "{track:?} {i}: index {k} used twice");
        }
        assert_eq!(island_index(track, island_count(track)), None);
    }
    // Every baked island but the plaza belongs to exactly one track's slot.
    assert_eq!(seen.len(), baked::ISLANDS.len() - 1);
}

#[test]
fn boat_spots_are_in_the_same_order_as_the_standard_sort() {
    let mut dice = Dice(822);
    for _ in 0..300 {
        // A small square, so many spots are equally far from the anchor.
        let spots: Vec<(i32, i32)> = (0..dice.roll(0, 90))
            .map(|_| (dice.roll(0, 9), dice.roll(0, 9)))
            .collect();
        let anchor = (dice.roll(-2, 11), dice.roll(-2, 11));
        let mut expected = spots.clone();
        expected.sort_by_key(|(x, y)| ((x - anchor.0).pow(2) + (y - anchor.1).pow(2), *y, *x));
        assert_eq!(nearest_first(spots, anchor), expected);
    }
}
