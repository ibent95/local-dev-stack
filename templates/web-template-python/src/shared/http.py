"""A small JSON-friendly HTTP client built on urllib."""

import json
from dataclasses import dataclass
from urllib.error import HTTPError, URLError
from urllib.request import Request, urlopen


@dataclass(frozen=True)
class HttpResult:
    """One HTTP response returned by ``HttpService.request``."""

    status: int
    headers: dict[str, str]
    body: bytes


class HttpService:
    """Send GET and JSON POST requests with a timeout."""

    def __init__(self, timeout: float = 10.0) -> None:
        self.timeout = timeout

    def request(
        self,
        method: str,
        url: str,
        body: bytes | str | None = None,
        headers: dict[str, str] | None = None,
        timeout: float | None = None,
    ) -> HttpResult:
        """Send one request and return status, headers and body without raising on 4xx/5xx."""
        data = body.encode() if isinstance(body, str) else body
        request = Request(url, data=data, headers=dict(headers or {}), method=method)
        try:
            with urlopen(request, timeout=timeout or self.timeout) as response:
                return HttpResult(
                    response.status,
                    {key.lower(): value for key, value in response.headers.items()},
                    response.read(),
                )
        except HTTPError as error:
            return HttpResult(
                error.code,
                {key.lower(): value for key, value in error.headers.items()},
                error.read(),
            )
        except URLError as error:
            raise RuntimeError(f"{method} {url} failed: {error.reason}") from error
        except OSError as error:
            raise RuntimeError(f"{method} {url} failed: {error}") from error

    def get(self, url: str, headers: dict[str, str] | None = None) -> str:
        """Send a GET request and return the response body."""
        result = self.request("GET", url, headers=headers)
        if not 200 <= result.status < 300:
            raise RuntimeError(
                f"GET {url} returned {result.status}: {result.body.decode(errors='replace')}"
            )
        return result.body.decode()

    def post_json(
        self,
        url: str,
        body: object,
        headers: dict[str, str] | None = None,
    ) -> str:
        """Send a JSON body and return the response body."""
        merged = {"Content-Type": "application/json", **(headers or {})}
        result = self.request("POST", url, json.dumps(body).encode(), merged)
        if not 200 <= result.status < 300:
            raise RuntimeError(
                f"POST {url} returned {result.status}: {result.body.decode(errors='replace')}"
            )
        return result.body.decode()
