//! Track variants through the real server (C1 Task 4, ADR 035): the
//! account's track, stored at first login (M2), picks the trap, incident
//! and question variants it is asked; a guest gets the originals. The
//! content is the content crate's synthetic `variants` fixture and its
//! `variants-quiz` half. `study.rs` (the session's unit tests) covers the
//! judging and the language-bound chapters.
//!
//! `#[sqlx::test]` lends each test a fresh database and needs
//! `DATABASE_URL`.

use lambdaria_server::content::import;
use lambdaria_server::content::store::ContentStore;
use lambdaria_shared::protocol::{ClientMsg, Lang, Pick, QuestionView, ServerMsg, SlotView};
use sqlx::PgPool;

mod support;

use support::chat::account;
use support::content::fixtures;
use support::study::{
    Recorder, qid, shown_at, slot, spawn_study_server, start, studier, study_settings,
};

/// What a player is shown of chapter 1 of `cents`: the trap's code and
/// language, the incident's options and the options of question `c1-q2`.
async fn chapter_1(rec: &mut Recorder) -> (String, String, Vec<String>, Vec<String>) {
    let started = rec.ask(start("cents", 1)).await;
    assert!(
        matches!(&started, ServerMsg::ChapterStarted { slots, questions: 3, .. }
            if *slots == [slot("c1-trap"), slot("c1-incident")]),
        "{started:?}"
    );
    let trap = rec
        .ask(ClientMsg::OpenSlot {
            slot: slot("c1-trap"),
        })
        .await;
    let ServerMsg::SlotOpened {
        view: SlotView::Trap { code, lang, .. },
        ..
    } = trap
    else {
        panic!("expected the trap, got {trap:?}");
    };
    let incident = rec
        .ask(ClientMsg::OpenSlot {
            slot: slot("c1-incident"),
        })
        .await;
    let ServerMsg::SlotOpened {
        view: SlotView::Incident { options, .. },
        ..
    } = incident
    else {
        panic!("expected the incident, got {incident:?}");
    };
    // `c1-q1` first: answered right, so `c1-q2` comes next.
    let asked = rec.ask(ClientMsg::NextQuestion).await;
    let pick = shown_at(&asked, "no cent gets lost");
    rec.ask(ClientMsg::AnswerQuestion {
        question: qid("c1-q1"),
        pick: Pick::Option(pick),
    })
    .await;
    let asked = rec.ask(ClientMsg::NextQuestion).await;
    let ServerMsg::QuestionAsked {
        id,
        view: QuestionView::Choice { options: q2, .. },
        ..
    } = asked
    else {
        panic!("expected c1-q2, got {asked:?}");
    };
    assert_eq!(id, qid("c1-q2"), "the variant keeps its question's id");
    let mut q2 = q2;
    q2.sort();
    (code, lang, options, q2)
}

#[sqlx::test]
async fn rust_account_is_asked_its_track_variant(pool: PgPool) {
    let fixtures = fixtures();
    import::run(
        &pool,
        &fixtures.join("variants"),
        Some(&fixtures.join("variants-quiz")),
        None,
    )
    .await
    .expect("the variant fixtures import");
    let catalog = ContentStore::load_active(&pool)
        .await
        .expect("the catalog loads");
    // The test accounts are made on the Rust track; Bia moves to Java.
    let (_, rust) = account(&pool, "Ana", Lang::En, 0).await;
    let (bia, java) = account(&pool, "Bia", Lang::En, 0).await;
    sqlx::query("UPDATE accounts SET track = 'java' WHERE id = $1")
        .bind(bia)
        .execute(&pool)
        .await
        .unwrap();
    let addr = spawn_study_server(study_settings(), Some(pool.clone()), Some(catalog)).await;

    let (mut rec, ..) = studier(addr, Some(&rust)).await;
    let (code, lang, incident, q2) = chapter_1(&mut rec).await;
    assert!(code.starts_with("fn main()"), "{code}");
    assert_eq!(lang, "rust");
    assert_eq!(incident.len(), 3);
    assert_eq!(q2, ["150", "275", "425", "nothing"]);

    // A Java account and a guest: the originals, as before variants.
    for cookie in [Some(java.as_str()), None] {
        let (mut rec, ..) = studier(addr, cookie).await;
        let (code, lang, incident, q2) = chapter_1(&mut rec).await;
        assert!(code.starts_with("long a = 150;"), "{code}");
        assert_eq!(lang, "java");
        assert_eq!(incident.len(), 2);
        assert_eq!(q2, ["150", "275", "425"]);
    }
}
