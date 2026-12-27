//! On-call incidents (M4.5 Task 18, build mode spec §9, ADR 044): the
//! catalog, the offer, and the close rule inside "Check my tests". GitHub is a
//! `FakeGitHub` on 127.0.0.1; no test reaches the network, and nothing in
//! the server ever writes to GitHub.

use std::fs;
use std::path::Path;

use axum::Router;
use axum::http::StatusCode;
use lambdaria_content::lesson;
use lambdaria_server::progress;
use lambdaria_shared::content::{BossId, Lang};
use serde_json::{Value, json};
use sqlx::PgPool;

use crate::support;
use crate::support::build::{
    LAMBDARIA_WORKFLOW, RUNS_STARTED_AT, RUST_TEMPLATE, Run, account, catalog, get, link_rust,
    post, repo_path, serve_ci, serve_repo, server, stage,
};
use crate::support::github::FakeGitHub;

const SHA: &str = "c0ffee0000000000000000000000000000000001";
/// The times of the story every test tells, in order: the incident is
/// offered, the issue is opened, then CI runs (`RUNS_STARTED_AT`, 07:00).
const OFFERED_AT: &str = "2027-01-15T06:00:00Z";
const ISSUE_AT: &str = "2027-01-15T06:30:00Z";
/// After CI ran.
const LATE: &str = "2027-01-15T07:30:00Z";

const INCIDENT: &str = "slow-database";
const TITLE_EN: &str = "Tickets & orders: the list takes 9 seconds";
const SUMMARY_EN: &str = "The list of tickets is slow & getting slower.";
const INCIDENT_CHECK: &str = "lambdaria / incident-slow-database";

/// A player with a linked project whose stage 0 passed.
struct Player {
    app: Router,
    fake: FakeGitHub,
    account: i64,
    cookie: String,
}

/// Links `octo/tickets` and beats the island stage 0 follows. After it,
/// GitHub has `budget` calls left this hour.
async fn linked(pool: &PgPool, budget: u32) -> Player {
    let (app, fake) = server(pool).await;
    // Linking costs one call.
    fake.set_budget(budget + 1, support::build::RESET);
    let (account, cookie) = account(pool, "ana", 5_001).await;
    serve_repo(&fake, "octo", "tickets", 5_001, false, Some(RUST_TEMPLATE));
    link_rust(&app, &cookie, "octo", "tickets").await;
    progress::save_victory(pool, account, &BossId::new("lag-wraith").unwrap())
        .await
        .unwrap();
    Player {
        app,
        fake,
        account,
        cookie,
    }
}

/// [`linked`], with stage 0 passed.
async fn ready(pool: &PgPool, budget: u32) -> Player {
    let player = linked(pool, budget).await;
    sqlx::query(
        "INSERT INTO build_results (project_id, kind, item, status, commit_sha)
         SELECT id, 'stage', '0', 'passed', 'aaa' FROM build_projects",
    )
    .execute(pool)
    .await
    .unwrap();
    player
}

/// [`ready`], with [`INCIDENT`] offered at [`OFFERED_AT`].
async fn offered(pool: &PgPool, budget: u32) -> Player {
    let player = ready(pool, budget).await;
    let (status, body) = player.offer(INCIDENT).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    // The route stamps the real clock; the tests need a known time.
    sqlx::query("UPDATE build_results SET offered_at = $1::timestamptz WHERE kind = 'incident'")
        .bind(OFFERED_AT)
        .execute(pool)
        .await
        .unwrap();
    player
}

impl Player {
    async fn offer(&self, id: &str) -> (StatusCode, Value) {
        post(
            &self.app,
            Some(&self.cookie),
            "/me/build/incident/offer",
            json!({"track": "rust", "id": id}),
        )
        .await
    }

    /// The linked project as `GET /me/build` answers it.
    async fn project(&self) -> Value {
        let (status, mut screen) = get(&self.app, Some(&self.cookie), "/me/build").await;
        assert_eq!(status, StatusCode::OK, "{screen}");
        screen["projects"][0].take()
    }

    /// "Check my tests", which must go through.
    async fn check(&self) -> Value {
        let (status, body) = self.try_check().await;
        assert_eq!(status, StatusCode::OK, "{body}");
        body
    }

    async fn try_check(&self) -> (StatusCode, Value) {
        post(
            &self.app,
            Some(&self.cookie),
            "/me/build/check",
            json!({"track": "rust"}),
        )
        .await
    }

    /// Serves a head commit whose stage 0 passed and whose incident check
    /// has this conclusion, both from `workflow`.
    fn serve_runs(&self, conclusion: &str, workflow: &str) {
        let runs = [
            Run {
                name: "lambdaria / stage-0",
                conclusion: "success",
                suite: 1,
            },
            Run {
                name: INCIDENT_CHECK,
                conclusion,
                suite: 2,
            },
        ];
        serve_ci(
            &self.fake,
            "octo",
            "tickets",
            SHA,
            &runs,
            &[(1, LAMBDARIA_WORKFLOW), (2, workflow)],
        );
    }

    fn serve_issues(&self, issues: &[Value]) {
        self.fake
            .page(&issues_path(), &json!(issues).to_string(), "\"issues-v1\"");
    }

    /// How many calls asked GitHub for issues.
    fn issue_calls(&self) -> usize {
        self.fake
            .calls()
            .iter()
            .filter(|call| call.path.contains("/issues"))
            .count()
    }
}

/// The issues page of a check whose oldest waiting incident was offered at
/// [`OFFERED_AT`].
fn issues_path() -> String {
    format!(
        "{}/issues?state=all&sort=updated&since={OFFERED_AT}&per_page=100",
        repo_path("octo", "tickets")
    )
}

/// One issue as GitHub writes it, labeled for `incident`.
fn issue(number: u64, incident: &str, state: &str, created_at: &str) -> Value {
    json!({
        "number": number,
        "state": state,
        "labels": [{"name": "bug"}, {"name": format!("lambdaria-incident:{incident}")}],
        "created_at": created_at,
        "closed_at": (state == "closed").then_some(LATE),
    })
}

/// The GitHub user id of the repository's owner, in every test here.
const OWNER_ID: i64 = 5_001;

/// An issue born without its label: GitHub kept only the text of the link.
/// `author` is a GitHub user id. The line breaks are those a browser sends.
fn unlabeled(number: u64, body: &str, state: &str, author: i64) -> Value {
    let mut issue = issue(number, INCIDENT, state, ISSUE_AT);
    issue["labels"] = json!([]);
    issue["body"] = json!(format!("The list is slow.\r\n\r\n{body}"));
    issue["user"] = json!({"login": "someone", "id": author});
    issue
}

/// The saved row of [`INCIDENT`]: status, commit and issue number.
async fn row(pool: &PgPool) -> (String, Option<String>, Option<i32>) {
    sqlx::query_as(
        "SELECT status, commit_sha, issue_number FROM build_results WHERE kind = 'incident'",
    )
    .fetch_one(pool)
    .await
    .unwrap()
}

/// The value of query parameter `name` in `url`, percent-decoded.
fn query_value(url: &str, name: &str) -> String {
    let (_, query) = url.split_once('?').unwrap();
    let raw = query
        .split('&')
        .find_map(|pair| pair.strip_prefix(&format!("{name}=")))
        .unwrap();
    let mut bytes = Vec::new();
    let mut rest = raw.bytes();
    while let Some(byte) = rest.next() {
        if byte == b'%' {
            let hex = [rest.next().unwrap(), rest.next().unwrap()];
            let hex = std::str::from_utf8(&hex).unwrap();
            bytes.push(u8::from_str_radix(hex, 16).unwrap());
        } else {
            bytes.push(byte);
        }
    }
    String::from_utf8(bytes).unwrap()
}

#[test]
fn incident_file_parses() {
    let tree = lesson::load_tree(&support::content::content_dir()).unwrap();
    let slow = tree
        .incidents
        .iter()
        .find(|incident| incident.meta.id == INCIDENT)
        .unwrap();
    assert_eq!(slow.meta.needs_stage, 0);
    assert_eq!(
        slow.texts[&Lang::En].title,
        "Tickets & orders: the list takes 9 seconds"
    );
    assert!(slow.texts[&Lang::Pt].story.contains("São 3 da manhã"));
}

/// Every incident names the stage it needs: a file without one does not
/// load, and the server's catalog carries the number.
#[sqlx::test]
async fn incident_needs_stage(pool: PgPool) {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join("incident-needs-stage");
    let dir = root.join("project/incidents/no-stage");
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join("meta.toml"), "id = \"no-stage\"\n").unwrap();
    for name in ["pt.md", "en.md"] {
        fs::write(dir.join(name), "# Title\n\nStory.\n").unwrap();
    }
    let errors = lesson::load_tree(&root).unwrap_err();
    assert!(
        errors
            .iter()
            .any(|error| error.to_string().contains("needs_stage")),
        "{errors:?}"
    );

    let catalog = catalog(&pool).await;
    let needs = |id| catalog.incident(id, Lang::En).map(|i| i.needs_stage);
    assert_eq!(needs("slow-database"), Some(0));
    assert_eq!(needs("retry-storm"), Some(3));
    assert_eq!(needs("unknown"), None);
}

#[sqlx::test]
async fn offer_builds_prefilled_url(pool: PgPool) {
    let player = ready(&pool, 60).await;
    let before = player.fake.call_count();
    let (status, body) = player.offer(INCIDENT).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let url = body["url"].as_str().unwrap();

    // The repository is the linked one, and every reserved character of
    // the texts is encoded, so the query has exactly its three values.
    assert!(
        url.starts_with(
            "https://github.com/octo/tickets/issues/new\
             ?title=Tickets%20%26%20orders%3A%20the%20list%20takes%209%20seconds&body="
        ),
        "{url}"
    );
    assert!(
        url.ends_with("&labels=lambdaria-incident%3Aslow-database"),
        "{url}"
    );
    assert_eq!(url.matches('&').count(), 2, "{url}");
    assert!(!url.contains(['#', '+', '\n', ' ']), "{url}");
    let story = query_value(url, "body");
    assert!(story.contains("\n- Request #42 waited 9 s for 1 + 1 rows.\n- "));
    assert!(story.contains("café"));
    // The marker is the last paragraph, in case the label is not created.
    assert!(
        story.ends_with("\n\n<!-- lambdaria-incident:slow-database -->"),
        "{story}"
    );

    // The summary is for the game's list only.
    assert!(!url.contains("getting%20slower."), "{url}");

    // Nothing was asked of GitHub, and the offer is on the screen.
    assert_eq!(player.fake.call_count(), before);
    let (_, screen) = get(&player.app, Some(&player.cookie), "/me/build").await;
    // The screen carries the same page, so a reload keeps its link.
    assert_eq!(
        screen["projects"][0]["incidents"],
        json!([{
            "id": INCIDENT, "needs_stage": 0, "state": {"kind": "offered"},
            "title": TITLE_EN, "summary": SUMMARY_EN, "link": url
        }])
    );
    let stamped: (bool,) =
        sqlx::query_as("SELECT offered_at IS NOT NULL FROM build_results WHERE kind = 'incident'")
            .fetch_one(&pool)
            .await
            .unwrap();
    assert!(stamped.0);
}

#[sqlx::test]
async fn offer_speaks_the_players_language(pool: PgPool) {
    let player = ready(&pool, 60).await;
    sqlx::query("UPDATE accounts SET lang = 'pt' WHERE id = $1")
        .bind(player.account)
        .execute(&pool)
        .await
        .unwrap();
    let (_, body) = player.offer(INCIDENT).await;
    let url = body["url"].as_str().unwrap();
    assert_eq!(
        query_value(url, "title"),
        "Ingressos & pedidos: a lista leva 9 segundos"
    );
    assert!(url.contains("S%C3%A3o%203%20da%20manh%C3%A3"), "{url}");
}

/// The incidents not offered yet come with their titles in the player's
/// language, locked ones included, and leave the list when offered.
#[sqlx::test]
async fn screen_lists_incidents_not_offered(pool: PgPool) {
    let player = ready(&pool, 60).await;
    let retry_storm = json!({
        "id": "retry-storm", "title": "Every client retries at once", "needs_stage": 3,
        "summary": "The order service stopped answering."
    });
    let project = player.project().await;
    assert_eq!(
        project["not_offered"],
        json!([
            retry_storm,
            {"id": INCIDENT, "title": TITLE_EN, "needs_stage": 0, "summary": SUMMARY_EN}
        ])
    );
    assert!(project.get("incidents").is_none());

    player.offer(INCIDENT).await;
    let project = player.project().await;
    assert_eq!(project["not_offered"], json!([retry_storm]));
    assert_eq!(project["incidents"][0]["id"], INCIDENT);

    sqlx::query("UPDATE accounts SET lang = 'pt' WHERE id = $1")
        .bind(player.account)
        .execute(&pool)
        .await
        .unwrap();
    let project = player.project().await;
    assert_eq!(
        project["not_offered"][0]["title"],
        "Todos os clientes tentam de novo ao mesmo tempo"
    );
    assert_eq!(
        project["not_offered"][0]["summary"],
        "O serviço dos pedidos parou de responder."
    );
    let offered = &project["incidents"][0];
    assert_eq!(
        offered["summary"],
        "A lista de ingressos está lenta & piorando."
    );
    assert_eq!(
        offered["title"],
        "Ingressos & pedidos: a lista leva 9 segundos"
    );
    let link = offered["link"].as_str().unwrap();
    assert_eq!(query_value(link, "title"), offered["title"]);
    // "Check my tests" answers the same lists, in the same language.
    player.serve_runs("success", LAMBDARIA_WORKFLOW);
    player.serve_issues(&[]);
    let checked = player.check().await;
    assert_eq!(checked["not_offered"], project["not_offered"]);
    assert_eq!(checked["incidents"], project["incidents"]);
}

/// An incident offered once and then taken out of the catalog is in
/// neither list.
#[sqlx::test]
async fn incident_out_of_the_catalog_is_not_shown(pool: PgPool) {
    let player = ready(&pool, 60).await;
    sqlx::query(
        "INSERT INTO build_results (project_id, kind, item, status, offered_at)
         SELECT id, 'incident', 'long-gone', 'offered', $1::timestamptz FROM build_projects",
    )
    .bind(OFFERED_AT)
    .execute(&pool)
    .await
    .unwrap();
    let project = player.project().await;
    assert!(project.get("incidents").is_none(), "{project}");
    assert!(!project.to_string().contains("long-gone"));
    assert_eq!(project["not_offered"].as_array().unwrap().len(), 2);
}

#[sqlx::test]
async fn offer_refused_before_stage(pool: PgPool) {
    // Stage 0 was never checked.
    let player = linked(&pool, 60).await;
    let (status, body) = player.offer(INCIDENT).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(body, json!({"kind": "stage_not_passed", "needs_stage": 0}));

    // Its last check failed.
    sqlx::query(
        "INSERT INTO build_results (project_id, kind, item, status)
         SELECT id, 'stage', '0', 'failed' FROM build_projects",
    )
    .execute(&pool)
    .await
    .unwrap();
    assert_eq!(
        player.offer(INCIDENT).await.0,
        StatusCode::UNPROCESSABLE_ENTITY
    );

    // Passing stage 0 does not open an incident that needs stage 3.
    sqlx::query("UPDATE build_results SET status = 'passed'")
        .execute(&pool)
        .await
        .unwrap();
    let (_, body) = player.offer("retry-storm").await;
    assert_eq!(body, json!({"kind": "stage_not_passed", "needs_stage": 3}));

    let saved: (i64,) =
        sqlx::query_as("SELECT count(*) FROM build_results WHERE kind = 'incident'")
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(saved.0, 0);
}

/// A stage that waits for its island earned nothing yet, so it opens no
/// incident either.
#[sqlx::test]
async fn offer_refused_while_the_stage_waits_for_its_island(pool: PgPool) {
    let player = ready(&pool, 60).await;
    sqlx::query("DELETE FROM boss_victories WHERE account_id = $1")
        .bind(player.account)
        .execute(&pool)
        .await
        .unwrap();
    let (status, body) = player.offer(INCIDENT).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(body, json!({"kind": "stage_not_passed", "needs_stage": 0}));
}

#[sqlx::test]
async fn offer_needs_a_project_and_a_known_incident(pool: PgPool) {
    let player = ready(&pool, 60).await;
    let (status, body) = player.offer("unknown").await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(body, json!({"kind": "no_incident"}));

    // Another account has no project: Ana's does not count for it.
    let (_, other) = account(&pool, "bia", 5_002).await;
    let (status, _) = post(
        &player.app,
        Some(&other),
        "/me/build/incident/offer",
        json!({"track": "rust", "id": INCIDENT}),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

/// Offering again gives the same page and changes nothing, so an open
/// incident stays open and its first offer time stays.
#[sqlx::test]
async fn offering_again_keeps_the_incident(pool: PgPool) {
    let player = ready(&pool, 60).await;
    let (_, first) = player.offer(INCIDENT).await;
    sqlx::query(
        "UPDATE build_results SET status = 'open', issue_number = 12, offered_at = $1::timestamptz
         WHERE kind = 'incident'",
    )
    .bind(OFFERED_AT)
    .execute(&pool)
    .await
    .unwrap();

    let (status, again) = player.offer(INCIDENT).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(again, first);
    assert_eq!(row(&pool).await, ("open".to_string(), None, Some(12)));
    let same: (bool,) = sqlx::query_as(
        "SELECT offered_at = $1::timestamptz FROM build_results WHERE kind = 'incident'",
    )
    .bind(OFFERED_AT)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert!(same.0, "the first offer time stays");

    // A fixed incident is over: no new page, and it stays fixed.
    sqlx::query("UPDATE build_results SET status = 'fixed' WHERE kind = 'incident'")
        .execute(&pool)
        .await
        .unwrap();
    let (status, body) = player.offer(INCIDENT).await;
    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(body, json!({"kind": "already_closed"}));
    assert_eq!(row(&pool).await.0, "fixed");
}

#[sqlx::test]
async fn open_issue_marks_open(pool: PgPool) {
    let player = offered(&pool, 60).await;
    // Green already, but the issue is still open.
    player.serve_runs("success", LAMBDARIA_WORKFLOW);
    let mut pull_request = issue(13, INCIDENT, "closed", ISSUE_AT);
    pull_request["pull_request"] = json!({"url": "https://api.github.com/x"});
    player.serve_issues(&[
        // A pull request with the label is not the incident's issue.
        pull_request,
        issue(12, INCIDENT, "open", ISSUE_AT),
        // Another incident's issue, never offered.
        issue(11, "retry-storm", "closed", ISSUE_AT),
        // An id that only starts the same.
        issue(10, "slow-database-2", "closed", ISSUE_AT),
    ]);
    let project = player.check().await;
    assert_eq!(
        project["incidents"],
        json!([{
            "id": INCIDENT, "needs_stage": 0, "state": {"kind": "open", "issue": 12},
            "title": TITLE_EN, "summary": SUMMARY_EN
        }])
    );
    assert_eq!(row(&pool).await, ("open".to_string(), None, Some(12)));
}

#[sqlx::test]
async fn closed_issue_and_green_check_closes(pool: PgPool) {
    let player = offered(&pool, 60).await;
    player.serve_runs("success", LAMBDARIA_WORKFLOW);
    player.serve_issues(&[issue(12, INCIDENT, "closed", ISSUE_AT)]);
    let project = player.check().await;
    // Fixed: no page to open any more, and the issue it was fixed in.
    assert_eq!(
        project["incidents"],
        json!([{
            "id": INCIDENT, "needs_stage": 0, "state": {"kind": "closed"},
            "title": TITLE_EN, "summary": SUMMARY_EN, "closed_issue": 12
        }])
    );
    assert_eq!(stage(&project, 0)["state"]["kind"], "passed");
    assert_eq!(
        row(&pool).await,
        ("fixed".to_string(), Some(SHA.to_string()), Some(12))
    );

    // The profile reads it as fixed, which earns the insignia.
    let profile = lambdaria_server::build::store::public_profile(&pool, player.account)
        .await
        .unwrap();
    assert_eq!(profile[0].incidents_fixed, [INCIDENT]);
}

/// Another player's card names the incident in the language of who looks,
/// not of who earned it, and needs no session.
#[sqlx::test]
async fn profile_names_incidents_in_the_viewers_language(pool: PgPool) {
    let player = offered(&pool, 60).await;
    // The handle is the player id, so the player must be online.
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let served = player.app.clone();
    tokio::spawn(async move { axum::serve(listener, served).await.unwrap() });
    let online =
        support::chat::join(addr, Some(&player.cookie), lambdaria_shared::lang::Lang::En).await;
    let uri = format!("/build/profile/{}", online.id.0);
    let titles = async |query: &str| {
        let (status, body) = get(&player.app, None, &format!("{uri}{query}")).await;
        assert_eq!(status, StatusCode::OK, "{body}");
        body.get("incident_titles").cloned()
    };
    // Only offered: no insignia, so no title.
    assert_eq!(titles("?lang=en").await, None);

    // A second fixed incident, of one no longer in the catalog, has an
    // insignia and no title.
    sqlx::query("UPDATE build_results SET status = 'fixed' WHERE kind = 'incident'")
        .execute(&pool)
        .await
        .unwrap();
    sqlx::query(
        "INSERT INTO build_results (project_id, kind, item, status)
         SELECT id, 'incident', 'long-gone', 'fixed' FROM build_projects",
    )
    .execute(&pool)
    .await
    .unwrap();
    let pt = json!({INCIDENT: "Ingressos & pedidos: a lista leva 9 segundos"});
    assert_eq!(titles("?lang=en").await, Some(json!({INCIDENT: TITLE_EN})));
    assert_eq!(titles("?lang=pt").await, Some(pt.clone()));
    // As on the content routes: Portuguese when missing or unknown.
    assert_eq!(titles("").await, Some(pt.clone()));
    assert_eq!(titles("?lang=xx").await, Some(pt));
}

#[sqlx::test]
async fn closed_issue_with_red_check_stays_open(pool: PgPool) {
    let player = offered(&pool, 60).await;
    player.serve_runs("failure", LAMBDARIA_WORKFLOW);
    player.serve_issues(&[issue(12, INCIDENT, "closed", ISSUE_AT)]);
    let project = player.check().await;
    assert_eq!(
        project["incidents"][0]["state"],
        json!({"kind": "open", "issue": 12})
    );
}

/// A green run with the incident's name from another workflow file proves
/// nothing.
#[sqlx::test]
async fn check_from_another_workflow_does_not_count(pool: PgPool) {
    let player = offered(&pool, 60).await;
    player.serve_runs("success", ".github/workflows/other.yml");
    player.serve_issues(&[issue(12, INCIDENT, "closed", ISSUE_AT)]);
    let project = player.check().await;
    assert_eq!(project["incidents"][0]["state"]["kind"], "open");
}

#[sqlx::test]
async fn check_older_than_issue_does_not_count(pool: PgPool) {
    let player = offered(&pool, 60).await;
    player.serve_runs("success", LAMBDARIA_WORKFLOW);
    // Created after the run started, and one in the same second.
    player.serve_issues(&[
        issue(13, INCIDENT, "closed", LATE),
        issue(12, INCIDENT, "closed", RUNS_STARTED_AT),
    ]);
    let project = player.check().await;
    assert_eq!(
        project["incidents"][0]["state"],
        json!({"kind": "open", "issue": 13})
    );
}

/// An issue from before the offer is not this incident's, even closed and
/// green: the incident stays offered.
#[sqlx::test]
async fn issue_older_than_the_offer_does_not_count(pool: PgPool) {
    let player = offered(&pool, 60).await;
    player.serve_runs("success", LAMBDARIA_WORKFLOW);
    player.serve_issues(&[issue(9, INCIDENT, "closed", "2027-01-15T05:00:00Z")]);
    let project = player.check().await;
    assert_eq!(project["incidents"][0]["state"], json!({"kind": "offered"}));
    assert_eq!(row(&pool).await, ("offered".to_string(), None, None));
}

#[sqlx::test]
async fn issues_call_only_with_incident_offered(pool: PgPool) {
    // Nothing offered: three calls, none for issues.
    let player = ready(&pool, 60).await;
    player.serve_runs("success", LAMBDARIA_WORKFLOW);
    let linked = player.fake.call_count();
    player.check().await;
    assert_eq!(player.fake.call_count() - linked, 3);
    assert_eq!(player.issue_calls(), 0);
}

#[sqlx::test]
async fn issues_call_with_incident_offered(pool: PgPool) {
    let player = offered(&pool, 60).await;
    player.serve_runs("success", LAMBDARIA_WORKFLOW);
    player.serve_issues(&[]);
    let linked = player.fake.call_count();
    player.check().await;
    assert_eq!(player.fake.call_count() - linked, 4);
    assert_eq!(player.fake.calls().last().unwrap().path, issues_path());
}

/// Once fixed, the incident costs no more calls.
#[sqlx::test]
async fn no_issues_call_for_a_fixed_incident(pool: PgPool) {
    let player = offered(&pool, 60).await;
    sqlx::query("UPDATE build_results SET status = 'fixed' WHERE kind = 'incident'")
        .execute(&pool)
        .await
        .unwrap();
    player.serve_runs("failure", LAMBDARIA_WORKFLOW);
    let project = player.check().await;
    assert_eq!(player.issue_calls(), 0);
    assert_eq!(project["incidents"][0]["state"], json!({"kind": "closed"}));
}

#[sqlx::test]
async fn budget_covers_issues_call(pool: PgPool) {
    // 13 left: three calls fit above the reserve of 10, four do not. The
    // check is refused before the first one, not halfway.
    let player = offered(&pool, 13).await;
    player.serve_runs("success", LAMBDARIA_WORKFLOW);
    player.serve_issues(&[issue(12, INCIDENT, "open", ISSUE_AT)]);
    let linked = player.fake.call_count();
    let (status, body) = player.try_check().await;
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(body["kind"], "github_busy");
    assert_eq!(player.fake.call_count(), linked);

    // Without the incident the same budget is enough.
    sqlx::query("DELETE FROM build_results WHERE kind = 'incident'")
        .execute(&pool)
        .await
        .unwrap();
    player.check().await;
    assert_eq!(player.fake.remaining(), 10);
}

#[sqlx::test]
async fn four_calls_fit_exactly(pool: PgPool) {
    let player = offered(&pool, 14).await;
    player.serve_runs("success", LAMBDARIA_WORKFLOW);
    player.serve_issues(&[issue(12, INCIDENT, "open", ISSUE_AT)]);
    let project = player.check().await;
    assert_eq!(project["incidents"][0]["state"]["kind"], "open");
    assert_eq!(player.fake.remaining(), 10);
}

/// GitHub refusing the issues page (here `404`) keeps the stage results
/// and leaves the incident as it was.
#[sqlx::test]
async fn failed_issues_read_keeps_the_rest(pool: PgPool) {
    let player = offered(&pool, 60).await;
    player.serve_runs("success", LAMBDARIA_WORKFLOW);
    let project = player.check().await;
    assert_eq!(player.issue_calls(), 1);
    assert_eq!(
        stage(&project, 0)["state"],
        json!({"kind": "passed", "sha": SHA})
    );
    assert_eq!(project["incidents"][0]["state"], json!({"kind": "offered"}));
}

/// With no CI on the head yet, the opened issue still shows.
#[sqlx::test]
async fn open_issue_shows_without_ci(pool: PgPool) {
    let player = offered(&pool, 60).await;
    serve_ci(&player.fake, "octo", "tickets", SHA, &[], &[]);
    player.serve_issues(&[issue(12, INCIDENT, "open", ISSUE_AT)]);
    let project = player.check().await;
    assert_eq!(
        project["incidents"][0]["state"],
        json!({"kind": "open", "issue": 12})
    );
}

/// GitHub did not create the label: the marker in the owner's own issue is
/// enough.
#[sqlx::test]
async fn marker_without_label_closes(pool: PgPool) {
    let player = offered(&pool, 60).await;
    player.serve_runs("success", LAMBDARIA_WORKFLOW);
    let marker = "<!-- lambdaria-incident:slow-database -->";
    player.serve_issues(&[unlabeled(12, marker, "closed", OWNER_ID)]);
    let project = player.check().await;
    assert_eq!(project["incidents"][0]["state"], json!({"kind": "closed"}));
    assert_eq!(
        row(&pool).await,
        ("fixed".to_string(), Some(SHA.to_string()), Some(12))
    );
}

/// The label counts on its own, whoever opened the issue.
#[sqlx::test]
async fn label_without_marker_closes_whoever_the_author_is(pool: PgPool) {
    let player = offered(&pool, 60).await;
    player.serve_runs("success", LAMBDARIA_WORKFLOW);
    let mut labeled = unlabeled(12, "No marker.", "closed", OWNER_ID + 1);
    labeled["labels"] = json!([{"name": "lambdaria-incident:slow-database"}]);
    player.serve_issues(&[labeled]);
    let project = player.check().await;
    assert_eq!(project["incidents"][0]["state"], json!({"kind": "closed"}));
}

/// Anyone can open an issue in a public repository, so a stranger's marker
/// proves nothing.
#[sqlx::test]
async fn marker_by_another_author_does_not_count(pool: PgPool) {
    let player = offered(&pool, 60).await;
    player.serve_runs("success", LAMBDARIA_WORKFLOW);
    let marker = "<!-- lambdaria-incident:slow-database -->";
    player.serve_issues(&[unlabeled(12, marker, "closed", OWNER_ID + 1)]);
    let project = player.check().await;
    assert_eq!(project["incidents"][0]["state"], json!({"kind": "offered"}));
    assert_eq!(row(&pool).await, ("offered".to_string(), None, None));
}

#[sqlx::test]
async fn marker_of_another_incident_does_not_count(pool: PgPool) {
    let player = offered(&pool, 60).await;
    player.serve_runs("success", LAMBDARIA_WORKFLOW);
    let bodies = [
        "<!-- lambdaria-incident:retry-storm -->",
        // Ids that only start the same, or are cut short.
        "<!-- lambdaria-incident:slow-database-2 -->",
        "<!-- lambdaria-incident:slow -->",
        // The right id, but not the exact marker.
        "lambdaria-incident:slow-database",
        "<!--lambdaria-incident:slow-database-->",
    ];
    let issues: Vec<Value> = (12..)
        .zip(bodies)
        .map(|(number, body)| unlabeled(number, body, "closed", OWNER_ID))
        .collect();
    player.serve_issues(&issues);
    let project = player.check().await;
    assert_eq!(project["incidents"][0]["state"], json!({"kind": "offered"}));
}

/// An issue with no text has a null `body`, and a deleted account can leave
/// a null `user`: the rest of the page is still read.
#[sqlx::test]
async fn null_body_or_user_does_not_break_the_read(pool: PgPool) {
    let player = offered(&pool, 60).await;
    player.serve_runs("success", LAMBDARIA_WORKFLOW);
    let marker = "<!-- lambdaria-incident:slow-database -->";
    // Open and with higher numbers, so either would show if it counted.
    let mut no_body = unlabeled(14, marker, "open", OWNER_ID);
    no_body["body"] = Value::Null;
    let mut no_user = unlabeled(13, marker, "open", OWNER_ID);
    no_user["user"] = Value::Null;
    let labeled = issue(12, INCIDENT, "open", ISSUE_AT);
    player.serve_issues(&[no_body, no_user, labeled]);
    let project = player.check().await;
    assert_eq!(
        project["incidents"][0]["state"],
        json!({"kind": "open", "issue": 12})
    );
}
