"""Bind the validated address and serve the route table."""

from http.server import BaseHTTPRequestHandler, HTTPServer

from config import App
from src.shared import configure, utility

from .routes import Dispatch


def serve(app: App, dispatch: Dispatch) -> None:
    configure(app.log_level)

    class Handler(BaseHTTPRequestHandler):
        def do_GET(self) -> None:
            path = self.path.split("?", 1)[0]
            status, content_type, body = dispatch(path)
            self.send_response(status)
            self.send_header("Content-Type", content_type)
            self.send_header("Content-Length", str(len(body)))
            self.end_headers()
            self.wfile.write(body)

        def log_message(self, *args: object) -> None:
            # The stack collects stdout; per-request lines add noise.
            pass

    utility().info(f"listening on {app.bind_addr}:{app.port} (log level {app.log_level})")
    HTTPServer((app.bind_addr, app.port), Handler).serve_forever()
