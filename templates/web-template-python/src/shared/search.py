"""Optional Meilisearch client built on the shared HTTP client."""

import json
from urllib.parse import quote

from config.search import Search as SearchConfig

from .http import HttpService


class SearchError(RuntimeError):
    """A Meilisearch request failed."""


class SearchService:
    """Create the index when missing and index, delete or search documents."""

    def __init__(self, config: SearchConfig, http: HttpService | None = None) -> None:
        self.config = config
        self.http = http or HttpService(10.0)

    def _request(self, method: str, path: str, body: object | None = None):
        headers = {"Authorization": f"Bearer {self.config.master_key}"}
        data = None
        if body is not None:
            headers["Content-Type"] = "application/json"
            data = json.dumps(body).encode()
        try:
            return self.http.request(method, self.config.url + path, data, headers)
        except RuntimeError as error:
            raise SearchError(str(error)) from error

    def _check(self, action: str, result) -> None:
        if not 200 <= result.status < 300:
            detail = result.body.decode(errors="replace")[:200]
            raise SearchError(f"Meilisearch {action} failed: {result.status} {detail}")

    def ensure_index(self) -> None:
        """Create the configured index with primary key ``id`` when missing."""
        result = self._request("GET", f"/indexes/{self.config.index}")
        if result.status == 200:
            return
        if result.status != 404:
            self._check("index check", result)
        created = self._request(
            "POST", "/indexes", {"uid": self.config.index, "primaryKey": "id"}
        )
        self._check("index setup", created)

    def index_document(self, document: dict) -> None:
        result = self._request(
            "POST", f"/indexes/{self.config.index}/documents", document
        )
        self._check("index document", result)

    def delete_document(self, document_id: object) -> None:
        result = self._request(
            "DELETE",
            f"/indexes/{self.config.index}/documents/"
            + quote(str(document_id), safe=""),
        )
        self._check("delete document", result)

    def search(self, query: str, limit: int = 20) -> list[dict]:
        """Run a full-text query and return the hits."""
        result = self._request(
            "POST",
            f"/indexes/{self.config.index}/search",
            {"q": query, "limit": limit},
        )
        self._check("search", result)
        try:
            payload = json.loads(result.body)
            return list(payload.get("hits", []))
        except (ValueError, AttributeError) as error:
            raise SearchError("Meilisearch returned invalid JSON") from error
