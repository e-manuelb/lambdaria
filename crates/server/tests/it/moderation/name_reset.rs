//! Resetting a display name (M9 Task 15): what everyone sees, what is stored,
//! and what happens when the player saves a name at the same moment.
//!
//! Who may do it is tested with the other decisions, in the parent module.
//! What the player does next is in `tests/it/profile.rs`.

use super::*;

use futures_util::StreamExt;
use lambdaria_shared::protocol::PlayerId;
use tokio_tungstenite::tungstenite::Message;

use crate::support::chat::Client;

/// What [`reset`] tells the player.
const TOLD: &str = "Pick another.";

/// A name as `guest.rs` makes them: an animal and a number.
fn is_neutral(name: &str) -> bool {
    name.split_once(' ').is_some_and(|(animal, number)| {
        animal.chars().all(char::is_alphabetic) && number.parse::<u32>().is_ok()
    })
}

/// The name of `account`, which was reset and not saved since.
async fn assert_reset(pool: &PgPool, account: i64) -> String {
    let (name, message) = name_and_message(pool, account).await;
    assert!(is_neutral(&name), "{name}");
    assert_eq!(message.as_deref(), Some(TOLD));
    name
}

/// Reads until the server closes; returns the code and the reason.
async fn closed(client: &mut Client) -> (u16, String) {
    let closed = async {
        loop {
            match client.next().await {
                Some(Ok(Message::Close(Some(close)))) => {
                    return (close.code.into(), close.reason.to_string());
                }
                Some(Ok(_)) => {}
                other => panic!("expected a close frame, got {other:?}"),
            }
        }
    };
    tokio::time::timeout(LIMIT, closed).await.expect("a close")
}

/// The name `player` is shown for whoever joins next.
async fn next_joined(player: &mut Player) -> (PlayerId, String) {
    let joined = async {
        loop {
            if let ServerMsg::Joined { player, .. } = next_msg(&mut player.client).await {
                return (player.id, player.name);
            }
        }
    };
    tokio::time::timeout(LIMIT, joined).await.expect("a join")
}

/// `POST /me/name`, running on its own.
fn start_save(app: &Router, who: &Who, name: &str) -> JoinHandle<StatusCode> {
    let request = Request::post("/me/name")
        .header(header::ORIGIN, CLIENT_ORIGIN)
        .header(header::COOKIE, &who.cookie)
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(json!({ "name": name }).to_string()))
        .unwrap();
    let app = app.clone();
    tokio::spawn(async move { app.oneshot(request).await.unwrap().status() })
}

/// Bia sees the new name without loading the page again, and the old one is
/// left in none of the rows a reset writes.
#[sqlx::test]
async fn reset_replaces_the_name_everywhere(pool: PgPool) {
    let c = cast(&pool).await;
    let addr = spawn_server(c.settings.clone(), Some(pool.clone())).await;
    let mut bia = join(addr, Some(&c.bia.cookie), Lang::Pt).await;
    let mut ana = join(addr, Some(&c.ana.cookie), Lang::Pt).await;
    assert_eq!(next_joined(&mut bia).await, (ana.id, "Ana".to_string()));

    let id = report(&pool, c.bia.id, c.ana.id).await;
    let uri = format!("/mod/reports/{id}/decide");
    assert_eq!(post(addr, &uri, &c.moderator, &reset()).await, 204);

    // Not 4001, after which the client stays out: any other code makes it
    // come back by itself.
    assert_eq!(
        closed(&mut ana.client).await,
        (1013, "name reset".to_string())
    );
    let ana = join(addr, Some(&c.ana.cookie), Lang::Pt).await;
    let name = assert_reset(&pool, c.ana.id).await;
    assert_eq!(next_joined(&mut bia).await, (ana.id, name.clone()));

    assert_eq!(status_of(&pool, id).await, ("acted".to_string(), true));
    let history: Vec<HistoryEntry> = read(&c.app, "/mod/history", &c.owner).await;
    let [entry] = &history[..] else {
        panic!("{history:?}");
    };
    assert_eq!(entry.action, ModAction::NameReset);
    assert_eq!((entry.report_id, &entry.sanction), (Some(id), &None));
    assert_eq!(entry.actor.as_deref(), Some("Mauro"));
    assert_eq!(entry.target.as_deref(), Some(name.as_str()));
    let detail: ReportDetail = read(&c.app, &format!("/mod/reports/{id}"), &c.moderator).await;
    assert_eq!(detail.reported.unwrap().name, name);

    let written: Value = scalar(
        &pool,
        "SELECT jsonb_build_array(
             (SELECT jsonb_agg(to_jsonb(t)) FROM accounts t),
             (SELECT jsonb_agg(to_jsonb(t)) FROM reports t),
             (SELECT jsonb_agg(to_jsonb(t)) FROM mod_actions t))",
    )
    .await;
    let written = written.to_string();
    assert!(written.contains(&format!("\"{name}\"")), "{written}");
    assert!(!written.contains("\"Ana\""), "{written}");
}

/// The wait of a new account counts from its first profile, which a reset
/// does not touch: whoever could write still can.
#[sqlx::test]
async fn reset_keeps_the_chat_wait(pool: PgPool) {
    let c = cast(&pool).await;
    let settings = Settings {
        new_account_chat_wait: Duration::from_secs(3_600),
        ..c.settings.clone()
    };
    let addr = spawn_server(settings, Some(pool.clone())).await;
    run(
        &pool,
        "UPDATE accounts SET profile_done_at = now() - interval '2 hours' WHERE id = $1",
        c.ana.id,
    )
    .await;
    let done_at = async || -> f64 {
        sqlx::query_scalar(
            "SELECT extract(epoch FROM profile_done_at)::float8 FROM accounts WHERE id = $1",
        )
        .bind(c.ana.id)
        .fetch_one(&pool)
        .await
        .unwrap()
    };
    let before = done_at().await;

    let id = report(&pool, c.bia.id, c.ana.id).await;
    assert_eq!(decide(&c.app, &c.moderator, id, &reset()).await, DONE);
    assert_eq!(done_at().await, before);
    let ana = join(addr, Some(&c.ana.cookie), Lang::Pt).await;
    assert_eq!(ana.access, ChatAccess::Open);

    let saved = me(&c.app, "POST", "/me/name", &c.ana, r#"{"name": "Anita"}"#).await;
    assert_eq!(saved["name"], "Anita");
    assert_eq!(saved["needs_profile"], false);
    assert_eq!(done_at().await, before);
}

/// A second reset, before the player answers the first: the later message is
/// the one they read.
#[sqlx::test]
async fn second_reset_replaces_the_message(pool: PgPool) {
    let c = cast(&pool).await;
    let ids = [
        report(&pool, c.bia.id, c.ana.id).await,
        report(&pool, c.bia.id, c.ana.id).await,
    ];
    let first = json!({"type": "reset_name", "message": "The first one."});
    assert_eq!(decide(&c.app, &c.moderator, ids[0], &first).await, DONE);
    assert_eq!(decide(&c.app, &c.other, ids[1], &reset()).await, DONE);
    assert_reset(&pool, c.ana.id).await;
    // And each report is decided once.
    let answer = decide(&c.app, &c.owner, ids[0], &reset()).await;
    assert_eq!(answer, refused(409, "already_decided"));
    assert_eq!(kinds(&pool).await, ["name_reset", "name_reset"]);
}

/// The history is the last thing a decision writes. When that fails, the name
/// and the report are as they were.
#[sqlx::test]
async fn reset_that_fails_stores_nothing(pool: PgPool) {
    let c = cast(&pool).await;
    let id = report(&pool, c.bia.id, c.ana.id).await;
    sqlx::query("ALTER TABLE mod_actions ADD CHECK (kind <> 'name_reset') NOT VALID")
        .execute(&pool)
        .await
        .unwrap();
    assert_eq!(decide(&c.app, &c.moderator, id, &reset()).await, FAILED);
    assert_untouched(&pool, id).await;
    assert_eq!(name_and_message(&pool, c.ana.id).await, not_reset("Ana"));
}

/// The player saves a name at the moment a moderator resets it. Each waits
/// for the account, so the later one holds, and holds whole: never a name of
/// the player's with a message that asks for another.
#[sqlx::test]
async fn reset_racing_a_save(pool: PgPool) {
    let c = cast(&pool).await;
    for save_first in [true, false] {
        let id = report(&pool, c.bia.id, c.ana.id).await;
        let mut held = pool.begin().await.unwrap();
        sqlx::query("SELECT 1 FROM accounts WHERE id = $1 FOR UPDATE")
            .bind(c.ana.id)
            .execute(&mut *held)
            .await
            .unwrap();
        // PostgreSQL gives the lock to them in the order they asked.
        let (saving, resetting) = if save_first {
            let saving = start_save(&c.app, &c.ana, "Anita");
            until_waiting(&pool, 1).await;
            (saving, start_decide(&c.app, &c.moderator, id, reset()))
        } else {
            let resetting = start_decide(&c.app, &c.moderator, id, reset());
            until_waiting(&pool, 1).await;
            (start_save(&c.app, &c.ana, "Anita"), resetting)
        };
        until_waiting(&pool, 2).await;
        held.rollback().await.unwrap();

        assert_eq!(finish(resetting).await, DONE);
        let saved = tokio::time::timeout(LIMIT, saving).await;
        assert_eq!(saved.expect("an answer").unwrap(), StatusCode::OK);
        if save_first {
            assert_reset(&pool, c.ana.id).await;
        } else {
            let stored = name_and_message(&pool, c.ana.id).await;
            assert_eq!(stored, not_reset("Anita"));
        }
    }
}

/// A reset and a ban of one report at once: one decision is stored, whole.
#[sqlx::test]
async fn reset_racing_a_ban(pool: PgPool) {
    let c = cast(&pool).await;
    let id = report(&pool, c.bia.id, c.ana.id).await;
    let mut held = pool.begin().await.unwrap();
    sqlx::query("SELECT 1 FROM accounts WHERE id = $1 FOR UPDATE")
        .bind(c.ana.id)
        .execute(&mut *held)
        .await
        .unwrap();
    let ban = start_decide(&c.app, &c.other, id, sanction("ban", "day1"));
    until_waiting(&pool, 1).await;
    let late = start_decide(&c.app, &c.moderator, id, reset());
    until_waiting(&pool, 2).await;
    held.rollback().await.unwrap();
    assert_eq!(finish(ban).await, DONE);
    assert_eq!(finish(late).await, refused(409, "already_decided"));
    assert_eq!(kinds(&pool).await, ["sanctioned"]);
    assert_eq!(name_and_message(&pool, c.ana.id).await, not_reset("Ana"));
}

/// An owner decides a held report this way too, and it stays held.
#[sqlx::test]
async fn owner_resets_from_a_held_report(pool: PgPool) {
    let c = cast(&pool).await;
    let id = report(&pool, c.bia.id, c.ana.id).await;
    run(
        &pool,
        "UPDATE reports SET category = 'child_safety' WHERE id = $1",
        id,
    )
    .await;
    let hold = format!("/mod/reports/{id}/hold");
    let answer = call(&c.app, "POST", &hold, Some(&c.owner.cookie), "").await;
    assert_eq!(answer, DONE);
    assert_eq!(decide(&c.app, &c.owner, id, &reset()).await, DONE);
    assert_reset(&pool, c.ana.id).await;
    let detail: ReportDetail = read(&c.app, &format!("/mod/reports/{id}"), &c.owner).await;
    assert_eq!((detail.held, detail.status), (true, ReportStatus::Acted));
}
