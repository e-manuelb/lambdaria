//! The build routes (M4.5 Task 7): link a track's project, read its CI,
//! unlink it, show it on the profile. GitHub is a `FakeGitHub` served on
//! 127.0.0.1; no test reaches the network.

use axum::http::StatusCode;
use lambdaria_server::content::store::ContentStore;
use lambdaria_server::progress;
use lambdaria_shared::content::{BossId, IslandRef, Track};
use lambdaria_shared::moderation::SanctionLength;
use lambdaria_shared::protocol::Lang;
use lambdaria_shared::world::{Place, Visitor, may_enter};
use serde_json::{Value, json};
use sqlx::PgPool;

// Book ch. 11 (integration tests): each file in `tests/` is its own
// crate that sees only the server's public API, and `mod support;` pulls
// in the helpers the test files share.
use crate::support;
use crate::support::build::{
    LAMBDARIA_WORKFLOW, RESET, RUST_TEMPLATE, Run, account, catalog, get, link_rust, post,
    post_from, repo_path, serve_ci, serve_repo, server, server_over, server_with, stage,
};

/// The commit the CI tests read.
const SHA: &str = "c0ffee0000000000000000000000000000000001";

/// `NOW` and `RESET` as the routes write them (RFC 3339, UTC).
const NOW_PLUS_INTERVAL: &str = "2027-01-15T08:02:00Z";
const RESET_TEXT: &str = "2027-01-15T08:30:00Z";

/// Beats the boss of `core/networking`, the island stage 0 follows.
async fn win_networking(pool: &PgPool, account: i64) {
    progress::save_victory(pool, account, &BossId::new("lag-wraith").unwrap())
        .await
        .unwrap();
}

/// Runs "Check my tests" for the Rust track.
async fn check(app: &axum::Router, cookie: &str) -> (StatusCode, Value) {
    post(
        app,
        Some(cookie),
        "/me/build/check",
        json!({"track": "rust"}),
    )
    .await
}

/// A public repository `octo/tickets` owned by GitHub user `owner_id`,
/// made from the Rust template.
fn serve_good_repo(fake: &support::github::FakeGitHub, owner_id: i64) {
    serve_repo(
        fake,
        "octo",
        "tickets",
        owner_id,
        false,
        Some(RUST_TEMPLATE),
    );
}

#[sqlx::test]
async fn guest_gets_401(pool: PgPool) {
    let (app, fake) = server(&pool).await;
    let (status, _) = get(&app, None, "/me/build").await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    let posts = [
        (
            "/me/build/link",
            json!({"track": "rust", "url": "https://github.com/octo/tickets"}),
        ),
        ("/me/build/check", json!({"track": "rust"})),
        ("/me/build/unlink", json!({"track": "rust"})),
        (
            "/me/build/incident/offer",
            json!({"track": "rust", "id": "slow-database"}),
        ),
        (
            "/me/build/visibility",
            json!({"track": "rust", "show": true}),
        ),
    ];
    for (uri, body) in posts {
        let (status, _) = post(&app, None, uri, body).await;
        assert_eq!(status, StatusCode::UNAUTHORIZED, "{uri}");
    }
    assert_eq!(fake.call_count(), 0);
}

#[sqlx::test]
async fn link_accepts_public_own_template_repo(pool: PgPool) {
    let (app, fake) = server(&pool).await;
    let (_, cookie) = account(&pool, "ana", 5_001).await;
    serve_good_repo(&fake, 5_001);

    let project = link_rust(&app, &cookie, "octo", "tickets").await;
    assert_eq!(project["track"], "rust");
    assert_eq!(project["repo"], json!({"owner": "octo", "name": "tickets"}));
    assert_eq!(project["default_branch"], "main");
    assert_eq!(project["show_on_profile"], false);
    let stages = project["stages"].as_array().unwrap();
    assert_eq!(stages.len(), 9);
    assert!(
        stages
            .iter()
            .all(|stage| stage["state"]["kind"] == "not_checked")
    );
    // One call: the repository itself.
    assert_eq!(fake.call_count(), 1);
    assert_eq!(fake.calls()[0].path, repo_path("octo", "tickets"));

    let (status, screen) = get(&app, Some(&cookie), "/me/build").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(screen["projects"][0]["repo"]["name"], "tickets");
    // Linked: the Rust track is no longer offered.
    assert!(screen.get("available_tracks").is_none(), "{screen}");
}

#[sqlx::test]
async fn link_refuses_bad_url(pool: PgPool) {
    let (app, fake) = server(&pool).await;
    let (_, cookie) = account(&pool, "ana", 5_001).await;
    let (status, body) = post(
        &app,
        Some(&cookie),
        "/me/build/link",
        json!({"track": "rust", "url": "https://gitlab.com/octo/tickets"}),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(body, json!({"kind": "bad_url"}));
    assert_eq!(fake.call_count(), 0);
}

/// Links `octo/tickets` for the Rust track and expects this refusal;
/// nothing is stored.
async fn assert_link_refused(pool: &PgPool, app: &axum::Router, cookie: &str, expected: Value) {
    let (status, body) = post(
        app,
        Some(cookie),
        "/me/build/link",
        json!({"track": "rust", "url": "https://github.com/octo/tickets"}),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{body}");
    assert_eq!(body, expected);
    let (stored,): (i64,) = sqlx::query_as("SELECT count(*) FROM build_projects")
        .fetch_one(pool)
        .await
        .unwrap();
    assert_eq!(stored, 0);
}

#[sqlx::test]
async fn link_refuses_private(pool: PgPool) {
    let (app, fake) = server(&pool).await;
    let (_, cookie) = account(&pool, "ana", 5_001).await;
    serve_repo(&fake, "octo", "tickets", 5_001, true, Some(RUST_TEMPLATE));
    assert_link_refused(&pool, &app, &cookie, json!({"kind": "private"})).await;
}

#[sqlx::test]
async fn link_refuses_missing_repo(pool: PgPool) {
    let (app, _fake) = server(&pool).await;
    let (_, cookie) = account(&pool, "ana", 5_001).await;
    // The fake answers 404 for a page it does not have.
    assert_link_refused(&pool, &app, &cookie, json!({"kind": "not_found"})).await;
}

#[sqlx::test]
async fn link_refuses_other_owner(pool: PgPool) {
    let (app, fake) = server(&pool).await;
    let (_, cookie) = account(&pool, "ana", 5_001).await;
    serve_good_repo(&fake, 7_777);
    assert_link_refused(&pool, &app, &cookie, json!({"kind": "not_yours"})).await;
}

#[sqlx::test]
async fn link_refuses_wrong_template(pool: PgPool) {
    let (app, fake) = server(&pool).await;
    let (_, cookie) = account(&pool, "ana", 5_001).await;
    let expected = json!({"kind": "wrong_template", "expected": RUST_TEMPLATE});
    serve_repo(
        &fake,
        "octo",
        "tickets",
        5_001,
        false,
        Some("lambdaria/lambdaria-project-go"),
    );
    assert_link_refused(&pool, &app, &cookie, expected.clone()).await;
    // Not made from any template at all.
    serve_repo(&fake, "octo", "tickets", 5_001, false, None);
    assert_link_refused(&pool, &app, &cookie, expected).await;
}

#[sqlx::test]
async fn link_refuses_second_project(pool: PgPool) {
    let (app, fake) = server(&pool).await;
    let (_, cookie) = account(&pool, "ana", 5_001).await;
    serve_good_repo(&fake, 5_001);
    link_rust(&app, &cookie, "octo", "tickets").await;
    serve_repo(
        &fake,
        "octo",
        "tickets-2",
        5_001,
        false,
        Some(RUST_TEMPLATE),
    );

    let (status, body) = post(
        &app,
        Some(&cookie),
        "/me/build/link",
        json!({"track": "rust", "url": "https://github.com/octo/tickets-2"}),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(body, json!({"kind": "already_linked"}));
    // Refused before GitHub: still only the first link's call.
    assert_eq!(fake.call_count(), 1);
}

#[sqlx::test]
async fn link_refuses_track_without_project(pool: PgPool) {
    let (app, fake) = server(&pool).await;
    let (_, cookie) = account(&pool, "ana", 5_001).await;
    serve_good_repo(&fake, 5_001);
    // The fixture has these four tracks, each with an island and a master
    // but no `project.toml`.
    for track in ["java", "kotlin", "python", "js-ts"] {
        let (status, body) = post(
            &app,
            Some(&cookie),
            "/me/build/link",
            json!({"track": track, "url": "https://github.com/octo/tickets"}),
        )
        .await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{track}");
        assert_eq!(body, json!({"kind": "no_project_for_track"}), "{track}");
    }
    assert_eq!(fake.call_count(), 0);
}

#[sqlx::test]
async fn screen_lists_only_tracks_with_a_project(pool: PgPool) {
    let (app, fake) = server(&pool).await;
    let (_, cookie) = account(&pool, "ana", 5_001).await;
    let (status, screen) = get(&app, Some(&cookie), "/me/build").await;
    assert_eq!(status, StatusCode::OK);
    // Rust has a project; Java, Kotlin, Python and JS/TS are in the
    // catalog without one, so they are not offered.
    assert_eq!(screen["available_tracks"], json!(["rust"]));
    assert!(screen.get("projects").is_none(), "{screen}");
    assert!(screen.get("retry_at").is_none(), "{screen}");
    assert_eq!(fake.call_count(), 0);
}

#[sqlx::test]
async fn check_marks_passed_stages(pool: PgPool) {
    let (app, fake) = server(&pool).await;
    let (id, cookie) = account(&pool, "ana", 5_001).await;
    win_networking(&pool, id).await;
    serve_good_repo(&fake, 5_001);
    link_rust(&app, &cookie, "octo", "tickets").await;
    serve_ci(
        &fake,
        "octo",
        "tickets",
        SHA,
        &[
            Run {
                name: "lambdaria / stage-0",
                conclusion: "success",
                suite: 7,
            },
            Run {
                name: "lambdaria / stage-1",
                conclusion: "success",
                suite: 7,
            },
            Run {
                name: "lambdaria / stage-2",
                conclusion: "failure",
                suite: 7,
            },
        ],
        &[(7, LAMBDARIA_WORKFLOW)],
    );

    let (status, project) = check(&app, &cookie).await;
    assert_eq!(status, StatusCode::OK, "{project}");
    // Stage 0 follows core/networking, which is won.
    assert_eq!(
        stage(&project, 0)["state"],
        json!({"kind": "passed", "sha": SHA})
    );
    assert_eq!(stage(&project, 0)["guide"], "stages/0/README.md");
    // Stage 1 follows rust/ownership, not won: it waits, and its guide
    // stays hidden.
    assert_eq!(
        stage(&project, 1)["state"],
        json!({"kind": "waiting_for_island", "sha": SHA})
    );
    assert!(stage(&project, 1).get("guide").is_none());
    assert_eq!(
        stage(&project, 2)["state"],
        json!({"kind": "failed", "sha": SHA})
    );
    assert_eq!(stage(&project, 3)["state"]["kind"], "not_checked");
    assert!(project["last_check"].is_string());
    // The repository, the check runs, the workflow runs.
    assert_eq!(fake.call_count(), 4);

    // Saved: the screen shows the same without asking GitHub.
    let (_, screen) = get(&app, Some(&cookie), "/me/build").await;
    assert_eq!(screen["projects"][0]["stages"], project["stages"]);
    assert_eq!(fake.call_count(), 4);
}

/// Each stage comes with its texts in the account's language, and with its
/// island even while that is not won (the guide waits for it).
#[sqlx::test]
async fn stages_speak_the_players_language(pool: PgPool) {
    let (app, fake) = server(&pool).await;
    let (id, cookie) = account(&pool, "ana", 5_001).await;
    win_networking(&pool, id).await;
    serve_good_repo(&fake, 5_001);

    let project = link_rust(&app, &cookie, "octo", "tickets").await;
    let won = stage(&project, 0);
    assert_eq!(won["title"], "Title 0");
    assert_eq!(won["summary"], "Summary of stage 0.");
    assert_eq!(won["island"], "core/networking");
    assert_eq!(won["guide"], "stages/0/README.md");
    let not_won = stage(&project, 1);
    assert_eq!(not_won["title"], "Title 1");
    assert_eq!(not_won["island"], "rust/ownership");
    assert!(not_won.get("guide").is_none(), "{not_won}");

    sqlx::query("UPDATE accounts SET lang = 'pt' WHERE id = $1")
        .bind(id)
        .execute(&pool)
        .await
        .unwrap();
    let (_, screen) = get(&app, Some(&cookie), "/me/build").await;
    let not_won = stage(&screen["projects"][0], 1);
    assert_eq!(not_won["title"], "Título 1");
    assert_eq!(not_won["summary"], "Resumo da etapa 1.");
}

/// An account with no language saved reads the stages in Portuguese.
#[sqlx::test]
async fn an_account_without_a_language_reads_portuguese(pool: PgPool) {
    let (app, fake) = server(&pool).await;
    // The test account starts in English, so Portuguese can only come from
    // the default.
    let (id, cookie) = account(&pool, "ana", 5_001).await;
    serve_good_repo(&fake, 5_001);
    let project = link_rust(&app, &cookie, "octo", "tickets").await;
    assert_eq!(stage(&project, 1)["title"], "Title 1");

    sqlx::query("UPDATE accounts SET lang = NULL WHERE id = $1")
        .bind(id)
        .execute(&pool)
        .await
        .unwrap();
    let (_, screen) = get(&app, Some(&cookie), "/me/build").await;
    let stage = stage(&screen["projects"][0], 1);
    assert_eq!(stage["title"], "Título 1");
    assert_eq!(stage["summary"], "Resumo da etapa 1.");
}

/// A new server over content an older one imported: it starts, keeps the
/// project, and the stages have no title or summary.
#[sqlx::test]
async fn content_stored_without_stage_texts_still_loads(pool: PgPool) {
    catalog(&pool).await;
    // Take the two keys out of every stored stage, as they were never there.
    let rows: Vec<(String, String)> =
        sqlx::query_as("SELECT lang, outline::text FROM content_outline")
            .fetch_all(&pool)
            .await
            .unwrap();
    assert_eq!(rows.len(), 2);
    for (lang, outline) in rows {
        let mut outline: Value = serde_json::from_str(&outline).unwrap();
        for stage in outline["projects"]["rust"]["stages"]
            .as_array_mut()
            .unwrap()
        {
            let stage = stage.as_object_mut().unwrap();
            assert!(stage.remove("title").is_some());
            assert!(stage.remove("summary").is_some());
        }
        sqlx::query("UPDATE content_outline SET outline = $1::jsonb WHERE lang = $2")
            .bind(outline.to_string())
            .bind(lang)
            .execute(&pool)
            .await
            .unwrap();
    }

    let old = ContentStore::load_active(&pool)
        .await
        .expect("the older content loads");
    let (app, fake) = server_over(pool.clone(), old).await;
    let (_, cookie) = account(&pool, "ana", 5_001).await;
    serve_good_repo(&fake, 5_001);
    let project = link_rust(&app, &cookie, "octo", "tickets").await;
    assert_eq!(project["stages"].as_array().unwrap().len(), 9);
    let first = stage(&project, 0);
    // Absent, not empty.
    assert!(first.get("title").is_none(), "{first}");
    assert!(first.get("summary").is_none(), "{first}");
    assert_eq!(first["island"], "core/networking");
}

#[sqlx::test]
async fn stage_from_other_workflow_does_not_count(pool: PgPool) {
    let (app, fake) = server(&pool).await;
    let (id, cookie) = account(&pool, "ana", 5_001).await;
    win_networking(&pool, id).await;
    serve_good_repo(&fake, 5_001);
    link_rust(&app, &cookie, "octo", "tickets").await;
    // A run with the stage's name, from a workflow the player wrote.
    serve_ci(
        &fake,
        "octo",
        "tickets",
        SHA,
        &[Run {
            name: "lambdaria / stage-0",
            conclusion: "success",
            suite: 8,
        }],
        &[(8, ".github/workflows/always-green.yml")],
    );

    let (status, project) = check(&app, &cookie).await;
    assert_eq!(status, StatusCode::OK, "{project}");
    assert_eq!(stage(&project, 0)["state"]["kind"], "not_checked");
}

/// Done-when flow: a dev-login account (negative GitHub id, ADR 023)
/// links, checks, and sees stage 0 wait for its island, then pass once
/// the island is won, without another call to GitHub.
#[sqlx::test]
async fn stage_waits_until_island_won(pool: PgPool) {
    let (app, fake) = server(&pool).await;
    let (id, cookie) = account(&pool, "dev-ana", -424_242).await;
    serve_good_repo(&fake, -424_242);
    link_rust(&app, &cookie, "octo", "tickets").await;
    serve_ci(
        &fake,
        "octo",
        "tickets",
        SHA,
        &[Run {
            name: "lambdaria / stage-0",
            conclusion: "success",
            suite: 7,
        }],
        &[(7, LAMBDARIA_WORKFLOW)],
    );

    let (status, project) = check(&app, &cookie).await;
    assert_eq!(status, StatusCode::OK, "{project}");
    assert_eq!(
        stage(&project, 0)["state"],
        json!({"kind": "waiting_for_island", "sha": SHA})
    );
    assert!(stage(&project, 0).get("guide").is_none());
    let calls = fake.call_count();

    win_networking(&pool, id).await;
    let (_, screen) = get(&app, Some(&cookie), "/me/build").await;
    let project = &screen["projects"][0];
    assert_eq!(
        stage(project, 0)["state"],
        json!({"kind": "passed", "sha": SHA})
    );
    assert_eq!(stage(project, 0)["guide"], "stages/0/README.md");
    assert_eq!(fake.call_count(), calls);
}

#[sqlx::test]
async fn check_too_soon(pool: PgPool) {
    let (app, fake) = server(&pool).await;
    let (_, cookie) = account(&pool, "ana", 5_001).await;
    serve_good_repo(&fake, 5_001);
    link_rust(&app, &cookie, "octo", "tickets").await;
    serve_ci(&fake, "octo", "tickets", SHA, &[], &[]);

    let (status, _) = check(&app, &cookie).await;
    assert_eq!(status, StatusCode::OK);
    let calls = fake.call_count();
    let (status, body) = check(&app, &cookie).await;
    assert_eq!(status, StatusCode::TOO_MANY_REQUESTS);
    assert_eq!(
        body,
        json!({"kind": "too_soon", "retry_at": NOW_PLUS_INTERVAL})
    );
    assert_eq!(fake.call_count(), calls);
}

#[sqlx::test]
async fn check_when_busy_names_reset(pool: PgPool) {
    let (app, fake) = server(&pool).await;
    let (_, cookie) = account(&pool, "ana", 5_001).await;
    serve_good_repo(&fake, 5_001);
    // GitHub says 13 calls left; the link spends one, leaving 12, and a
    // check needs 3 above the reserve of 10.
    fake.set_budget(13, RESET);
    link_rust(&app, &cookie, "octo", "tickets").await;

    let (status, body) = check(&app, &cookie).await;
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(body, json!({"kind": "github_busy", "retry_at": RESET_TEXT}));
    assert_eq!(fake.call_count(), 1);
}

#[sqlx::test]
async fn check_asks_to_relink_when_repo_is_gone(pool: PgPool) {
    let (app, fake) = server(&pool).await;
    let (_, cookie) = account(&pool, "ana", 5_001).await;
    serve_good_repo(&fake, 5_001);
    link_rust(&app, &cookie, "octo", "tickets").await;
    fake.forget(&repo_path("octo", "tickets"));

    let (status, body) = check(&app, &cookie).await;
    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(body, json!({"kind": "relink"}));
}

#[sqlx::test]
async fn check_asks_to_relink_when_branch_is_gone(pool: PgPool) {
    let (app, fake) = server(&pool).await;
    let (_, cookie) = account(&pool, "ana", 5_001).await;
    serve_good_repo(&fake, 5_001);
    link_rust(&app, &cookie, "octo", "tickets").await;
    // No check-runs page for `main`: the fake answers 404.

    let (status, body) = check(&app, &cookie).await;
    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(body, json!({"kind": "relink"}));
}

#[sqlx::test]
async fn check_without_project_is_404(pool: PgPool) {
    let (app, fake) = server(&pool).await;
    let (_, cookie) = account(&pool, "ana", 5_001).await;
    let (status, _) = check(&app, &cookie).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(fake.call_count(), 0);
}

#[sqlx::test]
async fn screen_never_calls_github(pool: PgPool) {
    let (app, fake) = server(&pool).await;
    let (_, cookie) = account(&pool, "ana", 5_001).await;
    serve_good_repo(&fake, 5_001);
    link_rust(&app, &cookie, "octo", "tickets").await;
    // Even with the repository gone from GitHub, the screen reads only
    // the database.
    fake.forget(&repo_path("octo", "tickets"));
    for _ in 0..3 {
        let (status, screen) = get(&app, Some(&cookie), "/me/build").await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(screen["projects"][0]["repo"]["name"], "tickets");
    }
    assert_eq!(fake.call_count(), 1);
}

#[sqlx::test]
async fn unlink_then_relink(pool: PgPool) {
    let (app, fake) = server(&pool).await;
    let (_, cookie) = account(&pool, "ana", 5_001).await;
    serve_good_repo(&fake, 5_001);
    link_rust(&app, &cookie, "octo", "tickets").await;

    let (status, body) = post(
        &app,
        Some(&cookie),
        "/me/build/unlink",
        json!({"track": "rust"}),
    )
    .await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    assert_eq!(body, Value::Null);
    let (_, screen) = get(&app, Some(&cookie), "/me/build").await;
    assert!(screen.get("projects").is_none(), "{screen}");
    assert_eq!(screen["available_tracks"], json!(["rust"]));
    // Unlinking again is not an error.
    let (status, _) = post(
        &app,
        Some(&cookie),
        "/me/build/unlink",
        json!({"track": "rust"}),
    )
    .await;
    assert_eq!(status, StatusCode::NO_CONTENT);

    link_rust(&app, &cookie, "octo", "tickets").await;
    let (_, screen) = get(&app, Some(&cookie), "/me/build").await;
    assert_eq!(screen["projects"].as_array().unwrap().len(), 1);
}

#[sqlx::test]
async fn visibility_without_project_is_404(pool: PgPool) {
    let (app, _fake) = server(&pool).await;
    let (_, cookie) = account(&pool, "ana", 5_001).await;
    let (status, _) = post(
        &app,
        Some(&cookie),
        "/me/build/visibility",
        json!({"track": "rust", "show": true}),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

/// A banned player may take their page off the profile, and nothing else
/// here: least of all put it back.
#[sqlx::test]
async fn banned_hides_and_unlinks(pool: PgPool) {
    let (app, fake) = server(&pool).await;
    let (id, cookie) = account(&pool, "ana", 5_001).await;
    serve_good_repo(&fake, 5_001);
    link_rust(&app, &cookie, "octo", "tickets").await;
    let shown = async || -> Option<bool> {
        sqlx::query_scalar("SELECT show_on_profile FROM build_projects")
            .fetch_optional(&pool)
            .await
            .unwrap()
    };
    let visibility =
        async |body: Value| post(&app, Some(&cookie), "/me/build/visibility", body).await;
    let show = json!({"track": "rust", "show": true});
    let hide = json!({"track": "rust", "show": false});
    let done = (StatusCode::NO_CONTENT, Value::Null);
    let banned = (StatusCode::FORBIDDEN, json!({"reason": "banned"}));
    assert_eq!(visibility(show.clone()).await, done);
    let calls = fake.call_count();
    support::moderation::ban(&pool, id, SanctionLength::Day1).await;

    assert_eq!(visibility(hide).await, done);
    assert_eq!(shown().await, Some(false));
    // Not with `show`, and not by leaving it out.
    for body in [
        show,
        json!({"track": "rust"}),
        json!({"track": "nope", "show": true}),
    ] {
        assert_eq!(visibility(body).await, banned);
        assert_eq!(shown().await, Some(false));
    }
    for (uri, body) in [
        (
            "/me/build/link",
            json!({"track": "rust", "url": "https://github.com/octo/tickets"}),
        ),
        ("/me/build/check", json!({"track": "rust"})),
    ] {
        assert_eq!(post(&app, Some(&cookie), uri, body).await, banned, "{uri}");
    }
    assert_eq!(get(&app, Some(&cookie), "/me/build").await, banned);

    let track = json!({"track": "rust"});
    assert_eq!(
        post(&app, Some(&cookie), "/me/build/unlink", track).await,
        done
    );
    assert_eq!(shown().await, None);
    assert_eq!(fake.call_count(), calls, "GitHub was not asked");
}

#[sqlx::test]
async fn bad_body_is_400(pool: PgPool) {
    let (app, _fake) = server(&pool).await;
    let (_, cookie) = account(&pool, "ana", 5_001).await;
    for uri in [
        "/me/build/link",
        "/me/build/check",
        "/me/build/unlink",
        "/me/build/visibility",
    ] {
        let (status, _) = post(&app, Some(&cookie), uri, json!({"track": "nope"})).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{uri}");
    }
}

/// serde also reads a struct from an array of its values in order. Every
/// build route refuses that as any other bad body, and changes nothing.
#[sqlx::test]
async fn array_body_is_400(pool: PgPool) {
    let (app, fake) = server(&pool).await;
    let (_, cookie) = account(&pool, "ana", 5_001).await;
    serve_good_repo(&fake, 5_001);
    let refused = (StatusCode::BAD_REQUEST, Value::Null);
    let mut wrong = Vec::new();

    let link = "/me/build/link";
    let url = "https://github.com/octo/tickets";
    let answer = post(&app, Some(&cookie), link, json!(["rust", url])).await;
    if answer != refused {
        wrong.push((link, answer.0));
    }
    let count = "SELECT count(*) FROM build_projects";
    let linked: i64 = sqlx::query_scalar(count).fetch_one(&pool).await.unwrap();
    if linked == 0 {
        // The same values in an object do link it. The field nobody knows is
        // ignored, as before.
        let body = json!({"track": "rust", "url": url, "later": 1});
        let (status, _) = post(&app, Some(&cookie), link, body).await;
        assert_eq!(status, StatusCode::OK);
    }

    let row = "SELECT to_jsonb(p) FROM build_projects p";
    let before: Value = sqlx::query_scalar(row).fetch_one(&pool).await.unwrap();
    let calls = fake.call_count();
    // The unlink last: it would take the project away from the others.
    for (uri, body) in [
        ("/me/build/check", json!(["rust"])),
        ("/me/build/incident/offer", json!(["rust", "slow-database"])),
        ("/me/build/visibility", json!(["rust", true])),
        ("/me/build/unlink", json!(["rust"])),
    ] {
        let answer = post(&app, Some(&cookie), uri, body).await;
        if answer != refused {
            wrong.push((uri, answer.0));
        }
    }
    assert!(wrong.is_empty(), "read an array: {wrong:?}");
    let after: Value = sqlx::query_scalar(row).fetch_one(&pool).await.unwrap();
    assert_eq!((after, fake.call_count()), (before, calls));
}

#[sqlx::test]
async fn profile_hides_repo_by_default(pool: PgPool) {
    let (app, fake) = server_with(&pool, support::server_pool(&pool)).await;
    let (id, cookie) = account(&pool, "ana", 5_001).await;
    win_networking(&pool, id).await;
    serve_good_repo(&fake, 5_001);
    link_rust(&app, &cookie, "octo", "tickets").await;
    serve_ci(
        &fake,
        "octo",
        "tickets",
        SHA,
        &[Run {
            name: "lambdaria / stage-0",
            conclusion: "success",
            suite: 7,
        }],
        &[(7, LAMBDARIA_WORKFLOW)],
    );
    let (status, _) = check(&app, &cookie).await;
    assert_eq!(status, StatusCode::OK);

    // The handle is the player id the player card shows (ADR 027): the
    // player must be online for it.
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let served = app.clone();
    tokio::spawn(async move { axum::serve(listener, served).await.unwrap() });
    let player = support::chat::join(addr, Some(&cookie), Lang::En).await;
    let uri = format!("/build/profile/{}", player.id.0);

    // A stranger, without a session, may read it.
    let (status, profile) = get(&app, None, &uri).await;
    assert_eq!(status, StatusCode::OK, "{profile}");
    assert_eq!(
        profile["insignias"],
        json!([{"kind": "stage", "track": "rust", "n": 0}])
    );
    assert_eq!(profile["project_xp"], 100);
    assert!(profile.get("repo").is_none(), "{profile}");

    let (status, _) = post(
        &app,
        Some(&cookie),
        "/me/build/visibility",
        json!({"track": "rust", "show": true}),
    )
    .await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let (_, profile) = get(&app, None, &uri).await;
    assert_eq!(profile["repo"], json!({"owner": "octo", "name": "tickets"}));

    let (status, _) = get(&app, None, "/build/profile/999999").await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    let (status, _) = get(&app, None, "/build/profile/not-a-handle").await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    drop(player);
}

/// What the build routes must never touch: the account's progress, its
/// lesson and review rows, its account row, and the gates.
async fn competitive_state(pool: &PgPool, account: i64) -> Vec<String> {
    let mut state = Vec::new();
    let progress = progress::load(pool, account).await.unwrap();
    state.push(format!("{progress:?}"));
    // Whole rows as JSON, so an update shows as well as an insert.
    let queries = [
        "SELECT coalesce(json_agg(t ORDER BY t::text), '[]')::text
         FROM progress_chapters t WHERE account_id = $1",
        "SELECT coalesce(json_agg(t ORDER BY t::text), '[]')::text
         FROM boss_victories t WHERE account_id = $1",
        "SELECT coalesce(json_agg(t ORDER BY t::text), '[]')::text
         FROM reviews t WHERE account_id = $1",
        "SELECT row_to_json(t)::text FROM accounts t WHERE id = $1",
    ];
    for query in queries {
        let (rows,): (String,) = sqlx::query_as(query)
            .bind(account)
            .fetch_one(pool)
            .await
            .unwrap();
        state.push(rows);
    }
    state
}

#[sqlx::test]
async fn build_never_changes_progress_or_may_enter(pool: PgPool) {
    let (app, fake) = server(&pool).await;
    let catalog = support::build::catalog(&pool).await;
    let outline = catalog.rules_outline().unwrap().clone();
    let (id, cookie) = account(&pool, "ana", 5_001).await;
    win_networking(&pool, id).await;
    let places = [
        Place::Island(IslandRef::new(Track::Core, "networking").unwrap()),
        Place::Arena(IslandRef::new(Track::Core, "networking").unwrap()),
        Place::Island(IslandRef::new(Track::Rust, "ownership").unwrap()),
        Place::Arena(IslandRef::new(Track::Rust, "ownership").unwrap()),
        Place::Island(IslandRef::new(Track::Java, "java-basics").unwrap()),
    ];
    let gates = |progress: &lambdaria_shared::progress::Progress| -> Vec<_> {
        places
            .iter()
            .map(|place| may_enter(&outline, progress, Visitor::Account, place))
            .collect()
    };
    let before = competitive_state(&pool, id).await;
    let gates_before = gates(&progress::load(&pool, id).await.unwrap());

    serve_good_repo(&fake, 5_001);
    link_rust(&app, &cookie, "octo", "tickets").await;
    // Every stage passes, on islands won and not won.
    let names: Vec<String> = (0..=8).map(|n| format!("lambdaria / stage-{n}")).collect();
    serve_ci(
        &fake,
        "octo",
        "tickets",
        SHA,
        &names
            .iter()
            .map(|name| Run {
                name,
                conclusion: "success",
                suite: 7,
            })
            .collect::<Vec<_>>(),
        &[(7, LAMBDARIA_WORKFLOW)],
    );
    let (status, _) = check(&app, &cookie).await;
    assert_eq!(status, StatusCode::OK);
    let (status, _) = post(
        &app,
        Some(&cookie),
        "/me/build/visibility",
        json!({"track": "rust", "show": true}),
    )
    .await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let (status, _) = get(&app, Some(&cookie), "/me/build").await;
    assert_eq!(status, StatusCode::OK);
    let (status, _) = post(
        &app,
        Some(&cookie),
        "/me/build/unlink",
        json!({"track": "rust"}),
    )
    .await;
    assert_eq!(status, StatusCode::NO_CONTENT);

    assert_eq!(competitive_state(&pool, id).await, before);
    assert_eq!(
        gates(&progress::load(&pool, id).await.unwrap()),
        gates_before
    );
}

#[sqlx::test]
async fn foreign_origin_refused(pool: PgPool) {
    let (app, fake) = server(&pool).await;
    let (_, cookie) = account(&pool, "ana", 5_001).await;
    serve_good_repo(&fake, 5_001);
    let posts = [
        (
            "/me/build/link",
            json!({"track": "rust", "url": "https://github.com/octo/tickets"}),
        ),
        ("/me/build/check", json!({"track": "rust"})),
        ("/me/build/unlink", json!({"track": "rust"})),
        (
            "/me/build/visibility",
            json!({"track": "rust", "show": true}),
        ),
    ];
    for (uri, body) in posts {
        let (status, _) =
            post_from(&app, Some("https://evil.example"), Some(&cookie), uri, body).await;
        assert_eq!(status, StatusCode::FORBIDDEN, "{uri}");
    }
    assert_eq!(fake.call_count(), 0);
    let (stored,): (i64,) = sqlx::query_as("SELECT count(*) FROM build_projects")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(stored, 0);
}
