//! The Bench tab (M4.5 Task 17): a track's short exercises, the
//! download prompt, and the state they share with the exercise's screen
//! (`ui/ide/workshop.rs`). The rules are in `crate::workshop::panel`.
//!
//! The tab and the download prompt have the look of the approved interface
//! (M4.6 Task 19): the parts of `ui/parts.rs` and `styles/build.css`.

use std::pin::Pin;

use lambdaria_shared::content::Track;
use lambdaria_shared::workshop::ExerciseView;
use leptos::html::Div;
use leptos::prelude::*;
use leptos::reactive::spawn_local_scoped_with_cancellation;
use leptos::task::spawn_local;
use wasm_bindgen::JsCast;
use web_sys::HtmlElement;

use crate::api;
use crate::content::{ContentError, fetch_workshop};
use crate::i18n::project::{t, t_args};
use crate::i18n::{Arg, Lang};
use crate::net::SERVER_URL;
use crate::storage::{self, Browser};
use crate::ui::build::{find, note};
use crate::ui::focus::{focus_is_lost, keep_focus};
use crate::ui::icon::{Glyph, Icon};
use crate::ui::ide::question::second_click;
use crate::ui::ide::wide;
use crate::ui::parts::{
    Button, ButtonKind, Chip, EmptyState, Mark, Panel, ProgressBar, TitleBar, Tone,
};
use crate::workshop::panel::{
    Ended, Kept, Opening, RUNTIME_BYTES, RunState, Shelf, megabytes, opening, statement,
};
use crate::workshop::{is_ready, prepare, run_python};

/// The exercise on screen: which one of its track's list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Opened {
    pub track: Track,
    /// Its place in the list, from 0.
    pub index: usize,
    pub exercise: ExerciseView,
}

/// The download card's phases.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Phase {
    Ask,
    /// This many bytes have arrived.
    Loading(u64),
    Failed,
}

/// The download card, and the exercise that opens after it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Card {
    pub phase: Phase,
    pub then: Opened,
}

/// What the workshop keeps while the page is open. Every field is a handle
/// to a value the app owns, so the struct is `Copy`.
#[derive(Clone, Copy)]
pub struct Workshop {
    /// The lists fetched. There are only a few, so a `Vec` that is searched
    /// does, and a map would add a few KB of code to the `.wasm`.
    shelves: RwSignal<Vec<(Track, Lang, Shelf)>>,
    pub(super) card: RwSignal<Option<Card>>,
    pub(super) opened: RwSignal<Option<Opened>>,
    pub(super) run: RwSignal<RunState>,
    pub(super) kept: RwSignal<Kept>,
    /// The key of the line under a run once the exercise is marked.
    pub(super) note: RwSignal<Option<&'static str>>,
    /// The code typed so far, by exercise id: closing an exercise and
    /// opening it again does not lose it.
    drafts: StoredValue<Vec<(String, String)>>,
    /// The download or run going on. Cleaning it up cancels it.
    task: StoredValue<Option<Owner>>,
    /// The app's owner, which every task belongs to.
    app: StoredValue<Owner>,
}

impl Workshop {
    pub fn new() -> Workshop {
        let kept = Browser::open()
            .and_then(|store| Kept::load(&store))
            .unwrap_or_else(|e| {
                storage::warn("workshop marks not read", e);
                Kept::default()
            });
        Workshop::with(kept)
    }

    /// The workshop with these marks, and nothing fetched or typed yet.
    pub(crate) fn with(kept: Kept) -> Workshop {
        Workshop {
            shelves: RwSignal::default(),
            card: RwSignal::new(None),
            opened: RwSignal::new(None),
            run: RwSignal::default(),
            kept: RwSignal::new(kept),
            note: RwSignal::new(None),
            drafts: StoredValue::default(),
            task: StoredValue::new(None),
            app: StoredValue::new(Owner::current().unwrap_or_default()),
        }
    }

    /// The workshop of another account in this browser: only the marks, which
    /// are the browser's, go on.
    pub fn for_another(self) -> Workshop {
        Workshop::with(self.kept.get_untracked())
    }

    /// The tracks with exercises (in any language: every exercise is
    /// written in both), or whose list failed to load. `told` are the ones
    /// the page knows of: each counts until its own list is here.
    pub fn tracks_beside(self, told: &[Track]) -> Vec<Track> {
        let mut tracks: Vec<Track> = self.shelves.with(|shelves| {
            let arrived = |track: Track| {
                let mut lists = shelves.iter().filter(|list| list.0 == track);
                lists.any(|list| matches!(list.2, Shelf::Ready(_)))
            };
            let ours = shelves.iter().filter(|list| list.2.has_place());
            // Book ch. 13 (iterators): `chain` goes through one, then the
            // other.
            ours.map(|list| list.0)
                .chain(told.iter().copied().filter(|track| !arrived(*track)))
                .collect()
        });
        // A list may be here in both languages.
        tracks.sort_unstable();
        tracks.dedup();
        tracks
    }

    /// The list of `track`; `Loading` before anyone asked for it.
    pub(super) fn shelf(self, track: Track, lang: Lang) -> Shelf {
        self.shelves
            .with(|s| s.iter().find(|s| s.0 == track && s.1 == lang).cloned())
            .map_or(Shelf::Loading, |(_, _, shelf)| shelf)
    }

    /// Fetches the list of `track`, unless it is here or on its way. A
    /// failed one waits for the player's "Try again".
    pub fn fetch(self, track: Track, lang: Lang) {
        let known = self
            .shelves
            .with_untracked(|s| s.iter().any(|s| s.0 == track && s.1 == lang));
        if known {
            return;
        }
        self.load(track, lang, Shelf::Loading);
    }

    fn fetch_again(self, track: Track, lang: Lang) {
        self.load(track, lang, Shelf::Retrying);
    }

    /// Fetches the list of `track`; `meanwhile` stands for it until then.
    fn load(self, track: Track, lang: Lang, meanwhile: Shelf) {
        self.set_shelf(track, lang, meanwhile);
        spawn_local(async move {
            let base = api::api_base(SERVER_URL);
            let shelf = match fetch_workshop(&base, track, lang).await {
                Ok(list) => Shelf::Ready(list),
                Err(why) => Shelf::Failed(why),
            };
            self.set_shelf(track, lang, shelf);
        });
    }

    pub fn set_shelf(self, track: Track, lang: Lang, shelf: Shelf) {
        self.shelves.update(|s| {
            s.retain(|s| s.0 != track || s.1 != lang);
            s.push((track, lang, shelf));
        });
    }

    /// Opens an exercise, with the download first when it is needed.
    fn open(self, then: Opened) {
        let accepted = self.kept.with_untracked(Kept::accepted);
        match opening(is_ready(), accepted) {
            Opening::Exercise => self.show(then),
            Opening::Download => self.download(then),
            Opening::Ask => self.card.set(Some(Card {
                phase: Phase::Ask,
                then,
            })),
        }
    }

    /// Shows an exercise; one that was running stops.
    pub(super) fn show(self, exercise: Opened) {
        self.cancel();
        self.run.set(RunState::Idle);
        self.note.set(None);
        self.card.set(None);
        self.opened.set(Some(exercise));
    }

    /// The player agreed to the download.
    fn accept(self, then: Opened) {
        self.kept.update(Kept::accept);
        let saved = Browser::open().and_then(|mut store| Kept::save_accepted(&mut store));
        if let Err(e) = saved {
            storage::warn("workshop download choice not kept", e);
        }
        self.download(then);
    }

    fn download(self, then: Opened) {
        let card = move |phase| {
            let then = then.clone();
            self.card.set(Some(Card { phase, then }));
        };
        card(Phase::Loading(0));
        self.start(Box::pin(async move {
            match prepare(|bytes| card(Phase::Loading(bytes))).await {
                Ok(()) => {
                    if let Some(card) = self.card.get_untracked() {
                        self.run.set(RunState::Idle);
                        self.note.set(None);
                        self.card.set(None);
                        self.opened.set(Some(card.then));
                    }
                }
                Err(why) => {
                    log_load_failure(&why.0);
                    card(Phase::Failed);
                }
            }
        }));
    }

    /// Runs `code` with the open exercise's tests. A second tap while one
    /// runs does nothing.
    pub(super) fn run(self, code: String) {
        if self.run.with_untracked(|run| *run == RunState::Running) {
            return;
        }
        let Some(tests) = self
            .opened
            .with_untracked(|o| o.as_ref().map(|o| o.exercise.tests.clone()))
        else {
            return;
        };
        self.run.set(RunState::Running);
        self.note.set(None);
        self.start(Box::pin(async move {
            let ended = match run_python(&code, &tests).await {
                Ok(outcome) => Ended::Outcome(outcome),
                Err(why) => {
                    log_load_failure(&why.0);
                    Ended::LoadFailed
                }
            };
            self.run.set(RunState::Ended { code, ended });
        }));
    }

    /// Starts the one download or run, cancelling what went on before.
    fn start(self, task: Pin<Box<dyn Future<Output = ()>>>) {
        self.cancel();
        // Book ch. 15 (Drop): cancelling drops the task's future halfway,
        // and with it the `Running` it holds, which stops the worker.
        // The owner is a child of the app's, not of the button that was
        // tapped: that button goes away when the card changes, and would
        // take the download with it.
        let owner = self.app.with_value(Owner::child);
        owner.with(|| spawn_local_scoped_with_cancellation(task));
        self.task.set_value(Some(owner));
    }

    fn cancel(self) {
        if let Some(owner) = self.task.try_update_value(Option::take).flatten() {
            owner.cleanup();
        }
    }

    /// Marks the open exercise as done, if `code` is what passed.
    pub(super) fn mark_done(self, code: &str) {
        if !self.run.with_untracked(|run| run.passed(code)) {
            return;
        }
        let Some(opened) = self.opened.get_untracked() else {
            return;
        };
        let id = &opened.exercise.id;
        let kept = self
            .kept
            .try_update(|kept| match Browser::open() {
                Ok(mut store) => kept.mark_done(id, &mut store),
                Err(e) => {
                    // Still marked while the page is open.
                    kept.mark_on_page(id);
                    Err(e)
                }
            })
            .unwrap_or(Ok(()));
        self.note.set(Some(match kept {
            Ok(()) => "workshop-marked-toast",
            Err(e) => {
                storage::warn("workshop mark not kept", e);
                "workshop-mark-not-kept"
            }
        }));
    }

    /// The code to show for `exercise`: what the player typed, or its
    /// start.
    pub(super) fn draft(self, exercise: &ExerciseView) -> String {
        self.drafts.with_value(|drafts| {
            let typed = drafts.iter().find(|(id, _)| *id == exercise.id);
            typed.map_or(&exercise.start, |(_, code)| code).clone()
        })
    }

    #[cfg(test)]
    pub(crate) fn has_draft(self, id: &str) -> bool {
        self.drafts
            .with_value(|drafts| drafts.iter().any(|(other, _)| other == id))
    }

    pub(crate) fn keep_draft(self, id: &str, code: String) {
        self.drafts.update_value(|drafts| {
            drafts.retain(|(other, _)| other != id);
            drafts.push((id.to_string(), code));
        });
    }

    /// Goes back one step: from the exercise or the download card to the
    /// list, stopping what ran. `false` when neither was open.
    pub fn step_back(self) -> bool {
        let open = self.card.with_untracked(Option::is_some)
            || self.opened.with_untracked(Option::is_some);
        if open {
            self.cancel();
            self.card.set(None);
            self.opened.set(None);
            self.run.set(RunState::Idle);
        }
        open
    }

    /// `step_back` for the player: the focus goes back to the "Open" they
    /// came from, once the list is there again.
    pub fn go_back(self) -> bool {
        self.back_to(|index| request_animation_frame(move || focus_row(index)))
    }

    /// `step_back`, and `focus` gets the place in the list of the exercise
    /// that was open or asked for.
    // Book ch. 13 (closures): the browser's part comes in as `focus`, so a
    // test can pass its own.
    fn back_to(self, focus: impl FnOnce(usize)) -> bool {
        let opened = self.opened.get_untracked();
        let from = opened.or_else(|| self.card.get_untracked().map(|card| card.then));
        let Some(from) = from else {
            return false;
        };
        focus(from.index);
        self.step_back()
    }

    /// Puts the workshop in a made-up state (`?build=workshop-...`).
    #[cfg(debug_assertions)]
    pub fn demo(self, demo: crate::debug::WorkshopDemo) {
        self.set_shelf(demo.track, demo.lang, demo.shelf);
        if demo.done {
            let id = demo.opened.as_ref().map(|o| o.exercise.id.clone());
            self.kept
                .update(|kept| kept.mark_on_page(&id.unwrap_or_default()));
            self.note.set(Some("workshop-marked-toast"));
        }
        if let Some((opened, code)) = demo.opened.clone().zip(demo.code) {
            self.keep_draft(&opened.exercise.id, code);
        }
        self.card.set(demo.card);
        self.opened.set(demo.opened);
        self.run.set(demo.run);
    }
}

/// Puts the focus on the "Open" of row `index` of the list, once it is there.
fn focus_row(index: usize) {
    if !row_takes_focus(focus_is_lost(), find(".bm-win:focus").is_some()) {
        return;
    }
    let button = find(&row_button(index)).and_then(|row| row.dyn_into::<HtmlElement>().ok());
    if let Some(button) = button {
        let _ = button.focus();
    }
}

/// Whether the row may take the focus. The window takes it as it is drawn;
/// anything else the player went on to keeps it.
fn row_takes_focus(lost: bool, on_window: bool) -> bool {
    lost || on_window
}

/// The selector of the button of row `index` (`exercise_row`).
fn row_button(index: usize) -> String {
    format!(".bm-exs > [data-n=\"{index}\"] button")
}

/// Why the runtime did not load, in the browser's console: a file and a
/// status, never anything about the player.
fn log_load_failure(why: &str) {
    web_sys::console::warn_1(&format!("workshop runtime did not load: {why}").into());
}

/// The Bench tab for `track`.
pub(super) fn workshop_view(ws: Workshop, lang: Lang, track: Track) -> AnyView {
    let list = match ws.shelf(track, lang) {
        Shelf::Loading | Shelf::Retrying => {
            return view! {
                <EmptyState mark=Mark::Loading>
                    <p class="bm-text" role="status">{t(lang, "lessons-loading")}</p>
                </EmptyState>
            }
            .into_any();
        }
        Shelf::Failed(why) => return failed_view(ws, lang, track, why),
        Shelf::Ready(list) if list.is_empty() => {
            return view! {
                <EmptyState mark=Mark::Icon(Icon::Hammer)>
                    <p class="bm-text">{t(lang, "workshop-empty")}</p>
                </EmptyState>
            }
            .into_any();
        }
        Shelf::Ready(list) => list,
    };
    let name = t(lang, &format!("track-{}", track.id()));
    let done = ws.kept.with(|kept| kept.count_done(&list));
    let count = [
        ("done", Arg::Num(done as i64)),
        ("n", Arg::Num(list.len() as i64)),
    ];
    // The first one not done yet is the one to open next.
    let next = ws
        .kept
        .with(|kept| list.iter().position(|e| !kept.is_done(&e.id)));
    let rows = list
        .into_iter()
        .enumerate()
        .map(|(index, exercise)| {
            let opened = Opened {
                track,
                index,
                exercise,
            };
            exercise_row(ws, lang, opened, next == Some(index))
        })
        .collect_view();
    view! {
        <p class="bm-small">{t_args(lang, "workshop-intro", &[("track", Arg::Text(&name))])}</p>
        <div class="bm-row bm-stages-h">
            <h3>{t(lang, "workshop-exercises")}</h3>
            <span class="bm-small">{t_args(lang, "workshop-count", &count)}</span>
        </div>
        <ol class="bm-stages bm-exs">{rows}</ol>
        {note("bm-note", Icon::Info, t(lang, "workshop-local-note"))}
    }
    .into_any()
}

/// "Exercise 01": the number has two digits, so a list lines up.
pub(super) fn exercise_number(lang: Lang, index: usize) -> String {
    let n = format!("{:02}", index + 1);
    t_args(lang, "workshop-exercise-n", &[("n", Arg::Text(&n))])
}

/// One exercise: its number and title, whether it is done, and "Open",
/// which is the main button of the `next` one to do.
fn exercise_row(ws: Workshop, lang: Lang, opened: Opened, next: bool) -> impl IntoView {
    let title = statement(&opened.exercise.statement).0.to_string();
    let index = opened.index;
    let number = exercise_number(lang, index);
    let done = ws.kept.with(|kept| kept.is_done(&opened.exercise.id));
    let open = t(lang, "workshop-open");
    let name = format!("{open}: {title}");
    let kind = if next {
        ButtonKind::Main
    } else {
        ButtonKind::Secondary
    };
    view! {
        <li data-n=index.to_string()>
            <Glyph icon=Icon::Doc />
            <div class="bm-stage">
                <span class="bm-small">{number}</span>
                <b>{title}</b>
            </div>
            {done.then(|| view! {
                <Chip tone=Tone::Good><Glyph icon=Icon::Check />{t(lang, "workshop-done")}</Chip>
            })}
            <Button label=open name=name kind=kind
                on_press=Callback::new(move |()| ws.open(opened.clone())) />
        </li>
    }
}

/// The list did not come.
fn failed_view(ws: Workshop, lang: Lang, track: Track, why: ContentError) -> AnyView {
    let key = match why {
        ContentError::Network => "profile-error-network",
        _ => "study-server-error",
    };
    view! {
        <EmptyState mark=Mark::Icon(Icon::Warn)>
            <p class="bm-text" role="alert">{t(lang, key)}</p>
            <Button label=t(lang, "workshop-retry") kind=ButtonKind::Main icon=Icon::Again
                on_press=Callback::new(move |()| ws.fetch_again(track, lang)) />
        </EmptyState>
    }
    .into_any()
}

/// The download card over the panel: the question, the progress or the
/// failure. The window is drawn once and only its words follow the phase,
/// so the button keeps the focus while the download goes on.
pub(super) fn card_view(ws: Workshop, lang: Lang) -> AnyView {
    let ask = NodeRef::<Div>::new();
    keep_focus(ask, || ());
    let name = ws.card.with_untracked(|card| {
        card.as_ref()
            .map(|card| t(lang, &format!("track-{}", card.then.track.id())))
            .unwrap_or_default()
    });
    // `None` for the moment in which the card goes away.
    let phase = Memo::new(move |_| ws.card.with(|card| card.as_ref().map(|card| card.phase)));
    let loading = Memo::new(move |_| matches!(phase.get(), Some(Phase::Loading(_))));
    let failed = Memo::new(move |_| phase.get() == Some(Phase::Failed));
    let got = Memo::new(move |_| match phase.get() {
        Some(Phase::Loading(bytes)) => bytes,
        _ => 0,
    });
    let title = Signal::derive(move || {
        let track = ("track", Arg::Text(&name));
        if failed.get() {
            t(lang, "workshop-download-failed-title")
        } else if loading.get() {
            t_args(lang, "workshop-downloading", &[track])
        } else {
            let size = megabytes(RUNTIME_BYTES, lang);
            let size = ("size", Arg::Text(&size));
            t_args(lang, "workshop-download-title", &[track, size])
        }
    });
    let progress = move || {
        let (got, size) = (megabytes(got.get(), lang), megabytes(RUNTIME_BYTES, lang));
        let parts = [("got", Arg::Text(&got)), ("size", Arg::Text(&size))];
        t_args(lang, "workshop-progress", &parts)
    };
    let close = Callback::new(move |()| {
        ws.go_back();
    });
    let go = Callback::new(move |()| {
        let card = ws.card.get_untracked();
        if let Some(card) = card {
            ws.accept(card.then);
        }
    });
    let cancel = move || {
        let key = if loading.get() {
            "build-cancel"
        } else {
            "workshop-not-now"
        };
        t(lang, key)
    };
    let go_label = move || {
        let key = if failed.get() {
            "workshop-retry"
        } else {
            "workshop-download"
        };
        t(lang, key)
    };
    view! {
        // The second click of a double click on "Open" lands on the veil or, on
        // a phone, on a button of the card the first one opened: it must not
        // close it. `capture`: the card hears the click before its buttons.
        <div class="bm-veil"
            on:click=move |ev| on_veil(second_click(&ev), || close.run(()))></div>
        <div class="bm-ask" role="dialog" aria-modal="true" aria-labelledby="bm-dl-t"
            tabindex="-1" node_ref=ask
            on:click:capture=move |ev| on_card(second_click(&ev), || ev.stop_propagation())>
            <Panel>
                <TitleBar title=title icon=Icon::Download id="bm-dl-t"
                    close_label=t(lang, "dialog-close") on_close=close />
                <div class="bm-ask-b">
                    <div role="alert">
                        {move || failed.get().then(|| {
                            note("bm-note bm-bad", Icon::Warn, t(lang, "workshop-download-failed-body"))
                        })}
                    </div>
                    {move || (!failed.get()).then(|| view! {
                        <p class="bm-text">{t(lang, "workshop-download-body")}</p>
                    })}
                    {move || loading.get().then(|| view! {
                        <div class="bm-got">
                            <ProgressBar label=title value=Signal::derive(move || bar(got.get()))
                                max=bar(RUNTIME_BYTES) words=Signal::derive(progress) />
                            <p class="bm-small">{progress}</p>
                        </div>
                    })}
                    {move || (!loading.get() && !wide()).then(|| {
                        note("bm-note bm-warn", Icon::Info, t(lang, "workshop-download-mobile"))
                    })}
                </div>
                <div class="bm-acts">
                    <Button label=Signal::derive(cancel) on_press=close />
                    <Button label=Signal::derive(go_label) kind=ButtonKind::Main
                        icon=Icon::Download busy=loading on_press=go />
                </div>
            </Panel>
        </div>
    }
    .into_any()
}

/// A click on the veil closes the card, unless it is the `second` of a double
/// click.
fn on_veil(second: bool, close: impl FnOnce()) {
    if !second {
        close();
    }
}

/// A click on the card goes on to its buttons, unless it is the `second` of a
/// double click: `stop` keeps it from them.
fn on_card(second: bool, stop: impl FnOnce()) {
    if second {
        stop();
    }
}

/// A number of bytes for the progress bar, which counts in `u32`.
fn bar(bytes: u64) -> u32 {
    // Book ch. 9 (Result): the runtime fits many times over; a number that
    // did not would only fill the bar.
    u32::try_from(bytes).unwrap_or(u32::MAX)
}

#[cfg(test)]
mod tests {
    use lambdaria_shared::content::IslandRef;
    use lambdaria_shared::workshop::{ExerciseView, Runtime};

    use super::*;
    use crate::css;

    fn exercise() -> ExerciseView {
        ExerciseView {
            id: "ticket-total".to_string(),
            island: IslandRef::new(Track::Python, "python-basics").unwrap(),
            runtime: Runtime::Python,
            statement: "# Ticket total\n\nAdd the prices.\n".to_string(),
            start: "def total(prices):\n    raise NotImplementedError\n".to_string(),
            tests: "def test_total():\n    assert total([1, 2]) == 3\n".to_string(),
        }
    }

    /// Python is the only track with exercises today. A player of another one
    /// finds a tab that says so, and never the exercises of Python.
    #[test]
    fn the_bench_of_each_track() {
        Owner::new().with(|| {
            let ws = Workshop::with(Kept::default());
            ws.set_shelf(Track::Python, Lang::En, Shelf::Ready(vec![exercise()]));
            for track in [Track::Java, Track::Rust, Track::Go] {
                ws.set_shelf(track, Lang::En, Shelf::Ready(Vec::new()));
            }
            let html = |track| workshop_view(ws, Lang::En, track).to_html();

            let python = html(Track::Python);
            for text in ["Ticket total", "0 of 1 done"] {
                assert!(python.contains(text), "{text}: {python}");
            }
            for track in [Track::Java, Track::Rust, Track::Go] {
                let html = html(track);
                let said = "This track has no exercises at the Bench yet.";
                assert!(html.contains(said), "{track:?}: {html}");
                assert!(!html.contains("Ticket total"), "{track:?}: {html}");
            }
            assert_eq!(ws.tracks_beside(&[Track::Java]), [Track::Python]);
        });
    }

    /// A Python list of three, and the first of them is done.
    fn three() -> Workshop {
        let ws = Workshop::with(Kept::default());
        let list = ["one", "two", "three"].map(|id| ExerciseView {
            id: id.to_string(),
            ..exercise()
        });
        ws.set_shelf(Track::Python, Lang::En, Shelf::Ready(list.to_vec()));
        ws.kept.update(|kept| kept.mark_on_page("one"));
        ws
    }

    fn opened(index: usize) -> Opened {
        Opened {
            track: Track::Python,
            index,
            exercise: exercise(),
        }
    }

    /// The rows whose "Open" is the main button, by their number.
    fn main_rows(ws: Workshop) -> Vec<usize> {
        let html = workshop_view(ws, Lang::En, Track::Python).to_html();
        let rows: Vec<&str> = html.split("<li data-n=").skip(1).collect();
        assert_eq!(rows.len(), 3, "{html}");
        (0..3).filter(|&n| rows[n].contains("ui-main")).collect()
    }

    #[test]
    fn only_the_next_exercise_has_the_main_button() {
        Owner::new().with(|| {
            let ws = three();
            assert_eq!(main_rows(ws), [1]);
            // Done out of order: the next one is still the first not done.
            ws.kept.update(|kept| kept.mark_on_page("three"));
            assert_eq!(main_rows(ws), [1]);
            ws.kept.update(|kept| kept.mark_on_page("two"));
            assert!(main_rows(ws).is_empty(), "nothing left to do");
        });
    }

    #[test]
    fn going_back_gives_the_focus_to_the_row_it_came_from() {
        Owner::new().with(|| {
            let ws = three();
            let back = |ws: Workshop| {
                let mut row = None;
                let went = ws.back_to(|index| row = Some(index));
                (went, row)
            };
            assert_eq!(back(ws), (false, None), "nothing is open");

            ws.opened.set(Some(opened(2)));
            assert_eq!(back(ws), (true, Some(2)));
            assert_eq!(ws.opened.get_untracked(), None);

            ws.card.set(Some(Card {
                phase: Phase::Ask,
                then: opened(1),
            }));
            assert_eq!(back(ws), (true, Some(1)));
            assert_eq!(ws.card.get_untracked(), None);

            // The row is there under the name the focus looks for.
            assert_eq!(row_button(1), ".bm-exs > [data-n=\"1\"] button");
            let html = workshop_view(ws, Lang::En, Track::Python).to_html();
            for part in ["bm-exs", "<li data-n=\"1\"", "<button"] {
                assert!(html.contains(part), "{part}: {html}");
            }
        });
        // A player who went on to something else keeps their place.
        assert!(row_takes_focus(true, false));
        assert!(row_takes_focus(false, true));
        assert!(!row_takes_focus(false, false));
    }

    /// The second click of a double click on "Open" neither closes the card
    /// nor presses a button of it.
    #[test]
    fn a_double_click_keeps_the_download_card() {
        let veil_closes = |second| {
            let mut closed = false;
            on_veil(second, || closed = true);
            closed
        };
        assert!(veil_closes(false));
        assert!(!veil_closes(true));
        let card_stops = |second| {
            let mut stopped = false;
            on_card(second, || stopped = true);
            stopped
        };
        assert!(card_stops(true));
        assert!(!card_stops(false));
    }

    /// The lines that need a browser hand their event to the rules above.
    #[test]
    fn the_card_and_the_way_back_use_their_rules() {
        let code = css::code("src/ui/workshop.rs");
        for line in [
            "on:click=move |ev| on_veil(second_click(&ev), || close.run(()))",
            "on:click:capture=move |ev| on_card(second_click(&ev), || ev.stop_propagation())",
            "self.back_to(|index| request_animation_frame(move || focus_row(index)))",
            "if !row_takes_focus(focus_is_lost(), find(\".bm-win:focus\").is_some())",
            "find(&row_button(index))",
        ] {
            assert!(code.contains(line), "{line}");
        }
    }

    /// The page asks for the lists too, and may know of a track first.
    #[test]
    fn a_track_the_page_knows_counts_until_its_list_is_here() {
        Owner::new().with(|| {
            let ws = Workshop::with(Kept::default());
            let told = [Track::Python];
            assert_eq!(ws.tracks_beside(&told), told);
            ws.set_shelf(Track::Python, Lang::En, Shelf::Loading);
            assert_eq!(ws.tracks_beside(&told), told);
            ws.set_shelf(Track::Python, Lang::En, Shelf::Ready(vec![exercise()]));
            ws.set_shelf(Track::Python, Lang::Pt, Shelf::Ready(vec![exercise()]));
            assert_eq!(ws.tracks_beside(&told), told);
            ws.set_shelf(Track::Java, Lang::En, Shelf::Retrying);
            assert_eq!(ws.tracks_beside(&told), [Track::Java, Track::Python]);
        });
    }
}
