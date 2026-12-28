"""Keycloak login, callback, identity and logout handlers."""

import json
from urllib.parse import parse_qs

from src.shared import utility
from src.shared.keycloak import KeycloakError
from src.shared.session import optional_session, status_for

Response = tuple[int, dict, bytes]
_MESSAGES = {
    400: "invalid or expired login",
    401: "authentication failed",
    403: "forbidden",
    404: "auth is disabled",
    503: "authentication provider unavailable",
}


def error_response(error: KeycloakError) -> Response:
    status = status_for(error)
    if status >= 500:
        utility().error_log(f"auth error: {error}")
    headers = {"Cache-Control": "no-store"}
    if status == 401:
        headers["Referrer-Policy"] = "no-referrer"
    return status, headers, _MESSAGES.get(status, "internal server error").encode()


def _first(query: dict[str, list[str]], key: str) -> str:
    values = query.get(key) or []
    return values[0] if values else ""


def login(services, request) -> Response:
    url, cookie = services.keycloak.begin(services.cache)
    return (
        302,
        {
            "Location": url,
            "Cache-Control": "no-store",
            "Referrer-Policy": "no-referrer",
            "Set-Cookie": cookie,
        },
        b"",
    )


def callback(services, request) -> Response:
    keycloak = services.keycloak
    query = request.query
    auth_headers = {"Cache-Control": "no-store", "Referrer-Policy": "no-referrer"}
    if _first(query, "error"):
        error = KeycloakError("rejected", "authentication failed")
        status = status_for(error)
        return status, auth_headers, _MESSAGES[status].encode()
    issuer = _first(query, "iss")
    if issuer and not keycloak.matches_issuer(issuer):
        error = KeycloakError("flow", "invalid or expired login")
        status = status_for(error)
        return status, auth_headers, _MESSAGES[status].encode()
    if len(query.get("state") or []) > 1 or len(query.get("code") or []) > 1:
        error = KeycloakError("flow", "invalid or expired login")
        status = status_for(error)
        return status, auth_headers, _MESSAGES[status].encode()
    flow_id = request.cookies.get(keycloak.flow_cookie)
    previous = request.cookies.get(keycloak.session_cookie)
    cookie = keycloak.complete(
        services.cache,
        flow_id,
        _first(query, "state"),
        _first(query, "code"),
        previous,
    )
    headers = dict(auth_headers)
    headers["Location"] = "/"
    headers["Set-Cookie"] = [cookie, keycloak.clear_flow_cookie()]
    return 303, headers, b""


def me(services, request) -> Response:
    keycloak = services.keycloak
    cookie = request.cookies.get(keycloak.session_cookie)
    session = optional_session(cookie, keycloak, services.cache)
    headers = {"Cache-Control": "no-store"}
    if session is None:
        return 401, headers, b""
    identity = {
        "subject": str(session.get("subject", "")),
        "name": str(session.get("name", "")),
    }
    roles = session.get("roles") or []
    if roles:
        identity["roles"] = roles
    headers["Content-Type"] = "application/json; charset=utf-8"
    return 200, headers, json.dumps(identity).encode()


def logout(services, request) -> Response:
    keycloak = services.keycloak
    headers = {"Cache-Control": "no-store", "Referrer-Policy": "no-referrer"}
    try:
        fields = parse_qs(request.body.decode("utf-8"), keep_blank_values=True)
    except UnicodeDecodeError:
        return 400, headers, b"Bad Request"
    cookie = request.cookies.get(keycloak.session_cookie)
    if not cookie:
        return 401, headers, b""
    token = _first(fields, "token")
    url = keycloak.logout(services.cache, cookie, token)
    if url is None:
        return 403, headers, b""
    headers["Location"] = url
    headers["Set-Cookie"] = keycloak.clear_session_cookie()
    return 303, headers, b""
