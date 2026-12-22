//! Tests of the lesson views (`view.rs`) against the synthetic fixtures in
//! `tests/fixtures`. Every text in the fixtures is invented; nothing comes
//! from the Atlas or from `lambdaria-quiz` (ADR 004).

use crate::common;
use lambdaria_content::lesson::{self, ASSESSMENT_KEYS, ContentTree, Master};
use lambdaria_content::quiz::{self, QuizTree};
use lambdaria_content::view;
use lambdaria_shared::content::{Lang, MasterId, SlotId, TechniqueId};
use lambdaria_shared::lesson::{FileRoleView, LessonView, Outline};

fn content() -> ContentTree {
    lesson::load_tree(&common::fixtures().join("content")).expect("content fixture loads")
}

fn quiz_tree() -> QuizTree {
    quiz::load_tree(&common::fixtures().join("quiz")).expect("quiz fixture loads")
}

/// Every master of the content fixture, in tree order.
fn masters(tree: &ContentTree) -> Vec<&Master> {
    tree.tracks
        .iter()
        .flat_map(|track| &track.islands)
        .flat_map(|island| &island.masters)
        .collect()
}

fn master<'a>(tree: &'a ContentTree, id: &str) -> &'a Master {
    masters(tree)
        .into_iter()
        .find(|master| master.meta.id.as_str() == id)
        .expect("fixture master")
}

/// The JSON of every view the server will serve for the fixtures: each
/// master's lesson and the outline, in both languages.
fn all_views_json() -> Vec<String> {
    let tree = content();
    let quiz = quiz_tree();
    let mut out = Vec::new();
    for lang in Lang::ALL {
        for master in masters(&tree) {
            let view = view::lesson(master, lang, Some("https://atlas.example/"));
            out.push(serde_json::to_string(&view).unwrap());
        }
        let outline = view::outline(&tree, &quiz.bosses, lang);
        out.push(serde_json::to_string(&outline).unwrap());
    }
    out
}

#[test]
fn lesson_view_round_trips_json() {
    let tree = content();
    for lang in Lang::ALL {
        for master in masters(&tree) {
            let view = view::lesson(master, lang, Some("https://atlas.example/"));
            let json = serde_json::to_string(&view).unwrap();
            let back: LessonView = serde_json::from_str(&json).unwrap();
            assert_eq!(back, view);
        }
        let outline = view::outline(&tree, &quiz_tree().bosses, lang);
        let json = serde_json::to_string(&outline).unwrap();
        let back: Outline = serde_json::from_str(&json).unwrap();
        assert_eq!(back, outline);
    }
}

#[test]
fn trap_file_has_slot_and_no_code() {
    let tree = content();
    let view = view::lesson(master(&tree, "round-trip-time"), Lang::En, None);

    let trap = &view.chapters[0].files[2];
    assert_eq!(trap.role, FileRoleView::Trap);
    assert_eq!(trap.slot, Some(SlotId::new("c1-trap-1").unwrap()));
    assert!(trap.variants.is_empty());

    let incident = &view.chapters[1].files[0];
    assert_eq!(incident.role, FileRoleView::Incident);
    assert_eq!(incident.slot, Some(SlotId::new("c2-incident-1").unwrap()));
    assert!(incident.variants.is_empty());

    // Idea and example files carry their code and no slot.
    let example = &view.chapters[0].files[1];
    assert_eq!(example.role, FileRoleView::Example);
    assert_eq!(example.slot, None);
    assert_eq!(example.command.as_deref(), Some("java Rtt.java"));
    assert_eq!(example.variants.len(), 1);
    assert_eq!(example.variants[0].output.as_deref(), Some("rtt = 60 ms\n"));
    assert_eq!(
        example.variants[0].notes.get(&5).map(String::as_str),
        Some("Reply time minus send time.")
    );
}

#[test]
fn atlas_url_only_with_base_and_page() {
    let mut tree = content();
    let master = &mut tree.tracks[0].islands[0].masters[0];

    // The fixture master has no Atlas page.
    assert_eq!(master.meta.atlas_page, None);
    assert_eq!(
        view::lesson(master, Lang::Pt, Some("https://atlas.example/")).atlas_url,
        None
    );

    master.meta.atlas_page = Some("modulos/redes/rtt.html".to_string());
    assert_eq!(view::lesson(master, Lang::Pt, None).atlas_url, None);
    for base in ["https://atlas.example", "https://atlas.example/"] {
        assert_eq!(
            view::lesson(master, Lang::Pt, Some(base))
                .atlas_url
                .as_deref(),
            Some("https://atlas.example/modulos/redes/rtt.html")
        );
    }
}

#[test]
fn outline_orders_islands_and_masters() {
    let mut tree = content();
    // A second island, loaded from the same fixture, given an earlier
    // order but placed after the first one in the tree.
    let mut storage = content().tracks.remove(0).islands.remove(0);
    storage.meta.id = "storage".to_string();
    storage.meta.order = 0;
    storage.meta.bosses.clear();
    tree.tracks[0].islands.push(storage);

    let outline = view::outline(&tree, &quiz_tree().bosses, Lang::En);
    assert_eq!(outline.tracks.len(), 1);
    let track = &outline.tracks[0];
    assert_eq!(track.name, "Shared core");

    let islands: Vec<String> = track
        .islands
        .iter()
        .map(|island| island.island.to_string())
        .collect();
    assert_eq!(islands, ["core/storage", "core/networking"]);

    let networking = &track.islands[1];
    assert_eq!(networking.order, 1);
    assert_eq!(networking.name, "Networking");
    let ids: Vec<&str> = networking
        .masters
        .iter()
        .map(|master| master.id.as_str())
        .collect();
    assert_eq!(ids, ["round-trip-time", "packet-loss"]);
    assert_eq!(networking.masters[0].title, "Round-trip time");
    assert_eq!(networking.masters[0].npc, "Pilot Ada Ping");
    assert_eq!(
        networking.masters[0].techniques,
        [
            TechniqueId::new("measure-rtt").unwrap(),
            TechniqueId::new("set-timeouts").unwrap()
        ]
    );

    assert_eq!(networking.bosses.len(), 1);
    let boss = &networking.bosses[0];
    assert_eq!(boss.id.as_str(), "lag-wraith");
    assert_eq!(boss.name, "The Lag Wraith");
    assert_eq!(boss.requires, [MasterId::new("round-trip-time").unwrap()]);
    assert!(boss.requires_bosses.is_empty());
    assert!(track.islands[0].bosses.is_empty());

    // The boss name follows the language.
    let pt = view::outline(&tree, &quiz_tree().bosses, Lang::Pt);
    assert_eq!(
        pt.tracks[0].islands[1].bosses[0].name,
        "O Espectro da Latência"
    );
}

#[test]
fn required_chapters_excludes_extra() {
    let tree = content();
    let outline = view::outline(&tree, &quiz_tree().bosses, Lang::Pt);
    let masters = &outline.tracks[0].islands[0].masters;

    // round-trip-time: chapter 1 required, chapter 2 extra.
    assert_eq!(masters[0].required_chapters, 1);
    assert!(masters[0].has_extra);
    // packet-loss: one required chapter, no extra.
    assert_eq!(masters[1].required_chapters, 1);
    assert!(!masters[1].has_extra);

    let view = view::lesson(master(&tree, "round-trip-time"), Lang::Pt, None);
    let extra: Vec<bool> = view.chapters.iter().map(|chapter| chapter.extra).collect();
    assert_eq!(extra, [false, true]);
}

/// The catalog draws each master's portrait from the outline (M3 Task 15),
/// so the outline carries the same look as the lesson; a master without
/// one has none.
#[test]
fn outline_carries_the_npc_look() {
    let tree = content();
    let outline = view::outline(&tree, &quiz_tree().bosses, Lang::Pt);
    let masters = &outline.tracks[0].islands[0].masters;
    let lesson = view::lesson(master(&tree, "round-trip-time"), Lang::Pt, None);

    assert_eq!(masters[0].npc_look, lesson.npc_look);
    assert_eq!(
        masters[0]
            .npc_look
            .as_ref()
            .and_then(|look| look.hat.as_deref()),
        Some("#d9b45a")
    );
    assert_eq!(masters[1].npc_look, None);
}

/// Every text of the fixture quiz files except the boss names (the one boss
/// text the outline shows): questions, options, code, explanations, hints,
/// trap code, incident logs and notes, attacks and boss lines.
fn quiz_strings(quiz: &QuizTree) -> Vec<String> {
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

#[test]
fn views_contain_no_quiz_text() {
    let strings = quiz_strings(&quiz_tree());
    assert!(strings.len() > 40, "the fixture quiz texts were collected");
    let views = all_views_json();
    for text in &strings {
        // Compare in JSON form, so multi-line code and logs match their
        // escaped `\n`.
        let quoted = serde_json::to_string(text).unwrap();
        // A short text (an option such as "-" or "A timeout") may well be
        // part of a lesson sentence, so it only counts as a whole value.
        let needle = if text.chars().count() < 12 {
            quoted.as_str()
        } else {
            &quoted[1..quoted.len() - 1]
        };
        for json in &views {
            assert!(!json.contains(needle), "quiz text {needle} leaked");
        }
    }
}

/// Every object key in a JSON value, at any depth.
fn json_keys(value: &serde_json::Value, keys: &mut Vec<String>) {
    match value {
        serde_json::Value::Object(map) => {
            for (key, inner) in map {
                keys.push(key.clone());
                json_keys(inner, keys);
            }
        }
        serde_json::Value::Array(items) => {
            for item in items {
                json_keys(item, keys);
            }
        }
        _ => {}
    }
}

#[test]
fn views_contain_no_assessment_keys() {
    for json in all_views_json() {
        let value: serde_json::Value = serde_json::from_str(&json).unwrap();
        let mut keys = Vec::new();
        json_keys(&value, &mut keys);
        assert!(keys.len() > 10, "the view has fields");
        for key in ASSESSMENT_KEYS {
            assert!(!keys.iter().any(|k| k == key), "key `{key}` in a view");
            assert!(!json.contains(&format!("\"{key}\":")));
        }
    }
}

#[test]
fn technique_id_moved_without_behavior_change() {
    // The old path still names the same type as the new one.
    let old: quiz::TechniqueId = TechniqueId::new("set-timeouts").unwrap();
    assert_eq!(old.as_str(), "set-timeouts");

    // Deserializing still validates kebab-case, as before the move.
    let parsed: TechniqueId = serde_json::from_str("\"set-timeouts\"").unwrap();
    assert_eq!(parsed, old);
    assert!(serde_json::from_str::<TechniqueId>("\"Set_Timeouts\"").is_err());
    assert!(TechniqueId::try_from("bad id".to_string()).is_err());

    // It serializes as the plain id, so views can carry it.
    assert_eq!(serde_json::to_string(&old).unwrap(), "\"set-timeouts\"");

    // The quiz parser still reads it from a boss attack.
    let quiz = quiz_tree();
    assert_eq!(quiz.bosses[0].attacks[0].right, old);
}
