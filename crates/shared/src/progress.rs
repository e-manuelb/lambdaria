//! A player's progress and the unlocking rules (spec 6.6 and 7.2,
//! ADR 031).
//!
//! The rules here are pure: they read an [`Outline`] and a [`Progress`] and
//! answer a question, such as "which islands are open?". The server uses
//! them to judge (it is the judge); the client may use the same functions
//! only to draw locks.
//!
//! - Progress is kept per master, whatever the player's track, so the core
//!   is shared by every track.
//! - Progress only grows. An id that is not in the outline (a master or a
//!   boss removed from the content) is kept, and the rules ignore it.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use crate::content::{BossId, IslandRef, MasterId, TechniqueId};
use crate::lesson::{BossOutline, IslandOutline, MasterOutline, Outline, TrackOutline};

/// Everything a player has done in the lessons: the chapters of each
/// master and the bosses beaten.
// Book ch. 8 (BTreeMap and BTreeSet): a map from master to its chapters,
// and a set of bosses. The `BTree` versions keep their keys sorted, so the
// JSON a player gets (and the export) always lists them in the same order,
// unlike `HashMap`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Progress {
    pub chapters: BTreeMap<MasterId, ChapterProgress>,
    pub bosses: BTreeSet<BossId>,
}

/// One master's chapters: how many required chapters are done (they go in
/// order, so a count is enough), and whether the extra chapter is.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChapterProgress {
    pub required_done: u8,
    pub extra_done: bool,
}

/// The progress as `ServerMsg::Progress` sends it: the [`Progress`] itself
/// and the masters whose spaced review is due.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProgressView {
    /// `flatten` writes the progress's fields (`chapters`, `bosses`) next
    /// to `reviews_due`, instead of inside a `progress` object.
    #[serde(flatten)]
    pub progress: Progress,
    /// The masters whose spaced review is due now, those flagged "needs
    /// review" first, then the longest overdue (M3 Task 12, ADR 031).
    /// Always empty for a guest: reviews are for accounts.
    pub reviews_due: Vec<MasterId>,
    /// How many days late each due review is (M4 Task 4): 0 when it fell
    /// due today, counted in UTC days of the server's review day (see
    /// `review::days_late`). Every master of `reviews_due` has an entry.
    /// Left out of the JSON when empty, and an older server's frame
    /// without it reads as empty: the client then shows no chip.
    // Book ch. 8 (BTreeMap): a map from master to its days late; sorted
    // keys keep the JSON in the same order every time.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub reviews_late: BTreeMap<MasterId, u16>,
}

/// Why a boss cannot be fought yet. Sent in
/// `BossRefusal::Locked` (M3 Task 14), written as `"unknown_boss"`,
/// `{"island_locked": "core/algorithms"}`, `{"masters": [...]}` or
/// `{"bosses": [...]}`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Missing {
    /// The boss is not in the outline.
    UnknownBoss,
    /// The boss's island is not open yet.
    IslandLocked(IslandRef),
    /// These masters the boss requires are not done.
    Masters(Vec<MasterId>),
    /// These bosses the boss requires are not beaten.
    Bosses(Vec<BossId>),
}

/// Whether every required chapter of `master` is done. The extra chapter
/// does not count, and a master that is not in the outline is never done.
pub fn master_done(outline: &Outline, progress: &Progress, master: &MasterId) -> bool {
    match (find_master(outline, master), progress.chapters.get(master)) {
        (Some(outline), Some(done)) => done.required_done >= outline.required_chapters,
        _ => false,
    }
}

/// The open islands of every track: the first island of each track is
/// always open, and each next island opens when every boss of the one
/// before it is beaten (and it has at least one). Tracks unlock
/// independently of each other.
pub fn open_islands(outline: &Outline, progress: &Progress) -> BTreeSet<IslandRef> {
    let mut open = BTreeSet::new();
    for track in &outline.tracks {
        for island in by_order(track) {
            open.insert(island.island.clone());
            // Book ch. 13 (iterators): `all` stops at the first boss not
            // beaten. An island without bosses in the outline (an import
            // without the quiz has none) keeps the next one closed: there
            // is nothing to beat, so nothing was earned.
            let beaten = !island.bosses.is_empty()
                && island
                    .bosses
                    .iter()
                    .all(|boss| progress.bosses.contains(&boss.id));
            if !beaten {
                break;
            }
        }
    }
    open
}

/// The islands open with `after` that were not open with `before`: what a
/// victory or a claim just opened (`ServerMsg::IslandOpened`). Empty when
/// nothing new opened, as after a boss beaten again.
pub fn newly_opened(outline: &Outline, before: &Progress, after: &Progress) -> BTreeSet<IslandRef> {
    let was_open = open_islands(outline, before);
    // Book ch. 8 (collections): `difference` walks the islands open now
    // that the old set lacks; both sets are sorted, so the result is too.
    open_islands(outline, after)
        .difference(&was_open)
        .cloned()
        .collect()
}

/// Whether `boss` can be fought now: its island is open, the masters it
/// requires are done, and the bosses it requires are beaten.
// Book ch. 9 (Result): `Err` carries the reason, so the caller can say
// what is missing instead of only "no".
pub fn boss_available(
    outline: &Outline,
    progress: &Progress,
    boss: &BossId,
) -> Result<(), Missing> {
    let Some((island, boss)) = find_boss(outline, boss) else {
        return Err(Missing::UnknownBoss);
    };
    if !open_islands(outline, progress).contains(&island.island) {
        return Err(Missing::IslandLocked(island.island.clone()));
    }
    // Book ch. 13 (iterator chains): keep the requirements not met, then
    // clone them into a new `Vec`.
    let masters: Vec<MasterId> = boss
        .requires
        .iter()
        .filter(|master| !master_done(outline, progress, master))
        .cloned()
        .collect();
    if !masters.is_empty() {
        return Err(Missing::Masters(masters));
    }
    let bosses: Vec<BossId> = boss
        .requires_bosses
        .iter()
        .filter(|required| !progress.bosses.contains(required))
        .cloned()
        .collect();
    if !bosses.is_empty() {
        return Err(Missing::Bosses(bosses));
    }
    Ok(())
}

/// The techniques of every master that is done: the backpack.
pub fn techniques(outline: &Outline, progress: &Progress) -> BTreeSet<TechniqueId> {
    // Book ch. 13 (iterator chains): every master of every island, only
    // the done ones, then all their techniques; collecting into a set
    // drops a technique two masters give.
    masters(outline)
        .filter(|master| master_done(outline, progress, &master.id))
        .flat_map(|master| master.techniques.iter().cloned())
        .collect()
}

/// Whether a guest may play on `island`: only the first island of its
/// track (today `core/networking` and `java/jvm`).
pub fn guest_may_play(outline: &Outline, island: &IslandRef) -> bool {
    outline
        .tracks
        .iter()
        .filter(|track| track.track == island.track())
        .flat_map(|track| by_order(track).into_iter().next())
        .any(|first| &first.island == island)
}

/// The islands of `track`, by their order.
fn by_order(track: &TrackOutline) -> Vec<&IslandOutline> {
    // The outline keeps them sorted already; sorting a handful of
    // references again makes the rules independent of that.
    let mut islands: Vec<&IslandOutline> = track.islands.iter().collect();
    islands.sort_by_key(|island| island.order);
    islands
}

/// Every master of the outline.
fn masters(outline: &Outline) -> impl Iterator<Item = &MasterOutline> {
    outline
        .tracks
        .iter()
        .flat_map(|track| &track.islands)
        .flat_map(|island| &island.masters)
}

fn find_master<'a>(outline: &'a Outline, id: &MasterId) -> Option<&'a MasterOutline> {
    masters(outline).find(|master| &master.id == id)
}

/// The boss `id` and the island it belongs to.
fn find_boss<'a>(
    outline: &'a Outline,
    id: &BossId,
) -> Option<(&'a IslandOutline, &'a BossOutline)> {
    outline
        .tracks
        .iter()
        .flat_map(|track| &track.islands)
        .find_map(|island| {
            let boss = island.bosses.iter().find(|boss| &boss.id == id)?;
            Some((island, boss))
        })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::content::Track;

    fn m(id: &str) -> MasterId {
        MasterId::new(id).unwrap()
    }

    fn b(id: &str) -> BossId {
        BossId::new(id).unwrap()
    }

    fn t(id: &str) -> TechniqueId {
        TechniqueId::new(id).unwrap()
    }

    fn isl(key: &str) -> IslandRef {
        IslandRef::try_from(key.to_string()).unwrap()
    }

    fn master(id: &str, required: u8, techniques: &[&str]) -> MasterOutline {
        MasterOutline {
            id: m(id),
            title: id.to_string(),
            track_titles: Default::default(),
            npc: id.to_string(),
            npc_look: None,
            required_chapters: required,
            has_extra: true,
            techniques: techniques.iter().map(|id| t(id)).collect(),
        }
    }

    fn boss(id: &str, requires: &[&str], requires_bosses: &[&str]) -> BossOutline {
        BossOutline {
            id: b(id),
            name: id.to_string(),
            requires: requires.iter().map(|id| m(id)).collect(),
            requires_bosses: requires_bosses.iter().map(|id| b(id)).collect(),
        }
    }

    fn island(
        key: &str,
        order: u16,
        masters: Vec<MasterOutline>,
        bosses: Vec<BossOutline>,
    ) -> IslandOutline {
        IslandOutline {
            island: isl(key),
            order,
            name: key.to_string(),
            intro: String::new(),
            masters,
            bosses,
        }
    }

    /// A small outline shaped like the real one: the core with Networking
    /// (one boss), Algorithms (three bosses) and Databases; Java with JVM
    /// (two bosses, the second after the first) and Spring.
    fn outline() -> Outline {
        Outline {
            version: 1,
            tracks: vec![
                TrackOutline {
                    track: Track::Core,
                    name: "Core".to_string(),
                    islands: vec![
                        island(
                            "core/networking",
                            1,
                            vec![
                                master("rtt", 2, &["ping"]),
                                master("dns", 3, &["dig", "ping"]),
                            ],
                            vec![boss("net-boss", &["rtt", "dns"], &[])],
                        ),
                        island(
                            "core/algorithms",
                            2,
                            vec![master("sorting", 2, &["sort"])],
                            vec![
                                boss("algo-a", &["sorting"], &[]),
                                boss("algo-b", &["sorting"], &[]),
                                boss("algo-c", &["sorting"], &[]),
                            ],
                        ),
                        island(
                            "core/databases",
                            3,
                            vec![master("indexes", 2, &["index"])],
                            vec![boss("db-boss", &["indexes"], &[])],
                        ),
                    ],
                },
                TrackOutline {
                    track: Track::Java,
                    name: "Java".to_string(),
                    islands: vec![
                        island(
                            "java/jvm",
                            1,
                            vec![master("gc", 1, &["heap-dump"])],
                            vec![
                                boss("jvm-mid", &["gc"], &[]),
                                boss("jvm-final", &["gc"], &["jvm-mid"]),
                            ],
                        ),
                        island(
                            "java/spring",
                            2,
                            vec![master("beans", 2, &["di"])],
                            vec![boss("spring-boss", &["beans"], &[])],
                        ),
                    ],
                },
            ],
        }
    }

    /// A progress with these masters' required chapters (and extra) and
    /// these bosses.
    fn progress(chapters: &[(&str, u8, bool)], bosses: &[&str]) -> Progress {
        Progress {
            chapters: chapters
                .iter()
                .map(|&(id, required_done, extra_done)| {
                    (
                        m(id),
                        ChapterProgress {
                            required_done,
                            extra_done,
                        },
                    )
                })
                .collect(),
            bosses: bosses.iter().map(|id| b(id)).collect(),
        }
    }

    fn islands(keys: &[&str]) -> BTreeSet<IslandRef> {
        keys.iter().map(|key| isl(key)).collect()
    }

    #[test]
    fn first_island_of_each_track_is_open() {
        let open = open_islands(&outline(), &Progress::default());
        assert_eq!(open, islands(&["core/networking", "java/jvm"]));
    }

    // Book ch. 11 (table-driven tests): one row per case, each with the
    // bosses beaten and the islands that must be open; the loop names the
    // failing row.
    #[test]
    fn next_island_opens_after_every_boss() {
        let cases: [(&[&str], &[&str]); 5] = [
            (&["net-boss"], &["core/networking", "core/algorithms"]),
            (
                &["net-boss", "algo-a", "algo-b"],
                &["core/networking", "core/algorithms"],
            ),
            (
                &["net-boss", "algo-a", "algo-b", "algo-c"],
                &["core/networking", "core/algorithms", "core/databases"],
            ),
            // The Algorithms bosses alone do not open Databases while
            // Algorithms itself is still locked.
            (&["algo-a", "algo-b", "algo-c"], &["core/networking"]),
            (&["jvm-mid"], &["core/networking", "java/jvm"]),
        ];
        for (bosses, open) in cases {
            let mut expected = islands(open);
            expected.insert(isl("java/jvm"));
            assert_eq!(
                open_islands(&outline(), &progress(&[], bosses)),
                expected,
                "bosses {bosses:?}"
            );
        }
    }

    /// Without the quiz the outline has no bosses: only the first island
    /// of each track is open, whatever the progress says.
    #[test]
    fn island_without_bosses_keeps_next_closed() {
        let mut outline = outline();
        for track in &mut outline.tracks {
            for island in &mut track.islands {
                island.bosses.clear();
            }
        }
        let progress = progress(&[], &["net-boss", "jvm-mid", "jvm-final"]);
        assert_eq!(
            open_islands(&outline, &progress),
            islands(&["core/networking", "java/jvm"])
        );
    }

    #[test]
    fn tracks_unlock_independently() {
        let java_done = progress(&[], &["jvm-mid", "jvm-final"]);
        assert_eq!(
            open_islands(&outline(), &java_done),
            islands(&["core/networking", "java/jvm", "java/spring"])
        );
        let core_done = progress(&[], &["net-boss"]);
        assert_eq!(
            open_islands(&outline(), &core_done),
            islands(&["core/networking", "core/algorithms", "java/jvm"])
        );
    }

    /// Only the islands opened between the two progresses: not those open
    /// before, and nothing when the change opened nothing.
    #[test]
    fn newly_opened_lists_only_new_islands() {
        let outline = outline();
        let before = progress(&[], &["net-boss", "jvm-mid"]);
        // The last JVM boss opens Spring; Algorithms was already open.
        let after = progress(&[], &["net-boss", "jvm-mid", "jvm-final"]);
        assert_eq!(
            newly_opened(&outline, &before, &after),
            islands(&["java/spring"])
        );
        // Two tracks at once.
        let start = Progress::default();
        assert_eq!(
            newly_opened(&outline, &start, &after),
            islands(&["core/algorithms", "java/spring"])
        );
        // A boss beaten again, or one that is not an island's last, opens
        // nothing.
        assert!(newly_opened(&outline, &after, &after).is_empty());
        let mid = progress(&[], &["algo-a"]);
        assert!(newly_opened(&outline, &start, &mid).is_empty());
        // Progress only grows, but the difference is one-way anyway.
        assert!(newly_opened(&outline, &after, &start).is_empty());
    }

    #[test]
    fn boss_needs_masters_and_required_bosses() {
        let all_core = [("rtt", 2, false), ("dns", 3, false), ("sorting", 2, false)];
        let cases: [(&str, Progress, Result<(), Missing>); 7] = [
            (
                "net-boss",
                progress(&[("rtt", 2, false)], &[]),
                Err(Missing::Masters(vec![m("dns")])),
            ),
            (
                "net-boss",
                progress(&[("rtt", 2, false), ("dns", 3, false)], &[]),
                Ok(()),
            ),
            // Its masters are done, but Algorithms is still locked.
            (
                "algo-a",
                progress(&all_core, &[]),
                Err(Missing::IslandLocked(isl("core/algorithms"))),
            ),
            ("algo-a", progress(&all_core, &["net-boss"]), Ok(())),
            (
                "jvm-final",
                progress(&[("gc", 1, false)], &[]),
                Err(Missing::Bosses(vec![b("jvm-mid")])),
            ),
            (
                "jvm-final",
                progress(&[("gc", 1, false)], &["jvm-mid"]),
                Ok(()),
            ),
            (
                "no-such-boss",
                Progress::default(),
                Err(Missing::UnknownBoss),
            ),
        ];
        for (id, progress, expected) in cases {
            assert_eq!(
                boss_available(&outline(), &progress, &b(id)),
                expected,
                "{id}: {progress:?}"
            );
        }
    }

    #[test]
    fn master_done_ignores_extra() {
        let cases = [
            (progress(&[], &[]), false),
            (progress(&[("dns", 2, true)], &[]), false),
            (progress(&[("dns", 3, false)], &[]), true),
            (progress(&[("dns", 3, true)], &[]), true),
        ];
        for (progress, done) in cases {
            assert_eq!(
                master_done(&outline(), &progress, &m("dns")),
                done,
                "{progress:?}"
            );
        }
    }

    #[test]
    fn techniques_are_those_of_done_masters() {
        let progress = progress(
            &[("rtt", 2, false), ("dns", 3, false), ("gc", 0, true)],
            &[],
        );
        let expected: BTreeSet<TechniqueId> = [t("dig"), t("ping")].into();
        assert_eq!(techniques(&outline(), &progress), expected);
    }

    #[test]
    fn guest_may_play_only_order_one() {
        let cases = [
            ("core/networking", true),
            ("core/algorithms", false),
            ("core/databases", false),
            ("java/jvm", true),
            ("java/spring", false),
            // A track the outline does not have yet.
            ("rust/ownership", false),
        ];
        for (key, may) in cases {
            assert_eq!(guest_may_play(&outline(), &isl(key)), may, "{key}");
        }
    }

    #[test]
    fn unknown_ids_are_ignored() {
        let known = progress(&[("rtt", 2, false)], &["jvm-mid"]);
        let mut with_unknown = known.clone();
        with_unknown.chapters.insert(
            m("gone-master"),
            ChapterProgress {
                required_done: 9,
                extra_done: true,
            },
        );
        with_unknown.bosses.insert(b("gone-boss"));
        let outline = outline();
        assert!(!master_done(&outline, &with_unknown, &m("gone-master")));
        assert_eq!(
            open_islands(&outline, &with_unknown),
            open_islands(&outline, &known)
        );
        assert_eq!(
            techniques(&outline, &with_unknown),
            techniques(&outline, &known)
        );
        assert_eq!(
            boss_available(&outline, &with_unknown, &b("net-boss")),
            boss_available(&outline, &known, &b("net-boss"))
        );
    }

    #[test]
    fn progress_view_wire_format() {
        let view = ProgressView {
            progress: progress(&[("rtt", 2, true)], &["net-boss"]),
            reviews_due: Vec::new(),
            reviews_late: BTreeMap::new(),
        };
        let wire = r#"{"chapters":{"rtt":{"required_done":2,"extra_done":true}},"bosses":["net-boss"],"reviews_due":[]}"#;
        assert_eq!(serde_json::to_string(&view).unwrap(), wire);
        assert_eq!(serde_json::from_str::<ProgressView>(wire).unwrap(), view);
    }

    #[test]
    fn progress_view_with_days_late() {
        let view = ProgressView {
            progress: Progress::default(),
            reviews_due: vec![m("dns"), m("rtt")],
            reviews_late: BTreeMap::from([(m("dns"), 2), (m("rtt"), 0)]),
        };
        let wire = r#"{"chapters":{},"bosses":[],"reviews_due":["dns","rtt"],"reviews_late":{"dns":2,"rtt":0}}"#;
        assert_eq!(serde_json::to_string(&view).unwrap(), wire);
        assert_eq!(serde_json::from_str::<ProgressView>(wire).unwrap(), view);
    }

    /// A snapshot from a server older than `reviews_late` still decodes,
    /// with no days late (ADR 020: additive only).
    #[test]
    fn old_progress_view_still_decodes() {
        let old = r#"{"chapters":{},"bosses":[],"reviews_due":["dns"]}"#;
        let view: ProgressView = serde_json::from_str(old).unwrap();
        assert_eq!(view.reviews_due, [m("dns")]);
        assert!(view.reviews_late.is_empty());
    }
}
