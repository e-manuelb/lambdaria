//! A workshop exercise on screen (M4.5 Task 17): the lessons' IDE frame
//! with code the player can edit, the visible tests and the statement. It has
//! the lesson's look (`.ide-les` in `styles/ide.css`), and what only the
//! exercise has is in `styles/build.css`. The state and the runs are in
//! `ui/workshop.rs`.

use lambdaria_shared::workshop::RunOutcome;
use leptos::attr::custom::custom_attribute;
use leptos::ev::KeyboardEvent;
use leptos::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::{HtmlDocument, HtmlTextAreaElement, ScrollIntoViewOptions, ScrollLogicalPosition};

use super::highlight::{Code, Highlighter};
use super::mdline::{Block, md_line};
use super::{clicked_n, file_icon, html};
use crate::i18n::project::{t, t_args};
use crate::i18n::{Arg, Lang};
use crate::ui::build::track_mark;
use crate::ui::focus::{hold_focus, keep_focus, wrap_focus};
use crate::ui::icon::{Glyph, Icon, svg};
use crate::ui::parts::{Chip, Loading, Tone};
use crate::ui::workshop::{Opened, Workshop, exercise_number};
use crate::workshop::RUN_TIMEOUT;
use crate::workshop::indent::{Edit, EditKey, edit, line_at};
use crate::workshop::panel::{Ended, RunState, Shelf, statement};

/// The names of the two tabs, as the reference shows them in both
/// languages.
const CODE_FILE: &str = "solucao.py";
const TESTS_FILE: &str = "testes.py";

/// A phone's drawers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Drawer {
    Files,
    Notes,
    Terminal,
}

impl Drawer {
    /// The `data-open` value the style sheet knows.
    fn id(self) -> &'static str {
        match self {
            Drawer::Files => "files",
            Drawer::Notes => "notes",
            Drawer::Terminal => "terminal",
        }
    }
}

/// The exercise `opened`, over the game.
pub fn exercise_view(ws: Workshop, lang: Lang, opened: Opened) -> AnyView {
    let l = lang;
    let Opened {
        track,
        index,
        exercise,
    } = opened;
    let (title, text) = statement(&exercise.statement);
    let title = title.to_string();
    let notes = statement_html(&title, text);
    let id = StoredValue::new(exercise.id.clone());
    let tests = StoredValue::new(exercise.tests.clone());
    let code = RwSignal::new(ws.draft(&exercise));
    // The tests tab instead of the code.
    let on_tests = RwSignal::new(false);
    // A phone opens on the statement; a wide screen shows all at once.
    let drawer = RwSignal::new(Some(Drawer::Notes));
    let running = Memo::new(move |_| ws.run.with(|run| *run == RunState::Running));
    let done = Memo::new(move |_| ws.kept.with(|kept| id.with_value(|id| kept.is_done(id))));
    let can_mark = Memo::new(move |_| ws.run.with(|run| code.with(|code| run.passed(code))));
    let close = move |_| {
        ws.go_back();
    };
    let shut = move |_| drawer.set(None);
    let run = Callback::new(move |()| {
        drawer.set(Some(Drawer::Terminal));
        ws.run(code.get_untracked());
    });
    let mark = Callback::new(move |()| code.with_untracked(|code| ws.mark_done(code)));

    // The dialog takes the focus when it opens, so the keyboard and the
    // screen reader start inside it, and again when the button that had it
    // goes away: "Mark as done" once pressed, or a drawer's "Close".
    let dialog = NodeRef::<leptos::html::Div>::new();
    keep_focus(dialog, move || takes_a_button_away(done, drawer));
    hold_focus(dialog);
    let on_tab = move |ev: KeyboardEvent| {
        // The code field keeps its own Tab, which indents.
        if ev.key() != "Tab" || ev.default_prevented() {
            return;
        }
        let dialog = dialog.get_untracked();
        if dialog.is_some_and(|dialog| wrap_focus(&dialog, ev.shift_key())) {
            ev.prevent_default();
        }
    };

    let done_chip = move || {
        view! {
            <Chip tone=Tone::Good><Glyph icon=Icon::Check />{t(l, "workshop-done")}</Chip>
        }
    };
    // A drawer's title bar, on phones.
    let drawer_close = move || {
        view! {
            <button class="ui-btn ui-square" type="button" aria-label=t(l, "dialog-close")
                on:click=shut>
                <Glyph icon=Icon::Close />
            </button>
        }
    };
    let toggle = move |which: Drawer, icon: Icon, key: &'static str| {
        view! {
            <button class="tg" type="button"
                aria-pressed=move || (drawer.get() == Some(which)).to_string()
                on:click=move |_| drawer.update(|d| {
                    *d = (*d != Some(which)).then_some(which);
                })>
                <Glyph icon=icon />
                <span>{t(l, key)}</span>
            </button>
        }
    };
    let tab = move |tests: bool, file: &'static str, lang: &'static str| {
        let mut picture = String::new();
        file_icon(&mut picture, lang);
        view! {
            <button class="ft" role="tab" type="button"
                aria-selected=move || (on_tests.get() == tests).to_string()
                on:click=move |_| on_tests.set(tests)>
                <span class="fi" inner_html=picture></span>
                {file}
            </button>
        }
    };
    let files = move || match ws.shelf(track, l) {
        Shelf::Ready(list) => {
            let titles = list.iter().map(|e| {
                (
                    statement(&e.statement).0,
                    ws.kept.with(|k| k.is_done(&e.id)),
                )
            });
            files_html(titles, index)
        }
        _ => String::new(),
    };
    let on_file = move |ev: web_sys::MouseEvent| {
        let Some(picked) = clicked_n::<usize>(&ev, "button[data-n]") else {
            return;
        };
        if picked == index {
            drawer.set(None);
        } else if let Shelf::Ready(list) = ws.shelf(track, l)
            && let Some(exercise) = list.get(picked).cloned()
        {
            ws.show(Opened {
                track,
                index: picked,
                exercise,
            });
        }
    };
    let keep = move |typed: String| {
        id.with_value(|id| ws.keep_draft(id, typed.clone()));
        code.set(typed);
    };
    // Esc was the last key: the next Tab leaves the field, as in any other
    // field, so the keyboard is not trapped in the code.
    let released = StoredValue::new(false);
    let on_key = move |ev: KeyboardEvent| {
        let key = ev.key();
        if matches!(
            key.as_str(),
            "Shift" | "Control" | "Alt" | "AltGraph" | "Meta" | "CapsLock"
        ) {
            return;
        }
        let was_released = released.get_value();
        released.set_value(false);
        // 229: a key the input method (accents, Asian scripts) has taken.
        let composing = ev.is_composing() || ev.key_code() == 229;
        if composing || ev.ctrl_key() || ev.alt_key() || ev.meta_key() {
            return;
        }
        let key = match key.as_str() {
            // The second Esc goes on to the window, which closes the
            // exercise. A key held down is still the first one.
            "Escape" if !was_released || ev.repeat() => {
                released.set_value(true);
                ev.stop_propagation();
                return;
            }
            "Tab" if was_released => return,
            "Tab" if ev.shift_key() => EditKey::ShiftTab,
            "Tab" => EditKey::Tab,
            // On-screen keyboards keep their own Enter.
            "Enter" if !touch_first() => EditKey::Enter,
            _ => return,
        };
        ev.prevent_default();
        let field: HtmlTextAreaElement = event_target(&ev);
        let offset = |at: Result<Option<u32>, _>| at.ok().flatten().unwrap_or(0) as usize;
        let selection = offset(field.selection_start())..offset(field.selection_end());
        if let Some(edit) = edit(&field.value(), selection, key) {
            if !type_edit(&field, &edit) {
                keep(field.value());
            }
            if edit.selection.is_empty() {
                show_line(field, edit.selection.start);
            }
        }
    };
    let editor = move || {
        if on_tests.get() {
            return view! { <div inner_html=tests.with_value(|t| code_html(t))></div> }.into_any();
        }
        // Coloured lines with a see-through text field over them: the
        // field takes the typing, the lines show it. Both wrap at the same
        // places because they share the font and the width (styles/build.css).
        view! {
            <div class="edt">
                <div aria-hidden="true" inner_html=move || code.with(|code| code_html(code))></div>
                <textarea aria-label=CODE_FILE spellcheck="false" autocomplete="off"
                    autocapitalize="off"
                    {..custom_attribute("autocorrect", "off")}
                    aria-describedby="ws-keys"
                    prop:value=code.get_untracked()
                    on:input=move |ev| keep(event_target_value(&ev))
                    on:keydown=on_key
                    on:pointerdown=move |_| released.set_value(false)
                    on:blur=move |_| released.set_value(false)></textarea>
                <p id="ws-keys" hidden>{t(l, "workshop-editor-keys")}</p>
            </div>
        }
        .into_any()
    };
    let terminal = move || {
        let note = ws.note.get().map(|key| {
            // A mark the browser did not keep is still a mark, but the
            // player has to know.
            let kept = key != "workshop-mark-not-kept";
            (if kept { "good" } else { "hint" }, t(l, key))
        });
        ws.run.with(|run| term_html(l, run, note))
    };
    let head = t_args(l, "workshop-ide-title", &[("title", Arg::Text(&title))]);
    let number = exercise_number(l, index);

    view! {
        <div class="scrim"></div>
        <div class="ide ide-les ws" role="dialog" aria-modal="true" aria-labelledby="ide-t"
            tabindex="-1" node_ref=dialog on:keydown=on_tab data-open=move || drawer.get().map(Drawer::id)>
            <div class="ide-h">
                <span class="lam"><Glyph icon=Icon::Hammer /></span>
                <h2 id="ide-t">{head}</h2>
                <span class="stp">
                    {move || if done.get() {
                        done_chip().into_any()
                    } else {
                        number.clone().into_any()
                    }}
                </span>
                <button class="ui-btn close" type="button" aria-label=t(l, "dialog-close")
                    on:click=close>
                    <Glyph icon=Icon::Close />
                    <span class="lbl">{t(l, "dialog-close")}</span>
                </button>
            </div>
            <div class="ide-body">
                <nav class="exp" aria-label=t(l, "workshop-exercises")>
                    <div class="drw-h"><h3>{t(l, "workshop-exercises")}</h3>{drawer_close()}</div>
                    <p class="sec-h">
                        <Glyph icon=Icon::Files />
                        <span>{t(l, "workshop-exercises")}</span>
                    </p>
                    <ul class="fl" inner_html=files on:click=on_file></ul>
                </nav>
                <div class="mid">
                    <div class="ftw">
                        <div class="ftabs" role="tablist" aria-label=t(l, "ide-files")>
                            {tab(false, CODE_FILE, "python")}
                            {tab(true, TESTS_FILE, "test")}
                        </div>
                    </div>
                    <div class="edw"><div class="ed" role="tabpanel">{editor}</div></div>
                    <section class="term" aria-label=t(l, "ide-terminal")>
                        <div class="drw-h">
                            <h3>{t(l, "ide-terminal")}</h3>
                            {move || (can_mark.get() && !done.get()).then(|| mark_button(l, can_mark, mark))}
                            {drawer_close()}
                        </div>
                        <div class="term-h">
                            <p class="sec-h">
                                <Glyph icon=Icon::Terminal />
                                <span>{t(l, "ide-terminal")}</span>
                            </p>
                        </div>
                        <div class="term-b" aria-live="polite" inner_html=terminal></div>
                    </section>
                </div>
                <aside class="side">
                    <div class="drw-h"><h3>{t(l, "workshop-statement")}</h3>{drawer_close()}</div>
                    <div class="side-scroll">
                        <div class="side-h notes-h">
                            <p class="sec-h">
                                <Glyph icon=Icon::Doc />
                                <span>{t(l, "workshop-statement")}</span>
                            </p>
                        </div>
                        <div class="pn" inner_html=notes></div>
                    </div>
                </aside>
                <div class="dim" on:click=shut></div>
            </div>
            <div class="ide-f">
                <span class="where">
                    {track_mark(l, track)}
                    <span>{t(l, "workshop-local-note")}</span>
                </span>
                {run_button(l, running, can_mark, done, run)}
                {move || if done.get() {
                    done_chip().into_any()
                } else {
                    mark_button(l, can_mark, mark).into_any()
                }}
            </div>
            <div class="ide-bar">
                {toggle(Drawer::Files, Icon::Files, "ide-files")}
                {toggle(Drawer::Notes, Icon::Doc, "workshop-statement")}
                {toggle(Drawer::Terminal, Icon::Terminal, "ide-terminal")}
                {run_button(l, running, can_mark, done, run)}
            </div>
        </div>
    }
    .into_any()
}

/// Reads the two changes that can take away the button with the focus, so what
/// calls this runs again after each: the mark, and the open drawer.
fn takes_a_button_away(done: Memo<bool>, drawer: RwSignal<Option<Drawer>>) {
    done.track();
    drawer.track();
}

// Neither button below is ever `disabled`: that would take the focus from
// under the player. `run` and `mark_done` drop a press that comes too soon by
// themselves.

/// "Run", the main button until the code passes, and again once the exercise
/// is done: after a pass the main one is "Mark as done", and never both.
fn run_button(
    l: Lang,
    running: Memo<bool>,
    can_mark: Memo<bool>,
    done: Memo<bool>,
    run: Callback<()>,
) -> impl IntoView {
    let main = move || !can_mark.get() || done.get();
    view! {
        <button type="button" on:click=move |_| run.run(())
            class=move || if main() { "ui-btn ui-main" } else { "ui-btn" }
            aria-busy=move || running.get().then_some("true")
            aria-disabled=move || running.get().then_some("true")>
            <Glyph icon=Icon::Play />
            <span>{t(l, "ide-run")}</span>
            {move || running.get().then(|| view! { <Loading /> })}
        </button>
    }
}

/// "Mark as done", the main button once the code has passed.
fn mark_button(l: Lang, can_mark: Memo<bool>, mark: Callback<()>) -> impl IntoView {
    let locked = move || !can_mark.get();
    let hint = move || locked().then(|| t(l, "workshop-mark-hint"));
    view! {
        <button type="button" aria-disabled=move || locked().then_some("true")
            class=move || if locked() { "ui-btn" } else { "ui-btn ui-main" }
            title=hint
            aria-label=move || hint().map(|hint| format!("{} · {hint}", t(l, "workshop-mark-done")))
            on:click=move |_| mark.run(())>
            <Glyph icon=Icon::Check />
            <span>{t(l, "workshop-mark-done")}</span>
        </button>
    }
}

/// Whether the main pointer is a finger, so typing is on a screen keyboard.
fn touch_first() -> bool {
    window()
        .match_media("(pointer: coarse)")
        .ok()
        .flatten()
        .is_some_and(|m| m.matches())
}

/// Makes `edit` in the field. `false` when the browser sent no `input`
/// event for it, so the caller has to keep the new text itself.
fn type_edit(field: &HtmlTextAreaElement, edit: &Edit) -> bool {
    let (start, end) = (edit.range.start as u32, edit.range.end as u32);
    // A selection made upwards (Shift+Up) keeps growing upwards.
    let direction = field.selection_direction().ok().flatten();
    let _ = field.set_selection_range(start, end);
    // Setting `value` would empty the browser's undo list. `execCommand` is
    // old, but it is the only way to change a field as typing does: Ctrl+Z
    // takes it back, and the field sends `input`.
    let command = if edit.text.is_empty() {
        "delete"
    } else {
        "insertText"
    };
    let typed = document()
        .unchecked_into::<HtmlDocument>()
        .exec_command_with_show_ui_and_value(command, false, &edit.text)
        .unwrap_or(false);
    if !typed {
        let _ = field.set_range_text_with_start_and_end(&edit.text, start, end);
    }
    let Edit { selection, .. } = edit;
    let _ = field.set_selection_range_with_direction(
        selection.start as u32,
        selection.end as u32,
        direction.as_deref().unwrap_or("none"),
    );
    typed
}

/// Scrolls the caret's line into view, as typing does; `execCommand` does
/// not. On the next frame, when the coloured lines have the new text.
fn show_line(field: HtmlTextAreaElement, caret: usize) {
    request_animation_frame(move || {
        let nth = line_at(&field.value(), caret) + 1;
        let line = field
            .parent_element()
            .and_then(|e| e.query_selector(&format!(".l:nth-child({nth})")).ok()?);
        if let Some(line) = line {
            let nearest = ScrollIntoViewOptions::new();
            nearest.set_block(ScrollLogicalPosition::Nearest);
            line.scroll_into_view_with_scroll_into_view_options(&nearest);
        }
    });
}

/// Python code as numbered, coloured lines. Unlike a lesson's lines, the
/// indent stays as spaces, as the text field over them has it.
fn code_html(code: &str) -> String {
    let mut out = String::new();
    let mut colours = Highlighter::new(Code::from_tag("python"));
    // `split` and not `lines`: a last empty line is where the caret goes.
    for (i, line) in code.split('\n').enumerate() {
        html::open(&mut out, "div", "l");
        html::span(&mut out, "g", &(i + 1).to_string());
        html::open(&mut out, "span", "cx");
        for (kind, piece) in colours.line(line) {
            html::span(&mut out, kind.class(), &piece);
        }
        html::close(&mut out, "span");
        html::close(&mut out, "div");
    }
    out
}

/// The explorer: every exercise of the track by its title, a tick on the
/// done ones; `current` is the open one.
fn files_html<'a>(titles: impl Iterator<Item = (&'a str, bool)>, current: usize) -> String {
    let mut out = String::new();
    for (i, (title, done)) in titles.enumerate() {
        out.push_str("<li><button type=\"button\" data-n=\"");
        out.push_str(&i.to_string());
        out.push_str(if i == current {
            "\" aria-current=\"true"
        } else {
            ""
        });
        out.push_str(match (i == current, done) {
            (true, true) => "\" class=\"fr cur done\">",
            (true, false) => "\" class=\"fr cur\">",
            (false, true) => "\" class=\"fr done\">",
            (false, false) => "\" class=\"fr\">",
        });
        file_icon(&mut out, "python");
        html::span(&mut out, "nm", title);
        html::open(&mut out, "span", "fs");
        if done {
            out.push_str(&svg(Icon::Check));
        } else if i == current {
            out.push_str("<i></i>");
        }
        html::close(&mut out, "span");
        out.push_str("</button></li>");
    }
    out
}

/// The statement's panel: the title, then its paragraphs, lists and code
/// blocks. A line break inside a paragraph is a space, as in Markdown.
fn statement_html(title: &str, text: &str) -> String {
    let mut out = String::new();
    html::rich_in(&mut out, "h5", "", title);
    // The paragraph or list item being read, joined into one line.
    let mut open: Option<(&str, String)> = None;
    let mut in_list = false;
    let mut in_code = false;
    let flush = |out: &mut String, open: &mut Option<(&str, String)>| {
        if let Some((tag, text)) = open.take() {
            html::rich_in(out, tag, "", &text);
        }
    };
    for line in text.lines() {
        if line.starts_with("```") {
            flush(&mut out, &mut open);
            if in_list {
                html::close(&mut out, "ul");
                in_list = false;
            }
            in_code = !in_code;
            if in_code {
                html::open(&mut out, "pre", "");
            } else {
                html::close(&mut out, "pre");
            }
            continue;
        }
        if in_code {
            html::text(&mut out, line);
            out.push('\n');
            continue;
        }
        let trimmed = line.trim();
        if trimmed.is_empty() {
            flush(&mut out, &mut open);
            continue;
        }
        let is_item = md_line(trimmed).block == Block::Item;
        if !is_item && let Some((_, text)) = &mut open {
            text.push(' ');
            text.push_str(trimmed);
            continue;
        }
        flush(&mut out, &mut open);
        if is_item != in_list {
            if is_item {
                html::open(&mut out, "ul", "");
            } else {
                html::close(&mut out, "ul");
            }
            in_list = is_item;
        }
        open = Some(if is_item {
            ("li", trimmed[2..].trim().to_string())
        } else {
            ("p", trimmed.trim_start_matches('#').trim().to_string())
        });
    }
    flush(&mut out, &mut open);
    if in_code {
        html::close(&mut out, "pre");
    }
    if in_list {
        html::close(&mut out, "ul");
    }
    out
}

/// The terminal's body: the hint before a run, then the command and how it
/// ended. `note` is the line after marking the exercise as done, with its
/// class.
fn term_html(l: Lang, run: &RunState, note: Option<(&'static str, String)>) -> String {
    let mut out = String::new();
    let mut line = |class: &str, text: &str| {
        html::open(&mut out, "div", class);
        html::text(&mut out, text);
        html::close(&mut out, "div");
    };
    let RunState::Ended { ended, .. } = run else {
        if *run == RunState::Idle {
            let hint = t_args(l, "workshop-run-idle", &[("file", Arg::Text(CODE_FILE))]);
            line("idle", &hint);
        } else {
            command(&mut out);
            html::open(&mut out, "div", "idle");
            html::text(&mut out, &t(l, "workshop-running"));
            out.push_str(
                "<span class=\"ldots\" aria-hidden=\"true\"><i></i><i></i><i></i></span></div>",
            );
        }
        return out;
    };
    // Book ch. 6 (match): the compiler checks that every way a run can end
    // has something to show.
    let lines = match ended {
        Ended::Outcome(RunOutcome::Pass { total }) => {
            vec![("good", format!("✓ {}", count_passed(l, *total, *total)))]
        }
        Ended::Outcome(RunOutcome::Fail {
            test,
            message,
            failed,
            total,
        }) => {
            let failures = t_args(
                l,
                "workshop-run-fail",
                &[("failed", Arg::Num(i64::from(*failed)))],
            );
            let passed = count_passed(l, total.saturating_sub(*failed), *total);
            vec![
                ("bad", format!("✗ {test}: {message}")),
                ("bad", format!("{failures} · {passed}")),
            ]
        }
        Ended::Outcome(RunOutcome::Error { message }) => vec![
            ("bad", t(l, "workshop-run-error")),
            ("bad", message.clone()),
        ],
        Ended::Outcome(RunOutcome::Timeout) => {
            let limit = Arg::Num(RUN_TIMEOUT.as_secs() as i64);
            vec![("hint", t_args(l, "workshop-run-timeout", &[("s", limit)]))]
        }
        Ended::LoadFailed => vec![
            ("bad", t(l, "workshop-download-failed-title")),
            ("bad", t(l, "workshop-download-failed-body")),
        ],
    };
    command(&mut out);
    for (class, text) in lines.into_iter().chain(note) {
        html::open(&mut out, "div", class);
        html::text(&mut out, &text);
        html::close(&mut out, "div");
    }
    out
}

/// The line that starts a run.
fn command(out: &mut String) {
    html::open(out, "div", "cm");
    html::span(out, "pr", "$ ");
    html::text(out, "python -m pytest ");
    html::text(out, TESTS_FILE);
    html::close(out, "div");
}

fn count_passed(l: Lang, passed: u32, total: u32) -> String {
    let parts = [
        ("passed", Arg::Num(i64::from(passed))),
        ("total", Arg::Num(i64::from(total))),
    ];
    t_args(l, "workshop-run-pass", &parts)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::css;

    /// "Run" and "Mark as done" take turns as the main button.
    #[test]
    fn the_exercise_has_one_main_button() {
        Owner::new().with(|| {
            for (can_mark, done, run_is_main, mark_is_main) in [
                // Not run yet, or it did not pass.
                (false, false, true, false),
                (true, false, false, true),
                // Once marked, "Mark as done" leaves and "Run" is all there is.
                (true, true, true, true),
                (false, true, true, false),
            ] {
                let [passed, marked, running] =
                    [can_mark, done, false].map(|on| Memo::new(move |_| on));
                let press = Callback::new(|()| {});
                let run = run_button(Lang::En, running, passed, marked, press).to_html();
                assert_eq!(run.contains("ui-main"), run_is_main, "{run}");
                let mark = mark_button(Lang::En, passed, press).to_html();
                assert_eq!(mark.contains("ui-main"), mark_is_main, "{mark}");
            }
        });
    }

    #[test]
    fn the_mark_and_the_drawer_move_the_focus() {
        Owner::new().with(|| {
            let (marked, drawer) = (RwSignal::new(false), RwSignal::new(None));
            let done = Memo::new(move |_| marked.get());
            // A memo is lazy, like an iterator (Book ch. 13): it
            // follows `marked` only once something has read it, as the view does.
            assert!(!done.get_untracked());
            // It runs again after what it reads changes, as the effect of
            // `keep_focus` does, and counts its runs.
            let runs = Memo::new(move |last: Option<&u32>| {
                takes_a_button_away(done, drawer);
                last.map_or(1, |last| last + 1)
            });
            assert_eq!(runs.get_untracked(), 1);
            drawer.set(Some(Drawer::Terminal));
            assert_eq!(runs.get_untracked(), 2, "the drawer");
            marked.set(true);
            assert_eq!(runs.get_untracked(), 3, "the mark");
        });
        let code = css::code("src/ui/ide/workshop.rs");
        let watched = "keep_focus(dialog, move || takes_a_button_away(done, drawer))";
        assert!(code.contains(watched));
    }

    fn ended(outcome: RunOutcome) -> RunState {
        RunState::Ended {
            code: String::new(),
            ended: Ended::Outcome(outcome),
        }
    }

    #[test]
    fn timeout_message_shown() {
        let out = term_html(Lang::En, &ended(RunOutcome::Timeout), None);
        assert!(
            out.contains("Stopped after 5 s: the code took too long (endless loop?)"),
            "{out}"
        );
        let out = term_html(Lang::Pt, &ended(RunOutcome::Timeout), None);
        assert!(out.contains("Parado após 5 s"), "{out}");
    }

    #[test]
    fn a_failing_test_shows_its_message_and_the_counts() {
        let fail = ended(RunOutcome::Fail {
            test: "test_two".into(),
            message: "1 < 2 & <b>".into(),
            failed: 1,
            total: 4,
        });
        let out = term_html(Lang::Pt, &fail, None);
        assert!(
            out.contains("✗ test_two: 1 &lt; 2 &amp; &lt;b&gt;"),
            "{out}"
        );
        assert!(
            out.contains("1 teste falhou · 3 de 4 testes passaram"),
            "{out}"
        );
        let pass = ended(RunOutcome::Pass { total: 4 });
        let out = term_html(Lang::En, &pass, Some(("good", "Kept.".into())));
        assert!(out.contains("✓ 4 of 4 tests passed"), "{out}");
        assert!(out.ends_with("<div class=\"good\">Kept.</div>"), "{out}");
    }

    #[test]
    fn a_failed_reload_and_an_error_say_so() {
        let failed = RunState::Ended {
            code: String::new(),
            ended: Ended::LoadFailed,
        };
        let out = term_html(Lang::En, &failed, None);
        assert!(out.contains("The download failed"), "{out}");
        let error = ended(RunOutcome::Error {
            message: "NameError: name 'x' is not defined".into(),
        });
        let out = term_html(Lang::En, &error, None);
        assert!(out.contains("The code stopped with an error:"), "{out}");
        assert!(out.contains("NameError: name &#39;x&#39;"), "{out}");
    }

    #[test]
    fn code_keeps_its_indent_and_last_empty_line() {
        let out = code_html("if a < b:\n    pass\n");
        assert_eq!(out.matches("class=\"l\"").count(), 3);
        assert!(out.contains("    "), "{out}");
        assert!(out.contains("&lt;"), "{out}");
    }

    #[test]
    fn statement_draws_paragraphs_lists_and_code() {
        let text = "Two\nlines `x`.\n\n- one\n  more\n- two\n\nEnd.\n```python\na < b\n```";
        assert_eq!(
            statement_html("T", text),
            "<h5><span class=\"\">T</span></h5>\
             <p><span class=\"\">Two lines </span><span class=\"mc\">x</span><span class=\"\">.</span></p>\
             <ul><li><span class=\"\">one more</span></li><li><span class=\"\">two</span></li></ul>\
             <p><span class=\"\">End.</span></p><pre>a &lt; b\n</pre>"
        );
    }

    #[test]
    fn files_mark_the_open_and_the_done() {
        let out = files_html([("One", true), ("Two", false)].into_iter(), 1);
        assert!(out.contains("data-n=\"0\" class=\"fr done\""), "{out}");
        assert!(
            out.contains("data-n=\"1\" aria-current=\"true\" class=\"fr cur\""),
            "{out}"
        );
    }
}
