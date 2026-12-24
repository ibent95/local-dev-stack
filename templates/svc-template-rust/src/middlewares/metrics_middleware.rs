use axum::extract::Request;
use axum::middleware::Next;
use axum::response::Response;

use crate::shared::metrics;

/// Count handled requests and responses by method and status code.
pub async fn track_metrics(request: Request, next: Next) -> Response {
    let method = request.method().as_str().to_owned();
    metrics::http_request_started();
    let response = next.run(request).await;
    metrics::http_request_finished(&method, &response.status().as_u16().to_string());
    response
}
