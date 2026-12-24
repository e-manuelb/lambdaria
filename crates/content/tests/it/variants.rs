//! Tests of track variants in the core (C1 Task 3, ADR 035): a file's
//! variant with its own name, command and deps, and another track's version
//! of a language-bound chapter. The fixture `tests/fixtures/variants` is
//! synthetic; the golden test reads the real `content/` tree.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use crate::common;
use crate::common::{copy_dir, edit, fresh_dir};
use lambdaria_content::check::{self, I18nStatus, Report};
use lambdaria_content::error::ErrorKind;
use lambdaria_content::lesson::{self, ContentTree, Master};
use lambdaria_content::{run, view};
use lambdaria_shared::content::{Lang, SlotId, Track};
use lambdaria_shared::lesson::{FileRoleView, LessonView};
use serde_json::Value;
use sha2::{Digest, Sha256};

const CENTS: &str = "core/money/01-cents";

fn fixture() -> PathBuf {
    common::fixtures().join("variants")
}

/// A fresh copy of the fixture tree, named after the test.
fn fresh_copy(name: &str) -> PathBuf {
    let root = fresh_dir(name);
    copy_dir(&fixture(), &root);
    root
}

fn load(root: &Path) -> ContentTree {
    match lesson::load_tree(root) {
        Ok(tree) => tree,
        Err(errors) => panic!("unexpected load errors: {errors:#?}"),
    }
}

fn check_tree(root: &Path) -> Report {
    let tree = load(root);
    let i18n = I18nStatus::load(root).unwrap();
    check::lessons(&tree, &i18n)
}

/// Whether `report` has an error whose message contains `text`.
fn has_error(report: &Report, text: &str) -> bool {
    report
        .errors
        .iter()
        .any(|error| error.to_string().contains(text))
}

fn master<'a>(tree: &'a ContentTree, id: &str) -> &'a Master {
    masters(tree)
        .into_iter()
        .find(|master| master.meta.id.as_str() == id)
        .expect("fixture master")
}

fn lesson_view(id: &str, lang: Lang) -> LessonView {
    view::lesson(master(&load(&fixture()), id), lang, None)
}

#[test]
fn fixture_passes_the_checks() {
    let report = check_tree(&fixture());
    assert!(report.is_ok(), "{report}");
    assert!(report.warnings.is_empty(), "{report}");
}

#[test]
fn file_variant_has_own_name_and_command() {
    // The view: the Java code keeps the file's name and command (`None`
    // here); the Rust variant has its own, in each language.
    for (lang, name, command) in [
        (Lang::Pt, "soma.rs", "cargo run --bin soma"),
        (Lang::En, "total.rs", "cargo run --bin total"),
    ] {
        let view = lesson_view("cents", lang);
        let file = &view.chapters[0].files[0];
        assert_eq!(file.name, "Total.java");
        assert_eq!(file.command.as_deref(), Some("java Total.java"));
        let [java, rust] = file.variants.as_slice() else {
            panic!("two variants: {:#?}", file.variants);
        };
        assert_eq!(
            (java.track, &java.name, &java.command),
            (Some(Track::Java), &None, &None)
        );
        assert_eq!(rust.track, Some(Track::Rust));
        assert_eq!(rust.name.as_deref(), Some(name));
        assert_eq!(rust.command.as_deref(), Some(command));
    }

    // `run-examples` runs each variant with its own name, command and deps.
    let tree = load(&fixture());
    let examples = run::collect(&tree, Lang::Pt, None);
    let rust = examples
        .iter()
        .find(|example| {
            example.kind == run::RunnerKind::Track(Track::Rust) && example.file_name == "soma.rs"
        })
        .expect("the Rust variant is an example");
    assert_eq!(rust.command.as_deref(), Some("cargo run --bin soma"));
    assert_eq!(rust.deps, ["serde"]);
    let java = examples
        .iter()
        .find(|example| example.kind == run::RunnerKind::Track(Track::Java))
        .expect("the Java code is an example");
    assert_eq!(java.file_name, "Total.java");
    assert_eq!(java.command.as_deref(), Some("java Total.java"));
    assert!(java.deps.is_empty());
    // The Rust chapter variant's example runs too, with its own entry.
    assert!(
        examples
            .iter()
            .any(|example| example.file_name == "centavos.rs"
                && example.command.as_deref() == Some("cargo run --bin centavos"))
    );
}

#[test]
fn variant_name_parity_pt_en() {
    // EN does not name the variant's file: a parity error (and a format one).
    let root = fresh_copy("variant_name_parity_pt_en");
    edit(
        &root.join(CENTS).join("en.md"),
        "```rust name=total.rs",
        "```rust",
    );
    let report = check_tree(&root);
    assert!(
        report
            .errors
            .iter()
            .any(|e| matches!(&e.kind, ErrorKind::Parity(m) if m.contains("variant file names"))),
        "{report}"
    );
    assert!(
        has_error(&report, "names its file: `name=<file>`"),
        "{report}"
    );

    // Both name it, with different kinds of file.
    let root = fresh_copy("variant_name_parity_pt_en_kind");
    edit(
        &root.join(CENTS).join("en.md"),
        "name=total.rs",
        "name=total.txt",
    );
    let report = check_tree(&root);
    assert!(has_error(&report, "variant file names differ"), "{report}");

    // `name=` only on another track's listed variant, never on the file's
    // own block or on a block without a `meta.toml` entry.
    let root = fresh_copy("variant_name_on_own_block");
    edit(
        &root.join(CENTS).join("pt.md"),
        "```java",
        "```java name=Soma.java",
    );
    let report = check_tree(&root);
    assert!(
        has_error(&report, "takes its name from the `##` heading"),
        "{report}"
    );
}

#[test]
fn chapter_variant_keeps_index() {
    let view = lesson_view("cents", Lang::En);
    let chapter = &view.chapters[1];
    assert_eq!(chapter.index, 2);
    assert_eq!(chapter.variants.len(), 1);
    // The variant is chapter 2 for every track, so progress and reviews
    // count the same chapters.
    assert_eq!(chapter.variants[0].index, 2);
    assert_eq!(chapter.variants[0].track, Some(Track::Rust));
    let tree = load(&fixture());
    let outline = view::outline(&tree, &[], Lang::En);
    let cents = &outline.tracks[0].islands[0].masters[0];
    assert_eq!(cents.required_chapters, 2);

    // `meta.toml` cannot give a variant an index.
    let root = fresh_copy("chapter_variant_keeps_index");
    edit(
        &root.join(CENTS).join("meta.toml"),
        "track = \"rust\"\n\n[[chapters.variants.files]]",
        "track = \"rust\"\nindex = 4\n\n[[chapters.variants.files]]",
    );
    let errors = lesson::load_tree(&root).expect_err("an index in a variant fails");
    assert!(
        errors.iter().any(|e| e.to_string().contains("index")),
        "{errors:#?}"
    );
}

#[test]
fn chapter_variant_only_on_bound_core_chapters() {
    // A neutral chapter has no chapter variants: only its code varies.
    let root = fresh_copy("chapter_variant_only_on_bound");
    edit(
        &root.join(CENTS).join("meta.toml"),
        "bound = \"java\"\n",
        "",
    );
    let report = check_tree(&root);
    assert!(
        has_error(
            &report,
            "only a language-bound chapter (`bound`) has variants"
        ),
        "{report}"
    );

    // A variant is for another track than the bound one.
    let root = fresh_copy("chapter_variant_other_track");
    let meta = root.join(CENTS).join("meta.toml");
    edit(
        &meta,
        "[[chapters.variants]]\ntrack = \"rust\"",
        "[[chapters.variants]]\ntrack = \"java\"",
    );
    for lang in ["pt.md", "en.md"] {
        edit(&root.join(CENTS).join(lang), "{track=rust}", "{track=java}");
    }
    let report = check_tree(&root);
    assert!(has_error(&report, "other than the bound one"), "{report}");

    // The lesson and `meta.toml` list the same variants.
    let root = fresh_copy("chapter_variant_missing_in_lesson");
    edit(
        &root.join(CENTS).join("pt.md"),
        "{track=rust}",
        "{track=kotlin}",
    );
    let report = check_tree(&root);
    assert!(
        has_error(&report, "chapter 2 has variants for [Kotlin]"),
        "{report}"
    );

    // A variant heading needs a chapter before it.
    let root = fresh_copy("chapter_variant_first");
    edit(
        &root.join(CENTS).join("pt.md"),
        "# Somar em centavos",
        "# Somar {track=rust}",
    );
    let errors = lesson::load_tree(&root).expect_err("a variant first fails");
    assert!(
        errors
            .iter()
            .any(|e| e.to_string().contains("follows its chapter")),
        "{errors:#?}"
    );
}

#[test]
fn chapter_variant_slots_are_unique() {
    let root = fresh_copy("chapter_variant_slots_are_unique");
    let dir = root.join(CENTS);
    edit(
        &dir.join("meta.toml"),
        "slot = \"c2-rust-trap\"",
        "slot = \"c2-trap\"",
    );
    for lang in ["pt.md", "en.md"] {
        edit(&dir.join(lang), "{{quiz:c2-rust-trap}}", "{{quiz:c2-trap}}");
    }
    let report = check_tree(&root);
    assert!(
        report.errors.iter().any(|e| e.kind
            == ErrorKind::Duplicate {
                what: "slot",
                id: "c2-trap".to_string()
            }),
        "{report}"
    );
}

#[test]
fn view_carries_variants() {
    let view = lesson_view("cents", Lang::Pt);
    let chapter = &view.chapters[1];
    assert_eq!(chapter.title, "Centavos em Java");
    assert_eq!(chapter.track, None);
    let rust = &chapter.variants[0];
    assert_eq!(rust.track, Some(Track::Rust));
    assert_eq!((rust.index, rust.extra), (2, false));
    assert!(rust.variants.is_empty());
    assert_eq!(rust.title, "Centavos em Rust");
    assert_eq!(rust.summary, ["Em Rust, o valor fica num `i64`."]);
    let names: Vec<&str> = rust.files.iter().map(|file| file.name.as_str()).collect();
    assert_eq!(names, ["ideia.md", "centavos.rs", "centavos.rs"]);
    assert_eq!(
        rust.files[1].command.as_deref(),
        Some("cargo run --bin centavos")
    );
    assert_eq!(rust.files[2].role, FileRoleView::Trap);
    assert_eq!(
        rust.files[2].slot,
        Some(SlotId::new("c2-rust-trap").unwrap())
    );
    assert!(rust.files[2].variants.is_empty());
    // The neutral chapter and the extra one have no chapter variants.
    assert!(view.chapters[0].variants.is_empty() && view.chapters[2].variants.is_empty());

    // Every view goes over the wire and back unchanged.
    for view in [
        lesson_view("cents", Lang::En),
        lesson_view("money-in-java", Lang::Pt),
    ] {
        let json = serde_json::to_string(&view).unwrap();
        assert_eq!(serde_json::from_str::<LessonView>(&json).unwrap(), view);
    }
}

#[test]
fn views_carry_the_track_titles() {
    let tree = load(&fixture());
    for (lang, java, rust) in [
        (Lang::Pt, "Dinheiro em Java", "Dinheiro em Rust"),
        (Lang::En, "Money in Java", "Money in Rust"),
    ] {
        let outline = view::outline(&tree, &[], lang);
        let find = |id: &str| {
            outline
                .tracks
                .iter()
                .flat_map(|track| &track.islands)
                .flat_map(|island| &island.masters)
                .find(|master| master.id.as_str() == id)
                .expect("the master is in the outline")
        };
        // The catalog and the lesson show the same title.
        let (listed, open) = (find("money-in-java"), lesson_view("money-in-java", lang));
        for (track, want) in [
            (Some(Track::Rust), rust),
            (Some(Track::Java), java),
            (Some(Track::Go), java),
            (None, java),
        ] {
            assert_eq!(listed.title_for(track), want, "{lang} {track:?}");
            assert_eq!(open.title_for(track), want, "{lang} {track:?}");
        }
        // A master without the table adds nothing to the JSON.
        let plain = serde_json::to_string(find("cents")).unwrap();
        assert!(!plain.contains("track_titles"), "{plain}");
        let plain = serde_json::to_string(&lesson_view("cents", lang)).unwrap();
        assert!(!plain.contains("track_titles"), "{plain}");
    }
}

/// Adds a Rust track title to both languages of the cents master.
fn title_cents(root: &Path) {
    for lang in ["pt.md", "en.md"] {
        edit(
            &root.join(CENTS).join(lang),
            "+++\n\n#",
            "\n[track_titles]\nrust = \"x\"\n+++\n\n#",
        );
    }
}

#[test]
fn track_title_allows_a_neutral_first_chapter() {
    // Chapter 1 of the cents master is neutral, chapter 2 is Java-bound and
    // chapter 3 is extra: the shape of a practical-coding master.
    let root = fresh_copy("track_title_neutral_first_chapter");
    title_cents(&root);
    let report = check_tree(&root);
    assert!(!has_error(&report, "track_titles"), "{report}");
}

#[test]
fn track_title_needs_the_later_chapters_bound() {
    // Chapter 2 loses its language (and with it its variants).
    let root = fresh_copy("track_title_needs_bound_chapters");
    title_cents(&root);
    edit(
        &root.join(CENTS).join("meta.toml"),
        "index = 2\nbound = \"java\"\n",
        "index = 2\n",
    );
    let report = check_tree(&root);
    assert!(has_error(&report, "all language-bound"), "{report}");
}

#[test]
fn track_title_needs_one_language_after_a_neutral_chapter() {
    // The extra chapter becomes a required one, bound to another language.
    let root = fresh_copy("track_title_needs_one_language");
    title_cents(&root);
    edit(
        &root.join(CENTS).join("meta.toml"),
        "extra = true\n",
        "bound = \"kotlin\"\n",
    );
    let report = check_tree(&root);
    assert!(has_error(&report, "all language-bound"), "{report}");
}

/// Puts `blocks` in place of the only block of the cents master's idea
/// file in chapter 2 (its first one), in both languages, with `lang` as the
/// file's language in `meta.toml`, and checks the tree.
fn idea_blocks(name: &str, lang: &str, blocks: &str) -> Report {
    let root = fresh_copy(name);
    edit(
        &root.join(CENTS).join("meta.toml"),
        "name = \"idea.md\"\nrole = \"idea\"\nlang = \"md\"",
        &format!("name = \"idea.md\"\nrole = \"idea\"\nlang = \"{lang}\""),
    );
    for (file, text) in [
        ("en.md", "Keep cents in a long."),
        ("pt.md", "Guarde centavos num long."),
    ] {
        let path = root.join(CENTS).join(file);
        edit(&path, &format!("```md\n{text}\n```"), blocks);
    }
    check_tree(&root)
}

#[test]
fn a_second_block_without_a_track_is_refused() {
    let blocks = "```md\none\n```\n\n```md\ntwo\n```";
    let report = idea_blocks("second_untagged_block", "md", blocks);
    assert!(has_error(&report, "needs a track"), "{report}");
}

#[test]
fn a_block_without_a_track_after_a_tagged_one_is_refused() {
    // A player of any track but Java would read the second block only.
    let blocks = "```java\none\n```\n\n```md\ntwo\n```";
    let report = idea_blocks("untagged_after_tagged", "java", blocks);
    assert!(has_error(&report, "needs a track"), "{report}");
}

#[test]
fn track_title_needs_a_variant_of_its_track() {
    let root = fresh_copy("track_title_needs_a_variant");
    for lang in ["pt.md", "en.md"] {
        edit(
            &root.join(CENTS).join(lang),
            "+++\n\n#",
            "\n[track_titles]\ngo = \"x\"\n+++\n\n#",
        );
    }
    let report = check_tree(&root);
    assert!(has_error(&report, "has no go variant"), "{report}");
}

#[test]
fn track_title_must_not_be_blank() {
    for (name, title) in [("track_title_empty", ""), ("track_title_blank", "  ")] {
        let root = fresh_copy(name);
        for lang in ["pt.md", "en.md"] {
            edit(
                &root.join(CENTS).join(lang),
                "+++\n\n#",
                &format!("\n[track_titles]\nrust = \"{title}\"\n+++\n\n#"),
            );
        }
        let report = check_tree(&root);
        assert!(has_error(&report, "is empty"), "{report}");
    }
}

#[test]
fn track_mark_on_a_file_heading_is_refused() {
    let marks = [
        "{track=rust}",
        "{ track=rust}",
        "{Track=rust}",
        "{track =rust}",
    ];
    for (i, mark) in marks.iter().enumerate() {
        let root = fresh_copy(&format!("track_mark_on_a_file_heading_{i}"));
        for lang in ["pt.md", "en.md"] {
            edit(
                &root.join(CENTS).join(lang),
                "## Total.java",
                &format!("## Total.java {mark}"),
            );
        }
        let errors = lesson::load_tree(&root).expect_err("the heading is refused");
        assert!(
            errors
                .iter()
                .any(|error| error.to_string().contains("only on a `#` chapter heading")),
            "{mark}: {errors:#?}"
        );
    }
}

/// `count` invented words on one line.
fn words(count: usize) -> String {
    vec!["lorem"; count].join(" ")
}

/// The cents master with an idea file in its neutral chapter 1: the file's
/// own text has `own` words and its Python variant has `python` words.
/// Returns the chapter length warnings as (what, words).
fn idea_variant_lengths(name: &str, own: usize, python: usize) -> Vec<(String, usize)> {
    let root = fresh_copy(name);
    edit(
        &root.join(CENTS).join("meta.toml"),
        "[[chapters.files]]\n",
        "[[chapters.files]]\nname = \"idea.md\"\nrole = \"idea\"\nlang = \"md\"\n\n\
         [[chapters.files.variants]]\ntrack = \"python\"\nname = \"idea.md\"\n\n\
         [[chapters.files]]\n",
    );
    let file = format!(
        "## idea.md\n\n```md\n{}\n```\n\n```python name=idea.md\n{}\n```\n\n## Total.java",
        words(own),
        words(python)
    );
    for lang in ["pt.md", "en.md"] {
        edit(&root.join(CENTS).join(lang), "## Total.java", &file);
    }
    let report = check_tree(&root);
    assert!(report.errors.is_empty(), "{report}");
    report
        .warnings
        .iter()
        .filter(|warning| warning.path.ends_with(format!("{CENTS}/en.md")))
        .filter_map(|warning| match &warning.kind {
            ErrorKind::TooLong { what, words, .. } => Some((what.clone(), *words)),
            _ => None,
        })
        .collect()
}

// Each view adds 9 words to the idea text: 5 of the summary and 4 of the
// example's note.

#[test]
fn chapter_length_does_not_add_the_two_idea_blocks() {
    assert_eq!(idea_variant_lengths("length_two_short_ideas", 300, 300), []);
}

#[test]
fn chapter_length_measures_the_track_view() {
    assert_eq!(
        idea_variant_lengths("length_long_python_idea", 100, 600),
        [("chapter 1 (python track)".to_string(), 609)]
    );
}

#[test]
fn chapter_length_measures_the_original_view() {
    assert_eq!(
        idea_variant_lengths("length_long_original_idea", 600, 100),
        [("chapter 1".to_string(), 609)]
    );
}

/// The real content tree, at the root of the repository.
fn real_content() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content")
}

/// Any Atlas base, so the views carry their "Open in Atlas" links.
const ATLAS_BASE: &str = "https://atlas.example/";

/// The golden file of `java_view_unchanged_for_c0_tree`.
fn golden_path() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/golden/c0-java-views.txt")
}

/// Every master of `tree`, in tree order.
fn masters(tree: &ContentTree) -> Vec<&Master> {
    tree.tracks
        .iter()
        .flat_map(|track| &track.islands)
        .flat_map(|island| &island.masters)
        .collect()
}

/// The tracks of C0: the core and Java.
fn in_c0(track: &Value) -> bool {
    matches!(track.as_str(), Some("core" | "java"))
}

/// What a Java player is sent of a lesson: the view without what only
/// other tracks see (other tracks' code variants, chapter variants and
/// titles).
/// Done on the JSON, so it reads views of any format.
fn java_lesson(mut view: Value) -> Value {
    drop_track_titles(&mut view);
    let chapters = view["chapters"].as_array_mut().into_iter().flatten();
    for chapter in chapters {
        if let Some(chapter) = chapter.as_object_mut() {
            chapter.remove("variants");
        }
        for file in chapter["files"].as_array_mut().into_iter().flatten() {
            if let Some(variants) = file["variants"].as_array_mut() {
                variants.retain(|variant| {
                    variant["track"].is_null() || variant["track"].as_str() == Some("java")
                });
            }
        }
    }
    view
}

/// Takes the other tracks' titles out of a master's JSON. Java has none of
/// its own: the check refuses a title for a track with no variant.
fn drop_track_titles(master: &mut Value) {
    if let Some(master) = master.as_object_mut() {
        master.remove("track_titles");
    }
}

/// What a Java player is sent of the outline: the C0 tracks, without what
/// only other tracks see.
fn java_outline(mut outline: Value) -> Value {
    if let Some(tracks) = outline["tracks"].as_array_mut() {
        tracks.retain(|track| in_c0(&track["track"]));
        for track in tracks {
            for island in track["islands"].as_array_mut().into_iter().flatten() {
                let masters = island["masters"].as_array_mut();
                masters.into_iter().flatten().for_each(drop_track_titles);
            }
        }
    }
    outline
}

fn sha256(value: &Value) -> String {
    let bytes = serde_json::to_vec(value).unwrap();
    Sha256::digest(&bytes)
        .iter()
        .fold(String::new(), |mut hex, byte| {
            let _ = write!(hex, "{byte:02x}");
            hex
        })
}

/// One line per view of the C0 tree: `<lang> <what> <sha-256 of its Java
/// JSON>`.
fn c0_java_digests() -> String {
    let tree = lesson::load_tree(&real_content()).expect("the real content tree loads");
    let mut lines = String::new();
    // Book ch. 13 (iterators): `filter` keeps the C0 tracks, and
    // `flat_map` flattens "tracks of islands of masters" into one stream.
    let c0_masters: Vec<&Master> = tree
        .tracks
        .iter()
        .filter(|track| matches!(track.track, Track::Core | Track::Java))
        .flat_map(|track| &track.islands)
        .flat_map(|island| &island.masters)
        .collect();
    for lang in Lang::ALL {
        for master in &c0_masters {
            let view = view::lesson(master, lang, Some(ATLAS_BASE));
            let view = serde_json::to_value(view).unwrap();
            let _ = writeln!(
                lines,
                "{lang} {} {}",
                master.meta.id,
                sha256(&java_lesson(view))
            );
        }
        let outline = serde_json::to_value(view::outline(&tree, &[], lang)).unwrap();
        let _ = writeln!(lines, "{lang} outline {}", sha256(&java_outline(outline)));
    }
    lines
}

/// The Java views of the real C0 tree (core and Java masters, PT and EN,
/// and the outline) are byte-identical to those built before track variants
/// existed (base 63dbb0f): a Java player sees exactly what they saw. Only
/// `BUNDLE_FORMAT_VERSION` changed, and it is not part of the views.
///
/// A content change that is meant to change what Java players see updates
/// the golden file with `UPDATE_GOLDEN=1 cargo test -p lambdaria-content
/// --test it variants::java_view_unchanged_for_c0_tree`, in the same PR.
#[test]
fn java_view_unchanged_for_c0_tree() {
    let actual = c0_java_digests();
    if std::env::var_os("UPDATE_GOLDEN").is_some() {
        std::fs::write(golden_path(), &actual).unwrap();
    }
    let golden = std::fs::read_to_string(golden_path()).unwrap();
    // Compare line by line, so a failure names the view that changed.
    for (want, got) in golden.lines().zip(actual.lines()) {
        assert_eq!(got, want, "a Java view changed");
    }
    assert_eq!(golden.lines().count(), actual.lines().count());
}

/// The heading of the file after `Total.java`, which is translated.
fn next_heading(lang: &str) -> &'static str {
    if lang == "pt" {
        "## Troco.java"
    } else {
        "## Change.java"
    }
}

/// Appends a `panel` block at the end of `## Total.java` (before the next
/// file) in one language of the cents lesson. `extra` is any more of its
/// TOML, ahead of `lines`.
fn add_panel(root: &Path, lang: &str, extra: &str) {
    let path = root.join(CENTS).join(format!("{lang}.md"));
    let heading = next_heading(lang);
    let panel = format!("```panel\nkind = \"text\"\n{extra}\nlines = [\"zorb\"]\n```\n\n{heading}");
    edit(&path, heading, &panel);
}

/// A copy of the fixture with one panel per language, tagged as given.
fn with_panel(name: &str, pt: &str, en: &str) -> PathBuf {
    let root = fresh_copy(name);
    add_panel(&root, "pt", pt);
    add_panel(&root, "en", en);
    root
}

fn panel_tracks(root: &Path) -> Vec<Option<Track>> {
    let view = view::lesson(master(&load(root), "cents"), Lang::En, None);
    view.chapters[0].files[0]
        .panels
        .iter()
        .map(|panel| panel.track)
        .collect()
}

#[test]
fn a_panel_may_belong_to_one_track() {
    for (name, extra, track) in [
        ("panel-none", "", None),
        ("panel-java", "track = \"java\"", Some(Track::Java)),
        ("panel-go", "track = \"go\"", Some(Track::Go)),
    ] {
        let root = with_panel(name, extra, extra);
        let report = check_tree(&root);
        assert!(report.is_ok(), "{report}");
        assert_eq!(panel_tracks(&root), [track]);
    }
}

#[test]
fn a_panel_of_an_unknown_track_is_an_error() {
    for extra in ["track = \"cobol\"", "track = 3"] {
        let root = with_panel("panel-unknown", extra, extra);
        let errors = lesson::load_tree(&root).expect_err("the panel must not load");
        assert!(
            errors
                .iter()
                .any(|e| e.to_string().contains("panel `track`")),
            "{errors:#?}"
        );
    }
}

#[test]
fn a_panel_track_the_player_cannot_have_is_an_error() {
    let core = "track = \"core\"";
    let report = check_tree(&with_panel("panel-core", core, core));
    assert!(has_error(&report, "not `core`"), "{report}");
}

#[test]
fn a_panel_track_without_a_reader_is_an_error() {
    // Chapter 2 is bound to Java and has a Rust version: a Rust player
    // never reads the chapter as written, nor anyone else the Rust one.
    for (name, nth, track) in [("panel-base", 0, "rust"), ("panel-variant", 1, "java")] {
        let root = fresh_copy(name);
        for lang in ["pt", "en"] {
            let path = root.join(CENTS).join(format!("{lang}.md"));
            let text = std::fs::read_to_string(&path).unwrap();
            // The first idea file of chapter 2 is Java's (`nth` 0), the
            // second Rust's.
            let heading = if lang == "pt" {
                "## ideia.md"
            } else {
                "## idea.md"
            };
            let (at, _) = text.match_indices(heading).nth(nth).unwrap();
            let end = at + text[at..].find("\n```\n").unwrap() + "\n```\n".len();
            let panel = format!(
                "\n```panel\nkind = \"text\"\ntrack = \"{track}\"\nlines = [\"zorb\"]\n```\n"
            );
            let text = format!("{}{panel}{}", &text[..end], &text[end..]);
            std::fs::write(&path, text).unwrap();
        }
        let report = check_tree(&root);
        assert!(has_error(&report, "no player of this track"), "{report}");
    }
}

#[test]
fn a_panel_in_a_language_track_has_no_track() {
    let root = fresh_dir("panel-language-track");
    copy_dir(&fixture(), &root);
    std::fs::rename(root.join("core"), root.join("java")).unwrap();
    let toml = root.join("java/track.toml");
    if toml.exists() {
        edit(&toml, "core", "java");
    }
    let path = root.join("java/money/01-cents");
    for lang in ["pt", "en"] {
        let heading = next_heading(lang);
        edit(
            &path.join(format!("{lang}.md")),
            heading,
            &format!(
                "```panel\nkind = \"text\"\ntrack = \"java\"\nlines = [\"zorb\"]\n```\n\n{heading}"
            ),
        );
    }
    let report = check_tree(&root);
    assert!(has_error(&report, "only a core lesson"), "{report}");
}

#[test]
fn pt_and_en_tag_the_same_panels() {
    let java = "track = \"java\"";
    for (name, pt, en) in [
        ("panel-parity-none", java, ""),
        ("panel-parity-other", java, "track = \"go\""),
    ] {
        let report = check_tree(&with_panel(name, pt, en));
        assert!(has_error(&report, "panel tracks differ"), "{report}");
    }
}

#[test]
fn a_tagged_panel_counts_only_for_its_track() {
    // 560 words are over the chapter limit (550) on their own. A list
    // panel, because only a panel's body counts, not its title or caption.
    let root = fresh_copy("panel-words");
    let items = "zorb ".repeat(560);
    for lang in ["pt", "en"] {
        let heading = next_heading(lang);
        edit(
            &root.join(CENTS).join(format!("{lang}.md")),
            heading,
            &format!(
                "```panel\nkind = \"list\"\ntrack = \"go\"\nitems = [\"{items}\"]\n```\n\n{heading}"
            ),
        );
    }
    let report = check_tree(&root);
    let warnings: Vec<String> = report.warnings.iter().map(ToString::to_string).collect();
    // One per language: no warning for the chapter as written or for Rust.
    assert_eq!(warnings.len(), 2, "{warnings:#?}");
    assert!(
        warnings
            .iter()
            .all(|warning| warning.contains("(go track)")),
        "{warnings:#?}"
    );
}
