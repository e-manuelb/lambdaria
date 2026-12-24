//! The places of the world and who may enter them (spec 6.1 to 6.6,
//! ADR 040).
//!
//! A [`Place`] is where a player can be: the plaza, an island or an
//! island's boss arena. [`may_enter`] is the rule for going there, by boat
//! or through the arena's door. Like the rules in [`crate::progress`] it is
//! pure: the server uses it to judge, and the client may use the same
//! function only to draw locks.

use serde::{Deserialize, Serialize};

use crate::content::{BossId, IslandRef, MasterId, Track};
use crate::lesson::{IslandOutline, Outline};
use crate::map::{ARENA_GENERIC, ARENA_JVM, ISLAND_GENERIC, ISLAND_JVM, PLAZA};
use crate::progress::{
    Missing, Progress, boss_available, guest_may_play, master_done, open_islands,
};

/// Where a player can be.
// Book ch. 6 (enums): a place is exactly one of these; the island and the
// arena carry which island they are. serde writes the plain variant as a
// string and the others as one-key objects, as `Missing` does: `"plaza"`,
// `{"island": "java/jvm"}`, `{"arena": "java/jvm"}`. `Ord` lets the server
// key a plaza's rooms by place in a `BTreeMap`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Place {
    /// The player's plaza, where everyone spawns and the dock is.
    Plaza,
    /// An island, reached by boat from the dock.
    Island(IslandRef),
    /// The boss arena of an island, behind a door on that island.
    Arena(IslandRef),
}

/// Who wants to enter: a guest or a signed-in account (spec 8.1).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Visitor {
    Guest,
    Account,
}

/// Why a player may not enter a place. Sent in
/// `ServerMsg::DoorRefused` and, as part of `SailRefusal`, in
/// `ServerMsg::SailRefused`; written as `{"locked": {...}}`,
/// `"sign_in_to_play"`, `"no_map"` or `"unknown_island"`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Barred {
    /// Not open yet: the bosses of the island before it are not all
    /// beaten, or (for an arena) no boss can be fought yet. Carries what
    /// is missing, which the dock panel and the arena door show.
    Locked(Missing),
    /// Guests play only the first island of each track (and its arena).
    SignInToPlay,
    /// The island is in the content, but this build has no map for it.
    /// Since the generic island (M4 Task 17) every island of the outline
    /// has one, so only a `has_map` that says otherwise gives it; the
    /// variant stays, as the protocol carries it.
    NoMap,
    /// The island is not in the outline.
    UnknownIsland,
}

/// The id of the map a place is played on: the island's own map when it
/// has one (JVM), the generic island or arena otherwise (M4 Task 17). The
/// `Option` stays for the rules that ask, so a place without a map can be
/// refused the day one is missing.
// Book ch. 6 (match): one arm per place; the island arms match the key's
// two halves, so an island with its own map needs an arm above the `_`.
pub fn map_of(place: &Place) -> Option<&'static str> {
    match place {
        Place::Plaza => Some(PLAZA),
        Place::Island(island) => match (island.track(), island.id()) {
            (Track::Java, "jvm") => Some(ISLAND_JVM),
            _ => Some(ISLAND_GENERIC),
        },
        Place::Arena(island) => match (island.track(), island.id()) {
            (Track::Java, "jvm") => Some(ARENA_JVM),
            _ => Some(ARENA_GENERIC),
        },
    }
}

/// The track a sail to `place` makes the account's own, if any (the M4
/// plan's open question 13): an island of a language track gives that
/// track, so the core lessons show its code variants (ADR 035). The
/// core's islands, the plaza and an arena give none, and the track stays
/// as it was. The server writes it only after it accepted the sail; the
/// client reads the same rule to follow along, never to decide.
// Book ch. 6 (match and `Option`): `None` is "no change", not "no
// track"; the nested match tells the core apart from the ten languages.
pub fn track_set_by(place: &Place) -> Option<Track> {
    match place {
        Place::Island(island) => match island.track() {
            Track::Core => None,
            language => Some(language),
        },
        Place::Plaza | Place::Arena(_) => None,
    }
}

/// Whether `visitor` may enter `place` now, or why not.
///
/// - The plaza: always.
/// - An island, checked in this order: it is in the outline
///   (`UnknownIsland`), this build has a map for it (`NoMap`), a guest may
///   play there (`SignInToPlay`), and it is open (`Locked`, with the bosses
///   of the island before it still to beat). The order goes from what no
///   one can change to what the player can: telling someone to sign in or
///   to beat a boss for an island that has no map would be a promise the
///   game cannot keep, and a guest is told to sign in rather than to beat
///   bosses, since even beaten bosses would not let a guest in (ADR 040).
/// - An arena: its island may be entered (that refusal is passed on), it
///   has a map, and one of its bosses can be fought (`boss_available`) or
///   was beaten; otherwise `Locked` with the masters left.
// Book ch. 9 (Result): `Err` carries the reason, so the dock panel and the
// arena door can say what is missing instead of only "no".
pub fn may_enter(
    outline: &Outline,
    progress: &Progress,
    visitor: Visitor,
    place: &Place,
) -> Result<(), Barred> {
    judge(outline, progress, visitor, place, |place| {
        map_of(place).is_some()
    })
}

/// [`may_enter`], with the question "is there a map for this place?"
/// passed in, so the tests can also judge a place without a map (none
/// is missing since the generic island of M4 Task 17).
// Book ch. 13 (closures): `impl Fn(&Place) -> bool` accepts any function
// or closure with that shape; `may_enter` passes one that asks `map_of`.
fn judge(
    outline: &Outline,
    progress: &Progress,
    visitor: Visitor,
    place: &Place,
    has_map: impl Fn(&Place) -> bool,
) -> Result<(), Barred> {
    // Book ch. 6 (enums and match): each place has its own rule, and the
    // compiler makes sure no kind of place is forgotten.
    match place {
        Place::Plaza => Ok(()),
        Place::Island(key) => {
            enter_island(outline, progress, visitor, key, has_map(place)).map(|_| ())
        }
        Place::Arena(key) => {
            // Book ch. 9 (the `?` operator): a refusal for the island is
            // also the arena's, returned as it is.
            let island = enter_island(
                outline,
                progress,
                visitor,
                key,
                has_map(&Place::Island(key.clone())),
            )?;
            if !has_map(place) {
                return Err(Barred::NoMap);
            }
            enter_arena(outline, progress, island)
        }
    }
}

/// The island rule of [`may_enter`]; gives back the island's outline for
/// the arena rule.
fn enter_island<'a>(
    outline: &'a Outline,
    progress: &Progress,
    visitor: Visitor,
    key: &IslandRef,
    has_map: bool,
) -> Result<&'a IslandOutline, Barred> {
    // Book ch. 6 (`let ... else`): bind the island, or leave with the
    // reason when the outline has none by that key.
    let Some(island) = find_island(outline, key) else {
        return Err(Barred::UnknownIsland);
    };
    if !has_map {
        return Err(Barred::NoMap);
    }
    if visitor == Visitor::Guest && !guest_may_play(outline, key) {
        return Err(Barred::SignInToPlay);
    }
    if !open_islands(outline, progress).contains(key) {
        return Err(Barred::Locked(why_locked(outline, progress, island)));
    }
    Ok(island)
}

/// The arena rule of [`may_enter`]: some boss of `island` can be fought
/// now, or was beaten (to fight it again).
fn enter_arena(
    outline: &Outline,
    progress: &Progress,
    island: &IslandOutline,
) -> Result<(), Barred> {
    // Book ch. 13 (iterators): `any` stops at the first boss that opens
    // the door.
    let open = island.bosses.iter().any(|boss| {
        progress.bosses.contains(&boss.id) || boss_available(outline, progress, &boss.id).is_ok()
    });
    if open {
        return Ok(());
    }
    // The first boss in content order is the one that opens the door, so
    // the sign speaks for it alone. An island without bosses (content
    // imported without the quiz) has nothing to fight at all.
    let Some(first) = island.bosses.first() else {
        return Err(Barred::Locked(Missing::UnknownBoss));
    };
    // Book ch. 8 (vectors) and ch. 13 (closures, iterator adapters):
    // `filter` keeps the first boss's masters not done yet, in content
    // order; `dedup_masters` collects them into a `Vec`, each once.
    let left = dedup_masters(
        first
            .requires
            .iter()
            .filter(|master| !master_done(outline, progress, master)),
    );
    if !left.is_empty() {
        return Err(Barred::Locked(Missing::Masters(left)));
    }
    // No master is missing, so the first boss waits on a boss of another
    // island; its own reason says which.
    let missing = boss_available(outline, progress, &first.id)
        .err()
        .unwrap_or(Missing::UnknownBoss);
    Err(Barred::Locked(missing))
}

/// What keeps `island` closed: the island before it in its track is
/// itself closed, or some of its bosses are not beaten yet.
fn why_locked(outline: &Outline, progress: &Progress, island: &IslandOutline) -> Missing {
    let before = outline
        .tracks
        .iter()
        .filter(|track| track.track == island.island.track())
        .flat_map(|track| &track.islands)
        .filter(|other| other.order < island.order)
        .max_by_key(|other| other.order);
    let Some(before) = before else {
        // The first island is always open; kept total for safety.
        return Missing::IslandLocked(island.island.clone());
    };
    if !open_islands(outline, progress).contains(&before.island) {
        return Missing::IslandLocked(before.island.clone());
    }
    let bosses: Vec<BossId> = before
        .bosses
        .iter()
        .filter(|boss| !progress.bosses.contains(&boss.id))
        .map(|boss| boss.id.clone())
        .collect();
    if bosses.is_empty() {
        // The island before has no bosses (no quiz): nothing to beat.
        Missing::IslandLocked(island.island.clone())
    } else {
        Missing::Bosses(bosses)
    }
}

/// The boss the arena of `island` starts now: the first one not beaten, in
/// content order; when all are beaten, the last one, fought again. `None`
/// for an island not in the outline, or one without bosses.
pub fn next_boss(outline: &Outline, progress: &Progress, island: &IslandRef) -> Option<BossId> {
    let bosses = &find_island(outline, island)?.bosses;
    bosses
        .iter()
        .find(|boss| !progress.bosses.contains(&boss.id))
        .or(bosses.last())
        .map(|boss| boss.id.clone())
}

/// The island `key` of the outline.
fn find_island<'a>(outline: &'a Outline, key: &IslandRef) -> Option<&'a IslandOutline> {
    outline
        .tracks
        .iter()
        .flat_map(|track| &track.islands)
        .find(|island| &island.island == key)
}

/// The masters of `masters`, each once, in the order they first come.
fn dedup_masters<'a>(masters: impl Iterator<Item = &'a MasterId>) -> Vec<MasterId> {
    let mut left: Vec<MasterId> = Vec::new();
    for master in masters {
        if !left.contains(master) {
            left.push(master.clone());
        }
    }
    left
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lesson::{BossOutline, MasterOutline, TrackOutline};
    use crate::progress::ChapterProgress;

    fn m(id: &str) -> MasterId {
        MasterId::new(id).unwrap()
    }

    fn b(id: &str) -> BossId {
        BossId::new(id).unwrap()
    }

    fn isl(key: &str) -> IslandRef {
        IslandRef::try_from(key.to_string()).unwrap()
    }

    fn master(id: &str, required: u8) -> MasterOutline {
        MasterOutline {
            id: m(id),
            title: id.to_string(),
            track_titles: Default::default(),
            npc: id.to_string(),
            npc_look: None,
            required_chapters: required,
            has_extra: false,
            techniques: Vec::new(),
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

    fn track(track: Track, islands: Vec<IslandOutline>) -> TrackOutline {
        TrackOutline {
            track,
            name: format!("{track:?}"),
            islands,
        }
    }

    /// A small outline shaped like the real one: the core (Networking,
    /// then Algorithms), Java (JVM with its two bosses, the second after
    /// the first, then Spring) and Rust (Fundamentals, then Ownership).
    fn outline() -> Outline {
        Outline {
            version: 1,
            tracks: vec![
                track(
                    Track::Core,
                    vec![
                        island(
                            "core/networking",
                            1,
                            vec![master("rtt", 1), master("dns", 1)],
                            vec![boss("net-boss", &["rtt", "dns"], &[])],
                        ),
                        island(
                            "core/algorithms",
                            2,
                            vec![master("sorting", 1)],
                            vec![boss("algo-boss", &["sorting"], &[])],
                        ),
                    ],
                ),
                track(
                    Track::Java,
                    vec![
                        island(
                            "java/jvm",
                            1,
                            vec![master("gc", 2), master("jit", 1), master("heap", 1)],
                            vec![
                                boss("jvm-golem", &["gc", "jit"], &[]),
                                boss("jvm-titan", &["gc", "heap"], &["jvm-golem"]),
                            ],
                        ),
                        island(
                            "java/spring",
                            2,
                            vec![master("beans", 1)],
                            vec![boss("spring-boss", &["beans"], &[])],
                        ),
                    ],
                ),
                track(
                    Track::Rust,
                    vec![
                        island(
                            "rust/fundamentals",
                            1,
                            vec![master("borrow", 1)],
                            vec![boss("rust-boss", &["borrow"], &[])],
                        ),
                        island(
                            "rust/ownership",
                            2,
                            vec![master("lifetimes", 1)],
                            vec![boss("own-boss", &["lifetimes"], &[])],
                        ),
                    ],
                ),
            ],
        }
    }

    /// A progress with these masters done (every required chapter) and
    /// these bosses beaten.
    fn progress(masters_done: &[&str], bosses: &[&str]) -> Progress {
        let outline = outline();
        let required = |id: &str| {
            outline
                .tracks
                .iter()
                .flat_map(|track| &track.islands)
                .flat_map(|island| &island.masters)
                .find(|master| master.id.as_str() == id)
                .map_or(1, |master| master.required_chapters)
        };
        Progress {
            chapters: masters_done
                .iter()
                .map(|&id| {
                    (
                        m(id),
                        ChapterProgress {
                            required_done: required(id),
                            extra_done: false,
                        },
                    )
                })
                .collect(),
            bosses: bosses.iter().map(|id| b(id)).collect(),
        }
    }

    /// Every place has a map, whatever `map_of` says: the rules alone.
    fn every_map(_: &Place) -> bool {
        true
    }

    #[test]
    fn plaza_always_enterable() {
        let full = progress(&["rtt", "dns", "gc", "jit"], &["net-boss", "jvm-golem"]);
        for visitor in [Visitor::Guest, Visitor::Account] {
            for progress in [Progress::default(), full.clone()] {
                assert_eq!(
                    may_enter(&outline(), &progress, visitor, &Place::Plaza),
                    Ok(()),
                    "{visitor:?}"
                );
            }
        }
        assert_eq!(map_of(&Place::Plaza), Some(PLAZA));
    }

    /// The first island of each track is open to everyone from the start.
    #[test]
    fn first_island_of_each_track_enterable() {
        let start = Progress::default();
        for key in ["core/networking", "java/jvm", "rust/fundamentals"] {
            for visitor in [Visitor::Guest, Visitor::Account] {
                assert_eq!(
                    judge(
                        &outline(),
                        &start,
                        visitor,
                        &Place::Island(isl(key)),
                        every_map
                    ),
                    Ok(()),
                    "{key} {visitor:?}"
                );
            }
        }
        assert_eq!(
            may_enter(
                &outline(),
                &start,
                Visitor::Guest,
                &Place::Island(isl("java/jvm"))
            ),
            Ok(())
        );
        assert_eq!(map_of(&Place::Island(isl("java/jvm"))), Some(ISLAND_JVM));
        assert_eq!(map_of(&Place::Arena(isl("java/jvm"))), Some(ARENA_JVM));
    }

    // Book ch. 11 (table-driven tests): one row per case, with the bosses
    // beaten, the island, and what `judge` must answer; the message names
    // the failing row.
    #[test]
    fn locked_island_reports_missing_boss() {
        let cases: [(&[&str], &str, Result<(), Barred>); 5] = [
            (
                &[],
                "java/spring",
                Err(Barred::Locked(Missing::Bosses(vec![
                    b("jvm-golem"),
                    b("jvm-titan"),
                ]))),
            ),
            (
                &["jvm-golem"],
                "java/spring",
                Err(Barred::Locked(Missing::Bosses(vec![b("jvm-titan")]))),
            ),
            (&["jvm-golem", "jvm-titan"], "java/spring", Ok(())),
            (
                &[],
                "core/algorithms",
                Err(Barred::Locked(Missing::Bosses(vec![b("net-boss")]))),
            ),
            (&["net-boss"], "core/algorithms", Ok(())),
        ];
        for (bosses, key, expected) in cases {
            assert_eq!(
                judge(
                    &outline(),
                    &progress(&[], bosses),
                    Visitor::Account,
                    &Place::Island(isl(key)),
                    every_map,
                ),
                expected,
                "{key} with {bosses:?}"
            );
        }
    }

    /// A guest sails only to the first islands; a later one says "Sign
    /// in", even when the guest's receipts opened it.
    #[test]
    fn guest_only_first_islands() {
        let none = Progress::default();
        let all = progress(&[], &["net-boss", "jvm-golem", "jvm-titan", "rust-boss"]);
        let cases = [
            ("core/networking", &none, Ok(())),
            ("java/jvm", &none, Ok(())),
            ("rust/fundamentals", &none, Ok(())),
            ("core/algorithms", &none, Err(Barred::SignInToPlay)),
            ("java/spring", &none, Err(Barred::SignInToPlay)),
            ("java/spring", &all, Err(Barred::SignInToPlay)),
            ("rust/ownership", &all, Err(Barred::SignInToPlay)),
        ];
        for (key, progress, expected) in cases {
            assert_eq!(
                judge(
                    &outline(),
                    progress,
                    Visitor::Guest,
                    &Place::Island(isl(key)),
                    every_map
                ),
                expected,
                "{key}"
            );
            // The arena of an island a guest may not enter is barred the
            // same way.
            if expected.is_err() {
                assert_eq!(
                    judge(
                        &outline(),
                        progress,
                        Visitor::Guest,
                        &Place::Arena(isl(key)),
                        every_map
                    ),
                    expected,
                    "arena of {key}"
                );
            }
        }
        // An account with the same progress goes.
        assert_eq!(
            judge(
                &outline(),
                &all,
                Visitor::Account,
                &Place::Island(isl("java/spring")),
                every_map
            ),
            Ok(())
        );
    }

    /// JVM keeps its own maps; every other island of the outline is
    /// played on the generic island and arena (M4 Task 17), so the first
    /// islands of the core and of Rust are open to a guest now.
    #[test]
    fn generic_map_for_every_other_island() {
        assert_eq!(map_of(&Place::Island(isl("java/jvm"))), Some(ISLAND_JVM));
        assert_eq!(map_of(&Place::Arena(isl("java/jvm"))), Some(ARENA_JVM));
        for key in [
            "core/networking",
            "core/algorithms",
            "java/spring",
            "rust/fundamentals",
            "rust/ownership",
        ] {
            assert_eq!(
                map_of(&Place::Island(isl(key))),
                Some(ISLAND_GENERIC),
                "{key}"
            );
            assert_eq!(
                map_of(&Place::Arena(isl(key))),
                Some(ARENA_GENERIC),
                "{key}"
            );
        }
        let start = Progress::default();
        for key in ["core/networking", "rust/fundamentals"] {
            assert_eq!(
                may_enter(&outline(), &start, Visitor::Guest, &Place::Island(isl(key))),
                Ok(()),
                "{key}"
            );
        }
        // Not in the outline: still unknown, whatever the map table says.
        assert_eq!(
            may_enter(
                &outline(),
                &start,
                Visitor::Account,
                &Place::Island(isl("go/basics"))
            ),
            Err(Barred::UnknownIsland)
        );
        assert_eq!(
            may_enter(
                &outline(),
                &start,
                Visitor::Account,
                &Place::Arena(isl("go/basics"))
            ),
            Err(Barred::UnknownIsland)
        );
    }

    /// The rule for a build without a map for an island (as before M4
    /// Task 17, when only JVM had one): `NoMap` for everyone, before any
    /// lock; an island not in the outline is `UnknownIsland`, before that.
    #[test]
    fn island_without_map_is_no_map() {
        let only_jvm = |place: &Place| match place {
            Place::Plaza => true,
            Place::Island(island) | Place::Arena(island) => island == &isl("java/jvm"),
        };
        let start = Progress::default();
        let cases = [
            ("core/networking", Visitor::Account, Err(Barred::NoMap)),
            ("rust/fundamentals", Visitor::Guest, Err(Barred::NoMap)),
            // Locked and not for guests either, but there is no map at all.
            ("java/spring", Visitor::Guest, Err(Barred::NoMap)),
            ("java/spring", Visitor::Account, Err(Barred::NoMap)),
            ("go/basics", Visitor::Account, Err(Barred::UnknownIsland)),
            ("java/jvm", Visitor::Account, Ok(())),
        ];
        for (key, visitor, expected) in cases {
            assert_eq!(
                judge(
                    &outline(),
                    &start,
                    visitor,
                    &Place::Island(isl(key)),
                    only_jvm
                ),
                expected,
                "{key} {visitor:?}"
            );
        }
        assert_eq!(
            judge(
                &outline(),
                &start,
                Visitor::Account,
                &Place::Arena(isl("core/networking")),
                only_jvm
            ),
            Err(Barred::NoMap)
        );
    }

    #[test]
    fn arena_needs_an_available_or_beaten_boss() {
        let jvm = Place::Arena(isl("java/jvm"));
        let cases: [(&[&str], &[&str], bool); 6] = [
            (&[], &[], false),
            (&["gc"], &[], false),
            // The first boss is available.
            (&["gc", "jit"], &[], true),
            // The second boss needs the first beaten, and its masters.
            (&["gc", "heap"], &[], false),
            // Beaten bosses keep the door open, to fight them again.
            (&[], &["jvm-golem"], true),
            (&[], &["jvm-golem", "jvm-titan"], true),
        ];
        for (masters, bosses, open) in cases {
            for visitor in [Visitor::Guest, Visitor::Account] {
                assert_eq!(
                    may_enter(&outline(), &progress(masters, bosses), visitor, &jvm).is_ok(),
                    open,
                    "{masters:?} {bosses:?} {visitor:?}"
                );
            }
        }
    }

    /// The shut door says which masters of the first boss (the one that
    /// opens it) are left, each once, in content order; a locked island's
    /// arena says what the island says.
    #[test]
    fn arena_reports_masters_left() {
        let jvm = Place::Arena(isl("java/jvm"));
        // `heap` is only for the second boss, so the sign never counts it.
        let cases: [(&[&str], Vec<MasterId>); 3] = [
            (&[], vec![m("gc"), m("jit")]),
            (&["gc"], vec![m("jit")]),
            (&["gc", "heap"], vec![m("jit")]),
        ];
        for (masters, left) in cases {
            assert_eq!(
                may_enter(&outline(), &progress(masters, &[]), Visitor::Account, &jvm),
                Err(Barred::Locked(Missing::Masters(left.clone()))),
                "{masters:?}"
            );
        }
        assert_eq!(
            judge(
                &outline(),
                &progress(&["beans"], &[]),
                Visitor::Account,
                &Place::Arena(isl("java/spring")),
                every_map,
            ),
            Err(Barred::Locked(Missing::Bosses(vec![
                b("jvm-golem"),
                b("jvm-titan"),
            ])))
        );
    }

    /// JVM with two bosses that share no master: the first needs `gc` and
    /// `jit`, the second only `heap`.
    fn outline_with_separate_bosses() -> Outline {
        let mut outline = outline();
        for island in outline.tracks.iter_mut().flat_map(|t| &mut t.islands) {
            if island.island == isl("java/jvm") {
                island.bosses[1].requires = vec![m("heap")];
            }
        }
        outline
    }

    // Book ch. 11 (tests): the sign counts what opens the door, which is
    // the first boss alone; the second boss's masters are not on it.
    #[test]
    fn arena_sign_counts_only_the_first_boss() {
        let jvm = Place::Arena(isl("java/jvm"));
        assert_eq!(
            may_enter(
                &outline_with_separate_bosses(),
                &Progress::default(),
                Visitor::Account,
                &jvm
            ),
            Err(Barred::Locked(Missing::Masters(vec![m("gc"), m("jit")])))
        );
    }

    #[test]
    fn arena_sign_drops_the_first_boss_masters_done() {
        let jvm = Place::Arena(isl("java/jvm"));
        let cases: [(&[&str], Vec<MasterId>); 3] = [
            (&["gc"], vec![m("jit")]),
            (&["jit"], vec![m("gc")]),
            // A master of the second boss done changes nothing on the sign.
            (&["heap"], vec![m("gc"), m("jit")]),
        ];
        for (masters, left) in cases {
            assert_eq!(
                may_enter(
                    &outline_with_separate_bosses(),
                    &progress(masters, &[]),
                    Visitor::Account,
                    &jvm
                ),
                Err(Barred::Locked(Missing::Masters(left.clone()))),
                "{masters:?}"
            );
        }
    }

    #[test]
    fn next_boss_in_content_order_then_last() {
        let jvm = isl("java/jvm");
        let cases: [(&[&str], Option<BossId>); 4] = [
            (&[], Some(b("jvm-golem"))),
            (&["jvm-golem"], Some(b("jvm-titan"))),
            // Out of order (a receipt for the second only): the first.
            (&["jvm-titan"], Some(b("jvm-golem"))),
            // All beaten: the last, fought again.
            (&["jvm-golem", "jvm-titan"], Some(b("jvm-titan"))),
        ];
        for (bosses, expected) in cases {
            assert_eq!(
                next_boss(&outline(), &progress(&[], bosses), &jvm),
                expected,
                "{bosses:?}"
            );
        }
        let start = Progress::default();
        assert_eq!(next_boss(&outline(), &start, &isl("go/basics")), None);
        let mut no_quiz = outline();
        for track in &mut no_quiz.tracks {
            for island in &mut track.islands {
                island.bosses.clear();
            }
        }
        assert_eq!(next_boss(&no_quiz, &start, &jvm), None);
    }

    #[test]
    fn only_a_language_island_sets_the_track() {
        // Open question 13: the last language archipelago sailed to is
        // the account's track; the core, the plaza and an arena are not.
        let cases = [
            (Place::Island(isl("java/jvm")), Some(Track::Java)),
            (Place::Island(isl("rust/fundamentals")), Some(Track::Rust)),
            (Place::Island(isl("core/networking")), None),
            (Place::Plaza, None),
            (Place::Arena(isl("java/jvm")), None),
        ];
        for (place, track) in cases {
            assert_eq!(track_set_by(&place), track, "{place:?}");
        }
    }

    #[test]
    fn place_wire_format() {
        let cases = [
            (Place::Plaza, r#""plaza""#),
            (Place::Island(isl("java/jvm")), r#"{"island":"java/jvm"}"#),
            (Place::Arena(isl("java/jvm")), r#"{"arena":"java/jvm"}"#),
        ];
        for (place, wire) in cases {
            assert_eq!(serde_json::to_string(&place).unwrap(), wire);
            assert_eq!(serde_json::from_str::<Place>(wire).unwrap(), place);
        }
    }

    #[test]
    fn barred_wire_format() {
        let cases = [
            (
                Barred::Locked(Missing::Masters(vec![m("jit")])),
                r#"{"locked":{"masters":["jit"]}}"#,
            ),
            (Barred::SignInToPlay, r#""sign_in_to_play""#),
            (Barred::NoMap, r#""no_map""#),
            (Barred::UnknownIsland, r#""unknown_island""#),
        ];
        for (barred, wire) in cases {
            assert_eq!(serde_json::to_string(&barred).unwrap(), wire);
            assert_eq!(serde_json::from_str::<Barred>(wire).unwrap(), barred);
        }
    }
}
