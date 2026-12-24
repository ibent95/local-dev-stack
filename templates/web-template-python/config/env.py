"""Shared environment readers and validators.

Every function raises ConfigError with the variable name, so a bad value stops
the process at startup instead of failing later.
"""

import os
from urllib.parse import urlparse

LOG_LEVELS = ("error", "warn", "info", "debug", "trace")


class ConfigError(ValueError):
    """An environment variable has an invalid value."""


def setting(name: str) -> str | None:
    """Return ``name`` trimmed, or None when unset or empty."""
    value = os.environ.get(name, "").strip()
    return value or None


def port(name: str, fallback: int) -> int:
    """Read ``name`` as a TCP port."""
    value = setting(name)
    if value is None:
        return fallback
    if not value.isdigit() or not 1 <= int(value) <= 65535:
        raise ConfigError(f"{name} must be a port from 1 to 65535, got {value!r}")
    return int(value)


def ip_address(name: str, fallback: str) -> str:
    """Read ``name`` as an IPv4/IPv6 address."""
    value = setting(name)
    if value is None:
        return fallback
    parts = value.split(".")
    if len(parts) == 4 and all(part.isdigit() and 0 <= int(part) <= 255 for part in parts):
        return value
    if ":" in value:
        return value
    raise ConfigError(f"{name} must be a valid IP address, got {value!r}")


def url(name: str, schemes: tuple[str, ...]) -> str | None:
    """Read ``name`` as a URL with one of ``schemes``; None when unset."""
    value = setting(name)
    if value is None:
        return None
    parsed = urlparse(value)
    if not parsed.scheme or not parsed.netloc:
        raise ConfigError(f"{name} is not a valid URL")
    if parsed.scheme not in schemes:
        raise ConfigError(f"{name} must use one of: {', '.join(schemes)}")
    return value
