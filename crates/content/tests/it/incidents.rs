//! Tests of the incident catalog (`content/project/incidents/<id>/`, M4.5
//! Task 18) against the synthetic `fixtures/content` tree. Every text there
//! is invented.

use crate::common;
use std::fs;
use std::path::{Path, PathBuf};

use lambdaria_content::bundle::{self, StoredOutline};
use lambdaria_content::check::{self, Report};
use lambdaria_content::cross::QuizOnly;
use lambdaria_content::error::ErrorKind;
use lambdaria_content::incident::{ISSUE_LINK_BYTES, STORY_WORDS};
use lambdaria_content::lesson;
use lambdaria_shared::content::Lang;

fn fixture() -> PathBuf {
    common::fixtures().join("content")
}

/// A copy of the fixture in a fresh folder named after the test, and the
/// folder of its `slow-database` incident.
fn copy(name: &str) -> (PathBuf, PathBuf) {
    let root = common::fresh_dir(&format!("incidents-{name}"));
    common::copy_dir(&fixture(), &root);
    let incident = root.join("project/incidents/slow-database");
    (root, incident)
}

/// The one error of a check that must find exactly one, with its file.
fn only_error(root: &Path) -> (PathBuf, ErrorKind) {
    let Report { mut errors, .. } = check::run(root);
    assert_eq!(errors.len(), 1, "{errors:?}");
    let error = errors.remove(0);
    (error.path, error.kind)
}

// Book ch. 11 (tests): one test for the good file, then one small broken
// copy per rule.
#[test]
fn incident_file_parses() {
    let tree = lesson::load_tree(&fixture()).expect("the fixture loads");
    let ids: Vec<&str> = tree.incidents.iter().map(|i| i.meta.id.as_str()).collect();
    assert_eq!(ids, ["retry-storm", "slow-database"]);

    let slow = &tree.incidents[1];
    assert_eq!(slow.meta.needs_stage, 0);
    let en = &slow.texts[&Lang::En];
    assert_eq!(en.title, "Tickets & orders: the list takes 9 seconds");
    assert!(en.story.starts_with("It is 3 a.m."), "{}", en.story);
    assert!(en.story.ends_with("close this issue."), "{}", en.story);
    let pt = &slow.texts[&Lang::Pt];
    assert_eq!(pt.title, "Ingressos & pedidos: a lista leva 9 segundos");
    assert!(pt.story.contains("São 3 da manhã"), "{}", pt.story);
}

#[test]
fn a_tree_without_incidents_still_loads() {
    let (root, _) = copy("none");
    fs::remove_dir_all(root.join("project")).unwrap();
    assert!(check::run(&root).is_ok());
    let bundle = bundle::build(&root, None, None, QuizOnly::Error).unwrap();
    assert!(bundle.incidents.is_empty());

    // The stored document is then exactly the outline, as before
    // incidents existed, and such a document reads as no incidents.
    let stored = bundle.stored_outline(Lang::Pt).unwrap();
    let json = serde_json::to_value(&stored).unwrap();
    assert_eq!(json, serde_json::to_value(&stored.outline).unwrap());
    let old: StoredOutline = serde_json::from_value(json).unwrap();
    assert!(old.project_incidents.is_empty());
}

#[test]
fn each_language_stores_its_own_story() {
    let bundle = bundle::build(&fixture(), None, None, QuizOnly::Error).unwrap();
    let en = bundle.stored_outline(Lang::En).unwrap();
    let pt = bundle.stored_outline(Lang::Pt).unwrap();
    assert_eq!(en.project_incidents[1].id, "slow-database");
    assert_eq!(en.project_incidents[1].needs_stage, 0);
    assert!(en.project_incidents[1].title.starts_with("Tickets"));
    assert!(pt.project_incidents[1].title.starts_with("Ingressos"));

    let json = serde_json::to_string(&en).unwrap();
    assert!(
        !json.contains("Ingressos"),
        "only one language per document"
    );
    assert_eq!(serde_json::from_str::<StoredOutline>(&json).unwrap(), en);
}

#[test]
fn both_languages_are_required() {
    for name in ["pt.md", "en.md"] {
        let (root, incident) = copy("one-language");
        fs::remove_file(incident.join(name)).unwrap();
        let (path, kind) = only_error(&root);
        assert_eq!(path, incident);
        assert!(matches!(kind, ErrorKind::MissingFile(file) if file == name));
    }
}

#[test]
fn a_text_needs_a_title_and_a_story() {
    for text in ["No title here.\n", "# \n\nA story.\n", "# Only a title\n"] {
        let (root, incident) = copy("bad-text");
        fs::write(incident.join("en.md"), text).unwrap();
        let (path, kind) = only_error(&root);
        assert_eq!(path, incident.join("en.md"));
        assert!(matches!(kind, ErrorKind::Format(_)), "{kind:?}");
    }
}

#[test]
fn a_story_has_a_word_limit() {
    let (root, incident) = copy("long");
    let story = "word ".repeat(STORY_WORDS + 1);
    fs::write(incident.join("en.md"), format!("# Long\n\n{story}\n")).unwrap();
    let (_, kind) = only_error(&root);
    assert!(
        matches!(kind, ErrorKind::TooLong { words, .. } if words == STORY_WORDS + 1),
        "{kind:?}"
    );
}

/// The size of `slow-database`'s link without its title and story, for the
/// longest owner (39) and repository name (100). The marker after the story
/// is part of it. Counted by hand, not with `incident_issue_url`, so a check that measured another link would fail here.
const LINK_FRAME: usize = "https://github.com/".len()
    + 39
    + "/".len()
    + 100
    + "/issues/new?title=&body=".len()
    + "%0A%0A%3C%21--%20lambdaria-incident%3Aslow-database%20--%3E".len()
    + "&labels=lambdaria-incident%3Aslow-database".len();

/// Writes a text whose link has exactly `bytes` bytes. Plain letters take
/// one byte each, and the story is a single word.
fn write_link_of(bytes: usize, file: &Path) {
    let title = "Long";
    let story = "a".repeat(bytes - LINK_FRAME - title.len());
    fs::write(file, format!("# {title}\n\n{story}\n")).unwrap();
}

#[test]
fn a_link_of_exactly_the_limit_passes_and_one_byte_more_fails() {
    // Each language is measured on its own, and the error names its file.
    for name in ["pt.md", "en.md"] {
        let (root, incident) = copy("link-edge");
        let file = incident.join(name);
        write_link_of(ISSUE_LINK_BYTES, &file);
        let report = check::run(&root);
        assert!(report.is_ok(), "{:?}", report.errors);

        write_link_of(ISSUE_LINK_BYTES + 1, &file);
        let (path, kind) = only_error(&root);
        assert_eq!(path, file);
        assert_eq!(
            kind,
            ErrorKind::LinkTooLong {
                bytes: 8_001,
                limit: 8_000
            }
        );
        let message = kind.to_string();
        assert!(message.contains("8001 bytes (limit 8000)"), "{message}");
    }
}

#[test]
fn a_story_within_the_word_limit_can_pass_the_link_limit() {
    let (root, incident) = copy("link-story");
    // 400 words of code: few letters, many symbols of 3 bytes each.
    let story = "{&[x]}; ".repeat(STORY_WORDS);
    fs::write(incident.join("en.md"), format!("# Code\n\n{story}\n")).unwrap();
    let (path, kind) = only_error(&root);
    assert_eq!(path, incident.join("en.md"));
    assert!(matches!(kind, ErrorKind::LinkTooLong { .. }), "{kind:?}");
}

#[test]
fn a_title_alone_can_pass_the_link_limit() {
    let (root, incident) = copy("link-title");
    let title = "é".repeat(ISSUE_LINK_BYTES / 6);
    fs::write(incident.join("pt.md"), format!("# {title}\n\nCurta.\n")).unwrap();
    let (path, kind) = only_error(&root);
    assert_eq!(path, incident.join("pt.md"));
    assert!(matches!(kind, ErrorKind::LinkTooLong { .. }), "{kind:?}");
}

#[test]
fn the_folder_is_named_after_the_id() {
    let (root, incident) = copy("renamed");
    common::edit(
        &incident.join("meta.toml"),
        "\"slow-database\"",
        "\"slow-db\"",
    );
    let (path, kind) = only_error(&root);
    assert_eq!(path, incident.join("meta.toml"));
    assert!(matches!(kind, ErrorKind::Naming(_)), "{kind:?}");
}

#[test]
fn the_needed_stage_must_exist() {
    let (root, incident) = copy("stage-9");
    common::edit(
        &incident.join("meta.toml"),
        "needs_stage = 0",
        "needs_stage = 9",
    );
    let (path, kind) = only_error(&root);
    assert_eq!(path, incident.join("meta.toml"));
    assert!(matches!(kind, ErrorKind::Structure(_)), "{kind:?}");
}

#[test]
fn an_unknown_folder_in_project_is_an_error() {
    let (root, _) = copy("unknown-folder");
    fs::create_dir(root.join("project/incident")).unwrap();
    let (path, kind) = only_error(&root);
    assert_eq!(path, root.join("project/incident"));
    assert!(matches!(kind, ErrorKind::Naming(_)), "{kind:?}");
}
