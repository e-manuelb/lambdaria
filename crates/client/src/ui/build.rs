//! Build mode's panel (M4.5 Task 10), in the look of the approved interface
//! (M4.6 Task 18): the Project tab, where a player links a GitHub repository
//! made from the track's template and follows its stages, beside the Bench
//! tab (`ui/workshop.rs`) and the On call tab (`ui/incidents.rs`).
//!
//! What to show is decided in `crate::build`, tested on the host; this file
//! only draws it (`styles/build.css`) and sends the requests. The other two
//! tabs keep their older look, on a dark plate, until their own task.

use lambdaria_shared::build::{BuildScreen, CheckRefused, LinkRefused, ProjectView, StageView};
use lambdaria_shared::content::{IslandRef, Track};
use leptos::ev::KeyboardEvent;
use leptos::html::{Div, Input};
use leptos::prelude::*;
// `Track` above is a language's track; this is the trait with that name,
// for `.track()` on a signal.
use leptos::prelude::Track as _;
use leptos::task::spawn_local;
use wasm_bindgen::JsCast;
use web_sys::{Element, HtmlElement, HtmlInputElement};

use crate::api::{self, ApiError, BuildRefusal};
use crate::build::{
    Mark, ProjectTab, check_retry_at, failure_key, generate_url, guide_file, guide_url,
    is_complete, last_check_text, link_refusal_key, local_time, next_stage, only, pick_track,
    project_tab, project_xp, repo_url, retry_text, stage_line, stages_done, template, tracks,
    unix_seconds, with_checked, with_linked, with_shown, with_unlinked,
};
use crate::i18n::project::{t, t_args};
use crate::i18n::{Arg, Lang};
use crate::net::SERVER_URL;
use crate::render::insignia;
use crate::ui::focus::{hold_focus, wrap_focus};
use crate::ui::icon::{Glyph, Icon};
use crate::ui::ide::workshop::exercise_view;
use crate::ui::incidents::{
    OfferPhase, give_focus, incidents_view, no_project_view as oncall_no_project,
};
use crate::ui::legal::date_text;
use crate::ui::parts::{
    Button, ButtonKind, Chip, EmptyState, Field, Mark as BigMark, Panel, Switch, Tabs, TitleBar,
    Tone,
};
use crate::ui::workshop::{Workshop, card_view, workshop_view};

// The three round marks of the older look, for the Bench and On call tabs.
pub(super) const WARN_ICON: &str = r#"<path d="M12 3.8 21.2 19.5H2.8z"/><path d="M12 9.5v4.8"/><circle cx="12" cy="16.9" r=".9" fill="currentColor" stroke="none"/>"#;
pub(super) const PASSED_ICON: &str =
    r#"<circle cx="12" cy="12" r="8.5"/><path d="M8 12.3l2.7 2.7L16.2 9.5"/>"#;
pub(super) const FAILED_ICON: &str =
    r#"<circle cx="12" cy="12" r="8.5"/><path d="M9 9l6 6M15 9l-6 6"/>"#;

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

/// Where the "Check my tests" request is.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum CheckPhase {
    #[default]
    Idle,
    Checking,
    Refused(CheckRefused),
    Failed(ApiError),
}

/// Where the Unlink request of one track is.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
enum UnlinkPhase {
    #[default]
    Idle,
    Unlinking,
    Failed(ApiError),
}

/// Where the unlink of `track` is, in the list of the ones asked for.
fn phase_of(unlinks: &[(Track, UnlinkPhase)], track: Track) -> UnlinkPhase {
    // Book ch. 13 (iterators): there are only a few tracks, so a search in a
    // list does. A track that is not in it is idle, the default.
    unlinks
        .iter()
        .find(|(of, _)| *of == track)
        .map(|(_, phase)| phase.clone())
        .unwrap_or_default()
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
    /// The track whose question before an unlink is open.
    question: RwSignal<Option<Track>>,
    /// Where each track's unlink is: the player may close the question of
    /// one while it runs, and open another's.
    unlinks: RwSignal<Vec<(Track, UnlinkPhase)>>,
    /// The name of an island, once the lessons' list is here.
    island_name: Callback<IslandRef, Option<String>>,
    /// The browser's clock, in minutes ahead of UTC.
    offset: i32,
    login: StoredValue<String>,
    /// The tracks with workshop exercises.
    workshop: Memo<Vec<Track>>,
    /// The Bench tab's own state.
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
fn link_out(l: Lang, text: String, href: String) -> AnyView {
    let label = t_args(l, "build-external", &[("label", Arg::Text(&text))]);
    view! {
        <a class="bm-link" href=href target="_blank" rel="noopener noreferrer" aria-label=label>
            <span>{text}</span>
            <Glyph icon=Icon::External />
        </a>
    }
    .into_any()
}

/// Build mode's panel, over the game: the veil, the window with its tabs,
/// and the question before an unlink.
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
    /// The name of an island, `None` until the lessons' list is here.
    island_name: Callback<IslandRef, Option<String>>,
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
        question: RwSignal::new(first.filter(|_| start.confirm)),
        unlinks: RwSignal::default(),
        island_name,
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
    // The tracks the chips offer, in the catalog's order.
    let all = Memo::new(move |_| {
        screen.with(|s| {
            s.as_ref()
                .map(|s| workshop.with(|w| tracks(s, w, mine)))
                .unwrap_or_default()
        })
    });
    // An open exercise takes the panel's place.
    move || match ws.opened.get() {
        Some(opened) => exercise_view(ws, lang, opened),
        None => window_view(ctx, shown, all, on_close),
    }
}

/// The veil and the window over it. The keyboard stays in what is on top:
/// the window, or the download card.
fn window_view(
    ctx: Ctx,
    shown: Memo<Option<(Track, BuildScreen)>>,
    all: Memo<Vec<Track>>,
    on_close: Callback<()>,
) -> AnyView {
    let l = ctx.lang;
    let root = NodeRef::<Div>::new();
    let window = NodeRef::<Div>::new();
    // The window takes the focus as it opens, so the keyboard and the screen
    // reader start inside it. An open question takes it by itself.
    window.on_load(move |window| {
        if ctx.question.get_untracked().is_none() {
            let _ = window.focus();
        }
    });
    hold_focus(root);
    // Another tab, or another track, starts at its top.
    Effect::new(move |_| {
        ctx.tab.track();
        ctx.track.track();
        if let Some(panel) = find(r#".bm-win [role="tabpanel"]"#) {
            panel.set_scroll_top(0);
        }
    });
    let on_key = move |e: KeyboardEvent| {
        // The page passes Esc on (`project.rs`); the game gets no other key.
        if e.key() == "Escape" {
            return;
        }
        e.stop_propagation();
        // What is on top: the Bench's download card, or a question.
        let top = [".bm-dl .cfm", ".bm-ask", ".bm-win"]
            .into_iter()
            .find_map(find);
        let top = top.and_then(|top| top.dyn_into::<HtmlElement>().ok());
        if e.key() == "Tab" && top.is_some_and(|top| wrap_focus(&top, e.shift_key())) {
            e.prevent_default();
        }
    };
    let tabs = [
        (BuildTab::Project, "build-tab-project"),
        (BuildTab::Workshop, "build-tab-workshop"),
        (BuildTab::OnCall, "build-tab-oncall"),
    ];
    let tabs = tabs
        .into_iter()
        .map(|(tab, key)| (tab, Signal::from(t(l, key))))
        .collect();
    // The tab the body last drew.
    let drawn = StoredValue::new(ctx.tab.get_untracked());
    let ws = ctx.ws;
    view! {
        <div class="bm" tabindex="-1" node_ref=root on:keydown=on_key>
            <div class="bm-veil" on:click=move |_| on_close.run(())></div>
            <div class="bm-win" role="dialog" aria-modal="true" aria-labelledby="bm-t"
                tabindex="-1" node_ref=window>
                <Panel>
                    <TitleBar title=t(l, "build-title") icon=Icon::Hammer id="bm-t"
                        close_label=t(l, "dialog-close") on_close=on_close />
                    <Tabs label=t(l, "build-title") tabs=tabs open=ctx.tab
                        on_open=Callback::new(move |tab| ctx.tab.set(tab))>
                        {move || track_picker(ctx, all.get())}
                        {move || body(ctx, shown, drawn)}
                    </Tabs>
                </Panel>
            </div>
            {move || ctx.question.get().map(|track| confirm_view(ctx, track))}
            <div class="cat bm-old bm-dl">
                {move || ws.card.get().map(|card| card_view(ws, l, card))}
            </div>
        </div>
    }
    .into_any()
}

/// The first element of the page that fits `selector`.
fn find(selector: &str) -> Option<Element> {
    document().query_selector(selector).ok().flatten()
}

/// The track on screen: its name, or a button for each when the player has
/// several to pick from.
fn track_picker(ctx: Ctx, all: Vec<Track>) -> AnyView {
    let l = ctx.lang;
    if all.is_empty() {
        return ().into_any();
    }
    // Book ch. 19 (slice patterns): a list of exactly one track.
    if let [track] = all.as_slice() {
        let (_, _, label) = chip_parts(l, *track);
        return view! { <div class="bm-pick"><Chip>{label}</Chip></div> }.into_any();
    }
    let buttons: Vec<_> = all
        .into_iter()
        .map(|track| {
            let (_, name, _) = chip_parts(l, track);
            view! {
                <Button label=name
                    pressed=Signal::derive(move || ctx.track.get() == Some(track))
                    on_press=Callback::new(move |()| show_track(ctx, track)) />
            }
        })
        .collect();
    view! {
        <div class="bm-pick" role="group" aria-label=t(l, "catalog-tracks")>{buttons}</div>
    }
    .into_any()
}

/// Shows another track. The one already open keeps what it says.
fn show_track(ctx: Ctx, track: Track) {
    if ctx.track.get_untracked() == Some(track) {
        return;
    }
    ctx.track.set(Some(track));
    ctx.link.set(LinkPhase::Idle);
    ctx.check.set(CheckPhase::Idle);
    settle_offer(ctx);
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
    // `try_`: the answer to "Check my tests" may come after the player
    // closed the panel, and these signals went with it.
    let phase = ctx.offer.try_get_untracked();
    if phase.is_some_and(|phase| phase != OfferPhase::Offering) {
        ctx.offer.set(OfferPhase::Idle);
    }
}

/// The open tab's body, rebuilt when the screen, the track or the tab
/// changes. A request's phase and the typed address change only their own
/// pieces, so the field and the buttons keep their focus.
fn body(
    ctx: Ctx,
    shown: Memo<Option<(Track, BuildScreen)>>,
    drawn: StoredValue<BuildTab>,
) -> AnyView {
    // A copy of the screen, so the pieces below may read the signal again.
    let Some((track, screen)) = shown.get() else {
        return ().into_any();
    };
    let l = ctx.lang;
    let tab = ctx.tab.get();
    // The On call tab looks after the focus by itself while it is open.
    if tab == BuildTab::Project || tab != drawn.get_value() {
        keep_focus();
    }
    drawn.set_value(tab);
    let project = tab_of(ctx, &screen, track);
    match (tab, project) {
        (BuildTab::Project, ProjectTab::Linked(project)) => linked_view(ctx, project),
        (BuildTab::Project, ProjectTab::NotLinked) => {
            not_linked_view(ctx, track, screen.retry_at.clone())
        }
        (BuildTab::Project, ProjectTab::NoProject) => view! {
            <EmptyState mark=BigMark::Icon(Icon::Hammer)>
                <p class="bm-text">{t(l, "build-dormant-only")}</p>
            </EmptyState>
        }
        .into_any(),
        (BuildTab::Project, ProjectTab::Dormant) => view! {
            <EmptyState mark=BigMark::Icon(Icon::Hammer)>
                <p class="bm-text">{t(l, "build-dormant")}</p>
                <Button label=t(l, "build-open-workshop") kind=ButtonKind::Main
                    on_press=Callback::new(move |()| ctx.tab.set(BuildTab::Workshop)) />
            </EmptyState>
        }
        .into_any(),
        (BuildTab::Workshop, _) => old_plate(workshop_view(ctx.ws, l, track)),
        (BuildTab::OnCall, ProjectTab::Linked(project)) => old_plate(incidents_view(ctx, project)),
        (BuildTab::OnCall, _) => old_plate(oncall_no_project(ctx)),
    }
}

/// The dark plate under the tabs that still have the older look, whose
/// colours are readable only on it.
fn old_plate(inside: AnyView) -> AnyView {
    view! { <div class="cat bm-old"><div class="cat-b">{inside}</div></div> }.into_any()
}

/// The controls that are still there after the Project tab is redrawn.
const KEPT: [&str; 3] = [".bm-check button", ".bm-unlink button", ".bm-show input"];

/// Before the open tab is redrawn: if the focus is on something of it, that
/// leaves with the old content. The same control of the new content gets it
/// back, or else the open tab, which names what the player sees now.
fn keep_focus() {
    // The page still shows the old content here.
    if find(r#".bm-win [role="tabpanel"] :focus"#).is_none() {
        return;
    }
    let held = KEPT
        .into_iter()
        .find(|control| find(&format!("{control}:focus")).is_some());
    request_animation_frame(move || return_focus(held));
}

/// Gives the focus to `control`, if it is there, or to the open tab; only
/// when nothing else has it.
fn return_focus(control: Option<&str>) {
    let open_tab = || find(r#".bm-win [role="tab"][aria-selected="true"]"#);
    give_focus(control.and_then(find).or_else(open_tab));
}

/// The Project tab of `track` for this panel's account.
fn tab_of(ctx: Ctx, screen: &BuildScreen, track: Track) -> ProjectTab<'_> {
    ctx.workshop.with(|w| project_tab(screen, track, w))
}

/// A message in a box of its own: an icon and the text, which says the same
/// as the colour.
fn note(class: &'static str, icon: Icon, text: String) -> AnyView {
    view! { <p class=class><Glyph icon=icon /><span>{text}</span></p> }.into_any()
}

/// Why a request has to wait: its own refusal, or else GitHub busy for the
/// whole screen until `busy_until`.
fn wait_for(refused: Option<CheckRefused>, busy_until: Option<String>) -> Option<CheckRefused> {
    refused.or_else(|| busy_until.map(|retry_at| CheckRefused::GitHubBusy { retry_at }))
}

/// Whether the Link button is off: there is something to wait for, or no
/// address yet.
fn link_is_off(later: Option<&CheckRefused>, url: &str) -> bool {
    later.is_some() || url.trim().is_empty()
}

/// The "try again at" message: too soon, or GitHub is busy.
fn later_note(ctx: Ctx, refused: &CheckRefused) -> AnyView {
    let text = retry_text(ctx.lang, refused, ctx.offset);
    match refused {
        CheckRefused::TooSoon { .. } => note("bm-note", Icon::Clock, text),
        _ => note("bm-note bm-warn", Icon::Warn, text),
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
/// address. `busy_until`: GitHub is busy for the whole screen.
fn not_linked_view(ctx: Ctx, track: Track, busy_until: Option<String>) -> AnyView {
    let l = ctx.lang;
    let linking = Signal::derive(move || ctx.link.get() == LinkPhase::Linking);
    // Book ch. 13 (closures): each piece below reads the phase by itself, so
    // a refusal redraws its own line and the field keeps its text and focus.
    let later = Memo::new(move |_| {
        let refused = match ctx.link.get() {
            LinkPhase::Later(refused) => Some(refused),
            _ => None,
        };
        wait_for(refused, busy_until.clone())
    });
    let error = Memo::new(move |_| match ctx.link.get() {
        LinkPhase::Refused(refused) => {
            let name = t(l, &format!("track-{}", track.id()));
            Some(refusal_text(ctx, &name, &refused))
        }
        LinkPhase::Failed(error) => Some(t(l, failure_key(&error))),
        _ => None,
    });
    let off = Signal::derive(move || {
        later.with(|later| ctx.url.with(|url| link_is_off(later.as_ref(), url)))
    });
    let create = t(l, "build-create-button");
    let create_label = t_args(l, "build-external", &[("label", Arg::Text(&create))]);
    let template = template(track);
    let hint = t_args(
        l,
        "build-step-create-hint",
        &[("template", Arg::Text(&template))],
    );
    let input = NodeRef::<Input>::new();
    input.on_load(|input| {
        // A web address: the phone's keyboard for one, and no capital letter.
        for (name, value) in [
            ("inputmode", "url"),
            ("autocapitalize", "off"),
            ("autocomplete", "off"),
        ] {
            let _ = input.set_attribute(name, value);
        }
    });
    let on_input = Callback::new(move |url: String| {
        // The address on its way stays as it was sent.
        if !linking.get_untracked() {
            ctx.url.set(url);
        }
    });
    let on_enter = move |e: KeyboardEvent| {
        let typing = e
            .target()
            .is_some_and(|target| target.dyn_ref::<HtmlInputElement>().is_some());
        if e.key() == "Enter" && typing && !off.get_untracked() {
            link(ctx, track);
        }
    };
    view! {
        <p class="bm-text">{t(l, "build-intro")}</p>
        <ol class="bm-steps">
            <li class="bm-box">
                <div class="bm-h"><Chip>"1"</Chip><h3>{t(l, "build-step-create")}</h3></div>
                <p class="bm-small">{hint}</p>
                <a class="ui-btn bm-create" href=generate_url(track) target="_blank"
                    rel="noopener noreferrer" aria-label=create_label>
                    <Glyph icon=Icon::External />
                    <span>{create}</span>
                </a>
            </li>
            <li class="bm-box">
                <div class="bm-h"><Chip>"2"</Chip><h3>{t(l, "build-step-link")}</h3></div>
                <div class="bm-link-row" spellcheck="false" on:keydown=on_enter>
                    <Field label=t(l, "build-link-label") value=ctx.url on_input=on_input
                        placeholder=t(l, "build-link-placeholder") error=error input_ref=input />
                    <Button kind=ButtonKind::Main icon=Icon::Link busy=linking off=off
                        label=Signal::derive(move || {
                            t(l, if linking.get() { "build-linking" } else { "build-link-button" })
                        })
                        on_press=Callback::new(move |()| link(ctx, track)) />
                </div>
                // Always on the page, so a screen reader hears what it says.
                <div role="status">{move || later.get().map(|why| later_note(ctx, &why))}</div>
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
    // shows it is busy meanwhile.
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

/// Says where the unlink of `track` is; the other tracks keep theirs.
fn set_unlink(ctx: Ctx, track: Track, phase: UnlinkPhase) {
    ctx.unlinks.update(|unlinks| {
        unlinks.retain(|(of, _)| *of != track);
        unlinks.push((track, phase));
    });
}

/// Opens the question before the unlink of `track`.
fn ask_unlink(ctx: Ctx, track: Track) {
    let phase = ctx.unlinks.with_untracked(|all| phase_of(all, track));
    if phase != UnlinkPhase::Unlinking {
        set_unlink(ctx, track, UnlinkPhase::Idle);
    }
    ctx.question.set(Some(track));
}

/// Closes the question. The focus goes back to the Unlink button, or to the
/// open tab once nothing is linked.
fn close_question(ctx: Ctx) {
    ctx.question.set(None);
    request_animation_frame(|| return_focus(Some(".bm-unlink button")));
}

/// `POST /me/build/unlink`, once confirmed. If it fails, the question stays
/// open and says so.
fn unlink(ctx: Ctx, track: Track) {
    let phase = ctx.unlinks.with_untracked(|all| phase_of(all, track));
    if phase == UnlinkPhase::Unlinking {
        return;
    }
    set_unlink(ctx, track, UnlinkPhase::Unlinking);
    spawn_local(async move {
        let body = api::track_body(track);
        let answer = api::build_post(&api::api_base(SERVER_URL), "unlink", &body).await;
        if unlink_answered(ctx, track, answer) {
            close_question(ctx);
        }
    });
}

/// Takes in the answer to the unlink of `track`, and says whether the open
/// question has to close: only when it is the one about that track.
fn unlink_answered(ctx: Ctx, track: Track, answer: Result<(), ApiError>) -> bool {
    if let Err(error) = answer {
        set_unlink(ctx, track, UnlinkPhase::Failed(error));
        return false;
    }
    ctx.screen.update(|s| {
        if let Some(s) = s {
            with_unlinked(s, track);
        }
    });
    set_unlink(ctx, track, UnlinkPhase::Idle);
    // `try_`: the player may have closed the panel, and these signals with
    // it. Another track on screen keeps what its own requests say.
    if ctx.track.try_get_untracked().flatten() == Some(track) {
        ctx.link.set(LinkPhase::Idle);
        ctx.check.set(CheckPhase::Idle);
    }
    ctx.question.try_get_untracked().flatten() == Some(track)
}

/// The Project tab of a linked project, from top to bottom: the repository,
/// what comes next, the stages, "Check my tests" and the options.
fn linked_view(ctx: Ctx, project: &ProjectView) -> AnyView {
    let l = ctx.lang;
    let track = project.track;
    let repo = format!("{}/{}", project.repo.owner, project.repo.name);
    let mut about = t_args(
        l,
        "build-branch",
        &[("branch", Arg::Text(&project.default_branch))],
    );
    if let Some(at) = local_time(&project.linked_at, ctx.offset) {
        let date = date_text(l, (at.year, at.month, at.day));
        about.push_str(" · ");
        about.push_str(&t_args(l, "build-linked-on", &[("date", Arg::Text(&date))]));
    }
    let n = project.stages.len() as i64;
    let done = stages_done(&project.stages) as i64;
    let count = t_args(
        l,
        "build-stages-count",
        &[("done", Arg::Num(done)), ("n", Arg::Num(n))],
    );
    let next = if is_complete(&project.stages) {
        Some(complete_view(l, n))
    } else {
        next_stage(&project.stages).map(|stage| next_view(l, project, stage))
    };
    let rows: Vec<_> = project
        .stages
        .iter()
        .map(|stage| stage_row(l, ctx.island_name, stage))
        .collect();
    let shown = project.show_on_profile;
    let hint = if shown {
        "build-show-repo-on"
    } else {
        "build-show-repo-off"
    };
    view! {
        <div class="bm-row">
            <div class="bm-repo">
                {link_out(l, repo, repo_url(&project.repo))}
                <p class="bm-small">{about}</p>
            </div>
            <div class="bm-unlink">
                <Button label=t(l, "build-unlink") kind=ButtonKind::Danger icon=Icon::Unlink
                    on_press=Callback::new(move |()| ask_unlink(ctx, track)) />
            </div>
        </div>
        {next}
        <div class="bm-row bm-stages-h">
            <h3>{t(l, "build-stages-title")}</h3>
            <Chip>{count}</Chip>
        </div>
        <ol class="bm-stages">{rows}</ol>
        {check_view(ctx, project)}
        <div class="bm-show">
            <Switch on=shown on_change=Callback::new(move |show| set_shown(ctx, track, show))>
                <span class="bm-switch">
                    {t(l, "build-show-repo")}
                    <small>{t(l, hint)}</small>
                </span>
            </Switch>
        </div>
    }
    .into_any()
}

/// "Check my tests", the last check, what came of this one and the project
/// XP.
fn check_view(ctx: Ctx, project: &ProjectView) -> AnyView {
    let l = ctx.lang;
    let track = project.track;
    let checking = Signal::derive(move || ctx.check.get() == CheckPhase::Checking);
    // GitHub busy for the whole screen counts as a busy refusal.
    let busy_until = ctx
        .screen
        .with_untracked(|s| s.as_ref().and_then(|s| s.retry_at.clone()));
    let refused = Memo::new(move |_| {
        let refused = match ctx.check.get() {
            CheckPhase::Refused(refused) => Some(refused),
            _ => None,
        };
        wait_for(refused, busy_until.clone())
    });
    let later = move || match refused.get()? {
        CheckRefused::Relink => None,
        until => Some(later_note(ctx, &until)),
    };
    let branch = project.default_branch.clone();
    let trouble = move || {
        if let CheckPhase::Failed(error) = ctx.check.get() {
            return Some(note(
                "bm-note bm-bad",
                Icon::Warn,
                t(l, failure_key(&error)),
            ));
        }
        (refused.get() == Some(CheckRefused::Relink)).then(|| {
            let text = t_args(l, "build-relink", &[("branch", Arg::Text(&branch))]);
            view! {
                <div class="bm-note bm-bad">
                    <Glyph icon=Icon::Warn />
                    <span>{text}</span>
                    <Button label=t(l, "build-relink-button")
                        on_press=Callback::new(move |()| ask_unlink(ctx, track)) />
                </div>
            }
            .into_any()
        })
    };
    let last = project
        .last_check
        .as_deref()
        .and_then(|at| last_check_text(l, at, ctx.offset))
        .map(|text| view! { <p class="bm-small">{text}</p> });
    let xp = i64::from(project_xp(project));
    view! {
        <div class="bm-row bm-check">
            <Button kind=ButtonKind::Main icon=Icon::Again busy=checking
                off=Signal::derive(move || refused.with(Option::is_some))
                label=Signal::derive(move || {
                    t(l, if checking.get() { "build-checking" } else { "build-check-button" })
                })
                on_press=Callback::new(move |()| check(ctx, track)) />
            {last}
        </div>
        // Always on the page, so a screen reader hears what they say.
        <div role="status">{later}</div>
        <div role="alert">{trouble}</div>
        <p class="bm-small bm-xp">{t_args(l, "build-xp", &[("xp", Arg::Num(xp))])}</p>
    }
    .into_any()
}

/// What stands in place of the next stage once all `n` have passed.
fn complete_view(l: Lang, n: i64) -> AnyView {
    view! {
        <section class="bm-box bm-done">
            <div class="bm-h"><Glyph icon=Icon::Trophy /><h3>{t(l, "build-complete-title")}</h3></div>
            <p class="bm-small">{t_args(l, "build-complete-body", &[("n", Arg::Num(n))])}</p>
        </section>
    }
    .into_any()
}

/// The next stage to pass: what it asks for and, once the island that
/// teaches it is won, its guide in the repository.
fn next_view(l: Lang, project: &ProjectView, stage: &StageView) -> AnyView {
    let title = format!(
        "{} · {}",
        t(l, "build-next-title"),
        t_args(l, "build-stage-n", &[("n", Arg::Num(i64::from(stage.n)))])
    );
    let guide = stage.guide.as_deref().map(|path| {
        // The label names the same file the link opens.
        let path = guide_file(path, l);
        let text = t_args(l, "build-open-guide", &[("path", Arg::Text(&path))]);
        link_out(l, text, guide_url(project, &path))
    });
    let summary = stage.summary.clone();
    view! {
        <section class="bm-box">
            <h3>{title}</h3>
            {summary.map(|text| view! { <p class="bm-text">{text}</p> })}
            {guide}
        </section>
    }
    .into_any()
}

/// One stage: its number, its name, the island it goes with and its state.
/// An older server sends neither name nor island: the number stands alone.
fn stage_row(
    l: Lang,
    island_name: Callback<IslandRef, Option<String>>,
    stage: &StageView,
) -> AnyView {
    let mark = Mark::of(&stage.state);
    let (tone, icon) = match mark {
        Mark::Passed => (Tone::Good, Icon::Check),
        Mark::Failed => (Tone::Bad, Icon::X),
        Mark::NotChecked => (Tone::Off, Icon::Clock),
        Mark::Waiting => (Tone::Off, Icon::Lock),
    };
    let number = t_args(l, "build-stage-n", &[("n", Arg::Num(i64::from(stage.n)))]);
    let name = match stage.title.clone() {
        Some(title) => view! {
            <span class="bm-small">{number}</span>
            <b>{title}</b>
        }
        .into_any(),
        None => view! { <b>{number}</b> }.into_any(),
    };
    // The names of the islands come with the lessons' list, maybe after the
    // panel opened: this line follows by itself.
    let (state, island) = (stage.state.clone(), stage.island.clone());
    let line = move || {
        let island = island_name.run(island.clone()?);
        let text = stage_line(l, &state, island.as_deref())?;
        Some(view! { <span class="bm-small">{text}</span> })
    };
    view! {
        <li>
            <Glyph icon=Icon::Flag />
            <div class="bm-stage">{name}{line}</div>
            <Chip tone=tone><Glyph icon=icon />{t(l, mark.key())}</Chip>
        </li>
    }
    .into_any()
}

/// The question before the unlink of `track`, over the window.
fn confirm_view(ctx: Ctx, track: Track) -> AnyView {
    let ask = NodeRef::<Div>::new();
    ask.on_load(|ask| {
        let _ = ask.focus();
    });
    hold_focus(ask);
    let on_key = move |e: KeyboardEvent| {
        // Esc closes the question only, not the window under it.
        e.stop_propagation();
        match e.key().as_str() {
            "Escape" => close_question(ctx),
            "Tab" => {
                let ask = ask.get_untracked();
                if ask.is_some_and(|ask| wrap_focus(&ask, e.shift_key())) {
                    e.prevent_default();
                }
            }
            _ => {}
        }
    };
    view! {
        <div class="bm-veil" on:click=move |_| close_question(ctx)></div>
        <div class="bm-ask" role="alertdialog" aria-modal="true" aria-labelledby="bm-ask-t"
            aria-describedby="bm-ask-b bm-ask-w" tabindex="-1" node_ref=ask on:keydown=on_key>
            {question_view(ctx, track)}
        </div>
    }
    .into_any()
}

/// "Unlink owner/name?": what goes, what stays on GitHub, and how the unlink
/// of this track is going.
fn question_view(ctx: Ctx, track: Track) -> AnyView {
    let l = ctx.lang;
    let repo = ctx.screen.with_untracked(|s| {
        s.as_ref()
            .and_then(|s| s.projects.iter().find(|p| p.track == track))
            .map(|p| format!("{}/{}", p.repo.owner, p.repo.name))
            .unwrap_or_default()
    });
    let close = Callback::new(move |()| close_question(ctx));
    let phase = move || ctx.unlinks.with(|all| phase_of(all, track));
    let failed = move || match phase() {
        UnlinkPhase::Failed(error) => Some(note(
            "bm-note bm-bad",
            Icon::Warn,
            t(l, failure_key(&error)),
        )),
        _ => None,
    };
    view! {
        <Panel>
            <TitleBar title=t_args(l, "build-unlink-title", &[("repo", Arg::Text(&repo))])
                icon=Icon::Unlink id="bm-ask-t" close_label=t(l, "dialog-close")
                on_close=close />
            <div class="bm-ask-b">
                <p class="bm-text" id="bm-ask-b">{t(l, "build-unlink-body")}</p>
                <p class="bm-loss" id="bm-ask-w">{t(l, "build-unlink-loss")}</p>
                <div role="alert">{failed}</div>
            </div>
            <div class="bm-acts">
                <Button label=t(l, "build-cancel") on_press=close />
                <Button label=t(l, "build-unlink") kind=ButtonKind::Danger icon=Icon::Unlink
                    busy=Signal::derive(move || phase() == UnlinkPhase::Unlinking)
                    on_press=Callback::new(move |()| unlink(ctx, track)) />
            </div>
        </Panel>
    }
    .into_any()
}

#[cfg(test)]
mod tests {
    use lambdaria_shared::build::{RepoRef, StageState};

    use super::*;
    use crate::css;
    use crate::workshop::panel::Kept;

    /// Stage 2 as today's server sends it, or as one without the names.
    fn stage(named: bool) -> StageView {
        let text = |text: &str| named.then(|| text.to_string());
        StageView {
            n: 2,
            state: StageState::NotChecked,
            guide: Some("stages/2/README.md".into()),
            title: text("Safe retries"),
            summary: text("Let a client repeat a request."),
            island: named.then(|| IslandRef::try_from("core/data".to_string()).unwrap()),
        }
    }

    fn project(track: Track, stages: Vec<StageView>) -> ProjectView {
        ProjectView {
            track,
            repo: RepoRef {
                owner: "ana".into(),
                name: format!("helpdesk-{}", track.id()),
            },
            default_branch: "main".into(),
            linked_at: "2026-12-12T10:00:00Z".into(),
            show_on_profile: false,
            stages,
            incidents: Vec::new(),
            not_offered: Vec::new(),
            last_check: None,
        }
    }

    /// A panel with a Rust and a Java project linked, and Rust's on screen.
    fn two_projects() -> Ctx {
        let screen = BuildScreen {
            projects: vec![
                project(Track::Rust, vec![stage(true)]),
                project(Track::Java, vec![stage(true)]),
            ],
            ..BuildScreen::default()
        };
        Ctx {
            lang: Lang::En,
            screen: RwSignal::new(Some(screen)),
            track: RwSignal::new(Some(Track::Rust)),
            tab: RwSignal::default(),
            url: RwSignal::default(),
            link: RwSignal::default(),
            check: RwSignal::default(),
            offer: RwSignal::default(),
            question: RwSignal::default(),
            unlinks: RwSignal::default(),
            island_name: Callback::new(|_| None),
            offset: 0,
            login: StoredValue::new("ana".to_string()),
            workshop: Memo::new(|_| Vec::new()),
            ws: Workshop::with(Kept::default()),
        }
    }

    /// The tracks still linked.
    fn linked(ctx: Ctx) -> Vec<Track> {
        ctx.screen.with_untracked(|s| {
            s.iter()
                .flat_map(|s| &s.projects)
                .map(|p| p.track)
                .collect()
        })
    }

    const RETRY_AT: &str = "2026-12-21T17:34:00Z";

    fn too_soon() -> CheckRefused {
        CheckRefused::TooSoon {
            retry_at: RETRY_AT.into(),
        }
    }

    fn github_busy() -> CheckRefused {
        CheckRefused::GitHubBusy {
            retry_at: RETRY_AT.into(),
        }
    }

    fn row(named: bool, island: Option<&'static str>) -> String {
        let island_name = Callback::new(move |_: IslandRef| island.map(str::to_string));
        stage_row(Lang::En, island_name, &stage(named)).to_html()
    }

    #[test]
    fn a_stage_says_its_name_and_its_island() {
        Owner::new().with(|| {
            let html = row(true, Some("Data"));
            for text in [
                "Stage 2",
                "<b>Safe retries</b>",
                "Follows the Data island",
                "Not checked",
            ] {
                assert!(html.contains(text), "{text}: {html}");
            }
            // The lessons' list is not here yet: no half of a sentence.
            let html = row(true, None);
            assert!(html.contains("<b>Safe retries</b>"), "{html}");
            assert!(!html.contains("Follows"), "{html}");
            // An older server: the number is the name.
            let html = row(false, Some("Data"));
            assert!(html.contains("<b>Stage 2</b>"), "{html}");
            assert!(!html.contains("Follows"), "{html}");
        });
    }

    #[test]
    fn the_next_stage_says_what_it_asks_for() {
        Owner::new().with(|| {
            for named in [true, false] {
                let stage = stage(named);
                let project = project(Track::Rust, vec![stage.clone()]);
                let html = next_view(Lang::En, &project, &stage).to_html();
                let said = html.contains("Let a client repeat a request.");
                assert_eq!(said, named, "{html}");
                // An older server still gives the title and the guide.
                for text in ["Next stage · Stage 2", "stages/2/README.md"] {
                    assert!(html.contains(text), "{text}: {html}");
                }
            }
        });
    }

    /// What a button that drops the presses has (`ui/parts.rs`).
    const OFF: &str = r#"aria-disabled="true""#;
    const BUSY: &str = r#"aria-busy="true""#;

    #[test]
    fn a_check_waits_when_it_is_too_soon_or_github_is_busy() {
        Owner::new().with(|| {
            let html = |ctx| check_view(ctx, &project(Track::Rust, Vec::new())).to_html();
            let ctx = two_projects();
            assert!(!html(ctx).contains(OFF), "{}", html(ctx));
            for (refused, text) in [
                (too_soon(), "You checked a moment ago."),
                (github_busy(), "GitHub is busy right now."),
            ] {
                ctx.check.set(CheckPhase::Refused(refused));
                let html = html(ctx);
                assert!(html.contains(OFF) && html.contains(text), "{html}");
            }
            // Busy for the whole screen, before any press.
            let ctx = two_projects();
            ctx.screen.update(|s| {
                if let Some(s) = s {
                    s.retry_at = Some(RETRY_AT.into());
                }
            });
            let html = html(ctx);
            assert!(html.contains(OFF), "{html}");
            assert!(html.contains("GitHub is busy right now."), "{html}");
        });
    }

    #[test]
    fn a_link_waits_for_the_time_and_for_an_address() {
        let url = "https://github.com/ana/helpdesk";
        assert!(!link_is_off(None, url));
        assert!(link_is_off(None, "  "));
        assert!(link_is_off(Some(&too_soon()), url));
        assert!(link_is_off(Some(&github_busy()), url));
    }

    #[test]
    fn a_refusal_comes_before_the_busy_screen() {
        let busy_until = || Some(RETRY_AT.to_string());
        assert_eq!(wait_for(None, None), None);
        assert_eq!(wait_for(None, busy_until()), Some(github_busy()));
        assert_eq!(wait_for(Some(too_soon()), None), Some(too_soon()));
        assert_eq!(wait_for(Some(too_soon()), busy_until()), Some(too_soon()));
    }

    #[test]
    fn a_failed_unlink_says_so_in_its_own_question() {
        Owner::new().with(|| {
            let ctx = two_projects();
            let html = |track| question_view(ctx, track).to_html();
            let text = "Could not reach the server.";
            assert!(!html(Track::Rust).contains(text));
            ask_unlink(ctx, Track::Rust);
            assert!(!unlink_answered(ctx, Track::Rust, Err(ApiError::Network)));
            assert_eq!(ctx.question.get_untracked(), Some(Track::Rust));
            assert!(html(Track::Rust).contains(text), "{}", html(Track::Rust));
            assert!(!html(Track::Java).contains(text), "{}", html(Track::Java));
            assert_eq!(linked(ctx), [Track::Rust, Track::Java]);
            // Asked again, the question starts clean.
            ask_unlink(ctx, Track::Rust);
            assert!(!html(Track::Rust).contains(text), "{}", html(Track::Rust));
        });
    }

    #[test]
    fn settling_an_offer_after_the_panel_closed_does_nothing() {
        let panel = Owner::new();
        let ctx = panel.with(two_projects);
        ctx.offer.set(OfferPhase::NoneLeft);
        settle_offer(ctx);
        assert_eq!(ctx.offer.get_untracked(), OfferPhase::Idle);
        ctx.offer.set(OfferPhase::Offering);
        settle_offer(ctx);
        assert_eq!(ctx.offer.get_untracked(), OfferPhase::Offering);
        // The panel closes, and its signals go with it.
        panel.cleanup();
        assert_eq!(ctx.offer.try_get_untracked(), None);
        settle_offer(ctx);
    }

    /// The player closes Rust's question while it unlinks, and opens Java's.
    #[test]
    fn an_unlink_leaves_the_question_of_another_track_alone() {
        Owner::new().with(|| {
            let ctx = two_projects();
            let html = |track| question_view(ctx, track).to_html();
            set_unlink(ctx, Track::Rust, UnlinkPhase::Unlinking);
            ctx.track.set(Some(Track::Java));
            ask_unlink(ctx, Track::Java);
            assert!(html(Track::Rust).contains(BUSY), "{}", html(Track::Rust));
            assert!(!html(Track::Java).contains(BUSY), "{}", html(Track::Java));
            ctx.check.set(CheckPhase::Refused(too_soon()));

            // Rust's answer: Java's question stays, and what its tab says.
            assert!(!unlink_answered(ctx, Track::Rust, Ok(())));
            assert_eq!(linked(ctx), [Track::Java]);
            assert_eq!(ctx.question.get_untracked(), Some(Track::Java));
            assert_eq!(ctx.check.get_untracked(), CheckPhase::Refused(too_soon()));

            // Java's own answer closes it.
            assert!(unlink_answered(ctx, Track::Java, Ok(())));
            assert_eq!(ctx.check.get_untracked(), CheckPhase::Idle);
        });
    }

    /// Opening a question again while its unlink runs does not start it over.
    #[test]
    fn a_running_unlink_is_still_busy_when_asked_again() {
        Owner::new().with(|| {
            let ctx = two_projects();
            set_unlink(ctx, Track::Rust, UnlinkPhase::Unlinking);
            ask_unlink(ctx, Track::Rust);
            let html = question_view(ctx, Track::Rust).to_html();
            assert!(html.contains(BUSY), "{html}");
        });
    }

    fn sheet() -> String {
        css::read("styles/build.css")
    }

    /// The panel's edge does not scroll, so an inner box does, and only it:
    /// the title and the tabs stay in view on any screen.
    #[test]
    fn only_the_body_scrolls() {
        let rules = css::rules(&sheet());
        let body = r#".bm-win [role="tabpanel"]"#;
        let question = ".bm-ask > div > .bm-ask-b";
        for (selector, property, value) in [
            (".bm-win > div", "display", "flex"),
            (".bm-win > div", "flex-direction", "column"),
            (".bm-win > div > *", "flex", "none"),
            (".bm-ask > div > *", "flex", "none"),
            (body, "flex", "0 1 auto"),
            (body, "min-height", "0"),
            (body, "overflow", "auto"),
            (question, "min-height", "0"),
            (question, "overflow", "auto"),
            // The browser draws the scrollbar in the colours of the theme.
            (".bm-win", "color-scheme", "var(--scheme)"),
            (".bm-ask", "color-scheme", "var(--scheme)"),
        ] {
            let found = css::value(&rules, "", selector, property);
            assert_eq!(found, Some(value), "{selector} {property}");
        }
    }

    #[test]
    fn a_link_is_tall_enough_for_a_finger() {
        let rules = css::rules(&sheet());
        // Also a phone on its side, which is wider than 699 px.
        let touch = "@media (max-width:699px),(pointer:coarse)";
        for selector in [".bm-link", ".bm-create"] {
            let found = css::value(&rules, touch, selector, "min-height");
            assert_eq!(found, Some("var(--touch)"), "{selector}");
        }
    }

    /// Light and Night change the tokens, so a colour written by hand would
    /// be wrong in one of them. The older look below still has its own.
    #[test]
    fn the_new_look_has_only_the_colours_of_the_tokens() {
        let sheet = sheet();
        let (new, _) = sheet
            .split_once("/* ===== The older look")
            .expect("the older look, until Task 19");
        let new = css::without_comments(new);
        for colour in ["#", "rgb", "hsl"] {
            assert!(!new.contains(colour), "{colour}");
        }
    }
}
