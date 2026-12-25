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
//! `Locked` refusal), the turn's counters, a ticket's header and whether a
//! phase 2 choice's options are code.

use std::collections::BTreeSet;

use lambdaria_content::bundle::{Assessment, AttackItemText, BossAssessment, BossItemText};
use lambdaria_content::quiz;
use lambdaria_shared::battle::{Battle, Outcome, Turn};
use lambdaria_shared::content::{BossId, IslandRef, Lang, TechniqueId};
use lambdaria_shared::lesson::Outline;
use lambdaria_shared::moderation::QuestionPlace;
use lambdaria_shared::progress::{self, Missing};
use lambdaria_shared::protocol::ServerMsg;
use lambdaria_shared::study::{
    AttackFormat, BossLines, BossPick, BossRefusal, BossView, QuestionView, TicketView,
};

use crate::study::{self, Player, Question, Rng, Served};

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
    /// The order of the options shown for the current phase 2 item.
    order: Vec<u8>,
    /// The technique buttons shown for the current attack: a pick must
    /// be one of them.
    offered: Vec<TechniqueId>,
    rng: Rng,
}

/// A phase 1 attack, its right technique and its text in the player's
/// language.
#[derive(Debug)]
struct Attack {
    id: String,
    format: AttackFormat,
    right: TechniqueId,
    text: AttackItemText,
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
    let item = assessment
        .bosses
        .iter()
        .find(|item| item.id == boss.as_str())
        .ok_or(BossRefusal::AssessmentUnavailable)?;

    // Book ch. 8 (vectors): the attacks in a random order, chosen once
    // for the fight; the battle then knows them by index only.
    let attacks = rng
        .order(item.attacks.len())
        .into_iter()
        .map(|i| attack(item, usize::from(i), lang))
        .collect::<Result<Vec<Attack>, BossRefusal>>()?;
    let questions = item
        .phase2
        .iter()
        // The phase 2 items follow the chapters' rule: the player's track
        // variant under the same id, else the original (ADR 035).
        .map(|question| {
            let track = player.track();
            let variant = question.variant_for(track).map(|variant| variant.track);
            study::question(&question.for_track(track), lang, variant)
        })
        .collect::<Result<Vec<Question>, _>>()
        .map_err(|_| BossRefusal::AssessmentUnavailable)?;
    if attacks.is_empty() && questions.is_empty() {
        return Err(BossRefusal::AssessmentUnavailable);
    }
    Ok(Fight {
        boss: boss.clone(),
        lines: study::in_lang(&item.texts, lang).map(boss_lines),
        battle: Battle::new(attacks.len(), questions.len()),
        attacks,
        questions,
        owned: island_techniques(outline, progress, island),
        order: Vec::new(),
        offered: Vec::new(),
        rng,
    })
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
fn find_island<'a>(outline: &'a Outline, id: &BossId) -> Option<&'a IslandRef> {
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
        // Book ch. 6 (match): an attack and a phase 2 item are shown
        // differently; the compiler checks both are handled.
        let (view, size) = match turn {
            Turn::Attack(i) => {
                let attack = &self.attacks[i];
                self.offered = attack_options(&self.owned, &attack.right, &mut self.rng);
                let view = BossView::Attack {
                    id: attack.id.clone(),
                    format: attack.format,
                    name: attack.text.name.clone(),
                    title: attack.text.title.clone(),
                    text: attack.text.text.clone(),
                    options: self.offered.clone(),
                    // The header is part of the card's text: no answer.
                    ticket: (attack.format == AttackFormat::Ticket)
                        .then(|| ticket(&attack.text.text)),
                };
                (view, self.attacks.len())
            }
            Turn::Phase2(i) => {
                let question = &self.questions[i];
                self.order = self.rng.order(question.options());
                let mut asked = question.view(&self.order);
                // A choice that comes with code is the Atlas `codigo`: its
                // options are code, drawn monospaced. Which one is right
                // is still not said.
                if let QuestionView::Choice { code, lang, .. } = &mut asked
                    && question.has_code()
                {
                    *code = true;
                    *lang = question.lang().map(str::to_string);
                }
                let view = BossView::Question {
                    id: question.id().clone(),
                    view: asked,
                };
                (view, self.questions.len())
            }
        };
        // Item `n` of the phase's `size`: the ones beaten, plus this one.
        // A wrong answer puts the item back, so the count stays.
        let beaten = size.saturating_sub(self.battle.left_in_phase());
        Some(ServerMsg::BossTurn {
            view,
            n: u8::try_from(beaten + 1).unwrap_or(u8::MAX),
            of: u8::try_from(size).unwrap_or(u8::MAX),
            phase: self.battle.state().phase,
        })
    }

    /// Judges `pick` against the item asked now and tells the battle. The
    /// result reveals the right technique or answer, and the why, right or
    /// wrong (the Atlas behavior). A pick the item did not offer (see
    /// [`Fight::offers`]) is refused with `InvalidPick` before the battle
    /// hears of it: no health lost, nothing requeued.
    pub fn answer(&mut self, pick: &BossPick) -> Result<Answered, BossRefusal> {
        let turn = self.battle.current().ok_or(BossRefusal::NoBattle)?;
        if !self.offers(turn, pick) {
            return Err(BossRefusal::InvalidPick);
        }
        let (right, reveal, why, question) = match turn {
            Turn::Attack(i) => {
                let attack = &self.attacks[i];
                let right = matches!(pick, BossPick::Technique(id) if *id == attack.right);
                let reveal = BossPick::Technique(attack.right.clone());
                (right, reveal, attack.text.why.clone(), None)
            }
            Turn::Phase2(i) => {
                let question = &self.questions[i];
                // `offers` let only an answer through.
                let right = match pick {
                    BossPick::Answer(pick) => question.judge(&self.order, *pick).is_some(),
                    BossPick::Technique(_) => false,
                };
                let reveal = BossPick::Answer(question.right_pick(&self.order));
                let served = question.served(QuestionPlace::Boss, self.boss.as_str());
                (right, reveal, question.why().to_string(), Some(served))
            }
        };
        let outcome = self.battle.answer(right);
        Ok(Answered {
            result: ServerMsg::BossResult {
                right,
                reveal,
                why,
                state: self.battle.state(),
            },
            outcome,
            question,
        })
    }

    /// Whether `pick` is one of the choices `turn` showed: one of the
    /// attack's technique buttons, or an option or line of the phase 2
    /// question in this asking. A pick of the other phase's kind is not.
    fn offers(&self, turn: Turn, pick: &BossPick) -> bool {
        match (turn, pick) {
            (Turn::Attack(_), BossPick::Technique(id)) => self.offered.contains(id),
            (Turn::Phase2(i), BossPick::Answer(pick)) => {
                self.questions[i].offers(&self.order, *pick)
            }
            _ => false,
        }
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
mod tests {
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
}
