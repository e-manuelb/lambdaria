//! Counts of a content tree and of an assessment tree, for
//! `lambdaria-content stats`.

use std::collections::BTreeMap;

use lambdaria_shared::content::Lang;

use crate::bundle;
use crate::duel;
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

/// How many questions of each master fit a duel (M6 Task 5), as
/// `duel_ready_<master id>` rows in the content tree's order, so Content
/// sees which masters are thin. A master without any counts 0. Track
/// variants share their question's id and are not counted apart; which
/// tags two players may get depends on the players.
pub fn duel_ready_rows(content: &ContentTree, quiz: &QuizTree) -> Vec<(String, usize)> {
    content
        .tracks
        .iter()
        .flat_map(|track| &track.islands)
        .flat_map(|island| &island.masters)
        .map(|master| {
            let chapters = &master.meta.chapters;
            let required = chapters.iter().filter(|chapter| !chapter.extra).count();
            let required = u8::try_from(required).unwrap_or(u8::MAX);
            let id = &master.meta.id;
            // Book ch. 13 (closures): `map_or` gives 0 for a master the
            // quiz does not have.
            let ready = quiz
                .masters
                .iter()
                .find(|quiz| quiz.master == *id)
                .map_or(0, |quiz| {
                    bundle::master_assessment(quiz)
                        .questions
                        .iter()
                        .filter(|item| duel::required_chapter(item.chapter, required))
                        .filter(|item| duel::fits(item))
                        .count()
                });
            (format!("duel_ready_{id}"), ready)
        })
        .collect()
}

/// Chapter questions counted by duel tag (spec 7.1), for
/// `lambdaria-content stats --by-tag`: per track folder and tag, and per
/// chapter. Ids and counts only, so CI may print it (ADR 015).
#[derive(Debug, Default, PartialEq, Eq)]
pub struct TagStats {
    /// `(track folder, tag)` → questions, such as `("core", "java")`.
    pub by_tag: BTreeMap<(String, String), usize>,
    /// `(master path, chapter)` → tag → questions.
    pub by_chapter: BTreeMap<(String, u8), BTreeMap<String, usize>>,
    pub total: usize,
}

impl TagStats {
    pub fn of(tree: &QuizTree) -> TagStats {
        let mut stats = TagStats::default();
        for master in &tree.masters {
            // The track folder is the first part of the master's path.
            let track = master.key.split('/').next().unwrap_or_default();
            // A question's track variants (ADR 035) count by their own tag,
            // as the players of that track get them.
            let tagged = master.questions.iter().flat_map(|question| {
                std::iter::once(question.tag)
                    .chain(question.variants.iter().map(|variant| variant.tag))
                    .map(|tag| (tag, question.chapter))
            });
            for (tag, chapter) in tagged {
                let tag = tag.to_string();
                // Book ch. 8 (collections): `entry` finds the key's slot or
                // makes one, so counting needs no "is it there yet?" check.
                // A `BTreeMap` keeps its keys sorted, which makes the output
                // the same on every run.
                *stats
                    .by_tag
                    .entry((track.to_string(), tag.clone()))
                    .or_insert(0) += 1;
                let chapter = chapter.unwrap_or(0);
                *stats
                    .by_chapter
                    .entry((master.key.clone(), chapter))
                    .or_default()
                    .entry(tag)
                    .or_insert(0) += 1;
                stats.total += 1;
            }
        }
        stats
    }

    /// The totals as `(name, value)` pairs: `questions_<track>_<tag>`, in
    /// sorted order, then `questions_total`.
    pub fn rows(&self) -> Vec<(String, usize)> {
        let mut rows: Vec<(String, usize)> = self
            .by_tag
            .iter()
            .map(|((track, tag), count)| (format!("questions_{track}_{tag}"), *count))
            .collect();
        rows.push(("questions_total".to_string(), self.total));
        rows
    }

    /// One line per chapter, such as
    /// `core/networking/01-round-trip-time#1: java=2 neutral=1`: the
    /// candidate list for reviewing tags and language-bound chapters.
    pub fn chapter_lines(&self) -> Vec<String> {
        self.by_chapter
            .iter()
            .map(|((key, chapter), tags)| {
                let counts: Vec<String> = tags
                    .iter()
                    .map(|(tag, count)| format!("{tag}={count}"))
                    .collect();
                format!("{key}#{chapter}: {}", counts.join(" "))
            })
            .collect()
    }
}
