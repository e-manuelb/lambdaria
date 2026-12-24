//! The masters standing on an island (M4 Task 13, spec 6.4 and 11).
//!
//! An island map holds master spots with no content id (`npc master …`
//! lines, ADR 019): the k-th spot hosts the island's k-th master in
//! content order. This module pairs them, decides each master's marker
//! ("!", the check, the review "?" or nothing) and what a click or Enter
//! next to one does: walk to the tile in front of the master, then open
//! the master's dialogue.
//!
//! Pure logic, no browser APIs, like `door.rs` and `crossing.rs`: the
//! scene (`scene.rs`) turns clicks and keys into calls here, and time
//! comes in as `now_ms`, so the tests need no clock.

use std::rc::Rc;

use lambdaria_shared::content::{IslandRef, MasterId};
use lambdaria_shared::lesson::Outline;
use lambdaria_shared::map::{Map, NpcFacing, TilePos};
use lambdaria_shared::progress::{self, Progress};
use lambdaria_shared::protocol::Look;

use crate::input::{self, Click};
use crate::ui::npc::portrait_look;

/// The sign over a master's name tag (spec 11, the M4 reference).
// Book ch. 6 (enums): a master shows exactly one of these; a `match` on
// it must say what each one draws.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Marker {
    /// The yellow "!": a lesson to play.
    New,
    /// The green check: every required chapter is done.
    Done,
    /// The blue "?" of M3: the master's spaced review is due.
    Review,
    /// Nothing: no lesson this player may play here.
    None,
}

impl Marker {
    /// The marker of a master that is `done` or not, whose review is due
    /// or not, on an island the player may play on (`playable`) or not.
    /// The review wins over everything, then the check, then the "!".
    pub fn of(done: bool, review_due: bool, playable: bool) -> Marker {
        if review_due {
            Marker::Review
        } else if done {
            Marker::Done
        } else if playable {
            Marker::New
        } else {
            Marker::None
        }
    }
}

/// One of the island's masters, as the scene draws it: its id, the NPC's
/// name from the content (in the player's language), its look and marker.
#[derive(Debug, Clone, PartialEq)]
pub struct IslandMaster {
    pub id: MasterId,
    pub name: Rc<str>,
    pub look: Look,
    pub marker: Marker,
}

/// The masters of `island`, in content order, with their markers from
/// `progress` and `reviews_due`. A `guest` plays only the first island of
/// each track (`progress::guest_may_play`), and nobody plays on an island
/// that is not open yet: there the masters wear no "!".
pub fn island_masters(
    outline: &Outline,
    island: &IslandRef,
    progress: &Progress,
    reviews_due: &[MasterId],
    guest: bool,
) -> Vec<IslandMaster> {
    let Some(found) = outline
        .tracks
        .iter()
        .flat_map(|track| &track.islands)
        .find(|candidate| &candidate.island == island)
    else {
        return Vec::new();
    };
    // The same rules as the catalog: an island opens when the bosses of
    // the one before it are beaten, and a guest plays only the first one.
    let playable = progress::open_islands(outline, progress).contains(island)
        && (!guest || progress::guest_may_play(outline, island));
    // Book ch. 13 (iterators and closures): `map` turns each master of the
    // outline into what the scene draws; the closure borrows `progress`
    // and `reviews_due` from the function around it.
    found
        .masters
        .iter()
        .map(|master| IslandMaster {
            id: master.id.clone(),
            name: Rc::from(master.npc.as_str()),
            look: portrait_look(master.npc_look.as_ref()),
            marker: Marker::of(
                progress::master_done(outline, progress, &master.id),
                reviews_due.contains(&master.id),
                playable,
            ),
        })
        .collect()
}

/// A master standing on its spot.
#[derive(Debug, Clone, PartialEq)]
pub struct Placed {
    pub master: IslandMaster,
    /// The spot's tile and the way the master faces.
    pub at: TilePos,
    pub facing: NpcFacing,
    /// The tile in front of the master, where a click walks to.
    pub front: TilePos,
}

/// The island's masters on `map`'s spots, and those left without one.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Placement {
    pub placed: Vec<Placed>,
    /// More masters than spots: these stay in the catalog only.
    pub catalog_only: Vec<MasterId>,
}

/// Puts the k-th master of `masters` (content order) on the k-th master
/// spot of `map`.
pub fn place(map: &Map, masters: &[IslandMaster]) -> Placement {
    let spots = map.master_spots();
    // Book ch. 8 (vectors) and ch. 13 (iterators): `zip` walks the masters
    // and the spots side by side and stops at the shorter of the two, so
    // the k-th master lands on the k-th spot and no index can run past the
    // end of either vector. The masters `zip` did not use are the ones
    // after the last spot: `skip` jumps over the placed ones.
    let placed = masters
        .iter()
        .zip(&spots)
        .map(|(master, spot)| Placed {
            master: master.clone(),
            at: spot.at,
            facing: spot.facing,
            // The map loader rejects a master whose front tile is off the
            // map or blocked (ADR 019), so `front` is always there; the
            // spot itself is only a fallback that keeps this total.
            front: spot.front().unwrap_or(spot.at),
        })
        .collect();
    let catalog_only = masters
        .iter()
        .skip(spots.len())
        .map(|master| master.id.clone())
        .collect();
    Placement {
        placed,
        catalog_only,
    }
}

/// The console warning for masters left without a spot on `island`, or
/// `None` when every master has one. Not interface text: only the
/// browser's console shows it, for whoever draws the island's map.
pub fn leftover_warning(island: &IslandRef, catalog_only: &[MasterId]) -> Option<String> {
    if catalog_only.is_empty() {
        return None;
    }
    let ids: Vec<&str> = catalog_only.iter().map(MasterId::as_str).collect();
    Some(format!(
        "island {island}: {} master(s) without a spot on the map, catalog only: {}",
        ids.len(),
        ids.join(", ")
    ))
}

/// The master standing on `tile`, if any.
pub fn master_at(placed: &[Placed], tile: TilePos) -> Option<&Placed> {
    placed.iter().find(|p| p.at == tile)
}

/// A master's dialogue asked for by a click on it, opened once the walk
/// to the tile in front of it is over.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PendingTalk {
    /// The tile in front of the master, where the walk ends.
    pub stand: TilePos,
    pub master: MasterId,
}

/// What a pending dialogue does now.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TalkDue {
    /// Still walking there.
    Wait,
    /// Arrived: open this master's dialogue.
    Open(MasterId),
    /// You are going somewhere else now (another click, a key, the
    /// server's correction): forget it.
    Drop,
}

impl PendingTalk {
    /// The decision, from where your walk ends (`dest`) and when.
    pub fn due(&self, dest: TilePos, walk_end_ms: f64, now_ms: f64) -> TalkDue {
        if dest != self.stand {
            TalkDue::Drop
        } else if now_ms >= walk_end_ms {
            TalkDue::Open(self.master.clone())
        } else {
            TalkDue::Wait
        }
    }
}

/// What a click on a master does.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Talk {
    /// Walk `path` (empty when you already stand on, or head to, the tile
    /// in front), then open the dialogue (`PendingTalk::due`).
    Go {
        path: Vec<TilePos>,
        pending: PendingTalk,
    },
    /// You stand in front of the master already, not walking: open it now.
    Open(MasterId),
    /// The tile in front cannot be reached from here.
    Refuse,
}

/// The click on master `who`: you are on `from` by the server's rule, and
/// stand on or walk to `dest`; `walk_over` says whether that walk is over.
/// The walk is the ADR 038 one to the tile in front (`input::plan_click`),
/// the very path the server plans.
pub fn plan_talk(map: &Map, from: TilePos, dest: TilePos, walk_over: bool, who: &Placed) -> Talk {
    let pending = PendingTalk {
        stand: who.front,
        master: who.master.id.clone(),
    };
    if dest == who.front {
        return if walk_over {
            Talk::Open(pending.master)
        } else {
            // Already heading there: wait for that walk.
            Talk::Go {
                path: Vec::new(),
                pending,
            }
        };
    }
    match input::plan_click(map, from, dest, Some(who.front)) {
        Click::Go(path) => Talk::Go { path, pending },
        // `Stay` here means you are passing over the front tile on a walk
        // elsewhere: the server ignores a move to where you are, so there
        // is no walk that would end in front of the master.
        Click::Stay | Click::Refuse | Click::Sit { .. } => Talk::Refuse,
    }
}

/// The master whose dialogue Enter opens: the one you stand in front of,
/// once your walk there is over.
pub fn talk_on_enter(placed: &[Placed], dest: TilePos, walk_over: bool) -> Option<&Placed> {
    if !walk_over {
        return None;
    }
    placed.iter().find(|p| p.front == dest)
}

#[cfg(test)]
mod tests {
    use lambdaria_shared::content::Track;
    use lambdaria_shared::lesson::{IslandOutline, MasterOutline, TrackOutline};
    use lambdaria_shared::map::{ISLAND_JVM, maps};
    use lambdaria_shared::progress::ChapterProgress;

    use super::*;
    use crate::input::{KeyIntent, world_key_intent};

    fn id(k: usize) -> MasterId {
        MasterId::new(format!("master-{k}")).unwrap()
    }

    /// `n` masters, all with a lesson to play, in content order.
    fn masters(n: usize) -> Vec<IslandMaster> {
        (1..=n)
            .map(|k| IslandMaster {
                id: id(k),
                name: Rc::from(format!("Master {k}")),
                look: portrait_look(None),
                marker: Marker::New,
            })
            .collect()
    }

    fn jvm() -> &'static Map {
        maps().get(ISLAND_JVM).unwrap()
    }

    fn tile(x: u16, y: u16) -> TilePos {
        TilePos { x, y }
    }

    fn jvm_ref() -> IslandRef {
        IslandRef::new(Track::Java, "jvm").unwrap()
    }

    #[test]
    fn masters_fill_spots_in_content_order() {
        let map = jvm();
        let spots = map.master_spots();
        assert_eq!(spots.len(), 14, "the JVM island has 14 master spots");
        let placement = place(map, &masters(14));
        assert_eq!(placement.placed.len(), 14);
        assert!(placement.catalog_only.is_empty());
        for (k, (placed, spot)) in placement.placed.iter().zip(&spots).enumerate() {
            assert_eq!(placed.master.id, id(k + 1), "content order");
            assert_eq!(placed.at, spot.at);
            assert_eq!(Some(placed.front), spot.front());
        }
        // Mestre Nonato, the first master, stands on the first spot
        // (21,23) facing down, so his front tile is (21,24).
        assert_eq!(placement.placed[0].at, tile(21, 23));
        assert_eq!(placement.placed[0].front, tile(21, 24));
        assert_eq!(
            master_at(&placement.placed, tile(21, 23)),
            placement.placed.first()
        );
        assert_eq!(master_at(&placement.placed, tile(21, 24)), None);
        // Fewer masters than spots: the first spots, the rest stay empty.
        let few = place(map, &masters(3));
        assert_eq!(few.placed.len(), 3);
        assert_eq!(few.placed[2].at, spots[2].at);
        assert_eq!(leftover_warning(&jvm_ref(), &few.catalog_only), None);
    }

    #[test]
    fn master_without_spot_is_catalog_only() {
        let placement = place(jvm(), &masters(16));
        assert_eq!(placement.placed.len(), 14);
        assert_eq!(placement.catalog_only, vec![id(15), id(16)]);
        let warning = leftover_warning(&jvm_ref(), &placement.catalog_only).unwrap();
        assert!(warning.contains("java/jvm"), "names the island: {warning}");
        assert!(warning.contains("master-15") && warning.contains("master-16"));
        // A map with no master spot (the plaza) places nobody.
        let plaza = maps().get(lambdaria_shared::map::PLAZA).unwrap();
        assert_eq!(place(plaza, &masters(2)).catalog_only.len(), 2);
    }

    fn outline_master(k: usize, required: u8) -> MasterOutline {
        MasterOutline {
            id: id(k),
            title: format!("Title {k}"),
            track_titles: Default::default(),
            npc: format!("Mestre {k}"),
            npc_look: None,
            required_chapters: required,
            has_extra: false,
            techniques: Vec::new(),
        }
    }

    fn outline() -> Outline {
        let island = |key: &str, order: u16, masters: Vec<MasterOutline>| IslandOutline {
            island: IslandRef::try_from(key.to_string()).unwrap(),
            order,
            name: key.to_string(),
            intro: String::new(),
            masters,
            bosses: Vec::new(),
        };
        Outline {
            version: 1,
            tracks: vec![TrackOutline {
                track: Track::Java,
                name: "Java".to_string(),
                islands: vec![
                    island(
                        "java/jvm",
                        1,
                        vec![
                            outline_master(1, 2),
                            outline_master(2, 1),
                            outline_master(3, 1),
                            outline_master(4, 1),
                        ],
                    ),
                    island("java/spring", 2, vec![outline_master(5, 1)]),
                ],
            }],
        }
    }

    #[test]
    fn marker_new_done_or_review() {
        // The rule: "?" wins, then the check, then "!", else nothing.
        assert_eq!(Marker::of(false, false, true), Marker::New);
        assert_eq!(Marker::of(true, false, true), Marker::Done);
        assert_eq!(Marker::of(true, true, true), Marker::Review);
        assert_eq!(Marker::of(false, true, false), Marker::Review);
        assert_eq!(Marker::of(true, false, false), Marker::Done);
        assert_eq!(Marker::of(false, false, false), Marker::None);

        // From the outline and a progress: master 1 half done ("!"),
        // master 2 done (check), master 3 done with its review due ("?"),
        // master 4 not started ("!").
        let mut progress = Progress::default();
        let mut done = |k: usize, n: u8| {
            progress.chapters.insert(
                id(k),
                ChapterProgress {
                    required_done: n,
                    extra_done: false,
                },
            );
        };
        done(1, 1);
        done(2, 1);
        done(3, 1);
        let reviews = [id(3)];
        let list = island_masters(&outline(), &jvm_ref(), &progress, &reviews, false);
        let marks: Vec<Marker> = list.iter().map(|m| m.marker).collect();
        assert_eq!(
            marks,
            [Marker::New, Marker::Done, Marker::Review, Marker::New]
        );
        assert_eq!(
            &*list[0].name, "Mestre 1",
            "the NPC's name from the content"
        );
        assert_eq!(list[0].id, id(1));
        // An island not open yet (Spring, before the JVM bosses): no "!".
        let spring = IslandRef::new(Track::Java, "spring").unwrap();
        let list = island_masters(&outline(), &spring, &progress, &[], false);
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].marker, Marker::None);
        // An unknown island has no masters.
        let nowhere = IslandRef::new(Track::Java, "nowhere").unwrap();
        assert!(island_masters(&outline(), &nowhere, &progress, &[], true).is_empty());
    }

    #[test]
    fn click_master_walks_then_opens_dialogue() {
        let map = jvm();
        let placement = place(map, &masters(14));
        let nonato = &placement.placed[0];
        let from = map.spawn().unwrap();
        let Talk::Go { path, pending } = plan_talk(map, from, from, true, nonato) else {
            panic!("a click on Mestre Nonato walks to him");
        };
        assert_eq!(path.last(), Some(&nonato.front), "to the tile in front");
        assert_eq!(pending.stand, nonato.front);
        assert_eq!(pending.master, nonato.master.id);
        // Walking: nothing yet. Arrived: the dialogue opens.
        let end = 2_000.0;
        assert_eq!(pending.due(nonato.front, end, 1_000.0), TalkDue::Wait);
        assert_eq!(
            pending.due(nonato.front, end, end),
            TalkDue::Open(nonato.master.id.clone())
        );
        // Standing in front already: it opens at once; still walking
        // there, it waits for the walk with nothing new to walk.
        let front = nonato.front;
        assert_eq!(
            plan_talk(map, front, front, true, nonato),
            Talk::Open(nonato.master.id.clone())
        );
        let Talk::Go { path, .. } = plan_talk(map, from, front, false, nonato) else {
            panic!("already heading there");
        };
        assert!(path.is_empty());
    }

    #[test]
    fn other_click_cancels_dialogue() {
        let map = jvm();
        let placement = place(map, &masters(14));
        let nonato = &placement.placed[0];
        let from = map.spawn().unwrap();
        let Talk::Go { path, pending } = plan_talk(map, from, from, true, nonato) else {
            panic!("a click on Mestre Nonato walks to him");
        };
        // Mid-walk, a click on another tile (back where the walk began):
        // the walk goes there instead, and the pending dialogue is
        // dropped, then or on arrival.
        let mid = path[path.len() / 2];
        let elsewhere = from;
        let Click::Go(other) = input::plan_click(map, mid, nonato.front, Some(elsewhere)) else {
            panic!("the other tile is walkable");
        };
        let dest = *other.last().unwrap();
        assert_ne!(dest, nonato.front);
        assert_eq!(pending.due(dest, 9_000.0, 1_000.0), TalkDue::Drop);
        assert_eq!(pending.due(dest, 9_000.0, 9_000.0), TalkDue::Drop);
    }

    #[test]
    fn enter_in_front_opens_dialogue() {
        let placement = place(jvm(), &masters(14));
        let nonato = &placement.placed[0];
        // On the tile in front, the walk over: Enter talks to him.
        assert_eq!(
            talk_on_enter(&placement.placed, nonato.front, true).map(|p| &p.master.id),
            Some(&nonato.master.id)
        );
        // Still walking, or anywhere else: no dialogue.
        assert_eq!(talk_on_enter(&placement.placed, nonato.front, false), None);
        assert_eq!(talk_on_enter(&placement.placed, tile(23, 30), true), None);
        // The key itself: Enter in front of a master talks; elsewhere it
        // opens the chat as before, and typing in a field is still text.
        assert_eq!(
            world_key_intent("Enter", "Enter", false, false, true),
            KeyIntent::Talk
        );
        assert_eq!(
            world_key_intent("Enter", "Enter", false, false, false),
            KeyIntent::OpenChat
        );
        assert_eq!(
            world_key_intent("Enter", "Enter", true, false, true),
            KeyIntent::Nothing
        );
        assert_eq!(
            world_key_intent("Enter", "Enter", false, true, true),
            KeyIntent::Nothing,
            "a panel that takes the keys keeps them"
        );
    }
}
