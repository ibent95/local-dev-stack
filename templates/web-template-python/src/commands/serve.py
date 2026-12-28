"""Composition root: read config, then hand it to bootstrap."""

from pathlib import Path

from bootstrap import cache as cache_bootstrap
from bootstrap import database as database_bootstrap
from bootstrap import keycloak as keycloak_bootstrap
from bootstrap import ldap as ldap_bootstrap
from bootstrap import redis as redis_bootstrap
from bootstrap import routes, search as search_bootstrap, server, storage as storage_bootstrap
from config import app as app_config
from config import auth as auth_config
from config import cache as cache_config
from config import database as database_config
from config import keycloak as keycloak_config
from config import ldap as ldap_config
from config import rate_limit as rate_limit_config
from config import redis as redis_config
from config import search as search_config
from config import storage as storage_config
from src.shared import configure, utility
from src.shared.ratelimit import RateLimiter


def run() -> None:
    """Validate the settings, build the services and serve the web app."""
    app = app_config.load()
    database_cfg = database_config.load()
    cache_cfg = cache_config.load()
    auth_cfg = auth_config.load()
    redis_cfg = redis_config.load(required_for_cache=cache_cfg.driver == "redis")
    ldap_cfg = ldap_config.load()
    storage_cfg = storage_config.load()
    throttle = rate_limit_config.load()
    search_cfg = search_config.load()
    keycloak_cfg = keycloak_config.load() if auth_cfg.enabled else None

    configure(app.log_level)
    database = database_bootstrap.configure(database_cfg)
    redis = redis_bootstrap.configure(redis_cfg)
    cache = cache_bootstrap.configure(cache_cfg, database, redis)
    search = search_bootstrap.configure(search_cfg)
    keycloak = keycloak_bootstrap.configure(keycloak_cfg)
    ldap = ldap_bootstrap.configure(ldap_cfg)
    storage = storage_bootstrap.configure(storage_cfg)
    limiter = RateLimiter(
        throttle.requests, throttle.window_seconds, throttle.trusted_hops
    )

    services = server.Services(
        app=app,
        database=database,
        cache=cache,
        redis=redis,
        storage=storage,
        keycloak=keycloak,
        ldap=ldap,
        search=search,
        limiter=limiter,
        hostname=app.hostname,
    )
    utility().info(
        f"write rate limit: {throttle.requests} requests per "
        f"{throttle.window_seconds}s (trusted hops: {throttle.trusted_hops})"
    )
    page = Path("templates/index.html").read_text(encoding="utf-8")
    server.serve(app, services, routes.build_dispatch(services, page))
