"""``REDIS_*`` settings: resolve an optional Redis URL."""

from dataclasses import dataclass
from urllib.parse import quote, urlparse

from .env import ConfigError, boolean, port, setting


@dataclass(frozen=True)
class Redis:
    """Resolved Redis connection URL."""

    url: str


def load(required_for_cache: bool = False) -> Redis | None:
    """Resolve REDIS_*. Returns None when Redis is disabled and not required."""
    enabled = boolean(setting("REDIS_ENABLED"), "REDIS_ENABLED", False)
    if not enabled and not required_for_cache:
        return None

    raw = setting("REDIS_URL")
    if raw:
        parsed = urlparse(raw)
        if parsed.scheme not in ("redis", "rediss") or not parsed.hostname:
            raise ConfigError("REDIS_URL must be a redis:// or rediss:// URL")
        if parsed.username and parsed.password is None:
            raise ConfigError("REDIS_URL requires a password with its username")
        return Redis(url=raw)

    username = setting("REDIS_USERNAME")
    password = setting("REDIS_PASSWORD")
    if username and not password:
        raise ConfigError("REDIS_PASSWORD is required when REDIS_USERNAME is set")
    database = setting("REDIS_DATABASE") or "0"
    if not database.isdigit():
        raise ConfigError("REDIS_DATABASE must be a non-negative integer")
    host = setting("REDIS_HOST") or "redis"
    if any(char in host for char in "/?#@ "):
        raise ConfigError("REDIS_HOST must be a valid hostname or IP address")
    redis_port = port("REDIS_PORT", 6379)
    auth = ""
    if username and password:
        auth = f"{quote(username, safe='')}:{quote(password, safe='')}@"
    elif password:
        auth = f":{quote(password, safe='')}@"
    return Redis(url=f"redis://{auth}{host}:{redis_port}/{int(database)}")
