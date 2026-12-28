//! Personal data: the export and the deletion of an account (M2 Task 13,
//! ADR 028).
//!
//! - [`export`] gathers everything stored about an account into one
//!   [`Export`], which `GET /me/export` sends as a JSON file.
//! - [`delete`] deletes the account in one transaction; the foreign keys
//!   do the rest (see ADR 028 for what goes and what stays).
//!
//! The routes live in `auth::routes`, next to the other `/me` routes.

use std::fmt;
use std::time::Duration;

use axum::Json;
use axum::http::{StatusCode, header};
use axum::response::{IntoResponse, Response};
use serde::Serialize;
use sqlx::postgres::{PgRow, PgTransaction};
use sqlx::{AssertSqlSafe, PgConnection, PgPool};

use crate::auth::AuthError;
use crate::db::{self, Limits};
use crate::moderation::ban_mark;
use crate::receipt::KeyError;
use crate::retention::hidden_by_hold_sql;

/// How times are written in the export: ISO 8601 in UTC, to the second,
/// such as `2026-12-04T15:30:00Z` (a PostgreSQL `to_char` pattern).
pub(crate) const TIME_FORMAT: &str = r#"YYYY-MM-DD"T"HH24:MI:SS"Z""#;

/// Why an export or a deletion was refused.
// Book ch. 9 (own error type): the two routes share it. The session check
// fails through `Auth` and the database through `Db` (with `?`, thanks to
// the `From` impls below); the others are this module's own rules.
#[derive(Debug)]
pub(crate) enum PrivacyError {
    /// No session (see [`AuthError`]).
    Auth(AuthError),
    /// The database failed. The error itself is dropped: its text can quote
    /// a row, and here a row may hold what a player wrote.
    Db,
    /// The key of the ban marks could not be used: 500, and the account stays.
    Key(KeyError),
    /// `POST /me/delete` without `{"confirm": true}`: 400.
    NotConfirmed,
    /// The request comes from another site's page: 403.
    OtherOrigin,
    /// The account has an export running, or all the places are taken
    /// (`export_places.rs`): 503, try again later.
    Busy,
    /// The export's task panicked, or the server is stopping: 500. Without
    /// the panic's text, as for `Db`.
    Stopped,
}

impl From<AuthError> for PrivacyError {
    fn from(error: AuthError) -> Self {
        match error {
            AuthError::Database(_) => PrivacyError::Db,
            other => PrivacyError::Auth(other),
        }
    }
}

impl From<sqlx::Error> for PrivacyError {
    fn from(_: sqlx::Error) -> Self {
        PrivacyError::Db
    }
}

impl From<KeyError> for PrivacyError {
    fn from(error: KeyError) -> Self {
        match error {
            KeyError::Database(_) => PrivacyError::Db,
            other => PrivacyError::Key(other),
        }
    }
}

impl fmt::Display for PrivacyError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            PrivacyError::Auth(error) => write!(f, "{error}"),
            PrivacyError::Db => write!(f, "a personal data query failed"),
            PrivacyError::Key(error) => write!(f, "{error}"),
            PrivacyError::NotConfirmed => write!(f, "deletion not confirmed"),
            PrivacyError::OtherOrigin => write!(f, "request from another origin"),
            PrivacyError::Busy => write!(f, "no place for one more export"),
            PrivacyError::Stopped => write!(f, "an export's task ended early"),
        }
    }
}

impl std::error::Error for PrivacyError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            PrivacyError::Auth(error) => Some(error),
            PrivacyError::Key(error) => Some(error),
            _ => None,
        }
    }
}

/// The body of a refusal: a stable code the client can map to a Fluent
/// key, as `POST /me/profile` does.
#[derive(Debug, Serialize)]
struct Refusal {
    reason: &'static str,
}

impl IntoResponse for PrivacyError {
    fn into_response(self) -> Response {
        match self {
            PrivacyError::Auth(error) => error.into_response(),
            PrivacyError::Db | PrivacyError::Key(_) | PrivacyError::Stopped => {
                tracing::error!("{self}");
                StatusCode::INTERNAL_SERVER_ERROR.into_response()
            }
            PrivacyError::NotConfirmed => {
                let body = Json(Refusal { reason: "confirm" });
                (StatusCode::BAD_REQUEST, body).into_response()
            }
            PrivacyError::OtherOrigin => {
                tracing::info!("refused a request from another origin");
                StatusCode::FORBIDDEN.into_response()
            }
            PrivacyError::Busy => {
                tracing::warn!("refused an export: {self}");
                let retry = [(header::RETRY_AFTER, RETRY_EXPORT_SECS)];
                (StatusCode::SERVICE_UNAVAILABLE, retry).into_response()
            }
        }
    }
}

/// Everything stored about one account, as the export file holds it.
///
/// Rows that belong to other people are left out: mutes and blocks *of*
/// this account, reports *about* it, other players' lines in a report's
/// context copy. Sessions show their times, never the token or its hash.
///
/// Moderation (migration 0017): the account's own sanctions are here,
/// without who gave them, the report behind them or its reporter, not even
/// as an id; the appeals it sent, without who decided them. Other people's
/// actions *on* the account stay out, since they
/// would show that it was reported. A moderator's own actions are here,
/// without whom they were about.
///
/// Friendships and friend requests (migration 0022) name the other person by
/// display name only. A request it sent never says whether it was declined
/// (ADR 055).
// Book ch. 8 (collections): one `Vec` per table, each row a small struct;
// `Serialize` turns the whole tree into JSON in one call. There is no
// `Debug`: it would print the text of an appeal.
#[derive(Serialize)]
pub(crate) struct Export {
    pub exported_at: String,
    pub account: AccountRow,
    pub identities: Vec<IdentityRow>,
    pub sessions: Vec<SessionRow>,
    pub mutes: Vec<MuteRow>,
    pub blocks: Vec<BlockRow>,
    pub messages: Vec<MessageRow>,
    /// The direct messages it sent (ADR 059). Those it received are their
    /// senders' data.
    pub direct_messages_sent: Vec<DirectRow>,
    pub reports_filed: Vec<ReportRow>,
    /// The account's own messages as copied into the context of a report
    /// it filed (kept as long as that report), each with the id
    /// of its report in `reports_filed`.
    pub report_context_lines: Vec<ContextLine>,
    /// What it reported about the questions (migration 0023), without the
    /// answers, which are not stored.
    pub question_reports: Vec<QuestionReportRow>,
    /// Its progress in the lessons, one row per master (ADR 031).
    pub progress: Vec<ProgressRow>,
    pub boss_victories: Vec<BossVictoryRow>,
    /// The spaced review of each finished master (ADR 031).
    pub reviews: Vec<ReviewRow>,
    /// Its duel rating (migration 0026); `None` before its first queue duel
    /// ends. No duel and no opponent is stored.
    pub duel_rating: Option<DuelRatingRow>,
    /// The repositories it linked in build mode (migration 0016).
    pub build_projects: Vec<BuildProjectRow>,
    /// The last CI result of each stage and incident of those projects.
    pub build_results: Vec<BuildResultRow>,
    /// Who it is friends with.
    pub friendships: Vec<FriendshipRow>,
    /// The friend requests it sent that are still stored.
    pub friend_requests_sent: Vec<SentRequestRow>,
    /// The friend requests it received that are still stored, with when it
    /// declined them.
    pub friend_requests_received: Vec<ReceivedRequestRow>,
    /// The mutes and bans it was given, past ones included.
    pub sanctions: Vec<SanctionRow>,
    /// Whether it is a moderator now.
    pub is_moderator: bool,
    /// What it did as a moderator or as the owner.
    pub moderation_actions: Vec<ModActionRow>,
}

/// The `accounts` row. The login and the provider's user id live in
/// `identities` (ADR 026).
#[derive(Debug, Serialize, sqlx::FromRow)]
pub(crate) struct AccountRow {
    id: i64,
    display_name: Option<String>,
    lang: Option<String>,
    track: Option<String>,
    /// The character's look, as stored (JSON), read as text so sqlx
    /// needs no JSON feature, then parsed into `look`.
    #[serde(skip_serializing)]
    look_text: Option<String>,
    #[sqlx(skip)]
    look: Option<serde_json::Value>,
    age_confirmed_at: Option<String>,
    terms_version: Option<String>,
    terms_accepted_at: Option<String>,
    profile_done_at: Option<String>,
    /// While a name reset by moderation waits for a new one (migration 0025).
    name_reset_at: Option<String>,
    name_reset_message: Option<String>,
    created_at: String,
}

#[derive(Debug, Serialize, sqlx::FromRow)]
pub(crate) struct IdentityRow {
    provider: String,
    provider_user_id: String,
    login: String,
    created_at: String,
}

/// A report about a question (ADR 050), as stored. `variant` is empty for
/// the original question.
#[derive(Debug, Serialize, sqlx::FromRow)]
pub(crate) struct QuestionReportRow {
    id: i64,
    place: String,
    source: String,
    question: String,
    variant: String,
    lang: String,
    quiz_digest: String,
    category: String,
    details: Option<String>,
    created_at: String,
    closed_at: Option<String>,
}

/// A session's start and end; the token stays out.
#[derive(Debug, Serialize, sqlx::FromRow)]
pub(crate) struct SessionRow {
    created_at: String,
    expires_at: String,
}

#[derive(Debug, Serialize, sqlx::FromRow)]
pub(crate) struct MuteRow {
    muted_id: i64,
    /// The row's handle, as `GET /me/blocks` shows it (migration 0008).
    handle: String,
    created_at: String,
}

#[derive(Debug, Serialize, sqlx::FromRow)]
pub(crate) struct BlockRow {
    blocked_id: i64,
    handle: String,
    created_at: String,
}

#[derive(Debug, Serialize, sqlx::FromRow)]
pub(crate) struct MessageRow {
    id: i64,
    room: String,
    text: String,
    created_at: String,
}

/// A report the account filed, with its details but not its context copy
/// (which holds other people's lines).
#[derive(Debug, Serialize, sqlx::FromRow)]
pub(crate) struct ReportRow {
    id: i64,
    /// `None` once the reported account was deleted (ADR 028).
    reported_id: Option<i64>,
    room: String,
    message_id: Option<i64>,
    /// The id of the problem the account picked. `None`: it picked none.
    category: Option<String>,
    details: Option<String>,
    status: String,
    created_at: String,
    /// When a moderator decided it, and when the account saw the answer.
    decided_at: Option<String>,
    outcome_seen_at: Option<String>,
}

/// One of the account's own lines in the context copy of a report it
/// filed. Its lines in reports *about* it stay out: they would show that
/// it was reported.
#[derive(Debug, Serialize, sqlx::FromRow)]
pub(crate) struct ContextLine {
    /// The report in `reports_filed` this line was copied into.
    report_id: i64,
    message_id: i64,
    text: String,
    sent_at: String,
}

/// One master's progress. Ids are kept as stored, even one that has left
/// the content.
#[derive(Debug, Serialize, sqlx::FromRow)]
pub(crate) struct ProgressRow {
    master_id: String,
    required_done: i16,
    extra_done_at: Option<String>,
    master_done_at: Option<String>,
    updated_at: String,
}

/// A direct message the account sent: to whom, by the name shown, and what.
#[derive(Debug, Serialize, sqlx::FromRow)]
pub(crate) struct DirectRow {
    display_name: Option<String>,
    text: String,
    created_at: String,
}

#[derive(Debug, Serialize, sqlx::FromRow)]
pub(crate) struct BossVictoryRow {
    boss_id: String,
    first_won_at: String,
}

/// One master's spaced review: its step on the ladder (0 to 3, for 3, 7,
/// 30 and 90 days), when it is due, whether a failed review flagged it,
/// and when the last review was.
#[derive(Debug, Serialize, sqlx::FromRow)]
pub(crate) struct ReviewRow {
    master_id: String,
    step: i16,
    due_at: String,
    needs_review: bool,
    last_at: Option<String>,
}

/// A project linked in build mode: the repository's GitHub id and full
/// name, its default branch, whether its link shows on the profile and
/// when it was linked.
#[derive(Debug, Serialize, sqlx::FromRow)]
pub(crate) struct BuildProjectRow {
    track: String,
    repo_id: i64,
    full_name: String,
    default_branch: String,
    show_on_profile: bool,
    linked_at: String,
}

/// One stage or incident result of a build project, named by its
/// project's track and repository rather than an internal id.
#[derive(Debug, Serialize, sqlx::FromRow)]
pub(crate) struct BuildResultRow {
    track: String,
    full_name: String,
    kind: String,
    item: String,
    status: String,
    commit_sha: Option<String>,
    issue_number: Option<i32>,
    offered_at: Option<String>,
    checked_at: String,
}

#[derive(Debug, Serialize, sqlx::FromRow)]
pub(crate) struct FriendshipRow {
    display_name: Option<String>,
    since: String,
}

/// A request the account sent. There is no field for the answer: a declined
/// one must look like a pending one.
#[derive(Debug, Serialize, sqlx::FromRow)]
pub(crate) struct SentRequestRow {
    display_name: Option<String>,
    sent_at: String,
}

/// A request the account received; declining it was its own act.
#[derive(Debug, Serialize, sqlx::FromRow)]
pub(crate) struct ReceivedRequestRow {
    display_name: Option<String>,
    sent_at: String,
    declined_at: Option<String>,
}

/// A mute or a ban the account was given, with what it was told. A
/// `lifted_at` means it ended early: lifted, or replaced by a newer one. The
/// last four are the appeal, all `None` if it sent none.
// No `Debug`, as for `Export`.
#[derive(Serialize, sqlx::FromRow)]
pub(crate) struct SanctionRow {
    kind: String,
    rule: String,
    message: String,
    starts_at: String,
    ends_at: String,
    lifted_at: Option<String>,
    appeal_text: Option<String>,
    appealed_at: Option<String>,
    appeal_outcome: Option<String>,
    appeal_decided_at: Option<String>,
}

/// One moderation action the account took: what and when. Whom it was
/// about is that person's data.
#[derive(Debug, Serialize, sqlx::FromRow)]
pub(crate) struct ModActionRow {
    kind: String,
    created_at: String,
}

/// Runs `sql` with the account id as `$1` and [`TIME_FORMAT`] as `$2`, and
/// reads every row as a `T`.
// Book ch. 10 (generics and trait bounds): one function reads every table;
// the bound says `T` must be buildable from a Postgres row, and `Send +
// Unpin` is what sqlx needs to hold it across an `.await`.
async fn rows<T>(
    conn: &mut PgConnection,
    sql: &'static str,
    account: i64,
) -> Result<Vec<T>, sqlx::Error>
where
    T: for<'r> sqlx::FromRow<'r, PgRow> + Send + Unpin,
{
    sqlx::query_as(sql)
        .bind(account)
        .bind(TIME_FORMAT)
        .fetch_all(conn)
        .await
}

/// The stored rating and the count of queue duels by how they ended
/// (ADR 058).
#[derive(Debug, Serialize, sqlx::FromRow)]
pub(crate) struct DuelRatingRow {
    rating: i32,
    won: i32,
    drawn: i32,
    lost: i32,
}

/// The limits of the export and of the deletion. The first reads some 19
/// tables and all the messages of an account, and the second removes them in
/// one statement, so on a big account they may honestly need longer than the
/// other routes. They still end, 25 seconds at most with the wait for a
/// connection.
const WHOLE_ACCOUNT: Limits = Limits {
    statement: Duration::from_secs(10),
    transaction: Duration::from_secs(20),
};

/// What a refused export is told to wait, in seconds: by then the ones that
/// run now have ended ([`WHOLE_ACCOUNT`]).
const RETRY_EXPORT_SECS: &str = "25";

/// Everything stored about `account`, or `None` if it does not exist.
///
/// The reads run in one `REPEATABLE READ` transaction, so they all see the
/// database at the same moment: a message sent meanwhile is either in the
/// export or not, never half of it.
// Book ch. 17 (async): each query awaits the database in turn; the
// request's task waits, not a thread.
pub(crate) async fn export(pool: &PgPool, account: i64) -> Result<Option<Export>, sqlx::Error> {
    db::limited_to(pool, WHOLE_ACCOUNT, async |tx| {
        read_export(tx, account).await
    })
    .await
}

/// Reads the whole [`Export`] in `tx`, as its first queries.
async fn read_export(
    tx: &mut PgTransaction<'_>,
    account: i64,
) -> Result<Option<Export>, sqlx::Error> {
    // One snapshot for every read. PostgreSQL takes this only before the
    // first query; the `SET LOCAL` of the time limit is not one.
    sqlx::query("SET TRANSACTION ISOLATION LEVEL REPEATABLE READ, READ ONLY")
        .execute(&mut **tx)
        .await?;
    // Book ch. 6 (let else): no row, no account: nothing to export.
    let Some(mut account_row) = rows::<AccountRow>(
        tx,
        "SELECT id, display_name, lang, track, look::text AS look_text,
                to_char(age_confirmed_at AT TIME ZONE 'UTC', $2) AS age_confirmed_at,
                terms_version,
                to_char(terms_accepted_at AT TIME ZONE 'UTC', $2) AS terms_accepted_at,
                to_char(profile_done_at AT TIME ZONE 'UTC', $2) AS profile_done_at,
                to_char(name_reset_at AT TIME ZONE 'UTC', $2) AS name_reset_at,
                name_reset_message,
                to_char(created_at AT TIME ZONE 'UTC', $2) AS created_at
         FROM accounts WHERE id = $1",
        account,
    )
    .await?
    .pop() else {
        return Ok(None);
    };
    // The look is stored as JSON; the file shows it as JSON too, not as a
    // string holding JSON.
    account_row.look = account_row
        .look_text
        .as_deref()
        .and_then(|text| serde_json::from_str(text).ok());
    // Book ch. 15 (deref coercion): `tx` is a `&mut Transaction`; it derefs
    // to the `&mut PgConnection` that `rows` asks for, so every read runs
    // inside the transaction. Each call borrows it again only until its
    // `.await` ends (ch. 4), so the next call can borrow it.
    let export = Export {
        exported_at: sqlx::query_scalar("SELECT to_char(now() AT TIME ZONE 'UTC', $1)")
            .bind(TIME_FORMAT)
            .fetch_one(&mut **tx)
            .await?,
        account: account_row,
        identities: rows(
            tx,
            "SELECT provider, provider_user_id, login,
                    to_char(created_at AT TIME ZONE 'UTC', $2) AS created_at
             FROM auth_identities WHERE account_id = $1 ORDER BY id",
            account,
        )
        .await?,
        sessions: rows(
            tx,
            "SELECT to_char(created_at AT TIME ZONE 'UTC', $2) AS created_at,
                    to_char(expires_at AT TIME ZONE 'UTC', $2) AS expires_at
             FROM sessions WHERE account_id = $1 ORDER BY created_at",
            account,
        )
        .await?,
        mutes: rows(
            tx,
            "SELECT muted_id, handle::text AS handle, to_char(created_at AT TIME ZONE 'UTC', $2) AS created_at
             FROM mutes WHERE muter_id = $1 ORDER BY created_at, muted_id",
            account,
        )
        .await?,
        blocks: rows(
            tx,
            "SELECT blocked_id, handle::text AS handle, to_char(created_at AT TIME ZONE 'UTC', $2) AS created_at
             FROM blocks WHERE blocker_id = $1 ORDER BY created_at, blocked_id",
            account,
        )
        .await?,
        messages: rows(
            tx,
            "SELECT id, room, text, to_char(created_at AT TIME ZONE 'UTC', $2) AS created_at
             FROM messages WHERE account_id = $1 ORDER BY id",
            account,
        )
        .await?,
        direct_messages_sent: rows(
            tx,
            "SELECT a.display_name, d.text,
                    to_char(d.created_at AT TIME ZONE 'UTC', $2) AS created_at
             FROM direct_messages AS d JOIN accounts AS a ON a.id = d.recipient_id
             WHERE d.sender_id = $1 ORDER BY d.id",
            account,
        )
        .await?,
        // Past its usual period, a held report leaves here as if it had been
        // deleted, and a late decision does not bring it back: the player is
        // not told of the hold (ADR 054).
        reports_filed: sqlx::query_as(AssertSqlSafe(format!(
            "SELECT id, reported_id, room, message_id, category, details, status,
                    to_char(created_at AT TIME ZONE 'UTC', $2) AS created_at,
                    to_char(decided_at AT TIME ZONE 'UTC', $2) AS decided_at,
                    to_char(outcome_seen_at AT TIME ZONE 'UTC', $2) AS outcome_seen_at
             FROM reports WHERE reporter_id = $1
               AND NOT {}
             ORDER BY id",
            hidden_by_hold_sql()
        )))
        .bind(account)
        .bind(TIME_FORMAT)
        .fetch_all(&mut **tx)
        .await?,
        report_context_lines: rows(
            tx,
            "SELECT lines.report_id, lines.message_id, lines.text,
                    to_char(lines.sent_at AT TIME ZONE 'UTC', $2) AS sent_at
             FROM report_messages AS lines
             JOIN reports ON reports.id = lines.report_id
             WHERE reports.reporter_id = $1 AND lines.account_id = $1
               AND reports.held_at IS NULL
             ORDER BY lines.report_id, lines.message_id",
            account,
        )
        .await?,
        progress: rows(
            tx,
            "SELECT master_id, required_done,
                    to_char(extra_done_at AT TIME ZONE 'UTC', $2) AS extra_done_at,
                    to_char(master_done_at AT TIME ZONE 'UTC', $2) AS master_done_at,
                    to_char(updated_at AT TIME ZONE 'UTC', $2) AS updated_at
             FROM progress_chapters WHERE account_id = $1 ORDER BY master_id",
            account,
        )
        .await?,
        boss_victories: rows(
            tx,
            "SELECT boss_id, to_char(first_won_at AT TIME ZONE 'UTC', $2) AS first_won_at
             FROM boss_victories WHERE account_id = $1 ORDER BY boss_id",
            account,
        )
        .await?,
        reviews: rows(
            tx,
            "SELECT master_id, step,
                    to_char(due_at AT TIME ZONE 'UTC', $2) AS due_at,
                    needs_review,
                    to_char(last_at AT TIME ZONE 'UTC', $2) AS last_at
             FROM reviews WHERE account_id = $1 ORDER BY master_id",
            account,
        )
        .await?,
        build_projects: rows(
            tx,
            "SELECT track, repo_id, full_name, default_branch, show_on_profile,
                    to_char(linked_at AT TIME ZONE 'UTC', $2) AS linked_at
             FROM build_projects WHERE account_id = $1 ORDER BY track",
            account,
        )
        .await?,
        build_results: rows(
            tx,
            "SELECT projects.track, projects.full_name,
                    results.kind, results.item, results.status,
                    results.commit_sha, results.issue_number,
                    to_char(results.offered_at AT TIME ZONE 'UTC', $2) AS offered_at,
                    to_char(results.checked_at AT TIME ZONE 'UTC', $2) AS checked_at
             FROM build_results AS results
             JOIN build_projects AS projects ON projects.id = results.project_id
             WHERE projects.account_id = $1
             ORDER BY projects.track, results.kind, results.item",
            account,
        )
        .await?,
        question_reports: rows(
            tx,
            "SELECT id, place, source, question, variant, lang, quiz_digest, category, details,
                    to_char(created_at AT TIME ZONE 'UTC', $2) AS created_at,
                    to_char(closed_at AT TIME ZONE 'UTC', $2) AS closed_at
             FROM question_reports WHERE account_id = $1 ORDER BY id",
            account,
        )
        .await?,
        friendships: rows(
            tx,
            "SELECT a.display_name, to_char(f.since AT TIME ZONE 'UTC', $2) AS since
             FROM friendships AS f
             JOIN accounts AS a
               ON a.id = CASE WHEN f.low_id = $1 THEN f.high_id ELSE f.low_id END
             WHERE f.low_id = $1 OR f.high_id = $1
             ORDER BY f.since, a.id",
            account,
        )
        .await?,
        friend_requests_sent: rows(
            tx,
            "SELECT a.display_name, to_char(r.sent_at AT TIME ZONE 'UTC', $2) AS sent_at
             FROM friend_requests AS r JOIN accounts AS a ON a.id = r.recipient_id
             WHERE r.sender_id = $1 ORDER BY r.sent_at, a.id",
            account,
        )
        .await?,
        friend_requests_received: rows(
            tx,
            "SELECT a.display_name, to_char(r.sent_at AT TIME ZONE 'UTC', $2) AS sent_at,
                    to_char(r.declined_at AT TIME ZONE 'UTC', $2) AS declined_at
             FROM friend_requests AS r JOIN accounts AS a ON a.id = r.sender_id
             WHERE r.recipient_id = $1 ORDER BY r.sent_at, a.id",
            account,
        )
        .await?,
        sanctions: rows(
            tx,
            "SELECT kind, rule, message, appeal_text, appeal_outcome,
                    to_char(starts_at AT TIME ZONE 'UTC', $2) AS starts_at,
                    to_char(ends_at AT TIME ZONE 'UTC', $2) AS ends_at,
                    to_char(lifted_at AT TIME ZONE 'UTC', $2) AS lifted_at,
                    to_char(appealed_at AT TIME ZONE 'UTC', $2) AS appealed_at,
                    to_char(appeal_decided_at AT TIME ZONE 'UTC', $2) AS appeal_decided_at
             FROM sanctions WHERE account_id = $1 ORDER BY id",
            account,
        )
        .await?,
        is_moderator: sqlx::query_scalar(
            "SELECT EXISTS (SELECT 1 FROM moderators WHERE account_id = $1)",
        )
        .bind(account)
        .fetch_one(&mut **tx)
        .await?,
        duel_rating: sqlx::query_as(
            "SELECT rating, won, drawn, lost FROM duel_ratings WHERE account_id = $1",
        )
        .bind(account)
        .fetch_optional(&mut **tx)
        .await?,
        moderation_actions: rows(
            tx,
            "SELECT kind, to_char(created_at AT TIME ZONE 'UTC', $2) AS created_at
             FROM mod_actions WHERE actor_id = $1 ORDER BY id",
            account,
        )
        .await?,
    };
    Ok(Some(export))
}

/// Deletes `account` and returns whether it existed.
///
/// It locks in the order of `moderation::reports`: the account, the reports,
/// the sanctions. In one transaction it empties the text of the account's
/// appeals, which the player wrote, leaves a mark on an active ban
/// ([`ban_mark::leave`], ADR 048) and deletes the account; the foreign keys
/// do the rest (ADR 028):
/// - `ON DELETE CASCADE` removes its identities, sessions, messages, mutes
///   and blocks (both directions), the reports it filed with their
///   context copies, its progress and boss victories (migration 0011),
///   its reviews (migration 0013), its build projects, whose results
///   cascade in turn (migration 0016), its moderator role (migration 0017),
///   its duel rating (migration 0026),
///   its friendships and friend requests, both ways (migration 0022), and
///   its question reports, open or closed (migration 0023);
/// - the sealed copy of a held report has no link to the report's row, so it
///   stays until the owner releases it, whoever deletes their account; its
///   links to the accounts are nulled (migration 0020, ADR 054);
/// - `ON DELETE SET NULL` (migration 0007) keeps the reports *about* it,
///   and its lines in other reports' copies, with the link to it nulled,
///   for as long as each report is kept. Its sanctions and the moderation
///   history, both what it did and what was done to it, also stay with the
///   link nulled (migration 0017), and so do an appeal's dates and outcome
///   (migration 0018). `retention.rs` deletes all of it at the end of its
///   period.
///
/// In the same transaction the account's number and the date go to
/// `account_deletions`, for a restored backup (`restore.rs`).
///
/// It has the time limit of [`WHOLE_ACCOUNT`]; out of time, the account stays
/// whole.
///
/// Gives back the accounts that were its friends or had a request with it, so
/// that their lists can be sent again (ADR 055): the cascade alone would leave
/// the person on their screens.
pub(crate) async fn delete(pool: &PgPool, account: i64) -> Result<Vec<i64>, PrivacyError> {
    db::limited_to(pool, WHOLE_ACCOUNT, async |tx| {
        let deleted = delete_account(tx, account, None).await?;
        Ok(deleted.unwrap_or_default())
    })
    .await
}

/// Deletes `account` again, after a restored backup brought it back: as
/// [`delete`], but the list keeps `deleted_at`, the date of the player's own
/// deletion. An account made after that date is someone else's, under a
/// number the restored database gave out again, and stays: `false`.
///
/// Without a time limit: no player waits for it, and an account left behind
/// here would be back in the game.
pub(crate) async fn delete_listed(
    pool: &PgPool,
    account: i64,
    deleted_at: &str,
) -> Result<bool, PrivacyError> {
    // Book ch. 9 (`?` in a transaction): on an error `tx` is dropped without
    // `commit`, so sqlx rolls everything back.
    let mut tx = pool.begin().await?;
    let deleted = delete_account(&mut tx, account, Some(deleted_at)).await?;
    tx.commit().await?;
    Ok(deleted.is_some())
}

/// The one deletion behind both, in the caller's transaction. `listed_at` is
/// `None` for a new one.
async fn delete_account(
    tx: &mut PgTransaction<'_>,
    account: i64,
    listed_at: Option<&str>,
) -> Result<Option<Vec<i64>>, PrivacyError> {
    // The account's lock first, as for an appeal and for a decision: with a
    // sanction locked before it, this could wait for one of those while it
    // waits for this. After the lock no new appeal and no new report can
    // come in. A plain `FOR UPDATE`, the lock the `DELETE` needs anyway.
    let found = sqlx::query(
        "SELECT id FROM accounts
         WHERE id = $1 AND ($2::timestamptz IS NULL OR created_at <= $2::timestamptz)
         FOR UPDATE",
    )
    .bind(account)
    .bind(listed_at)
    .fetch_optional(&mut **tx)
    .await?;
    if found.is_none() {
        return Ok(None);
    }
    // Read under that lock, which a new request or friendship waits for, so
    // nobody is missed.
    let related: Vec<i64> = sqlx::query_scalar(
        "SELECT CASE WHEN low_id = $1 THEN high_id ELSE low_id END
         FROM friendships WHERE low_id = $1 OR high_id = $1
         UNION SELECT recipient_id FROM friend_requests WHERE sender_id = $1
         UNION SELECT sender_id FROM friend_requests WHERE recipient_id = $1",
    )
    .bind(account)
    .fetch_all(&mut **tx)
    .await?;
    // Then the reports the `DELETE` will change or remove, before any
    // sanction. The purge of a report, and the deletion of its reporter,
    // have the report and then want the sanction it led to: with that
    // sanction locked first, each side would wait for the other.
    sqlx::query(
        "SELECT id FROM reports WHERE reported_id = $1 OR reporter_id = $1
         ORDER BY id FOR UPDATE",
    )
    .bind(account)
    .execute(&mut **tx)
    .await?;
    sqlx::query(
        "UPDATE sanctions SET appeal_text = NULL
         WHERE account_id = $1 AND appeal_text IS NOT NULL",
    )
    .bind(account)
    .execute(&mut **tx)
    .await?;
    // While the identity is still there to read. Without its mark a banned
    // account is not deleted: the ban would be gone with it.
    ban_mark::leave(tx, account).await?;
    // Last, the history the `DELETE` will unlink, by id: the purge of a report
    // locks the entries that name it in the same order.
    sqlx::query(
        "SELECT id FROM mod_actions
         WHERE actor_id = $1 OR target_id = $1
            OR report_id IN (SELECT id FROM reports WHERE reporter_id = $1)
         ORDER BY id FOR NO KEY UPDATE",
    )
    .bind(account)
    .execute(&mut **tx)
    .await?;
    sqlx::query("DELETE FROM accounts WHERE id = $1")
        .bind(account)
        .execute(&mut **tx)
        .await?;
    // A number can be here already: given out again by a restored database,
    // or listed by a replay. The latest date covers both accounts.
    sqlx::query(
        "INSERT INTO account_deletions (account_id, deleted_at)
         VALUES ($1, COALESCE($2::timestamptz, clock_timestamp()))
         ON CONFLICT (account_id) DO UPDATE
         SET deleted_at = GREATEST(account_deletions.deleted_at, EXCLUDED.deleted_at)",
    )
    .bind(account)
    .bind(listed_at)
    .execute(&mut **tx)
    .await?;
    Ok(Some(related))
}
