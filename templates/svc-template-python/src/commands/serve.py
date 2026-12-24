"""Composition root: read config, then hand it to bootstrap."""

from bootstrap import routes, serve
from config import load_app, load_database


def run() -> None:
    """Validate the settings and serve the API."""
    app = load_app()
    load_database()
    serve(app, routes())
