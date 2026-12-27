"""Scaffold controllers, services, repositories, models, requests, responses,
middlewares, enums or a connected module under ``src/``.

Existing files are never overwritten: the command fails before writing
anything if any target already exists.
"""

import keyword
from pathlib import Path

KINDS = (
    "controller",
    "service",
    "repository",
    "model",
    "request",
    "response",
    "middleware",
    "enum",
    "module",
)


def pascal(name: str) -> str:
    return "".join(part[:1].upper() + part[1:] for part in name.split("_"))


def normalize_name(raw: str) -> str:
    name = raw.strip().lower().replace("-", "_")
    if not name or not name[0].isalpha() or not name[0].isascii():
        raise SystemExit("name must start with a lowercase letter")
    if any(not (char.isascii() and (char.isalnum() or char == "_")) for char in name):
        raise SystemExit("name must use lowercase letters, digits, '_' or '-'")
    if "__" in name or name.endswith("_"):
        raise SystemExit("name must not contain empty parts")
    if keyword.iskeyword(name):
        raise SystemExit(f"name {name!r} is a Python keyword")
    return name


def controller_file(name: str, module: bool = False) -> tuple[str, str]:
    title = pascal(name)
    if module:
        return (
            f"src/controllers/{name}.py",
            f'''"""Generated {title} handler."""

from src.responses.{name} import {title}Response
from src.services.{name} import {title}Service
from src.shared import utility


def show(services, request):
    """Generated handler. Register GET /{name} in bootstrap/routes.py."""
    item = {title}Service().find(1)
    if item is None:
        return utility().send(utility().error("record not found", 404))
    return utility().send(
        utility().ok({title}Response(id=item.id, name=item.name))
    )
''',
        )
    return (
        f"src/controllers/{name}.py",
        f'''"""Generated {title} handler."""


def index(services, request):
    """Generated handler. Register it in bootstrap/routes.py."""
    return 200, {{"Content-Type": "text/html; charset=utf-8"}}, b"<h1>{title}</h1>"
''',
    )


def files_for(kind: str, name: str) -> list[tuple[str, str]]:
    title = pascal(name)
    if kind == "controller":
        return [controller_file(name)]
    if kind == "service":
        return [
            (
                f"src/services/{name}.py",
                f'''"""Business rules for {name}."""


class {title}Service:
    """Holds the business rules for {name}."""
''',
            )
        ]
    if kind == "repository":
        return [
            (
                f"src/repositories/{name}.py",
                f'''"""Data access for {name}."""


class {title}Repository:
    """Provides data access for {name}."""
''',
            )
        ]
    if kind == "model":
        return [
            (
                f"src/models/{name}.py",
                f'''"""Data model for {name}."""

from dataclasses import dataclass


@dataclass
class {title}:
    """Data model for {name}. Add fields for your table."""

    id: int
    name: str
''',
            )
        ]
    if kind == "request":
        return [
            (
                f"src/requests/{name}.py",
                f'''"""Accepted input fields for {name}."""

from dataclasses import dataclass


@dataclass
class {title}Request:
    """Accepted input fields for {name}."""

    name: str = ""
''',
            )
        ]
    if kind == "response":
        return [
            (
                f"src/responses/{name}.py",
                f'''"""Approved output fields for {name}."""

from dataclasses import dataclass


@dataclass
class {title}Response:
    """Approved output fields for {name}."""

    id: int
    name: str
''',
            )
        ]
    if kind == "middleware":
        return [
            (
                f"src/middlewares/{name}.py",
                f'''"""Generated middleware for {name}."""


def {name}(request, next_handler):
    """Wrap dispatch with this middleware in bootstrap/routes.py."""
    return next_handler(request)
''',
            )
        ]
    if kind == "enum":
        return [
            (
                f"src/enums/{name}.py",
                f'''"""Enum values for {name}."""


class {title}:
    """{title} values."""

    PENDING = "pending"
    ACTIVE = "active"
''',
            )
        ]
    if kind == "module":
        return [
            (
                f"src/models/{name}.py",
                f'''"""Data model for {name}."""

from dataclasses import dataclass


@dataclass
class {title}:
    """Data model for {name}. Add fields for your table."""

    id: int
    name: str
    internal_code: str = "private"
''',
            ),
            (
                f"src/requests/{name}.py",
                f'''"""Accepted input fields for {name}."""

from dataclasses import dataclass


@dataclass
class {title}Request:
    """Accepted input fields for {name}."""

    name: str = ""
''',
            ),
            (
                f"src/responses/{name}.py",
                f'''"""Approved output fields for {name}."""

from dataclasses import dataclass


@dataclass
class {title}Response:
    """Approved output fields for {name}."""

    id: int
    name: str
''',
            ),
            (
                f"src/repositories/{name}.py",
                f'''"""Data access for {name}."""

from src.models.{name} import {title}


class {title}Repository:
    """Provides data access for {name}. Replace find() with a real query."""

    def find(self, item_id: int) -> {title} | None:
        return {title}(id=item_id, name="Example")
''',
            ),
            (
                f"src/services/{name}.py",
                f'''"""Business rules for {name}."""

from src.models.{name} import {title}
from src.repositories.{name} import {title}Repository


class {title}Service:
    """Holds the business rules for {name}."""

    def __init__(self) -> None:
        self.repository = {title}Repository()

    def find(self, item_id: int) -> {title} | None:
        return self.repository.find(item_id)
''',
            ),
            controller_file(name, module=True),
        ]
    raise SystemExit(f"unknown generator {kind!r}")


def run(args: list[str]) -> None:
    """Handle ``python main.py make <kind> <name>``."""
    if len(args) != 2 or args[0].lower() not in KINDS:
        raise SystemExit(
            "usage: python main.py make <"
            + "|".join(KINDS)
            + "> <name>"
        )
    kind = args[0].lower()
    name = normalize_name(args[1])
    files = files_for(kind, name)
    for path, _ in files:
        if Path(path).exists():
            raise SystemExit(f"{path} already exists; nothing was generated")
    for path, content in files:
        target = Path(path)
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_text(content, encoding="utf-8", newline="\r\n")
        print(f"created {path}")
