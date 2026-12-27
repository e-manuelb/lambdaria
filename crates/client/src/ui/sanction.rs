//! What a muted or a banned player sees (M9 Task 10): the ban screen, the
//! "Chat paused" dialog and the account window of a banned guest, as in the
//! approved reference `briefs/m9-moderation` (`d-ban`, `d-muted-why`). The
//! rules are in `sanction.rs`, `ui/appeal.rs` draws the appeal,
//! `styles/sanction.css` places it.
//!
//! The ban screen is alone on the page: the game behind it never started.
//! What a banned account may still do (its data, its deletion) is here,
//! because the server refuses it everywhere else.

use leptos::html;
use leptos::prelude::*;
use leptos::task::spawn_local;
use wasm_bindgen::JsCast;
use web_sys::{HtmlElement, KeyboardEvent};

use crate::api::{self, api_base};
use crate::i18n::{Lang, t};
use crate::net::SERVER_URL;
use crate::sanction::{Ban, Outcome, Projects, ProjectsAction, end_text, guest_key};
use crate::start::waiting_key;
use crate::ui::appeal::{AppealButton, AppealCard, AppealForm, AppealState, FIELD, follow_form};
use crate::ui::chat::{local_time, unix_now};
use crate::ui::entry::Notice;
use crate::ui::export::{Download, ExportButton};
use crate::ui::icon::{Glyph, Icon};
use crate::ui::parts::{Button, ButtonKind, Panel, TitleBar};
use crate::ui::profile::{DeleteQuestion, DeleteStep, ProfileState};
use crate::ui::report::{category_key, keep_in_view};
use lambdaria_shared::content::Track;
use lambdaria_shared::moderation::OwnSanction;

/// The small windows over the game.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Window {
    /// "See why" in the closed chat field.
    Mute,
    /// The account button of a banned player who plays as a guest.
    Account,
}

/// Whether the guest who plays is a banned account. `app.rs` puts it in the
/// context, for the texts all over the page that ask a guest to sign in.
#[derive(Clone, Copy)]
pub struct BannedGuest(pub Signal<bool>);

/// Whether the player is a banned account that visits as a guest. The page
/// starts again when a ban begins or ends, so nothing has to follow it.
pub fn is_banned_guest() -> bool {
    use_context::<BannedGuest>().is_some_and(|banned| banned.0.get_untracked())
}

/// `t` for a text that may ask a guest to sign in: see [`guest_key`].
pub fn guest_text(lang: Lang, key: &'static str) -> String {
    t(lang, guest_key(is_banned_guest(), key))
}

/// The game listens to the keys on the window: they stay in the dialog.
/// Escape goes on, since the page closes with it what is open.
pub fn keep_keys(e: &KeyboardEvent) {
    if e.key() != "Escape" {
        e.stop_propagation();
    }
}

/// The rule, the end, the moderator's message, and that a person decided:
/// the same for a mute and a ban.
#[component]
pub fn Facts(
    lang: RwSignal<Lang>,
    sanction: OwnSanction,
    /// The end in words, by the player's clock.
    #[prop(into)]
    ends: Signal<String>,
    /// The player's appeal ended it: the date is not true any more.
    #[prop(into)]
    lifted: Signal<bool>,
) -> impl IntoView {
    let text = move |key: &'static str| move || t(lang.get(), key);
    let OwnSanction { rule, message, .. } = sanction;
    let message = message.trim().to_string();
    view! {
        <dl class="sanc-facts">
            <dt>{text("sanction-rule")}</dt>
            <dd>{text(category_key(rule))}</dd>
            {move || (!lifted.get()).then(|| view! {
                <dt>{text("sanction-ends")}</dt>
                <dd>
                    <b>{ends}</b>
                    <small>{text("sanction-local-time")}</small>
                </dd>
            })}
        </dl>
        // Book ch. 6 (`Option` in a view): without a message, no empty box.
        {(!message.is_empty()).then(|| view! {
            <p class="sanc-label">{text("sanction-message")}</p>
            <div class="sanc-said sanc-card"><Panel><p>{message}</p></Panel></div>
        })}
        <p class="sanc-person">
            {text("sanction-person")}
            " "
            <a href="#terms">{text("sanction-terms")}</a>
        </p>
    }
}

/// The title of a sanction, until the player's appeal lifts it.
fn title_text(lang: Lang, lifted: bool, in_force: &'static str) -> String {
    t(lang, if lifted { "sanction-lifted" } else { in_force })
}

/// The icon beside that title: a check once the sanction is lifted.
fn title_icon(lifted: bool, in_force: Icon) -> Icon {
    if lifted { Icon::Check } else { in_force }
}

/// The end of `sanction` in words, following the language.
fn ends_in(lang: RwSignal<Lang>, ends_at: u64) -> Signal<String> {
    Signal::derive(move || end_text(lang.get(), ends_at, unix_now(), local_time))
}

/// The screen of a banned account, in place of the game. Nothing closes it
/// but its buttons, or the end of the ban.
#[component]
pub fn BanScreen(
    lang: RwSignal<Lang>,
    ban: RwSignal<Ban>,
    /// "Play as a guest" waits for the server.
    #[prop(into)]
    waiting: Signal<bool>,
    /// The server did not answer the last time it was asked.
    #[prop(into)]
    silent: Signal<bool>,
    on_guest: Callback<()>,
    /// The question before the account goes, as in the profile.
    delete: ProfileState,
    on_leave: Callback<Notice>,
    /// "Download my data": the profile's, so it goes on when the ban ends.
    download: RwSignal<Download>,
    appeals: AppealState,
    /// The server knows something new about the appeal.
    on_appeal: Callback<()>,
) -> impl IntoView {
    let window = NodeRef::<html::Div>::new();
    let title = NodeRef::<html::H1>::new();
    // An answer that comes after this screen has nowhere to show its error.
    delete.open.set(true);
    on_cleanup(move || {
        let _ = delete.open.try_set(false);
    });
    let asking = Memo::new(move |_| delete.step.get().asking());
    let ban_id = Memo::new(move |_| ban.with(|ban| ban.told().map(|ban| ban.id)));
    let writing = Memo::new(move |_| ban_id.get().is_some_and(|id| appeals.writing(id)));
    let lifted = Memo::new(move |_| ban_id.get().is_some_and(|id| appeals.lifted(id)));
    follow_form(writing, "#ban-title");
    let area = keep_in_view(FIELD);
    // The two project actions: the one on its way, how they went, and
    // whether the question before the unlink is open, in its button's place.
    let running = RwSignal::new(None::<ProjectsAction>);
    let projects = RwSignal::new(Projects::default());
    let unlink_asked = RwSignal::new(false);
    let unlink_slot = NodeRef::<html::Div>::new();
    let act = move |action: ProjectsAction| {
        // One at a time, whatever the buttons look like.
        if running.get_untracked().is_some() {
            return;
        }
        running.set(Some(action));
        projects.update(Projects::start);
        spawn_local(async move {
            let outcome = on_every_track(action).await;
            // The ban may have ended meanwhile, and this screen with it.
            let _ = running.try_set(None);
            let _ = projects.try_update(|p| p.end(action, outcome));
        });
    };
    // The question and its button take turns in one place, and the focus
    // stays there: on "Cancel", the first button, then on the button again.
    let ask_unlink = move |open: bool| {
        unlink_asked.set(open);
        request_animation_frame(move || {
            // `try_`: the screen may be gone before this frame.
            let button = unlink_slot
                .try_get_untracked()
                .flatten()
                .and_then(|slot| slot.query_selector("button").ok().flatten())
                .and_then(|el| el.dyn_into::<HtmlElement>().ok());
            if let Some(button) = button {
                let _ = button.focus();
            }
        });
    };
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
        // page, for the terms open over this.
        if e.key() == "Escape" && on_question {
            e.stop_propagation();
            delete.back_from_delete();
        } else if e.key() == "Escape" && writing.get_untracked() {
            e.stop_propagation();
            appeals.close();
        } else if e.key() == "Escape" && unlink_asked.get_untracked() {
            e.stop_propagation();
            ask_unlink(false);
        }
        keep_keys(&e);
    };
    let back = Callback::new(move |()| {
        if delete.step.get_untracked() != DeleteStep::Deleting {
            delete.back_from_delete();
        }
    });
    let label = move |key: &'static str| Signal::derive(move || t(lang.get(), key));
    let facts = move || {
        ban.get().told().cloned().map(|ban| {
            let ends = ends_in(lang, ban.ends_at);
            view! { <Facts lang=lang sanction=ban ends=ends lifted=lifted /> }
        })
    };
    // What the page is waiting for, when it waits.
    let news = move || {
        let untold = silent.get() && ban.with(|b| b.told().is_none());
        // Book ch. 6 (`Option::or`): the first of the two that has something
        // to say.
        let key =
            waiting_key(waiting.get(), silent.get()).or(untold.then_some("sanction-no-reason"))?;
        Some(t(lang.get(), key))
    };
    let inside = move || {
        if asking.get() {
            return view! {
                <DeleteQuestion lang=lang state=delete on_close=back on_leave=on_leave />
            }
            .into_any();
        }
        if writing.get() {
            let back = Callback::new(move |()| {
                appeals.close();
            });
            return view! {
                <AppealForm lang=lang state=appeals title_id="appeal-title" on_news=on_appeal
                    on_close=back />
            }
            .into_any();
        }
        let project_button = move |action: ProjectsAction, key, icon, on_press| {
            let busy = Signal::derive(move || running.get() == Some(action));
            let off = Signal::derive(move || {
                projects.with(|p| p.is_off(action)) || running.get().is_some_and(|r| r != action)
            });
            view! { <Button label=label(key) icon=icon busy=busy off=off on_press=on_press /> }
        };
        let unlink = move || {
            if !unlink_asked.get() {
                return project_button(
                    ProjectsAction::Unlink,
                    "sanction-unlink-projects",
                    Icon::Unlink,
                    Callback::new(move |()| {
                        // The line of the last try goes: this is a new one.
                        projects.update(Projects::start);
                        ask_unlink(true);
                    }),
                )
                .into_any();
            }
            view! {
                <UnlinkQuestion lang=lang
                    on_cancel=Callback::new(move |()| ask_unlink(false))
                    on_confirm=Callback::new(move |()| {
                        ask_unlink(false);
                        act(ProjectsAction::Unlink);
                    }) />
            }
            .into_any()
        };
        let went = move |action| {
            let outcome = Signal::derive(move || projects.with(|p| p.outcome_of(action)));
            view! { <OutcomeLine lang=lang action=action outcome=outcome /> }
        };
        view! {
            <div class="ui-head">
                <Glyph icon=Signal::derive(move || title_icon(lifted.get(), Icon::Block)) />
                <h1 class="ui-title" id="ban-title" tabindex="-1" node_ref=title>
                    {move || title_text(lang.get(), lifted.get(), "sanction-ban-title")}
                </h1>
            </div>
            {move || (!lifted.get()).then(|| view! {
                <p class="ban-lead">{move || t(lang.get(), "sanction-ban-lead")}</p>
            })}
            {facts}
            // The region stays on the page, so its text is read aloud when
            // it comes.
            <p class="sanc-news" role="status">{news}</p>
            <AppealCard lang=lang state=appeals sanction=ban_id />
            <div class="sanc-acts">
                <AppealButton lang=lang state=appeals sanction=ban_id />
                <Button label=label("sanction-guest") icon=Icon::Person busy=waiting
                    on_press=on_guest />
                <ExportButton lang=lang download=download />
                <div class="sanc-project">
                    {project_button(
                        ProjectsAction::Hide,
                        "sanction-hide-projects",
                        Icon::Lock,
                        Callback::new(move |()| act(ProjectsAction::Hide)),
                    )}
                    {went(ProjectsAction::Hide)}
                </div>
                <div class="sanc-project" node_ref=unlink_slot>
                    {unlink}
                    {went(ProjectsAction::Unlink)}
                </div>
                <Button label=label("account-delete") icon=Icon::Trash kind=ButtonKind::Danger
                    on_press=Callback::new(move |()| {
                        unlink_asked.set(false);
                        delete.error.set(None);
                        delete.step.update(|s| *s = s.press_delete());
                    }) />
            </div>
        }
        .into_any()
    };
    view! {
        <div class="ban" style=move || area.get()>
            <div class="ban-box" role="dialog" aria-modal="true" tabindex="-1"
                node_ref=window
                aria-labelledby=move || {
                    if asking.get() {
                        "prof-title"
                    } else if writing.get() {
                        "appeal-title"
                    } else {
                        "ban-title"
                    }
                }
                on:keydown=on_keys>
                <Panel>{inside}</Panel>
            </div>
        </div>
    }
}

/// Sends `action` for each track, one after the other, and tells how it went.
// Book ch. 17 (async): each `await` lets the page go on until that answer
// is here; the next request only leaves then.
async fn on_every_track(action: ProjectsAction) -> Outcome {
    let base = api_base(SERVER_URL);
    let mut answers = Vec::new();
    for track in Track::ALL {
        let (route, body) = action.request(track);
        answers.push(api::build_post(&base, route, &body).await);
    }
    action.outcome(&answers)
}

/// How a project action went, in small under its button.
#[component]
fn OutcomeLine(
    lang: RwSignal<Lang>,
    action: ProjectsAction,
    outcome: Signal<Option<Outcome>>,
) -> impl IntoView {
    let line = move |failed: bool| {
        let outcome = outcome
            .get()
            .filter(|o| (*o == Outcome::Failed) == failed)?;
        let (icon, key) = outcome_look(action, outcome);
        Some(view! { <Glyph icon=icon /><span>{t(lang.get(), key)}</span> })
    };
    // Both regions stay on the page, so a screen reader notices the text when
    // it comes. A failure is read at once.
    view! {
        <p class="sanc-went" role="status">{move || line(false)}</p>
        <p class="sanc-went bad" role="alert">{move || line(true)}</p>
    }
}

/// The icon and the Fluent key of an outcome.
fn outcome_look(action: ProjectsAction, outcome: Outcome) -> (Icon, &'static str) {
    match (outcome, action) {
        (Outcome::Done, ProjectsAction::Hide) => (Icon::Check, "sanction-projects-hidden"),
        (Outcome::Done, ProjectsAction::Unlink) => (Icon::Check, "sanction-projects-unlinked"),
        (Outcome::NoProject, _) => (Icon::Info, "sanction-projects-none"),
        (Outcome::Failed, _) => (Icon::Warn, "sanction-projects-failed"),
    }
}

/// The question before every project is unlinked: a card in the place of its
/// button.
#[component]
fn UnlinkQuestion(
    lang: RwSignal<Lang>,
    on_cancel: Callback<()>,
    on_confirm: Callback<()>,
) -> impl IntoView {
    let text = move |key: &'static str| Signal::derive(move || t(lang.get(), key));
    view! {
        <div class="sanc-card" role="group" aria-labelledby="unlink-title"
            aria-describedby="unlink-body unlink-loss">
            <Panel>
                <div class="prof-ask">
                    <h2 class="ui-title" id="unlink-title">{text("sanction-unlink-title")}</h2>
                    <p id="unlink-body">{text("sanction-unlink-body")}</p>
                    <p id="unlink-loss" class="prof-forever">{text("sanction-unlink-loss")}</p>
                    <div class="prof-ask-row">
                        <Button label=text("dialog-cancel") on_press=on_cancel />
                        <Button kind=ButtonKind::Danger icon=Icon::Unlink
                            label=text("build-unlink") on_press=on_confirm />
                    </div>
                </div>
            </Panel>
        </div>
    }
}

/// A small window over a veil, which takes the focus as it opens.
#[component]
fn SmallWindow(
    title_id: &'static str,
    on_close: Callback<()>,
    children: Children,
) -> impl IntoView {
    let dialog = NodeRef::<html::Div>::new();
    dialog.on_load(|el| {
        let _ = el.focus();
    });
    let area = keep_in_view(FIELD);
    view! {
        <div class="sanc-veil" on:click=move |_| on_close.run(())></div>
        <div class="sanc-area" style=move || area.get()>
            <div class="sanc" role="dialog" aria-modal="true" aria-labelledby=title_id
                tabindex="-1" node_ref=dialog on:keydown=|e| keep_keys(&e)>
                <Panel>{children()}</Panel>
            </div>
        </div>
    }
}

/// "See why": the reason of the mute, while it is in force. `mute` is known,
/// or the chat has no button for this. The appeal is written in the same
/// window.
#[component]
pub fn MuteDialog(
    lang: RwSignal<Lang>,
    mute: OwnSanction,
    /// The mute ended, and the window stayed for its appeal.
    #[prop(into)]
    over: Signal<bool>,
    appeals: AppealState,
    /// The server knows something new about the appeal.
    on_appeal: Callback<()>,
    on_close: Callback<()>,
) -> impl IntoView {
    let label = move |key: &'static str| Signal::derive(move || t(lang.get(), key));
    let id = mute.id;
    let sanction = Signal::derive(move || Some(id));
    let writing = Memo::new(move |_| appeals.writing(id));
    let lifted = Memo::new(move |_| appeals.lifted(id));
    let title = Signal::derive(move || title_text(lang.get(), lifted.get(), "sanction-mute-title"));
    let icon = Signal::derive(move || title_icon(lifted.get(), Icon::Mute));
    follow_form(writing, ".sanc");
    let inside = move || {
        if writing.get() {
            return view! {
                <AppealForm lang=lang state=appeals title_id="mute-title" on_news=on_appeal
                    on_close=on_close />
            }
            .into_any();
        }
        // Book ch. 4 (ownership): the view keeps the facts it draws, and this
        // closure draws them again after the form, so each time gets a clone.
        let mute = mute.clone();
        let ends = ends_in(lang, mute.ends_at);
        // Once it is over, its end and "Appeal" would not be true.
        let in_force = !over.get();
        view! {
            <TitleBar title=title icon=icon id="mute-title"
                close_label=label("dialog-close") on_close=on_close />
            <div class="ui-scroll sanc-body">
                {in_force.then(|| view! { <Facts lang=lang sanction=mute ends=ends lifted=lifted /> })}
                <AppealCard lang=lang state=appeals sanction=sanction />
            </div>
            <div class="sanc-foot">
                <Button label=label("dialog-close") on_press=on_close />
                {in_force.then(|| view! {
                    <AppealButton lang=lang state=appeals sanction=sanction />
                })}
            </div>
        }
        .into_any()
    };
    view! { <SmallWindow title_id="mute-title" on_close=on_close>{inside}</SmallWindow> }
}

/// The account window of a banned player who plays as a guest: the way back
/// to the ban screen.
#[component]
pub fn BannedAccount(
    lang: RwSignal<Lang>,
    on_ban: Callback<()>,
    on_close: Callback<()>,
) -> impl IntoView {
    let label = move |key: &'static str| Signal::derive(move || t(lang.get(), key));
    view! {
        <SmallWindow title_id="banned-title" on_close=on_close>
            <TitleBar title=label("account-title") icon=Icon::Person id="banned-title"
                close_label=label("dialog-close") on_close=on_close />
            <div class="sanc-acts">
                <Button label=label("sanction-back-to-ban") icon=Icon::Block on_press=on_ban />
            </div>
        </SmallWindow>
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sanction::tests::ban;

    fn facts_html(message: &str, lifted: bool) -> String {
        let lang = RwSignal::new(Lang::En);
        let sanction = OwnSanction {
            message: message.to_string(),
            ..ban(90)
        };
        let ends = Signal::derive(|| "Dec 29 at 14:30".to_string());
        let lifted = Signal::derive(move || lifted);
        view! { <Facts lang=lang sanction=sanction ends=ends lifted=lifted /> }.to_html()
    }

    #[test]
    fn each_outcome_has_its_mark_and_line() {
        use ProjectsAction::{Hide, Unlink};
        for (action, outcome, icon, line) in [
            (
                Hide,
                Outcome::Done,
                Icon::Check,
                "Your project links are hidden.",
            ),
            (
                Unlink,
                Outcome::Done,
                Icon::Check,
                "Your projects were unlinked.",
            ),
            (
                Hide,
                Outcome::NoProject,
                Icon::Info,
                "You have no linked project.",
            ),
            (
                Hide,
                Outcome::Failed,
                Icon::Warn,
                "That did not work. Try again.",
            ),
            (
                Unlink,
                Outcome::Failed,
                Icon::Warn,
                "That did not work. Try again.",
            ),
        ] {
            let look = outcome_look(action, outcome);
            assert_eq!((look.0, t(Lang::En, look.1).as_str()), (icon, line));
        }
    }

    #[test]
    fn the_facts_say_the_rule_the_end_and_the_message() {
        let html = facts_html("Read the rules.", false);
        for part in [
            "Spam",
            "Dec 29 at 14:30",
            "Read the rules.",
            "A person made this decision.",
            "href=\"#terms\"",
        ] {
            assert!(html.contains(part), "{part}: {html}");
        }
        // A moderator's text is text, never a part of the page.
        assert!(!facts_html("<b>x</b>", false).contains("<b>x</b>"));
        assert!(
            !facts_html("  ", false).contains("sanc-said"),
            "no empty box"
        );
    }

    #[test]
    fn a_lifted_sanction_is_not_said_to_be_in_force() {
        let html = facts_html("Read the rules.", true);
        for gone in ["Ends", "Dec 29"] {
            assert!(!html.contains(gone), "{gone}: {html}");
        }
        // Why it was given stays.
        assert!(html.contains("Read the rules."), "{html}");
        let title = |lifted| title_text(Lang::En, lifted, "sanction-ban-title");
        assert_eq!(title(false), "Your account is banned");
        assert_eq!(title(true), "Your sanction was lifted.");
        assert_eq!(title_icon(false, Icon::Mute), Icon::Mute);
        assert_eq!(title_icon(true, Icon::Mute), Icon::Check);
    }
}
