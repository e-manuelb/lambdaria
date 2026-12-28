//! Build mode's On call tab (M4.5 Task 20), in the look of the approved
//! interface (M4.6 Task 19): the project's tickets, "Give me a ticket", and
//! how the exercise works. The code and the protocol call a ticket an
//! *incident*, its first name; the player only reads "ticket".
//!
//! What each row is and which incident to ask for are decided in
//! `crate::incidents`, tested on the host; this file draws it
//! (`styles/build.css`) and sends the request.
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

use super::build::{BuildTab, Ctx, find, link_out, note, return_focus};
use super::focus::focus_is_lost;
use super::icon::{Glyph, Icon};
use super::parts::{Button, ButtonKind, Chip, EmptyState, Mark, Tone};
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

/// "Give me a ticket", which keeps the focus after an offer that failed.
const GIVE: &str = ".bm-give button";
/// The shortest time an offer shows as running, in milliseconds. The
/// second click of a double click always falls inside it, so it can never
/// ask for a second incident.
const OFFER_MIN_MS: f64 = 500.0;

/// Where the offer request is.
// Book ch. 6 (enums): one value for the button and the message, so they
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
        <EmptyState mark=Mark::Icon(Icon::Bell)>
            <p class="bm-text">{t(l, "oncall-no-project")}</p>
            <Button label=t(l, "oncall-go-project") kind=ButtonKind::Main
                on_press=Callback::new(move |()| ctx.tab.set(BuildTab::Project)) />
        </EmptyState>
        {how_view(l)}
    }
    .into_any()
}

/// The tab of a linked project. How an offer goes changes only the button
/// and the message, so the button keeps the focus.
pub(super) fn incidents_view(ctx: Ctx, project: &ProjectView) -> AnyView {
    let l = ctx.lang;
    let track = project.track;
    let rows = rows(project);
    // Every incident is locked: only which stage to pass first.
    if let Some(n) = first_stage_needed(&rows) {
        // The text below already says what a stage refusal says.
        let refusal = move || {
            ctx.offer.with(|phase| match phase {
                OfferPhase::Refused(OfferRefused::StageNotPassed { .. }) => None,
                phase => refusal_note(l, phase),
            })
        };
        return view! {
            <div role="alert">{refusal}</div>
            <EmptyState mark=Mark::Icon(Icon::Bell)>
                <p class="bm-text">{t_args(l, "oncall-empty", &[("n", Arg::Num(i64::from(n)))])}</p>
            </EmptyState>
            {how_view(l)}
        }
        .into_any();
    }
    let nothing_free = first_available(&rows).is_none();
    let no_rows = rows.is_empty();
    // Said once the player asked, or at once when the catalog is empty,
    // and only while it is true: a check that passes a stage clears it.
    let none_left =
        move || nothing_free && (no_rows || ctx.offer.with(|phase| *phase == OfferPhase::NoneLeft));
    let none_left_text = t(l, none_left_key(&rows));
    let list = rows
        .iter()
        .map(|row| incident_row(l, track, &project.repo, row))
        .collect_view();
    view! {
        <div class="bm-row bm-call">
            <p class="bm-small">{t(l, "oncall-intro")}</p>
            <div class="bm-give">
                <Button label=t(l, "oncall-give-me") kind=ButtonKind::Main icon=Icon::Bell
                    busy=Signal::derive(move || {
                        ctx.offer.with(|phase| *phase == OfferPhase::Offering)
                    })
                    off=Signal::derive(none_left)
                    on_press=Callback::new(move |()| give(ctx, track)) />
            </div>
        </div>
        <div role="status">
            {move || none_left().then(|| note("bm-note", Icon::Info, none_left_text.clone()))}
        </div>
        <div role="alert">{move || ctx.offer.with(|phase| refusal_note(l, phase))}</div>
        {(!no_rows).then(|| view! { <ol class="bm-tickets">{list}</ol> })}
        {how_view(l)}
    }
    .into_any()
}

/// Why the last offer did not go through, if it did not.
fn refusal_note(l: Lang, phase: &OfferPhase) -> Option<AnyView> {
    // Book ch. 6 (match): only two phases have something to say.
    match phase {
        OfferPhase::Refused(refused) => {
            let key = offer_refusal_key(refused);
            Some(match refused {
                OfferRefused::StageNotPassed { needs_stage } => {
                    let n = Arg::Num(i64::from(*needs_stage));
                    note("bm-note", Icon::Info, t_args(l, key, &[("n", n)]))
                }
                OfferRefused::NoIncident | OfferRefused::AlreadyClosed => {
                    note("bm-note bm-warn", Icon::Warn, t(l, key))
                }
            })
        }
        OfferPhase::Failed(error) => {
            Some(note("bm-note bm-bad", Icon::Warn, t(l, failure_key(error))))
        }
        OfferPhase::Idle | OfferPhase::Offering | OfferPhase::NoneLeft => None,
    }
}

/// The id of an offered incident's link, which takes the focus once the
/// offer goes through.
fn link_id(incident: &str) -> String {
    format!("oncall-open-{incident}")
}

/// One ticket: its insignia (in colour once fixed), title, state, summary,
/// stage and its link on GitHub, when it has one.
fn incident_row(l: Lang, track: Track, repo: &RepoRef, row: &Row) -> AnyView {
    // Book ch. 13 (closures): `move` copies the number in. The chip below is
    // drawn later and may not borrow `row`, which is only lent to us.
    let stage = i64::from(row.needs_stage);
    let n = move || Arg::Num(stage);
    let see = |issue: u32| t_args(l, "oncall-view-issue", &[("n", Arg::Num(i64::from(issue)))]);
    // The chip's colour and icon, and the link.
    let (chip, link) = match &row.state {
        RowState::Closed { issue } => (
            Some((Tone::Good, Icon::Check)),
            issue.map(|issue| link_out(l, see(issue), issue_url(repo, issue))),
        ),
        RowState::Open { issue } => (
            Some((Tone::Bad, Icon::Warn)),
            Some(link_button(
                l,
                None,
                "ui-btn bm-create",
                see(*issue),
                issue_url(repo, *issue),
            )),
        ),
        // A real link whose address came with the incident: a tab opened by
        // code after a request is blocked as a popup.
        RowState::Offered { link } => (
            Some((Tone::Plain, Icon::Bell)),
            link.clone().map(|href| {
                link_button(
                    l,
                    Some(link_id(&row.id)),
                    "ui-btn ui-main bm-create",
                    t(l, "oncall-open-issue"),
                    href,
                )
            }),
        ),
        RowState::Available => (None, None),
        RowState::Locked => (Some((Tone::Off, Icon::Lock)), None),
    };
    // `None` for an available incident: it has no state to tell.
    let chip = chip.zip(row.state.key()).map(|((tone, icon), key)| {
        view! { <Chip tone=tone><Glyph icon=icon />{t_args(l, key, &[("n", n())])}</Chip> }
    });
    let earned = matches!(row.state, RowState::Closed { .. });
    let insignia = Insignia::Incident {
        track,
        id: row.id.clone(),
    };
    view! {
        <li class="bm-box">
            <div class="bm-h">
                <span class="bm-ins" role="img"
                    aria-label=insignia_label(l, &insignia, Some(&row.title), earned)
                    inner_html=incident_insignia(earned, 2)></span>
                <h3>{row.title.clone()}</h3>
                {chip}
            </div>
            // Book ch. 6 (`Option`): `map` on `None` stays `None`, and
            // Leptos draws nothing for it, not even an empty `<p>`.
            {row.summary.clone().map(|summary| view! { <p class="bm-text">{summary}</p> })}
            <p class="bm-small">{t_args(l, "oncall-needs", &[("n", n())])}</p>
            {link}
        </li>
    }
    .into_any()
}

/// A link to GitHub drawn as a button. It opens in a new tab, and is read out
/// as such.
fn link_button(
    l: Lang,
    id: Option<String>,
    class: &'static str,
    text: String,
    href: String,
) -> AnyView {
    let label = t_args(l, "build-external", &[("label", Arg::Text(&text))]);
    view! {
        <a id=id class=class href=href target="_blank" rel="noopener noreferrer" aria-label=label>
            <span>{text}</span>
            <Glyph icon=Icon::External />
        </a>
    }
    .into_any()
}

/// "How it works": what the player does on GitHub.
fn how_view(l: Lang) -> AnyView {
    let label = format!("{INCIDENT_LABEL_PREFIX}<id>");
    let first = t_args(l, "oncall-how-1", &[("label", Arg::Text(&label))]);
    // The label is drawn as code, so the sentence is cut around it.
    let (before, after) = first.split_once(&label).unwrap_or((&first, ""));
    view! {
        <section class="bm-box">
            <div class="bm-h"><Glyph icon=Icon::Info /><h3>{t(l, "oncall-how-title")}</h3></div>
            <ol class="bm-how">
                <li>{before.to_string()}<code>{label.clone()}</code>{after.to_string()}</li>
                <li>{t(l, "oncall-how-2")}</li>
                <li>{t(l, "oncall-how-3")}</li>
            </ol>
        </section>
    }
    .into_any()
}

/// "Give me a ticket": asks for the first available one, or says there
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
                let (phase, offered) = match answer {
                    Ok(offer) => {
                        ctx.screen.update(|screen| {
                            if let Some(screen) = screen {
                                with_offered(screen, track, &id, offer.url);
                            }
                        });
                        (OfferPhase::Idle, Some(id))
                    }
                    Err(OfferFailure::Refused(why)) => (OfferPhase::Refused(why), None),
                    Err(OfferFailure::Failed(error)) => (OfferPhase::Failed(error), None),
                };
                // `try_`: the panel, which owns these signals, may be
                // closed by now, or show another track.
                let here = ctx.track.try_get_untracked() == Some(Some(track));
                ctx.offer
                    .try_set(if here { phase } else { OfferPhase::Idle });
                request_animation_frame(move || place_focus(offered.as_deref()));
            },
            Duration::from_millis(left as u64),
        );
    });
}

/// Once the list is redrawn: the focus goes from the button to the link of
/// the ticket just `offered`, the next thing to press. A player who went on
/// to something else keeps their place.
fn place_focus(offered: Option<&str>) {
    let link = offered.and_then(|id| document().get_element_by_id(&link_id(id)));
    let on_button = find(&format!("{GIVE}:focus")).is_some();
    match link.and_then(|link| link.dyn_into::<web_sys::HtmlElement>().ok()) {
        Some(link) if link_takes_focus(on_button, focus_is_lost()) => {
            let _ = link.focus();
        }
        _ => return_focus(Some(GIVE)),
    }
}

/// Whether the new link takes the focus: from the button that asked for it, or
/// when nothing has it.
fn link_takes_focus(on_button: bool, lost: bool) -> bool {
    on_button || lost
}

/// Moves the focus to `target`, if what was redrawn left it nowhere; a
/// player who went on to something else keeps their place.
pub(super) fn give_focus(target: Option<web_sys::Element>) {
    if !focus_is_lost() {
        return;
    }
    let target = target.and_then(|element| element.dyn_into::<web_sys::HtmlElement>().ok());
    if let Some(target) = target {
        let _ = target.focus();
    }
}

#[cfg(test)]
mod tests {
    use lambdaria_shared::build::{IncidentPreview, IncidentState};

    use super::*;
    use crate::css;
    use crate::incidents::tests::{preview, project, view};
    use crate::ui::build::tests::two_projects;

    /// The tab of a project with these tickets, after an offer that ended as
    /// `phase`.
    fn tab(asked: &[IncidentState], free: &[IncidentPreview], phase: OfferPhase) -> String {
        let states = asked.iter().enumerate();
        let asked = states.map(|(n, state)| view(&format!("asked-{n}"), *state));
        let project = project(asked.collect(), free.to_vec());
        Owner::new().with(|| {
            let ctx = two_projects();
            ctx.offer.set(phase);
            incidents_view(ctx, &project).to_html()
        })
    }

    /// What a button that drops the presses has (`ui/parts.rs`).
    const OFF: &str = r#"aria-disabled="true""#;
    const NONE_LEFT: &str = "No new tickets now.";
    const LIST: &str = "bm-tickets";

    #[test]
    fn the_button_is_off_only_when_there_is_nothing_to_give() {
        // Stage 0 has passed, and stage 3 has not (`project`).
        let (free, locked) = (preview("free", 0), preview("locked", 3));
        let offered = [IncidentState::Offered];

        // A ticket is free again, such as after a check that passed a stage:
        // what the last press said is over.
        let html = tab(&offered, &[free, locked.clone()], OfferPhase::NoneLeft);
        assert!(!html.contains(OFF), "{html}");
        assert!(!html.contains(NONE_LEFT), "{html}");
        assert!(html.contains(LIST), "{html}");

        // Nothing is free: said once the player asks, and not before.
        let html = tab(&offered, std::slice::from_ref(&locked), OfferPhase::Idle);
        assert!(!html.contains(OFF), "{html}");
        assert!(!html.contains(NONE_LEFT), "{html}");
        let html = tab(&offered, &[locked], OfferPhase::NoneLeft);
        assert!(html.contains(OFF), "{html}");
        assert!(html.contains(NONE_LEFT), "{html}");
    }

    #[test]
    fn a_track_without_tickets_says_so_at_once() {
        let html = tab(&[], &[], OfferPhase::Idle);
        let said = "Tickets for this track are still being prepared.";
        assert!(html.contains(said), "{html}");
        assert!(html.contains(OFF), "{html}");
        // No list at all, not even an empty one.
        assert!(!html.contains(LIST), "{html}");
    }

    /// With every ticket locked, the tab already says which stage to pass.
    #[test]
    fn a_locked_tab_says_the_stage_once() {
        let html = |phase| tab(&[], &[preview("locked", 3)], phase);
        let said = "Pass stage 3 to get tickets.";
        let stage = OfferRefused::StageNotPassed { needs_stage: 3 };
        for phase in [OfferPhase::Idle, OfferPhase::Refused(stage)] {
            let html = html(phase);
            assert_eq!(html.matches(said).count(), 1, "{html}");
        }
        // Anything else that went wrong is still said.
        let html = html(OfferPhase::Failed(ApiError::Network));
        assert!(html.contains("Could not reach the server."), "{html}");
    }

    #[test]
    fn a_new_ticket_takes_the_focus_from_the_button_that_asked() {
        assert!(link_takes_focus(true, false));
        assert!(link_takes_focus(false, true));
        // The player went on to something else.
        assert!(!link_takes_focus(false, false));
        let code = css::code("src/ui/incidents.rs");
        for line in [
            "let on_button = find(&format!(\"{GIVE}:focus\")).is_some();",
            "if link_takes_focus(on_button, focus_is_lost())",
        ] {
            assert!(code.contains(line), "{line}");
        }
    }

    fn html(lang: Lang, state: RowState) -> String {
        let repo = RepoRef {
            owner: "ana".into(),
            name: "helpdesk".into(),
        };
        let row = Row {
            id: "slow-query".into(),
            title: "Lista".into(),
            summary: None,
            needs_stage: 3,
            state,
        };
        Owner::new().with(|| incident_row(lang, Track::Rust, &repo, &row).to_html())
    }

    /// The game does not know why a ticket is still open: it says that the
    /// ticket waits for the player, and never that something failed.
    #[test]
    fn open_ticket_never_claims_a_failure() {
        for (lang, said) in [
            (Lang::Pt, ["esperando você", "Ver a issue #15"]),
            (Lang::En, ["waiting for you", "See issue #15"]),
        ] {
            let html = html(lang, RowState::Open { issue: 15 });
            for text in said {
                assert!(html.contains(text), "{text}: {html}");
            }
            assert!(html.contains("https://github.com/ana/helpdesk/issues/15"));
            let html = html.to_lowercase();
            let words: Vec<&str> = html.split(|c: char| !c.is_alphanumeric()).collect();
            // Whole words: "red" also starts others.
            for claim in ["ci", "red"] {
                assert!(!words.contains(&claim), "{claim}: {html}");
            }
            // Beginnings, for every form: "falhou", "falharam", "falhando".
            for claim in ["fail", "broke", "error", "vermelh", "falh", "quebr", "erro"] {
                let said = words.iter().any(|word| word.starts_with(claim));
                assert!(!said, "{claim}: {html}");
            }
        }
    }

    /// Only a ticket just offered has the main button, and only one with an
    /// address has a link at all.
    #[test]
    fn each_state_has_its_own_link() {
        let offered = |link: Option<&str>| RowState::Offered {
            link: link.map(str::to_string),
        };
        let new = html(Lang::En, offered(Some("https://github.com/new")));
        assert!(new.contains("Open the issue on GitHub"), "{new}");
        assert!(new.contains("ui-main"), "{new}");
        assert!(new.contains(r#"id="oncall-open-slow-query""#), "{new}");
        let open = html(Lang::En, RowState::Open { issue: 15 });
        assert!(!open.contains("ui-main"), "{open}");
        for state in [
            offered(None),
            RowState::Closed { issue: None },
            RowState::Available,
            RowState::Locked,
        ] {
            let html = html(Lang::En, state);
            assert!(!html.contains("<a "), "{html}");
        }
    }

    /// "Ticket" is the player's word on this tab, in both languages.
    #[test]
    fn the_tab_never_says_incident() {
        for lang in Lang::ALL {
            for name in ["project", "main"] {
                let file = format!("locales/{}/{name}.ftl", lang.tag());
                let texts = css::read(&file);
                let of_the_tab = texts
                    .lines()
                    .filter(|line| line.starts_with("oncall-") || line.starts_with("insignia-"))
                    .filter_map(|line| line.split_once(" = "));
                for (key, text) in of_the_tab {
                    assert!(!text.to_lowercase().contains("inciden"), "{key}: {text}");
                }
            }
        }
    }
}
