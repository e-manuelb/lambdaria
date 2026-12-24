//! The lesson catalog (M3 Task 15), in the look of the approved interface
//! (M4.6 Task 11): a window over the darkened world, the whole screen on a
//! phone. A tab for the core, one for the player's own track and one for the
//! others; in each track, the islands' trail with their states on the left,
//! and the masters and bosses of the chosen island on the right.
//!
//! Every state shown comes from the server's `Progress` frame read through
//! `shared::progress`, the same rules the server judges with; the catalog
//! only draws them (ADR 031). The rules below are plain Rust, tested on the
//! host.

use std::rc::Rc;

use lambdaria_shared::content::{BossId, IslandRef, MasterId, Track};
use lambdaria_shared::lesson::{BossOutline, IslandOutline, MasterOutline, Outline, TrackOutline};
use lambdaria_shared::progress::{self, Missing, Progress};
use lambdaria_shared::protocol::Look;
use leptos::html::{Button as ButtonTag, Canvas, Div};
use leptos::prelude::*;
// `Track` above is a language's track; this is the trait with that name,
// for `.track()` on a signal.
use leptos::prelude::Track as _;
use wasm_bindgen::JsCast;
use web_sys::{HtmlElement, ScrollIntoViewOptions, ScrollLogicalPosition};

use crate::i18n::{Arg, Lang, t, t_args};
use crate::render::topdown::sprite::{SPRITE_H, SPRITE_W};
use crate::study::Study;
use crate::ui::icon::{Glyph, Icon};
use crate::ui::parts::{Button, ButtonKind, Chip, EmptyState, Mark, Panel, Tabs, TitleBar, Tone};
use crate::ui::player_card::DrawPortrait;
use crate::ui::sanction::{guest_text, is_banned_guest};

/// An open book: the Lessons button and the catalog's title.
pub const BOOK_ICON: &str = concat!(
    r#"<path d="M3.5 5.5c2.8-1.2 5.8-1 8.5.9 2.7-1.9 5.7-2.1 8.5-.9V19c-2.8-1.2-5.8-1-8.5.9"#,
    r#"-2.7-1.9-5.7-2.1-8.5-.9z"/><path d="M12 6.4v13.4"/>"#
);
/// A padlock.
pub const LOCK_ICON: &str = r#"<rect x="5" y="10.5" width="14" height="9.5" rx="2"/><path d="M8.5 10.5V8a3.5 3.5 0 0 1 7 0v2.5"/>"#;
/// A tick in a circle: done, beaten.
pub const CHECK_CIRCLE_ICON: &str =
    r#"<circle cx="12" cy="12" r="8.5"/><path d="M8 12.3l2.7 2.7L16.2 9.5"/>"#;
/// Something fetched from the server: on its way, failed, or here.
#[derive(Debug, Clone, PartialEq)]
pub enum Load<T> {
    Loading,
    Failed,
    Ready(T),
}

/// The tracks shown as tabs: the core first, then the player's own track
/// (`mine`, none for a guest), then the others in the outline's order.
/// A track without islands is not shown.
pub fn tabs(outline: &Outline, mine: Option<Track>) -> Vec<&TrackOutline> {
    // Book ch. 13 (iterators): `filter` keeps the tracks with islands; the
    // three passes below put them in the catalog's order.
    let shown = || outline.tracks.iter().filter(|t| !t.islands.is_empty());
    let rank = |track: Track| match track {
        Track::Core => 0,
        t if Some(t) == mine => 1,
        _ => 2,
    };
    let mut tracks: Vec<&TrackOutline> = shown().collect();
    // A stable sort keeps the outline's order inside each rank.
    tracks.sort_by_key(|t| rank(t.track));
    tracks
}

/// What opens a locked island: the boss, or the bosses, of the island
/// before it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LockReason {
    Boss(String),
    Bosses { count: usize, island: String },
}

/// An island as the catalog shows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum IslandState {
    Open,
    /// Open, and every boss of it beaten.
    Cleared,
    /// Closed; the reason is `None` when the island before has no bosses
    /// in this content (an import without the quiz).
    Locked(Option<LockReason>),
    /// A guest beyond the first island of the track: sign in to play it.
    SignIn,
}

impl IslandState {
    /// Not to be played yet, whatever would open it.
    fn closed(&self) -> bool {
        matches!(self, IslandState::Locked(_) | IslandState::SignIn)
    }
}

/// The islands of `track` in order, each with its state for `progress`.
/// A guest plays only the first island of each track.
pub fn island_states<'a>(
    outline: &Outline,
    track: &'a TrackOutline,
    progress: &Progress,
    guest: bool,
) -> Vec<(&'a IslandOutline, IslandState)> {
    let open = progress::open_islands(outline, progress);
    let mut islands: Vec<&IslandOutline> = track.islands.iter().collect();
    islands.sort_by_key(|island| island.order);
    let mut states = Vec::with_capacity(islands.len());
    // Book ch. 13 (iterators): `enumerate` gives each island's position,
    // so the one before it can be looked up for the lock reason.
    for (i, island) in islands.iter().enumerate() {
        let state = if guest && !progress::guest_may_play(outline, &island.island) {
            IslandState::SignIn
        } else if open.contains(&island.island) {
            let beaten = !island.bosses.is_empty()
                && island
                    .bosses
                    .iter()
                    .all(|boss| progress.bosses.contains(&boss.id));
            if beaten {
                IslandState::Cleared
            } else {
                IslandState::Open
            }
        } else {
            let before = i.checked_sub(1).and_then(|j| islands.get(j));
            IslandState::Locked(before.and_then(|b| lock_reason(b)))
        };
        states.push((*island, state));
    }
    states
}

fn lock_reason(before: &IslandOutline) -> Option<LockReason> {
    match before.bosses.as_slice() {
        [] => None,
        [boss] => Some(LockReason::Boss(boss.name.clone())),
        bosses => Some(LockReason::Bosses {
            count: bosses.len(),
            island: before.name.clone(),
        }),
    }
}

/// The extra chapter's tag on a master's row.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Extra {
    /// It opens after the last required chapter.
    AtTheEnd,
    Available,
    Done,
}

impl Extra {
    /// The extra's state when it is done (`extra_done`) and when every
    /// required chapter is done (`full`); the catalog chip and the
    /// dialogue's chapter list share it.
    pub fn new(extra_done: bool, full: bool) -> Extra {
        // Book ch. 6 (match): a tuple of the two flags, the done extra
        // first whatever the required chapters say.
        match (extra_done, full) {
            (true, _) => Extra::Done,
            (false, true) => Extra::Available,
            (false, false) => Extra::AtTheEnd,
        }
    }
}

/// A master's row: its chapters done, the review mark and the extra.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MasterRow {
    pub done: u8,
    pub total: u8,
    /// Its spaced review is due (accounts only).
    pub review: bool,
    /// `None` for a master without an extra chapter.
    pub extra: Option<Extra>,
}

impl MasterRow {
    /// Every required chapter is done.
    pub fn full(&self) -> bool {
        self.done >= self.total
    }
}

/// The row of `master` for `progress` and the due reviews.
pub fn master_row(master: &MasterOutline, progress: &Progress, due: &[MasterId]) -> MasterRow {
    let chapters = progress
        .chapters
        .get(&master.id)
        .copied()
        .unwrap_or_default();
    let done = chapters.required_done.min(master.required_chapters);
    let full = done >= master.required_chapters;
    let extra = master
        .has_extra
        .then_some(Extra::new(chapters.extra_done, full));
    MasterRow {
        done,
        total: master.required_chapters,
        review: due.contains(&master.id),
        extra,
    }
}

/// A boss as the catalog shows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BossState {
    Beaten,
    Available,
    /// This many masters it requires are not done.
    MissingMasters(usize),
    /// A boss it requires is not beaten: its name.
    MissingBoss(String),
    /// Its island is closed (not drawn in practice: a closed island shows
    /// no bosses).
    Locked,
}

/// The state of `boss`, by `shared::progress::boss_available`.
pub fn boss_state(outline: &Outline, progress: &Progress, boss: &BossOutline) -> BossState {
    if progress.bosses.contains(&boss.id) {
        return BossState::Beaten;
    }
    // Book ch. 6 (match on `Result`): `Ok` means it can be fought; each
    // `Err` says what is missing.
    match progress::boss_available(outline, progress, &boss.id) {
        Ok(()) => BossState::Available,
        Err(Missing::Masters(masters)) => BossState::MissingMasters(masters.len()),
        Err(Missing::Bosses(bosses)) => match bosses.first() {
            Some(id) => BossState::MissingBoss(boss_name(outline, id)),
            None => BossState::Locked,
        },
        Err(Missing::IslandLocked(_) | Missing::UnknownBoss) => BossState::Locked,
    }
}

/// The name of boss `id` in the outline, or its id.
fn boss_name(outline: &Outline, id: &BossId) -> String {
    outline
        .tracks
        .iter()
        .flat_map(|t| &t.islands)
        .flat_map(|i| &i.bosses)
        .find(|b| &b.id == id)
        .map_or_else(|| id.to_string(), |b| b.name.clone())
}

/// The master `id` of the outline.
pub fn find_master<'a>(outline: &'a Outline, id: &MasterId) -> Option<&'a MasterOutline> {
    outline
        .tracks
        .iter()
        .flat_map(|t| &t.islands)
        .flat_map(|i| &i.masters)
        .find(|m| &m.id == id)
}

/// The catalog's tabs: the core, the player's own track, the other ones.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CatalogTab {
    Core,
    Yours,
    Others,
}

impl CatalogTab {
    /// The tab that has `track`, for a player whose own is `mine`.
    pub fn of(track: Track, mine: Option<Track>) -> CatalogTab {
        match track {
            Track::Core => CatalogTab::Core,
            track if Some(track) == mine => CatalogTab::Yours,
            _ => CatalogTab::Others,
        }
    }

    /// The Fluent key of its name.
    fn key(self) -> &'static str {
        match self {
            CatalogTab::Core => "catalog-tab-core",
            CatalogTab::Yours => "catalog-your-track",
            CatalogTab::Others => "catalog-tracks",
        }
    }
}

/// The island a track opens on: the first one open and not finished, else
/// the last one finished, else the first.
pub fn opens_on<I>(states: &[(I, IslandState)]) -> Option<&I> {
    // Book ch. 13 (iterators): `find` stops at the first island that fits, so
    // the ones after it are not looked at; `rev` starts from the end.
    let first = states.iter().find(|(_, state)| *state == IslandState::Open);
    let last = || {
        let done = |(_, state): &&(I, IslandState)| *state == IslandState::Cleared;
        states.iter().rev().find(done)
    };
    // Book ch. 4 (borrowing): what comes back is a reference into `states`,
    // so nothing is copied, and `states` cannot change while it is in use.
    first
        .or_else(last)
        .or(states.first())
        .map(|(island, _)| island)
}

/// The island on the screen: the one the player picked, while it is in this
/// track, else the one the track opens on. Without a pick it follows the
/// progress, which may come after the catalog opened.
pub fn chosen<I: Clone + PartialEq>(states: &[(I, IslandState)], picked: Option<&I>) -> Option<I> {
    picked
        .filter(|picked| states.iter().any(|(island, _)| island == *picked))
        .or_else(|| opens_on(states))
        .cloned()
}

/// What the line under the title says of a track.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Now {
    /// On this island, with masters to beat before a boss.
    Masters { island: String, count: usize },
    /// On this island, with a boss that can be fought.
    Boss { island: String },
    /// On this island, and nothing to add (it has no boss).
    Island(String),
    /// Every island is finished.
    AllDone,
}

/// The line for a track whose islands stand as `states`; `None` when a
/// guest finished the one island open to guests.
pub fn now(
    outline: &Outline,
    states: &[(&IslandOutline, IslandState)],
    progress: &Progress,
) -> Option<Now> {
    let Some((island, _)) = states.iter().find(|(_, s)| *s == IslandState::Open) else {
        let all = !states.is_empty() && states.iter().all(|(_, s)| *s == IslandState::Cleared);
        return all.then_some(Now::AllDone);
    };
    let name = island.name.clone();
    let bosses: Vec<BossState> = island
        .bosses
        .iter()
        .map(|boss| boss_state(outline, progress, boss))
        .collect();
    if bosses.contains(&BossState::Available) {
        return Some(Now::Boss { island: name });
    }
    // Book ch. 13 (iterators): `filter_map` keeps the numbers of the bosses
    // that wait for masters, and `min` is the boss that is nearest.
    let missing = bosses.iter().filter_map(|state| match state {
        BossState::MissingMasters(count) => Some(*count),
        _ => None,
    });
    Some(match missing.min() {
        Some(count) => Now::Masters {
            island: name,
            count,
        },
        None => Now::Island(name),
    })
}

/// The master to go on with: the first one begun and not finished, else the
/// first not begun.
pub fn next_master(rows: &[MasterRow]) -> Option<usize> {
    let begun = rows.iter().position(|row| row.done > 0 && !row.full());
    begun.or_else(|| rows.iter().position(|row| !row.full()))
}

/// The Fluent key of the button that opens a master.
pub fn open_key(row: &MasterRow) -> &'static str {
    match row.done {
        _ if row.full() => "master-open",
        0 => "battle-start",
        _ => "master-continue",
    }
}

/// The portrait drawer, kept where the views can reach it.
// `LocalStorage`: the closure is an `Rc`, which never leaves the page's
// one thread; the `StoredValue` handle itself is `Copy` and may go
// anywhere, so views can capture it.
pub type Drawer = StoredValue<DrawPortrait, LocalStorage>;

/// Everything the catalog asks of the game around it. Every field is a
/// `Copy` handle, so each button's closure takes its own copy.
#[derive(Clone, Copy)]
pub struct CatalogActions {
    pub open_master: Callback<MasterId>,
    pub fight: Callback<BossId>,
    pub retry: Callback<()>,
    pub sign_in: Callback<()>,
    pub close: Callback<()>,
    /// Starts the spaced review of a master.
    pub review: Callback<MasterId>,
}

// The texts below are written once, in the language of the moment the
// catalog opens: the language does not change while playing (it is the
// plaza's), and plain text keeps the `.wasm` much smaller than one
// reactive closure per label.

/// The loading line, or the error with "Try again", for the screens still in
/// the old look (the battle, the backpack, the boatman, the workshop).
pub fn load_message(lang: Lang, failed: bool, retry: Callback<()>) -> AnyView {
    if failed {
        view! {
            <div class="cat-msg">
                <p role="alert">{t(lang, "lessons-error")}</p>
                <button class="btn ghost small" type="button" on:click=move |_| retry.run(())>
                    {t(lang, "lessons-retry")}
                </button>
            </div>
        }
        .into_any()
    } else {
        view! { <p class="cat-msg" role="status">{t(lang, "lessons-loading")}</p> }.into_any()
    }
}

/// The catalog's window; it opens on the core's tab.
#[component]
pub fn Catalog(
    lang: RwSignal<Lang>,
    outline: RwSignal<Load<Rc<Outline>>, LocalStorage>,
    study: RwSignal<Study>,
    /// A guest: no account, so no "Your track" and the guest rules.
    guest: bool,
    mine: Option<Track>,
    actions: CatalogActions,
) -> impl IntoView {
    let l = lang.get_untracked();
    let close = actions.close;
    let window = NodeRef::<Div>::new();
    // As it opens, and when the button that had the focus goes away ("Try
    // again" with the error, a master's with new progress): the focus stays
    // in the window. A lost focus lands on the page's body.
    Effect::new(move |opened: Option<bool>| {
        outline.track();
        study.track();
        let Some(window) = window.get() else {
            return false;
        };
        let lost = document()
            .active_element()
            .is_none_or(|focused| focused.tag_name() == "BODY");
        if lost || opened != Some(true) {
            let _ = window.focus();
        }
        true
    });
    let body = move || match outline.get() {
        Load::Loading => message(l, close, Mark::Loading, "status", "lessons-loading", None),
        Load::Failed => message(
            l,
            close,
            Mark::Icon(Icon::Warn),
            "alert",
            "lessons-error",
            Some(actions.retry),
        ),
        Load::Ready(outline) if tabs(&outline, mine).is_empty() => message(
            l,
            close,
            Mark::Icon(Icon::Book),
            "status",
            "catalog-empty",
            None,
        ),
        Load::Ready(outline) => view! {
            <Tracks lang=l outline=outline study=study guest=guest mine=mine actions=actions />
        }
        .into_any(),
    };
    view! {
        <div class="les-veil" on:click=move |_| close.run(())></div>
        <div class="les" role="dialog" aria-modal="true" aria-labelledby="les-title"
            tabindex="-1" node_ref=window
            on:keydown=move |e| {
                // The game listens to the keys on the window, and the
                // character must not walk behind the catalog. Esc goes on:
                // the app closes with it.
                if e.key() != "Escape" {
                    e.stop_propagation();
                }
                if e.key() == "Tab"
                    && let Some(window) = window.get_untracked()
                    && wrap_focus(&window, e.shift_key())
                {
                    e.prevent_default();
                }
            }>
            <Panel>{body}</Panel>
        </div>
    }
}

/// Tab at an end of the window: moves the focus to the other end and says
/// so. Anywhere else the browser moves it, in the order of the page.
fn wrap_focus(window: &HtmlElement, back: bool) -> bool {
    let Ok(found) = window.query_selector_all("button, [tabindex='0']") else {
        return false;
    };
    // What Tab stops at: not the closed tabs (`tabindex="-1"`), nor what is
    // hidden, such as the closed list of islands on a phone.
    let stops: Vec<HtmlElement> = (0..found.length())
        .filter_map(|n| found.item(n)?.dyn_into().ok())
        .filter(|stop: &HtmlElement| stop.tab_index() >= 0 && stop.offset_parent().is_some())
        .collect();
    let focused = document().active_element();
    let is_focused = |place: &HtmlElement| focused.as_ref() == Some(place.as_ref());
    let at = if is_focused(window) {
        Place::Window
    } else {
        match stops.iter().position(is_focused) {
            Some(n) => Place::Stop(n),
            None => return false,
        }
    };
    let Some(stop) = wrap_tab(at, stops.len(), back).and_then(|n| stops.get(n)) else {
        return false;
    };
    stop.focus().is_ok()
}

/// Where the focus is as Tab is pressed.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Place {
    /// The window itself, which has the focus as it opens: before the first
    /// stop.
    Window,
    Stop(usize),
}

/// The stop Tab must go to by hand, of `count`, or `None` while the
/// browser's own next one is still in the window. `back` is Shift+Tab.
fn wrap_tab(at: Place, count: usize, back: bool) -> Option<usize> {
    // Book ch. 9 (`?` on an `Option`): with no stops, `count - 1` would
    // overflow; `checked_sub` gives `None`, which `?` returns at once.
    let last = count.checked_sub(1)?;
    match (at, back) {
        (Place::Window | Place::Stop(0), true) => Some(last),
        (Place::Stop(n), false) if n == last => Some(0),
        _ => None,
    }
}

/// The window with only a message: loading, failed or without lessons.
fn message(
    lang: Lang,
    close: Callback<()>,
    mark: Mark,
    role: &'static str,
    key: &'static str,
    retry: Option<Callback<()>>,
) -> AnyView {
    view! {
        <TitleBar title=t(lang, "hud-lessons") icon=Icon::Book id="les-title"
            close_label=t(lang, "dialog-close") on_close=close />
        <div class="les-msg">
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

/// The tabs and, in the open one, a track: its islands and the chosen one.
#[component]
fn Tracks(
    lang: Lang,
    outline: Rc<Outline>,
    study: RwSignal<Study>,
    guest: bool,
    mine: Option<Track>,
    actions: CatalogActions,
) -> impl IntoView {
    let shown: Vec<(CatalogTab, Track, String)> = tabs(&outline, mine)
        .into_iter()
        .map(|t| (CatalogTab::of(t.track, mine), t.track, t.name.clone()))
        .collect();
    // The tracks come in the tabs' order, so `dedup` leaves each tab once.
    let mut open_tabs: Vec<CatalogTab> = shown.iter().map(|(tab, ..)| *tab).collect();
    open_tabs.dedup();
    let others: Vec<(Track, String)> = shown
        .iter()
        .filter(|(tab, ..)| *tab == CatalogTab::Others)
        .map(|(_, track, name)| (*track, name.clone()))
        .collect();

    // What the player chose: a tab, one of the other tracks, an island.
    let tab = RwSignal::new(open_tabs.first().copied().unwrap_or(CatalogTab::Core));
    let other = RwSignal::new(first_with_masters(&outline, &others));
    let picked = RwSignal::new(None::<IslandRef>);
    let track = Memo::new(move |_| match tab.get() {
        CatalogTab::Core => Some(Track::Core),
        CatalogTab::Yours => mine,
        CatalogTab::Others => other.get(),
    });

    // The outline stays here for the closures below. Each borrows it for a
    // moment (`with_value`) and copies out only what it shows.
    let outline = StoredValue::new_local(outline);
    // Book ch. 13 (closures): a `Memo` runs its closure again when what it
    // read changes, and wakes its own readers only when the result differs.
    // So an answer that changes nothing here redraws nothing.
    let seen = Memo::new(move |_| {
        study.with(|study| (study.progress().clone(), study.reviews_due().to_vec()))
    });
    let states = Memo::new(move |_| {
        track.get().map_or_else(Vec::new, |track| {
            in_track(outline, track, |outline, track| {
                seen.with(|(progress, _)| {
                    island_states(outline, track, progress, guest)
                        .into_iter()
                        .map(|(island, state)| (island.island.clone(), state))
                        .collect()
                })
            })
        })
    });
    let shows =
        Memo::new(move |_| states.with(|states| picked.with(|p| chosen(states, p.as_ref()))));

    let title = move || {
        let track = track.get();
        let name = shown.iter().find(|(_, t, _)| Some(*t) == track);
        match name {
            // The core is not a language, and its name says so by itself.
            Some((CatalogTab::Core, _, name)) => name.clone(),
            Some((.., name)) => t_args(lang, "catalog-title", &[("track", Arg::Text(name))]),
            None => t(lang, "hud-lessons"),
        }
    };
    let count = move || {
        states.with(|states| {
            let done = states.iter().filter(|(_, s)| *s == IslandState::Cleared);
            let (a, b) = (done.count() as i64, states.len() as i64);
            t_args(
                lang,
                "catalog-count",
                &[("a", Arg::Num(a)), ("b", Arg::Num(b))],
            )
        })
    };
    let line = move || {
        let track = track.get()?;
        let line = in_track(outline, track, |outline, track| {
            seen.with(|(progress, _)| {
                now(
                    outline,
                    &island_states(outline, track, progress, guest),
                    progress,
                )
            })
        })?;
        Some(view! { <p class="les-now">{now_text(lang, &line)}</p> })
    };

    // Starts a track, or an island, at its top.
    let right = NodeRef::<Div>::new();
    Effect::new(move |_| {
        track.track();
        shows.track();
        if let Some(right) = right.get_untracked() {
            right.set_scroll_top(0);
        }
    });

    let note = guest_note(lang, guest, actions.sign_in);
    let pick_track = move || {
        // A single other track needs no choice: the title names it.
        if tab.get() != CatalogTab::Others || others.len() < 2 {
            return None;
        }
        let buttons: Vec<_> = others
            .iter()
            .map(|(track, name)| {
                let track = *track;
                view! {
                    <Button label=name.clone()
                        pressed=Signal::derive(move || other.get() == Some(track))
                        on_press=Callback::new(move |()| go_to(other, Some(track), picked)) />
                }
            })
            .collect();
        Some(view! {
            <div class="les-pick" role="group" aria-label=t(lang, "catalog-tracks")>{buttons}</div>
        })
    };
    let island = move || {
        let (track, shows) = (track.get()?, shows.get()?);
        in_track(outline, track, |outline, track| {
            let island = track.islands.iter().find(|i| i.island == shows)?;
            let state = state_of(states, &shows)?;
            Some(seen.with(|(progress, due)| {
                island_view(lang, outline, progress, due, island, state, mine, actions)
            }))
        })
    };
    let tab_names = open_tabs
        .into_iter()
        .map(|tab| (tab, Signal::from(t(lang, tab.key()))))
        .collect();
    view! {
        <TitleBar title=Signal::derive(title) icon=Icon::Book id="les-title"
            close_label=t(lang, "dialog-close") on_close=actions.close>
            <span class="les-count"><Chip>{count}</Chip></span>
        </TitleBar>
        {line}
        <Tabs label=t(lang, "catalog-tracks") tabs=tab_names open=tab
            on_open=Callback::new(move |to| go_to(tab, to, picked))>
            {note}
            {pick_track}
            <div class="les-cols">
                <Trail lang=lang outline=outline track=track states=states shows=shows
                    on_pick=Callback::new(move |island| picked.set(Some(island))) />
                <div class="les-right" node_ref=right>{island}</div>
            </div>
        </Tabs>
    }
}

/// The card that tells a guest where the progress is kept, with the way to
/// sign in. "Moves to your account when you sign in" is not for a banned one.
fn guest_note(lang: Lang, guest: bool, sign_in: Callback<()>) -> Option<impl IntoView> {
    (guest && !is_banned_guest()).then(|| {
        view! {
            <div class="les-card les-guest">
                <Glyph icon=Icon::Info />
                <p>{t(lang, "catalog-guest-note")}</p>
                <Button label=t(lang, "chat-guest-sign-in") kind=ButtonKind::Main
                    on_press=sign_in />
            </div>
        }
    })
}

/// Opens `to`, a tab or one of the other tracks, on the island it opens on by
/// itself. Pressing the one already open changes nothing, so the island the
/// player picked stays.
// Book ch. 10 (trait bounds): `PartialEq` lets it compare the two places, and
// a signal asks for the others.
fn go_to<T: PartialEq + Send + Sync + 'static>(
    place: RwSignal<T>,
    to: T,
    picked: RwSignal<Option<IslandRef>>,
) {
    if place.with_untracked(|open| *open != to) {
        picked.set(None);
        place.set(to);
    }
}

/// The track the last tab opens on: the first of `others` with a master to
/// talk to, else the first one.
fn first_with_masters(outline: &Outline, others: &[(Track, String)]) -> Option<Track> {
    let taught = |track: Track| {
        let found = outline.tracks.iter().find(|t| t.track == track);
        found.is_some_and(|t| t.islands.iter().any(|i| !i.masters.is_empty()))
    };
    others
        .iter()
        .find(|(track, _)| taught(*track))
        .or(others.first())
        .map(|(track, _)| *track)
}

/// Runs `read` on the outline and one of its tracks, or gives the empty
/// value of its answer when the outline lacks that track.
fn in_track<T: Default>(
    outline: StoredValue<Rc<Outline>, LocalStorage>,
    track: Track,
    read: impl FnOnce(&Outline, &TrackOutline) -> T,
) -> T {
    outline.with_value(|outline| {
        let track = outline.tracks.iter().find(|t| t.track == track);
        track.map(|track| read(outline, track)).unwrap_or_default()
    })
}

/// The islands of a track with their states, as the screen keeps them.
type States = Memo<Vec<(IslandRef, IslandState)>>;

/// The state of `island`, or `None` when another track is on the screen.
fn state_of(states: States, island: &IslandRef) -> Option<IslandState> {
    states.with(|states| {
        let found = states.iter().find(|(i, _)| i == island);
        found.map(|(_, state)| state.clone())
    })
}

/// The words of the line under the title.
fn now_text(lang: Lang, now: &Now) -> String {
    match now {
        Now::Masters { island, count } => t_args(
            lang,
            "catalog-now",
            &[("name", Arg::Text(island)), ("n", Arg::Num(*count as i64))],
        ),
        Now::Boss { island } => t_args(lang, "catalog-now-boss", &[("name", Arg::Text(island))]),
        Now::Island(island) => t_args(lang, "catalog-now-island", &[("name", Arg::Text(island))]),
        Now::AllDone => t(lang, "catalog-now-done"),
    }
}

/// The islands in order. On a phone only the chosen one shows, as a button
/// that opens the others.
///
/// The rows are built once for a track. What changes in them (the state, the
/// choice) changes in place, so the focus stays on the row just pressed.
#[component]
fn Trail(
    lang: Lang,
    outline: StoredValue<Rc<Outline>, LocalStorage>,
    track: Memo<Option<Track>>,
    states: States,
    shows: Memo<Option<IslandRef>>,
    on_pick: Callback<IslandRef>,
) -> impl IntoView {
    // Whether a phone shows all the islands.
    let open = RwSignal::new(false);
    // Another track starts closed.
    Effect::new(move |_| {
        track.track();
        open.set(false);
    });
    // The chosen island's row may be below the ones that fit, as when every
    // island is done and the last one is on the screen. On the next frame,
    // when the rows show the new choice.
    let list = NodeRef::<Div>::new();
    Effect::new(move |_| {
        shows.track();
        request_animation_frame(move || {
            // `try_`: the frame comes after this code, and a tab in the background gets none until
            // the player is back on it. The window may be closed by then and `list` gone with it.
            let row = list
                .try_get_untracked()
                .flatten()
                .and_then(|list| list.query_selector("[aria-pressed=true]").ok()?);
            if let Some(row) = row {
                let nearest = ScrollIntoViewOptions::new();
                nearest.set_block(ScrollLogicalPosition::Nearest);
                row.scroll_into_view_with_scroll_into_view_options(&nearest);
            }
        });
    });
    trail_view(lang, outline, track, states, shows, on_pick, open, list)
}

/// What `Trail` shows. It has no effect of its own, so the tests can draw it
/// on the host, where there is no page.
#[allow(clippy::too_many_arguments)]
fn trail_view(
    lang: Lang,
    outline: StoredValue<Rc<Outline>, LocalStorage>,
    track: Memo<Option<Track>>,
    states: States,
    shows: Memo<Option<IslandRef>>,
    on_pick: Callback<IslandRef>,
    open: RwSignal<bool>,
    list: NodeRef<Div>,
) -> impl IntoView {
    let toggle = NodeRef::<ButtonTag>::new();
    // The islands' names in order.
    let names = Memo::new(move |_| {
        track.get().map_or_else(Vec::new, |track| {
            in_track(outline, track, |_, track| {
                let mut islands: Vec<&IslandOutline> = track.islands.iter().collect();
                islands.sort_by_key(|island| island.order);
                islands
                    .into_iter()
                    .map(|island| (island.island.clone(), island.name.clone()))
                    .collect()
            })
        })
    });
    let current = Memo::new(move |_| {
        states.with(|states| {
            let first = states.iter().find(|(_, s)| *s == IslandState::Open);
            first.map(|(island, _)| island.clone())
        })
    });
    let pick = move |island: IslandRef| {
        pick_row(island, on_pick, open, || {
            if let Some(toggle) = toggle.get_untracked() {
                let _ = toggle.focus();
            }
        });
    };
    // The mark of an island, the same on its row and on the phone's button.
    let mark_of = move |island: &IslandRef, quiet: Signal<bool>| {
        let now = current.with(|current| current.as_ref() == Some(island));
        state_of(states, island).map(|state| trail_mark(lang, &state, now, quiet))
    };
    let closed = move |island: &IslandRef| state_of(states, island).is_some_and(|s| s.closed());
    let face = move || {
        let island = shows.get()?;
        names.with(|names| {
            let n = names.iter().position(|(i, _)| *i == island)?;
            Some(view! {
                <span class="les-n">{n + 1}</span>
                <span class="les-name">{names[n].1.clone()}</span>
                // With the list closed there is no other row to compare with,
                // so the current island says so in words.
                {mark_of(&island, Signal::stored(false))}
            })
        })
    };
    let face_closed = move || shows.with(|island| island.as_ref().is_some_and(closed));
    let rows = move || {
        names.with(|names| {
            names
                .iter()
                .enumerate()
                .map(|(i, (island, name))| {
                    let (of_press, of_lock, of_mark, id) = (
                        island.clone(),
                        island.clone(),
                        island.clone(),
                        island.clone(),
                    );
                    let on = Memo::new(move |_| shows.with(|shows| shows.as_ref() == Some(&id)));
                    let mark = move || mark_of(&of_mark, on.into());
                    view! {
                        <button class="les-isl" type="button" class:off=move || closed(&of_lock)
                            aria-pressed=move || on.get().to_string()
                            on:click=move |_| pick(of_press.clone())>
                            <span class="les-n">{i + 1}</span>
                            <span class="les-name">{name.clone()}</span>
                            {mark}
                        </button>
                    }
                })
                .collect_view()
        })
    };
    view! {
        <div class="les-trail" class:open=open>
            <button class="les-isl les-toggle" type="button" class:off=face_closed node_ref=toggle
                aria-expanded=move || open.get().to_string() aria-controls="les-islands"
                on:click=move |_| open.update(|open| *open = !*open)>
                {face}
                <span class="les-said">{t(lang, "catalog-change-island")}</span>
                <Glyph icon=Icon::Down />
            </button>
            <div class="les-islands" id="les-islands" role="group" node_ref=list
                aria-label=t(lang, "catalog-islands")>
                {rows}
            </div>
        </div>
    }
}

/// A row of the trail was pressed. On a phone the list closes and the row
/// goes away with it, so the focus goes back to the button that opened it.
fn pick_row(
    island: IslandRef,
    on_pick: Callback<IslandRef>,
    open: RwSignal<bool>,
    focus_toggle: impl FnOnce(),
) {
    on_pick.run(island);
    if open.get_untracked() {
        open.set(false);
        focus_toggle();
    }
}

/// The mark at the end of an island, in words or as an icon with the words
/// for screen readers. `now` is the current island; with `quiet` only screen
/// readers hear it, for a row that stands out by itself while it is chosen.
fn trail_mark(lang: Lang, state: &IslandState, now: bool, quiet: Signal<bool>) -> AnyView {
    match state {
        IslandState::Cleared => {
            view! { <Chip tone=Tone::Good>{t(lang, "island-cleared")}</Chip> }.into_any()
        }
        IslandState::Open if now => view! {
            <span class:les-said=quiet><Chip>{t(lang, "island-current")}</Chip></span>
        }
        .into_any(),
        IslandState::Open => ().into_any(),
        IslandState::Locked(_) | IslandState::SignIn => view! {
            <span class="les-said">{t(lang, "island-locked")}</span>
            <Glyph icon=Icon::Lock />
        }
        .into_any(),
    }
}

/// The chosen island: its introduction, then its masters and bosses, or
/// what opens it.
#[allow(clippy::too_many_arguments)]
fn island_view(
    lang: Lang,
    outline: &Outline,
    progress: &Progress,
    due: &[MasterId],
    island: &IslandOutline,
    state: IslandState,
    mine: Option<Track>,
    actions: CatalogActions,
) -> AnyView {
    let below = match state {
        IslandState::SignIn => view! {
            <div class="les-card les-guest">
                <Glyph icon=Icon::Lock />
                <p>{guest_text(lang, "island-guest-sign-in")}</p>
                <Button label=guest_text(lang, "chat-guest-sign-in") on_press=actions.sign_in />
            </div>
        }
        .into_any(),
        IslandState::Locked(reason) => {
            let text = match reason {
                Some(LockReason::Boss(boss)) => {
                    t_args(lang, "island-locked-by-boss", &[("boss", Arg::Text(&boss))])
                }
                Some(LockReason::Bosses { count, island }) => t_args(
                    lang,
                    "island-locked-by-bosses",
                    &[
                        ("count", Arg::Num(count as i64)),
                        ("island", Arg::Text(&island)),
                    ],
                ),
                None => t(lang, "island-locked"),
            };
            view! {
                <div class="les-card les-guest"><Glyph icon=Icon::Lock /><p>{text}</p></div>
            }
            .into_any()
        }
        IslandState::Open | IslandState::Cleared => {
            let bosses: Vec<(&BossOutline, BossState)> = island
                .bosses
                .iter()
                .map(|boss| (boss, boss_state(outline, progress, boss)))
                .collect();
            let rows: Vec<MasterRow> = island
                .masters
                .iter()
                .map(|master| master_row(master, progress, due))
                .collect();
            // One button stands out: the boss that can be fought, else the
            // master to go on with.
            let ready = bosses.iter().position(|(_, s)| *s == BossState::Available);
            let next = next_master(&rows).filter(|_| ready.is_none());
            let masters = island
                .masters
                .iter()
                .zip(rows)
                .enumerate()
                .map(|(i, (m, row))| master_view(lang, m, row, Some(i) == next, mine, actions))
                .collect_view();
            let bosses = bosses
                .into_iter()
                .enumerate()
                .map(|(i, (boss, state))| boss_view(lang, boss, state, Some(i) == ready, actions))
                .collect_view();
            // An island of a track still being written.
            let empty = island.masters.is_empty() && island.bosses.is_empty();
            let empty = empty.then(|| {
                view! {
                    <EmptyState mark=Mark::Icon(Icon::Book)>{t(lang, "catalog-empty")}</EmptyState>
                }
            });
            view! { {masters}{bosses}{empty} }.into_any()
        }
    };
    let intro = (!island.intro.is_empty())
        .then(|| view! { <p class="les-small">{island.intro.clone()}</p> });
    view! {
        <section class="les-stack" aria-labelledby="les-island">
            <h3 class="les-said" id="les-island">{island.name.clone()}</h3>
            {intro}
            {below}
        </section>
    }
    .into_any()
}

/// A button's kind: the screen's one main button, or not.
fn kind(main: bool) -> ButtonKind {
    if main {
        ButtonKind::Main
    } else {
        ButtonKind::Secondary
    }
}

/// A master's card: title, chapters done, who teaches, and the buttons.
fn master_view(
    lang: Lang,
    master: &MasterOutline,
    row: MasterRow,
    next: bool,
    mine: Option<Track>,
    actions: CatalogActions,
) -> impl IntoView + use<> {
    let title = master.title_for(mine).to_string();
    let chapters = t_args(
        lang,
        "master-progress",
        &[
            ("done", Arg::Num(i64::from(row.done))),
            ("total", Arg::Num(i64::from(row.total))),
        ],
    );
    let begun = row.done > 0 && !row.full();
    let chip = if row.full() {
        Some(view! { <Chip tone=Tone::Good>{t(lang, "master-done")}</Chip> }.into_any())
    } else {
        let chapters = chapters.clone();
        begun.then(|| view! { <Chip>{chapters}</Chip> }.into_any())
    };
    let mut about = vec![t_args(
        lang,
        "master-with",
        &[("npc", Arg::Text(&master.npc))],
    )];
    // The chip of a master begun already says how many.
    if !begun {
        about.push(chapters);
    }
    if let Some(extra) = row.extra {
        let key = match extra {
            Extra::AtTheEnd => "master-extra-locked",
            Extra::Available => "master-extra-available",
            Extra::Done => "master-extra-done",
        };
        about.push(t(lang, key));
    }
    let review = row.review.then(|| {
        let id = master.id.clone();
        let name = t_args(lang, "review-start-label", &[("master", Arg::Text(&title))]);
        view! {
            <Button label=t(lang, "review-start") name=name
                on_press=Callback::new(move |()| actions.review.run(id.clone())) />
        }
    });
    let id = master.id.clone();
    let label = t(lang, open_key(&row));
    let name = format!("{label}: {title}");
    view! {
        <div class="les-card" class:sel=next>
            <div class="les-top"><h4>{title}</h4>{chip}</div>
            <p class="les-small">{about.join(" · ")}</p>
            <div class="les-acts">
                {review}
                <Button label=label name=name kind=kind(next)
                    on_press=Callback::new(move |()| actions.open_master.run(id.clone())) />
            </div>
        </div>
    }
}

/// A boss's card: its name, and its state or the "Fight" button.
fn boss_view(
    lang: Lang,
    boss: &BossOutline,
    state: BossState,
    main: bool,
    actions: CatalogActions,
) -> impl IntoView + use<> {
    let id = boss.id.clone();
    let fight = Callback::new(move |()| actions.fight.run(id.clone()));
    let title = t_args(lang, "catalog-boss", &[("name", Arg::Text(&boss.name))]);
    let button = |key: &str| {
        let label = t(lang, key);
        let name = format!("{label}: {}", boss.name);
        view! {
            <div class="les-acts">
                <Button label=label name=name kind=kind(main) on_press=fight />
            </div>
        }
    };
    // Book ch. 6 (match): the two states with a button return early; each of
    // the others is the reason the boss waits.
    let reason = match state {
        BossState::Available => {
            return view! {
                <div class="les-card" class:sel=main>
                    <div class="les-top">
                        <h4>{title}</h4><Chip>{t(lang, "boss-available")}</Chip>
                    </div>
                    {button("boss-fight")}
                </div>
            }
            .into_any();
        }
        BossState::Beaten => {
            return view! {
                <div class="les-card">
                    <div class="les-top">
                        <h4>{title}</h4>
                        <Chip tone=Tone::Good>{t(lang, "boss-beaten")}</Chip>
                    </div>
                    {button("battle-fight-again")}
                </div>
            }
            .into_any();
        }
        BossState::MissingMasters(count) => t_args(
            lang,
            "boss-missing-masters",
            &[("count", Arg::Num(count as i64))],
        ),
        BossState::MissingBoss(name) => {
            t_args(lang, "boss-missing-boss", &[("boss", Arg::Text(&name))])
        }
        BossState::Locked => t(lang, "island-locked"),
    };
    // The name of a boss that waits opens its battle screen too, where the
    // server's answer lists the masters missing.
    view! {
        <div class="les-card">
            <div class="les-top">
                <h4>
                    <button class="les-go" type="button" on:click=move |_| fight.run(())>
                        {title}
                    </button>
                </h4>
                <span class="les-why">
                    <Chip tone=Tone::Off><Glyph icon=Icon::Lock /><span>{reason}</span></Chip>
                </span>
            </div>
        </div>
    }
    .into_any()
}

/// A character portrait drawn by the scene into a canvas, `zoom` times its
/// size on the map.
#[component]
pub fn Portrait(look: Look, zoom: u32, draw: Drawer) -> impl IntoView {
    let canvas = NodeRef::<Canvas>::new();
    let (w, h) = (
        SPRITE_W.unsigned_abs() * zoom,
        SPRITE_H.unsigned_abs() * zoom,
    );
    Effect::new(move |_| {
        if let Some(canvas) = canvas.get() {
            draw.with_value(|draw| draw(&canvas, &look, (w, h), zoom));
        }
    });
    view! {
        <canvas class="npc" node_ref=canvas role="img" aria-hidden="true"
            style=format!("width:{w}px;height:{h}px")></canvas>
    }
}

#[cfg(test)]
mod tests {
    use lambdaria_shared::progress::ChapterProgress;

    use super::*;
    use crate::css;
    use crate::ui::sanction::BannedGuest;

    fn m(id: &str) -> MasterId {
        MasterId::new(id).unwrap()
    }

    fn b(id: &str) -> BossId {
        BossId::new(id).unwrap()
    }

    fn master(id: &str, required: u8, extra: bool) -> MasterOutline {
        MasterOutline {
            id: m(id),
            title: id.to_string(),
            track_titles: Default::default(),
            npc: id.to_string(),
            npc_look: None,
            required_chapters: required,
            has_extra: extra,
            techniques: Vec::new(),
        }
    }

    fn boss(id: &str, requires: &[&str], requires_bosses: &[&str]) -> BossOutline {
        BossOutline {
            id: b(id),
            name: format!("Boss {id}"),
            requires: requires.iter().map(|id| m(id)).collect(),
            requires_bosses: requires_bosses.iter().map(|id| b(id)).collect(),
        }
    }

    fn island(
        key: &str,
        order: u16,
        masters: Vec<MasterOutline>,
        bosses: Vec<BossOutline>,
    ) -> IslandOutline {
        IslandOutline {
            island: IslandRef::try_from(key.to_string()).unwrap(),
            order,
            name: format!("Island {key}"),
            intro: String::new(),
            masters,
            bosses,
        }
    }

    /// The core: networking (one boss), algorithms (two bosses, the second
    /// after the first), fintech; Java: jvm, spring; Go without islands.
    fn outline() -> Outline {
        let core = TrackOutline {
            track: Track::Core,
            name: "Core".to_string(),
            islands: vec![
                island(
                    "core/networking",
                    1,
                    vec![master("rtt", 2, true), master("dns", 1, false)],
                    vec![boss("lag", &["rtt", "dns"], &[])],
                ),
                island(
                    "core/algorithms",
                    2,
                    vec![master("sorting", 1, false)],
                    vec![
                        boss("sorter", &["sorting"], &[]),
                        boss("big-o", &[], &["sorter"]),
                    ],
                ),
                island(
                    "core/fintech",
                    3,
                    vec![master("money", 1, false)],
                    Vec::new(),
                ),
            ],
        };
        let java = TrackOutline {
            track: Track::Java,
            name: "Java".to_string(),
            islands: vec![
                island(
                    "java/jvm",
                    1,
                    vec![master("heap", 1, false)],
                    vec![boss("golem", &["heap"], &[])],
                ),
                island(
                    "java/spring",
                    2,
                    vec![master("beans", 1, false)],
                    Vec::new(),
                ),
            ],
        };
        let go = TrackOutline {
            track: Track::Go,
            name: "Go".to_string(),
            islands: Vec::new(),
        };
        Outline {
            version: 1,
            tracks: vec![go, java, core],
        }
    }

    fn done(progress: &mut Progress, id: &str, required: u8) {
        progress.chapters.insert(
            m(id),
            ChapterProgress {
                required_done: required,
                extra_done: false,
            },
        );
    }

    fn states(
        outline: &Outline,
        track: Track,
        progress: &Progress,
        guest: bool,
    ) -> Vec<IslandState> {
        let track = outline.tracks.iter().find(|t| t.track == track).unwrap();
        island_states(outline, track, progress, guest)
            .into_iter()
            .map(|(_, state)| state)
            .collect()
    }

    #[test]
    fn tabs_put_core_then_the_players_track() {
        let outline = outline();
        let ids = |mine| -> Vec<Track> { tabs(&outline, mine).iter().map(|t| t.track).collect() };
        // Go has no islands, so no tab.
        assert_eq!(ids(None), [Track::Core, Track::Java]);
        assert_eq!(ids(Some(Track::Java)), [Track::Core, Track::Java]);
        assert_eq!(ids(Some(Track::Kotlin)), [Track::Core, Track::Java]);
    }

    #[test]
    fn island_state_from_progress() {
        let outline = outline();
        let mut progress = Progress::default();
        assert_eq!(
            states(&outline, Track::Core, &progress, false),
            [
                IslandState::Open,
                IslandState::Locked(Some(LockReason::Boss("Boss lag".to_string()))),
                IslandState::Locked(Some(LockReason::Bosses {
                    count: 2,
                    island: "Island core/algorithms".to_string(),
                })),
            ]
        );

        // Beating networking's boss clears it and opens algorithms.
        progress.bosses.insert(b("lag"));
        let core = states(&outline, Track::Core, &progress, false);
        assert_eq!(core[0], IslandState::Cleared);
        assert_eq!(core[1], IslandState::Open);

        // An island whose island before has no bosses gives no reason.
        progress.bosses.extend([b("sorter"), b("big-o")]);
        let core = states(&outline, Track::Core, &progress, false);
        assert_eq!(core[1], IslandState::Cleared);
        assert_eq!(core[2], IslandState::Open);
        let java = states(&outline, Track::Java, &progress, false);
        assert_eq!(
            java,
            [
                IslandState::Open,
                IslandState::Locked(Some(LockReason::Boss("Boss golem".to_string())))
            ]
        );

        // Masters and bosses of an open island.
        let mut progress = Progress::default();
        done(&mut progress, "rtt", 1);
        let networking = &outline.tracks[2].islands[0];
        let row = master_row(&networking.masters[0], &progress, &[m("rtt")]);
        assert_eq!(
            (row.done, row.total, row.full(), row.review),
            (1, 2, false, true)
        );
        assert_eq!(row.extra, Some(Extra::AtTheEnd));
        assert_eq!(
            master_row(&networking.masters[1], &progress, &[]).extra,
            None
        );
        assert_eq!(
            boss_state(&outline, &progress, &networking.bosses[0]),
            BossState::MissingMasters(2)
        );
        done(&mut progress, "rtt", 2);
        assert_eq!(
            master_row(&networking.masters[0], &progress, &[]).extra,
            Some(Extra::Available)
        );
        done(&mut progress, "dns", 1);
        assert_eq!(
            boss_state(&outline, &progress, &networking.bosses[0]),
            BossState::Available
        );
        progress.bosses.insert(b("lag"));
        assert_eq!(
            boss_state(&outline, &progress, &networking.bosses[0]),
            BossState::Beaten
        );
        let algorithms = &outline.tracks[2].islands[1];
        done(&mut progress, "sorting", 1);
        assert_eq!(
            boss_state(&outline, &progress, &algorithms.bosses[1]),
            BossState::MissingBoss("Boss sorter".to_string())
        );
    }

    #[test]
    fn guest_sees_sign_in_beyond_first_islands() {
        let outline = outline();
        let mut progress = Progress::default();
        // Even with the first island's boss beaten (receipts), a guest
        // plays only the first island of each track.
        progress.bosses.insert(b("lag"));
        assert_eq!(
            states(&outline, Track::Core, &progress, true),
            [
                IslandState::Cleared,
                IslandState::SignIn,
                IslandState::SignIn
            ]
        );
        assert_eq!(
            states(&outline, Track::Java, &Progress::default(), true),
            [IslandState::Open, IslandState::SignIn]
        );
        // The same progress on an account opens the next island.
        assert_eq!(
            states(&outline, Track::Core, &progress, false)[1],
            IslandState::Open
        );
    }

    /// `states` with each island's key, as the screen keeps them.
    fn keyed(track: Track, progress: &Progress, guest: bool) -> Vec<(IslandRef, IslandState)> {
        let outline = outline();
        let track = outline.tracks.iter().find(|t| t.track == track).unwrap();
        island_states(&outline, track, progress, guest)
            .into_iter()
            .map(|(island, state)| (island.island.clone(), state))
            .collect()
    }

    fn at(key: &str) -> Option<IslandRef> {
        Some(IslandRef::try_from(key.to_string()).unwrap())
    }

    fn beaten(bosses: &[&str]) -> Progress {
        let mut progress = Progress::default();
        progress.bosses.extend(bosses.iter().map(|id| b(id)));
        progress
    }

    #[test]
    fn opens_on_the_first_unfinished_island() {
        let opens =
            |bosses: &[&str], guest| opens_on(&keyed(Track::Core, &beaten(bosses), guest)).cloned();
        assert_eq!(opens(&[], false), at("core/networking"));
        assert_eq!(opens(&["lag"], false), at("core/algorithms"));
        // One boss of two: the island is not finished.
        assert_eq!(opens(&["lag", "sorter"], false), at("core/algorithms"));
        assert_eq!(
            opens(&["lag", "sorter", "big-o"], false),
            at("core/fintech")
        );
        // A guest who finished the first island stays on it: the next ones
        // ask for an account.
        assert_eq!(opens(&["lag"], true), at("core/networking"));
        assert_eq!(opens_on::<IslandRef>(&[]), None);
        // Two open at once: the first of them.
        let states = [
            ("one", IslandState::Cleared),
            ("two", IslandState::Open),
            ("three", IslandState::Open),
        ];
        assert_eq!(opens_on(&states), Some(&"two"));
    }

    #[test]
    fn opens_on_the_last_when_all_are_done() {
        let states: Vec<_> = ["one", "two", "three"]
            .map(|island| (island, IslandState::Cleared))
            .to_vec();
        assert_eq!(opens_on(&states), Some(&"three"));
        // Nothing open at all: the first, which says what opens it.
        let states = [("one", IslandState::SignIn), ("two", IslandState::SignIn)];
        assert_eq!(opens_on(&states), Some(&"one"));
    }

    /// The two places of the screen that ask a guest to sign in, drawn on the
    /// host: the note over the islands and the card of an island beyond the
    /// first. `banned` is what `app.rs` says of the player.
    fn guest_places(guest: bool, banned: bool) -> (Option<String>, String) {
        Owner::new().with(|| {
            provide_context(BannedGuest(Signal::derive(move || banned)));
            let actions = CatalogActions {
                open_master: Callback::new(|_| ()),
                fight: Callback::new(|_| ()),
                retry: Callback::new(|()| ()),
                sign_in: Callback::new(|()| ()),
                close: Callback::new(|()| ()),
                review: Callback::new(|_| ()),
            };
            let note = guest_note(Lang::En, guest, actions.sign_in).map(|note| note.to_html());
            let outline = outline();
            let core = outline.tracks.iter().find(|t| t.track == Track::Core);
            let card = island_view(
                Lang::En,
                &outline,
                &Progress::default(),
                &[],
                &core.expect("the core").islands[1],
                IslandState::SignIn,
                None,
                actions,
            );
            (note, card.to_html())
        })
    }

    #[test]
    fn a_banned_guest_is_never_asked_to_sign_in() {
        let has = |html: &str, key| html.contains(&t(Lang::En, key));

        let (note, card) = guest_places(true, false);
        let note = note.expect("a guest reads where the progress is kept");
        assert!(has(&note, "catalog-guest-note"), "{note}");
        assert!(has(&note, "chat-guest-sign-in"), "{note}");
        assert!(has(&card, "island-guest-sign-in"), "{card}");
        assert!(has(&card, "chat-guest-sign-in"), "{card}");

        // Banned: no note, and the card says why with the way back to the ban.
        let (note, card) = guest_places(true, true);
        assert_eq!(note, None);
        assert!(!card.contains("Sign in"), "{card}");
        assert!(has(&card, "sanction-ban-title"), "{card}");
        assert!(has(&card, "sanction-back-to-ban"), "{card}");

        // An account has no note.
        assert_eq!(guest_places(false, false).0, None);
    }

    #[test]
    fn a_pick_holds_until_the_track_changes() {
        let core = |bosses: &[&str]| keyed(Track::Core, &beaten(bosses), false);
        // Without a pick, progress that comes late moves the choice.
        assert_eq!(chosen(&core(&[]), None), at("core/networking"));
        assert_eq!(chosen(&core(&["lag"]), None), at("core/algorithms"));
        // A picked island stays, a locked one too, whatever comes.
        let picked = at("core/fintech");
        assert_eq!(chosen(&core(&[]), picked.as_ref()), picked);
        assert_eq!(chosen(&core(&["lag"]), picked.as_ref()), picked);
        // It means nothing in another track.
        let java = keyed(Track::Java, &Progress::default(), false);
        assert_eq!(chosen(&java, picked.as_ref()), at("java/jvm"));
    }

    #[test]
    fn pressing_the_open_tab_or_track_keeps_the_pick() {
        Owner::new().with(|| {
            let picked = RwSignal::new(at("go/basics"));
            let tab = RwSignal::new(CatalogTab::Others);
            let other = RwSignal::new(Some(Track::Go));
            go_to(tab, CatalogTab::Others, picked);
            go_to(other, Some(Track::Go), picked);
            assert_eq!(picked.get_untracked(), at("go/basics"));

            // Another track, then another tab: each opens on its own island.
            go_to(other, Some(Track::Java), picked);
            assert_eq!(other.get_untracked(), Some(Track::Java));
            assert_eq!(picked.get_untracked(), None);
            picked.set(at("java/jvm"));
            go_to(tab, CatalogTab::Core, picked);
            assert_eq!(tab.get_untracked(), CatalogTab::Core);
            assert_eq!(picked.get_untracked(), None);
        });
    }

    /// The core's trail drawn on the host with `states`, `shows` chosen, and
    /// the phone's list open or not.
    fn drawn(states: &[(IslandRef, IslandState)], shows: &str, open: bool) -> String {
        let (states, shows) = (states.to_vec(), at(shows));
        Owner::new().with(|| {
            trail_view(
                Lang::En,
                StoredValue::new_local(Rc::new(outline())),
                Memo::new(|_| Some(Track::Core)),
                Memo::new(move |_| states.clone()),
                Memo::new(move |_| shows.clone()),
                Callback::new(|_| ()),
                RwSignal::new(open),
                NodeRef::new(),
            )
            .to_html()
        })
    }

    /// The phone's button in `html`: its opening tag, and what is inside.
    fn toggle(html: &str) -> (&str, &str) {
        let at = html.find("les-toggle").expect("the button");
        let start = html[..at].rfind("<button").expect("its tag");
        let button = html[start..].split("</button>").next().expect("its end");
        button.split_once('>').expect("the end of the tag")
    }

    #[test]
    fn the_phones_button_says_the_state_of_the_chosen_island() {
        let account = keyed(Track::Core, &beaten(&["lag"]), false);
        let guest = keyed(Track::Core, &beaten(&["lag"]), true);
        // A second open island is not the current one, and has no mark.
        let mut two = account.clone();
        two[2].1 = IslandState::Open;
        // Every state, the words of its mark and whether it looks locked.
        for (states, shows, words, off) in [
            (&account, "core/networking", Some("island-cleared"), false),
            (&account, "core/algorithms", Some("island-current"), false),
            (&account, "core/fintech", Some("island-locked"), true),
            (&guest, "core/algorithms", Some("island-locked"), true),
            (&two, "core/fintech", None, false),
        ] {
            let html = drawn(states, shows, false);
            let (tag, inside) = toggle(&html);
            assert!(inside.contains(&format!("Island {shows}")), "{inside}");
            for key in ["island-cleared", "island-current", "island-locked"] {
                let said = inside.contains(&format!(">{}<", t(Lang::En, key)));
                assert_eq!(said, words == Some(key), "{key} for {shows}: {inside}");
            }
            assert_eq!(tag.contains(" off"), off, "{shows}: {tag}");
            // "Change island" is only for screen readers, and so is "Locked",
            // whose padlock is seen. The other words are seen.
            let unseen = inside.matches("les-said").count();
            assert_eq!(unseen, if off { 2 } else { 1 }, "{shows}: {inside}");
        }
    }

    #[test]
    fn the_phones_button_says_if_the_list_is_open() {
        let states = keyed(Track::Core, &Progress::default(), false);
        for open in [false, true] {
            let html = drawn(&states, "core/networking", open);
            let (tag, _) = toggle(&html);
            assert!(tag.contains(&format!("aria-expanded=\"{open}\"")), "{tag}");
            assert!(tag.contains("aria-controls=\"les-islands\""), "{tag}");
            assert!(html.contains("id=\"les-islands\""), "{html}");
            // The class that `styles/lessons.css` shows the list by.
            let trail = &html[html.find("les-trail").expect("the trail")..];
            let trail = trail.split('>').next().expect("the end of its tag");
            assert_eq!(trail.contains(" open"), open, "{trail}");
        }
    }

    /// The list closes only where the button that opens it shows: on a phone,
    /// also on its side. Anywhere else the islands would be out of reach.
    #[test]
    fn only_a_phone_closes_the_list_of_islands() {
        let phone = "@media (max-width:699px),(max-height:479px)";
        let les = css::rules(&css::read("styles/lessons.css"));
        let (toggle, list) = (
            ".les-isl.les-toggle",
            ".les-trail:not(.open) > .les-islands",
        );
        // The rules that show or hide `selector`, in order: where each counts.
        let shown = |selector| -> Vec<(&str, &str)> {
            css::rules_for(&les, selector)
                .into_iter()
                .filter_map(|rule| Some((rule.at.as_str(), rule.value("display")?)))
                .collect()
        };
        // Of two rules as strong as each other the last one counts, so the
        // phone's comes after.
        assert_eq!(shown(toggle), [("", "none"), (phone, "flex")]);
        assert_eq!(shown(list), [(phone, "none")]);
        // One column that scrolls as a whole, not two lists inside it.
        let cols = r#".les [role="tabpanel"] > .les-cols"#;
        assert_eq!(css::value(&les, "", cols, "display"), Some("grid"));
        for (selector, property, value) in [
            (cols, "display", "flex"),
            (cols, "flex-direction", "column"),
            (".les-trail", "overflow", "visible"),
            (".les-right", "overflow", "visible"),
        ] {
            let found = css::value(&les, phone, selector, property);
            assert_eq!(found, Some(value), "{selector} {property}");
        }
        // The button looks locked by the rule of the rows: it has no colour of
        // its own to undo that.
        let off = css::value(&les, "", ".les-isl.off", "color");
        assert_eq!(off, Some("var(--muted)"));
        for at in ["", phone] {
            assert_eq!(css::value(&les, at, toggle, "color"), None);
        }
    }

    #[test]
    fn a_choice_closes_the_list_and_gives_the_focus_back() {
        Owner::new().with(|| {
            let picked = RwSignal::new(None::<IslandRef>);
            let on_pick = Callback::new(move |island| picked.set(Some(island)));
            // Open, as on a phone; then never open, as on a wide screen,
            // where the focus stays on the row.
            for (was_open, key) in [(true, "core/algorithms"), (false, "core/fintech")] {
                let open = RwSignal::new(was_open);
                let mut focused = false;
                pick_row(at(key).unwrap(), on_pick, open, || focused = true);
                assert_eq!(picked.get_untracked(), at(key));
                assert!(!open.get_untracked());
                assert_eq!(focused, was_open, "{key}");
            }
        });
    }

    #[test]
    fn each_track_is_under_one_tab() {
        let tabs_for = |mine| -> Vec<CatalogTab> {
            let outline = outline();
            tabs(&outline, mine)
                .iter()
                .map(|t| CatalogTab::of(t.track, mine))
                .collect()
        };
        assert_eq!(
            tabs_for(Some(Track::Java)),
            [CatalogTab::Core, CatalogTab::Yours]
        );
        // A guest, and a track with no islands yet: no "Your track".
        for mine in [None, Some(Track::Go)] {
            assert_eq!(tabs_for(mine), [CatalogTab::Core, CatalogTab::Others]);
        }
    }

    #[test]
    fn the_line_under_the_title_counts_what_is_missing() {
        let outline = outline();
        let core = &outline.tracks[2];
        let line = |progress: &Progress, guest| {
            now(
                &outline,
                &island_states(&outline, core, progress, guest),
                progress,
            )
        };
        let mut progress = Progress::default();
        let island = "Island core/networking".to_string();
        assert_eq!(
            line(&progress, false),
            Some(Now::Masters {
                island: island.clone(),
                count: 2
            })
        );
        // Of two bosses that wait for masters, the nearest one counts.
        let mut two = outline.clone();
        let bosses = &mut two.tracks[2].islands[0].bosses;
        bosses.push(boss("jitter", &["dns"], &[]));
        let states = island_states(&two, &two.tracks[2], &progress, false);
        assert_eq!(
            now(&two, &states, &progress),
            Some(Now::Masters {
                island: island.clone(),
                count: 1
            })
        );
        done(&mut progress, "rtt", 2);
        done(&mut progress, "dns", 1);
        assert_eq!(line(&progress, false), Some(Now::Boss { island }));
        // The second boss waits for the first, which can be fought.
        progress.bosses.insert(b("lag"));
        done(&mut progress, "sorting", 1);
        let island = "Island core/algorithms".to_string();
        assert_eq!(line(&progress, false), Some(Now::Boss { island }));
        assert_eq!(line(&progress, true), None);
        // An island with no boss is only named.
        progress.bosses.extend([b("sorter"), b("big-o")]);
        assert_eq!(
            line(&progress, false),
            Some(Now::Island("Island core/fintech".to_string()))
        );
        let all: Vec<_> = core
            .islands
            .iter()
            .map(|island| (island, IslandState::Cleared))
            .collect();
        assert_eq!(now(&outline, &all, &progress), Some(Now::AllDone));
        assert_eq!(now(&outline, &[], &progress), None);
    }

    #[test]
    fn tab_goes_round_inside_the_window() {
        let forward = |at| wrap_tab(at, 3, false);
        assert_eq!(forward(Place::Stop(2)), Some(0));
        assert_eq!(forward(Place::Window), None);
        assert_eq!(forward(Place::Stop(0)), None);
        assert_eq!(forward(Place::Stop(1)), None);
        let back = |at| wrap_tab(at, 3, true);
        assert_eq!(back(Place::Window), Some(2));
        assert_eq!(back(Place::Stop(0)), Some(2));
        assert_eq!(back(Place::Stop(1)), None);
        assert_eq!(back(Place::Stop(2)), None);
        // The loading message has only the button that closes the window.
        assert_eq!(wrap_tab(Place::Stop(0), 1, false), Some(0));
        assert_eq!(wrap_tab(Place::Stop(0), 1, true), Some(0));
        assert_eq!(wrap_tab(Place::Window, 0, true), None);
    }

    #[test]
    fn the_other_tracks_open_on_one_with_masters() {
        // Go is still being written: no master to talk to yet.
        let others = [
            (Track::Go, "Go".to_string()),
            (Track::Java, "Java".to_string()),
        ];
        assert_eq!(first_with_masters(&outline(), &others), Some(Track::Java));
        assert_eq!(
            first_with_masters(&outline(), &others[..1]),
            Some(Track::Go)
        );
        assert_eq!(first_with_masters(&outline(), &[]), None);
    }

    #[test]
    fn one_master_is_next() {
        let row = |done, total| MasterRow {
            done,
            total,
            review: false,
            extra: None,
        };
        // The one begun comes before one not begun.
        assert_eq!(next_master(&[row(2, 2), row(0, 3), row(1, 3)]), Some(2));
        assert_eq!(next_master(&[row(2, 2), row(0, 3), row(0, 3)]), Some(1));
        assert_eq!(next_master(&[row(2, 2)]), None);
        assert_eq!(next_master(&[]), None);
        assert_eq!(
            [row(0, 3), row(1, 3), row(3, 3)].map(|row| open_key(&row)),
            ["battle-start", "master-continue", "master-open"]
        );
        // A review due does not close the way into a finished lesson.
        let due = MasterRow {
            review: true,
            ..row(3, 3)
        };
        assert_eq!(open_key(&due), "master-open");
    }
}
