//! The windows of a group (M8 Task 8), as in the approved reference
//! m8-group-battle: the card of a sign, the groups of the arena as a list,
//! the group before its fight, and the question before a member is taken
//! out.
//!
//! They are in a program of their own (`group.rs` at the top of the crate).
//! What each one shows is a [`View`] that the page sends, and every button
//! only says that it was pressed: the page asks the server, and a new view
//! shows the answer.

use lambdaria_shared::content::BossId;
use lambdaria_shared::protocol::{GroupId, Look, PlayerId};
use leptos::html;
use leptos::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::HtmlElement;

use crate::group_link::Press;
use crate::i18n::group::{t, t_args};
use crate::i18n::{Arg, Lang};
use crate::study::group::{Led, Lobby, Screen, Sign, SignState, View};
use crate::ui::catalog::{Drawer, Portrait};
use crate::ui::focus::{focus_is_lost, hold_focus, keep_focus, window_keys};
use crate::ui::group::sign_text;
use crate::ui::icon::{Glyph, Icon};
use crate::ui::parts::{Button, ButtonKind, Chip, Panel, TitleBar, Tone};

/// The places of a group, as the texts count them.
const PLACES: usize = lambdaria_shared::group::MAX_PLAYERS;

/// The title of the window, which names it for a screen reader.
const TITLE_ID: &str = "group-title";
const ASK_ID: &str = "group-ask";

/// The window on the screen, as the page last said, or `None`.
type Shows = RwSignal<Option<View>>;

/// Reads the window on the screen, if there is one.
fn read<T>(shows: Shows, read: impl FnOnce(&View) -> Option<T>) -> Option<T> {
    shows.with(|view| view.as_ref().and_then(read))
}

/// What the windows ask of the page.
#[derive(Clone, Copy)]
pub struct Actions {
    /// Tells the page which button was pressed.
    pub press: Callback<Press>,
    /// Has a player's face drawn.
    pub draw: Drawer,
}

impl Actions {
    /// What a button does that always says the same.
    fn on(self, press: Press) -> Callback<()> {
        let say = self.press;
        Callback::new(move |()| say.run(press))
    }
}

// ---------------------------------------------------------------------------
// The texts.

/// How a group stands: "2 of 4", "Full" or "Fighting".
fn state_text(l: Lang, sign: &Sign) -> String {
    match sign.state {
        SignState::Open => t_args(
            l,
            "group-state-open",
            &[("n", Arg::Num(sign.players.into()))],
        ),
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
        t_args(
            l,
            "group-waiting-leader",
            &[("name", Arg::Text(lobby.leader_name()))],
        )
    } else if lobby.can_start() {
        t(l, "group-you-start")
    } else {
        t(l, "group-waiting-second")
    }
}

/// Who left and who leads now.
fn led_text(l: Lang, led: &Led) -> String {
    let args = [
        ("name", Arg::Text(&led.gone)),
        ("leader", Arg::Text(&led.leader)),
    ];
    let key = if led.you {
        "group-new-leader-you"
    } else {
        "group-new-leader"
    };
    t_args(l, key, &args)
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

fn shown(view: &View) -> Shown {
    match &view.screen {
        Screen::Card(group) => Shown::Card(*group),
        Screen::List => Shown::List,
        Screen::Lobby | Screen::Removing(_) => Shown::Lobby,
        Screen::Lost(boss) => Shown::Lost(boss.clone()),
    }
}

/// The open window about groups, and the question over it.
#[component]
pub fn GroupWindows(lang: RwSignal<Lang>, shows: Shows, actions: Actions) -> impl IntoView {
    // A memo: a change inside the lobby must not build the window again.
    let now = Memo::new(move |_| read(shows, |view| Some(shown(view))));
    let asked = Memo::new(move |_| {
        read(shows, |view| match view.screen {
            Screen::Removing(id) => Some(id),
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
                <Shell title=TITLE_ID size=size shows=shows on_veil=actions.on(Press::Close)>
                    {window_view(now, lang, shows, actions)}
                </Shell>
            }
        })}
        {move || asked.get().map(|id| {
            view! {
                <div class="grp-over">
                    <Shell title=ASK_ID size="grp grp-ask" shows=shows
                        on_veil=actions.on(Press::Close) urgent=true>
                        <AskPanel lang=lang shows=shows id=id actions=actions />
                    </Shell>
                </div>
            }
        })}
    }
}

/// What the window shows. Apart from the shell, which needs a browser, so
/// the tests can draw it.
fn window_view(now: Shown, lang: RwSignal<Lang>, shows: Shows, actions: Actions) -> AnyView {
    match now {
        Shown::Card(id) => view! { <CardPanel lang shows actions id /> }.into_any(),
        Shown::List => view! { <ListPanel lang shows actions /> }.into_any(),
        Shown::Lobby => view! { <LobbyPanel lang shows actions /> }.into_any(),
        Shown::Lost(boss) => view! { <LostPanel lang shows actions boss /> }.into_any(),
    }
}

/// The veil and the box of a window: in the middle on a computer, at the
/// bottom of a phone. It takes the focus as it opens, keeps the keyboard,
/// and gives the focus back when a question over another window goes away.
/// Escape is the page's (`app.rs`), which then says that it closed.
#[component]
fn Shell(
    /// The id of the title, which names the window.
    title: &'static str,
    size: &'static str,
    shows: Shows,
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
    keep_focus(dialog, move || shows.track());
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
fn face(look: Look, draw: Drawer) -> impl IntoView {
    view! { <span class="grp-face"><Portrait look=look zoom=1 draw=draw /></span> }
}

/// The card of a sign. It never joins by itself: the player reads who leads
/// and against which boss, and then says so.
#[component]
fn CardPanel(lang: RwSignal<Lang>, shows: Shows, actions: Actions, id: GroupId) -> impl IntoView {
    let sign = Memo::new(move |_| read(shows, |view| view.sign(id).cloned()));
    // The card goes away with its sign, so a missing one is only seen on
    // the way out: an empty text then.
    let of_sign = move |read: fn(Lang, &Sign) -> String| {
        sign.with(|s| s.as_ref().map(|s| read(lang.get(), s)))
            .unwrap_or_default()
    };
    let title = Signal::derive(move || of_sign(|l, s| sign_text(l, s).0));
    let leads = move || of_sign(|l, s| t_args(l, "group-leads", &[("name", Arg::Text(&s.name))]));
    let against = move || {
        let boss = read(shows, |view| Some(view.boss_name(&view.sign(id)?.boss)));
        t_args(
            lang.get(),
            "group-against",
            &[("boss", Arg::Text(&boss.unwrap_or_default()))],
        )
    };
    let state = Memo::new(move |_| sign.with(|s| s.as_ref().map(|s| s.state)));
    let look = Memo::new(move |_| sign.with(|s| s.as_ref().map(|s| s.look)));
    view! {
        <Panel>
            <TitleBar title=title icon=Icon::Flag id=TITLE_ID
                close_label=text(lang, "dialog-close") on_close=actions.on(Press::Close) />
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
                <Button label=text(lang, "battle-back") on_press=actions.on(Press::Close) />
                {move || (state.get() == Some(SignState::Open)).then(|| view! {
                    <Button label=text(lang, "group-join") icon=Icon::Person kind=ButtonKind::Main
                        busy=Signal::derive(move || is_joining(shows, id))
                        on_press=actions.on(Press::Join(id)) />
                })}
            </div>
        </Panel>
    }
}

/// Whether the place asked for in `group` waits for its answer.
fn is_joining(shows: Shows, group: GroupId) -> bool {
    shows.with(|view| view.as_ref().is_some_and(|view| view.joining(group)))
}

/// Whether any request waits for its answer.
fn is_busy(shows: Shows) -> bool {
    shows.with(|view| view.as_ref().is_some_and(View::busy))
}

/// A text of the interface, in the player's language of the moment.
fn text(lang: RwSignal<Lang>, key: &'static str) -> Signal<String> {
    Signal::derive(move || t(lang.get(), key))
}

/// The groups of the arena: what the signs say, for the keyboard, a screen
/// reader, and a place full of people.
#[component]
fn ListPanel(lang: RwSignal<Lang>, shows: Shows, actions: Actions) -> impl IntoView {
    let ids = Memo::new(move |_| {
        shows.with(|view| {
            view.as_ref().map_or_else(Vec::new, |view| {
                view.signs.iter().map(|sign| sign.group).collect()
            })
        })
    });
    view! {
        <Panel>
            <TitleBar title=text(lang, "group-signs-title") icon=Icon::Flag id=TITLE_ID
                close_label=text(lang, "dialog-close") on_close=actions.on(Press::Close) />
            <div class="grp-body ui-scroll">
                <p class="grp-muted grp-small">{text(lang, "group-signs-hint")}</p>
                // A row stays the same element while its group changes, so
                // the focus stays on its button.
                <ul class="grp-stack">
                    <For each=move || ids.get() key=|id| id.0 let(id)>
                        <ListRow lang shows actions id />
                    </For>
                </ul>
            </div>
        </Panel>
    }
}

#[component]
fn ListRow(lang: RwSignal<Lang>, shows: Shows, actions: Actions, id: GroupId) -> impl IntoView {
    let sign = Memo::new(move |_| read(shows, |view| view.sign(id).cloned()));
    let leads = Memo::new(move |_| {
        let name = sign.with(|s| s.as_ref().map(|s| s.name.clone()));
        t_args(
            lang.get(),
            "group-leads",
            &[("name", Arg::Text(&name.unwrap_or_default()))],
        )
    });
    let about = move || {
        let l = lang.get();
        read(shows, |view| {
            let sign = view.sign(id)?;
            let boss = view.boss_name(&sign.boss);
            let against = t_args(l, "group-against", &[("boss", Arg::Text(&boss))]);
            Some(format!("{against} · {}", state_text(l, sign)))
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
                        on_press=actions.on(Press::ShowSign(id)) />
                }.into_any(),
                Some((SignState::Open, _)) => view! {
                    <Button label=text(lang, "group-join") kind=ButtonKind::Main name=join_name
                        busy=Signal::derive(move || is_joining(shows, id))
                        off=Signal::derive(move || is_busy(shows))
                        on_press=actions.on(Press::Join(id)) />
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
fn LobbyPanel(lang: RwSignal<Lang>, shows: Shows, actions: Actions) -> impl IntoView {
    let lobby = Memo::new(move |_| read(shows, |view| view.lobby.clone()));
    // Reads the lobby; it is missing only while the window goes away.
    let of_lobby = move |read: fn(Lang, &Lobby) -> String| {
        lobby
            .with(|g| g.as_ref().map(|g| read(lang.get(), g)))
            .unwrap_or_default()
    };
    let title = Signal::derive(move || {
        of_lobby(|l, g| {
            let n = i64::try_from(g.members.len()).unwrap_or(i64::MAX);
            t_args(l, "group-title", &[("n", Arg::Num(n))])
        })
    });
    // The boss, and its island once the page has their names.
    let named = Memo::new(move |_| {
        read(shows, |view| {
            let id = &view.lobby.as_ref()?.boss;
            Some((view.boss_name(id), view.boss(id).cloned()))
        })
    });
    let chips = move || {
        let (name, boss) = named.get()?;
        let island = boss.map(|boss| {
            let n = i64::try_from(boss.island_n).unwrap_or(i64::MAX);
            let args = [("n", Arg::Num(n)), ("island", Arg::Text(&boss.island_name))];
            t_args(lang.get(), "battle-island-chip", &args)
        });
        Some(view! {
            <Chip>{name}</Chip>
            {island.map(|island| view! { <Chip>{island}</Chip> })}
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
                close_label=text(lang, "dialog-close") on_close=actions.on(Press::Close) />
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
                                <MemberRow lang lobby actions id name />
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
                    on_press=actions.on(Press::Leave) />
                <Button label=text(lang, "chat-button") icon=Icon::Chat on_press=actions.on(Press::Chat) />
                {move || starts.get().then(|| view! {
                    <span class="grp-start">
                        <Button label=text(lang, "group-start") icon=Icon::Sword
                            kind=ButtonKind::Main
                            off=Signal::derive(move || !ready.get())
                            busy=Signal::derive(move || is_busy(shows))
                            on_press=actions.on(Press::Start) />
                    </span>
                })}
            </div>
        </Panel>
    }
}

#[component]
fn MemberRow(
    lang: RwSignal<Lang>,
    lobby: Memo<Option<Lobby>>,
    actions: Actions,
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
    let remove = Signal::derive(move || {
        t_args(
            lang.get(),
            "group-remove-aria",
            &[("name", Arg::Text(&who))],
        )
    });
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
                    on_press=actions.on(Press::AskRemove(id)) />
            })}
        </li>
    }
}

/// "Remove Duda from the group?"
#[component]
fn AskPanel(lang: RwSignal<Lang>, shows: Shows, id: PlayerId, actions: Actions) -> impl IntoView {
    // Read once: the question is about one member, and goes away with them.
    let name = shows.with_untracked(|view| {
        let member = view.as_ref()?.lobby.as_ref()?.member(id)?;
        Some(member.name.clone())
    });
    let name = StoredValue::new(name.unwrap_or_default());
    let about = move |key: &'static str| {
        Signal::derive(move || {
            name.with_value(|name| t_args(lang.get(), key, &[("name", Arg::Text(name))]))
        })
    };
    view! {
        <Panel>
            <TitleBar title=about("group-remove-title") id=ASK_ID
                close_label=text(lang, "dialog-close") on_close=actions.on(Press::Close) />
            <p class="grp-text">{about("group-remove-note")}</p>
            <div class="grp-foot grp-end">
                <Button label=text(lang, "dialog-cancel") on_press=actions.on(Press::Close) />
                <Button label=text(lang, "group-remove") icon=Icon::X kind=ButtonKind::Danger
                    on_press=actions.on(Press::Remove) />
            </div>
        </Panel>
    }
}

/// The connection dropped with the lobby open: the group is gone.
#[component]
fn LostPanel(lang: RwSignal<Lang>, shows: Shows, actions: Actions, boss: BossId) -> impl IntoView {
    let title = Signal::derive(move || {
        let name = read(shows, |view| Some(view.boss_name(&boss))).unwrap_or_default();
        t_args(lang.get(), "catalog-boss", &[("name", Arg::Text(&name))])
    });
    view! {
        <Panel>
            <TitleBar title=title icon=Icon::Offline id=TITLE_ID
                close_label=text(lang, "dialog-close") on_close=actions.on(Press::Close) />
            <p class="grp-text" role="status">{text(lang, "group-lost-lobby")}</p>
            <div class="grp-foot grp-end">
                <Button label=text(lang, "battle-back") icon=Icon::Back kind=ButtonKind::Main
                    on_press=actions.on(Press::Close) />
            </div>
        </Panel>
    }
}

#[cfg(test)]
mod tests;
