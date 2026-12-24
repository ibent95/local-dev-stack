//! Route table: controller registrations plus the `/static` file service.
//! Add a handler in `src/controllers` and register it here.

use axum::middleware::{from_fn, from_fn_with_state};
use axum::routing::get;
use axum::Router;
use tower_http::services::ServeDir;

use crate::controllers::{health, metrics, root};
use crate::middlewares::metrics_middleware;
use crate::middlewares::rate_limit::{self, RateLimit};
use crate::shared::search::SearchService;

pub fn router(limiter: RateLimit, search: Option<SearchService>) -> Router {
    Router::new()
        .route("/", get(root::index))
        .route("/health", get(health::health))
        .route("/metrics", get(metrics::metrics))
        .nest_service("/static", ServeDir::new("./static"))
        .layer(from_fn_with_state(limiter, rate_limit::middleware))
        // Outermost so rate-limited and error responses are counted too.
        .layer(from_fn(metrics_middleware::track_metrics))
        // Handlers that need search take `State<Option<SearchService>>`.
        .with_state(search)
}
