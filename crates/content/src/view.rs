//! Builds the public lesson views (`lambdaria_shared::lesson`) from a
//! loaded content tree: plain conversions, one language at a time.
//!
//! Only the lesson half goes in. From the quiz tree, the outline takes each
//! boss's id, requirements and name, nothing else (ADR 004).

use std::collections::BTreeMap;

use lambdaria_shared::content::{BossId, IslandRef, Lang, SlotId, TechniqueId};
use lambdaria_shared::lesson::{
    BarView, BossOutline, ChapterView, CodeVariant, FileRoleView, FileView, FlowStepView,
    FurtherReadingView, IslandOutline, LessonView, MasterOutline, NpcLookView, Outline,
    PanelKindView, PanelView, TechniqueView, TrackOutline,
};

use crate::lesson::{
    Bar, Chapter, ChapterMeta, CodeBlock, ContentTree, FileMeta, FlowStep, IdeFile, Island, Lesson,
    Master, MetaRole, NameText, NpcLook, Panel, PanelContent, TrackContent,
};
use crate::quiz::Boss;

/// The version of what this module builds: the shape of the views
/// (`lambdaria_shared::lesson`) and the way they are made from the trees.
///
/// **Bump rule: any change to the view shape or to the view builder bumps
/// it.** The importer skips trees whose digests equal the active version's
/// (ADR 029); this number is folded into the content digest
/// (`bundle::content_digest`), so a release that only changes code still
/// writes fresh views instead of keeping JSONB built by the old code.
///
/// 5 (M4.5 Task 4): the bundle carries each track's project part, stored
/// next to the outline (`bundle::StoredOutline`).
///
/// 6 (M4.5 Task 18): the on-call incidents are stored there too.
///
/// 7 (M4.5 Task 15): so are the workshop exercises, without solutions.
///
/// 8: each on-call incident carries its one-line summary.
///
/// 9 (M4.6 Task 18): so does each project stage, with its title.
///
/// 10: a lesson panel may belong to one track.
///
/// 11 (M4.6 Task 11): the outline and the lessons carry each master's title
/// per track.
pub const BUNDLE_FORMAT_VERSION: u32 = 11;

/// One master's lesson in `lang`. `atlas_url` is `atlas_base` joined with
/// the master's `atlas_page`, only when both exist (spec 6.5).
///
/// If the master has no lesson in `lang`, the Portuguese one is used, which
/// `lesson::load_tree` guarantees.
pub fn lesson(master: &Master, lang: Lang, atlas_base: Option<&str>) -> LessonView {
    let text = lesson_in(master, lang);
    let meta = &master.meta;

    // Book ch. 13 (iterators): `zip` walks the neutral chapter data of
    // `meta.toml` and the chapters of the language file side by side; the
    // checks make sure both have the same chapters in the same order.
    let chapters = meta
        .chapters
        .iter()
        .zip(&text.chapters)
        .map(|(chapter_meta, chapter)| ChapterView {
            index: chapter_meta.index,
            title: chapter.title.clone(),
            summary: chapter.summary.clone(),
            extra: chapter_meta.extra,
            files: file_views(&chapter_meta.files, chapter),
            track: None,
            variants: chapter_variants(chapter_meta, chapter),
        })
        .collect();

    let techniques = techniques(master)
        .map(|id| {
            let text = text.front.techniques.get(id.as_str());
            TechniqueView {
                name: text.map(|t| t.name.clone()).unwrap_or_default(),
                desc: text.map(|t| t.desc.clone()).unwrap_or_default(),
                id,
            }
        })
        .collect();

    // Book ch. 6 (`Option`): `match` on the pair gives a URL only when the
    // base and the page are both `Some`.
    let atlas_url = match (atlas_base, &meta.atlas_page) {
        (Some(base), Some(page)) => Some(format!(
            "{}/{}",
            base.trim_end_matches('/'),
            page.trim_start_matches('/')
        )),
        _ => None,
    };

    LessonView {
        master: meta.id.clone(),
        title: text.front.title.clone(),
        track_titles: text.front.track_titles.clone(),
        npc: text.front.npc.clone(),
        npc_look: meta.npc_look.as_ref().map(npc_look),
        hello: text.front.hello.clone(),
        after: text.front.after.clone(),
        atlas_url,
        techniques,
        chapters,
        further_reading: text
            .front
            .further_reading
            .iter()
            .map(|reading| FurtherReadingView {
                title: reading.title.clone(),
                author: reading.author.clone(),
                chapter: reading.chapter.clone(),
                publisher_url: reading.publisher_url.clone(),
            })
            .collect(),
    }
}

/// The outline of the whole tree in `lang`. Islands are sorted by their
/// `order`, masters keep the tree's order. `bosses` comes from the quiz
/// tree; an island's boss that is not in it (an import without the quiz) is
/// left out.
pub fn outline(tree: &ContentTree, bosses: &[Boss], lang: Lang) -> Outline {
    Outline {
        // The importer knows the version; the builder does not.
        version: 0,
        tracks: tree
            .tracks
            .iter()
            .map(|track| track_outline(track, bosses, lang))
            .collect(),
    }
}

fn track_outline(track: &TrackContent, bosses: &[Boss], lang: Lang) -> TrackOutline {
    let mut islands: Vec<&Island> = track.islands.iter().collect();
    // `sort_by_key` is stable: islands with the same order keep the tree's.
    islands.sort_by_key(|island| island.meta.order);
    TrackOutline {
        track: track.track,
        name: text_in(&track.texts, lang).name.clone(),
        islands: islands
            .into_iter()
            .filter_map(|island| island_outline(island, bosses, lang))
            .collect(),
    }
}

fn island_outline(island: &Island, bosses: &[Boss], lang: Lang) -> Option<IslandOutline> {
    // The loader checked that the island id is kebab-case, so this only
    // fails on a tree that did not come from `lesson::load_tree`.
    let island_ref = IslandRef::new(island.track, island.meta.id.clone()).ok()?;
    let key = island_ref.to_string();
    let text = text_in(&island.texts, lang);
    Some(IslandOutline {
        order: island.meta.order,
        name: text.name.clone(),
        intro: text.intro.clone(),
        masters: island
            .masters
            .iter()
            .map(|m| master_outline(m, lang))
            .collect(),
        // Book ch. 13 (iterators): for each boss id the island lists, find
        // that boss in the quiz tree; `filter_map` drops the ones not found.
        bosses: island
            .meta
            .bosses
            .iter()
            .filter_map(|id| {
                bosses
                    .iter()
                    .find(|boss| &boss.id == id && boss.island == key)
            })
            .filter_map(|boss| boss_outline(boss, lang))
            .collect(),
        island: island_ref,
    })
}

fn master_outline(master: &Master, lang: Lang) -> MasterOutline {
    let text = lesson_in(master, lang);
    let chapters = &master.meta.chapters;
    MasterOutline {
        id: master.meta.id.clone(),
        title: text.front.title.clone(),
        track_titles: text.front.track_titles.clone(),
        npc: text.front.npc.clone(),
        npc_look: master.meta.npc_look.as_ref().map(npc_look),
        required_chapters: chapters.iter().filter(|chapter| !chapter.extra).count() as u8,
        has_extra: chapters.iter().any(|chapter| chapter.extra),
        techniques: techniques(master).collect(),
    }
}

fn boss_outline(boss: &Boss, lang: Lang) -> Option<BossOutline> {
    let text = boss
        .texts
        .get(&lang)
        .or_else(|| boss.texts.get(&Lang::Pt))?;
    Some(BossOutline {
        id: BossId::new(boss.id.clone()).ok()?,
        // The name is the only boss text in the outline: it is not an
        // answer. The lines, attacks and questions stay on the server.
        name: text.data.name.clone(),
        requires: boss.requires.clone(),
        requires_bosses: boss
            .requires_bosses
            .iter()
            .filter_map(|id| BossId::new(id.clone()).ok())
            .collect(),
    })
}

/// The views of a chapter's files: the neutral data of `meta.toml` and the
/// language file, side by side.
fn file_views(metas: &[FileMeta], chapter: &Chapter) -> Vec<FileView> {
    metas
        .iter()
        .zip(&chapter.files)
        .map(|(file_meta, file)| file_view(file_meta, file))
        .collect()
}

/// The other tracks' versions of a language-bound chapter, each with the
/// chapter's own index and `extra` (ADR 035). Each one is paired with its
/// `[[chapters.variants]]` entry by track; the checks make sure both list
/// the same tracks.
fn chapter_variants(meta: &ChapterMeta, chapter: &Chapter) -> Vec<ChapterView> {
    chapter
        .variants
        .iter()
        // Book ch. 13 (iterators): `filter_map` pairs each variant with its
        // `meta.toml` entry and drops one that has none.
        .filter_map(|variant| {
            let variant_meta = meta.variants.iter().find(|v| v.track == variant.track)?;
            Some(ChapterView {
                index: meta.index,
                title: variant.chapter.title.clone(),
                summary: variant.chapter.summary.clone(),
                extra: meta.extra,
                files: file_views(&variant_meta.files, &variant.chapter),
                track: Some(variant.track),
                variants: Vec::new(),
            })
        })
        .collect()
}

fn file_view(meta: &FileMeta, file: &IdeFile) -> FileView {
    let role = match meta.role {
        MetaRole::Idea => FileRoleView::Idea,
        MetaRole::Example => FileRoleView::Example,
        MetaRole::Trap => FileRoleView::Trap,
        MetaRole::Incident => FileRoleView::Incident,
    };
    // A trap or incident shows only its slot id: its code or log lives in
    // lambdaria-quiz and is sent when the player reaches it.
    let (variants, slot) = match role {
        FileRoleView::Idea | FileRoleView::Example => {
            let variants = file
                .body
                .iter()
                .map(|block| code_variant(meta, block))
                .collect();
            (variants, None)
        }
        FileRoleView::Trap | FileRoleView::Incident => (
            Vec::new(),
            meta.slot.clone().and_then(|slot| SlotId::new(slot).ok()),
        ),
    };
    FileView {
        name: file.name.clone(),
        role,
        lang: meta.lang.clone(),
        command: meta
            .command
            .as_deref()
            .map(|command| shown_command(command, &meta.name, &file.name)),
        variants,
        panels: file.panels.iter().map(panel_view).collect(),
        slot,
    }
}

/// The run command as the terminal shows it in one language: `files.command`
/// with `files.name` replaced by this language's file name (the `##`
/// heading), so an EN lesson runs `java FirstByte.java`, not the PT file.
/// For Rust files the stem is replaced too, as a whole word, because Cargo
/// names a binary by its stem: `cargo run --bin regras` in PT,
/// `cargo run --bin borrow_rules` in EN (ADR 034). For Kotlin files the
/// whole words that come from the stem are replaced too: the jar
/// (`preco.jar` → `price.jar`), the file's class (`PrecoKt` → `PriceKt`)
/// and a class named like the file (`CalculadoraTest` → `CalculatorTest`).
pub fn shown_command(command: &str, meta_name: &str, file_name: &str) -> String {
    let command = command.replace(meta_name, file_name);
    // Book ch. 8 (strings): each pair is (word in `files.command`, word in
    // this language), built as owned `String`s and compared word by word.
    let pairs: Vec<(String, String)> =
        match (meta_name.strip_suffix(".rs"), file_name.strip_suffix(".rs")) {
            (Some(from), Some(to)) => vec![(from.to_string(), to.to_string())],
            _ => match (meta_name.strip_suffix(".kt"), file_name.strip_suffix(".kt")) {
                (Some(from), Some(to)) => vec![
                    (from.to_string(), to.to_string()),
                    (format!("{from}.jar"), format!("{to}.jar")),
                    (facade_class(from), facade_class(to)),
                ],
                _ => return command,
            },
        };
    command
        .split(' ')
        .map(|word| {
            pairs
                .iter()
                .find(|(from, _)| from == word)
                .map_or(word, |(_, to)| to.as_str())
        })
        .collect::<Vec<&str>>()
        .join(" ")
}

/// The class Kotlin generates for a file's top-level functions:
/// `preco` → `PrecoKt` (the same rule as the Kotlin runner's).
fn facade_class(stem: &str) -> String {
    crate::run::kotlin::facade_class(stem)
}

/// One block of a file as a code variant. A track variant's block carries
/// its own file name in this language and its own command; the file's own
/// block carries neither, since the `FileView` has them.
fn code_variant(meta: &FileMeta, block: &CodeBlock) -> CodeVariant {
    CodeVariant {
        track: block.track,
        lang: block.lang.clone(),
        code: block.code.clone(),
        output: block.output.clone(),
        notes: block.notes.clone(),
        name: block.name.clone(),
        command: variant_command(meta, block),
    }
}

/// A track variant's run command as this language shows it, made the same
/// way as the file's (`shown_command`) from its `[[chapters.files.variants]]`
/// entry.
// Book ch. 6 (`Option`): each `?` returns `None` as soon as the block has
// no name (the file's own code), no track or no `meta.toml` entry, or the
// entry has no command.
fn variant_command(meta: &FileMeta, block: &CodeBlock) -> Option<String> {
    let name = block.name.as_deref()?;
    let variant = meta.variant(block.track?)?;
    let command = variant.command.as_deref()?;
    Some(shown_command(command, &variant.name, name))
}

fn panel_view(panel: &Panel) -> PanelView {
    PanelView {
        title: panel.title.clone(),
        caption: panel.caption.clone(),
        track: panel.track,
        content: panel_content(&panel.content),
    }
}

/// A panel's kind and fields. The bundle uses it for the panels next to a
/// trap or incident too, which have the same kinds.
pub(crate) fn panel_content(content: &PanelContent) -> PanelKindView {
    match content {
        PanelContent::Text { lines } => PanelKindView::Text {
            lines: lines.clone(),
        },
        PanelContent::List { items } => PanelKindView::List {
            items: items.clone(),
        },
        PanelContent::Flow { steps } => PanelKindView::Flow {
            steps: steps.iter().map(flow_step).collect(),
        },
        PanelContent::Table { header, rows } => PanelKindView::Table {
            header: header.clone(),
            rows: rows.clone(),
        },
        PanelContent::Bars {
            unit,
            stacked,
            items,
        } => PanelKindView::Bars {
            unit: unit.clone(),
            stacked: *stacked,
            items: items.iter().map(bar_view).collect(),
        },
    }
}

fn flow_step(step: &FlowStep) -> FlowStepView {
    match step {
        FlowStep::One(step) => FlowStepView::One(step.clone()),
        FlowStep::Parallel(steps) => FlowStepView::Parallel(steps.clone()),
    }
}

fn bar_view(bar: &Bar) -> BarView {
    BarView {
        label: bar.label.clone(),
        value: bar.value,
        color: bar.color.clone(),
        text: bar.text.clone(),
    }
}

fn npc_look(look: &NpcLook) -> NpcLookView {
    NpcLookView {
        skin: look.skin.clone(),
        hair: look.hair.clone(),
        shirt: look.shirt.clone(),
        pants: look.pants.clone(),
        hat: look.hat.clone(),
        beard: look.beard,
        beard_color: look.beard_color.clone(),
        glasses: look.glasses,
        glasses_color: look.glasses_color.clone(),
        hair_style: look.hair_style.clone(),
        bun: look.bun,
        dress: look.dress,
    }
}

/// The master's technique ids. The loader checked that they are kebab-case,
/// so none is dropped for a tree from `lesson::load_tree`.
fn techniques(master: &Master) -> impl Iterator<Item = TechniqueId> + '_ {
    master
        .meta
        .techniques
        .iter()
        .filter_map(|id| TechniqueId::new(id.clone()).ok())
}

/// The master's lesson in `lang`, or in Portuguese if `lang` is missing.
fn lesson_in(master: &Master, lang: Lang) -> &Lesson {
    master
        .lessons
        .get(&lang)
        .or_else(|| master.lessons.get(&Lang::Pt))
        .expect("lesson::load_tree fails without pt.md, so every loaded master has it")
}

/// A track's or island's name and intro in `lang`, or in Portuguese.
fn text_in(texts: &BTreeMap<Lang, NameText>, lang: Lang) -> &NameText {
    texts
        .get(&lang)
        .or_else(|| texts.get(&Lang::Pt))
        .expect("lesson::load_tree fails without pt.toml, so every loaded tree has it")
}

#[cfg(test)]
mod tests {
    use super::{BUNDLE_FORMAT_VERSION, shown_command};

    /// A new number makes every server import its content again, so it
    /// changes on purpose: with a line in the constant's doc, and here.
    #[test]
    fn the_bundle_format_version_is_pinned() {
        assert_eq!(BUNDLE_FORMAT_VERSION, 11);
    }

    #[test]
    fn shown_command_uses_the_language_file_name() {
        assert_eq!(
            shown_command(
                "java PrimeiroByte.java",
                "PrimeiroByte.java",
                "FirstByte.java"
            ),
            "java FirstByte.java"
        );
        assert_eq!(
            shown_command("java -cp \"libs/*\" Rtt.java", "Rtt.java", "Rtt.java"),
            "java -cp \"libs/*\" Rtt.java"
        );
        assert_eq!(
            shown_command(
                "cargo run --bin borrow_rules",
                "borrow_rules.rs",
                "regras.rs"
            ),
            "cargo run --bin regras"
        );
        // Only the whole word: `borrow` is not touched inside another one.
        assert_eq!(
            shown_command("cargo test --bin borrow_x", "borrow.rs", "emprestar.rs"),
            "cargo test --bin borrow_x"
        );
    }

    #[test]
    fn shown_command_renames_kotlin_jar_and_classes() {
        assert_eq!(
            shown_command(
                "kotlinc preco.kt -include-runtime -d preco.jar && java -jar preco.jar",
                "preco.kt",
                "price.kt"
            ),
            "kotlinc price.kt -include-runtime -d price.jar && java -jar price.jar"
        );
        assert_eq!(
            shown_command(
                "kotlinc -cp \"libs/*\" tarefas.kt -d out && java -cp \"out:libs/*\" TarefasKt",
                "tarefas.kt",
                "tasks.kt"
            ),
            "kotlinc -cp \"libs/*\" tasks.kt -d out && java -cp \"out:libs/*\" TasksKt"
        );
        assert_eq!(
            shown_command(
                "kotlinc -cp \"libs/*\" CalculadoraTest.kt -d out && java -jar libs/junit-platform-console-standalone.jar execute -cp \"out:libs/*\" --select-class CalculadoraTest",
                "CalculadoraTest.kt",
                "CalculatorTest.kt"
            ),
            "kotlinc -cp \"libs/*\" CalculatorTest.kt -d out && java -jar libs/junit-platform-console-standalone.jar execute -cp \"out:libs/*\" --select-class CalculatorTest"
        );
    }
}
