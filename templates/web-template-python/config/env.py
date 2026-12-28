"""Shared environment readers and validators.

Every function raises ConfigError with the variable name, so a bad value stops
the process at startup instead of failing later.
"""

import ipaddress
import os
from urllib.parse import urlparse

LOG_LEVELS = ("error", "warn", "info", "debug", "trace")


class ConfigError(ValueError):
    """An environment variable has an invalid value."""


def setting(name: str) -> str | None:
    """Return ``name`` trimmed, or None when unset or empty."""
    value = os.environ.get(name, "").strip()
    return value or None


def boolean(value: str | None, name: str, fallback: bool = False) -> bool:
    """Read a true/false (or 1/0) value, falling back when unset."""
    if value is None:
        return fallback
    lowered = value.strip().lower()
    if lowered in ("true", "1"):
        return True
    if lowered in ("false", "0"):
        return False
    raise ConfigError(f"{name} must be true or false")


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
    try:
        return str(ipaddress.ip_address(value))
    except ValueError as error:
        raise ConfigError(
            f"{name} must be a valid IP address, got {value!r}"
        ) from error


def url(name: str, schemes: tuple[str, ...]) -> str | None:
    """Read ``name`` as a URL with one of ``schemes``; None when unset."""
    value = setting(name)
    if value is None:
        return None
    parsed = urlparse(value)
    if not parsed.scheme or not parsed.hostname:
        raise ConfigError(f"{name} is not a valid URL")
    if parsed.scheme not in schemes:
        raise ConfigError(f"{name} must use one of: {', '.join(schemes)}")
    return value


def whole_number(name: str, fallback: int, minimum: int) -> int:
    """Read ``name`` as a whole number of at least ``minimum``."""
    value = setting(name)
    if value is None:
        return fallback
    if not value.isdigit():
        if minimum > 0:
            raise ConfigError(
                f"{name} must be a whole number of at least {minimum}"
            )
        raise ConfigError(f"{name} must be a non-negative whole number")
    parsed = int(value)
    if parsed < minimum:
        if minimum > 0:
            raise ConfigError(
                f"{name} must be a whole number of at least {minimum}"
            )
        raise ConfigError(f"{name} must be a non-negative whole number")
    return parsed
