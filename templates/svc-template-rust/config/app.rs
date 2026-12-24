//! `APP_ENV`, `APP_DEBUG`, `BIND_ADDR`, `PORT` and `LOG_LEVEL` settings.
//!
//! `APP_ENV` selects the environment (`develop`, `staging` or `production`;
//! unset means production). It drives the default log level and debug flag;
//! an explicit `LOG_LEVEL` or `APP_DEBUG` always wins. A non-empty `RUST_LOG`
//! overrides the log level in `shared::logging`.

use std::{fmt, io, str::FromStr};

use super::{boolean, invalid, ip_address, port, setting};

pub const DEFAULT_BIND_ADDR: &str = "0.0.0.0";
pub const DEFAULT_PORT: u16 = 3000;

/// The environment a process runs in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Environment {
    Develop,
    Staging,
    Production,
}

impl Environment {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Develop => "develop",
            Self::Staging => "staging",
            Self::Production => "production",
        }
    }

    pub fn is_develop(self) -> bool {
        self == Self::Develop
    }

    fn default_log_level(self) -> LogLevel {
        if self.is_develop() {
            LogLevel::Debug
        } else {
            LogLevel::Info
        }
    }
}

impl fmt::Display for Environment {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for Environment {
    type Err = io::Error;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        parse_environment(Some(value))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LogLevel {
    Error,
    Warn,
    Info,
    Debug,
    Trace,
}

impl LogLevel {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Error => "error",
            Self::Warn => "warn",
            Self::Info => "info",
            Self::Debug => "debug",
            Self::Trace => "trace",
        }
    }

    fn parse(value: &str) -> io::Result<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "error" => Ok(Self::Error),
            "warn" => Ok(Self::Warn),
            "info" => Ok(Self::Info),
            "debug" => Ok(Self::Debug),
            "trace" => Ok(Self::Trace),
            _ => Err(invalid("LOG_LEVEL must be error, warn, info, debug, or trace")),
        }
    }
}

#[derive(Clone, Debug)]
pub struct Settings {
    pub bind_addr: String,
    pub port: u16,
    pub log_level: LogLevel,
    pub environment: Environment,
    pub debug: bool,
}

impl Settings {
    pub fn address(&self) -> String {
        format!("{}:{}", self.bind_addr, self.port)
    }
}

pub fn load() -> io::Result<Settings> {
    let bind_addr = ip_address(setting("BIND_ADDR")?.as_deref(), DEFAULT_BIND_ADDR, "BIND_ADDR")?;
    let port = port(setting("PORT")?.as_deref(), DEFAULT_PORT, "PORT")?;
    let environment = parse_environment(setting("APP_ENV")?.as_deref())?;
    let debug = resolve_debug(environment, setting("APP_DEBUG")?.as_deref())?;
    let log_level = match setting("LOG_LEVEL")?.as_deref() {
        Some(value) => LogLevel::parse(value)?,
        None => environment.default_log_level(),
    };
    Ok(Settings {
        bind_addr,
        port,
        log_level,
        environment,
        debug,
    })
}

/// Parse `APP_ENV`; `None` (unset or empty) means `production`.
fn parse_environment(value: Option<&str>) -> io::Result<Environment> {
    let Some(value) = value.map(str::trim).filter(|value| !value.is_empty()) else {
        return Ok(Environment::Production);
    };
    match value.to_ascii_lowercase().as_str() {
        "develop" | "development" | "dev" | "local" => Ok(Environment::Develop),
        "staging" | "stage" => Ok(Environment::Staging),
        "production" | "prod" => Ok(Environment::Production),
        _ => Err(invalid(&format!(
            "APP_ENV must be develop, staging or production, got {value:?}"
        ))),
    }
}

/// Resolve `APP_DEBUG` against `APP_ENV`: an explicit value always wins,
/// otherwise only `develop` defaults to `true`.
fn resolve_debug(environment: Environment, value: Option<&str>) -> io::Result<bool> {
    match value {
        Some(value) => boolean(Some(value), "APP_DEBUG"),
        None => Ok(environment.is_develop()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn log_levels_are_explicit() {
        assert_eq!(LogLevel::parse("INFO").unwrap(), LogLevel::Info);
        assert_eq!(LogLevel::parse("trace").unwrap().as_str(), "trace");
        assert!(LogLevel::parse("verbose").unwrap_err().to_string().contains("LOG_LEVEL"));
    }

    #[test]
    fn defaults_apply_when_unset() {
        let settings = Settings {
            bind_addr: DEFAULT_BIND_ADDR.to_owned(),
            port: DEFAULT_PORT,
            log_level: LogLevel::Info,
            environment: Environment::Production,
            debug: false,
        };
        assert_eq!(settings.address(), "0.0.0.0:3000");
    }

    #[test]
    fn unset_environment_is_production() {
        for value in [None, Some(""), Some("   ")] {
            assert_eq!(parse_environment(value).unwrap(), Environment::Production);
        }
    }

    #[test]
    fn canonical_names_and_aliases_parse() {
        for value in ["develop", "Development", " dev ", "local"] {
            assert_eq!(parse_environment(Some(value)).unwrap(), Environment::Develop);
        }
        for value in ["staging", "Stage"] {
            assert_eq!(parse_environment(Some(value)).unwrap(), Environment::Staging);
        }
        for value in ["production", "PROD"] {
            assert_eq!(parse_environment(Some(value)).unwrap(), Environment::Production);
        }
    }

    #[test]
    fn unknown_environment_is_rejected_with_the_variable_named() {
        let message = parse_environment(Some("testing")).unwrap_err().to_string();
        assert!(message.contains("APP_ENV"), "{message}");
        assert!(message.contains("develop"), "{message}");
        assert!(message.contains("testing"), "{message}");
    }

    #[test]
    fn debug_defaults_to_true_only_in_develop() {
        assert!(resolve_debug(Environment::Develop, None).unwrap());
        assert!(!resolve_debug(Environment::Staging, None).unwrap());
        assert!(!resolve_debug(Environment::Production, None).unwrap());
        assert!(!resolve_debug(Environment::Develop, Some("false")).unwrap());
        assert!(resolve_debug(Environment::Production, Some("true")).unwrap());
        let message = resolve_debug(Environment::Develop, Some("maybe"))
            .unwrap_err()
            .to_string();
        assert!(message.contains("APP_DEBUG"), "{message}");
    }

    #[test]
    fn log_level_follows_the_environment() {
        assert_eq!(Environment::Develop.default_log_level(), LogLevel::Debug);
        assert_eq!(Environment::Staging.default_log_level(), LogLevel::Info);
        assert_eq!(Environment::Production.default_log_level(), LogLevel::Info);
        assert_eq!(Environment::Develop.to_string(), "develop");
        assert!(Environment::Develop.is_develop());
        assert!(!Environment::Staging.is_develop());
    }
}
