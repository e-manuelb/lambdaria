//! One duel as a Tokio task (M6 Task 6, ADR 057).
//!
//! The task owns the rules' state (`lambdaria_shared::duel`), the two
//! players' outboxes and the clock. It waits for whichever comes first: a
//! command, the end of the time now running, or a connection going away. It
//! never waits to send: a player whose queue is full counts as gone.

use std::ops::ControlFlow;
use std::time::Duration;

use lambdaria_shared::content::Lang;
use lambdaria_shared::duel::{Draft, Duel, Ending, RoundReport, Side};
use lambdaria_shared::protocol::{
    DraftState, DuelEnding, DuelMissed, DuelPlayer, DuelResult, DuelScore, DuelStage, Pick,
    RoundQuestion, ServerMsg,
};
use tokio::sync::mpsc;
use tokio::time::Instant;

use super::questions::{Round, Topic, draw};
use super::record::Results;
use super::{Command, Entry, Play};
use crate::study::Rng;

const SIDES: [Side; 2] = [Side::A, Side::B];

/// How long each part of a duel lasts (`Settings`).
#[derive(Debug, Clone, Copy)]
pub(super) struct Times {
    pub(super) round: Duration,
    pub(super) pause: Duration,
    pub(super) step: Duration,
}

/// How the duel begins.
pub(super) enum Setup {
    /// With bans and picks, over these topics; then the rounds are dealt in
    /// the two languages.
    Draft(Draft, Vec<Topic>, [Lang; 2]),
    /// Straight to the rounds: too few topics to choose from.
    Rounds(Vec<Round>),
}

/// One side of the duel, as its task sees it.
pub(super) struct Player {
    account: i64,
    card: DuelPlayer,
    /// The connection listening now.
    link: Option<mpsc::Sender<ServerMsg>>,
    /// The seat number of the newest connection that linked; only it plays.
    newest: u64,
    /// The opponent is told this player is not here.
    away: bool,
    /// Whether a connection of this player was sent the duel.
    told: bool,
}

impl Player {
    /// `here` is whether the account had a connection when the duel started.
    pub(super) fn new(account: i64, card: DuelPlayer, here: bool) -> Player {
        Player {
            account,
            card,
            link: None,
            newest: 0,
            away: !here,
            told: false,
        }
    }

    fn connected(&self) -> bool {
        self.link.as_ref().is_some_and(|link| !link.is_closed())
    }
}

// Book ch. 6 (enums for state): the bans and picks and the rounds carry
// different data, and the duel is in one of the two.
enum Phase {
    Draft {
        draft: Draft,
        topics: Vec<Topic>,
        langs: [Lang; 2],
    },
    Rounds(Game),
}

struct Game {
    duel: Duel,
    rounds: Vec<Round>,
    /// When the open round's question was sent: the server's clock is the
    /// one that counts.
    opened: Instant,
    /// The last closed round, for a player who connects during the pause.
    last: Option<RoundReport>,
}

impl Game {
    fn new(rounds: Vec<Round>, round_time: Duration) -> Game {
        Game {
            duel: Duel::new(round_time),
            rounds,
            opened: Instant::now(),
            last: None,
        }
    }
}

/// What the task woke up for.
enum Event {
    Command(Option<Command>),
    TimeUp,
    Gone(Side),
}

pub(super) struct Task {
    entry: Entry,
    inbox: mpsc::Receiver<Command>,
    players: [Player; 2],
    /// Where the result goes; `None` for a duel that does not count.
    rated: Option<Results>,
    times: Times,
    phase: Phase,
    /// The end of the step, the round or the pause going on.
    deadline: Instant,
    rng: Rng,
}

fn index(side: Side) -> usize {
    match side {
        Side::A => 0,
        Side::B => 1,
    }
}

/// Completes when the connection behind `link` is gone.
// Book ch. 17 (futures): without a link this never completes, so `select!`
// simply waits for the other branches.
async fn closed(link: &Option<mpsc::Sender<ServerMsg>>) {
    match link {
        Some(link) => link.closed().await,
        None => std::future::pending().await,
    }
}

impl Task {
    pub(super) fn new(
        entry: Entry,
        inbox: mpsc::Receiver<Command>,
        players: [Player; 2],
        rated: Option<Results>,
        times: Times,
        setup: Setup,
        rng: Rng,
    ) -> Task {
        let (phase, first) = match setup {
            Setup::Draft(draft, topics, langs) => {
                let phase = Phase::Draft {
                    draft,
                    topics,
                    langs,
                };
                (phase, times.step)
            }
            Setup::Rounds(rounds) => (Phase::Rounds(Game::new(rounds, times.round)), times.round),
        };
        Task {
            entry,
            inbox,
            players,
            rated,
            times,
            phase,
            deadline: Instant::now() + first,
            rng,
        }
    }

    /// Plays the duel to its end.
    pub(super) async fn run(mut self) {
        // Book ch. 3 (`loop` returning a value): `break` hands the ending
        // to the `let`.
        let ending = loop {
            // Book ch. 17 (`select!`): the first future to finish wins and
            // the others are dropped. `recv` and `closed` lose nothing when
            // dropped, and the deadline is a fixed instant, not a duration,
            // so starting over does not give it more time.
            let event = tokio::select! {
                command = self.inbox.recv() => Event::Command(command),
                () = tokio::time::sleep_until(self.deadline) => Event::TimeUp,
                () = closed(&self.players[0].link) => Event::Gone(Side::A),
                () = closed(&self.players[1].link) => Event::Gone(Side::B),
            };
            let flow = match event {
                Event::Command(Some(command)) => self.command(command),
                // Nothing can reach the duel any more.
                Event::Command(None) => ControlFlow::Break(Ending::Cancelled),
                Event::TimeUp => self.time_up(),
                Event::Gone(side) => {
                    self.lose(side);
                    ControlFlow::Continue(())
                }
            };
            if let ControlFlow::Break(ending) = flow {
                break ending;
            }
        };
        self.finish(ending);
    }

    // Book ch. 6 (`ControlFlow`): each handler says whether the loop goes
    // on, or with which ending it stops.
    fn command(&mut self, command: Command) -> ControlFlow<Ending> {
        match command {
            Command::Attach {
                account,
                number,
                fresh,
                outbox,
            } => {
                if let Some(side) = self.side(account) {
                    self.attach(side, number, fresh, outbox);
                }
                ControlFlow::Continue(())
            }
            Command::Play {
                account,
                number,
                play,
            } => match self.side(account) {
                // A connection that another one replaced plays no more.
                Some(side) if self.players[index(side)].newest == number => self.play(side, play),
                _ => ControlFlow::Continue(()),
            },
            Command::Cancel => {
                if let Phase::Rounds(game) = &mut self.phase {
                    game.duel.cancel();
                }
                ControlFlow::Break(Ending::Cancelled)
            }
        }
    }

    fn side(&self, account: i64) -> Option<Side> {
        SIDES
            .into_iter()
            .find(|&side| self.players[index(side)].account == account)
    }

    fn play(&mut self, side: Side, play: Play) -> ControlFlow<Ending> {
        match play {
            Play::Gesture(gesture) => {
                for to in SIDES {
                    let side = side.into();
                    self.send(to, ServerMsg::DuelGesture { side, gesture });
                }
                ControlFlow::Continue(())
            }
            Play::Leave => {
                let ending = match &mut self.phase {
                    Phase::Draft { draft, .. } => draft.leave(side),
                    Phase::Rounds(game) => game.duel.leave(side),
                };
                match ending {
                    Some(ending) => ControlFlow::Break(ending),
                    None => ControlFlow::Continue(()),
                }
            }
            Play::Draft { step, topic } => {
                // A choice the rules refuse changes nothing.
                let taken = match &mut self.phase {
                    Phase::Draft { draft, .. } => {
                        draft.choose(side, step, usize::from(topic)).is_ok()
                    }
                    Phase::Rounds(_) => false,
                };
                if taken {
                    self.after_step()
                } else {
                    ControlFlow::Continue(())
                }
            }
            Play::Answer { round, pick } => self.answer(side, round, pick),
        }
    }

    fn answer(&mut self, side: Side, round: u8, pick: Pick) -> ControlFlow<Ending> {
        let Phase::Rounds(game) = &mut self.phase else {
            return ControlFlow::Continue(());
        };
        // An answer to another round, or to an option this player was not
        // shown, is dropped.
        let asked = match game.rounds.get(usize::from(round)) {
            Some(asked) if round == game.duel.round() && asked.offers(side, pick) => asked,
            _ => return ControlFlow::Continue(()),
        };
        let right = asked.judge(side, pick);
        match game.duel.answer(side, round, right, game.opened.elapsed()) {
            Ok(Some(report)) => self.close_round(report),
            Ok(None) => {
                self.send(side.other(), ServerMsg::DuelAnswered);
                ControlFlow::Continue(())
            }
            // A second answer, or a late one.
            Err(_) => ControlFlow::Continue(()),
        }
    }

    fn time_up(&mut self) -> ControlFlow<Ending> {
        match &mut self.phase {
            Phase::Draft { draft, .. } => {
                // Whoever let the time pass gets a topic at random.
                if let Some(step) = draft.current() {
                    let random = self.rng.next_u64() as usize;
                    if draft.time_out(step.number, random).is_err() {
                        return ControlFlow::Break(Ending::Cancelled);
                    }
                }
                self.after_step()
            }
            Phase::Rounds(game) if game.duel.between_rounds() => match game.duel.next_round() {
                Ok(_) => self.open_round(),
                Err(_) => ControlFlow::Break(Ending::Cancelled),
            },
            Phase::Rounds(game) => match game.duel.time_up(game.duel.round()) {
                Ok(report) => self.close_round(report),
                Err(_) => ControlFlow::Break(Ending::Cancelled),
            },
        }
    }

    /// Opens the next step, or deals the rounds after the last one.
    fn after_step(&mut self) -> ControlFlow<Ending> {
        let Phase::Draft {
            draft,
            topics,
            langs,
        } = &self.phase
        else {
            return ControlFlow::Continue(());
        };
        if draft.is_done() {
            let picked: Vec<Topic> = draft.picked().iter().map(|&i| topics[i].clone()).collect();
            return match draw(&picked, *langs, &mut self.rng) {
                Ok(rounds) => {
                    self.phase = Phase::Rounds(Game::new(rounds, self.times.round));
                    self.open_round()
                }
                Err(error) => {
                    tracing::error!(%error, "a duel's rounds could not be dealt");
                    ControlFlow::Break(Ending::Cancelled)
                }
            };
        }
        self.deadline = Instant::now() + self.times.step;
        if let Some(state) = self.draft_state() {
            for side in SIDES {
                self.send(side, ServerMsg::DuelDraftState(state.clone()));
            }
        }
        ControlFlow::Continue(())
    }

    /// Sends the open round's question to both and starts its time.
    fn open_round(&mut self) -> ControlFlow<Ending> {
        if let Phase::Rounds(game) = &mut self.phase {
            game.opened = Instant::now();
        }
        self.deadline = Instant::now() + self.times.round;
        for side in SIDES {
            if let Some(question) = self.question(side) {
                self.send(side, ServerMsg::DuelRound(question));
            }
        }
        ControlFlow::Continue(())
    }

    /// Tells both how the round went: the first moment a verdict leaves the
    /// server.
    fn close_round(&mut self, report: RoundReport) -> ControlFlow<Ending> {
        let connected = [self.players[0].connected(), self.players[1].connected()];
        let Phase::Rounds(game) = &mut self.phase else {
            return ControlFlow::Continue(());
        };
        let ending = game.duel.settle(connected);
        game.last = Some(report);
        self.deadline = Instant::now() + self.times.pause;
        for side in SIDES {
            let [yours, theirs] = results(&report, side);
            let score = self.score(side);
            let msg = ServerMsg::DuelRoundOver {
                round: report.round,
                yours,
                theirs,
                score,
            };
            self.send(side, msg);
        }
        match ending {
            Some(ending) => ControlFlow::Break(ending),
            None => ControlFlow::Continue(()),
        }
    }

    /// Links a connection to `side` and brings it up to date.
    fn attach(&mut self, side: Side, number: u64, fresh: bool, outbox: mpsc::Sender<ServerMsg>) {
        let player = &mut self.players[index(side)];
        if number < player.newest {
            return;
        }
        let was_away = player.away;
        let told = player.told;
        player.link = Some(outbox);
        player.newest = number;
        player.away = false;
        player.told = true;
        if was_away {
            self.send(side.other(), ServerMsg::DuelOpponent { here: true });
        }

        let other = &self.players[index(side.other())];
        let opponent = other.card.clone();
        let opponent_here = !other.away;
        let (duel, you, rated) = (self.entry.duel, side.into(), self.rated.is_some());
        // The first a connection hears of a duel it was there for is that
        // it started; anyone else gets the duel as it is.
        let at_start = fresh && !told;
        let started = ServerMsg::DuelStarted {
            duel,
            you,
            opponent: opponent.clone(),
            rated,
        };
        let stage_now = match self.stage(side) {
            Some(DuelStage::Draft(state)) if at_start => ServerMsg::DuelDraftState(state),
            Some(DuelStage::Round {
                question,
                answered: false,
                opponent_answered: false,
            }) if at_start => ServerMsg::DuelRound(question),
            Some(stage) => {
                let score = self.score(side);
                let snapshot = ServerMsg::DuelSnapshot {
                    duel,
                    you,
                    opponent,
                    rated,
                    score,
                    opponent_here,
                    stage,
                };
                self.send(side, snapshot);
                return;
            }
            None => return,
        };
        self.send(side, started);
        self.send(side, stage_now);
        if !opponent_here {
            self.send(side, ServerMsg::DuelOpponent { here: false });
        }
    }

    /// Where the duel is, as `side` may know it.
    fn stage(&self, side: Side) -> Option<DuelStage> {
        let game = match &self.phase {
            Phase::Draft { .. } => return self.draft_state().map(DuelStage::Draft),
            Phase::Rounds(game) => game,
        };
        if game.duel.between_rounds() {
            let report = game.last?;
            let [yours, theirs] = results(&report, side);
            Some(DuelStage::Pause {
                round: report.round,
                yours,
                theirs,
                seconds: self.seconds_left(),
            })
        } else {
            Some(DuelStage::Round {
                question: self.question(side)?,
                answered: game.duel.has_answered(side),
                opponent_answered: game.duel.has_answered(side.other()),
            })
        }
    }

    fn draft_state(&self) -> Option<DraftState> {
        let Phase::Draft { draft, topics, .. } = &self.phase else {
            return None;
        };
        let step = draft.current()?;
        // At most `TOPICS_SHOWN` topics, so every index fits.
        let small = |taken: &[usize]| -> Vec<u8> {
            taken.iter().filter_map(|&i| u8::try_from(i).ok()).collect()
        };
        Some(DraftState {
            topics: topics.iter().map(|topic| topic.master.clone()).collect(),
            step: step.number,
            turn: step.side.into(),
            action: step.action.into(),
            banned: small(draft.banned()),
            picked: small(draft.picked()),
            seconds: self.seconds_left(),
        })
    }

    /// The open round's question in `side`'s language and order.
    fn question(&self, side: Side) -> Option<RoundQuestion> {
        let Phase::Rounds(game) = &self.phase else {
            return None;
        };
        let round = game.duel.round();
        let asked = game.rounds.get(usize::from(round))?;
        Some(RoundQuestion {
            round,
            topic: asked.master.clone(),
            view: asked.view(side),
            seconds: self.seconds_left(),
        })
    }

    /// The time left, rounded up to whole seconds.
    fn seconds_left(&self) -> u8 {
        let left = self.deadline.saturating_duration_since(Instant::now());
        u8::try_from(left.as_millis().div_ceil(1000)).unwrap_or(u8::MAX)
    }

    fn score(&self, side: Side) -> DuelScore {
        let of = |side| match &self.phase {
            Phase::Draft { .. } => 0,
            Phase::Rounds(game) => game.duel.score(side),
        };
        DuelScore {
            yours: of(side),
            theirs: of(side.other()),
        }
    }

    /// The closed rounds `side` did not get right, with their explanations.
    fn missed(&self, side: Side) -> Vec<DuelMissed> {
        let Phase::Rounds(game) = &self.phase else {
            return Vec::new();
        };
        game.duel
            .missed(side)
            .iter()
            .filter_map(|&round| {
                let asked = game.rounds.get(usize::from(round))?;
                Some(DuelMissed {
                    round,
                    view: asked.view(side),
                    why: asked.why(side).to_owned(),
                })
            })
            .collect()
    }

    /// Queues `msg` for `side`, without ever waiting.
    // Book ch. 16 (bounded channels): `try_send` fails when the queue is
    // full or the connection is gone; either way the player stops getting
    // the duel, and the task keeps its time for the other one.
    fn send(&mut self, side: Side, msg: ServerMsg) {
        let Some(link) = &self.players[index(side)].link else {
            return;
        };
        if link.try_send(msg).is_err() {
            self.lose(side);
        }
    }

    /// The connection of `side` is gone. The duel goes on (Decision 10).
    fn lose(&mut self, side: Side) {
        let player = &mut self.players[index(side)];
        // Dropping the sender tells a connection that is only slow.
        if player.link.take().is_none() {
            return;
        }
        player.away = true;
        self.send(side.other(), ServerMsg::DuelOpponent { here: false });
    }

    fn finish(mut self, ending: Ending) {
        // Sent before anything else, so that a shutdown that sees the duel
        // gone finds its result already queued. A cancelled duel has none.
        if let (Some(results), Some(outcome)) = (&self.rated, ending.outcome()) {
            let accounts = self.players.each_ref().map(|player| player.account);
            results.save(accounts, outcome);
        }
        // Forgotten first: a player who reads `DuelOver` may start another.
        self.entry.close(ending == Ending::Cancelled);
        for side in SIDES {
            let msg = ServerMsg::DuelOver {
                ending: DuelEnding::seen_by(ending, side),
                score: self.score(side),
                missed: self.missed(side),
            };
            self.send(side, msg);
        }
    }
}

/// The reader's result of a closed round, then the opponent's.
fn results(report: &RoundReport, you: Side) -> [Option<DuelResult>; 2] {
    [you, you.other()].map(|side| {
        report.answers[index(side)].map(|answer| DuelResult {
            right: answer.right,
            points: answer.points,
        })
    })
}

#[cfg(test)]
mod tests {
    use lambdaria_shared::protocol::{Gesture, Look};

    use super::*;
    use crate::duel::Duels;

    fn card(name: &str) -> DuelPlayer {
        let look = Look {
            hair: 0,
            hair_color: 0,
            skin: 0,
            shirt: 0,
            cap: false,
            glasses: false,
            beard: false,
        };
        DuelPlayer {
            name: name.to_owned(),
            look,
        }
    }

    /// A player who stops reading is treated as gone once the queue is
    /// full, and the task goes on for the other one. Driven through the
    /// task's channels, so no socket buffer decides when it happens.
    #[tokio::test]
    async fn a_full_queue_counts_as_a_lost_connection() {
        let duels = Duels::default();
        let (entry, inbox) = duels.open([1, 2]).unwrap();
        let commands = duels.sender(1);
        let players = [
            Player::new(1, card("Slow"), true),
            Player::new(2, card("Quick"), true),
        ];
        let long = Duration::from_secs(600);
        let times = Times {
            round: long,
            pause: long,
            step: long,
        };
        let draft = Draft::new(6).unwrap();
        let setup = Setup::Draft(draft, Vec::new(), [Lang::Pt, Lang::En]);
        let task = Task::new(entry, inbox, players, None, times, setup, Rng::new(1));
        let task = tokio::spawn(task.run());

        let (slow, mut slow_rx) = mpsc::channel(4);
        let (quick, mut quick_rx) = mpsc::channel(64);
        for (account, outbox) in [(1, slow), (2, quick)] {
            let attach = Command::Attach {
                account,
                number: 1,
                fresh: true,
                outbox,
            };
            commands.send(attach).await.unwrap();
        }
        for _ in 0..4 {
            let play = Play::Gesture(Gesture::Wave);
            let command = Command::Play {
                account: 2,
                number: 1,
                play,
            };
            commands.send(command).await.unwrap();
        }

        loop {
            let msg = quick_rx.recv().await.unwrap();
            if msg == (ServerMsg::DuelOpponent { here: false }) {
                break;
            }
        }
        // What was queued is still there, then the end of the link.
        let mut queued = 0;
        while slow_rx.recv().await.is_some() {
            queued += 1;
        }
        assert_eq!(queued, 4);
        assert_eq!(duels.players(), 2, "the duel goes on");

        commands.send(Command::Cancel).await.unwrap();
        task.await.unwrap();
        assert_eq!(duels.players(), 0);
    }
}
