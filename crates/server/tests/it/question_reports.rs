//! Question reports over the WebSocket (M9 Task 23, ADR 050): which
//! questions a player may report, what is stored, and what each refusal
//! says. The panel's side is in `moderation/questions.rs`, and the list a
//! connection keeps is unit-tested in the server's `moderation::questions`.
//!
//! The tests need a PostgreSQL through `DATABASE_URL`, as in
//! `tests/it/study.rs`; each gets a fresh database with the migrations
//! applied.

use std::net::SocketAddr;

use lambdaria_server::Settings;
use lambdaria_server::clock::Clock;
use lambdaria_server::content::import;
use lambdaria_server::content::store::ContentStore;
use lambdaria_server::progress;
use lambdaria_shared::content::{BossId, TechniqueId};
use lambdaria_shared::moderation::ReportCategory;
use lambdaria_shared::progress::ChapterProgress;
use lambdaria_shared::protocol::{
    ClientMsg, Lang, Pick, QuestionCategory, QuestionPlace, QuestionReportRefusal, QuestionView,
    ServerMsg,
};
use lambdaria_shared::study::{BossPick, BossView};
use sqlx::PgPool;

use crate::support::chat::{account, join, next_msg};
use crate::support::content::fixtures;
use crate::support::locks::lock_table;
use crate::support::moderation::report as player_report;
use crate::support::study::{
    RTT_Q1_RIGHT, RTT_Q1_WRONG, RTT_Q3_FILLED, Recorder, catalog, m, pick_for, play_rtt_chapter_1,
    qid, shown_at, spawn_study_server, start, studier, study_settings, study_trees,
};

const RTT: &str = "round-trip-time";
const DAY: u64 = 86_400;

/// A report, with nothing written, of a question of `place`.
fn about(place: QuestionPlace, source: &str, question: &str) -> ClientMsg {
    ClientMsg::ReportQuestion {
        place,
        source: source.to_string(),
        question: qid(question),
        category: QuestionCategory::Unclear,
        text: None,
    }
}

/// [`about`] a question of the chapter these tests play.
fn in_chapter(question: &str) -> ClientMsg {
    about(QuestionPlace::Chapter, RTT, question)
}

/// A report of `c1-q1` with `text`.
fn saying(text: &str) -> ClientMsg {
    ClientMsg::ReportQuestion {
        place: QuestionPlace::Chapter,
        source: RTT.to_string(),
        question: qid("c1-q1"),
        category: QuestionCategory::WrongAnswer,
        text: Some(text.to_string()),
    }
}

fn refused(reason: QuestionReportRefusal) -> ServerMsg {
    ServerMsg::QuestionReportRefused { reason }
}

/// A server with the study fixtures.
async fn server(pool: &PgPool) -> SocketAddr {
    let catalog = catalog(pool, true).await;
    spawn_study_server(study_settings(), Some(pool.clone()), Some(catalog)).await
}

/// Answers the question on the screen, right or wrong. A wrong one is asked
/// again, and that frame is read too.
async fn answer(rec: &mut Recorder, asked: &ServerMsg, right: bool) {
    let (question, pick) = pick_for(asked, right);
    let result = rec.ask(ClientMsg::AnswerQuestion { question, pick }).await;
    assert!(
        matches!(result, ServerMsg::QuestionResult { right: got, .. } if got == right),
        "{result:?}"
    );
    if !right {
        rec.next().await;
    }
}

/// Starts the chapter and answers its first `questions` questions right.
async fn answer_first(rec: &mut Recorder, questions: usize) {
    let started = rec.ask(start(RTT, 1)).await;
    assert!(
        matches!(started, ServerMsg::ChapterStarted { .. }),
        "{started:?}"
    );
    for _ in 0..questions {
        let asked = rec.ask(ClientMsg::NextQuestion).await;
        answer(rec, &asked, true).await;
    }
}

/// `place source question variant lang` of every stored report, oldest
/// first.
async fn stored(pool: &PgPool) -> Vec<String> {
    sqlx::query_scalar(
        "SELECT concat_ws(' ', place, source, question, '[' || variant || ']', lang)
         FROM question_reports ORDER BY id",
    )
    .fetch_all(pool)
    .await
    .unwrap()
}

/// `n` reports of other questions, sent by `account` just now.
async fn sent_before(pool: &PgPool, account: i64, n: i32) {
    sqlx::query(
        "INSERT INTO question_reports
             (account_id, place, source, question, variant, lang, quiz_digest, category)
         SELECT $1, 'chapter', 'other-master', 'c1-q' || n, '', 'en', 'd', 'other'
         FROM generate_series(1, $2) AS n",
    )
    .bind(account)
    .bind(n)
    .execute(pool)
    .await
    .unwrap();
}

#[sqlx::test]
async fn question_not_answered_refused(pool: PgPool) {
    let addr = server(&pool).await;
    let (_, cookie) = account(&pool, "ada", Lang::En, 0).await;
    let (mut rec, ..) = studier(addr, Some(&cookie)).await;
    let not_answered = refused(QuestionReportRefusal::NotAnswered);

    // Never asked, then asked and not answered yet.
    assert_eq!(rec.ask(in_chapter("c1-q1")).await, not_answered);
    rec.ask(start(RTT, 1)).await;
    let asked = rec.ask(ClientMsg::NextQuestion).await;
    assert_eq!(rec.ask(in_chapter("c1-q1")).await, not_answered);

    // A pick the server refuses to judge is not an answer.
    let elsewhere = ClientMsg::AnswerQuestion {
        question: qid("c1-q3"),
        pick: Pick::Option(0),
    };
    let result = rec.ask(elsewhere).await;
    assert!(
        matches!(result, ServerMsg::StudyRefused { .. }),
        "{result:?}"
    );
    assert_eq!(rec.ask(in_chapter("c1-q3")).await, not_answered);

    // Answered: this question, in this place, of this master.
    answer(&mut rec, &asked, true).await;
    for other in [
        in_chapter("c1-q2"),
        about(QuestionPlace::Review, RTT, "c1-q1"),
        about(QuestionPlace::Boss, RTT, "c1-q1"),
        about(QuestionPlace::Chapter, "sorting", "c1-q1"),
        about(QuestionPlace::Chapter, "no such master", "c1-q1"),
    ] {
        assert_eq!(rec.ask(other).await, not_answered);
    }
    assert!(stored(&pool).await.is_empty());
    assert_eq!(
        rec.ask(in_chapter("c1-q1")).await,
        ServerMsg::QuestionReported
    );
    assert_eq!(stored(&pool).await, ["chapter round-trip-time c1-q1 [] en"]);

    // The list belongs to the connection: a new one has to answer again.
    drop(rec);
    let (mut rec, ..) = studier(addr, Some(&cookie)).await;
    assert_eq!(rec.ask(in_chapter("c1-q1")).await, not_answered);
}

/// Over the limit on messages a report is refused, not dropped in silence as
/// a step is.
#[sqlx::test]
async fn a_report_sent_too_fast_is_answered(pool: PgPool) {
    let settings = Settings {
        // The bucket never has a token.
        moves_per_second: 0,
        ..study_settings()
    };
    let quiz = catalog(&pool, true).await;
    let addr = spawn_study_server(settings, Some(pool.clone()), Some(quiz)).await;
    let (_, cookie) = account(&pool, "ada", Lang::En, 0).await;
    let (mut rec, ..) = studier(addr, Some(&cookie)).await;
    answer_first(&mut rec, 1).await;
    let slow_down = refused(QuestionReportRefusal::SlowDown {
        retry_after_secs: 1,
    });
    for _ in 0..3 {
        assert_eq!(rec.ask(in_chapter("c1-q1")).await, slow_down);
    }
    assert!(stored(&pool).await.is_empty());
}

#[sqlx::test]
async fn one_open_report_per_question(pool: PgPool) {
    let addr = server(&pool).await;
    let (_, ada) = account(&pool, "ada", Lang::En, 0).await;
    let (_, bob) = account(&pool, "bob", Lang::En, 0).await;
    let (mut rec, ..) = studier(addr, Some(&ada)).await;
    answer_first(&mut rec, 2).await;

    assert_eq!(
        rec.ask(in_chapter("c1-q1")).await,
        ServerMsg::QuestionReported
    );
    assert_eq!(
        rec.ask(saying("another kind, another text")).await,
        refused(QuestionReportRefusal::AlreadyOpen)
    );
    assert_eq!(
        rec.ask(in_chapter("c1-q2")).await,
        ServerMsg::QuestionReported
    );

    // Another account has a report of its own.
    let (mut other, ..) = studier(addr, Some(&bob)).await;
    answer_first(&mut other, 1).await;
    assert_eq!(
        other.ask(in_chapter("c1-q1")).await,
        ServerMsg::QuestionReported
    );

    // Closed, the question can be reported again.
    sqlx::query("UPDATE question_reports SET closed_at = now()")
        .execute(&pool)
        .await
        .unwrap();
    assert_eq!(
        rec.ask(in_chapter("c1-q1")).await,
        ServerMsg::QuestionReported
    );
    assert_eq!(stored(&pool).await.len(), 4);
}

/// The same question in a chapter and later in a review is two entries of
/// the list, by place, and one open report.
#[sqlx::test]
async fn a_chapter_and_a_review_share_one_open_report(pool: PgPool) {
    let clock = Clock::manual(1_798_761_600);
    let settings = Settings {
        clock: clock.clone(),
        ..study_settings()
    };
    let quiz = catalog(&pool, true).await;
    let addr = spawn_study_server(settings, Some(pool.clone()), Some(quiz)).await;
    let (_, cookie) = account(&pool, "ada", Lang::En, 0).await;
    let (mut rec, ..) = studier(addr, Some(&cookie)).await;
    play_rtt_chapter_1(&mut rec).await;
    rec.next().await; // The progress.

    clock.advance(3 * DAY);
    let started = rec.ask(ClientMsg::StartReview { master: m(RTT) }).await;
    assert!(
        matches!(started, ServerMsg::ReviewStarted { .. }),
        "{started:?}"
    );
    let in_review = about(QuestionPlace::Review, RTT, "c1-q1");
    assert_eq!(
        rec.ask(in_review.clone()).await,
        refused(QuestionReportRefusal::NotAnswered)
    );
    // A review asks in any order.
    for _ in 0..3 {
        let asked = rec.ask(ClientMsg::NextQuestion).await;
        answer(&mut rec, &asked, true).await;
    }
    rec.next().await; // The end of the review.
    rec.next().await; // The progress.

    // The review is over, and its questions can still be reported.
    assert_eq!(rec.ask(in_review).await, ServerMsg::QuestionReported);
    assert_eq!(
        rec.ask(in_chapter("c1-q1")).await,
        refused(QuestionReportRefusal::AlreadyOpen)
    );
    // The chapter's entry is still there too.
    assert_eq!(
        rec.ask(in_chapter("c1-q2")).await,
        ServerMsg::QuestionReported
    );
    assert_eq!(
        stored(&pool).await,
        [
            "review round-trip-time c1-q1 [] en",
            "chapter round-trip-time c1-q2 [] en"
        ]
    );
}

/// The study fixtures with 51 questions in the first chapter of
/// `round-trip-time`. The added ones, `c1-q4` to `c1-q51`, are as short as
/// they can be, for the word limit of a chapter.
async fn long_chapter(pool: &PgPool) -> SocketAddr {
    let (content, quiz) = study_trees();
    let master = quiz.join("core/networking/01-round-trip-time");
    // Book ch. 8 (strings): `+=` appends to the text that was read.
    let add = |file: &str, one: &dyn Fn(u32) -> String| {
        let path = master.join(file);
        let mut text = std::fs::read_to_string(&path).unwrap();
        for n in 4..=51 {
            text += &one(n);
        }
        std::fs::write(path, text).unwrap();
    };
    add("meta.toml", &|n| {
        format!(
            "\n[[questions]]\nid = \"c1-q{n}\"\nchapter = 1\ntype = \"choice\"\n\
             answer = 0\ntag = \"neutral\"\n"
        )
    });
    for file in ["pt.toml", "en.toml"] {
        add(file, &|n| {
            format!(
                "\n[questions.c1-q{n}]\nq = \"{n}?\"\n\
                 options = [\"yes\", \"no\"]\nwhy = \"Yes.\"\n"
            )
        });
    }
    import::run(pool, &content, Some(&quiz), None)
        .await
        .expect("the long chapter imports");
    let served = ContentStore::load_active(pool)
        .await
        .expect("the catalog loads");
    spawn_study_server(study_settings(), Some(pool.clone()), Some(served)).await
}

/// The connection's list holds the last 50 questions: the 51st drops the
/// oldest, and one answered again takes no second place.
#[sqlx::test]
async fn only_the_last_50_can_be_reported(pool: PgPool) {
    let addr = long_chapter(&pool).await;
    let (_, cookie) = account(&pool, "ada", Lang::En, 0).await;
    let (mut rec, ..) = studier(addr, Some(&cookie)).await;
    answer_first(&mut rec, 3).await;
    for _ in 4..=51 {
        let asked = rec.ask(ClientMsg::NextQuestion).await;
        let ServerMsg::QuestionAsked { id, .. } = &asked else {
            panic!("expected a question, got {asked:?}");
        };
        let yes = ClientMsg::AnswerQuestion {
            question: id.clone(),
            pick: Pick::Option(shown_at(&asked, "yes")),
        };
        let result = rec.ask(yes).await;
        assert!(
            matches!(result, ServerMsg::QuestionResult { right: true, .. }),
            "{result:?}"
        );
    }
    let not_answered = refused(QuestionReportRefusal::NotAnswered);
    assert_eq!(rec.ask(in_chapter("c1-q1")).await, not_answered);

    // Answered twice more: it comes back once, in the place of `c1-q2`.
    for _ in 0..2 {
        answer_first(&mut rec, 1).await;
    }
    assert_eq!(rec.ask(in_chapter("c1-q2")).await, not_answered);
    for question in ["c1-q1", "c1-q3", "c1-q51"] {
        assert_eq!(
            rec.ask(in_chapter(question)).await,
            ServerMsg::QuestionReported,
            "{question}"
        );
    }
}

#[sqlx::test]
async fn a_boss_question_is_reported_by_its_boss(pool: PgPool) {
    const LAG: &str = "lag-wraith";
    let addr = server(&pool).await;
    let (id, cookie) = account(&pool, "ada", Lang::En, 0).await;
    let done = ChapterProgress {
        required_done: 1,
        extra_done: false,
    };
    progress::save_chapters(&pool, id, &m(RTT), done, None)
        .await
        .unwrap();
    let (mut rec, ..) = studier(addr, Some(&cookie)).await;

    let boss = BossId::new(LAG).unwrap();
    rec.ask(ClientMsg::StartBoss { boss }).await;
    rec.next().await; // The attack.
    let hit = BossPick::Technique(TechniqueId::new("set-timeouts").unwrap());
    rec.ask(ClientMsg::BossAnswer { pick: hit }).await;
    let turn = rec.next().await;
    let ServerMsg::BossTurn {
        view:
            BossView::Question {
                id: item,
                view: QuestionView::Choice { options, .. },
                ..
            },
        ..
    } = &turn
    else {
        panic!("expected a question, got {turn:?}");
    };
    assert_eq!(item, &qid("p2-1"));
    let report = about(QuestionPlace::Boss, LAG, "p2-1");
    assert_eq!(
        rec.ask(report.clone()).await,
        refused(QuestionReportRefusal::NotAnswered)
    );
    let right = options.iter().position(|o| o == "The wait for the reply");
    let pick = Pick::Option(u8::try_from(right.unwrap()).unwrap());
    let pick = BossPick::Answer(pick);
    rec.ask(ClientMsg::BossAnswer { pick }).await;
    let over = rec.next().await;
    assert!(matches!(over, ServerMsg::BossOver { .. }), "{over:?}");
    rec.next().await; // The progress.
    rec.next().await; // The next island opens.

    // The fight is over; its question is still in the list. An attack is
    // not a question.
    assert_eq!(
        rec.ask(about(QuestionPlace::Boss, LAG, "endless-spinner"))
            .await,
        refused(QuestionReportRefusal::NotAnswered)
    );
    assert_eq!(rec.ask(report).await, ServerMsg::QuestionReported);
    assert_eq!(stored(&pool).await, ["boss lag-wraith p2-1 [] en"]);
}

/// The variant, the language and the version of the quiz are those of the
/// question shown, whatever the account has when it reports.
#[sqlx::test]
async fn what_was_shown_is_recorded(pool: PgPool) {
    let content = fixtures().join("variants");
    let quiz = fixtures().join("variants-quiz");
    import::run(&pool, &content, Some(&quiz), None)
        .await
        .expect("the variant fixtures import");
    let served = ContentStore::load_active(&pool)
        .await
        .expect("the catalog loads");
    let addr = spawn_study_server(study_settings(), Some(pool.clone()), Some(served)).await;
    // The test accounts are made on the Rust track.
    let (id, cookie) = account(&pool, "ada", Lang::En, 0).await;
    let (mut rec, ..) = studier(addr, Some(&cookie)).await;
    rec.ask(start("cents", 1)).await;
    for (question, right) in [("c1-q1", "no cent gets lost"), ("c1-q2", "nothing")] {
        let asked = rec.ask(ClientMsg::NextQuestion).await;
        let answer = ClientMsg::AnswerQuestion {
            question: qid(question),
            pick: Pick::Option(shown_at(&asked, right)),
        };
        let result = rec.ask(answer).await;
        assert!(
            matches!(result, ServerMsg::QuestionResult { right: true, .. }),
            "{result:?}"
        );
    }
    sqlx::query("UPDATE accounts SET track = 'java', lang = 'pt' WHERE id = $1")
        .bind(id)
        .execute(&pool)
        .await
        .unwrap();

    for question in ["c1-q1", "c1-q2"] {
        let report = about(QuestionPlace::Chapter, "cents", question);
        assert_eq!(rec.ask(report).await, ServerMsg::QuestionReported);
    }
    // `c1-q1` has no variant: a player on a track gets the original.
    assert_eq!(
        stored(&pool).await,
        ["chapter cents c1-q1 [] en", "chapter cents c1-q2 [rust] en"]
    );
    let same: bool = sqlx::query_scalar(
        "SELECT bool_and(q.quiz_digest = v.quiz_digest)
         FROM question_reports q, content_versions v WHERE v.active",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert!(same, "the digest is that of the content served");
}

#[sqlx::test]
async fn limit_is_separate(pool: PgPool) {
    let addr = server(&pool).await;
    let (ada_id, ada) = account(&pool, "ada", Lang::En, 0).await;
    let (bob_id, bob) = account(&pool, "bob", Lang::En, 0).await;
    let bob = join(addr, Some(&bob), Lang::En).await;
    // At the limit of player reports, and one question short of its own.
    for _ in 0..10 {
        player_report(&pool, ada_id, bob_id).await;
    }
    sent_before(&pool, ada_id, 9).await;
    // Bob is at his own limit, which is not hers.
    sent_before(&pool, bob_id, 10).await;
    let (mut rec, ..) = studier(addr, Some(&ada)).await;
    answer_first(&mut rec, 2).await;
    assert_eq!(
        rec.ask(in_chapter("c1-q1")).await,
        ServerMsg::QuestionReported
    );

    // The eleventh, also after reconnecting. Over the limit, a question
    // already reported gets the same answer.
    for _ in 0..2 {
        for question in ["c1-q2", "c1-q1"] {
            let answer = rec.ask(in_chapter(question)).await;
            let ServerMsg::QuestionReportRefused {
                reason: QuestionReportRefusal::SlowDown { retry_after_secs },
            } = answer
            else {
                panic!("expected SlowDown, got {answer:?}");
            };
            assert!(
                (3_000..=3_600).contains(&retry_after_secs),
                "{retry_after_secs}"
            );
        }
        drop(rec);
        (rec, ..) = studier(addr, Some(&ada)).await;
        answer_first(&mut rec, 2).await;
    }

    // Players can still be reported.
    sqlx::query("DELETE FROM reports")
        .execute(&pool)
        .await
        .unwrap();
    rec.send(ClientMsg::Report {
        id: bob.id,
        msg: None,
        category: Some(ReportCategory::Spam),
        details: None,
        also_mute: false,
    })
    .await;
    loop {
        match next_msg(&mut rec.client).await {
            ServerMsg::Reported => break,
            ServerMsg::ChatRefused { reason } => panic!("refused: {reason:?}"),
            _ => {}
        }
    }

    // An hour later by the database's clock, there is room again.
    sqlx::query("UPDATE question_reports SET created_at = created_at - interval '1 hour'")
        .execute(&pool)
        .await
        .unwrap();
    assert_eq!(
        rec.ask(in_chapter("c1-q2")).await,
        ServerMsg::QuestionReported
    );
}

/// Row 908: a guest, a text that is too long and an insert that fails or
/// takes too long each get an answer, and none of them says it was stored.
/// The other three refusals have tests of their own.
#[sqlx::test]
async fn each_refusal_has_its_reason(pool: PgPool) {
    let addr = server(&pool).await;
    let (mut guest, ..) = studier(addr, None).await;
    answer_first(&mut guest, 1).await;
    assert_eq!(
        guest.ask(in_chapter("c1-q1")).await,
        refused(QuestionReportRefusal::Guest)
    );

    let (_, cookie) = account(&pool, "ada", Lang::En, 0).await;
    let (mut rec, ..) = studier(addr, Some(&cookie)).await;
    answer_first(&mut rec, 1).await;
    // Characters are counted, not bytes: this one takes two.
    assert_eq!(
        rec.ask(saying(&"é".repeat(301))).await,
        refused(QuestionReportRefusal::TooLong)
    );

    // The insert fails.
    sqlx::query("ALTER TABLE question_reports ADD CONSTRAINT broken CHECK (category = 'other')")
        .execute(&pool)
        .await
        .unwrap();
    let longest = saying(&"é".repeat(300));
    assert_eq!(
        rec.ask(longest.clone()).await,
        refused(QuestionReportRefusal::Failed)
    );
    sqlx::query("ALTER TABLE question_reports DROP CONSTRAINT broken")
        .execute(&pool)
        .await
        .unwrap();

    // It waits for a lock until the time limit.
    let held = lock_table(&pool, "question_reports").await;
    assert_eq!(
        rec.ask(longest.clone()).await,
        refused(QuestionReportRefusal::Failed)
    );
    held.rollback().await.unwrap();
    assert!(stored(&pool).await.is_empty());

    // The connection is still good, and a retry goes through.
    assert_eq!(rec.ask(longest).await, ServerMsg::QuestionReported);
    let chars: i32 = sqlx::query_scalar("SELECT char_length(details) FROM question_reports")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(chars, 300);
}

/// The answer to a report is the same after a right and a wrong answer, and
/// nothing stored says what the player answered or what is right.
#[sqlx::test]
async fn answer_never_leaves_the_server(pool: PgPool) {
    let addr = server(&pool).await;
    let mut replies = Vec::new();
    for (name, right) in [("ada", true), ("bob", false)] {
        let (_, cookie) = account(&pool, name, Lang::En, 0).await;
        let (mut rec, ..) = studier(addr, Some(&cookie)).await;
        rec.ask(start(RTT, 1)).await;
        let asked = rec.ask(ClientMsg::NextQuestion).await;
        answer(&mut rec, &asked, right).await;
        // The first is stored, the second is refused.
        for _ in 0..2 {
            rec.ask(saying("I think it is wrong")).await;
            // As sent, so that a field added to the message shows here.
            replies.push(rec.received().last().unwrap().to_string());
        }
    }
    assert_eq!(replies[..2], replies[2..]);
    assert_eq!(
        replies[..2],
        [
            r#"{"v":2,"msg":{"type":"question_reported"}}"#,
            r#"{"v":2,"msg":{"type":"question_report_refused","reason":"already_open"}}"#
        ]
    );

    let rows: Vec<String> = sqlx::query_scalar(
        "SELECT (to_jsonb(q) - 'id' - 'account_id' - 'created_at')::text
         FROM question_reports q ORDER BY id",
    )
    .fetch_all(&pool)
    .await
    .unwrap();
    assert_eq!(rows[0], rows[1], "the row does not say who was right");
    for text in [RTT_Q1_RIGHT, RTT_Q1_WRONG, RTT_Q3_FILLED, "option", "pick"] {
        assert!(!rows[0].contains(text), "{text:?} in {}", rows[0]);
    }
}
