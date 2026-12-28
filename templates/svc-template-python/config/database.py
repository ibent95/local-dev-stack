"""``DATABASE_URL`` settings.

The template ships no database driver, so this module only validates the URL;
connect from ``bootstrap/``.
"""

from .env import url

DATABASE_SCHEMES = ("postgres", "postgresql", "mysql", "mariadb", "mongodb")


def load() -> str | None:
    """Return the configured URL, or None when unset."""
    return url("DATABASE_URL", DATABASE_SCHEMES)
