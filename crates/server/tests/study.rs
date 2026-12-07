//! Study sessions (M3 Task 10, ADR 030): playing chapters, traps,
//! incidents and questions over the WebSocket, judged by the server,
//! against the synthetic fixtures (`crates/content/tests/fixtures` plus
//! `tests/fixtures/study`). Every text is invented (ADR 004).
//!
//! The tests need a PostgreSQL through `DATABASE_URL`, as in
//! `tests/progress.rs`; each gets a fresh database with the migrations
//! applied.
//!
//! Split in two binaries, `study.rs` (playing a chapter) and
//! `study_refusals.rs` (what the server refuses): `#[sqlx::test]` lends
//! every test of a binary its connections from one shared pool of 20, and
//! a test keeps the ones it opened until its runtime ends. Eleven of these
//! tests at once ran that pool dry at cleanup (a 30 s wait, and databases
//! left behind).

use std::time::Duration;

use futures_util::StreamExt;
use lambdaria_server::{Settings, progress};
use lambdaria_shared::content::TechniqueId;
use lambdaria_shared::progress::ChapterProgress;
use lambdaria_shared::protocol::{
    ClientMsg, Lang, RoomKind, ServerMsg, StudyRefusal, TilePos, decode, encode,
};
use sqlx::PgPool;
use tokio_tungstenite::tungstenite::Message;
use tokio_tungstenite::tungstenite::protocol::frame::coding::CloseCode;

mod support;

use support::chat::{
    account, hold_the_clock, next_msg, pause_clock, progress_and_hidden, settings,
};
use support::study::{
    RTT_Q1_RIGHT, RTT_Q3_FILLED, RTT_TRAP_LINE, catalog, m, play_rtt_chapter_1, qid, refused,
    spawn_study_server, studier, study_settings,
};

#[sqlx::test]
async fn question_text_only_when_asked(pool: PgPool) {
    let (_, cookie) = account(&pool, "Ana", Lang::En, 0).await;
    let catalog = catalog(&pool, true).await;
    let addr = spawn_study_server(study_settings(), Some(pool.clone()), Some(catalog)).await;
    let (mut rec, ..) = studier(addr, Some(&cookie)).await;
    play_rtt_chapter_1(&mut rec).await;

    let frames = rec.received();
    // Where each item first appears, by a distinctive line of its text.
    let first = |needle: &str| frames.iter().position(|frame| frame.contains(needle));
    let asked = |id: &str| {
        frames.iter().position(|frame| {
            matches!(decode::<ServerMsg>(frame),
                Ok(ServerMsg::QuestionAsked { id: asked, .. }) if asked == qid(id))
        })
    };
    let opened = frames
        .iter()
        .position(|frame| frame.contains("\"type\":\"slot_opened\""))
        .expect("the trap was opened");
    let cases = [
        ("c1-q1", "What does a round-trip time measure?"),
        ("c1-q2", "Which line makes this RTT negative?"),
        ("c1-q3", "Complete the line so it prints the RTT."),
    ];
    for (id, text) in cases {
        let asked = asked(id).unwrap_or_else(|| panic!("{id} was asked"));
        assert_eq!(first(text), Some(asked), "{id}'s text before it was asked");
    }
    // The trap's code only in `SlotOpened`.
    assert_eq!(first("int timeoutMs = 3;"), Some(opened));
    // Questions are one at a time: question 2 comes after question 1 is
    // answered right.
    assert!(asked("c1-q1") < asked("c1-q2"));
    // Nothing of the other chapter, ever.
    for text in [
        "What does a timeout give you?",
        "login request still waiting",
        "What would have turned this into a clear error?",
    ] {
        assert_eq!(first(text), None, "{text:?} was sent");
    }
}

#[sqlx::test]
async fn no_key_in_any_frame_before_answer(pool: PgPool) {
    let (_, cookie) = account(&pool, "Ana", Lang::En, 0).await;
    let catalog = catalog(&pool, true).await;
    let addr = spawn_study_server(study_settings(), Some(pool.clone()), Some(catalog)).await;
    let (mut rec, ..) = studier(addr, Some(&cookie)).await;
    play_rtt_chapter_1(&mut rec).await;

    let frames = rec.received();
    let msgs: Vec<ServerMsg> = frames
        .iter()
        .map(|frame| decode::<ServerMsg>(frame).unwrap())
        .collect();
    // The right trap answer's frame, and the right answer to c1-q3.
    let trap_solved = msgs
        .iter()
        .position(|msg| matches!(msg, ServerMsg::SlotResult { right: true, .. }))
        .expect("the trap was solved");
    let q3_solved = msgs
        .iter()
        .position(|msg| {
            matches!(msg, ServerMsg::QuestionResult { id, right: true, .. } if *id == qid("c1-q3"))
        })
        .expect("c1-q3 was answered right");
    for (i, (frame, msg)) in frames.iter().zip(&msgs).enumerate() {
        match msg {
            // A line is only in a right trap answer, a filled line only in
            // a right answer.
            ServerMsg::SlotResult { right, line, .. } => {
                assert_eq!(line.is_some(), *right, "{frame}")
            }
            ServerMsg::QuestionResult { right, filled, .. } => {
                assert!(filled.is_none() || *right, "{frame}")
            }
            _ => {}
        }
        if i < trap_solved {
            assert!(
                !frame.contains(&format!("\"line\":{RTT_TRAP_LINE}")),
                "{frame}"
            );
            assert!(
                !frame.contains("the variable is in milliseconds"),
                "the trap's why before it was solved: {frame}"
            );
        }
        if i < q3_solved {
            assert!(!frame.contains(RTT_Q3_FILLED), "{frame}");
        }
        // No study frame has a field for an answer key, ever (a room's
        // name in a `Welcome` has a `key` of its own).
        let study = support::study::is_study(msg);
        for key in ["\"answer\"", "\"key\"", "\"right_option\""] {
            assert!(!(study && frame.contains(key)), "{key} in {frame}");
        }
    }
    let ServerMsg::QuestionResult { filled, .. } = &msgs[q3_solved] else {
        unreachable!()
    };
    assert_eq!(filled.as_deref(), Some(RTT_Q3_FILLED));
    // The right option of c1-q1 is shown, but its place is never said:
    // every asking lists it among the others.
    assert!(frames.iter().any(|frame| frame.contains(RTT_Q1_RIGHT)));
}

#[sqlx::test]
async fn chapter_done_records_progress(pool: PgPool) {
    let (ana, cookie) = account(&pool, "Ana", Lang::En, 0).await;
    let catalog = catalog(&pool, true).await;
    let addr = spawn_study_server(study_settings(), Some(pool.clone()), Some(catalog)).await;
    let (mut rec, ..) = studier(addr, Some(&cookie)).await;

    let done = play_rtt_chapter_1(&mut rec).await;
    assert!(matches!(
        done,
        ServerMsg::ChapterDone {
            chapter: 1,
            master_done: true,
            ..
        }
    ));
    // A fresh snapshot follows.
    let ServerMsg::Progress { progress: view } = rec.next().await else {
        panic!("expected the progress after ChapterDone");
    };
    let expected = ChapterProgress {
        required_done: 1,
        extra_done: false,
    };
    assert_eq!(view.progress.chapters[&m("round-trip-time")], expected);
    let stored = progress::load(&pool, ana).await.unwrap();
    assert_eq!(stored.chapters[&m("round-trip-time")], expected);
    // The session is over.
    assert_eq!(
        rec.ask(ClientMsg::FinishChapter).await,
        refused(StudyRefusal::NoSession)
    );
}

#[sqlx::test]
async fn master_done_gives_techniques(pool: PgPool) {
    let (_, cookie) = account(&pool, "Ana", Lang::En, 0).await;
    let catalog = catalog(&pool, true).await;
    let addr = spawn_study_server(study_settings(), Some(pool.clone()), Some(catalog)).await;
    let (mut rec, ..) = studier(addr, Some(&cookie)).await;

    // round-trip-time has one required chapter: finishing it finishes the
    // master and gives both its techniques.
    assert_eq!(
        play_rtt_chapter_1(&mut rec).await,
        ServerMsg::ChapterDone {
            master: m("round-trip-time"),
            chapter: 1,
            master_done: true,
            techniques: vec![
                TechniqueId::new("measure-rtt").unwrap(),
                TechniqueId::new("set-timeouts").unwrap(),
            ],
        }
    );
    rec.next().await; // the progress snapshot
    // Taken again: still done, nothing new in the backpack.
    assert_eq!(
        play_rtt_chapter_1(&mut rec).await,
        ServerMsg::ChapterDone {
            master: m("round-trip-time"),
            chapter: 1,
            master_done: true,
            techniques: Vec::new(),
        }
    );
}

#[sqlx::test]
async fn study_flood_closes_with_1008(pool: PgPool) {
    // The limit runs on the real clock, so the flood is judged after
    // 500 ms instead of 5 s to keep the test short.
    let quick = Settings {
        over_limit_close_after: Duration::from_millis(500),
        ..settings()
    };
    let catalog = catalog(&pool, true).await;
    let addr = spawn_study_server(quick, Some(pool.clone()), Some(catalog)).await;
    let (mut rec, ..) = studier(addr, None).await;

    // A burst of 30: the bucket (5 a second, 10 at once) answers about
    // ten and refuses the rest with `SlowDown`.
    for _ in 0..30 {
        rec.send(ClientMsg::NextQuestion).await;
    }
    let mut no_session = 0;
    let mut slow_down = 0;
    for _ in 0..30 {
        match rec.next().await {
            ServerMsg::StudyRefused {
                reason: StudyRefusal::NoSession,
            } => no_session += 1,
            ServerMsg::StudyRefused {
                reason: StudyRefusal::SlowDown,
            } => slow_down += 1,
            other => panic!("unexpected {other:?}"),
        }
    }
    assert!(
        (10..=12).contains(&no_session),
        "the bucket lets 10 through, plus what refills while the burst is sent; got {no_session}"
    );
    assert_eq!(no_session + slow_down, 30);

    // Keep flooding: the server closes the connection with 1008.
    let started = std::time::Instant::now();
    loop {
        assert!(started.elapsed() < Duration::from_secs(5), "never closed");
        let _ = futures_util::SinkExt::send(
            &mut rec.client,
            Message::text(encode(&ClientMsg::NextQuestion)),
        )
        .await;
        match tokio::time::timeout(Duration::from_millis(20), rec.client.next()).await {
            Ok(Some(Ok(Message::Close(Some(frame))))) => {
                assert_eq!(frame.code, CloseCode::Policy);
                break;
            }
            Ok(Some(Ok(_))) | Err(_) => {}
            Ok(other) => panic!("expected a close frame, got {other:?}"),
        }
    }
    // Nothing was saved.
    let (rows,): (i64,) = sqlx::query_as("SELECT count(*) FROM progress_chapters")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(rows, 0);
}

/// The study room's door on the plaza (as in `tests/chat.rs`).
const STUDY_DOOR: TilePos = TilePos { x: 10, y: 12 };
/// One walking step at 4 tiles a second.
const STEP: Duration = Duration::from_millis(250);

/// Board row 357: the progress a door sends after its `Welcome` is the
/// one stored, not the one read when the connection opened. Another tab's
/// save, written straight to the database after this connection read its
/// progress, must show up too: only a reload after the save finds it.
#[sqlx::test]
async fn progress_after_door_is_fresh(pool: PgPool) {
    let (ana, cookie) = account(&pool, "Ana", Lang::En, 0).await;
    let catalog = catalog(&pool, true).await;
    let _clock = pause_clock();
    let clock = hold_the_clock();
    let addr = spawn_study_server(study_settings(), Some(pool.clone()), Some(catalog)).await;
    let (mut rec, me, progress) = studier(addr, Some(&cookie)).await;
    assert_eq!(progress.map(|view| view.progress.chapters.len()), Some(0));

    // "Another tab" finishes a chapter of a different master. This
    // connection's cached copy knows nothing of it.
    let other_tab = ChapterProgress {
        required_done: 2,
        extra_done: false,
    };
    progress::save_chapters(&pool, ana, &m("other-tab-master"), other_tab, false)
        .await
        .unwrap();

    play_rtt_chapter_1(&mut rec).await;
    let ServerMsg::Progress { progress: saved } = rec.next().await else {
        panic!("expected the progress after ChapterDone");
    };
    // What the database holds now: both masters.
    let stored = progress::load(&pool, ana).await.unwrap();
    assert_eq!(stored.chapters.len(), 2);
    assert_eq!(saved.progress, stored);

    // Walk to the study room's door and go in.
    rec.send(ClientMsg::MoveTo { to: STUDY_DOOR }).await;
    loop {
        if let ServerMsg::Walk { id, path } = next_msg(&mut rec.client).await
            && id == me
        {
            tokio::time::advance(STEP * path.len() as u32).await;
            break;
        }
    }
    rec.send(ClientMsg::UseDoor).await;
    loop {
        if let ServerMsg::Welcome { room, .. } = next_msg(&mut rec.client).await {
            assert_eq!(room.key, RoomKind::StudyRoom);
            break;
        }
    }
    assert!(matches!(
        next_msg(&mut rec.client).await,
        ServerMsg::ChatAccess { .. }
    ));
    let (progress, _) = progress_and_hidden(&mut rec.client).await;
    assert_eq!(progress.map(|view| view.progress), Some(stored));
    drop(clock);
    pool.close().await;
}
