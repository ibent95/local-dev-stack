"""Readiness probe: 200 only while the database answers."""

from src.shared import utility

Response = tuple[int, dict, bytes]


def index(services) -> Response:
    try:
        services.database.ping()
    except Exception as error:  # noqa: BLE001 - health reports any failure as 503
        utility().error_log(f"health check failed: {error}")
        return (
            503,
            {"Content-Type": "text/plain; charset=utf-8"},
            b"unavailable",
        )
    return 200, {"Content-Type": "text/plain; charset=utf-8"}, b"ok"
