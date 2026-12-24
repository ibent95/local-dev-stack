"""Liveness probe used by the stack healthchecks."""

Response = tuple[int, str, bytes]


def index() -> Response:
    return 200, "text/plain; charset=utf-8", b"ok"
