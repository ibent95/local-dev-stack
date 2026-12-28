"""Bootstrap - turns validated settings into a running server.

``routes`` builds the dispatcher, ``server`` binds and serves it.
"""

from .routes import routes
from .server import serve

__all__ = ["routes", "serve"]
