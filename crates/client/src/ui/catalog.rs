//! The lesson catalog (M3 Task 15), as the approved reference
//! `m3-lessons-ide` draws it (`lessons.html?screen=catalog`): a large panel
//! over the darkened world on a wide screen, a full-screen sheet on a
//! phone. One tab per track (the core first, then the player's own with
//! "Your track", then the others with lessons); in each, the islands in
//! order with their state, and in an open island its masters and bosses.
//!
//! Every state shown comes from the server's `Progress` frame read through
//! `shared::progress`, the same rules the server judges with; the catalog
//! only draws them (ADR 031). The rules below are plain Rust, tested on the
//! host.

use std::rc::Rc;

use lambdaria_shared::content::{BossId, MasterId, Track};
use lambdaria_shared::lesson::{BossOutline, IslandOutline, MasterOutline, Outline, TrackOutline};
use lambdaria_shared::progress::{self, Missing, Progress};
use lambdaria_shared::protocol::Look;
use leptos::html::{Canvas, Div};
use leptos::prelude::*;

use crate::i18n::{Arg, Lang, t, t_args};
use crate::render::boss::BossLook;
use crate::render::topdown::sprite::{SPRITE_H, SPRITE_W};
use crate::study::Study;
use crate::ui::battle::{BossArtSlot, BossPortrait};
use crate::ui::npc::portrait_look;
use crate::ui::player_card::{CLOSE_ICON, DrawPortrait, Icon};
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
/// A bold tick: cleared, done.
const CHECK_ICON: &str = r#"<path d="M5 12.5 10 17 19 7.5" style="stroke-width:3"/>"#;
/// An "i" in a circle: the guest note.
const INFO_ICON: &str = concat!(
    r#"<circle cx="12" cy="12" r="8.5"/><path d="M12 11v5.5"/>"#,
    r#"<circle cx="12" cy="7.8" r=".9" fill="currentColor" stroke="none"/>"#
);
/// An arrow into a door: sign in.
const ENTER_ICON: &str =
    r#"<path d="M10 4h8.5v16H10"/><path d="M4 12h10M10.5 8.5 14 12l-3.5 3.5"/>"#;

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
    /// Draws a character's portrait (the scene holds the pictures).
    pub draw: Drawer,
    /// The bosses' pictures, for their rows' portraits.
    pub art: BossArtSlot,
}

// The texts below are written once, in the language of the moment the
// catalog opens: the language does not change while playing (it is the
// plaza's), and plain text keeps the `.wasm` much smaller than one
// reactive closure per label.

/// A small tag: a class, an optional icon and a text.
fn chip(class: &'static str, icon: Option<&'static str>, text: String) -> impl IntoView + use<> {
    view! { <span class=class>{icon.map(|paths| view! { <Icon paths=paths /> })}{text}</span> }
}

/// The loading line, or the error with "Try again".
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

/// The catalog panel; it opens on the core's tab.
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
    let body = move || {
        match outline.get() {
        Load::Loading => load_message(l, false, actions.retry),
        Load::Failed => load_message(l, true, actions.retry),
        Load::Ready(outline) => {
            view! { <Tracks lang=l outline=outline study=study guest=guest mine=mine actions=actions /> }
                .into_any()
        }
    }
    };
    view! {
        <div class="scrim" on:click=move |_| close.run(())></div>
        <div class="cat" role="dialog" aria-modal="true" aria-labelledby="cat-t">
            <div class="cat-h">
                <span class="bk"><Icon paths=BOOK_ICON /></span>
                <h2 id="cat-t">{t(l, "catalog-title")}</h2>
                <button class="icon-btn" type="button" aria-label=t(l, "dialog-close")
                    on:click=move |_| close.run(())>
                    <Icon paths=CLOSE_ICON />
                </button>
            </div>
            {body}
        </div>
    }
}

/// The tabs and the open tab's islands.
#[component]
fn Tracks(
    lang: Lang,
    outline: Rc<Outline>,
    study: RwSignal<Study>,
    guest: bool,
    mine: Option<Track>,
    actions: CatalogActions,
) -> impl IntoView {
    let shown: Vec<(Track, String)> = tabs(&outline, mine)
        .into_iter()
        .map(|t| (t.track, t.name.clone()))
        .collect();
    let tab = RwSignal::new(shown.first().map(|(track, _)| *track));
    let tab_buttons = shown
        .into_iter()
        .map(|(track, name)| {
            let yours = (!guest && Some(track) == mine)
                .then(|| view! { <span class="yt">{t(lang, "catalog-your-track")}</span> });
            // Book ch. 13 (closures): `move` gives each button its own copy
            // of `track` (a `Copy` value), so each sets its own tab.
            view! {
                <button class="tab" role="tab" type="button"
                    aria-selected=move || (tab.get() == Some(track)).to_string()
                    on:click=move |_| tab.set(Some(track))>
                    {name}{yours}
                </button>
            }
        })
        .collect_view();
    let scroller = NodeRef::<Div>::new();
    // A new tab starts at its top.
    Effect::new(move |_| {
        tab.get();
        if let Some(el) = scroller.get_untracked() {
            el.set_scroll_top(0);
        }
    });
    // The outline stays here for the island views below, which rebuild
    // when the tab or the progress changes.
    let outline = StoredValue::new_local(outline);
    let islands = move || {
        let track = tab.get()?;
        outline.with_value(|outline| {
            let track = outline.tracks.iter().find(|t| t.track == track)?;
            let view = study.with(|study| {
                island_states(outline, track, study.progress(), guest)
                    .into_iter()
                    .enumerate()
                    .map(|(i, (island, state))| {
                        island_view(lang, outline, study, island, i + 1, state, actions)
                    })
                    .collect_view()
            });
            Some(view)
        })
    };
    view! {
        <div class="tabs" role="tablist" aria-label=t(lang, "catalog-tracks")>{tab_buttons}</div>
        <div class="cat-b" role="tabpanel" node_ref=scroller>
            // "Moves to your account when you sign in" is not for a banned one.
            {(guest && !is_banned_guest()).then(|| view! {
                <div class="banner info">
                    <Icon paths=INFO_ICON /><span>{t(lang, "catalog-guest-note")}</span>
                </div>
            })}
            {islands}
        </div>
    }
}

/// One island: its number, name, introduction and state chip; then, when
/// it is open, its masters and bosses; when closed, what opens it.
fn island_view(
    lang: Lang,
    outline: &Outline,
    study: &Study,
    island: &IslandOutline,
    n: usize,
    state: IslandState,
    actions: CatalogActions,
) -> AnyView {
    let id = format!("isl-{}-{}", island.island.track().id(), island.island.id());
    let label = id.clone();
    let (class, chip) = match &state {
        IslandState::Open => ("open", chip("chip open", None, t(lang, "island-open"))),
        IslandState::Cleared => (
            "cleared",
            chip("chip cleared", Some(CHECK_ICON), t(lang, "island-cleared")),
        ),
        IslandState::Locked(_) | IslandState::SignIn => (
            "locked",
            chip("chip locked", Some(LOCK_ICON), t(lang, "island-locked")),
        ),
    };
    let below = match state {
        IslandState::SignIn => {
            let sign_in = actions.sign_in;
            view! {
                <div class="isl-guest">
                    <Icon paths=ENTER_ICON />
                    <span>{guest_text(lang, "island-guest-sign-in")}</span>
                    <button class="btn primary small" type="button"
                        on:click=move |_| sign_in.run(())>
                        {guest_text(lang, "chat-guest-sign-in")}
                    </button>
                </div>
            }
            .into_any()
        }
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
                None => String::new(),
            };
            view! { <div class="isl-lock"><Icon paths=LOCK_ICON /><span>{text}</span></div> }
                .into_any()
        }
        IslandState::Open | IslandState::Cleared => {
            let masters = island
                .masters
                .iter()
                .map(|m| master_view(lang, study, m, actions))
                .collect_view();
            let bosses = (!island.bosses.is_empty()).then(|| {
                let rows = island
                    .bosses
                    .iter()
                    .map(|b| boss_view(lang, outline, study, b, island, actions))
                    .collect_view();
                view! {
                    <h4 class="sec-h grp">{t(lang, "catalog-bosses")}</h4>
                    <div class="bosses">{rows}</div>
                }
            });
            view! {
                <h4 class="sec-h grp">{t(lang, "catalog-masters")}</h4>
                <div class="msts">{masters}</div>
                {bosses}
            }
            .into_any()
        }
    };
    view! {
        <section class=format!("isl {class}") aria-labelledby=label>
            <div class="isl-top">
                <div class="isl-n" aria-hidden="true">{n}</div>
                <div class="isl-t">
                    <p class="ey">{t_args(lang, "island-number", &[("n", Arg::Num(n as i64))])}</p>
                    <h3 id=id>{island.name.clone()}" "{chip}</h3>
                    <p>{island.intro.clone()}</p>
                </div>
            </div>
            {below}
        </section>
    }
    .into_any()
}

/// A master's button: portrait, title, "with <NPC>", the chapters bar and
/// the done, review and extra marks.
fn master_view(
    lang: Lang,
    study: &Study,
    master: &MasterOutline,
    actions: CatalogActions,
) -> impl IntoView + use<> {
    let row = master_row(master, study.progress(), study.reviews_due());
    let id = master.id.clone();
    let open = actions.open_master;
    let width = if row.total == 0 {
        100
    } else {
        u32::from(row.done) * 100 / u32::from(row.total)
    };
    let extra = row.extra.map(|extra| {
        let (class, key) = match extra {
            Extra::AtTheEnd => ("xc locked", "master-extra-locked"),
            Extra::Available => ("xc available", "master-extra-available"),
            Extra::Done => ("xc done", "master-extra-done"),
        };
        chip(class, None, t(lang, key))
    });
    // A round mark with a title for screen readers: the tick or the "?".
    let mark = |class: &'static str, key: &'static str, inner: AnyView| {
        let label = t(lang, key);
        view! { <span class=class title=label.clone() aria-label=label>{inner}</span> }
    };
    let done_mark = row.full().then(|| {
        mark(
            "okc",
            "master-done",
            view! { <Icon paths=CHECK_ICON /> }.into_any(),
        )
    });
    let review_mark = row
        .review
        .then(|| mark("rev", "master-review-due", "?".into_any()));
    let progress = t_args(
        lang,
        "master-progress",
        &[
            ("done", Arg::Num(i64::from(row.done))),
            ("total", Arg::Num(i64::from(row.total))),
        ],
    );
    view! {
        <button class="mst" type="button" on:click=move |_| open.run(id.clone())>
            <span class="pf1">
                <Portrait look=portrait_look(master.npc_look.as_ref()) zoom=1 draw=actions.draw />
            </span>
            <span class="mst-t">
                <b>{master.title.clone()}</b>
                <i>{t_args(lang, "master-with", &[("npc", Arg::Text(&master.npc))])}</i>
                <span class="prog">
                    <span class="pb" class:full=row.full() aria-hidden="true">
                        <i style=format!("width:{width}%")></i>
                    </span>
                    <span>{progress}</span>
                </span>
            </span>
            <span class="mst-s">
                <span class="ind">{done_mark}{review_mark}</span>
                {extra}
            </span>
        </button>
    }
}

/// A boss's row: icon, name, and its state or the "Fight" button.
fn boss_view(
    lang: Lang,
    outline: &Outline,
    study: &Study,
    boss: &BossOutline,
    island: &IslandOutline,
    actions: CatalogActions,
) -> impl IntoView + use<> {
    let fight = actions.fight;
    let state = boss_state(outline, study.progress(), boss);
    let id = boss.id.clone();
    // Book ch. 6 (match): every state but "available" is a line with an
    // icon; "available" is the button.
    let (class, icon, text) = match state {
        BossState::Available => ("", "", String::new()),
        BossState::Beaten => ("bst beaten", CHECK_CIRCLE_ICON, t(lang, "boss-beaten")),
        BossState::MissingMasters(count) => (
            "bst",
            LOCK_ICON,
            t_args(
                lang,
                "boss-missing-masters",
                &[("count", Arg::Num(count as i64))],
            ),
        ),
        BossState::MissingBoss(name) => (
            "bst",
            LOCK_ICON,
            t_args(lang, "boss-missing-boss", &[("boss", Arg::Text(&name))]),
        ),
        BossState::Locked => ("bst", LOCK_ICON, t(lang, "island-locked")),
    };
    let available = state_is_available(class);
    let right = if available {
        view! {
            <button class="btn primary small" type="button" on:click=move |_| fight.run(id.clone())>
                {t(lang, "boss-fight")}
            </button>
        }
        .into_any()
    } else {
        chip(class, Some(icon), text).into_any()
    };
    let tag = available.then(|| {
        view! { " "{chip("chip open", None, t(lang, "boss-available"))} }
    });
    // The boss's own head, drawn by code in its island's palette.
    let look = BossLook::of(boss.id.as_str(), &island.island.to_string(), &boss.name);
    let portrait = view! {
        <span class="bi">
            <BossPortrait boss=boss.id.clone() look=look art=actions.art />
        </span>
    };
    // A locked or beaten boss opens its battle screen too, from its name:
    // the server answers a locked one with what is missing (the screen
    // lists it), and lets a beaten one be fought again.
    let head = if !available {
        let id = boss.id.clone();
        view! {
            <button class="boss-go" type="button" on:click=move |_| fight.run(id.clone())>
                {portrait}<b>{boss.name.clone()}</b>
            </button>
        }
        .into_any()
    } else {
        view! { {portrait}<b>{boss.name.clone()}{tag}</b> }.into_any()
    };
    view! { <div class="boss">{head}{right}</div> }
}

/// Whether a boss row's class is the one of the "available" state.
fn state_is_available(class: &str) -> bool {
    class.is_empty()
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
    use lambdaria_shared::content::IslandRef;
    use lambdaria_shared::progress::ChapterProgress;

    use super::*;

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
}
