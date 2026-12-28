"""Native Python web tech: the stdlib http.server (no framework).

Wiring lives in src/commands/serve.py. Commands: serve (default), migrate,
make <kind> <name>.
"""

import os
import sys
from pathlib import Path

from config import ConfigError
from src.commands import run


def load_dotenv() -> None:
    """Load .env into the environment without overriding existing values."""
    path = Path(".env")
    if not path.is_file():
        return
    for line in path.read_text(encoding="utf-8").splitlines():
        line = line.strip()
        if not line or line.startswith("#") or "=" not in line:
            continue
        key, value = line.split("=", 1)
        key = key.strip()
        value = value.strip().strip('"').strip("'")
        if key:
            os.environ.setdefault(key, value)


if __name__ == "__main__":
    load_dotenv()
    try:
        run(sys.argv[1:])
    except ConfigError as error:
        raise SystemExit(f"config: {error}")
    except RuntimeError as error:
        raise SystemExit(f"error: {error}")
