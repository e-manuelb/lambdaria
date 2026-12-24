//! The master dialogue (M3 Task 15), as the approved reference
//! `m3-lessons-ide` draws it (`lessons.html?screen=dialogue`): a box at
//! the bottom on a wide screen, a bottom sheet on a phone, with the
//! master's portrait, the gold name tag and the master's title.
//!
//! Its steps: the `hello` lines on the first visit, then the chapter list
//! (done, current, locked, and the extra); after a chapter the server
//! records, "Chapter k of n done, next is …", or the master's `after` line
//! with the techniques gained once every required chapter is done. "Open
//! in Atlas" shows only when the lesson has a link. A lesson's further
//! reading list shows under the chapter list and the `after` line. The steps are plain
//! Rust, tested on the host; which chapters are done comes from the server.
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
use crate::ui::catalog::{CHECK_CIRCLE_ICON, Drawer, Extra, LOCK_ICON, Load, Portrait};
use crate::ui::npc::portrait_look;
use crate::ui::player_card::{CLOSE_ICON, Icon};

/// An arrow to the right: Next, Continue now.
const NEXT_ICON: &str = r#"<path d="M5 12h13M13 6.5 18.5 12 13 17.5"/>"#;
/// A play triangle: the current chapter.
const PLAY_ICON: &str = r#"<path d="M8 5.5v13l10-6.5z"/>"#;
/// A star: the extra chapter and the techniques.
const STAR_ICON: &str =
    r#"<path d="M12 3.8l2.5 5.2 5.7.8-4.1 4 1 5.7-5.1-2.7-5.1 2.7 1-5.7-4.1-4 5.7-.8z"/>"#;
/// A box with an arrow out: a link that leaves the game.
const EXTERNAL_ICON: &str =
    r#"<path d="M13.5 4.5h6v6"/><path d="M19.5 4.5 11 13"/><path d="M17 14v5.5H4.5V7H10"/>"#;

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
/// "Extra: <title>" with the star; its state is the small line under the
/// title, and the right-hand column only an icon.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ExtraLook {
    pub class: &'static str,
    /// The translation key of the line under the title.
    pub note: &'static str,
    pub icon: &'static str,
    /// Whether the row opens the extra chapter.
    pub enabled: bool,
}

/// The look of the extra's row in each state. The notes are the catalog
/// chip's words, not the required chapters' "current" or "done".
pub fn extra_look(extra: Extra) -> ExtraLook {
    // Book ch. 6 (match): one arm per state, and the compiler checks that
    // none is missing.
    match extra {
        Extra::AtTheEnd => ExtraLook {
            class: "ex",
            note: "dialogue-extra-locked",
            icon: LOCK_ICON,
            enabled: false,
        },
        Extra::Available => ExtraLook {
            class: "ex cur",
            note: "master-extra-available",
            icon: PLAY_ICON,
            enabled: true,
        },
        Extra::Done => ExtraLook {
            class: "ex done",
            note: "master-extra-done",
            icon: CHECK_CIRCLE_ICON,
            enabled: true,
        },
    }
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
        <p class="dl-sub">{t(l, "dialogue-further-reading")}</p>
        <ul class="rdl">{items}</ul>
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

/// The dialogue with `master`. The head (portrait, name, title) comes from
/// the outline, so it shows while the lesson loads.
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
    let body = move || match lesson.get() {
        Load::Loading => crate::ui::catalog::load_message(l, false, actions.retry),
        Load::Failed => crate::ui::catalog::load_message(l, true, actions.retry),
        Load::Ready(lesson) => {
            let now = step.get().unwrap_or_else(|| {
                opening_step(&lesson, chapters.get(), finished.as_ref(), review_due)
            });
            step_view(
                l,
                &lesson,
                now,
                chapters.get().unwrap_or_default(),
                finished.as_ref(),
                mine,
                step,
                actions,
            )
        }
    };
    let look = portrait_look(master.npc_look.as_ref());
    view! {
        <div class="scrim" on:click=move |_| close.run(())></div>
        <div class="dlgbox" role="dialog" aria-modal="true" aria-labelledby="dl-n">
            <div class="pfr">
                <Portrait look=look zoom=2 draw=actions.draw />
            </div>
            <div class="dl-top">
                <div class="who">
                    <span class="ntag" id="dl-n">{master.npc.clone()}</span>
                    {review_due.then(|| view! {
                        <span class="rev" title=t(l, "master-review-due")
                            aria-label=t(l, "master-review-due")>"?"</span>
                    })}
                    <span class="mt">{master.title_for(mine).to_string()}</span>
                </div>
                <button class="icon-btn" type="button" aria-label=t(l, "dialog-close")
                    on:click=move |_| close.run(())>
                    <Icon paths=CLOSE_ICON />
                </button>
            </div>
            {body}
        </div>
    }
}

/// A button with an optional leading icon and a text: every action of the
/// dialogue but the chapter rows.
fn button(
    class: &'static str,
    icon: Option<&'static str>,
    text: String,
    trailing: bool,
    run: Callback<()>,
) -> impl IntoView + use<> {
    let icon = icon.map(|paths| view! { <Icon paths=paths /> });
    let (before, after) = if trailing { (None, icon) } else { (icon, None) };
    view! {
        <button class=class type="button" on:click=move |_| run.run(())>{before}{text}{after}</button>
    }
}

/// One row of the chapter list: the extra chapter has the star and a
/// small line with its state (`extra_look`).
fn chapter_row(
    class: &'static str,
    star: bool,
    title: String,
    note: Option<String>,
    state: Option<(&'static str, String)>,
    open: Option<Callback<()>>,
) -> impl IntoView + use<> {
    let icon = state.as_ref().map(|(icon, _)| *icon);
    let text = state.map(|(_, text)| text);
    view! {
        <li>
            <button type="button" class=class disabled=open.is_none()
                on:click=move |_| {
                    if let Some(open) = open {
                        open.run(());
                    }
                }>
                {star.then(|| view! { <span class="xs"><Icon paths=STAR_ICON /></span> })}
                <span class="ct">{title}{note.map(|note| view! { <small>{note}</small> })}</span>
                <span class="st">{icon.map(|paths| view! { <Icon paths=paths /> })}{text}</span>
            </button>
        </li>
    }
}

/// What the master says at `now`, and the buttons under it. `mine` (the
/// player's track) picks the chapter titles.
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
    let open = actions.open_chapter;
    // Book ch. 13 (closures): `start` makes a "run chapter `index`"
    // callback; each button keeps its own copy of the index.
    let start = move |index: u8| Callback::new(move |()| open.run(index));
    let later = || {
        button(
            "btn ghost",
            None,
            t(l, "dialogue-later"),
            false,
            actions.close,
        )
    };
    let atlas = atlas_link(lesson).map(|url| {
        view! {
            <a class="alink" href=url.to_string() target="_blank" rel="noopener noreferrer">
                <Icon paths=EXTERNAL_ICON />{t(l, "dialogue-open-atlas")}
            </a>
        }
    });
    let n = i64::from(required_count(lesson));
    // Book ch. 6 (match): every step is a line the master says, then its
    // buttons; only those differ.
    let (say, actions_view): (String, AnyView) = match now {
        Step::Review => {
            let count = lambdaria_shared::review::REVIEW_QUESTIONS as i64;
            (
                t_args(l, "dialogue-review", &[("count", Arg::Num(count))]),
                view! {
                    <div class="dl-row">
                        {later()}
                        {button("btn primary", Some(NEXT_ICON), t(l, "dialogue-review-now"), true,
                            actions.start_review)}
                    </div>
                }
                .into_any(),
            )
        }
        Step::Hello(i) => {
            let line = lesson.hello.get(i).cloned().unwrap_or_default();
            let dots = (0..lesson.hello.len())
                .map(|k| view! { <i class:on=k <= i></i> })
                .collect_view();
            let after = next_step(now, lesson);
            let next = Callback::new(move |()| step.set(Some(after)));
            (
                line,
                view! {
                    <div class="dl-row">
                        <span class="dots" aria-hidden="true">{dots}</span>
                        {button("btn primary", Some(NEXT_ICON), t(l, "dialogue-next"), true, next)}
                    </div>
                }
                .into_any(),
            )
        }
        Step::Chapters => {
            let rows = chapter_rows(lesson, chapters.required_done)
                .into_iter()
                .map(|(chapter, state)| {
                    let (class, icon, key) = match state {
                        ChapterState::Done => ("done", CHECK_CIRCLE_ICON, "chapter-done"),
                        ChapterState::Current => ("cur", PLAY_ICON, "chapter-current"),
                        ChapterState::Locked => ("locked", LOCK_ICON, "chapter-locked"),
                    };
                    let title = t_args(
                        l,
                        "dialogue-chapter-item",
                        &[
                            ("n", Arg::Num(i64::from(chapter.index))),
                            ("title", Arg::Text(&pick_chapter(chapter, mine).title)),
                        ],
                    );
                    let open = (state != ChapterState::Locked).then(|| start(chapter.index));
                    chapter_row(class, false, title, None, Some((icon, t(l, key))), open)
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
                let note = t_args(l, look.note, &[("n", Arg::Num(n))]);
                let state = Some((look.icon, String::new()));
                let open = look.enabled.then(|| start(chapter.index));
                chapter_row(look.class, true, title, Some(note), state, open)
            });
            (
                t_args(l, "dialogue-chapters", &[("count", Arg::Num(n))]),
                view! {
                    <ul class="chl">{rows}{extra}</ul>
                    {further_reading(l, lesson)}
                    <div class="dl-foot">{atlas}<span class="bt">{later()}</span></div>
                }
                .into_any(),
            )
        }
        Step::Done(k) => {
            let next = next_required(lesson, k);
            let next_index = next.map_or(0, |c| c.index);
            let next_title = next.map_or("", |c| &pick_chapter(c, mine).title);
            let say = t_args(
                l,
                "dialogue-chapter-done",
                &[
                    ("k", Arg::Num(i64::from(k))),
                    ("n", Arg::Num(n)),
                    ("title", Arg::Text(next_title)),
                ],
            );
            let go = start(next_index);
            (
                say,
                view! {
                    <div class="dl-row">
                        {later()}
                        {button("btn primary", Some(NEXT_ICON), t(l, "dialogue-continue"), true, go)}
                    </div>
                }
                .into_any(),
            )
        }
        Step::After => {
            // The techniques this chapter gave, named in the player's
            // language by the lesson.
            let chips: Vec<_> = finished
                .map(|f| f.techniques.as_slice())
                .unwrap_or_default()
                .iter()
                .filter_map(|id| lesson.techniques.iter().find(|t| &t.id == id))
                .map(|t| view! { <span class="tech"><Icon paths=STAR_ICON />{t.name.clone()}</span> })
                .collect();
            let techs = (!chips.is_empty()).then(|| {
                view! {
                    <p class="dl-sub">{t(l, "dialogue-techniques")}</p>
                    <div class="techs">{chips}</div>
                }
            });
            let extra = extra_row(lesson, chapters)
                .filter(|(_, extra)| *extra != Extra::Done)
                .map(|(chapter, _)| {
                    let go = start(chapter.index);
                    button(
                        "btn primary",
                        Some(STAR_ICON),
                        t(l, "dialogue-take-extra"),
                        false,
                        go,
                    )
                });
            (
                lesson.after.clone(),
                view! {
                    {techs}
                    {further_reading(l, lesson)}
                    <div class="dl-foot">{atlas}<span class="bt">{later()}{extra}</span></div>
                }
                .into_any(),
            )
        }
    };
    view! {
        <p class="say" aria-live="polite">{say}</p>
        <div class="dl-act">{actions_view}</div>
    }
    .into_any()
}

#[cfg(test)]
mod tests {
    use lambdaria_shared::content::{MasterId, TechniqueId};

    use super::*;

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
    fn extra_row_says_its_state_under_the_title() {
        // Board row 390: the state is the small line under "Extra: …",
        // the right-hand column only an icon, in all three states.
        let lesson = lesson();
        let look = |required_done, extra_done| {
            let (_, extra) = extra_row(&lesson, progress(required_done, extra_done).unwrap())
                .expect("the lesson has an extra chapter");
            extra_look(extra)
        };
        assert_eq!(
            look(1, false),
            ExtraLook {
                class: "ex",
                note: "dialogue-extra-locked",
                icon: LOCK_ICON,
                enabled: false,
            }
        );
        assert_eq!(
            look(3, false),
            ExtraLook {
                class: "ex cur",
                note: "master-extra-available",
                icon: PLAY_ICON,
                enabled: true,
            }
        );
        assert_eq!(
            look(3, true),
            ExtraLook {
                class: "ex done",
                note: "master-extra-done",
                icon: CHECK_CIRCLE_ICON,
                enabled: true,
            }
        );
        // Never the required chapters' status words.
        for (required_done, extra_done) in [(0, false), (1, false), (3, false), (3, true)] {
            let note = look(required_done, extra_done).note;
            assert!(!note.starts_with("chapter-"), "{note}");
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
