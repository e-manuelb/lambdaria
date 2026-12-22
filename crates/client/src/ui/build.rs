//! Build mode's panel (M4.5 Task 10): the Project tab, where a player
//! links a GitHub repository made from the track's template and follows
//! its stages, beside the Workshop tab (`ui/workshop.rs`) and the On call
//! tab (`ui/incidents.rs`).
//!
//! The look follows the approved reference
//! `docs/superpowers/specs/assets/m4-5-build-mode/index.html`
//! (`?view=build&state=...`). What to show is decided in `crate::build`,
//! tested on the host; this file only draws it and sends the requests.

use lambdaria_shared::build::{BuildScreen, CheckRefused, LinkRefused, ProjectView, StageView};
use lambdaria_shared::content::Track;
use leptos::prelude::*;
use leptos::task::spawn_local;

use crate::api::{self, ApiError, BuildRefusal};
use crate::build::{
    Mark, ProjectTab, check_refusal_key, check_retry_at, failure_key, generate_url, guide_file,
    guide_url, is_complete, link_refusal_key, local_hhmm, local_time, next_stage, only, pick_track,
    project_tab, project_xp, repo_url, retry_hhmm, stages_done, template, tracks, unix_seconds,
    with_checked, with_linked, with_shown, with_unlinked,
};
use crate::i18n::{Arg, Lang, t, t_args};
use crate::net::SERVER_URL;
use crate::render::insignia;
use crate::ui::ide::workshop::exercise_view;
use crate::ui::incidents::{
    OfferPhase, incidents_view, no_project_view as oncall_no_project, take_focus,
};
use crate::ui::legal::date_text;
use crate::ui::pixel;
use crate::ui::player_card::{CLOSE_ICON, Icon};
use crate::ui::workshop::{Workshop, card_view, workshop_view};

/// "Opens in a new tab": an arrow out of a box.
pub(super) const EXT_ICON: &str =
    r#"<path d="M13.5 4.5h6v6"/><path d="M19.5 4.5 11 13"/><path d="M17 14v5.5H4.5V7H10"/>"#;
/// Two chain links, on the Link button.
const LINK_ICON: &str = r#"<path d="M10 14a3.5 3.5 0 0 0 5 0l3.5-3.5a3.5 3.5 0 0 0-5-5L12 7"/><path d="M14 10a3.5 3.5 0 0 0-5 0l-3.5 3.5a3.5 3.5 0 0 0 5 5L12 17"/>"#;
/// A round arrow, on "Check my CI".
const AGAIN_ICON: &str = r#"<path d="M19 8a7.5 7.5 0 1 0 .8 6"/><path d="M19.5 3.5v5h-5"/>"#;
const CLOCK_ICON: &str = r#"<circle cx="12" cy="12" r="8.5"/><path d="M12 7.5V12l3 2"/>"#;
pub(super) const WARN_ICON: &str = r#"<path d="M12 3.8 21.2 19.5H2.8z"/><path d="M12 9.5v4.8"/><circle cx="12" cy="16.9" r=".9" fill="currentColor" stroke="none"/>"#;
pub(super) const PASSED_ICON: &str =
    r#"<circle cx="12" cy="12" r="8.5"/><path d="M8 12.3l2.7 2.7L16.2 9.5"/>"#;
pub(super) const FAILED_ICON: &str =
    r#"<circle cx="12" cy="12" r="8.5"/><path d="M9 9l6 6M15 9l-6 6"/>"#;
const NOT_CHECKED_ICON: &str = r#"<circle cx="12" cy="12" r="8.5"/><path d="M8 12h8"/>"#;
const WAITING_ICON: &str = r#"<path d="M7 3.5h10M7 20.5h10"/><path d="M8 3.5c0 4.5 8 4.5 8 8.5s-8 4-8 8.5M16 3.5c0 4.5-8 4.5-8 8.5s8 4 8 8.5"/>"#;
const REPO_ICON: &str = r#"<path d="M5.5 4.5h11a2 2 0 0 1 2 2v13h-11a2 2 0 0 1-2-2z"/><path d="M5.5 17.5a2 2 0 0 1 2-2h11"/><path d="M9 8h6"/>"#;
const BRANCH_ICON: &str = r#"<circle cx="7" cy="6" r="2"/><circle cx="7" cy="18" r="2"/><circle cx="17" cy="8" r="2"/><path d="M7 8v8M17 10c0 4-10 2-10 6"/>"#;
const UNLINK_ICON: &str = r#"<path d="M9.5 14.5 7 17a3 3 0 0 1-4.2-4.2l2.5-2.5M14.5 9.5 17 7a3 3 0 0 1 4.2 4.2l-2.5 2.5"/><path d="M8 4.5 9 7M4.5 8 7 9M16 19.5 15 17M19.5 16 17 15"/>"#;

/// The panel's tabs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum BuildTab {
    #[default]
    Project,
    Workshop,
    OnCall,
}

/// Where the Link request is.
// Book ch. 6 (enums): each phase carries only what it needs, such as the
// reason of a refusal; the view matches on it to pick the text.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum LinkPhase {
    #[default]
    Idle,
    Linking,
    Refused(LinkRefused),
    /// Refused for now: too soon, or GitHub is busy until a time.
    Later(CheckRefused),
    Failed(ApiError),
}

/// Where the "Check my CI" request is.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum CheckPhase {
    #[default]
    Idle,
    Checking,
    Refused(CheckRefused),
    Failed(ApiError),
}

/// How the panel opens: on the Project tab with nothing typed, unless a
/// debug view (`debug.rs`) asks for one of its states.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Start {
    pub tab: BuildTab,
    pub url: String,
    pub link: LinkPhase,
    pub check: CheckPhase,
    pub offer: OfferPhase,
    /// The unlink confirmation is open.
    pub confirm: bool,
}

/// Everything the panel's pieces share. Every field is a signal handle
/// (or plain data that is `Copy`), so the struct is `Copy` and each
/// closure below takes its own copy.
// Book ch. 5 (structs) and ch. 13 (closures): one value to move into the
// closures instead of many separate captures.
#[derive(Clone, Copy)]
pub(super) struct Ctx {
    pub(super) lang: Lang,
    pub(super) screen: RwSignal<Option<BuildScreen>>,
    pub(super) track: RwSignal<Option<Track>>,
    pub(super) tab: RwSignal<BuildTab>,
    url: RwSignal<String>,
    link: RwSignal<LinkPhase>,
    check: RwSignal<CheckPhase>,
    pub(super) offer: RwSignal<OfferPhase>,
    confirm: RwSignal<bool>,
    /// The browser's clock, in minutes ahead of UTC.
    offset: i32,
    login: StoredValue<String>,
    /// The tracks with workshop exercises.
    workshop: Memo<Vec<Track>>,
    /// The Workshop tab's own state.
    ws: Workshop,
}

/// Minutes the player's clock is ahead of UTC (Brazil: -180).
fn utc_offset_minutes() -> i32 {
    // `getTimezoneOffset` counts the other way round (Brazil: +180).
    -(web_sys::js_sys::Date::new_0().get_timezone_offset() as i32)
}

/// Now, in seconds since 1970-01-01 UTC.
fn now_seconds() -> i64 {
    (web_sys::js_sys::Date::now() / 1000.0) as i64
}

/// Runs `then` once `utc` (a server time) has come, right away if it
/// already has; for the "try again at" refusals, which unlock by
/// themselves.
fn when_time_comes(utc: &str, then: impl FnOnce() + 'static) {
    let wait = unix_seconds(utc).map_or(0, |at| (at - now_seconds()).max(0));
    let ms = u64::try_from(wait).unwrap_or(0).saturating_mul(1000) + 500;
    set_timeout(then, std::time::Duration::from_millis(ms));
}

/// A link to GitHub that opens in a new tab, read out as such.
pub fn gh_link(lang: Lang, text: String, href: String, class: &'static str) -> impl IntoView {
    let label = t_args(lang, "build-external", &[("label", Arg::Text(&text))]);
    view! {
        <a class=class href=href target="_blank" rel="noopener noreferrer" aria-label=label>
            <span>{text}</span>
            <Icon paths=EXT_ICON />
        </a>
    }
}

/// Build mode's panel, over the game: the scrim, the header, the tabs,
/// the track and the open tab's body.
#[component]
pub fn Build(
    lang: Lang,
    /// The answer of `GET /me/build`; the panel updates it as requests
    /// come back, so the HUD and a reopened panel agree.
    screen: RwSignal<Option<BuildScreen>>,
    /// The tracks with workshop exercises.
    workshop: Memo<Vec<Track>>,
    /// The workshop's state, which outlives the panel.
    ws: Workshop,
    /// The account's own track, shown first.
    mine: Option<Track>,
    /// The account's GitHub login, for the "not yours" refusal.
    login: String,
    start: Start,
    on_close: Callback<()>,
) -> impl IntoView {
    let first = screen.with_untracked(|s| {
        s.as_ref()
            .and_then(|s| pick_track(&workshop.with_untracked(|w| tracks(s, w, mine)), mine))
    });
    let ctx = Ctx {
        lang,
        screen,
        track: RwSignal::new(first),
        tab: RwSignal::new(start.tab),
        url: RwSignal::new(start.url),
        link: RwSignal::new(start.link),
        check: RwSignal::new(start.check),
        offer: RwSignal::new(start.offer),
        confirm: RwSignal::new(start.confirm),
        offset: utc_offset_minutes(),
        login: StoredValue::new(login),
        workshop,
        ws,
    };
    // What the body draws: news of another track leaves the address field,
    // and its focus, alone.
    let shown = Memo::new(move |_| {
        let track = ctx.track.get()?;
        Some((track, only(ctx.screen.get()?, track)))
    });
    // The list of the track on screen, fetched when it is first shown.
    Effect::new(move |_| {
        if let Some(track) = ctx.track.get() {
            ws.fetch(track, lang);
        }
    });
    // Closing the panel stops a download or a run.
    on_cleanup(move || {
        ws.step_back();
    });
    let l = lang;
    // The tracks the chips offer, in the catalog's order.
    let all = Memo::new(move |_| {
        screen.with(|s| {
            s.as_ref()
                .map(|s| workshop.with(|w| tracks(s, w, mine)))
                .unwrap_or_default()
        })
    });
    let close = move |_| on_close.run(());
    let tab_button = move |which: BuildTab, key: &'static str| {
        view! {
            <button id=key class="tab" role="tab" type="button"
                aria-selected=move || (ctx.tab.get() == which).to_string()
                on:click=move |_| ctx.tab.set(which)>
                {t(l, key)}
            </button>
        }
    };
    let chips = move || {
        let list = all.get();
        let several = list.len() > 1;
        list.into_iter()
            .map(|track| track_chip(ctx, track, several))
            .collect_view()
    };
    let panel = move || {
        view! {
        <div class="scrim" on:click=close></div>
        <div class="cat bm" role="dialog" aria-modal="true" aria-labelledby="bm-t">
            <div class="cat-h">
                <span class="bk" inner_html=pixel::hammer(2)></span>
                <h2 id="bm-t">{t(l, "build-title")}</h2>
                <button class="icon-btn" type="button" aria-label=t(l, "dialog-close") on:click=close>
                    <Icon paths=CLOSE_ICON />
                </button>
            </div>
            <div class="tabs" role="tablist" aria-label=t(l, "build-title")>
                {tab_button(BuildTab::Project, "build-tab-project")}
                {tab_button(BuildTab::Workshop, "build-tab-workshop")}
                {tab_button(BuildTab::OnCall, "build-tab-oncall")}
            </div>
            <div class="trow">{chips}</div>
            <div class="cat-b" role="tabpanel">{move || body(ctx, shown)}</div>
            {move || ctx.confirm.get().then(|| confirm_view(ctx))}
            {move || ws.card.get().map(|card| card_view(ws, l, card))}
        </div>
        }
    };
    // An open exercise takes the panel's place.
    move || match ws.opened.get() {
        Some(opened) => exercise_view(ws, l, opened),
        None => panel().into_any(),
    }
}

/// A track's chip: its colour band and name; a button when the player
/// has several tracks to pick from.
fn track_chip(ctx: Ctx, track: Track, several: bool) -> AnyView {
    if !several {
        return track_mark(ctx.lang, track).into_any();
    }
    let (style, name, label) = chip_parts(ctx.lang, track);
    view! {
        <button class="tchip tchip-b" type="button" aria-label=label
            aria-pressed=move || (ctx.track.get() == Some(track)).to_string()
            on:click=move |_| {
                ctx.track.set(Some(track));
                ctx.link.set(LinkPhase::Idle);
                ctx.check.set(CheckPhase::Idle);
                settle_offer(ctx);
            }>
            <i style=style></i>
            {name}
        </button>
    }
    .into_any()
}

/// A track's chip that only names it.
pub(super) fn track_mark(l: Lang, track: Track) -> impl IntoView {
    let (style, name, label) = chip_parts(l, track);
    view! {
        <span class="tchip" aria-label=label>
            <i style=style></i>
            {name}
        </span>
    }
}

/// A chip's colour band, name and label.
fn chip_parts(l: Lang, track: Track) -> (String, String, String) {
    let band = insignia::track_band(track);
    let style = format!(
        "background:{};box-shadow:inset 1px 1px 0 {},inset -1px -1px 0 {}",
        band.base, band.light, band.dark
    );
    let name = t(l, &format!("track-{}", track.id()));
    let label = t_args(l, "build-track", &[("track", Arg::Text(&name))]);
    (style, name, label)
}

/// Forgets how the last offer ended. One still running stays: it settles
/// by itself, and until then no other may start.
fn settle_offer(ctx: Ctx) {
    if ctx.offer.get_untracked() != OfferPhase::Offering {
        ctx.offer.set(OfferPhase::Idle);
    }
}

/// The open tab's body, rebuilt when the screen, the track, the tab or a
/// request's phase changes (not when the address is typed: the field
/// keeps its focus).
fn body(ctx: Ctx, shown: Memo<Option<(Track, BuildScreen)>>) -> AnyView {
    // A copy of the screen, so the pieces below may read the signal again.
    let Some((track, screen)) = shown.get() else {
        return ().into_any();
    };
    let l = ctx.lang;
    let tab = ctx.tab.get();
    if tab == BuildTab::Project {
        keep_focus();
    }
    let screen = &screen;
    {
        let name = t(l, &format!("track-{}", track.id()));
        match tab {
            BuildTab::Project => match tab_of(ctx, screen, track) {
                ProjectTab::Linked(project) => linked_view(ctx, project).into_any(),
                ProjectTab::NotLinked => {
                    not_linked_view(ctx, track, &name, screen.retry_at.as_deref()).into_any()
                }
                ProjectTab::NoProject => view! {
                    <div class="empty dorm">
                        <span class="ins" inner_html=pixel::hammer(4)></span>
                        <p>{t(l, "build-dormant-only")}</p>
                    </div>
                }
                .into_any(),
                ProjectTab::Dormant => view! {
                    <div class="empty dorm">
                        <span class="ins" inner_html=pixel::hammer(4)></span>
                        <p>{t(l, "build-dormant")}</p>
                        <button class="btn primary" type="button"
                            on:click=move |_| ctx.tab.set(BuildTab::Workshop)>
                            {t(l, "build-open-workshop")}
                        </button>
                    </div>
                }
                .into_any(),
            },
            BuildTab::Workshop => workshop_view(ctx.ws, l, track),
            BuildTab::OnCall => match tab_of(ctx, screen, track) {
                ProjectTab::Linked(project) => incidents_view(ctx, project),
                _ => oncall_no_project(ctx),
            },
        }
    }
}

/// Before the Project tab is redrawn: if the steps to link leave with the
/// focus, it goes to the tab's button: that names what the player sees now,
/// and the new content follows the tabs.
fn keep_focus() {
    // The page still shows the old steps here. While linking, the field is
    // disabled, and the browser already took the focus off it.
    let held = document().query_selector(".bm .steps :focus, .bm #repo-url:disabled");
    if !matches!(held, Ok(Some(_))) {
        return;
    }
    request_animation_frame(|| {
        if document().get_element_by_id("repo-url").is_none() {
            take_focus("build-tab-project");
        }
    });
}

/// The Project tab of `track` for this panel's account.
fn tab_of(ctx: Ctx, screen: &BuildScreen, track: Track) -> ProjectTab<'_> {
    ctx.workshop.with(|w| project_tab(screen, track, w))
}

/// The "try again at" banner (too soon: blue; GitHub busy: amber).
fn later_banner(ctx: Ctx, refused: &CheckRefused) -> AnyView {
    let l = ctx.lang;
    let time = check_retry_at(refused)
        .and_then(|at| retry_hhmm(at, ctx.offset))
        .unwrap_or_default();
    let text = t_args(l, check_refusal_key(refused), &[("time", Arg::Text(&time))]);
    match refused {
        CheckRefused::TooSoon { .. } => view! {
            <div class="banner info" role="status">
                <Icon paths=CLOCK_ICON />
                <span>{text}</span>
            </div>
        }
        .into_any(),
        _ => view! {
            <div class="banner warn" role="status">
                <Icon paths=WARN_ICON />
                <span>{text}</span>
            </div>
        }
        .into_any(),
    }
}

/// The text under the address field for a refused link.
fn refusal_text(ctx: Ctx, track_name: &str, refused: &LinkRefused) -> String {
    let l = ctx.lang;
    let key = link_refusal_key(refused);
    // Book ch. 6 (match): the template the server named, when it named one.
    let expected = match refused {
        LinkRefused::WrongTemplate { expected } => expected.clone(),
        _ => String::new(),
    };
    let login = ctx.login.get_value();
    t_args(
        l,
        key,
        &[
            ("login", Arg::Text(&login)),
            ("template", Arg::Text(&expected)),
            ("track", Arg::Text(track_name)),
        ],
    )
}

/// The Project tab before a link: create the repository, then paste its
/// address.
fn not_linked_view(ctx: Ctx, track: Track, track_name: &str, busy_until: Option<&str>) -> AnyView {
    let l = ctx.lang;
    let phase = ctx.link.get();
    let linking = phase == LinkPhase::Linking;
    // GitHub busy for the whole screen (the answer of `GET /me/build`), or
    // a link refused until a time.
    let later = match (&phase, busy_until) {
        (LinkPhase::Later(refused), _) => Some(refused.clone()),
        (_, Some(at)) => Some(CheckRefused::GitHubBusy {
            retry_at: at.to_string(),
        }),
        _ => None,
    };
    let blocked = later.is_some();
    let error = match &phase {
        LinkPhase::Refused(refused) => Some(refusal_text(ctx, track_name, refused)),
        LinkPhase::Failed(error) => Some(t(l, failure_key(error))),
        _ => None,
    };
    let bad = error.is_some();
    let create = t(l, "build-create-button");
    let create_label = t_args(l, "build-external", &[("label", Arg::Text(&create))]);
    let template = template(track);
    let hint = t_args(
        l,
        "build-step-create-hint",
        &[("template", Arg::Text(&template))],
    );
    let url = ctx.url;
    let on_link = move |_| link(ctx, track);
    view! {
        {later.map(|refused| later_banner(ctx, &refused))}
        <p class="intro">{t(l, "build-intro")}</p>
        <ol class="steps">
            <li class="stepc">
                <span class="sn" aria-hidden="true">"1"</span>
                <div class="stb">
                    <h3>{t(l, "build-step-create")}</h3>
                    <p>{hint}</p>
                    <a class="btn ghost gh" href=generate_url(track) target="_blank" rel="noopener noreferrer"
                        aria-label=create_label>
                        <span>{create}</span>
                        <Icon paths=EXT_ICON />
                    </a>
                </div>
            </li>
            <li class="stepc">
                <span class="sn" aria-hidden="true">"2"</span>
                <div class="stb">
                    <h3><label for="repo-url">{t(l, "build-step-link")}</label></h3>
                    <span class="flabel" aria-hidden="true">{t(l, "build-link-label")}</span>
                    <div class="linkrow">
                        <input id="repo-url" class="tin mono" class:bad=bad type="url"
                            inputmode="url" autocomplete="off" spellcheck="false"
                            placeholder=t(l, "build-link-placeholder")
                            aria-invalid=bad.then_some("true")
                            aria-describedby=bad.then_some("link-err")
                            disabled=linking
                            prop:value=url.get_untracked()
                            on:input=move |ev| url.set(event_target_value(&ev))
                            on:keydown=move |ev| {
                                if ev.key() == "Enter" && !blocked {
                                    link(ctx, track);
                                }
                            } />
                        <button class="btn primary lbtn" type="button"
                            disabled=move || linking || blocked || url.with(|u| u.trim().is_empty())
                            aria-busy=linking.then_some("true")
                            on:click=on_link>
                            {if linking {
                                view! {
                                    <span class="spin" aria-hidden="true"></span>
                                    {t(l, "build-linking")}
                                }
                                .into_any()
                            } else {
                                view! {
                                    <Icon paths=LINK_ICON />
                                    {t(l, "build-link-button")}
                                }
                                .into_any()
                            }}
                        </button>
                    </div>
                    {error.map(|text| view! {
                        <p class="ferr" id="link-err" role="alert">
                            <Icon paths=FAILED_ICON />
                            <span>{text}</span>
                        </p>
                    })}
                </div>
            </li>
        </ol>
    }
    .into_any()
}

/// `POST /me/build/link` with the typed address.
fn link(ctx: Ctx, track: Track) {
    let url = ctx.url.get_untracked().trim().to_string();
    if url.is_empty() || ctx.link.get_untracked() == LinkPhase::Linking {
        return;
    }
    ctx.link.set(LinkPhase::Linking);
    // Book ch. 17 (async): the request runs in the background; the panel
    // shows "Linking…" meanwhile.
    spawn_local(async move {
        let body = api::link_body(track, &url);
        let answer = api::build_project(&api::api_base(SERVER_URL), "link", &body).await;
        match answer {
            Ok(project) => {
                ctx.screen.update(|s| {
                    if let Some(s) = s {
                        with_linked(s, project);
                    }
                });
                ctx.url.set(String::new());
                ctx.link.set(LinkPhase::Idle);
                ctx.check.set(CheckPhase::Idle);
            }
            Err(BuildRefusal::Link(refused)) => ctx.link.set(LinkPhase::Refused(refused)),
            Err(BuildRefusal::Check(refused)) => {
                if let Some(at) = check_retry_at(&refused) {
                    when_time_comes(at, move || {
                        if matches!(ctx.link.try_get_untracked(), Some(LinkPhase::Later(_))) {
                            ctx.link.try_set(LinkPhase::Idle);
                        }
                    });
                }
                ctx.link.set(LinkPhase::Later(refused));
            }
            Err(BuildRefusal::Failed(error)) => ctx.link.set(LinkPhase::Failed(error)),
        }
    });
}

/// `POST /me/build/check` for the linked project.
fn check(ctx: Ctx, track: Track) {
    if ctx.check.get_untracked() == CheckPhase::Checking {
        return;
    }
    ctx.check.set(CheckPhase::Checking);
    spawn_local(async move {
        let body = api::track_body(track);
        let answer = api::build_project(&api::api_base(SERVER_URL), "check", &body).await;
        match answer {
            Ok(project) => {
                ctx.screen.update(|s| {
                    if let Some(s) = s {
                        with_checked(s, project);
                    }
                });
                ctx.check.set(CheckPhase::Idle);
                settle_offer(ctx);
            }
            Err(BuildRefusal::Check(refused)) => {
                if let Some(at) = check_retry_at(&refused) {
                    when_time_comes(at, move || {
                        if matches!(ctx.check.try_get_untracked(), Some(CheckPhase::Refused(_))) {
                            ctx.check.try_set(CheckPhase::Idle);
                        }
                    });
                }
                ctx.check.set(CheckPhase::Refused(refused));
            }
            Err(BuildRefusal::Link(_)) => ctx.check.set(CheckPhase::Failed(ApiError::BadBody)),
            Err(BuildRefusal::Failed(error)) => ctx.check.set(CheckPhase::Failed(error)),
        }
    });
}

/// `POST /me/build/visibility`: the repository link on the profile, on
/// or off.
fn set_shown(ctx: Ctx, track: Track, show: bool) {
    spawn_local(async move {
        let body = api::visibility_body(track, show);
        if api::build_post(&api::api_base(SERVER_URL), "visibility", &body)
            .await
            .is_ok()
        {
            ctx.screen.update(|s| {
                if let Some(s) = s {
                    with_shown(s, track, show);
                }
            });
        }
    });
}

/// `POST /me/build/unlink`, once confirmed.
fn unlink(ctx: Ctx, track: Track) {
    spawn_local(async move {
        let body = api::track_body(track);
        if api::build_post(&api::api_base(SERVER_URL), "unlink", &body)
            .await
            .is_ok()
        {
            ctx.screen.update(|s| {
                if let Some(s) = s {
                    with_unlinked(s, track);
                }
            });
            ctx.link.set(LinkPhase::Idle);
            ctx.check.set(CheckPhase::Idle);
        }
        ctx.confirm.set(false);
    });
}

/// The Project tab of a linked project: the repository, "Check my CI",
/// the next stage, the stages and the options.
fn linked_view(ctx: Ctx, project: &ProjectView) -> impl IntoView {
    let l = ctx.lang;
    let track = project.track;
    let complete = is_complete(&project.stages);
    let repo = format!("{}/{}", project.repo.owner, project.repo.name);
    let branch = t_args(
        l,
        "build-branch",
        &[("branch", Arg::Text(&project.default_branch))],
    );
    let linked_on = local_time(&project.linked_at, ctx.offset).map(|at| {
        let date = date_text(l, (at.year, at.month, at.day));
        t_args(l, "build-linked-on", &[("date", Arg::Text(&date))])
    });
    let n = project.stages.len() as i64;
    let done = stages_done(&project.stages) as i64;
    let head = view! {
        <section class="rcard" class:done=complete>
            {if complete {
                view! { <span class="pfw ins" inner_html=insignia::portfolio_insignia(track, true, 2)></span> }
                    .into_any()
            } else {
                view! { <span class="rico"><Icon paths=REPO_ICON /></span> }.into_any()
            }}
            <div class="rinfo">
                {complete.then(|| view! { <h3 class="ctitle">{t(l, "build-complete-title")}</h3> })}
                {gh_link(l, repo.clone(), repo_url(&project.repo), "xlink repo")}
                <p class="rmeta">
                    <span><Icon paths=BRANCH_ICON />{branch}</span>
                    {linked_on.map(|text| view! { <span>{text}</span> })}
                </p>
                {complete.then(|| view! {
                    <p class="cbody">{t_args(l, "build-complete-body", &[("n", Arg::Num(n))])}</p>
                })}
            </div>
        </section>
    };
    let next = (!complete)
        .then(|| next_stage(&project.stages).map(|stage| next_view(ctx, project, stage)))
        .flatten();
    let rows = project
        .stages
        .iter()
        .map(|stage| stage_row(l, track, stage))
        .collect_view();
    let shown = project.show_on_profile;
    view! {
        <div class="plk">
            {head}
            {check_view(ctx, project)}
            {next}
            <section class="stages">
                <h3 class="sec-h">
                    {t(l, "build-stages-title")}
                    <span class="cnt">
                        {t_args(l, "build-stages-count", &[("done", Arg::Num(done)), ("n", Arg::Num(n))])}
                    </span>
                </h3>
                <ol class="slist">{rows}</ol>
            </section>
            <section class="opts2">
                <button class="sw" type="button" role="switch" aria-checked=shown.to_string()
                    on:click=move |_| set_shown(ctx, track, !shown)>
                    <span class="swt">
                        <span>{t(l, "build-show-repo")}</span>
                        <small>{t(l, if shown { "build-show-repo-on" } else { "build-show-repo-off" })}</small>
                    </span>
                    <span class="knob" aria-hidden="true"></span>
                </button>
                <button class="qdanger" type="button" on:click=move |_| ctx.confirm.set(true)>
                    <Icon paths=UNLINK_ICON />
                    <span>{t(l, "build-unlink")}</span>
                </button>
            </section>
        </div>
    }
}

/// "Check my CI", its banner, the last check and the project XP.
fn check_view(ctx: Ctx, project: &ProjectView) -> impl IntoView {
    let l = ctx.lang;
    let track = project.track;
    let phase = ctx.check.get();
    let checking = phase == CheckPhase::Checking;
    // GitHub busy for the whole screen counts as a busy refusal.
    let busy_until = ctx
        .screen
        .with_untracked(|s| s.as_ref().and_then(|s| s.retry_at.clone()));
    let refused = match (&phase, busy_until) {
        (CheckPhase::Refused(refused), _) => Some(refused.clone()),
        (_, Some(retry_at)) => Some(CheckRefused::GitHubBusy { retry_at }),
        _ => None,
    };
    let blocked = refused.is_some();
    let branch = project.default_branch.clone();
    let banner = refused.map(|refused| match refused {
        CheckRefused::Relink => {
            let text = t_args(l, "build-relink", &[("branch", Arg::Text(&branch))]);
            view! {
                <div class="banner err" role="alert">
                    <Icon paths=WARN_ICON />
                    <span>{text}</span>
                    <button class="btn small ghost" type="button" on:click=move |_| ctx.confirm.set(true)>
                        {t(l, "build-relink-button")}
                    </button>
                </div>
            }
            .into_any()
        }
        other => later_banner(ctx, &other),
    });
    let failed = match &phase {
        CheckPhase::Failed(error) => Some(t(l, failure_key(error))),
        _ => None,
    };
    let last = project
        .last_check
        .as_deref()
        .and_then(|at| local_hhmm(at, ctx.offset))
        .map(|time| {
            view! {
                <p class="meta">
                    <Icon paths=CLOCK_ICON />
                    <span>{t_args(l, "build-last-check", &[("time", Arg::Text(&time))])}</span>
                </p>
            }
        });
    let xp = i64::from(project_xp(project));
    view! {
        <section class="chk">
            {banner}
            {failed.map(|text| view! {
                <div class="banner err" role="alert">
                    <Icon paths=WARN_ICON />
                    <span>{text}</span>
                </div>
            })}
            <button class="btn primary" type="button" disabled=checking || blocked
                aria-busy=checking.then_some("true")
                on:click=move |_| check(ctx, track)>
                {if checking {
                    view! {
                        <span class="spin" aria-hidden="true"></span>
                        {t(l, "build-checking")}
                    }
                    .into_any()
                } else {
                    view! {
                        <Icon paths=AGAIN_ICON />
                        {t(l, "build-check-button")}
                    }
                    .into_any()
                }}
            </button>
            {last}
            <p class="meta xp">
                <span class="xpd" aria-hidden="true"></span>
                <span>{t_args(l, "build-xp", &[("xp", Arg::Num(xp))])}</span>
            </p>
        </section>
    }
}

/// The next stage to pass, with its guide in the repository once the
/// island that teaches it is won.
fn next_view(ctx: Ctx, project: &ProjectView, stage: &StageView) -> impl IntoView {
    let l = ctx.lang;
    let title = format!(
        "{} · {}",
        t(l, "build-next-title"),
        t_args(l, "build-stage-n", &[("n", Arg::Num(i64::from(stage.n)))])
    );
    let guide = stage.guide.as_deref().map(|path| {
        // The label names the same file the link opens.
        let path = guide_file(path, l);
        let text = t_args(l, "build-open-guide", &[("path", Arg::Text(&path))]);
        gh_link(l, text, guide_url(project, &path), "xlink")
    });
    view! {
        <section class="next">
            <h3>{title}</h3>
            {guide}
        </section>
    }
}

/// One stage: its insignia (in colour once passed), its number and its
/// state.
fn stage_row(lang: Lang, track: Track, stage: &StageView) -> impl IntoView {
    let mark = Mark::of(&stage.state);
    let icon = match mark {
        Mark::Passed => PASSED_ICON,
        Mark::Failed => FAILED_ICON,
        Mark::NotChecked => NOT_CHECKED_ICON,
        Mark::Waiting => WAITING_ICON,
    };
    let earned = mark == Mark::Passed;
    let class = format!("srow {}", mark.class());
    let mark_class = format!("smark {}", mark.class());
    view! {
        <li class=class>
            <span class="ins" inner_html=insignia::stage_insignia(track, stage.n, earned, 2)></span>
            <div class="st">
                <b>{t_args(lang, "build-stage-n", &[("n", Arg::Num(i64::from(stage.n)))])}</b>
            </div>
            <span class=mark_class>
                <Icon paths=icon />
                <span>{t(lang, mark.key())}</span>
            </span>
        </li>
    }
}

/// "Unlink owner/name?": what goes, and what stays on GitHub.
fn confirm_view(ctx: Ctx) -> impl IntoView {
    let l = ctx.lang;
    let track = ctx.track.get_untracked();
    let repo = ctx.screen.with_untracked(|s| {
        s.as_ref()
            .and_then(|s| s.projects.iter().find(|p| Some(p.track) == track))
            .map(|p| format!("{}/{}", p.repo.owner, p.repo.name))
            .unwrap_or_default()
    });
    let cancel = move |_| ctx.confirm.set(false);
    view! {
        <div class="scrim2" on:click=cancel></div>
        <div class="cfm" role="alertdialog" aria-modal="true" aria-labelledby="cf-t"
            aria-describedby="cf-b cf-w">
            <h3 id="cf-t">{t_args(l, "build-unlink-title", &[("repo", Arg::Text(&repo))])}</h3>
            <p id="cf-b">{t(l, "build-unlink-body")}</p>
            <p class="cf-warn" id="cf-w">{t(l, "build-unlink-loss")}</p>
            <div class="row-btns">
                <button class="btn ghost" type="button" on:click=cancel>{t(l, "build-cancel")}</button>
                <button class="btn danger" type="button"
                    on:click=move |_| {
                        if let Some(track) = track {
                            unlink(ctx, track);
                        }
                    }>
                    <Icon paths=UNLINK_ICON />
                    {t(l, "build-unlink")}
                </button>
            </div>
        </div>
    }
}
