"""A small JSON-friendly HTTP client built on urllib."""

import json
from urllib.error import HTTPError, URLError
from urllib.request import Request, urlopen


class HttpService:
    """Send GET and JSON POST requests with a timeout."""

    def __init__(self, timeout: float = 10.0) -> None:
        self.timeout = timeout

    def get(self, url: str, headers: dict[str, str] | None = None) -> str:
        """Send a GET request and return the response body."""
        return self._request("GET", url, None, headers or {})

    def post_json(
        self,
        url: str,
        body: object,
        headers: dict[str, str] | None = None,
    ) -> str:
        """Send a JSON body and return the response body."""
        merged = {"Content-Type": "application/json", **(headers or {})}
        return self._request("POST", url, json.dumps(body).encode(), merged)

    def _request(
        self,
        method: str,
        url: str,
        body: bytes | None,
        headers: dict[str, str],
    ) -> str:
        request = Request(url, data=body, headers=headers, method=method)
        try:
            with urlopen(request, timeout=self.timeout) as response:
                return response.read().decode()
        except HTTPError as error:
            detail = error.read().decode(errors="replace")
            raise RuntimeError(
                f"{method} {url} returned {error.code}: {detail}"
            ) from error
        except URLError as error:
            raise RuntimeError(f"{method} {url} failed: {error.reason}") from error
