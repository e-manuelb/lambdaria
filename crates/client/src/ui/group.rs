//! The windows of a group (M8 Task 8), as in the approved reference
//! m8-group-battle: the card of a sign, the groups of the arena as a list,
//! the group before its fight, and the question before a member is taken
//! out. What each one shows comes from [`Groups`], which only the server's
//! messages change; here is the drawing and what each button asks for.
//!
//! The signs over the leaders are drawn on the canvas
//! (`render/group_signs.rs`), with the texts of [`sign_text`].

use std::rc::Rc;

use lambdaria_shared::content::{BossId, Track};
use lambdaria_shared::lesson::Outline;
use lambdaria_shared::progress::Missing;
use lambdaria_shared::protocol::{ClientMsg, GroupId, PlayerId};
use lambdaria_shared::study::GroupRefusal;
use lambdaria_shared::world::Barred;
use leptos::html;
use leptos::prelude::Track as _;
use leptos::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::HtmlElement;

use crate::arena::refused_text;
use crate::i18n::{Arg, Lang, t, t_args, t_text, t_with};
use crate::sanction::guest_key;
use crate::study::group::{Groups, Led, Lobby, Notice, Screen, Sign, SignState};
use crate::ui::battle::BattleInfo;
use crate::ui::catalog::{Drawer, Load, Portrait, find_master};
use crate::ui::focus::{focus_is_lost, hold_focus, keep_focus, window_keys};
use crate::ui::icon::{Glyph, Icon};
use crate::ui::parts::{Button, ButtonKind, Chip, Panel, TipSide, TitleBar, Tone};
use crate::ui::toast::Toast;

/// Whether the boss's rules offer "Fight with others". The release build
/// has no fight for a group to go to yet, so nobody can open one there: the
/// rest is built and tested, and waits. **M8 Task 9 removes this line** and
/// its one use, in `app.rs`.
pub const GROUP_ENTRY: bool = cfg!(debug_assertions);

/// The places of a group, as the texts count them.
const PLACES: usize = lambdaria_shared::group::MAX_PLAYERS;

/// The title of the window, which names it for a screen reader.
const TITLE_ID: &str = "group-title";
const ASK_ID: &str = "group-ask";

/// What the windows ask of the game around them.
#[derive(Clone, Copy)]
pub struct GroupActions {
    /// Sends a message, and says whether it left.
    pub send: Callback<ClientMsg, bool>,
    /// The X, the veil and "Back".
    pub close: Callback<()>,
    /// "Chat": the group stays, and the room's chat opens.
    pub chat: Callback<()>,
    /// Draws the members' faces.
    pub draw: Drawer,
}

/// Does one thing with the groups and sends the message it gives, if any.
/// A message that did not leave has no answer to wait for.
// Book ch. 13 (closures): `ask` is what the button wants done, passed as a
// value, so the sending is written once.
pub fn request(
    groups: RwSignal<Groups>,
    send: Callback<ClientMsg, bool>,
    ask: impl FnOnce(&mut Groups) -> Option<ClientMsg>,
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

/// How a group stands: "2 of 4", "Full" or "Fighting".
fn state_text(l: Lang, sign: &Sign) -> String {
    match sign.state {
        SignState::Open => t_with(l, "group-state-open", &[("n", sign.players.into())]),
        SignState::Full => t(l, "group-state-full"),
        SignState::Fighting => t(l, "group-state-fighting"),
    }
}

/// The icon and the note of a group nobody can get into now.
fn closed_note(state: SignState) -> Option<(Icon, &'static str)> {
    match state {
        SignState::Open => None,
        SignState::Full => Some((Icon::Lock, "group-full-note")),
        SignState::Fighting => Some((Icon::Sword, "group-fighting-note")),
    }
}

/// What the group waits for, under its members.
fn waits_text(l: Lang, lobby: &Lobby) -> String {
    if lobby.fighting {
        t(l, "group-fighting-note")
    } else if !lobby.leads() {
        t_text(l, "group-waiting-leader", &[("name", lobby.leader_name())])
    } else if lobby.can_start() {
        t(l, "group-you-start")
    } else {
        t(l, "group-waiting-second")
    }
}

/// Who left and who leads now.
fn led_text(l: Lang, led: &Led) -> String {
    let args = [("name", led.gone.as_str()), ("leader", led.leader.as_str())];
    let key = if led.you {
        "group-new-leader-you"
    } else {
        "group-new-leader"
    };
    t_text(l, key, &args)
}

/// The boss's name, or its id while the names are not loaded.
fn boss_name(outline: Option<&Outline>, id: &BossId) -> String {
    outline
        .and_then(|o| BattleInfo::find(o, id))
        .map_or_else(|| id.to_string(), |info| info.name)
}

type OutlineSignal = RwSignal<Load<Rc<Outline>>, LocalStorage>;

/// Reads the outline, if it is there.
fn with_outline<T>(outline: OutlineSignal, read: impl FnOnce(Option<&Outline>) -> T) -> T {
    outline.with(|o| match o {
        Load::Ready(o) => read(Some(o)),
        _ => read(None),
    })
}

// ---------------------------------------------------------------------------
// The windows.

/// Which window stands: the question before a member is taken out lies over
/// the lobby and does not replace it.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Shown {
    Card(GroupId),
    List,
    Lobby,
    Lost(BossId),
}

fn shown(groups: &Groups) -> Option<Shown> {
    Some(match groups.screen()? {
        Screen::Card(group) => Shown::Card(*group),
        Screen::List => Shown::List,
        Screen::Lobby | Screen::Removing(_) => Shown::Lobby,
        Screen::Lost(boss) => Shown::Lost(boss.clone()),
    })
}

/// The open window about groups, and the question over it.
#[component]
pub fn GroupWindow(
    lang: RwSignal<Lang>,
    groups: RwSignal<Groups>,
    outline: OutlineSignal,
    actions: GroupActions,
) -> impl IntoView {
    // A memo: a change inside the lobby must not build the window again.
    let now = Memo::new(move |_| groups.with(shown));
    let asked = Memo::new(move |_| {
        groups.with(|g| match g.screen() {
            Some(Screen::Removing(id)) => Some(*id),
            _ => None,
        })
    });
    view! {
        {move || now.get().map(|now| {
            let size = match now {
                Shown::Lobby => "grp grp-wide",
                Shown::List => "grp grp-list",
                Shown::Card(_) => "grp grp-card",
                Shown::Lost(_) => "grp grp-lost",
            };
            view! {
                <Shell title=TITLE_ID size=size groups=groups on_veil=actions.close>
                    {window_view(now, lang, groups, outline, actions)}
                </Shell>
            }
        })}
        {move || asked.get().map(|id| {
            view! {
                <div class="grp-over">
                    <Shell title=ASK_ID size="grp grp-ask" groups=groups on_veil=actions.close
                        urgent=true>
                        <AskPanel lang=lang groups=groups id=id actions=actions />
                    </Shell>
                </div>
            }
        })}
    }
}

/// What the window shows. Apart from the shell, which needs a browser, so
/// the tests can draw it.
fn window_view(
    now: Shown,
    lang: RwSignal<Lang>,
    groups: RwSignal<Groups>,
    outline: OutlineSignal,
    actions: GroupActions,
) -> AnyView {
    match now {
        Shown::Card(id) => view! { <CardPanel lang groups outline actions id /> }.into_any(),
        Shown::List => view! { <ListPanel lang groups outline actions /> }.into_any(),
        Shown::Lobby => view! { <LobbyPanel lang groups outline actions /> }.into_any(),
        Shown::Lost(boss) => view! { <LostPanel lang outline actions boss /> }.into_any(),
    }
}

/// The veil and the box of a window: in the middle on a computer, at the
/// bottom of a phone. It takes the focus as it opens, keeps the keyboard,
/// and gives the focus back when a question over another window goes away.
/// Escape closes it from the page (`app.rs`).
#[component]
fn Shell(
    /// The id of the title, which names the window.
    title: &'static str,
    size: &'static str,
    groups: RwSignal<Groups>,
    on_veil: Callback<()>,
    /// A question that waits for a yes or a no.
    #[prop(optional)]
    urgent: bool,
    children: Children,
) -> impl IntoView {
    let dialog = NodeRef::<html::Div>::new();
    if urgent {
        give_back_focus();
    }
    keep_focus(dialog, move || groups.track());
    hold_focus(dialog);
    let role = if urgent { "alertdialog" } else { "dialog" };
    view! {
        <div class="grp-veil" on:click=move |_| on_veil.run(())></div>
        <div class="grp-layer">
            <div class=size role=role aria-modal="true" aria-labelledby=title
                tabindex="-1" node_ref=dialog on:keydown=move |e| window_keys(dialog, &e)>
                {children()}
            </div>
        </div>
    }
}

/// When the question goes away, the focus goes back to the button that
/// opened it. If that one is gone too, the window under it takes the focus.
fn give_back_focus() {
    let opener = document()
        .active_element()
        .and_then(|el| el.dyn_into::<HtmlElement>().ok())
        .filter(|el| el.tag_name() != "BODY");
    let opener = StoredValue::new_local(opener);
    on_cleanup(move || {
        let opener = opener.try_with_value(Option::clone).flatten();
        // The next frame has the page without the question.
        request_animation_frame(move || {
            if !focus_is_lost() {
                return;
            }
            let window = || {
                let found = document().query_selector(".grp").ok().flatten()?;
                found.dyn_into::<HtmlElement>().ok()
            };
            if let Some(to) = opener.filter(|el| el.is_connected()).or_else(window) {
                let _ = to.focus();
            }
        });
    });
}

/// A player's face.
fn face(look: lambdaria_shared::protocol::Look, draw: Drawer) -> impl IntoView {
    view! { <span class="grp-face"><Portrait look=look zoom=1 draw=draw /></span> }
}

/// The card of a sign. It never joins by itself: the player reads who leads
/// and against which boss, and then says so.
#[component]
fn CardPanel(
    lang: RwSignal<Lang>,
    groups: RwSignal<Groups>,
    outline: OutlineSignal,
    actions: GroupActions,
    id: GroupId,
) -> impl IntoView {
    let sign = Memo::new(move |_| groups.with(|g| g.sign(id)));
    // The card goes away with its sign, so a missing one is only seen on
    // the way out: an empty text then.
    let of_sign = move |read: fn(Lang, &Sign) -> String| {
        sign.with(|s| s.as_ref().map(|s| read(lang.get(), s)))
            .unwrap_or_default()
    };
    let title = Signal::derive(move || of_sign(|l, s| sign_text(l, s).0));
    let leads = move || of_sign(|l, s| t_text(l, "group-leads", &[("name", &s.name)]));
    let against = move || {
        let boss = sign.with(|s| {
            let id = &s.as_ref()?.boss;
            Some(with_outline(outline, |o| boss_name(o, id)))
        });
        t_text(
            lang.get(),
            "group-against",
            &[("boss", &boss.unwrap_or_default())],
        )
    };
    let state = Memo::new(move |_| sign.with(|s| s.as_ref().map(|s| s.state)));
    let look = Memo::new(move |_| sign.with(|s| s.as_ref().map(|s| s.look)));
    view! {
        <Panel>
            <TitleBar title=title icon=Icon::Flag id=TITLE_ID
                close_label=text(lang, "dialog-close") on_close=actions.close />
            <div class="grp-body ui-scroll">
                <p class="grp-muted">{against}</p>
                <div class="grp-line">
                    {move || look.get().map(|look| face(look, actions.draw))}
                    <span class="grp-leads">{leads}</span>
                    <Chip>{move || of_sign(state_text)}</Chip>
                </div>
                <div role="status">
                    {move || state.get().and_then(closed_note).map(|(icon, key)| view! {
                        <p class="grp-note"><Glyph icon=icon /><span>{text(lang, key)}</span></p>
                    })}
                </div>
            </div>
            <div class="grp-foot grp-end">
                <Button label=text(lang, "battle-back") on_press=actions.close />
                {move || (state.get() == Some(SignState::Open)).then(|| view! {
                    <Button label=text(lang, "group-join") icon=Icon::Person kind=ButtonKind::Main
                        busy=Signal::derive(move || groups.with(|g| g.joining(id)))
                        on_press=Callback::new(move |()| {
                            request(groups, actions.send, |g| g.join(id));
                        }) />
                })}
            </div>
        </Panel>
    }
}

/// A text of the interface, in the player's language of the moment.
fn text(lang: RwSignal<Lang>, key: &'static str) -> Signal<String> {
    Signal::derive(move || t(lang.get(), key))
}

/// The groups of the arena: what the signs say, for the keyboard, a screen
/// reader, and a place full of people.
#[component]
fn ListPanel(
    lang: RwSignal<Lang>,
    groups: RwSignal<Groups>,
    outline: OutlineSignal,
    actions: GroupActions,
) -> impl IntoView {
    let ids =
        Memo::new(move |_| groups.with(|g| g.signs().iter().map(|s| s.group).collect::<Vec<_>>()));
    view! {
        <Panel>
            <TitleBar title=text(lang, "group-signs-title") icon=Icon::Flag id=TITLE_ID
                close_label=text(lang, "dialog-close") on_close=actions.close />
            <div class="grp-body ui-scroll">
                <p class="grp-muted grp-small">{text(lang, "group-signs-hint")}</p>
                // A row stays the same element while its group changes, so
                // the focus stays on its button.
                <ul class="grp-stack">
                    <For each=move || ids.get() key=|id| id.0 let(id)>
                        <ListRow lang groups outline actions id />
                    </For>
                </ul>
            </div>
        </Panel>
    }
}

#[component]
fn ListRow(
    lang: RwSignal<Lang>,
    groups: RwSignal<Groups>,
    outline: OutlineSignal,
    actions: GroupActions,
    id: GroupId,
) -> impl IntoView {
    let sign = Memo::new(move |_| groups.with(|g| g.sign(id)));
    let leads = Memo::new(move |_| {
        let name = sign.with(|s| s.as_ref().map(|s| s.name.clone()));
        t_text(
            lang.get(),
            "group-leads",
            &[("name", &name.unwrap_or_default())],
        )
    });
    let about = move || {
        let l = lang.get();
        sign.with(|s| {
            let s = s.as_ref()?;
            let boss = with_outline(outline, |o| boss_name(o, &s.boss));
            let against = t_text(l, "group-against", &[("boss", &boss)]);
            Some(format!("{against} · {}", state_text(l, s)))
        })
    };
    let look = Memo::new(move |_| sign.with(|s| s.as_ref().map(|s| s.look)));
    // The state, and whether it is the player's own group.
    let state = Memo::new(move |_| sign.with(|s| s.as_ref().map(|s| (s.state, s.own))));
    // Every row has the same words on its button; the name says whose.
    let join_name =
        Signal::derive(move || format!("{}: {}", t(lang.get(), "group-join"), leads.get()));
    view! {
        <li class="grp-row">
            {move || look.get().map(|look| face(look, actions.draw))}
            <span class="grp-grow">
                <b>{leads}</b>
                <span class="grp-muted grp-small">{about}</span>
            </span>
            {move || match state.get() {
                Some((_, true)) => view! {
                    <Button label=Signal::derive(move || {
                            sign.with(|s| s.as_ref().map(|s| sign_text(lang.get(), s).0))
                                .unwrap_or_default()
                        })
                        on_press=Callback::new(move |()| groups.update(|g| g.show_sign(id))) />
                }.into_any(),
                Some((SignState::Open, _)) => view! {
                    <Button label=text(lang, "group-join") kind=ButtonKind::Main name=join_name
                        busy=Signal::derive(move || groups.with(|g| g.joining(id)))
                        off=Signal::derive(move || groups.with(Groups::busy))
                        on_press=Callback::new(move |()| {
                            request(groups, actions.send, |g| g.join(id));
                        }) />
                }.into_any(),
                Some((state, _)) => {
                    closed_note(state).map(|(icon, _)| view! { <Glyph icon=icon /> }).into_any()
                }
                None => ().into_any(),
            }}
        </li>
    }
}

/// The rules of a fight in a group, each with its icon.
const RULES: [(Icon, &str); 6] = [
    (Icon::Heart, "group-rule-health"),
    (Icon::Hourglass, "group-rule-turns"),
    (Icon::Help, "group-rule-helps"),
    (Icon::Coffee, "group-rule-coffee"),
    (Icon::Sword, "group-rule-boss"),
    (Icon::Trophy, "group-rule-victory"),
];

/// The player's group before its fight.
#[component]
fn LobbyPanel(
    lang: RwSignal<Lang>,
    groups: RwSignal<Groups>,
    outline: OutlineSignal,
    actions: GroupActions,
) -> impl IntoView {
    let lobby = Memo::new(move |_| groups.with(|g| g.lobby().cloned()));
    // Reads the lobby; it is missing only while the window goes away.
    let of_lobby = move |read: fn(Lang, &Lobby) -> String| {
        lobby
            .with(|g| g.as_ref().map(|g| read(lang.get(), g)))
            .unwrap_or_default()
    };
    let title = Signal::derive(move || {
        of_lobby(|l, g| {
            let n = i64::try_from(g.members.len()).unwrap_or(i64::MAX);
            t_with(l, "group-title", &[("n", n)])
        })
    });
    let boss = Memo::new(move |_| lobby.with(|g| g.as_ref().map(|g| g.boss.clone())));
    let chips = move || {
        let id = boss.get()?;
        with_outline(outline, |o| {
            let info = o.and_then(|o| BattleInfo::find(o, &id));
            let island = info.as_ref().map(|info| {
                let n = i64::try_from(info.island_n).unwrap_or(i64::MAX);
                let args = [("n", Arg::Num(n)), ("island", Arg::Text(&info.island_name))];
                t_args(lang.get(), "battle-island-chip", &args)
            });
            let name = info.map_or_else(|| id.to_string(), |info| info.name);
            Some(view! {
                <Chip>{name}</Chip>
                {island.map(|island| view! { <Chip>{island}</Chip> })}
            })
        })
    };
    let led = Memo::new(move |_| {
        lobby.with(|g| {
            let led = g.as_ref()?.led.as_ref()?;
            Some(led_text(lang.get(), led))
        })
    });
    // Book ch. 8 (vectors): the id and the name say whether a row is the
    // same one; what else changes in it is read inside the row.
    let members = Memo::new(move |_| {
        lobby.with(|g| {
            g.as_ref().map_or_else(Vec::new, |g| {
                g.members.iter().map(|m| (m.id, m.name.clone())).collect()
            })
        })
    });
    let free = move || {
        (members.with(Vec::len)..PLACES)
            .map(|_| view! { <li class="grp-row grp-free">{text(lang, "group-free")}</li> })
            .collect_view()
    };
    let starts =
        Memo::new(move |_| lobby.with(|g| g.as_ref().is_some_and(|g| g.leads() && !g.fighting)));
    let ready = Memo::new(move |_| lobby.with(|g| g.as_ref().is_some_and(Lobby::can_start)));
    view! {
        <Panel>
            <TitleBar title=title icon=Icon::Person id=TITLE_ID
                close_label=text(lang, "dialog-close") on_close=actions.close />
            <div class="grp-chips">{chips}</div>
            <div class="grp-body ui-scroll">
                // The region is there from the start: a screen reader reads
                // what comes into it.
                <div role="status">
                    {move || led.get().map(|led| view! {
                        <p class="grp-note"><Glyph icon=Icon::Info /><span>{led}</span></p>
                    })}
                </div>
                <div class="grp-cols">
                    <div>
                        <ul class="grp-stack">
                            <For each=move || members.get() key=|m| (m.0.0, m.1.clone())
                                let((id, name))>
                                <MemberRow lang groups lobby actions id name />
                            </For>
                            {free}
                        </ul>
                        <p class="grp-muted grp-small grp-waits" role="status">
                            {move || of_lobby(waits_text)}
                        </p>
                    </div>
                    <div>
                        <h3 class="grp-h3">{text(lang, "group-rules-title")}</h3>
                        <ul class="grp-rules">
                            {RULES.map(|(icon, key)| view! {
                                <li><Glyph icon=icon /><span>{text(lang, key)}</span></li>
                            })}
                        </ul>
                    </div>
                </div>
            </div>
            <div class="grp-foot grp-lobby-foot">
                <Button label=text(lang, "group-leave") icon=Icon::SignOut
                    on_press=Callback::new(move |()| {
                        request(groups, actions.send, Groups::leave);
                    }) />
                <Button label=text(lang, "chat-button") icon=Icon::Chat on_press=actions.chat />
                {move || starts.get().then(|| view! {
                    <span class="grp-start">
                        <Button label=text(lang, "group-start") icon=Icon::Sword
                            kind=ButtonKind::Main
                            off=Signal::derive(move || !ready.get())
                            busy=Signal::derive(move || groups.with(Groups::busy))
                            on_press=Callback::new(move |()| {
                                request(groups, actions.send, Groups::start);
                            }) />
                    </span>
                })}
            </div>
        </Panel>
    }
}

#[component]
fn MemberRow(
    lang: RwSignal<Lang>,
    groups: RwSignal<Groups>,
    lobby: Memo<Option<Lobby>>,
    actions: GroupActions,
    id: PlayerId,
    name: String,
) -> impl IntoView {
    let is = move |test: fn(&Lobby, PlayerId) -> bool| {
        Memo::new(move |_| lobby.with(|g| g.as_ref().is_some_and(|g| test(g, id))))
    };
    let leads = is(|g, id| g.leader == id);
    let you = is(|g, id| g.you == id);
    let can_go = is(Lobby::can_remove);
    let look =
        Memo::new(move |_| lobby.with(|g| g.as_ref().and_then(|g| g.member(id)).map(|m| m.look)));
    let who = name.clone();
    let remove = Signal::derive(move || t_text(lang.get(), "group-remove-aria", &[("name", &who)]));
    view! {
        <li class="grp-row">
            {move || look.get().map(|look| face(look, actions.draw))}
            <span class="grp-grow">
                <b>{name}</b>
                <span class="grp-tags">
                    {move || leads.get().then(|| view! {
                        <Chip><Glyph icon=Icon::Star />{text(lang, "group-tag-leader")}</Chip>
                    })}
                    {move || you.get().then(|| view! {
                        <Chip tone=Tone::Off>{text(lang, "group-tag-you")}</Chip>
                    })}
                </span>
            </span>
            {move || can_go.get().then(|| view! {
                <Button label=text(lang, "group-remove") icon=Icon::X name=remove
                    on_press=Callback::new(move |()| groups.update(|g| g.ask_remove(id))) />
            })}
        </li>
    }
}

/// "Remove Duda from the group?"
#[component]
fn AskPanel(
    lang: RwSignal<Lang>,
    groups: RwSignal<Groups>,
    id: PlayerId,
    actions: GroupActions,
) -> impl IntoView {
    // Read once: the question is about one member, and goes away with them.
    let name = groups.with_untracked(|g| {
        let member = g.lobby()?.member(id)?;
        Some(member.name.clone())
    });
    let name = StoredValue::new(name.unwrap_or_default());
    let about = move |key: &'static str| {
        Signal::derive(move || name.with_value(|name| t_text(lang.get(), key, &[("name", name)])))
    };
    view! {
        <Panel>
            <TitleBar title=about("group-remove-title") id=ASK_ID
                close_label=text(lang, "dialog-close") on_close=actions.close />
            <p class="grp-text">{about("group-remove-note")}</p>
            <div class="grp-foot grp-end">
                <Button label=text(lang, "dialog-cancel") on_press=actions.close />
                <Button label=text(lang, "group-remove") icon=Icon::X kind=ButtonKind::Danger
                    on_press=Callback::new(move |()| {
                        request(groups, actions.send, Groups::remove);
                    }) />
            </div>
        </Panel>
    }
}

/// The connection dropped with the lobby open: the group is gone.
#[component]
fn LostPanel(
    lang: RwSignal<Lang>,
    outline: OutlineSignal,
    actions: GroupActions,
    boss: BossId,
) -> impl IntoView {
    let title = Signal::derive(move || {
        let name = with_outline(outline, |o| boss_name(o, &boss));
        t_text(lang.get(), "catalog-boss", &[("name", &name)])
    });
    view! {
        <Panel>
            <TitleBar title=title icon=Icon::Offline id=TITLE_ID
                close_label=text(lang, "dialog-close") on_close=actions.close />
            <p class="grp-text" role="status">{text(lang, "group-lost-lobby")}</p>
            <div class="grp-foot grp-end">
                <Button label=text(lang, "battle-back") icon=Icon::Back kind=ButtonKind::Main
                    on_press=actions.close />
            </div>
        </Panel>
    }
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
    let count = Memo::new(move |_| groups.with(Groups::sign_count));
    let some = Memo::new(move |_| count.get() > 0);
    let label = Signal::derive(move || {
        let count = i64::try_from(count.get()).unwrap_or(i64::MAX);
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
mod tests;
