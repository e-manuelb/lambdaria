//! The fight of a boss group, inside the group's task (M8 Task 7).
//!
//! `boss::group::GroupFight` judges the answers and keeps the rules. This
//! module gives it what it lacks: who sits where, the clock, and the
//! messages for each member.
//!
//! A command or the clock changes the fight and sends its news. Then
//! [`Lobby::settle`] brings the rest up to date, whatever happened: who left
//! gives up their seat, a turn that lost its player ends, the next one
//! starts. So a member who leaves by any path is handled in one place, and
//! the group is never stuck waiting for them.
//!
//! The victory is not saved here: this task never waits for the database.
//! Each connection saves its own when it reads [`Event::Over`] (ADR 062).

use std::sync::Arc;
use std::time::Duration;

use lambdaria_shared::battle::Outcome;
use lambdaria_shared::content::Lang;
use lambdaria_shared::group::{MIN_PLAYERS, Passed};
use lambdaria_shared::protocol::{
    BattleState, BossId, BossPick, BossRefusal, GroupRefusal, PlayerId, ServerMsg,
};
use tokio::time::Instant;

use super::{Event, Lobby, Member};
use crate::boss::group::{AnswerRefused, GroupFight, GroupStartRefused};
use crate::content::store::Catalog;
use crate::safety::Who;
use crate::study::{Player, Rng};
use crate::ws;

/// What a group needs from its server and its room to fight.
#[derive(Debug, Clone)]
pub(crate) struct FightSetup {
    pub(crate) catalog: Option<Arc<Catalog>>,
    /// The room's language, which everyone in the fight reads.
    pub(crate) lang: Lang,
    /// How long a turn stays open.
    pub(crate) turn: Duration,
    /// How long the group reads a result, at most.
    pub(crate) result: Duration,
}

/// What a member does in a fight.
#[derive(Debug)]
pub(crate) enum Act {
    Answer {
        turn: u32,
        pick: BossPick,
    },
    Help {
        turn: u32,
    },
    Coffee,
    /// "Continue", after the result of `turn`.
    Ready {
        turn: u32,
    },
}

/// How a fight ended for one member. Their connection saves the victory if
/// it `counted`, and then tells them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct FightOver {
    pub(crate) boss: BossId,
    pub(crate) won: bool,
    pub(crate) counted: bool,
    pub(crate) state: BattleState,
}

/// A fight going on. It is made anew for each fight, so nothing of one is
/// left in the next.
#[derive(Debug)]
pub(super) struct Fighting {
    fight: GroupFight,
    /// The player of each seat, also after they left: seats never move.
    seats: Vec<PlayerId>,
    /// The number of the latest turn.
    turn: u32,
    stage: Stage,
    /// When the latest turn, or the reading of its result, ends. `None` for
    /// a turn of the last player left.
    // Book ch. 17 (async): an instant, not a duration. The task goes back to
    // waiting after every message, and a duration would start again.
    deadline: Option<Instant>,
    /// Turns nobody answered in time, for the log.
    passed: u32,
}

/// Where the latest turn is.
#[derive(Debug)]
enum Stage {
    /// Nobody was told of it yet.
    New,
    /// Everyone was told. It is being played, unless it just ended with no
    /// result to read: its time ended, or its player left.
    Told,
    /// Its result is being read, and these players pressed "Continue".
    Reading(Vec<PlayerId>),
}

impl Fighting {
    pub(super) fn deadline(&self) -> Option<Instant> {
        self.deadline
    }

    pub(super) fn state(&self) -> BattleState {
        self.fight.battle().state()
    }

    fn seat_of(&self, player: PlayerId) -> Option<usize> {
        self.seats.iter().position(|id| *id == player)
    }

    /// The helps and the coffee `player` has left, and whether a victory
    /// counts for them already. `None` for who is not in the fight.
    pub(super) fn left_of(&self, player: PlayerId) -> Option<(u8, bool, bool)> {
        let member = self.fight.battle().members().get(self.seat_of(player)?)?;
        Some((member.helps, member.coffee, member.rights > 0))
    }

    /// Starts the turn after the latest one; `false` if the rules refuse.
    fn next_turn(&mut self) -> bool {
        if self.fight.next_turn(self.turn).is_err() {
            return false;
        }
        self.turn += 1;
        self.stage = Stage::New;
        true
    }

    /// One line per fight: counts only, never a name, an id or a pick.
    pub(super) fn log(&self) {
        let state = self.state();
        let end = if state.boss_life == 0 {
            "won"
        } else if state.hp == 0 {
            "lost"
        } else {
            // Everyone left before the end.
            "abandoned"
        };
        tracing::info!(
            end,
            players = self.seats.len(),
            passed = self.passed,
            "ended a boss group fight"
        );
    }
}

impl Lobby {
    /// The leader `by` starts a fight of everyone here.
    pub(super) fn start(&mut self, by: PlayerId) -> Result<(), GroupRefusal> {
        if self.leader() != Some(by) {
            return Err(GroupRefusal::NotLeader);
        }
        if self.fighting.is_some() {
            return Err(GroupRefusal::NotAvailable);
        }
        if self.members.len() < MIN_PLAYERS {
            return Err(GroupRefusal::NeedTwo);
        }
        let fight = self.new_fight().map_err(|refused| {
            // Not by the way in: each one was checked there, and progress
            // only grows. The log has a count only (ADR 062): the refusal
            // names a seat and what its player did not finish.
            tracing::warn!(players = self.members.len(), "a boss group could not fight");
            match refused {
                GroupStartRefused::Boss(_) => GroupRefusal::AssessmentUnavailable,
                GroupStartRefused::Group(_) | GroupStartRefused::Player { .. } => {
                    GroupRefusal::NotAvailable
                }
            }
        })?;
        let started = ServerMsg::BossStarted {
            boss: self.boss.clone(),
            state: fight.battle().state(),
            lines: fight.lines().cloned(),
        };
        self.fighting = Some(Fighting {
            fight,
            seats: self.members.iter().map(|m| m.player.id).collect(),
            turn: 1,
            stage: Stage::New,
            deadline: None,
            passed: 0,
        });
        tracing::info!(players = self.members.len(), "started a boss group fight");
        self.say(|_| Event::Say(started.clone()));
        Ok(())
    }

    /// The fight of the members here, in the order they joined. Their
    /// progress and tracks are those they came in with: this task does not
    /// read the database, and progress only grows, so who could fight then
    /// still can. A master finished in another tab since then gives no
    /// technique in this group; leaving and joining again does.
    fn new_fight(&self) -> Result<GroupFight, GroupStartRefused> {
        // Book ch. 9 (the `?` operator): `?` also turns the solo fight's
        // refusal into this function's error.
        let catalog = self
            .setup
            .catalog
            .as_ref()
            .ok_or(BossRefusal::AssessmentUnavailable)?;
        let outline = catalog
            .rules_outline()
            .ok_or(BossRefusal::AssessmentUnavailable)?;
        let players: Vec<Player<'_>> = self
            .members
            .iter()
            .map(|Member { player, .. }| match player.who {
                Who::Account(_) => Player::Account {
                    progress: &player.progress,
                    track: player.track,
                },
                Who::Guest(_) => Player::Guest(&player.progress),
            })
            .collect();
        GroupFight::start(
            outline,
            catalog.assessment(),
            |master| catalog.lesson_view(master, self.setup.lang),
            &self.boss,
            &players,
            self.setup.lang,
            Rng::new(ws::shuffle_seed()),
        )
    }

    /// Does what a member asks of the fight. Everything late, repeated or out
    /// of place is refused by the rules and changes nothing.
    pub(super) fn act(&mut self, by: PlayerId, act: Act) -> Result<(), GroupRefusal> {
        // Whoever left still has a seat, and may have sent this before.
        let here = self.members.iter().any(|m| m.player.id == by);
        let fighting = self.fighting.as_mut().filter(|_| here);
        let fighting = fighting.ok_or(GroupRefusal::NotAvailable)?;
        let seat = fighting.seat_of(by).ok_or(GroupRefusal::NotAvailable)?;
        match act {
            Act::Answer { turn, pick } => self.answer(by, seat, turn, pick),
            Act::Help { turn } => {
                let helped = fighting.fight.help(seat, turn);
                let helped = helped.map_err(|_| GroupRefusal::CannotHelp)?;
                let can_help = self.who_can_help();
                self.stale = true;
                self.say(|m| {
                    Event::Say(ServerMsg::GroupHelped {
                        turn,
                        by,
                        removed: helped.removed.clone(),
                        can_help: can_help.contains(&m.player.id),
                    })
                });
                Ok(())
            }
            Act::Coffee => {
                let drunk = fighting.fight.coffee(seat);
                drunk.map_err(|_| GroupRefusal::NoCoffee)?;
                let state = fighting.state();
                self.stale = true;
                self.say(|_| Event::Say(ServerMsg::GroupCoffeeDrunk { by, state }));
                Ok(())
            }
            Act::Ready { turn } => {
                // Book ch. 6 (let-else): only while a result is being read.
                let Stage::Reading(ready) = &mut fighting.stage else {
                    return Err(GroupRefusal::NotYourTurn);
                };
                if turn != fighting.turn {
                    return Err(GroupRefusal::NotYourTurn);
                }
                // Pressed twice: they are waiting already.
                if ready.contains(&by) {
                    return Ok(());
                }
                ready.push(by);
                let ready = ready.clone();
                self.say(|_| {
                    Event::Say(ServerMsg::GroupWaiting {
                        turn,
                        ready: ready.clone(),
                    })
                });
                Ok(())
            }
        }
    }

    /// Judges an answer and tells everyone the result. The connection of the
    /// player who answered also learns which question it was, for a report
    /// about it (ADR 050).
    fn answer(
        &mut self,
        by: PlayerId,
        seat: usize,
        turn: u32,
        pick: BossPick,
    ) -> Result<(), GroupRefusal> {
        let fighting = self.fighting.as_mut().ok_or(GroupRefusal::NotAvailable)?;
        let answered =
            fighting
                .fight
                .answer(seat, turn, &pick)
                .map_err(|refused| match refused {
                    AnswerRefused::InvalidPick => GroupRefusal::InvalidPick,
                    AnswerRefused::Fight(_) => GroupRefusal::NotYourTurn,
                })?;
        fighting.stage = Stage::Reading(Vec::new());
        fighting.deadline = match answered.outcome {
            Outcome::Hit | Outcome::Hurt => Some(Instant::now() + self.setup.result),
            // `settle` ends the fight at once.
            Outcome::Won | Outcome::Lost => None,
        };
        let result = ServerMsg::GroupResult {
            turn,
            by,
            pick,
            right: answered.verdict.right,
            reveal: answered.verdict.reveal,
            why: answered.verdict.why,
            state: fighting.state(),
        };
        self.stale = true;
        self.say(|m| match &answered.question {
            Some(question) if m.player.id == by => Event::Judged {
                result: result.clone(),
                question: question.clone(),
            },
            _ => Event::Say(result.clone()),
        });
        Ok(())
    }

    /// The deadline came: the open turn passes, or the reading ends.
    pub(super) fn time_up(&mut self) {
        let Some(fighting) = &mut self.fighting else {
            return;
        };
        // It fires once; the next turn sets its own.
        fighting.deadline = None;
        if let Stage::Reading(_) = fighting.stage {
            fighting.next_turn();
            return;
        }
        let Some(now) = fighting.fight.battle().turn() else {
            return;
        };
        let (turn, target) = (now.number, fighting.seats[now.seat]);
        let Ok(passed) = fighting.fight.pass(turn) else {
            return;
        };
        fighting.passed += 1;
        if let Passed::Out(_) = passed
            && let Some(member) = self.take(target)
        {
            // Their last message, and only theirs. If it does not fit, the
            // queue still ends, which their connection tells them.
            let _ = member.events.try_send(Event::Say(ServerMsg::GroupRefused {
                reason: GroupRefusal::Away,
                line: None,
            }));
            self.stale = true;
        }
        self.say(|_| Event::Say(ServerMsg::GroupPassed { turn, by: target }));
    }

    /// Takes whoever is no longer a member out of the fight.
    pub(super) fn empty_seats(&mut self) {
        let Some(fighting) = &mut self.fighting else {
            return;
        };
        for (seat, player) in fighting.seats.iter().enumerate() {
            if self.members.iter().any(|m| m.player.id == *player) {
                continue;
            }
            // Refused for who had left before, and once the fight is over.
            let _ = fighting.fight.leave(seat);
            if let Stage::Reading(ready) = &mut fighting.stage {
                ready.retain(|id| id != player);
            }
        }
    }

    /// Takes the fight one step on, if nobody has to act first: its end, the
    /// next turn, or the news of a turn. `false` when it waits for a player
    /// or for the clock.
    pub(super) fn move_on(&mut self) -> bool {
        let Some(fighting) = &mut self.fighting else {
            return false;
        };
        if fighting.fight.battle().is_over() {
            self.finish();
            return true;
        }
        if fighting.fight.battle().turn().is_some() {
            if let Stage::New = fighting.stage {
                self.tell_turn();
                return true;
            }
            // The last player left has no clock, also when the others left in
            // the middle of the turn.
            if self.members.len() == 1 {
                fighting.deadline = None;
            }
            return false;
        }
        if let Stage::Reading(ready) = &fighting.stage
            && self.members.iter().any(|m| !ready.contains(&m.player.id))
        {
            return false;
        }
        fighting.next_turn()
    }

    /// Tells everyone the turn that just started, and starts its clock.
    fn tell_turn(&mut self) {
        let can_help = self.who_can_help();
        let clock = (self.members.len() > 1).then_some(self.setup.turn);
        let Some(fighting) = &mut self.fighting else {
            return;
        };
        fighting.stage = Stage::Told;
        fighting.deadline = clock.map(|time| Instant::now() + time);
        let Some(asked) = fighting.fight.turn() else {
            return;
        };
        let target = fighting.seats[asked.seat];
        let seconds = clock.map(|time| u32::try_from(time.as_secs()).unwrap_or(u32::MAX));
        self.say(|m| {
            Event::Say(ServerMsg::GroupTurn {
                turn: asked.turn,
                target,
                seconds,
                view: asked.view.clone(),
                n: asked.n,
                of: asked.of,
                phase: asked.phase,
                can_help: can_help.contains(&m.player.id),
                lender: asked.lender.as_ref().map(|id| id.as_str().to_string()),
            })
        });
    }

    /// The players who could help in the turn played now.
    fn who_can_help(&self) -> Vec<PlayerId> {
        let Some(fighting) = &self.fighting else {
            return Vec::new();
        };
        // Book ch. 13 (iterators): each player with their seat, keeping the
        // seats that may help.
        fighting
            .seats
            .iter()
            .enumerate()
            .filter(|(seat, _)| fighting.fight.can_help_from(*seat))
            .map(|(_, player)| *player)
            .collect()
    }

    /// The fight was won or lost: each member hears how it ended for them,
    /// and the group is a lobby again.
    fn finish(&mut self) {
        // Book ch. 6 (Option): `take` leaves `None` behind, so everything of
        // this fight (turn, clock, who is ready) goes away with it.
        let Some(fighting) = self.fighting.take() else {
            return;
        };
        let state = fighting.state();
        let won = state.boss_life == 0;
        fighting.log();
        let winners = fighting.fight.battle().winners();
        self.stale = true;
        self.say(|m| {
            let seat = fighting.seat_of(m.player.id);
            Event::Over(FightOver {
                boss: fighting.fight.boss().clone(),
                won,
                counted: seat.is_some_and(|seat| winners.contains(&seat)),
                state,
            })
        });
    }
}

#[cfg(test)]
mod tests;
