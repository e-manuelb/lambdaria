//! The optional further reading list at the end of a lesson: the
//! publisher allowlist (`content/publisher-allowlist.txt`) and the rules
//! `content check` applies to each `[[further_reading]]` entry.
//!
//! Nothing here touches the network: a `publisher_url` is only read as a
//! string, and its host compared with the allowlist.

use std::collections::BTreeSet;
use std::fs;
use std::io::ErrorKind as IoErrorKind;
use std::path::Path;

use crate::check::Report;
use crate::error::{ContentError, ErrorKind, ReadingProblem};
use crate::lesson::{FurtherReading, Lesson, Master};

/// The allowlist's file name, at the root of the content tree.
pub const ALLOWLIST_FILE: &str = "publisher-allowlist.txt";

/// The domains a `publisher_url` may point at: official publisher sites.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct PublisherAllowlist {
    // Book ch. 8 (collections): a set of strings, since only "is this
    // domain in it?" is asked; `BTreeSet` keeps them sorted for `Debug`.
    domains: BTreeSet<String>,
}

impl PublisherAllowlist {
    /// Reads the allowlist from its text: one domain per line, `#` starts a
    /// comment, blank lines are skipped. Domains are compared in lowercase.
    pub fn parse(text: &str) -> PublisherAllowlist {
        let domains = text
            .lines()
            .map(|line| line.split('#').next().unwrap_or("").trim())
            .filter(|domain| !domain.is_empty())
            .map(str::to_ascii_lowercase)
            .collect();
        PublisherAllowlist { domains }
    }

    /// Reads `<root>/publisher-allowlist.txt`. A missing file is an empty
    /// allowlist, so every `publisher_url` fails (the check fails closed).
    pub fn load(root: &Path) -> Result<PublisherAllowlist, ContentError> {
        let path = root.join(ALLOWLIST_FILE);
        match fs::read_to_string(&path) {
            Ok(text) => Ok(PublisherAllowlist::parse(&text)),
            Err(err) if err.kind() == IoErrorKind::NotFound => Ok(PublisherAllowlist::default()),
            Err(err) => Err(ContentError::new(
                &path,
                None,
                ErrorKind::Io(err.to_string()),
            )),
        }
    }

    /// Whether `url` is an `https://` address on an allowlisted domain or
    /// on a subdomain of one: `www.example.com` passes for `example.com`,
    /// `example.com.evil.net` does not.
    pub fn check_url(&self, url: &str) -> Result<(), ReadingProblem> {
        let rest = url
            .strip_prefix("https://")
            .ok_or(ReadingProblem::NotHttps)?;
        let host = host_of(rest).ok_or(ReadingProblem::NoHost)?;
        let allowed = self
            .domains
            .iter()
            .any(|domain| host == *domain || host.ends_with(&format!(".{domain}")));
        if allowed {
            Ok(())
        } else {
            Err(ReadingProblem::HostNotAllowed(host))
        }
    }
}

/// The host of a URL without its `https://`, in lowercase: what comes
/// before the first `/`, `?` or `#`, without a `:port`. `None` when it is
/// empty, has a user part (`https://example.com@evil.net/` would go to
/// `evil.net`), a non-numeric port, an empty label (`a..b`), or any
/// character other than ASCII letters, digits, `-` and `.`: browsers read
/// `\` as `/`, so `https://evil.net\.example.com/` goes to `evil.net`.
fn host_of(rest: &str) -> Option<String> {
    let authority = rest.split(['/', '?', '#']).next().unwrap_or("");
    if authority.contains('@') {
        return None;
    }
    let (host, port) = authority.split_once(':').unwrap_or((authority, ""));
    // Book ch. 13 (closures and iterators): `all` runs the closure on each
    // `char` and stops at the first one that returns `false`.
    if !port.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }
    let host = host.strip_suffix('.').unwrap_or(host);
    let valid = !host.is_empty()
        && host
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '.')
        && host.split('.').all(|label| !label.is_empty());
    valid.then(|| host.to_ascii_lowercase())
}

/// The problems of one entry, in key order.
fn entry_problems(entry: &FurtherReading, allowlist: &PublisherAllowlist) -> Vec<ReadingProblem> {
    // `chapter` is optional, but a written one must not be blank: an
    // absent chapter is skipped by `filter_map`, a written one is checked
    // like the required keys.
    let chapter = entry.chapter.as_ref().map(|value| ("chapter", value));
    let mut problems: Vec<ReadingProblem> = [
        Some(("title", &entry.title)),
        Some(("author", &entry.author)),
        chapter,
    ]
    .into_iter()
    .flatten()
    .filter(|(_, value)| value.trim().is_empty())
    .map(|(key, _)| ReadingProblem::Missing(key))
    .collect();
    // Book ch. 6 (`Option` and `if let`): `publisher_url` is optional, so
    // only an entry that has one gets it checked. The two `let`s joined by
    // `&&` (a "let chain", Rust 2024) both have to match.
    if let Some(url) = &entry.publisher_url
        && let Err(problem) = allowlist.check_url(url)
    {
        problems.push(problem);
    }
    problems
}

/// Every entry of `lesson`'s further reading list follows the rules:
/// `title` and `author` are set, a written `chapter` is not blank, and a
/// `publisher_url` is an allowlisted `https://` address.
pub fn check_lesson(
    master: &Master,
    lesson: &Lesson,
    allowlist: &PublisherAllowlist,
    report: &mut Report,
) {
    for (entry, reading) in (1..).zip(&lesson.front.further_reading) {
        for problem in entry_problems(reading, allowlist) {
            report.error(
                &lesson.path,
                None,
                ErrorKind::FurtherReading {
                    master: master.meta.id.to_string(),
                    entry,
                    problem,
                },
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn allowlist() -> PublisherAllowlist {
        PublisherAllowlist::parse(
            "# publishers\nexample-press.com\n\nBooks.Example.org  # mixed case\n",
        )
    }

    #[test]
    fn parse_skips_comments_and_blank_lines() {
        let list = allowlist();
        assert_eq!(list.domains.len(), 2);
        assert!(list.domains.contains("books.example.org"));
    }

    #[test]
    fn domain_and_subdomains_pass() {
        let list = allowlist();
        assert_eq!(list.check_url("https://example-press.com/book"), Ok(()));
        assert_eq!(list.check_url("https://www.example-press.com"), Ok(()));
        assert_eq!(
            list.check_url("https://WWW.Example-Press.com:443/a?b#c"),
            Ok(())
        );
        assert_eq!(list.check_url("https://books.example.org/x"), Ok(()));
    }

    #[test]
    fn lookalikes_and_tricks_fail() {
        let list = allowlist();
        let not = |host: &str| Err(ReadingProblem::HostNotAllowed(host.to_string()));
        assert_eq!(
            list.check_url("https://example-press.com.evil.net/book"),
            not("example-press.com.evil.net")
        );
        assert_eq!(
            list.check_url("https://badexample-press.com/"),
            not("badexample-press.com")
        );
        assert_eq!(list.check_url("https://example.org/"), not("example.org"));
        assert_eq!(
            list.check_url("https://example-press.com@evil.net/"),
            Err(ReadingProblem::NoHost)
        );
        assert_eq!(list.check_url("https:///path"), Err(ReadingProblem::NoHost));
        assert_eq!(
            list.check_url("http://example-press.com/"),
            Err(ReadingProblem::NotHttps)
        );
        assert_eq!(
            list.check_url("javascript:alert(1)"),
            Err(ReadingProblem::NotHttps)
        );
    }

    #[test]
    fn non_hostname_characters_in_the_host_fail() {
        let list = PublisherAllowlist::parse("oreilly.com\n");
        // Browsers read `\` as `/`, so these would really go to evil.net.
        for url in [
            "https://evil.net\\.oreilly.com/",
            "https://evil.net%5C.oreilly.com/",
            "https://evil.net .oreilly.com/",
            "https://evil.net\t.oreilly.com/",
            "https://evil.net\n.oreilly.com/",
            "https://evil..oreilly.com/",
            "https://www.oreilly.com:44x/",
        ] {
            assert_eq!(list.check_url(url), Err(ReadingProblem::NoHost), "{url:?}");
        }
        assert_eq!(
            list.check_url("https://www.oreilly.com/library/view/example/"),
            Ok(())
        );
    }
}
