//! The build mode tables (M4.5 Task 5): `build_projects` and
//! `build_results`, read and written through `build::store`.
//!
//! The tests need a PostgreSQL through `DATABASE_URL`, as in
//! `tests/chat.rs`; each gets a fresh database with the migrations applied.

use lambdaria_server::build::store::{
    self, NewProject, NewResult, ResultKind, STATUS_FIXED, STATUS_PASSED, StoreError,
};
use lambdaria_shared::content::Track;
use lambdaria_shared::protocol::Lang;
use sqlx::PgPool;

mod support;

use support::chat::account;

fn rust_project() -> NewProject {
    NewProject {
        track: Track::Rust,
        repo_id: 4242,
        full_name: "ana-gh/ticket-service".to_string(),
        default_branch: "main".to_string(),
    }
}

fn stage(n: u8, status: &str, sha: &str) -> NewResult {
    NewResult {
        kind: ResultKind::Stage,
        item: n.to_string(),
        status: status.to_string(),
        commit_sha: Some(sha.to_string()),
        issue_number: None,
        offered_at_now: false,
    }
}

async fn result_count(pool: &PgPool, project_id: i64) -> i64 {
    let (n,): (i64,) = sqlx::query_as("SELECT count(*) FROM build_results WHERE project_id = $1")
        .bind(project_id)
        .fetch_one(pool)
        .await
        .unwrap();
    n
}

#[sqlx::test]
async fn link_and_read_back(pool: PgPool) {
    let (ana, _) = account(&pool, "Ana", Lang::Pt, 0).await;

    let linked = store::link(&pool, ana, &rust_project()).await.unwrap();
    assert_eq!(linked.track, Track::Rust);
    assert_eq!(linked.repo_id, 4242);
    assert_eq!(linked.full_name, "ana-gh/ticket-service");
    assert_eq!(linked.default_branch, "main");
    // Off by default (spec §10).
    assert!(!linked.show_on_profile);
    assert!(linked.linked_at.ends_with('Z'), "{}", linked.linked_at);

    let read = store::project(&pool, ana, Track::Rust).await.unwrap();
    assert_eq!(read.as_ref(), Some(&linked));
    assert_eq!(store::projects_of(&pool, ana).await.unwrap(), vec![linked]);
    assert_eq!(store::project(&pool, ana, Track::Java).await.unwrap(), None);

    // Visibility: turned on, then shown on the public profile.
    assert!(
        store::set_visibility(&pool, ana, Track::Rust, true)
            .await
            .unwrap()
    );
    assert!(
        !store::set_visibility(&pool, ana, Track::Java, true)
            .await
            .unwrap()
    );
    let read = store::project(&pool, ana, Track::Rust)
        .await
        .unwrap()
        .unwrap();
    assert!(read.show_on_profile);

    store::save_results(
        &pool,
        read.id,
        &[stage(0, STATUS_PASSED, "aaa"), stage(1, "failed", "aaa")],
    )
    .await
    .unwrap();
    let profile = store::public_profile(&pool, ana).await.unwrap();
    assert_eq!(profile.len(), 1);
    assert_eq!(profile[0].track, Track::Rust);
    assert_eq!(profile[0].repo.as_deref(), Some("ana-gh/ticket-service"));
    assert_eq!(
        profile[0].stages_passed.iter().copied().collect::<Vec<_>>(),
        vec![0]
    );

    // Turned off again: the profile keeps the stages but hides the link.
    store::set_visibility(&pool, ana, Track::Rust, false)
        .await
        .unwrap();
    let profile = store::public_profile(&pool, ana).await.unwrap();
    assert_eq!(profile[0].repo, None);
    assert_eq!(profile[0].stages_passed.len(), 1);
}

#[sqlx::test]
async fn one_project_per_track(pool: PgPool) {
    let (ana, _) = account(&pool, "Ana", Lang::Pt, 0).await;
    let (bia, _) = account(&pool, "Bia", Lang::Pt, 0).await;
    store::link(&pool, ana, &rust_project()).await.unwrap();

    // A second Rust project for Ana is refused, and nothing changes.
    let other = NewProject {
        repo_id: 7,
        full_name: "ana-gh/other".to_string(),
        ..rust_project()
    };
    let refused = store::link(&pool, ana, &other).await;
    assert!(
        matches!(refused, Err(StoreError::AlreadyLinked)),
        "{refused:?}"
    );
    let projects = store::projects_of(&pool, ana).await.unwrap();
    assert_eq!(projects.len(), 1);
    assert_eq!(projects[0].repo_id, 4242);

    // Another track, or another account, is fine.
    let java = NewProject {
        track: Track::Java,
        ..other
    };
    store::link(&pool, ana, &java).await.unwrap();
    store::link(&pool, bia, &rust_project()).await.unwrap();
    assert_eq!(store::projects_of(&pool, ana).await.unwrap().len(), 2);
}

#[sqlx::test]
async fn unlink_removes_results(pool: PgPool) {
    let (ana, _) = account(&pool, "Ana", Lang::Pt, 0).await;
    let project = store::link(&pool, ana, &rust_project()).await.unwrap();
    store::save_results(
        &pool,
        project.id,
        &[
            stage(0, STATUS_PASSED, "aaa"),
            stage(1, STATUS_PASSED, "aaa"),
        ],
    )
    .await
    .unwrap();
    assert_eq!(result_count(&pool, project.id).await, 2);

    assert!(store::unlink(&pool, ana, Track::Rust).await.unwrap());
    assert_eq!(store::project(&pool, ana, Track::Rust).await.unwrap(), None);
    assert_eq!(result_count(&pool, project.id).await, 0);
    // Nothing left to unlink.
    assert!(!store::unlink(&pool, ana, Track::Rust).await.unwrap());
    // The track can be linked again.
    store::link(&pool, ana, &rust_project()).await.unwrap();
}

#[sqlx::test]
async fn results_upsert_by_item(pool: PgPool) {
    let (ana, _) = account(&pool, "Ana", Lang::Pt, 0).await;
    let project = store::link(&pool, ana, &rust_project()).await.unwrap();

    store::save_results(&pool, project.id, &[stage(0, "failed", "aaa")])
        .await
        .unwrap();
    // The same stage again: one row, with the newer result.
    store::save_results(&pool, project.id, &[stage(0, STATUS_PASSED, "bbb")])
        .await
        .unwrap();
    // An incident with the same item text is a different row.
    let offered = NewResult {
        kind: ResultKind::Incident,
        item: "0".to_string(),
        status: "open".to_string(),
        commit_sha: None,
        issue_number: Some(12),
        offered_at_now: true,
    };
    store::save_results(&pool, project.id, &[offered])
        .await
        .unwrap();
    // Fixing it later keeps the time it was offered.
    let fixed = NewResult {
        kind: ResultKind::Incident,
        item: "0".to_string(),
        status: STATUS_FIXED.to_string(),
        commit_sha: Some("ccc".to_string()),
        issue_number: Some(12),
        offered_at_now: false,
    };
    store::save_results(&pool, project.id, &[fixed])
        .await
        .unwrap();

    // A check that began before the fix and ends after it does not undo it.
    let stale = NewResult {
        kind: ResultKind::Incident,
        item: "0".to_string(),
        status: "open".to_string(),
        commit_sha: None,
        issue_number: Some(13),
        offered_at_now: false,
    };
    store::save_results(&pool, project.id, &[stale])
        .await
        .unwrap();

    let results = store::results(&pool, project.id).await.unwrap();
    assert_eq!(results.len(), 2, "{results:?}");
    let stage_row = results
        .iter()
        .find(|r| r.kind == ResultKind::Stage)
        .unwrap();
    assert_eq!(stage_row.item, "0");
    assert_eq!(stage_row.status, STATUS_PASSED);
    assert_eq!(stage_row.commit_sha.as_deref(), Some("bbb"));
    assert!(stage_row.checked_at.ends_with('Z'));
    let incident = results
        .iter()
        .find(|r| r.kind == ResultKind::Incident)
        .unwrap();
    assert_eq!(incident.status, STATUS_FIXED);
    assert_eq!(incident.issue_number, Some(12));
    assert!(incident.offered_at.is_some(), "{incident:?}");

    let profile = store::public_profile(&pool, ana).await.unwrap();
    assert_eq!(profile[0].incidents_fixed, vec!["0".to_string()]);
}
