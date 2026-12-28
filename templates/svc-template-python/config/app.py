"""``BIND_ADDR``, ``PORT`` and ``LOG_LEVEL`` settings."""

from dataclasses import dataclass

from .env import LOG_LEVELS, ConfigError, ip_address, port, setting


@dataclass(frozen=True)
class App:
    """Validated HTTP listener settings."""

    bind_addr: str
    port: int
    log_level: str


def load() -> App:
    """Read the listener settings."""
    log_level = (setting("LOG_LEVEL") or "info").lower()
    if log_level not in LOG_LEVELS:
        raise ConfigError(
            f"LOG_LEVEL must be error, warn, info, debug, or trace, got {log_level!r}"
        )
    return App(
        bind_addr=ip_address("BIND_ADDR", "0.0.0.0"),
        port=port("PORT", 8000),
        log_level=log_level,
    )
