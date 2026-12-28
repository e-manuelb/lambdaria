//! The solo boss battle screen (M3 Task 19), as the approved reference
//! `m3-boss-battle` draws it (`battle.html`): the boss on a small canvas,
//! its life bar and phase, the player's health and two coffees, the text
//! box, and the turn: the rules, an attack card with the technique
//! buttons, a phase 2 question, the endings, or the locked screen.
//!
//! The server is the judge: every turn, result and state on screen comes
//! from its frames, kept by [`BattlePlay`]. Nothing here decides an
//! answer, damage, health, a victory or an island opening.
//!
//! The HTML is written as strings, as the IDE does (`ui/ide/html.rs`):
//! every text from the content or the server goes through `html::text`.
//! The card parsing and the HTML are plain Rust, tested on the host; the
//! component at the bottom wires them to the page, the keyboard and the
//! canvases.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use lambdaria_shared::content::{BossId, IslandRef, MasterId, TechniqueId, Track};
use lambdaria_shared::lesson::{MasterOutline, Outline, TechniqueView};
use lambdaria_shared::progress::Missing;
use lambdaria_shared::protocol::{ClientMsg, Look};
use lambdaria_shared::study::{AttackFormat, BossPick, BossView, Pick, QuestionView, TicketView};
use leptos::html::Div;
use leptos::prelude::*;
use web_sys::HtmlCanvasElement;

use crate::i18n::{Arg, Lang, t, t_args};
use crate::input::is_typing_target;
use crate::question_report::{Seen, Spot};
use crate::render::boss::{self, ArtKey, BossLook, FigureCache, Frame, PORTRAIT, Pose, SIZE};
use crate::sanction::guest_key;
use crate::study::battle::{BattlePlay, Coffee, Count, Screen, Shown, Stop};
use crate::ui::catalog::{BOOK_ICON, Drawer, LOCK_ICON, Load, find_master};
use crate::ui::ide::editor::{Blank, Marks, lay_out, lines_html, lines_html_with};
use crate::ui::ide::judge::{INFO_ICON, WARN_ICON, snippet_html};
use crate::ui::ide::question::{line_key, second_click};
use crate::ui::ide::{NEXT_ICON, clicked, clicked_n, html, icon, keep_snippet};
use crate::ui::npc::portrait_look;
use crate::ui::pixel;
use crate::ui::player_card::CLOSE_ICON;
use crate::ui::question::{QuestionDesk, spot_html};
use crate::ui::sanction::{guest_text, is_banned_guest};

const SWORD_ICON: &str =
    r#"<path d="M14.5 4.5H19.5V9.5L10 19l-5-5z"/><path d="M4 20l3-3M8.5 12.5l3 3"/>"#;
const TICKET_ICON: &str = r#"<path d="M4 7h16v3a2 2 0 0 0 0 4v3H4v-3a2 2 0 0 0 0-4z"/><path d="M14 7v10" stroke-dasharray="2 2"/>"#;
const LOG_ICON: &str = r#"<rect x="4" y="4" width="16" height="16" rx="2"/><path d="M7.5 9h2M11.5 9h5M7.5 12.5h2M11.5 12.5h5M7.5 16h2M11.5 16h3"/>"#;
const STACK_ICON: &str =
    r#"<path d="M5 6h14M7.5 10h11.5M7.5 14h11.5M7.5 18h8"/><path d="M5 6v12"/>"#;
const BACK_ICON: &str = r#"<path d="M19 12H6M11 6.5 5.5 12l5.5 5.5"/>"#;
const FLAG_ICON: &str = r#"<path d="M3 19.5c3-2 6-2 9 0s6 2 9 0"/><path d="M12 17V4.5l6 3-6 3"/>"#;
const AGAIN_ICON: &str = r#"<path d="M19 8a7.5 7.5 0 1 0 .8 6"/><path d="M19.5 3.5v5h-5"/>"#;
const CHECK_CIRCLE_ICON: &str =
    r#"<circle cx="12" cy="12" r="8.5"/><path d="M8 12.3l2.7 2.7L16.2 9.5"/>"#;
const X_CIRCLE_ICON: &str = r#"<circle cx="12" cy="12" r="8.5"/><path d="M9 9l6 6M15 9l-6 6"/>"#;

/// The option letters.
const LETTERS: &str = "ABCDEFGH";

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

/// A ticket card's header tags, each with its class (`svc` for the id,
/// `sev` for the severity), and the body under them. The server's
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
            let tags = [("svc", &ticket.id), ("sev", &ticket.severity)]
                .into_iter()
                .filter_map(|(class, tag)| Some((class, tag.clone()?)))
                .collect();
            (tags, ticket.body.clone())
        }
        None => {
            let (tags, body) = ticket_parts(text);
            // Book ch. 8 (vectors): `into_iter` moves each tag out of the
            // old vector into the new one, nothing is copied.
            let tags = tags
                .into_iter()
                .map(|tag| (if tag.starts_with("SEV") { "sev" } else { "svc" }, tag))
                .collect();
            (tags, body)
        }
    }
}

/// The counter on the turn: "Attack n of N" in phase 1, "Question n of N"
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

/// Writes `value` escaped, with a line-break chance after every dot, so a
/// long qualified name wraps between its parts.
fn dotted(out: &mut String, value: &str) {
    let mut escaped = String::new();
    html::text(&mut escaped, value);
    out.push_str(&escaped.replace('.', ".<wbr>"));
}

/// What an attack card shows: the attack, its ticket header when the
/// server sent one, and the turn's counter.
// Book ch. 5 (structs): the pieces of the card travel together, borrowed
// from the server's view (`'a`), instead of as six loose arguments.
pub struct Card<'a> {
    pub format: AttackFormat,
    pub name: &'a str,
    pub title: &'a str,
    pub text: &'a str,
    pub ticket: Option<&'a TicketView>,
    pub count: Option<Count>,
}

/// The attack card: its kind, name, counter and lines (or the ticket's
/// header, title and text).
pub fn card_html(out: &mut String, l: Lang, card: &Card) {
    let Card {
        format,
        name,
        title,
        text,
        ticket,
        count,
    } = *card;
    let (kind_icon, kind_key, class) = match format {
        AttackFormat::Stack => (STACK_ICON, "card-stack", "acard f-stack"),
        AttackFormat::Log => (LOG_ICON, "card-log", "acard f-log"),
        AttackFormat::Ticket => (TICKET_ICON, "card-ticket", "acard f-ticket"),
    };
    let kind = t(l, kind_key);
    out.push_str("<article class=\"");
    out.push_str(class);
    out.push_str("\" aria-label=\"");
    html::text(out, &kind);
    out.push_str(": ");
    html::text(out, name);
    out.push_str("\"><div class=\"ac-h\"><span class=\"ac-k\">");
    icon(out, kind_icon);
    html::text(out, &kind);
    out.push_str("</span>");
    html::span(out, "ac-n", name);
    if let Some(count) = count {
        html::span(out, "ac-of", &counter_text(l, count));
    }
    out.push_str("</div><div class=\"ac-b\">");
    // A ticket header shows on any card the server sent one with.
    if format == AttackFormat::Ticket || ticket.is_some() {
        let (tags, body) = ticket_header(ticket, text);
        if !tags.is_empty() {
            out.push_str("<div class=\"tk-h\">");
            for (class, tag) in &tags {
                html::span(out, class, tag);
            }
            out.push_str("</div>");
        }
        html::rich_in(out, "h5", "tk-t", title);
        for paragraph in body.lines().filter(|p| !p.trim().is_empty()) {
            html::rich_in(out, "p", "tk-p", paragraph);
        }
    } else {
        if !title.is_empty() {
            html::rich_in(out, "p", "ac-t", title);
        }
        for line in card_lines(format, text) {
            line_html(out, l, &line);
        }
    }
    out.push_str("</div></article>");
}

fn line_html(out: &mut String, l: Lang, line: &CardLine) {
    match line {
        CardLine::Exception { name, rest } => {
            out.push_str("<div class=\"sl ex\"><b>");
            html::text(out, name);
            out.push_str("</b>");
            html::text(out, rest);
            out.push_str("</div>");
        }
        CardLine::At { method, file } => {
            out.push_str("<div class=\"sl at\"><span class=\"kw\">at</span> <span class=\"me\">");
            dotted(out, method);
            out.push_str("</span>");
            if let Some(file) = file {
                out.push_str("(<wbr><span class=\"sf\">");
                dotted(out, file);
                out.push_str("</span>)");
            }
            out.push_str("</div>");
        }
        CardLine::CausedBy(text) => {
            out.push_str("<div class=\"sl cb\"><span class=\"kw2\">");
            html::text(out, &t(l, "battle-caused-by"));
            out.push_str("</span> ");
            html::text(out, text);
            out.push_str("</div>");
        }
        CardLine::More(text) => {
            out.push_str("<div class=\"sl at mo\">");
            html::text(out, text);
            out.push_str("</div>");
        }
        CardLine::Log { time, level, msg } => {
            out.push_str("<div class=\"lr\">");
            html::span(out, "ts", time);
            out.push_str("<span class=\"");
            out.push_str(level.class());
            out.push_str("\">");
            html::text(
                out,
                match level {
                    Level::Error => "ERROR",
                    Level::Warn => "WARN",
                    Level::Info => "INFO",
                    Level::Debug => "DEBUG",
                },
            );
            out.push_str("</span>");
            html::span(out, "lm", msg);
            out.push_str("</div>");
        }
        CardLine::Plain(text) => {
            out.push_str("<div class=\"lr pl\">");
            html::span(out, "lm", text);
            out.push_str("</div>");
        }
    }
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
            let mut islands: Vec<_> = track.islands.iter().collect();
            islands.sort_by_key(|i| i.order);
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

/// A technique as its button shows it: its name and its token.
pub struct TechniqueButton {
    pub name: String,
    pub token: String,
}

/// Everything the HTML is written from, besides the fight itself.
pub struct Ctx<'a> {
    pub l: Lang,
    /// A computer's layout (the panel); a phone's otherwise (the sheet).
    pub wide: bool,
    pub info: &'a BattleInfo,
    pub guest: bool,
    /// The boss's track.
    pub track: Track,
    /// The player's track (`None` for a guest): picks the masters' titles.
    pub mine: Option<Track>,
    /// The technique's name and token.
    pub technique: &'a dyn Fn(&TechniqueId) -> TechniqueButton,
    /// The masters a locked boss still needs, as the outline has them.
    pub missing: Vec<&'a MasterOutline>,
    /// The island the victory opened, as the server's progress shows it.
    pub opened: Option<&'a str>,
    /// What stands under a question's result (M9 Task 24).
    pub report: Spot,
}

/// A boss canvas at `zoom` (`class` is `boss-cv` for the figure or
/// `boss-pt` for the portrait crop); the screen paints it after writing
/// the HTML. Its CSS size is a whole multiple of the picture.
fn canvas(out: &mut String, class: &str, zoom: u32, label: Option<&str>) {
    let side = if class == "boss-pt" { PORTRAIT } else { SIZE } as u32 * zoom;
    out.push_str("<canvas class=\"");
    out.push_str(class);
    out.push_str("\" data-z=\"");
    out.push_str(&zoom.to_string());
    out.push_str("\" width=\"");
    out.push_str(&side.to_string());
    out.push_str("\" height=\"");
    out.push_str(&side.to_string());
    out.push_str("\" style=\"width:");
    out.push_str(&side.to_string());
    out.push_str("px;height:");
    out.push_str(&side.to_string());
    out.push_str("px\"");
    match label {
        Some(label) => {
            out.push_str(" role=\"img\" aria-label=\"");
            html::text(out, label);
            out.push('"');
        }
        None => out.push_str(" aria-hidden=\"true\""),
    }
    out.push_str("></canvas>");
}

fn kbd(out: &mut String, key: &str) {
    out.push_str("<kbd class=\"kc\" aria-hidden=\"true\">");
    html::text(out, key);
    out.push_str("</kbd>");
}

/// A button with an optional leading icon.
fn button(out: &mut String, class: &str, act: &str, lead: Option<&str>, text: &str) {
    out.push_str("<button class=\"");
    out.push_str(class);
    out.push_str("\" type=\"button\" data-act=\"");
    out.push_str(act);
    out.push_str("\">");
    if let Some(paths) = lead {
        icon(out, paths);
    }
    html::text(out, text);
    out.push_str("</button>");
}

/// A mark icon with a class.
fn mark(out: &mut String, paths: &str, hidden_text: &str) {
    out.push_str(concat!(
        r#"<svg class="om" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" "#,
        r#"stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">"#
    ));
    out.push_str(paths);
    out.push_str("</svg>");
    html::span(out, "vh", hidden_text);
}

fn phase_chip(out: &mut String, l: Lang, play: &BattlePlay) {
    if matches!(play.screen(), Screen::Locked(_)) {
        out.push_str("<span class=\"chip locked bt-ph\">");
        icon(out, LOCK_ICON);
        html::text(out, &t(l, "battle-locked"));
        out.push_str("</span>");
        return;
    }
    let phase = play.phase();
    out.push_str(if phase == 2 {
        "<span class=\"chip bt-ph p2\">"
    } else {
        "<span class=\"chip bt-ph p1\">"
    });
    html::text(
        out,
        &t_args(l, "battle-phase", &[("phase", Arg::Num(i64::from(phase)))]),
    );
    out.push_str("</span>");
}

fn island_chip(out: &mut String, c: &Ctx) {
    out.push_str("<span class=\"ichip\"><i style=\"background:");
    out.push_str(&boss::island_hex(&c.info.island.to_string()));
    out.push_str("\"></i>");
    html::text(
        out,
        &t_args(
            c.l,
            "battle-island-chip",
            &[
                ("n", Arg::Num(c.info.island_n as i64)),
                ("island", Arg::Text(&c.info.island_name)),
            ],
        ),
    );
    out.push_str("</span>");
}

fn life_html(out: &mut String, l: Lang, play: &BattlePlay) {
    let (left, total) = play.state().map_or((0, 0), |s| (s.boss_life, s.total));
    let args = [
        ("left", Arg::Num(i64::from(left))),
        ("total", Arg::Num(i64::from(total))),
    ];
    out.push_str("<div class=\"lifeblk\"><div class=\"bl-top\">");
    html::span(out, "bl-l", &t(l, "battle-boss-life"));
    out.push_str("<b class=\"bl-n\">");
    html::text(out, &t_args(l, "battle-life", &args));
    out.push_str(
        "</b></div><div class=\"lifebar\" role=\"meter\" aria-valuemin=\"0\" aria-valuemax=\"",
    );
    out.push_str(&total.to_string());
    out.push_str("\" aria-valuenow=\"");
    out.push_str(&left.to_string());
    out.push_str("\" aria-label=\"");
    html::text(out, &t_args(l, "battle-life-aria", &args));
    out.push_str("\">");
    for k in 0..total {
        out.push_str(if k < left {
            "<i class=\"on\"></i>"
        } else {
            "<i class=\"off\"></i>"
        });
    }
    out.push_str("</div></div>");
}

/// The coffee button: enabled only when the server's state allows a cup.
fn coffee_button(out: &mut String, l: Lang, play: &BattlePlay, big: bool) {
    let state = play.coffee();
    let why = match state {
        Coffee::Full => Some(t(l, "battle-coffee-full")),
        Coffee::Empty => Some(t(l, "battle-coffee-none")),
        Coffee::Ready | Coffee::Off => None,
    };
    let left = play.state().map_or(0, |s| s.coffees);
    out.push_str(if big {
        "<button class=\"cofbtn big\" type=\"button\" data-act=\"coffee\" aria-keyshortcuts=\"C\" aria-label=\""
    } else {
        "<button class=\"cofbtn\" type=\"button\" data-act=\"coffee\" aria-keyshortcuts=\"C\" aria-label=\""
    });
    html::text(out, &t(l, "battle-coffee-drink-aria"));
    if let Some(why) = &why {
        out.push_str(" · ");
        html::text(out, why);
    }
    out.push('"');
    if state != Coffee::Ready {
        out.push_str(" disabled");
    }
    out.push('>');
    out.push_str(&pixel::cup(left > 0, 2));
    html::span(out, "cl", &t(l, "battle-coffee-drink"));
    out.push_str("<b class=\"ch\">");
    html::text(out, &t(l, "battle-coffee-heal"));
    out.push_str("</b>");
    kbd(out, "C");
    out.push_str("</button>");
}

fn player_html(out: &mut String, l: Lang, play: &BattlePlay, with_button: bool) {
    let (hp, coffees) = play.state().map_or((100, 2), |s| (s.hp, s.coffees));
    let level = match hp {
        0..=25 => "crit",
        26..=50 => "low",
        _ => "ok",
    };
    let args = [("hp", Arg::Num(i64::from(hp)))];
    out.push_str("<div class=\"youblk\"><div class=\"bl-top\">");
    html::span(out, "bl-l", &t(l, "battle-you"));
    out.push_str("<b class=\"hp-n\">");
    html::text(out, &t_args(l, "battle-hp", &args));
    out.push_str("</b></div><div class=\"hpbar ");
    out.push_str(level);
    out.push_str("\" role=\"meter\" aria-valuemin=\"0\" aria-valuemax=\"100\" aria-valuenow=\"");
    out.push_str(&hp.to_string());
    out.push_str("\" aria-label=\"");
    html::text(out, &t_args(l, "battle-hp-aria", &args));
    out.push_str("\"><i style=\"width:");
    out.push_str(&hp.to_string());
    out.push_str(
        "%\"></i></div><div class=\"cofrow\"><span class=\"cups\" role=\"img\" aria-label=\"",
    );
    html::text(
        out,
        &t_args(
            l,
            "battle-coffee",
            &[("count", Arg::Num(i64::from(coffees)))],
        ),
    );
    out.push_str("\">");
    out.push_str(&pixel::cup(coffees >= 1, 2));
    out.push_str(&pixel::cup(coffees >= 2, 2));
    out.push_str("</span>");
    if with_button {
        coffee_button(out, l, play, false);
        let why = match play.coffee() {
            Coffee::Full => Some("battle-coffee-full"),
            Coffee::Empty => Some("battle-coffee-none"),
            _ => None,
        };
        if let Some(key) = why {
            html::span(out, "cofwhy", &t(l, key));
        }
    }
    out.push_str("</div></div>");
}

/// The text box: the boss's portrait and name tag, and what happens now
/// (the boss's line, the attack, the question, or the server's result).
fn say_html(out: &mut String, c: &Ctx, play: &BattlePlay) {
    let l = c.l;
    let name = &c.info.name;
    if let Some(line) = play.boss_line() {
        // The boss speaks: the start, phase 2, an ending or the lock. The
        // `<q>` element draws the quotes in the page's language.
        out.push_str("<div class=\"bt-say line\" aria-live=\"polite\"><div class=\"bpf\">");
        canvas(out, "boss-pt", 2, None);
        out.push_str("</div><div class=\"say-b\"><div class=\"say-top\">");
        html::span(out, "ntag", name);
        out.push_str("</div><p class=\"say\"><q>");
        html::text(out, line);
        out.push_str("</q></p></div></div>");
        return;
    }
    let mut chip = String::new();
    let (text, small) = if let Some(result) = play.result() {
        let why = t_args(l, "ide-why", &[("text", Arg::Text(&result.why))]);
        if result.right {
            chip.push_str("<span class=\"rchip ok\">");
            icon(&mut chip, CHECK_CIRCLE_ICON);
            html::text(&mut chip, &t(l, "answer-right"));
            chip.push_str("</span>");
            (
                t_args(l, "battle-boss-hit", &[("boss", Arg::Text(name))]),
                why,
            )
        } else {
            chip.push_str("<span class=\"rchip err\">");
            icon(&mut chip, X_CIRCLE_ICON);
            html::text(&mut chip, &t(l, "answer-wrong"));
            chip.push_str("</span><span class=\"rchip cost\">");
            html::text(&mut chip, &t(l, "battle-wrong-cost"));
            chip.push_str("</span>");
            (why, t(l, "battle-come-back"))
        }
    } else if let Some(healed) = play.healed() {
        chip.push_str("<span class=\"rchip heal\">");
        chip.push_str(&pixel::cup(true, 1));
        html::text(&mut chip, &format!("+{healed}"));
        chip.push_str("</span>");
        (
            t_args(
                l,
                "battle-coffee-drunk",
                &[("heal", Arg::Num(i64::from(healed)))],
            ),
            t(l, "battle-coffee-kept-turn"),
        )
    } else {
        let text = match play.turn() {
            Some(BossView::Attack { name: attack, .. }) => t_args(
                l,
                "battle-boss-uses",
                &[("boss", Arg::Text(name)), ("attack", Arg::Text(attack))],
            ),
            _ => t_args(l, "battle-boss-asks", &[("boss", Arg::Text(name))]),
        };
        (text, String::new())
    };
    out.push_str("<div class=\"bt-say\" aria-live=\"polite\"><div class=\"bpf\">");
    canvas(out, "boss-pt", 2, None);
    out.push_str("</div><div class=\"say-b\"><div class=\"say-top\">");
    html::span(out, "ntag", name);
    out.push_str(&chip);
    out.push_str("</div>");
    html::rich_in(out, "p", "say", &text);
    if !small.is_empty() {
        html::rich_in(out, "p", "say-s", &small);
    }
    out.push_str("</div>");
    if c.wide && play.result().is_some() {
        out.push_str("<button class=\"pbtn go say-go\" type=\"button\" data-act=\"next\">");
        html::text(out, &t(l, "battle-continue"));
        icon(out, NEXT_ICON);
        kbd(out, &t(l, "battle-key-enter"));
        out.push_str("</button>");
    }
    out.push_str("</div>");
}

/// "Which technique solves it?" and the attack's buttons, in the server's
/// order; after the result the right one is green and a wrong pick red.
fn techniques_html(out: &mut String, c: &Ctx, play: &BattlePlay, options: &[TechniqueId]) {
    let l = c.l;
    let ask = t(l, "battle-which-technique");
    html::rich_in(out, "p", "ask-t", &ask);
    out.push_str("<div class=\"tbs n");
    out.push_str(&options.len().to_string());
    out.push_str("\" role=\"group\" aria-label=\"");
    html::text(out, &ask);
    out.push_str("\">");
    let result = play.result();
    let pending = play.pending();
    let enabled = play.can_pick();
    for (i, id) in options.iter().enumerate() {
        let shown = (c.technique)(id);
        let pick = BossPick::Technique(id.clone());
        let (class, marked) = option_state(result, pending, &pick);
        let n = (i + 1).to_string();
        out.push_str("<button class=\"tb");
        out.push_str(class);
        out.push_str("\" type=\"button\" data-tech=\"");
        out.push_str(&i.to_string());
        out.push_str("\" aria-keyshortcuts=\"");
        out.push_str(&n);
        out.push_str("\" aria-label=\"");
        html::text(
            out,
            &t_args(
                l,
                "battle-technique-aria",
                &[
                    ("n", Arg::Num((i + 1) as i64)),
                    ("name", Arg::Text(&shown.name)),
                ],
            ),
        );
        out.push('"');
        if !enabled {
            out.push_str(" disabled");
        }
        out.push('>');
        kbd(out, &n);
        out.push_str(&shown.token);
        html::span(out, "tn", &shown.name);
        marked_html(out, l, marked);
        out.push_str("</button>");
    }
    out.push_str("</div>");
}

/// How an option shows after the server's result.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Marked {
    None,
    Right,
    Wrong,
}

/// The extra class and mark of the option `pick`: green when the server
/// revealed it as right, red when it was the wrong pick, dim otherwise
/// (and the picked one stays bright while its answer travels).
fn option_state(
    result: Option<&Shown>,
    pending: Option<&BossPick>,
    pick: &BossPick,
) -> (&'static str, Marked) {
    match (result, pending) {
        (Some(r), _) if &r.reveal == pick => (" right", Marked::Right),
        (Some(r), _) if !r.right && &r.pick == pick => (" wrong", Marked::Wrong),
        (Some(_), _) => (" dim", Marked::None),
        (None, Some(p)) if p == pick => ("", Marked::None),
        (None, Some(_)) => (" dim", Marked::None),
        (None, None) => ("", Marked::None),
    }
}

fn marked_html(out: &mut String, l: Lang, marked: Marked) {
    match marked {
        Marked::Right => mark(out, CHECK_CIRCLE_ICON, &t(l, "battle-marked-right")),
        Marked::Wrong => mark(out, X_CIRCLE_ICON, &t(l, "battle-marked-wrong")),
        Marked::None => {}
    }
}

/// Code options wrap only at token boundaries: after the first-level `(`
/// that opens an argument, after `, ` inside it, and before the `.` of a
/// call chain (`HttpRequest` / `.newBuilder(`), and after a `/` or `.`
/// inside a quoted string (a URL); a zero-width space marks the spot. So a
/// lone `)` never ends up on its own line, and a name is never cut in the
/// middle (the CSS no longer breaks inside a word).
fn code_breaks(line: &str) -> String {
    let chars: Vec<char> = line.chars().collect();
    let mut out = String::new();
    let mut depth = 0;
    let mut quoted = false;
    for (i, &c) in chars.iter().enumerate() {
        // Book ch. 8 (chars): `char` methods tell a name's letters from
        // the punctuation; `1.5` is a number, so a digit after the dot
        // gets no break.
        let chain_dot = c == '.'
            && !quoted
            && i > 0
            && (chars[i - 1].is_alphanumeric() || matches!(chars[i - 1], '_' | ')'))
            && chars
                .get(i + 1)
                .is_some_and(|n| n.is_alphabetic() || *n == '_');
        if chain_dot {
            out.push('\u{200b}');
        }
        out.push(c);
        if c == '"' {
            quoted = !quoted;
            continue;
        }
        if quoted {
            // A string is not a name: a long URL may wrap after a `/` or
            // `.`, but `//` stays whole and the closing quote never starts
            // a line.
            let next = chars.get(i + 1).copied();
            if matches!(c, '/' | '.') && next.is_some_and(|n| n != '"' && n != '/') {
                out.push('\u{200b}');
            }
            continue;
        }
        match c {
            '(' => {
                depth += 1;
                if depth == 1 && chars.get(i + 1).is_some_and(|n| *n != ')') {
                    out.push('\u{200b}');
                }
            }
            ')' => depth -= 1,
            ' ' if depth == 1 && i > 0 && chars[i - 1] == ',' => out.push('\u{200b}'),
            _ => {}
        }
    }
    out
}

/// An option's code, one block per line with a hanging indent, coloured
/// in `lang`.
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
        out.push_str(&(line.indent.saturating_sub(shared) + 2).to_string());
        out.push_str("ch\">");
        let text: String = line.pieces.iter().map(|(_, p)| p.as_str()).collect();
        let broken = code_breaks(&text);
        // The pieces again, over the text with its break chances.
        let mut rest = broken.as_str();
        for (class, piece) in &line.pieces {
            let mut take = String::new();
            for want in piece.chars() {
                // Book ch. 8 (chars): copy the zero-width spaces that come
                // before each character of the piece.
                let mut it = rest.chars();
                for c in it.by_ref() {
                    take.push(c);
                    if c == want {
                        break;
                    }
                }
                rest = it.as_str();
            }
            html::span(out, class, &take);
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

/// The options of a phase 2 question, with their number keys and letters.
fn options_html(
    out: &mut String,
    c: &Ctx,
    play: &BattlePlay,
    options: &[String],
    code: Option<&str>,
) {
    match code {
        Some(lang) => {
            out.push_str("<div class=\"opts g2 code\" role=\"group\" data-lang=\"");
            html::text(out, lang);
            out.push_str("\">");
        }
        None => out.push_str("<div class=\"opts g2\" role=\"group\">"),
    }
    let enabled = play.can_pick();
    for (i, (option, letter)) in options.iter().zip(LETTERS.chars()).enumerate() {
        let pick = BossPick::Answer(Pick::Option(i as u8));
        let (class, marked) = option_state(play.result(), play.pending(), &pick);
        let n = (i + 1).to_string();
        out.push_str("<button class=\"opt");
        if code.is_some() {
            out.push_str(" code");
        }
        out.push_str(class);
        out.push_str("\" type=\"button\" data-opt=\"");
        out.push_str(&i.to_string());
        out.push_str("\" aria-keyshortcuts=\"");
        out.push_str(&n);
        out.push('"');
        if !enabled {
            out.push_str(" disabled");
        }
        out.push('>');
        kbd(out, &n);
        out.push_str("<span class=\"lt\">");
        out.push(letter);
        out.push_str("</span><span class=\"ot\">");
        match code {
            Some(lang) => code_option(out, option, lang),
            None => html::rich(out, option),
        }
        out.push_str("</span>");
        marked_html(out, c.l, marked);
        out.push_str("</button>");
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

/// A phase 2 question: "Question i of n" with its squares, the question,
/// and its options or code, as the IDE's question card draws them.
fn question_html(out: &mut String, c: &Ctx, play: &BattlePlay, view: &QuestionView) {
    let l = c.l;
    out.push_str("<div class=\"qz bq\"><p class=\"ey\">");
    if let Some((i, n)) = play.question_of() {
        out.push_str("<b>");
        html::text(
            out,
            &t_args(
                l,
                "quiz-question-of",
                &[("i", Arg::Num(i64::from(i))), ("n", Arg::Num(i64::from(n)))],
            ),
        );
        out.push_str("</b><span class=\"pips\" aria-hidden=\"true\">");
        for k in 1..=n {
            out.push_str(match k.cmp(&i) {
                std::cmp::Ordering::Less => "<i class=\"d\"></i>",
                std::cmp::Ordering::Equal => "<i class=\"c\"></i>",
                std::cmp::Ordering::Greater => "<i></i>",
            });
        }
        out.push_str("</span>");
    }
    out.push_str("</p>");
    // The language of a choice's code options when the view carries none:
    // the boss's track's.
    let track_lang = match c.track {
        Track::Core | Track::Java => "java",
        Track::Kotlin => "kotlin",
        _ => "text",
    };
    // Book ch. 6 (`match` on the question's kind): each kind draws its
    // own way to answer.
    match view {
        QuestionView::Choice {
            q,
            options,
            snippet,
            lang,
        } => {
            if let Some(q) = q {
                html::rich_in(out, "h4", "", q);
            }
            snippet_html(out, l, snippet.as_deref(), lang.as_deref());
            let code = choice_code(lang.as_deref(), options, track_lang);
            if code.is_some() {
                html::rich_in(out, "p", "sub", &t(l, "battle-pick-code"));
            }
            options_html(out, c, play, options, code);
        }
        QuestionView::Bug { q, code, lang, .. } => {
            if let Some(q) = q {
                html::rich_in(out, "h4", "", q);
            }
            html::rich_in(out, "p", "sub", &t(l, "quiz-pick-line"));
            out.push_str(if play.can_pick() {
                "<div class=\"qcode pick\">"
            } else {
                "<div class=\"qcode\">"
            });
            let lines = lay_out(code, lang.as_deref().unwrap_or("text"));
            let result = play.result();
            let marks = Marks {
                bad: result.filter(|r| !r.right).and_then(|r| line_of(&r.pick)),
                good: result.and_then(|r| line_of(&r.reveal)),
                pick: play.can_pick(),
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
            if let Some(q) = q {
                html::rich_in(out, "h4", "", q);
            }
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
            html::rich_in(out, "p", "sub", &t(l, "quiz-pick-option"));
            options_html(out, c, play, options, None);
        }
    }
    out.push_str("</div>");
}

fn rules_html(out: &mut String, c: &Ctx, play: &BattlePlay) {
    let l = c.l;
    let total = play.state().map_or(0, |s| s.total);
    out.push_str("<div class=\"rules\"><h3>");
    html::text(out, &t(l, "battle-rules-title"));
    out.push_str("</h3><ul><li><span class=\"ri\">");
    icon(out, SWORD_ICON);
    out.push_str("</span>");
    html::text(
        out,
        &t_args(
            l,
            "battle-rule-items",
            &[("total", Arg::Num(i64::from(total)))],
        ),
    );
    out.push_str("</li><li><span class=\"ri\">");
    icon(out, WARN_ICON);
    out.push_str("</span>");
    html::text(out, &t(l, "battle-rule-hp"));
    out.push_str("</li><li><span class=\"ri cupi\">");
    out.push_str(&pixel::cup(true, 1));
    out.push_str("</span>");
    html::text(out, &t(l, "battle-rule-coffee"));
    out.push_str("</li></ul>");
    if c.wide {
        out.push_str("<div class=\"end-acts\">");
        button(
            out,
            "btn primary",
            "start",
            Some(SWORD_ICON),
            &t(l, "battle-start"),
        );
        out.push_str("</div>");
    }
    out.push_str("</div>");
}

fn phase2_html(out: &mut String, c: &Ctx, play: &BattlePlay) {
    let count = play.question_of().map_or(0, |(_, n)| n);
    out.push_str("<div class=\"rules p2\"><p class=\"p2t\">");
    html::text(
        out,
        &t_args(
            c.l,
            "battle-phase2-intro",
            &[("count", Arg::Num(i64::from(count)))],
        ),
    );
    out.push_str("</p>");
    if c.wide {
        out.push_str("<div class=\"end-acts\"><button class=\"btn primary\" type=\"button\" data-act=\"next\">");
        html::text(out, &t(c.l, "battle-continue"));
        icon(out, NEXT_ICON);
        out.push_str("</button></div>");
    }
    out.push_str("</div>");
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

fn end_html(out: &mut String, c: &Ctx, play: &BattlePlay, won: bool) {
    let l = c.l;
    out.push_str(if won {
        "<div class=\"endc win\" role=\"status\"><div class=\"end-top\"><span class=\"emark\">"
    } else {
        "<div class=\"endc lose\" role=\"status\"><div class=\"end-top\"><span class=\"emark\">"
    });
    out.push_str(&pixel::battle_end(won, 3));
    out.push_str("</span><div><h3>");
    html::text(
        out,
        &t(
            l,
            if won {
                "battle-victory-title"
            } else {
                "battle-defeat-title"
            },
        ),
    );
    out.push_str("</h3><p>");
    if won {
        html::text(
            out,
            &t_args(
                l,
                "battle-victory-text",
                &[("boss", Arg::Text(&c.info.name))],
            ),
        );
    } else {
        html::text(out, &t(l, "battle-defeat-text"));
    }
    out.push_str("</p></div></div>");
    if won {
        out.push_str("<div class=\"stats\"><span class=\"chip st\">");
        icon(out, X_CIRCLE_ICON);
        html::text(
            out,
            &t_args(
                l,
                "battle-errors",
                &[("count", Arg::Num(i64::from(play.errors())))],
            ),
        );
        out.push_str("</span><span class=\"chip st\">");
        out.push_str(&pixel::cup(true, 1));
        html::text(
            out,
            &t_args(
                l,
                "battle-coffees-used",
                &[("count", Arg::Num(i64::from(play.coffees_used())))],
            ),
        );
        out.push_str("</span></div>");
        match island_line(c.guest, c.opened) {
            Some(line @ IslandLine::Opened(island)) => {
                out.push_str("<div class=\"banner ok\">");
                icon(out, FLAG_ICON);
                out.push_str("<span><b>");
                html::text(
                    out,
                    &t_args(l, line.key(), &[("island", Arg::Text(island))]),
                );
                out.push_str("</b></span></div>");
            }
            Some(line @ IslandLine::SignInToOpen(island)) => {
                out.push_str("<div class=\"banner info isl-in\">");
                icon(out, FLAG_ICON);
                out.push_str("<span><b>");
                let key = guest_key(is_banned_guest(), line.key());
                html::text(out, &t_args(l, key, &[("island", Arg::Text(island))]));
                out.push_str("</b></span>");
                // The sign-in the catalog and the guest notice offer.
                button(
                    out,
                    "btn primary small",
                    "sign-in",
                    None,
                    &guest_text(l, "chat-guest-sign-in"),
                );
                out.push_str("</div>");
            }
            None => {}
        }
        // "Sign in to take it to your account" is not for a banned one.
        if c.guest && !is_banned_guest() {
            out.push_str("<div class=\"banner info\">");
            icon(out, INFO_ICON);
            html::span(out, "", &t(l, "battle-guest-kept"));
            out.push_str("</div>");
        }
    }
    if c.wide {
        out.push_str("<div class=\"end-acts\">");
        button(
            out,
            "btn ghost",
            "back",
            Some(BACK_ICON),
            &t(l, "battle-back"),
        );
        button(
            out,
            "btn primary",
            "again",
            Some(AGAIN_ICON),
            &t(l, "battle-fight-again"),
        );
        out.push_str("</div>");
    }
    out.push_str("</div>");
}

/// "N masters left" and their portraits (painted after the HTML: each
/// canvas carries its index in `data-npc`).
fn lock_list_html(out: &mut String, c: &Ctx, missing: &Missing) {
    let l = c.l;
    out.push_str("<p class=\"lk-h\">");
    icon(out, LOCK_ICON);
    let text = match missing {
        Missing::Masters(_) => t_args(
            l,
            "battle-locked-missing",
            &[("count", Arg::Num(c.missing.len() as i64))],
        ),
        Missing::Bosses(bosses) => {
            let name = bosses.first().map(ToString::to_string).unwrap_or_default();
            t_args(l, "boss-missing-boss", &[("boss", Arg::Text(&name))])
        }
        Missing::IslandLocked(_) | Missing::UnknownBoss => t(l, "island-locked"),
    };
    html::span(out, "", &text);
    out.push_str("</p><ul class=\"lkl\">");
    for (i, master) in c.missing.iter().enumerate() {
        out.push_str("<li><span class=\"pf1\"><canvas class=\"npc\" data-npc=\"");
        out.push_str(&i.to_string());
        out.push_str("\" aria-hidden=\"true\"></canvas></span><span class=\"lkt\"><b>");
        html::text(out, master.title_for(c.mine));
        out.push_str("</b><i>");
        html::text(
            out,
            &t_args(l, "master-with", &[("npc", Arg::Text(&master.npc))]),
        );
        out.push_str("</i></span></li>");
    }
    out.push_str("</ul>");
}

fn lock_acts(out: &mut String, l: Lang) {
    out.push_str("<div class=\"end-acts\">");
    button(
        out,
        "btn ghost",
        "back",
        Some(BACK_ICON),
        &t(l, "battle-back"),
    );
    button(
        out,
        "btn primary",
        "lessons",
        Some(BOOK_ICON),
        &t(l, "backpack-open-lessons"),
    );
    out.push_str("</div>");
}

/// Why the fight stopped, with "Back" and "Fight again".
fn stopped_html(out: &mut String, c: &Ctx, stop: Stop) {
    let key = match stop {
        Stop::SignIn => "island-guest-sign-in",
        Stop::Unavailable => "assessment-unavailable",
        Stop::ServerError => "study-server-error",
        Stop::Lost => "battle-lost",
    };
    out.push_str("<div class=\"endc lose\" role=\"status\"><div class=\"banner err\">");
    icon(out, WARN_ICON);
    html::span(out, "", &guest_text(c.l, key));
    out.push_str("</div>");
    if c.wide {
        out.push_str("<div class=\"end-acts\">");
        button(
            out,
            "btn ghost",
            "back",
            Some(BACK_ICON),
            &t(c.l, "battle-back"),
        );
        if stop != Stop::SignIn {
            button(
                out,
                "btn primary",
                "again",
                Some(AGAIN_ICON),
                &t(c.l, "battle-fight-again"),
            );
        }
        out.push_str("</div>");
    }
    out.push_str("</div>");
}

/// The turn area: the rules, the attack or question, the phase 2
/// introduction, an ending, the locked buttons, or why it stopped.
fn turn_html(out: &mut String, c: &Ctx, play: &BattlePlay) {
    match play.screen() {
        Screen::Waiting => html::rich_in(out, "p", "cat-msg", &t(c.l, "lessons-loading")),
        Screen::Rules => rules_html(out, c, play),
        Screen::Phase2Intro => phase2_html(out, c, play),
        Screen::Ended { won } => end_html(out, c, play, *won),
        Screen::Locked(missing) => {
            if c.wide {
                out.push_str("<div class=\"lockc acts-only\">");
                lock_acts(out, c.l);
            } else {
                out.push_str("<div class=\"lockc\">");
                lock_list_html(out, c, missing);
            }
            out.push_str("</div>");
        }
        Screen::Stopped(stop) => stopped_html(out, c, *stop),
        Screen::Turn => match play.turn() {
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
                    count: play.count(),
                };
                card_html(out, c.l, &card);
                techniques_html(out, c, play, options);
            }
            Some(BossView::Question { view, .. }) => {
                question_html(out, c, play, view);
                spot_html(out, c.l, c.report);
            }
            None => html::rich_in(out, "p", "cat-msg", &t(c.l, "lessons-loading")),
        },
    }
}

/// The phone's bottom bar: the coffee and the main button, or the
/// screen's own buttons.
fn bar_html(out: &mut String, c: &Ctx, play: &BattlePlay) {
    let l = c.l;
    match play.screen() {
        // The coffee shows from the start, off until the fight begins, as
        // on a computer.
        Screen::Rules => {
            coffee_button(out, l, play, true);
            button(
                out,
                "btn primary",
                "start",
                Some(SWORD_ICON),
                &t(l, "battle-start"),
            );
        }
        Screen::Phase2Intro => button(out, "btn primary", "next", None, &t(l, "battle-continue")),
        Screen::Ended { .. } => {
            button(
                out,
                "btn ghost",
                "back",
                Some(BACK_ICON),
                &t(l, "battle-back"),
            );
            button(
                out,
                "btn primary",
                "again",
                Some(AGAIN_ICON),
                &t(l, "battle-fight-again"),
            );
        }
        Screen::Locked(_) => lock_acts_bar(out, l),
        Screen::Stopped(stop) => {
            button(
                out,
                "btn ghost",
                "back",
                Some(BACK_ICON),
                &t(l, "battle-back"),
            );
            if *stop != Stop::SignIn {
                button(
                    out,
                    "btn primary",
                    "again",
                    Some(AGAIN_ICON),
                    &t(l, "battle-fight-again"),
                );
            }
        }
        Screen::Waiting | Screen::Turn => {
            coffee_button(out, l, play, true);
            if play.result().is_some() {
                out.push_str("<button class=\"pbtn go\" type=\"button\" data-act=\"next\">");
                html::text(out, &t(l, "battle-continue"));
                icon(out, NEXT_ICON);
                out.push_str("</button>");
            } else {
                let go = t(l, "battle-continue");
                out.push_str("<button class=\"pbtn locked\" type=\"button\" aria-disabled=\"true\" aria-label=\"");
                html::text(out, &go);
                out.push_str(" · ");
                html::text(out, &t(l, "battle-answer-to-go-on"));
                out.push_str("\">");
                icon(out, LOCK_ICON);
                html::text(out, &go);
                out.push_str("</button>");
            }
        }
    }
}

fn lock_acts_bar(out: &mut String, l: Lang) {
    button(
        out,
        "btn ghost",
        "back",
        Some(BACK_ICON),
        &t(l, "battle-back"),
    );
    button(
        out,
        "btn primary",
        "lessons",
        Some(BOOK_ICON),
        &t(l, "backpack-open-lessons"),
    );
}

/// Whether the phone shows the big figure (the start, the locked screen,
/// an ending) instead of the compact header.
fn big_on_phone(play: &BattlePlay) -> bool {
    matches!(
        play.screen(),
        Screen::Waiting
            | Screen::Rules
            | Screen::Locked(_)
            | Screen::Ended { .. }
            | Screen::Stopped(_)
    )
}

/// The class of the panel: the computer's panel, or the phone's sheet,
/// big or compact.
pub fn panel_class(c: &Ctx, play: &BattlePlay) -> &'static str {
    match (c.wide, big_on_phone(play)) {
        (true, _) => "battle wide",
        (false, true) => "battle ph big",
        (false, false) => "battle ph",
    }
}

/// The whole screen, inside the panel.
pub fn screen_html(c: &Ctx, play: &BattlePlay) -> String {
    let l = c.l;
    let mut out = String::new();
    let label = t_args(
        l,
        "battle-canvas-aria",
        &[
            ("boss", Arg::Text(&c.info.name)),
            ("island", Arg::Text(&c.info.island_name)),
        ],
    );
    let close = t(l, "dialog-close");
    let close_button = |out: &mut String| {
        out.push_str("<button class=\"icon-btn\" type=\"button\" data-act=\"close\" aria-label=\"");
        html::text(out, &close);
        out.push_str("\">");
        icon(out, CLOSE_ICON);
        out.push_str("</button>");
    };
    let locked = match play.screen() {
        Screen::Locked(missing) => Some(missing),
        _ => None,
    };
    let in_fight = !matches!(play.screen(), Screen::Waiting | Screen::Locked(_));
    // The text box shows during a turn, and when the boss has a line for
    // this moment.
    let say = (matches!(play.screen(), Screen::Turn) && play.turn().is_some())
        || play.boss_line().is_some();
    if c.wide {
        out.push_str("<div class=\"bt-h\"><h2 id=\"bt-n\" class=\"bt-name\">");
        html::text(&mut out, &c.info.name);
        out.push_str("</h2>");
        phase_chip(&mut out, l, play);
        close_button(&mut out);
        out.push_str("</div><div class=\"bt-main\"><div class=\"bt-stage\"><div class=\"bt-cvw\">");
        canvas(&mut out, "boss-cv", 3, Some(&label));
        out.push_str("</div>");
        if let Some(missing) = locked {
            out.push_str("<div class=\"bt-side lk-side\">");
            island_chip(&mut out, c);
            out.push_str("<div class=\"lockc side\">");
            lock_list_html(&mut out, c, missing);
            out.push_str("</div></div>");
        } else {
            out.push_str("<div class=\"bt-side\">");
            island_chip(&mut out, c);
            if in_fight {
                life_html(&mut out, l, play);
                player_html(&mut out, l, play, true);
            }
            out.push_str("</div>");
        }
        out.push_str("</div>");
        if say {
            say_html(&mut out, c, play);
        }
        out.push_str("<div class=\"bt-turn\">");
        turn_html(&mut out, c, play);
        out.push_str("</div></div>");
        return out;
    }
    if big_on_phone(play) {
        out.push_str(
            "<div class=\"bt-h\"><div class=\"bt-hinfo\"><h2 id=\"bt-n\" class=\"bt-name\">",
        );
        html::text(&mut out, &c.info.name);
        out.push_str("</h2><div class=\"bt-chips\">");
        phase_chip(&mut out, l, play);
        island_chip(&mut out, c);
        out.push_str("</div></div>");
        close_button(&mut out);
        out.push_str(
            "</div><div class=\"bt-main\"><div class=\"bt-stage big\"><div class=\"bt-cvw\">",
        );
        canvas(&mut out, "boss-cv", 2, Some(&label));
        out.push_str("</div></div>");
        if locked.is_none() && in_fight {
            out.push_str("<div class=\"bt-bars\">");
            life_html(&mut out, l, play);
            player_html(&mut out, l, play, false);
            out.push_str("</div>");
        }
    } else {
        out.push_str("<div class=\"bt-h\"><div class=\"bt-cvw\">");
        canvas(&mut out, "boss-cv", 1, Some(&label));
        out.push_str("</div><div class=\"bt-hinfo\"><h2 id=\"bt-n\" class=\"bt-name\">");
        html::text(&mut out, &c.info.name);
        out.push_str("</h2><div class=\"bt-chips\">");
        phase_chip(&mut out, l, play);
        out.push_str("</div>");
        life_html(&mut out, l, play);
        out.push_str("</div>");
        close_button(&mut out);
        out.push_str("</div><div class=\"bt-main\">");
        player_html(&mut out, l, play, false);
    }
    if say {
        say_html(&mut out, c, play);
    }
    out.push_str("<div class=\"bt-turn\">");
    turn_html(&mut out, c, play);
    out.push_str("</div></div><div class=\"bt-bar\">");
    bar_html(&mut out, c, play);
    out.push_str("</div>");
    out
}

// ---------------------------------------------------------------------------
// The browser side: the figure canvases and the component.

/// Every boss picture drawn this visit, one offscreen canvas each,
/// shared by the battle screen and the catalog's rows.
// Book ch. 15 (`Rc<RefCell<…>>`): the cache has several owners (the
// battle's canvases, every catalog row) and each of them may add a picture.
// `Rc` shares it without copying; `RefCell` lets a shared owner borrow it
// mutably for the moment it adds one, checked while the program runs.
#[derive(Clone, Default)]
pub struct BossArt {
    cache: Rc<RefCell<FigureCache<Rc<HtmlCanvasElement>>>>,
}

/// The art handle the views keep (`LocalStorage`: canvases and `Rc`s stay
/// on the page's one thread).
pub type BossArtSlot = StoredValue<BossArt, LocalStorage>;

impl BossArt {
    /// The picture of `look` for `key`, drawn the first time.
    fn picture(&self, look: &BossLook, key: ArtKey) -> Option<Rc<HtmlCanvasElement>> {
        let made = self.cache.borrow_mut().get_or_make(key.clone(), || {
            let pic = boss::draw(look, key.frame, key.night, key.portrait);
            Rc::new(to_canvas(&pic).unwrap_or_else(empty_canvas))
        });
        Some(made)
    }

    /// Paints `canvas` (whose CSS size is `side` × `zoom`) with the picture
    /// of `look`, sharp at the screen's pixel ratio.
    pub fn paint(&self, canvas: &HtmlCanvasElement, look: &BossLook, key: ArtKey, zoom: u32) {
        let side = if key.portrait { PORTRAIT } else { SIZE } as u32;
        let dpr = web_sys::window().map_or(1.0, |w| w.device_pixel_ratio());
        let scale = crate::render::camera::pick_scale(dpr).unsigned_abs();
        let px = side * zoom.max(1) * scale;
        if canvas.width() != px {
            canvas.set_width(px);
            canvas.set_height(px);
        }
        let Some(picture) = self.picture(look, key) else {
            return;
        };
        let Some(ctx) = crate::render::cache::context(canvas) else {
            return;
        };
        ctx.set_image_smoothing_enabled(false);
        let p = f64::from(px);
        let _ = ctx.draw_image_with_html_canvas_element_and_dw_and_dh(&picture, 0.0, 0.0, p, p);
    }
}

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

fn empty_canvas() -> HtmlCanvasElement {
    use wasm_bindgen::JsCast;
    web_sys::window()
        .and_then(|w| w.document())
        .and_then(|d| d.create_element("canvas").ok())
        .and_then(|e| e.dyn_into().ok())
        .expect("a document can always make a canvas")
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
    pub draw: Drawer,
    pub art: BossArtSlot,
}

/// Whether the window is a computer's (the panel) or a phone's (the sheet).
fn wide_now() -> bool {
    window()
        .inner_width()
        .ok()
        .and_then(|w| w.as_f64())
        .is_some_and(|w| w >= 700.0)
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

/// Where the focused line, option or technique of the battle will be once
/// the screen is written again; `None` when none of them has the focus.
fn held_choice() -> Option<String> {
    let focused = document().active_element()?;
    focused.closest(".battle").ok().flatten()?;
    // Book ch. 13 (iterators): `find_map` stops at the first name that gives
    // a selector.
    ["data-n", "data-opt", "data-tech"]
        .into_iter()
        .find_map(|name| {
            let value = focused.get_attribute(name)?;
            Some(format!("[{name}=\"{value}\"]"))
        })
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
    outline: Rc<Outline>,
    techniques: RwSignal<Load<Rc<Vec<TechniqueView>>>, LocalStorage>,
    play: RwSignal<Option<BattlePlay>>,
    send: Callback<ClientMsg, bool>,
    /// The reports of questions (M9 Task 24).
    questions: QuestionDesk,
    guest: bool,
    /// The player's track (`None` for a guest).
    mine: Option<Track>,
    night: bool,
    actions: BattleActions,
) -> impl IntoView {
    let l = lang;
    let root = NodeRef::<Div>::new();
    let wide = RwSignal::new(wide_now());
    let on_resize = window_event_listener(leptos::ev::resize, move |_| {
        let now = wide_now();
        if now != wide.get_untracked() {
            wide.set(now);
        }
    });
    on_cleanup(move || on_resize.remove());
    let look = info.look();
    let boss_id = info.boss.clone();
    // Each technique's island palette, from the outline: its master's
    // island.
    let palettes: HashMap<TechniqueId, String> = outline
        .tracks
        .iter()
        .flat_map(|t| &t.islands)
        .flat_map(|i| i.masters.iter().map(move |m| (i, m)))
        .flat_map(|(i, m)| {
            m.techniques
                .iter()
                .map(move |id| (id.clone(), i.island.id().to_string()))
        })
        .collect();
    let track = info.island.track();
    let info = StoredValue::new_local(info);
    let outline = StoredValue::new_local(outline);
    let palettes = StoredValue::new_local(palettes);
    let still = still_now();
    // The figure's pose: idle, or the reaction to the last result, or the
    // ending's pose; and when it started.
    let anim = StoredValue::new((Pose::Idle, 0.0_f64));
    let shown_result = StoredValue::new(false);
    // The HTML on the screen now.
    let written = StoredValue::new(String::new());
    let painted = StoredValue::new(None::<Frame>);
    let looks = StoredValue::new_local(Vec::<Look>::new());

    let paint_all = {
        let look = look.clone();
        let boss_id = boss_id.clone();
        move |force: bool| {
            let Some(el) = root.get_untracked() else {
                return;
            };
            let (pose, since) = anim.get_value();
            let frame = boss::frame_at(pose, since, now_ms(), still);
            if !force && painted.get_value() == Some(frame) {
                return;
            }
            painted.set_value(Some(frame));
            let canvases = el.query_selector_all("canvas.boss-cv, canvas.boss-pt").ok();
            let Some(list) = canvases else {
                return;
            };
            for k in 0..list.length() {
                use wasm_bindgen::JsCast;
                let Some(canvas) = list
                    .item(k)
                    .and_then(|n| n.dyn_into::<HtmlCanvasElement>().ok())
                else {
                    continue;
                };
                let portrait = canvas.class_name() == "boss-pt";
                let zoom = canvas
                    .get_attribute("data-z")
                    .and_then(|z| z.parse().ok())
                    .unwrap_or(1);
                // The text box's portrait stays still; the figure moves.
                let frame = if portrait {
                    Frame::still(Pose::Idle, 0)
                } else {
                    frame
                };
                actions.art.with_value(|art| {
                    art.paint(
                        &canvas,
                        &look,
                        ArtKey::new(&boss_id, frame, night, portrait),
                        zoom,
                    );
                });
            }
        }
    };
    let paint_all = StoredValue::new_local(paint_all);

    // Writes the screen whenever the fight, the technique names or the
    // layout change, then paints its canvases.
    Effect::new(move |_| {
        use wasm_bindgen::JsCast;
        let wide = wide.get();
        let names = techniques.get();
        let Some(el) = root.get() else {
            return;
        };
        play.with(|p| {
            let Some(p) = p else {
                return;
            };
            // The figure reacts to the server's result once, and stays in
            // the ending's pose.
            let result = p.result().map(|r| r.right);
            match (p.screen(), result) {
                (Screen::Ended { won }, _) => {
                    let pose = if *won {
                        Pose::Defeated
                    } else {
                        Pose::Victorious
                    };
                    if anim.get_value().0 != pose {
                        anim.set_value((pose, now_ms()));
                    }
                }
                (_, Some(right)) if !shown_result.get_value() => {
                    shown_result.set_value(true);
                    anim.set_value((if right { Pose::Hit } else { Pose::Attack }, now_ms()));
                }
                (_, None) => {
                    shown_result.set_value(false);
                    if anim.get_value().0 != Pose::Idle {
                        anim.set_value((Pose::Idle, now_ms()));
                    }
                }
                _ => {}
            }
            let named: HashMap<&TechniqueId, &TechniqueView> = match &names {
                Load::Ready(list) => list.iter().map(|t| (&t.id, t)).collect(),
                _ => HashMap::new(),
            };
            let technique = |id: &TechniqueId| {
                let island = palettes
                    .with_value(|p| p.get(id).cloned())
                    .unwrap_or_default();
                TechniqueButton {
                    name: named
                        .get(id)
                        .map_or_else(|| id.to_string(), |t| t.name.clone()),
                    token: pixel::technique_at(id.as_str(), pixel::island_palette(&island), 2),
                }
            };
            outline.with_value(|outline| {
                let missing_ids: Vec<MasterId> = match p.screen() {
                    Screen::Locked(Missing::Masters(ids)) => ids.clone(),
                    _ => Vec::new(),
                };
                let missing: Vec<&MasterOutline> = missing_ids
                    .iter()
                    .filter_map(|id| find_master(outline, id))
                    .collect();
                looks.set_value(
                    missing
                        .iter()
                        .map(|m| portrait_look(m.npc_look.as_ref()))
                        .collect(),
                );
                info.with_value(|info| {
                    let c = Ctx {
                        l,
                        wide,
                        info,
                        guest,
                        track,
                        mine,
                        technique: &technique,
                        missing,
                        opened: p.opened(),
                        report: questions.spot(Seen::Fight(p)),
                    };
                    el.set_class_name(panel_class(&c, p));
                    let html = screen_html(&c, p);
                    // Writing the same screen again would only drop the focus:
                    // most updates of the fight (a key with nothing to do)
                    // change nothing.
                    if written.with_value(|old| *old == html) {
                        return;
                    }
                    keep_snippet();
                    let held = held_choice();
                    el.set_inner_html(&html);
                    written.set_value(html);
                    // A coffee does change it, and the turn goes on.
                    if let Some(same) = held
                        .and_then(|selector| el.query_selector(&selector).ok().flatten())
                        .and_then(|same| same.dyn_into::<web_sys::HtmlElement>().ok())
                    {
                        let _ = same.focus();
                    }
                });
            });
        });
        // The masters' portraits of the locked screen.
        if let Ok(list) = el.query_selector_all("canvas.npc[data-npc]") {
            for k in 0..list.length() {
                let Some(canvas) = list
                    .item(k)
                    .and_then(|n| n.dyn_into::<HtmlCanvasElement>().ok())
                else {
                    continue;
                };
                let i: usize = canvas
                    .get_attribute("data-npc")
                    .and_then(|n| n.parse().ok())
                    .unwrap_or(0);
                let (w, h) = (
                    crate::render::topdown::sprite::SPRITE_W.unsigned_abs(),
                    crate::render::topdown::sprite::SPRITE_H.unsigned_abs(),
                );
                let _ = canvas.set_attribute("style", &format!("width:{w}px;height:{h}px"));
                if let Some(look) = looks.with_value(|v| v.get(i).copied()) {
                    actions
                        .draw
                        .with_value(|draw| draw(&canvas, &look, (w, h), 1));
                }
            }
        }
        paint_all.with_value(|paint| paint(true));
    });

    // The figure's stepped animation: a tick repaints only when its frame
    // changes.
    if !still {
        let handle = set_interval_with_handle(
            move || paint_all.with_value(|paint| paint(false)),
            std::time::Duration::from_millis(60),
        );
        if let Ok(handle) = handle {
            on_cleanup(move || handle.clear());
        }
    }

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
    let boss_again = boss_id.clone();
    let again = move || {
        let (fresh, msg) = BattlePlay::start(boss_again.clone());
        play.set(Some(fresh));
        shown_result.set_value(false);
        anim.set_value((Pose::Idle, now_ms()));
        if !send.run(msg) {
            play.update(|p| {
                if let Some(p) = p {
                    p.on_disconnect();
                }
            });
        }
    };
    let again = StoredValue::new_local(again);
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
            Some("start") => act(&|p| {
                p.begin();
                None
            }),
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
    // The keys: 1–8 pick, C drinks, Enter goes on.
    let on_key = window_event_listener(leptos::ev::keydown, move |e| {
        use wasm_bindgen::JsCast;
        // With the dialog of a report open, the keys are its own.
        if questions.is_open() {
            return;
        }
        // A focused line of a `bug` question takes its keys first.
        if line_key(&e) {
            return;
        }
        if e.ctrl_key() || e.meta_key() || e.alt_key() || e.repeat() {
            return;
        }
        let key = e.key();
        let typing = e
            .target()
            .and_then(|t| t.dyn_into::<web_sys::HtmlElement>().ok())
            .is_some_and(|el| is_typing_target(&el.tag_name(), el.is_content_editable()));
        match battle_key(&key, typing) {
            BattleKey::Nothing => {}
            BattleKey::Coffee => act(&BattlePlay::drink),
            BattleKey::Enter => {
                let target = e
                    .target()
                    .and_then(|t| t.dyn_into::<web_sys::Element>().ok());
                // A focused button does its own thing.
                if target.is_some_and(|el| el.closest("button").ok().flatten().is_some()) {
                    return;
                }
                act(&|p| {
                    if *p.screen() == Screen::Rules {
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

    view! {
        <div class="scrim bts"></div>
        <div class="battle" node_ref=root role="dialog" aria-modal="true" aria-labelledby="bt-n"
            tabindex="-1" on:click=on_click></div>
    }
}

/// `?bossSheet` (debug builds only): every figure, in every pose and
/// frame, at 2× and 1×, the generic figure in several palettes, and the
/// head crops, for the Designer's review.
#[cfg(debug_assertions)]
#[component]
pub fn BossSheet(art: BossArtSlot) -> impl IntoView {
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
                for (zoom, night) in [(2, false), (1, false), (1, true)] {
                    out.push_str(&format!(
                        "<canvas class=\"boss-cv\" data-b=\"{id}\" data-i=\"{island}\" data-nm=\"{name}\" data-p=\"{}\" data-f=\"{f}\" data-z=\"{zoom}\" data-night=\"{night}\" style=\"width:{}px;height:{}px\"></canvas>",
                        Pose::ALL.iter().position(|p| *p == pose).unwrap_or(0),
                        96 * zoom,
                        96 * zoom
                    ));
                }
                out.push_str(&format!("<figcaption>{pose:?} {f}</figcaption></figure>"));
            }
        }
        out.push_str(&format!(
            "<figure><canvas class=\"boss-pt\" data-b=\"{id}\" data-i=\"{island}\" data-nm=\"{name}\" data-z=\"1\" style=\"width:36px;height:36px\"></canvas><canvas class=\"boss-pt\" data-b=\"{id}\" data-i=\"{island}\" data-nm=\"{name}\" data-z=\"2\" style=\"width:72px;height:72px\"></canvas><figcaption>portrait 1× 2×</figcaption></figure>"
        ));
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
            use wasm_bindgen::JsCast;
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
            let portrait = canvas.class_name() == "boss-pt";
            let pose = Pose::ALL[get("data-p").parse::<usize>().unwrap_or(0).min(4)];
            let frame = Frame::still(pose, get("data-f").parse().unwrap_or(0));
            let zoom = get("data-z").parse().unwrap_or(1);
            let night = get("data-night") == "true";
            let key = ArtKey::new(&boss, frame, night, portrait);
            art.with_value(|art| art.paint(&canvas, &look, key, zoom));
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
/// around each place the screens get; for `moments`, `n` players, `target`,
/// the number of the one in turn, and `far=player`.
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
    let boss_for = |n: usize| {
        let (id, look) = if n == 1 { &golem } else { &pointer };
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
    use wasm_bindgen::JsCast;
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

    use super::*;

    /// A card without a ticket or a counter.
    fn card<'a>(format: AttackFormat, name: &'a str, title: &'a str, text: &'a str) -> Card<'a> {
        Card {
            format,
            name,
            title,
            text,
            ticket: None,
            count: None,
        }
    }

    #[test]
    fn counter_text() {
        let attack = Count::of_turn(2, 4, 1).unwrap();
        let question = Count::of_turn(3, 5, 2).unwrap();
        assert_eq!(super::counter_text(Lang::En, attack), "Attack 2 of 4");
        assert_eq!(super::counter_text(Lang::Pt, attack), "Ataque 2 de 4");
        assert_eq!(super::counter_text(Lang::En, question), "Question 3 of 5");
        assert_eq!(super::counter_text(Lang::Pt, question), "Pergunta 3 de 5");
        // The card's header carries it.
        let mut out = String::new();
        let shown = Card {
            count: Some(attack),
            ..card(
                AttackFormat::Stack,
                "Null Ray",
                "",
                "java.lang.NullPointerException",
            )
        };
        card_html(&mut out, Lang::En, &shown);
        assert!(out.contains("<span class=\"ac-of\">Attack 2 of 4</span>"));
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
                ("svc", "INC-6120".to_string()),
                ("sev", "SEV-2".to_string())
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
            [("svc", "INC-1".to_string()), ("sev", "SEV-2".to_string())]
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
            .find("<div class=\"tk-h\"><span class=\"svc\">INC-6120</span><span class=\"sev\">SEV-2</span></div>")
            .expect("the header");
        assert!(head < out.find("<h5 class=\"tk-t\">").unwrap());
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
        question_screen(view, None)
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

    /// The screen of a phase 2 question, after the player's `pick` if any.
    fn question_screen(view: QuestionView, pick: Option<Pick>) -> String {
        let mut play = asked(view);
        if let Some(pick) = pick {
            assert!(play.answer(BossPick::Answer(pick)).is_some());
        }
        play_screen(&play)
    }

    /// The screen of `play`, on a computer.
    fn play_screen(play: &BattlePlay) -> String {
        let info = BattleInfo {
            boss: BossId::new("jvm-golem").unwrap(),
            name: "JVM Golem".to_string(),
            island: IslandRef::try_from("java/jvm".to_string()).unwrap(),
            island_name: "JVM".to_string(),
            island_n: 1,
        };
        let c = Ctx {
            l: Lang::En,
            wide: true,
            info: &info,
            guest: false,
            track: Track::Java,
            mine: None,
            technique: &|id| TechniqueButton {
                name: id.to_string(),
                token: String::new(),
            },
            missing: Vec::new(),
            opened: None,
            report: Spot::Nothing,
        };
        screen_html(&c, play)
    }

    #[test]
    fn bug_lines_take_the_focus_until_one_is_sent() {
        let stops = |pick| {
            let view = QuestionView::Bug {
                q: None,
                code: "a();\nb();".to_string(),
                lang: None,
                nature: None,
            };
            let html = question_screen(view, pick);
            html.matches("tabindex=\"0\" role=\"button\"").count()
        };
        assert_eq!(stops(None), 2);
        assert_eq!(stops(Some(Pick::Line(1))), 0, "on its way");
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
            assert!(
                html.contains("<div class=\"opts g2 code\" role=\"group\" data-lang=\"kotlin\">")
            );
            assert!(html.contains("<button class=\"opt code"));
            assert!(html.contains("<span class=\"cl\""), "drawn as code lines");
            assert!(html.contains("Pick the right snippet."));
            assert!(html.contains("Question 1 of 2"));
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
        let options = html.find("<div class=\"opts g2\" role=\"group\">").unwrap();
        assert!(question < block && block < options);
        let code = &html[block..options];
        assert_eq!(code.matches("<div class=\"l\"").count(), 3, "{code}");
        assert!(code.contains("&lt;") && !code.contains("<b>"), "{code}");
        // It is read, not picked.
        assert!(!code.contains("pick") && !code.contains("data-opt"));
        // One-line options next to code are plain text, on their number keys.
        assert!(!html.contains("opt code"));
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
            let shown = format!("<span class=\"ot\"><span class=\"\">{escaped}</span></span>");
            assert!(html.contains(&shown), "{shown} in {html}");
        }
        let html = choice_screen(&["Use `fmt` here"], Some("start();"), Some("java"));
        assert!(html.contains("<span class=\"mc\">fmt</span>"));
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
        let info = BattleInfo {
            boss,
            name: "JVM Golem".to_string(),
            island: IslandRef::try_from("java/jvm".to_string()).unwrap(),
            island_name: "JVM".to_string(),
            island_n: 1,
        };
        for wide in [true, false] {
            let c = Ctx {
                l: Lang::En,
                wide,
                info: &info,
                guest: false,
                track: Track::Java,
                mine: None,
                technique: &|id| TechniqueButton {
                    name: id.to_string(),
                    token: String::new(),
                },
                missing: Vec::new(),
                opened: None,
                report: Spot::Nothing,
            };
            let html = screen_html(&c, &play);
            assert!(html.contains("<div class=\"bt-say line\""), "wide {wide}");
            assert!(
                html.contains("<q>Your heap is &lt;mine&gt;.</q>"),
                "escaped"
            );
        }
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
        assert!(out.contains("com.<wbr>example.<wbr>orders"));
        assert!(
            out.contains("Refused &lt;dock&gt;"),
            "server text is escaped"
        );
        assert!(out.contains("Exception"));
        assert!(out.contains("<span class=\"kw2\">Caused by:</span>"));
        let mut pt = String::new();
        card_html(
            &mut pt,
            Lang::Pt,
            &card(AttackFormat::Stack, "x", "y", stack),
        );
        assert!(pt.contains("<span class=\"kw2\">Causado por:</span>"));
        assert_eq!(t(Lang::Pt, "battle-key-enter"), "Enter");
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
        assert!(out.contains("<span class=\"svc\">INC-1</span><span class=\"sev\">SEV-2</span>"));
        assert!(out.contains("Chamado"));
        assert!(out.contains("<h5 class=\"tk-t\">"));
    }

    #[test]
    fn code_options_break_at_token_boundaries() {
        assert_eq!(code_breaks("f(a, b)"), "f(\u{200b}a, \u{200b}b)");
        assert_eq!(code_breaks("f()"), "f()");
        assert_eq!(code_breaks("g(\"x, y\")"), "g(\u{200b}\"x, y\")");
        // A call chain breaks before each dot, never inside a name; a
        // number's dot and a dot inside a string stay.
        assert_eq!(
            code_breaks("HttpRequest.newBuilder(uri).build()"),
            "HttpRequest\u{200b}.newBuilder(\u{200b}uri)\u{200b}.build()"
        );
        assert_eq!(code_breaks("x = 1.5;"), "x = 1.5;");
        let mut out = String::new();
        code_option(&mut out, "var x = f(a, b);", "java");
        assert!(out.contains('\u{200b}'));
        assert!(out.starts_with("<span class=\"cl\" style=\"padding-left:2ch\">"));
    }

    #[test]
    fn a_long_quoted_url_breaks_after_its_slashes_and_dots() {
        // Inside quotes a line may break after `/` and `.`, but not
        // between the two slashes of `//` nor right before the closing quote.
        assert_eq!(
            code_breaks("get(\"https://api.partner.example/v1/cep/\" + cep)"),
            "get(\u{200b}\"https://\u{200b}api.\u{200b}partner.\u{200b}example/\u{200b}v1/\u{200b}cep/\" + cep)"
        );
        assert_eq!(code_breaks("s(\"a.b\")"), "s(\u{200b}\"a.\u{200b}b\")");
        // Outside quotes a name is still never cut, even next to a URL.
        assert_eq!(
            code_breaks("uri(\"x/y\").build()"),
            "uri(\u{200b}\"x/\u{200b}y\")\u{200b}.build()"
        );
        assert_eq!(code_breaks("a/b + c.d"), "a/b + c\u{200b}.d");
        // The break chances survive the colouring into the option's HTML.
        let mut out = String::new();
        code_option(&mut out, "f(\"https://a.example/b\");", "java");
        assert!(out.contains("a.\u{200b}example/\u{200b}b"));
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
            (Some(Track::Rust), "<b>Money in Rust</b>"),
            (Some(Track::Java), "<b>Money in Java</b>"),
            (None, "<b>Money in Java</b>"),
        ] {
            let c = Ctx {
                l: Lang::En,
                wide: true,
                info: &info,
                guest: mine.is_none(),
                track: Track::Core,
                mine,
                technique: &|id| TechniqueButton {
                    name: id.to_string(),
                    token: String::new(),
                },
                missing: vec![&master],
                opened: None,
                report: Spot::Nothing,
            };
            let mut out = String::new();
            lock_list_html(&mut out, &c, &Missing::Masters(vec![master.id.clone()]));
            assert!(out.contains(title), "{mine:?}: {out}");
        }
    }

    #[test]
    fn the_phone_rules_screen_shows_the_coffee_off() {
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
        let c = Ctx {
            l: Lang::En,
            wide: false,
            info: &info,
            guest: false,
            track: Track::Core,
            mine: None,
            technique: &|id| TechniqueButton {
                name: id.to_string(),
                token: String::new(),
            },
            missing: Vec::new(),
            opened: None,
            report: Spot::Nothing,
        };
        let mut bar = String::new();
        bar_html(&mut bar, &c, &play);
        let coffee = bar.find("data-act=\"coffee\"").expect("the coffee button");
        assert!(bar[coffee..].contains(" disabled>"), "off before the fight");
        assert!(bar.contains("data-act=\"start\""));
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
