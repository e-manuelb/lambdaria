//! Tests of the length-bias gate of `check-quiz` (`bias.rs`). Every text here
//! is made up of repeated letters: nothing comes from the quiz (ADR 004).

use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};

use crate::common::{copy_dir, fixtures, fresh_dir};
use lambdaria_content::bias::{self, BIAS_BASELINE, ChapterTracks, MIDDLE_BASELINE};
use lambdaria_content::check::Report;
use lambdaria_content::{cross, quiz};
use lambdaria_shared::content::Track;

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

/// The gate on a quiz tree whose chapters have no variants of their own.
fn check(root: &Path) -> Report {
    bias::check(&quiz::load_tree(root).unwrap(), &ChapterTracks::new())
}

fn measure(root: &Path) -> Vec<bias::Measure> {
    bias::measure(&quiz::load_tree(root).unwrap(), &ChapterTracks::new())
}

fn write_baseline(root: &Path) -> usize {
    bias::write_baseline(&quiz::load_tree(root).unwrap(), &ChapterTracks::new()).unwrap()
}

/// Appends to one file of the `core/isle` master.
fn append(root: &Path, name: &str, more: &str) {
    let path = root.join("core/isle/01-m").join(name);
    let old = fs::read_to_string(&path).unwrap();
    fs::write(path, old + more).unwrap();
}

/// Gives question `q<index>` a variant for `track`. TOML allows a
/// sub-table of an earlier `[[questions]]` entry only right after it, so the
/// variant goes into that entry's place in `meta.toml`.
fn add_variant(root: &Path, index: usize, track: &str, right: Right) {
    let path = root.join("core/isle/01-m/meta.toml");
    let meta = fs::read_to_string(&path).unwrap();
    let id = format!("id = \"q{index}\"\n");
    let start = meta.find(&id).unwrap();
    let end = meta[start..]
        .find("\n[[questions]]")
        .map_or(meta.len(), |offset| start + offset);
    let variant = format!(
        "\n[[questions.variants]]\ntrack = \"{track}\"\nanswer = 0\nlang = \"{track}\"\ntag = \"{track}\"\n"
    );
    fs::write(path, format!("{}{variant}{}", &meta[..end], &meta[end..])).unwrap();
    let text = format!(
        "\n[questions.q{index}.variants.{track}]\nq = \"q\"\noptions = {}\nwhy = \"w\"\n",
        right.options()
    );
    append(root, "pt.toml", &text);
    append(root, "en.toml", &text);
}

fn messages(report: &Report) -> Vec<String> {
    report.errors.iter().map(ToString::to_string).collect()
}

fn write_baseline_entry(root: &Path, direction: &str, percent: &str) {
    let file = if direction == "middle" {
        MIDDLE_BASELINE
    } else {
        BIAS_BASELINE
    };
    write_entry_in(root, file, direction, percent);
}

fn write_entry_in(root: &Path, file: &str, direction: &str, percent: &str) {
    fs::create_dir_all(root.join("checks")).unwrap();
    let mut text = String::new();
    for lang in ["pt", "en"] {
        write!(
            text,
            "[[islands]]\nisland = \"core/isle\"\nlang = \"{lang}\"\ndirection = \"{direction}\"\npercent = {percent}\n"
        )
        .unwrap();
    }
    fs::write(root.join(file), text).unwrap();
}

#[test]
fn longest_above_the_limit_fails_in_each_language() {
    let report = check(&tree("bias_longest", &mix(10, 2, 8)));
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
    let report = check(&tree("bias_shortest", &mix(2, 10, 8)));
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
    items.extend([Right::Shortest; 2]);
    assert!(check(&tree("bias_tie_ok", &items)).is_ok());
    items[18] = Right::TiedLongest;
    let found = messages(&check(&tree("bias_tie_over", &items)));
    assert!(found[0].contains("9.50 of 20 items (47.50%)"), "{found:#?}");
}

#[test]
fn each_track_is_judged_on_what_it_sees() {
    // 8 of 20 right-longest as written. The rust variants of 10 other
    // items are longest, the python ones are not: pooled that is 18 of 40
    // (45%), but a rust player sees 18 of 20.
    let root = tree("bias_views", &mix(8, 6, 6));
    for index in 8..18 {
        add_variant(&root, index, "rust", Right::Longest);
        let python = if index < 13 {
            Right::Shortest
        } else {
            Right::Middle
        };
        add_variant(&root, index, "python", python);
    }
    let found = messages(&check(&root));
    assert_eq!(found.len(), 2, "{found:#?}");
    assert!(
        found[0].contains("longest in 18 of 20 items (90.00%) (rust track)"),
        "{}",
        found[0]
    );
}

#[test]
fn a_variant_replaces_its_question_in_that_track_only() {
    let root = tree("bias_replace", &mix(0, 0, 20));
    add_variant(&root, 0, "rust", Right::Longest);
    let measures = measure(&root);
    // Java (the originals) and rust, in PT and EN.
    assert_eq!(measures.len(), 4);
    assert!(measures.iter().all(|m| m.items == 20));
    let longest: f64 = measures.iter().map(|m| m.longest_count()).sum();
    assert_eq!(longest, 2.0);
}

#[test]
fn a_chapter_variant_asks_its_own_questions() {
    // Chapter 1 has a rust version: the 10 questions tagged rust are its
    // own, so java sees the 20 others and rust sees only those 10.
    let root = tree("bias_chapter_variant", &mix(8, 0, 12));
    for index in 0..10 {
        append(
            &root,
            "meta.toml",
            &format!(
                "\n[[questions]]\nid = \"r{index}\"\nchapter = 1\ntype = \"choice\"\nanswer = 0\ntag = \"rust\"\n"
            ),
        );
        for name in ["pt.toml", "en.toml"] {
            let text = format!(
                "\n[questions.r{index}]\nq = \"q\"\noptions = {}\nwhy = \"w\"\n",
                Right::Longest.options()
            );
            append(&root, name, &text);
        }
    }
    let chapters = ChapterTracks::from([(("core/isle/01-m".to_string(), 1), vec![Track::Rust])]);
    let measures = bias::measure(&quiz::load_tree(&root).unwrap(), &chapters);
    let items: Vec<u64> = measures.iter().map(|m| m.items).collect();
    assert_eq!(items, [20, 10, 20, 10]);
}

/// `count` incidents whose right option is the longest, each with a rust
/// variant whose right option is `variant`.
fn add_incidents(root: &Path, count: usize, variant: Right) {
    for index in 0..count {
        append(
            root,
            "meta.toml",
            &format!(
                "\n[[incidents]]\nslot = \"i{index}\"\nanswer = 0\n\n[[incidents.variants]]\ntrack = \"rust\"\nanswer = 0\n"
            ),
        );
        for name in ["pt.toml", "en.toml"] {
            let text = format!(
                "\n[incidents.i{index}]\nlog = \"l\"\nq = \"q\"\noptions = {}\nwhy = \"w\"\n\n[incidents.i{index}.variants.rust]\nlog = \"l\"\nq = \"q\"\noptions = {}\nwhy = \"w\"\n",
                Right::Longest.options(),
                variant.options()
            );
            append(root, name, &text);
        }
    }
}

#[test]
fn incidents_and_their_variants_count_as_items() {
    // 8 questions and 2 incidents are right-longest in 20 items: 50% for
    // java. The rust variants of the incidents are not: 40%.
    let root = tree("bias_incidents", &mix(8, 4, 6));
    add_incidents(&root, 2, Right::Middle);
    let measures = measure(&root);
    let pt: Vec<_> = measures.iter().take(2).collect();
    assert_eq!((pt[0].items, pt[0].longest_count()), (20, 10.0));
    assert_eq!((pt[1].items, pt[1].longest_count()), (20, 8.0));
    let found = messages(&check(&root));
    assert_eq!(found.len(), 2, "{found:#?}");
    assert!(found[0].contains("10 of 20 items (50.00%)"), "{}", found[0]);
}

#[test]
fn an_incident_variant_is_judged_by_its_own_answer() {
    // The rust variant moves the right option to index 1, the longest one
    // there; index 0, the original answer, is not.
    let root = tree("bias_incident_answer", &mix(0, 0, 19));
    append(
        &root,
        "meta.toml",
        "\n[[incidents]]\nslot = \"i\"\nanswer = 0\n\n[[incidents.variants]]\ntrack = \"rust\"\nanswer = 1\n",
    );
    for name in ["pt.toml", "en.toml"] {
        let text = format!(
            "\n[incidents.i]\nlog = \"l\"\nq = \"q\"\noptions = {}\nwhy = \"w\"\n\n[incidents.i.variants.rust]\nlog = \"l\"\nq = \"q\"\noptions = [\"aaaa\", \"bbbbbb\", \"cc\"]\nwhy = \"w\"\n",
            Right::Middle.options()
        );
        append(&root, name, &text);
    }
    let measures = measure(&root);
    let rust: Vec<_> = measures.iter().filter(|m| m.track == Track::Rust).collect();
    assert_eq!(rust.len(), 2);
    assert!(rust.iter().all(|m| m.longest_count() == 1.0));
}

#[test]
fn the_worst_of_two_tracks_over_the_limit_is_reported() {
    // Java is read before rust, so one case has the worst view first and
    // the other has it last. Both views are over the limit in both cases.
    let cases = [
        ("bias_worst_first", 14, 0..3, Right::Middle, ""),
        (
            "bias_worst_last",
            11,
            11..14,
            Right::Longest,
            " (rust track)",
        ),
    ];
    for (name, longest, changed, variant, suffix) in cases {
        let root = tree(name, &mix(longest, 0, 20 - longest));
        for index in changed {
            add_variant(&root, index, "rust", variant);
        }
        let found = messages(&check(&root));
        assert_eq!(found.len(), 2, "{found:#?}");
        let expected = format!("14 of 20 items (70.00%){suffix}; the limit");
        assert!(found[0].contains(&expected), "{}", found[0]);
    }
}

#[test]
fn a_percentage_is_rounded_up() {
    // 11 of 21 is 52.380952...%.
    let root = tree("bias_round_up", &mix(11, 1, 9));
    let found = messages(&check(&root));
    assert!(found[0].contains("(52.39%)"), "{found:#?}");
    assert_eq!(write_baseline(&root), 2);
    let text = fs::read_to_string(root.join(BIAS_BASELINE)).unwrap();
    assert!(text.contains("percent = 52.39"), "{text}");
}

#[test]
fn items_with_fewer_than_three_options_are_skipped() {
    let root = tree("bias_two_options", &mix(0, 0, 20));
    append(
        &root,
        "meta.toml",
        "\n[[questions]]\nid = \"two\"\nchapter = 1\ntype = \"choice\"\nanswer = 0\ntag = \"neutral\"\n",
    );
    for name in ["pt.toml", "en.toml"] {
        append(
            &root,
            name,
            "\n[questions.two]\nq = \"q\"\noptions = [\"aaaaaa\", \"b\"]\nwhy = \"w\"\n",
        );
    }
    assert!(measure(&root).iter().all(|m| m.items == 20));
}

#[test]
fn lengths_count_characters_not_bytes() {
    // The right option is 4 characters but 8 bytes; the longest one is 5.
    let root = tree("bias_accents", &[]);
    for index in 0..20 {
        append(
            &root,
            "meta.toml",
            &format!(
                "\n[[questions]]\nid = \"q{index}\"\nchapter = 1\ntype = \"choice\"\nanswer = 0\ntag = \"neutral\"\n"
            ),
        );
        for name in ["pt.toml", "en.toml"] {
            let text = format!(
                "\n[questions.q{index}]\nq = \"q\"\noptions = [\"éééé\", \"bbbbb\", \"cc\"]\nwhy = \"w\"\n"
            );
            append(&root, name, &text);
        }
    }
    let measures = measure(&root);
    assert_eq!(measures[0].items, 20);
    assert_eq!(measures[0].longest_count(), 0.0);
}

#[test]
fn a_duplicate_baseline_entry_fails() {
    let root = tree("bias_duplicate", &mix(12, 0, 8));
    write_baseline_entry(&root, "longest", "60.00");
    let path = root.join(BIAS_BASELINE);
    let text = fs::read_to_string(&path).unwrap();
    fs::write(&path, format!("{text}{text}")).unwrap();
    let found = messages(&check(&root));
    assert_eq!(found.len(), 2, "{found:#?}");
    assert!(
        found[0].contains("length-bias baseline entry"),
        "{}",
        found[0]
    );
}

#[test]
fn a_baseline_value_outside_the_range_fails() {
    for (name, value) in [("bias_low", "45.00"), ("bias_high", "100.01")] {
        let root = tree(name, &mix(12, 0, 8));
        write_baseline_entry(&root, "longest", value);
        let found = messages(&check(&root));
        assert!(
            found.iter().any(|m| m.contains("must be above 45")),
            "{found:#?}"
        );
    }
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
    let root = tree("bias_stale", &mix(9, 5, 6));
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
    // No file yet: the islands above the limit are recorded.
    assert_eq!(write_baseline(&root), 2);
    assert!(check(&root).is_ok());

    // A new island does not enter, and a worse one keeps the old value.
    write_island(&root, "newland", &mix(12, 0, 8));
    write_island(&root, "isle", &mix(14, 0, 6));
    assert_eq!(write_baseline(&root), 2);
    let text = fs::read_to_string(root.join(BIAS_BASELINE)).unwrap();
    assert!(text.contains("percent = 60.00"), "{text}");
    assert!(!text.contains("newland"), "{text}");

    // A better value is taken, and a fixed island leaves.
    write_island(&root, "isle", &mix(11, 0, 9));
    assert_eq!(write_baseline(&root), 2);
    let text = fs::read_to_string(root.join(BIAS_BASELINE)).unwrap();
    assert!(text.contains("percent = 55.00"), "{text}");
    write_island(&root, "isle", &mix(9, 0, 11));
    assert_eq!(write_baseline(&root), 0);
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

#[test]
fn middle_above_the_limit_fails_in_each_language() {
    let found = messages(&check(&tree("bias_middle", &mix(5, 5, 10))));
    assert_eq!(found.len(), 2, "{found:#?}");
    assert!(
        found[0].contains("of middle length in 10 of 20 items (50.00%)"),
        "{}",
        found[0]
    );
}

#[test]
fn exactly_the_limit_in_the_middle_passes() {
    let report = check(&tree("bias_middle_exact", &mix(6, 5, 9)));
    assert!(report.is_ok(), "{report}");
}

#[test]
fn the_three_shares_of_a_tied_item_add_up_to_one() {
    let root = tree("bias_middle_ties", &[]);
    // Two tied for longest: half longest, half middle. All four tied: a
    // quarter each end, half middle.
    let items = [
        r#"["aaaa", "bbbb", "cc"]"#,
        r#"["aaaa", "bbbb", "cccc", "dddd"]"#,
    ];
    for (index, options) in items.iter().enumerate() {
        append(
            &root,
            "meta.toml",
            &format!(
                "\n[[questions]]\nid = \"q{index}\"\nchapter = 1\ntype = \"choice\"\nanswer = 0\ntag = \"neutral\"\n"
            ),
        );
        for name in ["pt.toml", "en.toml"] {
            let text =
                format!("\n[questions.q{index}]\nq = \"q\"\noptions = {options}\nwhy = \"w\"\n");
            append(&root, name, &text);
        }
    }
    let first = &measure(&root)[0];
    assert_eq!(first.longest_count(), 0.75);
    assert_eq!(first.middle_count(), 1.0);
}

#[test]
fn a_known_middle_island_passes_until_it_gets_worse() {
    let root = tree("bias_middle_worse", &mix(4, 4, 12));
    write_baseline_entry(&root, "middle", "60.00");
    assert!(check(&root).is_ok(), "{}", check(&root));

    write_baseline_entry(&root, "middle", "59.99");
    let found = messages(&check(&root));
    assert_eq!(found.len(), 2, "{found:#?}");
    assert!(found[0].contains("baseline allows 59.99%"), "{}", found[0]);
}

#[test]
fn a_middle_entry_no_longer_needed_is_stale() {
    let root = tree("bias_middle_stale", &mix(6, 5, 9));
    write_baseline_entry(&root, "middle", "60.00");
    let found = messages(&check(&root));
    assert_eq!(found.len(), 2, "{found:#?}");
    assert!(found[0].contains("stale"), "{}", found[0]);
    assert!(found[0].contains("length-middle-baseline"), "{}", found[0]);
}

#[test]
fn a_new_middle_island_fails_despite_the_baseline() {
    let root = tree("bias_middle_new", &mix(4, 4, 12));
    // The writer creates the middle file, then never adds to it.
    assert_eq!(write_baseline(&root), 2);
    write_island(&root, "newland", &mix(4, 4, 12));
    assert_eq!(write_baseline(&root), 2);
    let text = fs::read_to_string(root.join(MIDDLE_BASELINE)).unwrap();
    assert!(!text.contains("newland"), "{text}");
    let found = messages(&check(&root));
    assert_eq!(found.len(), 2, "{found:#?}");
    assert!(found.iter().all(|message| message.contains("core/newland")));
}

#[test]
fn an_entry_in_the_wrong_file_fails() {
    let root = tree("bias_middle_wrong_file", &mix(4, 4, 12));
    write_entry_in(&root, BIAS_BASELINE, "middle", "60.00");
    let found = messages(&check(&root));
    assert!(
        found.iter().any(|m| m.contains("belongs in the other")),
        "{found:#?}"
    );
}
