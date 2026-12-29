//! The page's own window while a program that it downloads is on its way, or
//! when it did not come: the moderation panel (`ui/panel_window.rs`), the
//! project panel (`ui/project_window.rs`) and the windows of a group
//! (`ui/group_window.rs`).
//!
//! The window looks like the panel's own, so nothing jumps when it arrives:
//! approved reference `briefs/m9-moderation/carga`. It uses the styles of
//! `report.css` and `moderation.css`.

use leptos::html;
use leptos::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::HtmlElement;

use crate::file_door::{Why, Window};
use crate::i18n::{Lang, t};
use crate::ui::focus::{hold_focus, window_keys};
use crate::ui::icon::Icon;
use crate::ui::parts::{Button, EmptyState, Mark, Panel, TitleBar};

/// What differs between the windows of two programs.
#[derive(Debug, Clone, Copy)]
pub struct Look {
    /// The key of the title.
    pub title: &'static str,
    pub icon: Icon,
    /// The ids of the window, of its title and of what it says. The panel's
    /// own are others, as for a moment both windows may be on the page.
    pub dialog_id: &'static str,
    pub title_id: &'static str,
    pub state_id: &'static str,
}

impl Look {
    /// Brings the focus to the window, after the page has drawn the change.
    pub fn focus(self) {
        request_animation_frame(move || {
            let dialog = document().get_element_by_id(self.dialog_id);
            if let Some(dialog) = dialog.and_then(|el| el.dyn_into::<HtmlElement>().ok()) {
                let _ = dialog.focus();
            }
        });
    }
}

/// The window, over a veil, while there is no panel to show. `unsent`: a text
/// waits in the chat's field, and a new page would lose it.
#[component]
pub fn LoadWindow(
    lang: RwSignal<Lang>,
    look: Look,
    /// The key of the title, where it changes with what is on its way; else
    /// it is the look's.
    #[prop(optional)]
    title: Option<Signal<&'static str>>,
    #[prop(into)] state: Signal<Window>,
    #[prop(into)] unsent: Signal<bool>,
    on_close: Callback<()>,
    on_retry: Callback<()>,
) -> impl IntoView {
    // Book ch. 13 (closures): `unwrap_or_else` runs its closure only when there
    // is no title of its own.
    let title = title.unwrap_or_else(|| Signal::derive(move || look.title));
    // Rebuilt only when it opens or closes: what it says changes inside it,
    // so the focus stays where it is.
    let drawn = Memo::new(move |_| state.get().is_the_pages());
    let why = Memo::new(move |_| match state.get() {
        Window::Failed(why) => Some(why),
        _ => None,
    });
    // Only when the player asks: a page never loads itself again.
    let on_reload = Callback::new(|()| {
        let _ = window().location().reload();
    });
    move || {
        drawn.get().then(|| {
            // The window has the focus from the first moment, so no key
            // reaches the game.
            let dialog = NodeRef::<html::Div>::new();
            dialog.on_load(|dialog| {
                let _ = dialog.focus();
            });
            // Tab goes round in it, and comes back from the page behind.
            hold_focus(dialog);
            view! {
                <div class="report-veil" on:click=move |_| on_close.run(())></div>
                <div class="report">
                    <div class="report-box mod-wide" id=look.dialog_id role="dialog" aria-modal="true"
                        aria-labelledby=look.title_id
                        aria-describedby=look.state_id tabindex="-1"
                        node_ref=dialog on:keydown=move |e| window_keys(dialog, &e)>
                        <Panel>
                            <Inside lang=lang look=look title=title why=why unsent=unsent
                                on_close=on_close on_retry=on_retry on_reload=on_reload />
                        </Panel>
                    </div>
                </div>
            }
        })
    }
}

/// What the window says. `why` is `None` while the panel is on its way.
#[component]
fn Inside(
    lang: RwSignal<Lang>,
    look: Look,
    title: Signal<&'static str>,
    #[prop(into)] why: Signal<Option<Why>>,
    unsent: Signal<bool>,
    on_close: Callback<()>,
    on_retry: Callback<()>,
    on_reload: Callback<()>,
) -> impl IntoView {
    let label = move |key: &'static str| Signal::derive(move || t(lang.get(), key));
    let text = move |key: &'static str| move || t(lang.get(), key);
    let state = move || match why.get() {
        None => view! {
            <EmptyState mark=Mark::Loading>{text("account-hidden-loading")}</EmptyState>
        }
        .into_any(),
        Some(Why::Slow | Why::Broken) => view! {
            <EmptyState mark=Mark::Icon(Icon::Offline)>{text("mod-panel-failed")}</EmptyState>
        }
        .into_any(),
        Some(Why::OtherVersion) => view! {
            <EmptyState mark=Mark::Icon(Icon::Info)>
                {text("status-must-reload")}
                {move || unsent.get().then(|| view! {
                    <p class="report-small">{text("mod-panel-draft-lost")}</p>
                })}
            </EmptyState>
        }
        .into_any(),
    };
    let button = move || {
        let (key, on_press) = match why.get()? {
            Why::Slow | Why::Broken => ("lessons-retry", on_retry),
            Why::OtherVersion => ("mod-panel-reload", on_reload),
        };
        Some(view! {
            <div class="mod-again">
                <Button label=label(key) icon=Icon::Again on_press=on_press />
            </div>
        })
    };
    view! {
        <TitleBar title=Signal::derive(move || t(lang.get(), title.get())) icon=look.icon id=look.title_id
            close_label=label("dialog-close") on_close=on_close />
        <div class="ui-scroll report-body">
            // Always on the page: a screen reader reads a change inside a
            // status, not a status that has just come.
            <div role="status" id=look.state_id>{state}</div>
            {button}
        </div>
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;
    use crate::ui::{group_window, panel_window, project_window};

    const LOOKS: [Look; 3] = [panel_window::LOOK, project_window::LOOK, group_window::LOOK];

    fn html(look: Look, lang: Lang, why: Option<Why>, unsent: bool) -> String {
        let owner = Owner::new();
        owner.set();
        let nothing = Callback::new(|()| ());
        view! {
            <Inside lang=RwSignal::new(lang) look=look title=Signal::derive(move || look.title)
                why=Signal::derive(move || why)
                unsent=Signal::derive(move || unsent) on_close=nothing on_retry=nothing
                on_reload=nothing />
        }
        .to_html()
    }

    const EVERY_WHY: [Option<Why>; 4] = [
        None,
        Some(Why::Slow),
        Some(Why::Broken),
        Some(Why::OtherVersion),
    ];

    #[test]
    fn each_state_says_its_text_and_has_its_button() {
        let texts = [
            (
                Lang::Pt,
                "Não deu para carregar o painel.",
                "Tentar de novo",
                "O jogo foi atualizado. Recarregue a página.",
                "Recarregar a página",
            ),
            (
                Lang::En,
                "Could not load the panel.",
                "Try again",
                "The game was updated. Please reload the page.",
                "Reload the page",
            ),
        ];
        for (lang, failed, retry, updated, reload) in texts {
            // Every state of every window.
            for (look, why) in LOOKS
                .iter()
                .flat_map(|look| EVERY_WHY.map(|why| (*look, why)))
            {
                let html = html(look, lang, why, false);
                let broke = matches!(why, Some(Why::Slow | Why::Broken));
                let other = why == Some(Why::OtherVersion);
                for (text, shown) in [
                    (t(lang, "account-hidden-loading").as_str(), why.is_none()),
                    (failed, broke),
                    // Another version comes again however often it is asked
                    // for, so there it is never offered.
                    (retry, broke),
                    (updated, other),
                    (reload, other),
                ] {
                    assert_eq!(
                        html.contains(text),
                        shown,
                        "{lang:?} {why:?} {text}: {html}"
                    );
                }
                // The title, and the way out.
                assert!(html.contains(&t(lang, look.title)), "{html}");
                assert!(html.contains(&t(lang, "dialog-close")), "{html}");
            }
        }
    }

    /// Two windows may be on the page at once.
    #[test]
    fn the_windows_share_no_id() {
        let ids: Vec<&str> = LOOKS
            .iter()
            .flat_map(|look| [look.dialog_id, look.title_id, look.state_id])
            .collect();
        // Book ch. 8 (hash sets): a set keeps each value once.
        let once: HashSet<&str> = ids.iter().copied().collect();
        assert_eq!(once.len(), ids.len(), "{ids:?}");
        let titles = LOOKS.map(|look| t(Lang::En, look.title));
        assert_eq!(HashSet::from(titles).len(), LOOKS.len());
    }

    #[test]
    fn a_new_page_warns_of_an_unsent_text_only_when_there_is_one() {
        for lang in [Lang::Pt, Lang::En] {
            for why in EVERY_WHY {
                for unsent in [false, true] {
                    let warned = html(LOOKS[0], lang, why, unsent)
                        .contains(&t(lang, "mod-panel-draft-lost"));
                    let expected = unsent && why == Some(Why::OtherVersion);
                    assert_eq!(warned, expected, "{lang:?} {why:?} {unsent}");
                }
            }
        }
    }
}
