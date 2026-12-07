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

use lambdaria_server::clock::Clock;
use std::time::Duration;

use futures_util::StreamExt;
use lambdaria_server::{Settings, progress};
use lambdaria_shared::content::TechniqueId;
use lambdaria_shared::lesson::{PanelKindView, PanelView};
use lambdaria_shared::progress::ChapterProgress;
use lambdaria_shared::protocol::{
    ClientMsg, DIAGONAL_STEP_MS, Lang, RoomKind, ServerMsg, SlotView, StudyRefusal, TilePos,
    decode, encode,
};
use sqlx::PgPool;
use tokio_tungstenite::tungstenite::Message;
use tokio_tungstenite::tungstenite::protocol::frame::coding::CloseCode;

mod support;

use support::chat::{
    account, hold_the_clock, next_msg, pause_clock, progress_and_hidden, settings,
};
use support::study::{
    RTT_Q1_RIGHT, RTT_Q3_FILLED, RTT_TRAP_HINT, RTT_TRAP_LINE, RTT_TRAP_PANEL_TEXTS,
    answer_rtt_chapter_1, catalog, m, play_rtt_chapter_1, qid, refused, slot, spawn_study_server,
    start, studier, study_settings,
};

/// The first review of a master finished now, by the system clock.
fn first_review() -> Option<progress::FirstReview> {
    Some(progress::FirstReview {
        now: Clock::System.now_secs(),
        day: Duration::from_secs(86_400),
    })
}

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
    // The trap's code only in `SlotOpened`, and its panels with it.
    assert_eq!(first("int timeoutMs = 3;"), Some(opened));
    for text in RTT_TRAP_PANEL_TEXTS {
        assert_eq!(first(text), Some(opened), "{text:?} before the trap");
    }
    // No question's text rides along in the trap's frame or its panels.
    for (_, text) in cases {
        assert!(
            !frames[opened].contains(text),
            "{text:?} in {}",
            frames[opened]
        );
    }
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
    // The first wrong trap answer, the only frame that may bring the hint.
    let trap_wrong = msgs
        .iter()
        .position(|msg| matches!(msg, ServerMsg::SlotResult { right: false, .. }))
        .expect("the trap was answered wrong first");
    for (i, (frame, msg)) in frames.iter().zip(&msgs).enumerate() {
        if let ServerMsg::SlotOpened { view, .. } = msg {
            // The trap came with its panels, and the frame that carries
            // them has no field for a line, a key, a hint or a why.
            let SlotView::Trap { panels, .. } = view else {
                panic!("expected the trap, got {view:?}");
            };
            assert_eq!(panels.len(), 2, "{frame}");
            for key in ["\"line\"", "\"answer\"", "\"hint\"", "\"why\"", "\"right\""] {
                assert!(!frame.contains(key), "{key} in {frame}");
            }
        }
        if i < trap_wrong {
            assert!(!frame.contains(RTT_TRAP_HINT), "the hint early: {frame}");
        }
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
async fn slot_opened_carries_panels(pool: PgPool) {
    let (_, cookie) = account(&pool, "Ana", Lang::En, 0).await;
    let catalog = catalog(&pool, true).await;
    let addr = spawn_study_server(study_settings(), Some(pool.clone()), Some(catalog)).await;
    let (mut rec, ..) = studier(addr, Some(&cookie)).await;

    rec.ask(start("round-trip-time", 1)).await;
    let opened = rec
        .ask(ClientMsg::OpenSlot {
            slot: slot("c1-trap-1"),
        })
        .await;
    let ServerMsg::SlotOpened {
        view: SlotView::Trap { panels, .. },
        ..
    } = opened
    else {
        panic!("expected the trap, got {opened:?}");
    };
    // The trap's two panels, in the content's order and in English.
    let expected = vec![
        PanelView {
            title: Some("Time units".to_string()),
            caption: None,
            content: PanelKindView::Table {
                header: vec!["Unit".to_string(), "Per second".to_string()],
                rows: vec![
                    vec!["ms".to_string(), "1000".to_string()],
                    vec!["s".to_string(), "1".to_string()],
                ],
            },
        },
        PanelView {
            title: None,
            caption: Some("Read the name before the number.".to_string()),
            content: PanelKindView::List {
                items: vec![
                    "A name can carry its unit.".to_string(),
                    "A number alone carries none.".to_string(),
                ],
            },
        },
    ];
    assert_eq!(panels.len(), 2);
    assert_eq!(panels, expected);
}

/// PR #123 sent panels with each slot, but only a trap's were checked.
/// The fixture's incident (`c2-incident-1`, in the extra chapter of
/// round-trip-time) has a panel too, and `SlotOpened` must carry it.
#[sqlx::test]
async fn incident_slot_carries_panels(pool: PgPool) {
    let (ana, cookie) = account(&pool, "Ana", Lang::En, 0).await;
    let catalog = catalog(&pool, true).await;
    // The extra chapter needs chapter 1 done.
    let done = ChapterProgress {
        required_done: 1,
        extra_done: false,
    };
    progress::save_chapters(&pool, ana, &m("round-trip-time"), done, first_review())
        .await
        .unwrap();
    let addr = spawn_study_server(study_settings(), Some(pool.clone()), Some(catalog)).await;
    let (mut rec, ..) = studier(addr, Some(&cookie)).await;

    assert!(matches!(
        rec.ask(start("round-trip-time", 2)).await,
        ServerMsg::ChapterStarted { chapter: 2, .. }
    ));
    let opened = rec
        .ask(ClientMsg::OpenSlot {
            slot: slot("c2-incident-1"),
        })
        .await;
    let ServerMsg::SlotOpened {
        view: SlotView::Incident { panels, .. },
        ..
    } = opened
    else {
        panic!("expected the incident, got {opened:?}");
    };
    // The incident's panel, in English.
    let expected = vec![PanelView {
        title: Some("Waiting without a limit".to_string()),
        caption: None,
        content: PanelKindView::List {
            items: vec![
                "The request was sent.".to_string(),
                "Nothing said when to stop waiting.".to_string(),
            ],
        },
    }];
    assert_eq!(panels, expected);
    // Like a trap's, the incident's frame has no key, hint or why.
    let frame = rec.received().last().copied().unwrap_or_default();
    for key in ["\"answer\"", "\"hint\"", "\"why\"", "\"right\""] {
        assert!(!frame.contains(key), "{key} in {frame}");
    }
}

/// Board row 359: `StartChapter` reads an account's progress again. A
/// chapter saved by "another tab", straight to the database after this
/// connection read its progress, must count: chapter 2 of round-trip-time
/// is the extra one, which needs chapter 1 done. Only the reload in the
/// `StartChapter` arm finds that save; without it this start is refused
/// with `OutOfOrder`.
#[sqlx::test]
async fn start_chapter_reads_progress_again(pool: PgPool) {
    let (ana, cookie) = account(&pool, "Ana", Lang::En, 0).await;
    let catalog = catalog(&pool, true).await;
    let addr = spawn_study_server(study_settings(), Some(pool.clone()), Some(catalog)).await;
    let (mut rec, _, progress) = studier(addr, Some(&cookie)).await;
    // The connection read its progress: nothing done yet.
    assert_eq!(progress.map(|view| view.progress.chapters.len()), Some(0));

    let other_tab = ChapterProgress {
        required_done: 1,
        extra_done: false,
    };
    progress::save_chapters(&pool, ana, &m("round-trip-time"), other_tab, first_review())
        .await
        .unwrap();

    assert!(matches!(
        rec.ask(start("round-trip-time", 2)).await,
        ServerMsg::ChapterStarted { chapter: 2, .. }
    ));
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

/// Renames the `progress_chapters` table away (`gone = true`) or back, so
/// the server's writes to it fail with a database error meanwhile (the
/// technique `tests/review.rs` uses for `reviews`).
async fn break_chapters(pool: &PgPool, gone: bool) {
    let sql = if gone {
        "ALTER TABLE progress_chapters RENAME TO progress_chapters_gone"
    } else {
        "ALTER TABLE progress_chapters_gone RENAME TO progress_chapters"
    };
    sqlx::query(sql).execute(pool).await.unwrap();
}

/// A database error while saving a finished chapter is a server error,
/// not silence (board row 380). The chapter stays going on, so
/// `FinishChapter` works once the database is back.
#[sqlx::test]
async fn finish_database_error_is_a_server_error(pool: PgPool) {
    let (ana, cookie) = account(&pool, "Ana", Lang::En, 0).await;
    let catalog = catalog(&pool, true).await;
    let addr = spawn_study_server(study_settings(), Some(pool.clone()), Some(catalog)).await;
    let (mut rec, ..) = studier(addr, Some(&cookie)).await;

    answer_rtt_chapter_1(&mut rec).await;
    break_chapters(&pool, true).await;
    assert_eq!(
        rec.ask(ClientMsg::FinishChapter).await,
        refused(StudyRefusal::ServerError)
    );
    break_chapters(&pool, false).await;
    // Nothing was recorded.
    let stored = progress::load(&pool, ana).await.unwrap();
    assert!(!stored.chapters.contains_key(&m("round-trip-time")));

    // The session stayed: finishing again records the chapter.
    let done = rec.ask(ClientMsg::FinishChapter).await;
    assert!(
        matches!(done, ServerMsg::ChapterDone { chapter: 1, .. }),
        "{done:?}"
    );
    let stored = progress::load(&pool, ana).await.unwrap();
    assert_eq!(stored.chapters[&m("round-trip-time")].required_done, 1);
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
            receipt: None,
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
            receipt: None,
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
    progress::save_chapters(&pool, ana, &m("other-tab-master"), other_tab, None)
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
            // A diagonal step takes longer than a straight one (ADR 032), so
            // wait as if every step were diagonal: the walk is surely over.
            tokio::time::advance(Duration::from_millis(DIAGONAL_STEP_MS) * path.len() as u32).await;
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
