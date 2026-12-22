//! Tests of the Atlas converter (`lambdaria-content convert-atlas`), on the
//! synthetic snapshot `tests/fixtures/atlas/fixture.json` (not
//! `snapshot.json`: `.gitignore` keeps that name out of the repository, for
//! the real one). Every master, question and
//! line in that snapshot is invented, with the same shape as the real one;
//! nothing comes from the Atlas (ADR 004). Every assessment string in it
//! contains "secret" (or "secreto"/"secreta"), so a leak into `content/` is
//! easy to spot.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use crate::common;
use crate::common::fresh_dir;
use lambdaria_content::atlas::ids::IdMap;
use lambdaria_content::atlas::layout::Layout;
use lambdaria_content::atlas::snapshot::Snapshot;
use lambdaria_content::atlas::{self, Output};
use lambdaria_content::lesson::{self, ContentTree, FileRole};
use lambdaria_content::quiz::{self, QuestionKind, QuizTree, Tag};
use lambdaria_content::{check, cross};
use lambdaria_shared::content::{Lang, Track};

const RTT: &str = "core/networking/01-round-trip-time";
const TALK: &str = "core/career/01-tech-talk";

fn fixture(name: &str) -> PathBuf {
    common::fixtures().join("atlas").join(name)
}

fn snapshot_text() -> String {
    fs::read_to_string(fixture("fixture.json")).unwrap()
}

fn ids() -> IdMap {
    IdMap::parse(&fs::read_to_string(fixture("ids.toml")).unwrap()).unwrap()
}

fn layout() -> Layout {
    Layout::parse(&fs::read_to_string(fixture("islands.toml")).unwrap()).unwrap()
}

fn convert() -> Output {
    let snapshot = Snapshot::from_json(&snapshot_text()).unwrap();
    atlas::convert(&snapshot, &ids(), &layout(), None).unwrap()
}

/// The two converted trees of one test.
struct Trees {
    content: PathBuf,
    quiz: PathBuf,
}

/// Converts the fixture and writes both trees into a folder named after the
/// test.
fn write_fixture(name: &str) -> Trees {
    let root = fresh_dir(name);
    let trees = Trees {
        content: root.join("content"),
        quiz: root.join("quiz"),
    };
    atlas::write::write_output(&convert(), &trees.content, &trees.quiz).unwrap();
    trees
}

fn read(path: &Path) -> String {
    fs::read_to_string(path).unwrap_or_else(|err| panic!("{}: {err}", path.display()))
}

fn load_content(root: &Path) -> ContentTree {
    lesson::load_tree(root).unwrap_or_else(|errors| panic!("content: {errors:#?}"))
}

fn load_quiz(root: &Path) -> QuizTree {
    quiz::load_tree(root).unwrap_or_else(|errors| panic!("quiz: {errors:#?}"))
}

/// The networking master of the lesson tree.
fn rtt_master(tree: &ContentTree) -> &lesson::Master {
    tree.tracks[0]
        .islands
        .iter()
        .find(|island| island.meta.id == "networking")
        .map(|island| &island.masters[0])
        .unwrap()
}

/// The networking master of the assessment tree.
fn rtt_quiz(quiz: &QuizTree) -> &quiz::QuizMaster {
    quiz.masters
        .iter()
        .find(|master| master.key == RTT)
        .unwrap()
}

/// Every file under `root`, by relative path.
fn files(root: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
    let mut found = BTreeMap::new();
    let mut dirs = vec![root.to_path_buf()];
    while let Some(dir) = dirs.pop() {
        for entry in fs::read_dir(&dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                dirs.push(path);
            } else {
                let relative = path.strip_prefix(root).unwrap().to_path_buf();
                found.insert(relative, fs::read(&path).unwrap());
            }
        }
    }
    found
}

#[test]
fn converts_fixture_master() {
    let trees = write_fixture("converts_fixture_master");

    // Both halves pass the existing checks, with EN missing allowed.
    let report = check::run(&trees.content);
    assert!(report.is_ok(), "check: {report}");
    let report = cross::run(&trees.content, &trees.quiz);
    assert!(report.is_ok(), "check-quiz: {report}");

    let meta = read(&trees.content.join(RTT).join("meta.toml"));
    assert!(meta.contains("id = \"round-trip-time\"\n"), "{meta}");
    assert!(meta.contains("atlas_id = \"tempo-ida-volta\"\n"), "{meta}");
    assert!(meta.contains("atlas_page = \"modulos/redes/rtt.html\"\n"));
    assert!(meta.contains("techniques = [\"measure-rtt\", \"set-timeouts\"]\n"));
    assert!(meta.contains("deps = [\"org.example:relogio:1.0.0\"]\n"));
    assert!(meta.contains("hair_style = \"long\"\n"), "{meta}");
    assert!(meta.contains("glasses = true\nglasses_color = \"#111111\"\n"));

    let island = read(&trees.content.join("core/networking/island.toml"));
    assert!(island.contains("order = 1\n"), "{island}");
    assert!(island.contains("atlas_regions = [\"porto\"]\n"));
    assert!(island.contains("bosses = [\"harbor-lag-wraith\"]\n"));
    let career = read(&trees.content.join("core/career/island.toml"));
    assert!(career.contains("order = 2\n"), "{career}");

    let tree = load_content(&trees.content);
    let master = rtt_master(&tree);
    assert_eq!(master.meta.techniques, ["measure-rtt", "set-timeouts"]);
    let pt = &master.lessons[&Lang::Pt];
    assert_eq!(pt.front.title, "Tempo de ida e volta");
    assert_eq!(pt.front.npc, "Piloto Ada Ping");
    assert_eq!(
        pt.front.techniques["set-timeouts"].name,
        "Definir um timeout"
    );
    assert_eq!(pt.chapters.len(), 2);
    assert_eq!(pt.chapters[0].summary.len(), 2);
    assert_eq!(pt.chapters[0].files.len(), 3);
    let example = &pt.chapters[0].files[1];
    assert_eq!(example.role, FileRole::Example);
    assert_eq!(example.body[0].output.as_deref(), Some("rtt = 60\n"));
    assert_eq!(example.panels.len(), 3);
    assert!(master.meta.chapters[1].extra);

    let quiz = load_quiz(&trees.quiz);
    let questions = &rtt_quiz(&quiz).questions;
    let kinds: Vec<(&str, QuestionKind, Tag)> = questions
        .iter()
        .map(|q| (q.id.as_str(), q.kind, q.tag))
        .collect();
    assert_eq!(
        kinds,
        [
            ("c1-q1", QuestionKind::Choice { answer: 1 }, Tag::Neutral),
            (
                "c1-q2",
                QuestionKind::Bug { line: 2 },
                Tag::Track(Track::Java)
            ),
            // SQL is not a track language: code still means `java` for now.
            (
                "c1-q3",
                QuestionKind::Complete { answer: 0 },
                Tag::Track(Track::Java)
            ),
            ("c2-q1", QuestionKind::Choice { answer: 2 }, Tag::Neutral),
        ]
    );
    let boss = quiz
        .bosses
        .iter()
        .find(|boss| boss.id == "harbor-lag-wraith")
        .unwrap();
    assert_eq!(boss.island, "core/networking");
    assert_eq!(boss.attacks[0].right.as_str(), "set-timeouts");
    assert_eq!(boss.phase2.len(), 3);
}

#[test]
fn topic_from_the_id_mapping_goes_to_meta() {
    // The fixture's masters are core masters, which have no topic. Give one
    // a topic in a copy of the mapping, as the Java masters have in the
    // bundled one (owner decision 4).
    let mapping = fs::read_to_string(fixture("ids.toml")).unwrap().replacen(
        "id = \"round-trip-time\"\n",
        "id = \"round-trip-time\"\ntopic = \"runtime-performance\"\n",
        1,
    );
    let ids = IdMap::parse(&mapping).unwrap();
    let snapshot = Snapshot::from_json(&snapshot_text()).unwrap();
    let output = atlas::convert(&snapshot, &ids, &layout(), None).unwrap();
    let root = fresh_dir("topic_from_the_id_mapping_goes_to_meta");
    let content = root.join("content");
    atlas::write::write_output(&output, &content, &root.join("quiz")).unwrap();

    let tree = load_content(&content);
    assert_eq!(
        rtt_master(&tree).meta.topic.as_deref(),
        Some("runtime-performance")
    );
    let career = read(&content.join(TALK).join("meta.toml"));
    assert!(!career.contains("topic"), "{career}");
}

#[test]
fn trap_becomes_slot_and_quiz_entry() {
    let trees = write_fixture("trap_becomes_slot_and_quiz_entry");

    let pt = read(&trees.content.join(RTT).join("pt.md"));
    assert!(
        pt.contains("## Espera.java\n\n{{quiz:c1-trap-1}}\n"),
        "{pt}"
    );
    let meta = read(&trees.content.join(RTT).join("meta.toml"));
    assert!(meta.contains(
        "name = \"Espera.java\"\nrole = \"trap\"\nlang = \"java\"\nslot = \"c1-trap-1\"\n"
    ));

    let quiz = load_quiz(&trees.quiz);
    let master = rtt_quiz(&quiz);
    assert_eq!(master.traps.len(), 1);
    assert_eq!(master.traps[0].slot, "c1-trap-1");
    assert_eq!(master.traps[0].line, 2);
    let trap = &master.texts[&Lang::Pt].data.traps["c1-trap-1"];
    assert_eq!(
        trap.code,
        "public class Espera {\n    int armadilhaTimeoutSecreto = 3;\n}\n"
    );
    assert_eq!(trap.hint, "Dica secreta da armadilha: três o quê?");
    assert_eq!(trap.panels.len(), 1);
}

#[test]
fn incident_becomes_slot_and_quiz_entry() {
    let trees = write_fixture("incident_becomes_slot_and_quiz_entry");

    let pt = read(&trees.content.join(RTT).join("pt.md"));
    assert!(
        pt.contains("## incidente-login.log\n\n{{quiz:c2-incident-1}}\n"),
        "{pt}"
    );

    let quiz = load_quiz(&trees.quiz);
    let master = rtt_quiz(&quiz);
    assert_eq!(master.incidents.len(), 1);
    assert_eq!(master.incidents[0].slot, "c2-incident-1");
    assert_eq!(master.incidents[0].answer, 0);
    let incident = &master.texts[&Lang::Pt].data.incidents["c2-incident-1"];
    assert_eq!(incident.log.lines().count(), 2);
    assert_eq!(incident.notes["2"], "Nota secreta do incidente.");
    assert_eq!(incident.options.len(), 2);
    assert_eq!(incident.hint.as_deref(), Some("Dica secreta do incidente."));
    assert_eq!(incident.panels.len(), 1);
}

#[test]
fn notes_keep_line_numbers() {
    let trees = write_fixture("notes_keep_line_numbers");
    let tree = load_content(&trees.content);
    let lesson = &rtt_master(&tree).lessons[&Lang::Pt];
    let files = &lesson.chapters[0].files;

    let idea = &files[0].body[0];
    assert_eq!(idea.notes.keys().copied().collect::<Vec<_>>(), [3]);
    assert_eq!(
        idea.code.lines().nth(2),
        Some("Um pedido viaja e a resposta volta.")
    );

    let example = &files[1].body[0];
    assert_eq!(example.notes[&3], "Resposta menos envio.");
    assert!(example.code.lines().nth(2).unwrap().contains("println"));
}

#[test]
fn bilingual_source_writes_both_langs() {
    let trees = write_fixture("bilingual_source_writes_both_langs");

    let tree = load_content(&trees.content);
    let career = tree.tracks[0]
        .islands
        .iter()
        .find(|island| island.meta.id == "career")
        .unwrap();
    let master = &career.masters[0];
    assert_eq!(master.lessons[&Lang::Pt].front.title, "A conversa técnica");
    let en = &master.lessons[&Lang::En];
    assert_eq!(en.front.title, "The technical talk");
    assert_eq!(en.front.npc, "Dona Lia");
    assert_eq!(en.front.techniques["listen-first"].name, "Listen first");
    assert_eq!(en.chapters[0].title, "Listening");
    assert_eq!(
        en.chapters[0].files[0].body[0].code,
        "# Listening\n\nHear the whole question.\n"
    );
    assert_eq!(en.chapters[0].files[0].body[0].notes[&3], "Then answer.");
    assert!(career.texts.contains_key(&Lang::En));

    // A source that is not bilingual is written in PT only.
    assert!(!trees.content.join(RTT).join("en.md").exists());
    assert!(trees.content.join(TALK).join("en.md").exists());

    let quiz = load_quiz(&trees.quiz);
    let talk = quiz.masters.iter().find(|m| m.key == TALK).unwrap();
    let en = &talk.texts[&Lang::En].data.questions["c1-q1"];
    assert_eq!(
        en.q.as_deref(),
        Some("Secret EN question: what comes first?")
    );
    let boss = quiz
        .bosses
        .iter()
        .find(|boss| boss.id == "interview-panel")
        .unwrap();
    assert_eq!(
        boss.texts[&Lang::En].data.lines.start,
        "Secret EN line: sit down."
    );
    assert_eq!(
        boss.texts[&Lang::Pt].data.lines.start,
        "Fala secreta PT: sente-se."
    );

    // Both languages pass the checks, PT/EN parity included.
    let report = check::run(&trees.content);
    assert!(report.is_ok(), "check: {report}");
    let report = cross::run(&trees.content, &trees.quiz);
    assert!(report.is_ok(), "check-quiz: {report}");
}

#[test]
fn unknown_field_is_error() {
    // A field the converter does not know, on a master and on an IDE file.
    for (from, to) in [
        ("\"pagina\":", "\"surpresa\": 1, \"pagina\":"),
        (
            "\"papel\": \"ideia\",",
            "\"papel\": \"ideia\", \"surpresa\": 1,",
        ),
    ] {
        let text = snapshot_text();
        assert!(text.contains(from));
        let err = Snapshot::from_json(&text.replacen(from, to, 1)).unwrap_err();
        assert!(err.to_string().contains("surpresa"), "{err}");
    }

    // An Atlas id with no English id is an error too, never skipped.
    let snapshot = Snapshot::from_json(&snapshot_text()).unwrap();
    let ids = fs::read_to_string(fixture("ids.toml")).unwrap();
    let ids =
        IdMap::parse(&ids.replace("atlas_id = \"medirRtt\"", "atlas_id = \"outra\"")).unwrap();
    let err = atlas::convert(&snapshot, &ids, &layout(), None).unwrap_err();
    assert!(err.to_string().contains("medirRtt"), "{err}");
}

#[test]
fn output_is_deterministic() {
    assert_eq!(convert(), convert());

    let first = write_fixture("output_is_deterministic_1");
    let second = write_fixture("output_is_deterministic_2");
    for (a, b) in [
        (&first.content, &second.content),
        (&first.quiz, &second.quiz),
    ] {
        let (a, b) = (files(a), files(b));
        assert!(!a.is_empty());
        assert_eq!(a, b);
        for (path, bytes) in &a {
            assert!(
                bytes.ends_with(b"\n"),
                "{} has no final newline",
                path.display()
            );
            assert!(
                !bytes.ends_with(b"\n\n"),
                "{} ends with a blank line",
                path.display()
            );
        }
    }
}

#[test]
fn no_assessment_text_in_content_output() {
    let output = convert();
    assert!(!output.content.is_empty());
    for (path, text) in &output.content {
        let lower = text.to_lowercase();
        assert!(
            !lower.contains("secret"),
            "{} holds assessment text:\n{text}",
            path.display()
        );
    }
    // The markers do reach the private half.
    let quiz_text: String = output.quiz.values().map(String::as_str).collect();
    for marker in [
        "Explicação secreta da escolha.",
        "Porque secreto da armadilha",
        "registro secreto",
        "Painel secreto da armadilha",
        "Fala secreta: espere por mim.",
        "Secret EN why",
    ] {
        assert!(
            quiz_text.contains(marker),
            "{marker} missing from the quiz tree"
        );
    }
}
