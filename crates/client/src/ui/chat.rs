//! The chat panel (M2 Task 15, redrawn in M4.6 Task 6) from the parts of
//! `ui/parts.rs`; `styles/chat.css` places it.
//!
//! - Desktop: a panel at the bottom left; collapsed, a button with a count
//!   of new lines, and Enter as its key.
//! - Phone: starts collapsed; open, a sheet at the bottom, the gesture
//!   buttons above it and the camera keeping the player in the part left
//!   free. With the on-screen keyboard up, the sheet shrinks and sits on the
//!   keyboard.
//!
//! What it shows comes from `chat_log.rs` and `chat_wait.rs` (plain Rust,
//! tested there); this file only draws it and wires the browser events.

use std::time::Duration;

use leptos::ev;
use leptos::html::{Input, Ol};
use leptos::prelude::*;
use wasm_bindgen::closure::Closure;
use wasm_bindgen::{JsCast, JsValue};
use web_sys::{HtmlElement, KeyboardEvent, js_sys};

use lambdaria_shared::chat::MAX_CHAT_CHARS;
use lambdaria_shared::protocol::{ClientMsg, Lang, PlayerId, RoomKind};

use crate::api::{api_base, github_start_url};
use crate::chat_log::{
    ChatLog, Field, Follow, Gate, Line, LineKind, WIDE_PX, badge, leaves_field, sheet_height,
};
use crate::chat_wait::{LocalTime, wait_text};
use crate::i18n::{t, t_text, t_with};
use crate::input::{KeyIntent, is_typing_target, world_key_intent};
use crate::net::SERVER_URL;
use crate::sanction::muted_text;
use crate::scene::leave_focus;
use crate::typing::TypingSender;
use crate::ui::icon::{Glyph, Icon};
use crate::ui::parts::{Badge, Button, ButtonKind, Chip, IconButton, Panel, Tooltip};
use crate::ui::report::Quoted;
use crate::ui::sanction::guest_text;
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
        RoomKind::Plaza | RoomKind::Island | RoomKind::Arena | RoomKind::DuelArena => RoomKeys {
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
        RoomKind::Plaza | RoomKind::Island | RoomKind::Arena | RoomKind::DuelArena => {
            t(lang, room_keys(room).title)
        }
        RoomKind::StudyRoom => {
            let name = t(lang, crate::app::minimap_title(room));
            t_text(lang, room_keys(room).title, &[("room", &name)])
        }
    }
}

/// The note or lock text for `field` in `lang`, or `None` with nothing
/// to say. Only translated texts: never a server's or an error's own.
/// A wait or a mute is put in words from `now` and the player's `clock`.
pub fn field_text(
    lang: Lang,
    field: Field,
    now: u64,
    clock: impl Fn(u64) -> LocalTime,
) -> Option<String> {
    match field {
        Field::Wait(missing) => return Some(wait_text(lang, missing, now, clock)),
        Field::Muted { until } => return Some(muted_text(lang, until, now, clock)),
        _ => {}
    }
    // Book ch. 6 (`Option` and `?`): no key, no text.
    let key = field.key()?;
    let number = |value: u64| i64::try_from(value).unwrap_or(i64::MAX);
    Some(match field {
        Field::Guest => guest_text(lang, key),
        Field::Write | Field::NotSent | Field::Muted { .. } | Field::Wait(_) => t(lang, key),
        Field::Invalid => t_with(lang, key, &[("max", number(MAX_CHAT_CHARS as u64))]),
        Field::SlowDown { seconds } => t_with(lang, key, &[("seconds", number(seconds))]),
    })
}

/// The mark beside the note or lock text; none with just the field.
fn foot_icon(field: Field) -> Option<Icon> {
    match field {
        Field::Write => None,
        Field::Invalid | Field::NotSent => Some(Icon::Warn),
        Field::SlowDown { .. } | Field::Wait(_) => Some(Icon::Hourglass),
        Field::Guest => Some(Icon::Lock),
        Field::Muted { .. } => Some(Icon::Mute),
    }
}

/// Whether the lock row has the "Study" button: only when a chapter is
/// missing, as the lessons do nothing for the hours.
fn offers_study(field: Field) -> bool {
    matches!(field, Field::Wait(missing) if missing.needs_lesson())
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

/// Now, in unix seconds, from the player's clock: the same `Date` that
/// [`local_time`] reads. Not `performance.now()`, which may stand still while
/// the computer sleeps: a wait read the next morning would still say
/// "tomorrow".
pub fn unix_now() -> u64 {
    (js_sys::Date::now() / 1000.0).max(0.0) as u64
}

/// What the player's own clock and calendar show at `at` (unix seconds).
pub fn local_time(at: u64) -> LocalTime {
    let date = js_sys::Date::new(&JsValue::from_f64(at as f64 * 1000.0));
    // The casts are safe: the browser counts months from 0 to 11, and none of
    // these passes the size of its type.
    LocalTime {
        date: (
            date.get_full_year() as u16,
            date.get_month() as u8 + 1,
            date.get_date() as u8,
        ),
        hour: date.get_hours() as u8,
        minute: date.get_minutes() as u8,
    }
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
    let size = |v: Result<JsValue, _>| v.ok().and_then(|v| v.as_f64());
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

/// The chat field's `id`.
const FIELD_ID: &str = "chat-in";

/// Whether the player is writing in the chat: its field has the focus.
pub fn has_focus() -> bool {
    document()
        .active_element()
        .is_some_and(|el| el.id() == FIELD_ID)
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
    /// The player asked for the chat: what would hide it goes away.
    on_ask: Callback<()>,
    layout: RwSignal<SheetLayout>,
    /// A line's "⋯" was pressed: open its menu (M2 Task 17).
    on_menu: Callback<MenuLine>,
    /// The line whose menu is open, marked in the list.
    selected: Signal<Option<u64>>,
    /// "Study" in a new account's lock row (M3 Task 18).
    on_lessons: Callback<()>,
    /// A panel over the game takes the keys (the boss battle): Enter is
    /// its own, not the chat's.
    keys_taken: Signal<bool>,
    /// Whether you stand in front of a master (M4 Task 13): Enter then
    /// opens the master's dialogue (`scene.rs`), not the chat.
    master_near: Callback<(), bool>,
    /// "Sign in" in a guest's lock row.
    on_sign_in: Callback<()>,
    /// The reason of your mute is known: the lock row has "See why".
    #[prop(into)]
    why: Signal<bool>,
    on_why: Callback<()>,
    /// Set to whether a text waits in the field: loading the page again
    /// would lose it.
    unsent: RwSignal<bool>,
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
    // The text under the list. It follows the clock too, so a wait changes
    // from "tomorrow" to "today" at midnight by itself.
    let foot_text = Memo::new(move |_| field_text(lang.get(), field.get(), now.get(), local_time));
    // The note over the field, if any: its number (`Gate::notes`) and mark.
    let note = Memo::new(move |_| {
        let field = field.get();
        let icon = foot_icon(field).filter(|_| field.has_input())?;
        Some((gate.with(Gate::notes), icon))
    });
    let draft = RwSignal::new(String::new());
    // A memo, so the page hears only when the answer changes, not each key.
    let waits = Memo::new(move |_| draft.with(|text| !text.trim().is_empty()));
    Effect::new(move |_| unsent.set(waits.get()));
    on_cleanup(move || unsent.set(false));
    let focus_field = move || {
        // After the panel is shown, so the field can take the focus. `try_`:
        // the chat may be gone before that frame, and its nodes with it.
        request_animation_frame(move || {
            if let Some(field) = input.try_get_untracked().flatten() {
                let _ = field.focus();
            }
        });
    };
    // The gate counts your messages that have no answer yet: the ones the
    // room heard come through the log.
    Effect::new(move |_| {
        log.track();
        // Nothing on the screen follows either, so nobody is woken.
        if let Some(answers) = log.try_update_untracked(ChatLog::take_answers) {
            gate.update_untracked(|g| g.on_answers(answers));
        }
    });
    // A message the server refused goes back into the field, unless the
    // player already typed something new.
    Effect::new(move |_| {
        // Runs again whenever the gate changes; taking the text does not
        // wake it again (`update_untracked`).
        gate.track();
        let mut back = None;
        draft.with_untracked(|d| gate.update_untracked(|g| back = g.take_restore(d)));
        if let Some(back) = back {
            draft.set(back.text);
            // Sending left the field: come back, to try again.
            if back.focus && wide.get_untracked() {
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
    // Every way in: a chat the player asks for is always seen.
    let ask = move || {
        on_ask.run(());
        set_open(true);
    };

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
                ask();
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

    // Which state the foot is in (the field, "invalid", a wait, ...) without
    // its numbers: `discriminant` says only which variant a value is. A
    // `Memo` only wakes its readers when the value really changes, so the
    // slow-down countdown ticking each second does not re-scroll.
    let foot_kind = Memo::new(move |_| std::mem::discriminant(&field.get()));
    // Not so a wait: its text can take one line more ("tomorrow").
    let wait_text = Memo::new(move |_| foot_text.get().filter(|_| !field.get().has_input()));

    // New lines scroll the list to the bottom, and so does anything that
    // makes the list shorter (a note appearing, the phone sheet or the
    // keyboard resizing), so the newest line never hides behind the note;
    // but only while the player is at the bottom (`Follow`): scrolled up
    // to read, the list stays put.
    let follow = RwSignal::new(Follow::default());
    let on_scroll = move |_| {
        if let Some(list) = list.get_untracked() {
            follow.update(|f| {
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
        let _ = foot_kind.get();
        wait_text.with(|_| ());
        let _ = layout.get();
        request_animation_frame(move || {
            if let Some(list) = list.try_get_untracked().flatten()
                && follow.try_get_untracked().is_some_and(|f| f.sticks())
            {
                list.set_scroll_top(list.scroll_height());
                // The browser stops at the end: where it really is.
                follow.update(|f| f.placed(f64::from(list.scroll_top())));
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

    let lines = move || log.with(|l| l.lines().cloned().collect::<Vec<_>>());
    let unread = Memo::new(move |_| log.with(ChatLog::unread));
    let sheet_style = move || {
        let l = layout.get();
        (!wide.get() && l.sheet > 0.0)
            .then(|| format!("height:{}px;bottom:{}px", l.sheet, l.keyboard))
    };
    let tr = move |key: &'static str| Signal::derive(move || t(lang.get(), key));
    // Pressing the box beside the text, on the λ too, goes to the field, as
    // in any text field.
    let to_field = move |e: ev::MouseEvent| {
        if let Some(field) = input.get_untracked()
            && e.target().as_ref() != Some(field.as_ref())
        {
            // Else the browser takes the focus away again.
            e.prevent_default();
            let _ = field.focus();
        }
    };

    view! {
        <section class="chat" hidden=move || !is_open() style=sheet_style
            aria-labelledby="chat-title">
            <Panel>
                <div class="ui-head">
                    <Glyph icon=Icon::Chat />
                    <h2 id="chat-title" class="ui-title">
                        {move || title_text(lang.get(), room())}
                    </h2>
                    <Chip attr:title=move || t(lang.get(), "chat-room-language")>
                        {move || {
                            let lang_now = lang.get();
                            let room_lang = log.with(ChatLog::room_lang).unwrap_or(lang_now);
                            t(lang_now, lang_chip_key(room_lang))
                        }}
                    </Chip>
                    <IconButton icon=Icon::Down label=tr("chat-collapse")
                        on_press=Callback::new(move |()| set_open(false)) />
                </div>
                <ol class="chat-list" class:follows=move || follow.get().sticks() node_ref=list
                    aria-live="polite" on:scroll=on_scroll>
                    <For each=lines key=|line| line.key let:line>
                        {line_view(lang, line, room, selected, on_menu)}
                    </For>
                </ol>
                <div class="chat-foot">
                    // The live region stays on the page and each note comes in
                    // as a new element, also when it says the same as the last
                    // one: a region that does not change is not read aloud.
                    <div role="status">
                        <For each=move || note.get() key=|note| *note let((_, icon))>
                            <p class="note" class:bad=icon == Icon::Warn>
                                <Glyph icon=icon />
                                <span>{move || foot_text.get()}</span>
                            </p>
                        </For>
                    </div>
                    <form autocomplete="off" hidden=move || !field.get().has_input()
                        on:submit=submit>
                        <div class="ui-input" on:mousedown=to_field>
                            <input
                                id=FIELD_ID
                                node_ref=input
                                // The browser counts UTF-16 units, the server counts chars; a
                                // char is at most 2 units, so every accepted message fits.
                                maxlength=MAX_CHAT_CHARS * 2
                                enterkeyhint="send"
                                aria-label=move || t(lang.get(), room_keys(room()).input)
                                aria-invalid=move || {
                                    (field.get() == Field::Invalid).then_some("true")
                                }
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
                        </div>
                        <Tooltip text=tr("chat-send")>
                            // Not an `IconButton`: this one submits the form.
                            <button class="ui-btn ui-square ui-main" type="submit"
                                disabled=move || !field.get().can_send()
                                aria-label=tr("chat-send")>
                                <Glyph icon=Icon::Send />
                            </button>
                        </Tooltip>
                    </form>
                    <div class="lock" hidden=move || field.get().has_input()>
                        {move || foot_icon(field.get()).map(|icon| view! { <Glyph icon=icon /> })}
                        <p>{move || foot_text.get().filter(|_| !field.get().has_input())}</p>
                        {move || {
                            (field.get() == Field::Guest).then(|| view! {
                                <Button label=Signal::derive(move || {
                                        guest_text(lang.get(), "chat-guest-sign-in")
                                    }) kind=ButtonKind::Main
                                    on_press=on_sign_in />
                            })
                        }}
                        {move || {
                            let muted = matches!(field.get(), Field::Muted { .. });
                            (muted && why.get()).then(|| view! {
                                <Button label=tr("sanction-why") on_press=on_why />
                            })
                        }}
                        {move || {
                            offers_study(field.get()).then(|| view! {
                                <Button label=tr("chat-new-account-study") icon=Icon::Book
                                    kind=ButtonKind::Main on_press=on_lessons />
                            })
                        }}
                    </div>
                </div>
            </Panel>
        </section>
        // There too while a card hides the open panel, with what is unread.
        <div class="chat-btn" hidden=move || log.with(ChatLog::is_seen)>
            <Button label=tr("chat-button") icon=Icon::Chat shortcut="Enter"
                name=Signal::derive(move || Some(match unread.get() {
                    0 => t(lang.get(), "chat-open"),
                    n => t_with(lang.get(), "chat-open-unread", &[("count", i64::from(n))]),
                }))
                on_press=Callback::new(move |()| {
                    ask();
                    if wide.get_untracked() {
                        focus_field();
                    }
                })>
                // A phone has no width to spare beside Wave: the count goes
                // on the button's corner, as on the Backpack.
                {move || badge(unread.get()).map(|n| if wide.get() {
                    view! { <Chip>{n}</Chip> }.into_any()
                } else {
                    view! { <Badge>{n}</Badge> }.into_any()
                })}
            </Button>
        </div>
    }
}

/// One line of the list: what someone said, with its "⋯" button unless it is
/// yours, or that someone arrived.
fn line_view(
    lang: RwSignal<Lang>,
    line: Line,
    room: impl Fn() -> RoomKind + Copy + Send + 'static,
    selected: Signal<Option<u64>>,
    on_menu: Callback<MenuLine>,
) -> AnyView {
    let (key, id) = (line.key, line.from);
    let (name, text, mine, msg, at) = match line.kind {
        LineKind::Arrived { name } => {
            let arrived = move || t_text(lang.get(), room_keys(room()).joined, &[("name", &name)]);
            return view! { <li class="msg sys">{arrived}</li> }.into_any();
        }
        LineKind::Said {
            msg,
            name,
            text,
            mine,
            at,
        } => (name, text, mine, msg, at),
    };
    // Your own lines have no menu.
    let more = (!mine).then(|| {
        let quote = Quoted {
            msg,
            text: text.clone(),
            at,
        };
        let name = name.clone();
        let label = name.clone();
        view! {
            <button class="more" type="button"
                aria-label=move || t_text(lang.get(), "chat-message-actions", &[("name", &label)])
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
                <svg viewBox="0 0 10 2" fill="currentColor" aria-hidden="true">
                    <path d="M0 0h2v2H0zM4 0h2v2H4zM8 0h2v2H8z"></path>
                </svg>
            </button>
        }
    });
    view! {
        <li class="msg" class:me=mine data-from=id.0
            class:sel=move || selected.get() == Some(key)>
            <b class=name_class(id)>{name}</b><span>{text}</span>{more}
        </li>
    }
    .into_any()
}

/// The class with the colour of a player's name. The same player keeps it
/// while they are in the room.
fn name_class(id: PlayerId) -> &'static str {
    match id.0 % 4 {
        0 => "n1",
        1 => "n2",
        2 => "n3",
        _ => "n4",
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::chat_log::Missing;
    use crate::css;

    #[test]
    fn room_texts_in_both_languages() {
        assert_eq!(title_text(Lang::Pt, RoomKind::Plaza), "Conversa da praça");
        assert_eq!(title_text(Lang::En, RoomKind::Plaza), "Plaza chat");
        assert_eq!(
            title_text(Lang::Pt, RoomKind::StudyRoom),
            "Conversa da Academia Rust"
        );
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

    /// A clock where every instant is 9:15 of the day it falls on, counted
    /// from 1 December 2026.
    fn clock(at: u64) -> LocalTime {
        LocalTime {
            date: (2026, 12, 1 + (at / 86_400) as u8),
            hour: 9,
            minute: 15,
        }
    }

    /// The lock row of every chat access the server can send (M3 Task
    /// 13): the M2 wait, the missing chapter, and both, in PT and EN.
    #[test]
    fn wait_text_for_each_access() {
        use lambdaria_shared::chat::ChatAccess;

        let now = 1_000_000;
        let opens_at = now + 23 * 3600 - 10;
        let text = |access: ChatAccess, lang: Lang| {
            let mut gate = Gate::default();
            gate.on_access(access);
            let field = gate.field(now);
            (field, field_text(lang, field, now, clock))
        };
        let time = ChatAccess::NewAccount {
            opens_at,
            needs_lesson: false,
        };
        let both = ChatAccess::NewAccount {
            opens_at,
            needs_lesson: true,
        };
        // The wait is over by the clock, but no chapter yet.
        let lesson_late = ChatAccess::NewAccount {
            opens_at: now - 1,
            needs_lesson: true,
        };
        let cases = [
            (
                time,
                Field::Wait(Missing::Time { opens_at }),
                "Você poderá escrever aqui amanhã às 9:15.",
                "You can write here tomorrow at 9:15.",
            ),
            (
                ChatAccess::NeedsLesson,
                Field::Wait(Missing::Lesson),
                "Você poderá escrever aqui depois do 1º capítulo.",
                "You can write here after your 1st chapter.",
            ),
            (
                lesson_late,
                Field::Wait(Missing::Lesson),
                "Você poderá escrever aqui depois do 1º capítulo.",
                "You can write here after your 1st chapter.",
            ),
            (
                both,
                Field::Wait(Missing::Both { opens_at }),
                "Você poderá escrever aqui amanhã às 9:15, depois do 1º capítulo.",
                "You can write here tomorrow at 9:15, after your 1st chapter.",
            ),
        ];
        for (access, field, pt, en) in cases {
            assert_eq!(text(access, Lang::Pt), (field, Some(pt.to_string())));
            assert_eq!(text(access, Lang::En), (field, Some(en.to_string())));
            assert!(!field.has_input(), "{access:?} locks the field");
        }
        // Open and guest are as before.
        assert_eq!(text(ChatAccess::Open, Lang::Pt), (Field::Write, None));
        assert_eq!(text(ChatAccess::Guest, Lang::En).0, Field::Guest);
    }

    #[test]
    fn study_button_only_when_a_chapter_is_missing() {
        let opens_at = 60;
        assert!(offers_study(Field::Wait(Missing::Lesson)));
        assert!(offers_study(Field::Wait(Missing::Both { opens_at })));
        for field in [
            Field::Wait(Missing::Time { opens_at }),
            Field::Write,
            Field::Invalid,
            Field::NotSent,
            Field::SlowDown { seconds: 5 },
            Field::Guest,
            Field::Muted { until: 60 },
        ] {
            assert!(!offers_study(field), "{field:?}");
        }
    }

    #[test]
    fn field_texts_fill_their_numbers() {
        let text = |lang, field| field_text(lang, field, 0, clock);
        assert_eq!(text(Lang::Pt, Field::Write), None);
        let muted = Field::Muted { until: 60 };
        assert_eq!(
            text(Lang::Pt, muted).as_deref(),
            Some("Sua conversa está pausada até 01/12 às 9:15.")
        );
        assert_eq!(foot_icon(muted), Some(Icon::Mute));
        assert_eq!(
            text(Lang::En, Field::SlowDown { seconds: 5 }).as_deref(),
            Some("Slow down! Wait 5 s to send another.")
        );
        let today = Field::Wait(Missing::Time { opens_at: 60 });
        assert_eq!(
            text(Lang::Pt, today).as_deref(),
            Some("Você poderá escrever aqui hoje às 9:15.")
        );
        assert_eq!(
            text(Lang::En, Field::Invalid).as_deref(),
            Some("A message needs 1 to 200 characters.")
        );
        assert_eq!(
            text(Lang::En, Field::NotSent).as_deref(),
            Some("Your message was not sent. Try again.")
        );
        assert_eq!(
            text(Lang::Pt, Field::NotSent).as_deref(),
            Some("Sua mensagem não foi enviada. Tente de novo.")
        );
        assert_eq!(foot_icon(Field::NotSent), Some(Icon::Warn));
        assert_eq!(
            text(Lang::Pt, Field::Guest).as_deref(),
            Some("Entre com GitHub para conversar. Como convidado, você só lê.")
        );
    }

    #[test]
    fn four_players_in_a_row_have_four_name_colours() {
        let classes = [4, 5, 6, 7].map(|id| name_class(PlayerId(id)));
        assert_eq!(classes, ["n1", "n2", "n3", "n4"]);
        assert_eq!(name_class(PlayerId(8)), "n1");
    }

    /// While the list follows, the browser may not hold its place when the
    /// oldest line goes. For who scrolled up, it must.
    #[test]
    fn only_a_list_that_follows_gives_up_the_browsers_anchor() {
        let chat = css::rules(&css::read("styles/chat.css"));
        let anchor = |selector| css::value(&chat, "", selector, "overflow-anchor");
        assert_eq!(anchor(".chat-list.follows"), Some("none"));
        assert_eq!(anchor(".chat-list"), None);
    }
}
