"""``MEILISEARCH_*`` settings: optional full-text search."""

from dataclasses import dataclass
from urllib.parse import urlparse

from .env import ConfigError, setting


@dataclass(frozen=True)
class Search:
    """Validated Meilisearch client settings."""

    url: str
    master_key: str
    index: str


def _validate_url(value: str) -> str:
    if any(char.isspace() for char in value):
        raise ConfigError(
            "MEILISEARCH_URL must be an http(s) URL without credentials, query, or fragment"
        )
    parsed = urlparse(value)
    if (
        parsed.scheme not in ("http", "https")
        or not parsed.hostname
        or parsed.username
        or parsed.password
        or parsed.query
        or parsed.fragment
    ):
        raise ConfigError(
            "MEILISEARCH_URL must be an http(s) URL without credentials, query, or fragment"
        )
    return value.rstrip("/")


def _valid_index(index: str) -> bool:
    if not 1 <= len(index) <= 64:
        return False
    return all(char.isascii() and (char.isalnum() or char in "-_") for char in index)


def load() -> Search | None:
    """Read MEILISEARCH_*. Returns None when search is not configured."""
    raw_url = setting("MEILISEARCH_URL")
    key = setting("MEILISEARCH_MASTER_KEY")
    index = setting("MEILISEARCH_INDEX")
    if raw_url is None and key is None:
        if index is not None:
            raise ConfigError(
                "MEILISEARCH_INDEX requires MEILISEARCH_URL and MEILISEARCH_MASTER_KEY"
            )
        return None
    if raw_url is None or key is None:
        raise ConfigError(
            "MEILISEARCH_URL and MEILISEARCH_MASTER_KEY must be set together"
        )
    url = _validate_url(raw_url)
    if not key.strip():
        raise ConfigError("MEILISEARCH_MASTER_KEY must not be blank")
    index = index or "documents"
    if not _valid_index(index):
        raise ConfigError(
            "MEILISEARCH_INDEX must use 1-64 ASCII letters, digits, hyphens, or underscores"
        )
    return Search(url=url, master_key=key, index=index)
