"""JSON response envelope."""

import json
from typing import Any

Response = tuple[int, dict[str, str], bytes]


class ResponseService:
    """Build and write API envelopes."""

    def ok(self, data: Any, message: str = "OK") -> dict[str, Any]:
        """Build a 200 envelope."""
        return {"data": data, "message": message, "status": 200}

    def created(self, data: Any, message: str = "Created") -> dict[str, Any]:
        """Build a 201 envelope."""
        return {"data": data, "message": message, "status": 201}

    def error(self, message: str, status: int = 500) -> dict[str, Any]:
        """Build an envelope without data."""
        return {"message": message, "status": status}

    def send(self, envelope: dict[str, Any]) -> Response:
        """Turn an envelope into the handler's (status, headers, body) tuple."""
        body = json.dumps(envelope, separators=(",", ":")).encode()
        return (
            int(envelope["status"]),
            {"Content-Type": "application/json; charset=utf-8"},
            body,
        )
