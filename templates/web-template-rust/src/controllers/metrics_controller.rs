use actix_web::{get, HttpResponse};

/// `GET /metrics`: process HTTP counters in Prometheus text format.
#[get("/metrics")]
pub async fn metrics() -> HttpResponse {
    HttpResponse::Ok()
        .content_type("text/plain; version=0.0.4; charset=utf-8")
        .body(crate::shared::metrics::render())
}
