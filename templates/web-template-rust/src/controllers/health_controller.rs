use actix_web::{get, web, HttpResponse, Responder};

use crate::state::AppState;

/// Readiness probe: 200 only while the database answers. nginx-proxy and
/// `docker compose ps` can both use it.
#[get("/health")]
pub async fn health(state: web::Data<AppState>) -> impl Responder {
    match state.db.ping().await {
        Ok(()) => HttpResponse::Ok().json(serde_json::json!({ "status": "ok" })),
        Err(err) => {
            log::error!("health check failed: {err}");
            HttpResponse::ServiceUnavailable().json(serde_json::json!({ "status": "unavailable" }))
        }
    }
}
