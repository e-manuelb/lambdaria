// Book ch. 11 (unit tests): the build rules are checked here with plain
// data, with no server and no GitHub.
use super::*;

fn repo(owner: &str, name: &str) -> RepoRef {
    RepoRef {
        owner: owner.to_string(),
        name: name.to_string(),
    }
}

fn island(key: &str) -> IslandRef {
    IslandRef::try_from(key.to_string()).expect("test island key is valid")
}

const TEN: &str = "2026-12-20T10:00:00Z";
const ELEVEN: &str = "2026-12-20T11:00:00Z";

/// A check run from the suite `suite`, started at ten.
fn run(name: &str, conclusion: Option<&str>, suite: u64) -> CheckRun {
    run_at(name, conclusion, suite, TEN)
}

/// A check run from the suite `suite`, started at `started_at`.
fn run_at(name: &str, conclusion: Option<&str>, suite: u64, started_at: &str) -> CheckRun {
    CheckRun {
        name: name.to_string(),
        conclusion: conclusion.map(str::to_string),
        head_sha: "abc123".to_string(),
        check_suite_id: suite,
        started_at: started_at.to_string(),
    }
}

/// Suite 1 belongs to `.github/workflows/lambdaria.yml`; any other suite
/// comes from some other workflow.
fn lambdaria_suite(id: u64) -> bool {
    id == 1
}

/// The Rust track's stage map: stage `n` follows island `rust/island-<n>`.
fn rust_stages() -> StageMap {
    StageMap {
        track: Track::Rust,
        islands: (0..=MAX_STAGE)
            .map(|n| (n, island(&format!("rust/island-{n}"))))
            .collect(),
    }
}

#[test]
fn parses_https_and_short_forms() {
    let expected = repo("octo-cat", "my_project.rs");
    for url in [
        "https://github.com/octo-cat/my_project.rs",
        "https://github.com/octo-cat/my_project.rs/",
        "https://github.com/octo-cat/my_project.rs.git",
        "octo-cat/my_project.rs",
        "  octo-cat/my_project.rs\n",
    ] {
        assert_eq!(parse_repo_url(url), Ok(expected.clone()), "{url:?}");
    }
    assert_eq!(expected.full_name(), "octo-cat/my_project.rs");
    // The longest owner GitHub allows: 39 characters.
    let long_owner = "a".repeat(39);
    assert_eq!(
        parse_repo_url(&format!("{long_owner}/x")),
        Ok(repo(&long_owner, "x"))
    );
}

#[test]
fn rejects_other_hosts_and_paths() {
    let too_long_owner = format!("{}/repo", "a".repeat(40));
    for url in [
        "",
        "octo",
        "https://gitlab.com/octo/repo",
        "https://github.com.evil.example/octo/repo",
        "http://github.com/octo/repo",
        "https://www.github.com/octo/repo",
        "github.com/octo/repo",
        "https://github.com/octo",
        "https://github.com/octo/repo/tree/main",
        "https://github.com/octo/repo/issues",
        "https://github.com/octo/repo?tab=readme",
        "https://github.com//repo",
        "octo/",
        "/repo",
        "octo/repo/extra",
        "-octo/repo",
        "octo-/repo",
        "oc--to/repo",
        "oc_to/repo",
        "oc.to/repo",
        too_long_owner.as_str(),
        "octo/.",
        "octo/..",
        "octo/re po",
        "octo/re%20po",
        "octo/répo",
    ] {
        assert_eq!(parse_repo_url(url), Err(BadRepoUrl), "{url:?}");
    }
}

#[test]
fn stage_check_name_format() {
    assert_eq!(stage_check_name(0), "lambdaria / stage-0");
    assert_eq!(stage_check_name(8), "lambdaria / stage-8");
}

#[test]
fn stage_passes_only_with_success_from_lambdaria_workflow() {
    let runs = [
        run("lambdaria / stage-0", Some("success"), 1),
        // Green, but from another workflow that copies the name.
        run("lambdaria / stage-1", Some("success"), 2),
        run("lambdaria / stage-2", Some("success"), 1),
        // Not a stage check run at all.
        run("lambdaria / incident-slow-db", Some("success"), 1),
        run("build", Some("success"), 1),
        // A stage past the last one is ignored.
        run("lambdaria / stage-9", Some("success"), 1),
        // Only the exact name counts.
        run("lambdaria / stage-+3", Some("success"), 1),
        run("lambdaria / stage-03", Some("success"), 1),
    ];
    assert_eq!(
        passing_stages(&runs, lambdaria_suite),
        BTreeSet::from([0, 2])
    );
}

#[test]
fn failed_and_missing_runs_do_not_pass() {
    let runs = [
        run("lambdaria / stage-0", Some("failure"), 1),
        // Still running: no conclusion yet.
        run("lambdaria / stage-1", None, 1),
        run("lambdaria / stage-2", Some("skipped"), 1),
        // A rerun that failed after an earlier success: the latest decides.
        run("lambdaria / stage-3", Some("success"), 1),
        run_at("lambdaria / stage-3", Some("failure"), 1, ELEVEN),
        // A rerun that passed after an earlier failure.
        run("lambdaria / stage-4", Some("failure"), 1),
        run_at("lambdaria / stage-4", Some("success"), 1, ELEVEN),
    ];
    // Stages 5 to 8 have no run at all.
    assert_eq!(passing_stages(&runs, lambdaria_suite), BTreeSet::from([4]));
    assert!(passing_stages(&[], lambdaria_suite).is_empty());
}

#[test]
fn stage_waits_for_its_island() {
    let map = rust_stages();
    let passed = BTreeSet::from([0, 1, 2]);
    // Only the islands of stages 0 and 2 are won.
    let won = BTreeSet::from([island("rust/island-0"), island("rust/island-2")]);
    assert_eq!(
        earned(&passed, &won, &map),
        vec![
            Insignia::Stage {
                track: Track::Rust,
                n: 0
            },
            Insignia::Stage {
                track: Track::Rust,
                n: 2
            },
        ]
    );
    // A won island with no passed stage earns nothing either.
    assert!(earned(&BTreeSet::new(), &won, &map).is_empty());
}

#[test]
fn stage_8_earns_portfolio() {
    let map = rust_stages();
    let passed = BTreeSet::from([8]);
    let won = BTreeSet::from([island("rust/island-8")]);
    assert_eq!(
        earned(&passed, &won, &map),
        vec![
            Insignia::Stage {
                track: Track::Rust,
                n: 8
            },
            Insignia::Portfolio { track: Track::Rust },
        ]
    );
    // Stage 8 passed before its island is won: no portfolio yet.
    assert!(earned(&passed, &BTreeSet::new(), &map).is_empty());
}

#[test]
fn project_xp_counts_stages_and_incidents() {
    let insignias = [
        Insignia::Stage {
            track: Track::Rust,
            n: 0,
        },
        Insignia::Stage {
            track: Track::Rust,
            n: 8,
        },
        Insignia::Portfolio { track: Track::Rust },
        Insignia::Incident {
            track: Track::Rust,
            id: "slow-db".to_string(),
        },
    ];
    assert_eq!(project_xp(&insignias), 100 + 100 + 50);
    assert_eq!(project_xp(&[]), 0);
}

/// The incident shapes as the clients before the on-call list knew them.
#[derive(Debug, PartialEq, Deserialize)]
struct OldIncidentView {
    id: String,
    needs_stage: u8,
    state: IncidentState,
}

#[derive(Debug, PartialEq, Deserialize)]
struct OldProjectView {
    #[serde(default)]
    incidents: Vec<OldIncidentView>,
}

#[test]
fn incident_fields_are_optional_both_ways() {
    // An old server's answer, read by this client: nothing extra.
    let old = r#"{"track":"rust","repo":{"owner":"octo","name":"tickets"},
        "default_branch":"main","linked_at":"2026-12-20T10:00:00Z",
        "incidents":[{"id":"slow-db","needs_stage":3,"state":{"kind":"offered"}}]}"#;
    let mut project: ProjectView = serde_json::from_str(old).unwrap();
    assert!(project.not_offered.is_empty());
    let incident = &project.incidents[0];
    assert_eq!(
        (&incident.title, &incident.link, incident.closed_issue),
        (&None, &None, None)
    );
    assert_eq!(incident.summary, None);

    // This server's answer, read by an old client: the same incident, and
    // the new fields are skipped.
    project.incidents[0].title = Some("The ticket list".to_string());
    project.incidents[0].summary = Some("The list takes seconds to open.".to_string());
    project.incidents[0].link = Some("https://github.com/octo/tickets/issues/new".to_string());
    project.not_offered = vec![IncidentPreview {
        id: "retry-storm".to_string(),
        title: "Every client retries at once".to_string(),
        needs_stage: 3,
        summary: Some("Your service keeps calling.".to_string()),
    }];
    let json = serde_json::to_string(&project).unwrap();
    // The texts are on the wire, so the old client did skip them.
    assert_eq!(json.matches(r#""summary":"#).count(), 2, "{json}");
    assert_eq!(
        serde_json::from_str::<OldProjectView>(&json).unwrap(),
        serde_json::from_str::<OldProjectView>(old).unwrap()
    );
}

/// The previews had a title from the start; the summary came later.
#[derive(Debug, PartialEq, Deserialize)]
struct OldIncidentPreview {
    id: String,
    title: String,
    needs_stage: u8,
}

#[test]
fn a_preview_summary_is_optional_both_ways() {
    let old = r#"{"id":"retry-storm","title":"Retry storm","needs_stage":3}"#;
    let mut preview: IncidentPreview = serde_json::from_str(old).unwrap();
    assert_eq!(preview.summary, None);
    // An absent summary is left out, not sent as `null`.
    assert_eq!(serde_json::to_string(&preview).unwrap(), old);

    preview.summary = Some("Your service keeps calling.".to_string());
    let new = serde_json::to_string(&preview).unwrap();
    assert!(new.contains(r#""summary":"Your service keeps calling.""#));
    assert_eq!(
        serde_json::from_str::<OldIncidentPreview>(&new).unwrap(),
        serde_json::from_str::<OldIncidentPreview>(old).unwrap()
    );
}

/// A stage as the clients before its name and island knew it.
#[derive(Debug, PartialEq, Deserialize)]
struct OldStageView {
    n: u8,
    state: StageState,
    #[serde(default)]
    guide: Option<String>,
}

#[test]
fn stage_texts_and_island_are_optional_both_ways() {
    // An old server's answer, read by this client.
    let old = r#"{"n":3,"state":{"kind":"not_checked"},"guide":"stages/3/README.md"}"#;
    let mut stage: StageView = serde_json::from_str(old).unwrap();
    assert_eq!(
        (&stage.title, &stage.summary, &stage.island),
        (&None, &None, &None)
    );
    // Absent fields are left out, not sent as `null`.
    assert_eq!(serde_json::to_string(&stage).unwrap(), old);

    // This server's answer, read by an old client: the same stage.
    stage.title = Some("A real database".to_string());
    stage.summary = Some("Move the data into PostgreSQL.".to_string());
    stage.island = Some(island("core/data"));
    let new = serde_json::to_string(&stage).unwrap();
    assert!(new.contains(r#""title":"A real database""#), "{new}");
    assert!(new.contains(r#""island":"core/data""#), "{new}");
    assert_eq!(serde_json::from_str::<StageView>(&new).unwrap(), stage);
    assert_eq!(
        serde_json::from_str::<OldStageView>(&new).unwrap(),
        serde_json::from_str::<OldStageView>(old).unwrap()
    );
}

#[test]
fn shapes_round_trip_json() {
    let project = ProjectView {
        track: Track::Rust,
        repo: repo("octo", "tickets"),
        default_branch: "main".to_string(),
        linked_at: "2026-12-20T10:00:00Z".to_string(),
        show_on_profile: false,
        stages: vec![
            StageView {
                n: 0,
                state: StageState::Passed {
                    sha: "abc123".to_string(),
                },
                guide: Some("stages/0/README.md".to_string()),
                title: Some("The skeleton runs".to_string()),
                summary: Some("Run it and see its first test pass.".to_string()),
                island: Some(island("rust/fundamentals")),
            },
            StageView {
                n: 1,
                state: StageState::Failed {
                    sha: "abc123".to_string(),
                },
                guide: None,
                title: None,
                summary: None,
                island: None,
            },
            StageView {
                n: 2,
                state: StageState::WaitingForIsland {
                    sha: "abc123".to_string(),
                },
                guide: None,
                title: None,
                summary: None,
                island: None,
            },
            StageView {
                n: 3,
                state: StageState::NotChecked,
                guide: None,
                title: None,
                summary: None,
                island: None,
            },
        ],
        incidents: vec![IncidentView {
            id: "slow-db".to_string(),
            needs_stage: 3,
            state: IncidentState::Open { issue: 12 },
            title: Some("The ticket list takes 9 seconds".to_string()),
            summary: Some("People wait and click again.".to_string()),
            link: None,
            closed_issue: None,
        }],
        not_offered: vec![IncidentPreview {
            id: "retry-storm".to_string(),
            title: "Every client retries at once".to_string(),
            needs_stage: 3,
            summary: None,
        }],
        last_check: Some("2026-12-20T10:05:00Z".to_string()),
    };
    let screen = BuildScreen {
        projects: vec![project.clone()],
        available_tracks: vec![Track::Rust, Track::Python],
        retry_at: None,
    };
    let json = serde_json::to_string(&screen).unwrap();
    assert_eq!(serde_json::from_str::<BuildScreen>(&json).unwrap(), screen);
    // An absent `retry_at` is left out of the JSON.
    assert!(!json.contains("retry_at"));
    assert!(json.contains(r#""state":{"kind":"waiting_for_island","sha":"abc123"}"#));

    // Absent fields read as empty: a project with no stages, incidents or
    // check yet.
    let bare: ProjectView = serde_json::from_str(
        r#"{"track":"rust","repo":{"owner":"octo","name":"tickets"},
            "default_branch":"main","linked_at":"2026-12-20T10:00:00Z"}"#,
    )
    .unwrap();
    assert!(!bare.show_on_profile && bare.stages.is_empty() && bare.incidents.is_empty());
    assert_eq!(bare.last_check, None);

    let profile = BuildProfile {
        insignias: vec![
            Insignia::Stage {
                track: Track::Rust,
                n: 8,
            },
            Insignia::Portfolio { track: Track::Rust },
            Insignia::Incident {
                track: Track::Rust,
                id: "slow-db".to_string(),
            },
        ],
        project_xp: 250,
        repo: Some(repo("octo", "tickets")),
        incident_titles: BTreeMap::from([("slow-db".to_string(), "The slow list".to_string())]),
    };
    let json = serde_json::to_string(&profile).unwrap();
    assert!(json.contains(r#""incident_titles":{"slow-db":"The slow list"}"#));
    assert_eq!(
        serde_json::from_str::<BuildProfile>(&json).unwrap(),
        profile
    );
    assert_eq!(
        profile.incident_title(&profile.insignias[2]),
        Some("The slow list")
    );
    assert_eq!(profile.incident_title(&profile.insignias[0]), None);
    // An older server sends no titles.
    let old: BuildProfile = serde_json::from_str(
        r#"{"insignias":[{"kind":"incident","track":"rust","id":"slow-db"}],"project_xp":50}"#,
    )
    .unwrap();
    assert!(old.incident_titles.is_empty());
    assert_eq!(old.incident_title(&old.insignias[0]), None);
    assert_eq!(
        serde_json::to_string(&BuildProfile::default()).unwrap(),
        r#"{"project_xp":0}"#
    );

    let refusals = [
        LinkRefused::BadUrl,
        LinkRefused::NotFound,
        LinkRefused::Private,
        LinkRefused::NotYours,
        LinkRefused::WrongTemplate {
            expected: "lambdaria/lambdaria-project-rust".to_string(),
        },
        LinkRefused::AlreadyLinked,
        LinkRefused::NoProjectForTrack,
    ];
    for refusal in refusals {
        let json = serde_json::to_string(&refusal).unwrap();
        assert_eq!(serde_json::from_str::<LinkRefused>(&json).unwrap(), refusal);
    }
    let busy = CheckRefused::GitHubBusy {
        retry_at: "2026-12-20T11:00:00Z".to_string(),
    };
    let json = serde_json::to_string(&busy).unwrap();
    assert_eq!(
        json,
        r#"{"kind":"github_busy","retry_at":"2026-12-20T11:00:00Z"}"#
    );
    for refusal in [
        busy,
        CheckRefused::TooSoon {
            retry_at: "2026-12-20T10:02:00Z".to_string(),
        },
        CheckRefused::Relink,
    ] {
        let json = serde_json::to_string(&refusal).unwrap();
        assert_eq!(
            serde_json::from_str::<CheckRefused>(&json).unwrap(),
            refusal
        );
    }
}

#[test]
fn incident_names_and_state() {
    assert_eq!(
        incident_check_name("slow-db"),
        "lambdaria / incident-slow-db"
    );
    assert_eq!(incident_label("slow-db"), "lambdaria-incident:slow-db");
    // An incident's check run is never taken for a stage's.
    assert_eq!(stage_of(&incident_check_name("3")), None);
    assert_eq!(
        serde_json::to_string(&IncidentState::Open { issue: 12 }).unwrap(),
        r#"{"kind":"open","issue":12}"#
    );
}

#[test]
fn new_issue_url_encodes_every_value() {
    let repo = RepoRef {
        owner: "octo".to_string(),
        name: "tickets".to_string(),
    };
    assert_eq!(
        new_issue_url(&repo, "Café & #1", "a+b\nc", &incident_label("slow-db")),
        "https://github.com/octo/tickets/issues/new?title=Caf%C3%A9%20%26%20%231\
         &body=a%2Bb%0Ac&labels=lambdaria-incident%3Aslow-db"
    );
}

#[test]
fn the_incident_link_carries_the_label_and_the_marker() {
    let repo = RepoRef {
        owner: "octo".to_string(),
        name: "tickets".to_string(),
    };
    assert_eq!(
        incident_issue_url(&repo, "Slow", "It waits.", "slow-db"),
        "https://github.com/octo/tickets/issues/new?title=Slow\
         &body=It%20waits.%0A%0A%3C%21--%20lambdaria-incident%3Aslow-db%20--%3E\
         &labels=lambdaria-incident%3Aslow-db"
    );
}

#[test]
fn marked_incidents_reads_only_exact_markers() {
    let found =
        |body: &str| -> Vec<String> { marked_incidents(body).map(str::to_string).collect() };
    assert_eq!(
        incident_marker("slow-db"),
        "<!-- lambdaria-incident:slow-db -->"
    );
    assert_eq!(found(&incident_marker("slow-db")), ["slow-db"]);
    // Anywhere in the text, with the line endings a browser form sends.
    assert_eq!(
        found("Story.\r\n\r\n<!-- lambdaria-incident:a -->\r\nNotes <!-- lambdaria-incident:b -->"),
        ["a", "b"]
    );
    // One left unclosed does not hide, or join, the next.
    assert_eq!(
        found("<!-- lambdaria-incident:<!-- lambdaria-incident:a -->"),
        ["a"]
    );
    for body in [
        "",
        "lambdaria-incident:a",
        "<!--lambdaria-incident:a-->",
        "<!-- lambdaria-incident:a",
        "<!-- Lambdaria-Incident:a -->",
    ] {
        assert!(found(body).is_empty(), "{body}");
    }
}
