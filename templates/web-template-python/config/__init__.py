"""Declarative configuration - the Laravel ``config/`` counterpart.

Each module turns environment variables into typed, validated values and never
opens a connection; ``env.py`` holds the shared readers and validators.
"""

from . import app, auth, cache, database, keycloak, ldap, rate_limit, redis, search, storage
from .env import ConfigError

__all__ = [
    "ConfigError",
    "app",
    "auth",
    "cache",
    "database",
    "keycloak",
    "ldap",
    "rate_limit",
    "redis",
    "search",
    "storage",
]
