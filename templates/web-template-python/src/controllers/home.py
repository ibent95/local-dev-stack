"""Home page controller."""

import socket

Response = tuple[int, str, bytes]


def index(page: str) -> Response:
    """Render the page template with the container hostname."""
    body = page.replace("{{host}}", socket.gethostname())
    return 200, "text/html; charset=utf-8", body.encode()
