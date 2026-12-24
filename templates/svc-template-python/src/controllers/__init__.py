"""HTTP handlers. Register a new handler in ``bootstrap/routes.py``."""

from . import api, health

__all__ = ["api", "health"]
