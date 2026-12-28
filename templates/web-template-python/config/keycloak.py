"""``KEYCLOAK_*`` settings: validate the OIDC client configuration."""

from dataclasses import dataclass
from urllib.parse import urlparse

from .env import ConfigError, boolean, setting


@dataclass(frozen=True)
class Keycloak:
    """Validated OIDC client settings."""

    issuer: str
    internal_issuer: str
    client_id: str
    client_secret: str | None
    redirect_uri: str
    post_logout_redirect_uri: str
    allow_insecure_http: bool
    session_ttl: int
    timeout: int


def _required(value: str | None, name: str) -> str:
    if not value:
        raise ConfigError(f"{name} is required for AUTH_DRIVER=keycloak")
    return value


def _endpoint(value: str, name: str, allow_http: bool) -> str:
    parsed = urlparse(value)
    try:
        port = parsed.port
    except ValueError as error:
        raise ConfigError(
            f"{name} must be a URL without credentials, query, or fragment"
        ) from error
    if (
        parsed.scheme not in ("http", "https")
        or not parsed.hostname
        or parsed.username
        or parsed.password
        or parsed.query
        or parsed.fragment
        or port == 0
    ):
        raise ConfigError(
            f"{name} must be a URL without credentials, query, or fragment"
        )
    if parsed.scheme == "http" and not allow_http:
        raise ConfigError(
            "Keycloak HTTP requires KEYCLOAK_ALLOW_INSECURE_HTTP=true for development"
        )
    return value


def _seconds(name: str, fallback: int, minimum: int, maximum: int) -> int:
    value = setting(name)
    if value is None:
        return fallback
    if not value.isdigit() or not minimum <= int(value) <= maximum:
        raise ConfigError(f"{name} must be from {minimum} to {maximum}")
    return int(value)


def load() -> Keycloak:
    """Read and validate KEYCLOAK_* for AUTH_DRIVER=keycloak."""
    allow_http = boolean(
        setting("KEYCLOAK_ALLOW_INSECURE_HTTP"),
        "KEYCLOAK_ALLOW_INSECURE_HTTP",
        False,
    )
    issuer = _endpoint(
        _required(setting("KEYCLOAK_ISSUER"), "KEYCLOAK_ISSUER"),
        "KEYCLOAK_ISSUER",
        allow_http,
    )
    internal_raw = setting("KEYCLOAK_INTERNAL_ISSUER")
    internal = (
        _endpoint(internal_raw, "KEYCLOAK_INTERNAL_ISSUER", allow_http)
        if internal_raw
        else issuer
    )
    for name, value in (
        ("KEYCLOAK_ISSUER", issuer),
        ("KEYCLOAK_INTERNAL_ISSUER", internal),
    ):
        path = urlparse(value).path
        if path == "/" or path.endswith("/"):
            raise ConfigError(
                f"{name} must be a realm issuer without a trailing slash"
            )
    client_id = _required(setting("KEYCLOAK_CLIENT_ID"), "KEYCLOAK_CLIENT_ID")
    if len(client_id) > 256:
        raise ConfigError("KEYCLOAK_CLIENT_ID must be nonempty and at most 256 bytes")
    client_secret = setting("KEYCLOAK_CLIENT_SECRET")
    if client_secret is not None and not client_secret.strip():
        raise ConfigError("KEYCLOAK_CLIENT_SECRET must not be blank")
    redirect_uri = _endpoint(
        _required(setting("KEYCLOAK_REDIRECT_URI"), "KEYCLOAK_REDIRECT_URI"),
        "KEYCLOAK_REDIRECT_URI",
        allow_http,
    )
    redirect_parsed = urlparse(redirect_uri)
    if redirect_parsed.path != "/auth/callback":
        raise ConfigError("KEYCLOAK_REDIRECT_URI must end in /auth/callback")
    default_logout = f"{redirect_parsed.scheme}://{redirect_parsed.netloc}/"
    logout_raw = setting("KEYCLOAK_POST_LOGOUT_REDIRECT_URI")
    post_logout = (
        _endpoint(logout_raw, "KEYCLOAK_POST_LOGOUT_REDIRECT_URI", allow_http)
        if logout_raw
        else default_logout
    )
    logout_parsed = urlparse(post_logout)
    if (
        logout_parsed.scheme != redirect_parsed.scheme
        or logout_parsed.netloc != redirect_parsed.netloc
    ):
        raise ConfigError(
            "KEYCLOAK_POST_LOGOUT_REDIRECT_URI must have the callback's origin"
        )
    return Keycloak(
        issuer=issuer,
        internal_issuer=internal,
        client_id=client_id,
        client_secret=client_secret,
        redirect_uri=redirect_uri,
        post_logout_redirect_uri=post_logout,
        allow_insecure_http=allow_http,
        session_ttl=_seconds("KEYCLOAK_SESSION_TTL_SECONDS", 3600, 60, 86400),
        timeout=_seconds("KEYCLOAK_TIMEOUT_SECONDS", 10, 1, 60),
    )
