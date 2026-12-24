//! Tests of the gap checks (`gaps.rs`, ADR 017): "only ask what was taught
//! before". They edit copies of the synthetic fixtures in `tests/fixtures`;
//! every term below is invented, nothing comes from the Atlas (ADR 004).

use std::fs;
use std::path::PathBuf;

use crate::common;
use crate::common::{copy_dir, edit, fresh_dir};
use lambdaria_content::atlas::ids::IdMap;
use lambdaria_content::atlas::layout::Layout;
use lambdaria_content::atlas::snapshot::Snapshot;
use lambdaria_content::baseline::GAPS_BASELINE;
use lambdaria_content::cross;
use lambdaria_content::error::ErrorKind;
use lambdaria_content::gaps::{self, Gap, GapCheck};
use lambdaria_content::{atlas, lesson, quiz};
use lambdaria_shared::content::{Lang, Track};

const RTT: &str = "core/networking/01-round-trip-time";
const LOSS: &str = "core/networking/02-packet-loss";
const TALK: &str = "core/career/01-tech-talk";

struct Trees {
    content: PathBuf,
    quiz: PathBuf,
}

/// Fresh copies of both fixtures, in a folder named after the test.
fn fresh_trees(name: &str) -> Trees {
    let root = fresh_dir(name);
    let trees = Trees {
        content: root.join("content"),
        quiz: root.join("quiz"),
    };
    copy_dir(&common::fixtures().join("content"), &trees.content);
    copy_dir(&common::fixtures().join("quiz"), &trees.quiz);
    trees
}

/// Every gap of both trees, as `(master, lang, check, id, term)`.
fn gaps_of(trees: &Trees) -> Vec<(String, Lang, GapCheck, String, String)> {
    let content =
        lesson::load_tree(&trees.content).unwrap_or_else(|errors| panic!("content: {errors:#?}"));
    let quiz = quiz::load_tree(&trees.quiz).unwrap_or_else(|errors| panic!("quiz: {errors:#?}"));
    gaps::find(&content, &quiz)
        .into_iter()
        .map(|gap: Gap| (gap.master, gap.lang, gap.check, gap.id, gap.term))
        .collect()
}

fn gap(
    master: &str,
    check: GapCheck,
    id: &str,
    term: &str,
) -> (String, Lang, GapCheck, String, String) {
    (
        master.to_string(),
        Lang::Pt,
        check,
        id.to_string(),
        term.to_string(),
    )
}

/// The PT `why` of the first round-trip question, with `term` in it.
fn rtt_why_with(trees: &Trees, term: &str) {
    edit(
        &trees.quiz.join(RTT).join("pt.toml"),
        "why = \"A ida e volta cobre os dois sentidos, do envio até a resposta.\"",
        &format!("why = \"A ida e volta cobre os dois sentidos; veja `{term}`.\""),
    );
}

// Book ch. 11 (tests): each `#[test]` function runs on its own; a failed
// `assert!` or `assert_eq!` fails only that test, with both values printed.
#[test]
fn term_not_taught_is_reported() {
    let trees = fresh_trees("gaps_term_not_taught_is_reported");
    // The fixtures teach nothing that their questions do not, so the only
    // gaps are the invented term, once for each check.
    assert_eq!(gaps_of(&trees), vec![]);
    rtt_why_with(&trees, "FooBarWidget");

    assert_eq!(
        gaps_of(&trees),
        vec![
            gap(RTT, GapCheck::Lessons, "c1-q1", "FooBarWidget"),
            gap(RTT, GapCheck::Questions, "c1-q1", "FooBarWidget"),
        ]
    );

    // `check-quiz` fails on it, pointing at the question's table and naming
    // the question and the term, never the question text.
    let report = cross::run(&trees.content, &trees.quiz);
    let pt = trees.quiz.join(RTT).join("pt.toml");
    let line = common::line_of(&pt, "[questions.c1-q1]");
    let found: Vec<(PathBuf, Option<usize>, ErrorKind)> = report
        .errors
        .iter()
        .map(|error| (error.path.clone(), error.line, error.kind.clone()))
        .collect();
    let expected = |check| {
        (
            pt.clone(),
            Some(line),
            ErrorKind::Gap {
                check,
                track: Track::Java,
                id: "c1-q1".to_string(),
                term: "FooBarWidget".to_string(),
            },
        )
    };
    assert_eq!(
        found,
        vec![expected(GapCheck::Lessons), expected(GapCheck::Questions)]
    );
    let message = report.errors[0].to_string();
    assert!(message.contains("`c1-q1`"), "{message}");
    assert!(message.contains("`FooBarWidget`"), "{message}");
}

#[test]
fn term_taught_earlier_in_master_is_ok() {
    let trees = fresh_trees("gaps_term_taught_earlier_in_master_is_ok");
    // `respostaEm` is in chapter 1's example code, so chapter 2 may use it.
    edit(
        &trees.quiz.join(RTT).join("pt.toml"),
        "why = \"Ele limita a espera e avisa.\"",
        "why = \"Ele limita a espera, como `respostaEm` mostrou.\"",
    );
    assert_eq!(gaps_of(&trees), vec![]);

    // The other way round fails: a term that only chapter 2 teaches is not
    // taught yet in chapter 1.
    edit(
        &trees.content.join(RTT).join("pt.md"),
        "- Um timeout transforma uma resposta lenta em um erro claro.",
        "- Um timeout transforma uma `SlowReply` em um erro claro.",
    );
    rtt_why_with(&trees, "SlowReply");
    assert_eq!(
        gaps_of(&trees),
        vec![
            gap(RTT, GapCheck::Lessons, "c1-q1", "SlowReply"),
            gap(RTT, GapCheck::Questions, "c1-q1", "SlowReply"),
        ]
    );
}

#[test]
fn term_from_prerequisite_is_ok() {
    let trees = fresh_trees("gaps_term_from_prerequisite_is_ok");
    // `enviadoEm` is taught only by the round-trip master, which the
    // packet-loss chapter declares as a prerequisite in its `meta.toml`.
    edit(
        &trees.quiz.join(LOSS).join("pt.toml"),
        "why = \"Uma espera crescente dá espaço para a rede se recuperar.\"",
        "why = \"Uma espera crescente, contada desde `enviadoEm`, ajuda.\"",
    );
    assert_eq!(gaps_of(&trees), vec![]);

    // Without the prerequisite, each master teaches only its own text, as
    // in the Atlas.
    edit(
        &trees.content.join(LOSS).join("meta.toml"),
        "prerequisites = [\"round-trip-time\"]\n",
        "",
    );
    assert_eq!(
        gaps_of(&trees),
        vec![
            gap(LOSS, GapCheck::Lessons, "c1-q1", "enviadoEm"),
            gap(LOSS, GapCheck::Questions, "c1-q1", "enviadoEm"),
        ]
    );

    // A prerequisite can name one chapter of the other master.
    edit(
        &trees.content.join(LOSS).join("meta.toml"),
        "index = 1\n",
        "index = 1\nprerequisites = [\"round-trip-time#1\"]\n",
    );
    assert_eq!(gaps_of(&trees), vec![]);
}

#[test]
fn baseline_hides_known_finding() {
    let trees = fresh_trees("gaps_baseline_hides_known_finding");
    rtt_why_with(&trees, "FooBarWidget");
    assert!(!cross::run(&trees.content, &trees.quiz).is_ok());

    let written = cross::write_gaps_baseline(&trees.content, &trees.quiz).unwrap();
    assert_eq!(written.len(), 2);
    let path = trees.quiz.join(GAPS_BASELINE);
    let text = fs::read_to_string(&path).unwrap();
    assert!(
        text.contains(&format!(
            "[[gaps]]\nmaster = \"{RTT}\"\nlang = \"pt\"\ncheck = \"lessons\"\nid = \"c1-q1\"\nterm = \"FooBarWidget\"\n"
        )),
        "{text}"
    );
    let report = cross::run(&trees.content, &trees.quiz);
    assert!(report.is_ok(), "{report}");

    // Writing again gives the same bytes.
    cross::write_gaps_baseline(&trees.content, &trees.quiz).unwrap();
    assert_eq!(fs::read_to_string(&path).unwrap(), text);

    // A new finding next to the known one still fails.
    edit(
        &trees.quiz.join(RTT).join("pt.toml"),
        "why = \"Ele limita a espera e avisa.\"",
        "why = \"Ele limita a espera com `NewGadget`.\"",
    );
    let report = cross::run(&trees.content, &trees.quiz);
    let terms: Vec<String> = report
        .errors
        .iter()
        .map(|error| match &error.kind {
            ErrorKind::Gap { id, term, .. } => format!("{id} {term}"),
            other => panic!("unexpected error: {other}"),
        })
        .collect();
    assert_eq!(terms, vec!["c2-q1 NewGadget", "c2-q1 NewGadget"]);
}

#[test]
fn stale_baseline_entry_fails() {
    let trees = fresh_trees("gaps_stale_baseline_entry_fails");
    let path = trees.quiz.join(GAPS_BASELINE);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(
        &path,
        format!(
            "[[gaps]]\nmaster = \"{RTT}\"\nlang = \"pt\"\ncheck = \"questions\"\nid = \"c1-q1\"\nterm = \"GoneWidget\"\n"
        ),
    )
    .unwrap();

    let report = cross::run(&trees.content, &trees.quiz);
    assert_eq!(report.errors.len(), 1, "{report}");
    let error = &report.errors[0];
    assert_eq!(error.path, path);
    let message = error.to_string();
    assert!(message.contains("stale gaps baseline entry"), "{message}");
    assert!(message.contains("`c1-q1`") && message.contains("`GoneWidget`"));

    // The same entry twice is rejected when the file is read.
    let entry = fs::read_to_string(&path).unwrap();
    fs::write(&path, format!("{entry}\n{entry}")).unwrap();
    let report = cross::run(&trees.content, &trees.quiz);
    assert!(
        report
            .errors
            .iter()
            .any(|error| matches!(error.kind, ErrorKind::Duplicate { .. })),
        "{report}"
    );
}

/// Converts `tests/fixtures/atlas/gaps.json`, a synthetic Atlas snapshot
/// with invented terms placed to hit every rule of both Atlas scripts.
fn convert_gaps_fixture(name: &str) -> Trees {
    let fixture =
        |file: &str| fs::read_to_string(common::fixtures().join("atlas").join(file)).unwrap();
    let snapshot = Snapshot::from_json(&fixture("gaps.json")).unwrap();
    let ids = IdMap::parse(&fixture("ids.toml")).unwrap();
    let layout = Layout::parse(&fixture("islands.toml")).unwrap();
    let output = atlas::convert(&snapshot, &ids, &layout, None).unwrap();
    let root = fresh_dir(name);
    let trees = Trees {
        content: root.join("content"),
        quiz: root.join("quiz"),
    };
    atlas::write::write_output(&output, &trees.content, &trees.quiz).unwrap();
    trees
}

/// The expected numbers come from the Atlas scripts themselves
/// (`tools/checar-lacunas.js` and `tools/checar-lacunas-perguntas.js`), run
/// with Node on an Atlas-shaped copy of `gaps.json`: one
/// `<region>/capitulos/<master>.js` per master, each `{pt, en}` text
/// replaced by its PT side (and by its EN side for the EN run, where only
/// the Career master has English). They printed `achados 7 termos 15` and
/// `5` for PT, and 1 finding with 2 terms for each script on the Career
/// master in EN.
#[test]
fn parity_with_atlas_counts_on_fixture() {
    let trees = convert_gaps_fixture("gaps_parity_with_atlas_counts_on_fixture");
    assert!(trees.content.join(TALK).join("en.md").exists());
    let content = lesson::load_tree(&trees.content).unwrap();
    let quiz = quiz::load_tree(&trees.quiz).unwrap();
    let all = gaps::find(&content, &quiz);

    assert_eq!(gaps::counts(&all, Lang::Pt, GapCheck::Lessons), (7, 15));
    assert_eq!(gaps::counts(&all, Lang::Pt, GapCheck::Questions), (5, 6));
    assert_eq!(gaps::counts(&all, Lang::En, GapCheck::Lessons), (1, 2));
    assert_eq!(gaps::counts(&all, Lang::En, GapCheck::Questions), (1, 2));

    let found = gaps_of(&trees);

    // The same terms as the Atlas output, item by item.
    let terms = |lang: Lang, check: GapCheck| -> Vec<String> {
        found
            .iter()
            .filter(|gap| gap.1 == lang && gap.2 == check)
            .map(|gap| format!("{} {}", gap.3, gap.4))
            .collect()
    };
    assert_eq!(
        terms(Lang::Pt, GapCheck::Lessons),
        [
            // The Career master sorts first.
            "c1-q1 MockInterview",
            "c1-q1 StarMethod",
            "c1-q1 ClockSkew",
            "c1-q1 LatencyBudget",
            "c1-q2 NanoTime",
            "c1-q2 enviadoSecreto",
            "c1-q3 Thread.sleep",
            "c1-q3 config.yml",
            "c1-q3 oTardia",
            "c1-trap-1 Thread.sleep",
            "c1-trap-1 armadilhaTimeoutSecreto",
            "c2-incident-1 ConnTimeout",
            "c2-incident-1 HikariPool",
            "c2-q1 @Inject",
            "c2-q1 ClockSkew",
        ]
    );
    assert_eq!(
        terms(Lang::Pt, GapCheck::Questions),
        [
            "c1-q1 StarMethod",
            "c1-q1 ClockSkew",
            "c1-q3 config.yml",
            "c1-q3 oTardia",
            "c2-incident-1 HikariPool",
            "c2-q1 @Inject",
        ]
    );
    assert_eq!(
        terms(Lang::En, GapCheck::Questions),
        ["c1-q1 MockInterview", "c1-q1 StarMethod"]
    );
}

/// Adds a `FooBarWidget` panel of `track` to the first lesson, in both
/// languages.
fn add_rtt_panel(trees: &Trees, track: &str) {
    for file in ["pt.md", "en.md"] {
        edit(
            &trees.content.join(RTT).join(file),
            "## Rtt.java",
            &format!(
                "```panel\nkind = \"text\"\ntrack = \"{track}\"\nlines = [\"`FooBarWidget`\"]\n```\n\n## Rtt.java"
            ),
        );
    }
}

/// Every gap as `(track, check, id, term)`.
fn gap_tracks(trees: &Trees) -> Vec<(Track, GapCheck, String, String)> {
    let content = lesson::load_tree(&trees.content).unwrap();
    let quiz = quiz::load_tree(&trees.quiz).unwrap();
    gaps::find(&content, &quiz)
        .into_iter()
        .map(|gap| (gap.track, gap.check, gap.id, gap.term))
        .collect()
}

/// The gap both checks report for `FooBarWidget` in `c1-q1`.
fn widget_gaps(track: Track) -> Vec<(Track, GapCheck, String, String)> {
    [GapCheck::Lessons, GapCheck::Questions]
        .map(|check| {
            (
                track,
                check,
                "c1-q1".to_string(),
                "FooBarWidget".to_string(),
            )
        })
        .to_vec()
}

#[test]
fn term_in_a_panel_of_another_track_is_not_taught() {
    // A Go panel teaches nothing to Java's pass.
    let trees = fresh_trees("gaps_term_in_a_panel_of_another_track");
    add_rtt_panel(&trees, "go");
    rtt_why_with(&trees, "FooBarWidget");
    assert_eq!(gap_tracks(&trees), widget_gaps(Track::Java));

    // A Java panel teaches Java's players, but not those of other tracks.
    let trees = fresh_trees("gaps_term_in_a_panel_of_its_track");
    add_rtt_panel(&trees, "java");
    rtt_why_with(&trees, "FooBarWidget");
    assert_eq!(gap_tracks(&trees), widget_gaps(Track::Core));
}

#[test]
fn term_in_a_marked_panel_of_a_prerequisite_is_not_taught_to_all() {
    // The second master requires the first one and has no panel itself.
    let trees = fresh_trees("gaps_term_in_a_panel_of_a_prerequisite");
    add_rtt_panel(&trees, "java");
    edit(
        &trees.quiz.join(LOSS).join("pt.toml"),
        "why = \"Uma espera crescente",
        "why = \"Veja `FooBarWidget`. Uma espera crescente",
    );
    assert_eq!(gap_tracks(&trees), widget_gaps(Track::Core));
}
