//! Bind the validated address and serve the route table.

use std::net::SocketAddr;

use tokio::net::TcpListener;

use crate::config::app::Settings;
use crate::config::rate_limit;
use crate::middlewares::rate_limit::RateLimit;
use crate::shared::search::SearchService;
use crate::shared::utility::utility;

pub async fn serve(
    settings: &Settings,
    throttle: &rate_limit::Settings,
    search: Option<SearchService>,
) -> Result<(), Box<dyn std::error::Error>> {
    let address: SocketAddr = settings.address().parse()?;
    let listener = TcpListener::bind(address).await?;
    let limiter = RateLimit::new(throttle.requests, throttle.window)
        .with_trusted_hops(throttle.trusted_hops);
    utility().info(&format!(
        "rust listening on :{} (APP_ENV={}, debug={})",
        settings.port, settings.environment, settings.debug
    ));
    utility().info(&format!(
        "write rate limit: {} requests per {}s (trusted hops: {})",
        throttle.requests,
        throttle.window.as_secs(),
        throttle.trusted_hops
    ));
    axum::serve(
        listener,
        super::routes::router(limiter, search).into_make_service_with_connect_info::<SocketAddr>(),
    )
    .await?;
    Ok(())
}
