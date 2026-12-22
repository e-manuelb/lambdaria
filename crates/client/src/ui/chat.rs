//! The chat panel (M2 Task 15), as drawn in the approved reference
//! `chat-ui.html` (default, `?chat=open|closed`, `?chatState=guest|new|slow`)
//! and, for the study room, the new-account wait without lessons and the
//! phone keyboard, `accounts-extra.html` (`?scene=room`, `?chatState=new-m2`,
//! `?kb`).
//!
//! - Desktop: a 340 × 300 panel at the bottom left; collapsed, a "Chat"
//!   button with Enter as its key and a counter of new lines.
//! - Phone: starts collapsed (a 52 × 52 button); open, a sheet at the
//!   bottom, the gesture buttons above it and the camera keeping the
//!   player in the part left free. With the on-screen keyboard up, the
//!   sheet shrinks and sits on the keyboard.
//!
//! What it shows comes from `chat_log.rs` (plain Rust, tested there); this
//! file only draws it and wires the browser events.

use std::time::Duration;

use leptos::ev;
use leptos::html::{Input, Ol};
use leptos::prelude::*;
use wasm_bindgen::JsCast;
use wasm_bindgen::closure::Closure;
use web_sys::{HtmlElement, KeyboardEvent};

use lambdaria_shared::chat::MAX_CHAT_CHARS;
use lambdaria_shared::protocol::{ClientMsg, Lang, RoomKind};

use crate::api::{api_base, github_start_url};
use crate::chat_log::{
    ChatLog, Field, Follow, Gate, LineKind, WIDE_PX, badge, leaves_field, sheet_height,
};
use crate::i18n::{Arg, t, t_args, t_text, t_with};
use crate::input::{KeyIntent, is_typing_target, world_key_intent};
use crate::net::SERVER_URL;
use crate::scene::leave_focus;
use crate::typing::TypingSender;
use crate::ui::report::Quoted;
use crate::ui::{Anchor, MenuLine};

/// The Fluent keys that change with the room: the panel's title, the
/// field's label and the "arrived" line.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RoomKeys {
    pub title: &'static str,
    pub input: &'static str,
    pub joined: &'static str,
}

/// The keys for the chat of `room`. The study room's title names the
/// room by its minimap title ("Rust Academy chat").
pub fn room_keys(room: RoomKind) -> RoomKeys {
    match room {
        // Islands and arenas use the plaza's keys until M4 Task 9 names
        // them; no server sends them before Task 7.
        RoomKind::Plaza | RoomKind::Island | RoomKind::Arena => RoomKeys {
            title: "chat-title",
            input: "chat-input",
            joined: "chat-joined",
        },
        RoomKind::StudyRoom => RoomKeys {
            title: "chat-title-room",
            input: "chat-input-room",
            joined: "chat-joined-room",
        },
    }
}

/// The panel's title in `lang`.
pub fn title_text(lang: Lang, room: RoomKind) -> String {
    match room {
        RoomKind::Plaza | RoomKind::Island | RoomKind::Arena => t(lang, room_keys(room).title),
        RoomKind::StudyRoom => {
            let name = t(lang, crate::app::minimap_title(room));
            t_text(lang, room_keys(room).title, &[("room", &name)])
        }
    }
}

/// The note or lock text for `field` in `lang`, or `None` with nothing
/// to say. Only translated texts: never a server's or an error's own.
pub fn field_text(lang: Lang, field: Field) -> Option<String> {
    let key = field.key()?;
    let number = |value: u64| i64::try_from(value).unwrap_or(i64::MAX);
    Some(match field {
        Field::Write | Field::Guest | Field::Muted => t(lang, key),
        Field::Invalid => t_with(lang, key, &[("max", number(MAX_CHAT_CHARS as u64))]),
        Field::SlowDown { seconds } => t_with(lang, key, &[("seconds", number(seconds))]),
        // Book ch. 6 (match): one message with a `$missing` selector
        // (hours, lesson or both) instead of one key per case.
        Field::Wait(missing) => t_args(
            lang,
            key,
            &[
                ("missing", Arg::Text(missing.selector())),
                ("hours", Arg::Num(number(missing.hours()))),
            ],
        ),
    })
}

/// The Fluent key of the badge showing the room's language.
pub fn lang_chip_key(lang: Lang) -> &'static str {
    match lang {
        Lang::Pt => "chat-lang-pt",
        Lang::En => "chat-lang-en",
    }
}

/// The page's clock in milliseconds (`performance.now()`), for the
/// typing indicator's and the report's timing.
pub fn page_now_ms() -> f64 {
    web_sys::window()
        .and_then(|w| w.performance())
        .map_or(0.0, |p| p.now())
}

/// Now, in unix seconds, from the browser's clock.
pub fn unix_now() -> u64 {
    let Some(performance) = window().performance() else {
        return 0;
    };
    let ms = performance.time_origin() + performance.now();
    (ms / 1000.0).max(0.0) as u64
}

/// Sends the browser to the GitHub sign-in, back to the game in `lang`:
/// the chat's Sign in button, and a guest's card and menu.
pub fn go_sign_in(lang: Lang) {
    let url = github_start_url(&api_base(SERVER_URL), lang);
    let _ = window().location().set_href(&url);
}

/// The window's size and the part of it the on-screen keyboard covers,
/// in CSS pixels.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Viewport {
    w: f64,
    h: f64,
    /// The tallest the window has been: the screen's height while a
    /// keyboard that resizes the page is up.
    tallest: f64,
    keyboard: f64,
}

fn read_viewport(tallest: f64) -> Viewport {
    let win = window();
    let size = |v: Result<wasm_bindgen::JsValue, _>| v.ok().and_then(|v| v.as_f64());
    let w = size(win.inner_width()).unwrap_or(0.0);
    let h = size(win.inner_height()).unwrap_or(0.0);
    // Where the browser does not resize the page for the keyboard (iOS),
    // the visual viewport shrinks instead: the difference is the keyboard.
    let keyboard = win.visual_viewport().map_or(0.0, |vv| {
        (h - vv.height() - vv.offset_top()).max(0.0).round()
    });
    Viewport {
        w,
        h,
        tallest: tallest.max(h),
        keyboard,
    }
}

/// What the page knows about the chat panel's layout, for the HUD and the
/// camera (`app.rs`).
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct SheetLayout {
    /// The open phone sheet's height, 0 otherwise.
    pub sheet: f64,
    /// The on-screen keyboard's height under it.
    pub keyboard: f64,
    /// Typing on a phone: the gesture buttons step aside.
    pub typing: bool,
}

/// The chat panel and its collapsed button.
#[component]
pub fn ChatPanel(
    lang: RwSignal<Lang>,
    log: RwSignal<ChatLog, LocalStorage>,
    gate: RwSignal<Gate>,
    /// Sends a chat message; `false` when it could not go out.
    send: Callback<ClientMsg, bool>,
    /// Your own typing dots: `true` when a `ChatTyping` went out, `false`
    /// when you cleared the field.
    on_typing: Callback<bool>,
    layout: RwSignal<SheetLayout>,
    /// A line's "⋯" was pressed: open its menu (M2 Task 17).
    on_menu: Callback<MenuLine>,
    /// The line whose menu is open, marked in the list.
    selected: Signal<Option<u64>>,
    /// "Open lessons" in a new account's lock row (M3 Task 18).
    on_lessons: Callback<()>,
    /// A panel over the game takes the keys (the boss battle): Enter is
    /// its own, not the chat's.
    keys_taken: Signal<bool>,
    /// Whether you stand in front of a master (M4 Task 13): Enter then
    /// opens the master's dialogue (`scene.rs`), not the chat.
    master_near: Callback<(), bool>,
) -> impl IntoView {
    let input = NodeRef::<Input>::new();
    let list = NodeRef::<Ol>::new();
    let viewport = RwSignal::new(read_viewport(0.0));
    let wide = Memo::new(move |_| viewport.get().w >= WIDE_PX);
    let typing = RwSignal::new(false);

    // The clock, for the slow-down and new-account countdowns. `Memo`
    // only wakes the view when the field really changes.
    let now = RwSignal::new(unix_now());
    let tick = set_interval_with_handle(move || now.set(unix_now()), Duration::from_secs(1)).ok();
    let field = Memo::new(move |_| gate.with(|g| g.field(now.get())));
    let draft = RwSignal::new(String::new());
    let focus_field = move || {
        // After the panel is shown, so the field can take the focus.
        request_animation_frame(move || {
            if let Some(field) = input.get_untracked() {
                let _ = field.focus();
            }
        });
    };
    // A message the server refused goes back into the field, unless the
    // player already typed something new.
    Effect::new(move |_| {
        // Runs again whenever the gate changes; taking the text does not
        // wake it again (`update_untracked`).
        gate.track();
        let mut back = None;
        gate.update_untracked(|g| back = g.take_restore());
        if let Some(text) = back
            && draft.with_untracked(String::is_empty)
        {
            draft.set(text);
            // Sending left the field: come back, to try again.
            if wide.get_untracked() {
                focus_field();
            }
        }
    });

    // The window size and the keyboard, on every change.
    // While typing, the tallest height seen is the screen's, under a
    // keyboard that shrinks the page; otherwise the window's own.
    let measure = move || {
        let keep = typing.get_untracked();
        viewport.update(|v| *v = read_viewport(if keep { v.tallest } else { 0.0 }));
    };
    let on_resize = window_event_listener(ev::resize, move |_| measure());
    if let Some(vv) = window().visual_viewport() {
        // Book ch. 13 (closures): the browser keeps this closure and calls
        // it on every change; `forget` hands it over for the page's whole
        // life (the panel stays while the game runs).
        let on_vv = Closure::<dyn Fn()>::new(measure);
        for kind in ["resize", "scroll"] {
            let _ = vv.add_event_listener_with_callback(kind, on_vv.as_ref().unchecked_ref());
        }
        on_vv.forget();
    }

    let is_open = move || log.with(ChatLog::is_open);
    let set_open = move |open: bool| log.update(|l| l.set_open(open));

    // Enter opens the chat and puts the cursor in the field; Esc leaves
    // the field, back to walking (`input::world_key_intent`).
    let on_key = window_event_listener(ev::keydown, move |e: KeyboardEvent| {
        if e.ctrl_key() || e.meta_key() || e.alt_key() || e.repeat() {
            return;
        }
        let target = e.target().and_then(|t| t.dyn_into::<HtmlElement>().ok());
        let in_field = target
            .as_ref()
            .is_some_and(|el| is_typing_target(&el.tag_name(), el.is_content_editable()));
        let taken = keys_taken.get_untracked();
        let by_master = !in_field && master_near.run(());
        match world_key_intent(&e.key(), &e.code(), in_field, taken, by_master) {
            KeyIntent::OpenChat => {
                // A focused button takes Enter for itself.
                if target.is_some_and(|el| el.tag_name().eq_ignore_ascii_case("BUTTON")) {
                    return;
                }
                e.prevent_default();
                set_open(true);
                focus_field();
            }
            KeyIntent::LeaveField => {
                if let Some(field) = input.get_untracked() {
                    let _ = field.blur();
                }
            }
            KeyIntent::Gesture(_)
            | KeyIntent::Walk(_)
            | KeyIntent::Talk
            | KeyIntent::OpenLessons
            | KeyIntent::OpenBackpack
            | KeyIntent::OpenProject
            | KeyIntent::Nothing => {}
        }
    });
    on_cleanup(move || {
        on_resize.remove();
        on_key.remove();
        if let Some(tick) = tick {
            tick.clear();
        }
    });

    // The layout the HUD and the camera follow.
    Effect::new(move |_| {
        let v = viewport.get();
        let open = is_open();
        let phone_typing = !wide.get() && typing.get();
        // On a phone, a focused field means the on-screen keyboard is up.
        let sheet = if open {
            sheet_height(v.w, v.tallest, phone_typing)
        } else {
            0.0
        };
        layout.set(SheetLayout {
            sheet,
            keyboard: if open { v.keyboard } else { 0.0 },
            typing: phone_typing,
        });
    });

    // Which note sits under the list (none, "invalid", "slow down", ...).
    // A `Memo` only wakes its readers when the value really changes, so
    // the slow-down countdown ticking each second does not re-scroll.
    let note_kind = Memo::new(move |_| field.get().key());

    // New lines scroll the list to the bottom, and so does anything that
    // makes the list shorter (a note appearing, the phone sheet or the
    // keyboard resizing), so the newest line never hides behind the note;
    // but only while the player is at the bottom (`Follow`): scrolled up
    // to read, the list stays put.
    let follow = StoredValue::new(Follow::default());
    let on_scroll = move |_| {
        if let Some(list) = list.get_untracked() {
            follow.update_value(|f| {
                f.on_scroll(
                    f64::from(list.scroll_top()),
                    f64::from(list.scroll_height()),
                    f64::from(list.client_height()),
                );
            });
        }
    };
    Effect::new(move |_| {
        log.with(|l| l.lines().count());
        let _ = is_open();
        // `get`, not `track`: a lazy `Memo` is only watched once it is read.
        let _ = note_kind.get();
        let _ = layout.get();
        request_animation_frame(move || {
            if let Some(list) = list.get_untracked()
                && follow.get_value().sticks()
            {
                list.set_scroll_top(list.scroll_height());
            }
        });
    });

    // The typing indicator (M2 Task 16b): a `ChatTyping` at most every
    // 3 s while the field holds text, decided by `TypingSender`.
    let typing_out = StoredValue::new(TypingSender::default());
    // A refused message gets no `Said` to replace your dots: they stop at
    // once, as when the field is cleared (board row 247).
    Effect::new(move |_| {
        gate.track();
        let mut stop = false;
        gate.update_untracked(|g| stop = g.take_stop_typing());
        if stop {
            typing_out.update_value(TypingSender::stop);
            on_typing.run(false);
        }
    });
    let on_edit = move |text: &str| {
        // Only a player whose field is there may type: never a guest, nor
        // a new account still waiting.
        let may = field.get_untracked().has_input();
        let was = typing_out.with_value(TypingSender::is_typing);
        let mut due = false;
        typing_out.update_value(|t| due = t.on_input(text, may, page_now_ms()));
        if due && send.run(ClientMsg::ChatTyping) {
            on_typing.run(true);
        } else if was && !typing_out.with_value(TypingSender::is_typing) {
            on_typing.run(false);
        }
    };

    let room = move || log.with(ChatLog::room);
    let submit = move |e: ev::SubmitEvent| {
        e.prevent_default();
        let raw = draft.get_untracked();
        let mut out = None;
        gate.update(|g| out = g.send(&raw, unix_now()));
        if let Some(msg) = out
            && send.run(msg)
        {
            draft.set(String::new());
            // Your line replaces your dots when it comes back (`Said`).
            typing_out.update_value(TypingSender::stop);
        }
        // Sent, or nothing to send: back to walking on a wide screen.
        if draft.with_untracked(|d| leaves_field(wide.get_untracked(), d)) {
            leave_focus();
        } else {
            focus_field();
        }
    };
    let sign_in = move |_| go_sign_in(lang.get_untracked());

    let lines = move || log.with(|l| l.lines().cloned().collect::<Vec<_>>());
    let unread = move || log.with(ChatLog::unread);
    let sheet_style = move || {
        let l = layout.get();
        (!wide.get() && l.sheet > 0.0)
            .then(|| format!("height:{}px;bottom:{}px", l.sheet, l.keyboard))
    };

    view! {
        <section class="chat" hidden=move || !is_open() style=sheet_style
            aria-labelledby="chat-title">
            <div class="ch">
                <span class="ci"><ChatIcon /></span>
                <h2 id="chat-title">{move || title_text(lang.get(), room())}</h2>
                <span class="lang-chip" title=move || t(lang.get(), "chat-room-language")>
                    {move || {
                        let lang_now = lang.get();
                        let room_lang = log.with(ChatLog::room_lang).unwrap_or(lang_now);
                        t(lang_now, lang_chip_key(room_lang))
                    }}
                </span>
                <button class="icon-btn" type="button"
                    aria-label=move || t(lang.get(), "chat-collapse")
                    on:click=move |_| set_open(false)>
                    <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"
                        stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                        <path d="M6 9l6 6 6-6"></path>
                    </svg>
                </button>
            </div>
            <ol class="chat-list" node_ref=list aria-live="polite" on:scroll=on_scroll>
                <For each=lines key=|line| line.key let:line>
                    {match line.kind {
                        LineKind::Said { name, text, mine, msg, at } => {
                            let key = line.key;
                            let id = line.from;
                            // Your own lines have no menu.
                            let more = (!mine).then(|| {
                                let quote = Quoted { msg, text: text.clone(), at };
                                let name = name.clone();
                                let label = name.clone();
                                view! {
                                    <button class="more" type="button"
                                        aria-label=move || {
                                            t_text(lang.get(), "chat-message-actions", &[("name", &label)])
                                        }
                                        on:click=move |e| {
                                            let anchor = line_anchor(&e);
                                            on_menu.run(MenuLine {
                                                key,
                                                id,
                                                name: name.clone(),
                                                quote: quote.clone(),
                                                anchor,
                                            });
                                        }>
                                        <svg viewBox="0 0 24 24" fill="none" stroke="currentColor"
                                            stroke-width="2" aria-hidden="true">
                                            <circle cx="6" cy="12" r="1.2" fill="currentColor"></circle>
                                            <circle cx="12" cy="12" r="1.2" fill="currentColor"></circle>
                                            <circle cx="18" cy="12" r="1.2" fill="currentColor"></circle>
                                        </svg>
                                    </button>
                                }
                            });
                            view! {
                                <li class="msg" class:me=mine data-from=id.0
                                    class:sel=move || selected.get() == Some(key)>
                                    <b>{name}</b><span>{text}</span>{more}
                                </li>
                            }
                            .into_any()
                        }
                        LineKind::Arrived { name } => view! {
                            <li class="msg sys">
                                {move || {
                                    t_text(lang.get(), room_keys(room()).joined, &[("name", &name)])
                                }}
                            </li>
                        }
                        .into_any(),
                    }}
                </For>
            </ol>
            <div class="note" role="status"
                hidden=move || !(field.get().has_input() && field.get().key().is_some())>
                {move || field_text(lang.get(), field.get()).filter(|_| field.get().has_input())}
            </div>
            <form autocomplete="off" hidden=move || !field.get().has_input() on:submit=submit>
                <input
                    id="chat-in"
                    node_ref=input
                    // The browser counts UTF-16 units, the server counts chars; a
                    // char is at most 2 units, so every accepted message fits.
                    maxlength=MAX_CHAT_CHARS * 2
                    enterkeyhint="send"
                    aria-label=move || t(lang.get(), room_keys(room()).input)
                    placeholder=move || {
                        // The browser shows it only while the field is empty.
                        // Book ch. 6 (match): the two facts pick the hint.
                        let key = match (wide.get(), typing.get()) {
                            (true, false) => "chat-placeholder-desktop",
                            (true, true) => "chat-placeholder-desktop-focused",
                            (false, _) => "chat-placeholder",
                        };
                        t(lang.get(), key)
                    }
                    prop:value=move || draft.get()
                    on:input=move |e| {
                        let text = event_target_value(&e);
                        on_edit(&text);
                        draft.set(text);
                        gate.update(Gate::edited);
                    }
                    on:focus=move |_| typing.set(true)
                    on:blur=move |_| typing.set(false)
                />
                <button class="send" type="submit" disabled=move || !field.get().can_send()
                    aria-label=move || t(lang.get(), "chat-send")>
                    <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"
                        stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                        <path d="M4 12 20 4l-5 16-3.5-6.5z"></path>
                        <path d="M11.5 13.5 20 4"></path>
                    </svg>
                </button>
            </form>
            <div class="lock" hidden=move || field.get().has_input()>
                <span class="li">
                    <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"
                        stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                        <rect x="5" y="10.5" width="14" height="9.5" rx="2"></rect>
                        <path d="M8.5 10.5V8a3.5 3.5 0 0 1 7 0v2.5"></path>
                    </svg>
                </span>
                <p>{move || field_text(lang.get(), field.get()).filter(|_| !field.get().has_input())}</p>
                <button class="btn small primary" type="button" on:click=sign_in
                    hidden=move || field.get() != Field::Guest>
                    {move || t(lang.get(), "chat-guest-sign-in")}
                </button>
                <button class="btn small primary" type="button"
                    on:click=move |_| on_lessons.run(())
                    hidden=move || !matches!(field.get(), Field::Wait(m) if m.needs_lesson())>
                    {move || t(lang.get(), "backpack-open-lessons")}
                </button>
            </div>
        </section>
        <button class="gb chat-btn" type="button" hidden=is_open
            aria-keyshortcuts="Enter"
            aria-label=move || match unread() {
                0 => t(lang.get(), "chat-open"),
                n => t_with(lang.get(), "chat-open-unread", &[("count", i64::from(n))]),
            }
            on:click=move |_| {
                set_open(true);
                if wide.get_untracked() {
                    focus_field();
                }
            }>
            <ChatIcon />
            <span class="lbl">{move || t(lang.get(), "chat-button")}</span>
            <kbd aria-hidden="true">"Enter"</kbd>
            {move || badge(unread()).map(|n| view! { <b class="badge" aria-hidden="true">{n}</b> })}
        </button>
    }
}

/// The box of the chat line holding the pressed "⋯" button, on screen.
fn line_anchor(e: &ev::MouseEvent) -> Anchor {
    let line = e
        .current_target()
        .and_then(|t| t.dyn_into::<web_sys::Element>().ok())
        .and_then(|button| button.parent_element());
    line.map_or(Anchor::default(), |li| {
        let r = li.get_bounding_client_rect();
        Anchor {
            x: r.left(),
            y: r.top(),
            w: r.width(),
            h: r.height(),
        }
    })
}

/// A speech balloon with two lines: the chat icon.
#[component]
fn ChatIcon() -> impl IntoView {
    view! {
        <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"
            stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
            <path d="M4 5h16v11H10l-4 3.5V16H4z"></path>
            <path d="M8 9.5h8M8 12.5h5"></path>
        </svg>
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::chat_log::Missing;

    #[test]
    fn room_texts_in_both_languages() {
        assert_eq!(title_text(Lang::Pt, RoomKind::Plaza), "Chat da praça");
        assert_eq!(
            title_text(Lang::En, RoomKind::StudyRoom),
            "Rust Academy chat"
        );
        assert_eq!(
            t_text(
                Lang::Pt,
                room_keys(RoomKind::StudyRoom).joined,
                &[("name", "Malu")]
            ),
            "Malu chegou na sala"
        );
        assert_eq!(
            t(Lang::En, room_keys(RoomKind::Plaza).input),
            "Message to the plaza"
        );
        assert_eq!(t(Lang::Pt, lang_chip_key(Lang::En)), "EN");
    }

    /// The lock row of every chat access the server can send (M3 Task
    /// 13): the M2 wait, the missing chapter, and both, in PT and EN.
    #[test]
    fn wait_text_for_each_access() {
        use lambdaria_shared::chat::ChatAccess;

        let now = 1_000_000;
        let later = now + 23 * 3600 - 10;
        let text = |access: ChatAccess, lang: Lang| {
            let mut gate = Gate::default();
            gate.on_access(access);
            let field = gate.field(now);
            (field, field_text(lang, field))
        };
        let hours = ChatAccess::NewAccount {
            opens_at: later,
            needs_lesson: false,
        };
        let both = ChatAccess::NewAccount {
            opens_at: later,
            needs_lesson: true,
        };
        // The wait is over by the clock, but no chapter yet.
        let lesson_late = ChatAccess::NewAccount {
            opens_at: now - 1,
            needs_lesson: true,
        };
        let cases = [
            (
                hours,
                Field::Wait(Missing::Hours(23)),
                "Seu chat público abre em 23\u{a0}h.",
                "Your public chat opens in 23\u{a0}h.",
            ),
            (
                ChatAccess::NeedsLesson,
                Field::Wait(Missing::Lesson),
                "Seu chat público abre quando você concluir seu primeiro capítulo.",
                "Your public chat opens once you finish your first chapter.",
            ),
            (
                lesson_late,
                Field::Wait(Missing::Lesson),
                "Seu chat público abre quando você concluir seu primeiro capítulo.",
                "Your public chat opens once you finish your first chapter.",
            ),
            (
                both,
                Field::Wait(Missing::Both(23)),
                "Seu chat público abre quando passarem 23\u{a0}h e você concluir seu primeiro capítulo.",
                "Your public chat opens once 23\u{a0}h have passed and you finish your first chapter.",
            ),
        ];
        for (access, field, pt, en) in cases {
            assert_eq!(text(access, Lang::Pt), (field, Some(pt.to_string())));
            assert_eq!(text(access, Lang::En), (field, Some(en.to_string())));
            assert!(!field.has_input(), "{access:?} locks the field");
        }
        // Only the variants with a chapter offer "Open lessons".
        assert!(!Missing::Hours(1).needs_lesson());
        assert!(Missing::Lesson.needs_lesson() && Missing::Both(1).needs_lesson());
        // Open and guest are as before.
        assert_eq!(text(ChatAccess::Open, Lang::Pt), (Field::Write, None));
        assert_eq!(text(ChatAccess::Guest, Lang::En).0, Field::Guest);
    }

    #[test]
    fn field_texts_fill_their_numbers() {
        assert_eq!(field_text(Lang::Pt, Field::Write), None);
        assert_eq!(
            field_text(Lang::En, Field::SlowDown { seconds: 5 }).as_deref(),
            Some("Slow down! Wait 5 s to send another.")
        );
        assert_eq!(
            field_text(Lang::Pt, Field::Wait(Missing::Hours(23))).as_deref(),
            Some("Seu chat público abre em 23\u{a0}h.")
        );
        assert_eq!(
            field_text(Lang::En, Field::Invalid).as_deref(),
            Some("A message needs 1 to 200 characters.")
        );
        assert_eq!(
            field_text(Lang::Pt, Field::Guest).as_deref(),
            Some("Entre com GitHub para conversar. Como convidado, você só lê.")
        );
    }
}
