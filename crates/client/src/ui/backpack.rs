//! The backpack (M3 Task 18), as the approved reference
//! `m3-backpack-review` draws it (`backpack.html?screen=backpack`): the
//! techniques of every master the player finished, grouped by island in
//! the content's order, and the "Reviews" tab with the masters whose
//! spaced review is due.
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
use leptos::prelude::*;

use crate::i18n::{Arg, Lang, t, t_args};
use crate::study::Study;
use crate::ui::catalog::{BOOK_ICON, Drawer, LOCK_ICON, Load, Portrait, load_message, tabs};
use crate::ui::icon::{self, Glyph};
use crate::ui::npc::portrait_look;
use crate::ui::pixel;
use crate::ui::player_card::{CLOSE_ICON, Icon};
use crate::ui::sanction::{guest_text, is_banned_guest};

/// An "i" in a circle: the guest note.
const INFO_ICON: &str = concat!(
    r#"<circle cx="12" cy="12" r="8.5"/><path d="M12 11v5.5"/>"#,
    r#"<circle cx="12" cy="7.8" r=".9" fill="currentColor" stroke="none"/>"#
);
/// An arrow into a door: sign in.
const ENTER_ICON: &str =
    r#"<path d="M10 4h8.5v16H10"/><path d="M4 12h10M10.5 8.5 14 12l-3.5 3.5"/>"#;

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

/// The island, its number in its track and the master `id`, for a row
/// of the reviews tab.
pub fn find_master<'a>(
    outline: &'a Outline,
    id: &MasterId,
) -> Option<(&'a IslandOutline, usize, &'a MasterOutline)> {
    tabs(outline, None).into_iter().find_map(|track| {
        let mut islands: Vec<&IslandOutline> = track.islands.iter().collect();
        islands.sort_by_key(|island| island.order);
        islands.into_iter().enumerate().find_map(|(i, island)| {
            let master = island.masters.iter().find(|m| &m.id == id)?;
            Some((island, i + 1, master))
        })
    })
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
    pub draw: Drawer,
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
    // How many techniques: the header's count, once both lists are here.
    let owned = move || match (outline.get(), techniques.get()) {
        (Load::Ready(o), Load::Ready(list)) => {
            Some(study.with(|s| count(&groups(&o, s.progress(), &list))))
        }
        _ => None,
    };
    let due = move || {
        if guest {
            0
        } else {
            study.with(|s| s.reviews_due().len())
        }
    };
    let tab_button = move |which: Tab| {
        let label = move || match which {
            Tab::Techniques => t(l, "backpack-tab-techniques"),
            Tab::Reviews => t_args(
                l,
                "backpack-tab-reviews",
                &[("count", Arg::Num(due() as i64))],
            ),
        };
        let lock = (guest && which == Tab::Reviews)
            .then(|| view! { <span class="tl"><Icon paths=LOCK_ICON /></span> });
        view! {
            <button class="tab" role="tab" type="button"
                aria-selected=move || (tab.get() == which).to_string()
                on:click=move |_| tab.set(which)>
                {lock}{label}
            </button>
        }
    };
    let body = move || match tab.get() {
        Tab::Techniques => techniques_view(l, outline, techniques, study, guest, mine, actions),
        Tab::Reviews => reviews_view(l, outline, study, guest, mine, actions),
    };
    view! {
        <div class="scrim" on:click=move |_| close.run(())></div>
        <div class="cat bp" role="dialog" aria-modal="true" aria-labelledby="bp-t">
            <div class="cat-h">
                <span class="bk" inner_html=pixel::bag(2)></span>
                <h2 id="bp-t">{t(l, "backpack-title")}</h2>
                <span class="cnt" hidden=move || owned().is_none()>
                    {move || {
                        t_args(l, "backpack-count", &[("count", Arg::Num(owned().unwrap_or(0) as i64))])
                    }}
                </span>
                <button class="icon-btn" type="button" aria-label=t(l, "dialog-close")
                    on:click=move |_| close.run(())>
                    <Icon paths=CLOSE_ICON />
                </button>
            </div>
            <div class="tabs" role="tablist" aria-label=t(l, "backpack-title")>
                {tab_button(Tab::Techniques)}{tab_button(Tab::Reviews)}
            </div>
            <div class="cat-b" role="tabpanel">{body}</div>
        </div>
    }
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
        (Load::Failed, _) | (_, Load::Failed) => return load_message(l, true, actions.retry),
        _ => return load_message(l, false, actions.retry),
    };
    let sign_in = actions.sign_in;
    let note = guest.then(|| {
        view! {
            <div class="banner info">
                <Icon paths=INFO_ICON /><span>{guest_text(l, "backpack-guest-note")}</span>
                <button class="btn primary small" type="button" on:click=move |_| sign_in.run(())>
                    {guest_text(l, "chat-guest-sign-in")}
                </button>
            </div>
        }
    });
    let sections = study.with(|s| {
        let groups = groups(&outline, s.progress(), &list);
        if groups.is_empty() {
            let open = actions.open_lessons;
            return view! {
                <div class="empty">
                    <span inner_html=pixel::empty_bag()></span>
                    <p>{t(l, "backpack-empty")}</p>
                    <button class="btn primary" type="button" on:click=move |_| open.run(())>
                        <Icon paths=BOOK_ICON />{t(l, "backpack-open-lessons")}
                    </button>
                </div>
            }
            .into_any();
        }
        groups
            .iter()
            .map(|group| group_view(l, group, mine))
            .collect_view()
            .into_any()
    });
    view! { {note}{sections} }.into_any()
}

/// One island's techniques, each a card with its token, name, description
/// and master.
fn group_view(l: Lang, group: &Group<'_>, mine: Option<Track>) -> impl IntoView + use<> {
    let colours = pixel::island_palette(group.island.island.id());
    let id = format!("bi-{}-{}", group.track.track.id(), group.island.island.id());
    let square = format!(
        "background:{};box-shadow:inset 2px 2px 0 {},inset -2px -2px 0 {}",
        colours.base, colours.light, colours.dark
    );
    let cards = group
        .items
        .iter()
        .map(|owned| {
            let master = t_args(
                l,
                "backpack-master",
                &[("master", Arg::Text(owned.master.title_for(mine)))],
            );
            view! {
                <article class="tk">
                    <span inner_html=pixel::technique(owned.technique.id.as_str(), colours)></span>
                    <div class="tkt">
                        <b>{owned.technique.name.clone()}</b>
                        <p>{owned.technique.desc.clone()}</p>
                        <span class="tkm"><Icon paths=BOOK_ICON />{master}</span>
                    </div>
                </article>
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
    let count = t_args(
        l,
        "backpack-count",
        &[("count", Arg::Num(group.items.len() as i64))],
    );
    let label = id.clone();
    view! {
        <section class="isl bpi" aria-labelledby=label>
            <div class="isl-top">
                <div class="isl-n" aria-hidden="true" style=square>{group.n}</div>
                <div class="isl-t">
                    <p class="ey">{eyebrow}</p>
                    <h3 id=id>{group.island.name.clone()}</h3>
                </div>
                <span class="icnt">{count}</span>
            </div>
            <div class="tks">{cards}</div>
        </section>
    }
}

/// What the guest's button says: "Sign in" with the door, or "See my ban"
/// with the mark of the ban's own window for a banned account.
fn sign_in_label(l: Lang) -> impl IntoView {
    let mark = if is_banned_guest() {
        view! { <Glyph icon=icon::Icon::Block /> }.into_any()
    } else {
        view! { <Icon paths=ENTER_ICON /> }.into_any()
    };
    view! { {mark}{guest_text(l, "chat-guest-sign-in")} }
}

/// The reviews tab: the masters whose review is due, a row each with
/// "Review"; the calendar when none is; the lock for a guest.
fn reviews_view(
    l: Lang,
    outline: RwSignal<Load<Rc<Outline>>, LocalStorage>,
    study: RwSignal<Study>,
    guest: bool,
    mine: Option<Track>,
    actions: BackpackActions,
) -> AnyView {
    if guest {
        let sign_in = actions.sign_in;
        return view! {
            <div class="empty">
                <span class="lk"><Icon paths=LOCK_ICON /></span>
                <p>{guest_text(l, "reviews-guest")}</p>
                <button class="btn primary" type="button" on:click=move |_| sign_in.run(())>
                    {sign_in_label(l)}
                </button>
            </div>
        }
        .into_any();
    }
    let outline = match outline.get() {
        Load::Ready(o) => o,
        Load::Failed => return load_message(l, true, actions.retry),
        Load::Loading => return load_message(l, false, actions.retry),
    };
    let due: Vec<(MasterId, Option<u16>)> = study.with(|s| {
        s.reviews_due()
            .iter()
            .map(|id| (id.clone(), s.days_late(id)))
            .collect()
    });
    // Book ch. 13 (iterators): a due master the outline no longer has is
    // left out.
    let rows: Vec<_> = due
        .iter()
        .filter_map(|(id, late)| Some((find_master(&outline, id)?, *late)))
        .map(|((island, _, master), late)| review_row(l, island, master, late, mine, actions))
        .collect();
    if rows.is_empty() {
        return view! {
            <div class="empty">
                <span inner_html=pixel::calendar()></span>
                <p>{t(l, "reviews-empty-now")}</p>
            </div>
        }
        .into_any();
    }
    view! {
        <p class="rv-intro">
            <span class="rev" aria-hidden="true">"?"</span><span>{t(l, "reviews-intro")}</span>
        </p>
        <ul class="rvl">{rows}</ul>
    }
    .into_any()
}

/// The chip saying how late a due review is: its class and text, "Due
/// today" for 0 and "N days late" after that. `None` (an older server did
/// not say) gives no chip.
pub fn late_chip(l: Lang, days: Option<u16>) -> Option<(&'static str, String)> {
    // Book ch. 6 (Option and match): no number, no chip; 0 and the rest
    // are two different texts.
    match days? {
        0 => Some(("chip today", t(l, "review-due-today"))),
        days => Some((
            "chip late",
            t_args(l, "review-late", &[("days", Arg::Num(i64::from(days)))]),
        )),
    }
}

/// A due master: portrait with the review "?", title, "with <NPC>", the
/// island chip, how late it is, and "Review".
fn review_row(
    l: Lang,
    island: &IslandOutline,
    master: &MasterOutline,
    days_late: Option<u16>,
    mine: Option<Track>,
    actions: BackpackActions,
) -> impl IntoView + use<> {
    let late =
        late_chip(l, days_late).map(|(class, text)| view! { <span class=class>{text}</span> });
    let colours = pixel::island_palette(island.island.id());
    let id = master.id.clone();
    let review = actions.review;
    let look = portrait_look(master.npc_look.as_ref());
    let title = master.title_for(mine).to_string();
    view! {
        <li class="rvr">
            <span class="pfw">
                <span class="pf1"><Portrait look=look zoom=1 draw=actions.draw /></span>
                <span class="rev" aria-hidden="true">"?"</span>
            </span>
            <div class="rvt">
                <b>{title.clone()}</b>
                <i>{t_args(l, "master-with", &[("npc", Arg::Text(&master.npc))])}</i>
                <span class="rvc">
                    <span class="ichip">
                        <i style=format!("background:{}", colours.base)></i>{island.name.clone()}
                    </span>
                    {late}
                </span>
            </div>
            <button class="btn primary small" type="button"
                aria-label=t_args(l, "review-start-label", &[("master", Arg::Text(&title))])
                on:click=move |_| review.run(id.clone())>
                {t(l, "review-start")}
            </button>
        </li>
    }
}

#[cfg(test)]
mod tests {
    use lambdaria_shared::content::IslandRef;
    use lambdaria_shared::progress::ChapterProgress;

    use super::*;
    use crate::ui::sanction::BannedGuest;

    #[test]
    fn see_my_ban_has_the_mark_of_the_ban() {
        let label = |banned: bool| {
            Owner::new().with(|| {
                provide_context(BannedGuest(Signal::derive(move || banned)));
                sign_in_label(Lang::En).to_html()
            })
        };
        let door = "M10 4h8.5v16H10";
        assert!(label(false).contains(door));
        let banned = label(true);
        assert!(!banned.contains(door), "{banned}");
        // Drawn as in the account window.
        let mark = Owner::new().with(|| view! { <Glyph icon=icon::Icon::Block /> }.to_html());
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
            (Lang::En, 0, "chip today", "Due today"),
            (Lang::En, 1, "chip late", "1 day late"),
            (Lang::En, 5, "chip late", "5 days late"),
            (Lang::Pt, 0, "chip today", "Para hoje"),
            (Lang::Pt, 1, "chip late", "1 dia de atraso"),
            (Lang::Pt, 5, "chip late", "5 dias de atraso"),
        ];
        for (l, days, class, text) in cases {
            assert_eq!(
                late_chip(l, Some(days)),
                Some((class, text.to_string())),
                "{l:?} {days}"
            );
        }
        // An older server sends no days late: no chip.
        assert_eq!(late_chip(Lang::En, None), None);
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
