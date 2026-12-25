//! The master dialogue (M3 Task 15), in the look of the approved interface
//! (M4.6 Task 12): a panel over the darkened world with the master's
//! portrait, name and speech, and the lesson under them. On a phone the
//! chapter list fills the screen and the short steps stay at the bottom.
//!
//! Its steps: the `hello` lines on the first visit, then the chapter list
//! (done, current, locked, and the extra); after a chapter the server
//! records, "Chapter k of n done, next is …", or the master's `after` line
//! with the techniques gained once every required chapter is done. "Open
//! in Atlas" shows only when the lesson has a link. A lesson's further
//! reading list shows under the chapter list and the `after` line. The steps
//! are plain Rust, tested on the host; which chapters are done comes from the
//! server.
//! A chapter played in the IDE comes back here when the server says it is
//! done (M3 Task 17), on its "done" step, which then offers the extra.

use std::rc::Rc;

use lambdaria_shared::content::Track;
use lambdaria_shared::lesson::{ChapterView, FurtherReadingView, LessonView, MasterOutline};
use lambdaria_shared::progress::ChapterProgress;
use leptos::prelude::*;

use crate::content::pick_chapter;
use crate::i18n::{Arg, Lang, t, t_args};
use crate::study::{Finished, Study};
use crate::ui::catalog::{Drawer, Extra, Load, Portrait};
use crate::ui::icon::{Glyph, Icon};
use crate::ui::ide::html;
use crate::ui::npc::portrait_look;
use crate::ui::parts::{
    Button, ButtonKind, Chip, EmptyState, IconButton, Mark, Panel, Row, RowState,
};

/// Where the dialogue is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step {
    /// The `hello` line at this index.
    Hello(usize),
    /// The chapter list.
    Chapters,
    /// "Chapter k of n done, next is …", after required chapter `k`.
    Done(u8),
    /// The master's `after` line, with the techniques gained.
    After,
    /// "Time to review what we saw" (M3 Task 18): the master's spaced
    /// review is due.
    Review,
}

/// The step the dialogue opens on. A chapter the server just recorded
/// comes first; otherwise a first visit (nothing done yet) starts with the
/// `hello` lines, and a return goes straight to the chapters.
pub fn first_step(
    lesson: &LessonView,
    chapters: Option<ChapterProgress>,
    finished: Option<&Finished>,
) -> Step {
    if let Some(done) = finished {
        let extra = lesson
            .chapters
            .iter()
            .any(|c| c.index == done.chapter && c.extra);
        // "Next is …" needs a required chapter after this one.
        let has_next = next_required(lesson, done.chapter).is_some();
        // Book ch. 6 (match guards): the arms are tried in order, so the
        // extra chapter is handled before `master_done`, which is also true
        // after it. Without a next chapter (and the master not done), the
        // list shows where the player really is.
        return match done {
            _ if extra => Step::Chapters,
            Finished {
                master_done: true, ..
            } => Step::After,
            Finished { chapter, .. } if has_next => Step::Done(*chapter),
            Finished { .. } => Step::Chapters,
        };
    }
    let first_visit = chapters.is_none_or(|c| c.required_done == 0 && !c.extra_done);
    if first_visit && !lesson.hello.is_empty() {
        Step::Hello(0)
    } else {
        Step::Chapters
    }
}

/// The step the dialogue opens on when `review_due` (the server listed the
/// master in `reviews_due`) may also be true: a chapter just recorded
/// comes first, then the review, then [`first_step`]'s choice.
pub fn opening_step(
    lesson: &LessonView,
    chapters: Option<ChapterProgress>,
    finished: Option<&Finished>,
    review_due: bool,
) -> Step {
    if review_due && finished.is_none() {
        return Step::Review;
    }
    first_step(lesson, chapters, finished)
}

/// The first required chapter after chapter `k`, if any.
fn next_required(lesson: &LessonView, k: u8) -> Option<&ChapterView> {
    lesson
        .chapters
        .iter()
        .filter(|c| !c.extra)
        .find(|c| c.index > k)
}

/// The step after "Next": the next `hello` line, then the chapters.
pub fn next_step(step: Step, lesson: &LessonView) -> Step {
    match step {
        Step::Hello(i) if i + 1 < lesson.hello.len() => Step::Hello(i + 1),
        Step::Hello(_) => Step::Chapters,
        other => other,
    }
}

/// A required chapter in the list.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChapterState {
    Done,
    Current,
    Locked,
}

/// The required chapters in order, each with its state when `done` of
/// them are done (chapters go in order, so a count is enough).
pub fn chapter_rows(lesson: &LessonView, done: u8) -> Vec<(&ChapterView, ChapterState)> {
    // Book ch. 13 (iterators): `filter` drops the extra chapter, `zip`
    // numbers the rest from 0 without counting by hand.
    lesson
        .chapters
        .iter()
        .filter(|c| !c.extra)
        .zip(0u8..)
        .map(|(chapter, i)| {
            let state = match i.cmp(&done) {
                std::cmp::Ordering::Less => ChapterState::Done,
                std::cmp::Ordering::Equal => ChapterState::Current,
                std::cmp::Ordering::Greater => ChapterState::Locked,
            };
            (chapter, state)
        })
        .collect()
}

/// The extra chapter, if the lesson has one, and its state: it opens once
/// every required chapter is done.
pub fn extra_row(lesson: &LessonView, chapters: ChapterProgress) -> Option<(&ChapterView, Extra)> {
    let extra = lesson.chapters.iter().find(|c| c.extra)?;
    let full = chapters.required_done >= required_count(lesson);
    Some((extra, Extra::new(chapters.extra_done, full)))
}

/// How the extra chapter's row looks (board row 390): it always reads
/// "Extra: <title>", with its state in words beside it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ExtraLook {
    /// A locked row cannot be pressed.
    pub state: RowState,
    /// The translation key of the words.
    pub note: &'static str,
    pub icon: Icon,
}

/// The look of the extra's row in each state. The notes are the catalog
/// chip's words, not the required chapters' "current" or "done".
pub fn extra_look(extra: Extra) -> ExtraLook {
    // Book ch. 6 (match): one arm per state, and the compiler checks that
    // none is missing.
    match extra {
        Extra::AtTheEnd => ExtraLook {
            state: RowState::Locked,
            note: "dialogue-extra-locked",
            icon: Icon::Lock,
        },
        Extra::Available => ExtraLook {
            state: RowState::Now,
            note: "master-extra-available",
            icon: Icon::Star,
        },
        Extra::Done => ExtraLook {
            state: RowState::Rest,
            note: "master-extra-done",
            icon: Icon::Check,
        },
    }
}

/// The main button under the chapter list: the chapter it starts, its text
/// and its icon. It repeats the row the player is on; with everything done
/// there is nothing to go on with, so no button.
pub fn list_main(
    lesson: &LessonView,
    chapters: ChapterProgress,
) -> Option<(u8, &'static str, Icon)> {
    let current = chapter_rows(lesson, chapters.required_done)
        .into_iter()
        .find(|(_, state)| *state == ChapterState::Current);
    if let Some((chapter, _)) = current {
        return Some((chapter.index, "dialogue-continue", Icon::Next));
    }
    let (extra, state) = extra_row(lesson, chapters)?;
    (state == Extra::Available).then_some((extra.index, "dialogue-take-extra", Icon::Star))
}

fn required_count(lesson: &LessonView) -> u8 {
    let n = lesson.chapters.iter().filter(|c| !c.extra).count();
    u8::try_from(n).unwrap_or(u8::MAX)
}

/// The dialogue's head (portrait, name, title) from the lesson itself,
/// when the catalog's outline is not at hand: the master's dialogue opens
/// after its chapter is done (M3 Task 17) even if the IDE was opened
/// without the catalog.
pub fn master_head(lesson: &LessonView) -> MasterOutline {
    MasterOutline {
        id: lesson.master.clone(),
        title: lesson.title.clone(),
        track_titles: lesson.track_titles.clone(),
        npc: lesson.npc.clone(),
        npc_look: lesson.npc_look.clone(),
        required_chapters: required_count(lesson),
        has_extra: lesson.chapters.iter().any(|c| c.extra),
        // Book ch. 13 (iterators): `map` keeps only the ids.
        techniques: lesson.techniques.iter().map(|t| t.id.clone()).collect(),
    }
}

/// The "Open in Atlas" link: only when the lesson has one, and only an
/// `https` address, so nothing else (a `javascript:` URL) can be clicked.
pub fn atlas_link(lesson: &LessonView) -> Option<&str> {
    lesson
        .atlas_url
        .as_deref()
        .filter(|url| url.starts_with("https://"))
}

/// What follows a further reading title: "— Author, chapter", or just
/// "— Author" when the entry names the whole book.
pub fn reading_byline(l: Lang, reading: &FurtherReadingView) -> String {
    let author = ("author", Arg::Text(&reading.author));
    // Book ch. 6 (`match` on `Option`): each case picks its own message,
    // so no separator is left hanging when there is no chapter.
    match &reading.chapter {
        Some(chapter) => t_args(
            l,
            "dialogue-reading-by",
            &[author, ("chapter", Arg::Text(chapter))],
        ),
        None => t_args(l, "dialogue-reading-by-author", &[author]),
    }
}

/// A further reading entry's link, as for "Open in Atlas": only an
/// `https` address; without one the title shows as plain text.
pub fn reading_link(reading: &FurtherReadingView) -> Option<&str> {
    reading
        .publisher_url
        .as_deref()
        .filter(|url| url.starts_with("https://"))
}

/// A text of the lesson as HTML: escaped, with its `` `code` `` pieces in
/// the code font instead of between backticks.
fn marked(text: &str) -> String {
    let mut out = String::new();
    html::rich(&mut out, text);
    out
}

/// The lesson's further reading list under a small heading, each book as
/// "<title> — <author>, <chapter>"; `None` when the lesson has none.
fn further_reading(l: Lang, lesson: &LessonView) -> Option<impl IntoView + use<>> {
    if lesson.further_reading.is_empty() {
        return None;
    }
    let items = lesson
        .further_reading
        .iter()
        .map(|reading| {
            let title = reading.title.clone();
            let cite = match reading_link(reading) {
                Some(url) => view! {
                    <a href=url.to_string() target="_blank" rel="noopener noreferrer">
                        <cite>{title}</cite>
                    </a>
                }
                .into_any(),
                None => view! { <cite>{title}</cite> }.into_any(),
            };
            let by = reading_byline(l, reading);
            view! { <li>{cite}" "{by}</li> }
        })
        .collect_view();
    Some(view! {
        <h4 class="mst-sub">{t(l, "dialogue-further-reading")}</h4>
        <ul class="mst-read">{items}</ul>
    })
}

/// Everything the dialogue asks of the game around it (`Copy` handles).
#[derive(Clone, Copy)]
pub struct DialogueActions {
    /// Start chapter `index` (the lesson IDE, M3 Task 16).
    pub open_chapter: Callback<u8>,
    /// Start the master's spaced review (M3 Task 18).
    pub start_review: Callback<()>,
    pub retry: Callback<()>,
    pub close: Callback<()>,
    pub draw: Drawer,
}

/// The dialogue with `master`. The head (portrait, name) and the lesson's
/// title come from the outline, so they show while the lesson loads.
// Like the catalog, its texts are written once in the language of the
// moment it opens (the language does not change while playing).
#[component]
pub fn Dialogue(
    lang: RwSignal<Lang>,
    master: MasterOutline,
    lesson: RwSignal<Load<Rc<LessonView>>, LocalStorage>,
    study: RwSignal<Study>,
    /// The chapter the server recorded just before the dialogue opened.
    finished: Option<Finished>,
    /// The player's track (`None` for a guest): picks the chapter titles.
    mine: Option<Track>,
    actions: DialogueActions,
) -> impl IntoView {
    let l = lang.get_untracked();
    let step = RwSignal::new(None::<Step>);
    let id = master.id.clone();
    let review_due = study.with_untracked(|s| s.reviews_due().contains(&id));
    let chapters = Memo::new(move |_| study.with(|s| s.chapters_of(&id)));
    let close = actions.close;
    // Book ch. 13 (closures): a stored value is only a small `Copy` handle,
    // so each closure below can take its own copy of `now`.
    let finished = StoredValue::new(finished);
    let now = move |lesson: &LessonView| {
        step.get().unwrap_or_else(|| {
            finished.with_value(|f| opening_step(lesson, chapters.get(), f.as_ref(), review_due))
        })
    };
    // What the master says, as HTML; nothing until the lesson is here.
    let say = Memo::new(move |_| match lesson.get() {
        Load::Ready(lesson) => {
            let text = speech(l, &lesson, now(&lesson), mine);
            (!text.is_empty()).then(|| marked(&text))
        }
        Load::Loading | Load::Failed => None,
    });
    // On a phone only the chapter list fills the screen.
    let full = Memo::new(move |_| match lesson.get() {
        Load::Ready(lesson) => now(&lesson) == Step::Chapters,
        Load::Loading | Load::Failed => false,
    });
    let body = move || match lesson.get() {
        Load::Loading => message(l, None),
        Load::Failed => message(l, Some(actions.retry)),
        Load::Ready(lesson) => finished.with_value(|finished| {
            step_view(
                l,
                &lesson,
                now(&lesson),
                chapters.get().unwrap_or_default(),
                finished.as_ref(),
                mine,
                step,
                actions,
            )
        }),
    };
    let look = portrait_look(master.npc_look.as_ref());
    let title = marked(master.title_for(mine));
    view! {
        <div class="mst-veil" on:click=move |_| close.run(())></div>
        <div class="mst" class:mst-full=move || full.get() role="dialog" aria-modal="true"
            aria-labelledby="dl-n">
            <Panel>
                <div class="mst-in">
                    <div class="ui-head mst-head">
                        <div class="mst-pic"><Portrait look=look zoom=2 draw=actions.draw /></div>
                        <div class="mst-who">
                            <h2 class="ui-title" id="dl-n">{master.npc.clone()}</h2>
                            {review_due.then(|| view! { <Chip>{t(l, "master-review-due")}</Chip> })}
                        </div>
                        <IconButton icon=Icon::Close label=t(l, "dialog-close") on_press=close />
                        // Always on the page: a live region only speaks of
                        // what changes after it is there.
                        <p class="mst-say" aria-live="polite">
                            {move || say.get().map(|html| view! { <q inner_html=html></q> })}
                        </p>
                    </div>
                    <h3 class="mst-title"><Glyph icon=Icon::Book /><span inner_html=title></span></h3>
                    {body}
                </div>
            </Panel>
        </div>
    }
}

/// While the lesson is on its way, or with `retry` when it did not come.
fn message(l: Lang, retry: Option<Callback<()>>) -> AnyView {
    let (mark, role, key) = match retry {
        None => (Mark::Loading, "status", "lessons-loading"),
        Some(_) => (Mark::Icon(Icon::Warn), "alert", "lessons-error"),
    };
    view! {
        <EmptyState mark=mark>
            <div role=role>{t(l, key)}</div>
            {retry.map(|retry| view! {
                <Button label=t(l, "lessons-retry") icon=Icon::Again kind=ButtonKind::Main
                    on_press=retry />
            })}
        </EmptyState>
    }
    .into_any()
}

/// What the master says at step `now`. `mine` (the player's track) picks
/// the chapter's title.
fn speech(l: Lang, lesson: &LessonView, now: Step, mine: Option<Track>) -> String {
    let n = Arg::Num(i64::from(required_count(lesson)));
    // Book ch. 6 (match): `Hello(i)` and `Done(k)` also take out the number
    // the step carries, and a new step would not compile without its line.
    match now {
        Step::Hello(i) => lesson.hello.get(i).cloned().unwrap_or_default(),
        Step::Chapters => t_args(l, "dialogue-chapters", &[("count", n)]),
        Step::Done(k) => {
            let next = next_required(lesson, k);
            let title = next.map_or("", |c| &pick_chapter(c, mine).title);
            let k = Arg::Num(i64::from(k));
            let args = [("k", k), ("n", n), ("title", Arg::Text(title))];
            t_args(l, "dialogue-chapter-done", &args)
        }
        Step::After => lesson.after.clone(),
        Step::Review => {
            let count = Arg::Num(lambdaria_shared::review::REVIEW_QUESTIONS as i64);
            t_args(l, "dialogue-review", &[("count", count)])
        }
    }
}

/// The button that goes on.
fn main_button(text: String, icon: Icon, run: Callback<()>) -> impl IntoView + use<> {
    view! { <Button label=text icon=icon kind=ButtonKind::Main on_press=run /> }
}

/// The buttons at the bottom: "Later", and the one that goes on, if any.
fn foot(
    l: Lang,
    close: Callback<()>,
    main: Option<(String, Icon, Callback<()>)>,
) -> impl IntoView + use<> {
    view! {
        <div class="mst-foot">
            <Button label=t(l, "dialogue-later") on_press=close />
            {main.map(|(text, icon, run)| main_button(text, icon, run))}
        </div>
    }
}

/// One row of the chapter list, with its state in words after the title.
fn chapter_row(
    icon: Icon,
    state: RowState,
    title: &str,
    note: String,
    open: Callback<()>,
) -> impl IntoView + use<> {
    let title = marked(title);
    view! {
        <li>
            <Row icon=icon state=state on_press=open>
                <span class="mst-row">
                    <span class="mst-t" inner_html=title></span>
                    " "
                    <span class="mst-note">{note}</span>
                </span>
            </Row>
        </li>
    }
}

/// What stands under the speech at step `now`. `mine` (the player's track)
/// picks the chapter titles.
#[allow(clippy::too_many_arguments)]
fn step_view(
    l: Lang,
    lesson: &LessonView,
    now: Step,
    chapters: ChapterProgress,
    finished: Option<&Finished>,
    mine: Option<Track>,
    step: RwSignal<Option<Step>>,
    actions: DialogueActions,
) -> AnyView {
    let (open, close) = (actions.open_chapter, actions.close);
    // Book ch. 13 (closures): `start` makes a "run chapter `index`"
    // callback; each button keeps its own copy of the index.
    let start = move |index: u8| Callback::new(move |()| open.run(index));
    let atlas = atlas_link(lesson).map(|url| {
        view! {
            <a class="mst-link" href=url.to_string() target="_blank" rel="noopener noreferrer">
                {t(l, "dialogue-open-atlas")}<Glyph icon=Icon::External />
            </a>
        }
    });
    match now {
        Step::Review => {
            let go = (
                t(l, "dialogue-review-now"),
                Icon::Next,
                actions.start_review,
            );
            foot(l, close, Some(go)).into_any()
        }
        Step::Hello(i) => {
            let dots = (0..lesson.hello.len())
                .map(|k| view! { <i class:on=k <= i></i> })
                .collect_view();
            let after = next_step(now, lesson);
            let next = Callback::new(move |()| step.set(Some(after)));
            view! {
                <div class="mst-foot">
                    <span class="mst-dots" aria-hidden="true">{dots}</span>
                    {main_button(t(l, "dialogue-next"), Icon::Next, next)}
                </div>
            }
            .into_any()
        }
        Step::Chapters => {
            let rows = chapter_rows(lesson, chapters.required_done)
                .into_iter()
                .map(|(chapter, state)| {
                    let (icon, look, key) = match state {
                        ChapterState::Done => (Icon::Check, RowState::Rest, "chapter-done"),
                        ChapterState::Current => (Icon::Play, RowState::Now, "chapter-current"),
                        ChapterState::Locked => (Icon::Lock, RowState::Locked, "chapter-locked"),
                    };
                    let title = t_args(
                        l,
                        "dialogue-chapter-item",
                        &[
                            ("n", Arg::Num(i64::from(chapter.index))),
                            ("title", Arg::Text(&pick_chapter(chapter, mine).title)),
                        ],
                    );
                    chapter_row(icon, look, &title, t(l, key), start(chapter.index))
                })
                .collect_view();
            let extra = extra_row(lesson, chapters).map(|(chapter, extra)| {
                let look = extra_look(extra);
                let title = t_args(
                    l,
                    "dialogue-extra-item",
                    &[("title", Arg::Text(&pick_chapter(chapter, mine).title))],
                );
                // Only the locked note uses `$n`; the other two ignore it.
                let n = Arg::Num(i64::from(required_count(lesson)));
                let note = t_args(l, look.note, &[("n", n)]);
                chapter_row(look.icon, look.state, &title, note, start(chapter.index))
            });
            let main = list_main(lesson, chapters)
                .map(|(index, key, icon)| (t(l, key), icon, start(index)));
            view! {
                <div class="mst-body ui-scroll">
                    <ul class="mst-list">{rows}{extra}</ul>
                    {further_reading(l, lesson)}
                    {atlas}
                </div>
                {foot(l, close, main)}
            }
            .into_any()
        }
        Step::Done(k) => {
            let next = next_required(lesson, k).map_or(0, |c| c.index);
            let go = (t(l, "dialogue-continue"), Icon::Next, start(next));
            foot(l, close, Some(go)).into_any()
        }
        Step::After => {
            // The techniques this chapter gave, named in the player's
            // language by the lesson.
            let chips: Vec<_> = finished
                .map(|f| f.techniques.as_slice())
                .unwrap_or_default()
                .iter()
                .filter_map(|id| lesson.techniques.iter().find(|t| &t.id == id))
                .map(|t| {
                    let name = marked(&t.name);
                    view! { <Chip><span inner_html=name></span></Chip> }
                })
                .collect();
            let techs = (!chips.is_empty()).then(|| {
                view! {
                    <h4 class="mst-sub">{t(l, "dialogue-techniques")}</h4>
                    <div class="mst-techs">{chips}</div>
                }
            });
            let extra = extra_row(lesson, chapters)
                .filter(|(_, extra)| *extra != Extra::Done)
                .map(|(chapter, _)| {
                    (
                        t(l, "dialogue-take-extra"),
                        Icon::Star,
                        start(chapter.index),
                    )
                });
            view! {
                <div class="mst-body ui-scroll">
                    {techs}
                    {further_reading(l, lesson)}
                    {atlas}
                </div>
                {foot(l, close, extra)}
            }
            .into_any()
        }
    }
}

#[cfg(test)]
mod tests {
    use lambdaria_shared::content::{MasterId, TechniqueId};

    use super::*;
    use crate::css;
    use crate::ui::player_card::DrawPortrait;

    fn chapter(index: u8, extra: bool) -> ChapterView {
        ChapterView {
            index,
            title: format!("Chapter {index}"),
            summary: Vec::new(),
            extra,
            files: Vec::new(),
            track: None,
            variants: Vec::new(),
        }
    }

    fn lesson() -> LessonView {
        LessonView {
            master: MasterId::new("rtt").unwrap(),
            title: "RTT".to_string(),
            track_titles: Default::default(),
            npc: "Ada".to_string(),
            npc_look: None,
            hello: vec!["Hi.".to_string(), "Let's go.".to_string()],
            after: "Well done.".to_string(),
            atlas_url: None,
            further_reading: Vec::new(),
            techniques: Vec::new(),
            chapters: vec![
                chapter(1, false),
                chapter(2, false),
                chapter(3, false),
                chapter(4, true),
            ],
        }
    }

    fn progress(required_done: u8, extra_done: bool) -> Option<ChapterProgress> {
        Some(ChapterProgress {
            required_done,
            extra_done,
        })
    }

    fn finished(chapter: u8, master_done: bool) -> Finished {
        Finished {
            master: MasterId::new("rtt").unwrap(),
            chapter,
            master_done,
            techniques: vec![TechniqueId::new("measure-rtt").unwrap()],
        }
    }

    #[test]
    fn review_step_when_due_unless_a_chapter_just_ended() {
        let lesson = lesson();
        assert_eq!(
            opening_step(&lesson, progress(3, false), None, true),
            Step::Review
        );
        assert_eq!(
            opening_step(&lesson, progress(3, false), None, false),
            Step::Chapters
        );
        // A chapter the server just recorded is told first.
        let done = finished(4, true);
        assert_eq!(
            opening_step(&lesson, progress(3, true), Some(&done), true),
            Step::Chapters
        );
    }

    #[test]
    fn dialogue_steps_first_visit_and_return() {
        let lesson = lesson();
        // First visit: every hello line, then the chapters.
        let step = first_step(&lesson, None, None);
        assert_eq!(step, Step::Hello(0));
        let step = next_step(step, &lesson);
        assert_eq!(step, Step::Hello(1));
        assert_eq!(next_step(step, &lesson), Step::Chapters);
        assert_eq!(
            first_step(&lesson, progress(0, false), None),
            Step::Hello(0)
        );

        // A return goes straight to the chapters: the first is done, the
        // second is current, the rest locked, and the extra waits.
        assert_eq!(
            first_step(&lesson, progress(1, false), None),
            Step::Chapters
        );
        let states: Vec<ChapterState> = chapter_rows(&lesson, 1)
            .into_iter()
            .map(|(_, s)| s)
            .collect();
        assert_eq!(
            states,
            [
                ChapterState::Done,
                ChapterState::Current,
                ChapterState::Locked
            ]
        );
        let chapters = progress(1, false).unwrap();
        assert_eq!(
            extra_row(&lesson, chapters).map(|(c, extra)| (c.index, extra)),
            Some((4, Extra::AtTheEnd))
        );

        // A chapter the server just recorded: "k of n done", or the after
        // line once the master is done; the extra goes back to the list.
        assert_eq!(
            first_step(&lesson, progress(1, false), Some(&finished(1, false))),
            Step::Done(1)
        );
        assert_eq!(
            first_step(&lesson, progress(3, false), Some(&finished(3, true))),
            Step::After
        );
        assert_eq!(
            first_step(&lesson, progress(3, true), Some(&finished(4, true))),
            Step::Chapters
        );
        // No required chapter after it (the last one, or an index the
        // lesson does not have) but the master not done: "next is …" would
        // have no next, so the list shows the real progress instead.
        assert_eq!(
            first_step(&lesson, progress(3, false), Some(&finished(3, false))),
            Step::Chapters
        );
        assert_eq!(
            first_step(&lesson, progress(1, false), Some(&finished(9, false))),
            Step::Chapters
        );
        let chapters = progress(3, false).unwrap();
        assert_eq!(
            extra_row(&lesson, chapters).map(|(_, extra)| extra),
            Some(Extra::Available)
        );

        // Without hello lines, a first visit opens on the chapters.
        let mut quiet = lesson.clone();
        quiet.hello.clear();
        assert_eq!(first_step(&quiet, None, None), Step::Chapters);
    }

    #[test]
    fn extra_row_says_its_state_in_words() {
        // Board row 390: "Extra: …" with its own words for the state, which
        // the icon and the row repeat.
        let lesson = lesson();
        let look = |required_done, extra_done| {
            let (_, extra) = extra_row(&lesson, progress(required_done, extra_done).unwrap())
                .expect("the lesson has an extra chapter");
            extra_look(extra)
        };
        assert_eq!(
            look(1, false),
            ExtraLook {
                state: RowState::Locked,
                note: "dialogue-extra-locked",
                icon: Icon::Lock,
            }
        );
        assert_eq!(
            look(3, false),
            ExtraLook {
                state: RowState::Now,
                note: "master-extra-available",
                icon: Icon::Star,
            }
        );
        assert_eq!(
            look(3, true),
            ExtraLook {
                state: RowState::Rest,
                note: "master-extra-done",
                icon: Icon::Check,
            }
        );
        // Never the required chapters' status words.
        for (required_done, extra_done) in [(0, false), (1, false), (3, false), (3, true)] {
            let note = look(required_done, extra_done).note;
            assert!(!note.starts_with("chapter-"), "{note}");
        }
    }

    #[test]
    fn main_button_of_the_list_starts_the_current_chapter() {
        let mut lesson = lesson();
        let main = |lesson: &LessonView, done, extra_done| {
            list_main(lesson, progress(done, extra_done).unwrap()).map(|(i, key, _)| (i, key))
        };
        assert_eq!(main(&lesson, 0, false), Some((1, "dialogue-continue")));
        assert_eq!(main(&lesson, 2, false), Some((3, "dialogue-continue")));
        assert_eq!(main(&lesson, 3, false), Some((4, "dialogue-take-extra")));
        assert_eq!(main(&lesson, 3, true), None);
        // Finished, in a lesson without an extra chapter.
        lesson.chapters.pop();
        assert_eq!(main(&lesson, 3, false), None);
    }

    /// Each step says its own line, with the title of the player's track.
    #[test]
    fn speech_follows_the_step() {
        let mut lesson = lesson();
        lesson.chapters[1].variants = vec![ChapterView {
            title: "Chapter 2 in Rust".to_string(),
            track: Some(Track::Rust),
            ..chapter(2, false)
        }];
        let say = |now| speech(Lang::En, &lesson, now, None);
        assert_eq!(say(Step::Hello(1)), "Let's go.");
        assert_eq!(say(Step::After), "Well done.");
        assert!(say(Step::Chapters).contains('3'));
        let done = say(Step::Done(1));
        assert!(done.contains("Chapter 2"), "{done}");
        assert!(!done.contains("in Rust"), "{done}");
        let done = speech(Lang::En, &lesson, Step::Done(1), Some(Track::Rust));
        assert!(done.contains("Chapter 2 in Rust"), "{done}");
    }

    /// The list as it is drawn: a state in words on every row, a lesson's
    /// text escaped, and only the chapters still closed cannot be pressed.
    #[test]
    fn list_shows_each_state_in_words() {
        let mut lesson = lesson();
        lesson.chapters[0].title = "`a<b>` first".to_string();
        let html = Owner::new().with(|| {
            let nothing = Callback::new(|()| ());
            let draw: DrawPortrait = Rc::new(|_, _, _, _| ());
            let actions = DialogueActions {
                open_chapter: Callback::new(|_| ()),
                start_review: nothing,
                retry: nothing,
                close: nothing,
                draw: StoredValue::new_local(draw),
            };
            step_view(
                Lang::En,
                &lesson,
                Step::Chapters,
                progress(1, false).unwrap(),
                None,
                None,
                RwSignal::new(None),
                actions,
            )
            .to_html()
        });
        // A row is a `<li>`: the text after each one starts, up to the next.
        let rows: Vec<&str> = html.split("<li>").skip(1).collect();
        // `ui-scroll` is the part's class that scrolls (see the test below).
        assert!(html.contains("class=\"mst-body ui-scroll\""), "{html}");
        assert_eq!(rows.len(), 4, "{html}");
        let words = ["chapter-done", "chapter-current", "chapter-locked"];
        for (row, key) in rows.iter().zip(words) {
            let word = format!(">{}<", t(Lang::En, key));
            assert!(row.contains(&word), "{word}: {row}");
        }
        assert!(rows[3].contains("Opens after chapter 3"), "{}", rows[3]);
        assert!(rows[0].contains("<span class=\"mc\">a&lt;b&gt;</span>"));
        let closed: Vec<bool> = rows.iter().map(|r| r.contains(" disabled")).collect();
        assert_eq!(closed, [false, false, true, true], "{html}");
        assert!(rows[1].contains("aria-current=\"true\""), "{}", rows[1]);
    }

    /// A long list never pushes the buttons off the screen: it scrolls
    /// between them and the head, and on a phone on its side, too low for
    /// that, the whole inside does. The panel itself never does.
    #[test]
    fn what_does_not_fit_scrolls() {
        let rules = css::rules(&css::read("styles/dialogue.css"));
        let body = ".mst-in > .mst-body";
        assert_eq!(css::value(&rules, "", body, "min-height"), Some("0"));
        assert_eq!(css::value(&rules, "", body, "overflow"), None);
        // The list only shrinks if the panel has a limit and the box between
        // them may shrink too.
        assert_eq!(css::value(&rules, "", ".mst-in", "min-height"), Some("0"));
        let limit = css::value(&rules, "", ".mst > div", "max-height").unwrap();
        assert!(limit.contains("100dvh"), "{limit}");
        let low = "@media (max-height:479px)";
        assert_eq!(css::value(&rules, low, ".mst-in", "overflow"), Some("auto"));
        assert_eq!(css::value(&rules, low, body, "overflow"), Some("visible"));
        for panel in css::rules_for(&rules, ".mst > div") {
            assert_eq!(panel.value("overflow"), None);
        }
    }

    #[test]
    fn head_from_the_lesson() {
        let head = master_head(&lesson());
        assert_eq!(head.npc, "Ada");
        assert_eq!(head.required_chapters, 3);
        assert!(head.has_extra);
    }

    #[test]
    fn open_in_atlas_only_with_an_https_link() {
        let mut lesson = lesson();
        assert_eq!(atlas_link(&lesson), None);
        lesson.atlas_url = Some("https://atlas.example/porto/rtt".to_string());
        assert_eq!(atlas_link(&lesson), Some("https://atlas.example/porto/rtt"));
        lesson.atlas_url = Some("javascript:alert(1)".to_string());
        assert_eq!(atlas_link(&lesson), None);
    }

    #[test]
    fn reading_title_links_only_with_an_https_url() {
        let mut reading = FurtherReadingView {
            title: "Example Title".to_string(),
            author: "Ana Author".to_string(),
            chapter: Some("chapter 3".to_string()),
            publisher_url: None,
        };
        assert_eq!(reading_link(&reading), None);
        reading.publisher_url = Some("https://example-press.com/book".to_string());
        assert_eq!(
            reading_link(&reading),
            Some("https://example-press.com/book")
        );
        reading.publisher_url = Some("javascript:alert(1)".to_string());
        assert_eq!(reading_link(&reading), None);
    }

    #[test]
    fn reading_byline_leaves_out_a_missing_chapter() {
        let mut reading = FurtherReadingView {
            title: "Example Title".to_string(),
            author: "Ana Author".to_string(),
            chapter: Some("capítulo 3".to_string()),
            publisher_url: None,
        };
        assert_eq!(
            reading_byline(Lang::Pt, &reading),
            "— Ana Author, capítulo 3"
        );
        reading.chapter = None;
        assert_eq!(reading_byline(Lang::Pt, &reading), "— Ana Author");
        assert_eq!(reading_byline(Lang::En, &reading), "— Ana Author");
    }
}
