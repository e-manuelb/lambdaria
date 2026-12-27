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

/// The download of one account. The app keeps it: a tab or a form in the
/// place of the button neither stops the file nor hides how it went. How it
/// went stays until the next press.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Download {
    login: Option<String>,
    export: Export,
    /// How many times the file was asked for.
    asked: u32,
}

impl Download {
    /// `/me` answered for the account `login`: another one hears nothing of
    /// the last one's file, and the answer still on its way is known as old.
    pub fn signed_in(&mut self, login: &str) {
        // Book ch. 6 (match): the ban screen has its button before the first
        // `/me` comes, so a file already asked for is this account's.
        match self.login.as_deref() {
            Some(last) if last == login => {}
            None => self.login = Some(login.to_string()),
            Some(_) => {
                *self = Download {
                    login: Some(login.to_string()),
                    export: Export::Idle,
                    asked: self.asked + 1,
                };
            }
        }
    }

    /// A press: the number of the request to send now, if any. One at a time,
    /// whatever the button looks like: the server refuses a second one.
    pub fn press(&mut self) -> Option<u32> {
        if self.export == Export::Running {
            return None;
        }
        self.export = Export::Running;
        self.asked += 1;
        Some(self.asked)
    }

    /// Whether request `n` is still the one waited for.
    fn waits_for(&self, n: u32) -> bool {
        n == self.asked && self.export == Export::Running
    }

    /// How request `n` went.
    fn came(&mut self, n: u32, saved: Result<(), ApiError>) {
        if self.waits_for(n) {
            self.export = match saved {
                Ok(()) => Export::Done,
                Err(error) => Export::Failed(error),
            };
        }
    }
}

/// The button, with how it went in small under it. `download` is the app's,
/// since this view may be built again while the file is on its way.
#[component]
pub fn ExportButton(lang: RwSignal<Lang>, download: RwSignal<Download>) -> impl IntoView {
    let press = Callback::new(move |()| {
        let Some(n) = download.try_update(Download::press).flatten() else {
            return;
        };
        spawn_local(async move {
            let answer = get_export(&api_base(SERVER_URL)).await;
            // Book ch. 17 (async): much can happen during an `await`. The
            // file of an account that is gone from the page is not saved.
            if download.try_with_untracked(|d| d.waits_for(n)) != Some(true) {
                return;
            }
            let saved = answer.and_then(|file| save(&file));
            let _ = download.try_update(|d| d.came(n, saved));
        });
    });
    let export = Signal::derive(move || download.with(|d| d.export));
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
        let mut download = Download::default();
        let mut n = download.press().expect("the first press asks");
        assert!(download.press().is_none(), "already on its way");
        // Both ends let the player ask again.
        for (saved, end) in [
            (Ok(()), Export::Done),
            (
                Err(ApiError::Status(503)),
                Export::Failed(ApiError::Status(503)),
            ),
        ] {
            download.came(n, saved);
            assert_eq!(download.export, end);
            n = download.press().expect("it can be asked for again");
            assert_eq!(download.export, Export::Running);
        }
    }

    /// A tab or the appeal form took the button's place, and it came back.
    #[test]
    fn a_button_built_again_still_shows_its_download() {
        let owner = Owner::new();
        owner.set();
        let download = RwSignal::new(Download::default());
        // Each call is a new button, whose own state goes with it.
        let page = || {
            Owner::new().with(|| {
                view! { <ExportButton lang=RwSignal::new(Lang::En) download=download /> }.to_html()
            })
        };
        assert!(!page().contains("aria-busy"), "{}", page());
        let n = download.try_update(Download::press).flatten().unwrap();
        for _ in 0..2 {
            assert!(page().contains("aria-busy=\"true\""), "{}", page());
        }
        download.update(|d| d.came(n, Ok(())));
        for _ in 0..2 {
            assert!(page().contains("Look in your downloads."), "{}", page());
            assert!(!page().contains("aria-busy"), "{}", page());
        }
    }

    #[test]
    fn a_download_says_nothing_to_another_account() {
        let mut download = Download::default();
        download.signed_in("lia");
        let n = download.press().unwrap();
        // `/me` was read again: the same account goes on waiting.
        download.signed_in("lia");
        assert!(download.waits_for(n));
        download.signed_in("ana");
        assert_eq!(download.export, Export::Idle);
        // Lia's file comes late: it is neither saved nor told, also while
        // Ana waits for her own.
        assert!(!download.waits_for(n));
        let own = download.press().unwrap();
        assert!(!download.waits_for(n) && download.waits_for(own));
        download.came(n, Err(ApiError::Network));
        assert_eq!(download.export, Export::Running);
        download.came(own, Ok(()));
        assert_eq!(download.export, Export::Done);
        // Nor does it stay for the next account.
        download.signed_in("lia");
        assert_eq!(download.export, Export::Idle);
    }

    /// The ban screen offers the file before `/me` says whose it is.
    #[test]
    fn a_press_before_the_first_me_is_not_lost() {
        for saved in [Ok(()), Err(ApiError::Network)] {
            let mut download = Download::default();
            let n = download.press().expect("the first press asks");
            download.signed_in("lia");
            assert_eq!(download.export, Export::Running);
            assert!(download.waits_for(n), "its file is still saved");
            download.came(n, saved);
            let end = saved.map_or_else(Export::Failed, |()| Export::Done);
            assert_eq!(download.export, end);
            // Known from now on: another account still starts anew.
            download.signed_in("ana");
            assert_eq!(download.export, Export::Idle);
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
