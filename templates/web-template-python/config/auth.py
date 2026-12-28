"""``AUTH_*``: choose the optional authentication driver."""

from dataclasses import dataclass

from .env import ConfigError, boolean, setting


@dataclass(frozen=True)
class Auth:
    """Selected authentication driver."""

    enabled: bool = False
    driver: str = ""


def load() -> Auth:
    """Read AUTH_ENABLED and AUTH_DRIVER. Authentication is off by default."""
    if not boolean(setting("AUTH_ENABLED"), "AUTH_ENABLED", False):
        return Auth()
    driver = (setting("AUTH_DRIVER") or "keycloak").lower()
    if driver != "keycloak":
        raise ConfigError(f"AUTH_DRIVER must be keycloak, got {driver!r}")
    return Auth(enabled=True, driver="keycloak")
