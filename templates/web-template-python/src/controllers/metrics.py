"""GET /metrics: process HTTP counters in Prometheus text format."""

from src.shared import metrics

Response = tuple[int, dict, bytes]


def index() -> Response:
    return (
        200,
        {"Content-Type": "text/plain; version=0.0.4; charset=utf-8"},
        metrics.render().encode(),
    )
