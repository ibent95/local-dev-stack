"""``LDAP_*`` settings: validate the optional directory parameters."""

from dataclasses import dataclass
from urllib.parse import urlparse

from .env import ConfigError, boolean, setting


@dataclass(frozen=True)
class Ldap:
    """Validated LDAP connection settings."""

    url: str
    starttls: bool
    timeout: int
    bind_dn: str | None
    bind_password: str | None
    insecure: bool


def load() -> Ldap | None:
    """Read LDAP_*. Returns None when LDAP_ENABLED is false."""
    if not boolean(setting("LDAP_ENABLED"), "LDAP_ENABLED", False):
        return None
    raw_url = setting("LDAP_URL")
    if not raw_url:
        raise ConfigError("LDAP_URL is required when LDAP_ENABLED is true")
    parsed = urlparse(raw_url)
    try:
        parsed_port = parsed.port
    except ValueError as error:
        raise ConfigError(
            "LDAP_URL must contain only an LDAP(S) host and optional nonzero port, without credentials"
        ) from error
    if (
        parsed.scheme not in ("ldap", "ldaps")
        or not parsed.hostname
        or parsed.username
        or parsed.password
        or parsed.path not in ("", "/")
        or parsed.query
        or parsed.fragment
        or parsed_port == 0
    ):
        raise ConfigError(
            "LDAP_URL must contain only an LDAP(S) host and optional nonzero port, without credentials"
        )
    starttls = boolean(setting("LDAP_STARTTLS"), "LDAP_STARTTLS", False)
    allow_insecure = boolean(
        setting("LDAP_ALLOW_INSECURE"), "LDAP_ALLOW_INSECURE", False
    )
    if parsed.scheme == "ldaps" and starttls:
        raise ConfigError("LDAP_STARTTLS requires an ldap:// URL, not ldaps://")
    if parsed.scheme == "ldap" and not starttls and not allow_insecure:
        raise ConfigError(
            "LDAP requires ldaps:// or LDAP_STARTTLS=true; set LDAP_ALLOW_INSECURE=true only for development"
        )
    dn = setting("LDAP_BIND_DN")
    password = setting("LDAP_BIND_PASSWORD")
    if (dn is None) != (password is None):
        raise ConfigError(
            "LDAP_BIND_DN and LDAP_BIND_PASSWORD must both be set or both be empty"
        )
    timeout = setting("LDAP_TIMEOUT_SECONDS") or "10"
    if not timeout.isdigit() or not 1 <= int(timeout) <= 3600:
        raise ConfigError("LDAP_TIMEOUT_SECONDS must be from 1 to 3600")
    return Ldap(
        url=raw_url,
        starttls=starttls,
        timeout=int(timeout),
        bind_dn=dn,
        bind_password=password,
        insecure=parsed.scheme == "ldap" and not starttls,
    )
