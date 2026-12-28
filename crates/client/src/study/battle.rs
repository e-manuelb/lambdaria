//! The solo boss fight as the client follows it (M3 Task 19, ADR 033),
//! driven only by server frames: `BossStarted`, `BossTurn`, `BossResult`,
//! `BossCoffee`, `BossOver` and `BossRefused`.
//!
//! The server is the judge: health, coffees, the boss's life, every right
//! or wrong, the right answer and the victory all come from its frames.
//! This only remembers what they said and which screen shows it: the
//! rules before the first turn, a turn, its result until "Continue", the
//! phase 2 introduction and the ending.
//!
//! Plain Rust, tested on the host.

use lambdaria_shared::battle::{BattleState, HP};
use lambdaria_shared::content::BossId;
use lambdaria_shared::progress::Missing;
use lambdaria_shared::protocol::{ClientMsg, ServerMsg};
use lambdaria_shared::study::{BossLines, BossPick, BossRefusal, BossView, Pick, QuestionView};

/// Which screen of the fight shows now.
// Book ch. 6 (enums with data): each screen carries only what it needs;
// the ending its result, the locked screen what is missing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Screen {
    /// `StartBoss` sent; nothing back yet.
    Waiting,
    /// The fight started: the rules and "Start" (the first turn waits).
    Rules,
    /// The boss's item to answer, or its result.
    Turn,
    /// The attacks are over: the phase 2 introduction.
    Phase2Intro,
    /// The fight is over.
    Ended { won: bool },
    /// The boss cannot be fought yet: what is missing.
    Locked(Missing),
    /// The server refused the fight (sign in, no quiz, a server error), or
    /// the connection dropped and the server forgot it.
    Stopped(Stop),
}

/// Why a fight stopped before its ending.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stop {
    SignIn,
    Unavailable,
    ServerError,
    /// The connection dropped (the fight is per connection, ADR 033).
    Lost,
}

/// The server's result of the last answer, shown until "Continue".
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Shown {
    pub right: bool,
    /// What the player picked.
    pub pick: BossPick,
    /// The right technique or answer, from the server.
    pub reveal: BossPick,
    pub why: String,
}

/// The server's count of the item on screen (M4): item `n` (from 1) of
/// the `of` items of `phase` (1 for the attacks, 2 for the questions).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Count {
    pub n: u8,
    pub of: u8,
    pub phase: u8,
}

impl Count {
    /// The count a `BossTurn` carries; none from an older server, whose
    /// frame reads as 0 ("not counted").
    pub fn of_turn(n: u8, of: u8, phase: u8) -> Option<Count> {
        (n > 0 && of > 0).then_some(Count { n, of, phase })
    }
}

/// The moments a boss speaks its own line in the text box.
// Book ch. 6 (enums): one name per moment; `BattlePlay::moment` says
// which one the screen is at, and `BattlePlay::boss_line` picks the text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Moment {
    /// The rules, before the first turn.
    Start,
    /// The phase 2 introduction.
    Phase2,
    /// The player won: the boss's line as it falls.
    Defeat,
    /// The player lost: the boss's line as it wins.
    Victory,
    /// The boss cannot be fought yet.
    Locked,
}

/// What the coffee button can do now.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Coffee {
    /// Drink one: +50, the turn kept.
    Ready,
    /// Health is full: a coffee would be wasted.
    Full,
    /// No coffee left.
    Empty,
    /// Not now (no turn on screen, an answer on its way, the fight over).
    Off,
}

/// One fight, as the server reports it.
#[derive(Debug, Clone, PartialEq)]
pub struct BattlePlay {
    boss: BossId,
    screen: Screen,
    /// The last state the server sent.
    state: Option<BattleState>,
    /// The item shown now, and the server's count of it.
    turn: Option<BossView>,
    count: Option<Count>,
    /// The next item and its count, sent with the result and held until
    /// "Continue".
    next: Option<(BossView, Option<Count>)>,
    /// The boss's lines for this fight (M4), from `BossStarted`.
    lines: Option<BossLines>,
    /// The boss's `locked` line (M4), from a `Locked` refusal.
    locked_line: Option<String>,
    /// The result of the last answer, until "Continue".
    result: Option<Shown>,
    /// The pick sent, waiting for its result.
    pending: Option<BossPick>,
    /// The health the last coffee gave back, until the next answer.
    healed: Option<u8>,
    /// How the fight ended, once `BossOver` came (shown after "Continue").
    over: Option<bool>,
    /// The phase 2 items, known once phase 2 starts (the boss's life then).
    phase2: Option<u32>,
    /// Wrong answers so far.
    errors: u32,
    /// The island the victory opened, as the server's progress shows it.
    opened: Option<String>,
}

impl BattlePlay {
    /// A fight against `boss`, and the message that starts it.
    pub fn start(boss: BossId) -> (BattlePlay, ClientMsg) {
        let msg = ClientMsg::StartBoss { boss: boss.clone() };
        (BattlePlay::waiting(boss), msg)
    }

    fn waiting(boss: BossId) -> BattlePlay {
        BattlePlay {
            boss,
            screen: Screen::Waiting,
            state: None,
            turn: None,
            count: None,
            next: None,
            lines: None,
            locked_line: None,
            result: None,
            pending: None,
            healed: None,
            over: None,
            opened: None,
            phase2: None,
            errors: 0,
        }
    }

    /// The boss of this fight.
    pub fn boss(&self) -> &BossId {
        &self.boss
    }

    /// Whether a `BossStarted` for `boss` needs a battle screen of its
    /// own: none is open, or the one open is another boss's. The server
    /// is the judge of which fight is on, so the screen follows it.
    pub fn needs_screen(play: Option<&BattlePlay>, boss: &BossId) -> bool {
        // Book ch. 6 (Option): `is_none_or` is true for `None`, and
        // otherwise asks the closure about the play inside.
        play.is_none_or(|play| &play.boss != boss)
    }

    /// A fight the server started without this screen asking (see
    /// [`BattlePlay::needs_screen`]): it waits for that `BossStarted`.
    pub fn following(boss: BossId) -> BattlePlay {
        BattlePlay::waiting(boss)
    }

    /// Whether the server holds a fight for this screen (started, or
    /// asked for): leaving it then tells the server.
    pub fn in_fight(&self) -> bool {
        matches!(
            self.screen,
            Screen::Waiting | Screen::Rules | Screen::Turn | Screen::Phase2Intro
        ) && self.over.is_none()
    }

    pub fn screen(&self) -> &Screen {
        &self.screen
    }

    pub fn state(&self) -> Option<BattleState> {
        self.state
    }

    /// The item on screen.
    pub fn turn(&self) -> Option<&BossView> {
        self.turn.as_ref()
    }

    /// The server's count of the item on screen, when it sent one.
    pub fn count(&self) -> Option<Count> {
        self.count
    }

    /// The moment of the fight that has a boss line, if the screen is at
    /// one.
    pub fn moment(&self) -> Option<Moment> {
        // Book ch. 6 (match): the screens without a boss line fall into
        // the last arm.
        match self.screen {
            Screen::Rules => Some(Moment::Start),
            Screen::Phase2Intro => Some(Moment::Phase2),
            Screen::Ended { won: true } => Some(Moment::Defeat),
            Screen::Ended { won: false } => Some(Moment::Victory),
            Screen::Locked(_) => Some(Moment::Locked),
            Screen::Waiting | Screen::Turn | Screen::Stopped(_) => None,
        }
    }

    /// The boss's own line for the moment on screen, when the server sent
    /// one; `None` keeps the screen's generic text.
    pub fn boss_line(&self) -> Option<&str> {
        // Book ch. 6 (Option): `as_ref` borrows the lines inside the
        // `Option`, and `?` returns `None` when the server sent none.
        let lines = self.lines.as_ref();
        let line = match self.moment()? {
            Moment::Start => &lines?.start,
            Moment::Phase2 => &lines?.phase2,
            Moment::Defeat => &lines?.defeat,
            Moment::Victory => &lines?.victory,
            Moment::Locked => self.locked_line.as_ref()?,
        };
        // Book ch. 8 (strings): `&String` to `&str` with `as_str`, so
        // the caller borrows the text without a copy.
        Some(line.as_str()).filter(|line| !line.trim().is_empty())
    }

    pub fn result(&self) -> Option<&Shown> {
        self.result.as_ref()
    }

    /// The pick on its way to the server.
    pub fn pending(&self) -> Option<&BossPick> {
        self.pending.as_ref()
    }

    pub fn healed(&self) -> Option<u8> {
        self.healed
    }

    pub fn errors(&self) -> u32 {
        self.errors
    }

    /// The island the victory opened (its name), once the server's
    /// progress showed it.
    pub fn opened(&self) -> Option<&str> {
        self.opened.as_deref()
    }

    pub fn set_opened(&mut self, island: String) {
        self.opened = Some(island);
    }

    /// Coffees drunk in this fight.
    pub fn coffees_used(&self) -> u8 {
        self.state.map_or(0, |s| {
            lambdaria_shared::battle::COFFEES.saturating_sub(s.coffees)
        })
    }

    /// "question i of n" in phase 2: `(i, n)`, from the server's state.
    pub fn question_of(&self) -> Option<(u32, u32)> {
        // The server's count wins when it sent one for this question.
        if let Some(count) = self.count.filter(|c| c.phase == 2) {
            return Some((u32::from(count.n), u32::from(count.of)));
        }
        let n = self.phase2?;
        let left = self.state?.boss_life;
        // After a right answer the life already went down: the question
        // shown is still the one before.
        let answered_right = self.result.as_ref().is_some_and(|r| r.right);
        let left = left + u32::from(answered_right);
        Some((n.saturating_sub(left) + 1, n))
    }

    /// The phase shown: 1 for attacks, 2 for questions.
    pub fn phase(&self) -> u8 {
        match (&self.turn, self.state) {
            (Some(BossView::Question { .. }), _) => 2,
            (Some(BossView::Attack { .. }), _) => 1,
            (None, Some(state)) => state.phase,
            (None, None) => 1,
        }
    }

    /// Whether the player may answer now.
    pub fn can_pick(&self) -> bool {
        self.screen == Screen::Turn
            && self.turn.is_some()
            && self.result.is_none()
            && self.pending.is_none()
    }

    /// What the coffee button can do now, from the server's state.
    pub fn coffee(&self) -> Coffee {
        let Some(state) = self.state else {
            return Coffee::Off;
        };
        if self.screen != Screen::Turn || self.over.is_some() || self.pending.is_some() {
            return Coffee::Off;
        }
        // Book ch. 6 (match guards): the order says which reason wins.
        match state {
            s if s.coffees == 0 => Coffee::Empty,
            s if s.hp >= HP => Coffee::Full,
            _ => Coffee::Ready,
        }
    }

    /// Takes in one server frame; returns whether anything changed.
    pub fn on_server(&mut self, msg: &ServerMsg) -> bool {
        // Book ch. 6 (match): the boss frames change the fight; any other
        // frame leaves it as it is.
        match msg {
            ServerMsg::BossStarted { boss, state, lines } if *boss == self.boss => {
                self.state = Some(*state);
                self.lines = lines.clone();
                self.screen = Screen::Rules;
            }
            ServerMsg::BossTurn { view, n, of, phase } => {
                let count = Count::of_turn(*n, *of, *phase);
                if self.result.is_some() {
                    self.next = Some((view.clone(), count));
                } else {
                    self.show(view.clone(), count);
                }
            }
            ServerMsg::BossResult {
                right,
                reveal,
                why,
                state,
            } => {
                let Some(pick) = self.pending.take() else {
                    return false;
                };
                if !right {
                    self.errors += 1;
                }
                self.state = Some(*state);
                self.result = Some(Shown {
                    right: *right,
                    pick,
                    reveal: reveal.clone(),
                    why: why.clone(),
                });
            }
            ServerMsg::BossCoffee { healed, state } => {
                self.state = Some(*state);
                self.healed = Some(*healed);
            }
            ServerMsg::BossOver { won, state, .. } => {
                self.state = Some(*state);
                self.over = Some(*won);
                // Over without a result on screen (it should not happen):
                // straight to the ending.
                if self.result.is_none() {
                    self.screen = Screen::Ended { won: *won };
                }
            }
            ServerMsg::BossRefused { reason, line } => {
                if matches!(reason, BossRefusal::Locked { .. }) {
                    self.locked_line = line.clone();
                }
                self.refused(reason);
            }
            _ => return false,
        }
        true
    }

    /// Shows `view`: the turn, or first the phase 2 introduction when the
    /// attacks are over.
    fn show(&mut self, view: BossView, count: Option<Count>) {
        let into_phase2 = matches!(view, BossView::Question { .. })
            && !matches!(self.turn, Some(BossView::Question { .. }));
        if into_phase2 && self.phase2.is_none() {
            self.phase2 = self.state.map(|s| s.boss_life);
            if self.screen == Screen::Turn {
                self.screen = Screen::Phase2Intro;
            }
        }
        self.turn = Some(view);
        self.count = count;
    }

    fn refused(&mut self, reason: &BossRefusal) {
        match reason {
            BossRefusal::Locked { missing } => self.screen = Screen::Locked(missing.clone()),
            BossRefusal::SignInToPlay => self.stop(Stop::SignIn),
            BossRefusal::AssessmentUnavailable => self.stop(Stop::Unavailable),
            BossRefusal::ServerError => self.stop(Stop::ServerError),
            // The server forgot the fight (a reconnect).
            BossRefusal::NoBattle => self.stop(Stop::Lost),
            // Nothing changed on the server: the pick may be made again.
            BossRefusal::SlowDown | BossRefusal::InvalidPick | BossRefusal::NoCoffee => {
                self.pending = None;
            }
        }
    }

    /// The connection dropped: the server forgot the fight.
    pub fn on_disconnect(&mut self) {
        if !matches!(self.screen, Screen::Ended { .. } | Screen::Locked(_)) {
            self.stop(Stop::Lost);
        }
    }

    /// The fight cannot go on. What its last turn left goes with it, so the
    /// screen that says why shows nothing else.
    fn stop(&mut self, why: Stop) {
        self.screen = Screen::Stopped(why);
        self.pending = None;
        self.result = None;
        self.healed = None;
    }

    /// "Start" on the rules: the first turn.
    pub fn begin(&mut self) {
        if self.screen == Screen::Rules {
            self.screen = Screen::Turn;
            if matches!(self.turn, Some(BossView::Question { .. })) && self.phase2.is_none() {
                self.phase2 = self.state.map(|s| s.boss_life);
            }
        }
    }

    /// Answers the item on screen with `pick`; the message to send, if
    /// the player may answer now.
    pub fn answer(&mut self, pick: BossPick) -> Option<ClientMsg> {
        if !self.can_pick() {
            return None;
        }
        self.healed = None;
        self.pending = Some(pick.clone());
        Some(ClientMsg::BossAnswer { pick })
    }

    /// Drinks a coffee, if the button allows it.
    pub fn drink(&mut self) -> Option<ClientMsg> {
        (self.coffee() == Coffee::Ready).then_some(ClientMsg::DrinkCoffee)
    }

    /// "Continue" after a result, or after the phase 2 introduction.
    pub fn go_on(&mut self) {
        match self.screen {
            Screen::Phase2Intro => self.screen = Screen::Turn,
            Screen::Turn if self.result.is_some() => {
                self.result = None;
                self.healed = None;
                if let Some(won) = self.over {
                    self.screen = Screen::Ended { won };
                    return;
                }
                if let Some((next, count)) = self.next.take() {
                    self.show(next, count);
                }
            }
            _ => {}
        }
    }

    /// The pick the number key `key` (`"1"` to `"8"`) stands for, on the
    /// item on screen: a technique button or an option. A `bug` question
    /// is answered by its lines, not by number.
    pub fn key_pick(&self, key: &str) -> Option<BossPick> {
        if !self.can_pick() {
            return None;
        }
        let n: usize = key.parse().ok().filter(|n| (1..=8).contains(n))?;
        let i = n - 1;
        match self.turn.as_ref()? {
            BossView::Attack { options, .. } => options.get(i).cloned().map(BossPick::Technique),
            BossView::Question { view, .. } => match view {
                QuestionView::Choice { options, .. } | QuestionView::Complete { options, .. } => {
                    (i < options.len()).then_some(BossPick::Answer(Pick::Option(i as u8)))
                }
                QuestionView::Bug { .. } => None,
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use lambdaria_shared::content::{QuestionId, TechniqueId};
    use lambdaria_shared::study::AttackFormat;

    use super::*;

    fn boss() -> BossId {
        BossId::new("lag-wraith").unwrap()
    }

    fn tech(id: &str) -> TechniqueId {
        TechniqueId::new(id).unwrap()
    }

    fn state(hp: u8, coffees: u8, life: u32, phase: u8) -> BattleState {
        BattleState {
            hp,
            coffees,
            boss_life: life,
            total: 3,
            phase,
        }
    }

    fn attack(options: &[&str]) -> BossView {
        BossView::Attack {
            id: "a1".to_string(),
            format: AttackFormat::Stack,
            name: "Slow Tide".to_string(),
            title: "orders-api".to_string(),
            text: "x".to_string(),
            options: options.iter().map(|o| tech(o)).collect(),
            ticket: None,
        }
    }

    fn question(view: QuestionView) -> BossView {
        BossView::Question {
            id: QuestionId::new("p2-1").unwrap(),
            view,
        }
    }

    /// A fight started and on its first turn.
    fn fighting(view: BossView, s: BattleState) -> BattlePlay {
        let (mut play, _) = BattlePlay::start(boss());
        play.on_server(&ServerMsg::BossStarted {
            boss: boss(),
            state: s,
            lines: None,
        });
        play.on_server(&ServerMsg::BossTurn {
            view,
            n: 1,
            of: 1,
            phase: 1,
        });
        play.begin();
        play
    }

    #[test]
    fn coffee_button_follows_state() {
        let (mut play, msg) = BattlePlay::start(boss());
        assert_eq!(msg, ClientMsg::StartBoss { boss: boss() });
        assert_eq!(play.coffee(), Coffee::Off, "nothing from the server yet");
        play.on_server(&ServerMsg::BossStarted {
            boss: boss(),
            state: state(100, 2, 3, 1),
            lines: None,
        });
        play.on_server(&ServerMsg::BossTurn {
            view: attack(&["a", "b"]),
            n: 1,
            of: 1,
            phase: 1,
        });
        assert_eq!(play.coffee(), Coffee::Off, "the rules are on screen");
        play.begin();
        assert_eq!(play.coffee(), Coffee::Full, "full health: no coffee");
        assert_eq!(play.drink(), None);

        // A wrong answer: the server says 75 health.
        play.answer(BossPick::Technique(tech("b"))).unwrap();
        assert_eq!(play.coffee(), Coffee::Off, "off while the answer travels");
        play.on_server(&ServerMsg::BossResult {
            right: false,
            reveal: BossPick::Technique(tech("a")),
            why: "w".to_string(),
            state: state(75, 2, 3, 1),
        });
        assert_eq!(play.coffee(), Coffee::Ready);
        assert_eq!(play.drink(), Some(ClientMsg::DrinkCoffee));
        // The client changes nothing itself: only the server's frame does.
        assert_eq!(play.state().map(|s| s.hp), Some(75));
        play.on_server(&ServerMsg::BossCoffee {
            healed: 25,
            state: state(100, 1, 3, 1),
        });
        assert_eq!(play.healed(), Some(25));
        assert_eq!(play.coffee(), Coffee::Full);
        play.on_server(&ServerMsg::BossCoffee {
            healed: 50,
            state: state(50, 0, 3, 1),
        });
        assert_eq!(play.coffee(), Coffee::Empty, "no coffee left");
        assert_eq!(play.coffees_used(), 2);

        play.on_server(&ServerMsg::BossOver {
            won: false,
            state: state(0, 0, 3, 1),
            receipt: None,
            boss: None,
        });
        assert_eq!(play.coffee(), Coffee::Off, "the fight is over");
    }

    #[test]
    fn number_keys_map_to_options() {
        let play = fighting(attack(&["a", "b", "c"]), state(100, 2, 3, 1));
        assert_eq!(play.key_pick("1"), Some(BossPick::Technique(tech("a"))));
        assert_eq!(play.key_pick("3"), Some(BossPick::Technique(tech("c"))));
        assert_eq!(play.key_pick("4"), None, "no fourth button");
        assert_eq!(play.key_pick("0"), None);
        assert_eq!(play.key_pick("9"), None);
        assert_eq!(play.key_pick("c"), None);

        let choice = fighting(
            question(QuestionView::Choice {
                q: None,
                options: vec!["x".into(), "y".into()],
                snippet: None,
                lang: None,
            }),
            state(100, 2, 1, 2),
        );
        assert_eq!(
            choice.key_pick("2"),
            Some(BossPick::Answer(Pick::Option(1)))
        );
        assert_eq!(choice.key_pick("3"), None);

        let bug = fighting(
            question(QuestionView::Bug {
                q: None,
                code: "a\nb".into(),
                lang: None,
                nature: None,
            }),
            state(100, 2, 1, 2),
        );
        assert_eq!(
            bug.key_pick("1"),
            None,
            "a bug question is answered by its lines"
        );

        // Not while an answer is on its way.
        let mut sent = fighting(attack(&["a"]), state(100, 2, 3, 1));
        sent.answer(BossPick::Technique(tech("a")));
        assert_eq!(sent.key_pick("1"), None);
    }

    #[test]
    fn results_wait_for_continue_and_phase_two_is_introduced() {
        let mut play = fighting(attack(&["a", "b"]), state(100, 2, 2, 1));
        assert!(play.answer(BossPick::Technique(tech("a"))).is_some());
        assert!(
            play.answer(BossPick::Technique(tech("b"))).is_none(),
            "one at a time"
        );
        play.on_server(&ServerMsg::BossResult {
            right: true,
            reveal: BossPick::Technique(tech("a")),
            why: "because".to_string(),
            state: state(100, 2, 1, 2),
        });
        // The next item comes with the result and waits.
        let q = question(QuestionView::Choice {
            q: Some("Which?".into()),
            options: vec!["x".into(), "y".into()],
            snippet: None,
            lang: None,
        });
        play.on_server(&ServerMsg::BossTurn {
            view: q.clone(),
            n: 1,
            of: 1,
            phase: 1,
        });
        assert!(matches!(play.turn(), Some(BossView::Attack { .. })));
        assert_eq!(
            play.result().map(|r| &r.reveal),
            Some(&BossPick::Technique(tech("a")))
        );
        play.go_on();
        assert_eq!(play.screen(), &Screen::Phase2Intro);
        play.go_on();
        assert_eq!(play.screen(), &Screen::Turn);
        assert_eq!(play.turn(), Some(&q));
        assert_eq!(play.question_of(), Some((1, 1)));

        play.answer(BossPick::Answer(Pick::Option(1)));
        play.on_server(&ServerMsg::BossResult {
            right: false,
            reveal: BossPick::Answer(Pick::Option(0)),
            why: "w".to_string(),
            state: state(75, 2, 1, 2),
        });
        assert_eq!(play.errors(), 1);
        play.on_server(&ServerMsg::BossTurn {
            view: q.clone(),
            n: 1,
            of: 1,
            phase: 1,
        });
        play.go_on();
        play.answer(BossPick::Answer(Pick::Option(0)));
        play.on_server(&ServerMsg::BossResult {
            right: true,
            reveal: BossPick::Answer(Pick::Option(0)),
            why: "w".to_string(),
            state: state(75, 2, 0, 2),
        });
        play.on_server(&ServerMsg::BossOver {
            won: true,
            state: state(75, 2, 0, 2),
            receipt: None,
            boss: None,
        });
        assert_eq!(play.screen(), &Screen::Turn, "the last result shows first");
        play.go_on();
        assert_eq!(play.screen(), &Screen::Ended { won: true });
    }

    fn lines() -> BossLines {
        BossLines {
            start: "You shall not pass.".to_string(),
            phase2: "Now answer me.".to_string(),
            defeat: "I fall.".to_string(),
            victory: "Back to the docs.".to_string(),
        }
    }

    /// A fight started with `lines`, its first attack counted 1 of 2.
    fn started(lines: Option<BossLines>) -> BattlePlay {
        let (mut play, _) = BattlePlay::start(boss());
        play.on_server(&ServerMsg::BossStarted {
            boss: boss(),
            state: state(100, 2, 3, 1),
            lines,
        });
        play.on_server(&ServerMsg::BossTurn {
            view: attack(&["a", "b"]),
            n: 1,
            of: 2,
            phase: 1,
        });
        play
    }

    #[test]
    fn lines_shown_at_each_moment() {
        // The rules: the start line.
        let mut play = started(Some(lines()));
        assert_eq!(play.moment(), Some(Moment::Start));
        assert_eq!(play.boss_line(), Some("You shall not pass."));
        // A turn has no line: the text box says what the boss does.
        play.begin();
        assert_eq!(play.moment(), None);
        assert_eq!(play.boss_line(), None);
        // Into phase 2: the phase 2 line.
        play.answer(BossPick::Technique(tech("a")));
        play.on_server(&ServerMsg::BossResult {
            right: true,
            reveal: BossPick::Technique(tech("a")),
            why: "w".to_string(),
            state: state(100, 2, 1, 2),
        });
        play.on_server(&ServerMsg::BossTurn {
            view: question(QuestionView::Choice {
                q: None,
                options: vec!["x".into(), "y".into()],
                snippet: None,
                lang: None,
            }),
            n: 1,
            of: 1,
            phase: 2,
        });
        play.go_on();
        assert_eq!(play.moment(), Some(Moment::Phase2));
        assert_eq!(play.boss_line(), Some("Now answer me."));
        // The player wins: the boss's defeat line.
        play.go_on();
        play.answer(BossPick::Answer(Pick::Option(0)));
        play.on_server(&ServerMsg::BossResult {
            right: true,
            reveal: BossPick::Answer(Pick::Option(0)),
            why: "w".to_string(),
            state: state(100, 2, 0, 2),
        });
        play.on_server(&ServerMsg::BossOver {
            won: true,
            state: state(100, 2, 0, 2),
            receipt: None,
            boss: None,
        });
        play.go_on();
        assert_eq!(play.moment(), Some(Moment::Defeat));
        assert_eq!(play.boss_line(), Some("I fall."));

        // The player loses: the boss's victory line.
        let mut lost = started(Some(lines()));
        lost.begin();
        lost.on_server(&ServerMsg::BossOver {
            won: false,
            state: state(0, 0, 3, 1),
            receipt: None,
            boss: None,
        });
        assert_eq!(lost.moment(), Some(Moment::Victory));
        assert_eq!(lost.boss_line(), Some("Back to the docs."));

        // Locked: the line the refusal carries.
        let (mut locked, _) = BattlePlay::start(boss());
        locked.on_server(&ServerMsg::BossRefused {
            reason: BossRefusal::Locked {
                missing: Missing::Masters(Vec::new()),
            },
            line: Some("Not yet, apprentice.".to_string()),
        });
        assert_eq!(locked.moment(), Some(Moment::Locked));
        assert_eq!(locked.boss_line(), Some("Not yet, apprentice."));

        // An older server sends no lines: no boss line, the generic text.
        let plain = started(None);
        assert_eq!(plain.moment(), Some(Moment::Start));
        assert_eq!(plain.boss_line(), None);
        let (mut locked, _) = BattlePlay::start(boss());
        locked.on_server(&ServerMsg::BossRefused {
            reason: BossRefusal::Locked {
                missing: Missing::Masters(Vec::new()),
            },
            line: None,
        });
        assert_eq!(locked.boss_line(), None);
    }

    #[test]
    fn counts_follow_the_turn_on_screen() {
        let mut play = started(None);
        play.begin();
        assert_eq!(
            play.count(),
            Some(Count {
                n: 1,
                of: 2,
                phase: 1
            })
        );
        // A wrong answer: the next item comes with the result, and its
        // count waits with it until "Continue".
        play.answer(BossPick::Technique(tech("b")));
        play.on_server(&ServerMsg::BossResult {
            right: false,
            reveal: BossPick::Technique(tech("a")),
            why: "w".to_string(),
            state: state(75, 2, 3, 1),
        });
        play.on_server(&ServerMsg::BossTurn {
            view: attack(&["c", "d"]),
            n: 1,
            of: 2,
            phase: 1,
        });
        assert_eq!(play.count().map(|c| c.n), Some(1));
        play.answer(BossPick::Technique(tech("a")));
        play.go_on();
        play.answer(BossPick::Technique(tech("c")));
        play.on_server(&ServerMsg::BossResult {
            right: true,
            reveal: BossPick::Technique(tech("c")),
            why: "w".to_string(),
            state: state(75, 2, 2, 1),
        });
        play.on_server(&ServerMsg::BossTurn {
            view: attack(&["a", "b"]),
            n: 2,
            of: 2,
            phase: 1,
        });
        assert_eq!(
            play.count().map(|c| c.n),
            Some(1),
            "the answered item keeps its count"
        );
        play.go_on();
        assert_eq!(
            play.count(),
            Some(Count {
                n: 2,
                of: 2,
                phase: 1
            })
        );
        // An older server counts nothing.
        assert_eq!(Count::of_turn(0, 0, 0), None);
        assert_eq!(
            Count::of_turn(3, 4, 2),
            Some(Count {
                n: 3,
                of: 4,
                phase: 2
            })
        );
    }

    #[test]
    fn refusals_and_a_lost_connection() {
        let (mut play, _) = BattlePlay::start(boss());
        play.on_server(&ServerMsg::BossRefused {
            reason: BossRefusal::Locked {
                missing: Missing::Masters(Vec::new()),
            },
            line: None,
        });
        assert!(matches!(play.screen(), Screen::Locked(_)));

        let mut play = fighting(attack(&["a"]), state(100, 2, 3, 1));
        play.answer(BossPick::Technique(tech("a")));
        play.on_server(&ServerMsg::BossRefused {
            reason: BossRefusal::SlowDown,
            line: None,
        });
        assert!(play.can_pick(), "nothing changed: answer again");
        play.on_disconnect();
        assert_eq!(play.screen(), &Screen::Stopped(Stop::Lost));
        assert!(!play.can_pick());
        // Another boss's start is not this fight's.
        let (mut other, _) = BattlePlay::start(boss());
        assert!(!other.on_server(&ServerMsg::BossStarted {
            boss: BossId::new("other").unwrap(),
            state: state(100, 2, 3, 1),
            lines: None,
        }));
    }

    /// A fight that stops leaves nothing of its last turn on the screen.
    #[test]
    fn a_stopped_fight_forgets_its_last_turn() {
        let mut hurt = fighting(attack(&["a", "b"]), state(100, 2, 3, 1));
        hurt.answer(BossPick::Technique(tech("a")));
        hurt.on_server(&ServerMsg::BossResult {
            right: false,
            reveal: BossPick::Technique(tech("b")),
            why: "It only waits.".to_string(),
            state: state(75, 2, 3, 1),
        });
        hurt.on_server(&ServerMsg::BossCoffee {
            healed: 25,
            state: state(100, 1, 3, 1),
        });
        assert!(hurt.result().is_some() && hurt.healed().is_some());

        let mut lost = hurt.clone();
        lost.on_disconnect();
        let mut refused = hurt;
        refused.on_server(&ServerMsg::BossRefused {
            reason: BossRefusal::ServerError,
            line: None,
        });
        for play in [lost, refused] {
            assert!(matches!(play.screen(), Screen::Stopped(_)));
            assert!(play.result().is_none());
            assert_eq!(play.healed(), None);
        }
    }

    #[test]
    fn catalog_refight_opens_battle() {
        // Both bosses beaten: the screen still holds the last fight, won.
        let golem = BossId::new("jvm-golem").unwrap();
        let mut last = fighting(attack(&["a"]), state(100, 2, 1, 1));
        last.on_server(&ServerMsg::BossOver {
            won: true,
            state: state(100, 2, 0, 2),
            receipt: None,
            boss: Some(boss()),
        });
        // The catalog's re-fight of the first boss: the server starts it.
        let started = ServerMsg::BossStarted {
            boss: golem.clone(),
            state: state(100, 2, 6, 1),
            lines: None,
        };
        assert!(BattlePlay::needs_screen(Some(&last), &golem));
        assert!(BattlePlay::needs_screen(None, &golem));
        let mut play = BattlePlay::following(golem.clone());
        assert!(play.on_server(&started));
        assert_eq!(play.screen(), &Screen::Rules);
        // The screen that asked for it already waits for it.
        let (asked, _) = BattlePlay::start(golem.clone());
        assert!(!BattlePlay::needs_screen(Some(&asked), &golem));
    }
}
