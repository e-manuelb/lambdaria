//! The root component: the game canvas filling the window, with the title
//! and the connection status on top of it, the minimap in the corner, the
//! wave and dance buttons at the bottom right and the notice of a refused
//! door, and the chat panel at the bottom left (`ui/chat.rs`). Before the game, the entry screen or the first-login card shows
//! over the darkened plaza (`ui/`), as `GET /me` decides.

use std::rc::Rc;

use leptos::html::Canvas;
use leptos::prelude::*;
use leptos::task::spawn_local;
use wasm_bindgen::JsValue;

use lambdaria_shared::protocol::{ClientMsg, Gesture, RoomKind, ServerMsg};

use crate::api::{self, Me, MeAnswer};
use crate::chat_log::{ChatLog, Gate, WIDE_PX};
use crate::hud::Hud;
use crate::i18n::{Lang, lang_from_tag, t, t_with};
use crate::net::{self, ConnStatus, Link, SERVER_URL};
use crate::scene::{self, Scene, SceneHud};
use crate::ui::chat::{ChatPanel, SheetLayout, unix_now};
use crate::ui::entry::{Entry, Notice};
use crate::ui::first_login::FirstLogin;
use crate::ui::{Screen, query_without, screen_for};

/// Text for each connection status, in the player's language.
pub fn status_text(lang: Lang, status: &ConnStatus) -> String {
    // Book ch. 6 (match): one arm per status; a new status will not compile
    // until it gets a text here.
    match status {
        ConnStatus::Connecting => t(lang, "status-connecting"),
        ConnStatus::Connected { protocol } => t_with(
            lang,
            "status-connected",
            &[("protocol", i64::from(*protocol))],
        ),
        ConnStatus::Disconnected => t(lang, "status-disconnected"),
        ConnStatus::MustReload => t(lang, "status-must-reload"),
    }
}

/// The Fluent key of the minimap's title in each room.
pub fn minimap_title(room: RoomKind) -> &'static str {
    match room {
        RoomKind::Plaza => "minimap-plaza",
        RoomKind::StudyRoom => "minimap-study-room",
    }
}

/// The minimap's button label: what a tap does next.
pub fn minimap_label(collapsed: bool) -> &'static str {
    if collapsed {
        "minimap-show"
    } else {
        "minimap-hide"
    }
}

/// The minimap in the top-right corner (HUD sheet, M1.5 Task 3): the whole
/// panel is a button; a tap collapses it to a 44 px button with a map icon,
/// and back. The scene paints the canvas (`scene.rs`).
#[component]
fn Minimap(
    lang: RwSignal<Lang>,
    room: ReadSignal<RoomKind>,
    canvas: NodeRef<Canvas>,
) -> impl IntoView {
    let (collapsed, set_collapsed) = signal(false);
    view! {
        <button
            class="mini"
            type="button"
            class:collapsed=move || collapsed.get()
            aria-expanded=move || (!collapsed.get()).to_string()
            aria-label=move || t(lang.get(), minimap_label(collapsed.get()))
            // Book ch. 13 (closures): `update` takes a closure that changes
            // the value in place.
            on:click=move |_| set_collapsed.update(|c| *c = !*c)
        >
            <canvas node_ref=canvas></canvas>
            <span class="mt">{move || t(lang.get(), minimap_title(room.get()))}</span>
            // Two stacked diamonds and a coral dot: the collapsed icon.
            <svg class="mi" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"
                stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                <path d="M12 4.5 21 9.5 12 14.5 3 9.5Z"></path>
                <path d="M3 14l9 5 9-5"></path>
                <circle cx="12" cy="9.5" r="1.7" fill="#ff5a4f" stroke="none"></circle>
            </svg>
        </button>
    }
}

/// The scene, once it has started, for the gesture buttons to reach.
// `LocalStorage`: the scene holds browser objects and `Rc`s, which never
// leave the page's one thread, so the value is kept only there.
type SceneSlot = StoredValue<Option<Rc<Scene>>, LocalStorage>;

/// The Fluent key of a gesture's label.
pub fn gesture_label(gesture: Gesture) -> &'static str {
    match gesture {
        Gesture::Wave => "gesture-wave",
        Gesture::Dance => "gesture-dance",
    }
}

/// The wave and dance buttons at the bottom right (HUD sheet, M1.5 Task
/// 3): 52 px squares with an icon on a phone; on a wider screen also the
/// label and the key that does the same (1 and 2). Gold while the gesture
/// goes on; the wave's bar drains over its 3 seconds. The scene decides
/// what each button shows (`hud.rs`); a press asks the scene to send the
/// gesture.
#[component]
fn Gestures(lang: RwSignal<Lang>, hud: ReadSignal<Hud>, scene: SceneSlot) -> impl IntoView {
    // Book ch. 13 (closures): this closure captures only `scene`, which is
    // `Copy`, so the closure is `Copy` too and both buttons can use it.
    let press = move |gesture: Gesture| {
        scene.with_value(|slot| {
            if let Some(scene) = slot {
                scene.gesture(gesture);
            }
        });
    };
    let wave_bar = move || format!("scaleX({:.2})", f64::from(hud.get().wave_left) / 100.0);
    let label = move |gesture: Gesture| move || t(lang.get(), gesture_label(gesture));
    view! {
        <div class="gest" role="group" aria-label=move || t(lang.get(), "gesture-group")>
            <button
                class="gb"
                type="button"
                aria-label=label(Gesture::Wave)
                aria-keyshortcuts="1"
                aria-pressed=move || hud.get().wave.active.to_string()
                disabled=move || hud.get().wave.disabled
                on:click=move |_| press(Gesture::Wave)
            >
                // An open hand with two motion arcs.
                <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"
                    stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                    <path d="M5.5 11V6.5"></path>
                    <path d="M9.2 10V3.5"></path>
                    <path d="M12.8 10V4"></path>
                    <path d="M16.5 10.5V6.5"></path>
                    <path d="M5.5 11v3a5.5 5.5 0 0 0 11 0v-3.5"></path>
                    <path d="M5.5 14 2.8 11.3"></path>
                    <path d="M9 19.5V22h4v-2.5"></path>
                    <path d="M19.6 4a4.5 4.5 0 0 1 1.6 3.4"></path>
                    <path d="M19.6 9.4a2.5 2.5 0 0 1 .7 1.6"></path>
                </svg>
                <span class="lbl">{label(Gesture::Wave)}</span>
                <kbd aria-hidden="true">"1"</kbd>
                <i class="prog" aria-hidden="true" style:transform=wave_bar></i>
            </button>
            <button
                class="gb"
                type="button"
                aria-label=label(Gesture::Dance)
                aria-keyshortcuts="2"
                aria-pressed=move || hud.get().dance.active.to_string()
                disabled=move || hud.get().dance.disabled
                on:click=move |_| press(Gesture::Dance)
            >
                // A music note with a small spark.
                <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"
                    stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                    <circle cx="8" cy="17.5" r="3"></circle>
                    <path d="M11 17.5V4"></path>
                    <path d="M11 4c1.4 2.4 5.5 2.6 5.5 6.6"></path>
                    <path d="M19.5 14.5v4M17.5 16.5h4"></path>
                </svg>
                <span class="lbl">{label(Gesture::Dance)}</span>
                <kbd aria-hidden="true">"2"</kbd>
            </button>
        </div>
    }
}

/// The browser's preferred language, falling back to English.
fn browser_lang() -> Lang {
    let tag = window().navigator().language().unwrap_or_default();
    lang_from_tag(&tag)
}

/// Reads a `?login=<code>` the server sent the browser back with, and
/// removes it from the address bar, so a reload does not show it again.
fn take_login_notice() -> Option<Notice> {
    let location = window().location();
    let query = location.search().unwrap_or_default();
    let notice = Notice::from_query(&query)?;
    let path = location.pathname().unwrap_or_default();
    let hash = location.hash().unwrap_or_default();
    let url = format!("{path}{}{hash}", query_without(&query, "login"));
    if let Ok(history) = window().history() {
        let _ = history.replace_state_with_url(&JsValue::NULL, "", Some(&url));
    }
    Some(notice)
}

#[component]
pub fn App() -> impl IntoView {
    // Book ch. 15 (shared state): `RwSignal` is a handle to one value that
    // every screen reads and the language buttons write; it is `Copy`, so
    // each closure gets its own handle to the same value.
    let lang = RwSignal::new(browser_lang());
    let screen = RwSignal::new(Screen::Loading);
    let notice = RwSignal::new(take_login_notice());
    let login_available = RwSignal::new(true);

    // A signal is a value the UI reacts to: writing it re-renders only the
    // parts that read it, here the status line.
    let (status, set_status) = signal(ConnStatus::Connecting);

    let (room, set_room) = signal(RoomKind::Plaza);
    let (hud, set_hud) = signal(Hud::default());
    let scene_slot: SceneSlot = StoredValue::new_local(None);
    let playing = StoredValue::new(false);

    // The chat (M2 Task 15): its lines, what the field may do, the
    // connection to send on, and the phone sheet's layout.
    let chat_log = RwSignal::new_local(ChatLog::new(false));
    let gate = RwSignal::new(Gate::default());
    let link_slot: StoredValue<Option<Link>, LocalStorage> = StoredValue::new_local(None);
    let layout = RwSignal::new(SheetLayout::default());
    // The camera keeps the player above the phone's chat sheet.
    Effect::new(move |_| {
        let l = layout.get();
        scene_slot.with_value(|scene| {
            if let Some(scene) = scene {
                scene.set_bottom_inset(l.sheet + l.keyboard);
            }
        });
    });

    // The page's language follows the choice, and so do the canvas texts.
    Effect::new(move |_| {
        let lang = lang.get();
        if let Some(html) = document().document_element() {
            let _ = html.set_attribute("lang", lang.tag());
        }
        document().set_title(&t(lang, "app-title"));
        scene_slot.with_value(|scene| {
            if let Some(scene) = scene {
                scene.set_lang(lang);
            }
        });
    });

    // Into the game in `chosen`: connect, handing every room message to
    // the scene and the connection back to the scene for your moves. The
    // server puts the player in a plaza of that language; a signed-in
    // player joins as the account (the WebSocket carries the cookie).
    let play = move |chosen: Lang| {
        if playing.get_value() {
            return;
        }
        playing.set_value(true);
        lang.set(chosen);
        screen.set(Screen::Plaza);
        // The chat starts open on a wide screen, collapsed on a phone.
        let wide = window()
            .inner_width()
            .ok()
            .and_then(|w| w.as_f64())
            .is_some_and(|w| w >= WIDE_PX);
        chat_log.update(|log| log.set_open(wide));
        let scene = scene_slot.get_value();
        let to_scene = scene.clone();
        let link = net::connect(chosen, set_status, move |msg| {
            // Book ch. 6 (match): only the messages the chat shows wake
            // it; walks and gestures go to the scene alone.
            match &msg {
                ServerMsg::Welcome { .. }
                | ServerMsg::Joined { .. }
                | ServerMsg::Said { .. }
                | ServerMsg::Hidden { .. } => chat_log.update(|log| log.apply(&msg)),
                ServerMsg::ChatAccess { access } => gate.update(|g| g.on_access(*access)),
                ServerMsg::ChatRefused { reason } => {
                    gate.update(|g| g.on_refused(*reason, unix_now()));
                }
                _ => {}
            }
            if let Some(scene) = &to_scene {
                scene.on_server_msg(msg);
            }
        });
        link_slot.set_value(Some(link.clone()));
        // The scene sends your clicks and key steps on this link.
        if let Some(scene) = &scene {
            scene.set_link(link);
        }
    };
    // Into the game as the account `me`, in its language.
    let play_as = move |me: &Me| play(me.lang().unwrap_or_else(|| lang.get_untracked()));

    let canvas = NodeRef::<Canvas>::new();
    let minimap = NodeRef::<Canvas>::new();
    // Runs once the `<canvas>` exists in the page: start the scene (the
    // plaza behind the entry screen), then ask the server who we are.
    Effect::new(move |_| {
        if let (Some(canvas), Some(minimap)) = (canvas.get(), minimap.get()) {
            let to_hud = SceneHud {
                set_room,
                set_hud,
                lang: lang.get_untracked(),
            };
            scene_slot.set_value(scene::start(canvas, minimap, to_hud));
            // Book ch. 17 (async): the request runs in the background; the
            // plaza keeps drawing while it waits.
            spawn_local(async move {
                let answer = api::get_me(&api::api_base(SERVER_URL)).await;
                if let Ok(MeAnswer::SignedOut {
                    login_available: false,
                }) = answer
                {
                    login_available.set(false);
                }
                match screen_for(&answer) {
                    Screen::Plaza => {
                        if let Ok(MeAnswer::SignedIn(me)) = &answer {
                            play_as(me);
                        }
                    }
                    Screen::FirstLogin(me) => {
                        // The language picked on the entry screen came
                        // through the login.
                        if let Some(chosen) = me.lang() {
                            lang.set(chosen);
                        }
                        screen.set(Screen::FirstLogin(me));
                    }
                    other => screen.set(other),
                }
            });
        }
    });

    let send_chat = Callback::new(move |msg: ClientMsg| {
        link_slot.with_value(|link| link.as_ref().is_some_and(|link| link.send(&msg)))
    });
    // Your own typing dots, drawn by the scene at once.
    let on_typing = Callback::new(move |on: bool| {
        scene_slot.with_value(|scene| {
            if let Some(scene) = scene {
                scene.set_you_typing(on);
            }
        });
    });
    let on_guest = Callback::new(move |()| play(lang.get_untracked()));
    let on_saved = Callback::new(move |me: Me| play_as(&me));
    let on_signed_out = Callback::new(move |()| {
        notice.set(Some(Notice::Expired));
        screen.set(Screen::Entry);
    });

    // Book ch. 6 (match): one arm per screen; the view is rebuilt only when
    // `screen` changes, not when the language does (each text follows
    // `lang` by itself).
    let front = move || match screen.get() {
        Screen::Loading => view! { <div class="entry"></div> }.into_any(),
        Screen::Entry => view! {
            <Entry lang=lang login_available=login_available.get_untracked() notice=notice
                on_guest=on_guest />
        }
        .into_any(),
        Screen::FirstLogin(me) => view! {
            <FirstLogin lang=lang me=me on_saved=on_saved on_signed_out=on_signed_out />
        }
        .into_any(),
        Screen::Plaza => view! {
            <ChatPanel lang=lang log=chat_log gate=gate send=send_chat on_typing=on_typing
                layout=layout />
        }
        .into_any(),
    };
    // The phone sheet's height for the CSS: the gesture buttons and the
    // door notice sit above it.
    // `front` while a screen covers the game; `sheet` with the phone's
    // chat sheet open; `kb` while typing on a phone.
    let main_class = move || {
        let l = layout.get();
        let classes = [
            (screen.get() != Screen::Plaza, "front"),
            (l.sheet > 0.0, "sheet"),
            (l.typing, "kb"),
        ];
        // Book ch. 13 (iterators): keep the classes that apply, then join
        // their names.
        classes
            .iter()
            .filter(|(on, _)| *on)
            .map(|(_, name)| *name)
            .collect::<Vec<_>>()
            .join(" ")
    };
    let main_style = move || {
        let l = layout.get();
        format!("--sheet:{}px", l.sheet + l.keyboard)
    };

    view! {
        <main class=main_class style=main_style>
            <canvas class="game" node_ref=canvas></canvas>
            <header>
                <h1>{move || t(lang.get(), "app-title")}</h1>
                // Book ch. 13 (closures): passing a closure instead of a value
                // makes this text update whenever `status` changes.
                <p class="status" role="status">{move || status_text(lang.get(), &status.get())}</p>
            </header>
            <Minimap lang=lang room=room canvas=minimap />
            <Gestures lang=lang hud=hud scene=scene_slot />
            // The notice of a refused door, above the buttons; it fades in
            // and out with CSS (index.html).
            <div class="toast" class:show=move || hud.get().door_refused role="status"
                aria-live="polite">
                {move || t(lang.get(), "door-rejected")}
            </div>
            {front}
        </main>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn minimap_texts_in_both_languages() {
        assert_eq!(t(Lang::Pt, minimap_title(RoomKind::Plaza)), "Praça Lambda");
        assert_eq!(
            t(Lang::En, minimap_title(RoomKind::StudyRoom)),
            "Rust Academy"
        );
        assert_eq!(t(Lang::Pt, minimap_label(false)), "Esconder mapa");
        assert_eq!(t(Lang::En, minimap_label(true)), "Show map");
    }

    #[test]
    fn gesture_and_door_texts_in_both_languages() {
        assert_eq!(t(Lang::Pt, gesture_label(Gesture::Wave)), "Acenar");
        assert_eq!(t(Lang::En, gesture_label(Gesture::Dance)), "Dance");
        assert_eq!(t(Lang::Pt, "door-entering"), "Entrando…");
        assert_eq!(t(Lang::En, "door-rejected"), "The door didn't open");
        assert_eq!(t(Lang::Pt, "gesture-group"), "Gestos");
    }

    #[test]
    fn status_texts_in_portuguese() {
        let lang = Lang::Pt;
        assert_eq!(status_text(lang, &ConnStatus::Connecting), "Conectando…");
        assert_eq!(
            status_text(lang, &ConnStatus::Connected { protocol: 1 }),
            "Conectado (protocolo 1)"
        );
        assert_eq!(
            status_text(lang, &ConnStatus::Disconnected),
            "Sem conexão. Tentando de novo…"
        );
        assert_eq!(
            status_text(lang, &ConnStatus::MustReload),
            "O jogo foi atualizado. Recarregue a página."
        );
    }
}
