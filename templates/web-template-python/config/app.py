"""``APP_ENV``, ``APP_DEBUG``, ``BIND_ADDR``, ``PORT``, ``LOG_LEVEL`` and ``HOSTNAME``."""

import socket
from dataclasses import dataclass

from .env import LOG_LEVELS, ConfigError, boolean, ip_address, port, setting


@dataclass(frozen=True)
class App:
    """Validated HTTP listener settings."""

    environment: str
    debug: bool
    bind_addr: str
    port: int
    log_level: str
    hostname: str


def parse_environment(value: str | None) -> str:
    """Parse APP_ENV; unset means production."""
    if value is None or not value.strip():
        return "production"
    lowered = value.strip().lower()
    if lowered in ("develop", "development", "dev", "local"):
        return "develop"
    if lowered in ("staging", "stage"):
        return "staging"
    if lowered in ("production", "prod"):
        return "production"
    raise ConfigError(
        f"APP_ENV must be develop, staging or production, got {value!r}"
    )


def load() -> App:
    """Read and validate the listener settings."""
    environment = parse_environment(setting("APP_ENV"))
    debug = boolean(setting("APP_DEBUG"), "APP_DEBUG", environment == "develop")
    log_level = (setting("LOG_LEVEL") or "").lower()
    if not log_level:
        log_level = "debug" if environment == "develop" else "info"
    if log_level not in LOG_LEVELS:
        raise ConfigError(
            f"LOG_LEVEL must be error, warn, info, debug, or trace, got {log_level!r}"
        )
    hostname = setting("HOSTNAME") or socket.gethostname() or "unknown"
    return App(
        environment=environment,
        debug=debug,
        bind_addr=ip_address("BIND_ADDR", "0.0.0.0"),
        port=port("PORT", 8000),
        log_level=log_level,
        hostname=hostname,
    )
