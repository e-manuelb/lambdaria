//! The root component: the game canvas filling the window, with the place's
//! name and who is there on top of it (`ui/hud.rs`), the minimap in the corner, the
//! wave and dance buttons at the bottom right and the notice of a refused
//! door, and the chat panel at the bottom left (`ui/chat.rs`). Before the
//! game, the entry screen or the first-login card shows over the darkened
//! plaza (`ui/`), as `GET /me` decides. Over the game: a player's card, a
//! chat line's menu, the report dialog and their notices (M2 Task 17), and
//! for an account, its profile (M4.6 Task 10). The privacy policy and
//! the terms open over everything from their `#privacy` and `#terms` links.

use std::rc::Rc;

use leptos::html::Canvas;
use leptos::prelude::*;
use leptos::task::spawn_local;
use wasm_bindgen::{JsCast, JsValue};
use web_sys::{HtmlElement, KeyboardEvent};

use lambdaria_shared::build::BuildScreen;
use lambdaria_shared::chat::ChatAccess;
use lambdaria_shared::content::{BossId, IslandRef, MasterId, Track as ContentTrack};
use lambdaria_shared::lesson::{LessonView, MasterOutline, Outline, TechniqueView};
use lambdaria_shared::moderation::OwnSanction;
use lambdaria_shared::progress::{self as rules, Progress};
use lambdaria_shared::protocol::{
    ClientMsg, Gesture, GroupId, PlayerId, RoomKind, SailRefusal, ServerMsg,
};
use lambdaria_shared::world::{Place, Visitor};

use crate::api::{self, ApiError, Me, MeAnswer};
use crate::appeal::{Appeals, Ended};
use crate::arena::{self, Back, BattleFrom, Dais, DoorState};
use crate::build::{REFRESH_LIMIT, Refresh, add_bench, entry_visible, has_bench};
use crate::build_profile::{CARD_ANSWER_MS, CardProfiles, own_profile, reported_repo};
use crate::chat_log::{ChatLog, Field, Gate, WIDE_PX};
use crate::content::{self, ContentCache};
use crate::crossing;
#[cfg(debug_assertions)]
use crate::debug::{ModerationShown, QuestionPlay, SanctionDemo};
use crate::group;
use crate::hud::{Hud, review_badge};
use crate::i18n::{Arg, Lang, lang_from_tag, t, t_args, t_with};
use crate::input::{KeyIntent, is_typing_target, key_intent};
use crate::look_edit::LookEdit;
use crate::look_watch::LookWatch;
use crate::mod_common::Named;
use crate::net::{self, ConnStatus, Link, SERVER_URL};
use crate::over::{Esc, Over};
use crate::panel;
use crate::policy;
use crate::project;
use crate::question_report::{QuestionNotes, Seen, target};
use crate::receipts::{self, Claimed};
use crate::render::group_signs::GroupSign;
use crate::render::names::{HINT_HALF_W, SIGN_HALF_W};
use crate::safety::{Ask, REPORT_MUTE_MS, REPORT_TIMEOUT_MS, Refused, Safety, Standing};
use crate::sanction::{Ban, ask_again_ms, is_someone_else};
use crate::scene::{self, Scene, SceneHud};
use crate::start::{
    FIRST_ANSWER_MS, Step, after_rename, after_terms, ask_me, next_step, sleep_ms, starts_over,
};
use crate::study::battle::{BattlePlay, Screen as BattleScreen};
use crate::study::chapter::ChapterPlay;
use crate::study::group::{Groups, Notice as GroupNotice, Screen as GroupScreen};
use crate::study::{Finished, Study};
use crate::theme::{self, theme_for};
use crate::ui::account_menu::{Account, AccountButton, AccountMenu};
use crate::ui::appeal::AppealState;
use crate::ui::backpack::{Backpack, BackpackActions, Tab, island_of};
use crate::ui::battle::{Battle, BattleActions, BattleInfo, GroupEntry};
use crate::ui::catalog::{Catalog, CatalogActions, Drawer, Load, find_master};
use crate::ui::chat::{ChatPanel, SheetLayout, go_sign_in, has_focus, page_now_ms, unix_now};
use crate::ui::crossing::{ArrivalBand, CrossingBand};
use crate::ui::dialogue::{Dialogue, DialogueActions, master_head};
use crate::ui::dock::{DockActions, DockPanel, DockPlace, DockState, focus_dock, island_place};
use crate::ui::entry::{Connecting, Entry, Notice, ONE_TIME_PARAMS, leave_query};
use crate::ui::first_login::FirstLogin;
use crate::ui::focus::{focus_is_lost, shows_focus};
use crate::ui::group::{GROUP_ENTRY, GroupsButton, notice_toast, request, sign_text};
use crate::ui::group_window::{GroupLoadWindow, GroupPanel, Page as GroupPage};
use crate::ui::hud::{DoorLine, Gestures, PlacePanel, Plate};
use crate::ui::icon::{Glyph, Icon};
use crate::ui::ide::Ide;
use crate::ui::legal::{Doc, LegalPage};
use crate::ui::look_editor::{DrawShot, ShotPen, roll_look};
use crate::ui::message_menu::{MessageMenu, menu_model};
use crate::ui::minimap::{Minimap, focus_expand};
use crate::ui::notices::{Notice as Progressed, NoticeAction, NoticeStack, Notices};
use crate::ui::npc::portrait_look;
use crate::ui::panel_window::{ModPanel, Page as ModPage, PanelWindow};
use crate::ui::parts::{Badge, Button, TipSide};
use crate::ui::place_map::PlaceMap;
use crate::ui::player_card::{Action, CardModel, DrawPortrait, PlayerCard, card_model};
use crate::ui::profile::{DeleteStep, Profile, ProfileState, ReportsState, load_rows, path_state};
use crate::ui::project_window::{Page as ProjectPage, ProjectPanel, ProjectWindow};
use crate::ui::question::{QuestionDesk, QuestionDialog};
use crate::ui::rename::{Rename, RenameForm};
use crate::ui::replaced::ReplacedNotice;
use crate::ui::report::{ReportDialog, ReportForm, ReportTarget};
use crate::ui::review::Review;
use crate::ui::sanction::{
    BanScreen, BannedAccount, BannedGuest, MuteDialog, Window as SanctionWindow,
};
use crate::ui::terms::{Terms, TermsForm};
use crate::ui::toast::{TOAST_MS, Toast, ToastLine, Toasts};
use crate::ui::{
    Anchor, Insets, NoticeRoom, Pop, Screen, card_alone, notice_plan, px_length, query_param,
    query_without,
};
use crate::visited;

/// The Fluent key of the minimap's title in each room with a fixed name.
/// Islands and arenas are named from the content:
/// see `place_label`.
pub fn minimap_title(room: RoomKind) -> &'static str {
    match room {
        RoomKind::StudyRoom => "minimap-study-room",
        RoomKind::Plaza | RoomKind::Island | RoomKind::Arena => "minimap-plaza",
    }
}

/// The place's name at the top left and under the minimap: "Lambda Plaza", "JVM Island",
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

/// The phone's lowest buttons, from the screen's bottom in CSS pixels: 44 px
/// tall, the chat's 6 px and the gestures' 8 px above the edge (`.chat-btn`
/// in `styles/chat.css`, `.gest` in `styles/hud.css`), and room over them.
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

/// Asks for the profile of the card in `pop`, in the page's language: the
/// ask's number, the player and the language. `None` with no card open.
/// Whoever calls it from an effect or a memo runs again when the card or
/// the language changes, and each run voids the answers still on their way.
fn ask_card(
    pop: RwSignal<Option<Pop>>,
    lang: RwSignal<Lang>,
    profiles: RwSignal<CardProfiles>,
) -> Option<(u64, PlayerId, Lang)> {
    let asked = lang.get();
    let open = pop.with(|p| match p {
        Some(Pop::Card(picked)) => Some(picked.id),
        _ => None,
    });
    let n = profiles.try_update(CardProfiles::ask)?;
    // Book ch. 6 (`Option`): `map` only runs with a card open.
    open.map(|id| (n, id, asked))
}

/// The card of player `id` as you see them now.
fn open_card(guest: bool, safety: &Safety, profiles: &CardProfiles, id: PlayerId) -> CardModel {
    let model = card_model(guest, safety.standing(id));
    if profiles.is_guest(id) {
        model.of_a_guest()
    } else if profiles.is_waiting(id) {
        model.before_the_answer()
    } else {
        model
    }
}

/// Asks for `ask` about player `id`, shown as `name`: the message to send.
/// The server ignores a block of a guest without a word, so the block of a
/// player who may be one is in doubt (`Safety::block_in_doubt`).
fn ask_about(
    safety: &mut Safety,
    profiles: &CardProfiles,
    id: PlayerId,
    name: &str,
    ask: Ask,
    guest: bool,
) -> ClientMsg {
    if ask == Ask::Block && profiles.may_be_guest(id) {
        return safety.block_in_doubt(id, name, guest);
    }
    safety.ask(id, name, ask, guest)
}

/// The server's answer to ask number `n` said whether there is an `account`
/// behind player `id`, already noted in `profiles`. It settles a block in
/// doubt: the notices of what waited for an account, or for a guest nothing.
fn learned(
    safety: &mut Safety,
    profiles: &CardProfiles,
    n: u64,
    id: PlayerId,
    account: bool,
) -> Vec<Toast> {
    if profiles.is_account(id) {
        return safety.on_account(id);
    }
    if !account && profiles.counts(n) {
        safety.on_guest(id);
    }
    Vec::new()
}

/// What pressing `action` in the open window sends, `None` for a report,
/// which opens its dialog first. Before it, the notices of a block that
/// waited to know who the player is: whoever wrote a line has an account.
fn pressed(
    safety: &mut Safety,
    profiles: &mut CardProfiles,
    open: &Pop,
    action: Action,
    guest: bool,
) -> (Vec<Toast>, Option<ClientMsg>) {
    // Book ch. 6 (match): the arms borrow from `open` and give one tuple.
    let (id, name, toasts) = match open {
        Pop::Card(picked) => (picked.id, &picked.name, Vec::new()),
        Pop::Menu(line) => {
            profiles.wrote(line.id);
            (line.id, &line.name, safety.on_account(line.id))
        }
    };
    let ask = action.ask();
    let msg = ask.map(|ask| ask_about(safety, profiles, id, name, ask, guest));
    (toasts, msg)
}

/// The repository a report from the open window covers: the link its card
/// shows. A blocked player's card shows none, nor does a chat line's menu.
fn reported_link(open: &Pop, safety: &Safety, profiles: &CardProfiles) -> Option<String> {
    let Pop::Card(picked) = open else {
        return None;
    };
    let blocked = safety.standing(picked.id) == Standing::Blocked;
    reported_repo(profiles.of(picked.id), blocked)
}

/// The card's wave: whether it is off, as the HUD's button is, and what a
/// press does, `gesture`, which says whether the wave went out.
// Book ch. 10 (trait bounds) and ch. 13 (closures): any closure of this
// shape will do, so the test hands over one that only counts.
fn card_wave(
    hud: ReadSignal<Hud>,
    gesture: impl Fn(Gesture) -> bool + Send + Sync + 'static,
) -> (Signal<bool>, Callback<(), bool>) {
    (
        Signal::derive(move || hud.with(|h| h.wave.disabled)),
        Callback::new(move |()| gesture(Gesture::Wave)),
    )
}

/// The messages that send `form` as a report ([`Safety::report`]), closing
/// the `report` dialog.
/// No category, no report: `None`, and the dialog stays open.
// Book ch. 11 (tests): a function of its own, not lines inside `App`, so a
// test can call it without a browser.
fn take_report(
    safety: RwSignal<Safety>,
    report: RwSignal<Option<ReportForm>>,
    form: &ReportForm,
    now_ms: f64,
) -> Option<[ClientMsg; 2]> {
    let mut msgs = None;
    safety.update(|s| msgs = s.report(form, now_ms));
    if msgs.is_some() {
        report.set(None);
    }
    msgs
}

/// The title of the lesson of `master`, for "My reports", as a player on
/// `track` sees it.
fn lesson_title(
    outline: &Outline,
    master: &MasterId,
    track: Option<ContentTrack>,
) -> Option<String> {
    outline
        .tracks
        .iter()
        .flat_map(|track| &track.islands)
        .flat_map(|island| &island.masters)
        .find(|found| found.id == *master)
        .map(|found| found.title_for(track).to_string())
}

/// The window's width and height in CSS pixels right now.
fn window_size() -> (f64, f64) {
    // Book ch. 6 (`Option`): `and_then` goes on only with a number.
    let px = |side: Result<JsValue, JsValue>| side.ok().and_then(|v| v.as_f64()).unwrap_or(0.0);
    let window = window();
    (px(window.inner_width()), px(window.inner_height()))
}

/// The strips of the window a phone keeps for itself right now, from the
/// variables of `styles/tokens.css`.
fn safe_insets() -> Insets {
    let style = document()
        .document_element()
        .and_then(|root| window().get_computed_style(&root).ok().flatten());
    let side = |name: &str| {
        let value = style.as_ref().and_then(|s| s.get_property_value(name).ok());
        value.map_or(0.0, |v| px_length(&v))
    };
    Insets {
        right: side("--safe-right"),
        bottom: side("--safe-bottom"),
        left: side("--safe-left"),
    }
}

/// Whether the window is a computer's (`WIDE_PX` or wider) right now.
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

/// The scene, once it has started, for the gesture buttons to reach.
// `LocalStorage`: the scene holds browser objects and `Rc`s, which never
// leave the page's one thread, so the value is kept only there.
pub(crate) type SceneSlot = StoredValue<Option<Rc<Scene>>, LocalStorage>;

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
    /// A boss battle (M3 Task 19).
    Battle(Box<BattleInfo>),
    /// A window about groups (M8 Task 8); which one, `Groups::screen` says. A
    /// program of its own draws it: the page has only the window that waits
    /// for it (`ui/group_window.rs`).
    Group,
    /// Build mode's panel (M4.5 Task 10), a program of its own: the page has
    /// only the window that waits for it (`ui/project_window.rs`).
    Build,
}

/// Whether the keys belong to a window over the game and never to the world
/// behind it: in a boss battle, in a window about groups, and while the whole
/// map or the dock is open.
fn takes_keys(window: Option<&Lessons>, map_open: bool, dock_open: bool) -> bool {
    // Book ch. 18 (patterns): `matches!` tests a value against a pattern.
    map_open || dock_open || matches!(window, Some(Lessons::Battle(..) | Lessons::Group))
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

/// Hands the focus on after the window that had it closed by itself: to the
/// chat's field, to its row's button without one, or to the button that opens
/// the chat. The next frame has the page without the window; a focus that is
/// somewhere else by then stays.
fn focus_the_chat() {
    const PLACES: [&str; 3] = ["#chat-in", ".chat .lock button", ".chat-btn button"];
    request_animation_frame(|| {
        let nowhere = document()
            .active_element()
            .is_none_or(|el| el.tag_name() == "BODY");
        if !nowhere {
            return;
        }
        // Book ch. 13 (iterators): `find_map` stops at the first place that
        // is on the page and shows.
        let place = PLACES.iter().find_map(|place| {
            let el = document().query_selector(place).ok().flatten()?;
            let el = el.dyn_into::<HtmlElement>().ok()?;
            (el.offset_width() > 0).then_some(el)
        });
        if let Some(place) = place {
            let _ = place.focus();
        }
    });
}

/// Whether the keyboard's focus is on a line of the chat.
fn keyboard_on_a_line() -> bool {
    document()
        .active_element()
        .filter(shows_focus)
        .and_then(|el| el.closest(".chat-list").ok().flatten())
        .is_some()
}

#[component]
pub fn App() -> impl IntoView {
    // Book ch. 15 (shared state): `RwSignal` is a handle to one value that
    // every screen reads and the language buttons write; it is `Copy`, so
    // each closure gets its own handle to the same value.
    let lang = RwSignal::new(start_lang());
    let screen = RwSignal::new(Screen::Loading);
    // The form for a new name after a reset (M9 Task 15).
    let rename = RwSignal::new(RenameForm::default());
    // "I have read and accept" (M9 Task 19), and whether this player visits
    // as a guest with old terms: "Sign in" then leads back to that screen.
    let terms = RwSignal::new(TermsForm::default());
    let old_terms = StoredValue::new(false);
    // The player accepted the documents on this page: no news of the policy.
    let policy_known = StoredValue::new(false);
    let notice = RwSignal::new(take_login_notice());
    let login_available = RwSignal::new(true);

    // Who this browser is (`start.rs`): the player pressed "Play as a guest"
    // and waits for the server's word, the server did not answer the last
    // time, it has answered at least once, and the number of the last round
    // of asking (an older round stops).
    let wants_guest = RwSignal::new(false);
    let silent = RwSignal::new(false);
    let answered = StoredValue::new(false);
    let asking = StoredValue::new(0_u32);
    // The sanctions in force (M9 Task 10): the ban of this browser's
    // account, whose player is a guest everywhere while it lasts (`account`
    // stays `None`); your mute, once `/me` told its reason; the window about
    // one of them; and how the server last let you chat.
    let ban = RwSignal::new(Ban::None);
    let mute = RwSignal::new(None::<OwnSanction>);
    // A mute that ended with its appeal half written or on its way: the
    // window stays with it until the player closes it.
    let kept_mute = RwSignal::new(None::<OwnSanction>);
    // The same for a ban, by its id: the game waits for its form.
    let kept_ban = RwSignal::new(None::<i64>);
    let sanction_window = RwSignal::new(None::<SanctionWindow>);
    provide_context(BannedGuest(Signal::derive(move || {
        ban.with(Ban::is_banned)
    })));
    let access_told = RwSignal::new(None::<ChatAccess>);
    let delete_banned = ProfileState::new();
    // The player's own appeals and reports (M9 Task 14). They live here, so a
    // text half written outlives its window, only in this page's memory.
    let appeals = AppealState::new();
    let my_reports = ReportsState::new();
    // A page that closed with a ban opens on it, before `/me` says why.
    if notice.get_untracked() == Some(Notice::Banned) {
        notice.set(None);
        ban.set(Ban::Untold);
        screen.set(Screen::Ban);
    }

    // A signal is a value the UI reacts to: writing it re-renders only the
    // parts that read it, here the status line.
    let (status, set_status) = signal(ConnStatus::Connecting);
    // Another tab of the account took over (ADR 039): the notice shows,
    // and the HUD hides as it does behind the entry card.
    let replaced = Memo::new(move |_| status.with(|s| *s == ConnStatus::Replaced));

    let (room, set_room) = signal(RoomKind::Plaza);
    let (hud, set_hud) = signal(Hud::default());
    // Light or Night (`theme.rs`): the saved choice, which the profile can
    // change, and the sky as the scene reports it. The theme follows both
    // from the effect below the account.
    let choice = RwSignal::new(theme::saved_choice());
    let (night, set_night) = signal(scene::page_is_night());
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
    // The reports of questions (M9 Task 24).
    let question_notes = RwSignal::new(QuestionNotes::default());
    let toast = RwSignal::new(Toasts::default());
    let notify = move |toasts: Vec<Toast>| {
        // Book ch. 13 (iterators): only the last notice stays on screen.
        if let Some(last) = toasts.into_iter().last() {
            toast.update(|t| t.show(last));
        }
    };

    // The profile (M2 Task 18, M4.6 Task 10): the signed-in account (`None`
    // for a guest), whether its profile is open, the profile's state, and
    // the button that opens it.
    let account = RwSignal::new(None::<Account>);
    let profile_state = ProfileState::new();
    let profile_open = profile_state.open;
    // The look a new player is putting together, and whether the card shows
    // the editor. Here, so the scene can draw it and the debug view fill it.
    let first_look = RwSignal::new(LookEdit::new(roll_look(), scene::reduced_motion()));
    let first_editing = RwSignal::new(false);
    // Book ch. 15 (`Rc<T>`): every picture of the editors shares it.
    let draw_shot: ShotPen = Rc::new(move |canvas, shot| {
        scene_slot.with_value(|scene| {
            if let Some(scene) = scene {
                scene.draw_shot(canvas, shot);
            }
        });
    });
    let draw_shot: DrawShot = StoredValue::new_local(draw_shot);
    // The editor and the open card follow what the room says of a look.
    let look_watch = LookWatch::new(profile_state.look);
    let account_button = NodeRef::<leptos::html::Button>::new();
    // The theme on the page. The world map paints its names with it.
    let look = Memo::new(move |_| {
        // While `GET /me` is on its way nobody knows yet, so the saved
        // choice stays.
        let known = screen.with(|s| matches!(s, Screen::Entry | Screen::Plaza));
        let no_account = known && account.with(Option::is_none);
        let choice = theme::choice_for(no_account, choice.get());
        theme_for(choice, night.get())
    });
    // `main` already set it for the first paint; this keeps it right while
    // the page stays open.
    Effect::new(move |_| theme::show(look.get()));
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
    // tracks that have exercises (Task 17). The HUD shows the Project button
    // only when one of them has something to show.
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
    let benches = RwSignal::new(Vec::<ContentTrack>::new());
    let asked_benches = StoredValue::new(Vec::<(ContentTrack, Lang)>::new());
    // Asks once whether `track` has exercises. The panel reads the exercises
    // themselves.
    let ask_bench = move |track: ContentTrack, lang: Lang| {
        if asked_benches.with_value(|asked| asked.contains(&(track, lang))) {
            return;
        }
        asked_benches.update_value(|asked| asked.push((track, lang)));
        spawn_local(async move {
            let base = api::api_base(SERVER_URL);
            if has_bench(content::has_exercises(&base, track, lang).await) {
                benches.update(|benches| add_bench(benches, track));
            }
        });
    };
    // Build mode on the profile (M4.5 Task 11): the account's own, read
    // from its project screen, and the open card's, from
    // `GET /build/profile/{handle}`.
    let own_build = Memo::new(move |_| build.with(|b| b.as_ref().map(own_profile)));
    let card_build = RwSignal::new(CardProfiles::default());
    // After each answer about a player: a block may have waited for it.
    let tell_learned = move |n: u64, id: PlayerId, account: bool| {
        let mut toasts = Vec::new();
        safety.update(|s| {
            toasts = card_build.with_untracked(|c| learned(s, c, n, id, account));
        });
        notify(toasts);
    };
    // Each time a card opens, an account asks for that player's profile;
    // a guest sees none (build mode is for accounts). The answer names the
    // incidents in the language of the page, so a new language asks again.
    Effect::new(move |_| {
        // Asked on every run: closing the card voids the answers too.
        let Some((n, id, asked)) = ask_card(pop, lang, card_build) else {
            return;
        };
        // No request, so nothing to wait for.
        if account.with_untracked(Option::is_none) {
            card_build.update(|c| c.no_answer(n, id));
            return;
        }
        // `?social&cardBuild=` (debug.rs): a made-up profile instead.
        #[cfg(debug_assertions)]
        {
            let query = window().location().search().unwrap_or_default();
            if let Some(profile) = crate::debug::card_build(&query) {
                card_build.update(|c| c.answered(n, id, Some(profile)));
                return;
            }
        }
        spawn_local(async move {
            let base = api::api_base(SERVER_URL);
            let answer = api::get_build_profile(&base, id.0, asked).await;
            // Book ch. 6 (match): a request that failed (no network, too
            // many of them) says nothing of the player, and must not keep
            // anyone from blocking or reporting them.
            match answer {
                Ok(profile) => {
                    let account = profile.is_some();
                    card_build.update(|c| c.answered(n, id, profile));
                    tell_learned(n, id, account);
                }
                Err(_) => card_build.update(|c| c.no_answer(n, id)),
            }
        });
        // Nor must a slow one.
        set_timeout(
            move || card_build.update(|c| c.no_answer(n, id)),
            std::time::Duration::from_millis(CARD_ANSWER_MS),
        );
    });
    let build_entry = Memo::new(move |_| {
        let guest = account.with(Option::is_none);
        let banned = ban.with(Ban::is_banned);
        !banned && build.with(|b| benches.with(|w| entry_visible(guest, b.as_ref(), w)))
    });
    let lessons = RwSignal::new(None::<Lessons>);
    let cache: StoredValue<ContentCache, LocalStorage> =
        StoredValue::new_local(ContentCache::default());
    let outline = RwSignal::new_local(Load::<Rc<Outline>>::Loading);
    // The moderation panel (M9 Task 11), a program of its own that is
    // downloaded when it is first opened, and who may open it.
    let mod_panel = ModPanel::new(ModPage {
        lang,
        account,
        ban,
        outline,
        toast,
        account_button,
    });
    let moderates = Memo::new(move |_| mod_panel.may_open());
    // The project panel, the same way. `Lessons::Build` stands for it among
    // the windows over the game, so one closes the other: whatever takes its
    // place there shuts the panel, and a panel that closed leaves the place.
    let project_panel = ProjectPanel::new(ProjectPage {
        lang,
        account,
        track,
        outline,
        build,
        benches,
        entry: build_entry,
    });
    Effect::new(move |_| {
        let listed = lessons.with(|open| matches!(open, Some(Lessons::Build)));
        match (listed, project_panel.is_open()) {
            (true, false) => lessons.set(None),
            (false, true) => project_panel.leave(),
            _ => {}
        }
    });
    // A ban has a screen of its own.
    Effect::new(move |_| {
        if ban.with(Ban::is_banned) {
            project_panel.leave();
        }
    });
    // Whether a text waits in the chat's field (`ui/chat.rs`).
    let unsent = RwSignal::new(false);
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
    let welcomes = StoredValue::new(0_u32);
    let progress_seen = RwSignal::new(false);
    let guest_told = StoredValue::new(false);
    // The dock (M4 Task 10): whether its panel is open, the island you are
    // on (for the panel's title), the islands this browser visited (a flag
    // only, the server ignores it), the last sail's refusal, whether a
    // sail waits for its answer, and the islands whose "open" notice was
    // already told this visit (from `Progress` or from `IslandOpened`).
    let dock_open = RwSignal::new(false);
    // Whether the whole map is open (M4.6 Task 9).
    let map_open = RwSignal::new(false);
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
    // The groups of the arena and the player's own (M8 Task 8). Only the
    // server's messages say who is in one.
    let groups = RwSignal::new(Groups::default());
    let tell_group = move |notice: GroupNotice| {
        let guest = account.with_untracked(Option::is_none);
        let mine = if guest { None } else { track.get_untracked() };
        let banned = ban.with_untracked(Ban::is_banned);
        notify(vec![outline.with_untracked(|o| match o {
            Load::Ready(o) => notice_toast(&notice, banned, Some(o), mine),
            _ => notice_toast(&notice, banned, None, mine),
        })]);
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
    // The windows of a group are drawn by a program of their own, which only
    // shows what `groups` says and tells which button was pressed. The state,
    // the messages to the server, the signs, the notices and which window is
    // open stay here.
    let group_panel = GroupPanel::new(GroupPage {
        lang,
        groups,
        outline,
        send: send_study,
        chat: Callback::new(move |()| {
            groups.update(Groups::hide);
            chat_log.update(|log| log.set_open(true));
            focus_the_chat();
        }),
        draw: drawer,
        tell: Callback::new(tell_group),
    });
    let guest = Memo::new(move |_| gate.with(Gate::is_guest));
    let questions = QuestionDesk::new(question_notes, guest, send_study);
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
        let status = status.get();
        // Any way of not being connected, a takeover too: the count waits
        // for the next `Welcome`.
        if !matches!(status, ConnStatus::Connected { .. }) {
            scene_slot.with_value(|scene| {
                if let Some(scene) = scene {
                    scene.connection_lost();
                }
            });
            // Nor does the server answer a report any more.
            safety.update(Safety::on_connection_lost);
            question_notes.update(QuestionNotes::on_connection_lost);
            // The group is gone too. Where another screen covers the game to
            // say why, nothing about it stays open below.
            let quiet = matches!(
                status,
                ConnStatus::Replaced | ConnStatus::Banned | ConnStatus::MustReload
            );
            let mut lost = None;
            groups.update(|g| lost = g.connection_lost(quiet));
            if let Some(lost) = lost {
                tell_group(lost);
            }
        }
        if status == ConnStatus::Disconnected {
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
    // The mute of a report that did not work, once that is known.
    let check_report_mute = move || {
        let mut failed = None;
        safety.update(|s| failed = s.check_report_mute(page_now_ms()));
        notify(failed.into_iter().collect());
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
        let first = !progress_seen.get_untracked();
        progress_seen.set(true);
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
            master: lesson_now.title_for(track.get_untracked()).to_string(),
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
    // it, so the world behind (steps, gestures) and the chat ignore them. So
    // do the whole map and the dock, wherever the focus is: a key held as
    // one opens walks no further.
    let keys_taken = Signal::derive(move || {
        lessons.with(|l| takes_keys(l.as_ref(), map_open.get(), dock_open.get()))
    });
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
        // Only what a group is made of: a walk must not wake its windows.
        if Groups::hears(&msg) {
            let mut notice = None;
            groups.update(|g| notice = g.on_server(&msg));
            if let Some(notice) = notice {
                tell_group(notice);
            }
        }
        look_watch.on_room(&msg);
        // Book ch. 6 (match): only the messages the chat shows wake
        // it; walks and gestures go to the scene alone.
        match &msg {
            ServerMsg::Welcome {
                you, room, players, ..
            } => {
                // The name was reset while playing: the menu follows.
                let renamed = account.with_untracked(|account| {
                    account.as_ref().and_then(|a| a.new_name(*you, players))
                });
                if let Some(name) = renamed {
                    account.update(|account| {
                        if let Some(account) = account {
                            account.name = name;
                        }
                    });
                }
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
                safety.update(|s| s.on_welcome(players));
                card_build.update(CardProfiles::on_welcome);
                pop.set(None);
                report.set(None);
            }
            ServerMsg::Joined { .. } | ServerMsg::Said { .. } => {
                chat_log.update(|log| log.apply(&msg));
            }
            ServerMsg::Hidden { ids } => {
                // The keyboard may be on a line that goes now, as after a
                // report with "Also mute": the chat takes it.
                if keyboard_on_a_line() {
                    focus_the_chat();
                }
                chat_log.update(|log| log.apply(&msg));
                // The server is the judge: the mute or block is shown
                // done only now.
                let mut toasts = Vec::new();
                safety.update(|s| toasts = s.on_hidden(ids));
                notify(toasts);
                check_report_mute();
                // A block of a player whose profile did not come, so of a
                // guest maybe: the server is asked again who they are.
                for id in safety.try_update(Safety::take_doubts).unwrap_or_default() {
                    let n = card_build.with_untracked(CardProfiles::latest);
                    spawn_local(async move {
                        let base = api::api_base(SERVER_URL);
                        let asked = lang.get_untracked();
                        if let Ok(profile) = api::get_build_profile(&base, id.0, asked).await {
                            let account = profile.is_some();
                            card_build.update(|c| c.answered_beside(n, id, account));
                            tell_learned(n, id, account);
                        }
                    });
                }
            }
            // The card of a player who left closes.
            ServerMsg::Left { id } => {
                safety.update(|s| s.on_left(*id));
                let theirs = pop.with_untracked(|p| match p {
                    Some(Pop::Card(picked)) => picked.id == *id,
                    Some(Pop::Menu(line)) => line.id == *id,
                    None => false,
                });
                if theirs {
                    pop.set(None);
                }
            }
            ServerMsg::ChatAccess { access } => {
                gate.update(|g| g.on_access(*access));
                access_told.set(Some(*access));
            }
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
            ServerMsg::ReviewStarted { .. } => {
                groups.update(Groups::studies_alone);
                play_frame(&msg);
            }
            ServerMsg::ReviewDone { .. } => play_frame(&msg),
            // A boss fight: its screen draws every frame; a victory is
            // told, and a guest keeps its receipt.
            ServerMsg::BossStarted { boss, .. } => {
                fighting.set_value(Some(boss.clone()));
                let needs_screen =
                    battle_play.with_untracked(|p| BattlePlay::needs_screen(p.as_ref(), boss));
                // The server is the judge of which fight is on: a fight no
                // screen waits for (a catalog re-fight after the arena's
                // last victory) gets its own screen.
                if left_waiting.get_value().as_ref() == Some(boss) {
                    left_waiting.set_value(None);
                } else if needs_screen && groups.with_untracked(|g| g.lobby().is_some()) {
                    // The boss's lines for a fight in a group, which has no
                    // screen yet (M8 Task 9).
                } else if needs_screen {
                    server_fight.set(Some(msg.clone()));
                } else {
                    groups.update(Groups::studies_alone);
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
            ServerMsg::ChapterStarted { .. } => {
                groups.update(Groups::studies_alone);
                play_frame(&msg);
            }
            // The study session's frames: the IDE draws them.
            ServerMsg::SlotOpened { .. }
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
                safety.update(|s| done = s.on_reported(page_now_ms()));
                notify(done.into_iter().collect());
                // The list that shows its mute may be here before then.
                set_timeout(
                    check_report_mute,
                    std::time::Duration::from_millis(REPORT_MUTE_MS as u64 + 50),
                );
            }
            ServerMsg::QuestionReported => {
                let mut done = None;
                question_notes.update(|n| done = n.on_reported());
                // The thanks stand under the question. When the screen went
                // on meanwhile, a notice says it instead.
                let shown = [
                    chapter_play.with_untracked(|p| target(Seen::Lesson(p.as_ref()?), false)),
                    battle_play.with_untracked(|p| target(Seen::Fight(p.as_ref()?), false)),
                ];
                if done.is_some() && !shown.contains(&done) {
                    notify(vec![Toast::QuestionReported]);
                }
            }
            ServerMsg::QuestionReportRefused { reason } => {
                question_notes.update(|n| n.on_refused(*reason));
            }
            // The one behind a report (`safety.rs`, `question_report.rs`).
            ServerMsg::Pong { nonce } => {
                question_notes.update(|n| n.on_pong(*nonce));
                let mut failed = None;
                safety.update(|s| failed = s.on_pong(*nonce));
                notify(failed.into_iter().collect());
            }
            // A refusal while a report's answer may come is that answer
            // (ADR 027); otherwise it is about your last chat line.
            ServerMsg::ChatRefused { reason } => {
                let mut refused = Refused::Chat;
                safety.update(|s| refused = s.on_refused(*reason));
                match refused {
                    Refused::Report(failed) => notify(failed.into_iter().collect()),
                    Refused::Chat => gate.update(|g| g.on_refused(*reason, unix_now())),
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
    let toast_ms = if social.with_value(|s| s.as_ref().is_some_and(|s| s.toast.is_some()))
        || crate::debug::moderation_demo(
            &window().location().search().unwrap_or_default(),
            unix_now(),
        )
        .is_some()
        || crate::debug::group::holds_toast(&window().location().search().unwrap_or_default())
    {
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
            // Hidden with no ask of ours before it: `Standing::Hidden`.
            ids.extend(find(&social.hidden).map(|p| p.id));
            ids.sort();
            on_room(ServerMsg::Hidden { ids });
            toast.update(Toasts::hide);
            let open = move || {
                if let Some(p) = find(&social.card)
                    && let Some(anchor) = scene_slot.with_value(|s| s.as_ref()?.anchor_of(p.id))
                {
                    let name = if social.long_name {
                        crate::debug::LONG_NAME.to_string()
                    } else {
                        p.name.clone()
                    };
                    pop.set(Some(Pop::Card(Picked {
                        id: p.id,
                        name,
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
                    Some("not-muted") => Some(Toast::ReportedNotMuted(gabi())),
                    Some("lifted") => Some(Toast::SanctionLifted),
                    _ => None,
                };
                if let Some(shown) = shown {
                    toast.update(|t| t.show(shown));
                }
                // `account` (M2 Task 18): the profile, filled in here
                // instead of by the server; a guest gets a made-up name.
                if social.account {
                    if account.with_untracked(Option::is_none) {
                        account.set(Some(Account {
                            name: crate::debug::ACCOUNT_NAME.to_string(),
                            login: crate::debug::ACCOUNT_LOGIN.to_string(),
                        }));
                    }
                    profile_state.reset(scene::reduced_motion());
                    profile_state
                        .rows
                        .set(crate::ui::profile::Rows::Loaded(social.hidden_rows()));
                    if let Some(tab) = social.tab {
                        profile_state.tab.set(tab);
                    }
                    if let Some(understood) = social.delete {
                        profile_state
                            .step
                            .set(DeleteStep::Confirming { understood });
                    }
                    let query = window().location().search().unwrap_or_default();
                    if let Some(mine) = crate::debug::reports_demo(&query, unix_now()) {
                        my_reports.reports.set(mine);
                    }
                    load_outline();
                    // A made-up account gets no `Progress` from the server.
                    progress_seen.set(true);
                    profile_open.set(true);
                }
            };
            set_timeout(open, std::time::Duration::from_millis(700));
        };
        set_timeout(step, std::time::Duration::from_millis(400));
    };
    // `?moderation=` (debug.rs): the panel with made-up reports, the window
    // that waits for it, or the account menu with its entry.
    #[cfg(debug_assertions)]
    let moderation_demo = move || {
        let query = window().location().search().unwrap_or_default();
        let Some(demo) = crate::debug::moderation_demo(&query, unix_now()) else {
            return;
        };
        let show = move || {
            if account.with_untracked(Option::is_none) {
                account.set(Some(Account {
                    name: crate::debug::ACCOUNT_NAME.to_string(),
                    login: crate::debug::ACCOUNT_LOGIN.to_string(),
                }));
            }
            mod_panel.play_with(demo.role);
            load_outline();
            match demo.shown {
                // The panel makes up its own reports (`panel.rs`).
                ModerationShown::Panel(_) => mod_panel.press(),
                ModerationShown::Loading {
                    window,
                    unsent: waits,
                } => {
                    unsent.set(waits);
                    mod_panel.show(window);
                }
                ModerationShown::Menu => {
                    profile_state.reset(scene::reduced_motion());
                    profile_state
                        .rows
                        .set(crate::ui::profile::Rows::Loaded(Vec::new()));
                    progress_seen.set(true);
                    profile_open.set(true);
                }
            }
        };
        set_timeout(show, std::time::Duration::from_millis(400));
    };
    // `?question=` (debug.rs): a made-up question already answered, and its
    // report.
    #[cfg(debug_assertions)]
    let question_demo = move || {
        let query = window().location().search().unwrap_or_default();
        let Some(demo) = crate::debug::question_demo(&query, lang.get_untracked()) else {
            return;
        };
        // After the server's own `ChatAccess`: a guest has no button.
        let show = move || {
            gate.update(|g| g.on_access(ChatAccess::Open));
            question_notes.set(demo.notes);
            match demo.play {
                QuestionPlay::Lesson(made_up, play) => {
                    let opened = if play.is_review() {
                        Lessons::Review(Box::new(master_head(&made_up)))
                    } else {
                        Lessons::Ide(1)
                    };
                    lesson.set(Load::Ready(Rc::new(*made_up)));
                    chapter_play.set(Some(*play));
                    lessons.set(Some(opened));
                }
                QuestionPlay::Fight(info, play) => {
                    // The battle waits for an outline; an empty one will do.
                    outline.set(Load::Ready(Rc::new(Outline {
                        version: 0,
                        tracks: Vec::new(),
                    })));
                    battle_play.set(Some(*play));
                    lessons.set(Some(Lessons::Battle(info)));
                }
            }
        };
        set_timeout(show, std::time::Duration::from_millis(400));
    };
    // `?group=` (debug/group.rs): a made-up arena with its groups, and a
    // window of them.
    #[cfg(debug_assertions)]
    let group_demo = move || {
        let query = window().location().search().unwrap_or_default();
        let loading = crate::debug::group_loading(&query);
        let Some(demo) = crate::debug::group::demo(&query) else {
            return;
        };
        let show = move || {
            outline.set(Load::Ready(Rc::new(demo.outline)));
            if let Some((info, play)) = demo.rules {
                battle_from.set_value(BattleFrom::Mark);
                battle_play.set(Some(*play));
                lessons.set(Some(Lessons::Battle(info)));
            }
            // Before the groups, which find this window there and download
            // nothing. They open `Lessons::Group`, which takes the keys.
            if let Some((window, waits)) = loading {
                unsent.set(waits);
                group_panel.show(window);
            }
            groups.set(demo.groups);
            if let Some(notice) = demo.notice {
                tell_group(notice);
            }
        };
        set_timeout(show, std::time::Duration::from_millis(400));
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
            moderation_demo();
            question_demo();
            // `?sanction=` (debug.rs): a made-up mute, or the account button
            // of a banned guest, after the server's own `ChatAccess`.
            let query = window().location().search().unwrap_or_default();
            if let Some(shown) = crate::debug::sanction_demo(&query, unix_now()) {
                let open = move || match shown {
                    SanctionDemo::Mute { sanction, why } => {
                        gate.update(|g| {
                            g.on_access(ChatAccess::Muted {
                                until: sanction.ends_at,
                            });
                        });
                        mute.set(Some(sanction));
                        if let Some(mine) = crate::debug::appeal_demo(&query, unix_now()) {
                            appeals.appeals.set(mine);
                        }
                        chat_log.update(|log| log.set_open(true));
                        if why {
                            sanction_window.set(Some(SanctionWindow::Mute));
                        }
                    }
                    SanctionDemo::Account { sanction, open } => {
                        ban.set(Ban::Told(sanction));
                        if open {
                            sanction_window.set(Some(SanctionWindow::Account));
                        }
                    }
                };
                set_timeout(open, std::time::Duration::from_millis(400));
            }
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
                if let Some(shop) = shop.filter(|shop| shop.shelf.has_place()) {
                    benches.update(|benches| add_bench(benches, shop.track));
                }
                // The names of the islands, as `open_build` does. The panel
                // makes up the rest of its state (`project.rs`).
                if let Some((window, waits)) = crate::debug::project_loading(&query) {
                    load_outline();
                    lessons.set(Some(Lessons::Build));
                    unsent.set(waits);
                    project_panel.show(window);
                } else if start.is_some() {
                    load_outline();
                    lessons.set(Some(Lessons::Build));
                    project_panel.open_demo();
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
        old_terms.set_value(screen.with_untracked(|now| *now == Screen::Terms));
        screen.set(Screen::Plaza);
        // A new privacy policy is told once (ADR 049, `policy.rs`). An
        // account that visits as a guest hears of it when it plays again.
        let visits = old_terms.get_value() || ban.with_untracked(Ban::is_banned);
        if !visits
            && !policy_known.get_value()
            && policy::news(account.with_untracked(Option::is_some))
        {
            tell(Progressed::PolicyChanged);
        }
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
        ban.set(Ban::None);
        mute.set(me.mute.clone());
        mod_panel.signed_in(me);
        project_panel.signed_in(&me.login);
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
        ask_bench(ContentTrack::Python, chosen);
        if let Some(mine) = track.get_untracked() {
            ask_bench(mine, chosen);
        }
        load_build();
    };

    // What `/me` says of the player's appeals and reports. `read` is
    // `ask_news` from before it was asked: the answer to an old question does
    // not bring back a mark that was read meanwhile.
    let heard = move |me: &Me, read: u32| {
        appeals
            .appeals
            .update(|mine| mine.signed_in(&me.login, me.appeals.clone()));
        my_reports
            .reports
            .update(|mine| mine.news_came(&me.login, read, me.reports_news));
        profile_state
            .download
            .update(|download| download.signed_in(&me.login));
        // A sanction that ended before its time, by the player's own appeal.
        if appeals.appeals.try_update(Appeals::take_lifted) == Some(true) {
            toast.update(|t| t.show(Toast::SanctionLifted));
        }
    };
    // `sanction` is over. Says whether `/me` has to be asked why.
    let sanction_ended = move |sanction: i64| {
        let ended = appeals.appeals.try_update(|a| a.ended(sanction));
        if ended == Some(Ended::Lifted) {
            toast.update(|t| t.show(Toast::SanctionLifted));
        }
        ended == Some(Ended::Ask)
    };
    // Asks `/me` again for those two, with the game going on. A new look
    // stops the one before.
    let looks = StoredValue::new(0_u32);
    let look_me = move || {
        looks.update_value(|look| *look += 1);
        let look = looks.get_value();
        let still = move || looks.get_value() == look;
        let read = my_reports.reports.with_untracked(|mine| mine.ask_news());
        spawn_local(async move {
            let base = api::api_base(SERVER_URL);
            if let Some(MeAnswer::SignedIn(me)) = ask_me(&base, still, |_| {}).await {
                heard(&me, read);
            }
        });
    };

    // Asks `GET /me` until it answers, and follows the answer (`start.rs`).
    // On the ban screen it goes on asking, for the ban's end.
    let ask_who = move || {
        asking.update_value(|round| *round += 1);
        let round = asking.get_value();
        let still = move || asking.get_value() == round;
        let show = move |next: Screen| {
            // The same screen is not built again: the player may have
            // ticked a box or opened a question on it.
            if screen.with_untracked(|now| *now != next) {
                screen.set(next);
            }
        };
        // Book ch. 17 (async): the request runs in the background; the
        // plaza keeps drawing while it waits.
        spawn_local(async move {
            loop {
                let failed = |error: ApiError| {
                    silent.set(true);
                    let failed = Err(error);
                    let now = screen.get_untracked();
                    if let Step::Show(next) = next_step(&failed, &now, false) {
                        show(next);
                    }
                };
                let base = api::api_base(SERVER_URL);
                let read = my_reports.reports.with_untracked(|mine| mine.ask_news());
                let Some(answer) = ask_me(&base, still, failed).await else {
                    return;
                };
                // The account is being deleted, or the player reads the
                // question: nothing changes under it.
                if delete_banned.step.get_untracked().asking() {
                    sleep_ms(ask_again_ms(0, 0)).await;
                    if still() {
                        continue;
                    }
                    return;
                }
                silent.set(false);
                answered.set_value(true);
                let was_banned = ban.with_untracked(Ban::is_banned);
                let mut again = None;
                match &answer {
                    MeAnswer::SignedOut {
                        login_available: available,
                    } => {
                        login_available.set(*available);
                        ban.set(Ban::None);
                        if was_banned {
                            notice.set(Some(Notice::Expired));
                        }
                    }
                    MeAnswer::SignedIn(me) => {
                        // The language picked on the entry screen came
                        // through the login.
                        if let (Some(chosen), false) = (me.lang(), was_banned) {
                            lang.set(chosen);
                        }
                        heard(me, read);
                        let old = ban.with_untracked(|ban| ban.told().map(|ban| ban.id));
                        let news = me.ban.clone().map_or(Ban::None, Ban::Told);
                        let now = news.told().map(|ban| ban.id);
                        if let Some(old) = old
                            && now != Some(old)
                        {
                            // This answer has the appeals too: if they do
                            // not say why yet, the next one does.
                            sanction_ended(old);
                        }
                        // The screen stays under the player's hands. `/me` is
                        // asked again when the form closes.
                        if appeals.appeals.with_untracked(|a| a.holds_ban(old, now)) {
                            kept_ban.set(old);
                            return;
                        }
                        again = news.told().map(|b| ask_again_ms(b.ends_at, unix_now()));
                        if ban.with_untracked(|old| *old != news) {
                            ban.set(news);
                        }
                    }
                }
                let now = screen.get_untracked();
                let wanted = wants_guest.get_untracked();
                wants_guest.set(false);
                match next_step(&Ok(answer), &now, wanted) {
                    Step::Join(me) => return play_as(&me),
                    Step::Guest => return play(lang.get_untracked()),
                    Step::Show(next) => show(next),
                }
                // Only the ban screen has something to wait for.
                let Some(ms) = again else {
                    return;
                };
                sleep_ms(ms).await;
                if !still() {
                    return;
                }
            }
        });
    };

    // The form of a ban that is over closed: into the game, or to the ban
    // that came after it.
    Effect::new(move |_| {
        let Some(ban) = kept_ban.get() else {
            return;
        };
        if !appeals.appeals.with(|a| a.is_open(ban)) {
            kept_ban.set(None);
            ask_who();
        }
    });

    // An appeal was sent, or refused in a way `/me` explains. The ban screen
    // follows the whole answer, since the ban may be over.
    let on_appeal = Callback::new(move |()| {
        if screen.get_untracked() == Screen::Ban {
            ask_who();
        } else {
            look_me();
        }
    });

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
                // A sign touched: its card, which joins nothing by itself.
                on_sign: Callback::new(move |group: GroupId| {
                    if lessons.with_untracked(Option::is_none) && !replaced.get_untracked() {
                        pop.set(None);
                        groups.update(|g| g.show_sign(group));
                    }
                }),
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
                // As if connected: the place panel then shows the count.
                set_status.set(ConnStatus::Connected {
                    protocol: lambdaria_shared::protocol::PROTOCOL_VERSION,
                });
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
                    // `?group=` brings its own.
                    if crate::debug::group::demo(&window().location().search().unwrap_or_default())
                        .is_none()
                    {
                        load_outline();
                    }
                }
                moderation_demo();
                question_demo();
                group_demo();
                return;
            }
            // `?sanction=ban` in a debug build: a made-up ban, no server.
            #[cfg(debug_assertions)]
            if let Some(made_up) = crate::debug::ban_demo(
                &window().location().search().unwrap_or_default(),
                unix_now(),
            ) {
                let query = window().location().search().unwrap_or_default();
                if let Some(mine) = crate::debug::appeal_demo(&query, unix_now()) {
                    appeals.appeals.set(mine);
                }
                silent.set(made_up == Ban::Untold);
                ban.set(made_up);
                screen.set(Screen::Ban);
                return;
            }
            // `?rename=form`: the form for a new name, no server.
            #[cfg(debug_assertions)]
            if let Some((me, form)) =
                crate::debug::rename_demo(&window().location().search().unwrap_or_default())
            {
                rename.set(form);
                screen.set(Screen::Rename(me));
                return;
            }
            // `?look=first`: the appearance editor, no server.
            #[cfg(debug_assertions)]
            if let Some((first, edit)) = crate::debug::look_demo(
                &window().location().search().unwrap_or_default(),
                scene::reduced_motion(),
            ) {
                if let Some((me, editing)) = first {
                    first_look.set(edit);
                    first_editing.set(editing);
                    screen.set(Screen::FirstLogin(me));
                    return;
                }
                screen.set(Screen::Plaza);
                set_status.set(ConnStatus::Connected {
                    protocol: lambdaria_shared::protocol::PROTOCOL_VERSION,
                });
                account.set(Some(Account {
                    name: crate::debug::ACCOUNT_NAME.to_string(),
                    login: crate::debug::ACCOUNT_LOGIN.to_string(),
                }));
                profile_state.look.set(edit);
                profile_state.tab.set(crate::ui::profile::ProfileTab::Look);
                profile_open.set(true);
                return;
            }
            // `?terms=form`: the screen of the new terms, no server.
            #[cfg(debug_assertions)]
            if let Some((form, step)) =
                crate::debug::terms_demo(&window().location().search().unwrap_or_default())
            {
                terms.set(form);
                delete_banned.step.set(step);
                screen.set(Screen::Terms);
                return;
            }
            // `?start=connecting`: the server that never answers.
            #[cfg(debug_assertions)]
            if crate::debug::stays_connecting(&window().location().search().unwrap_or_default()) {
                return;
            }
            ask_who();
            set_timeout(
                move || {
                    if screen.get_untracked() == Screen::Loading {
                        silent.set(true);
                        screen.set(Screen::Entry);
                    }
                },
                std::time::Duration::from_millis(u64::from(FIRST_ANSWER_MS)),
            );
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
    // Where the focus goes when a report dialog asked for from the keyboard
    // closes: the actions button of the reported line. The menu itself is
    // gone by then, and a card opens from the canvas, which takes no focus.
    let report_from = StoredValue::new_local(None::<HtmlElement>);
    let act = move |action: Action| {
        let Some(open) = pop.get_untracked() else {
            return;
        };
        // Before the menu closes, while its line is still marked. Asked for
        // with the mouse, nothing: Enter goes on opening the chat.
        report_from.set_value(
            document()
                .active_element()
                .filter(shows_focus)
                .and_then(|_| {
                    document()
                        .query_selector(".chat-list li.sel .more")
                        .ok()
                        .flatten()
                })
                .and_then(|el| el.dyn_into().ok()),
        );
        // While the card is still what it was.
        let repo =
            safety.with_untracked(|s| card_build.with_untracked(|c| reported_link(&open, s, c)));
        let is_guest = guest.get_untracked();
        let mut sent = (Vec::new(), None);
        safety.update(|s| {
            card_build.update(|c| sent = pressed(s, c, &open, action, is_guest));
        });
        pop.set(None);
        let (toasts, msg) = sent;
        notify(toasts);
        if let Some(msg) = msg {
            send_chat.run(msg);
            return;
        }
        let (id, name, quote) = match open {
            Pop::Card(picked) => (picked.id, picked.name, None),
            Pop::Menu(line) => (line.id, line.name, Some(line.quote)),
        };
        report.set(Some(ReportForm::new(ReportTarget {
            id,
            name,
            msg: quote,
            repo,
        })));
    };
    let on_action = Callback::new(act);
    // Leaving the account (sign out, delete, or a session found ended):
    // a fresh page on the entry screen, with the notice, in this language.
    // A ban too, on the ban screen: nothing of the account stays behind it.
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
    let on_sign_in = Callback::new(move |()| {
        // A banned player has an account already: a sign-in would only come
        // back to its ban.
        if ban.with_untracked(Ban::is_banned) {
            on_leave.run(Notice::Banned);
        } else if old_terms.get_value() {
            // Signed in already: a fresh page asks for the terms again.
            let _ = window().location().reload();
        } else {
            go_sign_in(lang.get_untracked());
        }
    });
    // The ban landed on this open page.
    Effect::new(move |_| {
        if status.with(|s| *s == ConnStatus::Banned) {
            on_leave.run(Notice::Banned);
        }
    });
    // The page has to start over, but not over something that a moderator is
    // writing: then it waits until the text is sent, copied or thrown away.
    let start_over = RwSignal::new(false);
    Effect::new(move |_| {
        if start_over.get() && !mod_panel.holds_writing() {
            let _ = window().location().reload();
        }
    });
    // The room takes this player for somebody else than the page does: ask
    // who is right, and start over on a fresh page.
    Effect::new(move |_| {
        let Some(access) = access_told.get() else {
            return;
        };
        let signed_in = account.with_untracked(Option::is_some);
        if !is_someone_else(signed_in, access) {
            return;
        }
        let still = move || access_told.get_untracked() == Some(access);
        spawn_local(async move {
            let base = api::api_base(SERVER_URL);
            let Some(MeAnswer::SignedIn(me)) = ask_me(&base, still, |_| {}).await else {
                return;
            };
            if signed_in && me.ban.is_some() {
                on_leave.run(Notice::Banned);
            } else if starts_over(signed_in, &me) {
                start_over.set(true);
            }
        });
    });
    // Your mute, by its end: the server says only when it is over, so the
    // rule and the message come from `/me`.
    let muted_until = Memo::new(move |_| {
        gate.with(|g| match g.field(0) {
            Field::Muted { until } => Some(until),
            _ => None,
        })
    });
    // The mute the window is about. A memo, so the same one does not build
    // the window again under the player's hands.
    let shown_mute = Memo::new(move |_| kept_mute.get().or_else(|| mute.get()));
    let mute_window_open = move || sanction_window.get_untracked() == Some(SanctionWindow::Mute);
    let shut_mute_window = move || {
        // The focus goes on in the chat. The form may be gone already, and the
        // focus with it, so where it is now says nothing.
        focus_the_chat();
        sanction_window.set(None);
    };
    let close_why = move || {
        // Without a mute, the window can only be about one that was kept.
        let Some(over) = mute.get_untracked() else {
            return;
        };
        if sanction_ended(over.id) {
            look_me();
        }
        if mute_window_open() && kept_mute.with_untracked(Option::is_none) {
            // Kept first: `shown_mute` then never goes through `None`.
            if appeals.appeals.with_untracked(|a| a.is_open(over.id)) {
                kept_mute.set(Some(over));
            } else {
                shut_mute_window();
            }
        }
        mute.set(None);
    };
    // The window of a kept mute closes with its form, unless there is an
    // answer to read. However the window closed, the mute goes with it.
    Effect::new(move |_| {
        let Some(id) = kept_mute.with(|kept| kept.as_ref().map(|mute| mute.id)) else {
            return;
        };
        if sanction_window.get() != Some(SanctionWindow::Mute) {
            kept_mute.set(None);
        } else if appeals.appeals.with(|a| a.is_done(id)) {
            shut_mute_window();
        }
    });
    Effect::new(move |_| {
        let Some(end) = muted_until.get() else {
            // Over: nothing is left to explain.
            close_why();
            return;
        };
        // Known since the page opened, or from the last time.
        if mute.with_untracked(|m| m.as_ref().is_some_and(|m| m.ends_at == end)) {
            return;
        }
        // Another one: the old reason is not shown for it.
        close_why();
        let still = move || muted_until.get_untracked() == Some(end);
        let read = my_reports.reports.with_untracked(|mine| mine.ask_news());
        spawn_local(async move {
            let base = api::api_base(SERVER_URL);
            if let Some(MeAnswer::SignedIn(me)) = ask_me(&base, still, |_| {}).await {
                heard(&me, read);
                mute.set(me.mute);
            }
        });
    });
    // The dock panel's buttons. "Set sail" only asks: the server moves you
    // with a `Welcome`, or answers `SailRefused`.
    let dock_state = DockState {
        outline,
        study,
        visited,
        refusal: sail_refusal,
        waiting: sail_waiting,
        theme: look.into(),
        whole: RwSignal::new(false),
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
    // The report goes out; its answer (or the lack of one in time) gives the
    // notice.
    let on_report = Callback::new(move |form: ReportForm| {
        let Some(msgs) = take_report(safety, report, &form, page_now_ms()) else {
            return;
        };
        // Book ch. 13 (iterators): `all` stops at the first that fails.
        if !msgs.into_iter().all(|msg| send_chat.run(msg)) {
            safety.update(Safety::on_connection_lost);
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
    let open_profile = Callback::new(move |()| {
        pop.set(None);
        profile_state.reset(scene::reduced_motion());
        profile_open.set(true);
        load_rows(profile_state, on_leave);
        // Whether a report was answered since the page opened.
        look_me();
        // This menu is the way back to the moderation panel.
        mod_panel.look_again();
        // The path needs the islands of the track.
        if !matches!(outline.get_untracked(), Load::Ready(_)) {
            load_outline();
        }
    });
    // Closed by the player: the focus goes back to the button it came from.
    let close_profile = Callback::new(move |()| {
        profile_open.set(false);
        if let Some(button) = account_button.get_untracked() {
            let _ = button.focus();
        }
    });
    let open_moderation = Callback::new(move |()| {
        pop.set(None);
        profile_open.set(false);
        // For the names of the islands.
        if !matches!(outline.get_untracked(), Load::Ready(_)) {
            load_outline();
        }
        mod_panel.press();
    });
    let on_undone = Callback::new(move |done: Toast| toast.update(|t| t.show(done)));

    // Where the focus goes when the lessons or the backpack closes, as for a
    // report: the button that opened it from the keyboard. It stays while one
    // window leads to another (the backpack to a review).
    let lessons_from = StoredValue::new_local(None::<HtmlElement>);
    let keep_opener = move || {
        if lessons.with_untracked(Option::is_none) {
            let opener = document().active_element().filter(shows_focus);
            lessons_from.set_value(opener.and_then(|el| el.dyn_into().ok()));
        }
    };
    Effect::new(move |was_open: Option<bool>| {
        let open = lessons.with(Option::is_some);
        if was_open == Some(true) && !open {
            // On the next frame the window is gone, and with it the focus.
            request_animation_frame(move || {
                let opener = lessons_from.try_update_value(Option::take).flatten();
                if let Some(el) = opener.filter(|el| el.is_connected() && focus_is_lost()) {
                    let _ = el.focus();
                    // Closed with the mouse: Enter must open the chat, not
                    // press this button again.
                    if !shows_focus(&el) {
                        let _ = el.blur();
                    }
                }
            });
        }
        open
    });
    let open_catalog = move || {
        keep_opener();
        pop.set(None);
        profile_open.set(false);
        lessons.set(Some(Lessons::Catalog));
        load_outline();
    };
    // The backpack (M3 Task 18) on `tab`: it needs the outline (masters
    // and islands) and the technique names.
    let open_backpack = move |tab: Tab| {
        keep_opener();
        pop.set(None);
        profile_open.set(false);
        lessons.set(Some(Lessons::Backpack(tab)));
        if !matches!(outline.get_untracked(), Load::Ready(_)) {
            load_outline();
        }
        load_techniques();
    };
    // Build mode's panel (M4.5 Task 10), on the Project tab.
    let open_build = move || {
        pop.set(None);
        profile_open.set(false);
        lessons.set(Some(Lessons::Build));
        project_panel.press();
        load_build();
        // The names of the islands the stages go with.
        if !matches!(outline.get_untracked(), Load::Ready(_)) {
            load_outline();
        }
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
    // Ends the chapter, the review or the fight on the screen, here and on
    // the server.
    let leave_study = move || {
        // Closing the IDE drops the chapter on the server too.
        if let Some(msg) = chapter_play.with_untracked(|p| p.as_ref().and_then(ChapterPlay::leave))
        {
            send_study.run(msg);
        }
        chapter_play.set(None);
        // Closing the battle leaves the fight on the server.
        leave_fight();
        battle_play.set(None);
    };
    let close_lessons = Callback::new(move |()| {
        // From the question to the lobby, or out of the window: the group
        // says which, and stays (M8 Task 8).
        if lessons.with_untracked(|l| matches!(l, Some(Lessons::Group))) {
            groups.update(Groups::close);
            return;
        }
        leave_study();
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
        keep_opener();
        lessons.set(Some(Lessons::Battle(Box::new(info))));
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
            // In a group, a fight alone would take the player out of it
            // without a word: the mark shows the group instead.
            let mut in_group = false;
            groups.update(|g| in_group = g.show_lobby());
            if !in_group {
                start_battle(boss, BattleFrom::Mark, None);
            }
        }
    });
    // "Review" in the catalog and in the backpack.
    let review_master = Callback::new(move |id: MasterId| {
        let head = outline.with_untracked(|o| match o {
            Load::Ready(o) => find_master(o, &id).cloned(),
            _ => None,
        });
        if let Some(head) = head {
            start_review(head);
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
        review: review_master,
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
        // Only a fight opened on the arena's mark has it (`lessons_view`).
        group: None,
    };
    // "Fight with others" under the rules (M8 Task 8). The fight that waits
    // stays until the server opens the group, which ends it.
    let group_entry = GroupEntry {
        open: Callback::new(move |()| {
            if let Some(boss) = battle_play.with_untracked(|p| p.as_ref().map(|p| p.boss().clone()))
            {
                request(groups, send_study, &|g| g.open(&boss));
            }
        }),
        opening: Signal::derive(move || groups.with(Groups::opening)),
    };
    // What the groups say is open decides the window. It takes the place of
    // any other one: to get into a group is to stop studying alone.
    let group_open = Memo::new(move |_| groups.with(|g| g.screen().is_some()));
    Effect::new(move |_| {
        let open = group_open.get();
        let shown = lessons.with_untracked(|l| matches!(l, Some(Lessons::Group)));
        if open && !shown {
            keep_opener();
            pop.set(None);
            profile_open.set(false);
            map_open.set(false);
            if groups.with_untracked(|g| g.lobby().is_some()) {
                // The server ended it when it let the player in.
                chapter_play.set(None);
                battle_play.set(None);
            } else {
                leave_study();
            }
            lessons.set(Some(Lessons::Group));
            // The names of the bosses.
            if !matches!(outline.get_untracked(), Load::Ready(_)) {
                load_outline();
            }
        } else if !open && shown {
            lessons.set(None);
        }
    });
    // Another window took its place, by a key or by the server: the groups
    // hear of it, or this one would not open again.
    Effect::new(move |was_shown: Option<bool>| {
        let shown = lessons.with(|l| matches!(l, Some(Lessons::Group)));
        if was_shown == Some(true) && !shown {
            groups.update(Groups::hide);
        }
        shown
    });
    // The scene draws the signs over the leaders. It only keeps the list for
    // its next frame, so one that is the same as before costs nothing there.
    Effect::new(move |_| {
        let (l, theme) = (lang.get(), look.get());
        let signs = groups.with(Groups::signs);
        // Book ch. 13 (iterators): each sign of the server becomes one with
        // the words to draw.
        let drawn = signs.iter().map(|sign| {
            let (whose, how) = sign_text(l, sign);
            GroupSign {
                group: sign.group,
                leader: sign.leader,
                state: sign.state,
                own: sign.own,
                whose,
                how,
            }
        });
        let drawn = drawn.collect();
        scene_slot.with_value(|scene| {
            if let Some(scene) = scene {
                scene.set_signs(theme, drawn);
            }
        });
    });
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
        review: review_master,
        retry: Callback::new(move |()| {
            load_outline();
            techniques.set(Load::Loading);
            load_techniques();
        }),
    };
    // A notice's button.
    let on_notice = Callback::new(move |action: NoticeAction| match action {
        NoticeAction::OpenBackpack => open_backpack(Tab::Techniques),
        NoticeAction::OpenLessons => open_catalog(),
        NoticeAction::SignIn => on_sign_in.run(()),
        // As the links do; `on_hash` below opens the page.
        NoticeAction::ReadPolicy => {
            let _ = window().location().set_hash("privacy");
        }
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
    // Closed by the player: the focus goes back to the button it came from.
    let close_sanction = Callback::new(move |()| {
        let Some(open) = sanction_window.get_untracked() else {
            return;
        };
        // An appeal on its way: the player has to read the answer.
        if open == SanctionWindow::Mute && !appeals.close() {
            return;
        }
        sanction_window.set(None);
        let from = match open {
            SanctionWindow::Mute => ".chat .lock button",
            SanctionWindow::Account => ".acct",
        };
        let button = document().query_selector(from).ok().flatten();
        match button.and_then(|el| el.dyn_into::<HtmlElement>().ok()) {
            Some(button) => {
                let _ = button.focus();
            }
            // The mute ended meanwhile, and its button went with it.
            None => focus_the_chat(),
        }
    });
    let mute_over = Signal::derive(move || kept_mute.with(Option::is_some));
    let sanction_view = move || {
        Some(match sanction_window.get()? {
            SanctionWindow::Mute => {
                // Book ch. 6 (`?`): without its reason there is no window.
                let mute = shown_mute.get()?;
                view! {
                    <MuteDialog lang=lang mute=mute over=mute_over appeals=appeals
                        on_appeal=on_appeal on_close=close_sanction />
                }
                .into_any()
            }
            SanctionWindow::Account => view! {
                <BannedAccount lang=lang on_close=close_sanction
                    on_ban=Callback::new(move |()| on_leave.run(Notice::Banned)) />
            }
            .into_any(),
        })
    };
    // Closing the whole map gives the focus back to the button that opened
    // it, in the minimap.
    let close_map = Callback::new(move |()| {
        map_open.set(false);
        request_animation_frame(focus_expand);
    });
    let moderating = Memo::new(move |_| mod_panel.is_open());
    let question_open = Memo::new(move |_| question_notes.with(QuestionNotes::is_open));
    // What is over the game now; the rules are in `over.rs`.
    let at_sea = Memo::new(move |_| hud.with(|h| h.crossing.is_some()));
    let over = Memo::new(move |_| Over {
        other_screen: screen.get() != Screen::Plaza,
        replaced: replaced.get(),
        at_sea: at_sea.get(),
        dock: dock_open.get(),
        profile: profile_open.get(),
        lessons: lessons.with(Option::is_some),
        card: pop.with(Option::is_some),
        report: report.with(Option::is_some) || question_open.get(),
        legal: legal.with(Option::is_some),
        sanction: sanction_window.with(Option::is_some),
        moderation: moderating.get(),
        first_look: first_editing.get(),
    });
    // A window over the dock closed: the focus goes on in the dock, once
    // that window has left the page.
    let dock_in_front = Memo::new(move |_| over.get().dock_in_front());
    Effect::new(move |_| {
        if dock_in_front.get() {
            request_animation_frame(focus_dock);
        }
    });
    // Esc closes the legal page first, then a sanction's window, then the
    // editor of the first sign-in, then the whole map, then the dock;
    // otherwise the moderation panel (one step of it), the card, the menu, the
    // dialog and the profile (or its delete question).
    let on_esc = window_event_listener(leptos::ev::keydown, move |e| {
        if e.key() != "Escape" {
            // L opens the catalog while playing with nothing else open.
            if over.get_untracked().frees_letters(map_open.get_untracked()) {
                match window_key(&e) {
                    KeyIntent::OpenLessons => open_catalog(),
                    KeyIntent::OpenBackpack => open_backpack(Tab::Techniques),
                    KeyIntent::OpenProject if build_entry.get_untracked() => open_build(),
                    _ => {}
                }
            }
            return;
        }
        match over.get_untracked().esc(map_open.get_untracked()) {
            Esc::Legal => return close_legal(),
            Esc::Sanction => {
                // The form of the appeal is one step inside the mute's window.
                let writing = sanction_window.get_untracked() == Some(SanctionWindow::Mute)
                    && shown_mute.with_untracked(|mute| {
                        mute.as_ref().is_some_and(|mute| {
                            appeals.appeals.with_untracked(|a| a.is_open(mute.id))
                        })
                    });
                if writing {
                    appeals.close();
                } else {
                    close_sanction.run(());
                }
                return;
            }
            // The card gives the focus back to "Customize".
            Esc::FirstLook => return first_editing.set(false),
            Esc::Map => return close_map.run(()),
            Esc::Dock => {
                if !dock_state.step_back() {
                    dock_actions.close.run(());
                }
                return;
            }
            Esc::Rest => {}
        }
        // It stands over the lesson or the fight, which stay open.
        if question_open.get_untracked() {
            questions.close();
            return;
        }
        if moderating.get_untracked() {
            mod_panel.escape();
            return;
        }
        // An open exercise or download card closes before its panel.
        if project_panel.is_open_now() {
            project_panel.escape();
            return;
        }
        // Closing the window that waits for a group's program leaves the
        // group as it is.
        if group_panel.waits_now() {
            group_panel.cancel();
            return;
        }
        if lessons.with_untracked(Option::is_some) {
            close_lessons.run(());
            return;
        }
        pop.set(None);
        report.set(None);
        if !profile_open.get_untracked() {
            return;
        }
        match profile_state.step.get_untracked() {
            DeleteStep::Idle => {
                // "My reports" goes back to the profile first.
                if !my_reports.close() {
                    close_profile.run(());
                }
            }
            DeleteStep::Confirming { .. } => profile_state.back_from_delete(),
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
    // The HUD's buttons and the player card both ask the scene, whose gate
    // keeps the pause between two gestures. Whether this one went out.
    let gesture_now = move |gesture: Gesture| {
        // Book ch. 6 (Option): no scene yet, nothing goes out.
        scene_slot.with_value(|slot| slot.as_ref().is_some_and(|scene| scene.gesture(gesture)))
    };
    let (wave_off, on_wave) = card_wave(hud, gesture_now);
    let size = RwSignal::new(window_size());
    // The card has a low window for itself, over the chat.
    let covered = Memo::new(move |_| pop.with(|p| card_alone(p.as_ref(), size.get().1)));
    Effect::new(move |_| {
        let covered = covered.get();
        chat_log.update(|log| log.set_covered(covered));
    });
    // The chat asked for wins over the card that hides it.
    let on_ask_chat = Callback::new(move |()| {
        if covered.get_untracked() {
            pop.set(None);
        }
    });
    let on_resize = window_event_listener(leptos::ev::resize, move |_| {
        size.set(window_size());
        // The keyboard of a phone may be what made the window low: the
        // field being written in stays, and the card beside it goes.
        if has_focus() {
            on_ask_chat.run(());
        }
    });
    on_cleanup(move || on_resize.remove());
    // Where the card lies, once drawn: the notices keep out of it.
    let card_box = RwSignal::new(None::<Anchor>);
    let on_placed = Callback::new(move |at: Anchor| card_box.set(Some(at)));
    // Book ch. 6 (match): the card or the menu, each with the actions it
    // offers as you see that player now (`Signal::derive` follows the
    // server's `Hidden` and the chat access).
    let pop_view = move || {
        let open = pop.get()?;
        let wide = is_wide();
        let view = match open {
            Pop::Card(picked) => {
                let id = picked.id;
                let look = look_watch.open_card(id, picked.look);
                // The scene draws the portrait: it holds the characters.
                let portrait: DrawPortrait = Rc::new(move |canvas, look, size, zoom| {
                    scene_slot.with_value(|scene| {
                        if let Some(scene) = scene {
                            scene.draw_portrait(canvas, look, size, zoom);
                        }
                    });
                });
                let model = Signal::derive(move || {
                    safety.with(|s| card_build.with(|c| open_card(guest.get(), s, c, id)))
                });
                let profile = Signal::derive(move || card_build.with(|c| c.of(id).cloned()));
                view! {
                    <PlayerCard lang=lang picked=picked place=minimap_place model=model wide=wide
                        portrait=portrait look=look size=size on_placed=on_placed wave_off=wave_off
                        on_wave=on_wave
                        on_action=on_action on_sign_in=on_sign_in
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
    // Rebuilt only when the dialog opens or closes, not on each key: a memo
    // tells its readers only when its value changes.
    let report_open = Memo::new(move |_| report.with(Option::is_some));
    let report_view = move || {
        report_open.get().then(|| {
            // Closed, the focus goes back to where the dialog was asked for.
            on_cleanup(move || {
                report_from.try_update_value(|from| {
                    if let Some(el) = from.take() {
                        if !el.is_connected() {
                            // Its line went while the dialog was open.
                            focus_the_chat();
                            return;
                        }
                        let _ = el.focus();
                        // Closed with the mouse, the button would hold the
                        // focus unseen and take the next Enter for itself.
                        if !shows_focus(&el) {
                            let _ = el.blur();
                        }
                    }
                });
            });
            view! {
                <ReportDialog lang=lang form=report now=unix_now() on_send=on_report />
            }
        })
    };
    let question_view = move || {
        question_open
            .get()
            .then(|| view! { <QuestionDialog lang=lang desk=questions /> })
    };
    // The HUD button of an account. A banned player who plays as a guest has
    // one as well, for the way back to the ban.
    let account_view = move || {
        if ban.with(Ban::is_banned) {
            let open =
                Signal::derive(move || sanction_window.get() == Some(SanctionWindow::Account));
            let on_open =
                Callback::new(move |()| sanction_window.set(Some(SanctionWindow::Account)));
            return view! {
                <AccountButton lang=lang name=String::new() open=open on_open=on_open
                    button=account_button />
            }
            .into_any();
        }
        let open = Signal::derive(move || profile_open.get());
        view! {
            <AccountMenu lang=lang account=account open=open on_open=open_profile
                button=account_button news=Signal::derive(move || my_reports.news()) />
        }
        .into_any()
    };
    // How far the account's track is, once both the outline and the
    // progress are here.
    let path = Signal::derive(move || {
        let track = track.get()?;
        // Book ch. 13 (closures): `then` runs its closure only on `true`, so
        // the progress is `None` before the server's first word.
        Some(outline.with(|outline| {
            study.with(|study| {
                let progress = progress_seen.get().then(|| study.progress());
                path_state(outline, progress, track)
            })
        }))
    });
    let content_name = Callback::new(move |named: Named| {
        outline.with(|outline| match (outline, named) {
            (Load::Ready(outline), Named::Island(island)) => {
                island_of(outline, &island).map(|(i, _)| i.name.clone())
            }
            (Load::Ready(outline), Named::Lesson(master)) => {
                lesson_title(outline, &master, track.get())
            }
            _ => None,
        })
    });
    // Out here, not in the view: it runs when an answer comes, and the
    // profile may be closed by then.
    let on_reports_read = Callback::new(move |()| look_me());
    let profile_view = move || {
        // Rebuilt only when the profile opens or closes.
        profile_open.get().then(|| {
            let account = account.get_untracked().unwrap_or(Account {
                name: String::new(),
                login: String::new(),
            });
            view! {
                <Profile lang=lang account=account state=profile_state choice=choice path=path
                    draw=draw_shot
                    project=Signal::from(own_build) moderates=Signal::from(moderates)
                    on_moderation=open_moderation reports=my_reports content_name=content_name
                    on_reports_read=on_reports_read
                    on_close=close_profile on_leave=on_leave on_toast=on_undone />
            }
        })
    };
    // Lessons and Backpack, right of the account button (a guest has none),
    // the backpack with the badge of the reviews due (accounts only); then
    // the Project button (M4.5 Task 10): accounts only, and only when a
    // track has a project or workshop exercises.
    let badge = Memo::new(move |_| {
        let guest = account.with(Option::is_none);
        study.with(|s| review_badge(s.reviews_due().len(), guest))
    });
    let hud_label = move |key: &'static str| Signal::derive(move || t(lang.get(), key));
    let backpack_name = Signal::derive(move || {
        let due = study.with(|s| s.reviews_due().len());
        badge
            .with(Option::is_some)
            .then(|| t_with(lang.get(), "hud-backpack-reviews", &[("count", due as i64)]))
    });
    let backpack_open =
        Signal::derive(move || Some(matches!(lessons.get(), Some(Lessons::Backpack(_)))));
    let build_open = Signal::derive(move || Some(matches!(lessons.get(), Some(Lessons::Build))));
    let group_shown = Memo::new(move |_| lessons.with(|l| matches!(l, Some(Lessons::Group))));
    let groups_listed = Signal::derive(move || {
        group_shown.get() && groups.with(|g| g.screen() == Some(&GroupScreen::List))
    });
    // Any other window is part of the lessons.
    let lessons_open = Signal::derive(move || {
        let other = backpack_open.get() == Some(true)
            || build_open.get() == Some(true)
            || group_shown.get();
        Some(lessons.with(Option::is_some) && !other)
    });
    let hud_row = move || {
        (screen.get() == Screen::Plaza && !replaced.get()).then(|| {
            view! {
                <div class="hud-row">
                    {account_view}
                    <Button label=hud_label("hud-lessons") icon=Icon::Book shortcut="L"
                        tip=TipSide::Below stacked=true popup=lessons_open
                        on_press=Callback::new(move |()| open_catalog()) />
                    <Button label=hud_label("hud-backpack") name=backpack_name icon=Icon::Pack
                        shortcut="B" tip=TipSide::Below stacked=true popup=backpack_open
                        on_press=Callback::new(move |()| open_backpack(Tab::Techniques))>
                        {move || badge.get().map(|n| view! { <Badge>{n}</Badge> })}
                    </Button>
                    {move || build_entry.get().then(|| view! {
                        <Button label=hud_label("hud-build") icon=Icon::Hammer shortcut="P"
                            tip=TipSide::Below stacked=true popup=build_open
                            on_press=Callback::new(move |()| open_build()) />
                    })}
                    <GroupsButton lang=lang groups=groups open=groups_listed />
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
                        play=chapter_play send=send_study questions=questions
                        draw=drawer on_close=close_lessons />
                }
                .into_any()
            }
            Lessons::Backpack(tab) => view! {
                <Backpack lang=lang outline=outline techniques=techniques study=study guest=guest
                    mine=mine tab=tab actions=backpack_actions />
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
                    <Review lang=lang.get_untracked() title=head.title_for(mine).to_string()
                        npc=head.npc.clone() look=portrait_look(head.npc_look.as_ref()) draw=drawer
                        lesson=lesson mine=mine play=chapter_play send=send_study
                        questions=questions on_close=close_lessons on_chapter=on_chapter />
                }
                .into_any()
            }
            // They draw themselves in places of their own
            // (`<ProjectWindow>` and `<GroupLoadWindow>`).
            Lessons::Build | Lessons::Group => return None,
            Lessons::Battle(info) => {
                let Load::Ready(outline) = outline.get_untracked() else {
                    return None;
                };
                let actions = BattleActions {
                    group: (GROUP_ENTRY && battle_from.get_value() == BattleFrom::Mark)
                        .then_some(group_entry),
                    // Book ch. 5 (struct update syntax): the rest as it is.
                    ..battle_actions
                };
                let l = lang.get_untracked();
                // You as you are in the world now, a new look included.
                let you = scene_slot
                    .with_value(|scene| scene.as_ref().and_then(|scene| scene.you()))
                    .unwrap_or_else(|| (t(l, "battle-you"), portrait_look(None)));
                view! {
                    <Battle lang=l info=*info you=you outline=outline
                        techniques=techniques play=battle_play send=send_study
                        questions=questions guest=guest mine=mine night=night
                        actions=actions />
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
    // The plates that point at the scene hide behind every window.
    let plates_shown = move || {
        screen.get() == Screen::Plaza
            && !dock_open.get()
            && !replaced.get()
            && lessons.with(Option::is_none)
    };
    // The boat's hint, over the scene where the scene says (its arrow on
    // the boat's mast), while the player is near the boat. One element,
    // moved by its style as the camera moves.
    let hint_at = Memo::new(move |_| hud.get().boat_hint.filter(|_| plates_shown()));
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
    // The plate over the arena door, while you are near it: "N masters
    // left" with a padlock, or "Enter the arena".
    let door_at = Memo::new(move |_| {
        let known = arena_view.with(Option::is_some);
        hud.get().door_plate.filter(|_| known && plates_shown())
    });
    let door_state = Memo::new(move |_| arena_view.with(|v| v.as_ref().map(|v| v.door.clone())));
    let door_text = move || {
        let door = door_state.get()?;
        let text = match outline.get() {
            Load::Ready(o) => door.label(lang.get(), Some(&o)),
            _ => door.label(lang.get(), None),
        };
        let icon = if door.is_open() {
            Icon::Unlock
        } else {
            Icon::Lock
        };
        Some(view! { <Glyph icon=icon /> <span>{text}</span> })
    };
    // The sign under the dais: the boss's name, which boss it is, and
    // what to do.
    let dais = Memo::new(move |_| arena_view.with(|v| v.as_ref().and_then(|v| v.dais.clone())));
    let sign_at = Memo::new(move |_| {
        let known = dais.with(Option::is_some);
        hud.get().arena_sign.filter(|_| known && plates_shown())
    });
    let sign_text = move || {
        let dais = dais.get()?;
        let l = lang.get();
        let step = (dais.total > 1 || dais.all_beaten)
            .then(|| view! { " " <small>"· " {dais.step_text(l)}</small> });
        Some(view! {
            <div><Glyph icon=Icon::Flag /><span><b>{dais.name.clone()}</b>{step}</span></div>
            <div><Glyph icon=Icon::Sword /><span>{dais.hint(l)}</span></div>
        })
    };
    // The crossing's band, built when the boat leaves and dropped when it
    // lands (M4 Task 12); the percentage follows the scene's HUD.
    let crossing_view = move || {
        at_sea.get().then(|| {
            let l = lang.get_untracked();
            let names = move |o: &Load<Rc<Outline>>| match o {
                Load::Ready(o) => Some(Rc::clone(o)),
                _ => None,
            };
            let title = Signal::derive(move || {
                let o = outline.with(names);
                voyage.get().map_or_else(String::new, |(_, to)| {
                    crossing::heading_to(l, o.as_deref(), &to)
                })
            });
            let percent = Signal::derive(move || hud.with(|h| h.crossing.unwrap_or(100)));
            let aria = Signal::derive(move || crossing::route_aria(l, percent.get()));
            view! { <CrossingBand title=title percent=percent aria=aria /> }
        })
    };
    // Another screen takes the page (a battle the server started, the notice
    // of another tab, a sign-in, a notice's button): the whole map closes, and
    // the focus stays with that screen. A door only changes its place.
    let elsewhere = Memo::new(move |_| over.get().any());
    Effect::new(move |_| {
        if elsewhere.get() {
            map_open.set(false);
        }
    });
    // The minimap's button. A card gives way to the map; behind another
    // window nothing happens, and the card stays too.
    let open_map = Callback::new(move |()| {
        if over.get_untracked().lets_map_open() {
            pop.set(None);
            map_open.set(true);
        }
    });
    let place_map_view = move || {
        // Rebuilt only when it opens or closes.
        map_open.get().then(|| {
            view! {
                <PlaceMap lang place=minimap_place night scene=scene_slot on_close=close_map />
            }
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
            question_notes.update(QuestionNotes::clear);
            profile_open.set(false);
            lessons.set(None);
            sanction_window.set(None);
            mod_panel.taken_over();
            project_panel.leave();
            // The dock keeps Tab inside its window: left open, it would hold
            // the focus away from the notice's button.
            dock_open.set(false);
        }
    });
    // The ban's screen covers the game, and a banned player reports nothing.
    Effect::new(move |_| {
        if ban.with(Ban::is_banned) {
            question_notes.update(QuestionNotes::clear);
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
        replaced.get().then(|| {
            view! {
                <ReplacedNotice lang=lang place=minimap_place on_play_here=on_play_here />
            }
        })
    };
    let on_legal_back = Callback::new(move |()| close_legal());
    let legal_view = move || {
        legal
            .get()
            .map(|doc| view! { <LegalPage lang=lang doc=doc on_close=on_legal_back /> })
    };
    let on_guest = Callback::new(move |()| {
        // Known already, a guest or a ban with its reason: into the game.
        // Else the server says first who this browser is.
        if answered.get_value() {
            asking.update_value(|round| *round += 1);
            play(lang.get_untracked());
        } else {
            wants_guest.set(true);
            ask_who();
        }
    });
    // The first sign-in and the new terms link the policy beside them.
    let policy_read = move || {
        policy::remember();
        policy_known.set_value(true);
    };
    let on_saved = Callback::new(move |me: Me| {
        policy_read();
        play_as(&me);
    });
    let go_on = move |step: Step| match step {
        Step::Join(me) => play_as(&me),
        Step::Show(next) => screen.set(next),
        Step::Guest => play(lang.get_untracked()),
    };
    // The form for a new name closed, saved or left for later.
    let on_named = Callback::new(move |me: Me| go_on(after_rename(me)));
    let on_accepted = Callback::new(move |me: Me| {
        policy_read();
        go_on(after_terms(me));
    });
    // Banned meanwhile: `/me` says why, and the ban screen shows it.
    let on_banned = Callback::new(move |()| ask_who());
    let on_signed_out = Callback::new(move |()| {
        notice.set(Some(Notice::Expired));
        screen.set(Screen::Entry);
    });

    // Book ch. 6 (match): one arm per screen; the view is rebuilt only when
    // `screen` changes, not when the language does (each text follows
    // `lang` by itself).
    let front = move || match screen.get() {
        Screen::Loading => view! { <Connecting lang=lang /> }.into_any(),
        Screen::Entry => view! {
            <Entry lang=lang login_available=login_available.into() notice=notice
                waiting=wants_guest silent=silent on_guest=on_guest />
        }
        .into_any(),
        Screen::Ban => view! {
            <BanScreen lang=lang ban=ban waiting=wants_guest silent=silent on_guest=on_guest
                delete=delete_banned on_leave=on_leave
                download=profile_state.download appeals=appeals on_appeal=on_appeal />
        }
        .into_any(),
        Screen::Terms => view! {
            <Terms lang=lang form=terms on_accepted=on_accepted on_guest=on_guest
                on_signed_out=on_signed_out on_banned=on_banned delete=delete_banned
                on_leave=on_leave download=profile_state.download />
        }
        .into_any(),
        Screen::Rename(me) => view! {
            <Rename lang=lang me=*me form=rename on_play=on_named
                on_signed_out=on_signed_out on_banned=on_banned />
        }
        .into_any(),
        Screen::FirstLogin(me) => view! {
            <FirstLogin lang=lang me=*me look=first_look editing=first_editing draw=draw_shot
                on_saved=on_saved on_signed_out=on_signed_out />
        }
        .into_any(),
        Screen::Plaza => view! {
            <ChatPanel lang=lang log=chat_log gate=gate send=send_chat on_typing=on_typing
                on_ask=on_ask_chat layout=layout on_menu=on_menu selected=selected
                on_lessons=Callback::new(move |()| open_catalog()) keys_taken=keys_taken
                master_near=master_near on_sign_in=on_sign_in
                why=Signal::derive(move || mute.with(Option::is_some))
                on_why=Callback::new(move |()| {
                    sanction_window.set(Some(SanctionWindow::Mute));
                    // Its appeal may have an answer by now.
                    look_me();
                })
                unsent=unsent />
        }
        .into_any(),
    };
    // The phone sheet's height for the CSS: the gesture buttons and the
    // door notice sit above it.
    // `front` while a screen covers the game; `sheet` with the phone's
    // chat sheet open; `kb` while typing on a phone; `chat` with the chat
    // open (on a desktop, the notices move right of the panel); `crossing`
    // at sea and `landing` just after, when a band names the place; `aside`
    // while the notices step aside for the open card; `carded` with a
    // player's card open (on a phone, what it would half cover hides);
    // `card-alone` when that is on a low window (`ui::card_alone`);
    // `moderating` with the moderation panel open, which the notice lies over.
    let plan = Memo::new(move |_| {
        let l = layout.get();
        let room = NoticeRoom {
            view: size.get(),
            chat: chat_log.with(ChatLog::is_open),
            sheet: l.sheet + l.keyboard,
            // Turning the phone changes them, and `size` with them.
            safe: safe_insets(),
        };
        pop.with(|p| notice_plan(p.as_ref(), card_box.get(), room))
    });
    let main_class = move || {
        let l = layout.get();
        let chat_open = screen.get() == Screen::Plaza && chat_log.with(ChatLog::is_open);
        let classes = [
            (screen.get() != Screen::Plaza || replaced.get(), "front"),
            (at_sea.get(), "crossing"),
            (arrived.get(), "landing"),
            // Not "chat": the panel's own class, whose rules would then
            // reach everything on the page.
            (chat_open, "chat-on"),
            (l.sheet > 0.0, "sheet"),
            (l.typing, "kb"),
            (pop.with(|p| matches!(p, Some(Pop::Card(_)))), "carded"),
            (covered.get(), "card-alone"),
            (moderating.get(), "moderating"),
        ];
        // Book ch. 13 (iterators): keep the classes that apply, then join
        // their names.
        classes
            .iter()
            .filter(|(on, _)| *on)
            .map(|(_, name)| *name)
            .chain(plan.get().class())
            .collect::<Vec<_>>()
            .join(" ")
    };
    // How many progress notices fit; turning the phone, or a card, changes
    // it.
    let max_shown = Memo::new(move |_| plan.get().max);
    let on_gesture = Callback::new(move |gesture: Gesture| {
        gesture_now(gesture);
    });
    let main_style = move || {
        let l = layout.get();
        format!("--sheet:{}px{}", l.sheet + l.keyboard, plan.get().style())
    };
    // `?bossSheet` (debug builds only): every boss figure, pose and frame,
    // over the game, for the Designer's review.
    #[cfg(debug_assertions)]
    let boss_sheet = window()
        .location()
        .search()
        .unwrap_or_default()
        .contains("bossSheet")
        .then(|| view! { <crate::ui::battle::BossSheet /> });
    #[cfg(not(debug_assertions))]
    let boss_sheet = ();
    // `?group=refusals` (debug builds only): the text of every refusal.
    #[cfg(debug_assertions)]
    let refusal_sheet =
        crate::debug::group::refusals(&window().location().search().unwrap_or_default())
            .map(|reasons| view! { <crate::ui::group::RefusalSheet lang outline reasons /> });
    #[cfg(not(debug_assertions))]
    let refusal_sheet = ();

    view! {
        <main class=main_class style=main_style>
            <canvas class="game" node_ref=canvas></canvas>
            // Before the minimap, so Tab goes over the screen in the order
            // it is read.
            <div class="hud-top">
                <PlacePanel lang=lang place=minimap_place status=status hud=hud />
                {hud_row}
            </div>
            <Minimap lang=lang title=minimap_place canvas=minimap whole=map_open
                on_expand=open_map />
            <Gestures lang=lang hud=hud on_gesture=on_gesture />
            <DoorLine lang=lang hud=hud reason=door_reason />
            <Plate at=hint_at half=HINT_HALF_W>
                <Glyph icon=Icon::Boat /><span>{hint_text}</span>
            </Plate>
            <Plate at=door_at half=HINT_HALF_W>{door_text}</Plate>
            <Plate at=sign_at half=SIGN_HALF_W below=true>{sign_text}</Plate>
            {front}
            {lessons_view}
            <ProjectWindow lang=lang panel=project_panel unsent=unsent />
            // The project panel draws itself in here, like the moderation
            // panel below.
            <div id=project::PLACE_ID></div>
            <GroupLoadWindow lang=lang panel=group_panel unsent=unsent />
            // The windows of a group, likewise.
            <div id=group::PLACE_ID></div>
            {dock_view}
            {crossing_view}
            {arrival_view}
            {pop_view}
            {report_view}
            {question_view}
            {profile_view}
            {place_map_view}
            {sanction_view}
            <PanelWindow lang=lang panel=mod_panel unsent=unsent />
            // The moderation panel draws itself in here. The page never
            // touches what is inside, except to clear it.
            <div id=panel::PLACE_ID></div>
            <ToastLine lang=lang toasts=toast stay_ms=toast_ms />
            <NoticeStack lang=lang notices=notices on_action=on_notice hold=hold_notices
                max=max_shown.into()
                panel_open=Signal::derive(move || {
                    over.get().holds_guest_notice(map_open.get())
                }) />
            {replaced_view}
            {legal_view}
            {boss_sheet}
            {refusal_sheet}
        </main>
    }
}

#[cfg(test)]
mod tests {
    use lambdaria_shared::build::{BuildProfile, Insignia, RepoRef};
    use lambdaria_shared::protocol::{Look, MessageId, ReportCategory};

    use super::*;
    use crate::ui::report::Quoted;
    use crate::ui::{MenuLine, Picked};

    #[test]
    fn whole_map_takes_the_keys() {
        // Over the bare game, and whatever window comes with it.
        assert!(!takes_keys(None, false, false));
        assert!(takes_keys(None, true, false));
        // The catalog alone leaves the keys as they were.
        assert!(!takes_keys(Some(&Lessons::Catalog), false, false));
        assert!(takes_keys(Some(&Lessons::Catalog), true, false));
    }

    #[test]
    fn a_group_window_takes_the_keys() {
        // The character must not walk away from the arena behind the lobby.
        assert!(takes_keys(Some(&Lessons::Group), false, false));
    }

    #[test]
    fn dock_takes_the_keys() {
        // Wherever the focus is: the profile closed over the dock leaves it
        // outside, and the character must not walk behind the panel.
        assert!(takes_keys(None, false, true));
    }

    #[test]
    fn a_lesson_is_named_by_its_master() {
        use lambdaria_shared::lesson::{IslandOutline, TrackOutline};

        let master = |id: &str| MasterId::new(id).unwrap();
        let outline = Outline {
            version: 1,
            tracks: vec![TrackOutline {
                track: ContentTrack::Python,
                name: String::new(),
                islands: vec![IslandOutline {
                    island: IslandRef::new(ContentTrack::Python, "one").unwrap(),
                    order: 1,
                    name: String::new(),
                    intro: String::new(),
                    masters: vec![MasterOutline {
                        id: master("paper-boats"),
                        title: "Paper boats".to_string(),
                        track_titles: [(ContentTrack::Python, "Folded boats".to_string())].into(),
                        npc: String::new(),
                        npc_look: None,
                        required_chapters: 1,
                        has_extra: false,
                        techniques: Vec::new(),
                    }],
                    bosses: Vec::new(),
                }],
            }],
        };
        let title = |name, track| lesson_title(&outline, &master(name), track);
        let python = title("paper-boats", Some(ContentTrack::Python));
        assert_eq!(python.as_deref(), Some("Folded boats"));
        let guest = title("paper-boats", None);
        assert_eq!(guest.as_deref(), Some("Paper boats"));
        assert_eq!(title("tin-kites", None), None);
    }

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

    const ENZO: PlayerId = PlayerId(5);

    fn card_of(id: PlayerId) -> Pop {
        Pop::Card(Picked {
            id,
            name: "Enzo".to_string(),
            look: Look {
                hair: 0,
                hair_color: 0,
                skin: 0,
                shirt: 0,
                cap: false,
                glasses: false,
                beard: false,
            },
            anchor: Anchor::default(),
        })
    }

    /// A profile whose card shows a link, one insignia and the repository.
    fn linked() -> BuildProfile {
        BuildProfile {
            insignias: vec![Insignia::Stage {
                track: ContentTrack::Rust,
                n: 1,
            }],
            project_xp: 100,
            repo: Some(RepoRef {
                owner: "enzo-dev".to_string(),
                name: "tickets-rust".to_string(),
            }),
            ..BuildProfile::default()
        }
    }

    fn blocking(id: PlayerId) -> Safety {
        let mut safety = Safety::default();
        safety.ask(id, "Enzo", Ask::Block, false);
        safety.on_hidden(&[id]);
        safety
    }

    /// The card asks again when it, or the language, changes; the answer
    /// to the ask before is then for nobody.
    #[test]
    fn a_new_card_or_language_voids_the_answer_on_its_way() {
        Owner::new().with(|| {
            let pop = RwSignal::new(Some(card_of(ENZO)));
            let lang = RwSignal::new(Lang::Pt);
            let profiles = RwSignal::new(CardProfiles::default());
            // A memo runs the function again when what it read changed, as
            // the effect in `App` does in the browser.
            let asked = Memo::new(move |_| ask_card(pop, lang, profiles));
            let has = move |id| profiles.with_untracked(|p| p.of(id).is_some());

            let (first, id, in_lang) = asked.get_untracked().expect("a card is open");
            assert_eq!((id, in_lang), (ENZO, Lang::Pt));
            lang.set(Lang::En);
            let (second, id, in_lang) = asked.get_untracked().expect("asked again");
            assert_eq!((id, in_lang), (ENZO, Lang::En));
            profiles.update(|p| p.answered(first, ENZO, Some(linked())));
            assert!(!has(ENZO), "the answer in Portuguese");
            profiles.update(|p| p.answered(second, ENZO, Some(linked())));
            assert!(has(ENZO));

            pop.set(Some(card_of(PlayerId(9))));
            let (third, id, _) = asked.get_untracked().expect("another card");
            assert_eq!(id, PlayerId(9));
            pop.set(None);
            assert_eq!(asked.get_untracked(), None);
            profiles.update(|p| p.answered(third, PlayerId(9), Some(linked())));
            assert!(!has(PlayerId(9)), "the card is closed");
        });
    }

    #[test]
    fn a_report_carries_the_link_its_card_shows() {
        let mut profiles = CardProfiles::default();
        let n = profiles.ask();
        profiles.answered(n, ENZO, Some(linked()));
        let seen = Safety::default();
        assert_eq!(
            reported_link(&card_of(ENZO), &seen, &profiles).as_deref(),
            Some("https://github.com/enzo-dev/tickets-rust")
        );
        // Blocked: the card shows nothing of theirs but the name.
        assert_eq!(
            reported_link(&card_of(ENZO), &blocking(ENZO), &profiles),
            None
        );
        // Someone else's card, before their own profile came.
        assert_eq!(reported_link(&card_of(PlayerId(9)), &seen, &profiles), None);
        let line = Pop::Menu(MenuLine {
            key: 1,
            id: ENZO,
            name: "Enzo".to_string(),
            quote: Quoted {
                msg: MessageId(7),
                text: "hi".to_string(),
                at: 0,
            },
            anchor: Anchor::default(),
        });
        assert_eq!(reported_link(&line, &seen, &profiles), None);
    }

    /// The wave is offered for the player of the card, not for whoever
    /// else is hidden, and a guest's card offers only what works on them.
    #[test]
    fn the_card_offers_what_works_on_its_player() {
        let mut profiles = CardProfiles::default();
        let safety = blocking(ENZO);
        assert!(!open_card(false, &safety, &profiles, ENZO).wave);
        let other = open_card(false, &safety, &profiles, PlayerId(9));
        assert!(other.wave && other.actions.contains(&Action::Block));

        let n = profiles.ask();
        profiles.answered(n, PlayerId(9), None);
        let guest = open_card(false, &safety, &profiles, PlayerId(9));
        assert_eq!(guest.actions, vec![Action::Mute]);
        assert!(guest.wave && !guest.sign_in);
    }

    /// Block and Report wait for the first answer about the player, and for
    /// no more than that; a request that failed gives them back.
    #[test]
    fn the_card_holds_block_and_report_until_it_knows_the_player() {
        let mut profiles = CardProfiles::default();
        let seen = Safety::default();
        let other = PlayerId(9);
        assert!(open_card(false, &seen, &profiles, ENZO).waiting);
        assert!(!open_card(true, &seen, &profiles, ENZO).waiting, "a guest");
        let blocked = open_card(false, &blocking(ENZO), &profiles, ENZO);
        assert!(!blocked.waiting, "whoever you blocked has an account");

        let n = profiles.ask();
        profiles.answered(n, ENZO, Some(linked()));
        let n = profiles.ask();
        assert!(!open_card(false, &seen, &profiles, ENZO).waiting, "again");
        assert!(open_card(false, &seen, &profiles, other).waiting);
        profiles.no_answer(n, other);
        let card = open_card(false, &seen, &profiles, other);
        assert!(!card.waiting && card.actions.contains(&Action::Report));
    }

    /// Another player of the room.
    const DUDA: PlayerId = PlayerId(9);

    /// What the server keeps about Enzo and Duda and lists after each
    /// change, for the test below. It ignores a block of a guest without a
    /// word, and lists only who is in the room.
    #[derive(Debug, Clone, Default)]
    struct Judge {
        account: bool,
        muted: bool,
        blocked: bool,
        away: bool,
        duda_muted: bool,
        lists: Vec<Vec<PlayerId>>,
    }

    impl Judge {
        fn take(&mut self, msg: &ClientMsg) {
            match msg {
                ClientMsg::Mute { .. } => self.muted = true,
                ClientMsg::Unmute { .. } => self.muted = false,
                ClientMsg::Block { .. } | ClientMsg::Unblock { .. } if !self.account => return,
                ClientMsg::Block { .. } => self.blocked = true,
                ClientMsg::Unblock { .. } => self.blocked = false,
                other => panic!("not about a player: {other:?}"),
            }
            self.lists.push(self.list());
        }

        fn list(&self) -> Vec<PlayerId> {
            let enzo = (self.muted || self.blocked) && !self.away;
            let both = [(enzo, ENZO), (self.duda_muted, DUDA)];
            both.iter()
                .filter(|(on, _)| *on)
                .map(|(_, id)| *id)
                .collect()
        }

        /// Something that is not about what you asked of Enzo.
        fn happens(&mut self, aside: Aside) {
            self.away = aside != Aside::DudaMuted;
            if aside != Aside::Back {
                self.duda_muted = true;
                self.lists.push(self.list());
            }
            // A door told the room only of a hidden player who walks in.
            if std::mem::take(&mut self.away) && (self.muted || self.blocked) {
                self.lists.push(self.list());
            }
        }

        fn standing(&self) -> Standing {
            match (self.muted, self.blocked) {
                (_, true) => Standing::Blocked,
                (true, false) => Standing::Muted,
                (false, false) => Standing::Heard,
            }
        }
    }

    /// When the lists of the server arrive.
    #[derive(Debug, Clone, Copy, PartialEq)]
    enum Lists {
        /// Each before the next press.
        AtOnce,
        /// All after the last press.
        Late,
        /// The same, but the server sent one for them all.
        Merged,
    }

    /// What else happens in the room.
    #[derive(Debug, Clone, Copy, PartialEq)]
    enum Aside {
        /// You mute Duda: a list that is not about Enzo.
        DudaMuted,
        /// Enzo leaves and comes back.
        Back,
        /// Enzo leaves, you mute Duda, and he comes back: he is not in one
        /// list and is in the next, with nothing asked in between.
        BackAfterDuda,
    }

    /// One case of the test below.
    #[derive(Debug, Clone, Copy)]
    struct Case {
        presses: [Ask; 3],
        /// Enzo has an account.
        account: bool,
        you_guest: bool,
        lists: Lists,
        /// Before which press the second request about Enzo ends: 3 is
        /// before the last lists, 4 after everything.
        known_at: usize,
        /// It fails too, so nobody ever knows what he is.
        failed: bool,
        /// What else happens, and before which press.
        aside: Option<(Aside, usize)>,
    }

    /// Board row 967. The first request about Enzo failed, so nobody knows
    /// what he is until a later one answers. Whatever is pressed meanwhile,
    /// of what the card offers, and whatever else happens in the room, no
    /// block is claimed that the server did not make, and once he is known
    /// the card says what the server has.
    #[test]
    fn block_and_mute_in_every_order_end_as_the_server_has_them() {
        const PRESSES: [Ask; 4] = [Ask::Block, Ask::Mute, Ask::Unmute, Ask::Unblock];
        // Every order of three presses: the digits of a number in base 4.
        let orders = (0..64).map(|n| [n / 16, n / 4 % 4, n % 4].map(|i: usize| PRESSES[i]));
        let mut asides = vec![None];
        for aside in [Aside::DudaMuted, Aside::Back, Aside::BackAfterDuda] {
            asides.extend((0..=3).map(|at| Some((aside, at))));
        }
        let mut bad = Vec::new();
        let mut cases = 0;
        for presses in orders {
            for (account, you_guest) in [(true, false), (false, false), (true, true)] {
                for lists in [Lists::AtOnce, Lists::Late, Lists::Merged] {
                    for known_at in 0..=presses.len() + 1 {
                        for failed in [false, true] {
                            for &aside in &asides {
                                let case = Case {
                                    presses,
                                    account,
                                    you_guest,
                                    lists,
                                    known_at,
                                    failed,
                                    aside,
                                };
                                let Some(wrong) = play(case) else {
                                    continue;
                                };
                                cases += 1;
                                if !wrong.is_empty() {
                                    bad.push(format!("{case:?}: {wrong}"));
                                }
                            }
                        }
                    }
                }
            }
        }
        println!("{cases} cases");
        assert!(cases > 5_000, "only {cases} cases");
        let some = &bad[..bad.len().min(12)];
        assert!(bad.is_empty(), "{} of {cases}: {some:#?}", bad.len());
    }

    /// Plays one case of the test above: what went wrong, or nothing. `None`
    /// when the card does not offer one of the presses.
    fn play(case: Case) -> Option<String> {
        let Case {
            presses,
            account,
            you_guest,
            lists,
            known_at,
            failed,
            aside,
        } = case;
        let mut safety = Safety::default();
        let mut profiles = CardProfiles::default();
        let mut judge = Judge {
            account,
            ..Judge::default()
        };
        let mut wrong = String::new();
        let mut told = Vec::new();
        let n = profiles.ask();
        profiles.no_answer(n, ENZO);
        let know = |safety: &mut Safety, profiles: &mut CardProfiles| {
            let n = profiles.ask();
            if failed || you_guest {
                profiles.no_answer(n, ENZO);
                return Vec::new();
            }
            profiles.answered(n, ENZO, account.then(linked));
            learned(safety, profiles, n, ENZO, account)
        };
        let mut made = 0;
        // One step more than the presses: what comes after the last one.
        for step in 0..=presses.len() {
            if let Some((aside, at)) = aside
                && at == step
            {
                judge.happens(aside);
            }
            if step == known_at {
                told.extend(know(&mut safety, &mut profiles));
            }
            if let Some(&ask) = presses.get(step) {
                let card = open_card(you_guest, &safety, &profiles, ENZO);
                if !card.actions.iter().any(|a| a.ask() == Some(ask)) {
                    return None;
                }
                let msg = ask_about(&mut safety, &profiles, ENZO, "Enzo", ask, you_guest);
                let before = judge.blocked;
                judge.take(&msg);
                made += usize::from(judge.blocked && !before);
            }
            if lists == Lists::AtOnce {
                for list in std::mem::take(&mut judge.lists) {
                    told.extend(safety.on_hidden(&list));
                }
            }
        }
        if lists == Lists::Merged {
            judge.lists = judge.lists.split_off(judge.lists.len().saturating_sub(1));
        }
        for list in std::mem::take(&mut judge.lists) {
            told.extend(safety.on_hidden(&list));
        }
        let gone = aside.is_some_and(|(aside, _)| aside == Aside::BackAfterDuda);
        // An older limit, with nothing in doubt: the game forgot the mute of
        // a player who left, so while it stands it takes their unblock for
        // one still on its way.
        let forgot = gone && judge.muted && presses.contains(&Ask::Unblock);
        // Not known yet: the card may say less than the server has, but
        // never a block that is not there.
        if safety.standing(ENZO) == Standing::Blocked && !judge.blocked && !forgot {
            wrong += "claims a block; ";
        }
        if known_at > presses.len() {
            told.extend(know(&mut safety, &mut profiles));
        }
        let known = !failed && !you_guest;
        let seen = safety.standing(ENZO);
        // The game forgets why it hides a player who is off the list, and
        // may not tell a block of someone it knows nothing about.
        let vague = seen == Standing::Hidden && judge.standing() != Standing::Heard && gone;
        let less = !known && judge.blocked && seen != Standing::Blocked;
        if seen != judge.standing() && !vague && !less && !forgot {
            wrong += &format!("{seen:?}, not {:?}; ", judge.standing());
        }
        // Nothing is left for a later list to tell, nor a block for the lists
        // of when he leaves and comes back.
        let blocked = Toast::Blocked("Enzo".to_string());
        let mut late = safety.on_hidden(&judge.list());
        judge.happens(Aside::BackAfterDuda);
        for list in std::mem::take(&mut judge.lists) {
            let told = safety.on_hidden(&list);
            late.extend(told.into_iter().filter(|t| *t == blocked));
        }
        if !late.is_empty() {
            wrong += &format!("told late {late:?}; ");
        }
        let times = told.iter().filter(|t| **t == blocked).count();
        let missed = known && judge.blocked && times == 0;
        if times > made || missed || !known && times > 0 {
            wrong += &format!("told {told:?}; ");
        }
        Some(wrong)
    }

    /// What an answer does to a block in doubt, wherever it comes from.
    #[test]
    fn an_answer_settles_a_block_in_doubt() {
        let doubt = || {
            let mut safety = Safety::default();
            safety.block_in_doubt(ENZO, "Enzo", false);
            safety.on_hidden(&[ENZO]);
            safety
        };
        let blocked = vec![Toast::Blocked("Enzo".to_string())];
        let mut profiles = CardProfiles::default();
        let old = profiles.ask();
        profiles.on_welcome();
        let n = profiles.latest();
        profiles.ask();

        // Of the connection before, where the number was someone else's:
        // it says nothing.
        for account in [true, false] {
            let mut safety = doubt();
            profiles.answered_beside(old, ENZO, account);
            assert_eq!(learned(&mut safety, &profiles, old, ENZO, account), []);
            assert_eq!(safety.take_doubts(), [ENZO], "still in doubt");
        }
        // A guest, though the card that asked is closed.
        let mut safety = doubt();
        profiles.answered_beside(n, ENZO, false);
        assert_eq!(learned(&mut safety, &profiles, n, ENZO, false), []);
        assert_eq!(safety.take_doubts(), [], "dropped");
        assert_eq!(safety.on_account(ENZO), []);

        let mut safety = doubt();
        profiles.answered_beside(n, ENZO, true);
        assert_eq!(learned(&mut safety, &profiles, n, ENZO, true), blocked);
        // An account between two rooms answers as a guest does: it is one
        // already known.
        let mut safety = doubt();
        assert_eq!(learned(&mut safety, &profiles, n, ENZO, false), blocked);
    }

    /// Only an account writes in the chat, so nothing pressed in the menu of
    /// a line is in doubt, and a block that was is one.
    #[test]
    fn the_menu_of_a_line_knows_that_its_player_has_an_account() {
        let blocked = Toast::Blocked("Enzo".to_string());
        let menu = Pop::Menu(MenuLine {
            key: 1,
            id: ENZO,
            name: "Enzo".to_string(),
            quote: Quoted {
                msg: MessageId(7),
                text: "hi".to_string(),
                at: 0,
            },
            anchor: Anchor::default(),
        });
        let failed = || {
            let mut profiles = CardProfiles::default();
            let n = profiles.ask();
            profiles.no_answer(n, ENZO);
            (Safety::default(), profiles)
        };
        let block = Some(ClientMsg::Block { id: ENZO });

        let (mut safety, mut profiles) = failed();
        let sent = pressed(&mut safety, &mut profiles, &menu, Action::Block, false);
        assert_eq!(sent, (vec![], block.clone()));
        assert_eq!(safety.on_hidden(&[ENZO]), vec![blocked.clone()]);

        // From his card it is in doubt, until something is pressed in the
        // menu: here the report, which sends nothing yet.
        let (mut safety, mut profiles) = failed();
        let card = card_of(ENZO);
        let sent = pressed(&mut safety, &mut profiles, &card, Action::Block, false);
        assert_eq!(sent, (vec![], block));
        assert_eq!(safety.on_hidden(&[ENZO]), vec![]);
        let sent = pressed(&mut safety, &mut profiles, &menu, Action::Report, false);
        assert_eq!(sent, (vec![blocked], None));
        assert!(profiles.is_account(ENZO));
    }

    /// Remembered as a guest, then a request that failed: Block and Report
    /// are back, and work.
    #[test]
    fn a_failure_gives_block_and_report_back() {
        let mut profiles = CardProfiles::default();
        let seen = Safety::default();
        let n = profiles.ask();
        profiles.answered(n, ENZO, None);
        let n = profiles.ask();
        profiles.no_answer(n, ENZO);
        let card = open_card(false, &seen, &profiles, ENZO);
        assert_eq!(card, card_model(false, Standing::Heard));
    }

    #[test]
    fn the_cards_wave_follows_the_huds_button_and_asks_for_a_wave() {
        Owner::new().with(|| {
            let (hud, set_hud) = signal(Hud::default());
            let sent = StoredValue::new(Vec::new());
            let online = StoredValue::new(true);
            let (off, press) = card_wave(hud, move |gesture| {
                sent.update_value(|s| s.push(gesture));
                online.get_value()
            });
            assert!(!off.get_untracked());
            set_hud.update(|h| h.wave.disabled = true);
            assert!(off.get_untracked(), "a door trip turns both off");
            set_hud.update(|h| h.wave.disabled = false);
            assert!(!off.get_untracked());
            // The dance button is no business of the card's.
            set_hud.update(|h| h.dance.disabled = true);
            assert!(!off.get_untracked());

            assert!(press.run(()), "went out, so the card closes");
            assert_eq!(sent.get_value(), vec![Gesture::Wave]);
            online.set_value(false);
            assert!(!press.run(()), "did not, so it stays");
        });
    }

    /// Without a category nothing is sent, and the dialog stays open with
    /// what the player wrote; with one, the report goes out and it closes.
    #[test]
    fn report_dialog_closes_only_when_the_report_goes_out() {
        Owner::new().with(|| {
            let safety = RwSignal::new(Safety::default());
            let mut form = ReportForm::new(ReportTarget {
                id: PlayerId(4),
                name: "Duda".to_string(),
                msg: None,
                repo: None,
            });
            form.set_details("rude");
            let report = RwSignal::new(Some(form.clone()));

            assert_eq!(take_report(safety, report, &form, 0.0), None);
            assert_eq!(report.get_untracked(), Some(form.clone()));

            form.category = Some(ReportCategory::Spam);
            report.set(Some(form.clone()));
            let sent = take_report(safety, report, &form, 0.0);
            assert_eq!(sent.map(|[report, _]| report), form.message());
            assert_eq!(report.get_untracked(), None);
        });
    }
}
