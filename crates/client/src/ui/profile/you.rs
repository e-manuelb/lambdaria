//! The "You" tab: how far your track is, your project with its badges, and
//! who you muted.

use std::rc::Rc;

use lambdaria_shared::build::BuildProfile;
use lambdaria_shared::content::Track;
use lambdaria_shared::lesson::Outline;
use lambdaria_shared::progress::Progress;
use leptos::prelude::*;
use serde::{Deserialize, Serialize};

use super::reports::reports_entry;
use super::{ErrorLine, HiddenList, ProfileState, ProfileTab};
use crate::api::HiddenRow;
use crate::i18n::profile::{t, t_args};
use crate::i18n::{Arg, Lang};
use crate::ui::build_profile::build_section;
use crate::ui::catalog::{IslandState, Load, island_states};
use crate::ui::dock::CURRICULUM;
use crate::ui::icon::{Glyph, Icon};
use crate::ui::parts::{Button, ProgressBar};

/// How far a player is on their track.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Path {
    pub track: Track,
    /// Islands with every boss beaten.
    pub done: u32,
    pub total: u32,
}

/// The path of an account on `track`. It counts the islands the catalog
/// calls cleared. The total is the whole track, also the islands still to
/// come, as the dock tells it (`CURRICULUM`).
fn path_of(outline: &Outline, progress: &Progress, track: Track) -> Path {
    // Book ch. 6 (`Option`): a track with no content yet is not in the
    // outline, and then nothing of it is done.
    let found = outline.tracks.iter().find(|t| t.track == track);
    let states = found.map_or_else(Vec::new, |t| island_states(outline, t, progress, false));
    let done = states
        .iter()
        .filter(|(_, state)| *state == IslandState::Cleared)
        .count();
    Path {
        track,
        done: done as u32,
        total: states.len().max(CURRICULUM) as u32,
    }
}

/// The path as the tab shows it. The outline and the progress come on their
/// own, over HTTP and the socket. Until both are here there is nothing to
/// count: "0 of 8" would tell a player that their islands are gone.
pub fn path_state(
    outline: &Load<Rc<Outline>>,
    progress: Option<&Progress>,
    track: Track,
) -> Load<Path> {
    // Book ch. 6 (`match` on a tuple): both answers side by side, one arm
    // for each case.
    match (outline, progress) {
        (Load::Failed, _) => Load::Failed,
        (Load::Ready(outline), Some(progress)) => Load::Ready(path_of(outline, progress, track)),
        (Load::Loading, _) | (Load::Ready(_), None) => Load::Loading,
    }
}

impl Path {
    /// "Rust track · 3 of 8 islands".
    fn line(self, lang: Lang) -> String {
        t_args(
            lang,
            "profile-path-line",
            &[
                (
                    "track",
                    Arg::Text(&t(lang, &format!("track-{}", self.track.id()))),
                ),
                ("a", Arg::Num(i64::from(self.done))),
                ("b", Arg::Num(i64::from(self.total))),
            ],
        )
    }
}

/// "Moderation" (M9 Task 11), only for an account with a role.
fn moderation_entry(
    lang: RwSignal<Lang>,
    moderates: Signal<bool>,
    on_moderation: Callback<()>,
) -> impl IntoView {
    move || {
        moderates.get().then(|| {
            view! {
                <div class="mod-entry">
                    <Button label=Signal::derive(move || t(lang.get(), "mod-open"))
                        icon=Icon::Shield on_press=on_moderation />
                </div>
            }
        })
    }
}

/// The tab.
#[component]
pub fn You(
    lang: RwSignal<Lang>,
    state: ProfileState,
    path: Signal<Option<Load<Path>>>,
    project: Signal<Option<BuildProfile>>,
    on_undo: Callback<HiddenRow>,
    /// Whether the account has a role in the moderation.
    moderates: Signal<bool>,
    on_moderation: Callback<()>,
    /// How many answers to the player's reports are new.
    news: Signal<u32>,
    on_reports: Callback<()>,
) -> impl IntoView {
    let path_view = move || {
        let lang_now = lang.get();
        let inside = match path.get()? {
            Load::Loading => {
                view! { <p class="prof-note">{t(lang_now, "account-hidden-loading")}</p> }
                    .into_any()
            }
            Load::Failed => {
                let text = Signal::derive(move || t(lang.get(), "profile-path-failed"));
                view! { <ErrorLine text=text /> }.into_any()
            }
            Load::Ready(path) => {
                let line = path.line(lang_now);
                let label = line.clone();
                view! {
                    <p>{line}</p>
                    <ProgressBar label=Signal::derive(move || label.clone())
                        value=Signal::derive(move || path.done)
                        max=Signal::derive(move || path.total) />
                }
                .into_any()
            }
        };
        Some(view! {
            <section class="prof-path">
                <h3>{t(lang_now, "profile-path")}</h3>
                {inside}
            </section>
        })
    };
    view! {
        {reports_entry(lang, news, on_reports)}
        {moderation_entry(lang, moderates, on_moderation)}
        <div class="prof-cols">
            <div>
                {path_view}
                {move || project.with(|profile| build_section(lang.get(), profile.as_ref()))}
            </div>
            <section>
                <h3><Glyph icon=Icon::Mute /> {move || t(lang.get(), "profile-muted")}</h3>
                <HiddenList lang=lang state=state tab=ProfileTab::You empty="profile-muted-empty"
                    on_undo=on_undo />
            </section>
        </div>
    }
}

#[cfg(test)]
mod tests {
    use lambdaria_shared::content::{BossId, IslandRef};
    use lambdaria_shared::lesson::{BossOutline, IslandOutline, TrackOutline};

    use super::*;

    fn boss_id(id: &str) -> BossId {
        BossId::try_from(id.to_string()).unwrap()
    }

    /// A track with one island per boss.
    fn track(track: Track, bosses: &[&str]) -> TrackOutline {
        let islands = bosses.iter().enumerate().map(|(i, boss)| IslandOutline {
            island: IslandRef::try_from(format!("{}/island-{}", track.id(), i + 1)).unwrap(),
            name: format!("Island {}", i + 1),
            intro: String::new(),
            order: i as u16 + 1,
            masters: vec![],
            bosses: vec![BossOutline {
                id: boss_id(boss),
                name: "Boss".into(),
                requires: vec![],
                requires_bosses: vec![],
            }],
        });
        TrackOutline {
            track,
            name: String::new(),
            islands: islands.collect(),
        }
    }

    #[test]
    fn path_counts_the_islands_of_any_track() {
        let outline = Outline {
            version: 1,
            tracks: vec![
                track(Track::Java, &["j1", "j2"]),
                track(Track::Rust, &["r1"]),
                track(Track::Python, &[]),
            ],
        };
        let mut progress = Progress::default();
        let mut line = |bosses: &[&str], track| {
            progress.bosses = bosses.iter().map(|b| boss_id(b)).collect();
            path_of(&outline, &progress, track).line(Lang::En)
        };
        assert_eq!(line(&[], Track::Java), "Java track · 0 of 8 islands");
        // A boss of another track does not count here.
        let beaten = ["j1", "r1"];
        assert_eq!(line(&beaten, Track::Java), "Java track · 1 of 8 islands");
        assert_eq!(line(&beaten, Track::Rust), "Rust track · 1 of 8 islands");
        // No island yet, or no word of the track at all.
        assert_eq!(
            line(&beaten, Track::Python),
            "Python track · 0 of 8 islands"
        );
        assert_eq!(line(&beaten, Track::Go), "Go track · 0 of 8 islands");
    }

    /// The entry follows the role, also while the menu is open.
    #[test]
    fn moderation_is_there_only_with_a_role() {
        let owner = Owner::new();
        owner.set();
        let moderates = RwSignal::new(false);
        let html = || {
            let lang = RwSignal::new(Lang::Pt);
            moderation_entry(lang, moderates.into(), Callback::new(|()| ())).to_html()
        };
        assert!(!html().contains("Moderação"), "{}", html());
        moderates.set(true);
        assert!(html().contains("Moderação"), "{}", html());
    }

    /// No number is said before the server's, also with no connection.
    #[test]
    fn path_waits_for_the_outline_and_the_progress() {
        let outline = Outline {
            version: 1,
            tracks: vec![track(Track::Rust, &["r1", "r2"])],
        };
        let ready = Load::Ready(Rc::new(outline));
        let mut progress = Progress::default();
        progress.bosses.insert(boss_id("r1"));
        let state = |outline: &Load<_>, progress| path_state(outline, progress, Track::Rust);
        assert_eq!(state(&Load::Loading, None), Load::Loading);
        assert_eq!(state(&Load::Loading, Some(&progress)), Load::Loading);
        assert_eq!(state(&ready, None), Load::Loading);
        assert_eq!(state(&Load::Failed, None), Load::Failed);
        assert_eq!(state(&Load::Failed, Some(&progress)), Load::Failed);
        let Load::Ready(path) = state(&ready, Some(&progress)) else {
            panic!("both are here");
        };
        assert_eq!((path.done, path.total), (1, 8));
        // A new account: the server's progress is here, and it is empty.
        let Load::Ready(path) = state(&ready, Some(&Progress::default())) else {
            panic!("both are here");
        };
        assert_eq!(path.done, 0);
    }

    /// A longer track than planned counts all its islands.
    #[test]
    fn path_total_is_never_less_than_the_islands() {
        let outline = Outline {
            version: 1,
            tracks: vec![track(Track::Rust, &["b"; 9])],
        };
        let path = path_of(&outline, &Progress::default(), Track::Rust);
        assert_eq!((path.done, path.total), (0, 9));
        assert_eq!(path.line(Lang::Pt), "Trilha Rust · 0 de 9 ilhas");
    }
}
