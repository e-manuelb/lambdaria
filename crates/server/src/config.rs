//! Server configuration, read from environment variables (never from files
//! in the repository, so no secret can be committed by accident).

use std::collections::HashSet;
use std::env::VarError;
use std::fmt;
use std::net::SocketAddr;
use std::time::Duration;

use crate::auth::github::GitHubSettings;
pub use crate::moderation::seal::HoldKeys;

/// Address used when `LAMBDARIA_BIND` is not set.
pub const DEFAULT_BIND: &str = "0.0.0.0:8080";

/// Runtime settings for the server.
// `Debug` is written by hand below, to hide the database URL.
#[derive(Clone, PartialEq, Eq)]
pub struct Config {
    /// Address and port the HTTP server listens on.
    pub bind: SocketAddr,
    /// PostgreSQL connection URL from `DATABASE_URL`. It holds the database
    /// password, so it is never printed. `None` (unset or empty) runs the
    /// server without a database: guests only, no accounts.
    pub database_url: Option<String>,
    /// The browser client's origin from `LAMBDARIA_CLIENT_ORIGIN`, such as
    /// `https://staging.lambdaria.dev`. Browser requests from any other
    /// origin are refused on `POST` routes and the WebSocket upgrade; with
    /// `None`, every browser origin is (ADR 023).
    pub client_origin: Option<String>,
    /// Who may sign in, from `LAMBDARIA_LOGIN_ALLOWLIST`.
    pub login_allowlist: Allowlist,
    /// Who owns this server in moderation, from `LAMBDARIA_OWNERS`.
    pub owners: Owners,
    /// The keys that encrypt held reports, from `LAMBDARIA_HOLD_KEYS`
    /// (ADR 054). Never printed. Unset or empty: no report can be held.
    pub hold_keys: HoldKeys,
    /// The GitHub OAuth app's client id, from `LAMBDARIA_GITHUB_CLIENT_ID`
    /// (public: it shows in the sign-in URL). Unset or empty: `None`.
    pub github_client_id: Option<String>,
    /// Its client secret, from `LAMBDARIA_GITHUB_CLIENT_SECRET`. Never
    /// printed. Unset or empty: `None`.
    pub github_client_secret: Option<String>,
    /// How long a new account waits before it may chat, from
    /// `LAMBDARIA_NEW_ACCOUNT_CHAT_WAIT_SECS` (seconds). Unset or empty:
    /// [`DEFAULT_NEW_ACCOUNT_CHAT_WAIT`], 24 h (spec 9).
    pub new_account_chat_wait: Duration,
    /// Whether a new account must also finish a chapter before it may
    /// chat, from `LAMBDARIA_NEW_ACCOUNT_NEEDS_LESSON`: `0` turns it off,
    /// `1` (or unset, or empty) keeps it on (spec 9; M3 Task 13).
    pub new_account_needs_lesson: bool,
    /// The length of one day of the spaced-review ladder, from
    /// `LAMBDARIA_REVIEW_DAY_SECS` (seconds, at least 1). Unset or empty:
    /// [`DEFAULT_REVIEW_DAY`], 24 h. Only QA shortens it, to see reviews
    /// come due in minutes (ADR 031).
    pub review_day: Duration,
    /// The base URL of GitHub's REST API, from `LAMBDARIA_GITHUB_API_URL`,
    /// without a trailing `/`. Unset or empty: [`DEFAULT_GITHUB_API_URL`].
    /// Build mode reads public repositories there (ADR 042); the tests
    /// point it at a mock on `127.0.0.1`.
    pub github_api_url: String,
}

/// GitHub's REST API when `LAMBDARIA_GITHUB_API_URL` is not set.
pub const DEFAULT_GITHUB_API_URL: &str = "https://api.github.com";

/// One day of the review ladder when `LAMBDARIA_REVIEW_DAY_SECS` is not
/// set: 24 hours.
pub const DEFAULT_REVIEW_DAY: Duration = Duration::from_secs(24 * 60 * 60);

/// The new-account chat wait when `LAMBDARIA_NEW_ACCOUNT_CHAT_WAIT_SECS` is
/// not set: 24 hours (spec 9).
pub const DEFAULT_NEW_ACCOUNT_CHAT_WAIT: Duration = Duration::from_secs(24 * 60 * 60);

impl Config {
    /// The GitHub login settings, when both the client id and the secret
    /// are set; with either missing, login is unavailable.
    pub fn github(&self) -> Option<GitHubSettings> {
        // Book ch. 6 (matching a tuple): both must be `Some` at once.
        match (&self.github_client_id, &self.github_client_secret) {
            (Some(id), Some(secret)) => Some(GitHubSettings::new(id.clone(), secret.clone())),
            _ => None,
        }
    }
}

/// Who may sign in: `LAMBDARIA_LOGIN_ALLOWLIST` holds GitHub numeric ids
/// separated by commas, or `*` for everyone. Unset or empty means nobody,
/// so a missing setting fails closed. Guests play either way.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum Allowlist {
    #[default]
    Nobody,
    Everyone,
    /// GitHub numeric ids, which stay the same when a login is renamed.
    Ids(HashSet<i64>),
}

impl Allowlist {
    /// Whether the user with this GitHub numeric id (the identity's
    /// `provider_user_id`) may sign in.
    pub fn allows(&self, provider_user_id: i64) -> bool {
        match self {
            Allowlist::Nobody => false,
            Allowlist::Everyone => true,
            Allowlist::Ids(ids) => ids.contains(&provider_user_id),
        }
    }

    /// Parses the variable's value: `*`, or ids separated by commas (spaces
    /// around them are allowed). Empty means nobody.
    fn parse(value: &str) -> Result<Allowlist, ConfigError> {
        let value = value.trim();
        if value.is_empty() {
            return Ok(Allowlist::Nobody);
        }
        if value == "*" {
            return Ok(Allowlist::Everyone);
        }
        let ids = parse_ids(value).map_err(|entry| ConfigError::InvalidAllowlist { entry })?;
        Ok(Allowlist::Ids(ids))
    }
}

/// The GitHub numeric ids in `value`, separated by commas (spaces around
/// them are allowed), or the first entry that is not a number.
fn parse_ids(value: &str) -> Result<HashSet<i64>, String> {
    // Book ch. 9 (collecting Results): `collect` into a `Result` stops at
    // the first entry that is not a number and returns that error.
    value
        .split(',')
        .map(|entry| {
            let entry = entry.trim();
            entry.parse::<i64>().map_err(|_| entry.to_string())
        })
        .collect()
}

/// The owners, who appoint moderators and may undo any sanction:
/// `LAMBDARIA_OWNERS` holds their GitHub numeric ids separated by commas.
/// Unset or empty means nobody, so a missing setting gives no one power.
/// Unlike [`Allowlist`] there is no `*`: it would make every player an
/// owner.
// Book ch. 5 (the newtype pattern): a type of its own, so an allowlist can
// never be passed where the owners are expected.
#[derive(Clone, Default, PartialEq, Eq)]
pub struct Owners(HashSet<i64>);

impl Owners {
    /// Parses the variable's value.
    fn parse(value: &str) -> Result<Owners, ConfigError> {
        let value = value.trim();
        if value.is_empty() {
            return Ok(Owners::default());
        }
        // The bad entry is dropped: this error is logged, and a typo such as
        // `583231;` would put an owner's id there.
        parse_ids(value)
            .map(Owners)
            .map_err(|_| ConfigError::InvalidOwners)
    }

    /// The ids as `auth_identities.provider_user_id` stores them.
    pub(crate) fn provider_user_ids(&self) -> Vec<String> {
        self.0.iter().map(i64::to_string).collect()
    }
}

// Book ch. 13 (iterators): with `FromIterator`, `collect` can build an
// `Owners` from any iterator of ids, as the tests do.
impl FromIterator<i64> for Owners {
    fn from_iter<I: IntoIterator<Item = i64>>(ids: I) -> Self {
        Owners(ids.into_iter().collect())
    }
}

// By hand, so printing a `Config` or a `Settings` never shows who the owner
// is, only how many there are.
impl fmt::Debug for Owners {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Owners(<{} redacted>)", self.0.len())
    }
}

// Book ch. 10 (traits): implementing `Debug` ourselves instead of deriving
// it, so `{:?}` on a `Config` (in a log line or a failed test) shows that a
// URL or a secret is set without showing it.
impl fmt::Debug for Config {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let database_url = self.database_url.as_ref().map(|_| "<redacted>");
        let github_client_secret = self.github_client_secret.as_ref().map(|_| "<redacted>");
        f.debug_struct("Config")
            .field("bind", &self.bind)
            .field("database_url", &database_url)
            .field("client_origin", &self.client_origin)
            .field("login_allowlist", &self.login_allowlist)
            .field("owners", &self.owners)
            .field("hold_keys", &self.hold_keys)
            .field("github_client_id", &self.github_client_id)
            .field("github_client_secret", &github_client_secret)
            .field("new_account_chat_wait", &self.new_account_chat_wait)
            .field("new_account_needs_lesson", &self.new_account_needs_lesson)
            .field("review_day", &self.review_day)
            .field("github_api_url", &self.github_api_url)
            .finish()
    }
}

/// Why the configuration could not be read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ConfigError {
    /// `LAMBDARIA_BIND` is set but is not an `ip:port` address.
    InvalidBind { value: String },
    /// `DATABASE_URL` is set but is not valid Unicode. The value is not
    /// kept: it may hold a password.
    InvalidDatabaseUrl,
    /// `LAMBDARIA_CLIENT_ORIGIN` is not `http(s)://host[:port]`.
    InvalidClientOrigin { value: String },
    /// An entry of `LAMBDARIA_LOGIN_ALLOWLIST` is not a GitHub numeric id.
    InvalidAllowlist { entry: String },
    /// An entry of `LAMBDARIA_OWNERS` is not a GitHub numeric id. The entry
    /// is not kept: it may hold an owner's id.
    InvalidOwners,
    /// An entry of `LAMBDARIA_HOLD_KEYS` is not a key. Nothing of it is kept.
    InvalidHoldKeys,
    /// A text setting is not valid Unicode.
    NotUnicode { name: &'static str },
    /// `LAMBDARIA_NEW_ACCOUNT_CHAT_WAIT_SECS` is not a whole number of
    /// seconds.
    InvalidChatWait { value: String },
    /// `LAMBDARIA_NEW_ACCOUNT_NEEDS_LESSON` is neither `0` nor `1`.
    InvalidNeedsLesson { value: String },
    /// `LAMBDARIA_REVIEW_DAY_SECS` is not a whole number of seconds above 0.
    InvalidReviewDay { value: String },
}

// Book ch. 10 (traits): `Display` is the message people read; together with
// `Debug` it lets `ConfigError` implement `std::error::Error`.
impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ConfigError::InvalidBind { value } => {
                write!(f, "LAMBDARIA_BIND={value:?} is not an ip:port address")
            }
            ConfigError::InvalidDatabaseUrl => write!(f, "DATABASE_URL is not valid Unicode"),
            ConfigError::InvalidClientOrigin { value } => write!(
                f,
                "LAMBDARIA_CLIENT_ORIGIN={value:?} is not an origin such as https://staging.lambdaria.dev"
            ),
            ConfigError::InvalidAllowlist { entry } => write!(
                f,
                "LAMBDARIA_LOGIN_ALLOWLIST: {entry:?} is not a GitHub numeric id (or use *)"
            ),
            ConfigError::InvalidOwners => write!(
                f,
                "LAMBDARIA_OWNERS holds an entry that is not a GitHub numeric id (* is not allowed)"
            ),
            ConfigError::InvalidHoldKeys => write!(
                f,
                "LAMBDARIA_HOLD_KEYS holds an entry that is not a key of 64 hex digits"
            ),
            ConfigError::NotUnicode { name } => write!(f, "{name} is not valid Unicode"),
            ConfigError::InvalidChatWait { value } => write!(
                f,
                "LAMBDARIA_NEW_ACCOUNT_CHAT_WAIT_SECS={value:?} is not a whole number of seconds"
            ),
            ConfigError::InvalidNeedsLesson { value } => write!(
                f,
                "LAMBDARIA_NEW_ACCOUNT_NEEDS_LESSON={value:?} is neither 0 nor 1"
            ),
            ConfigError::InvalidReviewDay { value } => write!(
                f,
                "LAMBDARIA_REVIEW_DAY_SECS={value:?} is not a whole number of seconds above 0"
            ),
        }
    }
}

impl std::error::Error for ConfigError {}

impl Config {
    /// Reads the configuration from the process environment.
    pub fn from_env() -> Result<Config, ConfigError> {
        let mut config = Self::from_var(std::env::var("LAMBDARIA_BIND"))?;
        config.database_url = database_url_from_var(std::env::var("DATABASE_URL"))?;
        config.client_origin = client_origin_from(&text_var("LAMBDARIA_CLIENT_ORIGIN")?)?;
        config.login_allowlist = Allowlist::parse(&text_var("LAMBDARIA_LOGIN_ALLOWLIST")?)?;
        config.owners = Owners::parse(&text_var("LAMBDARIA_OWNERS")?)?;
        config.hold_keys = hold_keys_from(&text_var("LAMBDARIA_HOLD_KEYS")?)?;
        config.github_client_id = non_empty(text_var("LAMBDARIA_GITHUB_CLIENT_ID")?);
        config.github_client_secret = non_empty(text_var("LAMBDARIA_GITHUB_CLIENT_SECRET")?);
        config.new_account_chat_wait =
            chat_wait_from(&text_var("LAMBDARIA_NEW_ACCOUNT_CHAT_WAIT_SECS")?)?;
        config.new_account_needs_lesson =
            needs_lesson_from(&text_var("LAMBDARIA_NEW_ACCOUNT_NEEDS_LESSON")?)?;
        config.review_day = review_day_from(&text_var("LAMBDARIA_REVIEW_DAY_SECS")?)?;
        config.github_api_url = github_api_url_from(&text_var("LAMBDARIA_GITHUB_API_URL")?);
        Ok(config)
    }

    /// Interprets the result of reading `LAMBDARIA_BIND`. Only a variable
    /// that is not set falls back to the default; a value that is not valid
    /// Unicode is an error, never a silent switch to `0.0.0.0`.
    fn from_var(var: Result<String, VarError>) -> Result<Config, ConfigError> {
        // Book ch. 6 (match): `VarError` has two variants, and each needs a
        // different answer.
        match var {
            Ok(value) => Self::from_bind(Some(&value)),
            Err(VarError::NotPresent) => Self::from_bind(None),
            Err(VarError::NotUnicode(raw)) => Err(ConfigError::InvalidBind {
                value: raw.to_string_lossy().into_owned(),
            }),
        }
    }

    /// Builds the configuration from the raw `LAMBDARIA_BIND` value; split out
    /// from `from_env` so tests don't have to change the process environment.
    fn from_bind(bind: Option<&str>) -> Result<Config, ConfigError> {
        let raw = bind.unwrap_or(DEFAULT_BIND);
        // Book ch. 9 (Result and ?): `map_err` swaps the parse error for ours
        // and `?` returns it early if parsing failed.
        let bind = raw.parse().map_err(|_| ConfigError::InvalidBind {
            value: raw.to_string(),
        })?;
        Ok(Config {
            bind,
            database_url: None,
            client_origin: None,
            login_allowlist: Allowlist::Nobody,
            owners: Owners::default(),
            hold_keys: HoldKeys::default(),
            github_client_id: None,
            github_client_secret: None,
            new_account_chat_wait: DEFAULT_NEW_ACCOUNT_CHAT_WAIT,
            new_account_needs_lesson: true,
            review_day: DEFAULT_REVIEW_DAY,
            github_api_url: DEFAULT_GITHUB_API_URL.to_string(),
        })
    }
}

/// Reads `LAMBDARIA_HOLD_KEYS`. A server that started without the key it was
/// given would refuse a hold on the day it matters, so a value that does not
/// read stops it instead.
fn hold_keys_from(value: &str) -> Result<HoldKeys, ConfigError> {
    HoldKeys::parse(value).ok_or(ConfigError::InvalidHoldKeys)
}

/// Reads `LAMBDARIA_NEW_ACCOUNT_CHAT_WAIT_SECS`: empty means the default,
/// `0` means no wait (staging, M2 plan choice 16).
fn chat_wait_from(value: &str) -> Result<Duration, ConfigError> {
    let value = value.trim();
    if value.is_empty() {
        return Ok(DEFAULT_NEW_ACCOUNT_CHAT_WAIT);
    }
    value
        .parse::<u64>()
        .map(Duration::from_secs)
        .map_err(|_| ConfigError::InvalidChatWait {
            value: value.to_string(),
        })
}

/// Reads `LAMBDARIA_NEW_ACCOUNT_NEEDS_LESSON`: empty or `1` keeps the
/// lesson half of the wait on, `0` turns it off.
fn needs_lesson_from(value: &str) -> Result<bool, ConfigError> {
    match value.trim() {
        "" | "1" => Ok(true),
        "0" => Ok(false),
        other => Err(ConfigError::InvalidNeedsLesson {
            value: other.to_string(),
        }),
    }
}

/// Reads `LAMBDARIA_REVIEW_DAY_SECS`: empty means the default; `0` is
/// refused, since a day of no time would make every review due at once.
fn review_day_from(value: &str) -> Result<Duration, ConfigError> {
    let value = value.trim();
    if value.is_empty() {
        return Ok(DEFAULT_REVIEW_DAY);
    }
    match value.parse::<u64>() {
        Ok(secs) if secs > 0 => Ok(Duration::from_secs(secs)),
        _ => Err(ConfigError::InvalidReviewDay {
            value: value.to_string(),
        }),
    }
}

/// Reads `LAMBDARIA_GITHUB_API_URL`: empty means GitHub itself; a trailing
/// `/` is dropped, since every API path starts with one.
fn github_api_url_from(value: &str) -> String {
    let value = value.trim().trim_end_matches('/');
    if value.is_empty() {
        DEFAULT_GITHUB_API_URL.to_string()
    } else {
        value.to_string()
    }
}

/// `None` for an empty (or blank) value, so an empty variable counts as
/// unset, as the staging deploy writes it before the owner sets the secret.
fn non_empty(value: String) -> Option<String> {
    let trimmed = value.trim();
    (!trimmed.is_empty()).then(|| trimmed.to_string())
}

/// Interprets the result of reading `DATABASE_URL`: unset or empty means no
/// database.
fn database_url_from_var(var: Result<String, VarError>) -> Result<Option<String>, ConfigError> {
    match var {
        Ok(value) if value.is_empty() => Ok(None),
        Ok(value) => Ok(Some(value)),
        Err(VarError::NotPresent) => Ok(None),
        Err(VarError::NotUnicode(_)) => Err(ConfigError::InvalidDatabaseUrl),
    }
}

/// Reads a variable that holds plain text: unset counts as empty.
fn text_var(name: &'static str) -> Result<String, ConfigError> {
    match std::env::var(name) {
        Ok(value) => Ok(value),
        Err(VarError::NotPresent) => Ok(String::new()),
        Err(VarError::NotUnicode(_)) => Err(ConfigError::NotUnicode { name }),
    }
}

/// Checks `LAMBDARIA_CLIENT_ORIGIN`: empty means none; otherwise a scheme
/// and a host, with an optional port and no path, as browsers send it in
/// the `Origin` header. A trailing `/` is dropped.
fn client_origin_from(value: &str) -> Result<Option<String>, ConfigError> {
    let value = value.trim().trim_end_matches('/');
    if value.is_empty() {
        return Ok(None);
    }
    let invalid = || ConfigError::InvalidClientOrigin {
        value: value.to_string(),
    };
    // Book ch. 6 (let else): take the part after the scheme, or fail.
    let Some(host) = value
        .strip_prefix("https://")
        .or_else(|| value.strip_prefix("http://"))
    else {
        return Err(invalid());
    };
    if host.is_empty() || host.contains(['/', '?', '#', '@', ' ']) {
        return Err(invalid());
    }
    Ok(Some(value.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_to_all_interfaces_on_8080() {
        let config = Config::from_bind(None).unwrap();
        assert_eq!(config.bind.to_string(), DEFAULT_BIND);
    }

    #[test]
    fn reads_bind_address() {
        let config = Config::from_bind(Some("127.0.0.1:9000")).unwrap();
        assert_eq!(config.bind.to_string(), "127.0.0.1:9000");
    }

    #[test]
    fn rejects_non_unicode_bind() {
        // An unreadable value must not silently fall back to the default,
        // which would bind every interface.
        let raw = Err(VarError::NotUnicode("127.0.0.1:\u{fffd}".into()));
        assert!(matches!(
            Config::from_var(raw),
            Err(ConfigError::InvalidBind { .. })
        ));
    }

    #[test]
    fn unset_bind_uses_default() {
        let config = Config::from_var(Err(VarError::NotPresent)).unwrap();
        assert_eq!(config.bind.to_string(), DEFAULT_BIND);
    }

    #[test]
    fn database_url_is_not_in_debug() {
        let config = Config {
            database_url: Some("postgres://lambdaria:s3cret-pw@db:5432/lambdaria".to_string()),
            ..Config::from_bind(None).unwrap()
        };
        let printed = format!("{config:?}");
        assert!(!printed.contains("s3cret-pw"), "{printed}");
        assert!(!printed.contains("postgres://"), "{printed}");
        assert!(printed.contains("<redacted>"), "{printed}");
    }

    #[test]
    fn github_secret_is_not_in_debug_and_needs_both_values() {
        let config = Config {
            github_client_id: Some("Iv1.public-id".to_string()),
            github_client_secret: Some("not-a-real-secret".to_string()),
            ..Config::from_bind(None).unwrap()
        };
        let printed = format!("{config:?}");
        assert!(!printed.contains("not-a-real-secret"), "{printed}");
        assert!(printed.contains("Iv1.public-id"), "{printed}");
        let github = config.github().unwrap();
        assert!(!format!("{github:?}").contains("not-a-real-secret"));

        let no_secret = Config {
            github_client_secret: None,
            ..config.clone()
        };
        assert_eq!(no_secret.github(), None);
        assert_eq!(non_empty("  ".to_string()), None);
    }

    #[test]
    fn unset_or_empty_database_url_is_none() {
        assert_eq!(database_url_from_var(Err(VarError::NotPresent)), Ok(None));
        assert_eq!(database_url_from_var(Ok(String::new())), Ok(None));
        assert_eq!(
            database_url_from_var(Ok("postgres://db/lambdaria".to_string())),
            Ok(Some("postgres://db/lambdaria".to_string()))
        );
    }

    #[test]
    fn allowlist_parses_ids_star_and_unset() {
        assert_eq!(Allowlist::parse(""), Ok(Allowlist::Nobody));
        assert_eq!(Allowlist::parse("  "), Ok(Allowlist::Nobody));
        assert_eq!(Allowlist::parse("*"), Ok(Allowlist::Everyone));
        let list = Allowlist::parse("583231, 9919").unwrap();
        assert!(list.allows(583231) && list.allows(9919));
        assert!(!list.allows(1));
        assert!(!Allowlist::Nobody.allows(583231));
        assert_eq!(
            Allowlist::parse("583231,octocat"),
            Err(ConfigError::InvalidAllowlist {
                entry: "octocat".to_string()
            })
        );
    }

    #[test]
    fn owners_parse_ids_and_unset() {
        assert_eq!(Owners::parse(""), Ok(Owners::default()));
        assert_eq!(Owners::parse("  "), Ok(Owners::default()));
        // Dev-login users have negative ids, as in the allowlist.
        assert_eq!(
            Owners::parse(" 583231, -42 "),
            Ok([583231, -42].into_iter().collect())
        );
    }

    #[test]
    fn malformed_owners_refused() {
        // The allowlist's `*` too: it must not make everyone an owner.
        for bad in ["*", "583231,*", "octocat", "583231,octocat", "583231,"] {
            let refused = Owners::parse(bad);
            assert_eq!(refused, Err(ConfigError::InvalidOwners), "{bad}");
        }
        // The trailing comma is refused as the allowlist refuses it.
        assert!(Allowlist::parse("583231,").is_err());
        assert!(
            ConfigError::InvalidOwners
                .to_string()
                .contains("LAMBDARIA_OWNERS")
        );
    }

    #[test]
    fn owners_are_not_in_debug() {
        let config = Config {
            owners: [583231].into_iter().collect(),
            ..Config::from_bind(None).unwrap()
        };
        let printed = format!("{config:?}");
        assert!(!printed.contains("583231"), "{printed}");
        assert!(printed.contains("Owners(<1 redacted>)"), "{printed}");
    }

    #[test]
    fn hold_keys_are_read_or_refused_and_never_printed() {
        // A fixed key, for tests only.
        let key = "5e".repeat(32);
        assert_eq!(hold_keys_from(""), Ok(HoldKeys::default()));
        let config = Config {
            hold_keys: hold_keys_from(&key).unwrap(),
            ..Config::from_bind(None).unwrap()
        };
        let printed = format!("{config:?}");
        assert!(printed.contains("HoldKeys(<1 redacted>)"), "{printed}");
        assert!(!printed.contains("5e5e"), "{printed}");
        let refused = hold_keys_from(&format!("{key},{}", &key[1..])).unwrap_err();
        for text in [refused.to_string(), format!("{refused:?}")] {
            assert!(!text.contains("5e5e"), "{text}");
        }
        assert!(refused.to_string().contains("LAMBDARIA_HOLD_KEYS"));
    }

    #[test]
    fn client_origin_is_scheme_and_host_only() {
        assert_eq!(client_origin_from(""), Ok(None));
        assert_eq!(
            client_origin_from("https://staging.lambdaria.dev/"),
            Ok(Some("https://staging.lambdaria.dev".to_string()))
        );
        assert_eq!(
            client_origin_from("http://127.0.0.1:8081"),
            Ok(Some("http://127.0.0.1:8081".to_string()))
        );
        for bad in [
            "staging.lambdaria.dev",
            "https://",
            "https://a.dev/play",
            "ftp://a.dev",
        ] {
            assert!(client_origin_from(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn needs_lesson_defaults_on_and_reads_0_or_1() {
        assert_eq!(needs_lesson_from(""), Ok(true));
        assert_eq!(needs_lesson_from(" 1 "), Ok(true));
        assert_eq!(needs_lesson_from("0"), Ok(false));
        for bad in ["yes", "false", "2", "-1"] {
            assert!(needs_lesson_from(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn chat_wait_defaults_to_a_day_and_reads_seconds() {
        assert_eq!(chat_wait_from(""), Ok(Duration::from_secs(86_400)));
        assert_eq!(chat_wait_from(" 0 "), Ok(Duration::ZERO));
        assert_eq!(chat_wait_from("3600"), Ok(Duration::from_secs(3_600)));
        for bad in ["-1", "1h", "1.5"] {
            assert!(chat_wait_from(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn review_day_defaults_to_a_day_and_reads_seconds() {
        assert_eq!(review_day_from(""), Ok(Duration::from_secs(86_400)));
        assert_eq!(review_day_from(" 60 "), Ok(Duration::from_secs(60)));
        for bad in ["0", "-1", "1d", "0.5"] {
            assert!(review_day_from(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn github_api_url_defaults_to_github() {
        assert_eq!(github_api_url_from(""), "https://api.github.com");
        assert_eq!(
            Config::from_bind(None).unwrap().github_api_url,
            "https://api.github.com"
        );
        assert_eq!(
            github_api_url_from(" http://127.0.0.1:9000/ "),
            "http://127.0.0.1:9000"
        );
    }

    #[test]
    fn rejects_invalid_bind() {
        assert_eq!(
            Config::from_bind(Some("localhost")),
            Err(ConfigError::InvalidBind {
                value: "localhost".to_string()
            })
        );
    }
}
