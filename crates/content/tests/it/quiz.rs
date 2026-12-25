//! Tests of the assessment parser, the cross-repository check and `pair`,
//! against the synthetic island in `tests/fixtures/content` and its
//! synthetic assessment half in `tests/fixtures/quiz`. Every question in the
//! fixtures is invented; nothing comes from the Atlas (ADR 004).
//!
//! Each broken case copies both fixtures into Cargo's temporary folder for
//! integration tests, edits the copy, and checks that the cross check
//! reports exactly the expected errors.

use std::fs;
use std::path::{Path, PathBuf};

use crate::common;
use crate::common::{copy_dir, edit, fresh_dir};
use lambdaria_content::bundle;
use lambdaria_content::check::{self, I18nStatus, Report};
use lambdaria_content::cross::{self, QuizOnly};
use lambdaria_content::error::{ContentError, ErrorKind};
use lambdaria_content::lesson::{self, Chapter, ChapterVariant, ContentTree, Master};
use lambdaria_content::pair;
use lambdaria_content::quiz::{
    self, IncidentVariant, QuestionKind, QuestionVariant, QuizMaster, QuizTree, Tag, TrapVariant,
};
use lambdaria_content::stats::{self, TagStats};
use lambdaria_shared::content::{Lang, Track};

const RTT: &str = "core/networking/01-round-trip-time";
const LOSS: &str = "core/networking/02-packet-loss";
const BOSS: &str = "bosses/lag-wraith";

/// The two halves of one test case.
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

fn good_trees() -> Trees {
    Trees {
        content: common::fixtures().join("content"),
        quiz: common::fixtures().join("quiz"),
    }
}

fn load_content(root: &Path) -> ContentTree {
    lesson::load_tree(root).unwrap_or_else(|errors| panic!("content: {errors:#?}"))
}

fn load_quiz(root: &Path) -> QuizTree {
    quiz::load_tree(root).unwrap_or_else(|errors| panic!("quiz: {errors:#?}"))
}

fn cross_check(trees: &Trees) -> Report {
    let content = load_content(&trees.content);
    let quiz = load_quiz(&trees.quiz);
    let i18n = I18nStatus::load(&trees.content).unwrap();
    cross::check(&content, &quiz, &i18n)
}

/// The kinds of the report's errors, to compare with the expected list.
fn kinds(report: &Report) -> Vec<ErrorKind> {
    report
        .errors
        .iter()
        .map(|error| error.kind.clone())
        .collect()
}

/// Removes the text from `from` up to, not including, `to` (or to the end of
/// the file when `to` is `None`).
fn cut(path: &Path, from: &str, to: Option<&str>) {
    let text = fs::read_to_string(path).unwrap();
    let start = text
        .find(from)
        .unwrap_or_else(|| panic!("{from:?} not found"));
    let end = match to {
        Some(to) => start + text[start..].find(to).unwrap(),
        None => text.len(),
    };
    fs::write(path, format!("{}{}", &text[..start], &text[end..])).unwrap();
}

// Book ch. 11 (writing tests): `#[test]` marks a function that `cargo test`
// runs; it passes unless it panics, which is what the `assert!` macros do
// when their condition is false.
#[test]
fn good_fixtures_load_and_pass() {
    let quiz = load_quiz(&good_trees().quiz);
    assert_eq!(quiz.masters.len(), 2);
    let rtt = &quiz.masters[0];
    assert_eq!(rtt.key, RTT);
    assert_eq!(rtt.master.as_str(), "round-trip-time");
    assert_eq!(rtt.questions.len(), 4);
    assert_eq!(rtt.questions[0].kind, QuestionKind::Choice { answer: 1 });
    assert_eq!(rtt.questions[1].kind, QuestionKind::Bug { line: 4 });
    assert_eq!(rtt.questions[1].tag, Tag::Track(Track::Java));
    assert_eq!(rtt.traps.len(), 1);
    assert_eq!(rtt.incidents.len(), 1);
    assert_eq!(quiz.masters[1].key, LOSS);
    assert_eq!(quiz.bosses.len(), 1);
    assert_eq!(quiz.bosses[0].requires[0].as_str(), "round-trip-time");
    assert_eq!(quiz.bosses[0].attacks[0].right.as_str(), "set-timeouts");

    let report = cross_check(&good_trees());
    assert!(report.errors.is_empty(), "{:#?}", report.errors);
    assert!(report.warnings.is_empty(), "{:#?}", report.warnings);
}

#[test]
fn slot_without_trap() {
    let trees = fresh_trees("slot_without_trap");
    let dir = trees.quiz.join(RTT);
    cut(&dir.join("meta.toml"), "[[traps]]", Some("[[incidents]]"));
    for lang in ["pt.toml", "en.toml"] {
        cut(&dir.join(lang), "[traps.c1-trap-1]", Some("[incidents."));
    }

    let report = cross_check(&trees);
    assert_eq!(
        kinds(&report),
        [ErrorKind::SlotWithoutQuiz("c1-trap-1".to_string())]
    );
}

#[test]
fn trap_without_slot() {
    let trees = fresh_trees("trap_without_slot");
    // Remove the trap file from the lesson; the quiz still has its trap.
    let dir = trees.content.join(RTT);
    cut(
        &dir.join("meta.toml"),
        "[[chapters.files]]\nname = \"Wait.java\"",
        Some("[[chapters]]"),
    );
    for lang in ["pt.md", "en.md"] {
        cut(&dir.join(lang), "## Wait.java", Some("# Extra"));
    }

    let report = cross_check(&trees);
    assert_eq!(
        kinds(&report),
        [ErrorKind::QuizWithoutSlot("c1-trap-1".to_string())]
    );
}

#[test]
fn answer_out_of_range_in_en() {
    let trees = fresh_trees("answer_out_of_range_in_en");
    // c2-q1's answer is option 2; EN loses its third option.
    let en = trees.quiz.join(RTT).join("en.toml");
    edit(&en, "  \"A clear error instead of waiting forever\",\n", "");

    let report = cross_check(&trees);
    let out_of_range = ErrorKind::AnswerOutOfRange {
        id: "c2-q1".to_string(),
        answer: 2,
        options: 2,
    };
    let errors: Vec<_> = report
        .errors
        .iter()
        .filter(|error| error.kind == out_of_range)
        .collect();
    assert_eq!(errors.len(), 1, "{:#?}", report.errors);
    assert_eq!(errors[0].path, en);
    // The PT/EN option counts now differ too, and nothing else is wrong.
    assert_eq!(report.errors.len(), 2, "{:#?}", report.errors);
    assert!(
        matches!(&report.errors[1].kind, ErrorKind::Parity(message) if message.contains("c2-q1"))
    );
}

#[test]
fn option_count_differs_pt_en() {
    let trees = fresh_trees("option_count_differs_pt_en");
    let en = trees.quiz.join(RTT).join("en.toml");
    edit(
        &en,
        "  \"The time the server spends on the request\",\n",
        "  \"The time the server spends on the request\",\n  \"The time DNS takes\",\n",
    );

    let report = cross_check(&trees);
    assert_eq!(report.errors.len(), 1, "{:#?}", report.errors);
    let error = &report.errors[0];
    assert!(
        matches!(&error.kind, ErrorKind::Parity(message) if message.contains("c1-q1") && message.contains("options")),
        "{error}"
    );
    assert_eq!(error.path, en);
}

#[test]
fn bug_line_outside_code() {
    let trees = fresh_trees("bug_line_outside_code");
    edit(
        &trees.quiz.join(RTT).join("meta.toml"),
        "line = 4",
        "line = 40",
    );

    let report = cross_check(&trees);
    let expected = ErrorKind::LineOutsideCode {
        id: "c1-q2".to_string(),
        line: 40,
        lines: 6,
    };
    // Once per language, each in its own file.
    assert_eq!(kinds(&report), [expected.clone(), expected]);
    assert!(report.errors[0].path.ends_with("pt.toml"));
    assert!(report.errors[1].path.ends_with("en.toml"));
}

#[test]
fn boss_requires_unknown_master() {
    let trees = fresh_trees("boss_requires_unknown_master");
    edit(
        &trees.quiz.join(BOSS).join("meta.toml"),
        "requires = [\"round-trip-time\"]",
        "requires = [\"round-trip-time\", \"no-such-master\"]",
    );

    let report = cross_check(&trees);
    assert_eq!(
        kinds(&report),
        [ErrorKind::UnknownMaster("no-such-master".to_string())]
    );
    assert_eq!(report.errors[0].line, Some(4));
}

#[test]
fn right_technique_not_taught() {
    let trees = fresh_trees("right_technique_not_taught");
    // `retry-with-backoff` exists, but packet-loss teaches it, and the boss
    // requires only round-trip-time.
    edit(
        &trees.quiz.join(BOSS).join("meta.toml"),
        "right = \"set-timeouts\"",
        "right = \"retry-with-backoff\"",
    );

    let report = cross_check(&trees);
    assert_eq!(
        kinds(&report),
        [ErrorKind::TechniqueNotTaught {
            attack: "endless-spinner".to_string(),
            technique: "retry-with-backoff".to_string(),
        }]
    );
}

#[test]
fn code_question_must_have_track_tag() {
    let trees = fresh_trees("code_question_must_have_track_tag");
    let meta = trees.quiz.join(RTT).join("meta.toml");
    edit(
        &meta,
        "line = 4\nlang = \"java\"\ntag = \"java\"",
        "line = 4\nlang = \"java\"\ntag = \"neutral\"",
    );

    let report = cross_check(&trees);
    assert_eq!(
        kinds(&report),
        [ErrorKind::TrackTag {
            id: "c1-q2".to_string(),
            track: Track::Java,
        }]
    );
    assert_eq!(report.errors[0].path, meta);
}

/// A core question with a `bash` block is tagged `neutral`: bash is no
/// track, so the shell examples' questions (core Linux) need no track tag.
#[test]
fn neutral_bash_question_in_core_is_accepted() {
    let trees = fresh_trees("neutral_bash_question_in_core_is_accepted");
    edit(
        &trees.quiz.join(RTT).join("meta.toml"),
        "line = 4\nlang = \"java\"\ntag = \"java\"",
        "line = 4\nlang = \"bash\"\ntag = \"neutral\"",
    );
    for (file, java) in [
        ("en.toml", "public class Bad {"),
        ("pt.toml", "public class Ruim {"),
    ] {
        let path = trees.quiz.join(RTT).join(file);
        let text = fs::read_to_string(&path).unwrap();
        let start = text.find(java).unwrap();
        let end = start + text[start..].find("\"\"\"").unwrap();
        let bash = "sent_at=100\nreply_at=160\necho \"start\"\necho $((sent_at - reply_at))\necho \"end\"\n";
        fs::write(&path, format!("{}{bash}{}", &text[..start], &text[end..])).unwrap();
    }

    let quiz = load_quiz(&trees.quiz);
    assert_eq!(quiz.masters[0].questions[1].tag, Tag::Neutral);
    let report = cross_check(&trees);
    assert!(report.errors.is_empty(), "{:#?}", report.errors);
}

#[test]
fn question_in_bound_chapter_needs_its_track_tag() {
    let trees = fresh_trees("question_in_bound_chapter_needs_its_track_tag");
    // Chapter 1 of the lesson becomes Java-bound; its `c1-q1` is neutral.
    edit(
        &trees.content.join(RTT).join("meta.toml"),
        "index = 1\n",
        "index = 1\nbound = \"java\"\n",
    );

    let report = cross_check(&trees);
    assert_eq!(
        kinds(&report),
        [ErrorKind::BoundChapterTag {
            id: "c1-q1".to_string(),
            chapter: 1,
            track: Track::Java,
        }]
    );
}

#[test]
fn stats_by_tag_totals_equal_questions() {
    let quiz = load_quiz(&good_trees().quiz);
    let stats = TagStats::of(&quiz);
    // Book ch. 11 (tests): an integration test in `tests/` only sees the
    // crate's public API, like any other user of the library.
    let questions: usize = quiz.masters.iter().map(|m| m.questions.len()).sum();
    assert_eq!(stats.total, questions);
    assert_eq!(stats.by_tag.values().sum::<usize>(), questions);
    assert_eq!(
        stats.rows(),
        [
            ("questions_core_java".to_string(), 3),
            ("questions_core_neutral".to_string(), 3),
            ("questions_total".to_string(), 6),
        ]
    );
    // One line per chapter, sorted, ids and counts only.
    let lines = stats.chapter_lines();
    assert_eq!(lines[0], format!("{RTT}#1: java=2 neutral=1"));
    assert_eq!(lines, TagStats::of(&quiz).chapter_lines(), "deterministic");
}

#[test]
fn stats_count_duel_ready_questions_per_master() {
    let trees = good_trees();
    let content = lesson::load_tree(&trees.content).expect("content loads");
    // Round trip time: a choice and a "complete" in chapter 1; its "click
    // the line" and the extra chapter's choice stay out.
    assert_eq!(
        stats::duel_ready_rows(&content, &load_quiz(&trees.quiz)),
        [
            ("duel_ready_round-trip-time".to_string(), 2),
            ("duel_ready_packet-loss".to_string(), 2),
        ]
    );
    // A master the quiz does not have yet is listed, with nothing.
    let mut quiz = load_quiz(&trees.quiz);
    quiz.masters.clear();
    assert_eq!(
        stats::duel_ready_rows(&content, &quiz),
        [
            ("duel_ready_round-trip-time".to_string(), 0),
            ("duel_ready_packet-loss".to_string(), 0),
        ]
    );
}

#[test]
fn chapter_over_550_words_with_questions() {
    let trees = fresh_trees("chapter_over_550_words_with_questions");
    // 540 more words in one `why`: the lesson alone stays far under 550,
    // lesson plus questions goes over.
    let long_why = format!("why = \"{}\"", "word ".repeat(540).trim_end());
    edit(
        &trees.quiz.join(RTT).join("en.toml"),
        "why = \"The round trip covers both directions, from send to reply.\"",
        &long_why,
    );

    let content = load_content(&trees.content);
    let i18n = I18nStatus::load(&trees.content).unwrap();
    let lesson_only = check::lessons(&content, &i18n);
    assert!(lesson_only.errors.is_empty() && lesson_only.warnings.is_empty());

    let report = cross_check(&trees);
    assert_eq!(report.errors.len(), 1, "{:#?}", report.errors);
    let error = &report.errors[0];
    assert!(
        matches!(&error.kind, ErrorKind::TooLong { words, limit: 550, .. } if *words > 550),
        "{error}"
    );
    assert!(error.path.ends_with("en.md"));
}

/// Makes chapter 1 of `RTT` (EN) too long, as in the test above, and
/// returns the word count the cross check reports for it.
fn too_long_chapter(trees: &Trees) -> usize {
    let long_why = format!("why = \"{}\"", "word ".repeat(540).trim_end());
    edit(
        &trees.quiz.join(RTT).join("en.toml"),
        "why = \"The round trip covers both directions, from send to reply.\"",
        &long_why,
    );
    let report = cross::run(&trees.content, &trees.quiz);
    assert_eq!(report.errors.len(), 1, "{:#?}", report.errors);
    match &report.errors[0].kind {
        ErrorKind::TooLong { words, .. } => *words,
        other => panic!("expected TooLong, got {other:?}"),
    }
}

/// Writes `checks/length-baseline.toml` with one entry for `RTT` (EN).
fn write_length_baseline(trees: &Trees, chapter: u8, words: usize) {
    let dir = trees.quiz.join("checks");
    fs::create_dir_all(&dir).unwrap();
    fs::write(
        dir.join("length-baseline.toml"),
        format!(
            "[[chapters]]\nmaster = \"{RTT}\"\nlang = \"en\"\nchapter = {chapter}\nwords = {words}\nreason = \"Synthetic: over the limit in the source.\"\n"
        ),
    )
    .unwrap();
}

#[test]
fn length_baseline_suppresses_known_findings() {
    let trees = fresh_trees("length_baseline_suppresses_known_findings");
    let words = too_long_chapter(&trees);

    write_length_baseline(&trees, 1, words);
    let report = cross::run(&trees.content, &trees.quiz);
    assert!(report.is_ok(), "{:#?}", report.errors);
}

#[test]
fn length_baseline_lets_new_findings_fail() {
    let trees = fresh_trees("length_baseline_lets_new_findings_fail");
    let words = too_long_chapter(&trees);

    // The chapter grew past the recorded count: the finding is new again,
    // and the entry that no longer matches is stale.
    write_length_baseline(&trees, 1, words - 1);
    let report = cross::run(&trees.content, &trees.quiz);
    assert_eq!(report.errors.len(), 2, "{:#?}", report.errors);
    assert!(matches!(report.errors[0].kind, ErrorKind::TooLong { .. }));
    assert!(
        report.errors[1]
            .to_string()
            .contains("stale length baseline entry")
    );
}

#[test]
fn stale_length_baseline_entry_fails() {
    // The good fixtures have no finding, so any entry is stale.
    let trees = fresh_trees("stale_length_baseline_entry_fails");
    write_length_baseline(&trees, 1, 600);
    let report = cross::run(&trees.content, &trees.quiz);
    assert_eq!(report.errors.len(), 1, "{:#?}", report.errors);
    assert!(
        report.errors[0]
            .path
            .ends_with("checks/length-baseline.toml")
    );
}

#[test]
fn length_baseline_entry_needs_a_reason() {
    let trees = fresh_trees("length_baseline_entry_needs_a_reason");
    write_length_baseline(&trees, 1, 600);
    let path = trees.quiz.join("checks/length-baseline.toml");
    edit(&path, "Synthetic: over the limit in the source.", " ");
    let report = cross::run(&trees.content, &trees.quiz);
    assert_eq!(report.errors.len(), 1, "{:#?}", report.errors);
    assert!(report.errors[0].to_string().contains("has no reason"));
}

#[test]
fn pair_is_seeded() {
    let quiz = load_quiz(&good_trees().quiz);
    let first = pair::render(&quiz, "core/networking", 3, 7).unwrap();
    let again = pair::render(&quiz, "core/networking", 3, 7).unwrap();
    assert_eq!(first, again, "the same seed gives the same sample");

    // Every seed picks 3 of the island's 6 questions; not every seed picks
    // the same ones in the same order.
    let samples: Vec<String> = (0..8)
        .map(|seed| pair::render(&quiz, "core/networking", 3, seed).unwrap())
        .collect();
    assert!(samples.iter().any(|sample| *sample != samples[0]));

    // Side by side: each picked question shows its PT and EN text.
    assert_eq!(first.matches("PT |").count(), first.matches("EN |").count());
    assert_eq!(first.matches("\n== ").count() + 1, 3, "{first}");

    // Asking for more questions than the island has gives all of them.
    let all = pair::render(&quiz, "core/networking", 50, 1).unwrap();
    assert_eq!(all.matches("== ").count(), 6);
    assert!(pair::render(&quiz, "core/nowhere", 3, 1).is_err());
}

#[test]
fn pair_skips_untranslated_masters() {
    // An island translated in batches has masters with no EN yet; a parity
    // sample drawn from them would only show "(missing)".
    let trees = fresh_trees("pair_skips_untranslated_masters");
    fs::remove_file(trees.quiz.join("core/networking/02-packet-loss/en.toml")).unwrap();
    let quiz = load_quiz(&trees.quiz);
    let all = pair::render(&quiz, "core/networking", 50, 1).unwrap();
    assert!(!all.contains("02-packet-loss"), "{all}");
    assert!(!all.contains("(missing)"), "{all}");
    assert!(all.contains("01-round-trip-time"), "{all}");

    fs::remove_file(
        trees
            .quiz
            .join("core/networking/01-round-trip-time/en.toml"),
    )
    .unwrap();
    let quiz = load_quiz(&trees.quiz);
    assert!(pair::render(&quiz, "core/networking", 3, 1).is_err());
}

#[test]
fn type_error_never_echoes_value() {
    // A wrong-typed value holding question text must never reach an error
    // message: CI logs of lambdaria-quiz could be read by anyone with access.
    let marker = "SECRET-QUESTION-TEXT-42";
    let trees = fresh_trees("quiz_type_error_never_echoes_value");
    let dir = trees.quiz.join(RTT);
    edit(
        &dir.join("pt.toml"),
        "options = [\n  \"Só o tempo do cliente até o servidor\",\n  \"O tempo entre enviar um pedido e receber a resposta\",\n  \"O tempo que o servidor gasta no pedido\",\n]",
        &format!("options = \"{marker}\""),
    );
    edit(
        &dir.join("en.toml"),
        "options = [\n  \"Only the time from client to server\",\n  \"The time from sending a request to receiving its reply\",\n  \"The time the server spends on the request\",\n]",
        &format!("options = \"{marker}\""),
    );

    let errors = match quiz::load_tree(&trees.quiz) {
        Ok(_) => panic!("expected load errors"),
        Err(errors) => errors,
    };
    assert_eq!(errors.len(), 2, "{errors:#?}");
    for (error, file) in errors.iter().zip(["pt.toml", "en.toml"]) {
        let message = error.to_string();
        assert!(error.path.ends_with(file), "{message}");
        assert!(matches!(error.kind, ErrorKind::Toml(_)), "{message}");
        assert_eq!(
            error.line,
            Some(common::line_of(&dir.join(file), marker)),
            "{message}"
        );
        assert!(message.contains("`options`"), "{message}");
        assert!(!message.contains(marker), "{message}");
    }
}

// ---------------------------------------------------------------------------
// Quiz-only masters and bosses: skipped by the import, errors in check-quiz
// ---------------------------------------------------------------------------

/// A quiz master with no folder in `content/` yet, as when its quiz pull
/// request merged before the public one.
const JITTER: &str = "core/networking/03-jitter";

/// Adds `JITTER` to the quiz copy: a copy of `LOSS` under a new id.
fn add_quiz_only_master(trees: &Trees) {
    let dir = trees.quiz.join(JITTER);
    copy_dir(&trees.quiz.join(LOSS), &dir);
    edit(
        &dir.join("meta.toml"),
        "master = \"packet-loss\"",
        "master = \"jitter\"",
    );
}

fn import_build(trees: &Trees) -> Result<bundle::Bundle, Vec<ContentError>> {
    bundle::build(&trees.content, Some(&trees.quiz), None, QuizOnly::Skip)
}

#[test]
fn quiz_only_master_is_skipped_on_import() {
    let trees = fresh_trees("quiz_only_master_is_skipped_on_import");
    add_quiz_only_master(&trees);
    // A baseline entry of the skipped master is not reported as stale.
    let checks = trees.quiz.join("checks");
    fs::create_dir_all(&checks).unwrap();
    fs::write(
        checks.join("length-baseline.toml"),
        format!(
            "[[chapters]]\nmaster = \"{JITTER}\"\nlang = \"en\"\nchapter = 1\nwords = 600\nreason = \"Synthetic.\"\n"
        ),
    )
    .unwrap();

    let built = import_build(&trees).unwrap_or_else(|errors| panic!("{errors:#?}"));
    let masters: Vec<&str> = built
        .assessment
        .as_ref()
        .unwrap()
        .masters
        .iter()
        .map(|master| master.master.as_str())
        .collect();
    assert_eq!(masters, ["packet-loss", "round-trip-time"]);
    assert_eq!(built.skipped.len(), 1, "{:#?}", built.skipped);
    let warning = &built.skipped[0];
    assert!(warning.path.ends_with(format!("{JITTER}/meta.toml")));
    assert!(warning.to_string().contains(JITTER), "{warning}");
}

#[test]
fn quiz_entry_with_real_error_still_fails() {
    let trees = fresh_trees("quiz_entry_with_real_error_still_fails");
    add_quiz_only_master(&trees);
    // c2-q1's answer is option 2; EN loses its third option.
    let en = trees.quiz.join(RTT).join("en.toml");
    edit(&en, "  \"A clear error instead of waiting forever\",\n", "");

    let errors = import_build(&trees).expect_err("an answer out of range fails");
    assert!(
        errors.iter().any(
            |error| matches!(&error.kind, ErrorKind::AnswerOutOfRange { id, .. } if id == "c2-q1")
        ),
        "{errors:#?}"
    );
}

#[test]
fn check_quiz_still_rejects_quiz_only_master() {
    let trees = fresh_trees("check_quiz_still_rejects_quiz_only_master");
    add_quiz_only_master(&trees);
    let expected = ErrorKind::Structure(format!("content/ has no master folder `{JITTER}`"));

    // `check-quiz` (the quiz CI) runs `cross::run`.
    let report = cross::run(&trees.content, &trees.quiz);
    assert_eq!(kinds(&report), std::slice::from_ref(&expected));

    // A build that does not ask to skip fails the same way.
    let errors = bundle::build(&trees.content, Some(&trees.quiz), None, QuizOnly::Error)
        .expect_err("a quiz-only master is an error");
    assert!(
        errors.iter().any(|error| error.kind == expected),
        "{errors:#?}"
    );
}

#[test]
fn quiz_only_boss_is_skipped_on_import() {
    let trees = fresh_trees("quiz_only_boss_is_skipped_on_import");
    // The island does not list the boss yet, and the boss requires a
    // master that is quiz-only too: both are left out, the boss whole.
    add_quiz_only_master(&trees);
    edit(
        &trees.content.join("core/networking/island.toml"),
        "bosses = [\"lag-wraith\"]",
        "bosses = []",
    );
    edit(
        &trees.quiz.join(BOSS).join("meta.toml"),
        "requires = [\"round-trip-time\"]",
        "requires = [\"round-trip-time\", \"jitter\"]",
    );

    let built = import_build(&trees).unwrap_or_else(|errors| panic!("{errors:#?}"));
    assert!(built.assessment.as_ref().unwrap().bosses.is_empty());
    assert_eq!(built.skipped.len(), 2, "{:#?}", built.skipped);
    assert!(
        built.skipped[1].path.ends_with(format!("{BOSS}/meta.toml")),
        "{:#?}",
        built.skipped
    );
    assert!(built.skipped[1].to_string().contains("lag-wraith"));

    // `check-quiz` still reports the unlisted boss.
    let report = cross::run(&trees.content, &trees.quiz);
    assert!(
        report.errors.iter().any(|error| error
            .to_string()
            .contains("does not list boss `lag-wraith`")),
        "{:#?}",
        report.errors
    );
}

// ---------------------------------------------------------------------------
// `import-check`: the server import's checks, run from the command line
// ---------------------------------------------------------------------------

/// Runs `lambdaria-content import-check` on both trees and returns whether
/// it passed, its stdout and its stderr.
// Book ch. 11 (tests): `CARGO_BIN_EXE_<name>` is set by Cargo for
// integration tests only, so the test runs the real binary the CI runs.
fn import_check(trees: &Trees) -> (bool, String, String) {
    let output = std::process::Command::new(env!("CARGO_BIN_EXE_lambdaria-content"))
        .arg("import-check")
        .arg("--content")
        .arg(&trees.content)
        .arg("--quiz")
        .arg(&trees.quiz)
        .output()
        .expect("lambdaria-content runs");
    (
        output.status.success(),
        String::from_utf8_lossy(&output.stdout).into_owned(),
        String::from_utf8_lossy(&output.stderr).into_owned(),
    )
}

#[test]
fn import_check_accepts_a_compatible_pair() {
    let trees = fresh_trees("import_check_accepts_a_compatible_pair");
    // A quiz-only master, as when the quiz pull request merged first: the
    // import skips it with a warning, so the pair is still compatible.
    add_quiz_only_master(&trees);

    let (ok, stdout, stderr) = import_check(&trees);
    assert!(ok, "{stdout}\n{stderr}");
    assert!(stdout.contains("import check: ok"), "{stdout}");
    assert!(stdout.contains("1 skipped"), "{stdout}");
    assert!(stderr.contains(JITTER), "{stderr}");
}

#[test]
fn import_check_rejects_an_incompatible_pair() {
    let trees = fresh_trees("import_check_rejects_an_incompatible_pair");
    // The kind of the staging incident: the quiz makes a chapter go over
    // its word limit for this content.
    let marker = "word ".repeat(540);
    let long_why = format!("why = \"{}\"", marker.trim_end());
    edit(
        &trees.quiz.join(RTT).join("en.toml"),
        "why = \"The round trip covers both directions, from send to reply.\"",
        &long_why,
    );

    let (ok, stdout, stderr) = import_check(&trees);
    assert!(!ok, "{stdout}\n{stderr}");
    assert!(stdout.contains("import check: 1 errors"), "{stdout}");
    assert!(stderr.contains("en.md"), "{stderr}");
    // Paths, lines and ids only: never a text from the quiz (ADR 015).
    assert!(!stderr.contains("word word"), "{stderr}");
}

#[test]
fn projects_folder_is_skipped_by_the_quiz_loader() {
    // `projects/` holds the private reference solutions of the track
    // projects (code, not questions): the loader leaves it alone.
    let trees = fresh_trees("projects_folder_is_skipped_by_the_quiz_loader");
    let src = trees.quiz.join("projects/rust/reference/src");
    fs::create_dir_all(&src).unwrap();
    fs::write(src.join("main.rs"), "fn main() {}\n").unwrap();

    let quiz = load_quiz(&trees.quiz);

    assert_eq!(
        quiz.masters.len(),
        load_quiz(&good_trees().quiz).masters.len()
    );
    assert!(cross_check(&trees).is_ok());
}

#[test]
fn unknown_root_folder_is_still_an_error() {
    let trees = fresh_trees("unknown_root_folder_is_still_an_error");
    fs::create_dir_all(trees.quiz.join("notes")).unwrap();

    let errors = quiz::load_tree(&trees.quiz).expect_err("`notes/` is refused");

    assert_eq!(errors.len(), 1, "{errors:#?}");
    assert!(
        matches!(&errors[0].kind, ErrorKind::Naming(text) if text.contains("`notes`")),
        "{errors:#?}"
    );
}

/// The master of the variant fixtures that has a quiz, and the tracks its
/// checks run for. Every original is read by one of them, so `core` is not
/// in the list.
// Book ch. 5 (tuples): the three values are used together and need no
// struct of their own.
fn master_read_by_its_tracks() -> (Master, QuizMaster, Vec<Track>) {
    let quiz = load_quiz(&common::fixtures().join("variants-quiz"))
        .masters
        .remove(0);
    // Book ch. 13 (iterators): `into_iter` hands the masters over by value,
    // so the one found can be returned and changed.
    let master = load_content(&common::fixtures().join("variants"))
        .tracks
        .into_iter()
        .flat_map(|track| track.islands)
        .flat_map(|island| island.masters)
        .find(|master| master.meta.id == quiz.master)
        .expect("the quiz's master");
    let tracks = quiz::checked_tracks(&master, &quiz);
    assert!(!tracks.contains(&Track::Core), "{tracks:?}");
    (master, quiz, tracks)
}

/// Asserts that `checked_tracks` now ends with a pass without a track.
fn assert_core_is_added(master: &Master, quiz: &QuizMaster, mut tracks: Vec<Track>) {
    tracks.push(Track::Core);
    assert_eq!(quiz::checked_tracks(master, quiz), tracks);
}

#[test]
fn a_question_every_track_replaces_adds_the_core_pass() {
    let (master, mut quiz, tracks) = master_read_by_its_tracks();
    quiz.questions[0].variants = tracks
        .iter()
        .map(|&track| QuestionVariant {
            track,
            kind: QuestionKind::Choice { answer: 0 },
            tag: Tag::Track(track),
            lang: None,
        })
        .collect();
    assert_core_is_added(&master, &quiz, tracks);
}

#[test]
fn a_trap_every_track_replaces_adds_the_core_pass() {
    let (master, mut quiz, tracks) = master_read_by_its_tracks();
    quiz.traps[0].variants = tracks
        .iter()
        .map(|&track| TrapVariant {
            track,
            line: 1,
            lang: track.id().to_string(),
            name: None,
        })
        .collect();
    assert_core_is_added(&master, &quiz, tracks);
}

#[test]
fn an_incident_every_track_replaces_adds_the_core_pass() {
    let (master, mut quiz, tracks) = master_read_by_its_tracks();
    quiz.incidents[0].variants = tracks
        .iter()
        .map(|&track| IncidentVariant {
            track,
            answer: 0,
            name: None,
        })
        .collect();
    assert_core_is_added(&master, &quiz, tracks);
}

#[test]
fn a_chapter_every_track_replaces_adds_the_core_pass() {
    let (mut master, quiz, tracks) = master_read_by_its_tracks();
    let lesson = master
        .lessons
        .get_mut(&Lang::En)
        .expect("the English lesson");
    let chapter = &mut lesson.chapters[0];
    // Without code blocks, only the chapter itself can go unread.
    chapter.files.clear();
    chapter.variants = tracks
        .iter()
        .map(|&track| ChapterVariant {
            track,
            chapter: Chapter {
                title: "Another version".to_string(),
                line: chapter.line,
                summary: Vec::new(),
                files: Vec::new(),
                variants: Vec::new(),
            },
        })
        .collect();
    assert_core_is_added(&master, &quiz, tracks);
}
