//! The crossing's states, timing and texts, on the host.

use lambdaria_shared::content::{IslandRef, Track};
use lambdaria_shared::lesson::{IslandOutline, Outline, TrackOutline};
use lambdaria_shared::protocol::{PlayerId, RoomKind, RoomName, SailRefusal, ServerMsg};
use lambdaria_shared::world::Place;

use super::*;

fn isl(key: &str) -> IslandRef {
    IslandRef::try_from(key.to_string()).unwrap()
}

fn jvm() -> Place {
    Place::Island(isl("java/jvm"))
}

fn welcome(key: RoomKind, place: Option<IslandRef>) -> ServerMsg {
    ServerMsg::Welcome {
        you: PlayerId(7),
        room: RoomName {
            key,
            n: 1,
            lang: Lang::Pt,
            place,
        },
        players: Vec::new(),
    }
}

fn island_welcome() -> ServerMsg {
    welcome(RoomKind::Island, Some(isl("java/jvm")))
}

fn plaza_welcome() -> ServerMsg {
    welcome(RoomKind::Plaza, None)
}

fn left(id: u32) -> ServerMsg {
    ServerMsg::Left { id: PlayerId(id) }
}

fn outline() -> Outline {
    let island = |key: &str, name: &str| IslandOutline {
        island: isl(key),
        order: 1,
        name: name.to_string(),
        intro: String::new(),
        masters: Vec::new(),
        bosses: Vec::new(),
    };
    Outline {
        version: 1,
        tracks: vec![
            TrackOutline {
                track: Track::Core,
                name: "Núcleo comum".to_string(),
                islands: vec![island("core/networking", "Redes")],
            },
            TrackOutline {
                track: Track::Java,
                name: "Java".to_string(),
                islands: vec![island("java/jvm", "JVM")],
            },
        ],
    }
}

/// A crossing that set sail at `start` from the plaza to the JVM island.
fn sailing(start: f64, reduced: bool) -> Crossing {
    let mut c = Crossing::default();
    c.set_sail(Place::Plaza, jvm(), start, reduced);
    c
}

#[test]
fn crossing_lasts_at_least_crossing_ms() {
    assert_eq!(CROSSING_MS, 4000.0, "one constant, open question 6");
    let start = 1000.0;
    // A fast server: the `Welcome` comes 50 ms after the `Sail`.
    let mut c = sailing(start, false);
    assert!(c.offer(island_welcome(), start + 50.0).is_empty());
    for now in [start + 100.0, start + 2000.0, start + CROSSING_MS - 1.0] {
        assert!(c.tick(now).is_empty(), "still at sea at {now}");
        assert!(c.at_sea());
    }
    assert_eq!(c.percent(start + CROSSING_MS / 2.0), Some(50));
    assert_eq!(c.tick(start + CROSSING_MS), vec![island_welcome()]);
    assert!(!c.at_sea());

    // A slow server: the boat stays at sea (at 100 %) until the answer,
    // which lands at once.
    let mut c = sailing(start, false);
    assert!(c.tick(start + CROSSING_MS + 500.0).is_empty());
    assert_eq!(c.percent(start + CROSSING_MS + 500.0), Some(100));
    let late = start + CROSSING_MS + 800.0;
    assert_eq!(c.offer(island_welcome(), late), vec![island_welcome()]);
    assert!(!c.at_sea());

    // No answer at all: the crossing gives up.
    let mut c = sailing(start, false);
    assert!(c.tick(start + GIVE_UP_MS - 1.0).is_empty());
    assert!(c.at_sea());
    c.tick(start + GIVE_UP_MS);
    assert_eq!(c, Crossing::Ashore);
}

#[test]
fn welcome_held_until_crossing_ends() {
    let start = 0.0;
    let mut c = sailing(start, false);
    // The plaza's last messages still go through: you left it.
    assert_eq!(c.offer(left(3), 10.0), vec![left(3)]);
    // From the island's `Welcome` on, everything waits, in order.
    assert!(c.offer(island_welcome(), 20.0).is_empty());
    assert!(c.offer(left(4), 30.0).is_empty());
    assert!(c.offer(left(5), 40.0).is_empty());
    assert!(c.at_sea());
    assert_eq!(
        c.tick(CROSSING_MS),
        vec![island_welcome(), left(4), left(5)]
    );
    // Then messages go straight through again.
    assert_eq!(c.offer(left(6), CROSSING_MS + 1.0), vec![left(6)]);
}

#[test]
fn refusal_ends_crossing_and_reopens_panel() {
    let mut c = sailing(0.0, false);
    let refused = ServerMsg::SailRefused {
        reason: SailRefusal::SignInToPlay,
    };
    // The refusal comes through at once (the app's `SailRefused` arm opens
    // the dock panel with its reason) and the boat is back at the dock.
    assert_eq!(c.offer(refused.clone(), 120.0), vec![refused]);
    assert_eq!(c, Crossing::Ashore);
    assert_eq!(c.percent(130.0), None);
    assert!(c.arrival(130.0).is_none(), "no arrival band");
}

#[test]
fn arrival_band_text_and_timeout() {
    let mut c = sailing(0.0, false);
    c.offer(island_welcome(), 10.0);
    let landed = CROSSING_MS + 16.0;
    c.tick(landed);
    assert_eq!(c.arrival(landed), Some(&isl("java/jvm")));
    assert!(c.arrival(landed + ARRIVAL_MS - 1.0).is_some());
    assert!(c.arrival(landed + ARRIVAL_MS).is_none(), "about 3 s");
    c.tick(landed + ARRIVAL_MS);
    assert_eq!(c, Crossing::Ashore);

    let o = outline();
    assert_eq!(
        arrival_band(Lang::Pt, &o, &isl("java/jvm")),
        Some(("Ilha JVM".to_string(), "Trilha Java".to_string()))
    );
    assert_eq!(
        arrival_band(Lang::En, &o, &isl("java/jvm")),
        Some(("JVM Island".to_string(), "Java track".to_string()))
    );
    // The core is named by itself, not "Core track".
    assert_eq!(
        arrival_band(Lang::Pt, &o, &isl("core/networking")),
        Some(("Ilha Redes".to_string(), "Núcleo comum".to_string()))
    );
    assert_eq!(arrival_band(Lang::Pt, &o, &isl("java/spring")), None);

    // Back to the plaza: no band.
    let mut c = Crossing::default();
    c.set_sail(jvm(), Place::Plaza, 0.0, false);
    c.offer(plaza_welcome(), 10.0);
    c.tick(CROSSING_MS);
    assert_eq!(c, Crossing::Ashore);

    // The crossing band's texts.
    assert_eq!(heading_to(Lang::Pt, Some(&o), &jvm()), "Rumo à Ilha JVM");
    assert_eq!(
        heading_to(Lang::En, Some(&o), &jvm()),
        "Heading to JVM Island"
    );
    assert_eq!(
        heading_to(Lang::Pt, Some(&o), &Place::Plaza),
        "Rumo à Praça Lambda"
    );
    assert_eq!(route_aria(Lang::Pt, 55), "Travessia: 55 %");
    assert_eq!(route_aria(Lang::En, 55), "Crossing: 55 %");
    for key in NEW_KEYS {
        for lang in [Lang::Pt, Lang::En] {
            assert_ne!(t(lang, key), *key, "{key} missing for {lang:?}");
        }
    }
}

#[test]
fn reduced_motion_is_still() {
    let moving = sailing(0.0, false);
    let still = sailing(0.0, true);
    let times: Vec<f64> = (0..40).map(|i| f64::from(i) * 100.0).collect();
    // With motion: the hull steps up and down one pixel, the sea runs.
    let bobs: Vec<i32> = times.iter().map(|&t| moving.bob(t)).collect();
    assert!(bobs.contains(&-1) && bobs.contains(&1) && bobs.contains(&0));
    assert!(bobs.iter().all(|b| b.abs() <= 1), "1 px in steps");
    assert!(moving.sea_shift(2000.0) > moving.sea_shift(1000.0));
    // The glints drift with the time at sea.
    assert!(moving.glint_clock(2000.0) > moving.glint_clock(1000.0));
    // Reduced: a still boat on a still sea, its glints still too…
    for &t in &times {
        assert_eq!(
            (still.bob(t), still.boat_frame(t), still.sea_shift(t)),
            (0, 0, 0)
        );
        assert_eq!(still.glint_clock(t), 0.0, "still glints at {t}");
    }
    // …for the same time.
    let mut still = still;
    still.offer(island_welcome(), 10.0);
    assert!(still.tick(CROSSING_MS - 1.0).is_empty());
    assert_eq!(still.tick(CROSSING_MS), vec![island_welcome()]);
}

#[test]
fn disconnect_mid_crossing_lands_in_plaza() {
    let mut c = sailing(0.0, false);
    assert!(c.offer(island_welcome(), 50.0).is_empty());
    // The connection drops: the crossing and what it held are forgotten.
    c.disconnected();
    assert_eq!(c, Crossing::Ashore);
    assert!(c.tick(CROSSING_MS).is_empty(), "the island never shows");
    // The reconnect's `Welcome` (the plaza) goes straight through, with no
    // arrival band.
    assert_eq!(c.offer(plaza_welcome(), 900.0), vec![plaza_welcome()]);
    assert!(c.arrival(900.0).is_none());
}
