//! `?uiSheet` (M4.6 Task 4): every shared part (`ui/parts.rs`) in every
//! state and every icon, in Light and Night, instead of the game. Debug
//! builds only, like the rest of `debug.rs`.
//!
//! The headings are debug text in English. The parts' own texts are the
//! game's, in the browser's language or `&lang=pt` or `&lang=en`.
//!
//! The parts work: the pointer, Tab and the arrows do here what they do on
//! a screen. For pictures, the looks that last only a moment are also
//! forced: `forced_css`.

use leptos::prelude::*;

use crate::i18n::{Arg, Lang, lang_from_tag, project, t, t_text};
use crate::ui::icon::{Glyph, Icon};
use crate::ui::parts::{
    AnswerOption, Button, ButtonKind, CheckBox, Chip, EmptyState, Field, IconButton, Mark, Notice,
    Panel, ProgressBar, Row, RowState, Sheet, Switch, Tabs, TipSide, TitleBar, Tone, Tooltip,
    Verdict,
};
use crate::ui::query_param;

/// `parts.css` once more, where a part inside `.is-hover`, `.is-focus` or
/// `.is-press` looks as if the pointer, the keyboard or a finger were on it.
/// Made from the real file, so the forced look is always the real one.
fn forced_css() -> String {
    include_str!("../../styles/parts.css")
        // A phone has no hover, but its picture still shows the look.
        .replace("(hover: hover)", "all")
        .replace(":hover", ":is(:hover, .is-hover *)")
        .replace(":focus-visible", ":is(:focus-visible, .is-focus *)")
        .replace(":focus-within", ":is(:focus-within, .is-focus *)")
        .replace(":active", ":is(:active, .is-press *)")
}

/// The sheet's own layout.
const SHEET_CSS: &str = "
.uis { position: fixed; inset: 0; overflow: auto; display: grid;
  grid-template-columns: repeat(auto-fit, minmax(min(100%, 480px), 1fr)); }
.uis section { min-width: 0; padding: 12px; background: var(--bg); color: var(--text);
  color-scheme: var(--scheme); font: 400 15px/1.4 var(--font-text); }
.uis h3 { margin: 24px 0 8px; font: 600 17px/1.2 var(--font-title); color: var(--title); }
.uis .g { display: flex; flex-wrap: wrap; gap: 12px 10px; align-items: end; }
.uis .g > div, .uis .c > div { min-width: 0; }
.uis .c { display: grid; gap: 12px 10px;
  grid-template-columns: repeat(auto-fill, minmax(150px, 1fr)); }
.uis .down > div > div { display: flex; gap: 12px; }
.uis .squares { display: grid; grid-template-columns: repeat(3, 1fr); gap: 12px 4px;
  text-align: center; }
.uis small { display: block; margin-bottom: 4px; color: var(--muted);
  font: 400 12px/1.4 var(--font-mono); }
.uis .icons { display: grid; gap: 12px 4px; text-align: center;
  grid-template-columns: repeat(auto-fill, minmax(76px, 1fr)); }
.uis .icons .ui-ico { width: 48px; height: 48px; margin: 0 auto 4px; }
.uis .icons small { overflow-wrap: anywhere; }
/* The forced looks sit too close together for their tooltips. */
.uis :is(.is-hover, .is-focus):not(.tips) .ui-tip { display: none; }
.uis .tips { display: grid; grid-template-columns: 1fr 1fr; gap: 56px 12px;
  justify-items: center; padding: 48px 0; }
.uis .roll { max-height: 120px; }
";

/// Whether the page asks for `?uiSheet`.
pub fn asked(query: &str) -> bool {
    query_param(query, "uiSheet").is_some()
}

/// The states of a button in the reference, and the class that forces each.
const LOOKS: [(&str, &str); 4] = [
    ("rest", ""),
    ("hover", "is-hover"),
    ("focus", "is-focus"),
    ("pressed", "is-press"),
];

#[component]
pub fn UiSheet() -> impl IntoView {
    let window = window();
    let query = window.location().search().unwrap_or_default();
    let tag = window.navigator().language().unwrap_or_default();
    let lang = lang_from_tag(query_param(&query, "lang").unwrap_or(&tag));
    // In <main>, as the screens are: it still has the old look, and the
    // parts must not take it.
    view! {
        <style>{SHEET_CSS}{forced_css()}</style>
        <main class="uis">
            {["light", "night"]
                .map(|theme| {
                    view! { <section data-theme=theme><Everything theme=theme lang=lang /></section> }
                })
                .collect_view()}
        </main>
    }
}

/// `inner` under a small debug caption, in a forced look.
fn shown(caption: &'static str, class: &'static str, inner: impl IntoView) -> impl IntoView {
    view! {
        <div>
            <small>{caption}</small>
            <div class=class>{inner}</div>
        </div>
    }
}

#[component]
fn Everything(theme: &'static str, lang: Lang) -> impl IntoView {
    // Book ch. 13 (closures): `text` captures `lang`, so each use names only
    // the key.
    let text = move |key: &'static str| Signal::derive(move || t(lang, key));
    let nothing = Callback::new(|()| ());

    let buttons = move |kind: ButtonKind, key: &'static str, icon: Icon| {
        let one = move |disabled: bool, busy: bool| {
            view! { <Button label=text(key) on_press=nothing kind icon disabled busy /> }
        };
        view! {
            <h3>{format!("Button: {kind:?}")}</h3>
            <div class="g">
                {LOOKS.map(|(name, class)| shown(name, class, one(false, false))).collect_view()}
                {shown("disabled", "", one(true, false))}
                {shown("aria-busy", "", one(false, true))}
            </div>
        }
    };
    // Above or below, where a narrow phone has room for the tooltip.
    let square = move |kind: ButtonKind, tip: TipSide| {
        let one = move |disabled: bool, busy: bool| {
            view! { <IconButton icon=Icon::Map label=text("minimap-show") on_press=nothing kind
            disabled busy tip /> }
        };
        view! {
            {LOOKS.map(|(name, class)| shown(name, class, one(false, false))).collect_view()}
            {shown("disabled", "", one(true, false))}
            {shown("aria-busy", "", one(false, true))}
        }
    };

    let down = move |kind: ButtonKind| {
        let pair = move || {
            view! {
                <Button label=text("gesture-wave") on_press=nothing kind icon=Icon::Wave
                    pressed=true />
                <IconButton icon=Icon::Map label=text("minimap-show") on_press=nothing kind
                    pressed=true tip=TipSide::Left />
            }
        };
        view! {
            <h3>{format!("Stays down: {kind:?}")}</h3>
            <div class="c down">
                {LOOKS.map(|(name, class)| shown(name, class, pair())).collect_view()}
            </div>
        }
    };

    // These two follow the player, to try the parts for real.
    let waving = RwSignal::new(true);
    let presses = RwSignal::new(0_i64);
    let press = Callback::new(move |()| presses.update(|n| *n += 1));

    view! {
        <h3>{format!("{theme}: title bar and tabs")}</h3>
        <TabsInPanel lang=lang />

        {buttons(ButtonKind::Secondary, "hud-lessons", Icon::Book)}
        {buttons(ButtonKind::Main, "gesture-wave", Icon::Wave)}
        {buttons(ButtonKind::Danger, "account-delete", Icon::Trash)}
        <h3>"Icon button: Secondary, Main, Danger"</h3>
        <div class="squares">
            {square(ButtonKind::Secondary, TipSide::Below)}
            {square(ButtonKind::Main, TipSide::Above)}
            {square(ButtonKind::Danger, TipSide::Below)}
        </div>
        {[ButtonKind::Secondary, ButtonKind::Main, ButtonKind::Danger].map(down).collect_view()}
        <h3>"Press to try: stays down, icon over text, shortcut"</h3>
        <div class="g">
            {shown("aria-pressed", "", view! {
                <Button label=text("gesture-wave") icon=Icon::Wave pressed=waving shortcut="1"
                    tip=TipSide::Right
                    on_press=Callback::new(move |()| waving.update(|on| *on = !*on)) />
            })}
            {shown("stacked", "", view! {
                <Button label=text("hud-lessons") icon=Icon::Book stacked=true shortcut="L"
                    on_press=press />
            })}
            {shown("presses", "", view! {
                <output class="presses">{move || presses.get()}</output>
            })}
        </div>

        <h3>"Tooltip, four sides"</h3>
        <div class="tips is-hover">
            {[TipSide::Above, TipSide::Below, TipSide::Left, TipSide::Right]
                .map(|side| view! {
                    <Tooltip text=text("gesture-wave") side=side>
                        <button type="button" class="ui-btn">{format!("{side:?}")}</button>
                    </Tooltip>
                })
                .collect_view()}
        </div>

        <h3>"Tab"</h3>
        <div class="g">
            {[("rest", "", false), ("hover", "is-hover", false), ("focus", "is-focus", false),
                ("selected", "", true)]
                .map(|(name, class, selected)| shown(name, class, view! {
                    <button type="button" class="ui-tab" aria-selected=selected.to_string()>
                        {text("backpack-title")}
                    </button>
                }))
                .collect_view()}
        </div>

        <Fields lang=lang />
        <Choices lang=lang theme=theme />

        <h3>"Chip"</h3>
        <div class="g">
            {[("plain", Tone::Plain), ("good", Tone::Good), ("bad", Tone::Bad), ("off", Tone::Off)]
                .map(|(name, tone)| shown(name, "", view! {
                    <Chip tone=tone>{text("chat-lang-pt")}</Chip>
                }))
                .collect_view()}
        </div>

        <h3>"Progress: 0 of 0, 2 of 5, 5 of 5"</h3>
        {[(0, 0), (2, 5), (5, 5)]
            .map(|(value, max)| view! {
                <ProgressBar label=text("hud-lessons") value=value max=max />
                <br />
            })
            .collect_view()}

        <h3>"List row"</h3>
        {LOOKS[..3]
            .iter()
            .map(|(name, class)| view! {
                <div class=*class>
                    <Row icon=Icon::Doc on_press=nothing>{*name}</Row>
                </div>
            })
            .collect_view()}
        <Row icon=Icon::Play state=RowState::Now on_press=nothing>"now"</Row>
        <Row icon=Icon::Doc state=RowState::Locked on_press=nothing>"locked"</Row>

        <h3>"A box that scrolls keeps the rings whole"</h3>
        <div class="ui-scroll roll is-focus">
            <Button label=text("lessons-retry") on_press=nothing />
            <Row icon=Icon::Doc on_press=nothing>"1"</Row>
            <Row icon=Icon::Doc on_press=nothing>"2"</Row>
            <Row icon=Icon::Doc on_press=nothing>"3"</Row>
            <Button label=text("lessons-retry") on_press=nothing />
        </div>

        <h3>"Notice"</h3>
        {[(Mark::Icon(Icon::Info), "status-must-reload"), (Mark::Loading, "status-connecting"),
            (Mark::Icon(Icon::Offline), "status-disconnected"),
            (Mark::Icon(Icon::Check), "toast-reported")]
            .map(|(mark, key)| view! { <Notice mark=mark>{text(key)}</Notice><br /> })
            .collect_view()}

        <h3>"Sheet (phone)"</h3>
        <Sheet>
            <TitleBar title=text("chat-title") icon=Icon::Chat close_label=text("dialog-close")
                on_close=nothing>
                <Chip>{text("chat-lang-pt")}</Chip>
            </TitleBar>
            {text("status-connecting")}
        </Sheet>

        <h3>"Loading, error, empty"</h3>
        <Panel><EmptyState mark=Mark::Loading>{text("lessons-loading")}</EmptyState></Panel>
        <br />
        <Panel>
            <EmptyState mark=Mark::Icon(Icon::Warn)>
                <div>{text("lessons-error")}</div>
                <Button label=text("lessons-retry") icon=Icon::Again kind=ButtonKind::Main
                    on_press=nothing />
            </EmptyState>
        </Panel>
        <br />
        <Panel>
            <EmptyState mark=Mark::Icon(Icon::Pack)>
                <div>{text("backpack-empty")}</div>
                <Button label=text("backpack-open-lessons") icon=Icon::Book
                    kind=ButtonKind::Main on_press=nothing />
            </EmptyState>
        </Panel>
        <br />
        <Panel>
            <EmptyState mark=Mark::Icon(Icon::Bell)>
                {project::t_args(lang, "oncall-empty", &[("n", Arg::Num(3))])}
            </EmptyState>
        </Panel>

        <h3>{format!("Icons: {}", Icon::ALL.len())}</h3>
        <div class="icons">
            {Icon::ALL
                .map(|icon| view! {
                    <div><Glyph icon=icon /><small>{format!("{icon:?}")}</small></div>
                })
                .collect_view()}
        </div>
    }
}

/// A panel with a title bar and working tabs.
#[component]
fn TabsInPanel(lang: Lang) -> impl IntoView {
    // Book ch. 10 (generics): this enum is the `T` of `Tabs` here.
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    enum Tab {
        Account,
        Lessons,
        Backpack,
    }
    let text = move |key: &'static str| Signal::derive(move || t(lang, key));
    let open = RwSignal::new(Tab::Account);
    let tabs = vec![
        (Tab::Account, text("account-title")),
        (Tab::Lessons, text("hud-lessons")),
        (Tab::Backpack, text("backpack-title")),
    ];
    view! {
        <Panel>
            <TitleBar title=Signal::derive(move || t_text(lang, "first-title", &[("login", "Lia")]))
                icon=Icon::Person close_label=text("dialog-close")
                on_close=Callback::new(|()| ()) />
            <Tabs label=text("account-title") tabs=tabs open=open
                on_open=Callback::new(move |tab| open.set(tab))>
                {move || text(match open.get() {
                    Tab::Account => "account-hidden-empty",
                    Tab::Lessons => "lessons-loading",
                    Tab::Backpack => "backpack-empty",
                })}
            </Tabs>
        </Panel>
    }
}

/// The text field in every state.
#[component]
fn Fields(lang: Lang) -> impl IntoView {
    let text = move |key: &'static str| Signal::derive(move || t(lang, key));
    let field = move |start: &str, error: bool, disabled: bool| {
        let value = RwSignal::new(start.to_string());
        let error = Signal::derive(move || error.then(|| t(lang, "profile-error-network")));
        view! {
            <Field label=text("first-name") value=value
                on_input=Callback::new(move |new| value.set(new))
                placeholder=text("report-details-hint") error=error disabled=disabled />
        }
    };
    view! {
        <h3>"Field"</h3>
        <div class="c">
            {shown("rest", "", field("", false, false))}
            {shown("focus", "is-focus", field("", false, false))}
            {shown("typed", "", field("Lia", false, false))}
            {shown("error", "", field("Lia", true, false))}
            {shown("disabled", "", field("", false, true))}
            {shown("disabled, error", "", field("Lia", true, true))}
            {shown("label hidden", "", {
                let value = RwSignal::new(String::new());
                view! {
                    <Field label=text("chat-title") hide_label=true value=value
                        on_input=Callback::new(move |new| value.set(new))
                        placeholder=text("chat-placeholder") />
                }
            })}
        </div>
    }
}

/// Check boxes, switches and answers.
#[component]
fn Choices(lang: Lang, theme: &'static str) -> impl IntoView {
    let text = move |key: &'static str| Signal::derive(move || t(lang, key));
    let states = [
        ("off", "", false, false),
        ("on", "", true, false),
        ("hover", "is-hover", false, false),
        ("focus", "is-focus", true, false),
        ("disabled off", "", false, true),
        ("disabled on", "", true, true),
    ];
    let check = move |start: bool, disabled: bool| {
        let on = RwSignal::new(start);
        view! {
            <CheckBox on=on on_change=Callback::new(move |new| on.set(new)) disabled=disabled>
                {text("link-privacy")}
            </CheckBox>
        }
    };
    let switch = move |start: bool, disabled: bool| {
        let on = RwSignal::new(start);
        view! {
            <Switch on=on on_change=Callback::new(move |new| on.set(new)) disabled=disabled>
                {text("minimap-show")}
            </Switch>
        }
    };
    // One question the player can answer, then every look on its own.
    let chosen = RwSignal::new(Some(1_usize));
    let live = ["A", "B", "C"]
        .into_iter()
        .enumerate()
        .map(|(n, key_name)| {
            view! {
                <AnswerOption group=format!("live-{theme}") key_name=key_name
                    chosen=Signal::derive(move || chosen.get() == Some(n))
                    on_choose=Callback::new(move |()| chosen.set(Some(n)))>
                    "Rust"
                </AnswerOption>
            }
        })
        .collect_view();
    let still =
        move |name: &'static str, chosen: bool, disabled: bool, verdict: Option<Verdict>| {
            let words = move || verdict.map(|verdict| (verdict, format!("{verdict:?}")));
            view! {
                <AnswerOption group=format!("{name}-{theme}") key_name="A" chosen=chosen
                    disabled=disabled verdict=Signal::derive(words)
                    on_choose=Callback::new(|()| ())>
                    "Rust"
                </AnswerOption>
            }
        };
    view! {
        <h3>"Check box"</h3>
        <div class="c">
            {states.map(|(name, class, on, off)| shown(name, class, check(on, off))).collect_view()}
        </div>
        <h3>"Switch"</h3>
        <div class="c">
            {states.map(|(name, class, on, off)| shown(name, class, switch(on, off))).collect_view()}
        </div>
        <h3>"Answers, one group"</h3>
        <div role="radiogroup" aria-label="Answers" style="display:grid;gap:8px">{live}</div>
        <h3>"Answer, every look"</h3>
        <div class="c">
            {shown("rest", "", still("rest", false, false, None))}
            {shown("hover", "is-hover", still("hover", false, false, None))}
            {shown("focus", "is-focus", still("focus", false, false, None))}
            {shown("chosen", "", still("chosen", true, false, None))}
            {shown("chosen, hover", "is-hover", still("chosen-hover", true, false, None))}
            {shown("disabled", "", still("disabled", false, true, None))}
            {shown("right", "", still("right", true, true, Some(Verdict::Right)))}
            {shown("wrong", "", still("wrong", true, true, Some(Verdict::Wrong)))}
            // Not disabled: the pointer changes nothing here either.
            {shown("right, hover", "is-hover",
                still("right-hover", true, false, Some(Verdict::Right)))}
            {shown("wrong, hover", "is-hover",
                still("wrong-hover", true, false, Some(Verdict::Wrong)))}
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_its_own_address_opens_the_sheet() {
        assert!(asked("?uiSheet"));
        assert!(asked("?hour=20&uiSheet&lang=en"));
        assert!(!asked("?sheet"));
        assert!(!asked("?artSheet"));
        assert!(!asked(""));
    }

    /// The forced looks are made by replacing text, so a change in
    /// `parts.css` that would silence one of them shows here.
    #[test]
    fn every_forced_look_has_rules() {
        let css = forced_css();
        for (_, class) in &LOOKS[1..] {
            assert!(css.contains(&format!(".{class} *")), "{class}");
            assert!(!include_str!("../../styles/parts.css").contains(class));
        }
    }
}
