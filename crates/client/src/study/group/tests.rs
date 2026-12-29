use lambdaria_shared::battle::BattleState;
use lambdaria_shared::map::TilePos;
use lambdaria_shared::protocol::{GroupMember, Lang, Look, RoomKind, decode};
use lambdaria_shared::study::{BossPick, Pick};

use super::*;

const LIA: PlayerId = PlayerId(1);
const RAFA: PlayerId = PlayerId(2);
const DUDA: PlayerId = PlayerId(3);
const GABI: PlayerId = PlayerId(4);

const OURS: GroupId = GroupId(70);
const THEIRS: GroupId = GroupId(80);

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
    BossId::new("the-borrow-checker").expect("a good id")
}

fn name(id: PlayerId) -> &'static str {
    match id {
        LIA => "Lia",
        RAFA => "Rafa",
        DUDA => "Duda",
        _ => "Gabi",
    }
}

fn room(key: RoomKind) -> RoomName {
    RoomName {
        key,
        n: 1,
        lang: Lang::En,
        place: None,
    }
}

fn player(id: PlayerId) -> PlayerView {
    PlayerView {
        id,
        name: name(id).to_string(),
        look: look(),
        pos: TilePos { x: 1, y: 1 },
        seat: None,
        studying: None,
    }
}

fn welcome(key: RoomKind) -> ServerMsg {
    ServerMsg::Welcome {
        you: LIA,
        room: room(key),
        players: [LIA, RAFA, DUDA, GABI].map(player).to_vec(),
    }
}

fn sign(group: GroupId, leader: PlayerId, players: u8, open: bool) -> GroupSign {
    GroupSign {
        group,
        leader,
        boss: boss(),
        players,
        open,
    }
}

fn state(group: GroupId, ids: &[PlayerId]) -> ServerMsg {
    ServerMsg::GroupState {
        group,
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

fn health() -> BattleState {
    BattleState {
        hp: 100,
        coffees: 2,
        boss_life: 9,
        total: 9,
        phase: 1,
    }
}

fn refused(reason: GroupRefusal) -> ServerMsg {
    ServerMsg::GroupRefused { reason, line: None }
}

fn says(reason: GroupRefusal) -> Option<Notice> {
    Some(Notice::Refused(reason))
}

/// In the arena, with Rafa's sign there.
fn arena() -> Groups {
    let mut groups = Groups::default();
    groups.on_server(&welcome(RoomKind::Arena));
    groups.on_server(&ServerMsg::GroupSigns {
        signs: vec![sign(THEIRS, RAFA, 2, true)],
    });
    groups
}

/// In a group of these players; the first one leads.
fn lobby(ids: &[PlayerId]) -> Groups {
    let mut groups = arena();
    groups.on_server(&state(OURS, ids));
    assert_eq!(groups.screen(), Some(&Screen::Lobby));
    groups
}

#[test]
fn a_sign_has_the_name_of_its_leader_and_says_its_state() {
    let mut groups = arena();
    let seen = groups.signs();
    assert_eq!(seen.len(), 1);
    assert_eq!((seen[0].name.as_str(), seen[0].players), ("Rafa", 2));
    assert_eq!((seen[0].state, seen[0].own), (SignState::Open, false));
    for (players, open, want) in [
        (3, true, SignState::Open),
        (4, true, SignState::Full),
        (4, false, SignState::Fighting),
        (2, false, SignState::Fighting),
    ] {
        groups.on_server(&ServerMsg::GroupSign {
            sign: sign(THEIRS, RAFA, players, open),
        });
        assert_eq!(groups.sign(THEIRS).map(|s| s.state), Some(want));
    }
    // One for a second group, and the whole list again without it.
    groups.on_server(&ServerMsg::GroupSign {
        sign: sign(OURS, DUDA, 1, true),
    });
    assert_eq!(groups.sign_count(), 2);
    groups.on_server(&ServerMsg::GroupSigns {
        signs: vec![sign(OURS, DUDA, 1, true)],
    });
    assert_eq!(groups.sign_count(), 1);
    assert!(groups.sign(THEIRS).is_none());
}

/// By the ids of the groups, whatever comes first or changes.
#[test]
fn the_signs_keep_their_order() {
    let leaders = [(7, RAFA), (3, DUDA), (5, GABI)];
    let signs = leaders.map(|(id, leader)| sign(GroupId(id), leader, 1, true));
    let mut groups = arena();
    groups.on_server(&ServerMsg::GroupSigns {
        signs: signs.to_vec(),
    });
    let ids = |groups: &Groups| -> Vec<u32> { groups.signs().iter().map(|s| s.group.0).collect() };
    assert_eq!(ids(&groups), [3, 5, 7]);
    // A new state of one takes the place of the old.
    for (id, leader) in leaders {
        groups.on_server(&ServerMsg::GroupSign {
            sign: sign(GroupId(id), leader, 2, true),
        });
        assert_eq!(ids(&groups), [3, 5, 7]);
        assert_eq!(groups.sign(GroupId(id)).map(|s| s.players), Some(2));
    }
    groups.on_server(&ServerMsg::GroupSignGone { group: GroupId(5) });
    assert_eq!(ids(&groups), [3, 7]);
}

#[test]
fn a_sign_waits_for_its_leader_to_be_in_the_room() {
    let mut groups = arena();
    groups.on_server(&ServerMsg::Left { id: RAFA });
    assert_eq!(groups.sign_count(), 0);
    groups.show_list();
    assert_eq!(groups.screen(), None, "an empty list does not open");
    let mut back = player(RAFA);
    back.name = "Rafael".to_string();
    groups.on_server(&ServerMsg::Joined {
        player: back,
        quiet: true,
    });
    assert_eq!(groups.signs()[0].name, "Rafael");
    let red = Look { shirt: 3, ..look() };
    groups.on_server(&ServerMsg::LookChanged {
        id: RAFA,
        look: red,
    });
    assert_eq!(groups.signs()[0].look, red);
}

#[test]
fn touching_a_sign_opens_a_card_and_asks_for_nothing() {
    let mut groups = arena();
    groups.show_sign(THEIRS);
    assert_eq!(groups.screen(), Some(&Screen::Card(THEIRS)));
    assert!(!groups.busy());
    assert_eq!(
        groups.join(THEIRS),
        Some(ClientMsg::JoinGroup { group: THEIRS })
    );
    assert_eq!(
        groups.join(THEIRS),
        None,
        "the second click of a double one"
    );
    groups.on_server(&state(THEIRS, &[RAFA, LIA]));
    assert!(!groups.busy());
    assert_eq!(groups.screen(), Some(&Screen::Lobby));
    // The sign is now the player's own, and opens the lobby.
    groups.close();
    groups.show_sign(THEIRS);
    assert_eq!(groups.screen(), Some(&Screen::Lobby));
    assert_eq!(groups.join(THEIRS), None, "already in it");
}

#[test]
fn no_place_is_asked_for_in_a_full_or_fighting_group() {
    for (players, open) in [(4, true), (3, false)] {
        let mut groups = arena();
        groups.on_server(&ServerMsg::GroupSign {
            sign: sign(THEIRS, RAFA, players, open),
        });
        assert_eq!(groups.join(THEIRS), None, "{players} {open}");
    }
    assert_eq!(arena().join(OURS), None, "a sign that is not there");
}

#[test]
fn a_sign_that_goes_away_closes_its_card_and_says_so() {
    let gone = ServerMsg::GroupSignGone { group: THEIRS };
    let mut groups = arena();
    assert_eq!(groups.on_server(&gone), None, "nothing was open");
    for ends in [gone, ServerMsg::Left { id: RAFA }] {
        let mut groups = arena();
        groups.show_sign(THEIRS);
        assert_eq!(groups.on_server(&ends), says(GroupRefusal::NoGroup));
        assert_eq!(groups.screen(), None);
        let mut groups = arena();
        groups.show_list();
        assert_eq!(groups.on_server(&ends), says(GroupRefusal::NoGroup));
        assert_eq!(groups.screen(), None);
    }
}

#[test]
fn a_sign_gone_with_a_request_on_its_way_is_told_once() {
    let mut groups = arena();
    groups.show_sign(THEIRS);
    groups.join(THEIRS);
    let gone = ServerMsg::GroupSignGone { group: THEIRS };
    assert_eq!(groups.on_server(&gone), None);
    assert_eq!(groups.screen(), None);
    assert_eq!(
        groups.on_server(&refused(GroupRefusal::NotAvailable)),
        says(GroupRefusal::NotAvailable)
    );
    assert!(!groups.busy());
}

#[test]
fn opening_a_group_asks_once_and_a_refusal_lets_ask_again() {
    let mut groups = arena();
    let asks = Some(ClientMsg::OpenGroup { boss: boss() });
    assert_eq!(groups.open(&boss()), asks);
    assert!(groups.opening());
    assert_eq!(groups.open(&boss()), None);
    assert_eq!(groups.join(THEIRS), None, "one request at a time");
    let too_many = GroupRefusal::TooManyGroups;
    assert_eq!(groups.on_server(&refused(too_many.clone())), says(too_many));
    assert_eq!(groups.open(&boss()), asks);
    groups.unsent();
    assert_eq!(groups.open(&boss()), asks, "the last one never left");
    groups.on_server(&state(OURS, &[LIA]));
    assert!(!groups.busy());
    assert!(groups.lobby().is_some_and(Lobby::leads));
    assert_eq!(groups.open(&boss()), None, "already in a group");
}

#[test]
fn only_the_leader_starts_and_only_with_someone_else() {
    assert_eq!(lobby(&[LIA]).start(), None);
    assert_eq!(lobby(&[RAFA, LIA]).start(), None);
    let mut groups = lobby(&[LIA, RAFA]);
    assert_eq!(groups.start(), Some(ClientMsg::StartGroup));
    assert_eq!(groups.start(), None, "the second click");
    // Someone coming in is not the answer.
    groups.on_server(&state(OURS, &[LIA, RAFA, DUDA]));
    assert!(groups.busy());
    assert_eq!(
        groups.on_server(&refused(GroupRefusal::NotAvailable)),
        says(GroupRefusal::NotAvailable)
    );
    assert!(!groups.busy());
    assert_eq!(groups.screen(), Some(&Screen::Lobby), "still in the group");
}

#[test]
fn a_member_is_taken_out_only_after_the_question() {
    let mut groups = lobby(&[LIA, RAFA, DUDA]);
    assert_eq!(groups.remove(), None, "nobody asked");
    groups.ask_remove(LIA);
    assert_eq!(groups.screen(), Some(&Screen::Lobby), "never oneself");
    groups.ask_remove(GABI);
    assert_eq!(groups.screen(), Some(&Screen::Lobby), "not a member");
    groups.ask_remove(DUDA);
    assert_eq!(groups.screen(), Some(&Screen::Removing(DUDA)));
    groups.close();
    assert_eq!(groups.screen(), Some(&Screen::Lobby), "no goes back");
    groups.ask_remove(DUDA);
    assert_eq!(
        groups.remove(),
        Some(ClientMsg::RemoveFromGroup { player: DUDA })
    );
    assert_eq!(groups.remove(), None, "the second click");
    assert_eq!(groups.lobby().map(|l| l.members.len()), Some(3));
    groups.on_server(&state(OURS, &[LIA, RAFA]));
    assert_eq!(groups.lobby().map(|l| l.members.len()), Some(2));
    let mut member = lobby(&[RAFA, LIA, DUDA]);
    member.ask_remove(DUDA);
    assert_eq!(member.screen(), Some(&Screen::Lobby), "not the leader");
}

#[test]
fn the_question_closes_when_it_makes_no_sense() {
    let turn = ServerMsg::GroupWaiting {
        turn: 1,
        ready: vec![],
    };
    for (msg, why) in [
        (state(OURS, &[LIA, RAFA]), "the member left"),
        (state(OURS, &[RAFA, LIA, DUDA]), "someone else leads"),
        (turn, "the fight began"),
    ] {
        let mut groups = lobby(&[LIA, RAFA, DUDA]);
        groups.ask_remove(DUDA);
        groups.on_server(&msg);
        assert_eq!(groups.screen(), Some(&Screen::Lobby), "{why}");
        assert_eq!(groups.remove(), None, "{why}");
    }
    // Someone else leaving does not close it.
    let mut groups = lobby(&[LIA, RAFA, DUDA]);
    groups.ask_remove(DUDA);
    groups.on_server(&state(OURS, &[LIA, DUDA]));
    assert_eq!(groups.screen(), Some(&Screen::Removing(DUDA)));
}

#[test]
fn a_new_leader_is_told_until_the_lobby_closes() {
    let mut groups = lobby(&[RAFA, LIA, DUDA]);
    groups.on_server(&state(OURS, &[LIA, DUDA]));
    let led = Led {
        gone: "Rafa".to_string(),
        leader: "Lia".to_string(),
        you: true,
    };
    let told = |groups: &Groups| groups.lobby().and_then(|l| l.led.clone());
    assert_eq!(told(&groups), Some(led.clone()));
    groups.on_server(&state(OURS, &[LIA, DUDA, GABI]));
    assert_eq!(told(&groups), Some(led), "someone came in");
    groups.close();
    assert_eq!(told(&groups), None);
    let mut groups = lobby(&[RAFA, DUDA, LIA]);
    groups.on_server(&state(OURS, &[DUDA, LIA]));
    assert_eq!(
        told(&groups).map(|l| (l.leader, l.you)),
        Some(("Duda".to_string(), false))
    );
    // A member who leaves is no news of that kind.
    let mut groups = lobby(&[RAFA, DUDA, LIA]);
    groups.on_server(&state(OURS, &[RAFA, LIA]));
    assert_eq!(told(&groups), None);
}

#[test]
fn leaving_is_at_once_and_a_late_state_does_not_bring_it_back() {
    let mut groups = lobby(&[LIA, RAFA]);
    assert_eq!(groups.leave(), Some(ClientMsg::LeaveGroup));
    assert_eq!(groups.leave(), None, "the second click");
    assert_eq!((groups.screen(), groups.lobby()), (None, None));
    groups.on_server(&state(OURS, &[LIA, RAFA, DUDA]));
    assert_eq!((groups.screen(), groups.lobby()), (None, None));
    // The answer to a "Start" pressed just before.
    let late = refused(GroupRefusal::NotAvailable);
    assert_eq!(groups.on_server(&late), None);
    assert_eq!(groups.on_server(&refused(GroupRefusal::NoGroup)), None);
    // Another group counts.
    groups.on_server(&state(THEIRS, &[RAFA, LIA]));
    assert_eq!(groups.lobby().map(|l| l.group), Some(THEIRS));
}

#[test]
fn a_group_just_left_can_be_joined_again() {
    let mut groups = lobby(&[RAFA, LIA]);
    groups.leave();
    groups.on_server(&ServerMsg::GroupSign {
        sign: sign(OURS, RAFA, 1, true),
    });
    assert!(groups.join(OURS).is_some());
    groups.on_server(&state(OURS, &[RAFA, LIA]));
    assert_eq!(groups.screen(), Some(&Screen::Lobby));
}

#[test]
fn a_leave_the_server_dropped_gives_the_lobby_back() {
    let mut groups = lobby(&[RAFA, LIA]);
    groups.leave();
    // What changed meanwhile is not lost.
    groups.on_server(&state(OURS, &[RAFA, LIA, DUDA]));
    let slow = GroupRefusal::SlowDown;
    assert_eq!(groups.on_server(&refused(slow.clone())), says(slow));
    assert_eq!(groups.screen(), Some(&Screen::Lobby));
    assert_eq!(groups.lobby().map(|l| l.members.len()), Some(3));
}

#[test]
fn out_of_the_group_closes_the_lobby() {
    for reason in [
        GroupRefusal::Removed,
        GroupRefusal::Away,
        GroupRefusal::NoGroup,
    ] {
        let mut groups = lobby(&[RAFA, LIA]);
        assert_eq!(groups.on_server(&refused(reason.clone())), says(reason));
        assert_eq!((groups.screen(), groups.lobby()), (None, None));
    }
    // Hidden, it is told all the same, and another window stays.
    let mut groups = lobby(&[RAFA, LIA]);
    groups.close();
    groups.show_list();
    let out = GroupRefusal::Removed;
    assert_eq!(groups.on_server(&refused(out.clone())), says(out));
    assert_eq!(groups.screen(), Some(&Screen::List));
    assert_eq!(groups.lobby(), None);
}

#[test]
fn the_other_refusals_leave_the_group_as_it_is() {
    for reason in [
        GroupRefusal::NotLeader,
        GroupRefusal::NotAvailable,
        GroupRefusal::NeedTwo,
        GroupRefusal::SlowDown,
        GroupRefusal::ServerError,
        GroupRefusal::Unknown,
    ] {
        let mut groups = lobby(&[LIA, RAFA]);
        assert_eq!(groups.on_server(&refused(reason.clone())), says(reason));
        assert_eq!(groups.screen(), Some(&Screen::Lobby));
    }
}

#[test]
fn trying_a_group_that_took_the_player_out_does_not_cost_the_new_one() {
    let mut groups = arena();
    groups.on_server(&state(THEIRS, &[RAFA, LIA]));
    groups.on_server(&refused(GroupRefusal::Removed));
    groups.on_server(&state(OURS, &[DUDA, LIA]));
    assert!(groups.join(THEIRS).is_some());
    let out = GroupRefusal::Removed;
    assert_eq!(groups.on_server(&refused(out.clone())), says(out));
    assert_eq!(groups.lobby().map(|l| l.group), Some(OURS));
    assert!(!groups.busy());
}

#[test]
fn a_door_or_a_boat_leaves_the_group_without_a_word() {
    let mut groups = lobby(&[LIA, RAFA]);
    assert_eq!(groups.on_server(&welcome(RoomKind::Island)), None);
    assert_eq!((groups.screen(), groups.lobby()), (None, None));
    assert_eq!(groups.sign_count(), 0);
    // The same room again is not a move.
    let mut groups = lobby(&[LIA, RAFA]);
    groups.on_server(&welcome(RoomKind::Arena));
    assert_eq!(groups.screen(), Some(&Screen::Lobby));
    // A card of the room left behind closes, and its request is forgotten.
    let mut groups = arena();
    groups.show_sign(THEIRS);
    groups.join(THEIRS);
    assert_eq!(groups.on_server(&welcome(RoomKind::Island)), None);
    assert_eq!(groups.screen(), None);
    assert!(!groups.busy());
}

#[test]
fn a_dropped_connection_closes_the_lobby_with_its_line() {
    let mut groups = lobby(&[LIA, RAFA, DUDA]);
    groups.ask_remove(DUDA);
    assert_eq!(groups.connection_lost(false), None);
    let lost = Screen::Lost(boss());
    assert_eq!(groups.screen(), Some(&lost));
    assert_eq!((groups.lobby(), groups.sign_count()), (None, 0));
    // Each try to connect again says "lost" once more, and then the room
    // comes: the line waits for the player.
    groups.connection_lost(false);
    groups.on_server(&welcome(RoomKind::Arena));
    assert_eq!(groups.screen(), Some(&lost));
    groups.close();
    assert_eq!(groups.screen(), None);
}

#[test]
fn a_connection_dropped_with_the_lobby_hidden_is_told_once() {
    let mut groups = lobby(&[LIA]);
    groups.close();
    assert_eq!(groups.connection_lost(false), Some(Notice::Lost));
    assert_eq!(groups.connection_lost(false), None);
    // With no group there is nothing to tell.
    let mut groups = arena();
    groups.show_list();
    assert_eq!(groups.connection_lost(false), None);
    assert_eq!(groups.screen(), None);
}

#[test]
fn another_window_taking_the_seat_leaves_nothing_open() {
    let mut groups = lobby(&[LIA, RAFA]);
    assert_eq!(groups.connection_lost(true), None);
    assert_eq!((groups.screen(), groups.lobby()), (None, None));
    let mut groups = lobby(&[LIA, RAFA]);
    groups.connection_lost(false);
    groups.connection_lost(true);
    assert_eq!(groups.screen(), None, "the line goes too");
}

#[test]
fn the_messages_of_a_fight_only_say_that_it_goes_on() {
    let pick = BossPick::Answer(Pick::Option(1));
    // The turn as the server writes it: a field it gains later changes
    // nothing here.
    let turn = r#"{"v":2,"msg":{"type":"group_turn","turn":1,"target":7,"seconds":120,"view":{"kind":"question","id":"p2-1","view":{"kind":"choice","q":null,"options":["1","2"]}},"n":1,"of":8,"phase":2,"can_help":true}}"#;
    let fight = [
        decode(turn).expect("a turn"),
        ServerMsg::GroupHelped {
            turn: 1,
            by: RAFA,
            removed: pick.clone(),
            can_help: false,
        },
        ServerMsg::GroupResult {
            turn: 1,
            by: RAFA,
            pick: pick.clone(),
            right: true,
            reveal: pick,
            why: "Because.".to_string(),
            state: health(),
        },
        ServerMsg::GroupPassed { turn: 1, by: RAFA },
        ServerMsg::GroupCoffeeDrunk {
            by: RAFA,
            state: health(),
        },
        ServerMsg::GroupWaiting {
            turn: 1,
            ready: vec![RAFA],
        },
    ];
    for msg in fight {
        assert!(Groups::hears(&msg), "{msg:?}");
        let mut groups = arena();
        assert_eq!(groups.on_server(&msg), None);
        assert_eq!(groups.lobby(), None, "a fight of a group left");
        let mut groups = lobby(&[LIA, RAFA]);
        groups.start();
        assert_eq!(groups.on_server(&msg), None);
        assert!(groups.lobby().is_some_and(|l| l.fighting));
        assert!(!groups.busy(), "it is the answer to Start");
        assert_eq!(groups.start(), None);
        groups.ask_remove(RAFA);
        assert_eq!(groups.screen(), Some(&Screen::Lobby));
        // The group stays together after it.
        groups.on_server(&ServerMsg::GroupOver {
            won: true,
            counted: true,
            state: health(),
            receipt: None,
        });
        assert!(groups.start().is_some());
    }
}

/// The app hands over only what `hears` lets through: a message missing
/// from it would never arrive.
#[test]
fn what_makes_or_changes_a_group_is_heard_and_a_walk_is_not() {
    let heard = [
        welcome(RoomKind::Arena),
        ServerMsg::Joined {
            player: player(RAFA),
            quiet: false,
        },
        ServerMsg::Left { id: RAFA },
        ServerMsg::LookChanged {
            id: RAFA,
            look: look(),
        },
        ServerMsg::GroupSigns { signs: Vec::new() },
        ServerMsg::GroupSign {
            sign: sign(OURS, RAFA, 1, true),
        },
        ServerMsg::GroupSignGone { group: OURS },
        state(OURS, &[LIA]),
        ServerMsg::GroupOver {
            won: true,
            counted: true,
            state: health(),
            receipt: None,
        },
        refused(GroupRefusal::NeedTwo),
    ];
    for msg in heard {
        assert!(Groups::hears(&msg), "{msg:?}");
    }
    assert!(!Groups::hears(&ServerMsg::Walk {
        id: RAFA,
        path: Vec::new(),
    }));
}

#[test]
fn the_state_of_a_fight_says_that_it_goes_on() {
    let mut groups = lobby(&[LIA, RAFA]);
    groups.start();
    let mut msg = state(OURS, &[LIA, RAFA]);
    if let ServerMsg::GroupState { state, .. } = &mut msg {
        *state = Some(health());
    }
    groups.on_server(&msg);
    assert!(groups.lobby().is_some_and(|l| l.fighting));
    assert!(!groups.busy());
}

#[test]
fn a_lesson_alone_takes_the_player_out() {
    let mut groups = lobby(&[LIA, RAFA]);
    groups.studies_alone();
    assert_eq!((groups.screen(), groups.lobby()), (None, None));
    // With no group, what is asked still waits for its answer.
    let mut groups = arena();
    groups.open(&boss());
    groups.studies_alone();
    assert!(groups.opening());
}

#[test]
fn the_lobby_closed_is_still_there() {
    let mut groups = lobby(&[RAFA, LIA]);
    groups.close();
    assert_eq!(groups.screen(), None);
    groups.on_server(&state(OURS, &[RAFA, LIA, DUDA]));
    assert_eq!(groups.screen(), None, "a change does not open it");
    assert!(groups.show_lobby());
    assert_eq!(groups.screen(), Some(&Screen::Lobby));
    assert!(!arena().show_lobby());
}

#[test]
fn only_the_group_asked_for_is_being_joined() {
    let mut groups = arena();
    assert!(!groups.joining(THEIRS));
    groups.join(THEIRS);
    assert!(groups.joining(THEIRS) && !groups.joining(OURS));
    groups.unsent();
    assert!(!groups.joining(THEIRS));
}

#[test]
fn hiding_goes_past_the_question_and_keeps_the_group() {
    let mut groups = lobby(&[LIA, RAFA]);
    groups.ask_remove(RAFA);
    groups.hide();
    assert_eq!(groups.screen(), None);
    assert!(groups.lobby().is_some());
}

/// The names, as the page gives them.
fn label(id: &BossId) -> Option<BossLabel> {
    Some(BossLabel {
        id: id.clone(),
        name: "The Borrow Checker".to_string(),
        island_n: 1,
        island_name: "Ownership".to_string(),
    })
}

/// The windows are drawn from the view alone, so each finds in it what it
/// shows, and a change it does not show makes no new one.
#[test]
fn a_view_has_what_its_window_shows_and_no_more() {
    let mut groups = arena();
    assert_eq!(groups.view(label), None, "no window is open");
    groups.on_server(&ServerMsg::GroupSign {
        sign: sign(OURS, DUDA, 1, true),
    });

    groups.show_list();
    let list = groups.view(label).expect("the list is open");
    assert_eq!(list.screen, Screen::List);
    assert_eq!(list.signs, groups.signs());
    assert_eq!(list.bosses.len(), 1, "both groups are against the same one");

    groups.show_sign(THEIRS);
    let card = groups.view(label).expect("the card is open");
    assert_eq!(card.signs.len(), 1);
    assert_eq!(card.sign(THEIRS), groups.sign(THEIRS).as_ref());
    assert_eq!(card.sign(OURS), None);
    assert!(!card.busy());
    groups.join(THEIRS);
    let asked = groups.view(label).expect("the card is open");
    assert!(asked.busy() && asked.joining(THEIRS) && !asked.joining(OURS));

    let mut groups = lobby(&[LIA, RAFA]);
    let before = groups.view(label).expect("the lobby is open");
    assert_eq!(before.lobby.as_ref(), groups.lobby());
    assert_eq!(before.boss_name(&boss()), "The Borrow Checker");
    groups.on_server(&ServerMsg::GroupSign {
        sign: sign(THEIRS, RAFA, 3, true),
    });
    assert_eq!(groups.view(label), Some(before));
    groups.start();
    assert!(groups.view(label).is_some_and(|view| view.busy()));

    // With no name yet, the id stands for it.
    groups.connection_lost(false);
    let lost = groups.view(|_| None).expect("it says so");
    assert_eq!(lost.screen, Screen::Lost(boss()));
    assert_eq!(lost.boss_name(&boss()), "the-borrow-checker");
}

/// The page's own window is closed while the file loads: the group is not
/// left, and what only the window under it would say is not lost.
#[test]
fn closing_the_window_that_waits_keeps_the_group() {
    let mut groups = lobby(&[LIA, RAFA]);
    groups.ask_remove(RAFA);
    assert_eq!(groups.dismiss(), None);
    assert_eq!(groups.screen(), None);
    assert!(groups.show_lobby());

    groups.connection_lost(false);
    assert_eq!(groups.dismiss(), Some(Notice::Lost));
    assert_eq!(groups.screen(), None);
    assert_eq!(groups.dismiss(), None, "it is said once");
}
