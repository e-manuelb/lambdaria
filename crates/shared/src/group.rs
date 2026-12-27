//! The group boss battle's state machine (M8 Task 3).
//!
//! Two to four players fight one boss with one shared health. The boss's
//! numbers and queues are the solo fight's, [`Battle`]; this module adds
//! the people: whose turn it is, each one's helps and coffee, who left, and
//! who earned the victory.
//!
//! - Players are known by their **seat**, `0..players`, in the order they
//!   joined. Turns go round the seats and skip whoever left.
//! - A turn has a number, and whoever acts on a turn names it, so a message
//!   that comes late or twice changes nothing.
//! - A turn ends with an answer, a pass, or its player leaving. The next one
//!   starts only when the caller says so ([`GroupBattle::next_turn`]):
//!   between the two, the group reads the result.
//!
//! Like [`Battle`], the machine is blind to questions, options and right
//! answers. It has no clock and no randomness either: the caller measures
//! the time and draws the seat that starts.

use std::fmt;

use crate::battle::{Battle, BattleState, CoffeeRefused, Outcome, Turn};

/// The fewest players a group fight starts with.
pub const MIN_PLAYERS: usize = 2;
/// The most players in a group.
pub const MAX_PLAYERS: usize = 4;
/// Extra questions for each player after the first, and the most that go
/// away with a player who leaves.
pub const EXTRA_PER_PLAYER: usize = 3;
/// Helps each player has for the whole fight.
pub const HELPS: u8 = 2;
/// Turns of their own a player may miss in a row before leaving the group.
pub const PASSES_BEFORE_OUT: u8 = 2;
/// Seconds a player has to answer. The caller keeps the clock, and stops it
/// when only one player is left.
pub const TURN_SECS: u32 = 120;
/// Seconds the group has, at most, to read a result.
pub const RESULT_SECS: u32 = 30;
/// A help never leaves fewer options than this, or it would give the answer
/// away.
pub const MIN_OPTIONS: usize = 2;

/// Coffees in a group of `players`: one each. The solo fight has its own
/// number, [`COFFEES`](crate::battle::COFFEES).
pub fn coffees(players: usize) -> u8 {
    u8::try_from(players).unwrap_or(u8::MAX)
}

/// How many items the server chose for the fight.
// Book ch. 5 (structs): three `usize` arguments in a row are easy to swap by
// mistake; named fields are not.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GroupItems {
    /// Phase 1 attacks.
    pub attacks: usize,
    /// The boss's own phase 2 items.
    pub phase2: usize,
    /// Extra questions, asked after the boss's own phase 2 items. As a
    /// [`Turn::Phase2`], they have the indexes that follow: `phase2`,
    /// `phase2 + 1`...
    pub extras: usize,
}

/// One player of the group, as everyone in it may see them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Member {
    /// Whether the player is still in the fight.
    pub here: bool,
    /// Helps left.
    pub helps: u8,
    /// Whether the player still has their coffee.
    pub coffee: bool,
    /// Right answers so far. One is enough for a victory to count.
    pub rights: u32,
    /// Own turns missed in a row.
    passes: u8,
    /// The number of the last turn the player helped in.
    last_help: Option<u32>,
}

/// The turn being played.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GroupTurn {
    /// The turn's number, from 1. It never repeats in a fight.
    pub number: u32,
    /// The seat of the player who must answer.
    pub seat: usize,
    /// The item to answer.
    pub item: Turn,
}

/// What changed when a player left.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Left {
    /// Extra questions that went away with the player.
    pub dropped: usize,
    /// Whether it was the player's turn. The turn ended with no damage and
    /// no result to read, so the next one can start at once.
    pub ended_turn: bool,
    /// Players still in the fight. At 0 the fight is over, with no winner.
    pub players: usize,
}

/// What a passed turn did to the player who missed it.
// Book ch. 6 (enums with data): only the `Out` variant carries a `Left`, so
// nobody can read one that does not exist.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Passed {
    /// The player is still in the group.
    Stays,
    /// It was one missed turn too many: the player left the group.
    Out(Left),
}

/// Why a fight could not start.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StartRefused {
    /// Not between [`MIN_PLAYERS`] and [`MAX_PLAYERS`] players.
    Players,
    /// The seat that starts is not one of the group's.
    Seat,
}

impl fmt::Display for StartRefused {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let text = match self {
            StartRefused::Players => "a group has 2 to 4 players",
            StartRefused::Seat => "the first seat is not in the group",
        };
        f.write_str(text)
    }
}

impl std::error::Error for StartRefused {}

/// Why an action was refused. Nothing changed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GroupRefused {
    /// The fight is over: won, lost, or everyone left.
    Over,
    /// The player left the fight, or the seat never existed.
    NotHere,
    /// The turn named is not the one the action needs: it has ended, or has
    /// not started yet, or (for the next turn) is still being played.
    WrongTurn,
    /// It is another player's turn to answer.
    NotYourTurn,
    /// A help is for others, never for oneself.
    OwnTurn,
    /// The player already helped in this turn.
    AlreadyHelped,
    /// Every help of the player was spent.
    NoHelpsLeft,
    /// One option less would give the answer away.
    TooFewOptions,
    /// The player's coffee was drunk.
    NoCoffee,
    /// Health is already full: a coffee would be wasted.
    FullHealth,
}

impl fmt::Display for GroupRefused {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let text = match self {
            GroupRefused::Over => "the fight is over",
            GroupRefused::NotHere => "the player is not in the fight",
            GroupRefused::WrongTurn => "the action names the wrong turn",
            GroupRefused::NotYourTurn => "it is another player's turn",
            GroupRefused::OwnTurn => "a help is only for others",
            GroupRefused::AlreadyHelped => "one help per player in each turn",
            GroupRefused::NoHelpsLeft => "no help left",
            GroupRefused::TooFewOptions => "too few options to remove one",
            GroupRefused::NoCoffee => "no coffee left",
            GroupRefused::FullHealth => "health is already full",
        };
        f.write_str(text)
    }
}

impl std::error::Error for GroupRefused {}

// Book ch. 9 (the `?` operator): `?` calls `From` to turn the error of the
// inner battle into the one this module's functions return.
impl From<CoffeeRefused> for GroupRefused {
    fn from(refused: CoffeeRefused) -> GroupRefused {
        match refused {
            CoffeeRefused::NoneLeft => GroupRefused::NoCoffee,
            CoffeeRefused::FullHealth => GroupRefused::FullHealth,
            CoffeeRefused::Over => GroupRefused::Over,
        }
    }
}

/// One fight of a group against one boss.
// Book ch. 5 (structs): `GroupBattle` has a `Battle` inside and adds to it.
// Rust has no inheritance; a field and a few methods do the job.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GroupBattle {
    battle: Battle,
    /// By seat. Whoever leaves keeps their place here, so seats never move.
    members: Vec<Member>,
    /// The number of the latest turn.
    number: u32,
    /// Whose turn the latest one is, or was.
    seat: usize,
    /// Whether the latest turn is still being played.
    open: bool,
    /// Extra questions no turn has shown yet, as phase 2 indexes.
    unasked: Vec<usize>,
}

impl GroupBattle {
    /// Starts the fight with `players` players and opens turn 1, for the
    /// seat `start`, which the caller draws at random.
    pub fn new(
        players: usize,
        start: usize,
        items: GroupItems,
    ) -> Result<GroupBattle, StartRefused> {
        if !(MIN_PLAYERS..=MAX_PLAYERS).contains(&players) {
            return Err(StartRefused::Players);
        }
        if start >= players {
            return Err(StartRefused::Seat);
        }
        let member = Member {
            here: true,
            helps: HELPS,
            coffee: true,
            rights: 0,
            passes: 0,
            last_help: None,
        };
        let phase2 = items.phase2 + items.extras;
        let mut group = GroupBattle {
            battle: Battle::with_coffees(items.attacks, phase2, coffees(players)),
            members: vec![member; players],
            number: 0,
            seat: start,
            open: false,
            unasked: (items.phase2..phase2).collect(),
        };
        group.open_turn(start);
        Ok(group)
    }

    /// The turn being played, or `None` between two turns and once the
    /// fight is over.
    pub fn turn(&self) -> Option<GroupTurn> {
        if !self.open {
            return None;
        }
        // Book ch. 9 (`?` on an Option): no item means no turn either.
        let item = self.battle.current()?;
        Some(GroupTurn {
            number: self.number,
            seat: self.seat,
            item,
        })
    }

    /// Every player who started, by seat, with those who left.
    // Book ch. 4 (references): the caller gets a shared reference, so it can
    // read the members and never change them.
    pub fn members(&self) -> &[Member] {
        &self.members
    }

    /// The shared health, the coffees left and the boss's life.
    pub fn state(&self) -> BattleState {
        self.battle.state()
    }

    /// Items left in the current phase ([`Battle::left_in_phase`]).
    pub fn left_in_phase(&self) -> usize {
        self.battle.left_in_phase()
    }

    /// Whether the fight ended: won, lost, or everyone left.
    pub fn is_over(&self) -> bool {
        self.battle.current().is_none() || self.players_here() == 0
    }

    /// The seats whose victory counts: still here at the end, with at least
    /// one right answer. Empty until the boss is beaten.
    pub fn winners(&self) -> Vec<usize> {
        if self.battle.state().boss_life > 0 {
            return Vec::new();
        }
        // Book ch. 13 (iterators): `enumerate` pairs each member with their
        // seat; `filter` keeps the winners and `map` keeps only the seat.
        self.members
            .iter()
            .enumerate()
            .filter(|(_, member)| member.here && member.rights > 0)
            .map(|(seat, _)| seat)
            .collect()
    }

    /// Records the server's verdict on the answer `seat` gave to `turn`, and
    /// ends the turn. A wrong item goes to the end of its queue, for whoever
    /// is next when it comes back.
    pub fn answer(&mut self, seat: usize, turn: u32, right: bool) -> Result<Outcome, GroupRefused> {
        self.check_here(seat)?;
        self.check_turn(turn)?;
        if seat != self.seat {
            return Err(GroupRefused::NotYourTurn);
        }
        let member = &mut self.members[seat];
        member.passes = 0;
        if right {
            member.rights += 1;
        }
        self.open = false;
        Ok(self.battle.answer(right))
    }

    /// Ends `turn` with no answer, because its time ended. Nobody is hurt
    /// and the item goes to the end of its queue. A player who misses
    /// [`PASSES_BEFORE_OUT`] of their own turns in a row leaves the group.
    pub fn pass(&mut self, turn: u32) -> Result<Passed, GroupRefused> {
        if self.is_over() {
            return Err(GroupRefused::Over);
        }
        self.check_turn(turn)?;
        let member = &mut self.members[self.seat];
        member.passes += 1;
        if member.passes >= PASSES_BEFORE_OUT {
            // Leaving ends the turn too.
            return Ok(Passed::Out(self.remove(self.seat)));
        }
        self.end_unanswered();
        Ok(Passed::Stays)
    }

    /// Spends one of `seat`'s helps on another player's `turn`, and returns
    /// how many they have left. The caller then removes a wrong option.
    ///
    /// `options_left` is how many options the turn still shows. A question
    /// without options (click the line) has 0, so it is refused too.
    pub fn help(
        &mut self,
        seat: usize,
        turn: u32,
        options_left: usize,
    ) -> Result<u8, GroupRefused> {
        self.check_here(seat)?;
        self.check_turn(turn)?;
        if seat == self.seat {
            return Err(GroupRefused::OwnTurn);
        }
        let member = &mut self.members[seat];
        if member.last_help == Some(turn) {
            return Err(GroupRefused::AlreadyHelped);
        }
        if member.helps == 0 {
            return Err(GroupRefused::NoHelpsLeft);
        }
        if options_left <= MIN_OPTIONS {
            return Err(GroupRefused::TooFewOptions);
        }
        member.helps -= 1;
        member.last_help = Some(turn);
        Ok(member.helps)
    }

    /// Drinks `seat`'s own coffee for the shared health, and returns how
    /// much it gave. It names no turn: anyone may drink at any moment of the
    /// fight, and having one coffee makes a doubled message harmless.
    pub fn coffee(&mut self, seat: usize) -> Result<u8, GroupRefused> {
        self.check_here(seat)?;
        if !self.members[seat].coffee {
            return Err(GroupRefused::NoCoffee);
        }
        let healed = self.battle.coffee()?;
        self.members[seat].coffee = false;
        Ok(healed)
    }

    /// Takes `seat` out of the fight for good, with their coffee if it was
    /// not drunk and up to [`EXTRA_PER_PLAYER`] extra questions no turn has
    /// shown yet. It never ends a fight that still has a player. Once the
    /// fight is over it is refused, so the winners stay as they were.
    pub fn leave(&mut self, seat: usize) -> Result<Left, GroupRefused> {
        self.check_here(seat)?;
        Ok(self.remove(seat))
    }

    /// Starts the turn after `ended`, for the next seat still here. Refused
    /// while `ended` is being played, and when a later turn has started: a
    /// second call, or a late timer, never skips anyone.
    pub fn next_turn(&mut self, ended: u32) -> Result<GroupTurn, GroupRefused> {
        if self.is_over() {
            return Err(GroupRefused::Over);
        }
        if self.open || ended != self.number {
            return Err(GroupRefused::WrongTurn);
        }
        let players = self.members.len();
        // The remainder (`%`) goes back to seat 0 after the last one. The
        // last step comes back to the same seat, for a player left alone.
        let seat = (1..=players)
            .map(|step| (self.seat + step) % players)
            .find(|&seat| self.members[seat].here)
            .ok_or(GroupRefused::Over)?;
        self.open_turn(seat);
        self.turn().ok_or(GroupRefused::Over)
    }

    fn players_here(&self) -> usize {
        self.members.iter().filter(|member| member.here).count()
    }

    /// Checks that the fight goes on and that `seat` is still in it.
    fn check_here(&self, seat: usize) -> Result<(), GroupRefused> {
        if self.is_over() {
            return Err(GroupRefused::Over);
        }
        // `get` gives `None` for a seat that does not exist, where
        // `self.members[seat]` would panic.
        match self.members.get(seat) {
            Some(member) if member.here => Ok(()),
            _ => Err(GroupRefused::NotHere),
        }
    }

    /// Checks that `turn` is the one being played.
    fn check_turn(&self, turn: u32) -> Result<(), GroupRefused> {
        if self.open && turn == self.number {
            Ok(())
        } else {
            Err(GroupRefused::WrongTurn)
        }
    }

    /// Opens the next turn for `seat`. Its item is asked from now on.
    fn open_turn(&mut self, seat: usize) {
        self.seat = seat;
        self.number += 1;
        self.open = true;
        if let Some(Turn::Phase2(item)) = self.battle.current() {
            self.unasked.retain(|&extra| extra != item);
        }
    }

    /// Ends the turn being played with no damage.
    fn end_unanswered(&mut self) {
        self.battle.pass();
        self.open = false;
    }

    /// Takes a player who is here out of the fight.
    fn remove(&mut self, seat: usize) -> Left {
        let ended_turn = self.open && seat == self.seat;
        if ended_turn {
            self.end_unanswered();
        }
        let member = &mut self.members[seat];
        member.here = false;
        if member.coffee {
            member.coffee = false;
            self.battle.drop_coffee();
        }
        let mut dropped = 0;
        while dropped < EXTRA_PER_PLAYER {
            // The latest ones go first, so the order of the others stays.
            let Some(extra) = self.unasked.last().copied() else {
                break;
            };
            // Refused for the last item of the fight: that one stays.
            if self.battle.drop_phase2(extra).is_err() {
                break;
            }
            self.unasked.pop();
            dropped += 1;
        }
        Left {
            dropped,
            ended_turn,
            players: self.players_here(),
        }
    }
}

// Book ch. 11 (unit tests): the rules are checked here, with no server.
#[cfg(test)]
mod tests {
    use super::*;
    use crate::battle::HP;

    /// A fight that seat 0 starts.
    fn group(players: usize, attacks: usize, phase2: usize, extras: usize) -> GroupBattle {
        let items = GroupItems {
            attacks,
            phase2,
            extras,
        };
        GroupBattle::new(players, 0, items).unwrap()
    }

    /// The player whose turn it is answers, and the next turn starts if the
    /// fight goes on.
    fn play(group: &mut GroupBattle, right: bool) -> Outcome {
        let turn = group.turn().unwrap();
        let outcome = group.answer(turn.seat, turn.number, right).unwrap();
        if !group.is_over() {
            group.next_turn(turn.number).unwrap();
        }
        outcome
    }

    fn seat_now(group: &GroupBattle) -> usize {
        group.turn().unwrap().seat
    }

    #[test]
    fn starts_only_with_two_to_four_players() {
        let items = GroupItems {
            attacks: 8,
            phase2: 4,
            extras: 3,
        };
        for players in [0, 1, 5] {
            let refused = GroupBattle::new(players, 0, items);
            assert_eq!(refused, Err(StartRefused::Players));
        }
        for players in 2..=4 {
            assert!(GroupBattle::new(players, players - 1, items).is_ok());
            let refused = GroupBattle::new(players, players, items);
            assert_eq!(refused, Err(StartRefused::Seat));
        }
    }

    #[test]
    fn turns_go_round_from_the_start_seat() {
        let items = GroupItems {
            attacks: 9,
            phase2: 0,
            extras: 0,
        };
        let mut group = GroupBattle::new(3, 2, items).unwrap();
        for (number, seat) in [(1, 2), (2, 0), (3, 1), (4, 2)] {
            let turn = group.turn().unwrap();
            assert_eq!((turn.number, turn.seat), (number, seat));
            play(&mut group, true);
        }
    }

    #[test]
    fn turns_skip_who_left() {
        let mut group = group(4, 9, 0, 0);
        group.leave(1).unwrap();
        group.leave(2).unwrap();
        assert_eq!(seat_now(&group), 0);
        play(&mut group, true);
        assert_eq!(seat_now(&group), 3);
        play(&mut group, true);
        assert_eq!(seat_now(&group), 0);
    }

    #[test]
    fn a_requeued_item_goes_to_whoever_is_next() {
        let mut group = group(2, 1, 0, 0);
        assert_eq!(play(&mut group, false), Outcome::Hurt);
        let turn = group.turn().unwrap();
        assert_eq!((turn.seat, turn.item), (1, Turn::Attack(0)));
        // A passed one too.
        assert_eq!(group.pass(turn.number), Ok(Passed::Stays));
        let turn = group.next_turn(turn.number).unwrap();
        assert_eq!((turn.seat, turn.item), (0, Turn::Attack(0)));
        assert_eq!(group.state().hp, 75);
    }

    /// Plays the usual boss (8 attacks, 4 questions): first `mistakes` wrong
    /// answers, drinking a coffee whenever one more would lose, then only
    /// right ones. Returns the end and the right answers it took.
    fn play_usual_boss(players: usize, mistakes: u32) -> (Outcome, u32) {
        let mut group = group(players, 8, 4, EXTRA_PER_PLAYER * (players - 1));
        for _ in 0..mistakes {
            if group.state().hp == 25 {
                let with_coffee = group.members().iter().position(|m| m.coffee);
                if let Some(seat) = with_coffee {
                    assert_eq!(group.coffee(seat), Ok(50));
                }
            }
            if play(&mut group, false) == Outcome::Lost {
                return (Outcome::Lost, 0);
            }
        }
        let mut rights = 1;
        while play(&mut group, true) == Outcome::Hit {
            rights += 1;
        }
        (Outcome::Won, rights)
    }

    /// The table of the plan's question 2, played: the boss's life, the
    /// coffees, and the most mistakes a group can make and still win.
    #[test]
    fn numbers_grow_with_the_group() {
        for (players, life, coffees, mistakes) in [(2, 15, 2, 7), (3, 18, 3, 9), (4, 21, 4, 11)] {
            let start = group(players, 8, 4, EXTRA_PER_PLAYER * (players - 1)).state();
            assert_eq!(
                (start.hp, start.boss_life, start.total, start.coffees),
                (HP, life, life, coffees)
            );
            assert_eq!(play_usual_boss(players, mistakes), (Outcome::Won, life));
            assert_eq!(play_usual_boss(players, mistakes + 1), (Outcome::Lost, 0));
        }
        // The table's first row, the solo fight.
        let solo = Battle::new(8, 4).state();
        assert_eq!((solo.boss_life, solo.coffees), (12, 2));
    }

    #[test]
    fn late_and_doubled_messages_change_nothing() {
        let mut group = group(2, 5, 0, 0);
        // Turn 1 is still being played: the next one cannot start.
        assert_eq!(group.next_turn(1), Err(GroupRefused::WrongTurn));
        assert_eq!(group.answer(1, 1, true), Err(GroupRefused::NotYourTurn));
        assert_eq!(group.answer(0, 1, true), Ok(Outcome::Hit));

        // The group reads the result: no turn is being played.
        let reading = group.clone();
        assert_eq!(group.turn(), None);
        assert_eq!(group.answer(0, 1, true), Err(GroupRefused::WrongTurn));
        assert_eq!(group.answer(1, 2, true), Err(GroupRefused::WrongTurn));
        assert_eq!(group.pass(1), Err(GroupRefused::WrongTurn));
        assert_eq!(group.help(1, 1, 4), Err(GroupRefused::WrongTurn));
        assert_eq!(group.next_turn(0), Err(GroupRefused::WrongTurn));
        assert_eq!(group, reading);

        // Turn 2 started: whatever names turn 1 came late.
        assert_eq!(group.next_turn(1).unwrap().number, 2);
        let playing = group.clone();
        assert_eq!(group.next_turn(1), Err(GroupRefused::WrongTurn));
        assert_eq!(group.answer(1, 1, false), Err(GroupRefused::WrongTurn));
        assert_eq!(group.pass(1), Err(GroupRefused::WrongTurn));
        assert_eq!(group.help(0, 1, 4), Err(GroupRefused::WrongTurn));
        assert_eq!(group, playing);

        // The clock ended turn 2 just before its answer came.
        assert_eq!(group.pass(2), Ok(Passed::Stays));
        assert_eq!(group.answer(1, 2, false), Err(GroupRefused::WrongTurn));
        assert_eq!(group.state().hp, HP);
    }

    #[test]
    fn helps_are_for_others_and_once_per_turn() {
        let mut group = group(3, 9, 0, 0);
        assert_eq!(group.help(0, 1, 4), Err(GroupRefused::OwnTurn));
        assert_eq!(group.help(1, 1, 4), Ok(1));
        assert_eq!(group.help(1, 1, 3), Err(GroupRefused::AlreadyHelped));
        // Another player may still help in the same turn.
        assert_eq!(group.help(2, 1, 3), Ok(1));
        let helps: Vec<u8> = group.members().iter().map(|m| m.helps).collect();
        assert_eq!(helps, [2, 1, 1]);
    }

    #[test]
    fn a_third_help_is_refused() {
        let mut group = group(2, 9, 0, 0);
        // Seat 1 helps on turns 1 and 3, both of seat 0.
        assert_eq!(group.help(1, 1, 4), Ok(1));
        play(&mut group, true);
        play(&mut group, true);
        assert_eq!(group.help(1, 3, 4), Ok(0));
        play(&mut group, true);
        play(&mut group, true);
        assert_eq!(group.help(1, 5, 4), Err(GroupRefused::NoHelpsLeft));
    }

    #[test]
    fn a_help_leaves_at_least_two_options() {
        let mut group = group(2, 9, 0, 0);
        // 0 is a question with no options, such as "click the line".
        for options_left in [2, 1, 0] {
            let refused = group.help(1, 1, options_left);
            assert_eq!(refused, Err(GroupRefused::TooFewOptions));
        }
        // The refusals cost nothing, and 3 options are enough.
        assert_eq!(group.help(1, 1, 3), Ok(1));
    }

    #[test]
    fn two_missed_turns_in_a_row_take_a_player_out() {
        let mut group = group(2, 5, 0, 3);
        assert_eq!(group.pass(1), Ok(Passed::Stays));
        assert_eq!(group.next_turn(1).unwrap().seat, 1);
        // Seat 1's answer does not reset seat 0's count.
        play(&mut group, true);
        assert_eq!(seat_now(&group), 0);
        let left = Left {
            dropped: 3,
            ended_turn: true,
            players: 1,
        };
        assert_eq!(group.pass(3), Ok(Passed::Out(left)));
        assert!(!group.members()[0].here);
        assert_eq!(group.next_turn(3).unwrap().seat, 1);
        assert_eq!(group.state().hp, HP);
    }

    #[test]
    fn an_answer_resets_the_missed_turns() {
        let mut group = group(2, 5, 0, 0);
        group.pass(1).unwrap();
        group.next_turn(1).unwrap();
        play(&mut group, true);
        // Turn 3: seat 0 answers, and a wrong answer resets as well.
        play(&mut group, false);
        play(&mut group, true);
        assert_eq!(seat_now(&group), 0);
        assert_eq!(group.pass(5), Ok(Passed::Stays));
    }

    #[test]
    fn leaving_on_ones_own_turn_ends_it_with_no_damage() {
        let mut group = group(3, 2, 2, 6);
        let left = Left {
            dropped: 3,
            ended_turn: true,
            players: 2,
        };
        assert_eq!(group.leave(0), Ok(left));
        assert_eq!(group.turn(), None);
        let state = group.state();
        assert_eq!((state.hp, state.total, state.coffees), (HP, 7, 2));
        // The item goes to the end of its queue, as in a passed turn.
        let turn = group.next_turn(1).unwrap();
        assert_eq!((turn.seat, turn.item), (1, Turn::Attack(1)));
        play(&mut group, true);
        let turn = group.turn().unwrap();
        assert_eq!((turn.seat, turn.item), (2, Turn::Attack(0)));
    }

    #[test]
    fn leaving_while_the_group_reads_a_result() {
        let mut group = group(3, 5, 0, 0);
        group.answer(0, 1, true).unwrap();
        // Both the one who answered and the one who would be next leave.
        assert!(!group.leave(0).unwrap().ended_turn);
        assert!(!group.leave(1).unwrap().ended_turn);
        assert_eq!(group.turn(), None);
        assert_eq!(group.next_turn(1).unwrap().seat, 2);
    }

    #[test]
    fn who_left_cannot_act_any_more() {
        let mut group = group(3, 5, 0, 0);
        group.answer(0, 1, false).unwrap();
        group.next_turn(1).unwrap();
        group.leave(0).unwrap();
        let before = group.clone();
        // Seat 9 never existed; it is refused in the same way.
        for seat in [0, 9] {
            assert_eq!(group.answer(seat, 2, true), Err(GroupRefused::NotHere));
            assert_eq!(group.help(seat, 2, 4), Err(GroupRefused::NotHere));
            assert_eq!(group.coffee(seat), Err(GroupRefused::NotHere));
            assert_eq!(group.leave(seat), Err(GroupRefused::NotHere));
        }
        assert_eq!(group, before);
    }

    #[test]
    fn each_leaver_takes_at_most_three_extras() {
        let mut group = group(4, 8, 4, 9);
        for (seat, total) in [(1, 18), (2, 15), (3, 12)] {
            assert_eq!(group.leave(seat).unwrap().dropped, 3);
            assert_eq!(group.state().total, total);
            assert_eq!(group.state().boss_life, total);
        }
        // Alone, with the solo boss and one coffee; the turn goes on.
        assert_eq!(seat_now(&group), 0);
        assert_eq!(group.state().coffees, 1);
        // No extra is left for the last one.
        let left = Left {
            dropped: 0,
            ended_turn: true,
            players: 0,
        };
        assert_eq!(group.leave(0), Ok(left));
    }

    #[test]
    fn everyone_leaving_ends_the_fight_with_no_winner() {
        let mut group = group(2, 5, 0, 0);
        play(&mut group, true);
        group.leave(0).unwrap();
        group.leave(1).unwrap();
        assert!(group.is_over());
        assert_eq!(group.turn(), None);
        assert_eq!(group.next_turn(2), Err(GroupRefused::Over));
        assert_eq!(group.leave(1), Err(GroupRefused::Over));
        assert!(group.winners().is_empty());
    }

    #[test]
    fn an_extra_already_shown_stays() {
        // Turn 1 is the boss's question 0; the extras are 1, 2 and 3.
        let mut group = group(2, 0, 1, 3);
        // Wrong: question 0 waits at the end, so extra 1 is not the last item
        // of the fight. Only having been shown protects it.
        play(&mut group, false);
        let turn = group.turn().unwrap();
        assert_eq!((turn.seat, turn.item), (1, Turn::Phase2(1)));
        // Seat 1 is reading extra 1, so only 2 and 3 go.
        assert_eq!(group.leave(0).unwrap().dropped, 2);
        assert_eq!(group.turn(), Some(turn));
        assert_eq!(group.state().boss_life, 2);
    }

    #[test]
    fn an_extra_that_was_only_next_can_go() {
        let mut group = group(2, 0, 1, 3);
        // Wrong: question 0 waits behind the three extras.
        group.answer(0, 1, false).unwrap();
        // Extra 1 is at the front, but no turn has shown it.
        assert_eq!(group.leave(1).unwrap().dropped, 3);
        let turn = group.next_turn(1).unwrap();
        assert_eq!((turn.seat, turn.item), (0, Turn::Phase2(0)));
        assert_eq!(group.state().total, 1);
    }

    #[test]
    fn leaving_never_wins_the_fight() {
        let mut group = group(2, 0, 1, 3);
        group.answer(0, 1, true).unwrap();
        // Only the three extras are left: one of them has to stay.
        assert_eq!(group.leave(1).unwrap().dropped, 2);
        let state = group.state();
        assert_eq!((state.boss_life, state.total), (1, 2));
        assert!(!group.is_over());
        assert_eq!(group.next_turn(1).unwrap().item, Turn::Phase2(1));
        assert_eq!(play(&mut group, true), Outcome::Won);
        assert_eq!(group.winners(), [0]);
    }

    #[test]
    fn each_player_drinks_their_own_coffee_once() {
        let mut group = group(3, 5, 0, 0);
        // Refused at full health, and the coffee is kept.
        assert_eq!(group.coffee(1), Err(GroupRefused::FullHealth));
        play(&mut group, false);
        play(&mut group, false);
        play(&mut group, false);
        assert_eq!(group.state().hp, 25);
        let turn = group.turn();
        assert_eq!(group.coffee(1), Ok(50));
        assert_eq!(group.coffee(1), Err(GroupRefused::NoCoffee));
        // It does not use the turn, and the others keep theirs.
        assert_eq!(group.turn(), turn);
        assert_eq!(group.state().coffees, 2);
        assert_eq!(group.coffee(2), Ok(25));
        assert_eq!(group.state().coffees, 1);
    }

    #[test]
    fn a_leaver_takes_only_a_coffee_not_drunk() {
        let mut group = group(3, 5, 0, 0);
        play(&mut group, false);
        assert_eq!(group.coffee(1), Ok(25));
        assert_eq!(group.state().coffees, 2);
        // Seat 1 drank theirs: nothing more to take.
        group.leave(1).unwrap();
        assert_eq!(group.state().coffees, 2);
        // Seat 2 leaves with theirs; seat 0 still has one.
        group.leave(2).unwrap();
        assert_eq!(group.state().coffees, 1);
        group.next_turn(2).unwrap();
        play(&mut group, false);
        assert_eq!(group.coffee(0), Ok(25));
    }

    #[test]
    fn victory_counts_for_who_is_here_and_got_one_right() {
        let mut group = group(3, 3, 0, 0);
        play(&mut group, true); // seat 0
        play(&mut group, false); // seat 1
        play(&mut group, true); // seat 2
        group.leave(2).unwrap();
        assert!(group.winners().is_empty());
        assert_eq!(play(&mut group, true), Outcome::Won);
        // Seat 1 had no right answer, and seat 2 left.
        assert_eq!(group.winners(), [0]);
        // The end is final: a late leave does not take the victory.
        assert_eq!(group.leave(0), Err(GroupRefused::Over));
        assert_eq!(group.coffee(0), Err(GroupRefused::Over));
        assert_eq!(group.next_turn(4), Err(GroupRefused::Over));
        assert_eq!(group.winners(), [0]);
    }

    #[test]
    fn a_defeat_has_no_winner() {
        let mut group = group(2, 2, 0, 0);
        play(&mut group, true);
        for _ in 0..3 {
            assert_eq!(play(&mut group, false), Outcome::Hurt);
        }
        assert_eq!(play(&mut group, false), Outcome::Lost);
        assert!(group.is_over());
        assert_eq!(group.turn(), None);
        assert!(group.winners().is_empty());
    }

    /// The caller stops the clock for a player alone. If a pass still comes,
    /// the rules are the same as in a group.
    #[test]
    fn a_player_alone_keeps_getting_the_turns() {
        let mut group = group(2, 1, 0, 0);
        group.leave(1).unwrap();
        assert_eq!(group.pass(1), Ok(Passed::Stays));
        let turn = group.next_turn(1).unwrap();
        assert_eq!((turn.number, turn.seat), (2, 0));
        assert_eq!(turn.item, Turn::Attack(0));
        let left = Left {
            dropped: 0,
            ended_turn: true,
            players: 0,
        };
        assert_eq!(group.pass(2), Ok(Passed::Out(left)));
        assert!(group.is_over());
    }

    /// A small seeded random number generator (xorshift64), so the sample
    /// is the same on every run without adding a dependency.
    struct Rng(u64);

    impl Rng {
        fn below(&mut self, n: usize) -> usize {
            self.0 ^= self.0 << 13;
            self.0 ^= self.0 >> 7;
            self.0 ^= self.0 << 17;
            (self.0 % n as u64) as usize
        }
    }

    /// One random action, sometimes by the wrong player or on an old turn.
    /// Returns whether it was accepted.
    fn random_action(group: &mut GroupBattle, rng: &mut Rng) -> bool {
        // Seat 4 does not exist in any group.
        let any_seat = rng.below(MAX_PLAYERS + 1);
        let seat = if rng.below(4) == 0 {
            any_seat
        } else {
            group.seat
        };
        let old = u32::from(rng.below(5) == 0);
        let turn = group.number - old;
        match rng.below(20) {
            0..=6 => {
                let right = rng.below(3) > 0;
                group.answer(seat, turn, right).is_ok()
            }
            7..=8 => group.pass(turn).is_ok(),
            9..=10 => group.help(any_seat, turn, rng.below(9)).is_ok(),
            11..=12 => group.coffee(any_seat).is_ok(),
            13 => {
                let life = group.state().boss_life;
                let accepted = group.leave(any_seat).is_ok();
                assert!(life == 0 || group.state().boss_life > 0);
                accepted
            }
            _ => group.next_turn(turn).is_ok(),
        }
    }

    /// Whatever the players do, the numbers stay in range, a refusal changes
    /// nothing, and the fight can still be finished.
    #[test]
    fn random_actions_keep_the_fight_consistent() {
        for seed in 1..=200 {
            let mut rng = Rng(seed);
            let players = MIN_PLAYERS + rng.below(3);
            let items = GroupItems {
                attacks: rng.below(6),
                phase2: 1 + rng.below(4),
                extras: rng.below(10),
            };
            let start = rng.below(players);
            let mut group = GroupBattle::new(players, start, items).unwrap();
            for _ in 0..80 {
                let before = group.clone();
                if !random_action(&mut group, &mut rng) {
                    assert_eq!(group, before, "seed {seed}");
                }
                let state = group.state();
                assert!(state.hp <= HP, "seed {seed}: {state:?}");
                assert!(state.boss_life <= state.total, "seed {seed}: {state:?}");
                assert!(state.total <= before.state().total, "seed {seed}");
                let coffees = group.members().iter().filter(|m| m.coffee).count();
                assert_eq!(usize::from(state.coffees), coffees, "seed {seed}");
                if let Some(turn) = group.turn() {
                    assert!(group.members()[turn.seat].here, "seed {seed}");
                }
            }
            if group.is_over() {
                continue;
            }
            // Still going on: right answers alone finish it, one per life.
            if group.turn().is_none() {
                group.next_turn(group.number).unwrap();
            }
            for _ in 1..group.state().boss_life {
                assert_eq!(play(&mut group, true), Outcome::Hit, "seed {seed}");
            }
            assert_eq!(play(&mut group, true), Outcome::Won, "seed {seed}");
        }
    }
}
