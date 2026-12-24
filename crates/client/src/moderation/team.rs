//! The moderators, for the owner: the list, adding one by GitHub login, and
//! removing one.

use lambdaria_shared::moderation::{AppointRequest, ModeratorView};

use super::ModError;
use super::pages::{Page, Pages, Row};

impl Row for ModeratorView {
    /// The server sends all of them at once: no page is ever full.
    const PAGE: usize = usize::MAX;
    /// The handle: the only thing that tells two of the same name apart.
    type Id = String;
    /// There is no second page.
    type After = ();

    fn id(&self) -> String {
        self.handle.clone()
    }

    fn after(&self) {}
}

impl Page<()> {
    pub fn url(self, base: &str) -> String {
        format!("{base}/mod/moderators")
    }
}

/// The "Moderators" tab.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Team {
    pub list: Pages<ModeratorView>,
    /// What is typed, kept in the request itself: its `Debug` leaves the
    /// login out, so it reaches no log from here either.
    pub(super) request: AppointRequest,
    /// The name of the account that the login names, from the preview.
    pub(super) found: Option<String>,
    /// The moderator to be removed.
    pub(super) leaving: Option<ModeratorView>,
}

impl Default for Team {
    fn default() -> Team {
        Team {
            list: Pages::default(),
            request: AppointRequest {
                login: String::new(),
                confirm: false,
            },
            found: None,
            leaving: None,
        }
    }
}

impl Team {
    pub fn login(&self) -> &str {
        &self.request.login
    }

    /// Whom "Add" would appoint, as the preview named them.
    pub fn found(&self) -> Option<&str> {
        self.found.as_deref()
    }

    /// Whom "Remove" is about.
    pub fn leaving(&self) -> Option<&ModeratorView> {
        self.leaving.as_ref()
    }

    /// Everything goes, but the number of the last request for the list.
    pub(super) fn clear(&mut self) {
        let mut list = std::mem::take(&mut self.list);
        list.clear();
        *self = Team {
            list,
            ..Team::default()
        };
    }
}

/// The Fluent key of why an account was not found or appointed. The general
/// texts of these two speak of a report.
fn refusal_key(error: ModError) -> Option<&'static str> {
    match error {
        ModError::OwnAccount => Some("mod-team-own"),
        ModError::TargetIsOwner => Some("mod-team-owner"),
        _ => None,
    }
}

/// Why the login could not be looked up. Nothing was to be stored.
pub(super) fn find_error(error: ModError) -> &'static str {
    refusal_key(error).unwrap_or(error.key())
}

/// Why the account was not appointed, or may have been.
pub(super) fn add_error(error: ModError) -> &'static str {
    refusal_key(error).unwrap_or(error.change_key())
}

/// Why the moderator was not removed, or may have been.
pub(super) fn remove_error(error: ModError) -> &'static str {
    match error {
        ModError::NotFound => "mod-team-gone",
        error => error.change_key(),
    }
}
