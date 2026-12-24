"""Small helpers shared by every handler."""

import secrets
import uuid


class CommonService:
    """UUID and random-code helpers."""

    def uuid(self) -> str:
        """Return a random version 4 UUID."""
        return str(uuid.uuid4())

    def random_code(self, length: int = 16) -> str:
        """Return ``length`` random hexadecimal characters."""
        if length < 1:
            raise ValueError("length must be at least 1")
        return secrets.token_hex((length + 1) // 2)[:length]
