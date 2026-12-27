"""In-memory fixed-window rate limit for write requests.

``POST``, ``PUT``, ``PATCH`` and ``DELETE`` are counted per client IP in a
fixed window; other methods pass through. Behind a reverse proxy the client IP
comes from ``X-Forwarded-For``; only ``trusted_hops`` proxies on the right of
that chain are trusted.
"""

import ipaddress
import threading
import time

MAX_KEYS = 10_000
WRITE_METHODS = frozenset({"POST", "PUT", "PATCH", "DELETE"})


def is_write_method(method: str) -> bool:
    """True for methods the limiter counts."""
    return method.upper() in WRITE_METHODS


def _parse_ip(value: str) -> str | None:
    try:
        return str(ipaddress.ip_address(value.strip()))
    except ValueError:
        return None


def client_ip(forwarded_for: str | None, peer: str | None, trusted_hops: int) -> str:
    """Client IP used as the limiter key."""
    peer_ip = _parse_ip(peer) if peer else None
    fallback = peer_ip or "unknown"
    if trusted_hops == 0:
        return fallback
    chain = [part.strip() for part in (forwarded_for or "").split(",") if part.strip()]
    if peer:
        chain.append(peer)
    index = len(chain) - 1 - trusted_hops
    if index < 0:
        return fallback
    return _parse_ip(chain[index]) or fallback


class RateLimiter:
    """Fixed-window limiter; :meth:`allow` counts one write for a request."""

    def __init__(self, limit: int, window_seconds: float, trusted_hops: int = 0) -> None:
        self.limit = limit
        self.window = float(window_seconds)
        self.trusted_hops = trusted_hops
        self._hits: dict[str, tuple[float, int]] = {}
        self._lock = threading.Lock()

    def check(self, key: str, now: float | None = None) -> bool:
        """Count one request for ``key``; False when the window is exhausted."""
        now = time.monotonic() if now is None else now
        with self._lock:
            if len(self._hits) >= MAX_KEYS:
                self._hits = {
                    item: window
                    for item, window in self._hits.items()
                    if now - window[0] < self.window
                }
            started, count = self._hits.get(key, (now, 0))
            if now - started >= self.window:
                started, count = now, 0
            if count >= self.limit:
                self._hits[key] = (started, count)
                return False
            self._hits[key] = (started, count + 1)
            return True

    def key_for(self, request: object) -> str:
        """Client IP key for a request object with headers and remote_addr."""
        headers = getattr(request, "headers", {})
        return client_ip(
            headers.get("x-forwarded-for"),
            getattr(request, "remote_addr", None),
            self.trusted_hops,
        )

    def allow(self, request: object, now: float | None = None) -> bool:
        """Return True when the request may proceed."""
        return self.check(self.key_for(request), now)
