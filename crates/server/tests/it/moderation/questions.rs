//! The reported questions in the panel (M9 Task 23, ADR 050): the list by
//! question, and closing a group. Sending a report is in
//! `it/question_reports.rs`.

use super::*;

use lambdaria_server::app_with_content;
use lambdaria_shared::moderation::{
    QUESTION_REPORTS_PAGE, QuestionCategory, QuestionPlace, QuestionReports,
};

use crate::support::capture::capture_errors;
use crate::support::locks::waits_with;
use crate::support::study::catalog;

const QUESTIONS: &str = "/mod/questions";
const TEXT: &str = "heron-lamp-7741";

/// A report of `question`, from the master `dns` in Portuguese, with
/// [`TEXT`]. Returns its id.
async fn sent(pool: &PgPool, who: &Who, question: &str) -> i64 {
    sent_as(pool, who, question, "", "pt").await
}

/// [`sent`], with the variant and the language shown.
async fn sent_as(pool: &PgPool, who: &Who, question: &str, variant: &str, lang: &str) -> i64 {
    sqlx::query_scalar(
        "INSERT INTO question_reports
             (account_id, place, source, question, variant, lang, quiz_digest, category, details)
         VALUES ($1, 'chapter', 'dns', $2, $3, $4, 'digest-of-then', 'typo', $5) RETURNING id",
    )
    .bind(who.id)
    .bind(question)
    .bind(variant)
    .bind(lang)
    .bind(TEXT)
    .fetch_one(pool)
    .await
    .unwrap()
}

async fn close(app: &Router, who: &Who, id: i64) -> (StatusCode, Value) {
    call(app, "POST", &close_uri(id), Some(&who.cookie), "").await
}

fn close_uri(id: i64) -> String {
    format!("/mod/questions/{id}/close")
}

/// The ids of each group of the list, in its order.
async fn listed(app: &Router, who: &Who) -> Vec<Vec<i64>> {
    let list: QuestionReports = read(app, QUESTIONS, who).await;
    let ids = |group: &lambdaria_shared::moderation::QuestionGroup| {
        group.reports.iter().map(|report| report.id).collect()
    };
    list.groups.iter().map(ids).collect()
}

#[sqlx::test]
async fn questions_are_listed_by_what_was_shown(pool: PgPool) {
    let c = cast(&pool).await;
    let none: QuestionReports = read(&c.app, QUESTIONS, &c.moderator).await;
    assert_eq!((none.groups.len(), none.more), (0, false));

    let first = sent(&pool, &c.ana, "c1-q1").await;
    let rust = sent_as(&pool, &c.ana, "c1-q2", "rust", "pt").await;
    let english = sent_as(&pool, &c.bia, "c1-q2", "rust", "en").await;
    let second = sent(&pool, &c.bia, "c1-q1").await;
    // The group with the oldest report first; in a group, the oldest first.
    let expected = [vec![first, second], vec![rust], vec![english]];
    assert_eq!(listed(&c.app, &c.moderator).await, expected);
    assert_eq!(listed(&c.app, &c.owner).await, expected);

    let list: QuestionReports = read(&c.app, QUESTIONS, &c.moderator).await;
    let group = &list.groups[1];
    assert_eq!(
        (&*group.source, &*group.question, group.variant.as_deref()),
        ("dns", "c1-q2", Some("rust"))
    );
    assert_eq!(group.lang, Lang::Pt);
    assert_eq!(list.groups[0].variant, None);
    let one = &group.reports[0];
    assert_eq!(
        (one.place, one.category, one.text.as_deref()),
        (QuestionPlace::Chapter, QuestionCategory::Typo, Some(TEXT))
    );
}

/// The policy: moderators read the report without the player's name. The
/// answer to the owner has no more than theirs.
#[sqlx::test]
async fn the_list_does_not_say_who_reported(pool: PgPool) {
    let c = cast(&pool).await;
    let id = sent(&pool, &c.ana, "c1-q1").await;
    for who in [&c.moderator, &c.owner] {
        let (status, body) = get(&c.app, QUESTIONS, who).await;
        assert_eq!(status, StatusCode::OK);
        let report = &body["groups"][0]["reports"][0];
        assert_eq!(report["id"], id);
        // Every field there is: one added later has to be thought about.
        let mut fields: Vec<&String> = report.as_object().unwrap().keys().collect();
        fields.sort();
        assert_eq!(
            fields,
            [
                "category",
                "id",
                "place",
                "reported_at",
                "same_version",
                "text"
            ]
        );
        let text = body.to_string();
        let account = c.ana.id.to_string();
        for secret in ["Ana", "login-", &account, "digest-of-then", "answer"] {
            assert!(!text.contains(secret), "{secret:?} in {text}");
        }
    }
}

#[sqlx::test]
async fn the_list_says_when_the_quiz_changed(pool: PgPool) {
    let c = cast(&pool).await;
    let quiz = catalog(&pool, true).await;
    let app = app_with_content(c.settings.clone(), Some(pool.clone()), Some(quiz));
    sent(&pool, &c.ana, "c1-q1").await;
    let now = sent(&pool, &c.bia, "c1-q1").await;
    run(
        &pool,
        "UPDATE question_reports SET quiz_digest =
             (SELECT quiz_digest FROM content_versions WHERE active) WHERE id = $1",
        now,
    )
    .await;
    let same = async |app: &Router| {
        let list: QuestionReports = read(app, QUESTIONS, &c.moderator).await;
        let reports = &list.groups[0].reports;
        [reports[0].same_version, reports[1].same_version]
    };
    assert_eq!(same(&app).await, [false, true]);
    // A server without questions serves none of these versions.
    assert_eq!(same(&c.app).await, [false, false]);
}

#[sqlx::test]
async fn closing_one_report_closes_its_group(pool: PgPool) {
    let c = cast(&pool).await;
    let first = sent(&pool, &c.ana, "c1-q1").await;
    let second = sent(&pool, &c.bia, "c1-q1").await;
    let rust = sent_as(&pool, &c.other, "c1-q1", "rust", "pt").await;
    let english = sent_as(&pool, &c.moderator, "c1-q1", "", "en").await;

    // By any id of the group.
    assert_eq!(close(&c.app, &c.moderator, second).await, DONE);
    assert_eq!(
        listed(&c.app, &c.moderator).await,
        [vec![rust], vec![english]]
    );
    // A second time, by either id, and one that is not there.
    for id in [first, second] {
        assert_eq!(
            close(&c.app, &c.other, id).await,
            refused(409, "already_closed")
        );
    }
    assert_eq!(
        close(&c.app, &c.moderator, 999_999).await.0,
        StatusCode::NOT_FOUND
    );

    // Reported again: a new group, which the old id does not close.
    let again = sent(&pool, &c.ana, "c1-q1").await;
    assert_eq!(
        close(&c.app, &c.moderator, first).await,
        refused(409, "already_closed")
    );
    assert_eq!(
        listed(&c.app, &c.moderator).await,
        [vec![rust], vec![english], vec![again]]
    );
    // Nothing goes to the moderation history.
    let entries: i64 = sqlx::query_scalar("SELECT count(*) FROM mod_actions")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(entries, 0);
}

/// Two moderators close one group by two of its ids: one of them does, and
/// the other is told so.
#[sqlx::test]
async fn two_closings_at_once_are_one(pool: PgPool) {
    let c = cast(&pool).await;
    let start = |id: i64, who: &Who| -> Running {
        let (app, cookie) = (c.app.clone(), who.cookie.clone());
        tokio::spawn(async move { call(&app, "POST", &close_uri(id), Some(&cookie), "").await })
    };
    let mut tries = 0;
    // Each request gives up after 2 seconds of waiting, so on a slow machine
    // one may be over before the two meet. Then they do it again, with a new
    // question. Nothing else is a reason to: the log of the try must say it.
    loop {
        tries += 1;
        assert!(tries <= 10, "the two never meet");
        let (_listening, log) = capture_errors();
        let question = format!("c1-q{tries}");
        let first = sent(&pool, &c.ana, &question).await;
        let second = sent(&pool, &c.bia, &question).await;
        let mut held = pool.begin().await.unwrap();
        sqlx::query("SELECT 1 FROM question_reports WHERE id = $1 FOR UPDATE")
            .bind(first)
            .execute(&mut *held)
            .await
            .unwrap();
        let one = start(first, &c.moderator);
        let other = start(second, &c.other);
        let met = waits_with(&pool, 2, &[&one, &other]).await;
        // Sent after both read the group, so it stays open.
        let later = sent(&pool, &c.owner, &question).await;
        held.rollback().await.unwrap();

        let mut answers = [finish(one).await, finish(other).await];
        let failed = answers.iter().filter(|a| **a == FAILED).count();
        assert_eq!(log.out_of_time(), failed, "{}", log.text());
        if failed == 0 {
            assert!(met, "{answers:?}");
            answers.sort_by_key(|(status, _)| *status);
            assert_eq!(answers, [DONE, refused(409, "already_closed")]);
            let left = listed(&c.app, &c.moderator).await;
            assert_eq!(left.last(), Some(&vec![later]));
            break;
        }
    }
}

/// A report arrives while a group is being closed, and a second moderator
/// closes the group by its old id: they are told it was closed, and the new
/// report, which they did not name, stays open.
#[sqlx::test]
async fn a_late_closing_leaves_the_new_report(pool: PgPool) {
    let c = cast(&pool).await;
    let mut tries = 0;
    // Done again only when the request ran out of time before the first
    // closing ended, as in `two_closings_at_once_are_one`.
    loop {
        tries += 1;
        assert!(tries <= 10, "the request never waits for the closing");
        let (_listening, log) = capture_errors();
        let question = format!("c1-q{tries}");
        let old = sent(&pool, &c.ana, &question).await;
        // The first closing, by hand, to stop before its commit.
        let mut first = pool.begin().await.unwrap();
        sqlx::query("UPDATE question_reports SET closed_at = now() WHERE id = $1")
            .bind(old)
            .execute(&mut *first)
            .await
            .unwrap();
        let new = sent(&pool, &c.bia, &question).await;
        let (app, cookie) = (c.app.clone(), c.other.cookie.clone());
        let late: Running =
            tokio::spawn(
                async move { call(&app, "POST", &close_uri(old), Some(&cookie), "").await },
            );
        // It has read both reports as open, and waits for the old one.
        let met = waits_with(&pool, 1, &[&late]).await;
        first.commit().await.unwrap();

        let answer = finish(late).await;
        let failed = usize::from(answer == FAILED);
        assert_eq!(log.out_of_time(), failed, "{}", log.text());
        if failed == 0 {
            assert!(met, "{answer:?}");
            assert_eq!(answer, refused(409, "already_closed"));
            let left = listed(&c.app, &c.moderator).await;
            assert_eq!(left.last(), Some(&vec![new]));
            break;
        }
    }
}

/// `n` reports by `who`, each of another question.
async fn fill(pool: &PgPool, who: &Who, n: usize) {
    sqlx::query(
        "INSERT INTO question_reports
             (account_id, place, source, question, variant, lang, quiz_digest, category)
         SELECT $1, 'chapter', 'dns', 'c1-q' || n, '', 'pt', 'd', 'typo'
         FROM generate_series(1, $2) AS n",
    )
    .bind(who.id)
    .bind(i32::try_from(n).unwrap())
    .execute(pool)
    .await
    .unwrap();
}

/// The list is one bounded read, and says when there is more.
#[sqlx::test]
async fn the_list_is_bounded(pool: PgPool) {
    let c = cast(&pool).await;
    let page = QUESTION_REPORTS_PAGE;
    fill(&pool, &c.ana, page).await;
    let list: QuestionReports = read(&c.app, QUESTIONS, &c.moderator).await;
    assert_eq!((list.groups.len(), list.more), (page, false));
    sent(&pool, &c.bia, "c2-q1").await;
    let list: QuestionReports = read(&c.app, QUESTIONS, &c.moderator).await;
    assert_eq!((list.groups.len(), list.more), (page, true));
    assert_eq!(list.groups[0].question, "c1-q1");
}

/// The last group of the page is cut: its count is of all its open reports,
/// also those not listed, and closing closes them all.
#[sqlx::test]
async fn a_cut_group_has_the_true_count(pool: PgPool) {
    let c = cast(&pool).await;
    fill(&pool, &c.ana, QUESTION_REPORTS_PAGE - 1).await;
    let shown = sent(&pool, &c.ana, "c2-q1").await;
    sent(&pool, &c.bia, "c2-q1").await;
    sent(&pool, &c.other, "c2-q1").await;
    // Of another text, and closed: neither counts.
    sent_as(&pool, &c.owner, "c2-q1", "", "en").await;
    let closed = sent(&pool, &c.moderator, "c2-q1").await;
    let close_it =
        "UPDATE question_reports SET closed_at = now() - interval '80 days' WHERE id = $1";
    run(&pool, close_it, closed).await;
    let closed_at = async || -> String {
        sqlx::query_scalar("SELECT closed_at::text FROM question_reports WHERE id = $1")
            .bind(closed)
            .fetch_one(&pool)
            .await
            .unwrap()
    };
    let before = closed_at().await;

    let list: QuestionReports = read(&c.app, QUESTIONS, &c.moderator).await;
    assert!(list.more);
    assert_eq!(list.groups[0].open, 1);
    let cut = list.groups.last().unwrap();
    let ids: Vec<i64> = cut.reports.iter().map(|report| report.id).collect();
    assert_eq!((ids, cut.open), (vec![shown], 3));

    assert_eq!(close(&c.app, &c.moderator, shown).await, DONE);
    let list: QuestionReports = read(&c.app, QUESTIONS, &c.moderator).await;
    let last = list.groups.last().unwrap();
    assert_eq!((last.lang, last.open, list.more), (Lang::En, 1, false));
    // The 90 days of the one closed before do not start again.
    assert_eq!(closed_at().await, before);
}
