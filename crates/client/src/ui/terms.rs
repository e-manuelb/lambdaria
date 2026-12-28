//! The screen of an account that accepted an older version of the terms (M9
//! Task 19, ADR 049): what changed in short, both documents, and "I have read
//! and accept". Until then the account plays as a guest, and what it may
//! still do (its data, its deletion) is here, as on the ban screen, because a
//! guest has no profile.
//!
//! The server decides: it refuses any version but its own, and `GET /me` says
//! whether this screen comes at all.

use leptos::html;
use leptos::prelude::*;
use leptos::task::spawn_local;
use web_sys::KeyboardEvent;

use crate::api::{self, Me, ProfileRefusal, api_base};
use crate::i18n::{Lang, t};
use crate::net::SERVER_URL;
use crate::ui::Banner;
use crate::ui::entry::Notice;
use crate::ui::export::{Download, ExportButton};
use crate::ui::icon::{Glyph, Icon};
use crate::ui::parts::{Button, ButtonKind};
use crate::ui::profile::{DeleteQuestion, DeleteStep, ProfileState};
use crate::ui::sanction::keep_keys;

/// What changed, in short: the Fluent key of each line. A line may only say
/// what `docs/legal/terms.*.md` has, so it changes with them.
const SUMMARY: [&str; 1] = ["terms-summary-name"];

/// How the acceptance goes. The page keeps it, not the view, so a screen that
/// is built again still says why the last one failed.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct TermsForm {
    /// Why the last one was refused, until it is sent again.
    refusal: Option<ProfileRefusal>,
    sending: bool,
}

impl TermsForm {
    /// The player accepts. `false` while the last press is still on its way:
    /// a double press sends once.
    pub fn start(&mut self) -> bool {
        if self.sending {
            return false;
        }
        *self = TermsForm {
            refusal: None,
            sending: true,
        };
        true
    }

    /// The server did not take it; the player may press again.
    pub fn refused(&mut self, why: ProfileRefusal) {
        *self = TermsForm {
            refusal: Some(why),
            sending: false,
        };
    }

    /// The screen opens again. It only opens for an account that is not
    /// banned, so a ban that refused the last press is over.
    pub fn opened(&mut self) {
        if self.refusal == Some(ProfileRefusal::Banned) {
            self.refusal = None;
        }
    }

    /// The text over the buttons.
    // Book ch. 6 (`Option::map`): no refusal, no text.
    pub fn banner(&self) -> Option<&'static str> {
        self.refusal.map(ProfileRefusal::key)
    }
}

/// The screen. `on_accepted` goes on with the account as the server saved it;
/// `on_signed_out` when the session has ended, and `on_banned` when the
/// account was banned meanwhile.
#[component]
pub fn Terms(
    lang: RwSignal<Lang>,
    form: RwSignal<TermsForm>,
    on_accepted: Callback<Me>,
    on_guest: Callback<()>,
    on_signed_out: Callback<()>,
    on_banned: Callback<()>,
    /// The question before the account goes, as on the ban screen.
    delete: ProfileState,
    on_leave: Callback<Notice>,
    /// "Download my data": the profile's, so it goes on in the game.
    download: RwSignal<Download>,
) -> impl IntoView {
    form.update(TermsForm::opened);
    let window = NodeRef::<html::Div>::new();
    let title = NodeRef::<html::H1>::new();
    // An answer that comes after this screen has nowhere to show its error.
    delete.open.set(true);
    on_cleanup(move || {
        let _ = delete.open.try_set(false);
    });
    let asking = Memo::new(move |_| delete.step.get().asking());
    // The title takes the focus as the screen opens and when the delete
    // question goes; the question's window as it comes.
    Effect::new(move |_| {
        if asking.get() {
            if let Some(window) = window.get() {
                let _ = window.focus();
            }
        } else if let Some(title) = title.get() {
            let _ = title.focus();
        }
    });
    let on_keys = move |e: KeyboardEvent| {
        let on_question = matches!(delete.step.get_untracked(), DeleteStep::Confirming { .. });
        // Escape leaves the question, never the screen. It goes on to the
        // page, for a document open over this.
        if e.key() == "Escape" && on_question {
            e.stop_propagation();
            delete.back_from_delete();
        }
        keep_keys(&e);
    };
    let back = Callback::new(move |()| {
        if delete.step.get_untracked() != DeleteStep::Deleting {
            delete.back_from_delete();
        }
    });
    let on_accept = Callback::new(move |()| {
        if form.try_update(TermsForm::start) != Some(true) {
            return;
        }
        spawn_local(async move {
            match api::accept_terms(&api_base(SERVER_URL)).await {
                Ok(me) => {
                    form.set(TermsForm::default());
                    on_accepted.run(me);
                }
                Err(ProfileRefusal::SignedOut) => {
                    // The next account here starts without a refusal.
                    form.set(TermsForm::default());
                    on_signed_out.run(());
                }
                Err(why) => {
                    form.update(|form| form.refused(why));
                    if why == ProfileRefusal::Banned {
                        on_banned.run(());
                    }
                }
            }
        });
    });
    let on_delete = Callback::new(move |()| {
        delete.error.set(None);
        delete.step.update(|s| *s = s.press_delete());
    });
    let inside = move || {
        if asking.get() {
            view! {
                <div class="ui-panel entry-card">
                    <DeleteQuestion lang=lang state=delete on_close=back on_leave=on_leave />
                </div>
            }
            .into_any()
        } else {
            view! {
                <TermsCard lang=lang form=form title=title download=download on_accept=on_accept
                    on_guest=on_guest on_delete=on_delete />
            }
            .into_any()
        }
    };
    view! {
        <div class="entry" role="dialog" tabindex="-1" node_ref=window
            aria-labelledby=move || if asking.get() { "prof-title" } else { "entry-title" }
            on:keydown=on_keys>
            {inside}
        </div>
    }
}

/// The card itself, without what needs a browser, so tests can draw it.
#[component]
fn TermsCard(
    lang: RwSignal<Lang>,
    form: RwSignal<TermsForm>,
    title: NodeRef<html::H1>,
    download: RwSignal<Download>,
    on_accept: Callback<()>,
    on_guest: Callback<()>,
    on_delete: Callback<()>,
) -> impl IntoView {
    let text = move |key: &'static str| move || t(lang.get(), key);
    let label = move |key: &'static str| Signal::derive(text(key));
    let sending = Signal::derive(move || form.with(|form| form.sending));
    // A memo: a refusal that did not change is not announced again.
    let banner = Memo::new(move |_| form.with(TermsForm::banner));
    let summary = SUMMARY
        .map(|key| view! { <li>{text(key)}</li> })
        .collect_view();
    view! {
        <div class="ui-panel entry-card entry-first">
            // As in the two forms: the text scrolls on a short phone, and the
            // buttons stay below it.
            <div class="ui-scroll entry-fields">
                <div class="rename-title">
                    <Glyph icon=Icon::Doc />
                    <h1 id="entry-title" class="ui-title" tabindex="-1" node_ref=title>
                        {text("terms-changed-title")}
                    </h1>
                </div>
                <p class="entry-lead">{text("terms-changed-lead")}</p>
                <ul class="terms-summary">{summary}</ul>
                <p class="entry-links">
                    <a href="#terms">{text("link-terms")}</a>
                    <a href="#privacy">{text("first-privacy-link")}</a>
                </p>
                <p class="entry-small">{text("terms-guest")}</p>
                <div class="sanc-acts">
                    <ExportButton lang=lang download=download />
                    <Button label=label("account-delete") icon=Icon::Trash
                        kind=ButtonKind::Danger disabled=sending on_press=on_delete />
                </div>
            </div>
            <div class="entry-start">
                {move || {
                    banner.get().map(|key| view! { <Banner lang=lang key=key info=false /> })
                }}
                <div class="rename-acts">
                    <Button label=label("sanction-guest") disabled=sending on_press=on_guest />
                    <Button label=label("terms-accept") icon=Icon::Check kind=ButtonKind::Main
                        busy=sending on_press=on_accept />
                </div>
            </div>
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const REFUSALS: [ProfileRefusal; 5] = [
        ProfileRefusal::Network,
        ProfileRefusal::Unexpected,
        ProfileRefusal::Terms,
        ProfileRefusal::Age,
        ProfileRefusal::Banned,
    ];

    fn refused(why: ProfileRefusal) -> TermsForm {
        let mut form = TermsForm::default();
        form.start();
        form.refused(why);
        form
    }

    fn html(lang: Lang, form: TermsForm) -> String {
        let owner = Owner::new();
        owner.set();
        let nothing = Callback::new(|()| ());
        view! {
            <TermsCard lang=RwSignal::new(lang) form=RwSignal::new(form) title=NodeRef::new()
                download=RwSignal::new(Download::default()) on_accept=nothing on_guest=nothing
                on_delete=nothing />
        }
        .to_html()
    }

    #[test]
    fn a_double_press_accepts_once() {
        let mut form = TermsForm::default();
        assert!(form.start());
        assert!(!form.start());
    }

    #[test]
    fn a_refused_acceptance_can_be_sent_again() {
        for why in REFUSALS {
            let mut form = refused(why);
            assert_eq!(form.banner(), Some(why.key()));
            assert!(form.start(), "{why:?}");
            assert_eq!(form.banner(), None, "gone while it is sent again");
        }
    }

    #[test]
    fn a_ban_that_ended_is_not_said_when_the_screen_opens_again() {
        let mut form = refused(ProfileRefusal::Banned);
        form.opened();
        assert_eq!(form.banner(), None);
        // Any other refusal is still true.
        let mut form = refused(ProfileRefusal::Terms);
        form.opened();
        assert_eq!(form.banner(), Some("profile-error-terms"));
    }

    #[test]
    fn each_refusal_is_said_once_with_its_own_text() {
        for (why, text) in [
            (
                ProfileRefusal::Network,
                "Could not reach the server. Try again.",
            ),
            (ProfileRefusal::Unexpected, "Something went wrong"),
            (ProfileRefusal::Terms, "Reload the page"),
            (ProfileRefusal::Age, "16+ confirmation"),
            (ProfileRefusal::Banned, "Your account is banned"),
        ] {
            let html = html(Lang::En, refused(why));
            assert_eq!(html.matches("entry-refused").count(), 1, "{why:?}: {html}");
            assert!(html.contains(text), "{why:?}: {html}");
        }
        assert!(!html(Lang::En, TermsForm::default()).contains("entry-refused"));
    }

    #[test]
    fn the_screen_has_the_documents_and_every_way_on() {
        for (lang, texts) in [
            (
                Lang::Pt,
                [
                    "Os termos mudaram",
                    "Um nome ofensivo pode ser trocado.",
                    "Enquanto isso, você joga como convidado.",
                    "Li e aceito",
                    "Jogar como convidado",
                    "Baixar meus dados",
                ],
            ),
            (
                Lang::En,
                [
                    "The terms changed",
                    "An offensive name can be changed.",
                    "Until then, you play as a guest.",
                    "I have read and accept",
                    "Play as a guest",
                    "Download my data",
                ],
            ),
        ] {
            let html = html(lang, TermsForm::default());
            for text in texts {
                assert!(html.contains(text), "{text}: {html}");
            }
            assert!(html.contains(&t(lang, "account-delete")), "{html}");
            for link in ["href=\"#terms\"", "href=\"#privacy\""] {
                assert!(html.contains(link), "{link}: {html}");
            }
        }
    }

    /// The summary promises only what the terms have: when a line's words go
    /// from them, the line has to go too.
    #[test]
    fn the_summary_says_what_the_terms_cover() {
        let covered = |key: &str| match key {
            "terms-summary-name" => [
                "nome ofensivo pode ser trocado",
                "offensive name can be changed",
            ],
            other => panic!("{other}: say where the terms have it"),
        };
        let pt = include_str!("../../../../docs/legal/terms.pt.md");
        let en = include_str!("../../../../docs/legal/terms.en.md");
        for key in SUMMARY {
            let [in_pt, in_en] = covered(key);
            assert!(pt.contains(in_pt) && en.contains(in_en), "{key}");
        }
    }
}
