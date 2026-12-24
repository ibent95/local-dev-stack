//! Declarative configuration - the Laravel `config/` counterpart.
//!
//! Every module here turns environment variables into typed, validated
//! values and never opens a connection: [`app`] resolves the environment,
//! [`database`] a connection URL, [`redis`] a Redis URL, [`storage`] a backend
//! description, [`auth`] the selected driver, [`keycloak`] the OIDC client
//! config, [`cache`] the driver, [`ldap`] the directory connection
//! parameters, [`search`] the optional Meilisearch client and [`rate_limit`]
//! the write-request throttle. `mod.rs` holds
//! the shared env readers and validators they use. The runtime services that
//! consume the values live in `bootstrap/`.

use std::io;

use percent_encoding::percent_decode_str;
use url::Url;

pub mod app;
pub mod auth;
pub mod cache;
pub mod database;
pub mod keycloak;
pub mod ldap;
pub mod rate_limit;
pub mod redis;
pub mod search;
pub mod storage;

pub(crate) fn invalid(message: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidInput, message)
}

pub(crate) fn setting(name: &str) -> io::Result<Option<String>> {
    match std::env::var(name) {
        Ok(value) if value.is_empty() => Ok(None),
        Ok(value) => Ok(Some(value)),
        Err(std::env::VarError::NotPresent) => Ok(None),
        Err(std::env::VarError::NotUnicode(_)) => Err(invalid(&format!("{name} must be UTF-8"))),
    }
}

pub(crate) fn boolean(value: Option<&str>, name: &str) -> io::Result<bool> {
    match value.unwrap_or("false").to_ascii_lowercase().as_str() {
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

pub(crate) fn network_url(
    scheme: &str,
    host: &str,
    port: u16,
    database: &str,
    username: Option<&str>,
    password: Option<&str>,
    host_setting: &str,
) -> io::Result<String> {
    let mut url = Url::parse(&format!("{scheme}://localhost"))
        .map_err(|_| invalid("invalid connection scheme"))?;
    url.set_host(Some(host))
        .map_err(|_| invalid(&format!("{host_setting} must be a valid hostname or IP address")))?;
    url.set_port(Some(port))
        .map_err(|_| invalid("could not set connection port"))?;
    if let Some(username) = username {
        // Url's userinfo setters preserve `%`; escape it before they encode
        // other reserved characters so literal percent sequences stay literal.
        url.set_username(&username.replace('%', "%25"))
            .map_err(|_| invalid("could not set connection username"))?;
    }
    if let Some(password) = password {
        url.set_password(Some(&password.replace('%', "%25")))
            .map_err(|_| invalid("could not set connection password"))?;
    }
    url.path_segments_mut()
        .map_err(|_| invalid("could not set database name"))?
        .push(database);
    Ok(url.into())
}

pub(crate) fn validate_url(url: &str, schemes: &[&str], name: &str) -> io::Result<Url> {
    let parsed = Url::parse(url).map_err(|_| invalid(&format!("{name} is not a valid URL")))?;
    if !schemes.contains(&parsed.scheme()) {
        return Err(invalid(&format!("{name} has an unsupported URL scheme")));
    }
    Ok(parsed)
}

pub(crate) fn connection_error(kind: &str, url: &str, err: impl std::fmt::Display) -> io::Error {
    let mut message = err.to_string().replace(url, "[connection URL redacted]");
    if let Ok(parsed) = Url::parse(url) {
        if let Some(query) = parsed.query() {
            for pair in query.split('&') {
                let Some((_, encoded_value)) = pair.split_once('=') else {
                    continue;
                };
                let Some((key, value)) = url::form_urlencoded::parse(pair.as_bytes()).next() else {
                    continue;
                };
                let key = key.to_ascii_lowercase();
                if key.contains("password") || key.contains("secret") || key.contains("token") {
                    if !encoded_value.is_empty() {
                        message = message.replace(encoded_value, "[redacted]");
                    }
                    if !value.is_empty() {
                        message = message.replace(value.as_ref(), "[redacted]");
                    }
                }
            }
        }
        if let Some(password) = parsed.password().filter(|value| !value.is_empty()) {
            message = message.replace(password, "[redacted]");
            let decoded = percent_decode_str(password).decode_utf8_lossy();
            if decoded != password {
                message = message.replace(decoded.as_ref(), "[redacted]");
            }
        }
    }
    io::Error::other(format!("{kind} connection failed: {message}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn connection_errors_redact_url_and_both_password_encodings() {
        let url = "postgres://user:p%40ss@db/app?sslpassword=q%40r%2Fkey";
        let message = connection_error(
            "SQL database",
            url,
            format!("failed for {url}; passwords p@ss, p%40ss, q@r/key and q%40r%2Fkey"),
        )
        .to_string();
        assert!(!message.contains("p@ss"));
        assert!(!message.contains("p%40ss"));
        assert!(!message.contains("q@r/key"));
        assert!(!message.contains("q%40r%2Fkey"));
        assert!(!message.contains(url));
        assert!(message.contains("connection failed"));
    }
}
