"""Route table: static files, /health, /metrics, optional auth and the page."""

import mimetypes
from pathlib import Path
from urllib.parse import unquote

from src.controllers import auth as auth_controller
from src.controllers import health, home, metrics
from src.shared import utility
from src.shared.keycloak import KeycloakError

STATIC_ROOT = Path("static")

Response = tuple[int, dict, bytes]


def _text(status: int, message: str) -> Response:
    return status, {"Content-Type": "text/plain; charset=utf-8"}, message.encode()


def _method_not_allowed() -> Response:
    return _text(405, "method not allowed")


def static(path: str) -> Response:
    """Serve one file from ``static/``, refusing paths outside it."""
    root = STATIC_ROOT.resolve()
    target = (STATIC_ROOT / unquote(path[len("/static/") :])).resolve()
    if root not in target.parents or not target.is_file():
        return _text(404, "not found")
    content_type = mimetypes.guess_type(target.name)[0] or "application/octet-stream"
    return 200, {"Content-Type": content_type}, target.read_bytes()


def build_dispatch(services, page: str):
    """Build the dispatcher; the page template is read once at startup."""

    def dispatch(request) -> Response:
        method = request.method.upper()
        path = request.path

        if path.startswith("/static/"):
            return static(path) if method == "GET" else _method_not_allowed()
        if path == "/health":
            return health.index(services) if method == "GET" else _method_not_allowed()
        if path == "/metrics":
            return metrics.index() if method == "GET" else _method_not_allowed()
        if path.startswith("/auth/"):
            expected = "POST" if path == "/auth/logout" else "GET"
            if method != expected:
                return _method_not_allowed()
            if services.keycloak is None:
                return _text(404, "auth is disabled")
            try:
                if path == "/auth/login":
                    return auth_controller.login(services, request)
                if path == "/auth/callback":
                    return auth_controller.callback(services, request)
                if path == "/auth/me":
                    return auth_controller.me(services, request)
                if path == "/auth/logout":
                    return auth_controller.logout(services, request)
            except KeycloakError as error:
                return auth_controller.error_response(error)
            return _text(404, "not found")
        if path == "/":
            if method != "GET":
                return _method_not_allowed()
            try:
                return home.index(services, page, request)
            except KeycloakError as error:
                utility().error_log(f"page auth error: {error}")
                return auth_controller.error_response(error)
            except home.RequestError as error:
                return _text(error.status, error.message)
        if path == "/greet":
            if method != "POST":
                return _method_not_allowed()
            try:
                return home.greet(services, request)
            except home.RequestError as error:
                return _text(error.status, error.message)
        return _text(404, "not found")

    return dispatch
