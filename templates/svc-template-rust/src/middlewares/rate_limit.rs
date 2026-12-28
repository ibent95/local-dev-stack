//! In-memory fixed-window rate limit for write requests (`POST`, `PUT`,
//! `PATCH`, `DELETE`). One window per client IP; other methods pass through.
//!
//! Behind a reverse proxy the socket address is the proxy, so the client IP
//! comes from `X-Forwarded-For`. Only `trusted_hops` proxies on the right of
//! that chain are trusted; anything further left is client supplied and is
//! ignored.
//!
//! State lives in this process only, which matches the single-server
//! deployment; a shared store (Redis) would be needed behind several servers.

use std::collections::HashMap;
use std::net::{IpAddr, SocketAddr};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use axum::extract::{ConnectInfo, Request, State};
use axum::http::{Method, StatusCode};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};
use axum::Json;

use crate::shared::utility::utility;

#[derive(Debug, Clone)]
struct Window {
    started: Instant,
    count: usize,
}

/// Upper bound on remembered clients. Without it, one window per spoofed or
/// short-lived address would grow the map for the life of the process.
const MAX_KEYS: usize = 10_000;

#[derive(Debug, Clone)]
struct Limiter {
    limit: usize,
    window: Duration,
    hits: HashMap<String, Window>,
}

impl Limiter {
    fn new(limit: usize, window: Duration) -> Self {
        Self {
            limit,
            window,
            hits: HashMap::new(),
        }
    }

    /// Count one request for `key`; false when the window is exhausted.
    fn check(&mut self, key: &str, now: Instant) -> bool {
        if self.hits.len() >= MAX_KEYS {
            let window = self.window;
            self.hits
                .retain(|_, entry| now.duration_since(entry.started) < window);
        }
        let window = self.hits.entry(key.to_owned()).or_insert(Window {
            started: now,
            count: 0,
        });
        if now.duration_since(window.started) >= self.window {
            *window = Window {
                started: now,
                count: 0,
            };
        }
        if window.count >= self.limit {
            return false;
        }
        window.count += 1;
        true
    }
}

/// `RateLimit::new(60, Duration::from_secs(60))` allows 60 writes per minute
/// from one client IP. Clone it to share one counter map across layers.
///
/// `with_trusted_hops(1)` reads the client from `X-Forwarded-For` when one
/// trusted proxy (for example nginx) sits in front of this process.
#[derive(Clone)]
pub struct RateLimit {
    limiter: Arc<Mutex<Limiter>>,
    trusted_hops: usize,
}

impl RateLimit {
    pub fn new(limit: usize, window: Duration) -> Self {
        Self {
            limiter: Arc::new(Mutex::new(Limiter::new(limit, window))),
            trusted_hops: 0,
        }
    }

    /// Number of reverse proxies in front of this process that we trust to
    /// append their peer to `X-Forwarded-For`. `0` uses the socket address.
    pub fn with_trusted_hops(mut self, trusted_hops: usize) -> Self {
        self.trusted_hops = trusted_hops;
        self
    }
}

/// Axum middleware; install with
/// `from_fn_with_state(limiter, rate_limit::middleware)`.
pub async fn middleware(
    State(limiter): State<RateLimit>,
    request: Request,
    next: Next,
) -> Response {
    if is_write(request.method()) {
        let forwarded_for = forwarded_for(&request);
        let peer = request
            .extensions()
            .get::<ConnectInfo<SocketAddr>>()
            .map(|ConnectInfo(address)| address.ip().to_string());
        let key = client_ip(
            forwarded_for.as_deref(),
            peer.as_deref(),
            limiter.trusted_hops,
        );
        let allowed = limiter
            .limiter
            .lock()
            .map(|mut guard| guard.check(&key, Instant::now()))
            .unwrap_or(true);
        if !allowed {
            log::warn!(
                "rate limit hit by {key} on {} {}",
                request.method(),
                request.uri().path()
            );
            return (
                StatusCode::TOO_MANY_REQUESTS,
                Json(utility().error("too many requests; try again later", 429)),
            )
                .into_response();
        }
    }
    next.run(request).await
}

/// All `X-Forwarded-For` headers joined into one comma separated list.
fn forwarded_for(request: &Request) -> Option<String> {
    let values: Vec<&str> = request
        .headers()
        .get_all("x-forwarded-for")
        .iter()
        .filter_map(|value| value.to_str().ok())
        .collect();
    if values.is_empty() {
        None
    } else {
        Some(values.join(","))
    }
}

/// Client IP used as the limiter key.
///
/// `forwarded_for` is the raw header value and `peer` the socket address. The
/// chain is read from the right: `trusted_hops` entries are proxies we trust,
/// and the entry before them is the client. With `trusted_hops == 0` the
/// header is ignored, so a direct client cannot pick its own key.
fn client_ip(forwarded_for: Option<&str>, peer: Option<&str>, trusted_hops: usize) -> String {
    let peer_ip = peer.and_then(parse_ip);
    let fallback = || {
        peer_ip
            .map(|ip| ip.to_string())
            .unwrap_or_else(|| "unknown".to_owned())
    };
    if trusted_hops == 0 {
        return fallback();
    }

    let mut chain: Vec<&str> = forwarded_for
        .map(|raw| {
            raw.split(',')
                .map(str::trim)
                .filter(|part| !part.is_empty())
                .collect()
        })
        .unwrap_or_default();
    if let Some(peer) = peer {
        chain.push(peer);
    }

    // Skip the trusted proxies on the right, then stop at the client.
    match chain.len().checked_sub(1 + trusted_hops) {
        Some(index) => match parse_ip(chain[index]) {
            Some(ip) => ip.to_string(),
            None => fallback(),
        },
        None => fallback(),
    }
}

fn parse_ip(value: &str) -> Option<IpAddr> {
    value.trim().parse().ok()
}

fn is_write(method: &Method) -> bool {
    matches!(
        *method,
        Method::POST | Method::PUT | Method::PATCH | Method::DELETE
    )
}

#[cfg(test)]
mod tests {
    use super::{client_ip, is_write, Limiter};
    use axum::http::Method;
    use std::time::{Duration, Instant};

    const PROXY: &str = "127.0.0.1";

    #[test]
    fn blocks_after_the_limit_and_resets_when_the_window_passes() {
        let mut limiter = Limiter::new(2, Duration::from_secs(60));
        let start = Instant::now();
        assert!(limiter.check("1.2.3.4", start));
        assert!(limiter.check("1.2.3.4", start + Duration::from_secs(1)));
        assert!(!limiter.check("1.2.3.4", start + Duration::from_secs(2)));
        // Another client has its own window.
        assert!(limiter.check("5.6.7.8", start + Duration::from_secs(2)));
        // After the window, the first client is allowed again.
        assert!(limiter.check("1.2.3.4", start + Duration::from_secs(61)));
    }

    #[test]
    fn without_trusted_hops_the_forwarded_header_is_ignored() {
        assert_eq!(
            client_ip(Some("203.0.113.7"), Some(PROXY), 0),
            PROXY.to_owned()
        );
    }

    #[test]
    fn one_trusted_proxy_reads_the_client_it_appended() {
        assert_eq!(
            client_ip(Some("203.0.113.7"), Some(PROXY), 1),
            "203.0.113.7".to_owned()
        );
    }

    #[test]
    fn entries_left_of_the_trusted_chain_are_not_used() {
        // The client sent a fake leading entry; nginx appended the real one.
        assert_eq!(
            client_ip(Some("1.1.1.1, 203.0.113.7"), Some(PROXY), 1),
            "203.0.113.7".to_owned()
        );
        // Two trusted proxies: the client is the entry before both.
        assert_eq!(
            client_ip(
                Some("198.51.100.9, 1.1.1.1, 203.0.113.7"),
                Some(PROXY),
                2
            ),
            "1.1.1.1".to_owned()
        );
    }

    #[test]
    fn a_short_or_invalid_chain_falls_back_to_the_peer() {
        assert_eq!(client_ip(None, Some(PROXY), 1), PROXY.to_owned());
        assert_eq!(
            client_ip(Some("not-an-ip"), Some(PROXY), 1),
            PROXY.to_owned()
        );
        assert_eq!(client_ip(Some("203.0.113.7"), None, 2), "unknown".to_owned());
    }

    #[test]
    fn forgets_expired_windows_when_the_map_is_full() {
        let mut limiter = Limiter::new(1, Duration::from_secs(60));
        let start = Instant::now();
        for index in 0..super::MAX_KEYS {
            let key = format!("10.0.{}.{}", index / 256, index % 256);
            assert!(limiter.check(&key, start));
        }
        assert_eq!(limiter.hits.len(), super::MAX_KEYS);

        // The next request prunes the expired windows instead of growing.
        assert!(limiter.check("203.0.113.7", start + Duration::from_secs(61)));
        assert_eq!(limiter.hits.len(), 1);
    }

    #[test]
    fn two_clients_behind_the_proxy_have_separate_quotas() {
        let mut limiter = Limiter::new(2, Duration::from_secs(60));
        let start = Instant::now();
        let first = client_ip(Some("203.0.113.7"), Some(PROXY), 1);
        let second = client_ip(Some("198.51.100.9"), Some(PROXY), 1);

        assert!(limiter.check(&first, start));
        assert!(limiter.check(&first, start + Duration::from_secs(1)));
        assert!(!limiter.check(&first, start + Duration::from_secs(2)));
        // The other client still has its full quota.
        assert!(limiter.check(&second, start + Duration::from_secs(2)));
        assert!(limiter.check(&second, start + Duration::from_secs(3)));
        assert!(!limiter.check(&second, start + Duration::from_secs(4)));
    }

    #[test]
    fn only_write_methods_are_throttled() {
        assert!(is_write(&Method::POST));
        assert!(is_write(&Method::PUT));
        assert!(is_write(&Method::PATCH));
        assert!(is_write(&Method::DELETE));
        assert!(!is_write(&Method::GET));
        assert!(!is_write(&Method::HEAD));
    }
}
