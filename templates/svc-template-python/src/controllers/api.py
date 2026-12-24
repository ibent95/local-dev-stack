"""JSON controller."""

import socket

from src.shared import utility

Response = tuple[int, str, bytes]


def index() -> Response:
    """Backing services on lds-network: mysql:3306 postgres:5432 redis:6379 ..."""
    return utility().send(
        utility().ok(
            {
                "service": "svc-template-python",
                "message": "Hello from Python (http.server)",
                "hostname": socket.gethostname(),
            },
            "OK",
        )
    )
