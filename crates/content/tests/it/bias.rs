//! Tests of the length-bias gate of `check-quiz` (`bias.rs`). Every text here
//! is made up of repeated letters: nothing comes from the quiz (ADR 004).

use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};

use crate::common::{copy_dir, fixtures, fresh_dir};
use lambdaria_content::bias::{self, BIAS_BASELINE};
use lambdaria_content::check::Report;
use lambdaria_content::{cross, quiz};

/// Where the right option (index 0) stands by length in one item.
#[derive(Clone, Copy)]
enum Right {
    Longest,
    Shortest,
    Middle,
    /// Tied for longest with one other option.
    TiedLongest,
}

impl Right {
    fn options(self) -> &'static str {
        match self {
            Right::Longest => r#"["aaaaaa", "bbbb", "cc"]"#,
            Right::Shortest => r#"["aa", "bbbb", "cccccc"]"#,
            Right::Middle => r#"["aaaa", "bbbbbb", "cc"]"#,
            Right::TiedLongest => r#"["aaaaaa", "bbbbbb", "cc"]"#,
        }
    }
}

fn mix(longest: usize, shortest: usize, middle: usize) -> Vec<Right> {
    let mut items = vec![Right::Longest; longest];
    items.extend(vec![Right::Shortest; shortest]);
    items.extend(vec![Right::Middle; middle]);
    items
}

/// Writes a quiz master `core/<island>/01-m` with one choice question per
/// entry of `items`, the same in PT and EN.
fn write_island(root: &Path, island: &str, items: &[Right]) {
    let dir = root.join("core").join(island).join("01-m");
    fs::create_dir_all(&dir).unwrap();
    let mut meta = "master = \"m\"\n".to_string();
    let mut text = String::new();
    for (index, right) in items.iter().enumerate() {
        write!(
            meta,
            "\n[[questions]]\nid = \"q{index}\"\nchapter = 1\ntype = \"choice\"\nanswer = 0\ntag = \"neutral\"\n"
        )
        .unwrap();
        write!(
            text,
            "\n[questions.q{index}]\nq = \"q\"\noptions = {}\nwhy = \"w\"\n",
            right.options()
        )
        .unwrap();
    }
    fs::write(dir.join("meta.toml"), meta).unwrap();
    fs::write(dir.join("pt.toml"), &text).unwrap();
    fs::write(dir.join("en.toml"), &text).unwrap();
}

fn tree(name: &str, items: &[Right]) -> PathBuf {
    let root = fresh_dir(name);
    write_island(&root, "isle", items);
    root
}

fn check(root: &Path) -> Report {
    bias::check(&quiz::load_tree(root).unwrap())
}

fn messages(report: &Report) -> Vec<String> {
    report.errors.iter().map(ToString::to_string).collect()
}

fn write_baseline_entry(root: &Path, direction: &str, percent: &str) {
    fs::create_dir_all(root.join("checks")).unwrap();
    let mut text = String::new();
    for lang in ["pt", "en"] {
        write!(
            text,
            "[[islands]]\nisland = \"core/isle\"\nlang = \"{lang}\"\ndirection = \"{direction}\"\npercent = {percent}\n"
        )
        .unwrap();
    }
    fs::write(root.join(BIAS_BASELINE), text).unwrap();
}

#[test]
fn longest_above_the_limit_fails_in_each_language() {
    let report = check(&tree("bias_longest", &mix(10, 0, 10)));
    let found = messages(&report);
    assert_eq!(found.len(), 2, "{found:#?}");
    for (message, lang) in found.iter().zip(["pt", "en"]) {
        assert!(message.contains("core/isle"), "{message}");
        assert!(message.contains(&format!("({lang})")), "{message}");
        assert!(
            message.contains("longest in 10 of 20 items (50.00%)"),
            "{message}"
        );
        // Never an item id or an option.
        assert!(
            !message.contains("q0") && !message.contains("aaaa"),
            "{message}"
        );
    }
}

#[test]
fn shortest_above_the_limit_fails() {
    let report = check(&tree("bias_shortest", &mix(0, 10, 10)));
    let found = messages(&report);
    assert_eq!(found.len(), 2, "{found:#?}");
    assert!(found[0].contains("shortest in 10 of 20"), "{}", found[0]);
}

#[test]
fn exactly_the_limit_passes() {
    // 9 of 20 is 45%.
    let report = check(&tree("bias_exact", &mix(9, 9, 2)));
    assert!(report.is_ok(), "{report}");
}

#[test]
fn fewer_than_twenty_items_are_not_judged() {
    let report = check(&tree("bias_small", &mix(19, 0, 0)));
    assert!(report.is_ok(), "{report}");
}

#[test]
fn a_tie_shares_the_credit() {
    // 18 ties of two count as 9 of 20; 19 count as 9.5.
    let mut items = vec![Right::TiedLongest; 18];
    items.extend([Right::Middle; 2]);
    assert!(check(&tree("bias_tie_ok", &items)).is_ok());
    items[18] = Right::TiedLongest;
    let found = messages(&check(&tree("bias_tie_over", &items)));
    assert!(found[0].contains("9.50 of 20 items (47.50%)"), "{found:#?}");
}

#[test]
fn question_variants_count_as_items() {
    let root = tree("bias_variants", &mix(0, 0, 19));
    let dir = root.join("core/isle/01-m");
    let append = |name: &str, more: &str| {
        let path = dir.join(name);
        let text = fs::read_to_string(&path).unwrap() + more;
        fs::write(path, text).unwrap();
    };
    // The variant belongs to the last question, `q18`.
    append(
        "meta.toml",
        "\n[[questions.variants]]\ntrack = \"rust\"\nanswer = 0\nlang = \"rust\"\ntag = \"rust\"\n",
    );
    for name in ["pt.toml", "en.toml"] {
        append(
            name,
            "\n[questions.q18.variants.rust]\nq = \"q\"\noptions = [\"aaaaaa\", \"bbbb\", \"cc\"]\nwhy = \"w\"\n",
        );
    }
    let measures = bias::measure(&quiz::load_tree(&root).unwrap());
    assert_eq!(measures.len(), 2);
    assert_eq!(measures[0].items, 20);
    assert_eq!(measures[0].longest_count(), 1.0);
}

#[test]
fn baseline_lets_a_known_island_pass_until_it_gets_worse() {
    let root = tree("bias_baseline", &mix(12, 0, 8));
    write_baseline_entry(&root, "longest", "60.00");
    assert!(check(&root).is_ok(), "{}", check(&root));

    write_baseline_entry(&root, "longest", "59.99");
    let found = messages(&check(&root));
    assert_eq!(found.len(), 2, "{found:#?}");
    assert!(found[0].contains("baseline allows 59.99%"), "{}", found[0]);
}

#[test]
fn an_improved_island_passes_with_a_warning() {
    let root = tree("bias_improved", &mix(11, 0, 9));
    write_baseline_entry(&root, "longest", "60.00");
    let report = check(&root);
    assert!(report.is_ok(), "{report}");
    assert_eq!(report.warnings.len(), 2, "{report}");
    assert!(report.warnings[0].to_string().contains("can be lowered"));
}

#[test]
fn an_entry_for_a_fixed_island_is_stale() {
    let root = tree("bias_stale", &mix(9, 0, 11));
    write_baseline_entry(&root, "longest", "60.00");
    let found = messages(&check(&root));
    assert_eq!(found.len(), 2, "{found:#?}");
    assert!(found[0].contains("stale"), "{}", found[0]);
}

#[test]
fn a_new_island_above_the_limit_fails_despite_the_baseline() {
    let root = tree("bias_new", &mix(12, 0, 8));
    write_island(&root, "newland", &mix(12, 0, 8));
    write_baseline_entry(&root, "longest", "60.00");
    let found = messages(&check(&root));
    assert_eq!(found.len(), 2, "{found:#?}");
    assert!(found.iter().all(|message| message.contains("core/newland")));
}

#[test]
fn writing_the_baseline_only_lowers_it() {
    let root = tree("bias_write", &mix(12, 0, 8));
    let load = || quiz::load_tree(&root).unwrap();
    // No file yet: the islands above the limit are recorded.
    assert_eq!(bias::write_baseline(&load()).unwrap(), 2);
    assert!(check(&root).is_ok());

    // A new island does not enter, and a worse one keeps the old value.
    write_island(&root, "newland", &mix(12, 0, 8));
    write_island(&root, "isle", &mix(14, 0, 6));
    assert_eq!(bias::write_baseline(&load()).unwrap(), 2);
    let text = fs::read_to_string(root.join(BIAS_BASELINE)).unwrap();
    assert!(text.contains("percent = 60.00"), "{text}");
    assert!(!text.contains("newland"), "{text}");

    // A better value is taken, and a fixed island leaves.
    write_island(&root, "isle", &mix(11, 0, 9));
    assert_eq!(bias::write_baseline(&load()).unwrap(), 2);
    let text = fs::read_to_string(root.join(BIAS_BASELINE)).unwrap();
    assert!(text.contains("percent = 55.00"), "{text}");
    write_island(&root, "isle", &mix(9, 0, 11));
    assert_eq!(bias::write_baseline(&load()).unwrap(), 0);
}

#[test]
fn check_quiz_runs_the_gate_and_the_import_does_not() {
    let root = fresh_dir("bias_cross");
    copy_dir(&fixtures().join("content"), &root.join("content"));
    copy_dir(&fixtures().join("quiz"), &root.join("quiz"));
    write_island(&root.join("quiz"), "isle", &mix(20, 0, 0));
    // The made-up island has no lessons, so the cross check reports that
    // too; only the gate's lines matter here.
    let report = cross::run(&root.join("content"), &root.join("quiz"));
    let gate = messages(&report)
        .into_iter()
        .filter(|message| message.contains("length bias"))
        .count();
    assert_eq!(gate, 2, "{report}");
}
