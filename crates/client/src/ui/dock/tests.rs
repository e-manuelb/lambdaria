//! The dock panel's rules and the boat, on the host.

use lambdaria_shared::content::{BossId, IslandRef, MasterId, Track};
use lambdaria_shared::lesson::{BossOutline, IslandOutline, MasterOutline, Outline, TrackOutline};
use lambdaria_shared::map::{TilePos, plaza};
use lambdaria_shared::progress::{ChapterProgress, Progress};
use lambdaria_shared::world::Visitor;

use super::*;
use crate::css;
use crate::visited::Visited;

fn m(id: &str) -> MasterId {
    MasterId::new(id).unwrap()
}

fn isl(key: &str) -> IslandRef {
    IslandRef::try_from(key.to_string()).unwrap()
}

fn master(id: &str) -> MasterOutline {
    MasterOutline {
        id: m(id),
        title: id.to_string(),
        track_titles: Default::default(),
        npc: id.to_string(),
        npc_look: None,
        required_chapters: 1,
        has_extra: false,
        techniques: Vec::new(),
    }
}

fn boss(id: &str, requires: &str) -> BossOutline {
    BossOutline {
        id: BossId::new(id).unwrap(),
        name: format!("Boss {id}"),
        requires: vec![m(requires)],
        requires_bosses: Vec::new(),
    }
}

fn island(key: &str, order: u16, name: &str, master_id: &str, boss_id: &str) -> IslandOutline {
    IslandOutline {
        island: isl(key),
        order,
        name: name.to_string(),
        intro: String::new(),
        masters: vec![master(master_id)],
        bosses: vec![boss(boss_id, master_id)],
    }
}

/// The core (networking, data), Java (JVM, Spring), Rust (fundamentals)
/// and Go without islands, in an order unlike the panel's.
fn outline() -> Outline {
    let core = TrackOutline {
        track: Track::Core,
        name: "Core".to_string(),
        islands: vec![
            island("core/networking", 1, "Networking", "rtt", "lag"),
            island("core/data", 2, "Data", "sql", "deadlock"),
        ],
    };
    let java = TrackOutline {
        track: Track::Java,
        name: "Java".to_string(),
        islands: vec![
            island("java/spring", 2, "Spring", "beans", "bean-ghost"),
            island("java/jvm", 1, "JVM", "heap", "jvm-golem"),
        ],
    };
    let rust = TrackOutline {
        track: Track::Rust,
        name: "Rust".to_string(),
        islands: vec![island(
            "rust/fundamentals",
            1,
            "Fundamentals",
            "borrow",
            "compiler-gate",
        )],
    };
    let go = TrackOutline {
        track: Track::Go,
        name: "Go".to_string(),
        islands: Vec::new(),
    };
    Outline {
        version: 1,
        tracks: vec![rust, go, java, core],
    }
}

fn done(progress: &mut Progress, id: &str) {
    progress.chapters.insert(
        m(id),
        ChapterProgress {
            required_done: 1,
            extra_done: false,
        },
    );
}

fn track(outline: &Outline, which: Track) -> &TrackOutline {
    outline.tracks.iter().find(|t| t.track == which).unwrap()
}

fn tile(x: u16, y: u16) -> TilePos {
    TilePos { x, y }
}

#[test]
fn tabs_core_then_own_then_other() {
    let outline = outline();
    let mut progress = Progress::default();
    // An account whose track is Java, with no progress: core, Java, other.
    let yours = your_tracks(&outline, &progress, Some(Track::Java), false);
    assert_eq!(yours, vec![Track::Java]);
    let shown = tabs(&outline, &yours, Tab::Track(Track::Core));
    assert_eq!(
        shown,
        vec![
            TabView {
                tab: Tab::Track(Track::Core),
                yours: false
            },
            TabView {
                tab: Tab::Track(Track::Java),
                yours: true
            },
            TabView {
                tab: Tab::Other,
                yours: false
            },
        ]
    );
    // Progress in Rust makes it one of yours too, after Java (the outline
    // has Rust first: yours keep the account's track first).
    done(&mut progress, "borrow");
    let yours = your_tracks(&outline, &progress, Some(Track::Java), false);
    assert_eq!(yours, vec![Track::Java, Track::Rust]);
    // "Other tracks" lists the language tracks with islands that are not
    // yours; the core and Go (no islands) are not there.
    let others: Vec<Track> = other_tracks(&outline, &[Track::Java])
        .iter()
        .map(|t| t.track)
        .collect();
    assert_eq!(others, vec![Track::Rust]);
    // A track opened from "Other tracks" gets a tab of its own, before
    // "Other tracks", not marked as yours.
    let shown = tabs(&outline, &[Track::Java], Tab::Track(Track::Rust));
    let order: Vec<(Tab, bool)> = shown.iter().map(|t| (t.tab, t.yours)).collect();
    assert_eq!(
        order,
        vec![
            (Tab::Track(Track::Core), false),
            (Tab::Track(Track::Java), true),
            (Tab::Track(Track::Rust), false),
            (Tab::Other, false),
        ]
    );
    // A guest has no track of its own, whatever it played.
    assert!(your_tracks(&outline, &progress, None, true).is_empty());
    let shown = tabs(&outline, &[], Tab::Track(Track::Core));
    assert_eq!(shown.len(), 2, "core and other: {shown:?}");
}

#[test]
fn island_states_from_progress() {
    let outline = outline();
    let java = track(&outline, Track::Java);
    let mut progress = Progress::default();
    let mut visited = Visited::default();
    let rows = island_rows(&outline, java, &progress, Visitor::Account, &visited);
    // In order, whatever the outline's order.
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0].island, isl("java/jvm"));
    assert_eq!(rows[0].state, IslandState::Open);
    assert_eq!(
        rows[1].state,
        IslandState::Locked {
            before: "JVM".to_string()
        }
    );
    assert_eq!(rows[1].name, "Spring");
    // Sailed to from this browser: "Visited".
    visited.add(isl("java/jvm"));
    let rows = island_rows(&outline, java, &progress, Visitor::Account, &visited);
    assert_eq!(rows[0].state, IslandState::Visited);
    // The JVM boss beaten: Spring opens, on the generic island (M4 Task
    // 17), so it is open to sail to.
    progress.bosses.insert(BossId::new("jvm-golem").unwrap());
    let rows = island_rows(&outline, java, &progress, Visitor::Account, &visited);
    assert_eq!(rows[1].state, IslandState::Open);
    assert!(rows[0].state.sailable() && rows[1].state.sailable());
    // The core's first island is open too; its second waits for the first.
    let core = track(&outline, Track::Core);
    let rows = island_rows(&outline, core, &progress, Visitor::Account, &visited);
    assert_eq!(rows[0].state, IslandState::Open);
    assert_eq!(
        rows[1].state,
        IslandState::Locked {
            before: "Networking".to_string()
        }
    );
}

#[test]
fn guest_sees_sign_in_beyond_first() {
    let outline = outline();
    let java = track(&outline, Track::Java);
    let mut progress = Progress::default();
    // Even with the JVM boss beaten (a receipt), a guest plays only the
    // first island of each track.
    progress.bosses.insert(BossId::new("jvm-golem").unwrap());
    let rows = island_rows(
        &outline,
        java,
        &progress,
        Visitor::Guest,
        &Visited::default(),
    );
    assert_eq!(rows[0].state, IslandState::Open);
    assert_eq!(rows[1].state, IslandState::SignIn);
    let core = track(&outline, Track::Core);
    let rows = island_rows(
        &outline,
        core,
        &progress,
        Visitor::Guest,
        &Visited::default(),
    );
    assert_eq!(rows[1].state, IslandState::SignIn);
}

#[test]
fn planned_count_to_eight() {
    let outline = outline();
    assert_eq!(planned_count(track(&outline, Track::Java)), 6);
    assert_eq!(planned_count(track(&outline, Track::Rust)), 7);
    assert_eq!(planned_count(track(&outline, Track::Go)), 8);
    // The core has more islands than a track's curriculum: none planned.
    let mut big = track(&outline, Track::Core).clone();
    let first = big.islands[0].clone();
    big.islands = (0..11).map(|_| first.clone()).collect();
    assert_eq!(planned_count(&big), 0);
    assert_eq!(CURRICULUM, 8);
}

#[test]
fn sail_disabled_on_locked_pick() {
    let outline = outline();
    let java = track(&outline, Track::Java);
    let progress = Progress::default();
    let rows = island_rows(
        &outline,
        java,
        &progress,
        Visitor::Account,
        &Visited::default(),
    );
    // The default pick is the first island one may sail to.
    assert_eq!(default_pick(&rows), Some(isl("java/jvm")));
    assert!(can_sail(&rows, Some(&isl("java/jvm"))));
    // A locked island, an island of another tab, or no pick: no sail.
    assert!(!can_sail(&rows, Some(&isl("java/spring"))));
    assert!(!can_sail(&rows, Some(&isl("core/networking"))));
    assert!(!can_sail(&rows, None));
    // In the core, the first island is the default pick.
    let core = track(&outline, Track::Core);
    let rows = island_rows(
        &outline,
        core,
        &progress,
        Visitor::Account,
        &Visited::default(),
    );
    assert_eq!(default_pick(&rows), Some(isl("core/networking")));
}

#[test]
fn boat_click_walks_then_opens_panel() {
    let map = plaza();
    let front = tile(20, 36);
    // The boat's hull and the mast above it are the target; the water
    // beside it is not.
    assert_eq!(boat_at(map, tile(22, 36)), Some(front));
    assert_eq!(boat_at(map, tile(24, 37)), Some(front));
    assert_eq!(
        boat_at(map, tile(23, 35)),
        Some(front),
        "the cabin and mast"
    );
    assert_eq!(boat_at(map, tile(26, 36)), None);
    assert_eq!(boat_at(map, tile(20, 36)), None, "the pier is not the boat");
    // From the plaza, a tap on the boat walks to its front tile on the
    // pier.
    let from = tile(20, 31);
    let BoatTap::Walk(path) = plan_boat_tap(map, from, from, front) else {
        panic!("a walk to the boat");
    };
    assert_eq!(path.last(), Some(&front));
    // The panel opens when the walk is over, once.
    let mut watch = DockWatch::default();
    assert!(!watch.arrive(map, front, false), "still walking");
    assert!(watch.arrive(map, front, true), "arrived: open");
    assert!(!watch.arrive(map, front, true), "only once per stay");
    // Already there: the tap opens it at once.
    assert_eq!(plan_boat_tap(map, front, front, front), BoatTap::Here);
    // Walking off and back onto the front tile opens it again, without
    // a tap.
    assert!(!watch.arrive(map, tile(20, 35), true));
    assert!(watch.arrive(map, front, true));
    // Landing on the front tile (a `Welcome`) does not open it.
    let mut watch = DockWatch::default();
    watch.landed(Some(front));
    assert!(!watch.arrive(map, front, true));
}

#[test]
fn the_boat_hint_waits_for_a_walk_after_landing() {
    let map = plaza();
    let (landing, pier) = (tile(20, 31), tile(20, 35));
    let mut watch = DockWatch::default();
    assert!(watch.hint_shown(), "walked to the dock: the hint shows");
    // Right after landing by the boat, no hint over the player.
    watch.landed(Some(landing));
    watch.arrive(map, landing, true);
    assert!(!watch.hint_shown(), "just landed");
    // Any walk of the player's own brings it back, there and on return.
    watch.arrive(map, pier, false);
    assert!(watch.hint_shown());
    watch.arrive(map, landing, true);
    assert!(watch.hint_shown());
}

#[test]
fn the_island_you_are_on_cannot_be_picked() {
    let outline = outline();
    let java = track(&outline, Track::Java);
    let progress = Progress::default();
    let mut visited = Visited::default();
    visited.add(isl("java/jvm"));
    let mut rows = island_rows(&outline, java, &progress, Visitor::Account, &visited);
    assert_eq!(rows[0].state, IslandState::Visited);
    // On JVM: its row says "You are here", and one cannot sail to it.
    mark_here(&mut rows, Some(&isl("java/jvm")));
    assert_eq!(rows[0].state, IslandState::Here);
    assert!(!rows[0].state.sailable());
    assert!(!can_sail(&rows, Some(&isl("java/jvm"))));
    assert_eq!(default_pick(&rows), None, "nothing else is open");
    // The other rows keep their states; at the plaza nothing changes.
    assert!(matches!(rows[1].state, IslandState::Locked { .. }));
    let mut at_plaza = island_rows(&outline, java, &progress, Visitor::Account, &visited);
    mark_here(&mut at_plaza, None);
    assert_eq!(at_plaza[0].state, IslandState::Visited);
    // A locked island is never "here" (one cannot stand on it).
    let mut locked = island_rows(&outline, java, &progress, Visitor::Account, &visited);
    mark_here(&mut locked, Some(&isl("java/spring")));
    assert!(matches!(locked[1].state, IslandState::Locked { .. }));
    // The row as drawn: disabled, "You are here", and no handler to pick it.
    let pick = RwSignal::new(None);
    let on_pick = Callback::new(move |island| pick.set(Some(island)));
    let sign_in = Callback::new(|()| ());
    for (lang, here) in [(Lang::Pt, "Você está aqui"), (Lang::En, "You are here")] {
        let html = island_row(lang, &rows[0], pick.into(), on_pick, sign_in).to_html();
        assert!(html.contains(r#"aria-disabled="true""#), "{html}");
        assert!(html.contains("dk-isl here"), "{html}");
        assert!(html.contains(here), "{lang:?}: {html}");
        assert!(!html.contains("aria-pressed"), "not a pick: {html}");
    }
    assert_eq!(pick.get_untracked(), None);
}

#[test]
fn quick_return_shows_on_an_island_and_sails_to_the_plaza() {
    let jvm = isl("java/jvm");
    let waiting = RwSignal::new(false);
    let sailed = RwSignal::new(None);
    let sail = Callback::new(move |place: Place| sailed.set(Some(place)));
    for (lang, label) in [(Lang::Pt, "Volta rápida"), (Lang::En, "Quick return")] {
        let button = home_button(lang, Some(&jvm), waiting, sail).expect("the button");
        let html = button.to_html();
        assert!(html.contains(label), "{lang:?}: {html}");
        assert!(home_button(lang, None, waiting, sail).is_none(), "{lang:?}");
    }
    // Nothing sails before the press, and the press goes to the plaza.
    let go_home = quick_return(Some(&jvm), sail).expect("a way home");
    assert_eq!(sailed.get_untracked(), None);
    go_home.run(());
    assert_eq!(sailed.get_untracked(), Some(Place::Plaza));
}

/// The list and the map scroll between the tabs and the footer; in a window
/// too low even for that, all inside the panel does. The panel itself never
/// scrolls: its outline and its background would leave with the content.
#[test]
fn what_does_not_fit_scrolls() {
    let rules = css::rules(&css::read("styles/dock.css"));
    for panel in [".dock > div", ".wm > div"] {
        let limit = css::value(&rules, "", panel, "max-height").unwrap();
        assert!(limit.contains("100dvh"), "{panel}: {limit}");
        for rule in css::rules_for(&rules, panel) {
            assert_eq!(rule.value("overflow"), None, "{panel} in {:?}", rule.at);
        }
    }
    // The boxes inside may shrink, and nothing takes away the scrolling that
    // `ui-scroll` gives them.
    for inner in [".dk-in", ".wm > div > .wm-in"] {
        assert_eq!(css::value(&rules, "", inner, "min-height"), Some("0"));
        assert_eq!(css::value(&rules, "", inner, "overflow"), None);
    }
    // The list scrolls at every size, and keeps a height one can use.
    let list = ".dock [role=\"tabpanel\"]";
    assert_eq!(css::value(&rules, "", list, "overflow"), Some("auto"));
    assert_eq!(css::value(&rules, "", list, "min-height"), Some("96px"));
    for rule in css::rules_for(&rules, list) {
        assert!(rule.at.is_empty(), "the list changes in {}", rule.at);
    }
    let parts = css::rules(&css::read("styles/parts.css"));
    let scroll = css::value(&parts, "", ".ui-scroll", "overflow");
    assert_eq!(scroll, Some("auto"));
}

#[test]
fn a_row_says_its_state_in_words() {
    // Never by the colour alone: the chosen island is `aria-pressed` and
    // says how long the trip is, and a locked one says what opens it.
    let outline = outline();
    let java = track(&outline, Track::Java);
    let progress = Progress::default();
    let rows = island_rows(
        &outline,
        java,
        &progress,
        Visitor::Account,
        &Visited::default(),
    );
    let on_pick = Callback::new(|_| ());
    let sign_in = Callback::new(|()| ());
    let html = |row: &IslandRow, pick: Option<IslandRef>| {
        island_row(Lang::En, row, Signal::stored(pick), on_pick, sign_in).to_html()
    };
    let trip = "s crossing";
    let chosen = html(&rows[0], Some(isl("java/jvm")));
    assert!(chosen.contains(r#"aria-pressed="true""#), "{chosen}");
    assert!(chosen.contains(trip), "{chosen}");
    let open = html(&rows[0], None);
    assert!(open.contains(r#"aria-pressed="false""#), "{open}");
    assert!(open.contains("Open") && !open.contains(trip), "{open}");
    let locked = html(&rows[1], None);
    assert!(locked.contains(r#"aria-disabled="true""#), "{locked}");
    assert!(locked.contains("Locked"), "{locked}");
    assert!(locked.contains("Beat the boss of"), "{locked}");
    assert!(!locked.contains("aria-pressed"), "not a pick: {locked}");
}

#[test]
fn a_tab_is_named_after_its_track() {
    let outline = outline();
    let name = |tab: Tab, yours: bool, mine: Option<Track>| {
        tab_name(Lang::En, &outline, &TabView { tab, yours }, mine)
    };
    // The account's own track is "Your track", as in the lesson catalog;
    // another one with progress keeps its name, so two tabs never read
    // the same.
    let mine = Some(Track::Java);
    assert_eq!(name(Tab::Track(Track::Java), true, mine), "Your track");
    assert_eq!(name(Tab::Track(Track::Rust), true, mine), "Rust");
    assert_eq!(name(Tab::Track(Track::Rust), false, None), "Rust");
    assert_eq!(name(Tab::Other, false, mine), "Other tracks");
}

#[test]
fn every_new_key_in_pt_and_en() {
    // The panel, the boat hint, the ferryman's tag and every refusal.
    assert!(NEW_KEYS.len() >= 20, "{} keys", NEW_KEYS.len());
    for key in NEW_KEYS {
        for lang in [crate::i18n::Lang::Pt, crate::i18n::Lang::En] {
            assert_ne!(
                crate::i18n::t(lang, key),
                *key,
                "{key} missing for {lang:?}"
            );
        }
    }
}

#[test]
fn osm_credit_visible_in_legend_and_panel() {
    use super::map::{CREDIT_KEY, DockMap, DockMapProps, WholeMap, WholeMapProps, map_names};
    use crate::i18n::Lang;
    use crate::render::worldmap::MapView;
    // The map is drawn from OpenStreetMap coastlines (ODbL): its credit is
    // under the panel's map and under the whole map. Both views are
    // rendered to HTML and must show it.
    let outline = outline();
    for (lang, credit) in [
        (Lang::En, "© OpenStreetMap contributors"),
        (Lang::Pt, "© Contribuidores do OpenStreetMap"),
    ] {
        assert_eq!(crate::i18n::t(lang, CREDIT_KEY), credit);
        let view = MapView::new(&[]);
        let names = map_names(lang, &outline, false);
        // Called as plain functions (not `view! { <DockMap /> }`), so no
        // spread attributes come along: those only render to HTML on a
        // server build.
        let pane = DockMap(DockMapProps {
            lang,
            view: Signal::stored(view.clone()),
            names: names.clone(),
            theme: Signal::stored(Theme::Light),
            open_whole: Callback::new(|_| ()),
        })
        .to_html();
        let whole = WholeMap(WholeMapProps {
            lang,
            view: Signal::stored(view),
            names,
            theme: Signal::stored(Theme::Light),
            close: Callback::new(|_| ()),
        })
        .to_html();
        assert!(
            pane.contains(credit),
            "{lang:?}: no credit in the pane: {pane}"
        );
        assert!(whole.contains("class=\"wm-in ui-scroll\""), "{whole}");
        assert!(
            whole.contains(credit),
            "{lang:?}: no credit under the whole map: {whole}"
        );
    }
    // And every other key the map adds is in both languages.
    for key in super::map::NEW_KEYS {
        for lang in [Lang::Pt, Lang::En] {
            assert_ne!(
                crate::i18n::t(lang, key),
                *key,
                "{key} missing for {lang:?}"
            );
        }
    }
}

#[test]
fn map_follows_the_panel_rules() {
    use super::map::{here_on_map, map_island, map_reach};
    use crate::render::worldmap::{Here, Reach, island_index};
    let outline = outline();
    let mut progress = Progress::default();
    done(&mut progress, "heap");
    let visited = Visited::default();
    let reach = map_reach(&outline, &progress, Visitor::Account, &visited);
    let of = |which: Track| reach.iter().find(|(t, _)| *t == which).unwrap().1.clone();
    // JVM is open (and has its map), Spring waits for JVM's boss; Go has
    // no islands yet, so the map draws all of its as coming soon.
    assert_eq!(of(Track::Java), vec![Reach::Open, Reach::Locked]);
    assert!(of(Track::Go).is_empty());
    // A guest's second island is locked on the map too.
    let guest = map_reach(&outline, &progress, Visitor::Guest, &visited);
    let core = &guest.iter().find(|(t, _)| *t == Track::Core).unwrap().1;
    assert_eq!(core[1], Reach::Locked);
    // Islands land on the map in the content's order, whatever the list's.
    assert_eq!(
        map_island(&outline, &isl("java/jvm")),
        island_index(Track::Java, 0)
    );
    assert_eq!(
        map_island(&outline, &isl("java/spring")),
        island_index(Track::Java, 1)
    );
    assert_eq!(here_on_map(&outline, None), Here::Plaza);
    assert_eq!(
        here_on_map(&outline, Some(&isl("java/jvm"))),
        Here::Island(island_index(Track::Java, 0).unwrap())
    );
}

#[test]
fn linux_is_second_core_piece() {
    use super::map::map_island;
    use crate::render::worldmap::island_index;
    // Pieces are bound to islands by order, never by id (ADR 040): the core
    // island with order 2 lands on rim piece 2, whatever its id, and moves
    // along the ring when its order changes.
    let core = |linux_order: u16| {
        let mut islands = vec![island(
            "core/linux",
            linux_order,
            "Linux",
            "shell",
            "server-oom-killer",
        )];
        for (n, key) in [
            "core/networking",
            "core/algorithms",
            "core/delivery",
            "core/data",
            "core/scale",
            "core/architecture",
            "core/security",
            "core/quality",
            "core/ai",
            "core/system-design",
            "core/career",
        ]
        .iter()
        .enumerate()
        {
            // Networking keeps order 1; the others fill the orders that
            // linux leaves free.
            let mut order = n as u16 + 1;
            if order >= linux_order {
                order += 1;
            }
            islands.push(island(key, order, key, &format!("m{n}"), &format!("b{n}")));
        }
        // Listed backwards, so only the order can place them.
        islands.reverse();
        Outline {
            version: 1,
            tracks: vec![TrackOutline {
                track: Track::Core,
                name: "Core".to_string(),
                islands,
            }],
        }
    };
    let second = island_index(Track::Core, 1);
    // Book ch. 11 (tests): `assert_eq!` prints both sides when they differ,
    // so a failure names the piece an island landed on instead.
    assert_eq!(second, Some(2));
    let outline = core(2);
    assert_eq!(map_island(&outline, &isl("core/linux")), second);
    assert_eq!(
        map_island(&outline, &isl("core/networking")),
        island_index(Track::Core, 0)
    );
    assert_eq!(
        map_island(&outline, &isl("core/algorithms")),
        island_index(Track::Core, 2)
    );
    // With order 12 (its order before the content moves it), linux is the
    // last piece of the ring, and Algorithms is piece 2.
    let outline = core(12);
    assert_eq!(
        map_island(&outline, &isl("core/linux")),
        island_index(Track::Core, 11)
    );
    assert_eq!(map_island(&outline, &isl("core/algorithms")), second);
}

/// The panel keeps the game's keys to itself, and only those.
#[test]
fn the_app_still_takes_its_own_keys() {
    let taken = [
        ("Escape", "Escape"),
        ("l", "KeyL"),
        ("B", "KeyB"),
        ("p", "KeyP"),
    ];
    for (key, code) in taken {
        assert!(is_for_the_app(key, code), "{key}");
    }
    for (key, code) in [
        ("w", "KeyW"),
        ("ArrowUp", "ArrowUp"),
        ("1", "Digit1"),
        ("Enter", "Enter"),
        ("Tab", "Tab"),
    ] {
        assert!(!is_for_the_app(key, code), "{key}");
    }
}
