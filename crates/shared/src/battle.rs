//! The solo boss battle's state machine (M3 Task 14, ADR 033).
//!
//! The numbers are the Atlas's: the player has [`HP`] health and
//! [`COFFEES`] coffees; a coffee gives back [`COFFEE_HEAL`] health (never
//! above [`HP`]) without using the turn; a wrong answer costs
//! [`WRONG_COST`] health and puts the item back at the end of its queue; a
//! right one takes one life from the boss. The boss's life is the number of
//! phase 1 attacks plus phase 2 items. Health at 0 is a defeat; no items
//! left is a victory.
//!
//! The machine never sees an answer. It knows items only by their index
//! (`0..attacks` and `0..phase2`, in the order the server chose), and the
//! server tells it whether each answer was right. That keeps it pure and
//! safe to share with the client, and lets M8's group battle reuse it.
//!
//! [`Battle::with_coffees`], [`Battle::pass`], [`Battle::drop_phase2`] and
//! [`Battle::drop_coffee`] exist for that group battle ([`crate::group`]);
//! the solo fight never uses them directly.

use std::collections::VecDeque;
use std::fmt;

use serde::{Deserialize, Serialize};

/// The player's health at the start, and the most a coffee can bring.
pub const HP: u8 = 100;
/// Coffees per fight.
pub const COFFEES: u8 = 2;
/// Health one coffee gives back, up to [`HP`].
pub const COFFEE_HEAL: u8 = 50;
/// Health one wrong answer costs.
pub const WRONG_COST: u8 = 25;

/// The item the player must answer now: an index into the server's list
/// of phase 1 attacks or of phase 2 items.
// Book ch. 6 (enums with data): the phase and the index travel together,
// so the server's `match` cannot use an attack index as a phase 2 one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Turn {
    Attack(usize),
    Phase2(usize),
}

/// What one answer did.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    /// Right: the boss lost one life, and the fight goes on.
    Hit,
    /// Wrong: the player lost health, and the fight goes on.
    Hurt,
    /// Right, and it was the boss's last life.
    Won,
    /// Wrong, and the player's health reached 0.
    Lost,
}

/// The fight as the player sees it, sent after every change.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct BattleState {
    /// The player's health, from 0 to [`HP`].
    pub hp: u8,
    /// Coffees left.
    pub coffees: u8,
    /// Items still to answer right.
    pub boss_life: u32,
    /// The boss's full life: the items at the start, less any that a group
    /// dropped.
    pub total: u32,
    /// 1 while attacks are left, then 2.
    pub phase: u8,
}

/// Why a coffee was refused. Nothing changed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CoffeeRefused {
    /// No coffee is left.
    NoneLeft,
    /// Health is already full: a coffee would be wasted.
    FullHealth,
    /// The fight is over.
    Over,
}

// Book ch. 9 (error types): `Display` and `Error` make `CoffeeRefused` a
// proper error, usable with `?` and in messages.
impl fmt::Display for CoffeeRefused {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let text = match self {
            CoffeeRefused::NoneLeft => "no coffee left",
            CoffeeRefused::FullHealth => "health is already full",
            CoffeeRefused::Over => "the fight is over",
        };
        f.write_str(text)
    }
}

impl std::error::Error for CoffeeRefused {}

/// Why an item was not dropped. Nothing changed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DropRefused {
    /// It is the only item left: dropping it would win the fight.
    LastItem,
    /// No such item is in the phase 2 queue: it was answered right,
    /// dropped before, or never existed.
    NotWaiting,
    /// The fight is over.
    Over,
}

impl fmt::Display for DropRefused {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let text = match self {
            DropRefused::LastItem => "the last item of a fight cannot be dropped",
            DropRefused::NotWaiting => "the item is not waiting in phase 2",
            DropRefused::Over => "the fight is over",
        };
        f.write_str(text)
    }
}

impl std::error::Error for DropRefused {}

/// One fight against one boss.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Battle {
    hp: u8,
    coffees: u8,
    // Book ch. 8 (VecDeque): a double-ended queue. The item answered now
    // is at the front; a wrong answer moves it to the back with
    // `pop_front` and `push_back`, both cheap at either end.
    attacks: VecDeque<usize>,
    phase2: VecDeque<usize>,
    total: u32,
}

// Book ch. 5 (methods): the `impl` block gives `Battle` its methods. Those
// taking `&mut self` change the fight; `&self` ones only read it.
impl Battle {
    /// A fight with `attacks` phase 1 attacks and `phase2` phase 2 items,
    /// asked in index order (the server shuffles before it maps indexes to
    /// items).
    pub fn new(attacks: usize, phase2: usize) -> Battle {
        Battle::with_coffees(attacks, phase2, COFFEES)
    }

    /// The same fight with another number of coffees: a group has one per
    /// player.
    pub fn with_coffees(attacks: usize, phase2: usize, coffees: u8) -> Battle {
        Battle {
            hp: HP,
            coffees,
            attacks: (0..attacks).collect(),
            phase2: (0..phase2).collect(),
            total: u32::try_from(attacks + phase2).unwrap_or(u32::MAX),
        }
    }

    /// The item to answer now, or `None` once the fight is over.
    pub fn current(&self) -> Option<Turn> {
        if self.hp == 0 {
            return None;
        }
        // Book ch. 6 (Option combinators): the first attack if any is
        // left, otherwise the first phase 2 item, otherwise nothing.
        self.attacks
            .front()
            .map(|&i| Turn::Attack(i))
            .or_else(|| self.phase2.front().map(|&i| Turn::Phase2(i)))
    }

    /// Records the server's verdict on the current item. Once the fight is
    /// over, nothing changes and the end is said again.
    pub fn answer(&mut self, right: bool) -> Outcome {
        let queue = match self.current() {
            Some(Turn::Attack(_)) => &mut self.attacks,
            Some(Turn::Phase2(_)) => &mut self.phase2,
            None => return self.end(),
        };
        let item = queue.pop_front();
        if right {
            if self.attacks.is_empty() && self.phase2.is_empty() {
                Outcome::Won
            } else {
                Outcome::Hit
            }
        } else {
            // The item comes back at the end of its own queue.
            queue.extend(item);
            self.hp = self.hp.saturating_sub(WRONG_COST);
            if self.hp == 0 {
                Outcome::Lost
            } else {
                Outcome::Hurt
            }
        }
    }

    /// Moves the current item to the end of its queue with no damage: its
    /// player did not answer in time. Alone in its queue, it stays the
    /// current one. Once the fight is over, nothing changes.
    pub fn pass(&mut self) {
        let queue = match self.current() {
            Some(Turn::Attack(_)) => &mut self.attacks,
            Some(Turn::Phase2(_)) => &mut self.phase2,
            None => return,
        };
        // Book ch. 8 (VecDeque): turning the queue one place to the left
        // puts the front item at the back. The queue holds the current
        // item, so it is never empty here.
        queue.rotate_left(1);
    }

    /// Takes a phase 2 item out of the fight for good, so the boss has one
    /// life less, now and in its full life. The last item of the fight
    /// always stays: only an answer can win.
    ///
    /// The battle does not know which items a player has already seen. If
    /// `index` is the current item, the next one takes its place, so the
    /// caller must not drop an item that is on the screen.
    pub fn drop_phase2(&mut self, index: usize) -> Result<(), DropRefused> {
        if self.current().is_none() {
            return Err(DropRefused::Over);
        }
        // Book ch. 6 (let-else): keep the value if there is one, or leave
        // the function.
        let Some(place) = self.phase2.iter().position(|&i| i == index) else {
            return Err(DropRefused::NotWaiting);
        };
        if self.attacks.len() + self.phase2.len() == 1 {
            return Err(DropRefused::LastItem);
        }
        self.phase2.remove(place);
        self.total = self.total.saturating_sub(1);
        Ok(())
    }

    /// Takes one coffee away undrunk: its player left with it. With none
    /// left, nothing changes.
    pub fn drop_coffee(&mut self) {
        self.coffees = self.coffees.saturating_sub(1);
    }

    /// Drinks a coffee: gives back up to [`COFFEE_HEAL`] health, never
    /// above [`HP`], and returns how much it gave. It does not use the
    /// turn: the current item stays.
    pub fn coffee(&mut self) -> Result<u8, CoffeeRefused> {
        if self.current().is_none() {
            return Err(CoffeeRefused::Over);
        }
        if self.coffees == 0 {
            return Err(CoffeeRefused::NoneLeft);
        }
        if self.hp >= HP {
            return Err(CoffeeRefused::FullHealth);
        }
        let before = self.hp;
        self.hp = self.hp.saturating_add(COFFEE_HEAL).min(HP);
        self.coffees -= 1;
        Ok(self.hp - before)
    }

    /// How many items are left in the current phase's queue, the current
    /// one included: the attacks while any is left, then the phase 2
    /// items. A wrong answer keeps the count (the item goes back in).
    pub fn left_in_phase(&self) -> usize {
        if self.attacks.is_empty() {
            self.phase2.len()
        } else {
            self.attacks.len()
        }
    }

    /// The fight as the player sees it.
    pub fn state(&self) -> BattleState {
        let left = self.attacks.len() + self.phase2.len();
        BattleState {
            hp: self.hp,
            coffees: self.coffees,
            boss_life: u32::try_from(left).unwrap_or(u32::MAX),
            total: self.total,
            phase: if self.attacks.is_empty() { 2 } else { 1 },
        }
    }

    /// How a fight that is over ended.
    fn end(&self) -> Outcome {
        if self.hp == 0 {
            Outcome::Lost
        } else {
            Outcome::Won
        }
    }
}

// Book ch. 11 (unit tests): the rules are checked here, with no server.
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wrong_costs_25_and_requeues() {
        let mut battle = Battle::new(2, 0);
        assert_eq!(battle.current(), Some(Turn::Attack(0)));
        assert_eq!(battle.answer(false), Outcome::Hurt);
        assert_eq!(battle.state().hp, HP - WRONG_COST);
        // The Atlas number itself, so a change to the constant shows here.
        assert_eq!(HP - battle.state().hp, 25);
        // Attack 0 went to the back of the queue; the boss lost nothing.
        assert_eq!(battle.current(), Some(Turn::Attack(1)));
        assert_eq!(battle.state().boss_life, 2);
        assert_eq!(battle.answer(true), Outcome::Hit);
        assert_eq!(battle.current(), Some(Turn::Attack(0)));
    }

    #[test]
    fn right_takes_one_life() {
        let mut battle = Battle::new(2, 1);
        assert_eq!(battle.state().boss_life, 3);
        assert_eq!(battle.answer(true), Outcome::Hit);
        let state = battle.state();
        assert_eq!((state.boss_life, state.total, state.hp), (2, 3, HP));
    }

    #[test]
    fn phase_two_after_attacks() {
        let mut battle = Battle::new(1, 2);
        assert_eq!(battle.state().phase, 1);
        assert_eq!(battle.answer(true), Outcome::Hit);
        assert_eq!(battle.state().phase, 2);
        assert_eq!(battle.current(), Some(Turn::Phase2(0)));
        // A wrong phase 2 answer requeues in phase 2.
        assert_eq!(battle.answer(false), Outcome::Hurt);
        assert_eq!(battle.current(), Some(Turn::Phase2(1)));
    }

    #[test]
    fn zero_hp_loses() {
        let mut battle = Battle::new(1, 0);
        for _ in 0..3 {
            assert_eq!(battle.answer(false), Outcome::Hurt);
        }
        assert_eq!(battle.answer(false), Outcome::Lost);
        assert_eq!(battle.state().hp, 0);
        assert_eq!(battle.current(), None);
        // Over: nothing changes any more.
        assert_eq!(battle.answer(true), Outcome::Lost);
        assert_eq!(battle.state().boss_life, 1);
    }

    #[test]
    fn no_items_left_wins() {
        let mut battle = Battle::new(1, 1);
        assert_eq!(battle.answer(true), Outcome::Hit);
        assert_eq!(battle.answer(true), Outcome::Won);
        assert_eq!(battle.current(), None);
        assert_eq!(battle.state().boss_life, 0);
        assert_eq!(battle.answer(false), Outcome::Won);
        assert_eq!(battle.state().hp, HP);
    }

    #[test]
    fn coffee_heals_50_capped_and_keeps_turn() {
        let mut battle = Battle::new(3, 0);
        for _ in 0..3 {
            battle.answer(false);
        }
        assert_eq!(battle.state().hp, 25);
        let turn = battle.current();
        assert_eq!(battle.coffee(), Ok(COFFEE_HEAL));
        assert_eq!(battle.state().hp, 75);
        // The turn is not used: the same item is still to answer.
        assert_eq!(battle.current(), turn);
        // The second coffee gives only what fits under 100.
        assert_eq!(battle.coffee(), Ok(25));
        assert_eq!(battle.state().hp, HP);
        assert_eq!(battle.state().coffees, 0);
    }

    #[test]
    fn third_coffee_refused() {
        let mut battle = Battle::new(1, 0);
        for _ in 0..2 {
            battle.answer(false);
            assert!(battle.coffee().is_ok());
        }
        battle.answer(false);
        assert_eq!(battle.coffee(), Err(CoffeeRefused::NoneLeft));
        assert_eq!(battle.state().hp, HP - WRONG_COST);
    }

    #[test]
    fn coffee_refused_at_full_health() {
        let mut battle = Battle::new(1, 0);
        assert_eq!(battle.coffee(), Err(CoffeeRefused::FullHealth));
        assert_eq!(battle.state().coffees, COFFEES);
    }

    /// The items left in the current phase's queue: a wrong answer keeps
    /// the count, a right one lowers it, and phase 2 starts full.
    #[test]
    fn left_in_phase_counts_the_current_queue() {
        let mut battle = Battle::new(2, 3);
        assert_eq!(battle.left_in_phase(), 2);
        battle.answer(false);
        assert_eq!(battle.left_in_phase(), 2);
        battle.answer(true);
        assert_eq!(battle.left_in_phase(), 1);
        battle.answer(true);
        assert_eq!(battle.left_in_phase(), 3);
        battle.answer(true);
        assert_eq!(battle.left_in_phase(), 2);
    }

    #[test]
    fn new_is_a_fight_with_the_solo_coffees() {
        assert_eq!(Battle::new(3, 2), Battle::with_coffees(3, 2, 2));
        assert_eq!(Battle::with_coffees(3, 2, 4).state().coffees, 4);
    }

    #[test]
    fn pass_requeues_with_no_damage_in_each_phase() {
        let mut battle = Battle::new(2, 2);
        battle.pass();
        assert_eq!(battle.current(), Some(Turn::Attack(1)));
        assert_eq!(battle.answer(true), Outcome::Hit);
        // The passed attack came back before phase 2 began.
        assert_eq!(battle.current(), Some(Turn::Attack(0)));
        assert_eq!(battle.answer(true), Outcome::Hit);
        battle.pass();
        assert_eq!(battle.current(), Some(Turn::Phase2(1)));
        battle.pass();
        assert_eq!(battle.current(), Some(Turn::Phase2(0)));
        let state = battle.state();
        assert_eq!((state.hp, state.boss_life, state.total), (HP, 2, 4));
    }

    #[test]
    fn pass_keeps_an_item_alone_in_its_queue() {
        let mut battle = Battle::new(1, 1);
        battle.pass();
        assert_eq!(battle.current(), Some(Turn::Attack(0)));
        battle.answer(true);
        battle.pass();
        assert_eq!(battle.current(), Some(Turn::Phase2(0)));
    }

    #[test]
    fn pass_changes_nothing_once_over() {
        let mut lost = Battle::new(2, 0);
        for _ in 0..4 {
            lost.answer(false);
        }
        let before = lost.clone();
        lost.pass();
        assert_eq!(lost, before);

        let mut won = Battle::new(1, 0);
        won.answer(true);
        won.pass();
        assert_eq!(won.current(), None);
    }

    #[test]
    fn drop_phase2_lowers_life_and_total() {
        let mut battle = Battle::new(1, 3);
        assert_eq!(battle.drop_phase2(1), Ok(()));
        let state = battle.state();
        assert_eq!((state.boss_life, state.total, state.hp), (3, 3, HP));
        // Dropped once, it is no longer there to drop.
        assert_eq!(battle.drop_phase2(1), Err(DropRefused::NotWaiting));
        assert_eq!(battle.drop_phase2(9), Err(DropRefused::NotWaiting));
        assert_eq!(battle.state(), state);
        battle.answer(true);
        assert_eq!(battle.current(), Some(Turn::Phase2(0)));
        battle.answer(true);
        assert_eq!(battle.current(), Some(Turn::Phase2(2)));
    }

    #[test]
    fn dropping_the_current_item_moves_to_the_next() {
        let mut battle = Battle::new(0, 2);
        assert_eq!(battle.drop_phase2(0), Ok(()));
        assert_eq!(battle.current(), Some(Turn::Phase2(1)));
    }

    #[test]
    fn drop_phase2_never_ends_the_fight() {
        let mut battle = Battle::new(0, 2);
        assert_eq!(battle.drop_phase2(1), Ok(()));
        assert_eq!(battle.drop_phase2(0), Err(DropRefused::LastItem));
        assert_eq!(battle.current(), Some(Turn::Phase2(0)));
        // One attack left as well: the phase 2 item is not the last.
        let mut battle = Battle::new(1, 1);
        assert_eq!(battle.drop_phase2(0), Ok(()));
        assert_eq!(battle.answer(true), Outcome::Won);
        assert_eq!(battle.drop_phase2(0), Err(DropRefused::Over));
    }

    #[test]
    fn drop_phase2_refused_after_a_defeat() {
        let mut battle = Battle::new(0, 2);
        for _ in 0..4 {
            battle.answer(false);
        }
        assert_eq!(battle.drop_phase2(0), Err(DropRefused::Over));
        assert_eq!(battle.state().total, 2);
    }

    #[test]
    fn drop_coffee_stops_at_none() {
        let mut battle = Battle::with_coffees(1, 0, 1);
        battle.drop_coffee();
        assert_eq!(battle.state().coffees, 0);
        battle.drop_coffee();
        assert_eq!(battle.state().coffees, 0);
        assert_eq!(battle.state().hp, HP);
    }

    #[test]
    fn state_wire_format() {
        assert_eq!(
            serde_json::to_string(&Battle::new(1, 2).state()).unwrap(),
            r#"{"hp":100,"coffees":2,"boss_life":3,"total":3,"phase":1}"#
        );
    }
}
