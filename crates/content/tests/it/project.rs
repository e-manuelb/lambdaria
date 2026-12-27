//! Tests of the track project file (`content/<track>/project.toml`, M4.5
//! Task 4) against the synthetic `fixtures/rust-project` tree. Every text
//! there is invented.

use crate::common;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use lambdaria_content::bundle::{self, StoredOutline};
use lambdaria_content::check::{self, Report};
use lambdaria_content::cross::QuizOnly;
use lambdaria_content::error::{ErrorKind, ProjectProblem};
use lambdaria_content::lesson;
use lambdaria_content::project::{
    self, ProjectStage, STAGE_SUMMARY_CHARS, STAGE_TITLE_CHARS, TrackProject,
};
use lambdaria_shared::content::{IslandRef, Lang, Track};
use serde::Deserialize;

fn fixture() -> PathBuf {
    common::fixtures().join("rust-project")
}

/// A copy of the fixture in a fresh folder named after the test.
fn copy(name: &str) -> PathBuf {
    let root = common::fresh_dir(&format!("project-{name}"));
    common::copy_dir(&fixture(), &root);
    root
}

fn project_file(root: &Path) -> PathBuf {
    root.join("rust/project.toml")
}

/// The project problems of a report, in order.
fn problems(report: &Report) -> Vec<ProjectProblem> {
    report
        .errors
        .iter()
        .filter_map(|error| match &error.kind {
            ErrorKind::Project(problem) => Some(problem.clone()),
            _ => None,
        })
        .collect()
}

fn island(key: &str) -> IslandRef {
    IslandRef::try_from(key.to_string()).unwrap()
}

// Book ch. 11 (tests): each test below runs the real loader and checks on
// a copy of the fixture, edited the way a writer could get it wrong, and
// matches the exact typed problem instead of the message text.

#[test]
fn project_file_parses() {
    let report = check::run(&fixture());
    assert!(report.is_ok(), "{report}");

    let tree = lesson::load_tree(&fixture()).expect("fixture loads");
    let projects = project::projects(&tree);
    let rust = projects
        .get(&Track::Rust)
        .expect("the Rust track has a project");
    assert_eq!(rust.template, "lambdaria/lambdaria-project-rust");
    assert_eq!(rust.template_version, "v1");
    assert_eq!(rust.stages.len(), 9);
    assert_eq!(
        rust.stages[0],
        ProjectStage {
            n: 0,
            island: island("core/networking"),
            guide: "stages/0/README.md".to_string(),
            title: BTreeMap::from([
                (Lang::Pt, "Título 0".to_string()),
                (Lang::En, "Title 0".to_string()),
            ]),
            summary: BTreeMap::from([
                (Lang::Pt, "Resumo da etapa 0.".to_string()),
                (Lang::En, "Summary of stage 0.".to_string()),
            ]),
        }
    );
    // Sorted by stage number, 0 to 8.
    let numbers: Vec<u8> = rust.stages.iter().map(|stage| stage.n).collect();
    assert_eq!(numbers, (0..=8).collect::<Vec<u8>>());
    assert_eq!(rust.stages[8].island, island("rust/ownership"));
}

#[test]
fn missing_stage_is_an_error() {
    let root = copy("missing-stage");
    // Stage 8 is the file's last table: cut the file where it starts.
    let text = std::fs::read_to_string(project_file(&root)).unwrap();
    let (before, _) = text.split_once("[[stage]]\nn = 8\n").unwrap();
    std::fs::write(project_file(&root), before).unwrap();
    let report = check::run(&root);
    assert_eq!(problems(&report), vec![ProjectProblem::MissingStage(8)]);
    // The error names the project file.
    assert!(
        report
            .errors
            .iter()
            .any(|error| error.path == project_file(&root)),
        "{report}"
    );
}

#[test]
fn duplicate_and_out_of_range_stages_are_errors() {
    let root = copy("duplicate-stage");
    common::edit(&project_file(&root), "n = 8", "n = 7");
    assert_eq!(
        problems(&check::run(&root)),
        vec![
            ProjectProblem::DuplicateStage(7),
            ProjectProblem::MissingStage(8)
        ]
    );

    let root = copy("out-of-range-stage");
    common::edit(&project_file(&root), "n = 8", "n = 9");
    assert_eq!(
        problems(&check::run(&root)),
        vec![
            ProjectProblem::StageOutOfRange(9),
            ProjectProblem::MissingStage(8)
        ]
    );
}

#[test]
fn unknown_island_is_an_error() {
    let root = copy("unknown-island");
    common::edit(
        &project_file(&root),
        "island = \"core/networking\"",
        "island = \"core/databases\"",
    );
    assert_eq!(
        problems(&check::run(&root)),
        vec![ProjectProblem::UnknownIsland("core/databases".to_string())]
    );

    // A key that is not `<track>/<island>` at all is unknown too.
    let root = copy("malformed-island");
    common::edit(
        &project_file(&root),
        "island = \"core/networking\"",
        "island = \"networking\"",
    );
    assert_eq!(
        problems(&check::run(&root)),
        vec![ProjectProblem::UnknownIsland("networking".to_string())]
    );
}

#[test]
fn island_of_another_track_is_an_error() {
    // The Rust project may follow core and Rust islands only. Moving the
    // fixture's Rust island into a new Go track keeps it in the tree, but
    // under another track; the Rust track keeps its files and project.
    let root = copy("other-track");
    let (rust, go) = (root.join("rust"), root.join("go"));
    std::fs::create_dir_all(&go).unwrap();
    std::fs::rename(rust.join("ownership"), go.join("ownership")).unwrap();
    std::fs::write(go.join("track.toml"), "id = \"go\"\n").unwrap();
    std::fs::copy(rust.join("pt.toml"), go.join("pt.toml")).unwrap();
    let project = project_file(&root);
    let text = std::fs::read_to_string(&project).unwrap();
    std::fs::write(&project, text.replace("rust/ownership", "go/ownership")).unwrap();

    let found = problems(&check::run(&root));
    assert_eq!(found.len(), 8, "{found:?}");
    assert!(
        found
            .iter()
            .all(|p| *p == ProjectProblem::IslandOfOtherTrack("go/ownership".to_string())),
        "{found:?}"
    );
}

#[test]
fn template_must_match_track() {
    let root = copy("template");
    common::edit(
        &project_file(&root),
        "lambdaria/lambdaria-project-rust",
        "lambdaria/lambdaria-project-go",
    );
    assert_eq!(
        problems(&check::run(&root)),
        vec![ProjectProblem::WrongTemplate {
            expected: "lambdaria/lambdaria-project-rust".to_string(),
        }]
    );
}

#[test]
fn template_version_must_be_v_and_digits() {
    for (i, bad) in ["", "1", "vx", "v", "V1", "v1.0", " v1"].iter().enumerate() {
        let root = copy(&format!("version-bad-{i}"));
        common::edit(
            &project_file(&root),
            "template_version = \"v1\"",
            &format!("template_version = \"{bad}\""),
        );
        assert_eq!(
            problems(&check::run(&root)),
            vec![ProjectProblem::BadTemplateVersion {
                track: Track::Rust,
                value: bad.to_string(),
            }],
            "{bad:?}"
        );
    }
    let root = copy("version-v12");
    common::edit(
        &project_file(&root),
        "template_version = \"v1\"",
        "template_version = \"v12\"",
    );
    let report = check::run(&root);
    assert!(report.is_ok(), "{report}");
}

#[test]
fn guide_must_be_relative() {
    for (name, guide) in [
        ("absolute", "/etc/stages/0/README.md"),
        ("parent", "stages/../../secret.md"),
        ("url", "https://example.com/stages/0/README.md"),
        ("empty", ""),
    ] {
        let root = copy(&format!("guide-{name}"));
        common::edit(
            &project_file(&root),
            "guide = \"stages/0/README.md\"",
            &format!("guide = \"{guide}\""),
        );
        assert_eq!(
            problems(&check::run(&root)),
            vec![ProjectProblem::GuideNotRelative { stage: 0 }],
            "{name}"
        );
    }
}

#[test]
fn unknown_key_in_project_file_is_an_error() {
    let root = copy("unknown-key");
    common::edit(
        &project_file(&root),
        "template_version = \"v1\"",
        "template_version = \"v1\"\nbranch = \"main\"",
    );
    let report = check::run(&root);
    assert!(!report.is_ok());
    assert!(
        report
            .errors
            .iter()
            .any(|error| error.path == project_file(&root)
                && matches!(error.kind, ErrorKind::Toml(_))),
        "{report}"
    );
}

#[test]
fn bundle_carries_project() {
    let bundle = bundle::build(&fixture(), None, None, QuizOnly::Error).expect("fixture builds");
    let rust = bundle.projects.get(&Track::Rust).expect("the project part");
    assert_eq!(rust.template, "lambdaria/lambdaria-project-rust");
    assert_eq!(rust.stages.len(), 9);
    assert!(!bundle.projects.contains_key(&Track::Core));

    // The stored outline document carries the projects next to the
    // outline, and reads back the same.
    let stored = bundle
        .stored_outline(Lang::Pt)
        .expect("a Portuguese outline");
    let json = serde_json::to_string(&stored).unwrap();
    let back: StoredOutline = serde_json::from_str(&json).unwrap();
    assert_eq!(back, stored);
    assert_eq!(back.projects.get(&Track::Rust), Some(rust));
}

#[test]
fn track_without_project_has_none() {
    let bundle = bundle::build(
        &common::fixtures().join("content"),
        None,
        None,
        QuizOnly::Error,
    )
    .expect("content fixture builds");
    assert!(bundle.projects.is_empty());

    // Without projects the stored outline is exactly the outline: no
    // `projects` key, so the document is what it was before (ADR 029).
    // (This fixture has on-call incidents, which `incidents.rs` tests.)
    let mut stored = bundle.stored_outline(Lang::Pt).unwrap();
    stored.project_incidents.clear();
    let json = serde_json::to_value(&stored).unwrap();
    assert_eq!(json, serde_json::to_value(&stored.outline).unwrap());

    // And an outline stored before this field existed reads as no project.
    let old: StoredOutline = serde_json::from_value(json).unwrap();
    assert!(old.projects.is_empty());
}

#[test]
fn project_type_round_trips_json() {
    let tree = lesson::load_tree(&fixture()).unwrap();
    let rust: TrackProject = project::projects(&tree).remove(&Track::Rust).unwrap();
    let json = serde_json::to_string(&rust).unwrap();
    assert_eq!(serde_json::from_str::<TrackProject>(&json).unwrap(), rust);
}

// ---------------------------------------------------------------------------
// The stages' titles and summaries (M4.6 Task 18)
// ---------------------------------------------------------------------------

fn missing(stage: u8, field: &'static str, lang: Lang) -> ProjectProblem {
    ProjectProblem::StageTextMissing { stage, field, lang }
}

#[test]
fn a_stage_text_missing_in_one_language_is_an_error() {
    for (line, problem) in [
        ("pt = \"Título 3\"\n", missing(3, "title", Lang::Pt)),
        ("en = \"Title 3\"\n", missing(3, "title", Lang::En)),
        (
            "pt = \"Resumo da etapa 3.\"\n",
            missing(3, "summary", Lang::Pt),
        ),
        (
            "en = \"Summary of stage 3.\"\n",
            missing(3, "summary", Lang::En),
        ),
    ] {
        let root = copy("stage-text-missing");
        common::edit(&project_file(&root), line, "");
        let report = check::run(&root);
        assert_eq!(problems(&report), [problem], "{line}");
        assert_eq!(report.errors.len(), 1, "{report}");
    }
}

#[test]
fn a_stage_without_text_tables_is_a_project_problem() {
    let root = copy("stage-no-texts");
    common::edit(
        &project_file(&root),
        "[stage.title]\npt = \"Título 3\"\nen = \"Title 3\"\n\n\
         [stage.summary]\npt = \"Resumo da etapa 3.\"\nen = \"Summary of stage 3.\"\n",
        "",
    );
    let report = check::run(&root);
    assert_eq!(
        problems(&report),
        [
            missing(3, "title", Lang::Pt),
            missing(3, "title", Lang::En),
            missing(3, "summary", Lang::Pt),
            missing(3, "summary", Lang::En),
        ]
    );
    let text = report.to_string();
    assert!(
        text.contains("project: stage 3: the title in `pt` is missing or has no letter or digit"),
        "{text}"
    );
}

#[test]
fn a_stage_text_with_no_letter_or_digit_is_an_error() {
    for blank in [
        "",
        "   ",
        "\\t",
        "\\n",
        "\u{a0}",
        // Characters that nobody sees, and that Unicode does not call space.
        "\u{200b}",
        "\u{2060}",
        "\u{feff}",
        "\u{2800}",
        "\u{200c}",
        "\u{200d}",
        "\u{200e}",
        "\u{200f}",
        "\u{ad}",
        // The Hangul fillers, which Unicode calls letters.
        "\u{115f}",
        "\u{1160}",
        "\u{3164}",
        "\u{ffa0}",
        " \u{200b}\u{2800}\u{3164} ",
        // Signs alone say nothing either.
        "-",
        "...",
    ] {
        let root = copy("stage-text-blank");
        common::edit(
            &project_file(&root),
            "\"Título 0\"",
            &format!("\"{blank}\""),
        );
        common::edit(
            &project_file(&root),
            "\"Summary of stage 0.\"",
            &format!("\"{blank}\""),
        );
        assert_eq!(
            problems(&check::run(&root)),
            [
                missing(0, "title", Lang::Pt),
                missing(0, "summary", Lang::En)
            ],
            "{blank:?}"
        );
    }
}

#[test]
fn a_stage_text_with_a_letter_or_a_digit_passes() {
    for title in [
        "Páginas e repetições seguras",
        "Pages and safe retries",
        "É",
        "2",
        "C++",
    ] {
        let root = copy("stage-text-readable");
        common::edit(&project_file(&root), "Título 0", title);
        let report = check::run(&root);
        assert!(report.is_ok(), "{title}: {report}");
    }
}

#[test]
fn a_stage_text_has_a_limit_in_characters() {
    // Accented letters take two bytes each: the limit counts characters.
    for (field, old, limit) in [
        ("title", "Título 5", STAGE_TITLE_CHARS),
        ("summary", "Resumo da etapa 5.", STAGE_SUMMARY_CHARS),
    ] {
        let root = copy(&format!("stage-{field}-at-limit"));
        common::edit(&project_file(&root), old, &"ã".repeat(limit));
        let report = check::run(&root);
        assert!(report.is_ok(), "{report}");

        let root = copy(&format!("stage-{field}-too-long"));
        common::edit(&project_file(&root), old, &"ã".repeat(limit + 1));
        assert_eq!(
            problems(&check::run(&root)),
            [ProjectProblem::StageTextTooLong {
                stage: 5,
                field,
                lang: Lang::Pt,
                chars: limit + 1,
                limit,
            }]
        );
    }
}

#[test]
fn a_stage_text_is_one_line() {
    // TOML escapes. The last six are a tab, a vertical tab, a form feed, and
    // Unicode's next line, line separator and paragraph separator.
    for line_break in [
        "\\n", "\\r", "\\t", "\\u000B", "\\f", "\\u0085", "\\u2028", "\\u2029",
    ] {
        let root = copy("stage-text-lines");
        common::edit(
            &project_file(&root),
            "Title 2",
            &format!("Title{line_break}2"),
        );
        assert_eq!(
            problems(&check::run(&root)),
            [ProjectProblem::StageTextLineBreak {
                stage: 2,
                field: "title",
                lang: Lang::En,
            }]
        );
    }
}

#[test]
fn every_project_problem_is_reported_together() {
    let root = copy("stage-many-problems");
    let file = project_file(&root);
    common::edit(&file, "\"v1\"", "\"1\"");
    common::edit(&file, "pt = \"Título 1\"\n", "");
    common::edit(&file, "Summary of stage 1.", &"x".repeat(200));
    common::edit(&file, "stages/4/README.md", "/4.md");
    common::edit(&file, "Title 7", " ");
    assert_eq!(
        problems(&check::run(&root)),
        [
            ProjectProblem::BadTemplateVersion {
                track: Track::Rust,
                value: "1".to_string(),
            },
            missing(1, "title", Lang::Pt),
            ProjectProblem::StageTextTooLong {
                stage: 1,
                field: "summary",
                lang: Lang::En,
                chars: 200,
                limit: STAGE_SUMMARY_CHARS,
            },
            ProjectProblem::GuideNotRelative { stage: 4 },
            missing(7, "title", Lang::En),
        ]
    );
}

/// The project of the real `content/` tree, not a fixture.
#[test]
fn the_real_rust_project_names_its_nine_stages() {
    let content = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content");
    let tree = lesson::load_tree(&content).expect("the content loads");
    let rust = project::projects(&tree)
        .remove(&Track::Rust)
        .expect("content/rust/project.toml is valid");
    assert_eq!(rust.stages.len(), 9);
    assert_eq!(rust.stages[3].title[&Lang::En], "A real database");
    assert_eq!(
        rust.stages[3].title[&Lang::Pt],
        "Um banco de dados de verdade"
    );
}

/// `ProjectStage` as the servers before the texts knew it.
#[derive(Debug, PartialEq, Deserialize)]
struct OldProjectStage {
    n: u8,
    island: IslandRef,
    guide: String,
}

/// The document in the database may be older or newer than the server that
/// reads it (before the import, or after a rollback): both must read.
#[test]
fn a_stored_stage_reads_across_versions() {
    let old = r#"{"n":3,"island":"core/data","guide":"stages/3/README.md"}"#;
    let mut stage: ProjectStage = serde_json::from_str(old).unwrap();
    assert!(stage.title.is_empty() && stage.summary.is_empty());
    assert_eq!(serde_json::to_string(&stage).unwrap(), old);

    stage.title = BTreeMap::from([(Lang::Pt, "Dados".to_string())]);
    stage.summary = BTreeMap::from([(Lang::En, "Move the data.".to_string())]);
    let new = serde_json::to_string(&stage).unwrap();
    assert!(new.contains(r#""title":{"pt":"Dados"}"#), "{new}");
    assert_eq!(
        serde_json::from_str::<OldProjectStage>(&new).unwrap(),
        serde_json::from_str::<OldProjectStage>(old).unwrap()
    );
}
