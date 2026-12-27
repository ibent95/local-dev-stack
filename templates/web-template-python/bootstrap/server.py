"""Bind the validated address and serve the route table."""

from dataclasses import dataclass, field
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from urllib.parse import parse_qs, unquote, urlsplit

from config.app import App
from src.shared import configure, utility
from src.shared import metrics as metrics_store
from src.shared.ratelimit import RateLimiter, is_write_method


@dataclass
class Request:
    """Plain request passed to controllers and middlewares."""

    method: str
    path: str
    query: dict[str, list[str]]
    headers: dict[str, str]
    cookies: dict[str, str]
    body: bytes
    remote_addr: str | None


@dataclass
class Services:
    """Runtime services built by ``commands.serve``."""

    app: App
    database: object
    cache: object
    redis: object | None
    storage: object
    keycloak: object | None
    ldap: object | None
    search: object | None
    limiter: RateLimiter
    hostname: str
    extra: dict = field(default_factory=dict)


def parse_cookies(header: str) -> dict[str, str]:
    """Parse a Cookie header into a simple name -> value map."""
    cookies: dict[str, str] = {}
    for part in header.split(";"):
        if "=" not in part:
            continue
        key, value = part.split("=", 1)
        key = key.strip()
        if key:
            cookies[key] = value.strip()
    return cookies


def serve(app: App, services: Services, dispatch) -> None:
    """Configure the shared services and serve until stopped."""
    configure(app.log_level)

    class Handler(BaseHTTPRequestHandler):
        protocol_version = "HTTP/1.1"

        def _handle(self, method: str) -> None:
            metrics_store.http_request_started()
            status = 500
            response_headers: dict = {}
            response_body = b""
            try:
                parsed = urlsplit(self.path)
                path = unquote(parsed.path) or "/"
                headers = {key.lower(): value for key, value in self.headers.items()}
                cookies = parse_cookies(headers.get("cookie", ""))
                try:
                    length = int(headers.get("content-length") or 0)
                except ValueError:
                    length = 0
                body = self.rfile.read(length) if length > 0 else b""
                request = Request(
                    method=method,
                    path=path,
                    query=parse_qs(parsed.query, keep_blank_values=True),
                    headers=headers,
                    cookies=cookies,
                    body=body,
                    remote_addr=self.client_address[0] if self.client_address else None,
                )
                if is_write_method(method) and not services.limiter.allow(request):
                    utility().warn(
                        f"rate limit hit by {services.limiter.key_for(request)} on {method} {path}"
                    )
                    status = 429
                    response_headers = {"Content-Type": "text/plain; charset=utf-8"}
                    response_body = b"too many requests; try again later"
                else:
                    status, response_headers, response_body = dispatch(request)
            except Exception as error:  # noqa: BLE001 - last-resort error boundary
                utility().error_log(f"request failed: {error}")
                status = 500
                response_headers = {"Content-Type": "text/plain; charset=utf-8"}
                response_body = b"internal server error"
            metrics_store.http_request_finished(method, str(status))
            self.send_response(status)
            for key, value in (response_headers or {}).items():
                if isinstance(value, (list, tuple)):
                    for item in value:
                        self.send_header(key, item)
                else:
                    self.send_header(key, value)
            self.send_header("Content-Length", str(len(response_body)))
            self.end_headers()
            if method != "HEAD" and response_body:
                self.wfile.write(response_body)

        def do_GET(self) -> None:
            self._handle("GET")

        def do_HEAD(self) -> None:
            self._handle("HEAD")

        def do_POST(self) -> None:
            self._handle("POST")

        def do_PUT(self) -> None:
            self._handle("PUT")

        def do_PATCH(self) -> None:
            self._handle("PATCH")

        def do_DELETE(self) -> None:
            self._handle("DELETE")

        def log_message(self, *args: object) -> None:
            # The stack collects stdout; per-request lines add noise.
            pass

    utility().info(
        f"web server listening on {app.bind_addr}:{app.port} "
        f"(APP_ENV={app.environment}, debug={str(app.debug).lower()})"
    )
    utility().info(
        f"Meilisearch: {'enabled' if services.search is not None else 'disabled'}; "
        f"auth: {'enabled' if services.keycloak is not None else 'disabled'}; "
        f"LDAP: {'enabled' if services.ldap is not None else 'disabled'}; "
        f"Redis: {'enabled' if services.redis is not None else 'disabled'}"
    )
    server = ThreadingHTTPServer((app.bind_addr, app.port), Handler)
    server.daemon_threads = True
    try:
        server.serve_forever()
    except KeyboardInterrupt:
        pass
    finally:
        server.server_close()
        if services.redis is not None:
            services.redis.close()
