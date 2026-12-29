use std::rc::Rc;

use lambdaria_shared::protocol::{GroupSign, ServerMsg};

use super::*;
use crate::study::group::Groups;
use crate::ui::group::tests::{
    CAIO, DUDA, LIA, OURS, RAFA, arena, boss, buttons, lobby, members, view as view_of,
};
use crate::ui::player_card::DrawPortrait;

/// The HTML of the window that `groups` shows, and of the question over it.
fn html(l: Lang, groups: Groups) -> String {
    Owner::new().with(|| {
        let draw: DrawPortrait = Rc::new(|_, _, _, _| ());
        let actions = Actions {
            press: Callback::new(|_| ()),
            draw: StoredValue::new_local(draw),
        };
        let lang = RwSignal::new(l);
        let asked = match groups.screen() {
            Some(Screen::Removing(id)) => Some(*id),
            _ => None,
        };
        let view = view_of(&groups);
        let now = shown(&view);
        let shows = RwSignal::new(Some(view));
        let window = window_view(now, lang, shows, actions).to_html();
        let ask = asked.map(|id| view! { <AskPanel lang shows id actions /> }.to_html());
        window + &ask.unwrap_or_default()
    })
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
