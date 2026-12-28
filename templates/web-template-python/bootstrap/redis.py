"""Connect the optional Redis client; a failed ping stops startup."""

from config.redis import Redis as RedisConfig
from src.shared.redis import RedisService


def configure(config: RedisConfig | None) -> RedisService | None:
    if config is None:
        return None
    service = RedisService(config.url)
    service.ping()
    return service
