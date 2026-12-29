//! What the page itself shows of the groups (M8 Task 8), as in the approved
//! reference m8-group-battle: the button of the list, the notices, the texts
//! of the signs, and how a request leaves. The state is [`Groups`], which
//! only the server's messages change. The signs over the leaders are drawn
//! on the canvas (`render/group_signs.rs`), with the texts of [`sign_text`].
//!
//! The windows are in [`windows`], which another program draws
//! (`group.rs` at the top of the crate); the page has none of it inside, and
//! talks to it in `ui/group_window.rs`.

use std::rc::Rc;

use lambdaria_shared::content::Track;
use lambdaria_shared::lesson::Outline;
use lambdaria_shared::progress::Missing;
use lambdaria_shared::protocol::ClientMsg;
use lambdaria_shared::study::GroupRefusal;
use lambdaria_shared::world::Barred;
use leptos::prelude::*;

use crate::arena::refused_text;
use crate::i18n::{Arg, Lang, t, t_args, t_with};
use crate::sanction::guest_key;
use crate::study::group::{BossLabel, Groups, Notice, Sign, SignState, View};
use crate::ui::battle::BattleInfo;
use crate::ui::catalog::{Load, find_master};
use crate::ui::icon::Icon;
use crate::ui::parts::{Button, TipSide};
#[cfg(debug_assertions)]
use crate::ui::parts::{Chip, Panel, Tone};
use crate::ui::toast::Toast;

pub mod windows;

/// Whether the boss's rules offer "Fight with others". The release build
/// has no fight for a group to go to yet, so nobody can open one there: the
/// rest is built and tested, and waits. **M8 Task 9 removes this line** and
/// its one use, in `app.rs`.
pub const GROUP_ENTRY: bool = cfg!(debug_assertions);

/// Does one thing with the groups and sends the message it gives, if any.
/// A message that did not leave has no answer to wait for.
// Book ch. 13 (closures): `ask` is what the button wants done, passed as a
// value, so the sending is written once. Behind `&dyn` (ch. 18) it is
// compiled once too, and not again for each button.
pub fn request(
    groups: RwSignal<Groups>,
    send: Callback<ClientMsg, bool>,
    ask: &dyn Fn(&mut Groups) -> Option<ClientMsg>,
) {
    let mut msg = None;
    groups.update(|g| msg = ask(g));
    if msg.is_some_and(|msg| !send.run(msg)) {
        groups.update(Groups::unsent);
    }
}

// ---------------------------------------------------------------------------
// The texts.

/// Why the server said no, for the player to read. A `banned` player who
/// visits as a guest reads that instead of being asked to sign in.
pub fn refusal_text(
    l: Lang,
    banned: bool,
    reason: &GroupRefusal,
    outline: Option<&Outline>,
    mine: Option<Track>,
) -> String {
    // Book ch. 6 (match): no `_` arm, so a reason the server gains does not
    // compile here until it has a text.
    let key = match reason {
        GroupRefusal::Locked { missing } => return locked_text(l, missing, outline, mine),
        GroupRefusal::SignInToPlay => "group-refused-sign-in",
        GroupRefusal::AssessmentUnavailable => "assessment-unavailable",
        GroupRefusal::NotInArena => "group-refused-not-in-arena",
        // A newer server's reason has no text of its own: this one is true
        // of every refusal about a group.
        GroupRefusal::NotAvailable | GroupRefusal::Unknown => "group-refused-not-available",
        GroupRefusal::Removed => "group-removed-by-leader",
        GroupRefusal::TooManyGroups => "group-refused-too-many",
        GroupRefusal::NeedTwo => "group-refused-need-two",
        GroupRefusal::NotLeader => "group-refused-not-leader",
        GroupRefusal::NotYourTurn => "group-refused-not-your-turn",
        GroupRefusal::CannotHelp => "group-refused-cannot-help",
        GroupRefusal::NoCoffee => "battle-coffee-none",
        GroupRefusal::InvalidPick => "group-refused-invalid-pick",
        GroupRefusal::NoGroup => "group-refused-no-group",
        GroupRefusal::SlowDown => "study-slow-down",
        GroupRefusal::ServerError => "study-server-error",
        GroupRefusal::Away => "group-out-for-missed-turns",
    };
    t(l, guest_key(banned, key))
}

/// The notice over the game for what no window says. Written in both
/// languages at once: the page's may change while it shows.
pub fn notice_toast(
    notice: &Notice,
    banned: bool,
    outline: Option<&Outline>,
    mine: Option<Track>,
) -> Toast {
    let said = |l: Lang| match notice {
        Notice::Refused(reason) => refusal_text(l, banned, reason, outline, mine),
        Notice::Lost => t(l, "group-lost-lobby"),
    };
    Toast::Group {
        pt: said(Lang::Pt),
        en: said(Lang::En),
    }
}

/// A locked boss: how many masters are left, and which.
fn locked_text(
    l: Lang,
    missing: &Missing,
    outline: Option<&Outline>,
    mine: Option<Track>,
) -> String {
    if let (Missing::Masters(ids), Some(outline)) = (missing, outline) {
        let names: Vec<&str> = ids
            .iter()
            .filter_map(|id| find_master(outline, id))
            .map(|master| master.title_for(mine))
            .collect();
        // Without every name, the count alone is still right.
        if !names.is_empty() && names.len() == ids.len() {
            let count = i64::try_from(ids.len()).unwrap_or(i64::MAX);
            let start = t_with(l, "battle-locked-missing", &[("count", count)]);
            return format!("{start} {}.", names.join(", "));
        }
    }
    refused_text(l, outline, &Barred::Locked(missing.clone()))
}

/// The two lines of a sign: whose group it is, and how it stands.
pub fn sign_text(l: Lang, sign: &Sign) -> (String, String) {
    let args = [
        ("name", Arg::Text(&sign.name)),
        ("n", Arg::Num(sign.players.into())),
    ];
    let key = match sign.state {
        _ if sign.own => "group-sign-own",
        SignState::Open => "group-sign",
        SignState::Full => "group-sign-full",
        SignState::Fighting => "group-sign-fighting",
    };
    let text = t_args(l, key, &args);
    // The last one: a name may have the same mark in it.
    // Book ch. 6 (`match` on an `Option`): with no mark it is all one line.
    match text.rsplit_once(" · ") {
        Some((whose, how)) => (whose.to_string(), how.to_string()),
        None => (text, String::new()),
    }
}

/// What the open window about groups shows, or `None` with none open, with
/// the names that the outline has.
pub fn view_of(groups: &Groups, outline: Option<&Outline>) -> Option<View> {
    groups.view(|id| {
        let info = BattleInfo::find(outline?, id)?;
        Some(BossLabel {
            id: id.clone(),
            name: info.name,
            island_n: info.island_n,
            island_name: info.island_name,
        })
    })
}

pub type OutlineSignal = RwSignal<Load<Rc<Outline>>, LocalStorage>;

/// Reads the outline, if it is there.
pub fn with_outline<T>(outline: OutlineSignal, read: impl FnOnce(Option<&Outline>) -> T) -> T {
    outline.with(|o| match o {
        Load::Ready(o) => read(Some(o)),
        _ => read(None),
    })
}

/// "Groups here · 3", beside the lessons and the backpack while there is a
/// sign: the way to the list without touching the canvas.
#[component]
pub fn GroupsButton(
    lang: RwSignal<Lang>,
    groups: RwSignal<Groups>,
    /// Whether the list is open.
    #[prop(into)]
    open: Signal<bool>,
) -> impl IntoView {
    // The memo keeps the button in its place, with the focus on it, while only
    // the count changes.
    let some = Memo::new(move |_| groups.with(Groups::sign_count) > 0);
    let label = Signal::derive(move || {
        let count = i64::try_from(groups.with(Groups::sign_count)).unwrap_or(i64::MAX);
        t_with(lang.get(), "group-signs-button", &[("count", count)])
    });
    view! {
        {move || some.get().then(|| view! {
            <Button label=label icon=Icon::Flag stacked=true tip=TipSide::Below popup=open
                on_press=Callback::new(move |()| groups.update(Groups::show_list)) />
        })}
    }
}

/// `?group=refusals` (debug builds only): the text of every refusal, for
/// the Designer's review.
#[cfg(debug_assertions)]
#[component]
pub fn RefusalSheet(
    lang: RwSignal<Lang>,
    outline: OutlineSignal,
    reasons: Vec<GroupRefusal>,
) -> impl IntoView {
    let cards: Vec<_> = reasons
        .into_iter()
        .map(|reason| {
            // Debug writes a variant's name, then its fields.
            let name = format!("{reason:?}");
            let name = name
                .split([' ', '{'])
                .next()
                .unwrap_or_default()
                .to_string();
            let said = move || {
                with_outline(outline, |o| {
                    refusal_text(lang.get(), false, &reason, o, None)
                })
            };
            view! {
                <li class="grp-row">
                    <span class="grp-grow"><Chip tone=Tone::Off>{name}</Chip><br />{said}</span>
                </li>
            }
        })
        .collect();
    view! {
        <div class="grp-veil"></div>
        <div class="grp-layer">
            <div class="grp grp-wide">
                <Panel>
                    <h2 class="ui-title">"GroupRefused"</h2>
                    <div class="grp-body ui-scroll"><ul class="grp-sheet">{cards}</ul></div>
                </Panel>
            </div>
        </div>
    }
}

#[cfg(test)]
pub(crate) mod tests;
