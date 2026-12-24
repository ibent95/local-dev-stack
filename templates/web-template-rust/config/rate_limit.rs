//! `RATE_LIMIT_*`: write-request throttling for the in-memory limiter.
//!
//! The limiter counts `POST`, `PUT`, `PATCH` and `DELETE` requests per client
//! IP in a fixed window. `RATE_LIMIT_TRUSTED_HOPS` is the number of reverse
//! proxies in front of this process whose `X-Forwarded-For` entries are
//! trusted: `0` ignores the header and uses the socket address, `1` matches
//! the LDS nginx proxy.

use std::{io, time::Duration};

use super::{invalid, setting};

pub const DEFAULT_REQUESTS: usize = 60;
pub const DEFAULT_WINDOW_SECONDS: u64 = 60;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Settings {
    /// Write requests allowed per client IP in one window.
    pub requests: usize,
    /// Length of the fixed window.
    pub window: Duration,
    /// Reverse proxies trusted to append to `X-Forwarded-For`.
    pub trusted_hops: usize,
}

pub fn load() -> io::Result<Settings> {
    Ok(Settings {
        requests: positive_usize(
            setting("RATE_LIMIT_REQUESTS")?.as_deref(),
            DEFAULT_REQUESTS,
            "RATE_LIMIT_REQUESTS",
        )?,
        window: Duration::from_secs(positive_u64(
            setting("RATE_LIMIT_WINDOW_SECONDS")?.as_deref(),
            DEFAULT_WINDOW_SECONDS,
            "RATE_LIMIT_WINDOW_SECONDS",
        )?),
        trusted_hops: count(
            setting("RATE_LIMIT_TRUSTED_HOPS")?.as_deref(),
            0,
            "RATE_LIMIT_TRUSTED_HOPS",
        )?,
    })
}

fn positive_usize(value: Option<&str>, default: usize, name: &str) -> io::Result<usize> {
    match value {
        None => Ok(default),
        Some(value) => value
            .trim()
            .parse::<usize>()
            .ok()
            .filter(|value| *value > 0)
            .ok_or_else(|| invalid(&format!("{name} must be a whole number of at least 1"))),
    }
}

fn positive_u64(value: Option<&str>, default: u64, name: &str) -> io::Result<u64> {
    match value {
        None => Ok(default),
        Some(value) => value
            .trim()
            .parse::<u64>()
            .ok()
            .filter(|value| *value > 0)
            .ok_or_else(|| invalid(&format!("{name} must be a whole number of at least 1"))),
    }
}

fn count(value: Option<&str>, default: usize, name: &str) -> io::Result<usize> {
    match value {
        None => Ok(default),
        Some(value) => value
            .trim()
            .parse::<usize>()
            .map_err(|_| invalid(&format!("{name} must be a non-negative whole number"))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_apply_when_unset() {
        assert_eq!(
            positive_usize(None, DEFAULT_REQUESTS, "RATE_LIMIT_REQUESTS").unwrap(),
            DEFAULT_REQUESTS
        );
        assert_eq!(
            positive_u64(None, DEFAULT_WINDOW_SECONDS, "RATE_LIMIT_WINDOW_SECONDS").unwrap(),
            DEFAULT_WINDOW_SECONDS
        );
        assert_eq!(count(None, 0, "RATE_LIMIT_TRUSTED_HOPS").unwrap(), 0);
    }

    #[test]
    fn explicit_values_parse() {
        assert_eq!(
            positive_usize(Some(" 120 "), DEFAULT_REQUESTS, "RATE_LIMIT_REQUESTS").unwrap(),
            120
        );
        assert_eq!(
            positive_u64(Some("15"), DEFAULT_WINDOW_SECONDS, "RATE_LIMIT_WINDOW_SECONDS").unwrap(),
            15
        );
        assert_eq!(count(Some("1"), 0, "RATE_LIMIT_TRUSTED_HOPS").unwrap(), 1);
    }

    #[test]
    fn invalid_values_name_the_variable() {
        let cases = [
            (
                positive_usize(Some("0"), DEFAULT_REQUESTS, "RATE_LIMIT_REQUESTS")
                    .unwrap_err()
                    .to_string(),
                "RATE_LIMIT_REQUESTS",
            ),
            (
                positive_u64(Some("soon"), DEFAULT_WINDOW_SECONDS, "RATE_LIMIT_WINDOW_SECONDS")
                    .unwrap_err()
                    .to_string(),
                "RATE_LIMIT_WINDOW_SECONDS",
            ),
            (
                count(Some("-1"), 0, "RATE_LIMIT_TRUSTED_HOPS")
                    .unwrap_err()
                    .to_string(),
                "RATE_LIMIT_TRUSTED_HOPS",
            ),
        ];
        for (message, name) in cases {
            assert!(message.contains(name), "{message}");
        }
    }
}
