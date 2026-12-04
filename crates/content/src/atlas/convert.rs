//! Snapshot → files, in memory. Every Atlas field goes where
//! `docs/content-format.md` ("Atlas field mapping") says: lesson text to
//! `content/`, everything that assesses to `lambdaria-quiz`.
//!
//! The output is two sorted maps (relative path → file text), so writing
//! them, comparing two runs or testing needs no disk.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use lambdaria_shared::content::{Lang, Track};

use super::ids::IdMap;
use super::layout::{IslandLayout, Layout, Names};
use super::snapshot::{
    Arquivo, Capitulo, Chefe, Fase2, Feature, Formato, Lado, Look, Mestre, Natureza, Notas, Passo,
    Pergunta, Region, Snapshot, Text,
};
use super::write::{fenced, kv, toml_block, toml_lines, toml_list, toml_str};
use crate::error::AtlasError;
use crate::lesson::track_for_lang;

/// The converted trees.
#[derive(Debug, Default, PartialEq)]
pub struct Output {
    /// `content/` files, by path relative to the content folder.
    pub content: BTreeMap<PathBuf, String>,
    /// `lambdaria-quiz` files, by path relative to the quiz folder.
    pub quiz: BTreeMap<PathBuf, String>,
    /// How many masters and bosses were converted.
    pub masters: usize,
    pub bosses: usize,
}

/// Converts the snapshot. `only` (`<track>/<island>`) limits the output to
/// one island and its track's files.
pub fn convert(
    snapshot: &Snapshot,
    ids: &IdMap,
    layout: &Layout,
    only: Option<&str>,
) -> Result<Output, AtlasError> {
    if let Some(key) = only
        && !layout.islands.iter().any(|island| island.key() == key)
    {
        return Err(AtlasError::Convert(format!(
            "`--only {key}`: no such island (expected `<track>/<island>`, such as `java/jvm`)"
        )));
    }
    if let Some(region) = snapshot
        .regions
        .iter()
        .find(|region| layout.island_of(&region.id).is_none())
    {
        return Err(AtlasError::Convert(format!(
            "Atlas region `{}` has no island in crates/content/data/atlas-islands.toml",
            region.id
        )));
    }

    let mut output = Output::default();
    let mut tracks_done = BTreeSet::new();
    for island in &layout.islands {
        if only.is_some_and(|key| key != island.key()) {
            continue;
        }
        // Book ch. 13 (iterators): `filter_map` walks the island's regions
        // in their layout order and keeps those the snapshot has.
        let regions: Vec<&Region> = island
            .atlas_regions
            .iter()
            .filter_map(|id| snapshot.regions.iter().find(|region| &region.id == id))
            .collect();
        if regions.is_empty() {
            continue;
        }
        if tracks_done.insert(island.track) {
            track_files(island.track, layout, &mut output)?;
        }
        island_files(island, &regions, ids, &mut output)?;
    }
    Ok(output)
}

fn track_files(track: Track, layout: &Layout, output: &mut Output) -> Result<(), AtlasError> {
    let names = layout
        .track(track)
        .ok_or_else(|| AtlasError::Data(format!("track `{track}` has no [[tracks]] entry")))?;
    let dir = PathBuf::from(track.id());
    let mut meta = String::new();
    kv(&mut meta, "id", &toml_str(track.id()));
    output.content.insert(dir.join("track.toml"), meta);
    names_files(&dir, &names.pt, names.en.as_ref(), output);
    Ok(())
}

/// `pt.toml` and, when there is English, `en.toml` of a track or island.
fn names_files(dir: &Path, pt: &Names, en: Option<&Names>, output: &mut Output) {
    for (lang, names) in [(Lang::Pt, Some(pt)), (Lang::En, en)] {
        if let Some(names) = names {
            let mut text = String::new();
            kv(&mut text, "name", &toml_str(&names.name));
            kv(&mut text, "intro", &toml_str(&names.intro));
            output
                .content
                .insert(dir.join(format!("{lang}.toml")), text);
        }
    }
}

fn island_files(
    island: &IslandLayout,
    regions: &[&Region],
    ids: &IdMap,
    output: &mut Output,
) -> Result<(), AtlasError> {
    let dir = PathBuf::from(island.track.id()).join(&island.id);

    let mut bosses = Vec::new();
    for boss in regions.iter().flat_map(|region| &region.bosses) {
        bosses.push(ids.boss(&boss.id)?.to_string());
    }
    let mut meta = String::new();
    kv(&mut meta, "id", &toml_str(&island.id));
    kv(&mut meta, "order", &island.order.to_string());
    kv(
        &mut meta,
        "atlas_regions",
        &toml_list(&island.atlas_regions),
    );
    kv(&mut meta, "bosses", &toml_list(&bosses));
    output.content.insert(dir.join("island.toml"), meta);
    names_files(&dir, &island.pt, island.en.as_ref(), output);

    // Masters are numbered across the island's regions, in region order.
    let masters = regions
        .iter()
        .flat_map(|region| region.masters.iter().map(move |master| (*region, master)));
    for (order, (region, master)) in (1..).zip(masters) {
        convert_master(&dir, order, region, master, ids, output)?;
        output.masters += 1;
    }
    for boss in regions.iter().flat_map(|region| &region.bosses) {
        convert_boss(island, boss, ids, output)?;
        output.bosses += 1;
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// Masters
// ---------------------------------------------------------------------------

/// The languages a source is written in: PT always, EN too when the Atlas
/// text is bilingual (Career).
fn langs(bilingual: bool) -> &'static [Lang] {
    if bilingual { &Lang::ALL } else { &[Lang::Pt] }
}

/// The three parts of an assessment file, kept apart while the chapters
/// are walked so that each file lists all questions, then all traps, then
/// all incidents.
#[derive(Default)]
struct QuizParts {
    questions: String,
    traps: String,
    incidents: String,
}

#[derive(Clone, Copy)]
enum Part {
    Questions,
    Traps,
    Incidents,
}

impl QuizParts {
    fn part(&mut self, part: Part) -> &mut String {
        match part {
            Part::Questions => &mut self.questions,
            Part::Traps => &mut self.traps,
            Part::Incidents => &mut self.incidents,
        }
    }

    fn joined(self) -> String {
        [self.questions, self.traps, self.incidents].concat()
    }
}

/// The text files of one master, built language by language next to its
/// neutral files.
struct MasterFiles {
    /// `content/.../meta.toml`.
    meta: String,
    /// `content/.../<lang>.md`.
    lessons: BTreeMap<Lang, String>,
    /// `lambdaria-quiz/.../meta.toml`, after its `master = ...` line.
    quiz_meta: QuizParts,
    /// `lambdaria-quiz/.../<lang>.toml`.
    quiz_texts: BTreeMap<Lang, QuizParts>,
}

impl MasterFiles {
    /// Appends `text` to every lesson file.
    fn lessons_push(&mut self, text: impl Fn(Lang) -> String) {
        for (lang, lesson) in &mut self.lessons {
            lesson.push_str(&text(*lang));
        }
    }

    /// Appends `text` to one part of every assessment language file.
    fn quiz_push(&mut self, part: Part, text: impl Fn(Lang) -> String) {
        for (lang, quiz) in &mut self.quiz_texts {
            quiz.part(part).push_str(&text(*lang));
        }
    }
}

fn convert_master(
    island_dir: &Path,
    order: u16,
    region: &Region,
    master: &Mestre,
    ids: &IdMap,
    output: &mut Output,
) -> Result<(), AtlasError> {
    let id = ids.master(&master.id)?;
    let folder = island_dir.join(format!("{order:02}-{id}"));
    let langs = langs(master.titulo.is_bilingual());

    // Book ch. 9 (error handling): `?` inside the closure passed to `map`
    // is not possible, so `collect` gathers a `Result<Vec<_>, _>`: the first
    // `Err` stops the collection and becomes the result.
    let techniques = master
        .tecnicas
        .iter()
        .map(|atlas_id| {
            let text = region.techniques.get(atlas_id).ok_or_else(|| {
                AtlasError::Convert(format!(
                    "master `{}` lists technique `{atlas_id}`, which region `{}` does not define",
                    master.id, region.id
                ))
            })?;
            Ok((ids.technique(atlas_id)?, text))
        })
        .collect::<Result<Vec<_>, AtlasError>>()?;

    let mut files = MasterFiles {
        meta: String::new(),
        lessons: langs.iter().map(|lang| (*lang, String::new())).collect(),
        quiz_meta: QuizParts::default(),
        quiz_texts: langs
            .iter()
            .map(|lang| (*lang, QuizParts::default()))
            .collect(),
    };

    // Neutral master data.
    kv(&mut files.meta, "id", &toml_str(id));
    kv(&mut files.meta, "atlas_id", &toml_str(&master.id));
    kv(&mut files.meta, "order", &order.to_string());
    kv(&mut files.meta, "atlas_page", &toml_str(&master.pagina));
    let technique_ids: Vec<&str> = techniques.iter().map(|(id, _)| *id).collect();
    kv(&mut files.meta, "techniques", &toml_list(&technique_ids));
    if let Some(topic) = ids.topic(&master.id) {
        kv(&mut files.meta, "topic", &toml_str(topic));
    }
    let look = region
        .npcs
        .iter()
        .find(|npc| npc.id == master.id)
        .and_then(|npc| npc.look.as_ref());
    if let Some(look) = look {
        files.meta.push_str(&npc_look(&master.id, look)?);
    }
    // Front matter.
    files.lessons_push(|lang| {
        let mut front = String::from("+++\n");
        kv(&mut front, "title", &toml_str(master.titulo.get(lang)));
        kv(&mut front, "npc", &toml_str(master.nome.get(lang)));
        let hello: Vec<String> = master
            .npc
            .ola
            .iter()
            .map(|line| toml_str(line.get(lang)))
            .collect();
        kv(&mut front, "hello", &toml_lines(&hello));
        kv(&mut front, "after", &toml_str(master.npc.depois.get(lang)));
        for (id, text) in &techniques {
            front.push_str(&format!("\n[techniques.{id}]\n"));
            kv(&mut front, "name", &toml_str(text.nome.get(lang)));
            kv(&mut front, "desc", &toml_str(text.desc.get(lang)));
        }
        front.push_str("+++\n");
        front
    });

    for (index, chapter) in (1..).zip(&master.capitulos) {
        convert_chapter(&master.id, index, chapter, &mut files)?;
    }

    for (lang, text) in files.lessons {
        output
            .content
            .insert(folder.join(format!("{lang}.md")), text);
    }
    output.content.insert(folder.join("meta.toml"), files.meta);
    let mut quiz_meta = String::new();
    kv(&mut quiz_meta, "master", &toml_str(id));
    quiz_meta.push_str(&files.quiz_meta.joined());
    output.quiz.insert(folder.join("meta.toml"), quiz_meta);
    for (lang, parts) in files.quiz_texts {
        let mut text = parts.joined();
        if text.is_empty() {
            text.push_str("# No questions, traps or incidents.\n");
        }
        // Each table starts with a blank line; the file does not.
        output.quiz.insert(
            folder.join(format!("{lang}.toml")),
            text.trim_start_matches('\n').to_string(),
        );
    }
    Ok(())
}

/// The `[npc_look]` table of a master's `meta.toml`.
fn npc_look(master: &str, look: &Look) -> Result<String, AtlasError> {
    if look.cor.is_some() || look.gato.is_some() {
        return Err(AtlasError::Convert(format!(
            "master NPC `{master}`: `cor` and `gato` are side-character looks with no destination"
        )));
    }
    let hair_style = match look.cabelo.as_deref() {
        None => None,
        Some("careca") => Some("bald"),
        Some("longo") => Some("long"),
        Some(other) => {
            return Err(AtlasError::Convert(format!(
                "master NPC `{master}`: unknown hair style `{other}`"
            )));
        }
    };
    let mut out = String::from("\n[npc_look]\n");
    let colors = [
        ("skin", &look.skin),
        ("hair", &look.hair),
        ("shirt", &look.shirt),
        ("pants", &look.pants),
        ("hat", &look.hat),
    ];
    for (key, value) in colors {
        if let Some(value) = value {
            kv(&mut out, key, &toml_str(value));
        }
    }
    for (key, feature) in [("beard", &look.beard), ("glasses", &look.glasses)] {
        match feature {
            None | Some(Feature::On(false)) => {}
            Some(Feature::On(true)) => kv(&mut out, key, "true"),
            Some(Feature::Color(color)) => {
                kv(&mut out, key, "true");
                kv(&mut out, &format!("{key}_color"), &toml_str(color));
            }
        }
    }
    if let Some(style) = hair_style {
        kv(&mut out, "hair_style", &toml_str(style));
    }
    for (key, value) in [("bun", look.coque), ("dress", look.vestido)] {
        if let Some(value) = value {
            kv(&mut out, key, &value.to_string());
        }
    }
    Ok(out)
}

fn convert_chapter(
    master: &str,
    index: u8,
    chapter: &Capitulo,
    files: &mut MasterFiles,
) -> Result<(), AtlasError> {
    let one_line = |what: &str, text: &Text| -> Result<(), AtlasError> {
        if Lang::ALL.iter().any(|lang| text.get(*lang).contains('\n')) {
            return Err(AtlasError::Convert(format!(
                "master `{master}`, chapter {index}: the {what} has a line break"
            )));
        }
        Ok(())
    };
    one_line("title", &chapter.titulo)?;
    for item in &chapter.resumo {
        one_line("summary", item)?;
    }

    files
        .meta
        .push_str(&format!("\n[[chapters]]\nindex = {index}\n"));
    if chapter.extra {
        files.meta.push_str("extra = true\n");
    }
    files.lessons_push(|lang| {
        let mut text = format!("\n# {}\n", chapter.titulo.get(lang));
        if !chapter.resumo.is_empty() {
            text.push('\n');
            for item in &chapter.resumo {
                text.push_str(&format!("- {}\n", item.get(lang)));
            }
        }
        text
    });

    let mut traps = 0;
    let mut incidents = 0;
    for file in &chapter.arquivos {
        let (name, tipo, role) = match file {
            Arquivo::Ideia { nome, tipo, .. } => (nome, tipo, "idea"),
            Arquivo::Exemplo { nome, tipo, .. } => (nome, tipo, "example"),
            Arquivo::Armadilha { nome, tipo, .. } => (nome, tipo, "trap"),
            Arquivo::Incidente { nome, tipo, .. } => (nome, tipo, "incident"),
        };
        if name.contains('\n') || tipo.is_empty() {
            return Err(AtlasError::Convert(format!(
                "master `{master}`, chapter {index}: file `{name}` has a bad name or no `tipo`"
            )));
        }
        files.meta.push_str("\n[[chapters.files]]\n");
        kv(&mut files.meta, "name", &toml_str(name));
        kv(&mut files.meta, "role", &toml_str(role));
        kv(&mut files.meta, "lang", &toml_str(tipo));
        files.lessons_push(|_| format!("\n## {name}\n\n"));

        // Book ch. 6 (enums) and ch. 18 (patterns): one arm per role; each
        // arm binds only the fields its role has.
        match file {
            Arquivo::Ideia {
                tipo,
                linhas,
                notas,
                lado,
                ..
            } => {
                files.lessons_push(|lang| {
                    let lines: Vec<&str> = linhas.iter().map(|line| line.get(lang)).collect();
                    fenced(tipo, &lines)
                });
                lesson_notes_and_panels(master, notas.as_ref(), lado.as_deref(), files)?;
            }
            Arquivo::Exemplo {
                tipo,
                codigo,
                comando,
                saida,
                notas,
                deps,
                lado,
                ..
            } => {
                if let Some(command) = comando {
                    kv(&mut files.meta, "command", &toml_str(command));
                }
                if let Some(deps) = deps.as_ref().filter(|deps| !deps.is_empty()) {
                    kv(&mut files.meta, "deps", &toml_list(deps));
                }
                let code: Vec<&str> = codigo.split('\n').collect();
                let output: Option<Vec<&str>> = saida.as_ref().map(|out| out.split('\n').collect());
                files.lessons_push(|_| {
                    let mut text = fenced(tipo, &code);
                    if let Some(output) = &output {
                        text.push('\n');
                        text.push_str(&fenced("output", output));
                    }
                    text
                });
                lesson_notes_and_panels(master, notas.as_ref(), lado.as_deref(), files)?;
            }
            Arquivo::Armadilha {
                codigo,
                bug,
                dica,
                porque,
                natureza,
                lado,
                ..
            } => {
                traps += 1;
                let slot = format!("c{index}-trap-{traps}");
                kv(&mut files.meta, "slot", &toml_str(&slot));
                files.lessons_push(|_| format!("{{{{quiz:{slot}}}}}\n"));

                let meta = &mut files.quiz_meta.traps;
                meta.push_str("\n[[traps]]\n");
                kv(meta, "slot", &toml_str(&slot));
                kv(meta, "line", &bug.to_string());
                push_nature(meta, *natureza);

                let table = format!("traps.{slot}");
                files.quiz_push(Part::Traps, |lang| {
                    let mut text = format!("\n[{table}]\n");
                    kv(&mut text, "code", &toml_block(codigo));
                    kv(&mut text, "hint", &toml_str(dica.get(lang)));
                    kv(&mut text, "why", &toml_str(porque.get(lang)));
                    text
                });
                quiz_panels(Part::Traps, &table, lado.as_deref(), files);
            }
            Arquivo::Incidente {
                linhas,
                notas,
                pergunta,
                lado,
                ..
            } => {
                incidents += 1;
                let slot = format!("c{index}-incident-{incidents}");
                kv(&mut files.meta, "slot", &toml_str(&slot));
                files.lessons_push(|_| format!("{{{{quiz:{slot}}}}}\n"));

                let meta = &mut files.quiz_meta.incidents;
                meta.push_str("\n[[incidents]]\n");
                kv(meta, "slot", &toml_str(&slot));
                kv(meta, "answer", &pergunta.a.to_string());

                let notes = sorted_notes(master, notas.as_ref())?;
                let table = format!("incidents.{slot}");
                files.quiz_push(Part::Incidents, |lang| {
                    let log: Vec<&str> = linhas.iter().map(|line| line.get(lang)).collect();
                    let options: Vec<String> =
                        pergunta.o.iter().map(|o| toml_str(o.get(lang))).collect();
                    let mut text = format!("\n[{table}]\n");
                    kv(&mut text, "log", &toml_block(&log.join("\n")));
                    kv(&mut text, "q", &toml_str(pergunta.q.get(lang)));
                    kv(&mut text, "options", &toml_lines(&options));
                    if let Some(hint) = &pergunta.dica {
                        kv(&mut text, "hint", &toml_str(hint.get(lang)));
                    }
                    kv(&mut text, "why", &toml_str(pergunta.why.get(lang)));
                    if !notes.is_empty() {
                        text.push_str(&format!("\n[{table}.notes]\n"));
                        for (line, note) in &notes {
                            kv(&mut text, &line.to_string(), &toml_str(note.get(lang)));
                        }
                    }
                    text
                });
                quiz_panels(Part::Incidents, &table, lado.as_deref(), files);
            }
        }
    }

    for (n, question) in (1..).zip(&chapter.perguntas) {
        let id = format!("c{index}-q{n}");
        let item = QuizItem::from(question);
        item.push_meta(
            "questions",
            &id,
            Some(index),
            &mut files.quiz_meta.questions,
        );
        files.quiz_push(Part::Questions, |lang| item.text("questions", &id, lang));
    }
    Ok(())
}

/// The `notes` and `panel` blocks of an idea or example, in every language.
fn lesson_notes_and_panels(
    master: &str,
    notas: Option<&Notas>,
    lado: Option<&[Lado]>,
    files: &mut MasterFiles,
) -> Result<(), AtlasError> {
    let notes = sorted_notes(master, notas)?;
    files.lessons_push(|lang| {
        let mut text = String::new();
        if !notes.is_empty() {
            let lines: Vec<String> = notes
                .iter()
                .map(|(line, note)| format!("{line} = {}", toml_str(note.get(lang))))
                .collect();
            text.push('\n');
            text.push_str(&fenced("notes", &lines));
        }
        for panel in lado.unwrap_or_default() {
            text.push('\n');
            text.push_str(&fenced("panel", &panel_lines(panel, lang)));
        }
        text
    });
    Ok(())
}

/// The `[[<table>.panels]]` of a trap or incident, in every language.
fn quiz_panels(part: Part, table: &str, lado: Option<&[Lado]>, files: &mut MasterFiles) {
    files.quiz_push(part, |lang| {
        let mut text = String::new();
        for panel in lado.unwrap_or_default() {
            text.push_str(&format!("\n[[{table}.panels]]\n"));
            for line in panel_lines(panel, lang) {
                text.push_str(&line);
                text.push('\n');
            }
        }
        text
    });
}

/// Notes by line number, in line order. The JSON keys are strings, and
/// string order would put line 10 before line 2.
fn sorted_notes<'a>(
    master: &str,
    notas: Option<&'a Notas>,
) -> Result<BTreeMap<u16, &'a Text>, AtlasError> {
    let Some(notas) = notas else {
        return Ok(BTreeMap::new());
    };
    notas
        .iter()
        .map(|(key, note)| match key.parse::<u16>() {
            Ok(line) => Ok((line, note)),
            Err(_) => Err(AtlasError::Convert(format!(
                "master `{master}`: note key `{key}` is not a line number"
            ))),
        })
        .collect()
}

/// A panel as TOML lines: `kind`, `title`, `caption`, then its fields.
fn panel_lines(panel: &Lado, lang: Lang) -> Vec<String> {
    let line = |key: &str, value: String| format!("{key} = {value}");
    let texts = |items: &[Text]| -> Vec<String> {
        items.iter().map(|item| toml_str(item.get(lang))).collect()
    };
    let (kind, titulo, legenda) = match panel {
        Lado::Texto {
            titulo, legenda, ..
        } => ("text", titulo, legenda),
        Lado::Lista {
            titulo, legenda, ..
        } => ("list", titulo, legenda),
        Lado::Fluxo {
            titulo, legenda, ..
        } => ("flow", titulo, legenda),
        Lado::Tabela {
            titulo, legenda, ..
        } => ("table", titulo, legenda),
        Lado::Barras {
            titulo, legenda, ..
        } => ("bars", titulo, legenda),
    };
    let mut lines = vec![line("kind", toml_str(kind))];
    if let Some(title) = titulo {
        lines.push(line("title", toml_str(title.get(lang))));
    }
    if let Some(caption) = legenda {
        lines.push(line("caption", toml_str(caption.get(lang))));
    }
    match panel {
        Lado::Texto { linhas, .. } => lines.push(line("lines", toml_lines(&texts(linhas)))),
        Lado::Lista { itens, .. } => lines.push(line("items", toml_lines(&texts(itens)))),
        Lado::Fluxo { passos, .. } => {
            let steps: Vec<String> = passos
                .iter()
                .map(|step| match step {
                    Passo::Um(text) => toml_str(text.get(lang)),
                    Passo::Paralelo(texts) => {
                        let texts: Vec<&str> = texts.iter().map(|text| text.get(lang)).collect();
                        toml_list(&texts)
                    }
                })
                .collect();
            lines.push(line("steps", toml_lines(&steps)));
        }
        Lado::Tabela { cab, linhas, .. } => {
            let header: Vec<&str> = cab.iter().map(|cell| cell.get(lang)).collect();
            lines.push(line("header", toml_list(&header)));
            let rows: Vec<String> = linhas
                .iter()
                .map(|row| {
                    let cells: Vec<&str> = row.iter().map(|cell| cell.get(lang)).collect();
                    toml_list(&cells)
                })
                .collect();
            lines.push(line("rows", toml_lines(&rows)));
        }
        Lado::Barras {
            unidade,
            empilhar,
            itens,
            ..
        } => {
            if let Some(unit) = unidade {
                lines.push(line("unit", toml_str(unit.get(lang))));
            }
            if let Some(stacked) = empilhar {
                lines.push(line("stacked", stacked.to_string()));
            }
            let bars: Vec<String> = itens
                .iter()
                .map(|bar| {
                    let mut fields = vec![
                        format!("label = {}", toml_str(bar.rotulo.get(lang))),
                        // `{:?}` writes an `f64` as a TOML float: `30.0`.
                        format!("value = {:?}", bar.valor),
                    ];
                    if let Some(color) = &bar.cor {
                        fields.push(format!("color = {}", toml_str(color)));
                    }
                    if let Some(text) = &bar.texto {
                        fields.push(format!("text = {}", toml_str(text.get(lang))));
                    }
                    format!("{{ {} }}", fields.join(", "))
                })
                .collect();
            lines.push(line("items", toml_lines(&bars)));
        }
    }
    lines
}

fn push_nature(out: &mut String, nature: Option<Natureza>) {
    if let Some(nature) = nature {
        let name = match nature {
            Natureza::Pratica => "practice",
            Natureza::Seguranca => "security",
        };
        kv(out, "nature", &toml_str(name));
    }
}

// ---------------------------------------------------------------------------
// Questions (chapter questions and phase 2 items)
// ---------------------------------------------------------------------------

/// A chapter question or a boss's phase 2 item, in the assessment format.
struct QuizItem<'a> {
    kind: &'static str,
    answer: Option<u8>,
    line: Option<u16>,
    lang: Option<&'a str>,
    nature: Option<Natureza>,
    q: Option<&'a Text>,
    options: &'a [Text],
    code: Option<&'a str>,
    why: &'a Text,
}

// Book ch. 10 (traits): `From` converts each Atlas question type into the
// one `QuizItem` shape, so the rest of the converter handles chapter
// questions and phase 2 items alike: `QuizItem::from(question)`.
impl<'a> From<&'a Pergunta> for QuizItem<'a> {
    fn from(question: &'a Pergunta) -> QuizItem<'a> {
        match question {
            Pergunta::Escolha {
                q,
                o,
                a,
                why,
                natureza,
            } => QuizItem {
                kind: "choice",
                answer: Some(*a),
                line: None,
                lang: None,
                nature: *natureza,
                q: Some(q),
                options: o,
                code: None,
                why,
            },
            Pergunta::Bug {
                q,
                codigo,
                linha,
                lang,
                natureza,
                why,
            } => QuizItem {
                kind: "bug",
                answer: None,
                line: Some(*linha),
                lang: lang.as_deref(),
                nature: *natureza,
                q: q.as_ref(),
                options: &[],
                code: Some(codigo),
                why,
            },
            Pergunta::Completar {
                q,
                codigo,
                o,
                a,
                lang,
                natureza,
                why,
            } => QuizItem {
                kind: "complete",
                answer: Some(*a),
                line: None,
                lang: lang.as_deref(),
                nature: *natureza,
                q: q.as_ref(),
                options: o,
                code: Some(codigo),
                why,
            },
        }
    }
}

impl<'a> From<&'a Fase2> for QuizItem<'a> {
    fn from(item: &'a Fase2) -> QuizItem<'a> {
        match item {
            Fase2::Escolha {
                q,
                o,
                a,
                why,
                natureza,
            } => QuizItem {
                kind: "choice",
                answer: Some(*a),
                line: None,
                lang: None,
                nature: *natureza,
                q: Some(q),
                options: o,
                code: None,
                why,
            },
            // The Atlas `codigo` type is a choice question that shows code.
            Fase2::Codigo {
                q,
                codigo,
                lang,
                o,
                a,
                why,
                natureza,
            } => QuizItem {
                kind: "choice",
                answer: Some(*a),
                line: None,
                lang: lang.as_deref(),
                nature: *natureza,
                q: Some(q),
                options: o,
                code: Some(codigo),
                why,
            },
            Fase2::Bug {
                q,
                codigo,
                linha,
                lang,
                natureza,
                why,
            } => QuizItem {
                kind: "bug",
                answer: None,
                line: Some(*linha),
                lang: lang.as_deref(),
                nature: *natureza,
                q: q.as_ref(),
                options: &[],
                code: Some(codigo),
                why,
            },
        }
    }
}

impl QuizItem<'_> {
    /// The initial tag (C0 plan, Task 6; reviewed in Task 8): `neutral`
    /// without code; with code, the track of the code's language, or `java`
    /// when that language is not a track's (SQL, YAML, a log, ...).
    fn tag(&self) -> &'static str {
        match (self.code, self.lang.and_then(track_for_lang)) {
            (None, _) => "neutral",
            (Some(_), Some(track)) => track.id(),
            (Some(_), None) => Track::Java.id(),
        }
    }

    /// The `[[questions]]` or `[[phase2]]` entry of the quiz `meta.toml`.
    fn push_meta(&self, array: &str, id: &str, chapter: Option<u8>, out: &mut String) {
        out.push_str(&format!("\n[[{array}]]\n"));
        kv(out, "id", &toml_str(id));
        if let Some(chapter) = chapter {
            kv(out, "chapter", &chapter.to_string());
        }
        kv(out, "type", &toml_str(self.kind));
        if let Some(answer) = self.answer {
            kv(out, "answer", &answer.to_string());
        }
        if let Some(line) = self.line {
            kv(out, "line", &line.to_string());
        }
        if let Some(lang) = self.lang {
            kv(out, "lang", &toml_str(lang));
        }
        kv(out, "tag", &toml_str(self.tag()));
        push_nature(out, self.nature);
    }

    /// The `[<table>.<id>]` text table in one language.
    fn text(&self, table: &str, id: &str, lang: Lang) -> String {
        let mut text = format!("\n[{table}.{id}]\n");
        if let Some(q) = self.q {
            kv(&mut text, "q", &toml_str(q.get(lang)));
        }
        if !self.options.is_empty() {
            let options: Vec<String> = self.options.iter().map(|o| toml_str(o.get(lang))).collect();
            kv(&mut text, "options", &toml_lines(&options));
        }
        if let Some(code) = self.code {
            kv(&mut text, "code", &toml_block(code));
        }
        kv(&mut text, "why", &toml_str(self.why.get(lang)));
        text
    }
}

// ---------------------------------------------------------------------------
// Bosses
// ---------------------------------------------------------------------------

fn convert_boss(
    island: &IslandLayout,
    boss: &Chefe,
    ids: &IdMap,
    output: &mut Output,
) -> Result<(), AtlasError> {
    let id = ids.boss(&boss.id)?;
    let dir = PathBuf::from("bosses").join(id);

    // A boss requires masters, and sometimes an earlier boss.
    let mut requires = Vec::new();
    let mut requires_bosses = Vec::new();
    for atlas_id in &boss.requer {
        if ids.is_boss(atlas_id) {
            requires_bosses.push(ids.boss(atlas_id)?);
        } else {
            requires.push(ids.master(atlas_id)?);
        }
    }

    let mut meta = String::new();
    kv(&mut meta, "id", &toml_str(id));
    kv(&mut meta, "atlas_id", &toml_str(&boss.id));
    kv(&mut meta, "island", &toml_str(&island.key()));
    kv(&mut meta, "requires", &toml_list(&requires));
    if !requires_bosses.is_empty() {
        kv(&mut meta, "requires_bosses", &toml_list(&requires_bosses));
    }
    for attack in &boss.ataques {
        meta.push_str("\n[[attacks]]\n");
        kv(&mut meta, "id", &toml_str(&attack.id));
        let format = match attack.formato {
            Formato::Stack => "stack",
            Formato::Log => "log",
            Formato::Ticket => "ticket",
        };
        kv(&mut meta, "format", &toml_str(format));
        kv(&mut meta, "right", &toml_str(ids.technique(&attack.certo)?));
    }
    let items: Vec<(String, QuizItem)> = (1..)
        .zip(&boss.fase2)
        .map(|(n, item)| (format!("p2-{n}"), QuizItem::from(item)))
        .collect();
    for (item_id, item) in &items {
        item.push_meta("phase2", item_id, None, &mut meta);
    }
    output.quiz.insert(dir.join("meta.toml"), meta);

    for lang in langs(boss.falas.inicio.is_bilingual()) {
        let lang = *lang;
        let mut text = String::new();
        kv(&mut text, "name", &toml_str(boss.nome.get(lang)));
        text.push_str("\n[lines]\n");
        let falas = &boss.falas;
        for (key, line) in [
            ("start", &falas.inicio),
            ("phase2", &falas.fase2),
            ("defeat", &falas.derrota),
            ("victory", &falas.vitoria),
            ("locked", &falas.bloqueio),
        ] {
            kv(&mut text, key, &toml_str(line.get(lang)));
        }
        for attack in &boss.ataques {
            text.push_str(&format!("\n[attacks.{}]\n", attack.id));
            kv(&mut text, "name", &toml_str(attack.nome.get(lang)));
            kv(&mut text, "title", &toml_str(attack.titulo.get(lang)));
            kv(&mut text, "text", &toml_str(attack.texto.get(lang)));
            kv(&mut text, "why", &toml_str(attack.why.get(lang)));
        }
        for (item_id, item) in &items {
            text.push_str(&item.text("phase2", item_id, lang));
        }
        output.quiz.insert(dir.join(format!("{lang}.toml")), text);
    }
    Ok(())
}
