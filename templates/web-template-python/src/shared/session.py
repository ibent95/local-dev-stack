"""Authentication helpers for handlers and page chrome.

Handlers use these helpers instead of reading the session cookie themselves.
Existing page and health routes stay public: protect application routes
explicitly with ``require_session`` or ``require_role``.
"""

from .keycloak import KeycloakError, KeycloakService


def optional_session(cookie_value: str | None, keycloak: KeycloakService | None, cache):
    """Return the signed-in session, or None when anonymous or auth is disabled."""
    if keycloak is None:
        return None
    return keycloak.session(cache, cookie_value)


def require_session(cookie_value: str | None, keycloak: KeycloakService | None, cache):
    """Return the session or raise KeycloakError (404 disabled, 401 anonymous)."""
    if keycloak is None:
        raise KeycloakError("not_found", "auth is disabled")
    session = keycloak.session(cache, cookie_value)
    if session is None:
        raise KeycloakError("rejected", "login required")
    return session


def require_role(
    cookie_value: str | None,
    keycloak: KeycloakService | None,
    cache,
    role: str,
):
    """Return the session when it holds ``role`` or raise KeycloakError (403)."""
    session = require_session(cookie_value, keycloak, cache)
    if role not in session.get("roles", []):
        raise KeycloakError("forbidden", "role required")
    return session


def auth_context(cookie_value: str | None, keycloak: KeycloakService | None, cache) -> dict:
    """Page chrome values: auth enabled, signed-in name and logout CSRF token."""
    if keycloak is None:
        return {
            "auth_enabled": False,
            "signed_in": False,
            "user_name": "",
            "logout_token": "",
        }
    session = keycloak.session(cache, cookie_value)
    if session is None:
        return {
            "auth_enabled": True,
            "signed_in": False,
            "user_name": "",
            "logout_token": "",
        }
    return {
        "auth_enabled": True,
        "signed_in": True,
        "user_name": str(session.get("name", "")),
        "logout_token": str(session.get("logout_token", "")),
    }


def status_for(error: KeycloakError) -> int:
    """HTTP status for a helper error kind."""
    return {
        "not_found": 404,
        "flow": 400,
        "rejected": 401,
        "forbidden": 403,
        "unavailable": 503,
    }.get(error.kind, 500)
