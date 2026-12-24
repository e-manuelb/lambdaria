//! Appointing and removing moderators (M9 Task 8): only the owner, only an
//! account that may have the role, and never half of it, whatever happens at
//! the same moment.
//!
//! In a race the test holds the lock both requests need until both wait for
//! it: PostgreSQL then gives it to them in the order they asked.

// Book ch. 7 (`super`): a child module sees the private items of its parent,
// so the helpers of the other panel tests serve here as they are.
use super::*;

use lambdaria_shared::moderation::{Appointment, ModeratorView};

const TEAM: &str = "/mod/moderators";

/// A handle of the right shape that names nothing.
const NO_HANDLE: &str = "3f2b8c1e-9a4d-4e7b-8c2a-1d0e5f6a7b8c";

fn asked(login: &str, confirm: bool) -> Value {
    json!({"login": login, "confirm": confirm})
}

async fn ask(app: &Router, who: &Who, login: &str, confirm: bool) -> (StatusCode, Value) {
    let body = asked(login, confirm).to_string();
    call(app, "POST", TEAM, Some(&who.cookie), &body).await
}

/// `POST uri`, running on its own.
fn start_post(app: &Router, who: &Who, uri: String, body: Value) -> Running {
    let (app, cookie) = (app.clone(), who.cookie.clone());
    tokio::spawn(async move { call(&app, "POST", &uri, Some(&cookie), &body.to_string()).await })
}

fn start_appoint(app: &Router, who: &Who, login: &str) -> Running {
    start_post(app, who, TEAM.to_string(), asked(login, true))
}

fn start_remove(app: &Router, who: &Who, handle: &str) -> Running {
    start_post(app, who, remove_uri(handle), Value::Null)
}

fn remove_uri(handle: &str) -> String {
    format!("{TEAM}/{handle}/remove")
}

async fn remove(app: &Router, who: &Who, handle: &str) -> (StatusCode, Value) {
    call(app, "POST", &remove_uri(handle), Some(&who.cookie), "").await
}

/// The answer to an appointment that was not refused.
fn named(name: &str, stored: bool) -> (StatusCode, Value) {
    (StatusCode::OK, json!({"name": name, "stored": stored}))
}

async fn handle_of(pool: &PgPool, account: i64) -> String {
    sqlx::query_scalar("SELECT handle::text FROM moderators WHERE account_id = $1")
        .bind(account)
        .fetch_one(pool)
        .await
        .unwrap()
}

/// The accounts in `moderators`, by id.
async fn team(pool: &PgPool) -> Vec<i64> {
    sqlx::query_scalar("SELECT account_id FROM moderators ORDER BY account_id")
        .fetch_all(pool)
        .await
        .unwrap()
}

/// Gives the identity of `account` this login, as a sign-in after a rename
/// does.
async fn rename(pool: &PgPool, account: i64, login: &str) {
    sqlx::query("UPDATE auth_identities SET login = $2 WHERE account_id = $1")
        .bind(account)
        .bind(login)
        .execute(pool)
        .await
        .unwrap();
}

/// The account's lock, as `sanctions::apply` and the panel take it.
async fn hold(pool: &PgPool, account: i64) -> PgTransaction<'static> {
    let mut held = pool.begin().await.unwrap();
    sqlx::query("SELECT 1 FROM accounts WHERE id = $1 FOR NO KEY UPDATE")
        .bind(account)
        .execute(&mut *held)
        .await
        .unwrap();
    held
}

/// A second app where Ana is an owner too.
async fn with_ana_as_owner(pool: &PgPool, c: &Cast) -> Router {
    let owners = [
        github_id(pool, c.owner.id).await,
        github_id(pool, c.ana.id).await,
    ];
    let settings = Settings {
        owners: owners.into_iter().collect(),
        ..c.settings.clone()
    };
    app_with(settings, Some(pool.clone()))
}

// ---------------------------------------------------------------------------
// Who may, and what they read
// ---------------------------------------------------------------------------

/// The role is refused before anything else is read, so a moderator cannot
/// find out which logins or handles exist.
#[sqlx::test]
async fn only_the_owner_appoints(pool: PgPool) {
    let c = cast(&pool).await;
    let banned = &c.bia;
    ban(&pool, banned.id, SanctionLength::Day1).await;
    // Only what the requests below add is looked at.
    run(&pool, "DELETE FROM mod_actions WHERE id > $1", 0).await;
    let before = team(&pool).await;
    let known = remove_uri(&handle_of(&pool, c.other.id).await);
    let requests = [
        ("GET", TEAM, String::new()),
        ("GET", "/mod/moderators?odd=1", String::new()),
        ("POST", TEAM, asked("login-Ana", false).to_string()),
        ("POST", TEAM, asked("login-Ana", true).to_string()),
        ("POST", TEAM, asked("nobody", true).to_string()),
        ("POST", TEAM, "not json".to_string()),
        ("POST", &known, String::new()),
        ("POST", "/mod/moderators/odd/remove", String::new()),
        ("POST", "/mod/moderators/%FF/remove", String::new()),
    ];
    for (method, uri, body) in &requests {
        for (cookie, answer) in [
            (None, SIGNED_OUT),
            (Some(&banned.cookie), refused(403, "banned")),
            (Some(&c.ana.cookie), refused(403, "no_role")),
            (Some(&c.moderator.cookie), refused(403, "owner_only")),
        ] {
            let cookie = cookie.map(String::as_str);
            let got = call(&c.app, method, uri, cookie, body).await;
            assert_eq!(got, answer, "{method} {uri} {body}");
        }
    }
    assert_eq!(team(&pool).await, before);
    assert!(kinds(&pool).await.is_empty());

    assert_eq!(
        ask(&c.app, &c.owner, "login-Ana", true).await,
        named("Ana", true)
    );
    assert_eq!(team(&pool).await, [before, vec![c.ana.id]].concat());
    // The history says who did what to whom.
    let page: Vec<HistoryEntry> = read(&c.app, "/mod/history", &c.owner).await;
    let [entry] = page.as_slice() else {
        panic!("one action: {page:?}");
    };
    assert_eq!(entry.action, ModAction::ModeratorAdded);
    assert_eq!(entry.actor.as_deref(), Some("Olga"));
    assert_eq!(entry.target.as_deref(), Some("Ana"));
    // And the new moderator is one on the next request.
    assert_eq!(get(&c.app, "/mod/reports", &c.ana).await.0, StatusCode::OK);
}

#[sqlx::test]
async fn list_is_oldest_first(pool: PgPool) {
    let c = cast(&pool).await;
    run(&pool, "DELETE FROM moderators WHERE account_id <> $1", 0).await;
    assert_eq!(
        get(&c.app, TEAM, &c.owner).await,
        (StatusCode::OK, json!([]))
    );

    // Not in the order of the accounts, and the last two at the same moment:
    // then the handle decides.
    for (who, at, handle) in [
        (&c.ana, 3_000, "00000000-0000-4000-8000-000000000002"),
        (&c.bia, 1_000, "00000000-0000-4000-8000-000000000003"),
        (&c.moderator, 3_000, "00000000-0000-4000-8000-000000000001"),
    ] {
        sqlx::query(
            "INSERT INTO moderators (account_id, created_at, handle)
             VALUES ($1, to_timestamp($2 + 0.9), $3::uuid)",
        )
        .bind(who.id)
        .bind(at)
        .bind(handle)
        .execute(&pool)
        .await
        .unwrap();
    }
    let list: Vec<ModeratorView> = read(&c.app, TEAM, &c.owner).await;
    let shown: Vec<(&str, u64, &str)> = list
        .iter()
        .map(|one| (one.name.as_str(), one.appointed_at, &one.handle[35..]))
        .collect();
    assert_eq!(
        shown,
        [
            ("Bia", 1_000, "3"),
            ("Mauro", 3_000, "1"),
            ("Ana", 3_000, "2")
        ]
    );
}

#[sqlx::test]
async fn answers_have_no_login_or_id(pool: PgPool) {
    let c = cast(&pool).await;
    let answers = [
        (200, ask(&c.app, &c.owner, "login-Ana", false).await),
        (200, ask(&c.app, &c.owner, "login-Ana", true).await),
        (409, ask(&c.app, &c.owner, "login-Ana", true).await),
        (403, ask(&c.app, &c.owner, "login-Olga", true).await),
        (404, ask(&c.app, &c.owner, "login-nobody", true).await),
        (200, get(&c.app, TEAM, &c.owner).await),
    ];
    let people = [&c.owner, &c.moderator, &c.other, &c.ana, &c.bia];
    for (expected, (status, body)) in answers {
        assert_eq!(status, expected);
        let text = body.to_string();
        assert!(!text.contains("login-"), "{status} {text}");
        for who in people {
            for id in [who.id, github_id(&pool, who.id).await] {
                assert!(!text.contains(&id.to_string()), "{status} {text}");
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Whom the login names
// ---------------------------------------------------------------------------

#[sqlx::test]
async fn unknown_login_is_a_clear_refusal(pool: PgPool) {
    let c = cast(&pool).await;
    // As a login would be stored if one could be empty: still nobody's.
    rename(&pool, c.bia.id, "").await;
    let long = "a".repeat(40);
    let very_long = "a".repeat(100_000);
    for login in [
        "nobody",
        "login-An",
        "login-Ana2",
        "login_Ana",
        "login-%",
        // A display name is not a login.
        "Ana",
        "",
        "   ",
        "login-Ana\0",
        "\0",
        "login-\nAna",
        "login-Ána",
        // U+0130 and U+212A, which Unicode rules turn into `i` and `k`.
        "log\u{130}n-Ana",
        "\u{212a}",
        "\u{1F600}",
        "' OR true --",
        &long,
        &very_long,
    ] {
        for confirm in [false, true] {
            let answer = ask(&c.app, &c.owner, login, confirm).await;
            assert_eq!(answer, refused(404, "unknown_login"), "{login:?}");
        }
    }
    assert_eq!(team(&pool).await, [c.moderator.id, c.other.id]);
    assert!(kinds(&pool).await.is_empty());
}

#[sqlx::test]
async fn login_matches_in_any_case_and_spacing(pool: PgPool) {
    let c = cast(&pool).await;
    // Stored in one case and asked for in another, both ways.
    for (stored, typed) in [
        ("KiLo-Ana", "KiLo-Ana"),
        ("KiLo-Ana", "kilo-ana"),
        ("kilo-ana", "KILO-ANA"),
        ("KILO-ANA", "  kIlO-aNa\t\n"),
    ] {
        rename(&pool, c.ana.id, stored).await;
        let answer = ask(&c.app, &c.owner, typed, false).await;
        assert_eq!(answer, named("Ana", false), "{stored} {typed:?}");
    }
    let answer = ask(&c.app, &c.owner, " KILO-ana ", true).await;
    assert_eq!(answer, named("Ana", true));
    assert_eq!(kinds(&pool).await, ["moderator_added"]);
}

/// The database lowers a login as the Rust side does, only A to Z, whatever
/// language its text is in. The column gets Unicode's rules here, under which
/// the Kelvin sign would turn into `k`, and Ana into whoever has "kilo-ana".
#[sqlx::test]
async fn login_ignores_the_language_of_the_database(pool: PgPool) {
    let c = cast(&pool).await;
    sqlx::query(r#"ALTER TABLE auth_identities ALTER COLUMN login TYPE text COLLATE "und-x-icu""#)
        .execute(&pool)
        .await
        .unwrap();
    rename(&pool, c.ana.id, "\u{212a}ilo-Ana").await;
    // The rules did change, or the rest of this test would prove nothing.
    let lowered: String =
        sqlx::query_scalar("SELECT lower(login) FROM auth_identities WHERE account_id = $1")
            .bind(c.ana.id)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(lowered, "kilo-ana");
    let answer = ask(&c.app, &c.owner, "kilo-ana", false).await;
    assert_eq!(answer, refused(404, "unknown_login"));
    // A to Z still count as one, and Bia's own login is still hers.
    let answer = ask(&c.app, &c.owner, "LOGIN-bia", false).await;
    assert_eq!(answer, named("Bia", false));
}

/// Ana was renamed on GitHub and has not signed in since; Bia took her old
/// login, in another case. Appointing either could be the wrong one.
#[sqlx::test]
async fn login_of_two_accounts_is_refused(pool: PgPool) {
    let c = cast(&pool).await;
    rename(&pool, c.bia.id, "LOGIN-ana").await;
    let before = team(&pool).await;
    for confirm in [false, true] {
        let answer = ask(&c.app, &c.owner, "login-Ana", confirm).await;
        assert_eq!(answer, refused(409, "ambiguous_login"));
    }
    assert_eq!(team(&pool).await, before);
    assert!(kinds(&pool).await.is_empty());
    // Ana signs in again, and the login is Bia's alone.
    rename(&pool, c.ana.id, "ana-again").await;
    let answer = ask(&c.app, &c.owner, "login-Ana", true).await;
    assert_eq!(answer, named("Bia", true));
}

/// The login of another provider is another person's. The table takes no
/// other provider yet, so its check goes first.
#[sqlx::test]
async fn only_github_logins_count(pool: PgPool) {
    let c = cast(&pool).await;
    sqlx::query("ALTER TABLE auth_identities DROP CONSTRAINT auth_identities_provider_check")
        .execute(&pool)
        .await
        .unwrap();
    for login in ["login-ana", "elsewhere"] {
        sqlx::query(
            "INSERT INTO auth_identities (account_id, provider, provider_user_id, login)
             VALUES ($1, 'other', $2, $2)",
        )
        .bind(c.bia.id)
        .bind(login)
        .execute(&pool)
        .await
        .unwrap();
    }
    let answer = ask(&c.app, &c.owner, "elsewhere", true).await;
    assert_eq!(answer, refused(404, "unknown_login"));
    let answer = ask(&c.app, &c.owner, "login-ana", true).await;
    assert_eq!(answer, named("Ana", true));
}

// ---------------------------------------------------------------------------
// Appointing
// ---------------------------------------------------------------------------

#[sqlx::test]
async fn confirm_is_required(pool: PgPool) {
    let c = cast(&pool).await;
    let before = team(&pool).await;
    for body in [
        json!({"login": "login-Ana"}),
        json!({"login": "login-Ana", "confirm": false}),
    ] {
        let body = body.to_string();
        let answer = call(&c.app, "POST", TEAM, Some(&c.owner.cookie), &body).await;
        assert_eq!(answer, named("Ana", false));
    }
    for body in [
        "",
        "null",
        "not json",
        "{}",
        r#"{"confirm": true}"#,
        r#"{"login": 7, "confirm": true}"#,
        r#"{"login": "login-Ana", "confirm": "yes"}"#,
        r#"{"login": "login-Ana", "confirm": true, "role": "owner"}"#,
        r#"["login-Ana", true]"#,
    ] {
        let answer = call(&c.app, "POST", TEAM, Some(&c.owner.cookie), body).await;
        assert_eq!(answer, refused(400, "bad_request"), "{body}");
    }
    assert_eq!(team(&pool).await, before);
    assert!(kinds(&pool).await.is_empty());

    let (status, body) = ask(&c.app, &c.owner, "login-Ana", true).await;
    assert_eq!(status, StatusCode::OK);
    let answer: Appointment = serde_json::from_value(body).unwrap();
    assert!(answer.stored);
    assert_eq!(team(&pool).await.len(), before.len() + 1);
}

/// Each account that may not become a moderator, with and without `confirm`:
/// the same answer, and nothing stored.
#[sqlx::test]
async fn refusals_store_nothing(pool: PgPool) {
    let c = cast(&pool).await;
    let (new, _) = account(&pool, "Nova", Lang::Pt, 0).await;
    run(
        &pool,
        "UPDATE accounts SET profile_done_at = NULL, display_name = NULL WHERE id = $1",
        new,
    )
    .await;
    let ban_id = ban(&pool, c.bia.id, SanctionLength::Day1).await;
    let app = with_ana_as_owner(&pool, &c).await;
    let team_before = team(&pool).await;
    let history_before = kinds(&pool).await;
    for (login, status, reason) in [
        ("login-Olga", 403, "own_account"),
        ("login-Ana", 403, "target_is_owner"),
        ("login-Mauro", 409, "already_moderator"),
        ("login-Bia", 409, "target_banned"),
        ("Nova", 409, "profile_unfinished"),
    ] {
        for confirm in [false, true] {
            let answer = ask(&app, &c.owner, login, confirm).await;
            assert_eq!(answer, refused(status, reason), "{login}");
        }
    }
    assert_eq!(team(&pool).await, team_before);
    assert_eq!(kinds(&pool).await, history_before);

    // A ban that is over, or a mute, does not count.
    lift_now(&pool, ban_id).await;
    mute(&pool, c.bia.id, SanctionLength::Days7).await;
    let answer = ask(&app, &c.owner, "login-Bia", true).await;
    assert_eq!(answer, named("Bia", true));
}

/// The row and its history are one: when the second fails, so does the first.
#[sqlx::test]
async fn appointment_and_removal_are_stored_whole(pool: PgPool) {
    let c = cast(&pool).await;
    let before = team(&pool).await;
    sqlx::query("ALTER TABLE mod_actions ADD CHECK (kind NOT LIKE 'moderator%') NOT VALID")
        .execute(&pool)
        .await
        .unwrap();
    let failed = (StatusCode::INTERNAL_SERVER_ERROR, Value::Null);
    assert_eq!(ask(&c.app, &c.owner, "login-Ana", true).await, failed);
    let handle = handle_of(&pool, c.other.id).await;
    assert_eq!(remove(&c.app, &c.owner, &handle).await, failed);
    assert_eq!(team(&pool).await, before);
}

/// An appointment that waited is from when it was made, not from when it was
/// asked for: the list is in that order.
#[sqlx::test]
async fn appointment_has_the_time_after_the_wait(pool: PgPool) {
    let c = cast(&pool).await;
    let held = hold(&pool, c.bia.id).await;
    let appointing = start_appoint(&c.app, &c.owner, "login-Bia");
    until_waiting(&pool, 1).await;
    // Its transaction has begun, so `now()` there is before this moment. As
    // text, which keeps every microsecond.
    let waiting: String = sqlx::query_scalar("SELECT clock_timestamp()::text")
        .fetch_one(&pool)
        .await
        .unwrap();
    held.rollback().await.unwrap();
    assert_eq!(finish(appointing).await, named("Bia", true));
    let after: bool = sqlx::query_scalar(
        "SELECT created_at >= $2::timestamptz FROM moderators WHERE account_id = $1",
    )
    .bind(c.bia.id)
    .bind(waiting)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert!(after);
}

/// Both saw no moderator before the lock; only the first adds one.
#[sqlx::test]
async fn two_appointments_at_once(pool: PgPool) {
    let c = cast(&pool).await;
    let app = with_ana_as_owner(&pool, &c).await;
    let held = hold(&pool, c.bia.id).await;
    let first = start_appoint(&app, &c.owner, "login-Bia");
    until_waiting(&pool, 1).await;
    let second = start_appoint(&app, &c.ana, "login-Bia");
    until_waiting(&pool, 2).await;
    held.rollback().await.unwrap();
    assert_eq!(finish(first).await, named("Bia", true));
    assert_eq!(finish(second).await, refused(409, "already_moderator"));
    assert_eq!(kinds(&pool).await, ["moderator_added"]);
}

/// Whichever comes first, no banned account ends up a moderator.
#[sqlx::test]
async fn appointing_races_a_ban(pool: PgPool) {
    let c = cast(&pool).await;
    let day = sanction("ban", "day1");

    // The ban first: the appointment waits for it, and finds it.
    let id = report(&pool, c.moderator.id, c.ana.id).await;
    let held = hold(&pool, c.ana.id).await;
    let banning = start_decide(&c.app, &c.moderator, id, day.clone());
    until_waiting(&pool, 1).await;
    let appointing = start_appoint(&c.app, &c.owner, "login-Ana");
    until_waiting(&pool, 2).await;
    held.rollback().await.unwrap();
    assert_eq!(finish(banning).await, DONE);
    assert_eq!(finish(appointing).await, refused(409, "target_banned"));
    assert_eq!(kinds(&pool).await, ["sanctioned"]);

    // The appointment first. Another moderator's ban is then refused, and
    // the owner's takes the role away again.
    for (who, answer, after) in [
        (
            &c.moderator,
            refused(403, "target_is_moderator"),
            vec!["moderator_added"],
        ),
        (
            &c.owner,
            DONE,
            vec!["moderator_added", "sanctioned", "moderator_removed"],
        ),
    ] {
        run(&pool, "DELETE FROM mod_actions WHERE id > $1", 0).await;
        run(
            &pool,
            "DELETE FROM moderators WHERE account_id = $1",
            c.bia.id,
        )
        .await;
        let id = report(&pool, c.moderator.id, c.bia.id).await;
        let held = hold(&pool, c.bia.id).await;
        let appointing = start_appoint(&c.app, &c.owner, "login-Bia");
        until_waiting(&pool, 1).await;
        let banning = start_decide(&c.app, who, id, day.clone());
        until_waiting(&pool, 2).await;
        held.rollback().await.unwrap();
        assert_eq!(finish(appointing).await, named("Bia", true));
        assert_eq!(finish(banning).await, answer);
        assert_eq!(kinds(&pool).await, after);
    }
    assert_eq!(team(&pool).await, [c.moderator.id, c.other.id]);
}

#[sqlx::test]
async fn appointing_races_a_deletion(pool: PgPool) {
    let c = cast(&pool).await;
    let before = team(&pool).await;

    // The deletion first.
    let mut deletion = hold(&pool, c.ana.id).await;
    let appointing = start_appoint(&c.app, &c.owner, "login-Ana");
    until_waiting(&pool, 1).await;
    sqlx::query(DELETE_ACCOUNT)
        .bind(c.ana.id)
        .execute(&mut *deletion)
        .await
        .unwrap();
    deletion.commit().await.unwrap();
    assert_eq!(finish(appointing).await, refused(404, "unknown_login"));
    assert_eq!(team(&pool).await, before);
    assert!(kinds(&pool).await.is_empty());

    // The appointment first: the role goes with the account.
    let held = hold(&pool, c.bia.id).await;
    let appointing = start_appoint(&c.app, &c.owner, "login-Bia");
    until_waiting(&pool, 1).await;
    let deletion = tokio::spawn({
        let (pool, id) = (pool.clone(), c.bia.id);
        async move { run(&pool, DELETE_ACCOUNT, id).await }
    });
    until_waiting(&pool, 2).await;
    held.rollback().await.unwrap();
    assert_eq!(finish(appointing).await, named("Bia", true));
    deletion.await.unwrap();
    assert_eq!(team(&pool).await, before);
    assert_eq!(kinds(&pool).await, ["moderator_added"]);
}

/// Ana signs in after a rename while her appointment waits: the login is no
/// longer hers, or is someone else's by then.
#[sqlx::test]
async fn appointing_races_a_rename(pool: PgPool) {
    let c = cast(&pool).await;
    let before = team(&pool).await;
    for (bias_login, answer) in [
        ("login-Bia", refused(404, "unknown_login")),
        ("login-Ana", refused(409, "ambiguous_login")),
    ] {
        rename(&pool, c.ana.id, "login-Ana").await;
        let mut signing_in = hold(&pool, c.ana.id).await;
        let appointing = start_appoint(&c.app, &c.owner, "login-Ana");
        until_waiting(&pool, 1).await;
        for (account, login) in [(c.ana.id, "ana-again"), (c.bia.id, bias_login)] {
            sqlx::query("UPDATE auth_identities SET login = $2 WHERE account_id = $1")
                .bind(account)
                .bind(login)
                .execute(&mut *signing_in)
                .await
                .unwrap();
        }
        signing_in.commit().await.unwrap();
        assert_eq!(finish(appointing).await, answer);
    }
    assert_eq!(team(&pool).await, before);
    assert!(kinds(&pool).await.is_empty());
}

// ---------------------------------------------------------------------------
// Removing
// ---------------------------------------------------------------------------

#[sqlx::test]
async fn removal_works_on_the_next_request(pool: PgPool) {
    let c = cast(&pool).await;
    let handle = handle_of(&pool, c.moderator.id).await;
    assert_eq!(
        get(&c.app, "/mod/reports", &c.moderator).await.0,
        StatusCode::OK
    );
    // A handle is the same in capitals.
    let capitals = handle.to_ascii_uppercase();
    assert_eq!(remove(&c.app, &c.owner, &capitals).await, DONE);
    assert_eq!(
        get(&c.app, "/mod/reports", &c.moderator).await,
        refused(403, "no_role")
    );
    // The other one stays.
    assert_eq!(team(&pool).await, [c.other.id]);
    let page: Vec<HistoryEntry> = read(&c.app, "/mod/history", &c.owner).await;
    assert_eq!(page.len(), 1);
    assert_eq!(page[0].action, ModAction::ModeratorRemoved);
    assert_eq!(page[0].actor.as_deref(), Some("Olga"));
    assert_eq!(page[0].target.as_deref(), Some("Mauro"));

    // Removed already, unknown, or not a handle: one answer.
    for gone in [&handle, NO_HANDLE, "odd", "%00", "%FF", "7300002"] {
        let answer = remove(&c.app, &c.owner, gone).await;
        assert_eq!(answer, refused(404, "not_found"), "{gone}");
    }
    assert_eq!(kinds(&pool).await, ["moderator_removed"]);

    // Appointed again, under a new handle; the old one stays dead.
    let answer = ask(&c.app, &c.owner, "login-Mauro", true).await;
    assert_eq!(answer, named("Mauro", true));
    assert_ne!(handle_of(&pool, c.moderator.id).await, handle);
    let answer = remove(&c.app, &c.owner, &handle).await;
    assert_eq!(answer, refused(404, "not_found"));
    assert_eq!(
        get(&c.app, "/mod/reports", &c.moderator).await.0,
        StatusCode::OK
    );
}

/// A row from before the account became an owner. Any owner may remove it,
/// and its account stays an owner.
#[sqlx::test]
async fn owner_loses_nothing_with_a_leftover_row(pool: PgPool) {
    let c = cast(&pool).await;
    let app = with_ana_as_owner(&pool, &c).await;
    for account in [c.owner.id, c.ana.id] {
        appoint(&pool, account).await;
        let handle = handle_of(&pool, account).await;
        assert_eq!(remove(&app, &c.owner, &handle).await, DONE);
    }
    for who in [&c.owner, &c.ana] {
        assert_eq!(get(&app, TEAM, who).await.0, StatusCode::OK);
    }
    assert_eq!(
        kinds(&pool).await,
        ["moderator_removed", "moderator_removed"]
    );
}

#[sqlx::test]
async fn two_removals_at_once(pool: PgPool) {
    let c = cast(&pool).await;
    let app = with_ana_as_owner(&pool, &c).await;
    let handle = handle_of(&pool, c.other.id).await;
    let held = hold(&pool, c.other.id).await;
    let first = start_remove(&app, &c.owner, &handle);
    until_waiting(&pool, 1).await;
    let second = start_remove(&app, &c.ana, &handle);
    until_waiting(&pool, 2).await;
    held.rollback().await.unwrap();
    assert_eq!(finish(first).await, DONE);
    assert_eq!(finish(second).await, refused(404, "not_found"));
    assert_eq!(kinds(&pool).await, ["moderator_removed"]);
}

/// What a moderator does at the moment they are removed is stored before the
/// removal, or refused.
#[sqlx::test]
async fn removal_races_a_decision(pool: PgPool) {
    let c = cast(&pool).await;
    // Book ch. 6 (enums): what the moderator is doing.
    #[derive(Debug, Clone, Copy)]
    enum Doing {
        Deciding,
        Lifting,
    }
    for doing in [Doing::Deciding, Doing::Lifting] {
        for removal_first in [false, true] {
            // A new round: the moderator back, and a sanction of theirs.
            run(
                &pool,
                "INSERT INTO moderators (account_id) VALUES ($1) ON CONFLICT DO NOTHING",
                c.moderator.id,
            )
            .await;
            let given = given_by(&pool, &c, &c.moderator).await;
            let open = report(&pool, c.bia.id, c.ana.id).await;
            let handle = handle_of(&pool, c.moderator.id).await;

            let start_action = || match doing {
                Doing::Deciding => {
                    start_decide(&c.app, &c.moderator, open, sanction("ban", "day1"))
                }
                Doing::Lifting => start_lift(&c.app, &c.moderator, given),
            };
            let held = hold(&pool, c.moderator.id).await;
            let (action, removal);
            if removal_first {
                removal = start_remove(&c.app, &c.owner, &handle);
                until_waiting(&pool, 1).await;
                action = start_action();
            } else {
                action = start_action();
                until_waiting(&pool, 1).await;
                removal = start_remove(&c.app, &c.owner, &handle);
            }
            until_waiting(&pool, 2).await;
            held.rollback().await.unwrap();

            let name = format!("{doing:?}, removal first: {removal_first}");
            assert_eq!(finish(removal).await, DONE, "{name}");
            let answer = finish(action).await;
            let stored = match doing {
                Doing::Deciding => "sanctioned",
                Doing::Lifting => "lifted",
            };
            if removal_first {
                assert_eq!(answer, refused(403, "no_role"), "{name}");
                let expected = ["sanctioned", "moderator_removed"];
                assert_eq!(kinds(&pool).await, expected, "{name}");
                assert_not_lifted(&pool, given).await;
                assert_eq!(status_of(&pool, open).await.0, "open", "{name}");
            } else {
                assert_eq!(answer, DONE, "{name}");
                let expected = ["sanctioned", stored, "moderator_removed"];
                assert_eq!(kinds(&pool).await, expected, "{name}");
            }
            // Removed either way.
            assert_eq!(team(&pool).await, [c.other.id], "{name}");
            run(&pool, "DELETE FROM mod_actions WHERE id > $1", 0).await;
        }
    }
}

/// The ban took the role while the removal waited: it is gone, and the
/// history says so once.
#[sqlx::test]
async fn removal_races_a_ban(pool: PgPool) {
    let c = cast(&pool).await;
    let app = with_ana_as_owner(&pool, &c).await;
    let handle = handle_of(&pool, c.other.id).await;
    let id = report(&pool, c.bia.id, c.other.id).await;
    let held = hold(&pool, c.other.id).await;
    let banning = start_decide(&app, &c.owner, id, sanction("ban", "day1"));
    until_waiting(&pool, 1).await;
    let removing = start_remove(&app, &c.ana, &handle);
    until_waiting(&pool, 2).await;
    held.rollback().await.unwrap();
    assert_eq!(finish(banning).await, DONE);
    assert_eq!(finish(removing).await, refused(404, "not_found"));
    assert_eq!(kinds(&pool).await, ["sanctioned", "moderator_removed"]);
}
