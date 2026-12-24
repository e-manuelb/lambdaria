//! The boss arena of an island (M4 Task 14, spec 6.4 and 11).
//!
//! The island's arena door wears a plate: shut, with the masters still to
//! finish, or open. Inside, the next boss stands on the dais, sockets on
//! the dais step count the island's bosses, and stepping on the floor mark
//! starts the fight. This module decides all of that from the outline and
//! the player's progress; the server judges the door and the fight again
//! (`may_enter`, `StartBoss`), so what the client works out here is only
//! what it shows.
//!
//! Pure logic, no browser APIs, like `door.rs` and `masters.rs`: the scene
//! (`scene.rs`) and the app (`app.rs`) call it, so the tests need neither a
//! canvas nor a clock.

use lambdaria_shared::content::{BossId, IslandRef};
use lambdaria_shared::lesson::Outline;
use lambdaria_shared::map::{Map, TilePos};
use lambdaria_shared::progress::{Missing, Progress};
use lambdaria_shared::world::{self, Barred, Place, Visitor};

use crate::i18n::{Arg, Lang, t, t_args};

/// What the plate over an island's arena door says.
// Book ch. 6 (enums with data): a shut door carries how many masters are
// left, and a door barred for another reason carries that reason, so the
// plate's `match` has what it needs in each arm.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DoorState {
    /// The door opens: "Enter the arena".
    Open,
    /// Masters to finish before any boss can be fought.
    Shut { masters_left: usize },
    /// Shut for another reason (sign in, no map, another boss first).
    Barred(Barred),
}

impl DoorState {
    /// The door of `island`'s arena for `visitor`, by the same rule the
    /// server applies when the player walks through it
    /// (`world::may_enter`).
    pub fn of(
        outline: &Outline,
        progress: &Progress,
        visitor: Visitor,
        island: &IslandRef,
    ) -> Self {
        let arena = Place::Arena(island.clone());
        // Book ch. 6 (match on `Result`): the `Err` arm looks one level
        // into the reason, to count the masters a shut door is waiting for.
        match world::may_enter(outline, progress, visitor, &arena) {
            Ok(()) => DoorState::Open,
            Err(Barred::Locked(Missing::Masters(masters))) => DoorState::Shut {
                masters_left: masters.len(),
            },
            Err(other) => DoorState::Barred(other),
        }
    }

    /// The plate's text.
    pub fn label(&self, lang: Lang, outline: Option<&Outline>) -> String {
        match self {
            DoorState::Open => t(lang, "arena-door-open"),
            DoorState::Shut { masters_left } => masters_text(lang, *masters_left),
            DoorState::Barred(reason) => refused_text(lang, outline, reason),
        }
    }

    pub fn is_open(&self) -> bool {
        matches!(self, DoorState::Open)
    }
}

/// "3 masters to go".
fn masters_text(lang: Lang, count: usize) -> String {
    let count = i64::try_from(count).unwrap_or(i64::MAX);
    t_args(lang, "boss-missing-masters", &[("count", Arg::Num(count))])
}

/// The notice for a `ServerMsg::DoorRefused`: why the server kept the door
/// shut, in the player's language.
pub fn refused_text(lang: Lang, outline: Option<&Outline>, reason: &Barred) -> String {
    // The name of a boss from the outline, or its id when the outline is
    // not loaded.
    let boss_name = |id: &BossId| {
        outline
            .and_then(|o| {
                o.tracks
                    .iter()
                    .flat_map(|track| &track.islands)
                    .flat_map(|island| &island.bosses)
                    .find(|boss| &boss.id == id)
                    .map(|boss| boss.name.clone())
            })
            .unwrap_or_else(|| id.to_string())
    };
    match reason {
        Barred::Locked(Missing::Masters(masters)) => masters_text(lang, masters.len()),
        Barred::Locked(Missing::Bosses(bosses)) => match bosses.first() {
            Some(boss) => t_args(
                lang,
                "boss-missing-boss",
                &[("boss", Arg::Text(&boss_name(boss)))],
            ),
            None => t(lang, "dock-refused-locked"),
        },
        Barred::Locked(Missing::IslandLocked(_) | Missing::UnknownBoss) => {
            t(lang, "dock-refused-locked")
        }
        Barred::SignInToPlay => t(lang, "dock-guest-locked"),
        Barred::NoMap => t(lang, "dock-refused-no-map"),
        Barred::UnknownIsland => t(lang, "dock-refused-unknown"),
    }
}

/// One socket on the dais step: one per boss of the island.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Socket {
    /// Green, with a check.
    Beaten,
    /// Gold: the boss standing on the dais now.
    Current,
    /// Dark: a boss still to come.
    Next,
}

/// The dais of an island's arena: the boss standing on it and the sockets.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Dais {
    pub boss: BossId,
    /// The boss's name from the outline, in the player's language.
    pub name: String,
    /// 1-based place of `boss` among the island's bosses.
    pub step: usize,
    pub total: usize,
    pub sockets: Vec<Socket>,
    /// Every boss is beaten: the last one stays, to be fought again.
    pub all_beaten: bool,
}

impl Dais {
    /// The line under the name on the arena's sign: "Boss 1 of 2" or
    /// "All 2 bosses beaten".
    pub fn step_text(&self, lang: Lang) -> String {
        let total = i64::try_from(self.total).unwrap_or(i64::MAX);
        if self.all_beaten {
            t_args(lang, "arena-all-beaten", &[("total", Arg::Num(total))])
        } else {
            let n = i64::try_from(self.step).unwrap_or(i64::MAX);
            t_args(
                lang,
                "arena-boss-step",
                &[("n", Arg::Num(n)), ("total", Arg::Num(total))],
            )
        }
    }

    /// The sign's hint: step on the mark to fight, or to fight again.
    pub fn hint(&self, lang: Lang) -> String {
        if self.all_beaten {
            t(lang, "arena-mark-again")
        } else {
            t(lang, "arena-mark-hint")
        }
    }
}

/// The dais of `island`'s arena: the next boss (`world::next_boss`, the
/// same rule the server uses for `StartBoss`) and a socket per boss.
/// `None` for an island not in the outline or without bosses.
pub fn dais(outline: &Outline, progress: &Progress, island: &IslandRef) -> Option<Dais> {
    let found = outline
        .tracks
        .iter()
        .flat_map(|track| &track.islands)
        .find(|candidate| &candidate.island == island)?;
    let boss = world::next_boss(outline, progress, island)?;
    let current = found.bosses.iter().position(|b| b.id == boss)?;
    // Book ch. 13 (iterators and closures): `map` turns each boss into its
    // socket; the closure reads `progress` and `current` from around it.
    let sockets: Vec<Socket> = found
        .bosses
        .iter()
        .enumerate()
        .map(|(i, b)| {
            if progress.bosses.contains(&b.id) {
                Socket::Beaten
            } else if i == current {
                Socket::Current
            } else {
                Socket::Next
            }
        })
        .collect();
    Some(Dais {
        name: found.bosses[current].name.clone(),
        boss,
        step: current + 1,
        total: sockets.len(),
        all_beaten: sockets.iter().all(|s| *s == Socket::Beaten),
        sockets,
    })
}

/// Where a click or tap on `tile` walks to, when it is the arena's floor
/// mark or the dais behind it: the mark. The dais is solid, so a click on
/// the boss means "go and fight it".
pub fn mark_target(map: &Map, tile: TilePos) -> Option<TilePos> {
    let mark = map.fight_mark()?;
    let on_dais = map.boss_dais().is_some_and(|d| {
        (d.origin.x..d.origin.x + d.width).contains(&tile.x)
            && (d.origin.y..d.origin.y + d.depth).contains(&tile.y)
    });
    (tile == mark || on_dais).then_some(mark)
}

/// Watches the player's feet for the floor mark: it fires once when the
/// player comes to a stop on the mark, and again only after stepping off.
/// It starts disarmed, so a player who loads the page standing on the mark
/// does not start a fight before moving.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct MarkWatch {
    armed: bool,
}

impl MarkWatch {
    /// The boss to start, if the player standing (not walking) at `at` has
    /// just stepped on the mark of `map`, with `dais` on the dais.
    pub fn step(
        &mut self,
        map: &Map,
        at: TilePos,
        walking: bool,
        dais: Option<&Dais>,
    ) -> Option<BossId> {
        let mark = map.fight_mark()?;
        if at != mark {
            self.armed = true;
            return None;
        }
        if walking || !self.armed {
            return None;
        }
        self.armed = false;
        dais.map(|d| d.boss.clone())
    }
}

/// Where a battle was opened from, which decides where its "Back" goes.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum BattleFrom {
    /// The study catalog's boss entry (M3): "Back" returns to the catalog.
    #[default]
    Catalog,
    /// The arena's floor mark: "Back" returns to the arena.
    Mark,
}

/// Where the battle screen's "Back" leads.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Back {
    /// Close the battle and show the world, the arena around the player.
    Arena,
    /// Close the battle and open the study catalog.
    Catalog,
}

impl BattleFrom {
    pub fn back(self) -> Back {
        match self {
            BattleFrom::Catalog => Back::Catalog,
            BattleFrom::Mark => Back::Arena,
        }
    }
}

#[cfg(test)]
mod tests {
    use lambdaria_shared::content::{MasterId, Track};
    use lambdaria_shared::lesson::{BossOutline, IslandOutline, MasterOutline, TrackOutline};
    use lambdaria_shared::map::{ARENA_JVM, maps};
    use lambdaria_shared::progress::ChapterProgress;

    use super::*;

    fn master(id: &str) -> MasterId {
        MasterId::new(id).unwrap()
    }

    fn boss(id: &str) -> BossId {
        BossId::new(id).unwrap()
    }

    fn jvm() -> IslandRef {
        IslandRef::new(Track::Java, "jvm").unwrap()
    }

    fn arena() -> &'static Map {
        maps().get(ARENA_JVM).unwrap()
    }

    /// The JVM island with two masters and two bosses: the golem needs
    /// both masters, the null pointer needs the golem.
    fn outline() -> Outline {
        let m = |id: &str| MasterOutline {
            id: master(id),
            title: id.to_string(),
            track_titles: Default::default(),
            npc: id.to_string(),
            npc_look: None,
            required_chapters: 1,
            has_extra: false,
            techniques: Vec::new(),
        };
        Outline {
            version: 1,
            tracks: vec![TrackOutline {
                track: Track::Java,
                name: "Java".to_string(),
                islands: vec![IslandOutline {
                    island: jvm(),
                    order: 1,
                    name: "JVM".to_string(),
                    intro: String::new(),
                    masters: vec![m("jvm-one"), m("jvm-two")],
                    bosses: vec![
                        BossOutline {
                            id: boss("jvm-golem"),
                            name: "Golem".to_string(),
                            requires: vec![master("jvm-one"), master("jvm-two")],
                            requires_bosses: Vec::new(),
                        },
                        BossOutline {
                            id: boss("jvm-null-pointer"),
                            name: "Null Pointer".to_string(),
                            requires: vec![master("jvm-one"), master("jvm-two")],
                            requires_bosses: vec![boss("jvm-golem")],
                        },
                    ],
                }],
            }],
        }
    }

    fn masters_done(ids: &[&str]) -> Progress {
        let mut progress = Progress::default();
        for id in ids {
            progress.chapters.insert(
                master(id),
                ChapterProgress {
                    required_done: 1,
                    extra_done: false,
                },
            );
        }
        progress
    }

    #[test]
    fn door_state_from_rule() {
        let outline = outline();
        // No master done: shut, two left.
        let none = Progress::default();
        let door = DoorState::of(&outline, &none, Visitor::Guest, &jvm());
        assert_eq!(door, DoorState::Shut { masters_left: 2 });
        assert!(!door.is_open());
        assert_eq!(door.label(Lang::En, Some(&outline)), "2 masters to go");
        assert_eq!(door.label(Lang::Pt, Some(&outline)), "Faltam 2 mestres");
        // One done: one left.
        let one = masters_done(&["jvm-one"]);
        let door = DoorState::of(&outline, &one, Visitor::Account, &jvm());
        assert_eq!(door, DoorState::Shut { masters_left: 1 });
        assert_eq!(door.label(Lang::En, None), "1 master to go");
        // Both done: open.
        let both = masters_done(&["jvm-one", "jvm-two"]);
        let door = DoorState::of(&outline, &both, Visitor::Guest, &jvm());
        assert_eq!(door, DoorState::Open);
        assert_eq!(door.label(Lang::En, None), "Enter the arena");
        assert_eq!(door.label(Lang::Pt, None), "Entrar na arena");
        // An island not in the outline: barred, with that reason.
        let nowhere = IslandRef::new(Track::Java, "nowhere").unwrap();
        let door = DoorState::of(&outline, &both, Visitor::Account, &nowhere);
        assert_eq!(door, DoorState::Barred(Barred::UnknownIsland));
    }

    #[test]
    fn door_refused_shows_reason() {
        let outline = outline();
        let masters = Barred::Locked(Missing::Masters(vec![master("jvm-two")]));
        assert_eq!(
            refused_text(Lang::En, Some(&outline), &masters),
            "1 master to go"
        );
        assert_eq!(
            refused_text(Lang::Pt, Some(&outline), &masters),
            "Falta 1 mestre"
        );
        let bosses = Barred::Locked(Missing::Bosses(vec![boss("jvm-golem")]));
        assert_eq!(
            refused_text(Lang::En, Some(&outline), &bosses),
            "Beat the boss Golem first"
        );
        assert_eq!(
            refused_text(Lang::En, Some(&outline), &Barred::SignInToPlay),
            "Sign in with GitHub"
        );
        assert_eq!(
            refused_text(Lang::En, None, &Barred::NoMap),
            "This island is not ready for visitors yet."
        );
        assert_eq!(
            refused_text(Lang::En, None, &Barred::UnknownIsland),
            "There is no such island."
        );
        // Never the old generic "the door didn't open".
        let generic = t(Lang::En, "door-rejected");
        assert_ne!(refused_text(Lang::En, None, &masters), generic);
    }

    #[test]
    fn dais_shows_next_boss() {
        let outline = outline();
        let ready = masters_done(&["jvm-one", "jvm-two"]);
        let d = dais(&outline, &ready, &jvm()).unwrap();
        assert_eq!(d.boss, boss("jvm-golem"));
        assert_eq!(d.name, "Golem");
        assert_eq!((d.step, d.total), (1, 2));
        assert_eq!(d.sockets, [Socket::Current, Socket::Next]);
        assert!(!d.all_beaten);
        assert_eq!(d.step_text(Lang::En), "Boss 1 of 2");
        assert_eq!(d.step_text(Lang::Pt), "Chefe 1 de 2");
        assert_eq!(d.hint(Lang::En), "Step on the mark to face the boss");
        // The golem beaten: the null pointer takes the dais.
        let mut after = ready.clone();
        after.bosses.insert(boss("jvm-golem"));
        let d = dais(&outline, &after, &jvm()).unwrap();
        assert_eq!(d.boss, boss("jvm-null-pointer"));
        assert_eq!(d.name, "Null Pointer");
        assert_eq!((d.step, d.total), (2, 2));
        assert_eq!(d.sockets, [Socket::Beaten, Socket::Current]);
        assert_eq!(d.step_text(Lang::En), "Boss 2 of 2");
        // An island not in the outline has no dais.
        let nowhere = IslandRef::new(Track::Java, "nowhere").unwrap();
        assert_eq!(dais(&outline, &after, &nowhere), None);
    }

    #[test]
    fn mark_starts_next_boss() {
        let map = arena();
        let mark = map.fight_mark().unwrap();
        let entry = TilePos { x: 5, y: 7 };
        let d = dais(&outline(), &masters_done(&["jvm-one", "jvm-two"]), &jvm());
        let mut watch = MarkWatch::default();
        // Walking in from the door: nothing.
        assert_eq!(watch.step(map, entry, false, d.as_ref()), None);
        // Passing over the mark while walking: nothing yet.
        assert_eq!(watch.step(map, mark, true, d.as_ref()), None);
        // Stopped on the mark: the next boss, once.
        assert_eq!(
            watch.step(map, mark, false, d.as_ref()),
            Some(boss("jvm-golem"))
        );
        assert_eq!(watch.step(map, mark, false, d.as_ref()), None);
        // Off and back on: again.
        assert_eq!(watch.step(map, entry, false, d.as_ref()), None);
        assert_eq!(
            watch.step(map, mark, false, d.as_ref()),
            Some(boss("jvm-golem"))
        );
        // Loading the page on the mark starts nothing.
        let mut fresh = MarkWatch::default();
        assert_eq!(fresh.step(map, mark, false, d.as_ref()), None);
        // A click on the mark or on the dais walks to the mark; elsewhere,
        // not.
        assert_eq!(mark_target(map, mark), Some(mark));
        let dais_obj = map.boss_dais().unwrap();
        assert_eq!(mark_target(map, dais_obj.origin), Some(mark));
        assert_eq!(mark_target(map, entry), None);
    }

    #[test]
    fn back_returns_to_arena() {
        assert_eq!(BattleFrom::Mark.back(), Back::Arena);
        assert_eq!(BattleFrom::Catalog.back(), Back::Catalog);
        assert_eq!(BattleFrom::default(), BattleFrom::Catalog);
    }

    #[test]
    fn both_beaten_shows_last() {
        let outline = outline();
        let mut done = masters_done(&["jvm-one", "jvm-two"]);
        done.bosses.insert(boss("jvm-golem"));
        done.bosses.insert(boss("jvm-null-pointer"));
        let d = dais(&outline, &done, &jvm()).unwrap();
        assert_eq!(d.boss, boss("jvm-null-pointer"), "the last one stays");
        assert!(d.all_beaten);
        assert_eq!(d.sockets, [Socket::Beaten, Socket::Beaten]);
        assert_eq!(d.step_text(Lang::En), "All 2 bosses beaten");
        assert_eq!(d.step_text(Lang::Pt), "Os 2 chefes vencidos");
        assert_eq!(d.hint(Lang::En), "Step on the mark to fight again");
        assert_eq!(d.hint(Lang::Pt), "Pise na marca para lutar de novo");
        // The door stays open.
        assert!(DoorState::of(&outline, &done, Visitor::Guest, &jvm()).is_open());
    }
}
