//! Server configuration, read from environment variables (never from files
//! in the repository, so no secret can be committed by accident).

use std::env::VarError;
use std::fmt;
use std::net::SocketAddr;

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
}

// Book ch. 10 (traits): implementing `Debug` ourselves instead of deriving
// it, so `{:?}` on a `Config` (in a log line or a failed test) shows that a
// URL is set without showing it.
impl fmt::Debug for Config {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let database_url = self.database_url.as_ref().map(|_| "<redacted>");
        f.debug_struct("Config")
            .field("bind", &self.bind)
            .field("database_url", &database_url)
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
        }
    }
}

impl std::error::Error for ConfigError {}

impl Config {
    /// Reads the configuration from the process environment.
    pub fn from_env() -> Result<Config, ConfigError> {
        let mut config = Self::from_var(std::env::var("LAMBDARIA_BIND"))?;
        config.database_url = database_url_from_var(std::env::var("DATABASE_URL"))?;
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
        })
    }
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
    fn unset_or_empty_database_url_is_none() {
        assert_eq!(database_url_from_var(Err(VarError::NotPresent)), Ok(None));
        assert_eq!(database_url_from_var(Ok(String::new())), Ok(None));
        assert_eq!(
            database_url_from_var(Ok("postgres://db/lambdaria".to_string())),
            Ok(Some("postgres://db/lambdaria".to_string()))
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
