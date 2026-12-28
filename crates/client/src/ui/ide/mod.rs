//! The lesson IDE (M3 Task 16), as the approved reference `m3-lessons-ide`
//! draws it (`lessons.html?screen=ide`): the reading half of a chapter.
//!
//! - A header with "Chapter k/n: title" (or "Extra: title"), "Step i of
//!   n" and Close, and the chapter's summary (behind a "Summary" button on
//!   a phone).
//! - The explorer with the chapter's files in order and `quiz.sh` last,
//!   each done, current or locked; the tabs of the files opened so far.
//! - The editor (`editor.rs`): line numbers, syntax colours
//!   (`highlight.rs`) or `md` styling (`mdline.rs`), notes marked in the
//!   gutter, and the typing effect with "Tap to skip".
//! - The notes (the clicked line's, the first by default, with arrows) and
//!   the side panels (`panels.rs`); the terminal's "Run" (`terminal.rs`).
//! - "Next", locked until the step is done.
//! - On a phone: the editor first, and a bottom bar with Files, Notes and
//!   Terminal, each a drawer over the editor (one at a time), and the main
//!   action.
//!
//! Traps, incidents and `quiz.sh` are judged by the server (M3 Task 17):
//! their content and results come from the study session
//! ([`ChapterPlay`], drawn by `judge.rs`), and "Next" unlocks only on the
//! server's right result. The steps are plain Rust (`IdeState`), tested
//! on the host.

pub mod editor;
pub mod highlight;
pub(crate) mod html;
pub mod judge;
pub mod mdline;
pub mod panels;
pub(crate) mod question;
pub mod terminal;
pub mod workshop;

use std::collections::BTreeMap;
use std::rc::Rc;
use std::time::Duration;

use lambdaria_shared::content::{SlotId, Track};
use lambdaria_shared::lesson::{ChapterView, CodeVariant, FileRoleView, LessonView, PanelView};
use lambdaria_shared::protocol::ClientMsg;
use lambdaria_shared::study::{Pick, QuestionView};
use leptos::html::Div;
use leptos::prelude::*;

use crate::content::{pick_chapter, pick_variant};
use crate::i18n::{Arg, Lang, t, t_args};
use crate::question_report::Seen;
use crate::study::chapter::{ChapterPlay, SlotPlay, refusal_key};
use crate::ui::catalog::Drawer as PortraitDrawer;
use crate::ui::icon::{Glyph, Icon, svg};
use crate::ui::npc::portrait_look;
use crate::ui::question::{QuestionDesk, spot_html};
use crate::ui::sanction::guest_text;

use editor::{Line, Marks, TYPE_TICK_MS, Typing, lay_out, lines_html};
use judge::{INFO_ICON, QuizAction};
use panels::panel_html;
use question::QuizHead;
use terminal::{RUN_TICK_MS, Run, term_html};

/// A tick: done.
pub(crate) const CHECK_ICON: &str = r#"<path d="M5 12.5 10 17 19 7.5" style="stroke-width:3"/>"#;
pub(crate) const PLAY_ICON: &str = r#"<path d="M8 5.5v13l10-6.5z"/>"#;
pub(crate) const NEXT_ICON: &str = r#"<path d="M5 12h13M13 6.5 18.5 12 13 17.5"/>"#;
pub(crate) const FILES_ICON: &str = r#"<path d="M3.5 6.5h6l2 2h9V19h-17z"/>"#;
pub(crate) const NOTES_ICON: &str =
    r#"<path d="M6 3.5h12v17H6z"/><path d="M9 8.5h6M9 12h6M9 15.5h3.5"/>"#;
pub(crate) const TERM_ICON: &str =
    r#"<path d="M3.5 5h17v14h-17z"/><path d="M7 10l3 2.5L7 15M12.5 15.5H17"/>"#;
/// One IDE file, ready to show: its lines laid out once, when the chapter
/// opens.
#[derive(Debug, Clone, PartialEq)]
pub struct FileData {
    pub name: String,
    pub role: FileRoleView,
    /// The language shown (the variant's), for the icon.
    pub lang: String,
    /// Empty for a trap or an incident until the server shows it
    /// (`judge::fill_slot`).
    pub lines: Vec<Line>,
    pub notes: BTreeMap<u16, String>,
    pub command: Option<String>,
    pub output: Option<String>,
    pub panels: Vec<PanelView>,
    /// The variant notice (spec 7.1): the track whose code is shown, and
    /// the player's track that has none yet.
    pub notice: Option<(Track, Track)>,
    /// A trap's or an incident's slot, which the server opens.
    pub slot: Option<SlotId>,
}

impl FileData {
    /// Whether the notes drawer has anything to show.
    pub fn has_side(&self) -> bool {
        !self.notes.is_empty() || !self.panels.is_empty()
    }
}

/// Every file of `chapter`, with the code variant and the panels for a
/// player on `track` (`None` for a guest).
pub fn prepare(chapter: &ChapterView, track: Option<Track>) -> Vec<FileData> {
    chapter
        .files
        .iter()
        .map(|file| {
            let pick = pick_variant(&file.variants, track);
            let lang = pick.map_or(&file.lang, |p| &p.variant.lang).clone();
            let notice = pick.and_then(|p| Some((p.variant.track?, p.missing?)));
            // A track variant shows its own file name and command (ADR
            // 035); the file's own code, the file's.
            let (name, command) = match pick.map(|p| p.variant) {
                Some(
                    variant @ CodeVariant {
                        name: Some(name), ..
                    },
                ) => (name.clone(), variant.command.clone()),
                _ => (file.name.clone(), file.command.clone()),
            };
            FileData {
                name,
                role: file.role,
                lines: pick
                    .map(|p| lay_out(&p.variant.code, &lang))
                    .unwrap_or_default(),
                lang,
                notes: pick.map(|p| p.variant.notes.clone()).unwrap_or_default(),
                command,
                output: pick.and_then(|p| p.variant.output.clone()),
                // Book ch. 13 (iterators): `filter` keeps the panels
                // this player sees, and `cloned` copies each kept one.
                panels: file
                    .panels
                    .iter()
                    .filter(|panel| panel.shown_to(track))
                    .cloned()
                    .collect(),
                notice,
                slot: file.slot.clone(),
            }
        })
        .collect()
}

/// A file's place in the chapter, for the explorer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FileState {
    Done,
    Current,
    Locked,
}

/// Step `i`'s place, with `current` the step the player is on.
pub fn file_state(i: usize, current: usize) -> FileState {
    // Book ch. 6 (`match` with `cmp`): before, at or after the current step.
    match i.cmp(&current) {
        std::cmp::Ordering::Less => FileState::Done,
        std::cmp::Ordering::Equal => FileState::Current,
        std::cmp::Ordering::Greater => FileState::Locked,
    }
}

/// A drawer of the phone layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Drawer {
    Files,
    Notes,
    Terminal,
}

impl Drawer {
    /// The name in the IDE's `data-open` and in its buttons' `data-act`.
    pub fn name(self) -> &'static str {
        match self {
            Drawer::Files => "files",
            Drawer::Notes => "notes",
            Drawer::Terminal => "terminal",
        }
    }

    pub fn from_name(name: &str) -> Option<Drawer> {
        [Drawer::Files, Drawer::Notes, Drawer::Terminal]
            .into_iter()
            .find(|d| d.name() == name)
    }

    /// The Fluent key of its title.
    pub fn key(self) -> &'static str {
        match self {
            Drawer::Files => "ide-files",
            Drawer::Notes => "ide-notes",
            Drawer::Terminal => "ide-terminal",
        }
    }
}

/// What the frame around the editor shows (header, explorer, tabs,
/// notes, footer, phone bar): it changes on a step, a drawer, a picked
/// note or a run's end, not on every typing tick.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Frame {
    pub current: usize,
    pub viewing: usize,
    pub steps: usize,
    /// "Next" is unlocked.
    pub done: bool,
    pub open: Option<Drawer>,
    pub summary: bool,
    /// The current example was run.
    pub ran: bool,
    /// The current step has a terminal (an example).
    pub has_term: bool,
    /// The viewed file has notes or panels.
    pub has_side: bool,
    /// The viewed file has no code to show (a placeholder instead).
    pub blank: bool,
    /// The viewed file is `md`, shown as prose.
    pub prose: bool,
    /// The note shown (none while the file types).
    pub note: Option<u16>,
    /// The current step is an example, with "Run".
    pub runnable: bool,
    /// What "Next" says.
    pub label: NextLabel,
    /// The phone's Terminal button has news (a trap's result).
    pub dot: bool,
}

/// What "Next" says: on `quiz.sh`, "Next question" and, after the last
/// question, "Finish chapter".
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NextLabel {
    Next,
    NextQuestion,
    Finish,
}

impl NextLabel {
    pub fn key(self) -> &'static str {
        match self {
            NextLabel::Next => "ide-next",
            NextLabel::NextQuestion => "quiz-next-question",
            NextLabel::Finish => "quiz-finish",
        }
    }
}

impl Frame {
    pub fn body_class(self) -> &'static str {
        match (self.has_side, self.has_term) {
            (true, true) => "ide-body",
            (true, false) => "ide-body noterm",
            (false, true) => "ide-body noside",
            (false, false) => "ide-body noside noterm",
        }
    }

    /// The current step is `quiz.sh`.
    pub fn on_quiz(self) -> bool {
        self.current + 1 == self.steps
    }

    /// The editor shows a question, and not a file or a notice.
    pub fn shows_quiz(self) -> bool {
        self.viewing + 1 == self.steps && !self.blank
    }

    pub fn editor_class(self) -> &'static str {
        if self.blank {
            "ed blank"
        } else if self.shows_quiz() {
            "ed quiz"
        } else if self.prose {
            "ed prose"
        } else {
            "ed"
        }
    }
}

/// Where the player is in the chapter. The steps are the files in order,
/// then `quiz.sh` (step `files.len()`).
#[derive(Debug, Clone, PartialEq)]
pub struct IdeState {
    pub current: usize,
    /// The file in the editor: the current one or an earlier one.
    pub viewing: usize,
    /// The files whose typing has ended.
    typed: Vec<bool>,
    /// The current file's typing, while it lasts.
    pub typing: Option<Typing>,
    /// The current example's run, once "Run" was pressed.
    pub run: Option<Run>,
    /// The note the player picked in the viewed file.
    note: Option<u16>,
    pub open: Option<Drawer>,
    /// The summary is open (phone).
    pub summary: bool,
    reduced: bool,
}

impl IdeState {
    /// The chapter at its first step.
    pub fn new(files: &[FileData], reduced_motion: bool) -> IdeState {
        let mut state = IdeState {
            current: 0,
            viewing: 0,
            typed: vec![false; files.len()],
            typing: None,
            run: None,
            note: None,
            open: None,
            summary: false,
            reduced: reduced_motion,
        };
        state.enter(files, 0);
        state
    }

    /// Makes step `i` current; its file starts typing.
    fn enter(&mut self, files: &[FileData], i: usize) {
        self.current = i;
        self.viewing = i;
        self.note = None;
        self.run = None;
        self.open = None;
        self.typing = files
            .get(i)
            .filter(|f| !f.lines.is_empty())
            .map(|f| Typing::new(f.lines.iter().map(|l| l.chars).collect(), self.reduced))
            .filter(|t| !t.is_done());
        if self.typing.is_none()
            && let Some(typed) = self.typed.get_mut(i)
        {
            *typed = true;
        }
    }

    /// How many steps: the files and `quiz.sh`.
    pub fn steps(&self) -> usize {
        self.typed.len() + 1
    }

    /// Whether the current step is done, so "Next" unlocks. A trap, an
    /// incident and `quiz.sh` are done only when the server said so
    /// (`play`, the chapter going on).
    pub fn is_done(&self, files: &[FileData], play: Option<&ChapterPlay>) -> bool {
        let Some(file) = files.get(self.current) else {
            // `quiz.sh`: the question answered right.
            return play.is_some_and(ChapterPlay::quiz_done);
        };
        // Book ch. 6 (`match` on the role): every role says what "done"
        // means for it.
        match file.role {
            FileRoleView::Idea => self.typed[self.current],
            FileRoleView::Example => self.run.as_ref().is_some_and(Run::is_done),
            FileRoleView::Trap | FileRoleView::Incident => file
                .slot
                .as_ref()
                .is_some_and(|slot| play.is_some_and(|p| p.slot_solved(slot))),
        }
    }

    /// Straight to `quiz.sh`, for the pictures of `?question=chapter`.
    #[cfg(debug_assertions)]
    pub fn jump_to_quiz(&mut self, files: &[FileData]) {
        self.typed.fill(true);
        self.enter(files, files.len());
    }

    /// Whether the current step is `quiz.sh`.
    pub fn on_quiz(&self) -> bool {
        self.current + 1 == self.steps()
    }

    /// "Next": the following step, if this one is done (`quiz.sh` moves
    /// on through the server instead, see `ChapterPlay::next_question`).
    pub fn next(&mut self, files: &[FileData], play: Option<&ChapterPlay>) -> bool {
        if !self.is_done(files, play) || self.current + 1 >= self.steps() {
            return false;
        }
        self.enter(files, self.current + 1);
        true
    }

    /// Shows file `i` in the editor, if it was opened already.
    pub fn show(&mut self, i: usize) {
        if i <= self.current {
            self.viewing = i;
            self.note = None;
        }
    }

    /// One typing tick. Returns whether more is to come.
    pub fn tick_typing(&mut self) -> bool {
        let more = self.typing.as_mut().is_some_and(Typing::tick);
        if !more {
            self.end_typing();
        }
        more
    }

    fn end_typing(&mut self) {
        if self.typing.take().is_some() {
            self.typed[self.current] = true;
        }
    }

    /// A tap on the editor or the terminal: ends the typing, or else the
    /// run's output. Returns whether anything was cut short.
    pub fn skip(&mut self) -> bool {
        if self.typing.is_some() {
            self.end_typing();
            true
        } else if let Some(run) = self.run.as_mut().filter(|run| !run.is_done()) {
            run.skip();
            true
        } else {
            false
        }
    }

    /// "Run" on the current example: the typing ends and the output starts.
    pub fn start_run(&mut self, files: &[FileData]) -> bool {
        let Some(file) = files
            .get(self.current)
            .filter(|f| f.role == FileRoleView::Example)
        else {
            return false;
        };
        self.end_typing();
        self.viewing = self.current;
        self.run = Some(Run::start(
            file.command.as_deref(),
            file.output.as_deref(),
            self.reduced,
        ));
        true
    }

    /// One line of the run's output. Returns whether more is to come.
    pub fn tick_run(&mut self) -> bool {
        self.run.as_mut().is_some_and(Run::tick)
    }

    /// What the frame shows now.
    pub fn frame(&self, files: &[FileData], play: Option<&ChapterPlay>) -> Frame {
        let viewed = files.get(self.viewing);
        let role = files.get(self.current).map(|f| f.role);
        let done = self.is_done(files, play);
        let label = match (self.on_quiz(), done) {
            (true, true) if play.is_some_and(ChapterPlay::quiz_last) => NextLabel::Finish,
            (true, true) => NextLabel::NextQuestion,
            _ => NextLabel::Next,
        };
        let has_term = matches!(role, Some(FileRoleView::Example | FileRoleView::Trap));
        // A trap's result is in the terminal: the phone's button says so.
        let trap_result = role == Some(FileRoleView::Trap)
            && files[self.current]
                .slot
                .as_ref()
                .and_then(|slot| play?.slot(slot))
                .is_some_and(|slot| slot.verdict.is_some());
        // No chapter going on (the `?ide=fixture` preview) or no quiz.
        let unavailable = play.is_none_or(ChapterPlay::unavailable);
        // Book ch. 6 (`match` with guards): the editor is a centred notice
        // when a judged file cannot be shown; `quiz.sh` is a card.
        let blank = match viewed {
            None => unavailable,
            Some(f) if f.slot.is_some() && unavailable => true,
            Some(f) => f.lines.is_empty(),
        };
        Frame {
            current: self.current,
            viewing: self.viewing,
            steps: self.steps(),
            done,
            open: self.open,
            summary: self.summary,
            ran: self.run.is_some(),
            has_term,
            has_side: viewed.is_some_and(FileData::has_side),
            blank,
            prose: viewed.is_some_and(|f| f.lang == "md"),
            note: self.note_line(files),
            runnable: role == Some(FileRoleView::Example),
            label,
            dot: trap_result && self.open != Some(Drawer::Terminal),
        }
    }

    /// What the editor draws over the viewed file's lines.
    pub fn marks(&self, files: &[FileData]) -> Marks {
        Marks {
            selected: self.note_line(files),
            typing: self.typing_in(self.viewing),
            ..Marks::default()
        }
    }

    /// The typing position in file `i`, if it is being typed.
    pub fn typing_in(&self, i: usize) -> Option<(usize, usize)> {
        self.typing
            .as_ref()
            .filter(|_| i == self.current)
            .map(Typing::at)
    }

    /// The note shown for the viewed file: the one picked, or the first;
    /// none while it types.
    pub fn note_line(&self, files: &[FileData]) -> Option<u16> {
        if self.typing_in(self.viewing).is_some() {
            return None;
        }
        let notes = &files.get(self.viewing)?.notes;
        self.note
            .filter(|line| notes.contains_key(line))
            .or_else(|| notes.keys().next().copied())
    }

    /// Picks the note of `line`, if it has one.
    pub fn pick_note(&mut self, files: &[FileData], line: u16) -> bool {
        let noted = files
            .get(self.viewing)
            .is_some_and(|f| f.notes.contains_key(&line));
        if noted {
            self.note = Some(line);
        }
        noted
    }

    /// The previous (`-1`) or next (`1`) note.
    pub fn step_note(&mut self, files: &[FileData], by: isize) {
        let Some(file) = files.get(self.viewing) else {
            return;
        };
        let lines: Vec<u16> = file.notes.keys().copied().collect();
        let at = self
            .note_line(files)
            .and_then(|line| lines.iter().position(|&l| l == line));
        if let Some(line) = at
            .and_then(|at| at.checked_add_signed(by))
            .and_then(|at| lines.get(at))
        {
            self.note = Some(*line);
        }
    }

    /// Opens a drawer, or closes it if it is open.
    pub fn toggle(&mut self, drawer: Drawer) {
        self.open = if self.open == Some(drawer) {
            None
        } else {
            Some(drawer)
        };
    }
}

/// Whether the window is wide (the desktop layout); a phone gets the
/// drawers.
pub(crate) fn wide() -> bool {
    window()
        .inner_width()
        .ok()
        .and_then(|w| w.as_f64())
        .is_some_and(|w| w >= crate::chat_log::WIDE_PX)
}

/// The colour of a file icon's band, by language.
fn icon_band(lang: &str) -> &'static str {
    match lang {
        "md" | "quiz" | "test" => "#ffd75e",
        "java" => "#ff8f6b",
        "python" => "#7fe0c0",
        "kotlin" => "#c9a7ff",
        "sql" => "#8fd0ff",
        "bash" | "sh" => "#9ad67a",
        "yaml" => "#ff8fc0",
        "json" => "#f2c14a",
        "log" => "#b8b0c8",
        _ => "#e9e3f2",
    }
}

/// Writes a pixel page with a band in the language's colour (`quiz` for
/// `quiz.sh`, with its mark).
pub(crate) fn file_icon(out: &mut String, lang: &str) {
    out.push_str(concat!(
        r#"<svg class="fico" width="16" height="20" viewBox="0 0 8 10" shape-rendering="crispEdges" aria-hidden="true">"#,
        r##"<path d="M0 0h6v1h1v1h1v8H0z" fill="#120f18"/><path d="M1 1h4v2h2v6H1z" fill="#e9e3f2"/>"##,
        r##"<path d="M5 1h1v1h1v1H5z" fill="#a59cb5"/><path d="M1 2h3v1H1zM1 4h4v1H1z" fill="#6e6680"/>"##,
        r#"<path d="M1 6h6v3H1z" fill=""#
    ));
    out.push_str(icon_band(lang));
    out.push_str(r#""/>"#);
    if lang == "quiz" {
        out.push_str(r##"<path d="M3 6h2v1H3zM4 7h1v1H4zM3 8h1v1H3z" fill="#120f18"/>"##);
    }
    out.push_str("</svg>");
}

/// Writes an outline icon, as the `Icon` component draws it.
pub(crate) fn icon(out: &mut String, paths: &str) {
    out.push_str(concat!(
        r#"<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" "#,
        r#"stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">"#
    ));
    out.push_str(paths);
    out.push_str("</svg>");
}

/// The number in `data-n` of the element under a click (or its closest
/// parent that has one): the step, line or note button clicked.
// Book ch. 10 (generics with a trait bound): any `T` that `parse` can make
// (`usize`, `u16`, `isize`), so one helper reads every kind of number.
pub(crate) fn clicked_n<T: std::str::FromStr>(
    ev: &web_sys::MouseEvent,
    selector: &str,
) -> Option<T> {
    clicked(ev, selector, "data-n")?.parse().ok()
}

/// The `attr` of the element under a click, or of its closest parent that
/// matches `selector`.
pub(crate) fn clicked(ev: &web_sys::MouseEvent, selector: &str, attr: &str) -> Option<String> {
    use wasm_bindgen::JsCast;
    // Book ch. 6 (`?` on `Option`): any missing piece (no target, not an
    // element, not inside such an element) ends with `None`.
    let target = ev.target()?.dyn_into::<web_sys::Element>().ok()?;
    let found = target.closest(selector).ok()??;
    found.get_attribute(attr)
}

/// Call before a question card's HTML is replaced: once the new one is
/// there, the same code is scrolled where it was, and focused if it was.
pub(crate) fn keep_snippet() {
    use wasm_bindgen::JsCast;
    let find = || document().query_selector(".snip").ok().flatten();
    let Some(old) = find() else {
        return;
    };
    let (text, top) = (old.text_content(), old.scroll_top());
    let focused = document().active_element().as_ref() == Some(&old);
    if top == 0 && !focused {
        return;
    }
    // Book ch. 13 (closures): `move` hands the closure what was noted, since
    // it runs after this function has returned.
    request_animation_frame(move || {
        let Some(new) = find().filter(|new| *new != old && new.text_content() == text) else {
            return;
        };
        if focused && let Some(el) = new.dyn_ref::<web_sys::HtmlElement>() {
            let _ = el.focus();
        }
        new.set_scroll_top(top);
    });
}

/// Runs `tick` every `ms` until it returns `false`; a new call replaces
/// the old timer.
fn animate(slot: StoredValue<Option<IntervalHandle>>, ms: u64, tick: impl Fn() -> bool + 'static) {
    if let Some(old) = slot.get_value() {
        old.clear();
    }
    // Book ch. 13 (closures): the timer keeps the closure and calls it on
    // every tick; it clears itself once `tick` says there is no more.
    let handle = set_interval_with_handle(
        move || {
            if !tick()
                && let Some(handle) = slot.get_value()
            {
                handle.clear();
                slot.set_value(None);
            }
        },
        Duration::from_millis(ms),
    )
    .ok();
    slot.set_value(handle);
}

/// The name of a track, in the player's language (the `track-<id>` keys
/// of the first-login screen).
fn track_name(lang: Lang, track: Track) -> String {
    t(lang, &format!("track-{}", track.id()))
}

/// Runs one change on the chapter going on and sends the message it
/// returns, if any.
fn act(
    play: RwSignal<Option<ChapterPlay>>,
    send: Callback<ClientMsg, bool>,
    change: impl FnOnce(&mut ChapterPlay) -> Option<ClientMsg>,
) {
    let mut out = None;
    play.update(|p| {
        if let Some(p) = p {
            out = change(p);
        }
    });
    if let Some(msg) = out {
        send.run(msg);
    }
}

/// The IDE on chapter `chapter` of `lesson`.
#[allow(clippy::too_many_arguments)]
#[component]
pub fn Ide(
    lang: Lang,
    lesson: Rc<LessonView>,
    /// The chapter's `index` (from 1).
    chapter: u8,
    /// The player's track (`None` for a guest): picks the code variant.
    mine: Option<Track>,
    /// The chapter going on, as the server judges it (M3 Task 17).
    play: RwSignal<Option<ChapterPlay>>,
    /// Sends a study message to the server.
    send: Callback<ClientMsg, bool>,
    /// The reports of questions (M9 Task 24).
    questions: QuestionDesk,
    /// Draws the master who asks the questions.
    draw: PortraitDrawer,
    on_close: Callback<()>,
) -> impl IntoView {
    let l = lang;
    let (npc, look) = (lesson.npc.clone(), portrait_look(lesson.npc_look.as_ref()));
    // Book ch. 9 (`?` on `Option`): an unknown chapter draws nothing.
    let chapter = lesson.chapters.iter().find(|c| c.index == chapter)?;
    let chapter = pick_chapter(chapter, mine);
    let files = prepare(chapter, mine);
    let reduced = crate::scene::reduced_motion();
    let state = RwSignal::new(IdeState::new(&files, reduced));
    let files = StoredValue::new_local(files);
    // The chapter as the lesson has it, to start over after a reconnect.
    let source = StoredValue::new_local(chapter.clone());
    // Bumped when the server's view of a trap or incident fills a file.
    let filled = RwSignal::new(0u32);
    // `StoredValue` is a `Copy` handle, so every closure below can keep one.
    let quiz_name = StoredValue::new(t(l, "ide-quiz-file"));

    // Book ch. 3 (`if` is an expression): the extra chapter has its own
    // title; a required one says where it sits.
    let title = StoredValue::new(if chapter.extra {
        t_args(
            l,
            "ide-extra-title",
            &[("title", Arg::Text(&chapter.title))],
        )
    } else {
        let n = lesson.chapters.iter().filter(|c| !c.extra).count();
        t_args(
            l,
            "ide-chapter-title",
            &[
                ("k", Arg::Num(i64::from(chapter.index))),
                ("n", Arg::Num(n as i64)),
                ("title", Arg::Text(&chapter.title)),
            ],
        )
    });
    let mut summary = String::new();
    for item in &chapter.summary {
        html::rich_in(&mut summary, "li", "", item);
    }

    // The timers: the typing and the terminal's output.
    let typer = StoredValue::new(None::<IntervalHandle>);
    let runner = StoredValue::new(None::<IntervalHandle>);
    on_cleanup(move || {
        for slot in [typer, runner] {
            if let Some(handle) = slot.get_value() {
                handle.clear();
            }
        }
    });
    #[cfg(debug_assertions)]
    let type_ms = crate::debug::ide_type_ms().unwrap_or(TYPE_TICK_MS);
    #[cfg(not(debug_assertions))]
    let type_ms = TYPE_TICK_MS;
    let start_typing = move || {
        if state.with_untracked(|s| s.typing.is_some()) {
            animate(typer, type_ms, move || {
                let mut more = false;
                state.update(|s| more = s.tick_typing());
                more
            });
        }
    };
    #[cfg(debug_assertions)]
    if crate::debug::ide_on_quiz() {
        state.update(|s| files.with_value(|f| s.jump_to_quiz(f)));
    }
    start_typing();

    // A trap or an incident asks the server for its view when its step
    // comes (or is shown again); `quiz.sh` asks for its first question.
    let enter_step = move || {
        let current = state.with_untracked(|s| s.current);
        // Book ch. 6 (nested `Option`s): no file is `quiz.sh`; a file
        // without a slot is read, not judged.
        match files.with_value(|f| f.get(current).map(|f| f.slot.clone())) {
            Some(Some(slot)) => act(play, send, move |p| p.open_slot(&slot)),
            Some(None) => {}
            None => act(play, send, ChapterPlay::enter_quiz),
        }
    };
    enter_step();

    // The server's view of a trap or incident becomes the file's code,
    // notes and panels, shown by the editor as any other file.
    Effect::new(move |_| {
        let mut changed = false;
        play.with(|p| {
            let Some(p) = p else {
                return;
            };
            files.update_value(|fs| {
                for file in fs.iter_mut().filter(|f| f.lines.is_empty()) {
                    let view = file
                        .slot
                        .as_ref()
                        .and_then(|slot| p.slot(slot)?.view.as_ref());
                    if let Some(view) = view {
                        judge::fill_slot(file, view);
                        changed = true;
                    }
                }
            });
        });
        if changed {
            filled.update(|n| *n += 1);
            state.update(|_| {});
        }
    });
    // After a reconnect the chapter starts over (nothing is saved before
    // it is done): back to step 1, with every file as the lesson has it.
    let epoch = Memo::new(move |_| play.with(|p| p.as_ref().map_or(0, ChapterPlay::epoch)));
    Effect::new(move |before: Option<u32>| {
        let now = epoch.get();
        if before.is_some_and(|before| before != now) {
            files.set_value(source.with_value(|c| prepare(c, mine)));
            state.set(files.with_value(|f| IdeState::new(f, reduced)));
            start_typing();
            enter_step();
        }
        now
    });

    // What each part of the screen depends on, so it is rebuilt only when
    // that changes: the frame on a step, a drawer or a run's end; the
    // editor also on every typing tick; the terminal on each output line.
    let frame = Memo::new(move |_| {
        state.with(|s| files.with_value(|f| play.with(|p| s.frame(f, p.as_ref()))))
    });
    let marks = Memo::new(move |_| state.with(|s| (s.viewing, s.marks(&files.read_value()))));
    let run_lines = Memo::new(move |_| state.with(|s| s.run.clone()));
    // A step's name and icon; the step after the files is `quiz.sh`.
    let name_of = move |i: usize| {
        files.with_value(|f| {
            f.get(i).map_or_else(
                || (quiz_name.get_value(), "quiz".to_string()),
                |f| (f.name.clone(), f.lang.clone()),
            )
        })
    };

    let skip = move || {
        state.update(|s| {
            s.skip();
        })
    };
    let next = move || {
        // `quiz.sh` moves on through the server: the next question, or
        // finishing the chapter.
        if state.with_untracked(IdeState::on_quiz) {
            act(play, send, ChapterPlay::next_question);
            return;
        }
        let mut moved = false;
        state.update(|s| {
            moved = files.with_value(|f| play.with_untracked(|p| s.next(f, p.as_ref())));
        });
        if moved {
            start_typing();
            enter_step();
        }
    };
    let run = move || {
        let mut started = false;
        state.update(|s| {
            started = files.with_value(|f| s.start_run(f));
            if started && !wide() {
                s.open = Some(Drawer::Terminal);
            }
        });
        if started && state.with_untracked(|s| s.run.as_ref().is_some_and(|r| !r.is_done())) {
            animate(runner, RUN_TICK_MS, move || {
                let mut more = false;
                state.update(|s| more = s.tick_run());
                more
            });
        }
    };
    let show = move |i: usize| {
        state.update(|s| {
            s.show(i);
            if !wide() {
                s.open = None;
            }
        });
        // Showing the current step again asks again for what a refusal
        // left unasked.
        if state.with_untracked(|s| s.current == i) {
            enter_step();
        }
    };
    // What the current step is: its slot (a trap's when `trap`), or
    // `None` for `quiz.sh`; nothing while an earlier file is viewed.
    let judged_step = move || {
        let (current, viewing) = state.with_untracked(|s| (s.current, s.viewing));
        (current == viewing).then(|| {
            files.with_value(|f| {
                f.get(current)
                    .map(|f| (f.slot.clone(), f.role == FileRoleView::Trap))
            })
        })
    };
    // A tap on an option of an incident answers it. A question's options are
    // radio buttons: they only mark one, and "Answer" sends it.
    let choose = move |option: u8| {
        if let Some(Some((Some(slot), false))) = judged_step() {
            act(play, send, move |p| p.pick_option(&slot, option));
        }
    };
    let marked = RwSignal::new(0u32);
    let quiz_does = question::action_of(play, marked);
    let answer = move || act(play, send, ChapterPlay::answer_chosen);
    let on_line = move |line: u16, again: bool| {
        // A trap's line, or a `bug` question's, is an answer.
        match judged_step() {
            Some(Some((Some(slot), true))) => {
                if !again {
                    act(play, send, move |p| p.pick_line(&slot, line));
                }
                return;
            }
            Some(None) => {
                let bug = play.with_untracked(|p| {
                    p.as_ref()
                        .and_then(|p| p.quiz.asked.as_ref())
                        .is_some_and(|a| matches!(a.view, QuestionView::Bug { .. }))
                });
                if bug && !again {
                    act(play, send, move |p| p.answer(Pick::Line(line)));
                }
                return;
            }
            _ => {}
        }
        state.update(|s| {
            if s.skip() {
                return;
            }
            if files.with_value(|f| s.pick_note(f, line)) && !wide() {
                s.open = Some(Drawer::Notes);
            }
        })
    };
    // A click on an incident's option answers; on a line, picks its note
    // (or answers a trap or a `bug` question); anywhere else in the editor
    // skips the typing. The second click of a double click is not one more
    // answer: the first may have been judged wrong already.
    let on_editor = move |ev: web_sys::MouseEvent| {
        let again = question::second_click(&ev);
        if let Some(option) =
            clicked(&ev, "button[data-opt]", "data-opt").and_then(|o| o.parse().ok())
        {
            if !again {
                choose(option);
            }
            return;
        }
        match clicked_n::<u16>(&ev, ".l") {
            Some(line) => on_line(line, again),
            None => skip(),
        }
    };
    let toggle = move |drawer: Drawer| state.update(|s| s.toggle(drawer));

    // The header's step and, on a phone, the summary button.
    let step_and_summary = move || {
        let fr = frame.get();
        let step = t_args(
            l,
            "ide-step",
            &[
                ("i", Arg::Num(fr.current as i64 + 1)),
                ("n", Arg::Num(fr.steps as i64)),
            ],
        );
        let mut out = String::new();
        html::span(&mut out, "stp", &step);
        out.push_str(
            "<button class=\"ui-btn sumbtn\" type=\"button\" data-act=\"sum\" aria-expanded=\"",
        );
        out.push_str(if fr.summary { "true\">" } else { "false\">" });
        html::text(&mut out, &t(l, "ide-summary"));
        out.push_str(&svg(if fr.summary { Icon::Up } else { Icon::Down }));
        out.push_str("</button>");
        out
    };

    // The explorer: every file and `quiz.sh`, with its state. Its HTML
    // is one string (see `html`); a click finds the step by its `data-n`.
    let explorer = move || {
        let fr = frame.get();
        let mut out = String::new();
        for i in 0..fr.steps {
            let (name, lang) = name_of(i);
            let state = file_state(i, fr.current);
            let (class, key, mark) = match state {
                FileState::Done => ("fr done", "ide-file-done", Icon::Check),
                FileState::Current => ("fr cur", "ide-file-current", Icon::Dot),
                FileState::Locked => ("fr locked", "ide-file-locked", Icon::Lock),
            };
            out.push_str("<li><button type=\"button\" class=\"");
            out.push_str(class);
            if i == fr.viewing && state != FileState::Current {
                out.push_str(" view");
            }
            out.push_str("\" data-n=\"");
            out.push_str(&i.to_string());
            if state == FileState::Locked {
                out.push_str("\" aria-disabled=\"true");
            }
            out.push_str("\" aria-label=\"");
            html::text(&mut out, &name);
            out.push_str(", ");
            html::text(&mut out, &t(l, key));
            out.push_str("\">");
            file_icon(&mut out, &lang);
            html::span(&mut out, "nm", &name);
            out.push_str("<span class=\"fs\">");
            out.push_str(&svg(mark));
            out.push_str("</span></button></li>");
        }
        out
    };
    let on_step = move |ev: web_sys::MouseEvent| {
        if let Some(i) = clicked_n::<usize>(&ev, "[data-n]")
            && i <= frame.get_untracked().current
        {
            show(i);
        }
    };

    // The tabs of the files opened so far.
    let tab_bar = NodeRef::<Div>::new();
    let tabs = move || {
        let fr = frame.get();
        let mut out = String::new();
        for i in 0..=fr.current {
            let (name, lang) = name_of(i);
            out.push_str("<button class=\"ft\" role=\"tab\" type=\"button\" data-n=\"");
            out.push_str(&i.to_string());
            out.push_str("\" aria-selected=\"");
            out.push_str(if i == fr.viewing { "true" } else { "false" });
            out.push_str("\">");
            file_icon(&mut out, &lang);
            html::text(&mut out, &name);
            out.push_str("</button>");
        }
        out
    };
    let place = Memo::new(move |_| frame.with(|fr| (fr.current, fr.viewing)));
    // The bar shows the selected tab whole, starting at a tab's edge
    // (reference choice 20); a new file starts at its top.
    let editor_box = NodeRef::<Div>::new();
    Effect::new(move |_| {
        let _ = place.get();
        if let Some(ed) = editor_box.get_untracked() {
            ed.set_scroll_top(0);
        }
        if let Some(bar) = tab_bar.get_untracked() {
            request_animation_frame(move || scroll_tabs(&bar));
        }
    });
    let on_resize = window_event_listener(leptos::ev::resize, move |_| {
        if let Some(bar) = tab_bar.get_untracked() {
            scroll_tabs(&bar);
        }
    });
    on_cleanup(move || on_resize.remove());

    // The editor: the viewed file's lines, a judged step as the server
    // shows it, or a placeholder.
    let editor = move || {
        keep_snippet();
        question::keep_place();
        let _ = filled.get();
        let (viewing, marks) = marks.get();
        let current = frame.with(|fr| fr.current);
        let mut out = String::new();
        play.with(|p| {
            files.with_value(|f| {
                let p = p.as_ref();
                notices(&mut out, l, p, viewing, f.get(viewing).is_none());
                // Book ch. 6 (`match` with guards): `quiz.sh`, a judged
                // file, or a file to read.
                match f.get(viewing) {
                    None => match p.filter(|p| !p.unavailable()) {
                        Some(p) => {
                            judge::quiz_html(&mut out, l, p);
                            spot_html(&mut out, l, questions.spot(Seen::Lesson(p)));
                        }
                        None => placeholder(&mut out, l),
                    },
                    Some(file) if file.slot.is_some() => {
                        judged_file(&mut out, l, file, p, marks, viewing == current)
                    }
                    Some(file) => read_file(&mut out, l, file, marks),
                }
            })
        });
        out
    };
    // What to find in a trap, and its result, above the editor.
    let ask = move || {
        let _ = filled.get();
        let viewing = frame.with(|fr| fr.viewing);
        let mut out = String::new();
        play.with(|p| {
            files.with_value(|f| {
                let (Some(p), Some(file)) = (p, f.get(viewing)) else {
                    return;
                };
                if p.unavailable() || file.role != FileRoleView::Trap {
                    return;
                }
                if let Some(slot) = shown_slot(file, p) {
                    judge::trap_ask(&mut out, l, slot);
                }
            })
        });
        out
    };
    let skip_button = move || {
        marks.with(|(_, m)| m.typing.is_some()).then(|| {
            view! {
                <button class="ui-btn skip" type="button" on:click=move |_| skip()>
                    <Glyph icon=Icon::Skip />{t(l, "ide-tap-skip")}
                </button>
            }
        })
    };

    // The terminal of the current example, or the current trap's check.
    let terminal = move || {
        let current = place.get().0;
        let (name, _) = name_of(current);
        let trap = files.with_value(|f| {
            f.get(current)
                .filter(|f| f.role == FileRoleView::Trap)
                .and_then(|f| f.slot.clone())
        });
        match trap {
            Some(slot) => {
                play.with(|p| judge::trap_term(l, &name, p.as_ref().and_then(|p| p.slot(&slot))))
            }
            None => run_lines.with(|run| term_html(l, run.as_ref(), &name)),
        }
    };

    // The notes and the side panels of the viewed file, as one string; the
    // note arrows carry the step (-1 or 1) in `data-n`.
    let side = move || {
        let _ = filled.get();
        let fr = frame.get();
        let mut out = String::new();
        files.with_value(|f| {
            let Some(file) = f.get(fr.viewing) else {
                return;
            };
            let count = file.notes.len();
            if count > 0 {
                out.push_str("<div class=\"side-h\"><h4 class=\"sec-h notes-h\">");
                out.push_str(&svg(Icon::Doc));
                html::text(&mut out, &t(l, "ide-notes"));
                out.push_str("</h4>");
                let at = fr
                    .note
                    .and_then(|line| file.notes.keys().position(|&k| k == line));
                if let Some(at) = at {
                    let of = t_args(
                        l,
                        "ide-note-of",
                        &[
                            ("i", Arg::Num(at as i64 + 1)),
                            ("n", Arg::Num(count as i64)),
                        ],
                    );
                    out.push_str("<span class=\"nnav\">");
                    note_arrow(&mut out, &t(l, "ide-note-prev"), "-1", at == 0, Icon::Left);
                    html::span(&mut out, "", &of);
                    note_arrow(
                        &mut out,
                        &t(l, "ide-note-next"),
                        "1",
                        at + 1 >= count,
                        Icon::Right,
                    );
                    out.push_str("</span>");
                }
                out.push_str("</div>");
                // The picked line's note, or the hint (while it types).
                match fr
                    .note
                    .and_then(|line| Some((line, file.notes.get(&line)?)))
                {
                    Some((line, text)) => {
                        out.push_str("<div class=\"note\">");
                        let chip = t_args(l, "ide-note-line", &[("n", Arg::Num(i64::from(line)))]);
                        html::span(&mut out, "nl", &chip);
                        html::rich_in(&mut out, "div", "", text);
                    }
                    None => {
                        out.push_str("<div class=\"note empty\">");
                        html::rich_in(&mut out, "div", "", &t(l, "ide-note-hint"));
                    }
                }
                out.push_str("</div>");
            }
            for panel in &file.panels {
                panel_html(&mut out, panel);
            }
        });
        out
    };
    let on_note_arrow = move |ev: web_sys::MouseEvent| {
        if let Some(by) = clicked_n::<isize>(&ev, "button[data-n]") {
            state.update(|s| files.with_value(|f| s.step_note(f, by)));
        }
    };

    // "Run" for an example, and "Next", locked until the step is done.
    let run_button = move |out: &mut String, class: &str| {
        let play = svg(Icon::Play);
        button(out, class, "run", &play, &t(l, "ide-run"), "", None);
    };
    let next_button = move |out: &mut String, fr: Frame| {
        question::keep_place();
        if fr.on_quiz() {
            let action = quiz_does.get();
            // Another file covers the question: its button waits with it.
            let action = match action {
                QuizAction::Next(_) => action,
                _ if fr.viewing == fr.current => action,
                _ => QuizAction::Locked,
            };
            judge::quiz_button(out, l, action, NextLabel::Finish.key());
        } else if fr.done {
            let label = t(l, fr.label.key());
            let arrow = svg(Icon::Next);
            button(out, "ui-btn ui-main", "next", "", &label, &arrow, None);
        } else {
            let hint = t(l, "ide-next-locked");
            let lock = svg(Icon::Lock);
            button(out, "ui-btn", "", &lock, &t(l, "ide-next"), "", Some(&hint));
        }
    };
    let ran_class = move |fr: Frame| if fr.ran { "ui-btn ran" } else { "ui-btn" };
    // The footer: the viewed file, "Run" (an example) and "Next".
    let footer = move || {
        let fr = frame.get();
        let (name, lang) = name_of(fr.viewing);
        let mut out = String::from("<span class=\"where\">");
        file_icon(&mut out, &lang);
        out.push_str("<b>");
        html::text(&mut out, &name);
        out.push_str("</b></span>");
        if fr.runnable {
            run_button(&mut out, ran_class(fr));
        }
        next_button(&mut out, fr);
        out
    };
    // The phone's bar: Files, Notes and Terminal, and the main action
    // ("Run" until the example ran, then "Next").
    let phone_bar = move || {
        let fr = frame.get();
        let mut out = String::new();
        for (drawer, mark, key, enabled) in [
            (Drawer::Files, Icon::Files, "ide-files", true),
            (Drawer::Notes, Icon::Doc, "ide-notes", fr.has_side),
            (
                Drawer::Terminal,
                Icon::Terminal,
                "ide-terminal",
                fr.has_term,
            ),
        ] {
            out.push_str("<button class=\"tg\" type=\"button\" ");
            if enabled {
                out.push_str("data-act=\"");
                out.push_str(drawer.name());
                out.push('"');
            } else {
                out.push_str("aria-disabled=\"true\"");
            }
            out.push_str(if fr.open == Some(drawer) {
                " aria-pressed=\"true\">"
            } else {
                " aria-pressed=\"false\">"
            });
            out.push_str(&svg(mark));
            html::text(&mut out, &t(l, key));
            if drawer == Drawer::Terminal && fr.dot {
                out.push_str("<span class=\"dot\"></span>");
            }
            out.push_str("</button>");
        }
        if fr.runnable && !fr.ran {
            run_button(&mut out, "ui-btn ui-main");
        } else {
            next_button(&mut out, fr);
        }
        out
    };
    // A drawer's title bar (phone); the terminal's also has "Run".
    let drawer_head = move |out: &mut String, drawer: Drawer, fr: Frame| {
        out.push_str("<div class=\"drw-h\"><h3>");
        html::text(out, &t(l, drawer.key()));
        out.push_str("</h3>");
        if drawer == Drawer::Terminal && fr.runnable {
            run_button(out, ran_class(fr));
        }
        out.push_str("<button class=\"ui-btn ui-square\" type=\"button\" data-act=\"");
        out.push_str(drawer.name());
        out.push_str("\" aria-label=\"");
        html::text(out, &t(l, "dialog-close"));
        out.push_str("\">");
        out.push_str(&svg(Icon::Close));
        out.push_str("</button></div>");
    };
    // A section title with its icon (wide screens).
    let section = move |out: &mut String, mark: Icon, key: &str| {
        out.push_str("<h4 class=\"sec-h\">");
        out.push_str(&svg(mark));
        html::text(out, &t(l, key));
        out.push_str("</h4>");
    };
    // The explorer's drawer: its title bars and the list.
    let explorer_box = move || {
        let mut out = String::new();
        drawer_head(&mut out, Drawer::Files, frame.get());
        section(&mut out, Icon::Files, "ide-files");
        out.push_str("<ul class=\"fl\">");
        out.push_str(&explorer());
        out.push_str("</ul>");
        out
    };
    // The terminal's title bars.
    let term_head = move || {
        let mut out = String::new();
        drawer_head(&mut out, Drawer::Terminal, frame.get());
        out.push_str("<div class=\"term-h\">");
        section(&mut out, Icon::Terminal, "ide-terminal");
        out.push_str("</div>");
        out
    };
    // The notes' drawer: its title bar, the notes and the panels.
    let side_box = move || {
        let mut out = String::new();
        drawer_head(&mut out, Drawer::Notes, frame.get());
        out.push_str("<div class=\"side-scroll\">");
        out.push_str(&side());
        out.push_str("</div>");
        out
    };
    // The header: the book, the title, the step, "Summary" and Close.
    let header = move || {
        let mut out = svg(Icon::Book);
        out.push_str("<h2 id=\"ide-t\">");
        title.with_value(|title| html::text(&mut out, title));
        out.push_str("</h2>");
        out.push_str(&step_and_summary());
        out.push_str(
            "<button class=\"ui-btn close\" type=\"button\" data-act=\"close\" aria-label=\"",
        );
        let close = t(l, "dialog-close");
        html::text(&mut out, &close);
        out.push_str("\">");
        out.push_str(&svg(Icon::Close));
        html::span(&mut out, "lbl", &close);
        out.push_str("</button>");
        out
    };
    // Every button above carries its action in `data-act`, so one handler
    // on the whole IDE serves them all.
    let on_act = move |ev: web_sys::MouseEvent| {
        let Some(act) = clicked(&ev, "[data-act]", "data-act") else {
            return;
        };
        if state.with_untracked(IdeState::on_quiz)
            && matches!(act.as_str(), "next" | "again")
            && question::second_click(&ev)
        {
            return;
        }
        match act.as_str() {
            "sum" => state.update(|s| s.summary = !s.summary),
            "run" => run(),
            "next" => next(),
            "answer" => answer(),
            "again" => play.update(|p| {
                if let Some(p) = p {
                    p.answer_again();
                }
            }),
            "question" => play.with_untracked(|p| {
                if let Some(p) = p {
                    questions.open(Seen::Lesson(p));
                }
            }),
            "dim" => state.update(|s| s.open = None),
            "close" => on_close.run(()),
            name => {
                if let Some(drawer) = Drawer::from_name(name) {
                    toggle(drawer);
                }
            }
        }
    };

    // Book ch. 6 (enums): which part of the screen to write. All parts go
    // through one closure, so the `.wasm` holds one copy of the code that
    // keeps an element's HTML up to date, not one per part.
    let write = move |part: Part| match part {
        Part::Header => header(),
        Part::Explorer => explorer_box(),
        Part::Tabs => tabs(),
        Part::Ask => ask(),
        Part::Editor => editor(),
        Part::TermHead => term_head(),
        Part::Terminal => terminal(),
        Part::Side => side_box(),
        Part::Footer => footer(),
        Part::Bar => phone_bar(),
    };
    let part = move |part: Part| move || write(part);
    // The master who asks, above the question; not with the notice shown when
    // there is no quiz.
    let asking = Memo::new(move |_| frame.with(|fr| fr.shows_quiz()));
    let quiz_head = move || {
        asking.get().then(|| {
            view! { <QuizHead lang=l look=look npc=npc.clone() draw=draw play=play /> }
        })
    };

    Some(view! {
        <div class=move || if frame.get().summary { "ide ide-les sum-open" } else { "ide ide-les" }
            role="dialog" aria-modal="true" aria-labelledby="ide-t" on:click=on_act
            on:keydown=move |ev| {
                if question::quiz_key(&ev) {
                    answer();
                }
            }
            data-open=move || frame.get().open.map(Drawer::name)>
            <div class="ide-h" inner_html=part(Part::Header)></div>
            <ul class="ide-sum" aria-label=t(l, "ide-summary") inner_html=summary></ul>
            <div class=move || frame.get().body_class()>
                <nav class="exp" aria-label=t(l, "ide-files") on:click=on_step inner_html=part(Part::Explorer)></nav>
                <div class="mid">
                    <div class="ftw">
                        <div class="ftabs" role="tablist" node_ref=tab_bar on:click=on_step
                            on:scroll=move |_| {
                                if let Some(bar) = tab_bar.get_untracked() {
                                    fade_tabs(&bar);
                                }
                            }
                            inner_html=part(Part::Tabs)></div>
                    </div>
                    <div class="edw">
                        <div class="ed-ask" inner_html=part(Part::Ask)></div>
                        <div class=move || frame.get().editor_class() node_ref=editor_box
                            on:click=on_editor on:change=move |ev| question::mark(&ev, play, marked)>
                            {quiz_head}
                            <div class="ed-in" inner_html=part(Part::Editor)></div>
                        </div>
                        {skip_button}
                    </div>
                    <section class="term" aria-label=t(l, "ide-terminal")>
                        <div class="dc" inner_html=part(Part::TermHead)></div>
                        <div class="term-b" aria-live="polite" on:click=move |_| skip() inner_html=part(Part::Terminal)></div>
                    </section>
                </div>
                <aside class="side" aria-label=t(l, "ide-notes") on:click=on_note_arrow inner_html=part(Part::Side)></aside>
                <div class="dim" data-act="dim"></div>
            </div>
            <div class="ide-f" inner_html=part(Part::Footer)></div>
            <div class="ide-bar" inner_html=part(Part::Bar)></div>
        </div>
    })
}

/// A part of the IDE whose HTML is written as one string.
#[derive(Debug, Clone, Copy)]
enum Part {
    Header,
    Explorer,
    Tabs,
    Ask,
    Editor,
    TermHead,
    Terminal,
    Side,
    Footer,
    Bar,
}

/// A note arrow: `by` is the step it takes (`-1` or `1`).
fn note_arrow(out: &mut String, label: &str, by: &str, disabled: bool, mark: Icon) {
    out.push_str("<button class=\"ui-btn ui-square\" type=\"button\" data-n=\"");
    out.push_str(by);
    out.push_str("\" aria-label=\"");
    html::text(out, label);
    out.push('"');
    if disabled {
        out.push_str(" disabled");
    }
    out.push('>');
    out.push_str(&svg(mark));
    out.push_str("</button>");
}

/// Writes a button of the footer and the phone bar: Run, Next, or Next
/// locked (`hint` says why, and the button has no action). `lead` and
/// `trail` are the `<svg>` before and after the text, or nothing.
fn button(
    out: &mut String,
    class: &str,
    act: &str,
    lead: &str,
    text: &str,
    trail: &str,
    hint: Option<&str>,
) {
    out.push_str("<button type=\"button\" class=\"");
    out.push_str(class);
    out.push('"');
    // Book ch. 6 (`if let`): a locked button has a hint and no action.
    if let Some(hint) = hint {
        out.push_str(" aria-disabled=\"true\" title=\"");
        html::text(out, hint);
        out.push_str("\" aria-label=\"");
        html::text(out, text);
        out.push_str(" · ");
        html::text(out, hint);
        out.push('"');
    } else {
        out.push_str(" data-act=\"");
        out.push_str(act);
        out.push('"');
    }
    out.push('>');
    out.push_str(lead);
    html::text(out, text);
    out.push_str(trail);
    out.push_str("</button>");
}

/// A file to read: its notice (spec 7.1) and lines.
fn read_file(out: &mut String, l: Lang, file: &FileData, marks: Marks) {
    match Some(file).filter(|f| !f.lines.is_empty()) {
        Some(file) => {
            if let Some((shown, missing)) = file.notice {
                let text = t_args(
                    l,
                    "variant-notice",
                    &[
                        ("shown", Arg::Text(&track_name(l, shown))),
                        ("track", Arg::Text(&track_name(l, missing))),
                    ],
                );
                out.push_str("<div class=\"vnote\">");
                icon(out, INFO_ICON);
                html::span(out, "", &text);
                out.push_str("</div>");
            }
            out.push_str("<div class=\"edi\">");
            out.push_str(&lines_html(&file.lines, &file.notes, marks));
            out.push_str("</div>");
        }
        None => placeholder(out, l),
    }
}

/// The notices on top of the editor: the chapter started over after a
/// reconnect (on step 1), the connection lost (`quiz.sh` has it in its
/// card), and the server's last refusal.
pub(crate) fn notices(
    out: &mut String,
    l: Lang,
    play: Option<&ChapterPlay>,
    viewing: usize,
    quiz: bool,
) {
    let Some(play) = play else {
        return;
    };
    if play.restarted() && viewing == 0 {
        out.push_str("<div class=\"vnote\" role=\"status\">");
        icon(out, INFO_ICON);
        html::span(out, "", &t(l, "connection-restart"));
        out.push_str("</div>");
    }
    if play.is_lost() && !quiz {
        judge::lost_banner(out, l);
    }
    // "Assessment unavailable" is the judged files' own notice.
    if let Some(reason) = play
        .refusal()
        .filter(|r| *r != lambdaria_shared::study::StudyRefusal::AssessmentUnavailable)
    {
        judge::banner(
            out,
            "err refused",
            judge::WARN_ICON,
            "",
            &guest_text(l, refusal_key(reason)),
        );
    }
}

/// The trap or incident of `file`, once the server showed it.
fn shown_slot<'a>(file: &FileData, play: &'a ChapterPlay) -> Option<&'a SlotPlay> {
    // Book ch. 10 (lifetimes): `'a` says the result borrows from `play`, not
    // from `file`, so the caller may let go of the file.
    play.slot(file.slot.as_ref()?)
        .filter(|slot| slot.view.is_some() && !file.lines.is_empty())
}

/// A trap or an incident: as the server showed it, or a placeholder until
/// it comes (or when the content has no quiz).
fn judged_file(
    out: &mut String,
    l: Lang,
    file: &FileData,
    play: Option<&ChapterPlay>,
    marks: Marks,
    current: bool,
) {
    // No chapter going on (the `?ide=fixture` preview) or no quiz: the
    // notice. Not shown yet: a moment of waiting.
    let Some(play) = play.filter(|p| !p.unavailable()) else {
        return placeholder(out, l);
    };
    let Some(slot) = shown_slot(file, play) else {
        return waiting(out, l);
    };
    let can_pick = current && !play.is_lost() && !slot.waiting() && !slot.solved();
    match file.role {
        FileRoleView::Trap => judge::trap_html(out, file, slot, can_pick),
        _ => {
            out.push_str("<div class=\"edi\">");
            out.push_str(&lines_html(&file.lines, &file.notes, marks));
            out.push_str("</div>");
            judge::incident_html(out, l, slot, can_pick);
        }
    }
}

/// While the server's view is on its way.
fn waiting(out: &mut String, l: Lang) {
    html::span(out, "wait", &t(l, "lessons-loading"));
}

/// The placeholder of a trap, an incident and `quiz.sh` when the content
/// has no quiz (`AssessmentUnavailable`): the reference's notice, centred
/// in the editor.
fn placeholder(out: &mut String, l: Lang) {
    out.push_str("<div class=\"unav banner info\" role=\"status\">");
    icon(out, INFO_ICON);
    out.push_str("<span><b>");
    html::text(out, &t(l, "assessment-unavailable"));
    out.push_str("</b><p>");
    html::text(out, &t(l, "assessment-unavailable-hint"));
    out.push_str("</p></span></div>");
}

/// Where the tab bar scrolls to: its left edge at a tab's start, with the
/// selected tab whole (`tabs` holds each tab's left edge and width).
pub fn tab_scroll(tabs: &[(i32, i32)], selected: usize, visible: i32) -> i32 {
    let Some(&(left, width)) = tabs.get(selected) else {
        return 0;
    };
    let need = left + width - visible;
    if need <= 0 {
        return 0;
    }
    // The first tab that starts at or after `need`, so the selected one
    // still ends inside the bar.
    let start = tabs
        .iter()
        .map(|&(left, _)| left)
        .find(|&l| l >= need)
        .unwrap_or(left);
    start.min(left)
}

/// How much room the tab bar needs after its last tab (which ends at `end`)
/// so it can scroll to `start`; without it the browser stops short.
pub fn tab_room(start: i32, visible: i32, end: i32) -> i32 {
    // The bar is never narrower than what it shows.
    (start + visible - end.max(visible)).max(0)
}

/// Which edges of the bar hide tabs, as `(left, right)`, when it is
/// scrolled to `scroll` and its last tab ends at `end`.
pub fn tab_fades(scroll: i32, visible: i32, end: i32) -> (bool, bool) {
    (scroll > 1, end > scroll + visible + 1)
}

/// Each tab's left edge and width, and which one is selected.
fn measure_tabs(bar: &web_sys::HtmlDivElement) -> (Vec<(i32, i32)>, usize) {
    use wasm_bindgen::JsCast;
    let mut tabs = Vec::new();
    let mut selected = 0;
    let mut next = bar.first_element_child();
    while let Some(el) = next {
        next = el.next_element_sibling();
        if el.get_attribute("aria-selected").as_deref() == Some("true") {
            selected = tabs.len();
        }
        if let Ok(tab) = el.dyn_into::<web_sys::HtmlElement>() {
            tabs.push((tab.offset_left(), tab.offset_width()));
        }
    }
    (tabs, selected)
}

/// Where the last tab ends (0 with no tabs).
fn tabs_end(tabs: &[(i32, i32)]) -> i32 {
    tabs.last().map_or(0, |&(left, width)| left + width)
}

fn scroll_tabs(bar: &web_sys::HtmlDivElement) {
    let (tabs, selected) = measure_tabs(bar);
    let visible = bar.client_width();
    let start = tab_scroll(&tabs, selected, visible);
    // The room is the bar's own padding, so redrawing the tabs keeps it.
    let room = tab_room(start, visible, tabs_end(&tabs));
    let _ = bar.set_attribute("style", &format!("padding-right:{room}px"));
    bar.set_scroll_left(start);
    fade_tabs(bar);
}

/// Shows the fade on each edge of the bar that hides tabs (reference
/// choice 20): classes `fade-l` and `fade-r` on the bar's wrapper.
fn fade_tabs(bar: &web_sys::HtmlDivElement) {
    let (tabs, _) = measure_tabs(bar);
    let (left, right) = tab_fades(bar.scroll_left(), bar.client_width(), tabs_end(&tabs));
    if let Some(wrap) = bar.parent_element() {
        let mut class = String::from("ftw");
        if left {
            class.push_str(" fade-l");
        }
        if right {
            class.push_str(" fade-r");
        }
        let _ = wrap.set_attribute("class", &class);
    }
}

#[cfg(test)]
mod tests {
    use lambdaria_shared::lesson::{CodeVariant, FileView};

    use super::*;

    fn file(role: FileRoleView, code: &str, notes: &[(u16, &str)]) -> FileView {
        let variants = match role {
            FileRoleView::Trap | FileRoleView::Incident => Vec::new(),
            _ => vec![CodeVariant {
                track: None,
                lang: "java".to_string(),
                code: code.to_string(),
                output: Some("rtt = 60 ms".to_string()),
                notes: notes.iter().map(|&(l, n)| (l, n.to_string())).collect(),
                name: None,
                command: None,
            }],
        };
        FileView {
            name: format!("{role:?}"),
            role,
            lang: "java".to_string(),
            command: Some("java Rtt.java".to_string()),
            variants,
            panels: Vec::new(),
            slot: None,
        }
    }

    fn chapter() -> ChapterView {
        ChapterView {
            index: 1,
            title: "RTT".to_string(),
            summary: Vec::new(),
            extra: false,
            files: vec![
                file(FileRoleView::Idea, "a\nb", &[(2, "two"), (1, "one")]),
                file(FileRoleView::Example, "x", &[]),
                FileView {
                    slot: Some(SlotId::new("c1-trap-1").unwrap()),
                    ..file(FileRoleView::Trap, "", &[])
                },
            ],
            track: None,
            variants: Vec::new(),
        }
    }

    #[test]
    fn a_panel_of_another_track_is_not_shown() {
        use lambdaria_shared::lesson::PanelKindView;

        let panel = |track| PanelView {
            title: None,
            caption: None,
            track,
            content: PanelKindView::List { items: Vec::new() },
        };
        let mut chapter = chapter();
        chapter.files[0].panels = vec![
            panel(None),
            panel(Some(Track::Java)),
            panel(Some(Track::Go)),
        ];
        let tracks = |mine| -> Vec<Option<Track>> {
            prepare(&chapter, mine)[0]
                .panels
                .iter()
                .map(|panel| panel.track)
                .collect()
        };
        assert_eq!(tracks(Some(Track::Java)), [None, Some(Track::Java)]);
        assert_eq!(tracks(Some(Track::Go)), [None, Some(Track::Go)]);
        assert_eq!(tracks(Some(Track::Python)), [None]);
        // A guest has no track and reads everything, as before.
        assert_eq!(tracks(None), [None, Some(Track::Java), Some(Track::Go)]);
    }

    #[test]
    fn next_waits_for_each_step() {
        use lambdaria_shared::content::MasterId;
        use lambdaria_shared::protocol::ServerMsg;
        use lambdaria_shared::study::SlotView;

        let files = prepare(&chapter(), None);
        let mut s = IdeState::new(&files, false);
        let master = MasterId::new("rtt").unwrap();
        let (mut play, _) = ChapterPlay::start(master.clone(), 1);
        let trap = SlotId::new("c1-trap-1").unwrap();
        play.on_server(&ServerMsg::ChapterStarted {
            master,
            chapter: 1,
            slots: vec![trap.clone()],
            questions: 1,
        });
        assert_eq!(s.steps(), 4, "three files and quiz.sh");
        assert_eq!(file_state(0, s.current), FileState::Current);
        assert_eq!(file_state(1, s.current), FileState::Locked);

        // The idea: locked while it types; a tap ends the typing.
        assert!(s.typing.is_some());
        assert!(!s.next(&files, Some(&play)));
        assert!(s.skip());
        assert!(s.is_done(&files, Some(&play)));
        assert!(s.next(&files, Some(&play)));
        assert_eq!((s.current, s.viewing), (1, 1));
        assert_eq!(file_state(0, s.current), FileState::Done);

        // The example: locked until "Run" has typed its output.
        s.skip();
        assert!(!s.is_done(&files, Some(&play)));
        assert!(s.start_run(&files));
        assert!(!s.is_done(&files, Some(&play)));
        while s.tick_run() {}
        assert!(s.is_done(&files, Some(&play)));
        assert!(s.next(&files, Some(&play)));

        // The trap holds the player until the server says the line is
        // right; a pick on its way is not enough.
        assert!(!s.is_done(&files, Some(&play)));
        assert!(!s.next(&files, None));
        play.open_slot(&trap);
        play.on_server(&ServerMsg::SlotOpened {
            slot: trap.clone(),
            view: SlotView::Trap {
                code: "a\nb".to_string(),
                lang: "java".to_string(),
                nature: None,
                panels: Vec::new(),
                name: None,
            },
        });
        play.pick_line(&trap, 2);
        assert!(!s.next(&files, Some(&play)));
        play.on_server(&ServerMsg::SlotResult {
            slot: trap.clone(),
            right: true,
            text: None,
            line: Some(2),
        });
        let fr = s.frame(&files, Some(&play));
        assert!(fr.done && fr.has_term && !fr.runnable);
        assert!(s.next(&files, Some(&play)));

        // quiz.sh: locked until its question is right; it says "Finish
        // chapter" after the last one, and moves through the server.
        assert_eq!(s.current, 3);
        assert!(s.on_quiz());
        assert!(!s.is_done(&files, Some(&play)));
        assert!(!s.next(&files, Some(&play)));
        assert_eq!(s.frame(&files, Some(&play)).label, NextLabel::Next);

        // An earlier file can be shown again; a later one cannot.
        s.show(0);
        assert_eq!(s.viewing, 0);
        s.show(4);
        assert_eq!(s.viewing, 0);
    }

    #[test]
    fn notes_first_by_default_then_picked() {
        let files = prepare(&chapter(), None);
        let mut s = IdeState::new(&files, true);
        // Reduced motion: no typing, the first note shows.
        assert!(s.typing.is_none());
        assert_eq!(s.note_line(&files), Some(1));
        // A line without a note changes nothing; one with a note picks it.
        assert!(!s.pick_note(&files, 5));
        assert!(s.pick_note(&files, 2));
        assert_eq!(s.note_line(&files), Some(2));
        s.step_note(&files, -1);
        assert_eq!(s.note_line(&files), Some(1));
        s.step_note(&files, -1);
        assert_eq!(s.note_line(&files), Some(1), "no note before the first");
        s.step_note(&files, 1);
        assert_eq!(s.note_line(&files), Some(2));
    }

    #[test]
    fn drawers_one_at_a_time() {
        let files = prepare(&chapter(), None);
        let mut s = IdeState::new(&files, true);
        s.toggle(Drawer::Files);
        assert_eq!(s.open, Some(Drawer::Files));
        s.toggle(Drawer::Notes);
        assert_eq!(s.open, Some(Drawer::Notes));
        s.toggle(Drawer::Notes);
        assert_eq!(s.open, None);
    }

    #[test]
    fn tab_bar_scrolls_to_a_tab_start() {
        // Four tabs of 100 px in a 250 px bar.
        let tabs = [(0, 100), (100, 100), (200, 100), (300, 100)];
        assert_eq!(tab_scroll(&tabs, 1, 250), 0, "already whole");
        assert_eq!(tab_scroll(&tabs, 2, 250), 100);
        assert_eq!(tab_scroll(&tabs, 3, 250), 200);
        assert_eq!(tab_scroll(&[], 0, 250), 0);
    }

    #[test]
    fn tab_bar_gets_room_to_reach_the_last_start() {
        // Four tabs end at 400 px; a 250 px bar can scroll to 150 at most,
        // so starting at 200 needs 50 px more at the end.
        assert_eq!(tab_room(200, 250, 400), 50);
        assert_eq!(tab_room(100, 250, 400), 0, "fits without room");
        assert_eq!(tab_room(0, 250, 120), 0, "no scroll at all");
    }

    #[test]
    fn tab_bar_fades_the_edges_that_hide_tabs() {
        // (left, right) for a 250 px bar whose tabs end at 400 px.
        assert_eq!(tab_fades(0, 250, 400), (false, true));
        assert_eq!(tab_fades(100, 250, 400), (true, true));
        assert_eq!(tab_fades(200, 250, 400), (true, false));
        assert_eq!(tab_fades(0, 250, 200), (false, false));
    }
}
