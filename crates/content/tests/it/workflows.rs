//! The cache rules of the GitHub workflows. GitHub keeps 10 GB of caches per
//! repository and evicts the oldest first, so pull requests only restore the
//! large ones, and main saves them without leftovers of older keys.
//!
//! The workflows are parsed as YAML, so a rule sees the value GitHub sees,
//! however it is written: folded over several lines, in a block, or quoted.

use std::path::{Path, PathBuf};

use serde_json::Value;

const MAIN_ONLY: &str = "github.ref == 'refs/heads/main'";

/// One step of a job.
struct Step {
    job: String,
    yaml: Value,
}

impl Step {
    /// A key of the step itself, such as `if` or `run`.
    fn field(&self, name: &str) -> Option<String> {
        text(&self.yaml[name])
    }

    /// A key under the step's `with:`, such as `path` or `key`.
    fn input(&self, name: &str) -> Option<String> {
        text(&self.yaml["with"][name])
    }

    /// Like `input`, but finds the name whatever its case, as GitHub does.
    fn input_any_case(&self, name: &str) -> Option<String> {
        // Book ch. 13 (iterators): `find` stops at the first key that fits.
        let (_, value) = self.yaml["with"]
            .as_object()?
            .iter()
            .find(|(key, _)| key.eq_ignore_ascii_case(name))?;
        text(value)
    }

    fn uses(&self, action: &str) -> bool {
        // GitHub finds an action whatever the case of its name.
        // Book ch. 6 (`if let` and `Option`): `split_once` gives `None` for a
        // `uses:` without `@`, and `is_some_and` turns that into `false`.
        self.field("uses").is_some_and(|value| {
            value
                .split_once('@')
                .is_some_and(|(name, _)| name.eq_ignore_ascii_case(action))
        })
    }
}

/// A YAML value as text, without the newline that ends a `|` block. `None`
/// when the key is not there.
fn text(value: &Value) -> Option<String> {
    // Book ch. 6 (enums and `match`): a parsed value is one of a few kinds.
    match value {
        Value::Null => None,
        Value::String(text) => Some(text.trim_end().to_string()),
        other => Some(other.to_string()),
    }
}

fn workflows() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../.github/workflows")
}

fn read(name: &str) -> Value {
    let yaml = std::fs::read_to_string(workflows().join(name)).expect("the workflow is there");
    parse(&yaml)
}

fn parse(yaml: &str) -> Value {
    serde_saphyr::from_str(yaml).expect("the workflow is YAML")
}

/// Every workflow with its file name, so that a new one is covered.
fn all_workflows() -> Vec<(String, Value)> {
    std::fs::read_dir(workflows())
        .expect("the workflows are there")
        .map(|entry| {
            let name = entry.expect("a directory entry").file_name();
            let name = name.to_str().expect("a UTF-8 file name").to_string();
            let workflow = read(&name);
            (name, workflow)
        })
        .collect()
}

/// Every step of every job under `jobs:`.
fn steps(workflow: &Value) -> Vec<Step> {
    let jobs = workflow["jobs"].as_object().expect("a workflow has jobs");
    // Book ch. 13 (iterators): `flat_map` joins the steps of all the jobs
    // into one sequence.
    jobs.iter()
        .flat_map(|(name, job)| {
            let steps = job["steps"].as_array().expect("a job has steps");
            steps.iter().map(move |yaml| Step {
                job: name.clone(),
                yaml: yaml.clone(),
            })
        })
        .collect()
}

/// The one step of `job` that `wanted` picks.
// Book ch. 10 (lifetimes): the returned step borrows from `steps`.
fn step_of<'a>(steps: &'a [Step], job: &str, wanted: impl Fn(&Step) -> bool) -> &'a Step {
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
            let job = &step.job;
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
                assert!(restore.input("path").is_some(), "{job}: {id} has no path");
                assert_eq!(step.input("path"), restore.input("path"), "{job}: {id}");
                let key = format!("${{{{ steps.{id}.outputs.cache-primary-key }}}}");
                assert_eq!(step.input("key"), Some(key), "{job}: {id}");
                saved.push(id.to_string());
            }
            if step.uses("Swatinem/rust-cache") {
                // check-ids runs on pull requests only and never saves.
                let save_if = step.input("save-if").unwrap_or_default();
                assert!(
                    save_if == format!("${{{{ {MAIN_ONLY} }}}}") || save_if == "false",
                    "{job}: save-if `{save_if}`"
                );
            }
            if step.uses("actions/cache") {
                let key = step.input("key").unwrap_or_default();
                assert!(
                    small.iter().any(|name| key.starts_with(name)),
                    "{job}: {key}"
                );
            }
        }
    }
    // The order of the jobs does not matter, so both sides are sorted.
    restored.sort();
    saved.sort();
    let large = [
        "go-cache",
        "kotlin-m2",
        "llvm",
        "m2",
        "npm-cache",
        "ruby-gems",
        "rust-examples-cache",
    ];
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
            if let Some(prefix) = step.input("restore-keys") {
                found.push((step.job.clone(), prefix));
            }
        }
    }
    let mut expected: Vec<(String, String)> = expected
        .into_iter()
        .map(|(job, prefix)| (job.to_string(), prefix))
        .collect();
    found.sort();
    expected.sort();
    assert_eq!(found, expected);
}

/// `actions/setup-go` caches unless told not to, and saves from pull requests
/// too. Every workflow is read, so a new one is covered.
#[test]
fn setup_go_keeps_its_own_cache_off() {
    let mut found = 0;
    for entry in std::fs::read_dir(workflows()).expect("the workflows are there") {
        let name = entry.expect("a directory entry").file_name();
        let name = name.to_str().expect("a UTF-8 file name");
        for step in steps(&read(name)) {
            if step.uses("actions/setup-go") {
                // A missing `cache:` means on, so only `false` passes.
                let cache = step.input("cache");
                assert_eq!(cache.as_deref(), Some("false"), "{name}: {}", step.job);
                found += 1;
            }
        }
    }
    assert!(found > 0, "no setup-go step found");
}

/// `astral-sh/setup-uv` and `actions/setup-node` can also save a cache from a
/// pull request. uv is told to save on main only. setup-node has no such
/// switch, so its cache stays off and `large_caches_are_saved_on_main_only`
/// covers the `actions/cache` steps that replace it.
#[test]
fn setup_uv_and_setup_node_do_not_save_from_pull_requests() {
    let main_only = format!("${{{{ {MAIN_ONLY} }}}}");
    let (mut uv, mut node) = (0, 0);
    for entry in std::fs::read_dir(workflows()).expect("the workflows are there") {
        let name = entry.expect("a directory entry").file_name();
        let name = name.to_str().expect("a UTF-8 file name");
        for step in steps(&read(name)) {
            let job = &step.job;
            if step.uses("astral-sh/setup-uv") {
                // A missing `save-cache` means "save".
                let save = step.input("save-cache");
                assert_eq!(save.as_ref(), Some(&main_only), "{name}: {job}");
                uv += 1;
            }
            if step.uses("actions/setup-node") {
                assert_eq!(step.input("cache"), None, "{name}: {job}");
                // Left on, it caches by itself when package.json names npm.
                let automatic = step.input("package-manager-cache");
                assert_eq!(automatic.as_deref(), Some("false"), "{name}: {job}");
                node += 1;
            }
        }
    }
    assert!(uv > 0 && node > 0, "setup-uv: {uv}, setup-node: {node}");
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
        restore.input("key").as_deref(),
        Some(
            "go-examples-v3-${{ steps.go-toolchain.outputs.image }}-${{ hashFiles(\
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

    let at = |wanted: &dyn Fn(&Step) -> bool| {
        steps
            .iter()
            .position(|step| step.job == job && wanted(step))
            .expect("the step is there")
    };
    let warm = at(&|step| step.field("run") == warm_up.field("run"));
    let save = at(&|step| step.uses("actions/cache/save"));
    let tests = at(&|step| step.field("name").as_deref() == Some("Run tests (with Go)"));
    // `go mod tidy` downloads into the folder that main saves.
    let check = named("Check the toolchain and the pins");
    let script = check.field("run").expect("a script");
    // Book ch. 13 (iterators): `position` gives the index of a line, and the
    // export only counts when it comes before both commands that download.
    let line_at = |wanted: &str| {
        script
            .lines()
            .position(|line| line == wanted)
            .unwrap_or_else(|| panic!("`{wanted}` is missing in {script}"))
    };
    let export = line_at(r#"export GOMODCACHE="$LAMBDARIA_GO_EXAMPLES_CACHE/mod""#);
    let tidy = line_at("go mod tidy -diff");
    let verify = line_at("go mod verify");
    assert!(export < verify && export < tidy, "{script}");
    // Nothing may `unset` the variable or point it elsewhere on the way, so
    // the export is the only line naming it before the later of the two.
    let naming: Vec<_> = script
        .lines()
        .take(tidy.max(verify))
        .filter(|line| line.contains("GOMODCACHE"))
        .collect();
    assert_eq!(naming.len(), 1, "{script}");
    let restored = at(&|step| step.uses("actions/cache/restore"));
    let checked = at(&|step| step.field("run") == check.field("run"));
    assert!(restored < checked && checked < warm && warm < save && save < tests);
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
        borrowed.input("shared-key").as_deref(),
        Some("shell-examples")
    );
    // Without a `shared-key` of its own, the cache is named after the job.
    assert_eq!(cache("shell-examples").input("shared-key"), None);
}

/// These actions cache only when `cache:` asks them to, and then they save
/// from pull requests too, with no input to stop it.
const OPT_IN_CACHES: [&str; 3] = [
    "actions/setup-java",
    "actions/setup-python",
    "actions/setup-dotnet",
];

/// The jobs where one of `OPT_IN_CACHES` has its cache on.
fn setup_caches_on(workflow: &Value) -> Vec<String> {
    steps(workflow)
        .into_iter()
        .filter(|step| OPT_IN_CACHES.iter().any(|action| step.uses(action)))
        // Book ch. 6 (`Option`): no `cache:` at all means off.
        .filter(|step| {
            step.input_any_case("cache")
                .is_some_and(|cache| !cache.is_empty() && cache != "false")
        })
        .map(|step| step.job)
        .collect()
}

/// Whether one line of a cache `path:` is npm's cache.
fn is_npm_cache(path: &str) -> bool {
    matches!(
        path.trim().trim_end_matches('/'),
        "~/.npm" | "~/.npm/_cacache"
    )
}

/// The jobs that save npm's cache before `npm ci` has filled it.
fn early_npm_saves(workflow: &Value) -> Vec<String> {
    let steps = steps(workflow);
    let runs_npm_ci = |step: &Step| {
        step.field("run").is_some_and(|script| {
            // Whole commands, so that a commented-out one does not count.
            script
                .lines()
                .any(|line| line.split_whitespace().take(2).eq(["npm", "ci"]))
        })
    };
    steps
        .iter()
        .enumerate()
        .filter(|(_, save)| {
            // A `|` block lists one path per line.
            save.uses("actions/cache/save")
                && save
                    .input_any_case("path")
                    .is_some_and(|paths| paths.lines().any(is_npm_cache))
        })
        // Book ch. 4 (slices): `..at` borrows only the steps before the save.
        .filter(|(at, save)| {
            !steps[..*at]
                .iter()
                .any(|step| step.job == save.job && runs_npm_ci(step))
        })
        .map(|(_, save)| save.job.clone())
        .collect()
}

#[test]
fn setup_actions_keep_their_own_caches_off() {
    for (name, workflow) in all_workflows() {
        assert_eq!(setup_caches_on(&workflow), Vec::<String>::new(), "{name}");
    }
}

#[test]
fn a_setup_action_with_its_cache_on_is_caught() {
    for (action, cache) in [
        ("actions/setup-java", "maven"),
        ("actions/setup-python", "pip"),
        ("actions/setup-dotnet", "true"),
    ] {
        let workflow = parse(&format!(
            "jobs:\n  build:\n    steps:\n      - uses: {action}@v1\n        with:\n          cache: {cache}\n"
        ));
        assert_eq!(setup_caches_on(&workflow), ["build"], "{action}");
    }
}

#[test]
fn a_setup_action_with_its_cache_off_passes() {
    for cache in ["false", "''"] {
        let workflow = parse(&format!(
            "jobs:\n  build:\n    steps:\n      - uses: actions/setup-java@v1\n        with:\n          cache: {cache}\n"
        ));
        assert_eq!(setup_caches_on(&workflow), Vec::<String>::new(), "{cache}");
    }
}

#[test]
fn input_names_are_read_in_any_case() {
    let workflow = parse(
        "jobs:\n  build:\n    steps:\n      - uses: actions/setup-java@v1\n        with:\n          Cache: maven\n      - uses: actions/cache/save@v1\n        with:\n          PATH: ~/.npm\n",
    );
    assert_eq!(setup_caches_on(&workflow), ["build"]);
    assert_eq!(early_npm_saves(&workflow), ["build"]);
}

#[test]
fn the_npm_cache_is_saved_after_npm_ci() {
    for (name, workflow) in all_workflows() {
        assert_eq!(early_npm_saves(&workflow), Vec::<String>::new(), "{name}");
    }
}

#[test]
fn an_npm_cache_saved_before_npm_ci_is_caught() {
    let install = "      - run: npm ci --ignore-scripts\n";
    let save = "      - uses: actions/cache/save@v1\n        with:\n          path: ~/.npm\n";
    let job =
        |first: &str, second: &str| parse(&format!("jobs:\n  build:\n    steps:\n{first}{second}"));
    assert_eq!(early_npm_saves(&job(install, save)), Vec::<String>::new());
    assert_eq!(early_npm_saves(&job(save, install)), ["build"]);
}

#[test]
fn other_spellings_of_the_npm_cache_path_are_caught() {
    for path in [
        "~/.npm/",
        "~/.npm/_cacache",
        "'  ~/.npm  '",
        "|\n            target\n            ~/.npm/",
        "|\n            ~/.npm/_cacache\n            target",
    ] {
        let workflow = parse(&format!(
            "jobs:\n  build:\n    steps:\n      - uses: actions/cache/save@v1\n        with:\n          path: {path}\n"
        ));
        assert_eq!(early_npm_saves(&workflow), ["build"], "{path}");
    }
}

#[test]
fn a_commented_out_npm_ci_does_not_count() {
    let workflow = parse(
        "jobs:\n  build:\n    steps:\n      - run: '# npm ci'\n      - uses: actions/cache/save@v1\n        with:\n          path: ~/.npm\n",
    );
    assert_eq!(early_npm_saves(&workflow), ["build"]);
}

#[test]
fn npm_ci_in_another_job_does_not_count() {
    let workflow = parse(
        "jobs:\n  build:\n    steps:\n      - run: npm ci\n  save:\n    steps:\n      - uses: actions/cache/save@v1\n        with:\n          path: ~/.npm\n",
    );
    assert_eq!(early_npm_saves(&workflow), ["save"]);
}
