//! Process-wide HTTP counters exported as Prometheus text on `GET /metrics`.
//!
//! State lives in this process only and needs no extra crate. Add
//! application-specific counters next to these and emit them from [`render`].

use std::collections::BTreeMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, OnceLock};

static HTTP_IN_FLIGHT: AtomicU64 = AtomicU64::new(0);
static HTTP_REQUESTS: OnceLock<Mutex<BTreeMap<(String, String), u64>>> = OnceLock::new();

fn http_requests() -> &'static Mutex<BTreeMap<(String, String), u64>> {
    HTTP_REQUESTS.get_or_init(|| Mutex::new(BTreeMap::new()))
}

/// Count one request that entered the middleware.
pub fn http_request_started() {
    HTTP_IN_FLIGHT.fetch_add(1, Ordering::Relaxed);
}

/// Count one finished request by method and HTTP status code.
pub fn http_request_finished(method: &str, status: &str) {
    let _ = HTTP_IN_FLIGHT.fetch_update(Ordering::Relaxed, Ordering::Relaxed, |in_flight| {
        Some(in_flight.saturating_sub(1))
    });
    let mut requests = http_requests()
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    *requests
        .entry((method.to_owned(), status.to_owned()))
        .or_insert(0) += 1;
}

/// Render the counters in Prometheus text exposition format (version 0.0.4).
pub fn render() -> String {
    let mut out = String::new();
    out.push_str("# HELP app_http_in_flight HTTP requests currently being handled.\n");
    out.push_str("# TYPE app_http_in_flight gauge\n");
    out.push_str(&format!(
        "app_http_in_flight {}\n",
        HTTP_IN_FLIGHT.load(Ordering::Relaxed)
    ));
    out.push_str("# HELP app_http_requests_total HTTP requests handled.\n");
    out.push_str("# TYPE app_http_requests_total counter\n");
    let requests = http_requests()
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    for ((method, status), value) in requests.iter() {
        out.push_str(&format!(
            "app_http_requests_total{{method=\"{method}\",status=\"{status}\"}} {value}\n"
        ));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn renders_prometheus_text() {
        http_request_started();
        http_request_finished("GET", "200");
        let text = render();
        assert!(text.contains("# TYPE app_http_in_flight gauge"));
        assert!(text.contains("# TYPE app_http_requests_total counter"));
        assert!(text.contains("app_http_requests_total{method=\"GET\",status=\"200\"}"));
    }
}
