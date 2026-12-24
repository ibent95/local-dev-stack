//! Declarative configuration - the Laravel `config/` counterpart.
//!
//! Every module here turns environment variables into typed, validated
//! values and never opens a connection: [`app`] resolves the environment,
//! bind address, port and log level, [`database`] validates an optional
//! database URL, [`search`] the optional Meilisearch client and [`rate_limit`]
//! the write-request throttle. `mod.rs` holds
//! the shared env readers and validators they use. The runtime services that
//! consume the values live in `bootstrap/`.

use std::io;

pub mod app;
pub mod database;
pub mod rate_limit;
pub mod search;

pub(crate) fn invalid(message: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidInput, message)
}

/// Read `name`, treating an empty value as unset.
pub(crate) fn setting(name: &str) -> io::Result<Option<String>> {
    match std::env::var(name) {
        Ok(value) if value.is_empty() => Ok(None),
        Ok(value) => Ok(Some(value)),
        Err(std::env::VarError::NotPresent) => Ok(None),
        Err(std::env::VarError::NotUnicode(_)) => Err(invalid(&format!("{name} must be UTF-8"))),
    }
}

pub(crate) fn boolean(value: Option<&str>, name: &str) -> io::Result<bool> {
    match value.unwrap_or("false").trim().to_ascii_lowercase().as_str() {
        "true" | "1" => Ok(true),
        "false" | "0" => Ok(false),
        _ => Err(invalid(&format!("{name} must be true or false"))),
    }
}

pub(crate) fn port(value: Option<&str>, default: u16, name: &str) -> io::Result<u16> {
    match value {
        None => Ok(default),
        Some(value) => value
            .parse::<u16>()
            .ok()
            .filter(|port| *port > 0)
            .ok_or_else(|| invalid(&format!("{name} must be a port from 1 to 65535"))),
    }
}

pub(crate) fn ip_address(value: Option<&str>, default: &str, name: &str) -> io::Result<String> {
    let value = value.unwrap_or(default);
    value
        .parse::<std::net::IpAddr>()
        .map(|address| address.to_string())
        .map_err(|_| invalid(&format!("{name} must be a valid IP address")))
}

pub(crate) fn url_scheme(value: &str) -> io::Result<&str> {
    match value.split_once("://") {
        Some((scheme, rest)) if !scheme.is_empty() && !rest.is_empty() => Ok(scheme),
        _ => Err(invalid("DATABASE_URL is not a valid URL")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ports_and_addresses_are_validated() {
        assert_eq!(port(Some("8080"), 3000, "PORT").unwrap(), 8080);
        assert_eq!(port(None, 3000, "PORT").unwrap(), 3000);
        assert!(port(Some("0"), 3000, "PORT").unwrap_err().to_string().contains("PORT"));
        assert!(port(Some("http"), 3000, "PORT").unwrap_err().to_string().contains("PORT"));
        assert_eq!(ip_address(Some("127.0.0.1"), "0.0.0.0", "BIND_ADDR").unwrap(), "127.0.0.1");
        assert!(ip_address(Some("localhost"), "0.0.0.0", "BIND_ADDR").is_err());
    }
}
