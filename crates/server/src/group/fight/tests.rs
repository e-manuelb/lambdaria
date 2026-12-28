//! Fights of a group's task, with no socket and no database. The boss is the
//! one of `boss/fixtures.rs`: 8 attacks of 4 buttons, then 4 questions.
//!
//! The clock is Tokio's paused one: when every task waits, it jumps to the
//! next timer. So a turn of two minutes ends at once here, and its length
//! can still be measured. Nothing in these tests reads a socket or a file,
//! which is what a paused clock needs.

use std::collections::HashSet;

use lambdaria_shared::battle::HP;
use lambdaria_shared::content::IslandRef;
use lambdaria_shared::group::HELPS;
use lambdaria_shared::protocol::{BossView, GroupId, GroupMember, Pick};
use tokio::sync::mpsc;
use tokio::time::timeout;

use super::super::tests::{nothing_left, player, refused};
use super::super::{Arena, GroupLink, Groups, MEMBER_QUEUE, Newcomer};
use super::*;
use crate::boss::fixtures::{assessment, boss, choices, done, outline, right_pick};
use crate::room;

const TURN: Duration = Duration::from_secs(120);
const RESULT: Duration = Duration::from_secs(30);
/// Longer than any clock of a fight: only a missing message waits so long.
const LONG: Duration = Duration::from_secs(3600);

/// Someone who may fight the boss.
fn fighter(id: u32) -> Newcomer {
    Newcomer {
        progress: done(&["alpha", "beta"]),
        ..player(id)
    }
}

fn setup() -> FightSetup {
    FightSetup {
        catalog: Some(Arc::new(Catalog::of_bosses(outline(), assessment()))),
        lang: Lang::Pt,
        turn: TURN,
        result: RESULT,
    }
}

/// A turn as the members were told of it.
#[derive(Debug, Clone, PartialEq)]
struct Asked {
    turn: u32,
    target: PlayerId,
    seconds: Option<u32>,
    view: BossView,
    /// Who may help, among those who read it.
    helpers: Vec<PlayerId>,
}

/// A group whose players are 1, 2, 3...: player 1 leads.
struct Party {
    groups: Arc<Groups>,
    arena: Arena,
    room: mpsc::UnboundedReceiver<room::Command>,
    group: GroupId,
    /// `links[i]` is player `i + 1`.
    links: Vec<GroupLink>,
}

async fn event(link: &mut GroupLink) -> Event {
    timeout(LONG, link.next()).await.expect("an event")
}

async fn said(link: &mut GroupLink) -> ServerMsg {
    match event(link).await {
        Event::Say(msg) => msg,
        other => panic!("expected a message, got {other:?}"),
    }
}

/// The next event, which must be a `GroupState`: its members and the fight.
async fn state(link: &mut GroupLink) -> (Vec<GroupMember>, Option<BattleState>) {
    match said(link).await {
        ServerMsg::GroupState { members, state, .. } => (members, state),
        other => panic!("expected GroupState, got {other:?}"),
    }
}

fn ids(members: &[GroupMember]) -> Vec<u32> {
    members.iter().map(|member| member.id.0).collect()
}

/// A pick `view` offers, and a wrong one.
fn wrong_pick(view: &BossView) -> BossPick {
    let right = right_pick(view);
    let picks: Vec<BossPick> = match view {
        BossView::Attack { options, .. } => {
            options.iter().cloned().map(BossPick::Technique).collect()
        }
        BossView::Question { .. } => match right {
            BossPick::Answer(Pick::Line(_)) => vec![BossPick::Answer(Pick::Line(1))],
            _ => (0u8..)
                .zip(choices(view))
                .map(|(place, _)| BossPick::Answer(Pick::Option(place)))
                .collect(),
        },
    };
    picks.into_iter().find(|pick| *pick != right).unwrap()
}

impl Party {
    /// This many players who may fight, in a lobby.
    async fn new(players: u32, setup: FightSetup) -> Party {
        Party::of((1..=players).map(fighter).collect(), setup).await
    }

    /// These players in a lobby, who all read that they are together. Their
    /// ids are 1, 2, 3...
    async fn of(players: Vec<Newcomer>, setup: FightSetup) -> Party {
        let mut players = players.into_iter();
        let first = players.next().expect("somebody leads");
        let groups = Arc::new(Groups::default());
        let (arena, room) = mpsc::unbounded_channel();
        let mut leader = GroupLink::new(Arc::clone(&groups));
        leader.open(boss(), &arena, first, setup).unwrap();
        let ServerMsg::GroupState { group, .. } = said(&mut leader).await else {
            panic!("the first message is the group's state");
        };
        let mut party = Party {
            groups,
            arena,
            room,
            group,
            links: vec![leader],
        };
        for player in players {
            let mut link = GroupLink::new(Arc::clone(&party.groups));
            link.join(group, &party.arena, player).await.unwrap();
            party.links.push(link);
            let here = party.links.len();
            for link in &mut party.links {
                assert_eq!(state(link).await.0.len(), here);
            }
        }
        party
    }

    fn link(&mut self, player: PlayerId) -> &mut GroupLink {
        &mut self.links[player.0 as usize - 1]
    }

    /// The links still in the group.
    fn here(&mut self) -> impl Iterator<Item = &mut GroupLink> {
        self.links.iter_mut().filter(|link| link.in_group())
    }

    /// The players still in the group, but for `player`.
    fn others(&self, player: PlayerId) -> Vec<PlayerId> {
        (1u32..)
            .zip(&self.links)
            .filter(|(id, link)| *id != player.0 && link.in_group())
            .map(|(id, _)| PlayerId(id))
            .collect()
    }

    /// The leader starts, and everyone hears the boss. The first turn is next.
    async fn start(&mut self) -> Asked {
        self.links[0].start().unwrap();
        for link in self.here() {
            let ServerMsg::BossStarted { state, lines, .. } = said(link).await else {
                panic!("a fight starts with the boss's lines");
            };
            assert_eq!((state.hp, state.boss_life, state.total), (HP, 12, 12));
            assert_eq!(lines.unwrap().start, "start");
        }
        self.turn().await
    }

    /// The turn everyone still here is told of next, with nothing before it.
    async fn turn(&mut self) -> Asked {
        let mut asked: Option<Asked> = None;
        for (id, link) in (1u32..).zip(&mut self.links) {
            if !link.in_group() {
                continue;
            }
            let msg = said(link).await;
            let ServerMsg::GroupTurn {
                turn,
                target,
                seconds,
                view,
                can_help,
                ..
            } = msg
            else {
                panic!("expected GroupTurn, got {msg:?}");
            };
            let now = asked.get_or_insert(Asked {
                turn,
                target,
                seconds,
                view: view.clone(),
                helpers: Vec::new(),
            });
            assert_eq!(
                (now.turn, now.target, now.seconds),
                (turn, target, seconds),
                "one turn for all"
            );
            assert_eq!(now.view, view, "one view for all");
            if can_help {
                now.helpers.push(PlayerId(id));
            }
        }
        asked.expect("somebody is here")
    }

    /// The player asked answers, and everyone reads the result and then the
    /// group's state. Returns what the state says.
    async fn answer(&mut self, asked: &Asked, right: bool) -> (Vec<GroupMember>, BattleState) {
        let pick = if right {
            right_pick(&asked.view)
        } else {
            wrong_pick(&asked.view)
        };
        let act = Act::Answer {
            turn: asked.turn,
            pick: pick.clone(),
        };
        self.link(asked.target).act(act).unwrap();
        let mut told = None;
        for (id, link) in (1u32..).zip(&mut self.links) {
            if !link.in_group() {
                continue;
            }
            let result = match event(link).await {
                Event::Say(msg) => {
                    let question = matches!(asked.view, BossView::Question { .. });
                    assert!(!question || PlayerId(id) != asked.target);
                    msg
                }
                // Which question it was is only for who answered it.
                Event::Judged { result, question } => {
                    assert_eq!(PlayerId(id), asked.target);
                    let BossView::Question { id, .. } = &asked.view else {
                        panic!("an attack is no question");
                    };
                    assert_eq!(&question.question, id);
                    result
                }
                other => panic!("expected the result, got {other:?}"),
            };
            let ServerMsg::GroupResult {
                turn,
                by,
                right: judged,
                reveal,
                ..
            } = result
            else {
                panic!("expected GroupResult, got {result:?}");
            };
            assert_eq!((turn, by, judged), (asked.turn, asked.target, right));
            assert_eq!(reveal, right_pick(&asked.view));
            let (members, state) = state(link).await;
            told = Some((members, state.expect("still the fight's state")));
        }
        told.expect("somebody is here")
    }

    /// Everyone here presses "Continue" after `turn`, and reads it of all.
    async fn go_on(&mut self, turn: u32) {
        for link in self.here() {
            link.act(Act::Ready { turn }).unwrap();
        }
        let players = self.here().count();
        for link in self.here() {
            for ready in 1..=players {
                match said(link).await {
                    ServerMsg::GroupWaiting {
                        turn: read,
                        ready: who,
                    } => {
                        assert_eq!((read, who.len()), (turn, ready));
                    }
                    other => panic!("expected GroupWaiting, got {other:?}"),
                }
            }
        }
    }

    /// The end, the same for everyone but for `counted`: who it counts for.
    /// The group is a lobby again right after.
    async fn over(&mut self, won: bool) -> Vec<PlayerId> {
        let mut counted = Vec::new();
        for (id, link) in (1u32..).zip(&mut self.links) {
            if !link.in_group() {
                continue;
            }
            let Event::Over(over) = event(link).await else {
                panic!("the fight is over");
            };
            assert_eq!((over.won, over.boss), (won, boss()));
            if over.counted {
                counted.push(PlayerId(id));
            }
            let (members, fight) = state(link).await;
            assert_eq!(fight, None);
            for member in members {
                let all = (member.helps, member.coffee, member.counted);
                assert_eq!(all, (HELPS, true, false), "ready for another fight");
            }
        }
        counted
    }

    /// Whether the sign is open, after everything the room was told.
    fn sign_open(&mut self) -> Option<bool> {
        let mut open = None;
        while let Ok(command) = self.room.try_recv() {
            open = match command {
                room::Command::ShowSign { sign } => Some(sign.open),
                room::Command::HideSign { .. } => None,
                other => panic!("a group sent {other:?}"),
            };
        }
        open
    }
}

/// Everyone answers right: 3 players, 4 items each. Each result comes before
/// the state that says what it changed; `Party::answer` reads them so.
#[tokio::test(start_paused = true)]
async fn a_group_that_answers_right_wins_and_is_a_lobby_again() {
    let mut party = Party::new(3, setup()).await;
    assert_eq!(party.sign_open(), Some(true));
    let mut asked = party.start().await;
    assert_eq!(party.sign_open(), Some(false));
    assert_eq!(asked.seconds, Some(120));

    let mut answered = HashSet::new();
    for left in (0..12).rev() {
        let others = party.others(asked.target);
        // A line question has no option to take.
        if choices(&asked.view).is_empty() {
            assert!(asked.helpers.is_empty());
        } else {
            assert_eq!(asked.helpers, others);
        }
        let (members, state) = party.answer(&asked, true).await;
        answered.insert(asked.target);
        assert_eq!((state.boss_life, state.hp), (left, HP));
        for member in members {
            assert_eq!(member.counted, answered.contains(&member.id));
        }
        if left > 0 {
            party.go_on(asked.turn).await;
            let next = party.turn().await;
            assert_eq!(next.turn, asked.turn + 1);
            // The next in the order they joined, and then the first again.
            assert_eq!(next.target.0, asked.target.0 % 3 + 1);
            asked = next;
        }
    }
    assert_eq!(party.over(true).await, [1, 2, 3].map(PlayerId));
    assert_eq!(party.sign_open(), Some(true));

    // Somebody else fits, and the group is still one.
    let mut four = GroupLink::new(Arc::clone(&party.groups));
    let joined = four.join(party.group, &party.arena, fighter(4)).await;
    assert_eq!(joined, Ok(()));
    drop(four);
    party.links.clear();
    nothing_left(&party.groups, &mut party.room).await;
}

/// The first fight is lost with everything spent; the second starts new.
#[tokio::test(start_paused = true)]
async fn nothing_of_a_lost_fight_is_left_in_the_next() {
    let mut party = Party::new(2, setup()).await;
    let mut asked = party.start().await;
    let first = asked.target;
    let helper = party.others(first)[0];
    party
        .link(helper)
        .act(Act::Help { turn: asked.turn })
        .unwrap();
    for link in party.here() {
        assert!(matches!(said(link).await, ServerMsg::GroupHelped { .. }));
        let (members, _) = state(link).await;
        let helps = members.iter().find(|m| m.id == helper).unwrap().helps;
        assert_eq!(helps, HELPS - 1);
    }
    // The help may have taken the option `wrong_pick` finds first, so this
    // turn is answered right, and the one that ends the fight comes later.
    party.answer(&asked, true).await;
    party.go_on(asked.turn).await;
    for hp in [75, 50, 25] {
        asked = party.turn().await;
        assert_eq!(party.answer(&asked, false).await.1.hp, hp);
        party.go_on(asked.turn).await;
    }
    party.link(first).act(Act::Coffee).unwrap();
    asked = party.turn().await;
    for link in party.here() {
        let ServerMsg::GroupCoffeeDrunk { by, state: drunk } = said(link).await else {
            panic!("the coffee is told");
        };
        assert_eq!((by, drunk.hp), (first, 75));
        state(link).await;
    }
    for hp in [50, 25, 0] {
        assert_eq!(party.answer(&asked, false).await.1.hp, hp);
        if hp > 0 {
            party.go_on(asked.turn).await;
            asked = party.turn().await;
        }
    }
    assert!(
        party.over(false).await.is_empty(),
        "a defeat counts for nobody"
    );

    // Whatever is left of a clock of the first fight would show here.
    tokio::time::sleep(RESULT / 2).await;
    let asked = party.start().await;
    let started = Instant::now();
    assert_eq!((asked.turn, asked.helpers.len()), (1, 1));
    for link in party.here() {
        let passed = ServerMsg::GroupPassed {
            turn: 1,
            by: asked.target,
        };
        assert_eq!(said(link).await, passed);
    }
    assert_eq!(started.elapsed().as_secs(), TURN.as_secs());
}

/// Nobody answers: a passed turn ends on its time, and shows no answer. The
/// second one in a row takes its player out, who alone is told so. The last
/// player has no clock.
#[tokio::test(start_paused = true)]
async fn two_missed_turns_in_a_row_are_the_way_out() {
    let mut party = Party::new(3, setup()).await;
    let mut asked = party.start().await;
    let mut missed = Vec::new();
    for turn in 1..=5 {
        assert_eq!((asked.turn, asked.seconds), (turn, Some(120)));
        let told = Instant::now();
        let target = asked.target;
        let out = missed.contains(&target);
        missed.push(target);
        if out {
            // `Away` is the last they hear, and `GroupPassed` is not for them.
            let away = said(party.link(target)).await;
            assert_eq!(away, refused(GroupRefusal::Away));
            assert!(!party.link(target).in_group());
        }
        let left = party.here().count();
        for link in party.here() {
            // Nobody else reads `Away`: this is their next message.
            let passed = said(link).await;
            assert_eq!(passed, ServerMsg::GroupPassed { turn, by: target });
            assert_eq!(told.elapsed().as_secs(), TURN.as_secs());
            if out {
                let (members, _) = state(link).await;
                assert_eq!(members.len(), left);
                assert!(members.iter().all(|member| member.id != target));
            }
        }
        asked = party.turn().await;
    }

    let last = asked.target;
    assert_eq!(asked.seconds, None);
    assert!(asked.helpers.is_empty());
    let silence = timeout(LONG, party.link(last).next()).await;
    assert!(silence.is_err(), "the last player has no clock");
    // They can win it alone: the boss waits for them.
    party.answer(&asked, true).await;
    party.go_on(asked.turn).await;
    assert_eq!(party.turn().await.target, last);
    party.link(last).leave();
    nothing_left(&party.groups, &mut party.room).await;
}

/// Between the two, an answer: the count is of turns in a row.
#[tokio::test(start_paused = true)]
async fn an_answer_forgives_a_missed_turn() {
    let mut party = Party::new(2, setup()).await;
    let mut asked = party.start().await;
    let slow = asked.target;
    for round in 0..3 {
        // `slow` misses, answers wrong, and misses again.
        if round == 1 {
            party.answer(&asked, false).await;
            party.go_on(asked.turn).await;
        } else {
            for link in party.here() {
                assert!(matches!(said(link).await, ServerMsg::GroupPassed { .. }));
            }
        }
        asked = party.turn().await;
        party.answer(&asked, true).await;
        party.go_on(asked.turn).await;
        asked = party.turn().await;
        assert_eq!(asked.target, slow, "still in");
    }
}

/// A member who only missed turns and answered wrong won nothing.
#[tokio::test(start_paused = true)]
async fn a_victory_counts_only_with_a_right_answer() {
    let mut party = Party::new(2, setup()).await;
    let mut asked = party.start().await;
    let good = asked.target;
    let bad = party.others(good)[0];
    let mut coffees = vec![good, bad];
    let mut misses = true;
    loop {
        if asked.target == bad && misses {
            misses = false;
            for link in party.here() {
                assert!(matches!(said(link).await, ServerMsg::GroupPassed { .. }));
            }
            asked = party.turn().await;
            continue;
        }
        misses |= asked.target == bad;
        let (members, state) = party.answer(&asked, asked.target == good).await;
        let counted: Vec<PlayerId> = members
            .iter()
            .filter(|member| member.counted)
            .map(|member| member.id)
            .collect();
        assert_eq!(counted, [good]);
        if state.boss_life == 0 {
            break;
        }
        // While the result is read, whoever has a coffee may drink it.
        if state.hp <= 50
            && let Some(drinker) = coffees.pop()
        {
            party.link(drinker).act(Act::Coffee).unwrap();
            for link in party.here() {
                let drunk = said(link).await;
                assert!(matches!(drunk, ServerMsg::GroupCoffeeDrunk { .. }));
                let (members, _) = self::state(link).await;
                let member = members.iter().find(|member| member.id == drinker);
                assert!(!member.unwrap().coffee);
            }
        }
        party.go_on(asked.turn).await;
        asked = party.turn().await;
    }
    assert_eq!(party.over(true).await, [good]);
}

/// The next turn waits for everyone, but not for ever, and not for who left.
#[tokio::test(start_paused = true)]
async fn a_result_is_read_until_all_go_on_or_its_time_ends() {
    let mut party = Party::new(3, setup()).await;
    let asked = party.start().await;
    party.answer(&asked, true).await;

    // One presses "Continue", twice: it is told once, and the time runs.
    let told = Instant::now();
    for _ in 0..2 {
        party.links[0].act(Act::Ready { turn: asked.turn }).unwrap();
    }
    for link in party.here() {
        let waiting = ServerMsg::GroupWaiting {
            turn: asked.turn,
            ready: vec![PlayerId(1)],
        };
        assert_eq!(said(link).await, waiting);
    }
    let asked = party.turn().await;
    assert_eq!(told.elapsed().as_secs(), RESULT.as_secs());

    // Everyone does: no wait.
    party.answer(&asked, true).await;
    let told = Instant::now();
    party.go_on(asked.turn).await;
    let asked = party.turn().await;
    assert!(told.elapsed() < Duration::from_secs(1));

    // Two do and the third leaves: no wait either.
    party.answer(&asked, true).await;
    let told = Instant::now();
    for id in [1, 2] {
        party
            .link(PlayerId(id))
            .act(Act::Ready { turn: asked.turn })
            .unwrap();
    }
    for link in party.here() {
        for ready in [vec![PlayerId(1)], vec![PlayerId(1), PlayerId(2)]] {
            let turn = asked.turn;
            assert_eq!(said(link).await, ServerMsg::GroupWaiting { turn, ready });
        }
    }
    party.links[2].leave();
    for link in party.here() {
        assert_eq!(ids(&state(link).await.0), [1, 2]);
    }
    party.turn().await;
    assert!(told.elapsed() < Duration::from_secs(1));
}

/// One presses "Continue" and leaves: they count neither as here nor as
/// ready, so the group still waits for the one who reads.
#[tokio::test(start_paused = true)]
async fn who_pressed_continue_and_left_is_not_waited_for() {
    let mut party = Party::new(3, setup()).await;
    let asked = party.start().await;
    party.answer(&asked, true).await;
    let turn = asked.turn;
    party.links[2].act(Act::Ready { turn }).unwrap();
    party.links[2].leave();
    party.links[0].act(Act::Ready { turn }).unwrap();
    let told = Instant::now();
    for link in party.here() {
        let ready = vec![PlayerId(3)];
        assert_eq!(said(link).await, ServerMsg::GroupWaiting { turn, ready });
        assert_eq!(ids(&state(link).await.0), [1, 2]);
        let ready = vec![PlayerId(1)];
        assert_eq!(said(link).await, ServerMsg::GroupWaiting { turn, ready });
    }
    party.links[1].act(Act::Ready { turn }).unwrap();
    for link in party.here() {
        assert!(matches!(said(link).await, ServerMsg::GroupWaiting { .. }));
    }
    party.turn().await;
    assert!(told.elapsed() < Duration::from_secs(1));
}

/// The player asked leaves in the middle of the turn: the next one starts at
/// once, with a clock of its own.
#[tokio::test(start_paused = true)]
async fn a_turn_ends_when_its_player_leaves() {
    let mut party = Party::new(3, setup()).await;
    let asked = party.start().await;
    tokio::time::sleep(TURN / 2).await;
    party.link(asked.target).leave();
    for link in party.here() {
        let (members, fight) = state(link).await;
        assert_eq!(members.len(), 2);
        // Their coffee went with them.
        assert_eq!(fight.unwrap().coffees, 2);
    }
    let next = party.turn().await;
    let told = Instant::now();
    assert_eq!(next.turn, asked.turn + 1);
    assert_ne!(next.target, asked.target);
    for link in party.here() {
        assert!(
            matches!(said(link).await, ServerMsg::GroupPassed { turn, .. } if turn == next.turn)
        );
    }
    assert_eq!(told.elapsed().as_secs(), TURN.as_secs());
}

/// Another member leaves, and somebody drinks a coffee in vain: the turn and
/// its clock are the same. Then the player asked is alone, with no clock.
#[tokio::test(start_paused = true)]
async fn only_the_player_asked_can_end_a_turn_by_leaving() {
    let mut party = Party::new(3, setup()).await;
    let asked = party.start().await;
    let told = Instant::now();
    let others = party.others(asked.target);
    tokio::time::sleep(TURN / 2).await;
    party.link(others[0]).leave();
    for link in party.here() {
        assert_eq!(state(link).await.0.len(), 2);
    }
    party.link(others[1]).act(Act::Coffee).unwrap();
    let full = said(party.link(others[1])).await;
    assert_eq!(full, refused(GroupRefusal::NoCoffee));
    for link in party.here() {
        assert!(matches!(said(link).await, ServerMsg::GroupPassed { .. }));
    }
    assert_eq!(told.elapsed().as_secs(), TURN.as_secs());

    let asked = party.turn().await;
    let other = party.others(asked.target)[0];
    party.link(other).leave();
    assert_eq!(state(party.link(asked.target)).await.0.len(), 1);
    let silence = timeout(LONG, party.link(asked.target).next()).await;
    assert!(silence.is_err(), "the clock stopped");
    party.answer(&asked, true).await;
}

/// Everything out of its place, one by one. Each is refused to its sender,
/// and nobody else hears of it: the next thing they read is the next step.
#[tokio::test(start_paused = true)]
async fn what_comes_late_or_twice_changes_nothing() {
    let mut party = Party::new(3, setup()).await;
    let asked = party.start().await;
    let (turn, target) = (asked.turn, asked.target);
    let other = party.others(target)[0];
    let answer = |turn| Act::Answer {
        turn,
        pick: right_pick(&asked.view),
    };
    let nonsense = Act::Answer {
        turn,
        pick: BossPick::Answer(Pick::Option(0)),
    };
    use GroupRefusal::{CannotHelp, InvalidPick, NotYourTurn};
    for (player, act, reason) in [
        (other, answer(turn), NotYourTurn),
        (target, answer(turn + 1), NotYourTurn),
        (target, nonsense, InvalidPick),
        (target, Act::Help { turn }, CannotHelp),
        (other, Act::Help { turn: turn + 1 }, CannotHelp),
        (other, Act::Ready { turn }, NotYourTurn),
    ] {
        party.link(player).act(act).unwrap();
        assert_eq!(said(party.link(player)).await, refused(reason));
    }
    let (_, state) = party.answer(&asked, true).await;
    assert_eq!((state.hp, state.boss_life), (HP, 11));

    // The same answer again, a help and a "Continue" for another turn.
    for (player, act, reason) in [
        (target, answer(turn), NotYourTurn),
        (other, Act::Help { turn }, CannotHelp),
        (other, Act::Ready { turn: turn + 1 }, NotYourTurn),
    ] {
        party.link(player).act(act).unwrap();
        assert_eq!(said(party.link(player)).await, refused(reason));
    }
    party.go_on(turn).await;
    let next = party.turn().await;
    // All of the turn before, in the turn after.
    for (player, act, reason) in [
        (target, answer(turn), NotYourTurn),
        (next.target, answer(turn), NotYourTurn),
        (target, Act::Help { turn }, CannotHelp),
        (target, Act::Ready { turn }, NotYourTurn),
    ] {
        party.link(player).act(act).unwrap();
        assert_eq!(said(party.link(player)).await, refused(reason));
    }
    let (members, state) = party.answer(&next, true).await;
    assert_eq!((state.hp, state.boss_life), (HP, 10));
    assert!(members.iter().all(|member| member.helps == HELPS));
}

/// Two helps in the same moment take two options, both wrong. With two
/// options left, a third is refused.
#[tokio::test(start_paused = true)]
async fn two_helps_at_once_take_two_wrong_options() {
    let mut party = Party::new(4, setup()).await;
    let asked = party.start().await;
    let turn = asked.turn;
    assert_eq!(choices(&asked.view).len(), 4);
    let helpers = party.others(asked.target);
    assert_eq!(asked.helpers, helpers);
    // Both are in the group's inbox before it reads the first.
    for helper in &helpers[..2] {
        party.link(*helper).act(Act::Help { turn }).unwrap();
    }
    let mut removed = Vec::new();
    for (id, link) in (1u32..).zip(&mut party.links) {
        removed.clear();
        for (helped, by) in [&helpers[0], &helpers[1]].into_iter().enumerate() {
            let ServerMsg::GroupHelped {
                by: read,
                removed: option,
                can_help,
                ..
            } = said(link).await
            else {
                panic!("a help is told");
            };
            assert_eq!(read, *by);
            assert_ne!(option, right_pick(&asked.view));
            // After the first, whoever did not help yet still can.
            let may = helped == 0 && helpers[1..].contains(&PlayerId(id));
            assert_eq!(can_help, may);
            removed.push(option);
            let (members, _) = state(link).await;
            let member = members.iter().find(|member| member.id == *by).unwrap();
            assert_eq!(member.helps, HELPS - 1);
        }
        assert_ne!(removed[0], removed[1]);
    }
    party.link(helpers[2]).act(Act::Help { turn }).unwrap();
    let third = said(party.link(helpers[2])).await;
    assert_eq!(third, refused(GroupRefusal::CannotHelp));
    // An option that went cannot be picked, and costs nothing.
    let pick = removed.remove(0);
    party
        .link(asked.target)
        .act(Act::Answer { turn, pick })
        .unwrap();
    let gone = said(party.link(asked.target)).await;
    assert_eq!(gone, refused(GroupRefusal::InvalidPick));
    assert_eq!(party.answer(&asked, true).await.1.hp, HP);
}

/// The answer is in the inbox as the time ends: it counts, and the turn does
/// not end twice.
#[tokio::test(start_paused = true)]
async fn an_answer_that_waits_as_the_time_ends_counts() {
    // A `select!` that is not `biased` reads the inbox first by chance, half
    // of the times. Forty times in a row it cannot.
    for _ in 0..40 {
        answer_as_the_time_ends().await;
    }
}

async fn answer_as_the_time_ends() {
    let mut party = Party::new(2, setup()).await;
    let asked = party.start().await;
    let act = Act::Answer {
        turn: asked.turn,
        pick: right_pick(&asked.view),
    };
    // On this test's one thread the group cannot read it before the clock
    // moves, so it wakes up to both.
    party.link(asked.target).act(act).unwrap();
    tokio::time::advance(TURN).await;
    let told = Instant::now();
    for link in party.here() {
        assert!(matches!(
            said(link).await,
            ServerMsg::GroupResult { right: true, .. }
        ));
        state(link).await;
    }
    // And the result has all of its time.
    party.turn().await;
    assert_eq!(told.elapsed().as_secs(), RESULT.as_secs());
}

/// A member who plays and never reads is out when their queue is full; the
/// others win without them.
#[tokio::test(start_paused = true)]
async fn a_slow_member_is_out_of_the_fight_and_the_others_win() {
    const SLOW: PlayerId = PlayerId(3);
    let mut party = Party::new(3, setup()).await;
    let mut slow = party.links.pop().unwrap();
    party.links[0].start().unwrap();
    for link in &mut party.links {
        assert!(matches!(said(link).await, ServerMsg::BossStarted { .. }));
    }
    let mut here = 3;
    loop {
        // From one step to the next, whatever else is said: how many there
        // are, and a turn or the end.
        let mut asked = None;
        let mut over = 0;
        for link in &mut party.links {
            loop {
                match event(link).await {
                    Event::Say(ServerMsg::GroupTurn {
                        turn, target, view, ..
                    }) => {
                        asked = Some((turn, target, view));
                        break;
                    }
                    Event::Say(ServerMsg::GroupState { members, .. }) => here = members.len(),
                    Event::Over(end) => {
                        assert!(end.won && end.counted);
                        over += 1;
                        break;
                    }
                    _ => {}
                }
            }
        }
        let Some((turn, target, view)) = asked else {
            assert_eq!(over, 2);
            break;
        };
        let act = Act::Answer {
            turn,
            pick: right_pick(&view),
        };
        if target == SLOW {
            slow.act(act).unwrap();
        } else {
            party.link(target).act(act).unwrap();
        }
        for link in &party.links {
            link.act(Act::Ready { turn }).unwrap();
        }
        // They go by the clock: the slow one does not press "Continue".
    }
    assert_eq!(here, 2, "the slow member is out");
    // What was in the queue is still read, and then the news.
    for _ in 0..MEMBER_QUEUE {
        assert_ne!(
            event(&mut slow).await,
            Event::Say(refused(GroupRefusal::NoGroup))
        );
    }
    assert_eq!(said(&mut slow).await, refused(GroupRefusal::NoGroup));
    assert!(!slow.in_group());
}

/// Who was too slow is out before they know it. A "Continue" they send then
/// is not theirs to give: nobody hears of it.
#[tokio::test(start_paused = true)]
async fn a_slow_member_who_is_out_says_nothing() {
    let mut party = Party::new(3, setup()).await;
    let asked = party.start().await;
    let turn = asked.turn;
    party.answer(&asked, true).await;
    // With full health each coffee is refused, to them alone. They read none
    // of it, and the last refusal does not fit in their queue.
    let slow = party.links.pop().unwrap();
    for _ in 0..=MEMBER_QUEUE {
        slow.act(Act::Coffee).unwrap();
    }
    slow.act(Act::Ready { turn }).unwrap();
    party.links[0].act(Act::Ready { turn }).unwrap();
    for link in &mut party.links {
        assert_eq!(ids(&state(link).await.0), [1, 2]);
        let ready = vec![PlayerId(1)];
        assert_eq!(said(link).await, ServerMsg::GroupWaiting { turn, ready });
    }
}

/// During a fight nobody comes in, nobody is taken out and nothing starts;
/// a block does not end it either.
#[tokio::test(start_paused = true)]
async fn a_fight_going_on_is_closed() {
    let mut party = Party::new(2, setup()).await;
    let asked = party.start().await;
    let mut late = GroupLink::new(Arc::clone(&party.groups));
    let no = GroupRefusal::NotAvailable;
    assert_eq!(
        late.join(party.group, &party.arena, fighter(3)).await,
        Err(no.clone())
    );
    party.links[0].remove(PlayerId(2)).unwrap();
    assert_eq!(said(&mut party.links[0]).await, refused(no.clone()));
    party.links[0].start().unwrap();
    assert_eq!(said(&mut party.links[0]).await, refused(no));
    party.links[1].start().unwrap();
    let not_leader = refused(GroupRefusal::NotLeader);
    assert_eq!(said(&mut party.links[1]).await, not_leader);
    party.links[0].set_hides(HashSet::from([Who::Guest(PlayerId(2))]));
    assert_eq!(party.answer(&asked, true).await.0.len(), 2);
}

/// In a lobby there is nothing to answer, and without content nothing to
/// fight.
#[tokio::test(start_paused = true)]
async fn a_lobby_refuses_to_play_and_content_without_a_quiz_to_start() {
    let empty = FightSetup {
        catalog: None,
        ..setup()
    };
    let mut party = Party::new(2, empty).await;
    let turn = 1;
    for act in [Act::Help { turn }, Act::Coffee, Act::Ready { turn }] {
        party.links[1].act(act).unwrap();
        let no = refused(GroupRefusal::NotAvailable);
        assert_eq!(said(&mut party.links[1]).await, no);
    }
    party.links[0].start().unwrap();
    let no = refused(GroupRefusal::AssessmentUnavailable);
    assert_eq!(said(&mut party.links[0]).await, no);
    assert_eq!(party.sign_open(), Some(true));
}

/// The leader starts, and hears why there is no fight.
async fn no_fight(party: &mut Party, reason: GroupRefusal) {
    party.links[0].start().unwrap();
    assert_eq!(said(&mut party.links[0]).await, refused(reason));
    assert_eq!(party.sign_open(), Some(true));
}

/// The way in checks each player, and the start does again: with one who may
/// not fight, or content without this boss's quiz, the group stays a lobby.
#[tokio::test(start_paused = true)]
async fn a_player_who_may_not_fight_keeps_the_group_in_the_lobby() {
    // Player 2 finished no master.
    let mut party = Party::of(vec![fighter(1), player(2)], setup()).await;
    no_fight(&mut party, GroupRefusal::NotAvailable).await;

    let mut no_quiz = assessment();
    no_quiz.bosses.clear();
    let no_quiz = FightSetup {
        catalog: Some(Arc::new(Catalog::of_bosses(outline(), no_quiz))),
        ..setup()
    };
    let mut party = Party::new(2, no_quiz).await;
    no_fight(&mut party, GroupRefusal::AssessmentUnavailable).await;
}

/// On a track's second island an account may fight and a guest may not,
/// whatever they finished.
#[tokio::test(start_paused = true)]
async fn a_guest_does_not_fight_as_an_account() {
    let guard = BossId::new("guard").unwrap();
    // Another island comes before the boss's, with a boss of its own.
    let mut outline = outline();
    let islands = &mut outline.tracks[0].islands;
    let mut before = islands[0].clone();
    islands[0].order = 2;
    before.island = IslandRef::try_from("core/zero".to_string()).unwrap();
    before.masters.clear();
    before.bosses[0].id = guard.clone();
    before.bosses[0].requires.clear();
    islands.push(before);
    let setup = FightSetup {
        catalog: Some(Arc::new(Catalog::of_bosses(outline, assessment()))),
        ..setup()
    };
    let guest = |id: u32| {
        let mut guest = fighter(id);
        guest.progress.bosses.insert(guard.clone());
        guest
    };
    let account = |id: u32| Newcomer {
        who: Who::Account(i64::from(id)),
        ..guest(id)
    };

    let mut party = Party::of(vec![account(1), guest(2)], setup.clone()).await;
    no_fight(&mut party, GroupRefusal::NotAvailable).await;
    let mut party = Party::of(vec![account(1), account(2)], setup).await;
    party.start().await;
}

/// Everyone leaves in the middle of a fight: no sign, no entry, no task.
#[tokio::test(start_paused = true)]
async fn a_fight_everyone_left_leaves_nothing_behind() {
    let mut party = Party::new(4, setup()).await;
    let asked = party.start().await;
    party.answer(&asked, true).await;
    party.links.clear();
    nothing_left(&party.groups, &mut party.room).await;
}
