use std::collections::HashSet;

use lambdaria_shared::content::{IslandRef, MasterId};
use lambdaria_shared::lesson::{BossOutline, IslandOutline, MasterOutline, TrackOutline};
use lambdaria_shared::map::TilePos;
use lambdaria_shared::protocol::{
    GroupMember, GroupSign, Look, PlayerView, RoomKind, RoomName, ServerMsg,
};

use super::*;
use crate::ui::player_card::DrawPortrait;

const LIA: PlayerId = PlayerId(1);
const RAFA: PlayerId = PlayerId(2);
const DUDA: PlayerId = PlayerId(3);
const CAIO: PlayerId = PlayerId(4);
const OURS: GroupId = GroupId(70);

fn look() -> Look {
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

fn boss() -> BossId {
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

fn outline() -> Outline {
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
fn arena(signs: &[(PlayerId, u8, bool)]) -> Groups {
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
fn members(ids: &[PlayerId]) -> ServerMsg {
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

fn lobby(ids: &[PlayerId]) -> Groups {
    let mut groups = arena(&[]);
    groups.on_server(&members(ids));
    groups
}

/// The HTML of the window that `groups` shows, and of the question over it.
fn html(l: Lang, groups: Groups) -> String {
    Owner::new().with(|| {
        let draw: DrawPortrait = Rc::new(|_, _, _, _| ());
        let actions = GroupActions {
            send: Callback::new(|_| true),
            close: Callback::new(|()| ()),
            chat: Callback::new(|()| ()),
            draw: StoredValue::new_local(draw),
        };
        let lang = RwSignal::new(l);
        let asked = match groups.screen() {
            Some(Screen::Removing(id)) => Some(*id),
            _ => None,
        };
        let now = shown(&groups).expect("a window is open");
        let groups = RwSignal::new(groups);
        let outline = RwSignal::new_local(Load::Ready(Rc::new(outline())));
        let window = window_view(now, lang, groups, outline, actions).to_html();
        let ask = asked.map(|id| view! { <AskPanel lang groups id actions /> }.to_html());
        window + &ask.unwrap_or_default()
    })
}

/// How many buttons are in `html`.
fn buttons(html: &str) -> usize {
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
fn a_card_joins_only_an_open_group() {
    let card = |players, open| {
        let mut groups = arena(&[(RAFA, players, open)]);
        groups.show_sign(GroupId(RAFA.0));
        html(Lang::En, groups)
    };
    let open = card(2, true);
    for text in [
        "Rafa’s group",
        "Against Golem",
        "Led by Rafa",
        "2 of 4",
        "Join the group",
    ] {
        assert!(open.contains(text), "{text}: {open}");
    }
    // The X, "Back" and "Join".
    assert_eq!(buttons(&open), 3);
    for (html, note) in [
        (card(4, true), "This group has no free place."),
        (card(3, false), "This group has already started the fight."),
    ] {
        assert!(html.contains(note), "{html}");
        assert!(!html.contains("Join the group"), "{html}");
        assert_eq!(buttons(&html), 2);
    }
}

#[test]
fn a_card_waits_for_the_answer() {
    let mut groups = arena(&[(RAFA, 2, true)]);
    groups.show_sign(GroupId(RAFA.0));
    assert!(!html(Lang::En, groups.clone()).contains("aria-busy=\"true\""));
    assert!(groups.join(GroupId(RAFA.0)).is_some());
    assert!(html(Lang::En, groups).contains("aria-busy=\"true\""));
}

#[test]
fn the_list_has_a_row_for_each_sign() {
    let mut groups = arena(&[(RAFA, 2, true), (DUDA, 4, true), (CAIO, 3, false)]);
    groups.show_list();
    let html = html(Lang::En, groups);
    assert_eq!(html.matches("<li class").count(), 3);
    for text in [
        "Against Golem · 2 of 4",
        "Against Golem · Full",
        "Against Golem · Fighting",
        // Whose group the button joins, for a screen reader.
        "aria-label=\"Join the group: Led by Rafa\"",
    ] {
        assert!(html.contains(text), "{text}: {html}");
    }
    // The X, and one group to join.
    assert_eq!(buttons(&html), 2);
}

#[test]
fn the_player_own_group_in_the_list_opens_it() {
    let mut groups = arena(&[]);
    groups.on_server(&members(&[LIA, RAFA]));
    groups.on_server(&ServerMsg::GroupSign {
        sign: GroupSign {
            group: OURS,
            leader: LIA,
            boss: boss(),
            players: 2,
            open: true,
        },
    });
    groups.show_list();
    let list = html(Lang::En, groups.clone());
    assert!(list.contains("Your group"), "{list}");
    assert!(!list.contains("Join the group"), "{list}");
    // The X, and the row's own button.
    assert_eq!(buttons(&list), 2);
    // What that button does when pressed.
    groups.show_sign(OURS);
    assert_eq!(groups.screen(), Some(&Screen::Lobby));
}

#[test]
fn only_the_leader_starts_and_removes() {
    let leader = html(Lang::En, lobby(&[LIA, RAFA, DUDA]));
    assert!(leader.contains("Group · 3 of 4"), "{leader}");
    assert_eq!(leader.matches("Free place").count(), 1);
    assert!(leader.contains("Start with the group"));
    assert!(leader.contains("You start the fight whenever you like."));
    assert!(leader.contains("aria-label=\"Remove Rafa from the group\""));
    assert!(leader.contains("aria-label=\"Remove Duda from the group\""));
    assert!(!leader.contains("Remove Lia"), "not oneself");
    assert!(!leader.contains("aria-disabled=\"true\""), "{leader}");

    let member = html(Lang::En, lobby(&[RAFA, LIA]));
    assert!(member.contains("Rafa starts the fight."), "{member}");
    assert!(!member.contains("Start with the group"));
    assert!(!member.contains("from the group\""), "{member}");
    // The X, "Leave" and "Chat".
    assert_eq!(buttons(&member), 3);

    let alone = html(Lang::En, lobby(&[LIA]));
    assert_eq!(alone.matches("Free place").count(), 3);
    assert!(alone.contains("At least one more person is needed."));
    assert!(alone.contains("aria-disabled=\"true\""), "{alone}");
}

#[test]
fn the_rules_of_a_group_are_all_there() {
    for l in [Lang::Pt, Lang::En] {
        let html = html(l, lobby(&[LIA]));
        for (_, key) in RULES {
            assert!(html.contains(&t(l, key)), "{key}");
        }
    }
}

#[test]
fn a_group_in_its_fight_changes_nothing_but_leaving() {
    let mut groups = lobby(&[LIA, RAFA]);
    groups.on_server(&ServerMsg::GroupPassed { turn: 1, by: RAFA });
    let html = html(Lang::En, groups);
    assert!(html.contains("already started the fight"), "{html}");
    assert!(!html.contains("Start with the group") && !html.contains("Remove"));
    assert!(html.contains("Leave the group"));
}

#[test]
fn the_question_names_the_member() {
    let mut groups = lobby(&[LIA, DUDA]);
    groups.ask_remove(DUDA);
    let html = html(Lang::En, groups);
    assert!(html.contains("Remove Duda from the group?"), "{html}");
    assert!(html.contains("Duda will not be able to join this group again."));
    // The lobby stays under it.
    assert!(html.contains("How group fights work"));
}

#[test]
fn a_new_leader_is_told() {
    let after = |ids: &[PlayerId]| {
        let mut groups = lobby(&[RAFA, LIA, DUDA]);
        groups.on_server(&members(ids));
        html(Lang::En, groups)
    };
    let you = after(&[LIA, DUDA]);
    assert!(you.contains("Rafa left. You lead now."), "{you}");
    let other = after(&[DUDA, LIA]);
    assert!(other.contains("Rafa left. Duda leads now."), "{other}");
    // Someone else leaving is no news of the leader.
    assert!(!after(&[RAFA, LIA]).contains("left."));
}

#[test]
fn a_dropped_connection_says_so_over_the_boss() {
    let mut groups = lobby(&[LIA, RAFA]);
    groups.connection_lost(false);
    let html = html(Lang::En, groups);
    assert!(html.contains("Golem"), "{html}");
    assert!(html.contains("The connection dropped and you left the group."));
    assert_eq!(buttons(&html), 2);
}

#[test]
fn a_request_that_does_not_leave_waits_for_nothing() {
    Owner::new().with(|| {
        let rafa = GroupId(RAFA.0);
        let groups = RwSignal::new(arena(&[(RAFA, 2, true)]));
        request(groups, Callback::new(|_| false), |g| g.join(rafa));
        assert!(!groups.with_untracked(Groups::busy));
        request(groups, Callback::new(|_| true), |g| g.join(rafa));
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
