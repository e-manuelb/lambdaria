//! The dock and its destination panel (M4 Task 10), as the approved
//! reference `m4-world-islands` draws them (`world.html?screen=dock` and
//! `?screen=dock-picker`): the boat at the end of the pier is the target;
//! clicking it walks to its front tile, and arriving there opens the
//! panel. The panel has a tab for the core, one for each of "your"
//! tracks and "Other tracks"; each tab lists its islands with their state,
//! and the footer names the destination and has "Set sail".
//!
//! The world map (M4 Task 11, `dock/map.rs`) sits beside the list, with
//! the chosen track outlined in gold, and opens whole with "See the whole
//! map". The look is M4.6's: the parts of `ui/parts.rs`, in the colours and
//! sizes of styles/tokens.css, and the panel's own rules in styles/dock.css.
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
use leptos::html::Div;
use leptos::prelude::*;
// The content's `Track` takes the name of the signals' trait: `as _` brings
// the trait's methods in without a name.
use leptos::prelude::Track as _;
use wasm_bindgen::JsCast;
use web_sys::HtmlElement;

use crate::i18n::{Arg, Lang, t, t_args};
use crate::input::{Click, KeyIntent, key_intent, plan_click};
use crate::render::worldmap::MapView;
use crate::study::Study;
use crate::theme::Theme;
use crate::ui::catalog::Load;
use crate::ui::focus::{hold_focus, in_a_window, wrap_focus};
use crate::ui::icon::{Glyph, Icon};
use crate::ui::parts::{Button, ButtonKind, EmptyState, Mark, Panel, Tabs, TitleBar};
use crate::ui::sanction::guest_text;
use crate::visited::Visited;

mod map;

use map::{DockMap, WholeMap, focus_open_whole, here_on_map, map_island, map_names, map_reach};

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
    "dock-no-other",
];

/// A tab of the panel.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tab {
    /// The islands of one track (the core is a track too).
    Track(Track),
    /// The language tracks that are not yours, to switch to.
    Other,
}

/// A tab as shown: which, and whether it is one of "your" tracks.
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
    /// Open, and visited from this browser.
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

/// One island row: its key, its name (from the content) and its state.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IslandRow {
    pub island: IslandRef,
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
    // Book ch. 13 (iterators): `enumerate` counts the islands, to find the
    // one before each for the lock's text.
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
        SailRefusal::SignInToPlay => guest_text(lang, "dock-guest-locked"),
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
    /// The theme on the page: the map's names are painted in its colours.
    pub theme: Signal<Theme>,
    /// "See the whole map": the map over the panel, until closed.
    pub whole: RwSignal<bool>,
}

impl DockState {
    /// Esc with the focus outside the panel: closes the whole map if it is
    /// open, and says so. With the focus in it, the map takes Esc itself.
    pub fn step_back(self) -> bool {
        let open = self.whole.get_untracked();
        if open {
            close_whole(self.whole);
        }
        open
    }
}

/// Closes the whole map and gives the focus back to its button.
fn close_whole(whole: RwSignal<bool>) {
    whole.set(false);
    // On the next frame, when the map is gone.
    request_animation_frame(focus_open_whole);
}

/// Where the panel was opened: the island the player is on (`None` at
/// the plaza), for the map's "You are here", and whether it is night.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DockPlace {
    pub here: Option<IslandRef>,
    pub night: bool,
}

/// Who opened the panel, and where. It does not change while it is open.
#[derive(Clone, Copy)]
struct Player {
    guest: bool,
    /// The account's track.
    mine: Option<Track>,
    place: StoredValue<DockPlace>,
}

impl Player {
    fn visitor(self) -> Visitor {
        if self.guest {
            Visitor::Guest
        } else {
            Visitor::Account
        }
    }
}

/// What the player chose in the panel. `None` is "not yet": the first tab
/// and the first island are worked out from the outline.
#[derive(Clone, Copy)]
struct Choice {
    tab: RwSignal<Option<Tab>>,
    pick: RwSignal<Option<IslandRef>>,
    /// The track opened from "Other tracks". Its tab stays until another
    /// one takes its place.
    extra: RwSignal<Option<Track>>,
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
    let title = Signal::stored(title);
    let player = Player {
        guest,
        mine,
        place: StoredValue::new(place),
    };
    let choice = Choice {
        tab: RwSignal::new(None),
        pick: RwSignal::new(None),
        extra: RwSignal::new(None),
    };
    // The panel opens without the whole map, also after a sail closed both.
    let whole = state.whole;
    whole.set(false);
    let window = NodeRef::<Div>::new();
    hold_focus(window);
    // As it opens, and when the button that had the focus goes away ("Try
    // again" with the error), the focus stays in the window. A lost focus
    // lands on the page's body.
    Effect::new(move |opened: Option<bool>| {
        state.outline.track();
        let Some(window) = window.get() else {
            return false;
        };
        let focused = document().active_element();
        let lost = focused.as_ref().is_none_or(|el| el.tag_name() == "BODY");
        // The walk to the boat can end under a window opened on the way (the
        // profile, say), which keeps its focus.
        let opens = opened != Some(true) && !focused.as_ref().is_some_and(in_a_window);
        if (lost && !whole.get_untracked()) || opens {
            let _ = window.focus();
        }
        true
    });
    let body = move || match state.outline.get() {
        Load::Loading => message(lang, title, close, Mark::Loading, "lessons-loading", None),
        Load::Failed => message(
            lang,
            title,
            close,
            Mark::Icon(Icon::Warn),
            "lessons-error",
            Some(actions.retry),
        ),
        Load::Ready(outline) if outline.tracks.iter().all(|t| t.islands.is_empty()) => message(
            lang,
            title,
            close,
            Mark::Icon(Icon::Anchor),
            "catalog-empty",
            None,
        ),
        Load::Ready(outline) => view! {
            <TitleBar title=title icon=Icon::Anchor id="dk-t"
                close_label=t(lang, "dialog-close") on_close=close />
            <Destinations lang=lang outline=outline player=player choice=choice whole=whole
                state=state actions=actions />
        }
        .into_any(),
    };
    // The whole map shows where you are and your tracks, with no track
    // chosen. It stands beside the panel and not inside, as the panel's
    // shadow (a `filter`) would hold a `position: fixed` in its box.
    let whole_view = move || {
        if !whole.get() {
            return None;
        }
        let Load::Ready(outline) = state.outline.get() else {
            return None;
        };
        let names = map_names(lang, &outline, !guest);
        let outline = StoredValue::new_local(outline);
        let view = Memo::new(move |_| outline.with_value(|o| map_view(o, player, state)));
        let close = Callback::new(move |()| close_whole(whole));
        Some(view! {
            <WholeMap lang=lang view=view.into() names=names theme=state.theme close=close />
        })
    };
    view! {
        <div class="dk-veil" on:click=move |_| close.run(())></div>
        <div class="dock" role="dialog" aria-modal="true" aria-labelledby="dk-t" tabindex="-1"
            node_ref=window
            on:keydown=move |e| {
                // The game listens to the keys on the window, and the
                // character must not walk behind the panel. The app's own
                // keys go on.
                if !is_for_the_app(&e.key(), &e.code()) {
                    e.stop_propagation();
                }
                if e.key() == "Tab"
                    && let Some(window) = window.get_untracked()
                    && wrap_focus(&window, e.shift_key())
                {
                    e.prevent_default();
                }
            }>
            <Panel><div class="dk-in ui-scroll">{body}</div></Panel>
        </div>
        {whole_view}
    }
}

/// Whether the app takes this key with the panel open: Esc closes it, and L,
/// B and P open their windows, which take its place.
fn is_for_the_app(key: &str, code: &str) -> bool {
    // Book ch. 19 (patterns): `|` matches any of the three.
    let opens_a_window = matches!(
        key_intent(key, code, false),
        KeyIntent::OpenLessons | KeyIntent::OpenBackpack | KeyIntent::OpenProject
    );
    key == "Escape" || opens_a_window
}

/// The window with only a message: loading, failed or without islands.
fn message(
    lang: Lang,
    title: Signal<String>,
    close: Callback<()>,
    mark: Mark,
    key: &'static str,
    retry: Option<Callback<()>>,
) -> AnyView {
    // Only a failure interrupts a screen reader.
    let role = if retry.is_some() { "alert" } else { "status" };
    view! {
        <TitleBar title=title icon=Icon::Anchor id="dk-t"
            close_label=t(lang, "dialog-close") on_close=close />
        <div class="dk-msg">
            <EmptyState mark=mark>
                <div role=role>{t(lang, key)}</div>
                {retry.map(|retry| view! {
                    <Button label=t(lang, "lessons-retry") icon=Icon::Again
                        kind=ButtonKind::Main on_press=retry />
                })}
            </EmptyState>
        </div>
    }
    .into_any()
}

/// The map's view for this player: each island's state from the same
/// rules as the list, "your" tracks, where you are and the hour.
fn map_view(outline: &Outline, player: Player, state: DockState) -> MapView {
    let progress = state.study.with(|s| s.progress().clone());
    let reach = state
        .visited
        .with(|visited| map_reach(outline, &progress, player.visitor(), visited));
    let mut view = MapView::new(&reach);
    view.mine = your_tracks(outline, &progress, player.mine, player.guest);
    player.place.with_value(|place| {
        view.here = here_on_map(outline, place.here.as_ref());
        view.night = place.night;
    });
    view
}

/// The track of the outline with this id, if the content has it.
fn find_track(outline: &Outline, id: Track) -> Option<&TrackOutline> {
    outline.tracks.iter().find(|t| t.track == id)
}

/// A tab's name. The core and the account's own track have the names of
/// the lesson catalog's tabs; the others, the track's.
fn tab_name(lang: Lang, outline: &Outline, view: &TabView, mine: Option<Track>) -> String {
    match view.tab {
        Tab::Track(Track::Core) => t(lang, "catalog-tab-core"),
        Tab::Track(track) if view.yours && Some(track) == mine => t(lang, "catalog-your-track"),
        Tab::Track(track) => {
            find_track(outline, track).map_or_else(String::new, |t| t.name.clone())
        }
        Tab::Other => t(lang, "dock-tab-other"),
    }
}

/// Another tab starts at its top: the box that scrolls is the same for all.
fn list_to_top() {
    let list = document().query_selector(".dock [role=tabpanel]");
    if let Some(list) = list.ok().flatten() {
        list.set_scroll_top(0);
    }
}

/// Brings the focus into the dock, or the whole map open over it, when a
/// window over them closed and left it outside.
pub fn focus_dock() {
    if document()
        .active_element()
        .is_some_and(|el| in_a_window(&el))
    {
        return;
    }
    let found = |selector| document().query_selector(selector).ok().flatten();
    // Book ch. 13 (closures): `or_else` looks for the panel only when the
    // whole map is not there.
    if let Some(window) = found(".wm")
        .or_else(|| found(".dock"))
        .and_then(|el| el.dyn_into::<HtmlElement>().ok())
    {
        let _ = window.focus();
    }
}

/// Puts the focus on the open tab: the card pressed in "Other tracks" is
/// gone, with the list it was in.
fn focus_open_tab() {
    let tab = document().query_selector(".dock [role=tab][aria-selected=true]");
    // Book ch. 6 (`if let`): with no tab found there is nothing to focus.
    if let Some(tab) = tab
        .ok()
        .flatten()
        .and_then(|tab| tab.dyn_into::<HtmlElement>().ok())
    {
        let _ = tab.focus();
    }
}

/// The tabs, the open one's islands beside the map, and the footer.
///
/// Each part follows what it reads by itself, so picking an island changes
/// its row in place and the focus stays on it.
#[component]
fn Destinations(
    lang: Lang,
    outline: Rc<Outline>,
    player: Player,
    choice: Choice,
    whole: RwSignal<bool>,
    state: DockState,
    actions: DockActions,
) -> impl IntoView {
    let names = map_names(lang, &outline, false);
    // The outline stays here for the closures below. Each borrows it for a
    // moment (`with_value`) and copies out only what it shows.
    let outline = StoredValue::new_local(outline);
    // Book ch. 13 (closures): a `Memo` runs its closure again when what it
    // read changes, and wakes its own readers only when the result differs.
    let progress = Memo::new(move |_| state.study.with(|s| s.progress().clone()));
    let yours = Memo::new(move |_| {
        outline.with_value(|o| {
            progress.with(|progress| your_tracks(o, progress, player.mine, player.guest))
        })
    });
    let open = Memo::new(move |_| {
        let tab = choice
            .tab
            .get()
            .unwrap_or_else(|| yours.with(|yours| first_tab(yours)));
        match tab {
            // A track the content does not have has no tab.
            Tab::Track(id) if outline.with_value(|o| find_track(o, id).is_none()) => Tab::Other,
            tab => tab,
        }
    });
    let shown_tabs = Memo::new(move |_| {
        let extra = choice.extra.get().map_or(Tab::Other, Tab::Track);
        outline.with_value(|o| yours.with(|yours| tabs(o, yours, extra)))
    });
    let track = Memo::new(move |_| match open.get() {
        Tab::Track(track) => Some(track),
        Tab::Other => None,
    });
    let rows = Memo::new(move |_| {
        let Some(track) = track.get() else {
            return Vec::new();
        };
        let mut rows = outline.with_value(|o| {
            find_track(o, track).map_or_else(Vec::new, |track| {
                progress.with(|progress| {
                    state
                        .visited
                        .with(|seen| island_rows(o, track, progress, player.visitor(), seen))
                })
            })
        });
        player
            .place
            .with_value(|place| mark_here(&mut rows, place.here.as_ref()));
        rows
    });
    // The first pick of a tab is its visited or first open island.
    let picked = Memo::new(move |_| {
        rows.with(|rows| match choice.pick.get() {
            Some(pick) if rows.iter().any(|r| r.island == pick) => Some(pick),
            _ => default_pick(rows),
        })
    });
    let ok = Memo::new(move |_| rows.with(|rows| picked.with(|p| can_sail(rows, p.as_ref()))));

    // Pressing the open tab changes nothing, so the island picked stays.
    let choose_tab = move |next: Tab| {
        if open.get_untracked() != next {
            state.refusal.set(None);
            choice.pick.set(None);
            choice.tab.set(Some(next));
            list_to_top();
        }
    };
    let open_track = Callback::new(move |track: Track| {
        choice.extra.set(Some(track));
        choose_tab(Tab::Track(track));
        // On the next frame, when the tab is there.
        request_animation_frame(focus_open_tab);
    });
    let on_pick = Callback::new(move |island: IslandRef| {
        state.refusal.set(None);
        choice.pick.set(Some(island));
    });

    let list = move || match track.get() {
        Some(id) => outline
            .with_value(|o| {
                find_track(o, id)
                    .map(|track| track_list(lang, track, rows, picked.into(), on_pick, actions))
            })
            .into_any(),
        None => outline.with_value(|o| yours.with(|yours| other_list(lang, o, yours, open_track))),
    };
    // The note on switching tracks, when this pick would switch it.
    let switches = Memo::new(move |_| {
        ok.get()
            && picked.with(|pick| {
                pick.as_ref()
                    .is_some_and(|p| switches_track(p, player.mine, player.guest))
            })
    });
    let note = move || {
        switches.get().then(|| {
            view! {
                <p class="dk-note">
                    <Glyph icon=Icon::Info />
                    <span><b>{t(lang, "dock-switch-title")}"."</b>" "{t(lang, "dock-switch-note")}</span>
                </p>
            }
        })
    };
    let refused = move || {
        state.refusal.get().map(|reason| {
            let text = outline.with_value(|o| refusal_text(lang, Some(o), &reason));
            view! {
                <div class="dk-refused" role="alert"><Glyph icon=Icon::Lock /><span>{text}</span></div>
            }
        })
    };

    // The footer: the destination, the way back and "Set sail".
    let dest = move || {
        let place = rows.with(|rows| {
            let picked = picked.get().filter(|_| ok.get())?;
            let row = rows.iter().find(|r| r.island == picked)?;
            Some(island_place(lang, &row.name))
        });
        let line = track.get().and_then(|id| {
            outline.with_value(|o| find_track(o, id).map(|track| track_label(lang, track)))
        });
        match (place, line) {
            (Some(place), Some(line)) => format!("{place} · {line}"),
            _ => t(lang, "dock-sail-locked"),
        }
    };
    let sail = Callback::new(move |()| {
        if let Some(island) = picked.get_untracked().filter(|_| ok.get_untracked()) {
            actions.sail.run(Place::Island(island));
        }
    });
    // On an island, one press goes home, whatever the tab and the pick.
    let home = player
        .place
        .with_value(|place| home_button(lang, place.here.as_ref(), state.waiting, actions.sail));

    // The map: the chosen track outlined, the picked island ringed.
    let base = Memo::new(move |_| outline.with_value(|o| map_view(o, player, state)));
    let map = Memo::new(move |_| {
        let mut view = base.get();
        view.selected = track.get();
        let pick = picked.get().filter(|_| ok.get());
        view.pick = pick.and_then(|p| outline.with_value(|o| map_island(o, &p)));
        view
    });
    let open_whole = Callback::new(move |()| whole.set(true));

    // Built again only when a tab comes or goes; what is in it follows the
    // open one.
    let panel = move || {
        let names_of_tabs: Vec<(Tab, Signal<String>)> = outline.with_value(|o| {
            shown_tabs.with(|tabs| {
                tabs.iter()
                    .map(|view| {
                        let name = tab_name(lang, o, view, player.mine);
                        (view.tab, Signal::from(name))
                    })
                    .collect()
            })
        });
        let names = names.clone();
        view! {
            <Tabs label=t(lang, "dock-tabs") tabs=names_of_tabs open=open
                on_open=Callback::new(choose_tab)>
                <div class="dk-cols">
                    <div class="dk-list">{list}{note}</div>
                    <DockMap lang=lang view=map.into() names=names theme=state.theme
                        open_whole=open_whole />
                </div>
            </Tabs>
        }
    };
    view! {
        {panel}
        {refused}
        <div class="dk-foot">
            <p class="dk-dest"><span>{t(lang, "dock-dest")}</span>" "<b>{dest}</b></p>
            {home}
            <Button label=t(lang, "dock-sail") icon=Icon::Boat kind=ButtonKind::Main
                off=Signal::derive(move || !ok.get() || state.waiting.get()) on_press=sail />
        </div>
    }
}

/// What "Quick return" does from where the player is: sails to the plaza.
/// `None` in the plaza, where there is nowhere to return to.
fn quick_return(here: Option<&IslandRef>, sail: Callback<Place>) -> Option<Callback<()>> {
    // Book ch. 6 (Option): `map` runs only when there is an island.
    here.map(|_| Callback::new(move |()| sail.run(Place::Plaza)))
}

/// The "Quick return" button of the footer, if the player is on an island.
fn home_button(
    lang: Lang,
    here: Option<&IslandRef>,
    waiting: RwSignal<bool>,
    sail: Callback<Place>,
) -> Option<AnyView> {
    quick_return(here, sail).map(|go_home| {
        let label = t(lang, "dock-quick-return");
        let name = format!("{label}: {}", t(lang, "minimap-plaza"));
        view! { <Button label=label icon=Icon::Back off=waiting name=name on_press=go_home /> }
            .into_any()
    })
}

/// A track's islands in order, then how many are still to come.
///
/// The rows are built once for a track; each one follows its own state.
fn track_list(
    lang: Lang,
    track: &TrackOutline,
    rows: Memo<Vec<IslandRow>>,
    picked: Signal<Option<IslandRef>>,
    on_pick: Callback<IslandRef>,
    actions: DockActions,
) -> AnyView {
    let islands = (0..track.islands.len())
        .map(|i| {
            let row = Memo::new(move |_| rows.with(|rows| rows.get(i).cloned()));
            move || {
                row.get()
                    .map(|row| island_row(lang, &row, picked, on_pick, actions.sign_in))
            }
        })
        .collect_view();
    let planned = planned_count(track);
    let planned = (planned > 0).then(|| {
        let text = t_args(lang, "dock-planned", &[("count", Arg::Num(planned as i64))]);
        view! { <p class="dk-planned">{text}</p> }
    });
    view! {
        <h3>{track_label(lang, track)}</h3>
        {islands}
        {planned}
    }
    .into_any()
}

/// The tracks that are not yours: a card opens a track's own tab.
fn other_list(
    lang: Lang,
    outline: &Outline,
    yours: &[Track],
    open_track: Callback<Track>,
) -> AnyView {
    let others = other_tracks(outline, yours);
    if others.is_empty() {
        return view! {
            <EmptyState mark=Mark::Icon(Icon::Boat)>
                <div>{t(lang, "dock-no-other")}</div>
            </EmptyState>
        }
        .into_any();
    }
    let cards = others
        .into_iter()
        .map(|track| {
            let id = track.track;
            let label = format!("{} · {}", track.name, t(lang, "dock-track-go"));
            let count = t_args(
                lang,
                "dock-track-islands",
                &[("count", Arg::Num(track.islands.len() as i64))],
            );
            let colours = swatch(id)
                .into_iter()
                .map(|colour| view! { <i style:background=colour></i> })
                .collect_view();
            view! {
                <button class="dk-isl" type="button" aria-label=label
                    on:click=move |_| open_track.run(id)>
                    <span class="dk-sw" aria-hidden="true">{colours}</span>
                    <span class="dk-it"><b>{track.name.clone()}</b><small>{count}</small></span>
                    <Glyph icon=Icon::Right />
                </button>
            }
        })
        .collect_view();
    view! {
        <h3>{t(lang, "dock-switch-title")}</h3>
        {cards}
    }
    .into_any()
}

/// One island's row: a button to pick it when one may sail there; a
/// locked or coming-soon row otherwise; a guest's with "Sign in".
fn island_row(
    lang: Lang,
    row: &IslandRow,
    picked: Signal<Option<IslandRef>>,
    on_pick: Callback<IslandRef>,
    sign_in: Callback<()>,
) -> AnyView {
    let name = island_place(lang, &row.name);
    // "JVM Island: Locked · …", for screen readers.
    let said = |state: &str| {
        let args = [("place", Arg::Text(&name)), ("state", Arg::Text(state))];
        t_args(lang, "dock-island-aria", &args)
    };
    match &row.state {
        IslandState::SignIn => {
            let aria = said(&t(lang, "island-locked"));
            view! {
                <div class="dk-isl off" role="group" aria-label=aria>
                    <Glyph icon=Icon::Lock />
                    <span class="dk-it">
                        <b>{name}</b>
                        <small>{guest_text(lang, "dock-guest-locked")}</small>
                    </span>
                    <Button label=guest_text(lang, "chat-guest-sign-in") on_press=sign_in />
                </div>
            }
            .into_any()
        }
        IslandState::Locked { before } => {
            let why = t_args(lang, "dock-locked-boss", &[("island", Arg::Text(before))]);
            let aria = said(&format!("{} · {why}", t(lang, "island-locked")));
            view! {
                <button class="dk-isl off" type="button" aria-disabled="true" aria-label=aria>
                    <Glyph icon=Icon::Lock />
                    <span class="dk-it"><b>{name}</b><small>{why}</small></span>
                </button>
            }
            .into_any()
        }
        // Open by progress, but with no map to land on yet: only "Coming
        // soon", so the row does not say "Open" too.
        IslandState::Soon => view! {
            <div class="dk-isl off">
                <Glyph icon=Icon::Clock />
                <span class="dk-it"><b>{name}</b><small>{t(lang, "wm-planned")}</small></span>
            </div>
        }
        .into_any(),
        // Where the player is: shown, but not a destination, so no handler.
        IslandState::Here => view! {
            <button class="dk-isl here" type="button" aria-disabled="true">
                <Glyph icon=Icon::Dot />
                <span class="dk-it"><b>{name}</b><small>{t(lang, "dock-here")}</small></span>
            </button>
        }
        .into_any(),
        IslandState::Visited | IslandState::Open => {
            let key = if row.state == IslandState::Visited {
                "wm-visited"
            } else {
                "island-open"
            };
            let word = t(lang, key);
            let of_press = row.island.clone();
            let island = row.island.clone();
            let on = Memo::new(move |_| picked.with(|p| p.as_ref() == Some(&island)));
            // The chosen one also says how long the trip is.
            let sub = move || {
                if on.get() {
                    let trip = t_args(lang, "dock-trip", &[("s", Arg::Num(CROSSING_S))]);
                    format!("{word} · {trip}")
                } else {
                    word.clone()
                }
            };
            view! {
                <button class="dk-isl" type="button" aria-pressed=move || on.get().to_string()
                    on:click=move |_| on_pick.run(of_press.clone())>
                    <Glyph icon=Icon::Anchor />
                    <span class="dk-it"><b>{name}</b><small>{sub}</small></span>
                </button>
            }
            .into_any()
        }
    }
}

#[cfg(test)]
mod tests;
