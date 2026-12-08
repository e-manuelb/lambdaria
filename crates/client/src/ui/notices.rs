//! The progress notices (M3 Task 18), as the approved reference
//! `m3-backpack-review` draws them (`backpack.html?toast=...`): the M2
//! notice's place, panel and font, one icon each, and a button on some.
//!
//! - A chapter done, a boss beaten and "progress moved" stay 2.5 s (the M2
//!   time); a master done, an extra chapter and an island opened have a
//!   button and stay 6 s; the guest notice stays until it is closed or
//!   "Sign in" is pressed.
//! - Several at once stack upwards, the newest at the bottom (where the M2
//!   notice sits): at most 3 on a wide screen and 2 on a phone. The rest
//!   wait in line and show when one goes.
//!
//! Every notice comes from a server frame (the server is the judge); the
//! queue is plain Rust, tested on the host.

use lambdaria_shared::content::MasterId;
use leptos::prelude::*;

use crate::i18n::{Arg, Lang, t, t_args};
use crate::ui::player_card::{CLOSE_ICON, Icon};

/// A tick in a circle: a chapter done.
const CHECK_CIRCLE_ICON: &str =
    r#"<circle cx="12" cy="12" r="8.5"/><path d="M8 12.3l2.7 2.7L16.2 9.5"/>"#;
/// A bag: a master done (its techniques went into the backpack).
pub const BAG_ICON: &str = r#"<path d="M8.5 7V5.5a3.5 3.5 0 0 1 7 0V7"/><rect x="4.5" y="7" width="15" height="13.5" rx="3"/><path d="M8.5 13.5h7v4h-7z"/>"#;
/// A star: the extra chapter.
const STAR_ICON: &str =
    r#"<path d="M12 3.8l2.5 5.2 5.7.8-4.1 4 1 5.7-5.1-2.7-5.1 2.7 1-5.7-4.1-4 5.7-.8z"/>"#;
/// A flag on a hill: an island opened.
const FLAG_ICON: &str = r#"<path d="M3 19.5c3-2 6-2 9 0s6 2 9 0"/><path d="M12 17V4.5l6 3-6 3"/>"#;
/// A trophy: a boss beaten.
const TROPHY_ICON: &str = r#"<path d="M8 4.5h8v5a4 4 0 0 1-8 0z"/><path d="M8 6.5H5v1.5a3 3 0 0 0 3 3M16 6.5h3v1.5a3 3 0 0 1-3 3"/><path d="M12 13.5v3M8.5 20h7l-1-3.5h-5z"/>"#;
/// An "i" in a circle: the guest notice.
const INFO_ICON: &str = concat!(
    r#"<circle cx="12" cy="12" r="8.5"/><path d="M12 11v5.5"/>"#,
    r#"<circle cx="12" cy="7.8" r=".9" fill="currentColor" stroke="none"/>"#
);
/// A cloud with an arrow up: progress moved to the account.
const MOVED_ICON: &str = r#"<path d="M7 18.5h-.5a4 4 0 0 1-.3-8 6 6 0 0 1 11.6 1.5h.2a3.2 3.2 0 0 1 0 6.5H17"/><path d="M12 19.5v-7M9 15l3-3 3 3"/>"#;

/// How long a plain notice stays (the M2 notice's time).
pub const PLAIN_MS: u64 = 2_500;
/// How long a notice with a button stays.
pub const ACTION_MS: u64 = 6_000;
/// The most notices shown at once on a wide screen, and on a phone.
pub const MAX_WIDE: usize = 3;
pub const MAX_PHONE: usize = 2;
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
}

/// What a notice's button does.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NoticeAction {
    OpenBackpack,
    /// Starts the extra chapter `.1` of master `.0`.
    TakeExtra(MasterId, u8),
    OpenLessons,
    SignIn,
}

impl Notice {
    /// How long it stays, or `None` for "until closed".
    pub fn stay_ms(&self) -> Option<u64> {
        match self {
            Notice::Guest => None,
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

    /// Its icon and the icon's colour class.
    fn icon(&self) -> (&'static str, &'static str) {
        match self {
            Notice::ChapterDone { .. } => (CHECK_CIRCLE_ICON, "ok"),
            Notice::MasterDone { .. } => (BAG_ICON, "gold"),
            Notice::Extra { .. } => (STAR_ICON, "extra"),
            Notice::IslandOpen { .. } => (FLAG_ICON, "gold"),
            Notice::BossBeaten { .. } => (TROPHY_ICON, "bs"),
            Notice::Guest => (INFO_ICON, "info"),
            Notice::Moved => (MOVED_ICON, "ok"),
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
            Notice::Guest => (t(l, "toast-guest"), None),
            Notice::Moved => (t(l, "toast-progress-moved"), None),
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
            Notice::ChapterDone { .. } | Notice::BossBeaten { .. } | Notice::Moved => None,
        }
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
    /// Its timer runs (it was shown).
    timed: bool,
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
        });
    }

    /// The notices on screen when at most `max` fit: the oldest ones that
    /// may show now (see [`Notice::visible`]), so the newest shown is at
    /// the bottom and the later ones wait.
    pub fn shown(&self, max: usize, panel_open: bool) -> Vec<Queued> {
        self.line
            .iter()
            .filter(|q| q.notice.visible(panel_open))
            .take(max)
            .cloned()
            .collect()
    }

    /// The shown notices whose timer must start now, with their time;
    /// each one is given once.
    pub fn start_timers(&mut self, max: usize, panel_open: bool) -> Vec<(u64, u64)> {
        // Book ch. 13 (iterators): `filter_map` keeps the notices with a
        // time that were not timed yet, and marks them on the way.
        self.line
            .iter_mut()
            .filter(|q| q.notice.visible(panel_open))
            .take(max)
            .filter(|q| !q.timed)
            .filter_map(|q| {
                q.timed = true;
                q.notice.stay_ms().map(|ms| (q.id, ms))
            })
            .collect()
    }

    /// Takes notice `id` off (its time is up, or it was closed).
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
    /// How many fit: [`MAX_WIDE`] or [`MAX_PHONE`].
    max: Signal<usize>,
    /// A panel is open over the game: the guest notice waits.
    panel_open: Signal<bool>,
    on_action: Callback<NoticeAction>,
    hold: bool,
) -> impl IntoView {
    // Book ch. 13 (closures): each timer's closure captures its notice's
    // `id` by value, so it takes off that one only.
    Effect::new(move |_| {
        let max = max.get();
        let panel_open = panel_open.get();
        if notices.with(|n| n.shown(max, panel_open).iter().all(|q| q.timed)) {
            return;
        }
        let mut timers = Vec::new();
        notices.update(|n| timers = n.start_timers(max, panel_open));
        if hold {
            return;
        }
        for (id, ms) in timers {
            set_timeout(
                move || notices.update(|n| n.dismiss(id)),
                std::time::Duration::from_millis(ms),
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

/// One notice: its icon, text, and button (and, for the guest's, a close
/// button).
fn notice_view(
    l: Lang,
    queued: Queued,
    notices: RwSignal<Notices>,
    on_action: Callback<NoticeAction>,
) -> impl IntoView {
    let id = queued.id;
    let (icon, class) = queued.notice.icon();
    let (text, small) = queued.notice.text(l);
    let action = queued.notice.action().map(|(key, action)| {
        let close = (queued.notice == Notice::Guest).then(|| {
            view! {
                <button class="icon-btn" type="button" aria-label=t(l, "dialog-close")
                    on:click=move |_| notices.update(|n| n.dismiss(id))>
                    <Icon paths=CLOSE_ICON />
                </button>
            }
        });
        view! {
            <span class="ta">
                <button class="btn primary small" type="button"
                    on:click=move |_| {
                        notices.update(|n| n.dismiss(id));
                        on_action.run(action.clone());
                    }>
                    {t(l, key)}
                </button>
                {close}
            </span>
        }
    });
    view! {
        <div class="tst">
            <span class=format!("ti {class}")><Icon paths=icon /></span>
            <span class="tx">{text}{small.map(|s| view! { <small>{s}</small> })}</span>
            {action}
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
            notices.start_timers(MAX_PHONE, false),
            [(1, PLAIN_MS), (2, PLAIN_MS)]
        );
        assert!(notices.start_timers(MAX_PHONE, false).is_empty());
        // One goes: the next in line shows, and its timer starts.
        notices.dismiss(1);
        assert_eq!(ids(&notices, MAX_PHONE), [2, 3]);
        assert_eq!(notices.start_timers(MAX_PHONE, false), [(3, PLAIN_MS)]);
        // The guest notice has no timer and is never there twice.
        notices.push(Notice::Guest);
        notices.push(Notice::Guest);
        assert_eq!(notices.shown(10, false).len(), 4);
        notices.dismiss(2);
        notices.dismiss(3);
        assert_eq!(notices.start_timers(MAX_PHONE, false), [(4, PLAIN_MS)]);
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
        assert_eq!(notices.start_timers(MAX_PHONE, true), [(2, PLAIN_MS)]);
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
        assert_eq!(
            Notice::Moved.text(Lang::Pt).0,
            "O progresso deste navegador passou para a sua conta."
        );
    }
}
