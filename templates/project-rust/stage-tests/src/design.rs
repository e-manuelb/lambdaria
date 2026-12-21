//! Reads the headings of a Markdown file such as `DESIGN.md` (stage 8).
//!
//! The rule, as `stages/8/README.md` states it:
//! - a heading is a line outside fenced code that starts with `#`;
//! - a level-2 heading is a line that, without its trailing spaces, is
//!   exactly `## ` followed by the name (no leading spaces);
//! - fenced code starts at a line whose first non-blank characters are
//!   three backticks or three tildes and ends at the next line that
//!   starts with the same three characters; a `#` inside it is code, not
//!   a heading;
//! - a section is the lines after its heading up to the next heading; it
//!   has text when one of them is not blank and is not a fence line.

/// One level-2 section: its name and whether it holds any text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Section {
    pub name: String,
    pub has_text: bool,
}

/// The level-2 sections of `markdown`, in order.
pub fn sections(markdown: &str) -> Vec<Section> {
    let mut found: Vec<Section> = Vec::new();
    // Book ch. 6.1 (Option): `Some(marker)` while inside fenced code,
    // `None` outside it.
    let mut fence: Option<&str> = None;
    // Whether the lines being read belong to the last section in `found`
    // (false after a heading of another level ends it).
    let mut in_section = false;

    for line in markdown.lines().map(str::trim_end) {
        let marker = ["```", "~~~"]
            .into_iter()
            .find(|m| line.trim_start().starts_with(m));
        match (fence, marker) {
            (Some(open), Some(m)) if open == m => fence = None,
            (None, Some(m)) => fence = Some(m),
            _ => {}
        }
        if marker.is_some() {
            continue;
        }
        if fence.is_none() && line.starts_with('#') {
            in_section = match line.strip_prefix("## ") {
                Some(name) => {
                    found.push(Section {
                        name: name.to_string(),
                        has_text: false,
                    });
                    true
                }
                None => false,
            };
            continue;
        }
        if in_section && !line.trim().is_empty() {
            // Book ch. 8.1 (vectors): `last_mut` borrows the last section
            // mutably, if there is one.
            if let Some(section) = found.last_mut() {
                section.has_text = true;
            }
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    fn named(markdown: &str) -> Vec<(String, bool)> {
        sections(markdown)
            .into_iter()
            .map(|s| (s.name, s.has_text))
            .collect()
    }

    #[test]
    fn finds_level_two_headings_and_their_text() {
        let text =
            "# Title\n\n## Data   \nTables.\n\n## Empty\n\n### Deeper\nnot Empty's\n## Last\n";
        assert_eq!(
            named(text),
            [
                ("Data".to_string(), true),
                ("Empty".to_string(), false),
                ("Last".to_string(), false),
            ]
        );
    }

    #[test]
    fn a_hash_inside_fenced_code_is_not_a_heading() {
        let text = "## Architecture\n```sh\n# a shell comment\n## not a heading\n```\n\
                    ~~~\n# also code\n~~~\n## Data\nRows.\n";
        assert_eq!(
            named(text),
            [
                ("Architecture".to_string(), true),
                ("Data".to_string(), true)
            ]
        );
    }

    #[test]
    fn fence_lines_alone_are_not_text_and_other_shapes_are_not_headings() {
        let text = "## Code\n```\n```\n  ## Indented\n##NoSpace\n## Real\nyes\n";
        // The indented line and `##NoSpace` are not level-2 headings; the
        // indented one is text of `Code`, `##NoSpace` ends it (it starts
        // with `#`).
        assert_eq!(
            named(text),
            [("Code".to_string(), true), ("Real".to_string(), true)]
        );
        let only_fences = "## Code\n```\n```\n## Next\nx\n";
        assert_eq!(
            named(only_fences),
            [("Code".to_string(), false), ("Next".to_string(), true)]
        );
    }
}
