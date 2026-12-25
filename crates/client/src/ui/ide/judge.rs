//! The judged steps of a chapter (M3 Task 17), as the reference
//! `m3-lessons-ide` draws them: the trap ("find the line"), the incident's
//! question and `quiz.sh`, with the server's results.
//!
//! Everything shown here comes from the server: the views
//! (`SlotOpened`, `QuestionAsked`) and the results (`SlotResult`,
//! `QuestionResult`), kept by [`ChapterPlay`]. Nothing here knows a right
//! answer. The HTML is written as strings (see `html.rs`), every lesson
//! text escaped; plain Rust, tested on the host.

use lambdaria_shared::lesson::PanelView;
use lambdaria_shared::study::{Nature, Pick, QuestionView, SlotView};

use super::FileData;
use super::editor::{BLANK, Blank, Marks, fill_of, lay_out, lines_html, lines_html_with};
use super::html;
use crate::i18n::{Arg, Lang, t, t_args};
use crate::study::chapter::{ChapterPlay, QuizPlay, SlotPlay, Verdict};

const TARGET_ICON: &str = r#"<circle cx="12" cy="12" r="8"/><circle cx="12" cy="12" r="3.5"/><path d="M12 2.5v3M12 18.5v3M2.5 12h3M18.5 12h3"/>"#;
pub const WARN_ICON: &str = r#"<path d="M12 3.8 21.2 19.5H2.8z"/><path d="M12 9.5v4.8"/><circle cx="12" cy="16.9" r=".9" fill="currentColor" stroke="none"/>"#;
const CHECK_CIRCLE_ICON: &str =
    r#"<circle cx="12" cy="12" r="8.5"/><path d="M8 12.3l2.7 2.7L16.2 9.5"/>"#;
const X_CIRCLE_ICON: &str = r#"<circle cx="12" cy="12" r="8.5"/><path d="M9 9l6 6M15 9l-6 6"/>"#;
const AGAIN_ICON: &str = r#"<path d="M19 8a7.5 7.5 0 1 0 .8 6"/><path d="M19.5 3.5v5h-5"/>"#;
const LOST_ICON: &str = r#"<path d="M3 9a14 14 0 0 1 18 0M6.5 12.5a9 9 0 0 1 11 0M10 16a3.5 3.5 0 0 1 4 0"/><path d="M4 4l16 16"/>"#;
pub const INFO_ICON: &str = concat!(
    r#"<circle cx="12" cy="12" r="8.5"/><path d="M12 11v5.5"/>"#,
    r#"<circle cx="12" cy="7.8" r=".9" fill="currentColor" stroke="none"/>"#
);

/// The option letters, as the reference labels them.
const LETTERS: &str = "ABCDEFGH";

/// Writes an outline icon, as the `Icon` component draws it; `class` for
/// the options' marks.
pub fn icon_in(out: &mut String, class: &str, paths: &str) {
    out.push_str("<svg ");
    if !class.is_empty() {
        out.push_str("class=\"");
        out.push_str(class);
        out.push_str("\" ");
    }
    out.push_str(concat!(
        r#"viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" "#,
        r#"stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">"#
    ));
    out.push_str(paths);
    out.push_str("</svg>");
}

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
    icon_in(out, "", paths);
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
    icon_in(out, "", LOST_ICON);
    html::span(out, "", &t(l, "connection-lost"));
    out.push_str("</div>");
}

/// "Hint: …" or "Why: …", or nothing without a text.
fn explained(l: Lang, key: &str, text: Option<&str>) -> String {
    text.map(|text| t_args(l, key, &[("text", Arg::Text(text))]))
        .unwrap_or_default()
}

/// The trap: the strip that says what to find (on a phone, the result
/// replaces it), and the code, its lines clickable while the player may
/// pick. A wrong line shows red, the right one green.
pub fn trap_html(out: &mut String, l: Lang, file: &FileData, slot: &SlotPlay, can_pick: bool) {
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
    icon_in(out, "", TARGET_ICON);
    html::span(out, "tx", &t(l, ask));
    out.push_str("</div>");
    if let Some(verdict) = verdict {
        // The result strip: shown on a phone (the terminal has it on a wide
        // screen, as the reference does).
        out.push_str(if verdict.right {
            "<div class=\"ask ok res\" role=\"status\">"
        } else {
            "<div class=\"ask err res\" role=\"status\">"
        });
        icon_in(
            out,
            "",
            if verdict.right {
                CHECK_CIRCLE_ICON
            } else {
                WARN_ICON
            },
        );
        out.push_str("<span class=\"tx\"><b>");
        let (lead, more) = trap_texts(l, verdict);
        html::text(out, &lead);
        out.push_str("</b> ");
        html::text(out, &more);
        out.push_str("</span></div>");
    }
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
    out.push_str("\">");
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

/// The options of an incident or a question, in the order shown. The
/// picked one shows the server's result. `kind_code` sets the options in
/// monospace (a `complete` question).
fn options_html(
    out: &mut String,
    options: &[String],
    verdict: Option<&Verdict>,
    enabled: bool,
    kind_code: bool,
) {
    // Dimmed only while nothing can be picked and nothing was judged yet
    // (the answer on its way, or the connection lost); after a result the
    // options stay readable, as the reference draws them.
    out.push_str(if enabled || verdict.is_some() {
        "<div class=\"opts\" role=\"group\">"
    } else {
        "<div class=\"opts off\" role=\"group\">"
    });
    // Book ch. 13 (iterators): `zip` pairs each option with its letter,
    // and `enumerate` gives the index the server reads in the pick.
    for (i, (option, letter)) in options.iter().zip(LETTERS.chars()).enumerate() {
        let picked = verdict.filter(|v| v.pick == Pick::Option(i as u8));
        out.push_str("<button type=\"button\" class=\"opt");
        if kind_code {
            out.push_str(" code");
        }
        match picked {
            Some(v) if v.right => out.push_str(" right"),
            Some(_) => out.push_str(" wrong"),
            None => {}
        }
        out.push('"');
        if enabled {
            out.push_str(" data-opt=\"");
            out.push_str(&i.to_string());
            out.push('"');
        } else {
            out.push_str(" disabled");
        }
        out.push_str("><span class=\"lt\">");
        out.push(letter);
        out.push_str("</span>");
        // A `complete` question's options are code, where a backtick is
        // code too; any other option styles its `code` like a lesson.
        if kind_code {
            html::span(out, "ot", option);
        } else {
            html::rich_in(out, "span", "ot", option);
        }
        match picked {
            Some(v) if v.right => icon_in(out, "om", CHECK_CIRCLE_ICON),
            Some(_) => icon_in(out, "om", X_CIRCLE_ICON),
            None => {}
        }
        out.push_str("</button>");
    }
    out.push_str("</div>");
}

/// The result under a question: "Not yet." with the hint or the why, or
/// "Right!" with the why.
fn result_banner(out: &mut String, l: Lang, verdict: &Verdict, wrong_key: &str) {
    if verdict.right {
        let why = explained(l, "ide-why", verdict.text.as_deref());
        banner(out, "ok", CHECK_CIRCLE_ICON, &t(l, "answer-right"), &why);
    } else {
        let more = explained(l, wrong_key, verdict.text.as_deref());
        banner(out, "err", WARN_ICON, &t(l, "answer-wrong"), &more);
    }
}

/// The incident's question card, under its log. A wrong option shows the
/// hint and may be tried again (the same options); the right one shows why.
pub fn incident_html(out: &mut String, l: Lang, slot: &SlotPlay, can_pick: bool) {
    let Some(SlotView::Incident { q, options, .. }) = &slot.view else {
        return;
    };
    out.push_str("<div class=\"qz\"><p class=\"ey\"><b>");
    html::text(out, &t(l, "incident-question"));
    out.push_str("</b></p>");
    html::rich_in(out, "h4", "", q);
    let verdict = slot.verdict.as_ref();
    options_html(out, options, verdict, can_pick && !slot.solved(), false);
    if let Some(verdict) = verdict {
        result_banner(out, l, verdict, "ide-hint");
    }
    out.push_str("</div>");
}

/// `quiz.sh`: "Question i of n" with its squares, the question as the
/// server asked it, and its result. A wrong answer shows why and "Answer
/// again", which shows the server's new asking ("Try again").
/// A review (M3 Task 18) has no `quiz.sh`: `quiz_name` is `None`, and
/// the blue review "?" shows in its place.
pub fn quiz_html(out: &mut String, l: Lang, play: &ChapterPlay, quiz_name: Option<&str>) {
    let quiz: &QuizPlay = &play.quiz;
    out.push_str("<div class=\"qz\"><p class=\"ey\">");
    match quiz_name {
        Some(name) => html::span(out, "cmd", &format!("$ ./{name}")),
        None => out.push_str("<span class=\"rev\" aria-hidden=\"true\">?</span>"),
    }
    if let Some(asked) = &quiz.asked {
        out.push_str("<b>");
        let of = t_args(
            l,
            "quiz-question-of",
            &[
                ("i", Arg::Num(i64::from(asked.n))),
                ("n", Arg::Num(i64::from(asked.of))),
            ],
        );
        html::text(out, &of);
        out.push_str("</b><span class=\"pips\" aria-hidden=\"true\">");
        for k in 1..=asked.of {
            out.push_str(match k.cmp(&asked.n) {
                std::cmp::Ordering::Less => "<i class=\"d\"></i>",
                std::cmp::Ordering::Equal => "<i class=\"c\"></i>",
                std::cmp::Ordering::Greater => "<i></i>",
            });
        }
        out.push_str("</span>");
        // "Try again" marks a question asked again while it is answered;
        // once the result is in, the banner under the question is the
        // ending (as for the trap and the incident), so it goes.
        if quiz.retry && verdict_pending(quiz) {
            out.push_str("<span class=\"again\">");
            icon_in(out, "", AGAIN_ICON);
            html::text(out, &t(l, "quiz-try-again"));
            out.push_str("</span>");
        }
    }
    out.push_str("</p>");
    if play.is_lost() {
        lost_banner(out, l);
    }
    let Some(asked) = &quiz.asked else {
        // Waiting for the first question.
        out.push_str("</div>");
        return;
    };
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
            question_text(out, q.as_deref());
            snippet_html(out, l, snippet.as_deref(), lang.as_deref());
            options_html(out, options, verdict, can_pick, false);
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
            question_text(out, q.as_deref());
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
            options_html(out, options, verdict, can_pick, true);
        }
    }
    if let Some(verdict) = verdict {
        result_banner(out, l, verdict, "ide-why");
        if !verdict.right {
            out.push_str("<div class=\"qacts\"><button class=\"btn ghost\" type=\"button\" data-act=\"again\">");
            icon_in(out, "", AGAIN_ICON);
            html::text(out, &t(l, "quiz-answer-again"));
            out.push_str("</button></div>");
        }
    }
    out.push_str("</div>");
}

/// The question shown has no result yet.
fn verdict_pending(quiz: &QuizPlay) -> bool {
    quiz.verdict.is_none()
}

fn question_text(out: &mut String, q: Option<&str>) {
    if let Some(q) = q {
        html::rich_in(out, "h4", "", q);
    }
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
        let mut out = String::new();
        trap_html(&mut out, Lang::En, &file, &slot, true);
        assert!(out.contains("Find the line with the security flaw"));
        assert!(out.contains("<div class=\"edi pick\">"));
        assert!(out.contains("&lt;b&gt;"), "server text is escaped");
        assert!(!out.contains(" bad") && !out.contains(" good"));

        slot.verdict = Some(verdict(Pick::Line(1), false, "Look again", None));
        let mut out = String::new();
        trap_html(&mut out, Lang::En, &file, &slot, true);
        assert!(out.contains("class=\"l bad\" data-n=\"1\""));
        assert!(out.contains("Line 1: not this one."));
        assert!(out.contains("Hint: Look again"));
        let term = trap_term(Lang::En, "Wait.java", Some(&slot));
        assert!(term.contains("./check Wait.java --line 1"));
        assert!(term.contains("✗ Line 1: not this one."));

        slot.verdict = Some(verdict(Pick::Line(2), true, "Because", Some(2)));
        let mut out = String::new();
        trap_html(&mut out, Lang::En, &file, &slot, false);
        assert!(out.contains("class=\"l good\" data-n=\"2\""));
        assert!(out.contains("Found it! Line 2."));
        assert!(out.contains("<div class=\"edi\">"), "no more picking");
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

    #[test]
    fn quiz_card_follows_the_server() {
        let master = MasterId::new("round-trip-time").unwrap();
        let (mut play, _) = ChapterPlay::start(master.clone(), 1);
        play.on_server(&ServerMsg::ChapterStarted {
            master,
            chapter: 1,
            slots: Vec::new(),
            questions: 3,
        });
        play.enter_quiz();
        play.on_server(&ServerMsg::QuestionAsked {
            id: QuestionId::new("c1-q1").unwrap(),
            n: 2,
            of: 3,
            view: QuestionView::Choice {
                q: Some("Which?".to_string()),
                options: vec!["one".to_string(), "two".to_string()],
                snippet: None,
                lang: None,
            },
        });
        let mut out = String::new();
        quiz_html(&mut out, Lang::En, &play, Some("quiz.sh"));
        assert!(out.contains("$ ./quiz.sh"));
        assert!(out.contains("Question 2 of 3"));
        assert!(out.contains("<i class=\"d\"></i><i class=\"c\"></i><i></i>"));
        assert!(out.contains("data-opt=\"1\""));
        assert!(!out.contains("Try again"));

        play.answer(Pick::Option(1));
        let mut out = String::new();
        quiz_html(&mut out, Lang::En, &play, Some("quiz.sh"));
        assert!(
            out.contains("opts off"),
            "off while the answer is on its way"
        );

        play.on_server(&ServerMsg::QuestionResult {
            id: QuestionId::new("c1-q1").unwrap(),
            right: false,
            why: "Because".to_string(),
            filled: None,
            chapter: None,
        });
        let mut out = String::new();
        quiz_html(&mut out, Lang::En, &play, Some("quiz.sh"));
        assert!(out.contains("opt wrong"));
        assert!(out.contains("Not yet.</b> <span class=\"\">Why: Because</span>"));
        assert!(out.contains("data-act=\"again\""));

        // The server asks it again; "Answer again" shows it, marked "Try
        // again" while it is answered.
        play.on_server(&ServerMsg::QuestionAsked {
            id: QuestionId::new("c1-q1").unwrap(),
            n: 2,
            of: 3,
            view: QuestionView::Choice {
                q: Some("Which?".to_string()),
                options: vec!["two".to_string(), "one".to_string()],
                snippet: None,
                lang: None,
            },
        });
        assert!(play.answer_again());
        let mut out = String::new();
        quiz_html(&mut out, Lang::En, &play, Some("quiz.sh"));
        assert!(out.contains("Try again"));
        // A right answer: the banner is the ending, the mark goes.
        play.answer(Pick::Option(0));
        play.on_server(&ServerMsg::QuestionResult {
            id: QuestionId::new("c1-q1").unwrap(),
            right: true,
            why: "Because".to_string(),
            filled: None,
            chapter: None,
        });
        let mut out = String::new();
        quiz_html(&mut out, Lang::En, &play, Some("quiz.sh"));
        assert!(out.contains("opt right"));
        assert!(!out.contains("Try again"));
    }

    /// The quiz card of a choice, before any answer.
    fn choice_card(options: &[&str], snippet: Option<&str>) -> String {
        let master = MasterId::new("round-trip-time").unwrap();
        let (mut play, _) = ChapterPlay::start(master.clone(), 1);
        play.on_server(&ServerMsg::ChapterStarted {
            master,
            chapter: 1,
            slots: Vec::new(),
            questions: 1,
        });
        play.enter_quiz();
        play.on_server(&ServerMsg::QuestionAsked {
            id: QuestionId::new("c1-q1").unwrap(),
            n: 1,
            of: 1,
            view: QuestionView::Choice {
                q: Some("What does it print?".to_string()),
                options: options.iter().map(|o| o.to_string()).collect(),
                snippet: snippet.map(str::to_string),
                lang: snippet.map(|_| "java".to_string()),
            },
        });
        let mut out = String::new();
        quiz_html(&mut out, Lang::En, &play, Some("quiz.sh"));
        out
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
        assert!(!card.contains("opt code"));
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
        let options = vec!["Use `fmt` here".to_string()];
        let mut out = String::new();
        options_html(&mut out, &options, None, true, false);
        assert!(out.contains("<span class=\"mc\">fmt</span>"));
        assert!(!out.contains('`'), "no literal backticks");

        // A `complete` question's options are code: a backtick is code too.
        let mut out = String::new();
        options_html(&mut out, &options, None, true, true);
        assert!(out.contains("Use `fmt` here"));

        let why = verdict(Pick::Option(0), true, "`main` starts it", None);
        let mut out = String::new();
        result_banner(&mut out, Lang::En, &why, "ide-why");
        assert!(out.contains("<span class=\"mc\">main</span>"));
        assert!(!out.contains('`'));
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
