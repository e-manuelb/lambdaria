//! Test data for the boss fights: one boss with 8 attacks and 4 phase 2
//! items, on an island with three masters. Everything here is invented.

use lambdaria_content::bundle::{
    AnswerKey, Assessment, AttackItem, AttackItemText, BossAssessment, BossItemText, QuestionItem,
    QuestionItemText, QuestionVariantItem,
};
use lambdaria_content::quiz::AttackFormat;
use lambdaria_shared::content::{
    BossId, IslandRef, Lang, MasterId, QuestionId, TechniqueId, Track,
};
use lambdaria_shared::lesson::{BossOutline, IslandOutline, MasterOutline, Outline, TrackOutline};
use lambdaria_shared::progress::{ChapterProgress, Progress};
use lambdaria_shared::study::{BossPick, BossView, Pick, QuestionView};

/// The techniques of `alpha` and `beta`, the masters the boss requires.
/// Attack 1 is answered by the first, attack 2 by the second, and so on,
/// starting over after the last.
const TECHNIQUES: [&str; 4] = ["cache", "index", "queue", "retry"];

pub(crate) fn m(id: &str) -> MasterId {
    MasterId::new(id).unwrap()
}

pub(crate) fn boss() -> BossId {
    BossId::new("hydra").unwrap()
}

fn t(id: &str) -> TechniqueId {
    TechniqueId::new(id).unwrap()
}

fn master(id: &str, techniques: &[&str]) -> MasterOutline {
    MasterOutline {
        id: m(id),
        title: id.to_string(),
        track_titles: Default::default(),
        npc: "Ada".to_string(),
        npc_look: None,
        required_chapters: 2,
        has_extra: true,
        techniques: techniques.iter().map(|id| t(id)).collect(),
    }
}

/// One island. Its boss requires `alpha` and `beta`, so whoever fights it
/// has their techniques; `gamma` is optional and gives `trace`.
pub(crate) fn outline() -> Outline {
    Outline {
        version: 1,
        tracks: vec![TrackOutline {
            track: Track::Core,
            name: "Core".to_string(),
            islands: vec![IslandOutline {
                island: IslandRef::try_from("core/one".to_string()).unwrap(),
                order: 1,
                name: "One".to_string(),
                intro: String::new(),
                masters: vec![
                    master("alpha", &TECHNIQUES[..2]),
                    master("beta", &TECHNIQUES[2..]),
                    master("gamma", &["trace"]),
                ],
                bosses: vec![BossOutline {
                    id: boss(),
                    name: "Hydra".to_string(),
                    requires: vec![m("alpha"), m("beta")],
                    requires_bosses: Vec::new(),
                }],
            }],
        }],
    }
}

/// The progress of a player who finished `masters`.
pub(crate) fn done(masters: &[&str]) -> Progress {
    let finished = ChapterProgress {
        required_done: 2,
        ..ChapterProgress::default()
    };
    let mut progress = Progress::default();
    progress
        .chapters
        .extend(masters.iter().map(|id| (m(id), finished)));
    progress
}

fn text(q: String, options: &[&str], code: Option<&str>) -> QuestionItemText {
    QuestionItemText {
        why: format!("because of {q}"),
        q: Some(q),
        options: options.iter().map(|option| option.to_string()).collect(),
        code: code.map(str::to_string),
    }
}

/// A choice question with four options, the right one first in the content.
/// Its Rust variant has other options, all starting with "rust".
pub(crate) fn question(id: &str, chapter: Option<u8>) -> QuestionItem {
    let options = ["right", "wrong a", "wrong b", "wrong c"];
    let rust = ["rust right", "rust wrong a", "rust wrong b", "rust wrong c"];
    QuestionItem {
        id: QuestionId::new(id).unwrap(),
        chapter,
        key: AnswerKey::Choice { answer: 0 },
        tag: "neutral".to_string(),
        lang: None,
        nature: None,
        texts: [
            (Lang::Pt, text(format!("pergunta {id}"), &options, None)),
            (Lang::En, text(format!("question {id}"), &options, None)),
        ]
        .into(),
        variants: vec![QuestionVariantItem {
            track: Track::Rust,
            key: AnswerKey::Choice { answer: 0 },
            tag: "rust".to_string(),
            lang: None,
            texts: [(Lang::Pt, text(format!("rust {id}"), &rust, None))].into(),
        }],
    }
}

/// A question without options: the bug is in line 2 of 3.
fn line_question(id: &str) -> QuestionItem {
    QuestionItem {
        key: AnswerKey::Bug { line: 2 },
        texts: [(Lang::Pt, text(format!("line {id}"), &[], Some("a\nb\nc")))].into(),
        variants: Vec::new(),
        ..question(id, None)
    }
}

fn attack(number: usize) -> AttackItem {
    AttackItem {
        id: format!("attack-{number}"),
        format: AttackFormat::Stack,
        right: t(TECHNIQUES[(number - 1) % TECHNIQUES.len()]),
        texts: [(
            Lang::Pt,
            AttackItemText {
                name: "Name".to_string(),
                title: "Title".to_string(),
                text: "Text".to_string(),
                why: "because".to_string(),
            },
        )]
        .into(),
    }
}

/// The boss's quiz: `attack-1` to `attack-8`, then `p2-1` to `p2-4`, of
/// which `p2-3` is a line question. No master has questions.
pub(crate) fn assessment() -> Assessment {
    Assessment {
        masters: Vec::new(),
        bosses: vec![BossAssessment {
            id: "hydra".to_string(),
            island: "core/one".to_string(),
            requires: vec![m("alpha"), m("beta")],
            requires_bosses: Vec::new(),
            attacks: (1..=8).map(attack).collect(),
            phase2: vec![
                question("p2-1", None),
                question("p2-2", None),
                line_question("p2-3"),
                question("p2-4", None),
            ],
            texts: [(
                Lang::Pt,
                BossItemText {
                    name: "Hydra".to_string(),
                    start: "start".to_string(),
                    phase2: "phase 2".to_string(),
                    defeat: "defeat".to_string(),
                    victory: "victory".to_string(),
                    locked: "locked".to_string(),
                },
            )]
            .into(),
        }],
    }
}

pub(crate) fn id_of(view: &BossView) -> &str {
    match view {
        BossView::Attack { id, .. } => id,
        BossView::Question { id, .. } => id.as_str(),
    }
}

/// The buttons or options of `view`, in the order shown; none for a line
/// question.
pub(crate) fn choices(view: &BossView) -> Vec<String> {
    match view {
        BossView::Attack { options, .. } => {
            options.iter().map(|id| id.as_str().to_string()).collect()
        }
        BossView::Question { view, .. } => match view {
            QuestionView::Choice { options, .. } | QuestionView::Complete { options, .. } => {
                options.clone()
            }
            QuestionView::Bug { .. } => Vec::new(),
        },
    }
}

/// The right answer to `view`, known from how this data is written.
pub(crate) fn right_pick(view: &BossView) -> BossPick {
    match view {
        BossView::Attack { id, .. } => {
            let number: usize = id.trim_start_matches("attack-").parse().unwrap();
            BossPick::Technique(attack(number).right)
        }
        BossView::Question {
            view: QuestionView::Bug { .. },
            ..
        } => BossPick::Answer(Pick::Line(2)),
        BossView::Question { .. } => {
            let place = choices(view)
                .iter()
                .position(|option| option.ends_with("right"))
                .unwrap();
            BossPick::Answer(Pick::Option(u8::try_from(place).unwrap()))
        }
    }
}
