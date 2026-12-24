#!/usr/bin/env python3
"""Local web interface for the Sherlock CLI shipped in the official image."""

import csv
import json
import logging
import os
import re
import subprocess
import threading
import uuid
from datetime import datetime, timezone
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path
from urllib.parse import urlsplit


HERE = Path(__file__).resolve().parent
USERNAME = re.compile(r"[A-Za-z0-9_][A-Za-z0-9_.-]{0,63}\Z")
JOB_ID = re.compile(r"[0-9a-f]{32}\Z")
STATIC = {
    "/": ("index.html", "text/html; charset=utf-8"),
    "/app.js": ("app.js", "text/javascript; charset=utf-8"),
    "/style.css": ("style.css", "text/css; charset=utf-8"),
}
MAX_BODY = 4096
MAX_REPORT = 5 * 1024 * 1024
MAX_LOG = 64 * 1024
LOG = logging.getLogger("sherlock-web")


def now():
    return datetime.now(timezone.utc).isoformat(timespec="seconds")


def setting(name, default, minimum, maximum):
    value = os.environ.get(name, str(default))
    try:
        number = int(value)
    except ValueError as exc:
        raise ValueError(f"{name} must be an integer") from exc
    if not minimum <= number <= maximum:
        raise ValueError(f"{name} must be between {minimum} and {maximum}")
    return number


def validate_search(payload):
    if not isinstance(payload, dict) or set(payload) - {"username", "sites"}:
        raise ValueError("Expected a username and an optional list of sites.")
    username = payload.get("username")
    if not isinstance(username, str) or not USERNAME.fullmatch(username):
        raise ValueError(
            "Username must be 1-64 letters, digits, underscores, dots or hyphens, "
            "and start with a letter, digit or underscore."
        )
    sites = payload.get("sites", [])
    if not isinstance(sites, list) or len(sites) > 20:
        raise ValueError("Provide at most 20 site names.")
    if any(
        not isinstance(site, str)
        or not site
        or len(site) > 80
        or site != site.strip()
        or site.startswith("-")
        or any(ord(char) < 32 or ord(char) == 127 for char in site)
        for site in sites
    ):
        raise ValueError("Site names must be nonempty and at most 80 characters.")
    return username, sites


class SearchBusy(Exception):
    pass


class SearchManager:
    def __init__(self, data_dir, request_timeout, job_timeout):
        self.jobs = Path(data_dir) / "jobs"
        self.jobs.mkdir(parents=True, exist_ok=True)
        self.request_timeout = request_timeout
        self.job_timeout = job_timeout
        self.lock = threading.Lock()
        self.active = None

    def job_dir(self, job_id):
        if not JOB_ID.fullmatch(job_id):
            raise FileNotFoundError("unknown search")
        path = self.jobs / job_id
        if path.is_symlink():
            raise FileNotFoundError("unknown search")
        return path

    def write_job(self, job):
        path = self.job_dir(job["id"]) / "job.json"
        temp = path.with_suffix(".tmp")
        temp.write_text(json.dumps(job, ensure_ascii=False), encoding="utf-8")
        os.replace(temp, path)

    def read_job(self, job_id):
        with self.lock:
            path = self.job_dir(job_id) / "job.json"
            job = json.loads(path.read_text(encoding="utf-8"))
            if (
                not isinstance(job, dict)
                or job.get("id") != job_id
                or not isinstance(job.get("username"), str)
                or not USERNAME.fullmatch(job["username"])
                or job.get("status") not in {"running", "completed", "failed"}
                or not isinstance(job.get("started_at"), str)
            ):
                raise ValueError(f"Invalid search metadata: {job_id}")
            if job["status"] == "running" and self.active != job_id:
                job["status"] = "interrupted"
                job["error"] = "The service stopped before this search finished."
        return job

    def list_jobs(self):
        paths = [
            path for path in self.jobs.iterdir()
            if JOB_ID.fullmatch(path.name) and path.is_dir() and not path.is_symlink()
        ]
        paths.sort(key=lambda path: path.stat().st_mtime, reverse=True)
        return [self.read_job(path.name) for path in paths[:50]]

    def start(self, username, sites):
        with self.lock:
            if self.active is not None:
                raise SearchBusy("Another web search is already running.")
            job_id = uuid.uuid4().hex
            self.job_dir(job_id).mkdir()
            job = {
                "id": job_id,
                "username": username,
                "sites": sites,
                "status": "running",
                "started_at": now(),
                "finished_at": None,
                "error": None,
            }
            self.write_job(job)
            self.active = job_id
            try:
                threading.Thread(target=self.run, args=(job,), daemon=True).start()
            except RuntimeError:
                self.active = None
                job.update(status="failed", finished_at=now(), error="Could not start the search.")
                self.write_job(job)
                raise
        return job_id

    def run(self, job):
        folder = self.job_dir(job["id"])
        command = [
            "sherlock", "--csv", "--print-found", "--no-color",
            "--timeout", str(self.request_timeout), "--folderoutput", str(folder),
        ]
        for site in job["sites"]:
            command.extend(["--site", site])
        command.append(job["username"])
        error = "Search ended unexpectedly; check the service logs."
        try:
            with (folder / "output.log").open("wb") as output:
                result = subprocess.run(
                    command, cwd=folder, stdin=subprocess.DEVNULL,
                    stdout=output, stderr=subprocess.STDOUT,
                    timeout=self.job_timeout, check=False,
                )
            if result.returncode != 0:
                error = f"Sherlock exited with code {result.returncode}; see the output below."
            elif not all((folder / f'{job["username"]}.{ext}').is_file() for ext in ("txt", "csv")):
                error = "Sherlock did not create both expected reports; see the output below."
            else:
                error = None
        except subprocess.TimeoutExpired:
            error = f"Search exceeded the {self.job_timeout}-second time limit."
        except OSError:
            LOG.exception("Could not run Sherlock for search %s", job["id"])
            error = "Could not run Sherlock; check the service logs."
        finally:
            job.update(
                status="failed" if error else "completed",
                finished_at=now(),
                error=error,
            )
            with self.lock:
                try:
                    self.write_job(job)
                except OSError:
                    LOG.exception("Could not save search status for %s", job["id"])
                finally:
                    self.active = None

    def details(self, job_id):
        job = self.read_job(job_id)
        folder = self.job_dir(job_id)
        try:
            with (folder / "output.log").open("rb") as output:
                output.seek(0, os.SEEK_END)
                output.seek(max(0, output.tell() - MAX_LOG))
                job["output"] = output.read().decode("utf-8", errors="replace")
        except FileNotFoundError:
            job["output"] = ""
        job["results"] = []
        if job["status"] == "completed":
            report = folder / f'{job["username"]}.csv'
            if report.stat().st_size > MAX_REPORT:
                raise ValueError("Search report exceeds the size limit.")
            with report.open(encoding="utf-8", newline="") as file:
                reader = csv.DictReader(file)
                if not {"name", "url_user", "exists"}.issubset(reader.fieldnames or []):
                    raise ValueError("Search report has an unexpected format.")
                job["results"] = [
                    {"site": row["name"], "url": row["url_user"], "status": row["exists"]}
                    for row in reader
                ]
        return job

    def report(self, job_id, extension):
        if extension not in {"txt", "csv"}:
            raise FileNotFoundError("unknown report")
        job = self.read_job(job_id)
        path = self.job_dir(job_id) / f'{job["username"]}.{extension}'
        if path.is_symlink() or path.stat().st_size > MAX_REPORT:
            raise ValueError("Search report is invalid or exceeds the size limit.")
        return path.read_bytes()


class Handler(BaseHTTPRequestHandler):
    manager = None
    allowed_hosts = set()

    def send_bytes(self, status, content_type, body, extra_headers=()):
        self.send_response(status)
        self.send_header("Content-Type", content_type)
        self.send_header("Content-Length", str(len(body)))
        self.send_header("Cache-Control", "no-store")
        self.send_header("X-Content-Type-Options", "nosniff")
        self.send_header("Referrer-Policy", "no-referrer")
        self.send_header(
            "Content-Security-Policy",
            "default-src 'none'; script-src 'self'; style-src 'self'; "
            "connect-src 'self'; base-uri 'none'; form-action 'self'; frame-ancestors 'none'",
        )
        for name, value in extra_headers:
            self.send_header(name, value)
        self.end_headers()
        self.wfile.write(body)

    def send_json(self, status, value):
        self.send_bytes(status, "application/json; charset=utf-8", json.dumps(value).encode("utf-8"))

    def valid_host(self):
        hosts = self.headers.get_all("Host", [])
        if len(hosts) != 1:
            return False
        try:
            host = urlsplit("//" + hosts[0])
            port = host.port
        except ValueError:
            return False
        return (
            host.hostname in self.allowed_hosts and host.username is None
            and host.password is None and not host.path and not host.query
            and not host.fragment and (port is None or port > 0)
        )

    def same_origin(self):
        origins = self.headers.get_all("Origin", [])
        if len(origins) != 1:
            return False
        try:
            origin = urlsplit(origins[0])
            port = origin.port
        except ValueError:
            return False
        return (
            origin.scheme in {"http", "https"} and origin.username is None
            and origin.password is None and not origin.path and not origin.query
            and not origin.fragment and (port is None or port > 0)
            and origin.netloc.lower() == self.headers["Host"].lower()
        )

    def do_GET(self):
        if not self.valid_host():
            self.send_json(400, {"error": "Invalid host."})
            return
        path = urlsplit(self.path).path
        try:
            if path == "/health":
                self.send_bytes(200, "text/plain; charset=utf-8", b"ok")
            elif path in STATIC:
                filename, content_type = STATIC[path]
                self.send_bytes(200, content_type, (HERE / filename).read_bytes())
            elif path == "/api/jobs":
                self.send_json(200, {"jobs": self.manager.list_jobs()})
            else:
                parts = path.strip("/").split("/")
                if len(parts) == 3 and parts[:2] == ["api", "jobs"]:
                    self.send_json(200, self.manager.details(parts[2]))
                elif len(parts) == 5 and parts[:2] == ["api", "jobs"] and parts[3] == "report":
                    body = self.manager.report(parts[2], parts[4])
                    self.send_bytes(
                        200, "application/octet-stream", body,
                        [("Content-Disposition", f'attachment; filename="sherlock-{parts[2]}.{parts[4]}"')],
                    )
                else:
                    self.send_json(404, {"error": "Not found."})
        except FileNotFoundError:
            self.send_json(404, {"error": "Search or report not found."})
        except (OSError, ValueError, csv.Error):
            LOG.exception("Could not read Sherlock data")
            self.send_json(500, {"error": "Could not read Sherlock data; check the service logs."})

    def do_POST(self):
        if not self.valid_host() or not self.same_origin():
            self.send_json(403, {"error": "Requests must come from this site's origin."})
            return
        if urlsplit(self.path).path != "/api/search":
            self.send_json(404, {"error": "Not found."})
            return
        if self.headers.get_content_type() != "application/json" or self.headers.get("Transfer-Encoding"):
            self.send_json(415, {"error": "Expected a JSON request."})
            return
        try:
            length = int(self.headers.get("Content-Length", ""))
        except ValueError:
            self.send_json(400, {"error": "A valid Content-Length is required."})
            return
        if length < 1 or length > MAX_BODY:
            self.close_connection = True
            self.send_json(413, {"error": "Request body is too large or empty."})
            return
        try:
            payload = json.loads(self.rfile.read(length))
            username, sites = validate_search(payload)
            job_id = self.manager.start(username, sites)
            self.send_json(202, {"id": job_id})
        except (UnicodeDecodeError, json.JSONDecodeError):
            self.send_json(400, {"error": "Invalid JSON request."})
        except ValueError as error:
            self.send_json(400, {"error": str(error)})
        except SearchBusy as error:
            self.send_json(409, {"error": str(error)})
        except (OSError, RuntimeError):
            LOG.exception("Could not start Sherlock search")
            self.send_json(500, {"error": "Could not start Sherlock; check the service logs."})


def main():
    logging.basicConfig(level=logging.INFO, format="%(levelname)s %(message)s")
    Handler.manager = SearchManager(
        "/data",
        setting("SHERLOCK_REQUEST_TIMEOUT", 30, 1, 120),
        setting("SHERLOCK_JOB_TIMEOUT", 900, 30, 7200),
    )
    Handler.allowed_hosts = {"localhost", "127.0.0.1", "::1", "sherlock"}
    Handler.allowed_hosts.update(
        host.strip().lower()
        for host in os.environ.get("SHERLOCK_HOST", "sherlock.test").split(",")
        if host.strip()
    )
    server = ThreadingHTTPServer(("0.0.0.0", 8080), Handler)
    LOG.info("Sherlock web listening on port 8080")
    server.serve_forever()


if __name__ == "__main__":
    main()
