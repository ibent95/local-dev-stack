"""CLI commands: serve (default), migrate and make."""

import sys

from . import make, migrate, serve


def run(args: list[str]) -> None:
    """Dispatch the CLI: serve (default), migrate or make."""
    if not args:
        serve.run()
        return
    command = args[0]
    if command == "serve":
        serve.run()
    elif command == "migrate":
        migrate.run()
    elif command == "make":
        make.run(args[1:])
    else:
        raise SystemExit(f"unknown command {command!r} (use serve, migrate or make)")
