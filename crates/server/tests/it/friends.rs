//! Friend requests and friendships (M5 Task 4, ADR 055). Blocks made
//! straight through `safety::apply` are tested next to the code, in
//! `friends.rs`; here one comes from the room. The export and the deletion
//! are in `privacy.rs`.
//!
//! The tests need a PostgreSQL through `DATABASE_URL`, as in `chat.rs`.

use std::time::Duration;

use lambdaria_server::friends::{
    self, Accepted, Asked, Entry, Lists, MAX_FRIENDS, MAX_SENT, REQUESTS_PER_WINDOW, Refusal,
    RequestLimit,
};
use lambdaria_server::retention::Rule;
use lambdaria_shared::protocol::{ClientMsg, Lang};
use sqlx::PgPool;

use crate::support::chat::{account, join, next_hidden, send, settings, spawn_server};
use crate::support::locks::waits_with;
use crate::support::moderation::purge;

/// The life of a request, in seconds.
const THIRTY_DAYS: i64 = 30 * 24 * 60 * 60;

const NOT_AVAILABLE: Asked = Asked::Refused(Refusal::NotAvailable);
const GONE: Accepted = Accepted::Refused(Refusal::NotAvailable);

/// An account with a finished profile.
async fn person(pool: &PgPool, name: &str) -> i64 {
    sqlx::query_scalar(
        "INSERT INTO accounts (display_name, profile_done_at) VALUES ($1, now()) RETURNING id",
    )
    .bind(name)
    .fetch_one(pool)
    .await
    .unwrap()
}

async fn people<const N: usize>(pool: &PgPool) -> [i64; N] {
    let mut ids = [0; N];
    for (n, id) in ids.iter_mut().enumerate() {
        *id = person(pool, &format!("player {n}")).await;
    }
    ids
}

/// `from` asks `to`, under a limit of its own, so the one per minute stays
/// out of the other tests.
async fn ask(pool: &PgPool, from: i64, to: i64) -> Asked {
    friends::ask(pool, &RequestLimit::default(), from, to)
        .await
        .unwrap()
}

async fn lists(pool: &PgPool, account: i64) -> Lists {
    friends::list(pool, account).await.unwrap()
}

fn names(entries: &[Entry]) -> Vec<&str> {
    entries.iter().filter_map(|e| e.name.as_deref()).collect()
}

/// The handle of the only request `account` received.
async fn request_to(pool: &PgPool, account: i64) -> String {
    let received = lists(pool, account).await.received;
    assert_eq!(received.len(), 1, "{received:?}");
    received[0].handle.clone()
}

async fn accept(pool: &PgPool, account: i64, handle: &str) -> Accepted {
    friends::accept(pool, account, handle).await.unwrap()
}

async fn decline(pool: &PgPool, account: i64, handle: &str) -> bool {
    friends::decline(pool, account, handle).await.unwrap()
}

async fn remove(pool: &PgPool, account: i64, handle: &str) -> Option<i64> {
    friends::remove(pool, account, handle).await.unwrap()
}

/// Gives `account` `n` friends, without asking.
async fn give_friends(pool: &PgPool, account: i64, n: i64) {
    sqlx::query(
        "WITH them AS (
             INSERT INTO accounts (display_name, profile_done_at)
             SELECT 'friend ' || n, now() FROM generate_series(1, $2) AS n
             RETURNING id
         )
         INSERT INTO friendships (low_id, high_id)
         SELECT LEAST($1, id), GREATEST($1, id) FROM them",
    )
    .bind(account)
    .bind(n)
    .execute(pool)
    .await
    .unwrap();
}

/// Makes the request from `from` to `to` look `secs` old.
async fn age(pool: &PgPool, from: i64, to: i64, secs: i64) {
    let done = sqlx::query(
        "UPDATE friend_requests SET sent_at = now() - make_interval(secs => $3)
         WHERE sender_id = $1 AND recipient_id = $2",
    )
    .bind(from)
    .bind(to)
    .bind(secs as f64)
    .execute(pool)
    .await
    .unwrap();
    assert_eq!(done.rows_affected(), 1);
}

/// `(sender, recipient, sent_at)` of every stored request.
async fn requests(pool: &PgPool) -> Vec<(i64, i64, String)> {
    sqlx::query_as(
        "SELECT sender_id, recipient_id, sent_at::text FROM friend_requests
         ORDER BY sender_id, recipient_id",
    )
    .fetch_all(pool)
    .await
    .unwrap()
}

async fn friendships(pool: &PgPool) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM friendships")
        .fetch_one(pool)
        .await
        .unwrap()
}

/// Runs the two calls so that they certainly overlap: both wait behind a lock
/// on the accounts in `held`, then go on together. A call gives up after 2
/// seconds, so it takes no longer than it must.
async fn at_once<T: Send + 'static>(
    pool: &PgPool,
    held: &[i64],
    first: impl Future<Output = T> + Send + 'static,
    second: impl Future<Output = T> + Send + 'static,
) -> (T, T) {
    let mut lock = pool.begin().await.unwrap();
    sqlx::query("SELECT 1 FROM accounts WHERE id = ANY($1) FOR UPDATE")
        .bind(held)
        .execute(&mut *lock)
        .await
        .unwrap();
    // Book ch. 17 (async tasks): each runs as a task of its own, so both
    // make progress while this one watches the database.
    let first = tokio::spawn(first);
    let second = tokio::spawn(second);
    assert!(
        waits_with(pool, 2, &[&first, &second]).await,
        "one ended before both waited"
    );
    lock.rollback().await.unwrap();
    (first.await.unwrap(), second.await.unwrap())
}

#[sqlx::test]
async fn a_request_is_accepted_and_the_friend_removed_by_either(pool: PgPool) {
    let [ana, bia] = people(&pool).await;
    for remover_is_ana in [true, false] {
        assert_eq!(ask(&pool, ana, bia).await, Asked::Pending);
        let sent = lists(&pool, ana).await;
        assert_eq!(names(&sent.sent), ["player 1"]);
        assert!(sent.friends.is_empty() && sent.received.is_empty());
        let got = lists(&pool, bia).await;
        assert_eq!(names(&got.received), ["player 0"]);
        assert!(got.friends.is_empty() && got.sent.is_empty());

        let handle = request_to(&pool, bia).await;
        assert_eq!(
            accept(&pool, bia, &handle).await,
            Accepted::Friends { other: ana }
        );
        assert_eq!(names(&lists(&pool, ana).await.friends), ["player 1"]);
        assert_eq!(names(&lists(&pool, bia).await.friends), ["player 0"]);
        assert!(requests(&pool).await.is_empty());
        // Asking a friend changes nothing.
        assert_eq!(ask(&pool, ana, bia).await, Asked::Friends);
        assert_eq!(ask(&pool, bia, ana).await, Asked::Friends);
        assert!(requests(&pool).await.is_empty());

        let (who, other) = if remover_is_ana {
            (ana, bia)
        } else {
            (bia, ana)
        };
        let handle = lists(&pool, who).await.friends[0].handle.clone();
        assert_eq!(remove(&pool, who, &handle).await, Some(other));
        assert_eq!(remove(&pool, who, &handle).await, None);
        assert_eq!(lists(&pool, ana).await, Lists::default());
        assert_eq!(lists(&pool, bia).await, Lists::default());
    }
}

#[sqlx::test]
async fn a_handle_serves_only_whom_it_is_for(pool: PgPool) {
    let [ana, bia, caio] = people(&pool).await;
    ask(&pool, ana, bia).await;
    let handle = request_to(&pool, bia).await;
    // Its sender, a third account, a handle nobody has and no handle at all
    // get one answer.
    let unknown = "3f2b8c1e-9a4d-4e7b-8c2a-1d0e5f6a7b8c";
    for (who, handle) in [
        (ana, handle.as_str()),
        (caio, &handle),
        (bia, unknown),
        (bia, "not-a-handle"),
    ] {
        assert_eq!(accept(&pool, who, handle).await, GONE);
        assert!(!decline(&pool, who, handle).await);
        assert_eq!(remove(&pool, who, handle).await, None);
    }
    assert_eq!(request_to(&pool, bia).await, handle);
    assert_eq!(friendships(&pool).await, 0);

    accept(&pool, bia, &handle).await;
    let friendship = lists(&pool, ana).await.friends[0].handle.clone();
    assert_eq!(remove(&pool, caio, &friendship).await, None);
    assert_eq!(friendships(&pool).await, 1);
}

#[sqlx::test]
async fn nobody_is_asked_who_cannot_be_a_friend(pool: PgPool) {
    let [ana] = people(&pool).await;
    let unfinished: i64 =
        sqlx::query_scalar("INSERT INTO accounts (display_name) VALUES ('new') RETURNING id")
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(ask(&pool, ana, ana).await, NOT_AVAILABLE);
    assert_eq!(ask(&pool, ana, unfinished).await, NOT_AVAILABLE);
    assert_eq!(ask(&pool, unfinished, ana).await, NOT_AVAILABLE);
    assert_eq!(ask(&pool, ana, unfinished + 100).await, NOT_AVAILABLE);
    assert!(requests(&pool).await.is_empty());
}

#[sqlx::test]
async fn a_block_row_refuses_asking_and_accepting(pool: PgPool) {
    let [ana, bia] = people(&pool).await;
    ask(&pool, ana, bia).await;
    let handle = request_to(&pool, bia).await;
    // Put there without the clean-up a real block does, so that only the
    // check at the moment of the action can refuse.
    for (by, of) in [(ana, bia), (bia, ana)] {
        sqlx::query("INSERT INTO blocks (blocker_id, blocked_id) VALUES ($1, $2)")
            .bind(by)
            .bind(of)
            .execute(&pool)
            .await
            .unwrap();
        assert_eq!(ask(&pool, ana, bia).await, NOT_AVAILABLE);
        assert_eq!(ask(&pool, bia, ana).await, NOT_AVAILABLE);
        assert_eq!(accept(&pool, bia, &handle).await, GONE);
        assert_eq!(friendships(&pool).await, 0);
        sqlx::query("DELETE FROM blocks")
            .execute(&pool)
            .await
            .unwrap();
    }
}

#[sqlx::test]
async fn the_sender_never_learns_of_a_refusal(pool: PgPool) {
    let [ana, bia] = people(&pool).await;
    ask(&pool, ana, bia).await;
    let before = lists(&pool, ana).await;
    let stored = requests(&pool).await;
    let handle = request_to(&pool, bia).await;

    assert!(decline(&pool, bia, &handle).await);

    // Gone for the one who declined, and nothing left to answer.
    assert_eq!(lists(&pool, bia).await, Lists::default());
    assert!(!decline(&pool, bia, &handle).await);
    assert_eq!(accept(&pool, bia, &handle).await, GONE);
    // The same for the sender: the list, and asking again.
    assert_eq!(lists(&pool, ana).await, before);
    assert_eq!(ask(&pool, ana, bia).await, Asked::Pending);
    assert_eq!(lists(&pool, ana).await, before);
    assert_eq!(requests(&pool).await, stored, "not even the date moves");
    assert_eq!(lists(&pool, bia).await, Lists::default());

    // Who declined may ask, and then both have said yes (F4).
    assert_eq!(ask(&pool, bia, ana).await, Asked::Friends);
    assert_eq!(friendships(&pool).await, 1);
    assert!(requests(&pool).await.is_empty());
}

/// One tab accepts while another declines: whichever reaches the database
/// first wins, and the other finds nothing to answer.
#[sqlx::test]
async fn an_accept_and_a_decline_at_once_do_not_both_happen(pool: PgPool) {
    for decline_first in [true, false] {
        let [ana, bia] = people(&pool).await;
        ask(&pool, ana, bia).await;
        let handle = request_to(&pool, bia).await;
        let mut held = pool.begin().await.unwrap();
        sqlx::query("SELECT 1 FROM accounts WHERE id IN ($1, $2) FOR UPDATE")
            .bind(ana)
            .bind(bia)
            .execute(&mut *held)
            .await
            .unwrap();
        let spawn_accept = || {
            let (pool, handle) = (pool.clone(), handle.clone());
            // Book ch. 13 (`move`): the task owns its pool and handle.
            tokio::spawn(async move {
                matches!(accept(&pool, bia, &handle).await, Accepted::Friends { .. })
            })
        };
        let spawn_decline = || {
            let (pool, handle) = (pool.clone(), handle.clone());
            tokio::spawn(async move { decline(&pool, bia, &handle).await })
        };
        // One at a time, so that the order in the queue is known.
        let first = if decline_first {
            spawn_decline()
        } else {
            spawn_accept()
        };
        assert!(waits_with(&pool, 1, &[&first]).await, "did not wait");
        let second = if decline_first {
            spawn_accept()
        } else {
            spawn_decline()
        };
        assert!(
            waits_with(&pool, 2, &[&first, &second]).await,
            "did not wait"
        );
        held.rollback().await.unwrap();
        assert!(first.await.unwrap(), "decline first: {decline_first}");
        assert!(!second.await.unwrap(), "decline first: {decline_first}");
    }
}

#[sqlx::test]
async fn asking_back_accepts(pool: PgPool) {
    let [ana, bia] = people(&pool).await;
    assert_eq!(ask(&pool, ana, bia).await, Asked::Pending);
    assert_eq!(ask(&pool, bia, ana).await, Asked::Friends);
    assert_eq!(friendships(&pool).await, 1);
    assert!(requests(&pool).await.is_empty());
}

#[sqlx::test]
async fn crossed_requests_at_once_make_one_friendship(pool: PgPool) {
    for round in 0..10 {
        let [ana, bia] = people(&pool).await;
        let one = pool.clone();
        let two = pool.clone();
        let (a, b) = at_once(
            &pool,
            &[ana, bia],
            async move { ask(&one, ana, bia).await },
            async move { ask(&two, bia, ana).await },
        )
        .await;
        assert!(
            matches!(
                (a, b),
                (Asked::Pending, Asked::Friends) | (Asked::Friends, Asked::Pending)
            ),
            "{a:?} {b:?}"
        );
        assert_eq!(friendships(&pool).await, round + 1);
        assert!(requests(&pool).await.is_empty());
    }
}

#[sqlx::test]
async fn crossed_requests_without_a_held_lock_too(pool: PgPool) {
    for round in 0..30 {
        let [ana, bia] = people(&pool).await;
        // Book ch. 17 (join!): both futures are polled in turn, so their
        // queries reach the database mixed.
        let (a, b) = tokio::join!(ask(&pool, ana, bia), ask(&pool, bia, ana));
        assert!(a == Asked::Friends || b == Asked::Friends, "{a:?} {b:?}");
        assert_eq!(friendships(&pool).await, round + 1);
        assert!(requests(&pool).await.is_empty());
    }
}

#[sqlx::test]
async fn the_twentieth_request_goes_and_the_next_does_not(pool: PgPool) {
    let ana = person(&pool, "Ana").await;
    let others: [i64; MAX_SENT as usize + 1] = people(&pool).await;
    let (last, first) = others.split_last().unwrap();
    for &other in first {
        assert_eq!(ask(&pool, ana, other).await, Asked::Pending);
    }
    let too_many = Asked::Refused(Refusal::TooManyWaiting);
    assert_eq!(ask(&pool, ana, *last).await, too_many);
    // Asking one of the twenty again takes no new place.
    assert_eq!(ask(&pool, ana, first[0]).await, Asked::Pending);

    // A refusal frees nothing.
    let handle = request_to(&pool, first[0]).await;
    assert!(decline(&pool, first[0], &handle).await);
    assert_eq!(ask(&pool, ana, *last).await, too_many);
    assert_eq!(lists(&pool, ana).await.sent.len(), MAX_SENT as usize);
    // The place is free when the declined request expires, not before.
    age(&pool, ana, first[0], THIRTY_DAYS - 60).await;
    assert_eq!(ask(&pool, ana, *last).await, too_many);
    age(&pool, ana, first[0], THIRTY_DAYS + 1).await;
    assert_eq!(ask(&pool, ana, *last).await, Asked::Pending);
}

#[sqlx::test]
async fn two_requests_at_once_do_not_pass_twenty(pool: PgPool) {
    for _ in 0..5 {
        let [ana, bia, caio] = people(&pool).await;
        for _ in 1..MAX_SENT {
            let other = person(&pool, "other").await;
            ask(&pool, ana, other).await;
        }
        let one = pool.clone();
        let two = pool.clone();
        let (a, b) = at_once(
            &pool,
            &[ana],
            async move { ask(&one, ana, bia).await },
            async move { ask(&two, ana, caio).await },
        )
        .await;
        assert!(a == Asked::Pending || b == Asked::Pending);
        assert_eq!(lists(&pool, ana).await.sent.len(), MAX_SENT as usize);
    }
}

#[sqlx::test]
async fn five_requests_a_minute(pool: PgPool) {
    let [ana, bia] = people(&pool).await;
    let limit = RequestLimit::default();
    // Every ask counts, also one that changes nothing.
    for _ in 0..REQUESTS_PER_WINDOW {
        let asked = friends::ask(&pool, &limit, ana, bia).await.unwrap();
        assert_eq!(asked, Asked::Pending);
    }
    let asked = friends::ask(&pool, &limit, ana, bia).await.unwrap();
    assert!(
        matches!(
            asked,
            Asked::Refused(Refusal::SlowDown {
                retry_after_secs: 1..=12
            })
        ),
        "{asked:?}"
    );
    // Another account has its own.
    let other = friends::ask(&pool, &limit, bia, ana).await.unwrap();
    assert_eq!(other, Asked::Friends);
}

#[sqlx::test]
async fn the_hundredth_friend_is_the_last(pool: PgPool) {
    // Each side in turn is the one with the full list.
    for full_is_sender in [true, false] {
        let [full, bia, caio] = people(&pool).await;
        give_friends(&pool, full, MAX_FRIENDS - 1).await;
        let pair = |other| {
            if full_is_sender {
                (full, other)
            } else {
                (other, full)
            }
        };
        let (from, to) = pair(bia);
        ask(&pool, from, to).await;
        let handle = request_to(&pool, to).await;
        assert!(matches!(
            accept(&pool, to, &handle).await,
            Accepted::Friends { .. }
        ));
        assert_eq!(lists(&pool, full).await.friends.len(), MAX_FRIENDS as usize);

        let (from, to) = pair(caio);
        ask(&pool, from, to).await;
        let handle = request_to(&pool, to).await;
        let is_full = Accepted::Refused(Refusal::ListFull);
        assert_eq!(accept(&pool, to, &handle).await, is_full);
        // Nor by asking back, and the request stays.
        let asked = Asked::Refused(Refusal::ListFull);
        assert_eq!(ask(&pool, to, from).await, asked);
        assert_eq!(request_to(&pool, to).await, handle);
        assert_eq!(lists(&pool, full).await.friends.len(), MAX_FRIENDS as usize);
    }
}

/// A friendship is stored with the smaller id first: here the full account is
/// the second of every pair.
#[sqlx::test]
async fn friends_with_older_accounts_count_too(pool: PgPool) {
    let older: [i64; MAX_FRIENDS as usize] = people(&pool).await;
    let [full, bia] = people(&pool).await;
    for other in older {
        sqlx::query("INSERT INTO friendships (low_id, high_id) VALUES ($1, $2)")
            .bind(other)
            .bind(full)
            .execute(&pool)
            .await
            .unwrap();
    }
    ask(&pool, bia, full).await;
    let handle = request_to(&pool, full).await;
    let is_full = Accepted::Refused(Refusal::ListFull);
    assert_eq!(accept(&pool, full, &handle).await, is_full);
    assert_eq!(friendships(&pool).await, MAX_FRIENDS);
}

#[sqlx::test]
async fn two_accepts_at_once_do_not_pass_a_hundred(pool: PgPool) {
    for _ in 0..5 {
        let [full, bia, caio] = people(&pool).await;
        give_friends(&pool, full, MAX_FRIENDS - 1).await;
        ask(&pool, bia, full).await;
        ask(&pool, caio, full).await;
        let received = lists(&pool, full).await.received;
        let (one, two) = (pool.clone(), pool.clone());
        let (first, second) = (received[0].handle.clone(), received[1].handle.clone());
        let (a, b) = at_once(
            &pool,
            &[full],
            async move { accept(&one, full, &first).await },
            async move { accept(&two, full, &second).await },
        )
        .await;
        let is_full = Accepted::Refused(Refusal::ListFull);
        assert!((a == is_full) != (b == is_full), "{a:?} {b:?}");
        assert_eq!(lists(&pool, full).await.friends.len(), MAX_FRIENDS as usize);
    }
}

#[sqlx::test]
async fn a_request_lasts_thirty_days(pool: PgPool) {
    let [ana, bia] = people(&pool).await;
    ask(&pool, ana, bia).await;
    let handle = request_to(&pool, bia).await;

    // A minute before the end it is all there.
    age(&pool, ana, bia, THIRTY_DAYS - 60).await;
    let stored = requests(&pool).await;
    assert_eq!(request_to(&pool, bia).await, handle);
    assert_eq!(lists(&pool, ana).await.sent.len(), 1);
    assert_eq!(ask(&pool, ana, bia).await, Asked::Pending);
    assert_eq!(requests(&pool).await, stored);
    assert_eq!(purge(&pool, Rule::FriendRequests).await, 0);

    // After it, it counts for nothing, purged or not.
    age(&pool, ana, bia, THIRTY_DAYS + 1).await;
    assert_eq!(lists(&pool, ana).await, Lists::default());
    assert_eq!(lists(&pool, bia).await, Lists::default());
    assert_eq!(accept(&pool, bia, &handle).await, GONE);
    assert!(!decline(&pool, bia, &handle).await);
    // Asked again, it is a new request.
    assert_eq!(ask(&pool, ana, bia).await, Asked::Pending);
    assert_ne!(request_to(&pool, bia).await, handle);

    age(&pool, ana, bia, THIRTY_DAYS + 1).await;
    assert_eq!(purge(&pool, Rule::FriendRequests).await, 1);
    assert!(requests(&pool).await.is_empty());
}

#[sqlx::test]
async fn an_expired_request_the_other_way_does_not_make_friends(pool: PgPool) {
    let [ana, bia] = people(&pool).await;
    ask(&pool, ana, bia).await;
    age(&pool, ana, bia, THIRTY_DAYS + 1).await;
    assert_eq!(ask(&pool, bia, ana).await, Asked::Pending);
    assert_eq!(friendships(&pool).await, 0);
}

/// Each of the three lists starts with the newest. The dates are set by hand,
/// in an order that is neither the one of the rows nor its reverse.
#[sqlx::test]
async fn each_list_is_newest_first(pool: PgPool) {
    let [ana] = people(&pool).await;
    for (name, days) in [("middle", 2), ("oldest", 3), ("newest", 1)] {
        let friend = person(&pool, &format!("friend {name}")).await;
        ask(&pool, ana, friend).await;
        ask(&pool, friend, ana).await;
        sqlx::query(
            "UPDATE friendships SET since = now() - make_interval(days => $2)
             WHERE high_id = $1",
        )
        .bind(friend)
        .bind(days)
        .execute(&pool)
        .await
        .unwrap();

        let asker = person(&pool, &format!("asker {name}")).await;
        ask(&pool, asker, ana).await;
        age(&pool, asker, ana, i64::from(days) * 60).await;

        let asked = person(&pool, &format!("asked {name}")).await;
        ask(&pool, ana, asked).await;
        age(&pool, ana, asked, i64::from(days) * 60).await;
    }
    let got = lists(&pool, ana).await;
    assert_eq!(
        names(&got.friends),
        ["friend newest", "friend middle", "friend oldest"]
    );
    assert_eq!(
        names(&got.received),
        ["asker newest", "asker middle", "asker oldest"]
    );
    assert_eq!(
        names(&got.sent),
        ["asked newest", "asked middle", "asked oldest"]
    );
}

/// Two tabs remove the same friend: only one of them does it.
#[sqlx::test]
async fn two_removes_at_once_remove_once(pool: PgPool) {
    let [ana, bia] = people(&pool).await;
    ask(&pool, ana, bia).await;
    ask(&pool, bia, ana).await;
    let handle = lists(&pool, ana).await.friends[0].handle.clone();
    let (one, two) = (pool.clone(), pool.clone());
    let (first, second) = (handle.clone(), handle);
    let (a, b) = at_once(
        &pool,
        &[ana, bia],
        async move { remove(&one, ana, &first).await },
        async move { remove(&two, ana, &second).await },
    )
    .await;
    assert!(
        matches!((a, b), (Some(other), None) | (None, Some(other)) if other == bia),
        "{a:?} {b:?}"
    );
    assert_eq!(friendships(&pool).await, 0);
}

/// Two tabs decline the same request: only one of them does it.
#[sqlx::test]
async fn two_declines_at_once_decline_once(pool: PgPool) {
    let [ana, bia] = people(&pool).await;
    ask(&pool, ana, bia).await;
    let handle = request_to(&pool, bia).await;
    let (one, two) = (pool.clone(), pool.clone());
    let (first, second) = (handle.clone(), handle);
    let (a, b) = at_once(
        &pool,
        &[ana, bia],
        async move { decline(&one, bia, &first).await },
        async move { decline(&two, bia, &second).await },
    )
    .await;
    assert!(a != b, "{a} {b}");
}

/// The block a player makes from the room, over the real connection.
#[sqlx::test]
async fn a_block_from_the_room_ends_the_friendship(pool: PgPool) {
    let (ana, ana_cookie) = account(&pool, "Ana", Lang::Pt, 0).await;
    let (bia, bia_cookie) = account(&pool, "Bia", Lang::Pt, 0).await;
    ask(&pool, ana, bia).await;
    ask(&pool, bia, ana).await;
    assert_eq!(friendships(&pool).await, 1);
    let url = spawn_server(settings(), Some(pool.clone())).await;
    let mut first = join(url, Some(&ana_cookie), Lang::Pt).await;
    let second = join(url, Some(&bia_cookie), Lang::Pt).await;
    send(&mut first, ClientMsg::Block { id: second.id }).await;
    // The new hidden list comes after the block is stored.
    tokio::time::timeout(Duration::from_secs(20), async {
        while next_hidden(&mut first.client).await.is_empty() {}
    })
    .await
    .expect("the block takes effect");
    assert_eq!(friendships(&pool).await, 0);
    assert_eq!(ask(&pool, bia, ana).await, NOT_AVAILABLE);
}
