//! Reports with a copy of their context (M2 Task 12, ADR 027): stored
//! with the reported message and up to 20 messages before it from the
//! same room in the 30 minutes before it, for accounts only, at most 10
//! an hour, and deleted after 30 days. Each has the category the reporter
//! picked (M9 Task 9).
//!
//! The tests need a PostgreSQL through `DATABASE_URL`, as in
//! `tests/it/chat.rs`; each gets a fresh database with the migrations applied.

use std::time::Duration;

use axum::Router;
use axum::body::{Body, to_bytes};
use axum::http::{Request, StatusCode, header};
use futures_util::SinkExt;
use lambdaria_server::app_with;
use lambdaria_server::retention::Rule;
use lambdaria_shared::moderation::ReportCategory;
use lambdaria_shared::protocol::{
    ChatRefusal, ClientMsg, ErrorCode, Lang, MessageId, PlayerId, RoomName, ServerMsg,
};
use sqlx::PgPool;
use tokio_tungstenite::tungstenite::Message;
use tower::ServiceExt;

use crate::support::chat::{
    CLIENT_ORIGIN, Player, account, assert_nothing_from, join, next_chat, next_hidden, next_msg,
    say, send, settings, spawn_server,
};
use crate::support::locks::{is_blocked, lock_table, until_blocked};
use crate::support::moderation::purge;

/// The room's key in `messages`, as the server writes it.
fn room_key(room: &RoomName) -> String {
    format!("plaza:{}:{}", room.lang.tag(), room.n)
}

/// `player` says `text` and returns the stored message's id, skipping
/// what others said before it.
async fn speak(player: &mut Player, text: &str) -> MessageId {
    say(player, text).await;
    loop {
        match next_chat(&mut player.client).await {
            ServerMsg::Said { id, msg, .. } if id == player.id => return msg,
            ServerMsg::Said { .. } => {}
            other => panic!("expected the own Said, got {other:?}"),
        }
    }
}

/// `player` reports `id`, with no category, and returns the answer:
/// `Reported` or `ChatRefused`. Presence, movement and chat from others are skipped; a
/// `Hidden` before the answer fails the test.
async fn report(
    player: &mut Player,
    id: PlayerId,
    msg: Option<MessageId>,
    details: Option<&str>,
    also_mute: bool,
) -> ServerMsg {
    send(
        player,
        ClientMsg::Report {
            id,
            msg,
            category: None,
            details: details.map(str::to_string),
            also_mute,
        },
    )
    .await;
    answer(player).await
}

/// The answer to a report `player` has just sent.
async fn answer(player: &mut Player) -> ServerMsg {
    loop {
        match next_msg(&mut player.client).await {
            answer @ (ServerMsg::Reported | ServerMsg::ChatRefused { .. }) => return answer,
            hidden @ ServerMsg::Hidden { .. } => panic!("{hidden:?} before the answer"),
            _ => {}
        }
    }
}

const INVALID: ServerMsg = ServerMsg::ChatRefused {
    reason: ChatRefusal::Invalid,
};

/// A message stored straight in the database, `secs_ago` seconds old.
async fn insert_message(pool: &PgPool, room: &str, account: i64, text: &str, secs_ago: u64) {
    sqlx::query(
        "INSERT INTO messages (room, account_id, text, created_at)
         VALUES ($1, $2, $3, now() - make_interval(secs => $4))",
    )
    .bind(room)
    .bind(account)
    .bind(text)
    .bind(secs_ago as f64)
    .execute(pool)
    .await
    .unwrap();
}

/// One stored report, as the tests read it back.
#[derive(Debug, PartialEq, sqlx::FromRow)]
struct ReportRow {
    id: i64,
    reporter_id: i64,
    reported_id: i64,
    room: String,
    message_id: Option<i64>,
    category: Option<String>,
    details: Option<String>,
    status: String,
}

async fn reports(pool: &PgPool) -> Vec<ReportRow> {
    sqlx::query_as(
        "SELECT id, reporter_id, reported_id, room, message_id, category, details, status
         FROM reports ORDER BY id",
    )
    .fetch_all(pool)
    .await
    .unwrap()
}

/// The context copy of report `id`: `(message id, account, text)`, oldest
/// first.
async fn context(pool: &PgPool, id: i64) -> Vec<(i64, i64, String)> {
    sqlx::query_as(
        "SELECT message_id, account_id, text FROM report_messages
         WHERE report_id = $1 ORDER BY message_id",
    )
    .bind(id)
    .fetch_all(pool)
    .await
    .unwrap()
}

#[sqlx::test]
async fn report_stores_context_copy(pool: PgPool) {
    let (ana_id, ana) = account(&pool, "Ana", Lang::Pt, 0).await;
    let (bia_id, bia) = account(&pool, "Bia", Lang::Pt, 0).await;
    let addr = spawn_server(settings(), Some(pool.clone())).await;
    let mut a = join(addr, Some(&ana), Lang::Pt).await;
    let mut b = join(addr, Some(&bia), Lang::Pt).await;

    let m1 = speak(&mut b, "um").await;
    let m2 = speak(&mut a, "dois").await;
    let m3 = speak(&mut b, "três").await;

    let answer = report(&mut a, b.id, Some(m3), Some("  foi\n rude "), false).await;
    assert_eq!(answer, ServerMsg::Reported);

    let rows = reports(&pool).await;
    assert_eq!(rows.len(), 1);
    let row = &rows[0];
    assert_eq!(
        *row,
        ReportRow {
            id: row.id,
            reporter_id: ana_id,
            reported_id: bia_id,
            room: room_key(&a.room),
            message_id: Some(m3.0),
            category: None,
            // Cleaned as chat is.
            details: Some("foi rude".to_string()),
            status: "open".to_string(),
        }
    );
    assert_eq!(
        context(&pool, row.id).await,
        vec![
            (m1.0, bia_id, "um".to_string()),
            (m2.0, ana_id, "dois".to_string()),
            (m3.0, bia_id, "três".to_string()),
        ]
    );

    // A copy: the purge of the messages leaves it whole.
    sqlx::query("DELETE FROM messages")
        .execute(&pool)
        .await
        .unwrap();
    assert_eq!(context(&pool, row.id).await.len(), 3);

    // Without a message and without details: the room's recent lines.
    assert_eq!(
        report(&mut a, b.id, None, None, false).await,
        ServerMsg::Reported
    );
    let rows = reports(&pool).await;
    assert_eq!(rows[1].message_id, None);
    assert_eq!(rows[1].details, None);
    // Blank details are no details.
    assert_eq!(
        report(&mut a, b.id, None, Some(" \n "), false).await,
        ServerMsg::Reported
    );
    assert_eq!(reports(&pool).await[2].details, None);
    // Filtered words are masked, as in chat.
    assert_eq!(
        report(&mut a, b.id, None, Some("me chamou de idiota"), false).await,
        ServerMsg::Reported
    );
    assert_eq!(
        reports(&pool).await[3].details.as_deref(),
        Some("me chamou de ••••••")
    );
    // Without `also_mute`, nothing is muted.
    assert!(mutes(&pool).await.is_empty());
}

/// The server's half of the promise the dialog makes (the client's half is
/// the test of the same name in `ui/report.rs`): about a message, "this
/// message and the ones before it"; about a player, "the latest messages of
/// the room", what came after that message included.
#[sqlx::test]
async fn note_matches_what_is_copied(pool: PgPool) {
    let (_, ana) = account(&pool, "Ana", Lang::Pt, 0).await;
    let (_, bia) = account(&pool, "Bia", Lang::Pt, 0).await;
    let addr = spawn_server(settings(), Some(pool.clone())).await;
    let mut a = join(addr, Some(&ana), Lang::Pt).await;
    let mut b = join(addr, Some(&bia), Lang::Pt).await;
    speak(&mut a, "antes").await;
    let reported = speak(&mut b, "aquela").await;
    speak(&mut a, "depois").await;

    for (msg, copied) in [
        (Some(reported), &["antes", "aquela"][..]),
        (None, &["antes", "aquela", "depois"]),
    ] {
        assert_eq!(
            report(&mut a, b.id, msg, None, false).await,
            ServerMsg::Reported
        );
        let id = reports(&pool).await.last().unwrap().id;
        let lines = context(&pool, id).await;
        let texts: Vec<&str> = lines.iter().map(|(_, _, text)| text.as_str()).collect();
        assert_eq!(texts, copied, "{msg:?}");
    }
}

/// Every category, and none, from the message to the reporter's export.
#[sqlx::test]
async fn category_is_stored_and_exported(pool: PgPool) {
    let (_, ana) = account(&pool, "Ana", Lang::Pt, 0).await;
    let (_, bia) = account(&pool, "Bia", Lang::Pt, 0).await;
    let addr = spawn_server(settings(), Some(pool.clone())).await;
    let mut a = join(addr, Some(&ana), Lang::Pt).await;
    let b = join(addr, Some(&bia), Lang::Pt).await;

    // Book ch. 13 (iterators): `chain` puts the case without a category
    // after the eight with one.
    let picked: Vec<Option<ReportCategory>> = ReportCategory::ALL
        .into_iter()
        .map(Some)
        .chain([None])
        .collect();
    for category in &picked {
        let report = ClientMsg::Report {
            id: b.id,
            msg: None,
            category: *category,
            details: None,
            also_mute: false,
        };
        send(&mut a, report).await;
        assert_eq!(answer(&mut a).await, ServerMsg::Reported, "{category:?}");
    }
    let ids: Vec<Option<&str>> = picked.iter().map(|c| c.map(ReportCategory::id)).collect();
    let rows = reports(&pool).await;
    let stored: Vec<Option<&str>> = rows.iter().map(|row| row.category.as_deref()).collect();
    assert_eq!(stored, ids);

    let app = app_with(settings(), Some(pool.clone()));
    let export = export(&app, &ana).await;
    let filed = export["reports_filed"].as_array().unwrap();
    let exported: Vec<&serde_json::Value> = filed.iter().map(|row| &row["category"]).collect();
    assert_eq!(serde_json::json!(exported), serde_json::json!(ids));
    // The key is there even without a category, as `message_id` is.
    assert!(filed[8].as_object().unwrap().contains_key("category"));

    // The reported player learns nothing of it.
    let theirs = self::export(&app, &bia).await.to_string();
    assert!(!theirs.contains("category"), "{theirs}");
}

/// What `GET /me/export` gives the account signed in with `cookie`.
async fn export(app: &Router, cookie: &str) -> serde_json::Value {
    let request = Request::get("/me/export")
        .header(header::COOKIE, cookie)
        .header(header::ORIGIN, CLIENT_ORIGIN)
        .body(Body::empty())
        .unwrap();
    let response = app.clone().oneshot(request).await.unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    serde_json::from_slice(&body).unwrap()
}

/// The text an older tab sends, and one with a category that does not
/// exist: the first is stored, the second refused with the connection kept.
#[sqlx::test]
async fn unknown_category_is_a_bad_message(pool: PgPool) {
    let (_, ana) = account(&pool, "Ana", Lang::Pt, 0).await;
    let (_, bia) = account(&pool, "Bia", Lang::Pt, 0).await;
    let addr = spawn_server(settings(), Some(pool.clone())).await;
    let mut a = join(addr, Some(&ana), Lang::Pt).await;
    let b = join(addr, Some(&bia), Lang::Pt).await;
    let text = |category: &str| {
        format!(
            r#"{{"v":2,"msg":{{"type":"report","id":{},"msg":null,{category}"details":null,"also_mute":false}}}}"#,
            b.id.0
        )
    };

    let unknown = text(r#""category":"rude","#);
    a.client.send(Message::text(unknown)).await.unwrap();
    loop {
        match next_msg(&mut a.client).await {
            ServerMsg::Error { code, .. } => {
                assert_eq!(code, ErrorCode::BadMessage);
                break;
            }
            msg @ (ServerMsg::Reported | ServerMsg::ChatRefused { .. }) => panic!("{msg:?}"),
            _ => {}
        }
    }
    assert!(reports(&pool).await.is_empty());

    a.client.send(Message::text(text(""))).await.unwrap();
    assert_eq!(answer(&mut a).await, ServerMsg::Reported);
    let rows = reports(&pool).await;
    assert_eq!((rows.len(), rows[0].category.as_deref()), (1, None));
}

#[sqlx::test]
async fn context_is_same_room_only(pool: PgPool) {
    let (ana_id, ana) = account(&pool, "Ana", Lang::Pt, 0).await;
    let (bia_id, bia) = account(&pool, "Bia", Lang::Pt, 0).await;
    let (_, caio) = account(&pool, "Caio", Lang::En, 0).await;
    let addr = spawn_server(settings(), Some(pool.clone())).await;
    let mut a = join(addr, Some(&ana), Lang::Pt).await;
    let mut b = join(addr, Some(&bia), Lang::Pt).await;
    // Caio is in the English plaza: another room.
    let mut c = join(addr, Some(&caio), Lang::En).await;
    assert_ne!(room_key(&c.room), room_key(&a.room));

    let m1 = speak(&mut a, "antes").await;
    speak(&mut c, "elsewhere").await;
    // A line of the Portuguese study room, stored at the same time.
    insert_message(&pool, "study:pt:1", bia_id, "no estudo", 0).await;
    let m2 = speak(&mut b, "aqui").await;

    assert_eq!(
        report(&mut a, b.id, Some(m2), None, false).await,
        ServerMsg::Reported
    );
    let id = reports(&pool).await[0].id;
    assert_eq!(
        context(&pool, id).await,
        vec![
            (m1.0, ana_id, "antes".to_string()),
            (m2.0, bia_id, "aqui".to_string()),
        ]
    );
}

/// The same as above for a report with no message (`msg: None`): the
/// copy takes the room's latest lines through another query, which must
/// filter by room too.
#[sqlx::test]
async fn report_without_message_copies_own_room_only(pool: PgPool) {
    let (ana_id, ana) = account(&pool, "Ana", Lang::Pt, 0).await;
    let (bia_id, bia) = account(&pool, "Bia", Lang::Pt, 0).await;
    let (_, caio) = account(&pool, "Caio", Lang::En, 0).await;
    let addr = spawn_server(settings(), Some(pool.clone())).await;
    let mut a = join(addr, Some(&ana), Lang::Pt).await;
    let mut b = join(addr, Some(&bia), Lang::Pt).await;
    // Caio is in the English plaza: another room.
    let mut c = join(addr, Some(&caio), Lang::En).await;

    let m1 = speak(&mut a, "antes").await;
    speak(&mut c, "elsewhere").await;
    // Lines of the Portuguese study room and of another Portuguese plaza,
    // stored at the same time, and newer than every line of A's room.
    let m2 = speak(&mut b, "aqui").await;
    insert_message(&pool, "study:pt:1", bia_id, "no estudo", 0).await;
    insert_message(&pool, "plaza:pt:2", bia_id, "na praça 2", 0).await;

    assert_eq!(
        report(&mut a, b.id, None, None, false).await,
        ServerMsg::Reported
    );
    let row = &reports(&pool).await[0];
    assert_eq!(row.message_id, None);
    assert_eq!(
        context(&pool, row.id).await,
        vec![
            (m1.0, ana_id, "antes".to_string()),
            (m2.0, bia_id, "aqui".to_string()),
        ]
    );
}

#[sqlx::test]
async fn context_capped_at_20_and_30_minutes(pool: PgPool) {
    let (ana_id, ana) = account(&pool, "Ana", Lang::Pt, 0).await;
    let (_, bia) = account(&pool, "Bia", Lang::Pt, 0).await;
    let addr = spawn_server(settings(), Some(pool.clone())).await;
    let mut a = join(addr, Some(&ana), Lang::Pt).await;
    let mut b = join(addr, Some(&bia), Lang::Pt).await;
    let room = room_key(&a.room);

    // 31 minutes before the reported message: out of the window.
    insert_message(&pool, &room, ana_id, "velha", 31 * 60).await;
    // 29 minutes before: in.
    for i in 0..3 {
        insert_message(&pool, &room, ana_id, &format!("recente {i}"), 29 * 60).await;
    }
    let first = speak(&mut b, "primeira").await;
    assert_eq!(
        report(&mut a, b.id, Some(first), None, false).await,
        ServerMsg::Reported
    );
    let lines = context(&pool, reports(&pool).await[0].id).await;
    let texts: Vec<&str> = lines.iter().map(|(_, _, text)| text.as_str()).collect();
    assert_eq!(texts, ["recente 0", "recente 1", "recente 2", "primeira"]);

    // 25 more lines: only the last 20 before the message are copied.
    for i in 0..25 {
        insert_message(&pool, &room, ana_id, &format!("linha {i}"), 60).await;
    }
    let second = speak(&mut b, "segunda").await;
    assert_eq!(
        report(&mut a, b.id, Some(second), None, false).await,
        ServerMsg::Reported
    );
    let lines = context(&pool, reports(&pool).await[1].id).await;
    assert_eq!(lines.len(), 21, "the message and 20 before it");
    assert_eq!(lines[0].2, "linha 5");
    assert_eq!(lines[19].2, "linha 24");
    assert_eq!(lines[20], (second.0, lines[20].1, "segunda".to_string()));

    // Without a message: the room's 20 latest lines of the last 30
    // minutes.
    assert_eq!(
        report(&mut a, b.id, None, None, false).await,
        ServerMsg::Reported
    );
    let lines = context(&pool, reports(&pool).await[2].id).await;
    assert_eq!(lines.len(), 20);
    assert_eq!(lines[19].2, "segunda");
    assert_eq!(lines[0].2, "linha 6");
}

#[sqlx::test]
async fn report_with_foreign_message_is_refused(pool: PgPool) {
    let (_, ana) = account(&pool, "Ana", Lang::Pt, 0).await;
    let (bia_id, bia) = account(&pool, "Bia", Lang::Pt, 0).await;
    let (_, caio) = account(&pool, "Caio", Lang::Pt, 0).await;
    let addr = spawn_server(settings(), Some(pool.clone())).await;
    let mut a = join(addr, Some(&ana), Lang::Pt).await;
    let b = join(addr, Some(&bia), Lang::Pt).await;
    let mut c = join(addr, Some(&caio), Lang::Pt).await;

    // Caio's message, reported as Bia's.
    let theirs = speak(&mut c, "não fui eu").await;
    assert_eq!(
        report(&mut a, b.id, Some(theirs), None, false).await,
        INVALID
    );
    // Bia's message, but from another room.
    insert_message(&pool, "plaza:en:1", bia_id, "elsewhere", 0).await;
    let (elsewhere,): (i64,) = sqlx::query_as("SELECT max(id) FROM messages")
        .fetch_one(&pool)
        .await
        .unwrap();
    let elsewhere = MessageId(elsewhere);
    assert_eq!(
        report(&mut a, b.id, Some(elsewhere), None, false).await,
        INVALID
    );
    // A message that does not exist.
    assert_eq!(
        report(&mut a, b.id, Some(MessageId(999_999)), None, false).await,
        INVALID
    );
    // Oneself, and details over 300 characters.
    let me = a.id;
    assert_eq!(report(&mut a, me, None, None, false).await, INVALID);
    let long = "x".repeat(301);
    assert_eq!(
        report(&mut a, b.id, None, Some(&long), false).await,
        INVALID
    );
    assert!(reports(&pool).await.is_empty());
}

#[sqlx::test]
async fn guest_report_is_refused(pool: PgPool) {
    let (_, ana) = account(&pool, "Ana", Lang::Pt, 0).await;
    let (_, bia) = account(&pool, "Bia", Lang::Pt, 0).await;
    let addr = spawn_server(settings(), Some(pool.clone())).await;
    let mut a = join(addr, Some(&ana), Lang::Pt).await;
    let mut b = join(addr, Some(&bia), Lang::Pt).await;
    let mut guest = join(addr, None, Lang::Pt).await;
    let msg = speak(&mut b, "oi").await;

    // A guest has no account to report from...
    assert_eq!(
        report(&mut guest, b.id, Some(msg), Some("rude"), true).await,
        ServerMsg::ChatRefused {
            reason: ChatRefusal::Guest
        }
    );
    // ...and a guest cannot be reported, having written nothing.
    assert_eq!(report(&mut a, guest.id, None, None, true).await, INVALID);
    assert!(reports(&pool).await.is_empty());
    assert!(mutes(&pool).await.is_empty());
    // No mute either: nobody gets a new hidden list.
    assert_nothing_from(&mut a, guest.id).await;
    assert_nothing_from(&mut guest, b.id).await;
}

/// `(muter, muted)` rows of `mutes`.
async fn mutes(pool: &PgPool) -> Vec<(i64, i64)> {
    sqlx::query_as("SELECT muter_id, muted_id FROM mutes ORDER BY 1, 2")
        .fetch_all(pool)
        .await
        .unwrap()
}

#[sqlx::test]
async fn also_mute_mutes(pool: PgPool) {
    let (ana_id, ana) = account(&pool, "Ana", Lang::Pt, 0).await;
    let (bia_id, bia) = account(&pool, "Bia", Lang::Pt, 0).await;
    let addr = spawn_server(settings(), Some(pool.clone())).await;
    let mut a = join(addr, Some(&ana), Lang::Pt).await;
    let mut b = join(addr, Some(&bia), Lang::Pt).await;
    let msg = speak(&mut b, "chato").await;

    assert_eq!(
        report(&mut a, b.id, Some(msg), None, true).await,
        ServerMsg::Reported
    );
    // As a mute from Task 11: stored, and A's list updates.
    assert_eq!(next_hidden(&mut a.client).await, vec![b.id]);
    assert_eq!(mutes(&pool).await, vec![(ana_id, bia_id)]);
    speak(&mut b, "ainda chato").await;
    assert_nothing_from(&mut a, b.id).await;
    // A's next connection (here a laptop taking the place of the first,
    // ADR 039) starts with the stored mute.
    let mut laptop = join(addr, Some(&ana), Lang::Pt).await;
    assert_eq!(laptop.hidden, vec![b.id]);
    speak(&mut b, "ainda chato").await;
    assert_nothing_from(&mut laptop, b.id).await;
}

/// The answer comes when the report is stored, and does not wait for the
/// mute: the player's report window has its own time limit. The hidden list
/// still comes after the answer.
#[sqlx::test]
async fn answered_before_the_mute(pool: PgPool) {
    let (ana_id, ana) = account(&pool, "Ana", Lang::Pt, 0).await;
    let (bia_id, bia) = account(&pool, "Bia", Lang::Pt, 0).await;
    let addr = spawn_server(settings(), Some(pool.clone())).await;
    let mut a = join(addr, Some(&ana), Lang::Pt).await;
    let b = join(addr, Some(&bia), Lang::Pt).await;

    let held = lock_table(&pool, "mutes").await;
    // `report` fails if a `Hidden` comes before the answer.
    assert_eq!(
        report(&mut a, b.id, None, None, true).await,
        ServerMsg::Reported
    );
    assert_eq!(reports(&pool).await.len(), 1);
    // After the answer the mute is still to come: had it been given up
    // before, only the list would be read here, never written.
    until_blocked(&pool, "INSERT INTO mutes").await;

    // The lock ends in time, so the mute is stored.
    held.rollback().await.unwrap();
    assert_eq!(next_hidden(&mut a.client).await, vec![b.id]);
    assert_eq!(mutes(&pool).await, vec![(ana_id, bia_id)]);
}

/// The ping the tests below send right behind a report, as the client does.
const NONCE: u32 = 7;

/// Reports `id`, with "also mute", and sends a ping at once, before reading
/// any answer.
async fn report_and_ping(player: &mut Player, id: PlayerId) {
    let report = ClientMsg::Report {
        id,
        msg: None,
        category: None,
        details: None,
        also_mute: true,
    };
    send(player, report).await;
    send(player, ClientMsg::Ping { nonce: NONCE }).await;
}

/// The answers to reports that come before the `Pong` of [`NONCE`].
async fn answers_before_pong(player: &mut Player) -> Vec<ServerMsg> {
    let mut answers = Vec::new();
    loop {
        match next_msg(&mut player.client).await {
            ServerMsg::Pong { nonce: NONCE } => return answers,
            msg @ (ServerMsg::Reported | ServerMsg::ChatRefused { .. }) => answers.push(msg),
            _ => {}
        }
    }
}

/// The client takes the `Pong` of a ping sent behind a report as "no answer
/// to that report comes any more" (`safety.rs` there), so the server must
/// finish the report before it reads the ping.
#[sqlx::test]
async fn a_ping_behind_a_report_is_answered_after_it(pool: PgPool) {
    let (_, ana) = account(&pool, "Ana", Lang::Pt, 0).await;
    let (_, bia) = account(&pool, "Bia", Lang::Pt, 0).await;
    let addr = spawn_server(settings(), Some(pool.clone())).await;
    let mut a = join(addr, Some(&ana), Lang::Pt).await;
    let b = join(addr, Some(&bia), Lang::Pt).await;

    report_and_ping(&mut a, b.id).await;
    assert_eq!(answers_before_pong(&mut a).await, [ServerMsg::Reported]);
    // Refused: a player cannot report themselves.
    let own = a.id;
    report_and_ping(&mut a, own).await;
    assert_eq!(answers_before_pong(&mut a).await, [INVALID]);
}

/// The same while the mute waits for the database: the answer does not wait
/// for it, but the ping does.
#[sqlx::test]
async fn a_ping_behind_a_report_waits_for_its_mute(pool: PgPool) {
    let (ana_id, ana) = account(&pool, "Ana", Lang::Pt, 0).await;
    let (bia_id, bia) = account(&pool, "Bia", Lang::Pt, 0).await;
    let addr = spawn_server(settings(), Some(pool.clone())).await;
    let mut a = join(addr, Some(&ana), Lang::Pt).await;
    let b = join(addr, Some(&bia), Lang::Pt).await;

    let held = lock_table(&pool, "mutes").await;
    report_and_ping(&mut a, b.id).await;
    assert_eq!(answer(&mut a).await, ServerMsg::Reported);
    until_blocked(&pool, "INSERT INTO mutes").await;
    // Long enough for a `Pong` that does not wait, and well under the time
    // the mute has: once that is over, the server may end the connection.
    let early = tokio::time::timeout(Duration::from_millis(200), answers_before_pong(&mut a));
    assert!(early.await.is_err(), "Pong before the mute ended");

    held.rollback().await.unwrap();
    assert_eq!(answers_before_pong(&mut a).await, []);
    assert_eq!(mutes(&pool).await, vec![(ana_id, bia_id)]);
}

/// A report the database cannot store has no answer: the `Pong` is what
/// tells the client so, and it comes once the report gave up.
#[sqlx::test]
async fn a_ping_behind_a_report_not_stored_is_answered_alone(pool: PgPool) {
    let (_, ana) = account(&pool, "Ana", Lang::Pt, 0).await;
    let (_, bia) = account(&pool, "Bia", Lang::Pt, 0).await;
    let addr = spawn_server(settings(), Some(pool.clone())).await;
    let mut a = join(addr, Some(&ana), Lang::Pt).await;
    let b = join(addr, Some(&bia), Lang::Pt).await;

    // The report's first look at the table: how many there were in the hour.
    const REPORT: &str = "SELECT count(*)";
    let held = lock_table(&pool, "reports").await;
    report_and_ping(&mut a, b.id).await;
    until_blocked(&pool, REPORT).await;
    assert_eq!(answers_before_pong(&mut a).await, []);
    assert!(
        !is_blocked(&pool, REPORT).await,
        "Pong before the report ended"
    );
    held.rollback().await.unwrap();
    assert_eq!(reports(&pool).await, []);
}

#[sqlx::test]
async fn report_limit_per_hour(pool: PgPool) {
    let (ana_id, ana) = account(&pool, "Ana", Lang::Pt, 0).await;
    let (bia_id, bia) = account(&pool, "Bia", Lang::Pt, 0).await;
    let addr = spawn_server(settings(), Some(pool.clone())).await;
    // Ten reports in the last hour, stored before this connection, so the
    // count survives reconnects; one older that no longer counts.
    for minutes_ago in [70, 30, 30, 30, 30, 30, 30, 30, 30, 30, 20] {
        sqlx::query(
            "INSERT INTO reports (reporter_id, reported_id, room, created_at)
             VALUES ($1, $2, 'plaza:pt:1', now() - make_interval(mins => $3))",
        )
        .bind(ana_id)
        .bind(bia_id)
        .bind(minutes_ago)
        .execute(&pool)
        .await
        .unwrap();
    }
    let mut a = join(addr, Some(&ana), Lang::Pt).await;
    let b = join(addr, Some(&bia), Lang::Pt).await;

    // The 11th in an hour is refused, saying when the oldest one counted
    // (30 minutes ago) leaves the hour.
    match report(&mut a, b.id, None, None, true).await {
        ServerMsg::ChatRefused {
            reason: ChatRefusal::SlowDown { retry_after_secs },
        } => assert!(
            (1_790..=1_800).contains(&retry_after_secs),
            "{retry_after_secs}"
        ),
        other => panic!("expected SlowDown, got {other:?}"),
    }
    assert_eq!(reports(&pool).await.len(), 11);
    // A refused report does not mute.
    assert!(mutes(&pool).await.is_empty());

    // An hour later (backdated), one more goes through.
    sqlx::query("UPDATE reports SET created_at = created_at - interval '31 minutes'")
        .execute(&pool)
        .await
        .unwrap();
    assert_eq!(
        report(&mut a, b.id, None, None, false).await,
        ServerMsg::Reported
    );
    assert_eq!(reports(&pool).await.len(), 12);
}

#[sqlx::test]
async fn old_report_goes_with_its_copy(pool: PgPool) {
    let (ana_id, _) = account(&pool, "Ana", Lang::Pt, 0).await;
    let (bia_id, _) = account(&pool, "Bia", Lang::Pt, 0).await;
    for days in [91, 89] {
        let (id,): (i64,) = sqlx::query_as(
            "INSERT INTO reports (reporter_id, reported_id, room, created_at)
             VALUES ($1, $2, 'plaza:pt:1', now() - make_interval(days => $3))
             RETURNING id",
        )
        .bind(ana_id)
        .bind(bia_id)
        .bind(days)
        .fetch_one(&pool)
        .await
        .unwrap();
        sqlx::query(
            "INSERT INTO report_messages (report_id, message_id, account_id, text, sent_at)
             VALUES ($1, 1, $2, 'copy', now())",
        )
        .bind(id)
        .bind(bia_id)
        .execute(&pool)
        .await
        .unwrap();
    }

    assert_eq!(purge(&pool, Rule::Reports).await, 1);
    assert_eq!(reports(&pool).await.len(), 1);
    let (copies,): (i64,) = sqlx::query_as("SELECT count(*) FROM report_messages")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(copies, 1);
}
