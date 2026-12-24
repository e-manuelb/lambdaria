//! The cache rules of the GitHub workflows. GitHub keeps 10 GB of caches per
//! repository and evicts the oldest first, so pull requests only restore the
//! large ones, and main saves them without leftovers of older keys.
//!
//! The workflows are read as text, one step at a time: enough for these rules
//! without a YAML dependency.

use std::path::Path;

const MAIN_ONLY: &str = "github.ref == 'refs/heads/main'";

/// One step of a job.
// Book ch. 10 (lifetimes): `job` borrows from the workflow's text, so a
// `Step` cannot outlive it.
struct Step<'a> {
    job: &'a str,
    lines: Vec<&'a str>,
}

impl Step<'_> {
    /// The value of the first `name:` line, at any depth. A `|` block gives
    /// its lines, trimmed and joined.
    fn field(&self, name: &str) -> Option<String> {
        let prefix = format!("{name}:");
        // Book ch. 13 (iterators): `find_map` leaves `lines` just after the
        // match, ready to read the block that follows.
        let mut lines = self.lines.iter();
        let (indent, value) = lines.find_map(|line| {
            let text = line.trim_start().trim_start_matches("- ");
            let value = text.strip_prefix(&prefix)?;
            Some((indent_of(line), value.trim()))
        })?;
        if value != "|" {
            return Some(value.to_string());
        }
        let block: Vec<&str> = lines
            .take_while(|line| line.trim().is_empty() || indent_of(line) > indent)
            .map(|line| line.trim())
            .filter(|line| !line.is_empty())
            .collect();
        Some(block.join("\n"))
    }

    fn uses(&self, action: &str) -> bool {
        self.field("uses")
            .is_some_and(|value| value.starts_with(&format!("{action}@")))
    }
}

fn indent_of(line: &str) -> usize {
    line.len() - line.trim_start().len()
}

fn read(name: &str) -> String {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../.github/workflows");
    std::fs::read_to_string(root.join(name)).expect("the workflow is there")
}

/// Every step of every job under `jobs:`.
fn steps(workflow: &str) -> Vec<Step<'_>> {
    let mut steps: Vec<Step<'_>> = Vec::new();
    let mut job = "";
    let mut in_step = false;
    for line in workflow.lines().skip_while(|line| *line != "jobs:") {
        if indent_of(line) == 2 && line.ends_with(':') && !line.trim_start().starts_with('#') {
            job = line.trim().trim_end_matches(':');
            in_step = false;
        } else if line.starts_with("      - ") {
            steps.push(Step {
                job,
                lines: vec![line],
            });
            in_step = true;
        } else if in_step && let Some(step) = steps.last_mut() {
            step.lines.push(line);
        }
    }
    steps
}

/// The one step of `job` that `wanted` picks.
fn step_of<'s, 'a>(
    steps: &'s [Step<'a>],
    job: &str,
    wanted: impl Fn(&Step<'a>) -> bool,
) -> &'s Step<'a> {
    let found: Vec<_> = steps
        .iter()
        .filter(|step| step.job == job && wanted(step))
        .collect();
    assert_eq!(found.len(), 1, "one such step in {job}");
    found[0]
}

#[test]
fn large_caches_are_saved_on_main_only() {
    // The only caches that one `actions/cache` step may hold, which also
    // saves from pull requests: small ones, so a new one is a decision.
    let small = [
        "php-extensions-",
        "python-envs-",
        "csharp-examples-",
        "php-examples-",
        "c-cpp-examples-",
        "kotlin-compile-",
    ];
    let mut restored = Vec::new();
    let mut saved = Vec::new();
    for workflow in [read("content.yml"), read("ci.yml")] {
        let steps = steps(&workflow);
        for step in &steps {
            let job = step.job;
            if step.uses("actions/cache/restore") {
                restored.push(step.field("id").expect("a restore step has an id"));
            }
            if step.uses("actions/cache/save") {
                // The whole condition, so that nothing can widen it.
                let condition = step.field("if").unwrap_or_default();
                let id = condition
                    .strip_prefix(&format!("{MAIN_ONLY} && steps."))
                    .and_then(|rest| rest.strip_suffix(".outputs.cache-hit != 'true'"))
                    .filter(|id| !id.contains(' '))
                    .unwrap_or_else(|| panic!("{job}: save condition `{condition}`"));
                let restore = step_of(&steps, job, |other| {
                    other.uses("actions/cache/restore") && other.field("id").as_deref() == Some(id)
                });
                assert!(restore.field("path").is_some(), "{job}: {id} has no path");
                assert_eq!(step.field("path"), restore.field("path"), "{job}: {id}");
                let key = format!("${{{{ steps.{id}.outputs.cache-primary-key }}}}");
                assert_eq!(step.field("key"), Some(key), "{job}: {id}");
                saved.push(id.to_string());
            }
            if step.uses("Swatinem/rust-cache") {
                // check-ids runs on pull requests only and never saves.
                let save_if = step.field("save-if").unwrap_or_default();
                assert!(
                    save_if == format!("${{{{ {MAIN_ONLY} }}}}") || save_if == "false",
                    "{job}: save-if `{save_if}`"
                );
            }
            if step.uses("actions/cache") {
                let key = step.field("key").unwrap_or_default();
                assert!(
                    small.iter().any(|name| key.starts_with(name)),
                    "{job}: {key}"
                );
            }
        }
    }
    let large = ["m2", "rust-examples-cache", "kotlin-m2", "go-cache", "llvm"];
    assert_eq!(restored, large);
    assert_eq!(saved, large);
}

/// A `restore-keys` prefix brings an older entry into the job, and what is
/// saved afterwards holds it too. So every one is listed here.
#[test]
fn only_the_listed_caches_fall_back_to_older_entries() {
    let off_main =
        |prefix: &str| format!("${{{{ github.ref != 'refs/heads/main' && '{prefix}' || '' }}}}");
    // These two are incremental on purpose, on main too: each entry inside is
    // keyed on what built it, so after a change only the rest is rebuilt.
    let kotlin_compile = "kotlin-compile-${{ hashFiles(\
        'crates/content/data/kotlin-examples/kotlin-version.toml', \
        'crates/content/data/kotlin-examples/pins.toml', \
        'crates/content/data/kotlin-examples/lock.txt') }}-";
    let c_cpp = "c-cpp-examples-${{ hashFiles(\
        'crates/content/data/c-cpp-examples/toolchain.toml', \
        'crates/content/data/c-cpp-examples/pins.toml', \
        'crates/content/data/c-cpp-examples/.clang-format') }}-";
    // The Go cache is not listed: its main entry is always built from nothing.
    let expected = [
        ("java-examples", off_main("m2-")),
        ("rust-examples", off_main("rust-examples-")),
        ("kotlin-examples", off_main("kotlin-m2-")),
        ("kotlin-examples", kotlin_compile.to_string()),
        ("python-examples", off_main("python-envs-")),
        ("php-examples", off_main("php-examples-")),
        ("c-cpp-examples", c_cpp.to_string()),
    ];
    let mut found = Vec::new();
    for workflow in [read("content.yml"), read("ci.yml")] {
        for step in steps(&workflow) {
            if let Some(prefix) = step.field("restore-keys") {
                found.push((step.job.to_string(), prefix));
            }
        }
    }
    let expected: Vec<(String, String)> = expected
        .into_iter()
        .map(|(job, prefix)| (job.to_string(), prefix))
        .collect();
    assert_eq!(found, expected);
}

/// The Go cache holds nothing that depends on the content: it is filled with
/// the standard library and the pins, and saved before any example is built.
#[test]
fn go_cache_is_warmed_up_and_keyed_on_pins_and_image() {
    let content = read("content.yml");
    let steps = steps(&content);
    let job = "go-examples";
    let named = |name: &str| {
        step_of(&steps, job, |step| {
            step.field("name").as_deref() == Some(name)
        })
    };

    let restore = step_of(&steps, job, |step| step.uses("actions/cache/restore"));
    assert_eq!(
        restore.field("key").as_deref(),
        Some(
            "go-examples-v2-${{ steps.go-toolchain.outputs.image }}-${{ hashFiles(\
             'crates/content/data/go-examples/go.mod', \
             'crates/content/data/go-examples/go.sum') }}"
        )
    );
    let toolchain = named("Read the pinned Go toolchain");
    assert_eq!(toolchain.field("id").as_deref(), Some("go-toolchain"));
    let script = toolchain.field("run").expect("a script");
    assert!(
        script
            .lines()
            .any(|line| line == r#"echo "image=$ImageOS" >> "$GITHUB_OUTPUT""#),
        "{script}"
    );

    let warm_up = named("Compile the standard library and the pins");
    assert_eq!(
        warm_up.field("if").as_deref(),
        Some("steps.go-cache.outputs.cache-hit != 'true'")
    );
    let script = warm_up.field("run").expect("a script");
    // Whole lines, so that a commented-out command does not count.
    for command in [
        "go mod download",
        "CGO_ENABLED=0 go build -tags pins std .",
        "CGO_ENABLED=1 go build -race -tags pins std .",
        "CGO_ENABLED=0 go vet -tags pins .",
    ] {
        assert!(
            script.lines().any(|line| line == command),
            "the warm-up must run `{command}`"
        );
    }

    let at = |wanted: &dyn Fn(&Step<'_>) -> bool| {
        steps
            .iter()
            .position(|step| step.job == job && wanted(step))
            .expect("the step is there")
    };
    let warm = at(&|step| step.field("run") == warm_up.field("run"));
    let save = at(&|step| step.uses("actions/cache/save"));
    let tests = at(&|step| step.field("name").as_deref() == Some("Run tests (with Go)"));
    assert!(warm < save && save < tests);
}

/// check-ids only runs on pull requests, so its `shared-key` must name a cache
/// that another job saves on main.
#[test]
fn check_ids_borrows_the_shell_examples_cache() {
    let content = read("content.yml");
    let steps = steps(&content);
    let cache = |job| step_of(&steps, job, |step| step.uses("Swatinem/rust-cache"));
    let borrowed = cache("check-ids");
    assert_eq!(
        borrowed.field("shared-key").as_deref(),
        Some("shell-examples")
    );
    // Without a `shared-key` of its own, the cache is named after the job.
    assert_eq!(cache("shell-examples").field("shared-key"), None);
}
