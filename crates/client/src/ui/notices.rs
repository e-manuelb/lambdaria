//! The progress notices (M3 Task 18), as the approved reference
//! `m3-backpack-review` orders them (`backpack.html?toast=...`): the M2
//! notice's place, one icon each, and a button on some.
//!
//! - A chapter done, a boss beaten and "progress moved" stay 2.5 s (the M2
//!   time); a master done, an extra chapter and an island opened have a
//!   button and stay 6 s; the guest notice stays until it is closed or
//!   "Sign in" is pressed.
//! - "The privacy policy changed." (M9 Task 19) stays long enough to be
//!   noticed as the game opens, with "Read" and a close button.
//! - Several at once stack upwards, the newest at the bottom (where the M2
//!   notice sits): at most 3 on a wide screen, 2 on a phone and 1 on a
//!   phone held sideways ([`max_notices`]). The rest wait in line and show
//!   when one goes.
//!
//! Every notice but that last one comes from a server frame (the server is
//! the judge); the queue is plain Rust, tested on the host.

use lambdaria_shared::content::MasterId;
use leptos::prelude::*;

use crate::chat_log::WIDE_PX;
use crate::i18n::{Arg, Lang, t, t_args};
use crate::ui::icon::Icon;
use crate::ui::parts::{Button, IconButton, Mark, Notice as Line};
use crate::ui::sanction::guest_text;

/// How long a plain notice stays (the M2 notice's time).
pub const PLAIN_MS: u64 = 2_500;
/// How long a notice with a button stays.
pub const ACTION_MS: u64 = 6_000;
/// How long the notice of a new policy stays: the page has just opened, and
/// it comes only once.
pub const POLICY_MS: u64 = 20_000;
/// The most notices shown at once on a wide screen, on a phone, and on a
/// phone held sideways.
pub const MAX_WIDE: usize = 3;
pub const MAX_PHONE: usize = 2;
pub const MAX_SIDEWAYS: usize = 1;
/// Under this height a window is low (`is_low`).
const LOW_UNDER_H: f64 = 480.0;
/// A phone held sideways: a low window at least this wide (an upright phone
/// with its keyboard up is low too, but narrower).
const SIDEWAYS_FROM_W: f64 = 480.0;
/// The most technique names a "master done" notice lists.
const MAX_NAMES: usize = 3;

/// A notice about the player's progress.
// Book ch. 6 (enums with data): each notice carries the names it shows;
// `match` on it picks the text, the icon, the button and the time.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Notice {
    /// "Chapter k of n done: <title>".
    ChapterDone { k: u8, n: u8, title: String },
    /// "Master done: <title>", with the techniques it gave.
    MasterDone {
        master: String,
        techniques: Vec<String>,
    },
    /// "An extra chapter is open: <title>", with "Take it".
    Extra {
        title: String,
        master: MasterId,
        chapter: u8,
    },
    /// "Island n is open: <name>", with "Open lessons".
    IslandOpen { n: usize, island: String },
    /// "You beat <boss>!".
    BossBeaten { boss: String },
    /// A guest's progress stays in this browser; with "Sign in".
    Guest,
    /// The guest's receipts became the account's progress.
    Moved,
    /// The privacy policy changed (ADR 049); with "Read".
    PolicyChanged,
}

/// What a notice's button does.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NoticeAction {
    OpenBackpack,
    /// Starts the extra chapter `.1` of master `.0`.
    TakeExtra(MasterId, u8),
    OpenLessons,
    SignIn,
    ReadPolicy,
}

impl Notice {
    /// How long it stays, or `None` for "until closed".
    pub fn stay_ms(&self) -> Option<u64> {
        match self {
            Notice::Guest => None,
            Notice::PolicyChanged => Some(POLICY_MS),
            Notice::MasterDone { .. } | Notice::Extra { .. } | Notice::IslandOpen { .. } => {
                Some(ACTION_MS)
            }
            Notice::ChapterDone { .. } | Notice::BossBeaten { .. } | Notice::Moved => {
                Some(PLAIN_MS)
            }
        }
    }

    /// Whether it may show now. The guest notice waits while a panel
    /// over the game is open (the lessons, the IDE, the dialogue, the
    /// backpack or a battle): on a phone, and even on a computer, it would
    /// sit on the answers, their feedback and the code. Those panels say it
    /// in their own words where it matters (the catalog's and backpack's
    /// guest note, the victory card), and the notice comes back, still with
    /// its "Sign in", when the panel closes.
    pub fn visible(&self, panel_open: bool) -> bool {
        guest_toast_visible(*self == Notice::Guest, panel_open)
    }

    /// Whether it has a close button: it may be on screen for long.
    fn closes(&self) -> bool {
        matches!(self, Notice::Guest | Notice::PolicyChanged)
    }

    fn icon(&self) -> Icon {
        match self {
            Notice::ChapterDone { .. } | Notice::Moved => Icon::Check,
            // A master's techniques went into the backpack.
            Notice::MasterDone { .. } => Icon::Pack,
            Notice::Extra { .. } => Icon::Star,
            Notice::IslandOpen { .. } => Icon::Boat,
            Notice::BossBeaten { .. } => Icon::Trophy,
            Notice::Guest => Icon::Info,
            Notice::PolicyChanged => Icon::Doc,
        }
    }

    /// Its text in `l`, and the smaller line under it, if any.
    pub fn text(&self, l: Lang) -> (String, Option<String>) {
        match self {
            Notice::ChapterDone { k, n, title } => (
                t_args(
                    l,
                    "toast-chapter-done",
                    &[
                        ("k", Arg::Num(i64::from(*k))),
                        ("n", Arg::Num(i64::from(*n))),
                        ("title", Arg::Text(title)),
                    ],
                ),
                None,
            ),
            Notice::MasterDone { master, techniques } => {
                let text = t_args(l, "toast-master-done", &[("master", Arg::Text(master))]);
                let small = (!techniques.is_empty()).then(|| {
                    let list = technique_list(l, techniques);
                    t_args(l, "toast-techniques", &[("list", Arg::Text(&list))])
                });
                (text, small)
            }
            Notice::Extra { title, .. } => (
                t_args(l, "toast-extra", &[("title", Arg::Text(title))]),
                None,
            ),
            Notice::IslandOpen { n, island } => (
                t_args(
                    l,
                    "toast-island-open",
                    &[("n", Arg::Num(*n as i64)), ("island", Arg::Text(island))],
                ),
                None,
            ),
            Notice::BossBeaten { boss } => (
                t_args(l, "toast-boss-beaten", &[("boss", Arg::Text(boss))]),
                None,
            ),
            Notice::Guest => (guest_text(l, "toast-guest"), None),
            Notice::Moved => (t(l, "toast-progress-moved"), None),
            Notice::PolicyChanged => (t(l, "policy-changed-notice"), None),
        }
    }

    /// Its button: the text's key and what it does.
    pub fn action(&self) -> Option<(&'static str, NoticeAction)> {
        match self {
            Notice::MasterDone { .. } => Some(("toast-open-backpack", NoticeAction::OpenBackpack)),
            Notice::Extra {
                master, chapter, ..
            } => Some((
                "toast-extra-take",
                NoticeAction::TakeExtra(master.clone(), *chapter),
            )),
            Notice::IslandOpen { .. } => Some(("backpack-open-lessons", NoticeAction::OpenLessons)),
            Notice::Guest => Some(("chat-guest-sign-in", NoticeAction::SignIn)),
            Notice::PolicyChanged => Some(("policy-read", NoticeAction::ReadPolicy)),
            Notice::ChapterDone { .. } | Notice::BossBeaten { .. } | Notice::Moved => None,
        }
    }
}

/// Whether a window `h` CSS pixels high is low, as a phone on its side is.
/// The other half of the rule is `@media (max-height: 479px)` in the styles,
/// which cannot read a number from here.
pub fn is_low(h: f64) -> bool {
    h < LOW_UNDER_H
}

/// How many notices fit at once in a window `w`×`h`, in CSS pixels. Held
/// sideways, a phone has room for one between the buttons at the top, the
/// minimap and the gestures.
pub fn max_notices(w: f64, h: f64) -> usize {
    if is_low(h) && w >= SIDEWAYS_FROM_W {
        MAX_SIDEWAYS
    } else if w >= WIDE_PX {
        MAX_WIDE
    } else {
        MAX_PHONE
    }
}

/// The rule behind [`Notice::visible`]: every other notice shows; the
/// guest's only with no panel open.
pub fn guest_toast_visible(is_guest: bool, panel_open: bool) -> bool {
    !(is_guest && panel_open)
}

/// The first [`MAX_NAMES`] names joined with commas, then "+N more".
pub fn technique_list(l: Lang, names: &[String]) -> String {
    let mut list = names
        .iter()
        .take(MAX_NAMES)
        .map(String::as_str)
        .collect::<Vec<_>>()
        .join(", ");
    if names.len() > MAX_NAMES {
        let more = (names.len() - MAX_NAMES) as i64;
        list.push(' ');
        list.push_str(&t_args(l, "toast-more", &[("count", Arg::Num(more))]));
    }
    list
}

/// A notice in the line, with its number.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Queued {
    pub id: u64,
    pub notice: Notice,
    /// Its timer runs (it is on screen).
    timed: bool,
    /// How many times it went back to waiting; a timer from before is void.
    turn: u32,
}

/// The time a notice on screen has: `ms` from now, [`Notices::time_up`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Timer {
    id: u64,
    turn: u32,
    ms: u64,
}

/// The notices to show, oldest first.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Notices {
    line: Vec<Queued>,
    next: u64,
}

impl Notices {
    /// Puts `notice` at the end of the line. The guest notice is shown
    /// once at a time.
    pub fn push(&mut self, notice: Notice) {
        if notice == Notice::Guest && self.line.iter().any(|q| q.notice == Notice::Guest) {
            return;
        }
        self.next += 1;
        self.line.push(Queued {
            id: self.next,
            notice,
            timed: false,
            turn: 0,
        });
    }

    /// Whether the guest notice waits: a panel is open, or there is a
    /// single place and others want it. It stays until closed, so there it
    /// would hold them all back.
    fn guest_waits(&self, max: usize, panel_open: bool) -> bool {
        panel_open || (max == 1 && self.line.iter().any(|q| q.notice != Notice::Guest))
    }

    /// The notices on screen when at most `max` fit: the oldest ones that
    /// may show now (see [`Notice::visible`]), so the newest shown is at
    /// the bottom and the later ones wait.
    pub fn shown(&self, max: usize, panel_open: bool) -> Vec<Queued> {
        let guest_waits = self.guest_waits(max, panel_open);
        self.line
            .iter()
            .filter(|q| q.notice.visible(guest_waits))
            .take(max)
            .cloned()
            .collect()
    }

    /// The timers that must start now, of the notices on screen without
    /// one; each is given once. A notice that no longer fits (the phone was
    /// turned) waits again, and later gets its whole time.
    pub fn start_timers(&mut self, max: usize, panel_open: bool) -> Vec<Timer> {
        let guest_waits = self.guest_waits(max, panel_open);
        let mut room = max;
        let mut timers = Vec::new();
        // Book ch. 8 (vectors): `&mut` lends each notice to be changed in
        // place.
        for q in &mut self.line {
            let on_screen = room > 0 && q.notice.visible(guest_waits);
            if on_screen {
                room -= 1;
            }
            if on_screen && !q.timed {
                let (id, turn) = (q.id, q.turn);
                timers.extend(q.notice.stay_ms().map(|ms| Timer { id, turn, ms }));
            }
            if !on_screen && q.timed {
                q.turn += 1;
            }
            q.timed = on_screen;
        }
        timers
    }

    /// `timer` ran out: its notice goes, unless it went back to waiting
    /// since.
    pub fn time_up(&mut self, timer: &Timer) {
        self.line
            .retain(|q| (q.id, q.turn) != (timer.id, timer.turn));
    }

    /// Takes notice `id` off (it was closed, or its button pressed).
    pub fn dismiss(&mut self, id: u64) {
        self.line.retain(|q| q.id != id);
    }
}

/// The stack of notices. `hold` keeps them on screen (the debug views
/// that photograph them).
#[component]
pub fn NoticeStack(
    lang: RwSignal<Lang>,
    notices: RwSignal<Notices>,
    /// How many fit: [`max_notices`].
    max: Signal<usize>,
    /// A panel is open over the game: the guest notice waits.
    panel_open: Signal<bool>,
    on_action: Callback<NoticeAction>,
    hold: bool,
) -> impl IntoView {
    // Book ch. 13 (closures): each timeout's closure captures its `timer`
    // by value, so it takes off that notice only.
    Effect::new(move |_| {
        let max = max.get();
        let panel_open = panel_open.get();
        let before = notices.get();
        let mut line = before.clone();
        let timers = line.start_timers(max, panel_open);
        // Setting the signal runs this again; the second time nothing is
        // left to change, and it stops there.
        if line != before {
            notices.set(line);
        }
        if hold {
            return;
        }
        for timer in timers {
            set_timeout(
                move || notices.update(|n| n.time_up(&timer)),
                std::time::Duration::from_millis(timer.ms),
            );
        }
    });
    let shown = move || notices.with(|n| n.shown(max.get(), panel_open.get()));
    view! {
        <div class="tsts" role="status" aria-live="polite">
            <For each=shown key=|q| q.id let:queued>
                {notice_view(lang.get_untracked(), queued, notices, on_action)}
            </For>
        </div>
    }
}

/// One notice: its icon, text, and button (and, for one that may stay for
/// long, a close button).
fn notice_view(
    l: Lang,
    queued: Queued,
    notices: RwSignal<Notices>,
    on_action: Callback<NoticeAction>,
) -> impl IntoView {
    let id = queued.id;
    let dismiss = move || notices.update(|n| n.dismiss(id));
    let (text, small) = queued.notice.text(l);
    let action = queued.notice.action().map(|(key, action)| {
        let on_press = Callback::new(move |()| {
            dismiss();
            on_action.run(action.clone());
        });
        view! { <Button label=Signal::derive(move || guest_text(l, key)) on_press=on_press /> }
    });
    let close = queued.notice.closes().then(|| {
        view! {
            <IconButton icon=Icon::Close label=Signal::derive(move || t(l, "dialog-close"))
                on_press=Callback::new(move |()| dismiss()) />
        }
    });
    view! {
        <Line mark=Mark::Icon(queued.notice.icon()) live=false>
            <span>{text}{small.map(|s| view! { <small>{s}</small> })}</span>
            {action}
            {close}
        </Line>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Which notices got a timer, and of how long.
    fn times(timers: &[Timer]) -> Vec<(u64, u64)> {
        timers.iter().map(|t| (t.id, t.ms)).collect()
    }

    fn chapter(k: u8) -> Notice {
        Notice::ChapterDone {
            k,
            n: 3,
            title: format!("C{k}"),
        }
    }

    #[test]
    fn notices_stack_newest_at_the_bottom_and_wait_in_line() {
        let mut notices = Notices::default();
        for k in 1..=4 {
            notices.push(chapter(k));
        }
        let ids = |n: &Notices, max| n.shown(max, false).iter().map(|q| q.id).collect::<Vec<_>>();
        assert_eq!(ids(&notices, MAX_WIDE), [1, 2, 3]);
        assert_eq!(ids(&notices, MAX_PHONE), [1, 2]);
        // Only the shown ones get a timer, once.
        assert_eq!(
            times(&notices.start_timers(MAX_PHONE, false)),
            [(1, PLAIN_MS), (2, PLAIN_MS)]
        );
        assert!(notices.start_timers(MAX_PHONE, false).is_empty());
        // One goes: the next in line shows, and its timer starts.
        notices.dismiss(1);
        assert_eq!(ids(&notices, MAX_PHONE), [2, 3]);
        assert_eq!(
            times(&notices.start_timers(MAX_PHONE, false)),
            [(3, PLAIN_MS)]
        );
        // The guest notice has no timer and is never there twice.
        notices.push(Notice::Guest);
        notices.push(Notice::Guest);
        assert_eq!(notices.shown(10, false).len(), 4);
        notices.dismiss(2);
        notices.dismiss(3);
        assert_eq!(
            times(&notices.start_timers(MAX_PHONE, false)),
            [(4, PLAIN_MS)]
        );
    }

    #[test]
    fn how_many_notices_fit() {
        // Computers, and a phone held upright, down to the last pixel.
        for (w, h) in [(1000.0, 800.0), (700.0, 480.0), (1920.0, 480.0)] {
            assert_eq!(max_notices(w, h), MAX_WIDE, "{w}x{h}");
        }
        for (w, h) in [(360.0, 800.0), (390.0, 844.0), (699.0, 480.0)] {
            assert_eq!(max_notices(w, h), MAX_PHONE, "{w}x{h}");
        }
        // Upright with the keyboard up: short, but too narrow to be a phone
        // on its side.
        assert_eq!(max_notices(360.0, 340.0), MAX_PHONE);
        assert_eq!(max_notices(479.0, 300.0), MAX_PHONE);
        // On its side.
        for (w, h) in [
            (844.0, 390.0),
            (740.0, 360.0),
            (667.0, 375.0),
            (480.0, 320.0),
            (700.0, 479.0),
            (932.0, 430.0),
        ] {
            assert_eq!(max_notices(w, h), MAX_SIDEWAYS, "{w}x{h}");
        }
    }

    #[test]
    fn a_rotation_loses_no_notice() {
        let mut notices = Notices::default();
        for k in 1..=3 {
            notices.push(chapter(k));
        }
        let first = notices.start_timers(MAX_WIDE, false);
        assert_eq!(first.len(), 3);
        // The phone turns: one place. The other two wait again, so their
        // running timers must not take them off unseen.
        assert!(notices.start_timers(MAX_SIDEWAYS, false).is_empty());
        for timer in &first {
            notices.time_up(timer);
        }
        let shown = notices.shown(MAX_SIDEWAYS, false);
        assert_eq!(shown.iter().map(|q| q.id).collect::<Vec<_>>(), [2]);
        // Its turn, with its whole time; the old timer is still void.
        let again = notices.start_timers(MAX_SIDEWAYS, false);
        assert_eq!(times(&again), [(2, PLAIN_MS)]);
        notices.time_up(&first[1]);
        assert_eq!(notices.shown(MAX_SIDEWAYS, false).len(), 1);
        notices.time_up(&again[0]);
        assert_eq!(notices.shown(MAX_SIDEWAYS, false)[0].id, 3);
    }

    #[test]
    fn the_guest_notice_never_holds_the_only_place() {
        let mut notices = Notices::default();
        notices.push(Notice::Guest);
        let ids = |n: &Notices| {
            n.shown(MAX_SIDEWAYS, false)
                .iter()
                .map(|q| q.id)
                .collect::<Vec<_>>()
        };
        assert_eq!(ids(&notices), [1]);
        // It stays until closed, so it lets the ones with a time go first.
        notices.push(chapter(1));
        assert_eq!(ids(&notices), [2]);
        let timers = notices.start_timers(MAX_SIDEWAYS, false);
        assert_eq!(times(&timers), [(2, PLAIN_MS)]);
        notices.time_up(&timers[0]);
        assert_eq!(ids(&notices), [1]);
    }

    #[test]
    fn guest_notice_waits_while_a_panel_is_open() {
        assert!(guest_toast_visible(true, false));
        assert!(!guest_toast_visible(true, true));
        assert!(guest_toast_visible(false, true));
        assert!(guest_toast_visible(false, false));

        // The guest notice first, then a chapter: with a panel open the
        // chapter shows alone (it does not wait behind the hidden guest
        // notice), and the guest notice is back once the panel closes.
        let mut notices = Notices::default();
        notices.push(Notice::Guest);
        notices.push(chapter(1));
        let ids = |n: &Notices, open| {
            n.shown(MAX_PHONE, open)
                .iter()
                .map(|q| q.id)
                .collect::<Vec<_>>()
        };
        assert_eq!(ids(&notices, true), [2]);
        assert_eq!(
            times(&notices.start_timers(MAX_PHONE, true)),
            [(2, PLAIN_MS)]
        );
        assert_eq!(ids(&notices, false), [1, 2]);
        assert!(notices.start_timers(MAX_PHONE, false).is_empty());
    }

    #[test]
    fn notice_texts_in_both_languages() {
        let master = Notice::MasterDone {
            master: "Round trips".to_string(),
            techniques: ["A", "B", "C", "D"].map(String::from).to_vec(),
        };
        assert_eq!(
            master.text(Lang::En),
            (
                "Master done: Round trips".to_string(),
                Some("In your backpack: A, B, C +1 more".to_string())
            )
        );
        assert_eq!(chapter(2).text(Lang::Pt).0, "Capítulo 2 de 3 concluído: C2");
        assert_eq!(master.stay_ms(), Some(ACTION_MS));
        assert_eq!(Notice::Guest.stay_ms(), None);
        assert_eq!(
            Notice::Guest.action().map(|(key, _)| key),
            Some("chat-guest-sign-in")
        );
        let policy = Notice::PolicyChanged;
        assert_eq!(policy.text(Lang::En).0, "The privacy policy changed.");
        assert_eq!(
            policy.action(),
            Some(("policy-read", NoticeAction::ReadPolicy))
        );
        assert_eq!(policy.stay_ms(), Some(POLICY_MS));
        assert!(policy.closes() && Notice::Guest.closes() && !Notice::Moved.closes());
        assert_eq!(
            Notice::Moved.text(Lang::Pt).0,
            "O progresso deste navegador passou para a sua conta."
        );
    }
}
