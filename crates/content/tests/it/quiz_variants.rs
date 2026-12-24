//! Tests of per-track variants in the assessment (C1 Task 4, ADR 035): a
//! question, trap or incident with another track's version under the same
//! id, the questions of a language-bound chapter's variant, and the checks
//! that run once per track. The fixtures are synthetic: the lesson half is
//! `tests/fixtures/variants` (C1 Task 3) and the assessment half
//! `tests/fixtures/variants-quiz`.

use std::fs;
use std::path::PathBuf;

use crate::common;
use crate::common::{copy_dir, edit, fresh_dir};
use lambdaria_content::bundle::{self, AnswerKey, Assessment, Bundle, MasterAssessment};
use lambdaria_content::check::Report;
use lambdaria_content::cross::{self, QuizOnly};
use lambdaria_content::error::ErrorKind;
use lambdaria_content::quiz::{self, QuestionKind, Tag};
use lambdaria_shared::content::{Lang, Track};

const CENTS: &str = "core/money/01-cents";

/// The two halves of one test case.
struct Trees {
    content: PathBuf,
    quiz: PathBuf,
}

fn good_trees() -> Trees {
    Trees {
        content: common::fixtures().join("variants"),
        quiz: common::fixtures().join("variants-quiz"),
    }
}

/// Fresh copies of both fixtures, in a folder named after the test.
fn fresh_trees(name: &str) -> Trees {
    let root = fresh_dir(name);
    let trees = Trees {
        content: root.join("content"),
        quiz: root.join("quiz"),
    };
    let good = good_trees();
    copy_dir(&good.content, &trees.content);
    copy_dir(&good.quiz, &trees.quiz);
    trees
}

impl Trees {
    fn quiz_file(&self, name: &str) -> PathBuf {
        self.quiz.join(CENTS).join(name)
    }

    /// `check-quiz` on both trees, with the quiz's baselines.
    fn check(&self) -> Report {
        cross::run(&self.content, &self.quiz)
    }

    fn bundle(&self) -> Bundle {
        bundle::build(&self.content, Some(&self.quiz), None, QuizOnly::Error)
            .unwrap_or_else(|errors| panic!("the fixtures build: {errors:#?}"))
    }
}

fn assessment(bundle: &Bundle) -> &Assessment {
    bundle.assessment.as_ref().expect("built with the quiz")
}

fn cents(bundle: &Bundle) -> &MasterAssessment {
    assessment(bundle)
        .masters
        .iter()
        .find(|master| master.master.as_str() == "cents")
        .expect("the cents master")
}

fn messages(report: &Report) -> Vec<String> {
    report
        .errors
        .iter()
        .map(|error| error.to_string())
        .collect()
}

/// Whether `report` has an error whose message contains `text`.
fn has_error(report: &Report, text: &str) -> bool {
    messages(report)
        .iter()
        .any(|message| message.contains(text))
}

#[test]
fn variant_fixture_passes_check_quiz() {
    let report = good_trees().check();
    assert!(report.is_ok(), "{report}");
    assert!(report.warnings.is_empty(), "{report}");
}

#[test]
fn question_variant_keeps_id() {
    // The parser: the variant is part of its question, with its own key.
    let quiz = quiz::load_tree(&good_trees().quiz).unwrap();
    let question = quiz.masters[0]
        .questions
        .iter()
        .find(|question| question.id.as_str() == "c1-q2")
        .unwrap();
    assert_eq!(question.variants.len(), 1);
    assert_eq!(
        question.for_track(Track::Rust),
        (
            QuestionKind::Choice { answer: 2 },
            Tag::Track(Track::Rust),
            Some("rust")
        )
    );
    // No variant for Go: the question itself.
    assert_eq!(
        question.for_track(Track::Go),
        (
            QuestionKind::Choice { answer: 1 },
            Tag::Track(Track::Java),
            Some("java")
        )
    );

    // The assessment: a player on Rust gets the variant under the same id
    // and chapter, so progress and reviews point at the same question.
    let bundle = good_trees().bundle();
    let item = cents(&bundle)
        .questions
        .iter()
        .find(|item| item.id.as_str() == "c1-q2")
        .unwrap();
    let rust = item.for_track(Some(Track::Rust));
    assert_eq!((rust.id.as_str(), rust.chapter), ("c1-q2", Some(1)));
    assert_eq!(rust.key, AnswerKey::Choice { answer: 2 });
    assert_eq!(
        (rust.tag.as_str(), rust.lang.as_deref()),
        ("rust", Some("rust"))
    );
    assert_eq!(rust.texts[&Lang::En].options.len(), 4);
    assert!(rust.variants.is_empty());
    // Java and a guest get the original.
    for track in [Some(Track::Java), None] {
        let original = item.for_track(track);
        assert_eq!(original.key, AnswerKey::Choice { answer: 1 });
        assert_eq!(original.texts[&Lang::En].options.len(), 3);
    }

    // Traps and incidents keep their slot, with the variant's own key.
    let trap = &cents(&bundle).traps[0];
    assert_eq!(trap.slot, "c1-trap");
    let variant = trap.variant(Some(Track::Rust)).unwrap();
    assert_eq!((variant.line, variant.lang.as_str()), (3, "rust"));
    assert!(variant.texts[&Lang::Pt].code.starts_with("fn main()"));
    assert!(trap.variant(None).is_none() && trap.variant(Some(Track::Go)).is_none());
    let incident = &cents(&bundle).incidents[0];
    assert_eq!(incident.variant(Some(Track::Rust)).unwrap().answer, 1);

    // A variant for the core, or two for one track, does not load.
    let trees = fresh_trees("question_variant_keeps_id");
    edit(
        &trees.quiz_file("meta.toml"),
        "track = \"rust\"\nanswer = 2",
        "track = \"core\"\nanswer = 2",
    );
    let errors = quiz::load_tree(&trees.quiz).unwrap_err();
    assert!(errors[0].to_string().contains("not `core`"), "{errors:#?}");
}

#[test]
fn variant_file_name_is_optional() {
    // The parser: the trap's Rust variant names its own file; the
    // incident's variant has no `name`, and still loads.
    let quiz = quiz::load_tree(&good_trees().quiz).unwrap();
    let master = &quiz.masters[0];
    let trap = master.traps[0].variant(Track::Rust).unwrap();
    assert_eq!(trap.name.as_deref(), Some("change.rs"));
    let incident = master.incidents[0].variant(Track::Rust).unwrap();
    assert_eq!(incident.name, None);

    // The assessment carries the name to the server, and leaves the key
    // out of the stored JSON when there is none, so an assessment without
    // names is stored as before.
    let bundle = good_trees().bundle();
    let trap = cents(&bundle).traps[0].variant(Some(Track::Rust)).unwrap();
    assert_eq!(trap.name.as_deref(), Some("change.rs"));
    let incident = cents(&bundle).incidents[0]
        .variant(Some(Track::Rust))
        .unwrap();
    assert_eq!(incident.name, None);
    let stored = serde_json::to_value(incident).unwrap();
    assert!(stored.get("name").is_none(), "{stored}");
    let stored = serde_json::to_value(trap).unwrap();
    assert_eq!(stored["name"], "change.rs");

    // An incident variant may name its file too.
    let trees = fresh_trees("variant_file_name_is_optional");
    edit(
        &trees.quiz_file("meta.toml"),
        "track = \"rust\"\nanswer = 1",
        "track = \"rust\"\nanswer = 1\nname = \"drift.log\"",
    );
    let bundle = trees.bundle();
    let incident = cents(&bundle).incidents[0]
        .variant(Some(Track::Rust))
        .unwrap();
    assert_eq!(incident.name.as_deref(), Some("drift.log"));
}

#[test]
fn variant_option_count_parity_pt_en() {
    // The variant has 4 options and the original 3: allowed. PT and EN of
    // the variant must agree, though.
    let trees = fresh_trees("variant_option_count_parity_pt_en");
    edit(
        &trees.quiz_file("en.toml"),
        "options = [\"150\", \"275\", \"nothing\", \"425\"]",
        "options = [\"150\", \"275\", \"425\"]",
    );
    let report = trees.check();
    assert!(
        has_error(
            &report,
            "`c1-q2 (rust variant)`: PT has 4 options, EN has 3"
        ),
        "{report}"
    );

    // The same for an incident variant.
    let trees = fresh_trees("variant_option_count_parity_pt_en_incident");
    edit(
        &trees.quiz_file("en.toml"),
        "options = [\"the log is late\", \"the sum used a float\", \"nothing is missing\"]",
        "options = [\"the log is late\", \"the sum used a float\"]",
    );
    let report = trees.check();
    assert!(
        has_error(
            &report,
            "`c1-incident (rust variant)`: PT has 3 options, EN has 2"
        ),
        "{report}"
    );
}

#[test]
fn variant_answer_in_range() {
    let trees = fresh_trees("variant_answer_in_range");
    // The variant has 4 options: index 3 is fine, 4 is not.
    edit(
        &trees.quiz_file("meta.toml"),
        "track = \"rust\"\nanswer = 2",
        "track = \"rust\"\nanswer = 4",
    );
    edit(
        &trees.quiz_file("meta.toml"),
        "track = \"rust\"\nanswer = 1",
        "track = \"rust\"\nanswer = 3",
    );
    let report = trees.check();
    let kinds: Vec<&ErrorKind> = report.errors.iter().map(|error| &error.kind).collect();
    // Once per language, for the question and for the incident.
    for (id, answer, options) in [("c1-q2", 4, 4), ("c1-incident", 3, 3)] {
        let found = kinds
            .iter()
            .filter(|kind| {
                **kind
                    == &ErrorKind::AnswerOutOfRange {
                        id: id.to_string(),
                        answer,
                        options,
                    }
            })
            .count();
        assert_eq!(found, 2, "{report}");
    }
    assert_eq!(report.errors.len(), 4, "{report}");
}

#[test]
fn bug_line_inside_variant_code() {
    let trees = fresh_trees("bug_line_inside_variant_code");
    // The variants' code has 4 lines.
    edit(
        &trees.quiz_file("meta.toml"),
        "track = \"rust\"\nline = 3\nlang = \"rust\"\ntag",
        "track = \"rust\"\nline = 5\nlang = \"rust\"\ntag",
    );
    edit(
        &trees.quiz_file("meta.toml"),
        "track = \"rust\"\nline = 3\nlang = \"rust\"\nname",
        "track = \"rust\"\nline = 9\nlang = \"rust\"\nname",
    );
    let report = trees.check();
    for (id, line) in [("c1-q3", 5), ("c1-trap", 9)] {
        let expected = ErrorKind::LineOutsideCode {
            id: id.to_string(),
            line,
            lines: 4,
        };
        let found = report
            .errors
            .iter()
            .filter(|error| error.kind == expected)
            .count();
        assert_eq!(found, 2, "{report}");
    }
    assert_eq!(report.errors.len(), 4, "{report}");

    // A trap variant's code is in its own track's language.
    let trees = fresh_trees("bug_line_inside_variant_code_lang");
    edit(
        &trees.quiz_file("meta.toml"),
        "line = 3\nlang = \"rust\"\nname",
        "line = 3\nlang = \"go\"\nname",
    );
    assert!(
        has_error(&trees.check(), "`lang = \"go\"` is not a rust language"),
        "{}",
        trees.check()
    );
}

#[test]
fn gaps_are_checked_per_track() {
    // `System.out.println` is taught by the Java code of chapter 1, which
    // a Rust player never reads.
    let term = "`System.out.println`";

    // In the Java question it is taught: no gap.
    let trees = fresh_trees("gaps_are_checked_per_track_java");
    edit(
        &trees.quiz_file("en.toml"),
        "why = \"The sum of the two amounts is printed.\"",
        &format!("why = \"The sum is printed by {term}.\""),
    );
    let report = trees.check();
    assert!(report.is_ok(), "{report}");

    // In its Rust variant it is a gap, found only by the Rust pass.
    let trees = fresh_trees("gaps_are_checked_per_track_rust");
    edit(
        &trees.quiz_file("en.toml"),
        "why = \"The program adds nothing to the output.\"",
        &format!("why = \"Unlike {term}, this prints nothing.\""),
    );
    let report = trees.check();
    let gaps: Vec<(Track, &str, &str)> = report
        .errors
        .iter()
        .filter_map(|error| match &error.kind {
            ErrorKind::Gap {
                track, id, term, ..
            } => Some((*track, id.as_str(), term.as_str())),
            _ => None,
        })
        .collect();
    assert!(!gaps.is_empty(), "{report}");
    assert!(
        gaps.iter()
            .all(|gap| *gap == (Track::Rust, "c1-q2", "System.out.println")),
        "{gaps:?}"
    );
    assert_eq!(gaps.len(), report.errors.len(), "{report}");
    assert!(has_error(&report, "rust track"), "{report}");

    // A baseline entry without a track is Java's: it does not hide the
    // Rust finding (and is stale). One with `track = "rust"` does.
    let dir = trees.quiz.join("checks");
    fs::create_dir_all(&dir).unwrap();
    let entry = |track: &str| {
        let mut text = String::new();
        for check in ["lessons", "questions"] {
            text.push_str(&format!(
                "[[gaps]]\nmaster = \"{CENTS}\"\n{track}lang = \"en\"\ncheck = \"{check}\"\nid = \"c1-q2\"\nterm = \"System.out.println\"\n\n"
            ));
        }
        text
    };
    fs::write(dir.join("gaps-baseline.toml"), entry("")).unwrap();
    let report = trees.check();
    assert!(has_error(&report, "stale gaps baseline entry"), "{report}");
    fs::write(dir.join("gaps-baseline.toml"), entry("track = \"rust\"\n")).unwrap();
    let report = trees.check();
    assert!(report.is_ok(), "{report}");

    // `--write-baseline` writes the track for the Rust entries only.
    let found = cross::write_gaps_baseline(&trees.content, &trees.quiz).unwrap();
    assert!(found.iter().all(|gap| gap.track == Track::Rust));
    let written = fs::read_to_string(dir.join("gaps-baseline.toml")).unwrap();
    assert!(written.contains("track = \"rust\""), "{written}");
}

#[test]
fn length_is_checked_per_track() {
    // 560 words in the Rust variant's explanation: only the Rust pass,
    // which reads the variant instead of the original, goes over 550.
    let trees = fresh_trees("length_is_checked_per_track");
    let long_why = format!("why = \"{}\"", "word ".repeat(560).trim_end());
    edit(
        &trees.quiz_file("en.toml"),
        "why = \"The program adds nothing to the output.\"",
        &long_why,
    );
    let report = trees.check();
    assert_eq!(report.errors.len(), 1, "{report}");
    let error = &report.errors[0];
    let ErrorKind::TooLong { what, words, limit } = &error.kind else {
        panic!("expected TooLong: {error}");
    };
    assert_eq!(what, "chapter 1 with its questions (rust track)");
    assert!(*words > 560 && *limit == 550, "{error}");
    assert!(error.path.ends_with("en.md"));

    // A length baseline entry without a track is Java's; it does not cover
    // the Rust finding. One with `track = "rust"` does.
    let dir = trees.quiz.join("checks");
    fs::create_dir_all(&dir).unwrap();
    let entry = |track: &str| {
        format!(
            "[[chapters]]\nmaster = \"{CENTS}\"\n{track}lang = \"en\"\nchapter = 1\nwords = {words}\nreason = \"Synthetic.\"\n"
        )
    };
    fs::write(dir.join("length-baseline.toml"), entry("")).unwrap();
    let report = trees.check();
    assert!(has_error(&report, "(rust track)"), "{report}");
    assert!(
        has_error(&report, "stale length baseline entry"),
        "{report}"
    );
    fs::write(
        dir.join("length-baseline.toml"),
        entry("track = \"rust\"\n"),
    )
    .unwrap();
    let report = trees.check();
    assert!(report.is_ok(), "{report}");
}

#[test]
fn bound_chapter_variant_has_own_questions() {
    // The views and the assessment, as the server reads them.
    let bundle = good_trees().bundle();
    let lesson = &bundle.views[&Lang::En]
        .lessons
        .iter()
        .find(|entry| entry.master.as_str() == "cents")
        .unwrap()
        .view;
    let ids = |chapter: usize, track: Option<Track>| -> Vec<String> {
        cents(&bundle)
            .chapter_questions(&lesson.chapters[chapter], track)
            .iter()
            .map(|item| item.id.to_string())
            .collect()
    };
    // Chapter 2 is bound to Java with a Rust variant: each version asks
    // its own questions; a track without a variant, and a guest, see the
    // Java chapter.
    assert_eq!(ids(1, Some(Track::Rust)), ["c2-rust-q1"]);
    assert_eq!(ids(1, Some(Track::Java)), ["c2-q1"]);
    assert_eq!(ids(1, Some(Track::Go)), ["c2-q1"]);
    assert_eq!(ids(1, None), ["c2-q1"]);
    // A neutral chapter asks every question on every track.
    assert_eq!(ids(0, Some(Track::Rust)), ["c1-q1", "c1-q2", "c1-q3"]);
    assert_eq!(ids(0, None), ["c1-q1", "c1-q2", "c1-q3"]);

    // The check: in a bound chapter, a question carries the track of the
    // chapter or of one of its variants...
    let trees = fresh_trees("bound_chapter_variant_has_own_questions");
    edit(
        &trees.quiz_file("meta.toml"),
        "answer = 1\ntag = \"rust\"",
        "answer = 1\ntag = \"go\"",
    );
    let report = trees.check();
    assert_eq!(
        report.errors.iter().map(|e| &e.kind).collect::<Vec<_>>(),
        [&ErrorKind::BoundChapterTag {
            id: "c2-rust-q1".to_string(),
            chapter: 2,
            track: Track::Java,
        }],
        "{report}"
    );

    // ...and has no same-id variants: the chapter variant has its own.
    let trees = fresh_trees("bound_chapter_variant_has_own_questions_variants");
    edit(
        &trees.quiz_file("meta.toml"),
        "id = \"c2-q1\"\nchapter = 2\ntype = \"choice\"\nanswer = 0\ntag = \"java\"\n",
        "id = \"c2-q1\"\nchapter = 2\ntype = \"choice\"\nanswer = 0\ntag = \"java\"\n\n[[questions.variants]]\ntrack = \"rust\"\nanswer = 0\ntag = \"rust\"\n",
    );
    for lang in ["pt", "en"] {
        let path = trees.quiz_file(&format!("{lang}.toml"));
        let text = fs::read_to_string(&path).unwrap();
        let variant = "\n[questions.c2-q1.variants.rust]\noptions = [\"a\", \"b\"]\nwhy = \"x\"\n";
        fs::write(&path, format!("{text}{variant}")).unwrap();
    }
    let report = trees.check();
    assert!(
        has_error(
            &report,
            "`c2-q1` is in language-bound chapter 2, so it has no variants"
        ),
        "{report}"
    );
}

#[test]
fn length_does_not_add_the_original_block_to_the_track_block() {
    // An idea file with 300 words of its own and 300 in its Python block:
    // a player reads one of the two, so no view goes over 550.
    let trees = fresh_trees("length_does_not_add_the_original_block");
    edit(
        &trees.content.join(CENTS).join("meta.toml"),
        "[[chapters.files]]\n",
        "[[chapters.files]]\nname = \"idea.md\"\nrole = \"idea\"\nlang = \"md\"\n\n\
         [[chapters.files.variants]]\ntrack = \"python\"\nname = \"idea.md\"\n\n\
         [[chapters.files]]\n",
    );
    let text = vec!["lorem"; 300].join(" ");
    let file = format!(
        "## idea.md\n\n```md\n{text}\n```\n\n```python name=idea.md\n{text}\n```\n\n## Total.java"
    );
    for lang in ["pt.md", "en.md"] {
        edit(
            &trees.content.join(CENTS).join(lang),
            "## Total.java",
            &file,
        );
    }
    let report = trees.check();
    assert!(report.is_ok(), "{report}");
}

/// Gives chapter 1 of the cents master a neutral `idea.md` whose text is
/// `original`, with a block of its own for each of `tracks`, in PT and EN.
fn add_idea(trees: &Trees, original: &str, tracks: &[(&str, &str)]) {
    let mut meta =
        "[[chapters.files]]\nname = \"idea.md\"\nrole = \"idea\"\nlang = \"md\"\n\n".to_string();
    let mut file = format!("## idea.md\n\n```md\n{original}\n```\n\n");
    // Book ch. 8 (strings): `push_str` appends to the same `String`.
    for (track, text) in tracks {
        meta.push_str(&format!(
            "[[chapters.files.variants]]\ntrack = \"{track}\"\nname = \"idea.md\"\n\n"
        ));
        file.push_str(&format!("```{track} name=idea.md\n{text}\n```\n\n"));
    }
    edit(
        &trees.content.join(CENTS).join("meta.toml"),
        "[[chapters.files]]\n",
        &format!("{meta}[[chapters.files]]\n"),
    );
    for lang in ["pt.md", "en.md"] {
        edit(
            &trees.content.join(CENTS).join(lang),
            "## Total.java",
            &format!("{file}## Total.java"),
        );
    }
}

/// An invented sentence, long enough for the copy check.
const COINS: &str = "Every purple jar on the baker shelf holds nine shiny coins until Friday.";

/// Both checked tracks of the fixtures with a block that says nothing.
const SHORT_BLOCKS: [(&str, &str); 2] = [("java", "short"), ("rust", "short")];

#[test]
fn length_checks_the_original_that_only_visitors_read() {
    let trees = fresh_trees("length_checks_the_unread_original");
    add_idea(&trees, &vec!["lorem"; 600].join(" "), &SHORT_BLOCKS);
    let report = trees.check();
    let found = messages(&report);
    assert_eq!(found.len(), 2, "{report}");
    assert!(
        found
            .iter()
            .all(|message| message.contains("chapter 1 with its questions (no track)")),
        "{report}"
    );
}

#[test]
fn gaps_check_the_original_that_only_visitors_read() {
    // Both tracks' blocks teach the term; the visitor's text does not.
    let trees = fresh_trees("gaps_check_the_unread_original");
    add_idea(
        &trees,
        "Keep whole cents.",
        &[
            ("java", "See `FooBarWidget`."),
            ("rust", "See `FooBarWidget`."),
        ],
    );
    edit(
        &trees.quiz_file("en.toml"),
        "without losing any cent.",
        "without losing any cent, like `FooBarWidget`.",
    );
    let report = trees.check();
    assert!(
        !report.errors.is_empty()
            && messages(&report)
                .iter()
                .all(|message| message.contains("`FooBarWidget`") && message.contains("no track")),
        "{report}"
    );
}

#[test]
fn copy_checks_the_original_that_only_visitors_read() {
    let trees = fresh_trees("copy_checks_the_unread_original");
    add_idea(&trees, COINS, &SHORT_BLOCKS);
    edit(
        &trees.quiz_file("en.toml"),
        "Whole numbers add without losing any cent.",
        COINS,
    );
    let report = trees.check();
    assert!(has_error(&report, "copied from the lesson"), "{report}");
    assert!(has_error(&report, "(no track)"), "{report}");
}

#[test]
fn gaps_do_not_add_the_original_block_to_the_track_block() {
    // Only the original teaches the term, and a Rust player never reads it.
    let trees = fresh_trees("gaps_do_not_add_the_original_block");
    add_idea(&trees, "See `FooBarWidget`.", &[("rust", "short")]);
    edit(
        &trees.quiz_file("en.toml"),
        "The program adds nothing to the output.",
        "The program adds nothing, unlike `FooBarWidget`.",
    );
    let report = trees.check();
    assert!(
        has_error(&report, "`FooBarWidget`") && has_error(&report, "rust track"),
        "{report}"
    );
}

#[test]
fn copy_does_not_add_the_original_block_to_the_track_block() {
    // The Rust question repeats a sentence a Rust player never reads.
    let trees = fresh_trees("copy_does_not_add_the_original_block");
    add_idea(&trees, COINS, &[("rust", "short")]);
    edit(
        &trees.quiz_file("en.toml"),
        "The program adds nothing to the output.",
        COINS,
    );
    let report = trees.check();
    assert!(report.is_ok(), "{report}");
}

#[test]
fn length_does_not_add_the_original_notes_to_the_track_notes() {
    // About 370 words, plus 120 in the notes of the original idea or in
    // those of its Rust block: each view is under 550, both sets are not.
    // Only a block without a track (`md` here) was ever added to another.
    let trees = fresh_trees("length_does_not_add_the_original_notes");
    let note = vec!["lorem"; 30].join(" ");
    let notes: String = (1..=4)
        .map(|line| format!("{line} = \"{note}\"\n"))
        .collect();
    let block = format!("a\nb\nc\nd\n```\n\n```notes\n{notes}");
    add_idea(&trees, &block, &[("rust", &block)]);
    let filler = vec!["lorem"; 300].join(" ");
    edit(
        &trees.content.join(CENTS).join("en.md"),
        "- Whole-number",
        &format!("- {filler} Whole-number"),
    );
    let report = trees.check();
    assert!(report.is_ok(), "{report}");
}

/// Appends a panel of `words` words to `## Total.java` of the cents lesson,
/// in PT and EN, tagged for `track`.
fn add_long_panel(trees: &Trees, track: &str, words: usize) {
    let line = vec!["lorem"; words].join(" ");
    for (file, next) in [("pt.md", "## Troco.java"), ("en.md", "## Change.java")] {
        edit(
            &trees.content.join(CENTS).join(file),
            next,
            &format!(
                "```panel\nkind = \"text\"\ntrack = \"{track}\"\nlines = [\"{line}\"]\n```\n\n{next}"
            ),
        );
    }
}

#[test]
fn length_counts_a_panel_in_the_pass_of_its_track() {
    // No variant of this master is for Go: only the panel names it, and it
    // is counted for Go's players (PT and EN) and for no other pass.
    let trees = fresh_trees("length_counts_the_panel_of_another_track");
    add_idea(&trees, "short", &SHORT_BLOCKS);
    add_long_panel(&trees, "go", 600);
    let report = trees.check();
    let found = messages(&report);
    assert_eq!(found.len(), 2, "{report}");
    assert!(
        found
            .iter()
            .all(|message| message.contains("chapter 1 with its questions (go track) has")),
        "{report}"
    );

    // A Java panel counts for Java (PT and EN), and for no other pass.
    let trees = fresh_trees("length_counts_the_panel_of_its_track");
    add_idea(&trees, "short", &SHORT_BLOCKS);
    add_long_panel(&trees, "java", 600);
    let report = trees.check();
    let found = messages(&report);
    assert_eq!(found.len(), 2, "{report}");
    assert!(
        found
            .iter()
            .all(|message| message.contains("chapter 1 with its questions has")),
        "{report}"
    );
}
