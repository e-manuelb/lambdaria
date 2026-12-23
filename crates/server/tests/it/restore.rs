//! The list of deleted accounts, and replaying it after a backup was
//! restored (M9 Task 18, ADR 048). A restored database is one where the
//! accounts are back and the list is not: the tests write that by hand. The
//! real dump and restore are in the steps of docs/deploy.md.

use axum::Router;
use axum::body::Body;
use axum::http::{Request, StatusCode, header};
use lambdaria_server::app_with;
use lambdaria_server::restore::{ReplayError, Replayed, replay_deletions};
use lambdaria_shared::moderation::SanctionLength;
use lambdaria_shared::protocol::Lang;
use sqlx::PgPool;
use tower::ServiceExt;

use crate::support::chat::{CLIENT_ORIGIN, account, settings};
use crate::support::moderation::{ban, mark_of, marks, report};

async fn delete(app: &Router, cookie: &str) -> StatusCode {
    let request = Request::builder()
        .method("POST")
        .uri("/me/delete")
        .header(header::ORIGIN, CLIENT_ORIGIN)
        .header(header::COOKIE, cookie)
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(r#"{"confirm": true}"#))
        .unwrap();
    app.clone().oneshot(request).await.unwrap().status()
}

async fn accounts(pool: &PgPool) -> Vec<i64> {
    sqlx::query_scalar("SELECT id FROM accounts ORDER BY id")
        .fetch_all(pool)
        .await
        .unwrap()
}

/// The list, as docs/deploy.md writes it to a file.
async fn list(pool: &PgPool) -> Vec<String> {
    sqlx::query_scalar(
        "SELECT concat_ws(',', account_id, deleted_at) FROM account_deletions ORDER BY account_id",
    )
    .fetch_all(pool)
    .await
    .unwrap()
}

/// `age` ago, as the database writes a date.
async fn ago(pool: &PgPool, age: &str) -> String {
    sqlx::query_scalar("SELECT (now() - $1::interval)::text")
        .bind(age)
        .fetch_one(pool)
        .await
        .unwrap()
}

/// An account made `age` ago.
async fn player(pool: &PgPool, name: &str, age: &str) -> i64 {
    let (id, _) = account(pool, name, Lang::Pt, 0).await;
    sqlx::query("UPDATE accounts SET created_at = now() - $2::interval WHERE id = $1")
        .bind(id)
        .bind(age)
        .execute(pool)
        .await
        .unwrap();
    id
}

fn replayed(listed: usize, deleted: usize) -> Replayed {
    Replayed { listed, deleted }
}

#[sqlx::test]
async fn deletion_is_listed_by_number_only(pool: PgPool) {
    let (ana, cookie) = account(&pool, "Ana", Lang::Pt, 0).await;
    account(&pool, "Bia", Lang::Pt, 0).await;
    let app = app_with(settings(), Some(pool.clone()));

    // In the same transaction: what cannot be listed is not deleted.
    let rename = async |sql: &'static str| sqlx::query(sql).execute(&pool).await.unwrap();
    rename("ALTER TABLE account_deletions RENAME TO elsewhere").await;
    let failed = delete(&app, &cookie).await;
    assert_eq!(failed, StatusCode::INTERNAL_SERVER_ERROR);
    assert_eq!(accounts(&pool).await.len(), 2);
    rename("ALTER TABLE elsewhere RENAME TO account_deletions").await;

    assert_eq!(delete(&app, &cookie).await, StatusCode::NO_CONTENT);
    let columns: Vec<String> = sqlx::query_scalar(
        "SELECT column_name::text FROM information_schema.columns
         WHERE table_name = 'account_deletions' ORDER BY ordinal_position",
    )
    .fetch_all(&pool)
    .await
    .unwrap();
    assert_eq!(columns, ["account_id", "deleted_at"]);
    let rows: Vec<(i64, bool)> = sqlx::query_as(
        "SELECT account_id, deleted_at BETWEEN now() - interval '1 minute' AND now()
         FROM account_deletions",
    )
    .fetch_all(&pool)
    .await
    .unwrap();
    assert_eq!(rows, [(ana, true)]);
}

/// One account is back, one is not there, and Caio was never deleted.
#[sqlx::test]
async fn replaying_deletions_twice_is_harmless(pool: PgPool) {
    let ana = player(&pool, "Ana", "9 days").await;
    let caio = player(&pool, "Caio", "9 days").await;
    let absent = caio + 50;
    let lines = [
        format!("{ana},{}", ago(&pool, "2 days").await),
        format!("{absent},{}", ago(&pool, "3 days").await),
    ];
    let file = lines.join("\n") + "\n";
    let first = replay_deletions(&pool, &file).await.unwrap();
    assert_eq!(first, replayed(2, 1));
    assert_eq!(accounts(&pool).await, [caio]);
    // Kept here too, with the dates of the deletions themselves.
    assert_eq!(list(&pool).await, lines);

    let second = replay_deletions(&pool, &file).await.unwrap();
    assert_eq!(second, replayed(2, 0));
    assert_eq!(accounts(&pool).await, [caio]);
    assert_eq!(list(&pool).await, lines);
    // The database that had nothing to list.
    assert_eq!(replay_deletions(&pool, "").await.unwrap(), replayed(0, 0));
}

/// A restored database gives old numbers out again. Whoever got a listed one
/// since then stays, and nobody else gets one.
#[sqlx::test]
async fn replay_spares_whoever_came_later(pool: PgPool) {
    let new = player(&pool, "Duda", "1 day").await;
    let listed = [
        format!("{new},{}", ago(&pool, "1 day 1 second").await),
        format!("{},{}", new + 7, ago(&pool, "2 days").await),
    ];
    let done = replay_deletions(&pool, &listed.join("\n")).await.unwrap();
    assert_eq!(done, replayed(2, 0));
    assert_eq!(accounts(&pool).await, [new]);
    let (next, _) = account(&pool, "Eva", Lang::Pt, 0).await;
    assert_eq!(next, new + 8);
    // A list of older numbers does not move the next one back.
    replay_deletions(&pool, &listed[0]).await.unwrap();
    let (next, _) = account(&pool, "Fabio", Lang::Pt, 0).await;
    assert_eq!(next, new + 9);

    // Duda leaves too: one line, with the later date, covers both.
    let later = format!("{new},{}", ago(&pool, "1 hour").await);
    let done = replay_deletions(&pool, &later).await.unwrap();
    assert_eq!(done, replayed(1, 1));
    assert_eq!(list(&pool).await[0], later);
    replay_deletions(&pool, &listed[0]).await.unwrap();
    assert_eq!(list(&pool).await[0], later, "the older date does not win");
}

/// The same deletion as the player's own: the ban leaves its mark, and the
/// reports go or lose the link.
#[sqlx::test]
async fn replay_deletes_as_the_player_did(pool: PgPool) {
    let ana = player(&pool, "Ana", "9 days").await;
    let bia = player(&pool, "Bia", "9 days").await;
    let github: i64 = sqlx::query_scalar(
        "SELECT provider_user_id::bigint FROM auth_identities WHERE account_id = $1",
    )
    .bind(ana)
    .fetch_one(&pool)
    .await
    .unwrap();
    let banned = ban(&pool, ana, SanctionLength::Days7).await;
    report(&pool, ana, bia).await;
    let about = report(&pool, bia, ana).await;
    let line = format!("{ana},{}", ago(&pool, "1 day").await);
    assert_eq!(
        replay_deletions(&pool, &line).await.unwrap(),
        replayed(1, 1)
    );
    let mark = mark_of(&pool, "ban_marks", github).await;
    assert_eq!(marks(&pool).await, [(banned, mark)]);
    let left: Vec<(i64, Option<i64>)> = sqlx::query_as("SELECT id, reported_id FROM reports")
        .fetch_all(&pool)
        .await
        .unwrap();
    assert_eq!(left, [(about, None)]);
}

#[sqlx::test]
async fn wrong_list_changes_nothing(pool: PgPool) {
    let ana = player(&pool, "Ana", "9 days").await;
    let good = format!("{ana},{}", ago(&pool, "1 day").await);
    for wrong in [
        "account_id,deleted_at",
        "12",
        "x,2026-12-01 10:00:00+00",
        "-3,2026-12-01 10:00:00+00",
        "12,",
        "12,now",
        "12,infinity",
    ] {
        let error = replay_deletions(&pool, &format!("{good}\n{wrong}")).await;
        assert!(matches!(error, Err(ReplayError::BadLine(2))), "{wrong}");
    }
    let tomorrow = format!("12,{}", ago(&pool, "-1 day").await);
    for wrong in ["12,2026-13-45", "12,1; DROP TABLE accounts", &tomorrow] {
        let error = replay_deletions(&pool, &format!("{good}\n{wrong}")).await;
        assert!(matches!(error, Err(ReplayError::BadDate)), "{wrong}");
    }
    assert_eq!(accounts(&pool).await, [ana]);
    assert_eq!(list(&pool).await, [""; 0]);
}

/// The second of three deletions fails: the first is done, the message says
/// how far it got, and a second run does the rest.
#[sqlx::test]
async fn stopped_replay_can_run_again(pool: PgPool) {
    let mut file = String::new();
    for name in ["Ana", "Bia", "Caio"] {
        let id = player(&pool, name, "9 days").await;
        file += &format!("{id},{}\n", ago(&pool, "1 day").await);
    }
    sqlx::raw_sql(
        "CREATE FUNCTION refuse() RETURNS trigger LANGUAGE plpgsql AS
         $$ BEGIN RAISE EXCEPTION 'not now'; END $$;
         CREATE TRIGGER refuse BEFORE DELETE ON accounts FOR EACH ROW
         WHEN (OLD.display_name = 'Bia') EXECUTE FUNCTION refuse();",
    )
    .execute(&pool)
    .await
    .unwrap();
    let error = replay_deletions(&pool, &file).await.unwrap_err();
    assert_eq!(
        error.to_string(),
        "stopped after 1 of 3 listed deletions; run it again with the same list"
    );
    assert_eq!(accounts(&pool).await.len(), 2);
    assert_eq!(list(&pool).await.len(), 3, "the list is stored first");

    sqlx::query("DROP TRIGGER refuse ON accounts")
        .execute(&pool)
        .await
        .unwrap();
    assert_eq!(
        replay_deletions(&pool, &file).await.unwrap(),
        replayed(3, 2)
    );
    assert_eq!(accounts(&pool).await, [0; 0]);
}
