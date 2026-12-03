//! Server configuration, read from environment variables (never from files
//! in the repository, so no secret can be committed by accident).

use std::fmt;
use std::net::SocketAddr;

/// Address used when `LAMBDARIA_BIND` is not set.
pub const DEFAULT_BIND: &str = "0.0.0.0:8080";

/// Runtime settings for the server.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Config {
    /// Address and port the HTTP server listens on.
    pub bind: SocketAddr,
}

/// Why the configuration could not be read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ConfigError {
    /// `LAMBDARIA_BIND` is set but is not an `ip:port` address.
    InvalidBind { value: String },
}

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ConfigError::InvalidBind { value } => {
                write!(f, "LAMBDARIA_BIND={value:?} is not an ip:port address")
            }
        }
    }
}

impl std::error::Error for ConfigError {}

impl Config {
    /// Reads the configuration from the process environment.
    pub fn from_env() -> Result<Config, ConfigError> {
        // `.ok()` turns "variable not set" into `None`.
        Self::from_bind(std::env::var("LAMBDARIA_BIND").ok().as_deref())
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
        Ok(Config { bind })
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
    fn rejects_invalid_bind() {
        assert_eq!(
            Config::from_bind(Some("localhost")),
            Err(ConfigError::InvalidBind {
                value: "localhost".to_string()
            })
        );
    }
}
