"""Optional Redis connection and small byte helpers."""

import base64


class RedisService:
    """Thin wrapper around the ``redis`` package."""

    _DELETE_IF_VALUE = (
        "if redis.call('get', KEYS[1]) == ARGV[1] then "
        "return redis.call('del', KEYS[1]) else return 0 end"
    )

    def __init__(self, url: str) -> None:
        try:
            import redis
        except ImportError as error:
            raise RuntimeError(
                "Redis support requires the 'redis' package (pip install -r requirements.txt)"
            ) from error
        self._redis = redis.Redis.from_url(
            url, decode_responses=True, socket_timeout=10, socket_connect_timeout=10
        )

    def ping(self) -> None:
        """Raise RuntimeError when Redis does not answer."""
        try:
            self._redis.ping()
        except Exception as error:
            raise RuntimeError(f"Redis connection failed: {error}") from error

    def get(self, key: str) -> bytes | None:
        value = self._redis.get(key)
        if value is None:
            return None
        return base64.b64decode(value)

    def set(self, key: str, value: bytes, ttl_ms: int | None = None) -> None:
        encoded = base64.b64encode(value).decode("ascii")
        if ttl_ms is None:
            self._redis.set(key, encoded)
        else:
            self._redis.set(key, encoded, px=max(1, int(ttl_ms)))

    def delete(self, key: str) -> None:
        self._redis.delete(key)

    def delete_if_value(self, key: str, expected: bytes) -> bool:
        encoded = base64.b64encode(expected).decode("ascii")
        return bool(self._redis.eval(self._DELETE_IF_VALUE, 1, key, encoded))

    def client(self):
        """Return the underlying redis client for other commands."""
        return self._redis

    def close(self) -> None:
        try:
            self._redis.close()
        except Exception:
            pass
