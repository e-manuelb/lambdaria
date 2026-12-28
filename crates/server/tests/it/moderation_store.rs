//! Moderation in the database (M9 Task 4): who is an owner or a moderator,
//! which sanctions are active, and when a new one may replace another.
//!
//! The tests need a PostgreSQL through `DATABASE_URL`, as in
//! `tests/it/chat.rs`; each gets a fresh database with the migrations applied.

use std::process::Command;
use std::time::Duration;

use crate::support::chat;
use lambdaria_server::config::Owners;
use lambdaria_server::moderation::role_of;
use lambdaria_server::moderation::sanctions::{
    ActiveSanctions, NewSanction, SanctionError, active, apply, lift,
};
use lambdaria_shared::moderation::{
    ModAction, ModMessage, OwnSanction, ReportCategory, Role, SanctionKind, SanctionLength,
};
use lambdaria_shared::protocol::Lang;
use sqlx::PgPool;
use sqlx::postgres::PgTransaction;

/// A row of the history: actor, target, sanction and kind.
type HistoryRow = (Option<i64>, Option<i64>, Option<i64>, String);

/// An account's id; the session cookie is not needed here.
async fn account(pool: &PgPool, name: &str) -> i64 {
    chat::account(pool, name, Lang::En, 0).await.0
}

async fn github_id(pool: &PgPool, account: i64) -> i64 {
    sqlx::query_scalar("SELECT provider_user_id::bigint FROM auth_identities WHERE account_id = $1")
        .bind(account)
        .fetch_one(pool)
        .await
        .unwrap()
}

/// A ban of `target` by the moderator `actor`. A test changes a field with
/// `NewSanction { kind: ..., ..ban(...) }`.
fn ban(target: i64, actor: i64, length: SanctionLength) -> NewSanction {
    NewSanction {
        target,
        report: None,
        kind: SanctionKind::Ban,
        rule: ReportCategory::Harassment,
        message: ModMessage::parse("Please read the rules.").unwrap(),
        length,
        actor,
        actor_role: Role::Moderator,
    }
}

/// [`ban`], decided by the owner.
fn owner_ban(target: i64, actor: i64, length: SanctionLength) -> NewSanction {
    NewSanction {
        actor_role: Role::Owner,
        ..ban(target, actor, length)
    }
}

/// [`apply`] in a transaction of its own, committed whatever the answer: a
/// refusal must change nothing even then.
async fn apply_now(pool: &PgPool, new: &NewSanction) -> Result<i64, SanctionError> {
    let mut tx = pool.begin().await.unwrap();
    let result = apply(&mut tx, new).await;
    tx.commit().await.unwrap();
    result
}

/// Every sanction and history row, as text, to compare before and after.
async fn snapshot(pool: &PgPool) -> Vec<String> {
    sqlx::query_scalar(
        "SELECT s::text FROM sanctions s UNION ALL SELECT a::text FROM mod_actions a ORDER BY 1",
    )
    .fetch_all(pool)
    .await
    .unwrap()
}

/// The ids of the sanctions still active, in order.
async fn active_ids(pool: &PgPool) -> Vec<i64> {
    sqlx::query_scalar(
        "SELECT id FROM sanctions WHERE lifted_at IS NULL AND ends_at > now() ORDER BY id",
    )
    .fetch_all(pool)
    .await
    .unwrap()
}

async fn run(pool: &PgPool, sql: &'static str, id: i64) {
    sqlx::query(sql).bind(id).execute(pool).await.unwrap();
}

const DELETE_ACCOUNT: &str = "DELETE FROM accounts WHERE id = $1";
const APPOINT: &str = "INSERT INTO moderators (account_id) VALUES ($1)";

// ---------------------------------------------------------------------------
// Roles
// ---------------------------------------------------------------------------

#[sqlx::test]
async fn no_owners_means_no_role(pool: PgPool) {
    let ana = account(&pool, "Ana").await;
    assert_eq!(role_of(&pool, &Owners::default(), ana).await.unwrap(), None);
    // An account that does not exist has none either.
    assert_eq!(role_of(&pool, &Owners::default(), -1).await.unwrap(), None);
}

#[sqlx::test]
async fn owner_from_github_id(pool: PgPool) {
    let ana = account(&pool, "Ana").await;
    let bia = account(&pool, "Bia").await;
    let owners: Owners = [github_id(&pool, ana).await, 7].into_iter().collect();
    assert_eq!(
        role_of(&pool, &owners, ana).await.unwrap(),
        Some(Role::Owner)
    );
    assert_eq!(role_of(&pool, &owners, bia).await.unwrap(), None);
    // The list holds GitHub ids: an account whose own id is listed is not
    // an owner.
    let own_id: Owners = [bia].into_iter().collect();
    assert_eq!(role_of(&pool, &own_id, bia).await.unwrap(), None);
    // An owner who is also in `moderators` is still the owner.
    run(&pool, APPOINT, ana).await;
    assert_eq!(
        role_of(&pool, &owners, ana).await.unwrap(),
        Some(Role::Owner)
    );
}

/// Another provider's user can have the very id the owner has at GitHub:
/// that is someone else.
#[sqlx::test]
async fn an_id_from_another_provider_is_not_the_owner(pool: PgPool) {
    let ana = account(&pool, "Ana").await;
    let bia = account(&pool, "Bia").await;
    let owner_id = github_id(&pool, ana).await;
    let owners: Owners = [owner_id].into_iter().collect();
    // GitHub is the only provider so far, and a CHECK says so. It goes in
    // this test's own database, as the migration of a second one would do.
    sqlx::query("ALTER TABLE auth_identities DROP CONSTRAINT auth_identities_provider_check")
        .execute(&pool)
        .await
        .unwrap();
    sqlx::query(
        "UPDATE auth_identities SET provider = 'other', provider_user_id = $2::bigint::text
         WHERE account_id = $1",
    )
    .bind(bia)
    .bind(owner_id)
    .execute(&pool)
    .await
    .unwrap();
    assert_eq!(role_of(&pool, &owners, bia).await.unwrap(), None);
    assert_eq!(
        role_of(&pool, &owners, ana).await.unwrap(),
        Some(Role::Owner)
    );
}

#[sqlx::test]
async fn moderator_from_table(pool: PgPool) {
    let ana = account(&pool, "Ana").await;
    let bia = account(&pool, "Bia").await;
    // Inside a transaction, which sees its own row before the commit.
    let mut tx = pool.begin().await.unwrap();
    sqlx::query(APPOINT)
        .bind(ana)
        .execute(&mut *tx)
        .await
        .unwrap();
    let nobody = Owners::default();
    assert_eq!(
        role_of(&mut *tx, &nobody, ana).await.unwrap(),
        Some(Role::Moderator)
    );
    tx.commit().await.unwrap();
    assert_eq!(
        role_of(&pool, &nobody, ana).await.unwrap(),
        Some(Role::Moderator)
    );
    assert_eq!(role_of(&pool, &nobody, bia).await.unwrap(), None);
    // Removed: no role from the next question on.
    run(&pool, "DELETE FROM moderators WHERE account_id = $1", ana).await;
    assert_eq!(role_of(&pool, &nobody, ana).await.unwrap(), None);
}

/// The real binary, with a malformed `LAMBDARIA_OWNERS`: it stops, and says
/// which setting is wrong without repeating an id.
#[test]
fn malformed_owners_stop_the_server() {
    for value in ["*", "583231;", "583231,octocat"] {
        let output = Command::new(env!("CARGO_BIN_EXE_lambdaria-server"))
            .env("LAMBDARIA_OWNERS", value)
            // Nothing listens there: were the value accepted, the server
            // would still stop, but over the database.
            .env("DATABASE_URL", "postgres://nobody@127.0.0.1:1/none")
            .env("LAMBDARIA_BIND", "127.0.0.1:0")
            .output()
            .unwrap();
        let log = String::from_utf8_lossy(&output.stdout);
        assert!(!output.status.success(), "{value}: {log}");
        assert!(log.contains("LAMBDARIA_OWNERS"), "{value}: {log}");
        assert!(!log.contains("583231"), "{value}: {log}");
    }
}

// ---------------------------------------------------------------------------
// Sanctions
// ---------------------------------------------------------------------------

#[sqlx::test]
async fn an_active_sanction_reads_back(pool: PgPool) {
    let ana = account(&pool, "Ana").await;
    let moderator = account(&pool, "Mod").await;
    assert_eq!(
        active(&pool, ana).await.unwrap(),
        ActiveSanctions::default()
    );

    let id = apply_now(&pool, &ban(ana, moderator, SanctionLength::Days7))
        .await
        .unwrap();
    let (length, ends_at): (i64, i64) = sqlx::query_as(
        "SELECT extract(epoch FROM ends_at - starts_at)::bigint,
                ceil(extract(epoch FROM ends_at))::bigint
         FROM sanctions WHERE id = $1",
    )
    .bind(id)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(length as u64, SanctionLength::Days7.as_secs());
    assert_eq!(
        active(&pool, ana).await.unwrap(),
        ActiveSanctions {
            mute: None,
            ban: Some(OwnSanction {
                id,
                kind: SanctionKind::Ban,
                rule: ReportCategory::Harassment,
                message: "Please read the rules.".to_string(),
                ends_at: ends_at as u64,
            }),
        }
    );
    // Only the sanctioned account is.
    assert_eq!(
        active(&pool, moderator).await.unwrap(),
        ActiveSanctions::default()
    );
    // The history has the one row, with who, whom and what.
    let history: Vec<HistoryRow> =
        sqlx::query_as("SELECT actor_id, target_id, sanction_id, kind FROM mod_actions")
            .fetch_all(&pool)
            .await
            .unwrap();
    let sanctioned = ModAction::Sanctioned.id().to_string();
    assert_eq!(
        history,
        vec![(Some(moderator), Some(ana), Some(id), sanctioned)]
    );
}

#[sqlx::test]
async fn sanctions_of_two_accounts_do_not_touch(pool: PgPool) {
    let ana = account(&pool, "Ana").await;
    let bia = account(&pool, "Bia").await;
    let moderator = account(&pool, "Mod").await;
    let other = account(&pool, "Other").await;
    // Someone else's longer ban, but of Ana: it does not refuse Bia's, and
    // Bia's does not replace it.
    let anas = apply_now(&pool, &ban(ana, other, SanctionLength::Days30))
        .await
        .unwrap();
    let bias = apply_now(&pool, &ban(bia, moderator, SanctionLength::Day1))
        .await
        .unwrap();
    assert_eq!(active_ids(&pool).await, vec![anas, bias]);
}

#[sqlx::test]
async fn an_unknown_rule_still_bans(pool: PgPool) {
    let ana = account(&pool, "Ana").await;
    let moderator = account(&pool, "Mod").await;
    let id = apply_now(&pool, &ban(ana, moderator, SanctionLength::Day1))
        .await
        .unwrap();
    // As a newer server could leave it, before a rollback to this one.
    run(
        &pool,
        "UPDATE sanctions SET rule = 'from_the_future' WHERE id = $1",
        id,
    )
    .await;
    let ban = active(&pool, ana).await.unwrap().ban.unwrap();
    assert_eq!(ban.rule, ReportCategory::Other);
}

/// The table's list of kinds is written by hand: a missing one would only
/// show in the task that first writes it, after the migration is frozen.
#[sqlx::test]
async fn each_kind_of_action_is_accepted_by_the_table(pool: PgPool) {
    for action in ModAction::ALL {
        let stored = sqlx::query("INSERT INTO mod_actions (kind) VALUES ($1)")
            .bind(action.id())
            .execute(&pool)
            .await;
        assert!(stored.is_ok(), "{}", action.id());
    }
    // And no other: 0027 replaced the check, it did not take it away.
    let unknown = sqlx::query("INSERT INTO mod_actions (kind) VALUES ('from_the_future')")
        .execute(&pool)
        .await
        .unwrap_err();
    let code = unknown.as_database_error().and_then(|e| e.code());
    assert_eq!(code.as_deref(), Some("23514"), "{unknown}"); // check_violation
}

#[sqlx::test]
async fn a_new_ban_replaces_the_old_one(pool: PgPool) {
    let ana = account(&pool, "Ana").await;
    let moderator = account(&pool, "Mod").await;
    let old = apply_now(&pool, &ban(ana, moderator, SanctionLength::Day1))
        .await
        .unwrap();
    let new = apply_now(&pool, &ban(ana, moderator, SanctionLength::Days7))
        .await
        .unwrap();
    assert_eq!(active_ids(&pool).await, vec![new]);
    // The old row ends the moment the new one starts.
    let (same,): (bool,) = sqlx::query_as(
        "SELECT old.lifted_at = new.starts_at FROM sanctions old, sanctions new
         WHERE old.id = $1 AND new.id = $2",
    )
    .bind(old)
    .bind(new)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert!(same);
}

#[sqlx::test]
async fn a_mute_and_a_ban_are_active_together(pool: PgPool) {
    let ana = account(&pool, "Ana").await;
    let moderator = account(&pool, "Mod").await;
    let other = account(&pool, "Other").await;
    apply_now(&pool, &ban(ana, other, SanctionLength::Days30))
        .await
        .unwrap();
    // Shorter than someone else's ban, but another kind: not refused.
    let mute = NewSanction {
        kind: SanctionKind::ChatMute,
        ..ban(ana, moderator, SanctionLength::Hour1)
    };
    apply_now(&pool, &mute).await.unwrap();
    assert_eq!(active_ids(&pool).await.len(), 2);
    let now_active = active(&pool, ana).await.unwrap();
    // Each reads back as its own kind.
    assert_eq!(now_active.mute.unwrap().kind, SanctionKind::ChatMute);
    assert_eq!(now_active.ban.unwrap().kind, SanctionKind::Ban);
}

#[sqlx::test]
async fn ended_and_lifted_do_not_count(pool: PgPool) {
    let ana = account(&pool, "Ana").await;
    let moderator = account(&pool, "Mod").await;
    let none = ActiveSanctions::default();

    // Lifted: once only.
    let first = apply_now(&pool, &ban(ana, moderator, SanctionLength::Day1))
        .await
        .unwrap();
    let mut tx = pool.begin().await.unwrap();
    assert!(lift(&mut tx, first).await.unwrap());
    assert!(!lift(&mut tx, first).await.unwrap(), "already lifted");
    assert!(!lift(&mut tx, -1).await.unwrap(), "no such sanction");
    tx.commit().await.unwrap();
    assert_eq!(active(&pool, ana).await.unwrap(), none);

    // Ended: moved into the past, as if two days went by.
    let second = apply_now(&pool, &ban(ana, moderator, SanctionLength::Day1))
        .await
        .unwrap();
    run(
        &pool,
        "UPDATE sanctions SET starts_at = starts_at - interval '2 days',
                              ends_at = ends_at - interval '2 days'
         WHERE id = $1",
        second,
    )
    .await;
    assert_eq!(active(&pool, ana).await.unwrap(), none);
    let before = snapshot(&pool).await;
    let mut tx = pool.begin().await.unwrap();
    assert!(!lift(&mut tx, second).await.unwrap(), "already ended");
    tx.commit().await.unwrap();

    // A new sanction leaves both old rows as they were.
    let third = apply_now(&pool, &ban(ana, moderator, SanctionLength::Day1))
        .await
        .unwrap();
    assert_eq!(active_ids(&pool).await, vec![third]);
    let after = snapshot(&pool).await;
    assert!(before.iter().all(|row| after.contains(row)), "{after:?}");
}

#[sqlx::test]
async fn a_moderator_cannot_replace_a_longer_sanction_by_someone_else(pool: PgPool) {
    let ana = account(&pool, "Ana").await;
    let moderator = account(&pool, "Mod").await;
    let other = account(&pool, "Other").await;
    apply_now(&pool, &ban(ana, other, SanctionLength::Days30))
        .await
        .unwrap();

    let before = snapshot(&pool).await;
    let refused = apply_now(&pool, &ban(ana, moderator, SanctionLength::Days7)).await;
    assert!(
        matches!(refused, Err(SanctionError::LongerActive)),
        "{refused:?}"
    );
    assert_eq!(snapshot(&pool).await, before);

    // The giver's account is gone: still someone else's.
    run(&pool, DELETE_ACCOUNT, other).await;
    let before = snapshot(&pool).await;
    let refused = apply_now(&pool, &ban(ana, moderator, SanctionLength::Days7)).await;
    assert!(
        matches!(refused, Err(SanctionError::LongerActive)),
        "{refused:?}"
    );
    assert_eq!(snapshot(&pool).await, before);
}

/// Once lifted, someone else's longer sanction no longer stands in the way,
/// although its end is still in the future.
#[sqlx::test]
async fn a_lifted_longer_sanction_does_not_block_a_shorter_one(pool: PgPool) {
    let ana = account(&pool, "Ana").await;
    let moderator = account(&pool, "Mod").await;
    let other = account(&pool, "Other").await;
    let longer = apply_now(&pool, &ban(ana, other, SanctionLength::Days30))
        .await
        .unwrap();
    let mut tx = pool.begin().await.unwrap();
    assert!(lift(&mut tx, longer).await.unwrap());
    tx.commit().await.unwrap();

    let shorter = apply_now(&pool, &ban(ana, moderator, SanctionLength::Day1))
        .await
        .unwrap();
    assert_eq!(active_ids(&pool).await, vec![shorter]);
}

/// Makes `clock_timestamp()` answer a fixed time in this transaction, so
/// two sanctions can end at exactly the same moment. PostgreSQL looks a
/// function up along `search_path`, and naming `pg_catalog` last puts our
/// function before the built-in one.
async fn freeze_clock(tx: &mut PgTransaction<'_>) {
    for sql in [
        "CREATE SCHEMA frozen",
        "CREATE TABLE frozen.clock AS SELECT pg_catalog.clock_timestamp() AS at",
        "CREATE FUNCTION frozen.clock_timestamp() RETURNS timestamptz
             LANGUAGE sql AS 'SELECT at FROM frozen.clock'",
        "SET LOCAL search_path = frozen, public, pg_catalog",
    ] {
        sqlx::query(sql).execute(&mut **tx).await.unwrap();
    }
}

#[sqlx::test]
async fn a_moderator_replaces_a_shorter_one_or_their_own(pool: PgPool) {
    let ana = account(&pool, "Ana").await;
    let moderator = account(&pool, "Mod").await;
    let other = account(&pool, "Other").await;
    // Someone else's, which ends earlier.
    apply_now(&pool, &ban(ana, other, SanctionLength::Day1))
        .await
        .unwrap();
    let longer = apply_now(&pool, &ban(ana, moderator, SanctionLength::Days30))
        .await
        .unwrap();
    assert_eq!(active_ids(&pool).await, vec![longer]);
    // Their own, although it ends later.
    let shorter = apply_now(&pool, &ban(ana, moderator, SanctionLength::Day1))
        .await
        .unwrap();
    assert_eq!(active_ids(&pool).await, vec![shorter]);

    // Someone else's, which ends at exactly the same time.
    let bia = account(&pool, "Bia").await;
    let mut tx = pool.begin().await.unwrap();
    freeze_clock(&mut tx).await;
    let first = apply(&mut tx, &ban(bia, other, SanctionLength::Days7))
        .await
        .unwrap();
    let second = apply(&mut tx, &ban(bia, moderator, SanctionLength::Days7))
        .await
        .unwrap();
    let ends: Vec<(bool, bool)> = sqlx::query_as(
        "SELECT lifted_at IS NULL, ends_at = (SELECT ends_at FROM sanctions WHERE id = $1)
         FROM sanctions WHERE id IN ($1, $2) ORDER BY id",
    )
    .bind(first)
    .bind(second)
    .fetch_all(&mut *tx)
    .await
    .unwrap();
    assert_eq!(ends, vec![(false, true), (true, true)]);
    // One microsecond later is already "longer": refused.
    sqlx::query("UPDATE sanctions SET ends_at = ends_at + interval '1 microsecond' WHERE id = $1")
        .bind(second)
        .execute(&mut *tx)
        .await
        .unwrap();
    let refused = apply(&mut tx, &ban(bia, other, SanctionLength::Days7)).await;
    assert!(
        matches!(refused, Err(SanctionError::LongerActive)),
        "{refused:?}"
    );
}

#[sqlx::test]
async fn the_owner_replaces_any_sanction(pool: PgPool) {
    let ana = account(&pool, "Ana").await;
    let owner = account(&pool, "Owner").await;
    let moderator = account(&pool, "Mod").await;
    apply_now(&pool, &ban(ana, moderator, SanctionLength::Days30))
        .await
        .unwrap();
    let new = apply_now(&pool, &owner_ban(ana, owner, SanctionLength::Day1))
        .await
        .unwrap();
    assert_eq!(active_ids(&pool).await, vec![new]);
}

#[sqlx::test]
async fn a_missing_account_cannot_be_sanctioned(pool: PgPool) {
    let moderator = account(&pool, "Mod").await;
    let refused = apply_now(&pool, &ban(-1, moderator, SanctionLength::Day1)).await;
    assert!(
        matches!(refused, Err(SanctionError::AccountGone)),
        "{refused:?}"
    );
    assert!(snapshot(&pool).await.is_empty());
}

#[sqlx::test]
async fn deleting_an_account_keeps_the_history_without_it(pool: PgPool) {
    let ana = account(&pool, "Ana").await;
    let moderator = account(&pool, "Mod").await;
    run(&pool, APPOINT, moderator).await;
    let id = apply_now(&pool, &ban(ana, moderator, SanctionLength::Days7))
        .await
        .unwrap();
    let links = || async {
        let row: (Option<i64>, Option<i64>, Option<i64>, Option<i64>) = sqlx::query_as(
            "SELECT s.account_id, a.actor_id, a.target_id, a.sanction_id
             FROM sanctions s, mod_actions a",
        )
        .fetch_one(&pool)
        .await
        .unwrap();
        row
    };

    run(&pool, DELETE_ACCOUNT, ana).await;
    assert_eq!(links().await, (None, Some(moderator), None, Some(id)));
    run(&pool, DELETE_ACCOUNT, moderator).await;
    assert_eq!(links().await, (None, None, None, Some(id)));
    let (moderators,): (i64,) = sqlx::query_as("SELECT count(*) FROM moderators")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(moderators, 0);
}

// ---------------------------------------------------------------------------
// Two at once
// ---------------------------------------------------------------------------

/// Starts `apply` on `tx` in a task of its own and returns once PostgreSQL
/// says that connection is waiting for a lock. The task commits.
async fn start_blocked(
    pool: &PgPool,
    mut tx: PgTransaction<'static>,
    new: NewSanction,
) -> tokio::task::JoinHandle<Result<i64, SanctionError>> {
    let (pid,): (i32,) = sqlx::query_as("SELECT pg_backend_pid()")
        .fetch_one(&mut *tx)
        .await
        .unwrap();
    // Book ch. 17 (tasks): the second moderator runs on its own, since this
    // test must go on to commit the first while that one waits.
    let task = tokio::spawn(async move {
        let result = apply(&mut tx, &new).await;
        tx.commit().await.unwrap();
        result
    });
    for _ in 0..500 {
        let waiting: Option<bool> = sqlx::query_scalar(
            "SELECT wait_event_type = 'Lock' FROM pg_stat_activity WHERE pid = $1",
        )
        .bind(pid)
        .fetch_one(pool)
        .await
        .unwrap();
        if waiting == Some(true) {
            return task;
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    panic!("the second sanction never waited for the first");
}

#[sqlx::test]
async fn two_bans_at_once_leave_one_active(pool: PgPool) {
    let ana = account(&pool, "Ana").await;
    let one = account(&pool, "One").await;
    let two = account(&pool, "Second").await;
    // The second transaction starts first, so its `now()` is older than
    // anything the first one writes.
    let second_tx = pool.begin().await.unwrap();
    let mut first_tx = pool.begin().await.unwrap();
    let first = apply(&mut first_tx, &ban(ana, one, SanctionLength::Day1))
        .await
        .unwrap();
    let waiting = start_blocked(&pool, second_tx, ban(ana, two, SanctionLength::Days7)).await;
    first_tx.commit().await.unwrap();
    let second = waiting.await.unwrap().unwrap();

    assert_eq!(active_ids(&pool).await, vec![second]);
    let (lifted, in_order, recorded): (bool, bool, bool) = sqlx::query_as(
        "SELECT a.lifted_at = b.starts_at, b.starts_at >= a.starts_at,
                (SELECT created_at FROM mod_actions WHERE sanction_id = b.id) = b.starts_at
         FROM sanctions a, sanctions b WHERE a.id = $1 AND b.id = $2",
    )
    .bind(first)
    .bind(second)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert!(lifted && in_order && recorded);
}

#[sqlx::test]
async fn a_moderator_racing_the_owners_longer_ban_is_refused(pool: PgPool) {
    let ana = account(&pool, "Ana").await;
    let owner = account(&pool, "Owner").await;
    let moderator = account(&pool, "Mod").await;
    let second_tx = pool.begin().await.unwrap();
    let mut first_tx = pool.begin().await.unwrap();
    let first = apply(
        &mut first_tx,
        &owner_ban(ana, owner, SanctionLength::Days30),
    )
    .await
    .unwrap();
    let new = ban(ana, moderator, SanctionLength::Days7);
    let waiting = start_blocked(&pool, second_tx, new).await;
    first_tx.commit().await.unwrap();
    let refused = waiting.await.unwrap();

    assert!(
        matches!(refused, Err(SanctionError::LongerActive)),
        "{refused:?}"
    );
    assert_eq!(active_ids(&pool).await, vec![first]);
    assert_eq!(snapshot(&pool).await.len(), 2, "one ban, one action");
}

#[sqlx::test]
async fn a_sanction_racing_the_deletion_finds_no_account(pool: PgPool) {
    let ana = account(&pool, "Ana").await;
    let moderator = account(&pool, "Mod").await;
    let sanction_tx = pool.begin().await.unwrap();
    let mut delete_tx = pool.begin().await.unwrap();
    sqlx::query(DELETE_ACCOUNT)
        .bind(ana)
        .execute(&mut *delete_tx)
        .await
        .unwrap();
    let new = ban(ana, moderator, SanctionLength::Day1);
    let waiting = start_blocked(&pool, sanction_tx, new).await;
    delete_tx.commit().await.unwrap();
    let refused = waiting.await.unwrap();
    assert!(
        matches!(refused, Err(SanctionError::AccountGone)),
        "{refused:?}"
    );
}

#[sqlx::test]
async fn a_sanction_in_progress_does_not_hold_up_a_message(pool: PgPool) {
    let ana = account(&pool, "Ana").await;
    let moderator = account(&pool, "Mod").await;
    let mut tx = pool.begin().await.unwrap();
    apply(&mut tx, &ban(ana, moderator, SanctionLength::Day1))
        .await
        .unwrap();
    // The message's foreign key locks Ana's row too, in a mode that goes
    // together with the sanction's.
    let insert =
        sqlx::query("INSERT INTO messages (room, account_id, text) VALUES ('r', $1, 'hi')")
            .bind(ana)
            .execute(&pool);
    tokio::time::timeout(Duration::from_secs(5), insert)
        .await
        .expect("the message waited for the sanction")
        .unwrap();
    tx.commit().await.unwrap();
}

#[sqlx::test]
async fn an_older_transaction_can_lift(pool: PgPool) {
    let ana = account(&pool, "Ana").await;
    let moderator = account(&pool, "Mod").await;
    // Its `now()` is before the ban's start; the lift must not be.
    let mut older_tx = pool.begin().await.unwrap();
    let id = apply_now(&pool, &ban(ana, moderator, SanctionLength::Day1))
        .await
        .unwrap();
    assert!(lift(&mut older_tx, id).await.unwrap());
    older_tx.commit().await.unwrap();
    assert!(active_ids(&pool).await.is_empty());
}
