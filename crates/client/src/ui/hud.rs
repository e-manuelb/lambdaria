//! What lies over the game while you play (M4.6 Task 5): the place you are
//! in and how many players are there, the Wave and Dance buttons, the plates
//! that point at something in the scene, and the door's notice. The scene
//! works out what they show (`crate::hud::Hud`); `styles/hud.css` places
//! them, with the shared parts of `ui/parts.rs`.

use leptos::prelude::*;

use lambdaria_shared::protocol::Gesture;

use crate::door;
use crate::hud::{DoorNotice, Hud};
use crate::i18n::{Lang, t, t_with};
use crate::net::ConnStatus;
use crate::ui::chat::page_now_ms;
use crate::ui::icon::Icon;
use crate::ui::parts::{Button, DrainBar, Mark, Notice, Panel};
use crate::ui::toast::kept;

/// What the player must know about the connection, with its mark; `None`
/// while all is well.
pub fn status_text(lang: Lang, status: &ConnStatus) -> Option<(Mark, String)> {
    // Book ch. 6 (match): one arm per status; a new status will not compile
    // until it gets a text here, or a reason to have none.
    let (mark, key) = match status {
        ConnStatus::Connected { .. } => return None,
        ConnStatus::Connecting => (Mark::Loading, "status-connecting"),
        ConnStatus::Disconnected => (Mark::Icon(Icon::Offline), "status-disconnected"),
        ConnStatus::MustReload => (Mark::Icon(Icon::Again), "status-must-reload"),
        ConnStatus::Replaced => (Mark::Icon(Icon::Warn), crate::ui::replaced::NOTICE_KEY),
        ConnStatus::Banned => (Mark::Icon(Icon::Warn), "sanction-ban-title"),
    };
    Some((mark, t(lang, key)))
}

/// "12 around", or in words when you are the only one.
pub fn count_text(lang: Lang, here: u32) -> String {
    match here {
        1 => t(lang, "hud-alone"),
        n => t_with(lang, "hud-here", &[("n", i64::from(n))]),
    }
}

/// What stands beside the place's name: one of these, never two.
#[derive(Debug, Clone, PartialEq)]
pub enum PlaceLine {
    /// The server has not said who is here.
    Nothing,
    Count(String),
    Status(Mark, String),
}

impl PlaceLine {
    pub fn of(lang: Lang, status: &ConnStatus, here: Option<u32>) -> PlaceLine {
        // Offline, the last count is no longer true: the status wins.
        match (status_text(lang, status), here) {
            (Some((mark, text)), _) => PlaceLine::Status(mark, text),
            (None, Some(here)) => PlaceLine::Count(count_text(lang, here)),
            (None, None) => PlaceLine::Nothing,
        }
    }
}

/// The panel at the top left: `place` (`app::place_label`) and how many
/// players are there, or what is wrong with the connection.
///
/// Only the connection's text is in a live region. A screen reader that read
/// the count aloud would speak each time somebody comes or goes.
#[component]
pub fn PlacePanel(
    lang: RwSignal<Lang>,
    place: Signal<String>,
    status: ReadSignal<ConnStatus>,
    hud: ReadSignal<Hud>,
) -> impl IntoView {
    // Book ch. 13 (closures): a `Memo` runs its closure again when a signal
    // it read changes, and tells its readers only if the result is another
    // one. The scene changes `hud` many times a second, `here` seldom.
    let here = Memo::new(move |_| hud.with(|h| h.here));
    let line = Memo::new(move |_| status.with(|s| PlaceLine::of(lang.get(), s, here.get())));
    let count = Memo::new(move |_| match line.get() {
        PlaceLine::Count(text) => text,
        PlaceLine::Nothing | PlaceLine::Status(..) => String::new(),
    });
    let trouble = Memo::new(move |_| match line.get() {
        PlaceLine::Status(mark, text) => Some((mark, text)),
        PlaceLine::Nothing | PlaceLine::Count(_) => None,
    });
    view! {
        <header class="place" class:trouble=move || trouble.with(Option::is_some)>
            <Panel>
                <h1>{move || place.get()}</h1>
                <p>{move || count.get()}</p>
                <p role="status">
                    {move || {
                        trouble.get().map(|(mark, text)| view! { {mark.view()} <span>{text}</span> })
                    }}
                </p>
            </Panel>
        </header>
    }
}

/// The Fluent key of a gesture's label.
pub fn gesture_label(gesture: Gesture) -> &'static str {
    match gesture {
        Gesture::Wave => "gesture-wave",
        Gesture::Dance => "gesture-dance",
    }
}

/// The wave and dance buttons at the bottom right. Each stays down while its
/// gesture goes on; the wave's bar drains over its 3 seconds. The scene
/// decides what they show (`crate::hud::buttons`) and handles the keys 1 and
/// 2; `on_gesture` asks it to send one.
#[component]
pub fn Gestures(
    lang: RwSignal<Lang>,
    hud: ReadSignal<Hud>,
    on_gesture: Callback<Gesture>,
) -> impl IntoView {
    let label = move |gesture| Signal::derive(move || t(lang.get(), gesture_label(gesture)));
    let wave = Memo::new(move |_| hud.with(|h| h.wave));
    let dance = Memo::new(move |_| hud.with(|h| h.dance));
    let wave_left = Memo::new(move |_| hud.with(|h| h.wave_left));
    view! {
        <div class="gest" role="group" aria-label=move || t(lang.get(), "gesture-group")>
            <Button label=label(Gesture::Wave) icon=Icon::Wave shortcut="1"
                pressed=Signal::derive(move || Some(wave.get().active))
                disabled=Signal::derive(move || wave.get().disabled)
                on_press=Callback::new(move |()| on_gesture.run(Gesture::Wave))>
                <DrainBar left=wave_left />
            </Button>
            <Button label=label(Gesture::Dance) icon=Icon::Dance shortcut="2"
                pressed=Signal::derive(move || Some(dance.get().active))
                disabled=Signal::derive(move || dance.get().disabled)
                on_press=Callback::new(move |()| on_gesture.run(Gesture::Dance)) />
        </div>
    }
}

/// A plate over the scene that points at `at`, in CSS pixels: above it with
/// the arrow down, or `below` it with the arrow up. Hidden while `at` is
/// `None`.
///
/// The style sheet keeps the plate's centre `half` pixels inside the screen,
/// so a phone never cuts it; `half` is half the widest plate plus a margin
/// (`render::names` lifts the boat's hint and the door's plate over the name
/// tags with the same number). The arrow stays over `at`.
#[component]
pub fn Plate(
    #[prop(into)] at: Signal<Option<(i32, i32)>>,
    half: i32,
    #[prop(optional)] below: bool,
    children: Children,
) -> impl IntoView {
    let style = move || {
        at.get().map_or_else(String::new, |(x, y)| {
            format!("--x:{x}px;--y:{y}px;--half:{half}px")
        })
    };
    view! {
        <div class="plate" class:show=move || at.with(Option::is_some) class:below=below
            style=style>
            <Panel>{children()}</Panel>
        </div>
    }
}

/// The door's notice: "Entering…" while the server takes long, or why it did
/// not open. `reason` is the server's last refusal and when it came.
#[component]
pub fn DoorLine(
    lang: RwSignal<Lang>,
    hud: ReadSignal<Hud>,
    reason: RwSignal<Option<(String, f64)>>,
) -> impl IntoView {
    let shown = Memo::new(move |_| hud.with(|h| h.door));
    let drawn = Memo::new(move |before| kept(before, shown.get()));
    view! {
        <div class="toast" class:show=move || shown.with(Option::is_some) role="status"
            aria-live="polite">
            // Another refusal is another key, so it is read aloud again, as
            // in `ToastLine`.
            <For each=move || drawn.get() key=|notice| *notice let(notice)>
                {door_notice(lang, notice, reason)}
            </For>
        </div>
    }
}

/// One notice of the door. The reason is picked once, as the notice comes:
/// the next refusal's reason arrives a moment before its own notice, and
/// must not change the text of this one.
fn door_notice(
    lang: RwSignal<Lang>,
    notice: DoorNotice,
    reason: RwSignal<Option<(String, f64)>>,
) -> impl IntoView {
    let (mark, key, reason) = match notice {
        DoorNotice::Opening => (Mark::Loading, "door-entering", None),
        // Book ch. 6 (`Option`): the refusal's reason while it is fresh,
        // else the generic line.
        DoorNotice::Refused(_) => {
            let reason = reason.with_untracked(|r| {
                door::notice_reason(r.as_ref(), page_now_ms()).map(str::to_string)
            });
            (Mark::Icon(Icon::Warn), "door-rejected", reason)
        }
    };
    let text = move || reason.clone().unwrap_or_else(|| t(lang.get(), key));
    view! { <Notice mark=mark live=false>{text}</Notice> }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn alone_has_its_own_text() {
        assert_eq!(count_text(Lang::Pt, 1), "só você por aqui");
        assert_eq!(count_text(Lang::En, 1), "just you around");
        assert_eq!(count_text(Lang::Pt, 2), "2 por aqui");
        assert_eq!(count_text(Lang::En, 2), "2 around");
        assert_eq!(count_text(Lang::Pt, 123), "123 por aqui");
    }

    #[test]
    fn offline_text_replaces_the_count() {
        let under = |status: &ConnStatus, here| PlaceLine::of(Lang::Pt, status, here);
        let connected = ConnStatus::Connected { protocol: 2 };
        // Connected but no `Welcome` yet: nothing, and never "0".
        assert_eq!(under(&connected, None), PlaceLine::Nothing);
        assert_eq!(
            under(&connected, Some(12)),
            PlaceLine::Count("12 por aqui".to_string())
        );
        let cases = [
            (ConnStatus::Connecting, Mark::Loading, "Conectando…"),
            (
                ConnStatus::Disconnected,
                Mark::Icon(Icon::Offline),
                "Sem conexão. Tentando de novo…",
            ),
            (
                ConnStatus::MustReload,
                Mark::Icon(Icon::Again),
                "O jogo foi atualizado. Recarregue a página.",
            ),
            (
                ConnStatus::Replaced,
                Mark::Icon(Icon::Warn),
                "Você entrou em outra janela ou dispositivo. Esta foi desconectada.",
            ),
        ];
        for (status, mark, text) in cases {
            // The room from before the connection fell is still known.
            for here in [None, Some(12)] {
                let want = PlaceLine::Status(mark, text.to_string());
                assert_eq!(under(&status, here), want, "{status:?} {here:?}");
            }
        }
    }

    #[test]
    fn status_texts_in_both_languages() {
        let text = |lang, status: &ConnStatus| status_text(lang, status).map(|(_, text)| text);
        for (status, pt, en) in [
            (ConnStatus::Connecting, "Conectando…", "Connecting…"),
            (
                ConnStatus::Disconnected,
                "Sem conexão. Tentando de novo…",
                "No connection. Trying again…",
            ),
            (
                ConnStatus::MustReload,
                "O jogo foi atualizado. Recarregue a página.",
                "The game was updated. Please reload the page.",
            ),
            (
                ConnStatus::Replaced,
                "Você entrou em outra janela ou dispositivo. Esta foi desconectada.",
                "You signed in from another window or device. This one was disconnected.",
            ),
        ] {
            assert_eq!(text(Lang::Pt, &status).as_deref(), Some(pt));
            assert_eq!(text(Lang::En, &status).as_deref(), Some(en));
        }
        // All is well: the count's turn.
        assert_eq!(text(Lang::Pt, &ConnStatus::Connected { protocol: 1 }), None);
    }

    #[test]
    fn gesture_and_door_texts_in_both_languages() {
        assert_eq!(t(Lang::Pt, gesture_label(Gesture::Wave)), "Acenar");
        assert_eq!(t(Lang::En, gesture_label(Gesture::Dance)), "Dance");
        assert_eq!(t(Lang::Pt, "door-entering"), "Entrando…");
        assert_eq!(t(Lang::En, "door-rejected"), "The door didn't open");
        assert_eq!(t(Lang::Pt, "gesture-group"), "Gestos");
    }

    /// The count changes on every arrival and exit: it must stay out of the
    /// live region, which holds only the connection's text.
    #[test]
    fn count_is_not_announced() {
        let html = |status, here| {
            let (status, _) = signal(status);
            let (hud, _) = signal(Hud {
                here,
                ..Hud::default()
            });
            let place = Signal::derive(|| "Praça Lambda".to_string());
            view! { <PlacePanel lang=RwSignal::new(Lang::Pt) place=place status=status hud=hud /> }
                .to_html()
        };
        let live = |html: &str| {
            html.split_once(r#"role="status""#)
                .map(|(a, b)| (a.to_string(), b.to_string()))
        };
        let (before, inside) =
            live(&html(ConnStatus::Connected { protocol: 2 }, Some(12))).unwrap();
        assert!(
            before.contains("Praça Lambda") && before.contains("12 por aqui"),
            "{before}"
        );
        assert!(!inside.contains("por aqui"), "{inside}");
        let (before, inside) = live(&html(ConnStatus::Disconnected, Some(12))).unwrap();
        assert!(!before.contains("por aqui"), "{before}");
        assert!(inside.contains("Sem conexão"), "{inside}");
    }
}
