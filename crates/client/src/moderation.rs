//! The rules of the moderation panel (M9 Tasks 11 and 12): the queue, the
//! report on the screen, the decision being written, the held reports, the
//! history and the team, and what the player who moderates is told for each answer of the
//! server. Plain Rust, tested on the host; `ui/moderation/` draws it and
//! sends the requests.
//!
//! [`Desk`] is all of it in one value. Whatever may happen (a press, an
//! answer, a minute gone by) is a method that changes the desk and returns
//! the request to send, if there is one.
//!
//! Nothing here decides who may do what. The server checks every request
//! again; this only keeps the panel from offering what it would refuse.
// Book ch. 7 (modules): `pages` is the list every tab is made of; `held`,
// `history`, `team`, `appeals` and `questions` have what only those lists
// need, and `hide` what hiding a reported message does. The desk, which holds
// them all together, stays here.

pub mod appeals;
pub mod held;
pub mod hide;
pub mod history;
pub mod pages;
pub mod questions;
pub mod team;

use std::collections::BTreeMap;

use lambdaria_shared::moderation::{
    AppealEntry, AppointRequest, Appointment, DISMISSED_REPORT_DAYS, Decision, HeldSummary,
    HistoryEntry, MAX_MOD_MESSAGE_CHARS, MessageState, ModMessage, ModMessageError, ModeratorView,
    REPORTS_PAGE, ReportDetail, ReportStatus, ReportSummary, Role, SanctionKind, SanctionLength,
    lengths,
};
use lambdaria_shared::protocol::ReportCategory;
use lambdaria_shared::text::clean_line;

use crate::chat_wait::LocalTime;
use crate::i18n::Lang;
use crate::i18n::panel::{t, t_args, t_text, t_with};
use crate::mod_common::{ModError, day_text};
use crate::panel_link::PanelNotice;
use crate::sanction::date_line_by;

use appeals::Appealing;
pub use appeals::AppealsAfter;
pub use held::HeldAfter;
pub use pages::{Page, Pages, Row, Shown};
use questions::Questions;
pub use questions::QuestionsAfter;
use team::Team;

/// How often an open panel asks for the queue again.
pub const POLL_MS: u32 = 60_000;

/// Whether the queue is asked for when the minute is over: only while the
/// panel is open, on a browser tab that somebody sees.
pub fn should_poll(open: bool, page_hidden: bool) -> bool {
    open && !page_hidden
}

// ---- What went wrong ----

// Book ch. 7 (paths): the error itself is in `mod_common.rs`, as the players'
// requests end in it too. A type may have an `impl` in any module of its
// crate, and what only the panel says of one is here.
impl ModError {
    /// The Fluent key of the text about it. A decision that may have been
    /// stored has other texts: see [`after`].
    pub fn key(self) -> &'static str {
        match self {
            ModError::Offline => "mod-error-offline",
            ModError::SignedOut => "mod-error-signed-out",
            ModError::NoRole => "mod-error-no-role",
            ModError::Banned => "mod-error-banned",
            ModError::Terms => "mod-error-terms",
            ModError::OwnerOnly => "mod-error-owner-only",
            ModError::LengthNotAllowed => "mod-error-length",
            ModError::OwnAccount => "mod-error-own-account",
            ModError::TargetIsOwner => "mod-error-target-owner",
            ModError::TargetIsModerator => "mod-error-target-moderator",
            ModError::NotFound => "mod-error-not-found",
            ModError::AlreadyDecided => "mod-already-decided",
            ModError::AccountGone => "mod-account-gone",
            ModError::LongerActive => "mod-error-longer-active",
            ModError::NotYours => "mod-error-not-yours",
            ModError::NotActive => "mod-error-not-active",
            ModError::AlreadyAppealed => "appeal-error-already",
            ModError::AlreadyClosed => "mod-questions-already",
            ModError::UnknownLogin => "mod-team-unknown",
            ModError::AmbiguousLogin => "mod-team-ambiguous",
            ModError::ProfileUnfinished => "mod-team-unfinished",
            ModError::TargetBanned => "mod-team-banned",
            ModError::AlreadyModerator => "mod-team-already",
            ModError::NoHoldKey => "mod-held-no-key",
            ModError::CannotOpen => "mod-held-cannot-open",
            ModError::CannotSeal => "mod-hold-cannot-seal",
            ModError::AlreadyHeld => "mod-already-held",
            ModError::NotHeld => "mod-already-released",
            ModError::Busy => "mod-error-busy",
            ModError::Refused => "mod-error-refused",
            ModError::Broken => "mod-error-broken",
        }
    }

    /// The same for a request that changes something: without an answer, or
    /// with a failure in the middle, the change may have been stored, and the
    /// text says so.
    fn change_key(self) -> &'static str {
        match self {
            ModError::Offline => "mod-unsure-offline",
            ModError::Broken => "mod-unsure-broken",
            error => error.key(),
        }
    }

    /// Whether the same request may work a moment later, so that "Try again"
    /// is worth offering.
    pub fn may_pass(self) -> bool {
        matches!(self, ModError::Offline | ModError::Busy | ModError::Broken)
    }

    /// Whether the account can no longer moderate: nothing of the panel may
    /// stay on the screen.
    fn ends_it(self) -> bool {
        matches!(
            self,
            ModError::SignedOut | ModError::NoRole | ModError::Banned | ModError::Terms
        )
    }

    /// Whether the way back is to load the page again, which loses what was
    /// written: the panel shows it once more, to be copied.
    pub fn asks_to_reload(self) -> bool {
        matches!(self, ModError::SignedOut | ModError::Terms)
    }
}

// ---- The queue ----

/// The last report of a page: the next page starts after it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Cursor {
    id: i64,
    /// Whether it is a child-safety report. Those come first in the queue,
    /// so the id alone does not say where the next page starts.
    child: bool,
}

impl Cursor {
    fn of(report: &ReportSummary) -> Cursor {
        Cursor {
            id: report.id,
            child: is_urgent(report.category),
        }
    }
}

/// Whether the report has the "urgent" mark.
pub fn is_urgent(category: Option<ReportCategory>) -> bool {
    category == Some(ReportCategory::ChildSafety)
}

/// The open reports, in the server's order.
pub type Queue = Pages<ReportSummary>;

impl Row for ReportSummary {
    const PAGE: usize = REPORTS_PAGE;
    type Id = i64;
    type After = Cursor;

    fn id(&self) -> i64 {
        self.id
    }

    fn after(&self) -> Cursor {
        Cursor::of(self)
    }
}

impl Page<Cursor> {
    pub fn url(self, base: &str) -> String {
        match self.after {
            None => format!("{base}/mod/reports?state=open"),
            Some(Cursor { id, child }) => {
                format!("{base}/mod/reports?state=open&after={id}&after_child={child}")
            }
        }
    }
}

// ---- The decision ----

/// What to do about a report, as the form offers it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    Dismiss,
    /// A neutral name in place of an offensive one (M9 Task 15).
    ResetName,
    Mute,
    Ban,
}

impl Action {
    pub const ALL: [Action; 4] = [
        Action::Dismiss,
        Action::ResetName,
        Action::Mute,
        Action::Ban,
    ];

    /// The sanction it gives, if any.
    fn kind(self) -> Option<SanctionKind> {
        match self {
            Action::Dismiss | Action::ResetName => None,
            Action::Mute => Some(SanctionKind::ChatMute),
            Action::Ban => Some(SanctionKind::Ban),
        }
    }

    pub fn key(self) -> &'static str {
        match self {
            Action::Dismiss => "mod-action-dismiss",
            Action::ResetName => "mod-action-reset",
            Action::Mute => kind_key(SanctionKind::ChatMute),
            Action::Ban => kind_key(SanctionKind::Ban),
        }
    }
}

pub fn kind_key(kind: SanctionKind) -> &'static str {
    match kind {
        SanctionKind::ChatMute => "mod-action-mute",
        SanctionKind::Ban => "mod-action-ban",
    }
}

pub fn length_key(length: SanctionLength) -> &'static str {
    match length {
        SanctionLength::Hour1 => "mod-length-1h",
        SanctionLength::Hours24 => "mod-length-24h",
        SanctionLength::Day1 => "mod-length-1d",
        SanctionLength::Days7 => "mod-length-7d",
        SanctionLength::Days30 => "mod-length-30d",
        SanctionLength::Year1 => "mod-length-1y",
    }
}

/// The decision being written. It stays while its report is open, also when
/// sending it fails.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Form {
    /// The role that decides, which says how long a sanction may be.
    role: Role,
    /// The reported account was deleted: there is nobody to sanction.
    pub gone: bool,
    action: Option<Action>,
    length: Option<SanctionLength>,
    pub rule: Option<ReportCategory>,
    pub message: String,
    /// What the confirmation shows, and exactly what is sent.
    review: Option<Decision>,
    sending: bool,
    /// An earlier try may have been stored: its answer never came, or the
    /// server failed.
    unsure: bool,
    /// Why the last try did not work.
    pub error: Option<&'static str>,
}

impl Form {
    fn new(role: Role, gone: bool) -> Form {
        Form {
            role,
            gone,
            action: None,
            length: None,
            rule: None,
            message: String::new(),
            review: None,
            sending: false,
            unsure: false,
            error: None,
        }
    }

    /// What can be done about this report.
    pub fn actions(&self) -> &'static [Action] {
        if self.gone {
            &[Action::Dismiss]
        } else {
            &Action::ALL
        }
    }

    pub fn action(&self) -> Option<Action> {
        self.action
    }

    pub fn length(&self) -> Option<SanctionLength> {
        self.length
    }

    /// Whether the action needs a length and a rule.
    pub fn is_sanction(&self) -> bool {
        self.action.and_then(Action::kind).is_some()
    }

    /// Whether the player reads a message with it: with all but a dismissal,
    /// of which they are not told.
    pub fn needs_message(&self) -> bool {
        self.action.is_some_and(|action| action != Action::Dismiss)
    }

    /// The lengths of the chosen action, from the same function the server
    /// checks with.
    pub fn lengths(&self) -> &'static [SanctionLength] {
        self.action
            .and_then(Action::kind)
            .map_or(&[], |kind| lengths(kind, self.role))
    }

    /// Picks the action. A length it does not offer is no longer chosen.
    pub fn choose(&mut self, action: Action) {
        self.action = Some(action);
        let offered = self.lengths();
        self.length = self.length.filter(|length| offered.contains(length));
    }

    /// Picks a length, if the action offers it.
    pub fn choose_length(&mut self, length: SanctionLength) {
        if self.lengths().contains(&length) {
            self.length = Some(length);
        }
    }

    /// The same form for the report opened again. The role and the reported
    /// account may be others by now: what they no longer allow is not chosen
    /// any more.
    // Book ch. 5 (struct update syntax): the fields named here are new, and
    // `..self` moves the rest over.
    fn resumed(self, role: Role, gone: bool) -> Form {
        let mut form = Form {
            role,
            gone,
            review: None,
            sending: false,
            // Without its answer, the decision may have been stored.
            unsure: self.unsure || self.sending,
            error: None,
            ..self
        };
        form.action = form.action.filter(|action| form.actions().contains(action));
        let offered = form.lengths();
        form.length = form.length.filter(|length| offered.contains(length));
        form
    }

    /// Whether there is something to lose: more than the action, which one
    /// press brings back.
    fn is_written(&self) -> bool {
        self.length.is_some() || self.rule.is_some() || !self.message.trim().is_empty()
    }

    /// The letters of the message, counted as the server counts them: once
    /// it is cleaned ([`ModMessage::parse`]), so spaces at the ends do not
    /// count.
    pub fn count(&self) -> usize {
        clean_line(&self.message).chars().count()
    }

    /// The decision, or the Fluent key of what is still missing.
    fn draft(&self) -> Result<Decision, &'static str> {
        // Book ch. 9 (`?`): `ok_or` turns "nothing chosen" into the key, and
        // `?` returns the first one missing, in the order of the form.
        let kind = match self.action.ok_or("mod-needs-action")? {
            Action::Dismiss => return Ok(Decision::Dismiss),
            Action::ResetName => {
                let message = self.parsed_message()?;
                return Ok(Decision::ResetName { message });
            }
            Action::Mute => SanctionKind::ChatMute,
            Action::Ban => SanctionKind::Ban,
        };
        let length = self.length.ok_or("mod-needs-length")?;
        let rule = self.rule.ok_or("mod-needs-rule")?;
        let message = self.parsed_message()?;
        Ok(Decision::Sanction {
            kind,
            length,
            rule,
            message,
        })
    }

    /// The message as it is sent, or the Fluent key of what is wrong with it.
    fn parsed_message(&self) -> Result<ModMessage, &'static str> {
        ModMessage::parse(&self.message).map_err(|error| match error {
            ModMessageError::Empty => "mod-needs-message",
            ModMessageError::TooLong => "mod-message-too-long",
        })
    }

    /// The Fluent key of what is missing before the decision can be
    /// reviewed.
    pub fn missing(&self) -> Option<&'static str> {
        self.draft().err()
    }
}

/// "120/300", under the message.
pub fn counter(count: usize) -> String {
    format!("{count}/{MAX_MOD_MESSAGE_CHARS}")
}

/// What comes after the server answered a decision.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum After {
    /// Back to the list, with this line, and the list is asked for again.
    Queue(&'static str),
    /// The form again, as it was, with this error.
    Form(&'static str),
    /// The account can no longer moderate.
    End(ModError),
}

/// Reads the answer of a decision. `unsure` is whether an earlier try may
/// have been stored: "already decided" may then be that very decision, and
/// the text does not say that it was someone else.
fn after(answer: Result<(), ModError>, unsure: bool) -> After {
    // Book ch. 6 (match): the errors with an arm of their own come first,
    // and the last one takes all that only need their text.
    match answer {
        Ok(()) => After::Queue("mod-decided"),
        Err(error) if error.ends_it() => After::End(error),
        Err(ModError::AlreadyDecided) if unsure => After::Queue("mod-already-decided-maybe-you"),
        Err(
            error @ (ModError::AlreadyDecided | ModError::NotFound | ModError::TargetIsModerator),
        ) => After::Queue(error.key()),
        Err(ModError::Offline) => After::Form("mod-send-failed"),
        Err(ModError::Broken) => After::Form("mod-send-unsure"),
        Err(error) => After::Form(error.key()),
    }
}

// ---- The whole panel ----

/// What the panel shows.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Step {
    #[default]
    Closed,
    Queue,
    Report,
    Decide,
    Confirm,
    /// The held reports, for an owner.
    Held,
    /// Whether to hold the report.
    Hold,
    /// Whether to release it.
    Release,
    /// Whether to hide the reported message from the players.
    Hide,
    History,
    /// Whether to lift the sanction of an entry.
    Lift,
    Team,
    /// Whether to appoint whom the login names.
    Appoint,
    /// Whether to remove a moderator.
    Remove,
    /// The appeals that wait, for an owner.
    Appeals,
    /// Whether to keep or to lift the sanction of one.
    Appeal,
    /// The reports about questions.
    Questions,
    /// Only why the account can no longer moderate.
    Ended(ModError),
}

impl Step {
    /// The tab that is open, on the windows that have tabs. The held reports
    /// have none of their own: a button of the queue opens them.
    pub fn tab(self) -> Option<Tab> {
        match self {
            Step::Queue | Step::Held => Some(Tab::Queue),
            Step::History => Some(Tab::History),
            Step::Team => Some(Tab::Team),
            Step::Appeals => Some(Tab::Appeals),
            Step::Questions => Some(Tab::Questions),
            _ => None,
        }
    }
}

/// A tab of the panel.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tab {
    Queue,
    History,
    Team,
    Appeals,
    Questions,
}

impl Tab {
    /// The Fluent key of its name.
    pub fn key(self) -> &'static str {
        match self {
            Tab::Queue => "mod-tab-queue",
            Tab::History => "mod-tab-history",
            Tab::Team => "mod-tab-team",
            Tab::Appeals => "mod-tab-appeals",
            Tab::Questions => "mod-tab-questions",
        }
    }

    fn step(self) -> Step {
        match self {
            Tab::Queue => Step::Queue,
            Tab::History => Step::History,
            Tab::Team => Step::Team,
            Tab::Appeals => Step::Appeals,
            Tab::Questions => Step::Questions,
        }
    }
}

/// The tabs of an account with `role`: the team and the appeals are only for
/// an owner. The questions come last, as in the approved reference.
pub fn tabs(role: Option<Role>) -> &'static [Tab] {
    match role {
        Some(Role::Owner) => &[
            Tab::Queue,
            Tab::History,
            Tab::Team,
            Tab::Appeals,
            Tab::Questions,
        ],
        _ => &[Tab::Queue, Tab::History, Tab::Questions],
    }
}

/// How something went, for a notice of the page.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Outcome {
    /// The Fluent key of the text.
    pub key: &'static str,
    /// The player it is about, where the text says the name.
    pub name: Option<String>,
    /// The number of the report, where the text says it.
    pub report: Option<i64>,
}

impl Outcome {
    /// One that says the number of the report.
    fn of_report(key: &'static str, id: i64) -> Outcome {
        Outcome {
            report: Some(id),
            // Book ch. 5 (struct update syntax): the rest as `From` makes it.
            ..Outcome::from(key)
        }
    }

    /// The text in `lang`, with the player's name or the report's number
    /// where there is one.
    fn text(&self, lang: Lang) -> String {
        match (&self.name, self.report) {
            (Some(name), _) => t_text(lang, self.key, &[("name", name)]),
            (None, Some(id)) => t_with(lang, self.key, &[("n", id)]),
            (None, None) => t(lang, self.key),
        }
    }

    /// Whether it is about something done as asked, not about why it was
    /// not, or something that lost its protection.
    fn is_done(&self) -> bool {
        matches!(
            self.key,
            "mod-decided"
                | "mod-held-done"
                | "mod-lifted"
                | "mod-team-added"
                | "mod-team-removed"
                | "mod-appeal-kept-done"
                | "mod-appeal-lifted-done"
                | "mod-questions-closed"
        )
    }

    /// The notice the page shows.
    pub fn notice(&self) -> PanelNotice {
        PanelNotice {
            done: self.is_done(),
            pt: self.text(Lang::Pt),
            en: self.text(Lang::En),
        }
    }
}

// Book ch. 10 (traits): most outcomes are only a text, and with `From` a key
// alone turns into one.
impl From<&'static str> for Outcome {
    fn from(key: &'static str) -> Outcome {
        Outcome {
            key,
            name: None,
            report: None,
        }
    }
}

/// What to ask the server for next: a page of a list, or a report.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ask {
    Queue(Page<Cursor>),
    Held(Page<HeldAfter>),
    History(Page<i64>),
    Team(Page<()>),
    Appeals(Page<AppealsAfter>),
    Questions(Page<QuestionsAfter>),
    Report(AskReport),
}

// Book ch. 10 (traits): with these the caller hands over the page of any
// list, or a report, as it is.
impl From<Page<Cursor>> for Ask {
    fn from(page: Page<Cursor>) -> Ask {
        Ask::Queue(page)
    }
}

impl From<Page<HeldAfter>> for Ask {
    fn from(page: Page<HeldAfter>) -> Ask {
        Ask::Held(page)
    }
}

impl From<Page<AppealsAfter>> for Ask {
    fn from(page: Page<AppealsAfter>) -> Ask {
        Ask::Appeals(page)
    }
}

impl From<Page<QuestionsAfter>> for Ask {
    fn from(page: Page<QuestionsAfter>) -> Ask {
        Ask::Questions(page)
    }
}

impl From<AskReport> for Ask {
    fn from(report: AskReport) -> Ask {
        Ask::Report(report)
    }
}

impl From<Page<i64>> for Ask {
    fn from(page: Page<i64>) -> Ask {
        Ask::History(page)
    }
}

impl From<Page<()>> for Ask {
    fn from(page: Page<()>) -> Ask {
        Ask::Team(page)
    }
}

/// The list a report was opened from: "Back" leads there.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Origin {
    #[default]
    Queue,
    Held,
    Appeals,
}

impl Origin {
    fn step(self) -> Step {
        match self {
            Origin::Queue => Step::Queue,
            Origin::Held => Step::Held,
            Origin::Appeals => Step::Appeals,
        }
    }
}

/// The report that was opened.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Opened {
    Loading,
    Failed(ModError),
    // Book ch. 15 (`Box`): an enum is as big as its largest variant. The box
    // keeps the report on the heap, so "loading" does not take its room.
    Ready(Box<ReportDetail>),
}

/// A report to ask the server for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AskReport {
    pub n: u32,
    pub id: i64,
}

/// A decision to send.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SendDecision {
    pub n: u32,
    pub id: i64,
    pub decision: Decision,
}

/// A report to hold or, without `hold`, to release.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SendHold {
    pub n: u32,
    pub id: i64,
    pub hold: bool,
}

/// A report whose message is to be hidden.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SendHide {
    pub n: u32,
    pub id: i64,
}

/// A sanction to lift.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SendLift {
    pub n: u32,
    /// The sanction's id.
    pub id: i64,
}

/// A login to look up or, with `confirm`, to appoint.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SendAppoint {
    pub n: u32,
    pub request: AppointRequest,
}

/// A moderator to remove.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SendRemoval {
    pub n: u32,
    pub handle: String,
}

/// The panel.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Desk {
    step: Step,
    pub queue: Queue,
    /// The held reports. They stay empty for a moderator.
    pub held: Pages<HeldSummary>,
    pub history: Pages<HistoryEntry>,
    pub team: Team,
    /// The appeals that wait. They stay empty for a moderator.
    pub appeals: Pages<AppealEntry>,
    /// The appeal to decide. It stays after going back to the appeals, so the
    /// focus finds its row.
    appealing: Option<Appealing>,
    pub questions: Questions,
    /// The entry whose sanction may be lifted. It stays after going back to
    /// the history, so the focus finds its row.
    lifting: Option<HistoryEntry>,
    /// The Fluent key of what went wrong with the last request, on the window
    /// it belongs to: a hold, a release, a hidden message, or one of another
    /// tab. A decision has its own, in its form.
    problem: Option<&'static str>,
    /// The report opened last. It stays after going back to the queue, so
    /// the focus finds its row.
    at: Option<i64>,
    /// Where that report was opened, so the way back goes there.
    origin: Origin,
    /// The held reports were just left for the queue, so the focus finds the
    /// button that opens them.
    left_held: bool,
    /// The window about hiding the message was just left for the report, so
    /// the focus finds its button, or the line that took the button's place.
    left_hide: bool,
    /// The number of a request for the report on the screen that nothing waits
    /// for: hiding its message may have worked without its answer, and the
    /// report says whether it did. Any later request makes it old.
    reloading: Option<u32>,
    report: Option<Opened>,
    form: Option<Form>,
    /// What was written about a report that then left the screen by no wish of
    /// the player, by the report's number. "Decide" on that report brings it
    /// back. It is only ever in memory.
    // Book ch. 8 (maps): the number is the key, so nothing written about one
    // report can show on another. A `BTreeMap` is the map that keeps its keys
    // in order.
    kept: BTreeMap<i64, Form>,
    /// The login of the account that wrote them.
    login: String,
    /// How the last thing went, until the page shows it in a notice.
    notice: Option<Outcome>,
    /// The number of the last request that is not for a list (a report, a
    /// decision, a hold, a hidden message, a lift, a change of the team, the
    /// end of an appeal or of the reports about a question), and whether its answer is still to
    /// come.
    asked: u32,
    waiting: bool,
}

impl Desk {
    pub fn step(&self) -> Step {
        self.step
    }

    pub fn is_open(&self) -> bool {
        self.step != Step::Closed
    }

    /// The number of the report on the screen, or of the last one.
    pub fn at(&self) -> Option<i64> {
        self.at
    }

    pub fn report(&self) -> Option<&Opened> {
        self.report.as_ref()
    }

    /// The list the report was opened from.
    pub fn origin(&self) -> Origin {
        self.origin
    }

    /// Whether the queue was reached by leaving the held reports.
    pub fn left_held(&self) -> bool {
        self.left_held
    }

    /// Whether the report was reached by leaving the window about hiding its
    /// message.
    pub fn left_hide(&self) -> bool {
        self.left_hide
    }

    pub fn form(&self) -> Option<&Form> {
        self.form.as_ref()
    }

    /// The entry whose sanction may be lifted.
    pub fn lifting(&self) -> Option<&HistoryEntry> {
        self.lifting.as_ref()
    }

    /// The Fluent key of what went wrong on this window. A decision keeps its
    /// own in the form.
    pub fn problem(&self) -> Option<&'static str> {
        self.problem
    }

    /// What to tell the player now, once.
    // Book ch. 6 (`Option::take`): the outcome goes to the caller and `None`
    // stays, so no notice is shown twice.
    pub fn take_notice(&mut self) -> Option<Outcome> {
        self.notice.take()
    }

    /// What a confirmation confirmed is on its way: a decision, a hold, a
    /// release, a hidden message, a lift, a change of the team, or the end of
    /// an appeal.
    pub fn sending(&self) -> bool {
        let confirming = matches!(
            self.step,
            Step::Hold
                | Step::Release
                | Step::Hide
                | Step::Lift
                | Step::Appoint
                | Step::Remove
                | Step::Appeal
        );
        self.form.as_ref().is_some_and(|form| form.sending) || (confirming && self.waiting)
    }

    /// The login is being looked up.
    pub fn finding(&self) -> bool {
        self.step == Step::Team && self.waiting
    }

    /// The decision to confirm.
    pub fn review_of(&self) -> Option<&Decision> {
        self.form.as_ref()?.review.as_ref()
    }

    fn next(&mut self) -> u32 {
        self.asked = self.asked.wrapping_add(1);
        self.waiting = true;
        self.reloading = None;
        self.asked
    }

    /// Whether `n` is the answer the panel waits for; it then no longer
    /// waits.
    fn is_awaited(&mut self, n: u32) -> bool {
        // Book ch. 4 (`std::mem::take`): reads the flag and leaves `false`.
        n == self.asked && std::mem::take(&mut self.waiting)
    }

    /// The account that plays is `login`. What another one wrote or opened is
    /// not for it to read, nor to send: the panel closes on it.
    pub fn signed_in(&mut self, login: &str) {
        if self.login != login {
            self.close();
            self.kept.clear();
            self.login = login.to_string();
        }
    }

    /// Whether something written waits for its report.
    pub fn keeps_a_draft(&self) -> bool {
        !self.kept.is_empty()
    }

    /// The messages that wait for their reports, each with the report's
    /// number. A lost session shows them, to be copied: the page has to be
    /// loaded again, and only its memory has them.
    // Book ch. 13 (iterators): the caller goes over the messages without a
    // copy of them; `'_` says that they are borrowed from the desk.
    pub fn kept_messages(&self) -> impl Iterator<Item = (i64, &str)> + '_ {
        let messages = self.kept.iter();
        let messages = messages.map(|(id, form)| (*id, form.message.trim()));
        messages.filter(|(_, message)| !message.is_empty())
    }

    /// The Fluent key of why the account can no longer moderate, which is
    /// `why`. With a message to save before the page loads again, it says so.
    pub fn ended_key(&self, why: ModError) -> &'static str {
        let to_save = self.kept_messages().next().is_some();
        match why {
            ModError::SignedOut if to_save => "mod-error-signed-out-draft",
            ModError::Terms if to_save => "mod-error-terms-draft",
            _ => why.key(),
        }
    }

    /// The form leaves the screen, and what is written in it waits for its
    /// report.
    fn keep_draft(&mut self) {
        let written = self.form.take().filter(Form::is_written);
        if let (Some(id), Some(form)) = (self.at, written) {
            self.kept.insert(id, form);
        }
    }

    /// Everything goes, but the numbers of the requests, the account and what
    /// it keeps for later.
    fn clear(&mut self) {
        self.queue.clear();
        self.held.clear();
        self.history.clear();
        self.team.clear();
        self.appeals.clear();
        self.questions.clear();
        self.appealing = None;
        self.lifting = None;
        self.problem = None;
        self.at = None;
        self.origin = Origin::Queue;
        self.left_held = false;
        self.left_hide = false;
        self.reloading = None;
        self.report = None;
        self.form = None;
        self.notice = None;
        self.waiting = false;
    }

    /// Opens the panel on the queue.
    pub fn open(&mut self) -> Page<Cursor> {
        self.clear();
        self.step = Step::Queue;
        self.queue.restart()
    }

    /// Closes the panel, whatever it shows.
    pub fn close(&mut self) {
        self.clear();
        self.step = Step::Closed;
    }

    /// Another tab of the account plays now, and this one shows nothing of the
    /// panel. What was written waits for its report, as after a lost session.
    pub fn taken_over(&mut self) {
        self.keep_draft();
        self.close();
    }

    fn end(&mut self, why: ModError) {
        self.keep_draft();
        self.clear();
        self.step = Step::Ended(why);
    }

    /// Opens `tab`, if `role` has it, and asks for its list again: it may
    /// have changed while another one was open. There are tabs only on the
    /// lists, so no written decision is ever lost here; a login that was typed
    /// stays.
    pub fn open_tab(&mut self, tab: Tab, role: Option<Role>) -> Option<Ask> {
        self.step.tab()?;
        // The held reports are under the queue's tab, which leads out of them.
        if self.step == tab.step() || !tabs(role).contains(&tab) {
            return None;
        }
        self.show(tab.step());
        // Book ch. 13 (`Option::map`): each list has a page of its own type,
        // and the variant's name is the function that wraps it.
        match tab {
            Tab::Queue => self.queue.poll().map(Ask::Queue),
            Tab::History => self.history.poll().map(Ask::History),
            Tab::Team => self.team.list.poll().map(Ask::Team),
            Tab::Appeals => self.appeals.poll().map(Ask::Appeals),
            Tab::Questions => self.questions.list.poll().map(Ask::Questions),
        }
    }

    /// Goes to `step`, without what went wrong on the last one. An answer
    /// still on its way no longer counts.
    fn show(&mut self, step: Step) {
        self.step = step;
        self.problem = None;
        self.waiting = false;
        self.left_hide = false;
    }

    /// "Cancel" and "Back": one step back. What was confirmed is waited for.
    /// From the report to its list, what was written about it goes. Returns
    /// the queue to ask for, when the held reports are left: it was not
    /// refreshed behind them.
    pub fn back(&mut self) -> Option<Ask> {
        if self.sending() {
            return None;
        }
        match self.step {
            Step::Closed
            | Step::Queue
            | Step::History
            | Step::Team
            | Step::Appeals
            | Step::Questions
            | Step::Ended(_) => {
                self.close();
            }
            Step::Held => {
                self.show_reports(Origin::Queue, None);
                self.at = None;
                self.left_held = true;
                return self.queue.poll().map(Ask::Queue);
            }
            Step::Report => self.show_reports(self.origin, None),
            Step::Hold | Step::Release => self.show(Step::Report),
            Step::Hide => self.leave_hide(),
            Step::Decide => self.step = Step::Report,
            Step::Confirm => self.step = Step::Decide,
            Step::Lift => self.show(Step::History),
            Step::Appoint => {
                self.team.found = None;
                self.show(Step::Team);
            }
            Step::Remove => self.show(Step::Team),
            Step::Appeal => self.show(Step::Appeals),
        }
        None
    }

    /// Escape: one step back too, but it stays on a report with something
    /// written. As with [`Desk::tap_outside`], a key pressed once too often
    /// must not throw that away.
    pub fn escape(&mut self) -> Option<Ask> {
        if self.step == Step::Report && self.has_draft() {
            return None;
        }
        self.back()
    }

    /// The close button. While a decision is written it is a step back, which
    /// keeps it, and so it is on every confirmation.
    pub fn dismiss(&mut self) {
        match self.step {
            Step::Decide
            | Step::Confirm
            | Step::Hold
            | Step::Release
            | Step::Hide
            | Step::Lift
            | Step::Appoint
            | Step::Remove
            | Step::Appeal => {
                self.back();
            }
            _ => self.close(),
        }
    }

    /// A tap beside the panel. It closes as the button does, but not over
    /// something written: a stray tap must not throw that away.
    pub fn tap_outside(&mut self) {
        let written = match self.step {
            Step::Team => !self.team.login().trim().is_empty(),
            _ => self.has_draft(),
        };
        if !written {
            self.dismiss();
        }
    }

    /// A decision is written that only its form shows.
    fn has_draft(&self) -> bool {
        self.form.as_ref().is_some_and(Form::is_written)
    }

    /// Leaves the report for the list `origin`.
    fn show_reports(&mut self, origin: Origin, notice: Option<Outcome>) {
        self.show(origin.step());
        self.reloading = None;
        self.report = None;
        self.form = None;
        self.notice = notice;
    }

    /// Where a report goes that changed lists: to the one it is in now, but
    /// one opened from an appeal always leads back to the appeals.
    fn list_after(&self, now_in: Origin) -> Origin {
        match self.origin {
            Origin::Appeals => Origin::Appeals,
            Origin::Queue | Origin::Held => now_in,
        }
    }

    /// Asks again for the list `origin`.
    fn restart(&mut self, origin: Origin) -> Ask {
        match origin {
            Origin::Queue => self.queue.restart().into(),
            Origin::Held => self.held.restart().into(),
            Origin::Appeals => self.appeals.restart().into(),
        }
    }

    /// "Refresh", or "Try again" where the queue should be.
    pub fn refresh(&mut self) -> Option<Page<Cursor>> {
        self.queue.refresh()
    }

    pub fn more(&mut self) -> Option<Page<Cursor>> {
        self.queue.more()
    }

    /// The minute is over. Only the queue is asked for again, and only while
    /// it or one of its reports is open. The held reports change by an
    /// owner's hand alone.
    pub fn poll(&mut self, page_hidden: bool) -> Option<Page<Cursor>> {
        let open = match self.step {
            Step::Queue => true,
            Step::Report
            | Step::Decide
            | Step::Confirm
            | Step::Hold
            | Step::Release
            | Step::Hide => self.origin == Origin::Queue,
            _ => false,
        };
        if should_poll(open, page_hidden) {
            self.queue.poll()
        } else {
            None
        }
    }

    /// The answer to a request for a page of the queue.
    pub fn page_came(
        &mut self,
        n: u32,
        answer: Result<Vec<ReportSummary>, ModError>,
    ) -> Option<Page<Cursor>> {
        self.list_came(|desk| &mut desk.queue, n, answer)
    }

    /// The answer to a request for a page of the held reports.
    pub fn held_came(
        &mut self,
        n: u32,
        answer: Result<Vec<HeldSummary>, ModError>,
    ) -> Option<Page<HeldAfter>> {
        self.list_came(|desk| &mut desk.held, n, answer)
    }

    /// The answer to a request for a page of the history.
    pub fn history_came(
        &mut self,
        n: u32,
        answer: Result<Vec<HistoryEntry>, ModError>,
    ) -> Option<Page<i64>> {
        self.list_came(|desk| &mut desk.history, n, answer)
    }

    /// The answer to a request for the moderators.
    pub fn team_came(
        &mut self,
        n: u32,
        answer: Result<Vec<ModeratorView>, ModError>,
    ) -> Option<Page<()>> {
        self.list_came(|desk| &mut desk.team.list, n, answer)
    }

    /// Gives a page to its list, which `list` finds in the desk. When it says
    /// that the account can no longer moderate, the whole panel ends.
    // Book ch. 13 (closures): the list cannot be borrowed for the whole
    // function, since `end` needs all of the desk; a closure that finds it
    // borrows it only where it is used.
    fn list_came<T: Row>(
        &mut self,
        list: impl Fn(&mut Desk) -> &mut Pages<T>,
        n: u32,
        answer: Result<Vec<T>, ModError>,
    ) -> Option<Page<T::After>> {
        match answer {
            Err(why) if why.ends_it() && list(self).is_waiting_for(n) => {
                self.end(why);
                None
            }
            answer => list(self).came(n, answer),
        }
    }

    /// Opens report `id` of the queue.
    pub fn open_report(&mut self, id: i64) -> AskReport {
        self.origin = Origin::Queue;
        self.ask_report(id)
    }

    /// Opens the held report `id`.
    pub fn open_held_report(&mut self, id: i64) -> AskReport {
        self.origin = Origin::Held;
        self.ask_report(id)
    }

    /// "Try again" on a report that did not come.
    pub fn reopen(&mut self) -> Option<AskReport> {
        let id = self.at.filter(|_| self.step == Step::Report)?;
        Some(self.ask_report(id))
    }

    fn ask_report(&mut self, id: i64) -> AskReport {
        self.show(Step::Report);
        self.at = Some(id);
        self.left_held = false;
        self.report = Some(Opened::Loading);
        self.form = None;
        AskReport { n: self.next(), id }
    }

    /// The answer to a request for a report. Returns the list to ask for
    /// again, when the report is no longer in it.
    pub fn report_came(&mut self, n: u32, answer: Result<ReportDetail, ModError>) -> Option<Ask> {
        if self.reloading == Some(n) {
            self.reloading = None;
            // The report on the screen stays when no newer one came.
            if matches!(&answer, Err(why) if !why.ends_it()) {
                return None;
            }
        } else if !self.is_awaited(n) {
            return None;
        }
        let id = self.at?;
        match answer {
            Ok(report) => {
                // Another owner released it meanwhile.
                let released = self.origin == Origin::Held && !report.held;
                self.report = Some(Opened::Ready(Box::new(report)));
                if released {
                    self.held.remove(id);
                    return Some(self.held.restart().into());
                }
            }
            Err(why) if why.ends_it() => self.end(why),
            Err(ModError::NotFound) if self.origin == Origin::Held => {
                self.held.remove(id);
                self.show_reports(Origin::Held, Some("mod-held-not-found".into()));
                return Some(self.held.restart().into());
            }
            // The appeal may wait on without its report.
            Err(ModError::NotFound) if self.origin == Origin::Appeals => {
                self.show_reports(Origin::Appeals, Some("mod-appeal-report-gone".into()));
                return Some(self.appeals.restart().into());
            }
            // Nothing to look at, and nothing to try again: the list says
            // why.
            Err(why @ (ModError::NoHoldKey | ModError::CannotOpen))
                if self.origin != Origin::Queue =>
            {
                self.show_reports(self.origin, None);
                self.problem = Some(why.key());
            }
            Err(why) => {
                self.report = Some(Opened::Failed(why));
                if why == ModError::NotFound {
                    self.queue.remove(id);
                    return Some(self.queue.restart().into());
                }
            }
        }
        None
    }

    /// "Decide": the form, with what was already written for this report.
    pub fn decide(&mut self, role: Role) {
        let Some(Opened::Ready(report)) = &self.report else {
            return;
        };
        if closed_reason(report).is_some() {
            return;
        }
        let gone = report.reported.is_none();
        if self.form.is_none() {
            // Book ch. 4 (ownership): `remove` moves the form out of the map,
            // so there is one of it, and leaving the report by "Back to the
            // queue" throws it away.
            let kept = self.kept.remove(&report.id);
            self.form = Some(match kept {
                Some(form) => form.resumed(role, gone),
                None => Form::new(role, gone),
            });
        }
        self.show(Step::Decide);
    }

    /// Changes the form with `edit`, unless it is being sent.
    // Book ch. 13 (closures): the caller says what to change, and the desk
    // whether it may change now.
    pub fn edit(&mut self, edit: impl FnOnce(&mut Form)) {
        if let Some(form) = self.form.as_mut().filter(|form| !form.sending) {
            edit(form);
        }
    }

    /// "Review decision": what is written becomes what is confirmed.
    pub fn review(&mut self) {
        let Some(form) = &mut self.form else {
            return;
        };
        if let Ok(decision) = form.draft() {
            form.review = Some(decision);
            form.error = None;
            self.step = Step::Confirm;
        }
    }

    /// "Confirm": the decision to send, once. A second press finds it on its
    /// way.
    pub fn confirm(&mut self) -> Option<SendDecision> {
        if self.step != Step::Confirm {
            return None;
        }
        let id = self.at?;
        let form = self.form.as_mut().filter(|form| !form.sending)?;
        let decision = form.review.clone()?;
        form.sending = true;
        Some(SendDecision {
            n: self.next(),
            id,
            decision,
        })
    }

    /// The answer to a decision. Returns the list to ask for again: the
    /// report left the queue, or has another status among the held ones.
    pub fn decided(&mut self, n: u32, answer: Result<(), ModError>) -> Option<Ask> {
        if !self.is_awaited(n) {
            return None;
        }
        let form = self.form.as_mut()?;
        form.sending = false;
        match after(answer, form.unsure) {
            After::Queue(notice) => {
                let status = match form.review {
                    Some(Decision::Dismiss) => ReportStatus::Dismissed,
                    _ => ReportStatus::Acted,
                };
                // The report may come back: held, and then released.
                if answer.is_err() {
                    self.keep_draft();
                }
                let id = self.at?;
                if self.origin == Origin::Held {
                    match answer {
                        // It stays held: only its status is another.
                        Ok(()) => self.held.change(id, |row| {
                            row.status = status;
                            // Not known until the refresh: a decision starts
                            // a new period, but one that no report is left
                            // for when the reporter's account is gone.
                            // `false` claims nothing (`release_warning`).
                            row.release_deletes = false;
                        }),
                        Err(ModError::NotFound) => self.held.remove(id),
                        Err(_) => {}
                    }
                    self.show_reports(Origin::Held, Some(held::decided_key(notice).into()));
                    return Some(self.held.restart().into());
                }
                // One that waits for an owner is still open; the refresh
                // brings it back.
                self.queue.remove(id);
                // The queue's texts speak of the queue, and over the appeals
                // those of the held reports, which only say "the list", fit.
                let notice = match self.origin {
                    Origin::Appeals => held::decided_key(notice),
                    _ => notice,
                };
                self.show_reports(self.origin, Some(notice.into()));
                Some(self.restart(self.origin))
            }
            After::Form(error) => {
                form.unsure |= matches!(answer, Err(ModError::Offline | ModError::Broken));
                form.error = Some(error);
                if answer == Err(ModError::AccountGone) {
                    form.gone = true;
                    form.action = None;
                    // The report on the screen still has the name.
                    if let Some(Opened::Ready(report)) = &mut self.report {
                        report.reported = None;
                    }
                }
                self.step = Step::Decide;
                None
            }
            After::End(why) => {
                self.end(why);
                None
            }
        }
    }

    // ---- The held reports ----

    /// "Held reports" beside the queue. Only an owner has them.
    pub fn open_held(&mut self, role: Option<Role>) -> Option<Page<HeldAfter>> {
        if self.step != Step::Queue || role != Some(Role::Owner) {
            return None;
        }
        self.show_reports(Origin::Held, None);
        self.at = None;
        self.left_held = false;
        self.held.poll()
    }

    /// "Try again" where the held reports are, or should be.
    pub fn refresh_held(&mut self) -> Option<Page<HeldAfter>> {
        self.held.refresh()
    }

    pub fn more_held(&mut self) -> Option<Page<HeldAfter>> {
        self.held.more()
    }

    /// "Hold" on a report, or "Release" on a held one. Only for an owner.
    pub fn ask_hold(&mut self, role: Option<Role>) {
        let Some(Opened::Ready(report)) = &self.report else {
            return;
        };
        if self.step == Step::Report && role == Some(Role::Owner) {
            self.show(if report.held {
                Step::Release
            } else {
                Step::Hold
            });
        }
    }

    // ---- The reported message ----

    /// "Hide message" beside the marked line.
    pub fn ask_hide(&mut self, role: Option<Role>) {
        let Some(Opened::Ready(report)) = &self.report else {
            return;
        };
        if self.step == Step::Report && hide::may_hide(report, role) {
            self.show(Step::Hide);
        }
    }

    /// "Hide message" on its confirmation: what to send, once.
    pub fn hide(&mut self) -> Option<SendHide> {
        if self.step != Step::Hide || self.waiting {
            return None;
        }
        let id = self.at?;
        self.problem = None;
        Some(SendHide { n: self.next(), id })
    }

    /// The answer to it. The report stays where it is, with what is written
    /// about it: hiding a message decides nothing. Without an answer the
    /// message may be hidden all the same, so the report is asked for again,
    /// behind the window.
    pub fn message_hidden(
        &mut self,
        n: u32,
        answer: Result<MessageState, ModError>,
    ) -> Option<Ask> {
        if !self.is_awaited(n) {
            return None;
        }
        match answer {
            Ok(state) => {
                if let Some(Opened::Ready(report)) = &mut self.report {
                    report.message = Some(state);
                }
                self.leave_hide();
                None
            }
            Err(why) if why.ends_it() => {
                self.end(why);
                None
            }
            Err(why) => {
                self.problem = Some(hide::hide_error(why));
                if !why.may_pass() {
                    return None;
                }
                let id = self.at?;
                // Not `next`: nothing on the screen waits for this one.
                self.asked = self.asked.wrapping_add(1);
                self.reloading = Some(self.asked);
                Some(AskReport { n: self.asked, id }.into())
            }
        }
    }

    /// From the window about hiding the message back to its report.
    fn leave_hide(&mut self) {
        self.show(Step::Report);
        self.left_hide = true;
    }

    /// What the confirmation of a release has to say about this report beyond
    /// the general rule, as a Fluent key.
    pub fn release_warning(&self) -> Option<&'static str> {
        // A decision without its answer may have started a new period.
        if self.form.as_ref().is_some_and(|form| form.unsure) {
            return None;
        }
        let Some(Opened::Ready(report)) = &self.report else {
            return None;
        };
        let row = self.held.rows().iter().find(|row| row.id == report.id);
        held::release_warning(row, report.status)
    }

    /// "Hold" or "Release" on its confirmation: what to send, once.
    pub fn hold(&mut self) -> Option<SendHold> {
        let hold = match self.step {
            Step::Hold => true,
            Step::Release => false,
            _ => return None,
        };
        let id = self.at.filter(|_| !self.waiting)?;
        Some(SendHold {
            n: self.next(),
            id,
            hold,
        })
    }

    /// The answer to a hold or a release. Returns what to ask for again: also
    /// a failure may have changed something.
    pub fn held_changed(&mut self, n: u32, answer: Result<(), ModError>) -> Option<Ask> {
        if !self.is_awaited(n) {
            return None;
        }
        let id = self.at?;
        match (self.step, answer) {
            (_, Err(why)) if why.ends_it() => {
                self.end(why);
                None
            }
            (Step::Hold, answer) => Some(self.hold_came(id, answer)),
            (_, answer) => Some(self.release_came(id, answer)),
        }
    }

    fn hold_came(&mut self, id: i64, answer: Result<(), ModError>) -> Ask {
        let list = self.list_after(Origin::Queue);
        let notice = match answer {
            Ok(()) => Outcome::of_report("mod-held-done", id),
            Err(why @ ModError::NotFound) => why.key().into(),
            // It is shown again as what it is: held.
            Err(why @ ModError::AlreadyHeld) => {
                self.keep_draft();
                let ask = self.ask_report(id);
                self.problem = Some(why.key());
                return ask.into();
            }
            Err(why) => {
                self.show(Step::Report);
                self.problem = Some(held::hold_error(why));
                return self.restart(list);
            }
        };
        // What was written waits for the report among the held ones.
        self.keep_draft();
        self.queue.remove(id);
        self.show_reports(list, Some(notice));
        self.restart(list)
    }

    fn release_came(&mut self, id: i64, answer: Result<(), ModError>) -> Ask {
        let list = self.list_after(Origin::Held);
        let notice = match answer {
            Ok(()) => Outcome::of_report("mod-released-done", id),
            // There is nothing left to release.
            Err(why @ (ModError::NotHeld | ModError::NotFound)) => held::release_error(why).into(),
            Err(why) => {
                self.show(Step::Report);
                self.problem = Some(held::release_error(why));
                return self.restart(list);
            }
        };
        // What was written waits for the report in the queue.
        self.keep_draft();
        self.held.remove(id);
        self.show_reports(list, Some(notice));
        self.restart(list)
    }

    // ---- The history ----

    /// "Refresh" where the history is, or should be.
    pub fn refresh_history(&mut self) -> Option<Page<i64>> {
        self.history.refresh()
    }

    pub fn more_history(&mut self) -> Option<Page<i64>> {
        self.history.more()
    }

    /// "Lift" on the entry `id`: its confirmation. The sanction may have ended
    /// since its button was drawn; that is said, and the history is asked for
    /// again.
    pub fn ask_lift(&mut self, id: i64, now: u64) -> Option<Page<i64>> {
        // Book ch. 4 (ownership): the desk keeps a copy, so a refresh behind
        // the confirmation does not change what it is about.
        let mut rows = self.history.rows().iter();
        let entry = rows.find(|entry| entry.id == id).cloned()?;
        if history::may_lift(&entry, now) {
            self.lifting = Some(entry);
            self.show(Step::Lift);
            return None;
        }
        self.notice = Some(ModError::NotActive.key().into());
        Some(self.history.restart())
    }

    /// "Lift" on the confirmation: the sanction to lift, once.
    pub fn lift(&mut self) -> Option<SendLift> {
        if self.step != Step::Lift || self.waiting {
            return None;
        }
        let id = self.lifting.as_ref()?.sanction.as_ref()?.id;
        self.problem = None;
        Some(SendLift { n: self.next(), id })
    }

    /// The answer to a lift. The history is asked for again whatever it was:
    /// also a failure may have changed it.
    pub fn lifted(&mut self, n: u32, answer: Result<(), ModError>) -> Option<Page<i64>> {
        if !self.is_awaited(n) {
            return None;
        }
        let notice = match answer {
            Ok(()) => "mod-lifted",
            Err(why) if why.ends_it() => {
                self.end(why);
                return None;
            }
            // There is nothing left to try here.
            Err(
                why @ (ModError::NotActive
                | ModError::NotFound
                | ModError::NotYours
                | ModError::OwnAccount),
            ) => history::lift_error(why),
            // The confirmation stays, to try again.
            Err(why) => {
                self.problem = Some(history::lift_error(why));
                return Some(self.history.restart());
            }
        };
        self.lifting = None;
        self.show(Step::History);
        self.notice = Some(notice.into());
        Some(self.history.restart())
    }

    // ---- The team ----

    /// "Refresh" where the moderators are, or should be.
    pub fn refresh_team(&mut self) -> Option<Page<()>> {
        self.team.list.refresh()
    }

    /// Changes the login. Whom an earlier one named, and why it was refused,
    /// says nothing about this one: both go, also when that answer is still
    /// on its way.
    pub fn type_login(&mut self, login: String) {
        if self.sending() || login == self.team.login() {
            return;
        }
        self.team.request.login = login;
        self.team.found = None;
        self.show(Step::Team);
    }

    /// "Find": the login to look up, once. Nothing is stored by it.
    pub fn find(&mut self) -> Option<SendAppoint> {
        if self.step != Step::Team || self.waiting {
            return None;
        }
        if self.team.login().trim().is_empty() {
            self.problem = Some("mod-team-needs-login");
            return None;
        }
        self.problem = None;
        self.team.leaving = None;
        Some(SendAppoint {
            n: self.next(),
            request: self.team.request.clone(),
        })
    }

    /// "Add": the same login again, now to appoint, once.
    pub fn add(&mut self) -> Option<SendAppoint> {
        if self.step != Step::Appoint || self.waiting {
            return None;
        }
        Some(SendAppoint {
            n: self.next(),
            request: AppointRequest {
                confirm: true,
                ..self.team.request.clone()
            },
        })
    }

    /// The answer to "Find" or "Add". Returns the list to ask for again, when
    /// it changed or may have.
    pub fn appointed(&mut self, n: u32, answer: Result<Appointment, ModError>) -> Option<Page<()>> {
        if !self.is_awaited(n) {
            return None;
        }
        let adding = self.step == Step::Appoint;
        let why = match answer {
            // The server looks the login up again for "Add", so the name is
            // the one of this answer: the preview's may be another account's.
            Ok(Appointment { name, stored: true }) => {
                self.team.request.login.clear();
                self.team.found = None;
                self.show(Step::Team);
                self.notice = Some(Outcome {
                    name: Some(name),
                    ..Outcome::from("mod-team-added")
                });
                return Some(self.team.list.restart());
            }
            Ok(Appointment { name, .. }) if !adding => {
                self.team.found = Some(name);
                self.show(Step::Appoint);
                return None;
            }
            // "Add" was answered as a preview: not what was asked.
            Ok(_) => ModError::Broken,
            Err(why) if why.ends_it() => {
                self.end(why);
                return None;
            }
            Err(why) => why,
        };
        self.team.found = None;
        self.show(Step::Team);
        // The login stays, so "Find" can tell whether it was stored.
        self.problem = Some(if adding {
            team::add_error(why)
        } else {
            team::find_error(why)
        });
        adding.then(|| self.team.list.restart())
    }

    /// "Remove" beside a moderator.
    pub fn ask_removal(&mut self, handle: &str) {
        let mut rows = self.team.list.rows().iter();
        if let Some(leaving) = rows.find(|row| row.handle == handle).cloned() {
            self.team.leaving = Some(leaving);
            self.show(Step::Remove);
        }
    }

    /// "Remove" on the confirmation: whom to remove, once.
    pub fn remove(&mut self) -> Option<SendRemoval> {
        if self.step != Step::Remove || self.waiting {
            return None;
        }
        let handle = self.team.leaving.as_ref()?.handle.clone();
        self.problem = None;
        Some(SendRemoval {
            n: self.next(),
            handle,
        })
    }

    /// The answer to a removal. The list is asked for again whatever it was.
    pub fn removed(&mut self, n: u32, answer: Result<(), ModError>) -> Option<Page<()>> {
        if !self.is_awaited(n) {
            return None;
        }
        let notice = match answer {
            Ok(()) => Outcome {
                name: self.team.leaving.as_ref().map(|row| row.name.clone()),
                ..Outcome::from("mod-team-removed")
            },
            Err(why) if why.ends_it() => {
                self.end(why);
                return None;
            }
            // Removed before, maybe by an earlier try without an answer.
            Err(ModError::NotFound) => team::remove_error(ModError::NotFound).into(),
            Err(why) => {
                self.problem = Some(team::remove_error(why));
                return Some(self.team.list.restart());
            }
        };
        if let Some(gone) = self.team.leaving.take() {
            self.team.list.remove(gone.handle);
        }
        self.show(Step::Team);
        self.notice = Some(notice);
        Some(self.team.list.restart())
    }
}

/// The Fluent key of why there is nothing to decide about `report`, or `None`
/// for an open one, held or not.
pub fn closed_reason(report: &ReportDetail) -> Option<&'static str> {
    (report.status != ReportStatus::Open).then_some("mod-report-closed")
}

// ---- The texts ----

/// A player the panel speaks of.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Person {
    Named(String),
    /// An account that has not chosen a name.
    Unnamed,
    /// The account was deleted.
    Gone,
}

impl Person {
    pub fn of(report: &ReportDetail) -> Person {
        Person::named(report.reported.as_ref().map(|player| player.name.as_str()))
    }

    /// `None` is a deleted account, and an empty name one without a name.
    pub fn named(name: Option<&str>) -> Person {
        match name {
            None => Person::Gone,
            Some(name) if name.trim().is_empty() => Person::Unnamed,
            Some(name) => Person::Named(name.to_string()),
        }
    }

    pub fn text(&self, lang: Lang) -> String {
        match self {
            Person::Named(name) => name.clone(),
            Person::Unnamed => t(lang, "account-no-name"),
            Person::Gone => t(lang, "mod-deleted-account"),
        }
    }
}

/// The decision in one sentence, for the confirmation: "Ban Ana for 7 days."
pub fn confirm_text(lang: Lang, decision: &Decision, person: &Person) -> String {
    let name = person.text(lang);
    match decision {
        Decision::Dismiss if *person == Person::Gone => t(lang, "mod-confirm-dismiss-gone"),
        Decision::Dismiss => t_text(lang, "mod-confirm-dismiss", &[("name", &name)]),
        Decision::ResetName { .. } => t_text(lang, "mod-confirm-reset", &[("name", &name)]),
        Decision::Sanction { kind, length, .. } => {
            let key = match kind {
                SanctionKind::ChatMute => "mod-confirm-mute",
                SanctionKind::Ban => "mod-confirm-ban",
            };
            let length = t(lang, length_key(*length));
            t_text(lang, key, &[("name", &name), ("length", &length)])
        }
    }
}

/// The panel's text `key`, which holds the date and hour of `at`.
pub fn date_text(
    lang: Lang,
    key: &str,
    at: u64,
    now: u64,
    clock: impl Fn(u64) -> LocalTime,
) -> String {
    // The minute it happened in: `date_line_by` rounds an end up.
    date_line_by(t_args, lang, key, at / 60 * 60, now, clock)
}

/// The day and hour of `at`: "Dec 20 · 18:42".
// Book ch. 13 (closures as arguments): `clock` is the browser's in the game
// and a made-up one in the tests.
pub fn when_text(lang: Lang, at: u64, now: u64, clock: impl Fn(u64) -> LocalTime) -> String {
    date_text(lang, "mod-date-time", at, now, clock)
}

/// The days a sanction lasted: "Dec 20–Dec 27", or one day for a short one.
/// It never breaks at the end of a line.
pub fn period_text(
    lang: Lang,
    starts_at: u64,
    ends_at: u64,
    now: u64,
    clock: impl Fn(u64) -> LocalTime,
) -> String {
    // Book ch. 4 (references): `&clock` lends the closure, so it can be
    // called for the two days.
    let first = day_text(lang, starts_at, now, &clock);
    let last = day_text(lang, ends_at, now, &clock);
    if first == last {
        first
    } else {
        // U+2060 (word joiner) on both sides of the dash and U+00A0 (no-break
        // space) inside the days: the text goes into a longer line, which may
        // only break around the whole period.
        format!("{first}\u{2060}–\u{2060}{last}").replace(' ', "\u{a0}")
    }
}

/// "3 of their reports dismissed in 30 days".
pub fn dismissed_text(lang: Lang, count: u32) -> String {
    t_with(
        lang,
        "mod-reporter-dismissed",
        &[
            ("count", i64::from(count)),
            ("days", i64::from(DISMISSED_REPORT_DAYS)),
        ],
    )
}

/// "Account created 12 days ago".
pub fn age_text(lang: Lang, days: u32) -> String {
    t_with(lang, "mod-account-age", &[("days", i64::from(days))])
}

#[cfg(test)]
pub mod tests {
    use lambdaria_shared::moderation::{ModAction, ReportPlace, ReportedPlayer, SanctionView};

    use super::*;
    use crate::chat_wait::tests::clock_from;

    const BOTH: [Lang; 2] = [Lang::Pt, Lang::En];

    fn row(id: i64) -> ReportSummary {
        ReportSummary {
            id,
            category: Some(ReportCategory::Spam),
            reported_at: 0,
            place: ReportPlace::Other,
        }
    }

    fn rows(ids: std::ops::RangeInclusive<i64>) -> Vec<ReportSummary> {
        ids.map(row).collect()
    }

    fn ids(queue: &Queue) -> Vec<i64> {
        queue.rows().iter().map(|row| row.id).collect()
    }

    /// An open report about Ana.
    pub fn report(id: i64) -> ReportDetail {
        ReportDetail {
            id,
            category: Some(ReportCategory::Harassment),
            reported_at: 0,
            place: ReportPlace::Other,
            details: None,
            status: ReportStatus::Open,
            held: false,
            message: None,
            context: Vec::new(),
            reported: Some(ReportedPlayer {
                name: "Ana".to_string(),
                account_days: 12,
                sanctions: Vec::new(),
            }),
            held_name: None,
            reporter_name: "Caio".to_string(),
            reporter_dismissed: 0,
        }
    }

    /// A panel with reports 1 to 3 in the queue.
    fn with_queue() -> Desk {
        let mut desk = Desk::default();
        let page = desk.open();
        assert_eq!(desk.page_came(page.n, Ok(rows(1..=3))), None);
        desk
    }

    /// Whether `ask` is for the queue from its start.
    fn restarts_queue(ask: Option<Ask>) -> bool {
        matches!(ask, Some(Ask::Queue(page)) if page.after.is_none())
    }

    /// The same for the held reports.
    fn restarts_held(ask: Option<Ask>) -> bool {
        matches!(ask, Some(Ask::Held(page)) if page.after.is_none())
    }

    /// A panel about to confirm a ban of 7 days for report 2.
    fn to_confirm() -> Desk {
        let mut desk = with_queue();
        let ask = desk.open_report(2);
        desk.report_came(ask.n, Ok(report(2)));
        desk.decide(Role::Moderator);
        desk.edit(|form| {
            form.choose(Action::Ban);
            form.choose_length(SanctionLength::Days7);
            form.rule = Some(ReportCategory::Harassment);
            form.message = "Read the rules.".to_string();
        });
        desk.review();
        assert_eq!(desk.step(), Step::Confirm);
        desk
    }

    fn ban_7_days() -> Decision {
        Decision::Sanction {
            kind: SanctionKind::Ban,
            length: SanctionLength::Days7,
            rule: ReportCategory::Harassment,
            message: ModMessage::parse("Read the rules.").unwrap(),
        }
    }

    // ---- The queue ----

    #[test]
    fn the_queue_tells_loading_empty_and_failed_apart() {
        let mut desk = Desk::default();
        let page = desk.open();
        assert_eq!(desk.queue.shown(), Shown::Loading);
        desk.page_came(page.n, Err(ModError::Offline));
        assert_eq!(desk.queue.shown(), Shown::Failed);
        assert!(!desk.queue.stale(), "nothing shown that could be old");
        // "Try again".
        let page = desk.refresh().unwrap();
        assert_eq!(desk.queue.shown(), Shown::Loading);
        desk.page_came(page.n, Ok(Vec::new()));
        assert_eq!(desk.queue.shown(), Shown::Empty);
        // A refresh that fails keeps what is shown, and says it may be old.
        let page = desk.poll(false).unwrap();
        assert_eq!(desk.queue.shown(), Shown::Empty, "no flicker");
        desk.page_came(page.n, Err(ModError::Broken));
        assert_eq!(desk.queue.shown(), Shown::Empty);
        assert!(desk.queue.stale());
        let page = desk.poll(false).unwrap();
        desk.page_came(page.n, Ok(rows(1..=1)));
        assert_eq!(desk.queue.shown(), Shown::Rows);
        assert!(!desk.queue.stale());
    }

    #[test]
    fn more_is_offered_only_after_a_full_page() {
        for (count, more) in [(0, false), (29, false), (30, true)] {
            let mut desk = Desk::default();
            let page = desk.open();
            desk.page_came(page.n, Ok(rows(1..=count)));
            assert_eq!(desk.queue.has_more(), more, "{count}");
            assert_eq!(desk.more().is_some(), more, "{count}");
        }
    }

    #[test]
    fn the_next_page_starts_after_the_last_report() {
        let mut desk = Desk::default();
        let page = desk.open();
        assert_eq!(page.url("http://h"), "http://h/mod/reports?state=open");
        desk.page_came(page.n, Ok(rows(1..=30)));
        let page = desk.more().unwrap();
        let url = "http://h/mod/reports?state=open&after=30&after_child=false";
        assert_eq!(page.url("http://h"), url);
        desk.page_came(page.n, Ok(rows(31..=31)));
        assert_eq!(desk.queue.rows().len(), 31);
        assert!(!desk.queue.has_more());

        let urgent = ReportSummary {
            category: Some(ReportCategory::ChildSafety),
            ..row(9)
        };
        let page = Page {
            n: 1,
            after: Some(Cursor::of(&urgent)),
        };
        assert!(page.url("").ends_with("after=9&after_child=true"));
    }

    /// Two pages are shown: a refresh asks for both, changes the rows only
    /// at the end, and has no report twice.
    #[test]
    fn refresh_keeps_the_pages_that_were_loaded() {
        let mut desk = Desk::default();
        let page = desk.open();
        desk.page_came(page.n, Ok(rows(1..=30)));
        let page = desk.more().unwrap();
        desk.page_came(page.n, Ok(rows(31..=60)));

        // Reports 1 and 2 were decided elsewhere.
        let page = desk.refresh().unwrap();
        assert_eq!(page.after, None);
        let second = desk.page_came(page.n, Ok(rows(3..=32))).unwrap();
        assert_eq!(second.after, Some(Cursor::of(&row(32))));
        assert_eq!(desk.queue.rows().len(), 60, "not in the middle");
        // Report 32 again: it counts once, so one is missing for the 60 and
        // a third page brings it.
        let third = desk.page_came(second.n, Ok(rows(32..=61))).unwrap();
        assert_eq!(third.after, Some(Cursor::of(&row(61))));
        assert_eq!(desk.page_came(third.n, Ok(rows(62..=91))), None);
        assert_eq!(ids(&desk.queue), Vec::from_iter(3..=91));
        assert!(desk.queue.has_more());
        assert!(!desk.queue.refreshing());

        // The second page fails: the rows stay.
        let page = desk.refresh().unwrap();
        let second = desk.page_came(page.n, Ok(rows(3..=32))).unwrap();
        desk.page_came(second.n, Err(ModError::Offline));
        assert_eq!(ids(&desk.queue), Vec::from_iter(3..=91));
        assert!(desk.queue.stale() && !desk.queue.refreshing());
    }

    /// A server that sends the same full page for ever is asked twice.
    #[test]
    fn refresh_stops_when_a_page_has_nothing_new() {
        let mut desk = Desk::default();
        let page = desk.open();
        desk.page_came(page.n, Ok(rows(1..=30)));
        let page = desk.more().unwrap();
        desk.page_came(page.n, Ok(rows(31..=60)));
        let first = desk.refresh().unwrap();
        let second = desk.page_came(first.n, Ok(rows(1..=30))).unwrap();
        assert_eq!(desk.page_came(second.n, Ok(rows(1..=30))), None);
    }

    #[test]
    fn a_late_answer_is_ignored() {
        let mut desk = to_confirm();
        let old = desk.poll(false).unwrap();
        let sent = desk.confirm().unwrap();
        let Some(Ask::Queue(new)) = desk.decided(sent.n, Ok(())) else {
            panic!("the queue is asked for again");
        };
        // The older request still has the report just decided.
        assert_eq!(desk.page_came(old.n, Ok(rows(1..=3))), None);
        assert_eq!(ids(&desk.queue), [1, 3]);
        assert_eq!(desk.page_came(new.n, Ok(vec![row(3)])), None);
        assert_eq!(ids(&desk.queue), [3]);

        // The same with the panel closed and opened, for a page...
        let old = desk.poll(false).unwrap();
        desk.close();
        let new = desk.open();
        assert_ne!(old.n, new.n);
        desk.page_came(old.n, Err(ModError::NoRole));
        assert_eq!(desk.step(), Step::Queue);
        assert_eq!(desk.queue.shown(), Shown::Loading);
        // ...and for a report.
        let first = desk.open_report(1);
        desk.back();
        let second = desk.open_report(2);
        desk.report_came(first.n, Ok(report(1)));
        assert_eq!(desk.report(), Some(&Opened::Loading));
        desk.report_came(second.n, Ok(report(2)));
        assert_eq!(desk.report(), Some(&Opened::Ready(Box::new(report(2)))));
        desk.report_came(second.n, Err(ModError::Offline));
        assert_eq!(
            desk.report(),
            Some(&Opened::Ready(Box::new(report(2)))),
            "once"
        );
    }

    #[test]
    fn requests_never_overlap() {
        let mut desk = Desk::default();
        let page = desk.open();
        assert_eq!(desk.poll(false), None);
        desk.page_came(page.n, Ok(rows(1..=30)));
        // A press while the refresh of the minute is out waits for its turn.
        let polled = desk.poll(false).unwrap();
        assert!(!desk.queue.refreshing(), "nobody pressed it");
        assert_eq!(desk.more(), None);
        assert!(desk.queue.loading_more());
        let more = desk.page_came(polled.n, Ok(rows(1..=30))).unwrap();
        assert_eq!(more.after, Some(Cursor::of(&row(30))));
        assert_eq!(desk.refresh(), None);
        assert!(desk.queue.refreshing());
        let refresh = desk.page_came(more.n, Ok(rows(31..=31))).unwrap();
        assert_eq!(refresh.after, None);
        assert!(!desk.queue.loading_more());
    }

    #[test]
    fn polls_only_while_open_and_visible() {
        for (open, hidden, asks) in [
            (true, false, true),
            (true, true, false),
            (false, false, false),
            (false, true, false),
        ] {
            assert_eq!(should_poll(open, hidden), asks, "{open} {hidden}");
        }
        let mut desk = with_queue();
        assert_eq!(desk.poll(true), None);
        assert!(desk.poll(false).is_some());
        desk.close();
        assert_eq!(desk.poll(false), None);
        // Nor for an account that lost its role.
        let page = desk.open();
        desk.page_came(page.n, Err(ModError::NoRole));
        assert_eq!(desk.poll(false), None);
    }

    // ---- The decision ----

    #[test]
    fn form_offers_only_allowed_lengths() {
        for role in [Role::Moderator, Role::Owner] {
            let mut form = Form::new(role, false);
            assert!(form.lengths().is_empty());
            for action in [Action::Dismiss, Action::ResetName] {
                form.choose(action);
                assert!(form.lengths().is_empty(), "{action:?}");
            }
            for (action, kind) in [
                (Action::Mute, SanctionKind::ChatMute),
                (Action::Ban, SanctionKind::Ban),
            ] {
                form.choose(action);
                assert_eq!(form.lengths(), lengths(kind, role), "{role:?} {action:?}");
            }
            // The form is on a ban now: a year only for an owner, an hour
            // for nobody.
            form.choose_length(SanctionLength::Hour1);
            assert_eq!(form.length(), None);
            form.choose_length(SanctionLength::Year1);
            assert_eq!(form.length().is_some(), role == Role::Owner);
        }
    }

    #[test]
    fn another_action_drops_a_length_it_does_not_offer() {
        let mut form = Form::new(Role::Moderator, false);
        form.choose(Action::Ban);
        form.choose_length(SanctionLength::Days7);
        form.choose(Action::Mute);
        assert_eq!(form.length(), Some(SanctionLength::Days7), "both have it");
        form.choose(Action::Ban);
        form.choose_length(SanctionLength::Days30);
        form.choose(Action::Mute);
        assert_eq!(form.length(), None);
    }

    #[test]
    fn a_sanction_needs_everything_and_a_dismissal_nothing() {
        let mut form = Form::new(Role::Moderator, false);
        assert_eq!(form.missing(), Some("mod-needs-action"));
        form.choose(Action::Mute);
        assert_eq!(form.missing(), Some("mod-needs-length"));
        form.choose_length(SanctionLength::Hour1);
        assert_eq!(form.missing(), Some("mod-needs-rule"));
        form.rule = Some(ReportCategory::Spam);
        for blank in ["", " ", "\n"] {
            form.message = blank.to_string();
            assert_eq!(form.missing(), Some("mod-needs-message"), "{blank:?}");
        }
        // Letters, not bytes nor UTF-16 units: an emoji is one.
        form.message = "🦀".repeat(MAX_MOD_MESSAGE_CHARS);
        assert_eq!(form.missing(), None);
        assert_eq!(counter(form.count()), "300/300");
        form.message.push('a');
        assert_eq!(form.missing(), Some("mod-message-too-long"));
        assert_eq!(counter(form.count()), "301/300");
        form.choose(Action::Dismiss);
        assert_eq!(form.draft(), Ok(Decision::Dismiss));
    }

    /// A reset needs the message to the player, and nothing else.
    #[test]
    fn a_reset_needs_only_a_message() {
        let mut form = Form::new(Role::Moderator, false);
        assert!(!form.needs_message(), "nothing is chosen yet");
        form.choose(Action::ResetName);
        assert!(form.needs_message() && !form.is_sanction());
        assert_eq!(form.missing(), Some("mod-needs-message"));
        form.message = "a".repeat(MAX_MOD_MESSAGE_CHARS + 1);
        assert_eq!(form.missing(), Some("mod-message-too-long"));
        form.message = "  Pick a kinder name. ".to_string();
        let message = ModMessage::parse("Pick a kinder name.").unwrap();
        assert_eq!(form.draft(), Ok(Decision::ResetName { message }));

        // The message stays with the action that comes after.
        form.choose(Action::Ban);
        assert!(form.needs_message() && form.is_sanction());
        assert_eq!(form.missing(), Some("mod-needs-length"));
        form.choose(Action::Dismiss);
        assert!(!form.needs_message());
        form.choose(Action::ResetName);
        assert_eq!(form.missing(), None);
    }

    /// The account is deleted while its reset is confirmed: only a dismissal
    /// is left, and the reset cannot be sent again.
    #[test]
    fn a_reset_of_a_deleted_account_is_not_chosen_any_more() {
        let mut desk = to_confirm();
        desk.back();
        desk.edit(|form| form.choose(Action::ResetName));
        desk.review();
        let sent = desk.confirm().unwrap();
        assert!(matches!(sent.decision, Decision::ResetName { .. }));
        assert_eq!(desk.decided(sent.n, Err(ModError::AccountGone)), None);
        let form = desk.form().unwrap();
        assert_eq!(
            (form.action(), form.actions()),
            (None, &[Action::Dismiss][..])
        );
        assert_eq!(form.missing(), Some("mod-needs-action"));
    }

    #[test]
    fn a_deleted_account_can_only_be_dismissed() {
        let mut desk = with_queue();
        let ask = desk.open_report(2);
        let gone = ReportDetail {
            reported: None,
            ..report(2)
        };
        desk.report_came(ask.n, Ok(gone));
        desk.decide(Role::Owner);
        assert_eq!(desk.form().unwrap().actions(), [Action::Dismiss]);

        // Deleted while the decision was written.
        let mut desk = to_confirm();
        let sent = desk.confirm().unwrap();
        assert_eq!(desk.decided(sent.n, Err(ModError::AccountGone)), None);
        let form = desk.form().unwrap();
        assert_eq!(form.actions(), [Action::Dismiss]);
        assert_eq!(form.error, Some("mod-account-gone"));
        assert_eq!(form.missing(), Some("mod-needs-action"));

        // The name is gone from the report and from the confirmation.
        desk.edit(|form| form.choose(Action::Dismiss));
        desk.review();
        let Some(Opened::Ready(report)) = desk.report() else {
            panic!("the report stays open");
        };
        let person = Person::of(report);
        assert_eq!(person, Person::Gone);
        let decision = desk.review_of().unwrap();
        for (lang, text) in [
            (Lang::Pt, "Arquivar a denúncia sobre uma conta excluída."),
            (Lang::En, "Dismiss the report about a deleted account."),
        ] {
            assert_eq!(confirm_text(lang, decision, &person), text);
        }
    }

    /// The report went away meanwhile: its row does not stay behind.
    #[test]
    fn a_report_that_is_gone_leaves_the_queue() {
        let mut desk = with_queue();
        let ask = desk.open_report(2);
        assert!(restarts_queue(
            desk.report_came(ask.n, Err(ModError::NotFound))
        ));
        // The window says why, until the player goes back.
        assert_eq!(desk.step(), Step::Report);
        assert_eq!(desk.report(), Some(&Opened::Failed(ModError::NotFound)));
        desk.back();
        assert_eq!(ids(&desk.queue), [1, 3]);

        // Any other failure says nothing about the queue.
        let mut desk = with_queue();
        let ask = desk.open_report(2);
        assert_eq!(desk.report_came(ask.n, Err(ModError::Offline)), None);
        assert_eq!(ids(&desk.queue), [1, 2, 3]);
    }

    #[test]
    fn only_an_open_report_can_be_decided() {
        let closed = ReportDetail {
            status: ReportStatus::Acted,
            ..report(2)
        };
        assert_eq!(closed_reason(&report(2)), None);
        assert_eq!(closed_reason(&closed), Some("mod-report-closed"));
        let mut desk = with_queue();
        let ask = desk.open_report(2);
        desk.report_came(ask.n, Ok(closed));
        desk.decide(Role::Owner);
        assert_eq!(desk.step(), Step::Report);
    }

    #[test]
    fn confirm_text_matches_the_decision() {
        let ana = Person::Named("Ana".to_string());
        let sanction = |kind, length| Decision::Sanction {
            kind,
            length,
            rule: ReportCategory::Spam,
            message: ModMessage::parse("x").unwrap(),
        };
        let ban = sanction(SanctionKind::Ban, SanctionLength::Days7);
        let mute = sanction(SanctionKind::ChatMute, SanctionLength::Hour1);
        let reset = Decision::ResetName {
            message: ModMessage::parse("x").unwrap(),
        };
        for (decision, person, pt, en) in [
            (&ban, &ana, "Banir Ana por 7 dias.", "Ban Ana for 7 days."),
            (
                &mute,
                &ana,
                "Pausar a conversa de Ana por 1 hora.",
                "Pause Ana’s chat for 1 hour.",
            ),
            (&reset, &ana, "Trocar o nome de Ana.", "Reset Ana’s name."),
            (
                &Decision::Dismiss,
                &ana,
                "Arquivar a denúncia sobre Ana.",
                "Dismiss the report about Ana.",
            ),
            (
                &Decision::Dismiss,
                &Person::Gone,
                "Arquivar a denúncia sobre uma conta excluída.",
                "Dismiss the report about a deleted account.",
            ),
        ] {
            assert_eq!(confirm_text(Lang::Pt, decision, person), pt);
            assert_eq!(confirm_text(Lang::En, decision, person), en);
        }
        // Each length the form may offer is in the sentence.
        for kind in [SanctionKind::ChatMute, SanctionKind::Ban] {
            for &length in lengths(kind, Role::Owner) {
                for lang in BOTH {
                    let text = confirm_text(lang, &sanction(kind, length), &ana);
                    assert!(text.contains(&t(lang, length_key(length))), "{text}");
                }
            }
        }
    }

    /// What goes out is what the confirmation showed, and only once.
    #[test]
    fn what_was_confirmed_is_sent_once() {
        let mut desk = to_confirm();
        assert_eq!(desk.review_of(), Some(&ban_7_days()));
        let sent = desk.confirm().unwrap();
        assert_eq!((sent.id, &sent.decision), (2, &ban_7_days()));
        assert_eq!(desk.confirm(), None, "a second press");
        // Nothing moves under a decision on its way.
        desk.back();
        desk.edit(|form| form.choose(Action::Dismiss));
        assert_eq!(desk.step(), Step::Confirm);
        assert_eq!(desk.form().unwrap().action(), Some(Action::Ban));
    }

    #[test]
    fn a_decision_goes_back_to_the_queue_without_its_report() {
        let mut desk = to_confirm();
        let sent = desk.confirm().unwrap();
        assert!(restarts_queue(desk.decided(sent.n, Ok(()))));
        assert_eq!(desk.step(), Step::Queue);
        assert_eq!(desk.take_notice(), Some("mod-decided".into()));
        assert_eq!(ids(&desk.queue), [1, 3]);
    }

    /// The last report is out: "nothing in the queue" is for the server to
    /// say.
    #[test]
    fn the_queue_is_not_called_empty_before_the_server_says_so() {
        let mut queue = Queue::default();
        let page = queue.restart();
        queue.came(page.n, Ok(rows(1..=1)));
        queue.remove(1);
        let page = queue.restart();
        assert_eq!(queue.shown(), Shown::Loading);
        queue.came(page.n, Ok(Vec::new()));
        assert_eq!(queue.shown(), Shown::Empty);
    }

    #[test]
    fn conflict_refreshes_the_queue() {
        for (error, notice) in [
            (ModError::AlreadyDecided, "mod-already-decided"),
            (ModError::NotFound, "mod-error-not-found"),
            (ModError::TargetIsModerator, "mod-error-target-moderator"),
        ] {
            let mut desk = to_confirm();
            let sent = desk.confirm().unwrap();
            let page = desk.decided(sent.n, Err(error));
            assert!(restarts_queue(page), "{error:?}");
            assert_eq!(desk.step(), Step::Queue);
            assert_eq!(desk.take_notice(), Some(notice.into()));
        }
    }

    /// The first try got through but its answer was lost: "someone else
    /// already decided" would be false.
    #[test]
    fn a_retry_that_finds_it_decided_does_not_blame_someone_else() {
        for lost in [ModError::Offline, ModError::Broken] {
            let mut desk = to_confirm();
            let sent = desk.confirm().unwrap();
            assert_eq!(desk.decided(sent.n, Err(lost)), None);
            desk.review();
            let sent = desk.confirm().unwrap();
            assert!(
                desk.decided(sent.n, Err(ModError::AlreadyDecided))
                    .is_some()
            );
            assert_eq!(
                desk.take_notice(),
                Some("mod-already-decided-maybe-you".into())
            );
        }
    }

    #[test]
    fn the_draft_stays_when_the_decision_is_not_taken() {
        for (error, key) in [
            (ModError::Offline, "mod-send-failed"),
            (ModError::Broken, "mod-send-unsure"),
            (ModError::Busy, "mod-error-busy"),
            (ModError::LongerActive, "mod-error-longer-active"),
            (ModError::LengthNotAllowed, "mod-error-length"),
        ] {
            let mut desk = to_confirm();
            let sent = desk.confirm().unwrap();
            assert_eq!(desk.decided(sent.n, Err(error)), None);
            assert_eq!(desk.step(), Step::Decide);
            let form = desk.form().unwrap();
            assert_eq!(form.error, Some(key));
            assert_eq!(form.draft(), Ok(ban_7_days()));
            // The next try is a new one, without the old error.
            desk.review();
            assert_eq!(desk.form().unwrap().error, None);
            assert!(desk.confirm().is_some());
        }
    }

    /// Each part alone is something to lose; the action is not.
    #[test]
    fn a_length_alone_is_something_written() {
        let mut form = Form::new(Role::Moderator, false);
        form.choose(Action::Ban);
        assert!(!form.is_written());
        form.choose_length(SanctionLength::Days7);
        assert!(form.is_written());
    }

    #[test]
    fn a_rule_alone_is_something_written() {
        let mut form = Form::new(Role::Moderator, false);
        form.rule = Some(ReportCategory::Spam);
        assert!(form.is_written());
    }

    #[test]
    fn a_message_alone_is_something_written() {
        let mut form = Form::new(Role::Moderator, false);
        form.message = " \n".to_string();
        assert!(!form.is_written(), "only spaces");
        form.message.push('a');
        assert!(form.is_written());
    }

    /// The counter and the check agree on what is too long.
    #[test]
    fn the_counter_counts_what_the_check_counts() {
        let mut form = Form::new(Role::Moderator, false);
        form.choose(Action::Ban);
        form.choose_length(SanctionLength::Days7);
        form.rule = Some(ReportCategory::Spam);
        let full = "a".repeat(MAX_MOD_MESSAGE_CHARS);
        for (message, count) in [
            (" \n ".to_string(), 0),
            ("  a \n\n b\u{200B}  ".to_string(), 3),
            (format!("  {full}\n"), 300),
            (format!("{full}a "), 301),
        ] {
            form.message = message;
            assert_eq!(form.count(), count, "{:?}", form.message);
            let too_long = form.missing() == Some("mod-message-too-long");
            assert_eq!(too_long, count > MAX_MOD_MESSAGE_CHARS);
        }
    }

    /// Opens report `id` as the server sends it, and presses "Decide".
    fn decide_again(desk: &mut Desk, role: Role, id: i64) {
        let ask = desk.open_report(id);
        desk.report_came(ask.n, Ok(report(id)));
        desk.decide(role);
        assert_eq!(desk.step(), Step::Decide);
    }

    /// What was written in [`to_confirm`] waits for report 2, and for no
    /// other.
    fn assert_kept(mut desk: Desk) {
        desk.open();
        decide_again(&mut desk, Role::Moderator, 1);
        assert_eq!(desk.form(), Some(&Form::new(Role::Moderator, false)));
        desk.back();
        desk.back();
        decide_again(&mut desk, Role::Moderator, 2);
        let form = desk.form().unwrap();
        assert_eq!(form.draft(), Ok(ban_7_days()));
        assert_eq!((form.error, form.sending), (None, false));
        desk.review();
        assert!(desk.confirm().is_some(), "it can be sent");
    }

    #[test]
    fn the_draft_survives_a_lost_session_or_role() {
        for why in [ModError::SignedOut, ModError::NoRole, ModError::Terms] {
            // The answer to the decision says so...
            let mut desk = to_confirm();
            let sent = desk.confirm().unwrap();
            desk.decided(sent.n, Err(why));
            assert_eq!(desk.step(), Step::Ended(why));
            desk.back();
            assert_eq!(desk.step(), Step::Closed);
            assert_kept(desk);
            // ...or the queue's refresh, behind the form.
            let mut desk = to_confirm();
            desk.back();
            let page = desk.poll(false).unwrap();
            desk.page_came(page.n, Err(why));
            assert_eq!(desk.step(), Step::Ended(why));
            assert_kept(desk);
        }
    }

    #[test]
    fn the_draft_survives_a_conflict() {
        for why in [ModError::AlreadyDecided, ModError::TargetIsModerator] {
            let mut desk = to_confirm();
            let sent = desk.confirm().unwrap();
            desk.decided(sent.n, Err(why));
            assert_eq!(desk.step(), Step::Queue);
            assert_kept(desk);
        }
    }

    #[test]
    fn the_draft_survives_a_report_that_vanished() {
        let mut desk = to_confirm();
        let sent = desk.confirm().unwrap();
        desk.decided(sent.n, Err(ModError::NotFound));
        // Opened again, it is still not there.
        let ask = desk.open_report(2);
        desk.report_came(ask.n, Err(ModError::NotFound));
        desk.back();
        assert_kept(desk);
    }

    #[test]
    fn another_account_never_sees_the_draft() {
        let mut desk = Desk::default();
        desk.signed_in("ana");
        decide_again(&mut desk, Role::Moderator, 2);
        write_ban(&mut desk);
        desk.end(ModError::SignedOut);
        assert!(desk.keeps_a_draft());
        desk.signed_in("ana");
        assert!(desk.keeps_a_draft(), "the same account again");
        desk.signed_in("bia");
        assert!(!desk.keeps_a_draft());
        decide_again(&mut desk, Role::Moderator, 2);
        assert_eq!(desk.form(), Some(&Form::new(Role::Moderator, false)));
    }

    /// The account changes with the form on the screen: another one neither
    /// reads it nor sends it, whatever step it is at.
    #[test]
    fn another_account_finds_the_panel_closed() {
        for steps_back in 0..3 {
            let mut desk = Desk::default();
            desk.signed_in("ana");
            decide_again(&mut desk, Role::Moderator, 2);
            write_ban(&mut desk);
            desk.review();
            for _ in 0..steps_back {
                desk.back();
            }
            let same = desk.clone();
            desk.signed_in("ana");
            assert_eq!(desk, same, "the same account goes on");
            desk.signed_in("bia");
            assert_eq!(desk.step(), Step::Closed);
            assert_eq!((desk.report(), desk.form()), (None, None));
            assert_eq!(desk.confirm(), None);
            assert!(!desk.keeps_a_draft());
        }
    }

    /// Another tab of the account took over, at any step of the decision.
    #[test]
    fn the_draft_survives_another_tab() {
        for steps_back in 0..3 {
            let mut desk = Desk::default();
            desk.signed_in("ana");
            decide_again(&mut desk, Role::Moderator, 2);
            write_ban(&mut desk);
            desk.review();
            for _ in 0..steps_back {
                desk.back();
            }
            desk.taken_over();
            assert_eq!(desk.step(), Step::Closed);
            desk.signed_in("ana");
            let mut other = desk.clone();
            assert_kept(desk);
            other.signed_in("bia");
            assert!(!other.keeps_a_draft());
        }
        // Sent, and the answer never seen: it may have been stored.
        let mut desk = to_confirm();
        let sent = desk.confirm().unwrap();
        desk.taken_over();
        assert_eq!(desk.decided(sent.n, Ok(())), None, "late");
        decide_again(&mut desk, Role::Moderator, 2);
        assert!(desk.form().unwrap().unsure);
        // Nothing was written, or the panel was closed.
        for mut desk in [Desk::default(), with_queue()] {
            desk.taken_over();
            assert!(!desk.is_open() && !desk.keeps_a_draft());
        }
    }

    /// Only what was taken away waits: not what was sent, nor what the player
    /// left.
    #[test]
    fn a_draft_that_was_sent_or_left_does_not_come_back() {
        let mut sent = to_confirm();
        let decision = sent.confirm().unwrap();
        sent.decided(decision.n, Ok(()));
        let mut left = to_confirm();
        for _ in 0..3 {
            left.back();
        }
        let mut closed = to_confirm();
        closed.close();
        // Brought back once, and then left.
        let mut again = to_confirm();
        again.end(ModError::NoRole);
        decide_again(&mut again, Role::Moderator, 2);
        again.back();
        again.back();
        for desk in [sent, left, closed, again] {
            assert!(!desk.keeps_a_draft());
            assert!(desk.form().is_none());
        }
        // An action alone is one press: nothing to keep.
        let mut desk = with_queue();
        decide_again(&mut desk, Role::Moderator, 2);
        desk.edit(|form| form.choose(Action::Dismiss));
        desk.end(ModError::NoRole);
        assert!(!desk.keeps_a_draft());
    }

    /// Meanwhile the role or the reported account may be another.
    #[test]
    fn a_draft_comes_back_with_what_is_still_allowed() {
        let mut desk = with_queue();
        decide_again(&mut desk, Role::Owner, 2);
        desk.edit(|form| {
            form.choose(Action::Ban);
            form.choose_length(SanctionLength::Year1);
            form.message = "Read the rules.".to_string();
        });
        desk.end(ModError::NoRole);
        let mut gone = desk.clone();
        decide_again(&mut desk, Role::Moderator, 2);
        let form = desk.form().unwrap();
        assert_eq!((form.action(), form.length()), (Some(Action::Ban), None));
        assert_eq!(form.message, "Read the rules.");

        let ask = gone.open_report(2);
        let deleted = ReportDetail {
            reported: None,
            ..report(2)
        };
        gone.report_came(ask.n, Ok(deleted));
        gone.decide(Role::Owner);
        let form = gone.form().unwrap();
        assert!(form.gone);
        assert_eq!((form.action(), form.length()), (None, None));
    }

    /// The panel ended while the decision was on its way: it may be stored,
    /// so a later "already decided" does not blame someone else.
    #[test]
    fn a_draft_on_its_way_comes_back_unsure() {
        let mut desk = to_confirm();
        let page = desk.poll(false).unwrap();
        desk.confirm().unwrap();
        desk.page_came(page.n, Err(ModError::SignedOut));
        decide_again(&mut desk, Role::Moderator, 2);
        desk.review();
        let sent = desk.confirm().unwrap();
        desk.decided(sent.n, Err(ModError::AlreadyDecided));
        let notice = Some("mod-already-decided-maybe-you".into());
        assert_eq!(desk.take_notice(), notice);
    }

    #[test]
    fn a_step_back_or_a_stray_tap_keeps_the_draft() {
        let mut desk = to_confirm();
        desk.dismiss();
        assert_eq!(desk.step(), Step::Decide);
        desk.dismiss();
        assert_eq!(desk.step(), Step::Report);
        desk.decide(Role::Moderator);
        assert_eq!(desk.form().unwrap().draft(), Ok(ban_7_days()));
        desk.back();
        desk.back();
        assert_eq!((desk.step(), desk.at()), (Step::Queue, Some(2)));
        desk.back();
        assert_eq!(
            desk,
            Desk {
                asked: desk.asked,
                queue: desk.queue.clone(),
                ..Desk::default()
            }
        );
        assert!(desk.queue.rows().is_empty());
    }

    #[test]
    fn a_tap_outside_does_nothing_over_a_written_decision() {
        let mut desk = to_confirm();
        for step in [Step::Confirm, Step::Decide, Step::Report] {
            assert_eq!(desk.step(), step);
            desk.tap_outside();
            assert_eq!(desk.step(), step);
            assert_eq!(desk.form().unwrap().draft(), Ok(ban_7_days()));
            desk.back();
        }
        // The queue has nothing to lose, and neither has a report only read.
        desk.tap_outside();
        assert_eq!(desk.step(), Step::Closed);
        let mut desk = with_queue();
        desk.open_report(2);
        desk.tap_outside();
        assert_eq!(desk.step(), Step::Closed);
        // The button still closes over a written decision.
        let mut desk = to_confirm();
        desk.back();
        desk.back();
        desk.dismiss();
        assert_eq!(desk.step(), Step::Closed);
    }

    #[test]
    fn escape_never_throws_a_written_decision_away() {
        let mut desk = to_confirm();
        // One step back at a time, and then it stays on the report.
        for step in [Step::Decide, Step::Report, Step::Report] {
            desk.escape();
            assert_eq!(desk.step(), step);
            assert_eq!(desk.form().unwrap().draft(), Ok(ban_7_days()));
        }
        // The button that says "Back to the queue" does what it says.
        desk.back();
        assert_eq!(desk.step(), Step::Queue);
        assert!(desk.form().is_none());
        // With nothing written, Escape leaves the report and then the panel.
        let ask = desk.open_report(2);
        desk.report_came(ask.n, Ok(report(2)));
        desk.decide(Role::Moderator);
        desk.edit(|form| form.choose(Action::Dismiss));
        for step in [Step::Report, Step::Queue, Step::Closed] {
            desk.escape();
            assert_eq!(desk.step(), step);
        }
    }

    /// Without the role, or the session, nothing of a report stays on the
    /// screen.
    #[test]
    fn a_lost_role_empties_the_panel() {
        for why in [
            ModError::NoRole,
            ModError::SignedOut,
            ModError::Banned,
            ModError::Terms,
        ] {
            let mut deciding = to_confirm();
            let sent = deciding.confirm().unwrap();
            assert_eq!(deciding.decided(sent.n, Err(why)), None);
            let mut opening = with_queue();
            let ask = opening.open_report(1);
            opening.report_came(ask.n, Err(why));
            let mut polling = with_queue();
            let page = polling.poll(false).unwrap();
            polling.page_came(page.n, Err(why));
            for desk in [deciding, opening, polling] {
                assert_eq!(desk.step(), Step::Ended(why));
                assert!(desk.queue.rows().is_empty());
                assert!(desk.report().is_none() && desk.form().is_none());
            }
        }
    }

    // ---- The tabs ----

    #[test]
    fn team_page_only_for_the_owner() {
        use Tab::*;
        for (role, offered) in [
            (
                Some(Role::Owner),
                &[Queue, History, Team, Appeals, Questions][..],
            ),
            (Some(Role::Moderator), &[Queue, History, Questions][..]),
            (None, &[Queue, History, Questions][..]),
        ] {
            assert_eq!(tabs(role), offered);
            let mut desk = with_queue();
            let is_owner = role == Some(Role::Owner);
            assert_eq!(desk.open_tab(Team, role).is_some(), is_owner);
            assert_eq!(desk.step() == Step::Team, is_owner);
        }
    }

    #[test]
    fn a_tab_opens_its_list_and_asks_for_it_again() {
        let owner = Some(Role::Owner);
        let mut desk = with_queue();
        assert_eq!(desk.open_tab(Tab::Queue, owner), None, "open already");
        let Some(Ask::History(page)) = desk.open_tab(Tab::History, owner) else {
            panic!("the history is asked for");
        };
        assert_eq!(desk.step(), Step::History);
        assert_eq!(desk.history.shown(), Shown::Loading);
        desk.history_came(page.n, Ok(vec![banned(5)]));
        assert!(matches!(
            desk.open_tab(Tab::Team, owner),
            Some(Ask::Team(_))
        ));
        // Back again: the rows are still there while the new ones come.
        assert!(matches!(
            desk.open_tab(Tab::History, owner),
            Some(Ask::History(_))
        ));
        assert_eq!(desk.history.shown(), Shown::Rows);
        desk.back();
        assert_eq!(desk.step(), Step::Closed);
        assert_eq!(desk.history.shown(), Shown::Loading, "nothing is kept");
    }

    /// No tab leaves a report or a confirmation: what is written there stays.
    #[test]
    fn no_tab_takes_a_draft_away() {
        let owner = Some(Role::Owner);
        let mut desk = to_confirm();
        assert_eq!(desk.open_tab(Tab::History, owner), None);
        desk.back();
        assert_eq!(desk.step(), Step::Decide);
        assert_eq!(desk.open_tab(Tab::Team, owner), None);
        assert_eq!(desk.form().unwrap().message, "Read the rules.");
        // A login that was typed waits for its tab too.
        let mut desk = on_team();
        desk.type_login("ana".to_string());
        desk.open_tab(Tab::Queue, owner);
        desk.open_tab(Tab::Team, owner);
        assert_eq!(desk.team.login(), "ana");
    }

    #[test]
    fn the_queue_is_asked_for_only_where_it_is_shown() {
        let owner = Some(Role::Owner);
        let mut desk = with_queue();
        for tab in [Tab::History, Tab::Team, Tab::Appeals, Tab::Questions] {
            desk.open_tab(tab, owner);
            assert_eq!(desk.poll(false), None, "{tab:?}");
        }
        assert!(matches!(
            desk.open_tab(Tab::Queue, owner),
            Some(Ask::Queue(_))
        ));
        // Behind a decision it still is.
        assert!(to_confirm().poll(false).is_some());
    }

    // ---- The history ----

    /// A ban of Ana, by Lia, until second 1000.
    fn banned(id: i64) -> HistoryEntry {
        HistoryEntry {
            id,
            at: 100,
            action: ModAction::Sanctioned,
            actor: Some("Lia".to_string()),
            target: Some("Ana".to_string()),
            report_id: None,
            sanction: Some(SanctionView {
                id: id * 10,
                kind: SanctionKind::Ban,
                rule: ReportCategory::Harassment,
                starts_at: 100,
                ends_at: 1000,
                lifted_at: None,
            }),
        }
    }

    /// The panel on a history of these entries.
    fn on_history(entries: Vec<HistoryEntry>) -> Desk {
        let mut desk = with_queue();
        let Some(Ask::History(page)) = desk.open_tab(Tab::History, Some(Role::Moderator)) else {
            panic!("the history is asked for");
        };
        desk.history_came(page.n, Ok(entries));
        desk
    }

    #[test]
    fn history_pages_go_on_below_the_last_id() {
        for (count, more) in [(0, false), (29, false), (30, true)] {
            // The newest first: 100, 99, ...
            let mut desk = on_history((0..count).map(|n| banned(100 - n)).collect());
            assert_eq!(desk.history.has_more(), more, "{count}");
            assert_eq!(desk.more_history().is_some(), more, "{count}");
        }
        let mut desk = on_history((0..30).map(|n| banned(100 - n)).collect());
        let page = desk.more_history().unwrap();
        assert_eq!(page.url("http://h"), "http://h/mod/history?before=71");
        // Something new was done meanwhile: no entry comes twice.
        desk.history_came(page.n, Ok(vec![banned(71), banned(70)]));
        let ids: Vec<i64> = desk.history.rows().iter().map(|entry| entry.id).collect();
        assert_eq!(ids, (70..=100).rev().collect::<Vec<_>>());
        // A late answer changes nothing.
        desk.history_came(page.n, Ok(vec![banned(1)]));
        assert_eq!(desk.history.rows().len(), 31);
        let page = desk.refresh_history().unwrap();
        assert_eq!(page.url("http://h"), "http://h/mod/history");
        desk.history_came(page.n, Err(ModError::Offline));
        assert!(desk.history.stale());
        assert_eq!(desk.history.rows().len(), 31, "what was there stays");
    }

    #[test]
    fn lift_is_confirmed_and_sent_once() {
        let mut desk = on_history(vec![banned(5), banned(4)]);
        assert_eq!(desk.ask_lift(6, 999), None);
        assert_eq!(desk.step(), Step::History, "no such entry");
        assert_eq!(desk.ask_lift(5, 999), None);
        assert_eq!(desk.step(), Step::Lift);
        assert_eq!(desk.lifting().unwrap().id, 5);
        let sent = desk.lift().unwrap();
        assert_eq!(sent.id, 50, "the sanction's id, not the entry's");
        assert!(desk.sending());
        assert_eq!(desk.lift(), None);
        desk.back();
        assert_eq!(desk.step(), Step::Lift, "what is on its way is waited for");
        let page = desk.lifted(sent.n, Ok(())).unwrap();
        assert_eq!(desk.step(), Step::History);
        assert_eq!(desk.take_notice(), Some("mod-lifted".into()));
        let mut lifted = banned(5);
        lifted.sanction.as_mut().unwrap().lifted_at = Some(500);
        desk.history_came(page.n, Ok(vec![lifted, banned(4)]));
        assert!(!history::may_lift(&desk.history.rows()[0], 600));
        assert_eq!(desk.lifted(sent.n, Err(ModError::Offline)), None, "late");
    }

    /// It ended while the history was open, with its button still there.
    #[test]
    fn a_lift_of_a_sanction_that_ended_says_so() {
        let mut desk = on_history(vec![banned(5)]);
        let page = desk.ask_lift(5, 1000).expect("asks for the list again");
        assert_eq!(page.after, None);
        assert_eq!(desk.step(), Step::History);
        assert_eq!(desk.take_notice(), Some("mod-error-not-active".into()));
        assert_eq!(desk.lifting(), None);
    }

    /// The next page failed: "Try again" asks for that page, not for the
    /// whole list.
    #[test]
    fn a_failed_page_of_the_history_can_be_asked_for_again() {
        let mut desk = on_history((1..=30).rev().map(banned).collect());
        let page = desk.more_history().unwrap();
        desk.history_came(page.n, Err(ModError::Offline));
        assert!(desk.history.more_failed());
        assert_eq!(desk.history.rows().len(), 30);
        let again = desk.more_history().unwrap();
        assert_eq!((again.after, page.after), (Some(1), Some(1)));
    }

    #[test]
    fn a_lift_that_failed_never_says_it_worked() {
        // Another try can work: the confirmation stays, and says why.
        for (why, key) in [
            (ModError::Offline, "mod-unsure-offline"),
            (ModError::Broken, "mod-unsure-broken"),
            (ModError::Busy, "mod-error-busy"),
        ] {
            let mut desk = on_history(vec![banned(5)]);
            desk.ask_lift(5, 0);
            let sent = desk.lift().unwrap();
            assert!(desk.lifted(sent.n, Err(why)).is_some(), "asks again");
            assert_eq!(desk.step(), Step::Lift);
            assert_eq!(desk.problem(), Some(key));
            assert_eq!(desk.take_notice(), None);
            assert!(desk.lift().is_some(), "to try again");
            assert_eq!(desk.problem(), None);
        }
        // No other try can: back to the history, with the reason.
        for (why, key) in [
            (ModError::NotActive, "mod-error-not-active"),
            (ModError::NotYours, "mod-error-not-yours"),
            (ModError::NotFound, "mod-lift-gone"),
            (ModError::OwnAccount, "mod-lift-own"),
        ] {
            let mut desk = on_history(vec![banned(5)]);
            desk.ask_lift(5, 0);
            let sent = desk.lift().unwrap();
            assert!(desk.lifted(sent.n, Err(why)).is_some(), "asks again");
            assert_eq!(desk.step(), Step::History);
            assert_eq!(desk.take_notice(), Some(key.into()));
        }
    }

    // ---- The team ----

    fn member(handle: &str, name: &str) -> ModeratorView {
        ModeratorView {
            handle: handle.to_string(),
            name: name.to_string(),
            appointed_at: 0,
        }
    }

    /// An owner's panel on a team of Lia and Caio.
    fn on_team() -> Desk {
        let mut desk = with_queue();
        let Some(Ask::Team(page)) = desk.open_tab(Tab::Team, Some(Role::Owner)) else {
            panic!("the team is asked for");
        };
        assert_eq!(page.url("http://h"), "http://h/mod/moderators");
        desk.team_came(page.n, Ok(vec![member("a1", "Lia"), member("b2", "Caio")]));
        desk
    }

    fn answer(name: &str, stored: bool) -> Result<Appointment, ModError> {
        Ok(Appointment {
            name: name.to_string(),
            stored,
        })
    }

    /// The team, about to add Ana, whom the login "ana-dev" names.
    fn to_appoint() -> Desk {
        let mut desk = on_team();
        desk.type_login("ana-dev".to_string());
        let sent = desk.find().unwrap();
        assert!(!sent.request.confirm, "a preview stores nothing");
        assert_eq!(desk.appointed(sent.n, answer("Ana", false)), None);
        assert_eq!(desk.step(), Step::Appoint);
        assert_eq!(desk.team.found(), Some("Ana"));
        desk
    }

    #[test]
    fn changing_the_login_drops_the_preview() {
        // While it is on its way...
        let mut desk = on_team();
        desk.type_login("ana-dev".to_string());
        let sent = desk.find().unwrap();
        assert!(desk.finding());
        assert_eq!(desk.find(), None, "once");
        desk.type_login("bia-dev".to_string());
        assert!(!desk.finding());
        assert_eq!(desk.appointed(sent.n, answer("Ana", false)), None);
        assert_eq!((desk.step(), desk.team.found()), (Step::Team, None));
        // ...and after it came: "Cancel", another login, and "Add" waits for
        // a new preview.
        let mut desk = to_appoint();
        desk.back();
        assert_eq!((desk.step(), desk.team.found()), (Step::Team, None));
        assert_eq!(desk.team.login(), "ana-dev", "to correct it");
        desk.type_login("bia-dev".to_string());
        assert_eq!(desk.add(), None);
        assert_eq!(desk.find().unwrap().request.login, "bia-dev");
        // Why the last one was refused says nothing of the new one.
        let mut desk = on_team();
        assert_eq!(desk.find(), None);
        assert_eq!(desk.problem(), Some("mod-team-needs-login"));
        desk.type_login("a".to_string());
        assert_eq!(desk.problem(), None);
    }

    /// The account behind a login can change between the two requests, so the
    /// notice says whom the server appointed, not whom the preview showed.
    #[test]
    fn the_added_name_is_the_confirmed_one() {
        let mut desk = to_appoint();
        let sent = desk.add().unwrap();
        assert!(sent.request.confirm);
        assert_eq!(sent.request.login, "ana-dev");
        assert_eq!(desk.add(), None, "once");
        assert!(desk.sending());
        let page = desk.appointed(sent.n, answer("Bia", true)).unwrap();
        assert_eq!(page.after, None, "the list again");
        assert_eq!(desk.step(), Step::Team);
        assert_eq!(desk.team.login(), "");
        let said = desk.take_notice().unwrap();
        assert_eq!(said.key, "mod-team-added");
        assert_eq!(said.name.as_deref(), Some("Bia"));
    }

    #[test]
    fn each_refusal_of_a_login_has_its_text() {
        let refusals = [
            (ModError::UnknownLogin, "mod-team-unknown"),
            (ModError::AmbiguousLogin, "mod-team-ambiguous"),
            (ModError::ProfileUnfinished, "mod-team-unfinished"),
            (ModError::TargetBanned, "mod-team-banned"),
            (ModError::AlreadyModerator, "mod-team-already"),
            (ModError::OwnAccount, "mod-team-own"),
            (ModError::TargetIsOwner, "mod-team-owner"),
            (ModError::OwnerOnly, "mod-error-owner-only"),
            (ModError::Refused, "mod-error-refused"),
        ];
        for (why, key) in refusals {
            // To the preview, and to the confirmation of one that was fine.
            let mut finding = on_team();
            finding.type_login("ana-dev".to_string());
            let sent = finding.find().unwrap();
            assert_eq!(finding.appointed(sent.n, Err(why)), None);
            let mut adding = to_appoint();
            let sent = adding.add().unwrap();
            assert!(adding.appointed(sent.n, Err(why)).is_some());
            for mut desk in [finding, adding] {
                assert_eq!((desk.step(), desk.problem()), (Step::Team, Some(key)));
                assert_eq!(desk.team.login(), "ana-dev", "to correct it");
                assert_eq!(desk.take_notice(), None);
            }
        }
        for lang in BOTH {
            let mut texts: Vec<String> = refusals.iter().map(|(_, key)| t(lang, key)).collect();
            texts.sort();
            texts.dedup();
            assert_eq!(texts.len(), refusals.len(), "two say the same");
        }
    }

    /// A preview stores nothing, so a lost one leaves no doubt. A lost
    /// confirmation does.
    #[test]
    fn a_lost_confirmation_says_it_may_have_worked() {
        let mut desk = on_team();
        desk.type_login("ana-dev".to_string());
        let sent = desk.find().unwrap();
        desk.appointed(sent.n, Err(ModError::Offline));
        assert_eq!(desk.problem(), Some("mod-error-offline"));
        for (lost, key) in [
            (Err(ModError::Offline), "mod-unsure-offline"),
            (Err(ModError::Broken), "mod-unsure-broken"),
            (answer("Ana", false), "mod-unsure-broken"),
        ] {
            let mut desk = to_appoint();
            let sent = desk.add().unwrap();
            assert!(desk.appointed(sent.n, lost).is_some(), "the list may tell");
            assert_eq!((desk.step(), desk.problem()), (Step::Team, Some(key)));
            assert_eq!(desk.take_notice(), None);
        }
    }

    #[test]
    fn removal_is_confirmed_and_sent_once() {
        let mut desk = on_team();
        desk.ask_removal("other");
        assert_eq!(desk.step(), Step::Team);
        desk.ask_removal("a1");
        assert_eq!(desk.step(), Step::Remove);
        assert_eq!(desk.team.leaving().unwrap().name, "Lia");
        let sent = desk.remove().unwrap();
        assert_eq!(sent.handle, "a1");
        assert_eq!(desk.remove(), None, "once");
        // No answer: it stays, to try again, and the first try had worked.
        assert!(desk.removed(sent.n, Err(ModError::Offline)).is_some());
        assert_eq!(desk.step(), Step::Remove);
        assert_eq!(desk.problem(), Some("mod-unsure-offline"));
        let sent = desk.remove().unwrap();
        assert!(desk.removed(sent.n, Err(ModError::NotFound)).is_some());
        assert_eq!(desk.step(), Step::Team);
        assert_eq!(desk.take_notice(), Some("mod-team-gone".into()));
        assert_eq!(desk.team.list.rows(), [member("b2", "Caio")]);
        // One that works says the name.
        desk.ask_removal("b2");
        let sent = desk.remove().unwrap();
        desk.removed(sent.n, Ok(()));
        let said = desk.take_notice().unwrap();
        assert_eq!(said.key, "mod-team-removed");
        assert_eq!(said.name.as_deref(), Some("Caio"));
        assert_eq!(
            desk.team.list.shown(),
            Shown::Loading,
            "empty only when the server says so"
        );
    }

    #[test]
    fn a_step_back_leaves_a_confirmation_without_a_change() {
        let history = || {
            let mut desk = on_history(vec![banned(5)]);
            desk.ask_lift(5, 0);
            desk
        };
        let removal = || {
            let mut desk = on_team();
            desk.ask_removal("a1");
            desk
        };
        let by_button: fn(&mut Desk) = |desk| {
            desk.back();
        };
        for leave in [by_button, Desk::dismiss] {
            for (mut desk, to) in [
                (history(), Step::History),
                (to_appoint(), Step::Team),
                (removal(), Step::Team),
            ] {
                leave(&mut desk);
                assert_eq!(desk.step(), to);
                assert!(!desk.sending());
            }
        }
        // A stray tap does not lose a login that is written.
        let mut desk = on_team();
        desk.type_login("ana-dev".to_string());
        desk.tap_outside();
        assert_eq!(desk.step(), Step::Team);
        desk.type_login(String::new());
        desk.tap_outside();
        assert_eq!(desk.step(), Step::Closed);
    }

    /// The same end wherever the server says that the role is gone.
    #[test]
    fn a_lost_role_empties_the_history_and_the_team() {
        for why in [
            ModError::NoRole,
            ModError::SignedOut,
            ModError::Banned,
            ModError::Terms,
        ] {
            let mut reading = on_history(vec![banned(5)]);
            let page = reading.refresh_history().unwrap();
            reading.history_came(page.n, Err(why));
            let mut lifting = on_history(vec![banned(5)]);
            lifting.ask_lift(5, 0);
            let sent = lifting.lift().unwrap();
            assert_eq!(lifting.lifted(sent.n, Err(why)), None);
            let mut listing = on_team();
            let page = listing.refresh_team().unwrap();
            listing.team_came(page.n, Err(why));
            let mut adding = to_appoint();
            let sent = adding.add().unwrap();
            assert_eq!(adding.appointed(sent.n, Err(why)), None);
            let mut removing = on_team();
            removing.ask_removal("a1");
            let sent = removing.remove().unwrap();
            assert_eq!(removing.removed(sent.n, Err(why)), None);
            for desk in [reading, lifting, listing, adding, removing] {
                assert_eq!(desk.step(), Step::Ended(why));
                assert!(desk.history.rows().is_empty() && desk.lifting().is_none());
                assert!(desk.team.list.rows().is_empty() && desk.team.leaving().is_none());
                assert_eq!((desk.team.login(), desk.team.found()), ("", None));
            }
        }
    }

    // ---- The held reports ----

    const OWNER: Option<Role> = Some(Role::Owner);

    fn kept(id: i64) -> HeldSummary {
        HeldSummary {
            id,
            reported_at: 0,
            held_at: 0,
            status: ReportStatus::Open,
            release_deletes: false,
        }
    }

    fn held_report(id: i64) -> ReportDetail {
        ReportDetail {
            held: true,
            held_name: Some("Ana".to_string()),
            ..report(id)
        }
    }

    fn held_ids(desk: &Desk) -> Vec<i64> {
        desk.held.rows().iter().map(|row| row.id).collect()
    }

    /// An owner's panel on the held reports 1 to 3.
    fn on_held() -> Desk {
        let mut desk = with_queue();
        let page = desk.open_held(OWNER).unwrap();
        assert_eq!(
            desk.held_came(page.n, Ok((1..=3).map(kept).collect())),
            None
        );
        desk
    }

    /// ...with report 2 open.
    fn on_held_report() -> Desk {
        let mut desk = on_held();
        let ask = desk.open_held_report(2);
        assert_eq!(desk.report_came(ask.n, Ok(held_report(2))), None);
        desk
    }

    /// Report 2 of the queue, with its hold about to be confirmed.
    fn to_hold() -> Desk {
        let mut desk = with_queue();
        let ask = desk.open_report(2);
        desk.report_came(ask.n, Ok(report(2)));
        desk.ask_hold(OWNER);
        assert_eq!(desk.step(), Step::Hold);
        desk
    }

    fn to_release() -> Desk {
        let mut desk = on_held_report();
        desk.ask_hold(OWNER);
        assert_eq!(desk.step(), Step::Release);
        desk
    }

    /// Writes a whole ban of 7 days for the report on the screen.
    fn write_ban(desk: &mut Desk) {
        desk.decide(Role::Owner);
        desk.edit(|form| {
            form.choose(Action::Ban);
            form.choose_length(SanctionLength::Days7);
            form.rule = Some(ReportCategory::Harassment);
            form.message = "Read the rules.".to_string();
        });
    }

    #[test]
    fn only_an_owner_opens_the_held_reports() {
        for role in [Some(Role::Moderator), None] {
            let mut desk = with_queue();
            assert_eq!(desk.open_held(role), None);
            assert_eq!(desk.step(), Step::Queue, "{role:?}");
        }
        let mut desk = with_queue();
        let page = desk.open_held(OWNER).unwrap();
        assert_eq!(page.url("http://h"), "http://h/mod/reports/held");
        assert_eq!(desk.step(), Step::Held);
        assert_eq!(desk.step().tab(), Some(Tab::Queue), "no tab of its own");
        assert_eq!(desk.held.shown(), Shown::Loading);
        assert_eq!(
            tabs(OWNER),
            [
                Tab::Queue,
                Tab::History,
                Tab::Team,
                Tab::Appeals,
                Tab::Questions
            ]
        );
    }

    #[test]
    fn only_an_owner_holds_or_releases() {
        for role in [Some(Role::Moderator), None] {
            let mut desk = with_queue();
            let ask = desk.open_report(2);
            desk.report_came(ask.n, Ok(report(2)));
            desk.ask_hold(role);
            assert_eq!(desk.step(), Step::Report);
            assert_eq!(desk.hold(), None);
            let mut desk = on_held_report();
            desk.ask_hold(role);
            assert_eq!(desk.step(), Step::Report);
            assert_eq!(desk.hold(), None);
        }
    }

    #[test]
    fn held_pages_go_on_after_the_last_id_and_show_nothing_twice() {
        let mut desk = with_queue();
        let page = desk.open_held(OWNER).unwrap();
        desk.held_came(page.n, Ok((1..=30).map(kept).collect()));
        let page = desk.more_held().unwrap();
        assert_eq!(page.url("http://h"), "http://h/mod/reports/held?after=30");
        assert!(desk.held.loading_more());
        // A late answer to the first page is not the second one.
        assert_eq!(desk.held_came(page.n - 1, Ok(vec![kept(99)])), None);
        desk.held_came(page.n, Ok((30..=32).map(kept).collect()));
        assert_eq!(held_ids(&desk), Vec::from_iter(1..=32));
        assert!(!desk.held.has_more());
    }

    /// "Show 30 more" has its own failure, and the rows are not called old.
    #[test]
    fn a_failed_page_of_held_reports_can_be_asked_for_again() {
        let mut desk = with_queue();
        let page = desk.open_held(OWNER).unwrap();
        desk.held_came(page.n, Ok((1..=30).map(kept).collect()));
        let page = desk.more_held().unwrap();
        desk.held_came(page.n, Err(ModError::Offline));
        assert!(desk.held.more_failed() && !desk.held.loading_more());
        assert_eq!(held_ids(&desk).len(), 30);
        let again = desk.more_held().unwrap();
        assert_eq!(again.after, page.after);
        desk.held_came(again.n, Ok(vec![kept(31)]));
        assert!(!desk.held.more_failed());
        assert_eq!(held_ids(&desk).len(), 31);
        // A failed refresh is the other kind.
        let page = desk.refresh_held().unwrap();
        desk.held_came(page.n, Err(ModError::Offline));
        assert!(desk.held.stale() && !desk.held.more_failed());
    }

    /// From a held report back to the held ones, and from there to the queue,
    /// which is asked for again. The minute's refresh leaves them alone.
    #[test]
    fn back_goes_through_the_held_reports_to_the_queue() {
        let mut desk = on_held_report();
        assert_eq!(desk.poll(false), None);
        assert_eq!(desk.origin(), Origin::Held);
        assert_eq!(desk.back(), None);
        assert_eq!((desk.step(), desk.at()), (Step::Held, Some(2)));
        assert_eq!(desk.poll(false), None);
        assert!(restarts_queue(desk.back()));
        assert_eq!(desk.step(), Step::Queue);
        assert!(desk.left_held());
        desk.open_report(1);
        assert!(!desk.left_held());
        assert_eq!(desk.origin(), Origin::Queue);
        // The queue's own tab leads out too.
        let mut desk = on_held();
        assert!(desk.open_tab(Tab::Queue, OWNER).is_some());
        assert_eq!(desk.step(), Step::Queue);
    }

    #[test]
    fn a_hold_goes_back_to_the_queue_with_its_notice() {
        let mut desk = to_hold();
        let sent = desk.hold().unwrap();
        assert_eq!((sent.id, sent.hold), (2, true));
        assert_eq!(desk.hold(), None, "a second press");
        desk.back();
        assert_eq!(desk.step(), Step::Hold, "what is on its way is waited for");
        assert_eq!(
            desk.held_changed(sent.n + 1, Ok(())),
            None,
            "not its answer"
        );
        assert!(restarts_queue(desk.held_changed(sent.n, Ok(()))));
        assert_eq!((desk.step(), desk.report()), (Step::Queue, None));
        assert_eq!(ids(&desk.queue), [1, 3]);
        let notice = desk.take_notice().unwrap();
        assert_eq!((notice.key, notice.report), ("mod-held-done", Some(2)));
        assert_eq!(desk.held_changed(sent.n, Ok(())), None, "once");
    }

    #[test]
    fn a_release_goes_back_to_the_held_ones_with_its_notice() {
        let mut desk = to_release();
        let sent = desk.hold().unwrap();
        assert_eq!((sent.id, sent.hold), (2, false));
        assert_eq!(desk.hold(), None, "a second press");
        assert!(restarts_held(desk.held_changed(sent.n, Ok(()))));
        assert_eq!((desk.step(), desk.report()), (Step::Held, None));
        assert_eq!(held_ids(&desk), [1, 3]);
        let notice = desk.take_notice().unwrap();
        assert_eq!((notice.key, notice.report), ("mod-released-done", Some(2)));
    }

    /// Nothing claims that it worked, the report stays, and the list is asked
    /// for again: an answer may have been lost after the change.
    #[test]
    fn a_refused_hold_says_why_on_the_report() {
        for (why, key) in [
            (ModError::NoHoldKey, "mod-hold-no-key"),
            (ModError::CannotSeal, "mod-hold-cannot-seal"),
            (ModError::Offline, "mod-unsure-offline"),
            (ModError::Broken, "mod-unsure-broken"),
            (ModError::Busy, "mod-error-busy"),
        ] {
            let mut desk = to_hold();
            let sent = desk.hold().unwrap();
            assert!(
                restarts_queue(desk.held_changed(sent.n, Err(why))),
                "{why:?}"
            );
            assert_eq!(desk.step(), Step::Report);
            assert_eq!(desk.problem(), Some(key));
            assert_eq!(desk.take_notice(), None);
            // The next try starts without it.
            desk.ask_hold(OWNER);
            assert_eq!(desk.problem(), None);
            assert!(desk.hold().is_some());
        }
    }

    #[test]
    fn a_refused_release_says_why_on_the_report() {
        for (why, key) in [
            (ModError::NoHoldKey, "mod-held-no-key"),
            (ModError::CannotOpen, "mod-held-cannot-open"),
            (ModError::Offline, "mod-unsure-offline"),
            (ModError::Broken, "mod-unsure-broken"),
        ] {
            let mut desk = to_release();
            let sent = desk.hold().unwrap();
            assert!(
                restarts_held(desk.held_changed(sent.n, Err(why))),
                "{why:?}"
            );
            assert_eq!((desk.step(), desk.problem()), (Step::Report, Some(key)));
            assert_eq!(desk.take_notice(), None);
        }
    }

    /// Another owner held it first: the report is asked for again and shows
    /// as held.
    #[test]
    fn a_report_already_held_is_shown_again() {
        let mut desk = to_hold();
        let sent = desk.hold().unwrap();
        let Some(Ask::Report(ask)) = desk.held_changed(sent.n, Err(ModError::AlreadyHeld)) else {
            panic!("the report is asked for again");
        };
        assert_eq!(ask.id, 2);
        desk.report_came(ask.n, Ok(held_report(2)));
        assert_eq!(desk.problem(), Some("mod-already-held"));
        desk.ask_hold(OWNER);
        assert_eq!(desk.step(), Step::Release);
    }

    #[test]
    fn a_report_that_vanished_leaves_its_list() {
        let mut desk = to_hold();
        let sent = desk.hold().unwrap();
        assert!(restarts_queue(
            desk.held_changed(sent.n, Err(ModError::NotFound))
        ));
        assert_eq!(ids(&desk.queue), [1, 3]);
        assert_eq!(desk.take_notice(), Some("mod-error-not-found".into()));
        for (why, key) in [
            (ModError::NotFound, "mod-held-not-found"),
            (ModError::NotHeld, "mod-already-released"),
        ] {
            let mut desk = to_release();
            let sent = desk.hold().unwrap();
            assert!(restarts_held(desk.held_changed(sent.n, Err(why))));
            assert_eq!(desk.step(), Step::Held);
            assert_eq!(held_ids(&desk), [1, 3]);
            assert_eq!(desk.take_notice(), Some(key.into()));
        }
    }

    // ---- The reported message ----

    /// Report `id`, about a message the players still see.
    fn with_message(id: i64) -> ReportDetail {
        ReportDetail {
            message: Some(MessageState::Shown),
            ..report(id)
        }
    }

    /// A panel on report 2 of the queue, about a message that shows.
    fn on_message() -> Desk {
        let mut desk = with_queue();
        let ask = desk.open_report(2);
        desk.report_came(ask.n, Ok(with_message(2)));
        desk
    }

    /// The same, about to hide it.
    fn to_hide() -> Desk {
        let mut desk = on_message();
        desk.ask_hide(Some(Role::Moderator));
        assert_eq!(desk.step(), Step::Hide);
        desk
    }

    /// What the report on the screen says of its message.
    fn message_of(desk: &Desk) -> Option<MessageState> {
        match desk.report() {
            Some(Opened::Ready(report)) => report.message,
            _ => None,
        }
    }

    /// The report asked for again behind the window.
    fn asked_again(ask: Option<Ask>) -> AskReport {
        match ask {
            Some(Ask::Report(ask)) => ask,
            other => panic!("not a report: {other:?}"),
        }
    }

    #[test]
    fn it_asks_once_more() {
        let mut desk = on_message();
        assert_eq!(desk.hide(), None, "not from the report itself");
        desk.ask_hide(Some(Role::Moderator));
        assert_eq!(desk.step(), Step::Hide);
        assert_eq!(message_of(&desk), Some(MessageState::Shown), "not yet");
        // Left without a change, by each way out.
        let cancel: fn(&mut Desk) = |desk| {
            desk.back();
        };
        let escape: fn(&mut Desk) = |desk| {
            desk.escape();
        };
        for leave in [cancel, escape, Desk::dismiss, Desk::tap_outside] {
            let mut desk = to_hide();
            assert!(!desk.left_hide());
            leave(&mut desk);
            assert_eq!(desk.step(), Step::Report);
            assert!(desk.left_hide(), "the focus goes back to the button");
            assert_eq!(message_of(&desk), Some(MessageState::Shown));
            assert_eq!(desk.hide(), None);
        }
        // Confirmed, it goes out once, and nothing leaves the window until
        // the answer comes.
        let sent = desk.hide().unwrap();
        assert_eq!(sent.id, 2);
        assert!(desk.sending());
        assert_eq!(desk.hide(), None, "once");
        desk.back();
        desk.dismiss();
        assert_eq!(desk.step(), Step::Hide);
        assert!(
            desk.message_hidden(sent.n, Ok(MessageState::Hidden))
                .is_none()
        );
        assert_eq!(desk.step(), Step::Report);
        assert_eq!(message_of(&desk), Some(MessageState::Hidden));
        assert!(desk.left_hide(), "the focus goes to the line of the state");
        // There is no second time from here.
        desk.ask_hide(Some(Role::Moderator));
        assert_eq!(desk.step(), Step::Report);
    }

    #[test]
    fn hiding_keeps_the_report_open() {
        let mut desk = on_message();
        write_ban(&mut desk);
        desk.back();
        assert_eq!(desk.step(), Step::Report);
        desk.ask_hide(Some(Role::Moderator));
        let sent = desk.hide().unwrap();
        desk.message_hidden(sent.n, Ok(MessageState::Hidden));
        // Still in the queue, still to decide, and nothing says it is done.
        assert_eq!(ids(&desk.queue), [1, 2, 3]);
        assert_eq!(desk.at(), Some(2));
        assert_eq!(desk.take_notice(), None);
        let Some(Opened::Ready(report)) = desk.report() else {
            panic!("the report stays on the screen");
        };
        assert_eq!(report.status, ReportStatus::Open);
        // And what was written about it is still there.
        desk.decide(Role::Moderator);
        assert_eq!(desk.step(), Step::Decide);
        assert!(!desk.left_hide());
        assert_eq!(desk.form().unwrap().action(), Some(Action::Ban));
        desk.review();
        assert!(desk.confirm().is_some());
    }

    #[test]
    fn a_message_that_is_gone_ends_the_question() {
        let mut desk = to_hide();
        let sent = desk.hide().unwrap();
        assert_eq!(desk.message_hidden(sent.n, Ok(MessageState::Gone)), None);
        assert_eq!((desk.step(), desk.problem()), (Step::Report, None));
        assert_eq!(message_of(&desk), Some(MessageState::Gone));
    }

    #[test]
    fn a_refusal_stays_in_the_window() {
        for (why, key) in [
            (ModError::OwnAccount, "mod-error-own-account"),
            (ModError::TargetIsOwner, "mod-error-target-owner"),
            (ModError::TargetIsModerator, "mod-error-target-moderator"),
            (ModError::NoHoldKey, "mod-hide-no-key"),
            (ModError::NotFound, "mod-error-not-found"),
            (ModError::Refused, "mod-error-refused"),
        ] {
            let mut desk = to_hide();
            let sent = desk.hide().unwrap();
            assert_eq!(desk.message_hidden(sent.n, Err(why)), None, "{why:?}");
            assert_eq!((desk.step(), desk.problem()), (Step::Hide, Some(key)));
            assert!(!desk.sending());
            assert_eq!(message_of(&desk), Some(MessageState::Shown));
            // Pressed again, the error goes while it is sent.
            let sent = desk.hide().unwrap();
            assert_eq!(desk.problem(), None);
            desk.message_hidden(sent.n, Ok(MessageState::Hidden));
            assert_eq!(message_of(&desk), Some(MessageState::Hidden));
        }
        // An account that can no longer moderate sees nothing more.
        let mut desk = to_hide();
        let sent = desk.hide().unwrap();
        desk.message_hidden(sent.n, Err(ModError::NoRole));
        assert_eq!(desk.step(), Step::Ended(ModError::NoRole));
        assert_eq!(desk.report(), None);
    }

    #[test]
    fn without_an_answer_the_report_is_loaded_again_behind_the_window() {
        for why in [ModError::Offline, ModError::Busy, ModError::Broken] {
            let mut desk = to_hide();
            let sent = desk.hide().unwrap();
            let ask = asked_again(desk.message_hidden(sent.n, Err(why)));
            assert_eq!(ask.id, 2);
            let in_window = (Step::Hide, Some(why.key()));
            assert_eq!((desk.step(), desk.problem()), in_window);
            assert!(!desk.sending(), "it can be pressed again");
            // It had worked: the window stays with its error, and the report
            // behind it is the new one.
            let hidden = ReportDetail {
                message: Some(MessageState::Hidden),
                ..report(2)
            };
            assert_eq!(desk.report_came(ask.n, Ok(hidden)), None);
            assert_eq!((desk.step(), desk.problem()), in_window);
            assert_eq!(message_of(&desk), Some(MessageState::Hidden));
            // Pressed again, the server says yes again.
            let mut retried = desk.clone();
            let sent = retried.hide().unwrap();
            retried.message_hidden(sent.n, Ok(MessageState::Hidden));
            assert_eq!(retried.step(), Step::Report);
            // Or left: the report shows what became of the message.
            desk.back();
            assert_eq!(desk.step(), Step::Report);
            assert_eq!(message_of(&desk), Some(MessageState::Hidden));
        }
        // With no connection the report does not come either: nothing changes.
        let mut desk = to_hide();
        let sent = desk.hide().unwrap();
        let ask = asked_again(desk.message_hidden(sent.n, Err(ModError::Offline)));
        let before = message_of(&desk);
        assert_eq!(desk.report_came(ask.n, Err(ModError::Offline)), None);
        assert_eq!(desk.problem(), Some("mod-error-offline"));
        assert_eq!((desk.step(), message_of(&desk)), (Step::Hide, before));
    }

    #[test]
    fn a_late_answer_about_a_message_changes_nothing() {
        // The answer of the hiding, once the panel was closed or shows
        // another report.
        let mut desk = to_hide();
        let sent = desk.hide().unwrap();
        desk.taken_over();
        let closed = desk.clone();
        desk.message_hidden(sent.n, Ok(MessageState::Hidden));
        assert_eq!(desk, closed);
        desk.open();
        let ask = desk.open_report(3);
        desk.report_came(ask.n, Ok(with_message(3)));
        let third = desk.clone();
        desk.message_hidden(sent.n, Ok(MessageState::Hidden));
        assert_eq!(desk, third);

        // The report loaded again, once another one is open.
        let mut desk = to_hide();
        let sent = desk.hide().unwrap();
        let old = asked_again(desk.message_hidden(sent.n, Err(ModError::Offline)));
        desk.back();
        desk.back();
        let ask = desk.open_report(3);
        desk.report_came(old.n, Ok(with_message(2)));
        assert_eq!(desk.report(), Some(&Opened::Loading));
        desk.report_came(ask.n, Ok(with_message(3)));
        assert_eq!(desk.at(), Some(3));

        // And one from before a second try that worked: "shown" is old news.
        let mut desk = to_hide();
        let sent = desk.hide().unwrap();
        let old = asked_again(desk.message_hidden(sent.n, Err(ModError::Broken)));
        let sent = desk.hide().unwrap();
        desk.message_hidden(sent.n, Ok(MessageState::Hidden));
        desk.report_came(old.n, Ok(with_message(2)));
        assert_eq!(message_of(&desk), Some(MessageState::Hidden));
    }

    #[test]
    fn a_held_message_is_hidden_by_an_owner() {
        let mut desk = on_held();
        let ask = desk.open_held_report(2);
        let held = ReportDetail {
            message: Some(MessageState::Shown),
            ..held_report(2)
        };
        desk.report_came(ask.n, Ok(held));
        desk.ask_hide(Some(Role::Moderator));
        assert_eq!(desk.step(), Step::Report);
        desk.ask_hide(OWNER);
        let sent = desk.hide().unwrap();
        assert_eq!(desk.message_hidden(sent.n, Ok(MessageState::Hidden)), None);
        assert_eq!(desk.origin(), Origin::Held);
        assert_eq!(message_of(&desk), Some(MessageState::Hidden));
        assert_eq!(held_ids(&desk), [1, 2, 3], "it stays held");
    }

    #[test]
    fn a_held_report_that_does_not_open_says_why() {
        for (why, key) in [
            (ModError::NoHoldKey, "mod-held-no-key"),
            (ModError::CannotOpen, "mod-held-cannot-open"),
        ] {
            let mut desk = on_held();
            let ask = desk.open_held_report(2);
            assert_eq!(desk.report_came(ask.n, Err(why)), None);
            assert_eq!((desk.step(), desk.problem()), (Step::Held, Some(key)));
            assert_eq!(held_ids(&desk), [1, 2, 3], "it stays held");
        }
        let mut desk = on_held();
        let ask = desk.open_held_report(2);
        assert!(restarts_held(
            desk.report_came(ask.n, Err(ModError::NotFound))
        ));
        assert_eq!((desk.step(), held_ids(&desk)), (Step::Held, vec![1, 3]));
        assert_eq!(desk.take_notice(), Some("mod-held-not-found".into()));
        // Without a connection it can be tried again.
        let mut desk = on_held();
        let ask = desk.open_held_report(2);
        desk.report_came(ask.n, Err(ModError::Offline));
        assert_eq!(desk.report(), Some(&Opened::Failed(ModError::Offline)));
        assert_eq!(desk.reopen().map(|ask| ask.id), Some(2));
        assert_eq!(desk.origin(), Origin::Held);
    }

    /// The owner decides without releasing: the report stays held, and the
    /// list has its new status at once.
    #[test]
    fn a_held_report_is_decided_where_it_is() {
        for (action, status) in [
            (Action::Ban, ReportStatus::Acted),
            (Action::ResetName, ReportStatus::Acted),
            (Action::Dismiss, ReportStatus::Dismissed),
        ] {
            let mut desk = on_held_report();
            write_ban(&mut desk);
            desk.edit(|form| form.choose(action));
            desk.edit(|form| form.choose_length(SanctionLength::Days7));
            desk.review();
            let sent = desk.confirm().unwrap();
            assert!(restarts_held(desk.decided(sent.n, Ok(()))));
            assert_eq!((desk.step(), desk.at()), (Step::Held, Some(2)));
            assert_eq!(held_ids(&desk), [1, 2, 3]);
            assert_eq!(desk.held.rows()[1].status, status);
            assert_eq!(ids(&desk.queue), [1, 2, 3], "not a matter of the queue");
            assert_eq!(desk.take_notice(), Some("mod-decided".into()));
        }
        // One already decided has nothing to decide.
        let mut desk = on_held();
        let ask = desk.open_held_report(2);
        let decided = ReportDetail {
            status: ReportStatus::Dismissed,
            ..held_report(2)
        };
        desk.report_came(ask.n, Ok(decided));
        desk.decide(Role::Owner);
        assert_eq!(desk.step(), Step::Report);
    }

    #[test]
    fn a_refused_decision_of_a_held_report_goes_back_to_the_held_ones() {
        for (why, key, left) in [
            (
                ModError::AlreadyDecided,
                "mod-held-already-decided",
                vec![1, 2, 3],
            ),
            (ModError::NotFound, "mod-held-not-found", vec![1, 3]),
        ] {
            let mut desk = on_held_report();
            write_ban(&mut desk);
            desk.review();
            let sent = desk.confirm().unwrap();
            assert!(restarts_held(desk.decided(sent.n, Err(why))));
            assert_eq!((desk.step(), held_ids(&desk)), (Step::Held, left));
            assert_eq!(desk.take_notice(), Some(key.into()));
        }
        // The account is gone: only a dismissal is left, and the form says so.
        let mut desk = on_held_report();
        write_ban(&mut desk);
        desk.review();
        let sent = desk.confirm().unwrap();
        assert_eq!(desk.decided(sent.n, Err(ModError::AccountGone)), None);
        let form = desk.form().unwrap();
        assert_eq!(form.error, Some("mod-account-gone"));
        assert_eq!(form.actions(), [Action::Dismiss]);
    }

    /// What was written about a held report shows for no other, and waits for
    /// it in whichever list it is.
    #[test]
    fn a_held_draft_never_shows_for_another_report() {
        let mut desk = on_held_report();
        write_ban(&mut desk);
        desk.back();
        desk.ask_hold(OWNER);
        let sent = desk.hold().unwrap();
        desk.held_changed(sent.n, Ok(()));
        let ask = desk.open_held_report(3);
        desk.report_came(ask.n, Ok(held_report(3)));
        desk.decide(Role::Owner);
        assert_eq!(desk.form(), Some(&Form::new(Role::Owner, false)));
        desk.back();
        desk.back();
        // Released, it is in the queue again.
        desk.back();
        decide_again(&mut desk, Role::Owner, 2);
        assert_eq!(desk.form().unwrap().draft(), Ok(ban_7_days()));

        // The same from the queue to the held ones.
        let mut desk = with_queue();
        let ask = desk.open_report(2);
        desk.report_came(ask.n, Ok(report(2)));
        write_ban(&mut desk);
        desk.back();
        desk.ask_hold(OWNER);
        let sent = desk.hold().unwrap();
        desk.held_changed(sent.n, Ok(()));
        let page = desk.open_held(OWNER).unwrap();
        desk.held_came(page.n, Ok(vec![kept(2)]));
        let ask = desk.open_held_report(2);
        desk.report_came(ask.n, Ok(held_report(2)));
        desk.decide(Role::Owner);
        assert_eq!(desk.form().unwrap().draft(), Ok(ban_7_days()));
    }

    /// The warning is that of the row in the list, and not of an old one: a
    /// decision that came after it starts a new period.
    #[test]
    fn a_release_that_deletes_says_so() {
        let mut desk = on_held_report();
        assert_eq!(desk.release_warning(), None);
        desk.held.change(2, |row| row.release_deletes = true);
        assert_eq!(desk.release_warning(), Some("mod-release-deletes-open"));
        // The report on the screen is already decided: the row is old.
        let ask = desk.open_held_report(2);
        let decided = ReportDetail {
            status: ReportStatus::Acted,
            ..held_report(2)
        };
        desk.report_came(ask.n, Ok(decided));
        assert_eq!(desk.release_warning(), None);
        desk.held.change(2, |row| row.status = ReportStatus::Acted);
        assert_eq!(desk.release_warning(), Some("mod-release-deletes"));
        // A report that is not in the list yet.
        desk.held.remove(2);
        assert_eq!(desk.release_warning(), None);
    }

    /// A decision starts a new period, but not for a reporter who is gone:
    /// until the refresh tells, no warning says either.
    #[test]
    fn after_a_decision_the_refresh_says_what_a_release_does() {
        let sent_with = |answer| {
            let mut desk = on_held_report();
            desk.held.change(2, |row| row.release_deletes = true);
            write_ban(&mut desk);
            desk.review();
            let sent = desk.confirm().unwrap();
            let ask = desk.decided(sent.n, answer);
            (desk, ask)
        };
        for (deletes, warning) in [(true, Some("mod-release-deletes")), (false, None)] {
            let (mut desk, ask) = sent_with(Ok(()));
            let Some(Ask::Held(page)) = ask else {
                panic!("the held reports are asked for again");
            };
            let ask = desk.open_held_report(2);
            let decided = ReportDetail {
                status: ReportStatus::Acted,
                ..held_report(2)
            };
            desk.report_came(ask.n, Ok(decided));
            assert_eq!(desk.release_warning(), None, "not known yet");
            let row = HeldSummary {
                status: ReportStatus::Acted,
                release_deletes: deletes,
                ..kept(2)
            };
            desk.held_came(page.n, Ok(vec![row]));
            assert_eq!(desk.release_warning(), warning);
        }
        // Whether the decision was stored is not known.
        let (mut desk, _) = sent_with(Err(ModError::Offline));
        desk.back();
        assert_eq!(desk.step(), Step::Report);
        assert_eq!(desk.release_warning(), None);
    }

    /// The role is gone while a held report is open: nothing of it stays.
    #[test]
    fn a_lost_role_empties_the_held_reports() {
        for why in [ModError::NoRole, ModError::SignedOut, ModError::Terms] {
            let mut desk = to_release();
            let sent = desk.hold().unwrap();
            assert_eq!(desk.held_changed(sent.n, Err(why)), None);
            assert_eq!(desk.step(), Step::Ended(why));
            assert_eq!((desk.held.rows().len(), desk.report()), (0, None));
        }
    }

    // ---- The answers ----

    /// Each refusal has its own words, and only a lost connection says there
    /// is none.
    #[test]
    fn every_refusal_has_its_text() {
        for lang in BOTH {
            let mut seen = Vec::new();
            for error in ModError::ALL {
                let text = t(lang, error.key());
                assert_ne!(text, error.key(), "missing for {lang:?}");
                assert!(!seen.contains(&text), "{error:?} says the same: {text}");
                let lower = text.to_lowercase();
                let offline = lower.contains("no connection") || lower.contains("sem conexão");
                assert_eq!(offline, error == ModError::Offline, "{error:?}: {text}");
                seen.push(text);
            }
        }
    }

    // ---- The texts ----

    /// How things went, as the page's notice says it.
    #[test]
    fn a_notice_is_a_finished_text_with_its_mark() {
        let decided = Outcome::from("mod-already-decided").notice();
        assert_eq!(
            decided.text(Lang::En),
            "Someone else already decided this report. The queue was updated."
        );
        assert_eq!(decided.text(Lang::Pt), t(Lang::Pt, "mod-already-decided"));
        assert!(!decided.done);
        // One about the team says the name.
        let added = Outcome {
            name: Some("Ana".to_string()),
            ..Outcome::from("mod-team-added")
        };
        assert_eq!(added.notice().text(Lang::En), "Ana is now a moderator.");
        assert!(added.notice().done);
        // One about a held report says its number.
        for (key, text, done) in [
            ("mod-held-done", "Report 37 is held.", true),
            ("mod-released-done", "Report 37 was released.", false),
        ] {
            let notice = Outcome::of_report(key, 37).notice();
            assert_eq!(notice.text(Lang::En), text);
            assert_eq!(notice.done, done, "{key}");
        }
    }

    #[test]
    fn counts_of_none_one_and_more() {
        for (count, pt, en) in [
            (
                0,
                "Nenhuma denúncia dessa pessoa arquivada em 30 dias",
                "None of their reports dismissed in 30 days",
            ),
            (
                1,
                "1 denúncia dessa pessoa arquivada em 30 dias",
                "1 of their reports dismissed in 30 days",
            ),
            (
                2,
                "2 denúncias dessa pessoa arquivadas em 30 dias",
                "2 of their reports dismissed in 30 days",
            ),
        ] {
            assert_eq!(dismissed_text(Lang::Pt, count), pt);
            assert_eq!(dismissed_text(Lang::En, count), en);
        }
        for (days, pt, en) in [
            (0, "Conta criada hoje", "Account created today"),
            (1, "Conta criada há 1 dia", "Account created 1 day ago"),
            (12, "Conta criada há 12 dias", "Account created 12 days ago"),
        ] {
            assert_eq!(age_text(Lang::Pt, days), pt);
            assert_eq!(age_text(Lang::En, days), en);
        }
    }

    #[test]
    fn a_report_is_dated_in_the_minute_it_was_made() {
        let clock = |at| clock_from((2026, 12, 20))(at);
        let at = 18 * 3600 + 42 * 60 + 59;
        assert_eq!(when_text(Lang::En, at, at, clock), "Dec\u{a0}20 · 18:42");
        assert_eq!(when_text(Lang::Pt, at, at, clock), "20/12 · 18:42");
        assert_eq!(day_text(Lang::En, at, at, clock), "Dec\u{a0}20");
        assert_eq!(day_text(Lang::Pt, at, at, clock), "20/12");
    }

    #[test]
    fn a_past_sanction_says_its_days() {
        let clock = || clock_from((2026, 12, 20));
        let week = period_text(Lang::En, 0, 7 * 86_400, 0, clock());
        // No plain space, and no dash a line could break after.
        assert_eq!(week, "Dec\u{a0}20\u{2060}–\u{2060}Dec\u{a0}27");
        assert_eq!(
            period_text(Lang::Pt, 0, 7 * 86_400, 0, clock()),
            "20/12\u{2060}–\u{2060}27/12"
        );
        assert_eq!(period_text(Lang::En, 0, 3_600, 0, clock()), "Dec\u{a0}20");
    }

    /// "Try again" is offered only where it may help.
    #[test]
    fn only_a_passing_error_can_be_tried_again() {
        let passing = ModError::ALL.into_iter().filter(|error| error.may_pass());
        assert_eq!(
            Vec::from_iter(passing),
            [ModError::Offline, ModError::Busy, ModError::Broken]
        );
    }

    #[test]
    fn a_person_without_a_name_or_an_account_has_words() {
        let mut shown = report(1);
        assert_eq!(Person::of(&shown).text(Lang::En), "Ana");
        shown.reported.as_mut().unwrap().name = String::new();
        assert_eq!(Person::of(&shown).text(Lang::En), "Unnamed account");
        shown.reported = None;
        assert_eq!(Person::of(&shown).text(Lang::En), "deleted account");
        assert_eq!(Person::of(&shown).text(Lang::Pt), "conta excluída");
    }
}
