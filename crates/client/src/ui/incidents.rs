//! Build mode's On call tab (M4.5 Task 20): the project's incidents, "Give
//! me an incident", and how the exercise works.
//!
//! The look follows the approved reference
//! `docs/superpowers/specs/assets/m4-5-build-mode/index.html`
//! (`?view=build&state=oncall-...`). What each row is and which incident
//! to ask for are decided in `crate::incidents`, tested on the host; this
//! file draws it and sends the request.
//!
//! The game never writes to GitHub: the player opens the filled-in page
//! through a plain link and submits it (ADR 044).

use std::time::Duration;

use lambdaria_shared::build::{
    INCIDENT_LABEL_PREFIX, Insignia, OfferRefused, ProjectView, RepoRef,
};
use lambdaria_shared::content::Track;
use leptos::prelude::*;
use leptos::task::spawn_local;
use wasm_bindgen::JsCast;

use super::build::{BuildTab, Ctx, PASSED_ICON, WARN_ICON};
use super::catalog::LOCK_ICON;
use super::ide::judge::INFO_ICON;
use super::player_card::Icon;
use crate::api::{self, ApiError, OfferFailure};
use crate::build::{failure_key, issue_url};
use crate::build_profile::insignia_label;
use crate::i18n::project::{t, t_args};
use crate::i18n::{Arg, Lang};
use crate::incidents::{
    Row, RowState, first_available, first_stage_needed, none_left_key, offer_refusal_key, rows,
    with_offered,
};
use crate::net::SERVER_URL;
use crate::render::insignia::incident_insignia;

/// A bell, on "Give me an incident" and on an open incident.
const BELL_ICON: &str =
    r#"<path d="M6 16.5V11a6 6 0 0 1 12 0v5.5l1.5 2h-15z"/><path d="M10 20.5h4"/>"#;
/// The square with an arrow out: the link opens in a new tab.
const EXT_ICON: &str =
    r#"<path d="M13.5 4.5h6v6"/><path d="M19.5 4.5 11 13"/><path d="M17 14v5.5H4.5V7H10"/>"#;
/// The button, which takes the focus back after an offer that failed.
const GIVE_ID: &str = "oncall-give";
/// The shortest time an offer shows as running, in milliseconds. The
/// second click of a double click always falls inside it, so it can never
/// ask for a second incident.
const OFFER_MIN_MS: f64 = 500.0;

/// Where the offer request is.
// Book ch. 6 (enums): one value for the button and the banner, so they
// can never disagree.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum OfferPhase {
    #[default]
    Idle,
    Offering,
    /// The player asked, and nothing was available.
    NoneLeft,
    Refused(OfferRefused),
    Failed(ApiError),
}

/// The tab without a linked project: where to link one.
pub(super) fn no_project_view(ctx: Ctx) -> AnyView {
    let l = ctx.lang;
    view! {
        <div class="empty oc">
            <span class="ins" aria-hidden="true" inner_html=incident_insignia(false, 4)></span>
            <p>{t(l, "oncall-no-project")}</p>
            <button class="btn primary" type="button"
                on:click=move |_| ctx.tab.set(BuildTab::Project)>
                {t(l, "oncall-go-project")}
            </button>
        </div>
        {how_view(l)}
    }
    .into_any()
}

/// The tab of a linked project.
pub(super) fn incidents_view(ctx: Ctx, project: &ProjectView) -> AnyView {
    let l = ctx.lang;
    let track = project.track;
    let rows = rows(project);
    let phase = ctx.offer.get();
    // Every incident is locked: only which stage to pass first.
    if let Some(n) = first_stage_needed(&rows) {
        // The text below already says what a stage refusal says.
        let said = matches!(
            phase,
            OfferPhase::Refused(OfferRefused::StageNotPassed { .. })
        );
        return view! {
            {(!said).then(|| refusal_banner(l, &phase))}
            <div class="empty oc">
                <span class="ins" aria-hidden="true" inner_html=incident_insignia(false, 4)></span>
                <p>{t_args(l, "oncall-empty", &[("n", Arg::Num(i64::from(n)))])}</p>
            </div>
            {how_view(l)}
        }
        .into_any();
    }
    let offering = phase == OfferPhase::Offering;
    // Said once the player asked, or at once when the catalog is empty,
    // and only while it is true: a check that passes a stage clears it.
    let none_left =
        first_available(&rows).is_none() && (phase == OfferPhase::NoneLeft || rows.is_empty());
    let icon = if offering {
        view! { <span class="spin" aria-hidden="true"></span> }.into_any()
    } else {
        view! { <Icon paths=BELL_ICON /> }.into_any()
    };
    let list = rows
        .iter()
        .map(|row| incident_row(l, track, &project.repo, row))
        .collect_view();
    view! {
        <p class="intro">{t(l, "oncall-intro")}</p>
        {none_left.then(|| banner("info", INFO_ICON, t(l, none_left_key(&rows))))}
        {refusal_banner(l, &phase)}
        <div class="gme">
            <button id=GIVE_ID class="btn primary" type="button"
                disabled=offering || none_left
                aria-busy=offering.then_some("true")
                on:click=move |_| give(ctx, track)>
                {icon}
                {t(l, "oncall-give-me")}
            </button>
        </div>
        {(!rows.is_empty()).then(|| view! { <ol class="ilist">{list}</ol> })}
        {how_view(l)}
    }
    .into_any()
}

/// Why the last offer did not go through, if it did not.
fn refusal_banner(l: Lang, phase: &OfferPhase) -> Option<AnyView> {
    // Book ch. 6 (match): only two phases have something to say.
    match phase {
        OfferPhase::Refused(refused) => {
            let key = offer_refusal_key(refused);
            Some(match refused {
                OfferRefused::StageNotPassed { needs_stage } => {
                    let n = Arg::Num(i64::from(*needs_stage));
                    banner("info", INFO_ICON, t_args(l, key, &[("n", n)]))
                }
                OfferRefused::NoIncident | OfferRefused::AlreadyClosed => {
                    banner("err", WARN_ICON, t(l, key))
                }
            })
        }
        OfferPhase::Failed(error) => Some(banner("err", WARN_ICON, t(l, failure_key(error)))),
        OfferPhase::Idle | OfferPhase::Offering | OfferPhase::NoneLeft => None,
    }
}

/// A banner over the list: `kind` is `"info"` or `"err"`.
fn banner(kind: &'static str, icon: &'static str, text: String) -> AnyView {
    let role = if kind == "err" { "alert" } else { "status" };
    view! {
        <div class=format!("banner {kind}") role=role>
            <Icon paths=icon />
            <span>{text}</span>
        </div>
    }
    .into_any()
}

/// The id of an offered incident's link, which takes the focus once the
/// offer goes through.
fn link_id(incident: &str) -> String {
    format!("oncall-open-{incident}")
}

/// One incident: its insignia (in colour once fixed), title, summary, stage,
/// state and its link on GitHub, when it has one.
fn incident_row(l: Lang, track: Track, repo: &RepoRef, row: &Row) -> impl IntoView {
    let n = || Arg::Num(i64::from(row.needs_stage));
    let issue_link = |issue: u32| {
        let text = t_args(l, "oncall-view-issue", &[("n", Arg::Num(i64::from(issue)))]);
        gh_link(l, text, issue_url(repo, issue))
    };
    // The row's class, its mark's class and icon, and its link.
    let (class, mark, link) = match &row.state {
        RowState::Closed { issue } => (
            "irow closed",
            Some(("smark ok", PASSED_ICON)),
            issue.map(issue_link),
        ),
        RowState::Open { issue } => (
            "irow open",
            Some(("smark bad", BELL_ICON)),
            Some(issue_link(*issue)),
        ),
        RowState::Offered { link } => (
            "irow offered",
            Some(("smark offer", INFO_ICON)),
            link.clone().map(|href| open_link(l, &row.id, href)),
        ),
        RowState::Available => ("irow", None, None),
        RowState::Locked => ("irow locked", Some(("smark nil", LOCK_ICON)), None),
    };
    // `None` for an available incident: it has no mark.
    let mark = mark.zip(row.state.key()).map(|((class, icon), key)| {
        view! {
            <span class=class>
                <Icon paths=icon />
                <span>{t_args(l, key, &[("n", n())])}</span>
            </span>
        }
    });
    let earned = matches!(row.state, RowState::Closed { .. });
    let insignia = Insignia::Incident {
        track,
        id: row.id.clone(),
    };
    view! {
        <li class=class>
            <span class="ins" role="img"
                aria-label=insignia_label(l, &insignia, Some(&row.title), earned)
                inner_html=incident_insignia(earned, 2)></span>
            <div class="it">
                <b>{row.title.clone()}</b>
                // Book ch. 6 (`Option`): `map` on `None` stays `None`, and
                // Leptos draws nothing for it, not even an empty `<p>`.
                {row.summary.clone().map(|summary| view! { <p>{summary}</p> })}
                <p class="sey">{t_args(l, "oncall-needs", &[("n", n())])}</p>
                {link.map(|link| view! { <div class="iact">{link}</div> })}
            </div>
            {mark}
        </li>
    }
}

/// A link to GitHub that opens in a new tab, read out as such.
fn gh_link(l: Lang, text: String, href: String) -> AnyView {
    let label = t_args(l, "build-external", &[("label", Arg::Text(&text))]);
    view! {
        <a class="xlink" href=href target="_blank" rel="noopener noreferrer" aria-label=label>
            <span>{text}</span>
            <Icon paths=EXT_ICON />
        </a>
    }
    .into_any()
}

/// "Open the issue on GitHub". A real link whose address came with the
/// incident: a tab opened by code after a request is blocked as a popup.
fn open_link(l: Lang, incident: &str, href: String) -> AnyView {
    let text = t(l, "oncall-open-issue");
    let label = t_args(l, "build-external", &[("label", Arg::Text(&text))]);
    view! {
        <a id=link_id(incident) class="btn small primary" href=href target="_blank"
            rel="noopener noreferrer" aria-label=label>
            <span>{text}</span>
            <Icon paths=EXT_ICON />
        </a>
    }
    .into_any()
}

/// "How it works": what the player does on GitHub.
fn how_view(l: Lang) -> impl IntoView {
    let label = format!("{INCIDENT_LABEL_PREFIX}<id>");
    let first = t_args(l, "oncall-how-1", &[("label", Arg::Text(&label))]);
    // The label is drawn as code, so the sentence is cut around it.
    let (before, after) = first.split_once(&label).unwrap_or((&first, ""));
    view! {
        <section class="how">
            <h3 class="sec-h">
                <Icon paths=INFO_ICON />
                <span>{t(l, "oncall-how-title")}</span>
            </h3>
            <ol>
                <li>{before.to_string()}<code>{label.clone()}</code>{after.to_string()}</li>
                <li>{t(l, "oncall-how-2")}</li>
                <li>{t(l, "oncall-how-3")}</li>
            </ol>
        </section>
    }
}

/// "Give me an incident": asks for the first available one, or says there
/// is none.
fn give(ctx: Ctx, track: Track) {
    if ctx.offer.get_untracked() == OfferPhase::Offering {
        return;
    }
    let next = ctx.screen.with_untracked(|screen| {
        let project = screen
            .as_ref()?
            .projects
            .iter()
            .find(|p| p.track == track)?;
        first_available(&rows(project)).map(|row| row.id.clone())
    });
    let Some(id) = next else {
        ctx.offer.set(OfferPhase::NoneLeft);
        return;
    };
    // Set before the request starts: a second click finds it running.
    ctx.offer.set(OfferPhase::Offering);
    let started = web_sys::js_sys::Date::now();
    // Book ch. 17 (async): the request runs in the background; the button
    // shows it meanwhile.
    spawn_local(async move {
        let base = api::api_base(SERVER_URL);
        let answer = api::offer_incident(&base, &api::offer_body(track, &id)).await;
        // A refusal means this list was older than the server's: the next
        // try starts from the new one.
        let fresh = match &answer {
            Err(OfferFailure::Refused(_)) => api::get_build(&base).await.ok(),
            _ => None,
        };
        let left = (OFFER_MIN_MS - (web_sys::js_sys::Date::now() - started)).max(0.0);
        // The list and the button change together, once.
        set_timeout(
            move || {
                if fresh.is_some() {
                    ctx.screen.set(fresh);
                }
                let (phase, focus) = match answer {
                    Ok(offer) => {
                        ctx.screen.update(|screen| {
                            if let Some(screen) = screen {
                                with_offered(screen, track, &id, offer.url);
                            }
                        });
                        (OfferPhase::Idle, link_id(&id))
                    }
                    Err(OfferFailure::Refused(why)) => {
                        (OfferPhase::Refused(why), GIVE_ID.to_string())
                    }
                    Err(OfferFailure::Failed(error)) => {
                        (OfferPhase::Failed(error), GIVE_ID.to_string())
                    }
                };
                // `try_`: the panel, which owns these signals, may be
                // closed by now, or show another track.
                let here = ctx.track.try_get_untracked() == Some(Some(track));
                ctx.offer
                    .try_set(if here { phase } else { OfferPhase::Idle });
                request_animation_frame(move || take_focus(&focus));
            },
            Duration::from_millis(left as u64),
        );
    });
}

/// Moves the focus to the element `id`, once the list is redrawn.
fn take_focus(id: &str) {
    give_focus(document().get_element_by_id(id));
}

/// Moves the focus to `target`, if what was redrawn left it nowhere; a
/// player who went on to something else keeps their place.
pub(super) fn give_focus(target: Option<web_sys::Element>) {
    let nowhere = document()
        .active_element()
        .is_none_or(|active| active.tag_name() == "BODY");
    if !nowhere {
        return;
    }
    let target = target.and_then(|element| element.dyn_into::<web_sys::HtmlElement>().ok());
    if let Some(target) = target {
        let _ = target.focus();
    }
}
