"""``RATE_LIMIT_*``: write-request throttling for the in-memory limiter."""

from dataclasses import dataclass

from .env import whole_number


@dataclass(frozen=True)
class RateLimit:
    """Validated write-request throttle settings."""

    requests: int
    window_seconds: int
    trusted_hops: int


def load() -> RateLimit:
    """Read RATE_LIMIT_REQUESTS, RATE_LIMIT_WINDOW_SECONDS and RATE_LIMIT_TRUSTED_HOPS."""
    return RateLimit(
        requests=whole_number("RATE_LIMIT_REQUESTS", 60, 1),
        window_seconds=whole_number("RATE_LIMIT_WINDOW_SECONDS", 60, 1),
        trusted_hops=whole_number("RATE_LIMIT_TRUSTED_HOPS", 0, 0),
    )
