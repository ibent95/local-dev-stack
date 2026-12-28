"""Route table: /health, the JSON controller and /static.

Add a handler in ``src/controllers`` and register it here. A handler returns
``(status, content_type, body)``.
"""

import mimetypes
from pathlib import Path
from typing import Callable

from src.controllers import api, health

Response = tuple[int, str, bytes]
Dispatch = Callable[[str], Response]

STATIC_ROOT = Path("static")


def routes() -> Dispatch:
    """Build the dispatcher."""

    def dispatch(path: str) -> Response:
        if path == "/health":
            return health.index()
        if path == "/":
            return api.index()
        if path.startswith("/static/"):
            return static(path)
        return 404, "text/plain; charset=utf-8", b"not found"

    return dispatch


def static(path: str) -> Response:
    """Serve one file from ``static/``, refusing paths outside it."""
    root = STATIC_ROOT.resolve()
    target = (STATIC_ROOT / path[len("/static/") :]).resolve()
    if root not in target.parents or not target.is_file():
        return 404, "text/plain; charset=utf-8", b"not found"
    content_type = mimetypes.guess_type(target.name)[0] or "application/octet-stream"
    return 200, content_type, target.read_bytes()
