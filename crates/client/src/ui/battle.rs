//! The solo boss battle, a screen of its own (M4.6 Task 16B), as the approved
//! reference draws it (`docs/superpowers/specs/assets/`, spec 11): the stage
//! on top with the two life plates (`battle_stage`, ADR 053), and the panel
//! under it with the turn: the rules, an attack with its techniques, a phase
//! 2 question, the endings, or the locked screen.
//!
//! The server is the judge: every turn, result and state on screen comes
//! from its frames, kept by [`BattlePlay`]. Nothing here decides an
//! answer, damage, health, a victory or an island opening.
//!
//! The HTML is written as strings, as the IDE does (`ui/ide/html.rs`):
//! every text from the content or the server goes through `html::text`.
//! The card parsing and the HTML are plain Rust, tested on the host; the
//! component at the bottom wires them to the page and the keyboard, and
//! `stage` to the canvas.

mod stage;

use std::rc::Rc;

use lambdaria_shared::content::{BossId, IslandRef, TechniqueId, Track};
use lambdaria_shared::lesson::{MasterOutline, Outline, TechniqueView};
use lambdaria_shared::progress::Missing;
use lambdaria_shared::protocol::{ClientMsg, Look};
use lambdaria_shared::study::{AttackFormat, BossPick, BossView, Pick, QuestionView, TicketView};
use leptos::html::{Canvas, Div};
use leptos::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::{HtmlCanvasElement, HtmlElement};

use self::stage::{Fight, Stage, moment_of};
use crate::i18n::{Arg, Lang, t, t_args};
use crate::input::is_typing_target;
use crate::question_report::{Seen, Spot};
use crate::render::battle_stage::Near;
use crate::render::boss::{self, BossLook};
use crate::sanction::guest_key;
use crate::sorting::sorted;
use crate::study::battle::{BattlePlay, Coffee, Count, Screen, Shown, Stop};
use crate::ui::catalog::{Load, find_master, islands_in_order};
use crate::ui::focus::{focus_is_lost, hold_focus, wrap_focus};
use crate::ui::icon::{self, Glyph, Icon};
use crate::ui::ide::editor::{Blank, Marks, lay_out, lines_html, lines_html_with};
use crate::ui::ide::judge::snippet_html;
use crate::ui::ide::question::{line_key, second_click};
use crate::ui::ide::{clicked, clicked_n, html};
use crate::ui::player_card::SizeWatch;
use crate::ui::question::{QuestionDesk, spot_html};
use crate::ui::sanction::{guest_text, is_banned_guest};

// ---------------------------------------------------------------------------
// The attack cards.

/// A log line's level, coloured on the card.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Level {
    Error,
    Warn,
    Info,
    Debug,
}

impl Level {
    fn from_word(word: &str) -> Option<Level> {
        match word {
            "ERROR" | "FATAL" | "SEVERE" => Some(Level::Error),
            "WARN" | "WARNING" => Some(Level::Warn),
            "INFO" => Some(Level::Info),
            "DEBUG" | "TRACE" => Some(Level::Debug),
            _ => None,
        }
    }

    fn class(self) -> &'static str {
        match self {
            Level::Error => "lv lv-error",
            Level::Warn => "lv lv-warn",
            Level::Info => "lv lv-info",
            Level::Debug => "lv lv-debug",
        }
    }
}

/// One line of a stack or log card, as it is drawn.
// Book ch. 6 (enums with data): each kind of line keeps the pieces it is
// drawn from, and `card_html`'s `match` draws each its own way.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CardLine {
    /// The exception: its name (up to the first `:`) and the message.
    Exception { name: String, rest: String },
    /// A frame: `at method(file)`, drawn with a hanging indent.
    At {
        method: String,
        file: Option<String>,
    },
    /// `Caused by: …`.
    CausedBy(String),
    /// `... 12 more`.
    More(String),
    /// A log entry: its time, level and message.
    Log {
        time: String,
        level: Level,
        msg: String,
    },
    /// Anything else, as written.
    Plain(String),
}

/// Whether `word` looks like a log line's time (`14:00`, `14:00:00.123`,
/// `2026-12-07T14:00:00Z`).
fn is_time(word: &str) -> bool {
    word.contains(':')
        && word.chars().any(|c| c.is_ascii_digit())
        && word
            .chars()
            .all(|c| c.is_ascii_digit() || matches!(c, ':' | '.' | '-' | 'T' | 'Z' | '+' | ','))
}

/// The lines of an attack card of `format`. A ticket has none: its text
/// is split by [`ticket_parts`].
pub fn card_lines(format: AttackFormat, text: &str) -> Vec<CardLine> {
    match format {
        AttackFormat::Stack => text.lines().map(stack_line).collect(),
        AttackFormat::Log => text.lines().map(log_line).collect(),
        AttackFormat::Ticket => Vec::new(),
    }
}

fn stack_line(line: &str) -> CardLine {
    let trimmed = line.trim_start();
    if let Some(frame) = trimmed.strip_prefix("at ") {
        // `method(File.java:58)`: the file is in the last parentheses.
        if let (Some(open), true) = (frame.rfind('('), frame.ends_with(')')) {
            return CardLine::At {
                method: frame[..open].to_string(),
                file: Some(frame[open + 1..frame.len() - 1].to_string()),
            };
        }
        return CardLine::At {
            method: frame.to_string(),
            file: None,
        };
    }
    if let Some(cause) = trimmed.strip_prefix("Caused by:") {
        return CardLine::CausedBy(cause.trim().to_string());
    }
    if trimmed.starts_with("...") {
        return CardLine::More(trimmed.to_string());
    }
    match line.find(':') {
        Some(k) => CardLine::Exception {
            name: line[..=k].to_string(),
            rest: line[k + 1..].to_string(),
        },
        None => CardLine::Exception {
            name: line.to_string(),
            rest: String::new(),
        },
    }
}

fn log_line(line: &str) -> CardLine {
    // Book ch. 8 (strings): `split_once` cuts at the first space; the
    // pieces borrow from `line`, nothing is copied until it is kept.
    let parsed = line.split_once(' ').and_then(|(time, rest)| {
        let rest = rest.trim_start();
        let (word, msg) = rest.split_once(' ').unwrap_or((rest, ""));
        let level = Level::from_word(word.trim_end_matches(':'))?;
        is_time(time).then(|| CardLine::Log {
            time: time.to_string(),
            level,
            msg: msg.trim_start().to_string(),
        })
    });
    parsed.unwrap_or_else(|| CardLine::Plain(line.to_string()))
}

/// A ticket's header tags (`INC-4930`, `SEV-3`) and its body: the leading
/// parts before ` · ` that are short and have no lowercase letter.
pub fn ticket_parts(text: &str) -> (Vec<String>, String) {
    let parts: Vec<&str> = text.split(" · ").collect();
    let mut tags = Vec::new();
    let mut k = 0;
    while k + 1 < parts.len() {
        let part = parts[k].trim();
        let tag =
            !part.is_empty() && part.chars().count() <= 20 && !part.chars().any(char::is_lowercase);
        if !tag {
            break;
        }
        tags.push(part.to_string());
        k += 1;
    }
    (tags, parts[k..].join(" · "))
}

/// A ticket card's header tags, the severity first, each with its class
/// (`sev`, or `svc` for the id), and the body under them. The server's
/// [`TicketView`] wins; an older server sends none, and the tags are then
/// read from the text by [`ticket_parts`].
pub fn ticket_header(
    ticket: Option<&TicketView>,
    text: &str,
) -> (Vec<(&'static str, String)>, String) {
    match ticket {
        Some(ticket) => {
            // Book ch. 6 (Option): `?` inside the closure turns a missing
            // part into `None`, and `filter_map` skips it.
            let tags = [("sev", &ticket.severity), ("svc", &ticket.id)]
                .into_iter()
                .filter_map(|(class, tag)| Some((class, tag.clone()?)))
                .collect();
            (tags, ticket.body.clone())
        }
        None => {
            let (tags, body) = ticket_parts(text);
            // Book ch. 8 (vectors): `into_iter` moves each tag out of the
            // old vector into the new one, nothing is copied.
            let tags: Vec<_> = tags
                .into_iter()
                .map(|tag| (if tag.starts_with("SEV") { "sev" } else { "svc" }, tag))
                .collect();
            // The severity first (`false` is 0 and `true` is 1); the sort
            // keeps the order of the others.
            let tags = sorted(tags, |(class, _)| [i64::from(*class != "sev"), 0, 0, 0]);
            (tags, body)
        }
    }
}

/// The counter on the turn: "Attack n of N" in phase 1, "question n of N"
/// in phase 2.
pub fn counter_text(l: Lang, count: Count) -> String {
    let key = if count.phase == 2 {
        "quiz-question-of"
    } else {
        "battle-attack-of"
    };
    t_args(
        l,
        key,
        &[
            ("i", Arg::Num(i64::from(count.n))),
            ("n", Arg::Num(i64::from(count.of))),
        ],
    )
}

/// Writes an element with the class `class`, `value` escaped inside.
fn classed(out: &mut String, tag: &str, class: &str, value: &str) {
    html::open(out, tag, class);
    html::text(out, value);
    html::close(out, tag);
}

/// The attack card's own part: what there is to read before picking a
/// technique. Its kind and the turn's counter are in the panel's header.
// Book ch. 5 (structs): the pieces of the card travel together, borrowed
// from the server's view (`'a`), instead of as five loose arguments.
pub struct Card<'a> {
    pub format: AttackFormat,
    pub name: &'a str,
    pub title: &'a str,
    pub text: &'a str,
    pub ticket: Option<&'a TicketView>,
}

/// The icon and the name of each kind of attack.
fn kind_of(format: AttackFormat) -> (Icon, &'static str) {
    match format {
        AttackFormat::Stack => (Icon::Stack, "card-stack"),
        AttackFormat::Log => (Icon::Log, "card-log"),
        AttackFormat::Ticket => (Icon::Ticket, "card-ticket"),
    }
}

/// The attack card: a ticket's labels, title and text, or the title and the
/// numbered lines of a log or an exception. Those keep each line whole and
/// scroll sideways, so a name is never cut in two.
pub fn card_html(out: &mut String, l: Lang, card: &Card) {
    let Card {
        format,
        name,
        title,
        text,
        ticket,
    } = *card;
    // A ticket header shows on any card the server sent one with.
    if format == AttackFormat::Ticket || ticket.is_some() {
        let (tags, body) = ticket_header(ticket, text);
        out.push_str("<div class=\"bt-ticket\">");
        if !tags.is_empty() {
            out.push_str("<div class=\"tk-h\">");
            for (class, tag) in &tags {
                html::span(out, class, tag);
            }
            out.push_str("</div>");
        }
        html::rich_in(out, "h4", "tk-t", title);
        for paragraph in body.lines().filter(|p| !p.trim().is_empty()) {
            html::rich_in(out, "p", "tk-p", paragraph);
        }
        out.push_str("</div>");
        return;
    }
    if !title.is_empty() {
        html::rich_in(out, "p", "ac-t", title);
    }
    out.push_str("<div class=\"bt-code\" tabindex=\"0\" role=\"group\" aria-label=\"");
    html::text(out, &t(l, kind_of(format).1));
    out.push_str(": ");
    html::text(out, name);
    out.push_str("\">");
    for line in card_lines(format, text) {
        line_html(out, l, &line);
    }
    out.push_str("</div>");
}

fn line_html(out: &mut String, l: Lang, line: &CardLine) {
    match line {
        CardLine::Exception { name, rest } => {
            out.push_str("<div class=\"sl ex\"><b>");
            html::text(out, name);
            out.push_str("</b>");
            html::text(out, rest);
        }
        CardLine::At { method, file } => {
            out.push_str("<div class=\"sl at\"><span class=\"kw\">at</span> ");
            html::span(out, "me", method);
            if let Some(file) = file {
                out.push('(');
                html::span(out, "sf", file);
                out.push(')');
            }
        }
        CardLine::CausedBy(text) => {
            out.push_str("<div class=\"sl cb\">");
            html::span(out, "kw2", &t(l, "battle-caused-by"));
            out.push(' ');
            html::text(out, text);
        }
        CardLine::More(text) => {
            out.push_str("<div class=\"sl at mo\">");
            html::text(out, text);
        }
        CardLine::Log { time, level, msg } => {
            out.push_str("<div class=\"sl\">");
            html::span(out, "ts", time);
            out.push(' ');
            let word = match level {
                Level::Error => "ERROR",
                Level::Warn => "WARN",
                Level::Info => "INFO",
                Level::Debug => "DEBUG",
            };
            html::span(out, level.class(), word);
            out.push(' ');
            html::span(out, "lm", msg);
        }
        CardLine::Plain(text) => {
            out.push_str("<div class=\"sl\">");
            html::span(out, "lm", text);
        }
    }
    out.push_str("</div>");
}

// ---------------------------------------------------------------------------
// The screen.

/// The boss and its island, from the outline, for the screen's header,
/// chip and figure.
#[derive(Debug, Clone, PartialEq)]
pub struct BattleInfo {
    pub boss: BossId,
    pub name: String,
    pub island: IslandRef,
    pub island_name: String,
    /// The island's number in its track, from 1.
    pub island_n: usize,
}

impl BattleInfo {
    /// Boss `id` of the outline, with its island.
    pub fn find(outline: &Outline, id: &BossId) -> Option<BattleInfo> {
        outline.tracks.iter().find_map(|track| {
            let islands = islands_in_order(track);
            islands.into_iter().enumerate().find_map(|(n, island)| {
                let boss = island.bosses.iter().find(|b| &b.id == id)?;
                Some(BattleInfo {
                    boss: boss.id.clone(),
                    name: boss.name.clone(),
                    island: island.island.clone(),
                    island_name: island.name.clone(),
                    island_n: n + 1,
                })
            })
        })
    }

    /// The boss's figure, palette and initials.
    pub fn look(&self) -> BossLook {
        BossLook::of(self.boss.as_str(), &self.island.to_string(), &self.name)
    }
}

/// Everything the HTML is written from, besides the fight itself.
pub struct Ctx<'a> {
    pub l: Lang,
    pub info: &'a BattleInfo,
    /// The player's name, as the others in the room read it.
    pub you: &'a str,
    pub guest: bool,
    /// The boss's track.
    pub track: Track,
    /// The player's track (`None` for a guest): picks the masters' titles.
    pub mine: Option<Track>,
    /// The technique's name.
    pub technique: &'a dyn Fn(&TechniqueId) -> String,
    /// The masters a locked boss still needs, as the outline has them.
    pub missing: Vec<&'a MasterOutline>,
    /// The island the victory opened, as the server's progress shows it.
    pub opened: Option<&'a str>,
    /// What stands under a question's result (M9 Task 24).
    pub report: Spot,
    /// Whether the rules offer a fight in a group (M8 Task 8), and then
    /// whether one is being opened now.
    pub group: Option<bool>,
}

/// One part of the screen: the element it fills, and who writes it.
type Part = (&'static str, fn(&mut String, &Ctx, &BattlePlay));

/// The parts of the screen, each written again only when its own HTML
/// changes. The elements they fill are there from the start and stay, so a
/// result rewrites the answers and leaves the footer, its focus and what a
/// screen reader is saying alone.
// Book ch. 20 (function pointers): a function's name is a value too; the
// table holds which function fills which element.
const PARTS: [Part; 8] = [
    (".bt-far", far_html),
    (".bt-near", near_html),
    (".bt-bub", say_html),
    (".bt-top", head_html),
    (".bt-line", say_html),
    (".bt-body", body_html),
    (".bt-foot", foot_html),
    (".bt-live", live_html),
];

/// A button of the footer with its icon. `main` is the screen's own next
/// step: Enter presses it too.
fn button(out: &mut String, act: &str, lead: Icon, text: &str, main: bool) {
    out.push_str("<button class=\"ui-btn");
    if main {
        out.push_str(" ui-main");
    }
    out.push_str("\" type=\"button\" data-act=\"");
    out.push_str(act);
    if matches!(act, "start" | "next") {
        out.push_str("\" aria-keyshortcuts=\"Enter");
    }
    out.push_str("\">");
    out.push_str(&icon::svg(lead));
    html::text(out, text);
    out.push_str("</button>");
}

/// The boss's plate: its name, its life in segments, and where the fight is.
fn far_html(out: &mut String, c: &Ctx, play: &BattlePlay) {
    let l = c.l;
    out.push_str("<div class=\"bt-row\"><h2 id=\"bt-n\" class=\"bt-name\">");
    html::text(out, &c.info.name);
    out.push_str("</h2>");
    let locked = matches!(play.screen(), Screen::Locked(_));
    // Before the server's first word there is no life to show.
    if let Some(state) = play.state().filter(|_| !locked) {
        let (left, total) = (state.boss_life, state.total);
        let args = [
            ("left", Arg::Num(i64::from(left))),
            ("total", Arg::Num(i64::from(total))),
        ];
        classed(out, "b", "bt-num", &t_args(l, "battle-life", &args));
        out.push_str("</div>");
        meter(
            out,
            "seg",
            left.into(),
            total.into(),
            &t_args(l, "battle-life-aria", &args),
        );
        let hit = play.result().is_some_and(|r| r.right);
        for k in 0..total {
            out.push_str(if k < left {
                "<i class=\"on\"></i>"
            } else if hit && k == left {
                "<i class=\"lost\"></i>"
            } else {
                "<i></i>"
            });
        }
    }
    out.push_str("</div>");
    if locked {
        out.push_str("<p class=\"bt-sub\">");
        out.push_str(&icon::svg(Icon::Lock));
        html::text(out, &t(l, "battle-locked"));
        out.push_str("</p>");
        return;
    }
    let args = [
        ("n", Arg::Num(c.info.island_n as i64)),
        ("island", Arg::Text(&c.info.island_name)),
    ];
    classed(out, "p", "bt-sub", &t_args(l, "battle-island-chip", &args));
    let phase = Arg::Num(play.phase().into());
    let phase = t_args(l, "battle-phase", &[("phase", phase)]);
    classed(out, "p", "bt-sub bt-phase", &phase);
}

/// Opens a bar that says its value to a screen reader.
fn meter(out: &mut String, class: &str, value: i64, max: i64, label: &str) {
    out.push_str("<div class=\"");
    out.push_str(class);
    out.push_str("\" role=\"meter\" aria-valuemin=\"0\" aria-valuemax=\"");
    out.push_str(&max.to_string());
    out.push_str("\" aria-valuenow=\"");
    out.push_str(&value.to_string());
    out.push_str("\" aria-label=\"");
    html::text(out, label);
    out.push_str("\">");
}

/// The player's plate: name, health and coffees. Empty, and so not there,
/// until the server has started the fight.
fn near_html(out: &mut String, c: &Ctx, play: &BattlePlay) {
    let l = c.l;
    let Some(state) = play.state() else {
        return;
    };
    if matches!(play.screen(), Screen::Locked(_)) {
        return;
    }
    let hp = state.hp;
    let args = [("hp", Arg::Num(i64::from(hp)))];
    out.push_str("<div class=\"bt-row\">");
    html::span(out, "bt-name", c.you);
    classed(out, "b", "bt-num", &t_args(l, "battle-hp", &args));
    out.push_str("</div>");
    let class = match hp {
        0..=25 => "hp crit",
        26..=50 => "hp low",
        _ => "hp",
    };
    meter(
        out,
        class,
        hp.into(),
        100,
        &t_args(l, "battle-hp-aria", &args),
    );
    out.push_str("<i style=\"width:");
    out.push_str(&hp.to_string());
    out.push_str("%\"></i>");
    // The health a wrong answer just took, until a coffee gives it back.
    if play.healed().is_none() && play.result().is_some_and(|r| !r.right) {
        out.push_str("<s></s>");
    }
    out.push_str("</div><p class=\"bt-sub\">");
    for cup in 0..2 {
        out.push_str(if cup < state.coffees {
            "<span>"
        } else {
            "<span class=\"used\">"
        });
        out.push_str(&icon::svg(Icon::Coffee));
        out.push_str("</span>");
    }
    let count = Arg::Num(state.coffees.into());
    html::text(out, &t_args(l, "battle-coffee", &[("count", count)]));
    out.push_str("</p>");
}

/// The attack or the question, in one line.
fn turn_line(c: &Ctx, turn: &BossView) -> String {
    let boss = ("boss", Arg::Text(&c.info.name));
    match turn {
        BossView::Attack { name, .. } => {
            let args = [boss, ("attack", Arg::Text(name))];
            t_args(c.l, "battle-boss-uses", &args)
        }
        BossView::Question { .. } => t_args(c.l, "battle-boss-asks", &[boss]),
    }
}

/// What a coffee just did, if one was drunk this turn.
fn coffee_line(l: Lang, play: &BattlePlay) -> Option<String> {
    let heal = Arg::Num(play.healed()?.into());
    let mut line = t_args(l, "battle-coffee-drunk", &[("heal", heal)]);
    line.push(' ');
    line.push_str(&t(l, "battle-coffee-kept-turn"));
    Some(line)
}

/// The name to put before the boss's own `line`: none when the line starts
/// with it already.
// Book ch. 10 (lifetimes): `'a` says that the name lives in the `Ctx`, and
// has nothing to do with how long `line` lives.
fn speaker<'a>(c: &'a Ctx, line: &str) -> Option<&'a str> {
    let name = c.info.name.as_str();
    let named = line
        .trim_start()
        .strip_prefix(name)
        // "Golems" is not the name "Golem".
        .is_some_and(|rest| !rest.starts_with(char::is_alphanumeric));
    (!named).then_some(name)
}

/// The line beside the boss: its own words, what it does this turn, or the
/// coffee. In the balloon where the stage has one, and else in the panel;
/// it is written in both, and the styles show one of them.
fn say_html(out: &mut String, c: &Ctx, play: &BattlePlay) {
    if let Some(line) = play.boss_line() {
        // The boss speaks: the start, phase 2, an ending or the lock.
        if let Some(name) = speaker(c, line) {
            classed(out, "b", "", name);
        }
        classed(out, "span", "", line);
    } else if let Some(line) = coffee_line(c.l, play) {
        html::text(out, &line);
    } else if let (Screen::Turn, Some(turn)) = (play.screen(), play.turn()) {
        html::text(out, &turn_line(c, turn));
    }
}

/// What a screen reader is told, once, when it changes: the turn, the
/// result and why, a coffee, an ending or the lock.
fn live_html(out: &mut String, c: &Ctx, play: &BattlePlay) {
    let l = c.l;
    let mut say = |text: &str| {
        html::text(out, text);
        out.push(' ');
    };
    match play.screen() {
        Screen::Ended { won } => {
            let (title, text) = end_words(c, *won);
            say(&title);
            say(&text);
        }
        Screen::Locked(missing) => say(&missing_words(c, missing)),
        Screen::Stopped(stop) => say(&stop_words(l, *stop)),
        _ => {}
    }
    let hp = play.state().map_or(100, |s| s.hp);
    let health = || t_args(l, "battle-hp-aria", &[("hp", Arg::Num(hp.into()))]);
    if let Some(line) = play.boss_line() {
        if let Some(name) = speaker(c, line) {
            say(name);
        }
        say(line);
    } else if let Some(line) = coffee_line(l, play) {
        // Before the result: a coffee drunk after it is the news, and the
        // result was said already.
        say(&line);
        say(&health());
    } else if let Some(result) = play.result() {
        if result.right {
            let boss = [("boss", Arg::Text(&c.info.name))];
            say(&t_args(l, "battle-boss-hit", &boss));
        } else {
            say(&t(l, "answer-wrong"));
            say(&health());
            say(&t(l, "battle-come-back"));
        }
        say(&t_args(l, "ide-why", &[("text", Arg::Text(&result.why))]));
    } else if let (Screen::Turn, Some(turn)) = (play.screen(), play.turn()) {
        say(&turn_line(c, turn));
    }
}

/// The panel's header: what this turn is, and its number.
fn head_html(out: &mut String, c: &Ctx, play: &BattlePlay) {
    let l = c.l;
    let mut title = |lead: Option<Icon>, text: &str| {
        out.push_str("<h3>");
        if let Some(lead) = lead {
            out.push_str(&icon::svg(lead));
        }
        html::text(out, text);
        out.push_str("</h3>");
    };
    match play.screen() {
        Screen::Rules => title(None, &t(l, "battle-rules-title")),
        Screen::Locked(missing) => title(Some(Icon::Lock), &missing_words(c, missing)),
        Screen::Turn => {
            let key = match play.turn() {
                Some(BossView::Attack { format, .. }) => {
                    let (lead, key) = kind_of(*format);
                    title(Some(lead), &t(l, key));
                    None
                }
                Some(BossView::Question { view, .. }) => match view {
                    QuestionView::Bug { .. } => Some("trap-find-bug"),
                    QuestionView::Complete { .. } => Some("quiz-pick-option"),
                    QuestionView::Choice { options, lang, .. } => {
                        choice_code(lang.as_deref(), options, "").map(|_| "battle-pick-code")
                    }
                },
                None => return,
            };
            if let Some(key) = key {
                title(None, &t(l, key));
            }
            if let Some(count) = play.count() {
                html::span(out, "ui-chip", &counter_text(l, count));
            }
        }
        _ => {}
    }
}

/// How an option shows after the server's result.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Marked {
    None,
    /// Picked, and on its way to the server.
    Sent,
    Right,
    Wrong,
}

/// The mark of the option `pick`: green when the server revealed it as
/// right, red when it was the wrong pick.
fn option_state(result: Option<&Shown>, pending: Option<&BossPick>, pick: &BossPick) -> Marked {
    match (result, pending) {
        (Some(r), _) if &r.reveal == pick => Marked::Right,
        (Some(r), _) if !r.right && &r.pick == pick => Marked::Wrong,
        (None, Some(p)) if p == pick => Marked::Sent,
        _ => Marked::None,
    }
}

/// One answer: its number key, its text (`body`, HTML already) and, after
/// the result, its mark in words and with an icon. Answered, it is off but
/// can still hold the focus.
fn option_html(
    out: &mut String,
    l: Lang,
    play: &BattlePlay,
    (attr, i): (&str, usize),
    pick: &BossPick,
    body: &str,
) {
    let marked = option_state(play.result(), play.pending(), pick);
    let n = (i + 1).to_string();
    out.push_str(match marked {
        Marked::None => "<button class=\"bt-opt\" type=\"button\" ",
        Marked::Sent => "<button class=\"bt-opt sent\" type=\"button\" ",
        Marked::Right => "<button class=\"bt-opt right\" type=\"button\" ",
        Marked::Wrong => "<button class=\"bt-opt wrong\" type=\"button\" ",
    });
    out.push_str(attr);
    out.push_str("=\"");
    out.push_str(&i.to_string());
    out.push_str("\" aria-keyshortcuts=\"");
    out.push_str(&n);
    if !play.can_pick() {
        out.push_str("\" aria-disabled=\"true");
    }
    out.push_str("\">");
    html::span(out, "ui-key", &n);
    // Long code scrolls inside `tx`. The mark is beside it, not in it, so it
    // stays whole.
    out.push_str("<span class=\"tw\"><span class=\"tx\">");
    out.push_str(body);
    out.push_str("</span>");
    let mark = match marked {
        Marked::Right => Some((Icon::Check, "battle-marked-right")),
        Marked::Wrong => Some((Icon::X, "battle-marked-wrong")),
        _ => None,
    };
    if let Some((_, key)) = mark {
        classed(out, "small", "", &t(l, key));
    }
    out.push_str("</span>");
    if let Some((lead, _)) = mark {
        out.push_str(&icon::svg(lead));
    }
    out.push_str("</button>");
}

/// "Which technique solves it?" and the attack's buttons, in the server's
/// order.
fn techniques_html(out: &mut String, c: &Ctx, play: &BattlePlay, options: &[TechniqueId]) {
    let ask = t(c.l, "battle-which-technique");
    classed(out, "p", "bt-ask", &ask);
    out.push_str("<div class=\"bt-opts\" role=\"group\" aria-label=\"");
    html::text(out, &ask);
    out.push_str("\">");
    for (i, id) in options.iter().enumerate() {
        let mut name = String::new();
        html::text(&mut name, &(c.technique)(id));
        let pick = BossPick::Technique(id.clone());
        option_html(out, c.l, play, ("data-tech", i), &pick, &name);
    }
    out.push_str("</div>");
}

/// An option's code, one block per line, coloured in `lang`. A line is never
/// broken: a long one scrolls sideways.
fn code_option(out: &mut String, code: &str, lang: &str) {
    let lines = lay_out(code, lang);
    // The indent every line shares is the option's, not the code's.
    let shared = lines
        .iter()
        .filter(|l| l.pieces.iter().any(|(_, p)| !p.trim().is_empty()))
        .map(|l| l.indent)
        .min()
        .unwrap_or(0);
    for line in lines {
        out.push_str("<span class=\"cl\" style=\"padding-left:");
        out.push_str(&line.indent.saturating_sub(shared).to_string());
        out.push_str("ch\">");
        for (class, piece) in &line.pieces {
            html::span(out, class, piece);
        }
        out.push_str("</span>");
    }
}

/// The language a choice's options are drawn in as code, or `None` when
/// they are plain text. Options are code when one of them has a line break,
/// in the view's language or, when it has none, the boss's track's. The code
/// the question comes with says nothing about its options, which are often
/// words or a printed value.
pub fn choice_code<'a>(
    lang: Option<&'a str>,
    options: &[String],
    track_lang: &'a str,
) -> Option<&'a str> {
    let code = options.iter().any(|option| option.contains('\n'));
    code.then(|| lang.unwrap_or(track_lang))
}

/// The options of a phase 2 question, with their number keys.
fn options_html(
    out: &mut String,
    l: Lang,
    play: &BattlePlay,
    options: &[String],
    code: Option<&str>,
) {
    out.push_str(match code {
        Some(_) => "<div class=\"bt-opts two code\" role=\"group\">",
        None => "<div class=\"bt-opts two\" role=\"group\">",
    });
    // The number keys go up to 8, and no question has more options.
    for (i, option) in options.iter().enumerate().take(8) {
        let mut body = String::new();
        match code {
            Some(lang) => code_option(&mut body, option, lang),
            None => html::rich(&mut body, option),
        }
        let pick = BossPick::Answer(Pick::Option(i as u8));
        option_html(out, l, play, ("data-opt", i), &pick, &body);
    }
    out.push_str("</div>");
}

/// The line of a `bug` pick, if it is one.
fn line_of(pick: &BossPick) -> Option<u16> {
    match pick {
        BossPick::Answer(Pick::Line(n)) => Some(*n),
        _ => None,
    }
}

/// A phase 2 question: its text, its code and its options or lines.
fn question_html(out: &mut String, c: &Ctx, play: &BattlePlay, view: &QuestionView) {
    let l = c.l;
    // The language of a choice's code options when the view carries none:
    // the boss's track's.
    let track_lang = match c.track {
        Track::Core | Track::Java => "java",
        Track::Kotlin => "kotlin",
        _ => "text",
    };
    let (QuestionView::Choice { q, .. }
    | QuestionView::Bug { q, .. }
    | QuestionView::Complete { q, .. }) = view;
    if let Some(q) = q {
        html::rich_in(out, "p", "bt-q", q);
    }
    // Book ch. 6 (`match` on the question's kind): each kind draws its
    // own way to answer.
    match view {
        QuestionView::Choice {
            options,
            snippet,
            lang,
            ..
        } => {
            snippet_html(out, l, snippet.as_deref(), lang.as_deref());
            let code = choice_code(lang.as_deref(), options, track_lang);
            options_html(out, l, play, options, code);
        }
        QuestionView::Bug { code, lang, .. } => {
            classed(out, "p", "bt-ask", &t(l, "quiz-pick-line"));
            let result = play.result();
            // A line on its way is off but keeps the focus, for the player
            // to pick again there if the server refuses it.
            out.push_str(match (result, play.can_pick()) {
                (Some(_), _) => "<div class=\"qcode\">",
                (None, true) => "<div class=\"qcode pick\">",
                (None, false) => "<div class=\"qcode pick\" role=\"group\" aria-disabled=\"true\">",
            });
            let lines = lay_out(code, lang.as_deref().unwrap_or("text"));
            let marks = Marks {
                bad: result.filter(|r| !r.right).and_then(|r| line_of(&r.pick)),
                good: result.and_then(|r| line_of(&r.reveal)),
                pick: result.is_none(),
                ..Marks::default()
            };
            out.push_str(&lines_html(&lines, &Default::default(), marks));
            out.push_str("</div>");
        }
        QuestionView::Complete {
            code,
            lang,
            options,
            ..
        } => {
            let lines = lay_out(code, lang.as_deref().unwrap_or("text"));
            out.push_str("<div class=\"qcode\">");
            out.push_str(&lines_html_with(
                &lines,
                &Default::default(),
                Marks::default(),
                Blank::Open,
                &t(l, "quiz-blank"),
            ));
            out.push_str("</div>");
            options_html(out, l, play, options, None);
        }
    }
}

/// The server's answer, in words: what it did to whom, and why.
fn result_html(out: &mut String, c: &Ctx, play: &BattlePlay) {
    let l = c.l;
    let Some(result) = play.result() else {
        return;
    };
    if result.right {
        out.push_str("<div class=\"bt-res\"><h4>");
        out.push_str(&icon::svg(Icon::Check));
        let boss = [("boss", Arg::Text(&c.info.name))];
        html::text(out, &t_args(l, "battle-boss-hit", &boss));
        out.push_str("</h4>");
    } else {
        out.push_str("<div class=\"bt-res bad\"><p>");
        out.push_str(&icon::svg(Icon::Heart));
        classed(out, "b", "", &t(l, "battle-wrong-cost"));
        out.push(' ');
        html::text(out, &t(l, "battle-come-back"));
        out.push_str("</p>");
    }
    let why = t_args(l, "ide-why", &[("text", Arg::Text(&result.why))]);
    html::rich_in(out, "p", "", &why);
    out.push_str("</div>");
}

fn rules_html(out: &mut String, l: Lang, play: &BattlePlay) {
    let total = Arg::Num(play.state().map_or(0, |s| s.total).into());
    out.push_str("<ul class=\"bt-rows\">");
    for (lead, text) in [
        (
            Icon::Sword,
            t_args(l, "battle-rule-items", &[("total", total)]),
        ),
        (Icon::Heart, t(l, "battle-rule-hp")),
        (Icon::Coffee, t(l, "battle-rule-coffee")),
    ] {
        out.push_str("<li>");
        out.push_str(&icon::svg(lead));
        html::span(out, "", &text);
        out.push_str("</li>");
    }
    out.push_str("</ul>");
}

/// Under the rules of a fight alone: how one in a group goes.
fn group_hint_html(out: &mut String, l: Lang) {
    out.push_str("<p class=\"bt-group\">");
    out.push_str(&icon::svg(Icon::Person));
    html::span(out, "", &t(l, "group-open-hint"));
    out.push_str("</p>");
}

/// What the victory card says about the island the win opens.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IslandLine<'a> {
    /// An account: "Island open: <name>".
    Opened(&'a str),
    /// A guest plays only the first island of each track (spec 6.6), so
    /// the next one stays locked: "Sign in to open <name>", with Sign in.
    SignInToOpen(&'a str),
}

impl IslandLine<'_> {
    /// The Fluent key of the text; it takes the island as `$island`.
    pub fn key(&self) -> &'static str {
        match self {
            IslandLine::Opened(_) => "battle-island-open",
            IslandLine::SignInToOpen(_) => "battle-island-sign-in",
        }
    }
}

/// The island line of a victory: none when the win opened nothing (the
/// last island, or a boss already beaten).
pub fn island_line(guest: bool, opened: Option<&str>) -> Option<IslandLine<'_>> {
    // Book ch. 6 (match on a tuple): one arm per case, and the compiler
    // checks that guest and account, with and without an island, are all
    // covered. `_` matches either value of `guest`.
    match (guest, opened) {
        (_, None) => None,
        (false, Some(island)) => Some(IslandLine::Opened(island)),
        (true, Some(island)) => Some(IslandLine::SignInToOpen(island)),
    }
}

/// The title and the text of an ending.
fn end_words(c: &Ctx, won: bool) -> (String, String) {
    let l = c.l;
    if won {
        let boss = [("boss", Arg::Text(&c.info.name))];
        (
            t(l, "battle-victory-title"),
            t_args(l, "battle-victory-text", &boss),
        )
    } else {
        (t(l, "battle-defeat-title"), t(l, "battle-defeat-text"))
    }
}

fn end_html(out: &mut String, c: &Ctx, play: &BattlePlay, won: bool) {
    let l = c.l;
    let (title, text) = end_words(c, won);
    out.push_str("<div class=\"bt-end\"><h3>");
    out.push_str(&icon::svg(if won { Icon::Trophy } else { Icon::Heart }));
    html::text(out, &title);
    out.push_str("</h3>");
    classed(out, "p", "", &text);
    out.push_str("<div class=\"bt-chips\">");
    for (key, count) in [
        ("battle-errors", i64::from(play.errors())),
        ("battle-coffees-used", play.coffees_used().into()),
    ] {
        let text = t_args(l, key, &[("count", Arg::Num(count))]);
        html::span(out, "ui-chip", &text);
    }
    let island = island_line(c.guest, c.opened).filter(|_| won);
    if let Some(line @ IslandLine::Opened(island)) = island {
        out.push_str("<span class=\"ui-chip ui-good\">");
        out.push_str(&icon::svg(Icon::Check));
        let args = [("island", Arg::Text(island))];
        html::text(out, &t_args(l, line.key(), &args));
        out.push_str("</span>");
    }
    out.push_str("</div>");
    if let Some(line @ IslandLine::SignInToOpen(island)) = island {
        let key = guest_key(is_banned_guest(), line.key());
        let args = [("island", Arg::Text(island))];
        classed(out, "p", "", &t_args(l, key, &args));
        // The sign-in the catalog and the guest notice offer.
        let sign_in = guest_text(l, "chat-guest-sign-in");
        button(out, "sign-in", Icon::Person, &sign_in, false);
    }
    // "Sign in to take it to your account" is not for a banned one.
    if won && c.guest && !is_banned_guest() {
        classed(out, "p", "bt-ask", &t(l, "battle-guest-kept"));
    }
    out.push_str("</div>");
}

/// What a locked boss waits for: "N masters left before…".
fn missing_words(c: &Ctx, missing: &Missing) -> String {
    let l = c.l;
    match missing {
        Missing::Masters(_) => {
            let count = Arg::Num(c.missing.len() as i64);
            t_args(l, "battle-locked-missing", &[("count", count)])
        }
        Missing::Bosses(bosses) => {
            let name = bosses.first().map(ToString::to_string).unwrap_or_default();
            t_args(l, "boss-missing-boss", &[("boss", Arg::Text(&name))])
        }
        Missing::IslandLocked(_) | Missing::UnknownBoss => t(l, "island-locked"),
    }
}

/// The masters a locked boss still needs.
fn lock_list_html(out: &mut String, c: &Ctx) {
    if c.missing.is_empty() {
        return;
    }
    out.push_str("<ul class=\"bt-rows\">");
    for master in &c.missing {
        out.push_str("<li>");
        out.push_str(&icon::svg(Icon::Person));
        html::span(out, "", master.title_for(c.mine));
        let npc = [("npc", Arg::Text(&master.npc))];
        classed(out, "small", "", &t_args(c.l, "master-with", &npc));
        out.push_str("</li>");
    }
    out.push_str("</ul>");
}

/// Why the fight stopped.
fn stop_words(l: Lang, stop: Stop) -> String {
    let key = match stop {
        Stop::SignIn => "island-guest-sign-in",
        Stop::Unavailable => "assessment-unavailable",
        Stop::ServerError => "study-server-error",
        Stop::Lost => "battle-lost",
    };
    guest_text(l, key)
}

/// The panel's middle: the rules, the attack or question, the phase 2
/// introduction, an ending, the missing masters, or why it stopped.
fn body_html(out: &mut String, c: &Ctx, play: &BattlePlay) {
    let l = c.l;
    match play.screen() {
        Screen::Waiting => classed(out, "p", "", &t(l, "lessons-loading")),
        Screen::Rules => {
            rules_html(out, l, play);
            if c.group.is_some() {
                group_hint_html(out, l);
            }
        }
        Screen::Phase2Intro => {
            let count = Arg::Num(play.question_of().map_or(0, |(_, n)| n).into());
            let text = t_args(l, "battle-phase2-intro", &[("count", count)]);
            classed(out, "p", "bt-q", &text);
        }
        Screen::Ended { won } => end_html(out, c, play, *won),
        Screen::Locked(_) => lock_list_html(out, c),
        Screen::Stopped(stop) => {
            out.push_str("<div class=\"bt-res bad\"><p>");
            out.push_str(&icon::svg(Icon::Warn));
            html::text(out, &stop_words(l, *stop));
            out.push_str("</p></div>");
        }
        Screen::Turn => {
            result_html(out, c, play);
            match play.turn() {
                Some(BossView::Attack {
                    format,
                    name,
                    title,
                    text,
                    options,
                    ticket,
                    ..
                }) => {
                    let card = Card {
                        format: *format,
                        name,
                        title,
                        text,
                        ticket: ticket.as_ref(),
                    };
                    out.push_str("<div class=\"bt-duo\"><div>");
                    card_html(out, l, &card);
                    out.push_str("</div><div>");
                    techniques_html(out, c, play, options);
                    out.push_str("</div></div>");
                }
                Some(BossView::Question { view, .. }) => {
                    question_html(out, c, play, view);
                    spot_html(out, l, c.report);
                }
                None => classed(out, "p", "", &t(l, "lessons-loading")),
            }
        }
    }
}

/// The coffee, on only while the server's state allows a cup. Off, it says
/// why, and keeps the focus it may have.
fn coffee_button(out: &mut String, l: Lang, play: &BattlePlay) {
    let state = play.coffee();
    let why = match state {
        Coffee::Full => Some(t(l, "battle-coffee-full")),
        Coffee::Empty => Some(t(l, "battle-coffee-none")),
        Coffee::Ready | Coffee::Off => None,
    };
    out.push_str(
        "<span class=\"ui-tipped bt-cof\"><button class=\"ui-btn\" type=\"button\" \
         data-act=\"coffee\" aria-keyshortcuts=\"C\" aria-label=\"",
    );
    html::text(out, &t(l, "battle-coffee-drink-aria"));
    if let Some(why) = &why {
        out.push_str(" · ");
        html::text(out, why);
    }
    if state != Coffee::Ready {
        out.push_str("\" aria-disabled=\"true");
    }
    out.push_str("\">");
    out.push_str(&icon::svg(Icon::Coffee));
    html::text(out, &t(l, "battle-coffee-drink"));
    out.push(' ');
    html::text(out, &t(l, "battle-coffee-heal"));
    out.push_str("</button><span class=\"ui-tip ui-above\" aria-hidden=\"true\">");
    if let Some(why) = &why {
        html::text(out, why);
        out.push_str(" · ");
    }
    out.push_str("C</span></span>");
}

/// The buttons of the rules in an arena: a group, or alone. While the server
/// opens the group both wait, for its answer decides which fight it is.
fn group_foot_html(out: &mut String, l: Lang, opening: bool) {
    const BUSY: &str = " aria-busy=\"true\"";
    let (busy, off) = if opening {
        (BUSY, " aria-disabled=\"true\"")
    } else {
        ("", " aria-keyshortcuts=\"Enter\"")
    };
    for (class, act, state, lead, key) in [
        ("ui-btn", "group", busy, Icon::Person, "group-open"),
        ("ui-btn ui-main", "start", off, Icon::Sword, "battle-start"),
    ] {
        for piece in [
            "<button class=\"",
            class,
            "\" type=\"button\" data-act=\"",
            act,
            "\"",
            state,
            ">",
        ] {
            out.push_str(piece);
        }
        out.push_str(&icon::svg(lead));
        html::span(out, "", &t(l, key));
        if state == BUSY {
            out.push_str(
                "<span class=\"ui-load\" aria-hidden=\"true\"><i></i><i></i><i></i></span>",
            );
        }
        out.push_str("</button>");
    }
}

/// The panel's footer, always in sight: the coffee and "Continue", or the
/// screen's own buttons.
fn foot_html(out: &mut String, c: &Ctx, play: &BattlePlay) {
    let l = c.l;
    let mut put = |act: &str, lead: Icon, key: &'static str, main: bool| {
        button(out, act, lead, &t(l, key), main);
    };
    match play.screen() {
        Screen::Waiting => {}
        Screen::Rules => match c.group {
            None => put("start", Icon::Sword, "battle-start", true),
            Some(opening) => group_foot_html(out, l, opening),
        },
        Screen::Phase2Intro => put("next", Icon::Next, "battle-continue", true),
        Screen::Ended { .. } => {
            put("again", Icon::Again, "battle-fight-again", false);
            put("back", Icon::Back, "battle-back", true);
        }
        Screen::Locked(_) => {
            put("back", Icon::Back, "battle-back", false);
            put("lessons", Icon::Book, "backpack-open-lessons", true);
        }
        Screen::Stopped(stop) => {
            let again = *stop != Stop::SignIn;
            put("back", Icon::Back, "battle-back", !again);
            if again {
                put("again", Icon::Again, "battle-fight-again", true);
            }
        }
        Screen::Turn => {
            coffee_button(out, l, play);
            if play.result().is_some() {
                button(out, "next", Icon::Next, &t(l, "battle-continue"), true);
            }
        }
    }
}

// ---------------------------------------------------------------------------
// The browser side: the component.

/// A picture as a canvas of the same size.
pub(crate) fn to_canvas(pic: &boss::Picture) -> Option<HtmlCanvasElement> {
    let (canvas, ctx) = crate::render::cache::offscreen(pic.w as u32, pic.h as u32)?;
    // `Clamped` tells the browser the bytes are 0–255 colour channels.
    let image = web_sys::ImageData::new_with_u8_clamped_array_and_sh(
        wasm_bindgen::Clamped(pic.data()),
        pic.w as u32,
        pic.h as u32,
    )
    .ok()?;
    ctx.put_image_data(&image, 0.0, 0.0).ok()?;
    Some(canvas)
}

/// What the screen asks of the game around it.
#[derive(Clone, Copy)]
pub struct BattleActions {
    /// Closes the screen (the X and Esc); the game leaves the fight.
    pub close: Callback<()>,
    /// "Back": where the battle was opened from, the arena (M4 Task 14)
    /// or the catalog.
    pub back: Callback<()>,
    /// "Open lessons": the catalog.
    pub lessons: Callback<()>,
    /// A guest's "Sign in" on the victory card.
    pub sign_in: Callback<()>,
    /// "Fight with others" under the rules, where it is offered.
    pub group: Option<GroupEntry>,
}

/// The way from the rules of a boss to a group against it (M8 Task 8).
#[derive(Clone, Copy)]
pub struct GroupEntry {
    pub open: Callback<()>,
    /// Whether the server has still to answer it.
    pub opening: Signal<bool>,
}

/// Whether figures should stand still: `prefers-reduced-motion`, or
/// `?still` in a debug build (the screenshots).
pub(crate) fn still_now() -> bool {
    let reduced = window()
        .match_media("(prefers-reduced-motion: reduce)")
        .ok()
        .flatten()
        .is_some_and(|m| m.matches());
    #[cfg(debug_assertions)]
    let reduced = reduced
        || window()
            .location()
            .search()
            .unwrap_or_default()
            .contains("still");
    reduced
}

fn now_ms() -> f64 {
    window().performance().map_or(0.0, |p| p.now())
}

/// The element of the battle that `selector` finds.
fn part(root: &HtmlElement, selector: &str) -> Option<HtmlElement> {
    let found = root.query_selector(selector).ok().flatten()?;
    found.dyn_into().ok()
}

/// The control of the battle with the focus, by what stays the same when its
/// part is written again: the selector of its own attribute. Empty for the
/// battle itself, or when the page has lost the focus; `None` when it is
/// somewhere else, such as on a notice over the battle.
fn held_control(root: &HtmlElement) -> Option<String> {
    let focused = document().active_element()?;
    if focus_is_lost() || root.is_same_node(Some(&focused)) {
        return Some(String::new());
    }
    if !root.contains(Some(&focused)) {
        return None;
    }
    // Book ch. 13 (iterators): `find_map` stops at the first name that gives
    // a selector.
    let selector = ["data-act", "data-tech", "data-opt", "data-n"]
        .into_iter()
        .find_map(|name| {
            let value = focused.get_attribute(name)?;
            let mut selector = String::from("[");
            for piece in [name, "=\"", value.as_str(), "\"]"] {
                selector.push_str(piece);
            }
            Some(selector)
        });
    Some(selector.unwrap_or_else(|| {
        // The code to read has the focus only to scroll.
        let code = [".snip", ".bt-code"].into_iter();
        code.filter(|class| focused.matches(class).unwrap_or(false))
            .collect()
    }))
}

/// Gives the focus back after a part was written again: to the same control,
/// and once it is gone, or was an answer now given, to "Continue", or else to
/// the panel's middle, where the turn or the ending is read.
fn give_focus_back(root: &HtmlElement, held: Option<String>) {
    let Some(held) = held else {
        return;
    };
    let next = part(root, "[data-act=\"next\"]");
    if held.is_empty() && next.is_none() && !focus_is_lost() {
        return;
    }
    let answer = held.starts_with("[data-") && !held.starts_with("[data-act");
    let same = part(root, &held).filter(|_| next.is_none() || !answer);
    if let Some(to) = same.or(next) {
        let _ = to.focus();
    }
    // Nothing to give it to.
    if focus_is_lost()
        && let Some(mid) = part(root, ".bt-mid")
    {
        let _ = mid.focus();
    }
}

/// What a key press does in the battle.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BattleKey {
    /// Not the battle's key, or typed into a text field.
    Nothing,
    /// C: a coffee.
    Coffee,
    /// Enter: start or go on.
    Enter,
    /// 1–8: pick the option with that number (if the turn has it).
    Pick,
}

/// The battle's keys: 1–8 pick, C drinks, Enter goes on. Nothing while
/// `typing` (the key went to a text field, such as the chat's input), so
/// a digit typed there never answers the boss.
pub fn battle_key(key: &str, typing: bool) -> BattleKey {
    if typing {
        return BattleKey::Nothing;
    }
    match key {
        "c" | "C" => BattleKey::Coffee,
        "Enter" => BattleKey::Enter,
        "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" => BattleKey::Pick,
        _ => BattleKey::Nothing,
    }
}

/// The battle screen over the game.
#[allow(clippy::too_many_arguments)]
#[component]
pub fn Battle(
    lang: Lang,
    info: BattleInfo,
    /// The player as the world shows it: the name and the look.
    you: (String, Look),
    outline: Rc<Outline>,
    techniques: RwSignal<Load<Rc<Vec<TechniqueView>>>, LocalStorage>,
    play: RwSignal<Option<BattlePlay>>,
    send: Callback<ClientMsg, bool>,
    /// The reports of questions (M9 Task 24).
    questions: QuestionDesk,
    guest: bool,
    /// The player's track (`None` for a guest).
    mine: Option<Track>,
    /// Whether it is night in the world.
    night: ReadSignal<bool>,
    actions: BattleActions,
) -> impl IntoView {
    let l = lang;
    let root = NodeRef::<Div>::new();
    let canvas = NodeRef::<Canvas>::new();
    // Book ch. 5 (destructuring): the pair comes apart into its two names.
    let (you, look) = you;
    let boss_id = info.boss.clone();
    let fight = Fight {
        boss: info.boss.clone(),
        look: info.look(),
        near: Near::one(look),
        night,
    };
    let stage = Stage::new(root, canvas, fight);
    // The stage has a new size when the window or the panel under it does.
    let watch = StoredValue::new_local(None::<SizeWatch>);
    canvas.on_load(move |canvas| {
        watch.set_value(SizeWatch::new(&canvas, move || stage.ask()));
    });
    stage.watch_page();
    // The window's size, the tab back in front, or the world's night.
    let on_resize = window_event_listener(leptos::ev::resize, move |_| stage.ask());
    let on_show = window_event_listener(leptos::ev::visibilitychange, move |_| stage.ask());
    on_cleanup(move || {
        on_resize.remove();
        on_show.remove();
    });
    Effect::new(move |_| {
        // Read only to run again at dusk and dawn.
        let _ = night.get();
        stage.ask();
    });

    let who = you.clone();
    let label = t_args(
        l,
        "battle-canvas-aria",
        &[
            ("boss", Arg::Text(&info.name)),
            ("island", Arg::Text(&info.island_name)),
        ],
    );
    let track = info.island.track();
    let info = StoredValue::new_local(info);
    let outline = StoredValue::new_local(outline);
    // The HTML of each part on the screen now.
    let written = StoredValue::new([const { String::new() }; PARTS.len()]);

    // Writes the parts that changed whenever the fight or the technique
    // names do, and gives the stage its moment.
    Effect::new(move |_| {
        let names = techniques.get();
        let group = actions.group.map(|entry| entry.opening.get());
        let Some(el) = root.get() else {
            return;
        };
        play.with(|p| {
            let Some(p) = p else {
                return;
            };
            let technique = |id: &TechniqueId| {
                let known = match &names {
                    Load::Ready(list) => list.iter().find(|t| &t.id == id),
                    _ => None,
                };
                known.map_or_else(|| id.to_string(), |t| t.name.clone())
            };
            let new_moment = stage.play(moment_of(p));
            outline.with_value(|outline| {
                let missing = match p.screen() {
                    Screen::Locked(Missing::Masters(ids)) => ids.as_slice(),
                    _ => &[],
                };
                info.with_value(|info| {
                    let c = Ctx {
                        l,
                        info,
                        you: &you,
                        guest,
                        track,
                        mine,
                        technique: &technique,
                        missing: missing
                            .iter()
                            .filter_map(|id| find_master(outline, id))
                            .collect(),
                        opened: p.opened(),
                        report: questions.spot(Seen::Fight(p)),
                        group,
                    };
                    written.update_value(|written| {
                        write_parts(&el, &c, p, written, new_moment);
                    });
                });
            });
        });
        stage.ask();
    });

    // While a group is being opened, the fight alone does not begin.
    let opening = move || {
        let entry = actions.group;
        entry.is_some_and(|entry| entry.opening.get_untracked())
    };
    // Runs one change on the fight and sends what it returns.
    let act = move |change: &dyn Fn(&mut BattlePlay) -> Option<ClientMsg>| {
        let mut out = None;
        play.update(|p| {
            if let Some(p) = p {
                out = change(p);
            }
        });
        if let Some(msg) = out
            && !send.run(msg)
        {
            play.update(|p| {
                if let Some(p) = p {
                    p.on_disconnect();
                }
            });
        }
    };
    let again = StoredValue::new_local(move || {
        let (fresh, msg) = BattlePlay::start(boss_id.clone());
        play.set(Some(fresh));
        if !send.run(msg) {
            play.update(|p| {
                if let Some(p) = p {
                    p.on_disconnect();
                }
            });
        }
    });
    // One handler for every button and line: each carries its action.
    let on_click = move |ev: web_sys::MouseEvent| {
        if let Some(i) =
            clicked(&ev, "[data-tech]", "data-tech").and_then(|i| i.parse::<usize>().ok())
        {
            act(&move |p| {
                let pick = match p.turn() {
                    Some(BossView::Attack { options, .. }) => options.get(i).cloned()?,
                    _ => return None,
                };
                p.answer(BossPick::Technique(pick))
            });
            return;
        }
        if let Some(i) = clicked(&ev, "[data-opt]", "data-opt").and_then(|i| i.parse::<u8>().ok()) {
            act(&move |p| p.answer(BossPick::Answer(Pick::Option(i))));
            return;
        }
        if let Some(line) = clicked_n::<u16>(&ev, ".qcode.pick .l") {
            if second_click(&ev) {
                return;
            }
            act(&move |p| p.answer(BossPick::Answer(Pick::Line(line))));
            return;
        }
        match clicked(&ev, "[data-act]", "data-act").as_deref() {
            Some("close") => actions.close.run(()),
            Some("back") => actions.back.run(()),
            Some("lessons") => actions.lessons.run(()),
            Some("sign-in") => actions.sign_in.run(()),
            Some("start") if opening() => {}
            Some("start") => act(&|p| {
                p.begin();
                None
            }),
            Some("group") => {
                if let Some(entry) = actions.group.filter(|_| !opening()) {
                    entry.open.run(());
                }
            }
            Some("next") => act(&|p| {
                p.go_on();
                None
            }),
            Some("coffee") => act(&BattlePlay::drink),
            Some("again") => again.with_value(|again| again()),
            Some("question") => play.with_untracked(|p| {
                if let Some(p) = p {
                    questions.open(Seen::Fight(p));
                }
            }),
            _ => {}
        }
    };
    // The battle takes the focus when it opens: a key typed next goes to
    // it, not to the chat's input that may have had the focus.
    Effect::new(move |_| {
        if let Some(el) = root.get() {
            let _ = el.focus();
        }
    });
    hold_focus(root);
    // The keys: 1–8 pick, C drinks, Enter goes on.
    let on_key = window_event_listener(leptos::ev::keydown, move |e| {
        // With the dialog of a report open, the keys are its own.
        if questions.is_open() {
            return;
        }
        // A focused line of a `bug` question takes its keys first.
        if line_key(&e) {
            return;
        }
        let key = e.key();
        if e.ctrl_key() || e.meta_key() || e.alt_key() {
            return;
        }
        let target = e.target().and_then(|t| t.dyn_into::<HtmlElement>().ok());
        if e.repeat() {
            // Enter still held down from the answer must not press the
            // "Continue" that takes the focus after it.
            let ours = target.is_some_and(|el| el.closest(".battle").is_ok_and(|b| b.is_some()));
            if ours && key == "Enter" {
                e.prevent_default();
            }
            return;
        }
        if key == "Tab" {
            // Tab goes round inside the battle.
            if let Some(el) = root.try_get_untracked().flatten()
                && target.is_some_and(|t| el.contains(Some(&t)))
                && wrap_focus(&el, e.shift_key())
            {
                e.prevent_default();
            }
            return;
        }
        let side = match key.as_str() {
            "ArrowLeft" => -40.0,
            "ArrowRight" => 40.0,
            _ => 0.0,
        };
        if side != 0.0 {
            // The code of the focused option, when it is wider than it.
            if let Some(code) = target.and_then(|t| part(&t, ".tx")) {
                code.scroll_by_with_x_and_y(side, 0.0);
            }
            return;
        }
        let typing = target
            .as_ref()
            .is_some_and(|el| is_typing_target(&el.tag_name(), el.is_content_editable()));
        match battle_key(&key, typing) {
            BattleKey::Nothing => {}
            BattleKey::Coffee => act(&BattlePlay::drink),
            BattleKey::Enter => {
                // A focused button does its own thing.
                if target.is_some_and(|el| el.closest("button").ok().flatten().is_some()) {
                    return;
                }
                act(&|p| {
                    if *p.screen() == Screen::Rules {
                        if opening() {
                            return None;
                        }
                        p.begin();
                    } else {
                        p.go_on();
                    }
                    None
                });
            }
            BattleKey::Pick => act(&move |p| {
                let pick = p.key_pick(&key)?;
                p.answer(pick)
            }),
        }
    });
    on_cleanup(move || on_key.remove());

    // The frame of the screen: it is built once, and the parts fill it.
    view! {
        <div class="battle no-bub" node_ref=root role="dialog" aria-modal="true"
            aria-labelledby="bt-n" tabindex="-1" on:click=on_click>
            <div class="bt-stage">
                <canvas node_ref=canvas role="img" aria-label=label></canvas>
                <div class="bt-far bt-plate ui-panel"></div>
                <div class="bt-near bt-plate ui-panel"></div>
                <div class="bt-bub ui-panel" aria-hidden="true"></div>
                <b class="bt-hit" aria-hidden="true">"\u{2212}1"</b>
                <b class="bt-hurt" aria-hidden="true">{t(l, "battle-wrong-cost")}</b>
                <button class="bt-close ui-btn ui-square" type="button" data-act="close"
                    aria-label=t(l, "dialog-close")>
                    <Glyph icon=Icon::Close />
                </button>
            </div>
            <div class="bt-pan ui-panel">
                <div class="bt-top"></div>
                <div class="bt-mid ui-scroll" tabindex="-1" on:scroll=move |_| stage.ask()>
                    // The name, when the stage has no room for it.
                    <p class="bt-who">{who}</p>
                    <p class="bt-line" aria-hidden="true"></p>
                    <div class="bt-body"></div>
                </div>
                <span class="bt-more" aria-hidden="true"><Glyph icon=Icon::Down /></span>
                <div class="bt-foot"></div>
            </div>
            <p class="bt-live ui-hidden" aria-live="polite"></p>
        </div>
    }
}

/// Whether the panel starts again at its top left: on a new screen, attack or
/// question. The result of the one on screen leaves its code where it was.
fn starts_over(new_top: bool, new_moment: bool, play: &BattlePlay) -> bool {
    new_top || (new_moment && play.result().is_none())
}

/// The boxes of the panel whose code scrolls sideways, in the page's order.
fn code_boxes(root: &HtmlElement) -> Vec<HtmlElement> {
    let Ok(found) = root.query_selector_all(".bt-code, .qcode, .tx") else {
        return Vec::new();
    };
    (0..found.length())
        .filter_map(|i| found.item(i)?.dyn_into::<HtmlElement>().ok())
        .collect()
}

/// Writes the parts of the screen whose HTML changed, keeping the focus and,
/// within a turn, how far its code is scrolled. The panel goes back to the
/// top when something new is there to read.
fn write_parts(
    root: &HtmlElement,
    c: &Ctx,
    play: &BattlePlay,
    written: &mut [String; PARTS.len()],
    new_moment: bool,
) {
    let held = held_control(root);
    let mid = part(root, ".bt-mid");
    let top = mid.as_ref().map_or(0, |mid| mid.scroll_top());
    let sides: Vec<i32> = code_boxes(root).iter().map(|b| b.scroll_left()).collect();
    let mut new_top = false;
    let mut changed = false;
    for ((selector, write), old) in PARTS.iter().zip(written) {
        // Nothing new to say while an answer is on its way.
        if *selector == ".bt-live" && play.pending().is_some() {
            continue;
        }
        let mut html = String::new();
        write(&mut html, c, play);
        // Writing the same part again would only drop the focus, or say the
        // same words twice.
        if *old == html {
            continue;
        }
        if let Some(el) = part(root, selector) {
            el.set_inner_html(&html);
        }
        changed = true;
        new_top |= *selector == ".bt-top";
        *old = html;
    }
    if !changed {
        return;
    }
    // The focus first: the browser may scroll to what takes it.
    give_focus_back(root, held);
    let fresh = starts_over(new_top, new_moment, play);
    if let Some(mid) = mid {
        // The result's box is at the top: a player who had scrolled down to
        // the options must see it.
        let to_top = new_top || new_moment;
        mid.set_scroll_top(if to_top { 0 } else { top });
    }
    if !fresh {
        // The same boxes, written again: `zip` pairs each with its place.
        for (code, side) in code_boxes(root).iter().zip(sides) {
            code.set_scroll_left(side);
        }
    }
}

/// `?bossSheet` (debug builds only): every figure, in every pose and
/// frame, at 2× and 1×, and the generic figure in several palettes, for the
/// Designer's review.
#[cfg(debug_assertions)]
#[component]
pub fn BossSheet() -> impl IntoView {
    use crate::render::boss::{Frame, Pose};

    let root = NodeRef::<Div>::new();
    let search = window().location().search().unwrap_or_default();
    if search.contains("stage") {
        Effect::new(move |_| {
            if let Some(el) = root.get() {
                stage_sheet(&el, &search);
            }
        });
        return view! { <div class="bsheet" node_ref=root></div> };
    }
    let figures: Vec<(&str, &str, &str)> = vec![
        ("harbor-timeout", "core/networking", "Harbor Timeout"),
        ("jvm-golem", "java/jvm", "Heap Golem"),
        ("jvm-null-pointer", "java/jvm", "Hollow NullPointer"),
        ("library-n1", "core/data", "N+1 Librarian"),
        ("valley-context", "java/spring", "Contexto do Vale"),
        ("rust-compiler-gate", "rust/fundamentals", "Compiler Gate"),
        ("rust-borrow-warden", "rust/ownership", "Borrow Warden"),
        ("algo-sphinx", "core/algorithms", "Sphinx"),
        (
            "metro-black-friday",
            "core/system-design",
            "Metro Rush Hour",
        ),
    ];
    let mut out = String::from("<h2>Boss figures (debug sheet)</h2>");
    for (id, island, name) in &figures {
        out.push_str("<section><h3>");
        html::text(&mut out, &format!("{id} · {island} · \"{name}\""));
        out.push_str("</h3><div class=\"row\">");
        for pose in Pose::ALL {
            for f in 0..pose.frames() {
                out.push_str("<figure>");
                for zoom in [2, 1] {
                    out.push_str(&format!(
                        "<canvas data-b=\"{id}\" data-i=\"{island}\" data-nm=\"{name}\" data-p=\"{}\" data-f=\"{f}\" style=\"width:{side}px;height:{side}px\"></canvas>",
                        Pose::ALL.iter().position(|p| *p == pose).unwrap_or(0),
                        side = boss::SIZE * zoom,
                    ));
                }
                out.push_str(&format!("<figcaption>{pose:?} {f}</figcaption></figure>"));
            }
        }
        out.push_str("</div></section>");
    }
    Effect::new(move |_| {
        let Some(el) = root.get() else {
            return;
        };
        el.set_inner_html(&out);
        let Ok(list) = el.query_selector_all("canvas") else {
            return;
        };
        for k in 0..list.length() {
            let Some(canvas) = list
                .item(k)
                .and_then(|n| n.dyn_into::<HtmlCanvasElement>().ok())
            else {
                continue;
            };
            let get = |name: &str| canvas.get_attribute(name).unwrap_or_default();
            let Ok(boss) = BossId::new(get("data-b")) else {
                continue;
            };
            let look = BossLook::of(boss.as_str(), &get("data-i"), &get("data-nm"));
            let pose = Pose::ALL[get("data-p").parse::<usize>().unwrap_or(0).min(4)];
            let frame = Frame::still(pose, get("data-f").parse().unwrap_or(0));
            let Some(picture) = to_canvas(&boss::standing(&look, frame)) else {
                continue;
            };
            // The styles show its pixels large and sharp.
            canvas.set_width(picture.width());
            canvas.set_height(picture.height());
            if let Some(ctx) = crate::render::cache::context(&canvas) {
                let _ = ctx.draw_image_with_html_canvas_element(&picture, 0.0, 0.0);
            }
        }
    });
    view! { <div class="bsheet" node_ref=root></div> }
}

/// `?bossSheet&stage=cases` or `&stage=moments` (debug builds only): the
/// battle's stage, for the Designer's review. `cases` has one to four
/// players against a boss and one against another player; `moments` has
/// every picture of every moment side by side.
///
/// More of the address: `w`, `h` (alone) and `gh` (group), the stage's size
/// in CSS pixels; `night`; `still`, reduced motion; `places`, an outline
/// around each place the screens get; `boss`, `library-n1` or
/// `harbor-timeout`; for `moments`, `n` players, `target`, the number of the
/// one in turn, and `far=player`.
#[cfg(debug_assertions)]
fn stage_sheet(root: &web_sys::Element, search: &str) {
    use crate::render::battle_stage::moments::{Moment, shown};
    use crate::render::battle_stage::painter::BattleStage;
    use crate::render::battle_stage::{Far, Near, Scene, View};

    let get = |name: &str| {
        let pairs = search.trim_start_matches('?').split('&');
        pairs
            .map(|pair| pair.split_once('=').unwrap_or((pair, "")))
            .find(|(key, _)| *key == name)
            .map(|(_, value)| value)
    };
    let number = |name: &str, or: f64| get(name).and_then(|v| v.parse().ok()).unwrap_or(or);
    let w = number("w", 1000.0);
    let alone_h = number("h", 520.0);
    let group_h = number("gh", 380.0);
    let night = get("night").is_some();
    let still = get("still").is_some();

    let person = |hair, hair_color, skin, shirt, cap| Look {
        hair,
        hair_color,
        skin,
        shirt,
        cap,
        glasses: false,
        beard: false,
    };
    let people = [
        person(0, 2, 1, 1, false),
        person(1, 0, 2, 0, false),
        person(2, 1, 3, 2, false),
        person(0, 3, 1, 3, true),
    ];
    let boss = |id: &str, name: &str| {
        let look = BossLook::of(id, "java/jvm", name);
        BossId::new(id).ok().map(|id| (id, look))
    };
    let (Some(golem), Some(pointer)) = (
        boss("jvm-golem", "Heap Golem"),
        boss("jvm-null-pointer", "Hollow NullPointer"),
    ) else {
        return;
    };
    // `boss`, by id; the island gives the colours of a boss with no figure.
    let chosen = match get("boss") {
        Some("library-n1") => Some(("library-n1", "core/data", "N+1 Librarian")),
        Some("harbor-timeout") => Some(("harbor-timeout", "core/networking", "Harbor Timeout")),
        _ => None,
    }
    .and_then(|(id, island, name)| {
        let look = BossLook::of(id, island, name);
        BossId::new(id).ok().map(|id| (id, look))
    });
    let boss_for = |n: usize| {
        let own = if n == 1 { &golem } else { &pointer };
        let (id, look) = chosen.as_ref().unwrap_or(own);
        Far::Boss { id, look }
    };
    let rival = Far::Player(people[1]);

    root.set_inner_html("<h2>Battle stage (debug sheet)</h2>");
    let mut stage = BattleStage::default();
    let mut add = |far: Far, n: usize, target: usize, moment: Moment, now: f64, text: &str| {
        let Some(near) = Near::new(&people[..n.min(people.len())]) else {
            return;
        };
        let scene = Scene {
            view: View {
                w,
                h: if n == 1 { alone_h } else { group_h },
                dpr: window().device_pixel_ratio(),
            },
            night,
            far,
            near: &near,
            target,
            moment,
            since: 0.0,
            now,
            still,
        };
        let _ = stage_figure(root, &mut stage, &scene, get("places").is_some(), text);
    };
    if get("stage") != Some("moments") {
        for n in 1..=Near::MOST {
            let text = format!("{n} against a boss");
            add(boss_for(n), n, n - 1, Moment::Idle, 0.0, &text);
        }
        add(rival, 1, 0, Moment::Idle, 0.0, "1 against another player");
        return;
    }
    let n = (number("n", 1.0) as usize).clamp(1, Near::MOST);
    let target = number("target", 1.0) as usize;
    let player = get("far") == Some("player");
    let far = if player { rival } else { boss_for(n) };
    for moment in Moment::ALL {
        // Each picture of the moment once, at the first time it shows.
        let mut seen = Vec::new();
        for ms in (0..2500).step_by(10) {
            let now = f64::from(ms);
            let mut looks = shown(moment, !player, 0.0, now, still);
            // Not something to see.
            looks.moving = false;
            if !seen.contains(&looks) {
                seen.push(looks);
                let text = format!("{moment:?}, {ms} ms");
                add(far, n, target.saturating_sub(1), moment, now, &text);
            }
        }
    }
}

/// One stage of the sheet with its caption, and the outlines of its places.
#[cfg(debug_assertions)]
fn stage_figure(
    root: &web_sys::Element,
    stage: &mut crate::render::battle_stage::painter::BattleStage,
    scene: &crate::render::battle_stage::Scene,
    places: bool,
    text: &str,
) -> Result<(), wasm_bindgen::JsValue> {
    let new = |tag: &str| document().create_element(tag);
    let (w, h) = (scene.view.w, scene.view.h);
    let figure = new("figure")?;
    figure.set_attribute(
        "style",
        &format!("position:relative;display:inline-block;margin:0 8px 8px 0;width:{w}px"),
    )?;
    let canvas: HtmlCanvasElement = new("canvas")?.unchecked_into();
    canvas.set_attribute("style", &format!("display:block;width:{w}px;height:{h}px"))?;
    let moving = stage.paint(&canvas, scene);
    figure.append_child(&canvas)?;
    if places {
        let p = stage.layout(scene).places;
        let mut all = vec![
            ("far plate", p.far_plate),
            ("near plate", p.near_plate),
            ("close", p.close),
        ];
        all.extend(p.far_damage.map(|a| ("-1", a)));
        all.extend(p.near_damage.map(|a| ("-25", a)));
        all.extend(p.tags.into_iter().flatten().map(|a| ("tag", a)));
        all.extend(p.far_tag.map(|a| ("tag", a)));
        all.extend(p.balloon.map(|a| ("balloon", a)));
        for (name, a) in all {
            let outline = new("div")?;
            outline.set_text_content(Some(name));
            outline.set_attribute(
                "style",
                &format!(
                    "position:absolute;box-sizing:border-box;left:{}px;top:{}px;width:{}px;height:{}px;border:1px solid #fff;background:rgba(16,14,40,.6);color:#fff;font:11px monospace;overflow:hidden",
                    a.x, a.y, a.w, a.h
                ),
            )?;
            figure.append_child(&outline)?;
        }
    }
    let caption = new("figcaption")?;
    let more = if moving { "asks for more" } else { "at rest" };
    caption.set_text_content(Some(&format!("{text} · {w} × {h} · {more}")));
    figure.append_child(&caption)?;
    root.append_child(&figure)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use lambdaria_shared::content::MasterId;
    use lambdaria_shared::protocol::{BossRefusal, ServerMsg};

    use super::*;
    use crate::css;
    use crate::render::battle_stage::moments::Moment;

    /// Every part of the screen, one after the other.
    fn screen_html(c: &Ctx, play: &BattlePlay) -> String {
        let mut out = String::new();
        for (_, write) in PARTS {
            write(&mut out, c, play);
        }
        out
    }

    /// A technique with its id for a name.
    fn id_as_name(id: &TechniqueId) -> String {
        id.to_string()
    }

    /// What an account of no track sees of the boss of `info`.
    fn ctx(info: &BattleInfo) -> Ctx<'_> {
        Ctx {
            l: Lang::En,
            info,
            you: "Ana",
            guest: false,
            track: info.island.track(),
            mine: None,
            technique: &id_as_name,
            missing: Vec::new(),
            opened: None,
            report: Spot::Nothing,
            group: None,
        }
    }

    fn golem() -> BattleInfo {
        BattleInfo {
            boss: BossId::new("jvm-golem").unwrap(),
            name: "JVM Golem".to_string(),
            island: IslandRef::try_from("java/jvm".to_string()).unwrap(),
            island_name: "JVM".to_string(),
            island_n: 1,
        }
    }

    /// A card without a ticket.
    fn card<'a>(format: AttackFormat, name: &'a str, title: &'a str, text: &'a str) -> Card<'a> {
        Card {
            format,
            name,
            title,
            text,
            ticket: None,
        }
    }

    #[test]
    fn counter_text() {
        let attack = Count::of_turn(2, 4, 1).unwrap();
        let question = Count::of_turn(3, 5, 2).unwrap();
        assert_eq!(super::counter_text(Lang::En, attack), "Attack 2 of 4");
        assert_eq!(super::counter_text(Lang::Pt, attack), "Ataque 2 de 4");
        assert_eq!(super::counter_text(Lang::En, question), "question 3 of 5");
        assert_eq!(super::counter_text(Lang::Pt, question), "pergunta 3 de 5");
        // The panel's header carries it, next to the kind of the attack.
        let html = play_screen(&attacked(AttackFormat::Stack));
        assert!(html.contains("Exception</h3><span class=\"ui-chip\">Attack 1 of 4</span>"));
    }

    #[test]
    fn ticket_header_fields() {
        // The server's fields win over the text.
        let ticket = TicketView {
            id: Some("INC-6120".to_string()),
            severity: Some("SEV-2".to_string()),
            body: "Customers get 403.".to_string(),
        };
        let text = "INC-6120 · SEV-2 · Customers get 403.";
        let (tags, body) = ticket_header(Some(&ticket), text);
        assert_eq!(
            tags,
            [
                ("sev", "SEV-2".to_string()),
                ("svc", "INC-6120".to_string())
            ]
        );
        assert_eq!(body, "Customers get 403.");
        // Only a severity: one tag; neither: the body alone.
        let only_sev = TicketView {
            id: None,
            severity: Some("SEV-3".to_string()),
            body: "The batch is off.".to_string(),
        };
        let (tags, _) = ticket_header(Some(&only_sev), "SEV-3 · The batch is off.");
        assert_eq!(tags, [("sev", "SEV-3".to_string())]);
        let plain = TicketView {
            id: None,
            severity: None,
            body: "PR-902 · In review".to_string(),
        };
        let (tags, body) = ticket_header(Some(&plain), "PR-902 · In review");
        assert!(tags.is_empty());
        assert_eq!(body, "PR-902 · In review");
        // An older server: read from the text.
        let (tags, body) = ticket_header(None, "INC-1 · SEV-2 · Body");
        assert_eq!(
            tags,
            [("sev", "SEV-2".to_string()), ("svc", "INC-1".to_string())]
        );
        assert_eq!(body, "Body");
        // On the card, above the title.
        let mut out = String::new();
        let shown = Card {
            ticket: Some(&ticket),
            ..card(AttackFormat::Ticket, "Fog", "Login fails", text)
        };
        card_html(&mut out, Lang::En, &shown);
        let head = out
            .find("<div class=\"tk-h\"><span class=\"sev\">SEV-2</span><span class=\"svc\">INC-6120</span></div>")
            .expect("the header");
        assert!(head < out.find("<h4 class=\"tk-t\">").unwrap());
        assert!(out.contains("Customers get 403.</span></p>"));
        assert!(!out.contains("INC-6120 ·"), "the header is not repeated");
    }

    /// The screen of a phase 2 choice with these options and this code, for
    /// a boss of the Java track.
    fn choice_screen(options: &[&str], snippet: Option<&str>, lang: Option<&str>) -> String {
        let view = QuestionView::Choice {
            q: Some("Which one?".to_string()),
            options: options.iter().map(|o| o.to_string()).collect(),
            snippet: snippet.map(str::to_string),
            lang: lang.map(str::to_string),
        };
        play_screen(&asked(view))
    }

    /// A fight at full health, on a phase 2 question.
    fn asked(view: QuestionView) -> BattlePlay {
        let boss = BossId::new("jvm-golem").unwrap();
        let (mut play, _) = BattlePlay::start(boss.clone());
        play.on_server(&lambdaria_shared::protocol::ServerMsg::BossStarted {
            boss,
            state: lambdaria_shared::battle::BattleState {
                hp: 100,
                coffees: 2,
                boss_life: 2,
                total: 6,
                phase: 2,
            },
            lines: None,
        });
        play.on_server(&lambdaria_shared::protocol::ServerMsg::BossTurn {
            view: BossView::Question {
                id: lambdaria_shared::content::QuestionId::new("q1").unwrap(),
                view,
            },
            n: 1,
            of: 2,
            phase: 2,
        });
        play.begin();
        play
    }

    /// The screen of `play`.
    fn play_screen(play: &BattlePlay) -> String {
        screen_html(&ctx(&golem()), play)
    }

    /// A fight on its first attack, one of four, with two techniques.
    fn attacked(format: AttackFormat) -> BattlePlay {
        let boss = BossId::new("jvm-golem").unwrap();
        let (mut play, _) = BattlePlay::start(boss.clone());
        play.on_server(&lambdaria_shared::protocol::ServerMsg::BossStarted {
            boss,
            state: lambdaria_shared::battle::BattleState {
                hp: 50,
                coffees: 2,
                boss_life: 6,
                total: 6,
                phase: 1,
            },
            lines: None,
        });
        let technique = |id: &str| TechniqueId::new(id).unwrap();
        play.on_server(&lambdaria_shared::protocol::ServerMsg::BossTurn {
            view: BossView::Attack {
                id: "a1".to_string(),
                format,
                name: "Null Ray".to_string(),
                title: String::new(),
                text: "INC-1 · SEV-2 · The mill stopped.".to_string(),
                options: vec![technique("t1"), technique("t2")],
                ticket: None,
            },
            n: 1,
            of: 4,
            phase: 1,
        });
        play.begin();
        play
    }

    /// The parts of the screen that a change of the fight writes again.
    fn rewritten(before: &BattlePlay, after: &BattlePlay) -> Vec<&'static str> {
        let info = golem();
        let c = ctx(&info);
        let html = |write: fn(&mut String, &Ctx, &BattlePlay), play: &BattlePlay| {
            let mut out = String::new();
            write(&mut out, &c, play);
            out
        };
        PARTS
            .into_iter()
            .filter(|(_, write)| html(*write, before) != html(*write, after))
            .map(|(part, _)| part)
            .collect()
    }

    /// An answer on its way changes the answers and the coffee, never the
    /// header, the plates or what a screen reader is told.
    #[test]
    fn an_answer_writes_only_its_own_parts_again() {
        let before = attacked(AttackFormat::Stack);
        let mut after = before.clone();
        let pick = after.key_pick("2").expect("the second technique");
        assert!(after.answer(pick).is_some());
        let parts = rewritten(&before, &after);
        assert!(parts.contains(&".bt-body"));
        for part in [".bt-far", ".bt-near", ".bt-bub", ".bt-top", ".bt-live"] {
            assert!(!parts.contains(&part), "{part}");
        }
        // The answers are off but still there, for the focus to stay on.
        let html = play_screen(&after);
        assert_eq!(html.matches("data-tech=").count(), 2);
        assert!(html.contains("<button class=\"bt-opt sent\""));
        assert!(!html.contains(" disabled"));
        // A second one does nothing.
        assert_eq!(after.key_pick("1"), None);
    }

    #[test]
    fn a_blow_opens_an_attack_and_not_a_question() {
        assert_eq!(moment_of(&attacked(AttackFormat::Log)), Moment::Attack);
        let question = asked(QuestionView::Choice {
            q: None,
            options: vec!["a".to_string(), "b".to_string()],
            snippet: None,
            lang: None,
        });
        assert_eq!(moment_of(&question), Moment::Idle);
        let (waiting, _) = BattlePlay::start(BossId::new("jvm-golem").unwrap());
        assert_eq!(moment_of(&waiting), Moment::Idle);
    }

    /// The server's answer to the pick on its way, with the health after it.
    fn answered(play: &mut BattlePlay, right: bool, reveal: BossPick, hp: u8) {
        let mut state = play.state().expect("a fight");
        state.hp = hp;
        play.on_server(&ServerMsg::BossResult {
            right,
            reveal,
            why: "It only waits.".to_string(),
            state,
        });
    }

    /// A coffee that heals 25.
    fn coffee(play: &mut BattlePlay) {
        let mut state = play.state().expect("a fight");
        state.hp += 25;
        state.coffees -= 1;
        play.on_server(&ServerMsg::BossCoffee { healed: 25, state });
    }

    /// A fight whose first attack was answered wrong: 75 of health left.
    fn hurt() -> BattlePlay {
        let mut play = attacked(AttackFormat::Stack);
        let pick = play.key_pick("1").expect("the first technique");
        assert!(play.answer(pick).is_some());
        let right = BossPick::Technique(TechniqueId::new("t2").unwrap());
        answered(&mut play, false, right, 75);
        play
    }

    /// One part of the screen of `play`.
    fn part_html(write: fn(&mut String, &Ctx, &BattlePlay), play: &BattlePlay) -> String {
        let mut out = String::new();
        write(&mut out, &ctx(&golem()), play);
        out
    }

    #[test]
    fn a_coffee_after_a_result_is_told_without_the_result() {
        let mut play = hurt();
        assert!(part_html(live_html, &play).contains("It only waits."));
        coffee(&mut play);
        let told = part_html(live_html, &play);
        let line = coffee_line(Lang::En, &play).expect("a coffee");
        let mut escaped = String::new();
        html::text(&mut escaped, &line);
        assert_eq!(told.matches(&escaped).count(), 1, "{told}");
        assert!(!told.contains("It only waits."), "said already: {told}");
    }

    #[test]
    fn a_coffee_takes_the_lost_health_off_the_bar() {
        let mut play = hurt();
        assert!(part_html(near_html, &play).contains("<s></s>"));
        coffee(&mut play);
        let bar = part_html(near_html, &play);
        assert!(bar.contains("width:100%"), "{bar}");
        assert!(!bar.contains("<s>"), "{bar}");
    }

    /// The styles hide a balloon with nothing in it.
    #[test]
    fn a_lost_fight_shows_and_says_nothing_of_its_turn() {
        let mut play = hurt();
        play.on_disconnect();
        assert_eq!(part_html(say_html, &play), "");
        assert!(!play_screen(&play).contains("It only waits."));

        let (waiting, _) = BattlePlay::start(BossId::new("jvm-golem").unwrap());
        assert_eq!(part_html(say_html, &waiting), "");
        let rules = css::rules(&css::read("styles/battle.css"));
        let hidden = css::rules_for(&rules, ".bt-stage > .bt-bub:empty");
        assert!(hidden.iter().any(|r| r.value("display") == Some("none")));
    }

    #[test]
    fn a_result_and_a_refusal_keep_the_code_in_place() {
        let mut play = attacked(AttackFormat::Stack);
        assert!(starts_over(true, true, &play), "a new screen");
        assert!(starts_over(false, true, &play), "a new attack");
        assert!(!starts_over(false, false, &play), "a coffee or a refusal");
        play = hurt();
        assert!(!starts_over(false, true, &play), "its result");
        play.on_disconnect();
        assert!(starts_over(true, true, &play));
    }

    #[test]
    fn bug_lines_take_the_focus_until_the_result() {
        let stops = |play: &BattlePlay| {
            let html = play_screen(play);
            let off = html.contains("role=\"group\" aria-disabled=\"true\"");
            let lines = html.matches("tabindex=\"0\" role=\"button\"").count();
            (lines, off)
        };
        let mut play = asked(QuestionView::Bug {
            q: None,
            code: "a();\nb();".to_string(),
            lang: None,
            nature: None,
        });
        let line = |n| BossPick::Answer(Pick::Line(n));
        assert_eq!(stops(&play), (2, false));
        for reason in [BossRefusal::SlowDown, BossRefusal::InvalidPick] {
            assert!(play.answer(line(1)).is_some());
            assert_eq!(stops(&play), (2, true), "on its way");
            assert!(play.answer(line(2)).is_none(), "one at a time");
            play.on_server(&ServerMsg::BossRefused { reason, line: None });
            assert_eq!(stops(&play), (2, false), "refused: pick again");
        }
        assert!(play.answer(line(1)).is_some());
        answered(&mut play, true, line(1), 100);
        assert_eq!(stops(&play), (0, false));
    }

    /// The screen is written again only when its HTML changes, so a key with
    /// nothing to do leaves the focus on the line.
    #[test]
    fn a_key_with_nothing_to_do_keeps_the_screen() {
        let mut play = asked(QuestionView::Bug {
            q: None,
            code: "a();\nb();".to_string(),
            lang: None,
            nature: None,
        });
        let before = play_screen(&play);
        assert_eq!(play.key_pick("1"), None);
        assert!(play.drink().is_none(), "full health");
        assert_eq!(play_screen(&play), before);
    }

    #[test]
    fn options_with_line_breaks_are_code() {
        let one_line = ["list.map(f)".to_string(), "list".to_string()];
        assert_eq!(choice_code(Some("kotlin"), &one_line, "java"), None);
        assert_eq!(choice_code(None, &one_line, "java"), None);
        let multi = ["a();\nb();".to_string(), "a();".to_string()];
        assert_eq!(choice_code(Some("kotlin"), &multi, "java"), Some("kotlin"));
        // No language in the view: the boss's track's.
        assert_eq!(choice_code(None, &multi, "java"), Some("java"));

        for snippet in [None, Some("start();")] {
            let html = choice_screen(&["a();\nb();", "a();"], snippet, Some("kotlin"));
            assert!(html.contains("<div class=\"bt-opts two code\" role=\"group\">"));
            assert!(html.contains("<span class=\"cl\""), "drawn as code lines");
            assert!(html.contains("Pick the right snippet."));
            assert!(html.contains("question 1 of 2"));
        }
    }

    #[test]
    fn choice_code_shows_between_question_and_options() {
        let html = choice_screen(
            &["60", "-60"],
            Some("if (a < b) {\n    <b>();\n}\n"),
            Some("java"),
        );
        let question = html.find("Which one?").unwrap();
        let block = html
            .find("<div class=\"qcode snip\" tabindex=\"0\" role=\"group\" aria-label=\"Code\">")
            .expect("the code block");
        let options = html
            .find("<div class=\"bt-opts two\" role=\"group\">")
            .unwrap();
        assert!(question < block && block < options);
        let code = &html[block..options];
        assert_eq!(code.matches("<div class=\"l\"").count(), 3, "{code}");
        assert!(code.contains("&lt;") && !code.contains("<b>"), "{code}");
        // It is read, not picked.
        assert!(!code.contains("pick") && !code.contains("data-opt"));
        // One-line options next to code are plain text, on their number keys.
        assert!(!html.contains("two code"));
        assert!(!html.contains("Pick the right snippet."));
        assert!(html.contains("aria-keyshortcuts=\"2\""));
    }

    #[test]
    fn choice_without_code_has_no_block() {
        let plain = choice_screen(&["a", "b"], None, None);
        assert!(!plain.contains("qcode"));
        for blank in ["", "\n", "  \n\t\n"] {
            assert_eq!(choice_screen(&["a", "b"], Some(blank), None), plain);
        }
    }

    /// An option that is one line of code is plain text: every character of
    /// it is there, escaped, and only backticks style a piece.
    #[test]
    fn one_line_code_options_lose_no_character() {
        let whole = [
            (r#"say("hi", 'x')"#, "say(&quot;hi&quot;, &#39;x&#39;)"),
            ("max_wait_ms = 5", "max_wait_ms = 5"),
            ("self.__total__", "self.__total__"),
            ("def f(*args):", "def f(*args):"),
            ("a * b * c", "a * b * c"),
            ("a < b && c", "a &lt; b &amp;&amp; c"),
            ("f\"{x!r}\"", "f&quot;{x!r}&quot;"),
            ("  two  spaces", "  two  spaces"),
        ];
        for (option, escaped) in whole {
            let html = choice_screen(&[option, "other"], Some("start();"), Some("python"));
            let shown = format!("<span class=\"tx\"><span class=\"\">{escaped}</span></span>");
            assert!(html.contains(&shown), "{shown} in {html}");
        }
        let html = choice_screen(&["Use `fmt` here"], Some("start();"), Some("java"));
        assert!(html.contains("<span class=\"mc\">fmt</span>"));
    }

    /// The mark in words is out of the box that scrolls: scrolled code would
    /// take it along and cut it.
    #[test]
    fn the_mark_of_an_option_does_not_scroll_with_its_code() {
        let mut play = asked(QuestionView::Choice {
            q: None,
            options: vec!["a();\nb();".to_string(), "c();\nd();".to_string()],
            snippet: None,
            lang: Some("java".to_string()),
        });
        let pick = play.key_pick("1").expect("the first option");
        assert!(play.answer(pick).is_some());
        answered(&mut play, false, BossPick::Answer(Pick::Option(1)), 75);
        let html = play_screen(&play);
        for mark in ["Your pick", "Right answer"] {
            // Closed before the mark: the last piece of code, its line and
            // the box that scrolls. Two would also pass with the mark inside.
            let after = format!("</span></span></span><small>{mark}</small></span>");
            assert!(html.contains(&after), "{after} in {html}");
        }
    }

    #[test]
    fn the_boss_line_shows_in_the_text_box() {
        let boss = BossId::new("jvm-golem").unwrap();
        let (mut play, _) = BattlePlay::start(boss.clone());
        play.on_server(&lambdaria_shared::protocol::ServerMsg::BossStarted {
            boss: boss.clone(),
            state: lambdaria_shared::battle::BattleState {
                hp: 100,
                coffees: 2,
                boss_life: 6,
                total: 6,
                phase: 1,
            },
            lines: Some(lambdaria_shared::study::BossLines {
                start: "Your heap is <mine>.".to_string(),
                phase2: "Now, theory.".to_string(),
                defeat: "I fall.".to_string(),
                victory: "Back to the docs.".to_string(),
            }),
        });
        let line = "<b>JVM Golem</b><span>Your heap is &lt;mine&gt;.</span>";
        let html = play_screen(&play);
        assert_eq!(html.matches(line).count(), 2, "balloon and panel: {html}");
        assert!(!html.contains("<mine>"), "escaped");
    }

    #[test]
    fn a_question_can_be_reported_under_its_result() {
        let info = golem();
        let play = asked(QuestionView::Choice {
            q: None,
            options: vec!["a".to_string(), "b".to_string()],
            snippet: None,
            lang: None,
        });
        // Book ch. 5 (struct update): the same screen, with another spot.
        let html = |report: Spot| {
            let c = Ctx {
                report,
                ..ctx(&info)
            };
            let mut out = String::new();
            body_html(&mut out, &c, &play);
            out
        };
        assert!(!html(Spot::Nothing).contains("data-question"));
        assert!(html(Spot::Button).contains("data-act=\"question\""));
        assert!(html(Spot::Sent).contains("question-thanks"));
    }

    #[test]
    fn a_line_with_the_boss_name_does_not_repeat_it() {
        let boss = BossId::new("jvm-golem").unwrap();
        let locked = |line: &str| {
            let (mut play, _) = BattlePlay::start(boss.clone());
            play.on_server(&ServerMsg::BossRefused {
                reason: BossRefusal::Locked {
                    missing: Missing::Masters(Vec::new()),
                },
                line: Some(line.to_string()),
            });
            play
        };
        let named = locked("JVM Golem: not yet.");
        assert_eq!(
            part_html(say_html, &named),
            "<span>JVM Golem: not yet.</span>"
        );
        assert_eq!(
            part_html(live_html, &named).matches("JVM Golem").count(),
            part_html(live_html, &locked("Not yet."))
                .matches("JVM Golem")
                .count(),
            "the line's own name, or the one put before it"
        );
        // Another word that only begins like the name.
        let other = locked("JVM Golems never sleep.");
        assert!(part_html(say_html, &other).starts_with("<b>JVM Golem</b>"));
    }

    #[test]
    fn attack_card_lines_classified() {
        let stack = "java.net.ConnectException: Connection refused\n    at com.example.orders.InventoryClient.reserve(InventoryClient.java:58)\n    at java.base/sun.nio.ch.Net.connect0(Native Method)\nCaused by: java.io.IOException: closed\n    ... 12 more";
        let lines = card_lines(AttackFormat::Stack, stack);
        assert_eq!(
            lines[0],
            CardLine::Exception {
                name: "java.net.ConnectException:".to_string(),
                rest: " Connection refused".to_string()
            }
        );
        assert_eq!(
            lines[1],
            CardLine::At {
                method: "com.example.orders.InventoryClient.reserve".to_string(),
                file: Some("InventoryClient.java:58".to_string())
            }
        );
        assert!(matches!(&lines[2], CardLine::At { file: Some(f), .. } if f == "Native Method"));
        assert_eq!(
            lines[3],
            CardLine::CausedBy("java.io.IOException: closed".to_string())
        );
        assert_eq!(lines[4], CardLine::More("... 12 more".to_string()));

        let log = "15:02 INFO load: 900 req/s\n15:04 ERROR connect refused\n21:41:07.120 WARN app-3 slow\nerror[E0382]: borrow of moved value";
        let lines = card_lines(AttackFormat::Log, log);
        assert!(
            matches!(&lines[0], CardLine::Log { level: Level::Info, time, msg } if time == "15:02" && msg == "load: 900 req/s")
        );
        assert!(matches!(
            &lines[1],
            CardLine::Log {
                level: Level::Error,
                ..
            }
        ));
        assert!(
            matches!(&lines[2], CardLine::Log { level: Level::Warn, time, .. } if time == "21:41:07.120")
        );
        assert_eq!(
            lines[3],
            CardLine::Plain("error[E0382]: borrow of moved value".to_string())
        );

        // The HTML: the hanging `at` lines and the coloured levels.
        let mut out = String::new();
        card_html(
            &mut out,
            Lang::En,
            &card(AttackFormat::Stack, "Refused <dock>", "orders-api", stack),
        );
        assert!(out.contains("<div class=\"sl at\"><span class=\"kw\">at</span>"));
        assert!(out.contains("com.example.orders.InventoryClient.reserve"));
        assert!(
            out.contains("Refused &lt;dock&gt;"),
            "server text is escaped"
        );
        assert!(out.contains("aria-label=\"Exception: Refused"));
        assert!(out.contains("<span class=\"kw2\">Caused by:</span>"));
        let mut pt = String::new();
        card_html(
            &mut pt,
            Lang::Pt,
            &card(AttackFormat::Stack, "x", "y", stack),
        );
        assert!(pt.contains("<span class=\"kw2\">Causado por:</span>"));
        assert_eq!(t(Lang::Pt, "battle-caused-by"), "Causado por:");
        let mut out = String::new();
        card_html(
            &mut out,
            Lang::En,
            &card(AttackFormat::Log, "Dock", "", log),
        );
        assert!(out.contains("<span class=\"lv lv-error\">ERROR</span>"));
        assert!(out.contains("<span class=\"lv lv-warn\">WARN</span>"));

        // A ticket: its tags, the title and the text.
        let (tags, body) = ticket_parts("INC-4930 · SEV-3 · The database moved · far away.");
        assert_eq!(tags, ["INC-4930", "SEV-3"]);
        assert_eq!(body, "The database moved · far away.");
        let (tags, body) = ticket_parts("Draft post · Cause: unknown");
        assert!(tags.is_empty());
        assert_eq!(body, "Draft post · Cause: unknown");
        let mut out = String::new();
        card_html(
            &mut out,
            Lang::Pt,
            &card(
                AttackFormat::Ticket,
                "Neblina",
                "On Call · Slow",
                "INC-1 · SEV-2 · Body",
            ),
        );
        assert!(out.contains("<span class=\"sev\">SEV-2</span><span class=\"svc\">INC-1</span>"));
        assert_eq!(t(Lang::Pt, kind_of(AttackFormat::Ticket).1), "Chamado");
        assert!(out.contains("<h4 class=\"tk-t\">"));
    }

    /// A long line scrolls sideways: a name or an address cut in two reads
    /// as two.
    #[test]
    fn code_options_never_break_a_line() {
        for code in [
            "var x = f(a, b);",
            "HttpRequest.newBuilder(uri).build()",
            "x = 1.5;",
            "g(\"x, y\")",
        ] {
            let mut out = String::new();
            code_option(&mut out, code, "text");
            assert!(!out.contains('\u{200b}') && !out.contains("<wbr>"), "{out}");
            assert_eq!(out.matches("class=\"cl\"").count(), 1);
        }
        let mut out = String::new();
        code_option(&mut out, "    if (a)\n        b();", "java");
        assert!(out.starts_with("<span class=\"cl\" style=\"padding-left:0ch\">"));
        assert!(out.contains("padding-left:4ch"), "the indent inside stays");
    }

    #[test]
    fn a_long_quoted_url_stays_whole() {
        let mut out = String::new();
        code_option(&mut out, "f(\"https://a.example/b\");", "java");
        assert!(out.contains("https://a.example/b"), "{out}");
    }

    #[test]
    fn a_locked_boss_names_its_masters_in_the_players_track() {
        let master = MasterOutline {
            id: MasterId::new("money").unwrap(),
            title: "Money in Java".to_string(),
            // Book ch. 8 (collections): `from` builds the map of one entry.
            track_titles: BTreeMap::from([(Track::Rust, "Money in Rust".to_string())]),
            npc: "Leo".to_string(),
            npc_look: None,
            required_chapters: 1,
            has_extra: false,
            techniques: Vec::new(),
        };
        let info = BattleInfo {
            boss: BossId::new("lag-wraith").unwrap(),
            name: "Lag Wraith".to_string(),
            island: IslandRef::try_from("core/networking".to_string()).unwrap(),
            island_name: "Networking".to_string(),
            island_n: 1,
        };
        for (mine, title) in [
            (Some(Track::Rust), "<span class=\"\">Money in Rust</span>"),
            (Some(Track::Java), "<span class=\"\">Money in Java</span>"),
            (None, "<span class=\"\">Money in Java</span>"),
        ] {
            let c = Ctx {
                guest: mine.is_none(),
                mine,
                missing: vec![&master],
                // Book ch. 5 (struct update): the rest as `ctx` has it.
                ..ctx(&info)
            };
            let mut out = String::new();
            lock_list_html(&mut out, &c);
            assert!(out.contains(title), "{mine:?}: {out}");
        }
    }

    #[test]
    fn a_group_is_offered_from_the_arena_only() {
        let boss = BossId::new("lag-wraith").unwrap();
        let (mut play, _) = BattlePlay::start(boss.clone());
        play.on_server(&lambdaria_shared::protocol::ServerMsg::BossStarted {
            boss,
            state: lambdaria_shared::battle::BattleState {
                hp: 100,
                coffees: 2,
                boss_life: 3,
                total: 3,
                phase: 1,
            },
            lines: None,
        });
        assert_eq!(*play.screen(), Screen::Rules);
        let info = BattleInfo {
            boss: BossId::new("lag-wraith").unwrap(),
            name: "Lag Wraith".to_string(),
            island: IslandRef::try_from("core/networking".to_string()).unwrap(),
            island_name: "Networking".to_string(),
            island_n: 1,
        };
        let offered = |group: Option<bool>| {
            let c = Ctx {
                group,
                ..ctx(&info)
            };
            let (mut body, mut foot) = (String::new(), String::new());
            body_html(&mut body, &c, &play);
            foot_html(&mut foot, &c, &play);
            (body, foot)
        };
        let (body, foot) = offered(None);
        assert!(!body.contains("bt-group") && !foot.contains("data-act=\"group\""));
        let (body, foot) = offered(Some(false));
        assert!(body.contains("one shared health"), "{body}");
        let (group, start) = (
            foot.find("data-act=\"group\""),
            foot.find("data-act=\"start\""),
        );
        assert!(group.is_some() && group < start, "{foot}");
        assert!(foot.contains("Fight with others"), "{foot}");
        assert!(foot.contains("aria-keyshortcuts=\"Enter\"") && !foot.contains("aria-busy"));
        // Asked for: both wait for the answer.
        let (_, foot) = offered(Some(true));
        assert!(
            foot.contains("data-act=\"group\" aria-busy=\"true\""),
            "{foot}"
        );
        assert_eq!(foot.matches("ui-load").count(), 1, "{foot}");
        assert!(
            foot.contains("data-act=\"start\" aria-disabled=\"true\""),
            "{foot}"
        );
    }

    #[test]
    fn the_coffee_is_off_until_it_can_heal() {
        let boss = BossId::new("lag-wraith").unwrap();
        let (mut play, _) = BattlePlay::start(boss.clone());
        play.on_server(&lambdaria_shared::protocol::ServerMsg::BossStarted {
            boss,
            state: lambdaria_shared::battle::BattleState {
                hp: 100,
                coffees: 2,
                boss_life: 3,
                total: 3,
                phase: 1,
            },
            lines: None,
        });
        assert_eq!(*play.screen(), Screen::Rules);
        let info = BattleInfo {
            boss: BossId::new("lag-wraith").unwrap(),
            name: "Lag Wraith".to_string(),
            island: IslandRef::try_from("core/networking".to_string()).unwrap(),
            island_name: "Networking".to_string(),
            island_n: 1,
        };
        let mut foot = String::new();
        foot_html(&mut foot, &ctx(&info), &play);
        assert!(foot.contains("data-act=\"start\""));
        assert!(!foot.contains("coffee"), "none before the fight");

        // At full health it is off, and says why; hurt, it is on.
        let view = QuestionView::Choice {
            q: None,
            options: vec!["a".to_string(), "b".to_string()],
            snippet: None,
            lang: None,
        };
        let mut foot = String::new();
        foot_html(&mut foot, &ctx(&info), &asked(view));
        assert!(foot.contains("data-act=\"coffee\""));
        assert!(foot.contains("aria-disabled=\"true\""));
        assert!(foot.contains(&t(Lang::En, "battle-coffee-full")));
        let mut foot = String::new();
        foot_html(&mut foot, &ctx(&info), &attacked(AttackFormat::Log));
        assert!(foot.contains("data-act=\"coffee\""));
        assert!(!foot.contains("aria-disabled"));
    }

    #[test]
    fn battle_keys_and_typing() {
        assert_eq!(battle_key("1", false), BattleKey::Pick);
        assert_eq!(battle_key("8", false), BattleKey::Pick);
        assert_eq!(battle_key("9", false), BattleKey::Nothing);
        assert_eq!(battle_key("c", false), BattleKey::Coffee);
        assert_eq!(battle_key("C", false), BattleKey::Coffee);
        assert_eq!(battle_key("Enter", false), BattleKey::Enter);
        assert_eq!(battle_key("ArrowUp", false), BattleKey::Nothing);
        // Typed into the chat's input: the battle does nothing with it.
        for key in ["1", "c", "Enter"] {
            assert_eq!(battle_key(key, true), BattleKey::Nothing);
        }
    }

    #[test]
    fn a_guest_win_asks_to_sign_in_for_the_next_island() {
        // An account: the island is open.
        let line = island_line(false, Some("Algorithms"));
        assert_eq!(line, Some(IslandLine::Opened("Algorithms")));
        let key = line.unwrap().key();
        assert_eq!(
            t_args(Lang::En, key, &[("island", Arg::Text("Algorithms"))]),
            "Island open: Algorithms"
        );
        // A guest: the catalog keeps it locked, so the card says so.
        let line = island_line(true, Some("Algoritmos"));
        assert_eq!(line, Some(IslandLine::SignInToOpen("Algoritmos")));
        let key = line.unwrap().key();
        assert_eq!(
            t_args(Lang::Pt, key, &[("island", Arg::Text("Algoritmos"))]),
            "Entre com sua conta para abrir Algoritmos"
        );
        assert_eq!(
            t_args(Lang::En, key, &[("island", Arg::Text("Algorithms"))]),
            "Sign in to open Algorithms"
        );
        // No island opened (the last one, or a boss beaten before).
        assert_eq!(island_line(true, None), None);
        assert_eq!(island_line(false, None), None);
    }
}
