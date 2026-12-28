"""Shared cache with file, database and Redis backends.

Keys are hashed with the configured prefix before storage. Values are bytes;
``get`` returns None for missing or expired entries, ``set`` accepts an
optional TTL in seconds and ``delete`` is idempotent.
"""

import base64
import hashlib
import hmac
import json
import os
import tempfile
import threading
import time
from pathlib import Path

from .database import Database
from .redis import RedisService


def _hash_key(prefix: str, key: str) -> str:
    return hashlib.sha256(f"{prefix}:{key}".encode()).hexdigest()


class FileCache:
    """Cache stored as one file per key under ``root``."""

    def __init__(self, root: str, prefix: str) -> None:
        self.root = Path(root)
        self.root.mkdir(parents=True, exist_ok=True)
        self.prefix = prefix
        self._lock = threading.RLock()

    def _path(self, key: str) -> Path:
        digest = _hash_key(self.prefix, key)
        return self.root / digest[:2] / digest[2:]

    def get(self, key: str) -> bytes | None:
        with self._lock:
            path = self._path(key)
            try:
                raw = json.loads(path.read_text(encoding="utf-8"))
            except FileNotFoundError:
                return None
            except (OSError, ValueError):
                return None
            expires = raw.get("expires")
            if expires is not None and time.time() >= expires:
                try:
                    path.unlink()
                except FileNotFoundError:
                    pass
                return None
            try:
                return base64.b64decode(raw["value"])
            except (KeyError, ValueError):
                return None

    def set(self, key: str, value: bytes, ttl: float | None = None) -> None:
        if ttl is not None and ttl <= 0:
            raise ValueError("ttl must be positive")
        with self._lock:
            path = self._path(key)
            path.parent.mkdir(parents=True, exist_ok=True)
            payload = {
                "value": base64.b64encode(value).decode("ascii"),
                "expires": None if ttl is None else time.time() + ttl,
            }
            descriptor, temporary = tempfile.mkstemp(dir=path.parent, prefix=".tmp-")
            try:
                with os.fdopen(descriptor, "w", encoding="utf-8") as handle:
                    json.dump(payload, handle)
                os.replace(temporary, path)
            finally:
                if os.path.exists(temporary):
                    os.unlink(temporary)

    def delete(self, key: str) -> None:
        with self._lock:
            try:
                self._path(key).unlink()
            except FileNotFoundError:
                pass

    def delete_if_value(self, key: str, expected: bytes) -> bool:
        with self._lock:
            current = self.get(key)
            if current is None or not hmac.compare_digest(current, expected):
                return False
            self.delete(key)
            return True


class DatabaseCache:
    """Cache stored in the reserved ``lds_cache_entries`` table."""

    def __init__(self, database: Database, prefix: str) -> None:
        self.database = database
        self.prefix = prefix
        self._lock = threading.RLock()
        self.database.execute(
            "CREATE TABLE IF NOT EXISTS lds_cache_entries ("
            "cache_key VARCHAR(255) PRIMARY KEY, "
            "cache_value TEXT NOT NULL, "
            "expires_at BIGINT NULL)"
        )

    def get(self, key: str) -> bytes | None:
        digest = _hash_key(self.prefix, key)
        rows = self.database.query(
            self.database.sql(
                "SELECT cache_value, expires_at FROM lds_cache_entries WHERE cache_key = ?"
            ),
            (digest,),
        )
        if not rows:
            return None
        expires = rows[0]["expires_at"]
        if expires is not None and time.time() >= float(expires):
            self.delete(key)
            return None
        try:
            return base64.b64decode(rows[0]["cache_value"])
        except (KeyError, ValueError):
            return None

    def set(self, key: str, value: bytes, ttl: float | None = None) -> None:
        if ttl is not None and ttl <= 0:
            raise ValueError("ttl must be positive")
        digest = _hash_key(self.prefix, key)
        encoded = base64.b64encode(value).decode("ascii")
        expires = None if ttl is None else int(time.time() + ttl)
        if self.database.driver in ("sqlite", "postgres"):
            statement = (
                "INSERT INTO lds_cache_entries (cache_key, cache_value, expires_at) "
                "VALUES (?, ?, ?) ON CONFLICT (cache_key) DO UPDATE SET "
                "cache_value = excluded.cache_value, expires_at = excluded.expires_at"
            )
        else:
            statement = (
                "INSERT INTO lds_cache_entries (cache_key, cache_value, expires_at) "
                "VALUES (?, ?, ?) ON DUPLICATE KEY UPDATE "
                "cache_value = VALUES(cache_value), expires_at = VALUES(expires_at)"
            )
        with self._lock:
            self.database.execute(self.database.sql(statement), (digest, encoded, expires))

    def delete(self, key: str) -> None:
        digest = _hash_key(self.prefix, key)
        with self._lock:
            self.database.execute(
                self.database.sql("DELETE FROM lds_cache_entries WHERE cache_key = ?"),
                (digest,),
            )

    def delete_if_value(self, key: str, expected: bytes) -> bool:
        with self._lock:
            current = self.get(key)
            if current is None or not hmac.compare_digest(current, expected):
                return False
            self.delete(key)
            return True


class RedisCache:
    """Cache backed by Redis through ``RedisService``."""

    def __init__(self, redis: RedisService, prefix: str) -> None:
        self.redis = redis
        self.prefix = prefix

    def _key(self, key: str) -> str:
        return f"lds:cache:{_hash_key(self.prefix, key)}"

    def get(self, key: str) -> bytes | None:
        return self.redis.get(self._key(key))

    def set(self, key: str, value: bytes, ttl: float | None = None) -> None:
        if ttl is not None and ttl <= 0:
            raise ValueError("ttl must be positive")
        ttl_ms = None if ttl is None else max(1, int(ttl * 1000))
        self.redis.set(self._key(key), value, ttl_ms)

    def delete(self, key: str) -> None:
        self.redis.delete(self._key(key))

    def delete_if_value(self, key: str, expected: bytes) -> bool:
        return self.redis.delete_if_value(self._key(key), expected)
