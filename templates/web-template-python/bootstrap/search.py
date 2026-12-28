"""Build the optional Meilisearch client and create its index when missing."""

from config.search import Search as SearchConfig
from src.shared.search import SearchService


def configure(config: SearchConfig | None) -> SearchService | None:
    if config is None:
        return None
    service = SearchService(config)
    service.ensure_index()
    return service
