"""HTTP handlers. Register a new handler in ``bootstrap/routes.py``."""

from . import health, home

__all__ = ["health", "home"]
