//! The serde types of the Atlas snapshot (`atlas-snapshot.json`, written by
//! `tools/atlas/export.mjs`).
//!
//! **Why the field names are Portuguese here, and only here.** The snapshot
//! is the Atlas data as the Atlas wrote it (`nome`, `capitulos`, `perguntas`,
//! ...). Naming the struct fields like the JSON keys keeps this file a plain
//! mirror of the source, with no `rename` on every field. Nothing outside
//! this module sees these names: `convert.rs` turns them into the English
//! lesson and assessment formats.
//!
//! Every struct uses `deny_unknown_fields`: a field the converter does not
//! know is an error, never silently dropped (C0 plan, Task 6). The
//! destination of every field is in `docs/content-format.md`.

use std::collections::BTreeMap;

use lambdaria_shared::content::Lang;
use serde::Deserialize;

use crate::error::AtlasError;

/// The whole snapshot.
// Book ch. 10 (traits): `#[derive(Deserialize)]` generates an
// implementation of serde's `Deserialize` trait for the struct. The same
// generic `serde_json::from_str::<T>` then works for every type that
// implements the trait, from `Snapshot` down to `Lado`.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Snapshot {
    pub regions: Vec<Region>,
}

impl Snapshot {
    /// Parses the snapshot JSON.
    pub fn from_json(text: &str) -> Result<Snapshot, AtlasError> {
        // Book ch. 9 (error handling): `?` returns early with the
        // `serde_json::Error`, turned into an `AtlasError` by the `From`
        // implementation in `error.rs`.
        let snapshot = serde_json::from_str(text)?;
        Ok(snapshot)
    }
}

/// An Atlas region: one `staging/<region>/` folder.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Region {
    pub id: String,
    /// The region's name (`mapa.js` `nome`); dropped by the converter.
    pub name: String,
    pub npcs: Vec<Npc>,
    /// Technique id → name and description (`mestres-*.js`).
    pub techniques: BTreeMap<String, Tecnica>,
    /// In the `mundo.js` order.
    pub masters: Vec<Mestre>,
    pub bosses: Vec<Chefe>,
}

/// A map NPC: a master, a side character or a sign.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Npc {
    pub id: String,
    pub look: Option<Look>,
}

/// An NPC's look on the Atlas map. Colors are CSS strings.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Look {
    pub skin: Option<String>,
    pub hair: Option<String>,
    pub shirt: Option<String>,
    pub pants: Option<String>,
    pub hat: Option<String>,
    pub beard: Option<Feature>,
    pub glasses: Option<Feature>,
    /// Hair style: `careca` (bald) or `longo` (long).
    pub cabelo: Option<String>,
    /// A hair bun.
    pub coque: Option<bool>,
    /// A dress instead of shirt and pants.
    pub vestido: Option<bool>,
    /// Side characters only: a body color and a cat.
    pub cor: Option<String>,
    pub gato: Option<bool>,
}

/// A beard or glasses: `true` (the default color) or a color.
#[derive(Debug, Deserialize)]
#[serde(untagged)]
pub enum Feature {
    On(bool),
    Color(String),
}

/// A visible text: one string, or one per language where the Atlas region
/// is bilingual (Career, `{ en, pt }`).
#[derive(Debug, Clone, Deserialize)]
#[serde(untagged)]
pub enum Text {
    Plain(String),
    Both(Bilingual),
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Bilingual {
    pub pt: String,
    pub en: String,
}

impl Text {
    /// The text in `lang`. A plain text is the same in every language: a
    /// name, a code line, or Portuguese text of a region that has no
    /// English.
    pub fn get(&self, lang: Lang) -> &str {
        match (self, lang) {
            (Text::Plain(text), _) => text,
            (Text::Both(both), Lang::Pt) => &both.pt,
            (Text::Both(both), Lang::En) => &both.en,
        }
    }

    pub fn is_bilingual(&self) -> bool {
        matches!(self, Text::Both(_))
    }
}

/// A technique's name and description.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Tecnica {
    pub nome: Text,
    pub desc: Text,
}

/// A chapter master (`capitulos/<id>.js`).
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Mestre {
    pub id: String,
    /// The NPC's name.
    pub nome: Text,
    pub titulo: Text,
    /// The Atlas reference page.
    pub pagina: String,
    pub npc: Fala,
    pub tecnicas: Vec<String>,
    pub capitulos: Vec<Capitulo>,
}

/// What the master NPC says.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Fala {
    pub ola: Vec<Text>,
    pub depois: Text,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Capitulo {
    pub titulo: Text,
    pub resumo: Vec<Text>,
    #[serde(default)]
    pub extra: bool,
    pub arquivos: Vec<Arquivo>,
    pub perguntas: Vec<Pergunta>,
}

/// Line number (a JSON string key) → note.
pub type Notas = BTreeMap<String, Text>;

/// An IDE file, by its `papel` (role).
// Book ch. 6 (enums) and ch. 10 (traits): `tag = "papel"` makes serde pick
// the variant from the `papel` field and read the other fields into it.
#[derive(Debug, Deserialize)]
#[serde(tag = "papel", rename_all = "lowercase", deny_unknown_fields)]
pub enum Arquivo {
    /// Idea: Markdown (or log) lines.
    Ideia {
        nome: String,
        tipo: String,
        linhas: Vec<Text>,
        notas: Option<Notas>,
        lado: Option<Vec<Lado>>,
    },
    /// A runnable example with its real output.
    Exemplo {
        nome: String,
        tipo: String,
        codigo: String,
        comando: Option<String>,
        saida: Option<String>,
        notas: Option<Notas>,
        deps: Option<Vec<String>>,
        lado: Option<Vec<Lado>>,
    },
    /// A trap: code with a bug line (assessment).
    Armadilha {
        nome: String,
        tipo: String,
        codigo: String,
        bug: u16,
        dica: Text,
        porque: Text,
        natureza: Option<Natureza>,
        lado: Option<Vec<Lado>>,
    },
    /// An incident: a log with a question (assessment).
    Incidente {
        nome: String,
        tipo: String,
        linhas: Vec<Text>,
        notas: Option<Notas>,
        pergunta: PerguntaIncidente,
        lado: Option<Vec<Lado>>,
    },
}

/// The question of an incident.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PerguntaIncidente {
    pub q: Text,
    pub o: Vec<Text>,
    pub a: u8,
    /// Missing on a few incidents.
    pub dica: Option<Text>,
    pub why: Text,
}

/// `pratica` (practice) or `seguranca` (security).
#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Natureza {
    Pratica,
    Seguranca,
}

/// A chapter question, by its `tipo`.
#[derive(Debug, Deserialize)]
#[serde(tag = "tipo", rename_all = "lowercase", deny_unknown_fields)]
pub enum Pergunta {
    /// Multiple choice.
    Escolha {
        q: Text,
        o: Vec<Text>,
        a: u8,
        why: Text,
        natureza: Option<Natureza>,
    },
    /// Point at the buggy line.
    Bug {
        q: Option<Text>,
        codigo: String,
        linha: u16,
        lang: Option<String>,
        natureza: Option<Natureza>,
        why: Text,
    },
    /// Fill the gap in the code.
    Completar {
        q: Option<Text>,
        codigo: String,
        o: Vec<Text>,
        a: u8,
        lang: Option<String>,
        natureza: Option<Natureza>,
        why: Text,
    },
}

/// A side panel, by its `tipo`.
#[derive(Debug, Deserialize)]
#[serde(tag = "tipo", rename_all = "lowercase", deny_unknown_fields)]
pub enum Lado {
    Texto {
        titulo: Option<Text>,
        legenda: Option<Text>,
        linhas: Vec<Text>,
    },
    Lista {
        titulo: Option<Text>,
        legenda: Option<Text>,
        itens: Vec<Text>,
    },
    Fluxo {
        titulo: Option<Text>,
        legenda: Option<Text>,
        passos: Vec<Passo>,
    },
    Tabela {
        titulo: Option<Text>,
        legenda: Option<Text>,
        cab: Vec<Text>,
        linhas: Vec<Vec<Text>>,
    },
    Barras {
        titulo: Option<Text>,
        legenda: Option<Text>,
        unidade: Option<Text>,
        empilhar: Option<bool>,
        itens: Vec<Barra>,
    },
}

/// One step of a flow panel, or steps that run in parallel.
#[derive(Debug, Deserialize)]
#[serde(untagged)]
pub enum Passo {
    Um(Text),
    Paralelo(Vec<Text>),
}

/// One bar of a bars panel.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Barra {
    pub rotulo: Text,
    pub valor: f64,
    pub cor: Option<String>,
    pub texto: Option<Text>,
}

/// A boss: `mapa.js` `chefes[]` merged with its `chefe*.js` entry.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Chefe {
    pub id: String,
    pub nome: Text,
    /// Map placement; dropped.
    pub tipo: String,
    /// Master ids, and sometimes an earlier boss's id.
    pub requer: Vec<String>,
    pub falas: Falas,
    pub ataques: Vec<Ataque>,
    pub fase2: Vec<Fase2>,
}

/// What a boss says at each moment of the fight.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Falas {
    pub inicio: Text,
    pub fase2: Text,
    pub derrota: Text,
    pub vitoria: Text,
    pub bloqueio: Text,
}

/// A phase 1 attack.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Ataque {
    pub id: String,
    pub nome: Text,
    pub titulo: Text,
    pub texto: Text,
    pub why: Text,
    pub formato: Formato,
    /// The right technique's Atlas id.
    pub certo: String,
}

#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Formato {
    Stack,
    Log,
    Ticket,
}

/// A phase 2 item, by its `tipo`.
#[derive(Debug, Deserialize)]
#[serde(tag = "tipo", rename_all = "lowercase", deny_unknown_fields)]
pub enum Fase2 {
    Escolha {
        q: Text,
        o: Vec<Text>,
        a: u8,
        why: Text,
        natureza: Option<Natureza>,
    },
    /// A choice question that shows code.
    Codigo {
        q: Text,
        codigo: String,
        lang: Option<String>,
        o: Vec<Text>,
        a: u8,
        why: Text,
        natureza: Option<Natureza>,
    },
    Bug {
        q: Option<Text>,
        codigo: String,
        linha: u16,
        lang: Option<String>,
        natureza: Option<Natureza>,
        why: Text,
    },
}
