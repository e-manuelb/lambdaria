//! A spaced review inside the IDE frame (M3 Task 18), as the approved
//! reference `m3-backpack-review` draws it (`backpack.html?screen=review`):
//! no explorer, tabs, terminal or notes; the IDE's question card where the
//! editor goes (the master who asks, "Spaced review" and "Question i of
//! 3"); the main button at the bottom. Then one of its two endings:
//! passed, with the next review and the 3 · 7 · 30 · 90 ladder, or not,
//! with the master's chapters to pick from and "due again tomorrow".
//!
//! The server is the judge: the questions, every result and the ending
//! come from its frames, through the same `ChapterPlay` the chapters use.

use std::rc::Rc;

use lambdaria_shared::content::Track;
use lambdaria_shared::lesson::LessonView;
use lambdaria_shared::protocol::{ClientMsg, Look};
use lambdaria_shared::review::LADDER_DAYS;
use lambdaria_shared::study::{Pick, QuestionView, StudyRefusal};
use leptos::prelude::*;

use crate::content::pick_chapter;
use crate::i18n::{Arg, Lang, t, t_args};
use crate::question_report::Seen;
use crate::study::chapter::{ChapterPlay, Ended};
use crate::ui::catalog::{Drawer, Load};
use crate::ui::icon::{Icon, svg};
use crate::ui::ide::question::{self, QuizHead};
use crate::ui::ide::{NEXT_ICON, clicked, clicked_n, html, icon, judge, keep_snippet};
use crate::ui::pixel;
use crate::ui::question::{QuestionDesk, spot_html};

/// A calendar: "due again tomorrow".
const CAL_ICON: &str = r#"<rect x="4" y="5.5" width="16" height="14.5" rx="2"/><path d="M4 10h16M8.5 3.5v4M15.5 3.5v4"/><path d="M12 13.5v3h2.5"/>"#;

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

    let header = {
        let mut out = svg(Icon::Book);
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
            role="dialog" aria-modal="true" aria-labelledby="ide-t" on:click=on_act
            on:keydown=move |ev| {
                if question::quiz_key(&ev) {
                    answer();
                }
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

/// The 3 · 7 · 30 · 90 ladder, with the step of `days` as the current one
/// and the ones below it as passed.
fn ladder_html(out: &mut String, l: Lang, days: u32) {
    let current = LADDER_DAYS.iter().position(|d| *d == days);
    out.push_str("<div class=\"ladder\"><h5>");
    html::text(out, &t(l, "review-ladder"));
    out.push_str("</h5><div class=\"lsteps\">");
    let arrow = pixel::here_arrow().replacen("class=\"pxi\"", "class=\"pxi here\"", 1);
    for (k, step) in LADDER_DAYS.iter().enumerate() {
        // Book ch. 6 (match on a tuple): where step `k` stands against the
        // current one.
        let class = match current.map(|c| k.cmp(&c)) {
            Some(std::cmp::Ordering::Less) => "lstep past",
            Some(std::cmp::Ordering::Equal) => "lstep cur\" aria-current=\"step",
            _ => "lstep",
        };
        out.push_str("<div class=\"");
        out.push_str(class);
        out.push_str("\">");
        out.push_str(&arrow);
        out.push_str("<i aria-hidden=\"true\"></i>");
        html::span(
            out,
            "",
            &t_args(
                l,
                "review-ladder-step",
                &[("days", Arg::Num(i64::from(*step)))],
            ),
        );
        out.push_str("</div>");
    }
    out.push_str("</div></div>");
}

/// A chapter button of the failed ending.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChapterButton {
    /// The chapter's index, which the button opens.
    pub index: u8,
    /// "<n>. <title>", the title in the player's track.
    pub label: String,
    /// A question of this chapter was answered wrong ("Slipped here").
    pub slipped: bool,
}

/// The failed ending's chapter buttons, as the reference lists them: the
/// master's required chapters in order, each marked when the review's
/// `missed` chapters (from `ReviewDone`) include it.
pub fn failed_chapters(
    l: Lang,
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
        .map(|chapter| {
            let shown = pick_chapter(chapter, mine);
            ChapterButton {
                index: chapter.index,
                label: t_args(
                    l,
                    "dialogue-chapter-item",
                    &[
                        ("n", Arg::Num(i64::from(chapter.index))),
                        ("title", Arg::Text(&shown.title)),
                    ],
                ),
                slipped: missed.contains(&chapter.index),
            }
        })
        .collect()
}

/// The ending card: passed (the next review and the ladder) or not (the
/// master's chapters, "Slipped here" on those with a wrong answer, and
/// "due again tomorrow").
fn ending_html(l: Lang, ended: Ended, lesson: Option<&LessonView>, mine: Option<Track>) -> String {
    let mut out = String::from("<div class=\"qz end\" role=\"status\"><div class=\"end-top\">");
    out.push_str(&pixel::ending(ended.passed));
    out.push_str("<h4>");
    if ended.passed {
        let days = i64::from(ended.next_due_in_days);
        html::text(
            &mut out,
            &t_args(l, "review-passed", &[("days", Arg::Num(days))]),
        );
        out.push_str("</h4></div>");
        ladder_html(&mut out, l, ended.next_due_in_days);
        out.push_str("<div class=\"end-acts\"><button class=\"btn primary\" type=\"button\" data-act=\"close\">");
        html::text(&mut out, &t(l, "dialog-close"));
        out.push_str("</button></div></div>");
        return out;
    }
    html::text(&mut out, &t(l, "review-failed"));
    out.push_str("</h4></div>");
    if let Some(lesson) = lesson {
        out.push_str("<ul class=\"chl\">");
        let slipped = t(l, "review-slipped");
        for button in failed_chapters(l, lesson, &ended.missed, mine) {
            out.push_str("<li><button type=\"button\"");
            if button.slipped {
                out.push_str(" class=\"slipped\"");
            }
            out.push_str(" data-ch=\"");
            out.push_str(&button.index.to_string());
            out.push_str("\"><span class=\"ct\">");
            html::text(&mut out, &button.label);
            out.push_str("</span>");
            if button.slipped {
                out.push_str("<span class=\"slip\">");
                icon(&mut out, judge::WARN_ICON);
                html::text(&mut out, &slipped);
                out.push_str("</span>");
            }
            out.push_str("<span class=\"st\">");
            icon(&mut out, NEXT_ICON);
            out.push_str("</span></button></li>");
        }
        out.push_str("</ul>");
    }
    out.push_str("<p class=\"tomorrow\">");
    icon(&mut out, CAL_ICON);
    html::text(&mut out, &t(l, "review-due-tomorrow"));
    out.push_str("</p><div class=\"end-acts\"><button class=\"btn ghost\" type=\"button\" data-act=\"close\">");
    html::text(&mut out, &t(l, "dialogue-later"));
    out.push_str("</button></div></div>");
    out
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
        // 3 days is behind, 7 is the current step, 30 and 90 ahead.
        assert!(passed.contains("lstep past"));
        assert_eq!(passed.matches("aria-current=\"step\"").count(), 1);
        assert!(passed.contains("Review ladder"));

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
        assert!(!failed.contains("ladder"));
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
            label: format!("{index}. Chapter {index}"),
            slipped,
        };
        // The required chapters in order (never the extra one), the
        // missed ones marked.
        assert_eq!(
            failed_chapters(Lang::En, &lesson, &[1, 3], None),
            [button(1, true), button(2, false), button(3, true)]
        );
        // An older server says nothing missed: no marks.
        assert_eq!(
            failed_chapters(Lang::Pt, &lesson, &[], None),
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
        assert!(html.contains("class=\"slipped\" data-ch=\"2\""));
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
