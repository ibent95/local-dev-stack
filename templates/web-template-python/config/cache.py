"""``CACHE_*`` settings: choose the cache backend."""

from dataclasses import dataclass

from .env import ConfigError, setting

DRIVERS = ("file", "database", "redis")


@dataclass(frozen=True)
class Cache:
    """Validated cache settings."""

    driver: str
    root: str
    prefix: str


def load() -> Cache:
    """Read CACHE_DRIVER, CACHE_ROOT and CACHE_PREFIX."""
    driver = (setting("CACHE_DRIVER") or "file").lower()
    if driver not in DRIVERS:
        raise ConfigError("CACHE_DRIVER must be file, database, or redis")
    return Cache(
        driver=driver,
        root=setting("CACHE_ROOT") or "data/cache",
        prefix=setting("CACHE_PREFIX") or "web-template-python",
    )
