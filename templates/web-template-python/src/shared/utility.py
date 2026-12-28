"""Single entry point to the shared services.

This is the Python counterpart of the Laravel service boilerplate's
``utility()`` helper: one accessor for response envelopes, logging, common
helpers and HTTP calls.
"""

from typing import Any

from .common import CommonService
from .http import HttpService
from .log import LogService
from .response import Response, ResponseService


class Utility:
    """Aggregate the shared services behind one object."""

    def __init__(self, log_level: str = "info") -> None:
        self.common = CommonService()
        self.response = ResponseService()
        self.log = LogService(log_level)
        self.http = HttpService()

    def uuid(self) -> str:
        return self.common.uuid()

    def random_code(self, length: int = 16) -> str:
        return self.common.random_code(length)

    def ok(self, data: Any, message: str = "OK") -> dict[str, Any]:
        return self.response.ok(data, message)

    def created(self, data: Any, message: str = "Created") -> dict[str, Any]:
        return self.response.created(data, message)

    def error(self, message: str, status: int = 500) -> dict[str, Any]:
        return self.response.error(message, status)

    def send(self, envelope: dict[str, Any]) -> Response:
        return self.response.send(envelope)

    def info(self, message: str) -> None:
        self.log.info(message)

    def warn(self, message: str) -> None:
        self.log.warn(message)

    def error_log(self, message: str) -> None:
        self.log.error(message)

    def debug(self, message: str) -> None:
        self.log.debug(message)

    def trace(self, message: str) -> None:
        self.log.trace(message)

    def get(self, url: str, headers: dict[str, str] | None = None) -> str:
        return self.http.get(url, headers)

    def post_json(
        self,
        url: str,
        body: object,
        headers: dict[str, str] | None = None,
    ) -> str:
        return self.http.post_json(url, body, headers)


_current = Utility()


def utility() -> Utility:
    """Return the shared services configured at startup."""
    return _current


def configure(log_level: str) -> None:
    """Replace the shared services. Call it once from bootstrap."""
    global _current
    _current = Utility(log_level)
