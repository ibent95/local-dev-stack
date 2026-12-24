"""Composition root: read config, then hand it to bootstrap."""

from pathlib import Path

from bootstrap import routes, serve
from config import load_app, load_database


def run() -> None:
    """Validate the settings and serve the web app."""
    app = load_app()
    load_database()
    page = Path("templates/index.html").read_text(encoding="utf-8")
    serve(app, routes(page))
