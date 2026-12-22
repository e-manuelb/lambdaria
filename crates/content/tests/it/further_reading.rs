//! Tests of the optional `[[further_reading]]` list of a lesson's front
//! matter and of the publisher allowlist (`publisher-allowlist.txt`).
//! Titles, authors and domains are made up.

use std::fs;
use std::path::{Path, PathBuf};

use crate::common;
use crate::common::{copy_dir, fresh_dir};
use lambdaria_content::check::{self, I18nStatus, Report};
use lambdaria_content::error::{ErrorKind, ReadingProblem};
use lambdaria_content::lesson;
use lambdaria_content::view;
use lambdaria_shared::content::Lang;

const RTT: &str = "core/networking/01-round-trip-time";

/// A fresh copy of the content fixture, named after the test.
fn fresh_copy(name: &str) -> PathBuf {
    let root = fresh_dir(name);
    copy_dir(&common::fixtures().join("content"), &root);
    root
}

fn check_tree(root: &Path) -> Report {
    let tree = lesson::load_tree(root).unwrap_or_else(|errors| panic!("{errors:#?}"));
    let i18n = I18nStatus::load(root).unwrap();
    check::lessons(&tree, &i18n)
}

/// Appends `entries` (TOML) at the end of the front matter of `pt.md` and
/// `en.md` of the round-trip-time master.
fn add_reading(root: &Path, pt: &str, en: &str) {
    for (lang, entries) in [("pt", pt), ("en", en)] {
        let path = root.join(RTT).join(format!("{lang}.md"));
        let text = fs::read_to_string(&path).unwrap();
        let end = text[4..].find("\n+++\n").unwrap() + 4;
        let edited = format!("{}\n{}{}", &text[..end], entries, &text[end..]);
        fs::write(&path, edited).unwrap();
    }
}

/// The further reading problems of the report, as (entry, problem).
fn problems(report: &Report) -> Vec<(usize, ReadingProblem)> {
    report
        .errors
        .iter()
        .filter_map(|e| match &e.kind {
            ErrorKind::FurtherReading {
                master,
                entry,
                problem,
            } => {
                assert_eq!(master, "round-trip-time");
                Some((*entry, problem.clone()))
            }
            _ => None,
        })
        .collect()
}

const VALID_PT: &str = r#"
[[further_reading]]
title = "Example Title"
author = "Ana Author"
chapter = "capítulo 3"
publisher_url = "https://www.example-press.com/example-title"

[[further_reading]]
title = "Another Example"
author = "Bruno Writer e Carla Writer"
chapter = "partes 1-2"
"#;

const VALID_EN: &str = r#"
[[further_reading]]
title = "Example Title"
author = "Ana Author"
chapter = "chapter 3"
publisher_url = "https://www.example-press.com/example-title"

[[further_reading]]
title = "Another Example"
author = "Bruno Writer and Carla Writer"
chapter = "Parts 1-2"
"#;

/// One English entry with `body` as its keys; PT gets a valid entry.
fn one_en_entry(root: &Path, body: &str) {
    let pt = "[[further_reading]]\ntitle = \"Example Title\"\nauthor = \"Ana Author\"\nchapter = \"capítulo 3\"\n";
    add_reading(root, pt, &format!("[[further_reading]]\n{body}"));
}

#[test]
fn valid_entries_with_and_without_url_pass() {
    let root = fresh_copy("further_reading_valid");
    add_reading(&root, VALID_PT, VALID_EN);

    let report = check_tree(&root);
    assert!(report.errors.is_empty(), "{:#?}", report.errors);

    let tree = lesson::load_tree(&root).unwrap();
    let en = &tree.tracks[0].islands[0].masters[0].lessons[&Lang::En];
    assert_eq!(en.front.further_reading.len(), 2);
    assert_eq!(en.front.further_reading[1].publisher_url, None);
}

#[test]
fn url_outside_the_allowlist_fails() {
    let root = fresh_copy("further_reading_not_allowed");
    one_en_entry(
        &root,
        "title = \"Example Title\"\nauthor = \"Ana Author\"\nchapter = \"chapter 3\"\npublisher_url = \"https://free-pdfs.example.net/example-title\"\n",
    );

    let report = check_tree(&root);
    assert_eq!(
        problems(&report),
        vec![(
            1,
            ReadingProblem::HostNotAllowed("free-pdfs.example.net".to_string())
        )]
    );
}

#[test]
fn lookalike_domain_fails() {
    let root = fresh_copy("further_reading_lookalike");
    one_en_entry(
        &root,
        "title = \"Example Title\"\nauthor = \"Ana Author\"\nchapter = \"chapter 3\"\npublisher_url = \"https://example-press.com.evil.net/example-title\"\n",
    );

    let report = check_tree(&root);
    assert_eq!(
        problems(&report),
        vec![(
            1,
            ReadingProblem::HostNotAllowed("example-press.com.evil.net".to_string())
        )]
    );
}

#[test]
fn url_must_be_https() {
    let root = fresh_copy("further_reading_http");
    one_en_entry(
        &root,
        "title = \"Example Title\"\nauthor = \"Ana Author\"\nchapter = \"chapter 3\"\npublisher_url = \"http://example-press.com/example-title\"\n",
    );

    let report = check_tree(&root);
    assert_eq!(problems(&report), vec![(1, ReadingProblem::NotHttps)]);
}

#[test]
fn non_hostname_characters_in_the_host_fail() {
    // TOML literal strings ('...') keep the backslash as is; the basic
    // strings ("...") turn `\t` and `\n` into a real tab and newline.
    for (name, url) in [
        ("backslash", r"'https://evil.net\.example-press.com/'"),
        ("percent", r"'https://evil.net%5C.example-press.com/'"),
        ("space", r"'https://evil.net .example-press.com/'"),
        ("tab", r#""https://evil.net\t.example-press.com/""#),
        ("newline", r#""https://evil.net\n.example-press.com/""#),
    ] {
        let root = fresh_copy(&format!("further_reading_host_{name}"));
        one_en_entry(
            &root,
            &format!(
                "title = \"Example Title\"\nauthor = \"Ana Author\"\nchapter = \"chapter 3\"\npublisher_url = {url}\n"
            ),
        );

        let report = check_tree(&root);
        assert_eq!(
            problems(&report),
            vec![(1, ReadingProblem::NoHost)],
            "{name}"
        );
    }
}

#[test]
fn missing_title_fails() {
    let root = fresh_copy("further_reading_no_title");
    one_en_entry(&root, "author = \"Ana Author\"\nchapter = \"chapter 3\"\n");

    let report = check_tree(&root);
    assert_eq!(
        problems(&report),
        vec![(1, ReadingProblem::Missing("title"))]
    );
}

#[test]
fn missing_author_fails() {
    let root = fresh_copy("further_reading_no_author");
    one_en_entry(
        &root,
        "title = \"Example Title\"\nchapter = \"chapter 3\"\n",
    );

    let report = check_tree(&root);
    assert_eq!(
        problems(&report),
        vec![(1, ReadingProblem::Missing("author"))]
    );
}

#[test]
fn entry_without_chapter_passes() {
    let root = fresh_copy("further_reading_no_chapter");
    add_reading(
        &root,
        "[[further_reading]]\ntitle = \"Example Title\"\nauthor = \"Ana Author\"\n",
        "[[further_reading]]\ntitle = \"Example Title\"\nauthor = \"Ana Author\"\n",
    );

    let report = check_tree(&root);
    assert!(report.errors.is_empty(), "{:#?}", report.errors);

    let tree = lesson::load_tree(&root).unwrap();
    let master = &tree.tracks[0].islands[0].masters[0];
    let en = view::lesson(master, Lang::En, None);
    assert_eq!(en.further_reading[0].chapter, None);
    // No chapter leaves the key out of the JSON.
    let json = serde_json::to_string(&en).unwrap();
    assert!(!json.contains("\"chapter\":"), "{json}");
}

/// `chapter` may be left out, but when it is written it must say something.
#[test]
fn blank_chapter_fails() {
    let root = fresh_copy("further_reading_blank_chapter");
    one_en_entry(
        &root,
        "title = \"Example Title\"\nauthor = \"Ana Author\"\nchapter = \"  \"\n",
    );

    let report = check_tree(&root);
    assert_eq!(
        problems(&report),
        vec![(1, ReadingProblem::Missing("chapter"))]
    );
}

#[test]
fn pt_and_en_list_the_same_titles() {
    let root = fresh_copy("further_reading_parity");
    add_reading(&root, "", VALID_EN);

    let report = check_tree(&root);
    assert!(
        report.errors.iter().any(|e| matches!(
            &e.kind,
            ErrorKind::Parity(message) if message.contains("further reading")
        )),
        "{:#?}",
        report.errors
    );
}

#[test]
fn without_an_allowlist_every_url_fails() {
    let root = fresh_copy("further_reading_no_allowlist");
    fs::remove_file(root.join("publisher-allowlist.txt")).unwrap();
    add_reading(&root, VALID_PT, VALID_EN);

    let report = check_tree(&root);
    // The first entry of each language has a URL; the second has none.
    assert_eq!(
        problems(&report),
        vec![
            (
                1,
                ReadingProblem::HostNotAllowed("www.example-press.com".to_string())
            ),
            (
                1,
                ReadingProblem::HostNotAllowed("www.example-press.com".to_string())
            ),
        ]
    );
}

#[test]
fn the_view_carries_the_list() {
    let root = fresh_copy("further_reading_view");
    add_reading(&root, VALID_PT, VALID_EN);
    let tree = lesson::load_tree(&root).unwrap();
    let master = &tree.tracks[0].islands[0].masters[0];

    let en = view::lesson(master, Lang::En, None);
    assert_eq!(en.further_reading.len(), 2);
    assert_eq!(en.further_reading[0].title, "Example Title");
    assert_eq!(en.further_reading[0].chapter.as_deref(), Some("chapter 3"));
    assert_eq!(
        en.further_reading[0].publisher_url.as_deref(),
        Some("https://www.example-press.com/example-title")
    );
    assert_eq!(en.further_reading[1].publisher_url, None);

    let pt = view::lesson(master, Lang::Pt, None);
    assert_eq!(pt.further_reading[1].author, "Bruno Writer e Carla Writer");
    assert_eq!(pt.further_reading[1].chapter.as_deref(), Some("partes 1-2"));

    // A master without the list leaves the key out of the JSON.
    let other = &tree.tracks[0].islands[0].masters[1];
    let json = serde_json::to_string(&view::lesson(other, Lang::En, None)).unwrap();
    assert!(!json.contains("further_reading"), "{json}");
}
