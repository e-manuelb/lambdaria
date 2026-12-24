//! What a muted or a banned player sees (M9 Task 10): the ban screen, the
//! "Chat paused" dialog and the account window of a banned guest, as in the
//! approved reference `briefs/m9-moderation` (`d-ban`, `d-muted-why`). The
//! rules are in `sanction.rs`, `styles/sanction.css` places it.
//!
//! The ban screen is alone on the page: the game behind it never started.
//! What a banned account may still do (its data, its deletion) is here,
//! because the server refuses it everywhere else.

use leptos::html;
use leptos::prelude::*;
use leptos::task::spawn_local;
use web_sys::KeyboardEvent;

use crate::api::{self, api_base, export_url};
use crate::i18n::{Lang, t};
use crate::net::SERVER_URL;
use crate::sanction::{Ban, ProjectsAction, end_text};
use crate::ui::chat::{local_time, unix_now};
use crate::ui::entry::Notice;
use crate::ui::icon::{Glyph, Icon};
use crate::ui::parts::{Button, ButtonKind, Panel, TitleBar};
use crate::ui::profile::{DeleteQuestion, DeleteStep, ProfileState};
use crate::ui::report::category_key;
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

/// The game listens to the keys on the window: they stay in the dialog.
/// Escape goes on, since the page closes with it what is open.
fn keep_keys(e: &KeyboardEvent) {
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
) -> impl IntoView {
    let text = move |key: &'static str| move || t(lang.get(), key);
    let OwnSanction { rule, message, .. } = sanction;
    let message = message.trim().to_string();
    view! {
        <dl class="sanc-facts">
            <dt>{text("sanction-rule")}</dt>
            <dd>{text(category_key(rule))}</dd>
            <dt>{text("sanction-ends")}</dt>
            <dd>
                <b>{ends}</b>
                <small>{text("sanction-local-time")}</small>
            </dd>
        </dl>
        // Book ch. 6 (`Option` in a view): without a message, no empty box.
        {(!message.is_empty()).then(|| view! {
            <p class="sanc-label">{text("sanction-message")}</p>
            <div class="sanc-said"><Panel><p>{message}</p></Panel></div>
        })}
        <p class="sanc-person">
            {text("sanction-person")}
            " "
            <a href="#terms">{text("sanction-terms")}</a>
        </p>
    }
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
) -> impl IntoView {
    let window = NodeRef::<html::Div>::new();
    let title = NodeRef::<html::H1>::new();
    // An answer that comes after this screen has nowhere to show its error.
    delete.open.set(true);
    on_cleanup(move || {
        let _ = delete.open.try_set(false);
    });
    let asking = Memo::new(move |_| delete.step.get().asking());
    // The two project actions: the question before the unlink, whether one is
    // on its way, and how the last one went.
    let projects = NodeRef::<html::Div>::new();
    let unlink_asked = RwSignal::new(false);
    let back_to_projects = StoredValue::new(false);
    let running = RwSignal::new(false);
    let outcome = RwSignal::new(None::<&'static str>);
    let act = move |action: ProjectsAction| {
        // One at a time, whatever the buttons look like.
        if running.get_untracked() {
            return;
        }
        running.set(true);
        outcome.set(None);
        spawn_local(async move {
            let key = on_every_track(action).await;
            // The ban may have ended meanwhile, and this screen with it.
            let _ = running.try_set(false);
            let _ = outcome.try_set(Some(key));
        });
    };
    // The title takes the focus as the screen opens and when the question
    // goes; the question's window as it comes. After the unlink question, the
    // project buttons: the line with the outcome is next to them.
    Effect::new(move |_| {
        if asking.get() || unlink_asked.get() {
            if let Some(window) = window.get() {
                let _ = window.focus();
            }
        } else if let (true, Some(projects)) = (back_to_projects.get_value(), projects.get()) {
            let _ = projects.focus();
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
        } else if e.key() == "Escape" && unlink_asked.get_untracked() {
            e.stop_propagation();
            unlink_asked.set(false);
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
            view! { <Facts lang=lang sanction=ban ends=ends /> }
        })
    };
    // What the page is waiting for, when it waits.
    let news = move || {
        let key = match (silent.get(), waiting.get()) {
            (true, true) => "entry-no-answer",
            (true, false) if ban.with(|b| b.told().is_none()) => "sanction-no-reason",
            _ => return None,
        };
        Some(t(lang.get(), key))
    };
    let inside = move || {
        if asking.get() {
            return view! {
                <DeleteQuestion lang=lang state=delete on_close=back on_leave=on_leave />
            }
            .into_any();
        }
        if unlink_asked.get() {
            return view! {
                <UnlinkQuestion lang=lang
                    on_cancel=Callback::new(move |()| unlink_asked.set(false))
                    on_confirm=Callback::new(move |()| {
                        unlink_asked.set(false);
                        act(ProjectsAction::Unlink);
                    }) />
            }
            .into_any();
        }
        view! {
            <div class="ui-head">
                <Glyph icon=Icon::Block />
                <h1 class="ui-title" id="ban-title" tabindex="-1" node_ref=title>
                    {move || t(lang.get(), "sanction-ban-title")}
                </h1>
            </div>
            <p class="ban-lead">{move || t(lang.get(), "sanction-ban-lead")}</p>
            {facts}
            // The region stays on the page, so its text is read aloud when
            // it comes.
            <p class="sanc-news" role="status">{news}</p>
            <div class="sanc-acts">
                <Button label=label("sanction-guest") icon=Icon::Person kind=ButtonKind::Main
                    busy=waiting on_press=on_guest />
                <a class="ui-btn" href=export_url(&api_base(SERVER_URL)) download="">
                    <Glyph icon=Icon::Download />
                    <span>{move || t(lang.get(), "account-export")}</span>
                </a>
                <div class="sanc-projects" tabindex="-1" node_ref=projects>
                    <Button label=label("sanction-hide-projects") icon=Icon::Repo busy=running
                        on_press=Callback::new(move |()| act(ProjectsAction::Hide)) />
                    <Button label=label("sanction-unlink-projects") icon=Icon::Unlink busy=running
                        on_press=Callback::new(move |()| {
                            back_to_projects.set_value(true);
                            unlink_asked.set(true);
                        }) />
                    <p role="status">{move || outcome.get().map(|key| t(lang.get(), key))}</p>
                </div>
                <Button label=label("account-delete") icon=Icon::Trash kind=ButtonKind::Danger
                    on_press=Callback::new(move |()| {
                        back_to_projects.set_value(false);
                        delete.error.set(None);
                        delete.step.update(|s| *s = s.press_delete());
                    }) />
            </div>
        }
        .into_any()
    };
    view! {
        <div class="ban">
            <div class="ban-box" role="dialog" aria-modal="true" tabindex="-1"
                node_ref=window
                aria-labelledby=move || match (asking.get(), unlink_asked.get()) {
                    (true, _) => "prof-title",
                    (false, true) => "unlink-title",
                    (false, false) => "ban-title",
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
async fn on_every_track(action: ProjectsAction) -> &'static str {
    let base = api_base(SERVER_URL);
    let mut answers = Vec::new();
    for track in Track::ALL {
        let (route, body) = action.request(track);
        answers.push(api::build_post(&base, route, &body).await);
    }
    action.outcome(&answers)
}

/// The question before every project is unlinked, in place of the ban.
#[component]
fn UnlinkQuestion(
    lang: RwSignal<Lang>,
    on_cancel: Callback<()>,
    on_confirm: Callback<()>,
) -> impl IntoView {
    let text = move |key: &'static str| Signal::derive(move || t(lang.get(), key));
    view! {
        <div class="ui-head">
            <Glyph icon=Icon::Warn />
            <h2 class="ui-title" id="unlink-title">{text("sanction-unlink-title")}</h2>
        </div>
        <div class="prof-ask">
            <p>{text("sanction-unlink-body")}</p>
            <p class="prof-forever">{text("sanction-unlink-loss")}</p>
            <div class="prof-ask-row">
                <Button label=text("dialog-cancel") on_press=on_cancel />
                <Button kind=ButtonKind::Danger icon=Icon::Unlink label=text("build-unlink")
                    on_press=on_confirm />
            </div>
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
    view! {
        <div class="sanc-veil" on:click=move |_| on_close.run(())></div>
        <div class="sanc" role="dialog" aria-modal="true" aria-labelledby=title_id tabindex="-1"
            node_ref=dialog on:keydown=|e| keep_keys(&e)>
            <Panel>{children()}</Panel>
        </div>
    }
}

/// "See why": the reason of the mute in force. `mute` is known, or the chat
/// has no button for this.
#[component]
pub fn MuteDialog(
    lang: RwSignal<Lang>,
    mute: OwnSanction,
    on_close: Callback<()>,
) -> impl IntoView {
    let label = move |key: &'static str| Signal::derive(move || t(lang.get(), key));
    let ends = ends_in(lang, mute.ends_at);
    view! {
        <SmallWindow title_id="mute-title" on_close=on_close>
            <TitleBar title=label("sanction-mute-title") icon=Icon::Mute id="mute-title"
                close_label=label("dialog-close") on_close=on_close />
            <div class="ui-scroll sanc-body">
                <Facts lang=lang sanction=mute ends=ends />
            </div>
            <div class="sanc-foot">
                <Button label=label("dialog-close") on_press=on_close />
            </div>
        </SmallWindow>
    }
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

    fn facts_html(message: &str) -> String {
        let lang = RwSignal::new(Lang::En);
        let sanction = OwnSanction {
            message: message.to_string(),
            ..ban(90)
        };
        let ends = Signal::derive(|| "Dec 29 at 14:30".to_string());
        view! { <Facts lang=lang sanction=sanction ends=ends /> }.to_html()
    }

    #[test]
    fn the_facts_say_the_rule_the_end_and_the_message() {
        let html = facts_html("Read the rules.");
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
        assert!(!facts_html("<b>x</b>").contains("<b>x</b>"));
        assert!(!facts_html("  ").contains("sanc-said"), "no empty box");
    }
}
