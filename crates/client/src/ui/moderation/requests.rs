//! The panel's requests, all under `/mod`. Not unit-tested: each one only
//! moves bytes between `api::moderate`, which calls the browser, and the pure
//! functions that read an answer (`mod_common.rs`).

use lambdaria_shared::moderation::{
    AppealDecision, AppealEntry, AppealOutcome, AppointRequest, Appointment, Decision, HeldSummary,
    HistoryEntry, MessageState, ModeratorView, QuestionReports, ReportDetail, ReportSummary,
};

use crate::api::{moderate, remove_moderator_url};
use crate::mod_common::{ModError, read, read_done};
use crate::moderation::hide::read_hidden;
use crate::moderation::{AppealsAfter, Cursor, HeldAfter, Page, QuestionsAfter};

/// One page of the moderation queue.
pub async fn get_reports(base: &str, page: Page<Cursor>) -> Result<Vec<ReportSummary>, ModError> {
    let (status, body) = moderate("GET", &page.url(base), None).await?;
    read(status, &body)
}

/// `GET {base}/mod/reports/{id}`: a report with its context.
pub async fn get_report(base: &str, id: i64) -> Result<ReportDetail, ModError> {
    let (status, body) = moderate("GET", &format!("{base}/mod/reports/{id}"), None).await?;
    read(status, &body)
}

/// `POST {base}/mod/reports/{id}/decide`: decides the report.
pub async fn decide_report(base: &str, id: i64, decision: &Decision) -> Result<(), ModError> {
    let url = format!("{base}/mod/reports/{id}/decide");
    let body = serde_json::to_string(decision).expect("a decision always serializes");
    let (status, body) = moderate("POST", &url, Some(&body)).await?;
    read_done(status, &body)
}

/// One page of the moderation history.
pub async fn get_history(base: &str, page: Page<i64>) -> Result<Vec<HistoryEntry>, ModError> {
    let (status, body) = moderate("GET", &page.url(base), None).await?;
    read(status, &body)
}

/// One page of the held reports, for an owner.
pub async fn get_held(base: &str, page: Page<HeldAfter>) -> Result<Vec<HeldSummary>, ModError> {
    let (status, body) = moderate("GET", &page.url(base), None).await?;
    read(status, &body)
}

/// Sets report `id` aside for an authority: `POST
/// {base}/mod/reports/{id}/hold`. Without `hold` it is `release`, which
/// gives it back to the usual deletion period.
pub async fn hold_report(base: &str, id: i64, hold: bool) -> Result<(), ModError> {
    let what = if hold { "hold" } else { "release" };
    let url = format!("{base}/mod/reports/{id}/{what}");
    let (status, body) = moderate("POST", &url, None).await?;
    read_done(status, &body)
}

/// `POST {base}/mod/reports/{id}/hide-message`: hides the reported message
/// from the players. A second time is a success too.
pub async fn hide_message(base: &str, id: i64) -> Result<MessageState, ModError> {
    let url = format!("{base}/mod/reports/{id}/hide-message");
    let (status, body) = moderate("POST", &url, None).await?;
    read_hidden(status, &body)
}

/// `POST {base}/mod/sanctions/{id}/lift`: ends the sanction now.
pub async fn lift_sanction(base: &str, id: i64) -> Result<(), ModError> {
    let url = format!("{base}/mod/sanctions/{id}/lift");
    let (status, body) = moderate("POST", &url, None).await?;
    read_done(status, &body)
}

/// One page of the appeals that wait, for an owner.
pub async fn get_appeals(
    base: &str,
    page: Page<AppealsAfter>,
) -> Result<Vec<AppealEntry>, ModError> {
    let (status, body) = moderate("GET", &page.url(base), None).await?;
    read(status, &body)
}

/// `POST {base}/mod/appeals/{id}/decide`: keeps or lifts sanction `id`.
pub async fn decide_appeal(base: &str, id: i64, outcome: AppealOutcome) -> Result<(), ModError> {
    let url = format!("{base}/mod/appeals/{id}/decide");
    let decision = AppealDecision { outcome };
    let body = serde_json::to_string(&decision).expect("a decision always serializes");
    let (status, body) = moderate("POST", &url, Some(&body)).await?;
    read_done(status, &body)
}

/// The open reports about questions, by question.
pub async fn get_questions(
    base: &str,
    page: Page<QuestionsAfter>,
) -> Result<QuestionReports, ModError> {
    let (status, body) = moderate("GET", &page.url(base), None).await?;
    read(status, &body)
}

/// `POST {base}/mod/questions/{id}/close`: closes report `id` and the rest of
/// its group.
pub async fn close_question(base: &str, id: i64) -> Result<(), ModError> {
    let url = format!("{base}/mod/questions/{id}/close");
    let (status, body) = moderate("POST", &url, None).await?;
    read_done(status, &body)
}

/// The moderators, for an owner.
pub async fn get_moderators(base: &str, page: Page<()>) -> Result<Vec<ModeratorView>, ModError> {
    let (status, body) = moderate("GET", &page.url(base), None).await?;
    read(status, &body)
}

/// `POST {base}/mod/moderators`: whom a GitHub login names and, with
/// `confirm`, their appointment.
pub async fn appoint_moderator(
    base: &str,
    request: &AppointRequest,
) -> Result<Appointment, ModError> {
    let url = format!("{base}/mod/moderators");
    let body = serde_json::to_string(request).expect("a request always serializes");
    let (status, body) = moderate("POST", &url, Some(&body)).await?;
    read(status, &body)
}

/// `POST {base}/mod/moderators/{handle}/remove`.
pub async fn remove_moderator(base: &str, handle: &str) -> Result<(), ModError> {
    // A handle of another shape names nobody.
    let url = remove_moderator_url(base, handle).ok_or(ModError::NotFound)?;
    let (status, body) = moderate("POST", &url, None).await?;
    read_done(status, &body)
}
