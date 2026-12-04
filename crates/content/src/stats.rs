//! Counts of a content tree and of an assessment tree, for
//! `lambdaria-content stats`.

use std::collections::BTreeMap;

use lambdaria_shared::content::Lang;

use crate::lesson::{ContentTree, MetaRole};
use crate::quiz::QuizTree;

/// Counts for `lambdaria-content stats`, from `meta.toml` files.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Stats {
    pub tracks: usize,
    pub islands: usize,
    pub masters: usize,
    pub chapters: usize,
    pub extra_chapters: usize,
    pub techniques: usize,
    /// IDE files by role: idea, example, trap, incident.
    pub files: BTreeMap<&'static str, usize>,
    pub missing_en: usize,
}

impl Stats {
    pub fn of(tree: &ContentTree) -> Stats {
        let mut stats = Stats {
            tracks: tree.tracks.len(),
            ..Stats::default()
        };
        for island in tree.tracks.iter().flat_map(|track| &track.islands) {
            stats.islands += 1;
            for master in &island.masters {
                stats.masters += 1;
                stats.techniques += master.meta.techniques.len();
                if !master.lessons.contains_key(&Lang::En) {
                    stats.missing_en += 1;
                }
                for chapter in &master.meta.chapters {
                    stats.chapters += 1;
                    stats.extra_chapters += usize::from(chapter.extra);
                    for file in &chapter.files {
                        let role = match file.role {
                            MetaRole::Idea => "idea",
                            MetaRole::Example => "example",
                            MetaRole::Trap => "trap",
                            MetaRole::Incident => "incident",
                        };
                        *stats.files.entry(role).or_insert(0) += 1;
                    }
                }
            }
        }
        stats
    }

    /// The counts as `(name, value)` pairs, in a fixed order.
    pub fn rows(&self) -> Vec<(String, usize)> {
        let mut rows = vec![
            ("tracks".to_string(), self.tracks),
            ("islands".to_string(), self.islands),
            ("masters".to_string(), self.masters),
            ("chapters".to_string(), self.chapters),
            ("extra_chapters".to_string(), self.extra_chapters),
            ("techniques".to_string(), self.techniques),
        ];
        for role in ["idea", "example", "trap", "incident"] {
            let count = self.files.get(role).copied().unwrap_or(0);
            rows.push((format!("files_{role}"), count));
        }
        rows.push(("missing_en".to_string(), self.missing_en));
        rows
    }
}

/// Counts of an assessment tree, for `lambdaria-content stats --quiz`.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct QuizStats {
    pub masters: usize,
    /// Chapter questions by type: choice, bug, complete.
    pub questions: BTreeMap<&'static str, usize>,
    pub traps: usize,
    pub incidents: usize,
    pub bosses: usize,
    pub attacks: usize,
    pub phase2: usize,
}

impl QuizStats {
    pub fn of(tree: &QuizTree) -> QuizStats {
        let mut stats = QuizStats {
            masters: tree.masters.len(),
            bosses: tree.bosses.len(),
            ..QuizStats::default()
        };
        for master in &tree.masters {
            for question in &master.questions {
                *stats.questions.entry(question.kind.name()).or_insert(0) += 1;
            }
            stats.traps += master.traps.len();
            stats.incidents += master.incidents.len();
        }
        for boss in &tree.bosses {
            stats.attacks += boss.attacks.len();
            stats.phase2 += boss.phase2.len();
        }
        stats
    }

    /// The counts as `(name, value)` pairs, in a fixed order.
    pub fn rows(&self) -> Vec<(String, usize)> {
        let mut rows = vec![("quiz_masters".to_string(), self.masters)];
        for kind in ["choice", "bug", "complete"] {
            let count = self.questions.get(kind).copied().unwrap_or(0);
            rows.push((format!("questions_{kind}"), count));
        }
        rows.extend([
            ("traps".to_string(), self.traps),
            ("incidents".to_string(), self.incidents),
            ("bosses".to_string(), self.bosses),
            ("boss_attacks".to_string(), self.attacks),
            ("boss_phase2".to_string(), self.phase2),
        ]);
        rows
    }
}
