//! The judged steps of a chapter (M3 Task 17, redrawn in M4.6 Task 14): the
//! trap ("find the line"), the incident's question and the questions of a
//! chapter or a review, with the server's results.
//!
//! Everything shown here comes from the server: the views
//! (`SlotOpened`, `QuestionAsked`) and the results (`SlotResult`,
//! `QuestionResult`), kept by [`ChapterPlay`]. Nothing here knows a right
//! answer. The HTML is written as strings (see `html.rs`), every lesson
//! text escaped; plain Rust, tested on the host.

use lambdaria_shared::lesson::PanelView;
use lambdaria_shared::study::{Nature, Pick, QuestionView, SlotView};

use super::editor::{BLANK, Blank, Marks, fill_of, lay_out, lines_html, lines_html_with};
use super::html;
use super::{FileData, NextLabel, button, icon};
use crate::i18n::{Arg, Lang, t, t_args};
use crate::study::chapter::{ChapterPlay, QuizPlay, SlotPlay, Verdict};
use crate::ui::icon::{Icon, svg};
// Book ch. 7 (`use … as`): two types called `Verdict`, the server's word and
// how an option shows it, so this one gets another name here.
use crate::ui::parts::Verdict as Shown;

pub const WARN_ICON: &str = r#"<path d="M12 3.8 21.2 19.5H2.8z"/><path d="M12 9.5v4.8"/><circle cx="12" cy="16.9" r=".9" fill="currentColor" stroke="none"/>"#;
pub const INFO_ICON: &str = concat!(
    r#"<circle cx="12" cy="12" r="8.5"/><path d="M12 11v5.5"/>"#,
    r#"<circle cx="12" cy="7.8" r=".9" fill="currentColor" stroke="none"/>"#
);

/// The option letters, as the reference labels them.
const LETTERS: &str = "ABCDEFGH";

/// Shows a trap or an incident as the server sent it: its code (or log)
/// in the editor, its notes and its panels, through the IDE's own file
/// view.
pub fn fill_slot(file: &mut FileData, view: &SlotView) {
    // Book ch. 6 (`match` binding fields): each kind of view fills the
    // parts of the file it has.
    let (code, lang, notes, panels, name): (&str, &str, _, &Vec<PanelView>, _) = match view {
        SlotView::Trap {
            code,
            lang,
            panels,
            name,
            ..
        } => (code, lang, Default::default(), panels, name),
        SlotView::Incident {
            log,
            notes,
            panels,
            name,
            ..
        } => (log, "log", notes.clone(), panels, name),
    };
    // Book ch. 6 (`if let`): a track variant that names its own file
    // (ADR 035) renames the tab; without one, the lesson file's name stays.
    if let Some(name) = name {
        file.name = name.clone();
    }
    file.lines = lay_out(code, lang);
    file.lang = lang.to_string();
    file.notes = notes;
    if !panels.is_empty() {
        file.panels = panels.clone();
    }
}

/// A banner: an icon, a bold lead and a text with its `code` styled
/// (`class` is `err`, `ok` or `info`).
pub fn banner(out: &mut String, class: &str, paths: &str, lead: &str, text: &str) {
    out.push_str("<div class=\"banner ");
    out.push_str(class);
    out.push_str("\" role=\"status\">");
    icon(out, paths);
    out.push_str("<span>");
    if !lead.is_empty() {
        out.push_str("<b>");
        html::text(out, lead);
        out.push_str("</b> ");
    }
    html::rich(out, text);
    out.push_str("</span></div>");
}

/// The "Connection lost. Reconnecting…" banner (options are off while it
/// shows).
pub fn lost_banner(out: &mut String, l: Lang) {
    out.push_str("<div class=\"banner err lost\" role=\"status\">");
    out.push_str(&svg(Icon::Offline));
    html::span(out, "", &t(l, "connection-lost"));
    out.push_str("</div>");
}

/// "Hint: …" or "Why: …", or nothing without a text.
fn explained(l: Lang, key: &str, text: Option<&str>) -> String {
    text.map(|text| t_args(l, key, &[("text", Arg::Text(text))]))
        .unwrap_or_default()
}

/// The strip above a trap's code: what to find, and then the result, which
/// takes its place on a small screen. It stands outside the box that scrolls,
/// so however long a hint is, it never covers a line.
pub fn trap_ask(out: &mut String, l: Lang, slot: &SlotPlay) {
    let Some(SlotView::Trap { nature, .. }) = &slot.view else {
        return;
    };
    let ask = match nature {
        None => "trap-find-bug",
        Some(Nature::Practice) => "trap-find-practice",
        Some(Nature::Security) => "trap-find-security",
    };
    let verdict = slot.verdict.as_ref();
    out.push_str(if verdict.is_some() {
        "<div class=\"ask prompt has-res\">"
    } else {
        "<div class=\"ask prompt\">"
    });
    out.push_str(&svg(Icon::Search));
    out.push_str("<span class=\"tx\"><b>");
    html::text(out, &t(l, ask));
    out.push_str("</b> ");
    html::text(out, &t(l, "quiz-pick-line"));
    out.push_str("</span></div>");
    if let Some(verdict) = verdict {
        // The result: shown on a small screen (the terminal has it on a
        // larger one, as the reference does).
        out.push_str(if verdict.right {
            "<div class=\"ask ok res\" role=\"status\""
        } else {
            "<div class=\"ask err res\" role=\"status\""
        });
        out.push_str(old_result(slot));
        out.push_str(&result_icon(verdict.right));
        out.push_str("<span class=\"tx\"><b>");
        let (lead, more) = trap_texts(l, verdict);
        html::text(out, &lead);
        out.push_str("</b> ");
        html::text(out, &more);
        out.push_str("</span></div>");
    }
}

/// The trap's code, its lines clickable while the player may pick. A wrong
/// line shows red, the right one green.
pub fn trap_html(out: &mut String, file: &FileData, slot: &SlotPlay, can_pick: bool) {
    let verdict = slot.verdict.as_ref();
    out.push_str(if can_pick {
        "<div class=\"edi pick\">"
    } else {
        "<div class=\"edi\">"
    });
    let marks = Marks {
        bad: verdict
            .filter(|v| !v.right)
            .and_then(|v| picked_line(v.pick)),
        good: verdict.filter(|v| v.right).and_then(|v| v.line),
        pick: can_pick,
        ..Marks::default()
    };
    out.push_str(&lines_html(&file.lines, &file.notes, marks));
    out.push_str("</div>");
}

/// The line of a line pick.
fn picked_line(pick: Pick) -> Option<u16> {
    match pick {
        Pick::Line(line) => Some(line),
        Pick::Option(_) => None,
    }
}

/// "Line 4: not this one." and the hint, or "Found it! Line 3." and why.
fn trap_texts(l: Lang, verdict: &Verdict) -> (String, String) {
    if verdict.right {
        let line = verdict.line.unwrap_or_default();
        (
            t_args(l, "trap-right", &[("n", Arg::Num(i64::from(line)))]),
            explained(l, "ide-why", verdict.text.as_deref()),
        )
    } else {
        let line = picked_line(verdict.pick).unwrap_or_default();
        (
            t_args(l, "trap-wrong", &[("n", Arg::Num(i64::from(line)))]),
            explained(l, "ide-hint", verdict.text.as_deref()),
        )
    }
}

/// The trap's terminal on a wide screen: the check of the picked line and
/// its result.
pub fn trap_term(l: Lang, name: &str, slot: Option<&SlotPlay>) -> String {
    let mut out = String::new();
    let Some(verdict) = slot.and_then(|s| s.verdict.as_ref()) else {
        out.push_str("<div><span class=\"pr\">$ </span><span class=\"tcur\"></span></div>");
        return out;
    };
    let line = picked_line(verdict.pick).unwrap_or_default();
    out.push_str("<div class=\"cm\"><span class=\"pr\">$ </span>");
    let check = t_args(
        l,
        "trap-check",
        &[("file", Arg::Text(name)), ("n", Arg::Num(i64::from(line)))],
    );
    html::text(&mut out, &check);
    out.push_str("</div>");
    let (lead, more) = trap_texts(l, verdict);
    let (lead_class, more_class, mark) = if verdict.right {
        ("good", "why", "✓ ")
    } else {
        ("bad", "hint", "✗ ")
    };
    out.push_str("<div class=\"");
    out.push_str(lead_class);
    out.push('"');
    out.push_str(slot.map_or(">", old_result));
    out.push_str(mark);
    html::text(&mut out, &lead);
    out.push_str("</div>");
    if !more.is_empty() {
        html::open(&mut out, "div", more_class);
        html::text(&mut out, &more);
        html::close(&mut out, "div");
    }
    out
}

/// The end of the tag around a trap's result: busy while a new pick is on its
/// way. The same wrong line gives the same words, and a page part is written
/// again only when its HTML changes: without this step in between, a screen
/// reader would say nothing the second time.
fn old_result(slot: &SlotPlay) -> &'static str {
    if slot.waiting() {
        " aria-busy=\"true\">"
    } else {
        ">"
    }
}

/// The mark of a result; its words always stand beside it.
fn result_icon(right: bool) -> String {
    svg(if right { Icon::Check } else { Icon::X })
}

/// How an option judged by the server shows, with the same words as its
/// result: the mark and the colour never say it alone.
fn shown_as(l: Lang, verdict: &Verdict) -> (Shown, String) {
    if verdict.right {
        (Shown::Right, t(l, "answer-right"))
    } else {
        (Shown::Wrong, t(l, "answer-wrong"))
    }
}

/// What an option shows: its letter, its text and, once judged, the mark.
/// `code` is for the options of a `complete` question, which are code: a
/// backtick is code too there. Any other styles its `code` like a lesson.
/// The `ui-` classes are the shared look; `ide.css` adds to it through the
/// `opt-` ones.
fn option_face(
    out: &mut String,
    letter: char,
    text: &str,
    code: bool,
    mark: Option<(Shown, String)>,
) {
    out.push_str("<span class=\"ui-key opt-key\">");
    out.push(letter);
    out.push_str("</span>");
    if code {
        html::span(out, "ui-answer opt-code", text);
    } else {
        html::rich_in(out, "span", "ui-answer", text);
    }
    // Book ch. 6 (`if let`) and ch. 19 (patterns): the pair comes apart into
    // two names, and an option without a mark skips this.
    if let Some((shown, words)) = mark {
        out.push_str(match shown {
            Shown::Right => "<span class=\"ui-glyph opt-mark ok\" aria-hidden=\"true\">",
            Shown::Wrong => "<span class=\"ui-glyph opt-mark err\" aria-hidden=\"true\">",
        });
        out.push_str(&svg(shown.icon()));
        out.push_str("</span>");
        html::span(out, "ui-hidden", &words);
    }
}

/// The options of an incident, in the order shown: a tap on one answers.
/// The picked one shows the server's result. While nothing can be picked
/// they are `aria-disabled` and not `disabled`, so the one just pressed
/// keeps the keyboard's focus.
fn incident_options(
    out: &mut String,
    l: Lang,
    options: &[String],
    verdict: Option<&Verdict>,
    enabled: bool,
) {
    out.push_str("<div class=\"opts\" role=\"group\">");
    // Book ch. 13 (iterators): `zip` pairs each option with its letter,
    // and `enumerate` gives the index the server reads in the pick.
    for (i, (option, letter)) in options.iter().zip(LETTERS.chars()).enumerate() {
        let mark = verdict
            .filter(|v| v.pick == Pick::Option(i as u8))
            .map(|v| shown_as(l, v));
        out.push_str(match mark {
            Some((Shown::Right, _)) => "<button type=\"button\" class=\"ui-face opt right\"",
            Some((Shown::Wrong, _)) => "<button type=\"button\" class=\"ui-face opt wrong\"",
            None => "<button type=\"button\" class=\"ui-face opt\"",
        });
        out.push_str(&format!(" data-opt=\"{i}\""));
        if !enabled {
            out.push_str(" aria-disabled=\"true\"");
        }
        out.push('>');
        option_face(out, letter, option, false, mark);
        out.push_str("</button>");
    }
    out.push_str("</div>");
}

/// The options of a question: radio buttons, so the arrows move between
/// them and choosing sends nothing ("Answer" does). Once the server judged
/// it, only the option it judged is left. `named` is the id of the text that
/// names the group.
fn answers_html(
    out: &mut String,
    l: Lang,
    options: &[String],
    quiz: &QuizPlay,
    enabled: bool,
    code: bool,
    named: &str,
) {
    out.push_str("<div class=\"opts\" role=\"radiogroup\" aria-labelledby=\"");
    out.push_str(named);
    out.push_str("\">");
    let verdict = quiz.verdict.as_ref();
    for (i, (option, letter)) in options.iter().zip(LETTERS.chars()).enumerate() {
        let i = i as u8;
        if verdict.is_some_and(|v| v.pick != Pick::Option(i)) {
            continue;
        }
        let mark = verdict.map(|v| shown_as(l, v));
        out.push_str("<label class=\"");
        out.push_str(mark.as_ref().map_or("ui-opt", |(shown, _)| shown.class()));
        out.push_str(&format!(
            "\"><input type=\"radio\" name=\"quiz-opt\" data-opt=\"{i}\""
        ));
        if quiz.chosen() == Some(i) {
            out.push_str(" checked");
        }
        if !enabled {
            out.push_str(" disabled");
        }
        out.push_str("><span class=\"ui-face\">");
        option_face(out, letter, option, code, mark);
        out.push_str("</span></label>");
    }
    out.push_str("</div>");
}

/// The result under a question: "Not yet." with the hint or the why, or
/// "Right!" with the why.
fn result_html(out: &mut String, l: Lang, verdict: &Verdict, wrong_key: &str) {
    let (class, lead, key) = if verdict.right {
        ("res ok", "answer-right", "ide-why")
    } else {
        ("res err", "answer-wrong", wrong_key)
    };
    // `role="status"`: a screen reader says it as soon as it is there.
    out.push_str("<div class=\"");
    out.push_str(class);
    out.push_str("\" role=\"status\">");
    out.push_str(&result_icon(verdict.right));
    out.push_str("<div><b>");
    html::text(out, &t(l, lead));
    out.push_str("</b>");
    let why = explained(l, key, verdict.text.as_deref());
    if !why.is_empty() {
        html::rich_in(out, "p", "", &why);
    }
    out.push_str("</div></div>");
}

/// The incident's question card, under its log. A wrong option shows the
/// hint and may be tried again (the same options); the right one shows why.
pub fn incident_html(out: &mut String, l: Lang, slot: &SlotPlay, can_pick: bool) {
    let Some(SlotView::Incident { q, options, .. }) = &slot.view else {
        return;
    };
    out.push_str("<div class=\"qz boxed\"><p class=\"chips\">");
    html::span(out, "ui-chip", &t(l, "incident-question"));
    out.push_str("</p>");
    html::rich_in(out, "h4", "", q);
    let verdict = slot.verdict.as_ref();
    incident_options(out, l, options, verdict, can_pick && !slot.solved());
    if let Some(verdict) = verdict {
        result_html(out, l, verdict, "ide-hint");
    }
    out.push_str("</div>");
}

/// The chips beside the master who asks: "Spaced review" (in a review),
/// "Question i of n" and, while a question missed once is answered, "Try
/// again".
pub fn quiz_chips(l: Lang, quiz: &QuizPlay, review: bool) -> String {
    let mut out = String::new();
    if review {
        html::span(&mut out, "ui-chip", &t(l, "review-kind"));
    }
    if let Some(asked) = &quiz.asked {
        let of = t_args(
            l,
            "quiz-question-of",
            &[
                ("i", Arg::Num(i64::from(asked.n))),
                ("n", Arg::Num(i64::from(asked.of))),
            ],
        );
        // The card and its options take their name from this id.
        out.push_str("<span class=\"ui-chip\" id=\"quiz-at\">");
        html::text(&mut out, &of);
        out.push_str("</span>");
    }
    // Once the result is in, it is the last word: the chip goes.
    if quiz.retry && quiz.verdict.is_none() {
        out.push_str("<span class=\"ui-chip ui-off\">");
        out.push_str(&svg(Icon::Again));
        html::text(&mut out, &t(l, "quiz-try-again"));
        out.push_str("</span>");
    }
    out
}

/// What the main button does on a question.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QuizAction {
    /// "Next", locked: nothing asked yet, or a line to tap.
    Locked,
    /// "Answer": `ready` once an option is marked, `busy` while the answer
    /// is on its way.
    Answer { ready: bool, busy: bool },
    /// "Answer again", after a wrong answer.
    Again,
    /// The next question, or the end after the last one.
    Next(NextLabel),
}

/// The main button's part in the question going on. It only follows the
/// server's word: without a verdict there is no way on.
pub fn quiz_action(play: &ChapterPlay) -> QuizAction {
    if play.quiz_done() {
        return QuizAction::Next(if play.quiz_last() {
            NextLabel::Finish
        } else {
            NextLabel::NextQuestion
        });
    }
    let quiz = &play.quiz;
    if quiz.verdict.is_some() {
        return QuizAction::Again;
    }
    match quiz.asked.as_ref().map(|asked| &asked.view) {
        Some(QuestionView::Choice { .. } | QuestionView::Complete { .. }) => QuizAction::Answer {
            ready: quiz.chosen().is_some() && !play.is_lost(),
            busy: quiz.waiting(),
        },
        Some(QuestionView::Bug { .. }) | None => QuizAction::Locked,
    }
}

/// Writes the main button of a question: "Answer", "Answer again", then the
/// way on (`finish` is the key of the last one's text).
pub fn quiz_button(out: &mut String, l: Lang, action: QuizAction, finish: &str) {
    // Book ch. 6 (`match`): every action has its own button, and a new one
    // does not compile until it has one here.
    match action {
        QuizAction::Locked => {
            let hint = t(l, "ide-next-locked");
            let lock = svg(Icon::Lock);
            button(out, "ui-btn", "", &lock, &t(l, "ide-next"), "", Some(&hint));
        }
        // Busy: not `disabled`, which would drop the keyboard's focus.
        QuizAction::Answer { busy: true, .. } => {
            out.push_str(
                "<button type=\"button\" class=\"ui-btn ui-main\" aria-disabled=\"true\" \
                 aria-busy=\"true\">",
            );
            html::span(out, "", &t(l, "quiz-answer"));
            out.push_str("<span class=\"ui-load\" aria-hidden=\"true\"><i></i><i></i><i></i></span></button>");
        }
        QuizAction::Answer { ready: true, .. } => {
            let text = t(l, "quiz-answer");
            button(out, "ui-btn ui-main", "answer", "", &text, "", None);
        }
        QuizAction::Answer { ready: false, .. } => {
            out.push_str("<button type=\"button\" class=\"ui-btn ui-main\" disabled>");
            html::text(out, &t(l, "quiz-answer"));
            out.push_str("</button>");
        }
        QuizAction::Again => {
            let (again, text) = (svg(Icon::Again), t(l, "quiz-answer-again"));
            button(out, "ui-btn ui-main", "again", &again, &text, "", None);
        }
        QuizAction::Next(label) => {
            let key = match label {
                NextLabel::Finish => finish,
                other => other.key(),
            };
            let (text, arrow) = (t(l, key), svg(Icon::Next));
            button(out, "ui-btn ui-main", "next", "", &text, &arrow, None);
        }
    }
}

/// A question of a chapter or of a spaced review, as the server asked it,
/// and its result. The options only mark an answer: the main button of the
/// frame sends it ([`quiz_button`]).
pub fn quiz_html(out: &mut String, l: Lang, play: &ChapterPlay) {
    let quiz: &QuizPlay = &play.quiz;
    if play.is_lost() {
        lost_banner(out, l);
    }
    let Some(asked) = &quiz.asked else {
        // Waiting for the first question.
        if !play.is_lost() {
            html::span(out, "wait", &t(l, "lessons-loading"));
        }
        return;
    };
    // `tabindex="-1"`: a new question takes the focus here (`question.rs`), so a
    // screen reader reads it from the start.
    out.push_str(
        "<div class=\"qz\" id=\"quiz-card\" role=\"group\" tabindex=\"-1\" \
         aria-labelledby=\"quiz-at\">",
    );
    let verdict = quiz.verdict.as_ref();
    let can_pick = quiz.can_pick() && !play.is_lost();
    // Book ch. 6 (`match` on the question's kind): each kind draws its own
    // way to answer; the options come in the server's order.
    match &asked.view {
        QuestionView::Choice {
            q,
            options,
            snippet,
            lang,
        } => {
            let named = question_text(out, q.as_deref());
            snippet_html(out, l, snippet.as_deref(), lang.as_deref());
            answers_html(out, l, options, quiz, can_pick, false, named);
        }
        QuestionView::Bug { q, code, lang, .. } => {
            question_text(out, q.as_deref());
            html::rich_in(out, "p", "sub", &t(l, "quiz-pick-line"));
            out.push_str(if can_pick {
                "<div class=\"qcode pick\">"
            } else {
                "<div class=\"qcode\">"
            });
            let lines = lay_out(code, lang.as_deref().unwrap_or("text"));
            let marks = Marks {
                bad: verdict
                    .filter(|v| !v.right)
                    .and_then(|v| picked_line(v.pick)),
                good: verdict
                    .filter(|v| v.right)
                    .and_then(|v| picked_line(v.pick)),
                pick: can_pick,
                ..Marks::default()
            };
            out.push_str(&lines_html(&lines, &Default::default(), marks));
            out.push_str("</div>");
        }
        QuestionView::Complete {
            q,
            code,
            lang,
            options,
        } => {
            let named = question_text(out, q.as_deref());
            let lines = lay_out(code, lang.as_deref().unwrap_or("text"));
            let (blank, good) = complete_blank(code, verdict);
            let marks = Marks {
                good,
                ..Marks::default()
            };
            out.push_str("<div class=\"qcode\">");
            out.push_str(&lines_html_with(
                &lines,
                &Default::default(),
                marks,
                blank,
                &t(l, "quiz-blank"),
            ));
            out.push_str("</div>");
            html::rich_in(out, "p", "sub", &t(l, "quiz-pick-option"));
            answers_html(out, l, options, quiz, can_pick, true, named);
        }
    }
    match verdict {
        Some(verdict) => result_html(out, l, verdict, "ide-why"),
        None => foot_html(out, l, &asked.view),
    }
    out.push_str("</div>");
}

/// The line under a question of a lesson or a review: how to answer, and
/// that a miss costs no health. The boss's questions do cost it, so the
/// battle never shows this.
fn foot_html(out: &mut String, l: Lang, view: &QuestionView) {
    out.push_str("<p class=\"foot\">");
    // A `bug` question is answered with a tap on its line.
    if !matches!(view, QuestionView::Bug { .. }) {
        html::text(out, &t(l, "quiz-confirm"));
        out.push(' ');
    }
    html::text(out, &t(l, "quiz-no-health"));
    out.push_str("</p>");
}

/// Writes the question's text, if it has one. Returns the id of what names
/// the question: that text, or "Question i of n".
fn question_text(out: &mut String, q: Option<&str>) -> &'static str {
    let Some(q) = q else {
        return "quiz-at";
    };
    out.push_str("<h4 id=\"quiz-q\">");
    html::rich(out, q);
    out.push_str("</h4>");
    "quiz-q"
}

/// The code a choice question is about, between the question and its
/// options; nothing when the question has none. It is only read: no line of
/// it can be picked. A long one scrolls inside its block, so the block takes
/// the focus (`tabindex`) for the arrow keys to scroll it. The boss's
/// question card (`battle.rs`) draws it with this too.
pub fn snippet_html(out: &mut String, l: Lang, snippet: Option<&str>, lang: Option<&str>) {
    // Book ch. 6 (Option): `filter` turns a blank text into "no code", so
    // `let else` leaves both cases in one place.
    let Some(code) = snippet.filter(|code| !code.trim().is_empty()) else {
        return;
    };
    out.push_str("<div class=\"qcode snip\" tabindex=\"0\" role=\"group\" aria-label=\"");
    html::text(out, &t(l, "quiz-snippet"));
    out.push_str("\">");
    let lines = lay_out(code, lang.unwrap_or("text"));
    out.push_str(&lines_html(&lines, &Default::default(), Marks::default()));
    out.push_str("</div>");
}

/// How a `complete` question's blank shows: open until a right answer,
/// then filled with what the server's filled line says, on a green line.
pub fn complete_blank<'a>(code: &str, verdict: Option<&'a Verdict>) -> (Blank<'a>, Option<u16>) {
    let filled = verdict
        .filter(|v| v.right)
        .and_then(|v| v.filled.as_deref());
    let Some(filled) = filled else {
        return (Blank::Open, None);
    };
    // Book ch. 13 (iterators): `position` finds the line with the blank.
    let at = code.lines().position(|line| line.contains(BLANK));
    let fill = at
        .and_then(|i| code.lines().nth(i))
        .and_then(|line| fill_of(line.trim_start(), filled.trim_start()));
    let good = at.and_then(|i| u16::try_from(i + 1).ok());
    match fill {
        Some(fill) => (Blank::Filled(fill), good),
        // The filled line does not line up with the code: show it whole.
        None => (Blank::Filled(filled.trim()), good),
    }
}

#[cfg(test)]
mod tests {
    use lambdaria_shared::content::{MasterId, QuestionId, SlotId};
    use lambdaria_shared::lesson::FileRoleView;
    use lambdaria_shared::protocol::ServerMsg;

    use super::*;

    fn trap_file() -> FileData {
        FileData {
            name: "Wait.java".to_string(),
            role: FileRoleView::Trap,
            lang: "java".to_string(),
            lines: Vec::new(),
            notes: Default::default(),
            command: None,
            output: None,
            panels: Vec::new(),
            notice: None,
            slot: Some(SlotId::new("c1-trap-1").unwrap()),
        }
    }

    fn verdict(pick: Pick, right: bool, text: &str, line: Option<u16>) -> Verdict {
        Verdict {
            pick,
            right,
            text: Some(text.to_string()),
            line,
            filled: None,
        }
    }

    #[test]
    fn trap_shows_server_code_and_results() {
        let mut file = trap_file();
        let view = SlotView::Trap {
            code: "int a = 1;\nint <b> = 2;".to_string(),
            lang: "java".to_string(),
            nature: Some(Nature::Security),
            panels: Vec::new(),
            name: None,
        };
        fill_slot(&mut file, &view);
        assert_eq!(file.lines.len(), 2);
        assert_eq!(file.name, "Wait.java", "no name: the file's own");
        let mut slot = SlotPlay::default();
        slot.view = Some(view);
        let shown = |slot: &SlotPlay, can_pick| {
            let (mut ask, mut code) = (String::new(), String::new());
            trap_ask(&mut ask, Lang::En, slot);
            trap_html(&mut code, &file, slot, can_pick);
            (ask, code)
        };
        let (ask, out) = shown(&slot, true);
        assert!(ask.contains("Find the line with the security flaw"));
        assert!(!ask.contains("role=\"status\""), "no result yet");
        assert!(!out.contains("class=\"ask"), "only code in what scrolls");
        assert!(out.contains("<div class=\"edi pick\">"));
        assert!(out.contains("&lt;b&gt;"), "server text is escaped");
        assert!(!out.contains(" bad") && !out.contains(" good"));

        slot.verdict = Some(verdict(Pick::Line(1), false, "Look again", None));
        let (ask, out) = shown(&slot, true);
        // Wrong: its lines can be picked again.
        assert!(out.contains("class=\"l bad\" data-n=\"1\" tabindex=\"0\""));
        assert!(ask.contains("Line 1: not this one."));
        assert!(ask.contains("Hint: Look again"));
        let term = trap_term(Lang::En, "Wait.java", Some(&slot));
        assert!(term.contains("./check Wait.java --line 1"));
        assert!(term.contains("✗ Line 1: not this one."));

        slot.verdict = Some(verdict(Pick::Line(2), true, "Because", Some(2)));
        let (ask, out) = shown(&slot, false);
        assert!(out.contains("class=\"l good\" data-n=\"2\""));
        assert!(ask.contains("Found it! Line 2."));
        assert!(out.contains("<div class=\"edi\">"), "no more picking");
        assert!(!out.contains("tabindex"));
    }

    /// The same wrong line twice gives the same words, so the HTML has to
    /// change in between, or nothing is written and nothing is read aloud.
    #[test]
    fn the_same_wrong_line_is_told_again() {
        let id = SlotId::new("c1-trap-1").unwrap();
        let mut play = asked(1, choice(&["a"], None));
        play.on_server(&ServerMsg::SlotOpened {
            slot: id.clone(),
            view: SlotView::Trap {
                code: "a();\nb();".to_string(),
                lang: "java".to_string(),
                nature: None,
                panels: Vec::new(),
                name: None,
            },
        });
        let wrong = ServerMsg::SlotResult {
            slot: id.clone(),
            right: false,
            text: Some("Look again".to_string()),
            line: None,
        };
        let shown = |play: &ChapterPlay| {
            let slot = play.slot(&id).unwrap();
            let mut ask = String::new();
            trap_ask(&mut ask, Lang::En, slot);
            (ask, trap_term(Lang::En, "Wait.java", Some(slot)))
        };
        assert!(play.pick_line(&id, 1).is_some());
        play.on_server(&wrong);
        let first = shown(&play);
        assert!(!first.0.contains("aria-busy") && !first.1.contains("aria-busy"));

        assert!(play.pick_line(&id, 1).is_some());
        let between = shown(&play);
        assert!(between.0.contains("role=\"status\" aria-busy=\"true\">"));
        assert!(between.1.contains("<div class=\"bad\" aria-busy=\"true\">"));

        play.on_server(&wrong);
        assert_eq!(shown(&play), first);
    }

    #[test]
    fn bug_lines_take_the_focus_until_one_is_sent() {
        let mut play = asked(
            1,
            QuestionView::Bug {
                q: None,
                code: "a();\nb();".to_string(),
                lang: Some("java".to_string()),
                nature: None,
            },
        );
        let stops = |play: &ChapterPlay| card(play).matches("tabindex=\"0\"").count();
        assert_eq!(stops(&play), 2);
        assert!(play.answer(Pick::Line(1)).is_some());
        assert_eq!(stops(&play), 0, "on its way");
        assert!(play.answer(Pick::Line(1)).is_none(), "sent once");
        judge(&mut play, false);
        assert_eq!(stops(&play), 0, "answered");
    }

    #[test]
    fn slot_variant_shows_its_own_file_name() {
        // A track variant that names its file (ADR 035) renames the tab.
        let mut file = trap_file();
        let view = SlotView::Trap {
            code: "fn main() {}".to_string(),
            lang: "rust".to_string(),
            nature: None,
            panels: Vec::new(),
            name: Some("wait.rs".to_string()),
        };
        fill_slot(&mut file, &view);
        assert_eq!(
            (file.name.as_str(), file.lang.as_str()),
            ("wait.rs", "rust")
        );

        let mut file = trap_file();
        let view = SlotView::Incident {
            log: "boom".to_string(),
            notes: Default::default(),
            q: "Why?".to_string(),
            options: vec!["a".to_string()],
            panels: Vec::new(),
            name: Some("drift.log".to_string()),
        };
        fill_slot(&mut file, &view);
        assert_eq!(file.name, "drift.log");
    }

    fn choice(options: &[&str], snippet: Option<&str>) -> QuestionView {
        QuestionView::Choice {
            q: Some("What does it print?".to_string()),
            options: options.iter().map(|o| o.to_string()).collect(),
            snippet: snippet.map(str::to_string),
            lang: snippet.map(|_| "java".to_string()),
        }
    }

    /// A question whose options are code, with a blank to fill.
    fn complete(options: &[&str]) -> QuestionView {
        QuestionView::Complete {
            q: Some("Fill it".to_string()),
            code: "long gap = end ____ start;".to_string(),
            lang: Some("java".to_string()),
            options: options.iter().map(|o| o.to_string()).collect(),
        }
    }

    fn ask(play: &mut ChapterPlay, n: u8, view: QuestionView) {
        play.on_server(&ServerMsg::QuestionAsked {
            id: QuestionId::new("c1-q1").unwrap(),
            n,
            of: 3,
            view,
        });
    }

    /// The server's word on the answer sent.
    fn judge(play: &mut ChapterPlay, right: bool) {
        play.on_server(&ServerMsg::QuestionResult {
            id: QuestionId::new("c1-q1").unwrap(),
            right,
            why: "Because".to_string(),
            filled: None,
            chapter: None,
        });
    }

    /// A chapter whose question `n` of 3 was asked.
    fn asked(n: u8, view: QuestionView) -> ChapterPlay {
        let master = MasterId::new("round-trip-time").unwrap();
        let (mut play, _) = ChapterPlay::start(master.clone(), 1);
        play.on_server(&ServerMsg::ChapterStarted {
            master,
            chapter: 1,
            slots: Vec::new(),
            questions: 3,
        });
        play.enter_quiz();
        ask(&mut play, n, view);
        play
    }

    fn card(play: &ChapterPlay) -> String {
        let mut out = String::new();
        quiz_html(&mut out, Lang::En, play);
        out
    }

    fn main_button(play: &ChapterPlay) -> String {
        let mut out = String::new();
        quiz_button(&mut out, Lang::En, quiz_action(play), "quiz-finish");
        out
    }

    #[test]
    fn quiz_card_follows_the_server() {
        let mut play = asked(2, choice(&["one", "two"], None));
        let chips = |play: &ChapterPlay| quiz_chips(Lang::En, &play.quiz, false);
        assert!(chips(&play).contains("id=\"quiz-at\">Question 2 of 3</span>"));
        assert!(!chips(&play).contains("Try again"));
        let html = card(&play);
        assert_eq!(html.matches("type=\"radio\" name=\"quiz-opt\"").count(), 2);
        assert!(html.contains("data-opt=\"1\""));
        assert!(!html.contains(" checked") && !html.contains(" disabled"));

        assert!(play.choose(1));
        assert!(card(&play).contains("data-opt=\"1\" checked>"));
        assert!(play.answer_chosen().is_some());
        let html = card(&play);
        assert_eq!(html.matches(" disabled>").count(), 2, "on its way: {html}");
        assert!(html.contains("data-opt=\"1\" checked disabled>"));

        // Judged: only the option sent is left, with its mark and its words.
        judge(&mut play, false);
        let html = card(&play);
        assert_eq!(html.matches("type=\"radio\"").count(), 1);
        assert!(html.contains("ui-opt ui-wrong-answer"));
        assert!(html.contains("<span class=\"ui-hidden\">Not yet.</span>"));
        assert!(html.contains("<div class=\"res err\" role=\"status\">"));
        assert!(html.contains("<b>Not yet.</b>") && html.contains("Why: Because"));

        // The server asks it again; "Answer again" shows it, marked "Try
        // again" while it is answered.
        ask(&mut play, 2, choice(&["two", "one"], None));
        assert!(play.answer_again());
        assert!(chips(&play).contains("Try again"));
        assert!(!card(&play).contains(" checked"), "nothing marked yet");
        // A right answer: the result is the last word, the chip goes.
        assert!(play.choose(0));
        play.answer_chosen();
        judge(&mut play, true);
        let html = card(&play);
        assert!(html.contains("ui-opt ui-right-answer"));
        assert!(html.contains("<div class=\"res ok\" role=\"status\">"));
        assert!(html.contains("<b>Right!</b>"));
        assert!(!chips(&play).contains("Try again"));
    }

    #[test]
    fn main_button_follows_the_question() {
        let mut play = asked(1, choice(&["one", "two"], None));
        let nothing = QuizAction::Answer {
            ready: false,
            busy: false,
        };
        assert_eq!(quiz_action(&play), nothing);
        assert!(main_button(&play).contains(" disabled>Answer</button>"));

        assert!(play.choose(0));
        assert!(main_button(&play).contains("data-act=\"answer\""));
        play.answer_chosen();
        // Busy: no action left to press, and not `disabled`, which would
        // drop the focus.
        let busy = main_button(&play);
        assert!(busy.contains("aria-busy=\"true\"") && busy.contains("aria-disabled=\"true\""));
        assert!(!busy.contains("data-act") && !busy.contains(" disabled"));

        judge(&mut play, false);
        assert_eq!(quiz_action(&play), QuizAction::Again);
        assert!(main_button(&play).contains("data-act=\"again\""));
        ask(&mut play, 1, choice(&["one", "two"], None));
        assert!(play.answer_again());
        assert_eq!(quiz_action(&play), nothing);

        assert!(play.choose(1));
        play.answer_chosen();
        judge(&mut play, true);
        assert_eq!(
            quiz_action(&play),
            QuizAction::Next(NextLabel::NextQuestion)
        );
        assert!(main_button(&play).contains("Next question"));
    }

    #[test]
    fn last_question_has_the_name_of_its_end() {
        for (finish, words) in [
            ("quiz-finish", "Finish chapter"),
            ("review-finish", "Finish review"),
        ] {
            let mut out = String::new();
            let last = QuizAction::Next(NextLabel::Finish);
            quiz_button(&mut out, Lang::En, last, finish);
            assert!(out.contains(words), "{out}");
        }
    }

    /// The options look the same until the server's word: nothing in the
    /// page could say which one is right, as the client does not know it.
    #[test]
    fn page_does_not_tell_the_answer() {
        let views = [
            choice(&["one", "two"], Some("run();")),
            complete(&["+", "-"]),
            QuestionView::Bug {
                q: Some("Where?".to_string()),
                code: "a();\nb();".to_string(),
                lang: Some("java".to_string()),
                nature: None,
            },
        ];
        for view in views {
            let html = card(&asked(1, view));
            for told in [
                "right",
                "wrong",
                " good",
                " bad",
                "fill\"",
                "role=\"status\"",
            ] {
                assert!(!html.contains(told), "{told}: {html}");
            }
        }
    }

    #[test]
    fn lessons_say_a_miss_costs_no_health() {
        let line = "Pick one and confirm. A miss costs no health: the master explains why.";
        let mut play = asked(1, choice(&["one", "two"], None));
        assert!(card(&play).contains(line));
        // The result takes its place.
        assert!(play.choose(0));
        play.answer_chosen();
        judge(&mut play, false);
        assert!(!card(&play).contains("costs no health"));
        // The boss's questions do cost health.
        let battle = crate::css::read("src/ui/battle.rs");
        assert!(battle.contains("quiz-pick-line"), "the right file");
        assert!(!battle.contains("quiz-no-health"));
    }

    #[test]
    fn review_question_says_it_is_a_review() {
        let play = asked(1, choice(&["one", "two"], None));
        for (review, count) in [(true, 1), (false, 0)] {
            let chips = quiz_chips(Lang::En, &play.quiz, review);
            assert_eq!(chips.matches("Spaced review").count(), count);
            assert!(chips.contains("Question 1 of 3"));
        }
    }

    /// An incident is answered by the tap itself, so its options stay
    /// buttons, all of them there after the result.
    #[test]
    fn incident_options_answer_at_once() {
        let mut slot = SlotPlay::default();
        slot.view = Some(SlotView::Incident {
            log: "boom".to_string(),
            notes: Default::default(),
            q: "Why?".to_string(),
            options: vec!["a".to_string(), "b".to_string()],
            panels: Vec::new(),
            name: None,
        });
        let html = |slot: &SlotPlay, can_pick: bool| {
            let mut out = String::new();
            incident_html(&mut out, Lang::En, slot, can_pick);
            out
        };
        let open = html(&slot, true);
        assert_eq!(
            open.matches("<button type=\"button\" class=\"ui-face opt\"")
                .count(),
            2
        );
        assert!(!open.contains("aria-disabled") && !open.contains("radio"));
        assert_eq!(html(&slot, false).matches("aria-disabled").count(), 2);

        slot.verdict = Some(verdict(Pick::Option(1), false, "Look again", None));
        let wrong = html(&slot, true);
        assert!(wrong.contains("ui-face opt wrong\" data-opt=\"1\""));
        assert!(wrong.contains("Hint: Look again"));
        assert_eq!(wrong.matches("data-opt").count(), 2);
    }

    /// The quiz card of a choice, before any answer.
    fn choice_card(options: &[&str], snippet: Option<&str>) -> String {
        card(&asked(1, choice(options, snippet)))
    }

    #[test]
    fn choice_code_shows_between_question_and_options() {
        let card = choice_card(&["60", "-60"], Some("if (a < b) {\n    <b>();\n}\n"));
        // Book ch. 8 (strings): `find` gives the byte where a piece starts,
        // so comparing two of them says which comes first.
        let question = card.find("What does it print?").unwrap();
        let block = card
            .find("<div class=\"qcode snip\" tabindex=\"0\" role=\"group\" aria-label=\"Code\">")
            .expect("the code block");
        let options = card.find("<div class=\"opts\"").unwrap();
        assert!(question < block && block < options);
        let code = &card[block..options];
        assert_eq!(code.matches("<div class=\"l\"").count(), 3, "{code}");
        assert!(code.contains("&lt;") && !code.contains("<b>"), "{code}");
        // It is read, not picked, and the options stay plain text.
        assert!(!code.contains("pick") && !code.contains("data-opt"));
        assert!(!card.contains("ui-answer opt-code"));
        assert!(card.contains("data-opt=\"1\""));
    }

    #[test]
    fn code_block_has_a_name_in_both_languages() {
        for (l, name) in [(Lang::En, "Code"), (Lang::Pt, "Código")] {
            let mut out = String::new();
            snippet_html(&mut out, l, Some("start();"), Some("java"));
            assert!(out.contains(&format!("aria-label=\"{name}\"")), "{out}");
        }
    }

    #[test]
    fn choice_without_code_has_no_block() {
        let plain = choice_card(&["a", "b"], None);
        assert!(!plain.contains("qcode"));
        for blank in ["", "\n", "  \n\t\n"] {
            assert_eq!(choice_card(&["a", "b"], Some(blank)), plain, "{blank:?}");
        }
    }

    #[test]
    fn quiz_options_and_why_show_inline_code() {
        let html = choice_card(&["Use `fmt` here"], None);
        assert!(html.contains("<span class=\"mc\">fmt</span>"));
        assert!(!html.contains('`'), "no literal backticks");

        let why = verdict(Pick::Option(0), true, "`main` starts it", None);
        let mut out = String::new();
        result_html(&mut out, Lang::En, &why, "ide-why");
        assert!(out.contains("<span class=\"mc\">main</span>"));
        assert!(!out.contains('`'));
    }

    /// The options of a `complete` question are code: nothing in them is
    /// styled, so no character of theirs is lost.
    #[test]
    fn code_options_keep_every_character() {
        let option = "**a** `b` __c__ d_e \"f\"";
        let html = card(&asked(1, complete(&[option])));
        let mut same = String::new();
        html::span(&mut same, "ui-answer opt-code", option);
        assert!(same.contains("**a** `b` __c__ d_e"), "{same}");
        assert!(html.contains(&same), "{html}");
    }

    #[test]
    fn complete_blank_open_then_filled() {
        let code = "    long rtt = replyAt ____ sentAt;";
        assert_eq!(complete_blank(code, None), (Blank::Open, None));
        let right = Verdict {
            pick: Pick::Option(0),
            right: true,
            text: None,
            line: None,
            filled: Some("    long rtt = replyAt - sentAt;".to_string()),
        };
        assert_eq!(
            complete_blank(code, Some(&right)),
            (Blank::Filled("-"), Some(1))
        );
    }
}
