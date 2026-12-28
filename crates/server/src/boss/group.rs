//! The items of a group's boss fight (M8 Task 5).
//!
//! `shared::group::GroupBattle` has the rules: turns, health, helps, who
//! left. It never sees an item. This module adds them: the boss's own plus
//! extra questions for each player after the first, each turn's choices for
//! the player who must answer, and the judging, with the solo fight's
//! functions (`boss.rs`). An extra question remembers the master it came
//! from: masters reuse ids such as `c1-q1`, so the id alone names nothing.
//!
//! It is pure like the solo fight: no clock, no I/O, and the random numbers
//! come in as an argument. The group task (`crate::group`) keeps the time
//! and sends the frames. What is right leaves only in a [`Verdict`], after
//! the answer.

use std::collections::BTreeSet;
use std::fmt;

use lambdaria_content::bundle::{Assessment, BossAssessment, MasterAssessment, QuestionItem};
use lambdaria_shared::battle::Outcome;
use lambdaria_shared::content::{BossId, Lang, MasterId, QuestionId, TechniqueId, Track};
use lambdaria_shared::group::{
    EXTRA_PER_PLAYER, GroupBattle, GroupItems, GroupRefused, GroupTurn, Left, MIN_OPTIONS, Passed,
    StartRefused,
};
use lambdaria_shared::lesson::{ChapterView, LessonView, Outline};
use lambdaria_shared::moderation::QuestionPlace;
use lambdaria_shared::study::{BossLines, BossPick, BossRefusal, BossView, Pick};

use super::{Attack, Fighter, Item, Shown, Verdict};
use crate::study::{self, Player, Question, Rng, Served};

/// One fight of a group against one boss.
#[derive(Debug)]
pub struct GroupFight {
    boss: BossId,
    /// The boss's lines in the room's language.
    lines: Option<BossLines>,
    battle: GroupBattle,
    /// In this fight's shuffled order: `Turn::Attack(i)` is `attacks[i]`.
    attacks: Vec<Attack>,
    seats: Vec<Seat>,
    /// The master that lent each phase 2 item, by the same index as the
    /// questions; `None` for the boss's own.
    lenders: Vec<Option<MasterId>>,
    /// The choices shown in the latest turn.
    shown: Shown,
    rng: Rng,
}

/// What one player is asked with.
#[derive(Debug)]
struct Seat {
    /// The player's techniques from the boss's island.
    owned: Vec<TechniqueId>,
    /// The phase 2 items, the boss's and then the extras, each in the
    /// version of this player's track: `Turn::Phase2(i)` is `questions[i]`
    /// in every seat, always the same id.
    questions: Vec<Question>,
}

/// The turn being played, as everyone in the group may see it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GroupAsked {
    /// The turn's number, which an answer or a help names.
    pub turn: u32,
    /// The seat of the player who must answer.
    pub seat: usize,
    pub view: BossView,
    /// Item `n` (from 1) of the `of` items of `phase`, as in `BossTurn`.
    pub n: u8,
    pub of: u8,
    pub phase: u8,
    /// Whether a help can still remove an option.
    pub can_help: bool,
    /// The master that lent an extra question; `None` for an attack and for
    /// the boss's own.
    pub lender: Option<MasterId>,
}

/// What an answer did.
#[derive(Debug)]
pub struct GroupAnswered {
    pub verdict: Verdict,
    pub outcome: Outcome,
    /// The question answered, as its player saw it, for a report about it
    /// (ADR 050). `None` for an attack, which is not a question.
    pub question: Option<Served>,
}

/// What a help did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Helped {
    /// The wrong option taken away: a technique, or an option's place.
    pub removed: BossPick,
    /// Helps the player who helped has left.
    pub helps: u8,
    /// Whether another help can still remove an option.
    pub can_help: bool,
}

/// Why a group fight could not start.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GroupStartRefused {
    /// Not a group of 2 to 4 players.
    Group(StartRefused),
    /// The player at `seat` may not fight this boss.
    Player { seat: usize, reason: BossRefusal },
    /// The content has no quiz for the boss, whoever fights it.
    Boss(BossRefusal),
}

impl fmt::Display for GroupStartRefused {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            GroupStartRefused::Group(refused) => fmt::Display::fmt(refused, f),
            GroupStartRefused::Player { seat, reason } => {
                write!(f, "the player at seat {seat} may not fight: {reason:?}")
            }
            GroupStartRefused::Boss(reason) => write!(f, "no such fight: {reason:?}"),
        }
    }
}

impl std::error::Error for GroupStartRefused {}

// Book ch. 9 (the `?` operator): `?` calls `From` to turn the error of an
// inner function into the one this module's functions return.
impl From<StartRefused> for GroupStartRefused {
    fn from(refused: StartRefused) -> GroupStartRefused {
        GroupStartRefused::Group(refused)
    }
}

impl From<BossRefusal> for GroupStartRefused {
    fn from(reason: BossRefusal) -> GroupStartRefused {
        GroupStartRefused::Boss(reason)
    }
}

/// Why an answer was refused. Nothing changed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AnswerRefused {
    /// The fight's rules do not allow it now.
    Fight(GroupRefused),
    /// The turn does not offer this pick, or a help removed it.
    InvalidPick,
}

impl fmt::Display for AnswerRefused {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AnswerRefused::Fight(refused) => fmt::Display::fmt(refused, f),
            AnswerRefused::InvalidPick => f.write_str("the turn does not offer this pick"),
        }
    }
}

impl std::error::Error for AnswerRefused {}

impl From<GroupRefused> for AnswerRefused {
    fn from(refused: GroupRefused) -> AnswerRefused {
        AnswerRefused::Fight(refused)
    }
}

impl GroupFight {
    /// Starts a fight of `players`, by seat, against `boss`, and asks turn 1
    /// of a random one. Each of them must be allowed to fight the boss alone
    /// ([`super::start`] has the rules). All read it in `lang`, the room's.
    ///
    /// `lesson` finds a master's lesson, which says which chapters are
    /// required and which questions each track is asked in them.
    // Book ch. 13 (closures): any function from an id to a lesson will do:
    // the server passes one that reads the catalog, a test invented data.
    pub fn start(
        outline: &Outline,
        assessment: Option<&Assessment>,
        lesson: impl Fn(&MasterId) -> Option<LessonView>,
        boss: &BossId,
        players: &[Player<'_>],
        lang: Lang,
        mut rng: Rng,
    ) -> Result<GroupFight, GroupStartRefused> {
        let assessment = assessment.ok_or(BossRefusal::AssessmentUnavailable)?;
        let mut fighters = Vec::new();
        for (seat, player) in players.iter().enumerate() {
            let fighter = super::admit(outline, boss, *player)
                .map_err(|reason| GroupStartRefused::Player { seat, reason })?;
            fighters.push(fighter);
        }
        let item = super::find_item(assessment, boss)?;
        let attacks = super::attacks(item, lang, &mut rng)?;
        if attacks.is_empty() && item.phase2.is_empty() {
            return Err(BossRefusal::AssessmentUnavailable.into());
        }
        let tracks: Vec<Option<Track>> = fighters.iter().map(|fighter| fighter.track).collect();
        let extras = extras(assessment, item, lesson, &tracks, &mut rng);
        let items = GroupItems {
            attacks: attacks.len(),
            phase2: item.phase2.len(),
            extras: extras.len(),
        };
        // Book ch. 13 (iterators): two lists in the same order, so index `i`
        // of one belongs to index `i` of the other.
        let own = item.phase2.iter().map(|question| (None, question));
        let lent = extras
            .into_iter()
            .map(|(id, item)| (Some(id.clone()), item));
        let (lenders, phase2): (Vec<Option<MasterId>>, Vec<&QuestionItem>) =
            own.chain(lent).unzip();
        let seats = fighters
            .into_iter()
            .map(|fighter| seat(fighter, &phase2, lang))
            .collect::<Result<Vec<Seat>, BossRefusal>>()?;
        let first = rng.order(players.len()).first().copied().unwrap_or(0);
        let mut fight = GroupFight {
            boss: boss.clone(),
            lines: study::in_lang(&item.texts, lang).map(super::boss_lines),
            battle: GroupBattle::new(players.len(), usize::from(first), items)?,
            attacks,
            seats,
            lenders,
            shown: Shown::default(),
            rng,
        };
        fight.shuffle_turn();
        Ok(fight)
    }

    pub fn boss(&self) -> &BossId {
        &self.boss
    }

    /// The boss's lines, for the start of the fight.
    pub fn lines(&self) -> Option<&BossLines> {
        self.lines.as_ref()
    }

    /// The rules' side of the fight, to read: health, members, winners.
    pub fn battle(&self) -> &GroupBattle {
        &self.battle
    }

    /// The turn being played; `None` between two turns and once the fight is
    /// over. Asking again shows the same choices in the same places.
    pub fn turn(&self) -> Option<GroupAsked> {
        let now = self.battle.turn()?;
        let state = self.battle.state();
        // A player who leaves takes extra questions along, so phase 2 can
        // shrink: its size is what the attacks leave of the boss's life.
        let size = match now.item {
            super::Turn::Attack(_) => self.attacks.len(),
            super::Turn::Phase2(_) => usize::try_from(state.total)
                .unwrap_or(usize::MAX)
                .saturating_sub(self.attacks.len()),
        };
        let (n, of) = super::counter(size, self.battle.left_in_phase());
        Some(GroupAsked {
            turn: now.number,
            seat: now.seat,
            view: super::view(self.item(now), &self.shown),
            n,
            of,
            phase: state.phase,
            can_help: self.can_help(),
            lender: self.lender(now).cloned(),
        })
    }

    /// Judges the `pick` of `seat` for `turn` and tells the battle. A pick
    /// the turn does not offer, or no longer does, costs nothing.
    pub fn answer(
        &mut self,
        seat: usize,
        turn: u32,
        pick: &BossPick,
    ) -> Result<GroupAnswered, AnswerRefused> {
        // The battle needs the verdict, and there is one only for the right
        // player in the right turn. So the rules are first tried on a copy:
        // it is small, and the refusal stays written in one place.
        self.battle.clone().answer(seat, turn, false)?;
        let now = self.battle.turn().ok_or(GroupRefused::WrongTurn)?;
        let verdict =
            super::judge(self.item(now), &self.shown, pick).ok_or(AnswerRefused::InvalidPick)?;
        let question = self.served(now);
        let outcome = self.battle.answer(seat, turn, verdict.right)?;
        Ok(GroupAnswered {
            verdict,
            outcome,
            question,
        })
    }

    /// The master that lent the question of the turn `now`; `None` for an
    /// attack and for the boss's own. What the players are told and what the
    /// server keeps for a report both come from here, so they always agree.
    fn lender(&self, now: GroupTurn) -> Option<&MasterId> {
        match now.item {
            super::Turn::Attack(_) => None,
            super::Turn::Phase2(index) => self.lenders[index].as_ref(),
        }
    }

    /// The question of the turn `now`; `None` for an attack. An extra one is
    /// a chapter question of the master that lent it: that is the file a
    /// report about it must lead to, and the boss's file does not have it.
    fn served(&self, now: GroupTurn) -> Option<Served> {
        let super::Turn::Phase2(index) = now.item else {
            return None;
        };
        let question = &self.seats[now.seat].questions[index];
        Some(match self.lender(now) {
            Some(master) => question.served(QuestionPlace::Chapter, master.as_str()),
            None => question.served(QuestionPlace::Boss, self.boss.as_str()),
        })
    }

    /// Spends one help of `seat` on another player's `turn`: a wrong option
    /// goes away.
    pub fn help(&mut self, seat: usize, turn: u32) -> Result<Helped, GroupRefused> {
        let left = self.options_left();
        let helps = self.battle.help(seat, turn, left)?;
        let removed = self.remove_wrong(turn)?;
        Ok(Helped {
            removed,
            helps,
            can_help: self.can_help(),
        })
    }

    /// Takes a random wrong option away from `turn` and says which. Refused
    /// when `turn` is not being played (`WrongTurn`), and when it would give
    /// the answer away or there is no option to take, as in a line question
    /// (`TooFewOptions`).
    fn remove_wrong(&mut self, turn: u32) -> Result<BossPick, GroupRefused> {
        let now = self
            .battle
            .turn()
            .filter(|now| now.number == turn)
            .ok_or(GroupRefused::WrongTurn)?;
        if !self.can_help() {
            return Err(GroupRefused::TooFewOptions);
        }
        let item = self.item(now);
        // Book ch. 13 (iterators): each choice with its place, and only the
        // wrong ones. A removed one has no verdict any more, so it is out.
        let mut wrong: Vec<(u8, BossPick)> = (0u8..)
            .zip(picks(&self.shown))
            .filter(|(_, pick)| {
                super::judge(item, &self.shown, pick).is_some_and(|verdict| !verdict.right)
            })
            .collect();
        let chosen = self.rng.order(wrong.len()).first().copied();
        let chosen = chosen.ok_or(GroupRefused::TooFewOptions)?;
        let (place, pick) = wrong.swap_remove(usize::from(chosen));
        self.shown.removed.push(place);
        Ok(pick)
    }

    /// Ends `turn` without an answer: its time ended. It shows no answer
    /// either, since the item comes back.
    pub fn pass(&mut self, turn: u32) -> Result<Passed, GroupRefused> {
        self.battle.pass(turn)
    }

    /// Drinks the coffee of `seat`, and returns the health it gave.
    pub fn coffee(&mut self, seat: usize) -> Result<u8, GroupRefused> {
        self.battle.coffee(seat)
    }

    /// Takes `seat` out of the fight. If it was their turn, the turn ended.
    pub fn leave(&mut self, seat: usize) -> Result<Left, GroupRefused> {
        self.battle.leave(seat)
    }

    /// Starts the turn after `ended`; [`GroupFight::turn`] then shows it. An
    /// item that comes back is asked anew, for whoever must answer it now.
    pub fn next_turn(&mut self, ended: u32) -> Result<(), GroupRefused> {
        self.battle.next_turn(ended)?;
        self.shuffle_turn();
        Ok(())
    }

    /// New choices for a turn that just started, with none removed.
    fn shuffle_turn(&mut self) {
        // Book ch. 6 (let-else): keep the value if there is one, or leave
        // the function.
        let Some(now) = self.battle.turn() else {
            return;
        };
        // Book ch. 4 (borrowing): each argument borrows another field, so
        // `rng` can change while the item and the techniques are read.
        // `self.item(now)` would borrow the whole fight.
        let seat = &self.seats[now.seat];
        let item = super::item_of(now.item, &self.attacks, &seat.questions);
        self.shown = super::shuffle(item, &seat.owned, &mut self.rng);
    }

    /// The item of the turn `now`, in its player's version.
    fn item(&self, now: GroupTurn) -> Item<'_> {
        super::item_of(now.item, &self.attacks, &self.seats[now.seat].questions)
    }

    /// How many options can still be picked; 0 for a line question.
    fn options_left(&self) -> usize {
        picks(&self.shown).len() - self.shown.removed.len()
    }

    /// Whether `seat` could help in the turn played now: the rules are tried
    /// on a copy, as in [`GroupFight::answer`].
    pub fn can_help_from(&self, seat: usize) -> bool {
        self.battle.turn().is_some_and(|now| {
            let mut battle = self.battle.clone();
            battle.help(seat, now.number, self.options_left()).is_ok()
        })
    }

    /// Whether a help can still remove an option. It counts the options and
    /// does not look at which one is right.
    fn can_help(&self) -> bool {
        self.options_left() > MIN_OPTIONS
    }
}

/// The pick of each choice in `shown`, removed or not, by its place. None
/// for a line question.
fn picks(shown: &Shown) -> Vec<BossPick> {
    // One of the two lists is always empty: an item has techniques or
    // options.
    let techniques = shown.offered.iter().cloned().map(BossPick::Technique);
    let options = (0u8..)
        .zip(&shown.order)
        .map(|(place, _)| BossPick::Answer(Pick::Option(place)));
    techniques.chain(options).collect()
}

/// What `fighter` is asked with: the `phase2` items in their track's
/// version.
fn seat(fighter: Fighter, phase2: &[&QuestionItem], lang: Lang) -> Result<Seat, BossRefusal> {
    let questions = phase2
        .iter()
        .map(|item| super::question(item, fighter.track, lang))
        .collect::<Result<Vec<Question>, BossRefusal>>()?;
    Ok(Seat {
        owned: fighter.owned,
        questions,
    })
}

/// The extra questions: [`EXTRA_PER_PLAYER`] for each player after the
/// first, or as many as there are. They are drawn like a review's, from the
/// required chapters of every master the boss requires. No question comes
/// twice and no id is one of the boss's, but two questions may share an id:
/// it is unique only inside its master, and most masters start at `c1-q1`.
/// So each comes with its master. `tracks` has one entry per player.
// Book ch. 10 (lifetimes): the questions are borrowed from the assessment,
// and `'a` says so; the other arguments can go away before them.
fn extras<'a>(
    assessment: &'a Assessment,
    boss: &'a BossAssessment,
    lesson: impl Fn(&MasterId) -> Option<LessonView>,
    tracks: &[Option<Track>],
    rng: &mut Rng,
) -> Vec<(&'a MasterId, &'a QuestionItem)> {
    // Book ch. 8 (sets): a set answers "is this id in it?" directly.
    let used: BTreeSet<&QuestionId> = boss.phase2.iter().map(|item| &item.id).collect();
    let mut chapters: Vec<Vec<(&MasterId, &QuestionItem)>> = Vec::new();
    for id in &boss.requires {
        let master = assessment
            .masters
            .iter()
            .find(|master| &master.master == id);
        // A master without a quiz or a lesson has nothing to draw.
        let (Some(master), Some(lesson)) = (master, lesson(id)) else {
            continue;
        };
        for chapter in lesson.chapters.iter().filter(|chapter| !chapter.extra) {
            let questions = asked_of_all(master, chapter, tracks)
                .into_iter()
                .filter(|item| !used.contains(&item.id))
                .map(|item| (id, item))
                .collect();
            chapters.push(questions);
        }
    }
    let wanted = EXTRA_PER_PLAYER * tracks.len().saturating_sub(1);
    study::draw_questions(&chapters, wanted, rng)
}

/// The questions of `chapter` that a player on any of `tracks` is asked, so
/// every member may get them. They still have their variants.
fn asked_of_all<'a>(
    master: &'a MasterAssessment,
    chapter: &ChapterView,
    tracks: &[Option<Track>],
) -> Vec<&'a QuestionItem> {
    let mut questions: Vec<&QuestionItem> = master.questions.iter().collect();
    for track in tracks {
        let asked: BTreeSet<QuestionId> = master
            .chapter_questions(chapter, *track)
            .into_iter()
            .map(|item| item.id)
            .collect();
        questions.retain(|item| asked.contains(&item.id));
    }
    questions
}

#[cfg(test)]
mod tests;
