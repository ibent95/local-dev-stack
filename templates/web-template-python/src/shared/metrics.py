"""Process-wide HTTP counters exported as Prometheus text on ``GET /metrics``.

State lives in this process only. Add application-specific counters next to
these and emit them from ``render()``.
"""

import threading

_LOCK = threading.Lock()
_IN_FLIGHT = 0
_REQUESTS: dict[tuple[str, str], int] = {}


def http_request_started() -> None:
    """Count one request that entered the middleware."""
    global _IN_FLIGHT
    with _LOCK:
        _IN_FLIGHT += 1


def http_request_finished(method: str, status: str) -> None:
    """Count one finished request by method and HTTP status code."""
    global _IN_FLIGHT
    with _LOCK:
        _IN_FLIGHT = max(0, _IN_FLIGHT - 1)
        key = (method, status)
        _REQUESTS[key] = _REQUESTS.get(key, 0) + 1


def render() -> str:
    """Render the counters in Prometheus text exposition format (version 0.0.4)."""
    with _LOCK:
        in_flight = _IN_FLIGHT
        requests = sorted(_REQUESTS.items())
    lines = [
        "# HELP app_http_in_flight HTTP requests currently being handled.",
        "# TYPE app_http_in_flight gauge",
        f"app_http_in_flight {in_flight}",
        "# HELP app_http_requests_total HTTP requests handled.",
        "# TYPE app_http_requests_total counter",
    ]
    for (method, status), value in requests:
        lines.append(
            f'app_http_requests_total{{method="{method}",status="{status}"}} {value}'
        )
    return "\n".join(lines) + "\n"
