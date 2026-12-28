//! Hiding a reported message (M9 Task 26A, ADR 066): who may, what each side
//! still reads and is told, and that nothing else changes.
//!
//! To show that somebody is told nothing, a test makes something happen that
//! they are told about, on the same way, and reads up to it. In a race it
//! holds a row both requests need until both wait for it.

use super::*;

use std::net::SocketAddr;

use lambdaria_server::retention::Rule;
use lambdaria_shared::moderation::MessageState;
use lambdaria_shared::protocol::{ClientMsg, MasterId, MessageId, MessagePlace, TilePos};

use crate::circle::{ask, circle_msg};
use crate::direct::{Person, befriend, history, next_unread, read_up_to, stored, texts};
use crate::support::chat::{say, say_and_read, send};
use crate::support::moderation::purge;
use crate::support::study::spawn_study_server;
use crate::support::world::{JVM_MASTER, lesson_catalog, walk_to, welcomed};

const ROOM: &str = "plaza:pt:1";

/// The study room's door on the plaza (as in `tests/it/ws.rs`).
const STUDY_DOOR: TilePos = TilePos { x: 10, y: 12 };

/// How many lines a page of a conversation has (`PAGE` in `direct.rs`).
const PAGE: usize = 50;

fn uri(report: i64) -> String {
    format!("/mod/reports/{report}/hide-message")
}

async fn hide(app: &Router, who: &Who, report: i64) -> (StatusCode, Value) {
    call(app, "POST", &uri(report), Some(&who.cookie), "").await
}

/// [`hide`], running on its own.
fn start_hide(app: &Router, who: &Who, report: i64) -> Running {
    let (app, cookie) = (app.clone(), who.cookie.clone());
    tokio::spawn(async move { call(&app, "POST", &uri(report), Some(&cookie), "").await })
}

async fn hold(c: &Cast, report: i64) {
    let uri = format!("/mod/reports/{report}/hold");
    let held = call(&c.app, "POST", &uri, Some(&c.owner.cookie), "").await;
    assert_eq!(held, DONE);
}

/// What the panel shows of report `id`.
async fn open(c: &Cast, who: &Who, id: i64) -> ReportDetail {
    read(&c.app, &format!("/mod/reports/{id}"), who).await
}

/// Stores a line of the room chat.
async fn line(pool: &PgPool, author: &Who, text: &str) -> i64 {
    sqlx::query_scalar(
        "INSERT INTO messages (room, account_id, text) VALUES ($1, $2, $3) RETURNING id",
    )
    .bind(ROOM)
    .bind(author.id)
    .bind(text)
    .fetch_one(pool)
    .await
    .unwrap()
}

/// A report about message `message` of `room`, which `reported` wrote.
async fn report_on(pool: &PgPool, reporter: &Who, reported: &Who, room: &str, message: i64) -> i64 {
    let id = report(pool, reporter.id, reported.id).await;
    for sql in [
        "UPDATE reports SET message_id = $2 WHERE id = $1",
        "UPDATE report_messages SET message_id = $2 WHERE report_id = $1 AND message_id = 12",
    ] {
        sqlx::query(sql)
            .bind(id)
            .bind(message)
            .execute(pool)
            .await
            .unwrap();
    }
    sqlx::query("UPDATE reports SET room = $2 WHERE id = $1")
        .bind(id)
        .bind(room)
        .execute(pool)
        .await
        .unwrap();
    id
}

/// A line of Ana's in the room, and Bia's report about it.
async fn reported_line(pool: &PgPool, c: &Cast) -> (i64, i64) {
    let message = line(pool, &c.ana, SAID).await;
    let id = report_on(pool, &c.bia, &c.ana, ROOM, message).await;
    (message, id)
}

/// Whether message `id` is hidden, in the room chat and among the direct
/// messages (`None`: that table has no such message).
async fn marks(pool: &PgPool, id: i64) -> (Option<bool>, Option<bool>) {
    sqlx::query_as(
        "SELECT (SELECT hidden_at IS NOT NULL FROM messages WHERE id = $1),
                (SELECT hidden_at IS NOT NULL FROM direct_messages WHERE id = $1)",
    )
    .bind(id)
    .fetch_one(pool)
    .await
    .unwrap()
}

fn person(who: &Who) -> Person {
    Person {
        id: who.id,
        cookie: who.cookie.clone(),
    }
}

/// Makes Ana and Bia friends, and stores `lines` from Ana to Bia, unread.
/// Returns the handle of the friendship, and the messages' ids.
async fn talk(pool: &PgPool, c: &Cast, lines: &[&str]) -> (String, Vec<i64>) {
    let (ana, bia) = (person(&c.ana), person(&c.bia));
    let handle = befriend(pool, &ana, &bia).await;
    let mut ids = Vec::new();
    for text in lines {
        ids.push(stored(pool, &ana, &bia, text, 0).await);
    }
    (handle, ids)
}

/// A running server, for a test that sends requests quickly.
async fn serve(pool: &PgPool, c: &Cast) -> SocketAddr {
    let settings = Settings {
        moves_per_second: 1_000,
        ..c.settings.clone()
    };
    spawn_server(settings, Some(pool.clone())).await
}

async fn enter(addr: SocketAddr, who: &Who) -> Player {
    join(addr, Some(&who.cookie), Lang::Pt).await
}

/// Hides through the running server, whose connections are then told.
async fn hide_there(addr: SocketAddr, who: &Who, report: i64) -> u16 {
    post(addr, &uri(report), who, &Value::Null).await
}

/// Says `text`, and returns the id the message got.
async fn said(player: &mut Player, text: &str) -> MessageId {
    match say_and_read(player, text).await {
        ServerMsg::Said { msg, .. } => msg,
        other => panic!("{other:?}"),
    }
}

/// Reads up to the line `text`, and fails if a message was hidden before it.
async fn reads_on(player: &mut Player, text: &str) {
    loop {
        match next_msg(&mut player.client).await {
            ServerMsg::Said { text: said, .. } if said == text => return,
            msg @ ServerMsg::MessageHidden { .. } => panic!("unexpected {msg:?}"),
            _ => {}
        }
    }
}

/// The next message this player is told to take away.
async fn next_hidden(player: &mut Player) -> (MessagePlace, MessageId) {
    loop {
        if let ServerMsg::MessageHidden { place, msg } = next_msg(&mut player.client).await {
            return (place, msg);
        }
    }
}

// ---------------------------------------------------------------------------
// In a room
// ---------------------------------------------------------------------------

#[sqlx::test]
async fn everyone_but_the_author_loses_the_line(pool: PgPool) {
    let c = cast(&pool).await;
    let addr = serve(&pool, &c).await;
    let mut ana = enter(addr, &c.ana).await;
    let mut bia = enter(addr, &c.bia).await;
    let mut guest = join(addr, None, Lang::Pt).await;
    let msg = said(&mut ana, "primeira").await;
    reads_on(&mut bia, "primeira").await;
    reads_on(&mut guest, "primeira").await;

    let id = report_on(&pool, &c.bia, &c.ana, ROOM, msg.0).await;
    // The second time nothing is stored, but a lost notice is made up for.
    for _ in 0..2 {
        assert_eq!(hide_there(addr, &c.moderator, id).await, 204);
        for player in [&mut bia, &mut guest] {
            assert_eq!(next_hidden(player).await, (MessagePlace::Chat, msg));
        }
    }
    // Ana was told nothing before what came next in the same room.
    say(&mut bia, "segunda").await;
    for player in [&mut ana, &mut bia, &mut guest] {
        reads_on(player, "segunda").await;
    }
    assert_eq!(marks(&pool, msg.0).await, (Some(true), None));
}

#[sqlx::test]
async fn a_player_who_changed_rooms_is_not_disturbed(pool: PgPool) {
    let c = cast(&pool).await;
    let addr = serve(&pool, &c).await;
    let mut ana = enter(addr, &c.ana).await;
    let mut bia = enter(addr, &c.bia).await;
    let msg = said(&mut ana, "primeira").await;
    reads_on(&mut bia, "primeira").await;
    walk_to(&mut bia, STUDY_DOOR).await;
    send(&mut bia, ClientMsg::UseDoor).await;
    assert_eq!(welcomed(&mut bia).await.key, RoomKind::StudyRoom);

    let id = report_on(&pool, &c.bia, &c.ana, ROOM, msg.0).await;
    assert_eq!(hide_there(addr, &c.moderator, id).await, 204);
    // Every open room is told, so she is told in the study room too, where
    // the line is no longer on her screen. She stays there: her next line is
    // heard, and nothing moved her.
    say(&mut bia, "aqui dentro").await;
    let mut told = Vec::new();
    loop {
        match next_msg(&mut bia.client).await {
            ServerMsg::MessageHidden { place, msg } => told.push((place, msg)),
            ServerMsg::Said { id, text, .. } => {
                assert_eq!((id, text.as_str()), (bia.id, "aqui dentro"));
                break;
            }
            msg @ (ServerMsg::Welcome { .. }
            | ServerMsg::Corrected { .. }
            | ServerMsg::Left { .. }) => panic!("unexpected {msg:?}"),
            _ => {}
        }
    }
    assert_eq!(told, [(MessagePlace::Chat, msg)]);
}

/// The circle of a lesson has people of several plazas, and its lines are in
/// the same table as those of the rooms (M7 Task 6).
#[sqlx::test]
async fn a_lesson_line_goes_in_every_plaza(pool: PgPool) {
    let c = cast(&pool).await;
    // One player in each plaza, so only the lesson brings the two together.
    let settings = Settings {
        plaza_cap: 1,
        ..c.settings.clone()
    };
    let catalog = lesson_catalog(&pool).await;
    let addr = spawn_study_server(settings, Some(pool.clone()), Some(catalog)).await;
    let mut ana = enter(addr, &c.ana).await;
    let mut bia = enter(addr, &c.bia).await;
    assert_ne!(ana.room, bia.room);
    for player in [&mut ana, &mut bia] {
        ask(player, JVM_MASTER, Some(1)).await;
        while !matches!(circle_msg(player).await, ServerMsg::Circle { .. }) {}
    }
    let text = "na aula".to_string();
    send(&mut ana, ClientMsg::SayInCircle { text }).await;
    let msg = loop {
        if let ServerMsg::CircleSaid { msg, .. } = next_msg(&mut bia.client).await {
            break msg;
        }
    };
    let about = ClientMsg::Report {
        id: ana.id,
        msg: Some(msg),
        category: None,
        details: None,
        also_mute: false,
    };
    send(&mut bia, about).await;
    while next_msg(&mut bia.client).await != ServerMsg::Reported {}

    let id: i64 = scalar(&pool, "SELECT id FROM reports").await;
    let detail = open(&c, &c.moderator, id).await;
    let lesson = ReportPlace::Lesson {
        master: MasterId::new(JVM_MASTER).unwrap(),
        lang: Lang::Pt,
    };
    assert_eq!(detail.place, lesson);
    assert_eq!(detail.message, Some(MessageState::Shown));
    assert_eq!(hide_there(addr, &c.moderator, id).await, 204);
    assert_eq!(next_hidden(&mut bia).await, (MessagePlace::Chat, msg));
    let state = open(&c, &c.moderator, id).await.message;
    assert_eq!(state, Some(MessageState::Hidden));
    assert_eq!(marks(&pool, msg.0).await, (Some(true), None));
    // The notice comes through the rooms, so Ana would have it before her own
    // next line there.
    say(&mut ana, "na praça").await;
    reads_on(&mut ana, "na praça").await;
}

// ---------------------------------------------------------------------------
// Between friends
// ---------------------------------------------------------------------------

#[sqlx::test]
async fn the_friend_no_longer_reads_it(pool: PgPool) {
    let c = cast(&pool).await;
    let (handle, ids) = talk(&pool, &c, &["fica", "sai"]).await;
    let addr = serve(&pool, &c).await;
    let mut bia = enter(addr, &c.bia).await;
    let (page, _) = history(&mut bia, &handle, None).await;
    // The newest comes first.
    assert_eq!(texts(&page), ["sai", "fica"]);

    let id = report_on(&pool, &c.bia, &c.ana, ReportPlace::DIRECT_KEY, ids[1]).await;
    assert_eq!(hide_there(addr, &c.moderator, id).await, 204);
    let expected = (MessagePlace::Direct, MessageId(ids[1]));
    assert_eq!(next_hidden(&mut bia).await, expected);
    let (page, more) = history(&mut bia, &handle, None).await;
    assert_eq!((texts(&page), more), (vec!["fica"], false));
}

#[sqlx::test]
async fn the_author_still_reads_it_and_gets_no_notice(pool: PgPool) {
    let c = cast(&pool).await;
    let (handle, ids) = talk(&pool, &c, &["da Ana"]).await;
    let answer = stored(&pool, &person(&c.bia), &person(&c.ana), "da Bia", 0).await;
    let addr = serve(&pool, &c).await;
    let (mut ana, mut bia) = (enter(addr, &c.ana).await, enter(addr, &c.bia).await);

    // Ana's line first, then Bia's. The notices of an account come in order:
    // if Ana were told about her own line, that would be the first she gets.
    let direct = ReportPlace::DIRECT_KEY;
    let about_ana = report_on(&pool, &c.bia, &c.ana, direct, ids[0]).await;
    let about_bia = report_on(&pool, &c.ana, &c.bia, direct, answer).await;
    for id in [about_ana, about_bia] {
        assert_eq!(hide_there(addr, &c.moderator, id).await, 204);
    }
    for (player, hidden) in [(&mut ana, answer), (&mut bia, ids[0])] {
        let expected = (MessagePlace::Direct, MessageId(hidden));
        assert_eq!(next_hidden(player).await, expected);
    }
    // Both lines are hidden now, and each still reads their own.
    for (player, own) in [(&mut ana, "da Ana"), (&mut bia, "da Bia")] {
        let (page, _) = history(player, &handle, None).await;
        assert_eq!(texts(&page), [own]);
        assert!(page[0].mine);
    }
}

#[sqlx::test]
async fn a_hidden_message_is_not_unread(pool: PgPool) {
    let c = cast(&pool).await;
    let (handle, ids) = talk(&pool, &c, &["fica", "sai"]).await;
    let addr = serve(&pool, &c).await;
    let mut bia = enter(addr, &c.bia).await;
    let unread = next_unread(&mut bia).await;
    assert_eq!((unread[0].unread, unread[0].last), (2, MessageId(ids[1])));

    let id = report_on(&pool, &c.bia, &c.ana, ReportPlace::DIRECT_KEY, ids[1]).await;
    assert_eq!(hide_there(addr, &c.moderator, id).await, 204);
    let unread = next_unread(&mut bia).await;
    assert_eq!((unread[0].unread, unread[0].last), (1, MessageId(ids[0])));
    let mut again = enter(addr, &c.bia).await;
    assert_eq!(next_unread(&mut again).await, unread);

    // Reading up to the hidden one empties the count, and does not say that
    // the hidden one was read.
    send(&mut again, read_up_to(&handle, MessageId(ids[1]))).await;
    assert_eq!(next_unread(&mut again).await, []);
    let read: Vec<bool> =
        sqlx::query_scalar("SELECT read_at IS NOT NULL FROM direct_messages ORDER BY id")
            .fetch_all(&pool)
            .await
            .unwrap();
    assert_eq!(read, [true, false]);
}

/// The page is filled after the hidden line is left out, and not cut short
/// by it; nor does it promise a next page that would be empty.
#[sqlx::test]
async fn a_page_is_full_without_it(pool: PgPool) {
    let c = cast(&pool).await;
    let lines: Vec<String> = (0..=PAGE).map(|n| format!("linha {n}")).collect();
    let lines: Vec<&str> = lines.iter().map(String::as_str).collect();
    let (handle, ids) = talk(&pool, &c, &lines).await;
    let addr = serve(&pool, &c).await;
    let mut bia = enter(addr, &c.bia).await;
    let (page, more) = history(&mut bia, &handle, None).await;
    assert_eq!((page.len(), more), (PAGE, true));

    let id = report_on(&pool, &c.bia, &c.ana, ReportPlace::DIRECT_KEY, ids[4]).await;
    assert_eq!(hide_there(addr, &c.moderator, id).await, 204);
    let (page, more) = history(&mut bia, &handle, None).await;
    let mut left = lines;
    left.remove(4);
    // The newest comes first.
    left.reverse();
    assert_eq!((texts(&page), more), (left, false));
}

/// `messages` and `direct_messages` count apart, so each number is in both.
#[sqlx::test]
async fn the_same_id_in_the_other_table_is_untouched(pool: PgPool) {
    let c = cast(&pool).await;
    let (_, ids) = talk(&pool, &c, &["um", "dois"]).await;
    let (first, second) = (ids[0], ids[1]);
    assert_eq!(line(&pool, &c.ana, "um").await, first);
    assert_eq!(line(&pool, &c.ana, "dois").await, second);

    let direct = report_on(&pool, &c.bia, &c.ana, ReportPlace::DIRECT_KEY, first).await;
    assert_eq!(hide(&c.app, &c.moderator, direct).await, DONE);
    assert_eq!(marks(&pool, first).await, (Some(false), Some(true)));

    let room = report_on(&pool, &c.bia, &c.ana, ROOM, second).await;
    assert_eq!(hide(&c.app, &c.moderator, room).await, DONE);
    assert_eq!(marks(&pool, second).await, (Some(true), Some(false)));

    // The panel looks in the same table as the hide.
    let other = report_on(&pool, &c.bia, &c.ana, ROOM, first).await;
    for (id, state) in [
        (direct, MessageState::Hidden),
        (room, MessageState::Hidden),
        (other, MessageState::Shown),
    ] {
        assert_eq!(open(&c, &c.moderator, id).await.message, Some(state));
    }
}

// ---------------------------------------------------------------------------
// Who may
// ---------------------------------------------------------------------------

#[sqlx::test]
async fn a_moderator_and_an_owner_may_hide(pool: PgPool) {
    let c = cast(&pool).await;
    for who in [&c.moderator, &c.owner] {
        let (message, id) = reported_line(&pool, &c).await;
        assert_eq!(hide(&c.app, who, id).await, DONE);
        assert_eq!(marks(&pool, message).await, (Some(true), None));
        let entry: (Option<i64>, Option<i64>, Option<i64>) = sqlx::query_as(
            "SELECT actor_id, target_id, report_id FROM mod_actions ORDER BY id DESC LIMIT 1",
        )
        .fetch_one(&pool)
        .await
        .unwrap();
        assert_eq!(entry, (Some(who.id), Some(c.ana.id), Some(id)));
    }
    assert_eq!(kinds(&pool).await, ["message_hidden", "message_hidden"]);
}

/// Neither who reported it nor who wrote it, nor somebody signed out.
#[sqlx::test]
async fn a_player_may_not(pool: PgPool) {
    let c = cast(&pool).await;
    let (message, id) = reported_line(&pool, &c).await;
    for who in [&c.bia, &c.ana] {
        assert_eq!(hide(&c.app, who, id).await, refused(403, "no_role"));
    }
    let signed_out = call(&c.app, "POST", &uri(id), None, "").await;
    assert_eq!(signed_out, SIGNED_OUT);
    assert_eq!(marks(&pool, message).await, (Some(false), None));
    assert!(kinds(&pool).await.is_empty());
}

#[sqlx::test]
async fn nobody_hides_their_own(pool: PgPool) {
    let c = cast(&pool).await;
    // A moderator does not even see a report about themself.
    for (who, answer) in [
        (&c.moderator, refused(404, "not_found")),
        (&c.owner, refused(403, "own_account")),
    ] {
        let message = line(&pool, who, SAID).await;
        let id = report_on(&pool, &c.bia, who, ROOM, message).await;
        assert_eq!(hide(&c.app, who, id).await, answer);
        assert_eq!(marks(&pool, message).await, (Some(false), None));
    }
    assert!(kinds(&pool).await.is_empty());
}

#[sqlx::test]
async fn a_moderator_does_not_hide_a_moderators(pool: PgPool) {
    let c = cast(&pool).await;
    let message = line(&pool, &c.other, SAID).await;
    let id = report_on(&pool, &c.bia, &c.other, ROOM, message).await;
    let answer = hide(&c.app, &c.moderator, id).await;
    assert_eq!(answer, refused(403, "target_is_moderator"));
    assert_eq!(marks(&pool, message).await, (Some(false), None));
    // The owner may.
    assert_eq!(hide(&c.app, &c.owner, id).await, DONE);
    assert_eq!(marks(&pool, message).await, (Some(true), None));
}

#[sqlx::test]
async fn an_owners_message_is_refused(pool: PgPool) {
    let c = cast(&pool).await;
    // Ana is an owner here too.
    let owners = [
        github_id(&pool, c.owner.id).await,
        github_id(&pool, c.ana.id).await,
    ];
    let settings = Settings {
        owners: owners.into_iter().collect(),
        ..c.settings.clone()
    };
    let app = app_with(settings, Some(pool.clone()));
    let (message, id) = reported_line(&pool, &c).await;
    let by_owner = hide(&app, &c.owner, id).await;
    assert_eq!(by_owner, refused(403, "target_is_owner"));
    // To a moderator the report is not there.
    let by_moderator = hide(&app, &c.moderator, id).await;
    assert_eq!(by_moderator, refused(404, "not_found"));
    assert_eq!(marks(&pool, message).await, (Some(false), None));
    assert!(kinds(&pool).await.is_empty());
}

// ---------------------------------------------------------------------------
// The report
// ---------------------------------------------------------------------------

#[sqlx::test]
async fn it_stays_open_and_keeps_its_copy(pool: PgPool) {
    let c = cast(&pool).await;
    let (message, id) = reported_line(&pool, &c).await;
    let before = open(&c, &c.moderator, id).await;
    assert_eq!(before.message, Some(MessageState::Shown));
    assert!(before.context.iter().any(|one| one.text == SAID));

    assert_eq!(hide(&c.app, &c.moderator, id).await, DONE);
    assert_eq!(status_of(&pool, id).await, ("open".to_string(), false));
    // Only the state of the message changed.
    let after = ReportDetail {
        message: Some(MessageState::Hidden),
        ..before
    };
    assert_eq!(open(&c, &c.moderator, id).await, after);
    let text: String = scalar(&pool, "SELECT text FROM messages").await;
    assert_eq!(text, SAID);

    // It is decided as any other, and a decided one still hides its message.
    assert_eq!(decide(&c.app, &c.moderator, id, &dismiss()).await, DONE);
    sqlx::query("UPDATE messages SET hidden_at = NULL")
        .execute(&pool)
        .await
        .unwrap();
    assert_eq!(hide(&c.app, &c.moderator, id).await, DONE);
    assert_eq!(marks(&pool, message).await, (Some(true), None));
    assert_eq!(status_of(&pool, id).await, ("dismissed".to_string(), true));
}

#[sqlx::test]
async fn hiding_twice_is_one_entry(pool: PgPool) {
    let c = cast(&pool).await;
    let (message, id) = reported_line(&pool, &c).await;
    assert_eq!(hide(&c.app, &c.moderator, id).await, DONE);
    const WHEN: &str = "SELECT hidden_at::text FROM messages";
    let first: String = scalar(&pool, WHEN).await;
    // Again, by the owner, and through another report of the same message.
    let another = report_on(&pool, &c.bia, &c.ana, ROOM, message).await;
    assert_eq!(hide(&c.app, &c.moderator, id).await, DONE);
    assert_eq!(hide(&c.app, &c.owner, id).await, DONE);
    assert_eq!(hide(&c.app, &c.other, another).await, DONE);
    assert_eq!(scalar::<String>(&pool, WHEN).await, first);
    assert_eq!(kinds(&pool).await, ["message_hidden"]);
}

/// The same, when the two arrive together: the second waits for the first.
#[sqlx::test]
async fn hiding_twice_at_once_is_one_entry(pool: PgPool) {
    let c = cast(&pool).await;
    let (message, id) = reported_line(&pool, &c).await;
    let held = hold_report(&pool, id).await;
    let first = start_hide(&c.app, &c.moderator, id);
    let second = start_hide(&c.app, &c.owner, id);
    until_waiting(&pool, 2).await;
    held.commit().await.unwrap();
    assert_eq!(finish(first).await, DONE);
    assert_eq!(finish(second).await, DONE);
    assert_eq!(marks(&pool, message).await, (Some(true), None));
    assert_eq!(kinds(&pool).await, ["message_hidden"]);
}

/// Hiding and deciding at once: both happen, in either order.
#[sqlx::test]
async fn hiding_and_deciding_at_once_do_both(pool: PgPool) {
    let c = cast(&pool).await;
    let (message, id) = reported_line(&pool, &c).await;
    let held = hold_report(&pool, id).await;
    let hiding = start_hide(&c.app, &c.moderator, id);
    let deciding = start_decide(&c.app, &c.other, id, dismiss());
    until_waiting(&pool, 2).await;
    held.commit().await.unwrap();
    assert_eq!(finish(hiding).await, DONE);
    assert_eq!(finish(deciding).await, DONE);
    assert_eq!(marks(&pool, message).await, (Some(true), None));
    assert_eq!(status_of(&pool, id).await, ("dismissed".to_string(), true));
}

/// Locks report `id`, as every action on it does, until the transaction ends.
async fn hold_report(pool: &PgPool, id: i64) -> PgTransaction<'static> {
    let mut tx = pool.begin().await.unwrap();
    sqlx::query("SELECT 1 FROM reports WHERE id = $1 FOR NO KEY UPDATE")
        .bind(id)
        .execute(&mut *tx)
        .await
        .unwrap();
    tx
}

#[sqlx::test]
async fn a_report_from_the_card_has_no_message(pool: PgPool) {
    let c = cast(&pool).await;
    let id = report(&pool, c.bia.id, c.ana.id).await;
    run(
        &pool,
        "UPDATE reports SET message_id = NULL WHERE id = $1",
        id,
    )
    .await;
    let answer = hide(&c.app, &c.moderator, id).await;
    assert_eq!(answer, refused(409, "no_message"));
    assert_eq!(open(&c, &c.moderator, id).await.message, None);
}

#[sqlx::test]
async fn an_erased_message_is_gone(pool: PgPool) {
    const ERASE: &str = "DELETE FROM messages WHERE id = $1";
    let c = cast(&pool).await;
    let gone = refused(409, "message_gone");

    // Already erased.
    let (message, id) = reported_line(&pool, &c).await;
    run(&pool, ERASE, message).await;
    assert_eq!(hide(&c.app, &c.moderator, id).await, gone);
    let detail = open(&c, &c.moderator, id).await;
    assert_eq!(detail.message, Some(MessageState::Gone));
    assert!(detail.context.iter().any(|one| one.text == SAID));

    // Being erased, as by the purge: the request waits, and finds nothing.
    let (message, id) = reported_line(&pool, &c).await;
    let mut purging = pool.begin().await.unwrap();
    sqlx::query(ERASE)
        .bind(message)
        .execute(&mut *purging)
        .await
        .unwrap();
    let running = start_hide(&c.app, &c.moderator, id);
    until_waiting(&pool, 1).await;
    purging.commit().await.unwrap();
    assert_eq!(finish(running).await, gone);

    // A number that names a message of somebody else.
    let others = line(&pool, &c.bia, "da Bia").await;
    let id = report_on(&pool, &c.bia, &c.ana, ROOM, others).await;
    assert_eq!(hide(&c.app, &c.moderator, id).await, gone);
    assert_eq!(marks(&pool, others).await, (Some(false), None));
    let detail = open(&c, &c.moderator, id).await;
    assert_eq!(detail.message, Some(MessageState::Gone));

    // The same between friends.
    let (ana, bia) = (person(&c.ana), person(&c.bia));
    befriend(&pool, &ana, &bia).await;
    let others = stored(&pool, &bia, &ana, "da Bia", 0).await;
    let id = report_on(&pool, &c.bia, &c.ana, ReportPlace::DIRECT_KEY, others).await;
    assert_eq!(hide(&c.app, &c.moderator, id).await, gone);
    assert_eq!(marks(&pool, others).await.1, Some(false));
    let detail = open(&c, &c.moderator, id).await;
    assert_eq!(detail.message, Some(MessageState::Gone));
    assert!(!kinds(&pool).await.contains(&"message_hidden".to_string()));
}

/// The author's account goes while the request waits for it.
#[sqlx::test]
async fn hiding_racing_a_deletion(pool: PgPool) {
    let c = cast(&pool).await;
    let (_, id) = reported_line(&pool, &c).await;
    let mut deletion = pool.begin().await.unwrap();
    for sql in [
        "SELECT 1 FROM accounts WHERE id = $1 FOR UPDATE",
        DELETE_ACCOUNT,
    ] {
        sqlx::query(sql)
            .bind(c.ana.id)
            .execute(&mut *deletion)
            .await
            .unwrap();
    }
    let running = start_hide(&c.app, &c.moderator, id);
    until_waiting(&pool, 1).await;
    deletion.commit().await.unwrap();
    assert_eq!(finish(running).await, refused(409, "account_gone"));
    assert!(kinds(&pool).await.is_empty());
}

/// Hidden and written down, or neither; and nobody is told of a hide that was
/// not stored.
#[sqlx::test]
async fn a_failed_entry_hides_nothing(pool: PgPool) {
    let c = cast(&pool).await;
    let addr = serve(&pool, &c).await;
    let mut ana = enter(addr, &c.ana).await;
    let mut bia = enter(addr, &c.bia).await;
    let msg = said(&mut ana, "primeira").await;
    let id = report_on(&pool, &c.bia, &c.ana, ROOM, msg.0).await;
    sqlx::query("ALTER TABLE mod_actions ADD CHECK (kind <> 'message_hidden') NOT VALID")
        .execute(&pool)
        .await
        .unwrap();
    assert_eq!(hide(&c.app, &c.moderator, id).await, FAILED);
    assert_eq!(hide_there(addr, &c.moderator, id).await, 500);
    assert_eq!(marks(&pool, msg.0).await, (Some(false), None));
    assert!(kinds(&pool).await.is_empty());
    say(&mut ana, "segunda").await;
    reads_on(&mut bia, "segunda").await;
}

// ---------------------------------------------------------------------------
// A held report
// ---------------------------------------------------------------------------

#[sqlx::test]
async fn an_owner_hides_from_a_held_report(pool: PgPool) {
    let c = cast(&pool).await;
    let (_, ids) = talk(&pool, &c, &["privada"]).await;
    let (message, in_room) = reported_line(&pool, &c).await;
    assert_eq!(message, ids[0], "the same number in both tables");
    let direct = report_on(&pool, &c.bia, &c.ana, ReportPlace::DIRECT_KEY, ids[0]).await;
    hold(&c, in_room).await;
    hold(&c, direct).await;

    let before = open(&c, &c.owner, in_room).await;
    assert_eq!(before.message, Some(MessageState::Shown));
    assert_eq!(hide(&c.app, &c.owner, in_room).await, DONE);
    assert_eq!(marks(&pool, message).await, (Some(true), Some(false)));
    let after = ReportDetail {
        message: Some(MessageState::Hidden),
        ..before
    };
    assert!(after.held);
    assert_eq!(open(&c, &c.owner, in_room).await, after);

    // A direct message goes with the account of either friend, so with the
    // reporter's nothing is left to hide.
    run(&pool, DELETE_ACCOUNT, c.bia.id).await;
    let left: i64 = scalar(&pool, "SELECT count(*) FROM reports").await;
    assert_eq!(left, 0);
    let answer = hide(&c.app, &c.owner, direct).await;
    assert_eq!(answer, refused(409, "message_gone"));
}

/// The row in `reports` went with the reporter; the sealed copy still says
/// which message it was.
#[sqlx::test]
async fn an_owner_hides_from_a_held_report_without_its_reporter(pool: PgPool) {
    let c = cast(&pool).await;
    let (message, id) = reported_line(&pool, &c).await;
    hold(&c, id).await;
    run(&pool, DELETE_ACCOUNT, c.bia.id).await;
    let left: i64 = scalar(&pool, "SELECT count(*) FROM reports").await;
    assert_eq!(left, 0);

    for _ in 0..2 {
        assert_eq!(hide(&c.app, &c.owner, id).await, DONE);
    }
    assert_eq!(marks(&pool, message).await, (Some(true), None));
    let detail = open(&c, &c.owner, id).await;
    assert_eq!(detail.message, Some(MessageState::Hidden));
    // One entry, which has no report to name.
    let entries: Vec<(Option<i64>, Option<i64>)> = sqlx::query_as(
        "SELECT target_id, report_id FROM mod_actions WHERE kind = 'message_hidden'",
    )
    .fetch_all(&pool)
    .await
    .unwrap();
    assert_eq!(entries, [(Some(c.ana.id), None)]);
}

#[sqlx::test]
async fn without_the_key_nothing_changes(pool: PgPool) {
    let c = cast(&pool).await;
    let (message, id) = reported_line(&pool, &c).await;
    hold(&c, id).await;
    let before = kinds(&pool).await;
    let settings = Settings {
        hold_keys: HoldKeys::default(),
        ..c.settings.clone()
    };
    let app = app_with(settings, Some(pool.clone()));
    let answer = hide(&app, &c.owner, id).await;
    assert_eq!(answer, refused(503, "no_hold_key"));
    assert_eq!(marks(&pool, message).await, (Some(false), None));
    assert_eq!(kinds(&pool).await, before);
}

/// The answer is the one for a report that never was.
#[sqlx::test]
async fn a_moderator_does_not_find_it(pool: PgPool) {
    let c = cast(&pool).await;
    let (message, id) = reported_line(&pool, &c).await;
    hold(&c, id).await;
    for id in [id, 999_999] {
        let answer = hide(&c.app, &c.moderator, id).await;
        assert_eq!(answer, refused(404, "not_found"));
    }
    assert_eq!(marks(&pool, message).await, (Some(false), None));
}

// ---------------------------------------------------------------------------
// The end of its period
// ---------------------------------------------------------------------------

#[sqlx::test]
async fn a_hidden_message_goes_after_30_days(pool: PgPool) {
    let c = cast(&pool).await;
    talk(&pool, &c, &["privada"]).await;
    line(&pool, &c.ana, "na sala").await;
    const LEFT: &str = "SELECT (SELECT count(*) FROM messages)
                             + (SELECT count(*) FROM direct_messages)";
    let age = async |days: i32| {
        for sql in [
            "UPDATE messages SET hidden_at = now(),
                 created_at = now() - make_interval(days => $1)",
            "UPDATE direct_messages SET hidden_at = now(),
                 created_at = now() - make_interval(days => $1)",
        ] {
            sqlx::query(sql).bind(days).execute(&pool).await.unwrap();
        }
    };
    age(29).await;
    assert_eq!(purge(&pool, Rule::ChatMessages).await, 0);
    assert_eq!(scalar::<i64>(&pool, LEFT).await, 2);
    age(31).await;
    // One run does every rule.
    assert_eq!(purge(&pool, Rule::ChatMessages).await, 1);
    assert_eq!(scalar::<i64>(&pool, LEFT).await, 0);
}
