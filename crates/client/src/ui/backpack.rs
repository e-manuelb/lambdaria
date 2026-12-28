//! The backpack (M3 Task 18), in the look of the approved interface (M4.6
//! Task 15): the techniques of every master the player finished, grouped by
//! island in the content's order, and the "Reviews" tab with the masters
//! whose spaced review is due. The window is the catalog's (`.les` in
//! styles/lessons.css), built from the parts of `ui/parts.rs`.
//!
//! Which masters are done and which reviews are due come from the server's
//! `Progress` frame (the server is the judge); technique names and
//! descriptions come from `GET /content/techniques`, in the player's
//! language. The grouping is plain Rust, tested on the host.

use std::collections::HashMap;
use std::rc::Rc;

use lambdaria_shared::content::{MasterId, TechniqueId, Track};
use lambdaria_shared::lesson::{
    IslandOutline, MasterOutline, Outline, TechniqueView, TrackOutline,
};
use lambdaria_shared::progress::{self, Progress};
use leptos::html::Div;
use leptos::prelude::*;
// `Track` above is a language's track; this is the trait with that name,
// for `.track()` on a signal.
use leptos::prelude::Track as _;

use crate::i18n::{Arg, Lang, t, t_args};
use crate::study::Study;
use crate::ui::catalog::{Load, find_master, tabs};
use crate::ui::focus::{hold_focus, keep_focus, window_keys};
use crate::ui::icon::{Glyph, Icon};
use crate::ui::parts::{Button, ButtonKind, Chip, EmptyState, Mark, Panel, Tabs, TitleBar, Tone};
use crate::ui::pixel;
use crate::ui::sanction::{guest_text, is_banned_guest};

/// A technique in the backpack, with the master who taught it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Owned<'a> {
    pub technique: &'a TechniqueView,
    pub master: &'a MasterOutline,
}

/// One island's techniques: the island, its track, its number in the
/// track (from 1) and what the player has from it.
#[derive(Debug, Clone, PartialEq)]
pub struct Group<'a> {
    pub track: &'a TrackOutline,
    pub island: &'a IslandOutline,
    pub n: usize,
    pub items: Vec<Owned<'a>>,
}

/// The backpack: for every island in the content's order (the core first,
/// then the other tracks as the outline lists them; islands by their
/// order; masters and techniques as the content lists them), the
/// techniques of the masters that are done. Islands with none are left
/// out, and so is a technique the techniques list does not name.
// Book ch. 10 (lifetimes): every `&'a` in the result borrows from the
// outline or the techniques list, so no name or description is copied.
pub fn groups<'a>(
    outline: &'a Outline,
    progress: &Progress,
    techniques: &'a [TechniqueView],
) -> Vec<Group<'a>> {
    // Book ch. 8 (HashMap): the techniques list by id, so each master's
    // techniques are found without searching the list every time.
    let by_id: HashMap<&TechniqueId, &TechniqueView> =
        techniques.iter().map(|t| (&t.id, t)).collect();
    let mut out = Vec::new();
    for track in tabs(outline, None) {
        let mut islands: Vec<&IslandOutline> = track.islands.iter().collect();
        islands.sort_by_key(|island| island.order);
        for (i, island) in islands.into_iter().enumerate() {
            // Book ch. 13 (iterator chains): the done masters, then each
            // of their techniques the list names, with its master.
            let items: Vec<Owned<'a>> = island
                .masters
                .iter()
                .filter(|master| progress::master_done(outline, progress, &master.id))
                .flat_map(|master| {
                    master
                        .techniques
                        .iter()
                        .filter_map(|id| by_id.get(id).copied())
                        .map(move |technique| Owned { technique, master })
                })
                .collect();
            if !items.is_empty() {
                out.push(Group {
                    track,
                    island,
                    n: i + 1,
                    items,
                });
            }
        }
    }
    out
}

/// How many techniques the groups hold.
pub fn count(groups: &[Group<'_>]) -> usize {
    groups.iter().map(|g| g.items.len()).sum()
}

/// Island `island` of the outline and its number in its track.
pub fn island_of<'a>(
    outline: &'a Outline,
    island: &lambdaria_shared::content::IslandRef,
) -> Option<(&'a IslandOutline, usize)> {
    let track = outline.tracks.iter().find(|t| t.track == island.track())?;
    let mut islands: Vec<&IslandOutline> = track.islands.iter().collect();
    islands.sort_by_key(|i| i.order);
    islands
        .into_iter()
        .enumerate()
        .find(|(_, i)| &i.island == island)
        .map(|(n, i)| (i, n + 1))
}

/// The backpack's two tabs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tab {
    Techniques,
    Reviews,
}

/// Everything the backpack asks of the game around it; every field is a
/// `Copy` handle.
#[derive(Clone, Copy)]
pub struct BackpackActions {
    pub close: Callback<()>,
    pub open_lessons: Callback<()>,
    pub sign_in: Callback<()>,
    /// Starts the spaced review of a master (accounts only).
    pub review: Callback<MasterId>,
    pub retry: Callback<()>,
}

/// The backpack panel, on `tab`.
// The texts are written once in the language of the moment it opens, as
// in the catalog: the language does not change while playing.
#[allow(clippy::too_many_arguments)]
#[component]
pub fn Backpack(
    lang: RwSignal<Lang>,
    outline: RwSignal<Load<Rc<Outline>>, LocalStorage>,
    techniques: RwSignal<Load<Rc<Vec<TechniqueView>>>, LocalStorage>,
    study: RwSignal<Study>,
    /// A guest: the note, and the reviews tab locked.
    guest: bool,
    /// The player's track (`None` for a guest): picks the masters' titles.
    mine: Option<Track>,
    tab: Tab,
    actions: BackpackActions,
) -> impl IntoView {
    let l = lang.get_untracked();
    let tab = RwSignal::new(tab);
    let close = actions.close;
    let window = NodeRef::<Div>::new();
    hold_focus(window);
    // "Try again" goes away with the error, a "Review" with new progress.
    keep_focus(window, move || {
        outline.track();
        techniques.track();
        study.track();
    });
    let due = move || {
        if guest {
            0
        } else {
            study.with(|s| s.reviews_due().len())
        }
    };
    let names: Vec<(Tab, Signal<String>)> = vec![
        (Tab::Techniques, t(l, "backpack-tab-techniques").into()),
        (
            Tab::Reviews,
            Signal::derive(move || {
                let due = Arg::Num(due() as i64);
                t_args(l, "backpack-tab-reviews", &[("count", due)])
            }),
        ),
    ];
    let body = move || match tab.get() {
        Tab::Techniques => techniques_view(l, outline, techniques, study, guest, mine, actions),
        Tab::Reviews => reviews_view(l, outline, study, guest, mine, actions),
    };
    view! {
        <div class="les-veil" on:click=move |_| close.run(())></div>
        <div class="les bp" role="dialog" aria-modal="true" aria-labelledby="bp-t"
            tabindex="-1" node_ref=window
            on:keydown=move |e| window_keys(window, &e)>
            <Panel>
                <TitleBar title=t(l, "backpack-title") icon=Icon::Pack id="bp-t"
                    close_label=t(l, "dialog-close") on_close=close />
                <Tabs label=t(l, "backpack-title") tabs=names open=tab
                    on_open=Callback::new(move |to| tab.set(to))>
                    {body}
                </Tabs>
            </Panel>
        </div>
    }
}

/// A tab with only a message in the middle: loading, an error, or nothing to
/// show, with the way out when there is one.
fn message(mark: Mark, role: &'static str, text: String, way_out: Option<AnyView>) -> AnyView {
    view! {
        <div class="les-msg">
            <EmptyState mark=mark><div role=role>{text}</div>{way_out}</EmptyState>
        </div>
    }
    .into_any()
}

/// What the tab says while the content is on its way (`failed` is false), or
/// when it did not come.
fn not_here(l: Lang, failed: bool, retry: Callback<()>) -> AnyView {
    if !failed {
        return message(Mark::Loading, "status", t(l, "lessons-loading"), None);
    }
    let again = view! {
        <Button label=t(l, "lessons-retry") icon=Icon::Again kind=ButtonKind::Main
            on_press=retry />
    };
    message(
        Mark::Icon(Icon::Warn),
        "alert",
        t(l, "lessons-error"),
        Some(again.into_any()),
    )
}

/// The techniques tab: the guest note, then each island's techniques, or
/// the empty backpack.
fn techniques_view(
    l: Lang,
    outline: RwSignal<Load<Rc<Outline>>, LocalStorage>,
    techniques: RwSignal<Load<Rc<Vec<TechniqueView>>>, LocalStorage>,
    study: RwSignal<Study>,
    guest: bool,
    mine: Option<Track>,
    actions: BackpackActions,
) -> AnyView {
    let (outline, list) = match (outline.get(), techniques.get()) {
        (Load::Ready(o), Load::Ready(list)) => (o, list),
        (Load::Failed, _) | (_, Load::Failed) => return not_here(l, true, actions.retry),
        _ => return not_here(l, false, actions.retry),
    };
    let note = guest.then(|| {
        view! {
            <div class="les-card les-guest">
                <Glyph icon=Icon::Info />
                <p>{guest_text(l, "backpack-guest-note")}</p>
                {sign_in_button(l, actions.sign_in)}
            </div>
        }
    });
    let sections = study.with(|s| {
        let groups = groups(&outline, s.progress(), &list);
        if groups.is_empty() {
            let open = view! {
                <Button label=t(l, "backpack-open-lessons") icon=Icon::Book
                    kind=ButtonKind::Main on_press=actions.open_lessons />
            };
            return message(
                Mark::Icon(Icon::Pack),
                "status",
                t(l, "backpack-empty"),
                Some(open.into_any()),
            );
        }
        let islands = groups
            .iter()
            .map(|group| group_view(l, group, mine))
            .collect_view();
        view! { <p class="les-small">{how_many(l, count(&groups))}</p>{islands} }.into_any()
    });
    view! { {note}{sections} }.into_any()
}

/// "3 techniques".
fn how_many(l: Lang, count: usize) -> String {
    t_args(l, "backpack-count", &[("count", Arg::Num(count as i64))])
}

/// One island's techniques, each a card with its token, name, description
/// and master.
fn group_view(l: Lang, group: &Group<'_>, mine: Option<Track>) -> AnyView {
    let colours = pixel::island_palette(group.island.island.id());
    let id = format!("bi-{}-{}", group.track.track.id(), group.island.island.id());
    let cards = group
        .items
        .iter()
        .map(|owned| {
            let master = Arg::Text(owned.master.title_for(mine));
            view! {
                <li class="les-card bp-tech">
                    <span inner_html=pixel::technique(owned.technique.id.as_str(), colours)></span>
                    <div>
                        <h4>{owned.technique.name.clone()}</h4>
                        <p>{owned.technique.desc.clone()}</p>
                        <p class="les-small">{t_args(l, "backpack-master", &[("master", master)])}</p>
                    </div>
                </li>
            }
        })
        .collect_view();
    let eyebrow = t_args(
        l,
        "backpack-island-eyebrow",
        &[
            ("n", Arg::Num(group.n as i64)),
            ("track", Arg::Text(&group.track.name)),
        ],
    );
    // Book ch. 4 (ownership): `view!` builds what is inside the section first,
    // and the title takes `id` there, so the section needs its own copy.
    let labelled_by = id.clone();
    view! {
        <section class="bp-isl" aria-labelledby=labelled_by>
            <p class="les-small">{eyebrow}</p>
            <div class="les-top">
                <h3 id=id>{group.island.name.clone()}</h3>
                <span class="les-small">{how_many(l, group.items.len())}</span>
            </div>
            <ul>{cards}</ul>
        </section>
    }
    .into_any()
}

/// The guest's way to an account: "Sign in", or "See my ban" with the mark of
/// the ban's own window for a banned account.
fn sign_in_button(l: Lang, sign_in: Callback<()>) -> AnyView {
    let label = guest_text(l, "chat-guest-sign-in");
    if is_banned_guest() {
        view! { <Button label=label icon=Icon::Block kind=ButtonKind::Main on_press=sign_in /> }
            .into_any()
    } else {
        view! { <Button label=label kind=ButtonKind::Main on_press=sign_in /> }.into_any()
    }
}

/// The reviews tab: a card with "Review" for each master whose review is
/// due; a message when none is, or for a guest.
fn reviews_view(
    l: Lang,
    outline: RwSignal<Load<Rc<Outline>>, LocalStorage>,
    study: RwSignal<Study>,
    guest: bool,
    mine: Option<Track>,
    actions: BackpackActions,
) -> AnyView {
    if guest {
        return message(
            Mark::Icon(Icon::Lock),
            "status",
            guest_text(l, "reviews-guest"),
            Some(sign_in_button(l, actions.sign_in)),
        );
    }
    let outline = match outline.get() {
        Load::Ready(o) => o,
        Load::Failed => return not_here(l, true, actions.retry),
        Load::Loading => return not_here(l, false, actions.retry),
    };
    // Book ch. 13 (iterators): `filter_map` leaves out a due master the
    // outline no longer has, and `enumerate` after it counts only the rest.
    let rows: Vec<AnyView> = study.with(|s| {
        s.reviews_due()
            .iter()
            .filter_map(|id| Some((find_master(&outline, id)?, s.days_late(id))))
            .enumerate()
            .map(|(n, (master, late))| review_row(l, master, late, mine, n == 0, actions.review))
            .collect()
    });
    if rows.is_empty() {
        return message(
            Mark::Icon(Icon::Check),
            "status",
            t(l, "reviews-empty-now"),
            None,
        );
    }
    view! {
        <p class="les-small">{t(l, "reviews-intro")}</p>
        <ul class="les-stack">{rows}</ul>
    }
    .into_any()
}

/// The chip saying how late a due review is: its tone and text, "Due today"
/// for 0 and "N days late" after that. `None` (an older server did not say)
/// gives no chip.
pub fn late_chip(l: Lang, days: Option<u16>) -> Option<(Tone, String)> {
    // Book ch. 6 (Option and match): no number, no chip; 0 and the rest
    // are two different texts.
    match days? {
        0 => Some((Tone::Plain, t(l, "review-due-today"))),
        days => Some((
            Tone::Bad,
            t_args(l, "review-late", &[("days", Arg::Num(i64::from(days)))]),
        )),
    }
}

/// A due master: title, "with <NPC>", how late it is, and "Review". `next`
/// is the first one, whose button is the main one of the tab.
fn review_row(
    l: Lang,
    master: &MasterOutline,
    days_late: Option<u16>,
    mine: Option<Track>,
    next: bool,
    review: Callback<MasterId>,
) -> AnyView {
    let late = late_chip(l, days_late).map(|(tone, text)| view! { <Chip tone=tone>{text}</Chip> });
    let id = master.id.clone();
    let title = master.title_for(mine).to_string();
    let name = t_args(l, "review-start-label", &[("master", Arg::Text(&title))]);
    let kind = if next {
        ButtonKind::Main
    } else {
        ButtonKind::Secondary
    };
    view! {
        <li class="les-card bp-due">
            <div>
                <h4>{title}</h4>
                <p class="les-small">{t_args(l, "master-with", &[("npc", Arg::Text(&master.npc))])}</p>
            </div>
            {late}
            <Button label=t(l, "review-start") name=name kind=kind
                on_press=Callback::new(move |()| review.run(id.clone())) />
        </li>
    }
    .into_any()
}

#[cfg(test)]
mod tests {
    use lambdaria_shared::content::IslandRef;
    use lambdaria_shared::progress::ChapterProgress;

    use super::*;
    use crate::ui::sanction::BannedGuest;

    #[test]
    fn see_my_ban_has_the_mark_of_the_ban() {
        let button = |banned: bool| {
            Owner::new().with(|| {
                provide_context(BannedGuest(Signal::derive(move || banned)));
                sign_in_button(Lang::En, Callback::new(|()| ())).to_html()
            })
        };
        // Drawn as in the account window.
        let mark = Owner::new().with(|| view! { <Glyph icon=Icon::Block /> }.to_html());
        let guest = button(false);
        assert!(!guest.contains(&mark), "{guest}");
        let banned = button(true);
        assert!(banned.contains(&mark), "{banned}");
        assert!(banned.contains("See my ban"), "{banned}");
    }

    fn tech(id: &str) -> TechniqueView {
        TechniqueView {
            id: TechniqueId::new(id).unwrap(),
            name: format!("Name {id}"),
            desc: format!("Desc {id}"),
        }
    }

    fn master(id: &str, required: u8, techniques: &[&str]) -> MasterOutline {
        MasterOutline {
            id: MasterId::new(id).unwrap(),
            title: format!("Title {id}"),
            track_titles: Default::default(),
            npc: id.to_string(),
            npc_look: None,
            required_chapters: required,
            has_extra: false,
            techniques: techniques
                .iter()
                .map(|t| TechniqueId::new(*t).unwrap())
                .collect(),
        }
    }

    fn island(key: &str, order: u16, masters: Vec<MasterOutline>) -> IslandOutline {
        IslandOutline {
            island: IslandRef::try_from(key.to_string()).unwrap(),
            order,
            name: format!("Island {key}"),
            intro: String::new(),
            masters,
            bosses: Vec::new(),
        }
    }

    /// Java is listed before the core, and its islands out of order, to
    /// show the backpack follows the content's order anyway.
    fn outline() -> Outline {
        let java = TrackOutline {
            track: Track::Java,
            name: "Java".to_string(),
            islands: vec![
                island("java/spring", 2, vec![master("beans", 1, &["inject"])]),
                island(
                    "java/jvm",
                    1,
                    vec![master("heap", 1, &["heap-shared", "stack-short"])],
                ),
            ],
        };
        let core = TrackOutline {
            track: Track::Core,
            name: "Core".to_string(),
            islands: vec![
                island(
                    "core/networking",
                    1,
                    vec![
                        master("rtt", 2, &["measure-rtt", "set-timeouts"]),
                        master("dns", 1, &["ttl-cache"]),
                    ],
                ),
                island("core/algorithms", 2, vec![master("sorting", 1, &["sort"])]),
            ],
        };
        Outline {
            version: 1,
            tracks: vec![java, core],
        }
    }

    fn done(progress: &mut Progress, id: &str, required: u8) {
        progress.chapters.insert(
            MasterId::new(id).unwrap(),
            ChapterProgress {
                required_done: required,
                extra_done: false,
            },
        );
    }

    #[test]
    fn techniques_grouped_by_island() {
        let outline = outline();
        // `stack-short` has no entry in the list: it is left out.
        let list: Vec<TechniqueView> = [
            "ttl-cache",
            "measure-rtt",
            "set-timeouts",
            "heap-shared",
            "inject",
            "sort",
        ]
        .into_iter()
        .map(tech)
        .collect();

        // Nothing done: an empty backpack.
        let mut progress = Progress::default();
        assert!(groups(&outline, &progress, &list).is_empty());

        // `rtt` half done does not count; `dns`, `heap` and `beans` do.
        done(&mut progress, "rtt", 1);
        done(&mut progress, "dns", 1);
        done(&mut progress, "heap", 1);
        done(&mut progress, "beans", 1);
        let got = groups(&outline, &progress, &list);
        let shape: Vec<(&str, usize, Vec<&str>)> = got
            .iter()
            .map(|g| {
                (
                    g.island.island.id(),
                    g.n,
                    g.items.iter().map(|o| o.technique.name.as_str()).collect(),
                )
            })
            .collect();
        assert_eq!(
            shape,
            vec![
                ("networking", 1, vec!["Name ttl-cache"]),
                ("jvm", 1, vec!["Name heap-shared"]),
                ("spring", 2, vec!["Name inject"]),
            ]
        );
        assert_eq!(got[0].track.track, Track::Core);
        assert_eq!(got[1].items[0].master.title, "Title heap");
        assert_eq!(count(&got), 3);

        // `rtt` done: its techniques come first, in the master's order.
        done(&mut progress, "rtt", 2);
        let got = groups(&outline, &progress, &list);
        let names: Vec<&str> = got[0]
            .items
            .iter()
            .map(|o| o.technique.id.as_str())
            .collect();
        assert_eq!(names, ["measure-rtt", "set-timeouts", "ttl-cache"]);
        assert_eq!(count(&got), 5);
    }

    #[test]
    fn reviews_tab_late_text() {
        let cases = [
            (Lang::En, 0, Tone::Plain, "Due today"),
            (Lang::En, 1, Tone::Bad, "1 day late"),
            (Lang::En, 5, Tone::Bad, "5 days late"),
            (Lang::Pt, 0, Tone::Plain, "Para hoje"),
            (Lang::Pt, 1, Tone::Bad, "1 dia de atraso"),
            (Lang::Pt, 5, Tone::Bad, "5 dias de atraso"),
        ];
        for (l, days, tone, text) in cases {
            assert_eq!(
                late_chip(l, Some(days)),
                Some((tone, text.to_string())),
                "{l:?} {days}"
            );
        }
        // An older server sends no days late: no chip.
        assert_eq!(late_chip(Lang::En, None), None);
    }

    /// One "Review" stands out, and each says whose review it starts.
    #[test]
    fn only_the_next_review_has_the_main_button() {
        let master = master("rtt", 1, &[]);
        let row = |next: bool| {
            Owner::new().with(|| {
                let review = Callback::new(|_: MasterId| ());
                review_row(Lang::En, &master, Some(2), None, next, review).to_html()
            })
        };
        let (first, other) = (row(true), row(false));
        assert!(first.contains("ui-main"), "{first}");
        assert!(!other.contains("ui-main"), "{other}");
        for html in [first, other] {
            assert!(html.contains("Review Title rtt"), "{html}");
            assert!(html.contains("2 days late"), "{html}");
        }
    }

    #[test]
    fn empty_backpack_counts_zero_in_both_languages() {
        // Portuguese puts 0 in the "one" plural group; the explicit `[0]`
        // variant keeps "0 técnicas".
        use crate::i18n::t_with;
        assert_eq!(
            t_with(Lang::Pt, "backpack-count", &[("count", 0)]),
            "0 técnicas"
        );
        assert_eq!(
            t_with(Lang::Pt, "backpack-count", &[("count", 1)]),
            "1 técnica"
        );
        assert_eq!(
            t_with(Lang::En, "backpack-count", &[("count", 0)]),
            "0 techniques"
        );
        assert_eq!(
            t_with(Lang::En, "backpack-count", &[("count", 2)]),
            "2 techniques"
        );
    }
}
