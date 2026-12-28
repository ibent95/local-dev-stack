//! Application environment - the Laravel `config/app.php` counterpart.
//!
//! `APP_ENV` says which environment the process runs in and `APP_DEBUG` how
//! much of an error may be shown. Both are read once at startup, after `.env`
//! has been loaded, and the values travel to `AppState` so controllers and
//! templates can branch on them. The log filter is applied before the logger
//! starts, see `framework/main.rs`.

use std::fmt;
use std::io;
use std::str::FromStr;

use super::{boolean, invalid, port, setting};

/// The environment a process runs in.
///
/// The canonical names are `develop`, `staging` and `production`; the usual
/// aliases (`dev`, `development`, `local`, `stage`, `prod`) are accepted too.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Environment {
    Develop,
    Staging,
    Production,
}

impl Environment {
    /// The canonical name, as written in `APP_ENV` and logged at startup.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Develop => "develop",
            Self::Staging => "staging",
            Self::Production => "production",
        }
    }

    /// Whether develop-only conveniences are allowed (verbose errors, `debug`
    /// logging by default).
    pub fn is_develop(self) -> bool {
        self == Self::Develop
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

/// `APP_ENV`, defaulting to `production` so an unset variable fails safe
/// rather than exposing development behaviour by accident.
pub fn environment() -> io::Result<Environment> {
    parse_environment(setting("APP_ENV")?.as_deref())
}

/// `APP_DEBUG`, defaulting to `true` only in `develop`.
pub fn debug() -> io::Result<bool> {
    resolve_debug(setting("APP_ENV")?.as_deref(), setting("APP_DEBUG")?.as_deref())
}

/// The `RUST_LOG` filter to fall back on when the variable is empty or unset.
pub fn default_log_filter() -> io::Result<&'static str> {
    Ok(log_filter(environment()?))
}

/// `BIND_ADDR` + `PORT`, default `0.0.0.0:3000`.
pub fn bind() -> io::Result<(String, u16)> {
    let host = setting("BIND_ADDR")?.unwrap_or_else(|| "0.0.0.0".to_owned());
    let port = port(setting("PORT")?.as_deref(), 3000, "PORT")?;
    Ok((host, port))
}

/// `HOSTNAME`, the value shown in the page footer. Defaults to `unknown`.
pub fn hostname() -> io::Result<String> {
    Ok(setting("HOSTNAME")?.unwrap_or_else(|| "unknown".to_owned()))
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
fn resolve_debug(environment: Option<&str>, debug: Option<&str>) -> io::Result<bool> {
    if let Some(debug) = debug {
        return boolean(Some(debug), "APP_DEBUG");
    }
    Ok(parse_environment(environment)?.is_develop())
}

/// The default filter for a given environment.
fn log_filter(environment: Environment) -> &'static str {
    match environment {
        Environment::Develop => "debug,actix_web=info",
        Environment::Staging | Environment::Production => "info",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unset_environment_is_production() {
        assert_eq!(parse_environment(None).unwrap(), Environment::Production);
        assert_eq!(parse_environment(Some("")).unwrap(), Environment::Production);
        assert_eq!(parse_environment(Some("   ")).unwrap(), Environment::Production);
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
        let error = parse_environment(Some("testing")).unwrap_err();
        let message = error.to_string();
        assert!(message.contains("APP_ENV"), "{message}");
        assert!(message.contains("develop"), "{message}");
        assert!(message.contains("testing"), "{message}");
    }

    #[test]
    fn debug_defaults_to_true_only_in_develop() {
        assert!(resolve_debug(Some("develop"), None).unwrap());
        assert!(!resolve_debug(Some("staging"), None).unwrap());
        assert!(!resolve_debug(None, None).unwrap());
    }

    #[test]
    fn explicit_app_debug_wins_over_the_environment() {
        assert!(!resolve_debug(Some("develop"), Some("false")).unwrap());
        assert!(resolve_debug(None, Some("true")).unwrap());
        assert!(!resolve_debug(Some("production"), Some("0")).unwrap());
    }

    #[test]
    fn invalid_app_debug_is_rejected() {
        let message = resolve_debug(Some("develop"), Some("maybe")).unwrap_err();
        assert!(message.to_string().contains("APP_DEBUG"), "{message}");
    }

    #[test]
    fn log_filter_follows_the_environment() {
        assert_eq!(log_filter(Environment::Develop), "debug,actix_web=info");
        assert_eq!(log_filter(Environment::Staging), "info");
        assert_eq!(log_filter(Environment::Production), "info");
    }

    #[test]
    fn environment_display_is_the_canonical_name() {
        assert_eq!(Environment::Develop.to_string(), "develop");
        assert_eq!(Environment::Production.as_str(), "production");
        assert!(Environment::Develop.is_develop());
        assert!(!Environment::Staging.is_develop());
    }
}
