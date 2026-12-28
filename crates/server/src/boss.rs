//! A solo boss fight, judged on the server (M3 Task 14, ADR 033).
//!
//! Like a study session (`study.rs`), a fight is pure: it reads the
//! outline, the boss's assessment and the player's progress it is given,
//! and answers each boss message with the frames to send or a refusal.
//! The connection (`ws.rs`) records a victory and sends the frames.
//!
//! The rules (health, coffees, queues) are `shared::battle::Battle`, which
//! never sees an answer: this module judges each one against the key and
//! tells the battle "right" or "wrong". The right technique or answer is
//! sent only in `BossResult`, after the player answered.
//!
//! M4 adds what the battle screen shows around the items, none of it an
//! answer: the boss's lines (`BossStarted`, and the `locked` line of a
//! `Locked` refusal), the turn's counters and a ticket's header.
//!
//! The group fight (M8, `boss/group.rs`) has other rules and the same
//! items. What both do with an item is in plain functions here: [`attacks`]
//! and [`question`] build items, [`shuffle`] and [`view`] show one, and
//! [`judge`] judges an answer.

use std::collections::BTreeSet;
use std::fmt;

use lambdaria_content::bundle::{
    Assessment, AttackItemText, BossAssessment, BossItemText, QuestionItem,
};
use lambdaria_content::quiz;
use lambdaria_shared::battle::{Battle, Outcome, Turn};
use lambdaria_shared::content::{BossId, IslandRef, Lang, TechniqueId, Track};
use lambdaria_shared::lesson::Outline;
use lambdaria_shared::moderation::QuestionPlace;
use lambdaria_shared::progress::{self, Missing};
use lambdaria_shared::protocol::ServerMsg;
use lambdaria_shared::study::{
    AttackFormat, BossLines, BossPick, BossRefusal, BossView, Pick, TicketView,
};

use crate::study::{self, Player, Question, Rng, Served};

// Book ch. 7 (modules): a child module, in `src/boss/group.rs`. It can use
// the private items of this file, its parent, so the functions both fights
// share are not opened to the rest of the crate.
pub mod group;

/// The most technique buttons an attack offers (the Atlas
/// `MAX_TECNICAS`); the right one is always among them.
pub const MAX_OPTIONS: usize = 8;

/// The longest boss id `StartBoss` looks up, in bytes. Content ids are
/// far shorter; a longer one is unknown without any lookup.
// Book ch. 8 (strings): `str::len` counts bytes, not characters. A boss
// id is kebab-case ASCII, where the two are the same, and the byte count
// is what bounds the work: it is free to read, while counting `chars()`
// walks the whole string.
pub const MAX_BOSS_ID_LEN: usize = 64;

/// One fight against one boss, on one connection.
#[derive(Debug)]
pub struct Fight {
    boss: BossId,
    /// The boss's lines in the player's language, for `BossStarted`.
    lines: Option<BossLines>,
    battle: Battle,
    /// The attacks, in this fight's shuffled order: the battle's
    /// `Turn::Attack(i)` is `attacks[i]`.
    attacks: Vec<Attack>,
    /// The phase 2 items, in the content's order.
    questions: Vec<Question>,
    /// The player's techniques from this boss's island: what an attack
    /// offers, besides the right one.
    owned: Vec<TechniqueId>,
    /// The choices shown for the current item.
    shown: Shown,
    rng: Rng,
}

/// A phase 1 attack, its right technique and its text in the player's
/// language.
struct Attack {
    id: String,
    format: AttackFormat,
    right: TechniqueId,
    text: AttackItemText,
}

// Book ch. 10 (traits): written by hand, not derived, so printing a fight
// never shows an attack's right technique or its explanation.
impl fmt::Debug for Attack {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Attack")
            .field("id", &self.id)
            .finish_non_exhaustive()
    }
}

/// The item a turn asks, borrowed from the fight that owns it.
// Book ch. 6 (match): an attack and a phase 2 item are shown and judged
// differently; the compiler checks that both are handled.
#[derive(Clone, Copy)]
enum Item<'a> {
    Attack(&'a Attack),
    Question(&'a Question),
}

/// The choices one asking of an item showed. It never says which is right.
#[derive(Debug, Default)]
struct Shown {
    /// An attack's technique buttons: a pick must be one of them. Empty for
    /// a phase 2 item.
    offered: Vec<TechniqueId>,
    /// The order of a phase 2 item's options (see [`Rng::order`]). Empty
    /// for an attack and for a question without options.
    order: Vec<u8>,
    /// The places of the choices a help took away, which can no longer be
    /// picked. The others keep their places. Always empty in a solo fight.
    removed: Vec<u8>,
}

/// What a judged answer says. Only for after the answer: it has the right
/// one.
#[derive(Debug)]
pub struct Verdict {
    pub right: bool,
    pub reveal: BossPick,
    pub why: String,
}

/// What the items need to know of a player who may fight the boss.
struct Fighter {
    /// The player's techniques from the boss's island.
    owned: Vec<TechniqueId>,
    /// The track whose variants the player is asked (ADR 035).
    track: Option<Track>,
}

/// What an answer did: the `BossResult` frame and how the fight goes on.
#[derive(Debug)]
pub struct Answered {
    pub result: ServerMsg,
    pub outcome: Outcome,
    /// The question that was answered, for a report about it (ADR 050);
    /// `None` for an attack, which is no question.
    pub question: Option<Served>,
}

/// Starts a fight against `boss` for `player`, or says why not.
///
/// - The content must have the quiz (`AssessmentUnavailable`).
/// - The boss must be in the outline and available (Task 9's
///   `boss_available`): its island open, its masters done and its
///   bosses beaten (`Locked` with what is missing).
/// - A guest may fight only on the first island of each track
///   (`SignInToPlay`). A beaten boss may be fought again.
pub fn start(
    outline: &Outline,
    assessment: Option<&Assessment>,
    boss: &BossId,
    player: Player<'_>,
    lang: Lang,
    mut rng: Rng,
) -> Result<Fight, BossRefusal> {
    let assessment = assessment.ok_or(BossRefusal::AssessmentUnavailable)?;
    let fighter = admit(outline, boss, player)?;
    let item = find_item(assessment, boss)?;
    let attacks = attacks(item, lang, &mut rng)?;
    let questions = item
        .phase2
        .iter()
        .map(|item| question(item, fighter.track, lang))
        .collect::<Result<Vec<Question>, BossRefusal>>()?;
    if attacks.is_empty() && questions.is_empty() {
        return Err(BossRefusal::AssessmentUnavailable);
    }
    Ok(Fight {
        boss: boss.clone(),
        lines: study::in_lang(&item.texts, lang).map(boss_lines),
        battle: Battle::new(attacks.len(), questions.len()),
        attacks,
        questions,
        owned: fighter.owned,
        shown: Shown::default(),
        rng,
    })
}

/// Whether `player` may fight `boss`, by the same rules as [`start`], and
/// the content has a quiz for it. A group asks this of whoever opens it or
/// joins it (ADR 061); nothing is started.
pub fn may_fight(
    outline: &Outline,
    assessment: Option<&Assessment>,
    boss: &BossId,
    player: Player<'_>,
) -> Result<(), BossRefusal> {
    let assessment = assessment.ok_or(BossRefusal::AssessmentUnavailable)?;
    admit(outline, boss, player)?;
    find_item(assessment, boss)?;
    Ok(())
}

/// Checks that `player` may fight `boss` (see [`start`]) and gathers what
/// the items need to know of them.
fn admit(outline: &Outline, boss: &BossId, player: Player<'_>) -> Result<Fighter, BossRefusal> {
    let island = find_island(outline, boss).ok_or(BossRefusal::Locked {
        missing: Missing::UnknownBoss,
    })?;
    let progress = match player {
        Player::Guest(progress) => {
            if !progress::guest_may_play(outline, island) {
                return Err(BossRefusal::SignInToPlay);
            }
            progress
        }
        Player::Account { progress, .. } => progress,
    };
    progress::boss_available(outline, progress, boss)
        .map_err(|missing| BossRefusal::Locked { missing })?;
    Ok(Fighter {
        owned: island_techniques(outline, progress, island),
        track: player.track(),
    })
}

/// The assessment of `boss`.
// Book ch. 10 (lifetimes): the answer borrows from the assessment, not from
// the id it was found by, and `'a` says so.
fn find_item<'a>(
    assessment: &'a Assessment,
    boss: &BossId,
) -> Result<&'a BossAssessment, BossRefusal> {
    assessment
        .bosses
        .iter()
        .find(|item| item.id == boss.as_str())
        .ok_or(BossRefusal::AssessmentUnavailable)
}

/// The `locked` line of `boss` in `lang` (or Portuguese), for a `Locked`
/// refusal: `None` when the boss is unknown, or the content has no quiz.
pub fn locked_line(assessment: Option<&Assessment>, boss: &BossId, lang: Lang) -> Option<String> {
    let item = assessment?
        .bosses
        .iter()
        .find(|item| item.id == boss.as_str())?;
    // Book ch. 6 (Option): `?` returns `None` early at each missing step;
    // `map` copies the line out only when there is a text.
    study::in_lang(&item.texts, lang).map(|text| text.locked.clone())
}

/// The four fight lines of a boss's text; the `locked` line stays out.
fn boss_lines(text: &BossItemText) -> BossLines {
    BossLines {
        start: text.start.clone(),
        phase2: text.phase2.clone(),
        defeat: text.defeat.clone(),
        victory: text.victory.clone(),
    }
}

/// The separator between the parts of a ticket's header, as the content
/// writes it: `"INC-6120 · SEV-2 · Customers get 403..."`.
const TICKET_SEPARATOR: &str = " · ";

/// The header of a ticket's `text`: an id (`INC-6120`, `TICKET-377`: capital
/// letters, a dash, digits) first, then a severity (`SEV-2`), each only when
/// the text starts with it; `body` is the text after them. A text without
/// either is all body. The text itself is not changed.
fn ticket(text: &str) -> TicketView {
    let (id, rest) = header_part(text, |prefix| prefix != "SEV");
    let (severity, body) = header_part(rest, |prefix| prefix == "SEV");
    TicketView {
        id,
        severity,
        body: body.to_string(),
    }
}

/// The first part of `text`, when it is a ticket code whose prefix
/// `prefix_ok` accepts, and the text after it; otherwise `None` and the
/// whole text.
fn header_part(text: &str, prefix_ok: fn(&str) -> bool) -> (Option<String>, &str) {
    // Book ch. 8 (strings): `split_once` gives the part before the first
    // separator and the rest, or `None` when there is no separator. The
    // rest is a slice of `text`: nothing is copied but the code itself.
    match text.split_once(TICKET_SEPARATOR) {
        Some((part, rest)) if ticket_code(part, prefix_ok) => (Some(part.to_string()), rest),
        _ => (None, text),
    }
}

/// Whether `part` is `<PREFIX>-<digits>` with an all-capitals prefix that
/// `prefix_ok` accepts.
fn ticket_code(part: &str, prefix_ok: fn(&str) -> bool) -> bool {
    match part.split_once('-') {
        Some((prefix, number)) => {
            !prefix.is_empty()
                && prefix.chars().all(|c| c.is_ascii_uppercase())
                && !number.is_empty()
                && number.chars().all(|c| c.is_ascii_digit())
                && prefix_ok(prefix)
        }
        None => false,
    }
}

/// The attacks of `item` in a random order, chosen once for the fight.
fn attacks(item: &BossAssessment, lang: Lang, rng: &mut Rng) -> Result<Vec<Attack>, BossRefusal> {
    // Book ch. 8 (vectors): the battle then knows the attacks by index
    // only, their place in this `Vec`.
    rng.order(item.attacks.len())
        .into_iter()
        .map(|i| attack(item, usize::from(i), lang))
        .collect()
}

/// A phase 2 item for a player on `track`. It follows the chapters' rule:
/// the track's variant under the same id, else the original (ADR 035).
fn question(
    item: &QuestionItem,
    track: Option<Track>,
    lang: Lang,
) -> Result<Question, BossRefusal> {
    let variant = item.variant_for(track).map(|variant| variant.track);
    study::question(&item.for_track(track), lang, variant)
        .map_err(|_| BossRefusal::AssessmentUnavailable)
}

/// Attack `i` of `item`, with its text in `lang` (or Portuguese).
fn attack(item: &BossAssessment, i: usize, lang: Lang) -> Result<Attack, BossRefusal> {
    let missing = BossRefusal::AssessmentUnavailable;
    let attack = item.attacks.get(i).ok_or(missing.clone())?;
    Ok(Attack {
        id: attack.id.clone(),
        format: format(attack.format),
        right: attack.right.clone(),
        text: study::in_lang(&attack.texts, lang).ok_or(missing)?.clone(),
    })
}

fn format(format: quiz::AttackFormat) -> AttackFormat {
    match format {
        quiz::AttackFormat::Stack => AttackFormat::Stack,
        quiz::AttackFormat::Log => AttackFormat::Log,
        quiz::AttackFormat::Ticket => AttackFormat::Ticket,
    }
}

/// The island of boss `id`.
pub fn find_island<'a>(outline: &'a Outline, id: &BossId) -> Option<&'a IslandRef> {
    outline
        .tracks
        .iter()
        .flat_map(|track| &track.islands)
        .find(|island| island.bosses.iter().any(|boss| &boss.id == id))
        .map(|island| &island.island)
}

/// The techniques in the player's backpack that a master of `island`
/// gives: the Atlas offers only the region's techniques.
fn island_techniques(
    outline: &Outline,
    progress: &progress::Progress,
    island: &IslandRef,
) -> Vec<TechniqueId> {
    let backpack = progress::techniques(outline, progress);
    let taught: BTreeSet<&TechniqueId> = outline
        .tracks
        .iter()
        .flat_map(|track| &track.islands)
        .filter(|candidate| &candidate.island == island)
        .flat_map(|island| &island.masters)
        .flat_map(|master| &master.techniques)
        .collect();
    backpack
        .into_iter()
        .filter(|technique| taught.contains(technique))
        .collect()
}

/// The buttons of an attack: `owned` plus `right`, each once; when there
/// are more than [`MAX_OPTIONS`], the right one and a random draw of the
/// others. Shuffled, so the right one's place says nothing.
fn attack_options(owned: &[TechniqueId], right: &TechniqueId, rng: &mut Rng) -> Vec<TechniqueId> {
    let others: Vec<&TechniqueId> = owned.iter().filter(|id| *id != right).collect();
    let mut options: Vec<TechniqueId> = vec![right.clone()];
    options.extend(
        rng.order(others.len())
            .into_iter()
            .take(MAX_OPTIONS - 1)
            .map(|i| others[usize::from(i)].clone()),
    );
    rng.order(options.len())
        .into_iter()
        .map(|i| options[usize::from(i)].clone())
        .collect()
}

/// The item `turn` names, in a fight's `attacks` and `questions`.
// Book ch. 4 (borrowing): it takes the two lists, not the whole fight, so
// its caller can still change the fight's other fields, such as `rng`,
// while it holds the item.
fn item_of<'a>(turn: Turn, attacks: &'a [Attack], questions: &'a [Question]) -> Item<'a> {
    match turn {
        Turn::Attack(i) => Item::Attack(&attacks[i]),
        Turn::Phase2(i) => Item::Question(&questions[i]),
    }
}

/// New choices for one asking of `item`, for a player with the techniques
/// `owned`: other buttons or another order each time.
fn shuffle(item: Item<'_>, owned: &[TechniqueId], rng: &mut Rng) -> Shown {
    match item {
        Item::Attack(attack) => Shown {
            offered: attack_options(owned, &attack.right, rng),
            ..Shown::default()
        },
        Item::Question(question) => Shown {
            order: rng.order(question.options()),
            ..Shown::default()
        },
    }
}

/// `item` as the players see it, with the choices of `shown`. Never the
/// right one.
fn view(item: Item<'_>, shown: &Shown) -> BossView {
    match item {
        Item::Attack(attack) => BossView::Attack {
            id: attack.id.clone(),
            format: attack.format,
            name: attack.text.name.clone(),
            title: attack.text.title.clone(),
            text: attack.text.text.clone(),
            options: shown.offered.clone(),
            // The header is part of the card's text: no answer.
            ticket: (attack.format == AttackFormat::Ticket).then(|| ticket(&attack.text.text)),
        },
        Item::Question(question) => BossView::Question {
            id: question.id().clone(),
            view: question.view(&shown.order),
        },
    }
}

/// Judges `pick` against `item` as `shown`; `None` for a pick it did not
/// offer (see [`offers`]). The verdict reveals the right technique or
/// answer, and the why, right or wrong (the Atlas behavior).
fn judge(item: Item<'_>, shown: &Shown, pick: &BossPick) -> Option<Verdict> {
    if !offers(item, shown, pick) {
        return None;
    }
    let verdict = match item {
        Item::Attack(attack) => Verdict {
            right: matches!(pick, BossPick::Technique(id) if *id == attack.right),
            reveal: BossPick::Technique(attack.right.clone()),
            why: attack.text.why.clone(),
        },
        Item::Question(question) => Verdict {
            // `offers` let only an answer through.
            right: match pick {
                BossPick::Answer(pick) => question.judge(&shown.order, *pick).is_some(),
                BossPick::Technique(_) => false,
            },
            reveal: BossPick::Answer(question.right_pick(&shown.order)),
            why: question.why().to_string(),
        },
    };
    Some(verdict)
}

/// Whether `pick` is one of the choices `item` still shows: one of the
/// attack's technique buttons, or an option or line of the phase 2 question
/// in this asking, and not one a help removed. A pick of the other phase's
/// kind is not.
fn offers(item: Item<'_>, shown: &Shown, pick: &BossPick) -> bool {
    match (item, pick) {
        // Book ch. 13 (iterators): `zip` pairs each button with its place,
        // counted from 0.
        (Item::Attack(_), BossPick::Technique(id)) => (0u8..)
            .zip(&shown.offered)
            .any(|(place, offered)| offered == id && !shown.removed.contains(&place)),
        (Item::Question(question), BossPick::Answer(pick)) => {
            let removed = matches!(pick, Pick::Option(place) if shown.removed.contains(place));
            question.offers(&shown.order, *pick) && !removed
        }
        _ => false,
    }
}

/// Which item of its phase is asked now, and how many the phase has: the
/// ones beaten, plus this one. A wrong answer puts the item back, so the
/// count stays.
fn counter(size: usize, left: usize) -> (u8, u8) {
    let beaten = size.saturating_sub(left);
    (
        u8::try_from(beaten + 1).unwrap_or(u8::MAX),
        u8::try_from(size).unwrap_or(u8::MAX),
    )
}

// Book ch. 5 (methods): the fight's steps, each answering one boss message.
impl Fight {
    pub fn boss(&self) -> &BossId {
        &self.boss
    }

    /// The `BossStarted` frame, with the boss's lines.
    pub fn started(&self) -> ServerMsg {
        ServerMsg::BossStarted {
            boss: self.boss.clone(),
            state: self.battle.state(),
            lines: self.lines.clone(),
        }
    }

    /// The `BossTurn` frame for the item to answer now, with new shuffles
    /// and its counters; `None` once the fight is over.
    pub fn turn(&mut self) -> Option<ServerMsg> {
        let turn = self.battle.current()?;
        let item = item_of(turn, &self.attacks, &self.questions);
        self.shown = shuffle(item, &self.owned, &mut self.rng);
        let size = match turn {
            Turn::Attack(_) => self.attacks.len(),
            Turn::Phase2(_) => self.questions.len(),
        };
        let (n, of) = counter(size, self.battle.left_in_phase());
        Some(ServerMsg::BossTurn {
            view: view(item, &self.shown),
            n,
            of,
            phase: self.battle.state().phase,
        })
    }

    /// Judges `pick` against the item asked now and tells the battle. The
    /// result reveals the right technique or answer, and the why, right or
    /// wrong (the Atlas behavior). A pick the item did not offer (see
    /// [`offers`]) is refused with `InvalidPick` before the battle
    /// hears of it: no health lost, nothing requeued.
    pub fn answer(&mut self, pick: &BossPick) -> Result<Answered, BossRefusal> {
        let turn = self.battle.current().ok_or(BossRefusal::NoBattle)?;
        let item = item_of(turn, &self.attacks, &self.questions);
        let verdict = judge(item, &self.shown, pick).ok_or(BossRefusal::InvalidPick)?;
        let question = match item {
            Item::Attack(_) => None,
            Item::Question(question) => {
                Some(question.served(QuestionPlace::Boss, self.boss.as_str()))
            }
        };
        let outcome = self.battle.answer(verdict.right);
        Ok(Answered {
            result: ServerMsg::BossResult {
                right: verdict.right,
                reveal: verdict.reveal,
                why: verdict.why,
                state: self.battle.state(),
            },
            outcome,
            question,
        })
    }

    /// Drinks a coffee: the `BossCoffee` frame, or `NoCoffee` when none is
    /// left or health is full.
    pub fn coffee(&mut self) -> Result<ServerMsg, BossRefusal> {
        let healed = self.battle.coffee().map_err(|_| BossRefusal::NoCoffee)?;
        Ok(ServerMsg::BossCoffee {
            healed,
            state: self.battle.state(),
        })
    }

    /// The `BossOver` frame, naming the boss; the connection adds a
    /// guest's receipt.
    pub fn over(&self, won: bool) -> ServerMsg {
        ServerMsg::BossOver {
            won,
            state: self.battle.state(),
            receipt: None,
            boss: Some(self.boss.clone()),
        }
    }
}

#[cfg(test)]
pub(crate) mod fixtures;

#[cfg(test)]
mod tests {
    use super::fixtures::{assessment, boss, choices, done, id_of, outline, right_pick};
    use super::*;

    fn t(id: &str) -> TechniqueId {
        TechniqueId::new(id).unwrap()
    }

    /// With a full backpack, an attack still offers at most 8 buttons,
    /// the right one always among them, each once.
    #[test]
    fn options_capped_with_right_one_in() {
        let owned: Vec<TechniqueId> = (0..20).map(|i| t(&format!("tech-{i}"))).collect();
        let right = t("tech-13");
        for seed in 0..50 {
            let options = attack_options(&owned, &right, &mut Rng::new(seed));
            assert_eq!(options.len(), MAX_OPTIONS);
            assert!(options.contains(&right));
            let unique: BTreeSet<&TechniqueId> = options.iter().collect();
            assert_eq!(unique.len(), options.len());
        }
        // A right technique the player does not have is added.
        let options = attack_options(&owned[..2], &t("new-one"), &mut Rng::new(1));
        assert_eq!(options.len(), 3);
        assert!(options.contains(&t("new-one")));
    }

    /// A ticket's header: an id, then a severity, each only when the text
    /// starts with one; the body is the rest. Other leading parts stay in
    /// the body.
    #[test]
    fn ticket_header_from_text() {
        let view = |id: Option<&str>, severity: Option<&str>, body: &str| TicketView {
            id: id.map(str::to_string),
            severity: severity.map(str::to_string),
            body: body.to_string(),
        };
        assert_eq!(
            ticket("INC-6120 · SEV-2 · Customers get 403."),
            view(Some("INC-6120"), Some("SEV-2"), "Customers get 403.")
        );
        assert_eq!(
            ticket("TICKET-377 · The report page eats memory."),
            view(Some("TICKET-377"), None, "The report page eats memory.")
        );
        assert_eq!(
            ticket("SEV-3 · The batch is off."),
            view(None, Some("SEV-3"), "The batch is off.")
        );
        assert_eq!(
            ticket("PR-902 · In review · Rewrites the check."),
            view(Some("PR-902"), None, "In review · Rewrites the check.")
        );
        for text in [
            "OFFER · US · Offer A.",
            "Draft postmortem of INC-5190, already closed · Cause: x",
            "INC-12",
            "inc-12 · lower case",
            "INC- · no digits",
            "",
        ] {
            assert_eq!(ticket(text), view(None, None, text), "{text}");
        }
    }

    /// The right one's place moves between askings.
    #[test]
    fn right_one_is_not_always_first() {
        let owned: Vec<TechniqueId> = (0..5).map(|i| t(&format!("tech-{i}"))).collect();
        let right = t("tech-0");
        let places: BTreeSet<usize> = (0..30)
            .map(|seed| {
                attack_options(&owned, &right, &mut Rng::new(seed))
                    .iter()
                    .position(|id| *id == right)
                    .unwrap()
            })
            .collect();
        assert!(places.len() > 1, "{places:?}");
    }

    /// Who may be in a group against a boss: whoever could fight it alone.
    #[test]
    fn may_fight_asks_what_a_solo_fight_asks() {
        let assessment = assessment();
        let (ready, new) = (done(&["alpha", "beta"]), done(&["alpha"]));
        let account = |progress| Player::Account {
            progress,
            track: None,
        };
        let check =
            |outline: &Outline, player| may_fight(outline, Some(&assessment), &boss(), player);
        assert_eq!(check(&outline(), account(&ready)), Ok(()));
        assert_eq!(check(&outline(), Player::Guest(&ready)), Ok(()));
        for player in [account(&new), Player::Guest(&new)] {
            assert!(matches!(
                check(&outline(), player),
                Err(BossRefusal::Locked {
                    missing: Missing::Masters(_)
                })
            ));
        }

        // The same island as the second of its track: guests stop there,
        // whatever they finished.
        let mut later = outline();
        let mut first = outline().tracks.remove(0).islands.remove(0);
        first.island = IslandRef::try_from("core/zero".to_string()).unwrap();
        first.order = 0;
        first.bosses.clear();
        later.tracks[0].islands.insert(0, first);
        assert_eq!(
            check(&later, Player::Guest(&ready)),
            Err(BossRefusal::SignInToPlay)
        );

        // No quiz at all, no quiz for this boss, and no such boss.
        assert_eq!(
            may_fight(&outline(), None, &boss(), account(&ready)),
            Err(BossRefusal::AssessmentUnavailable)
        );
        let mut without = assessment.clone();
        without.bosses.clear();
        assert_eq!(
            may_fight(&outline(), Some(&without), &boss(), account(&ready)),
            Err(BossRefusal::AssessmentUnavailable)
        );
        let nobody = BossId::new("nobody").unwrap();
        assert_eq!(
            may_fight(&outline(), Some(&assessment), &nobody, account(&ready)),
            Err(BossRefusal::Locked {
                missing: Missing::UnknownBoss
            })
        );
    }

    /// Every turn of one seed, with a wrong first answer: the split of
    /// [`Fight`] into functions kept every call to the random generator, so
    /// the items, buttons and options come in the order they always did.
    #[test]
    fn a_seeded_fight_is_always_the_same() {
        let mut assessment = assessment();
        assessment.bosses[0].attacks.truncate(3);
        assessment.bosses[0].phase2.truncate(3);
        let progress = done(&["alpha", "beta", "gamma"]);
        let player = Player::Account {
            progress: &progress,
            track: None,
        };
        let mut fight = start(
            &outline(),
            Some(&assessment),
            &boss(),
            player,
            Lang::En,
            Rng::new(7),
        )
        .unwrap();
        let mut asked = Vec::new();
        while let Some(turn) = fight.turn() {
            let ServerMsg::BossTurn { view, n, of, phase } = &turn else {
                panic!("expected a turn, got {turn:?}");
            };
            let choices = choices(view).join(", ");
            asked.push(format!("{phase} {n}/{of} {}: {choices}", id_of(view)));
            // The player knows `trace`, which is never right.
            let pick = if asked.len() == 1 {
                BossPick::Technique(t("trace"))
            } else {
                right_pick(view)
            };
            fight.answer(&pick).unwrap();
        }
        assert_eq!(
            asked,
            [
                "1 1/3 attack-2: cache, queue, retry, trace, index",
                "1 1/3 attack-3: retry, cache, trace, index, queue",
                "1 2/3 attack-1: trace, index, queue, retry, cache",
                "1 3/3 attack-2: queue, trace, index, retry, cache",
                "2 1/3 p2-1: wrong a, wrong c, wrong b, right",
                "2 2/3 p2-2: wrong c, wrong a, right, wrong b",
                "2 3/3 p2-3: ",
            ]
        );
    }

    /// Printing a fight says which items it has, never their answers.
    #[test]
    fn debug_shows_no_answer() {
        let mut assessment = assessment();
        for attack in &mut assessment.bosses[0].attacks {
            attack.right = t("secret-move");
        }
        let progress = done(&["alpha", "beta"]);
        let fight = start(
            &outline(),
            Some(&assessment),
            &boss(),
            Player::Guest(&progress),
            Lang::En,
            Rng::new(7),
        )
        .unwrap();
        let printed = format!("{fight:?}");
        assert!(printed.contains("attack-1") && printed.contains("p2-1"));
        for secret in ["secret-move", "because", "answer", "wrong a"] {
            assert!(!printed.contains(secret), "{secret} in {printed}");
        }
    }
}
