//! The entry screen: the 16+ box, "Sign in with GitHub", "Play as guest",
//! the language choice and the links, in a card over the darkened plaza
//! (reference `chat-ui.html?screen=entry`). A login that came back with
//! `?login=<code>` shows its banner at the top of the card
//! (`accounts-extra.html?screen=entry&err=...`).

use leptos::prelude::*;

use crate::api::{api_base, github_start_url};
use crate::i18n::{Lang, t};
use crate::net::SERVER_URL;
use crate::start::{CONNECTING_MS, connecting_key, waiting_key};
use crate::ui::{Banner, CheckIcon, LangChoice, Logo};

/// Why a GitHub login did not go through: the server's `?login=` codes
/// (`LoginRefusal` in `crates/server/src/auth/mod.rs`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LoginError {
    /// The player said no on GitHub's page.
    Cancelled,
    /// The account is not on the staging allowlist.
    NotAllowed,
    /// The GitHub account is banned, though its account here was deleted.
    Banned,
    /// The server has no GitHub login configured.
    Unavailable,
    /// Anything else, including a code this client does not know.
    Failed,
}

impl LoginError {
    /// The error for a `login=` code. Unknown codes are a generic failure,
    /// so whatever the address bar holds, only a translated text shows.
    pub fn from_code(code: &str) -> LoginError {
        match code {
            "cancelled" => LoginError::Cancelled,
            "not_allowed" => LoginError::NotAllowed,
            "banned" => LoginError::Banned,
            "unavailable" => LoginError::Unavailable,
            _ => LoginError::Failed,
        }
    }

    /// The Fluent key of the banner's text.
    pub fn key(self) -> &'static str {
        match self {
            LoginError::Cancelled => "login-error-cancelled",
            LoginError::NotAllowed => "login-error-allowlist",
            LoginError::Banned => "login-error-banned",
            LoginError::Unavailable => "login-error-unavailable",
            LoginError::Failed => "login-error-generic",
        }
    }
}

/// The darkened plaza while the server says who this browser is. After a
/// second without an answer, it says that it is connecting.
#[component]
pub fn Connecting(lang: RwSignal<Lang>) -> impl IntoView {
    // Only the one moment that changes what is said is told.
    let waited = RwSignal::new(0);
    set_timeout(
        // `try_`: the answer may have come, and this screen gone.
        move || {
            let _ = waited.try_set(CONNECTING_MS);
        },
        std::time::Duration::from_millis(u64::from(CONNECTING_MS)),
    );
    connecting(lang, waited.into())
}

/// `Connecting` with its wait from outside, for the tests. The region is
/// there from the start, so a screen reader notices its text.
fn connecting(lang: RwSignal<Lang>, waited: Signal<u32>) -> impl IntoView {
    let text = move || connecting_key(waited.get()).map(|key| t(lang.get(), key));
    view! {
        <div class="entry">
            <p class="ewait" role="status">{text}</p>
        </div>
    }
}

/// A banner at the top of the entry card.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Notice {
    Login(LoginError),
    /// The session ended (the server answered 401 to a signed-in call).
    Expired,
    /// "Sign out" on the profile (M2 Task 18).
    SignedOut,
    /// "Delete my account" went through (M2 Task 18).
    Deleted,
    /// The account was banned (M9). Not a banner: the page opens on the ban
    /// screen (`ui/sanction.rs`).
    Banned,
}

/// The URL parameters the page reads once and then removes: the server's
/// `login=`, and the client's own `left=` and `lang=` (see [`leave_query`]).
pub const ONE_TIME_PARAMS: [&str; 3] = ["login", "left", "lang"];

impl Notice {
    /// The notice a page address carries, if any: the server's
    /// `?login=<code>`, or the client's own `?left=<code>` after leaving
    /// an account.
    pub fn from_query(query: &str) -> Option<Notice> {
        if let Some(code) = super::query_param(query, "login") {
            return Some(Notice::Login(LoginError::from_code(code)));
        }
        // An unknown `left=` code shows nothing: no text is made up.
        match super::query_param(query, "left")? {
            "signed_out" => Some(Notice::SignedOut),
            "deleted" => Some(Notice::Deleted),
            "expired" => Some(Notice::Expired),
            "banned" => Some(Notice::Banned),
            _ => None,
        }
    }

    /// The `left=` code of a notice the client gives itself, or `None`
    /// for the server's login notices.
    fn left_code(self) -> Option<&'static str> {
        match self {
            Notice::Login(_) => None,
            Notice::Expired => Some("expired"),
            Notice::SignedOut => Some("signed_out"),
            Notice::Deleted => Some("deleted"),
            Notice::Banned => Some("banned"),
        }
    }

    pub fn key(self) -> &'static str {
        match self {
            Notice::Login(error) => error.key(),
            Notice::Expired => "signed-out-expired",
            Notice::SignedOut => "signed-out-by-you",
            Notice::Deleted => "signed-out-deleted",
            Notice::Banned => "sanction-ban-title",
        }
    }

    /// Information (blue) rather than an error (orange): a cancelled login
    /// and an ended session are not failures.
    pub fn is_info(self) -> bool {
        !matches!(
            self,
            Notice::Login(
                LoginError::NotAllowed
                    | LoginError::Banned
                    | LoginError::Unavailable
                    | LoginError::Failed
            )
        )
    }
}

/// The page query to reload with after leaving the account (sign out,
/// delete, or a session found ended): the entry screen, from a fresh
/// start, shows `notice` in `lang`. Other parameters (such as the local
/// `?dev`) are kept.
///
/// A reload rather than a switch of screens: the game's connection, the
/// chat and the scene all start again as a guest's, so nothing of the
/// account stays in the page.
pub fn leave_query(query: &str, notice: Notice, lang: Lang) -> String {
    // Book ch. 13 (iterators): `fold` threads the query through each
    // removal in turn.
    let kept = ONE_TIME_PARAMS
        .iter()
        .fold(query.to_string(), |q, name| super::query_without(&q, name));
    let Some(code) = notice.left_code() else {
        return kept;
    };
    let ours = format!("left={code}&lang={}", lang.tag());
    if kept.is_empty() {
        format!("?{ours}")
    } else {
        format!("{kept}&{ours}")
    }
}

/// Both buttons stay disabled until the 16+ box is ticked: the box covers
/// the account and the guest alike (the reference's choice 1).
pub fn buttons_disabled(age_confirmed: bool) -> bool {
    !age_confirmed
}

/// The entry screen. `login_available` is what `GET /me` said; when the
/// server has no GitHub login, the GitHub button shows the "unavailable"
/// banner instead of leaving the game for an error page. `on_guest` runs
/// when the player chooses to play as a guest.
#[component]
pub fn Entry(
    lang: RwSignal<Lang>,
    login_available: Signal<bool>,
    notice: RwSignal<Option<Notice>>,
    /// "Play as guest" waits for the server to say who this browser is.
    #[prop(into)]
    waiting: Signal<bool>,
    /// The server did not answer the last time it was asked.
    #[prop(into)]
    silent: Signal<bool>,
    on_guest: Callback<()>,
) -> impl IntoView {
    let (age, set_age) = signal(false);
    let base = api_base(SERVER_URL);
    let github_url = base.clone();
    let github = move |_| {
        if !login_available.get_untracked() {
            notice.set(Some(Notice::Login(LoginError::Unavailable)));
            return;
        }
        notice.set(None);
        let url = github_start_url(&github_url, lang.get_untracked());
        let _ = window().location().set_href(&url);
    };
    let guest = move |_| {
        notice.set(None);
        on_guest.run(());
    };
    view! {
        <div class="entry" role="dialog" aria-modal="true" aria-labelledby="entry-title">
            <div class="ecard">
                <div class="brand">
                    <Logo />
                    <h1 id="entry-title">{move || t(lang.get(), "app-title")}</h1>
                    <p class="tag">{move || t(lang.get(), "entry-tagline")}</p>
                </div>
                // Book ch. 6 (`Option` in a view): `None` renders nothing;
                // `Some(notice)` renders its banner.
                {move || notice.get().map(|n| view! { <Banner lang=lang key=n.key() info=n.is_info() /> })}
                <label class="chk">
                    <input
                        type="checkbox"
                        prop:checked=move || age.get()
                        on:change=move |ev| set_age.set(event_target_checked(&ev))
                    />
                    <span class="box"><CheckIcon /></span>
                    <span>{move || t(lang.get(), "entry-age")}</span>
                </label>
                <button
                    type="button"
                    class="btn primary gh"
                    disabled=move || buttons_disabled(age.get())
                    on:click=github
                >
                    // A door with an arrow going in: a neutral sign-in icon,
                    // not GitHub's mark (the reference's choice 4).
                    <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"
                        stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                        <path d="M10 4h8.5v16H10"></path>
                        <path d="M4 12h10M10.5 8.5 14 12l-3.5 3.5"></path>
                    </svg>
                    <span>{move || t(lang.get(), "entry-github")}</span>
                </button>
                <button
                    type="button"
                    class="btn ghost"
                    disabled=move || buttons_disabled(age.get()) || waiting.get()
                    aria-busy=move || waiting.get().then_some("true")
                    on:click=guest
                >
                    <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"
                        stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                        <circle cx="12" cy="8.5" r="3.5"></circle>
                        <path d="M5 20c.8-3.8 3.6-6 7-6s6.2 2.2 7 6"></path>
                    </svg>
                    <span>{move || t(lang.get(), "entry-guest")}</span>
                </button>
                // The region stays on the page, so its text is read aloud
                // when it comes.
                <p class="fine center" role="status">
                    {move || {
                        let news = waiting_key(waiting.get(), silent.get());
                        t(lang.get(), news.unwrap_or("entry-guest-note"))
                    }}
                </p>
                {dev::sign_in(lang, age, base)}
                <footer class="efoot">
                    <LangChoice lang=lang />
                    // The legal pages open over this card (`ui/legal.rs`),
                    // so "Back" finds it as it was left.
                    <nav class="links">
                        <a href="#privacy">{move || t(lang.get(), "link-privacy")}</a>
                        <span aria-hidden="true">"·"</span>
                        <a href="#terms">{move || t(lang.get(), "link-terms")}</a>
                    </nav>
                </footer>
            </div>
        </div>
    }
}

/// The test sign-in, for a local server built with `--features dev-login`
/// (`GET /auth/dev?login=<name>`, which signs in a fake user and sends the
/// browser back to the client). Only a debug build (`trunk serve`) has it,
/// and only with `?dev` in the address, so the screen looks as drawn
/// otherwise. A release build compiles the other `dev` module below, which
/// has nothing.
#[cfg(debug_assertions)]
mod dev {
    use leptos::prelude::*;

    use crate::i18n::{Lang, t};
    use crate::ui::query_param;

    pub fn sign_in(lang: RwSignal<Lang>, age: ReadSignal<bool>, base: String) -> Option<AnyView> {
        let query = window().location().search().unwrap_or_default();
        query_param(&query, "dev")?;
        let (login, set_login) = signal(String::from("alice"));
        let go = move |_| {
            // The login goes into a URL, so it is percent-encoded.
            let login = web_sys::js_sys::encode_uri_component(&login.get_untracked());
            let url = format!("{base}/auth/dev?login={login}");
            let _ = window().location().set_href(&url);
        };
        Some(
            view! {
                <div class="dev">
                    <label class="fl" for="dev-login">{move || t(lang.get(), "dev-login-name")}</label>
                    <input
                        id="dev-login"
                        class="tin"
                        prop:value=move || login.get()
                        on:input=move |ev| set_login.set(event_target_value(&ev))
                    />
                    <button
                        type="button"
                        class="btn ghost"
                        disabled=move || !age.get() || login.get().trim().is_empty()
                        on:click=go
                    >
                        {move || t(lang.get(), "dev-login")}
                    </button>
                </div>
            }
            .into_any(),
        )
    }
}

/// A release build: no test sign-in.
#[cfg(not(debug_assertions))]
mod dev {
    use leptos::prelude::*;

    use crate::i18n::Lang;

    pub fn sign_in(_: RwSignal<Lang>, _: ReadSignal<bool>, _: String) -> Option<AnyView> {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn buttons_disabled_until_age_checked() {
        assert!(buttons_disabled(false));
        assert!(!buttons_disabled(true));
    }

    #[test]
    fn login_error_code_maps_to_key() {
        let cases = [
            ("cancelled", "login-error-cancelled", true),
            ("not_allowed", "login-error-allowlist", false),
            ("banned", "login-error-banned", false),
            ("unavailable", "login-error-unavailable", false),
            ("failed", "login-error-generic", false),
            // Anything else in the address bar is a generic failure.
            ("", "login-error-generic", false),
            ("<script>", "login-error-generic", false),
        ];
        for (code, key, info) in cases {
            let notice = Notice::from_query(&format!("?login={code}")).expect(code);
            assert_eq!(notice.key(), key, "{code:?}");
            assert_eq!(notice.is_info(), info, "{code:?}");
        }
        assert_eq!(Notice::from_query("?dev"), None);
        assert_eq!(Notice::Expired.key(), "signed-out-expired");
    }

    #[test]
    fn a_slow_start_says_that_it_connects() {
        for (lang, text) in [(Lang::Pt, "Conectando…"), (Lang::En, "Connecting…")] {
            Owner::new().with(|| {
                let html = |waited: u32| {
                    let waited = Signal::derive(move || waited);
                    connecting(RwSignal::new(lang), waited).to_html()
                };
                // A quick answer: no text to flash by.
                for waited in [0, 300] {
                    let page = html(waited);
                    assert!(!page.contains(text), "{lang:?} {waited}: {page}");
                    assert!(page.contains("role=\"status\""), "{page}");
                }
                // A slow one, and nearly as late as the entry screen, which
                // comes after eight seconds.
                for waited in [2_000, 7_900] {
                    let page = html(waited);
                    assert!(page.contains(text), "{lang:?} {waited}: {page}");
                }
            });
        }
    }

    #[test]
    fn leaving_the_account_reloads_to_the_entry_notice() {
        let q = leave_query("", Notice::SignedOut, Lang::Pt);
        assert_eq!(q, "?left=signed_out&lang=pt");
        assert_eq!(Notice::from_query(&q), Some(Notice::SignedOut));
        // Other parameters stay; an old notice and language go.
        let q = leave_query("?dev&left=expired&lang=pt", Notice::Deleted, Lang::En);
        assert_eq!(q, "?dev&left=deleted&lang=en");
        assert_eq!(Notice::from_query(&q), Some(Notice::Deleted));
        assert_eq!(
            Notice::from_query(&leave_query("", Notice::Expired, Lang::En)),
            Some(Notice::Expired)
        );
        // Unknown codes show nothing.
        assert_eq!(Notice::from_query("?left=whatever"), None);
        for notice in [Notice::SignedOut, Notice::Deleted, Notice::Expired] {
            assert!(notice.is_info(), "{notice:?}");
        }
        assert_eq!(Notice::SignedOut.key(), "signed-out-by-you");
        assert_eq!(Notice::Deleted.key(), "signed-out-deleted");
    }
}
