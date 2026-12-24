//! Reports about the questions (ADR 050): what a player may report
//! ([`Judged`]), storing one, and the panel's list and closing.
//!
//! **The answer stays here.** Nothing in this module holds what the player
//! answered, whether it was right, or which option is: a refusal cannot
//! say it by accident, and a moderator reads the question in the content.
//!
//! **Who sent it** is in the table only, for the limits, the export and the
//! deletion. The panel's queries do not read it, and closing does not store
//! who closed.

use std::collections::{HashMap, VecDeque};
use std::fmt;

use lambdaria_shared::content::{QuestionId, Track};
use lambdaria_shared::moderation::{
    QUESTION_REPORTS_PAGE, QuestionCategory, QuestionGroup, QuestionPlace, QuestionReportView,
    QuestionReports,
};
use lambdaria_shared::protocol::{Lang, MAX_JUDGED_QUESTIONS};
use lambdaria_shared::report::ReportDetails;
use sqlx::PgPool;
use sqlx::postgres::PgTransaction;

use super::history::secs;
use super::routes::ModError;
use crate::db;
use crate::study::Served;

/// How many questions an account may report in an hour, apart from the
/// reports of players.
pub(crate) const QUESTION_REPORTS_PER_HOUR: i64 = 10;

/// A question the server judged an answer to, and the version of the
/// questions it came from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct JudgedQuestion {
    pub served: Served,
    /// `content_versions.quiz_digest`.
    pub quiz_digest: String,
}

/// The last questions whose answer the server judged on one connection,
/// oldest first: the only ones it may report. It belongs to the connection,
/// so it outlives the chapter, the review and the fight.
// Book ch. 8 (collections): a `VecDeque` is a `Vec` that also gives up its
// first element cheaply, which is what "the oldest leaves" needs.
#[derive(Debug, Default)]
pub(crate) struct Judged(VecDeque<JudgedQuestion>);

impl Judged {
    /// Adds a question just judged. The same question in the same place has
    /// one entry, the newest: a new answer replaces it. Over
    /// [`MAX_JUDGED_QUESTIONS`], the oldest entry leaves.
    pub fn record(&mut self, new: JudgedQuestion) {
        let served = &new.served;
        self.0
            .retain(|old| !is(&old.served, served.place, &served.source, &served.question));
        self.0.push_back(new);
        if self.0.len() > MAX_JUDGED_QUESTIONS {
            self.0.pop_front();
        }
    }

    /// The entry of the question a player names, if they may report it.
    pub fn find(
        &self,
        place: QuestionPlace,
        source: &str,
        question: &QuestionId,
    ) -> Option<&JudgedQuestion> {
        self.0
            .iter()
            .find(|entry| is(&entry.served, place, source, question))
    }
}

/// Whether `served` is this question, in this place.
fn is(served: &Served, place: QuestionPlace, source: &str, question: &QuestionId) -> bool {
    served.place == place && served.source == source && served.question == *question
}

/// Why a report was not stored.
// Book ch. 9 (own error type): the connection turns the first two into an
// answer that helps; the last one is a failure of ours.
#[derive(Debug)]
pub(crate) enum QuestionReportError {
    /// The account's report of this question is still open.
    AlreadyOpen,
    /// Already [`QUESTION_REPORTS_PER_HOUR`] in the last hour; the oldest of
    /// them leaves the hour in `retry_after_secs`.
    OverLimit { retry_after_secs: u32 },
    /// The database failed or took too long.
    Db(sqlx::Error),
}

impl From<sqlx::Error> for QuestionReportError {
    fn from(error: sqlx::Error) -> Self {
        QuestionReportError::Db(error)
    }
}

// Fixed texts only: a database error can quote a row's values, here what
// the player wrote.
impl fmt::Display for QuestionReportError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            QuestionReportError::AlreadyOpen => write!(f, "the question has an open report"),
            QuestionReportError::OverLimit { .. } => {
                write!(f, "too many question reports in an hour")
            }
            QuestionReportError::Db(_) => write!(f, "a question report query failed"),
        }
    }
}

impl std::error::Error for QuestionReportError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            QuestionReportError::Db(error) => Some(error),
            _ => None,
        }
    }
}

/// Stores `account`'s report of `judged`, with the time limit of
/// [`db::limited`]. The hourly limit is looked at first, by the database's
/// clock, then whether the question has an open report.
pub(crate) async fn report(
    pool: &PgPool,
    account: i64,
    judged: &JudgedQuestion,
    category: QuestionCategory,
    details: Option<&ReportDetails>,
) -> Result<(), QuestionReportError> {
    let JudgedQuestion {
        served,
        quiz_digest,
    } = judged;
    db::limited(pool, async |tx| {
        // Two tabs of one account count and insert one after the other, so
        // they cannot both pass the limit (as in `safety::report`).
        sqlx::query("SELECT 1 FROM accounts WHERE id = $1 FOR NO KEY UPDATE")
            .bind(account)
            .execute(&mut **tx)
            .await?;
        let (count, oldest_leaves_in): (i64, Option<f64>) = sqlx::query_as(
            "SELECT count(*),
                    extract(epoch FROM min(created_at) + interval '1 hour' - now())::float8
             FROM question_reports
             WHERE account_id = $1 AND created_at > now() - interval '1 hour'",
        )
        .bind(account)
        .fetch_one(&mut **tx)
        .await?;
        if count >= QUESTION_REPORTS_PER_HOUR {
            // Rounded up, so a retry at that time goes through.
            let secs = oldest_leaves_in.unwrap_or(0.0).max(0.0).ceil();
            return Err(QuestionReportError::OverLimit {
                retry_after_secs: secs as u32,
            });
        }
        // The partial unique index says whether there is an open one; no
        // read before the insert could miss a report made meanwhile.
        let stored = sqlx::query(
            "INSERT INTO question_reports
                 (account_id, place, source, question, variant, lang, quiz_digest,
                  category, details)
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)
             ON CONFLICT (account_id, source, question) WHERE closed_at IS NULL DO NOTHING",
        )
        .bind(account)
        .bind(served.place.id())
        .bind(&served.source)
        .bind(served.question.as_str())
        .bind(served.variant.map_or("", Track::id))
        .bind(served.lang.code())
        .bind(quiz_digest)
        .bind(category.id())
        .bind(details.map(ReportDetails::as_str))
        .execute(&mut **tx)
        .await?;
        if stored.rows_affected() == 0 {
            return Err(QuestionReportError::AlreadyOpen);
        }
        Ok(())
    })
    .await
}

/// What an open report is about: two with the same key are in one group.
// Book ch. 8 (hash maps): deriving `Eq` and `Hash` is what lets a struct be
// a key.
#[derive(Clone, PartialEq, Eq, Hash)]
struct GroupKey {
    source: String,
    question: String,
    /// `""` for the original question, as stored.
    variant: String,
    lang: Lang,
}

/// A row of the panel's query. It has no account.
#[derive(sqlx::FromRow)]
struct Row {
    id: i64,
    place: String,
    source: String,
    question: String,
    variant: String,
    lang: String,
    category: String,
    details: Option<String>,
    reported_at: i64,
    same_version: bool,
    /// How many open reports are about the same text, this one included.
    in_group: i64,
}

/// The oldest [`QUESTION_REPORTS_PAGE`] open reports, grouped by question.
/// `quiz_digest` is that of the questions served now, if there are any.
pub(super) async fn open(
    tx: &mut PgTransaction<'_>,
    quiz_digest: Option<&str>,
) -> Result<QuestionReports, sqlx::Error> {
    // One more than the page, to know whether there are more. `count(*) OVER`
    // is worked out before `LIMIT` cuts the rows, so it counts them all.
    let mut rows: Vec<Row> = sqlx::query_as(
        "SELECT id, place, source, question, variant, lang, category, details,
                extract(epoch FROM created_at)::bigint AS reported_at,
                quiz_digest IS NOT DISTINCT FROM $1 AS same_version,
                count(*) OVER (PARTITION BY source, question, variant, lang) AS in_group
         FROM question_reports
         WHERE closed_at IS NULL
         ORDER BY id
         LIMIT $2",
    )
    .bind(quiz_digest)
    .bind(QUESTION_REPORTS_PAGE as i64 + 1)
    .fetch_all(&mut **tx)
    .await?;
    let more = rows.len() > QUESTION_REPORTS_PAGE;
    rows.truncate(QUESTION_REPORTS_PAGE);
    Ok(QuestionReports {
        groups: grouped(rows),
        more,
    })
}

/// The rows by question, each group where its first row was. A row with an
/// id only a newer server knows is left out.
fn grouped(rows: Vec<Row>) -> Vec<QuestionGroup> {
    let mut groups: Vec<QuestionGroup> = Vec::new();
    // Book ch. 8 (hash maps): the map finds a group by its key, and the
    // `Vec` keeps the order, which a map does not have.
    let mut index: HashMap<GroupKey, usize> = HashMap::new();
    for row in rows {
        let (Some(place), Some(category), Some(lang)) = (
            QuestionPlace::from_id(&row.place),
            QuestionCategory::from_id(&row.category),
            Lang::from_tag(&row.lang),
        ) else {
            continue;
        };
        let key = GroupKey {
            source: row.source,
            question: row.question,
            variant: row.variant,
            lang,
        };
        // `entry` looks the key up once, for both "is it there" and "add it".
        let at = *index.entry(key.clone()).or_insert_with(|| {
            groups.push(QuestionGroup {
                source: key.source,
                question: key.question,
                variant: (!key.variant.is_empty()).then_some(key.variant),
                lang,
                open: u32::try_from(row.in_group).unwrap_or(u32::MAX),
                reports: Vec::new(),
            });
            groups.len() - 1
        });
        groups[at].reports.push(QuestionReportView {
            id: row.id,
            place,
            category,
            reported_at: secs(row.reported_at),
            text: row.details,
            same_version: row.same_version,
        });
    }
    groups
}

/// Closes the report `id` and every other report of its group that is open
/// when this reads the group, whoever sent them, and says how many. That
/// includes reports the moderator has not read: those that came after they
/// loaded the list, and those beyond its [`QUESTION_REPORTS_PAGE`]. Only a
/// report sent after this read the group stays open.
///
/// [`ModError::NotFound`] when there is no such report, and
/// [`ModError::AlreadyClosed`] when it was closed before, also by a request
/// at the same time.
pub(super) async fn close(tx: &mut PgTransaction<'_>, id: i64) -> Result<u64, ModError> {
    // The rows are locked smaller id first, so two closings of one group,
    // each by another of its ids, wait for each other instead of
    // deadlocking. The second then finds them closed and does not get them.
    let ids: Vec<i64> = sqlx::query_scalar(
        "SELECT one.id
         FROM question_reports AS one
         JOIN question_reports AS named USING (source, question, variant, lang)
         WHERE named.id = $1 AND named.closed_at IS NULL AND one.closed_at IS NULL
         ORDER BY one.id
         FOR UPDATE OF one",
    )
    .bind(id)
    .fetch_all(&mut **tx)
    .await?;
    // Without `id` itself, there is nothing to close, even with other rows
    // here: after the wait PostgreSQL looks again only at the rows it locks,
    // so a report sent after the first closing read the group comes back
    // alone. That one is a new group, which nobody asked to close.
    if !ids.contains(&id) {
        let there: Option<i64> =
            sqlx::query_scalar("SELECT id FROM question_reports WHERE id = $1")
                .bind(id)
                .fetch_optional(&mut **tx)
                .await?;
        return Err(match there {
            Some(_) => ModError::AlreadyClosed,
            None => ModError::NotFound,
        });
    }
    let closed = sqlx::query("UPDATE question_reports SET closed_at = now() WHERE id = ANY($1)")
        .bind(&ids)
        .execute(&mut **tx)
        .await?;
    Ok(closed.rows_affected())
}

#[cfg(test)]
mod tests {
    use lambdaria_shared::content::Lang as ContentLang;

    use super::*;

    fn judged(place: QuestionPlace, question: &str, quiz_digest: &str) -> JudgedQuestion {
        JudgedQuestion {
            served: Served {
                place,
                source: "round-trip-time".to_string(),
                question: QuestionId::new(question).unwrap(),
                variant: None,
                lang: ContentLang::Pt,
            },
            quiz_digest: quiz_digest.to_string(),
        }
    }

    fn has(list: &Judged, place: QuestionPlace, question: &str) -> bool {
        let question = QuestionId::new(question).unwrap();
        list.find(place, "round-trip-time", &question).is_some()
    }

    #[test]
    fn the_51st_drops_the_oldest() {
        let mut list = Judged::default();
        for n in 1..=50 {
            list.record(judged(QuestionPlace::Chapter, &format!("c1-q{n}"), "d"));
        }
        assert!(has(&list, QuestionPlace::Chapter, "c1-q1"));

        list.record(judged(QuestionPlace::Chapter, "c1-q51", "d"));
        assert!(!has(&list, QuestionPlace::Chapter, "c1-q1"));
        for n in 2..=51 {
            assert!(
                has(&list, QuestionPlace::Chapter, &format!("c1-q{n}")),
                "{n}"
            );
        }
    }

    /// A replaced entry makes no room problem, and is the newest again.
    #[test]
    fn new_answer_replaces_the_entry() {
        let mut list = Judged::default();
        for n in 1..=50 {
            list.record(judged(QuestionPlace::Chapter, &format!("c1-q{n}"), "old"));
        }
        list.record(judged(QuestionPlace::Chapter, "c1-q2", "new"));
        assert_eq!(list.0.len(), 50);
        let q2 = QuestionId::new("c1-q2").unwrap();
        let entry = list.find(QuestionPlace::Chapter, "round-trip-time", &q2);
        assert_eq!(entry.unwrap().quiz_digest, "new");
        // It took its own place, not that of the oldest.
        assert!(has(&list, QuestionPlace::Chapter, "c1-q1"));

        // After `c1-q1`, the oldest is `c1-q3`.
        for question in ["c1-q51", "c1-q52"] {
            list.record(judged(QuestionPlace::Chapter, question, "new"));
        }
        assert!(has(&list, QuestionPlace::Chapter, "c1-q2"));
        assert!(!has(&list, QuestionPlace::Chapter, "c1-q3"));
    }

    #[test]
    fn a_question_has_one_entry_for_each_place() {
        let mut list = Judged::default();
        list.record(judged(QuestionPlace::Chapter, "c1-q1", "d"));
        assert!(!has(&list, QuestionPlace::Review, "c1-q1"));
        list.record(judged(QuestionPlace::Review, "c1-q1", "d"));
        assert_eq!(list.0.len(), 2);
        assert!(has(&list, QuestionPlace::Chapter, "c1-q1"));
        assert!(has(&list, QuestionPlace::Review, "c1-q1"));
        // Another master's question of the same id is another question.
        let q1 = QuestionId::new("c1-q1").unwrap();
        assert!(list.find(QuestionPlace::Chapter, "cents", &q1).is_none());
    }

    /// Only the four things that say which text was shown make a group, and
    /// a group stays where its first report was.
    #[test]
    fn rows_are_grouped_by_the_text_shown() {
        let row = |id, question: &str, variant: &str, lang: &str| Row {
            id,
            place: "chapter".to_string(),
            source: "round-trip-time".to_string(),
            question: question.to_string(),
            variant: variant.to_string(),
            lang: lang.to_string(),
            category: "typo".to_string(),
            details: None,
            reported_at: id,
            same_version: true,
            in_group: 3,
        };
        let groups = grouped(vec![
            row(1, "c1-q1", "", "pt"),
            row(2, "c1-q2", "", "pt"),
            row(3, "c1-q1", "rust", "pt"),
            row(4, "c1-q1", "", "en"),
            Row {
                place: "review".to_string(),
                ..row(5, "c1-q1", "", "pt")
            },
            Row {
                category: "from_a_newer_server".to_string(),
                ..row(6, "c1-q1", "", "pt")
            },
        ]);
        let ids: Vec<Vec<i64>> = groups
            .iter()
            .map(|group| group.reports.iter().map(|report| report.id).collect())
            .collect();
        assert_eq!(ids, [vec![1, 5], vec![2], vec![3], vec![4]]);
        assert_eq!(groups[0].open, 3);
        assert_eq!(groups[0].variant, None);
        assert_eq!(groups[2].variant.as_deref(), Some("rust"));
    }

    /// An error that reaches a log says nothing of the database's own text.
    #[test]
    fn errors_are_fixed_texts() {
        let db = QuestionReportError::Db(sqlx::Error::Protocol("a secret".to_string()));
        assert_eq!(db.to_string(), "a question report query failed");
        let over = QuestionReportError::OverLimit {
            retry_after_secs: 61,
        };
        assert_eq!(over.to_string(), "too many question reports in an hour");
    }
}
