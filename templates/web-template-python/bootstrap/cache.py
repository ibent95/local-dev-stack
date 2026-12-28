"""Build the file, database or Redis cache."""

from config.cache import Cache as CacheConfig
from src.shared.cache import DatabaseCache, FileCache, RedisCache
from src.shared.database import Database
from src.shared.redis import RedisService


def configure(
    config: CacheConfig,
    database: Database | None,
    redis: RedisService | None,
):
    if config.driver == "file":
        return FileCache(config.root, config.prefix)
    if config.driver == "database":
        if database is None:
            raise RuntimeError("CACHE_DRIVER=database requires a database connection")
        return DatabaseCache(database, config.prefix)
    if config.driver == "redis":
        if redis is None:
            raise RuntimeError("CACHE_DRIVER=redis requires a Redis connection")
        return RedisCache(redis, config.prefix)
    raise RuntimeError(f"unsupported cache driver {config.driver!r}")
