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
use lambdaria_content::incident::{ISSUE_LINK_BYTES, IncidentStory, STORY_WORDS, SUMMARY_CHARS};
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
    assert_eq!(
        slow.meta.summary[&Lang::En],
        "The list of tickets is slow & getting slower."
    );
    assert_eq!(
        slow.meta.summary[&Lang::Pt],
        "A lista de ingressos está lenta & piorando."
    );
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
    let summary = |stored: &StoredOutline| stored.project_incidents[1].summary.clone();
    assert_eq!(
        summary(&en).as_deref(),
        Some("The list of tickets is slow & getting slower.")
    );
    assert_eq!(
        summary(&pt).as_deref(),
        Some("A lista de ingressos está lenta & piorando.")
    );

    let json = serde_json::to_string(&en).unwrap();
    assert!(
        !json.contains("Ingressos"),
        "only one language per document"
    );
    assert_eq!(serde_json::from_str::<StoredOutline>(&json).unwrap(), en);
}

/// The server reads the stored document of the version it finds, which can
/// be older than the summaries.
#[test]
fn a_story_stored_without_a_summary_still_reads() {
    let old = r#"{"id":"slow-db","needs_stage":3,"title":"Slow","story":"It is."}"#;
    let story: IncidentStory = serde_json::from_str(old).unwrap();
    assert_eq!(story.summary, None);
    assert_eq!(serde_json::to_string(&story).unwrap(), old);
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

/// Replaces the `[summary]` table of the incident in `dir` with `table`.
fn write_summary(dir: &Path, table: &str) {
    let file = dir.join("meta.toml");
    let source = fs::read_to_string(&file).unwrap();
    // The first replacement may have left no table to cut at.
    let rest = source.split("[summary]").next().unwrap();
    fs::write(&file, format!("{rest}{table}")).unwrap();
}

/// Every error of a check, which must all be in `file`.
fn kinds_in(root: &Path, file: &Path) -> Vec<ErrorKind> {
    let errors = check::run(root).errors;
    assert!(errors.iter().all(|e| e.path == file), "{errors:?}");
    errors.into_iter().map(|e| e.kind).collect()
}

#[test]
fn a_missing_or_blank_summary_is_refused_in_each_language() {
    let (root, incident) = copy("summary-missing");
    let file = incident.join("meta.toml");
    let missing = |lang| ErrorKind::SummaryMissing { lang };
    // No table, an empty one, and blank texts: one run names both.
    for table in ["", "[summary]\n", "[summary]\npt = \"\"\nen = \" \\t\"\n"] {
        write_summary(&incident, table);
        assert_eq!(
            kinds_in(&root, &file),
            [missing(Lang::Pt), missing(Lang::En)],
            "{table:?}"
        );
    }
    for (table, lang) in [
        ("[summary]\nen = \"Slow.\"\n", Lang::Pt),
        ("[summary]\npt = \"Lento.\"\n", Lang::En),
    ] {
        write_summary(&incident, table);
        assert_eq!(kinds_in(&root, &file), [missing(lang)]);
    }
    let message = missing(Lang::En).to_string();
    assert!(message.contains("`en`"), "{message}");
}

#[test]
fn a_summary_is_one_line() {
    let (root, incident) = copy("summary-lines");
    let file = incident.join("meta.toml");
    for text in ["Slow.\\nVery.", "Slow.\\r\\nVery.", "Slow.\\n"] {
        write_summary(
            &incident,
            &format!("[summary]\npt = \"Lento.\"\nen = \"{text}\"\n"),
        );
        assert_eq!(
            kinds_in(&root, &file),
            [ErrorKind::SummaryLineBreak { lang: Lang::En }],
            "{text:?}"
        );
    }
}

/// Every character that starts a new line somewhere, not only `\n` and `\r`.
#[test]
fn unicode_line_breaks_also_break_a_summary() {
    let (root, incident) = copy("summary-unicode-lines");
    let file = incident.join("meta.toml");
    // TOML escapes for U+2028, U+2029, U+0085, VT and FF.
    for escape in ["\\u2028", "\\u2029", "\\u0085", "\\u000B", "\\u000C"] {
        write_summary(
            &incident,
            &format!("[summary]\npt = \"Lento.\"\nen = \"Slow.{escape}Very.\"\n"),
        );
        assert_eq!(
            kinds_in(&root, &file),
            [ErrorKind::SummaryLineBreak { lang: Lang::En }],
            "{escape}"
        );
    }
}

#[test]
fn a_summary_has_a_limit_in_characters() {
    assert_eq!(SUMMARY_CHARS, 120);
    let (root, incident) = copy("summary-long");
    let file = incident.join("meta.toml");
    // `é` takes two bytes: 120 of them are 240 bytes and still fit.
    let write = |chars: usize| {
        let text = "é".repeat(chars);
        write_summary(
            &incident,
            &format!("[summary]\npt = \"{text}\"\nen = \"{text}\"\n"),
        );
    };
    write(120);
    assert_eq!(kinds_in(&root, &file), []);

    write(121);
    let long = |lang| ErrorKind::SummaryTooLong {
        lang,
        chars: 121,
        limit: 120,
    };
    assert_eq!(kinds_in(&root, &file), [long(Lang::Pt), long(Lang::En)]);
    let message = long(Lang::Pt).to_string();
    assert!(message.contains("`pt`"), "{message}");
    assert!(message.contains("121 characters (limit 120)"), "{message}");
}

/// A folder that does not load whole still has its summary checked, so the
/// writer sees everything in one run.
#[test]
fn a_bad_summary_is_reported_next_to_a_missing_file() {
    let (root, incident) = copy("summary-and-file");
    fs::remove_file(incident.join("en.md")).unwrap();
    write_summary(&incident, "[summary]\npt = \"Lento.\"\n");
    let kinds: Vec<ErrorKind> = check::run(&root)
        .errors
        .into_iter()
        .map(|e| e.kind)
        .collect();
    assert_eq!(
        kinds,
        [
            ErrorKind::MissingFile("en.md"),
            ErrorKind::SummaryMissing { lang: Lang::En }
        ]
    );
}

/// A folder with a load error does not hide the problems of the others, be
/// it read before them or after them (folders are read by name).
#[test]
fn a_broken_folder_does_not_hide_the_other_folders() {
    for (broken, other) in [
        ("retry-storm", "slow-database"),
        ("slow-database", "retry-storm"),
    ] {
        let (root, _) = copy("broken-neighbour");
        let dir = root.join("project/incidents");
        fs::remove_file(dir.join(broken).join("en.md")).unwrap();
        write_summary(&dir.join(other), "[summary]\npt = \"Lento.\"\n");
        let found: Vec<(PathBuf, ErrorKind)> = check::run(&root)
            .errors
            .into_iter()
            .map(|e| (e.path, e.kind))
            .collect();
        // The whole list, so a problem reported twice fails too.
        assert_eq!(
            found,
            [
                (dir.join(broken), ErrorKind::MissingFile("en.md")),
                (
                    dir.join(other).join("meta.toml"),
                    ErrorKind::SummaryMissing { lang: Lang::En }
                ),
            ],
            "broken: {broken}"
        );
    }
}

#[test]
fn a_title_is_one_line() {
    for (name, lang) in [("pt.md", Lang::Pt), ("en.md", Lang::En)] {
        // CR, VT, FF, NEL, U+2028 and U+2029, inside the title.
        for mark in ['\r', '\u{b}', '\u{c}', '\u{85}', '\u{2028}', '\u{2029}'] {
            let (root, incident) = copy("title-lines");
            let file = incident.join(name);
            fs::write(&file, format!("# Slow{mark}list\n\nA story.\n")).unwrap();
            assert_eq!(
                kinds_in(&root, &file),
                [ErrorKind::TitleLineBreak { lang }],
                "{mark:?}"
            );
        }
    }
}

#[test]
fn a_line_break_at_an_end_of_a_title_is_refused() {
    let (root, incident) = copy("title-ends");
    let file = incident.join("en.md");
    for mark in ['\r', '\u{b}', '\u{c}', '\u{85}', '\u{2028}', '\u{2029}'] {
        // The space keeps a CR at the end apart from a CRLF line ending.
        for title in [format!("{mark}Slow list"), format!("Slow list{mark} ")] {
            fs::write(&file, format!("# {title}\n\nA story.\n")).unwrap();
            assert_eq!(
                kinds_in(&root, &file),
                [ErrorKind::TitleLineBreak { lang: Lang::En }],
                "{title:?}"
            );
        }
    }
    // Nothing but a line break is no title at all.
    fs::write(&file, "# \u{b}\n\nA story.\n").unwrap();
    let kinds = kinds_in(&root, &file);
    assert!(matches!(kinds[..], [ErrorKind::Format(_)]), "{kinds:?}");
}

#[test]
fn a_crlf_file_is_accepted() {
    let (root, incident) = copy("crlf");
    fs::write(incident.join("en.md"), "# Slow list\r\n\r\nA story.\r\n").unwrap();
    let report = check::run(&root);
    assert!(report.is_ok(), "{:?}", report.errors);
    let tree = lesson::load_tree(&root).unwrap();
    assert_eq!(tree.incidents[1].texts[&Lang::En].title, "Slow list");
}

#[cfg(unix)]
#[test]
fn an_unsearchable_project_folder_is_an_error() {
    use std::os::unix::fs::PermissionsExt;

    for folder in ["project", "project/incidents"] {
        // Without search permission, then without any.
        for mode in [0o600, 0o000] {
            let (root, _) = copy("unsearchable");
            let dir = root.join(folder);
            let set_mode = |mode| {
                fs::set_permissions(&dir, fs::Permissions::from_mode(mode)).unwrap();
            };
            set_mode(mode);
            // Root searches everything: there is nothing to test then.
            let as_root = dir.join(".").try_exists().is_ok();
            let errors = check::run(&root).errors;
            set_mode(0o755);
            if as_root {
                return;
            }
            assert_eq!(errors.len(), 1, "{folder} {mode:o}: {errors:?}");
            assert_eq!(errors[0].path, dir);
            assert!(matches!(errors[0].kind, ErrorKind::Io(_)), "{errors:?}");
        }
    }
}

#[cfg(unix)]
#[test]
fn a_broken_symlink_in_place_of_an_incident_is_an_error() {
    use std::os::unix::fs::symlink;

    let (root, _) = copy("broken-link");
    let dir = root.join("project/incidents");
    symlink("nowhere", dir.join("gone")).unwrap();
    // A hidden one, such as an editor's lock file, is skipped as before.
    symlink("nowhere", dir.join(".lock")).unwrap();
    let (path, kind) = only_error(&root);
    assert_eq!(path, dir.join("gone"));
    assert!(matches!(kind, ErrorKind::Io(_)), "{kind:?}");
}

/// Replaces the folder `dir` with a regular file and checks that this is the
/// one error.
fn assert_file_is_refused(root: &Path, dir: &Path) {
    fs::remove_dir_all(dir).unwrap();
    fs::write(dir, "not a folder\n").unwrap();
    let (path, kind) = only_error(root);
    assert_eq!(path, dir);
    assert!(matches!(kind, ErrorKind::Naming(_)), "{kind:?}");
}

#[test]
fn a_file_in_place_of_project_is_an_error() {
    let (root, _) = copy("file-project");
    assert_file_is_refused(&root, &root.join("project"));
}

#[test]
fn a_file_in_place_of_incidents_is_an_error() {
    let (root, _) = copy("file-incidents");
    assert_file_is_refused(&root, &root.join("project/incidents"));
}

#[test]
fn a_file_in_place_of_an_incident_is_an_error() {
    let (root, incident) = copy("file-incident");
    assert_file_is_refused(&root, &incident);
}

#[test]
fn hidden_and_stray_files_outside_project_are_accepted() {
    let (root, _) = copy("stray-files");
    for file in [
        ".DS_Store",
        "notes.txt",
        "project/.DS_Store",
        "project/incidents/.DS_Store",
    ] {
        fs::write(root.join(file), "stray\n").unwrap();
    }
    let report = check::run(&root);
    assert!(report.is_ok(), "{:?}", report.errors);
}

/// A load error outside `project/` does not hide the incidents' problems.
#[test]
fn a_broken_tree_still_reports_the_incidents() {
    let (root, incident) = copy("broken-elsewhere");
    fs::create_dir(root.join("cobol")).unwrap();
    write_summary(&incident, "[summary]\npt = \"Lento.\"\n");
    let found: Vec<(PathBuf, ErrorKind)> = check::run(&root)
        .errors
        .into_iter()
        .map(|e| (e.path, e.kind))
        .collect();
    assert_eq!(found.len(), 2, "{found:?}");
    assert_eq!(found[0].0, root.join("cobol"));
    assert!(matches!(found[0].1, ErrorKind::Naming(_)), "{found:?}");
    assert_eq!(
        found[1],
        (
            incident.join("meta.toml"),
            ErrorKind::SummaryMissing { lang: Lang::En }
        )
    );
}

// Book ch. 11 (conditional compilation): permission bits are a Unix thing.
#[cfg(unix)]
#[test]
fn an_unreadable_folder_is_one_error() {
    use std::os::unix::fs::PermissionsExt;

    // No permission, listing without looking names up, and the reverse.
    for mode in [0o000, 0o600, 0o300] {
        let (root, incident) = copy("unreadable");
        let set_mode = |mode| {
            fs::set_permissions(&incident, fs::Permissions::from_mode(mode)).unwrap();
        };
        set_mode(mode);
        // Root reads everything: there is nothing to test then.
        let as_root =
            fs::read_dir(&incident).is_ok() && fs::read(incident.join("meta.toml")).is_ok();
        let errors = check::run(&root).errors;
        // Restored before the asserts, so a failure leaves a removable folder.
        set_mode(0o755);
        if as_root {
            return;
        }
        assert_eq!(errors.len(), 1, "{errors:?}");
        assert_eq!(errors[0].path, incident);
        assert!(matches!(errors[0].kind, ErrorKind::Io(_)), "{errors:?}");
    }
}

/// The game's own incidents, not the invented ones.
#[test]
fn the_real_incidents_have_their_summaries() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content");
    let report = check::run(&root);
    assert!(report.is_ok(), "{:?}", report.errors);
    let tree = lesson::load_tree(&root).unwrap();
    let ids: Vec<&str> = tree.incidents.iter().map(|i| i.meta.id.as_str()).collect();
    assert_eq!(
        ids,
        [
            "duplicate-events",
            "pool-exhaustion",
            "retry-storm",
            "slow-database",
            "unbounded-query"
        ]
    );
    for incident in &tree.incidents {
        assert_eq!(incident.meta.summary.len(), 2, "{}", incident.meta.id);
    }
}
