use actix_web::body::MessageBody;
use actix_web::dev::{ServiceRequest, ServiceResponse};
use actix_web::middleware::Next;
use actix_web::Error;

use crate::shared::metrics;

/// Count handled requests and responses by method and status code.
pub async fn track_metrics(
    request: ServiceRequest,
    next: Next<impl MessageBody>,
) -> Result<ServiceResponse<impl MessageBody>, Error> {
    let method = request.method().as_str().to_owned();
    metrics::http_request_started();
    let response = next.call(request).await;
    let status = match &response {
        Ok(response) => response.status().as_u16().to_string(),
        Err(err) => err.error_response().status().as_u16().to_string(),
    };
    metrics::http_request_finished(&method, &status);
    response
}

#[cfg(test)]
mod tests {
    use actix_web::{middleware::from_fn, test, web, App, HttpResponse};

    use super::track_metrics;

    #[actix_web::test]
    async fn counts_handled_requests_by_method_and_status() {
        let app = test::init_service(
            App::new().wrap(from_fn(track_metrics)).route(
                "/ping",
                web::get().to(|| async { HttpResponse::Ok().finish() }),
            ),
        )
        .await;
        let response =
            test::call_service(&app, test::TestRequest::get().uri("/ping").to_request()).await;
        assert!(response.status().is_success());
        let text = crate::shared::metrics::render();
        assert!(
            text.contains("app_http_requests_total{method=\"GET\",status=\"200\"}"),
            "middleware should count the handled request"
        );
    }
}
