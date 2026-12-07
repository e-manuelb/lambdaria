//! What the server refuses in a study session (M3 Task 10, ADR 030),
//! with the right reason and no change: a locked island, a guest beyond
//! the first island, a chapter out of order, an answer to something not
//! asked, and a version without the quiz. Against the synthetic fixtures
//! (`crates/content/tests/fixtures` plus `tests/fixtures/study`); every
//! text is invented (ADR 004).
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
use lambdaria_server::progress;
use lambdaria_shared::content::BossId;
use lambdaria_shared::protocol::{ClientMsg, Lang, Pick, ServerMsg, StudyRefusal, decode};
use sqlx::PgPool;

mod support;

use support::chat::account;
use support::study::{
    RTT_TRAP_LINE, catalog, play_rtt_chapter_1, qid, refused, slot, spawn_study_server, start,
    studier, study_settings,
};

#[sqlx::test]
async fn start_on_locked_island_is_refused(pool: PgPool) {
    let (_, cookie) = account(&pool, "Ana", Lang::En, 0).await;
    let catalog = catalog(&pool, true).await;
    let addr = spawn_study_server(study_settings(), Some(pool.clone()), Some(catalog)).await;
    let (mut rec, ..) = studier(addr, Some(&cookie)).await;

    // Algorithms opens only after the Networking boss.
    assert_eq!(
        rec.ask(start("sorting", 1)).await,
        refused(StudyRefusal::Locked)
    );
    // A master or a chapter that does not exist is locked too.
    assert_eq!(
        rec.ask(start("no-such-master", 1)).await,
        refused(StudyRefusal::Locked)
    );
    assert_eq!(
        rec.ask(start("round-trip-time", 9)).await,
        refused(StudyRefusal::Locked)
    );
    // Once the boss is beaten, it opens.
    progress::save_victory(&pool, account_id(&pool, "Ana").await, &boss("lag-wraith"))
        .await
        .unwrap();
    assert!(matches!(
        rec.ask(start("sorting", 1)).await,
        ServerMsg::ChapterStarted { .. }
    ));
}

#[sqlx::test]
async fn guest_beyond_first_island_gets_sign_in(pool: PgPool) {
    let catalog = catalog(&pool, true).await;
    let addr = spawn_study_server(study_settings(), Some(pool.clone()), Some(catalog)).await;
    let (mut rec, ..) = studier(addr, None).await;

    assert_eq!(
        rec.ask(start("sorting", 1)).await,
        refused(StudyRefusal::SignInToPlay)
    );
    // The first island is a guest's.
    assert!(matches!(
        rec.ask(start("round-trip-time", 1)).await,
        ServerMsg::ChapterStarted { .. }
    ));
    // A guest finishes a chapter (its `ChapterDone` carries a receipt,
    // tests/receipts.rs), and gets no progress snapshot: nothing is
    // stored.
    let done = play_rtt_chapter_1(&mut rec).await;
    assert!(matches!(done, ServerMsg::ChapterDone { .. }), "{done:?}");
    rec.send(ClientMsg::Ping { nonce: 9 }).await;
    loop {
        let frame = tokio::time::timeout(Duration::from_secs(2), rec.client.next())
            .await
            .unwrap()
            .unwrap()
            .unwrap();
        let msg: ServerMsg = decode(frame.to_text().unwrap()).unwrap();
        match msg {
            ServerMsg::Pong { nonce: 9 } => break,
            ServerMsg::Progress { .. } => panic!("a guest got a progress snapshot"),
            _ => {}
        }
    }
    let (rows,): (i64,) = sqlx::query_as("SELECT count(*) FROM progress_chapters")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(rows, 0);
}

#[sqlx::test]
async fn chapter_out_of_order_is_refused(pool: PgPool) {
    let (_, cookie) = account(&pool, "Ana", Lang::En, 0).await;
    let catalog = catalog(&pool, true).await;
    let addr = spawn_study_server(study_settings(), Some(pool.clone()), Some(catalog)).await;
    let (mut rec, ..) = studier(addr, Some(&cookie)).await;

    // Chapter 2 of round-trip-time is the extra one: it needs chapter 1.
    assert_eq!(
        rec.ask(start("round-trip-time", 2)).await,
        refused(StudyRefusal::OutOfOrder)
    );
    // Finishing before everything is answered is refused, and keeps the
    // session.
    rec.ask(start("round-trip-time", 1)).await;
    assert_eq!(
        rec.ask(ClientMsg::FinishChapter).await,
        refused(StudyRefusal::OutOfOrder)
    );
    assert!(matches!(
        rec.ask(ClientMsg::NextQuestion).await,
        ServerMsg::QuestionAsked { .. }
    ));
    // The next question only after this one is answered right.
    assert_eq!(
        rec.ask(ClientMsg::NextQuestion).await,
        refused(StudyRefusal::OutOfOrder)
    );
    let done = play_rtt_chapter_1(&mut rec).await;
    assert!(matches!(done, ServerMsg::ChapterDone { .. }), "{done:?}");
    // Now the extra chapter may start.
    rec.next().await; // the progress snapshot
    assert!(matches!(
        rec.ask(start("round-trip-time", 2)).await,
        ServerMsg::ChapterStarted { .. }
    ));
}

#[sqlx::test]
async fn answer_to_unasked_question_is_refused(pool: PgPool) {
    let (ana, cookie) = account(&pool, "Ana", Lang::En, 0).await;
    let catalog = catalog(&pool, true).await;
    let addr = spawn_study_server(study_settings(), Some(pool.clone()), Some(catalog)).await;
    let (mut rec, ..) = studier(addr, Some(&cookie)).await;

    // No chapter going on.
    for msg in [
        ClientMsg::NextQuestion,
        ClientMsg::FinishChapter,
        ClientMsg::OpenSlot {
            slot: slot("c1-trap-1"),
        },
        ClientMsg::AnswerQuestion {
            question: qid("c1-q1"),
            pick: Pick::Option(0),
        },
    ] {
        assert_eq!(rec.ask(msg).await, refused(StudyRefusal::NoSession));
    }

    rec.ask(start("round-trip-time", 1)).await;
    // Nothing asked yet.
    assert_eq!(
        rec.ask(ClientMsg::AnswerQuestion {
            question: qid("c1-q1"),
            pick: Pick::Option(1),
        })
        .await,
        refused(StudyRefusal::NotAsked)
    );
    // A slot not opened, and one of another chapter.
    assert_eq!(
        rec.ask(ClientMsg::AnswerSlot {
            slot: slot("c1-trap-1"),
            pick: Pick::Line(RTT_TRAP_LINE),
        })
        .await,
        refused(StudyRefusal::NotAsked)
    );
    assert_eq!(
        rec.ask(ClientMsg::OpenSlot {
            slot: slot("c2-incident-1"),
        })
        .await,
        refused(StudyRefusal::NotAsked)
    );
    // Question 1 is asked: an answer to question 2 is refused.
    rec.ask(ClientMsg::NextQuestion).await;
    assert_eq!(
        rec.ask(ClientMsg::AnswerQuestion {
            question: qid("c1-q2"),
            pick: Pick::Line(4),
        })
        .await,
        refused(StudyRefusal::NotAsked)
    );
    // Leaving drops the session; nothing was saved.
    rec.send(ClientMsg::LeaveStudy).await;
    assert_eq!(
        rec.ask(ClientMsg::NextQuestion).await,
        refused(StudyRefusal::NoSession)
    );
    assert!(
        progress::load(&pool, ana)
            .await
            .unwrap()
            .chapters
            .is_empty()
    );
}

#[sqlx::test]
async fn lessons_only_gives_assessment_unavailable(pool: PgPool) {
    let (_, cookie) = account(&pool, "Ana", Lang::En, 0).await;
    let catalog = catalog(&pool, false).await;
    let addr = spawn_study_server(study_settings(), Some(pool.clone()), Some(catalog)).await;
    let (mut rec, ..) = studier(addr, Some(&cookie)).await;
    assert_eq!(
        rec.ask(start("round-trip-time", 1)).await,
        refused(StudyRefusal::AssessmentUnavailable)
    );

    // No content at all: the same.
    let addr = spawn_study_server(study_settings(), Some(pool.clone()), None).await;
    let (mut rec, ..) = studier(addr, None).await;
    assert_eq!(
        rec.ask(start("round-trip-time", 1)).await,
        refused(StudyRefusal::AssessmentUnavailable)
    );
}

async fn account_id(pool: &PgPool, name: &str) -> i64 {
    let (id,): (i64,) = sqlx::query_as("SELECT id FROM accounts WHERE display_name = $1")
        .bind(name)
        .fetch_one(pool)
        .await
        .unwrap();
    id
}

fn boss(id: &str) -> BossId {
    BossId::new(id).unwrap()
}
