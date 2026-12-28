"""Leveled logging honoring LOG_LEVEL."""

import sys
from datetime import datetime, timezone

_LEVELS = {"error": 0, "warn": 1, "info": 2, "debug": 3, "trace": 4}


class LogService:
    """Write leveled messages to stdout (stderr for errors)."""

    def __init__(self, level: str = "info") -> None:
        self.level = level if level in _LEVELS else "info"

    def error(self, message: str) -> None:
        self._write("error", message)

    def warn(self, message: str) -> None:
        self._write("warn", message)

    def info(self, message: str) -> None:
        self._write("info", message)

    def debug(self, message: str) -> None:
        self._write("debug", message)

    def trace(self, message: str) -> None:
        self._write("trace", message)

    def _write(self, level: str, message: str) -> None:
        if _LEVELS[level] > _LEVELS[self.level]:
            return
        stamp = datetime.now(timezone.utc).isoformat(timespec="seconds")
        stream = sys.stderr if level == "error" else sys.stdout
        print(f"{stamp} {level.upper()} {message}", file=stream, flush=True)
