//! Guest receipts and the claim on login (M3 Task 11, ADR 031): a guest's
//! finished chapter comes back signed, a new connection of the guest gets
//! it back with `GuestProgress`, and `POST /me/progress/claim` makes it
//! the account's. Forged, old and out-of-bounds receipts are ignored, not
//! refused. Against the synthetic study fixtures (ADR 004).
//!
//! The tests need a PostgreSQL through `DATABASE_URL`, as in
//! `tests/it/study.rs`; each gets a fresh database with the migrations
//! applied. `key_is_never_logged` is in `tests/logs/receipt_logs.rs`, with the
//! other tests that read the logs.

use axum::http::StatusCode;
use lambdaria_server::clock::Clock;
use lambdaria_server::progress;
use lambdaria_server::receipt::{self, MAX_AGE_SECS, ReceiptKey};
use lambdaria_shared::content::{BossId, IslandRef};
use lambdaria_shared::progress::{ChapterProgress, Progress};
use lambdaria_shared::protocol::{ClientMsg, Lang, ServerMsg, StudyRefusal};
use lambdaria_shared::study::{ClaimResult, Receipt, ReceiptKind};
use sqlx::PgPool;
use std::time::Duration;

use crate::support::chat::{CLIENT_ORIGIN, account, join};
use crate::support::study::{
    catalog, claim, guest_receipt, m, refused, spawn_study_app, spawn_study_server, start, studier,
    study_router, study_settings,
};

/// The first review of a master finished now, by the system clock.
fn first_review() -> Option<progress::FirstReview> {
    Some(progress::FirstReview {
        now: Clock::System.now_secs(),
        day: Duration::from_secs(86_400),
    })
}

fn chapter(master: &str, chapter: u8, extra: bool) -> ReceiptKind {
    ReceiptKind::Chapter {
        master: m(master),
        chapter,
        extra,
    }
}

/// Receipts the server must ignore, next to a good one: a MAC copied onto
/// another chapter, one signed 31 days ago, and one for a master on the
/// core's second island (Algorithms), which guests may not play. The last
/// two are signed with the server's real key, so only their content is
/// wrong.
async fn bad_receipts(pool: &PgPool, good: &Receipt) -> Vec<Receipt> {
    let key = ReceiptKey::load_or_create(pool).await.unwrap();
    let now = receipt::now_secs();
    let mut forged = good.clone();
    forged.kind = chapter("packet-loss", 1, false);
    vec![
        forged,
        receipt::issue(
            &key,
            chapter("packet-loss", 1, false),
            now - MAX_AGE_SECS - 1,
        ),
        receipt::issue(&key, chapter("sorting", 1, false), now),
    ]
}

fn claim_body(receipts: &[Receipt]) -> String {
    serde_json::json!({ "receipts": receipts }).to_string()
}

#[sqlx::test]
async fn guest_progress_restores_session_progress(pool: PgPool) {
    let catalog = catalog(&pool, true).await;
    let addr = spawn_study_server(study_settings(), Some(pool.clone()), Some(catalog)).await;

    // A guest finishes chapter 1 and gets its receipt.
    let receipt = guest_receipt(addr).await;
    assert_eq!(receipt.kind, chapter("round-trip-time", 1, false));
    assert_eq!(receipt.mac.len(), 64, "{receipt:?}");
    // Nothing is stored for a guest.
    let (rows,): (i64,) = sqlx::query_as("SELECT count(*) FROM progress_chapters")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(rows, 0);

    // A new connection of the guest starts from nothing...
    let (mut rec, _, snapshot) = studier(addr, None).await;
    assert_eq!(snapshot, None);
    assert_eq!(
        rec.ask(start("round-trip-time", 2)).await,
        refused(StudyRefusal::OutOfOrder)
    );
    // ...until it sends its receipts back. The bad ones are ignored, and
    // do not lose the good one.
    let mut receipts = bad_receipts(&pool, &receipt).await;
    receipts.push(receipt);
    let ServerMsg::Progress { progress: view } =
        rec.ask(ClientMsg::GuestProgress { receipts }).await
    else {
        panic!("expected the progress after GuestProgress");
    };
    let mut expected = Progress::default();
    expected.chapters.insert(
        m("round-trip-time"),
        ChapterProgress {
            required_done: 1,
            extra_done: false,
        },
    );
    assert_eq!(view.progress, expected);
    assert!(view.reviews_due.is_empty());

    // The extra chapter may start now, and finishing it brings its own
    // receipt.
    assert!(matches!(
        rec.ask(start("round-trip-time", 2)).await,
        ServerMsg::ChapterStarted { chapter: 2, .. }
    ));
}

#[sqlx::test]
async fn forged_and_old_receipts_are_ignored_on_the_socket(pool: PgPool) {
    let catalog = catalog(&pool, true).await;
    let addr = spawn_study_server(study_settings(), Some(pool.clone()), Some(catalog)).await;
    let receipt = guest_receipt(addr).await;

    // Only bad receipts: nothing is restored, and nothing is refused.
    let (mut rec, ..) = studier(addr, None).await;
    let receipts = bad_receipts(&pool, &receipt).await;
    let ServerMsg::Progress { progress: view } =
        rec.ask(ClientMsg::GuestProgress { receipts }).await
    else {
        panic!("expected the progress after GuestProgress");
    };
    assert_eq!(view.progress, Progress::default());
    // The connection goes on as before.
    assert!(matches!(
        rec.ask(start("round-trip-time", 1)).await,
        ServerMsg::ChapterStarted { .. }
    ));
}

#[sqlx::test]
async fn claim_merges_and_is_idempotent(pool: PgPool) {
    let (ana, cookie) = account(&pool, "Ana", Lang::En, 0).await;
    let catalog = catalog(&pool, true).await;
    let addr =
        spawn_study_server(study_settings(), Some(pool.clone()), Some(catalog.clone())).await;
    let app = study_router(&pool, catalog);
    let receipt = guest_receipt(addr).await;
    let mut receipts = bad_receipts(&pool, &receipt).await;
    receipts.push(receipt);
    let body = claim_body(&receipts);

    let (status, answer) = claim(&app, Some(&cookie), Some(CLIENT_ORIGIN), &body).await;
    assert_eq!(status, StatusCode::OK, "{answer}");
    let answer: ClaimResult = serde_json::from_str(&answer).unwrap();
    assert_eq!(
        answer,
        ClaimResult {
            merged: 1,
            ignored: 3
        }
    );
    let after_first = progress::load(&pool, ana).await.unwrap();
    let done = ChapterProgress {
        required_done: 1,
        extra_done: false,
    };
    assert_eq!(after_first.chapters.get(&m("round-trip-time")), Some(&done));
    assert_eq!(after_first.chapters.len(), 1);
    let (master_done,): (bool,) = sqlx::query_as(
        "SELECT master_done_at IS NOT NULL FROM progress_chapters WHERE account_id = $1",
    )
    .bind(ana)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert!(master_done, "round-trip-time has one required chapter");
    // The claimed master gets its first review (ADR 031), once.
    let reviews_sql = "SELECT count(*) FROM reviews WHERE account_id = $1";
    let (reviews,): (i64,) = sqlx::query_as(reviews_sql)
        .bind(ana)
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(reviews, 1);

    // Claiming again: the same answer, and nothing changes.
    let (status, again) = claim(&app, Some(&cookie), Some(CLIENT_ORIGIN), &body).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(serde_json::from_str::<ClaimResult>(&again).unwrap(), answer);
    assert_eq!(progress::load(&pool, ana).await.unwrap(), after_first);

    // Progress only grows: with the extra chapter done on the account, the
    // receipt for chapter 1 takes nothing away.
    let more = ChapterProgress {
        required_done: 1,
        extra_done: true,
    };
    progress::save_chapters(&pool, ana, &m("round-trip-time"), more, first_review())
        .await
        .unwrap();
    claim(&app, Some(&cookie), Some(CLIENT_ORIGIN), &body).await;
    assert_eq!(
        progress::load(&pool, ana).await.unwrap().chapters[&m("round-trip-time")],
        more
    );

    // The account's connections see the chapter.
    let player = join(addr, Some(&cookie), Lang::En).await;
    let view = player.progress.expect("an account gets its progress");
    assert_eq!(view.progress.chapters[&m("round-trip-time")], more);
}

#[sqlx::test]
async fn claim_needs_session_and_origin(pool: PgPool) {
    let (ana, cookie) = account(&pool, "Ana", Lang::En, 0).await;
    let catalog = catalog(&pool, true).await;
    let addr =
        spawn_study_server(study_settings(), Some(pool.clone()), Some(catalog.clone())).await;
    let app = study_router(&pool, catalog);
    let body = claim_body(&[guest_receipt(addr).await]);

    // No session.
    let (status, _) = claim(&app, None, Some(CLIENT_ORIGIN), &body).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    // From another site's page, even with the cookie.
    let (status, _) = claim(&app, Some(&cookie), Some("https://evil.example"), &body).await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    // A body that is not a list of receipts. The last one has a good
    // receipt, in an array: serde alone would read a struct from it.
    let receipts = body.strip_prefix(r#"{"receipts":"#).expect("a claim body");
    let array = format!("[{}]", receipts.strip_suffix('}').expect("a claim body"));
    for bad in ["", "{}", "[]", r#"{"receipts": 3}"#, &array] {
        let (status, _) = claim(&app, Some(&cookie), Some(CLIENT_ORIGIN), bad).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{bad:?}");
    }
    // None of these saved anything.
    assert_eq!(
        progress::load(&pool, ana).await.unwrap(),
        Progress::default()
    );

    // With both, it goes through.
    let (status, answer) = claim(&app, Some(&cookie), Some(CLIENT_ORIGIN), &body).await;
    assert_eq!(status, StatusCode::OK, "{answer}");
    assert_eq!(progress::load(&pool, ana).await.unwrap().chapters.len(), 1);
}

/// A guest's receipts that open the core's second island once claimed:
/// chapter 1 of `round-trip-time` (the networking boss's only master,
/// played as a guest) and a victory over that boss, `lag-wraith`, signed
/// with the server's key as the fight would sign it.
async fn opening_receipts(pool: &PgPool, addr: std::net::SocketAddr) -> Vec<Receipt> {
    let key = ReceiptKey::load_or_create(pool).await.unwrap();
    let boss = ReceiptKind::Boss {
        boss: BossId::new("lag-wraith").unwrap(),
    };
    vec![
        guest_receipt(addr).await,
        receipt::issue(&key, boss, receipt::now_secs()),
    ]
}

/// A claim made while the account plays in another tab: that connection
/// (the seat holder, ADR 039) gets the new progress, then the island the
/// claim opened, without reconnecting.
#[sqlx::test]
async fn claim_pushes_progress_to_live_connection(pool: PgPool) {
    let (_, cookie) = account(&pool, "Ana", Lang::En, 0).await;
    let (addr, app) = spawn_study_app(&pool, catalog(&pool, true).await).await;
    let receipts = opening_receipts(&pool, addr).await;
    let (mut rec, _, snapshot) = studier(addr, Some(&cookie)).await;
    assert_eq!(snapshot.unwrap().progress, Progress::default());

    let (status, answer) = claim(
        &app,
        Some(&cookie),
        Some(CLIENT_ORIGIN),
        &claim_body(&receipts),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{answer}");
    let ServerMsg::Progress { progress: view } = rec.next().await else {
        panic!("expected the progress pushed after the claim");
    };
    assert_eq!(view.progress.chapters.len(), 1);
    assert!(
        view.progress
            .bosses
            .contains(&BossId::new("lag-wraith").unwrap())
    );
    // The master claimed is due for review later, not now.
    assert!(view.reviews_due.is_empty());
    assert_eq!(
        rec.next().await,
        ServerMsg::IslandOpened {
            island: IslandRef::try_from("core/algorithms".to_string()).unwrap()
        }
    );

    // Claiming the same receipts again opens nothing: only the progress
    // comes, and the connection goes on as before.
    claim(
        &app,
        Some(&cookie),
        Some(CLIENT_ORIGIN),
        &claim_body(&receipts),
    )
    .await;
    let ServerMsg::Progress { progress: again } = rec.next().await else {
        panic!("expected the progress pushed after the second claim");
    };
    assert_eq!(again, view);
    assert!(matches!(
        rec.ask(start("round-trip-time", 2)).await,
        ServerMsg::ChapterStarted { chapter: 2, .. }
    ));
}

/// With no live connection there is nobody to tell: the claim still
/// succeeds, and the next connection gets the progress at its `Welcome`.
#[sqlx::test]
async fn claim_without_connection_is_fine(pool: PgPool) {
    let (ana, cookie) = account(&pool, "Ana", Lang::En, 0).await;
    let (addr, app) = spawn_study_app(&pool, catalog(&pool, true).await).await;
    let receipts = opening_receipts(&pool, addr).await;
    // A connection that already ended does not count either.
    let (rec, ..) = studier(addr, Some(&cookie)).await;
    drop(rec);

    let (status, answer) = claim(
        &app,
        Some(&cookie),
        Some(CLIENT_ORIGIN),
        &claim_body(&receipts),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{answer}");
    assert_eq!(
        serde_json::from_str::<ClaimResult>(&answer).unwrap(),
        ClaimResult {
            merged: 2,
            ignored: 0
        }
    );
    let stored = progress::load(&pool, ana).await.unwrap();
    assert_eq!(stored.bosses.len(), 1);

    let (_, _, snapshot) = studier(addr, Some(&cookie)).await;
    assert_eq!(snapshot.unwrap().progress, stored);
}
