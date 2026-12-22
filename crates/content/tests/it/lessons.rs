//! Tests of the lesson parser and checks against a synthetic two-master
//! island in `tests/fixtures/content`. Every text in the fixture is
//! invented; nothing comes from the Atlas (ADR 004).
//!
//! Tests that need a broken tree copy the fixture into Cargo's temporary
//! folder for integration tests and edit the copy.

use std::fs;
use std::path::{Path, PathBuf};

use crate::common;
use crate::common::{copy_dir, edit, fresh_dir, line_of};
use lambdaria_content::check::{self, I18nStatus, Report};
use lambdaria_content::error::{ContentError, ErrorKind};
use lambdaria_content::lesson::{self, ContentTree, FileRole, PanelContent};
use lambdaria_shared::content::{Lang, Track};

fn fixture() -> PathBuf {
    common::fixtures().join("content")
}

/// A fresh copy of the fixture tree, named after the test.
fn fresh_copy(name: &str) -> PathBuf {
    let root = fresh_dir(name);
    copy_dir(&fixture(), &root);
    root
}

fn load(root: &Path) -> ContentTree {
    match lesson::load_tree(root) {
        Ok(tree) => tree,
        Err(errors) => panic!("unexpected load errors: {errors:#?}"),
    }
}

fn load_errors(root: &Path) -> Vec<ContentError> {
    match lesson::load_tree(root) {
        Ok(_) => panic!("expected load errors"),
        Err(errors) => errors,
    }
}

fn check_tree(root: &Path) -> Report {
    let tree = load(root);
    let i18n = I18nStatus::load(root).unwrap();
    check::lessons(&tree, &i18n)
}

const RTT: &str = "core/networking/01-round-trip-time";
const LOSS: &str = "core/networking/02-packet-loss";

#[test]
fn parse_fixture_island() {
    let tree = load(&fixture());
    assert_eq!(tree.tracks.len(), 1);
    let track = &tree.tracks[0];
    assert_eq!(track.track, Track::Core);
    assert_eq!(track.islands.len(), 1);

    let island = &track.islands[0];
    assert_eq!(island.meta.id, "networking");
    assert_eq!(island.texts[&Lang::Pt].name, "Redes");
    assert_eq!(island.masters.len(), 2);

    let rtt = &island.masters[0];
    assert_eq!(rtt.meta.id.as_str(), "round-trip-time");
    assert_eq!(rtt.meta.chapters.len(), 2);
    assert!(rtt.meta.chapters[1].extra);

    let en = &rtt.lessons[&Lang::En];
    assert_eq!(en.front.title, "Round-trip time");
    assert_eq!(en.front.hello.len(), 2);
    assert_eq!(en.chapters.len(), 2);
    let chapter = &en.chapters[0];
    assert_eq!(chapter.title, "What a round trip is");
    assert_eq!(chapter.summary.len(), 2);

    let roles: Vec<&FileRole> = chapter.files.iter().map(|file| &file.role).collect();
    assert_eq!(
        roles,
        [
            &FileRole::Idea,
            &FileRole::Example,
            &FileRole::QuizSlot("c1-trap-1".to_string())
        ]
    );

    let idea = &chapter.files[0];
    assert_eq!(idea.body[0].lang, "md");
    assert_eq!(idea.body[0].track, None);
    assert_eq!(idea.panels.len(), 1);
    assert!(matches!(idea.panels[0].content, PanelContent::Flow { .. }));

    let example = &chapter.files[1].body[0];
    assert_eq!(example.track, Some(Track::Java));
    assert_eq!(example.code.lines().count(), 7);
    assert_eq!(example.output.as_deref(), Some("rtt = 60 ms\n"));
    assert_eq!(
        example.notes.get(&5).map(String::as_str),
        Some("Reply time minus send time.")
    );

    let loss_panel = &island.masters[1].lessons[&Lang::Pt].chapters[0].files[0].panels[0];
    assert!(matches!(loss_panel.content, PanelContent::Bars { .. }));

    let report = check_tree(&fixture());
    assert!(report.errors.is_empty(), "{:#?}", report.errors);
    assert!(report.warnings.is_empty(), "{:#?}", report.warnings);
}

#[test]
fn missing_en_is_reported_not_fatal() {
    let root = fresh_copy("missing_en_is_reported_not_fatal");
    fs::remove_file(root.join(LOSS).join("en.md")).unwrap();

    let report = check_tree(&root);
    assert!(report.errors.is_empty(), "{:#?}", report.errors);
    assert!(
        report
            .warnings
            .iter()
            .any(|w| w.kind == ErrorKind::MissingEn && w.path.ends_with("en.md")),
        "{:#?}",
        report.warnings
    );
}

#[test]
fn missing_en_is_fatal_when_listed() {
    let root = fresh_copy("missing_en_is_fatal_when_listed");
    fs::remove_file(root.join(LOSS).join("en.md")).unwrap();
    fs::write(root.join("i18n.toml"), "islands = [\"core/networking\"]\n").unwrap();

    let report = check_tree(&root);
    assert!(
        report
            .errors
            .iter()
            .any(|e| e.kind == ErrorKind::MissingEn && e.path.ends_with("en.md")),
        "{:#?}",
        report.errors
    );
}

#[test]
fn chapter_count_mismatch_pt_en() {
    let root = fresh_copy("chapter_count_mismatch_pt_en");
    let en = root.join(RTT).join("en.md");
    let text = fs::read_to_string(&en).unwrap();
    let cut = text.find("# Extra: when the trip is too long").unwrap();
    fs::write(&en, &text[..cut]).unwrap();

    let report = check_tree(&root);
    assert!(
        report.errors.iter().any(|e| matches!(
            &e.kind,
            ErrorKind::Parity(message) if message.contains("chapters")
        )),
        "{:#?}",
        report.errors
    );
}

#[test]
fn note_line_outside_code() {
    let root = fresh_copy("note_line_outside_code");
    let en = root.join(LOSS).join("en.md");
    edit(&en, "6 = \"Double", "12 = \"Double");

    let report = check_tree(&root);
    let error = report
        .errors
        .iter()
        .find(|e| e.kind == ErrorKind::NoteOutsideCode { note: 12, lines: 9 })
        .unwrap_or_else(|| panic!("{:#?}", report.errors));
    assert!(error.path.ends_with("en.md"));
    assert_eq!(error.line, Some(line_of(&en, "12 = \"Double")));
}

#[test]
fn assessment_key_is_rejected() {
    let root = fresh_copy("assessment_key_is_rejected");
    let meta = root.join(LOSS).join("meta.toml");
    edit(&meta, "order = 2\n", "order = 2\nanswer = 1\n");
    let pt = root.join(RTT).join("pt.md");
    edit(
        &pt,
        "title = \"Uma ida e volta\"\n",
        "title = \"Uma ida e volta\"\nhint = \"Olhe as unidades.\"\n",
    );

    let errors = load_errors(&root);
    let answer = errors
        .iter()
        .find(|e| e.kind == ErrorKind::AssessmentKey("answer".to_string()))
        .unwrap_or_else(|| panic!("{errors:#?}"));
    assert!(answer.path.ends_with("meta.toml"));
    assert_eq!(answer.line, Some(3));

    let hint = errors
        .iter()
        .find(|e| e.kind == ErrorKind::AssessmentKey("hint".to_string()))
        .unwrap_or_else(|| panic!("{errors:#?}"));
    assert!(hint.path.ends_with("pt.md"));
    assert_eq!(hint.line, Some(line_of(&pt, "hint = ")));
}

#[test]
fn bound_chapter_names_a_language_track() {
    let root = fresh_copy("bound_chapter_names_a_language_track");
    let meta = root.join(RTT).join("meta.toml");
    // Chapter 1 bound to Java is fine; chapter 2 bound to the core is not.
    edit(&meta, "index = 1\n", "index = 1\nbound = \"java\"\n");
    edit(&meta, "index = 2\n", "index = 2\nbound = \"core\"\n");

    // Book ch. 11 (tests): `assert_eq!` compares with `PartialEq` and prints
    // both sides with `Debug` when they differ.
    let tree = load(&root);
    let chapters = &tree.tracks[0].islands[0].masters[0].meta.chapters;
    assert_eq!(chapters[0].bound, Some(Track::Java));

    let report = check_tree(&root);
    assert_eq!(report.errors.len(), 1, "{:#?}", report.errors);
    assert!(
        report.errors[0].to_string().contains("chapter 2"),
        "{}",
        report.errors[0]
    );
}

#[test]
fn duplicate_slot_id() {
    let root = fresh_copy("duplicate_slot_id");
    let dir = root.join(RTT);
    edit(
        &dir.join("meta.toml"),
        "slot = \"c2-incident-1\"",
        "slot = \"c1-trap-1\"",
    );
    for lang in ["pt.md", "en.md"] {
        edit(
            &dir.join(lang),
            "{{quiz:c2-incident-1}}",
            "{{quiz:c1-trap-1}}",
        );
    }

    let report = check_tree(&root);
    assert!(
        report.errors.iter().any(|e| e.kind
            == ErrorKind::Duplicate {
                what: "slot",
                id: "c1-trap-1".to_string()
            }),
        "{:#?}",
        report.errors
    );
}

#[test]
fn ids_must_be_kebab() {
    let root = fresh_copy("ids_must_be_kebab");
    edit(
        &root.join(LOSS).join("meta.toml"),
        "id = \"packet-loss\"",
        "id = \"Packet_Loss\"",
    );
    edit(
        &root.join("core/networking/island.toml"),
        "id = \"networking\"",
        "id = \"Networking\"",
    );

    let errors = load_errors(&root);
    for file in ["meta.toml", "island.toml"] {
        let error = errors
            .iter()
            .find(|e| e.path.ends_with(file))
            .unwrap_or_else(|| panic!("no error for {file}: {errors:#?}"));
        assert!(error.to_string().contains("kebab-case"), "{error}");
        assert_eq!(error.line, Some(1));
    }
}

#[test]
fn errors_are_collected_with_line_numbers() {
    let root = fresh_copy("errors_are_collected_with_line_numbers");
    let meta = root.join(RTT).join("meta.toml");
    edit(&meta, "order = 1", "order = \"first\"");
    let en = root.join(LOSS).join("en.md");
    edit(
        &en,
        "## Retry.java\n\n",
        "## Retry.java\n\nThis paragraph does not belong here.\n\n",
    );

    let errors = load_errors(&root);
    assert_eq!(errors.len(), 2, "{errors:#?}");
    let meta_error = errors.iter().find(|e| e.path == meta).unwrap();
    assert_eq!(meta_error.line, Some(2));
    let en_error = errors.iter().find(|e| e.path == en).unwrap();
    assert_eq!(en_error.line, Some(line_of(&en, "This paragraph")));
}

#[test]
fn type_error_never_echoes_value() {
    let marker = "SECRET-QUESTION-TEXT-42";
    let root = fresh_copy("lesson_type_error_never_echoes_value");
    let meta = root.join(RTT).join("meta.toml");
    edit(&meta, "order = 1", &format!("order = \"{marker}\""));

    let errors = load_errors(&root);
    assert_eq!(errors.len(), 1, "{errors:#?}");
    let message = errors[0].to_string();
    assert_eq!(errors[0].path, meta);
    assert_eq!(errors[0].line, Some(line_of(&meta, marker)));
    assert!(message.contains("`order`"), "{message}");
    assert!(!message.contains(marker), "{message}");
}
