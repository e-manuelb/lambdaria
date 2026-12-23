//! The history of moderation actions (`mod_actions`): adding a row, and
//! reading it a page at a time. No row is ever changed by hand; `retention.rs`
//! deletes it after a year.

use lambdaria_shared::moderation::{
    HistoryEntry, ModAction, ReportCategory, Role, SanctionKind, SanctionView,
};
use sqlx::postgres::{PgExecutor, PgTransaction};

use super::routes::Actor;

/// How many entries one page has.
const PAGE: i64 = 30;

/// One action, for [`record`].
#[derive(Clone, Copy)]
pub(super) struct Action {
    pub kind: ModAction,
    pub actor: i64,
    /// Whom it was done to; `None` once that account is gone.
    pub target: Option<i64>,
    pub report: Option<i64>,
    pub sanction: Option<i64>,
}

/// Adds `action` to the history. The caller holds a lock on every row it
/// names, so none of them can be deleted before this one is stored.
pub(super) async fn record(tx: &mut PgTransaction<'_>, action: Action) -> Result<(), sqlx::Error> {
    // The clock and not `now()`, as in `sanctions::apply`: the transaction
    // may have waited for a lock since it began.
    sqlx::query(
        "INSERT INTO mod_actions (actor_id, target_id, report_id, sanction_id, kind, created_at)
         VALUES ($1, $2, $3, $4, $5, clock_timestamp())",
    )
    .bind(action.actor)
    .bind(action.target)
    .bind(action.report)
    .bind(action.sanction)
    .bind(action.kind.id())
    .execute(&mut **tx)
    .await?;
    Ok(())
}

/// A row of [`page`].
// Book ch. 5 (structs): the sanction's columns are `Option`s, because a
// `LEFT JOIN` gives a row of nulls for an action without one.
#[derive(sqlx::FromRow)]
struct Row {
    id: i64,
    at: i64,
    kind: String,
    actor: Option<String>,
    target: Option<String>,
    report_id: Option<i64>,
    sanction_id: Option<i64>,
    sanction_kind: Option<String>,
    rule: Option<String>,
    starts_at: Option<i64>,
    ends_at: Option<i64>,
    lifted_at: Option<i64>,
}

impl Row {
    fn sanction(&self) -> Option<SanctionView> {
        // Book ch. 9 (`?` on an `Option`): the first missing column ends the
        // function with `None`, "this action has no sanction".
        sanction_view(
            self.sanction_id?,
            self.sanction_kind.as_deref()?,
            self.rule.as_deref()?,
            self.starts_at?,
            self.ends_at?,
            self.lifted_at,
        )
    }

    /// `None` for an action this server does not know.
    fn entry(self) -> Option<HistoryEntry> {
        Some(HistoryEntry {
            id: self.id,
            at: secs(self.at),
            action: ModAction::from_id(&self.kind)?,
            sanction: self.sanction(),
            actor: self.actor,
            target: self.target,
            report_id: self.report_id,
        })
    }
}

/// The newest actions `actor` may read, before the entry `before` if given:
/// the owner reads all, a moderator only their own.
pub(super) async fn page(
    db: impl PgExecutor<'_>,
    actor: Actor,
    before: Option<i64>,
) -> Result<Vec<HistoryEntry>, sqlx::Error> {
    // A newer server's kinds are left out here and not after, so that they
    // do not shorten a page. An account that is there but has no name yet
    // reads as an empty one: only a deleted account is `None`.
    let known: Vec<&str> = ModAction::ALL.iter().map(|kind| kind.id()).collect();
    let rows: Vec<Row> = sqlx::query_as(
        "SELECT m.id, floor(extract(epoch FROM m.created_at))::bigint AS at, m.kind,
                CASE WHEN a.id IS NOT NULL THEN COALESCE(a.display_name, '') END AS actor,
                CASE WHEN t.id IS NOT NULL THEN COALESCE(t.display_name, '') END AS target,
                m.report_id,
                s.id AS sanction_id, s.kind AS sanction_kind, s.rule,
                floor(extract(epoch FROM s.starts_at))::bigint AS starts_at,
                ceil(extract(epoch FROM s.ends_at))::bigint AS ends_at,
                floor(extract(epoch FROM s.lifted_at))::bigint AS lifted_at
         FROM mod_actions m
         LEFT JOIN accounts a ON a.id = m.actor_id
         LEFT JOIN accounts t ON t.id = m.target_id
         LEFT JOIN sanctions s ON s.id = m.sanction_id
         WHERE ($1 OR m.actor_id = $2)
           AND ($3::bigint IS NULL OR m.id < $3)
           AND m.kind = ANY($4)
         ORDER BY m.id DESC LIMIT $5",
    )
    .bind(actor.role == Role::Owner)
    .bind(actor.account)
    .bind(before)
    .bind(known)
    .bind(PAGE)
    .fetch_all(db)
    .await?;
    // Book ch. 13 (iterators): `filter_map` maps each row and drops the
    // `None`s in one step.
    Ok(rows.into_iter().filter_map(Row::entry).collect())
}

/// A stored sanction as the panel shows it; `None` for a kind from a newer
/// server. A rule from one reads as `Other`, as in `sanctions::active`.
pub(super) fn sanction_view(
    id: i64,
    kind: &str,
    rule: &str,
    starts_at: i64,
    ends_at: i64,
    lifted_at: Option<i64>,
) -> Option<SanctionView> {
    Some(SanctionView {
        id,
        kind: SanctionKind::from_id(kind)?,
        rule: ReportCategory::from_id(rule).unwrap_or(ReportCategory::Other),
        starts_at: secs(starts_at),
        ends_at: secs(ends_at),
        lifted_at: lifted_at.map(secs),
    })
}

/// Unix seconds from the database, which has no unsigned numbers.
pub(super) fn secs(epoch: i64) -> u64 {
    u64::try_from(epoch).unwrap_or(0)
}
