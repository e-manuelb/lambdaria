//! Room chat (M2 Task 9, ADR 025): who may write, who hears it, the limit,
//! the new-account wait, storage and the 30-day purge.
//!
//! The tests with an account need a PostgreSQL through `DATABASE_URL`, as
//! in `tests/it/db.rs`; each gets a fresh database with the migrations
//! applied. The log check is in
//! `tests/logs/chat_logs.rs` (see `tests/logs/main.rs` for why).

use std::time::{Duration, SystemTime, UNIX_EPOCH};

use lambdaria_server::Settings;
use lambdaria_server::retention::{self, Rule};
use lambdaria_shared::protocol::{
    ChatAccess, ChatRefusal, ClientMsg, DIAGONAL_STEP_MS, Lang, MessageId, RoomKind, ServerMsg,
    TilePos,
};
use sqlx::PgPool;
use tokio_tungstenite::tungstenite::Message;
use tokio_tungstenite::tungstenite::protocol::frame::coding::CloseCode;

use crate::support::chat::{
    Player, account, assert_no_chat_pending, hold_the_clock, join, next_chat, next_msg,
    pause_clock, progress_and_hidden, say, say_and_read, send, settings, spawn_server, stored,
};
use crate::support::moderation::purge;
use crate::support::study::{
    Recorder, catalog, play_rtt_chapter_1, spawn_study_server, study_settings,
};

/// The `Said` a player gets for a message from `from`.
fn said_text(msg: &ServerMsg, from: &Player) -> String {
    match msg {
        ServerMsg::Said { id, text, .. } if *id == from.id => text.clone(),
        other => panic!("expected a Said from {:?}, got {other:?}", from.id),
    }
}

fn unix_now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs()
}

#[tokio::test]
async fn guest_say_is_refused() {
    // No database: everyone is a guest.
    let addr = spawn_server(settings(), None).await;
    let mut a = join(addr, None, Lang::Pt).await;
    let mut b = join(addr, None, Lang::Pt).await;
    assert_eq!(a.access, ChatAccess::Guest);
    assert_eq!(b.access, ChatAccess::Guest);

    assert_eq!(
        say_and_read(&mut a, "oi").await,
        ServerMsg::ChatRefused {
            reason: ChatRefusal::Guest
        }
    );
    // Nobody heard it.
    assert_no_chat_pending(&mut b).await;
    assert_no_chat_pending(&mut a).await;
}

#[sqlx::test]
async fn new_account_say_is_refused_until_wait_ends(pool: PgPool) {
    const WAIT: u64 = 24 * 60 * 60;
    let wait = Settings {
        new_account_chat_wait: Duration::from_secs(WAIT),
        // The test moves the clock a day forward in one go; the idle
        // timeout would close both connections on the way.
        idle_timeout: Duration::from_secs(2 * WAIT),
        ..settings()
    };
    let (_, fresh) = account(&pool, "Fresh", Lang::Pt, 0).await;
    let (_, old) = account(&pool, "Old", Lang::Pt, WAIT + 60).await;
    let _clock = pause_clock();
    let clock = hold_the_clock();
    let addr = spawn_server(wait, Some(pool.clone())).await;

    // An account older than the wait chats at once.
    let mut veteran = join(addr, Some(&old), Lang::Pt).await;
    assert_eq!(veteran.access, ChatAccess::Open);

    let mut a = join(addr, Some(&fresh), Lang::Pt).await;
    let ChatAccess::NewAccount { opens_at, .. } = a.access else {
        panic!("expected NewAccount, got {:?}", a.access);
    };
    let expected = unix_now() + WAIT;
    assert!(opens_at.abs_diff(expected) <= 5, "{opens_at} vs {expected}");
    assert_eq!(
        say_and_read(&mut a, "oi").await,
        ServerMsg::ChatRefused {
            reason: ChatRefusal::NewAccount { opens_at }
        }
    );
    assert_no_chat_pending(&mut veteran).await;
    assert_eq!(stored(&pool).await, 0);

    // A few seconds before the end, still closed.
    tokio::time::advance(Duration::from_secs(WAIT - 5)).await;
    assert_eq!(
        say_and_read(&mut a, "oi").await,
        ServerMsg::ChatRefused {
            reason: ChatRefusal::NewAccount { opens_at }
        }
    );
    // The wait ends: the server says so without being asked, and the next
    // message goes through.
    tokio::time::advance(Duration::from_secs(5)).await;
    assert_eq!(
        next_chat(&mut a.client).await,
        ServerMsg::ChatAccess {
            access: ChatAccess::Open
        }
    );
    let said = say_and_read(&mut a, "agora sim").await;
    assert_eq!(said_text(&said, &a), "agora sim");
    assert_eq!(
        said_text(&next_chat(&mut veteran.client).await, &a),
        "agora sim"
    );
    drop(clock);
}

#[sqlx::test]
async fn said_reaches_only_same_room(pool: PgPool) {
    // Two players per plaza: the third one opens Plaza 2.
    let small = Settings {
        plaza_cap: 2,
        ..settings()
    };
    let (_, ana) = account(&pool, "Ana", Lang::Pt, 0).await;
    let (_, bia) = account(&pool, "Bia", Lang::Pt, 0).await;
    let (_, caio) = account(&pool, "Caio", Lang::Pt, 0).await;
    let addr = spawn_server(small, Some(pool)).await;
    let mut a = join(addr, Some(&ana), Lang::Pt).await;
    let mut b = join(addr, Some(&bia), Lang::Pt).await;
    let mut c = join(addr, Some(&caio), Lang::Pt).await;
    assert_eq!((a.room.n, b.room.n, c.room.n), (1, 1, 2));
    assert_eq!(a.access, ChatAccess::Open);

    // The sender and the room get the cleaned text.
    let said = say_and_read(&mut a, "  oi \t  pessoal ").await;
    assert_eq!(said_text(&said, &a), "oi pessoal");
    assert_eq!(next_chat(&mut b.client).await, said);
    assert_no_chat_pending(&mut c).await;

    // And back: Plaza 2 talks only to Plaza 2.
    let said = say_and_read(&mut c, "alguém aí?").await;
    assert_eq!(said_text(&said, &c), "alguém aí?");
    assert_no_chat_pending(&mut a).await;
    assert_no_chat_pending(&mut b).await;
}

#[sqlx::test]
async fn filtered_words_arrive_masked_and_bidi_is_stripped(pool: PgPool) {
    let (_, ana) = account(&pool, "Ana", Lang::Pt, 0).await;
    let (_, bia) = account(&pool, "Bia", Lang::Pt, 0).await;
    let addr = spawn_server(settings(), Some(pool.clone())).await;
    let mut a = join(addr, Some(&ana), Lang::Pt).await;
    let mut b = join(addr, Some(&bia), Lang::Pt).await;

    // A listed word, a leet variant and an accented one, in both
    // languages: masked for the sender, the room and the database alike.
    // A zero-width space cannot split a word to slip it through.
    let said = say_and_read(&mut a, "oi idiota, 0T4R10 otário i\u{200B}diot!").await;
    let masked = "oi ••••••, •••••• •••••• •••••!";
    assert_eq!(said_text(&said, &a), masked);
    assert_eq!(next_chat(&mut b.client).await, said);
    let (text,): (String,) = sqlx::query_as("SELECT text FROM messages")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(text, masked);

    // A right-to-left override arrives without the control.
    let said = say_and_read(&mut a, "\u{202E}hello").await;
    assert_eq!(said_text(&said, &a), "hello");
    assert_eq!(next_chat(&mut b.client).await, said);
}

#[sqlx::test]
async fn said_does_not_cross_languages(pool: PgPool) {
    let (_, ana) = account(&pool, "Ana", Lang::Pt, 0).await;
    let (_, eve) = account(&pool, "Eve", Lang::En, 0).await;
    let addr = spawn_server(settings(), Some(pool)).await;
    // Both in "Plaza 1", one of each language. The account's language
    // wins over the query.
    let mut a = join(addr, Some(&ana), Lang::En).await;
    let mut e = join(addr, Some(&eve), Lang::Pt).await;
    let mut guest = join(addr, None, Lang::Pt).await;
    assert_eq!((a.room.lang, a.room.n), (Lang::Pt, 1));
    assert_eq!((e.room.lang, e.room.n), (Lang::En, 1));

    let said = say_and_read(&mut a, "bom dia").await;
    assert_eq!(
        said_text(&next_chat(&mut guest.client).await, &a),
        "bom dia"
    );
    assert_eq!(said_text(&said, &a), "bom dia");
    assert_no_chat_pending(&mut e).await;

    let said = say_and_read(&mut e, "good morning").await;
    assert_eq!(said_text(&said, &e), "good morning");
    assert_no_chat_pending(&mut a).await;
    assert_no_chat_pending(&mut guest).await;
}

/// The study room's door on the plaza (as in `tests/it/ws.rs`).
const STUDY_DOOR: TilePos = TilePos { x: 10, y: 12 };

/// Walks to the study room's door, goes in and reads the room's Welcome
/// and chat access.
async fn enter_study(player: &mut Player) {
    send(player, ClientMsg::MoveTo { to: STUDY_DOOR }).await;
    loop {
        if let ServerMsg::Walk { id, path } = next_msg(&mut player.client).await
            && id == player.id
        {
            // A diagonal step takes longer than a straight one (ADR 032), so
            // wait as if every step were diagonal: the walk is surely over.
            tokio::time::advance(Duration::from_millis(DIAGONAL_STEP_MS) * path.len() as u32).await;
            break;
        }
    }
    send(player, ClientMsg::UseDoor).await;
    loop {
        if let ServerMsg::Welcome { room, .. } = next_msg(&mut player.client).await {
            assert_eq!(room.key, RoomKind::StudyRoom);
            player.room = room;
            break;
        }
    }
    // The access and the hidden list come again after every Welcome.
    assert_eq!(
        next_msg(&mut player.client).await,
        ServerMsg::ChatAccess {
            access: player.access
        }
    );
    let (progress, ids) = progress_and_hidden(&mut player.client).await;
    assert_eq!(progress, player.progress);
    player.hidden = ids;
}

#[sqlx::test]
async fn said_reaches_interior_only_inside(pool: PgPool) {
    let (_, ana) = account(&pool, "Ana", Lang::Pt, 0).await;
    let (_, bia) = account(&pool, "Bia", Lang::Pt, 0).await;
    let _clock = pause_clock();
    let clock = hold_the_clock();
    let addr = spawn_server(settings(), Some(pool.clone())).await;
    let mut a = join(addr, Some(&ana), Lang::Pt).await;
    let mut b = join(addr, Some(&bia), Lang::Pt).await;
    let mut guest = join(addr, None, Lang::Pt).await;
    enter_study(&mut a).await;
    enter_study(&mut guest).await;

    // Inside: the room hears it, the plaza does not.
    let said = say_and_read(&mut a, "silêncio, estudando").await;
    assert_eq!(said_text(&said, &a), "silêncio, estudando");
    assert_eq!(next_chat(&mut guest.client).await, said);
    assert_no_chat_pending(&mut b).await;

    // Outside: the plaza hears it, the room does not.
    let said = say_and_read(&mut b, "cadê todo mundo?").await;
    assert_eq!(said_text(&said, &b), "cadê todo mundo?");
    assert_no_chat_pending(&mut a).await;
    assert_no_chat_pending(&mut guest).await;

    let rooms: Vec<(String,)> = sqlx::query_as("SELECT room FROM messages ORDER BY id")
        .fetch_all(&pool)
        .await
        .unwrap();
    assert_eq!(
        rooms,
        vec![("study:pt:1".to_string(),), ("plaza:pt:1".to_string(),)]
    );
    drop(clock);
}

#[sqlx::test]
async fn slow_down_after_burst_with_retry_after(pool: PgPool) {
    let (_, ana) = account(&pool, "Ana", Lang::Pt, 0).await;
    let _clock = pause_clock();
    let clock = hold_the_clock();
    let addr = spawn_server(settings(), Some(pool.clone())).await;
    let mut a = join(addr, Some(&ana), Lang::Pt).await;

    // 5 messages per 10 s: a burst of 5 passes...
    for i in 0..5 {
        let said = say_and_read(&mut a, &format!("msg {i}")).await;
        assert_eq!(said_text(&said, &a), format!("msg {i}"));
    }
    // ...the 6th is refused, and the next token is 2 s away (10 s / 5).
    assert_eq!(
        say_and_read(&mut a, "msg 5").await,
        ServerMsg::ChatRefused {
            reason: ChatRefusal::SlowDown {
                retry_after_secs: 2
            }
        }
    );
    tokio::time::advance(Duration::from_secs(1)).await;
    assert_eq!(
        say_and_read(&mut a, "msg 5").await,
        ServerMsg::ChatRefused {
            reason: ChatRefusal::SlowDown {
                retry_after_secs: 1
            }
        }
    );
    // Once the wait is over, one more passes.
    tokio::time::advance(Duration::from_secs(1)).await;
    let said = say_and_read(&mut a, "msg 6").await;
    assert_eq!(said_text(&said, &a), "msg 6");
    assert_eq!(stored(&pool).await, 6);
    drop(clock);
}

#[sqlx::test]
async fn limit_is_per_account_across_connections(pool: PgPool) {
    let (_, ana) = account(&pool, "Ana", Lang::Pt, 0).await;
    let (_, bia) = account(&pool, "Bia", Lang::Pt, 0).await;
    let _clock = pause_clock();
    let clock = hold_the_clock();
    let addr = spawn_server(settings(), Some(pool.clone())).await;
    let mut phone = join(addr, Some(&ana), Lang::Pt).await;
    let mut b = join(addr, Some(&bia), Lang::Pt).await;

    // Everyone in the plaza hears every message.
    for i in 0..3 {
        let said = say_and_read(&mut phone, &format!("phone {i}")).await;
        assert_eq!(said_text(&said, &phone), format!("phone {i}"));
        assert_eq!(next_chat(&mut b.client).await, said);
    }
    // The account moves to another device, which takes the phone's place
    // (ADR 039): a new connection does not bring new tokens.
    let mut laptop = join(addr, Some(&ana), Lang::Pt).await;
    for i in 0..2 {
        let said = say_and_read(&mut laptop, &format!("laptop {i}")).await;
        assert_eq!(said_text(&said, &laptop), format!("laptop {i}"));
        assert_eq!(next_chat(&mut b.client).await, said);
    }
    // Five from the account: it is out of tokens.
    assert!(
        matches!(
            say_and_read(&mut laptop, "more").await,
            ServerMsg::ChatRefused {
                reason: ChatRefusal::SlowDown { .. }
            }
        ),
        "the limit counts the account, not the connection"
    );
    // Another account has its own bucket.
    let said = say_and_read(&mut b, "eu posso").await;
    assert_eq!(said_text(&said, &b), "eu posso");
    assert_eq!(stored(&pool).await, 6);
    drop(clock);
}

#[sqlx::test]
async fn flood_closes_with_1008(pool: PgPool) {
    let (_, ana) = account(&pool, "Ana", Lang::Pt, 0).await;
    let _clock = pause_clock();
    let clock = hold_the_clock();
    let addr = spawn_server(settings(), Some(pool.clone())).await;
    let mut a = join(addr, Some(&ana), Lang::Pt).await;
    for i in 0..5 {
        say_and_read(&mut a, &format!("msg {i}")).await;
    }

    // Ten messages a second: the bucket lets one through every 2 s and
    // refuses the rest, and after 5 s of that the connection is closed
    // with 1008 (policy violation).
    let start = tokio::time::Instant::now();
    let mut passed = 0;
    loop {
        assert!(
            start.elapsed() <= Duration::from_secs(6),
            "still open after 6 s of flooding"
        );
        say(&mut a, "spam").await;
        // The friend lists come at a time of their own (ADR 055): they are
        // not the answer to this message.
        let answer = loop {
            let frame = tokio::time::timeout(
                Duration::from_secs(2),
                futures_util::StreamExt::next(&mut a.client),
            )
            .await
            .expect("an answer within 2 s");
            if let Some(Ok(Message::Text(text))) = &frame
                && matches!(
                    lambdaria_shared::protocol::decode(text),
                    Ok(ServerMsg::Friends(_) | ServerMsg::FriendsHere { .. })
                )
            {
                continue;
            }
            break frame;
        };
        match answer {
            Some(Ok(Message::Close(Some(frame)))) => {
                assert_eq!(frame.code, CloseCode::Policy);
                break;
            }
            Some(Ok(Message::Text(text))) => {
                let msg: ServerMsg = lambdaria_shared::protocol::decode(&text).unwrap();
                match msg {
                    ServerMsg::ChatRefused {
                        reason: ChatRefusal::SlowDown { .. },
                    } => {}
                    ServerMsg::Said { .. } => passed += 1,
                    other => panic!("unexpected {other:?}"),
                }
            }
            other => panic!("unexpected {other:?}"),
        }
        tokio::time::advance(Duration::from_millis(100)).await;
    }
    assert!(
        start.elapsed() >= Duration::from_secs(5),
        "closed after only {:?}",
        start.elapsed()
    );
    // A token every 2 s: at 2 s and at 4 s.
    assert_eq!(passed, 2);
    assert_eq!(stored(&pool).await, 5 + passed);
    drop(clock);
}

#[sqlx::test]
async fn message_is_stored_before_broadcast(pool: PgPool) {
    let (ana_id, ana) = account(&pool, "Ana", Lang::Pt, 0).await;
    let (_, bia) = account(&pool, "Bia", Lang::Pt, 0).await;
    let addr = spawn_server(settings(), Some(pool.clone())).await;
    let mut a = join(addr, Some(&ana), Lang::Pt).await;
    let mut b = join(addr, Some(&bia), Lang::Pt).await;

    say(&mut a, " olá,   mundo ").await;
    // The moment `b` hears it, the row is already there, with the id the
    // room sent.
    let ServerMsg::Said { id, msg, text, at } = next_chat(&mut b.client).await else {
        panic!("expected Said");
    };
    assert_eq!((id, text.as_str()), (a.id, "olá, mundo"));
    let row: Option<(String, i64, String, i64)> = sqlx::query_as(
        "SELECT room, account_id, text, floor(extract(epoch FROM created_at))::bigint
         FROM messages WHERE id = $1",
    )
    .bind(msg.0)
    .fetch_optional(&pool)
    .await
    .unwrap();
    let at = i64::try_from(at).unwrap();
    assert_eq!(
        row,
        Some((
            "plaza:pt:1".to_string(),
            ana_id,
            "olá, mundo".to_string(),
            at
        ))
    );
    assert!(matches!(next_chat(&mut a.client).await, ServerMsg::Said { msg: m, .. } if m == msg));

    // Refused messages are not stored, and nobody hears them.
    let too_long = "a".repeat(201);
    for invalid in ["", "   ", "\u{0}\u{7}", too_long.as_str()] {
        assert_eq!(
            say_and_read(&mut a, invalid).await,
            ServerMsg::ChatRefused {
                reason: ChatRefusal::Invalid
            },
            "{invalid:?}"
        );
    }
    assert_no_chat_pending(&mut b).await;
    assert_eq!(stored(&pool).await, 1);
    // A later message gets a later id.
    let ServerMsg::Said { msg: next, .. } = say_and_read(&mut a, "de novo").await else {
        panic!("expected Said");
    };
    assert!(next > msg);
    assert_ne!(next, MessageId(0));
}

#[sqlx::test]
async fn messages_are_deleted_after_30_days(pool: PgPool) {
    let (ana, _) = account(&pool, "Ana", Lang::Pt, 0).await;
    let old = async |text: &str, age: &str| {
        sqlx::query(
            "INSERT INTO messages (room, account_id, text, created_at)
             VALUES ('plaza:pt:1', $1, $2, now() - $3::interval)",
        )
        .bind(ana)
        .bind(text)
        .bind(age)
        .execute(&pool)
        .await
        .unwrap();
    };
    old("gone", "30 days 1 minute").await;
    old("last day", "29 days 23 hours 59 minutes").await;
    old("new", "0").await;
    assert_eq!(purge(&pool, Rule::ChatMessages).await, 1);
    let left: Vec<String> = sqlx::query_scalar("SELECT text FROM messages ORDER BY id")
        .fetch_all(&pool)
        .await
        .unwrap();
    assert_eq!(left, ["last day", "new"]);

    // The hourly task runs the job a first time when it starts.
    old("gone", "40 days").await;
    let task = retention::spawn(pool.clone());
    let deadline = tokio::time::Instant::now() + Duration::from_secs(5);
    while stored(&pool).await != 2 {
        assert!(
            tokio::time::Instant::now() < deadline,
            "the retention task did not run"
        );
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    task.abort();
}

// The "1 completed lesson" half of the wait (M3 Task 13; spec 9, open
// question 2: one finished chapter).

/// The chat tests' study settings with the lesson half on, as in
/// production, and a chat wait of `wait`.
fn lesson_settings(wait: Duration) -> Settings {
    Settings {
        new_account_needs_lesson: true,
        new_account_chat_wait: wait,
        // Tests that move the clock past the wait must not hit the idle
        // timeout on the way.
        idle_timeout: wait * 2 + Duration::from_secs(120),
        ..study_settings()
    }
}

/// Says `text` through a study client and returns the next chat frame.
async fn rec_say(rec: &mut Recorder, text: &str) -> ServerMsg {
    rec.send(ClientMsg::Say {
        text: text.to_string(),
    })
    .await;
    next_chat(&mut rec.client).await
}

fn needs_lesson_refused() -> ServerMsg {
    ServerMsg::ChatRefused {
        reason: ChatRefusal::NeedsLesson,
    }
}

#[sqlx::test]
async fn new_account_needs_a_chapter(pool: PgPool) {
    const WAIT: u64 = 60;
    let (_, fresh) = account(&pool, "Fresh", Lang::Pt, 0).await;
    let _clock = pause_clock();
    let clock = hold_the_clock();
    let addr = spawn_server(
        lesson_settings(Duration::from_secs(WAIT)),
        Some(pool.clone()),
    )
    .await;

    // Both halves missing: the wait, with the lesson flagged on it.
    let mut a = join(addr, Some(&fresh), Lang::Pt).await;
    let ChatAccess::NewAccount {
        opens_at,
        needs_lesson: true,
    } = a.access
    else {
        panic!("expected NewAccount with needs_lesson, got {:?}", a.access);
    };
    assert_eq!(
        say_and_read(&mut a, "oi").await,
        ServerMsg::ChatRefused {
            reason: ChatRefusal::NewAccount { opens_at }
        }
    );

    // The wait ends, the lesson is still missing: the server says so on
    // its own, and keeps refusing.
    tokio::time::advance(Duration::from_secs(WAIT)).await;
    assert_eq!(
        next_chat(&mut a.client).await,
        ServerMsg::ChatAccess {
            access: ChatAccess::NeedsLesson
        }
    );
    assert_eq!(say_and_read(&mut a, "oi").await, needs_lesson_refused());
    assert_eq!(stored(&pool).await, 0);
    drop(clock);
}

#[sqlx::test]
async fn chapter_done_opens_chat_after_wait(pool: PgPool) {
    const WAIT: u64 = 24 * 60 * 60;
    let (_, cookie) = account(&pool, "Ana", Lang::En, 0).await;
    let catalog = catalog(&pool, true).await;
    let _clock = pause_clock();
    let clock = hold_the_clock();
    let addr = spawn_study_server(
        lesson_settings(Duration::from_secs(WAIT)),
        Some(pool.clone()),
        Some(catalog),
    )
    .await;
    let player = join(addr, Some(&cookie), Lang::En).await;
    let ChatAccess::NewAccount {
        opens_at,
        needs_lesson: true,
    } = player.access
    else {
        panic!(
            "expected NewAccount with needs_lesson, got {:?}",
            player.access
        );
    };
    let mut rec = Recorder::new(player.client);

    // The chapter is done, the wait is not: only the lesson flag goes.
    assert!(matches!(
        play_rtt_chapter_1(&mut rec).await,
        ServerMsg::ChapterDone { .. }
    ));
    assert_eq!(
        next_chat(&mut rec.client).await,
        ServerMsg::ChatAccess {
            access: ChatAccess::NewAccount {
                opens_at,
                needs_lesson: false
            }
        }
    );
    assert_eq!(
        rec_say(&mut rec, "oi").await,
        ServerMsg::ChatRefused {
            reason: ChatRefusal::NewAccount { opens_at }
        }
    );

    // The wait ends: now both halves are done.
    tokio::time::advance(Duration::from_secs(WAIT)).await;
    assert_eq!(
        next_chat(&mut rec.client).await,
        ServerMsg::ChatAccess {
            access: ChatAccess::Open
        }
    );
    assert!(matches!(
        rec_say(&mut rec, "hello").await,
        ServerMsg::Said { .. }
    ));
    assert_eq!(stored(&pool).await, 1);
    drop(clock);
}

#[sqlx::test]
async fn account_with_messages_keeps_chat(pool: PgPool) {
    // A staging test account that chatted before this rule existed, and
    // never finished a chapter.
    let (veteran, cookie) = account(&pool, "Vera", Lang::Pt, 0).await;
    sqlx::query("INSERT INTO messages (room, account_id, text) VALUES ('plaza:pt:1', $1, 'oi')")
        .bind(veteran)
        .execute(&pool)
        .await
        .unwrap();
    let (_, fresh) = account(&pool, "Fresh", Lang::Pt, 0).await;
    let addr = spawn_server(lesson_settings(Duration::ZERO), Some(pool.clone())).await;

    let mut v = join(addr, Some(&cookie), Lang::Pt).await;
    assert_eq!(v.access, ChatAccess::Open);
    let said = say_and_read(&mut v, "ainda aqui").await;
    assert_eq!(said_text(&said, &v), "ainda aqui");

    // Someone else's messages don't count for a new account.
    let f = join(addr, Some(&fresh), Lang::Pt).await;
    assert_eq!(f.access, ChatAccess::NeedsLesson);
}

#[sqlx::test]
async fn access_frame_updates_after_chapter(pool: PgPool) {
    let (_, cookie) = account(&pool, "Ana", Lang::En, 0).await;
    let catalog = catalog(&pool, true).await;
    let addr = spawn_study_server(
        lesson_settings(Duration::ZERO),
        Some(pool.clone()),
        Some(catalog),
    )
    .await;
    let player = join(addr, Some(&cookie), Lang::En).await;
    assert_eq!(player.access, ChatAccess::NeedsLesson);
    let mut rec = Recorder::new(player.client);
    assert_eq!(rec_say(&mut rec, "oi").await, needs_lesson_refused());

    // Book ch. 11 (tests): the frame must come on this connection, with
    // no reconnect, right after the chapter's progress.
    assert!(matches!(
        play_rtt_chapter_1(&mut rec).await,
        ServerMsg::ChapterDone { .. }
    ));
    assert_eq!(
        next_chat(&mut rec.client).await,
        ServerMsg::ChatAccess {
            access: ChatAccess::Open
        }
    );
    assert!(matches!(
        rec_say(&mut rec, "hello").await,
        ServerMsg::Said { .. }
    ));
}
