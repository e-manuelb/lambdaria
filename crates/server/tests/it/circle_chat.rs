//! The lesson chat (M7 Task 6) over real sockets: who may write, who reads,
//! what is stored and what can be reported. The lessons are synthetic ones
//! of the Java, Go and Rust tracks.
//!
//! The tests need a PostgreSQL through `DATABASE_URL`, as in
//! `tests/it/chat.rs`.

use std::net::SocketAddr;
use std::time::Duration;

use axum::body::{Body, to_bytes};
use axum::http::{Request, StatusCode, header};
use futures_util::SinkExt;
use lambdaria_server::{Settings, app_with};
use lambdaria_shared::moderation::SanctionLength;
use lambdaria_shared::protocol::{
    ChatRefusal, ClientMsg, Lang, MessageId, PlayerId, ServerMsg, encode,
};
use sqlx::PgPool;
use tokio_tungstenite::tungstenite::Message;
use tower::ServiceExt;

use crate::circle::{ask, circle_msg, expect_joined, expect_left};
use crate::support::chat::{
    CLIENT_ORIGIN, Player, account, assert_no_chat_pending, join, next_chat, next_msg,
    say_and_read, send, stored,
};
use crate::support::moderation::mute;
use crate::support::study::{spawn_study_server, study_settings};
use crate::support::world::{GO_MASTER, JVM_MASTER, RUST_MASTER, lesson_catalog};

async fn server(pool: &PgPool, settings: Settings) -> SocketAddr {
    let catalog = lesson_catalog(pool).await;
    spawn_study_server(settings, Some(pool.clone()), Some(catalog)).await
}

/// One player in each plaza, so only the circle brings two together.
fn apart() -> Settings {
    Settings {
        plaza_cap: 1,
        ..study_settings()
    }
}

/// Joins the circle of `master` and returns its number.
async fn enter(player: &mut Player, master: &str) -> u32 {
    ask(player, master, Some(1)).await;
    loop {
        // What tells of others may still be on its way from before.
        if let ServerMsg::Circle { n, .. } = circle_msg(player).await {
            return n;
        }
    }
}

async fn say_lesson(player: &mut Player, text: &str) {
    let text = text.to_string();
    send(player, ClientMsg::SayInCircle { text }).await;
}

/// The next lesson line or refusal.
async fn next_line(player: &mut Player) -> ServerMsg {
    loop {
        let msg = next_msg(&mut player.client).await;
        if matches!(
            msg,
            ServerMsg::CircleSaid { .. } | ServerMsg::ChatRefused { .. }
        ) {
            return msg;
        }
    }
}

/// The next lesson line, which is `from`'s `text`.
async fn hear(player: &mut Player, from: PlayerId, text: &str) -> MessageId {
    match next_line(player).await {
        ServerMsg::CircleSaid {
            id,
            msg,
            text: heard,
            ..
        } => {
            assert_eq!((id, heard.as_str()), (from, text));
            msg
        }
        other => panic!("expected {text:?}, got {other:?}"),
    }
}

/// Says `text` in the lesson and reads it back.
async fn speak(player: &mut Player, text: &str) -> MessageId {
    say_lesson(player, text).await;
    let id = player.id;
    hear(player, id, text).await
}

fn refused(reason: ChatRefusal) -> ServerMsg {
    ServerMsg::ChatRefused { reason }
}

async fn report(player: &mut Player, id: PlayerId, msg: Option<MessageId>) -> ServerMsg {
    let report = ClientMsg::Report {
        id,
        msg,
        category: None,
        details: None,
        also_mute: false,
    };
    send(player, report).await;
    loop {
        let msg = next_msg(&mut player.client).await;
        if matches!(msg, ServerMsg::Reported | ServerMsg::ChatRefused { .. }) {
            return msg;
        }
    }
}

/// A stored key without the random instance of a lesson circle.
fn place(key: String) -> String {
    match key.rsplit_once(':') {
        Some((place, _)) if key.starts_with("lesson:") => place.to_string(),
        _ => key,
    }
}

/// `(place, text)` of every stored message, oldest first.
async fn lines(pool: &PgPool) -> Vec<(String, String)> {
    let rows: Vec<(String, String)> = sqlx::query_as("SELECT room, text FROM messages ORDER BY id")
        .fetch_all(pool)
        .await
        .unwrap();
    rows.into_iter()
        .map(|(room, text)| (place(room), text))
        .collect()
}

/// The place of every report, and the ids in its copy, oldest first.
async fn reports(pool: &PgPool) -> Vec<(String, Vec<i64>)> {
    let rows: Vec<(String, Vec<i64>)> = sqlx::query_as(
        "SELECT r.room, array_agg(c.message_id ORDER BY c.message_id)
         FROM reports r JOIN report_messages c ON c.report_id = r.id
         GROUP BY r.id ORDER BY r.id",
    )
    .fetch_all(pool)
    .await
    .unwrap();
    rows.into_iter()
        .map(|(room, ids)| (place(room), ids))
        .collect()
}

#[sqlx::test]
async fn two_plazas_talk_in_a_lesson_and_a_line_can_be_reported(pool: PgPool) {
    let (_, ana) = account(&pool, "Ana", Lang::En, 0).await;
    let (_, bia) = account(&pool, "Bia", Lang::En, 0).await;
    let addr = server(&pool, apart()).await;
    let mut a = join(addr, Some(&ana), Lang::En).await;
    let mut b = join(addr, Some(&bia), Lang::En).await;
    assert_ne!(a.room, b.room);

    let mut expected = Vec::new();
    for master in [JVM_MASTER, GO_MASTER, RUST_MASTER] {
        enter(&mut a, master).await;
        enter(&mut b, master).await;
        let text = format!("about {master}");
        let line = speak(&mut b, &text).await;
        assert_eq!(hear(&mut a, b.id, &text).await, line);
        assert_eq!(report(&mut a, b.id, Some(line)).await, ServerMsg::Reported);
        let key = format!("lesson:{master}:en:1");
        expected.push((key, vec![line.0]));
    }
    assert_eq!(reports(&pool).await, expected);
    let rooms: Vec<String> = lines(&pool).await.into_iter().map(|line| line.0).collect();
    let keys: Vec<String> = expected.into_iter().map(|report| report.0).collect();
    assert_eq!(rooms, keys);
}

#[sqlx::test]
async fn a_guest_reads_and_does_not_write(pool: PgPool) {
    let (_, ana) = account(&pool, "Ana", Lang::En, 0).await;
    let addr = server(&pool, apart()).await;
    let mut a = join(addr, Some(&ana), Lang::En).await;
    let mut guest = join(addr, None, Lang::En).await;
    enter(&mut a, JVM_MASTER).await;
    enter(&mut guest, JVM_MASTER).await;

    say_lesson(&mut guest, "hello").await;
    assert_eq!(next_line(&mut guest).await, refused(ChatRefusal::Guest));
    assert_eq!(stored(&pool).await, 0);

    speak(&mut a, "welcome").await;
    hear(&mut guest, a.id, "welcome").await;
}

#[sqlx::test]
async fn a_new_account_waits(pool: PgPool) {
    let (_, ana) = account(&pool, "Ana", Lang::En, 0).await;
    let settings = Settings {
        new_account_chat_wait: Duration::from_secs(3_600),
        ..study_settings()
    };
    let addr = server(&pool, settings).await;
    let mut a = join(addr, Some(&ana), Lang::En).await;
    enter(&mut a, GO_MASTER).await;

    say_lesson(&mut a, "hello").await;
    let answer = next_line(&mut a).await;
    assert!(
        matches!(
            answer,
            ServerMsg::ChatRefused {
                reason: ChatRefusal::NewAccount { .. }
            }
        ),
        "{answer:?}"
    );
    assert_eq!(stored(&pool).await, 0);
}

#[sqlx::test]
async fn a_lesson_line_needs_a_circle(pool: PgPool) {
    let (_, ana) = account(&pool, "Ana", Lang::En, 0).await;
    let addr = server(&pool, study_settings()).await;
    let mut a = join(addr, Some(&ana), Lang::En).await;

    say_lesson(&mut a, "anyone").await;
    assert_eq!(next_line(&mut a).await, refused(ChatRefusal::NotSent));
    enter(&mut a, JVM_MASTER).await;
    send(&mut a, ClientMsg::LeaveCircle).await;
    say_lesson(&mut a, "anyone").await;
    assert_eq!(next_line(&mut a).await, refused(ChatRefusal::NotSent));
    assert_eq!(stored(&pool).await, 0);
}

#[sqlx::test]
async fn a_lesson_line_is_filtered_and_stays_out_of_the_room(pool: PgPool) {
    let (_, ana) = account(&pool, "Ana", Lang::En, 0).await;
    let (_, bia) = account(&pool, "Bia", Lang::En, 0).await;
    let addr = server(&pool, study_settings()).await;
    let mut a = join(addr, Some(&ana), Lang::En).await;
    let mut b = join(addr, Some(&bia), Lang::En).await;
    assert_eq!(a.room, b.room);
    enter(&mut a, RUST_MASTER).await;
    enter(&mut b, RUST_MASTER).await;

    say_lesson(&mut a, "oi idiota").await;
    let id = a.id;
    hear(&mut a, id, "oi ••••••").await;
    hear(&mut b, id, "oi ••••••").await;
    let key = format!("lesson:{RUST_MASTER}:en:1");
    assert_eq!(lines(&pool).await, [(key, "oi ••••••".to_string())]);
    // No speech bubble: the room is told nothing.
    assert_no_chat_pending(&mut b).await;
}

#[sqlx::test]
async fn the_room_and_the_lesson_share_one_limit(pool: PgPool) {
    let (_, ana) = account(&pool, "Ana", Lang::En, 0).await;
    let settings = Settings {
        chat_messages: 3,
        chat_window: Duration::from_secs(3_600),
        ..study_settings()
    };
    let addr = server(&pool, settings).await;
    let mut a = join(addr, Some(&ana), Lang::En).await;
    enter(&mut a, JVM_MASTER).await;

    let said = say_and_read(&mut a, "one").await;
    assert!(matches!(said, ServerMsg::Said { .. }), "{said:?}");
    speak(&mut a, "two").await;
    speak(&mut a, "three").await;
    say_lesson(&mut a, "four").await;
    let slow = |msg: &ServerMsg| {
        matches!(
            msg,
            ServerMsg::ChatRefused {
                reason: ChatRefusal::SlowDown { .. }
            }
        )
    };
    let answer = next_line(&mut a).await;
    assert!(slow(&answer), "{answer:?}");
    let answer = say_and_read(&mut a, "five").await;
    assert!(slow(&answer), "{answer:?}");
    assert_eq!(stored(&pool).await, 3);
}

#[sqlx::test]
async fn a_muted_sender_is_not_stored_or_heard(pool: PgPool) {
    let (id, ana) = account(&pool, "Ana", Lang::En, 0).await;
    let (_, bia) = account(&pool, "Bia", Lang::En, 0).await;
    let addr = server(&pool, apart()).await;
    let mut a = join(addr, Some(&ana), Lang::En).await;
    let mut b = join(addr, Some(&bia), Lang::En).await;
    enter(&mut a, GO_MASTER).await;
    enter(&mut b, GO_MASTER).await;

    // Given behind the connection's back: the insert itself must refuse.
    mute(&pool, id, SanctionLength::Day1).await;
    say_lesson(&mut a, "hello").await;
    let answer = next_line(&mut a).await;
    assert!(
        matches!(
            answer,
            ServerMsg::ChatRefused {
                reason: ChatRefusal::Muted { .. }
            }
        ),
        "{answer:?}"
    );
    assert_eq!(stored(&pool).await, 0);
    // The next line Bia hears is Bia's own.
    speak(&mut b, "quiet here").await;
}

#[sqlx::test]
async fn a_mute_and_a_block_reach_across_plazas(pool: PgPool) {
    let (_, ana) = account(&pool, "Ana", Lang::En, 0).await;
    let (_, bia) = account(&pool, "Bia", Lang::En, 0).await;
    let (_, caio) = account(&pool, "Caio", Lang::En, 0).await;
    let addr = server(&pool, apart()).await;
    let mut a = join(addr, Some(&ana), Lang::En).await;
    let mut b = join(addr, Some(&bia), Lang::En).await;
    let mut c = join(addr, Some(&caio), Lang::En).await;
    for player in [&mut a, &mut b, &mut c] {
        enter(player, JVM_MASTER).await;
    }
    expect_joined(&mut a, b.id).await;
    expect_joined(&mut a, c.id).await;
    expect_joined(&mut b, c.id).await;

    send(&mut a, ClientMsg::Mute { id: b.id }).await;
    expect_left(&mut a, b.id).await;
    send(&mut c, ClientMsg::Block { id: b.id }).await;
    expect_left(&mut c, b.id).await;
    expect_left(&mut b, c.id).await;

    speak(&mut b, "from bia").await;
    // Each one's next line is one they may hear.
    speak(&mut c, "from caio").await;
    hear(&mut a, c.id, "from caio").await;
    speak(&mut a, "from ana").await;
    hear(&mut b, a.id, "from ana").await;
    hear(&mut c, a.id, "from ana").await;
}

#[sqlx::test]
async fn a_report_across_plazas_copies_twenty_earlier_lines_of_that_circle(pool: PgPool) {
    let (_, ana) = account(&pool, "Ana", Lang::En, 0).await;
    let (bia_id, bia) = account(&pool, "Bia", Lang::En, 0).await;
    let settings = Settings {
        chat_messages: 100,
        ..apart()
    };
    let addr = server(&pool, settings).await;
    let mut a = join(addr, Some(&ana), Lang::En).await;
    let mut b = join(addr, Some(&bia), Lang::En).await;
    enter(&mut a, JVM_MASTER).await;
    enter(&mut b, JVM_MASTER).await;

    let mut said = Vec::new();
    for i in 1..=23 {
        said.push(speak(&mut b, &format!("line {i}")).await.0);
        // Between them, lines of another circle of the same lesson, of
        // another lesson and of a plaza.
        for room in [
            format!("lesson:{JVM_MASTER}:en:2"),
            format!("lesson:{GO_MASTER}:en:1"),
            "plaza:en:1".to_string(),
        ] {
            sqlx::query("INSERT INTO messages (room, account_id, text) VALUES ($1, $2, 'other')")
                .bind(room)
                .bind(bia_id)
                .execute(&pool)
                .await
                .unwrap();
        }
    }
    // The 22nd line: itself and the 20 before it, not the first nor the last.
    let reported = MessageId(said[21]);
    let answer = report(&mut a, b.id, Some(reported)).await;
    assert_eq!(answer, ServerMsg::Reported);
    let key = format!("lesson:{JVM_MASTER}:en:1");
    assert_eq!(reports(&pool).await, [(key.clone(), said[1..22].to_vec())]);

    // With no line picked, the latest of the circle.
    assert_eq!(report(&mut a, b.id, None).await, ServerMsg::Reported);
    assert_eq!(reports(&pool).await[1], (key, said[3..].to_vec()));
}

#[sqlx::test]
async fn a_line_of_another_circle_cannot_be_reported(pool: PgPool) {
    let (_, ana) = account(&pool, "Ana", Lang::En, 0).await;
    let (_, bia) = account(&pool, "Bia", Lang::En, 0).await;
    let addr = server(&pool, apart()).await;
    let mut a = join(addr, Some(&ana), Lang::En).await;
    let mut b = join(addr, Some(&bia), Lang::En).await;
    enter(&mut b, GO_MASTER).await;
    let elsewhere = speak(&mut b, "said in go").await;
    enter(&mut a, RUST_MASTER).await;
    enter(&mut b, RUST_MASTER).await;

    let answer = report(&mut a, b.id, Some(elsewhere)).await;
    assert_eq!(answer, refused(ChatRefusal::Invalid));
    assert!(reports(&pool).await.is_empty());
}

/// In the same plaza and the same circle, the line says which place it was.
#[sqlx::test]
async fn a_neighbour_can_be_reported_for_either_place(pool: PgPool) {
    let (_, ana) = account(&pool, "Ana", Lang::En, 0).await;
    let (_, bia) = account(&pool, "Bia", Lang::En, 0).await;
    let addr = server(&pool, study_settings()).await;
    let mut a = join(addr, Some(&ana), Lang::En).await;
    let mut b = join(addr, Some(&bia), Lang::En).await;
    enter(&mut a, JVM_MASTER).await;
    enter(&mut b, JVM_MASTER).await;

    say_and_read(&mut b, "in the plaza").await;
    let plaza = next_chat(&mut a.client).await;
    let ServerMsg::Said { msg: plaza, .. } = plaza else {
        panic!("expected Bia's line, got {plaza:?}");
    };
    let lesson = speak(&mut b, "in the lesson").await;
    for line in [plaza, lesson] {
        assert_eq!(report(&mut a, b.id, Some(line)).await, ServerMsg::Reported);
    }
    let expected = [
        ("plaza:en:1".to_string(), vec![plaza.0]),
        (format!("lesson:{JVM_MASTER}:en:1"), vec![lesson.0]),
    ];
    assert_eq!(reports(&pool).await, expected);
}

/// With no line picked, the place the reported player wrote in is copied.
#[sqlx::test]
async fn a_report_with_no_line_follows_the_latest_one(pool: PgPool) {
    let (_, ana) = account(&pool, "Ana", Lang::En, 0).await;
    let (_, bia) = account(&pool, "Bia", Lang::En, 0).await;
    let addr = server(&pool, study_settings()).await;
    let mut a = join(addr, Some(&ana), Lang::En).await;
    let mut b = join(addr, Some(&bia), Lang::En).await;
    assert_eq!(a.room, b.room);
    enter(&mut a, JVM_MASTER).await;
    enter(&mut b, JVM_MASTER).await;

    let line = speak(&mut b, "only in the lesson").await;
    assert_eq!(report(&mut a, b.id, None).await, ServerMsg::Reported);
    let key = format!("lesson:{JVM_MASTER}:en:1");
    assert_eq!(reports(&pool).await, [(key, vec![line.0])]);
}

#[sqlx::test]
async fn a_last_lesson_line_is_heard(pool: PgPool) {
    let (_, ana) = account(&pool, "Ana", Lang::En, 0).await;
    let addr = server(&pool, apart()).await;
    let mut a = join(addr, Some(&ana), Lang::En).await;
    let mut watcher = join(addr, None, Lang::En).await;
    enter(&mut watcher, JVM_MASTER).await;
    enter(&mut a, JVM_MASTER).await;

    let bye = ClientMsg::SayInCircle {
        text: "bye".to_string(),
    };
    a.client.send(Message::text(encode(&bye))).await.unwrap();
    a.client.close(None).await.unwrap();
    hear(&mut watcher, a.id, "bye").await;
    expect_left(&mut watcher, a.id).await;
}

#[sqlx::test]
async fn lesson_lines_are_exported_and_deleted_with_the_account(pool: PgPool) {
    let (_, ana) = account(&pool, "Ana", Lang::En, 0).await;
    let addr = server(&pool, study_settings()).await;
    let mut a = join(addr, Some(&ana), Lang::En).await;
    enter(&mut a, RUST_MASTER).await;
    speak(&mut a, "keep this").await;

    let app = app_with(study_settings(), Some(pool.clone()));
    let export = Request::get("/me/export")
        .header(header::COOKIE, &ana)
        .body(Body::empty())
        .unwrap();
    let response = app.clone().oneshot(export).await.unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    let body = to_bytes(response.into_body(), 1 << 20).await.unwrap();
    let export: serde_json::Value = serde_json::from_slice(&body).unwrap();
    let room = export["messages"][0]["room"].as_str().unwrap();
    assert_eq!(
        place(room.to_string()),
        format!("lesson:{RUST_MASTER}:en:1")
    );
    assert_eq!(export["messages"][0]["text"], "keep this");

    let delete = Request::post("/me/delete")
        .header(header::ORIGIN, CLIENT_ORIGIN)
        .header(header::CONTENT_TYPE, "application/json")
        .header(header::COOKIE, &ana)
        .body(Body::from(r#"{"confirm": true}"#))
        .unwrap();
    let response = app.oneshot(delete).await.unwrap();
    assert_eq!(response.status(), StatusCode::NO_CONTENT);
    assert_eq!(stored(&pool).await, 0);
}

/// A circle that closes frees its number. The next circle of the lesson has
/// that number again, and none of the earlier lines.
#[sqlx::test]
async fn a_report_copies_nothing_of_an_earlier_circle(pool: PgPool) {
    let (_, ana) = account(&pool, "Ana", Lang::En, 0).await;
    let (_, bia) = account(&pool, "Bia", Lang::En, 0).await;
    let (_, caio) = account(&pool, "Caio", Lang::En, 0).await;
    let (_, duda) = account(&pool, "Duda", Lang::En, 0).await;
    let addr = server(&pool, apart()).await;
    let mut a = join(addr, Some(&ana), Lang::En).await;
    let mut b = join(addr, Some(&bia), Lang::En).await;
    assert_eq!(enter(&mut a, JVM_MASTER).await, 1);
    enter(&mut b, JVM_MASTER).await;
    speak(&mut a, "words of ana").await;
    // Bia hears it too, so it is read before Bia's own line.
    hear(&mut b, a.id, "words of ana").await;
    speak(&mut b, "words of bia").await;
    for player in [&mut a, &mut b] {
        send(player, ClientMsg::LeaveCircle).await;
        // The refusal shows that the server has seen the player leave.
        say_lesson(player, "gone").await;
        while next_line(player).await != refused(ChatRefusal::NotSent) {}
    }

    let mut c = join(addr, Some(&caio), Lang::En).await;
    let mut d = join(addr, Some(&duda), Lang::En).await;
    assert_eq!(enter(&mut c, JVM_MASTER).await, 1);
    enter(&mut d, JVM_MASTER).await;
    let line = speak(&mut d, "duda speaks").await;
    for picked in [None, Some(line)] {
        assert_eq!(report(&mut c, d.id, picked).await, ServerMsg::Reported);
    }
    let key = format!("lesson:{JVM_MASTER}:en:1");
    let copy = (key, vec![line.0]);
    assert_eq!(reports(&pool).await, [copy.clone(), copy]);
}

/// Two accounts in one plaza and one circle, for the reports with no line.
async fn neighbours(pool: &PgPool) -> (Player, Player) {
    let (_, ana) = account(pool, "Ana", Lang::En, 0).await;
    let (_, bia) = account(pool, "Bia", Lang::En, 0).await;
    let addr = server(pool, study_settings()).await;
    let mut a = join(addr, Some(&ana), Lang::En).await;
    let mut b = join(addr, Some(&bia), Lang::En).await;
    assert_eq!(a.room, b.room);
    enter(&mut a, JVM_MASTER).await;
    enter(&mut b, JVM_MASTER).await;
    (a, b)
}

/// Says `text` in the plaza and returns the id of the line.
async fn speak_in_plaza(player: &mut Player, text: &str) -> MessageId {
    match say_and_read(player, text).await {
        ServerMsg::Said { msg, .. } => msg,
        other => panic!("expected {text:?} in the plaza, got {other:?}"),
    }
}

#[sqlx::test]
async fn a_report_with_no_line_follows_a_newer_room_line(pool: PgPool) {
    let (mut a, mut b) = neighbours(&pool).await;
    speak(&mut b, "first in the lesson").await;
    let line = speak_in_plaza(&mut b, "then in the plaza").await;
    assert_eq!(report(&mut a, b.id, None).await, ServerMsg::Reported);
    let expected = [("plaza:en:1".to_string(), vec![line.0])];
    assert_eq!(reports(&pool).await, expected);
}

#[sqlx::test]
async fn a_report_with_no_line_follows_a_newer_lesson_line(pool: PgPool) {
    let (mut a, mut b) = neighbours(&pool).await;
    speak_in_plaza(&mut b, "first in the plaza").await;
    let line = speak(&mut b, "then in the lesson").await;
    assert_eq!(report(&mut a, b.id, None).await, ServerMsg::Reported);
    let key = format!("lesson:{JVM_MASTER}:en:1");
    assert_eq!(reports(&pool).await, [(key, vec![line.0])]);
}

/// Only the reported player's lines say where to look.
#[sqlx::test]
async fn a_newer_line_of_someone_else_does_not_move_the_report(pool: PgPool) {
    let (mut a, mut b) = neighbours(&pool).await;
    let line = speak(&mut b, "in the lesson").await;
    speak_in_plaza(&mut a, "someone else, later").await;
    assert_eq!(report(&mut a, b.id, None).await, ServerMsg::Reported);
    let key = format!("lesson:{JVM_MASTER}:en:1");
    assert_eq!(reports(&pool).await, [(key, vec![line.0])]);
}

/// A line older than a copy reaches back does not say where to look: the
/// room is the one reported.
#[sqlx::test]
async fn an_old_lesson_line_does_not_move_the_report(pool: PgPool) {
    let (mut a, mut b) = neighbours(&pool).await;
    let old = speak(&mut b, "long ago").await;
    sqlx::query("UPDATE messages SET created_at = now() - interval '31 minutes' WHERE id = $1")
        .bind(old.0)
        .execute(&pool)
        .await
        .unwrap();
    let recent = speak_in_plaza(&mut a, "just now").await;
    assert_eq!(report(&mut a, b.id, None).await, ServerMsg::Reported);
    let expected = [("plaza:en:1".to_string(), vec![recent.0])];
    assert_eq!(reports(&pool).await, expected);
}
