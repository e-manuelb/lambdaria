//! Some players and their groups, which the tests of the windows, of the
//! messages and of the door use too, and the tests of `ui/group.rs`.

use std::collections::HashSet;

use lambdaria_shared::content::{BossId, IslandRef, MasterId};
use lambdaria_shared::lesson::{BossOutline, IslandOutline, MasterOutline, TrackOutline};
use lambdaria_shared::map::TilePos;
use lambdaria_shared::protocol::{
    GroupId, GroupMember, GroupSign, Look, PlayerId, PlayerView, RoomKind, RoomName, ServerMsg,
};

use super::*;

pub(crate) const LIA: PlayerId = PlayerId(1);
pub(crate) const RAFA: PlayerId = PlayerId(2);
pub(crate) const DUDA: PlayerId = PlayerId(3);
pub(crate) const CAIO: PlayerId = PlayerId(4);
pub(crate) const OURS: GroupId = GroupId(70);

pub(crate) fn look() -> Look {
    Look {
        hair: 0,
        hair_color: 0,
        skin: 0,
        shirt: 0,
        cap: false,
        glasses: false,
        beard: false,
    }
}

pub(crate) fn boss() -> BossId {
    BossId::new("jvm-golem").unwrap()
}

fn name(id: PlayerId) -> &'static str {
    match id {
        LIA => "Lia",
        RAFA => "Rafa",
        DUDA => "Duda",
        _ => "Caio",
    }
}

fn master(id: &str) -> MasterOutline {
    MasterOutline {
        id: MasterId::new(id).unwrap(),
        title: format!("Master {id}"),
        track_titles: Default::default(),
        npc: id.to_string(),
        npc_look: None,
        required_chapters: 1,
        has_extra: false,
        techniques: Vec::new(),
    }
}

pub(crate) fn outline() -> Outline {
    let masters = vec![master("jvm-one"), master("jvm-two")];
    Outline {
        version: 1,
        tracks: vec![TrackOutline {
            track: Track::Java,
            name: "Java".to_string(),
            islands: vec![IslandOutline {
                island: IslandRef::new(Track::Java, "jvm").unwrap(),
                order: 1,
                name: "The JVM".to_string(),
                intro: String::new(),
                bosses: vec![BossOutline {
                    id: boss(),
                    name: "Golem".to_string(),
                    requires: masters.iter().map(|m| m.id.clone()).collect(),
                    requires_bosses: Vec::new(),
                }],
                masters,
            }],
        }],
    }
}

/// An arena with these signs: whose, how many players, and still open.
pub(crate) fn arena(signs: &[(PlayerId, u8, bool)]) -> Groups {
    let mut groups = Groups::default();
    groups.on_server(&ServerMsg::Welcome {
        you: LIA,
        room: RoomName {
            key: RoomKind::Arena,
            n: 1,
            lang: Lang::En,
            place: None,
        },
        players: [LIA, RAFA, DUDA, CAIO]
            .map(|id| PlayerView {
                id,
                name: name(id).to_string(),
                look: look(),
                pos: TilePos { x: 1, y: 1 },
                seat: None,
                studying: None,
            })
            .to_vec(),
    });
    groups.on_server(&ServerMsg::GroupSigns {
        signs: signs
            .iter()
            .map(|&(leader, players, open)| GroupSign {
                group: GroupId(leader.0),
                leader,
                boss: boss(),
                players,
                open,
            })
            .collect(),
    });
    groups
}

/// The state of the player's group; the first one leads.
pub(crate) fn members(ids: &[PlayerId]) -> ServerMsg {
    ServerMsg::GroupState {
        group: OURS,
        boss: boss(),
        leader: ids[0],
        you: LIA,
        members: ids
            .iter()
            .map(|&id| GroupMember {
                id,
                name: name(id).to_string(),
                look: look(),
                helps: 2,
                coffee: true,
                counted: false,
            })
            .collect(),
        state: None,
    }
}

pub(crate) fn lobby(ids: &[PlayerId]) -> Groups {
    let mut groups = arena(&[]);
    groups.on_server(&members(ids));
    groups
}

/// What the windows get of `groups`, with the names of [`outline`].
pub(crate) fn view(groups: &Groups) -> View {
    view_of(groups, Some(&outline())).expect("a window is open")
}

/// How many buttons are in `html`.
pub(crate) fn buttons(html: &str) -> usize {
    html.matches("<button").count()
}

fn every_refusal() -> Vec<GroupRefusal> {
    vec![
        GroupRefusal::Locked {
            missing: Missing::Masters(vec![MasterId::new("jvm-two").unwrap()]),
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
    ]
}

#[test]
fn every_refusal_has_a_text_of_its_own_in_both_languages() {
    let outline = outline();
    let mut said = HashSet::new();
    for reason in every_refusal() {
        for l in [Lang::Pt, Lang::En] {
            let text = refusal_text(l, false, &reason, Some(&outline), None);
            assert!(!text.trim().is_empty(), "{reason:?}");
            assert!(
                said.insert(text.clone()),
                "{reason:?} says it again: {text}"
            );
        }
    }
    // A reason this client does not know: true of any of them.
    assert_eq!(
        refusal_text(Lang::En, false, &GroupRefusal::Unknown, None, None),
        "This group is no longer available."
    );
}

#[test]
fn a_banned_guest_is_not_asked_to_sign_in() {
    let text = |banned| refusal_text(Lang::En, banned, &GroupRefusal::SignInToPlay, None, None);
    assert_eq!(text(false), "Sign in with GitHub to fight this boss.");
    assert_eq!(text(true), "Your account is banned");
}

#[test]
fn a_locked_boss_names_the_masters_left() {
    let locked = |ids: &[&str]| GroupRefusal::Locked {
        missing: Missing::Masters(ids.iter().map(|id| MasterId::new(*id).unwrap()).collect()),
    };
    let outline = outline();
    let text =
        |reason: &GroupRefusal, outline| refusal_text(Lang::En, false, reason, outline, None);
    let both = text(&locked(&["jvm-one", "jvm-two"]), Some(&outline));
    assert!(both.starts_with("2 masters left"), "{both}");
    assert!(
        both.ends_with(": Master jvm-one, Master jvm-two."),
        "{both}"
    );
    // A name missing, or no outline yet: no half list.
    for text in [
        text(&locked(&["jvm-one", "not-there"]), Some(&outline)),
        text(&locked(&["jvm-one"]), None),
    ] {
        assert!(!text.is_empty() && !text.contains("jvm-one"), "{text}");
    }
}

#[test]
fn a_sign_says_whose_it_is_and_how_it_stands() {
    let groups = arena(&[(RAFA, 2, true), (DUDA, 4, true), (CAIO, 3, false)]);
    let said =
        |l| -> Vec<(String, String)> { groups.signs().iter().map(|s| sign_text(l, s)).collect() };
    let pair = |a: &str, b: &str| (a.to_string(), b.to_string());
    assert_eq!(
        said(Lang::En),
        [
            pair("Rafa’s group", "2 of 4"),
            pair("Duda’s group", "full, 4 of 4"),
            pair("Caio’s group", "fighting"),
        ]
    );
    assert_eq!(said(Lang::Pt)[0], pair("Grupo de Rafa", "2 de 4"));
    let sign = |name: &str, own| Sign {
        name: name.to_string(),
        own,
        ..groups.signs().remove(0)
    };
    assert_eq!(
        sign_text(Lang::En, &sign("Rafa", true)),
        pair("Your group", "2 of 4")
    );
    // The mark between the two parts may be in a name too.
    assert_eq!(
        sign_text(Lang::En, &sign("a · b", false)),
        pair("a · b’s group", "2 of 4")
    );
}

#[test]
fn a_request_that_does_not_leave_waits_for_nothing() {
    Owner::new().with(|| {
        let rafa = GroupId(RAFA.0);
        let groups = RwSignal::new(arena(&[(RAFA, 2, true)]));
        request(groups, Callback::new(|_| false), &|g| g.join(rafa));
        assert!(!groups.with_untracked(Groups::busy));
        request(groups, Callback::new(|_| true), &|g| g.join(rafa));
        assert!(groups.with_untracked(|g| g.joining(rafa)));
    });
}

#[test]
fn the_button_of_the_list_counts_the_signs() {
    Owner::new().with(|| {
        let html = |groups| {
            let (lang, groups) = (RwSignal::new(Lang::En), RwSignal::new(groups));
            view! { <GroupsButton lang groups open=false /> }.to_html()
        };
        let two = html(arena(&[(RAFA, 2, true), (DUDA, 4, true)]));
        assert!(two.contains("Groups here · 2"), "{two}");
        assert_eq!(buttons(&html(arena(&[]))), 0, "no sign, no button");
    });
}

#[test]
fn a_notice_is_written_in_both_languages() {
    let pt_en = |notice: Notice| match notice_toast(&notice, false, Some(&outline()), None) {
        Toast::Group { pt, en } => (pt, en),
        other => panic!("{other:?}"),
    };
    let (pt, en) = pt_en(Notice::Lost);
    assert_eq!(pt, "A conexão caiu e você saiu do grupo.");
    assert_eq!(en, "The connection dropped and you left the group.");
    let (pt, en) = pt_en(Notice::Refused(GroupRefusal::NeedTwo));
    assert_eq!(pt, "Falta pelo menos mais uma pessoa para começar.");
    assert_eq!(en, "At least one more person is needed to start.");
}
