use axum::http::header;
use axum::response::IntoResponse;

/// `GET /metrics`: process HTTP counters in Prometheus text format.
pub async fn metrics() -> impl IntoResponse {
    (
        [(
            header::CONTENT_TYPE,
            "text/plain; version=0.0.4; charset=utf-8",
        )],
        crate::shared::metrics::render(),
    )
}
