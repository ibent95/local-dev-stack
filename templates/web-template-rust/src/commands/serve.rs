use actix_web::{
    middleware::{from_fn, Logger},
    web, App, HttpServer,
};

use crate::bootstrap::{auth, cache, database, ldap, redis, routes, search, storage};
use crate::config::{
    self,
    cache::{driver, CacheDriver},
};
use crate::middlewares::{metrics_middleware, rate_limit::RateLimit};
use crate::state::AppState;

/// Build the state, bind `BIND_ADDR`:`PORT` (default `0.0.0.0:3000`) and serve.
pub async fn run() -> Result<(), Box<dyn std::error::Error>> {
    let environment = config::app::environment()?;
    let debug = config::app::debug()?;
    let cache_driver = driver()?;
    let db = database::establish_connection().await?;
    let redis = redis::connect(cache_driver == CacheDriver::Redis).await?;
    let cache = cache::configure(cache_driver, &db, redis.as_ref()).await?;
    let storage = storage::configure()?;
    let (auth, keycloak) = match auth::configure().await? {
        Some(auth::AuthService::Framework(auth)) => (Some(auth), None),
        Some(auth::AuthService::Keycloak(keycloak)) => (None, Some(keycloak)),
        None => (None, None),
    };
    let ldap = ldap::configure().await?;
    let search = search::configure().await?;
    let search_enabled = search.is_some();
    let throttle = config::rate_limit::load()?;

    let state = AppState {
        db,
        cache,
        redis,
        storage,
        auth,
        keycloak,
        ldap,
        search,
        hostname: config::app::hostname()?,
        environment,
        debug,
    };

    let (host, port) = config::app::bind()?;
    let limiter = RateLimit::new(throttle.requests, throttle.window)
        .with_trusted_hops(throttle.trusted_hops);

    crate::shared::utility::utility().info(&format!(
        "web server listening on {host}:{port} (APP_ENV={environment}, debug={debug})"
    ));
    crate::shared::utility::utility().info(&format!(
        "write rate limit: {} requests per {}s (trusted hops: {})",
        throttle.requests,
        throttle.window.as_secs(),
        throttle.trusted_hops
    ));
    crate::shared::utility::utility().info(&format!(
        "Meilisearch: {}",
        if search_enabled { "enabled" } else { "disabled" }
    ));

    HttpServer::new(move || {
        App::new()
            .app_data(web::Data::new(state.clone()))
            .wrap(limiter.clone())
            .wrap(Logger::default().exclude("/auth/callback"))
            // Outermost so rate-limited and error responses are counted too.
            .wrap(from_fn(metrics_middleware::track_metrics))
            .configure(routes::web_config)
            .configure(routes::api_config)
    })
    .bind((host.as_str(), port))?
    .run()
    .await?;

    Ok(())
}
