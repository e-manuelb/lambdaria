//! "Download my data", the same in the profile and on the ban screen. The
//! file is fetched and then saved, so whatever the server answers, the
//! player stays where they are and reads what happened.

use leptos::prelude::*;
use leptos::task::spawn_local;
use wasm_bindgen::{JsCast, JsValue};
use web_sys::js_sys::Array;
use web_sys::{Blob, BlobPropertyBag, HtmlElement, Url};

use crate::api::{ApiError, ExportFile, api_base, export_error_key, get_export};
use crate::i18n::{Lang, t};
use crate::net::SERVER_URL;
use crate::ui::icon::{Glyph, Icon};
use crate::ui::parts::Button;

/// Where the download is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Export {
    #[default]
    Idle,
    Running,
    Done,
    Failed(ApiError),
}

impl Export {
    /// A press: whether to ask for the file now. One at a time, whatever the
    /// button looks like: the server refuses a second one.
    pub fn press(&mut self) -> bool {
        let start = *self != Export::Running;
        *self = Export::Running;
        start
    }

    /// The Fluent key of what is told, and whether it is a failure.
    fn news(self) -> Option<(&'static str, bool)> {
        match self {
            Export::Idle => None,
            Export::Running => Some(("account-export-running", false)),
            Export::Done => Some(("account-export-done", false)),
            Export::Failed(error) => Some((export_error_key(error), true)),
        }
    }
}

/// The button, with how it went in small under it.
#[component]
pub fn ExportButton(lang: RwSignal<Lang>) -> impl IntoView {
    let export = RwSignal::new(Export::default());
    let press = Callback::new(move |()| {
        // Book ch. 17 (async): the button may be gone when the file comes,
        // so the signal is only touched with `try_`.
        if export.try_update(Export::press) != Some(true) {
            return;
        }
        spawn_local(async move {
            let saved = get_export(&api_base(SERVER_URL))
                .await
                .and_then(|file| save(&file));
            let _ = export.try_set(match saved {
                Ok(()) => Export::Done,
                Err(error) => Export::Failed(error),
            });
        });
    });
    view! { <ExportView lang=lang export=export on_press=press /> }
}

/// `ExportButton` with its state from outside, for the tests.
#[component]
fn ExportView(
    lang: RwSignal<Lang>,
    #[prop(into)] export: Signal<Export>,
    on_press: Callback<()>,
) -> impl IntoView {
    let line = move |failure: bool| {
        let (key, _) = export.get().news().filter(|(_, bad)| *bad == failure)?;
        let icon = match export.get() {
            Export::Running => Icon::Hourglass,
            Export::Failed(_) => Icon::Warn,
            Export::Idle | Export::Done => Icon::Check,
        };
        Some(view! { <Glyph icon=icon /><span>{t(lang.get(), key)}</span> })
    };
    // Both regions stay on the page, so a screen reader notices the text
    // when it comes.
    view! {
        <div class="exp prof-wide">
            <Button label=Signal::derive(move || t(lang.get(), "account-export"))
                icon=Icon::Download on_press=on_press
                busy=Signal::derive(move || export.get() == Export::Running) />
            <p class="sanc-went" role="status">{move || line(false)}</p>
            <p class="sanc-went bad" role="alert">{move || line(true)}</p>
        </div>
    }
}

/// Hands the file to the browser, as a press on a link to it would.
fn save(file: &ExportFile) -> Result<(), ApiError> {
    // Book ch. 9 (`?`): any of these the browser refuses is a file that
    // was not saved.
    write(file).map_err(|_| ApiError::BadBody)
}

fn write(file: &ExportFile) -> Result<(), JsValue> {
    let options = BlobPropertyBag::new();
    options.set_type("application/json");
    let parts = Array::of1(&JsValue::from_str(&file.json));
    let blob = Blob::new_with_str_sequence_and_options(&parts, &options)?;
    let url = Url::create_object_url_with_blob(&blob)?;
    let clicked = click_link(&url, &file.name);
    // The address keeps the whole file in memory until it is given back.
    // Not at once: some browsers only start to read it after the click.
    set_timeout(
        move || drop(Url::revoke_object_url(&url)),
        std::time::Duration::from_secs(60),
    );
    clicked
}

fn click_link(url: &str, name: &str) -> Result<(), JsValue> {
    let link: HtmlElement = document().create_element("a")?.dyn_into()?;
    link.set_attribute("href", url)?;
    link.set_attribute("download", name)?;
    // Some browsers ignore the click of a link that is not on the page.
    let body = document().body().ok_or(JsValue::NULL)?;
    body.append_child(&link)?;
    link.click();
    link.remove();
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_second_press_waits_for_the_first() {
        let mut export = Export::default();
        assert!(export.press());
        assert_eq!(export, Export::Running);
        assert!(!export.press(), "already on its way");
        // Both ends let the player ask again.
        for end in [Export::Done, Export::Failed(ApiError::Status(503))] {
            export = end;
            assert!(export.press(), "{end:?}");
        }
    }

    #[test]
    fn a_refused_export_says_why_and_stays() {
        let html = |lang: Lang, export: Export| {
            Owner::new().with(|| {
                view! {
                    <ExportView lang=RwSignal::new(lang) export=Signal::derive(move || export)
                        on_press=Callback::new(|()| ()) />
                }
                .to_html()
            })
        };
        for (error, pt, en) in [
            (
                ApiError::Status(401),
                "Sua sessão acabou.",
                "Your session ended.",
            ),
            (
                ApiError::Status(403),
                "O servidor recusou",
                "The server refused",
            ),
            (
                ApiError::Status(500),
                "Não deu para preparar",
                "make your file",
            ),
            (ApiError::Status(503), "está ocupado", "server is busy"),
            (
                ApiError::Network,
                "O arquivo não veio.",
                "The file did not come.",
            ),
        ] {
            for (lang, text) in [(Lang::Pt, pt), (Lang::En, en)] {
                let page = html(lang, Export::Failed(error));
                assert!(page.contains(text), "{error:?} {lang:?}: {page}");
                // A link would leave the game for the server's error.
                assert!(!page.contains("href"), "{page}");
                assert!(!page.contains("aria-busy=\"true\""), "{page}");
            }
        }
        let busy = html(Lang::En, Export::Running);
        assert!(busy.contains("aria-busy=\"true\""), "{busy}");
        assert!(html(Lang::En, Export::Done).contains("Look in your downloads."));
    }
}
