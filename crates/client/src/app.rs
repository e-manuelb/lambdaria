//! The root component: the game canvas filling the window, with the title
//! and the connection status on top of it, the minimap in the corner, the
//! wave and dance buttons at the bottom right and the notice of a refused
//! door, and the chat panel at the bottom left (`ui/chat.rs`). Before the
//! game, the entry screen or the first-login card shows over the darkened
//! plaza (`ui/`), as `GET /me` decides. Over the game: a player's card, a
//! chat line's menu, the report dialog and their notices (M2 Task 17), and
//! for an account, the account menu (M2 Task 18). The privacy policy and
//! the terms open over everything from their `#privacy` and `#terms` links.

use std::rc::Rc;

use leptos::html::Canvas;
use leptos::prelude::*;
use leptos::task::spawn_local;
use wasm_bindgen::{JsCast, JsValue};
use web_sys::{HtmlElement, KeyboardEvent};

use lambdaria_shared::build::{BuildProfile, BuildScreen};
use lambdaria_shared::content::{BossId, IslandRef, MasterId, Track as ContentTrack};
use lambdaria_shared::lesson::{LessonView, MasterOutline, Outline, TechniqueView};
use lambdaria_shared::progress::{self as rules, Progress};
use lambdaria_shared::protocol::{ClientMsg, Gesture, PlayerId, RoomKind, SailRefusal, ServerMsg};
use lambdaria_shared::world::{Place, Visitor};

use crate::api::{self, Me, MeAnswer};
use crate::arena::{self, Back, BattleFrom, Dais, DoorState};
use crate::build::{REFRESH_LIMIT, Refresh, entry_visible};
use crate::build_profile::{own_profile, reported_repo};
use crate::chat_log::{ChatLog, Gate, WIDE_PX};
use crate::content::{self, ContentCache};
use crate::crossing;
use crate::hud::{Hud, review_badge};
use crate::i18n::{Arg, Lang, lang_from_tag, t, t_args, t_with};
use crate::input::{KeyIntent, is_typing_target, key_intent};
use crate::net::{self, ConnStatus, Link, SERVER_URL};
use crate::receipts::{self, Claimed};
use crate::safety::{REPORT_TIMEOUT_MS, Safety};
use crate::scene::{self, Scene, SceneHud};
use crate::study::battle::{BattlePlay, Screen as BattleScreen};
use crate::study::chapter::ChapterPlay;
use crate::study::{Finished, Study};
use crate::theme::{self, theme_for};
use crate::ui::account_menu::{
    Account, AccountButton, AccountMenu, DeleteStep, MenuState, load_rows,
};
use crate::ui::backpack::{Backpack, BackpackActions, Tab};
use crate::ui::battle::{Battle, BattleActions, BattleInfo, BossArt, BossArtSlot};
use crate::ui::build::{Build, Start as BuildStart};
use crate::ui::catalog::{BOOK_ICON, Catalog, CatalogActions, Drawer, Load, find_master};
use crate::ui::chat::{ChatPanel, SheetLayout, go_sign_in, page_now_ms, unix_now};
use crate::ui::crossing::{ArrivalBand, CrossingBand};
use crate::ui::dialogue::{Dialogue, DialogueActions, master_head};
use crate::ui::dock::{DockActions, DockPanel, DockPlace, DockState, TAP_ICON, island_place};
use crate::ui::entry::{Entry, Notice, ONE_TIME_PARAMS, leave_query};
use crate::ui::first_login::FirstLogin;
use crate::ui::ide::Ide;
use crate::ui::legal::{Doc, LegalPage};
use crate::ui::message_menu::{MessageMenu, menu_model};
use crate::ui::notices::{
    MAX_PHONE, MAX_WIDE, Notice as Progressed, NoticeAction, NoticeStack, Notices,
};
use crate::ui::pixel;
use crate::ui::player_card::{Action, DrawPortrait, ENTER_ICON, Icon, PlayerCard, card_model};
use crate::ui::replaced::ReplacedNotice;
use crate::ui::report::{ReportDialog, ReportForm, ReportTarget};
use crate::ui::review::Review;
use crate::ui::toast::{Shown, TOAST_MS, Toast, ToastLine, show};
use crate::ui::workshop::Workshop;
use crate::ui::{Pop, Screen, query_param, query_without, screen_for};
use crate::visited;

/// Text for each connection status, in the player's language.
pub fn status_text(lang: Lang, status: &ConnStatus) -> String {
    // Book ch. 6 (match): one arm per status; a new status will not compile
    // until it gets a text here.
    match status {
        ConnStatus::Connecting => t(lang, "status-connecting"),
        ConnStatus::Connected { protocol } => t_with(
            lang,
            "status-connected",
            &[("protocol", i64::from(*protocol))],
        ),
        ConnStatus::Disconnected => t(lang, "status-disconnected"),
        ConnStatus::MustReload => t(lang, "status-must-reload"),
        ConnStatus::Replaced => t(lang, crate::ui::replaced::NOTICE_KEY),
    }
}

/// The Fluent key of the minimap's title in each room with a fixed name
/// (the door panel's too). Islands and arenas are named from the content:
/// see `place_label`.
pub fn minimap_title(room: RoomKind) -> &'static str {
    match room {
        RoomKind::StudyRoom => "minimap-study-room",
        RoomKind::Plaza | RoomKind::Island | RoomKind::Arena => "minimap-plaza",
    }
}

/// The place's name under the minimap: "Lambda Plaza", "JVM Island",
/// "Arena · JVM Island". `island` is the island's name from the content,
/// in `lang`; while the outline is on its way there is none, and the title
/// stays empty rather than name the wrong place.
pub fn place_label(lang: Lang, room: RoomKind, island: Option<&str>) -> String {
    // Book ch. 6 (match on a tuple): the room and whether the name is
    // known, matched together; `_` takes whatever is left.
    match (room, island) {
        (RoomKind::Island, Some(name)) => island_place(lang, name),
        (RoomKind::Arena, Some(name)) => {
            let place = island_place(lang, name);
            t_args(lang, "place-arena", &[("place", Arg::Text(&place))])
        }
        (RoomKind::Island | RoomKind::Arena, None) => String::new(),
        (RoomKind::Plaza | RoomKind::StudyRoom, _) => t(lang, minimap_title(room)),
    }
}

/// Which kind of place the minimap shows: the scene says plaza or study
/// room from the map it draws; the last `Welcome` says whether that is an
/// island (`on_island`) or an island's arena (`at_island`: the island of
/// the island or arena you are in).
pub fn minimap_room(scene_room: RoomKind, on_island: bool, at_island: bool) -> RoomKind {
    match (scene_room, on_island, at_island) {
        (RoomKind::StudyRoom, _, _) => RoomKind::StudyRoom,
        (_, true, _) => RoomKind::Island,
        (_, false, true) => RoomKind::Arena,
        (room, false, false) => room,
    }
}

/// The phone's gesture buttons, from the screen's bottom in CSS pixels:
/// 52 px squares 12 px above the edge (`.gest` in `styles/hud.css`), plus
/// a gap.
pub const GESTURE_STRIP: f64 = 72.0;

/// How much of the screen's bottom the camera keeps the map out of: the
/// open chat sheet and its keyboard, or on a phone without the sheet the
/// gesture buttons, so the pier and the boat show whole above them.
pub fn bottom_inset(layout: SheetLayout, wide: bool) -> f64 {
    if layout.sheet > 0.0 || layout.keyboard > 0.0 {
        layout.sheet + layout.keyboard
    } else if wide {
        0.0
    } else {
        GESTURE_STRIP
    }
}

/// Whether the window is a computer's (`WIDE_PX` or wider) right now.
/// The open card's build profile, when the one loaded is for player `id`
/// (a late answer for a card already closed is for someone else).
fn card_profile(loaded: &Option<(PlayerId, BuildProfile)>, id: PlayerId) -> Option<&BuildProfile> {
    loaded
        .as_ref()
        .filter(|(of, _)| *of == id)
        .map(|(_, profile)| profile)
}

fn wide_now() -> bool {
    window()
        .inner_width()
        .ok()
        .and_then(|w| w.as_f64())
        .is_some_and(|w| w >= WIDE_PX)
}

/// The minimap's button label: what a tap does next.
pub fn minimap_label(collapsed: bool) -> &'static str {
    if collapsed {
        "minimap-show"
    } else {
        "minimap-hide"
    }
}

/// The arena of the island you are on (M4 Task 14): its door's state and
/// its dais, for the plates over the scene.
#[derive(Debug, Clone, PartialEq)]
struct ArenaView {
    island: IslandRef,
    door: DoorState,
    dais: Option<Dais>,
}

/// The minimap in the top-right corner (HUD sheet, M1.5 Task 3): the whole
/// panel is a button; a tap collapses it to a 44 px button with a map icon,
/// and back. The scene paints the canvas (`scene.rs`).
///
/// `title` is the place's name under the map (`place_label`); a long one
/// wraps to two lines at the panel's width and stops there with an
/// ellipsis (`styles/hud.css`).
#[component]
fn Minimap(lang: RwSignal<Lang>, title: Signal<String>, canvas: NodeRef<Canvas>) -> impl IntoView {
    let (collapsed, set_collapsed) = signal(false);
    view! {
        <button
            class="mini"
            type="button"
            class:collapsed=move || collapsed.get()
            aria-expanded=move || (!collapsed.get()).to_string()
            aria-label=move || t(lang.get(), minimap_label(collapsed.get()))
            // Book ch. 13 (closures): `update` takes a closure that changes
            // the value in place.
            on:click=move |_| set_collapsed.update(|c| *c = !*c)
        >
            <canvas node_ref=canvas></canvas>
            // A long name is cut to two lines (`styles/hud.css`);
            // `title` keeps it whole for a hover and for assistive technology.
            <span class="mt" title=move || title.get()>{move || title.get()}</span>
            // Two stacked diamonds and a coral dot: the collapsed icon.
            <svg class="mi" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"
                stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                <path d="M12 4.5 21 9.5 12 14.5 3 9.5Z"></path>
                <path d="M3 14l9 5 9-5"></path>
                <circle cx="12" cy="9.5" r="1.7" fill="#ff5a4f" stroke="none"></circle>
            </svg>
        </button>
    }
}

/// The scene, once it has started, for the gesture buttons to reach.
// `LocalStorage`: the scene holds browser objects and `Rc`s, which never
// leave the page's one thread, so the value is kept only there.
pub(crate) type SceneSlot = StoredValue<Option<Rc<Scene>>, LocalStorage>;

/// The Fluent key of a gesture's label.
pub fn gesture_label(gesture: Gesture) -> &'static str {
    match gesture {
        Gesture::Wave => "gesture-wave",
        Gesture::Dance => "gesture-dance",
    }
}

/// The wave and dance buttons at the bottom right (HUD sheet, M1.5 Task
/// 3): 52 px squares with an icon on a phone; on a wider screen also the
/// label and the key that does the same (1 and 2). Gold while the gesture
/// goes on; the wave's bar drains over its 3 seconds. The scene decides
/// what each button shows (`hud.rs`); a press asks the scene to send the
/// gesture.
#[component]
fn Gestures(lang: RwSignal<Lang>, hud: ReadSignal<Hud>, scene: SceneSlot) -> impl IntoView {
    // Book ch. 13 (closures): this closure captures only `scene`, which is
    // `Copy`, so the closure is `Copy` too and both buttons can use it.
    let press = move |gesture: Gesture| {
        scene.with_value(|slot| {
            if let Some(scene) = slot {
                scene.gesture(gesture);
            }
        });
    };
    let wave_bar = move || format!("scaleX({:.2})", f64::from(hud.get().wave_left) / 100.0);
    let label = move |gesture: Gesture| move || t(lang.get(), gesture_label(gesture));
    view! {
        <div class="gest" role="group" aria-label=move || t(lang.get(), "gesture-group")>
            <button
                class="gb"
                type="button"
                aria-label=label(Gesture::Wave)
                aria-keyshortcuts="1"
                aria-pressed=move || hud.get().wave.active.to_string()
                disabled=move || hud.get().wave.disabled
                on:click=move |_| press(Gesture::Wave)
            >
                // An open hand with two motion arcs.
                <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"
                    stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                    <path d="M5.5 11V6.5"></path>
                    <path d="M9.2 10V3.5"></path>
                    <path d="M12.8 10V4"></path>
                    <path d="M16.5 10.5V6.5"></path>
                    <path d="M5.5 11v3a5.5 5.5 0 0 0 11 0v-3.5"></path>
                    <path d="M5.5 14 2.8 11.3"></path>
                    <path d="M9 19.5V22h4v-2.5"></path>
                    <path d="M19.6 4a4.5 4.5 0 0 1 1.6 3.4"></path>
                    <path d="M19.6 9.4a2.5 2.5 0 0 1 .7 1.6"></path>
                </svg>
                <span class="lbl">{label(Gesture::Wave)}</span>
                <kbd aria-hidden="true">"1"</kbd>
                <i class="prog" aria-hidden="true" style:transform=wave_bar></i>
            </button>
            <button
                class="gb"
                type="button"
                aria-label=label(Gesture::Dance)
                aria-keyshortcuts="2"
                aria-pressed=move || hud.get().dance.active.to_string()
                disabled=move || hud.get().dance.disabled
                on:click=move |_| press(Gesture::Dance)
            >
                // A music note with a small spark.
                <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"
                    stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                    <circle cx="8" cy="17.5" r="3"></circle>
                    <path d="M11 17.5V4"></path>
                    <path d="M11 4c1.4 2.4 5.5 2.6 5.5 6.6"></path>
                    <path d="M19.5 14.5v4M17.5 16.5h4"></path>
                </svg>
                <span class="lbl">{label(Gesture::Dance)}</span>
                <kbd aria-hidden="true">"2"</kbd>
            </button>
        </div>
    }
}

/// The lesson window open over the game (M3 Task 15).
#[derive(Debug, Clone, PartialEq)]
enum Lessons {
    Catalog,
    /// A master's dialogue, with the chapter the server recorded last for
    /// that master, if the dialogue has not shown it yet.
    // Book ch. 15 (`Box`): the master lives on the heap, so the enum stays
    // small for its usual value, `Catalog`.
    Dialogue(Box<MasterOutline>, Option<Finished>),
    /// The IDE on the chapter with this `index`, of the lesson the
    /// dialogue loaded (M3 Task 16).
    Ide(u8),
    /// The backpack, on a tab (M3 Task 18).
    Backpack(Tab),
    /// A master's spaced review, in the IDE frame (M3 Task 18).
    Review(Box<MasterOutline>),
    /// A boss battle (M3 Task 19), and whether its stage is at night.
    Battle(Box<BattleInfo>, bool),
    /// Build mode's panel (M4.5 Task 10), opening as `BuildStart` says.
    Build(Box<BuildStart>),
}

/// What `e` asks of the windows over the game: the L key opens the
/// catalog, B the backpack. Not a shortcut, not a held-down repeat, and
/// not typed into a text field.
fn window_key(e: &KeyboardEvent) -> KeyIntent {
    if e.ctrl_key() || e.meta_key() || e.alt_key() || e.repeat() {
        return KeyIntent::Nothing;
    }
    let typing = e
        .target()
        .and_then(|t| t.dyn_into::<HtmlElement>().ok())
        .is_some_and(|el| is_typing_target(&el.tag_name(), el.is_content_editable()));
    key_intent(&e.key(), &e.code(), typing)
}

/// The browser's preferred language, falling back to English.
fn browser_lang() -> Lang {
    let tag = window().navigator().language().unwrap_or_default();
    lang_from_tag(&tag)
}

/// The language to start in: the `?lang=` the page was reloaded with
/// after leaving an account, or the browser's.
fn start_lang() -> Lang {
    let query = window().location().search().unwrap_or_default();
    query_param(&query, "lang")
        .and_then(Lang::from_tag)
        .unwrap_or_else(browser_lang)
}

/// Reads the notice the address carries (the server's `?login=<code>`, or
/// the client's own `?left=<code>`), and removes the one-time parameters
/// from the address bar, so a reload does not show it again.
fn take_login_notice() -> Option<Notice> {
    let location = window().location();
    let query = location.search().unwrap_or_default();
    let notice = Notice::from_query(&query)?;
    let path = location.pathname().unwrap_or_default();
    let hash = location.hash().unwrap_or_default();
    let kept = ONE_TIME_PARAMS
        .iter()
        .fold(query.clone(), |q, name| query_without(&q, name));
    let url = format!("{path}{kept}{hash}");
    if let Ok(history) = window().history() {
        let _ = history.replace_state_with_url(&JsValue::NULL, "", Some(&url));
    }
    Some(notice)
}

/// The page's address without its `#fragment`.
/// `?arena=` (debug builds only) draws a made-up progress in the arena.
#[cfg(debug_assertions)]
fn forced_arena_progress(outline: &Outline, island: &IslandRef) -> Option<Progress> {
    let query = window().location().search().unwrap_or_default();
    crate::debug::arena_progress(&query, outline, island)
}

/// Release builds have no `debug` module: the arena always shows your
/// real progress. A function (not a `let forced = None;`) keeps clippy's
/// `unnecessary_literal_unwrap` quiet at the call site.
#[cfg(not(debug_assertions))]
fn forced_arena_progress(_outline: &Outline, _island: &IslandRef) -> Option<Progress> {
    None
}

fn url_without_hash() -> String {
    let location = window().location();
    format!(
        "{}{}",
        location.pathname().unwrap_or_default(),
        location.search().unwrap_or_default()
    )
}

#[component]
pub fn App() -> impl IntoView {
    // Book ch. 15 (shared state): `RwSignal` is a handle to one value that
    // every screen reads and the language buttons write; it is `Copy`, so
    // each closure gets its own handle to the same value.
    let lang = RwSignal::new(start_lang());
    let screen = RwSignal::new(Screen::Loading);
    let notice = RwSignal::new(take_login_notice());
    let login_available = RwSignal::new(true);

    // A signal is a value the UI reacts to: writing it re-renders only the
    // parts that read it, here the status line.
    let (status, set_status) = signal(ConnStatus::Connecting);
    // Another tab of the account took over (ADR 039): the notice shows,
    // and the HUD hides as it does behind the entry card.
    let replaced = Memo::new(move |_| status.with(|s| *s == ConnStatus::Replaced));

    let (room, set_room) = signal(RoomKind::Plaza);
    let (hud, set_hud) = signal(Hud::default());
    // Light or Night (`theme.rs`): the saved choice, and the sky as the
    // scene reports it. `main` already set the theme for the first paint;
    // this keeps it right while the page stays open.
    let choice = theme::saved_choice();
    let (night, set_night) = signal(scene::page_is_night());
    Effect::new(move |_| theme::show(theme_for(choice, night.get())));
    let scene_slot: SceneSlot = StoredValue::new_local(None);
    let playing = StoredValue::new(false);

    // The chat (M2 Task 15): its lines, what the field may do, the
    // connection to send on, and the phone sheet's layout.
    let chat_log = RwSignal::new_local(ChatLog::new(false));
    let gate = RwSignal::new(Gate::default());
    let link_slot: StoredValue<Option<Link>, LocalStorage> = StoredValue::new_local(None);
    let layout = RwSignal::new(SheetLayout::default());

    // Mute, block and report (M2 Task 17): what the server said about who
    // you hear, the card or menu open, the report being written, and the
    // notice on screen.
    let safety = RwSignal::new(Safety::default());
    let pop = RwSignal::new(None::<Pop>);
    let report = RwSignal::new(None::<ReportForm>);
    let toast = RwSignal::new(None::<Shown>);

    // The account menu (M2 Task 18): the signed-in account (`None` for a
    // guest), whether the menu is open, and its state.
    let account = RwSignal::new(None::<Account>);
    let menu_open = RwSignal::new(false);
    let menu_state = MenuState::new();
    // The legal page open over everything, from the `#privacy` and
    // `#terms` links; `opened_here` says a link of this page opened it, so
    // "Back" can step back in the history instead of leaving the site.
    let legal = RwSignal::new(Doc::from_hash(
        &window().location().hash().unwrap_or_default(),
    ));
    let opened_here = StoredValue::new(false);

    // The lessons (M3 Task 15): what the server said about the player's
    // study, the account's track, the catalog or dialogue open, and the
    // content this visit has fetched. `new_local`: the outline and the
    // lesson are shared through `Rc`, which stays on the page's thread.
    let study = RwSignal::new(Study::default());
    let track = RwSignal::new(None::<ContentTrack>);
    // Build mode (M4.5 Task 10): the answer of `GET /me/build` for an
    // account (`None` before it, for a guest, or when it failed), and the
    // workshop's state with the tracks that have exercises (Task 17). The
    // HUD shows the Project button only when one of them has something to
    // show.
    let build = RwSignal::new(None::<BuildScreen>);
    // A number that changes when `build` was written since the last read,
    // by the panel too. A memo runs when it is read, so several writes
    // between two reads count as one.
    let writes = Memo::new(move |n: Option<&u32>| {
        build.track();
        n.map_or(0, |n| n + 1)
    });
    let refresh = StoredValue::new(Refresh::default());
    // The number of the request to send, from a caller or from the timer of
    // one that hung.
    let turn = RwSignal::new(None::<u32>);
    // Asks for the project screen; the one shown stays until the answer, or
    // if it fails.
    let load_build = move || {
        #[cfg(debug_assertions)]
        if crate::debug::has_build_demo(&window().location().search().unwrap_or_default()) {
            return;
        }
        if account.with_untracked(Option::is_none) {
            return;
        }
        if let Some(n) = refresh.try_update_value(Refresh::ask).flatten() {
            turn.set(Some(n));
        }
    };
    Effect::new(move |_| {
        let mut next = turn.get();
        spawn_local(async move {
            // Book ch. 19 (patterns): the loop goes on while there is a number.
            while let Some(n) = next {
                set_timeout(
                    move || {
                        if let Some(n) = refresh.try_update_value(|r| r.expired(n)).flatten() {
                            turn.set(Some(n));
                        }
                    },
                    std::time::Duration::from_secs(REFRESH_LIMIT),
                );
                let before = writes.get_untracked();
                let base = api::api_base(SERVER_URL);
                let mut answer = api::get_build(&base).await.ok();
                // An equal answer redraws nothing. News must be of the account
                // on this page: another tab may have changed the cookie's.
                let news = |b: &Option<BuildScreen>| answer.is_some() && *b != answer;
                if build.with_untracked(|b| b.is_some() && news(b)) {
                    let me = api::get_me(&base).await;
                    let same = account.with_untracked(|a| match (a, &me) {
                        (Some(a), Ok(MeAnswer::SignedIn(me))) => a.login == me.login,
                        _ => false,
                    });
                    if !same {
                        answer = None;
                    }
                }
                let wrote = writes.get_untracked() != before;
                let after = refresh.try_update_value(|r| r.answered(n, wrote));
                let (usable, again) = after.unwrap_or_default();
                if usable && answer.is_some() && build.with_untracked(|b| *b != answer) {
                    build.set(answer);
                }
                next = again;
            }
        });
    });
    let ws = Workshop::new();
    let workshop = Memo::new(move |_| ws.tracks());
    // Build mode on the profile (M4.5 Task 11): the account's own, read
    // from its project screen, and the open card's, from
    // `GET /build/profile/{handle}` with the id it is for.
    let own_build = Memo::new(move |_| build.with(|b| b.as_ref().map(own_profile)));
    let card_build = RwSignal::new(None::<(PlayerId, BuildProfile)>);
    // Each time a card opens, an account asks for that player's profile;
    // a guest sees none (the server keeps build mode to accounts).
    Effect::new(move |_| {
        let Some(Pop::Card(picked)) = pop.get() else {
            return;
        };
        card_build.set(None);
        if account.with_untracked(Option::is_none) {
            return;
        }
        let id = picked.id;
        // `?social&cardBuild=` (debug.rs): a made-up profile instead.
        #[cfg(debug_assertions)]
        {
            let query = window().location().search().unwrap_or_default();
            if let Some(profile) = crate::debug::card_build(&query) {
                card_build.set(Some((id, profile)));
                return;
            }
        }
        spawn_local(async move {
            let base = api::api_base(SERVER_URL);
            if let Ok(Some(profile)) = api::get_build_profile(&base, id.0).await {
                card_build.set(Some((id, profile)));
            }
        });
    });
    let build_entry = Memo::new(move |_| {
        let guest = account.with(Option::is_none);
        build.with(|b| workshop.with(|w| entry_visible(guest, b.as_ref(), w)))
    });
    let lessons = RwSignal::new(None::<Lessons>);
    let cache: StoredValue<ContentCache, LocalStorage> =
        StoredValue::new_local(ContentCache::default());
    let outline = RwSignal::new_local(Load::<Rc<Outline>>::Loading);
    let lesson = RwSignal::new_local(Load::<Rc<LessonView>>::Loading);
    // The chapter going on in the IDE, judged by the server (M3 Task 17).
    let chapter_play = RwSignal::new(None::<ChapterPlay>);
    // The backpack's names and descriptions, the progress notices, and
    // what they need to remember (M3 Task 18): the boss being fought, how
    // many `Welcome`s came, whether a `Progress` came yet, and whether the
    // guest notice was shown this visit.
    let techniques = RwSignal::new_local(Load::<Rc<Vec<TechniqueView>>>::Loading);
    let notices = RwSignal::new(Notices::default());
    let fighting = StoredValue::new(None::<BossId>);
    // The boss battle going on, judged by the server (M3 Task 19), and the
    // bosses' pictures, drawn once per visit.
    let battle_play = RwSignal::new(None::<BattlePlay>);
    // Where the battle was opened from: its "Back" returns there.
    let battle_from = StoredValue::new(BattleFrom::Catalog);
    // A `BossStarted` no battle screen waits for: the screen for it opens
    // further down (`start_battle`'s neighbour), then takes the frame.
    let server_fight = RwSignal::new(None::<ServerMsg>);
    // The boss whose battle was closed before the server's `BossStarted`
    // came: that late answer opens nothing.
    let left_waiting = StoredValue::new(None::<BossId>);
    let boss_art: BossArtSlot = StoredValue::new_local(BossArt::default());
    let welcomes = StoredValue::new(0_u32);
    let progress_seen = StoredValue::new(false);
    let guest_told = StoredValue::new(false);
    // The dock (M4 Task 10): whether its panel is open, the island you are
    // on (for the panel's title), the islands this browser visited (a flag
    // only, the server ignores it), the last sail's refusal, whether a
    // sail waits for its answer, and the islands whose "open" notice was
    // already told this visit (from `Progress` or from `IslandOpened`).
    let dock_open = RwSignal::new(false);
    let here = RwSignal::new(None::<IslandRef>);
    let visited = RwSignal::new(visited::stored());
    let sail_refusal = RwSignal::new(None::<SailRefusal>);
    let sail_waiting = RwSignal::new(false);
    let islands_told = StoredValue::new(Vec::<IslandRef>::new());
    // The boss arena (M4 Task 14): the island whose map or arena you are
    // in (`here` is the island only), and the last door refusal's reason
    // with when it came, for the door notice.
    let arena_island = RwSignal::new(None::<IslandRef>);
    let door_reason = RwSignal::new(None::<(String, f64)>);
    // The crossing going on (M4 Task 12): from where to where, for its
    // band. The scene keeps the crossing itself (`crossing.rs`).
    let voyage = RwSignal::new(None::<(Place, Place)>);
    let send_study = Callback::new(move |msg: ClientMsg| {
        link_slot.with_value(|link| link.as_ref().is_some_and(|link| link.send(&msg)))
    });
    #[cfg(debug_assertions)]
    let notice_shown = StoredValue::new(false);
    // A study frame for the chapter going on, and what must follow it.
    // Book ch. 17 (async): sending and answering are decoupled. A pick
    // goes out on the socket and returns at once; the server's answer
    // comes later, in its own frame, through the socket's callback. So
    // the chapter only marks a pick as "on its way", and this frame is
    // what moves it on (and may send the next message).
    let play_frame = move |msg: &ServerMsg| {
        let mut out = Vec::new();
        chapter_play.update(|p| {
            if let Some(p) = p {
                out = p.on_server(msg);
                // `?studyNotice=` (debug builds, `debug.rs`): a refusal, a
                // lost connection or a restart, once the chapter started.
                #[cfg(debug_assertions)]
                if matches!(msg, ServerMsg::ChapterStarted { .. }) && !notice_shown.get_value() {
                    let query = window().location().search().unwrap_or_default();
                    if let Some(more) = crate::debug::study_notice(&query, p) {
                        notice_shown.set_value(true);
                        out.extend(more);
                    }
                }
            }
        });
        for msg in out {
            send_study.run(msg);
        }
    };
    // Starts chapter `index` of `master` on the server. Sent while offline,
    // it waits as if the connection had dropped: the next `Welcome` starts
    // it.
    let start_chapter = move |master: MasterId, index: u8| {
        let (mut play, msg) = ChapterPlay::start(master, index);
        if !send_study.run(msg) {
            play.on_disconnect();
        }
        chapter_play.set(Some(play));
    };
    // The chapter is done and recorded: the master's dialogue says so
    // ("Chapter k of n done" or the `after` line with the techniques).
    let chapter_done = move || {
        let done = chapter_play.with_untracked(|p| p.as_ref().is_some_and(ChapterPlay::is_done));
        let Load::Ready(lesson_now) = lesson.get_untracked() else {
            return;
        };
        if !done {
            return;
        }
        chapter_play.set(None);
        let id = lesson_now.master.clone();
        let head = outline
            .with_untracked(|o| match o {
                Load::Ready(o) => find_master(o, &id).cloned(),
                _ => None,
            })
            .unwrap_or_else(|| master_head(&lesson_now));
        let mut finished = None;
        study.update(|s| finished = s.take_finished(&id));
        lessons.set(Some(Lessons::Dialogue(Box::new(head), finished)));
    };
    // The connection dropped: the server forgot the chapter going on.
    // Book ch. 17 (async): the reconnect happens on its own timer in
    // `net.rs`; this effect only reacts to the status it reports, and the
    // `Welcome` after it restarts the chapter (`ChapterPlay::on_server`).
    Effect::new(move |_| {
        if status.get() == ConnStatus::Disconnected {
            chapter_play.update(|p| {
                if let Some(p) = p {
                    p.on_disconnect();
                }
            });
            // A sail on its way has no answer coming, and a boat at sea
            // goes nowhere: the reconnect lands in the plaza (ADR 020).
            sail_waiting.set(false);
            scene_slot.with_value(|scene| {
                if let Some(scene) = scene {
                    scene.cancel_crossing();
                }
            });
            // The server forgets the fight too: the screen says so.
            battle_play.update(|p| {
                if let Some(p) = p {
                    p.on_disconnect();
                }
            });
        }
    });
    let notify = move |toasts: Vec<Toast>| {
        // Book ch. 13 (iterators): only the last notice stays on screen.
        if let Some(last) = toasts.into_iter().last() {
            show(toast, last);
        }
    };
    // Book ch. 17 (async): the outline is fetched in the background, once
    // per language and version (`ContentCache`); the catalog shows
    // "Loading…" until it comes.
    let load_outline = move || {
        let in_lang = lang.get_untracked();
        if let Some(cached) = cache.with_value(|c| c.outline(in_lang)) {
            outline.set(Load::Ready(cached));
            return;
        }
        outline.set(Load::Loading);
        spawn_local(async move {
            let answer = content::fetch_outline(&api::api_base(SERVER_URL), in_lang).await;
            let mut kept = None;
            if let Ok(fetched) = answer {
                cache.update_value(|c| kept = Some(c.put_outline(in_lang, fetched)));
            }
            outline.set(kept.map_or(Load::Failed, Load::Ready));
        });
    };
    // The backpack's technique names and descriptions, fetched once per
    // visit (the language does not change while playing).
    let load_techniques = move || {
        if matches!(techniques.get_untracked(), Load::Ready(_)) {
            return;
        }
        techniques.set(Load::Loading);
        let in_lang = lang.get_untracked();
        spawn_local(async move {
            let answer = content::fetch_techniques(&api::api_base(SERVER_URL), in_lang).await;
            techniques.set(answer.map_or(Load::Failed, |list| Load::Ready(Rc::new(list))));
        });
    };
    let tell = move |notice: Progressed| notices.update(|n| n.push(notice));
    // A guest's receipt (from `ChapterDone` or a boss victory) is kept in
    // this browser; the first one of the visit also tells the guest that
    // their progress stays here.
    let keep_receipt = move |receipt: lambdaria_shared::study::Receipt| {
        if account.with_untracked(Option::is_some) {
            return;
        }
        receipts::keep(receipt, unix_now());
        if !guest_told.get_value() {
            guest_told.set_value(true);
            tell(Progressed::Guest);
        }
    };
    // Claims the receipts kept in this browser for the signed-in account
    // (M3 Task 18); `then` runs after it, whatever happened. Receipts
    // claimed while already playing are shown at once: the server sends no
    // new `Progress` for a claim, and the next `Welcome` brings it anyway.
    let claim = move |playing_now: bool, then: Box<dyn FnOnce()>| {
        spawn_local(async move {
            let base = api::api_base(SERVER_URL);
            if let Some((Claimed::Moved { .. }, sent)) =
                receipts::claim_stored(&base, unix_now()).await
            {
                tell(Progressed::Moved);
                if playing_now {
                    study.update(|s| {
                        for receipt in &sent {
                            if let lambdaria_shared::study::ReceiptKind::Chapter {
                                master,
                                chapter,
                                extra,
                            } = &receipt.kind
                            {
                                s.show_done(master, *chapter, *extra);
                            }
                        }
                    });
                }
            }
            then();
        });
    };
    // After every `Welcome`: a guest sends back its receipts (the server
    // answers with its `Progress`); an account that still has receipts
    // here (a claim that failed) tries the claim again.
    let on_welcome = move || {
        welcomes.update_value(|n| *n += 1);
        // The outline lets a new `Progress` tell which islands it opened.
        if !matches!(outline.get_untracked(), Load::Ready(_)) {
            load_outline();
        }
        if account.with_untracked(Option::is_none) {
            let kept = receipts::stored(unix_now());
            if !kept.is_empty() {
                send_study.run(ClientMsg::GuestProgress { receipts: kept });
            }
        } else if welcomes.get_value() > 1 {
            claim(true, Box::new(|| {}));
        }
    };
    // A new `Progress`: the islands it opens are told (not the first
    // snapshot of the visit, which opens nothing new).
    // The islands open in `after` and not in `before` are told, and a
    // victory's screen shows the island it opened.
    // One island opened: a victory's screen shows it, and an account is
    // told once per visit, whether a new `Progress` or the server's
    // `IslandOpened` (M4) says it first.
    let tell_island = move |o: &Outline, opened: &IslandRef| {
        let Some((island, n)) = crate::ui::backpack::island_of(o, opened) else {
            return;
        };
        battle_play.update(|p| {
            if let Some(p) = p {
                p.set_opened(island.name.clone());
            }
        });
        let first = islands_told.with_value(|told| !told.contains(opened));
        // A guest plays only the first island of each track (spec 6.6):
        // the victory card asks it to sign in instead.
        if first && account.with_untracked(Option::is_some) {
            islands_told.update_value(|told| told.push(opened.clone()));
            tell(Progressed::IslandOpen {
                n,
                island: island.name.clone(),
            });
        }
    };
    let tell_opened = move |before: &Progress, after: &Progress| {
        let Load::Ready(o) = outline.get_untracked() else {
            return;
        };
        let before = rules::open_islands(&o, before);
        let after = rules::open_islands(&o, after);
        for opened in after.difference(&before) {
            tell_island(&o, opened);
        }
    };
    let islands_opened = move |after: &Progress| {
        let first = !progress_seen.get_value();
        progress_seen.set_value(true);
        if first {
            return;
        }
        study.with_untracked(|s| tell_opened(s.progress(), after));
    };
    // `ChapterDone`: a guest keeps its receipt; the notices say the
    // chapter, or the master, is done, and offer the extra chapter.
    let tell_chapter_done = move |msg: &ServerMsg, extra: bool| {
        let ServerMsg::ChapterDone {
            master,
            chapter,
            master_done,
            techniques: gained,
            receipt,
        } = msg
        else {
            return;
        };
        if let Some(receipt) = receipt {
            keep_receipt(receipt.clone());
        }
        let Load::Ready(lesson_now) = lesson.get_untracked() else {
            return;
        };
        if lesson_now.master != *master || extra {
            return;
        }
        let required: Vec<_> = lesson_now.chapters.iter().filter(|c| !c.extra).collect();
        if !*master_done {
            if let Some(done) = required.iter().find(|c| c.index == *chapter) {
                let mine = track.get_untracked();
                tell(Progressed::ChapterDone {
                    k: *chapter,
                    n: required.len() as u8,
                    title: crate::content::pick_chapter(done, mine).title.clone(),
                });
            }
            return;
        }
        // Book ch. 13 (iterators): the names of the techniques gained, in
        // the lesson's language.
        let names = gained
            .iter()
            .filter_map(|id| lesson_now.techniques.iter().find(|t| &t.id == id))
            .map(|t| t.name.clone())
            .collect();
        tell(Progressed::MasterDone {
            master: lesson_now.title.clone(),
            techniques: names,
        });
        let extra_open = lesson_now.chapters.iter().find(|c| c.extra).filter(|c| {
            !study.with_untracked(|s| s.chapters_of(master).is_some_and(|p| p.extra_done))
                && c.index > 0
        });
        if let Some(extra) = extra_open {
            tell(Progressed::Extra {
                title: crate::content::pick_chapter(extra, track.get_untracked())
                    .title
                    .clone(),
                master: master.clone(),
                chapter: extra.index,
            });
        }
    };
    // A boss beaten: its name, from the outline.
    let tell_boss_beaten = move || {
        let Some(boss) = fighting.get_value() else {
            return;
        };
        let name = outline.with_untracked(|o| match o {
            Load::Ready(o) => o
                .tracks
                .iter()
                .flat_map(|t| &t.islands)
                .flat_map(|i| &i.bosses)
                .find(|b| b.id == boss)
                .map(|b| b.name.clone()),
            _ => None,
        });
        if let Some(boss) = name {
            tell(Progressed::BossBeaten { boss });
        }
    };
    // The boss battle takes the keys for itself: 1–8, C and Enter answer
    // it, so the world behind (steps, gestures) and the chat ignore them.
    // Book ch. 18 (patterns): `matches!` tests a value against a pattern.
    let keys_taken =
        Signal::derive(move || lessons.with(|l| matches!(l, Some(Lessons::Battle(..)))));
    Effect::new(move |_| {
        let taken = keys_taken.get();
        scene_slot.with_value(|scene| {
            if let Some(scene) = scene {
                scene.set_keys_taken(taken);
            }
        });
    });
    // The camera keeps the player above the phone's chat sheet, or its
    // gesture buttons.
    Effect::new(move |_| {
        let l = layout.get();
        scene_slot.with_value(|scene| {
            if let Some(scene) = scene {
                scene.set_bottom_inset(bottom_inset(l, wide_now()));
            }
        });
    });

    // The page's language follows the choice, and so do the canvas texts.
    Effect::new(move |_| {
        let lang = lang.get();
        if let Some(html) = document().document_element() {
            let _ = html.set_attribute("lang", lang.tag());
        }
        document().set_title(&t(lang, "app-title"));
        scene_slot.with_value(|scene| {
            if let Some(scene) = scene {
                scene.set_lang(lang);
            }
        });
    });

    // Every room message from the server: the chat, the card's state and
    // the notices react here, then the scene draws it.
    // Book ch. 13 (closures): it captures only `Copy` handles (signals and
    // stored values), so the closure is `Copy` too and can be handed to
    // the connection and, in debug builds, to the `?social` view.
    let on_room = move |msg: ServerMsg| {
        // Book ch. 6 (match): only the messages the chat shows wake
        // it; walks and gestures go to the scene alone.
        match &msg {
            ServerMsg::Welcome { room, .. } => {
                // An account that sailed to a language track's island:
                // the server switched its track, so the catalog's "Your
                // track" and the chapter titles follow (M4 Task 8).
                if account.with_untracked(Option::is_some)
                    && let Some(mine) = api::track_after_welcome(room)
                {
                    track.set(Some(mine));
                }
                // A new place: the dock panel closes, and an island is
                // flagged visited in this browser (the dock's "Quick
                // return").
                let island = room.place.clone().filter(|_| room.key == RoomKind::Island);
                if let Some(island) = &island {
                    visited.set(visited::remember(island.clone(), &visited.get_untracked()));
                }
                here.set(island);
                arena_island.set(
                    room.place
                        .clone()
                        .filter(|_| matches!(room.key, RoomKind::Island | RoomKind::Arena)),
                );
                dock_open.set(false);
                sail_waiting.set(false);
                sail_refusal.set(None);
                // Back after a drop: the chapter going on starts over.
                play_frame(&msg);
                on_welcome();
                chat_log.update(|log| log.apply(&msg));
                // A new room: nobody of the last one is here to act on.
                safety.update(Safety::on_welcome);
                pop.set(None);
                report.set(None);
            }
            ServerMsg::Joined { .. } | ServerMsg::Said { .. } => {
                chat_log.update(|log| log.apply(&msg));
            }
            ServerMsg::Hidden { ids } => {
                chat_log.update(|log| log.apply(&msg));
                // The server is the judge: the mute or block is shown
                // done only now.
                let mut toasts = Vec::new();
                safety.update(|s| toasts = s.on_hidden(ids));
                notify(toasts);
            }
            // The card of a player who left closes.
            ServerMsg::Left { id } => {
                let theirs = pop.with_untracked(|p| match p {
                    Some(Pop::Card(picked)) => picked.id == *id,
                    Some(Pop::Menu(line)) => line.id == *id,
                    None => false,
                });
                if theirs {
                    pop.set(None);
                }
            }
            ServerMsg::ChatAccess { access } => gate.update(|g| g.on_access(*access)),
            // The lessons' progress and a chapter done: the catalog and
            // the dialogue draw from them (the server is the judge).
            ServerMsg::Progress { progress } => {
                islands_opened(&progress.progress);
                study.update(|s| {
                    s.apply(&msg);
                });
            }
            ServerMsg::ChapterDone {
                master, chapter, ..
            } => {
                // The extra chapter is known from the lesson.
                let extra = lesson.with_untracked(|l| match l {
                    Load::Ready(l) if l.master == *master => {
                        l.chapters.iter().any(|c| c.index == *chapter && c.extra)
                    }
                    _ => false,
                });
                study.update(|s| {
                    s.apply(&msg);
                    s.show_done(master, *chapter, extra);
                });
                tell_chapter_done(&msg, extra);
                play_frame(&msg);
                chapter_done();
            }
            // A spaced review's start and end: the review view draws them.
            ServerMsg::ReviewStarted { .. } | ServerMsg::ReviewDone { .. } => play_frame(&msg),
            // A boss fight: its screen draws every frame; a victory is
            // told, and a guest keeps its receipt.
            ServerMsg::BossStarted { boss, .. } => {
                fighting.set_value(Some(boss.clone()));
                // The server is the judge of which fight is on: a fight no
                // screen waits for (a catalog re-fight after the arena's
                // last victory) gets its own screen.
                if left_waiting.get_value().as_ref() == Some(boss) {
                    left_waiting.set_value(None);
                } else if battle_play.with_untracked(|p| BattlePlay::needs_screen(p.as_ref(), boss))
                {
                    server_fight.set(Some(msg.clone()));
                } else {
                    battle_play.update(|p| {
                        if let Some(p) = p {
                            p.on_server(&msg);
                        }
                    });
                }
            }
            ServerMsg::BossTurn { .. }
            | ServerMsg::BossResult { .. }
            | ServerMsg::BossCoffee { .. }
            | ServerMsg::BossRefused { .. } => battle_play.update(|p| {
                if let Some(p) = p {
                    p.on_server(&msg);
                }
            }),
            ServerMsg::BossOver { won, receipt, .. } => {
                battle_play.update(|p| {
                    if let Some(p) = p {
                        p.on_server(&msg);
                    }
                });
                if let Some(receipt) = receipt {
                    keep_receipt(receipt.clone());
                }
                if *won {
                    tell_boss_beaten();
                }
                // A guest gets no `Progress`: the victory is shown from the
                // receipt the server signed, and so is the island it opens.
                if *won
                    && account.with_untracked(Option::is_none)
                    && let Some(boss) = fighting.get_value()
                {
                    let before = study.with_untracked(|s| s.progress().clone());
                    study.update(|s| s.show_boss_beaten(&boss));
                    study.with_untracked(|s| tell_opened(&before, s.progress()));
                }
            }
            // The study session's frames: the IDE draws them.
            ServerMsg::ChapterStarted { .. }
            | ServerMsg::SlotOpened { .. }
            | ServerMsg::SlotResult { .. }
            | ServerMsg::QuestionAsked { .. }
            | ServerMsg::QuestionResult { .. }
            | ServerMsg::StudyRefused { .. } => play_frame(&msg),
            // The sail was refused: the dock panel shows why (it opens
            // again if it was closed meanwhile).
            ServerMsg::SailRefused { reason } => {
                sail_waiting.set(false);
                sail_refusal.set(Some(reason.clone()));
                dock_open.set(true);
            }
            // An island opened (M4, ADR 031): the notice, once; the dock
            // panel redraws from the progress by itself.
            ServerMsg::IslandOpened { island } => {
                if let Load::Ready(o) = outline.get_untracked() {
                    tell_island(&o, island);
                }
                sail_refusal.set(None);
            }
            // A door the server kept shut (M4 Task 14): the door notice
            // that follows says why (the arena's masters or bosses left).
            ServerMsg::DoorRefused { reason } => {
                let reason = match outline.get_untracked() {
                    Load::Ready(o) => arena::refused_text(lang.get_untracked(), Some(&o), reason),
                    _ => arena::refused_text(lang.get_untracked(), None, reason),
                };
                door_reason.set(Some((reason, page_now_ms())));
            }
            ServerMsg::Reported => {
                let mut done = None;
                safety.update(|s| done = s.on_reported());
                notify(done.into_iter().collect());
            }
            // A refusal while a report waits is the report's answer
            // (ADR 027); otherwise it is about your last chat line.
            ServerMsg::ChatRefused { reason } => {
                let mut failed = None;
                safety.update(|s| failed = s.on_refused());
                match failed {
                    Some(failed) => show(toast, failed),
                    None => gate.update(|g| g.on_refused(*reason, unix_now())),
                }
            }
            _ => {}
        }
        scene_slot.with_value(|scene| {
            if let Some(scene) = scene {
                scene.on_server_msg(msg);
            }
        });
    };
    // `?social` (debug builds only, `debug.rs`): guests and lines for the
    // screenshots of the card, the menu, the dialog and the notices.
    #[cfg(debug_assertions)]
    let social = StoredValue::new(crate::debug::Social::from_query(
        &window().location().search().unwrap_or_default(),
    ));
    #[cfg(debug_assertions)]
    let toast_ms = if social.with_value(|s| s.as_ref().is_some_and(|s| s.toast.is_some())) {
        60_000
    } else {
        TOAST_MS
    };
    #[cfg(not(debug_assertions))]
    let toast_ms = TOAST_MS;
    // `?notices=` (debug builds, `debug.rs`): the progress notices stay
    // on screen for the screenshots.
    #[cfg(debug_assertions)]
    let hold_notices =
        crate::debug::hold_notices(&window().location().search().unwrap_or_default());
    #[cfg(not(debug_assertions))]
    let hold_notices = false;
    #[cfg(debug_assertions)]
    let social_done = StoredValue::new(false);
    #[cfg(debug_assertions)]
    let social_demo = move |at: lambdaria_shared::protocol::TilePos,
                            you: lambdaria_shared::protocol::PlayerId| {
        use crate::debug::Social;
        use crate::safety::Ask;
        use crate::ui::report::{Quoted, ReportTarget};
        use crate::ui::{MenuLine, Picked};

        let Some(social) = social.get_value() else {
            return;
        };
        if social_done.get_value() {
            return;
        }
        social_done.set_value(true);
        let Some(map) = lambdaria_shared::map::maps().get(lambdaria_shared::map::PLAZA) else {
            return;
        };
        let players = social.players(at, map);
        let step = move || {
            let players = players.clone();
            // The menu belongs to a line: the chat opens for it, on a phone too.
            if social.closed || social.open || social.menu.is_some() {
                chat_log.update(|log| log.set_open(!social.closed));
            }
            for p in &players {
                on_room(ServerMsg::Joined {
                    player: p.clone(),
                    quiet: false,
                });
            }
            for msg in Social::said(&players, you, lang.get_untracked(), unix_now()) {
                on_room(msg);
            }
            let find = move |name: &Option<String>| {
                name.as_ref()
                    .and_then(|n| players.iter().find(|p| &p.name == n))
                    .cloned()
            };
            let guest_now = gate.with_untracked(Gate::is_guest);
            let mut ids = Vec::new();
            for (who, ask) in [(&social.muted, Ask::Mute), (&social.blocked, Ask::Block)] {
                if let Some(p) = find(who) {
                    safety.update(|s| {
                        s.ask(p.id, &p.name, ask, guest_now);
                    });
                    ids.push(p.id);
                }
            }
            ids.sort();
            on_room(ServerMsg::Hidden { ids });
            toast.set(None);
            let open = move || {
                if let Some(p) = find(&social.card)
                    && let Some(anchor) = scene_slot.with_value(|s| s.as_ref()?.anchor_of(p.id))
                {
                    pop.set(Some(Pop::Card(Picked {
                        id: p.id,
                        name: p.name.clone(),
                        look: p.look,
                        anchor,
                    })));
                }
                let line_of = |p: &lambdaria_shared::protocol::PlayerView| {
                    chat_log.with_untracked(|log| {
                        log.lines().find_map(|l| match &l.kind {
                            crate::chat_log::LineKind::Said { msg, text, at, .. }
                                if l.from == p.id =>
                            {
                                Some((
                                    l.key,
                                    Quoted {
                                        msg: *msg,
                                        text: text.clone(),
                                        at: *at,
                                    },
                                ))
                            }
                            _ => None,
                        })
                    })
                };
                if let Some(p) = find(&social.menu)
                    && let Some((key, quote)) = line_of(&p)
                {
                    let selector = format!(".chat-list li[data-from='{}']", p.id.0);
                    let anchor = document()
                        .query_selector(&selector)
                        .ok()
                        .flatten()
                        .map(|li| {
                            let r = li.get_bounding_client_rect();
                            crate::ui::Anchor {
                                x: r.left(),
                                y: r.top(),
                                w: r.width(),
                                h: r.height(),
                            }
                        })
                        .unwrap_or_default();
                    pop.set(Some(Pop::Menu(MenuLine {
                        key,
                        id: p.id,
                        name: p.name.clone(),
                        quote,
                        anchor,
                    })));
                }
                let who = match social.report.as_deref() {
                    Some("message") => find(&Some("Duda".to_string())),
                    Some("player") => find(&Some("Gabi".to_string())),
                    _ => None,
                };
                if let Some(p) = who {
                    let msg = (social.report.as_deref() == Some("message"))
                        .then(|| line_of(&p).map(|(_, q)| q))
                        .flatten();
                    report.set(Some(ReportForm::new(ReportTarget {
                        id: p.id,
                        name: p.name.clone(),
                        msg,
                        repo: None,
                    })));
                }
                let gabi = || {
                    let name = if social.long_name {
                        crate::debug::LONG_NAME
                    } else {
                        "Gabi"
                    };
                    name.to_string()
                };
                let shown = match social.toast.as_deref() {
                    Some("muted") => Some(Toast::Muted(gabi())),
                    Some("visit") => Some(Toast::MutedVisit(gabi())),
                    Some("unmuted") => Some(Toast::Unmuted(gabi())),
                    Some("blocked") => Some(Toast::Blocked(gabi())),
                    Some("unblocked") => Some(Toast::Unblocked(gabi())),
                    Some("reported") => Some(Toast::Reported),
                    Some("failed") => Some(Toast::ReportFailed),
                    _ => None,
                };
                if let Some(shown) = shown {
                    show(toast, shown);
                }
                // `account` (M2 Task 18): the account menu, filled in here
                // instead of by the server; a guest gets a made-up name.
                if social.account {
                    if account.with_untracked(Option::is_none) {
                        account.set(Some(Account {
                            name: crate::debug::ACCOUNT_NAME.to_string(),
                            login: crate::debug::ACCOUNT_LOGIN.to_string(),
                        }));
                    }
                    menu_state.reset();
                    menu_state
                        .rows
                        .set(crate::ui::account_menu::Rows::Loaded(social.hidden_rows()));
                    if let Some(understood) = social.delete {
                        menu_state.step.set(DeleteStep::Confirming { understood });
                    }
                    menu_open.set(true);
                }
            };
            set_timeout(open, std::time::Duration::from_millis(700));
        };
        set_timeout(step, std::time::Duration::from_millis(400));
    };
    // One message from the server, taken now (after a crossing, the ones
    // it held, in order).
    let receive = move |msg: ServerMsg| {
        #[cfg(debug_assertions)]
        let welcome = match &msg {
            ServerMsg::Welcome {
                you, players, room, ..
            } => players
                .iter()
                .find(|p| p.id == *you)
                .map(|p| (p.pos, room.key, *you)),
            _ => None,
        };
        on_room(msg);
        #[cfg(debug_assertions)]
        if let Some((at, RoomKind::Plaza, you)) = welcome {
            social_demo(at, you);
            // `?chapterDone=` and `?masterDone=` (debug.rs): as if the
            // server had just recorded that chapter.
            let query = window().location().search().unwrap_or_default();
            // `?notices=` (debug.rs): the progress notices, once.
            if welcomes.get_value() == 1 {
                for notice in crate::debug::sample_notices(&query, lang.get_untracked()) {
                    notices.update(|n| n.push(notice));
                }
            }
            // `?build=<state>` (debug.rs): a made-up account and
            // build-mode screen, and the panel in that state.
            let now = (web_sys::js_sys::Date::now() / 1000.0) as i64;
            if let Some((screen, shop, start)) =
                crate::debug::build_demo(&query, now, lang.get_untracked())
            {
                if account.with_untracked(Option::is_none) {
                    account.set(Some(Account {
                        name: crate::debug::ACCOUNT_NAME.to_string(),
                        login: crate::debug::ACCOUNT_LOGIN.to_string(),
                    }));
                }
                if let Some(mine) = crate::debug::build_demo_track(&query) {
                    track.set(Some(mine));
                } else if track.get_untracked().is_none() {
                    track.set(Some(ContentTrack::Rust));
                }
                build.set(Some(screen));
                if let Some(shop) = shop {
                    ws.demo(shop);
                }
                if let Some(start) = start {
                    lessons.set(Some(Lessons::Build(Box::new(start))));
                }
            }
            if let Some(done) = crate::debug::chapter_done(&query) {
                study.update(|s| {
                    s.apply(&done);
                });
            }
            // `?ide=fixture` (debug.rs): the synthetic lesson, straight
            // in the IDE.
            if let Some((fixture, chapter)) =
                crate::debug::ide_fixture(&query, lang.get_untracked())
            {
                lesson.set(Load::Ready(Rc::new(fixture)));
                lessons.set(Some(Lessons::Ide(chapter)));
            }
        }
    };
    // Into the game in `chosen`: connect, handing every room message to
    // the scene and the connection back to the scene for your moves. The
    // server puts the player in a plaza of that language; a signed-in
    // player joins as the account (the WebSocket carries the cookie).
    let play = move |chosen: Lang| {
        if playing.get_value() {
            return;
        }
        playing.set_value(true);
        lang.set(chosen);
        screen.set(Screen::Plaza);
        // The chat starts open on a wide screen, collapsed on a phone.
        let wide = window()
            .inner_width()
            .ok()
            .and_then(|w| w.as_f64())
            .is_some_and(|w| w >= WIDE_PX);
        chat_log.update(|log| log.set_open(wide));
        let scene = scene_slot.get_value();
        let link = net::connect(chosen, set_status, move |msg| {
            // At sea, the next place's messages wait for the boat to land
            // (`Crossing::offer`); otherwise this is just `msg`.
            let now = scene_slot.with_value(|scene| match scene {
                Some(scene) => scene.through_crossing(msg),
                None => vec![msg],
            });
            for msg in now {
                receive(msg);
            }
        });
        link_slot.set_value(Some(link.clone()));
        // The scene sends your clicks and key steps on this link.
        if let Some(scene) = &scene {
            scene.set_link(link);
        }
    };
    // Into the game as the account `me`, in its language.
    let play_as = move |me: &Me| {
        // Book ch. 6 (`Option::unwrap_or_else`): the display name, or the
        // GitHub login if the profile somehow has none.
        account.set(Some(Account {
            name: me.name.clone().unwrap_or_else(|| me.login.clone()),
            login: me.login.clone(),
        }));
        // The account's track (an `account::Track`) as a content track, for
        // the catalog's "Your track" tab.
        track.set(me.track().and_then(|mine| ContentTrack::from_id(mine.id())));
        let chosen = me.lang().unwrap_or_else(|| lang.get_untracked());
        // A guest who just signed in: the receipts of this browser become
        // the account's progress first, so the `Progress` after `Welcome`
        // already has them. Whatever the answer, the game starts. The
        // language is set first so the "moved" notice speaks the account's.
        lang.set(chosen);
        claim(false, Box::new(move || play(chosen)));
        // The project screen's state, for the HUD's Project button. A
        // debug build's `?build=` view brings its own (`debug.rs`).
        #[cfg(debug_assertions)]
        if crate::debug::has_build_demo(&window().location().search().unwrap_or_default()) {
            return;
        }
        // The tracks that may have exercises, for the same button: the ones
        // a browser can run (only Python today) and the account's own.
        ws.fetch(ContentTrack::Python, chosen);
        if let Some(mine) = track.get_untracked() {
            ws.fetch(mine, chosen);
        }
        load_build();
    };

    // A master's lesson, fetched when its dialogue opens (spec 12.4) and
    // kept for the visit.
    let load_lesson = move |id: MasterId| {
        let in_lang = lang.get_untracked();
        if let Some(cached) = cache.with_value(|c| c.lesson(in_lang, &id)) {
            lesson.set(Load::Ready(cached));
            return;
        }
        lesson.set(Load::Loading);
        spawn_local(async move {
            let answer = content::fetch_lesson(&api::api_base(SERVER_URL), &id, in_lang).await;
            let loaded = match answer {
                Ok(fetched) => {
                    let mut kept = None;
                    cache.update_value(|c| kept = Some(c.put_lesson(in_lang, fetched)));
                    kept.map_or(Load::Failed, Load::Ready)
                }
                Err(_) => Load::Failed,
            };
            // Only if that master's dialogue is still the one open.
            let still = lessons.with_untracked(|open| match open {
                Some(Lessons::Dialogue(head, _)) | Some(Lessons::Review(head)) => head.id == id,
                _ => false,
            });
            if still {
                lesson.set(loaded);
            }
        });
    };
    // A master's dialogue opens, from the catalog or from the map (M4
    // Task 13: a walk to the master ended, or Enter in front of it).
    let open_master = Callback::new(move |id: MasterId| {
        let head = outline.with_untracked(|o| match o {
            Load::Ready(o) => find_master(o, &id).cloned(),
            _ => None,
        });
        let Some(head) = head else {
            return;
        };
        let mut finished = None;
        study.update(|s| finished = s.take_finished(&id));
        lessons.set(Some(Lessons::Dialogue(Box::new(head), finished)));
        load_lesson(id);
    });
    // From the map, only while no lesson window is open: a window over the
    // game is not replaced by a walk that ended behind it.
    let master_from_map = Callback::new(move |id: MasterId| {
        if lessons.with_untracked(Option::is_none) && !replaced.get_untracked() {
            pop.set(None);
            open_master.run(id);
        }
    });

    // The arena's floor mark (M4 Task 14): the fight against the boss on
    // the dais, unless a lesson window is open. The battle starts further
    // down (`start_battle`), once this signal says which boss.
    let mark_fight = RwSignal::new(None::<BossId>);
    let fight_from_mark = Callback::new(move |boss: BossId| {
        if lessons.with_untracked(Option::is_none) && !replaced.get_untracked() {
            pop.set(None);
            mark_fight.set(Some(boss));
        }
    });

    // The boat (M4 Task 10): its panel opens over the game, unless a
    // lesson window is open; the outline is fetched if it is not here yet.
    let open_dock = Callback::new(move |()| {
        if lessons.with_untracked(Option::is_some) || replaced.get_untracked() {
            return;
        }
        pop.set(None);
        sail_refusal.set(None);
        if !matches!(outline.get_untracked(), Load::Ready(_)) {
            load_outline();
        }
        dock_open.set(true);
    });
    // A lesson window opened (the L key, say) closes the dock panel.
    Effect::new(move |_| {
        if lessons.with(Option::is_some) {
            dock_open.set(false);
        }
    });

    let canvas = NodeRef::<Canvas>::new();
    let minimap = NodeRef::<Canvas>::new();
    // Runs once the `<canvas>` exists in the page: start the scene (the
    // plaza behind the entry screen), then ask the server who we are.
    Effect::new(move |_| {
        if let (Some(canvas), Some(minimap)) = (canvas.get(), minimap.get()) {
            let to_hud = SceneHud {
                set_room,
                set_hud,
                set_night,
                lang: lang.get_untracked(),
                on_pick: Callback::new(move |picked: Option<crate::ui::Picked>| {
                    // Book ch. 6 (`Option::map`): a player becomes a card,
                    // nothing closes it.
                    pop.set(picked.map(Pop::Card));
                }),
                on_dock: open_dock,
                // Book ch. 13 (closures): the held messages go through the
                // same path as any other, now that the boat has landed.
                on_landed: Callback::new(move |held: Vec<ServerMsg>| {
                    for msg in held {
                        receive(msg);
                    }
                }),
                on_master: master_from_map,
                on_mark: fight_from_mark,
            };
            let scene = scene::start(canvas, minimap, to_hud);
            // The phone's buttons are there from the start, before any
            // sheet opens.
            // Book ch. 6 (`if let`): only a scene that started.
            if let Some(scene) = &scene {
                scene.set_bottom_inset(bottom_inset(layout.get_untracked(), wide_now()));
            }
            scene_slot.set_value(scene);
            // `?map=<id>` and `?artSheet` in a debug build need no server:
            // no entry screen and no connection (`debug.rs`).
            #[cfg(debug_assertions)]
            if crate::debug::needs_no_server(&window().location().search().unwrap_or_default()) {
                screen.set(Screen::Plaza);
                // An island's map (`?map=island_jvm`) shows its masters:
                // the outline still comes from the server's content API.
                if let Some(island) =
                    crate::debug::forced_island(&window().location().search().unwrap_or_default())
                {
                    let forced =
                        crate::scene::parse_map(&window().location().search().unwrap_or_default());
                    if forced == Some(lambdaria_shared::map::ISLAND_JVM)
                        || forced == Some(lambdaria_shared::map::ISLAND_GENERIC)
                    {
                        here.set(Some(island.clone()));
                    }
                    arena_island.set(Some(island));
                    load_outline();
                }
                return;
            }
            // Book ch. 17 (async): the request runs in the background; the
            // plaza keeps drawing while it waits.
            spawn_local(async move {
                let answer = api::get_me(&api::api_base(SERVER_URL)).await;
                if let Ok(MeAnswer::SignedOut {
                    login_available: false,
                }) = answer
                {
                    login_available.set(false);
                }
                match screen_for(&answer) {
                    Screen::Plaza => {
                        if let Ok(MeAnswer::SignedIn(me)) = &answer {
                            play_as(me);
                        }
                    }
                    Screen::FirstLogin(me) => {
                        // The language picked on the entry screen came
                        // through the login.
                        if let Some(chosen) = me.lang() {
                            lang.set(chosen);
                        }
                        screen.set(Screen::FirstLogin(me));
                    }
                    other => screen.set(other),
                }
            });
        }
    });

    // The island's masters stand on its map (M4 Task 13): in content
    // order, with their markers from the progress and the reviews due, and
    // again whenever one of those, the island or the language changes.
    Effect::new(move |_| {
        let island = here.get();
        let guest = account.with(Option::is_none);
        let list = match (&island, &*outline.read()) {
            (Some(island), Load::Ready(o)) => study.with(|s| {
                crate::masters::island_masters(o, island, s.progress(), s.reviews_due(), guest)
            }),
            _ => Vec::new(),
        };
        scene_slot.with_value(|scene| {
            if let Some(scene) = scene {
                scene.set_masters(island.clone(), list);
            }
        });
    });
    // `?talk=<k>` (debug builds, `debug.rs`): master k's dialogue opens
    // once the island's outline is here, as after a walk to the master.
    #[cfg(debug_assertions)]
    {
        let talked = StoredValue::new(false);
        Effect::new(move |_| {
            let Some(k) = crate::debug::talk_to(&window().location().search().unwrap_or_default())
            else {
                return;
            };
            let id = match (here.get(), &*outline.read()) {
                (Some(island), Load::Ready(o)) => {
                    crate::masters::island_masters(o, &island, &Progress::default(), &[], false)
                        .get(k.saturating_sub(1))
                        .map(|m| m.id.clone())
                }
                _ => None,
            };
            if let Some(id) = id
                && !talked.get_value()
            {
                talked.set_value(true);
                open_master.run(id);
            }
        });
    }
    // While a master's dialogue is open, your own name is not drawn: it
    // would sit on the master you talk to (the M4 reference).
    Effect::new(move |_| {
        let talking = lessons.with(|l| matches!(l, Some(Lessons::Dialogue(..))));
        scene_slot.with_value(|scene| {
            if let Some(scene) = scene {
                scene.set_talking(talking);
            }
        });
    });
    // Whether Enter talks to a master rather than opening the chat.
    let master_near = Callback::new(move |()| {
        scene_slot.with_value(|scene| scene.as_ref().is_some_and(|s| s.master_near()))
    });

    let send_chat = Callback::new(move |msg: ClientMsg| {
        link_slot.with_value(|link| link.as_ref().is_some_and(|link| link.send(&msg)))
    });
    // Your own typing dots, drawn by the scene at once.
    let on_typing = Callback::new(move |on: bool| {
        scene_slot.with_value(|scene| {
            if let Some(scene) = scene {
                scene.set_you_typing(on);
            }
        });
    });
    // Card and menu actions: mute, unmute, block and unblock go to the
    // server at once; report opens its dialog first.
    let guest = Memo::new(move |_| gate.with(Gate::is_guest));
    let act = move |action: Action| {
        let Some(open) = pop.get_untracked() else {
            return;
        };
        pop.set(None);
        let (id, name, quote) = match open {
            Pop::Card(picked) => (picked.id, picked.name, None),
            Pop::Menu(line) => (line.id, line.name, Some(line.quote)),
        };
        // The repository link the card showed, so the report covers it.
        let repo = card_build.with_untracked(|c| reported_repo(card_profile(c, id)));
        match action.ask() {
            Some(ask) => {
                let is_guest = guest.get_untracked();
                let mut msg = None;
                safety.update(|s| msg = Some(s.ask(id, &name, ask, is_guest)));
                if let Some(msg) = msg {
                    send_chat.run(msg);
                }
            }
            None => report.set(Some(ReportForm::new(ReportTarget {
                id,
                name,
                msg: quote,
                repo,
            }))),
        }
    };
    let on_action = Callback::new(act);
    let on_sign_in = Callback::new(move |()| go_sign_in(lang.get_untracked()));
    // The dock panel's buttons. "Set sail" only asks: the server moves you
    // with a `Welcome`, or answers `SailRefused`.
    let dock_state = DockState {
        outline,
        study,
        visited,
        refusal: sail_refusal,
        waiting: sail_waiting,
    };
    let dock_actions = DockActions {
        close: Callback::new(move |()| {
            dock_open.set(false);
            sail_waiting.set(false);
        }),
        // The boat leaves at once (M4 Task 12): the panel closes and the
        // crossing starts; the server's `Welcome` waits for it to end, and
        // a `SailRefused` ends it and opens the panel again with the reason.
        sail: Callback::new(move |to: Place| {
            sail_refusal.set(None);
            if !send_study.run(ClientMsg::Sail { to: to.clone() }) {
                return;
            }
            sail_waiting.set(true);
            let from = here.get_untracked().map_or(Place::Plaza, Place::Island);
            voyage.set(Some((from.clone(), to.clone())));
            dock_open.set(false);
            // Book ch. 17 (async): the outline (the places' names for the
            // bands) is fetched in the background if it is not here yet;
            // the sea keeps moving frame by frame meanwhile, and the bands
            // pick the names up when it comes.
            if !matches!(outline.get_untracked(), Load::Ready(_)) {
                load_outline();
            }
            scene_slot.with_value(|scene| {
                if let Some(scene) = scene {
                    scene.set_sail(from, to);
                }
            });
        }),
        sign_in: on_sign_in,
        retry: Callback::new(move |()| load_outline()),
    };
    // The report goes out; its answer (or the lack of one in 10 s) gives
    // the notice.
    let on_report = Callback::new(move |form: ReportForm| {
        report.set(None);
        let mut msg = None;
        safety.update(|s| msg = Some(s.report(&form, page_now_ms())));
        if let Some(msg) = msg {
            send_chat.run(msg);
        }
        set_timeout(
            move || {
                let mut failed = None;
                safety.update(|s| failed = s.check_report(page_now_ms()));
                notify(failed.into_iter().collect());
            },
            std::time::Duration::from_millis(REPORT_TIMEOUT_MS as u64 + 50),
        );
    });
    // Leaving the account (sign out, delete, or a session found ended):
    // a fresh page on the entry screen, with the notice, in this language.
    let on_leave = Callback::new(move |notice: Notice| {
        let location = window().location();
        let query = leave_query(
            &location.search().unwrap_or_default(),
            notice,
            lang.get_untracked(),
        );
        let path = location.pathname().unwrap_or_default();
        let _ = location.set_href(&format!("{path}{query}"));
    });
    let open_menu = Callback::new(move |()| {
        pop.set(None);
        menu_state.reset();
        menu_open.set(true);
        load_rows(menu_state, on_leave);
    });
    let close_menu = Callback::new(move |()| menu_open.set(false));
    let on_undone = Callback::new(move |done: Toast| show(toast, done));

    let open_catalog = move || {
        pop.set(None);
        menu_open.set(false);
        lessons.set(Some(Lessons::Catalog));
        load_outline();
    };
    // The backpack (M3 Task 18) on `tab`: it needs the outline (masters
    // and islands) and the technique names.
    let open_backpack = move |tab: Tab| {
        pop.set(None);
        menu_open.set(false);
        lessons.set(Some(Lessons::Backpack(tab)));
        if !matches!(outline.get_untracked(), Load::Ready(_)) {
            load_outline();
        }
        load_techniques();
    };
    // Build mode's panel (M4.5 Task 10), on the Project tab.
    let open_build = move |start: BuildStart| {
        pop.set(None);
        menu_open.set(false);
        lessons.set(Some(Lessons::Build(Box::new(start))));
        load_build();
    };
    // Starts the spaced review of `head` on the server, in the IDE frame;
    // its lesson loads for the chapters of the failed ending.
    let start_review = move |head: MasterOutline| {
        let id = head.id.clone();
        let (mut play, msg) = ChapterPlay::review(id.clone());
        if !send_study.run(msg) {
            play.on_disconnect();
        }
        chapter_play.set(Some(play));
        lessons.set(Some(Lessons::Review(Box::new(head))));
        load_lesson(id);
    };
    // The scene draws the masters' portraits: it holds the characters.
    let draw_portrait: DrawPortrait = Rc::new(move |canvas, look, size, zoom| {
        scene_slot.with_value(|scene| {
            if let Some(scene) = scene {
                scene.draw_portrait(canvas, look, size, zoom);
            }
        });
    });
    let drawer: Drawer = StoredValue::new_local(draw_portrait);
    // Leaves the fight on the server, if one is on or asked for.
    let leave_fight = move || {
        battle_play.with_untracked(|p| {
            if let Some(p) = p.as_ref().filter(|p| p.in_fight()) {
                send_study.run(ClientMsg::LeaveBoss);
                if *p.screen() == BattleScreen::Waiting {
                    left_waiting.set_value(Some(p.boss().clone()));
                }
            }
        });
    };
    let close_lessons = Callback::new(move |()| {
        // Closing the IDE drops the chapter on the server too.
        if let Some(msg) = chapter_play.with_untracked(|p| p.as_ref().and_then(ChapterPlay::leave))
        {
            send_study.run(msg);
        }
        chapter_play.set(None);
        // Closing the battle leaves the fight on the server.
        leave_fight();
        battle_play.set(None);
        lessons.set(None);
    });
    // Starts the fight against `boss` on the server, on its screen. A boss
    // still locked is refused, and the screen lists what is missing.
    // `started` is the server's `BossStarted` when it began the fight
    // without this screen asking: nothing is sent then.
    let start_battle = move |boss: BossId, from: BattleFrom, started: Option<ServerMsg>| {
        let info = outline.with_untracked(|o| match o {
            Load::Ready(o) => BattleInfo::find(o, &boss),
            _ => None,
        });
        let Some(info) = info else {
            return;
        };
        let night = scene_slot.with_value(|scene| {
            scene
                .as_ref()
                .is_some_and(|scene| scene.is_night(page_now_ms()))
        });
        let (mut play, msg) = match &started {
            Some(_) => (BattlePlay::following(boss), None),
            None => {
                let (play, msg) = BattlePlay::start(boss);
                (play, Some(msg))
            }
        };
        if msg.is_some_and(|msg| !send_study.run(msg)) {
            play.on_disconnect();
        }
        if let Some(started) = &started {
            play.on_server(started);
        }
        left_waiting.set_value(None);
        battle_play.set(Some(play));
        battle_from.set_value(from);
        lessons.set(Some(Lessons::Battle(Box::new(info), night)));
        load_techniques();
    };
    // A fight the server started that no screen waited for: its screen
    // opens on it, and "Back" goes to the catalog.
    Effect::new(move |_| {
        if let Some(started) = server_fight.get() {
            server_fight.set(None);
            if let ServerMsg::BossStarted { boss, .. } = &started {
                start_battle(boss.clone(), BattleFrom::Catalog, Some(started.clone()));
            }
        }
    });
    // A fight asked for on the arena's mark: its battle, whose "Back"
    // returns to the arena.
    Effect::new(move |_| {
        if let Some(boss) = mark_fight.get() {
            mark_fight.set(None);
            start_battle(boss, BattleFrom::Mark, None);
        }
    });
    // Book ch. 13 (closures as handlers): each callback is a closure the
    // catalog or the dialogue calls; it captures only `Copy` handles.
    let catalog_actions = CatalogActions {
        open_master,
        fight: Callback::new(move |boss| start_battle(boss, BattleFrom::Catalog, None)),
        retry: Callback::new(move |()| load_outline()),
        sign_in: on_sign_in,
        close: close_lessons,
        draw: drawer,
        art: boss_art,
    };
    let to_catalog = Callback::new(move |()| {
        leave_fight();
        battle_play.set(None);
        open_catalog();
    });
    let battle_actions = BattleActions {
        close: close_lessons,
        sign_in: on_sign_in,
        // "Back" goes where the battle came from (M4 Task 14): a fight
        // started on the arena's mark closes back to the arena.
        // Book ch. 6 (match): one arm per place to go back to.
        back: Callback::new(move |()| match battle_from.get_value().back() {
            Back::Arena => close_lessons.run(()),
            Back::Catalog => to_catalog.run(()),
        }),
        lessons: to_catalog,
        draw: drawer,
        art: boss_art,
    };
    // Opens chapter `index` of the lesson loaded, in the IDE.
    let open_chapter = Callback::new(move |index: u8| {
        if let Load::Ready(open) = lesson.get_untracked() {
            start_chapter(open.master.clone(), index);
            lessons.set(Some(Lessons::Ide(index)));
        }
    });
    let dialogue_actions = DialogueActions {
        // The lesson is here: the dialogue lists chapters only once it is.
        open_chapter,
        start_review: Callback::new(move |()| {
            if let Some(Lessons::Dialogue(head, _)) = lessons.get_untracked() {
                start_review(*head);
            }
        }),
        retry: Callback::new(move |()| {
            if let Some(Lessons::Dialogue(head, _)) = lessons.get_untracked() {
                load_lesson(head.id);
            }
        }),
        close: close_lessons,
        draw: drawer,
    };
    let backpack_actions = BackpackActions {
        close: close_lessons,
        open_lessons: Callback::new(move |()| open_catalog()),
        sign_in: on_sign_in,
        review: Callback::new(move |id: MasterId| {
            let head = outline.with_untracked(|o| match o {
                Load::Ready(o) => find_master(o, &id).cloned(),
                _ => None,
            });
            if let Some(head) = head {
                start_review(head);
            }
        }),
        retry: Callback::new(move |()| {
            load_outline();
            techniques.set(Load::Loading);
            load_techniques();
        }),
        draw: drawer,
    };
    // A notice's button.
    let on_notice = Callback::new(move |action: NoticeAction| match action {
        NoticeAction::OpenBackpack => open_backpack(Tab::Techniques),
        NoticeAction::OpenLessons => open_catalog(),
        NoticeAction::SignIn => go_sign_in(lang.get_untracked()),
        // The extra chapter of the lesson just played (still loaded).
        NoticeAction::TakeExtra(master, chapter) => {
            let here = lesson.with_untracked(|l| matches!(l, Load::Ready(l) if l.master == master));
            if here {
                chapter_play.set(None);
                open_chapter.run(chapter);
            }
        }
    });
    // The links change the fragment; the page follows it, and so does the
    // browser's own back button.
    let on_hash = window_event_listener(leptos::ev::hashchange, move |_| {
        let doc = Doc::from_hash(&window().location().hash().unwrap_or_default());
        opened_here.set_value(doc.is_some());
        legal.set(doc);
    });
    on_cleanup(move || on_hash.remove());
    let close_legal = move || {
        if opened_here.get_value() {
            // Back to the entry before the link: the hash goes, and the
            // listener above closes the page.
            let _ = window().history().and_then(|h| h.back());
        } else {
            // Opened from an address with the fragment: drop it in place.
            if let Ok(history) = window().history() {
                let _ =
                    history.replace_state_with_url(&JsValue::NULL, "", Some(&url_without_hash()));
            }
            legal.set(None);
        }
    };
    // Esc closes the legal page first; otherwise the card, the menu, the
    // dialog and the account menu (or its question).
    let on_esc = window_event_listener(leptos::ev::keydown, move |e| {
        if e.key() != "Escape" {
            // L opens the catalog while playing with nothing else open.
            let free = screen.get_untracked() == Screen::Plaza
                && legal.with_untracked(Option::is_none)
                && lessons.with_untracked(Option::is_none)
                && report.with_untracked(Option::is_none)
                && !menu_open.get_untracked();
            if free {
                match window_key(&e) {
                    KeyIntent::OpenLessons => open_catalog(),
                    KeyIntent::OpenBackpack => open_backpack(Tab::Techniques),
                    KeyIntent::OpenProject if build_entry.get_untracked() => {
                        open_build(BuildStart::default())
                    }
                    _ => {}
                }
            }
            return;
        }
        if legal.with_untracked(Option::is_some) {
            close_legal();
            return;
        }
        // An open exercise or download card closes before its panel.
        if ws.step_back() {
            return;
        }
        if lessons.with_untracked(Option::is_some) {
            close_lessons.run(());
            return;
        }
        pop.set(None);
        report.set(None);
        match menu_state.step.get_untracked() {
            DeleteStep::Idle => menu_open.set(false),
            DeleteStep::Confirming { .. } => menu_state.step.update(|s| *s = s.cancel()),
            DeleteStep::Deleting => {}
        }
    });
    on_cleanup(move || on_esc.remove());
    let on_menu = Callback::new(move |line: crate::ui::MenuLine| pop.set(Some(Pop::Menu(line))));
    let selected = Signal::derive(move || {
        pop.with(|p| match p {
            Some(Pop::Menu(line)) => Some(line.key),
            _ => None,
        })
    });
    let is_wide = || {
        window()
            .inner_width()
            .ok()
            .and_then(|w| w.as_f64())
            .is_some_and(|w| w >= WIDE_PX)
    };
    // The minimap's title (M4 Task 16): the place you are in, named in
    // your language; it follows the room, the island and the outline.
    // The player card names the same place.
    let minimap_place = Signal::derive(move || {
        let l = lang.get();
        let island = arena_island.get();
        let kind = minimap_room(room.get(), here.with(Option::is_some), island.is_some());
        let name = island.and_then(|island| {
            outline.with(|o| match o {
                Load::Ready(o) => {
                    crate::ui::backpack::island_of(o, &island).map(|(i, _)| i.name.clone())
                }
                _ => None,
            })
        });
        place_label(l, kind, name.as_deref())
    });
    // Book ch. 6 (match): the card or the menu, each with the actions it
    // offers as you see that player now (`Signal::derive` follows the
    // server's `Hidden` and the chat access).
    let pop_view = move || {
        let open = pop.get()?;
        let wide = is_wide();
        let view = match open {
            Pop::Card(picked) => {
                let id = picked.id;
                // The scene draws the portrait: it holds the characters.
                let portrait: DrawPortrait = Rc::new(move |canvas, look, size, zoom| {
                    scene_slot.with_value(|scene| {
                        if let Some(scene) = scene {
                            scene.draw_portrait(canvas, look, size, zoom);
                        }
                    });
                });
                let model = Signal::derive(move || {
                    card_model(guest.get(), safety.with(|s| s.standing(id)))
                });
                let profile =
                    Signal::derive(move || card_build.with(|c| card_profile(c, id).cloned()));
                view! {
                    <PlayerCard lang=lang picked=picked place=minimap_place model=model wide=wide
                        portrait=portrait on_action=on_action on_sign_in=on_sign_in
                        on_close=Callback::new(move |()| pop.set(None)) profile=profile />
                }
                .into_any()
            }
            Pop::Menu(line) => {
                let id = line.id;
                let model = Signal::derive(move || {
                    menu_model(guest.get(), safety.with(|s| s.standing(id)))
                });
                view! {
                    <MessageMenu lang=lang line=line model=model wide=wide on_action=on_action
                        on_sign_in=on_sign_in />
                }
                .into_any()
            }
        };
        Some(view)
    };
    let report_view = move || {
        // Rebuilt only when the dialog opens or closes, not on each key.
        let open = report.with(Option::is_some);
        open.then(|| {
            view! {
                <ReportDialog lang=lang form=report wide=is_wide() now=unix_now()
                    on_send=on_report />
            }
        })
    };
    // The HUD button of an account, while playing.
    let account_view = move || {
        let name = account.with(|a| a.as_ref().map(|a| a.name.clone()))?;
        let open = Signal::derive(move || menu_open.get());
        (screen.get() == Screen::Plaza).then(|| {
            view! { <AccountButton lang=lang name=name open=open on_open=open_menu /> }
        })
    };
    let menu_view = move || {
        // Rebuilt only when the menu opens or closes.
        menu_open.get().then(|| {
            let account = account.get_untracked().unwrap_or(Account {
                name: String::new(),
                login: String::new(),
            });
            view! {
                <AccountMenu lang=lang account=account state=menu_state wide=is_wide()
                    on_close=close_menu on_leave=on_leave on_toast=on_undone
                    profile=Signal::from(own_build) />
            }
        })
    };
    // The Lessons button, right of the account button (a guest has none:
    // the button takes its place).
    // The Backpack button sits right of it (M3 Task 18), with the badge of
    // the reviews due (accounts only).
    let badge = Memo::new(move |_| {
        let guest = account.with(Option::is_none);
        study.with(|s| review_badge(s.reviews_due().len(), guest))
    });
    let lessons_button = move || {
        (screen.get() == Screen::Plaza && !replaced.get()).then(|| {
            let backpack_open = move || matches!(lessons.get(), Some(Lessons::Backpack(_)));
            let backpack_label = move || {
                let due = study.with(|s| s.reviews_due().len());
                if badge.with(Option::is_some) {
                    t_with(lang.get(), "hud-backpack-reviews", &[("count", due as i64)])
                } else {
                    t(lang.get(), "hud-backpack")
                }
            };
            view! {
                <div class="lsn-row" class:solo=move || account.with(Option::is_none)>
                    <button class="gb lsn" type="button" aria-haspopup="dialog"
                        aria-expanded=move || {
                            matches!(
                                lessons.get(),
                                Some(l) if !matches!(l, Lessons::Backpack(_) | Lessons::Build(_))
                            )
                            .to_string()
                        }
                        aria-label=move || t(lang.get(), "hud-lessons") aria-keyshortcuts="L"
                        on:click=move |_| open_catalog()>
                        <Icon paths=BOOK_ICON />
                        <span class="lbl">{move || t(lang.get(), "hud-lessons")}</span>
                        <kbd aria-hidden="true">"L"</kbd>
                    </button>
                    <button class="gb bpk" type="button" aria-haspopup="dialog"
                        aria-expanded=move || backpack_open().to_string()
                        aria-label=backpack_label aria-keyshortcuts="B"
                        on:click=move |_| open_backpack(Tab::Techniques)>
                        <span class="bi" inner_html=pixel::bag(2)></span>
                        <span class="lbl">{move || t(lang.get(), "hud-backpack")}</span>
                        <kbd aria-hidden="true">"B"</kbd>
                        {move || badge.get().map(|n| view! { <b class="bdg" aria-hidden="true">{n}</b> })}
                    </button>
                    // The Project button (M4.5 Task 10): accounts only, and
                    // only when a track has a project or workshop exercises.
                    {move || build_entry.get().then(|| view! {
                        <button class="gb prj" type="button" aria-haspopup="dialog"
                            aria-expanded=move || {
                                matches!(lessons.get(), Some(Lessons::Build(_))).to_string()
                            }
                            aria-label=move || t(lang.get(), "hud-build")
                            title=move || t(lang.get(), "hud-build-label")
                            aria-keyshortcuts="P"
                            on:click=move |_| open_build(BuildStart::default())>
                            <span class="bi" inner_html=pixel::hammer(2)></span>
                            <span class="lbl">{move || t(lang.get(), "hud-build")}</span>
                            <kbd aria-hidden="true">"P"</kbd>
                        </button>
                    })}
                </div>
            }
        })
    };
    let lessons_view = move || {
        // Rebuilt only when the catalog or a dialogue opens or closes.
        let open = lessons.get()?;
        let guest = account.with_untracked(Option::is_none);
        let mine = if guest { None } else { track.get_untracked() };
        Some(match open {
            Lessons::Catalog => view! {
                <Catalog lang=lang outline=outline study=study guest=guest mine=mine
                    actions=catalog_actions />
            }
            .into_any(),
            Lessons::Dialogue(master, finished) => view! {
                <Dialogue lang=lang master=*master lesson=lesson study=study finished=finished
                    mine=mine actions=dialogue_actions />
            }
            .into_any(),
            Lessons::Ide(chapter) => {
                let Load::Ready(lesson) = lesson.get_untracked() else {
                    return None;
                };
                // `?track=` (debug builds only, `debug.rs`): another track's
                // variants and notice.
                #[cfg(debug_assertions)]
                let mine = crate::debug::ide_track().or(mine);
                view! {
                    <Ide lang=lang.get_untracked() lesson=lesson chapter=chapter mine=mine
                        play=chapter_play send=send_study on_close=close_lessons />
                }
                .into_any()
            }
            Lessons::Backpack(tab) => view! {
                <Backpack lang=lang outline=outline techniques=techniques study=study guest=guest
                    tab=tab actions=backpack_actions />
            }
            .into_any(),
            Lessons::Review(head) => {
                // "Pick a chapter" after a failed review: the master's
                // dialogue is skipped, straight into the IDE.
                let on_chapter = Callback::new(move |index: u8| {
                    chapter_play.set(None);
                    open_chapter.run(index);
                });
                view! {
                    <Review lang=lang.get_untracked() title=head.title.clone() npc=head.npc.clone()
                        lesson=lesson mine=mine play=chapter_play send=send_study
                        on_close=close_lessons on_chapter=on_chapter />
                }
                .into_any()
            }
            Lessons::Build(start) => {
                let login = account
                    .with_untracked(|a| a.as_ref().map(|a| a.login.clone()).unwrap_or_default());
                view! {
                    <Build lang=lang.get_untracked() screen=build
                        workshop=workshop ws=ws mine=mine login=login start=*start
                        on_close=close_lessons />
                }
                .into_any()
            }
            Lessons::Battle(info, night) => {
                let Load::Ready(outline) = outline.get_untracked() else {
                    return None;
                };
                view! {
                    <Battle lang=lang.get_untracked() info=*info outline=outline
                        techniques=techniques play=battle_play send=send_study guest=guest
                        night=night actions=battle_actions />
                }
                .into_any()
            }
        })
    };
    // The dock panel, rebuilt only when it opens or closes; its title names
    // where you are ("Dock · Lambda Plaza").
    let dock_view = move || {
        dock_open.get().then(|| {
            let l = lang.get_untracked();
            let guest = account.with_untracked(Option::is_none);
            let mine = if guest { None } else { track.get_untracked() };
            let island = here.get_untracked().and_then(|island| {
                outline.with_untracked(|o| match o {
                    Load::Ready(o) => crate::ui::backpack::island_of(o, &island)
                        .map(|(i, _)| island_place(l, &i.name)),
                    _ => None,
                })
            });
            let place = island.unwrap_or_else(|| t(l, "minimap-plaza"));
            let title = t_args(l, "dock-title", &[("place", Arg::Text(&place))]);
            // Where you are and the hour, for the world map's boat and
            // windows.
            let night = scene_slot.with_value(|scene| {
                scene
                    .as_ref()
                    .is_some_and(|scene| scene.is_night(page_now_ms()))
            });
            let place = DockPlace {
                here: here.get_untracked(),
                night,
            };
            view! {
                <DockPanel lang=l title=title guest=guest mine=mine place=place state=dock_state
                    actions=dock_actions />
            }
        })
    };
    // The boat's hint, over the scene where the scene says (its arrow on
    // the boat's mast), while the player is near the boat. One element,
    // moved by its style as the camera moves.
    let hint_at = Memo::new(move |_| {
        let shown = screen.get() == Screen::Plaza
            && !dock_open.get()
            && !replaced.get()
            && lessons.with(Option::is_none);
        hud.get().boat_hint.filter(|_| shown)
    });
    // The plate is centred on the boat but kept inside the screen: about
    // 124 px is half its width plus a margin (`names::HINT_HALF_W`), so a
    // phone never cuts it. `--x` is the mast, where the arrow stays
    // (styles/dock.css); the scene lifts `y` over the name tags.
    let hint_style = move || {
        hint_at.get().map_or_else(String::new, |(x, y)| {
            format!("left:clamp(124px, {x}px, calc(100vw - 124px));top:{y}px;--x:{x}px")
        })
    };
    let hint_text = move || {
        let key = if is_wide() {
            "dock-hint-click"
        } else {
            "dock-hint-tap"
        };
        t(lang.get(), key)
    };
    // The boss arena (M4 Task 14): the door and the dais of the island you
    // are on, from the outline and your progress by the rules the server
    // applies (`world::may_enter`, `world::next_boss`). Only drawn here:
    // the server still judges the door and the fight.
    let arena_view = Memo::new(move |_| {
        let island = arena_island.get()?;
        let Load::Ready(o) = outline.get() else {
            return None;
        };
        let guest = account.with(Option::is_none);
        let forced = forced_arena_progress(&o, &island);
        let visitor = if guest && forced.is_none() {
            Visitor::Guest
        } else {
            Visitor::Account
        };
        let progress = forced.unwrap_or_else(|| study.with(|s| s.progress().clone()));
        Some(ArenaView {
            door: DoorState::of(&o, &progress, visitor, &island),
            dais: arena::dais(&o, &progress, &island),
            island,
        })
    });
    // The scene draws the boss on the dais and watches the mark.
    Effect::new(move |_| {
        let view = arena_view.get();
        scene_slot.with_value(|scene| {
            if let Some(scene) = scene {
                let island = view.as_ref().map(|v| v.island.clone());
                scene.set_dais(island, view.and_then(|v| v.dais));
            }
        });
    });
    let plates_shown = move || {
        screen.get() == Screen::Plaza
            && !dock_open.get()
            && !replaced.get()
            && lessons.with(Option::is_none)
    };
    // The plate over the arena door, while you are near it: "N masters
    // left" with a padlock, or "Enter the arena".
    let door_plate = Memo::new(move |_| {
        let (x, y) = hud.get().door_plate.filter(|_| plates_shown())?;
        let door = arena_view.with(|v| v.as_ref().map(|v| v.door.clone()))?;
        Some((x, y, door))
    });
    let door_plate_view = move || {
        let (x, y, door) = door_plate.get()?;
        let l = lang.get();
        let text = match outline.get() {
            Load::Ready(o) => door.label(l, Some(&o)),
            _ => door.label(l, None),
        };
        let open = door.is_open();
        let icon = if open {
            view! { <Icon paths=ENTER_ICON /> }.into_any()
        } else {
            view! { <span class="lk" inner_html=pixel::padlock() /> }.into_any()
        };
        let style = format!("left:clamp(124px, {x}px, calc(100vw - 124px));top:{y}px;--x:{x}px");
        Some(view! {
            <div class="hintp show" class:lock=!open class:enter=open style=style>
                {icon}<span>{text}</span>
            </div>
        })
    };
    // The sign under the dais: the boss's name, which boss it is, and
    // what to do.
    let arena_sign_view = move || {
        let (x, y) = hud.get().arena_sign.filter(|_| plates_shown())?;
        let dais = arena_view.with(|v| v.as_ref().and_then(|v| v.dais.clone()))?;
        let l = lang.get();
        let step = (dais.total > 1 || dais.all_beaten)
            .then(|| view! { " " <small>"· " {dais.step_text(l)}</small> });
        let style = format!("left:clamp(172px, {x}px, calc(100vw - 172px));top:{y}px;--x:{x}px");
        Some(view! {
            <div class="hintp below show" style=style>
                <span class="ab">
                    <span><b>{dais.name.clone()}</b>{step}</span>
                    <i>{dais.hint(l)}</i>
                </span>
            </div>
        })
    };
    // The crossing's band, built when the boat leaves and dropped when it
    // lands (M4 Task 12); the percentage follows the scene's HUD.
    let at_sea = Memo::new(move |_| hud.with(|h| h.crossing.is_some()));
    let crossing_view = move || {
        at_sea.get().then(|| {
            let l = lang.get_untracked();
            let names = move |o: &Load<Rc<Outline>>| match o {
                Load::Ready(o) => Some(Rc::clone(o)),
                _ => None,
            };
            let ends = Signal::derive(move || {
                let o = outline.with(names);
                voyage.get().map_or_else(Default::default, |(from, to)| {
                    (
                        crossing::place_name(l, o.as_deref(), &from),
                        crossing::place_name(l, o.as_deref(), &to),
                    )
                })
            });
            let title = Signal::derive(move || {
                let o = outline.with(names);
                voyage.get().map_or_else(String::new, |(_, to)| {
                    crossing::heading_to(l, o.as_deref(), &to)
                })
            });
            let percent = Signal::derive(move || hud.with(|h| h.crossing.unwrap_or(100)));
            let aria = Signal::derive(move || crossing::route_aria(l, percent.get()));
            view! { <CrossingBand title=title ends=ends percent=percent aria=aria /> }
        })
    };
    // The island's band on landing (M4 Task 12): its name and track, for
    // about 3 s.
    let arrived = Memo::new(move |_| hud.with(|h| h.arrival));
    let arrival_view = move || {
        if !arrived.get() {
            return None;
        }
        let l = lang.get_untracked();
        let island = here.get_untracked()?;
        let (place, line) = outline.with_untracked(|o| match o {
            Load::Ready(o) => crossing::arrival_band(l, o, &island),
            _ => None,
        })?;
        Some(view! { <ArrivalBand place=place track=line /> })
    };
    // Another tab of the account took over (ADR 039): whatever was open
    // closes, and the notice covers the game until "Play here".
    Effect::new(move |_| {
        if replaced.get() {
            pop.set(None);
            report.set(None);
            menu_open.set(false);
            lessons.set(None);
        }
    });
    let on_play_here = Callback::new(move |()| {
        link_slot.with_value(|link| {
            if let Some(link) = link {
                link.play_here();
            }
        });
    });
    let replaced_view = move || {
        replaced
            .get()
            .then(|| view! { <ReplacedNotice lang=lang on_play_here=on_play_here /> })
    };
    let on_legal_back = Callback::new(move |()| close_legal());
    let legal_view = move || {
        legal
            .get()
            .map(|doc| view! { <LegalPage lang=lang doc=doc on_close=on_legal_back /> })
    };
    let on_guest = Callback::new(move |()| play(lang.get_untracked()));
    let on_saved = Callback::new(move |me: Me| play_as(&me));
    let on_signed_out = Callback::new(move |()| {
        notice.set(Some(Notice::Expired));
        screen.set(Screen::Entry);
    });

    // Book ch. 6 (match): one arm per screen; the view is rebuilt only when
    // `screen` changes, not when the language does (each text follows
    // `lang` by itself).
    let front = move || match screen.get() {
        Screen::Loading => view! { <div class="entry"></div> }.into_any(),
        Screen::Entry => view! {
            <Entry lang=lang login_available=login_available.get_untracked() notice=notice
                on_guest=on_guest />
        }
        .into_any(),
        Screen::FirstLogin(me) => view! {
            <FirstLogin lang=lang me=me on_saved=on_saved on_signed_out=on_signed_out />
        }
        .into_any(),
        Screen::Plaza => view! {
            <ChatPanel lang=lang log=chat_log gate=gate send=send_chat on_typing=on_typing
                layout=layout on_menu=on_menu selected=selected
                on_lessons=Callback::new(move |()| open_catalog()) keys_taken=keys_taken
                master_near=master_near />
        }
        .into_any(),
    };
    // The phone sheet's height for the CSS: the gesture buttons and the
    // door notice sit above it.
    // `front` while a screen covers the game; `sheet` with the phone's
    // chat sheet open; `kb` while typing on a phone; `chat` with the chat
    // open (on a desktop, the notices move right of the panel).
    let main_class = move || {
        let l = layout.get();
        let chat_open = screen.get() == Screen::Plaza && chat_log.with(ChatLog::is_open);
        let classes = [
            (screen.get() != Screen::Plaza || replaced.get(), "front"),
            (at_sea.get(), "crossing"),
            (chat_open, "chat"),
            (l.sheet > 0.0, "sheet"),
            (l.typing, "kb"),
        ];
        // Book ch. 13 (iterators): keep the classes that apply, then join
        // their names.
        classes
            .iter()
            .filter(|(on, _)| *on)
            .map(|(_, name)| *name)
            .collect::<Vec<_>>()
            .join(" ")
    };
    let main_style = move || {
        let l = layout.get();
        format!("--sheet:{}px", l.sheet + l.keyboard)
    };
    // `?bossSheet` (debug builds only): every boss figure, pose and frame,
    // over the game, for the Designer's review.
    #[cfg(debug_assertions)]
    let boss_sheet = window()
        .location()
        .search()
        .unwrap_or_default()
        .contains("bossSheet")
        .then(|| view! { <crate::ui::battle::BossSheet art=boss_art /> });
    #[cfg(not(debug_assertions))]
    let boss_sheet = ();

    view! {
        <main class=main_class style=main_style>
            <canvas class="game" node_ref=canvas></canvas>
            <header>
                <h1>{move || t(lang.get(), "app-title")}</h1>
                // Book ch. 13 (closures): passing a closure instead of a value
                // makes this text update whenever `status` changes.
                <p class="status" role="status">{move || status_text(lang.get(), &status.get())}</p>
            </header>
            <Minimap lang=lang title=minimap_place canvas=minimap />
            <Gestures lang=lang hud=hud scene=scene_slot />
            // The notice of a refused door, above the buttons; it fades in
            // and out with CSS (styles/hud.css).
            <div class="toast" class:show=move || hud.get().door_refused role="status"
                aria-live="polite">
                // Book ch. 6 (`Option`): the refusal's reason while it is
                // fresh, else the generic line. Reading `door_refused` makes
                // the text be picked again each time the notice shows.
                {move || {
                    let _shown = hud.with(|h| h.door_refused);
                    let reason = door_reason.get();
                    crate::door::notice_reason(reason.as_ref(), page_now_ms())
                        .map_or_else(|| t(lang.get(), "door-rejected"), str::to_string)
                }}
            </div>
            <div class="hintp tap" class:show=move || hint_at.with(Option::is_some)
                style=hint_style>
                <Icon paths=TAP_ICON /><span>{hint_text}</span>
            </div>
            {door_plate_view}
            {arena_sign_view}
            {front}
            {account_view}
            {lessons_button}
            {lessons_view}
            {dock_view}
            {crossing_view}
            {arrival_view}
            {pop_view}
            {report_view}
            {menu_view}
            <ToastLine lang=lang shown=toast stay_ms=toast_ms />
            <NoticeStack lang=lang notices=notices on_action=on_notice hold=hold_notices
                max=Signal::derive(move || if is_wide() { MAX_WIDE } else { MAX_PHONE })
                panel_open=Signal::derive(move || lessons.with(Option::is_some)) />
            {replaced_view}
            {legal_view}
            {boss_sheet}
        </main>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn minimap_texts_in_both_languages() {
        assert_eq!(t(Lang::Pt, minimap_title(RoomKind::Plaza)), "Praça Lambda");
        assert_eq!(
            t(Lang::En, minimap_title(RoomKind::StudyRoom)),
            "Rust Academy"
        );
        assert_eq!(t(Lang::Pt, minimap_label(false)), "Esconder mapa");
        assert_eq!(t(Lang::En, minimap_label(true)), "Show map");
    }

    // Book ch. 11 (tests): the title under the minimap, for each place
    // and in both languages; the island's name comes from the content.
    #[test]
    fn place_label_for_each_place() {
        let cases = [
            (Lang::En, RoomKind::Plaza, None, "Lambda Plaza"),
            (Lang::Pt, RoomKind::Plaza, None, "Praça Lambda"),
            (Lang::En, RoomKind::StudyRoom, None, "Rust Academy"),
            (Lang::Pt, RoomKind::StudyRoom, None, "Academia Rust"),
            (Lang::En, RoomKind::Island, Some("JVM"), "JVM Island"),
            (Lang::Pt, RoomKind::Island, Some("JVM"), "Ilha JVM"),
            (Lang::En, RoomKind::Arena, Some("JVM"), "Arena · JVM Island"),
            (Lang::Pt, RoomKind::Arena, Some("JVM"), "Arena · Ilha JVM"),
            // The outline is still on its way: no name yet, nothing wrong.
            (Lang::En, RoomKind::Island, None, ""),
            (Lang::Pt, RoomKind::Arena, None, ""),
        ];
        for (lang, room, island, want) in cases {
            assert_eq!(place_label(lang, room, island), want, "{room:?} {island:?}");
        }
        // Which place that is: the scene's room, then the last `Welcome`.
        let plaza = RoomKind::Plaza;
        assert_eq!(minimap_room(plaza, false, false), RoomKind::Plaza);
        assert_eq!(
            minimap_room(RoomKind::StudyRoom, false, false),
            RoomKind::StudyRoom
        );
        assert_eq!(minimap_room(plaza, true, true), RoomKind::Island);
        assert_eq!(minimap_room(plaza, false, true), RoomKind::Arena);
    }

    #[test]
    fn camera_keeps_the_map_above_the_phone_buttons() {
        let none = SheetLayout::default();
        // A phone with no sheet: the gesture buttons' strip.
        assert_eq!(bottom_inset(none, false), GESTURE_STRIP);
        // A computer: nothing changes.
        assert_eq!(bottom_inset(none, true), 0.0);
        // An open sheet (the buttons sit on it) and its keyboard.
        let sheet = SheetLayout {
            sheet: 300.0,
            keyboard: 200.0,
            typing: true,
        };
        assert_eq!(bottom_inset(sheet, false), 500.0);
    }

    #[test]
    fn gesture_and_door_texts_in_both_languages() {
        assert_eq!(t(Lang::Pt, gesture_label(Gesture::Wave)), "Acenar");
        assert_eq!(t(Lang::En, gesture_label(Gesture::Dance)), "Dance");
        assert_eq!(t(Lang::Pt, "door-entering"), "Entrando…");
        assert_eq!(t(Lang::En, "door-rejected"), "The door didn't open");
        assert_eq!(t(Lang::Pt, "gesture-group"), "Gestos");
    }

    #[test]
    fn status_texts_in_portuguese() {
        let lang = Lang::Pt;
        assert_eq!(status_text(lang, &ConnStatus::Connecting), "Conectando…");
        assert_eq!(
            status_text(lang, &ConnStatus::Connected { protocol: 1 }),
            "Conectado (protocolo 1)"
        );
        assert_eq!(
            status_text(lang, &ConnStatus::Disconnected),
            "Sem conexão. Tentando de novo…"
        );
        assert_eq!(
            status_text(lang, &ConnStatus::MustReload),
            "O jogo foi atualizado. Recarregue a página."
        );
        assert_eq!(
            status_text(lang, &ConnStatus::Replaced),
            "Você entrou em outra janela ou dispositivo. Esta foi desconectada."
        );
    }
}
