//! The content crate's synthetic fixtures, shared by the importer tests
//! (`import.rs`) and the content route tests (`content.rs`). Every text
//! there is invented; nothing comes from `lambdaria-quiz` (ADR 004).

use std::path::{Path, PathBuf};

use lambdaria_content::quiz::QuizTree;

/// The content crate's synthetic fixtures.
pub fn fixtures() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../content/tests/fixtures")
}

pub fn content_dir() -> PathBuf {
    fixtures().join("content")
}

pub fn quiz_dir() -> PathBuf {
    fixtures().join("quiz")
}

/// Which quiz texts [`quiz_strings`] collects.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BossNames {
    /// Every text, boss names included: for the logs, which carry none.
    Include,
    /// Every text but the boss names: the outline shows each boss's name
    /// on purpose (it is not an answer), so the routes may carry it.
    Exclude,
}

/// Every text of the fixture quiz files: questions, options, code, hints,
/// explanations, logs, notes and the bosses' lines and attacks.
pub fn quiz_strings(quiz: &QuizTree, boss_names: BossNames) -> Vec<String> {
    let mut out = Vec::new();
    for master in &quiz.masters {
        for text in master.texts.values() {
            let data = &text.data;
            for question in data.questions.values() {
                out.extend(question.q.clone());
                out.extend(question.options.clone());
                out.extend(question.code.clone());
                out.push(question.why.clone());
            }
            for trap in data.traps.values() {
                out.extend([trap.code.clone(), trap.hint.clone(), trap.why.clone()]);
            }
            for incident in data.incidents.values() {
                out.extend([
                    incident.log.clone(),
                    incident.q.clone(),
                    incident.why.clone(),
                ]);
                out.extend(incident.options.clone());
                out.extend(incident.hint.clone());
                out.extend(incident.notes.values().cloned());
            }
        }
    }
    for boss in &quiz.bosses {
        for text in boss.texts.values() {
            let data = &text.data;
            let lines = &data.lines;
            if boss_names == BossNames::Include {
                out.push(data.name.clone());
            }
            out.extend([
                lines.start.clone(),
                lines.phase2.clone(),
                lines.defeat.clone(),
                lines.victory.clone(),
                lines.locked.clone(),
            ]);
            for attack in data.attacks.values() {
                out.extend([
                    attack.name.clone(),
                    attack.title.clone(),
                    attack.text.clone(),
                    attack.why.clone(),
                ]);
            }
            for question in data.phase2.values() {
                out.extend(question.q.clone());
                out.extend(question.options.clone());
                out.extend(question.code.clone());
                out.push(question.why.clone());
            }
        }
    }
    out
}

/// The distinctive lines of `strings`: a short text (an option such as
/// "-") may well be part of a path, a field name or a lesson, so only lines
/// of 12 characters or more count.
pub fn distinctive_lines(strings: &[String]) -> Vec<&str> {
    strings
        .iter()
        .flat_map(|s| s.lines())
        .map(str::trim)
        .filter(|line| line.chars().count() >= 12)
        .collect()
}
