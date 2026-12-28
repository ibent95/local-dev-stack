"""Accepted fields for the greeting form and query string."""


class RequestError(ValueError):
    """Invalid client input; the controller maps it to HTTP 400."""

    def __init__(self, status: int, message: str) -> None:
        super().__init__(message)
        self.status = status
        self.message = message


def validate_name(value: str) -> str:
    """Trim and validate a name: 1 to 60 characters."""
    name = value.strip()
    if not name:
        raise RequestError(400, "Please enter a name.")
    if len(name) > 60:
        raise RequestError(400, "Please use 60 characters or fewer.")
    return name


class GreetRequest:
    """Only ``name`` is accepted from the greeting form."""

    def __init__(self, fields: dict[str, list[str]]) -> None:
        unknown = sorted(key for key in fields if key != "name")
        if unknown:
            raise RequestError(400, "unknown field: " + ", ".join(unknown))
        values = fields.get("name") or [""]
        self.name = values[0]

    def validated_name(self) -> str:
        return validate_name(self.name)


class GreetQuery:
    """The redirect may omit ``name``; an empty query is the default page."""

    def __init__(self, query: dict[str, list[str]]) -> None:
        values = query.get("name")
        self.name = values[0] if values else None

    def validated_name(self) -> str | None:
        if self.name is None or not self.name.strip():
            return None
        return validate_name(self.name)
