//! `?group=<state>` (M8 Task 8): the states of forming a group, with
//! made-up players and no server. Debug builds only, like the rest of
//! `debug.rs`.
//!
//! The groups are filled by the same messages the server sends and by the
//! same steps the player takes, so a picture never shows a state the game
//! cannot reach.

use lambdaria_shared::battle::BattleState;
use lambdaria_shared::content::{BossId, IslandRef, MasterId, Track};
use lambdaria_shared::lesson::{BossOutline, IslandOutline, MasterOutline, Outline, TrackOutline};
use lambdaria_shared::map::{self, Map, TilePos};
use lambdaria_shared::progress::Missing;
use lambdaria_shared::protocol::{
    GroupId, GroupMember, GroupSign, Look, PlayerId, PlayerView, ServerMsg,
};
use lambdaria_shared::study::GroupRefusal;

use super::{ACCOUNT_NAME, FIRST_ID, NONE, look, map_welcome, param};
use crate::study::battle::BattlePlay;
use crate::study::group::{Groups, Notice};
use crate::ui::battle::BattleInfo;

/// You, as [`map_welcome`] makes you.
const LIA: PlayerId = PlayerId(FIRST_ID);
const RAFA: PlayerId = PlayerId(FIRST_ID + 201);
const DUDA: PlayerId = PlayerId(FIRST_ID + 202);
const GABI: PlayerId = PlayerId(FIRST_ID + 203);
const CAIO: PlayerId = PlayerId(FIRST_ID + 204);
const ENZO: PlayerId = PlayerId(FIRST_ID + 205);
const BIA: PlayerId = PlayerId(FIRST_ID + 206);
const NINA: PlayerId = PlayerId(FIRST_ID + 207);
const THEO: PlayerId = PlayerId(FIRST_ID + 208);

/// The others in the arena, each on a free tile, all in sight at once.
static PEOPLE: [(PlayerId, &str, (u16, u16)); 8] = [
    (RAFA, "Rafa", (3, 5)),
    (DUDA, "Duda", (7, 5)),
    (GABI, "Gabi", (9, 4)),
    (CAIO, "Caio", (1, 4)),
    (ENZO, "Enzo", (4, 4)),
    (BIA, "Bia", (6, 6)),
    (NINA, "Nina", (8, 7)),
    (THEO, "Theo", (2, 7)),
];

/// What a sign says: its leader, how many players, and still open.
type SignOf = (PlayerId, u8, bool);

const ONE: &[SignOf] = &[(RAFA, 2, true)];
const THREE: &[SignOf] = &[(RAFA, 2, true), (DUDA, 4, true), (GABI, 3, false)];
const EIGHT: &[SignOf] = &[
    (RAFA, 1, true),
    (DUDA, 4, true),
    (GABI, 3, false),
    (CAIO, 3, true),
    (ENZO, 2, true),
    (BIA, 1, true),
    (NINA, 4, true),
    (THEO, 2, true),
];

/// The island's first boss, so the arena draws its real figure.
const BOSS: &str = "jvm-golem";
const MASTERS: [&str; 2] = ["types-and-memory", "exceptions"];

/// The group you are in.
const OURS: GroupId = GroupId(1);

/// What `?group=` shows.
pub struct GroupDemo {
    /// Names for the boss and the masters: the page has no server to ask.
    pub outline: Outline,
    /// The rules of the boss, opened on the arena's mark.
    pub rules: Option<(Box<BattleInfo>, Box<BattlePlay>)>,
    pub groups: Groups,
    pub notice: Option<Notice>,
}

/// The others of `?group=`, for the made-up `Welcome` of [`map_welcome`].
pub fn people(map: &Map, query: &str) -> Vec<PlayerView> {
    if param(query, "group").is_none() {
        return Vec::new();
    }
    PEOPLE
        .iter()
        .map(|&(id, name, (x, y))| PlayerView {
            id,
            name: name.to_string(),
            look: look_of(id),
            pos: TilePos { x, y },
            seat: None,
            studying: None,
        })
        .filter(|p| map.is_walkable(p.pos))
        .collect()
}

/// Whether the notice of `?group=` stays for a picture.
pub fn holds_toast(query: &str) -> bool {
    param(query, "group").is_some_and(|word| word.starts_with("refusal-"))
}

/// `?group=refusals`: one refusal of each kind.
pub fn refusals(query: &str) -> Option<Vec<GroupRefusal>> {
    (param(query, "group") == Some("refusals")).then(|| {
        let masters = MASTERS.iter().filter_map(|id| MasterId::new(*id).ok());
        vec![
            GroupRefusal::Locked {
                missing: Missing::Masters(masters.collect()),
            },
            GroupRefusal::SignInToPlay,
            GroupRefusal::AssessmentUnavailable,
            GroupRefusal::NotInArena,
            GroupRefusal::NotAvailable,
            GroupRefusal::Removed,
            GroupRefusal::TooManyGroups,
            GroupRefusal::NeedTwo,
            GroupRefusal::NotLeader,
            GroupRefusal::NotYourTurn,
            GroupRefusal::CannotHelp,
            GroupRefusal::NoCoffee,
            GroupRefusal::InvalidPick,
            GroupRefusal::NoGroup,
            GroupRefusal::SlowDown,
            GroupRefusal::ServerError,
            GroupRefusal::Away,
            GroupRefusal::Unknown,
        ]
    })
}

/// `?map=arena_jvm&group=<state>`: that state, or `None` for another word
/// or without a map.
pub fn demo(query: &str) -> Option<GroupDemo> {
    let word = param(query, "group")?;
    let map = map::maps().get(crate::scene::parse_map(query)?)?;
    let outline = made_up_outline()?;
    let boss = BossId::new(BOSS).ok()?;
    let mut groups = Groups::default();
    groups.on_server(&map_welcome(map, query));
    let mut rules = None;
    let mut notice = None;

    // Book ch. 6 (match): the words of one state share an arm with those
    // that begin the same way.
    let signs: &[SignOf] = match word {
        "refusals" => &[],
        "arena-own" => &[(LIA, 1, true)],
        "arena-full" | "sign-full" => &THREE[1..2],
        "arena-fighting" | "sign-fighting" => &THREE[2..],
        "arena-several" | "sign-list" => THREE,
        "arena-eight" => EIGHT,
        "rules" | "arena-open" | "sign-open" | "refusal-toast" | "refusal-removed" => ONE,
        // The lobby under the page's own window (`super::group_loading`).
        "load-wait" | "load-fail" | "load-stale" | "load-stale-draft" => &[],
        _ if word.starts_with("lobby-") => &[],
        _ => return None,
    };
    groups.on_server(&ServerMsg::GroupSigns {
        signs: signs.iter().map(|&s| sign(&boss, s)).collect(),
    });

    match word {
        "rules" => {
            let info = BattleInfo::find(&outline, &boss)?;
            rules = Some((Box::new(info), Box::new(waiting_fight(&boss))));
        }
        "arena-own" => {
            groups.on_server(&state(&boss, &[LIA]));
            groups.hide();
        }
        "sign-open" => groups.show_sign(group_of(RAFA)),
        "sign-full" => groups.show_sign(group_of(DUDA)),
        "sign-fighting" => groups.show_sign(group_of(GABI)),
        "sign-list" => groups.show_list(),
        "refusal-toast" => {
            groups.join(group_of(RAFA));
            notice = groups.on_server(&refused(GroupRefusal::NotAvailable));
        }
        "refusal-removed" => {
            groups.on_server(&state(&boss, &[RAFA, LIA]));
            notice = groups.on_server(&refused(GroupRefusal::Removed));
        }
        _ => {}
    }

    // The group you are in, one message after another: the first of each
    // list leads.
    let lobbies: &[&[PlayerId]] = match word {
        "lobby-alone" | "load-wait" | "load-fail" | "load-stale" | "load-stale-draft" => &[&[LIA]],
        "lobby-leader" | "lobby-remove" => &[&[LIA, RAFA, DUDA]],
        "lobby-full" => &[&[LIA, RAFA, DUDA, GABI]],
        "lobby-member" | "lobby-lost" => &[&[RAFA, LIA]],
        "lobby-new-leader" => &[&[RAFA, LIA, DUDA], &[LIA, DUDA]],
        "lobby-other-leader" => &[&[RAFA, DUDA, LIA], &[DUDA, LIA]],
        _ if word.starts_with("lobby-") => return None,
        _ => &[],
    };
    for ids in lobbies {
        groups.on_server(&state(&boss, ids));
    }
    match word {
        "lobby-remove" => groups.ask_remove(DUDA),
        "lobby-lost" => notice = groups.connection_lost(false),
        _ => {}
    }
    Some(GroupDemo {
        outline,
        rules,
        groups,
        notice,
    })
}

/// The group of a sign has its leader's number.
fn group_of(leader: PlayerId) -> GroupId {
    if leader == LIA {
        OURS
    } else {
        GroupId(leader.0)
    }
}

fn sign(boss: &BossId, (leader, players, open): SignOf) -> GroupSign {
    GroupSign {
        group: group_of(leader),
        leader,
        boss: boss.clone(),
        players,
        open,
    }
}

fn refused(reason: GroupRefusal) -> ServerMsg {
    ServerMsg::GroupRefused { reason, line: None }
}

/// Your group with these players, before its fight.
fn state(boss: &BossId, ids: &[PlayerId]) -> ServerMsg {
    ServerMsg::GroupState {
        group: OURS,
        boss: boss.clone(),
        leader: ids[0],
        you: LIA,
        members: ids
            .iter()
            .map(|&id| GroupMember {
                id,
                name: name_of(id).to_string(),
                look: look_of(id),
                helps: 2,
                coffee: true,
                counted: false,
            })
            .collect(),
        state: None,
    }
}

fn name_of(id: PlayerId) -> &'static str {
    let other = PEOPLE.iter().find(|person| person.0 == id);
    other.map_or(ACCOUNT_NAME, |person| person.1)
}

/// Yours as [`map_welcome`] has it, and one for each of the others.
fn look_of(id: PlayerId) -> Look {
    match id {
        RAFA => look(0, 0, 3, 1, NONE),
        DUDA => look(2, 2, 1, 4, NONE),
        GABI => look(3, 1, 4, 0, NONE),
        CAIO => look(0, 1, 2, 5, NONE),
        ENZO => look(1, 0, 4, 2, NONE),
        BIA => look(2, 3, 0, 1, NONE),
        NINA => look(3, 0, 3, 4, NONE),
        THEO => look(0, 2, 1, 0, NONE),
        _ => look(1, 1, 2, 3, NONE),
    }
}

/// The fight alone, on its rules: started, and not begun.
fn waiting_fight(boss: &BossId) -> BattlePlay {
    let (mut play, _) = BattlePlay::start(boss.clone());
    play.on_server(&ServerMsg::BossStarted {
        boss: boss.clone(),
        state: BattleState {
            hp: 100,
            coffees: 2,
            boss_life: 9,
            total: 9,
            phase: 1,
        },
        lines: None,
    });
    play
}

fn made_up_outline() -> Option<Outline> {
    let titles = ["Types and memory", "Exceptions"];
    let masters: Vec<_> = MASTERS
        .iter()
        .zip(titles)
        .filter_map(|(id, title)| {
            Some(MasterOutline {
                id: MasterId::new(*id).ok()?,
                title: title.to_string(),
                track_titles: Default::default(),
                npc: title.to_string(),
                npc_look: None,
                required_chapters: 1,
                has_extra: false,
                techniques: Vec::new(),
            })
        })
        .collect();
    let island = IslandOutline {
        island: IslandRef::new(Track::Java, "jvm").ok()?,
        order: 1,
        name: "JVM".to_string(),
        intro: String::new(),
        bosses: vec![BossOutline {
            id: BossId::new(BOSS).ok()?,
            name: "Garbage Golem".to_string(),
            requires: masters.iter().map(|m| m.id.clone()).collect(),
            requires_bosses: Vec::new(),
        }],
        masters,
    };
    Some(Outline {
        version: 0,
        tracks: vec![TrackOutline {
            track: Track::Java,
            name: "Java".to_string(),
            islands: vec![island],
        }],
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::study::battle::Screen as BattleScreen;
    use crate::study::group::{Screen, SignState};

    fn shown(word: &str) -> GroupDemo {
        demo(&format!("?map=arena_jvm&group={word}")).unwrap_or_else(|| panic!("{word}"))
    }

    /// Each word shows the state it is for.
    #[test]
    fn group_demos_show_their_state() {
        let card = |id| Some(Screen::Card(group_of(id)));
        let boss = BossId::new(BOSS).unwrap();
        for (word, signs, screen, members) in [
            ("rules", 1, None, 0),
            ("arena-open", 1, None, 0),
            ("arena-own", 1, None, 1),
            ("arena-full", 1, None, 0),
            ("arena-fighting", 1, None, 0),
            ("arena-several", 3, None, 0),
            ("arena-eight", 8, None, 0),
            ("sign-open", 1, card(RAFA), 0),
            ("sign-full", 1, card(DUDA), 0),
            ("sign-fighting", 1, card(GABI), 0),
            ("sign-list", 3, Some(Screen::List), 0),
            ("lobby-alone", 0, Some(Screen::Lobby), 1),
            ("lobby-leader", 0, Some(Screen::Lobby), 3),
            ("lobby-full", 0, Some(Screen::Lobby), 4),
            ("lobby-member", 0, Some(Screen::Lobby), 2),
            ("lobby-remove", 0, Some(Screen::Removing(DUDA)), 3),
            ("lobby-new-leader", 0, Some(Screen::Lobby), 2),
            ("lobby-other-leader", 0, Some(Screen::Lobby), 2),
            ("lobby-lost", 0, Some(Screen::Lost(boss)), 0),
            ("load-wait", 0, Some(Screen::Lobby), 1),
            ("load-fail", 0, Some(Screen::Lobby), 1),
            ("load-stale", 0, Some(Screen::Lobby), 1),
            ("load-stale-draft", 0, Some(Screen::Lobby), 1),
            ("refusal-toast", 1, None, 0),
            ("refusal-removed", 1, None, 0),
            ("refusals", 0, None, 0),
        ] {
            let demo = shown(word);
            assert_eq!(demo.groups.sign_count(), signs, "{word}");
            assert_eq!(demo.groups.screen(), screen.as_ref(), "{word}");
            let n = demo.groups.lobby().map_or(0, |l| l.members.len());
            assert_eq!(n, members, "{word}");
            assert_eq!(demo.rules.is_some(), word == "rules", "{word}");
            let query = format!("?group={word}");
            assert_eq!(demo.notice.is_some(), holds_toast(&query), "{word}");
            assert_eq!(refusals(&query).is_some(), word == "refusals", "{word}");
        }
        for word in ["other", "lobby-other", "load-other"] {
            assert!(demo(&format!("?map=arena_jvm&group={word}")).is_none());
        }
        assert!(demo("?group=rules").is_none(), "without a map");
        assert!(demo("?map=arena_jvm").is_none());
    }

    #[test]
    fn group_demos_say_the_state_of_the_sign_and_who_leads() {
        for (word, state, own) in [
            ("arena-open", SignState::Open, false),
            ("arena-own", SignState::Open, true),
            ("arena-full", SignState::Full, false),
            ("arena-fighting", SignState::Fighting, false),
        ] {
            let signs = shown(word).groups.signs();
            assert_eq!((signs[0].state, signs[0].own), (state, own), "{word}");
        }
        for (word, you) in [("lobby-new-leader", true), ("lobby-other-leader", false)] {
            let demo = shown(word);
            let led = demo.groups.lobby().and_then(|l| l.led.as_ref());
            assert_eq!(led.map(|led| led.you), Some(you), "{word}");
        }
        let (_, play) = shown("rules").rules.expect("the rules");
        assert_eq!(play.screen(), &BattleScreen::Rules);
    }

    #[test]
    fn everyone_has_a_tile_in_the_arena() {
        for id in [map::ARENA_JVM, map::ARENA_GENERIC] {
            let map = map::maps().get(id).unwrap();
            assert_eq!(people(map, "?group=arena-eight").len(), PEOPLE.len());
            assert!(people(map, "?map=arena_jvm").is_empty());
        }
        let tiles: std::collections::HashSet<_> = PEOPLE.iter().map(|(.., at)| at).collect();
        assert_eq!(tiles.len(), PEOPLE.len(), "nobody on another's tile");
    }
}
