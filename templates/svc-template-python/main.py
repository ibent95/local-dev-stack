"""Native Python web tech: the stdlib http.server (no framework).

Wiring lives in src/commands/serve.py.
"""

from config import ConfigError
from src.commands.serve import run

if __name__ == "__main__":
    try:
        run()
    except ConfigError as error:
        raise SystemExit(f"config: {error}")
