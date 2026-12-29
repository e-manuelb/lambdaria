//! Views for screenshots and design review, compiled only into debug builds
//! (`trunk serve`): `lib.rs` loads this module under
//! `#[cfg(debug_assertions)]`, so the release build has none of it.
//!
//! - `?sheet`: the characters in every facing, walk frame and pose, and
//!   the looks, at a whole-number zoom, instead of the game
//!   (`draw_sheet`).
//! - `?demo`: guests placed around you on the plaza, client-side only:
//!   pairs on one tile and on neighbouring tiles (the names), seated ones on
//!   the benches, two walking up and down, one waving and one dancing. The
//!   server knows nothing of them; they are for looking, not for playing.
//! - `?bubbles`: `?demo`, and six of its guests and you say a line every
//!   10.5 s, so the plaza shows 5+ speech bubbles at once for
//!   screenshots: short, two lines, three lines cut with "…", one long
//!   word, emoji ("❤️ ☀️") and your own. Otto speaks as a master (cream
//!   bubble, gold outline), since no master stands in the plaza before
//!   M3. Client-side only, like the guests.
//! - `?typing`: `?demo`, with typing dots (M2 Task 16b): Bia and Gabi
//!   type all the time, Kai's dots come for 5 s every 8 s (and go by
//!   themselves), Malu types for 4.5 s and then says "pronto!" (her line
//!   replaces the dots), and you show your own dots whenever you have no
//!   line up. With `?bubbles` too (`?bubbles&typing`), the dots sit next
//!   to the bubbles. Client-side only: the server sends nothing.
//! - `?popSheet`: over the game, at 3×, a bubble's frame before it
//!   appears, its pop frame (1 pixel larger on each side) and the frame
//!   after, side by side.
//! - `?arena=shut|open|1|2|done` with `?map=island_jvm` or
//!   `?map=arena_jvm` (M4 Task 14): the arena door and the dais as that
//!   progress would show them (`arena_progress`).
//! - `?doorDelay=<ms>`: the door request goes out this long after the fade
//!   starts, so the "Entering…" notice of a slow server can be seen.
//! - `?tryDoor`: 1.5 s after the plaza's `Welcome`, asks for a door from
//!   wherever you stand; the server refuses it (it is not a door tile), as
//!   it would a forged request, and the notice shows.
//! - `?trace`: one console line per frame, `trace,<ms>,<player x>,<player
//!   y>,<tile x>,<tile y>,<facing>,<walk frame or -1>,<seated>,<camera x>,<camera
//!   y>,<zoom>` (world pixels), to measure how smoothly your character and
//!   the camera move (board row 371). Nothing shows on screen.
//!
//! - `?social` (M2 Task 17): five guests (Gabi, Duda, Caio, Enzo, Bia)
//!   join around you as the reference crowd stands, four of them and
//!   you say a line, so the player card,
//!   the menu of a chat line, the report dialog and the notices can be
//!   photographed. With it: `card=<name>` opens that player's card,
//!   `menu=<name>` the menu of their line, `report=message` (Duda's line)
//!   or `report=player` (Gabi) the report dialog, `muted=<name>` and
//!   `blocked=<name>` act as if the server had confirmed a mute or block,
//!   `hidden=<name>` as if it hid them for a reason this tab never saw,
//!   `toast=muted|unmuted|blocked|unblocked|visit|reported|failed|not-muted|
//!   lifted` shows that notice (for a minute), `longname` names a 16-character player
//!   in it and on the card, and `chat=closed` collapses the chat first
//!   (`chat=open` and `menu=` open it, on a phone too). Client-side only:
//!   the server never hears of these guests, so acting on them goes
//!   nowhere.
//! - `?sanction=ban|ban-long|ban-silent` (M9 Task 10): the ban screen with a
//!   made-up ban, with the longest message, or before `/me` said why. No
//!   server needed. `?sanction=mute|why|back|back-open`: in the plaza, the
//!   closed chat field, its "See why" window, and a banned guest's account
//!   button and window. With `ban` or `why`, `&appeal=` (M9 Task 14) shows the
//!   appeal of it: `form`, `empty` and `long` (what the form says of a text it
//!   does not send), `sending`, the refusals `ended`, `gone`, `signed-out`,
//!   `busy`, `offline`, `broken` and `refused`, and how it stands: `sent-now`,
//!   `already`, `sent`, `kept` and `lifted`. What is pressed goes to the real
//!   server.
//! - `?rename=form|long|short|filtered|sending|offline|busy|age` (M9
//!   Task 15): the form for a new name after a reset, with a made-up message:
//!   empty, with the longest message, with a name too short, one the server
//!   refused, one on its way, and each other refusal. No server needed; what
//!   is pressed goes to the real one, and "Later" starts the game.
//! - `?look=` (M5 Task 2): the appearance editor, no server. `first`, the
//!   first sign-in; `first-editor`, its editor; `first-dress`, there with a
//!   dress. In the profile: `look` (nothing changed), `changed`, `bald`,
//!   `saving` (for good), `wait` and `offline` (refused), `saved`, and
//!   `waiting` (the look has not come from the server).
//! - `?terms=form|sending|offline|busy|stale|age|delete` (M9 Task 19): the
//!   screen of an account with old terms: as it opens, the acceptance on its
//!   way, each refusal the player can meet there, and the question before the
//!   account goes. No server needed; what is pressed goes to the real one.
//! - `?moderation=queue|empty|failed|report|gone|gone-form|ban|mute|offline|
//!   confirm|reset|confirm-reset|decided|ended|entry` (M9 Task 11; the name
//!   reset is Task 15): the moderation panel with made-up reports (30 in the
//!   queue, a report, one of a deleted account and its form, a ban, a mute or
//!   a name reset being written, a decision that found no connection, the
//!   confirmation of a ban and of a reset, a report someone else decided, a
//!   role that is gone), or with `entry` the account menu that opens it. The page
//!   downloads the panel as in the game, and the panel makes up the reports
//!   itself; `load-wait`, `load-fail`, `load-stale` and `load-stale-draft`
//!   show the page's own window without a download: on its way, did not come,
//!   and another version, also with a text waiting in the chat. As an owner,
//!   or with `&role=moderator` as a moderator. In the plaza, also without a
//!   server (`?map=plaza`). What is pressed goes to the real server, and so
//!   does the refresh of each minute: take the picture before the first one.
//!   The history (M9 Task 12): `history` (a full page), `history-loading`,
//!   `history-empty`, `history-failed`, `history-stale` (a refresh that
//!   failed), `lift` (its confirmation), `lift-failed` and `lifted`. The
//!   moderators, only as an owner: `team`, `team-loading`, `team-empty`,
//!   `team-failed`, `team-stale`, `team-unknown` (a login that names nobody),
//!   `team-add` (the confirmation), `team-added`, `team-add-failed`,
//!   `team-remove` and `team-remove-failed`.
//!   The held reports, also only as an owner. The list: `held`,
//!   `held-loading`, `held-empty`, `held-failed`, `held-stale`, `held-more`
//!   (a full page), `held-more-loading` and `held-more-failed`. One of them:
//!   `held-report`, `held-report-gone` (its account was deleted),
//!   `held-report-decided`, `held-decide` (its form) and `held-decided` (just
//!   decided); one that did not open: `held-no-key`, `held-cannot-open` and
//!   `held-not-found`. A hold: `hold` (the confirmation), `hold-gone`,
//!   `hold-done`, `hold-no-key`, `hold-cannot-seal`, `hold-offline` and
//!   `hold-already`. A release: `release`, `release-gone`, `release-deletes`,
//!   `release-deletes-decided`, `release-done`, `release-no-key`,
//!   `release-cannot-open`, `release-offline` and `release-already`.
//!   The appeals (M9 Task 14), also only as an owner. The list: `appeals`,
//!   `appeals-loading`, `appeals-empty`, `appeals-failed`, `appeals-stale`,
//!   `appeals-more` (a full page), `appeals-more-loading` and
//!   `appeals-more-failed`. The report of one: `appeal-report`,
//!   `appeal-report-gone` and `appeal-report-failed`. The confirmations:
//!   `appeal-keep`, `appeal-lift` and `appeal-offline`; and after them:
//!   `appeal-kept`, `appeal-lifted`, `appeal-decided` (by someone else) and
//!   `appeal-ended`.
//!   The reports of questions (M9 Task 24), for both roles: `questions`
//!   (several groups), `questions-one`, `questions-loading`,
//!   `questions-empty`, `questions-failed`, `questions-stale`,
//!   `questions-more` (the server has more), `questions-closing` (one on its
//!   way), `question-close-failed`, `question-closed`, `question-already`
//!   (someone else closed it) and `question-gone`.
//! - `?question=chapter|review|boss` (M9 Task 24): a made-up question already
//!   answered, with the button that reports it: on `quiz.sh` of the lesson of
//!   `?ide=fixture`, in a review of it, or in the second phase of a fight.
//!   With `&note=` the report too. The dialog: `empty`, `picked`, `long` (as
//!   much text as fits) and `sending` (for good). The refusals: `offline`,
//!   `no-answer`, `guest`, `too-long`, `not-answered`, `already-open`,
//!   `slow-down` and `failed`. The thanks in the button's place: `sent`.
//!   `chapter` needs no steps before: the IDE opens on `quiz.sh`. In the
//!   plaza, also without a server (`?map=plaza`). What is pressed goes to the
//!   real server, which refuses a question it did not ask.
//! - `?profile=load-wait` (ADR 063): the page's own window while the
//!   profile's file is on its way, without a download; `load-fail`,
//!   `load-stale` and `load-stale-draft` when it did not come, or came in
//!   another version, also with a text waiting in the chat. In the plaza, also
//!   without a server (`?map=plaza`).
//! - `?social&account` (M2 Task 18): the page downloads the profile, which
//!   opens, its lists filled in here (Gabi and Caio muted, Duda blocked),
//!   instead of by `GET /me/blocks`; a guest gets the made-up name "Lia" on
//!   the HUD button (login "lia-dev"). `tab=look`, `tab=safety` or `tab=data` opens
//!   it on that tab, `blocks=empty` shows the empty lists,
//!   `delete=confirm` the delete window with its box not ticked and
//!   `delete=checked` with it ticked. `reports=` (M9 Task 14) opens "My
//!   reports": `list`, `loading`, `empty`, `failed` or `banned`; with
//!   `reports=news` the profile stays, with the mark on its entry and on the
//!   HUD button. The legal pages need no demo: add
//!   `#privacy` or `#terms` to any address. The entry screen after
//!   signing out is `?left=signed_out` (or `deleted`), as a real sign out
//!   reloads to. Undo, sign out and delete still call the server.
//!
//! - `?chapterDone=<master>:<k>` and `?masterDone=<master>:<k>:<technique>,…`
//!   (M3 Task 15): after the plaza's `Welcome`, the study state takes a
//!   `ChapterDone` for chapter `k` of `<master>`, as if the server had just
//!   recorded it (the lesson IDE that ends a chapter comes with Task 16),
//!   so that master's dialogue opens on "Chapter k of n done" or, with
//!   `masterDone`, on the `after` line with those techniques. A `k` with no
//!   required chapter after it (the last one, or one the lesson does not
//!   have) opens on the chapter list, as `first_step` decides. Nothing is
//!   sent to the server: the catalog's progress stays the server's.
//!
//! - `?ide=fixture` and `?ide=fixture:2` (M3 Task 16): after the plaza's
//!   `Welcome`, the lesson IDE opens on chapter 1 (or the extra chapter 2)
//!   of a synthetic lesson built here from the content fixture's "Round-trip
//!   time" master, with every file role and panel kind, and one example in
//!   each language the highlighter knows. With it: `track=kotlin` (or any
//!   track id) shows the code as a player of that track sees it (the
//!   variant notice), and `typeMs=<ms>` slows the typing to one tick per
//!   `<ms>`, so "Tap to skip" can be photographed mid-file. `typeMs` works
//!   on a real lesson too. The lesson text here is made up, never a quiz's.
//!
//! - `?studyNotice=<reason>`, `?studyNotice=lost` and
//!   `?studyNotice=restart` (M3 Task 17): once the server started a
//!   chapter, the IDE shows that refusal (a wire name such as
//!   `slow_down`), the "Connection lost" banner, or the chapter started
//!   over as after a reconnect (it is really started again on the server).
//!   Only the client's view changes; the server judges as always.
//!
//! - `?notices=chapter,master,extra,island,boss,guest,moved,policy` (M3 Task
//!   18; the last one is M9 Task 19): after the plaza's `Welcome`, those progress notices show, in
//!   that order, and stay on screen; `?notices=stack` is chapter, master
//!   and extra. The names in them are made up here, in the page's language
//!   (an island opened and a boss beaten need the battle screen of Task
//!   19 to happen for real). Nothing is sent to the server.
//!
//! - `?start=connecting`: the page before the server's first answer, for
//!   good: the page's plain background, then "Connecting…" after a second.
//!
//! - `?map=<id>` (M4 Task 9): draws any built-in map (`plaza`,
//!   `study_room`, `island_jvm`, `arena_jvm`, `island_generic`,
//!   `arena_generic`) around a player of the
//!   client's own, standing at the map's spawn or, in a room, in front of
//!   its door (`map_welcome`). No server is needed: the server's room
//!   messages are ignored. `&at=x,y` puts you on that tile instead (to
//!   frame a shot as the reference does). With `?hour=H` for the night, and `?zoom=N` to
//!   force the zoom (`?zoom=1` in a 1536 × 1152 window shows the whole JVM
//!   island).
//!   `&others=x,y;x,y` (M4 Task 16) adds other players standing on those
//!   tiles, so the minimap shows their teal dots. On `island_generic`
//!   and `arena_generic` (M4 Task 17), `&isl=<track>/<island>` picks the
//!   island shown (default `core/networking`): its masters and its tint.
//! - `?masters=new,done,review,none` (M4 Task 13): the island masters
//!   wear these markers, in that order and again from the start, whatever
//!   the progress says. With `?map=island_jvm` the island's masters stand
//!   on it (the outline comes from the server's content API), and
//!   `&talk=<k>` opens master k's dialogue once it is loaded.
//! - `?artSheet` (M4 Task 9): instead of the game, the island and arena
//!   art (`draw_art_sheet`): every new object kind alone, the boat's,
//!   braziers' and roaster smoke's frames, the four drying floors and the
//!   four building variants. With `?hour=22` it is drawn by night.
//!
//! - `?build=<state>` (M4.5 Task 10): after the plaza's `Welcome`, the
//!   player is a made-up account (as `?social&account`) with a made-up
//!   build-mode screen, and the panel opens in that state: `none`,
//!   `none-filled`, `linking`, `link-busy`, a refused link (`bad-url`, `not-found`,
//!   `private`, `not-yours`, `wrong-template`, `already-linked`,
//!   `no-project-for-track`), `linked`, `linked-old` (an older server),
//!   `checking`, `too-soon`, `busy`,
//!   `relink`, `unlink-confirm`, `visible-on`, `complete`, `workshop-only`
//!   (a Python player), `workshop-<state>` (M4.5 Task 17, see
//!   `workshop_demo`), `oncall` (a catalog with no incident) or
//!   `oncall-<state>` (M4.5 Task 20, see `oncall_demo`); `no-project-java` is a Java player
//!   while only Rust has a project file. `hud` shows the HUD with the Project button and no panel;
//!   `guest` the HUD of a guest, without it. Nothing is sent to the server.
//!   `profile-0`, `profile-1` and `profile-all` (M4.5 Task 11) give the
//!   profile no, one or every build insignia, with no panel open.
//!   `load-wait`, `load-fail`, `load-stale` and `load-stale-draft` show the
//!   page's own window, while the panel's file is on its way or did not come.
//!
//! - `?cardBuild=0|some|all|long` (M4.5 Task 11): with `?social&card=<name>`,
//!   the build profile the player card shows, instead of asking the server.
//!
//! - `?uiSheet` (M4.6 Task 4, `debug/ui_sheet.rs`): instead of the game, a
//!   page with every shared part of the interface in every state, and every
//!   icon, in Light and Night. `&lang=pt` or `&lang=en` picks the language.
//!
//! - `?insigniaSheet` (M4.5 Task 11): instead of the game, a page with every
//!   insignia, earned and not earned, at both sizes.
//!
//! - `?workshop` (M4.5 Task 14): instead of the game, an empty page with
//!   `window.lambdariaWorkshop(code, tests)`, which runs Python through the
//!   workshop runner (`crate::workshop::run_python`) and resolves with the
//!   `RunOutcome` as JSON, for checking the runner by hand or from a
//!   DevTools script before the workshop panel exists (Task 17).
//!
//! Player names are player data, not interface text, so the guests' names
//! here need no translation keys. The sheet has no captions; the
//! screenshot notes describe its layout.

pub mod ui_sheet;

use lambdaria_shared::account::NameError;
use lambdaria_shared::battle::BattleState;
use lambdaria_shared::content::{BossId, IslandRef, QuestionId, Track};
use lambdaria_shared::lesson::{LessonView, Outline};
use lambdaria_shared::map::{self, Map, ObjectKind, spawn_of};
use lambdaria_shared::moderation::{
    AppealEntry, AppealOutcome, Appointment, ContextLineView, HeldSummary, HistoryEntry,
    MAX_MOD_MESSAGE_CHARS, ModAction, ModeratorView, OwnAppeal, OwnReport, OwnSanction,
    QuestionCategory, QuestionGroup, QuestionPlace, QuestionReportView, QuestionReports,
    ReportDetail, ReportOutcome, ReportPlace, ReportStatus, ReportSummary, ReportedPlayer, Role,
    SanctionKind, SanctionLength, SanctionView,
};
use lambdaria_shared::progress::{ChapterProgress, Progress};
use lambdaria_shared::protocol::{
    Gesture, Look, MAX_PATH, MessageId, PlayerId, PlayerView, ReportCategory, RoomKind, RoomName,
    ServerMsg, TilePos,
};
use lambdaria_shared::study::{BossPick, BossView, Pick, QuestionView};
use lambdaria_shared::walk::walk_path;
use web_sys::{CanvasRenderingContext2d, HtmlCanvasElement};

use lambdaria_shared::Lang;

use crate::api::{HiddenKind, HiddenRow, LookRefusal, Me, ProfileRefusal};
use crate::appeal::Appeals;
use crate::file_door::{Why, Window as PanelWindow};
use crate::look_edit::LookEdit;
use crate::masters::{IslandMaster, Marker};
use crate::mod_common::ModError;
use crate::moderation::{Action, Ask, Desk, Step, Tab};
use crate::my_reports::MyReports;
use crate::question_report::{QuestionNotes, Seen, Target, target};
use crate::render::cache::FramePaint;
use crate::render::color::Rgba;
use crate::render::paint::Paint;
use crate::render::topdown::art::Pixels;
use crate::render::topdown::cache::{Sprites, to_canvas};
use crate::render::topdown::objects::{self, Look as ArtLook};
use crate::render::topdown::palette::{GRASS, NIGHT_PLAZA, VOID, WATER, island};
use crate::render::topdown::sprite::{self as top, Act, Heading, Pose};
use crate::render::topdown::{TILE, night};
use crate::sanction::Ban;
use crate::study::battle::BattlePlay;
use crate::study::chapter::ChapterPlay;
use crate::typing::SEND_EVERY_MS;
use crate::ui::battle::BattleInfo;
use crate::ui::profile::{DeleteStep, ProfileTab, Rows as HiddenRows};
use crate::ui::rename::RenameForm;
use crate::ui::terms::TermsForm;
use crate::world::World;

/// Which debug view the URL asks for.
#[derive(Debug, Default)]
pub struct Debug {
    pub sheet: bool,
    demo: Option<Demo>,
    /// How long the door request waits after the fade starts, in ms.
    pub door_delay_ms: f64,
    try_door: bool,
    /// When `?tryDoor` asks for its door.
    try_door_at: Option<f64>,
    pub pop_sheet: bool,
    /// `?trace`: log your position and the camera every frame.
    pub trace: bool,
    /// `?artSheet`: the island and arena art instead of the game.
    pub art_sheet: bool,
    /// The canvas size and night the art sheet was last drawn for: it is
    /// drawn again only when they change, not every frame.
    pub art_sheet_drawn: Option<(u32, u32, bool)>,
    /// `?masters=new,done,review,none`: the island masters' markers, in
    /// that order and again from the start (M4 Task 13).
    markers: Vec<Marker>,
}

impl Debug {
    /// Reads `?sheet` and `?demo` from a URL query.
    pub fn from_query(query: &str) -> Debug {
        let has = |name: &str| {
            query
                .trim_start_matches('?')
                .split('&')
                .any(|pair| pair == name || pair.starts_with(&format!("{name}=")))
        };
        let door_delay_ms = query
            .trim_start_matches('?')
            .split('&')
            .find_map(|pair| pair.strip_prefix("doorDelay="))
            .and_then(|v| v.parse::<f64>().ok())
            .filter(|ms| ms.is_finite() && *ms >= 0.0)
            .unwrap_or(0.0);
        Debug {
            sheet: has("sheet"),
            demo: (has("demo") || has("bubbles") || has("typing")).then(|| Demo {
                talk: has("bubbles"),
                typing: has("typing"),
                ..Demo::default()
            }),
            door_delay_ms,
            try_door: has("tryDoor"),
            try_door_at: None,
            pop_sheet: has("popSheet"),
            trace: has("trace"),
            art_sheet: has("artSheet"),
            art_sheet_drawn: None,
            markers: param(query, "masters")
                .map(|list| list.split(',').filter_map(marker_named).collect())
                .unwrap_or_default(),
        }
    }

    /// The island's masters with the markers `?masters=` asks for, cycled
    /// over the list; as they are without it.
    pub fn force_markers(&self, mut list: Vec<IslandMaster>) -> Vec<IslandMaster> {
        // Book ch. 13 (iterators): `cycle` repeats the markers for as many
        // masters as there are; `zip` stops at the end of the masters.
        for (master, marker) in list.iter_mut().zip(self.markers.iter().cycle()) {
            master.marker = *marker;
        }
        list
    }

    /// After a `Welcome` to the plaza: puts the demo guests in the room,
    /// and sets the time for `?tryDoor`.
    pub fn on_welcome(&mut self, world: &mut World, map: &Map, now: f64) {
        if let Some(demo) = &mut self.demo {
            demo.populate(world, map, now);
        }
        if self.try_door {
            self.try_door_at = Some(now + 1500.0);
        }
    }

    /// Whether `?tryDoor`'s request is due at `now`; it is due once.
    pub fn take_try_door(&mut self, now: f64) -> bool {
        let due = self.try_door_at.is_some_and(|at| now >= at);
        if due {
            self.try_door_at = None;
        }
        due
    }

    /// Whether `id` speaks as a master in `?bubbles`.
    pub fn is_master(&self, id: PlayerId) -> bool {
        self.demo
            .as_ref()
            .is_some_and(|d| d.talk && d.guests.iter().any(|&(n, g)| n == MASTER && g == id))
    }

    /// Every frame: keeps the walkers walking and the gestures going.
    pub fn tick(&mut self, world: &mut World, now: f64) {
        if let Some(demo) = &mut self.demo {
            demo.tick(world, now);
        }
    }
}

/// Whether the page shows a view that needs no server (`?map=<id>`,
/// `?artSheet`): the app then skips the entry screen and never connects.
pub fn needs_no_server(query: &str) -> bool {
    crate::scene::parse_map(query).is_some() || Debug::from_query(query).art_sheet
}

/// `?start=connecting`: the page stays as it is before the first answer.
pub fn stays_connecting(query: &str) -> bool {
    param(query, "start") == Some("connecting")
}

/// The number of the sanction of `?sanction=`.
const DEMO_SANCTION: i64 = 1;

/// A made-up sanction for `?sanction=`, five days long.
fn made_up_sanction(kind: SanctionKind, message: &str, now: u64) -> OwnSanction {
    OwnSanction {
        id: DEMO_SANCTION,
        kind,
        rule: ReportCategory::Harassment,
        message: message.to_string(),
        ends_at: now + 5 * 24 * 60 * 60,
    }
}

const SANCTION_TEXT: &str =
    "Ofender outras pessoas na conversa não é permitido. Leia as regras de novo antes de voltar.";

/// The ban of `?sanction=ban|ban-long|ban-silent`.
pub fn ban_demo(query: &str, now: u64) -> Option<Ban> {
    let ban = |text: &str| Some(Ban::Told(made_up_sanction(SanctionKind::Ban, text, now)));
    match param(query, "sanction")? {
        "ban" => ban(SANCTION_TEXT),
        "ban-long" => ban(&"Leia as regras de novo. ".repeat(20)),
        "ban-silent" => Some(Ban::Untold),
        _ => None,
    }
}

/// The form of `?rename=`, taken to the state asked for as in the game.
pub fn rename_demo(query: &str) -> Option<(Box<Me>, RenameForm)> {
    let word = param(query, "rename")?;
    let mut form = RenameForm::default();
    // The name in the field, and how the server refused it.
    let (name, refusal) = match word {
        "form" | "long" => ("", None),
        "short" => ("L", None),
        "sending" => ("Lia", None),
        "filtered" => ("Lia", Some(ProfileRefusal::Name(NameError::Filtered))),
        "offline" => ("Lia", Some(ProfileRefusal::Network)),
        "busy" => ("Lia", Some(ProfileRefusal::Unexpected)),
        "age" => ("Lia", Some(ProfileRefusal::Age)),
        _ => return None,
    };
    form.typed(name.to_string());
    // Nothing to send in the first three.
    form.start();
    if let Some(why) = refusal {
        form.refused(why);
    }
    let message = match word {
        "long" => "Escolha outro nome. ".repeat(MAX_MOD_MESSAGE_CHARS / 20),
        _ => "Seu nome ofendia outras pessoas. Escolha outro.".to_string(),
    };
    let me = Me {
        login: ACCOUNT_LOGIN.to_string(),
        name: Some("Panda 42".to_string()),
        lang: None,
        track: None,
        needs_profile: false,
        needs_terms: false,
        ban: None,
        mute: None,
        role: None,
        appeals: Vec::new(),
        reports_news: 0,
        name_reset: Some(message),
    };
    Some((Box::new(me), form))
}

/// The first sign-in of `?look=`: the account, and whether the editor is open.
pub type FirstLook = (Box<Me>, bool);

/// The editor of `?look=`, taken to the state asked for as in the game.
/// `calm`: the system asks for less motion.
pub fn look_demo(query: &str, calm: bool) -> Option<(Option<FirstLook>, LookEdit)> {
    let word = param(query, "look")?;
    let start = look(0, 2, 2, 1, NONE);
    let shirt = |shirt| Look { shirt, ..start };
    let (draft, answer) = match word {
        "first" | "first-editor" | "look" | "waiting" => (start, None),
        "first-dress" => (look(1, 0, 5, 3, NONE), None),
        "changed" => (look(2, 4, 1, 4, (false, true, false)), None),
        "bald" => (look(3, 5, 7, 7, (true, true, true)), None),
        "saving" => (shirt(6), None),
        "wait" => (shirt(2), Some(Err(LookRefusal::Wait))),
        "offline" => (shirt(5), Some(Err(LookRefusal::Network))),
        "saved" => (shirt(2), Some(Ok(()))),
        _ => return None,
    };
    let mut edit = LookEdit::new(start, calm);
    let first = word.starts_with("first");
    // "waiting": the profile before the room said how the player looks.
    if word == "waiting" {
        return Some((None, edit));
    }
    if !first {
        edit.follow(start);
    }
    edit.choose(|look| *look = draft);
    if word == "bald" {
        edit.face(1);
    }
    if word == "saving" || answer.is_some() {
        edit.start_save();
    }
    if let Some(answer) = answer {
        edit.answered(answer);
    }
    let me = Me {
        login: ACCOUNT_LOGIN.to_string(),
        name: None,
        lang: None,
        track: None,
        needs_profile: true,
        needs_terms: false,
        ban: None,
        mute: None,
        role: None,
        appeals: Vec::new(),
        reports_news: 0,
        name_reset: None,
    };
    Some((first.then(|| (Box::new(me), word != "first")), edit))
}

/// The form of `?terms=`, taken to the state asked for as in the game, and
/// how far the account's deletion is.
pub fn terms_demo(query: &str) -> Option<(TermsForm, DeleteStep)> {
    let word = param(query, "terms")?;
    let refusal = match word {
        "form" | "sending" | "delete" => None,
        "offline" => Some(ProfileRefusal::Network),
        "busy" => Some(ProfileRefusal::Unexpected),
        "stale" => Some(ProfileRefusal::Terms),
        "age" => Some(ProfileRefusal::Age),
        _ => return None,
    };
    let mut form = TermsForm::default();
    if word == "sending" {
        form.start();
    }
    if let Some(why) = refusal {
        form.refused(why);
    }
    let step = match word {
        "delete" => DeleteStep::Idle.press_delete(),
        _ => DeleteStep::Idle,
    };
    Some((form, step))
}

/// What `?sanction=` shows over the plaza.
pub enum SanctionDemo {
    /// The closed chat field, and its window with `why`.
    Mute { sanction: OwnSanction, why: bool },
    /// A banned guest's account button, and its window with `open`.
    Account { sanction: OwnSanction, open: bool },
}

pub fn sanction_demo(query: &str, now: u64) -> Option<SanctionDemo> {
    let made_up = |kind| made_up_sanction(kind, SANCTION_TEXT, now);
    let word = param(query, "sanction")?;
    match word {
        "mute" | "why" => Some(SanctionDemo::Mute {
            sanction: made_up(SanctionKind::ChatMute),
            why: word == "why",
        }),
        "back" | "back-open" => Some(SanctionDemo::Account {
            sanction: made_up(SanctionKind::Ban),
            open: word == "back-open",
        }),
        _ => None,
    }
}

/// `&appeal=`, with `?sanction=`: the player's appeal of it, taken to the
/// state asked for by the same steps as in the game.
pub fn appeal_demo(query: &str, now: u64) -> Option<Appeals> {
    const HOUR: u64 = 60 * 60;
    let word = param(query, "appeal")?;
    let mut appeals = Appeals::default();
    let told = |outcome| {
        vec![OwnAppeal {
            sanction: DEMO_SANCTION,
            kind: SanctionKind::Ban,
            sent_at: now - 2 * HOUR,
            outcome,
        }]
    };
    let from_me = match word {
        "sent" => told(None),
        "kept" => told(Some(AppealOutcome::Kept)),
        "lifted" => told(Some(AppealOutcome::Lifted)),
        _ => Vec::new(),
    };
    appeals.signed_in(ACCOUNT_LOGIN, from_me);
    if matches!(word, "sent" | "kept" | "lifted") {
        return Some(appeals);
    }
    appeals.open(DEMO_SANCTION);
    match word {
        "form" => return Some(appeals),
        "empty" => {}
        "long" => appeals.write("Foi uma piada entre amigos. ".repeat(20)),
        _ => appeals.write("Foi uma piada entre amigos, e eu já pedi desculpas.".to_string()),
    }
    let sent = appeals.send();
    let answer = match word {
        "empty" | "long" | "sending" => return Some(appeals),
        "sent-now" => Ok(()),
        "already" => Err(ModError::AlreadyAppealed),
        "ended" => Err(ModError::NotActive),
        "gone" => Err(ModError::NotFound),
        "signed-out" => Err(ModError::SignedOut),
        "busy" => Err(ModError::Busy),
        "offline" => Err(ModError::Offline),
        "broken" => Err(ModError::Broken),
        "refused" => Err(ModError::Refused),
        _ => return None,
    };
    let (n, _) = sent?;
    appeals.came(n, answer);
    Some(appeals)
}

/// `&reports=`, with `?social&account`: the player's reports. `news` leaves
/// the profile open, with the mark on its entry.
pub fn reports_demo(query: &str, now: u64) -> Option<MyReports> {
    let word = param(query, "reports")?;
    let mut mine = MyReports::default();
    let read = mine.ask_news();
    mine.news_came(ACCOUNT_LOGIN, read, 2);
    if word == "news" {
        return Some(mine);
    }
    let n = mine.open();
    let answer = match word {
        "loading" => return Some(mine),
        "list" => Ok(made_up_own_reports(now)),
        "empty" => Ok(Vec::new()),
        "failed" => Err(ModError::Offline),
        "banned" => Err(ModError::Banned),
        _ => return None,
    };
    if mine.came(n, answer).is_some() {
        mine.seen(n, true);
    }
    Some(mine)
}

/// Each way a report can stand, with a long text and with none, with each
/// category and without one, some answers new, and enough of them to scroll.
fn made_up_own_reports(now: u64) -> Vec<OwnReport> {
    const DAY: u64 = 24 * 60 * 60;
    let outcomes = [
        ReportOutcome::Open,
        ReportOutcome::Acted,
        ReportOutcome::NotActed,
    ];
    // Book ch. 13 (iterators): `cycle` starts the three again when they end,
    // and `zip` stops with the days.
    (0_i64..9)
        .zip(outcomes.into_iter().cycle())
        .map(|(day, outcome)| OwnReport {
            id: 60 - day,
            // One more row than there are categories: the last has none.
            category: usize::try_from(day)
                .ok()
                .and_then(|n| ReportCategory::ALL.get(n).copied()),
            reported_at: now - day.unsigned_abs() * DAY - 2 * 60 * 60,
            place: if day == 2 {
                ReportPlace::Other
            } else {
                ReportPlace::Room {
                    name: RoomName {
                        key: RoomKind::Plaza,
                        n: 1,
                        lang: Lang::Pt,
                        place: None,
                    },
                }
            },
            details: match day {
                0 => Some("Já é a terceira vez hoje. <b>Olhem</b>".to_string()),
                1 => Some("kkkk".repeat(60)),
                _ => None,
            },
            outcome,
            new: (1..=2).contains(&day),
        })
        .collect()
}

/// What `?moderation=` shows. Both programs read it: the page opens the menu,
/// its own window or the panel, and the panel draws the desk.
pub struct ModerationDemo {
    pub role: Role,
    pub shown: ModerationShown,
}

pub enum ModerationShown {
    /// The account menu, with the entry of the panel.
    Menu,
    /// The page's own window, while there is no panel, and whether a text
    /// waits in the chat.
    Loading { window: PanelWindow, unsent: bool },
    /// The panel. Book ch. 15 (`Box`): a desk is far larger than the other
    /// two, and every value of an enum takes the room of its largest.
    Panel(Box<Desk>),
}

impl ModerationDemo {
    /// What the panel draws, if this is about the panel.
    pub fn desk(self) -> Option<Desk> {
        match self.shown {
            ModerationShown::Panel(desk) => Some(*desk),
            _ => None,
        }
    }
}

/// The number of the report `?moderation=` opens.
const DEMO_REPORT: i64 = 37;

/// The page's own window for the `load-` words, as the Designer's reference
/// names them, and whether a text waits in the chat.
fn loading_demo(word: &str) -> Option<(PanelWindow, bool)> {
    let failed = PanelWindow::Failed;
    let demo = match word {
        "load-wait" => (PanelWindow::Waiting { since: 0.0 }, false),
        "load-fail" => (failed(Why::Broken), false),
        "load-stale" => (failed(Why::OtherVersion), false),
        "load-stale-draft" => (failed(Why::OtherVersion), true),
        _ => return None,
    };
    Some(demo)
}

/// `?build=load-…`: the same window for the project panel.
pub fn project_loading(query: &str) -> Option<(PanelWindow, bool)> {
    loading_demo(param(query, "build")?)
}

/// `?profile=load-…`: the same window for the profile.
pub fn profile_loading(query: &str) -> Option<(PanelWindow, bool)> {
    loading_demo(param(query, "profile")?)
}

/// What the profile shows instead of the server's answers. The page opens it
/// for the same queries, and its own program (`profile.rs`) makes this up.
pub struct ProfileDemo {
    pub tab: ProfileTab,
    pub rows: HiddenRows,
    pub step: DeleteStep,
    pub reports: Option<MyReports>,
    pub look: Option<LookEdit>,
}

/// The profile of `?look=`, `?social&account` or `?moderation=entry`. `calm`:
/// the system asks for less motion.
pub fn profile_demo(query: &str, now: u64, calm: bool) -> Option<ProfileDemo> {
    let mut demo = ProfileDemo {
        tab: ProfileTab::You,
        rows: HiddenRows::Loading,
        step: DeleteStep::Idle,
        reports: None,
        look: None,
    };
    if let Some((None, edit)) = look_demo(query, calm) {
        demo.tab = ProfileTab::Look;
        demo.look = Some(edit);
    } else if let Some(social) = Social::from_query(query).filter(|social| social.account) {
        demo.tab = social.tab.unwrap_or_default();
        demo.rows = HiddenRows::Loaded(social.hidden_rows());
        if let Some(understood) = social.delete {
            demo.step = DeleteStep::Confirming { understood };
        }
        demo.reports = reports_demo(query, now);
    } else if param(query, "moderation") == Some("entry") {
        demo.rows = HiddenRows::Loaded(Vec::new());
    } else {
        return None;
    }
    Some(demo)
}

/// `?moderation=`: the panel, taken to the state asked for by the same steps
/// as in the game, with made-up answers.
pub fn moderation_demo(query: &str, now: u64) -> Option<ModerationDemo> {
    let word = param(query, "moderation")?;
    let role = match param(query, "role") {
        Some("moderator") => Role::Moderator,
        _ => Role::Owner,
    };
    if word == "entry" {
        let shown = ModerationShown::Menu;
        return Some(ModerationDemo { role, shown });
    }
    if let Some((window, unsent)) = loading_demo(word) {
        let shown = ModerationShown::Loading { window, unsent };
        return Some(ModerationDemo { role, shown });
    }
    let done = |desk| {
        let shown = ModerationShown::Panel(Box::new(desk));
        Some(ModerationDemo { role, shown })
    };
    let mut desk = Desk::default();
    let page = desk.open();
    let answer = match word {
        "empty" => Ok(Vec::new()),
        "failed" => Err(ModError::Offline),
        "ended" => Err(ModError::NoRole),
        _ => Ok(made_up_queue(now)),
    };
    desk.page_came(page.n, answer);
    if matches!(word, "queue" | "empty" | "failed" | "ended") {
        return done(desk);
    }
    if word.starts_with("history") || word.starts_with("lift") {
        history_demo(&mut desk, word, role, now)?;
        return done(desk);
    }
    if word.starts_with("team") {
        team_demo(&mut desk, word, role, now)?;
        return done(desk);
    }
    if word.starts_with("appeal") {
        appeals_demo(&mut desk, word, role, now)?;
        return done(desk);
    }
    if word.starts_with("question") {
        questions_demo(&mut desk, word, role, now)?;
        return done(desk);
    }
    if word.starts_with("held") || word.starts_with("release") {
        held_demo(&mut desk, word, role, now)?;
        return done(desk);
    }

    let mut report = made_up_report(now);
    if matches!(word, "gone" | "gone-form" | "hold-gone") {
        report.reported = None;
    }
    let ask = desk.open_report(DEMO_REPORT);
    desk.report_came(ask.n, Ok(report));
    if matches!(word, "report" | "gone") {
        return done(desk);
    }
    if word.starts_with("hold") {
        hold_demo(&mut desk, word, role, now)?;
        return done(desk);
    }

    desk.decide(role);
    if word == "gone-form" {
        return done(desk);
    }
    desk.edit(|form| {
        form.choose(match word {
            "mute" => Action::Mute,
            "reset" | "confirm-reset" => Action::ResetName,
            _ => Action::Ban,
        });
        form.choose_length(SanctionLength::Days7);
        form.rule = Some(ReportCategory::Harassment);
        form.message = SANCTION_TEXT.to_string();
    });
    if matches!(word, "ban" | "mute" | "reset") {
        return done(desk);
    }

    desk.review();
    if matches!(word, "confirm" | "confirm-reset") {
        return done(desk);
    }
    let answer = match word {
        "offline" => Err(ModError::Offline),
        "decided" => Err(ModError::AlreadyDecided),
        _ => return None,
    };
    let sent = desk.confirm()?;
    // A decided report asks for the queue again.
    if let Some(Ask::Queue(page)) = desk.decided(sent.n, answer) {
        let mut rows = made_up_queue(now);
        rows.retain(|row| row.id != DEMO_REPORT);
        desk.page_came(page.n, Ok(rows));
    }
    done(desk)
}

/// Takes `desk` to the state `word` of the history.
// Book ch. 6 and 9 (`Option` and `?`): `None` for a word that is no state,
// and each `?` stops at a step that was refused.
fn history_demo(desk: &mut Desk, word: &str, role: Role, now: u64) -> Option<()> {
    let Ask::History(page) = desk.open_tab(Tab::History, Some(role))? else {
        return None;
    };
    let rows = made_up_history(now, role);
    let answer = match word {
        "history-loading" => return Some(()),
        "history-empty" => Ok(Vec::new()),
        "history-failed" => Err(ModError::Offline),
        _ => Ok(rows.clone()),
    };
    desk.history_came(page.n, answer);
    match word {
        "history" | "history-empty" | "history-failed" => return Some(()),
        "history-stale" => {
            let page = desk.refresh_history()?;
            desk.history_came(page.n, Err(ModError::Offline));
            return Some(());
        }
        "lift" | "lift-failed" | "lifted" => {
            desk.ask_lift(DEMO_LIFT, now);
        }
        _ => return None,
    }
    if word == "lift" {
        return Some(());
    }
    let sent = desk.lift()?;
    if word == "lift-failed" {
        let page = desk.lifted(sent.n, Err(ModError::Offline))?;
        desk.history_came(page.n, Err(ModError::Offline));
        return Some(());
    }
    let page = desk.lifted(sent.n, Ok(()))?;
    let mut rows = rows;
    for row in &mut rows {
        if row.id == DEMO_LIFT
            && let Some(sanction) = &mut row.sanction
        {
            sanction.lifted_at = Some(now);
        }
    }
    desk.history_came(page.n, Ok(rows));
    Some(())
}

/// The same for the appeals that wait, which only an owner sees.
fn appeals_demo(desk: &mut Desk, word: &str, role: Role, now: u64) -> Option<()> {
    let Ask::Appeals(page) = desk.open_tab(Tab::Appeals, Some(role))? else {
        return None;
    };
    let rows = if word.starts_with("appeals-more") {
        full_appeals_page(now)
    } else {
        made_up_appeals(now)
    };
    let answer = match word {
        "appeals-loading" => return Some(()),
        "appeals-empty" => Ok(Vec::new()),
        "appeals-failed" => Err(ModError::Offline),
        _ => Ok(rows.clone()),
    };
    desk.appeals_came(page.n, answer);
    let id = rows[0].id;
    let outcome = match word {
        "appeals" | "appeals-empty" | "appeals-failed" | "appeals-more" => return Some(()),
        "appeals-stale" => {
            let page = desk.refresh_appeals()?;
            desk.appeals_came(page.n, Err(ModError::Offline));
            return Some(());
        }
        "appeals-more-loading" | "appeals-more-failed" => {
            let page = desk.more_appeals()?;
            if word == "appeals-more-failed" {
                desk.appeals_came(page.n, Err(ModError::Offline));
            }
            return Some(());
        }
        "appeal-report" | "appeal-report-gone" | "appeal-report-failed" => {
            let ask = desk.open_appeal_report(id)?;
            let answer = match word {
                "appeal-report" => Ok(made_up_report(now)),
                "appeal-report-gone" => Err(ModError::NotFound),
                _ => Err(ModError::Offline),
            };
            if let Some(Ask::Appeals(page)) = desk.report_came(ask.n, answer) {
                desk.appeals_came(page.n, Ok(rows));
            }
            return Some(());
        }
        "appeal-lift" | "appeal-lifted" => AppealOutcome::Lifted,
        "appeal-keep" | "appeal-kept" | "appeal-offline" | "appeal-decided" | "appeal-ended" => {
            AppealOutcome::Kept
        }
        _ => return None,
    };
    desk.ask_appeal(id, outcome);
    let answer = match word {
        "appeal-keep" | "appeal-lift" => return Some(()),
        "appeal-offline" => Err(ModError::Offline),
        "appeal-decided" => Err(ModError::AlreadyDecided),
        "appeal-ended" => Err(ModError::NotActive),
        _ => Ok(()),
    };
    let sent = desk.decide_appeal()?;
    let page = desk.appeal_decided(sent.n, answer)?;
    let mut rows = rows;
    if answer != Err(ModError::Offline) {
        rows.retain(|row| row.id != id);
    }
    desk.appeals_came(page.n, Ok(rows));
    Some(())
}

/// Three appeals: of a ban with its report, of a mute without one, and one
/// with every text as long as it can be.
fn made_up_appeals(now: u64) -> Vec<AppealEntry> {
    const DAY: u64 = 24 * 60 * 60;
    let appeal = |id: i64, name: &str, text: &str, kind| AppealEntry {
        id,
        name: name.to_string(),
        sent_at: now - 3 * 60 * 60,
        text: text.to_string(),
        sanction: SanctionView {
            id,
            kind,
            rule: ReportCategory::Harassment,
            starts_at: now - DAY,
            ends_at: now + 6 * DAY,
            lifted_at: None,
        },
        message: SANCTION_TEXT.to_string(),
        report_id: None,
    };
    let mut rows = vec![
        appeal(
            3,
            "Ana",
            "Foi uma piada entre amigos. <b>Podem ver</b> a conversa toda?",
            SanctionKind::Ban,
        ),
        appeal(5, "Caio", "Não fui eu.", SanctionKind::ChatMute),
        appeal(
            8,
            "WWWWWWWWWWWWWWWW",
            &"Peço que olhem de novo. ".repeat(20),
            SanctionKind::Ban,
        ),
    ];
    rows[0].report_id = Some(DEMO_REPORT);
    rows
}

/// A full page, so that "Load more" shows.
fn full_appeals_page(now: u64) -> Vec<AppealEntry> {
    let rows = made_up_appeals(now);
    // Book ch. 13 (iterators): the three again and again, each with an id of
    // its own.
    (0..30)
        .zip(rows.iter().cycle())
        .map(|(id, row)| AppealEntry { id, ..row.clone() })
        .collect()
}

/// The same for the reports of questions, which both roles see.
fn questions_demo(desk: &mut Desk, word: &str, role: Role, now: u64) -> Option<()> {
    let Ask::Questions(page) = desk.open_tab(Tab::Questions, Some(role))? else {
        return None;
    };
    let mut all = made_up_questions(now);
    let id = all.groups[0].reports[0].id;
    match word {
        "questions-loading" => return Some(()),
        "questions-one" => all.groups.truncate(1),
        "questions-empty" => all.groups.clear(),
        "questions-more" => all.more = true,
        _ => {}
    }
    let answer = match word {
        "questions-failed" => Err(ModError::Offline),
        _ => Ok(all.clone()),
    };
    desk.questions_came(page.n, answer);
    let answer = match word {
        "questions" | "questions-one" | "questions-empty" | "questions-failed"
        | "questions-more" => return Some(()),
        "questions-stale" => {
            let page = desk.refresh_questions()?;
            desk.questions_came(page.n, Err(ModError::Offline));
            return Some(());
        }
        "questions-closing" => {
            desk.close_question(id)?;
            return Some(());
        }
        "question-close-failed" => Err(ModError::Offline),
        "question-closed" => Ok(()),
        "question-already" => Err(ModError::AlreadyClosed),
        "question-gone" => Err(ModError::NotFound),
        _ => return None,
    };
    let sent = desk.close_question(id)?;
    let page = desk.question_closed(sent.n, answer)?;
    if answer != Err(ModError::Offline) {
        all.groups.remove(0);
    }
    desk.questions_came(page.n, Ok(all));
    Some(())
}

/// Three groups: of a variant, with reports of each kind; of an original
/// question, whose lesson changed since; and of a boss, with every text as
/// long as it can be and more reports than the page brings.
fn made_up_questions(now: u64) -> QuestionReports {
    const HOUR: u64 = 60 * 60;
    let report = |id: i64, place, category, text: Option<&str>| QuestionReportView {
        id,
        place,
        category,
        reported_at: now - 48 * HOUR + id.unsigned_abs() * HOUR,
        text: text.map(str::to_string),
        same_version: true,
    };
    let long = made_up_long_note();
    let mut changed = report(
        6,
        QuestionPlace::Review,
        QuestionCategory::Typo,
        Some("It says \"teh reply\"."),
    );
    changed.same_version = false;
    QuestionReports {
        groups: vec![
            QuestionGroup {
                source: "round-trip-time".to_string(),
                question: "c1-q2".to_string(),
                variant: Some("java".to_string()),
                lang: Lang::Pt,
                open: 3,
                reports: vec![
                    report(
                        2,
                        QuestionPlace::Chapter,
                        QuestionCategory::WrongAnswer,
                        Some("A outra opção <b>também</b> compila."),
                    ),
                    report(4, QuestionPlace::Review, QuestionCategory::Unclear, None),
                    report(
                        5,
                        QuestionPlace::Chapter,
                        QuestionCategory::Other,
                        Some("O código não cabe na tela."),
                    ),
                ],
            },
            QuestionGroup {
                source: "round-trip-time".to_string(),
                question: "c2-q1".to_string(),
                variant: None,
                lang: Lang::En,
                open: 1,
                reports: vec![changed],
            },
            QuestionGroup {
                source: "a-boss-with-a-very-long-name".to_string(),
                question: "p2-1".to_string(),
                variant: Some("typescript".to_string()),
                lang: Lang::En,
                open: 41,
                reports: vec![report(
                    9,
                    QuestionPlace::Boss,
                    QuestionCategory::Unclear,
                    Some(&long),
                )],
            },
        ],
        more: false,
    }
}

/// As much as a player can write about a question.
fn made_up_long_note() -> String {
    // Book ch. 13 (iterators): an endless text, cut at the limit.
    "Não entendi a pergunta. "
        .chars()
        .cycle()
        .take(lambdaria_shared::report::MAX_REPORT_DETAILS_CHARS)
        .collect()
}

/// The same for the moderators, which only an owner sees.
fn team_demo(desk: &mut Desk, word: &str, role: Role, now: u64) -> Option<()> {
    let Ask::Team(page) = desk.open_tab(Tab::Team, Some(role))? else {
        return None;
    };
    let mut rows = made_up_team(now);
    let answer = match word {
        "team-loading" => return Some(()),
        "team-empty" => Ok(Vec::new()),
        "team-failed" => Err(ModError::Offline),
        _ => Ok(rows.clone()),
    };
    desk.team_came(page.n, answer);
    match word {
        "team" | "team-empty" | "team-failed" => return Some(()),
        "team-stale" => {
            let page = desk.refresh_team()?;
            desk.team_came(page.n, Err(ModError::Offline));
            return Some(());
        }
        "team-remove" | "team-remove-failed" => {
            desk.ask_removal(&rows[0].handle);
            if word == "team-remove-failed" {
                let sent = desk.remove()?;
                let page = desk.removed(sent.n, Err(ModError::Offline))?;
                desk.team_came(page.n, Err(ModError::Offline));
            }
            return Some(());
        }
        "team-unknown" | "team-add" | "team-added" | "team-add-failed" => {}
        _ => return None,
    }
    let name = "Maria".to_string();
    desk.type_login("maria-dev".to_string());
    let sent = desk.find()?;
    if word == "team-unknown" {
        desk.appointed(sent.n, Err(ModError::UnknownLogin));
        return Some(());
    }
    let preview = Appointment {
        name: name.clone(),
        stored: false,
    };
    desk.appointed(sent.n, Ok(preview));
    if word == "team-add" {
        return Some(());
    }
    let sent = desk.add()?;
    if word == "team-add-failed" {
        let page = desk.appointed(sent.n, Err(ModError::Offline))?;
        desk.team_came(page.n, Err(ModError::Offline));
        return Some(());
    }
    rows.push(ModeratorView {
        handle: "c3".to_string(),
        name: name.clone(),
        appointed_at: now,
    });
    let page = desk.appointed(sent.n, Ok(Appointment { name, stored: true }))?;
    desk.team_came(page.n, Ok(rows));
    Some(())
}

/// The held reports, which only an owner has.
fn held_demo(desk: &mut Desk, word: &str, role: Role, now: u64) -> Option<()> {
    let page = desk.open_held(Some(role))?;
    let decided = matches!(word, "held-report-decided" | "release-deletes-decided");
    let status = if decided {
        ReportStatus::Acted
    } else {
        ReportStatus::Open
    };
    let mut rows = made_up_held(now);
    if word.starts_with("held-more") {
        rows = full_held_page(now);
    }
    for row in rows.iter_mut().filter(|row| row.id == DEMO_REPORT) {
        row.status = status;
        row.release_deletes = word.starts_with("release-deletes");
    }
    let answer = match word {
        "held-loading" => return Some(()),
        "held-empty" => Ok(Vec::new()),
        "held-failed" => Err(ModError::Offline),
        _ => Ok(rows.clone()),
    };
    desk.held_came(page.n, answer);
    match word {
        "held" | "held-empty" | "held-failed" | "held-more" => return Some(()),
        "held-stale" => {
            let page = desk.refresh_held()?;
            desk.held_came(page.n, Err(ModError::Offline));
            return Some(());
        }
        "held-more-loading" | "held-more-failed" => {
            let page = desk.more_held()?;
            if word == "held-more-failed" {
                desk.held_came(page.n, Err(ModError::Offline));
            }
            return Some(());
        }
        _ => {}
    }

    let mut report = ReportDetail {
        status,
        ..made_up_held_report(now)
    };
    if matches!(word, "held-report-gone" | "release-gone") {
        report.reported = None;
    }
    let ask = desk.open_held_report(DEMO_REPORT);
    let answer = match word {
        "held-no-key" => Err(ModError::NoHoldKey),
        "held-cannot-open" => Err(ModError::CannotOpen),
        "held-not-found" => Err(ModError::NotFound),
        _ => Ok(report),
    };
    let after = desk.report_came(ask.n, answer);
    let without = |mut rows: Vec<HeldSummary>| {
        rows.retain(|row| row.id != DEMO_REPORT);
        rows
    };
    match word {
        "held-not-found" => return came_again(desk, after?, Ok(without(rows))),
        "held-no-key"
        | "held-cannot-open"
        | "held-report"
        | "held-report-gone"
        | "held-report-decided" => return Some(()),
        "held-decide" | "held-decided" => {
            desk.decide(role);
            if word == "held-decided" {
                desk.edit(|form| form.choose(Action::Dismiss));
                desk.review();
                let sent = desk.confirm()?;
                let after = desk.decided(sent.n, Ok(()))?;
                for row in rows.iter_mut().filter(|row| row.id == DEMO_REPORT) {
                    row.status = ReportStatus::Dismissed;
                }
                return came_again(desk, after, Ok(rows));
            }
            return Some(());
        }
        _ => {}
    }

    let answer = match word {
        "release" | "release-gone" | "release-deletes" | "release-deletes-decided" => None,
        "release-done" => Some(Ok(())),
        "release-no-key" => Some(Err(ModError::NoHoldKey)),
        "release-cannot-open" => Some(Err(ModError::CannotOpen)),
        "release-offline" => Some(Err(ModError::Offline)),
        "release-already" => Some(Err(ModError::NotHeld)),
        _ => return None,
    };
    desk.ask_hold(Some(role));
    let Some(answer) = answer else {
        return Some(());
    };
    let sent = desk.hold()?;
    let after = desk.held_changed(sent.n, answer)?;
    let rows = if matches!(answer, Ok(()) | Err(ModError::NotHeld)) {
        without(rows)
    } else {
        rows
    };
    came_again(desk, after, Ok(rows))
}

/// Gives the held reports `rows` as the answer to `ask`.
fn came_again(desk: &mut Desk, ask: Ask, rows: Result<Vec<HeldSummary>, ModError>) -> Option<()> {
    let Ask::Held(page) = ask else {
        return None;
    };
    desk.held_came(page.n, rows);
    Some(())
}

/// The report on the screen is held, or not.
fn hold_demo(desk: &mut Desk, word: &str, role: Role, now: u64) -> Option<()> {
    let answer = match word {
        "hold" | "hold-gone" => None,
        "hold-done" => Some(Ok(())),
        "hold-no-key" => Some(Err(ModError::NoHoldKey)),
        "hold-cannot-seal" => Some(Err(ModError::CannotSeal)),
        "hold-offline" => Some(Err(ModError::Offline)),
        "hold-already" => Some(Err(ModError::AlreadyHeld)),
        _ => return None,
    };
    desk.ask_hold(Some(role));
    // For a moderator there is nothing to confirm.
    if desk.step() != Step::Hold {
        return None;
    }
    let Some(answer) = answer else {
        return Some(());
    };
    let sent = desk.hold()?;
    match desk.held_changed(sent.n, answer)? {
        Ask::Report(ask) => {
            desk.report_came(ask.n, Ok(made_up_held_report(now)));
        }
        Ask::Queue(page) => {
            let mut rows = made_up_queue(now);
            rows.retain(|row| answer.is_err() || row.id != DEMO_REPORT);
            desk.page_came(page.n, Ok(rows));
        }
        _ => return None,
    }
    Some(())
}

/// The held reports of `?moderation=held`: one of each status, and the one
/// the other words open.
fn made_up_held(now: u64) -> Vec<HeldSummary> {
    const DAY: u64 = 24 * 60 * 60;
    let row = |id, made: u64, held: u64, status| HeldSummary {
        id,
        reported_at: now - made * DAY,
        held_at: now - held * DAY,
        status,
        release_deletes: false,
    };
    vec![
        row(18, 19, 17, ReportStatus::Acted),
        row(21, 13, 13, ReportStatus::Dismissed),
        row(DEMO_REPORT, 2, 0, ReportStatus::Open),
        row(41, 0, 0, ReportStatus::Open),
    ]
}

/// A full page of them, for "Show 30 more".
fn full_held_page(now: u64) -> Vec<HeldSummary> {
    let few = made_up_held(now);
    // Book ch. 13 (`cycle`): the same four again and again, with other
    // numbers.
    (101..=130)
        .zip(few.iter().cycle())
        .map(|(id, row)| HeldSummary { id, ..row.clone() })
        .collect()
}

/// The report of `?moderation=`, held.
fn made_up_held_report(now: u64) -> ReportDetail {
    ReportDetail {
        held: true,
        held_name: Some("Ana".to_string()),
        ..made_up_report(now)
    }
}

/// The entry `?moderation=lift` lifts.
const DEMO_LIFT: i64 = 99;

/// The history of `?moderation=history`: a full page for an owner, with every
/// kind of entry; for a moderator, only what one can do.
fn made_up_history(now: u64, role: Role) -> Vec<HistoryEntry> {
    const HOUR: u64 = 60 * 60;
    const DAY: u64 = 24 * HOUR;
    let entry = |id: i64, ago: u64, action, target: Option<&str>| HistoryEntry {
        id,
        at: now - ago,
        action,
        // One moderator whose account is gone.
        actor: (id % 7 != 0).then(|| if id % 2 == 0 { "Caio" } else { "Lia" }.to_string()),
        target: target.map(str::to_string),
        report_id: None,
        sanction: None,
    };
    let given = |entry: HistoryEntry, kind, days: u64, lifted_at| HistoryEntry {
        sanction: Some(SanctionView {
            id: entry.id,
            kind,
            rule: ReportCategory::Harassment,
            starts_at: entry.at,
            ends_at: entry.at + days * DAY,
            lifted_at,
        }),
        ..entry
    };
    let (ana, long) = (Some("Ana"), Some("WWWWWWWWWWWWWWWW"));
    let mute = SanctionKind::ChatMute;
    let mut rows = vec![
        entry(100, HOUR, ModAction::Viewed, ana),
        given(
            entry(DEMO_LIFT, 2 * HOUR, ModAction::Sanctioned, ana),
            SanctionKind::Ban,
            7,
            None,
        ),
        given(
            entry(98, 3 * HOUR, ModAction::Sanctioned, long),
            mute,
            1,
            None,
        ),
        entry(97, DAY, ModAction::Dismissed, None),
        given(
            entry(96, 2 * DAY, ModAction::Lifted, Some("Bia")),
            mute,
            7,
            Some(now - 2 * DAY),
        ),
        given(
            entry(95, 3 * DAY, ModAction::Sanctioned, Some("Bia")),
            mute,
            7,
            Some(now - 2 * DAY),
        ),
        entry(94, 4 * DAY, ModAction::ModeratorAdded, Some("Caio")),
        entry(93, 5 * DAY, ModAction::ModeratorRemoved, Some("Duda")),
        given(
            entry(92, 6 * DAY, ModAction::AppealDecided, Some("Gabi")),
            SanctionKind::Ban,
            30,
            None,
        ),
        given(
            entry(91, 7 * DAY, ModAction::AppealDecided, Some("Nina")),
            SanctionKind::Ban,
            30,
            Some(now - 7 * DAY),
        ),
        entry(90, 8 * DAY, ModAction::NameReset, ana),
        entry(89, 9 * DAY, ModAction::Held, ana),
        entry(88, 9 * DAY, ModAction::Released, ana),
    ];
    if role == Role::Moderator {
        rows.retain(|row| {
            matches!(
                row.action,
                ModAction::Viewed
                    | ModAction::Dismissed
                    | ModAction::Sanctioned
                    | ModAction::Lifted
            )
        });
    }
    let missing = 30 - rows.len() as i64;
    rows.extend((0..missing).map(|n| entry(80 - n, 10 * DAY, ModAction::Viewed, Some("Rui"))));
    rows
}

/// The moderators of `?moderation=team`.
fn made_up_team(now: u64) -> Vec<ModeratorView> {
    const DAY: u64 = 24 * 60 * 60;
    let member = |handle: &str, name: &str, days: u64| ModeratorView {
        handle: handle.to_string(),
        name: name.to_string(),
        appointed_at: now - days * DAY,
    };
    vec![member("a1", "Lia", 40), member("b2", "WWWWWWWWWWWWWWWW", 3)]
}

/// The queue of `?moderation=`: a full page, the child-safety report first.
fn made_up_queue(now: u64) -> Vec<ReportSummary> {
    let categories = [
        Some(ReportCategory::Harassment),
        Some(ReportCategory::Spam),
        Some(ReportCategory::PersonalInfo),
        None,
    ];
    let row = |id: i64, category, place| ReportSummary {
        id,
        category,
        reported_at: now - (80 - id as u64) * 60 * 60,
        place,
    };
    let room = |key, n| ReportPlace::Room {
        name: RoomName {
            key,
            n,
            lang: Lang::Pt,
            place: None,
        },
    };
    let mut rows = vec![row(
        41,
        Some(ReportCategory::ChildSafety),
        room(RoomKind::Plaza, 1),
    )];
    // Book ch. 13 (`cycle`): the categories again and again, one for each
    // report.
    let ids = (DEMO_REPORT..).filter(|id| *id != 41).take(29);
    rows.extend(
        ids.zip(categories.into_iter().cycle())
            .map(|(id, category)| {
                let place = match id % 3 {
                    0 => ReportPlace::Other,
                    1 => room(RoomKind::StudyRoom, 2),
                    _ => room(RoomKind::Plaza, 1),
                };
                row(id, category, place)
            }),
    );
    rows
}

/// The report of `?moderation=`: every part filled in, with a long word, a
/// link and a tag, which must stay text.
fn made_up_report(now: u64) -> ReportDetail {
    const DAY: u64 = 24 * 60 * 60;
    let line = |sender: &str, text: &str, ago: u64, reported| ContextLineView {
        sender: sender.to_string(),
        text: text.to_string(),
        at: now - ago,
        reported,
    };
    let past = |id, kind, rule, ago: u64, days: u64, lifted_at| SanctionView {
        id,
        kind,
        rule,
        starts_at: now - ago * DAY,
        ends_at: now - (ago - days) * DAY,
        lifted_at,
    };
    ReportDetail {
        id: DEMO_REPORT,
        category: Some(ReportCategory::Harassment),
        reported_at: now - 2 * 60 * 60,
        place: ReportPlace::Room {
            name: RoomName {
                key: RoomKind::StudyRoom,
                n: 2,
                lang: Lang::Pt,
                place: None,
            },
        },
        details: Some("Já é a terceira vez hoje. <b>Olhem</b> https://exemplo.test".to_string()),
        status: ReportStatus::Open,
        held: false,
        message: None,
        context: vec![
            line("Lia", "alguém me ajuda com o borrow checker?", 7_290, false),
            line("Caio", "claro, manda o código", 7_270, false),
            line("Ana", "você é burra demais pra isso kkkk", 7_250, true),
            line("", "para com isso", 7_230, false),
            line("Lia", &"poxa".repeat(24), 7_210, false),
        ],
        reported: Some(ReportedPlayer {
            name: "Ana".to_string(),
            account_days: 12,
            sanctions: vec![
                past(1, SanctionKind::ChatMute, ReportCategory::Spam, 9, 1, None),
                past(
                    2,
                    SanctionKind::Ban,
                    ReportCategory::Harassment,
                    8,
                    7,
                    Some(now - 5 * DAY),
                ),
            ],
        }),
        held_name: None,
        reporter_name: "Lia".to_string(),
        reporter_dismissed: 3,
    }
}

/// The value of `name=` in a URL query, if any.
fn param<'q>(query: &'q str, name: &str) -> Option<&'q str> {
    query
        .trim_start_matches('?')
        .split('&')
        .find_map(|pair| pair.strip_prefix(name)?.strip_prefix('='))
}

/// A marker by its name in `?masters=`.
fn marker_named(name: &str) -> Option<Marker> {
    match name {
        "new" => Some(Marker::New),
        "done" => Some(Marker::Done),
        "review" => Some(Marker::Review),
        "none" => Some(Marker::None),
        _ => None,
    }
}

/// `?map=island_jvm` (M4 Task 13): the island whose map is forced, so its
/// masters stand on it. On the generic maps (M4 Task 17), `&isl=rust/ownership`
/// says which island they show (the core's first one when it is left out),
/// so its masters stand there and the map takes its track's tint.
pub fn forced_island(query: &str) -> Option<IslandRef> {
    let id = crate::scene::parse_map(query)?;
    if id == map::ISLAND_JVM || id == map::ARENA_JVM {
        return IslandRef::new(Track::Java, "jvm").ok();
    }
    if id == map::ISLAND_GENERIC || id == map::ARENA_GENERIC {
        let key = param(query, "isl").unwrap_or("core/networking");
        return IslandRef::try_from(key.to_string()).ok();
    }
    None
}

/// The room of a forced map's made-up `Welcome`: the plaza's name, but an
/// island or arena with its island on the generic maps, so the scene
/// knows the island and draws it in its tint (M4 Task 17).
fn forced_room(query: &str) -> RoomName {
    let generic = match crate::scene::parse_map(query) {
        Some(map::ISLAND_GENERIC) => Some(RoomKind::Island),
        Some(map::ARENA_GENERIC) => Some(RoomKind::Arena),
        _ => None,
    };
    let (key, place) = match generic {
        Some(key) => (key, forced_island(query)),
        None => (RoomKind::Plaza, None),
    };
    RoomName {
        key,
        n: 1,
        lang: Lang::Pt,
        place,
    }
}

/// `?arena=shut|open|1|2|done` (M4 Task 14): a made-up progress on
/// `island`, for screenshots without a server: nothing done (`shut`), all
/// its masters done (`open` and `1`, the first boss next), the first boss
/// beaten too (`2`), or every boss beaten (`done`). The server never sees
/// it; the door and the dais just draw from it.
pub fn arena_progress(query: &str, outline: &Outline, island: &IslandRef) -> Option<Progress> {
    let beaten = match param(query, "arena")? {
        "shut" => return Some(Progress::default()),
        "open" | "1" => 0,
        "2" => 1,
        "done" => usize::MAX,
        _ => return None,
    };
    let found = outline
        .tracks
        .iter()
        .flat_map(|track| &track.islands)
        .find(|candidate| &candidate.island == island)?;
    let mut progress = Progress::default();
    for master in &found.masters {
        let done = ChapterProgress {
            required_done: master.required_chapters,
            extra_done: false,
        };
        progress.chapters.insert(master.id.clone(), done);
    }
    progress
        .bosses
        .extend(found.bosses.iter().take(beaten).map(|boss| boss.id.clone()));
    Some(progress)
}

/// `?talk=<k>` (M4 Task 13): the island's master `k` (from 1) talks to you
/// once the outline is here, as after a walk to it.
pub fn talk_to(query: &str) -> Option<usize> {
    param(query, "talk")?.parse().ok().filter(|k| *k >= 1)
}

/// The first id of the demo guests, far above the server's.
const FIRST_ID: u32 = 900_000;

/// The tile `at=x,y` of a URL query names, if any.
fn parse_at(query: &str) -> Option<TilePos> {
    let (x, y) = query
        .trim_start_matches('?')
        .split('&')
        .find_map(|pair| pair.strip_prefix("at="))?
        .split_once(',')?;
    Some(TilePos {
        x: x.parse().ok()?,
        y: y.parse().ok()?,
    })
}

/// `?map=<id>`: the `Welcome` a server would send on `map`, made here, with
/// only you in it, on the tile `query`'s `at=x,y` names, or else at its
/// spawn or, in a room (no spawn), in front of its door, as you would
/// arrive. You are "Lia", the debug account's name.
pub fn map_welcome(map: &Map, query: &str) -> ServerMsg {
    let door_front = map
        .objects()
        .iter()
        .find_map(|o| o.door.as_ref())
        .map(|d| d.front);
    let at = parse_at(query)
        .filter(|p| p.x < map.width() && p.y < map.height())
        .or(map.spawn())
        .or(door_front)
        .unwrap_or_else(|| spawn_of(map));
    let you = PlayerId(FIRST_ID);
    // `&others=x,y;x,y` (M4 Task 16): other players standing on those
    // tiles, for the minimap's teal dots.
    let names = ["Ana", "Caio", "Duda", "Enzo", "Gabi", "Kai"];
    let others = param(query, "others")
        .into_iter()
        .flat_map(|list| list.split(';'))
        .filter_map(|pair| parse_at(&format!("at={pair}")))
        .filter(|p| map.is_walkable(*p))
        .zip(names.iter().cycle())
        .enumerate()
        .map(|(n, (pos, name))| PlayerView {
            id: PlayerId(FIRST_ID + 100 + n as u32),
            name: (*name).to_string(),
            look: look(2, 1, 4, 3, NONE),
            pos,
            seat: None,
            studying: None,
        });
    let mut players = vec![PlayerView {
        id: you,
        name: ACCOUNT_NAME.to_string(),
        look: look(1, 1, 2, 3, NONE),
        pos: at,
        seat: None,
        studying: None,
    }];
    players.extend(others);
    ServerMsg::Welcome {
        you,
        room: forced_room(query),
        players,
    }
}

/// One cell of the art sheet: `look`'s floor layer and standing picture on
/// a patch of `ground`, by day or by night, in a buffer with room for the
/// tallest rise (the wall banner's 60 px).
fn art_cell(look: &ArtLook, ground: Rgba, night_time: bool) -> Pixels {
    let (w, h) = (i32::from(look.size.0) * TILE, i32::from(look.size.1) * TILE);
    let (side, head) = (8, 72);
    let mut cell = Pixels::new(w + 2 * side, h + head + side, (side, head));
    cell.rect(-side, -head, w + 2 * side, h + head + side, ground);
    let layers = objects::render(look, night_time);
    cell.draw(&layers.under, 0, 0);
    if let Some(upper) = &layers.upper {
        cell.draw(upper, 0, 0);
    }
    if night_time {
        night::apply(&mut cell, &layers.lights, NIGHT_PLAZA);
    }
    cell
}

/// `?artSheet`: the island and arena art, at the largest whole zoom that
/// fits the canvas's width, one row each (no captions; the screenshot
/// notes name them):
/// 1. every new object kind alone: coffee bush, sack pile, barrel, port
///    sign, drying floor, boat, roaster shed, brazier, dais, floor mark,
///    wall banner;
/// 2. the boat's four frames;
/// 3. the brazier's three frames, then the roaster smoke's three;
/// 4. the four drying floors;
/// 5. the four building variants: `arena:jvm`, `study_room:clay`,
///    `house_small:clay`, `house_small:clay_dark`.
pub fn draw_art_sheet(canvas: &HtmlCanvasElement, ctx: &CanvasRenderingContext2d, night: bool) {
    let island_map = map::maps().get(map::ISLAND_JVM);
    let arena_map = map::maps().get(map::ARENA_JVM);
    // Book ch. 13 (closures): finds the look of the first object of `kind`
    // (and `variant`) on the island or in the arena.
    let find = |kind: ObjectKind, variant: Option<&str>| -> Option<ArtLook> {
        [island_map, arena_map].into_iter().flatten().find_map(|m| {
            m.objects()
                .iter()
                .find(|o| o.kind == kind && (variant.is_none() || o.variant.as_deref() == variant))
                .map(|o| ArtLook::of(m, o))
        })
    };
    let frames = |kind| find(kind, None).map(|l| l.frames()).unwrap_or_default();
    let ground = |kind: ObjectKind| match kind {
        ObjectKind::Boat => WATER,
        ObjectKind::Brazier | ObjectKind::Dais | ObjectKind::FloorMark => island::SLAB,
        ObjectKind::WallBanner => island::WALL_STONE,
        _ => GRASS,
    };
    let kinds = [
        ObjectKind::CoffeeBush,
        ObjectKind::SackPile,
        ObjectKind::Barrel,
        ObjectKind::PortSign,
        ObjectKind::DryingFloor,
        ObjectKind::Boat,
        ObjectKind::RoasterShed,
        ObjectKind::Brazier,
        ObjectKind::Dais,
        ObjectKind::FloorMark,
        ObjectKind::WallBanner,
    ];
    let mut rows: Vec<Vec<ArtLook>> = vec![
        kinds.iter().filter_map(|&k| find(k, None)).collect(),
        frames(ObjectKind::Boat),
        frames(ObjectKind::Brazier)
            .into_iter()
            .chain(frames(ObjectKind::RoasterShed))
            .collect(),
    ];
    rows.push(
        find(ObjectKind::DryingFloor, None)
            .map(|base| {
                (0..objects::DRYING_FLOORS)
                    .map(|drawing| ArtLook {
                        drawing,
                        ..base.clone()
                    })
                    .collect()
            })
            .unwrap_or_default(),
    );
    rows.push(
        [
            (ObjectKind::BuildingArena, "jvm"),
            (ObjectKind::BuildingStudyRoom, "clay"),
            (ObjectKind::HouseSmall, "clay"),
            (ObjectKind::HouseSmall, "clay_dark"),
        ]
        .into_iter()
        .filter_map(|(k, v)| find(k, Some(v)))
        .collect(),
    );
    let gap = 8;
    let cells: Vec<Vec<Pixels>> = rows
        .iter()
        .map(|row| {
            row.iter()
                .map(|l| art_cell(l, ground(l.kind), night))
                .collect()
        })
        .collect();
    let sheet_w = cells
        .iter()
        .map(|row| row.iter().map(|c| c.w + gap).sum::<i32>() + gap)
        .max()
        .unwrap_or(1);
    let (w, h) = (canvas.width() as i32, canvas.height() as i32);
    let zoom = (w / sheet_w).max(1);
    let z = f64::from(zoom);
    let _ = ctx.set_transform(1.0, 0.0, 0.0, 1.0, 0.0, 0.0);
    ctx.set_image_smoothing_enabled(false);
    ctx.set_fill_style_str(VOID.css_hex().as_str());
    ctx.fill_rect(0.0, 0.0, w.into(), h.into());
    let _ = ctx.set_transform(z, 0.0, 0.0, z, 0.0, 0.0);
    let mut y = gap;
    for row in &cells {
        let mut x = gap;
        for cell in row {
            if let Some(picture) = to_canvas(cell) {
                let _ =
                    ctx.draw_image_with_html_canvas_element(&picture, f64::from(x), f64::from(y));
            }
            x += cell.w + gap;
        }
        y += row.iter().map(|c| c.h).max().unwrap_or(0) + gap;
    }
}

/// A walker going back and forth along a path.
#[derive(Debug)]
struct Walker {
    id: PlayerId,
    there: Vec<TilePos>,
    back: Vec<TilePos>,
    next_ms: f64,
    out: bool,
}

#[derive(Debug, Default)]
struct Demo {
    walkers: Vec<Walker>,
    wavers: Vec<PlayerId>,
    dancers: Vec<PlayerId>,
    next_wave_ms: f64,
    next_dance_ms: f64,
    /// `?bubbles`: whether the guests talk, when they next do, and the
    /// guests by name.
    talk: bool,
    next_talk_ms: f64,
    guests: Vec<(&'static str, PlayerId)>,
    /// The id of the next line, far above the server's.
    next_msg: i64,
    /// `?typing`: whether guests type, and when each kind of typist acts
    /// next.
    typing: bool,
    next_steady_ms: f64,
    next_kai_ms: f64,
    malu: Option<(MaluStep, f64)>,
}

/// What Malu does next in `?typing`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum MaluStep {
    Type,
    TypeAgain,
    Say,
}

/// The guests of `?typing` who type all the time.
const STEADY_TYPISTS: [&str; 2] = ["Bia", "Gabi"];
/// Kai types once every this long, so his dots go after 5 s.
const KAI_EVERY_MS: f64 = 8_000.0;

/// What the talkers of `?bubbles` say; `None` is you. Player chat is
/// player data, not interface text, so it needs no translation keys.
const TALK: [(Option<&str>, &str); 8] = [
    (Some(MASTER), "bem-vindos à praça! hoje: ownership"),
    (Some("Caio"), "oi, gente!"),
    (Some("Luna"), "fiz ontem! o mestre do borrow pega pesado"),
    (Some("Duda"), "❤️ ☀️"),
    (
        Some("Nara"),
        "quem topa um duelo depois da aula de lifetimes? prometo pegar leve com quem está começando agora",
    ),
    (
        Some("Rui"),
        "supercalifragilisticexpialidocious_rust_ownership",
    ),
    (Some("Téo"), "bora!"),
    (None, "tô indo agora, bora junto?"),
];
/// The guest who speaks as a master in `?bubbles`.
const MASTER: &str = "Otto";
/// How often the talkers speak again: a little over the longest bubble.
const TALK_EVERY_MS: f64 = 10_500.0;

/// A look from its parts: hair style and colour, skin, shirt, and which of
/// cap, glasses and beard.
fn look(hair: u8, hair_color: u8, skin: u8, shirt: u8, extras: (bool, bool, bool)) -> Look {
    Look {
        hair,
        hair_color,
        skin,
        shirt,
        cap: extras.0,
        glasses: extras.1,
        beard: extras.2,
    }
}

const NONE: (bool, bool, bool) = (false, false, false);

/// The tile one step before `at` when arriving facing `facing`: a guest
/// joins there and walks one step onto `at`, so it ends up facing that way.
/// Only the four straight facings the guests use.
fn before(at: TilePos, facing: Heading) -> TilePos {
    let (dx, dy): (i16, i16) = match facing {
        Heading::Right => (-1, 0),
        Heading::Front => (0, -1),
        Heading::Back => (0, 1),
        _ => (1, 0),
    };
    TilePos {
        x: at.x.saturating_add_signed(dx),
        y: at.y.saturating_add_signed(dy),
    }
}

impl Demo {
    fn populate(&mut self, world: &mut World, map: &Map, now: f64) {
        let t = |x, y| TilePos { x, y };
        let mut id = FIRST_ID;
        let mut join = |world: &mut World, name: &str, look: Look, pos: TilePos, seated: bool| {
            id += 1;
            let seat = if seated { map.seat_at(pos) } else { None };
            if (seated && seat.is_none()) || (!seated && !map.is_walkable(pos)) {
                web_sys::console::log_1(&format!("demo: no room for {name} at {pos:?}").into());
                return None;
            }
            let player = PlayerView {
                id: PlayerId(id),
                name: name.to_string(),
                look,
                pos,
                seat,
                studying: None,
            };
            world.apply(
                ServerMsg::Joined {
                    player,
                    quiet: false,
                },
                now - 1000.0,
            );
            Some(PlayerId(id))
        };
        let mut guests = Vec::new();
        // Standing guests, each arriving with one step so it faces its way.
        let standing = [
            // (a) two on the same tile.
            ("Bia", look(1, 3, 1, 0, NONE), t(15, 19), Heading::Right),
            (
                "Caio",
                look(0, 0, 6, 1, (true, false, false)),
                t(15, 19),
                Heading::Front,
            ),
            // (b) diagonal neighbours.
            ("Duda", look(2, 1, 4, 3, NONE), t(23, 19), Heading::Front),
            (
                "Enzo",
                look(0, 2, 2, 5, (false, true, true)),
                t(24, 20),
                Heading::Left,
            ),
            // (c) a cluster near you.
            (
                "Gabi",
                look(1, 4, 0, 6, (false, true, false)),
                t(21, 20),
                Heading::Front,
            ),
            (
                "Hugo",
                look(3, 5, 7, 2, (false, false, true)),
                t(20, 21),
                Heading::Right,
            ),
            ("Iara", look(2, 0, 5, 4, NONE), t(21, 19), Heading::Back),
            (
                "João",
                look(0, 1, 3, 7, (true, true, false)),
                t(19, 21),
                Heading::Right,
            ),
            (
                "Kai",
                look(3, 0, 6, 1, (false, true, false)),
                t(22, 21),
                Heading::Left,
            ),
        ];
        for (name, l, at, facing) in standing {
            let from = before(at, facing);
            if let Some(pid) = join(world, name, l, from, false) {
                guests.push((name, pid));
                world.apply(
                    ServerMsg::Walk {
                        id: pid,
                        path: vec![at],
                    },
                    now - 1000.0,
                );
            }
        }
        // (d) seated, front and back.
        let seated = [
            ("Luna", look(1, 2, 2, 3, NONE), t(16, 22)),
            ("Malu", look(2, 3, 5, 0, (false, true, false)), t(17, 23)),
            ("Nara", look(0, 4, 1, 4, NONE), t(17, 16)),
            ("Otto", look(3, 0, 7, 6, (false, false, true)), t(16, 17)),
        ];
        for (name, l, at) in seated {
            if let Some(pid) = join(world, name, l, at, true) {
                guests.push((name, pid));
            }
        }
        // A wave and a dance.
        if let Some(pid) = join(world, "Pia", look(1, 1, 3, 2, NONE), t(23, 23), false) {
            guests.push(("Pia", pid));
            self.wavers.push(pid);
        }
        if let Some(pid) = join(
            world,
            "Rui",
            look(0, 3, 4, 7, (true, false, false)),
            t(19, 24),
            false,
        ) {
            guests.push(("Rui", pid));
            self.dancers.push(pid);
        }
        // Two walkers, one straight and one along a diagonal.
        let walks = [
            ("Sol", look(2, 2, 6, 5, NONE), t(25, 21), t(25, 25)),
            (
                "Téo",
                look(0, 5, 0, 3, (false, true, true)),
                t(17, 25),
                t(20, 28),
            ),
        ];
        for (name, l, a, b) in walks {
            let (Some(there), Some(back)) = (
                walk_path(map, a, b, MAX_PATH),
                walk_path(map, b, a, MAX_PATH),
            ) else {
                continue;
            };
            if let Some(pid) = join(world, name, l, a, false) {
                guests.push((name, pid));
                self.walkers.push(Walker {
                    id: pid,
                    there,
                    back,
                    next_ms: now,
                    out: true,
                });
            }
        }
        self.guests = guests;
        self.next_wave_ms = now;
        self.next_dance_ms = now;
        self.next_talk_ms = now + 300.0;
        self.next_msg = 1 << 40;
        self.next_steady_ms = now;
        self.next_kai_ms = now;
        self.malu = Some((MaluStep::Type, now));
        self.tick(world, now);
    }

    /// The id of the guest called `name`, if they joined.
    fn guest(&self, name: &str) -> Option<PlayerId> {
        self.guests
            .iter()
            .find(|(n, _)| *n == name)
            .map(|&(_, id)| id)
    }

    /// `?typing`: the typists send their `Typing`, as the server would
    /// relay it.
    fn tick_typing(&mut self, world: &mut World, now: f64) {
        let typing = |world: &mut World, id: Option<PlayerId>| {
            if let Some(player) = id {
                world.apply(ServerMsg::Typing { player }, now);
            }
        };
        if now >= self.next_steady_ms {
            self.next_steady_ms = now + SEND_EVERY_MS;
            for name in STEADY_TYPISTS {
                typing(world, self.guest(name));
            }
            if let Some(you) = world.you()
                && world.saying(you, now).is_none()
            {
                world.set_you_typing(true, now);
            }
        }
        if now >= self.next_kai_ms {
            self.next_kai_ms = now + KAI_EVERY_MS;
            typing(world, self.guest("Kai"));
        }
        if let Some((step, at)) = self.malu
            && now >= at
        {
            let malu = self.guest("Malu");
            // Book ch. 6 (match): each step names the next one and when.
            self.malu = Some(match step {
                MaluStep::Type => {
                    typing(world, malu);
                    (MaluStep::TypeAgain, now + SEND_EVERY_MS)
                }
                MaluStep::TypeAgain => {
                    typing(world, malu);
                    (MaluStep::Say, now + 1_500.0)
                }
                MaluStep::Say => {
                    if let Some(id) = malu {
                        self.next_msg += 1;
                        let said = ServerMsg::Said {
                            id,
                            msg: MessageId(self.next_msg),
                            text: "pronto!".to_string(),
                            at: 0,
                        };
                        world.apply(said, now);
                    }
                    (MaluStep::Type, now + TALK_EVERY_MS)
                }
            });
        }
    }

    fn tick(&mut self, world: &mut World, now: f64) {
        if self.typing {
            self.tick_typing(world, now);
        }
        if self.talk && now >= self.next_talk_ms {
            self.next_talk_ms = now + TALK_EVERY_MS;
            for (who, text) in TALK {
                let id = match who {
                    Some(name) => self.guest(name),
                    None => world.you(),
                };
                let Some(id) = id else {
                    continue;
                };
                self.next_msg += 1;
                let said = ServerMsg::Said {
                    id,
                    msg: MessageId(self.next_msg),
                    text: text.to_string(),
                    at: 0,
                };
                world.apply(said, now);
            }
        }
        for w in &mut self.walkers {
            if now < w.next_ms {
                continue;
            }
            let path = if w.out {
                w.there.clone()
            } else {
                w.back.clone()
            };
            // A step takes 1 / TILES_PER_SEC seconds, straight or diagonal.
            w.next_ms = now + path.len() as f64 * 1000.0 / crate::world::TILES_PER_SEC;
            w.out = !w.out;
            world.apply(ServerMsg::Walk { id: w.id, path }, now);
        }
        if now >= self.next_wave_ms {
            self.next_wave_ms = now + top::WAVE_MS;
            for &id in &self.wavers {
                world.apply(
                    ServerMsg::Gesture {
                        id,
                        gesture: Gesture::Wave,
                    },
                    now,
                );
            }
        }
        // A dance goes on until the dancer walks, so once is enough.
        if now >= self.next_dance_ms {
            self.next_dance_ms = f64::INFINITY;
            for &id in &self.dancers {
                world.apply(
                    ServerMsg::Gesture {
                        id,
                        gesture: Gesture::Dance,
                    },
                    now,
                );
            }
        }
    }
}

/// One cell of the sheet, in sprite pixels (the reference's `sheets()`
/// uses 34 × 52).
const CELL: (i32, i32) = (34, 52);

/// `?sheet`: the characters (M1.6 Task 6) at a
/// whole-number zoom, on grass, laid out in rows:
/// 1. to 5. every facing (front, front-right, right, back-right, back,
///    back-left, left, front-left) standing, then walk frames 0 to 3;
/// 6. the poses: seated front and back (on a seat), the wave's four
///    frames from the front and two from the back, the seated wave front
///    and back, the dance's four frames from the front and the first two
///    from the back;
/// 7. the looks from the front: short, long, bun and bald hair, cap,
///    glasses, beard, two dresses, everything at once;
/// 8. the same looks from the front-right three-quarter;
/// 9. the eight skin tones, then the last two back dance frames;
/// 10. Hugo's look (bald, grey beard, darkest skin) in every facing,
///     standing, then on the second walk frame;
/// 11. the same for Kai's (bald with black side hair).
///
/// Row 8 also holds, past the looks, shut eyes from the front and the side.
pub fn draw_sheet(
    canvas: &HtmlCanvasElement,
    ctx: &CanvasRenderingContext2d,
    sprites: &mut Sprites,
) {
    let (w, h) = (canvas.width() as i32, canvas.height() as i32);
    let cols = 16;
    // The largest whole zoom at which 16 cells fit across.
    let zoom = (w / (cols * CELL.0 + 8)).max(1);
    let z = f64::from(zoom);
    let _ = ctx.set_transform(1.0, 0.0, 0.0, 1.0, 0.0, 0.0);
    ctx.set_image_smoothing_enabled(false);
    ctx.set_fill_style_str(Rgba::hex(0x7aa84c).css_hex().as_str());
    ctx.fill_rect(0.0, 0.0, w.into(), h.into());
    // From here one unit is one sprite pixel.
    let _ = ctx.set_transform(z, 0.0, 0.0, z, 0.0, 0.0);
    let base = look(0, 2, 1, 0, NONE);
    let act = |heading, pose| Act {
        heading,
        pose,
        blink: false,
    };
    // Book ch. 8 (vectors): every cell to draw, as (column, row, look,
    // act).
    let mut cells: Vec<(i32, i32, Look, Act)> = Vec::new();
    for (col, &heading) in (0..).zip(Heading::ALL.iter()) {
        cells.push((col, 0, base, act(heading, Pose::Stand)));
        for f in 0..top::WALK_FRAMES {
            cells.push((col, 1 + i32::from(f), base, act(heading, Pose::Walk(f))));
        }
    }
    let (front, back) = (Heading::Front, Heading::Back);
    let mut poses = vec![act(front, Pose::Sit), act(back, Pose::Sit)];
    poses.extend((0..4).map(|f| act(front, Pose::Wave(f))));
    poses.extend((0..2).map(|f| act(back, Pose::Wave(f))));
    poses.push(act(front, Pose::SitWave(1)));
    poses.push(act(back, Pose::SitWave(1)));
    // Four dance frames from the front, then from the back: 18 poses in
    // all, so the last two go on the skin tones' row, after the tones.
    poses.extend((0..4).map(|f| act(front, Pose::Dance(f))));
    poses.extend((0..4).map(|f| act(back, Pose::Dance(f))));
    for (i, a) in (0..).zip(poses) {
        let (col, row) = if i < cols { (i, 5) } else { (i - cols + 8, 8) };
        cells.push((col, row, base, a));
    }
    let looks = [
        look(0, 1, 2, 0, NONE),
        look(1, 0, 4, 2, NONE),
        look(2, 3, 1, 4, NONE),
        look(3, 0, 6, 6, NONE),
        look(0, 2, 3, 1, (true, false, false)),
        look(0, 4, 0, 2, (false, true, false)),
        look(0, 0, 7, 3, (false, false, true)),
        // Long hair or a bun, no beard, an odd shirt: a dress.
        look(1, 0, 5, 1, NONE),
        look(2, 5, 3, 7, (false, true, false)),
        look(3, 5, 5, 5, (true, true, true)),
    ];
    for (col, l) in (0..).zip(looks) {
        cells.push((col, 6, l, act(front, Pose::Stand)));
        cells.push((col, 7, l, act(Heading::FrontRight, Pose::Walk(1))));
    }
    for skin in 0..8u8 {
        cells.push((
            i32::from(skin),
            8,
            look(0, 1, skin, 0, NONE),
            act(front, Pose::Stand),
        ));
    }
    // The bald demo guests: the beard and the side hair in every facing.
    let bald = [
        look(3, 5, 7, 2, (false, false, true)),
        look(3, 0, 6, 1, NONE),
    ];
    for (row, l) in (9..).zip(bald) {
        for (col, &heading) in (0..).zip(Heading::ALL.iter()) {
            cells.push((col, row, l, act(heading, Pose::Stand)));
            cells.push((col + 8, row, l, act(heading, Pose::Walk(1))));
        }
    }
    let shut = |heading| Act {
        heading,
        pose: Pose::Stand,
        blink: true,
    };
    cells.push((10, 7, base, shut(front)));
    cells.push((11, 7, base, shut(Heading::Left)));
    let pal = crate::render::palette::CHARACTERS;
    for (col, row, l, a) in cells {
        let (x, y) = (4 + col * CELL.0, 4 + row * CELL.1);
        let seated = matches!(a.pose, Pose::Sit | Pose::SitWave(_));
        let feet = (x + 17, y + 46);
        let mut out = FramePaint::new(ctx);
        if seated {
            // A plain seat under the seated ones, as the reference sheet.
            out.fill_rect(x + 3, y + 34, 28, 12, Rgba::hex(0x744a26));
            out.fill_rect(x + 4, y + 35, 26, 4, Rgba::hex(0xb98654));
        } else {
            top::draw_shadow(&mut out, feet);
        }
        let heading = seated.then(|| a.heading.front_or_back());
        let at = top::top_left(feet, heading);
        let key = top::SpriteKey::new(&l, a, &pal);
        if let Some(picture) = sprites.get(key) {
            let _ = ctx.draw_image_with_html_canvas_element(picture, at.0.into(), at.1.into());
        }
    }
    let _ = ctx.set_transform(1.0, 0.0, 0.0, 1.0, 0.0, 0.0);
}

/// The `?social` view (M2 Task 17), read from the URL query.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Social {
    pub card: Option<String>,
    pub menu: Option<String>,
    /// `message` or `player`.
    pub report: Option<String>,
    pub muted: Option<String>,
    pub blocked: Option<String>,
    pub hidden: Option<String>,
    pub toast: Option<String>,
    /// Collapse the chat before the lines come (the unread counter).
    pub closed: bool,
    /// `chat=open`: open the chat, on a phone too.
    pub open: bool,
    /// `longname`: the notices and the card name a player with the longest
    /// name allowed (16 characters), to check how they wrap.
    pub long_name: bool,
    /// `account`: open the profile (M2 Task 18).
    pub account: bool,
    /// `tab=`: the profile's tab, by the last word of its Fluent key.
    pub tab: Option<ProfileTab>,
    /// `blocks=empty`: the profile's lists are empty.
    pub blocks_empty: bool,
    /// `delete=confirm`: the delete window, its box not ticked
    /// (`Some(false)`); `delete=checked`: ticked (`Some(true)`).
    pub delete: Option<bool>,
}

/// The name on the account button when `?social&account` runs as a guest.
pub const ACCOUNT_NAME: &str = "Lia";
/// The GitHub login the profile shows for that made-up account.
pub const ACCOUNT_LOGIN: &str = "lia-dev";

/// A display name of `MAX_DISPLAY_NAME_CHARS` (16) characters.
pub const LONG_NAME: &str = "Maximiliano Lobo";

/// The first id of the `?social` guests, apart from `?demo`'s.
const SOCIAL_FIRST_ID: u32 = 800_000;

impl Social {
    /// `Some` when the query asks for `?social`.
    pub fn from_query(query: &str) -> Option<Social> {
        let pairs: Vec<&str> = query.trim_start_matches('?').split('&').collect();
        if !pairs.contains(&"social") {
            return None;
        }
        let value = |name: &str| {
            pairs
                .iter()
                .find_map(|p| p.strip_prefix(&format!("{name}=")))
                .map(str::to_string)
        };
        Some(Social {
            card: value("card"),
            menu: value("menu"),
            report: value("report"),
            muted: value("muted"),
            blocked: value("blocked"),
            hidden: value("hidden"),
            toast: value("toast"),
            closed: value("chat").as_deref() == Some("closed"),
            open: value("chat").as_deref() == Some("open"),
            long_name: pairs.contains(&"longname"),
            account: pairs.contains(&"account"),
            tab: value("tab").and_then(|word| {
                ProfileTab::ALL
                    .into_iter()
                    .find(|tab| tab.key() == format!("profile-tab-{word}"))
            }),
            blocks_empty: value("blocks").as_deref() == Some("empty"),
            delete: match value("delete").as_deref() {
                Some("confirm") => Some(false),
                Some("checked") => Some(true),
                _ => None,
            },
        })
    }

    /// The profile's lists for `?social&account`: three hidden
    /// players (two muted, one blocked), or none with `blocks=empty`. The
    /// handles have the server's shape but name no real row.
    pub fn hidden_rows(&self) -> Vec<HiddenRow> {
        if self.blocks_empty {
            return Vec::new();
        }
        [
            ("Gabi", HiddenKind::Mute),
            ("Caio", HiddenKind::Mute),
            ("Duda", HiddenKind::Block),
        ]
        .into_iter()
        .enumerate()
        .map(|(n, (name, kind))| HiddenRow {
            name: Some(name.to_string()),
            kind,
            handle: format!("0000000{n}-0000-4000-8000-000000000000"),
        })
        .collect()
    }

    /// The guests, placed on free tiles around `you` on `map`.
    pub fn players(&self, you: TilePos, map: &Map) -> Vec<PlayerView> {
        let guests: [(&str, (i32, i32), Look); 5] = [
            // The reference crowd around Lia (`chat-ui.html`, `populate`),
            // standing instead of seated. Gabi, Duda and Bia stand as there;
            // Caio and Enzo stand in front, because Caio's spot there is
            // under the round account button on a phone (M2 Task 18b), and
            // this way the reference's four bubbles (Lia, Caio, Enzo, Gabi)
            // fit between the HUD and the chat sheet at 360 and 390 px.
            ("Gabi", (3, -2), look(1, 0, 6, 2, (false, false, false))),
            ("Duda", (2, -5), look(2, 3, 1, 5, (false, true, false))),
            ("Caio", (1, 3), look(0, 1, 4, 6, (true, false, false))),
            ("Enzo", (3, 2), look(0, 2, 2, 1, (false, false, true))),
            ("Bia", (-4, -6), look(1, 4, 3, 3, (false, false, false))),
        ];
        let mut taken = vec![you];
        let mut out = Vec::new();
        for (n, (name, (dx, dy), look)) in guests.into_iter().enumerate() {
            // The tile asked for, or the nearest free one around it.
            let spot = (0..3)
                .flat_map(|r| (-r..=r).flat_map(move |a| (-r..=r).map(move |b| (a, b))))
                .filter_map(|(a, b)| {
                    let x = u16::try_from(i32::from(you.x) + dx + a).ok()?;
                    let y = u16::try_from(i32::from(you.y) + dy + b).ok()?;
                    Some(TilePos { x, y })
                })
                .find(|t| map.is_walkable(*t) && !taken.contains(t));
            let Some(pos) = spot else {
                continue;
            };
            taken.push(pos);
            out.push(PlayerView {
                id: PlayerId(SOCIAL_FIRST_ID + n as u32),
                name: name.to_string(),
                look,
                pos,
                seat: None,
                studying: None,
            });
        }
        out
    }

    /// The lines the guests say, in the UI language: who, the text, and
    /// how many seconds ago (Duda's is 2 minutes old, for the quote).
    pub fn lines(lang: Lang) -> [(&'static str, &'static str, u64); 4] {
        match lang {
            Lang::Pt => [
                ("Enzo", "fiz ontem! o mestre do borrow pega pesado", 300),
                ("Gabi", "bora! encontro vocês no chafariz", 200),
                (
                    "Duda",
                    "dica: leiam o porquê das questões que errarem, ajuda muito a fixar os conceitos antes do chefe da ilha",
                    120,
                ),
                ("Caio", "alguém topa um duelo de Rust depois?", 30),
            ],
            Lang::En => [
                ("Enzo", "did it yesterday! the borrow master is tough", 300),
                ("Gabi", "sure! see you at the fountain", 200),
                (
                    "Duda",
                    "tip: read why you got questions wrong, it really helps the concepts stick before the island boss",
                    120,
                ),
                ("Caio", "anyone up for a Rust duel later?", 30),
            ],
        }
    }

    /// Your own line, as Lia's in the reference (`chat-ui.html`), and how
    /// many seconds ago: between Enzo's and Gabi's.
    pub fn your_line(lang: Lang) -> (&'static str, u64) {
        match lang {
            Lang::Pt => ("tô indo agora, bora junto?", 250),
            Lang::En => ("heading there now, want to come?", 250),
        }
    }

    /// The `Said` messages of [`Social::lines`] for `players`, and your
    /// own line ([`Social::your_line`]) as `you`, at `now` (unix seconds).
    pub fn said(players: &[PlayerView], you: PlayerId, lang: Lang, now: u64) -> Vec<ServerMsg> {
        let (yours, ago) = Social::your_line(lang);
        let mut out: Vec<ServerMsg> = Social::lines(lang)
            .iter()
            .enumerate()
            .filter_map(|(n, (name, text, ago))| {
                let p = players.iter().find(|p| p.name == *name)?;
                Some(ServerMsg::Said {
                    id: p.id,
                    msg: MessageId(-1 - n as i64),
                    text: (*text).to_string(),
                    at: now.saturating_sub(*ago),
                })
            })
            .collect();
        // After Enzo's, so the chat list keeps the reference's order.
        out.insert(
            1.min(out.len()),
            ServerMsg::Said {
                id: you,
                msg: MessageId(-10),
                text: yours.to_string(),
                at: now.saturating_sub(ago),
            },
        );
        out
    }
}

/// The `ChapterDone` that `?chapterDone=` or `?masterDone=` stands for, if
/// the address has one (see the module notes).
pub fn chapter_done(query: &str) -> Option<ServerMsg> {
    use lambdaria_shared::protocol::{MasterId, TechniqueId};

    let (value, master_done) = match crate::ui::query_param(query, "masterDone") {
        Some(value) => (value, true),
        None => (crate::ui::query_param(query, "chapterDone")?, false),
    };
    let mut parts = value.split(':');
    let master = MasterId::new(parts.next()?).ok()?;
    let chapter = parts.next()?.parse().ok()?;
    let techniques = parts
        .next()
        .unwrap_or_default()
        .split(',')
        .filter_map(|id| TechniqueId::new(id).ok())
        .collect();
    Some(ServerMsg::ChapterDone {
        master,
        chapter,
        master_done,
        techniques,
        receipt: None,
    })
}

/// `?studyNotice=`: shows a refusal, the lost connection or a restart on
/// the chapter just started (see the module notes). Returns the messages
/// to send (the restart's `StartChapter`), or `None` without the
/// parameter.
pub fn study_notice(
    query: &str,
    play: &mut crate::study::chapter::ChapterPlay,
) -> Option<Vec<lambdaria_shared::protocol::ClientMsg>> {
    use lambdaria_shared::protocol::{RoomKind, RoomName};
    use lambdaria_shared::study::StudyRefusal;

    let value = crate::ui::query_param(query, "studyNotice")?;
    match value {
        "lost" => {
            play.on_disconnect();
            Some(Vec::new())
        }
        "restart" => {
            play.on_disconnect();
            Some(play.on_server(&ServerMsg::Welcome {
                you: PlayerId(0),
                room: RoomName {
                    key: RoomKind::Plaza,
                    n: 1,
                    lang: Lang::En,
                    place: None,
                },
                players: Vec::new(),
            }))
        }
        reason => {
            let reason: StudyRefusal = serde_json::from_str(&format!("\"{reason}\"")).ok()?;
            play.on_server(&ServerMsg::StudyRefused { reason });
            Some(Vec::new())
        }
    }
}

/// `?typeMs=<ms>`: the IDE's typing tick (see the module notes).
pub fn ide_type_ms() -> Option<u64> {
    let query = web_sys::window()?.location().search().ok()?;
    crate::ui::query_param(&query, "typeMs")?.parse().ok()
}

/// `?track=<id>`: the player's track in the IDE (see the module notes).
pub fn ide_track() -> Option<lambdaria_shared::content::Track> {
    let query = web_sys::window()?.location().search().ok()?;
    lambdaria_shared::content::Track::from_id(crate::ui::query_param(&query, "track")?)
}

/// `?ide=fixture[:k]`: the synthetic lesson and the chapter to open (see
/// the module notes).
pub fn ide_fixture(query: &str, lang: Lang) -> Option<(lambdaria_shared::lesson::LessonView, u8)> {
    let value = crate::ui::query_param(query, "ide")?;
    let chapter = match value {
        "fixture" => 1,
        "fixture:2" => 2,
        _ => return None,
    };
    serde_json::from_value(fixture_lesson(lang == Lang::Pt))
        .ok()
        .map(|lesson| (lesson, chapter))
}

/// What `?question=` shows (see the module notes).
pub struct QuestionDemo {
    pub play: QuestionPlay,
    pub notes: QuestionNotes,
}

/// The screen a made-up question is on, already answered.
pub enum QuestionPlay {
    /// A chapter or a review of the lesson.
    Lesson(Box<LessonView>, Box<ChapterPlay>),
    Fight(Box<BattleInfo>, Box<BattlePlay>),
}

/// `?question=chapter` opens the IDE on `quiz.sh`.
pub fn ide_on_quiz() -> bool {
    web_sys::window()
        .and_then(|window| window.location().search().ok())
        .is_some_and(|query| param(&query, "question") == Some("chapter"))
}

/// `?question=` and `&note=`: a question answered, and its report, by the
/// same steps as in the game.
pub fn question_demo(query: &str, lang: Lang) -> Option<QuestionDemo> {
    let play = match param(query, "question")? {
        "chapter" => made_up_quiz(false, lang)?,
        "review" => made_up_quiz(true, lang)?,
        "boss" => made_up_fight(lang)?,
        _ => return None,
    };
    let about = match &play {
        QuestionPlay::Lesson(_, play) => target(Seen::Lesson(play), false),
        QuestionPlay::Fight(_, play) => target(Seen::Fight(play), false),
    };
    let notes = match param(query, "note") {
        Some(word) => note_demo(word, about?)?,
        None => QuestionNotes::default(),
    };
    Some(QuestionDemo { play, notes })
}

/// The report of `about`, in the state `word`.
fn note_demo(word: &str, about: Target) -> Option<QuestionNotes> {
    use lambdaria_shared::protocol::{ClientMsg, QuestionReportRefusal};

    let mut notes = QuestionNotes::default();
    notes.open(about);
    if word == "empty" {
        return Some(notes);
    }
    notes.edit(|form| {
        form.category = Some(QuestionCategory::Unclear);
        if word == "long" {
            form.set_text(&made_up_long_note());
        } else {
            form.set_text("Não entendi a segunda opção.");
        }
    });
    if matches!(word, "picked" | "long") {
        return Some(notes);
    }
    // Sent at the end of time, so that the wait for an answer never ends.
    let [_, ClientMsg::Ping { nonce }] = notes.send(f64::INFINITY)? else {
        return None;
    };
    let refusal = match word {
        "sending" => return Some(notes),
        "sent" => {
            notes.on_reported()?;
            return Some(notes);
        }
        "offline" => {
            notes.not_sent();
            return Some(notes);
        }
        "no-answer" => {
            notes.on_pong(nonce);
            return Some(notes);
        }
        "guest" => QuestionReportRefusal::Guest,
        "too-long" => QuestionReportRefusal::TooLong,
        "not-answered" => QuestionReportRefusal::NotAnswered,
        "already-open" => QuestionReportRefusal::AlreadyOpen,
        "slow-down" => QuestionReportRefusal::SlowDown {
            retry_after_secs: 25 * 60,
        },
        "failed" => QuestionReportRefusal::Failed,
        _ => return None,
    };
    notes.on_refused(refusal);
    Some(notes)
}

/// The question of `?question=`. Made up, never a quiz's.
fn made_up_question(lang: Lang) -> QuestionView {
    let say = |pt: &str, en: &str| match lang {
        Lang::Pt => pt.to_string(),
        Lang::En => en.to_string(),
    };
    QuestionView::Choice {
        q: Some(say(
            "Qual destas é uma cor? (pergunta inventada)",
            "Which of these is a colour? (a made-up question)",
        )),
        options: vec![
            say("Azul", "Blue"),
            say("Quarta-feira", "Wednesday"),
            say("Uma cadeira", "A chair"),
        ],
        snippet: None,
        lang: None,
    }
}

/// Why its answer is right.
fn made_up_why(lang: Lang) -> String {
    match lang {
        Lang::Pt => "Azul é uma cor; as outras não são.",
        Lang::En => "Blue is a colour; the others are not.",
    }
    .to_string()
}

/// The first question of a chapter, or of a review, answered.
fn made_up_quiz(review: bool, lang: Lang) -> Option<QuestionPlay> {
    let (lesson, chapter) = ide_fixture("?ide=fixture", lang)?;
    let master = lesson.master.clone();
    let (mut play, _) = if review {
        ChapterPlay::review(master.clone())
    } else {
        ChapterPlay::start(master.clone(), chapter)
    };
    let id = QuestionId::new("c1-q1").ok()?;
    play.enter_quiz();
    play.on_server(&if review {
        ServerMsg::ReviewStarted {
            master,
            questions: 2,
        }
    } else {
        ServerMsg::ChapterStarted {
            master,
            chapter,
            slots: Vec::new(),
            questions: 2,
        }
    });
    play.on_server(&ServerMsg::QuestionAsked {
        id: id.clone(),
        n: 1,
        of: 2,
        view: made_up_question(lang),
    });
    play.answer(Pick::Option(0))?;
    play.on_server(&ServerMsg::QuestionResult {
        id,
        right: true,
        why: made_up_why(lang),
        filled: None,
        chapter: None,
    });
    Some(QuestionPlay::Lesson(Box::new(lesson), Box::new(play)))
}

/// A question of the second phase of a fight, answered.
fn made_up_fight(lang: Lang) -> Option<QuestionPlay> {
    let boss = BossId::new("made-up-boss").ok()?;
    let mut state = BattleState {
        hp: 75,
        coffees: 1,
        boss_life: 2,
        total: 6,
        phase: 2,
    };
    let (mut play, _) = BattlePlay::start(boss.clone());
    play.on_server(&ServerMsg::BossStarted {
        boss: boss.clone(),
        state,
        lines: None,
    });
    play.on_server(&ServerMsg::BossTurn {
        view: BossView::Question {
            id: QuestionId::new("p2-1").ok()?,
            view: made_up_question(lang),
        },
        n: 1,
        of: 2,
        phase: 2,
    });
    play.begin();
    let pick = BossPick::Answer(Pick::Option(0));
    play.answer(pick.clone())?;
    state.boss_life = 1;
    play.on_server(&ServerMsg::BossResult {
        right: true,
        reveal: pick,
        why: made_up_why(lang),
        state,
    });
    let info = BattleInfo {
        boss,
        name: "Made-up Boss".to_string(),
        island: IslandRef::try_from("java/jvm".to_string()).ok()?,
        island_name: "JVM".to_string(),
        island_n: 1,
    };
    Some(QuestionPlay::Fight(Box::new(info), Box::new(play)))
}

/// The synthetic lesson of `?ide=fixture`, in Portuguese or English, as
/// the server's JSON.
fn fixture_lesson(pt: bool) -> serde_json::Value {
    use serde_json::json;
    let say = |pt_text: &'static str, en: &'static str| if pt { pt_text } else { en };
    let idea = if pt {
        "# Tempo de ida e volta\n\nO pedido viaja até o servidor, e a **resposta** volta.\nO RTT é o tempo entre enviar e receber a resposta.\n\n## Por que importa\n- Toda chamada espera **um RTT** no mínimo.\n- Três chamadas em fila esperam três vezes.\n- Meça com `ping` ou `curl -w`.\n\nFaça **poucas** chamadas, perto dos dados."
    } else {
        "# Round-trip time\n\nA request travels to the server, and the **reply** travels back.\nThe RTT is the time between sending and receiving the reply.\n\n## Why it matters\n- Every call waits **one RTT** at least.\n- Three calls in a row wait three times.\n- Measure it with `ping` or `curl -w`.\n\nKeep calls **few**, and close to the data."
    };
    let java = format!(
        "public class Rtt {{\n    public static void main(String[] args) {{\n        long sentAt = 100; // {}\n        long[] replies = {{160, 220, 280}};\n        for (long replyAt : replies) {{\n            System.out.println(\"rtt = \" + (replyAt - sentAt) + \" ms, {}\");\n        }}\n    }}\n}}",
        say("ms, no relógio do cliente", "ms, on the client's clock"),
        say("uma linha longa que quebra", "a long line that wraps"),
    );
    let out = |text: &str| {
        (1..=3)
            .map(|k| format!("rtt = {} ms, {text}", 60 * k))
            .collect::<Vec<_>>()
            .join("\n")
    };
    let example = |name: &str,
                   lang: &str,
                   command: &str,
                   code: &str,
                   output: &str,
                   panels: serde_json::Value| {
        json!({
            "name": name, "role": "example", "lang": lang, "command": command,
            "variants": [{ "track": null, "lang": lang, "code": code, "output": output,
                "notes": { "1": say("A primeira linha.", "The first line.") } }],
            "panels": panels, "slot": null
        })
    };
    let idea_file = json!(
                    {
                        "name": say("ideia.md", "idea.md"), "role": "idea", "lang": "md", "command": null,
                        "variants": [{ "track": null, "lang": "md", "code": idea, "output": null, "notes": {
                            "3": say("As duas direções contam.", "Both directions count."),
                            "8": say("Em fila elas somam; em paralelo, se sobrepõem.", "Calls in a row add up; calls in parallel overlap."),
                            "11": say("Menos viagens vencem uma rede mais rápida.", "Fewer trips beat a faster network.")
                        } }],
                        "panels": [
                            { "kind": "text", "title": say("Em uma frase", "In one sentence"), "caption": null,
                              "lines": [say("Enviar, esperar, receber: a espera é o **RTT**.", "Send, wait, receive: the wait is the **RTT**.")] },
                            { "kind": "flow", "title": say("Uma ida e volta", "One round trip"),
                              "caption": say("Os dois passos do meio acontecem juntos.", "The two middle steps happen together."),
                              "steps": [say("cliente envia", "client sends"),
                                        [say("servidor lê", "server reads"), say("servidor registra", "server logs")],
                                        say("servidor responde", "server replies"), say("cliente recebe", "client receives")] }
                        ],
                        "slot": null
                    }
    );
    let java_file = json!(
                    {
                        "name": "Rtt.java", "role": "example", "lang": "java", "command": "java Rtt.java",
                        "variants": [{ "track": "java", "lang": "java", "code": java,
                            "output": out(say("uma linha longa que quebra", "a long line that wraps")),
                            "notes": { "3": say("Hora da resposta menos hora do envio.", "Reply time minus send time."),
                                       "6": say("Cada resposta soma a sua espera.", "Each reply adds its own wait.") } }],
                        "panels": [
                            { "kind": "table", "title": say("RTT por resposta", "RTT per reply"), "caption": null,
                              "header": [say("Resposta", "Reply"), say("Envio", "Sent"), "RTT"],
                              "rows": [["160", "100", "60 ms"], ["220", "100", "120 ms"], ["280", "100", "180 ms"]] },
                            { "kind": "bars", "title": say("Milissegundos por resposta", "Milliseconds per reply"),
                              "caption": say("Saída do exemplo.", "The example's output."), "unit": "ms", "stacked": false,
                              "items": [{ "label": "1", "value": 60.0, "color": null, "text": "60 ms" },
                                        { "label": "2", "value": 120.0, "color": null, "text": "120 ms" },
                                        { "label": "3", "value": 180.0, "color": null, "text": "180 ms" }] },
                            { "kind": "list", "title": say("Meça na sua máquina", "Measure it on your machine"), "caption": null,
                              "items": ["`ping -c 3 example.org`", say("Cada linha mostra uma **ida e volta**.", "Each line shows one **round trip**.")] }
                        ],
                        "slot": null
                    }
    );
    let extra_files = vec![
        example(
            "Timeout.kt",
            "kotlin",
            "kotlin Timeout.kt",
            "data class Hit(val ms: Long)\n\n@JvmInline value class Ms(val v: Long)\n\nfun main() {\n    val hits = listOf(Hit(60), Hit(2_000))\n    // timeout\n    hits.filter { it.ms > 1_000 }.forEach { println(\"slow: ${it.ms} ms\") }\n}",
            "slow: 2000 ms",
            json!([]),
        ),
        example(
            "slow.sql",
            "sql",
            "psql -f slow.sql",
            "-- the slow calls\nSELECT host, count(*) AS calls\nFROM calls\nWHERE rtt_ms > 1000 AND day = '2026-12-07'\nGROUP BY host\nORDER BY calls DESC\nLIMIT 3;",
            " host  | calls\n-------+------\n api-2 |    14\n(1 row)",
            json!([]),
        ),
        example(
            "probe.sh",
            "bash",
            "bash probe.sh",
            "#!/usr/bin/env bash\n# time each step of one call\nURL=${1:-https://example.org/}\nfor i in 1 2 3; do\n  curl -so /dev/null -w \"$i: %{time_total}s\\n\" \"$URL\" | tee -a times.txt\ndone\nexport LAST=$?",
            "1: 0.136s\n2: 0.034s\n3: 0.035s",
            json!([{ "kind": "bars", "title": say("Onde foi o tempo", "Where the time went"), "caption": null,
                                 "unit": "ms", "stacked": true,
                                 "items": [{ "label": "DNS", "value": 15.5, "color": "tipo", "text": "15.5 ms" },
                                           { "label": "TCP", "value": 33.8, "color": "fn", "text": "33.8 ms" },
                                           { "label": "TLS", "value": 41.1, "color": "ok", "text": "41.1 ms" },
                                           { "label": "HTTP", "value": 45.2, "color": "acento", "text": "45.2 ms" }] }]),
        ),
        example(
            "client.yaml",
            "yaml",
            "cat client.yaml",
            "# the HTTP client\nclient:\n  timeout-ms: 1000\n  retries: 2\n  keep-alive: true\n  hosts:\n    - name: \"api\" # main\n    - name: backup\n---",
            "ok",
            json!([]),
        ),
        example(
            "reply.json",
            "json",
            "cat reply.json",
            "{\n  \"id\": 42,\n  \"rtt_ms\": 60.5,\n  \"slow\": false,\n  \"host\": \"api-2\",\n  \"tags\": [\"edge\", null]\n}",
            "ok",
            json!([]),
        ),
        example(
            "pool.log",
            "log",
            "tail -n 5 pool.log",
            "# one slow morning\n2026-12-07 09:00:01.120 INFO  pool ready size=10\n2026-12-07 09:00:04.870 WARN  wait 1200 ms for a connection\n2026-12-07 09:00:05.002 ERROR timeout after 1000 ms host=api-2\n09:00:06 DEBUG retry 1 of 2",
            "5 lines",
            json!([]),
        ),
        example(
            "notes.txt",
            "text",
            "cat notes.txt",
            "Plain text: no colours, \"quotes\" and 42 stay as they are.",
            "ok",
            json!([]),
        ),
    ];
    json!({
        "master": "round-trip-time",
        "title": say("Tempo de ida e volta", "Round-trip time"),
        "npc": "Pilot Ada Ping",
        "npc_look": null,
        "hello": [say("Vamos medir essa viagem.", "Let's time that trip.")],
        "after": say("Agora você separa rede lenta de servidor lento.", "Now you can tell a slow network from a slow server."),
        "atlas_url": null,
        "techniques": [],
        "chapters": [
            {
                "index": 1,
                "title": say("O que é uma ida e volta", "What a round trip is"),
                "summary": [
                    say("O RTT vai do envio até a resposta.", "The round-trip time (RTT) is send time to reply time."),
                    say("Conta as duas direções, não só uma.", "It includes both directions, not just one."),
                    say("Chamadas em fila somam o `RTT`.", "Calls in a row add up their `RTT`."),
                ],
                "extra": false,
                "files": [
                    idea_file,
                    java_file,
                    { "name": "Wait.java", "role": "trap", "lang": "java", "command": null, "variants": [], "panels": [], "slot": "c1-trap-1" },
                    { "name": say("incidente-login-lento.log", "incident-slow-login.log"), "role": "incident", "lang": "log",
                      "command": null, "variants": [], "panels": [], "slot": "c1-incident-1" }
                ]
            },
            {
                "index": 2,
                "title": say("quando a viagem demora demais", "when the trip is too long"),
                "summary": [say("Um timeout transforma uma resposta lenta num erro claro.", "A timeout turns a slow reply into a clear error.")],
                "extra": true,
                "files": extra_files
            }
        ]
    })
}

/// Whether `?notices=` asks for the progress notices to stay on screen.
pub fn hold_notices(query: &str) -> bool {
    crate::ui::query_param(query, "notices").is_some()
}

/// The progress notices `?notices=` asks for (see the module notes), with
/// made-up names in `lang`.
pub fn sample_notices(query: &str, lang: Lang) -> Vec<crate::ui::notices::Notice> {
    use lambdaria_shared::protocol::MasterId;

    use crate::ui::notices::Notice;

    let Some(value) = crate::ui::query_param(query, "notices") else {
        return Vec::new();
    };
    let pt = lang == Lang::Pt;
    let pick = |pt_text: &str, en_text: &str| if pt { pt_text } else { en_text }.to_string();
    let value = if value == "stack" {
        "chapter,master,extra".to_string()
    } else {
        value.to_string()
    };
    value
        .split(',')
        .filter_map(|kind| {
            Some(match kind {
                "chapter" => Notice::ChapterDone {
                    k: 2,
                    n: 3,
                    title: pick("Quem guarda a resposta", "Who keeps the answer"),
                },
                "master" => Notice::MasterDone {
                    master: pick("Lixo que se limpa sozinho", "Garbage that cleans itself"),
                    techniques: vec![
                        pick("Alcançável ou lixo", "Reachable or garbage"),
                        pick("Gerações", "Generations"),
                        pick("Pausas curtas", "Short pauses"),
                        pick("Vazamento por referência", "Leaks by reference"),
                    ],
                },
                "extra" => Notice::Extra {
                    title: pick("Quando o cache mente", "When the cache lies"),
                    master: MasterId::new("round-trip-time").ok()?,
                    chapter: 4,
                },
                "island" => Notice::IslandOpen {
                    n: 2,
                    island: pick("Algoritmos", "Algorithms"),
                },
                "boss" => Notice::BossBeaten {
                    boss: pick("Espectro da Latência", "Lag Wraith"),
                },
                "guest" => Notice::Guest,
                "moved" => Notice::Moved,
                "policy" => Notice::PolicyChanged,
                _ => return None,
            })
        })
        .collect()
}

/// Whether the URL asks for a `?build=` view: the real screen is then not
/// fetched, so it cannot replace the made-up one.
pub fn has_build_demo(query: &str) -> bool {
    param(query, "build").is_some()
}

/// The `?build=` view (M4.5 Task 10): the screen, the workshop's state and
/// how the panel opens (`None`: it stays closed). `now` is the browser's
/// clock in unix seconds, for the "try again at" times. `None` without
/// `?build=`, and for `guest`, which changes nothing.
pub fn build_demo(
    query: &str,
    now: i64,
    lang: Lang,
) -> Option<(
    lambdaria_shared::build::BuildScreen,
    Option<WorkshopDemo>,
    Option<crate::ui::build::Start>,
)> {
    use crate::build::utc_text;
    use crate::ui::build::{BuildTab, CheckPhase, LinkPhase, Start};
    use lambdaria_shared::build::{
        BuildScreen, CheckRefused, LinkRefused, ProjectView, RepoRef, StageState, StageView,
    };

    let state = param(query, "build")?;
    if state == "guest" {
        return None;
    }
    if let Some((screen, start)) = state
        .strip_prefix("oncall-")
        .and_then(|state| oncall_demo(state, lang))
    {
        return Some((screen, None, Some(start)));
    }
    if let Some(state) = state.strip_prefix("workshop-")
        && let Some(demo) = workshop_demo(state, lang)
    {
        let start = Start {
            tab: BuildTab::Workshop,
            ..Start::default()
        };
        return Some((BuildScreen::default(), Some(demo), Some(start)));
    }
    let sha = || "4f2c9e1".to_string();
    // Stage n of the linked project: 0 and 1 passed, 2 failed, 3 passed
    // but waiting for its island, the rest not checked yet; with
    // `complete`, every one passed. The guides of the islands won.
    let stage = |n: u8, complete: bool| StageView {
        n,
        state: match n {
            _ if complete => StageState::Passed { sha: sha() },
            0 | 1 => StageState::Passed { sha: sha() },
            2 => StageState::Failed { sha: sha() },
            3 => StageState::WaitingForIsland { sha: sha() },
            _ => StageState::NotChecked,
        },
        guide: (complete || n <= 2).then(|| format!("stages/{n}/README.md")),
        title: Some(demo_stage(n, lang).0.to_string()),
        summary: Some(demo_summary(lang).to_string()),
        island: IslandRef::try_from(demo_stage(n, lang).1.to_string()).ok(),
    };
    let project = |complete: bool, shown: bool| ProjectView {
        track: Track::Rust,
        repo: RepoRef {
            owner: ACCOUNT_LOGIN.to_string(),
            name: "tickets-rust".to_string(),
        },
        default_branch: "main".to_string(),
        linked_at: "2026-12-12T13:05:00Z".to_string(),
        show_on_profile: shown,
        stages: (0..=8).map(|n| stage(n, complete)).collect(),
        incidents: Vec::new(),
        not_offered: Vec::new(),
        last_check: Some(utc_text(now - 60)),
    };
    let not_linked = BuildScreen {
        available_tracks: vec![Track::Rust],
        ..BuildScreen::default()
    };
    let linked = |complete: bool, shown: bool| BuildScreen {
        projects: vec![project(complete, shown)],
        ..BuildScreen::default()
    };
    let typed = |url: &str, link: LinkPhase| Start {
        url: url.to_string(),
        link,
        ..Start::default()
    };
    let refused = |url: &str, why: LinkRefused| typed(url, LinkPhase::Refused(why));
    let mine = "https://github.com/lia-dev/tickets-rust";
    let checking = |check: CheckPhase| Start {
        check,
        ..Start::default()
    };
    let (screen, workshop, start) = match state {
        "hud" => (not_linked, None, None),
        "none" => (not_linked, None, Some(Start::default())),
        "none-filled" => (not_linked, None, Some(typed(mine, LinkPhase::Idle))),
        "linking" => (not_linked, None, Some(typed(mine, LinkPhase::Linking))),
        "bad-url" => (
            not_linked,
            None,
            Some(refused("github.com/lia-dev", LinkRefused::BadUrl)),
        ),
        "not-found" => (
            not_linked,
            None,
            Some(refused(
                "https://github.com/lia-dev/tickets-rsut",
                LinkRefused::NotFound,
            )),
        ),
        "private" => (not_linked, None, Some(refused(mine, LinkRefused::Private))),
        "not-yours" => (
            not_linked,
            None,
            Some(refused(
                "https://github.com/rafa-dev/tickets-rust",
                LinkRefused::NotYours,
            )),
        ),
        "wrong-template" => (
            not_linked,
            None,
            Some(refused(
                "https://github.com/lia-dev/my-api",
                LinkRefused::WrongTemplate {
                    expected: crate::build::template(Track::Rust),
                },
            )),
        ),
        "already-linked" => (
            not_linked,
            None,
            Some(refused(mine, LinkRefused::AlreadyLinked)),
        ),
        "no-project-for-track" => (
            not_linked,
            None,
            Some(refused(mine, LinkRefused::NoProjectForTrack)),
        ),
        "link-busy" => (
            not_linked,
            None,
            Some(typed(
                mine,
                LinkPhase::Later(CheckRefused::GitHubBusy {
                    retry_at: utc_text(now + 1800),
                }),
            )),
        ),
        "linked" => (linked(false, false), None, Some(Start::default())),
        // An older server: no name, no summary and no island.
        "linked-old" => {
            let mut screen = linked(false, false);
            for stage in screen.projects.iter_mut().flat_map(|p| &mut p.stages) {
                stage.title = None;
                stage.summary = None;
                stage.island = None;
            }
            (screen, None, Some(Start::default()))
        }
        "checking" => (
            linked(false, false),
            None,
            Some(checking(CheckPhase::Checking)),
        ),
        "too-soon" => (
            linked(false, false),
            None,
            Some(checking(CheckPhase::Refused(CheckRefused::TooSoon {
                retry_at: utc_text(now + 120),
            }))),
        ),
        "busy" => (
            linked(false, false),
            None,
            Some(checking(CheckPhase::Refused(CheckRefused::GitHubBusy {
                retry_at: utc_text(now + 1800),
            }))),
        ),
        "relink" => (
            linked(false, false),
            None,
            Some(checking(CheckPhase::Refused(CheckRefused::Relink))),
        ),
        "unlink-confirm" => (
            linked(false, false),
            None,
            Some(Start {
                confirm: true,
                ..Start::default()
            }),
        ),
        "visible-on" => (linked(false, true), None, Some(Start::default())),
        "complete" => (linked(true, false), None, Some(Start::default())),
        // The player's Java track has no project file; only Rust has one.
        "no-project-java" => (not_linked, None, Some(Start::default())),
        "workshop-only" => (
            BuildScreen::default(),
            workshop_demo("list", lang),
            Some(Start::default()),
        ),
        "oncall" => (
            linked(false, false),
            None,
            Some(Start {
                tab: BuildTab::OnCall,
                ..Start::default()
            }),
        ),
        // The profile's project section (M4.5 Task 11), with
        // `&social&account` to open it: no insignia yet, one (the
        // link hidden), or all eleven (the link shown).
        "profile-0" => (profile_screen(0, false, false), None, None),
        "profile-1" => (profile_screen(1, false, false), None, None),
        "profile-all" => (profile_screen(9, true, true), None, None),
        _ => return None,
    };
    Some((screen, workshop, start))
}

/// The name of stage `n` of the made-up project and its island, as in the
/// Rust track's `project.toml`.
fn demo_stage(n: u8, lang: Lang) -> (&'static str, &'static str) {
    let (island, pt, en) = match n {
        0 => ("rust/fundamentals", "O esqueleto roda", "The skeleton runs"),
        1 => ("core/http-security", "Chamados", "Tickets"),
        2 => (
            "core/http-security",
            "Páginas e repetições seguras",
            "Pages and safe retries",
        ),
        3 => (
            "core/data",
            "Um banco de dados de verdade",
            "A real database",
        ),
        4 => ("core/http-security", "Quem está pedindo", "Who is asking"),
        5 => ("core/architecture", "Avisando os outros", "Telling others"),
        6 => (
            "core/scale-observability",
            "Quando o banco se comporta mal",
            "When the database misbehaves",
        ),
        7 => (
            "core/scale-observability",
            "Enxergar o que o serviço faz",
            "See what the service is doing",
        ),
        _ => ("rust/performance", "Fechar a trilha", "Close the track"),
    };
    match lang {
        Lang::Pt => (pt, island),
        Lang::En => (en, island),
    }
}

/// The summary of stage 2, the next one of the made-up project.
fn demo_summary(lang: Lang) -> &'static str {
    match lang {
        Lang::Pt => {
            "Entregue a lista de chamados em páginas e deixe o cliente repetir um pedido sem criar o chamado duas vezes."
        }
        Lang::En => {
            "Serve the ticket list in pages, and let a client repeat a request without creating the ticket twice."
        }
    }
}

/// A made-up state of the workshop (M4.5 Task 17).
pub struct WorkshopDemo {
    pub track: Track,
    pub lang: Lang,
    pub shelf: crate::workshop::panel::Shelf,
    pub card: Option<crate::ui::workshop::Card>,
    pub opened: Option<crate::ui::workshop::Opened>,
    /// What the player typed in the open exercise.
    pub code: Option<String>,
    pub run: crate::workshop::panel::RunState,
    /// The open exercise is marked as done.
    pub done: bool,
}

/// `?build=workshop-<state>`: `list`, `empty`, `loading`, `offline`, the
/// download card (`ask`, `downloading`, `download-failed`) or an exercise
/// (`ide`, `running`, `pass`, `done`, `fail`, `fail-long`, `error`,
/// `timeout`, `reload-failed`). Nothing is fetched or run for them.
fn workshop_demo(state: &str, lang: Lang) -> Option<WorkshopDemo> {
    use crate::content::ContentError;
    use crate::ui::workshop::{Card, Opened, Phase};
    use crate::workshop::panel::{Ended, RunState, Shelf};
    use lambdaria_shared::workshop::{ExerciseView, RunOutcome, Runtime};

    // The first two of the test exercises.
    let exercise = |id: &str, title: &str, text: &str, start: &str, tests: &str| ExerciseView {
        id: id.to_string(),
        island: IslandRef::new(Track::Python, "python-basics").expect("a kebab-case id"),
        runtime: Runtime::Python,
        statement: format!("# {title}\n\n{text}\n"),
        start: start.to_string(),
        tests: tests.to_string(),
    };
    let pick = |pt: &'static str, en: &'static str| match lang {
        Lang::Pt => pt,
        Lang::En => en,
    };
    let list = vec![
        exercise(
            "ticket-total",
            pick("Total dos ingressos", "Ticket total"),
            pick(
                "Escreva `total(prices)`: a soma dos preços, em centavos.",
                "Write `total(prices)`: the sum of the prices, in cents.",
            ),
            "def total(prices):\n    raise NotImplementedError\n",
            "def test_adds_the_prices():\n    assert total([1500, 2500]) == 4000\n",
        ),
        exercise(
            "seat-label",
            pick("Etiqueta do assento", "Seat label"),
            "`seat_label(row, seat)`",
            "def seat_label(row, seat):\n    return f\"{row}-{seat}\"\n",
            "def test_two_digit_seats_stay():\n    assert seat_label(\"B\", 12) == \"B-12\"\n",
        ),
    ];
    let opened = Opened {
        track: Track::Python,
        index: 0,
        exercise: list[0].clone(),
    };
    let code = "def total(prices):\n    return sum(prices)\n".to_string();
    let mut demo = WorkshopDemo {
        track: Track::Python,
        lang,
        shelf: Shelf::Ready(list),
        card: None,
        opened: None,
        code: Some(code.clone()),
        run: RunState::Idle,
        done: false,
    };
    let card = |phase| {
        Some(Card {
            phase,
            then: opened.clone(),
        })
    };
    let fail = |message: &str| {
        Ended::Outcome(RunOutcome::Fail {
            test: "test_adds_the_prices".to_string(),
            message: message.to_string(),
            failed: 1,
            total: 4,
        })
    };
    let ended = match state {
        "list" => return Some(demo),
        "empty" => {
            demo.shelf = Shelf::Ready(Vec::new());
            return Some(demo);
        }
        "loading" => {
            demo.shelf = Shelf::Loading;
            return Some(demo);
        }
        "offline" => {
            demo.shelf = Shelf::Failed(ContentError::Network);
            return Some(demo);
        }
        "ask" => {
            demo.card = card(Phase::Ask);
            return Some(demo);
        }
        "downloading" => {
            demo.card = card(Phase::Loading(4_300_000));
            return Some(demo);
        }
        "download-failed" => {
            demo.card = card(Phase::Failed);
            return Some(demo);
        }
        "ide" => {
            demo.opened = Some(opened);
            demo.code = None;
            return Some(demo);
        }
        "running" => {
            demo.opened = Some(opened);
            demo.run = RunState::Running;
            return Some(demo);
        }
        "pass" => Ended::Outcome(RunOutcome::Pass { total: 4 }),
        "done" => {
            demo.done = true;
            Ended::Outcome(RunOutcome::Pass { total: 4 })
        }
        "fail" => fail("assert total([1500, 2500]) == 4000"),
        "fail-long" => fail(&format!(
            "assert total([{}]) == {}",
            "1500, ".repeat(20),
            "123456789".repeat(8)
        )),
        "error" => Ended::Outcome(RunOutcome::Error {
            message: "NameError: name 'prise' is not defined".to_string(),
        }),
        "timeout" => Ended::Outcome(RunOutcome::Timeout),
        "reload-failed" => Ended::LoadFailed,
        _ => return None,
    };
    demo.opened = Some(opened);
    demo.run = RunState::Ended { code, ended };
    Some(demo)
}

/// The account's track in a `?build=` view: Java for `no-project-java`
/// (a track without a project file), Python for `workshop-only` (the track
/// with the exercises); `None` keeps the account's own track, or Rust.
pub fn build_demo_track(query: &str) -> Option<Track> {
    match param(query, "build")? {
        "no-project-java" => Some(Track::Java),
        state if state.starts_with("workshop-") => Some(Track::Python),
        _ => None,
    }
}

/// A linked Rust project with its first `passed` stages passed, its
/// link shown or not, and one fixed incident when `fixed`.
fn profile_screen(passed: u8, shown: bool, fixed: bool) -> lambdaria_shared::build::BuildScreen {
    use lambdaria_shared::build::{
        BuildScreen, IncidentState, IncidentView, ProjectView, RepoRef, StageState, StageView,
    };
    let stages = (0..=8)
        .map(|n| StageView {
            n,
            state: if n < passed {
                StageState::Passed {
                    sha: "4f2c9e1".to_string(),
                }
            } else {
                StageState::NotChecked
            },
            guide: None,
            title: None,
            summary: None,
            island: None,
        })
        .collect();
    let incidents = if fixed {
        vec![IncidentView {
            id: "slow-query".to_string(),
            needs_stage: 3,
            state: IncidentState::Closed,
            title: None,
            summary: None,
            link: None,
            closed_issue: None,
        }]
    } else {
        Vec::new()
    };
    BuildScreen {
        projects: vec![ProjectView {
            track: Track::Rust,
            repo: RepoRef {
                owner: ACCOUNT_LOGIN.to_string(),
                name: "tickets-rust".to_string(),
            },
            default_branch: "main".to_string(),
            linked_at: "2026-12-12T13:05:00Z".to_string(),
            show_on_profile: shown,
            stages,
            incidents,
            not_offered: Vec::new(),
            last_check: None,
        }],
        ..BuildScreen::default()
    }
}

/// The On call tab of `?build=oncall-<state>` (M4.5 Task 20): `no-project`,
/// `list` (closed, open, offered and locked), `available`, `empty` (every
/// incident locked), `none-left`, `offering`, `stage-refused`, `stale`,
/// `offline`, `error` (how an offer ends) or `long` (long titles). The
/// summaries are the real ones, from `content/project/incidents/`.
fn oncall_demo(
    state: &str,
    lang: Lang,
) -> Option<(
    lambdaria_shared::build::BuildScreen,
    crate::ui::build::Start,
)> {
    use crate::api::ApiError;
    use crate::ui::build::{BuildTab, Start};
    use crate::ui::incidents::OfferPhase;
    use lambdaria_shared::build::{
        BuildScreen, IncidentPreview, IncidentState, IncidentView, OfferRefused, RepoRef,
        incident_issue_url,
    };

    let pick = |pt: &str, en: &str| match lang {
        Lang::Pt => pt.to_string(),
        Lang::En => en.to_string(),
    };
    let previews = vec![
        IncidentPreview {
            id: "unbounded-query".to_string(),
            title: pick("Consulta sem limite", "Unbounded query"),
            needs_stage: 2,
            summary: Some(pick(
                "Um cliente pequeno, com três tickets, reclama que a lista leva segundos para abrir.",
                "A small customer, with three tickets, complains that the list takes seconds to open.",
            )),
        },
        IncidentPreview {
            id: "pool-exhausted".to_string(),
            title: pick("Pool de conexões esgotado", "Connection pool exhausted"),
            needs_stage: 6,
            summary: Some(pick(
                "Abrir um ticket falha ou leva vários segundos, e o serviço inteiro parece morto.",
                "Opening a ticket fails or takes many seconds, and the whole service looks dead.",
            )),
        },
        IncidentPreview {
            id: "dup-events".to_string(),
            title: pick("Eventos duplicados", "Duplicate events"),
            needs_stage: 5,
            summary: Some(pick(
                "Na sexta à tarde, muitos clientes receberam cada notificação duas vezes.",
                "On Friday afternoon, many customers got every notification twice.",
            )),
        },
    ];
    let seen = |id: &str,
                title: String,
                summary: Option<String>,
                needs_stage: u8,
                state: IncidentState| {
        let repo = RepoRef {
            owner: ACCOUNT_LOGIN.to_string(),
            name: "tickets-rust".to_string(),
        };
        let story = pick("São 3 da manhã.", "It is 3 in the morning.");
        IncidentView {
            id: id.to_string(),
            needs_stage,
            state,
            link: (state == IncidentState::Offered)
                .then(|| incident_issue_url(&repo, &title, &story, id)),
            closed_issue: (state == IncidentState::Closed).then_some(12),
            title: Some(title),
            summary,
        }
    };
    let closed = seen(
        "slow-db",
        pick("Banco lento", "Slow database"),
        Some(pick(
            "Os tickets demoram uma eternidade para abrir. Não há erros: as pessoas esperam e clicam de novo.",
            "Tickets take forever to open. There are no errors: people wait, click again and wait more.",
        )),
        3,
        IncidentState::Closed,
    );
    let open = seen(
        "retry-storm",
        pick("Tempestade de novas tentativas", "Retry storm"),
        Some(pick(
            "O time que recebe os seus eventos teve uma queda e diz que o seu serviço não parou de bater na porta.",
            "The team that receives your events had an outage and says your service kept knocking.",
        )),
        3,
        IncidentState::Open { issue: 15 },
    );
    let on_call = |passed: u8, incidents: Vec<IncidentView>, previews: &[IncidentPreview]| {
        let mut screen = profile_screen(passed, false, false);
        screen.projects[0].incidents = incidents;
        screen.projects[0].not_offered = previews.to_vec();
        screen
    };
    let offered = |incident: &IncidentPreview| {
        seen(
            &incident.id,
            incident.title.clone(),
            incident.summary.clone(),
            incident.needs_stage,
            IncidentState::Offered,
        )
    };
    // Stages 0 to 3 passed: the first preview is available, the others
    // are locked.
    let available = on_call(4, vec![closed.clone(), open.clone()], &previews);
    let list = on_call(4, vec![closed, open, offered(&previews[0])], &previews[1..]);
    let (screen, offer) = match state {
        "no-project" => (
            BuildScreen {
                available_tracks: vec![Track::Rust],
                ..BuildScreen::default()
            },
            OfferPhase::Idle,
        ),
        "list" => (list, OfferPhase::Idle),
        "available" => (available, OfferPhase::Idle),
        "empty" => (on_call(1, Vec::new(), &previews), OfferPhase::Idle),
        "none-left" => (list, OfferPhase::NoneLeft),
        "offering" => (available, OfferPhase::Offering),
        "stage-refused" => (
            list,
            OfferPhase::Refused(OfferRefused::StageNotPassed { needs_stage: 5 }),
        ),
        "stale" => (available, OfferPhase::Refused(OfferRefused::AlreadyClosed)),
        "offline" => (available, OfferPhase::Failed(ApiError::Network)),
        "error" => (available, OfferPhase::Failed(ApiError::Status(500))),
        "long" => {
            let mut long = previews;
            for incident in &mut long {
                incident.title = pick(
                    "A fila de pedidos cresce sem parar desde a última publicação e o serviço de pagamentos_assíncronos_com_retentativas_e_confirmação responde em dobro",
                    "The order queue has been growing without end since the last release and the asynchronous_payments_with_retries_and_confirmation service answers twice",
                );
            }
            let first = offered(&long[0]);
            (on_call(4, vec![first], &long[1..]), OfferPhase::Idle)
        }
        _ => return None,
    };
    let start = Start {
        tab: BuildTab::OnCall,
        offer,
        ..Start::default()
    };
    Some((screen, start))
}

/// `?cardBuild=<n>` (M4.5 Task 11): the build profile a player card shows
/// instead of asking the server, with `?social&card=<name>`: `0` (none
/// yet), `some` (stages 0 to 3, the link shown), `all` (every stage, the
/// portfolio and an incident, the link hidden) or `long` (as `all`, with a
/// long repository name under the longest owner GitHub allows).
pub fn card_build(query: &str) -> Option<lambdaria_shared::build::BuildProfile> {
    use lambdaria_shared::build::{BuildProfile, Insignia, RepoRef, project_xp};
    let stages = |n: u8| {
        (0..n).map(|n| Insignia::Stage {
            track: Track::Rust,
            n,
        })
    };
    let everything = || {
        stages(9)
            .chain([
                Insignia::Portfolio { track: Track::Rust },
                Insignia::Incident {
                    track: Track::Rust,
                    id: "slow-query".to_string(),
                },
            ])
            .collect()
    };
    let (insignias, repo): (Vec<Insignia>, _) = match param(query, "cardBuild")? {
        "0" => (Vec::new(), None),
        "some" => (
            stages(4).collect(),
            Some(RepoRef {
                owner: "enzo-rs".to_string(),
                name: "tickets-rust".to_string(),
            }),
        ),
        "all" => (everything(), None),
        "long" => (
            everything(),
            Some(RepoRef {
                owner: "maximiliano-wolfgang-lobo-dalbuquerque0".to_string(),
                name: "tickets-rust-with-a-rather-long-name".to_string(),
            }),
        ),
        _ => return None,
    };
    Some(BuildProfile {
        project_xp: project_xp(&insignias),
        insignias,
        repo,
        incident_titles: [("slow-query", "The ticket list is slow")]
            .map(|(id, title)| (id.to_string(), title.to_string()))
            .into(),
    })
}

/// Whether the page asks for `?insigniaSheet` (M4.5 Task 11).
pub fn insignia_sheet_asked(query: &str) -> bool {
    query
        .trim_start_matches('?')
        .split('&')
        .any(|pair| pair == "insigniaSheet")
}

/// Whether the page asks for `?workshop` (M4.5 Task 14).
pub fn workshop_asked(query: &str) -> bool {
    query
        .trim_start_matches('?')
        .split('&')
        .any(|pair| pair == "workshop")
}

/// `?workshop` (M4.5 Task 14): puts `window.lambdariaWorkshop(code, tests)`
/// on the page. It returns a promise of the run's `RunOutcome` as JSON.
pub fn install_workshop_hook() {
    use wasm_bindgen::JsValue;
    use wasm_bindgen::prelude::Closure;
    use wasm_bindgen_futures::future_to_promise;
    use wasm_bindgen_futures::js_sys::{Promise, Reflect};

    let Some(window) = web_sys::window() else {
        return;
    };
    let hook = Closure::<dyn Fn(String, String) -> Promise>::new(|code: String, tests: String| {
        future_to_promise(async move {
            match crate::workshop::run_python(&code, &tests).await {
                Ok(outcome) => {
                    let json = serde_json::to_string(&outcome).unwrap_or_default();
                    Ok(JsValue::from_str(&json))
                }
                Err(failed) => Err(JsValue::from_str(&failed.0)),
            }
        })
    });
    // The hook lives as long as the page, so its closure is handed to JS
    // for good (`into_js_value`) instead of being kept in Rust.
    let _ = Reflect::set(&window, &"lambdariaWorkshop".into(), &hook.into_js_value());
}

/// `?insigniaSheet` (M4.5 Task 11): instead of the game, every insignia
/// on one page, as the reference's insignia sheet lays it out. One row
/// per track (Rust, then Python) with a cell per stage 0 to 8; then the
/// portfolio of Rust, of Python, the incident, and a 4× detail. Each
/// cell holds earned at 2× and 1×, then not earned at 2× and 1× (the
/// Python portfolio: earned and not, at 2×). No captions: the screenshot
/// notes name the cells.
#[leptos::component]
pub fn InsigniaSheet() -> impl leptos::IntoView {
    use crate::render::insignia::{incident_insignia, portfolio_insignia, stage_insignia};
    use lambdaria_shared::content::Track as ContentTrack;
    use leptos::prelude::*;
    let cell = |svgs: Vec<String>| {
        let html = svgs.concat();
        view! {
            <div style="display:flex;align-items:flex-end;gap:6px;padding:10px;background:#1c1826;\
                box-shadow:inset 0 0 0 2px #120f18" inner_html=html></div>
        }
    };
    let four =
        |f: &dyn Fn(bool, u32) -> String| vec![f(true, 2), f(true, 1), f(false, 2), f(false, 1)];
    let track_row = move |track: ContentTrack| {
        let cells: Vec<_> = (0..=8)
            .map(|n| {
                cell(four(&|earned, scale| {
                    stage_insignia(track, n, earned, scale)
                }))
            })
            .collect();
        view! { <div style="display:flex;flex-wrap:wrap;gap:8px">{cells}</div> }
    };
    let last = vec![
        cell(four(&|earned, scale| {
            portfolio_insignia(ContentTrack::Rust, earned, scale)
        })),
        cell(vec![
            portfolio_insignia(ContentTrack::Python, true, 2),
            portfolio_insignia(ContentTrack::Python, false, 2),
        ]),
        cell(four(&incident_insignia)),
        cell(vec![
            stage_insignia(ContentTrack::Rust, 3, true, 4),
            portfolio_insignia(ContentTrack::Rust, true, 4),
            incident_insignia(true, 4),
        ]),
    ];
    view! {
        <main style="min-height:100vh;box-sizing:border-box;padding:16px;background:#2a2433;\
            display:flex;flex-direction:column;gap:12px">
            {track_row(ContentTrack::Rust)}
            {track_row(ContentTrack::Python)}
            <div style="display:flex;flex-wrap:wrap;gap:8px">{last}</div>
        </main>
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::api::name_error_key;
    use crate::moderation::Step;

    #[test]
    fn map_welcome_puts_you_at_the_spawn_or_the_door() {
        let at = |id: &str, query: &str| match map_welcome(map::maps().get(id).unwrap(), query) {
            ServerMsg::Welcome { players, .. } => players[0].pos,
            _ => unreachable!(),
        };
        let t = |x, y| TilePos { x, y };
        assert_eq!(at(map::ISLAND_JVM, ""), t(23, 30), "the island's spawn");
        assert_eq!(at(map::ARENA_JVM, ""), t(5, 7), "in front of the door");
        assert_eq!(at(map::ISLAND_JVM, "?map=island_jvm&at=24,19"), t(24, 19));
        assert_eq!(at(map::ARENA_JVM, "?at=99,1"), t(5, 7), "off the map");
    }

    /// Each word of `?rename=` shows its state.
    #[test]
    fn rename_demos_show_their_state() {
        let demo = |word: &str| rename_demo(&format!("?rename={word}"));
        let refused = "name-error-filtered";
        for (word, problem, banner) in [
            ("form", None, None),
            ("long", None, None),
            ("short", Some("name-error-too-short"), None),
            ("sending", None, None),
            ("filtered", Some(refused), None),
            ("offline", None, Some("profile-error-network")),
            ("busy", None, Some("profile-error-generic")),
            ("age", None, Some("profile-error-age")),
        ] {
            let (_, form) = demo(word).unwrap();
            assert_eq!(form.problem().map(name_error_key), problem, "{word}");
            assert_eq!(form.banner(), banner, "{word}");
            // What is on its way cannot be sent again.
            assert_eq!(form.can_save(), banner.is_some(), "{word}");
        }
        let (long, _) = demo("long").unwrap();
        let message = long.name_reset.unwrap();
        assert_eq!(message.chars().count(), MAX_MOD_MESSAGE_CHARS);
        assert!(demo("other").is_none());
        assert!(rename_demo("?map=plaza").is_none());
    }

    /// Each word of `?look=` shows its state.
    #[test]
    fn look_demos_show_their_state() {
        use crate::look_edit::Note;

        let demo = |word: &str| look_demo(&format!("?look={word}"), false);
        for (word, opened) in [
            ("first", false),
            ("first-editor", true),
            ("first-dress", true),
        ] {
            let (first, edit) = demo(word).unwrap();
            let (me, editing) = first.unwrap();
            assert!(me.name.is_none() && editing == opened, "{word}");
            assert_eq!(edit.note(), None, "{word}");
        }
        for (word, dirty, note) in [
            ("look", false, None),
            ("changed", true, Some(Note::Unsaved)),
            ("bald", true, Some(Note::Unsaved)),
            ("saving", true, None),
            ("wait", true, Some(Note::Refused(LookRefusal::Wait))),
            ("offline", true, Some(Note::Refused(LookRefusal::Network))),
            ("saved", false, Some(Note::Saved)),
        ] {
            let (first, edit) = demo(word).unwrap();
            assert!(first.is_none(), "{word}");
            assert_eq!((edit.dirty(), edit.note()), (dirty, note), "{word}");
            assert_eq!(edit.is_sending(), word == "saving", "{word}");
            assert!(edit.draft().in_range(), "{word}");
        }
        let (first, edit) = demo("waiting").unwrap();
        assert!(first.is_none() && !edit.known());
        assert!(demo("other").is_none());
        // Less motion counts here as in the game.
        for word in ["first-editor", "look", "changed"] {
            for calm in [false, true] {
                let (_, edit) = look_demo(&format!("?look={word}"), calm).unwrap();
                assert_eq!(edit.walking(), !calm, "{word}");
            }
        }
        let app = crate::css::code("src/app.rs");
        let (_, call) = app.split_once("crate::debug::look_demo(").unwrap();
        let (args, _) = call.split_once("{\n").unwrap();
        assert!(args.contains("scene::reduced_motion(),"), "{args}");
    }

    /// The page opens the profile for these, and the profile fills itself in.
    #[test]
    fn profile_demos_show_their_state() {
        let demo = |query: &str| profile_demo(query, 1_800_000_000, true);
        for query in ["?map=plaza", "?social", "?look=first", "?moderation=queue"] {
            assert!(demo(query).is_none(), "{query}");
        }
        let look = demo("?look=changed").unwrap();
        assert_eq!(look.tab, ProfileTab::Look);
        assert!(
            look.look
                .is_some_and(|edit| edit.dirty() && !edit.walking())
        );

        let social = demo("?social&account&tab=safety&delete=checked").unwrap();
        assert_eq!(social.tab, ProfileTab::Safety);
        assert_eq!(social.step, DeleteStep::Confirming { understood: true });
        assert!(matches!(social.rows, HiddenRows::Loaded(rows) if rows.len() == 3));
        assert!(social.reports.is_none() && social.look.is_none());
        let reports = demo("?social&account&reports=list").unwrap().reports;
        assert!(reports.is_some_and(|mine| mine.is_open()));

        let menu = demo("?moderation=entry").unwrap();
        assert_eq!(menu.rows, HiddenRows::Loaded(Vec::new()));
        assert_eq!(menu.tab, ProfileTab::You);

        // The page's own window, with the words of the panels.
        assert_eq!(
            profile_loading("?map=plaza&profile=load-stale-draft"),
            Some((PanelWindow::Failed(Why::OtherVersion), true))
        );
        assert_eq!(profile_loading("?profile=other"), None);
        assert_eq!(profile_loading("?build=load-wait"), None);
    }

    /// Each word of `?terms=` shows its state.
    #[test]
    fn terms_demos_show_their_state() {
        let demo = |word: &str| terms_demo(&format!("?terms={word}"));
        for (word, banner) in [
            ("form", None),
            ("sending", None),
            ("offline", Some("profile-error-network")),
            ("busy", Some("profile-error-generic")),
            ("stale", Some("profile-error-terms")),
            ("age", Some("profile-error-age")),
            ("delete", None),
        ] {
            let (mut form, step) = demo(word).unwrap();
            assert_eq!(form.banner(), banner, "{word}");
            assert_eq!(step.asking(), word == "delete", "{word}");
            // What is on its way cannot be sent again.
            assert_eq!(form.start(), word != "sending", "{word}");
        }
        assert!(demo("other").is_none());
        assert!(terms_demo("?map=plaza").is_none());
    }

    /// Each word of `?moderation=` reaches the window it is for.
    #[test]
    fn moderation_demos_reach_their_window() {
        let now = 1_797_000_000;
        let step = |word: &str| {
            let demo = moderation_demo(&format!("?moderation={word}"), now)?;
            demo.desk().map(|desk| desk.step())
        };
        for (word, window) in [
            ("queue", Step::Queue),
            ("empty", Step::Queue),
            ("failed", Step::Queue),
            ("report", Step::Report),
            ("gone", Step::Report),
            ("gone-form", Step::Decide),
            ("ban", Step::Decide),
            ("mute", Step::Decide),
            ("offline", Step::Decide),
            ("confirm", Step::Confirm),
            ("reset", Step::Decide),
            ("confirm-reset", Step::Confirm),
            ("decided", Step::Queue),
            ("ended", Step::Ended(ModError::NoRole)),
            ("history", Step::History),
            ("history-loading", Step::History),
            ("history-empty", Step::History),
            ("history-failed", Step::History),
            ("history-stale", Step::History),
            ("lift", Step::Lift),
            ("lift-failed", Step::Lift),
            ("lifted", Step::History),
            ("team", Step::Team),
            ("team-loading", Step::Team),
            ("team-empty", Step::Team),
            ("team-failed", Step::Team),
            ("team-stale", Step::Team),
            ("team-unknown", Step::Team),
            ("team-add", Step::Appoint),
            ("team-added", Step::Team),
            ("team-add-failed", Step::Team),
            ("team-remove", Step::Remove),
            ("team-remove-failed", Step::Remove),
            ("held", Step::Held),
            ("held-loading", Step::Held),
            ("held-empty", Step::Held),
            ("held-failed", Step::Held),
            ("held-stale", Step::Held),
            ("held-more", Step::Held),
            ("held-more-loading", Step::Held),
            ("held-more-failed", Step::Held),
            ("held-report", Step::Report),
            ("held-report-gone", Step::Report),
            ("held-report-decided", Step::Report),
            ("held-decide", Step::Decide),
            ("held-decided", Step::Held),
            ("held-no-key", Step::Held),
            ("held-cannot-open", Step::Held),
            ("held-not-found", Step::Held),
            ("hold", Step::Hold),
            ("hold-gone", Step::Hold),
            ("hold-done", Step::Queue),
            ("hold-no-key", Step::Report),
            ("hold-cannot-seal", Step::Report),
            ("hold-offline", Step::Report),
            ("hold-already", Step::Report),
            ("release", Step::Release),
            ("release-gone", Step::Release),
            ("release-deletes", Step::Release),
            ("release-deletes-decided", Step::Release),
            ("release-done", Step::Held),
            ("release-no-key", Step::Report),
            ("release-cannot-open", Step::Report),
            ("release-offline", Step::Report),
            ("release-already", Step::Held),
            ("appeals", Step::Appeals),
            ("appeals-loading", Step::Appeals),
            ("appeals-empty", Step::Appeals),
            ("appeals-failed", Step::Appeals),
            ("appeals-stale", Step::Appeals),
            ("appeals-more", Step::Appeals),
            ("appeals-more-loading", Step::Appeals),
            ("appeals-more-failed", Step::Appeals),
            ("appeal-report", Step::Report),
            ("appeal-report-gone", Step::Appeals),
            ("appeal-report-failed", Step::Report),
            ("appeal-keep", Step::Appeal),
            ("appeal-lift", Step::Appeal),
            ("appeal-offline", Step::Appeal),
            ("appeal-kept", Step::Appeals),
            ("appeal-lifted", Step::Appeals),
            ("appeal-decided", Step::Appeals),
            ("appeal-ended", Step::Appeals),
            ("questions", Step::Questions),
            ("questions-one", Step::Questions),
            ("questions-loading", Step::Questions),
            ("questions-empty", Step::Questions),
            ("questions-failed", Step::Questions),
            ("questions-stale", Step::Questions),
            ("questions-more", Step::Questions),
            ("questions-closing", Step::Questions),
            ("question-close-failed", Step::Questions),
            ("question-closed", Step::Questions),
            ("question-already", Step::Questions),
            ("question-gone", Step::Questions),
        ] {
            assert_eq!(step(word), Some(window), "{word}");
        }
        for word in [
            "other",
            "history-other",
            "lift-other",
            "team-other",
            "held-other",
            "hold-other",
            "release-other",
            "appeal-other",
            "question-other",
            "load-other",
        ] {
            let demo = moderation_demo(&format!("?moderation={word}"), now);
            assert!(demo.is_none(), "{word}");
        }
        for (word, shown) in [
            ("load-wait", (PanelWindow::Waiting { since: 0.0 }, false)),
            ("load-fail", (PanelWindow::Failed(Why::Broken), false)),
            (
                "load-stale",
                (PanelWindow::Failed(Why::OtherVersion), false),
            ),
            (
                "load-stale-draft",
                (PanelWindow::Failed(Why::OtherVersion), true),
            ),
        ] {
            let demo = moderation_demo(&format!("?moderation={word}"), now).unwrap();
            let ModerationShown::Loading { window, unsent } = demo.shown else {
                panic!("{word} is not the page's own window");
            };
            assert_eq!((window, unsent), shown, "{word}");
        }
        for word in ["team", "held", "held-report", "hold", "release", "appeals"] {
            let query = format!("?moderation={word}&role=moderator");
            assert!(
                moderation_demo(&query, now).is_none(),
                "only an owner has it"
            );
        }
        for role in [Role::Owner, Role::Moderator] {
            let history = made_up_history(now, role);
            assert_eq!(history.len(), 30, "a full page");
            assert!(history.is_sorted_by_key(|row| std::cmp::Reverse(row.id)));
        }
        let entry = moderation_demo("?moderation=entry&role=moderator", now).unwrap();
        assert!(matches!(entry.shown, ModerationShown::Menu));
        assert_eq!(entry.role, Role::Moderator);
        let decided = moderation_demo("?moderation=decided", now).unwrap().desk();
        assert_eq!(
            decided.unwrap().take_notice(),
            Some("mod-already-decided".into())
        );
        let ids: Vec<i64> = made_up_queue(now).iter().map(|row| row.id).collect();
        assert!(
            ids.len() == 30 && ids[0] == 41 && ids[1] == DEMO_REPORT,
            "{ids:?}"
        );
    }

    /// The states of the tab "Questions", which a moderator sees too.
    #[test]
    fn question_panel_demos_reach_their_state() {
        use crate::moderation::Shown;
        use crate::moderation::questions::Closing;

        let now = 1_797_000_000;
        let id = made_up_questions(now).groups[0].reports[0].id;
        let demo = |word: &str| {
            let query = format!("?moderation={word}&role=moderator");
            moderation_demo(&query, now).and_then(ModerationDemo::desk)
        };
        for (word, groups) in [
            ("questions", 3),
            ("questions-one", 1),
            ("questions-empty", 0),
            ("questions-stale", 3),
            ("questions-more", 3),
            ("question-close-failed", 3),
            ("question-closed", 2),
            ("question-already", 2),
            ("question-gone", 2),
        ] {
            let desk = demo(word).expect(word);
            assert_eq!(desk.questions.list.rows().len(), groups, "{word}");
            assert_eq!(desk.questions.more(), word == "questions-more", "{word}");
        }
        for (word, shown) in [
            ("questions-loading", Shown::Loading),
            ("questions-failed", Shown::Failed),
        ] {
            let desk = demo(word).expect(word);
            assert_eq!(desk.questions.list.shown(), shown, "{word}");
        }
        let closing = |word: &str| demo(word).expect(word).closing(id);
        assert_eq!(closing("questions"), Closing::Ready);
        assert_eq!(closing("questions-closing"), Closing::Busy);
        assert!(matches!(
            closing("question-close-failed"),
            Closing::Failed(_)
        ));
    }

    /// Each word of `?question=` has the button, and each `&note=` its state.
    #[test]
    fn question_demos_reach_their_state() {
        use crate::question_report::{Spot, spot};

        for screen in ["chapter", "review", "boss"] {
            let demo = |note: &str| {
                let query = format!("?map=plaza&question={screen}{note}");
                question_demo(&query, Lang::En)
            };
            let under = |note: &str| {
                let demo = demo(note).expect(note);
                let about = match &demo.play {
                    QuestionPlay::Lesson(_, play) => target(Seen::Lesson(play), false),
                    QuestionPlay::Fight(_, play) => target(Seen::Fight(play), false),
                };
                let about = about.expect("a question already answered");
                assert_eq!(about.place.id(), screen);
                (spot(Some(&about), demo.notes.sent()), demo.notes)
            };
            let (shown, notes) = under("");
            assert_eq!(shown, Spot::Button);
            assert!(!notes.is_open());
            let (shown, notes) = under("&note=sent");
            assert_eq!(shown, Spot::Sent);
            assert!(!notes.is_open());

            let form = |word: &str| {
                let (_, notes) = under(&format!("&note={word}"));
                notes.form().expect(word).clone()
            };
            assert_eq!(form("empty").category, None);
            assert!(form("picked").can_send());
            assert_eq!(form("long").counter(), "300/300");
            assert!(form("sending").sending());
            // Each of these says something of its own.
            let mut texts: Vec<String> = [
                "offline",
                "no-answer",
                "guest",
                "too-long",
                "not-answered",
                "already-open",
                "slow-down",
                "failed",
            ]
            .into_iter()
            .map(|word| {
                let form = form(word);
                assert!(!form.sending(), "{word}");
                form.trouble.expect(word).text(Lang::En)
            })
            .collect();
            texts.sort();
            texts.dedup();
            assert_eq!(texts.len(), 8);
            assert!(demo("&note=other").is_none());
        }
        assert!(question_demo("?question=other", Lang::En).is_none());
        assert!(question_demo("?map=plaza&note=sent", Lang::En).is_none());
    }

    #[test]
    fn appeal_demos_reach_their_state() {
        use crate::appeal::Status;

        let now = 1_797_000_000;
        let demo = |word: &str| appeal_demo(&format!("?sanction=ban&appeal={word}"), now);
        for word in ["form", "sending"] {
            let appeals = demo(word).unwrap();
            assert!(appeals.is_open(DEMO_SANCTION), "{word}");
            assert_eq!(appeals.error(), None, "{word}");
            assert_eq!(appeals.is_sending(), word == "sending");
        }
        // Each of these leaves the form open, with a reason of its own.
        let mut errors: Vec<_> = [
            "empty",
            "long",
            "ended",
            "gone",
            "signed-out",
            "busy",
            "offline",
            "broken",
            "refused",
        ]
        .into_iter()
        .map(|word| {
            let appeals = demo(word).unwrap();
            assert!(appeals.is_open(DEMO_SANCTION), "{word}");
            appeals.error().expect(word)
        })
        .collect();
        errors.sort();
        errors.dedup();
        assert_eq!(errors.len(), 9);
        for (word, status) in [
            ("sent", Status::Sent(now - 2 * 60 * 60)),
            ("sent-now", Status::SentNow),
            ("already", Status::Already),
            ("kept", Status::Kept),
            ("lifted", Status::Lifted),
        ] {
            let appeals = demo(word).unwrap();
            assert_eq!(appeals.status(DEMO_SANCTION), Some(status), "{word}");
            assert!(!appeals.is_open(DEMO_SANCTION), "{word}");
        }
        assert!(demo("other").is_none());
        assert!(appeal_demo("?sanction=ban", now).is_none());
    }

    #[test]
    fn report_demos_reach_their_state() {
        use crate::my_reports::Rows;

        let now = 1_797_000_000;
        let demo = |word: &str| reports_demo(&format!("?social&account&reports={word}"), now);
        let news = demo("news").unwrap();
        assert!(!news.is_open() && news.news() == 2);
        for (word, news) in [
            ("loading", 2),
            ("list", 0),
            ("empty", 2),
            ("failed", 2),
            ("banned", 2),
        ] {
            let mine = demo(word).unwrap();
            assert!(mine.is_open(), "{word}");
            assert_eq!(mine.news(), news, "{word}");
        }
        assert!(matches!(demo("list").unwrap().rows(), Rows::Loaded(rows) if rows.len() == 9));
        assert!(demo("other").is_none());
        // `report=` is another parameter, and `reports=` does not open it.
        assert!(reports_demo("?social&account&report=player", now).is_none());
        let social = Social::from_query("?social&account&reports=list").unwrap();
        assert_eq!(social.report, None);
    }

    #[test]
    fn ide_fixture_reads_in_both_languages() {
        for lang in [Lang::Pt, Lang::En] {
            let (lesson, chapter) = ide_fixture("?ide=fixture", lang).expect("the fixture parses");
            assert_eq!(chapter, 1);
            assert_eq!(lesson.chapters.len(), 2);
            assert!(lesson.chapters[1].extra);
        }
        assert_eq!(
            ide_fixture("?ide=fixture:2", Lang::En).map(|(_, k)| k),
            Some(2)
        );
        assert!(ide_fixture("?ide=other", Lang::En).is_none());
    }
}
