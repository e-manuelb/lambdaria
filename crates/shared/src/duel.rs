//! The quiz duel's state machine (M6 Task 3).
//!
//! Two players, side [`Side::A`] and [`Side::B`], ban and pick topics
//! ([`Draft`]), then play [`ROUNDS`] rounds ([`Duel`]). A queue duel
//! changes both ratings ([`rating::after`]).
//!
//! The machine is the server's referee. It never sees a question or an
//! option: it knows topics by their index and is told only whether an
//! answer was right. It has no clock and draws no random numbers either:
//! the server passes in how long an answer took, says when a time is up,
//! and hands over the random choices (which account is A, the order of the
//! topics, what a player who ran out of time gets). No method of a
//! [`Duel`], nor its `Debug` text, tells whether an answer was right before
//! its round is closed.

use std::fmt;
use std::time::Duration;

/// Rounds in a duel.
pub const ROUNDS: u8 = 7;
/// Seconds to answer a round.
pub const ROUND_SECS: u64 = 30;
/// Seconds the result of a round is shown before the next one.
pub const PAUSE_SECS: u64 = 5;
/// Seconds for one ban or pick.
pub const STEP_SECS: u64 = 15;
/// The most topics the server shows for bans and picks.
pub const TOPICS_SHOWN: usize = 8;
/// With fewer topics in common than this, there is no duel.
pub const MIN_TOPICS: usize = 3;
/// With fewer topics than this there are no bans or picks: one for each of
/// the six steps of the draft.
pub const TOPICS_TO_PICK: usize = 6;
/// The longest question a duel may ask, in words, in either language.
pub const MAX_WORDS: usize = 60;
/// Rounds in a row without an answer that lose the duel.
pub const MISSED_IN_A_ROW: u8 = 3;
/// When a player reaches [`MISSED_IN_A_ROW`], an opponent silent for at
/// least this many rounds in a row is not playing either.
const ALSO_SILENT: u8 = MISSED_IN_A_ROW - 1;

/// Points for a right answer, before the bonus for speed.
const RIGHT_POINTS: u32 = 100;
/// The bonus for an answer that took no time at all.
const SPEED_POINTS: u32 = 100;

/// One of the two players. The server decides at random who is A.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    A,
    B,
}

impl Side {
    /// The opponent.
    pub const fn other(self) -> Side {
        match self {
            Side::A => Side::B,
            Side::B => Side::A,
        }
    }

    /// The player's place in the `[_; 2]` arrays.
    const fn index(self) -> usize {
        match self {
            Side::A => 0,
            Side::B => 1,
        }
    }
}

/// How a duel between two accounts starts, by the topics they share.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Opening {
    /// Fewer than [`MIN_TOPICS`]: no duel.
    TooFew,
    /// No bans or picks: all of these many topics are used.
    UseAll(usize),
    /// The server draws `shown` topics and the players ban and pick.
    Draft { shown: usize },
}

/// What `shared` topics in common lead to.
pub fn opening(shared: usize) -> Opening {
    // Book ch. 19 (match guards): the arms are tried in order, so each
    // one only has to name its upper limit.
    match shared {
        n if n < MIN_TOPICS => Opening::TooFew,
        n if n < TOPICS_TO_PICK => Opening::UseAll(n),
        n => Opening::Draft {
            shown: n.min(TOPICS_SHOWN),
        },
    }
}

/// The topic of each round: the chosen ones in the order the server
/// shuffled them, again and again. `None` with fewer than [`MIN_TOPICS`].
pub fn round_topics(order: &[usize]) -> Option<[usize; ROUNDS as usize]> {
    if order.len() < MIN_TOPICS {
        return None;
    }
    // Book ch. 4 (slices): `order` borrows the caller's topics; the result
    // is a new array, built by asking for each index in turn.
    Some(std::array::from_fn(|round| order[round % order.len()]))
}

/// What a draft step does with its topic.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    /// The topic is out of the duel.
    Ban,
    /// The topic is in the duel.
    Pick,
}

/// The six steps: each player bans one topic and picks two.
const STEPS: [(Side, Action); TOPICS_TO_PICK] = [
    (Side::A, Action::Ban),
    (Side::B, Action::Ban),
    (Side::A, Action::Pick),
    (Side::B, Action::Pick),
    (Side::B, Action::Pick),
    (Side::A, Action::Pick),
];

/// The bans at the start of [`STEPS`].
const BANS: usize = 2;

/// The step being played now.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Step {
    /// From 0 to 5. A choice names it, so that a message sent twice cannot
    /// use up the next step too.
    pub number: u8,
    /// Whose turn it is.
    pub side: Side,
    /// Ban or pick.
    pub action: Action,
}

/// Why a ban or pick was refused. Nothing changed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DraftRefused {
    /// A draft needs [`TOPICS_TO_PICK`] to [`TOPICS_SHOWN`] topics.
    TopicCount,
    /// All steps are done.
    Finished,
    /// The message or timer is for another step.
    StaleStep,
    /// It is the other player's turn.
    NotYourTurn,
    /// No topic has this index.
    UnknownTopic,
    /// The topic is already banned or picked.
    UsedTopic,
}

// Book ch. 9 (error types): `Display` and `Error` make an enum a proper
// error, usable with `?` and in messages.
impl fmt::Display for DraftRefused {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            DraftRefused::TopicCount => "wrong number of topics for a draft",
            DraftRefused::Finished => "the draft is over",
            DraftRefused::StaleStep => "that step is not being played",
            DraftRefused::NotYourTurn => "it is the other player's turn",
            DraftRefused::UnknownTopic => "no such topic",
            DraftRefused::UsedTopic => "the topic is already taken",
        })
    }
}

impl std::error::Error for DraftRefused {}

/// The bans and picks, over topics `0..topics`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Draft {
    topics: usize,
    // The topic taken by each step done so far. Its length is therefore
    // the number of the current step, and the two can never disagree.
    taken: Vec<usize>,
    // Who gave the duel up during the bans and picks.
    left: Option<Side>,
}

impl Draft {
    /// A draft over the `topics` the server shows.
    pub fn new(topics: usize) -> Result<Draft, DraftRefused> {
        // Book ch. 3 (ranges): `..=` includes both ends.
        if !(TOPICS_TO_PICK..=TOPICS_SHOWN).contains(&topics) {
            return Err(DraftRefused::TopicCount);
        }
        Ok(Draft {
            topics,
            taken: Vec::new(),
            left: None,
        })
    }

    /// The step to play, or `None` once the draft is done or given up.
    pub fn current(&self) -> Option<Step> {
        if self.left.is_some() {
            return None;
        }
        let &(side, action) = STEPS.get(self.taken.len())?;
        Some(Step {
            number: self.taken.len() as u8,
            side,
            action,
        })
    }

    /// `side` gives the duel up during the bans and picks. Returns the
    /// ending this call caused, or `None` if no step was left to play.
    pub fn leave(&mut self, side: Side) -> Option<Ending> {
        self.current()?;
        self.left = Some(side);
        Some(Ending::Forfeit {
            winner: side.other(),
        })
    }

    /// Whether no step is left to play.
    pub fn is_done(&self) -> bool {
        self.current().is_none()
    }

    /// `side` bans or picks `topic` as step number `step`.
    pub fn choose(&mut self, side: Side, step: u8, topic: usize) -> Result<(), DraftRefused> {
        if self.step(step)?.side != side {
            return Err(DraftRefused::NotYourTurn);
        }
        if topic >= self.topics {
            return Err(DraftRefused::UnknownTopic);
        }
        if self.taken.contains(&topic) {
            return Err(DraftRefused::UsedTopic);
        }
        self.taken.push(topic);
        Ok(())
    }

    /// The time of step number `step` is over: a free topic is taken for
    /// the player, the one `random` points at. Returns it.
    pub fn time_out(&mut self, step: u8, random: usize) -> Result<usize, DraftRefused> {
        self.step(step)?;
        // Book ch. 13 (iterators): `filter` keeps the free topics and
        // `collect` gathers them so they can be indexed.
        let free: Vec<usize> = (0..self.topics)
            .filter(|topic| !self.taken.contains(topic))
            .collect();
        // Never empty: there are at least as many topics as steps.
        let topic = free[random % free.len()];
        self.taken.push(topic);
        Ok(topic)
    }

    /// The banned topics so far.
    pub fn banned(&self) -> &[usize] {
        &self.taken[..self.taken.len().min(BANS)]
    }

    /// The picked topics so far, in the order they were picked.
    pub fn picked(&self) -> &[usize] {
        &self.taken[self.taken.len().min(BANS)..]
    }

    /// The current step, if it is number `number`.
    fn step(&self, number: u8) -> Result<Step, DraftRefused> {
        let step = self.current().ok_or(DraftRefused::Finished)?;
        if step.number != number {
            return Err(DraftRefused::StaleStep);
        }
        Ok(step)
    }
}

/// How a duel ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ending {
    /// The higher total after [`ROUNDS`] rounds.
    Won(Side),
    /// Equal totals.
    Draw,
    /// The other player left, or missed [`MISSED_IN_A_ROW`] rounds.
    Forfeit { winner: Side },
    /// The duel counts for nobody: both stopped playing, or the server
    /// called it off.
    Cancelled,
}

impl Ending {
    /// The result for the rating, or `None` if the duel does not count.
    pub fn outcome(self) -> Option<rating::Outcome> {
        match self {
            // Book ch. 19 (or-patterns): two variants, one arm, the same
            // binding name in both.
            Ending::Won(winner) | Ending::Forfeit { winner } => Some(rating::Outcome::Won(winner)),
            Ending::Draw => Some(rating::Outcome::Draw),
            Ending::Cancelled => None,
        }
    }
}

/// One player's answer to one round.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Answer {
    /// The server's verdict.
    pub right: bool,
    /// Points it gave.
    pub points: u32,
}

/// A closed round, the only place where verdicts come out. Arrays hold A
/// first, then B.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RoundReport {
    /// From 0 to [`ROUNDS`] - 1.
    pub round: u8,
    /// `None` for a player who did not answer.
    pub answers: [Option<Answer>; 2],
    /// The totals after this round.
    pub score: [u32; 2],
    /// Set if this round ended the duel.
    pub ending: Option<Ending>,
}

/// Why an answer or a timer was refused. Nothing changed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AnswerRefused {
    /// The duel is over.
    Over,
    /// The message or timer is for another round.
    WrongRound,
    /// The round is closed and the next one is not open yet.
    RoundClosed,
    /// The first answer is final.
    AlreadyAnswered,
    /// It arrived after the round's time.
    TooLate,
}

impl fmt::Display for AnswerRefused {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            AnswerRefused::Over => "the duel is over",
            AnswerRefused::WrongRound => "that round is not being played",
            AnswerRefused::RoundClosed => "the round is closed",
            AnswerRefused::AlreadyAnswered => "already answered",
            AnswerRefused::TooLate => "the time was over",
        })
    }
}

impl std::error::Error for AnswerRefused {}

/// A new round was asked for outside the pause between rounds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NotBetweenRounds;

impl fmt::Display for NotBetweenRounds {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("not between two rounds")
    }
}

impl std::error::Error for NotBetweenRounds {}

/// Where the duel is.
// Book ch. 6 (enums for state): a duel is in exactly one of these, so
// "over and waiting for answers" cannot even be written down.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Stage {
    /// A round is open for answers.
    Open,
    /// The pause after a round.
    Pause,
    Over(Ending),
}

/// The rounds of one duel.
#[derive(Clone, PartialEq, Eq)]
pub struct Duel {
    round_time: Duration,
    stage: Stage,
    round: u8,
    // The open round's answers, hidden until it closes.
    answers: [Option<Answer>; 2],
    score: [u32; 2],
    // Rounds in a row without an answer.
    silent: [u8; 2],
    // The closed rounds each player did not get right.
    missed: [Vec<u8>; 2],
}

// Book ch. 10 (traits): `Debug` is written by hand instead of derived, so
// that a `{:?}` in a log line cannot print the open round's verdicts.
impl fmt::Debug for Duel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Duel")
            .field("stage", &self.stage)
            .field("round", &self.round)
            .field("answered", &self.answers.map(|answer| answer.is_some()))
            .field("score", &self.score)
            // `..` in the output: there are fields not shown.
            .finish_non_exhaustive()
    }
}

// Book ch. 5 (methods): the fields are private, so these methods are the
// only way to change a duel, and each one checks the rules.
impl Duel {
    /// A duel with round 0 open. `round_time` is [`ROUND_SECS`] in the
    /// game; tests of the server make it shorter.
    pub fn new(round_time: Duration) -> Duel {
        Duel {
            round_time,
            stage: Stage::Open,
            round: 0,
            answers: [None; 2],
            score: [0; 2],
            silent: [0; 2],
            missed: [Vec::new(), Vec::new()],
        }
    }

    /// The round open now, or the last one closed.
    pub fn round(&self) -> u8 {
        self.round
    }

    /// Whether the duel is in the pause between two rounds.
    pub fn between_rounds(&self) -> bool {
        self.stage == Stage::Pause
    }

    /// How the duel ended, if it did.
    pub fn ending(&self) -> Option<Ending> {
        match self.stage {
            Stage::Over(ending) => Some(ending),
            Stage::Open | Stage::Pause => None,
        }
    }

    /// The player's total over the closed rounds.
    pub fn score(&self, side: Side) -> u32 {
        self.score[side.index()]
    }

    /// Whether `side` has answered the current round: all the opponent may
    /// know while it is open.
    pub fn has_answered(&self, side: Side) -> bool {
        self.answers[side.index()].is_some()
    }

    /// The closed rounds `side` answered wrong or not at all.
    pub fn missed(&self, side: Side) -> &[u8] {
        &self.missed[side.index()]
    }

    /// Takes `side`'s answer to `round`, `elapsed` after the server sent
    /// the question. Returns the closed round if this was the second
    /// answer, and `None` while the other player may still answer.
    pub fn answer(
        &mut self,
        side: Side,
        round: u8,
        right: bool,
        elapsed: Duration,
    ) -> Result<Option<RoundReport>, AnswerRefused> {
        self.open_round(round)?;
        if self.has_answered(side) {
            return Err(AnswerRefused::AlreadyAnswered);
        }
        if elapsed > self.round_time {
            return Err(AnswerRefused::TooLate);
        }
        self.answers[side.index()] = Some(Answer {
            right,
            points: points(right, elapsed, self.round_time),
        });
        if self.has_answered(side.other()) {
            Ok(Some(self.close()))
        } else {
            Ok(None)
        }
    }

    /// The time of `round` is over: it closes with whatever was answered.
    pub fn time_up(&mut self, round: u8) -> Result<RoundReport, AnswerRefused> {
        self.open_round(round)?;
        Ok(self.close())
    }

    /// Ends the pause: opens the next round and returns its number.
    pub fn next_round(&mut self) -> Result<u8, NotBetweenRounds> {
        if self.stage != Stage::Pause {
            return Err(NotBetweenRounds);
        }
        self.stage = Stage::Open;
        self.round += 1;
        self.answers = [None; 2];
        Ok(self.round)
    }

    /// `side` gives up, in a round or in a pause. Returns the ending this
    /// call caused, or `None` if the duel was already over.
    pub fn leave(&mut self, side: Side) -> Option<Ending> {
        if self.ending().is_some() {
            return None;
        }
        let ending = Ending::Forfeit {
            winner: side.other(),
        };
        self.stage = Stage::Over(ending);
        Some(ending)
    }

    /// The server calls the duel off, in a round or in a pause. Returns the
    /// ending this call caused, or `None` if the duel was already over.
    pub fn cancel(&mut self) -> Option<Ending> {
        if self.ending().is_some() {
            return None;
        }
        self.stage = Stage::Over(Ending::Cancelled);
        self.ending()
    }

    /// Call it right after a closed round, with who is connected (A, then
    /// B). A duel that round ended counts for nobody when both are gone,
    /// or when the winner by the other's silence is gone. Returns the
    /// ending that holds, if the duel is over.
    ///
    /// Not for [`Duel::leave`]: whoever leaves loses, whatever the other's
    /// connection does.
    pub fn settle(&mut self, connected: [bool; 2]) -> Option<Ending> {
        let ending = self.ending()?;
        // Book ch. 6 (`match` guards): the guard adds a condition to an arm.
        let nobody_to_win = match ending {
            Ending::Forfeit { winner } => !connected[winner.index()],
            Ending::Won(_) | Ending::Draw if connected == [false, false] => true,
            Ending::Won(_) | Ending::Draw | Ending::Cancelled => false,
        };
        if nobody_to_win {
            self.stage = Stage::Over(Ending::Cancelled);
        }
        self.ending()
    }

    /// Checks that `round` is the one open for answers.
    fn open_round(&self, round: u8) -> Result<(), AnswerRefused> {
        if self.ending().is_some() {
            Err(AnswerRefused::Over)
        } else if round != self.round {
            Err(AnswerRefused::WrongRound)
        } else if self.stage == Stage::Pause {
            Err(AnswerRefused::RoundClosed)
        } else {
            Ok(())
        }
    }

    /// Counts the open round and decides what comes next.
    fn close(&mut self) -> RoundReport {
        for side in [Side::A, Side::B] {
            let i = side.index();
            // Book ch. 6 (`match` on `Option`): no answer and a wrong one
            // both miss the question, but only silence counts to three.
            match self.answers[i] {
                Some(answer) => {
                    self.score[i] += answer.points;
                    self.silent[i] = 0;
                    if !answer.right {
                        self.missed[i].push(self.round);
                    }
                }
                None => {
                    self.silent[i] += 1;
                    self.missed[i].push(self.round);
                }
            }
        }
        self.stage = self.after_round();
        RoundReport {
            round: self.round,
            answers: self.answers,
            score: self.score,
            ending: self.ending(),
        }
    }

    /// The stage that follows the round just counted.
    fn after_round(&self) -> Stage {
        // Book ch. 6 (matching a tuple): both players at once.
        let [a, b] = self.silent;
        let gone = self.silent.map(|missed| missed >= MISSED_IN_A_ROW);
        match (gone[0], gone[1]) {
            // Neither is playing: the other one has been silent too.
            (true, _) | (_, true) if a.min(b) >= ALSO_SILENT => Stage::Over(Ending::Cancelled),
            (true, _) => Stage::Over(Ending::Forfeit { winner: Side::B }),
            (_, true) => Stage::Over(Ending::Forfeit { winner: Side::A }),
            (false, false) if self.round + 1 < ROUNDS => Stage::Pause,
            (false, false) => {
                // Book ch. 6 (`match` on a comparison): `cmp` answers with
                // an enum, so no case can be forgotten.
                let [a, b] = self.score;
                Stage::Over(match a.cmp(&b) {
                    std::cmp::Ordering::Greater => Ending::Won(Side::A),
                    std::cmp::Ordering::Less => Ending::Won(Side::B),
                    std::cmp::Ordering::Equal => Ending::Draw,
                })
            }
        }
    }
}

/// What an answer is worth: 0 if wrong; else 100, plus 100 times the share
/// of the round's time that was left, rounded down.
fn points(right: bool, elapsed: Duration, round_time: Duration) -> u32 {
    if !right {
        return 0;
    }
    let left = round_time.saturating_sub(elapsed).as_nanos();
    // Integer division rounds down. `checked_div` gives `None` instead of
    // panicking for a round with no time at all.
    let bonus = (left * u128::from(SPEED_POINTS))
        .checked_div(round_time.as_nanos())
        .unwrap_or(0);
    RIGHT_POINTS + bonus as u32
}

/// The queue's rating: Elo.
// Book ch. 7 (inline modules): a `mod` with braces keeps names such as `K`
// and `after` behind `rating::`, without a file of its own.
pub mod rating {
    use super::Side;

    /// Every account's first rating.
    pub const START: u32 = 1200;
    /// The most one duel can move a rating.
    pub const K: u32 = 32;
    /// No rating goes below this.
    pub const FLOOR: u32 = 100;

    /// What a duel that counts gave.
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum Outcome {
        Won(Side),
        Draw,
    }

    /// The new ratings of players A and B.
    ///
    /// What one gains the other loses, except at the [`FLOOR`], where the
    /// loser stops and the winner still gains.
    pub fn after(a: u32, b: u32, outcome: Outcome) -> (u32, u32) {
        let score_a = match outcome {
            Outcome::Won(Side::A) => 1.0,
            Outcome::Won(Side::B) => 0.0,
            Outcome::Draw => 0.5,
        };
        // Elo's expected score of A, between 0 and 1.
        let gap = f64::from(b) - f64::from(a);
        let expected_a = 1.0 / (1.0 + 10_f64.powf(gap / 400.0));
        // Rounded once and used with both signs, so no point appears or
        // disappears by rounding.
        let change = (f64::from(K) * (score_a - expected_a)).round() as i64;
        (moved(a, change), moved(b, -change))
    }

    /// `rating` plus `change`, kept between the floor and `u32::MAX`.
    fn moved(rating: u32, change: i64) -> u32 {
        let new = (i64::from(rating) + change).max(i64::from(FLOOR));
        u32::try_from(new).unwrap_or(u32::MAX)
    }
}

// Book ch. 11 (unit tests): the rules are checked here, with no server and
// no clock: the time of an answer is just an argument.
#[cfg(test)]
mod tests {
    use super::*;

    const ROUND: Duration = Duration::from_secs(30);

    fn secs(s: u64) -> Duration {
        Duration::from_secs(s)
    }

    fn duel() -> Duel {
        Duel::new(ROUND)
    }

    /// Plays the open round: `Some(right)` answers at once, `None` stays
    /// silent until the time is up. Returns the round as it closed.
    fn play(duel: &mut Duel, a: Option<bool>, b: Option<bool>) -> RoundReport {
        let round = duel.round();
        let mut report = None;
        for (side, answer) in [(Side::A, a), (Side::B, b)] {
            if let Some(right) = answer {
                report = duel.answer(side, round, right, secs(0)).unwrap();
            }
        }
        report.unwrap_or_else(|| duel.time_up(round).unwrap())
    }

    /// Plays a round and, if the duel goes on, opens the next one.
    fn play_on(duel: &mut Duel, a: Option<bool>, b: Option<bool>) {
        play(duel, a, b);
        if duel.ending().is_none() {
            duel.next_round().unwrap();
        }
    }

    #[test]
    fn the_numbers_of_the_plan() {
        assert_eq!((ROUNDS, ROUND_SECS, PAUSE_SECS, STEP_SECS), (7, 30, 5, 15));
        assert_eq!((TOPICS_SHOWN, MIN_TOPICS, TOPICS_TO_PICK), (8, 3, 6));
        assert_eq!((MAX_WORDS, MISSED_IN_A_ROW), (60, 3));
        // "A duel lasts at most about 6 minutes."
        let longest = 6 * STEP_SECS + u64::from(ROUNDS) * (ROUND_SECS + PAUSE_SECS);
        assert!(longest <= 6 * 60);
    }

    #[test]
    fn topics_in_common_decide_how_the_duel_opens() {
        assert_eq!(opening(0), Opening::TooFew);
        assert_eq!(opening(2), Opening::TooFew);
        assert_eq!(opening(3), Opening::UseAll(3));
        assert_eq!(opening(5), Opening::UseAll(5));
        assert_eq!(opening(6), Opening::Draft { shown: 6 });
        assert_eq!(opening(8), Opening::Draft { shown: 8 });
        assert_eq!(opening(9), Opening::Draft { shown: 8 });
        assert_eq!(opening(120), Opening::Draft { shown: 8 });
    }

    #[test]
    fn a_draft_needs_six_to_eight_topics() {
        for bad in [0, 5, 9] {
            assert_eq!(Draft::new(bad).err(), Some(DraftRefused::TopicCount));
        }
        assert!(Draft::new(6).is_ok());
        assert!(Draft::new(8).is_ok());
    }

    #[test]
    fn the_steps_go_ban_ban_pick_pick_pick_pick() {
        use Action::{Ban, Pick};
        let order = [
            (Side::A, Ban),
            (Side::B, Ban),
            (Side::A, Pick),
            (Side::B, Pick),
            (Side::B, Pick),
            (Side::A, Pick),
        ];
        let mut draft = Draft::new(8).unwrap();
        for (number, (side, action)) in (0..).zip(order) {
            let step = Step {
                number,
                side,
                action,
            };
            assert_eq!(draft.current(), Some(step));
            assert!(!draft.is_done());
            draft.choose(side, number, usize::from(number)).unwrap();
        }
        assert!(draft.is_done());
        assert_eq!(draft.current(), None);
        assert_eq!(draft.banned(), [0, 1]);
        assert_eq!(draft.picked(), [2, 3, 4, 5]);
    }

    #[test]
    fn nothing_is_banned_or_picked_at_the_start() {
        let draft = Draft::new(6).unwrap();
        assert!(draft.banned().is_empty());
        assert!(draft.picked().is_empty());
    }

    /// A refused choice must leave the draft as it was.
    fn refused(draft: &mut Draft, side: Side, step: u8, topic: usize, why: DraftRefused) {
        let before = draft.clone();
        assert_eq!(draft.choose(side, step, topic), Err(why));
        assert_eq!(*draft, before);
    }

    #[test]
    fn the_draft_refuses_the_wrong_player_topic_and_step() {
        let mut draft = Draft::new(6).unwrap();
        refused(&mut draft, Side::B, 0, 0, DraftRefused::NotYourTurn);
        refused(&mut draft, Side::A, 1, 0, DraftRefused::StaleStep);
        refused(&mut draft, Side::A, 0, 6, DraftRefused::UnknownTopic);
        draft.choose(Side::A, 0, 5).unwrap();
        // The same message again.
        refused(&mut draft, Side::A, 0, 4, DraftRefused::StaleStep);
        // A banned topic cannot be banned again.
        refused(&mut draft, Side::B, 1, 5, DraftRefused::UsedTopic);
    }

    #[test]
    fn a_repeated_pick_does_not_take_the_next_step_too() {
        let mut draft = Draft::new(8).unwrap();
        for (number, side) in [Side::A, Side::B, Side::A, Side::B].into_iter().enumerate() {
            draft.choose(side, number as u8, number).unwrap();
        }
        // B also has step 4: a double tap on step 3 must not pick for it.
        refused(&mut draft, Side::B, 3, 7, DraftRefused::StaleStep);
        // A picked topic cannot be picked again.
        refused(&mut draft, Side::B, 4, 2, DraftRefused::UsedTopic);
    }

    #[test]
    fn a_finished_draft_takes_nothing() {
        let mut draft = Draft::new(6).unwrap();
        for step in 0..6 {
            draft.time_out(step, 0).unwrap();
        }
        refused(&mut draft, Side::A, 6, 0, DraftRefused::Finished);
        assert_eq!(draft.time_out(5, 0), Err(DraftRefused::Finished));
    }

    #[test]
    fn a_step_out_of_time_takes_a_free_topic_by_the_random_number() {
        let mut draft = Draft::new(6).unwrap();
        draft.choose(Side::A, 0, 1).unwrap();
        // Free: 0, 2, 3, 4, 5. The number wraps round them.
        assert_eq!(draft.time_out(1, 1), Ok(2));
        assert_eq!(draft.time_out(2, 4), Ok(0));
        assert_eq!(draft.time_out(3, usize::MAX), Ok(3));
        assert_eq!(draft.banned(), [1, 2]);
        assert_eq!(draft.picked(), [0, 3]);
    }

    #[test]
    fn a_timer_of_a_past_step_changes_nothing() {
        let mut draft = Draft::new(6).unwrap();
        draft.choose(Side::A, 0, 1).unwrap();
        let before = draft.clone();
        assert_eq!(draft.time_out(0, 0), Err(DraftRefused::StaleStep));
        assert_eq!(draft, before);
    }

    #[test]
    fn rounds_go_round_the_topics_in_the_given_order() {
        assert_eq!(round_topics(&[4, 0, 7, 2]), Some([4, 0, 7, 2, 4, 0, 7]));
        assert_eq!(round_topics(&[2, 1, 0]), Some([2, 1, 0, 2, 1, 0, 2]));
        assert_eq!(round_topics(&[0, 1, 2, 3, 4]), Some([0, 1, 2, 3, 4, 0, 1]));
        assert_eq!(round_topics(&[0, 1]), None);
        assert_eq!(round_topics(&[]), None);
    }

    #[test]
    fn a_faster_right_answer_scores_more() {
        let score = |elapsed| points(true, elapsed, ROUND);
        assert_eq!(score(secs(0)), 200);
        assert_eq!(score(secs(15)), 150);
        assert_eq!(score(ROUND), 100);
        // Rounded down: 100 * 29 999 / 30 000 is 99.99...
        assert_eq!(score(Duration::from_millis(1)), 199);
        assert_eq!(score(ROUND - Duration::from_millis(1)), 100);
        assert_eq!(score(ROUND - Duration::from_millis(300)), 101);
    }

    #[test]
    fn a_wrong_answer_scores_nothing() {
        let mut duel = duel();
        let report = play(&mut duel, Some(false), None);
        assert_eq!(report.answers[0].map(|a| a.points), Some(0));
        assert_eq!(report.answers[1], None);
        assert_eq!(report.score, [0, 0]);
    }

    #[test]
    fn the_score_follows_the_time_the_server_counted() {
        let mut duel = duel();
        assert_eq!(duel.answer(Side::B, 0, true, secs(15)), Ok(None));
        let report = duel.answer(Side::A, 0, true, ROUND).unwrap().unwrap();
        assert_eq!(report.score, [100, 150]);
        assert_eq!(duel.score(Side::A), 100);
        assert_eq!(duel.score(Side::B), 150);
    }

    #[test]
    fn the_round_time_is_the_one_given() {
        let mut duel = Duel::new(secs(2));
        duel.answer(Side::A, 0, true, secs(1)).unwrap();
        assert_eq!(
            duel.answer(Side::B, 0, true, secs(3)),
            Err(AnswerRefused::TooLate)
        );
        assert_eq!(duel.time_up(0).unwrap().score, [150, 0]);
    }

    /// A refused answer must leave the duel as it was.
    fn rejected(duel: &mut Duel, side: Side, round: u8, elapsed: Duration, why: AnswerRefused) {
        let before = duel.clone();
        assert_eq!(duel.answer(side, round, true, elapsed), Err(why));
        assert_eq!(*duel, before);
    }

    #[test]
    fn an_answer_after_the_time_counts_for_nothing() {
        let mut duel = duel();
        let late = ROUND + Duration::from_nanos(1);
        rejected(&mut duel, Side::A, 0, late, AnswerRefused::TooLate);
        assert!(!duel.has_answered(Side::A));
        // The last moment itself is in time.
        assert!(duel.answer(Side::A, 0, true, ROUND).is_ok());
    }

    #[test]
    fn the_first_answer_is_final() {
        let mut duel = duel();
        duel.answer(Side::A, 0, false, secs(1)).unwrap();
        rejected(
            &mut duel,
            Side::A,
            0,
            secs(2),
            AnswerRefused::AlreadyAnswered,
        );
        assert_eq!(duel.time_up(0).unwrap().score, [0, 0]);
    }

    #[test]
    fn during_a_round_only_who_has_answered_shows() {
        for right in [true, false] {
            let mut duel = duel();
            assert_eq!(duel.answer(Side::A, 0, right, secs(0)), Ok(None));
            assert!(duel.has_answered(Side::A));
            assert!(!duel.has_answered(Side::B));
            assert_eq!(duel.score(Side::A), 0);
            assert!(duel.missed(Side::A).is_empty());
            assert!(duel.missed(Side::B).is_empty());
        }
    }

    #[test]
    fn the_debug_text_hides_the_open_rounds_verdict() {
        let answered = |right| {
            let mut duel = duel();
            duel.answer(Side::A, 0, right, secs(0)).unwrap();
            format!("{duel:?}")
        };
        assert_eq!(answered(true), answered(false));
    }

    #[test]
    fn a_round_ends_when_both_have_answered() {
        let mut duel = duel();
        duel.answer(Side::B, 0, false, secs(1)).unwrap();
        let report = duel.answer(Side::A, 0, true, secs(2)).unwrap().unwrap();
        assert_eq!(report.round, 0);
        assert_eq!(
            report.answers.map(|a| a.map(|a| a.right)),
            [Some(true), Some(false)]
        );
        assert_eq!(report.ending, None);
        assert!(duel.between_rounds());
    }

    #[test]
    fn a_message_for_a_closed_or_future_round_changes_nothing() {
        let mut duel = duel();
        rejected(&mut duel, Side::A, 1, secs(0), AnswerRefused::WrongRound);
        play(&mut duel, Some(true), Some(true));
        // The pause: the round is closed and the next is not open.
        rejected(&mut duel, Side::A, 0, secs(0), AnswerRefused::RoundClosed);
        rejected(&mut duel, Side::A, 1, secs(0), AnswerRefused::WrongRound);
        assert_eq!(duel.time_up(0), Err(AnswerRefused::RoundClosed));
        assert_eq!(duel.next_round(), Ok(1));
        rejected(&mut duel, Side::A, 0, secs(0), AnswerRefused::WrongRound);
        // A timer of round 0 that fires late.
        assert_eq!(duel.time_up(0), Err(AnswerRefused::WrongRound));
        assert_eq!(duel.round(), 1);
        assert!(!duel.between_rounds());
    }

    #[test]
    fn the_next_round_opens_only_after_a_pause() {
        let mut duel = duel();
        assert_eq!(duel.next_round(), Err(NotBetweenRounds));
        play(&mut duel, Some(true), Some(true));
        assert_eq!(duel.next_round(), Ok(1));
        assert_eq!(duel.next_round(), Err(NotBetweenRounds));
    }

    #[test]
    fn seven_rounds_then_the_higher_score_wins() {
        for winner in [Side::A, Side::B] {
            let mut duel = duel();
            for round in 0..ROUNDS {
                assert_eq!(duel.ending(), None);
                assert_eq!(duel.round(), round);
                let right = round == 6;
                let (a, b) = match winner {
                    Side::A => (right, false),
                    Side::B => (false, right),
                };
                play_on(&mut duel, Some(a), Some(b));
            }
            assert_eq!(duel.ending(), Some(Ending::Won(winner)));
        }
    }

    #[test]
    fn equal_totals_are_a_draw() {
        let mut duel = duel();
        for _ in 0..ROUNDS {
            play_on(&mut duel, Some(true), Some(true));
        }
        assert_eq!((duel.score(Side::A), duel.score(Side::B)), (1400, 1400));
        assert_eq!(duel.ending(), Some(Ending::Draw));
    }

    #[test]
    fn a_duel_that_is_over_changes_no_more() {
        let mut duel = duel();
        for _ in 0..ROUNDS {
            play_on(&mut duel, Some(true), Some(false));
        }
        let before = duel.clone();
        rejected(&mut duel, Side::A, 6, secs(0), AnswerRefused::Over);
        assert_eq!(duel.time_up(6), Err(AnswerRefused::Over));
        assert_eq!(duel.next_round(), Err(NotBetweenRounds));
        assert_eq!(duel.leave(Side::A), None);
        assert_eq!(duel, before);
        assert!(!duel.between_rounds());
    }

    #[test]
    fn three_rounds_in_a_row_without_an_answer_lose() {
        for gone in [Side::A, Side::B] {
            let mut duel = duel();
            // The one who leaves is far ahead: it does not help.
            let (first, silent) = match gone {
                Side::A => ((Some(true), Some(false)), (None, Some(false))),
                Side::B => ((Some(false), Some(true)), (Some(false), None)),
            };
            play_on(&mut duel, first.0, first.1);
            play_on(&mut duel, silent.0, silent.1);
            play_on(&mut duel, silent.0, silent.1);
            assert_eq!(duel.ending(), None, "two misses are allowed");
            let report = play(&mut duel, silent.0, silent.1);
            let ending = Ending::Forfeit {
                winner: gone.other(),
            };
            assert_eq!(report.ending, Some(ending));
            assert_eq!(duel.ending(), Some(ending));
        }
    }

    #[test]
    fn any_answer_starts_the_count_again() {
        let mut duel = duel();
        for a in [None, None, Some(false), None, None] {
            play_on(&mut duel, a, Some(true));
        }
        assert_eq!(duel.ending(), None);
    }

    #[test]
    fn both_gone_cancels_the_duel() {
        let mut duel = duel();
        for _ in 0..3 {
            play_on(&mut duel, None, None);
        }
        assert_eq!(duel.ending(), Some(Ending::Cancelled));
    }

    #[test]
    fn the_third_miss_counts_in_the_last_round_too() {
        let mut duel = duel();
        for _ in 0..4 {
            play_on(&mut duel, Some(true), Some(false));
        }
        for _ in 0..3 {
            play_on(&mut duel, None, Some(false));
        }
        assert_eq!(duel.ending(), Some(Ending::Forfeit { winner: Side::B }));
    }

    #[test]
    fn a_third_miss_cancels_when_the_other_was_silent_for_two_rounds() {
        // Decision 10: the other player answers until `other_silent`
        // rounds before the third miss, and nothing after.
        for late in [Side::A, Side::B] {
            for (other_silent, cancelled) in [(1, false), (2, true), (3, true)] {
                let mut duel = duel();
                let mut report = None;
                for round in 0..3 {
                    let other = (round < 3 - other_silent).then_some(true);
                    let (a, b) = match late {
                        Side::A => (None, other),
                        Side::B => (other, None),
                    };
                    report = Some(play(&mut duel, a, b));
                    if duel.ending().is_none() {
                        duel.next_round().unwrap();
                    }
                }
                let ending = if cancelled {
                    Ending::Cancelled
                } else {
                    Ending::Forfeit {
                        winner: late.other(),
                    }
                };
                assert_eq!(report.and_then(|r| r.ending), Some(ending));
            }
        }
    }

    #[test]
    fn one_player_silent_for_two_rounds_alone_ends_nothing() {
        let mut duel = duel();
        for _ in 0..2 {
            play_on(&mut duel, None, None);
        }
        assert_eq!(duel.ending(), None);
    }

    /// A duel that B's silence just ended: A wins by forfeit.
    fn forfeited() -> Duel {
        let mut duel = duel();
        for _ in 0..3 {
            play_on(&mut duel, Some(true), None);
        }
        duel
    }

    #[test]
    fn a_forfeit_by_silence_is_cancelled_when_the_winner_is_gone() {
        let won = Some(Ending::Forfeit { winner: Side::A });
        // The silent one's connection does not matter.
        assert_eq!(forfeited().settle([true, true]), won);
        assert_eq!(forfeited().settle([true, false]), won);
        let cancelled = Some(Ending::Cancelled);
        assert_eq!(forfeited().settle([false, true]), cancelled);
        assert_eq!(forfeited().settle([false, false]), cancelled);
    }

    #[test]
    fn an_ending_on_points_is_cancelled_only_when_both_are_gone() {
        let finished = || {
            let mut duel = duel();
            for _ in 0..ROUNDS {
                play_on(&mut duel, Some(true), Some(false));
            }
            duel
        };
        let won = Some(Ending::Won(Side::A));
        assert_eq!(finished().settle([true, false]), won);
        assert_eq!(finished().settle([false, true]), won);
        assert_eq!(finished().settle([false, false]), Some(Ending::Cancelled));
    }

    #[test]
    fn a_duel_going_on_is_not_settled() {
        let mut duel = duel();
        play(&mut duel, Some(true), Some(true));
        assert_eq!(duel.settle([false, false]), None);
        assert!(duel.between_rounds());
    }

    #[test]
    fn the_server_can_cancel_a_duel_once() {
        let mut duel = duel();
        assert_eq!(duel.cancel(), Some(Ending::Cancelled));
        assert_eq!(duel.cancel(), None);
        assert_eq!(duel.leave(Side::A), None);
        let mut left = self::duel();
        left.leave(Side::A);
        assert_eq!(left.cancel(), None);
    }

    #[test]
    fn leaving_during_the_bans_and_picks_forfeits() {
        for side in [Side::A, Side::B] {
            // Before each of the six steps, on the player's turn or not.
            for done in 0..6 {
                let mut draft = Draft::new(6).unwrap();
                for step in 0..done {
                    draft.time_out(step, 0).unwrap();
                }
                let ending = Ending::Forfeit {
                    winner: side.other(),
                };
                assert_eq!(draft.leave(side), Some(ending));
                assert_eq!(draft.leave(side.other()), None);
                assert_eq!(draft.current(), None);
                assert_eq!(draft.time_out(done, 0), Err(DraftRefused::Finished));
            }
        }
        let mut done = Draft::new(6).unwrap();
        for step in 0..6 {
            done.time_out(step, 0).unwrap();
        }
        assert_eq!(done.leave(Side::A), None);
    }

    #[test]
    fn leaving_forfeits_at_any_moment() {
        let mut open = duel();
        open.answer(Side::A, 0, true, secs(0)).unwrap();
        let ending = Ending::Forfeit { winner: Side::B };
        assert_eq!(open.leave(Side::A), Some(ending));
        assert_eq!(open.ending(), Some(ending));
        // The other leaving at the same instant changes nothing.
        assert_eq!(open.leave(Side::B), None);
        assert_eq!(open.ending(), Some(ending));
        rejected(&mut open, Side::B, 0, secs(0), AnswerRefused::Over);

        let mut paused = duel();
        play(&mut paused, Some(true), Some(true));
        let ending = Ending::Forfeit { winner: Side::A };
        assert_eq!(paused.leave(Side::B), Some(ending));
        assert!(!paused.between_rounds());
        assert_eq!(paused.next_round(), Err(NotBetweenRounds));
    }

    #[test]
    fn missed_rounds_are_the_wrong_and_the_unanswered() {
        let mut duel = duel();
        play_on(&mut duel, Some(true), Some(false));
        play_on(&mut duel, Some(false), Some(true));
        play_on(&mut duel, None, Some(true));
        assert_eq!(duel.missed(Side::A), [1, 2]);
        assert_eq!(duel.missed(Side::B), [0]);
    }

    #[test]
    fn only_a_cancelled_duel_has_no_rating_result() {
        let outcome = |ending: Ending| ending.outcome();
        assert_eq!(
            outcome(Ending::Won(Side::A)),
            Some(rating::Outcome::Won(Side::A))
        );
        assert_eq!(
            outcome(Ending::Forfeit { winner: Side::B }),
            Some(rating::Outcome::Won(Side::B))
        );
        assert_eq!(outcome(Ending::Draw), Some(rating::Outcome::Draw));
        assert_eq!(outcome(Ending::Cancelled), None);
    }

    #[test]
    fn equal_players_change_by_16() {
        use rating::Outcome::{Draw, Won};
        assert_eq!((rating::START, rating::K, rating::FLOOR), (1200, 32, 100));
        assert_eq!(rating::after(1200, 1200, Won(Side::A)), (1216, 1184));
        assert_eq!(rating::after(1200, 1200, Won(Side::B)), (1184, 1216));
        assert_eq!(rating::after(1200, 1200, Draw), (1200, 1200));
    }

    #[test]
    fn beating_a_stronger_player_pays_more() {
        use rating::Outcome::{Draw, Won};
        // 400 points apart, the stronger one is expected to get 10/11.
        assert_eq!(rating::after(1600, 1200, Won(Side::A)), (1603, 1197));
        assert_eq!(rating::after(1600, 1200, Won(Side::B)), (1571, 1229));
        assert_eq!(rating::after(1600, 1200, Draw), (1587, 1213));
    }

    #[test]
    fn the_rating_total_is_kept_whoever_comes_first() {
        use rating::Outcome::{Draw, Won};
        for b in 200..=3000 {
            for (result, mirrored) in [
                (Won(Side::A), Won(Side::B)),
                (Won(Side::B), Won(Side::A)),
                (Draw, Draw),
            ] {
                let (new_a, new_b) = rating::after(1500, b, result);
                assert_eq!(new_a + new_b, 1500 + b);
                assert_eq!(rating::after(b, 1500, mirrored), (new_b, new_a));
            }
        }
    }

    #[test]
    fn at_the_floor_the_winner_still_gains_the_whole_amount() {
        use rating::Outcome::Won;
        // The loser cannot go down, the winner is paid as usual.
        assert_eq!(rating::after(1500, 100, Won(Side::A)), (1500, 100));
        assert_eq!(rating::after(100, 100, Won(Side::B)), (100, 116));
        assert_eq!(rating::after(400, 100, Won(Side::A)), (405, 100));
    }

    #[test]
    fn a_rating_never_goes_below_100() {
        use rating::Outcome::Won;
        assert_eq!(rating::after(100, 100, Won(Side::A)), (116, 100));
        assert_eq!(rating::after(110, 110, Won(Side::B)), (100, 126));
        assert_eq!(rating::after(116, 116, Won(Side::B)), (100, 132));
        assert_eq!(rating::after(117, 117, Won(Side::B)), (101, 133));
        // Extreme values do not overflow.
        assert_eq!(rating::after(u32::MAX, u32::MAX, Won(Side::A)).0, u32::MAX);
    }
}
