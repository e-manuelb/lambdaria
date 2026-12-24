//! Question report logs carry nothing the player wrote or picked, and not
//! who or which question it was (M9 Task 23, ADR 050), also when the
//! database refuses the row and quotes it in its error.

use lambdaria_shared::protocol::{
    ClientMsg, Lang, QuestionCategory, QuestionPlace, QuestionReportRefusal, ServerMsg,
};
use sqlx::PgPool;

use crate::support::capture::capture;
use crate::support::chat::account;
use crate::support::study::{
    catalog, pick_for, qid, spawn_study_server, start, studier, study_settings,
};

#[sqlx::test]
async fn no_text_or_id_in_logs(pool: PgPool) {
    const TEXT: &str = "giraffe-lantern-5520";
    // An id like no other number in the logs.
    sqlx::query("ALTER TABLE accounts ALTER COLUMN id RESTART WITH 7300001")
        .execute(&pool)
        .await
        .unwrap();
    let (id, cookie) = account(&pool, "Anastacia", Lang::En, 0).await;
    // The import names the masters it read, so it runs before the capture.
    let quiz = catalog(&pool, true).await;

    let (_guard, captured) = capture();
    let addr = spawn_study_server(study_settings(), Some(pool.clone()), Some(quiz)).await;
    let (mut rec, ..) = studier(addr, Some(&cookie)).await;
    rec.ask(start("round-trip-time", 1)).await;
    let asked = rec.ask(ClientMsg::NextQuestion).await;
    let (question, pick) = pick_for(&asked, true);
    rec.ask(ClientMsg::AnswerQuestion { question, pick }).await;

    let report = ClientMsg::ReportQuestion {
        place: QuestionPlace::Chapter,
        source: "round-trip-time".to_string(),
        question: qid("c1-q1"),
        category: QuestionCategory::WrongAnswer,
        text: Some(TEXT.to_string()),
    };
    // PostgreSQL's error quotes the whole row it refuses.
    sqlx::query("ALTER TABLE question_reports ADD CONSTRAINT broken CHECK (lang = 'pt')")
        .execute(&pool)
        .await
        .unwrap();
    let failed = ServerMsg::QuestionReportRefused {
        reason: QuestionReportRefusal::Failed,
    };
    assert_eq!(rec.ask(report.clone()).await, failed);
    sqlx::query("ALTER TABLE question_reports DROP CONSTRAINT broken")
        .execute(&pool)
        .await
        .unwrap();
    // Stored, then refused as already open.
    assert_eq!(rec.ask(report.clone()).await, ServerMsg::QuestionReported);
    rec.ask(report).await;
    let stored: i64 =
        sqlx::query_scalar("SELECT count(*) FROM question_reports WHERE details = $1")
            .bind(TEXT)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(stored, 1);
    drop(rec);

    let logs = captured.text();
    assert!(logs.contains("client connected"), "the capture works");
    assert!(
        logs.contains("a question report query failed"),
        "the failure is in the logs:\n{logs}"
    );
    let account = id.to_string();
    for secret in [
        TEXT,
        "Anastacia",
        &account,
        "round-trip-time",
        "c1-q1",
        "wrong_answer",
        "WrongAnswer",
    ] {
        assert!(!logs.contains(secret), "{secret:?} in the logs:\n{logs}");
    }
}
