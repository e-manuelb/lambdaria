//! The account API over HTTP (ADR 023): `GET /me`, `POST /me/profile`,
//! `POST /me/name` (a new name after a reset, M9 Task 15), `POST /me/terms`
//! (new terms accepted, M9 Task 19), and the profile's
//! calls (M2 Task 18): `POST /auth/logout`,
//! `GET /me/export`, `POST /me/delete`, `GET /me/blocks` and
//! `POST /me/blocks/{handle}/remove`; and build mode's project screen
//! (M4.5 Task 10): `GET /me/build` and `POST /me/build/{link, check,
//! unlink, visibility}`; and the moderation's calls (M9 Tasks 11, 12 and
//! 14), whose answers `mod_common.rs` reads: a player's own `POST /me/appeal`,
//! `GET /me/reports` and `POST /me/reports/seen`. The panel's, under `/mod`,
//! are in `ui/moderation/requests.rs`.
//!
//! The request and response types and every decision about an answer
//! (which screen, which error text) are plain Rust, tested on the host. The
//! `browser` module at the bottom is a thin `fetch` wrapper that sends the
//! session cookie (`credentials: include`).
//!
//! The server's own error texts never reach the screen: an answer is read
//! only for its status and, at most, a stable `reason` code, which maps to
//! a Fluent key here.

use lambdaria_shared::Lang;
use lambdaria_shared::account::{
    MAX_DISPLAY_NAME_CHARS, MIN_DISPLAY_NAME_CHARS, NameError, TERMS_VERSION, Track,
};
use lambdaria_shared::build::{
    BuildProfile, BuildScreen, CheckRefused, IncidentOffer, LinkRefused, OfferRefused, ProjectView,
};
use lambdaria_shared::content::Track as ContentTrack;
use lambdaria_shared::moderation::{
    AppealRequest, OwnAppeal, OwnReport, OwnSanction, Role, SeenRequest,
};
use lambdaria_shared::protocol::{Look, RoomKind, RoomName};
use lambdaria_shared::study::ClaimResult;
use lambdaria_shared::world::{Place, track_set_by};
use serde::{Deserialize, Serialize};

/// The account API's address, from the game server's WebSocket address:
/// `wss://host/ws` gives `https://host`, `ws://127.0.0.1:8080/ws` gives
/// `http://127.0.0.1:8080`. The deploy needs no extra setting.
pub fn api_base(ws_url: &str) -> String {
    // Book ch. 6 (match on nested patterns): `split_once` returns
    // `Some((scheme, rest))` when the URL has a `://`, and each arm matches
    // a scheme inside it; without one the whole text is taken as the host.
    let (scheme, rest) = match ws_url.split_once("://") {
        Some(("wss", rest)) => ("https", rest),
        Some(("ws", rest)) => ("http", rest),
        Some((other, rest)) => (other, rest),
        None => ("http", ws_url),
    };
    // The host (and port) ends at the first `/`, `?` or `#`.
    let host = rest.split(['/', '?', '#']).next().unwrap_or_default();
    format!("{scheme}://{host}")
}

/// Where the GitHub button sends the browser: the server's login start,
/// with the 16+ confirmation and the language picked on the entry screen.
pub fn github_start_url(base: &str, lang: Lang) -> String {
    format!("{base}/auth/github/start?age=1&lang={}", lang.tag())
}

/// The signed-in account, as `GET /me` (and `POST /me/profile`,
/// `POST /me/name` and `POST /me/terms`) send it.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Me {
    /// The user name at GitHub, from which the first-login card suggests a
    /// display name.
    pub login: String,
    /// The display name, once the profile is done.
    pub name: Option<String>,
    /// The account's language (`pt` or `en`), once the profile is done.
    pub lang: Option<String>,
    /// The account's track (`java`, `js-ts`, ...), once the profile is
    /// done: the catalog puts it after the core, and the lessons show its
    /// code variant (M3 Task 15). `default`: an older server sends none.
    #[serde(default)]
    pub track: Option<String>,
    /// The first-login profile is still to do.
    pub needs_profile: bool,
    /// The profile is done, but with an older version of the terms (M9 Task
    /// 19): until the player accepts the new one, the server takes them for a
    /// guest. An older server sends none.
    #[serde(default)]
    pub needs_terms: bool,
    /// The ban and the mute in force (M9). A banned account is answered
    /// too, so the player learns why. An older server sends neither.
    #[serde(default)]
    pub ban: Option<OwnSanction>,
    #[serde(default)]
    pub mute: Option<OwnSanction>,
    /// The account's role, if it moderates (M9 Task 11): the menu then shows
    /// the moderation panel. It only decides what is drawn: the server checks
    /// the role again in every request. An older server sends none.
    #[serde(default)]
    pub role: Option<Role>,
    /// The account's own appeals (M9 Task 14). An older server sends none.
    #[serde(default)]
    pub appeals: Vec<OwnAppeal>,
    /// How many of the account's reports have an answer it has not seen.
    #[serde(default)]
    pub reports_news: u32,
    /// The moderator's message, while the name is a neutral one that a reset
    /// gave (M9 Task 15). An older server sends none.
    #[serde(default)]
    pub name_reset: Option<String>,
}

impl Me {
    /// The account's language, if it has a known one.
    pub fn lang(&self) -> Option<Lang> {
        self.lang.as_deref().and_then(Lang::from_tag)
    }

    /// The account's track, if it has a known one.
    pub fn track(&self) -> Option<Track> {
        self.track.as_deref().and_then(Track::from_id)
    }
}

/// What `GET /me` said.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MeAnswer {
    // Book ch. 15 (Box): an enum is as big as its largest variant. The
    // account lives on the heap, so passing an answer around stays cheap.
    SignedIn(Box<Me>),
    /// No session. `login_available` says whether the GitHub login works on
    /// this server.
    SignedOut {
        login_available: bool,
    },
}

/// The body of `/me`'s 401.
#[derive(Debug, Deserialize)]
struct SignedOutBody {
    login_available: bool,
}

/// Why a request did not give a usable answer.
// Book ch. 9 (own error type): the ways a request can fail are a small
// enum, so callers `match` on them instead of reading error messages.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ApiError {
    /// No answer at all: offline, the server is down, or CORS refused it.
    Network,
    /// An answer with a status this request does not expect.
    Status(u16),
    /// The status was fine but the body was not the expected JSON.
    BadBody,
}

/// Reads the answer of `GET /me`.
pub fn me_answer(status: u16, body: &str) -> Result<MeAnswer, ApiError> {
    match status {
        // Book ch. 9 (`map_err` and `?`): a body that does not parse becomes
        // `BadBody`, and `?` returns it at once.
        200 => Ok(MeAnswer::SignedIn(
            serde_json::from_str(body).map_err(|_| ApiError::BadBody)?,
        )),
        401 => {
            // An older server may send no body: then login is taken as
            // available, and the GitHub button finds out for itself.
            let login_available = serde_json::from_str::<SignedOutBody>(body)
                .map_or(true, |body| body.login_available);
            Ok(MeAnswer::SignedOut { login_available })
        }
        other => Err(ApiError::Status(other)),
    }
}

/// The body of `POST /me/profile`.
#[derive(Debug, Serialize)]
pub struct ProfileForm<'a> {
    pub name: &'a str,
    pub lang: &'a str,
    pub track: &'a str,
    /// The terms version the player accepted.
    pub accept_terms: &'a str,
    /// The look the player put together. Left out for a player asked again:
    /// the server keeps the one they have.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub look: Option<Look>,
}

/// The JSON body of a profile with these choices, accepting the current
/// terms.
pub fn profile_body(name: &str, lang: Lang, track: Track, look: Option<Look>) -> String {
    let form = ProfileForm {
        name,
        lang: lang.tag(),
        track: track.id(),
        accept_terms: TERMS_VERSION,
        look,
    };
    serde_json::to_string(&form).expect("a struct of strings always serializes")
}

/// The body of `POST /me/name`.
#[derive(Debug, Serialize)]
struct NameForm<'a> {
    name: &'a str,
}

/// The JSON body of a new display name.
pub fn name_body(name: &str) -> String {
    serde_json::to_string(&NameForm { name }).expect("a struct of strings always serializes")
}

/// The body of `POST /me/look`.
#[derive(Debug, Serialize)]
struct LookForm {
    look: Look,
}

/// The JSON body of a new look.
pub fn look_body(look: Look) -> String {
    serde_json::to_string(&LookForm { look }).expect("a struct of numbers always serializes")
}

/// Why `POST /me/look` did not save, as the player is told.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LookRefusal {
    /// Too soon after the last one (429).
    Wait,
    /// No answer from the server, or none in time.
    Network,
    /// The session is gone (401): sign in again.
    SignedOut,
    /// Anything else, which the player cannot help.
    Other,
}

/// Reads the answer of `POST /me/look`: its status, or why there was none.
pub fn look_answer(answer: Result<u16, ApiError>) -> Result<(), LookRefusal> {
    // Book ch. 6 (match): the whole table of answers in one place.
    match answer {
        Ok(200..=299) => Ok(()),
        Ok(401) => Err(LookRefusal::SignedOut),
        Ok(429) => Err(LookRefusal::Wait),
        Err(ApiError::Network) => Err(LookRefusal::Network),
        _ => Err(LookRefusal::Other),
    }
}

/// The body of `POST /me/terms`.
#[derive(Debug, Serialize)]
struct TermsBody {
    version: &'static str,
}

/// The JSON body that accepts the terms this client was built with: the
/// ones its page shows. The server refuses any other version than its own.
pub fn terms_body() -> String {
    let body = TermsBody {
        version: TERMS_VERSION,
    };
    serde_json::to_string(&body).expect("a struct of strings always serializes")
}

/// Why `POST /me/profile`, `POST /me/name` or `POST /me/terms` did not save,
/// as the player is told.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProfileRefusal {
    /// The name breaks a rule, or the word filter caught it.
    Name(NameError),
    /// The terms version is not the current one.
    Terms,
    /// The account has no 16+ confirmation.
    Age,
    /// The account was banned since the page asked `/me`.
    Banned,
    /// The language is not one the server knows.
    Lang,
    /// The track is not one the server knows.
    Track,
    /// The session is gone (401): sign in again.
    SignedOut,
    /// No answer from the server.
    Network,
    /// Anything else: a bare 400, 415 or 422 from the body parser, a 5xx,
    /// a reason this client does not know. A client bug or a server fault,
    /// never the player's: a generic text.
    Unexpected,
}

/// The body of a profile refusal the server explains.
#[derive(Debug, Deserialize)]
struct RefusalBody {
    reason: String,
}

/// Maps the answer of a failed `POST /me/profile`, `POST /me/name` or
/// `POST /me/terms` to what the player is told. Only a JSON
/// `{"reason": ...}` with a known code is read; any other body (axum's
/// plain-text rejections, for one) is ignored.
pub fn profile_refusal(status: u16, body: &str) -> ProfileRefusal {
    match status {
        401 => ProfileRefusal::SignedOut,
        400 | 403 => {
            let Ok(refusal) = serde_json::from_str::<RefusalBody>(body) else {
                return ProfileRefusal::Unexpected;
            };
            // Book ch. 6 (match on strings): each known code has an arm;
            // the name codes come from `NameError` itself.
            match refusal.reason.as_str() {
                "terms" => ProfileRefusal::Terms,
                "age" => ProfileRefusal::Age,
                "banned" => ProfileRefusal::Banned,
                "lang" => ProfileRefusal::Lang,
                "track" => ProfileRefusal::Track,
                other => NameError::from_reason(other)
                    .map_or(ProfileRefusal::Unexpected, ProfileRefusal::Name),
            }
        }
        _ => ProfileRefusal::Unexpected,
    }
}

impl ProfileRefusal {
    /// The Fluent key of the text shown for this refusal.
    pub fn key(self) -> &'static str {
        match self {
            ProfileRefusal::Name(error) => name_error_key(error),
            ProfileRefusal::Terms => "profile-error-terms",
            ProfileRefusal::Age => "profile-error-age",
            ProfileRefusal::Banned => "sanction-ban-title",
            ProfileRefusal::Lang => "profile-error-lang",
            ProfileRefusal::Track => "profile-error-track",
            ProfileRefusal::SignedOut => "signed-out-expired",
            ProfileRefusal::Network => "profile-error-network",
            ProfileRefusal::Unexpected => "profile-error-generic",
        }
    }
}

/// The Fluent key that explains a name rule.
pub fn name_error_key(error: NameError) -> &'static str {
    match error {
        NameError::TooShort => "name-error-too-short",
        NameError::TooLong => "name-error-too-long",
        NameError::ControlChar => "name-error-control-char",
        NameError::DoubleSpace => "name-error-double-space",
        NameError::InvalidChar => "name-error-invalid-char",
        NameError::Filtered => "name-error-filtered",
    }
}

/// The numbers a name rule's text fills in (`$min`, `$max`).
pub const NAME_LIMITS: [(&str, i64); 2] = [
    ("min", MIN_DISPLAY_NAME_CHARS as i64),
    ("max", MAX_DISPLAY_NAME_CHARS as i64),
];

/// Reads the answer of `POST /me/progress/claim` (M3 Task 18): how many
/// receipts the server merged and ignored.
pub fn claim_answer(status: u16, body: &str) -> Result<ClaimResult, ApiError> {
    match status {
        200 => serde_json::from_str(body).map_err(|_| ApiError::BadBody),
        other => Err(ApiError::Status(other)),
    }
}

/// Where "Download my data" gets its file. It is fetched, never opened: a
/// refusal is told on the screen that asked, and the game stays.
pub fn export_url(base: &str) -> String {
    format!("{base}/me/export")
}

/// The player's data, ready to be saved.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExportFile {
    pub name: String,
    pub json: String,
}

/// Reads the answer of `GET /me/export`. The file has the name that
/// `disposition` gives, the server's `Content-Disposition`. The browser
/// hides that header from a page on another host than the server's; the file
/// itself says which account it is about, which is what the name is made of.
pub fn export_answer(
    status: u16,
    disposition: Option<&str>,
    json: String,
) -> Result<ExportFile, ApiError> {
    // Book ch. 5 (structs): only the field we need is described;
    // serde walks past the rest of the file without keeping it.
    #[derive(Deserialize)]
    struct Exported {
        account: ExportedAccount,
    }
    #[derive(Deserialize)]
    struct ExportedAccount {
        id: i64,
    }
    if status != 200 {
        return Err(ApiError::Status(status));
    }
    // Something on the way may answer 200 with a page of its own: that is
    // not the player's data, and is not saved as if it were.
    let file: Exported = serde_json::from_str(&json).map_err(|_| ApiError::BadBody)?;
    let name = disposition
        .and_then(file_name)
        .unwrap_or_else(|| format!("lambdaria-export-{}.json", file.account.id));
    Ok(ExportFile { name, json })
}

/// The file name in `attachment; filename="..."`.
fn file_name(disposition: &str) -> Option<String> {
    let (_, rest) = disposition.split_once("filename=\"")?;
    let (name, _) = rest.split_once('"')?;
    (!name.is_empty()).then(|| name.to_string())
}

/// The Fluent key for an export that did not come.
pub fn export_error_key(error: ApiError) -> &'static str {
    match error {
        ApiError::Network => "account-export-offline",
        ApiError::Status(401) => "account-export-signed-out",
        ApiError::Status(403) => "account-export-refused",
        ApiError::Status(503) => "account-export-busy",
        ApiError::Status(_) | ApiError::BadBody => "account-export-failed",
    }
}

/// Where a player's build-mode profile is, its incidents named in `lang`.
pub fn build_profile_url(base: &str, handle: u32, lang: Lang) -> String {
    format!("{base}/build/profile/{handle}?lang={}", lang.tag())
}

/// The body of `POST /me/delete`: the server refuses anything else.
pub const DELETE_BODY: &str = r#"{"confirm":true}"#;

/// Whether a muted or a blocked player.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum HiddenKind {
    Mute,
    Block,
}

/// One person the account muted or blocked, as `GET /me/blocks` lists
/// them. Only the name, the kind and the row's random handle are kept:
/// serde skips any other field, so no account id could reach the page.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct HiddenRow {
    /// `None` for an account that never finished its profile.
    pub name: Option<String>,
    pub kind: HiddenKind,
    /// Names the row in the undo request; never shown.
    pub handle: String,
}

/// Reads the answer of `GET /me/blocks`.
pub fn blocks_answer(status: u16, body: &str) -> Result<Vec<HiddenRow>, ApiError> {
    match status {
        200 => serde_json::from_str(body).map_err(|_| ApiError::BadBody),
        other => Err(ApiError::Status(other)),
    }
}

/// The address that undoes the row `handle`, or `None` when the handle is
/// not the shape the server gives (hex digits and dashes), so nothing
/// else can be put into the path.
pub fn remove_block_url(base: &str, handle: &str) -> Option<String> {
    is_handle(handle).then(|| format!("{base}/me/blocks/{handle}/remove"))
}

/// The same for removing the moderator `handle`.
pub fn remove_moderator_url(base: &str, handle: &str) -> Option<String> {
    is_handle(handle).then(|| format!("{base}/mod/moderators/{handle}/remove"))
}

/// Whether `handle` has the shape of the server's.
fn is_handle(handle: &str) -> bool {
    // Book ch. 13 (closures): `all` calls the closure on each byte and
    // stops at the first that is not a hex digit or a dash.
    !handle.is_empty() && handle.bytes().all(|b| b.is_ascii_hexdigit() || b == b'-')
}

/// The account's track after a `Welcome` to `room`, when that room says
/// the server switched it (M4 Task 8): the `Welcome` of an accepted sail
/// to a language track's island. `None` means "unchanged", as for the
/// plaza, an arena or a core island. It mirrors what the server already
/// stored for `/me`, by the same rule (`world::track_set_by`), so the
/// client needs no extra request; only an account's `Welcome` may be read
/// this way, since a guest's track is never stored.
pub fn track_after_welcome(room: &RoomName) -> Option<ContentTrack> {
    // Book ch. 6 (`if let` chains): an island room, with its island.
    if room.key == RoomKind::Island
        && let Some(island) = &room.place
    {
        return track_set_by(&Place::Island(island.clone()));
    }
    None
}

/// Reads the answer of `GET /me/build`: the linked projects and the
/// tracks that offer one.
pub fn build_answer(status: u16, body: &str) -> Result<BuildScreen, ApiError> {
    match status {
        200 => serde_json::from_str(body).map_err(|_| ApiError::BadBody),
        other => Err(ApiError::Status(other)),
    }
}

/// Reads the answer of `GET /build/profile/{handle}`: another player's
/// build-mode profile, or `None` when they have none to show (404: a
/// guest, or nobody online with that handle any more).
pub fn build_profile_answer(status: u16, body: &str) -> Result<Option<BuildProfile>, ApiError> {
    match status {
        200 => serde_json::from_str(body)
            .map(Some)
            .map_err(|_| ApiError::BadBody),
        404 => Ok(None),
        other => Err(ApiError::Status(other)),
    }
}

/// Why a link or a "Check my tests" gave no project view.
// Book ch. 6 (enums with data): the server's two refusal types and the
// plain failures are one type, so the screen has a single `match`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BuildRefusal {
    /// The link was refused (422, or 409 for "already linked").
    Link(LinkRefused),
    /// Reading CI was refused, or GitHub is busy (429, 503, 409).
    Check(CheckRefused),
    /// No usable answer: offline, or a status with no refusal in it.
    Failed(ApiError),
}

/// Reads the answer of `POST /me/build/link` and `POST /me/build/check`:
/// the project as it is now, or why not. A refusal comes as JSON with a
/// `kind`; the two refusal types use different kinds, so whichever parses
/// is the one the server sent.
pub fn project_answer(status: u16, body: &str) -> Result<ProjectView, BuildRefusal> {
    if status == 200 {
        return serde_json::from_str(body).map_err(|_| BuildRefusal::Failed(ApiError::BadBody));
    }
    // Book ch. 9 (`Result::ok` and `or_else`): each parse attempt becomes
    // an `Option`; the second is tried only when the first gave `None`.
    serde_json::from_str::<LinkRefused>(body)
        .ok()
        .map(BuildRefusal::Link)
        .or_else(|| {
            serde_json::from_str::<CheckRefused>(body)
                .ok()
                .map(BuildRefusal::Check)
        })
        .map_or(Err(BuildRefusal::Failed(ApiError::Status(status))), Err)
}

/// Why an offer (`POST /me/build/incident/offer`) gave no page.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OfferFailure {
    /// The server refused it, and said why.
    Refused(OfferRefused),
    /// No usable answer.
    Failed(ApiError),
}

/// Reads the answer of `POST /me/build/incident/offer`.
pub fn offer_answer(status: u16, body: &str) -> Result<IncidentOffer, OfferFailure> {
    if status == 200 {
        return serde_json::from_str(body).map_err(|_| OfferFailure::Failed(ApiError::BadBody));
    }
    // Book ch. 6 (match on `Result`): a body that is a refusal is one;
    // anything else (404 without a project, 500) has only its status.
    match serde_json::from_str(body) {
        Ok(refused) => Err(OfferFailure::Refused(refused)),
        Err(_) => Err(OfferFailure::Failed(ApiError::Status(status))),
    }
}

/// The body of `POST /me/build/incident/offer`: the project's track and
/// the incident's id.
pub fn offer_body(track: ContentTrack, id: &str) -> String {
    serde_json::json!({ "track": track, "id": id }).to_string()
}

/// The body of `POST /me/build/link`: the track and the pasted address,
/// as typed (the server reads it with `parse_repo_url`).
pub fn link_body(track: ContentTrack, url: &str) -> String {
    serde_json::json!({ "track": track, "url": url }).to_string()
}

/// The body of `POST /me/build/check` and `POST /me/build/unlink`.
pub fn track_body(track: ContentTrack) -> String {
    serde_json::json!({ "track": track }).to_string()
}

/// The body of `POST /me/build/visibility`.
pub fn visibility_body(track: ContentTrack, show: bool) -> String {
    serde_json::json!({ "track": track, "show": show }).to_string()
}

/// A call that answers with no body: any 2xx is done.
pub fn done(status: u16) -> Result<(), ApiError> {
    if (200..300).contains(&status) {
        Ok(())
    } else {
        Err(ApiError::Status(status))
    }
}

pub use browser::{
    accept_terms, build_post, build_project, claim_progress, delete_account, get_blocks, get_build,
    get_build_profile, get_export, get_me, get_own_reports, get_public, mark_reports_seen,
    moderate, offer_incident, remove_block, save_look, save_name, save_profile, send_appeal,
    sign_out,
};

/// The `fetch` calls. Not unit-tested: each one only moves bytes between
/// the browser and the pure functions above.
mod browser {
    use std::time::Duration;

    use leptos::prelude::{TimeoutHandle, set_timeout_with_handle};
    use wasm_bindgen::{JsCast, JsValue};
    use wasm_bindgen_futures::JsFuture;
    use web_sys::{AbortController, Request, RequestCredentials, RequestInit, Response};

    use crate::mod_common::{ModError, read, read_done};

    use super::{
        ApiError, AppealRequest, BuildProfile, BuildRefusal, BuildScreen, ClaimResult, DELETE_BODY,
        ExportFile, HiddenRow, IncidentOffer, Lang, LookRefusal, Me, MeAnswer, OfferFailure,
        OwnReport, ProfileRefusal, ProjectView, SeenRequest, blocks_answer, build_answer,
        build_profile_answer, claim_answer, done, export_answer, export_url, look_answer,
        me_answer, offer_answer, profile_refusal, project_answer, terms_body,
    };

    /// How long `GET /me` may take. The page starts with it, and a server
    /// that takes the call and never answers must not hold the player.
    const ME_LIMIT: Duration = Duration::from_secs(15);

    /// `GET {base}/me`. No answer within [`ME_LIMIT`] is `Network`, as if
    /// the server were down, so the callers ask again.
    pub async fn get_me(base: &str) -> Result<MeAnswer, ApiError> {
        let url = format!("{base}/me");
        let credentials = RequestCredentials::Include;
        let (status, body) = send("GET", &url, None, credentials, Some(ME_LIMIT)).await?;
        me_answer(status, &body)
    }

    /// `POST {base}/me/profile` with `body` (see `profile_body`). The
    /// account as it is now, or why it was refused.
    pub async fn save_profile(base: &str, body: &str) -> Result<Me, ProfileRefusal> {
        saved(request("POST", &format!("{base}/me/profile"), Some(body)).await)
    }

    /// `POST {base}/me/name` with `body` (see `name_body`). No answer within
    /// [`ME_LIMIT`] is `Network`: the form waits with both its buttons off.
    pub async fn save_name(base: &str, body: &str) -> Result<Me, ProfileRefusal> {
        let url = format!("{base}/me/name");
        let credentials = RequestCredentials::Include;
        saved(send("POST", &url, Some(body), credentials, Some(ME_LIMIT)).await)
    }

    /// `POST {base}/me/look` with `body` (see `look_body`). No answer within
    /// [`ME_LIMIT`] is `Network`: "Save look" is off while it waits.
    pub async fn save_look(base: &str, body: &str) -> Result<(), LookRefusal> {
        let url = format!("{base}/me/look");
        let credentials = RequestCredentials::Include;
        let answer = send("POST", &url, Some(body), credentials, Some(ME_LIMIT)).await;
        look_answer(answer.map(|(status, _)| status))
    }

    /// `POST {base}/me/terms`: the player accepted the current terms. No
    /// answer within [`ME_LIMIT`] is `Network`, as for a new name.
    pub async fn accept_terms(base: &str) -> Result<Me, ProfileRefusal> {
        let url = format!("{base}/me/terms");
        let credentials = RequestCredentials::Include;
        saved(
            send(
                "POST",
                &url,
                Some(&terms_body()),
                credentials,
                Some(ME_LIMIT),
            )
            .await,
        )
    }

    /// The account as the server saved it, or why it did not.
    fn saved(answer: Result<(u16, String), ApiError>) -> Result<Me, ProfileRefusal> {
        let (status, text) = answer.map_err(|_| ProfileRefusal::Network)?;
        if status != 200 {
            return Err(profile_refusal(status, &text));
        }
        serde_json::from_str(&text).map_err(|_| ProfileRefusal::Unexpected)
    }

    /// `POST {base}/auth/logout`: ends the session and clears the cookie.
    pub async fn sign_out(base: &str) -> Result<(), ApiError> {
        let (status, _) = request("POST", &format!("{base}/auth/logout"), None).await?;
        done(status)
    }

    /// `POST {base}/me/delete` with the confirmation: deletes the account.
    pub async fn delete_account(base: &str) -> Result<(), ApiError> {
        let url = format!("{base}/me/delete");
        let (status, _) = request("POST", &url, Some(DELETE_BODY)).await?;
        done(status)
    }

    /// `GET {base}/me/blocks`: the people the account muted or blocked.
    pub async fn get_blocks(base: &str) -> Result<Vec<HiddenRow>, ApiError> {
        let (status, body) = request("GET", &format!("{base}/me/blocks"), None).await?;
        blocks_answer(status, &body)
    }

    /// `POST {base}/me/progress/claim` with `body` (`receipts::claim_body`):
    /// a guest's receipts become the signed-in account's progress.
    pub async fn claim_progress(base: &str, body: &str) -> Result<ClaimResult, ApiError> {
        let url = format!("{base}/me/progress/claim");
        let (status, text) = request("POST", &url, Some(body)).await?;
        claim_answer(status, &text)
    }

    /// `POST` to an undo address from `remove_block_url`.
    pub async fn remove_block(url: &str) -> Result<(), ApiError> {
        let (status, _) = request("POST", url, None).await?;
        done(status)
    }

    /// `GET {base}/me/build`: the project screen.
    pub async fn get_build(base: &str) -> Result<BuildScreen, ApiError> {
        let (status, body) = request("GET", &format!("{base}/me/build"), None).await?;
        build_answer(status, &body)
    }

    /// `GET {base}/build/profile/{handle}?lang=`: the build-mode profile of
    /// the player whose card shows `handle` (their player id, ADR 027), its
    /// incidents named in `lang`.
    pub async fn get_build_profile(
        base: &str,
        handle: u32,
        lang: Lang,
    ) -> Result<Option<BuildProfile>, ApiError> {
        let url = super::build_profile_url(base, handle, lang);
        let (status, body) = request("GET", &url, None).await?;
        build_profile_answer(status, &body)
    }

    /// `POST {base}/me/build/{route}` (`"link"` or `"check"`) with `body`:
    /// the project's new view, or why not.
    pub async fn build_project(
        base: &str,
        route: &str,
        body: &str,
    ) -> Result<ProjectView, BuildRefusal> {
        let url = format!("{base}/me/build/{route}");
        let (status, text) = request("POST", &url, Some(body))
            .await
            .map_err(BuildRefusal::Failed)?;
        project_answer(status, &text)
    }

    /// `POST {base}/me/build/incident/offer` with `body` (`offer_body`):
    /// GitHub's new-issue page for that incident, or why not.
    pub async fn offer_incident(base: &str, body: &str) -> Result<IncidentOffer, OfferFailure> {
        let url = format!("{base}/me/build/incident/offer");
        let (status, text) = request("POST", &url, Some(body))
            .await
            .map_err(OfferFailure::Failed)?;
        offer_answer(status, &text)
    }

    /// `POST {base}/me/build/{route}` (`"unlink"` or `"visibility"`) with
    /// `body`: answers with no body.
    pub async fn build_post(base: &str, route: &str, body: &str) -> Result<(), ApiError> {
        let url = format!("{base}/me/build/{route}");
        let (status, _) = request("POST", &url, Some(body)).await?;
        done(status)
    }

    /// How long a request of the moderation may take. Past it the page says
    /// so, and does not leave a button busy for ever.
    const MOD_LIMIT: Duration = Duration::from_secs(15);

    /// `POST {base}/me/appeal`: the player's own appeal, also of a banned one.
    pub async fn send_appeal(base: &str, request: &AppealRequest) -> Result<(), ModError> {
        let url = format!("{base}/me/appeal");
        let body = serde_json::to_string(request).expect("an appeal always serializes");
        let (status, body) = moderate("POST", &url, Some(&body)).await?;
        read_done(status, &body)
    }

    /// `GET {base}/me/reports`: the reports the player made, newest first.
    pub async fn get_own_reports(base: &str) -> Result<Vec<OwnReport>, ModError> {
        let (status, body) = moderate("GET", &format!("{base}/me/reports"), None).await?;
        read(status, &body)
    }

    /// `POST {base}/me/reports/seen`: the player has read the answers of `ids`.
    pub async fn mark_reports_seen(base: &str, ids: Vec<i64>) -> Result<(), ModError> {
        let url = format!("{base}/me/reports/seen");
        let body = serde_json::to_string(&SeenRequest { ids }).expect("ids always serialize");
        let (status, body) = moderate("POST", &url, Some(&body)).await?;
        read_done(status, &body)
    }

    /// One request of the moderation, with the session cookie. The panel's own
    /// are in `ui/moderation/requests.rs`.
    pub async fn moderate(
        method: &str,
        url: &str,
        json: Option<&str>,
    ) -> Result<(u16, String), ApiError> {
        send(
            method,
            url,
            json,
            RequestCredentials::Include,
            Some(MOD_LIMIT),
        )
        .await
    }

    /// `GET url` without the session cookie, for the public content routes
    /// (M3 Task 15): their CORS answer allows no credentials, so a request
    /// that sent the cookie would be refused by the browser.
    pub async fn get_public(url: &str) -> Result<(u16, String), ApiError> {
        send("GET", url, None, RequestCredentials::Omit, None).await
    }

    /// Sends one request with the session cookie and reads the whole answer
    /// as text.
    // Book ch. 17 (async with wasm-bindgen-futures): `fetch` returns a
    // JavaScript `Promise`; `JsFuture` turns it into a Rust `Future`, so
    // `.await` waits for it without blocking the page's only thread.
    async fn request(
        method: &str,
        url: &str,
        json: Option<&str>,
    ) -> Result<(u16, String), ApiError> {
        // Send and accept cookies on this cross-origin call: the API lives
        // on the server's host, the page on the client's.
        send(method, url, json, RequestCredentials::Include, None).await
    }

    /// How long the export may take: the server gathers a whole account.
    const EXPORT_LIMIT: Duration = Duration::from_secs(60);

    /// `GET {base}/me/export`: the player's data as a file.
    pub async fn get_export(base: &str) -> Result<ExportFile, ApiError> {
        let url = export_url(base);
        let credentials = RequestCredentials::Include;
        // Kept until the end of the function: reading the body counts too.
        let (response, _limit) = open("GET", &url, None, credentials, Some(EXPORT_LIMIT)).await?;
        let name = response.headers().get("Content-Disposition").ok().flatten();
        let body = text_of(&response).await?;
        export_answer(response.status(), name.as_deref(), body)
    }

    /// Aborts a request when its time is up, unless dropped before.
    // Book ch. 15 (`Drop`): whichever way its owner returns, also through a
    // `?`, the timer goes with it.
    struct Limit(Option<TimeoutHandle>);

    impl Limit {
        fn start(controller: AbortController, after: Duration) -> Limit {
            Limit(set_timeout_with_handle(move || controller.abort(), after).ok())
        }
    }

    impl Drop for Limit {
        fn drop(&mut self) {
            if let Some(timer) = &self.0 {
                timer.clear();
            }
        }
    }

    /// Sends one request with `credentials` and reads the whole answer as
    /// text. Past `limit`, if any, the browser drops it.
    async fn send(
        method: &str,
        url: &str,
        json: Option<&str>,
        credentials: RequestCredentials,
        limit: Option<Duration>,
    ) -> Result<(u16, String), ApiError> {
        // Kept until the end of the function: reading the body counts too.
        let (response, _limit) = open(method, url, json, credentials, limit).await?;
        Ok((response.status(), text_of(&response).await?))
    }

    /// The whole body of an answer.
    async fn text_of(response: &Response) -> Result<String, ApiError> {
        let text = response.text().map_err(|_| ApiError::Network)?;
        let text = JsFuture::from(text).await.map_err(|_| ApiError::Network)?;
        Ok(text.as_string().unwrap_or_default())
    }

    /// Sends one request and waits for the start of its answer. The time
    /// goes on running for as long as the caller keeps the [`Limit`].
    async fn open(
        method: &str,
        url: &str,
        json: Option<&str>,
        credentials: RequestCredentials,
        limit: Option<Duration>,
    ) -> Result<(Response, Option<Limit>), ApiError> {
        let init = RequestInit::new();
        init.set_method(method);
        init.set_credentials(credentials);
        if let Some(json) = json {
            init.set_body(&JsValue::from_str(json));
        }
        let limit = match limit {
            Some(after) => {
                let controller = AbortController::new().map_err(|_| ApiError::Network)?;
                init.set_signal(Some(&controller.signal()));
                Some(Limit::start(controller, after))
            }
            None => None,
        };
        // Book ch. 9 (`?` with `map_err`): each browser call fails with a
        // JavaScript value; `map_err` turns it into our `ApiError`, and `?`
        // returns it to the caller at once.
        let request = Request::new_with_str_and_init(url, &init).map_err(|_| ApiError::Network)?;
        if json.is_some() {
            request
                .headers()
                .set("Content-Type", "application/json")
                .map_err(|_| ApiError::Network)?;
        }
        let window = web_sys::window().ok_or(ApiError::Network)?;
        // A rejected promise means no answer at all (offline, CORS, aborted).
        let response = JsFuture::from(window.fetch_with_request(&request))
            .await
            .map_err(|_| ApiError::Network)?;
        let response: Response = response.dyn_into().map_err(|_| ApiError::Network)?;
        Ok((response, limit))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn api_base_from_ws_url() {
        assert_eq!(
            api_base("wss://api-staging.lambdaria.dev/ws"),
            "https://api-staging.lambdaria.dev"
        );
        assert_eq!(api_base("ws://127.0.0.1:8080/ws"), "http://127.0.0.1:8080");
        assert_eq!(
            api_base("wss://example.test/ws?x=1"),
            "https://example.test"
        );
        assert_eq!(api_base("wss://example.test"), "https://example.test");
        assert_eq!(
            github_start_url("https://example.test", Lang::En),
            "https://example.test/auth/github/start?age=1&lang=en"
        );
    }

    #[test]
    fn welcome_to_a_track_island_switches_the_track() {
        let room = |key, place: Option<&str>| RoomName {
            key,
            n: 1,
            lang: Lang::En,
            place: place.map(|key| key.to_string().try_into().unwrap()),
        };
        let cases = [
            (
                room(RoomKind::Island, Some("java/jvm")),
                Some(ContentTrack::Java),
            ),
            (room(RoomKind::Island, Some("core/networking")), None),
            (room(RoomKind::Arena, Some("java/jvm")), None),
            (room(RoomKind::Plaza, None), None),
        ];
        for (room, track) in cases {
            assert_eq!(track_after_welcome(&room), track, "{room:?}");
        }
    }

    #[test]
    fn me_answers() {
        let signed_in = r#"{"id":7,"login":"lia-dev","name":null,"lang":null,
            "track":null,"needs_profile":true,"login_available":true}"#;
        assert_eq!(
            me_answer(200, signed_in),
            Ok(MeAnswer::SignedIn(Box::new(Me {
                login: "lia-dev".to_string(),
                name: None,
                lang: None,
                track: None,
                needs_profile: true,
                needs_terms: false,
                ban: None,
                mute: None,
                role: None,
                appeals: Vec::new(),
                reports_news: 0,
                name_reset: None,
            })))
        );
        // A banned account is answered as well, with why.
        let banned = r#"{"login":"lia-dev","name":"Lia","lang":"pt","needs_profile":false,
            "ban":{"id":3,"kind":"ban","rule":"spam","message":"Pare.","ends_at":90},
            "mute":null,
            "appeals":[{"sanction":3,"kind":"ban","sent_at":60}],"reports_news":0}"#;
        let Ok(MeAnswer::SignedIn(me)) = me_answer(200, banned) else {
            panic!("a signed-in answer");
        };
        assert_eq!(me.ban.map(|ban| ban.ends_at), Some(90));
        assert_eq!(me.mute, None);
        assert_eq!((me.appeals[0].sanction, me.appeals[0].outcome), (3, None));
        // A moderator's answer says so.
        let moderator = r#"{"login":"lia-dev","name":"Lia","lang":"pt","needs_profile":false,
            "role":"moderator"}"#;
        let Ok(MeAnswer::SignedIn(me)) = me_answer(200, moderator) else {
            panic!("a signed-in answer");
        };
        assert_eq!(me.role, Some(Role::Moderator));
        // After a reset, the moderator's message comes too.
        let reset = r#"{"login":"lia-dev","name":"Panda 42","lang":"pt","needs_profile":false,
            "name_reset":"Escolha outro nome."}"#;
        let Ok(MeAnswer::SignedIn(me)) = me_answer(200, reset) else {
            panic!("a signed-in answer");
        };
        assert_eq!(me.name_reset.as_deref(), Some("Escolha outro nome."));
        // The terms changed since the account accepted them.
        let old_terms = r#"{"login":"lia-dev","name":"Lia","lang":"pt","needs_profile":false,
            "needs_terms":true}"#;
        let Ok(MeAnswer::SignedIn(me)) = me_answer(200, old_terms) else {
            panic!("a signed-in answer");
        };
        assert!(me.needs_terms && !me.needs_profile);
        // A done profile carries the track, which the catalog reads.
        let done = r#"{"id":7,"login":"lia-dev","name":"Lia","lang":"en",
            "track":"js-ts","needs_profile":false,"login_available":true}"#;
        let Ok(MeAnswer::SignedIn(me)) = me_answer(200, done) else {
            panic!("a signed-in answer");
        };
        assert_eq!(me.track(), Some(Track::JsTs));
        // An older server without the field, or an unknown track: none.
        let old = r#"{"login":"lia-dev","name":null,"lang":null,"needs_profile":true}"#;
        let Ok(MeAnswer::SignedIn(me)) = me_answer(200, old) else {
            panic!("a signed-in answer");
        };
        assert_eq!(me.track(), None);
        assert!(me.appeals.is_empty() && me.reports_news == 0);
        assert!(!me.needs_terms);
        assert_eq!(
            me_answer(401, r#"{"login_available":false}"#),
            Ok(MeAnswer::SignedOut {
                login_available: false
            })
        );
        assert_eq!(
            me_answer(401, ""),
            Ok(MeAnswer::SignedOut {
                login_available: true
            })
        );
        assert_eq!(me_answer(200, "<html>"), Err(ApiError::BadBody));
        assert_eq!(me_answer(500, ""), Err(ApiError::Status(500)));
    }

    #[test]
    fn profile_body_accepts_the_current_terms() {
        let body = profile_body("Lia", Lang::Pt, Track::JsTs, None);
        let json: serde_json::Value = serde_json::from_str(&body).unwrap();
        assert_eq!(json["name"], "Lia");
        assert_eq!(json["lang"], "pt");
        assert_eq!(json["track"], "js-ts");
        assert_eq!(json["accept_terms"], TERMS_VERSION);
        assert!(json.get("look").is_none(), "{body}");
    }

    const LOOK: Look = Look {
        hair: 2,
        hair_color: 4,
        skin: 1,
        shirt: 7,
        cap: false,
        glasses: true,
        beard: false,
    };

    /// The same seven fields in both bodies.
    #[test]
    fn a_look_goes_whole_in_the_profile_and_alone() {
        let fields = r#""look":{"hair":2,"hair_color":4,"skin":1,"shirt":7,"cap":false,"glasses":true,"beard":false}"#;
        assert_eq!(look_body(LOOK), format!("{{{fields}}}"));
        let profile = profile_body("Lia", Lang::En, Track::Rust, Some(LOOK));
        assert!(profile.contains(fields), "{profile}");
    }

    #[test]
    fn each_answer_to_a_new_look_has_its_meaning() {
        assert_eq!(look_answer(Ok(204)), Ok(()));
        for (answer, why) in [
            (Ok(429), LookRefusal::Wait),
            (Err(ApiError::Network), LookRefusal::Network),
            (Ok(401), LookRefusal::SignedOut),
            (Ok(400), LookRefusal::Other),
            (Ok(403), LookRefusal::Other),
            (Ok(500), LookRefusal::Other),
            (Err(ApiError::BadBody), LookRefusal::Other),
        ] {
            assert_eq!(look_answer(answer), Err(why), "{answer:?}");
        }
    }

    #[test]
    fn name_body_carries_the_name_alone() {
        assert_eq!(name_body("Lia \"x\""), r#"{"name":"Lia \"x\""}"#);
    }

    #[test]
    fn terms_body_accepts_the_version_on_the_page() {
        assert_eq!(terms_body(), format!(r#"{{"version":"{TERMS_VERSION}"}}"#));
    }

    /// Every answer `POST /me/profile`, `POST /me/name` and `POST /me/terms`
    /// can give maps to a translated text; no server text is ever shown.
    #[test]
    fn profile_error_maps_every_status_to_key() {
        let reason = |code: &str| format!(r#"{{"reason":"{code}"}}"#);
        let cases = [
            // The server's own refusals, with a reason.
            (400, reason("terms"), "profile-error-terms"),
            (403, reason("age"), "profile-error-age"),
            (403, reason("banned"), "sanction-ban-title"),
            (400, reason("lang"), "profile-error-lang"),
            (400, reason("track"), "profile-error-track"),
            (400, reason("name_too_short"), "name-error-too-short"),
            (400, reason("name_too_long"), "name-error-too-long"),
            (400, reason("name_control_char"), "name-error-control-char"),
            (400, reason("name_double_space"), "name-error-double-space"),
            (400, reason("name_invalid_char"), "name-error-invalid-char"),
            (400, reason("name_filtered"), "name-error-filtered"),
            // A reason this client does not know yet.
            (400, reason("something_new"), "profile-error-generic"),
            // axum's own rejections: plain text, never shown.
            (
                400,
                "Failed to parse the request body as JSON".to_string(),
                "profile-error-generic",
            ),
            (
                415,
                "Expected request with `Content-Type: application/json`".to_string(),
                "profile-error-generic",
            ),
            (
                422,
                "Failed to deserialize the JSON body into the target type: missing field `name`"
                    .to_string(),
                "profile-error-generic",
            ),
            (403, String::new(), "profile-error-generic"),
            // No session.
            (401, String::new(), "signed-out-expired"),
            // Server faults.
            (500, String::new(), "profile-error-generic"),
            (503, String::new(), "profile-error-generic"),
            (
                502,
                "<html>Bad gateway</html>".to_string(),
                "profile-error-generic",
            ),
        ];
        for (status, body, key) in cases {
            assert_eq!(profile_refusal(status, &body).key(), key, "{status} {body}");
        }
        assert_eq!(ProfileRefusal::Network.key(), "profile-error-network");
    }

    #[test]
    fn the_export_keeps_the_name_the_server_gives() {
        let json = r#"{"exported_at":"x","account":{"id":7,"lang":"pt"},"messages":[]}"#;
        let name = |disposition: Option<&str>| {
            let file = export_answer(200, disposition, json.to_string()).unwrap();
            assert_eq!(file.json, json, "the file is saved as it came");
            file.name
        };
        let given = r#"attachment; filename="other-9.json""#;
        assert_eq!(name(Some(given)), "other-9.json");
        // The browser hides the header, or it is of another shape.
        for hidden in [None, Some("attachment"), Some(r#"a; filename="" "#)] {
            assert_eq!(name(hidden), "lambdaria-export-7.json", "{hidden:?}");
        }
    }

    #[test]
    fn each_refused_export_has_its_text() {
        let refused = |status, body: &str| {
            export_error_key(export_answer(status, None, body.to_string()).unwrap_err())
        };
        assert_eq!(refused(401, ""), "account-export-signed-out");
        assert_eq!(refused(403, ""), "account-export-refused");
        assert_eq!(refused(500, ""), "account-export-failed");
        assert_eq!(refused(503, ""), "account-export-busy");
        assert_eq!(
            export_error_key(ApiError::Network),
            "account-export-offline"
        );
        // A page that is not the file is never saved.
        assert_eq!(refused(200, "<html>"), "account-export-failed");
        assert_eq!(refused(200, "{}"), "account-export-failed");
    }

    #[test]
    fn account_menu_requests() {
        let base = "http://127.0.0.1:8080";
        assert_eq!(export_url(base), "http://127.0.0.1:8080/me/export");
        assert_eq!(
            build_profile_url(base, 7, Lang::Pt),
            "http://127.0.0.1:8080/build/profile/7?lang=pt"
        );
        let body: serde_json::Value = serde_json::from_str(DELETE_BODY).unwrap();
        assert_eq!(body, serde_json::json!({ "confirm": true }));
        let handle = "0a1b2c3d-0000-4abc-8def-00112233aabb";
        assert_eq!(
            remove_block_url(base, handle).as_deref(),
            Some("http://127.0.0.1:8080/me/blocks/0a1b2c3d-0000-4abc-8def-00112233aabb/remove")
        );
        for bad in ["", "../me/delete", "a/b", "abc?x=1", "zz"] {
            assert_eq!(remove_block_url(base, bad), None, "{bad:?}");
            assert_eq!(remove_moderator_url(base, bad), None, "{bad:?}");
        }
        assert_eq!(
            remove_moderator_url(base, handle).as_deref(),
            Some(
                "http://127.0.0.1:8080/mod/moderators/0a1b2c3d-0000-4abc-8def-00112233aabb/remove"
            )
        );
        assert_eq!(done(204), Ok(()));
        assert_eq!(done(200), Ok(()));
        assert_eq!(done(401), Err(ApiError::Status(401)));
        assert_eq!(done(500), Err(ApiError::Status(500)));
    }

    #[test]
    fn build_answers() {
        assert_eq!(build_answer(200, "{}"), Ok(BuildScreen::default()));
        assert_eq!(build_answer(401, ""), Err(ApiError::Status(401)));
        assert_eq!(build_answer(200, "nope"), Err(ApiError::BadBody));
        // Refusals carry their reason; other statuses do not.
        assert_eq!(
            project_answer(422, r#"{"kind":"private"}"#),
            Err(BuildRefusal::Link(LinkRefused::Private))
        );
        assert_eq!(
            project_answer(409, r#"{"kind":"already_linked"}"#),
            Err(BuildRefusal::Link(LinkRefused::AlreadyLinked))
        );
        assert_eq!(
            project_answer(
                429,
                r#"{"kind":"too_soon","retry_at":"2026-12-21T17:34:00Z"}"#
            ),
            Err(BuildRefusal::Check(CheckRefused::TooSoon {
                retry_at: "2026-12-21T17:34:00Z".into()
            }))
        );
        assert_eq!(
            project_answer(503, r#"{"kind":"github_busy","retry_at":"x"}"#),
            Err(BuildRefusal::Check(CheckRefused::GitHubBusy {
                retry_at: "x".into()
            }))
        );
        assert_eq!(
            project_answer(409, r#"{"kind":"relink"}"#),
            Err(BuildRefusal::Check(CheckRefused::Relink))
        );
        assert_eq!(
            project_answer(502, ""),
            Err(BuildRefusal::Failed(ApiError::Status(502)))
        );
        assert_eq!(
            project_answer(200, "{}"),
            Err(BuildRefusal::Failed(ApiError::BadBody))
        );
        let body: serde_json::Value =
            serde_json::from_str(&link_body(ContentTrack::Rust, "a/b")).unwrap();
        assert_eq!(body, serde_json::json!({ "track": "rust", "url": "a/b" }));
        let body: serde_json::Value =
            serde_json::from_str(&visibility_body(ContentTrack::Rust, true)).unwrap();
        assert_eq!(body, serde_json::json!({ "track": "rust", "show": true }));
        let body: serde_json::Value =
            serde_json::from_str(&track_body(ContentTrack::Python)).unwrap();
        assert_eq!(body, serde_json::json!({ "track": "python" }));
    }

    #[test]
    fn offer_answers() {
        assert_eq!(
            offer_answer(200, r#"{"url":"https://github.com/a/b/issues/new"}"#),
            Ok(IncidentOffer {
                url: "https://github.com/a/b/issues/new".into()
            })
        );
        for (status, body, why) in [
            (404, r#"{"kind":"no_incident"}"#, OfferRefused::NoIncident),
            (
                409,
                r#"{"kind":"stage_not_passed","needs_stage":3}"#,
                OfferRefused::StageNotPassed { needs_stage: 3 },
            ),
            (
                409,
                r#"{"kind":"already_closed"}"#,
                OfferRefused::AlreadyClosed,
            ),
        ] {
            assert_eq!(offer_answer(status, body), Err(OfferFailure::Refused(why)));
        }
        assert_eq!(
            offer_answer(404, ""),
            Err(OfferFailure::Failed(ApiError::Status(404)))
        );
        assert_eq!(
            offer_answer(200, "{}"),
            Err(OfferFailure::Failed(ApiError::BadBody))
        );
        let body: serde_json::Value =
            serde_json::from_str(&offer_body(ContentTrack::Rust, "slow-db")).unwrap();
        assert_eq!(
            body,
            serde_json::json!({ "track": "rust", "id": "slow-db" })
        );
    }

    #[test]
    fn build_profile_answers() {
        // No insignia yet: the server leaves the list and the repo out.
        assert_eq!(
            build_profile_answer(200, r#"{"project_xp":0}"#),
            Ok(Some(BuildProfile::default()))
        );
        let some = build_profile_answer(
            200,
            r#"{"insignias":[{"kind":"stage","track":"rust","n":0}],"project_xp":100,
               "repo":{"owner":"enzo-rs","name":"tickets-rust"}}"#,
        )
        .unwrap()
        .unwrap();
        assert_eq!(some.project_xp, 100);
        assert_eq!(some.repo.map(|r| r.owner).as_deref(), Some("enzo-rs"));
        // A guest or a handle nobody has now: nothing to show.
        assert_eq!(build_profile_answer(404, ""), Ok(None));
        assert_eq!(build_profile_answer(500, ""), Err(ApiError::Status(500)));
        assert_eq!(build_profile_answer(200, "nope"), Err(ApiError::BadBody));
    }
}
