//! The dock and its destination panel (M4 Task 10), as the approved
//! reference `m4-world-islands` draws them (`world.html?screen=dock` and
//! `?screen=dock-picker`): the boat at the end of the pier is the target;
//! clicking it walks to its front tile, and arriving there opens the
//! panel. The panel has a tab for the core, one for each of "your"
//! tracks and "Other tracks"; each tab lists its islands with their state,
//! and the footer names the destination and has "Set sail".
//!
//! The world map (M4 Task 11, `dock/map.rs`) sits left of the list, with
//! the chosen track outlined in gold, and opens whole with "See the whole
//! map".
//!
//! Every lock comes from `shared::world::may_enter` and the server's
//! `Progress` frame, the same rule the server judges a `Sail` with; the
//! panel only draws it. "Visited" is a flag kept in this browser
//! (`visited.rs`), which the server ignores. The rules are plain Rust,
//! tested on the host; the Leptos view is at the end.

use std::rc::Rc;

use lambdaria_shared::content::{IslandRef, Track};
use lambdaria_shared::lesson::{IslandOutline, Outline, TrackOutline};
use lambdaria_shared::map::{Map, TilePos};
use lambdaria_shared::progress::{Missing, Progress, guest_may_play, open_islands};
use lambdaria_shared::protocol::SailRefusal;
use lambdaria_shared::world::{Barred, Place, Visitor, may_enter, track_set_by};
use leptos::prelude::*;

use crate::i18n::{Arg, Lang, t, t_args};
use crate::input::{Click, plan_click};
use crate::render::worldmap::MapView;
use crate::study::Study;
use crate::ui::catalog::{LOCK_ICON, Load, load_message};
use crate::ui::player_card::{CLOSE_ICON, Icon};
use crate::visited::Visited;

mod map;

use map::{DockMap, WholeMap, here_on_map, map_names, map_reach};

/// How many islands a track's curriculum has (spec 6.1): the islands the
/// content does not have yet are "coming soon" up to this number.
pub const CURRICULUM: usize = 8;

/// The crossing's length shown in the footer, in seconds: the same
/// `CROSSING_MS` the boat takes (M4 Task 12).
pub const CROSSING_S: i64 = (crate::crossing::CROSSING_MS / 1000.0) as i64;

/// Every key the dock adds (the reference's `keys.md`, plus the texts of
/// the sail refusals it has no key for), for the test that each one is
/// in both languages.
#[cfg(test)]
pub const NEW_KEYS: &[&str] = &[
    "place-island",
    "place-track",
    "wm-visited",
    "wm-planned",
    "dock-hint-tap",
    "dock-hint-click",
    "npc-ferryman",
    "dock-title",
    "dock-tabs",
    "dock-tab-other",
    "dock-switch-title",
    "dock-switch-note",
    "dock-quick-return",
    "dock-here",
    "dock-locked-boss",
    "dock-guest-locked",
    "dock-planned",
    "dock-planned-sub",
    "dock-dest",
    "dock-trip",
    "dock-sail",
    "dock-sail-locked",
    "dock-track-islands",
    "dock-track-go",
    "dock-island-aria",
    "dock-refused-locked",
    "dock-refused-no-map",
    "dock-refused-unknown",
    "dock-refused-not-at-dock",
    "dock-refused-slow-down",
];

/// A tab of the panel.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tab {
    /// The islands of one track (the core is a track too).
    Track(Track),
    /// The language tracks that are not yours, to switch to.
    Other,
}

/// A tab as shown: which, and whether it is one of "your" tracks (the
/// "Your track" badge).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TabView {
    pub tab: Tab,
    pub yours: bool,
}

/// "Your" tracks (M4 plan choice 11): the account's track first, then
/// every other language track with progress (a master begun or a boss
/// beaten), in the outline's order. None for a guest. The core is never
/// one: it has its own tab.
pub fn your_tracks(
    outline: &Outline,
    progress: &Progress,
    mine: Option<Track>,
    guest: bool,
) -> Vec<Track> {
    if guest {
        return Vec::new();
    }
    // Book ch. 13 (closures): `played` captures `progress` and answers for
    // any track's islands.
    let played = |track: &TrackOutline| {
        track.islands.iter().any(|island| {
            island
                .masters
                .iter()
                .any(|m| progress.chapters.contains_key(&m.id))
                || island
                    .bosses
                    .iter()
                    .any(|b| progress.bosses.contains(&b.id))
        })
    };
    // Book ch. 8 (vectors): the account's track first, then the others
    // with progress, each once.
    let mut yours: Vec<Track> = mine.into_iter().filter(|t| *t != Track::Core).collect();
    for track in &outline.tracks {
        if track.track != Track::Core && !yours.contains(&track.track) && played(track) {
            yours.push(track.track);
        }
    }
    yours
}

/// The tabs, in the reference's order: the core, "your" tracks, the
/// track `open` if it is another one (opened from "Other tracks"), then
/// "Other tracks".
pub fn tabs(outline: &Outline, yours: &[Track], open: Tab) -> Vec<TabView> {
    let has = |track: Track| outline.tracks.iter().any(|t| t.track == track);
    let mut shown = Vec::new();
    if has(Track::Core) {
        shown.push(TabView {
            tab: Tab::Track(Track::Core),
            yours: false,
        });
    }
    // Book ch. 8 (collections): the tabs are grouped from three lists into
    // one `Vec`, which the view walks in order.
    shown.extend(yours.iter().filter(|t| has(**t)).map(|&t| TabView {
        tab: Tab::Track(t),
        yours: true,
    }));
    if let Tab::Track(extra) = open
        && extra != Track::Core
        && !yours.contains(&extra)
        && has(extra)
    {
        shown.push(TabView {
            tab: open,
            yours: false,
        });
    }
    shown.push(TabView {
        tab: Tab::Other,
        yours: false,
    });
    shown
}

/// The language tracks listed under "Other tracks": those of the content
/// with islands that are not yours, in the outline's order.
pub fn other_tracks<'a>(outline: &'a Outline, yours: &[Track]) -> Vec<&'a TrackOutline> {
    outline
        .tracks
        .iter()
        .filter(|t| t.track != Track::Core && !t.islands.is_empty() && !yours.contains(&t.track))
        .collect()
}

/// The tab the panel opens on: the first of your tracks, or the core.
pub fn first_tab(yours: &[Track]) -> Tab {
    Tab::Track(yours.first().copied().unwrap_or(Track::Core))
}

/// An island as the panel shows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum IslandState {
    /// Open, and visited from this browser: "Quick return".
    Visited,
    Open,
    /// The island the player is on: "You are here", not a destination.
    Here,
    /// Not open yet: beat the boss of the island `before` it (its name).
    Locked {
        before: String,
    },
    /// A guest beyond the first island of a track: sign in to go.
    SignIn,
    /// Open to this player, but this build has no map for it: "Coming
    /// soon", no sailing. Since the generic island (M4 Task 17) every
    /// island of the outline has one, so it is only a fallback.
    Soon,
}

impl IslandState {
    /// Whether "Set sail" may go there.
    pub fn sailable(&self) -> bool {
        matches!(self, IslandState::Visited | IslandState::Open)
    }
}

/// One island row: its key, its number in the track, its name (from the
/// content) and its state.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IslandRow {
    pub island: IslandRef,
    pub n: usize,
    pub name: String,
    pub state: IslandState,
}

/// The islands of `track` in order, each with its state for this player:
/// `may_enter` decides whether one may sail there; when it says "no map
/// yet", the progress rules still tell an open island from a locked one
/// and a guest's.
pub fn island_rows(
    outline: &Outline,
    track: &TrackOutline,
    progress: &Progress,
    visitor: Visitor,
    visited: &Visited,
) -> Vec<IslandRow> {
    let mut islands: Vec<&IslandOutline> = track.islands.iter().collect();
    islands.sort_by_key(|island| island.order);
    let open = open_islands(outline, progress);
    // Book ch. 13 (iterators): `enumerate` numbers the islands and gives
    // the one before each, for the lock's text.
    islands
        .iter()
        .enumerate()
        .map(|(i, island)| {
            let key = &island.island;
            let before = i
                .checked_sub(1)
                .and_then(|j| islands.get(j))
                .map_or_else(|| island.name.clone(), |b| b.name.clone());
            let locked = IslandState::Locked { before };
            let place = Place::Island(key.clone());
            // Book ch. 6 (match): each answer of the rule is one arm.
            let state = match may_enter(outline, progress, visitor, &place) {
                Ok(()) if visited.contains(key) => IslandState::Visited,
                Ok(()) => IslandState::Open,
                Err(Barred::SignInToPlay) => IslandState::SignIn,
                Err(Barred::Locked(_)) => locked,
                Err(Barred::NoMap | Barred::UnknownIsland) => {
                    if visitor == Visitor::Guest && !guest_may_play(outline, key) {
                        IslandState::SignIn
                    } else if !open.contains(key) {
                        locked
                    } else {
                        IslandState::Soon
                    }
                }
            };
            IslandRow {
                island: key.clone(),
                n: i + 1,
                name: island.name.clone(),
                state,
            }
        })
        .collect()
}

/// On an island (`here`), its row becomes "You are here": one does not
/// sail to the island one is on. Only a row one could sail to changes, so
/// a locked island never shows as "here".
pub fn mark_here(rows: &mut [IslandRow], here: Option<&IslandRef>) {
    // Book ch. 13 (iterators): `iter_mut` hands out `&mut` to each row, so
    // the matching one is changed in place.
    for row in rows.iter_mut() {
        if Some(&row.island) == here && row.state.sailable() {
            row.state = IslandState::Here;
        }
    }
}

/// How many islands of `track`'s 8-island curriculum are still to come.
pub fn planned_count(track: &TrackOutline) -> usize {
    CURRICULUM.saturating_sub(track.islands.len())
}

/// The island picked when a tab opens: the first visited one, else the
/// first one may sail to; `None` when no island of the tab is open.
pub fn default_pick(rows: &[IslandRow]) -> Option<IslandRef> {
    rows.iter()
        .find(|r| r.state == IslandState::Visited)
        .or_else(|| rows.iter().find(|r| r.state.sailable()))
        .map(|r| r.island.clone())
}

/// Whether "Set sail" is enabled: the pick is an island of these rows one
/// may sail to.
pub fn can_sail(rows: &[IslandRow], pick: Option<&IslandRef>) -> bool {
    pick.is_some_and(|pick| rows.iter().any(|r| &r.island == pick && r.state.sailable()))
}

/// Whether sailing to `pick` would make another track the account's own
/// (the M4 plan's open question 13), so the panel says so. A guest's
/// track is never stored.
pub fn switches_track(pick: &IslandRef, mine: Option<Track>, guest: bool) -> bool {
    !guest && track_set_by(&Place::Island(pick.clone())).is_some_and(|track| Some(track) != mine)
}

/// The text of a sail refusal, in `lang`.
pub fn refusal_text(lang: Lang, outline: Option<&Outline>, reason: &SailRefusal) -> String {
    // The island holding a boss, or an island by its key, from the outline.
    let island_name = |find: &dyn Fn(&IslandOutline) -> bool| {
        outline.and_then(|o| {
            o.tracks
                .iter()
                .flat_map(|t| &t.islands)
                .find(|i| find(i))
                .map(|i| i.name.clone())
        })
    };
    let beat = |name: String| t_args(lang, "dock-locked-boss", &[("island", Arg::Text(&name))]);
    match reason {
        SailRefusal::Locked(Missing::Bosses(bosses)) => bosses
            .first()
            .and_then(|boss| island_name(&|i| i.bosses.iter().any(|b| &b.id == boss)))
            .map_or_else(|| t(lang, "dock-refused-locked"), beat),
        SailRefusal::Locked(Missing::IslandLocked(before)) => island_name(&|i| &i.island == before)
            .map_or_else(|| t(lang, "dock-refused-locked"), beat),
        SailRefusal::Locked(_) => t(lang, "dock-refused-locked"),
        SailRefusal::SignInToPlay => t(lang, "dock-guest-locked"),
        SailRefusal::NoMap => t(lang, "dock-refused-no-map"),
        SailRefusal::UnknownIsland => t(lang, "dock-refused-unknown"),
        SailRefusal::NotAtDock => t(lang, "dock-refused-not-at-dock"),
        SailRefusal::SlowDown => t(lang, "dock-refused-slow-down"),
    }
}

/// "JVM Island": an island's place name.
pub fn island_place(lang: Lang, name: &str) -> String {
    t_args(lang, "place-island", &[("island", Arg::Text(name))])
}

/// The heading of a track's list and the second half of the destination:
/// the core's own name, or "Java track".
fn track_label(lang: Lang, track: &TrackOutline) -> String {
    if track.track == Track::Core {
        track.name.clone()
    } else {
        t_args(lang, "place-track", &[("track", Arg::Text(&track.name))])
    }
}

// --- The boat ---

/// The front tile of the boat under `tile`, if `tile` shows a boat: its
/// footprint, or the rows its cabin and mast rise over (its `h=`).
pub fn boat_at(map: &Map, tile: TilePos) -> Option<TilePos> {
    const TILE_PX: u16 = 32;
    map.objects().iter().find_map(|o| {
        let front = o.sailing_front?;
        let rise = o.height_px.div_ceil(TILE_PX);
        let (x, y) = (tile.x, tile.y);
        let across = x >= o.origin.x && x < o.origin.x + o.width;
        let down = y + rise >= o.origin.y && y < o.origin.y + o.depth;
        (across && down).then_some(front)
    })
}

/// What a tap on the boat does.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BoatTap {
    /// Walk this path to the boat's front tile; arriving opens the panel.
    Walk(Vec<TilePos>),
    /// Already on (or heading to) the front tile: open it once there.
    Here,
    /// The front tile cannot be reached from here.
    Refuse,
}

/// The tap on a boat whose front tile is `front`, from `from` (the tile
/// reached by now) heading to `dest`: the same walk the server plans for
/// a click on that tile.
pub fn plan_boat_tap(map: &Map, from: TilePos, dest: TilePos, front: TilePos) -> BoatTap {
    match plan_click(map, from, dest, Some(front)) {
        Click::Go(path) => BoatTap::Walk(path),
        Click::Stay => BoatTap::Here,
        Click::Refuse | Click::Sit { .. } => BoatTap::Refuse,
    }
}

/// Opens the panel when a walk ends on a boat's front tile, once per
/// stay: standing there with the panel closed does not open it again;
/// walking off and back does.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct DockWatch {
    /// The front tile the panel last opened on (or the player landed on),
    /// while the player stays there.
    seen: Option<TilePos>,
    /// The tile the server put the player on, until the player walks
    /// off it: no boat hint over someone who has just landed.
    landed_on: Option<TilePos>,
}

impl DockWatch {
    /// The server put the player on `at` (a `Welcome`): that tile does
    /// not open the panel until the player walks off and back.
    pub fn landed(&mut self, at: Option<TilePos>) {
        self.seen = at;
        self.landed_on = at;
    }

    /// Whether the boat's hint may show: not before the player's first
    /// walk after landing.
    pub fn hint_shown(&self) -> bool {
        self.landed_on.is_none()
    }

    /// The player heads to `dest`, and has `arrived` there or not.
    /// Returns whether the panel opens now.
    pub fn arrive(&mut self, map: &Map, dest: TilePos, arrived: bool) -> bool {
        if self.landed_on != Some(dest) {
            self.landed_on = None;
        }
        if map.sailing_point_at(dest).is_none() {
            self.seen = None;
            return false;
        }
        if !arrived || self.seen == Some(dest) {
            return false;
        }
        self.seen = Some(dest);
        true
    }
}

// --- The view ---

/// An anchor: the panel's title.
const ANCHOR_ICON: &str = concat!(
    r#"<circle cx="12" cy="5" r="2"/><path d="M12 7v13"/><path d="M8 10.5h8"/>"#,
    r#"<path d="M4.5 13.5a7.5 7.5 0 0 0 15 0"/><path d="M4.5 13.5 3 15.5M19.5 13.5l1.5 2"/>"#
);
/// A sailing boat: "Set sail".
pub(crate) const SAIL_ICON: &str = concat!(
    r#"<path d="M12 3v14"/><path d="M12 4.5 18.5 15H12"/><path d="M10 6.5 5.5 15H10"/>"#,
    r#"<path d="M3.5 17.5h17l-2 3h-13z"/>"#
);
/// A flag: a visited island.
const FLAG_ICON: &str = r#"<path d="M6 21V4"/><path d="M6 4.5h11l-2.5 3.5L17 11.5H6"/>"#;
/// A map pin, for "You are here" (the reference has no pin icon: drawn in
/// the same stroked style as the other row icons).
const PIN_ICON: &str = r#"<path d="M12 21s-6.5-5.8-6.5-11a6.5 6.5 0 0 1 13 0c0 5.2-6.5 11-6.5 11z"/><circle cx="12" cy="10" r="2.3"/>"#;
/// An "i" in a circle: the track switch note.
const INFO_ICON: &str = concat!(
    r#"<circle cx="12" cy="12" r="8.5"/><path d="M12 11v5.5"/>"#,
    r#"<circle cx="12" cy="7.8" r=".9" fill="currentColor" stroke="none"/>"#
);
/// A chevron: open a track's tab.
const RIGHT_ICON: &str = r#"<path d="M9 6l6 6-6 6"/>"#;
/// A hand tapping: the boat's hint (`app.rs`).
pub const TAP_ICON: &str = concat!(
    r#"<path d="M9 11V5.5a1.5 1.5 0 0 1 3 0V11"/><path d="M12 10.5V9a1.5 1.5 0 0 1 3 0v2"/>"#,
    r#"<path d="M15 11a1.5 1.5 0 0 1 3 0v3.5a6 6 0 0 1-6 6h-.5A5.5 5.5 0 0 1 6.6 18L4.5 14.3"#,
    r#"a1.4 1.4 0 0 1 2.3-1.6L9 15"/>"#
);

/// A track's three swatch colours in "Other tracks" (the reference's
/// biome table: ground, sand, roof), drawn by rule: no logo.
fn swatch(track: Track) -> [&'static str; 3] {
    const SAND: &str = "#e2cf96";
    match track {
        Track::Core => ["#7aa84c", SAND, "#c46a52"],
        Track::Java => ["#7aa84c", SAND, "#c0603a"],
        Track::Kotlin => ["#86a65e", SAND, "#6a5a9a"],
        Track::Python => ["#6aa84a", SAND, "#a8603a"],
        Track::JsTs => ["#e6cf72", "#f2e2a0", "#c8603a"],
        Track::Go => ["#7aa84c", "#f8f4ea", "#5a7aa8"],
        Track::Rust => ["#6a5a50", SAND, "#4a3a3a"],
        Track::CCpp => ["#8a9286", SAND, "#5a5a66"],
        Track::CSharp => ["#5e9a7a", SAND, "#4a6a8a"],
        Track::Php => ["#33603e", SAND, "#3a3a4a"],
        Track::Ruby => ["#b4623e", "#ecc8a0", "#7a2e3e"],
    }
}

/// What the panel's buttons do; the app owns the connection and the
/// sign in.
#[derive(Clone, Copy)]
pub struct DockActions {
    pub close: Callback<()>,
    /// "Set sail" to a place: the app sends `ClientMsg::Sail`.
    pub sail: Callback<Place>,
    pub sign_in: Callback<()>,
    /// Fetch the outline again after an error.
    pub retry: Callback<()>,
}

/// What the panel reads from the game while it is open.
#[derive(Clone, Copy)]
pub struct DockState {
    pub outline: RwSignal<Load<Rc<Outline>>, LocalStorage>,
    pub study: RwSignal<Study>,
    pub visited: RwSignal<Visited>,
    /// The last sail's refusal, shown until the pick changes.
    pub refusal: RwSignal<Option<SailRefusal>>,
    /// A `Sail` went out and its answer has not come yet.
    pub waiting: RwSignal<bool>,
}

/// Where the panel was opened: the island the player is on (`None` at
/// the plaza), for the map's "You are here", and whether it is night.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DockPlace {
    pub here: Option<IslandRef>,
    pub night: bool,
}

/// The dock panel. `title` is "Dock · <place>", `mine` the account's
/// track (`None` for a guest).
#[component]
pub fn DockPanel(
    lang: Lang,
    title: String,
    guest: bool,
    mine: Option<Track>,
    place: DockPlace,
    state: DockState,
    actions: DockActions,
) -> impl IntoView {
    let close = actions.close;
    // The tab and the pick, once the outline is here; `None` means "not
    // chosen yet", so the first one is worked out from the outline.
    let tab = RwSignal::new(None::<Tab>);
    let pick = RwSignal::new(None::<IslandRef>);
    // On an island, the plaza row picked instead (the way back, M4 Task 12).
    let home = RwSignal::new(false);
    // "See the whole map": the map over the panel, until closed.
    let whole = RwSignal::new(false);
    let place = StoredValue::new(place);
    let body = move || match state.outline.get() {
        Load::Loading => load_message(lang, false, actions.retry),
        Load::Failed => load_message(lang, true, actions.retry),
        Load::Ready(outline) => {
            let ctx = PanelCtx {
                lang,
                guest,
                mine,
                place: place.get_value(),
                whole,
            };
            panel_body(&ctx, &outline, state, actions, (tab, pick, home)).into_any()
        }
    };
    // The whole map shows where you are and your tracks, with no tab
    // chosen; it is built when it opens.
    let whole_view = move || {
        if !whole.get() {
            return None;
        }
        let Load::Ready(outline) = state.outline.get() else {
            return None;
        };
        let place = place.get_value();
        let mut view = map_view(&outline, guest, mine, &place, state);
        view.selected = None;
        let names = map_names(lang, &outline, !guest);
        let close = Callback::new(move |()| whole.set(false));
        Some(view! { <WholeMap lang=lang view=view names=names close=close /> })
    };
    view! {
        <div class="scrim" on:click=move |_| close.run(())></div>
        {whole_view}
        <div class="cat dock" role="dialog" aria-modal="true" aria-labelledby="dk-t">
            <div class="cat-h">
                <span class="bk"><Icon paths=ANCHOR_ICON /></span>
                <h2 id="dk-t">{title}</h2>
                <button class="icon-btn" type="button" aria-label=t(lang, "dialog-close")
                    on:click=move |_| close.run(())>
                    <Icon paths=CLOSE_ICON />
                </button>
            </div>
            {body}
        </div>
    }
}

/// What the panel's body needs besides the outline and the signals.
struct PanelCtx {
    lang: Lang,
    guest: bool,
    mine: Option<Track>,
    place: DockPlace,
    whole: RwSignal<bool>,
}

/// The map's view for this player: each island's state from the same
/// rules as the list, "your" tracks, where you are and the hour.
fn map_view(
    outline: &Outline,
    guest: bool,
    mine: Option<Track>,
    place: &DockPlace,
    state: DockState,
) -> MapView {
    let visitor = if guest {
        Visitor::Guest
    } else {
        Visitor::Account
    };
    let progress = state.study.with(|s| s.progress().clone());
    let visited = state.visited.get();
    let mut view = MapView::new(&map_reach(outline, &progress, visitor, &visited));
    view.mine = your_tracks(outline, &progress, mine, guest);
    view.here = here_on_map(outline, place.here.as_ref());
    view.night = place.night;
    view
}

/// The tabs, the open tab's list and the footer, built again whenever the
/// tab, the pick, the progress or the visited flags change.
fn panel_body(
    ctx: &PanelCtx,
    outline: &Rc<Outline>,
    state: DockState,
    actions: DockActions,
    (tab, pick, home): (
        RwSignal<Option<Tab>>,
        RwSignal<Option<IslandRef>>,
        RwSignal<bool>,
    ),
) -> impl IntoView + use<> {
    let (lang, guest, mine) = (ctx.lang, ctx.guest, ctx.mine);
    let visitor = if guest {
        Visitor::Guest
    } else {
        Visitor::Account
    };
    let progress = state.study.with(|s| s.progress().clone());
    let yours = your_tracks(outline, &progress, mine, guest);
    let open = tab.get().unwrap_or_else(|| first_tab(&yours));
    let shown_track = match open {
        Tab::Track(track) => outline.tracks.iter().find(|t| t.track == track),
        Tab::Other => None,
    };
    let visited = state.visited.get();
    let mut rows = shown_track
        .map(|t| island_rows(outline, t, &progress, visitor, &visited))
        .unwrap_or_default();
    mark_here(&mut rows, ctx.place.here.as_ref());
    // The way back (M4 Task 12): on an island, the plaza is a row of its
    // own above the track's islands, picked instead of an island.
    let to_plaza = ctx.place.here.is_some() && home.get();
    let plaza_row = ctx.place.here.is_some().then(|| {
        let class = if to_plaza { "dk-isl sel" } else { "dk-isl" };
        view! {
            <button class=class type="button" aria-pressed=to_plaza.to_string()
                on:click=move |_| {
                    state.refusal.set(None);
                    home.set(true);
                }>
                <span class="isl-n" aria-hidden="true"><Icon paths=ANCHOR_ICON /></span>
                <span class="dk-it">
                    <b>{t(lang, "minimap-plaza")}</b>
                    <i><Icon paths=FLAG_ICON />{t(lang, "wm-visited")}</i>
                </span>
                <span class="dk-st"><span class="chip qr">{t(lang, "dock-quick-return")}</span></span>
            </button>
        }
    });
    // The first pick of a tab: its visited or first open island.
    let picked = match pick.get() {
        Some(p) if rows.iter().any(|r| r.island == p) => Some(p),
        _ => default_pick(&rows),
    };
    // Book ch. 13 (closures): each handler below is a `move` closure that
    // captures the signals it sets (they are `Copy`), and the tab or
    // island it was built for.
    let choose_tab = move |next: Tab| {
        state.refusal.set(None);
        pick.set(None);
        home.set(false);
        tab.set(Some(next));
    };
    let tab_buttons = tabs(outline, &yours, open)
        .into_iter()
        .map(|view| {
            let name = match view.tab {
                Tab::Track(track) => outline
                    .tracks
                    .iter()
                    .find(|t| t.track == track)
                    .map(|t| t.name.clone())
                    .unwrap_or_default(),
                Tab::Other => t(lang, "dock-tab-other"),
            };
            let badge = view
                .yours
                .then(|| view! { <span class="yt">{t(lang, "catalog-your-track")}</span> });
            let selected = (view.tab == open).to_string();
            view! {
                <button class="tab" role="tab" type="button" aria-selected=selected
                    on:click=move |_| choose_tab(view.tab)>
                    {name}{badge}
                </button>
            }
        })
        .collect_view();

    let list = match shown_track {
        Some(track) => {
            let rows_view = rows
                .iter()
                .map(|row| {
                    let picked = picked.as_ref().filter(|_| !to_plaza);
                    island_row(lang, row, picked, (pick, home), state, actions)
                })
                .collect_view();
            let planned = planned_count(track);
            let planned_row = (planned > 0).then(|| {
                let n = track.islands.len() + 1;
                view! {
                    <div class="dk-isl planned" role="note">
                        <span class="isl-n" aria-hidden="true">{n}</span>
                        <span class="dk-it">
                            <b>{t_args(lang, "dock-planned", &[("count", Arg::Num(planned as i64))])}</b>
                            <i>{t(lang, "dock-planned-sub")}</i>
                        </span>
                        <span class="dk-st"><span class="chip locked">{t(lang, "wm-planned")}</span></span>
                    </div>
                }
            });
            view! {
                <h3>{track_label(lang, track)}</h3>
                {rows_view}
                {planned_row}
            }
            .into_any()
        }
        None => {
            let cards = other_tracks(outline, &yours)
                .into_iter()
                .map(|track| {
                    let id = track.track;
                    let [ground, sand, roof] = swatch(id);
                    let label = format!("{} · {}", track.name, t(lang, "dock-track-go"));
                    let count = t_args(
                        lang,
                        "dock-track-islands",
                        &[("count", Arg::Num(track.islands.len() as i64))],
                    );
                    view! {
                        <button class="dk-trk" type="button" title=t(lang, "dock-track-go")
                            aria-label=label on:click=move |_| choose_tab(Tab::Track(id))>
                            <span class="sw3" aria-hidden="true">
                                <i style:background=ground></i>
                                <i style:background=sand></i>
                                <i style:background=roof></i>
                            </span>
                            <span class="t"><b>{track.name.clone()}</b><small>{count}</small></span>
                            <Icon paths=RIGHT_ICON />
                        </button>
                    }
                })
                .collect_view();
            view! {
                <h3>{t(lang, "dock-switch-title")}</h3>
                <div class="dk-trks">{cards}</div>
            }
            .into_any()
        }
    };

    // The note on switching tracks, when this pick would switch it.
    let note = picked
        .as_ref()
        .filter(|_| !to_plaza)
        .filter(|p| can_sail(&rows, Some(p)) && switches_track(p, mine, guest))
        .map(|_| {
            view! {
                <p class="dk-note"><Icon paths=INFO_ICON />
                    <span><b>{t(lang, "dock-switch-title")}"."</b>" "{t(lang, "dock-switch-note")}</span>
                </p>
            }
        });
    let refused = state.refusal.get().map(|reason| {
        view! {
            <div class="banner err" role="alert">
                <Icon paths=LOCK_ICON /><span>{refusal_text(lang, Some(outline), &reason)}</span>
            </div>
        }
    });

    // The footer: the destination and "Set sail".
    let ok = to_plaza || can_sail(&rows, picked.as_ref());
    let dest = match (ok, picked.as_ref(), shown_track) {
        _ if to_plaza => t(lang, "minimap-plaza"),
        (true, Some(p), Some(track)) => {
            let name = rows
                .iter()
                .find(|r| &r.island == p)
                .map(|r| r.name.as_str())
                .unwrap_or_default();
            format!(
                "{} · {}",
                island_place(lang, name),
                track_label(lang, track)
            )
        }
        _ => t(lang, "dock-sail-locked"),
    };
    let trip = ok.then(|| {
        view! { <small>{t_args(lang, "dock-trip", &[("s", Arg::Num(CROSSING_S))])}</small> }
    });
    let to = if to_plaza {
        Some(Place::Plaza)
    } else {
        picked.clone().filter(|_| ok).map(Place::Island)
    };
    let disabled = !ok || state.waiting.get();
    let sail = move |_| {
        if let Some(place) = to.clone() {
            actions.sail.run(place);
        }
    };
    // The map pane: the chosen track outlined, the picked island ringed.
    let mut map = map_view(outline, guest, mine, &ctx.place, state);
    map.selected = shown_track.map(|t| t.track);
    map.pick = picked
        .as_ref()
        .and_then(|p| map::map_island(outline, p))
        .filter(|_| ok && !to_plaza);
    let names = map_names(lang, outline, false);
    let whole = ctx.whole;
    let open_whole = Callback::new(move |()| whole.set(true));
    view! {
        <div class="tabs" role="tablist" aria-label=t(lang, "dock-tabs")>{tab_buttons}</div>
        <div class="dk-b" role="tabpanel">
            <DockMap lang=lang view=map names=names open_whole=open_whole />
            <div class="dk-list">{plaza_row}{list}{note}{refused}</div>
        </div>
        <div class="dk-foot">
            <div class="dk-dest">
                <span class="ey">{t(lang, "dock-dest")}</span>
                <b>{dest}</b>
                {trip}
            </div>
            <button class="btn primary" type="button" disabled=disabled on:click=sail>
                <Icon paths=SAIL_ICON />{t(lang, "dock-sail")}
            </button>
        </div>
    }
}

/// One island's row: a button to pick it when one may sail there; a
/// locked or coming-soon row otherwise; a guest's with "Sign in".
fn island_row(
    lang: Lang,
    row: &IslandRow,
    picked: Option<&IslandRef>,
    (pick, home): (RwSignal<Option<IslandRef>>, RwSignal<bool>),
    state: DockState,
    actions: DockActions,
) -> AnyView {
    let name = island_place(lang, &row.name);
    let num = view! { <span class="isl-n" aria-hidden="true">{row.n}</span> };
    let locked_chip = view! {
        <span class="dk-st">
            <span class="chip locked"><Icon paths=LOCK_ICON />{t(lang, "island-locked")}</span>
        </span>
    };
    match &row.state {
        IslandState::SignIn => {
            let aria = t_args(
                lang,
                "dock-island-aria",
                &[
                    ("place", Arg::Text(&name)),
                    ("state", Arg::Text(&t(lang, "island-locked"))),
                ],
            );
            let sign_in = actions.sign_in;
            view! {
                <div class="dk-isl locked" role="group" aria-label=aria>
                    {num}
                    <span class="dk-it">
                        <b>{name}</b>
                        <i><Icon paths=LOCK_ICON />{t(lang, "dock-guest-locked")}</i>
                    </span>
                    <button class="btn primary small" type="button" on:click=move |_| sign_in.run(())>
                        {t(lang, "chat-guest-sign-in")}
                    </button>
                </div>
            }
            .into_any()
        }
        IslandState::Locked { before } => view! {
            <button class="dk-isl locked" type="button" aria-disabled="true">
                {num}
                <span class="dk-it">
                    <b>{name}</b>
                    <i><Icon paths=LOCK_ICON />
                        {t_args(lang, "dock-locked-boss", &[("island", Arg::Text(before))])}</i>
                </span>
                {locked_chip}
            </button>
        }
        .into_any(),
        IslandState::Soon => view! {
            <div class="dk-isl planned">
                {num}
                // Open by progress, but with no map to land on yet: only
                // "Coming soon", so the row does not say "Open" too.
                <span class="dk-it"><b>{name}</b></span>
                <span class="dk-st"><span class="chip locked">{t(lang, "wm-planned")}</span></span>
            </div>
        }
        .into_any(),
        // Where the player is: shown, but not a destination, so no handler
        // and no "Quick return".
        IslandState::Here => view! {
            <button class="dk-isl here" type="button" aria-disabled="true">
                {num}
                <span class="dk-it">
                    <b>{name}</b>
                    <i><Icon paths=FLAG_ICON />{t(lang, "wm-visited")}</i>
                </span>
                <span class="dk-st">
                    <span class="chip here"><Icon paths=PIN_ICON />{t(lang, "dock-here")}</span>
                </span>
            </button>
        }
        .into_any(),
        IslandState::Visited | IslandState::Open => {
            let visited = row.state == IslandState::Visited;
            let selected = picked == Some(&row.island);
            let class = if selected { "dk-isl sel" } else { "dk-isl" };
            let island = row.island.clone();
            let (sub, chip) = if visited {
                (
                    view! { <Icon paths=FLAG_ICON />{t(lang, "wm-visited")} }.into_any(),
                    view! { <span class="chip qr">{t(lang, "dock-quick-return")}</span> }
                        .into_any(),
                )
            } else {
                (
                    t(lang, "island-open").into_any(),
                    view! { <span class="chip open">{t(lang, "island-open")}</span> }.into_any(),
                )
            };
            view! {
                <button class=class type="button" aria-pressed=selected.to_string()
                    on:click=move |_| {
                        state.refusal.set(None);
                        home.set(false);
                        pick.set(Some(island.clone()));
                    }>
                    {num}
                    <span class="dk-it"><b>{name}</b><i>{sub}</i></span>
                    <span class="dk-st">{chip}</span>
                </button>
            }
            .into_any()
        }
    }
}

#[cfg(test)]
mod tests;
