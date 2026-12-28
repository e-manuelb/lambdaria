//! A spaced review inside the IDE frame (M3 Task 18), in the look of the
//! approved interface (M4.6 Task 15): no explorer, tabs, terminal or notes;
//! the question card where the editor goes (the master who asks, "Spaced
//! review" and "Question i of 3"); the main button at the bottom. Then one
//! of its two endings: passed, with the next review and the 3 · 7 · 30 · 90
//! ladder, or not, with the master's chapters to pick from and "due again
//! tomorrow".
//!
//! The server is the judge: the questions, every result and the ending
//! come from its frames, through the same `ChapterPlay` the chapters use.

use std::rc::Rc;

use lambdaria_shared::content::Track;
use lambdaria_shared::lesson::LessonView;
use lambdaria_shared::protocol::{ClientMsg, Look};
use lambdaria_shared::review::LADDER_DAYS;
use lambdaria_shared::study::{Pick, QuestionView, StudyRefusal};
use leptos::html::Div;
use leptos::prelude::*;
// `Track` above is a language's track; this is the trait with that name,
// for `.track()` on a signal.
use leptos::prelude::Track as _;
use wasm_bindgen::JsCast;
use web_sys::HtmlElement;

use crate::content::pick_chapter;
use crate::i18n::{Arg, Lang, t, t_args};
use crate::question_report::Seen;
use crate::study::chapter::{ChapterPlay, Ended};
use crate::ui::catalog::{Drawer, Load};
use crate::ui::focus::{focus_is_lost, hold_focus, keep_focus, window_keys};
use crate::ui::icon::{Icon, svg};
use crate::ui::ide::question::{self, QuizHead};
use crate::ui::ide::{clicked, clicked_n, html, judge, keep_snippet};
use crate::ui::question::{QuestionDesk, spot_html};

/// The id of the ending card, which takes the focus.
const END_ID: &str = "review-end";

/// Runs one change on the review and sends the message it returns.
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

/// The review of the master titled `title`, taught by `npc`.
#[allow(clippy::too_many_arguments)]
#[component]
pub fn Review(
    lang: Lang,
    title: String,
    npc: String,
    /// How `npc` looks, and what draws them.
    look: Look,
    draw: Drawer,
    /// The master's lesson: the failed ending lists its chapters.
    lesson: RwSignal<Load<Rc<LessonView>>, LocalStorage>,
    mine: Option<Track>,
    play: RwSignal<Option<ChapterPlay>>,
    send: Callback<ClientMsg, bool>,
    /// The reports of questions (M9 Task 24).
    questions: QuestionDesk,
    on_close: Callback<()>,
    /// Opens chapter `index` of the master (the failed ending).
    on_chapter: Callback<u8>,
) -> impl IntoView {
    let l = lang;
    // The first question, now or once the server started the review.
    act(play, send, ChapterPlay::enter_quiz);
    let ending = Memo::new(move |_| play.with(|p| p.as_ref().and_then(ChapterPlay::ending)));
    let window = NodeRef::<Div>::new();
    hold_focus(window);
    keep_focus(window, || ());
    // The footer goes away with the last question, and with it the button
    // that had the focus. The card takes it, so a screen reader says the
    // result. The chapters may come later and write the card again: then only
    // a focus that was lost comes back.
    Effect::new(move |shown: Option<bool>| {
        lesson.track();
        let ended = ending.with(Option::is_some);
        if ended {
            let first = shown != Some(true);
            // On the next frame, when the card is on the page.
            request_animation_frame(move || focus_ending(first));
        }
        ended
    });

    let header = {
        let mut out = svg(Icon::Pack);
        out.push_str("<h2 id=\"ide-t\">");
        html::text(
            &mut out,
            &t_args(l, "review-title", &[("master", Arg::Text(&title))]),
        );
        out.push_str("</h2>");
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

    // The question as the server asked it, or the ending.
    let editor = move || {
        keep_snippet();
        question::keep_place();
        if let Some(ended) = ending.get() {
            return lesson.with(|lesson| match lesson {
                Load::Ready(lesson) => ending_html(l, ended, Some(lesson), mine),
                _ => ending_html(l, ended, None, mine),
            });
        }
        let mut out = String::new();
        play.with(|p| {
            let Some(p) = p else {
                return;
            };
            if p.ending_soon() {
                html::span(&mut out, "wait", &t(l, "lessons-loading"));
                return;
            }
            crate::ui::ide::notices(&mut out, l, Some(p), 0, true);
            if p.refusal() == Some(StudyRefusal::AssessmentUnavailable) {
                judge::banner(
                    &mut out,
                    "err refused",
                    judge::WARN_ICON,
                    "",
                    &t(l, "assessment-unavailable"),
                );
                return;
            }
            judge::quiz_html(&mut out, l, p);
            spot_html(&mut out, l, questions.spot(Seen::Lesson(p)));
        });
        out
    };

    // "Answer", "Answer again", then "Next question" or "Finish review" once
    // the server said right.
    let marked = RwSignal::new(0u32);
    let quiz_does = question::action_of(play, marked);
    let answer = move || act(play, send, ChapterPlay::answer_chosen);
    let next_button = move || {
        question::keep_place();
        let mut out = String::new();
        judge::quiz_button(&mut out, l, quiz_does.get(), "review-finish");
        out
    };
    let footer = move || {
        let mut out = String::from("<span class=\"where\">");
        out.push_str(&svg(Icon::Again));
        out.push_str("<b>");
        html::text(&mut out, &t(l, "review-kind"));
        out.push_str("</b></span>");
        out.push_str(&next_button());
        out
    };

    // A tap on a line of a `bug` question answers it; an option is only
    // marked (`question::mark`).
    let on_editor = move |ev: web_sys::MouseEvent| {
        if let Some(line) = clicked_n::<u16>(&ev, ".l") {
            let bug = play.with_untracked(|p| {
                p.as_ref()
                    .and_then(|p| p.quiz.asked.as_ref())
                    .is_some_and(|a| matches!(a.view, QuestionView::Bug { .. }))
            });
            if bug && !question::second_click(&ev) {
                act(play, send, move |p| p.answer(Pick::Line(line)));
            }
        }
    };
    // Every button carries its action in `data-act` (or the chapter in
    // `data-ch`), so one handler serves them all.
    let on_act = move |ev: web_sys::MouseEvent| {
        if let Some(chapter) = clicked(&ev, "[data-ch]", "data-ch").and_then(|c| c.parse().ok()) {
            on_chapter.run(chapter);
            return;
        }
        match clicked(&ev, "[data-act]", "data-act").as_deref() {
            Some("next" | "again") if question::second_click(&ev) => {}
            Some("close") => on_close.run(()),
            Some("answer") => answer(),
            Some("next") => act(play, send, ChapterPlay::next_question),
            Some("again") => play.update(|p| {
                if let Some(p) = p {
                    p.answer_again();
                }
            }),
            Some("question") => play.with_untracked(|p| {
                if let Some(p) = p {
                    questions.open(Seen::Lesson(p));
                }
            }),
            _ => {}
        }
    };
    let ended = move || ending.with(Option::is_some);
    // The master who asks, above the question: not above the ending, nor the
    // notice of a review without questions.
    let asking = Memo::new(move |_| {
        !ended()
            && play.with(|p| {
                p.as_ref().is_some_and(|p| {
                    !p.ending_soon() && p.refusal() != Some(StudyRefusal::AssessmentUnavailable)
                })
            })
    });
    let quiz_head = move || {
        asking.get().then(|| {
            view! { <QuizHead lang=l look=look npc=npc.clone() draw=draw play=play review=true /> }
        })
    };
    view! {
        <div class="scrim rv"></div>
        <div class=move || if ended() { "ide ide-les rvw ending" } else { "ide ide-les rvw" }
            role="dialog" aria-modal="true" aria-labelledby="ide-t"
            tabindex="-1" node_ref=window on:click=on_act
            on:keydown=move |ev| {
                if question::quiz_key(&ev) {
                    answer();
                }
                window_keys(window, &ev);
            }>
            <div class="ide-h" inner_html=header></div>
            <div class="ide-body">
                <div class="mid">
                    <div class="edw">
                        <div class=move || if ended() { "ed" } else { "ed quiz" }
                            on:click=on_editor on:change=move |ev| question::mark(&ev, play, marked)>
                            {quiz_head}
                            <div class="ed-in" inner_html=editor></div>
                        </div>
                    </div>
                </div>
            </div>
            <div class="ide-f" hidden=ended inner_html=footer></div>
            <div class="ide-bar" hidden=ended inner_html=next_button></div>
        </div>
    }
}

/// Gives the focus to the ending card, from its top: always as the review
/// ends (`first`), later only if nothing has it.
fn focus_ending(first: bool) {
    // The review may be closed by now: then there is no card.
    let Some(card) = document().get_element_by_id(END_ID) else {
        return;
    };
    if !first && !focus_is_lost() {
        return;
    }
    if let Ok(Some(editor)) = card.closest(".ed") {
        editor.set_scroll_top(0);
    }
    if let Some(card) = card.dyn_ref::<HtmlElement>() {
        let _ = card.focus();
    }
}

/// The 3 · 7 · 30 · 90 ladder: a chip for each step, with a tick on the wait
/// the player is in now, `days` from the next review. The one day after a
/// review with a mistake is not a step, so it gets a chip of its own first.
fn ladder_html(out: &mut String, l: Lang, days: u32) {
    out.push_str("<h3>");
    html::text(out, &t(l, "review-ladder"));
    out.push_str("</h3><ul class=\"rv-steps\">");
    // Book ch. 13 (iterators): `Option` is an iterator of zero or one item,
    // so `chain` puts the extra day before the steps only when there is one.
    let retry = (!LADDER_DAYS.contains(&days)).then_some(days);
    for step in retry.into_iter().chain(LADDER_DAYS) {
        if step == days {
            out.push_str("<li class=\"ui-chip ui-good\" aria-current=\"step\">");
            out.push_str(&svg(Icon::Check));
        } else {
            out.push_str("<li class=\"ui-chip ui-off\">");
        }
        let step = Arg::Num(i64::from(step));
        html::text(out, &t_args(l, "review-ladder-step", &[("days", step)]));
        out.push_str("</li>");
    }
    out.push_str("</ul>");
}

/// A chapter button of the failed ending.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChapterButton {
    /// The chapter's index, which the button opens.
    pub index: u8,
    /// The title in the player's track.
    pub title: String,
    /// A question of this chapter was answered wrong ("Slipped here").
    pub slipped: bool,
}

/// The failed ending's chapter buttons, as the reference lists them: the
/// master's required chapters in order, each marked when the review's
/// `missed` chapters (from `ReviewDone`) include it.
pub fn failed_chapters(
    lesson: &LessonView,
    missed: &[u8],
    mine: Option<Track>,
) -> Vec<ChapterButton> {
    // Book ch. 13 (iterators): the required chapters only, in order, each
    // turned into its button.
    lesson
        .chapters
        .iter()
        .filter(|c| !c.extra)
        .map(|chapter| ChapterButton {
            index: chapter.index,
            title: pick_chapter(chapter, mine).title.clone(),
            slipped: missed.contains(&chapter.index),
        })
        .collect()
}

/// The ending card: passed (the next review and the ladder) or not ("due
/// again tomorrow" and the master's chapters, "Slipped here" on those with a
/// wrong answer). Its name is the result, so a screen reader says it when the
/// card takes the focus.
fn ending_html(l: Lang, ended: Ended, lesson: Option<&LessonView>, mine: Option<Track>) -> String {
    let mut out = String::from("<div class=\"rv-end\" id=\"");
    out.push_str(END_ID);
    out.push_str("\" role=\"group\" tabindex=\"-1\" aria-labelledby=\"rv-said\"");
    if !ended.passed {
        out.push_str(" aria-describedby=\"rv-when\"");
    }
    out.push_str("><div class=\"ui-state\"><span class=\"ui-glyph\">");
    let (mark, button) = if ended.passed {
        (Icon::Check, "ui-btn ui-main")
    } else {
        (Icon::Again, "ui-btn")
    };
    out.push_str(&svg(mark));
    out.push_str("</span><p id=\"rv-said\">");
    if ended.passed {
        let days = Arg::Num(i64::from(ended.next_due_in_days));
        html::text(&mut out, &t_args(l, "review-passed", &[("days", days)]));
        out.push_str("</p></div>");
        ladder_html(&mut out, l, ended.next_due_in_days);
    } else {
        html::text(&mut out, &t(l, "review-failed"));
        out.push_str("</p><p class=\"les-small\" id=\"rv-when\">");
        html::text(&mut out, &t(l, "review-due-tomorrow"));
        out.push_str("</p></div>");
        if let Some(lesson) = lesson {
            chapters_html(&mut out, l, &failed_chapters(lesson, &ended.missed, mine));
        }
        ladder_html(&mut out, l, ended.next_due_in_days);
    }
    out.push_str("<div class=\"rv-acts\">");
    html::open(
        &mut out,
        "button type=\"button\" data-act=\"close\"",
        button,
    );
    html::text(&mut out, &t(l, "review-finish"));
    out.push_str("</button></div></div>");
    out
}

/// The chapters to pick from, drawn as the rows of the lessons' window.
fn chapters_html(out: &mut String, l: Lang, chapters: &[ChapterButton]) {
    let slipped = t(l, "review-slipped");
    out.push_str("<ul class=\"rv-chl\">");
    for chapter in chapters {
        let n = chapter.index.to_string();
        out.push_str("<li><button type=\"button\" class=\"les-isl\" data-ch=\"");
        out.push_str(&n);
        out.push_str("\">");
        html::span(out, "les-n", &n);
        html::span(out, "les-name", &chapter.title);
        if chapter.slipped {
            out.push_str("<span class=\"ui-chip ui-bad\">");
            out.push_str(&svg(Icon::X));
            html::text(out, &slipped);
            out.push_str("</span>");
        }
        out.push_str("</button></li>");
    }
    out.push_str("</ul>");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn endings_say_what_the_server_said() {
        let passed = ending_html(
            Lang::En,
            Ended {
                passed: true,
                next_due_in_days: 7,
                missed: Vec::new(),
            },
            None,
            None,
        );
        assert!(passed.contains("You remembered everything; next review in 7 days."));
        // The four steps, and the tick on 7 days alone: the colour is not
        // the only sign.
        let (_, ladder) = passed.split_once("Review ladder").unwrap();
        let steps: Vec<&str> = ladder.split("<li ").skip(1).collect();
        assert_eq!(steps.len(), 4, "{ladder}");
        for (step, days) in steps.iter().zip(["3 days", "7 days", "30 days", "90 days"]) {
            assert!(step.contains(&format!("{days}</li>")), "{step}");
            let current = days == "7 days";
            assert_eq!(step.contains("aria-current=\"step\""), current, "{step}");
            assert_eq!(step.contains("<svg"), current, "{step}");
        }

        let failed = ending_html(
            Lang::Pt,
            Ended {
                passed: false,
                next_due_in_days: 1,
                missed: vec![1],
            },
            None,
            None,
        );
        assert!(failed.contains("Algumas coisas escaparam"));
        assert!(failed.contains("A revisão volta amanhã."));
        // The day until the retry comes first and is the only current one.
        let (_, ladder) = failed.split_once("Escada de revisões").unwrap();
        let steps: Vec<&str> = ladder.split("<li ").skip(1).collect();
        assert_eq!(steps.len(), 5, "{ladder}");
        assert!(steps[0].contains("1 dia</li>"), "{ladder}");
        assert!(steps[0].contains("aria-current=\"step\""), "{ladder}");
        assert_eq!(ladder.matches("aria-current").count(), 1, "{ladder}");
    }

    /// The card takes the focus, and its name and description are what a
    /// screen reader says then: each id must be there, on the right text.
    #[test]
    fn a_focused_ending_says_the_result() {
        let html = |passed: bool| {
            let ended = Ended {
                passed,
                next_due_in_days: 7,
                missed: Vec::new(),
            };
            ending_html(Lang::En, ended, None, None)
        };
        for (html, result) in [
            (html(true), "You remembered everything"),
            (html(false), "Some things slipped"),
        ] {
            let (card, _) = html.split_once('>').unwrap();
            assert!(card.contains(END_ID), "{card}");
            assert!(card.contains("tabindex=\"-1\""), "{card}");
            assert!(card.contains("aria-labelledby=\"rv-said\""), "{card}");
            assert!(html.contains(&format!("id=\"rv-said\">{result}")), "{html}");
        }
        let when = "id=\"rv-when\">Due again tomorrow.";
        assert!(html(false).contains(when));
        assert!(!html(true).contains("rv-when"));
    }

    fn lesson() -> LessonView {
        let chapter = |index: u8, extra: bool| lambdaria_shared::lesson::ChapterView {
            index,
            title: format!("Chapter {index}"),
            summary: Vec::new(),
            extra,
            files: Vec::new(),
            track: None,
            variants: Vec::new(),
        };
        LessonView {
            master: lambdaria_shared::content::MasterId::new("rtt").unwrap(),
            title: "RTT".to_string(),
            track_titles: Default::default(),
            npc: "Ada".to_string(),
            npc_look: None,
            hello: Vec::new(),
            after: String::new(),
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

    #[test]
    fn failed_ending_lists_chapters() {
        let lesson = lesson();
        let button = |index: u8, slipped: bool| ChapterButton {
            index,
            title: format!("Chapter {index}"),
            slipped,
        };
        // The required chapters in order (never the extra one), the
        // missed ones marked.
        assert_eq!(
            failed_chapters(&lesson, &[1, 3], None),
            [button(1, true), button(2, false), button(3, true)]
        );
        // An older server says nothing missed: no marks.
        assert_eq!(
            failed_chapters(&lesson, &[], None),
            [button(1, false), button(2, false), button(3, false)]
        );

        let ended = |missed: Vec<u8>| Ended {
            passed: false,
            next_due_in_days: 1,
            missed,
        };
        let html = ending_html(Lang::En, ended(vec![2]), Some(&lesson), None);
        assert_eq!(html.matches("data-ch=").count(), 3);
        assert_eq!(html.matches("Slipped here").count(), 1);
        let (_, second) = html.split_once("data-ch=\"2\"").unwrap();
        let (second, _) = second.split_once("</button>").unwrap();
        assert!(second.contains("Slipped here"), "{second}");
        let html = ending_html(Lang::Pt, ended(vec![1, 3]), Some(&lesson), None);
        assert_eq!(html.matches("Errou aqui").count(), 2);
        // The passed ending has no chapters.
        let passed = Ended {
            passed: true,
            next_due_in_days: 7,
            missed: Vec::new(),
        };
        assert!(!ending_html(Lang::En, passed, Some(&lesson), None).contains("data-ch"));
    }
}
