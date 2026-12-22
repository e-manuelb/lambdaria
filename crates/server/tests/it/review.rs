//! Spaced review (M3 Task 12, ADR 031): the ladder of 3, 7, 30 and 90
//! days, played over the WebSocket against the synthetic fixtures, with
//! the server's clock held still and moved by hand (`Clock::manual`).
//!
//! The tests need a PostgreSQL through `DATABASE_URL`, as in
//! `tests/it/study.rs`; each gets a fresh database with the migrations
//! applied. The ladder itself is unit-tested in `shared::review`, and the
//! draw from different chapters in the server's `study.rs`.

use axum::body::Body;
use axum::http::{Request, StatusCode, header};
use lambdaria_server::clock::Clock;
use lambdaria_server::progress::FirstReview;
use lambdaria_server::{Settings, app_with, progress};
use lambdaria_shared::progress::ChapterProgress;
use lambdaria_shared::protocol::{ClientMsg, Lang, Pick, ServerMsg, StudyRefusal};
use sqlx::PgPool;
use tower::ServiceExt;

use crate::support::chat::{CLIENT_ORIGIN, account, settings};
use crate::support::study::{
    RTT_Q1_RIGHT, RTT_Q1_WRONG, RTT_Q2_LINE, RTT_Q3_RIGHT, RTT_Q3_WRONG, Recorder, catalog, m,
    play_rtt_chapter_1, qid, refused, shown_at, spawn_study_server, studier, study_settings,
};

const DAY: u64 = 86_400;
/// 2027-01-01T00:00:00Z: where every test's clock starts.
const START: u64 = 1_798_761_600;

/// The study settings, with the server's clock held at [`START`].
fn at_start() -> (Settings, Clock) {
    let clock = Clock::manual(START);
    let settings = Settings {
        clock: clock.clone(),
        ..study_settings()
    };
    (settings, clock)
}

fn start_review(master: &str) -> ClientMsg {
    ClientMsg::StartReview { master: m(master) }
}

/// The review's stored step, due time (UTC seconds) and flag.
async fn stored(pool: &PgPool, account: i64, master: &str) -> Option<(i16, i64, bool)> {
    sqlx::query_as(
        "SELECT step, extract(epoch FROM due_at)::bigint, needs_review
         FROM reviews WHERE account_id = $1 AND master_id = $2",
    )
    .bind(account)
    .bind(master)
    .fetch_optional(pool)
    .await
    .unwrap()
}

/// Finishes `round-trip-time` (one required chapter) and reads the
/// `ChapterDone` and the progress after it.
async fn finish_rtt(rec: &mut Recorder) {
    let done = play_rtt_chapter_1(rec).await;
    assert!(
        matches!(
            done,
            ServerMsg::ChapterDone {
                master_done: true,
                ..
            }
        ),
        "{done:?}"
    );
    let progress = rec.next().await;
    assert!(
        matches!(progress, ServerMsg::Progress { .. }),
        "{progress:?}"
    );
}

/// The pick for the question `asked`: right or wrong, from the fixture.
fn pick_for(asked: &ServerMsg, right: bool) -> (lambdaria_shared::content::QuestionId, Pick) {
    let ServerMsg::QuestionAsked { id, .. } = asked else {
        panic!("expected a question, got {asked:?}");
    };
    let pick = match (id.as_str(), right) {
        ("c1-q1", true) => Pick::Option(shown_at(asked, RTT_Q1_RIGHT)),
        ("c1-q1", false) => Pick::Option(shown_at(asked, RTT_Q1_WRONG)),
        ("c1-q2", true) => Pick::Line(RTT_Q2_LINE),
        ("c1-q2", false) => Pick::Line(1),
        ("c1-q3", true) => Pick::Option(shown_at(asked, RTT_Q3_RIGHT)),
        ("c1-q3", false) => Pick::Option(shown_at(asked, RTT_Q3_WRONG)),
        (other, _) => panic!("a review of round-trip-time asked {other}"),
    };
    (id.clone(), pick)
}

/// Plays the review that just started to its end, with `wrong` wrong
/// answers to the first question, and returns the `ReviewDone` and the
/// progress that follows it. Checks the questions are those of the
/// required chapter, each once.
async fn play_review(rec: &mut Recorder, wrong: usize) -> (ServerMsg, ServerMsg) {
    let mut asked_ids = Vec::new();
    for n in 0..3 {
        let mut asked = rec.ask(ClientMsg::NextQuestion).await;
        if n == 0 {
            for _ in 0..wrong {
                let (question, pick) = pick_for(&asked, false);
                let result = rec.ask(ClientMsg::AnswerQuestion { question, pick }).await;
                assert!(
                    matches!(result, ServerMsg::QuestionResult { right: false, .. }),
                    "{result:?}"
                );
                // The same question, asked again.
                asked = rec.next().await;
            }
        }
        let (question, pick) = pick_for(&asked, true);
        asked_ids.push(question.clone());
        let result = rec.ask(ClientMsg::AnswerQuestion { question, pick }).await;
        assert!(
            matches!(result, ServerMsg::QuestionResult { right: true, .. }),
            "{result:?}"
        );
    }
    asked_ids.sort();
    // Never the extra chapter's c2-q1.
    assert_eq!(asked_ids, [qid("c1-q1"), qid("c1-q2"), qid("c1-q3")]);
    let done = rec.next().await;
    let progress = rec.next().await;
    (done, progress)
}

/// Answers the review that just started right, all but its last
/// question, and returns the right answer to that last one, not sent yet.
async fn all_but_last_answer(rec: &mut Recorder) -> ClientMsg {
    for _ in 0..2 {
        let asked = rec.ask(ClientMsg::NextQuestion).await;
        let (question, pick) = pick_for(&asked, true);
        let result = rec.ask(ClientMsg::AnswerQuestion { question, pick }).await;
        assert!(
            matches!(result, ServerMsg::QuestionResult { right: true, .. }),
            "{result:?}"
        );
    }
    let asked = rec.ask(ClientMsg::NextQuestion).await;
    let (question, pick) = pick_for(&asked, true);
    ClientMsg::AnswerQuestion { question, pick }
}

/// Renames the `reviews` table away (`gone = true`) or back, so the
/// server's reads and writes of it fail with a database error meanwhile.
async fn break_reviews(pool: &PgPool, gone: bool) {
    let sql = if gone {
        "ALTER TABLE reviews RENAME TO reviews_gone"
    } else {
        "ALTER TABLE reviews_gone RENAME TO reviews"
    };
    sqlx::query(sql).execute(pool).await.unwrap();
}

fn reviews_due(msg: &ServerMsg) -> Vec<String> {
    match msg {
        ServerMsg::Progress { progress } => progress
            .reviews_due
            .iter()
            .map(|id| id.as_str().to_string())
            .collect(),
        other => panic!("expected Progress, got {other:?}"),
    }
}

#[sqlx::test]
async fn first_review_three_days_after_master_done(pool: PgPool) {
    let (ana, cookie) = account(&pool, "Ana", Lang::En, 0).await;
    let catalog = catalog(&pool, true).await;
    let (settings, clock) = at_start();
    let addr = spawn_study_server(settings, Some(pool.clone()), Some(catalog)).await;
    let (mut rec, ..) = studier(addr, Some(&cookie)).await;

    finish_rtt(&mut rec).await;
    assert_eq!(
        stored(&pool, ana, "round-trip-time").await,
        Some((0, (START + 3 * DAY) as i64, false))
    );
    // Not before the third day...
    assert_eq!(
        rec.ask(start_review("round-trip-time")).await,
        refused(StudyRefusal::OutOfOrder)
    );
    clock.advance(3 * DAY - 1);
    assert_eq!(
        rec.ask(start_review("round-trip-time")).await,
        refused(StudyRefusal::OutOfOrder)
    );
    // ...and from then on.
    clock.advance(1);
    assert_eq!(
        rec.ask(start_review("round-trip-time")).await,
        ServerMsg::ReviewStarted {
            master: m("round-trip-time"),
            questions: 3,
        }
    );
    // Taking the chapter again does not move the review.
    rec.send(ClientMsg::LeaveStudy).await;
    finish_rtt(&mut rec).await;
    assert_eq!(
        stored(&pool, ana, "round-trip-time").await,
        Some((0, (START + 3 * DAY) as i64, false))
    );
}

#[sqlx::test]
async fn review_only_when_due(pool: PgPool) {
    let (ana, cookie) = account(&pool, "Ana", Lang::En, 0).await;
    let catalog = catalog(&pool, true).await;
    let (settings, clock) = at_start();
    let addr = spawn_study_server(settings, Some(pool.clone()), Some(catalog)).await;
    let (mut rec, ..) = studier(addr, Some(&cookie)).await;

    // A master never finished, and one not in the content.
    assert_eq!(
        rec.ask(start_review("round-trip-time")).await,
        refused(StudyRefusal::OutOfOrder)
    );
    assert_eq!(
        rec.ask(start_review("no-such-master")).await,
        refused(StudyRefusal::Locked)
    );

    finish_rtt(&mut rec).await;
    clock.advance(3 * DAY);
    rec.ask(start_review("round-trip-time")).await;
    let (done, progress) = play_review(&mut rec, 0).await;
    assert_eq!(
        done,
        ServerMsg::ReviewDone {
            master: m("round-trip-time"),
            passed: true,
            next_due_in_days: 7,
            missed: Vec::new(),
        }
    );
    assert!(reviews_due(&progress).is_empty());
    assert_eq!(
        stored(&pool, ana, "round-trip-time").await,
        Some((1, (START + 10 * DAY) as i64, false))
    );
    // Done: not again until seven days later.
    assert_eq!(
        rec.ask(start_review("round-trip-time")).await,
        refused(StudyRefusal::OutOfOrder)
    );
    clock.advance(7 * DAY - 1);
    assert_eq!(
        rec.ask(start_review("round-trip-time")).await,
        refused(StudyRefusal::OutOfOrder)
    );
    clock.advance(1);
    assert!(matches!(
        rec.ask(start_review("round-trip-time")).await,
        ServerMsg::ReviewStarted { .. }
    ));
    // A review is not a chapter: it cannot be "finished" by hand.
    assert_eq!(
        rec.ask(ClientMsg::FinishChapter).await,
        refused(StudyRefusal::NoSession)
    );
}

/// Two tabs of one account finish the same review one after the other:
/// the first counts and gets `ReviewDone`; the second is told the review
/// is no longer due, instead of hearing nothing (board row 376).
///
/// One server keeps one live connection per account (ADR 039), so the
/// two tabs are on two servers sharing the database: the save's own
/// check is what counts the review once, wherever the tabs are.
#[sqlx::test]
async fn losing_tab_is_refused_in_sequence(pool: PgPool) {
    let (ana, cookie) = account(&pool, "Ana", Lang::En, 0).await;
    let catalog = catalog(&pool, true).await;
    let (settings, clock) = at_start();
    let addr =
        spawn_study_server(settings.clone(), Some(pool.clone()), Some(catalog.clone())).await;
    let other = spawn_study_server(settings, Some(pool.clone()), Some(catalog)).await;
    let (mut first, ..) = studier(addr, Some(&cookie)).await;
    let (mut second, ..) = studier(other, Some(&cookie)).await;
    finish_rtt(&mut first).await;
    clock.advance(3 * DAY);

    // Both tabs start the review while it is due.
    for tab in [&mut first, &mut second] {
        assert!(matches!(
            tab.ask(start_review("round-trip-time")).await,
            ServerMsg::ReviewStarted { .. }
        ));
    }
    let (done, _) = play_review(&mut first, 0).await;
    assert!(
        matches!(done, ServerMsg::ReviewDone { passed: true, .. }),
        "{done:?}"
    );
    let last = all_but_last_answer(&mut second).await;
    let result = second.ask(last).await;
    assert!(
        matches!(result, ServerMsg::QuestionResult { right: true, .. }),
        "{result:?}"
    );
    assert_eq!(second.next().await, refused(StudyRefusal::OutOfOrder));
    // Counted once: the 7-day step from the first tab's finish.
    assert_eq!(
        stored(&pool, ana, "round-trip-time").await,
        Some((1, (START + 10 * DAY) as i64, false))
    );
}

/// The same race with both last answers sent at once: whichever save
/// lands first wins, and each tab gets exactly one of `ReviewDone` or the
/// refusal. Two servers again, as above.
#[sqlx::test]
async fn losing_tab_is_refused_concurrently(pool: PgPool) {
    let (ana, cookie) = account(&pool, "Ana", Lang::En, 0).await;
    let catalog = catalog(&pool, true).await;
    let (settings, clock) = at_start();
    let addr =
        spawn_study_server(settings.clone(), Some(pool.clone()), Some(catalog.clone())).await;
    let other = spawn_study_server(settings, Some(pool.clone()), Some(catalog)).await;
    let (mut first, ..) = studier(addr, Some(&cookie)).await;
    let (mut second, ..) = studier(other, Some(&cookie)).await;
    finish_rtt(&mut first).await;
    clock.advance(3 * DAY);

    let mut lasts = Vec::new();
    for tab in [&mut first, &mut second] {
        tab.ask(start_review("round-trip-time")).await;
        lasts.push(all_but_last_answer(tab).await);
    }
    // Book ch. 11 (integration tests): the test drives the real server
    // over two sockets, as two browser tabs would.
    // Both frames leave before either answer is read, so the two
    // connections save at the same time.
    let mut lasts = lasts.into_iter();
    first.send(lasts.next().unwrap()).await;
    second.send(lasts.next().unwrap()).await;

    // After its `QuestionResult`, each tab's next frame is the outcome.
    let mut outcomes = Vec::new();
    for tab in [&mut first, &mut second] {
        let result = tab.next().await;
        assert!(
            matches!(result, ServerMsg::QuestionResult { right: true, .. }),
            "{result:?}"
        );
        outcomes.push(tab.next().await);
    }
    let done = outcomes
        .iter()
        .filter(|msg| matches!(msg, ServerMsg::ReviewDone { passed: true, .. }))
        .count();
    let losing = outcomes
        .iter()
        .filter(|msg| **msg == refused(StudyRefusal::OutOfOrder))
        .count();
    assert_eq!((done, losing), (1, 1), "{outcomes:?}");
    assert_eq!(
        stored(&pool, ana, "round-trip-time").await,
        Some((1, (START + 10 * DAY) as i64, false))
    );
}

/// A database error while reading or saving a review is a server error,
/// not "not due yet" or silence (board row 377); the review stays due,
/// so the player can try again once the database is back.
#[sqlx::test]
async fn database_error_is_a_server_error(pool: PgPool) {
    let (ana, cookie) = account(&pool, "Ana", Lang::En, 0).await;
    let catalog = catalog(&pool, true).await;
    let (settings, clock) = at_start();
    let addr = spawn_study_server(settings, Some(pool.clone()), Some(catalog)).await;
    let (mut rec, ..) = studier(addr, Some(&cookie)).await;
    finish_rtt(&mut rec).await;
    clock.advance(3 * DAY);

    // Reading the due review fails.
    break_reviews(&pool, true).await;
    assert_eq!(
        rec.ask(start_review("round-trip-time")).await,
        refused(StudyRefusal::ServerError)
    );
    break_reviews(&pool, false).await;

    // Saving the finished review fails.
    assert!(matches!(
        rec.ask(start_review("round-trip-time")).await,
        ServerMsg::ReviewStarted { .. }
    ));
    let last = all_but_last_answer(&mut rec).await;
    break_reviews(&pool, true).await;
    let result = rec.ask(last).await;
    assert!(
        matches!(result, ServerMsg::QuestionResult { right: true, .. }),
        "{result:?}"
    );
    assert_eq!(rec.next().await, refused(StudyRefusal::ServerError));
    break_reviews(&pool, false).await;

    // Nothing was recorded: still on the first step, still due.
    assert_eq!(
        stored(&pool, ana, "round-trip-time").await,
        Some((0, (START + 3 * DAY) as i64, false))
    );
    rec.ask(start_review("round-trip-time")).await;
    let (done, _) = play_review(&mut rec, 0).await;
    assert!(
        matches!(done, ServerMsg::ReviewDone { passed: true, .. }),
        "{done:?}"
    );
}

#[sqlx::test]
async fn review_with_error_fails(pool: PgPool) {
    let (ana, cookie) = account(&pool, "Ana", Lang::En, 0).await;
    let catalog = catalog(&pool, true).await;
    let (settings, clock) = at_start();
    let addr = spawn_study_server(settings, Some(pool.clone()), Some(catalog)).await;
    let (mut rec, ..) = studier(addr, Some(&cookie)).await;
    finish_rtt(&mut rec).await;
    // Put the review on the 30-day step, due now.
    sqlx::query("UPDATE reviews SET step = 2, due_at = to_timestamp($2) WHERE account_id = $1")
        .bind(ana)
        .bind(START as i64)
        .execute(&pool)
        .await
        .unwrap();

    rec.ask(start_review("round-trip-time")).await;
    let (done, progress) = play_review(&mut rec, 1).await;
    assert_eq!(
        done,
        ServerMsg::ReviewDone {
            master: m("round-trip-time"),
            passed: false,
            next_due_in_days: 1,
            missed: vec![1],
        }
    );
    assert!(reviews_due(&progress).is_empty());
    // One step down, flagged, due the next day.
    assert_eq!(
        stored(&pool, ana, "round-trip-time").await,
        Some((1, (START + DAY) as i64, true))
    );
    clock.advance(DAY);
    rec.ask(start_review("round-trip-time")).await;
    let (done, _) = play_review(&mut rec, 0).await;
    assert!(matches!(
        done,
        ServerMsg::ReviewDone {
            passed: true,
            next_due_in_days: 30,
            ..
        }
    ));
    assert_eq!(
        stored(&pool, ana, "round-trip-time").await,
        Some((2, (START + 31 * DAY) as i64, false))
    );
}

#[sqlx::test]
async fn reviews_due_in_progress_snapshot(pool: PgPool) {
    let (ana, cookie) = account(&pool, "Ana", Lang::En, 0).await;
    let clock = Clock::manual(START);
    // A shorter ladder day, as QA sets it with LAMBDARIA_REVIEW_DAY_SECS.
    let settings = Settings {
        clock: clock.clone(),
        review_day: std::time::Duration::from_secs(60),
        ..study_settings()
    };
    let day = std::time::Duration::from_secs(60);
    let done = ChapterProgress {
        required_done: 1,
        extra_done: false,
    };
    progress::save_chapters(
        &pool,
        ana,
        &m("round-trip-time"),
        done,
        Some(FirstReview { now: START, day }),
    )
    .await
    .unwrap();
    progress::save_chapters(
        &pool,
        ana,
        &m("packet-loss"),
        done,
        Some(FirstReview {
            now: START + 60,
            day,
        }),
    )
    .await
    .unwrap();
    let addr = spawn_study_server(settings, Some(pool.clone()), None).await;

    let snapshot = move |cookie: String| async move {
        let (_, _, progress) = studier(addr, Some(&cookie)).await;
        progress.expect("an account gets a snapshot").reviews_due
    };
    assert!(snapshot(cookie.clone()).await.is_empty());
    // Three ladder days of 60 s later, the first is due...
    clock.advance(3 * 60);
    assert_eq!(snapshot(cookie.clone()).await, [m("round-trip-time")]);
    // ...then both; one flagged by a failed review comes first.
    clock.advance(60);
    sqlx::query("UPDATE reviews SET needs_review = true WHERE master_id = 'packet-loss'")
        .execute(&pool)
        .await
        .unwrap();
    assert_eq!(
        snapshot(cookie.clone()).await,
        [m("packet-loss"), m("round-trip-time")]
    );
    // Another account's reviews are not in Ana's snapshot.
    let (_, bia_cookie) = account(&pool, "Bia", Lang::En, 0).await;
    assert!(snapshot(bia_cookie).await.is_empty());
}

#[sqlx::test]
async fn guest_review_is_refused(pool: PgPool) {
    let catalog = catalog(&pool, true).await;
    let (settings, clock) = at_start();
    let addr = spawn_study_server(settings, Some(pool.clone()), Some(catalog)).await;
    let (mut rec, ..) = studier(addr, None).await;

    // Even after finishing the master as a guest, days later.
    let done = play_rtt_chapter_1(&mut rec).await;
    assert!(matches!(
        done,
        ServerMsg::ChapterDone {
            master_done: true,
            ..
        }
    ));
    clock.advance(90 * DAY);
    assert_eq!(
        rec.ask(start_review("round-trip-time")).await,
        refused(StudyRefusal::SignInToPlay)
    );
    let (count,): (i64,) = sqlx::query_as("SELECT count(*) FROM reviews")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(count, 0);
}

#[sqlx::test]
async fn export_includes_reviews(pool: PgPool) {
    let (ana, cookie) = account(&pool, "Ana", Lang::Pt, 0).await;
    let (bia, _) = account(&pool, "Bia", Lang::Pt, 0).await;
    let day = std::time::Duration::from_secs(DAY);
    let done = ChapterProgress {
        required_done: 1,
        extra_done: false,
    };
    progress::save_chapters(
        &pool,
        ana,
        &m("round-trip-time"),
        done,
        Some(FirstReview { now: START, day }),
    )
    .await
    .unwrap();
    progress::save_chapters(
        &pool,
        bia,
        &m("dns"),
        done,
        Some(FirstReview { now: START, day }),
    )
    .await
    .unwrap();
    let app = app_with(settings(), Some(pool.clone()));

    let request = Request::get("/me/export")
        .header(header::COOKIE, &cookie)
        .body(Body::empty())
        .unwrap();
    let response = app.clone().oneshot(request).await.unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    let bytes = axum::body::to_bytes(response.into_body(), 1 << 20)
        .await
        .unwrap();
    let export: serde_json::Value = serde_json::from_slice(&bytes).unwrap();

    // Only Ana's, with every column.
    let rows = export["reviews"].as_array().unwrap();
    assert_eq!(rows.len(), 1, "{rows:?}");
    assert_eq!(rows[0]["master_id"], "round-trip-time");
    assert_eq!(rows[0]["step"], 0);
    // START + 3 days, in UTC.
    assert_eq!(rows[0]["due_at"], "2027-01-04T00:00:00Z");
    assert_eq!(rows[0]["needs_review"], false);
    assert!(rows[0]["last_at"].is_null());

    // Deleting the account deletes its reviews, and only its.
    let request = Request::post("/me/delete")
        .header(header::ORIGIN, CLIENT_ORIGIN)
        .header(header::CONTENT_TYPE, "application/json")
        .header(header::COOKIE, &cookie)
        .body(Body::from(r#"{"confirm": true}"#))
        .unwrap();
    let response = app.clone().oneshot(request).await.unwrap();
    assert_eq!(response.status(), StatusCode::NO_CONTENT);
    let count = |id: i64| {
        let pool = pool.clone();
        async move {
            let (n,): (i64,) = sqlx::query_as("SELECT count(*) FROM reviews WHERE account_id = $1")
                .bind(id)
                .fetch_one(&pool)
                .await
                .unwrap();
            n
        }
    };
    assert_eq!(count(ana).await, 0);
    assert_eq!(count(bia).await, 1);
}

#[sqlx::test]
async fn finished_master_always_has_a_review_row(pool: PgPool) {
    let (ana, _) = account(&pool, "Ana", Lang::En, 0).await;
    let done = ChapterProgress {
        required_done: 1,
        extra_done: false,
    };
    let first_review = Some(FirstReview {
        now: START,
        day: std::time::Duration::from_secs(DAY),
    });
    let master_done_at = |pool: PgPool| async move {
        let row: Option<(Option<String>,)> = sqlx::query_as(
            "SELECT master_done_at::text FROM progress_chapters
             WHERE account_id = $1 AND master_id = 'round-trip-time'",
        )
        .bind(ana)
        .fetch_optional(&pool)
        .await
        .unwrap();
        row.and_then(|(at,)| at)
    };

    // Every new review row now breaks a CHECK (`NOT VALID` skips the rows
    // already there), so the first-review insert fails.
    sqlx::query("ALTER TABLE reviews ADD CONSTRAINT no_new_rows CHECK (false) NOT VALID")
        .execute(&pool)
        .await
        .unwrap();
    let saved =
        progress::save_chapters(&pool, ana, &m("round-trip-time"), done, first_review).await;
    assert!(saved.is_err(), "{saved:?}");
    // The whole write was rolled back: the master is not recorded as done.
    assert_eq!(master_done_at(pool.clone()).await, None);
    assert_eq!(stored(&pool, ana, "round-trip-time").await, None);

    // With the table healthy again, finishing writes both rows.
    sqlx::query("ALTER TABLE reviews DROP CONSTRAINT no_new_rows")
        .execute(&pool)
        .await
        .unwrap();
    progress::save_chapters(&pool, ana, &m("round-trip-time"), done, first_review)
        .await
        .unwrap();
    assert!(master_done_at(pool.clone()).await.is_some());
    assert_eq!(
        stored(&pool, ana, "round-trip-time").await,
        Some((0, (START + 3 * DAY) as i64, false))
    );
}

/// The progress snapshot an account gets on joining: its due reviews and
/// how many days late each one is.
async fn late_snapshot(
    addr: std::net::SocketAddr,
    cookie: &str,
) -> (Vec<String>, Vec<(String, u16)>) {
    let (_, _, progress) = studier(addr, Some(cookie)).await;
    let view = progress.expect("an account gets a snapshot");
    let due = view
        .reviews_due
        .iter()
        .map(|id| id.as_str().to_string())
        .collect();
    let late = view
        .reviews_late
        .iter()
        .map(|(id, days)| (id.as_str().to_string(), *days))
        .collect();
    (due, late)
}

/// Days late are counted in UTC days from the review's due time: 0 on the
/// day it fell due, 1 from the next UTC midnight on, even a minute later.
// Book ch. 11 (tests): the server reads the time through a manual
// `Clock`, so the test moves it across days and midnights by hand instead
// of waiting.
#[sqlx::test]
async fn reviews_late_counts_utc_days(pool: PgPool) {
    let (_, cookie) = account(&pool, "Ana", Lang::En, 0).await;
    let catalog = catalog(&pool, true).await;
    let (settings, clock) = at_start();
    let addr = spawn_study_server(settings, Some(pool.clone()), Some(catalog)).await;
    let (mut rec, ..) = studier(addr, Some(&cookie)).await;

    // Finished at 23:00 UTC: the review is due three days later, at 23:00.
    clock.advance(23 * 3600);
    finish_rtt(&mut rec).await;
    drop(rec);
    let rtt = || "round-trip-time".to_string();
    // Not due yet: no entry.
    assert_eq!(late_snapshot(addr, &cookie).await, (vec![], vec![]));

    clock.advance(3 * DAY);
    assert_eq!(
        late_snapshot(addr, &cookie).await,
        (vec![rtt()], vec![(rtt(), 0)])
    );
    // 23:59:59 the same day: still due today.
    clock.advance(3599);
    assert_eq!(late_snapshot(addr, &cookie).await.1, [(rtt(), 0)]);
    // Two seconds later it is a new UTC day: one day late.
    clock.advance(2);
    assert_eq!(late_snapshot(addr, &cookie).await.1, [(rtt(), 1)]);
    clock.advance(DAY);
    assert_eq!(late_snapshot(addr, &cookie).await.1, [(rtt(), 2)]);
    clock.advance(3 * DAY);
    assert_eq!(late_snapshot(addr, &cookie).await.1, [(rtt(), 5)]);
}

/// With the review day shortened (`LAMBDARIA_REVIEW_DAY_SECS`), the days
/// late are counted in those days.
#[sqlx::test]
async fn reviews_late_uses_the_review_day(pool: PgPool) {
    let (ana, cookie) = account(&pool, "Ana", Lang::En, 0).await;
    let clock = Clock::manual(START);
    let day = std::time::Duration::from_secs(60);
    let settings = Settings {
        clock: clock.clone(),
        review_day: day,
        ..study_settings()
    };
    let done = ChapterProgress {
        required_done: 1,
        extra_done: false,
    };
    progress::save_chapters(
        &pool,
        ana,
        &m("round-trip-time"),
        done,
        Some(FirstReview { now: START, day }),
    )
    .await
    .unwrap();
    let addr = spawn_study_server(settings, Some(pool.clone()), None).await;
    // Due 3 "days" (180 s) after START, then two more.
    clock.advance(5 * 60);
    assert_eq!(
        late_snapshot(addr, &cookie).await.1,
        [("round-trip-time".to_string(), 2)]
    );
}

/// In a review, each question's result names the chapter it came from;
/// the chapter number is not an answer, and the question's own frame
/// does not carry it.
#[sqlx::test]
async fn review_question_result_names_chapter(pool: PgPool) {
    let (_, cookie) = account(&pool, "Ana", Lang::En, 0).await;
    let catalog = catalog(&pool, true).await;
    let (settings, clock) = at_start();
    let addr = spawn_study_server(settings, Some(pool.clone()), Some(catalog)).await;
    let (mut rec, ..) = studier(addr, Some(&cookie)).await;
    finish_rtt(&mut rec).await;
    clock.advance(3 * DAY);

    rec.ask(start_review("round-trip-time")).await;
    let asked = rec.ask(ClientMsg::NextQuestion).await;
    let (question, pick) = pick_for(&asked, false);
    let result = rec.ask(ClientMsg::AnswerQuestion { question, pick }).await;
    assert!(
        matches!(
            result,
            ServerMsg::QuestionResult {
                right: false,
                chapter: Some(1),
                ..
            }
        ),
        "{result:?}"
    );
    let asked = rec.next().await;
    let (question, pick) = pick_for(&asked, true);
    let result = rec.ask(ClientMsg::AnswerQuestion { question, pick }).await;
    assert!(
        matches!(
            result,
            ServerMsg::QuestionResult {
                right: true,
                chapter: Some(1),
                ..
            }
        ),
        "{result:?}"
    );
}

/// A failed review's `ReviewDone` lists the chapters with a wrong answer;
/// a passed one lists none.
#[sqlx::test]
async fn review_done_lists_missed_chapters(pool: PgPool) {
    let (_, cookie) = account(&pool, "Ana", Lang::En, 0).await;
    let catalog = catalog(&pool, true).await;
    let (settings, clock) = at_start();
    let addr = spawn_study_server(settings, Some(pool.clone()), Some(catalog)).await;
    let (mut rec, ..) = studier(addr, Some(&cookie)).await;
    finish_rtt(&mut rec).await;
    clock.advance(3 * DAY);

    // Two wrong answers to one question of chapter 1: listed once.
    rec.ask(start_review("round-trip-time")).await;
    let (done, _) = play_review(&mut rec, 2).await;
    let ServerMsg::ReviewDone { passed, missed, .. } = &done else {
        panic!("expected ReviewDone, got {done:?}");
    };
    assert!(!passed);
    assert_eq!(missed, &[1]);

    clock.advance(DAY);
    rec.ask(start_review("round-trip-time")).await;
    let (done, _) = play_review(&mut rec, 0).await;
    let ServerMsg::ReviewDone { passed, missed, .. } = &done else {
        panic!("expected ReviewDone, got {done:?}");
    };
    assert!(passed);
    assert!(missed.is_empty());
}
