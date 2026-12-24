//! Tests of the parity gate of `check-quiz` (`parity/`). The lessons are the
//! synthetic fixtures, with a program added, and every item here is made up
//! (ADR 004).
//!
// Book ch. 11 (writing tests): each `#[test]` builds its own tree in a folder
// of its own, so the tests can run in parallel.

use std::fs;
use std::path::{Path, PathBuf};

use crate::common::{copy_dir, edit, fixtures, fresh_dir};
use lambdaria_content::check::Report;
use lambdaria_content::parity::{self, PARITY_BASELINE};
use lambdaria_content::{lesson, quiz};

const MASTER: &str = "core/networking/01-round-trip-time";

/// A tree pair: the quiz fixture, and lessons that translate `lineCount`
/// but not `total`.
struct Tree {
    content: PathBuf,
    quiz: PathBuf,
}

fn tree(name: &str) -> Tree {
    let root = fresh_dir(name);
    let tree = Tree {
        content: root.join("content"),
        quiz: root.join("quiz"),
    };
    copy_dir(&fixtures().join("content"), &tree.content);
    copy_dir(&fixtures().join("quiz"), &tree.quiz);
    for (file, name) in [("pt.md", "somarZorbs"), ("en.md", "sumZorbs")] {
        edit(
            &tree.content.join(MASTER).join(file),
            "public class Rtt {\n",
            &format!("public class Rtt {{\n    static void {name}(int total) {{}}\n"),
        );
    }
    tree
}

fn append(path: &Path, more: &str) {
    let old = fs::read_to_string(path).unwrap();
    fs::write(path, old + more).unwrap();
}

/// Adds one question with its PT and EN code and `why`.
fn add_question(tree: &Tree, id: &str, pt: (&str, &str), en: (&str, &str)) {
    let master = tree.quiz.join(MASTER);
    append(
        &master.join("meta.toml"),
        &format!(
            "\n[[questions]]\nid = \"{id}\"\nchapter = 1\ntype = \"choice\"\nanswer = 0\ntag = \"neutral\"\n"
        ),
    );
    for (file, (code, why)) in [("pt.toml", pt), ("en.toml", en)] {
        append(
            &master.join(file),
            &format!(
                "\n[questions.{id}]\nq = \"?\"\noptions = [\"a\", \"b\"]\ncode = '''\n{code}\n'''\nwhy = \"{why}\"\n"
            ),
        );
    }
}

fn add_code(tree: &Tree, id: &str, pt: &str, en: &str) {
    add_question(tree, id, (pt, "."), (en, "."));
}

fn check(tree: &Tree) -> Report {
    let content = lesson::load_tree(&tree.content).unwrap();
    parity::check(&content, &quiz::load_tree(&tree.quiz).unwrap())
}

fn write_baseline(tree: &Tree) -> usize {
    let content = lesson::load_tree(&tree.content).unwrap();
    parity::write_baseline(&content, &quiz::load_tree(&tree.quiz).unwrap()).unwrap()
}

fn errors(report: &Report) -> Vec<String> {
    report.errors.iter().map(ToString::to_string).collect()
}

fn warnings(report: &Report) -> Vec<String> {
    report.warnings.iter().map(ToString::to_string).collect()
}

/// Asserts one error that says `what`.
fn one_error(report: &Report, what: &str) {
    let errors = errors(report);
    assert_eq!(errors.len(), 1, "{errors:?}");
    assert!(errors[0].contains(what), "{errors:?}");
}

#[test]
fn a_faithful_translation_passes() {
    let tree = tree("parity-clean");
    add_code(
        &tree,
        "c1-p1",
        "long enviado = 10; // saiu\nsay(\"oi\", enviado);",
        "long sent = 10; // left\nsay(\"hello\", sent);",
    );
    let report = check(&tree);
    assert_eq!(errors(&report), Vec::<String>::new());
    assert_eq!(warnings(&report), Vec::<String>::new());
}

#[test]
fn each_kind_of_difference_is_named_with_its_line() {
    for (name, pt, en, what) in [
        ("lines", "a();", "a();\nb();", "lines, block line 2"),
        (
            "numbers",
            "a();\nx = 1;",
            "a();\nx = 2;",
            "numbers, block line 2",
        ),
        ("operators", "x < y", "x <= y", "operators, block line 1"),
        (
            "structure",
            "while (x) {}",
            "if (x) {}",
            "structure, block line 1",
        ),
    ] {
        let tree = tree(&format!("parity-{name}"));
        add_code(&tree, "c1-p1", pt, en);
        one_error(&check(&tree), &format!("item c1-p1 (code), {what}"));
    }
}

#[test]
fn findings_never_print_the_text() {
    let tree = tree("parity-private");
    add_code(&tree, "c1-p1", "segredo = 1;", "secret = 2;");
    let message = errors(&check(&tree)).join("\n");
    assert!(
        !message.contains("segredo") && !message.contains("secret"),
        "{message}"
    );
}

#[test]
fn an_incident_log_is_held_to_its_lines_and_numbers() {
    let tree = tree("parity-log");
    let pt = tree.quiz.join(MASTER).join("pt.toml");
    let en = tree.quiz.join(MASTER).join("en.toml");
    assert_eq!(errors(&check(&tree)), Vec::<String>::new());
    let text = fs::read_to_string(&pt).unwrap();
    let start = text.find("[incidents.c2-incident-1]").unwrap();
    let log = start + text[start..].find("log = ").unwrap();
    let quote = &text[log + 6..log + 9];
    fs::write(
        &pt,
        format!(
            "{}log = {quote}\n987654\n{}",
            &text[..log],
            &text[log + 9..]
        ),
    )
    .unwrap();
    assert!(en.exists());
    let errors = errors(&check(&tree));
    assert!(
        errors
            .iter()
            .any(|error| error.contains("item c2-incident-1 (log)")),
        "{errors:?}"
    );
}

#[test]
fn a_quoted_name_the_pt_code_does_not_have_is_an_error() {
    let tree = tree("parity-quoted");
    add_question(
        &tree,
        "c1-p1",
        ("sai = 1;", "Veja `out`."),
        ("out = 1;", "See `out`."),
    );
    one_error(&check(&tree), "item c1-p1 (text), quoted, text field 4");
}

#[test]
fn a_name_the_lesson_translates_is_a_warning() {
    let tree = tree("parity-identifier");
    add_code(&tree, "c1-p1", "sumZorbs(1);", "sumZorbs(1);");
    let report = check(&tree);
    assert_eq!(errors(&report), Vec::<String>::new());
    let warnings = warnings(&report);
    assert_eq!(warnings.len(), 1, "{warnings:?}");
    assert!(
        warnings[0].contains("identifier, block line 1"),
        "{warnings:?}"
    );
    // A warning is never written to the baseline.
    assert_eq!(write_baseline(&tree), 0);
}

#[test]
fn the_baseline_hides_what_it_records_and_only_shrinks() {
    let tree = tree("parity-baseline");
    add_code(&tree, "c1-p1", "x = 1;\ny = 2;", "x = 3;\ny = 4;");
    assert_eq!(write_baseline(&tree), 1);
    assert_eq!(errors(&check(&tree)), Vec::<String>::new());

    // A new finding is not added by the writer and still fails.
    add_code(&tree, "c1-p2", "z = 1;", "z = 2;");
    assert_eq!(write_baseline(&tree), 1);
    one_error(&check(&tree), "item c1-p2");
}

#[test]
fn a_baseline_value_bounds_the_lines_and_goes_stale() {
    let tree = tree("parity-stale");
    add_code(&tree, "c1-p1", "x = 1;\ny = 2;", "x = 3;\ny = 4;");
    let path = tree.quiz.join(PARITY_BASELINE);
    let entry = |lines: usize| {
        format!(
            "[[items]]\nfolder = \"{MASTER}\"\nid = \"c1-p1\"\nfield = \"code\"\nkind = \"numbers\"\nlines = {lines}\n"
        )
    };
    fs::create_dir_all(path.parent().unwrap()).unwrap();

    fs::write(&path, entry(1)).unwrap();
    one_error(&check(&tree), "the baseline allows 1");

    fs::write(&path, entry(3)).unwrap();
    let report = check(&tree);
    assert_eq!(errors(&report), Vec::<String>::new());
    assert!(warnings(&report)[0].contains("can be lowered"));

    fs::write(&path, entry(2) + &entry(2)).unwrap();
    one_error(&check(&tree), "parity baseline entry");

    fs::write(&path, entry(2).replace("c1-p1", "c1-gone") + &entry(2)).unwrap();
    one_error(&check(&tree), "stale parity baseline entry");
}

/// Replaces the first `from` in both languages of one quiz folder.
fn edit_texts(tree: &Tree, folder: &str, pt: (&str, &str), en: (&str, &str)) {
    let folder = tree.quiz.join(folder);
    edit(&folder.join("pt.toml"), pt.0, pt.1);
    edit(&folder.join("en.toml"), en.0, en.1);
}

#[test]
fn a_trap_is_held_to_its_code_and_quoted_names() {
    let tree = tree("parity-trap");
    edit_texts(
        &tree,
        MASTER,
        ("int timeoutMs = 3;", "int timeoutMs = 4;"),
        ("int timeoutMs = 3;", "int timeoutMs = 3;"),
    );
    one_error(
        &check(&tree),
        "item c1-trap-1 (code), numbers, block line 3",
    );

    edit_texts(
        &tree,
        MASTER,
        ("int timeoutMs = 4;", "int esperaMs = 3;"),
        ("\"Three of what?\"", "\"Three of what?\""),
    );
    edit_texts(
        &tree,
        MASTER,
        ("\"Três de quê?\"", "\"`timeoutMs` de quê?\""),
        ("\"Three of what?\"", "\"Three of what?\""),
    );
    edit_texts(
        &tree,
        MASTER,
        ("+ timeoutMs +", "+ esperaMs +"),
        ("+ timeoutMs +", "+ timeoutMs +"),
    );
    one_error(&check(&tree), "item c1-trap-1 (text), quoted, text field 1");
}

#[test]
fn a_track_variant_is_compared_on_its_own() {
    let tree = tree("parity-variant");
    add_code(&tree, "c1-p1", "x = 1", "x = 1");
    append(
        &tree.quiz.join(MASTER).join("meta.toml"),
        "\n[[questions.variants]]\ntrack = \"python\"\nanswer = 0\ntag = \"neutral\"\n",
    );
    // `//` divides in Python, so the 2 and the 3 are read.
    for (file, code) in [("pt.toml", "x = 7 // 2"), ("en.toml", "x = 7 // 3")] {
        append(
            &tree.quiz.join(MASTER).join(file),
            &format!(
                "\n[questions.c1-p1.variants.python]\nq = \"?\"\noptions = [\"a\", \"b\"]\ncode = '''\n{code}\n'''\nwhy = \".\"\n"
            ),
        );
    }
    one_error(
        &check(&tree),
        "item c1-p1 (python variant, code), numbers, block line 1",
    );
}

#[test]
fn an_original_is_read_in_the_language_it_declares() {
    let tree = tree("parity-declared");
    add_code(&tree, "c1-p1", "x = 7; // um: sim", "x = 7; // one, yes");
    // After a finished statement `//` is a comment even with no language.
    assert_eq!(errors(&check(&tree)), Vec::<String>::new());
    edit(
        &tree.quiz.join(MASTER).join("meta.toml"),
        "id = \"c1-p1\"\n",
        "id = \"c1-p1\"\nlang = \"python\"\n",
    );
    one_error(&check(&tree), "item c1-p1 (code), operators");
}

#[test]
fn only_one_side_having_code_is_a_difference() {
    let tree = tree("parity-one-side");
    add_code(&tree, "c1-p1", "x = 1", "x = 1");
    edit(
        &tree.quiz.join(MASTER).join("en.toml"),
        "code = '''\nx = 1\n'''\n",
        "",
    );
    one_error(&check(&tree), "item c1-p1 (code), lines, block line 1");
}

const BOSS: &str = "bosses/lag-wraith";

#[test]
fn a_boss_phase_two_question_is_compared() {
    let tree = tree("parity-boss-phase2");
    edit_texts(
        &tree,
        BOSS,
        ("[phase2.p2-1]\n", "[phase2.p2-1]\ncode = \"zz = 7\"\n"),
        ("[phase2.p2-1]\n", "[phase2.p2-1]\ncode = \"zz = 8\"\n"),
    );
    one_error(&check(&tree), "item p2-1 (code), numbers");
}

#[test]
fn a_boss_log_is_compared_and_a_ticket_is_not() {
    let tree = tree("parity-boss-log");
    // The fixture's one attack is a ticket: its numbers may differ.
    edit_texts(
        &tree,
        BOSS,
        ("TICKET-1", "TICKET-7"),
        ("TICKET-1", "TICKET-8"),
    );
    assert_eq!(errors(&check(&tree)), Vec::<String>::new());
    edit(
        &tree.quiz.join(BOSS).join("meta.toml"),
        "format = \"ticket\"",
        "format = \"log\"",
    );
    one_error(&check(&tree), "item endless-spinner (log), numbers");
}

#[test]
fn a_recorded_finding_that_gets_worse_keeps_its_value() {
    let tree = tree("parity-worse");
    add_code(&tree, "c1-p1", "x = 1\ny = 2", "x = 3\ny = 2");
    assert_eq!(write_baseline(&tree), 1);
    edit(&tree.quiz.join(MASTER).join("en.toml"), "y = 2", "y = 4");
    assert_eq!(write_baseline(&tree), 1);
    let written = fs::read_to_string(tree.quiz.join(PARITY_BASELINE)).unwrap();
    assert!(written.contains("lines = 1\n"), "{written}");
    one_error(&check(&tree), "the baseline allows 1");
}
