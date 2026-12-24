"""Declarative configuration - the Laravel ``config/`` counterpart.

Each module turns environment variables into typed, validated values and never
opens a connection; ``env.py`` holds the shared readers and validators.
"""

from .app import App, load as load_app
from .database import load as load_database
from .env import ConfigError

__all__ = ["App", "ConfigError", "load_app", "load_database"]
