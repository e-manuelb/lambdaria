//! The parts every screen is built from (M4.6 Task 4): panels, buttons,
//! tabs, fields and the rest of the approved reference, drawn by
//! `styles/parts.css` in the colours of the theme. `?uiSheet` (debug
//! builds) shows them all, in every state.
//!
//! The battle, the editor and the questions write their HTML as text. They
//! use the same `ui-` classes, and `icon::svg` for the icons.
//!
//! Every class here starts with `ui-`, which no older style uses, so a
//! screen changes only when it takes these parts.

// Book ch. 17 (which type owns the state): a part never keeps what the
// screen knows (which tab is open, whether a box is ticked). The caller owns
// the signal, the part reads it and says what the player did through a
// callback, and the caller decides what that means.

use std::sync::OnceLock;
use std::sync::atomic::{AtomicU32, Ordering};

use leptos::ev;
use leptos::html;
use leptos::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::HtmlElement;

use crate::ui::icon::{Glyph, Icon};

/// A number no other part on the page has, for the ids that tie two
/// elements together (a tab and its panel, a field and its error).
fn next_id() -> u32 {
    // Book ch. 16 (shared state): a `static` is one value for the whole
    // program, and an atomic one can change without `unsafe`.
    static NEXT: AtomicU32 = AtomicU32::new(0);
    NEXT.fetch_add(1, Ordering::Relaxed)
}

/// How the ids of the page's own parts start.
pub const PAGE_IDS: &str = "ui";

static ID_PREFIX: OnceLock<&str> = OnceLock::new();

/// Says how the ids of this program's parts start. Two programs on one page
/// each count from zero, so each needs a start of its own, or a field of one
/// would be tied to the label of the other. It counts once, before anything
/// is drawn.
pub fn set_id_prefix(prefix: &'static str) {
    // Book ch. 9 (ignoring a `Result`): `set` refuses a second start, and the
    // first one stays, as parts may already be on the page with it.
    let _ = ID_PREFIX.set(prefix);
}

/// How the ids start: the page's way when nobody said, as in the tests.
fn id_prefix() -> &'static str {
    ID_PREFIX.get().copied().unwrap_or(PAGE_IDS)
}

/// The id of tab `n` of the row `set`.
fn tab_id(prefix: &str, set: u32, n: usize) -> String {
    format!("{prefix}-tab-{set}-{n}")
}

/// The id of what the row `set` shows.
fn tabpanel_id(prefix: &str, set: u32) -> String {
    format!("{prefix}-tabpanel-{set}")
}

/// The id of the field `n`, and the one of its error.
fn field_ids(prefix: &str, n: u32) -> (String, String) {
    (
        format!("{prefix}-field-{n}"),
        format!("{prefix}-field-{n}-error"),
    )
}

/// A panel with stepped corners. Its outline and its background are layers
/// behind the content, so nothing cuts the shadow or a focus ring inside.
///
/// For a dialog, add the role on the caller's side:
/// `<Panel attr:role="dialog" attr:aria-labelledby="...">`.
#[component]
pub fn Panel(children: Children) -> impl IntoView {
    view! { <div class="ui-panel">{children()}</div> }
}

/// A panel for the bottom of a phone, with the small handle on top. Where
/// it sits is up to the screen. The handle only decorates: the way out is
/// the close button.
#[component]
pub fn Sheet(children: Children) -> impl IntoView {
    view! {
        <div class="ui-panel ui-sheet">
            <span class="ui-handle" aria-hidden="true"></span>
            {children()}
        </div>
    }
}

/// The top of a panel or sheet: icon, title and the close button. `id` goes
/// on the title, for the `aria-labelledby` of a dialog. What `children`
/// gives (a language chip, a counter) stands before the button.
#[component]
pub fn TitleBar(
    #[prop(into)] title: Signal<String>,
    #[prop(optional, into)] icon: Option<Signal<Icon>>,
    #[prop(optional)] id: Option<&'static str>,
    #[prop(into)] close_label: Signal<String>,
    on_close: Callback<()>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    view! {
        <div class="ui-head">
            {icon.map(|icon| view! { <Glyph icon=icon /> })}
            <h2 class="ui-title" id=id>{move || title.get()}</h2>
            {children.map(|children| children())}
            <IconButton icon=Icon::Close label=close_label on_press=on_close />
        </div>
    }
}

/// The three blocks that light up while something loads. A text or
/// `aria-busy` beside them says so to screen readers.
#[component]
pub(super) fn Loading() -> impl IntoView {
    view! { <span class="ui-load" aria-hidden="true"><i></i><i></i><i></i></span> }
}

/// What a button is for.
// Book ch. 6 (enums): exactly one of these at a time, where two booleans
// (`main`, `danger`) could both be true.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum ButtonKind {
    #[default]
    Secondary,
    /// The one thing the screen wants done.
    Main,
    /// Deletes, blocks or reports.
    Danger,
}

impl ButtonKind {
    fn class(self) -> &'static str {
        match self {
            ButtonKind::Secondary => "",
            ButtonKind::Main => " ui-main",
            ButtonKind::Danger => " ui-danger",
        }
    }
}

/// Where a button's tooltip opens. A button near the edge of the window
/// picks a side with room.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum TipSide {
    #[default]
    Above,
    Below,
    Left,
    Right,
}

impl TipSide {
    fn class(self) -> &'static str {
        match self {
            TipSide::Above => "ui-tip ui-above",
            TipSide::Below => "ui-tip ui-below",
            TipSide::Left => "ui-tip ui-left",
            TipSide::Right => "ui-tip ui-right",
        }
    }
}

/// What a tooltip says: the button's name and its shortcut key.
fn tip_text(label: &str, shortcut: Option<&str>) -> String {
    match shortcut {
        Some(key) => format!("{label} ({key})"),
        None => label.to_string(),
    }
}

/// Where the pointer, or the keyboard, is to a button with a tooltip.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
enum Reach {
    #[default]
    Away,
    On,
    /// Still on the button, but Esc closed the tooltip: it takes leaving
    /// and coming back to see it again.
    Closed,
}

/// The pointer and the keyboard on a button with a tooltip.
// Book ch. 5 (structs): each keeps its own `Reach`, so a mouse passing over
// a button with the focus does not undo the Esc that closed its tooltip.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
struct TipState {
    pointer: Reach,
    focus: Reach,
}

impl TipState {
    fn close(&mut self) {
        for reach in [&mut self.pointer, &mut self.focus] {
            if *reach == Reach::On {
                *reach = Reach::Closed;
            }
        }
    }

    /// Whether the tooltip stays away. When neither has closed it, the style
    /// sheet decides (the focus counts only from the keyboard).
    fn quiet(self) -> bool {
        let both = [self.pointer, self.focus];
        both.contains(&Reach::Closed) && !both.contains(&Reach::On)
    }
}

/// How to undo something a part did outside itself.
type Undo = Box<dyn FnOnce() + Send + Sync>;

/// Something a part did outside itself (a listener on the window), undone
/// when another takes its place or when the part leaves the page.
#[derive(Clone, Copy)]
struct Held(StoredValue<Option<Undo>>);

impl Held {
    fn new() -> Held {
        let held = Held(StoredValue::new(None));
        // The button can leave the page under the pointer: no `mouseleave`
        // then, and only this takes the listener away.
        on_cleanup(move || held.release());
        held
    }

    fn hold(self, undo: impl FnOnce() + Send + Sync + 'static) {
        self.release();
        self.0.set_value(Some(Box::new(undo)));
    }

    fn release(self) {
        // Book ch. 6 (Option): `take` leaves `None` behind, so nothing is
        // undone twice.
        if let Some(undo) = self.0.try_update_value(Option::take).flatten() {
            undo();
        }
    }
}

/// A line that shows while the pointer or the keyboard is on `children`. It
/// is for the eye only: a screen reader already has the button's name and
/// `aria-keyshortcuts`, and would read the same words twice.
///
/// Esc puts it away without moving the focus; it may be over something the
/// player wants to read (`TipState`).
#[component]
pub fn Tooltip(
    #[prop(into)] text: Signal<String>,
    #[prop(optional)] side: TipSide,
    children: Children,
) -> impl IntoView {
    let state = RwSignal::new(TipState::default());
    let close = move |e: &ev::KeyboardEvent| {
        if e.key() == "Escape" {
            state.update(TipState::close);
        }
    };
    // With the focus elsewhere the key never passes through this element, so
    // the window listens too, but only while the pointer is here.
    let on_window = Held::new();
    let listen = move || {
        let listener = window_event_listener(ev::keydown, move |e| close(&e));
        on_window.hold(move || listener.remove());
    };
    view! {
        <span
            class="ui-tipped"
            class:ui-quiet=move || state.get().quiet()
            on:keydown=move |e| close(&e)
            on:focusin=move |_| state.update(|s| s.focus = Reach::On)
            on:focusout=move |_| state.update(|s| s.focus = Reach::Away)
            on:mouseenter=move |_| {
                listen();
                state.update(|s| s.pointer = Reach::On);
            }
            on:mouseleave=move |_| {
                on_window.release();
                state.update(|s| s.pointer = Reach::Away);
            }
        >
            {children()}
            <span class=side.class() aria-hidden="true">{move || text.get()}</span>
        </span>
    }
}

/// A button with a text and, if it has one, an icon.
///
/// - `busy` shows the loading blocks over the text and drops the presses,
///   but keeps the focus and the name, which `disabled` would not.
/// - `off` is `disabled` for a button that may have the focus just then: it
///   looks the same and drops the presses, but the focus stays.
/// - `pressed` is for a button that stays down (a gesture, a filter).
/// - `shortcut` goes to the tooltip and `aria-keyshortcuts`, never on the
///   button. The key itself is handled by the screen.
/// - `popup` is for a button that opens a window: whether it is open.
/// - `name` replaces the text for screen readers, when it says less than the
///   button shows (a badge); it starts with the same words.
/// - `stacked` puts the icon over the text on a phone.
/// - `children` goes over the button: a `Badge`, a `DrainBar`.
#[component]
pub fn Button(
    #[prop(into)] label: Signal<String>,
    on_press: Callback<()>,
    #[prop(optional)] kind: ButtonKind,
    #[prop(optional)] icon: Option<Icon>,
    #[prop(optional, into)] disabled: Signal<bool>,
    #[prop(optional, into)] busy: Signal<bool>,
    #[prop(optional, into)] off: Signal<bool>,
    #[prop(optional, into)] pressed: MaybeProp<bool>,
    #[prop(optional)] shortcut: Option<&'static str>,
    #[prop(optional)] tip: TipSide,
    #[prop(optional, into)] popup: MaybeProp<bool>,
    #[prop(optional, into)] name: MaybeProp<String>,
    #[prop(optional)] stacked: bool,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let shape = if stacked { " ui-stacked" } else { "" };
    let inside = view! {
        {icon.map(|icon| view! { <Glyph icon=icon /> })}
        <span>{move || label.get()}</span>
        {children.map(|children| children())}
    };
    let button = view! {
        <RawButton class=format!("ui-btn{}{shape}", kind.class()) on_press disabled busy off
            pressed shortcut popup name>
            {inside}
        </RawButton>
    };
    // Without a shortcut the tooltip would only repeat the text.
    match shortcut {
        Some(key) => view! {
            <Tooltip text=Signal::derive(move || tip_text(&label.get(), Some(key))) side=tip>
                {button}
            </Tooltip>
        }
        .into_any(),
        None => button.into_any(),
    }
}

/// A square button with only an icon. `label` is its name for screen
/// readers and in the tooltip, so it cannot be left out. `expanded` is for a
/// button that shows and hides a part of the page: whether that is shown.
#[component]
pub fn IconButton(
    icon: Icon,
    #[prop(into)] label: Signal<String>,
    on_press: Callback<()>,
    #[prop(optional)] kind: ButtonKind,
    #[prop(optional, into)] disabled: Signal<bool>,
    #[prop(optional, into)] busy: Signal<bool>,
    #[prop(optional, into)] pressed: MaybeProp<bool>,
    #[prop(optional, into)] expanded: MaybeProp<bool>,
    #[prop(optional)] shortcut: Option<&'static str>,
    #[prop(optional)] tip: TipSide,
) -> impl IntoView {
    view! {
        <Tooltip text=Signal::derive(move || tip_text(&label.get(), shortcut)) side=tip>
            <RawButton class=format!("ui-btn ui-square{}", kind.class()) on_press disabled busy
                pressed expanded shortcut name=label>
                <Glyph icon=icon />
            </RawButton>
        </Tooltip>
    }
}

/// A small count on a button's corner. It is for the eye: the button's
/// `name` says what is counted.
#[component]
pub fn Badge(children: Children) -> impl IntoView {
    view! { <b class="ui-badge" aria-hidden="true">{children()}</b> }
}

/// The time left of what a button started, along its bottom: `left` goes
/// from 100 to 0. It is for the eye: `aria-pressed` says it goes on.
#[component]
pub fn DrainBar(#[prop(into)] left: Signal<u8>) -> impl IntoView {
    let width = move || format!("scaleX({:.2})", f64::from(left.get()) / 100.0);
    view! { <i class="ui-drain" aria-hidden="true" style:transform=width></i> }
}

/// A press on a button: a busy one drops it, as it is still doing the last,
/// and so does one that is `off`.
fn press(dropped: Signal<bool>, on_press: Callback<()>) {
    if !dropped.get_untracked() {
        on_press.run(());
    }
}

/// What both buttons share: the element, its states and the press.
#[component]
fn RawButton(
    class: String,
    on_press: Callback<()>,
    disabled: Signal<bool>,
    busy: Signal<bool>,
    #[prop(optional)] off: Signal<bool>,
    pressed: MaybeProp<bool>,
    shortcut: Option<&'static str>,
    #[prop(optional, into)] popup: MaybeProp<bool>,
    #[prop(optional, into)] expanded: MaybeProp<bool>,
    #[prop(optional, into)] name: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let dropped = Signal::derive(move || busy.get() || off.get());
    view! {
        <button
            type="button"
            class=class
            disabled=disabled
            aria-label=move || name.get()
            aria-busy=move || busy.get().then_some("true")
            aria-disabled=move || dropped.get().then_some("true")
            aria-pressed=move || pressed.get().map(|on| on.to_string())
            aria-haspopup=move || popup.get().map(|_| "dialog")
            aria-expanded=move || popup.get().or(expanded.get()).map(|open| open.to_string())
            aria-keyshortcuts=shortcut
            on:click=move |_| press(dropped, on_press)
        >
            {children()}
            {move || busy.get().then(|| view! { <Loading /> })}
        </button>
    }
}

/// The tab a key goes to, from tab number `at` of `count`: Left and Right
/// step and wrap around, Home and End jump. `None` for any other key, and
/// when there is no tab at all.
fn tab_key(key: &str, at: usize, count: usize) -> Option<usize> {
    // Book ch. 6 (`Option` and `?`): with no tab there is no last one, and
    // `checked_sub` says so instead of going below zero.
    let last = count.checked_sub(1)?;
    match key {
        "ArrowRight" if at >= last => Some(0),
        "ArrowRight" => Some(at + 1),
        "ArrowLeft" if at == 0 => Some(last),
        "ArrowLeft" => Some((at - 1).min(last)),
        "Home" => Some(0),
        "End" => Some(last),
        _ => None,
    }
}

/// Whether a key pressed on a tab stops there. The game listens to the
/// arrows on the window (Up, Down and Shift with an arrow too), and the
/// character must not walk behind the panel. A `shortcut` (Ctrl, Alt or Meta
/// held) is the browser's.
fn stays_in_tabs(key: &str, shortcut: bool) -> bool {
    !shortcut && key.starts_with("Arrow")
}

/// A row of tabs and the panel of the open one. `children` is the panel's
/// content and follows `open` by itself.
///
/// Only the open tab is in the Tab order; the arrows, Home and End move
/// between them (`tab_key`), and no arrow goes further (`stays_in_tabs`).
// Book ch. 10 (generics and trait bounds): each screen names its tabs with
// an enum of its own. `T` stands for any of them, and the bounds say what is
// needed here: copied into closures and compared with the open one.
#[component]
pub fn Tabs<T>(
    /// Names the row for screen readers.
    #[prop(into)]
    label: Signal<String>,
    tabs: Vec<(T, Signal<String>)>,
    #[prop(into)] open: Signal<T>,
    on_open: Callback<T>,
    children: Children,
) -> impl IntoView
where
    T: Copy + PartialEq + Send + Sync + 'static,
{
    // A number per row of tabs, so two rows on one page share no id.
    let set = next_id();
    let prefix = id_prefix();
    let tab_id = move |n: usize| tab_id(prefix, set, n);
    let panel_id = tabpanel_id(prefix, set);
    let keys: Vec<T> = tabs.iter().map(|(tab, _)| *tab).collect();
    // Which tab the keyboard stops on. An `open` that is not in the list
    // shows none as open, but the first one can still be reached.
    let at = {
        let keys = keys.clone();
        Memo::new(move |_| {
            let open = open.get();
            keys.iter().position(|tab| *tab == open).unwrap_or(0)
        })
    };
    let row = NodeRef::<html::Div>::new();
    let on_key = move |e: ev::KeyboardEvent| {
        let shortcut = e.ctrl_key() || e.meta_key() || e.alt_key();
        if stays_in_tabs(&e.key(), shortcut) {
            e.stop_propagation();
        }
        // Only the plain keys move between the tabs.
        if shortcut || e.shift_key() {
            return;
        }
        let Some(next) = tab_key(&e.key(), at.get_untracked(), keys.len()) else {
            return;
        };
        e.prevent_default();
        e.stop_propagation();
        on_open.run(keys[next]);
        // The caller may have refused, so the focus follows what is open.
        let tab = row
            .get_untracked()
            .and_then(|row| row.children().item(at.get_untracked() as u32))
            .and_then(|tab| tab.dyn_into::<HtmlElement>().ok());
        if let Some(tab) = tab {
            let _ = tab.focus();
        }
    };
    let buttons: Vec<_> = tabs
        .into_iter()
        .enumerate()
        .map(|(n, (tab, text))| {
            view! {
                <button
                    type="button"
                    class="ui-tab"
                    role="tab"
                    id=tab_id(n)
                    aria-controls=panel_id.clone()
                    aria-selected=move || (open.get() == tab).to_string()
                    tabindex=move || if at.get() == n { "0" } else { "-1" }
                    on:click=move |_| on_open.run(tab)
                >
                    {move || text.get()}
                </button>
            }
        })
        .collect();
    view! {
        <div class="ui-tabs" role="tablist" node_ref=row aria-label=move || label.get()
            on:keydown=on_key>
            {buttons}
        </div>
        <div class="ui-tabpanel" role="tabpanel" tabindex="0" id=panel_id.clone()
            aria-labelledby=move || tab_id(at.get())>
            {children()}
        </div>
    }
}

/// What a small mark says. The words inside say it too: the colour alone
/// never does.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Tone {
    #[default]
    Plain,
    Good,
    Bad,
    /// Not available, or not counted.
    Off,
}

impl Tone {
    fn class(self) -> &'static str {
        match self {
            Tone::Plain => "ui-chip",
            Tone::Good => "ui-chip ui-good",
            Tone::Bad => "ui-chip ui-bad",
            Tone::Off => "ui-chip ui-off",
        }
    }
}

/// A small label: a language, a level, a count.
#[component]
pub fn Chip(#[prop(optional)] tone: Tone, children: Children) -> impl IntoView {
    view! { <span class=tone.class()>{children()}</span> }
}

/// A one-line text field with the teal `λ`, which is decoration: neither
/// text nor label.
///
/// `label` shows above the field, or with `hide_label` only screen readers
/// have it. `error` shows under it, tied to it by id.
#[component]
pub fn Field(
    #[prop(into)] label: Signal<String>,
    #[prop(optional)] hide_label: bool,
    #[prop(into)] value: Signal<String>,
    on_input: Callback<String>,
    #[prop(optional, into)] placeholder: Signal<String>,
    #[prop(optional, into)] error: MaybeProp<String>,
    #[prop(optional, into)] disabled: Signal<bool>,
    /// For a caller that moves the focus here (the chat, on Enter).
    #[prop(optional)]
    input_ref: NodeRef<html::Input>,
) -> impl IntoView {
    let (input_id, error_id) = field_ids(id_prefix(), next_id());
    let described_by = error_id.clone();
    let has_error = Memo::new(move |_| error.get().is_some());
    let typed = move |e| {
        let field = event_target::<web_sys::HtmlInputElement>(&e);
        on_input.run(field.value());
        // A caller that keeps something else (a length limit) wins, even
        // when its own text did not change and so its signal says nothing.
        let kept = value.get_untracked();
        if field.value() != kept {
            field.set_value(&kept);
        }
    };
    view! {
        <div class="ui-field">
            <label class="ui-label" class:ui-hidden=hide_label for=input_id.clone()>
                {move || label.get()}
            </label>
            <div class="ui-input">
                <input
                    type="text"
                    id=input_id
                    node_ref=input_ref
                    prop:value=move || value.get()
                    placeholder=move || placeholder.get()
                    disabled=disabled
                    aria-invalid=move || has_error.get().then_some("true")
                    aria-describedby=move || has_error.get().then(|| described_by.clone())
                    on:input=typed
                />
            </div>
            // The box is always there, so its new text is announced.
            <div class="ui-error" id=error_id aria-live="polite">
                {move || {
                    error.get().map(|text| view! { <Glyph icon=Icon::Warn /> <span>{text}</span> })
                }}
            </div>
        </div>
    }
}

/// What a tick on `input` does: tells the caller, then shows what the
/// caller kept, so the box never says something the screen does not.
fn tick(e: &ev::Event, on: Signal<bool>, on_change: Callback<bool>) {
    let input = event_target::<web_sys::HtmlInputElement>(e);
    on_change.run(input.checked());
    input.set_checked(on.get_untracked());
}

/// A box to tick, with its text beside it (`children`, which may hold a
/// link). The whole line can be pressed.
#[component]
pub fn CheckBox(
    #[prop(into)] on: Signal<bool>,
    on_change: Callback<bool>,
    #[prop(optional, into)] disabled: Signal<bool>,
    children: Children,
) -> impl IntoView {
    view! {
        <label class="ui-check">
            <input type="checkbox" prop:checked=on disabled=disabled
                on:change=move |e| tick(&e, on, on_change) />
            <span class="ui-box" aria-hidden="true"><Glyph icon=Icon::Check /></span>
            <span>{children()}</span>
        </label>
    }
}

/// An on/off switch: a check box that says "switch" to screen readers. It
/// acts at once, where a check box waits for the form.
#[component]
pub fn Switch(
    #[prop(into)] on: Signal<bool>,
    on_change: Callback<bool>,
    #[prop(optional, into)] disabled: Signal<bool>,
    children: Children,
) -> impl IntoView {
    view! {
        <label class="ui-check">
            <input type="checkbox" role="switch" prop:checked=on disabled=disabled
                on:change=move |e| tick(&e, on, on_change) />
            <span class="ui-switch" aria-hidden="true"></span>
            <span>{children()}</span>
        </label>
    }
}

/// How much of something is done. The browser's own element, which already
/// gives a screen reader the value and keeps it between 0 and `max`. `words`
/// is what it reads instead of a percentage, as "3 of 13.5 MB".
#[component]
pub fn ProgressBar(
    #[prop(into)] label: Signal<String>,
    #[prop(into)] value: Signal<u32>,
    #[prop(into)] max: Signal<u32>,
    #[prop(optional, into)] words: MaybeProp<String>,
) -> impl IntoView {
    // `max="0"` is not valid (the browser would fill the bar at 1), so an
    // empty list is an empty bar.
    let value = move || if max.get() == 0 { 0 } else { value.get() };
    view! {
        <progress class="ui-progress" max=move || max.get().max(1) value=value
            aria-label=move || label.get() aria-valuetext=move || words.get()></progress>
    }
}

/// The server's word on an answer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verdict {
    Right,
    Wrong,
}

impl Verdict {
    pub fn icon(self) -> Icon {
        match self {
            Verdict::Right => Icon::Check,
            Verdict::Wrong => Icon::X,
        }
    }

    pub fn class(self) -> &'static str {
        match self {
            Verdict::Right => "ui-opt ui-right-answer",
            Verdict::Wrong => "ui-opt ui-wrong-answer",
        }
    }
}

/// One of the answers to a question: a radio button, so the arrows move
/// between those with the same `group` and choosing sends nothing yet.
///
/// `verdict` comes with its words, for the players who do not see the mark.
/// The browser moves the tick by itself, so a caller that takes no more
/// answers sets `disabled`.
#[component]
pub fn AnswerOption(
    /// The same text for the options of one question, and no other.
    group: String,
    /// The letter in the small box.
    key_name: &'static str,
    #[prop(into)] chosen: Signal<bool>,
    on_choose: Callback<()>,
    #[prop(optional, into)] verdict: MaybeProp<(Verdict, String)>,
    #[prop(optional, into)] disabled: Signal<bool>,
    children: Children,
) -> impl IntoView {
    view! {
        <label class=move || verdict.get().map_or("ui-opt", |(verdict, _)| verdict.class())>
            <input
                type="radio"
                name=group
                prop:checked=chosen
                disabled=disabled
                on:change=move |_| on_choose.run(())
                on:keydown=|e| {
                    // The arrows move in the group; the character stays.
                    if e.key().starts_with("Arrow") {
                        e.stop_propagation();
                    }
                }
            />
            <span class="ui-face">
                <span class="ui-key">{key_name}</span>
                <span class="ui-answer">{children()}</span>
                {move || {
                    verdict
                        .get()
                        .map(|(verdict, words)| {
                            view! {
                                <Glyph icon=verdict.icon() />
                                <span class="ui-hidden">{words}</span>
                            }
                        })
                }}
            </span>
        </label>
    }
}

/// How a row of a list stands.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum RowState {
    #[default]
    Rest,
    /// The one the player is on.
    Now,
    /// Not open yet.
    Locked,
}

/// A row of a list that can be pressed: a chapter, a place, a file. A list
/// that only shows things uses `class="ui-row"` on its own `<li>`.
#[component]
pub fn Row(
    #[prop(optional)] icon: Option<Icon>,
    #[prop(optional, into)] state: Signal<RowState>,
    on_press: Callback<()>,
    children: Children,
) -> impl IntoView {
    view! {
        <button
            type="button"
            class="ui-row"
            aria-current=move || (state.get() == RowState::Now).then_some("true")
            disabled=move || state.get() == RowState::Locked
            on:click=move |_| on_press.run(())
        >
            {move || {
                // A locked row says so with the padlock, not only in grey.
                let icon = if state.get() == RowState::Locked { Some(Icon::Lock) } else { icon };
                icon.map(|icon| view! { <Glyph icon=icon /> })
            }}
            <span class="ui-row-text">{children()}</span>
        </button>
    }
}

/// The mark beside a message: an icon, or the blocks of something loading.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mark {
    Icon(Icon),
    Loading,
}

impl Mark {
    pub fn view(self) -> AnyView {
        match self {
            Mark::Icon(icon) => view! { <Glyph icon=icon /> }.into_any(),
            Mark::Loading => view! { <Loading /> }.into_any(),
        }
    }
}

/// A short message over the game. Its role has a screen reader say it when
/// it changes; `urgent` interrupts (a lost connection), the rest wait. A
/// notice that comes and goes with its text needs `live=false`, inside an
/// element with the role that is always on the page: a live region only
/// speaks of changes made after it is there.
#[component]
pub fn Notice(
    #[prop(into)] mark: Signal<Mark>,
    #[prop(optional)] urgent: bool,
    #[prop(default = true)] live: bool,
    children: Children,
) -> impl IntoView {
    let role = if urgent { "alert" } else { "status" };
    view! {
        <div class="ui-panel ui-notice" role=live.then_some(role)>
            {move || mark.get().view()}
            <div>{children()}</div>
        </div>
    }
}

/// What a panel shows instead of its content while it loads, when it failed
/// or when there is nothing: a large mark, a text and maybe a button.
#[component]
pub fn EmptyState(mark: Mark, children: Children) -> impl IntoView {
    view! { <div class="ui-state">{mark.view()} {children()}</div> }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::css::without_comments;

    /// A fixed text, as a caller's signal.
    fn text(text: &'static str) -> Signal<String> {
        Signal::derive(move || text.to_string())
    }

    fn nothing<T: 'static>() -> Callback<T> {
        Callback::new(|_| ())
    }

    /// The page's ids are what they always were, and two programs with the
    /// same numbers share none.
    #[test]
    fn two_programs_on_a_page_share_no_id() {
        let ids = |prefix| {
            let (field, error) = field_ids(prefix, 3);
            [tab_id(prefix, 3, 0), tabpanel_id(prefix, 3), field, error]
        };
        let page = ids(PAGE_IDS);
        assert_eq!(
            page,
            [
                "ui-tab-3-0",
                "ui-tabpanel-3",
                "ui-field-3",
                "ui-field-3-error"
            ]
        );
        let panel = ids("mod-ui");
        assert!(page.iter().all(|id| !panel.contains(id)), "{panel:?}");
        // Nothing in the tests sets a start, and the page's is the default.
        assert_eq!(id_prefix(), PAGE_IDS);
    }

    #[test]
    fn tab_keys_move_and_wrap() {
        assert_eq!(tab_key("ArrowRight", 0, 3), Some(1));
        assert_eq!(tab_key("ArrowRight", 2, 3), Some(0));
        assert_eq!(tab_key("ArrowLeft", 1, 3), Some(0));
        assert_eq!(tab_key("ArrowLeft", 0, 3), Some(2));
        assert_eq!(tab_key("Home", 2, 3), Some(0));
        assert_eq!(tab_key("End", 0, 3), Some(2));
        // The other keys keep their meaning.
        for key in ["ArrowUp", "ArrowDown", "Enter", " ", "Tab", "a", ""] {
            assert_eq!(tab_key(key, 1, 3), None, "{key:?}");
        }
        // One tab goes to itself.
        for key in ["ArrowRight", "ArrowLeft", "Home", "End"] {
            assert_eq!(tab_key(key, 0, 1), Some(0), "{key}");
        }
    }

    /// The game listens to the arrows on the window, also with Shift.
    #[test]
    fn arrows_on_a_tab_never_move_the_character() {
        for key in ["ArrowUp", "ArrowDown", "ArrowLeft", "ArrowRight"] {
            assert!(stays_in_tabs(key, false), "{key}");
            // With Ctrl, Alt or Meta it is the browser's.
            assert!(!stays_in_tabs(key, true), "{key}");
        }
        for key in ["Enter", " ", "Tab", "Escape", "a", ""] {
            assert!(!stays_in_tabs(key, false), "{key:?}");
        }
    }

    #[test]
    fn tab_keys_without_tabs_do_nothing() {
        for key in ["ArrowRight", "ArrowLeft", "Home", "End"] {
            assert_eq!(tab_key(key, 0, 0), None, "{key}");
            // A place past the end (the list got shorter) comes back in.
            assert!(tab_key(key, 9, 3).is_some_and(|n| n < 3), "{key}");
        }
    }

    /// The HTML of a row of tabs named 0, 1, ... with `open` open.
    fn tabs_html(count: u8, open: u8) -> String {
        let tabs: Vec<(u8, Signal<String>)> = (0..count).map(|n| (n, text("Tab"))).collect();
        view! {
            <Tabs label=text("Set") tabs=tabs open=Signal::derive(move || open)
                on_open=nothing()>"content"</Tabs>
        }
        .to_html()
    }

    /// The values of `attribute` in `html`, in order.
    fn values<'a>(html: &'a str, attribute: &str) -> Vec<&'a str> {
        html.split(&format!(" {attribute}=\""))
            .skip(1)
            .filter_map(|rest| rest.split('"').next())
            .collect()
    }

    #[test]
    fn only_the_open_tab_is_in_the_tab_order() {
        let html = tabs_html(3, 1);
        assert_eq!(values(&html, "aria-selected"), ["false", "true", "false"]);
        // The last one is the panel, for a reader who scrolls by keyboard.
        assert_eq!(values(&html, "tabindex"), ["-1", "0", "-1", "0"]);
        // An open tab that is not in the list: the first can be reached.
        let html = tabs_html(3, 7);
        assert_eq!(values(&html, "aria-selected"), ["false"; 3]);
        assert_eq!(values(&html, "tabindex"), ["0", "-1", "-1", "0"]);
        // No tab at all is an empty row, not a crash.
        assert_eq!(values(&tabs_html(0, 0), "tabindex"), ["0"]);
    }

    /// `Icon::X` says "wrong"; the way out has its own drawing.
    #[test]
    fn title_bar_closes_with_the_close_icon() {
        let html = view! {
            <TitleBar title=text("Chat") close_label=text("Close") on_close=nothing() />
        }
        .to_html();
        assert!(html.contains(&crate::ui::icon::svg(Icon::Close)), "{html}");
        assert!(!html.contains(&crate::ui::icon::svg(Icon::X)), "{html}");
    }

    #[test]
    fn two_rows_of_tabs_share_no_id() {
        let (a, b) = (tabs_html(2, 0), tabs_html(2, 0));
        for html in [&a, &b] {
            let ids = values(html, "id");
            // Two tabs and their panel, tied both ways.
            assert_eq!(ids.len(), 3, "{html}");
            assert_eq!(values(html, "aria-controls"), [ids[2]; 2]);
            assert_eq!(values(html, "aria-labelledby"), [ids[0]]);
        }
        let ids_b = values(&b, "id");
        assert!(values(&a, "id").iter().all(|id| !ids_b.contains(id)));
    }

    #[test]
    fn busy_button_keeps_its_name() {
        let html = view! { <Button label=text("Send") on_press=nothing() busy=true /> }.to_html();
        assert!(html.contains(">Send<"), "{html}");
        assert_eq!(values(&html, "aria-busy"), ["true"]);
        assert_eq!(values(&html, "aria-disabled"), ["true"]);
        assert!(!html.contains(" disabled"), "{html}");
        let html = view! { <Button label=text("Send") on_press=nothing() /> }.to_html();
        for state in ["aria-busy", "aria-disabled", "aria-pressed", "ui-load"] {
            assert!(!html.contains(state), "{state}: {html}");
        }
    }

    /// `aria-busy` alone stops nothing: the browser still sends the click.
    #[test]
    fn busy_button_drops_the_press() {
        let presses = StoredValue::new(0);
        let on_press = Callback::new(move |()| presses.update_value(|n| *n += 1));
        press(Signal::derive(|| true), on_press);
        assert_eq!(presses.get_value(), 0);
        press(Signal::derive(|| false), on_press);
        assert_eq!(presses.get_value(), 1);
    }

    /// Plays `steps` on a new tooltip. `p` and `f` are the pointer and the
    /// focus coming, `P` and `F` leaving, `x` is Esc.
    fn tip(steps: &str) -> TipState {
        let mut state = TipState::default();
        for step in steps.chars() {
            match step {
                'p' => state.pointer = Reach::On,
                'P' => state.pointer = Reach::Away,
                'f' => state.focus = Reach::On,
                'F' => state.focus = Reach::Away,
                'x' => state.close(),
                other => panic!("no step {other}"),
            }
        }
        state
    }

    #[test]
    fn tooltip_closed_with_esc_stays_closed() {
        // Never closed: the style sheet decides.
        for steps in ["", "p", "f", "pf", "pP", "x", "xp", "xf"] {
            assert!(!tip(steps).quiet(), "{steps:?}");
        }
        // Closed while either was there.
        for steps in ["px", "fx", "pfx", "fxx"] {
            assert!(tip(steps).quiet(), "{steps:?}");
        }
        // With both there, one of them leaving does not bring it back.
        for steps in ["pfxP", "pfxF"] {
            assert!(tip(steps).quiet(), "{steps:?}");
        }
        // Nor does the mouse passing over a button that keeps the focus.
        assert!(tip("fxpP").quiet());
        assert!(tip("fxpPpP").quiet());
    }

    #[test]
    fn tooltip_comes_back_with_a_new_visit() {
        for steps in ["pxPp", "fxFf", "pfxPp", "pfxFf", "fxp"] {
            assert!(!tip(steps).quiet(), "{steps:?}");
        }
        // And Esc closes it again.
        assert!(tip("pxPpx").quiet());
    }

    /// What a tooltip holds outside itself is let go exactly once: when
    /// replaced, when released, or when the part leaves the page.
    #[test]
    fn held_listener_is_let_go_with_the_part() {
        let undone = StoredValue::new(Vec::new());
        // Book ch. 13 (closures): `move` copies `name` into each closure.
        let note = |name: &'static str| move || undone.update_value(|all| all.push(name));
        let page = Owner::new();
        let held = page.with(Held::new);
        held.hold(note("first"));
        assert!(undone.get_value().is_empty());
        held.hold(note("second"));
        assert_eq!(undone.get_value(), ["first"]);
        held.release();
        held.release();
        assert_eq!(undone.get_value(), ["first", "second"]);
        held.hold(note("third"));
        page.cleanup();
        assert_eq!(undone.get_value(), ["first", "second", "third"]);
    }

    #[test]
    fn button_that_stays_down_says_so() {
        for on in [false, true] {
            let html =
                view! { <Button label=text("Wave") on_press=nothing() pressed=on /> }.to_html();
            assert_eq!(values(&html, "aria-pressed"), [on.to_string()]);
        }
    }

    #[test]
    fn icon_button_has_a_name_and_a_shortcut() {
        let html = view! {
            <IconButton icon=Icon::Map label=text("Map") on_press=nothing() shortcut="M" />
        }
        .to_html();
        assert_eq!(values(&html, "aria-label"), ["Map"]);
        assert_eq!(values(&html, "aria-keyshortcuts"), ["M"]);
        // The key shows in the tooltip, never on the button.
        let (button, tip) = html.split_once("</button>").expect("the button");
        assert!(!button.contains("(M)"), "{button}");
        assert!(tip.contains("Map (M)"), "{tip}");
        assert!(tip.contains(r#"aria-hidden="true""#), "{tip}");
    }

    #[test]
    fn button_without_a_shortcut_has_no_tooltip() {
        let html = view! { <Button label=text("Send") on_press=nothing() /> }.to_html();
        assert!(!html.contains("ui-tip"), "{html}");
        let html =
            view! { <Button label=text("Lessons") on_press=nothing() shortcut="L" /> }.to_html();
        assert!(html.contains("Lessons (L)"), "{html}");
    }

    #[test]
    fn field_error_is_tied_to_the_field() {
        let field = |error: Option<&str>| {
            let error = error.map(str::to_string);
            view! {
                <Field label=text("Name") value=text("") on_input=nothing()
                    error=Signal::derive(move || error.clone()) />
            }
            .to_html()
        };
        let html = field(Some("Too short"));
        assert_eq!(values(&html, "aria-invalid"), ["true"]);
        let ids = values(&html, "id");
        assert_eq!(values(&html, "aria-describedby"), [ids[1]]);
        assert_eq!(values(&html, "for"), [ids[0]]);
        // By icon and words, not by colour alone.
        assert!(html.contains("Too short") && html.contains("ui-ico"));
        let html = field(None);
        assert!(!html.contains("aria-invalid"), "{html}");
        assert!(!html.contains("aria-describedby"), "{html}");
        assert!(!html.contains("ui-ico"), "{html}");
    }

    #[test]
    fn switch_is_a_check_box_named_switch() {
        let html = view! { <Switch on=true on_change=nothing()>"Show"</Switch> }.to_html();
        assert!(html.contains(r#"type="checkbox" role="switch""#), "{html}");
        let html = view! { <CheckBox on=true on_change=nothing()>"Show"</CheckBox> }.to_html();
        assert!(!html.contains("role="), "{html}");
    }

    #[test]
    fn empty_progress_is_an_empty_bar() {
        let bar = |value: u32, max: u32| {
            let html = view! { <ProgressBar label=text("Done") value=value max=max /> }.to_html();
            (
                values(&html, "value")[0].to_string(),
                values(&html, "max")[0].to_string(),
            )
        };
        assert_eq!(bar(2, 5), ("2".to_string(), "5".to_string()));
        assert_eq!(bar(1, 0), ("0".to_string(), "1".to_string()));
    }

    #[test]
    fn progress_is_read_out_in_its_own_words() {
        let words = "3 of 13.5 MB".to_string();
        let html =
            view! { <ProgressBar label=text("Download") value=3_u32 max=13_u32 words=words /> }
                .to_html();
        assert!(html.contains(r#"aria-valuetext="3 of 13.5 MB""#), "{html}");
        let html = view! { <ProgressBar label=text("Done") value=3_u32 max=13_u32 /> }.to_html();
        assert!(!html.contains("aria-valuetext"), "{html}");
    }

    #[test]
    fn verdict_has_a_mark_and_words() {
        for (verdict, words) in [
            (Verdict::Right, "Correct"),
            (Verdict::Wrong, "Not this one"),
        ] {
            let html = view! {
                <AnswerOption group="q".to_string() key_name="A" chosen=true on_choose=nothing()
                    verdict=Signal::derive(move || Some((verdict, words.to_string())))>
                    "text"
                </AnswerOption>
            }
            .to_html();
            assert!(html.contains(words), "{html}");
            assert!(html.contains("ui-ico"), "{html}");
        }
        // The page never shows a mark before the server's word.
        let html = view! {
            <AnswerOption group="q".to_string() key_name="A" chosen=true on_choose=nothing()>
                "text"
            </AnswerOption>
        }
        .to_html();
        assert!(!html.contains("ui-ico"), "{html}");
        assert_eq!(values(&html, "class")[0], "ui-opt");
    }

    #[test]
    fn rows_say_where_you_are_and_what_is_locked() {
        let row = |state| {
            view! { <Row icon=Icon::Doc state=state on_press=nothing()>"1"</Row> }.to_html()
        };
        assert!(!row(RowState::Rest).contains("aria-current"));
        assert_eq!(values(&row(RowState::Now), "aria-current"), ["true"]);
        let locked = row(RowState::Locked);
        assert!(locked.contains(" disabled"), "{locked}");
        assert!(locked.contains(&crate::ui::icon::svg(Icon::Lock)));
    }

    #[test]
    fn popup_button_says_whether_its_window_is_open() {
        let button = |popup: Option<bool>| {
            view! {
                <Button label=text("Backpack") popup=popup name=text("Backpack, 2 to review")
                    on_press=nothing()>
                    <Badge>"2"</Badge>
                </Button>
            }
            .to_html()
        };
        let open = button(Some(true));
        assert_eq!(values(&open, "aria-haspopup"), ["dialog"]);
        assert_eq!(values(&open, "aria-expanded"), ["true"]);
        // The badge is hidden, so the name has to say the count.
        assert_eq!(values(&open, "aria-label"), ["Backpack, 2 to review"]);
        assert_eq!(values(&open, "aria-hidden"), ["true"]);
        assert_eq!(values(&button(Some(false)), "aria-expanded"), ["false"]);
        let plain = button(None);
        assert!(values(&plain, "aria-haspopup").is_empty(), "{plain}");
        assert!(values(&plain, "aria-expanded").is_empty(), "{plain}");
    }

    #[test]
    fn urgent_notice_interrupts() {
        let notice = |urgent: bool| {
            view! { <Notice mark=Mark::Loading urgent=urgent>"text"</Notice> }.to_html()
        };
        assert_eq!(values(&notice(true), "role"), ["alert"]);
        assert_eq!(values(&notice(false), "role"), ["status"]);
        let html = view! { <Notice mark=Mark::Loading live=false>"text"</Notice> }.to_html();
        assert!(values(&html, "role").is_empty(), "{html}");
    }

    /// `parts.css` without its comments.
    fn css() -> String {
        without_comments(include_str!("../../styles/parts.css"))
    }

    #[test]
    fn new_css_names_no_colour() {
        // What `ui/hud.rs` and `app.rs` set on the elements themselves.
        let set_in_rust = [
            "--x", "--y", "--half", "--sheet", "--nt-x", "--nt-b", "--nt-w",
        ];
        let hud = without_comments(include_str!("../../styles/hud.css"));
        let profile = without_comments(include_str!("../../styles/profile.css"));
        let look = without_comments(include_str!("../../styles/look.css"));
        let dock = without_comments(include_str!("../../styles/dock.css"));
        let crossing = without_comments(include_str!("../../styles/crossing.css"));
        let group = without_comments(include_str!("../../styles/group.css"));
        let tokens = include_str!("../../styles/tokens.css");
        for (file, css) in [
            ("parts.css", css()),
            ("hud.css", hud),
            ("profile.css", profile),
            ("look.css", look),
            ("dock.css", dock),
            ("crossing.css", crossing),
            ("group.css", group),
        ] {
            for bad in [
                "#",
                "rgb(",
                "rgba(",
                "hsl",
                " white;",
                " black;",
                "border-radius",
            ] {
                assert!(!css.contains(bad), "{file} has {bad:?}");
            }
            // And every token it reads exists.
            for name in css.split("var(").skip(1) {
                let name = name.split([')', ',']).next().unwrap_or_default();
                let own = format!("{name}:");
                assert!(
                    tokens.contains(&own) || css.contains(&own) || set_in_rust.contains(&name),
                    "{file}: {name}"
                );
            }
        }
    }

    /// An older style or screen must never meet these rules, and the forced
    /// looks of `?uiSheet` must not ship.
    #[test]
    fn parts_css_only_styles_its_own_classes() {
        let css = css();
        for rule in css.split('{') {
            let selector = rule.rsplit(['}', ';']).next().unwrap_or_default();
            if selector.trim().starts_with('@') {
                continue;
            }
            for class in selector.split('.').skip(1) {
                assert!(class.starts_with("ui-"), "{selector}");
            }
            for part in selector
                .split(',')
                .filter(|s| s.contains(char::is_alphabetic))
            {
                let steps = ["from", "to"].contains(&part.trim());
                assert!(steps || part.contains(".ui-"), "{selector}");
            }
        }
        // Every other file, also one that does not exist yet.
        // Book ch. 9 (expect): a file that cannot be read must fail the test.
        let styles = concat!(env!("CARGO_MANIFEST_DIR"), "/styles");
        let mut others = 0;
        for entry in std::fs::read_dir(styles).expect("the styles folder") {
            let path = entry.expect("a file of the folder").path();
            let is_css = path.extension().is_some_and(|end| end == "css");
            if !is_css || path.ends_with("parts.css") {
                continue;
            }
            let old = std::fs::read_to_string(&path).expect("a style file");
            assert!(!old.contains(".ui-"), "{}", path.display());
            others += 1;
        }
        assert!(others > 0, "no other style file in {styles}");
    }
}
