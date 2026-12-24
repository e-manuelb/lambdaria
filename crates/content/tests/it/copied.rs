//! Tests of the copy gate of `check-quiz` (`copied/`). The lessons are the
//! synthetic fixtures and every item here is made up (ADR 004).
//!
// Book ch. 11 (writing tests): each `#[test]` builds its own tree in a folder
// of its own, so the tests can run in parallel.

use std::fs;
use std::path::{Path, PathBuf};

use crate::common::{copy_dir, fixtures, fresh_dir};
use lambdaria_content::check::Report;
use lambdaria_content::copied::{self, COPY_BASELINE};
use lambdaria_content::{lesson, quiz};

const MASTER: &str = "core/networking/01-round-trip-time";

/// The program of the fixture lesson, word for word.
const LITERAL: &str = r#"public class Rtt {
    public static void main(String[] args) {
        long sentAt = 100;
        long replyAt = 160;
        System.out.println("rtt = " + (replyAt - sentAt) + " ms");
    }
}"#;

/// The same program with every name and value changed.
const RENAMED: &str = r#"public class Echo {
    public static void main(String[] argv) {
        long left = 7; // when the call left
        long back = 9000;
        System.out.println("took " + (back - left) + " seconds");
    }
}"#;

/// A program of its own about the same subject.
const ORIGINAL: &str = r#"static long slowest(long[] samples) {
    long worst = 0;
    for (long sample : samples) {
        worst = Math.max(worst, sample);
    }
    return worst;
}"#;

/// A sentence of the fixture lesson, eleven words long.
const SENTENCE: &str = "A request travels to the server, and the reply travels back.";

fn quiz_tree(name: &str) -> PathBuf {
    let root = fresh_dir(name);
    copy_dir(&fixtures().join("quiz"), &root);
    root
}

/// Appends one English choice question to the fixture master.
fn add_question(root: &Path, id: &str, code: &str, why: &str) {
    append(
        &root.join(MASTER).join("meta.toml"),
        &format!(
            "\n[[questions]]\nid = \"{id}\"\nchapter = 1\ntype = \"choice\"\nanswer = 0\ntag = \"neutral\"\n"
        ),
    );
    append(
        &root.join(MASTER).join("en.toml"),
        &format!(
            "\n[questions.{id}]\nq = \"Pick one.\"\noptions = [\"Yes\", \"No\"]\ncode = '''\n{code}\n'''\nwhy = \"{why}\"\n"
        ),
    );
}

fn append(path: &Path, more: &str) {
    let old = fs::read_to_string(path).unwrap();
    fs::write(path, old + more).unwrap();
}

fn check(root: &Path) -> Report {
    let content = lesson::load_tree(&fixtures().join("content")).unwrap();
    copied::check(&content, &quiz::load_tree(root).unwrap())
}

fn write_baseline(root: &Path) -> usize {
    let content = lesson::load_tree(&fixtures().join("content")).unwrap();
    copied::write_baseline(&content, &quiz::load_tree(root).unwrap()).unwrap()
}

fn errors(report: &Report) -> Vec<String> {
    report.errors.iter().map(ToString::to_string).collect()
}

fn baseline(root: &Path, id: &str, measure: &str, percent: usize) {
    let field = if measure == "code" { "code" } else { "why" };
    fs::create_dir_all(root.join("checks")).unwrap();
    fs::write(
        root.join(COPY_BASELINE),
        format!(
            "[[items]]\nfolder = \"{MASTER}\"\nid = \"{id}\"\nlang = \"en\"\nmeasure = \"{measure}\"\nfield = \"{field}\"\npercent = {percent}\n"
        ),
    )
    .unwrap();
}

#[test]
fn an_original_item_passes() {
    let root = quiz_tree("copied_original");
    add_question(&root, "new", ORIGINAL, "The maximum keeps the worst case.");
    let report = check(&root);
    assert!(report.is_ok(), "{report}");
}

#[test]
fn a_literal_or_renamed_program_fails() {
    for (name, code) in [("literal", LITERAL), ("renamed", RENAMED)] {
        let root = quiz_tree(&format!("copied_{name}"));
        add_question(&root, "new", code, "Short and new.");
        let found = errors(&check(&root));
        assert_eq!(found.len(), 1, "{found:#?}");
        let message = &found[0];
        assert!(
            message.contains("item new (en, code, code) is 100% like"),
            "{message}"
        );
        assert!(message.contains("en.md:"), "{message}");
        // Never the text of the item.
        assert!(!message.contains("println"), "{message}");
    }
}

#[test]
fn a_sentence_of_the_lesson_fails() {
    let root = quiz_tree("copied_sentence");
    add_question(&root, "new", ORIGINAL, SENTENCE);
    let found = errors(&check(&root));
    assert_eq!(found.len(), 1, "{found:#?}");
    assert!(
        found[0].contains("item new (en, text, why) is 100% like"),
        "{}",
        found[0]
    );
    assert!(!found[0].contains("request"), "{}", found[0]);
}

#[test]
fn the_baseline_allows_what_it_records_and_nothing_worse() {
    let root = quiz_tree("copied_baseline");
    add_question(&root, "old", LITERAL, "Short and new.");
    baseline(&root, "old", "code", 100);
    assert!(check(&root).is_ok());

    baseline(&root, "old", "code", 95);
    let found = errors(&check(&root));
    assert!(found[0].contains("the baseline allows 95%"), "{found:#?}");

    // A second copy is new: it is not in the baseline.
    baseline(&root, "old", "code", 100);
    add_question(&root, "new", RENAMED, "Short and new.");
    let found = errors(&check(&root));
    assert_eq!(found.len(), 1, "{found:#?}");
    assert!(found[0].contains("item new"), "{found:#?}");
}

#[test]
fn a_baseline_entry_no_longer_needed_is_stale() {
    let root = quiz_tree("copied_stale");
    add_question(&root, "old", ORIGINAL, "Short and new.");
    baseline(&root, "old", "code", 100);
    let found = errors(&check(&root));
    assert_eq!(found.len(), 1, "{found:#?}");
    assert!(found[0].contains("stale"), "{found:#?}");
}

#[test]
fn the_writer_records_once_and_then_only_shrinks() {
    let root = quiz_tree("copied_writer");
    add_question(&root, "old", LITERAL, "Short and new.");
    assert_eq!(write_baseline(&root), 1);
    assert!(check(&root).is_ok());

    add_question(&root, "new", RENAMED, "Short and new.");
    assert_eq!(write_baseline(&root), 1);
    let found = errors(&check(&root));
    assert_eq!(found.len(), 1, "{found:#?}");
    assert!(found[0].contains("item new"), "{found:#?}");

    // A value written by hand below the finding is never raised.
    baseline(&root, "old", "code", 91);
    write_baseline(&root);
    let text = fs::read_to_string(root.join(COPY_BASELINE)).unwrap();
    assert!(text.contains("percent = 91"), "{text}");
}

#[test]
fn a_sentence_wrapped_over_lines_still_fails() {
    let root = quiz_tree("copied_wrapped");
    let wrapped = SENTENCE.replace("server, and", "server,\\nand");
    add_question(&root, "new", ORIGINAL, &wrapped);
    let found = errors(&check(&root));
    assert_eq!(found.len(), 1, "{found:#?}");
    assert!(found[0].contains("(en, text, why) is 100%"), "{found:#?}");
}

#[test]
fn block_comments_do_not_hide_a_copy() {
    let root = quiz_tree("copied_block_comments");
    let padded = LITERAL.replace(
        "        long",
        "        /*\n         * words of no interest at all here\n         */\n        long",
    );
    add_question(&root, "new", &padded, "Short and new.");
    let found = errors(&check(&root));
    assert_eq!(found.len(), 1, "{found:#?}");
    assert!(found[0].contains("(en, code, code) is 100%"), "{found:#?}");
}

#[test]
fn a_copy_in_another_field_is_not_covered_by_the_baseline() {
    let root = quiz_tree("copied_other_field");
    add_question(&root, "old", LITERAL, SENTENCE);
    baseline(&root, "old", "code", 100);
    let found = errors(&check(&root));
    assert_eq!(found.len(), 1, "{found:#?}");
    assert!(found[0].contains("(en, text, why)"), "{found:#?}");
}

#[test]
fn the_writer_keeps_the_lowest_of_repeated_entries() {
    let root = quiz_tree("copied_repeated");
    add_question(&root, "old", LITERAL, "Short and new.");
    baseline(&root, "old", "code", 92);
    let once = fs::read_to_string(root.join(COPY_BASELINE)).unwrap();
    append(&root.join(COPY_BASELINE), &once.replace("92", "99"));
    write_baseline(&root);
    let text = fs::read_to_string(root.join(COPY_BASELINE)).unwrap();
    assert!(text.contains("percent = 92"), "{text}");
}

#[test]
fn a_whole_lesson_program_quoted_in_an_option_fails() {
    let root = quiz_tree("copied_quoted");
    add_question(&root, "new", ORIGINAL, "Short and new.");
    let text = root.join(MASTER).join("en.toml");
    let quoted = format!("options = [\"\"\"Run this: {LITERAL}\"\"\", \"No\"]");
    let new = fs::read_to_string(&text).unwrap().replace(
        "options = [\"Yes\", \"No\"]",
        &quoted.replace("\\n", "\\\\n"),
    );
    fs::write(&text, new).unwrap();
    let found = errors(&check(&root));
    assert!(
        found.iter().any(|e| e.contains("(en, code, option-0)")),
        "{found:#?}"
    );
}

#[test]
fn a_panel_of_the_lesson_counts_as_the_lesson() {
    let root = fresh_dir("copied_panel");
    copy_dir(&fixtures().join("content"), &root.join("content"));
    copy_dir(&fixtures().join("quiz"), &root.join("quiz"));
    let lesson = root.join("content").join(MASTER).join("en.md");
    let text = fs::read_to_string(&lesson).unwrap().replace(
        "title = \"One round trip\"",
        "title = \"One round trip\"\ncaption = \"A heron waits very still until the small fish swims close by.\"",
    );
    fs::write(&lesson, text).unwrap();
    add_question(
        &root.join("quiz"),
        "new",
        ORIGINAL,
        "A heron waits very still until the small fish swims close by.",
    );
    let content = lesson::load_tree(&root.join("content")).unwrap();
    let report = copied::check(&content, &quiz::load_tree(&root.join("quiz")).unwrap());
    let found = errors(&report);
    assert_eq!(found.len(), 1, "{found:#?}");
    assert!(found[0].contains("item new (en, text, why)"), "{found:#?}");
}

#[test]
fn a_boss_item_is_compared_with_the_lessons_the_boss_requires() {
    let root = quiz_tree("copied_boss");
    let path = root.join("bosses/lag-wraith/en.toml");
    let text = fs::read_to_string(&path).unwrap().replace(
        "why = \"The server's work happens between the request arriving and the reply leaving.\"",
        &format!("why = \"{SENTENCE}\""),
    );
    fs::write(&path, text).unwrap();
    let found = errors(&check(&root));
    assert_eq!(found.len(), 1, "{found:#?}");
    assert!(found[0].contains("item p2-1 (en, text, why)"), "{found:#?}");
}

#[test]
fn a_track_variant_is_a_finding_of_its_own() {
    let root = fresh_dir("copied_variant");
    copy_dir(&fixtures().join("variants-quiz"), &root);
    let folder = "core/money/01-cents";
    let content = lesson::load_tree(&fixtures().join("variants")).unwrap();
    let report = |root: &Path| copied::check(&content, &quiz::load_tree(root).unwrap());
    let before = errors(&report(&root)).len();
    // A sentence every view of the lesson shows, put into the Rust variant.
    let sentence = "Whole-number sums lose no cents.";
    let path = root.join(folder).join("en.toml");
    let text = fs::read_to_string(&path).unwrap().replace(
        "why = \"The program adds nothing to the output.\"",
        &format!("why = \"{sentence}\""),
    );
    fs::write(&path, text).unwrap();
    let found = errors(&report(&root));
    assert_eq!(found.len(), before + 1, "{found:#?}");
    assert!(
        found
            .iter()
            .any(|e| e.contains("item c1-q2 (en, text, rust variant, why)")),
        "{found:#?}"
    );
}

#[test]
fn a_python_folder_strips_python_comments() {
    let root = fresh_dir("copied_python");
    let folder = root.join("python/python-basics/01-hello");
    fs::create_dir_all(&folder).unwrap();
    fs::write(
        folder.join("meta.toml"),
        "master = \"hello\"\n\n[[questions]]\nid = \"new\"\nchapter = 1\ntype = \"choice\"\nanswer = 0\ntag = \"neutral\"\n",
    )
    .unwrap();
    // The lesson's `tasks.py` program, with a comment on every line.
    let code = "import asyncio\n\nasync def fetch(name: str, seconds: float) -> int:  # one\n    await asyncio.sleep(seconds)  # two words here\n    return len(name)  # three more words here\n\nasync def main() -> None:  # four\n    async with asyncio.TaskGroup() as group:  # five\n        first = group.create_task(fetch(\"a\", 0.2))  # six\n        second = group.create_task(fetch(\"b\", 0.1))  # seven\n    print(f\"total = {first.result() + second.result()}\")  # eight\n\nasyncio.run(main())  # nine";
    fs::write(
        folder.join("en.toml"),
        format!(
            "[questions.new]\nq = \"Pick one.\"\noptions = [\"Yes\", \"No\"]\ncode = '''\n{code}\n'''\nwhy = \"Short and new.\"\n"
        ),
    )
    .unwrap();
    fs::copy(folder.join("en.toml"), folder.join("pt.toml")).unwrap();
    let content = lesson::load_tree(&fixtures().join("python-content")).unwrap();
    let report = copied::check(&content, &quiz::load_tree(&root).unwrap());
    let found = errors(&report);
    assert!(
        found
            .iter()
            .any(|e| e.contains("item new (en, code, code) is 100%")),
        "{found:#?}"
    );
}

/// Puts `option` as the first option of a new question and returns the errors.
fn with_option(name: &str, option: &str) -> Vec<String> {
    let root = quiz_tree(name);
    add_question(&root, "new", ORIGINAL, "Short and new.");
    let path = root.join(MASTER).join("en.toml");
    let text = fs::read_to_string(&path).unwrap().replace(
        "options = [\"Yes\", \"No\"]",
        &format!("options = ['''{option}''', \"No\"]"),
    );
    fs::write(&path, text).unwrap();
    errors(&check(&root))
}

#[test]
fn a_program_quoted_in_markdown_backticks_fails() {
    for (name, option) in [
        ("fenced", format!("Run this:\n```java\n{LITERAL}\n```")),
        ("inline", format!("Run this: `{LITERAL}`")),
    ] {
        let found = with_option(&format!("copied_{name}"), &option);
        assert!(
            found.iter().any(|e| e.contains("(en, code, option-0)")),
            "{name}: {found:#?}"
        );
    }
}

#[test]
fn a_program_quoted_in_a_boss_attack_fails() {
    let root = quiz_tree("copied_attack");
    let path = root.join("bosses/lag-wraith/en.toml");
    let text = fs::read_to_string(&path).unwrap().replace(
        "text = \"TICKET-1 · The checkout page spins for minutes when the payment service is slow.\"",
        &format!("text = '''\n{LITERAL}\n'''"),
    );
    fs::write(&path, text).unwrap();
    let found = errors(&check(&root));
    assert!(
        found
            .iter()
            .any(|e| e.contains("item endless-spinner (en, code, text)")),
        "{found:#?}"
    );
}

/// Replaces the log of the fixture incident.
fn set_log(root: &Path, log: &str) {
    let path = root.join(MASTER).join("en.toml");
    let text = fs::read_to_string(&path).unwrap();
    let (before, rest) = text.split_once("log = \"\"\"\n").unwrap();
    let (_, after) = rest.split_once("\"\"\"\n").unwrap();
    fs::write(&path, format!("{before}log = '''\n{log}\n'''\n{after}")).unwrap();
}

#[test]
fn a_lesson_block_pasted_as_a_log_fails() {
    for lang in ["text", "sql", "java"] {
        // The fixture program, as a block of another language.
        let content = fresh_dir(&format!("copied_log_content_{lang}"));
        copy_dir(&fixtures().join("content"), &content);
        let lesson_file = content.join(MASTER).join("en.md");
        let text = fs::read_to_string(&lesson_file).unwrap();
        fs::write(
            &lesson_file,
            text.replace("```java\n", &format!("```{lang}\n")),
        )
        .unwrap();
        let root = quiz_tree(&format!("copied_log_{lang}"));
        set_log(&root, LITERAL);
        let report = copied::check(
            &lesson::load_tree(&content).unwrap(),
            &quiz::load_tree(&root).unwrap(),
        );
        let found = errors(&report);
        assert_eq!(found.len(), 1, "{lang}: {found:#?}");
        assert!(
            found[0].contains("item c2-incident-1 (en, text, log) is 100% like"),
            "{}",
            found[0]
        );
    }
}

#[test]
fn a_lesson_output_pasted_as_a_log_fails() {
    // Short lines, as a program prints them: no line alone has ten words.
    const OUTPUT: &str = "rtt = 60 ms\nrtt = 61 ms\nrtt = 62 ms\nrtt = 63 ms";
    let content = fresh_dir("copied_log_content_output");
    copy_dir(&fixtures().join("content"), &content);
    let lesson_file = content.join(MASTER).join("en.md");
    let text = fs::read_to_string(&lesson_file).unwrap();
    let longer = text.replace(
        "```output\nrtt = 60 ms\n```",
        &format!("```output\n{OUTPUT}\n```"),
    );
    assert_ne!(longer, text);
    fs::write(&lesson_file, longer).unwrap();
    let root = quiz_tree("copied_log_output");
    set_log(&root, OUTPUT);
    let report = copied::check(
        &lesson::load_tree(&content).unwrap(),
        &quiz::load_tree(&root).unwrap(),
    );
    let found = errors(&report);
    assert_eq!(found.len(), 1, "{found:#?}");
    assert!(
        found[0].contains("item c2-incident-1 (en, text, log) is 100% like"),
        "{}",
        found[0]
    );
}

/// The closing line of any rustc report.
const FOOTER: &str = "For more information about this error, try `rustc --explain E0000`.";

/// The fixture lesson with `output` as its output, and a quiz with `log`.
fn log_against_output(name: &str, output: &str, log: &str) -> (PathBuf, PathBuf) {
    let content = fresh_dir(&format!("{name}_content"));
    copy_dir(&fixtures().join("content"), &content);
    let lesson_file = content.join(MASTER).join("en.md");
    let text = fs::read_to_string(&lesson_file).unwrap();
    let changed = text.replace(
        "```output\nrtt = 60 ms\n```",
        &format!("```output\n{output}\n```"),
    );
    assert_ne!(changed, text);
    fs::write(&lesson_file, changed).unwrap();
    let root = quiz_tree(name);
    set_log(&root, log);
    (content, root)
}

fn check_trees((content, root): &(PathBuf, PathBuf)) -> Report {
    copied::check(
        &lesson::load_tree(content).unwrap(),
        &quiz::load_tree(root).unwrap(),
    )
}

/// A log and an output that share nothing but standard compiler lines.
fn boilerplate_only(name: &str) -> (PathBuf, PathBuf) {
    log_against_output(
        name,
        &format!("the kettle is cold\n   |     ---- borrow later used here\n{FOOTER}"),
        &format!("the oven is warm\n   |     ---- borrow later used here\n{FOOTER}"),
    )
}

#[test]
fn a_baselined_log_keeps_its_value_with_compiler_lines() {
    let trees = boilerplate_only("copied_log_baselined");
    let (content, root) = &trees;
    fs::create_dir_all(root.join("checks")).unwrap();
    fs::write(
        root.join(COPY_BASELINE),
        format!(
            "[[items]]\nfolder = \"{MASTER}\"\nid = \"c2-incident-1\"\nlang = \"en\"\nmeasure = \"text\"\nfield = \"log\"\npercent = 100\n"
        ),
    )
    .unwrap();

    // A new finding makes the gate measure again without the compiler lines.
    add_question(root, "new", LITERAL, "Short and new.");

    // The baselined log is neither stale nor lower than recorded.
    let report = check_trees(&trees);
    let found = errors(&report);
    assert_eq!(found.len(), 1, "{found:#?}");
    assert!(found[0].contains("item new"), "{found:#?}");
    assert!(report.warnings.is_empty(), "{:#?}", report.warnings);

    let written = copied::write_baseline(
        &lesson::load_tree(content).unwrap(),
        &quiz::load_tree(root).unwrap(),
    )
    .unwrap();
    assert_eq!(written, 1);
    let text = fs::read_to_string(root.join(COPY_BASELINE)).unwrap();
    assert!(text.contains("percent = 100"), "{text}");
}

#[test]
fn standard_compiler_lines_in_a_log_pass() {
    let trees = boilerplate_only("copied_log_boilerplate");
    let found = errors(&check_trees(&trees));
    assert!(found.is_empty(), "{found:#?}");
}

#[test]
fn a_new_baseline_leaves_out_standard_compiler_lines() {
    let (content, root) = boilerplate_only("copied_log_new_baseline");
    let written = copied::write_baseline(
        &lesson::load_tree(&content).unwrap(),
        &quiz::load_tree(&root).unwrap(),
    )
    .unwrap();
    assert_eq!(written, 0);
}

#[test]
fn a_copied_output_with_compiler_lines_still_fails() {
    let output = format!("rtt = 60 ms\nrtt = 61 ms\nrtt = 62 ms\nrtt = 63 ms\n{FOOTER}");
    let trees = log_against_output("copied_log_with_footer", &output, &output);
    let found = errors(&check_trees(&trees));
    assert_eq!(found.len(), 1, "{found:#?}");
    assert!(
        found[0].contains("item c2-incident-1 (en, text, log) is 100% like"),
        "{}",
        found[0]
    );
}

#[test]
fn a_compiler_line_inside_an_output_does_not_hide_a_copy() {
    // Each side of the footer is too short to count on its own.
    let above = "the copper kettle hums beside the stove";
    let below = "until the baker lifts it away again";
    let trees = log_against_output(
        "copied_log_split_output",
        &format!("{above}\n{FOOTER}\n{below}"),
        &format!("{above}\n{FOOTER}\n{below}"),
    );
    let found = errors(&check_trees(&trees));
    assert_eq!(found.len(), 1, "{found:#?}");
    assert!(
        found[0].contains("item c2-incident-1 (en, text, log)"),
        "{}",
        found[0]
    );
}

#[test]
fn a_short_line_of_a_program_in_a_log_passes() {
    let root = quiz_tree("copied_log_short");
    let line = LITERAL.lines().nth(4).unwrap();
    set_log(
        &root,
        &format!("10:00:01 the job began\n{line}\n10:00:09 the job ended"),
    );
    let report = check(&root);
    assert!(report.is_ok(), "{report}");
}
